//! Amounts shown the way the person likes them (Settings › Recipes and meal plan › Convert amounts, to the units in
//! Settings › Format): metric (g, ml, °C) or US (cups, oz, °F). The recipe itself never changes, only what's shown.
//! Spoons and things counted ("2 eggs") stay as they are. Cups are Australian (250 ml) going to metric, and US
//! (about 237 ml) coming from millilitres to US. 0.20.4's `Amounts` and the editor's `Converter`, exactly.

use std::sync::OnceLock;

use regex::Regex;

use crate::ingredient::{self, format, parse, round_half_up, Parsed};

/// How amounts are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// As the recipe wrote them (Convert amounts off).
    AsWritten,
    /// Grams, millilitres, °C.
    Metric,
    /// Cups, ounces, °F.
    Us,
}

impl Shown {
    /// From Convert amounts and Format's units.
    pub fn of(convert: bool, metric: bool) -> Shown {
        match (convert, metric) {
            (false, _) => Shown::AsWritten,
            (true, true) => Shown::Metric,
            (true, false) => Shown::Us,
        }
    }
}

/// An ingredient line, shown in the units picked.
pub fn show(line: &str, shown: Shown) -> String {
    match shown {
        Shown::Metric => to_metric(line),
        Shown::Us => to_us(line),
        Shown::AsWritten => line.to_string(),
    }
}

/// A step: oven temperatures in Format's temperature, when Convert amounts is on.
pub fn step(text: &str, convert: bool, fahrenheit: bool) -> String {
    match (convert, fahrenheit) {
        (false, _) => text.to_string(),
        (true, true) => celsius_to_fahrenheit(text),
        (true, false) => fahrenheit_to_celsius(text),
    }
}

fn unit_of(u: &str) -> String {
    let l = u.to_lowercase();
    if l.chars().count() > 3 && l.ends_with('s') && l != "glass" {
        l.get(..l.len() - 1).unwrap_or("").to_string()
    } else {
        l
    }
}

/// The end of the unit after the amount (where the rest of the line starts).
fn unit_end(line: &str, p: &Parsed, amount_end: usize) -> usize {
    line.get(amount_end..)
        .and_then(|rest| rest.find(&p.unit))
        .map_or(amount_end, |i| amount_end + i + p.unit.len())
}

fn swap(line: &str, p: &Parsed, convert: impl Fn(f64) -> f64, unit: &str) -> String {
    let (Some((start, end)), Some(a)) = (p.amount_range, p.amount) else {
        return line.to_string();
    };
    let ue = unit_end(line, p, end);
    let mut shown = format(convert(a));
    if let Some(t) = p.amount_to {
        shown = format!("{shown}–{}", format(convert(t)));
    }
    format!(
        "{}{shown} {unit}{}",
        line.get(..start).unwrap_or(""),
        line.get(ue..).unwrap_or("")
    )
}

fn round(v: f64, step: f64) -> f64 {
    round_half_up(v / step) as f64 * step
}

/// A line in metric.
///
/// ```
/// assert_eq!(recipes::units::to_metric("4 oz butter"), "115 g butter");
/// ```
pub fn to_metric(line: &str) -> String {
    let p = parse(line);
    let Some(amount) = p.amount else {
        return line.to_string();
    };
    if p.unit.is_empty() {
        return line.to_string();
    }
    match unit_of(&p.unit).as_str() {
        "cup" | "c" => {
            let g = cups_to_grams(line);
            if g != line {
                g
            } else {
                swap(line, &p, |v| round(v * 250.0, 5.0), "ml")
            }
        }
        "ounce" | "oz" => swap(line, &p, |v| round(v * 28.35, 5.0), "g"),
        "pound" | "lb" | "lbs" => {
            if amount * 453.6 >= 995.0 {
                swap(line, &p, |v| round(v * 0.4536, 0.05), "kg")
            } else {
                swap(line, &p, |v| round(v * 453.6, 10.0), "g")
            }
        }
        "fl oz" => swap(line, &p, |v| round(v * 29.57, 5.0), "ml"),
        "pt" => swap(line, &p, |v| round(v * 473.0, 10.0), "ml"),
        "qt" => swap(line, &p, |v| round(v * 946.0, 10.0), "ml"),
        _ => line.to_string(),
    }
}

/// A line in US units.
///
/// ```
/// assert_eq!(recipes::units::to_us("250 ml milk"), "1 cup milk");
/// ```
pub fn to_us(line: &str) -> String {
    let p = parse(line);
    let Some(amount) = p.amount else {
        return line.to_string();
    };
    if p.unit.is_empty() {
        return line.to_string();
    }
    match unit_of(&p.unit).as_str() {
        "gram" | "g" => {
            if amount >= 450.0 {
                swap(line, &p, |v| round(v / 453.6, 0.25), "lb")
            } else {
                swap(line, &p, |v| round(v / 28.35, 0.25).max(0.25), "oz")
            }
        }
        "kilogram" | "kg" => swap(line, &p, |v| round(v * 2.2046, 0.25), "lb"),
        "millilitre" | "milliliter" | "ml" => {
            if amount >= 60.0 {
                let unit = if amount > 300.0 { "cups" } else { "cup" };
                swap(line, &p, |v| round(v / 236.6, 0.25), unit)
            } else if amount >= 15.0 {
                swap(line, &p, |v| round(v / 14.8, 0.5), "tbsp")
            } else {
                swap(line, &p, |v| round(v / 4.93, 0.25), "tsp")
            }
        }
        "litre" | "liter" | "l" => swap(line, &p, |v| round(v * 4.227, 0.25), "cups"),
        _ => line.to_string(),
    }
}

fn re(cell: &'static OnceLock<Option<Regex>>, pattern: &str) -> Option<&'static Regex> {
    cell.get_or_init(|| Regex::new(pattern).ok()).as_ref()
}

/// "180°C" → "350°F" (oven dials go in 25s above 200°F, else 5s).
///
/// ```
/// assert_eq!(recipes::units::celsius_to_fahrenheit("180°C"), "350°F");
/// ```
pub fn celsius_to_fahrenheit(text: &str) -> String {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let Some(r) = re(&R, r"([0-9]{2,3})\s*°?\s*C\b") else {
        return text.to_string();
    };
    r.replace_all(text, |c: &regex::Captures<'_>| {
        let c: f64 = c
            .get(1)
            .and_then(|m| m.as_str().parse().ok())
            .unwrap_or(0.0);
        let f = c * 9.0 / 5.0 + 32.0;
        let shown = if f >= 200.0 {
            round_half_up(f / 25.0) * 25
        } else {
            round_half_up(f / 5.0) * 5
        };
        format!("{shown}°F")
    })
    .into_owned()
}

/// "350°F" → "180°C" (oven temperatures to the nearest 10, as every oven dial; the rest to the nearest 5).
///
/// ```
/// assert_eq!(recipes::units::fahrenheit_to_celsius("Preheat to 350°F"), "Preheat to 180°C");
/// ```
pub fn fahrenheit_to_celsius(text: &str) -> String {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let Some(r) = re(&R, r"([0-9]{2,3})\s*°?\s*F\b") else {
        return text.to_string();
    };
    r.replace_all(text, |c: &regex::Captures<'_>| {
        let f: f64 = c
            .get(1)
            .and_then(|m| m.as_str().parse().ok())
            .unwrap_or(0.0);
        let raw = (f - 32.0) * 5.0 / 9.0;
        let c = if raw >= 100.0 {
            round_half_up(raw / 10.0) * 10
        } else {
            round_half_up(raw / 5.0) * 5
        };
        format!("{c}°C")
    })
    .into_owned()
}

/// Grams in a cup of the common ingredients (0.20.4's table, in its order: the first name the item contains wins).
const GRAMS_PER_CUP: [(&str, i64); 25] = [
    ("plain flour", 150),
    ("self-raising flour", 150),
    ("self raising flour", 150),
    ("flour", 150),
    ("caster sugar", 220),
    ("brown sugar", 200),
    ("icing sugar", 150),
    ("sugar", 220),
    ("butter", 250),
    ("rice", 200),
    ("rolled oats", 90),
    ("oats", 90),
    ("cocoa", 100),
    ("milk", 250),
    ("water", 250),
    ("cream", 250),
    ("honey", 340),
    ("desiccated coconut", 75),
    ("coconut", 75),
    ("almond meal", 100),
    ("breadcrumbs", 100),
    ("grated cheese", 100),
    ("cheese", 100),
    ("chocolate chips", 175),
    ("sultanas", 160),
];

/// "1½ cups plain flour" → "225 g plain flour" (milk, water and cream in ml), line by line; lines it doesn't know
/// stay as they are (the editor's Cups → g, and Convert amounts to metric).
///
/// ```
/// assert_eq!(recipes::units::cups_to_grams("1 cup milk"), "250 ml milk");
/// ```
pub fn cups_to_grams(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let p = ingredient::parse(line);
            let (Some(amount), Some((start, end))) = (p.amount, p.amount_range) else {
                return line.to_string();
            };
            if !p.unit.to_lowercase().starts_with("cup") {
                return line.to_string();
            }
            let Some(per) = GRAMS_PER_CUP
                .iter()
                .find(|(k, _)| p.item.contains(k))
                .map(|(_, g)| *g)
            else {
                return line.to_string();
            };
            let g = round_half_up(amount * per as f64 / 5.0) * 5;
            let liquid = ["milk", "water", "cream"]
                .iter()
                .any(|l| p.item.contains(l));
            let ue = unit_end(line, &p, end);
            format!(
                "{}{g} {}{}",
                line.get(..start).unwrap_or(""),
                if liquid { "ml" } else { "g" },
                line.get(ue..).unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converters() {
        // ParsersTest.converters
        assert_eq!(
            fahrenheit_to_celsius("Preheat to 350°F"),
            "Preheat to 180°C"
        );
        assert_eq!(cups_to_grams("1½ cups plain flour"), "225 g plain flour");
        assert_eq!(cups_to_grams("1 cup milk"), "250 ml milk");
        assert_eq!(cups_to_grams("1 cup mystery"), "1 cup mystery");
        assert_eq!(cups_to_grams("2 cups flour\n1 egg"), "300 g flour\n1 egg");
    }

    #[test]
    fn units_shown() {
        // UpdateTest.unitsShown
        assert_eq!(to_metric("1½ cups plain flour"), "225 g plain flour");
        assert_eq!(to_metric("4 oz butter"), "115 g butter");
        assert_eq!(to_metric("2.2 lb beef"), "1 kg beef");
        assert_eq!(to_metric("1 lb mince"), "450 g mince");
        assert_eq!(to_metric("2 tbsp oil"), "2 tbsp oil");
        assert_eq!(to_metric("2 eggs"), "2 eggs");
        assert_eq!(to_us("225 g cheese"), "8 oz cheese");
        assert_eq!(to_us("250 ml milk"), "1 cup milk");
        assert_eq!(celsius_to_fahrenheit("180°C"), "350°F");
        assert_eq!(fahrenheit_to_celsius("Bake at 350°F"), "Bake at 180°C");
        // more of 0.20.4's rules
        assert_eq!(to_metric("2 cups mystery stock"), "500 ml mystery stock");
        assert_eq!(to_us("20 ml lemon juice"), "1½ tbsp lemon juice");
        assert_eq!(to_us("1 L stock"), "4¼ cups stock");
        assert_eq!(show("1 cup milk", Shown::AsWritten), "1 cup milk");
        assert_eq!(step("Bake at 180°C", true, true), "Bake at 350°F");
        assert_eq!(step("Bake at 180°C", false, true), "Bake at 180°C");
        assert_eq!(Shown::of(true, false), Shown::Us);
    }
}
