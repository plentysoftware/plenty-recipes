//! What's kept (handover §9): Plenty Core's store holds every recipe, book, meal, cooked entry and own-list item as
//! 0.20.4 wrote it (the engine's shapes, unknown fields kept), recipes going to the store's 30-day bin when deleted.
//! Photos and scanned pages stay files in `photos/`, under the names 0.20.4 gave them, so recipes, Plenty Connect's
//! hashes and other devices all still find them. Beside the store, `recipes-app.json` keeps the settings, the sync
//! bookkeeping (Plenty Connect's photo hashes, other-device sync's hashes, deletes still to send), running timers,
//! a kept scan, and whether the takeover ran and the bin has been explained.
//!
//! The lists are loaded once and kept in memory; each change writes only what changed.

use std::fs;
use std::path::{Path, PathBuf};

use plenty_store::{Store, StoreError, TakenIn};
use recipes::bin::Binned;
use recipes::json::{self, Obj};
use recipes::recipe::{Book, Cooked, PlanEntry, Recipe, ShopItem};
use recipes::takeover::Scan;
use recipes::timers::Timer;
use serde_json::{json, Value};

/// The app's state file, beside the store.
pub const STATE_FILE: &str = "recipes-app.json";
/// The photos folder, beside the store.
pub const PHOTOS: &str = "photos";

/// The store's collections (this phone's own names; Plenty Connect's records are made by the engine's `sync`).
pub mod coll {
    /// Recipes (with the bin).
    pub const RECIPE: &str = "recipe";
    /// Books, by name.
    pub const BOOK: &str = "book";
    /// Meals on the plan.
    pub const MEAL: &str = "meal";
    /// Cooking history.
    pub const COOKED: &str = "cooked";
    /// The own shopping list.
    pub const SHOP: &str = "shop";
}

/// Something that stopped keeping, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<StoreError> for Problem {
    fn from(e: StoreError) -> Problem {
        Problem(e.to_string())
    }
}

impl From<std::io::Error> for Problem {
    fn from(_: std::io::Error) -> Problem {
        Problem("The phone's storage couldn't be written. Is it full?".to_string())
    }
}

/// The app's own state, beside the store.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    /// The takeover of 0.20.4 ran.
    pub took_over: bool,
    /// When (ms), so 0.20.4's old files can go after 30 days.
    pub took_over_at: i64,
    /// The bin has been explained (the first delete's "It's in the recycle bin").
    pub told_bin: bool,
    /// The settings, by file (`plenty_recipes`, `plenty_recipes_shop`, `plenty_recipes_timer_settings`).
    pub settings: Obj,
    /// Plenty Connect's photo hashes: photo name → the server file's hash.
    pub connect_hashes: Vec<(String, String)>,
    /// Other-device sync's photo hashes: photo name → SHA-256.
    pub device_hashes: Vec<(String, String)>,
    /// Deletes still to tell Plenty Connect: (collection, server id).
    pub deletes: Vec<(String, String)>,
    /// Running timers.
    pub timers: Vec<Timer>,
    /// A scan kept for later.
    pub scan: Option<Scan>,
}

fn pairs(v: Option<&Value>) -> Vec<(String, String)> {
    v.and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

fn to_obj(p: &[(String, String)]) -> Value {
    Value::Object(p.iter().map(|(k, v)| (k.clone(), json!(v))).collect())
}

impl State {
    fn to_json(&self) -> Value {
        json!({
            "took_over": self.took_over,
            "took_over_at": self.took_over_at,
            "told_bin": self.told_bin,
            "settings": self.settings,
            "connect_hashes": to_obj(&self.connect_hashes),
            "device_hashes": to_obj(&self.device_hashes),
            "deletes": self.deletes.iter().map(|(c, i)| json!([c, i])).collect::<Vec<_>>(),
            "timers": self.timers.iter().map(|t| Value::Object(t.to_json())).collect::<Vec<_>>(),
            "scan": self.scan.as_ref().map(|s| Value::Object(s.to_json())),
        })
    }

    fn from_json(o: &Obj) -> State {
        State {
            took_over: json::flag(o, "took_over"),
            took_over_at: json::long_or(o, "took_over_at", 0),
            told_bin: json::flag(o, "told_bin"),
            settings: o
                .get("settings")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            connect_hashes: pairs(o.get("connect_hashes")),
            device_hashes: pairs(o.get("device_hashes")),
            deletes: o
                .get("deletes")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|p| {
                            let p = p.as_array()?;
                            Some((
                                p.first()?.as_str()?.to_string(),
                                p.get(1)?.as_str()?.to_string(),
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default(),
            timers: json::objects(o, "timers")
                .into_iter()
                .filter_map(Timer::from_json)
                .collect(),
            scan: o
                .get("scan")
                .and_then(Value::as_object)
                .and_then(|s| Scan::from_json(&Value::Object(s.clone()).to_string())),
        }
    }

    /// A settings file's values, every default filled in.
    pub fn settings_of(&self, file: &str) -> Obj {
        let have = self
            .settings
            .get(file)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        recipes::settings::with_defaults(file, &have)
    }
}

/// Everything kept, loaded.
pub struct Kept {
    store: Store,
    dir: PathBuf,
    /// Recipes (not in the bin), newest change first.
    pub recipes: Vec<Recipe>,
    /// Books saved.
    pub books: Vec<Book>,
    /// The plan.
    pub plan: Vec<PlanEntry>,
    /// Cooking history, newest first.
    pub history: Vec<Cooked>,
    /// The own shopping list.
    pub shop: Vec<ShopItem>,
    /// The app's state.
    pub state: State,
}

fn objects_of(store: &Store, c: &str) -> Result<Vec<Obj>, Problem> {
    Ok(store
        .list(c)?
        .into_iter()
        .filter_map(|s| match s.data {
            Value::Object(o) => Some(o),
            _ => None,
        })
        .collect())
}

impl Kept {
    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        fs::create_dir_all(dir.join(PHOTOS))?;
        let store = Store::open(dir)?;
        let state = fs::read_to_string(dir.join(STATE_FILE))
            .ok()
            .and_then(|t| json::object(&t))
            .map(|o| State::from_json(&o))
            .unwrap_or_default();
        let mut recipes: Vec<Recipe> = objects_of(&store, coll::RECIPE)?
            .iter()
            .map(|o| Recipe::from_json(o, 0))
            .collect();
        recipes.sort_by_key(|r| std::cmp::Reverse(r.modified));
        let books = objects_of(&store, coll::BOOK)?
            .iter()
            .map(Book::from_json)
            .collect();
        let plan = objects_of(&store, coll::MEAL)?
            .iter()
            .map(PlanEntry::from_json)
            .collect();
        let history = recipes::history::sorted(
            objects_of(&store, coll::COOKED)?
                .iter()
                .map(Cooked::from_json)
                .collect(),
        );
        let shop = objects_of(&store, coll::SHOP)?
            .iter()
            .map(ShopItem::from_json)
            .collect();
        Ok(Kept {
            store,
            dir: dir.to_path_buf(),
            recipes,
            books,
            plan,
            history,
            shop,
            state,
        })
    }

    /// Writes the app's state (a new file, then swapped in).
    pub fn save_state(&self) -> Result<(), Problem> {
        let tmp = self.dir.join(format!("{STATE_FILE}.tmp"));
        fs::write(&tmp, self.state.to_json().to_string())?;
        fs::rename(&tmp, self.dir.join(STATE_FILE))?;
        Ok(())
    }

    /// The photos folder.
    pub fn photos(&self) -> PathBuf {
        self.dir.join(PHOTOS)
    }

    /// A photo's file, when the name is the app's own and it's there.
    pub fn photo_file(&self, name: &str) -> Option<PathBuf> {
        if !recipes::recipe::is_safe_name(name) {
            return None;
        }
        let p = self.photos().join(name);
        p.is_file().then_some(p)
    }

    /// A recipe by id.
    pub fn recipe(&self, id: &str) -> Option<&Recipe> {
        self.recipes.iter().find(|r| r.id == id)
    }

    /// Saves a recipe (new or changed), as it is.
    pub fn put_recipe(&mut self, r: Recipe, now: i64) -> Result<(), Problem> {
        self.store
            .put(coll::RECIPE, &r.id, Value::Object(r.to_json()), now)?;
        self.recipes.retain(|x| x.id != r.id);
        self.recipes.insert(0, r);
        Ok(())
    }

    /// Takes a recipe off this phone altogether (someone else's no longer shared): no bin.
    pub fn forget_recipe(&mut self, id: &str) -> Result<(), Problem> {
        self.store.forget(coll::RECIPE, id)?;
        self.recipes.retain(|r| r.id != id);
        Ok(())
    }

    /// Moves a recipe to the bin.
    pub fn bin_recipe(&mut self, id: &str, now: i64) -> Result<(), Problem> {
        self.store.delete(coll::RECIPE, id, now)?;
        self.recipes.retain(|r| r.id != id);
        Ok(())
    }

    /// What's in the bin, newest first (the store's 30 days, from when each was really deleted).
    pub fn bin(&self) -> Result<Vec<Binned>, Problem> {
        Ok(self
            .store
            .bin(coll::RECIPE)?
            .into_iter()
            .filter_map(|s| {
                let o = s.data.as_object()?;
                Some(Binned {
                    recipe: Recipe::from_json(o, 0),
                    deleted: s.deleted_at.unwrap_or(0),
                })
            })
            .collect())
    }

    /// Brings a recipe back from the bin (one from the server comes back as your own).
    pub fn bring_back(&mut self, id: &str, now: i64) -> Result<Option<Recipe>, Problem> {
        let Some(b) = self.bin()?.into_iter().find(|b| b.recipe.id == id) else {
            return Ok(None);
        };
        self.store.put_back(coll::RECIPE, id)?;
        let r = b.restored();
        self.put_recipe(r.clone(), now)?;
        Ok(Some(r))
    }

    /// Empties the bin of what has waited 30 days (or everything). Returns how many went.
    pub fn empty_bin(&self, now: i64, all: bool) -> Result<usize, Problem> {
        Ok(self.store.empty_bin(now, all)?)
    }

    /// Writes the books as they now are (saved ones kept, gone ones forgotten).
    pub fn save_books(&mut self, books: Vec<Book>, now: i64) -> Result<(), Problem> {
        for old in &self.books {
            if !books.iter().any(|b| b.name == old.name) {
                self.store.forget(coll::BOOK, &old.name)?;
            }
        }
        for b in &books {
            if self.books.iter().find(|x| x.name == b.name) != Some(b) {
                self.store
                    .put(coll::BOOK, &b.name, Value::Object(b.to_json()), now)?;
            }
        }
        self.books = books;
        Ok(())
    }

    /// Writes the plan as it now is.
    pub fn save_plan(&mut self, plan: Vec<PlanEntry>, now: i64) -> Result<(), Problem> {
        for old in &self.plan {
            if !plan.iter().any(|e| e.id == old.id) {
                self.store.forget(coll::MEAL, &old.id)?;
            }
        }
        for e in &plan {
            if self.plan.iter().find(|x| x.id == e.id) != Some(e) {
                self.store
                    .put(coll::MEAL, &e.id, Value::Object(e.to_json()), now)?;
            }
        }
        self.plan = plan;
        Ok(())
    }

    /// Writes the cooking history as it now is.
    pub fn save_history(&mut self, history: Vec<Cooked>, now: i64) -> Result<(), Problem> {
        for old in &self.history {
            if !history.iter().any(|c| c.id == old.id) {
                self.store.forget(coll::COOKED, &old.id)?;
            }
        }
        for c in &history {
            if !self.history.contains(c) {
                self.store
                    .put(coll::COOKED, &c.id, Value::Object(c.to_json()), now)?;
            }
        }
        self.history = recipes::history::sorted(history);
        Ok(())
    }

    /// Writes the own shopping list as it now is.
    pub fn save_shop(&mut self, shop: Vec<ShopItem>, now: i64) -> Result<(), Problem> {
        for old in &self.shop {
            if !shop.iter().any(|i| i.id == old.id) {
                self.store.forget(coll::SHOP, &old.id)?;
            }
        }
        for i in &shop {
            if !self.shop.contains(i) {
                self.store
                    .put(coll::SHOP, &i.id, Value::Object(i.to_json()), now)?;
            }
        }
        self.shop = shop;
        Ok(())
    }

    /// Brings in a record from 0.20.4 (the takeover): as it was, with its bin date for one in the bin.
    pub fn take_in(
        &mut self,
        collection: &str,
        id: &str,
        data: Obj,
        deleted_at: Option<i64>,
    ) -> Result<(), Problem> {
        self.store.take_in(&TakenIn {
            collection: collection.to_string(),
            id: id.to_string(),
            rev: 0,
            deleted: deleted_at.is_some(),
            deleted_at,
            waiting: false,
            data: Value::Object(data),
        })?;
        Ok(())
    }

    /// Loads the lists again from the store (after a takeover).
    pub fn reload(self) -> Result<Kept, Problem> {
        let state = self.state.clone();
        let dir = self.dir.clone();
        drop(self);
        let mut k = Kept::open(&dir)?;
        k.state = state;
        Ok(k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use recipes::recipe::Ingredient;

    #[test]
    fn keeps_and_bins() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let r = Recipe {
            id: "r1".into(),
            name: "Soup".into(),
            ingredients: vec![Ingredient::line("1 onion")],
            remote: "x.r1".into(),
            owner: "Sam".into(),
            ..Recipe::default()
        };
        k.put_recipe(r.clone(), 1).unwrap();
        k.save_books(vec![Book::named("Nan")], 1).unwrap();
        let mut m = PlanEntry::new("m1", "2026-12-15", "dinner");
        m.recipe_id = "r1".into();
        k.save_plan(vec![m], 1).unwrap();
        k.state.told_bin = true;
        k.state.deletes.push(("recipes".into(), "x.a".into()));
        k.save_state().unwrap();
        drop(k);
        let mut k = Kept::open(dir.path()).unwrap();
        assert_eq!(k.recipe("r1").unwrap(), &r);
        assert_eq!(k.books.len(), 1);
        assert_eq!(k.plan.len(), 1);
        assert!(k.state.told_bin);
        assert_eq!(k.state.deletes.len(), 1);
        k.bin_recipe("r1", 1_000).unwrap();
        assert!(k.recipes.is_empty());
        assert_eq!(k.bin().unwrap()[0].deleted, 1_000);
        let back = k.bring_back("r1", 2_000).unwrap().unwrap();
        assert!(back.owner.is_empty() && back.remote.is_empty());
        assert_eq!(k.recipes.len(), 1);
        assert!(k.bin().unwrap().is_empty());
        k.save_plan(Vec::new(), 3).unwrap();
        drop(k);
        assert!(Kept::open(dir.path()).unwrap().plan.is_empty());
        assert!(Kept::open(dir.path()).unwrap().photo_file("../x").is_none());
    }
}
