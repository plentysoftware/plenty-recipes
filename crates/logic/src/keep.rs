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
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use recipes::bin::Binned;
use recipes::json::{self, Obj};
use recipes::recipe::{Book, Cooked, PlanEntry, Recipe, ShopItem};
use recipes::takeover::Scan;
use recipes::timers::Timer;
use serde_json::{json, Value};
use std::collections::BTreeMap;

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

/// A record this phone sent Plenty Connect as its own (0.20.4's `ConnectPush` state, `plenty_connect/<c>.json`):
/// its revision there, the hash of what was sent, and how it was shared.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Known {
    /// The server's revision.
    pub rev: i64,
    /// The hash of the data sent ("" sends it again on top of `rev`).
    pub hash: String,
    /// How it was shared.
    pub share: String,
}

/// This phone's own: never exported, never sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// Where the recipes pull got to (`recipes-v1`).
    pub since_recipes: i64,
    /// Where the plan pull got to (`mealplan-v1`).
    pub since_plan: i64,
    /// When the last sync finished (ms), or 0.
    pub last_sync: i64,
    /// The last sync's problem, in plain words.
    pub last_problem: Option<String>,
    /// How often to sync in the background (minutes).
    pub sync_minutes: i64,
    /// What this app sends: recipes (and books through them).
    pub send_recipes: bool,
    /// What this app sends: the meal plan.
    pub send_plan: bool,
    /// What this app sends: its settings (Plenty Core's settings copy).
    pub send_settings: bool,
    /// What this phone sent as its own, by collection, then server id.
    pub sent: BTreeMap<String, BTreeMap<String, Known>>,
    /// A big delete held for a second look (ms first seen), by collection (0.20.4's `.held`).
    pub held: BTreeMap<String, i64>,
    /// Backups: OFF, DAILY or WEEKLY (Plenty Core's page).
    pub backup_every: String,
    /// The folder backups go to (a tree address), if picked.
    pub backup_folder: Option<String>,
    /// A locked copy on Plenty Connect too.
    pub backup_to_connect: bool,
    /// When the last backup was made (ms).
    pub backup_last: i64,
    /// The last backup's problem.
    pub backup_problem: Option<String>,
    /// How many backups stay in the folder (the person's choice), else Plenty Core's.
    pub backup_keep: Option<usize>,
    /// Cooking's step text size: 0 Normal, 1 Large, 2 Larger (handover §6.1, this phone's own).
    pub text_size: i64,
}

impl Default for Own {
    fn default() -> Self {
        Own {
            since_recipes: 0,
            since_plan: 0,
            last_sync: 0,
            last_problem: None,
            sync_minutes: 15,
            send_recipes: true,
            send_plan: true,
            send_settings: true,
            sent: BTreeMap::new(),
            held: BTreeMap::new(),
            backup_every: "OFF".into(),
            backup_folder: None,
            backup_to_connect: false,
            backup_last: 0,
            backup_problem: None,
            backup_keep: None,
            text_size: 0,
        }
    }
}

impl Own {
    fn to_json(&self) -> Value {
        let sent: serde_json::Map<String, Value> = self
            .sent
            .iter()
            .map(|(c, m)| {
                (
                    c.clone(),
                    Value::Object(
                        m.iter()
                            .map(|(id, k)| {
                                (id.clone(), json!({"r": k.rev, "h": k.hash, "s": k.share}))
                            })
                            .collect(),
                    ),
                )
            })
            .collect();
        json!({
            "since_recipes": self.since_recipes,
            "since_plan": self.since_plan,
            "last_sync": self.last_sync,
            "last_problem": self.last_problem,
            "sync_minutes": self.sync_minutes,
            "send_recipes": self.send_recipes,
            "send_plan": self.send_plan,
            "send_settings": self.send_settings,
            "sent": sent,
            "held": self.held,
            "backup_every": self.backup_every,
            "backup_folder": self.backup_folder,
            "backup_to_connect": self.backup_to_connect,
            "backup_last": self.backup_last,
            "backup_problem": self.backup_problem,
            "backup_keep": self.backup_keep,
            "text_size": self.text_size,
        })
    }

    fn from_json(p: &Value) -> Own {
        let d = Own::default();
        let b = |k: &str, v: bool| p.get(k).and_then(Value::as_bool).unwrap_or(v);
        let i = |k: &str, v: i64| p.get(k).and_then(Value::as_i64).unwrap_or(v);
        let s = |k: &str| {
            p.get(k)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        Own {
            since_recipes: i("since_recipes", 0),
            since_plan: i("since_plan", 0),
            last_sync: i("last_sync", 0),
            last_problem: s("last_problem"),
            sync_minutes: i("sync_minutes", d.sync_minutes),
            send_recipes: b("send_recipes", true),
            send_plan: b("send_plan", true),
            send_settings: b("send_settings", true),
            sent: p
                .get("sent")
                .and_then(Value::as_object)
                .map(|o| o.iter().map(|(c, m)| (c.clone(), known_of(m))).collect())
                .unwrap_or_default(),
            held: p
                .get("held")
                .and_then(Value::as_object)
                .map(|o| {
                    o.iter()
                        .filter_map(|(c, v)| v.as_i64().map(|n| (c.clone(), n)))
                        .collect()
                })
                .unwrap_or_default(),
            backup_every: s("backup_every").unwrap_or(d.backup_every),
            backup_folder: s("backup_folder"),
            backup_to_connect: b("backup_to_connect", false),
            backup_last: i("backup_last", 0),
            backup_problem: s("backup_problem"),
            backup_keep: p
                .get("backup_keep")
                .and_then(Value::as_u64)
                .and_then(|n| usize::try_from(n).ok()),
            text_size: i("text_size", 0).clamp(0, 2),
        }
    }
}

/// What was sent, as 0.20.4's `ConnectPush` writes it: `{"<server id>": {"r": rev, "h": hash, "s": share}}`.
pub fn known_of(v: &Value) -> BTreeMap<String, Known> {
    v.as_object()
        .map(|o| {
            o.iter()
                .map(|(id, k)| {
                    (
                        id.clone(),
                        Known {
                            rev: k.get("r").and_then(Value::as_i64).unwrap_or(0),
                            hash: k.get("h").and_then(Value::as_str).unwrap_or("").to_string(),
                            share: k
                                .get("s")
                                .and_then(Value::as_str)
                                .unwrap_or("private")
                                .to_string(),
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default()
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
    /// The shared settings (look, accessibility, region, screenshots, the bin): Plenty Core's.
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// This phone's own (Plenty Connect's place, Backups, cooking's text size).
    pub own: Own,
    /// First open is done.
    pub welcomed: bool,
    /// The person has answered the shopping list's first question (Home Assistant or the own list).
    pub shop_asked: bool,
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
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "phone": self.own.to_json(),
            "welcomed": self.welcomed,
            "shop_asked": self.shop_asked,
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
            shared: o
                .get("Prefs")
                .and_then(Value::as_object)
                .map(Shared::from_prefs)
                .unwrap_or_default(),
            lock: o
                .get("lock")
                .and_then(Value::as_object)
                .map(Lock::from_prefs)
                .unwrap_or_default(),
            own: Own::from_json(o.get("phone").unwrap_or(&Value::Null)),
            welcomed: json::flag(o, "welcomed"),
            shop_asked: json::flag(o, "shop_asked"),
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

    /// Puts a recipe from a backup's bin back in the bin with when it was deleted: never live, never over a recipe
    /// here with its id (live or binned). Whether it went in.
    pub fn bin_from_backup(&self, r: &Recipe, deleted: i64, now: i64) -> Result<bool, Problem> {
        if r.id.is_empty() || self.store.get(coll::RECIPE, &r.id)?.is_some() {
            return Ok(false);
        }
        self.store
            .put(coll::RECIPE, &r.id, Value::Object(r.to_json()), now)?;
        if let Err(e) = self.store.delete(coll::RECIPE, &r.id, deleted) {
            // never left live
            let _ = self.store.forget(coll::RECIPE, &r.id);
            return Err(e.into());
        }
        Ok(true)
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
