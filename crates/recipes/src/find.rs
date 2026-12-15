//! Finding recipes (0.20.4's Recipes tab and Find tab): the search (every word must match the recipe's name,
//! ingredients, tags, books, steps or notes), the chips (All, Mine, Family, Favourites, a book), the sort (Newest
//! first, A to Z, Quickest first, Not cooked lately), and Find (Cook with… any or all of some ingredients, the time I
//! have, the effort), most matches first, then quickest.

use crate::books::is_shared;
use crate::history::{of, Summary};
use crate::recipe::{place, Effort, Recipe};

/// A chip on the Recipes tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chip {
    /// Every recipe.
    All,
    /// Yours and not the household's.
    Mine,
    /// Someone else's, the household's, or yours shared.
    Family,
    /// Favourites.
    Favourites,
    /// The recipes in a book.
    Book(String),
}

/// How the list is sorted (`sort` in settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// "recent": newest first (by when it was made).
    Newest,
    /// "az".
    AToZ,
    /// "quick": quickest first, those with no time last.
    Quickest,
    /// "cooked": not cooked for longest first, never cooked at the very top.
    NotCookedLately,
}

impl Sort {
    /// The setting's word.
    pub fn key(self) -> &'static str {
        match self {
            Sort::Newest => "recent",
            Sort::AToZ => "az",
            Sort::Quickest => "quick",
            Sort::NotCookedLately => "cooked",
        }
    }

    /// From the setting's word (anything else is Newest first).
    pub fn of(key: &str) -> Sort {
        match key {
            "az" => Sort::AToZ,
            "quick" => Sort::Quickest,
            "cooked" => Sort::NotCookedLately,
            _ => Sort::Newest,
        }
    }
}

fn on_chip(r: &Recipe, chip: &Chip) -> bool {
    match chip {
        Chip::All => true,
        Chip::Mine => r.is_mine() && r.place != place::FAMILY,
        Chip::Family => !r.is_mine() || r.place == place::FAMILY || is_shared(&r.share),
        Chip::Favourites => r.favourite,
        Chip::Book(b) => r.books.iter().any(|x| x == b),
    }
}

/// Whether a recipe matches a search: every word of it is somewhere in the recipe.
pub fn matches(r: &Recipe, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let text = r.search_text();
    q.split(' ')
        .filter(|w| !w.trim().is_empty())
        .all(|w| text.contains(w))
}

/// Sorts recipes.
pub fn sort(list: &mut [&Recipe], how: Sort, history: &[(String, Summary)]) {
    let az = |r: &Recipe| r.name.to_lowercase();
    match how {
        Sort::AToZ => list.sort_by_key(|r| az(r)),
        Sort::Quickest => list.sort_by_key(|r| {
            let m = r.minutes();
            (if m == 0 { i64::MAX } else { m }, az(r))
        }),
        Sort::NotCookedLately => {
            list.sort_by_key(|r| (of(history, &r.id).map_or(0, |s| s.last), az(r)))
        }
        Sort::Newest => list.sort_by_key(|r| std::cmp::Reverse(r.created)),
    }
}

/// The Recipes tab's list: on the chip, matching the search, sorted.
pub fn list<'a>(
    recipes: &'a [Recipe],
    chip: &Chip,
    query: &str,
    how: Sort,
    history: &[(String, Summary)],
) -> Vec<&'a Recipe> {
    let mut out: Vec<&Recipe> = recipes
        .iter()
        .filter(|r| on_chip(r, chip) && matches(r, query))
        .collect();
    sort(&mut out, how, history);
    out
}

/// Does the recipe use this ingredient? "tomato" finds "cherry tomatoes", "tomato paste" and "tinned tomatoes"
/// (plural endings dropped), in the ingredients' items or the name.
pub fn uses(r: &Recipe, word: &str) -> bool {
    let lw = word.trim().to_lowercase();
    let w = lw.strip_suffix("es").unwrap_or(&lw);
    let w = w.strip_suffix('s').unwrap_or(w);
    if w.is_empty() {
        return false;
    }
    r.ingredients
        .iter()
        .any(|i| !i.heading && i.parsed().item.contains(w))
        || r.name.to_lowercase().contains(w)
}

/// What Find was asked for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ask {
    /// Cook with… (lower case).
    pub ingredients: Vec<String>,
    /// Has all of these (else any).
    pub need_all: bool,
    /// The time I have, in minutes (0: any).
    pub max_minutes: i64,
    /// The efforts picked (none: any).
    pub efforts: Vec<Effort>,
}

impl Ask {
    /// Nothing picked ("Pick an ingredient, a time or an effort").
    pub fn is_empty(&self) -> bool {
        self.ingredients.is_empty() && self.max_minutes == 0 && self.efforts.is_empty()
    }

    /// Adds what was typed in the box: commas add several; ones already there aren't added twice.
    pub fn add_typed(&mut self, typed: &str) {
        for t in typed.split(',') {
            let t = t.trim().to_lowercase();
            if !t.is_empty() && !self.ingredients.contains(&t) {
                self.ingredients.push(t);
            }
        }
    }
}

/// Find's results: each recipe with the ingredients it uses, most matches first, then quickest (no time last).
pub fn find<'a>(recipes: &'a [Recipe], ask: &Ask) -> Vec<(&'a Recipe, Vec<String>)> {
    let mut out: Vec<(&Recipe, Vec<String>)> = recipes
        .iter()
        .filter_map(|r| {
            if ask.max_minutes > 0 && (r.minutes() == 0 || r.minutes() > ask.max_minutes) {
                return None;
            }
            if !ask.efforts.is_empty() && !ask.efforts.contains(&r.effort_or_guess()) {
                return None;
            }
            if ask.ingredients.is_empty() {
                return Some((r, Vec::new()));
            }
            let hits: Vec<String> = ask
                .ingredients
                .iter()
                .filter(|w| uses(r, w))
                .cloned()
                .collect();
            if hits.is_empty() || (ask.need_all && hits.len() < ask.ingredients.len()) {
                None
            } else {
                Some((r, hits))
            }
        })
        .collect();
    out.sort_by_key(|(r, hits)| {
        let m = r.minutes();
        (std::cmp::Reverse(hits.len()), if m == 0 { 9999 } else { m })
    });
    out
}

/// "tomato", "tomato and basil", "tomato, basil and garlic" (for "Uses …").
pub fn words(list: &[String]) -> String {
    match list {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => crate::words::fill("rc_x_and_y", &[a, b]),
        [rest @ .., last] => format!("{} {} {last}", rest.join(", "), crate::words::w("rc_and")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Ingredient;

    fn r(id: &str, name: &str, lines: &[&str], minutes: i64, created: i64) -> Recipe {
        Recipe {
            id: id.into(),
            name: name.into(),
            ingredients: lines.iter().map(|l| Ingredient::line(l)).collect(),
            total_minutes: minutes,
            created,
            ..Recipe::default()
        }
    }

    #[test]
    fn find_by_ingredient_time_and_effort() {
        let all = vec![
            r(
                "a",
                "Pasta",
                &["500 g cherry tomatoes", "1 bunch basil"],
                25,
                1,
            ),
            r("b", "Soup", &["2 tins tomatoes"], 45, 2),
            r(
                "c",
                "Bruschetta",
                &["2 tbsp tomato paste", "basil leaves"],
                0,
                3,
            ),
            r("d", "Scones", &["3 cups flour"], 20, 4),
        ];
        assert!(uses(&all[0], "Tomatoes"));
        assert!(uses(&all[2], "tomato"));
        assert!(!uses(&all[3], "tomato"));
        let mut ask = Ask::default();
        ask.add_typed("tomato, Basil, tomato");
        assert_eq!(ask.ingredients, ["tomato", "basil"]);
        let any: Vec<&str> = find(&all, &ask)
            .iter()
            .map(|(r, _)| r.id.as_str())
            .collect();
        assert_eq!(any, ["a", "c", "b"]);
        ask.need_all = true;
        let both = find(&all, &ask);
        assert_eq!(both.len(), 2);
        assert_eq!(words(&both[0].1), "tomato and basil");
        let quick = Ask {
            max_minutes: 30,
            ..Ask::default()
        };
        let ids: Vec<&str> = find(&all, &quick)
            .iter()
            .map(|(r, _)| r.id.as_str())
            .collect();
        assert_eq!(ids, ["d", "a"]);
        let easy = Ask {
            efforts: vec![Effort::Easy],
            ..Ask::default()
        };
        assert_eq!(find(&all, &easy).len(), 3);
        assert!(Ask::default().is_empty());
        assert_eq!(words(&["a".into(), "b".into(), "c".into()]), "a, b and c");
    }

    #[test]
    fn search_chips_and_sort() {
        let mut all = vec![
            r("a", "Banana bread", &["3 bananas"], 70, 1),
            r("b", "apple pie", &["4 apples"], 0, 2),
            r("c", "Cheese toastie", &["2 slices cheese"], 10, 3),
        ];
        all[1].favourite = true;
        all[2].owner = "Sam".into();
        all[0].books = vec!["Nan".into()];
        let ids = |v: Vec<&Recipe>| v.iter().map(|r| r.id.clone()).collect::<Vec<_>>();
        assert_eq!(
            ids(list(&all, &Chip::All, "", Sort::Newest, &[])),
            ["c", "b", "a"]
        );
        assert_eq!(
            ids(list(&all, &Chip::All, "", Sort::AToZ, &[])),
            ["b", "a", "c"]
        );
        assert_eq!(
            ids(list(&all, &Chip::All, "", Sort::Quickest, &[])),
            ["c", "a", "b"]
        );
        let h = vec![
            ("a".to_string(), Summary { last: 50, times: 1 }),
            ("c".to_string(), Summary { last: 10, times: 1 }),
        ];
        assert_eq!(
            ids(list(&all, &Chip::All, "", Sort::NotCookedLately, &h)),
            ["b", "c", "a"]
        );
        assert_eq!(
            ids(list(&all, &Chip::Mine, "", Sort::AToZ, &[])),
            ["b", "a"]
        );
        assert_eq!(ids(list(&all, &Chip::Family, "", Sort::AToZ, &[])), ["c"]);
        assert_eq!(
            ids(list(&all, &Chip::Favourites, "", Sort::AToZ, &[])),
            ["b"]
        );
        assert_eq!(
            ids(list(&all, &Chip::Book("Nan".into()), "", Sort::AToZ, &[])),
            ["a"]
        );
        assert_eq!(
            ids(list(&all, &Chip::All, "BANANA  bread", Sort::AToZ, &[])),
            ["a"]
        );
        assert_eq!(
            ids(list(&all, &Chip::All, "banana cheese", Sort::AToZ, &[])),
            Vec::<String>::new()
        );
        assert_eq!(Sort::of("cooked"), Sort::NotCookedLately);
        assert_eq!(Sort::of("odd").key(), "recent");
    }
}
