use super::*;
use crate::json::object;

#[test]
fn a_recipe_page_with_json_ld() {
    let html = include_str!("../../testdata/page-jsonld.html");
    let found = from_html(html, "https://www.dishes.example.com/recipes/pavlova");
    assert_eq!(found.len(), 1);
    let r = &found[0];
    assert_eq!(r.name, "Pavlova");
    assert_eq!(r.description, "A soft & chewy pav.");
    assert_eq!(r.serves, 8);
    assert_eq!(r.yield_text, "");
    assert_eq!(
        (r.prep_minutes, r.cook_minutes, r.total_minutes),
        (20, 90, 0)
    );
    assert_eq!(r.ingredients.len(), 4);
    assert_eq!(r.ingredients[2], Ingredient::heading("Topping"));
    assert_eq!(
        r.steps,
        [
            "Meringue:",
            "Beat the whites until stiff.",
            "Add the sugar slowly, beating well.",
            "Bake for 1½ hours at 120°C."
        ]
        .map(String::from)
        .to_vec()
        .into_iter()
        .filter(|s| !s.ends_with(':') || s.len() > 40)
        .collect::<Vec<_>>()
    );
    assert_eq!(r.tags, ["Dessert", "Australian", "meringue", "christmas"]);
    assert_eq!(r.source_name, "dishes.example.com · Dee");
    assert_eq!(r.photo, "remote:https://www.dishes.example.com/img/pav.jpg");
    assert_eq!(
        r.nutrition,
        vec![
            ("calories".to_string(), "410 kcal".to_string()),
            ("protein".to_string(), "5 g".to_string())
        ]
    );
    assert_eq!(
        og_image(html).as_deref(),
        Some("https://cdn.example.com/og.jpg")
    );
}

#[test]
fn microdata_when_theres_no_json_ld() {
    let found = from_html(
        include_str!("../../testdata/page-microdata.html"),
        "https://nan.example.com/scones",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Nan's scones");
    assert_eq!(found[0].ingredients.len(), 3);
    assert_eq!(found[0].steps, ["Mix it all.", "Bake for 12 minutes."]);
    assert_eq!(found[0].source_url, "https://nan.example.com/scones");
    assert!(from_html("<html><body>No recipe here</body></html>", "").is_empty());
}

#[test]
fn shapes_of_fields() {
    let o = object(r#"{"name":"Biscuits","recipeYield":"Makes 24 biscuits","totalTime":"PT45M","recipeInstructions":"1. Mix.\n2. Bake.","image":"pic.jpg","author":"Sam"}"#).unwrap();
    let r = from_json(&o, "").unwrap();
    assert_eq!((r.serves, r.yield_text.as_str()), (24, "Makes 24 biscuits"));
    assert_eq!(r.total_minutes, 45);
    assert_eq!(r.steps, ["Mix.", "Bake."]);
    assert_eq!(r.photo, "remote:pic.jpg");
    assert_eq!(r.source_name, "Sam");
    assert!(from_json(&object("{}").unwrap(), "").is_none());
    // UpdateTest.nutrition (from the web)
    let n = nutrition_of(Some(
        &serde_json::json!({"calories":"410 calories","proteinContent":"22 g","fiberContent":""}),
    ));
    assert_eq!(
        n,
        vec![
            ("calories".to_string(), "410 kcal".to_string()),
            ("protein".to_string(), "22 g".to_string())
        ]
    );
}

#[test]
fn schema_out_and_back() {
    let r = Recipe {
        name: "Soup".into(),
        ingredients: vec![Ingredient::heading("Base"), Ingredient::line("1 onion")],
        steps: vec!["Cook.".into()],
        prep_minutes: 5,
        serves: 4,
        tags: vec!["Winter".into()],
        nutrition: vec![("calories".into(), "200 kcal".into())],
        ..Recipe::default()
    };
    let o = to_json(&r);
    assert_eq!(o["recipeInstructions"][0]["@type"], "HowToStep");
    let back = from_json(&o, "").unwrap();
    assert_eq!(back.name, "Soup");
    assert_eq!(back.ingredients, r.ingredients);
    assert_eq!(back.steps, r.steps);
    assert_eq!(back.prep_minutes, 5);
    assert_eq!(back.serves, 4);
    assert_eq!(back.nutrition, r.nutrition);
}
