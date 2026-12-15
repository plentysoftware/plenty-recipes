use super::*;
use crate::json::object;
use serde_json::json;

fn round_trip(r: &Recipe) -> Recipe {
    Recipe::from_json(&r.to_json(), 0)
}

#[test]
fn recipe_json_round_trip() {
    // ParsersTest.recipeJsonRoundTrip
    let r = Recipe {
        id: "x1".into(),
        name: "X".into(),
        ingredients: vec![Ingredient::heading("Sauce"), Ingredient::line("1 egg")],
        steps: vec!["Mix.".into()],
        effort: Some(Effort::Easy),
        books: vec!["Nan".into()],
        unsure: vec![1],
        created: 5,
        modified: 6,
        ..Recipe::default()
    };
    assert_eq!(round_trip(&r), r);
    // SyncPartsTest.recipeRoundTrip
    let s = Recipe {
        id: "a".into(),
        name: "Anzac biscuits".into(),
        ingredients: vec![
            Ingredient::heading("Biscuits"),
            Ingredient::line("1 cup rolled oats"),
        ],
        steps: vec!["Mix.".into(), "Bake.".into()],
        yield_text: "Makes 24".into(),
        remote: "dev_x.1".into(),
        rev: 3,
        dirty: true,
        owner: "Sam".into(),
        view_only: true,
        ..Recipe::default()
    };
    assert_eq!(round_trip(&s), s);
}

#[test]
fn written_as_0_20_4_writes() {
    let r = Recipe {
        id: "r1".into(),
        name: "Soup".into(),
        ingredients: vec![Ingredient::heading("Base"), Ingredient::line("1 onion")],
        created: 1,
        modified: 2,
        ..Recipe::default()
    };
    let o = Value::Object(r.to_json());
    assert_eq!(
        o.to_string(),
        r###"{"v":1,"id":"r1","name":"Soup","ingredients":["## Base","1 onion"],"steps":[],"created":1,"modified":2,"share":"private","place":"account"}"###
    );
}

#[test]
fn unknown_fields_kept_and_odd_values_forgiven() {
    let o = object(r#"{"id":"r","name":"Pav","serves":"6","prepMinutes":10.0,"futureField":{"a":1},"favourite":"true","tags":["x",null," "]}"#).unwrap();
    let r = Recipe::from_json(&o, 99);
    assert_eq!(r.serves, 6);
    assert_eq!(r.prep_minutes, 10);
    assert!(r.favourite);
    assert_eq!(r.tags, ["x"]);
    assert_eq!(r.created, 99);
    assert_eq!(r.to_json()["futureField"], json!({"a":1}));
}

#[test]
fn photo_names_never_reach_outside_the_photos_folder() {
    // PhoneSyncTest.photoNamesNeverReachOutsideThePhotosFolder
    let hash = "A".repeat(43);
    assert!(is_safe_name("3f9c2a1b7d4e.jpg"));
    assert!(is_safe_name(&format!("h_{hash}.jpg")));
    assert!(!is_safe_name("../shared_prefs/Prefs.xml"));
    assert!(!is_safe_name("photos/a.jpg"));
    assert!(!is_safe_name(".."));
    assert!(!is_safe_name(""));
    let r = Recipe::from_json(
        &object(r#"{"name":"x","photo":"../../databases/a","pages":["ok.jpg","../b"]}"#).unwrap(),
        0,
    );
    assert_eq!(r.photo, "");
    assert_eq!(r.pages, ["ok.jpg"]);
    let w = Recipe::from_json(
        &object(r#"{"name":"x","photo":"remote:https://example.com/a.jpg"}"#).unwrap(),
        0,
    );
    assert_eq!(w.photo, "remote:https://example.com/a.jpg");
}

#[test]
fn nutrition() {
    // UpdateTest.nutrition
    assert_eq!(nutrition::tidy(nutrition::ENERGY, "320"), "320 kcal");
    assert_eq!(nutrition::tidy("protein", " 12 "), "12 g");
    assert_eq!(
        nutrition::tidy(nutrition::ENERGY, "320 calories"),
        "320 kcal"
    );
    assert_eq!(nutrition::tidy("sodium", "410"), "410 mg");
    assert_eq!(nutrition::tidy("fat", "  "), "");
    let r = Recipe {
        name: "Soup".into(),
        nutrition: vec![
            ("calories".into(), "320 kcal".into()),
            ("protein".into(), "12 g".into()),
        ],
        ..Recipe::default()
    };
    assert_eq!(round_trip(&r).nutrition, r.nutrition);
    let odd = Recipe::from_json(
        &object(r#"{"name":"x","nutrition":{"vibes":"high"}}"#).unwrap(),
        0,
    );
    assert!(odd.nutrition.is_empty());
}

#[test]
fn books_plan_cooked_items() {
    // UpdateTest.bookJsonKeepsSharing
    let b = Book {
        name: "Sunday roasts".into(),
        kind: "mine".into(),
        pages: 0,
        share: "household:view".into(),
        extra: Obj::new(),
    };
    assert_eq!(Book::from_json(&b.to_json()), b);
    assert_eq!(
        Book::from_json(&object(r#"{"name":"Old"}"#).unwrap()).share,
        "private"
    );
    assert!(!Book::named("A").to_json().contains_key("share"));
    // SyncPartsTest.planEntryKeepsItsServerVersion
    let mut e = PlanEntry::new("p", "2026-12-05", slot::DINNER);
    e.text = "Leftovers".into();
    e.from = "me".into();
    e.remote = "dev_abcdefgh.1".into();
    e.rev = 42;
    e.dirty = true;
    assert_eq!(PlanEntry::from_json(&e.to_json()), e);
    let mut kept = PlanEntry::new("k", "2026-12-06", slot::LUNCH);
    kept.was = "dev_abcdefgh.2".into();
    assert_eq!(PlanEntry::from_json(&kept.to_json()), kept);
    let old = PlanEntry::from_json(&object(r#"{"id":"x","day":"2026-12-05","slot":"lunch","recipe":"","text":"Soup","serves":0,"from":"","remote":""}"#).unwrap());
    assert_eq!((old.rev, old.dirty, old.was.as_str()), (0, false, ""));
    // UpdateTest.cookedJson
    let c = Cooked {
        id: "c".into(),
        recipe_id: "r1".into(),
        name: "Soup".into(),
        at: 1_700_000_000_000,
        serves: 4,
    };
    assert_eq!(Cooked::from_json(&c.to_json()), c);
    let i = ShopItem {
        id: "i".into(),
        name: "Milk".into(),
        done: true,
        added: 5,
        rev: 0,
    };
    assert_eq!(ShopItem::from_json(&i.to_json()), i);
}

#[test]
fn effort_and_search() {
    let r = Recipe {
        name: "Tomato soup".into(),
        tags: vec!["Winter".into()],
        ingredients: vec![Ingredient::line("2 tins tomatoes")],
        ..Recipe::default()
    };
    assert!(r.search_text().contains("winter"));
    assert_eq!(r.effort_or_guess(), Effort::Easy);
}
