//! One round with Plenty Connect (protocol v1, 0.20.4's `RecipesSync`): recipes come down before the plan (so a meal
//! finds its recipe), then changes to records that came from the server go back up (yours from another device, or
//! ones you can edit), then your own recipes and meals go up as this phone's records (`<device>.<id>`, only what
//! changed since last time, as 0.20.4's `ConnectPush`; a big delete waits an hour for a second look), then the
//! deletes still to tell. Photos go up once each and come down by the server's file hash. Each kind keeps its own
//! place (`recipes-v1`, `mealplan-v1`), so one turned off catches up when it's turned on again. The network is reached
//! only through [`Server`].

use std::collections::{BTreeMap, HashSet};

use base64::Engine as _;
use recipes::json::Obj;
use recipes::recipe::{PlanEntry, Recipe};
use recipes::sync::{self as rules, Change, People, RecipeDown, PLAN, RECIPES};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::keep::{Kept, Known};
use crate::phone::{Ids, Phone};
use crate::{count, fill, w};

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// A signed call.
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// Sends a file (`/api/v1/files`): its hash as the server names it.
    fn upload(&self, bytes: &[u8], mime: &str) -> Result<String, String>;
    /// Fetches a file.
    fn download(&self, path: &str) -> Result<Vec<u8>, String>;
    /// Your person id.
    fn person(&self) -> Option<String>;
    /// This device's id: its first 12 characters and a dot name this phone's own records.
    fn device(&self) -> Option<String>;
    /// The household's people: (person id, name).
    fn people(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

/// The most pages one pull takes.
pub const MAX_PAGES: usize = 50;
/// Changes in one send.
pub const BATCH: usize = 500;
/// A delete this big waits for a second look: more than half of what was sent, and more than this many.
pub const SMALL_DELETE: usize = 20;
/// How long a held big delete waits.
pub const CONFIRM_MS: i64 = 60 * 60 * 1000;

/// This phone's prefix for its own records: the device id's first 12 characters and a dot.
pub fn prefix_of(device: &str) -> String {
    format!("{}.", device.chars().take(12).collect::<String>())
}

fn hash_of(data: &Obj) -> String {
    let h = Sha256::digest(Value::Object(data.clone()).to_string().as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(h)
}

/// What a refusal says, in words (0.20.4's `refusedWords`).
pub fn refused_words(code: &str) -> String {
    match code {
        "too-big" => w("rc_sync_too_big"),
        "full" => w("rc_sync_full"),
        "private-only" => w("rc_sync_private_only"),
        "taken" => w("rc_sync_taken"),
        _ => w("rc_sync_refused"),
    }
}

struct Round<'a> {
    server: &'a dyn Server,
    me: String,
    prefix: String,
    names: Vec<(String, String)>,
    problems: Vec<String>,
    now: i64,
}

/// The photo's file on the server (sent once), or None.
fn photo_up(k: &mut Kept, server: &dyn Server, name: &str) -> Option<String> {
    if name.is_empty() {
        return None;
    }
    if let Some((_, h)) = k.state.connect_hashes.iter().find(|(n, _)| n == name) {
        return Some(h.clone());
    }
    let bytes = std::fs::read(k.photo_file(name)?).ok()?;
    let h = server.upload(&bytes, "image/jpeg").ok()?;
    k.state.connect_hashes.push((name.to_string(), h.clone()));
    Some(h)
}

/// A photo the server has, here: the file already fetched, or fetched now under a new name.
fn photo_down(k: &mut Kept, phone: &dyn Phone, server: &dyn Server, hash: &str) -> Option<String> {
    if let Some((n, _)) = k
        .state
        .connect_hashes
        .iter()
        .find(|(n, h)| h == hash && k.photo_file(n).is_some())
    {
        return Some(n.clone());
    }
    let bytes = server.download(&format!("/api/v1/files/{hash}")).ok()?;
    if bytes.is_empty() || bytes.len() as u64 > recipes::devices::MAX_PHOTO {
        return None;
    }
    let name = Ids::of(phone).photo();
    std::fs::write(k.photos().join(&name), &bytes).ok()?;
    k.state
        .connect_hashes
        .push((name.clone(), hash.to_string()));
    Some(name)
}

fn results(answer: &Value) -> Vec<Value> {
    answer
        .get("results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn note_refusal(r: &mut Round<'_>, result: &Value, name: &str) {
    let code = result.get("error").and_then(Value::as_str).unwrap_or("");
    let words = result
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| refused_words(code));
    r.problems.push(if name.is_empty() {
        words
    } else {
        fill("rc_sync_named", &[name, &words])
    });
}

fn pull(
    k: &mut Kept,
    phone: &dyn Phone,
    r: &mut Round<'_>,
    collection: &str,
) -> Result<(), String> {
    for _ in 0..MAX_PAGES {
        let since = if collection == RECIPES {
            k.state.own.since_recipes
        } else {
            k.state.own.since_plan
        };
        let answer = r.server.call(
            "GET",
            &format!("/api/v1/sync?c={collection}&since={since}&limit=500"),
            None,
        )?;
        for ch in answer
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let Some(id) = ch.get("id").and_then(Value::as_str) else {
                continue;
            };
            if id.starts_with(&r.prefix) {
                continue;
            }
            let change = Change {
                id: id.to_string(),
                rev: ch.get("rev").and_then(Value::as_i64).unwrap_or(0),
                owner: ch
                    .get("owner")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                share: ch
                    .get("share")
                    .and_then(Value::as_str)
                    .unwrap_or("private")
                    .to_string(),
                deleted: ch.get("deleted").and_then(Value::as_bool) == Some(true),
                data: ch.get("data").and_then(Value::as_object).cloned(),
            };
            if collection == RECIPES {
                recipe_down(k, phone, r, &change)?;
            } else {
                meal_down(k, r, &change)?;
            }
        }
        let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
        if collection == RECIPES {
            k.state.own.since_recipes = until;
        } else {
            k.state.own.since_plan = until;
        }
        let more = answer.get("more").and_then(Value::as_bool) == Some(true) && until > since;
        if !more {
            break;
        }
    }
    Ok(())
}

fn recipe_down(
    k: &mut Kept,
    phone: &dyn Phone,
    r: &mut Round<'_>,
    change: &Change,
) -> Result<(), String> {
    let local = rules::local_id(&change.id);
    let known = k.recipe(&local).cloned();
    let who = People {
        me: &r.me,
        names: &r.names,
    };
    match rules::recipe_down(
        change,
        known.as_ref(),
        &who,
        &w("rc_household"),
        &w("rc_someone"),
    ) {
        RecipeDown::Keep => {}
        RecipeDown::Forget(id) => k.forget_recipe(&id).map_err(|p| p.0)?,
        RecipeDown::Save {
            recipe,
            photo_hash,
            book_shares,
        } => {
            let mut recipe = *recipe;
            if let Some(h) = photo_hash {
                if let Some(name) = photo_down(k, phone, r.server, &h) {
                    recipe.photo = name;
                }
            }
            if !book_shares.is_empty() {
                let mut shelf = k.books.clone();
                if recipes::books::learn_shares(&mut shelf, &book_shares) {
                    k.save_books(shelf, r.now).map_err(|p| p.0)?;
                }
            }
            k.put_recipe(recipe, r.now).map_err(|p| p.0)?;
        }
    }
    Ok(())
}

fn meal_down(k: &mut Kept, r: &mut Round<'_>, change: &Change) -> Result<(), String> {
    let ids: HashSet<String> = k.recipes.iter().map(|x| x.id.clone()).collect();
    if let Some(plan) = rules::plan_down(&k.plan, change, &r.me, &r.names, &r.prefix, &|id| {
        ids.contains(id)
    }) {
        k.save_plan(plan, r.now).map_err(|p| p.0)?;
    }
    Ok(())
}

/// Sends changes one batch at a time; gives back each change's result.
fn send(server: &dyn Server, changes: &[Value]) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for batch in changes.chunks(BATCH) {
        let answer = server.call(
            "POST",
            "/api/v1/sync",
            Some(&json!({"lastWins": true, "changes": batch})),
        )?;
        let got = results(&answer);
        for i in 0..batch.len() {
            out.push(got.get(i).cloned().unwrap_or(Value::Null));
        }
    }
    Ok(out)
}

fn ok_rev(result: &Value) -> Option<i64> {
    (result.get("ok").and_then(Value::as_bool) == Some(true))
        .then(|| result.get("rev").and_then(Value::as_i64).unwrap_or(0))
}

/// Changes made here to recipes that came from the server.
fn push_edits(k: &mut Kept, r: &mut Round<'_>) -> Result<(), String> {
    let shelf = k.books.clone();
    let edits: Vec<Recipe> = k
        .recipes
        .iter()
        .filter(|x| rules::edit_goes_up(x))
        .cloned()
        .collect();
    let mut changes = Vec::new();
    for x in &edits {
        let photo = photo_up(k, r.server, &x.photo);
        let mut c = json!({
            "c": RECIPES, "id": x.remote, "base": x.rev, "deleted": false,
            "data": rules::recipe_data(x, photo.as_deref(), &shelf),
        });
        if x.is_mine() {
            if let Some(m) = c.as_object_mut() {
                m.insert("share".into(), json!(rules::share_of(x, &shelf)));
            }
        }
        changes.push(c);
    }
    for (x, result) in edits.iter().zip(send(r.server, &changes)?) {
        match ok_rev(&result) {
            Some(rev) => {
                let mut y = x.clone();
                y.rev = rev;
                y.dirty = false;
                k.put_recipe(y, r.now).map_err(|p| p.0)?;
            }
            None => note_refusal(r, &result, &x.name),
        }
    }
    Ok(())
}

/// Meals that came from the server and were moved here.
fn push_meal_edits(k: &mut Kept, r: &mut Round<'_>) -> Result<(), String> {
    let edits: Vec<_> = k
        .plan
        .iter()
        .filter(|e| !e.remote.is_empty() && e.dirty)
        .cloned()
        .collect();
    let changes: Vec<Value> = edits
        .iter()
        .map(|e| {
            let rec = k.recipe(&e.recipe_id);
            json!({"c": PLAN, "id": e.remote, "base": e.rev, "deleted": false,
                   "data": rules::plan_data(e, rec, &r.prefix)})
        })
        .collect();
    let mut plan = k.plan.clone();
    for (e, result) in edits.iter().zip(send(r.server, &changes)?) {
        match ok_rev(&result) {
            Some(rev) => {
                if let Some(p) = plan.iter_mut().find(|p| p.id == e.id) {
                    p.rev = rev;
                    p.dirty = false;
                }
            }
            None => note_refusal(r, &result, &recipes::plan::meal_name(e, &k.recipes)),
        }
    }
    k.save_plan(plan, r.now).map_err(|p| p.0)
}

/// This phone's own records in `collection` (0.20.4's `ConnectPush`): only what changed is sent, on top of the
/// server's revision; one the server has newer is sent again on top of it (this phone's wins); records gone from
/// here are deleted there (a big delete waits an hour for a second look).
fn push_own(
    k: &mut Kept,
    r: &mut Round<'_>,
    collection: &str,
    records: Vec<(String, Obj, String, String)>,
) -> Result<(), String> {
    let mut state: BTreeMap<String, Known> = k
        .state
        .own
        .sent
        .get(collection)
        .cloned()
        .unwrap_or_default();
    let mut changes = Vec::new();
    let mut meta: Vec<(String, String, String, bool, String)> = Vec::new();
    let present: HashSet<String> = records
        .iter()
        .map(|(id, ..)| format!("{}{}", r.prefix, id.chars().take(110).collect::<String>()))
        .collect();
    for (local, data, share, name) in records {
        let id = format!(
            "{}{}",
            r.prefix,
            local.chars().take(110).collect::<String>()
        );
        let hash = hash_of(&data);
        let known = state.get(&id);
        if known.is_none_or(|kn| kn.hash != hash || kn.share != share) {
            changes.push(
                json!({"c": collection, "id": id, "base": known.map_or(0, |kn| kn.rev),
                                "share": share, "deleted": false, "data": data}),
            );
            meta.push((id, hash, share, false, name));
        }
    }
    let gone: Vec<String> = state
        .keys()
        .filter(|id| id.starts_with(&r.prefix) && !present.contains(*id))
        .cloned()
        .collect();
    let known_n = state.keys().filter(|id| id.starts_with(&r.prefix)).count();
    let big = gone.len() > SMALL_DELETE && gone.len() * 2 > known_n;
    let held = k.state.own.held.get(collection).copied();
    if !big || held.is_some_and(|h| r.now - h >= CONFIRM_MS) {
        k.state.own.held.remove(collection);
        for id in gone {
            let rev = state.get(&id).map_or(0, |kn| kn.rev);
            changes.push(json!({"c": collection, "id": id, "base": rev, "deleted": true}));
            meta.push((id, String::new(), String::new(), true, String::new()));
        }
    } else if held.is_none() {
        k.state.own.held.insert(collection.to_string(), r.now);
    }
    let answers = send(r.server, &changes)?;
    let mut retry = Vec::new();
    let mut retry_meta = Vec::new();
    for ((c, m), result) in changes.iter().zip(meta.iter()).zip(answers) {
        if let Some(rev) = ok_rev(&result) {
            if m.3 {
                state.remove(&m.0);
            } else {
                state.insert(
                    m.0.clone(),
                    Known {
                        rev,
                        hash: m.1.clone(),
                        share: m.2.clone(),
                    },
                );
            }
        } else if result.get("conflict").and_then(Value::as_bool) == Some(true) {
            let current = result.get("current");
            let rev = current
                .and_then(|c| c.get("rev"))
                .and_then(Value::as_i64)
                .unwrap_or(0);
            let gone_there =
                current.is_none_or(|c| c.get("deleted").and_then(Value::as_bool) == Some(true));
            if m.3 && gone_there {
                state.remove(&m.0);
            } else {
                let mut again = c.clone();
                if let Some(o) = again.as_object_mut() {
                    o.insert("base".into(), json!(rev));
                }
                retry.push(again);
                retry_meta.push(m.clone());
            }
        } else if !result.is_null() {
            note_refusal(r, &result, &m.4);
        }
    }
    for (m, result) in retry_meta.iter().zip(send(r.server, &retry)?) {
        if let Some(rev) = ok_rev(&result) {
            if m.3 {
                state.remove(&m.0);
            } else {
                state.insert(
                    m.0.clone(),
                    Known {
                        rev,
                        hash: m.1.clone(),
                        share: m.2.clone(),
                    },
                );
            }
        } else if !result.is_null() {
            note_refusal(r, &result, &m.4);
        }
    }
    k.state.own.sent.insert(collection.to_string(), state);
    Ok(())
}

fn own_recipes(k: &mut Kept, r: &mut Round<'_>) -> Vec<(String, Obj, String, String)> {
    let shelf = k.books.clone();
    let mine: Vec<Recipe> = k
        .recipes
        .iter()
        .filter(|x| rules::goes_up(x))
        .cloned()
        .collect();
    let mut out = Vec::new();
    for x in mine {
        let photo = photo_up(k, r.server, &x.photo);
        out.push((
            x.id.clone(),
            rules::recipe_data(&x, photo.as_deref(), &shelf),
            rules::share_of(&x, &shelf),
            x.name.clone(),
        ));
    }
    out
}

fn own_meals(k: &Kept, r: &Round<'_>) -> Vec<(String, Obj, String, String)> {
    let shared = recipes::json::flag(
        &k.state.settings_of(recipes::settings::RECIPES),
        "family_plan",
    );
    let share = if shared { "household" } else { "private" };
    k.plan
        .iter()
        .filter(|e| e.from.is_empty())
        .map(|e| {
            let rec = k.recipe(&e.recipe_id);
            (
                e.id.clone(),
                rules::plan_data(e, rec, &r.prefix),
                share.to_string(),
                recipes::plan::meal_name(e, &k.recipes),
            )
        })
        .collect()
}

fn push_deletes(k: &mut Kept, r: &mut Round<'_>, kinds: &[&str]) -> Result<(), String> {
    let waiting: Vec<(String, String)> = k
        .state
        .deletes
        .iter()
        .filter(|(c, _)| kinds.contains(&c.as_str()))
        .cloned()
        .collect();
    let changes: Vec<Value> = waiting
        .iter()
        .map(|(c, id)| Value::Object(rules::delete_change(c, id)))
        .collect();
    let answers = send(r.server, &changes)?;
    for (d, result) in waiting.iter().zip(answers) {
        // sent (or refused for good): it doesn't wait any more; one the server never answered stays
        if !result.is_null() {
            k.state.deletes.retain(|x| x != d);
        }
    }
    Ok(())
}

fn round_inner(k: &mut Kept, phone: &dyn Phone, r: &mut Round<'_>) -> Result<(), String> {
    let recipes_on = k.state.own.send_recipes;
    let plan_on = k.state.own.send_plan;
    if recipes_on {
        pull(k, phone, r, RECIPES)?;
    }
    if plan_on {
        pull(k, phone, r, PLAN)?;
        if k.plan.iter().any(|e| !e.was.is_empty()) {
            let plan = k
                .plan
                .iter()
                .cloned()
                .map(|mut e| {
                    e.was.clear();
                    e
                })
                .collect();
            k.save_plan(plan, r.now).map_err(|p| p.0)?;
        }
    }
    if recipes_on {
        push_edits(k, r)?;
        let own = own_recipes(k, r);
        push_own(k, r, RECIPES, own)?;
    }
    if plan_on {
        push_meal_edits(k, r)?;
        let own = own_meals(k, r);
        push_own(k, r, PLAN, own)?;
    }
    let mut kinds = Vec::new();
    if recipes_on {
        kinds.push(RECIPES);
    }
    if plan_on {
        kinds.push(PLAN);
    }
    push_deletes(k, r, &kinds)
}

/// One whole round. Returns a problem the server gave, in words (the rest still went); an error when the round
/// couldn't run.
pub fn round(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
) -> Result<Option<String>, String> {
    let (Some(me), Some(device)) = (server.person(), server.device()) else {
        return Ok(None);
    };
    let mut r = Round {
        server,
        me,
        prefix: prefix_of(&device),
        names: server.people(),
        problems: Vec::new(),
        now: phone.now(),
    };
    let result = round_inner(k, phone, &mut r);
    let _ = k.save_state();
    phone.log(&format!(
        "sync: {}",
        if result.is_ok() { "done" } else { "stopped" }
    ));
    result?;
    k.state.own.last_sync = phone.now();
    let _ = k.save_state();
    crate::act::refreshed(phone);
    Ok(match r.problems.len() {
        0 => None,
        1 => r.problems.pop(),
        n => r.problems.first().map(|p| {
            format!(
                "{p} {}",
                count("rc_sync_more", i64::try_from(n - 1).unwrap_or(1))
            )
        }),
    })
}

/// Your own recipes and meals back after a reinstall or on a new phone (Plenty Core 0.32.0's restore, which
/// `plenty_sync::Engine::sync_restoring` runs before a sync; Recipes keeps its own round, so it hands the client
/// this). Each of yours from an old install (or of this install's own name but missing here) is made again here
/// under its own id, then moved on the server onto this install's name. Photos come down after, by their hash.
pub struct Restore<'a> {
    k: std::sync::Mutex<&'a mut Kept>,
    prefix: String,
    now: i64,
    photos: std::sync::Mutex<Vec<(String, String)>>,
}

impl<'a> Restore<'a> {
    /// The restore for what's kept here; `prefix` is this install's (the client's `prefix()`).
    pub fn new(k: &'a mut Kept, prefix: &str, now: i64) -> Restore<'a> {
        Restore {
            k: std::sync::Mutex::new(k),
            prefix: prefix.to_string(),
            now,
            photos: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, &'a mut Kept> {
        self.k.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The local id a record takes here: after this install's prefix, or after an old install's 12 characters and dot.
    fn local_of(&self, id: &str) -> Option<String> {
        match id.strip_prefix(&self.prefix) {
            Some(l) => Some(l.to_string()),
            None => id.get(13..).map(str::to_string),
        }
        .filter(|l| !l.is_empty())
    }

    /// After the restore: the photos of the recipes taken back, fetched from the server.
    pub fn photos(self, phone: &dyn Phone, server: &dyn Server) {
        let photos = self.photos.lock().map(|p| p.clone()).unwrap_or_default();
        let k = self.k.into_inner().unwrap_or_else(|e| e.into_inner());
        for (id, hash) in photos {
            let Some(mut r) = k.recipe(&id).cloned() else {
                continue;
            };
            if let Some(name) = photo_down(k, phone, server, &hash) {
                r.photo = name;
                let _ = k.put_recipe(r, phone.now());
            }
        }
        let _ = k.save_state();
    }
}

impl plenty_model::source::RestoreApp for Restore<'_> {
    fn restore_collections(&self) -> Vec<String> {
        vec![RECIPES.to_string(), PLAN.to_string()]
    }

    fn is_here(&self, record: &plenty_model::record::Record, local_id: &str) -> bool {
        let k = self.kept();
        if record.c == PLAN {
            k.plan.iter().any(|e| e.id == local_id)
        } else {
            k.recipe(local_id).is_some()
        }
    }

    fn restore(&self, record: &plenty_model::record::Record) -> Option<String> {
        let local = self.local_of(&record.id)?;
        let data = record.data.as_object()?.clone();
        let mut guard = self.kept();
        let k: &mut Kept = &mut guard;
        if record.c == PLAN {
            let day = recipes::json::text(&data, "day");
            if day.is_empty() {
                return None;
            }
            let mut e = PlanEntry::new(
                &local,
                &day,
                &recipes::json::text_or(&data, "slot", recipes::recipe::slot::DINNER),
            );
            let reference = recipes::json::text(&data, "recipe");
            if let Some(mine) = reference.strip_prefix(&self.prefix) {
                if k.recipe(mine).is_some() {
                    e.recipe_id = mine.to_string();
                }
            }
            e.text = recipes::json::text(&data, "text");
            e.serves = recipes::json::int(&data, "serves");
            let mut plan: Vec<PlanEntry> = k
                .plan
                .iter()
                .filter(|x| x.id != local && x.remote != record.id)
                .cloned()
                .collect();
            plan.push(e);
            k.save_plan(plan, self.now).ok()?;
            return Some(local);
        }
        let change = Change {
            id: record.id.clone(),
            rev: record.rev,
            owner: record.owner.clone(),
            share: record.share.clone(),
            deleted: false,
            data: Some(data),
        };
        let who = People {
            me: &record.owner,
            names: &[],
        };
        let RecipeDown::Save {
            recipe,
            photo_hash,
            book_shares,
        } = rules::recipe_down(&change, None, &who, &w("rc_household"), &w("rc_someone"))
        else {
            return None;
        };
        // a copy that came down from the old install goes: this one is yours again, under its own id
        let copies: Vec<String> = k
            .recipes
            .iter()
            .filter(|x| x.remote == record.id)
            .map(|x| x.id.clone())
            .collect();
        for id in copies {
            let _ = k.forget_recipe(&id);
        }
        let mut r = *recipe;
        r.id = local.clone();
        r.remote = String::new();
        r.rev = 0;
        r.dirty = false;
        r.view_only = false;
        if !book_shares.is_empty() {
            let mut shelf = k.books.clone();
            if recipes::books::learn_shares(&mut shelf, &book_shares) {
                let _ = k.save_books(shelf, self.now);
            }
        }
        k.put_recipe(r, self.now).ok()?;
        if let (Some(h), Ok(mut p)) = (photo_hash, self.photos.lock()) {
            p.push((local.clone(), h));
        }
        Some(local)
    }

    fn moved(&self, collection: &str, id: &str, rev: i64) {
        let mut k = self.kept();
        // sent again on top of the server's revision at the next round ("" hash), so what's here wins
        k.state
            .own
            .sent
            .entry(collection.to_string())
            .or_default()
            .insert(
                id.to_string(),
                Known {
                    rev,
                    hash: String::new(),
                    share: String::new(),
                },
            );
        let _ = k.save_state();
    }

    fn discard(&self, record: &plenty_model::record::Record, local_id: &str) {
        let mut guard = self.kept();
        let k: &mut Kept = &mut guard;
        if record.c == PLAN {
            let plan: Vec<PlanEntry> = k
                .plan
                .iter()
                .filter(|e| e.id != local_id)
                .cloned()
                .collect();
            let _ = k.save_plan(plan, self.now);
        } else {
            let _ = k.forget_recipe(local_id);
            if let Ok(mut p) = self.photos.lock() {
                p.retain(|(id, _)| id != local_id);
            }
        }
    }
}

/// Left the server: what came from it goes, what's yours stays (0.20.4's `forget`).
pub fn left(k: &mut Kept, phone: &dyn Phone) {
    let now = phone.now();
    let mut list = k.recipes.clone();
    let mut plan = k.plan.clone();
    let gone = rules::forget(&mut list, &mut plan);
    for id in &gone {
        let _ = k.forget_recipe(id);
    }
    for x in list.into_iter().filter(|x| !gone.contains(&x.id)) {
        if k.recipe(&x.id) != Some(&x) {
            let _ = k.put_recipe(x, now);
        }
    }
    let _ = k.save_plan(plan, now);
    let o = &mut k.state.own;
    o.since_recipes = 0;
    o.since_plan = 0;
    o.last_sync = 0;
    o.last_problem = None;
    o.sent.clear();
    o.held.clear();
    k.state.connect_hashes.clear();
    k.state.deletes.clear();
    let _ = k.save_state();
    crate::act::refreshed(phone);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use recipes::recipe::{Ingredient, PlanEntry};
    use std::cell::RefCell;

    struct FakeServer {
        posted: RefCell<Vec<Value>>,
        uploads: RefCell<usize>,
    }

    impl Server for FakeServer {
        fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "POST" {
                let b = body.cloned().unwrap_or_default();
                let n = b["changes"].as_array().map_or(0, Vec::len);
                self.posted.borrow_mut().push(b);
                return Ok(json!({"results": vec![json!({"ok": true, "rev": 3}); n]}));
            }
            if path.contains("c=recipes") {
                return Ok(json!({"changes": [
                    {"id": "other0000000.r9", "rev": 5, "owner": "p2", "share": "household",
                     "data": {"name": "Nan's scones", "ingredients": ["2 cups flour"], "steps": ["Bake."], "photoFile": "abc"}}
                ], "until": 7, "more": false}));
            }
            Ok(json!({"changes": [
                {"id": "other0000000.m1", "rev": 2, "owner": "p2", "share": "household",
                 "data": {"day": "2026-12-16", "slot": "dinner", "text": "Nan's scones", "recipe": "other0000000.r9"}}
            ], "until": 4, "more": false}))
        }
        fn upload(&self, _bytes: &[u8], _m: &str) -> Result<String, String> {
            *self.uploads.borrow_mut() += 1;
            Ok("h1".into())
        }
        fn download(&self, _p: &str) -> Result<Vec<u8>, String> {
            Ok(vec![0xFF, 0xD8, 0xFF, 1, 2, 3])
        }
        fn person(&self) -> Option<String> {
            Some("p1".into())
        }
        fn device(&self) -> Option<String> {
            Some("devabcdefghij999".into())
        }
        fn people(&self) -> Vec<(String, String)> {
            vec![("p2".into(), "Emily".into())]
        }
    }

    #[test]
    fn your_own_come_back_under_this_install_and_go_up_again() {
        use plenty_model::record::Record;
        use plenty_model::source::RestoreApp;
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let rec = |c: &str, id: &str, data: Value| -> Record {
            serde_json::from_value(json!({"c": c, "id": id, "rev": 4, "owner": "p1", "share": "private", "data": data}))
                .unwrap()
        };
        let soup = rec(
            RECIPES,
            "dev_old00000.r1",
            json!({"name": "Soup", "ingredients": ["1 onion"], "steps": ["Simmer."], "photoFile": "h9"}),
        );
        let meal = rec(
            PLAN,
            "dev_old00000.m1",
            json!({"day": "2026-12-18", "slot": "dinner", "text": "", "recipe": "devabcdefghi.r1"}),
        );
        {
            let r = Restore::new(&mut k, "devabcdefghi.", 5);
            assert_eq!(r.restore_collections(), vec!["recipes", "mealplan"]);
            assert_eq!(r.restore(&soup).as_deref(), Some("r1"));
            assert!(r.is_here(&soup, "r1"));
            assert_eq!(r.restore(&meal).as_deref(), Some("m1"));
            r.moved(RECIPES, "devabcdefghi.r1", 7);
            let gone = rec(RECIPES, "dev_old00000.r2", json!({"name": "Gone"}));
            assert_eq!(r.restore(&gone).as_deref(), Some("r2"));
            r.discard(&gone, "r2");
            assert!(!r.is_here(&gone, "r2"));
        }
        let soup = k.recipe("r1").unwrap();
        assert!(soup.remote.is_empty() && soup.is_mine() && rules::goes_up(soup));
        assert_eq!(
            k.plan.iter().find(|e| e.id == "m1").unwrap().recipe_id,
            "r1"
        );
        assert!(k.plan.iter().all(|e| e.from.is_empty()));
        assert_eq!(k.state.own.sent[RECIPES]["devabcdefghi.r1"].rev, 7);
    }

    #[test]
    fn yours_go_up_and_the_household_comes_down() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        std::fs::write(k.photos().join("p1.jpg"), [0xFF, 0xD8, 0xFF, 9]).unwrap();
        let r = Recipe {
            id: "r1".into(),
            name: "Soup".into(),
            photo: "p1.jpg".into(),
            place: "account".into(),
            ingredients: vec![Ingredient::line("1 onion")],
            ..Recipe::default()
        };
        k.put_recipe(r, 1).unwrap();
        let mut m = PlanEntry::new("m9", "2026-12-15", "dinner");
        m.recipe_id = "r1".into();
        k.save_plan(vec![m], 1).unwrap();
        let s = FakeServer {
            posted: RefCell::new(Vec::new()),
            uploads: RefCell::new(0),
        };
        assert_eq!(round(&mut k, &f, &s).unwrap(), None);
        assert_eq!(*s.uploads.borrow(), 1);
        let posted = s.posted.borrow();
        let ids: Vec<String> = posted
            .iter()
            .flat_map(|b| b["changes"].as_array().unwrap().clone())
            .map(|c| c["id"].as_str().unwrap().to_string())
            .collect();
        assert!(ids.contains(&"devabcdefghi.r1".to_string()), "{ids:?}");
        assert!(ids.contains(&"devabcdefghi.m9".to_string()));
        drop(posted);
        let theirs = k.recipe(&rules::local_id("other0000000.r9")).unwrap();
        assert_eq!(theirs.owner, "Emily");
        assert!(!theirs.photo.is_empty());
        assert!(k
            .plan
            .iter()
            .any(|e| e.remote == "other0000000.m1" && e.recipe_id == theirs.id));
        assert_eq!((k.state.own.since_recipes, k.state.own.since_plan), (7, 4));
        // a second round sends nothing new of yours
        let before = s.posted.borrow().len();
        round(&mut k, &f, &s).unwrap();
        let after: usize = s.posted.borrow()[before..]
            .iter()
            .map(|b| b["changes"].as_array().map_or(0, Vec::len))
            .sum();
        assert_eq!(after, 0);
        // deleting yours sends the delete
        k.bin_recipe("r1", 2).unwrap();
        let before = s.posted.borrow().len();
        round(&mut k, &f, &s).unwrap();
        assert!(s.posted.borrow()[before..].iter().any(|b| b["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "devabcdefghi.r1" && c["deleted"] == true)));
        left(&mut k, &f);
        assert!(k.recipes.iter().all(|x| x.remote.is_empty()));
        assert!(k.state.own.sent.is_empty());
    }
}
