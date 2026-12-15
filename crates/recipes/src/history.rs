//! Cooking history (0.20.4's `CookingHistory`): "We cooked this" adds today once a day per recipe, each recipe shows
//! when it was last made and how often, and Not cooked lately sorts by it. Days are the phone's own days.

use jiff::tz::TimeZone;
use jiff::Timestamp;

use crate::recipe::{Cooked, Recipe};
use crate::words::{count, fill, w};

/// The day (yyyy-MM-dd) a moment falls on, in `zone`.
pub fn day_of(ms: i64, zone: &TimeZone) -> String {
    Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(zone.clone()).date().to_string())
        .unwrap_or_default()
}

/// Newest first, as 0.20.4 keeps them.
pub fn sorted(mut list: Vec<Cooked>) -> Vec<Cooked> {
    list.sort_by_key(|c| std::cmp::Reverse(c.at));
    list
}

/// "We cooked this": adds `cooked` unless that recipe is already in the history today. Returns whether it was added
/// ("Added to your cooking history" / "Already in your cooking history today").
pub fn add(list: &mut Vec<Cooked>, cooked: Cooked, zone: &TimeZone) -> bool {
    let today = day_of(cooked.at, zone);
    if list
        .iter()
        .any(|c| c.recipe_id == cooked.recipe_id && day_of(c.at, zone) == today)
    {
        return false;
    }
    list.push(cooked);
    list.sort_by_key(|c| std::cmp::Reverse(c.at));
    true
}

/// Brought in from a backup: the ones not here already (the same id, or the same recipe on the same day).
pub fn merge(list: &mut Vec<Cooked>, incoming: &[Cooked], zone: &TimeZone) -> usize {
    let mut added = 0;
    for x in incoming {
        let day = day_of(x.at, zone);
        let here = list
            .iter()
            .any(|c| c.id == x.id || (c.recipe_id == x.recipe_id && day_of(c.at, zone) == day));
        if !here {
            list.push(x.clone());
            added += 1;
        }
    }
    list.sort_by_key(|c| std::cmp::Reverse(c.at));
    added
}

/// When a recipe was last cooked and how many times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// The last time (ms since 1970).
    pub last: i64,
    /// How many times.
    pub times: usize,
}

/// Each recipe's [`Summary`], by recipe id.
pub fn summary(list: &[Cooked]) -> Vec<(String, Summary)> {
    let mut out: Vec<(String, Summary)> = Vec::new();
    for c in list {
        match out.iter_mut().find(|(id, _)| *id == c.recipe_id) {
            Some((_, s)) => {
                s.last = s.last.max(c.at);
                s.times += 1;
            }
            None => out.push((
                c.recipe_id.clone(),
                Summary {
                    last: c.at,
                    times: 1,
                },
            )),
        }
    }
    out
}

/// A recipe's summary, if it's ever been cooked.
pub fn of(summaries: &[(String, Summary)], recipe_id: &str) -> Option<Summary> {
    summaries
        .iter()
        .find(|(id, _)| id == recipe_id)
        .map(|(_, s)| *s)
}

/// "Last cooked today", "Last cooked 3 days ago · 5 times", or `None` when it's never been cooked. `ago` is the
/// relative words for a day before today ("3 days ago", Language and region's), from the app.
pub fn words(
    s: Option<Summary>,
    now: i64,
    zone: &TimeZone,
    ago: &dyn Fn(i64) -> String,
) -> Option<String> {
    let s = s?;
    let when = if day_of(s.last, zone) == day_of(now, zone) {
        w("rc_today").to_lowercase()
    } else {
        ago(s.last).to_lowercase()
    };
    let mut out = fill("rc_last_cooked_x", &[&when]);
    if s.times > 1 {
        out.push_str(" · ");
        out.push_str(&count("rc_cooked_times", s.times as i64));
    }
    Some(out)
}

/// A new entry for "We cooked this".
pub fn cooked(id: &str, r: &Recipe, at: i64, serves: i64) -> Cooked {
    Cooked {
        id: id.to_string(),
        recipe_id: r.id.clone(),
        name: r.name.clone(),
        at,
        serves,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400_000;

    #[test]
    fn once_a_day_and_summaries() {
        let z = TimeZone::fixed(jiff::tz::offset(10));
        let r = Recipe {
            id: "r1".into(),
            name: "Soup".into(),
            ..Recipe::default()
        };
        let t = 1_765_700_000_000; // 14 December 2025, evening in Brisbane
        let mut list = Vec::new();
        assert!(add(&mut list, cooked("a", &r, t, 4), &z));
        assert!(!add(&mut list, cooked("b", &r, t + 60_000, 4), &z));
        assert!(add(&mut list, cooked("c", &r, t + DAY, 0), &z));
        assert_eq!(list[0].id, "c");
        let s = summary(&list);
        assert_eq!(
            of(&s, "r1"),
            Some(Summary {
                last: t + DAY,
                times: 2
            })
        );
        assert_eq!(of(&s, "nope"), None);
        let ago = |_: i64| "3 days ago".to_string();
        assert_eq!(
            words(of(&s, "r1"), t + DAY, &z, &ago).as_deref(),
            Some("Last cooked today · 2 times")
        );
        assert_eq!(
            words(of(&s, "r1"), t + 4 * DAY, &z, &ago).as_deref(),
            Some("Last cooked 3 days ago · 2 times")
        );
        assert_eq!(words(None, t, &z, &ago), None);
        // a backup brings in only what isn't here
        let incoming = vec![
            cooked("a", &r, t, 4),
            cooked("z", &r, t + 30_000, 4),
            cooked("y", &r, t - 5 * DAY, 2),
        ];
        assert_eq!(merge(&mut list, &incoming, &z), 1);
        assert_eq!(day_of(0, &TimeZone::UTC), "1970-01-01");
    }
}
