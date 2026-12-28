//! Reading an ingredient line ("1½ cups (185 g) plain flour, sifted") into its amount, unit, item and note, so a
//! recipe can be scaled and searched by ingredient, and scaling it (0.20.4's `IngredientParser`, its rules exactly).
//! The line itself is never changed: what can't be read stays as words.

use std::sync::OnceLock;

use regex::Regex;

/// A line read into its parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    /// The amount (the low end of a range like "2-3"), or `None` when there's no number.
    pub amount: Option<f64>,
    /// The high end of a range.
    pub amount_to: Option<f64>,
    /// The unit as written ("cups"), or "".
    pub unit: String,
    /// The ingredient itself, lower case, without the amount, unit or note ("plain flour").
    pub item: String,
    /// The note ("sifted").
    pub note: String,
    /// Where the amount is in the line (byte offsets, start and end), so it can be swapped when scaling.
    pub amount_range: Option<(usize, usize)>,
}

const FRACTIONS: [(char, f64); 15] = [
    ('½', 0.5),
    ('⅓', 1.0 / 3.0),
    ('⅔', 2.0 / 3.0),
    ('¼', 0.25),
    ('¾', 0.75),
    ('⅕', 0.2),
    ('⅖', 0.4),
    ('⅗', 0.6),
    ('⅘', 0.8),
    ('⅙', 1.0 / 6.0),
    ('⅚', 5.0 / 6.0),
    ('⅛', 0.125),
    ('⅜', 0.375),
    ('⅝', 0.625),
    ('⅞', 0.875),
];

fn fraction(c: char) -> Option<f64> {
    FRACTIONS.iter().find(|(f, _)| *f == c).map(|(_, v)| *v)
}

const UNITS_AS_LISTED: &[&str] = &[
    "tablespoons",
    "tablespoon",
    "teaspoons",
    "teaspoon",
    "kilograms",
    "kilogram",
    "millilitres",
    "milliliters",
    "millilitre",
    "milliliter",
    "litres",
    "liters",
    "litre",
    "liter",
    "grams",
    "gram",
    "ounces",
    "ounce",
    "pounds",
    "pound",
    "cups",
    "cup",
    "pinches",
    "pinch",
    "dashes",
    "dash",
    "handfuls",
    "handful",
    "cloves",
    "clove",
    "slices",
    "slice",
    "pieces",
    "piece",
    "bunches",
    "bunch",
    "sprigs",
    "sprig",
    "stalks",
    "stalk",
    "sticks",
    "stick",
    "cans",
    "can",
    "tins",
    "tin",
    "packets",
    "packet",
    "jars",
    "jar",
    "heads",
    "head",
    "fillets",
    "fillet",
    "rashers",
    "rasher",
    "sheets",
    "sheet",
    "drops",
    "drop",
    "tbsp",
    "tbs",
    "tsp",
    "kg",
    "ml",
    "mL",
    "lb",
    "lbs",
    "oz",
    "g",
    "l",
    "L",
    "cm",
    "mm",
    "qt",
    "pt",
    "fl oz",
    "c",
];

/// The units, longest first (a stable sort, as 0.20.4's `sortedByDescending`), so "tablespoons" wins over "tbs".
pub fn units() -> &'static [&'static str] {
    static U: OnceLock<Vec<&'static str>> = OnceLock::new();
    U.get_or_init(|| {
        let mut u: Vec<&'static str> = UNITS_AS_LISTED.to_vec();
        u.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
        u
    })
}

/// Whether `u` is one of the units.
pub fn is_unit(u: &str) -> bool {
    units().contains(&u)
}

/// Units of size, not amount ("a 20 cm tin"): never scaled.
const SIZES: [&str; 2] = ["cm", "mm"];

const NUMBER: &str = "(?:[0-9]+\\s+[0-9]+/[0-9]+|[0-9]+/[0-9]+|[0-9]+(?:[.,][0-9]+)?(?:\\s*[½⅓⅔¼¾⅕⅖⅗⅘⅙⅚⅛⅜⅝⅞])?|[½⅓⅔¼¾⅕⅖⅗⅘⅙⅚⅛⅜⅝⅞])";

fn re(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

fn lead() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    re(
        &R,
        &format!("^\\s*({NUMBER})(?:\\s*(?:-|–|to)\\s*({NUMBER}))?"),
    )
}

fn amount_re() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    re(&R, &format!("({NUMBER})(?:\\s*(?:-|–|to)\\s*({NUMBER}))?"))
}

/// A number as written: "2", "1.5", "1,5", "1/2", "1 1/2", "½", "1½", "1 ½". `None` for anything else.
///
/// ```
/// use recipes::ingredient::number;
/// assert_eq!(number("1 1/2"), Some(1.5));
/// assert_eq!(number("¾"), Some(0.75));
/// assert_eq!(number("1/0"), None);
/// ```
pub fn number(raw: &str) -> Option<f64> {
    let s = raw.trim().replace(',', ".");
    let last = s.chars().last()?;
    if let Some(frac) = fraction(last) {
        let whole = s.get(..s.len() - last.len_utf8()).unwrap_or("").trim();
        return if whole.is_empty() {
            Some(frac)
        } else {
            plain_number(whole).map(|w| w + frac)
        };
    }
    let parts: Vec<&str> = s.split_whitespace().collect();
    if let [w, f] = parts.as_slice() {
        let (n, d) = f.split_once('/')?;
        let (w, n, d) = (digits(w)?, digits(n)?, digits(d)?);
        return (d != 0.0).then_some(w + n / d);
    }
    if let Some((n, d)) = s.split_once('/') {
        let (n, d) = (digits(n)?, digits(d)?);
        return (d != 0.0).then_some(n / d);
    }
    plain_number(&s)
}

fn digits(s: &str) -> Option<f64> {
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

fn plain_number(s: &str) -> Option<f64> {
    let ok = !s.is_empty()
        && s.chars().all(|c| c.is_ascii_digit() || c == '.')
        && s.chars().filter(|c| *c == '.').count() <= 1
        && s.chars().any(|c| c.is_ascii_digit());
    if ok {
        s.parse().ok()
    } else {
        None
    }
}

fn unit_at(s: &str, exclude_sizes: bool) -> Option<&'static str> {
    units().iter().copied().find(|u| {
        (!exclude_sizes || !SIZES.contains(u))
            && s.starts_with(u)
            && !s
                .get(u.len()..)
                .and_then(|r| r.chars().next())
                .is_some_and(char::is_alphabetic)
    })
}

/// Reads a line.
///
/// ```
/// let p = recipes::ingredient::parse("1½ cups (185 g) plain flour, sifted");
/// assert_eq!((p.amount, p.unit.as_str(), p.item.as_str(), p.note.as_str()), (Some(1.5), "cups", "plain flour", "sifted"));
/// ```
pub fn parse(line: &str) -> Parsed {
    let t = line.trim();
    let t = t.strip_prefix('-').unwrap_or(t);
    let t = t.strip_prefix('•').unwrap_or(t);
    let t = t.strip_prefix('*').unwrap_or(t);
    let text = t.trim();
    let offset = line.find(text).unwrap_or(0);
    let mut amount = None;
    let mut to = None;
    let mut rest = text.to_string();
    let mut range = None;
    if let Some(c) = lead().and_then(|r| r.captures(text)) {
        if let Some(whole) = c.get(0) {
            amount = c.get(1).and_then(|m| number(m.as_str()));
            to = c.get(2).and_then(|m| number(m.as_str()));
            rest = text.get(whole.end()..).unwrap_or("").to_string();
            let start = c.get(1).map_or(whole.start(), |m| m.start());
            range = Some((offset + start, offset + whole.end()));
        }
    }
    let mut unit = String::new();
    if amount.is_some() {
        let trimmed = rest.trim_start();
        if let Some(u) = unit_at(trimmed, false) {
            unit = u.to_string();
            rest = trimmed
                .get(u.len()..)
                .unwrap_or("")
                .trim_start_matches(['.', ' '])
                .to_string();
        }
    }
    // "(185 g)" after the unit is a second measure, not part of the item
    let r = rest.trim_start();
    if r.starts_with('(') {
        if let Some(close) = r.find(')') {
            rest = r.get(close + 1..).unwrap_or("").to_string();
        }
    }
    let mut rest = rest.trim().to_string();
    if let Some(r) = rest.strip_prefix("of ") {
        rest = r.trim().to_string();
    }
    let mut note = String::new();
    if let Some(comma) = rest.find(',').filter(|c| *c > 0) {
        note = rest.get(comma + 1..).unwrap_or("").trim().to_string();
        rest = rest.get(..comma).unwrap_or("").trim().to_string();
    }
    if let Some(open) = rest.find('(') {
        if let Some(len) = rest.get(open..).and_then(|s| s.find(')')) {
            let inner = rest
                .get(open + 1..open + len)
                .unwrap_or("")
                .trim()
                .to_string();
            note = [inner, note]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            rest = format!(
                "{}{}",
                rest.get(..open).unwrap_or(""),
                rest.get(open + len + 1..).unwrap_or("")
            )
            .trim()
            .to_string();
        }
    }
    Parsed {
        amount,
        amount_to: to,
        unit,
        item: rest.to_lowercase().trim().to_string(),
        note,
        amount_range: range,
    }
}

/// Every amount with a unit after it in a line ("Butter, 125 g", "(185 g)", "salt, ½ tsp"), sizes left out: each
/// (start, end, amount, high end).
fn measures(line: &str) -> Vec<(usize, usize, f64, Option<f64>)> {
    let Some(r) = amount_re() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = r.captures_at(line, at) {
        let Some(m) = c.get(0) else { break };
        // a match that doesn't count: look again from the next character (as a regex with lookarounds would)
        at = m.start() + 1;
        while at < line.len() && !line.is_char_boundary(at) {
            at += 1;
        }
        let before = line.get(..m.start()).and_then(|s| s.chars().last());
        if before.is_some_and(|b| {
            b.is_alphabetic() || b.is_ascii_digit() || matches!(b, '.' | ',' | '/')
        }) {
            continue;
        }
        let after = line.get(m.end()..).unwrap_or("").trim_start();
        if unit_at(after, true).is_none() {
            // the range may have taken a number that belongs to a unit-less second amount; try the first alone
            if let Some(first) = c.get(1) {
                let after1 = line.get(first.end()..).unwrap_or("").trim_start();
                if c.get(2).is_some() && unit_at(after1, true).is_some() {
                    if let Some(a) = number(first.as_str()) {
                        out.push((first.start(), first.end(), a, None));
                        at = first.end();
                    }
                }
            }
            continue;
        }
        let Some(a) = c.get(1).and_then(|x| number(x.as_str())) else {
            continue;
        };
        out.push((
            m.start(),
            m.end(),
            a,
            c.get(2).and_then(|x| number(x.as_str())),
        ));
        at = m.end();
    }
    out
}

/// The line with its amounts multiplied ("2 cups (500 ml) milk" × 1.5 = "3 cups (750 ml) milk"): the amount at the
/// start, and every other amount with a unit, wherever it is. Sizes ("a 20 cm tin") and lines without a number stay
/// as they are.
///
/// ```
/// use recipes::ingredient::scale;
/// assert_eq!(scale("Butter, 125 g", 2.0), "Butter, 250 g");
/// assert_eq!(scale("2-3 cloves garlic", 2.0), "4–6 cloves garlic");
/// ```
pub fn scale(line: &str, factor: f64) -> String {
    if (factor - 1.0).abs() < 1e-6 {
        return line.to_string();
    }
    let p = parse(line);
    let mut spots: Vec<(usize, usize, f64, Option<f64>)> = Vec::new();
    if let (Some((s, e)), Some(a)) = (p.amount_range, p.amount) {
        if !SIZES.contains(&p.unit.as_str()) {
            spots.push((s, e, a, p.amount_to));
        }
    }
    for m in measures(line) {
        if let Some((_, lead_end)) = p.amount_range {
            if m.0 < lead_end {
                continue;
            }
        }
        spots.push(m);
    }
    spots.sort_by_key(|s| std::cmp::Reverse(s.0));
    let mut out = line.to_string();
    for (s, e, a, to) in spots {
        let shown = match to {
            Some(t) => format!("{}–{}", format(a * factor), format(t * factor)),
            None => format(a * factor),
        };
        if out.is_char_boundary(s) && out.is_char_boundary(e) && s <= e && e <= out.len() {
            out.replace_range(s..e, &shown);
        }
    }
    out
}

/// Kotlin's `roundToInt` and `Math.round`: halves go up.
pub fn round_half_up(v: f64) -> i64 {
    (v + 0.5).floor() as i64
}

/// An amount in nice words: 1.5 → "1½", 0.333 → "⅓", 250 → "250", 2.25 → "2¼", 1.7 → "1.7", 12.4 → "12".
///
/// ```
/// use recipes::ingredient::format;
/// assert_eq!(format(2.25), "2¼");
/// assert_eq!(format(1.7), "1.7");
/// ```
pub fn format(v: f64) -> String {
    if v <= 0.0 || !v.is_finite() {
        return "0".to_string();
    }
    let whole = v.trunc() as i64;
    let frac = v - v.trunc();
    let nice: [(f64, &str); 8] = [
        (0.0, ""),
        (0.125, "⅛"),
        (0.25, "¼"),
        (1.0 / 3.0, "⅓"),
        (0.5, "½"),
        (2.0 / 3.0, "⅔"),
        (0.75, "¾"),
        (1.0, ""),
    ];
    for (f, s) in nice {
        if (frac - f).abs() < 0.02 {
            let w = if f == 1.0 { whole + 1 } else { whole };
            return if s.is_empty() {
                w.to_string()
            } else if w == 0 {
                s.to_string()
            } else {
                format!("{w}{s}")
            };
        }
    }
    if v >= 10.0 {
        return round_half_up(v).to_string();
    }
    let tenths = round_half_up(v * 10.0);
    let s = format!("{}.{}", tenths / 10, tenths % 10);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// "plain flour" → ["plain flour", "plain", "flour"]: the item and its words longer than two letters.
pub fn key_words(item: &str) -> Vec<String> {
    let mut out = vec![item.to_string()];
    for w in item.split(|c: char| !c.is_alphabetic()) {
        if w.chars().count() > 2 && !out.iter().any(|o| o == w) {
            out.push(w.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ingredient_lines() {
        // ParsersTest.ingredientLines
        let a = parse("1½ cups (185 g) plain flour, sifted");
        assert_eq!(a.amount, Some(1.5));
        assert_eq!(a.unit, "cups");
        assert_eq!(a.item, "plain flour");
        assert_eq!(a.note, "sifted");
        let b = parse("500g beef mince");
        assert_eq!(
            (b.amount, b.unit.as_str(), b.item.as_str()),
            (Some(500.0), "g", "beef mince")
        );
        let c = parse("2-3 cloves garlic, crushed");
        assert_eq!((c.amount, c.amount_to), (Some(2.0), Some(3.0)));
        assert_eq!((c.unit.as_str(), c.item.as_str()), ("cloves", "garlic"));
        let d = parse("Salt and pepper, to taste");
        assert_eq!(d.amount, None);
        assert_eq!(d.item, "salt and pepper");
        let e = parse("1 large onion");
        assert_eq!((e.unit.as_str(), e.item.as_str()), ("", "large onion"));
        assert_eq!(parse("3 carrots").item, "carrots");
        assert_eq!(parse("1 lemon").unit, "");
        let f = parse("1 1/2 tsp baking powder");
        assert_eq!((f.amount, f.unit.as_str()), (Some(1.5), "tsp"));
        assert_eq!(parse("¾ cup milk").amount, Some(0.75));
        // more: bullets, "of", a note in brackets, the 1 ½ form
        let g = parse("- 2 tbsp of olive oil (extra virgin)");
        assert_eq!(
            (g.amount, g.unit.as_str(), g.item.as_str(), g.note.as_str()),
            (Some(2.0), "tbsp", "olive oil", "extra virgin")
        );
        assert_eq!(parse("1 ½ cups water").amount, Some(1.5));
        assert_eq!(parse("2 to 3 cups stock").amount_to, Some(3.0));
        assert_eq!(parse("2 tomatoes").item, "tomatoes");
    }

    #[test]
    fn scaling() {
        // ParsersTest.scaling and UpdateTest.scalesAmountsAnywhere
        assert_eq!(scale("2 cups plain flour", 1.5), "3 cups plain flour");
        assert_eq!(scale("3 tbsp olive oil", 0.5), "1½ tbsp olive oil");
        assert_eq!(scale("Salt, to taste", 2.0), "Salt, to taste");
        assert_eq!(scale("2-3 cloves garlic", 2.0), "4–6 cloves garlic");
        assert_eq!(format(1.0 / 3.0), "⅓");
        assert_eq!(format(250.0), "250");
        assert_eq!(format(2.25), "2¼");
        assert_eq!(scale("2 cups (500 ml) milk", 1.5), "3 cups (750 ml) milk");
        assert_eq!(scale("Butter, 125 g", 2.0), "Butter, 250 g");
        assert_eq!(scale("Salt, ½ tsp", 2.0), "Salt, 1 tsp");
        assert_eq!(scale("1 x 20 cm tins", 2.0), "2 x 20 cm tins");
        assert_eq!(scale("2 eggs", 2.0), "4 eggs");
        assert_eq!(scale("Salt and pepper", 3.0), "Salt and pepper");
        assert_eq!(scale("A 20 cm tin", 2.0), "A 20 cm tin");
        assert_eq!(scale("1 cup milk", 1.0), "1 cup milk");
    }

    #[test]
    fn formats() {
        assert_eq!(format(0.0), "0");
        assert_eq!(format(1.99), "2");
        assert_eq!(format(0.125), "⅛");
        assert_eq!(format(1.25), "1¼");
        assert_eq!(format(1.4), "1.4");
        assert_eq!(format(12.4), "12");
        assert_eq!(format(12.5), "12½");
        assert_eq!(format(3.05), "3.1");
        assert_eq!(key_words("plain flour"), ["plain flour", "plain", "flour"]);
        assert!(units()
            .first()
            .is_some_and(|u| *u == "millilitres" || *u == "tablespoons"));
    }
}
