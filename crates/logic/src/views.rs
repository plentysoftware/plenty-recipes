//! What each main screen shows, in words (handover §5): the Recipes tab (Tonight, quick picks, the kept scan, the
//! cards and the list label), Find's results, the Plan's week of day cards, Books' cards, and a recipe's facts. The
//! app turns these into Slint's rows.

use jiff::civil::Date;
use recipes::find::{self, Ask, Chip, Sort};
use recipes::history::{self, Summary};
use recipes::json;
use recipes::plan;
use recipes::recipe::{book_kind, slot, Book, Effort, PlanEntry, Recipe};
use recipes::settings::RECIPES;

use crate::keep::Kept;
use crate::{count, fill, w};

/// A recipe card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Card {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// "35 min · Medium".
    pub line: String,
    /// The accent line ("Emily's", "Uses tomato and basil", "Dinner · Today"), or "".
    pub accent: String,
    /// Its photo's name, or "".
    pub photo: String,
    /// A favourite.
    pub favourite: bool,
}

/// An effort's words.
pub fn effort_words(e: Effort) -> String {
    w(match e {
        Effort::Easy => "rc_effort_easy",
        Effort::Medium => "rc_effort_medium",
        Effort::Project => "rc_effort_project",
    })
}

/// "35 min · Medium".
pub fn facts_line(r: &Recipe) -> String {
    let mut parts = Vec::new();
    let t = recipes::durations::short(r.minutes());
    if !t.is_empty() {
        parts.push(t);
    }
    parts.push(effort_words(r.effort_or_guess()));
    parts.join(" · ")
}

/// Whose it is ("Emily's"), or "" for yours.
pub fn whose(r: &Recipe) -> String {
    if r.owner.is_empty() {
        String::new()
    } else {
        fill("rc_whose", &[&r.owner])
    }
}

/// A card for a recipe, with an accent line.
pub fn card(r: &Recipe, accent: String) -> Card {
    Card {
        id: r.id.clone(),
        name: r.name.clone(),
        line: facts_line(r),
        accent: if accent.is_empty() { whose(r) } else { accent },
        photo: r.photo.clone(),
        favourite: r.favourite,
    }
}

/// The Recipes tab's chips: All · Mine · Family · Favourites, and the open book.
pub fn chips(book: Option<&str>) -> Vec<String> {
    let mut c = vec![
        w("rc_all"),
        w("rc_mine"),
        w("rc_family"),
        w("rc_favourites"),
    ];
    if let Some(b) = book {
        c.push(b.to_string());
    }
    c
}

/// A chip by its place.
pub fn chip_of(i: usize, book: Option<&str>) -> Chip {
    match i {
        1 => Chip::Mine,
        2 => Chip::Family,
        3 => Chip::Favourites,
        4 => book.map(|b| Chip::Book(b.to_string())).unwrap_or(Chip::All),
        _ => Chip::All,
    }
}

/// The saved sort.
pub fn sort_of(k: &Kept) -> Sort {
    Sort::of(&json::text(&k.state.settings_of(RECIPES), "sort"))
}

/// What the Recipes tab shows: the cards and the label ("24 recipes", "Found 3").
pub fn recipes_tab(k: &Kept, chip: &Chip, query: &str, how: Sort) -> (Vec<Card>, String) {
    let sums = history::summary(&k.history);
    let list = find::list(&k.recipes, chip, query, how, &sums);
    let label = if query.trim().is_empty() {
        count("rc_recipes_n", i64::try_from(list.len()).unwrap_or(0))
    } else {
        fill("rc_found_n", &[&list.len().to_string()])
    };
    (
        list.into_iter().map(|r| card(r, String::new())).collect(),
        label,
    )
}

/// Tonight's card ("Dinner · Today"), from the plan.
pub fn tonight(k: &Kept, today: Date) -> Option<Card> {
    let (e, r) = plan::tonight(&k.plan, &k.recipes, today)?;
    Some(card(
        r,
        format!("{} · {}", plan::slot_name(&e.slot), w("rc_today")),
    ))
}

/// Find's results (most matches first, then quickest), each "Uses tomato and basil".
pub fn find_results(k: &Kept, ask: &Ask) -> Vec<Card> {
    find::find(&k.recipes, ask)
        .into_iter()
        .map(|(r, hits)| {
            let accent = if hits.is_empty() {
                String::new()
            } else {
                fill("rc_uses_x", &[&find::words(&hits)])
            };
            card(r, accent)
        })
        .collect()
}

/// A meal on a day card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Meal {
    /// The plan entry's id.
    pub id: String,
    /// "Dinner".
    pub slot: String,
    /// What's for it, with "· Emily" when someone else added it.
    pub name: String,
    /// Its recipe here, or "" for a written meal.
    pub recipe_id: String,
}

/// A day card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Day {
    /// The day.
    pub date: String,
    /// "Mon".
    pub short: String,
    /// "15".
    pub number: String,
    /// "Monday 15 December", for the screen reader and Add a meal.
    pub long: String,
    /// It's today.
    pub today: bool,
    /// Its meals in the day's order.
    pub meals: Vec<Meal>,
}

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

fn day_name(d: Date) -> &'static str {
    DAYS.get(usize::try_from(d.weekday().to_monday_zero_offset()).unwrap_or(0))
        .copied()
        .unwrap_or("Monday")
}

/// A day in words: "Monday 15 December".
pub fn long_day(d: Date) -> String {
    format!(
        "{} {} {}",
        day_name(d),
        d.day(),
        w(&format!("rn_month_{}", d.month()))
    )
}

/// The week's day cards.
pub fn week(k: &Kept, week: &[Date; 7], today: Date) -> Vec<Day> {
    week.iter()
        .map(|d| Day {
            date: d.to_string(),
            short: day_name(*d).chars().take(3).collect(),
            number: d.day().to_string(),
            long: long_day(*d),
            today: *d == today,
            meals: plan::day(&k.plan, *d)
                .into_iter()
                .map(|e| meal(e, &k.recipes))
                .collect(),
        })
        .collect()
}

fn meal(e: &PlanEntry, recipes: &[Recipe]) -> Meal {
    let mut name = plan::meal_name(e, recipes);
    if !e.from.is_empty() && e.from != "me" && e.from != "household" {
        name = format!("{name} · {}", e.from);
    }
    Meal {
        id: e.id.clone(),
        slot: plan::slot_name(&e.slot),
        name,
        recipe_id: if recipes.iter().any(|r| r.id == e.recipe_id) {
            e.recipe_id.clone()
        } else {
            String::new()
        },
    }
}

/// The week card: "23 ingredients this week", or None when the week's recipes have none.
pub fn week_card(k: &Kept, week: &[Date; 7]) -> Option<String> {
    let rs = plan::week_recipes(&k.plan, &k.recipes, week);
    let n = recipes::shopping::week_lines(&rs).len();
    (n > 0).then(|| count("rc_week_ingredients", i64::try_from(n).unwrap_or(0)))
}

/// Which meal?'s choices: (slot, words), the meals turned on in Meals on the plan.
pub fn meals_offered(k: &Kept) -> Vec<(String, String)> {
    recipes::settings::meals(&k.state.settings_of(RECIPES))
        .offered()
        .into_iter()
        .map(|s| (s.to_string(), plan::slot_name(s)))
        .collect()
}

/// A book card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BookCard {
    /// Its name.
    pub name: String,
    /// "Scanned · 18 recipes".
    pub line: String,
    /// "Shared: The household", or "".
    pub shared: String,
}

/// Books' cards: saved books and books named by recipes, A to Z.
pub fn books(k: &Kept) -> Vec<BookCard> {
    let mut all = recipes::books::all(&k.books, &k.recipes);
    all.sort_by_key(|b| b.name.to_lowercase());
    all.iter().map(|b| book_card(b, &k.recipes)).collect()
}

fn book_card(b: &Book, recipes: &[Recipe]) -> BookCard {
    let kind = w(match b.kind.as_str() {
        book_kind::SCANNED => "rc_book_scanned",
        book_kind::PDF => "rc_book_pdf",
        _ => "rc_book_mine",
    });
    let n = recipes.iter().filter(|r| r.books.contains(&b.name)).count();
    BookCard {
        name: b.name.clone(),
        line: format!(
            "{kind} · {}",
            count("rc_recipes_n", i64::try_from(n).unwrap_or(0))
        ),
        shared: if recipes::books::is_shared(&b.share) {
            fill("rc_book_shared_x", &[&share_words(&b.share)])
        } else {
            String::new()
        },
    }
}

/// Sharing in words: "The household", or the people.
pub fn share_words(share: &str) -> String {
    if share.starts_with("household") {
        w("rc_household")
    } else {
        w("rc_shared")
    }
}

/// When a recipe was last cooked: "Last cooked 2 weeks ago", or "Not cooked yet".
pub fn last_cooked(
    k: &Kept,
    id: &str,
    now: i64,
    zone: &jiff::tz::TimeZone,
    ago: &dyn Fn(i64) -> String,
) -> String {
    let s: Option<Summary> = history::of(&history::summary(&k.history), id);
    history::words(s, now, zone, ago).unwrap_or_else(|| w("rc_never_cooked"))
}

/// Days ago in plain words ("3 days ago", "2 weeks ago").
pub fn ago(then: i64, now: i64) -> String {
    plenty_ui::settings::ago(then, now)
}

/// The meal slot for Add to plan when nothing else is said (Dinner).
pub const DEFAULT_SLOT: &str = slot::DINNER;

#[cfg(test)]
mod tests {
    use super::*;
    use recipes::recipe::Ingredient;

    #[test]
    fn cards_tonight_week_and_books() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        k.put_recipe(
            Recipe {
                id: "r1".into(),
                name: "Tomato soup".into(),
                prep_minutes: 10,
                cook_minutes: 25,
                ingredients: vec![
                    Ingredient::line("4 tomatoes"),
                    Ingredient::line("1 cup basil"),
                ],
                books: vec!["Nan".into()],
                owner: "Emily".into(),
                ..Recipe::default()
            },
            1,
        )
        .unwrap();
        let today = jiff::civil::date(2026, 12, 15);
        let mut m = PlanEntry::new("m1", "2026-12-15", "dinner");
        m.recipe_id = "r1".into();
        k.save_plan(vec![m], 1).unwrap();
        let (cards, label) = recipes_tab(&k, &Chip::All, "", Sort::Newest);
        assert_eq!(label, "1 recipe");
        assert_eq!(cards[0].line, "35 min · Medium");
        assert_eq!(cards[0].accent, "Emily's");
        assert_eq!(tonight(&k, today).unwrap().accent, "Dinner · Today");
        let mut ask = Ask::default();
        ask.add_typed("tomato, basil");
        assert_eq!(find_results(&k, &ask)[0].accent, "Uses tomato and basil");
        let wk = plan::week_of(today, jiff::civil::Weekday::Monday);
        let days = week(&k, &wk, today);
        assert_eq!(days[1].short, "Tue");
        assert!(days[1].today);
        assert_eq!(days[1].meals[0].name, "Tomato soup");
        assert_eq!(days[1].long, "Tuesday 15 December");
        assert_eq!(week_card(&k, &wk).unwrap(), "2 ingredients this week");
        assert_eq!(books(&k)[0].line, "Your book · 1 recipe");
        assert_eq!(meals_offered(&k).len(), 3);
    }
}
