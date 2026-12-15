//! Plenty Recipes' engine: the rules and the data, with no screens and no phone calls (design handover §8 and §9).
//!
//! It keeps 0.20.4's facts exactly: a recipe's fields and file shape (`v` 1, "## " marking an ingredient heading),
//! reading an ingredient line and scaling it with nice fractions, amounts in Format's units, times in steps, effort
//! when unset, search and Find, books and how a shared book widens a recipe's sharing, the meal plan, the week's
//! shopping list and shopping names, Home Assistant's calls, cooking history, timers, reading recipes from text and
//! from web pages (schema.org Recipe), every import format 0.20.4 reads with its limits, the app's own zip and Send
//! once (`PLENTYRECIPES1:`), the takeover of 0.20.4's files, Plenty Connect's records (`recipes`, `mealplan`) and
//! other-device sync's, the recycle bin's 30 days, and the settings with their rules. It adds the rewrite's new rules
//! (handover §6): Meals on the plan (`plan_other`), Not cooked lately as a quick pick, and All ingredients while
//! cooking (the scaled list).
//!
//! ```
//! use recipes::ingredient;
//! assert_eq!(ingredient::scale("2 cups (500 ml) milk", 1.5), "3 cups (750 ml) milk");
//! assert_eq!(ingredient::format(1.0 / 3.0), "⅓");
//! ```

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod bin;
pub mod books;
pub mod cooking;
pub mod devices;
pub mod durations;
pub mod export;
pub mod find;
pub mod history;
pub mod ids;
pub mod imports;
pub mod ingredient;
pub mod json;
pub mod plan;
pub mod recipe;
pub mod schema;
pub mod settings;
pub mod shopping;
pub mod sync;
pub mod takeover;
pub mod text;
pub mod timers;
pub mod units;
pub mod words;

/// The sources that ask for words, so a test can check every word they ask for is there.
#[cfg(test)]
pub(crate) const SOURCES: &[&str] = &[
    include_str!("plan.rs"),
    include_str!("shopping.rs"),
    include_str!("find.rs"),
    include_str!("history.rs"),
    include_str!("timers.rs"),
    include_str!("imports.rs"),
];
