//! Plenty Recipes' settings (0.20.4's `RecipesPrefs`, `ShopPrefs`, timer settings, and `RecipesApp`'s settings-file
//! list): the three files, every key with its default, the rules a settings file must keep, the keys that stay on
//! this phone, Amounts' move to Convert amounts (0.20.0), and the new `plan_other` (handover §6.5).

use serde_json::{json, Value};

use crate::json::Obj;
use crate::plan::Meals;

/// The recipes and meal plan settings.
pub const RECIPES: &str = "plenty_recipes";
/// The shopping list's settings.
pub const SHOP: &str = "plenty_recipes_shop";
/// The timers' settings.
pub const TIMERS: &str = "plenty_recipes_timer_settings";

/// Each file's keys and defaults, as settings files, Transfer and backups carry them.
pub fn defaults(file: &str) -> Vec<(&'static str, Value)> {
    match file {
        RECIPES => vec![
            ("family_plan", json!(true)),
            ("plan_breakfast", json!(false)),
            ("plan_lunch", json!(true)),
            ("plan_other", json!(true)),
            ("default_serves", json!(4)),
            ("show_nutrition", json!(true)),
            ("sort", json!("recent")),
            ("convert", json!(false)),
        ],
        SHOP => vec![
            ("mode", json!("")),
            ("tab", json!(true)),
            ("tab_shows", json!("mirror")),
            ("tab_for_ha", json!(false)),
            ("ha_list", json!("")),
            ("ha_list_name", json!("")),
        ],
        TIMERS => vec![
            ("sound", json!("beep")),
            ("vibrate", json!(true)),
            ("ring_for", json!(0)),
            ("screen_on", json!(true)),
            ("lock_screen", json!(true)),
        ],
        _ => Vec::new(),
    }
}

/// Keys that stay on this phone (never in a settings file, backup or Plenty Connect's settings copy). The Home
/// Assistant token (`ha_token`) is sealed in the Keystore and never leaves at all.
pub fn phone_only(file: &str) -> &'static [&'static str] {
    match file {
        SHOP => &["ha_url", "told_restock", "ha_token"],
        _ => &[],
    }
}

/// Whether a value from a settings file may be taken (0.20.4's rules, by key; keys without a rule take any value of
/// their default's kind).
///
/// ```
/// use serde_json::json;
/// assert!(recipes::settings::allowed("sort", &json!("az")));
/// assert!(!recipes::settings::allowed("ha_list", &json!("light.kitchen")));
/// ```
pub fn allowed(key: &str, v: &Value) -> bool {
    let text = |ok: &dyn Fn(&str) -> bool| v.as_str().is_some_and(ok);
    match key {
        "sort" => text(&|s| ["recent", "az", "quick", "cooked"].contains(&s)),
        "mode" => text(&|s| ["", "ha", "here"].contains(&s)),
        "tab_shows" => text(&|s| ["mirror", "here"].contains(&s)),
        "ha_list" => text(&|s| s.is_empty() || crate::shopping::is_list_entity(s)),
        "sound" => text(&|s| ["beep", "alarm"].contains(&s)),
        "default_serves" => v.as_i64().is_some_and(|n| (1..=12).contains(&n)),
        "ring_for" => v
            .as_i64()
            .is_some_and(|n| crate::timers::RING_FOR.contains(&n)),
        _ => [RECIPES, SHOP, TIMERS].iter().any(|f| {
            defaults(f)
                .iter()
                .any(|(k, d)| *k == key && same_kind(d, v))
        }),
    }
}

fn same_kind(a: &Value, b: &Value) -> bool {
    matches!(
        (a, b),
        (Value::Bool(_), Value::Bool(_))
            | (Value::String(_), Value::String(_))
            | (Value::Number(_), Value::Number(_))
    )
}

/// A file's settings with every default filled in (what's there and allowed wins).
pub fn with_defaults(file: &str, have: &Obj) -> Obj {
    defaults(file)
        .into_iter()
        .map(|(k, d)| {
            let v = have.get(k).filter(|v| allowed(k, v)).cloned().unwrap_or(d);
            (k.to_string(), v)
        })
        .collect()
}

/// What Amounts' move to Convert amounts asks of Format (0.20.0): someone who picked the other kind of units from
/// their region's gets them picked in Format too (and the temperature, unless one is already picked).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatUnits {
    /// Nothing to change in Format.
    Leave,
    /// Pick metric (and Celsius).
    Metric,
    /// Pick US units (and Fahrenheit).
    Imperial,
}

/// Amounts ("as_written", "metric", "us") becomes Convert amounts, once: `convert` is set from `units` when it isn't
/// there yet, and `units` goes. `region_metric` is the region's own units; `format_chosen` whether Format already
/// has units picked. Returns what to pick in Format.
pub fn move_units(prefs: &mut Obj, region_metric: bool, format_chosen: bool) -> FormatUnits {
    if prefs.contains_key("convert") {
        return FormatUnits::Leave;
    }
    let was = prefs
        .get("units")
        .and_then(Value::as_str)
        .unwrap_or("as_written")
        .to_string();
    let on = was == "metric" || was == "us";
    prefs.insert("convert".into(), json!(on));
    prefs.remove("units");
    match (on && !format_chosen, was.as_str(), region_metric) {
        (true, "us", true) => FormatUnits::Imperial,
        (true, "metric", false) => FormatUnits::Metric,
        _ => FormatUnits::Leave,
    }
}

/// Meals on the plan from the settings.
pub fn meals(prefs: &Obj) -> Meals {
    let b = |k: &str, d: bool| prefs.get(k).and_then(Value::as_bool).unwrap_or(d);
    Meals {
        breakfast: b("plan_breakfast", false),
        lunch: b("plan_lunch", true),
        other: b("plan_other", true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_and_defaults() {
        assert!(allowed("mode", &json!("")));
        assert!(!allowed("mode", &json!("cloud")));
        assert!(allowed("tab_shows", &json!("here")));
        assert!(allowed("sound", &json!("alarm")));
        assert!(!allowed("sound", &json!("file:///x")));
        assert!(allowed("plan_other", &json!(false)));
        assert!(!allowed("plan_other", &json!("no")));
        assert!(!allowed("default_serves", &json!(40)));
        assert!(allowed("ring_for", &json!(5)) && !allowed("ring_for", &json!(7)));
        assert!(!allowed("unknown_key", &json!(true)));
        let have = crate::json::object(r#"{"sort":"weird","convert":true}"#).unwrap();
        let all = with_defaults(RECIPES, &have);
        assert_eq!(all["sort"], "recent");
        assert_eq!(all["convert"], true);
        assert_eq!(all["plan_other"], true);
        assert!(phone_only(SHOP).contains(&"ha_url"));
        assert_eq!(meals(&all), Meals::default());
    }

    #[test]
    fn amounts_move_to_convert() {
        let mut p = crate::json::object(r#"{"units":"us"}"#).unwrap();
        assert_eq!(move_units(&mut p, true, false), FormatUnits::Imperial);
        assert_eq!(p["convert"], true);
        assert!(!p.contains_key("units"));
        assert_eq!(move_units(&mut p, true, false), FormatUnits::Leave);
        let mut m = crate::json::object(r#"{"units":"metric"}"#).unwrap();
        assert_eq!(move_units(&mut m, false, true), FormatUnits::Leave);
        let mut n = Obj::new();
        assert_eq!(move_units(&mut n, true, false), FormatUnits::Leave);
        assert_eq!(n["convert"], false);
    }
}
