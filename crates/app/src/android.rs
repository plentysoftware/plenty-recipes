//! On Android: the app's start, the shell's hooks (timers ringing and their buttons, the Today widget, background
//! jobs, the family door, the scan's long job) and the phone's side of [`recipes_logic::phone::Phone`] and
//! [`crate::AppPhone`], all through Plenty Core's shell.

use std::net::IpAddr;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};
use recipes_logic::phone::{jobs, Notice, Phone};

use crate::kept;
use crate::{Picked, RecipesWindow};

/// The most read from one file picked (imports: 200 MB at most).
const MAX_FILE: u64 = 200 * 1024 * 1024;
/// The most an asset may be (the text reader's models are 2.5 MB and 9.7 MB).
const MAX_ASSET: usize = 32 * 1024 * 1024;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();
/// The scan's long job is reading.
static SCANNING: AtomicBool = AtomicBool::new(false);
/// Which reading is the current one: Stop, then Carry on, starts a new one while the old finishes its page; the old
/// then leaves without touching the new one's notification or flag (two at once closed the app on the Pixel).
static SCAN_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Held by the reading thread: a new one waits for the old to finish its page.
static SCAN_ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Where 0.20.4 sealed the Home Assistant token (Plenty Core's secret store reads the same format).
const HA_TOKEN: plenty_shell::secret::Sealed<'static> = plenty_shell::secret::Sealed {
    file: recipes_logic::HA_TOKEN.0,
    alias: recipes_logic::HA_TOKEN.1,
    pref: recipes_logic::HA_TOKEN.2,
};

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.4 made (`plenty-connect-recipes`), the same install and phone group, so a joined phone stays joined.
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            if let Some(dir) = files.parent() {
                let left = plenty_store::takeover::read_left(dir, &["plenty_connect"]);
                if let Some(old) = left.prefs.get("plenty_connect") {
                    let old: std::collections::BTreeMap<String, serde_json::Value> =
                        old.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(recipes_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: recipes_logic::APP.into(),
                version: recipes_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The shell's phone, as Recipes' screens and hooks ask of it.
struct Android<'a>(&'a ShellPhone);
use Android as Hook;

/// 0.20.4's channels, with their ids kept: Running timers, Timers going off, Reading scanned pages.
fn channels(p: &ShellPhone) {
    use plenty_shell::notify::{make_channel, Channel, Importance};
    let _ = make_channel(
        p,
        &Channel {
            sound: false,
            vibrate: false,
            ..Channel::new(
                recipes_logic::timers::CHANNEL_RUNNING,
                &recipes_logic::w("rc_channel_timers"),
                Importance::Low,
            )
        },
    );
    let _ = make_channel(
        p,
        &Channel::ringing(
            recipes_logic::timers::CHANNEL_RINGING,
            &recipes_logic::w("rc_channel_ringing"),
        ),
    );
    let _ = make_channel(
        p,
        &Channel {
            sound: false,
            vibrate: false,
            ..Channel::new(
                recipes_logic::scan::CHANNEL,
                &recipes_logic::w("rc_channel_scan"),
                Importance::Low,
            )
        },
    );
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        now()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> Vec<u8> {
        let mut b = [0u8; 16];
        let _ = getrandom_fill(&mut b);
        b.to_vec()
    }
    fn app_dir(&self) -> Option<PathBuf> {
        self.0.files().and_then(|f| f.parent().map(PathBuf::from))
    }
    fn data_dir(&self) -> Option<PathBuf> {
        self.0.files().map(|f| f.join("rust"))
    }
    fn widgets_changed(&self) {
        let _ = plenty_shell::background::schedule(
            self.0,
            jobs::WIDGETS,
            plenty_shell::background::When::Once(0),
            false,
        );
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(0),
            network,
        );
    }
    fn run_later(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(0)),
            false,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                job == jobs::SYNC,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn show(&self, n: &Notice) {
        channels(self.0);
        let note = plenty_shell::notify::Notice {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            actions: n.actions.clone(),
            ongoing: n.ongoing,
            clock: n.clock,
            open: n.open.clone(),
            silent: n.silent,
            ..plenty_shell::notify::Notice::default()
        };
        let _ = plenty_shell::notify::show_notice(self.0, &note);
    }
    fn hide(&self, id: i32) {
        let _ = plenty_shell::notify::cancel(self.0, id);
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn plan_rings(&self, rings: &[plenty_shell::alarm::Ring]) {
        let _ = plenty_shell::alarm::plan(self.0, rings);
    }
    fn stop_ringing(&self) {
        let _ = plenty_shell::ring::stop(self.0);
    }
    fn beep_sound(&self) -> String {
        plenty_shell::phone::package(self.0)
            .map(|p| format!("android.resource://{p}/raw/rc_beep"))
            .unwrap_or_default()
    }
    fn set_shortcuts(&self, list: &[plenty_shell::shortcut::Shortcut]) {
        let _ = plenty_shell::shortcut::set(self.0, list);
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

/// Random bytes from the system (for new ids).
fn getrandom_fill(b: &mut [u8]) -> std::io::Result<()> {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")?.read_exact(b)
}

fn backup_into(
    p: &ShellPhone,
    tree: &str,
    bytes: &[u8],
    name: &str,
    local: &str,
    keep: usize,
) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let password = plenty_shell::secret::backup_password(p);
    plenty_backup::schedule::run(
        bytes,
        "recipes",
        name,
        local,
        password.as_deref(),
        keep,
        |n| folder.write(None, n),
        || {
            folder
                .list(None)
                .map(|l| l.into_iter().map(|f| f.name).collect())
        },
        |n| folder.remove(None, n),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

/// A picked file, read with the limit.
fn read_picked(p: &ShellPhone, address: &str) -> Option<Picked> {
    let bytes = plenty_shell::files::read(p, address).ok()?;
    if bytes.len() as u64 > MAX_FILE {
        return None;
    }
    let name = plenty_shell::files::display_name(p, address)
        .unwrap_or_else(|| plenty_shell::inbound::name_from_address(address));
    Some(Picked {
        bytes,
        mime: String::new(),
        name,
    })
}

fn write_shared(p: &ShellPhone, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = plenty_shell::files::shared_file(p, name)
        .ok_or_else(|| recipes_logic::w("plenty_move_failed"))?;
    std::fs::write(&path, bytes).map_err(|_| recipes_logic::w("plenty_move_failed"))?;
    Ok(path)
}

/// The network for recipe links: Plenty Core's `fetch_hop` (never following a redirect) and the system's look-up.
struct WebNet;

impl recipes_logic::web::Net for WebNet {
    fn hop(
        &self,
        url: &str,
        max_bytes: u64,
        accept: &str,
        plain_host: Option<&str>,
    ) -> Result<recipes_logic::web::Hop, String> {
        let limits = plenty_sync::http::FetchLimits {
            connect: std::time::Duration::from_secs(8),
            total: std::time::Duration::from_secs(30),
            max_bytes,
        };
        let headers = [
            ("User-Agent", recipes_logic::web::USER_AGENT),
            ("Accept", accept),
        ];
        match plenty_sync::http::fetch_hop(url, limits, &headers, plain_host)
            .map_err(|e| e.to_string())?
        {
            plenty_sync::http::Hop::Redirect(to) => Ok(recipes_logic::web::Hop::Redirect(to)),
            plenty_sync::http::Hop::Page { body, content_type } => {
                Ok(recipes_logic::web::Hop::Page(body, content_type))
            }
        }
    }
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
        plenty_sync::net::system_resolve(host)
    }
}

/// Home Assistant straight from the app: one request, no redirects, the token in its header.
struct HaNet(plenty_sync::http::UreqHttp);

impl recipes_logic::shop::HaNet for HaNet {
    fn call(
        &self,
        url: &str,
        token: &str,
        call: &recipes::shopping::HaCall,
    ) -> Result<(u16, String), String> {
        use plenty_sync::http::{Body, Http, Request};
        let body = call
            .body
            .as_ref()
            .map(|b| b.to_string())
            .unwrap_or_default();
        let r = self
            .0
            .send(
                Request {
                    method: call.method,
                    url: format!("{url}{}", call.path),
                    headers: vec![
                        ("Authorization", format!("Bearer {token}")),
                        ("Content-Type", "application/json".to_string()),
                    ],
                    body: Body::Bytes(body.as_bytes()),
                    connect_timeout: std::time::Duration::from_secs(10),
                },
                None,
            )
            .map_err(|e| e.to_string())?;
        if r.body.len() > 4 * 1024 * 1024 {
            return Err("Home Assistant sent too much back.".into());
        }
        Ok((r.status, String::from_utf8_lossy(&r.body).to_string()))
    }
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
        plenty_sync::net::system_resolve(host)
    }
}

/// The text reader (Plenty Core's `plenty-ocr`, its models from the APK) and Android's `PdfRenderer`.
struct ScanReader<'a> {
    reader: plenty_ocr::TextReader,
    phone: &'a ShellPhone,
}

impl recipes_logic::scan::Reader for ScanReader<'_> {
    fn read(&self, rgba: &[u8], width: u32, height: u32) -> Result<String, String> {
        self.reader
            .read_rgba(rgba, width, height, plenty_ocr::Layout::Blocks)
            .map_err(|_| recipes_logic::w("rc_reader_failed"))
    }
    fn pdf_page(&self, pdf: &str, index: usize, width: u32) -> Option<(u32, u32, Vec<u8>)> {
        let p = plenty_shell::pdf::page(self.phone, pdf, index, width).ok()?;
        let rgba = p
            .pixels
            .iter()
            .flat_map(|px| {
                let [_, r, g, b] = px.to_be_bytes();
                [r, g, b, 255]
            })
            .collect();
        Some((p.width, p.height, rgba))
    }
}

fn text_reader(p: &ShellPhone) -> Option<plenty_ocr::TextReader> {
    let d = plenty_shell::files::asset(p, plenty_ocr::DETECTION.name, MAX_ASSET).ok()?;
    let r = plenty_shell::files::asset(p, plenty_ocr::RECOGNITION.name, MAX_ASSET).ok()?;
    plenty_ocr::TextReader::new(d, r).ok()
}

/// The scan's long job: page after page on its own thread, the shell's foreground service showing "Reading page 3
/// of 12" with Stop; saved after every page; "Scan read: check your recipes" at the end.
fn scan_job(p: &'static ShellPhone) {
    if SCANNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let gen = SCAN_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        let _one = SCAN_ONE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = || SCAN_GEN.load(Ordering::SeqCst) == gen;
        if !current() {
            return;
        }
        let phone = Hook(p);
        let k = kept::kept(p.files().as_deref(), &phone);
        let Some(reader) = text_reader(p) else {
            SCANNING.store(false, Ordering::SeqCst);
            kept::refresh_ui();
            return;
        };
        let reader = ScanReader { reader, phone: p };
        channels(p);
        let mut stopped = false;
        loop {
            let (done, of, words) = {
                let t = kept::lock(&k);
                let (d, o) = recipes_logic::scan::progress(&t);
                (d, o, recipes_logic::scan::reading_words(&t))
            };
            let _ = plenty_shell::job::show(
                p,
                &plenty_shell::job::Progress {
                    job: jobs::SCAN.into(),
                    channel: recipes_logic::scan::CHANNEL.into(),
                    channel_name: recipes_logic::w("rc_channel_scan"),
                    title: recipes_logic::w("rc_scan_reading_title"),
                    text: words,
                    done: u32::try_from(done).unwrap_or(0),
                    of: u32::try_from(of).unwrap_or(0),
                    stop: recipes_logic::w("rc_stop_reading"),
                    open: recipes_logic::scan::OPEN.into(),
                },
            );
            if plenty_shell::job::stop_asked(p) || !SCANNING.load(Ordering::SeqCst) || !current() {
                stopped = true;
                break;
            }
            let more = {
                let mut t = kept::lock(&k);
                recipes_logic::scan::read_next(&mut t, &phone, &reader).unwrap_or(false)
            };
            kept::refresh_ui();
            if !more {
                break;
            }
        }
        let _ = plenty_shell::job::finish(p);
        if !current() {
            // a newer reading carries on: its notification and flag are its own
            return;
        }
        SCANNING.store(false, Ordering::SeqCst);
        let title = recipes_logic::w(if stopped {
            "rc_scan_paused_title"
        } else {
            "rc_scan_done_title"
        });
        phone.show(&Notice {
            id: recipes_logic::scan::DONE_ID,
            channel: recipes_logic::scan::CHANNEL.into(),
            title,
            open: recipes_logic::scan::OPEN.into(),
            ..Notice::default()
        });
        kept::refresh_ui();
    });
}

impl crate::AppPhone for Android<'static> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn genuine(&self) -> Option<bool> {
        plenty_shell::privacy_round::genuine(self.0)
    }
    fn join_host(
        &self,
        app: &str,
        syncs: Vec<String>,
        join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<std::rc::Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        Some(std::rc::Rc::new(
            plenty_shell::join::ShellJoin::new(
                p,
                app,
                move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
                join,
            )
            .with_syncs(syncs),
        ))
    }
    fn feedback_details(&self) -> String {
        let a = plenty_shell::crash::about(self.0);
        plenty_ui::feedback::details(
            &a.name,
            Some(&a.version),
            None,
            &a.android,
            a.api,
            &a.maker,
            &a.model,
        )
    }
    fn open_system(&self, page: &str) {
        let _ = match page {
            "alarms" => plenty_shell::alarm::open_exact_page(self.0),
            "full_screen" => plenty_shell::ring::open_full_screen_page(self.0),
            "notification_policy" => plenty_shell::notify::open_policy_page(self.0),
            _ => plenty_shell::files::open_system(self.0, page),
        };
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn first_day(&self, country: Option<&str>) -> Option<i32> {
        plenty_shell::phone::first_day(self.0, country)
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Recipes", text);
    }
    fn paste(&self) -> Option<String> {
        plenty_shell::files::paste_text(self.0)
    }
    fn share_text(&self, title: &str, words: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, words);
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            paths.push((write_shared(self.0, name, bytes)?, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty Recipes")
    }
    fn print_pdf(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        // Android's own printing (Plenty Core 0.18.0): a printer, or Save as PDF
        let path = write_shared(self.0, name, bytes)?;
        plenty_shell::print::print(self.0, &path, name.trim_end_matches(".pdf"))
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(
                got.is_some_and(|address| plenty_shell::files::write(p, &address, &bytes).is_ok()),
            );
        });
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Picked>) + Send>) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(got.and_then(|address| read_picked(p, &address)));
            },
        );
    }
    fn pick_photos(&self, many: bool, then: Box<dyn FnOnce(Vec<Vec<u8>>) + Send>) {
        let p = self.0;
        // several pages at once (Scan's Pick photos: Plenty Core 0.33.0's Pick::Images), up to 20, in the order picked
        if many {
            let _ =
                plenty_shell::files::pick(p, &plenty_shell::files::Pick::Images(20), move |got| {
                    then(
                        plenty_shell::files::many(got.as_deref())
                            .iter()
                            .filter_map(|address| read_picked(p, address))
                            .map(|f| f.bytes)
                            .collect(),
                    );
                });
            return;
        }
        // one with Android's photo picker (no permission needed; never the file picker, whose Recents shows the
        // person's own file names: Plenty Core 0.32.0)
        let _ = plenty_shell::files::pick(p, &plenty_shell::files::Pick::Image, move |got| {
            then(
                got.and_then(|address| read_picked(p, &address))
                    .map(|f| vec![f.bytes])
                    .unwrap_or_default(),
            );
        });
    }
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Photo, move |got| {
            let bytes = got.as_deref().and_then(|path| {
                let b = std::fs::read(path).ok();
                let _ = std::fs::remove_file(path);
                b
            });
            then(bytes.filter(|b| !b.is_empty() && b.len() as u64 <= MAX_FILE));
        });
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn asset(&self, name: &str) -> Option<Vec<u8>> {
        plenty_shell::files::asset(self.0, name, MAX_ASSET).ok()
    }
    fn pdf_pages(&self, bytes: &[u8]) -> Option<usize> {
        let path = self.0.cache()?.join("count.pdf");
        std::fs::write(&path, bytes).ok()?;
        let n = plenty_shell::pdf::sizes(self.0, &path.to_string_lossy())
            .ok()
            .map(|s| s.len());
        let _ = std::fs::remove_file(&path);
        n
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        let p = match permission {
            "notifications" => plenty_shell::permission::NOTIFICATIONS,
            "camera" => plenty_shell::permission::CAMERA,
            _ => return,
        };
        let _ = plenty_shell::permission::ask(self.0, &[p]);
    }
    fn camera_allowed(&self) -> bool {
        plenty_shell::permission::has(self.0, plenty_shell::permission::CAMERA)
    }
    fn alarms_allowed(&self) -> Option<bool> {
        // Android 12 (API 31, 32) asks; 13 and newer give a kitchen timer exact alarms (USE_EXACT_ALARM)
        let sdk = plenty_shell::phone::sdk(self.0);
        (31..=32)
            .contains(&sdk)
            .then(|| plenty_shell::alarm::exact_allowed(self.0))
    }
    fn full_screen_allowed(&self) -> bool {
        plenty_shell::ring::full_screen_allowed(self.0)
    }
    fn dnd_allowed(&self) -> bool {
        plenty_shell::notify::policy_access(self.0)
    }
    fn add_widget(&self) -> bool {
        plenty_shell::widget::can_pin(self.0)
            && plenty_shell::widget::request_pin(self.0, recipes_logic::widgets::CLASS)
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opened_place(self.0))
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn backup_into(
        &self,
        tree: &str,
        bytes: &[u8],
        name: &str,
        local: &str,
        keep: usize,
    ) -> Result<(), String> {
        backup_into(self.0, tree, bytes, name, local, keep)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        sync_keep(self.0)
    }
    fn other_sync(
        &self,
        listen_ms: i64,
        manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(other_sync_here(p, listen_ms, manual)));
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(PairProblem::NoWifi));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => pair_scan(&keep, recipes_logic::APP, &name, &wifi, &text, &ask, &now),
                None => pair_show(
                    &keep,
                    recipes_logic::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(r);
        });
    }
    fn pair_offers(
        &self,
        mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_offers(p, &mine)));
    }
    fn pair_used_by(&self, id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_used_by(p, &id)));
    }
    fn unpair_everywhere(&self, id: String) {
        let p = self.0;
        std::thread::spawn(move || plenty_shell::family::unpair_everywhere(p, &id));
    }
    fn stop_folder(&self) {
        if let Some(keep) = sync_keep(self.0) {
            let tree = keep.status().folder;
            let folder = tree
                .as_deref()
                .map(|t| plenty_shell::files::TreeFolder::new(self.0, t));
            plenty_sync::phone::runner::stop_folder(
                &keep,
                recipes_logic::APP,
                folder
                    .as_ref()
                    .map(|f| f as &dyn plenty_sync::phone::folder::Folder),
            );
        }
    }
    fn app_label(&self, package: &str) -> Option<String> {
        plenty_shell::family::app_label(self.0, package)
    }
    fn web(&self) -> Option<Arc<dyn recipes_logic::web::Net + Send + Sync>> {
        Some(Arc::new(WebNet))
    }
    fn ha_net(&self) -> Option<Arc<dyn recipes_logic::shop::HaNet + Send + Sync>> {
        Some(Arc::new(HaNet(plenty_sync::http::UreqHttp::new())))
    }
    fn ha_token(&self) -> Option<String> {
        HA_TOKEN.get(self.0)
    }
    fn set_ha_token(&self, token: Option<&str>) -> Result<(), String> {
        HA_TOKEN.set(self.0, token)
    }
    fn start_scan(&self) {
        scan_job(self.0);
    }
    fn stop_scan(&self) {
        SCANNING.store(false, Ordering::SeqCst);
    }
    fn scan_running(&self) -> bool {
        SCANNING.load(Ordering::SeqCst)
    }
    fn keep_screen_on(&self, on: bool) {
        let _ = plenty_shell::screen::keep_on(self.0, on);
    }
    fn volume_keys(&self, on: bool) {
        let _ = plenty_shell::screen::volume_keys(self.0, on);
    }
    fn volume_key(&self) -> Option<bool> {
        plenty_shell::screen::take_volume_key(self.0)
            .map(|k| k == plenty_shell::screen::VolumeKey::Up)
    }
    fn try_sound(&self, beep: bool) -> bool {
        let mut r = plenty_shell::alarm::Ring::new("try", now());
        r.title = recipes_logic::w("rs_try_sound");
        r.stop = recipes_logic::w("rn_stop");
        r.sound = if beep {
            Phone::beep_sound(self)
        } else {
            String::new()
        };
        r.stop_after_min = 1;
        r.channel = recipes_logic::timers::CHANNEL_RINGING.into();
        r.background = recipes_logic::BAR;
        r.accent = recipes_logic::ACCENT;
        if plenty_shell::ring::start(self.0, &r).is_err() {
            return false;
        }
        let p = self.0;
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(4));
            let _ = plenty_shell::ring::stop(p);
        });
        true
    }
}

/// Other ways to sync's place (0.20.4's `<no-backup>/plenty_sync`), made once, 0.20.4's status taken over.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: serde_json::Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with your other devices and the folder, here and now.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return plenty_sync::phone::runner::Ran::default();
    };
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    let open = |tree: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder + '_>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(p, tree)))
    };
    let password = || plenty_shell::secret::backup_password(p);
    let name = plenty_shell::phone::device_name(p);
    let joined = client(p).is_some_and(|c| c.is_joined());
    let ran = recipes_logic::devices::run(
        &phone, &k, &keep, &wifi, &open, &password, &name, joined, listen_ms, manual,
    );
    if ran.changed > 0 {
        kept::refresh_ui();
    }
    ran
}

/// Recipes' background jobs: a sync (Plenty Connect, then your other devices and the folder), a backup when one is
/// due, and drawing the widget.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    if job == jobs::WIDGETS {
        let _ = plenty_shell::widget::refresh_all(p);
        return true;
    }
    if job.starts_with(jobs::SYNC) {
        let c = client(p);
        let joined = c.as_ref().is_some_and(|c| c.is_joined());
        if let Some(c) = c.filter(|c| c.is_joined()) {
            kept::sync(&phone, &c, &k);
        }
        if sync_keep(p).is_some_and(|keep| keep.is_set_up(now())) {
            other_sync_here(p, plenty_sync::phone::runner::QUICK_MS, false);
        }
        let due = recipes_logic::data::due(&kept::lock(&k), joined, now());
        if due {
            let _ = crate::back_up(
                &phone,
                client(p),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
        let _ = plenty_shell::widget::refresh_all(p);
        kept::refresh_ui();
    } else if job.starts_with(jobs::BACKUP) {
        let joined = client(p).is_some_and(|c| c.is_joined());
        let due = recipes_logic::data::due(&kept::lock(&k), joined, now());
        if due {
            let _ = crate::back_up(
                &phone,
                client(p),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
    } else if job == recipes_logic::devices::JOB {
        other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        if let Some(keep) = sync_keep(p) {
            let minutes = kept::lock(&k).state.own.sync_minutes;
            recipes_logic::devices::schedule(&phone, &keep, minutes);
        }
        kept::refresh_ui();
    }
    true
}

/// The Running timers notification's buttons (Pause or Carry on, +1 min, Stop), without opening the app.
fn notification_hook(action: &str, _note: i32, p: &ShellPhone) {
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    let done = {
        let mut t = kept::lock(&k);
        recipes_logic::timers::button(&mut t, &phone, action).unwrap_or(false)
    };
    if done {
        kept::refresh_ui();
    }
}

/// The timers' rings: rung, +1 min, Stop, set again after a restart, a time change or an update.
fn alarm_hook(event: &plenty_shell::alarm::Event, p: &ShellPhone) {
    // a volume key while a timer rings changes the alarm volume, as Android does for any alarm (the shell takes the
    // keys while ringing, so the step doesn't move)
    if let plenty_shell::alarm::Event::VolumeKey { up, .. } = event {
        plenty_shell::notify::step_alarm_volume(p, *up);
        return;
    }
    // before the first unlock what's kept can't be read; the ring itself still rings (the shell keeps its plan)
    if !plenty_shell::device::unlocked(p) {
        return;
    }
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    let changed = {
        let mut t = kept::lock(&k);
        recipes_logic::timers::event(&mut t, &phone, event).unwrap_or(false)
    };
    if changed {
        kept::refresh_ui();
    }
}

/// The Today widget.
fn widget_hook(
    _widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let phone = Hook(p);
    let k = kept::kept(p.files().as_deref(), &phone);
    let t = kept::lock(&k);
    let style = t.state.shared.choices.widget_style;
    Some(recipes_logic::widgets::widget(&t, &phone, style))
}

/// Recipes' family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join
/// or leave.
struct RecipesDoor<'a>(&'a ShellPhone);

impl plenty_sync::family::Door for RecipesDoor<'_> {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        let k = kept::kept(self.0.files().as_deref(), &Hook(self.0));
        let t = kept::lock(&k);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: t.state.own.last_sync,
            problem: t.state.own.last_problem.clone(),
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, resync: bool) {
        if resync {
            let k = kept::kept(self.0.files().as_deref(), &Hook(self.0));
            let mut t = kept::lock(&k);
            t.state.own.since_recipes = 0;
            t.state.own.since_plan = 0;
            let _ = t.save_state();
        }
        Hook(self.0).run_job(jobs::SYNC, true);
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        if let Some(m) = interval {
            self.interval(m);
        }
        Hook(self.0).run_job(jobs::SYNC, true);
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        let phone = Hook(self.0);
        let k = kept::kept(self.0.files().as_deref(), &phone);
        let mut t = kept::lock(&k);
        recipes_logic::connect::left(&mut t, &phone);
        kept::refresh_ui();
    }
    fn pairings(&self) -> Vec<plenty_sync::family::Pairing> {
        sync_keep(self.0)
            .map(|k| plenty_sync::phone::runner::pairings(&k, now()))
            .unwrap_or_default()
    }
    fn unpair(&self, id: &str) -> bool {
        sync_keep(self.0)
            .and_then(|k| k.remove_pair(id, true, now()))
            .is_some()
    }
    fn interval(&self, minutes: i32) {
        let k = kept::kept(self.0.files().as_deref(), &Hook(self.0));
        let mut t = kept::lock(&k);
        t.state.own.sync_minutes = i64::from(minutes);
        let _ = t.save_state();
        Hook(self.0).every(jobs::SYNC, i64::from(minutes));
    }
}

/// Where the screen's intent asks the app to open (`crate::open_at`'s places, a join link, a shared link,
/// Settings), or None.
fn opened_place(phone: &ShellPhone) -> Option<String> {
    plenty_shell::widget::opened_at(phone, &[])
        .or_else(|| {
            plenty_shell::widget::opened_link(phone, "plentyconnect")
                .map(|l| format!("{}{l}", crate::JOIN_PLACE))
        })
        .or_else(|| {
            plenty_shell::widget::opened_text(phone).map(|t| format!("{}{t}", crate::SHARED_PLACE))
        })
        .or_else(|| {
            (plenty_shell::widget::opened_action(phone).as_deref()
                == Some(plenty_shell::widget::SETTINGS_ACTION))
            .then(|| crate::SETTINGS_PLACE.to_string())
        })
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(RecipesDoor(p)))
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    channels(phone);
    let files = phone.files();
    let opened = opened_place(phone);
    if let Ok(w) = RecipesWindow::new() {
        crate::run(&w, files, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    alarm: alarm_hook,
}
