//! Plenty Recipes' app logic, with no screens: what the Slint app (`crates/app`, part 2) and the shell's hooks
//! (timers ringing, the scan's long job, the widget, background work) use.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, `fake` in tests).
//! - [`keep`]: what's kept, in Plenty Core's store: recipes (with the store's 30-day bin), books, meals, cooking
//!   history and the own shopping list, each as 0.20.4 wrote it; photos and scanned pages in `photos/` under the
//!   names 0.20.4 gave them (so nothing re-uploads); the app's own state beside it (`recipes-app.json`).
//! - [`takeover`]: 0.20.4's files read once and moved in (handover §9); the old files are only read.
//! - [`act`]: the changes people make: save, delete with Undo (the bin explained once), bring back, favourite, books,
//!   the plan, We cooked this, the own list.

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
pub mod keep;
pub mod phone;
pub mod takeover;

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
pub const VERSION: &str = "0.21.0";
