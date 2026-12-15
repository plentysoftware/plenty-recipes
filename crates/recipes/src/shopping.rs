//! The shopping list (0.20.4's `Shopping.kt` and `ShoppingList`): the week's list (the same item in the same unit
//! added up), names ready for a list ("2 cups plain flour, sifted" → "Plain flour"), the app's own list's rules, and
//! Home Assistant: its four calls straight from the app (address and long-lived token; plain http only on the
//! person's own network), and the `todo` records it takes through Plenty Connect (nothing new on the server).

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{json, Map, Value};

use crate::ingredient::{self, format};
use crate::json::{self, Obj};
use crate::recipe::{Ingredient, Recipe, ShopItem};
use crate::words::{fill, w};

/// Where things go (`mode`): not asked yet.
pub const MODE_UNSET: &str = "";
/// Home Assistant.
pub const MODE_HA: &str = "ha";
/// The app's own list.
pub const MODE_HERE: &str = "here";
/// With Home Assistant, the Shop tab shows Home Assistant's list (`tab_shows`).
pub const SHOWS_MIRROR: &str = "mirror";
/// …or the app's own (`tab_shows`).
pub const SHOWS_HERE: &str = "here";
/// Restock's page (About Restock).
pub const RESTOCK_URL: &str = "https://github.com/plentysoftware/restock";

/// The week's list: every ingredient, the same item in the same unit added up ("cup" and "cups" are one unit), then
/// the ones without an amount, each once; both parts in A to Z order.
///
/// ```
/// use recipes::recipe::{Recipe, Ingredient};
/// let a = Recipe { ingredients: vec![Ingredient::line("2 cups plain flour")], ..Recipe::default() };
/// let b = Recipe { ingredients: vec![Ingredient::line("1 cup plain flour")], ..Recipe::default() };
/// assert_eq!(recipes::shopping::week_lines(&[&a, &b]), ["3 cups plain flour"]);
/// ```
pub fn week_lines(recipes: &[&Recipe]) -> Vec<String> {
    let mut sums: Vec<((String, String), f64)> = Vec::new();
    let mut loose: Vec<String> = Vec::new();
    for r in recipes {
        for i in r.ingredients.iter().filter(|i| !i.heading) {
            let p = i.parsed();
            match p.amount {
                Some(a) if !p.item.is_empty() => {
                    let u = p.unit.to_lowercase();
                    let single = u
                        .strip_suffix('s')
                        .filter(|s| u.chars().count() > 3 && ingredient::is_unit(s))
                        .map(str::to_string)
                        .unwrap_or(u);
                    let key = (p.item.clone(), single);
                    match sums.iter_mut().find(|(k, _)| *k == key) {
                        Some((_, v)) => *v += a,
                        None => sums.push((key, a)),
                    }
                }
                _ => {
                    let t = i.text.trim().to_string();
                    if !loose.contains(&t) {
                        loose.push(t);
                    }
                }
            }
        }
    }
    let mut lines: Vec<String> = sums
        .into_iter()
        .map(|((item, unit), v)| {
            let plural = format!("{unit}s");
            let unit = if v > 1.0 && ingredient::is_unit(&plural) {
                plural
            } else {
                unit
            };
            [format(v), unit, item]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    lines.sort();
    loose.sort();
    lines.extend(loose);
    lines
}

/// The week's list as text to send ("- [ ] 3 cups plain flour", then "For: Soup, Pasta").
pub fn week_text(recipes: &[&Recipe]) -> String {
    let lines: Vec<String> = week_lines(recipes)
        .into_iter()
        .map(|l| format!("- [ ] {l}"))
        .collect();
    let names: Vec<&str> = recipes.iter().map(|r| r.name.as_str()).collect();
    format!(
        "{}\n\n{}\n\n{}",
        w("rc_week_list_title"),
        lines.join("\n"),
        fill("rc_for_meals", &[&names.join(", ")])
    )
}

fn drop_words() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)^(?:(?:large|small|medium|big|fresh|freshly|finely|roughly|thinly|chopped|diced|sliced|grated|minced|crushed|ground|whole|ripe|extra|heaped|level|good|quality|a|an|about|approx\.?|of)\s+)+").ok()
    })
    .as_ref()
}

fn tail_words() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)\s+(?:to taste|to serve|for serving|optional)$").ok())
        .as_ref()
}

/// An ingredient's name for a shopping list ("1 large onion, finely chopped" → "Onion"), "" for none.
///
/// ```
/// assert_eq!(recipes::shopping::name("2 cups plain flour, sifted"), "Plain flour");
/// ```
pub fn name(line: &str) -> String {
    let p = ingredient::parse(line);
    let mut n = if p.item.is_empty() {
        line.trim().to_lowercase()
    } else {
        p.item
    };
    if let Some(r) = drop_words() {
        n = r.replace(&n, "").into_owned();
    }
    if let Some(r) = tail_words() {
        n = r.replace(&n, "").into_owned();
    }
    let n = n.trim().trim_matches(['-', '–', ',', '.', ':']).to_string();
    let mut chars = n.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let s: String = first.to_uppercase().chain(chars).collect();
    s.chars().take(120).collect()
}

/// A recipe's ingredients as shopping names, headings left out, each once (in any case).
pub fn names(ingredients: &[Ingredient]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for i in ingredients.iter().filter(|i| !i.heading) {
        let n = name(&i.text);
        if !n.is_empty() && !out.iter().any(|o| o.to_lowercase() == n.to_lowercase()) {
            out.push(n);
        }
    }
    out
}

/// The own list: adds names not already on it; a ticked one with the same name comes back unticked. `new_id` makes
/// each new item's id. Returns how many were added or brought back.
pub fn add_here(
    list: &mut Vec<ShopItem>,
    names: &[String],
    mut new_id: impl FnMut() -> String,
    now: i64,
) -> usize {
    let mut added = 0;
    for n in names {
        match list
            .iter_mut()
            .find(|i| i.name.to_lowercase() == n.to_lowercase())
        {
            None => {
                list.push(ShopItem {
                    id: new_id(),
                    name: n.clone(),
                    done: false,
                    added: now,
                    rev: 0,
                });
                added += 1;
            }
            Some(i) if i.done => {
                i.done = false;
                added += 1;
            }
            Some(_) => {}
        }
    }
    added
}

/// The own list as 0.20.4 keeps it (blank names dropped).
pub fn read_here(text: &str) -> Vec<ShopItem> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_object)
            .map(ShopItem::from_json)
            .filter(|i| !i.name.trim().is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether the bottom bar has a Shop tab (`tab`, `mode`, `tab_for_ha`).
pub fn shows_tab(tab: bool, mode: &str, tab_for_ha: bool) -> bool {
    tab && (mode == MODE_HERE || (mode == MODE_HA && tab_for_ha))
}

/// The Home Assistant list things go on: the one picked, else Home Assistant's Shopping List, else the first with
/// "shop" in its name, else the first. Each list is (entity, name).
pub fn pick_list<'a>(lists: &'a [(String, String)], picked: &str) -> Option<&'a (String, String)> {
    lists
        .iter()
        .find(|(e, _)| e == picked)
        .or_else(|| lists.iter().find(|(e, _)| e == "todo.shopping_list"))
        .or_else(|| {
            lists
                .iter()
                .find(|(e, n)| n.to_lowercase().contains("shop") || e.contains("shop"))
        })
        .or_else(|| lists.first())
}

/// A Home Assistant list's entity, as the settings file allows it.
pub fn is_list_entity(e: &str) -> bool {
    let Some(rest) = e.strip_prefix("todo.") else {
        return false;
    };
    !rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Why a Home Assistant address can't be used (0.20.4's words).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressProblem {
    /// Nothing typed.
    Empty,
    /// Not an address.
    NotAnAddress,
    /// Plain http out on the internet (the token could be read on the way).
    NeedsHttps,
}

impl AddressProblem {
    /// The words for people.
    pub fn words(&self) -> &'static str {
        match self {
            AddressProblem::Empty => "Type your Home Assistant address, like http://homeassistant.local:8123.",
            AddressProblem::NotAnAddress => "That isn't an address. Use your Home Assistant address, like http://homeassistant.local:8123.",
            AddressProblem::NeedsHttps => "Out on the internet, Home Assistant needs an https address, so the token can't be read on the way.",
        }
    }
}

/// A typed Home Assistant address tidied ("homeassistant.local:8123/" → "http://homeassistant.local:8123") and
/// checked: plain http only to the person's own network (Plenty Core's rule).
///
/// ```
/// assert_eq!(recipes::shopping::tidy_url("homeassistant.local:8123/").as_deref(), Ok("http://homeassistant.local:8123"));
/// ```
pub fn tidy_url(raw: &str) -> Result<String, AddressProblem> {
    let mut t = raw.trim().trim_end_matches('/').to_string();
    if t.is_empty() {
        return Err(AddressProblem::Empty);
    }
    if !t.starts_with("http://") && !t.starts_with("https://") {
        t = format!("http://{t}");
    }
    let u = plenty_sync::net::parse_url(&t).ok_or(AddressProblem::NotAnAddress)?;
    if u.scheme == "http" && !plenty_sync::net::safe_to_use(&t) {
        return Err(AddressProblem::NeedsHttps);
    }
    let host = if u.host.contains(':') {
        format!("[{}]", u.host)
    } else {
        u.host.clone()
    };
    let port = u.port.map(|p| format!(":{p}")).unwrap_or_default();
    let path = u
        .rest
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .trim_end_matches('/');
    Ok(format!("{}://{host}{port}{path}", u.scheme))
}

/// One Home Assistant call: the method, the path after the address, and the body.
#[derive(Debug, Clone, PartialEq)]
pub struct HaCall {
    /// "GET" or "POST".
    pub method: &'static str,
    /// The path ("/api/services/todo/add_item").
    pub path: &'static str,
    /// The JSON body, if any.
    pub body: Option<Value>,
}

/// Home Assistant's to-do lists: every state (`/api/states`), read with [`lists_from_states`].
pub fn ha_states() -> HaCall {
    HaCall {
        method: "GET",
        path: "/api/states",
        body: None,
    }
}

/// The to-do lists in Home Assistant's states: (entity, friendly name).
pub fn lists_from_states(text: &str) -> Vec<(String, String)> {
    let Ok(Value::Array(a)) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    a.iter()
        .filter_map(Value::as_object)
        .filter_map(|o| {
            let e = json::text(o, "entity_id");
            if !is_list_entity(&e) {
                return None;
            }
            let n = o
                .get("attributes")
                .and_then(Value::as_object)
                .map(|x| json::text(x, "friendly_name"))
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| e.clone());
            Some((e, n))
        })
        .collect()
}

/// Adds one thing to a list (`todo/add_item`; one call each).
pub fn ha_add(entity: &str, item: &str) -> HaCall {
    HaCall {
        method: "POST",
        path: "/api/services/todo/add_item",
        body: Some(json!({"entity_id": entity, "item": item})),
    }
}

/// What's on a list now, ticked ones too (`todo/get_items`, read with [`items_from_answer`]).
pub fn ha_items(entity: &str) -> HaCall {
    HaCall {
        method: "POST",
        path: "/api/services/todo/get_items?return_response",
        body: Some(json!({"entity_id": entity})),
    }
}

/// A list's items from `get_items`' answer.
pub fn items_from_answer(text: &str, entity: &str) -> Vec<ShopItem> {
    let Some(o) = json::object(text) else {
        return Vec::new();
    };
    let inner = o
        .get("service_response")
        .and_then(Value::as_object)
        .unwrap_or(&o);
    inner
        .get(entity)
        .and_then(Value::as_object)
        .map(|e| json::objects(e, "items"))
        .unwrap_or_default()
        .into_iter()
        .map(|i| ShopItem {
            id: json::text(i, "uid"),
            name: json::text(i, "summary"),
            done: json::text(i, "status") == "completed",
            added: 0,
            rev: 0,
        })
        .filter(|i| !i.name.trim().is_empty())
        .collect()
}

/// Ticks a thing off or back on (`todo/update_item`).
pub fn ha_set_done(entity: &str, uid: &str, done: bool) -> HaCall {
    HaCall {
        method: "POST",
        path: "/api/services/todo/update_item",
        body: Some(json!({
            "entity_id": entity,
            "item": uid,
            "status": if done { "completed" } else { "needs_action" }
        })),
    }
}

/// Clears the ticked ones (`todo/remove_completed_items`).
pub fn ha_clear_done(entity: &str) -> HaCall {
    HaCall {
        method: "POST",
        path: "/api/services/todo/remove_completed_items",
        body: Some(json!({"entity_id": entity})),
    }
}

/// Home Assistant's answer in plain words, or `None` when it was fine (0.20.4's words).
pub fn ha_status_words(code: u16) -> Option<String> {
    match code {
        200..=299 => None,
        401 | 403 => Some("Home Assistant didn't accept that token. Make a new long-lived access token in your Home Assistant profile.".to_string()),
        c => Some(format!("Home Assistant answered {c}.")),
    }
}

/// Plenty Connect's `todo` collection (Home Assistant through the server).
pub const TODO: &str = "todo";

/// One thing added to Home Assistant's list through Plenty Connect: a `todo` change as 0.20.4 sends it (on the
/// household's Home Assistant list, shared the way that list is). `prefix` is this device's id prefix; `key` 16
/// random hex characters; `order` the moment plus its place in the batch.
pub fn server_add(
    prefix: &str,
    key: &str,
    entity: &str,
    list_name: &str,
    title: &str,
    order: f64,
) -> Obj {
    let mut data = Map::new();
    data.insert("list".into(), json!(list_name));
    data.insert("haList".into(), json!(entity));
    data.insert("title".into(), json!(title));
    data.insert("done".into(), json!(false));
    data.insert("order".into(), json!(order));
    data.insert("shopping".into(), json!(true));
    let mut c = Map::new();
    c.insert("c".into(), json!(TODO));
    c.insert("id".into(), json!(format!("{prefix}shop{key}")));
    c.insert("base".into(), json!(0));
    c.insert("owner".into(), json!("household"));
    c.insert("share".into(), json!("household"));
    c.insert("deleted".into(), json!(false));
    c.insert("data".into(), Value::Object(data));
    c
}

/// A `todo` record pulled from Plenty Connect, as a thing on Home Assistant's list `entity`: `None` for a deleted
/// one, a list itself, or one on another list (the caller drops what it had for that id).
pub fn server_item(
    id: &str,
    data: Option<&Obj>,
    deleted: bool,
    rev: i64,
    entity: &str,
) -> Option<ShopItem> {
    let d = data?;
    if deleted || json::text(d, "haList") != entity || json::text(d, "kind") == "list" {
        return None;
    }
    let name = json::text(d, "title");
    if name.trim().is_empty() {
        return None;
    }
    Some(ShopItem {
        id: id.to_string(),
        name,
        done: json::flag(d, "done"),
        added: 0,
        rev,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(lines: &[&str]) -> Recipe {
        Recipe {
            ingredients: lines.iter().map(|l| Ingredient::line(l)).collect(),
            ..Recipe::default()
        }
    }

    #[test]
    fn shopping_list_adds_up() {
        // ParsersTest.shoppingListAddsUp
        let a = Recipe {
            name: "A".into(),
            ..r(&["2 cups plain flour", "Salt"])
        };
        let b = Recipe {
            name: "B".into(),
            ..r(&["1 cup plain flour", "Salt"])
        };
        let lines = week_lines(&[&a, &b]);
        assert!(lines.contains(&"3 cups plain flour".to_string()));
        assert_eq!(lines.iter().filter(|l| *l == "Salt").count(), 1);
        let c = r(&["1 cup sugar", "½ cup sugar", "2 eggs", "1 egg"]);
        assert_eq!(week_lines(&[&c]), ["1 egg", "1½ cups sugar", "2 eggs"]);
        assert!(week_text(&[&a])
            .starts_with("Shopping list for this week's meals\n\n- [ ] 2 cups plain flour"));
        assert!(week_text(&[&a, &b]).ends_with("For: A, B"));
    }

    #[test]
    fn shopping_names() {
        // UpdateTest.shoppingNames
        assert_eq!(name("2 cups plain flour, sifted"), "Plain flour");
        assert_eq!(name("1 tsp paprika"), "Paprika");
        assert_eq!(name("1 large onion, finely chopped"), "Onion");
        assert_eq!(name("Salt and pepper, to taste"), "Salt and pepper");
        let list = vec![
            Ingredient::heading("For the sauce"),
            Ingredient::line("2 cloves garlic"),
            Ingredient::line("400 g tomatoes"),
            Ingredient::line("1 clove garlic"),
        ];
        assert_eq!(names(&list), ["Garlic", "Tomatoes"]);
        assert_eq!(name("Fresh basil to serve"), "Basil");
    }

    #[test]
    fn own_list_and_tab() {
        let mut list = read_here(
            r#"[{"id":"1","name":"Milk","done":true,"added":5},{"id":"2","name":" ","done":false,"added":6}]"#,
        );
        assert_eq!(list.len(), 1);
        let mut n = 0;
        let added = add_here(
            &mut list,
            &["milk".into(), "Bread".into(), "Bread".into()],
            || {
                n += 1;
                format!("n{n}")
            },
            9,
        );
        assert_eq!(added, 2);
        assert!(!list[0].done);
        assert_eq!(list[1].id, "n1");
        assert!(shows_tab(true, MODE_HERE, false));
        assert!(!shows_tab(true, MODE_HA, false));
        assert!(shows_tab(true, MODE_HA, true));
        assert!(!shows_tab(false, MODE_HERE, true));
        assert!(!shows_tab(true, MODE_UNSET, true));
    }

    #[test]
    fn home_assistant() {
        // UpdateTest.homeAssistantAddresses
        assert_eq!(
            tidy_url("homeassistant.local:8123/").as_deref(),
            Ok("http://homeassistant.local:8123")
        );
        assert_eq!(
            tidy_url("https://ha.example.com").as_deref(),
            Ok("https://ha.example.com")
        );
        assert_eq!(
            tidy_url("http://8.8.8.8:8123"),
            Err(AddressProblem::NeedsHttps)
        );
        assert_eq!(tidy_url("  "), Err(AddressProblem::Empty));
        assert_eq!(
            tidy_url("http://ex ample"),
            Err(AddressProblem::NotAnAddress)
        );
        assert_eq!(
            tidy_url("192.168.1.20:8123").as_deref(),
            Ok("http://192.168.1.20:8123")
        );
        let lists = lists_from_states(
            r#"[{"entity_id":"todo.shopping_list","attributes":{"friendly_name":"Shopping List"}},
            {"entity_id":"light.kitchen"},{"entity_id":"todo.Bad"},{"entity_id":"todo.groceries","attributes":{}}]"#,
        );
        assert_eq!(
            lists,
            vec![
                (
                    "todo.shopping_list".to_string(),
                    "Shopping List".to_string()
                ),
                ("todo.groceries".to_string(), "todo.groceries".to_string())
            ]
        );
        assert_eq!(
            pick_list(&lists, "todo.groceries").unwrap().0,
            "todo.groceries"
        );
        assert_eq!(pick_list(&lists, "").unwrap().0, "todo.shopping_list");
        assert!(pick_list(&[], "").is_none());
        let items = items_from_answer(
            r#"{"service_response":{"todo.shopping_list":{"items":[{"uid":"u1","summary":"Milk","status":"completed"},{"uid":"u2","summary":"Eggs","status":"needs_action"}]}}}"#,
            "todo.shopping_list",
        );
        assert_eq!(items.len(), 2);
        assert!(items[0].done && !items[1].done);
        assert_eq!(
            ha_set_done("todo.x", "u1", false).body.unwrap()["status"],
            "needs_action"
        );
        assert_eq!(ha_add("todo.x", "Milk").path, "/api/services/todo/add_item");
        assert_eq!(
            ha_status_words(401).unwrap().split('.').next(),
            Some("Home Assistant didn't accept that token")
        );
        assert_eq!(ha_status_words(204), None);
        assert!(
            is_list_entity("todo.shopping_list")
                && !is_list_entity("todo.")
                && !is_list_entity("light.x")
        );
    }

    #[test]
    fn through_the_server() {
        let c = server_add(
            "dev_abcdefgh.",
            "0123456789abcdef",
            "todo.shopping_list",
            "Shopping List",
            "Milk",
            1000.0,
        );
        assert_eq!(c["id"], "dev_abcdefgh.shop0123456789abcdef");
        assert_eq!(c["data"]["haList"], "todo.shopping_list");
        assert_eq!(c["data"]["shopping"], true);
        assert_eq!(c["owner"], "household");
        let d = c["data"].as_object().unwrap();
        assert_eq!(
            server_item("x", Some(d), false, 3, "todo.shopping_list")
                .unwrap()
                .rev,
            3
        );
        assert!(server_item("x", Some(d), true, 3, "todo.shopping_list").is_none());
        assert!(server_item("x", Some(d), false, 3, "todo.other").is_none());
    }
}
