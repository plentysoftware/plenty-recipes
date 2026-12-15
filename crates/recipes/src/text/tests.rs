use super::*;

#[test]
fn pasted_recipe() {
    // ParsersTest.pastedRecipe
    let text = "Tomato and basil pasta
Serves 4 · Prep 10 min · Cook 15 min

Ingredients
400 g spaghetti
500 g cherry tomatoes, halved
3 cloves garlic, sliced
3 tbsp olive oil
1 bunch basil

Method
1. Cook the pasta in salted boiling water for 10 minutes.
2. Meanwhile, fry the garlic in the oil, then add the tomatoes and cook
until soft.
3. Toss with the pasta and basil.";
    let r = parse(text, None).unwrap();
    assert_eq!(r.name, "Tomato and basil pasta");
    assert_eq!(r.serves, 4);
    assert_eq!(r.prep_minutes, 10);
    assert_eq!(r.cook_minutes, 15);
    assert_eq!(r.ingredients.len(), 5);
    assert_eq!(r.steps.len(), 3);
    assert!(r.steps[1].ends_with("until soft."));
}

#[test]
fn no_headings() {
    // ParsersTest.noHeadings
    let text = "Anzac biscuits
1 cup rolled oats
1 cup plain flour
1 cup desiccated coconut
125 g butter
2 tbsp golden syrup
Preheat the oven to 160°C and line two trays with baking paper before you start.
Melt the butter and syrup, stir into the dry ingredients and roll into balls.
Bake for 15 minutes.";
    let r = parse(text, None).unwrap();
    assert_eq!(r.name, "Anzac biscuits");
    assert_eq!(r.ingredients.len(), 5);
    assert_eq!(r.steps.len(), 3);
}

#[test]
fn plain_text_round_trip() {
    // ParsersTest.plainTextRoundTrip
    let r = Recipe {
        name: "Gravy".into(),
        serves: 6,
        prep_minutes: 5,
        cook_minutes: 20,
        ingredients: vec![
            Ingredient::heading("For the gravy"),
            Ingredient::line("2 tbsp flour"),
            Ingredient::line("1 L beef stock"),
        ],
        steps: vec![
            "Stir the flour into the pan juices.".into(),
            "Whisk in the stock and simmer for 5 minutes.".into(),
        ],
        ..Recipe::default()
    };
    let back = parse(&to_text(&r), None).unwrap();
    assert_eq!(back.name, r.name);
    assert_eq!(back.serves, r.serves);
    assert_eq!(back.prep_minutes, r.prep_minutes);
    assert_eq!(back.cook_minutes, r.cook_minutes);
    assert_eq!(back.ingredients, r.ingredients);
    assert_eq!(back.steps, r.steps);
}

#[test]
fn cookbook_pages_split() {
    // ParsersTest.cookbookPagesSplit
    let page1 = "Pumpkin soup
Serves 4
Ingredients
1 kg pumpkin, chopped
1 onion, diced
1 L chicken stock
Method
1. Cook the onion until soft.
2. Add pumpkin and stock and simmer for 20 minutes.
3. Blend until smooth.

Lemon delicious
Serves 6
Ingredients
60 g butter
1 cup caster sugar";
    let page2 = "3 eggs, separated
1 lemon, juiced
Method
1. Cream the butter and sugar.
2. Fold in the beaten whites and bake for 40 minutes.";
    let found = split(&[page1.to_string(), page2.to_string()]);
    let names: Vec<&str> = found.iter().map(|f| f.0.name.as_str()).collect();
    assert_eq!(names, ["Pumpkin soup", "Lemon delicious"]);
    assert_eq!(found[0].1, [0]);
    assert_eq!(found[1].1, [0, 1]);
    assert_eq!(found[1].0.ingredients.len(), 4);
}

#[test]
fn suspicious_lines() {
    // ParsersTest.suspiciousLines
    assert!(suspicious("2 cups f!our ##"));
    assert!(suspicious("l00 g butter"));
    assert!(!suspicious("100 g butter, softened"));
    assert!(suspicious("300 cups sugar"));
}

#[test]
fn headings_hints_and_nothing() {
    let r = parse(
        "1 cup milk\n1 egg\nWhisk together until smooth and pour into the pan.",
        Some("Batter"),
    )
    .unwrap();
    assert_eq!(r.name, "Batter");
    assert!(parse("   \n  ", None).is_none());
    assert!(parse("Just a title", None).is_none());
    let g = parse(
        "# Pie\n## Ingredients\nPastry:\n1 sheet pastry\n## Method\nBake.",
        None,
    )
    .unwrap();
    assert_eq!(g.ingredients[0], Ingredient::heading("Pastry"));
    let one = split(&["Some words with no recipe shape\n1 egg\nCook it.".to_string()]);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].1, [0]);
}

#[test]
fn send_once_prefix_never_starts_plain_text() {
    // Recipes0201Test.sendOnceCodesStartWithTheirPrefix
    let r = Recipe {
        name: "PLENTYRECIPES1:".into(),
        ..Recipe::default()
    };
    assert!(!to_text(&r).starts_with("PLENTYRECIPES1:"));
}
