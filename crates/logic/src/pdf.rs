//! PDFs (handover §9: a recipe card, the week with its shopping list, a whole book), on A4 with Plenty Core's
//! `plenty-pdf` (Helvetica: ½, ¼ and ¾ print as they are; ⅓, ⅔, ⅛ and the rest as 1/3, 2/3, 1/8). Each ends "Made
//! with Plenty Recipes · date". Laid out with Plenty Core's list pages until `notes-core`'s A4 documents (Core 0.18.0)
//! are merged into `recipes-core`.

use plenty_pdf::{Row, Table};
use recipes::cooking::pdf_words;
use recipes::recipe::Recipe;

use crate::{fill, w};

const LEFT: f32 = 40.0;

fn row(text: &str, extra: &str) -> Row {
    Row {
        cells: vec![pdf_words(text)],
        extra: pdf_words(extra),
    }
}

fn recipe_rows(r: &Recipe, out: &mut Vec<Row>) {
    if !r.description.is_empty() {
        out.push(row(&r.description, ""));
    }
    if !r.ingredients.is_empty() {
        out.push(row(&format!("— {} —", w("rc_ingredients")), ""));
        for i in &r.ingredients {
            out.push(row(
                &if i.heading {
                    i.text.to_uppercase()
                } else {
                    format!("• {}", i.text)
                },
                "",
            ));
        }
    }
    if !r.steps.is_empty() {
        out.push(row(&format!("— {} —", w("rc_method")), ""));
        for (n, s) in r.steps.iter().enumerate() {
            out.push(row(&format!("{}. {s}", n + 1), ""));
        }
    }
    if !r.notes.is_empty() {
        out.push(row(&format!("— {} —", w("rc_notes")), ""));
        out.push(row(&r.notes, ""));
    }
}

fn facts(r: &Recipe) -> String {
    let mut parts = Vec::new();
    if r.serves > 0 {
        parts.push(fill("rc_serves_n", &[&r.serves.to_string()]));
    }
    let f = crate::views::facts_line(r);
    if !f.is_empty() {
        parts.push(f);
    }
    if !r.source_name.is_empty() {
        parts.push(r.source_name.clone());
    }
    parts.join(" · ")
}

fn footer(day: &str) -> Row {
    row("", &fill("rc_pdf_footer", &[day]))
}

/// A recipe card. `day`: today in Format's way.
pub fn card(r: &Recipe, day: &str) -> Vec<u8> {
    let mut rows = Vec::new();
    recipe_rows(r, &mut rows);
    rows.push(footer(day));
    plenty_pdf::table(&Table {
        title: pdf_words(&r.name),
        subtitle: pdf_words(&facts(r)),
        columns: vec![LEFT],
        heads: vec![String::new()],
        rows,
    })
}

/// A whole book: each recipe after the last.
pub fn book(name: &str, recipes: &[&Recipe], day: &str) -> Vec<u8> {
    let mut rows = Vec::new();
    for r in recipes {
        rows.push(row(&r.name.to_uppercase(), &facts(r)));
        recipe_rows(r, &mut rows);
    }
    if recipes.is_empty() {
        rows.push(row(&w("rc_pdf_book_empty"), ""));
    }
    rows.push(footer(day));
    plenty_pdf::table(&Table {
        title: pdf_words(name),
        subtitle: crate::count("rc_recipes_n", i64::try_from(recipes.len()).unwrap_or(0)),
        columns: vec![LEFT],
        heads: vec![String::new()],
        rows,
    })
}

/// The week: each day's meals, then its shopping list. `days`: (day in words, its meals "Dinner · Soup").
pub fn week(title: &str, days: &[(String, Vec<String>)], list: &[String], day: &str) -> Vec<u8> {
    let mut rows = Vec::new();
    for (d, meals) in days {
        rows.push(row(&d.to_uppercase(), ""));
        for m in meals {
            rows.push(row(&format!("  {m}"), ""));
        }
    }
    if !list.is_empty() {
        rows.push(row(&format!("— {} —", w("rc_shop_week_title")), ""));
        for l in list {
            rows.push(row(&format!("☐ {l}").replace('☐', "[ ]"), ""));
        }
    }
    rows.push(footer(day));
    plenty_pdf::table(&Table {
        title: pdf_words(title),
        subtitle: String::new(),
        columns: vec![LEFT],
        heads: vec![String::new()],
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use recipes::recipe::Ingredient;

    #[test]
    fn a_card_a_book_and_a_week() {
        let r = Recipe {
            name: "Scones".into(),
            serves: 8,
            ingredients: vec![Ingredient::line("1⅓ cups flour")],
            steps: vec!["Bake.".into()],
            ..Recipe::default()
        };
        let c = card(&r, "15 December 2026");
        assert!(c.starts_with(b"%PDF"));
        assert_eq!(plenty_pdf::page_count(&c), Some(1));
        assert!(book("Nan", &[&r, &r], "x").starts_with(b"%PDF"));
        let wk = week(
            "Meals",
            &[("Monday".into(), vec!["Dinner · Scones".into()])],
            &["Flour".into()],
            "x",
        );
        assert!(wk.starts_with(b"%PDF"));
    }
}
