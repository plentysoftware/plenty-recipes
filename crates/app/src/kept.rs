//! What's kept, once for the whole process: the screens, the timers' rings and buttons, the scan's long job, the
//! widget, files handed in and the background jobs all share one copy behind a lock, so a change in one is never
//! lost to another. A hook that changes something asks the open screen (if any) to show it again.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use plenty_sync::Client;
use recipes::settings::FormatUnits;
use recipes_logic::connect::{self, Server};
use recipes_logic::keep::Kept;
use recipes_logic::phone::Phone;
use serde_json::Value;

static KEPT: OnceLock<Arc<Mutex<Kept>>> = OnceLock::new();

/// Where it's kept: `files/rust` (beside 0.20.4's `files/Recipes`, which stays untouched), or a folder of its own on
/// a computer.
fn dir_of(files: Option<&Path>) -> PathBuf {
    match files {
        Some(f) => f.join("rust"),
        None => std::env::temp_dir().join("plenty-recipes-computer"),
    }
}

/// The process's copy of what's kept, opened (and taken over from 0.20.4) the first time.
pub fn kept(files: Option<&Path>, phone: &dyn Phone) -> Arc<Mutex<Kept>> {
    KEPT.get_or_init(|| {
        let dir = dir_of(files);
        let k = match Kept::open(&dir) {
            Ok(k) => k,
            Err(_) => {
                // a store that can't be opened (a full phone): a fresh one beside it, the old one left alone
                match Kept::open(&dir.with_extension("spare")) {
                    Ok(k) => k,
                    Err(_) => {
                        phone.log("kept: nothing could be opened");
                        std::process::abort();
                    }
                }
            }
        };
        let country = phone.country();
        let metric = !["US", "LR", "MM"].contains(&country.as_str());
        let k = match recipes_logic::takeover::run(k, phone, metric, false) {
            Ok((mut k, report)) => {
                let units = match report.format {
                    FormatUnits::Metric => Some(("metric", "c")),
                    FormatUnits::Imperial => Some(("imperial", "f")),
                    FormatUnits::Leave => None,
                };
                if let Some((u, t)) = units {
                    use plenty_ui::settings::Value as V;
                    k.state
                        .shared
                        .set("plenty_region_units", &V::Text(u.into()));
                    if k.state.shared.region.temperature.is_empty() {
                        k.state
                            .shared
                            .set("plenty_format_temperature", &V::Text(t.into()));
                    }
                    let _ = k.save_state();
                }
                k
            }
            Err(p) => {
                phone.log(&format!("takeover: stopped ({} words)", p.0.len()));
                match Kept::open(&dir) {
                    Ok(k) => k,
                    Err(_) => std::process::abort(),
                }
            }
        };
        privacy_start(&dir, &k);
        Arc::new(Mutex::new(k))
    })
    .clone()
}

static SENT: OnceLock<PathBuf> = OnceLock::new();

/// The privacy round's Going online pieces, set once the switches are read (and again whenever one changes):
/// offline mode and the proxy for outside fetches (a recipe's web page, Home Assistant), and every outside address
/// reached noted for What this app sent (`sent.json` beside what's kept; nothing personal, only hosts and times).
fn privacy_start(dir: &Path, k: &Kept) {
    let path = dir.join("sent.json");
    let _ = SENT.set(path.clone());
    privacy_changed(k);
    plenty_sync::outside::set_recorder(Some(Box::new(move |address: &str| {
        let _ = plenty_privacy::sent::record_in(&path, address, crate::now_ms());
    })));
}

/// Offline mode and the proxy as the switches now say.
pub fn privacy_changed(k: &Kept) {
    let s = &k.state.shared;
    let _ = plenty_sync::outside::set(s.offline, &s.proxy);
}

/// What this app sent, the most recent first (for Privacy and security).
pub fn sent_lines() -> Vec<plenty_ui::privacy::SentLine> {
    let Some(path) = SENT.get() else {
        return Vec::new();
    };
    let mut log = plenty_privacy::sent::SentLog::load(path);
    log.forget_old(crate::now_ms());
    log.summary()
        .into_iter()
        .map(|s| plenty_ui::privacy::SentLine {
            host: s.host,
            times: s.times,
            last: s.last,
        })
        .collect()
}

/// Clears What this app sent.
pub fn clear_sent() {
    if let Some(path) = SENT.get() {
        let mut log = plenty_privacy::sent::SentLog::load(path);
        log.clear();
        let _ = log.save(path);
    }
}

/// Locks it (a lock poisoned by a crash elsewhere is still used: what's in it is whole).
pub fn lock(k: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static HOOKED: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// The open screen's way of showing what a hook changed (set by `run`).
pub fn on_hooked(f: Box<dyn Fn()>) {
    HOOKED.with(|h| *h.borrow_mut() = Some(f));
}

/// Something changed away from the screen: show it again, if the app is open.
pub fn refresh_ui() {
    let _ = slint::invoke_from_event_loop(|| {
        HOOKED.with(|h| {
            if let Some(f) = h.borrow().as_ref() {
                f();
            }
        });
    });
}

/// A phone for work away from the screen that needs only the time (leaving the server).
pub struct Quiet {
    /// The phone's zone.
    pub zone: String,
    /// Now (ms).
    pub now: i64,
}

impl Phone for Quiet {
    fn now(&self) -> i64 {
        self.now
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> Vec<u8> {
        self.now.to_le_bytes().to_vec()
    }
    fn app_dir(&self) -> Option<PathBuf> {
        None
    }
}

/// plenty-sync's client as a round's server.
pub struct ClientServer<'a>(pub &'a Client);

impl Server for ClientServer<'_> {
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        self.0.call(method, path, body).map_err(|e| e.message)
    }
    fn upload(&self, bytes: &[u8], mime: &str) -> Result<String, String> {
        let v = self
            .0
            .upload("/api/v1/files", bytes, mime)
            .map_err(|e| e.message)?;
        v.get("hash")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "no hash".to_string())
    }
    fn download(&self, path: &str) -> Result<Vec<u8>, String> {
        self.0.download(path).map_err(|e| e.message)
    }
    fn person(&self) -> Option<String> {
        self.0.person_id()
    }
    fn device(&self) -> Option<String> {
        self.0.device_id()
    }
    fn people(&self) -> Vec<(String, String)> {
        self.0.people()
    }
}

/// Recipes' settings as the settings copy on Plenty Connect sees them.
struct SettingsCopy(Arc<Mutex<Kept>>);

impl plenty_sync::settings_copy::SettingsFile for SettingsCopy {
    fn settings_json(&self) -> Value {
        recipes_logic::data::settings_json(&lock(&self.0))
    }
    fn take_copy(&self, settings: &Value) {
        let mut t = lock(&self.0);
        recipes_logic::data::take_settings(&mut t, settings);
    }
}

/// One whole sync with Plenty Connect: the round, then the settings copy. Returns the problem in words, if any.
pub fn sync(phone: &dyn Phone, client: &Client, k: &Arc<Mutex<Kept>>) -> Option<String> {
    if !client.is_joined() {
        return None;
    }
    let result = {
        let mut t = lock(k);
        // your own things back after a reinstall or on a new phone, before anything is sent (Plenty Core 0.32.0)
        if let Some(prefix) = client.prefix() {
            let restore = connect::Restore::new(&mut t, &prefix, phone.now());
            match client.restore(&restore) {
                Ok(got) if got.restored > 0 || got.failed > 0 => phone.log(&format!(
                    "restore: {} back, {} not",
                    got.restored, got.failed
                )),
                Ok(_) => {}
                Err(e) => phone.log(&format!("restore: stopped ({})", e.message)),
            }
            restore.photos(phone, &ClientServer(client));
        }
        connect::round(&mut t, phone, &ClientServer(client))
    };
    if result.is_ok() && lock(k).state.own.send_settings {
        let copy = SettingsCopy(k.clone());
        let _ = client.settings_copy(&copy);
    }
    let mut t = lock(k);
    let problem = result.unwrap_or_else(Some);
    t.state.own.last_problem = problem.clone();
    let _ = t.save_state();
    problem
}
