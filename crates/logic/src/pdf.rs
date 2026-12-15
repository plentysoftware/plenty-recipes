//! PDFs (handover §9: a recipe card, the week with its shopping list, a whole book), on A4 with Plenty Core's
//! `plenty-pdf` (Helvetica: ½, ¼ and ¾ print as they are; ⅓, ⅔, ⅛ and the rest as 1/3, 2/3, 1/8). Each ends "Made
//! with Plenty Recipes · date". Laid out as Plenty Core's A4 documents (`plenty_pdf::document`, Core 0.18.0): a big
//! title, headings, bullets and numbered steps, "1 of 3" at each page's foot.

use plenty_pdf::document::{write, Block, Doc};
use recipes::cooking::pdf_words;
use recipes::recipe::Recipe;

use crate::{fill, w};

fn para(text: &str) -> Block {
    Block::Paragraph {
        text: pdf_words(text),
    }
}

fn heading(level: u8, text: &str) -> Block {
    Block::Heading {
        level,
        text: pdf_words(text),
    }
}

fn item(marker: &str, text: &str) -> Block {
    Block::Item {
        depth: 0,
        marker: marker.to_string(),
        text: pdf_words(text),
        done: false,
    }
}

/// A recipe's words: its description, ingredients (headings as small headings), numbered method and notes.
/// `level`: the level of its "Ingredients" and "Method" headings.
fn recipe_blocks(r: &Recipe, level: u8, out: &mut Vec<Block>) {
    if !r.description.is_empty() {
        out.push(para(&r.description));
    }
    if !r.ingredients.is_empty() {
        out.push(heading(level, &w("rc_ingredients")));
        for i in &r.ingredients {
            out.push(if i.heading {
                heading(level + 1, i.text.trim_end_matches(':'))
            } else {
                item("•", &i.text)
            });
        }
    }
    if !r.steps.is_empty() {
        out.push(heading(level, &w("rc_method")));
        for (n, s) in r.steps.iter().enumerate() {
            out.push(item(&format!("{}.", n + 1), s));
        }
    }
    if !r.notes.is_empty() {
        out.push(heading(level, &w("rc_notes")));
        out.push(para(&r.notes));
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

/// Plenty Core's A4 document, "1 of 3" at each page's foot; one too long for a PDF says so on its one page.
fn document(title: &str, mut blocks: Vec<Block>, day: &str) -> Vec<u8> {
    blocks.push(Block::Rule);
    blocks.push(para(&fill("rc_pdf_footer", &[day])));
    let title = pdf_words(title);
    write(&Doc {
        title: title.clone(),
        blocks,
    })
    .or_else(|e| {
        write(&Doc {
            title,
            blocks: vec![para(e.words())],
        })
    })
    .unwrap_or_default()
}

/// A recipe card. `day`: today in Format's way.
pub fn card(r: &Recipe, day: &str) -> Vec<u8> {
    let mut blocks = Vec::new();
    let f = facts(r);
    if !f.is_empty() {
        blocks.push(para(&f));
    }
    recipe_blocks(r, 2, &mut blocks);
    document(&r.name, blocks, day)
}

/// A whole book: each recipe after the last, under its name.
pub fn book(name: &str, recipes: &[&Recipe], day: &str) -> Vec<u8> {
    let mut blocks = vec![para(&crate::count(
        "rc_recipes_n",
        i64::try_from(recipes.len()).unwrap_or(0),
    ))];
    for (n, r) in recipes.iter().enumerate() {
        if n > 0 {
            blocks.push(Block::Rule);
        }
        blocks.push(heading(1, &r.name));
        let f = facts(r);
        if !f.is_empty() {
            blocks.push(para(&f));
        }
        recipe_blocks(r, 3, &mut blocks);
    }
    if recipes.is_empty() {
        blocks.push(para(&w("rc_pdf_book_empty")));
    }
    document(name, blocks, day)
}

/// The week: each day's meals, then its shopping list. `days`: (day in words, its meals "Dinner · Soup").
pub fn week(title: &str, days: &[(String, Vec<String>)], list: &[String], day: &str) -> Vec<u8> {
    let mut blocks = Vec::new();
    for (d, meals) in days {
        blocks.push(heading(3, d));
        for m in meals {
            blocks.push(item("•", m));
        }
    }
    if !list.is_empty() {
        blocks.push(heading(2, &w("rc_shop_week_title")));
        for l in list {
            blocks.push(item("[ ]", l));
        }
    }
    document(title, blocks, day)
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
        // a long book runs over pages, each with its foot
        let long = Recipe {
            steps: vec!["Stir the pot gently and keep tasting as it goes.".into(); 40],
            ..r.clone()
        };
        let b = book("Nan", &[&long, &long, &long], "x");
        assert!(plenty_pdf::page_count(&b).unwrap() > 2);
    }
}
