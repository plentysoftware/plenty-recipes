//! Recipes from text (0.20.4's `RecipeText`): pasted, read from a photo or a PDF page. Finds the name, the
//! ingredients, the method, the serves and times; marks lines a text reader may have got wrong; and, for a scanned
//! cookbook, where one recipe ends and the next begins, with the pages each was on. Also a recipe as plain text, the
//! way Plain text, Share as text and older phones' Send once write it (and [`parse`] reads back).

use std::sync::OnceLock;

use regex::Regex;

use crate::durations::{self, short};
use crate::ingredient;
use crate::recipe::{Ingredient, Recipe};

fn re(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

macro_rules! pattern {
    ($name:ident, $p:expr) => {
        fn $name() -> Option<&'static Regex> {
            static R: OnceLock<Option<Regex>> = OnceLock::new();
            re(&R, $p)
        }
    };
}

pattern!(
    ing_head,
    r"(?i)^\s*(ingredients?|you will need|you'll need|what you need)\s*:?\s*$"
);
pattern!(
    method_head,
    r"(?i)^\s*(method|directions?|instructions?|preparation|steps?|how to make( it)?)\s*:?\s*$"
);
pattern!(
    notes_head,
    r"(?i)^\s*(notes?|tips?|cook'?s notes?|variations?)\s*:?\s*$"
);
pattern!(
    serves_re,
    r"(?i)\b(?:serves|servings|serving|makes|yield|feeds|for)\s*:?\s*([0-9]+)(?:\s*(?:-|–|to)\s*[0-9]+)?"
);
pattern!(
    prep_re,
    r"(?i)\bprep(?:aration)?(?:\s*time)?\s*:?\s*([^|·,\n]+)"
);
pattern!(
    cook_re,
    r"(?i)\bcook(?:ing)?(?:\s*time)?\s*:?\s*([^|·,\n]+)"
);
pattern!(
    total_re,
    r"(?i)\b(?:total|ready in|time)\s*(?:time)?\s*:?\s*([^|·,\n]+)"
);
pattern!(step_number, r"(?i)^\s*(?:step\s*)?([0-9]{1,2})[.):]\s+");
pattern!(bullet, r"^\s*[-•*▪◦·]\s+");
pattern!(misread, r"[0-9][lIO]|[lIO][0-9]");
pattern!(
    big_spoons,
    r"(?i)^[0-9]{3,}\s*(?:cups?|tbsp|tsp|teaspoons?|tablespoons?)\b"
);

fn is(r: Option<&'static Regex>, s: &str) -> bool {
    r.is_some_and(|r| r.is_match(s))
}

fn first_group(r: Option<&'static Regex>, s: &str) -> Option<String> {
    r.and_then(|r| r.captures(s))
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

fn strip(r: Option<&'static Regex>, s: &str) -> String {
    match r {
        Some(r) => r.replace(s, "").into_owned(),
        None => s.to_string(),
    }
}

const VERBS: &[&str] = &[
    "preheat",
    "heat",
    "place",
    "put",
    "add",
    "stir",
    "mix",
    "combine",
    "whisk",
    "beat",
    "cook",
    "bake",
    "roast",
    "fry",
    "boil",
    "simmer",
    "bring",
    "pour",
    "serve",
    "season",
    "cut",
    "chop",
    "slice",
    "dice",
    "melt",
    "remove",
    "transfer",
    "spread",
    "sprinkle",
    "cover",
    "leave",
    "rest",
    "drain",
    "toss",
    "grease",
    "line",
    "roll",
    "fold",
    "knead",
    "blend",
    "process",
    "meanwhile",
    "return",
    "reduce",
    "turn",
    "grill",
    "brown",
    "cream",
    "sift",
    "spoon",
    "top",
    "divide",
    "arrange",
    "set",
    "allow",
    "lightly",
    "gently",
    "using",
    "in",
    "when",
    "once",
    "to",
    "using",
    "scatter",
    "garnish",
    "marinate",
    "toast",
];

/// Does this line read like an ingredient: starts with an amount, or a short line with a bullet or a food word?
pub fn looks_like_ingredient(line: &str) -> bool {
    let t = line.trim();
    let n = t.chars().count();
    if t.is_empty() || n > 90 {
        return false;
    }
    if is(step_number(), t) && n > 50 {
        return false;
    }
    if ingredient::parse(t).amount.is_some() {
        return true;
    }
    if is(bullet(), t) && n < 60 {
        return true;
    }
    let lower = t.to_lowercase();
    n < 40
        && !t.ends_with('.')
        && (lower.contains(" to taste")
            || lower.starts_with("salt")
            || lower.starts_with("pepper")
            || lower.ends_with(", to serve")
            || lower.starts_with("oil"))
}

/// Does this line start a method step: numbered, long, or a sentence starting with a cooking verb?
fn looks_like_step(line: &str) -> bool {
    let t = line.trim();
    if is(step_number(), t) {
        return true;
    }
    let n = t.chars().count();
    if n > 70 && t.contains(' ') {
        return true;
    }
    let first = t
        .split(' ')
        .next()
        .unwrap_or("")
        .to_lowercase()
        .trim_matches([',', '.'])
        .to_string();
    !first.is_empty() && VERBS.contains(&first.as_str()) && n > 25
}

fn clean(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Joins lines a page broke in the middle of a sentence (scans and PDFs wrap every line).
fn join_wrapped(lines: &[String], ingredients: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in lines {
        let l = clean(raw);
        if l.is_empty() {
            if out.last().is_some_and(|p| !p.is_empty()) {
                out.push(String::new());
            }
            continue;
        }
        let starts_new = if ingredients {
            looks_like_ingredient(&l)
                && (ingredient::parse(&l).amount.is_some() || is(bullet(), &l))
        } else {
            is(step_number(), &l) || is(bullet(), &l)
        };
        let continues = match out.last() {
            Some(prev) if !prev.is_empty() && !starts_new => {
                let p = prev.trim_end();
                if ingredients {
                    l.chars().next().is_some_and(char::is_lowercase)
                        || prev.ends_with(',')
                        || prev.ends_with(" and")
                        || prev.ends_with(" or")
                } else {
                    !p.ends_with('.') && !p.ends_with(':')
                }
            }
            _ => false,
        };
        if continues {
            if let Some(prev) = out.last_mut() {
                if let Some(cut) = prev.strip_suffix('-') {
                    *prev = format!("{cut}{l}");
                } else {
                    prev.push(' ');
                    prev.push_str(&l);
                }
            }
        } else {
            out.push(l);
        }
    }
    out.into_iter().filter(|s| !s.is_empty()).collect()
}

fn heading_text(l: &str) -> &str {
    let t = l.trim();
    t.strip_prefix("## ").unwrap_or(t)
}

/// One recipe from text; `name_hint` when the text has no clear title (a file's name). `None` when there's neither
/// an ingredient nor a step. The recipe has no id or times yet: the caller gives it those.
///
/// ```
/// let r = recipes::text::parse("# Toast\n## Ingredients\n2 slices bread\n## Method\n1. Toast it.", None).unwrap();
/// assert_eq!((r.name.as_str(), r.ingredients.len(), r.steps.len()), ("Toast", 1, 1));
/// ```
pub fn parse(text: &str, name_hint: Option<&str>) -> Option<Recipe> {
    let normal = text.replace('\r', "");
    let lines: Vec<&str> = normal.split('\n').collect();
    if lines.iter().all(|l| l.trim().is_empty()) {
        return None;
    }
    let mut name = String::new();
    let mut header: Vec<String> = Vec::new();
    let mut ing: Vec<String> = Vec::new();
    let mut steps: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut section = 0;
    let mut saw_headings = false;
    for raw in &lines {
        let l = raw.trim_end();
        if let Some(n) = l.trim().strip_prefix("# ") {
            if name.is_empty() {
                name = n.trim().to_string();
                continue;
            }
        }
        if is(ing_head(), heading_text(l)) {
            section = 1;
            saw_headings = true;
            continue;
        }
        if is(method_head(), heading_text(l)) {
            section = 2;
            saw_headings = true;
            continue;
        }
        if is(notes_head(), heading_text(l)) {
            section = 3;
            continue;
        }
        match section {
            0 => header.push(l.to_string()),
            1 => ing.push(l.to_string()),
            2 => steps.push(l.to_string()),
            _ => notes.push(l.to_string()),
        }
    }
    if !saw_headings {
        // no headings: the ingredients are the run of ingredient-looking lines, the method is what follows
        header.clear();
        ing.clear();
        steps.clear();
        let mut phase = 0;
        for raw in &lines {
            let l = raw.trim_end();
            if let Some(n) = l.trim().strip_prefix("# ") {
                if name.is_empty() {
                    name = n.trim().to_string();
                    continue;
                }
            }
            if !l.trim().is_empty() {
                if phase == 0 && looks_like_ingredient(l) {
                    phase = 1;
                }
                if phase == 1 && !looks_like_ingredient(l) && looks_like_step(l) {
                    phase = 2;
                }
            }
            match phase {
                0 => header.push(l.to_string()),
                1 => ing.push(l.to_string()),
                _ => steps.push(l.to_string()),
            }
        }
    }
    let header_text = header.join("\n");
    if name.is_empty() {
        name = header
            .iter()
            .map(|h| clean(h))
            .find(|h| {
                !h.is_empty() && !is(serves_re(), h) && h.chars().count() < 80 && !is(prep_re(), h)
            })
            .or_else(|| name_hint.map(str::to_string))
            .unwrap_or_default();
    }
    let description = header
        .iter()
        .map(|h| clean(h))
        .filter(|h| {
            !h.is_empty()
                && *h != name
                && !is(serves_re(), h)
                && !is(prep_re(), h)
                && !is(cook_re(), h)
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut ingredients = Vec::new();
    let mut unsure = Vec::new();
    for l in join_wrapped(&ing, true) {
        let t = strip(bullet(), &l);
        if t.ends_with(':') && t.chars().count() < 40 && ingredient::parse(&t).amount.is_none() {
            ingredients.push(Ingredient::heading(t.trim_end_matches(':')));
        } else {
            if suspicious(&t) {
                unsure.push(ingredients.len() as i64);
            }
            ingredients.push(Ingredient::line(&t));
        }
    }
    let steps: Vec<String> = join_wrapped(&steps, false)
        .iter()
        .map(|s| strip(step_number(), &strip(bullet(), s)).trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if ingredients.is_empty() && steps.is_empty() {
        return None;
    }
    let all = format!("{header_text}\n{}", notes.join("\n"));
    let serves = first_group(serves_re(), &all)
        .and_then(|s| s.parse::<i32>().ok())
        .map_or(0, i64::from);
    let prep = first_group(prep_re(), &all).map_or(0, |s| durations::words_minutes(&s));
    let cook = first_group(cook_re(), &all).map_or(0, |s| durations::words_minutes(&s));
    let total = if prep == 0 && cook == 0 {
        first_group(total_re(), &all).map_or(0, |s| durations::words_minutes(&s))
    } else {
        0
    };
    Some(Recipe {
        name: if name.is_empty() {
            "Untitled recipe".to_string()
        } else {
            name
        },
        description: description.chars().take(500).collect(),
        ingredients,
        steps,
        notes: join_wrapped(&notes, false).join("\n"),
        prep_minutes: prep,
        cook_minutes: cook,
        total_minutes: total,
        serves,
        unsure,
        ..Recipe::default()
    })
}

/// A line a text reader may have got wrong: odd characters, a letter for a number ("l00 g"), or an amount that
/// can't be right ("300 cups").
///
/// ```
/// assert!(recipes::text::suspicious("l00 g butter"));
/// assert!(!recipes::text::suspicious("100 g butter, softened"));
/// ```
pub fn suspicious(line: &str) -> bool {
    let odd = line
        .chars()
        .filter(|c| !c.is_alphanumeric() && !" ,.()/-–½⅓⅔¼¾⅛'%&:°".contains(*c))
        .count();
    odd >= 2 || is(misread(), line) || is(big_spoons(), line.trim())
}

/// A recipe found in scanned pages, with the pages (indexes) it was on.
pub type FoundRecipe = (Recipe, Vec<usize>);

/// Several recipes in one text (a scanned book, page after page): a new recipe starts at a title line followed soon
/// after by an ingredients heading or a run of ingredients. Each recipe remembers which pages it was on.
pub fn split(pages: &[String]) -> Vec<FoundRecipe> {
    struct Line {
        text: String,
        page: usize,
    }
    let lines: Vec<Line> = pages
        .iter()
        .enumerate()
        .flat_map(|(i, p)| {
            p.replace('\r', "")
                .split('\n')
                .map(|l| Line {
                    text: l.to_string(),
                    page: i,
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let mut starts: Vec<usize> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.text.trim();
        if t.is_empty()
            || t.chars().count() > 60
            || looks_like_ingredient(t)
            || t.ends_with('.')
            || is(ing_head(), t)
            || is(method_head(), t)
        {
            continue;
        }
        let first = t.chars().next();
        if !first.is_some_and(|c| c.is_uppercase() || c.is_ascii_digit()) {
            continue;
        }
        let ahead: Vec<&str> = lines
            .get(i + 1..lines.len().min(i + 9))
            .unwrap_or(&[])
            .iter()
            .map(|l| l.text.trim())
            .collect();
        let head_at = ahead.iter().position(|a| is(ing_head(), a));
        let method_at = ahead.iter().position(|a| is(method_head(), a));
        let ing_run = ahead.iter().filter(|a| looks_like_ingredient(a)).count();
        let first_real = ahead
            .iter()
            .find(|a| {
                !a.is_empty() && !is(serves_re(), a) && !is(prep_re(), a) && a.chars().count() > 2
            })
            .copied()
            .unwrap_or("");
        let is_start = match head_at {
            Some(h) => method_at.is_none_or(|m| h < m),
            None => ing_run >= 3 && looks_like_ingredient(first_real),
        };
        if is_start && starts.last().is_none_or(|s| i - s > 6) {
            starts.push(i);
        }
    }
    if starts.is_empty() {
        let Some(one) = parse(&pages.join("\n"), None) else {
            return Vec::new();
        };
        return vec![(one, (0..pages.len()).collect())];
    }
    let mut out = Vec::new();
    for (n, s) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(lines.len());
        let Some(part) = lines.get(*s..end) else {
            continue;
        };
        let Some((head, rest)) = part.split_first() else {
            continue;
        };
        let body = rest.iter().map(|l| l.text.as_str()).collect::<Vec<_>>();
        let text = format!("# {}\n{}", head.text.trim(), body.join("\n"));
        let Some(r) = parse(&text, None) else {
            continue;
        };
        if r.ingredients.is_empty() && r.steps.len() < 2 {
            continue;
        }
        let mut on: Vec<usize> = Vec::new();
        for l in part {
            if !on.contains(&l.page) {
                on.push(l.page);
            }
        }
        out.push((r, on));
    }
    out
}

/// A recipe as plain text ("# Name", the facts, "## Ingredients", "## Method", notes, where it's from).
pub fn to_text(r: &Recipe) -> String {
    let mut s = format!("# {}\n", r.name);
    let mut facts: Vec<String> = Vec::new();
    if r.serves > 0 {
        facts.push(format!("Serves {}", r.serves));
    }
    if !r.yield_text.is_empty() {
        facts.push(r.yield_text.clone());
    }
    if r.prep_minutes > 0 {
        facts.push(format!("Prep {}", short(r.prep_minutes)));
    }
    if r.cook_minutes > 0 {
        facts.push(format!("Cook {}", short(r.cook_minutes)));
    }
    if r.total_minutes > 0 && r.prep_minutes == 0 && r.cook_minutes == 0 {
        facts.push(format!("Total {}", short(r.total_minutes)));
    }
    if !facts.is_empty() {
        s.push_str(&facts.join(" · "));
        s.push('\n');
    }
    if !r.description.is_empty() {
        s.push('\n');
        s.push_str(&r.description);
        s.push('\n');
    }
    s.push_str("\n## Ingredients\n");
    for i in &r.ingredients {
        if i.heading {
            s.push_str(&format!("{}:\n", i.text));
        } else {
            s.push_str(&format!("{}\n", i.text));
        }
    }
    s.push_str("\n## Method\n");
    for (i, step) in r.steps.iter().enumerate() {
        s.push_str(&format!("{}. {step}\n", i + 1));
    }
    if !r.notes.is_empty() {
        s.push_str(&format!("\n## Notes\n{}\n", r.notes));
    }
    if !r.source_url.is_empty() {
        s.push_str(&format!("\nFrom {}\n", r.source_url));
    }
    s
}

#[cfg(test)]
mod tests;
