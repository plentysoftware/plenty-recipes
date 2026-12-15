use super::*;
use crate::recipe::Ingredient;

fn recipe(name: &str, lines: &[&str], url: &str) -> Recipe {
    Recipe {
        name: name.into(),
        ingredients: lines.iter().map(|l| Ingredient::line(l)).collect(),
        source_url: url.into(),
        ..Recipe::default()
    }
}

#[test]
fn same_recipe_for_restoring() {
    // SyncPartsTest.sameRecipeForRestoring
    let a = recipe("Spag bol", &["500g beef mince", "1 onion"], "");
    assert!(same_recipe(
        &a,
        &recipe(" spag BOL ", &["500g beef mince ", "1 Onion"], "")
    ));
    assert!(same_recipe(
        &recipe("Pavlova", &["4 eggs"], "https://example.com/pav"),
        &recipe("Pavlova", &["4 egg whites"], "https://example.com/pav")
    ));
    assert!(!same_recipe(
        &a,
        &recipe("Spag bol", &["500g pork mince", "1 onion"], "")
    ));
    assert!(!same_recipe(
        &a,
        &recipe("Lasagne", &["500g beef mince", "1 onion"], "")
    ));
}

#[test]
fn what_goes_up() {
    let mut weeknights = Book::named("Weeknights");
    weeknights.share = "people:sarah=edit".into();
    let shelf = vec![weeknights];
    let r = Recipe {
        id: "r1".into(),
        name: "Pavlova".into(),
        photo: "a.jpg".into(),
        pages: vec!["p.jpg".into()],
        favourite: true,
        unsure: vec![0],
        books: vec!["Weeknights".into()],
        dirty: true,
        ..Recipe::default()
    };
    let d = recipe_data(&r, Some("HASH"), &shelf);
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
        assert!(!d.contains_key(k), "{k}");
    }
    assert_eq!(d["ownShare"], "private");
    assert_eq!(d["bookShares"]["Weeknights"], "people:sarah=edit");
    assert_eq!(d["photoFile"], "HASH");
    assert_eq!(d["nutrition"], Value::Null);
    assert_eq!(share_of(&r, &shelf), "people:sarah=edit");
    let fam = Recipe {
        place: place::FAMILY.into(),
        ..Recipe::default()
    };
    assert_eq!(share_of(&fam, &[]), "household");
    let alone = recipe_data(&Recipe::default(), None, &[]);
    assert_eq!(alone["bookShares"], Value::Null);
    let theirs = recipe_data(
        &Recipe {
            owner: "Sam".into(),
            ..Recipe::default()
        },
        None,
        &[],
    );
    assert!(!theirs.contains_key("ownShare") && !theirs.contains_key("bookShares"));
    assert!(goes_up(&Recipe::default()));
    assert!(!goes_up(&Recipe {
        place: place::DEVICE.into(),
        ..Recipe::default()
    }));
    assert!(edit_goes_up(&Recipe {
        remote: "x".into(),
        dirty: true,
        ..Recipe::default()
    }));
}

#[test]
fn plan_records() {
    let r = Recipe {
        id: "r1".into(),
        name: "Soup".into(),
        ..Recipe::default()
    };
    let mut e = PlanEntry::new("m1", "2026-12-15", "dinner");
    e.recipe_id = "r1".into();
    e.serves = 4;
    let d = plan_data(&e, Some(&r), "dev_abcdefgh.");
    assert_eq!(d["recipe"], "dev_abcdefgh.r1");
    assert_eq!(d["text"], "Soup");
    assert_eq!(d["name"], "2026-12-15 · Dinner: Soup");
    let here_only = Recipe {
        place: place::DEVICE.into(),
        ..r.clone()
    };
    assert!(!plan_data(&e, Some(&here_only), "p.").contains_key("recipe"));
    let from_server = Recipe {
        remote: "dev_other.r9".into(),
        ..r
    };
    assert_eq!(
        plan_data(&e, Some(&from_server), "p.")["recipe"],
        "dev_other.r9"
    );
}

fn change(id: &str, owner: &str, share: &str, data: Option<Obj>) -> Change {
    Change {
        id: id.into(),
        rev: 7,
        owner: owner.into(),
        share: share.into(),
        deleted: false,
        data,
    }
}

#[test]
fn recipes_down() {
    let names = vec![("per_sam".to_string(), "Sam".to_string())];
    let who = People {
        me: "per_me",
        names: &names,
    };
    let data = json::object(r#"{"v":1,"name":"Pav","ingredients":["4 egg whites"],"books":["Dessert"],"photoFile":"H1","ownShare":"household","bookShares":{"Dessert":"household"}}"#).unwrap();
    // yours from another device
    let RecipeDown::Save {
        recipe,
        photo_hash,
        book_shares,
    } = recipe_down(
        &change("dev_x.r1", "per_me", "household", Some(data.clone())),
        None,
        &who,
        "The household",
        "Someone",
    )
    else {
        panic!()
    };
    assert_eq!(recipe.id, local_id("dev_x.r1"));
    assert_eq!(recipe.owner, "");
    assert_eq!(recipe.share, "household");
    assert_eq!(recipe.place, place::FAMILY);
    assert!(!recipe.view_only);
    assert_eq!(photo_hash.as_deref(), Some("H1"));
    assert_eq!(
        book_shares,
        vec![("Dessert".to_string(), "household".to_string())]
    );
    assert!(!recipe.to_json().contains_key("ownShare"));
    // someone else's, view only, keeping the books and favourite you gave it here
    let known = Recipe {
        id: local_id("dev_y.r2"),
        remote: "dev_y.r2".into(),
        books: vec!["Mine".into()],
        favourite: true,
        photo: "p.jpg".into(),
        ..Recipe::default()
    };
    let RecipeDown::Save { recipe, .. } = recipe_down(
        &change(
            "dev_y.r2",
            "per_sam",
            "people:per_me=view",
            Some(data.clone()),
        ),
        Some(&known),
        &who,
        "The household",
        "Someone",
    ) else {
        panic!()
    };
    assert_eq!(recipe.owner, "Sam");
    assert!(recipe.view_only);
    assert!(recipe.favourite);
    assert_eq!(recipe.books, ["Dessert", "Mine"]);
    assert_eq!(recipe.photo, "p.jpg");
    // changed here and not sent: yours wins
    let dirty = Recipe {
        dirty: true,
        ..known.clone()
    };
    assert_eq!(
        recipe_down(
            &change("dev_y.r2", "per_sam", "household", Some(data)),
            Some(&dirty),
            &who,
            "",
            ""
        ),
        RecipeDown::Keep
    );
    // gone from the server
    let mut gone = change("dev_y.r2", "per_sam", "household", None);
    gone.deleted = true;
    assert_eq!(
        recipe_down(&gone, Some(&known), &who, "", ""),
        RecipeDown::Forget(local_id("dev_y.r2"))
    );
    assert_eq!(recipe_down(&gone, None, &who, "", ""), RecipeDown::Keep);
}

#[test]
fn meals_down_never_double() {
    let here = |id: &str| id == "r1" || id == local_id("dev_y.r5");
    let d = json::object(
        r#"{"day":"2026-12-15","slot":"dinner","text":"Soup","recipe":"dev_me.r1","serves":"2"}"#,
    )
    .unwrap();
    let plan = plan_down(
        &[],
        &change("dev_y.m1", "per_sam", "household", Some(d.clone())),
        "per_me",
        &[("per_sam".into(), "Sam".into())],
        "dev_me.",
        &here,
    )
    .unwrap();
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0].recipe_id, "r1");
    assert_eq!(plan[0].from, "Sam");
    assert_eq!(plan[0].serves, 2);
    // the same record again changes the one meal, never a second (0.3.1's doubled meal)
    let again = plan_down(
        &plan,
        &change("dev_y.m1", "per_sam", "household", Some(d.clone())),
        "per_me",
        &[],
        "dev_me.",
        &here,
    )
    .unwrap();
    assert_eq!(again.len(), 1);
    // kept as this phone's when you left, then joined again: it's that record's copy again
    let mut kept = PlanEntry::new("k1", "2026-12-15", "dinner");
    kept.was = "dev_y.m1".into();
    let rejoined = plan_down(
        &[kept],
        &change("dev_y.m1", "per_me", "private", Some(d)),
        "per_me",
        &[],
        "dev_me.",
        &here,
    )
    .unwrap();
    assert_eq!(rejoined.len(), 1);
    assert_eq!(rejoined[0].id, "k1");
    assert_eq!(rejoined[0].from, "me");
    // a deleted meal goes; one it never had changes nothing
    let mut del = change("dev_y.m1", "per_me", "private", None);
    del.deleted = true;
    assert!(plan_down(&rejoined, &del, "per_me", &[], "dev_me.", &here)
        .unwrap()
        .is_empty());
    assert!(plan_down(&[], &del, "per_me", &[], "dev_me.", &here).is_none());
}

#[test]
fn leaving_and_deletes() {
    let mut rs = vec![
        Recipe {
            id: "a".into(),
            remote: "x.a".into(),
            rev: 3,
            ..Recipe::default()
        },
        Recipe {
            id: "b".into(),
            remote: "x.b".into(),
            owner: "Sam".into(),
            ..Recipe::default()
        },
        Recipe {
            id: "c".into(),
            ..Recipe::default()
        },
    ];
    let mut me = PlanEntry::new("m1", "2026-12-15", "dinner");
    me.from = "me".into();
    me.remote = "x.m1".into();
    let mut hh = PlanEntry::new("m2", "2026-12-15", "lunch");
    hh.from = "Sarah".into();
    hh.remote = "x.m2".into();
    let mut plan = vec![me, hh, PlanEntry::new("m3", "2026-12-16", "dinner")];
    assert_eq!(forget(&mut rs, &mut plan), ["b"]);
    assert!(rs[0].remote.is_empty());
    assert_eq!(plan.len(), 2);
    assert_eq!(plan[0].was, "x.m1");
    assert_eq!(
        read_deletes("recipes x.a\n\nmealplan x.m1\nrecipes x.a\n"),
        vec![
            ("recipes".to_string(), "x.a".to_string()),
            ("mealplan".to_string(), "x.m1".to_string())
        ]
    );
    assert_eq!(delete_change("recipes", "x.a")["deleted"], true);
}
