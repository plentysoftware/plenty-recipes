//! Plenty Recipes' app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (timers
//! ringing, the scan's long job, the widget, background work, the family door) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, `fake` in tests).
//! - [`keep`]: what's kept, in Plenty Core's store: recipes (with the store's 30-day bin), books, meals, cooking
//!   history and the own shopping list, each as 0.20.4 wrote it; photos and scanned pages in `photos/` under the
//!   names 0.20.4 gave them (so nothing re-uploads); the app's own state beside it (`recipes-app.json`).
//! - [`takeover`]: 0.20.4's files read once and moved in (handover §9); the old files are only read.
//! - [`act`]: the changes people make: save, delete with Undo (the bin explained once), bring back, favourite, books,
//!   the plan, We cooked this, the own list, cooking history.
//! - [`views`]: what each main screen shows, in words.
//! - [`connect`]: one round with Plenty Connect (0.20.4's `RecipesSync`), photos by hash, leaving.
//! - [`devices`]: Sync with another device and through a folder (Plenty Core's runner, 0.20.4's records).
//! - [`data`]: Your data (Choose what to export and import, other apps' files), Backups, the settings file.
//! - [`web`]: a recipe from a link, every hop checked.
//! - [`shop`]: the shopping list: the own list, Home Assistant through Plenty Connect or straight from the app.
//! - [`timers`]: cooking timers on Plenty Core's alarms, the Running timers notification and its buttons.
//! - [`scan`]: Scan a cookbook: photos or a PDF read page by page, split into recipes, kept for later.
//! - [`pages`]: Recipes' own Settings pages and the main page's parts.
//! - [`pdf`]: a recipe card, the week, a book.
//! - [`widgets`]: the Today widget and the icon's three shortcuts.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod connect;
pub mod data;
pub mod devices;
pub mod keep;
pub mod pages;
pub mod pdf;
pub mod phone;
pub mod scan;
pub mod shop;
pub mod takeover;
pub mod timers;
pub mod views;
pub mod web;
pub mod widgets;

#[cfg(test)]
pub mod fake;

/// The app colour (handover §3).
pub const BAR: u32 = 0x2E4A2A;
/// The accent.
pub const ACCENT: u32 = 0xC2401F;
/// The app's name in backups and the Keystore key.
pub const APP: &str = "recipes";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.recipes";
/// The version.
pub const VERSION: &str = "0.22.0";
/// Where 0.20.4 sealed the Home Assistant token: (preferences file, Keystore alias, entry). The shell's `Sealed`
/// reads the same format, so the token keeps working after the update without being typed again.
pub const HA_TOKEN: (&str, &str, &str) =
    ("plenty_recipes_shop", "plenty_recipes_ha_token", "ha_token");

/// A word: Recipes' own (the engine's words), else Plenty Core's.
pub fn w(key: &str) -> String {
    if recipes::words::has(key) {
        recipes::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    recipes::words::fill_text(&w(key), args)
}

/// A counted word (`key#one` or `key#other`).
pub fn count(key: &str, n: i64) -> String {
    recipes::words::count(key, n)
}
