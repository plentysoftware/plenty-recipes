//! Sync with another device and through a folder (0.20.4's `RecipesPhoneSync`), through Plenty Core's runner
//! (`plenty_sync::phone::runner`): collection `recipes` holds your recipes and books (`book.<name>`), `mealplan` your
//! meals and the own shopping list, each under the same id on every device, in the engine's record shapes, so a
//! Kotlin 0.20.4 phone and this one pair both ways. Photos travel as files by SHA-256; one still on its way is named
//! `h_<hash>.jpg` until it comes. A kind Plenty Connect already keeps in step isn't sent this way too.

use std::io::Read;
use std::sync::{Mutex, MutexGuard};

use base64::Engine as _;
use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use recipes::devices as rules;
use recipes::sync::{PLAN, RECIPES};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::keep::Kept;
use crate::phone::{Ids, Phone};

/// The app's key, as other devices know it.
pub const APP: &str = "recipes";
/// The background job that syncs with your other devices and the folder.
pub const JOB: &str = crate::phone::jobs::OTHER;

/// A photo's SHA-256, as other devices name it (base64url, no padding).
pub fn photo_hash(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(bytes))
}

/// Recipes' records for the runner.
pub struct RecipesRecords<'a> {
    kept: &'a Mutex<Kept>,
    now: i64,
    seed: Vec<u8>,
    /// Plenty Connect keeps recipes, and the plan, in step already.
    connect: (bool, bool),
    changed: Mutex<bool>,
}

impl<'a> RecipesRecords<'a> {
    /// Recipes' records now. `connect`: whether Plenty Connect already keeps (recipes, the plan) in step.
    pub fn new(
        kept: &'a Mutex<Kept>,
        phone: &dyn Phone,
        connect: (bool, bool),
    ) -> RecipesRecords<'a> {
        let mut seed = phone.seed();
        seed.extend_from_slice(&phone.now().to_le_bytes());
        RecipesRecords {
            kept,
            now: phone.now(),
            seed,
            connect,
            changed: Mutex::new(false),
        }
    }

    fn t(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Whether anything changed here.
    pub fn did_change(&self) -> bool {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// A photo's hash and size, worked out once and remembered (0.20.4's `PhotoHashes`).
fn hash_of_photo(k: &mut Kept, name: &str) -> Option<(String, u64)> {
    if name.is_empty() {
        return None;
    }
    if let Some(h) = rules::hash_in_name(name) {
        let size = k
            .photo_file(name)
            .and_then(|p| std::fs::metadata(p).ok())
            .map_or(0, |m| m.len());
        return Some((h.to_string(), size));
    }
    let path = k.photo_file(name)?;
    let bytes = std::fs::read(path).ok()?;
    let size = bytes.len() as u64;
    if let Some((_, h)) = k.state.device_hashes.iter().find(|(n, _)| n == name) {
        return Some((h.clone(), size));
    }
    let h = photo_hash(&bytes);
    k.state.device_hashes.push((name.to_string(), h.clone()));
    Some((h, size))
}

impl SyncStore for RecipesRecords<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        let mut t = self.t();
        let mut out = Vec::new();
        match collection {
            RECIPES => {
                let list = t.recipes.clone();
                for r in &list {
                    let photo = hash_of_photo(&mut t, &r.photo);
                    out.push((
                        r.id.clone(),
                        rules::recipe_record(r, photo.as_ref().map(|(h, s)| (h.as_str(), *s))),
                    ));
                }
                let _ = t.save_state();
                for b in &t.books {
                    out.push((
                        format!("{}{}", rules::BOOK_ID, b.name),
                        rules::book_record(b),
                    ));
                }
            }
            PLAN => {
                for e in &t.plan {
                    out.push((e.id.clone(), rules::meal_record(e)));
                }
                for i in &t.shop {
                    out.push((i.id.clone(), rules::shop_record(i)));
                }
            }
            _ => {}
        }
        Ok(out)
    }

    fn include(&self, _collection: &str, local: &str, data: &Map<String, Value>) -> bool {
        let t = self.t();
        match rules::kind_of(data).as_str() {
            rules::BOOK | rules::SHOP => true,
            rules::MEAL => t
                .plan
                .iter()
                .find(|e| e.id == local)
                .is_some_and(|e| rules::meal_syncs(e, self.connect.1)),
            _ => t
                .recipe(local)
                .is_some_and(|r| rules::recipe_syncs(r, self.connect.0)),
        }
    }

    fn shared_id_of(&self, _c: &str, local: &str, _data: &Map<String, Value>) -> Option<String> {
        Some(local.to_string())
    }

    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let now = self.now;
        let mut seed = self.seed.clone();
        seed.extend_from_slice(local.unwrap_or("").as_bytes());
        seed.extend_from_slice(Value::Object(data.clone()).to_string().as_bytes());
        let ids = Ids::new(seed);
        let mut new_id = || ids.next();
        let mut t = self.t();
        let kind = rules::kind_of(data);
        let written = match (collection, kind.as_str()) {
            (RECIPES, rules::BOOK) => {
                let Some(b) = rules::book_from(data) else {
                    return Ok(None);
                };
                let id = format!("{}{}", rules::BOOK_ID, b.name);
                let mut shelf = t.books.clone();
                shelf.retain(|x| x.name != b.name);
                shelf.push(b);
                t.save_books(shelf, now).map_err(|p| p.0)?;
                Some(id)
            }
            (RECIPES, _) => {
                let here = local.and_then(|l| t.recipe(l)).cloned();
                let name_of = |h: &str| {
                    t.state
                        .device_hashes
                        .iter()
                        .find(|(n, x)| x == h && t.photo_file(n).is_some())
                        .map(|(n, _)| n.clone())
                        .unwrap_or_else(|| rules::arriving_name(h))
                };
                let Some(r) = rules::recipe_from(local, data, here.as_ref(), &name_of, &mut new_id)
                else {
                    return Ok(None);
                };
                let id = r.id.clone();
                t.put_recipe(r, now).map_err(|p| p.0)?;
                Some(id)
            }
            (PLAN, rules::MEAL) => {
                let ids_here: Vec<String> = t.recipes.iter().map(|r| r.id.clone()).collect();
                let Some(e) = rules::meal_from(
                    local,
                    data,
                    &t.plan,
                    &|r| ids_here.iter().any(|x| x == r),
                    &mut new_id,
                ) else {
                    return Ok(local.map(str::to_string));
                };
                let id = e.id.clone();
                let mut plan = t.plan.clone();
                plan.retain(|x| x.id != e.id);
                plan.push(e);
                t.save_plan(plan, now).map_err(|p| p.0)?;
                Some(id)
            }
            (PLAN, rules::SHOP) => {
                let Some(i) = rules::shop_from(local, data, &t.shop, now, &mut new_id) else {
                    return Ok(local.map(str::to_string));
                };
                let id = i.id.clone();
                let mut list = t.shop.clone();
                list.retain(|x| x.id != i.id);
                list.push(i);
                t.save_shop(list, now).map_err(|p| p.0)?;
                Some(id)
            }
            _ => None,
        };
        if written.is_some() {
            self.mark();
        }
        Ok(written)
    }

    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        let now = self.now;
        let mut t = self.t();
        match collection {
            RECIPES => {
                if let Some(name) = local.strip_prefix(rules::BOOK_ID) {
                    let mut shelf = t.books.clone();
                    let mut list = t.recipes.clone();
                    let touched = recipes::books::delete(&mut shelf, &mut list, name);
                    t.save_books(shelf, now).map_err(|p| p.0)?;
                    for r in list.into_iter().filter(|r| touched.contains(&r.id)) {
                        t.put_recipe(r, now).map_err(|p| p.0)?;
                    }
                } else if t.recipe(local).is_some() {
                    t.bin_recipe(local, now).map_err(|p| p.0)?;
                } else {
                    return Ok(());
                }
            }
            PLAN => {
                if t.shop.iter().any(|i| i.id == local) {
                    let list = t.shop.iter().filter(|i| i.id != local).cloned().collect();
                    t.save_shop(list, now).map_err(|p| p.0)?;
                } else if t.plan.iter().any(|e| e.id == local) {
                    let plan = t.plan.iter().filter(|e| e.id != local).cloned().collect();
                    t.save_plan(plan, now).map_err(|p| p.0)?;
                } else {
                    return Ok(());
                }
            }
            _ => return Ok(()),
        }
        self.mark();
        Ok(())
    }

    fn files(&self, _collection: &str, data: &Map<String, Value>) -> Vec<FileRef> {
        let Some(hash) = data
            .get("photoHash")
            .and_then(Value::as_str)
            .filter(|h| rules::is_hash(h))
        else {
            return Vec::new();
        };
        vec![FileRef {
            hash: hash.to_string(),
            size: data.get("photoSize").and_then(Value::as_i64).unwrap_or(-1),
            name: "image/jpeg".into(),
        }]
    }

    fn open_file(&self, _collection: &str, file: &FileRef) -> Option<Box<dyn Read>> {
        let t = self.t();
        let name = t
            .state
            .device_hashes
            .iter()
            .find(|(n, h)| *h == file.hash && t.photo_file(n).is_some())
            .map(|(n, _)| n.clone())
            .or_else(|| {
                let n = rules::arriving_name(&file.hash);
                t.photo_file(&n).map(|_| n)
            })?;
        let f = std::fs::File::open(t.photo_file(&name)?).ok()?;
        Some(Box::new(f))
    }

    /// A photo came whole (its hash checked): kept under the name its recipes give it.
    fn save_file(&self, _collection: &str, file: &FileRef, path: &std::path::Path) -> bool {
        if !rules::is_hash(&file.hash) {
            return false;
        }
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        if bytes.is_empty() || bytes.len() as u64 > rules::MAX_PHOTO {
            return false;
        }
        // only pictures
        if plenty_ui::picture::decode(
            &bytes,
            &plenty_ui::picture::Read {
                max_side: 64,
                upright: false,
            },
        )
        .is_err()
        {
            return false;
        }
        let t = self.t();
        let dest = t.photos().join(rules::arriving_name(&file.hash));
        let ok = std::fs::write(&dest, &bytes).is_ok();
        if ok {
            self.mark();
        }
        ok
    }
}

/// Recipes' side of one sync with your other devices and the folder (Plenty Core's runner), away from the screen.
#[allow(clippy::too_many_arguments)]
pub fn run<'f>(
    phone: &dyn Phone,
    kept: &Mutex<Kept>,
    keep: &plenty_sync::phone::keep::Keep,
    nearby: &dyn plenty_sync::phone::runner::Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn plenty_sync::phone::folder::Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    joined: bool,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let now = phone.now();
    let connect = {
        let t = kept.lock().unwrap_or_else(|e| e.into_inner());
        (
            joined && t.state.own.send_recipes,
            joined && t.state.own.send_plan,
        )
    };
    let store = RecipesRecords::new(kept, phone, connect);
    let app = App {
        app: APP,
        name,
        collections: vec![RECIPES.to_string(), PLAN.to_string()],
        store: &store,
        phone: true,
        folder: true,
        files: true,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(now))
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    if ran.changed > 0 || store.did_change() {
        crate::act::refreshed(phone);
        if joined {
            phone.run_job(crate::phone::jobs::SYNC, true);
        }
    }
    phone.log(&format!("other sync: {} changed", ran.changed));
    ran
}

/// The next background round, at the next whole interval on the clock (so paired devices meet), if anything is
/// set up.
pub fn schedule(phone: &dyn Phone, keep: &plenty_sync::phone::keep::Keep, minutes: i64) {
    if keep.is_set_up(phone.now()) {
        let ms = plenty_sync::phone::runner::delay_to_slot(phone.now(), minutes.max(15));
        phone.run_later(JOB, ms / 1000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use recipes::recipe::{Book, Ingredient, PlanEntry, Recipe, ShopItem};

    #[test]
    fn records_photos_and_deletes_go_to_the_other_device() {
        let (ad, bd) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let f = Fake::new(1_796_511_600_000, None);
        let mut a = Kept::open(ad.path()).unwrap();
        // a real (tiny) picture, so the other device keeps it
        let png = plenty_ui::picture::Picture::from_argb(2, 2, vec![0xFF80_8080; 4])
            .unwrap()
            .to_jpeg(80)
            .unwrap();
        std::fs::write(a.photos().join("abc.jpg"), &png).unwrap();
        a.put_recipe(
            Recipe {
                id: "r1".into(),
                name: "Soup".into(),
                photo: "abc.jpg".into(),
                place: "account".into(),
                ingredients: vec![Ingredient::line("1 onion")],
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
        let a = Mutex::new(a);
        let b = Mutex::new(Kept::open(bd.path()).unwrap());
        let ra = RecipesRecords::new(&a, &f, (false, false));
        let rb = RecipesRecords::new(&b, &f, (false, false));
        for c in [RECIPES, PLAN] {
            for (id, data) in ra.records(c).unwrap() {
                assert!(ra.include(c, &id, &data));
                assert_eq!(
                    rb.write(c, None, &data).unwrap().as_deref(),
                    Some(id.as_str())
                );
                for file in ra.files(c, &data) {
                    let mut bytes = Vec::new();
                    ra.open_file(c, &file)
                        .unwrap()
                        .read_to_end(&mut bytes)
                        .unwrap();
                    let tmp = bd.path().join("part");
                    std::fs::write(&tmp, &bytes).unwrap();
                    assert!(rb.save_file(c, &file, &tmp));
                }
            }
        }
        {
            let t = b.lock().unwrap();
            let r = t.recipe("r1").unwrap();
            assert!(r.photo.starts_with("h_"));
            assert!(t.photo_file(&r.photo).is_some());
            assert_eq!(t.books.len(), 1);
            assert_eq!(t.plan[0].recipe_id, "r1");
            assert_eq!(t.shop[0].name, "Milk");
        }
        rb.delete(RECIPES, "r1").unwrap();
        rb.delete(PLAN, "s1").unwrap();
        let t = b.lock().unwrap();
        assert!(t.recipes.is_empty() && t.shop.is_empty());
        assert_eq!(t.bin().unwrap().len(), 1);
    }
}
