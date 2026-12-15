//! The takeover of 0.20.4's files (handover §9): each is read once, checked, and handed to the app logic, which moves
//! it into Plenty Core's store. The old files are only read, never changed (Standard §0 rule 7). Every field is
//! kept, unknown ones too; anything unreadable is left out and counted, never a crash.
//!
//! | 0.20.4 | Here |
//! |---|---|
//! | `files/Recipes/recipes/<id>.json` | [`recipe`] |
//! | `files/Recipes/bin/<id>.json` | [`binned`] |
//! | `files/Recipes/books.json`, `plan.json`, `history.json` | [`books`], [`plan`], [`history`] |
//! | `files/shopping_here.json` | [`crate::shopping::read_here`] |
//! | `files/scan/session.json` | [`Scan`] |
//! | `files/recipes_photo_hashes.json`, `recipes_photo_sha.json` | [`photo_map`] |
//! | `files/recipes_remote_deletes.txt` | [`crate::sync::read_deletes`] |
//! | prefs `plenty_recipes_timers` `list` | [`crate::timers::read_list`] |
//! | prefs `plenty_recipes`, `plenty_recipes_shop`, `plenty_recipes_timer_settings` | [`crate::settings`] |

use serde_json::{json, Value};

use crate::bin::Binned;
use crate::json::{self, Obj};
use crate::recipe::{is_safe_name, Book, Cooked, PlanEntry, Recipe};

/// Where 0.20.4 kept things, under the app's files folder.
pub mod paths {
    /// One file per recipe.
    pub const RECIPES: &str = "Recipes/recipes";
    /// Photos and scanned pages.
    pub const PHOTOS: &str = "Recipes/photos";
    /// The recycle bin.
    pub const BIN: &str = "Recipes/bin";
    /// Books.
    pub const BOOKS: &str = "Recipes/books.json";
    /// The meal plan.
    pub const PLAN: &str = "Recipes/plan.json";
    /// Cooking history.
    pub const HISTORY: &str = "Recipes/history.json";
    /// The own shopping list.
    pub const SHOPPING: &str = "shopping_here.json";
    /// A kept scan.
    pub const SCAN: &str = "scan/session.json";
    /// A kept scan's page photos waiting to be read.
    pub const SCAN_PAGES: &str = "scan/pages";
    /// Plenty Connect's photo hashes (name → server file hash).
    pub const CONNECT_HASHES: &str = "recipes_photo_hashes.json";
    /// Other-device sync's photo hashes (name → SHA-256).
    pub const DEVICE_HASHES: &str = "recipes_photo_sha.json";
    /// Deletes waiting to go to Plenty Connect.
    pub const DELETES: &str = "recipes_remote_deletes.txt";
}

/// A recipe file. A file without an id takes its file name's (0.20.4 gave it a random one on every read, which
/// changed it each time; the name is steadier).
pub fn recipe(text: &str, file_stem: &str, now: i64) -> Option<Recipe> {
    let o = json::object(text)?;
    let mut r = Recipe::from_json(&o, now);
    if r.id.is_empty() {
        r.id = file_stem.to_string();
    }
    Some(r)
}

/// A recycle bin file.
pub fn binned(text: &str, file_stem: &str) -> Option<Binned> {
    let o = json::object(text)?;
    let mut b = Binned::from_json(&o);
    if b.recipe.id.is_empty() {
        b.recipe.id = file_stem.to_string();
    }
    Some(b)
}

fn list(text: &str) -> Vec<Obj> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(a)) => a
            .into_iter()
            .filter_map(|v| match v {
                Value::Object(o) => Some(o),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// `books.json` (books without a name left out).
pub fn books(text: &str) -> Vec<Book> {
    list(text)
        .iter()
        .map(Book::from_json)
        .filter(|b| !b.name.trim().is_empty())
        .collect()
}

/// `plan.json`; a meal without an id gets one from `new_id`.
pub fn plan(text: &str, new_id: &mut dyn FnMut() -> String) -> Vec<PlanEntry> {
    list(text)
        .iter()
        .map(|o| {
            let mut e = PlanEntry::from_json(o);
            if e.id.is_empty() {
                e.id = new_id();
            }
            e
        })
        .collect()
}

/// `history.json`, newest first; an entry without an id gets one from `new_id`.
pub fn history(text: &str, new_id: &mut dyn FnMut() -> String) -> Vec<Cooked> {
    let mut out: Vec<Cooked> = list(text)
        .iter()
        .map(|o| {
            let mut c = Cooked::from_json(o);
            if c.id.is_empty() {
                c.id = new_id();
            }
            c
        })
        .collect();
    out.sort_by_key(|c| std::cmp::Reverse(c.at));
    out
}

/// A photo-name map (`recipes_photo_hashes.json`, `recipes_photo_sha.json`): names that are the app's own, each with
/// its hash.
pub fn photo_map(text: &str) -> Vec<(String, String)> {
    json::object(text)
        .map(|o| {
            o.into_iter()
                .filter(|(k, _)| is_safe_name(k))
                .filter_map(|(k, v)| v.as_str().map(|h| (k, h.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

/// One page of a kept scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanPage {
    /// A photo's address (a picked photo, or one in `scan/pages`), or "".
    pub uri: String,
    /// A PDF's address, or "".
    pub pdf: String,
    /// The page in the PDF.
    pub pdf_index: i64,
    /// The page as a photo in the photos folder (once read), or "".
    pub image: String,
    /// What was read from it: `None` until it's been read, "" when there was nothing.
    pub text: Option<String>,
}

/// A scan kept for later (0.20.4's `ScanSession`, `scan/session.json`): its pages, what's been read, and the recipes
/// found so far. The new app keeps it the same way.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scan {
    /// The book's name.
    pub book: String,
    /// From a PDF.
    pub is_pdf: bool,
    /// The pages.
    pub pages: Vec<ScanPage>,
    /// The recipes found so far.
    pub found: Vec<Recipe>,
}

impl Scan {
    /// Nothing in it (then there's no kept scan).
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty() && self.found.is_empty()
    }

    /// Pages not read yet.
    pub fn unread(&self) -> usize {
        self.pages.iter().filter(|p| p.text.is_none()).count()
    }

    /// The photos it uses (so tidying unused photos leaves them alone).
    pub fn photos(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let names = self.pages.iter().map(|p| &p.image).chain(
            self.found
                .iter()
                .flat_map(|r| std::iter::once(&r.photo).chain(r.pages.iter())),
        );
        for n in names {
            if !n.is_empty() && !out.contains(n) {
                out.push(n.clone());
            }
        }
        out
    }

    /// From `session.json` (`None` when it's broken: 0.20.4 started again rather than not opening).
    pub fn from_json(text: &str) -> Option<Scan> {
        let o = json::object(text)?;
        Some(Scan {
            book: json::text(&o, "book"),
            is_pdf: json::flag(&o, "isPdf"),
            pages: json::objects(&o, "pages")
                .into_iter()
                .map(|p| ScanPage {
                    uri: json::text(p, "uri"),
                    pdf: json::text(p, "pdf"),
                    pdf_index: json::int(p, "pdfIndex"),
                    image: Some(json::text(p, "image"))
                        .filter(|i| is_safe_name(i))
                        .unwrap_or_default(),
                    text: p.get("text").map(|_| json::text(p, "text")),
                })
                .collect(),
            found: json::objects(&o, "found")
                .into_iter()
                .map(|r| Recipe::from_json(r, 0))
                .collect(),
        })
    }

    /// As `session.json` holds it.
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("book".into(), json!(self.book));
        o.insert("isPdf".into(), json!(self.is_pdf));
        o.insert(
            "pages".into(),
            Value::Array(
                self.pages
                    .iter()
                    .map(|p| {
                        let mut x = Obj::new();
                        if !p.uri.is_empty() {
                            x.insert("uri".into(), json!(p.uri));
                        }
                        if !p.pdf.is_empty() {
                            x.insert("pdf".into(), json!(p.pdf));
                        }
                        x.insert("pdfIndex".into(), json!(p.pdf_index));
                        x.insert("image".into(), json!(p.image));
                        if let Some(t) = &p.text {
                            x.insert("text".into(), json!(t));
                        }
                        Value::Object(x)
                    })
                    .collect(),
            ),
        );
        o.insert(
            "found".into(),
            Value::Array(
                self.found
                    .iter()
                    .map(|r| Value::Object(r.to_json()))
                    .collect(),
            ),
        );
        o
    }
}

/// What a takeover found and what it left out (counts only: nothing personal).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts {
    /// Recipes read.
    pub recipes: usize,
    /// Recipe files that couldn't be read.
    pub unreadable: usize,
    /// Recipes in the bin.
    pub binned: usize,
    /// Books.
    pub books: usize,
    /// Meals.
    pub meals: usize,
    /// Cooked entries.
    pub cooked: usize,
    /// Things on the own list.
    pub shopping: usize,
    /// Running timers.
    pub timers: usize,
    /// A kept scan.
    pub scan: bool,
}

#[cfg(test)]
mod tests;
