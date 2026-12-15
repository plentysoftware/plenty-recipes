//! A recipe on screen and while cooking (0.20.4's `RecipeActivity` and `CookActivity` rules): serves − and + scale
//! every amount, lines shown in the units picked, each step's timers, the ingredients a step names ("For this
//! step"), All ingredients (handover §6.6), the Today widget's rows, and words safe for a Helvetica PDF.

use crate::durations::{self, Found};
use crate::ingredient::{key_words, scale};
use crate::plan::slot_name;
use crate::recipe::{Ingredient, PlanEntry, Recipe};
use crate::units::{self, Shown};

/// How much to scale by for `serves` (1 when the recipe doesn't say how many it serves).
pub fn factor(recipe_serves: i64, serves: i64) -> f64 {
    if recipe_serves > 0 && serves > 0 {
        serves as f64 / recipe_serves as f64
    } else {
        1.0
    }
}

/// One line as shown: scaled, then in the units picked.
pub fn line(text: &str, factor: f64, shown: Shown) -> String {
    units::show(&scale(text, factor), shown)
}

/// A line of the ingredients list as shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownLine {
    /// The words.
    pub text: String,
    /// A heading.
    pub heading: bool,
    /// Its place in the recipe's ingredients (for the ticks kept from the recipe screen).
    pub index: usize,
}

/// Every ingredient as shown (All ingredients while cooking, and the recipe screen): headings as they are, lines
/// scaled and converted.
pub fn all_ingredients(r: &Recipe, factor: f64, shown: Shown) -> Vec<ShownLine> {
    r.ingredients
        .iter()
        .enumerate()
        .map(|(index, i)| ShownLine {
            text: if i.heading {
                i.text.clone()
            } else {
                line(&i.text, factor, shown)
            },
            heading: i.heading,
            index,
        })
        .collect()
}

/// The ingredients a step names ("For this step"): those whose item, or one of its words, is in the step (plural
/// endings dropped).
pub fn for_step<'a>(r: &'a Recipe, step: &str) -> Vec<&'a Ingredient> {
    let lower = step.to_lowercase();
    r.ingredients
        .iter()
        .filter(|i| {
            if i.heading {
                return false;
            }
            let item = i.parsed().item;
            !item.is_empty()
                && key_words(&item).iter().any(|w| {
                    let w = w.strip_suffix("es").unwrap_or(w);
                    let w = w.strip_suffix('s').unwrap_or(w);
                    w.chars().count() > 2 && lower.contains(w)
                })
        })
        .collect()
}

/// A step as shown (oven temperatures converted when Convert amounts is on) and the timers in it.
pub fn step(text: &str, convert: bool, fahrenheit: bool) -> (String, Vec<Found>) {
    let shown = units::step(text, convert, fahrenheit);
    let timers = durations::find(&shown);
    (shown, timers)
}

/// A Today widget row: "Dinner" and the meal's name, and the recipe it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayRow {
    /// The meal ("Dinner").
    pub meal: String,
    /// What's for it.
    pub name: String,
    /// The recipe a tap opens ("" for a written meal: the plan opens).
    pub recipe_id: String,
}

/// Today's meals for the widget, in the day's order ("Nothing planned today. Tap to plan." when empty).
pub fn today_rows(
    plan: &[PlanEntry],
    recipes: &[Recipe],
    today: jiff::civil::Date,
) -> Vec<TodayRow> {
    crate::plan::day(plan, today)
        .into_iter()
        .map(|e| TodayRow {
            meal: slot_name(&e.slot),
            name: crate::plan::meal_name(e, recipes),
            recipe_id: if recipes.iter().any(|r| r.id == e.recipe_id) {
                e.recipe_id.clone()
            } else {
                String::new()
            },
        })
        .filter(|r| !r.name.is_empty())
        .collect()
}

/// Words for a PDF in Helvetica (Plenty Core's `plenty-pdf`): the fractions Helvetica has (½, ¼, ¾) stay; the others
/// become 1/3, 2/3, 1/8… ("1⅓" → "1 1/3"); the en dash of a range stays (Helvetica has it).
///
/// ```
/// assert_eq!(recipes::cooking::pdf_words("1⅓ cups, ½ tsp"), "1 1/3 cups, ½ tsp");
/// ```
pub fn pdf_words(s: &str) -> String {
    const SWAP: [(char, &str); 12] = [
        ('⅓', "1/3"),
        ('⅔', "2/3"),
        ('⅕', "1/5"),
        ('⅖', "2/5"),
        ('⅗', "3/5"),
        ('⅘', "4/5"),
        ('⅙', "1/6"),
        ('⅚', "5/6"),
        ('⅛', "1/8"),
        ('⅜', "3/8"),
        ('⅝', "5/8"),
        ('⅞', "7/8"),
    ];
    let mut out = String::new();
    let mut prev_digit = false;
    for c in s.chars() {
        if let Some((_, f)) = SWAP.iter().find(|(x, _)| *x == c) {
            if prev_digit {
                out.push(' ');
            }
            out.push_str(f);
            prev_digit = false;
        } else {
            out.push(c);
            prev_digit = c.is_ascii_digit();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_converted_and_for_the_step() {
        let r = Recipe {
            serves: 4,
            ingredients: vec![
                Ingredient::heading("Sauce"),
                Ingredient::line("2 cups milk"),
                Ingredient::line("400 g cherry tomatoes"),
                Ingredient::line("2 eggs"),
            ],
            ..Recipe::default()
        };
        assert_eq!(factor(4, 6), 1.5);
        assert_eq!(factor(0, 6), 1.0);
        let all = all_ingredients(&r, factor(4, 6), Shown::Metric);
        assert_eq!(all[0].text, "Sauce");
        assert_eq!(all[1].text, "750 ml milk");
        assert_eq!(all[2].text, "600 g cherry tomatoes");
        assert_eq!(all[3].text, "3 eggs");
        let used: Vec<&str> = for_step(&r, "Add the tomato and the milk.")
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert_eq!(used, ["2 cups milk", "400 g cherry tomatoes"]);
        let (shown, timers) = step("Bake at 350°F for 1 hour.", true, false);
        assert_eq!(shown, "Bake at 180°C for 1 hour.");
        assert_eq!(timers[0].seconds, 3600);
    }

    #[test]
    fn today_and_pdf() {
        let recipes = vec![Recipe {
            id: "r1".into(),
            name: "Soup".into(),
            ..Recipe::default()
        }];
        let mut d = PlanEntry::new("m1", "2026-12-15", "dinner");
        d.recipe_id = "r1".into();
        let mut b = PlanEntry::new("m2", "2026-12-15", "breakfast");
        b.text = "Toast".into();
        let rows = today_rows(&[d, b], &recipes, jiff::civil::date(2026, 12, 15));
        assert_eq!(
            rows[0],
            TodayRow {
                meal: "Breakfast".into(),
                name: "Toast".into(),
                recipe_id: String::new()
            }
        );
        assert_eq!(rows[1].recipe_id, "r1");
        assert!(today_rows(&[], &recipes, jiff::civil::date(2026, 12, 15)).is_empty());
        assert_eq!(pdf_words("⅛ tsp, 2–3 ¾ cups"), "1/8 tsp, 2–3 ¾ cups");
    }
}
