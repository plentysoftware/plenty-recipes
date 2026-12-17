//! The app's own export and Send once (0.20.4's `RecipesData`): `plenty-recipes-YYYY-MM-DD-HHmm.zip` holding
//! `plenty-recipes.json` (your recipes, books, plan and cooking history), `photos/` (as many photos as fit in
//! [`PHOTO_BUDGET`]) and `schema/<id>.json` (each recipe in schema.org form, for other recipe apps). 0.20.4 reads the
//! new file and the new app reads 0.20.4's ([`crate::imports`]). Send once is the same zip with only the recipes
//! and their photos, as one line of text after [`SEND_PREFIX`].

use std::io::Write;

use base64::Engine as _;
use serde_json::{json, Map, Value};

use crate::bin::Binned;
use crate::recipe::{Book, Cooked, PlanEntry, Recipe, ShopItem};
use crate::schema;

/// What starts a Send once code with recipes and their photos (0.20.1 on); older phones send plain text.
pub const SEND_PREFIX: &str = "PLENTYRECIPES1:";

/// The most photos (in bytes, before packing) one export or Send once carries (40 MB).
pub const PHOTO_BUDGET: u64 = 40 * 1024 * 1024;

/// The photos (name and size in bytes, in the recipes' order) that fit in `budget`, in order: one too big to fit
/// after the others is left out and a smaller one after it still goes; a missing or empty file isn't sent.
///
/// ```
/// let mb = 1024 * 1024;
/// let fit = recipes::export::photos_that_fit(&[("a".into(), 6 * mb), ("b".into(), 5 * mb), ("c".into(), 4 * mb)], 10 * mb);
/// assert_eq!(fit, ["a", "c"]);
/// ```
pub fn photos_that_fit(sizes: &[(String, u64)], budget: u64) -> Vec<String> {
    let mut total = 0u64;
    let mut out = Vec::new();
    for (n, size) in sizes {
        if *size == 0 || total + size > budget {
            continue;
        }
        total += size;
        out.push(n.clone());
    }
    out
}

/// The export's file name for a moment ("plenty-recipes-2026-12-15-1930.zip").
pub fn file_name(at: jiff::civil::DateTime) -> String {
    format!(
        "plenty-recipes-{:04}-{:02}-{:02}-{:02}{:02}.zip",
        at.year(),
        at.month(),
        at.day(),
        at.hour(),
        at.minute()
    )
}

/// Reads a photo by name: its bytes and size, or `None` when it's gone.
pub trait Photos {
    /// The photo's size in bytes, or `None` when it's gone.
    fn size(&self, name: &str) -> Option<u64>;
    /// The photo's bytes, or `None` when it's gone.
    fn read(&self, name: &str) -> Option<Vec<u8>>;
}

/// A zip being written (stored with deflate), entries in order.
struct ZipOut {
    z: zip::ZipWriter<std::io::Cursor<Vec<u8>>>,
}

impl ZipOut {
    fn new() -> ZipOut {
        ZipOut {
            z: zip::ZipWriter::new(std::io::Cursor::new(Vec::new())),
        }
    }

    fn put(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        self.z
            .start_file(name, opts)
            .map_err(|_| "zip".to_string())?;
        self.z.write_all(bytes).map_err(|_| "zip".to_string())
    }

    fn finish(self) -> Result<Vec<u8>, String> {
        self.z
            .finish()
            .map(std::io::Cursor::into_inner)
            .map_err(|_| "zip".to_string())
    }
}

fn photo_names(recipes: &[&Recipe]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in recipes {
        for n in std::iter::once(&r.photo).chain(r.pages.iter()) {
            if !n.is_empty() && !out.contains(n) {
                out.push(n.clone());
            }
        }
    }
    out
}

fn put_photos(z: &mut ZipOut, recipes: &[&Recipe], photos: &dyn Photos) -> Result<(), String> {
    let sizes: Vec<(String, u64)> = photo_names(recipes)
        .into_iter()
        .filter_map(|n| photos.size(&n).map(|s| (n, s)))
        .collect();
    for n in photos_that_fit(&sizes, PHOTO_BUDGET) {
        if let Some(b) = photos.read(&n) {
            z.put(&format!("photos/{n}"), &b)?;
        }
    }
    Ok(())
}

/// What goes in an export.
pub struct Export<'a> {
    /// Every recipe here (only yours go).
    pub recipes: &'a [Recipe],
    /// The books.
    pub books: &'a [Book],
    /// The plan (only the meals you put on it go).
    pub plan: &'a [PlanEntry],
    /// Cooking history (only your recipes' goes).
    pub history: &'a [Cooked],
    /// The app's own shopping list (only when it's ticked in Choose what to export; 0.20.4 reads past it).
    pub shop: &'a [ShopItem],
}

/// The recycle bin's key in `plenty-recipes.json` (17 Dec): your recipes waiting there, each as 0.20.4's bin file
/// held one (the recipe with `deleted`). 0.20.4 and the first Rust builds leave it.
pub const BIN_KEY: &str = "bin";

/// The app's own zip.
pub fn zip(e: &Export<'_>, photos: &dyn Photos) -> Result<Vec<u8>, String> {
    zip_with_bin(e, &[], photos)
}

/// [`zip`], with your recipes in the bin under [`BIN_KEY`] and their photos after the others' (in the same budget).
pub fn zip_with_bin(
    e: &Export<'_>,
    bin: &[Binned],
    photos: &dyn Photos,
) -> Result<Vec<u8>, String> {
    let mine: Vec<&Recipe> = e.recipes.iter().filter(|r| r.is_mine()).collect();
    let binned: Vec<&Binned> = bin.iter().filter(|b| b.recipe.is_mine()).collect();
    let mut o = Map::new();
    o.insert("app".into(), json!("Plenty Recipes"));
    o.insert("version".into(), json!(1));
    o.insert(
        "recipes".into(),
        Value::Array(mine.iter().map(|r| Value::Object(r.to_json())).collect()),
    );
    o.insert(
        "books".into(),
        Value::Array(e.books.iter().map(|b| Value::Object(b.to_json())).collect()),
    );
    o.insert(
        "plan".into(),
        Value::Array(
            e.plan
                .iter()
                .filter(|p| p.from.is_empty())
                .map(|p| Value::Object(p.to_json()))
                .collect(),
        ),
    );
    o.insert(
        "history".into(),
        Value::Array(
            e.history
                .iter()
                .filter(|h| mine.iter().any(|r| r.id == h.recipe_id))
                .map(|h| Value::Object(h.to_json()))
                .collect(),
        ),
    );
    if !e.shop.is_empty() {
        o.insert(
            "shopping".into(),
            Value::Array(e.shop.iter().map(|i| Value::Object(i.to_json())).collect()),
        );
    }
    if !binned.is_empty() {
        o.insert(
            BIN_KEY.into(),
            Value::Array(binned.iter().map(|b| Value::Object(b.to_json())).collect()),
        );
    }
    let mut z = ZipOut::new();
    let text = serde_json::to_string_pretty(&Value::Object(o)).map_err(|_| "json".to_string())?;
    z.put("plenty-recipes.json", text.as_bytes())?;
    let with_bin: Vec<&Recipe> = mine
        .iter()
        .copied()
        .chain(binned.iter().map(|b| &b.recipe))
        .collect();
    put_photos(&mut z, &with_bin, photos)?;
    for r in &mine {
        let s = serde_json::to_string_pretty(&Value::Object(schema::to_json(r)))
            .map_err(|_| "json".to_string())?;
        z.put(&format!("schema/{}.json", r.id), s.as_bytes())?;
    }
    z.finish()
}

/// Send once: `recipes` with their photos and page scans, as the app's own file in a line of text. Only the recipes
/// go (not the plan, history or who they're shared with).
pub fn send_text(recipes: &[Recipe], photos: &dyn Photos) -> Result<String, String> {
    let all: Vec<&Recipe> = recipes.iter().collect();
    let mut o = Map::new();
    o.insert("app".into(), json!("Plenty Recipes"));
    o.insert("version".into(), json!(1));
    o.insert(
        "recipes".into(),
        Value::Array(all.iter().map(|r| Value::Object(r.to_json())).collect()),
    );
    let mut z = ZipOut::new();
    z.put(
        "plenty-recipes.json",
        Value::Object(o).to_string().as_bytes(),
    )?;
    put_photos(&mut z, &all, photos)?;
    let bytes = z.finish()?;
    Ok(format!(
        "{SEND_PREFIX}{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// What a Send once text held: the zip's bytes (read them with [`crate::imports::read`]), or `None` when it isn't
/// a 0.20.1-or-newer code (then it's a recipe as plain text, [`crate::text::parse`]).
pub fn from_send_text(text: &str) -> Option<Vec<u8>> {
    let t = text.trim().strip_prefix(SEND_PREFIX)?;
    let b = base64::engine::general_purpose::STANDARD
        .decode(t.trim().as_bytes())
        .ok()?;
    (b.len() as u64 <= crate::imports::MAX_FILE).then_some(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Ingredient;

    pub(crate) struct Mem(pub Vec<(String, Vec<u8>)>);

    impl Photos for Mem {
        fn size(&self, name: &str) -> Option<u64> {
            self.0
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, b)| b.len() as u64)
        }
        fn read(&self, name: &str) -> Option<Vec<u8>> {
            self.0
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, b)| b.clone())
        }
    }

    #[test]
    fn photos_up_to_the_budget_go_in_order() {
        // Recipes0201Test.photosUpToTheBudgetGoInOrder
        let mb = 1024 * 1024;
        let s = |v: &[(&str, u64)]| {
            v.iter()
                .map(|(n, x)| (n.to_string(), *x))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            photos_that_fit(&s(&[("a", 2 * mb), ("b", 3 * mb)]), 10 * mb),
            ["a", "b"]
        );
        assert_eq!(
            photos_that_fit(&s(&[("a", 6 * mb), ("b", 5 * mb), ("c", 4 * mb)]), 10 * mb),
            ["a", "c"]
        );
        assert_eq!(photos_that_fit(&s(&[("a", 10 * mb)]), 10 * mb), ["a"]);
        assert_eq!(photos_that_fit(&s(&[("a", 0), ("b", 1)]), 10 * mb), ["b"]);
        assert!(photos_that_fit(&[], PHOTO_BUDGET).is_empty());
        assert_eq!(SEND_PREFIX, "PLENTYRECIPES1:");
    }

    #[test]
    fn export_and_back() {
        let mine = Recipe {
            id: "r1".into(),
            name: "Pavlova".into(),
            ingredients: vec![Ingredient::line("4 egg whites")],
            photo: "abc.jpg".into(),
            pages: vec!["p1.jpg".into()],
            share: "household".into(),
            ..Recipe::default()
        };
        let theirs = Recipe {
            id: "r2".into(),
            name: "Sam's".into(),
            owner: "Sam".into(),
            ..Recipe::default()
        };
        let mut meal = PlanEntry::new("m1", "2026-12-15", "dinner");
        meal.recipe_id = "r1".into();
        let mut household = PlanEntry::new("m2", "2026-12-16", "dinner");
        household.from = "Sarah".into();
        household.text = "Tacos".into();
        let history = vec![
            Cooked {
                id: "c1".into(),
                recipe_id: "r1".into(),
                name: "Pavlova".into(),
                at: 5,
                serves: 0,
            },
            Cooked {
                id: "c2".into(),
                recipe_id: "r2".into(),
                name: "Sam's".into(),
                at: 6,
                serves: 0,
            },
        ];
        let photos = Mem(vec![
            ("abc.jpg".into(), vec![1, 2, 3]),
            ("p1.jpg".into(), vec![4]),
        ]);
        let zip_bytes = zip(
            &Export {
                recipes: &[mine.clone(), theirs],
                books: &[Book::named("Nan")],
                plan: &[meal, household],
                history: &history,
                shop: &[],
            },
            &photos,
        )
        .unwrap();
        let got = crate::imports::read(&zip_bytes, Some("x.zip")).unwrap();
        assert_eq!(got.recipes.len(), 1);
        assert_eq!(got.recipes[0].name, "Pavlova");
        assert_eq!(
            got.photo(&got.recipes[0].photo),
            Some([1u8, 2, 3].as_slice())
        );
        assert_eq!(got.recipes[0].pages.len(), 1);
        assert_eq!(got.books.len(), 1);
        assert_eq!(got.plan.len(), 1);
        assert_eq!(got.history.len(), 1);
        // made yours, with fresh ids that the meal and history follow
        let mut n = 0;
        let f = crate::imports::fresh(
            got,
            || {
                n += 1;
                format!("new{n}")
            },
            9,
        );
        assert_eq!(f.recipes[0].id, "new1");
        assert_eq!(f.recipes[0].share, "private");
        assert_eq!(f.plan[0].recipe_id, "new1");
        assert_eq!(f.history[0].recipe_id, "new1");
    }

    #[test]
    fn send_once_both_ways() {
        let r = Recipe {
            id: "r1".into(),
            name: "Scones".into(),
            photo: "s.jpg".into(),
            ..Recipe::default()
        };
        let text = send_text(&[r], &Mem(vec![("s.jpg".into(), vec![9; 10])])).unwrap();
        assert!(text.starts_with(SEND_PREFIX));
        let bytes = from_send_text(&text).unwrap();
        let got = crate::imports::read(&bytes, None).unwrap();
        assert_eq!(got.recipes[0].name, "Scones");
        assert_eq!(got.photos.len(), 1);
        assert!(from_send_text("# Scones\n## Ingredients").is_none());
        assert!(from_send_text("PLENTYRECIPES1:not base64!!").is_none());
    }

    #[test]
    fn names_the_file() {
        let at = jiff::civil::date(2026, 12, 5).at(9, 3, 0, 0);
        assert_eq!(file_name(at), "plenty-recipes-2026-12-05-0903.zip");
    }
}
