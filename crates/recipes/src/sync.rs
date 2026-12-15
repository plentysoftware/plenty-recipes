//! Plenty Connect's records (0.20.4's `RecipesSync`), shapes unchanged so a Kotlin phone and a Rust phone share one
//! household (Standard §21.3): collections `recipes` and `mealplan`, pull cursors `recipes-v1` and `mealplan-v1`,
//! photos as files by hash (`photoFile`), a recipe's own sharing and its books' sharing for your other devices
//! (`ownShare`, `bookShares`), `null` to take nutrition or book sharing off on a 0.20.0 server, the local id of a
//! record from the server (`s` and 22 characters of its id's SHA-256), the plan record's `name` for the server's web
//! page, and how restoring finds "the same recipe". The round itself (Plenty Core's `plenty-sync`) is the app logic's.

use base64::Engine as _;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::books;
use crate::json::{self, Obj};
use crate::plan::slot_name;
use crate::recipe::{place, Book, PlanEntry, Recipe};

/// Recipes (and, through them, books).
pub const RECIPES: &str = "recipes";
/// The meal plan.
pub const PLAN: &str = "mealplan";
/// Where the recipes pull got to.
pub const PULL_RECIPES: &str = "recipes-v1";
/// Where the plan pull got to.
pub const PULL_PLAN: &str = "mealplan-v1";

/// A record from the server's id here: "s" and the first 22 characters of its SHA-256 in base64url.
///
/// ```
/// assert_eq!(recipes::sync::local_id("dev_abcdefgh.r1").len(), 23);
/// ```
pub fn local_id(server_id: &str) -> String {
    let h = Sha256::digest(server_id.as_bytes());
    let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(h);
    format!("s{}", b.chars().take(22).collect::<String>())
}

/// How a recipe of yours is shared on the server: as you picked (a household recipe at least the household), widened
/// by any shared book it's in.
pub fn share_of(r: &Recipe, shelf: &[Book]) -> String {
    let own = if r.place == place::FAMILY {
        if books::is_shared(&r.share) {
            r.share.clone()
        } else {
            "household".to_string()
        }
    } else if r.share.is_empty() {
        "private".to_string()
    } else {
        r.share.clone()
    };
    books::effective(&own, &r.books, shelf)
}

/// What the server keeps of a recipe: everything but how it's kept on this phone; for yours, its own sharing and its
/// books' sharing; its photo by the file's hash on the server.
pub fn recipe_data(r: &Recipe, photo_file: Option<&str>, shelf: &[Book]) -> Obj {
    let mut o = r.to_json();
    for k in [
        "share",
        "place",
        "owner",
        "viewOnly",
        "remote",
        "rev",
        "dirty",
        "pages",
        "photo",
        "favourite",
        "unsure",
    ] {
        o.remove(k);
    }
    if r.is_mine() {
        o.insert(
            "ownShare".into(),
            json!(if r.share.is_empty() {
                "private"
            } else {
                &r.share
            }),
        );
        let shares: Obj = r
            .books
            .iter()
            .filter_map(|n| shelf.iter().find(|b| &b.name == n))
            .map(|b| (b.name.clone(), json!(b.share)))
            .collect();
        if !shares.is_empty() {
            o.insert("bookShares".into(), Value::Object(shares));
        }
    }
    if let Some(h) = photo_file {
        o.insert("photoFile".into(), json!(h));
    }
    // a 0.20.0 server keeps fields that are left out (so an older app can't wipe them): null takes them off
    if r.nutrition.is_empty() {
        o.insert("nutrition".into(), Value::Null);
    }
    if r.is_mine() && !o.contains_key("bookShares") {
        o.insert("bookShares".into(), Value::Null);
    }
    o
}

/// What the server keeps of a meal: the day, slot, words (else the recipe's name), the recipe's server id when it's
/// on the server (`prefix` + its id for yours), serves, and the `name` the server's web page lists.
pub fn plan_data(e: &PlanEntry, r: Option<&Recipe>, prefix: &str) -> Obj {
    let words = if e.text.is_empty() {
        r.map(|r| r.name.clone()).unwrap_or_default()
    } else {
        e.text.clone()
    };
    let mut o = Obj::new();
    o.insert("day".into(), json!(e.day));
    o.insert("slot".into(), json!(e.slot));
    o.insert("text".into(), json!(words));
    if let Some(r) = r {
        // a recipe kept on this phone only isn't on the server: the meal goes up by its name alone
        if !r.remote.is_empty() || r.place != place::DEVICE {
            let id = if r.remote.is_empty() {
                format!("{prefix}{}", r.id)
            } else {
                r.remote.clone()
            };
            o.insert("recipe".into(), json!(id));
        }
    }
    if e.serves > 0 {
        o.insert("serves".into(), json!(e.serves));
    }
    o.insert(
        "name".into(),
        json!(format!("{} · {}: {words}", e.day, slot_name(&e.slot))),
    );
    o
}

/// Your recipes that go up as new records: yours, not from the server, not kept on this phone only.
pub fn goes_up(r: &Recipe) -> bool {
    r.remote.is_empty() && r.place != place::DEVICE
}

/// A change to a record that came from the server goes back up: yours from another device, or one you can edit.
pub fn edit_goes_up(r: &Recipe) -> bool {
    !r.remote.is_empty() && r.dirty && !r.view_only
}

/// A record pulled from the server.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// Its server id.
    pub id: String,
    /// Its revision.
    pub rev: i64,
    /// Whose it is (a person id, or "household").
    pub owner: String,
    /// How it's shared.
    pub share: String,
    /// Gone.
    pub deleted: bool,
    /// Its data.
    pub data: Option<Obj>,
}

/// Who's who, for a recipe from the server.
#[derive(Debug, Clone, PartialEq)]
pub struct People<'a> {
    /// This person's id.
    pub me: &'a str,
    /// Names by person id.
    pub names: &'a [(String, String)],
}

/// What happens to a recipe pulled from the server.
#[derive(Debug, Clone, PartialEq)]
pub enum RecipeDown {
    /// Nothing (changed here and not sent yet: yours goes up next and wins).
    Keep,
    /// Gone from the server: forget the copy here (no bin: it wasn't this phone's to bin).
    Forget(String),
    /// Save this copy; `photo_hash` is the photo to fetch when it isn't here yet; `book_shares` your books' sharing
    /// heard from your other devices.
    Save {
        /// The recipe to save (not touched: `modified` as it came).
        recipe: Box<Recipe>,
        /// The server's file hash of its photo, if it has one.
        photo_hash: Option<String>,
        /// Your books' sharing.
        book_shares: Vec<(String, String)>,
    },
}

/// A recipe pulled from the server, given the copy here (`known`, only when it came from this very record).
/// `household` and `someone` are the words for an owner who's the household or isn't known.
pub fn recipe_down(
    change: &Change,
    known: Option<&Recipe>,
    who: &People<'_>,
    household: &str,
    someone: &str,
) -> RecipeDown {
    let id = local_id(&change.id);
    let known = known.filter(|k| k.remote == change.id);
    let data = match (&change.data, change.deleted) {
        (Some(d), false) => d,
        _ => {
            return match known {
                Some(_) => RecipeDown::Forget(id),
                None => RecipeDown::Keep,
            }
        }
    };
    if known.is_some_and(|k| k.dirty) {
        return RecipeDown::Keep;
    }
    let theirs = Recipe::from_json(data, 0);
    let yours = change.owner == who.me;
    let own_share = if yours && data.contains_key("ownShare") {
        Some(json::text_or(data, "ownShare", "private"))
    } else {
        None
    };
    let share = own_share.clone().unwrap_or_else(|| change.share.clone());
    let book_shares: Vec<(String, String)> = if yours {
        data.get("bookShares")
            .and_then(Value::as_object)
            .map(|b| {
                b.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("private").to_string()))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let owner = if yours {
        String::new()
    } else if change.owner == "household" {
        household.to_string()
    } else {
        who.names
            .iter()
            .find(|(p, _)| *p == change.owner)
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| someone.to_string())
    };
    let mut books = theirs.books.clone();
    if !yours {
        for b in known.map(|k| k.books.clone()).unwrap_or_default() {
            if !books.contains(&b) {
                books.push(b);
            }
        }
    }
    let photo_hash = json::text(data, "photoFile");
    let mut r = theirs;
    r.id = id;
    r.photo = known.map(|k| k.photo.clone()).unwrap_or_default();
    r.remote = change.id.clone();
    r.rev = change.rev;
    r.dirty = false;
    r.owner = owner;
    r.place = if share.starts_with("household") {
        place::FAMILY.to_string()
    } else {
        place::ACCOUNT.to_string()
    };
    r.share = share;
    r.view_only = !yours && !books::can_edit(&change.share, &change.owner, who.me);
    r.favourite = known.is_some_and(|k| k.favourite);
    r.books = books;
    r.pages = known.map(|k| k.pages.clone()).unwrap_or_default();
    r.extra.remove("ownShare");
    r.extra.remove("bookShares");
    r.extra.remove("photoFile");
    RecipeDown::Save {
        recipe: Box::new(r),
        photo_hash: (!photo_hash.is_empty()).then_some(photo_hash),
        book_shares,
    }
}

/// A meal pulled from the server, given the plan here, which recipes are here (by id), and this device's id prefix.
/// Returns the new plan, or `None` when nothing changes.
pub fn plan_down(
    plan: &[PlanEntry],
    change: &Change,
    me: &str,
    names: &[(String, String)],
    my_prefix: &str,
    recipe_here: &dyn Fn(&str) -> bool,
) -> Option<Vec<PlanEntry>> {
    let known = plan
        .iter()
        .find(|e| e.remote == change.id)
        .or_else(|| plan.iter().find(|e| e.was == change.id));
    let d = match (&change.data, change.deleted) {
        (Some(d), false) => d,
        _ => {
            let k = known?;
            return Some(plan.iter().filter(|e| e.id != k.id).cloned().collect());
        }
    };
    if known.is_some_and(|k| k.dirty) {
        return None;
    }
    let reference = json::text(d, "recipe");
    let recipe_id = if reference.is_empty() {
        String::new()
    } else if let Some(mine) = reference.strip_prefix(my_prefix) {
        mine.to_string()
    } else {
        local_id(&reference)
    };
    let day = json::text(d, "day");
    if day.is_empty() {
        return None;
    }
    let mut e = PlanEntry::new(
        &known.map_or_else(|| local_id(&change.id), |k| k.id.clone()),
        &day,
        &json::text_or(d, "slot", crate::recipe::slot::DINNER),
    );
    e.recipe_id = if recipe_here(&recipe_id) {
        recipe_id
    } else {
        String::new()
    };
    e.text = json::text(d, "text");
    e.serves = json::int(d, "serves");
    e.from = if change.owner == me {
        "me".to_string()
    } else {
        names
            .iter()
            .find(|(p, _)| *p == change.owner)
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| "household".to_string())
    };
    e.remote = change.id.clone();
    e.rev = change.rev;
    let mut out: Vec<PlanEntry> = plan
        .iter()
        .filter(|x| x.id != e.id && x.remote != change.id)
        .cloned()
        .collect();
    out.push(e);
    Some(out)
}

/// After leaving a server: what came from it goes, what's yours stays (your other devices' recipes become this
/// phone's; your other devices' meals are kept with the record they were, so joining again doesn't double them).
/// Returns the recipe ids to forget.
pub fn forget(recipes: &mut [Recipe], plan: &mut Vec<PlanEntry>) -> Vec<String> {
    let gone: Vec<String> = recipes
        .iter()
        .filter(|r| !r.remote.is_empty() && !r.is_mine())
        .map(|r| r.id.clone())
        .collect();
    for r in recipes
        .iter_mut()
        .filter(|r| !r.remote.is_empty() && r.is_mine())
    {
        r.remote.clear();
        r.rev = 0;
        r.dirty = false;
    }
    plan.retain(|e| e.remote.is_empty() || e.from == "me");
    for e in plan.iter_mut().filter(|e| !e.remote.is_empty()) {
        e.was = std::mem::take(&mut e.remote);
        e.from.clear();
        e.rev = 0;
        e.dirty = false;
    }
    gone
}

/// The same recipe, for restoring: the same name (any case, spaces trimmed), and the same web page or the same
/// ingredients.
pub fn same_recipe(a: &Recipe, b: &Recipe) -> bool {
    if a.name.trim().to_lowercase() != b.name.trim().to_lowercase() {
        return false;
    }
    if !a.source_url.is_empty() && a.source_url == b.source_url {
        return true;
    }
    let lines = |r: &Recipe| {
        r.ingredients
            .iter()
            .map(|i| i.text.trim().to_lowercase())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
    };
    lines(a) == lines(b)
}

/// A delete waiting to go to the server (`recipes_remote_deletes.txt`'s lines: "collection id").
pub fn read_deletes(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        if let Some((c, id)) = l.split_once(' ') {
            let p = (c.to_string(), id.to_string());
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// A delete as the server takes it.
pub fn delete_change(collection: &str, id: &str) -> Obj {
    let mut c = Obj::new();
    c.insert("c".into(), json!(collection));
    c.insert("id".into(), json!(id));
    c.insert("base".into(), json!(0));
    c.insert("deleted".into(), json!(true));
    c
}

#[cfg(test)]
mod tests;
