//! The recycle bin (0.20.4's `RecipeStore.trash`, `restore`, `emptyBin`): a deleted recipe goes to the bin with
//! when it was deleted, stays 30 days from then (from 0.20.4's own date after the takeover), and comes back as it
//! was; one that came from Plenty Connect was deleted there too, so it comes back as your own and goes up again.

use serde_json::json;

use crate::json::{self, Obj};
use crate::recipe::{place, Recipe};

/// Days a recipe stays in the bin.
pub const DAYS: i64 = 30;
const DAY_MS: i64 = 86_400_000;

/// A recipe in the bin.
#[derive(Debug, Clone, PartialEq)]
pub struct Binned {
    /// The recipe as it was.
    pub recipe: Recipe,
    /// When it was deleted (ms since 1970).
    pub deleted: i64,
}

impl Binned {
    /// As 0.20.4's bin file holds it: the recipe with `deleted`.
    pub fn to_json(&self) -> Obj {
        let mut o = self.recipe.to_json();
        o.insert("deleted".into(), json!(self.deleted));
        o
    }

    /// From 0.20.4's bin file.
    pub fn from_json(o: &Obj) -> Binned {
        let mut recipe = Recipe::from_json(o, 0);
        recipe.extra.remove("deleted");
        Binned {
            recipe,
            deleted: json::long_or(o, "deleted", 0),
        }
    }

    /// Gone for good at this moment (30 days after it was deleted).
    pub fn expired(&self, now: i64) -> bool {
        self.deleted < now - DAYS * DAY_MS
    }

    /// When it goes for good.
    pub fn goes_at(&self) -> i64 {
        self.deleted + DAYS * DAY_MS
    }

    /// Bring it back: as it was; one from the server comes back as your own (it was deleted there too).
    pub fn restored(&self) -> Recipe {
        let mut r = self.recipe.clone();
        if !r.remote.is_empty() {
            let mine = r.is_mine();
            r.remote.clear();
            r.rev = 0;
            r.dirty = false;
            r.owner.clear();
            r.view_only = false;
            if !mine {
                r.share = "private".to_string();
                r.place = place::ACCOUNT.to_string();
            }
        }
        r
    }
}

/// The bin, newest first, without what's expired.
pub fn kept(mut bin: Vec<Binned>, now: i64) -> Vec<Binned> {
    bin.retain(|b| !b.expired(now));
    bin.sort_by_key(|b| std::cmp::Reverse(b.deleted));
    bin
}

/// The photo names nothing uses any more (not a recipe, not one in the bin, not a kept scan's), among `photos`.
pub fn unused_photos(
    photos: &[String],
    recipes: &[Recipe],
    bin: &[Binned],
    scan: &[String],
) -> Vec<String> {
    let used = |n: &String| {
        recipes
            .iter()
            .chain(bin.iter().map(|b| &b.recipe))
            .any(|r| &r.photo == n || r.pages.contains(n))
            || scan.contains(n)
    };
    photos.iter().filter(|n| !used(n)).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_days_and_restore() {
        let r = Recipe {
            id: "r".into(),
            name: "Soup".into(),
            remote: "x.r".into(),
            owner: "Sam".into(),
            share: "household".into(),
            view_only: true,
            ..Recipe::default()
        };
        let b = Binned {
            recipe: r,
            deleted: 1_000 * DAY_MS,
        };
        let back = Binned::from_json(&b.to_json());
        assert_eq!(back, b);
        assert!(!b.expired(1_030 * DAY_MS));
        assert!(b.expired(1_030 * DAY_MS + 1));
        assert_eq!(b.goes_at(), 1_030 * DAY_MS);
        let r = b.restored();
        assert!(r.remote.is_empty() && r.owner.is_empty() && !r.view_only);
        assert_eq!(r.share, "private");
        let mine = Binned {
            recipe: Recipe {
                remote: "x.m".into(),
                share: "household".into(),
                ..Recipe::default()
            },
            deleted: 0,
        };
        assert_eq!(mine.restored().share, "household");
        let list = kept(
            vec![
                b.clone(),
                Binned {
                    deleted: 1_020 * DAY_MS,
                    ..b.clone()
                },
            ],
            1_031 * DAY_MS,
        );
        assert_eq!(list.len(), 1);
        let photos = vec![
            "a.jpg".to_string(),
            "b.jpg".to_string(),
            "c.jpg".to_string(),
            "d.jpg".to_string(),
        ];
        let rs = vec![Recipe {
            photo: "a.jpg".into(),
            ..Recipe::default()
        }];
        let bin = vec![Binned {
            recipe: Recipe {
                pages: vec!["b.jpg".into()],
                ..Recipe::default()
            },
            deleted: 0,
        }];
        assert_eq!(
            unused_photos(&photos, &rs, &bin, &["c.jpg".to_string()]),
            ["d.jpg"]
        );
    }
}
