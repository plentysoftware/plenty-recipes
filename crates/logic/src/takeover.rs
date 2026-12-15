//! The takeover of 0.20.4 (handover §9), run once on the Rust app's first start: its recipes (every field), the bin
//! (keeping each recipe's own deleted date for the 30 days), books, the plan, cooking history, the own shopping list,
//! photos and scanned pages (linked into `photos/` under the same names, so nothing re-uploads or doubles), a kept
//! scan, the sync bookkeeping (Plenty Connect's photo hashes, other-device sync's, deletes still to send), running
//! timers (so one running during the update still rings), and the three settings files (Amounts' move to Convert
//! amounts included). The old files are only read, never changed or deleted. Plenty Core's shared takeover (Plenty
//! Connect, pairing, folder sync, backups, App lock) runs beside this; the Home Assistant token stays in the Keystore.

use std::fs;
use std::path::Path;

use plenty_store::takeover::read_prefs;
use recipes::recipe::is_safe_name;
use recipes::settings::{self, FormatUnits};
use recipes::takeover::{self as old, paths, Counts, Scan};
use serde_json::{Map, Value};

use crate::keep::{coll, Kept, Problem};
use crate::phone::{Ids, Phone};

/// What the takeover found (counts only), and what it asks of Format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The counts.
    pub counts: Counts,
    /// Photos and pages linked in.
    pub photos: usize,
    /// What Amounts' move asks of Format.
    pub format: FormatUnits,
}

fn prefs(dir: &Path, name: &str) -> Option<Map<String, Value>> {
    fs::read_to_string(dir.join("shared_prefs").join(format!("{name}.xml")))
        .ok()
        .and_then(|x| read_prefs(&x).ok())
        .map(|m| m.into_iter().map(|(k, v)| (k, v.plain())).collect())
}

/// Links a photo in (the same file, no copy), or copies it when a link isn't possible.
fn bring_photo(from: &Path, to: &Path) -> bool {
    if to.exists() {
        return true;
    }
    fs::hard_link(from, to).is_ok() || fs::copy(from, to).is_ok()
}

/// Runs the takeover once, if 0.20.4 left anything. Safe to call on every start. `region_metric` and
/// `format_chosen` are Format's (for Amounts' move).
pub fn run(
    k: Kept,
    phone: &dyn Phone,
    region_metric: bool,
    format_chosen: bool,
) -> Result<(Kept, Report), Problem> {
    let mut k = k;
    let mut report = Report {
        counts: Counts::default(),
        photos: 0,
        format: FormatUnits::Leave,
    };
    if k.state.took_over {
        return Ok((k, report));
    }
    let now = phone.now();
    let ids = Ids::of(phone);
    let mut new_id = || ids.next();
    let Some(app) = phone.app_dir() else {
        k.state.took_over = true;
        k.save_state()?;
        return Ok((k, report));
    };
    let files = app.join("files");
    let read = |p: &str| fs::read_to_string(files.join(p)).ok();
    // recipes and the bin
    for (folder, binned) in [(paths::RECIPES, false), (paths::BIN, true)] {
        let Ok(list) = fs::read_dir(files.join(folder)) else {
            continue;
        };
        for e in list.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let Ok(text) = fs::read_to_string(&path) else {
                report.counts.unreadable += 1;
                continue;
            };
            if binned {
                match old::binned(&text, &stem) {
                    Some(b) => {
                        k.take_in(
                            coll::RECIPE,
                            &b.recipe.id.clone(),
                            b.recipe.to_json(),
                            Some(b.deleted),
                        )?;
                        report.counts.binned += 1;
                    }
                    None => report.counts.unreadable += 1,
                }
            } else {
                match old::recipe(&text, &stem, now) {
                    Some(r) => {
                        k.take_in(coll::RECIPE, &r.id.clone(), r.to_json(), None)?;
                        report.counts.recipes += 1;
                    }
                    None => report.counts.unreadable += 1,
                }
            }
        }
    }
    if let Some(t) = read(paths::BOOKS) {
        for b in old::books(&t) {
            k.take_in(coll::BOOK, &b.name.clone(), b.to_json(), None)?;
            report.counts.books += 1;
        }
    }
    if let Some(t) = read(paths::PLAN) {
        for e in old::plan(&t, &mut new_id) {
            k.take_in(coll::MEAL, &e.id.clone(), e.to_json(), None)?;
            report.counts.meals += 1;
        }
    }
    if let Some(t) = read(paths::HISTORY) {
        for c in old::history(&t, &mut new_id) {
            k.take_in(coll::COOKED, &c.id.clone(), c.to_json(), None)?;
            report.counts.cooked += 1;
        }
    }
    if let Some(t) = read(paths::SHOPPING) {
        for i in recipes::shopping::read_here(&t) {
            k.take_in(coll::SHOP, &i.id.clone(), i.to_json(), None)?;
            report.counts.shopping += 1;
        }
    }
    // photos and scanned pages, under their own names
    if let Ok(list) = fs::read_dir(files.join(paths::PHOTOS)) {
        let to = k.photos();
        for e in list.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if is_safe_name(&name) && e.path().is_file() && bring_photo(&e.path(), &to.join(&name))
            {
                report.photos += 1;
            }
        }
    }
    // a kept scan, and the photos of its pages still waiting to be read
    if let Some(scan) = read(paths::SCAN).and_then(|t| Scan::from_json(&t)) {
        if !scan.is_empty() {
            report.counts.scan = true;
            k.state.scan = Some(scan);
        }
    }
    // sync bookkeeping
    k.state.connect_hashes = read(paths::CONNECT_HASHES)
        .map(|t| old::photo_map(&t))
        .unwrap_or_default();
    k.state.device_hashes = read(paths::DEVICE_HASHES)
        .map(|t| old::photo_map(&t))
        .unwrap_or_default();
    k.state.deletes = read(paths::DELETES)
        .map(|t| recipes::sync::read_deletes(&t))
        .unwrap_or_default();
    // settings, and running timers
    let mut all = Map::new();
    for file in [settings::RECIPES, settings::SHOP, settings::TIMERS] {
        let Some(mut p) = prefs(&app, file) else {
            continue;
        };
        if file == settings::RECIPES {
            report.format = settings::move_units(&mut p, region_metric, format_chosen);
        }
        for key in settings::phone_only(file) {
            if *key == "ha_token" {
                p.remove(*key);
            }
        }
        all.insert(file.to_string(), Value::Object(p));
    }
    k.state.settings = all;
    if let Some(list) = prefs(&app, "plenty_recipes_timers")
        .and_then(|p| p.get("list").and_then(Value::as_str).map(str::to_string))
    {
        k.state.timers = recipes::timers::read_list(&list);
        report.counts.timers = k.state.timers.len();
    }
    // the shared settings (look, region, screenshots, the bin) and App lock, as Plenty Core reads them for every app
    if let Some(main) = prefs(&app, plenty_store::takeover::MAIN_PREFS).filter(|m| !m.is_empty()) {
        k.state.shared = plenty_ui::shared::Shared::from_prefs(&main);
        k.state.lock = plenty_ui::lock::Lock::from_prefs(&main);
    }
    // Plenty Connect's bookkeeping: where each pull got to, and what this phone sent as its own (so nothing doubles)
    if let Some(pull) = prefs(&app, "plenty_connect_pull") {
        let at = |key: &str| pull.get(key).and_then(Value::as_i64).unwrap_or(0);
        k.state.own.since_recipes = at(recipes::sync::PULL_RECIPES);
        k.state.own.since_plan = at(recipes::sync::PULL_PLAN);
    }
    for c in [recipes::sync::RECIPES, recipes::sync::PLAN] {
        if let Some(v) = read(&format!("plenty_connect/{c}.json"))
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        {
            k.state
                .own
                .sent
                .insert(c.to_string(), crate::keep::known_of(&v));
        }
        if let Some(h) =
            read(&format!("plenty_connect/{c}.held")).and_then(|t| t.trim().parse::<i64>().ok())
        {
            k.state.own.held.insert(c.to_string(), h);
        }
    }
    // 0.20.4 was used here: first open is done
    k.state.welcomed = report.counts.recipes > 0
        || report.counts.binned > 0
        || !k.state.settings.is_empty()
        || files.join(paths::BOOKS).exists();
    k.state.took_over = true;
    k.state.took_over_at = now;
    k.save_state()?;
    phone.log(&format!(
        "takeover: {} recipes, {} in the bin, {} meals, {} photos, {} unreadable",
        report.counts.recipes,
        report.counts.binned,
        report.counts.meals,
        report.photos,
        report.counts.unreadable
    ));
    Ok((k.reload()?, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    const DATA: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../recipes/testdata/takeover-0.20.4"
    );

    fn copy(name: &str, to: &Path) {
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(format!("{DATA}/{name}"), to).unwrap();
    }

    #[test]
    fn everything_0_20_4_kept_comes_across() {
        let app = tempfile::tempdir().unwrap();
        let f = app.path().join("files");
        copy(
            "recipe-7d2c.json",
            &f.join("Recipes/recipes/7d2c1e4a-1b2c-4d3e-8f90-0a1b2c3d4e5f.json"),
        );
        fs::write(f.join("Recipes/recipes/broken.json"), "{not json").unwrap();
        copy("bin-old.json", &f.join("Recipes/bin/old1.json"));
        copy("books.json", &f.join("Recipes/books.json"));
        copy("plan.json", &f.join("Recipes/plan.json"));
        copy("history.json", &f.join("Recipes/history.json"));
        copy("shopping_here.json", &f.join("shopping_here.json"));
        copy("session.json", &f.join("scan/session.json"));
        copy(
            "recipes_photo_hashes.json",
            &f.join("recipes_photo_hashes.json"),
        );
        fs::write(f.join("recipes_remote_deletes.txt"), "recipes dev_x.gone\n").unwrap();
        fs::create_dir_all(f.join("Recipes/photos")).unwrap();
        fs::write(f.join("Recipes/photos/3f9c2a1b-7d4.jpg"), b"jpeg").unwrap();
        fs::write(f.join("Recipes/photos/a1b2c3d4-e5f.jpg"), b"page").unwrap();
        copy(
            "plenty_recipes.xml",
            &app.path().join("shared_prefs/plenty_recipes.xml"),
        );
        let timers = fs::read_to_string(format!("{DATA}/timers.json")).unwrap();
        let xml = format!(
            "<?xml version='1.0' encoding='utf-8' standalone='yes' ?>\n<map>\n    <string name=\"list\">{}</string>\n</map>\n",
            timers.trim().replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
        );
        fs::write(
            app.path().join("shared_prefs/plenty_recipes_timers.xml"),
            xml,
        )
        .unwrap();
        let phone = Fake::new(1_765_500_000_000, Some(app.path().to_path_buf()));
        let k = Kept::open(&phone.data_dir().unwrap()).unwrap();
        let (k, report) = run(k, &phone, true, false).unwrap();
        assert_eq!(report.counts.recipes, 1);
        assert_eq!(report.counts.unreadable, 1);
        assert_eq!(report.counts.binned, 1);
        assert_eq!(
            (
                report.counts.books,
                report.counts.meals,
                report.counts.cooked,
                report.counts.shopping
            ),
            (2, 3, 2, 2)
        );
        assert!(report.counts.scan);
        assert_eq!(report.counts.timers, 1);
        assert_eq!(report.photos, 2);
        assert_eq!(report.format, FormatUnits::Leave);
        let r = k.recipe("7d2c1e4a-1b2c-4d3e-8f90-0a1b2c3d4e5f").unwrap();
        assert_eq!(r.rev, 12);
        assert_eq!(r.to_json()["aFutureField"], "kept");
        assert!(k.photo_file(&r.photo).is_some());
        assert_eq!(k.bin().unwrap()[0].deleted, 1_765_200_000_000);
        assert_eq!(k.books.len(), 2);
        assert_eq!(k.plan.len(), 3);
        assert_eq!(k.history[0].id, "c2");
        assert_eq!(k.shop.len(), 2);
        assert_eq!(k.state.connect_hashes.len(), 1);
        assert_eq!(
            k.state.deletes,
            vec![("recipes".to_string(), "dev_x.gone".to_string())]
        );
        assert!(k.state.timers[0].running);
        let s = k.state.settings_of(settings::RECIPES);
        assert_eq!(
            (
                s["sort"].as_str(),
                s["convert"].as_bool(),
                s["family_plan"].as_bool()
            ),
            (Some("cooked"), Some(true), Some(false))
        );
        assert_eq!(s["default_serves"], 6);
        // the old files are untouched, and a second start takes nothing over again
        assert!(f
            .join("Recipes/recipes/7d2c1e4a-1b2c-4d3e-8f90-0a1b2c3d4e5f.json")
            .exists());
        assert_eq!(
            fs::read(f.join("Recipes/photos/3f9c2a1b-7d4.jpg")).unwrap(),
            b"jpeg"
        );
        let (k, again) = run(k, &phone, true, false).unwrap();
        assert_eq!(again.counts, Counts::default());
        assert_eq!(k.recipes.len(), 1);
    }

    #[test]
    fn a_fresh_install_has_nothing_to_take_over() {
        let app = tempfile::tempdir().unwrap();
        let phone = Fake::new(5, Some(app.path().to_path_buf()));
        let k = Kept::open(&phone.data_dir().unwrap()).unwrap();
        let (k, report) = run(k, &phone, true, false).unwrap();
        assert_eq!(report.counts, Counts::default());
        assert!(k.state.took_over);
    }
}
