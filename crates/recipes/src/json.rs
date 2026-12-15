//! Reading JSON the way 0.20.4 read it (Android's `org.json`): `optString`, `optInt`, `optLong` and `optBoolean` are
//! forgiving (a number written as text still counts, a missing field takes its default), so a file any version wrote
//! still opens; and nothing ever panics on outside input.

use serde_json::{Map, Value};

/// A JSON object.
pub type Obj = Map<String, Value>;

/// `optString(key)`: text as it is, a number or a switch as its words, missing or `null` as "".
pub fn text(o: &Obj, key: &str) -> String {
    text_or(o, key, "")
}

/// `optString(key, default)`.
pub fn text_or(o: &Obj, key: &str, default: &str) -> String {
    match o.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(v) => words_of(v),
    }
}

fn words_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else {
                n.to_string()
            }
        }
        other => other.to_string(),
    }
}

/// A number from a JSON value as `org.json` reads one: a number, or text holding one.
pub fn number_of(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok().filter(|f| f.is_finite()),
        _ => None,
    }
}

fn whole(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(truncate)),
        Value::String(s) => {
            let t = s.trim();
            t.parse::<i64>().ok().or_else(|| {
                t.parse::<f64>()
                    .ok()
                    .filter(|f| f.is_finite())
                    .map(truncate)
            })
        }
        _ => None,
    }
}

fn truncate(f: f64) -> i64 {
    if f.is_nan() {
        0
    } else {
        f.trunc().clamp(-9.0e18, 9.0e18) as i64
    }
}

/// `optInt(key)`: 0 when missing or unreadable, a fraction cut off, kept within a 32-bit whole number.
pub fn int(o: &Obj, key: &str) -> i64 {
    o.get(key)
        .and_then(whole)
        .map(|i| i.clamp(i64::from(i32::MIN), i64::from(i32::MAX)))
        .unwrap_or(0)
}

/// `optInt(key, default)`.
pub fn int_or(o: &Obj, key: &str, default: i64) -> i64 {
    o.get(key)
        .and_then(whole)
        .map(|i| i.clamp(i64::from(i32::MIN), i64::from(i32::MAX)))
        .unwrap_or(default)
}

/// `optLong(key, default)`.
pub fn long_or(o: &Obj, key: &str, default: i64) -> i64 {
    o.get(key).and_then(whole).unwrap_or(default)
}

/// `optBoolean(key)`: `true`, or the text "true" in any case.
pub fn flag(o: &Obj, key: &str) -> bool {
    match o.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// A list of texts, as 0.20.4's `strings()`: each item's words, blank ones and `null`s left out.
pub fn strings(o: &Obj, key: &str) -> Vec<String> {
    match o.get(key) {
        Some(Value::Array(a)) => a
            .iter()
            .filter(|v| !v.is_null())
            .map(words_of)
            .filter(|s| !s.trim().is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// A list of objects (anything else in the list is left out).
pub fn objects<'a>(o: &'a Obj, key: &str) -> Vec<&'a Obj> {
    match o.get(key) {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_object).collect(),
        _ => Vec::new(),
    }
}

/// The fields of `o` that aren't in `known`, in their order (kept and sent on: Standard §9.2).
pub fn others(o: &Obj, known: &[&str]) -> Obj {
    o.iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// Lays `change` over `base`: a field in `change` replaces the one in `base`, `null` clears it, and a field `change`
/// doesn't have is left alone (Standard §9.2).
pub fn overlay(base: &Obj, change: &Obj) -> Obj {
    let mut out = base.clone();
    for (k, v) in change {
        if v.is_null() {
            out.remove(k);
        } else {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// Text cut to `max` characters (never in the middle of one).
pub fn take(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// An object from JSON text, or `None` when it isn't one.
pub fn object(text: &str) -> Option<Obj> {
    match serde_json::from_str::<Value>(text).ok()? {
        Value::Object(o) => Some(o),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn forgiving_like_org_json() {
        let x = o(
            json!({"n": 4, "s": "4", "f": 4.7, "t": "true", "b": true, "nul": null, "x": "abc", "big": 1_700_000_000_000_i64}),
        );
        assert_eq!(int(&x, "n"), 4);
        assert_eq!(int(&x, "s"), 4);
        assert_eq!(int(&x, "f"), 4);
        assert_eq!(int(&x, "x"), 0);
        assert_eq!(int(&x, "missing"), 0);
        assert_eq!(int_or(&x, "missing", -1), -1);
        assert_eq!(long_or(&x, "big", 0), 1_700_000_000_000);
        assert_eq!(text(&x, "n"), "4");
        assert_eq!(text(&x, "nul"), "");
        assert_eq!(text_or(&x, "missing", "private"), "private");
        assert!(flag(&x, "t") && flag(&x, "b") && !flag(&x, "x"));
        let l = o(json!({"a": ["x", " ", null, 3, "y"]}));
        assert_eq!(strings(&l, "a"), ["x", "3", "y"]);
    }

    #[test]
    fn overlay_keeps_clears_and_replaces() {
        let base = o(json!({"a": 1, "b": 2, "c": 3}));
        let change = o(json!({"a": 10, "b": null, "d": 4}));
        assert_eq!(
            Value::Object(overlay(&base, &change)),
            json!({"a": 10, "c": 3, "d": 4})
        );
        assert_eq!(take("héllo", 2), "hé");
    }
}
