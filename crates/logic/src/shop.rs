//! The shopping list (handover §5.5, §7.3; 0.20.4's `Shop`, `HomeAssistant`, `ServerHomeAssistant`): the app's own
//! list, or Home Assistant's, reached through Plenty Connect when the server has it connected (the existing `todo`
//! records, nothing new on the server), else straight from the app with its address and long-lived token (sealed
//! in the Keystore by the shell, never exported). The token is only ever sent over https, or plain http to the
//! person's own network, and never after a redirect.

use std::net::IpAddr;

use recipes::json::{self, Obj};
use recipes::recipe::ShopItem;
use recipes::settings::SHOP;
use recipes::shopping::{self as rules, HaCall, MODE_HA, MODE_HERE, SHOWS_HERE};
use serde_json::{json, Value};

use crate::connect::Server;
use crate::keep::{Kept, Problem};
use crate::phone::{Ids, Phone};
use crate::{count, fill, w};

/// The network, as Home Assistant in the app needs it.
pub trait HaNet {
    /// One call: (status, body). Never follows a redirect.
    fn call(&self, url: &str, token: &str, call: &HaCall) -> Result<(u16, String), String>;
    /// Looks a host up.
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>>;
}

/// Home Assistant's address kept on this phone (`ha_url`, this phone's own), or "".
pub fn ha_url(k: &Kept) -> String {
    k.state
        .settings
        .get(SHOP)
        .and_then(|s| s.get("ha_url"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// Keeps (or with "" forgets) Home Assistant's address.
pub fn set_ha_url(k: &mut Kept, url: &str) -> Result<(), Problem> {
    let mut have = k
        .state
        .settings
        .get(SHOP)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if url.is_empty() {
        have.remove("ha_url");
    } else {
        have.insert("ha_url".into(), json!(url));
    }
    k.state.settings.insert(SHOP.into(), Value::Object(have));
    k.save_state()
}

/// Whether the token may be sent to this address now: https, or plain http to the person's own network (looked up
/// each time, so a name that now points out on the internet is refused).
pub fn safe_for_token(url: &str, net: &dyn HaNet) -> bool {
    if url.starts_with("https://") {
        return true;
    }
    let resolve = |h: &str| net.resolve(h);
    url.starts_with("http://")
        && !plenty_web::is_public(url, &resolve)
        && !plenty_web::host_of(url).is_empty()
}

fn run(net: &dyn HaNet, url: &str, token: &str, call: &HaCall) -> Result<String, String> {
    if !safe_for_token(url, net) {
        return Err(rules::AddressProblem::NeedsHttps.words().to_string());
    }
    let (code, body) = net
        .call(url, token, call)
        .map_err(|_| "Couldn't reach Home Assistant at that address.".to_string())?;
    match rules::ha_status_words(code) {
        Some(p) => Err(p),
        None => Ok(body),
    }
}

/// Home Assistant's to-do lists, straight from the app.
pub fn app_lists(net: &dyn HaNet, url: &str, token: &str) -> Result<Vec<(String, String)>, String> {
    Ok(rules::lists_from_states(&run(
        net,
        url,
        token,
        &rules::ha_states(),
    )?))
}

/// Connect Home Assistant here: the address tidied and checked, the token tried. Returns the address and its lists.
pub fn connect(
    net: &dyn HaNet,
    raw: &str,
    token: &str,
) -> Result<(String, Vec<(String, String)>), String> {
    let url = rules::tidy_url(raw).map_err(|p| p.words().to_string())?;
    let lists = app_lists(net, &url, token.trim())?;
    Ok((url, lists))
}

/// Adds things to a list, straight from the app (one call each).
pub fn app_add(
    net: &dyn HaNet,
    url: &str,
    token: &str,
    entity: &str,
    names: &[String],
) -> Result<(), String> {
    for n in names {
        run(net, url, token, &rules::ha_add(entity, n))?;
    }
    Ok(())
}

/// A list's things, straight from the app.
pub fn app_items(
    net: &dyn HaNet,
    url: &str,
    token: &str,
    entity: &str,
) -> Result<Vec<ShopItem>, String> {
    Ok(rules::items_from_answer(
        &run(net, url, token, &rules::ha_items(entity))?,
        entity,
    ))
}

/// Ticks one off or back on, straight from the app.
pub fn app_set_done(
    net: &dyn HaNet,
    url: &str,
    token: &str,
    entity: &str,
    uid: &str,
    done: bool,
) -> Result<(), String> {
    run(net, url, token, &rules::ha_set_done(entity, uid, done)).map(|_| ())
}

/// Clears the ticked ones, straight from the app.
pub fn app_clear_done(net: &dyn HaNet, url: &str, token: &str, entity: &str) -> Result<(), String> {
    run(net, url, token, &rules::ha_clear_done(entity)).map(|_| ())
}

/// Home Assistant on the server (the server's `hello`): its to-do lists when it's connected there and you may use
/// it; None otherwise.
pub fn server_lists(hello: &Value) -> Option<Vec<(String, String)>> {
    let ha = hello.get("homeAssistant")?;
    if ha.get("connected").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    Some(
        ha.get("lists")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|o| {
                        let e = o.get("entity")?.as_str()?.to_string();
                        let n = o
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or(&e)
                            .to_string();
                        Some((e, n))
                    })
                    .collect()
            })
            .unwrap_or_default(),
    )
}

fn send_todo(server: &dyn Server, changes: Vec<Value>) -> Result<(), String> {
    if changes.is_empty() {
        return Ok(());
    }
    let answer = server.call(
        "POST",
        "/api/v1/sync",
        Some(&json!({"lastWins": true, "changes": changes})),
    )?;
    let bad = answer
        .get("results")
        .and_then(Value::as_array)
        .and_then(|a| a.iter().find(|r| r.get("error").is_some()).cloned());
    if let Some(b) = bad {
        let code = b.get("error").and_then(Value::as_str).unwrap_or("");
        return Err(if code == "too-big" || code == "full" {
            crate::connect::refused_words(code)
        } else {
            w("rc_shop_server_refused")
        });
    }
    Ok(())
}

/// Adds things to Home Assistant's list through Plenty Connect.
pub fn server_add(
    server: &dyn Server,
    phone: &dyn Phone,
    entity: &str,
    list_name: &str,
    names: &[String],
) -> Result<(), String> {
    let device = server.device().ok_or_else(|| w("rc_shop_join_again"))?;
    let prefix = crate::connect::prefix_of(&device);
    let now = phone.now();
    let ids = Ids::of(phone);
    let changes = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let key: String = ids.next().replace('-', "").chars().take(16).collect();
            Value::Object(rules::server_add(
                &prefix,
                &key,
                entity,
                list_name,
                n,
                (now + i64::try_from(i).unwrap_or(0)) as f64,
            ))
        })
        .collect();
    send_todo(server, changes)
}

/// The things on Home Assistant's list `entity` through Plenty Connect, with each record's data.
pub fn server_rows(server: &dyn Server, entity: &str) -> Result<Vec<(ShopItem, Obj)>, String> {
    let mut latest: Vec<(String, Option<(ShopItem, Obj)>)> = Vec::new();
    let mut since = 0i64;
    for _ in 0..50 {
        let a = server.call(
            "GET",
            &format!("/api/v1/sync?c={}&since={since}&limit=2000", rules::TODO),
            None,
        )?;
        for ch in a
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let Some(id) = ch.get("id").and_then(Value::as_str) else {
                continue;
            };
            let data = ch.get("data").and_then(Value::as_object);
            let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
            let rev = ch.get("rev").and_then(Value::as_i64).unwrap_or(0);
            latest.retain(|(i, _)| i != id);
            let item = rules::server_item(id, data, deleted, rev, entity);
            latest.push((id.to_string(), item.zip(data.cloned())));
        }
        since = a.get("until").and_then(Value::as_i64).unwrap_or(since);
        if a.get("more").and_then(Value::as_bool) != Some(true) {
            break;
        }
    }
    Ok(latest.into_iter().filter_map(|(_, r)| r).collect())
}

/// Ticks things off or back on through Plenty Connect.
pub fn server_set_done(
    server: &dyn Server,
    entity: &str,
    ids: &[String],
    done: bool,
) -> Result<(), String> {
    let rows = server_rows(server, entity)?;
    let changes = rows
        .into_iter()
        .filter(|(i, _)| ids.contains(&i.id))
        .map(|(i, mut d)| {
            d.insert("done".into(), json!(done));
            json!({"c": rules::TODO, "id": i.id, "base": i.rev, "deleted": false, "data": d})
        })
        .collect();
    send_todo(server, changes)
}

/// Clears the ticked ones through Plenty Connect.
pub fn server_clear_done(server: &dyn Server, entity: &str) -> Result<(), String> {
    let changes = server_rows(server, entity)?
        .into_iter()
        .filter(|(i, _)| i.done)
        .map(|(i, _)| json!({"c": rules::TODO, "id": i.id, "base": i.rev, "deleted": true}))
        .collect();
    send_todo(server, changes)
}

/// Where things go now: `mode` ("" until first chosen, "ha", "here").
pub fn mode(k: &Kept) -> String {
    json::text(&k.state.settings_of(SHOP), "mode")
}

/// Whether the bottom bar shows the Shop tab.
pub fn shows_tab(k: &Kept) -> bool {
    let p = k.state.settings_of(SHOP);
    let m = json::text(&p, "mode");
    // before the first choice the own list is the one (0.20.4's default: the tab on)
    let m = if m.is_empty() {
        MODE_HERE.to_string()
    } else {
        m
    };
    rules::shows_tab(json::flag(&p, "tab"), &m, json::flag(&p, "tab_for_ha"))
        || (m == MODE_HA && json::flag(&p, "tab_for_ha"))
}

/// Whether the Shop tab shows Home Assistant's list (else the own list).
pub fn tab_is_ha(k: &Kept) -> bool {
    let p = k.state.settings_of(SHOP);
    json::text(&p, "mode") == MODE_HA && json::text(&p, "tab_shows") != SHOWS_HERE
}

/// The list picked (entity) and its name.
pub fn picked(k: &Kept, lists: &[(String, String)]) -> Option<(String, String)> {
    let p = k.state.settings_of(SHOP);
    rules::pick_list(lists, &json::text(&p, "ha_list")).cloned()
}

/// Adds things to the own list: "Added 3 things to your shopping list".
pub fn add_here(k: &mut Kept, phone: &dyn Phone, names: &[String]) -> Result<String, Problem> {
    let n = crate::act::add_to_list(k, phone, names)?;
    Ok(count("rc_shop_added_here", i64::try_from(n).unwrap_or(0)))
}

/// "Added 3 things to Shopping List".
pub fn added_ha_words(n: usize, list: &str) -> String {
    let key = if n == 1 {
        "rc_shop_added_ha#one"
    } else {
        "rc_shop_added_ha#other"
    };
    recipes::words::fill(key, &[&n.to_string(), list])
}

/// The Shop tab's line under its title.
pub fn tab_line(k: &Kept, list_name: &str) -> String {
    if tab_is_ha(k) {
        fill("rc_shop_tab_ha", &[list_name])
    } else {
        w("rc_shop_tab_here")
    }
}

/// Ticks one of the own list off or back on.
pub fn tick_here(k: &mut Kept, phone: &dyn Phone, id: &str, done: bool) -> Result<(), Problem> {
    let mut list = k.shop.clone();
    if let Some(i) = list.iter_mut().find(|i| i.id == id) {
        i.done = done;
    }
    k.save_shop(list, phone.now())?;
    phone.run_job(crate::phone::jobs::OTHER, false);
    Ok(())
}

/// Takes one off the own list (Undo puts it back with [`put_back_here`]).
pub fn remove_here(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<Option<ShopItem>, Problem> {
    let gone = k.shop.iter().find(|i| i.id == id).cloned();
    let list = k.shop.iter().filter(|i| i.id != id).cloned().collect();
    k.save_shop(list, phone.now())?;
    phone.run_job(crate::phone::jobs::OTHER, false);
    Ok(gone)
}

/// Undo: the item back as it was.
pub fn put_back_here(k: &mut Kept, phone: &dyn Phone, item: ShopItem) -> Result<(), Problem> {
    let mut list = k.shop.clone();
    list.retain(|i| i.id != item.id);
    list.push(item);
    k.save_shop(list, phone.now())
}

/// Clear ticked on the own list.
pub fn clear_ticked_here(k: &mut Kept, phone: &dyn Phone) -> Result<usize, Problem> {
    let before = k.shop.len();
    let list: Vec<ShopItem> = k.shop.iter().filter(|i| !i.done).cloned().collect();
    let n = before - list.len();
    k.save_shop(list, phone.now())?;
    Ok(n)
}

/// Empty this list (Settings › Shopping list).
pub fn empty_here(k: &mut Kept, phone: &dyn Phone) -> Result<(), Problem> {
    k.save_shop(Vec::new(), phone.now())
}

/// The own list as text (Send the list as text): what's still to buy, one a line.
pub fn as_text(items: &[ShopItem]) -> String {
    items
        .iter()
        .filter(|i| !i.done)
        .map(|i| format!("• {}", i.name))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use std::cell::RefCell;

    struct Ha {
        calls: RefCell<Vec<String>>,
    }

    impl HaNet for Ha {
        fn call(&self, url: &str, _t: &str, call: &HaCall) -> Result<(u16, String), String> {
            self.calls.borrow_mut().push(format!("{url}{}", call.path));
            Ok((200, match call.path {
                "/api/states" => r#"[{"entity_id":"todo.shopping_list","attributes":{"friendly_name":"Shopping List"}},{"entity_id":"light.x"}]"#.into(),
                _ => r#"{"service_response":{"todo.shopping_list":{"items":[{"uid":"u1","summary":"Milk","status":"needs_action"}]}}}"#.into(),
            }))
        }
        fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
            let ip = if host.ends_with(".local") || host.ends_with(".lan") {
                "192.168.1.5"
            } else {
                "93.184.216.34"
            };
            Some(vec![ip.parse().ok()?])
        }
    }

    #[test]
    fn home_assistant_here_and_the_own_list() {
        let ha = Ha {
            calls: RefCell::new(Vec::new()),
        };
        let (url, lists) = connect(&ha, "homeassistant.local:8123/", "tok").unwrap();
        assert_eq!(url, "http://homeassistant.local:8123");
        assert_eq!(
            lists,
            vec![(
                "todo.shopping_list".to_string(),
                "Shopping List".to_string()
            )]
        );
        // plain http out on the internet never gets the token
        assert!(!safe_for_token("http://example.com", &ha));
        assert!(app_add(&ha, "http://example.com", "tok", "todo.x", &["Milk".into()]).is_err());
        assert_eq!(
            app_items(&ha, &url, "tok", "todo.shopping_list").unwrap()[0].name,
            "Milk"
        );
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        assert_eq!(
            add_here(&mut k, &f, &["Milk".into(), "Eggs".into()]).unwrap(),
            "Added 2 things to your shopping list"
        );
        let id = k.shop[0].id.clone();
        tick_here(&mut k, &f, &id, true).unwrap();
        assert_eq!(as_text(&k.shop), "• Eggs");
        assert_eq!(clear_ticked_here(&mut k, &f).unwrap(), 1);
        let first = k.shop[0].id.clone();
        let gone = remove_here(&mut k, &f, &first).unwrap().unwrap();
        put_back_here(&mut k, &f, gone).unwrap();
        assert_eq!(k.shop.len(), 1);
        assert!(shows_tab(&k));
        set_ha_url(&mut k, &url).unwrap();
        assert_eq!(ha_url(&k), url);
        assert!(!crate::data::settings_json(&k)
            .to_string()
            .contains("homeassistant.local"));
        assert_eq!(
            server_lists(
                &json!({"homeAssistant": {"connected": true, "lists": [{"entity": "todo.a", "name": "A"}]}})
            ),
            Some(vec![("todo.a".to_string(), "A".to_string())])
        );
        assert_eq!(added_ha_words(1, "A"), "Added 1 thing to A");
    }
}
