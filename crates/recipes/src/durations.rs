//! Times in words (0.20.4's `Durations`): every time a step mentions ("Simmer for 20-25 minutes" is 20 minutes, the
//! shorter end, so nothing burns), ISO 8601 durations from recipe websites ("PT1H30M"), and times shown short
//! ("1 hr 10") or as a timer's countdown ("4:05").

use std::sync::OnceLock;

use regex::Regex;

use crate::ingredient::number;

/// A time found in a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// How long, in seconds.
    pub seconds: i64,
    /// Where it is in the step (byte offsets, start and end).
    pub range: (usize, usize),
    /// The words as written ("20-25 minutes").
    pub words: String,
}

const UNIT: &str = "(hours?|hrs?|h|minutes?|mins?|m|seconds?|secs?|s)";
const NUM: &str = "([0-9]+(?:[.,][0-9]+)?\\s*[½¼¾]?|[½¼¾])";

fn re(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

fn one() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    re(
        &R,
        &format!("(?i){NUM}\\s*(?:-|–|to)?\\s*(?:[0-9]+(?:[.,][0-9]+)?)?\\s*{UNIT}\\b"),
    )
}

fn pair() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    re(
        &R,
        &format!("(?i){NUM}\\s*(hours?|hrs?|h)\\b\\s*(?:and\\s+)?{NUM}\\s*(minutes?|mins?|m)\\b"),
    )
}

fn unit_seconds(u: &str) -> f64 {
    match u.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('h') => 3600.0,
        Some('m') => 60.0,
        _ => 1.0,
    }
}

/// Every time mentioned in a step, in order. A bare "m" or "s" only counts straight after a number ("20m"), so
/// "2 small onions" isn't one.
///
/// ```
/// let f = recipes::durations::find("Roast for 1 hr 30 min, then rest 10 minutes.");
/// assert_eq!(f.iter().map(|x| x.seconds).collect::<Vec<_>>(), [5400, 600]);
/// ```
pub fn find(text: &str) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    let mut taken = vec![false; text.len()];
    if let Some(p) = pair() {
        for c in p.captures_iter(text) {
            let (Some(m), Some(h), Some(min)) = (c.get(0), c.get(1), c.get(3)) else {
                continue;
            };
            let (Some(h), Some(min)) = (number(h.as_str()), number(min.as_str())) else {
                continue;
            };
            out.push(Found {
                seconds: (h * 3600.0 + min * 60.0) as i64,
                range: (m.start(), m.end()),
                words: m.as_str().trim().to_string(),
            });
            for t in taken.iter_mut().take(m.end()).skip(m.start()) {
                *t = true;
            }
        }
    }
    if let Some(o) = one() {
        for c in o.captures_iter(text) {
            let (Some(m), Some(n), Some(unit)) = (c.get(0), c.get(1), c.get(2)) else {
                continue;
            };
            if taken
                .get(m.start()..m.end())
                .is_some_and(|s| s.iter().any(|t| *t))
            {
                continue;
            }
            if unit.as_str().chars().count() == 1 && m.as_str().contains(' ') {
                continue;
            }
            if text
                .get(m.end()..)
                .and_then(|r| r.chars().next())
                .is_some_and(char::is_alphabetic)
            {
                continue;
            }
            let Some(n) = number(n.as_str()) else {
                continue;
            };
            let secs = (n * unit_seconds(unit.as_str())) as i64;
            if secs <= 0 || secs > 48 * 3600 {
                continue;
            }
            out.push(Found {
                seconds: secs,
                range: (m.start(), m.end()),
                words: m.as_str().trim().to_string(),
            });
        }
    }
    out.sort_by_key(|f| f.range.0);
    out
}

/// ISO 8601 durations as recipe websites give them ("PT1H30M", "P0DT0H45M"): minutes, or 0. Anything else is read
/// as words ("1 hr 10 mins").
///
/// ```
/// assert_eq!(recipes::durations::iso_minutes("PT1H30M"), 90);
/// ```
pub fn iso_minutes(iso: &str) -> i64 {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let t = iso.trim();
    if t.is_empty() {
        return 0;
    }
    let Some(c) = re(
        &R,
        r"(?i)^P(?:([0-9]+)D)?(?:T(?:([0-9]+(?:\.[0-9]+)?)H)?(?:([0-9]+(?:\.[0-9]+)?)M)?(?:([0-9]+(?:\.[0-9]+)?)S)?)?$",
    )
    .and_then(|r| r.captures(t)) else {
        return words_minutes(t);
    };
    let g = |i: usize| -> f64 {
        c.get(i)
            .and_then(|m| m.as_str().parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    (g(1) * 1440.0 + g(2) * 60.0 + g(3) + g(4) / 60.0) as i64
}

/// "1 hr 10 mins", "45 minutes", "45": minutes, or 0.
pub fn words_minutes(text: &str) -> i64 {
    let t = text.trim();
    if t.is_empty() {
        return 0;
    }
    if let Ok(n) = t.parse::<i32>() {
        return i64::from(n);
    }
    find(t).iter().map(|f| f.seconds).sum::<i64>() / 60
}

/// 25 → "25 min", 70 → "1 hr 10", 120 → "2 hr", 0 → "".
pub fn short(minutes: i64) -> String {
    if minutes <= 0 {
        String::new()
    } else if minutes < 60 {
        format!("{minutes} min")
    } else if minutes % 60 == 0 {
        format!("{} hr", minutes / 60)
    } else {
        format!("{} hr {}", minutes / 60, minutes % 60)
    }
}

/// A timer's time left: "4:05", "1:02:09" (a part second counts as a whole one).
pub fn clock(ms: i64) -> String {
    let total = ((ms + 999) / 1000).max(0);
    let (h, m, s) = (total / 3600, (total / 60) % 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(text: &str) -> Vec<i64> {
        find(text).iter().map(|f| f.seconds).collect()
    }

    #[test]
    fn times_in_steps() {
        // ParsersTest.timesInSteps
        let a = find("Simmer for 20-25 minutes, stirring often.");
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].seconds, 20 * 60);
        assert_eq!(a[0].words, "20-25 minutes");
        assert_eq!(
            secs("Roast for 1 hr 30 min, then rest 10 minutes."),
            [90 * 60, 10 * 60]
        );
        assert_eq!(secs("Bake for 1½ hours"), [90 * 60]);
        assert!(find("Add 2 small onions and 3 medium carrots.").is_empty());
        assert_eq!(iso_minutes("PT45M"), 45);
        assert_eq!(iso_minutes("PT1H30M"), 90);
        assert_eq!(words_minutes("1 hr 10 mins"), 70);
        assert_eq!(short(70), "1 hr 10");
        assert_eq!(clock(245_000), "4:05");
        // the handover's §8 examples
        assert_eq!(secs("Cook for 20 minutes"), [1200]);
        assert_eq!(secs("Braise 1 hour 15 min"), [4500]);
        assert_eq!(secs("Simmer 10–15 minutes"), [600]);
        assert_eq!(secs("Rest 20m"), [1200]);
        assert_eq!(secs("Use 2 m of string"), Vec::<i64>::new());
        assert_eq!(secs("Leave 3 days"), Vec::<i64>::new());
        assert_eq!(iso_minutes("P0DT0H45M"), 45);
        assert_eq!(iso_minutes("P1D"), 1440);
        assert_eq!(iso_minutes("about 1 hour"), 60);
        assert_eq!(iso_minutes(""), 0);
        assert_eq!(words_minutes("45"), 45);
        assert_eq!(short(120), "2 hr");
        assert_eq!(short(0), "");
        assert_eq!(clock(3_729_000), "1:02:09");
        assert_eq!(clock(-5), "0:00");
    }
}
