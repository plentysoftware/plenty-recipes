//! Recipes' own Settings pages (handover §7) and what Plenty Core's shared pages need from Recipes: the main page in
//! the family order (Plenty Connect, Other ways to sync; Your data, Backups, Recycle bin; **Recipes**: Recipes and
//! meal plan, Shopping list, Cooking history; Notifications; Permissions; Look and feel with Make it yours's Widgets
//! first; Privacy and security with What leaves your phone; Help, Send feedback, About), Recipes and meal plan (with
//! Meals on the plan), Shopping list, Notifications (Timers), Permissions, Your data's own formats and the credits.

use plenty_ui::settings::{make, App, Need, NeedGroup, Page, Row, Section, Value};
use recipes::json;
use recipes::settings::{RECIPES, SHOP, TIMERS};
use recipes::shopping::{MODE_HA, MODE_HERE, SHOWS_HERE, SHOWS_MIRROR};
use serde_json::json;

use crate::keep::Kept;
use crate::{count, fill, w};

/// Recipes and meal plan: 0.20.4's page id.
pub const RECIPES_PLAN: &str = "recipes";
/// Shopping list.
pub const SHOPPING: &str = "shopping";
/// Cooking history: a screen of the app's, opened from Settings through a page row (so it has its ›).
pub const HISTORY: &str = "rc_history_screen";

/// What Settings' main page holds (Plenty Core builds it in the fixed order).
pub fn app() -> App {
    App {
        name: w("app_launcher_name"),
        description: w("rs_desc"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("rs_section_recipes")),
            vec![
                make::opens(&w("rs_recipes_plan"), "recipes", RECIPES_PLAN),
                make::opens(&w("rs_shopping"), "basket", SHOPPING),
                make::opens(&w("rs_history"), "history", HISTORY),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-recipes#help".into()),
        version: crate::VERSION.into(),
        home_assistant: true,
        widgets: vec![make::action(
            &w("rs_widget_add"),
            Some(&w("rs_widget_add_info")),
            "rc_add_widget",
            None,
            false,
        )],
        bottom_bar: true,
        // the app's file can carry a password and the Plenty Connect details
        export: Default::default(),
    }
}

/// The crates About thanks (handover §4 #16, §11), with the text reader's models (CC BY-SA 4.0, in the words their
/// author asks for), schema.org (CC BY-SA 3.0), and the apps whose ideas helped.
pub fn credits() -> Vec<String> {
    [
        "Slint (GPL-3.0)",
        "jiff (MIT or Unlicense)",
        "serde_json (MIT or Apache-2.0)",
        "regex (MIT or Apache-2.0)",
        "scraper and html5ever (ISC; MIT or Apache-2.0)",
        "zip (MIT)",
        "flate2 (MIT or Apache-2.0)",
        "sha2 (MIT or Apache-2.0)",
        "base64 (MIT or Apache-2.0)",
        "image (MIT or Apache-2.0)",
        "pdf-writer (MIT or Apache-2.0)",
        "ocrs and rten, by Robert Knight (MIT or Apache-2.0)",
        "Ocrs models (https://github.com/robertknight/ocrs-models), trained on the HierText dataset by Google Research. Licensed under CC BY-SA 4.0.",
        "ureq and rustls (MIT or Apache-2.0)",
        "zxing-android-embedded (Apache-2.0)",
        "schema.org Recipe (CC BY-SA 3.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .chain([w("rs_credit_mealie"), w("rs_credit_nextcloud")])
    .collect()
}

/// What the phone allows, for Notifications and Permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed {
    /// Notifications.
    pub notifications: bool,
    /// The camera.
    pub camera: bool,
    /// Exact alarms (only asked on Android 12).
    pub alarms: Option<bool>,
    /// Full-screen alerts.
    pub full_screen: bool,
    /// Do Not Disturb access.
    pub dnd: bool,
}

/// Home Assistant, as Shopping list shows it.
#[derive(Debug, Clone, Default)]
pub struct HaState {
    /// Connected here (an address and a token).
    pub here: bool,
    /// On Plenty Connect.
    pub joined: bool,
}

fn s(k: &Kept, file: &str) -> json::Obj {
    k.state.settings_of(file)
}

fn recipes_plan(k: &Kept) -> Page {
    let p = s(k, RECIPES);
    let sort = json::text_or(&p, "sort", "recent");
    let meals = recipes::settings::meals(&p);
    let mut ticked = vec![w("rc_dinner")];
    if meals.breakfast {
        ticked.insert(0, w("rc_breakfast"));
    }
    if meals.lunch {
        ticked.insert(ticked.len() - 1, w("rc_lunch"));
    }
    if meals.other {
        ticked.push(w("rc_other_meal"));
    }
    make::page(
        RECIPES_PLAN,
        &w("rs_recipes_plan"),
        &w("rs_recipes_plan_desc"),
        vec![
            make::section(
                Some(&w("rs_section_recipes")),
                vec![
                    make::choice(
                        &w("rs_default_serves"),
                        Some(&w("rs_default_serves_info")),
                        "default_serves",
                        (1..=12).map(|n| (Value::Int(n), n.to_string())).collect(),
                        Value::Int(json::int(&p, "default_serves").clamp(1, 12)),
                    ),
                    make::choice(
                        &w("rs_sort"),
                        None,
                        "sort",
                        [
                            ("recent", "rc_sort_recent"),
                            ("az", "rc_sort_az"),
                            ("quick", "rc_sort_quick"),
                            ("cooked", "rc_sort_cooked"),
                        ]
                        .iter()
                        .map(|(v, k)| (Value::Text((*v).into()), w(k)))
                        .collect(),
                        Value::Text(sort),
                    ),
                    make::toggle(
                        &w("rs_convert"),
                        Some(&w("rs_convert_info")),
                        "convert",
                        json::flag(&p, "convert"),
                        None,
                    ),
                    make::toggle(
                        &w("rs_show_nutrition"),
                        Some(&w("rs_show_nutrition_info")),
                        "show_nutrition",
                        json::flag(&p, "show_nutrition"),
                        None,
                    ),
                ],
            ),
            make::section(
                Some(&w("rs_section_plan")),
                vec![
                    make::action(
                        &w("rn_meals_on_plan"),
                        Some(&w("rn_meals_on_plan_info")),
                        "meals_on_plan",
                        Some(&ticked.join(", ")),
                        false,
                    ),
                    make::toggle(
                        &w("rs_family_plan"),
                        Some(&w("rs_family_plan_info")),
                        "family_plan",
                        json::flag(&p, "family_plan"),
                        None,
                    ),
                    make::note(&w("rs_week_start_note")),
                ],
            ),
            make::section(
                Some(&w("rs_section_coming")),
                vec![make::note(&w("rs_restock_note"))],
            ),
        ],
    )
}

fn shopping(k: &Kept, ha: &HaState) -> Page {
    let p = s(k, SHOP);
    let mode = json::text(&p, "mode");
    let tab = json::flag(&p, "tab");
    let mut rows = vec![make::choice(
        &w("rs_shop_where"),
        Some(&w("rs_shop_where_info")),
        "mode",
        vec![
            (Value::Text(MODE_HA.into()), w("rs_shop_where_ha")),
            (Value::Text(MODE_HERE.into()), w("rs_shop_where_here")),
        ],
        Value::Text(if mode.is_empty() {
            MODE_HERE.into()
        } else {
            mode.clone()
        }),
    )];
    let tab_on = if mode == MODE_HA {
        json::flag(&p, "tab_for_ha")
    } else {
        tab
    };
    rows.push(make::toggle(
        &w("rs_shop_tab"),
        Some(&w("rs_shop_tab_info")),
        "tab",
        tab_on,
        None,
    ));
    if mode == MODE_HA && tab_on {
        rows.push(make::choice(
            &w("rs_shop_tab_shows"),
            Some(&w("rs_shop_tab_shows_info")),
            "tab_shows",
            vec![
                (Value::Text(SHOWS_MIRROR.into()), w("rs_shop_tab_shows_ha")),
                (Value::Text(SHOWS_HERE.into()), w("rs_shop_tab_shows_here")),
            ],
            Value::Text(json::text_or(&p, "tab_shows", SHOWS_MIRROR)),
        ));
    }
    let mut ha_rows = vec![make::note(&w(if ha.joined {
        "rs_ha_server_note"
    } else {
        "rs_ha_no_server_note"
    }))];
    let list_name = json::text(&p, "ha_list_name");
    ha_rows.push(make::action(
        &w("rs_shop_which_list"),
        Some(&w("rs_shop_which_list_info")),
        "ha_list",
        Some(&if list_name.is_empty() {
            w("rc_shop_ha_shopping")
        } else {
            list_name
        }),
        false,
    ));
    ha_rows.push(make::action(
        &w(if ha.here {
            "rs_ha_change"
        } else {
            "rs_ha_connect"
        }),
        Some(&w("rs_ha_connect_info")),
        "ha_connect",
        None,
        false,
    ));
    if ha.here {
        ha_rows.push(make::action(
            &w("rs_ha_forget"),
            Some(&w("rs_ha_forget_info")),
            "ha_forget",
            None,
            true,
        ));
    }
    ha_rows.push(make::action(
        &w("rc_shop_restock_title"),
        None,
        "restock",
        None,
        false,
    ));
    let mut here_rows = vec![make::note(&w("rc_shop_tab_here_note"))];
    if !k.shop.is_empty() {
        here_rows.push(make::action(
            &w("rs_shop_empty_here"),
            None,
            "shop_empty",
            Some(&k.shop.len().to_string()),
            true,
        ));
    }
    make::page(
        SHOPPING,
        &w("rs_shopping"),
        &w("rs_shopping_desc"),
        vec![
            make::section(None, rows),
            make::section(Some(&w("rs_section_ha")), ha_rows),
            make::section(Some(&w("rs_section_shop_here")), here_rows),
        ],
    )
}

/// Keep ringing's choices (0, 1, 5, 10 minutes).
pub fn ring_for_options() -> Vec<(Value, String)> {
    vec![
        (Value::Int(0), w("rs_until_stopped")),
        (Value::Int(1), w("rs_one_minute")),
        (Value::Int(5), w("rs_five_minutes")),
        (Value::Int(10), w("rs_ten_minutes")),
    ]
}

fn notifications(k: &Kept, a: Allowed) -> Page {
    let p = s(k, TIMERS);
    let mut rows = Vec::new();
    if !a.notifications {
        rows.push(make::action(
            &w("plenty_core_allow_notifications"),
            Some(&w("rs_perm_notifications_info")),
            "notifications",
            None,
            false,
        ));
    }
    let sound = json::text_or(&p, "sound", "beep");
    rows.push(make::choice(
        &w("rs_sound"),
        None,
        "sound",
        vec![
            (Value::Text("beep".into()), w("rs_sound_beep")),
            (Value::Text("alarm".into()), w("rs_sound_alarm")),
        ],
        Value::Text(sound),
    ));
    rows.push(make::action(
        &w("rs_try_sound"),
        Some(&w("rs_try_sound_info")),
        "try_sound",
        None,
        false,
    ));
    rows.push(make::toggle(
        &w("rs_vibrate"),
        None,
        "vibrate",
        json::flag(&p, "vibrate"),
        None,
    ));
    rows.push(make::choice(
        &w("rs_ring_for"),
        Some(&w("rs_ring_for_info")),
        "ring_for",
        ring_for_options(),
        Value::Int(json::int(&p, "ring_for")),
    ));
    // Show over the lock screen is kept but not shown: Plenty Core's ring always shows over the lock screen, so
    // the switch would do nothing (held for Core's "not over the lock screen" choice)
    rows.push(make::toggle(
        &w("rs_screen_on"),
        Some(&w("rs_screen_on_info")),
        "screen_on",
        json::flag(&p, "screen_on"),
        None,
    ));
    rows.push(make::note(&w("rs_timers_note")));
    rows.push(make::note(&w("rn_volume_keys_note")));
    let mut page =
        plenty_ui::settings::notifications(vec![make::section(Some(&w("rs_timers")), rows)], true);
    page.description = w("rs_notifications_desc");
    page
}

fn permissions(a: Allowed) -> Page {
    let mut needs = vec![Need {
        id: "notifications",
        title: w("plenty_perm_notifications"),
        why: w("rs_perm_notifications_info"),
        allowed: a.notifications,
    }];
    if let Some(alarms) = a.alarms {
        needs.push(Need {
            id: "alarms",
            title: w("rn_perm_alarms"),
            why: w("rs_perm_alarms_info"),
            allowed: alarms,
        });
    }
    needs.push(Need {
        id: "full_screen",
        title: w("rn_perm_full_screen"),
        why: w("rs_perm_full_screen_info"),
        allowed: a.full_screen,
    });
    needs.push(Need {
        id: "dnd",
        title: w("rs_perm_dnd"),
        why: w("rs_perm_dnd_info"),
        allowed: a.dnd,
    });
    needs.push(Need {
        id: "camera",
        title: w("plenty_perm_camera"),
        why: w("rs_perm_camera_info"),
        allowed: a.camera,
    });
    let mut p = plenty_ui::settings::permissions_grouped(
        &[NeedGroup {
            label: w("app_home_name"),
            needs,
        }],
        None,
    );
    p.sections.push(make::section(
        None,
        vec![
            make::note(&w("rs_perm_photos_note")),
            make::note(&w("rs_perm_internet_note")),
        ],
    ));
    p
}

/// One of Recipes' own pages, or one of the shared pages Recipes fills (Notifications, Permissions).
pub fn page(k: &Kept, id: &str, a: Allowed, ha: &HaState) -> Option<Page> {
    match id {
        RECIPES_PLAN => Some(recipes_plan(k)),
        SHOPPING => Some(shopping(k, ha)),
        HISTORY => Some(make::page(id, "", "", Vec::new())),
        plenty_ui::settings::ids::NOTIFICATIONS => Some(notifications(k, a)),
        plenty_ui::settings::ids::PERMISSIONS => Some(permissions(a)),
        _ => None,
    }
}

/// Your data's own part: other recipe apps' files, and Recipes' own zip.
pub fn your_data() -> Vec<Section> {
    vec![make::section(
        Some(&w("rn_own_formats")),
        vec![make::chooser_row(
            &w("rc_import_file"),
            &w("rc_import_file_info"),
            "import",
            "rc_import_file",
        )],
    )]
}

/// Privacy and security: Plenty Core's page, then **What leaves your phone** (handover §7.5).
pub fn privacy(k: &Kept, online: &[Row]) -> Page {
    let mut p = plenty_ui::settings::privacy(
        k.state.lock.on,
        k.state.lock.after_ms,
        k.state.shared.hide_screens,
        online,
    );
    let at = p
        .sections
        .iter()
        .position(|s| {
            s.label.as_deref() == Some(plenty_ui::words::word("plenty_privacy_promise_label"))
        })
        .unwrap_or(p.sections.len());
    p.sections.insert(
        at,
        Section {
            label: Some(w("rs_privacy_leaves")),
            rows: vec![
                make::note(&w("rs_privacy")),
                make::note(&w("rn_privacy_links")),
            ],
        },
    );
    p
}

/// Privacy's Going online rows (family answer 27): recipe websites (the links you give it) and Home Assistant.
pub fn online() -> Vec<Row> {
    vec![
        make::note(&w("rn_online_connect")),
        make::note(&w("rn_online_recipes")),
        make::note(&w("rn_online_ha")),
    ]
}

/// What this app sends, for Plenty Connect's page: (kind, words, on).
pub fn kinds(k: &Kept) -> Vec<(String, String, bool)> {
    vec![
        (
            "recipes".into(),
            w("rc_sync_recipes"),
            k.state.own.send_recipes,
        ),
        ("mealplan".into(), w("rc_sync_plan"), k.state.own.send_plan),
        (
            "settings".into(),
            w("rn_sync_settings"),
            k.state.own.send_settings,
        ),
    ]
}

/// Sets one of Recipes' own settings from a page. False when it isn't Recipes'.
pub fn set(k: &mut Kept, key: &str, v: &Value) -> bool {
    let file = if [
        "default_serves",
        "sort",
        "convert",
        "show_nutrition",
        "family_plan",
        "plan_breakfast",
        "plan_lunch",
        "plan_other",
    ]
    .contains(&key)
    {
        RECIPES
    } else if ["mode", "tab", "tab_shows", "ha_list", "ha_list_name"].contains(&key) {
        SHOP
    } else if ["sound", "vibrate", "ring_for", "lock_screen", "screen_on"].contains(&key) {
        TIMERS
    } else {
        return false;
    };
    let value = match v {
        Value::Bool(b) => json!(b),
        Value::Int(n) => json!(n),
        Value::Text(t) => json!(t),
    };
    let mut have = k
        .state
        .settings
        .get(file)
        .and_then(serde_json::Value::as_object)
        .cloned()
        .unwrap_or_default();
    // the Shop tab while Home Assistant is chosen is its own setting (0.20.4's `tab_for_ha`)
    let key = if key == "tab" && json::text(&s(k, SHOP), "mode") == MODE_HA {
        "tab_for_ha"
    } else {
        key
    };
    if !recipes::settings::allowed(key, &value) {
        return false;
    }
    have.insert(key.to_string(), value);
    k.state
        .settings
        .insert(file.into(), serde_json::Value::Object(have));
    let _ = k.save_state();
    true
}

/// Meals on the plan's tick boxes: (words, ticked, can change), Breakfast, Lunch, Dinner (always), Other.
pub fn meals_ticks(k: &Kept) -> Vec<(String, bool, bool)> {
    let m = recipes::settings::meals(&s(k, RECIPES));
    vec![
        (w("rc_breakfast"), m.breakfast, true),
        (w("rc_lunch"), m.lunch, true),
        (w("rc_dinner"), true, false),
        (w("rc_other_meal"), m.other, true),
    ]
}

/// Meals on the plan, ticked.
pub fn set_meals(k: &mut Kept, breakfast: bool, lunch: bool, other: bool) {
    set(k, "plan_breakfast", &Value::Bool(breakfast));
    set(k, "plan_lunch", &Value::Bool(lunch));
    set(k, "plan_other", &Value::Bool(other));
}

/// The own list's count for Empty this list's dialog.
pub fn empty_list_words(k: &Kept) -> String {
    format!(
        "{} {}",
        w("rs_shop_empty_here_confirm"),
        count("rc_shop_to_buy", i64::try_from(k.shop.len()).unwrap_or(0))
    )
}

/// Connected words for Connect Home Assistant here.
pub fn ha_connected_words(lists: usize) -> String {
    count("rs_ha_connected_n", i64::try_from(lists).unwrap_or(0))
}

/// "Playing: Kitchen timer beep".
pub fn playing_words(sound: &str) -> String {
    fill(
        "rs_try_sound_playing",
        &[&w(if sound == "alarm" {
            "rs_sound_alarm"
        } else {
            "rs_sound_beep"
        })],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(p: &Page) -> Vec<String> {
        p.sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.title().to_string())
            .collect()
    }

    #[test]
    fn the_main_page_and_own_pages() {
        let main = plenty_ui::settings::main(&app());
        let t = titles(&main);
        let at = |x: &str| {
            t.iter()
                .position(|y| y == x)
                .unwrap_or_else(|| panic!("{x} in {t:?}"))
        };
        assert!(at("Recycle bin") < at("Recipes and meal plan"));
        assert!(at("Recipes and meal plan") < at("Shopping list"));
        assert!(at("Shopping list") < at("Cooking history"));
        assert!(at("Cooking history") < at("Notifications"));
        assert!(at("Send feedback") < at("About"));
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let p = page(&k, RECIPES_PLAN, Allowed::default(), &HaState::default()).unwrap();
        let tt = titles(&p);
        assert!(tt.iter().any(|x| x == "Meals on the plan"));
        assert!(set(&mut k, "sort", &Value::Text("az".into())));
        assert!(!set(&mut k, "sort", &Value::Text("nonsense".into())));
        assert_eq!(json::text(&k.state.settings_of(RECIPES), "sort"), "az");
        set_meals(&mut k, true, false, true);
        let m = meals_ticks(&k);
        assert!(m[0].1 && !m[1].1 && m[2].1 && !m[2].2);
        // the Shop tab under Home Assistant is its own setting
        assert!(set(&mut k, "mode", &Value::Text("ha".into())));
        assert!(set(&mut k, "tab", &Value::Bool(true)));
        assert!(json::flag(&k.state.settings_of(SHOP), "tab_for_ha"));
        let sp = titles(&page(&k, SHOPPING, Allowed::default(), &HaState::default()).unwrap());
        assert!(sp.iter().any(|x| x == "Shop tab shows"));
        let n = titles(
            &page(
                &k,
                plenty_ui::settings::ids::NOTIFICATIONS,
                Allowed::default(),
                &HaState::default(),
            )
            .unwrap(),
        );
        assert!(n.iter().any(|x| x == "Keep ringing"));
        assert!(!set(&mut k, "plenty_bold", &Value::Bool(true)));
    }
}
