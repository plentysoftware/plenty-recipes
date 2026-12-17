//! Your data (handover §7.5, §9): Choose what to export and import with tick boxes (Recipes and photos, Books, Meal
//! plan, Cooking history, Shopping list (this app's own), Settings, Plenty Connect details), in Plenty Core's Export
//! everything file with the app's own zip inside (`data/plenty-recipes-…zip`, which 0.20.4 reads); the other apps'
//! files (Mealie, Nextcloud Cookbook, Paprika, Tandoor, schema.org, a web page, plain text) brought in through the
//! engine; Transfer between devices; Backups (Plenty Core's schedule); the settings file and Plenty Connect's
//! settings copy; What's stored; Reset all settings.

use std::io::Cursor;

use plenty_backup::everything::{self, Entry, Info, Part};
use plenty_backup::schedule::{self, Every};
use recipes::export::{self, Export, Photos};
use recipes::imports::{self, Got, PHOTO_MARK};
use recipes::recipe::{is_safe_name, Recipe};
use recipes::settings::{self as rs, RECIPES, SHOP, TIMERS};
use serde_json::{json, Map, Value};

use crate::keep::{Kept, Problem};
use crate::phone::{Ids, Phone};
use crate::{count, fill, w};

/// How long the bin keeps things (30 days, ms).
const BIN_KEEP_MS: i64 = recipes::bin::DAYS * 86_400_000;

/// The most a backup may be for Plenty Connect's locked copy.
pub const CONNECT_MAX: usize = 8 * 1024 * 1024;
/// The longest side a photo brought in is kept at.
pub const PHOTO_SIDE: u32 = 1600;

/// Choose what to export (and import)'s tick boxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticks {
    /// Recipes and photos.
    pub recipes: bool,
    /// Books.
    pub books: bool,
    /// The meal plan.
    pub plan: bool,
    /// Cooking history.
    pub history: bool,
    /// The app's own shopping list.
    pub shop: bool,
    /// Settings.
    pub settings: bool,
    /// Plenty Connect details.
    pub connect: bool,
}

impl Ticks {
    /// Everything (Transfer between devices, Backups).
    pub const ALL: Ticks = Ticks {
        recipes: true,
        books: true,
        plan: true,
        history: true,
        shop: true,
        settings: true,
        connect: true,
    };

    /// The tick boxes' words, in order.
    pub fn words() -> Vec<String> {
        [
            "rn_tick_recipes",
            "rn_tick_books",
            "rn_tick_plan",
            "rn_tick_history",
            "rn_tick_shop",
            "rn_tick_settings",
            "rn_tick_connect",
        ]
        .iter()
        .map(|k| w(k))
        .collect()
    }

    /// As a list of ticks, in [`Ticks::words`]'s order.
    pub fn to_list(self) -> [bool; 7] {
        [
            self.recipes,
            self.books,
            self.plan,
            self.history,
            self.shop,
            self.settings,
            self.connect,
        ]
    }

    /// From a list of ticks.
    pub fn from_list(l: &[bool]) -> Ticks {
        let at = |i: usize| l.get(i).copied().unwrap_or(false);
        Ticks {
            recipes: at(0),
            books: at(1),
            plan: at(2),
            history: at(3),
            shop: at(4),
            settings: at(5),
            connect: at(6),
        }
    }

    fn any_data(self) -> bool {
        self.recipes || self.books || self.plan || self.history || self.shop
    }
}

/// The photos folder, as the engine's export reads it.
pub struct Folder<'a>(pub &'a Kept);

impl Photos for Folder<'_> {
    fn size(&self, name: &str) -> Option<u64> {
        std::fs::metadata(self.0.photo_file(name)?)
            .ok()
            .map(|m| m.len())
    }
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.0.photo_file(name)?).ok()
    }
}

/// Settings as a settings file (`plenty_settings`) and the settings copy: the shared ones and Recipes' three files
/// (this phone's own keys left out).
pub fn settings_json(k: &Kept) -> Value {
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!(crate::APP_ID));
    o.insert("Prefs".into(), Value::Object(k.state.shared.to_prefs()));
    for f in [RECIPES, SHOP, TIMERS] {
        let mut v = k.state.settings_of(f);
        for key in rs::phone_only(f) {
            v.remove(*key);
        }
        o.insert(f.into(), Value::Object(v));
    }
    Value::Object(o)
}

/// Takes settings from a settings file or another device's copy: every shared one but this phone's screenshots, and
/// Recipes' own by 0.20.4's rules (this phone's own keys stay). Returns how many.
pub fn take_settings(k: &mut Kept, v: &Value) -> usize {
    let Some(o) = v.as_object() else { return 0 };
    let mut n = 0;
    if let Some(p) = o.get("Prefs").and_then(Value::as_object) {
        for (key, val) in p {
            let value = match val {
                Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
                Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
                Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
                _ => continue,
            };
            if key == "plenty_secure_screen" || key == "plenty_screenshots_asked" {
                continue;
            }
            if k.state.shared.set(key, &value) {
                n += 1;
            }
        }
    }
    for f in [RECIPES, SHOP, TIMERS] {
        let Some(m) = o.get(f).and_then(Value::as_object) else {
            continue;
        };
        let mut have = k
            .state
            .settings
            .get(f)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for (key, val) in m {
            if rs::phone_only(f).contains(&key.as_str()) || !rs::allowed(key, val) {
                continue;
            }
            have.insert(key.clone(), val.clone());
            n += 1;
        }
        k.state.settings.insert(f.into(), Value::Object(have));
    }
    let _ = k.save_state();
    n
}

/// The app's own zip of what's ticked: (name, bytes). With recipes ticked, your recipes in the bin go too (17 Dec,
/// Declan: every backup carries the bin).
pub fn own_zip(
    k: &Kept,
    t: Ticks,
    local: jiff::civil::DateTime,
) -> Result<(String, Vec<u8>), String> {
    let empty_r: Vec<Recipe> = Vec::new();
    let bin = if t.recipes {
        k.bin().unwrap_or_default()
    } else {
        Vec::new()
    };
    let bytes = export::zip_with_bin(
        &Export {
            recipes: if t.recipes { &k.recipes } else { &empty_r },
            books: if t.books { &k.books } else { &[] },
            plan: if t.plan { &k.plan } else { &[] },
            history: if t.history { &k.history } else { &[] },
            shop: if t.shop { &k.shop } else { &[] },
        },
        &bin,
        &Folder(k),
    )?;
    Ok((export::file_name(local), bytes))
}

/// An export of what's ticked: (file name, media type, bytes), or None when nothing was ticked. Settings or Plenty
/// Connect's details go in Plenty Core's Export everything file around the app's zip; data alone is the app's zip.
pub fn export(
    k: &Kept,
    t: Ticks,
    connect_json: Option<Vec<u8>>,
    local: jiff::civil::DateTime,
    now_ms: i64,
) -> Option<(String, String, Vec<u8>)> {
    let with_connect = t.connect && connect_json.is_some();
    if !t.settings && !with_connect {
        if !t.any_data() {
            return None;
        }
        let (name, bytes) = own_zip(k, t, local).ok()?;
        return Some((name, "application/zip".into(), bytes));
    }
    let mut parts = Vec::new();
    if t.any_data() {
        let (name, bytes) = own_zip(k, t, local).ok()?;
        parts.push(Part::new(
            everything::DATA,
            &[everything::DATA],
            move || Ok(Entry::bytes(&format!("data/{name}"), bytes)),
        ));
    }
    if t.settings {
        let s = settings_json(k).to_string().into_bytes();
        parts.push(Part::new(
            everything::SETTINGS,
            &[everything::SETTINGS],
            move || Ok(Entry::bytes("settings.json", s)),
        ));
    }
    if let (true, Some(c)) = (with_connect, connect_json) {
        parts.push(Part::new(
            everything::CONNECT,
            &[everything::CONNECT],
            move || Ok(Entry::bytes("connect.json", c)),
        ));
    }
    let info = Info {
        app: crate::APP_ID.into(),
        app_name: w("app_name"),
        version: Some(crate::VERSION.into()),
        made: now_ms,
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).ok()?;
    let day = format!(
        "{:04}-{:02}-{:02}",
        local.year(),
        local.month(),
        local.day()
    );
    Some((
        everything::file_name("recipes", &day),
        "application/octet-stream".into(),
        out.into_inner(),
    ))
}

/// A photo brought in, made a JPEG in the photos folder under a new name of the app's own; None when it isn't a
/// picture.
pub fn keep_photo(k: &Kept, phone: &dyn Phone, bytes: &[u8]) -> Option<String> {
    let p = plenty_ui::picture::decode(
        bytes,
        &plenty_ui::picture::Read {
            max_side: PHOTO_SIDE,
            upright: true,
        },
    )
    .ok()?;
    let jpeg = p.to_jpeg(85).ok()?;
    let name = Ids::of(phone).photo();
    std::fs::write(k.photos().join(&name), jpeg).ok()?;
    Some(name)
}

/// What was brought in, in words.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Brought {
    /// The recipes added (their ids).
    pub recipes: Vec<String>,
    /// What to say.
    pub words: String,
}

/// Brings in what a file held (made the person's own: fresh ids, private), its photos kept as JPEGs, only the
/// ticked parts. A book is added once; meals and history follow their recipes.
pub fn take_in(k: &mut Kept, phone: &dyn Phone, got: Got, t: Ticks) -> Result<Brought, Problem> {
    let now = phone.now();
    let ids = Ids::of(phone);
    let got = imports::fresh(got, || ids.next(), now);
    let mut photo_names: Vec<(String, String)> = Vec::new();
    for (key, bytes) in &got.photos {
        if let Some(n) = keep_photo(k, phone, bytes) {
            photo_names.push((key.clone(), n));
        }
    }
    let name_of = |p: &str| -> String {
        if p.starts_with(PHOTO_MARK) {
            photo_names
                .iter()
                .find(|(key, _)| key == p)
                .map(|(_, n)| n.clone())
                .unwrap_or_default()
        } else if is_safe_name(p) && k.photo_file(p).is_some() {
            p.to_string()
        } else {
            String::new()
        }
    };
    let mut added = Vec::new();
    let mut fixed = Vec::new();
    if t.recipes {
        for mut r in got.recipes.clone() {
            r.photo = name_of(&r.photo);
            r.pages = r
                .pages
                .iter()
                .map(|p| name_of(p))
                .filter(|p| !p.is_empty())
                .collect();
            if !t.books {
                r.books.clear();
            }
            added.push(r.id.clone());
            fixed.push(r);
        }
    }
    if t.recipes {
        // what waited in the bin goes back in the bin with its time, never live, never over a recipe here with its
        // id (live or binned), and not once it has waited 30 days
        for b in &got.bin {
            if b.recipe.id.is_empty()
                || b.deleted <= 0
                || now.saturating_sub(b.deleted) >= BIN_KEEP_MS
            {
                continue;
            }
            let mut r = b.recipe.clone();
            r.photo = name_of(&r.photo);
            r.pages = r
                .pages
                .iter()
                .map(|p| name_of(p))
                .filter(|p| !p.is_empty())
                .collect();
            r.remote.clear();
            r.rev = 0;
            r.dirty = false;
            r.owner.clear();
            r.view_only = false;
            if !t.books {
                r.books.clear();
            }
            let _ = k.bin_from_backup(&r, b.deleted, now);
        }
    }
    for r in fixed.iter().rev() {
        k.put_recipe(r.clone(), now)?;
    }
    if t.books {
        let mut shelf = k.books.clone();
        for b in got.books {
            recipes::books::add(&mut shelf, b);
        }
        k.save_books(shelf, now)?;
    }
    if t.plan && t.recipes {
        let mut plan = k.plan.clone();
        plan.extend(got.plan);
        k.save_plan(plan, now)?;
    }
    if t.history && t.recipes {
        let mut list = k.history.clone();
        recipes::history::merge(&mut list, &got.history, &crate::phone::tz(phone));
        k.save_history(list, now)?;
    }
    if t.shop {
        let mut list = k.shop.clone();
        for i in got.shop {
            if !list.iter().any(|x| x.name.eq_ignore_ascii_case(&i.name)) {
                list.push(recipes::recipe::ShopItem {
                    id: ids.next(),
                    ..i
                });
            }
        }
        k.save_shop(list, now)?;
    }
    crate::act::changed(phone);
    let words = match added.len() {
        0 => w("rc_import_nothing"),
        1 => fixed
            .first()
            .map(|r| fill("rc_imported_one", &[&r.name]))
            .unwrap_or_default(),
        n => count("rc_imported", i64::try_from(n).unwrap_or(0)),
    };
    Ok(Brought {
        recipes: added,
        words,
    })
}

/// What a file holds, for Choose what to import's ticks.
pub fn holds(bytes: &[u8], name: Option<&str>) -> Option<Ticks> {
    let mut data = Vec::new();
    if let Ok(Some(o)) = everything::open(Cursor::new(bytes), &mut data) {
        let got = imports::read(&data, Some("plenty-recipes.zip")).unwrap_or_default();
        return Some(Ticks {
            recipes: !got.recipes.is_empty(),
            books: !got.books.is_empty(),
            plan: !got.plan.is_empty(),
            history: !got.history.is_empty(),
            shop: !got.shop.is_empty(),
            settings: o.files.contains_key("settings.json"),
            connect: o.files.contains_key("connect.json"),
        });
    }
    if let Ok(Value::Object(o)) = serde_json::from_slice::<Value>(bytes) {
        if o.contains_key("plenty_settings") {
            return Some(Ticks {
                settings: true,
                ..Ticks::from_list(&[])
            });
        }
    }
    let got = imports::read(bytes, name).ok()?;
    Some(Ticks {
        recipes: !got.recipes.is_empty(),
        books: !got.books.is_empty(),
        plan: !got.plan.is_empty(),
        history: !got.history.is_empty(),
        shop: !got.shop.is_empty(),
        settings: false,
        connect: false,
    })
}

/// Brings a file in (Choose what to import, Transfer between devices, a backup, Import a file): an Export
/// everything file, a settings file, or any recipe file the engine reads. Returns what to say, the recipes added,
/// and the file's Plenty Connect details when they were ticked.
pub fn bring_in(
    k: &mut Kept,
    phone: &dyn Phone,
    bytes: &[u8],
    name: Option<&str>,
    t: Ticks,
) -> Result<(Brought, Option<everything::Opened>), String> {
    let mut data = Vec::new();
    if let Ok(Some(o)) = everything::open(Cursor::new(bytes), &mut data) {
        let mut said = Vec::new();
        let mut brought = Brought::default();
        if !data.is_empty() && t.any_data() {
            let got = imports::read(&data, Some("plenty-recipes.zip")).map_err(|p| p.words())?;
            brought = take_in(k, phone, got, t).map_err(|p| p.0)?;
            said.push(brought.words.clone());
        }
        if t.settings {
            if let Some(s) = o
                .files
                .get("settings.json")
                .and_then(|b| serde_json::from_slice::<Value>(b).ok())
            {
                let n = take_settings(k, &s);
                said.push(
                    plenty_ui::words::word("plenty_everything_did_settings")
                        .replace("%1$d", &n.to_string()),
                );
            }
        }
        brought.words = if said.is_empty() {
            plenty_ui::words::word("plenty_everything_nothing").to_string()
        } else {
            said.join("\n")
        };
        let opened = t.connect.then_some(o);
        return Ok((brought, opened));
    }
    if let Ok(v @ Value::Object(_)) = serde_json::from_slice::<Value>(bytes) {
        if v.get("plenty_settings").is_some() {
            let n = if t.settings { take_settings(k, &v) } else { 0 };
            return Ok((
                Brought {
                    recipes: Vec::new(),
                    words: plenty_ui::words::word("plenty_everything_did_settings")
                        .replace("%1$d", &n.to_string()),
                },
                None,
            ));
        }
    }
    let got = imports::read(bytes, name).map_err(|p| p.words())?;
    if got.recipes.is_empty() {
        return Err(w("rc_import_nothing"));
    }
    let b = take_in(k, phone, got, t).map_err(|p| p.0)?;
    Ok((b, None))
}

/// Backups' file: everything, the app's zip inside Plenty Core's Export everything file with the settings.
pub fn backup(k: &Kept, local: jiff::civil::DateTime, now_ms: i64) -> Option<(String, Vec<u8>)> {
    let t = Ticks {
        connect: false,
        ..Ticks::ALL
    };
    export(k, t, None, local, now_ms).map(|(n, _, b)| (n, b))
}

/// Backups: how often.
pub fn every(k: &Kept) -> Every {
    Every::from_name(&k.state.own.backup_every)
}

/// How many stay in the folder.
pub fn keep(k: &Kept) -> usize {
    schedule::default_keep(every(k), k.state.own.backup_keep)
}

/// Whether a scheduled backup is due now.
pub fn due(k: &Kept, joined: bool, now_ms: i64) -> bool {
    let o = &k.state.own;
    let somewhere = o.backup_folder.is_some() || (joined && o.backup_to_connect);
    somewhere && schedule::due(every(k), o.backup_last, now_ms)
}

/// Notes how a backup went.
pub fn noted(k: &mut Kept, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            k.state.own.backup_last = now_ms;
            k.state.own.backup_problem = None;
        }
        Err(e) => k.state.own.backup_problem = Some(e.clone()),
    }
    let _ = k.save_state();
}

/// A picked folder's name from its address.
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// The Backups page (Plenty Core's), with the 8 MB note for Plenty Connect's copy.
pub fn backups_page(
    k: &Kept,
    password: bool,
    joined: bool,
    now_ms: i64,
) -> plenty_ui::settings::Page {
    let o = &k.state.own;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: o.backup_folder.as_deref().map(folder_name),
        every: o.backup_every.clone(),
        password,
        joined,
        to_connect: o.backup_to_connect,
        last: o.backup_last,
        now: now_ms,
        problem: o.backup_problem.clone(),
        keep: keep(k),
    });
    if joined {
        p.sections.push(plenty_ui::settings::make::section(
            None,
            vec![plenty_ui::settings::make::note(&w("rn_backup_8mb"))],
        ));
    }
    p
}

/// What's stored, for its dialog.
pub fn whats_stored(k: &Kept) -> String {
    let photos = std::fs::read_dir(k.photos())
        .map(|d| d.flatten().count())
        .unwrap_or(0);
    let bin = k.bin().map(|b| b.len()).unwrap_or(0);
    fill(
        "rn_whats_stored",
        &[
            &k.recipes.len().to_string(),
            &photos.to_string(),
            &k.books.len().to_string(),
            &k.plan.len().to_string(),
            &k.history.len().to_string(),
            &k.shop.len().to_string(),
            &bin.to_string(),
        ],
    )
}

/// Reset all settings: Recipes' own and the shared ones back to how they start (this phone's own kept).
pub fn reset_settings(k: &mut Kept) -> Result<(), Problem> {
    let ha_url = k
        .state
        .settings
        .get(SHOP)
        .and_then(|s| s.get("ha_url"))
        .cloned();
    k.state.settings = Map::new();
    if let Some(u) = ha_url {
        k.state.settings.insert(SHOP.into(), json!({"ha_url": u}));
    }
    let hide = k.state.shared.hide_screens;
    k.state.shared = plenty_ui::shared::Shared::default();
    k.state.shared.hide_screens = hide;
    k.save_state()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use recipes::recipe::{Book, Ingredient, PlanEntry, ShopItem};

    fn at() -> jiff::civil::DateTime {
        jiff::civil::date(2026, 12, 15).at(9, 30, 0, 0)
    }

    #[test]
    fn export_everything_then_choose_what_comes_back() {
        let (ad, bd) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let f = Fake::new(1_796_511_600_000, None);
        let mut a = Kept::open(ad.path()).unwrap();
        a.put_recipe(
            Recipe {
                id: "r1".into(),
                name: "Soup".into(),
                ingredients: vec![Ingredient::line("1 onion")],
                books: vec!["Nan".into()],
                ..Recipe::default()
            },
            1,
        )
        .unwrap();
        a.save_books(vec![Book::named("Nan")], 1).unwrap();
        let mut m = PlanEntry::new("m1", "2026-12-16", "dinner");
        m.recipe_id = "r1".into();
        a.save_plan(vec![m], 1).unwrap();
        a.save_shop(
            vec![ShopItem {
                id: "s1".into(),
                name: "Milk".into(),
                done: false,
                added: 1,
                rev: 0,
            }],
            1,
        )
        .unwrap();
        a.state
            .settings
            .insert(RECIPES.into(), json!({"sort": "az"}));
        a.state
            .settings
            .insert(SHOP.into(), json!({"ha_url": "http://ha.lan:8123"}));
        let (name, _, bytes) = export(&a, Ticks::ALL, Some(b"{}".to_vec()), at(), 1).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("ha.lan"));
        let held = holds(&bytes, Some(&name)).unwrap();
        assert!(
            held.recipes && held.books && held.plan && held.shop && held.settings && held.connect
        );
        let mut b = Kept::open(bd.path()).unwrap();
        let t = Ticks {
            shop: false,
            ..Ticks::ALL
        };
        let (got, opened) = bring_in(&mut b, &f, &bytes, Some(&name), t).unwrap();
        assert_eq!(got.recipes.len(), 1);
        assert!(opened.is_some());
        assert_eq!(b.recipes[0].name, "Soup");
        assert_eq!(b.books.len(), 1);
        assert_eq!(b.plan[0].recipe_id, b.recipes[0].id);
        assert!(b.shop.is_empty());
        assert_eq!(b.state.settings_of(RECIPES)["sort"], json!("az"));
        // data alone is the app's own zip, which 0.20.4 reads
        let (n2, mime, z) = export(&a, Ticks::from_list(&[true]), None, at(), 1).unwrap();
        assert!(n2.starts_with("plenty-recipes-") && mime == "application/zip");
        assert_eq!(imports::read(&z, Some(&n2)).unwrap().recipes.len(), 1);
        assert!(export(&a, Ticks::from_list(&[]), None, at(), 1).is_none());
        assert!(whats_stored(&a).contains('1'));
        reset_settings(&mut a).unwrap();
        assert_eq!(a.state.settings_of(RECIPES)["sort"], json!("recent"));
        assert_eq!(
            a.state.settings[SHOP]["ha_url"],
            json!("http://ha.lan:8123")
        );
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let (ad, bd) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let f = Fake::new(1_796_511_600_000, None);
        let mut a = Kept::open(ad.path()).unwrap();
        for (id, name) in [("r1", "Soup"), ("r2", "Stew")] {
            a.put_recipe(
                Recipe {
                    id: id.into(),
                    name: name.into(),
                    ingredients: vec![Ingredient::line("1 onion")],
                    ..Recipe::default()
                },
                1,
            )
            .unwrap();
        }
        let when = f.now() - 86_400_000;
        a.bin_recipe("r2", when).unwrap();
        let (name, bytes) = backup(&a, at(), 1).unwrap();

        let mut b = Kept::open(bd.path()).unwrap();
        bring_in(&mut b, &f, &bytes, Some(&name), Ticks::ALL).unwrap();
        assert_eq!(b.recipes.len(), 1);
        assert_eq!(b.recipes[0].name, "Soup");
        let bin = b.bin().unwrap();
        assert_eq!(bin.len(), 1);
        assert_eq!(bin[0].recipe.id, "r2");
        assert_eq!(bin[0].recipe.name, "Stew");
        assert_eq!(bin[0].deleted, when);

        // again: nothing more in the bin, and nothing from it comes back to life
        bring_in(&mut b, &f, &bytes, Some(&name), Ticks::ALL).unwrap();
        let bin = b.bin().unwrap();
        assert_eq!(bin.len(), 1);
        assert_eq!(bin[0].deleted, when);
        assert!(b.recipes.iter().all(|r| r.name == "Soup"));
    }
}
