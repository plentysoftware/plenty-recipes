//! Sync with another device and through a folder (0.20.4's `RecipesPhoneSync`): the records, in the same shapes so
//! a Kotlin phone and a Rust phone pair (Standard §21.3). Two collections with Plenty Connect's names: `recipes`
//! holds recipes and books (`kind` "book", id `book.<name>`), `mealplan` holds meals (`kind` "meal", naming their
//! recipe in `recipe`) and the own shopping list (`kind` "shop"). A record has the same id on both devices; photos
//! travel as files by SHA-256 (`photoHash`, `photoSize`), and one still on its way is named `h_<hash>.jpg`.

use serde_json::{json, Value};

use crate::json::{self, Obj};
use crate::recipe::{book_kind, is_safe_name, place, slot, Book, PlanEntry, Recipe, ShopItem};

/// A book record's kind.
pub const BOOK: &str = "book";
/// A meal record's kind.
pub const MEAL: &str = "meal";
/// A shopping record's kind.
pub const SHOP: &str = "shop";
/// A book's id: its name, behind this.
pub const BOOK_ID: &str = "book.";
/// A photo on its way from the other device is named after its hash until it arrives.
pub const FROM_HASH: &str = "h_";
/// The biggest photo taken from another device (25 MB).
pub const MAX_PHOTO: u64 = 25 * 1024 * 1024;

/// A photo's hash as Plenty Core's files carry them: 43 base64url characters (SHA-256).
pub fn is_hash(h: &str) -> bool {
    h.len() == 43
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The name a photo from the other device has while it's on its way (and after, as 0.20.4 keeps it).
pub fn arriving_name(hash: &str) -> String {
    format!("{FROM_HASH}{hash}.jpg")
}

/// The hash in a photo's name, when it came from another device.
pub fn hash_in_name(name: &str) -> Option<&str> {
    name.strip_prefix(FROM_HASH)?
        .strip_suffix(".jpg")
        .filter(|h| is_hash(h))
}

/// A recipe of yours, not kept on this phone only, that Plenty Connect isn't already keeping in step.
pub fn recipe_syncs(r: &Recipe, connect_keeps: bool) -> bool {
    r.is_mine() && r.place != place::DEVICE && !connect_keeps
}

/// A meal you put on the plan (here or on your other device), when Plenty Connect isn't already keeping the plan.
pub fn meal_syncs(e: &PlanEntry, connect_keeps: bool) -> bool {
    (e.from.is_empty() || e.from == "me") && !connect_keeps
}

/// A recipe as it goes to the other device: everything but how it's kept on this phone (its keys in A to Z order),
/// its photo by hash and size.
pub fn recipe_record(r: &Recipe, photo: Option<(&str, u64)>) -> Obj {
    let mut o = r.to_json();
    for k in [
        "owner", "viewOnly", "remote", "rev", "dirty", "pages", "photo",
    ] {
        o.remove(k);
    }
    let mut keys: Vec<(String, Value)> = o.into_iter().collect();
    keys.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out: Obj = keys.into_iter().map(|(k, v)| (k, sorted(v))).collect();
    if let Some((h, size)) = photo {
        out.insert("photoHash".into(), json!(h));
        if size > 0 {
            out.insert("photoSize".into(), json!(size));
        }
    }
    out
}

fn sorted(v: Value) -> Value {
    match v {
        Value::Object(o) => {
            let mut keys: Vec<(String, Value)> = o.into_iter().collect();
            keys.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(keys.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(a) => Value::Array(a.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// A book's record.
pub fn book_record(b: &Book) -> Obj {
    let mut o = Obj::new();
    o.insert("kind".into(), json!(BOOK));
    o.insert("name".into(), json!(b.name));
    o.insert("bookKind".into(), json!(b.kind));
    o.insert("pages".into(), json!(b.pages));
    o.insert("share".into(), json!(b.share));
    o
}

/// A meal's record.
pub fn meal_record(e: &PlanEntry) -> Obj {
    let mut o = Obj::new();
    o.insert("kind".into(), json!(MEAL));
    o.insert("id".into(), json!(e.id));
    o.insert("day".into(), json!(e.day));
    o.insert("slot".into(), json!(e.slot));
    if !e.recipe_id.is_empty() {
        o.insert("recipe".into(), json!(e.recipe_id));
    }
    o.insert("text".into(), json!(e.text));
    if e.serves > 0 {
        o.insert("serves".into(), json!(e.serves));
    }
    o
}

/// A shopping item's record.
pub fn shop_record(i: &ShopItem) -> Obj {
    let mut o = Obj::new();
    o.insert("kind".into(), json!(SHOP));
    o.insert("id".into(), json!(i.id));
    o.insert("name".into(), json!(i.name));
    o.insert("done".into(), json!(i.done));
    o.insert("added".into(), json!(i.added));
    o
}

/// A record's kind ("" for a recipe).
pub fn kind_of(d: &Obj) -> String {
    match d.get("kind") {
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    }
}

fn str_of(d: &Obj, k: &str) -> Option<String> {
    match d.get(k) {
        Some(Value::String(s)) => Some(s.clone()),
        _ => None,
    }
}

/// An id from another device that's fit to keep: 1 to 80 letters, numbers, `_ . -`, and not a book's.
pub fn ok_id(id: &str) -> bool {
    (1..=80).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        && !id.starts_with(BOOK_ID)
}

/// A recipe from the other device, kept here with this phone's own details (its server copy, its scanned pages).
/// `local_id` is its id here when it's known; `photo_name` names its photo from the hash. `None` when it holds
/// nothing (no name, no ingredients).
pub fn recipe_from(
    local_id: Option<&str>,
    data: &Obj,
    here: Option<&Recipe>,
    photo_name: &dyn Fn(&str) -> String,
    new_id: &mut dyn FnMut() -> String,
) -> Option<Recipe> {
    let mut r = Recipe::from_json(data, 0);
    if r.name.trim().is_empty() && r.ingredients.is_empty() {
        return None;
    }
    r.id = local_id
        .map(str::to_string)
        .or_else(|| str_of(data, "id").filter(|i| ok_id(i)))
        .unwrap_or_else(new_id);
    let hash = str_of(data, "photoHash").filter(|h| is_hash(h));
    r.photo = hash.map(|h| photo_name(&h)).unwrap_or_default();
    r.pages = here.map(|h| h.pages.clone()).unwrap_or_default();
    r.owner.clear();
    r.view_only = false;
    r.remote = here.map(|h| h.remote.clone()).unwrap_or_default();
    r.rev = here.map_or(0, |h| h.rev);
    // one that's also on your server (Plenty Connect was off for recipes) goes back up changed
    r.dirty = here.is_some_and(|h| !h.remote.is_empty());
    r.place = if r.place == place::FAMILY {
        place::FAMILY.to_string()
    } else {
        place::ACCOUNT.to_string()
    };
    if r.share.is_empty() {
        r.share = "private".to_string();
    }
    r.extra.remove("photoHash");
    r.extra.remove("photoSize");
    Some(r)
}

/// A book from the other device; `None` without a fit name.
pub fn book_from(data: &Obj) -> Option<Book> {
    let name = str_of(data, "name")?.trim().to_string();
    if name.is_empty() || name.chars().count() > 200 {
        return None;
    }
    let kind = str_of(data, "bookKind")
        .filter(|k| [book_kind::MINE, book_kind::SCANNED, book_kind::PDF].contains(&k.as_str()))
        .unwrap_or_else(|| book_kind::MINE.to_string());
    let pages = match data.get("pages") {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0).clamp(0, 100_000),
        _ => 0,
    };
    let share = str_of(data, "share")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "private".to_string());
    Some(Book {
        name,
        kind,
        pages,
        share,
        extra: Obj::new(),
    })
}

fn is_day(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// A meal from the other device, given the plan here and which recipes are here. `None` when it isn't a meal, or
/// nothing changes.
pub fn meal_from(
    local_id: Option<&str>,
    data: &Obj,
    plan: &[PlanEntry],
    recipe_here: &dyn Fn(&str) -> bool,
    new_id: &mut dyn FnMut() -> String,
) -> Option<PlanEntry> {
    let day = str_of(data, "day").filter(|d| is_day(d))?;
    let s = str_of(data, "slot")
        .filter(|s| slot::ALL.contains(&s.as_str()))
        .unwrap_or_else(|| slot::DINNER.to_string());
    let recipe = str_of(data, "recipe")
        .filter(|r| recipe_here(r))
        .unwrap_or_default();
    let text = json::take(&str_of(data, "text").unwrap_or_default(), 500);
    let serves = match data.get("serves") {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0).clamp(0, 1000),
        _ => 0,
    };
    let here = local_id.and_then(|id| plan.iter().find(|e| e.id == id));
    let e = match here {
        Some(h) => {
            let mut e = h.clone();
            e.day = day;
            e.slot = s;
            e.recipe_id = recipe;
            e.text = text;
            e.serves = serves;
            e.dirty = !h.remote.is_empty();
            e
        }
        None => {
            let id = str_of(data, "id")
                .filter(|i| ok_id(i) && !plan.iter().any(|p| &p.id == i))
                .unwrap_or_else(new_id);
            let mut e = PlanEntry::new(&id, &day, &s);
            e.recipe_id = recipe;
            e.text = text;
            e.serves = serves;
            e
        }
    };
    if here == Some(&e) {
        return None;
    }
    Some(e)
}

/// A shopping item from the other device; `None` without a name, or when nothing changes.
pub fn shop_from(
    local_id: Option<&str>,
    data: &Obj,
    list: &[ShopItem],
    now: i64,
    new_id: &mut dyn FnMut() -> String,
) -> Option<ShopItem> {
    let name = json::take(str_of(data, "name")?.trim(), 200);
    if name.is_empty() {
        return None;
    }
    let here = local_id.and_then(|id| list.iter().find(|i| i.id == id));
    let id = here.map(|h| h.id.clone()).unwrap_or_else(|| {
        str_of(data, "id")
            .filter(|i| ok_id(i) && !list.iter().any(|x| &x.id == i))
            .unwrap_or_else(new_id)
    });
    let item = ShopItem {
        id,
        name,
        done: matches!(data.get("done"), Some(Value::Bool(true))),
        added: match data.get("added") {
            Some(Value::Number(n)) => n.as_i64().unwrap_or(now),
            _ => now,
        },
        rev: 0,
    };
    if here == Some(&item) {
        return None;
    }
    Some(item)
}

/// A photo name another device sent that's fit to use here (only ever the app's own kind of name).
pub fn fit_photo_name(name: &str) -> bool {
    is_safe_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Ingredient;

    fn hash() -> String {
        "A".repeat(43)
    }

    #[test]
    fn recipe_goes_without_this_phones_own_details() {
        // PhoneSyncTest.recipeGoesWithoutThisPhonesOwnDetails
        let r = Recipe {
            id: "r1".into(),
            name: "Pavlova".into(),
            ingredients: vec![Ingredient::line("4 egg whites")],
            photo: "abc.jpg".into(),
            pages: vec!["p1.jpg".into()],
            remote: "dev.r1".into(),
            rev: 3,
            dirty: true,
            favourite: true,
            nutrition: vec![("calories".into(), "320 kcal".into())],
            ..Recipe::default()
        };
        let h = hash();
        let d = recipe_record(&r, Some((&h, 1234)));
        for k in [
            "remote", "rev", "dirty", "pages", "photo", "owner", "viewOnly",
        ] {
            assert!(!d.contains_key(k), "{k}");
        }
        assert_eq!(d["name"], "Pavlova");
        assert_eq!(d["photoHash"], h.as_str());
        assert_eq!(d["photoSize"], 1234);
        assert!(d.contains_key("favourite") && d.contains_key("nutrition"));
        assert_eq!(d, recipe_record(&r, Some((&h, 1234))));
        let keys: Vec<&String> = d.keys().filter(|k| !k.starts_with("photo")).collect();
        let mut sorted_keys = keys.clone();
        sorted_keys.sort();
        assert_eq!(keys, sorted_keys);
    }

    #[test]
    fn recipe_from_the_other_device_keeps_this_phones_details() {
        // PhoneSyncTest.recipeFromTheOtherPhoneKeepsThisPhonesDetails
        let h = hash();
        let theirs = recipe_record(
            &Recipe {
                id: "r1".into(),
                name: "Pavlova".into(),
                ingredients: vec![Ingredient::line("4 egg whites")],
                place: place::DEVICE.into(),
                ..Recipe::default()
            },
            Some((&h, 10)),
        );
        let here = Recipe {
            id: "r1".into(),
            name: "Old".into(),
            pages: vec!["p1.jpg".into()],
            remote: "dev.r1".into(),
            rev: 7,
            ..Recipe::default()
        };
        let mut new_id = || "fresh".to_string();
        let r = recipe_from(
            Some("r1"),
            &theirs,
            Some(&here),
            &|x| arriving_name(x),
            &mut new_id,
        )
        .unwrap();
        assert_eq!(r.id, "r1");
        assert_eq!(r.name, "Pavlova");
        assert_eq!(r.pages, ["p1.jpg"]);
        assert_eq!((r.remote.as_str(), r.rev), ("dev.r1", 7));
        assert!(r.dirty);
        assert_eq!(r.photo, format!("h_{h}.jpg"));
        assert_eq!(r.place, place::ACCOUNT);
        assert!(!r.to_json().contains_key("photoHash"));
        assert_eq!(
            recipe_from(None, &theirs, None, &|_| String::new(), &mut new_id)
                .unwrap()
                .id,
            "r1"
        );
        let empty = recipe_record(
            &Recipe {
                name: " ".into(),
                ..Recipe::default()
            },
            None,
        );
        assert!(recipe_from(None, &empty, None, &|_| String::new(), &mut new_id).is_none());
        assert_eq!(hash_in_name(&format!("h_{h}.jpg")), Some(h.as_str()));
        assert_eq!(hash_in_name("abc.jpg"), None);
    }

    #[test]
    fn what_syncs() {
        // PhoneSyncTest.whatSyncs
        let mine = Recipe {
            name: "Mine".into(),
            ..Recipe::default()
        };
        assert!(recipe_syncs(&mine, false));
        assert!(!recipe_syncs(&mine, true));
        assert!(!recipe_syncs(
            &Recipe {
                place: place::DEVICE.into(),
                ..mine.clone()
            },
            false
        ));
        assert!(!recipe_syncs(
            &Recipe {
                owner: "Sarah".into(),
                ..mine
            },
            false
        ));
        let mut e = PlanEntry::new("m", "2026-12-06", slot::DINNER);
        assert!(meal_syncs(&e, false));
        e.from = "me".into();
        assert!(meal_syncs(&e, false));
        e.from = "Sarah".into();
        assert!(!meal_syncs(&e, false));
        e.from.clear();
        assert!(!meal_syncs(&e, true));
    }

    #[test]
    fn kinds_of_record() {
        // PhoneSyncTest.kindsOfRecord
        assert_eq!(kind_of(&book_record(&Book::named("Dinners"))), BOOK);
        let mut m = PlanEntry::new("m1", "2026-12-06", slot::LUNCH);
        m.recipe_id = "r1".into();
        let meal = meal_record(&m);
        assert_eq!(kind_of(&meal), MEAL);
        assert_eq!(meal["recipe"], "r1");
        let i = ShopItem {
            id: "i".into(),
            name: "Milk".into(),
            done: false,
            added: 1,
            rev: 0,
        };
        assert_eq!(kind_of(&shop_record(&i)), SHOP);
    }

    #[test]
    fn reading_from_the_other_device() {
        let mut n = 0;
        let mut new_id = || {
            n += 1;
            format!("n{n}")
        };
        let b = book_from(&book_record(&Book {
            name: "Nan".into(),
            kind: "pdf".into(),
            pages: 12,
            share: "household".into(),
            extra: Obj::new(),
        }))
        .unwrap();
        assert_eq!(
            (b.kind.as_str(), b.pages, b.share.as_str()),
            ("pdf", 12, "household")
        );
        assert!(book_from(&json::object(r#"{"kind":"book","name":"  "}"#).unwrap()).is_none());
        let odd = book_from(
            &json::object(r#"{"kind":"book","name":"X","bookKind":"weird","pages":-5}"#).unwrap(),
        )
        .unwrap();
        assert_eq!(
            (odd.kind.as_str(), odd.pages, odd.share.as_str()),
            ("mine", 0, "private")
        );
        let here = |id: &str| id == "r1";
        let d = json::object(r#"{"kind":"meal","id":"m9","day":"2026-12-06","slot":"brunch","recipe":"r1","text":"Eggs","serves":2}"#).unwrap();
        let e = meal_from(None, &d, &[], &here, &mut new_id).unwrap();
        assert_eq!(
            (
                e.id.as_str(),
                e.slot.as_str(),
                e.recipe_id.as_str(),
                e.serves
            ),
            ("m9", "dinner", "r1", 2)
        );
        assert!(meal_from(Some("m9"), &d, std::slice::from_ref(&e), &here, &mut new_id).is_none());
        assert!(meal_from(
            None,
            &json::object(r#"{"day":"6/12/2026"}"#).unwrap(),
            &[],
            &here,
            &mut new_id
        )
        .is_none());
        let s = shop_from(
            None,
            &json::object(r#"{"kind":"shop","id":"../x","name":" Milk ","done":true,"added":5}"#)
                .unwrap(),
            &[],
            9,
            &mut new_id,
        )
        .unwrap();
        assert_eq!(
            (s.id.as_str(), s.name.as_str(), s.done, s.added),
            ("n1", "Milk", true, 5)
        );
        assert!(ok_id("abc-1.2_3") && !ok_id("book.x") && !ok_id("") && !ok_id("a/b"));
        assert!(is_hash(&hash()) && !is_hash("short"));
    }
}
