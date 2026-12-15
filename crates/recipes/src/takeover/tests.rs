//! The takeover, with files shaped as 0.20.4 writes them (Android's `JSONObject`: one-space indents, `\/` in
//! addresses), in `testdata/takeover-0.20.4/`.

use super::*;
use crate::bin::DAYS;

const DIR: &str = "testdata/takeover-0.20.4";

fn read(name: &str) -> String {
    std::fs::read_to_string(format!("{}/{DIR}/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn a_recipe_with_every_field() {
    let r = recipe(&read("recipe-7d2c.json"), "7d2c", 0).unwrap();
    assert_eq!(r.id, "7d2c1e4a-1b2c-4d3e-8f90-0a1b2c3d4e5f");
    assert_eq!(r.ingredients.len(), 5);
    assert!(r.ingredients[0].heading && r.ingredients[3].heading);
    assert_eq!(r.source_url, "https://www.example.com/pumpkin-soup");
    assert_eq!((r.photo.as_str(), r.pages.len()), ("3f9c2a1b-7d4.jpg", 1));
    assert_eq!(
        (r.remote.as_str(), r.rev),
        ("dev_abcdefgh.7d2c1e4a-1b2c-4d3e-8f90-0a1b2c3d4e5f", 12)
    );
    assert_eq!(r.unsure, [2]);
    assert_eq!(r.nutrition.len(), 2);
    assert!(r.favourite);
    // written back, every field is there (unknown ones too), and it reads the same
    let back = Recipe::from_json(&r.to_json(), 0);
    assert_eq!(back, r);
    assert_eq!(r.to_json()["aFutureField"], "kept");
    // a file without an id takes its name; a broken file is left out
    assert_eq!(recipe(r#"{"name":"x"}"#, "abc", 5).unwrap().id, "abc");
    assert!(recipe("{broken", "x", 0).is_none());
}

#[test]
fn the_bin_keeps_its_own_days() {
    let b = binned(&read("bin-old.json"), "old1").unwrap();
    assert_eq!(b.deleted, 1_765_200_000_000);
    assert!(!b.recipe.to_json().contains_key("deleted"));
    assert_eq!(b.goes_at(), 1_765_200_000_000 + DAYS * 86_400_000);
}

#[test]
fn books_plan_history_shopping_hashes_timers() {
    let bs = books(&read("books.json"));
    assert_eq!(bs.len(), 2);
    assert_eq!(bs[0].share, "household");
    assert_eq!(bs[1].share, "private");
    let mut n = 0;
    let mut id = || {
        n += 1;
        format!("new{n}")
    };
    let p = plan(&read("plan.json"), &mut id);
    assert_eq!(p.len(), 3);
    assert_eq!((p[1].from.as_str(), p[1].rev), ("Emily", 4));
    assert_eq!(p[2].id, "new1");
    let h = history(&read("history.json"), &mut id);
    assert_eq!(h[0].id, "c2");
    let s = crate::shopping::read_here(&read("shopping_here.json"));
    assert_eq!(s.len(), 2);
    assert!(s[1].done);
    assert_eq!(
        photo_map(&read("recipes_photo_hashes.json")),
        vec![("3f9c2a1b-7d4.jpg".to_string(), "sha256-abc".to_string())]
    );
    let t = crate::timers::read_list(&read("timers.json"));
    assert_eq!(t.len(), 1);
    assert!(t[0].running);
}

#[test]
fn a_kept_scan_is_still_there() {
    let scan = Scan::from_json(&read("session.json")).unwrap();
    assert_eq!(scan.book, "Nan's folder");
    assert_eq!(scan.pages.len(), 2);
    assert_eq!(scan.unread(), 1);
    assert_eq!(
        scan.pages[0].text.as_deref(),
        Some("Pumpkin soup\nServes 6")
    );
    assert_eq!(scan.found.len(), 1);
    assert_eq!(scan.photos(), ["a1b2c3d4-e5f.jpg"]);
    let again = Scan::from_json(&serde_json::Value::Object(scan.to_json()).to_string()).unwrap();
    assert_eq!(again, scan);
    assert!(Scan::from_json("nope").is_none());
    assert!(Scan::default().is_empty());
}

#[test]
fn settings_files() {
    // 0.20.4's prefs read by Plenty Core's reader, then Amounts' move
    let xml = read("plenty_recipes.xml");
    assert!(xml.contains("units"));
    let mut prefs = Obj::new();
    prefs.insert("units".into(), serde_json::json!("metric"));
    prefs.insert("sort".into(), serde_json::json!("cooked"));
    assert_eq!(
        crate::settings::move_units(&mut prefs, true, false),
        crate::settings::FormatUnits::Leave
    );
    assert_eq!(prefs["convert"], true);
    let all = crate::settings::with_defaults(crate::settings::RECIPES, &prefs);
    assert_eq!(all["sort"], "cooked");
}
