//! Plenty Recipes in Rust (design handover 1.0.0): the screens wired to Recipes' logic (`recipes-logic`), the engine
//! (`recipes`) and Plenty Core's pieces (`plenty-ui`, `plenty-shell`, `plenty-sync`, `plenty-ocr`, `plenty-web`).
//! What's kept is shared with the shell's hooks (`kept`); the phone is reached only through [`AppPhone`].
//!
//! - this file: the phone, what's on screen, Settings, the dialogs, Plenty Connect, App lock and the start;
//! - [`screens`]: the five tabs (Recipes, Find, Plan, Books, Shop), selecting, the shopping list's dialogs;
//! - [`recipe`]: a recipe, Cooking (messy hands, timers in the bar), All ingredients;
//! - [`forms`]: Add a recipe (a link, paste text, a file), the editor, Scan a cookbook, Cooking history, Which recipe?

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use plenty_ui::region::Region;
use plenty_ui::settings::{ids, Page, Row, SyncNow, Value};
use plenty_ui::shared::{Ctx, Nav, Tapped};
use recipes_logic::data::Ticks;
use recipes_logic::keep::Kept;
use recipes_logic::phone::{jobs, Phone};
use recipes_logic::{fill, pages, w, ACCENT, BAR};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to Recipes' lints (it indexes and unwraps its own layout caches)
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
    // Join Plenty Connect's one flow (Plenty Core 0.33.0): join_open, join_back, join_close
    plenty_ui::join_glue!(RecipesWindow);
}
pub use ui::*;

plenty_ui::slint_glue!(RecipesWindow, app_icon);
plenty_ui::colour_glue!(RecipesWindow, 6);
plenty_ui::lock_glue!(RecipesWindow);

#[cfg(target_os = "android")]
mod android;
mod forms;
pub mod kept;
mod othersync;
mod recipe;
mod screens;

/// Recipes' own icons (`ui/icons`): the tinted pot, text.
fn app_icon(name: &str) -> Option<&'static [u8]> {
    match name {
        "pot" => Some(include_bytes!("../ui/icons/pot.svg")),
        "text" => Some(include_bytes!("../ui/icons/text.svg")),
        _ => None,
    }
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

/// A file picked or handed in: its bytes, its name and its type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picked {
    /// What's in it.
    pub bytes: Vec<u8>,
    /// Its name ("recipes.zip"), or "".
    pub name: String,
    /// Its type, or "".
    pub mime: String,
}

/// A picked address or scanned code, or None.
pub type GotText = Box<dyn FnOnce(Option<String>) + Send>;

/// The long job's progress, as the shell shows it ("Reading page 3 of 12" with Stop).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobProgress {
    /// Its words.
    pub text: String,
    /// Done so far.
    pub done: u32,
    /// Of.
    pub of: u32,
}

/// What the screens need from the phone besides what Recipes' logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link (the privacy policy, feedback, Help, a recipe's web page).
    fn open_link(&self, _url: &str) {}
    /// Join Plenty Connect's phone side (Plenty Core 0.33.0's `ShellJoin`): `join` is the app's own join, given a
    /// link and whether to join straight away; `syncs` what the app syncs, for "Use Plenty Connect?". None off a
    /// phone.
    fn join_host(
        &self,
        _app: &str,
        _syncs: Vec<String>,
        _join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: the app's version, Android's and the phone's model, as the form shows them.
    fn feedback_details(&self) -> String {
        String::new()
    }
    /// Is this app genuine? (Some(true): signed with the Plenty app key alone; None when the phone didn't say.)
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// One of Android's own settings pages (`notifications`, `app`, `accessibility`, `notification_policy`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshot tries.
    fn watch_screenshots(&self) {}
    /// A screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// The phone can say when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool {
        false
    }
    /// The first day of the week from the phone's calendar.
    fn first_day(&self, _country: Option<&str>) -> Option<i32> {
        None
    }
    /// Android's version, for feedback.
    fn android(&self) -> String {
        String::new()
    }
    /// Copies text.
    fn copy(&self, _text: &str) {}
    /// What's on the clipboard.
    fn paste(&self) -> Option<String> {
        None
    }
    /// Android's share sheet with words.
    fn share_text(&self, _title: &str, _words: &str) {}
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Android's printing for a PDF.
    fn print_pdf(&self, _name: &str, _bytes: &[u8]) -> Result<(), String> {
        Err(w("rc_pdf_failed"))
    }
    /// Saves a file where the person picks; `then` hears whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// Opens one file the person picks, of this type.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Picked>) + Send>) {
        then(None);
    }
    /// Picks photos with Android's photo picker (no permission): their bytes.
    fn pick_photos(&self, _many: bool, then: Box<dyn FnOnce(Vec<Vec<u8>>) + Send>) {
        then(Vec::new());
    }
    /// A photo from the phone's camera app: its bytes.
    fn take_photo(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: GotText) {
        then(None);
    }
    /// Scans a QR code with the camera.
    fn scan_code(&self, _prompt: &str, then: GotText) {
        then(None);
    }
    /// One of the app's own files from inside the APK (the text reader's models).
    fn asset(&self, _name: &str) -> Option<Vec<u8>> {
        None
    }
    /// A PDF's page count (Android's `PdfRenderer`).
    fn pdf_pages(&self, _bytes: &[u8]) -> Option<usize> {
        None
    }
    /// Android's fingerprint prompt for App lock: 1 recognised, 0 cancelled, -1 none set up.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
    /// Asks for a permission (`notifications`, `camera`).
    fn ask(&self, _permission: &str) {}
    /// Whether the camera is allowed.
    fn camera_allowed(&self) -> bool {
        false
    }
    /// Exact alarms (asked only on Android 12): None when the phone doesn't ask.
    fn alarms_allowed(&self) -> Option<bool> {
        None
    }
    /// Full-screen alerts allowed.
    fn full_screen_allowed(&self) -> bool {
        true
    }
    /// Do Not Disturb access given.
    fn dnd_allowed(&self) -> bool {
        false
    }
    /// Asks the home screen to place the widget; false when it can't.
    fn add_widget(&self) -> bool {
        false
    }
    /// Android handed the open app a new intent (a shortcut) since this was last asked: where it asks to open.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// Text another app shared with Recipes (a recipe link from the browser), once.
    fn shared_text(&self) -> Option<String> {
        None
    }
    /// The backup password is set.
    fn has_backup_password(&self) -> bool {
        false
    }
    /// Sets (or with None clears) the backup password.
    fn set_backup_password(&self, _password: Option<&str>) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// A backup into a picked folder: the newest `keep` stay.
    fn backup_into(
        &self,
        _tree: &str,
        _bytes: &[u8],
        _name: &str,
        _local: &str,
        _keep: usize,
    ) -> Result<(), String> {
        Err(w("plenty_backups_nowhere"))
    }
    /// This phone's Wi-Fi address and the app's package, for sending over the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// This phone's name ("Pixel 9a").
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Plenty Connect's client (None on a computer).
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// A join link for Recipes from another joined Plenty app on this phone.
    fn code_from(&self, _package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Other ways to sync's place; None on a computer.
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        None
    }
    /// One sync with your other devices and the folder, away from the screen.
    fn other_sync(
        &self,
        _listen_ms: i64,
        _manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        then(plenty_sync::phone::runner::Ran::default());
    }
    /// Pairs with another device.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        then(Err(plenty_sync::phone::runner::PairProblem::NoWifi));
    }
    /// Pairings in Recipes' sister apps on this phone that this one hasn't got.
    fn pair_offers(
        &self,
        _mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        then(Vec::new());
    }
    /// The other Plenty apps here that use the pairing `id`.
    fn pair_used_by(&self, _id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        then(Vec::new());
    }
    /// Unpairs `id` in every Plenty app here.
    fn unpair_everywhere(&self, _id: String) {}
    /// Stops syncing through the folder.
    fn stop_folder(&self) {}
    /// Another app's name on the screen, from its package.
    fn app_label(&self, _package: &str) -> Option<String> {
        None
    }
    /// The network for a recipe link (every hop checked by the logic).
    fn web(&self) -> Option<Arc<dyn recipes_logic::web::Net + Send + Sync>> {
        None
    }
    /// The network for Home Assistant in the app.
    fn ha_net(&self) -> Option<Arc<dyn recipes_logic::shop::HaNet + Send + Sync>> {
        None
    }
    /// The Home Assistant token, unsealed (0.20.4's Keystore alias).
    fn ha_token(&self) -> Option<String> {
        None
    }
    /// Seals (or with None forgets) the Home Assistant token.
    fn set_ha_token(&self, _token: Option<&str>) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Starts the scan's long job (reading on its own thread, the shell's foreground service).
    fn start_scan(&self) {}
    /// Asks the scan's long job to stop after the page it's on.
    fn stop_scan(&self) {}
    /// The scan's long job is reading.
    fn scan_running(&self) -> bool {
        false
    }
    /// Keeps the screen on (cooking) or lets it go.
    fn keep_screen_on(&self, _on: bool) {}
    /// Hands the volume keys to the screen (cooking) or gives them back.
    fn volume_keys(&self, _on: bool) {}
    /// A volume key pressed since last asked: Some(true) up, Some(false) down.
    fn volume_key(&self) -> Option<bool> {
        None
    }
    /// A screen reader is on (Cooking's tap halves are off then).
    fn screen_reader(&self) -> bool {
        false
    }
    /// Plays the timer sound for a few seconds on the alarm volume; false when it can't.
    fn try_sound(&self, _beep: bool) -> bool {
        false
    }
}

/// Shows a QR code to scan (pairing), with Done to close it.
fn show_code(win: &RecipesWindow, title: &str, link: &str, hint: &str) {
    win.set_so_title(title.into());
    let qr = plenty_ui::qr::rgba(link, 6);
    win.set_so_has_code(qr.is_some());
    if let Some((wd, ht, px)) = qr {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(w("plenty_sync_pair_title").into());
    win.set_so_line(hint.into());
    win.set_so_another(w("plenty_done").into());
    win.set_so_done(w("cancel").into());
    win.set_dialog(13);
}

/// What Undo brings back.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Undo {
    /// Recipes moved to the bin.
    Deleted(Vec<String>),
    /// A meal taken off the plan.
    Meal(recipes::recipe::PlanEntry),
    /// A thing taken off the own shopping list.
    Shop(recipes::recipe::ShopItem),
    /// An entry taken out of the cooking history.
    Cooked(recipes::recipe::Cooked),
}

/// What's on screen besides what's kept.
pub(crate) struct Ui {
    pub(crate) k: Arc<Mutex<Kept>>,
    pub(crate) nav: Nav,
    pub(crate) tabs: screens::Tabs,
    pub(crate) open: recipe::Open,
    pub(crate) forms: forms::Forms,
    pub(crate) undo: Option<Undo>,
    /// The Undo message waiting for the bin's first explanation to be closed.
    pub(crate) undo_words: String,
    /// A choice dialog open for something of Recipes': what, and its values.
    pub(crate) choosing: Option<(String, Vec<String>)>,
    /// What the confirm dialog does (and its other button).
    pub(crate) confirming: Option<String>,
    /// What the text dialog is for.
    pub(crate) text_for: String,
    /// What the tick dialog is for.
    pub(crate) ticks_for: String,
    /// What the menu is for, and its items' values.
    pub(crate) menu_for: String,
    pub(crate) menu_values: Vec<String>,
    /// What the date picker is for.
    pub(crate) date_for: String,
    pub(crate) pdate: plenty_ui::pick::Date,
    pub(crate) ptime: plenty_ui::pick::Time,
    pub(crate) country: String,
    pub(crate) ss_back: i32,
    pub(crate) join_link: Option<plenty_sync::link::JoinLink>,
    pub(crate) pass_for: String,
    pub(crate) sync_now: SyncNow,
    pub(crate) welcome: Option<(String, plenty_sync::family::Status)>,
    pub(crate) first_day: std::cell::Cell<Option<i32>>,
    /// A file waiting for Choose what to import's ticks.
    pub(crate) importing: Option<Picked>,
    /// The share sheet open, and what it's for (`recipe:<id>`, `book:<name>`).
    pub(crate) sharing: Option<(plenty_ui::share::Sheet, String)>,
    /// Is this app genuine? (the app's signature against the Plenty app key), asked once at start.
    pub(crate) genuine: Option<bool>,
}

impl Ui {
    pub(crate) fn t(&self) -> std::sync::MutexGuard<'_, Kept> {
        kept::lock(&self.k)
    }

    pub(crate) fn region(&self, phone: &dyn AppPhone) -> Region {
        let r = Region::new(
            self.t().state.shared.region.clone(),
            &self.country,
            None,
            phone.phone_24(),
        );
        let day = if r.follows_phone() {
            phone.first_day(None)
        } else {
            phone.first_day(Some(r.country()))
        };
        let r = r.with_phone_first_day(day);
        self.first_day.set(Some(r.defaults().first_day));
        r
    }

    /// Format's first day of the week.
    pub(crate) fn week_start(&self, phone: &dyn AppPhone) -> jiff::civil::Weekday {
        use jiff::civil::Weekday::*;
        match self.region(phone).first_day() {
            1 => Sunday,
            2 => Monday,
            3 => Tuesday,
            4 => Wednesday,
            5 => Thursday,
            6 => Friday,
            _ => Saturday,
        }
    }

    /// Amounts in Format's units: metric, and Fahrenheit.
    pub(crate) fn metric(&self, phone: &dyn AppPhone) -> (bool, bool) {
        let r = self.region(phone);
        (r.metric(), r.fahrenheit())
    }

    /// The privacy round's pieces Recipes turns on (Plenty Core 0.33.0's `privacy_round`): offline mode, a proxy or
    /// Tor, What this app sent, Share privately and plain file names (it shares photos and PDFs), Lock exports, and Is
    /// this app genuine? in About.
    fn privacy(&self) -> plenty_ui::privacy::Privacy {
        let now = now_ms();
        let offset = zone()
            .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or_default())
            .seconds();
        plenty_shell::privacy_round::privacy(pieces(), self.genuine, now, i64::from(offset) * 1000)
    }

    pub(crate) fn joined(phone: &dyn AppPhone) -> bool {
        phone.client().is_some_and(|c| c.is_joined())
    }

    fn ctx(&self) -> Ctx {
        let t = self.t();
        Ctx {
            app: pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            today: today(),
            licence: "GPL-3.0-only".into(),
            credits: pages::credits(),
            internet: true,
            your_data: pages::your_data(),
            lock: (t.state.lock.on, t.state.lock.after_ms),
            online: pages::online(),
            phone_first_day: self.first_day.get(),
            privacy: self.privacy(),
        }
    }
}

/// The privacy round's pieces Recipes shows (Settings › Privacy and security, and what `privacy_round` acts on).
pub(crate) fn pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        lock_exports: true,
        ..plenty_shell::privacy_round::online_pieces(true)
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The phone's time zone name, noted at start (`run`): jiff's own "system" zone is UTC on Android.
static ZONE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn today() -> (i32, u32, u32) {
    let d = today_date();
    (i32::from(d.year()), d.month() as u32, d.day() as u32)
}

pub(crate) fn zone() -> jiff::tz::TimeZone {
    ZONE.get()
        .and_then(|z| jiff::tz::TimeZone::get(z).ok())
        .unwrap_or_else(jiff::tz::TimeZone::system)
}

/// Today on the phone.
pub(crate) fn today_date() -> jiff::civil::Date {
    jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| t.to_zoned(zone()).date())
        .unwrap_or_default()
}

/// The local time now (file names).
pub(crate) fn local_now() -> jiff::civil::DateTime {
    jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| t.to_zoned(zone()).datetime())
        .unwrap_or_default()
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

thread_local! {
    /// Make it yours' text size (1.0 normal), for how many chips fit a line.
    static TEXT_SCALE: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
}

/// Chips in rows that fit the screen: a chip is about 7.2 dp a letter plus 34 dp of padding, 8 dp apart (measured
/// on the Pixel 9a), the letters scaled by Make it yours' text size. Two panes (wide) get half the width.
pub(crate) fn chip_rows(win: &RecipesWindow, labels: &[String], on: &[bool]) -> ModelRc<RChips> {
    let w = win.window();
    let mut width = w.size().width as f32 / w.scale_factor().max(0.5);
    if width < 240.0 {
        // not laid out yet: a phone's width
        width = 412.0;
    }
    if win.get_wide() {
        width /= 2.0;
    }
    // the page's padding either side
    let room = width - 32.0;
    let letter = 7.2 * TEXT_SCALE.with(std::cell::Cell::get);
    let mut rows: Vec<RChips> = Vec::new();
    let mut cur: Vec<(String, bool)> = Vec::new();
    let mut used = 0.0;
    let mut start = 0;
    for (i, l) in labels.iter().enumerate() {
        let n = l.chars().count() as f32 * letter + 34.0;
        if !cur.is_empty() && used + 8.0 + n > room {
            rows.push(chips_of(&cur, start));
            start = i;
            cur.clear();
            used = 0.0;
        }
        if !cur.is_empty() {
            used += 8.0;
        }
        cur.push((l.clone(), on.get(i).copied().unwrap_or(false)));
        used += n;
    }
    if !cur.is_empty() {
        rows.push(chips_of(&cur, start));
    }
    ModelRc::new(VecModel::from(rows))
}

fn chips_of(cur: &[(String, bool)], start: usize) -> RChips {
    RChips {
        labels: strings(cur.iter().map(|(l, _)| l.clone()).collect()),
        on: ModelRc::new(VecModel::from(
            cur.iter().map(|(_, o)| *o).collect::<Vec<_>>(),
        )),
        start: i32::try_from(start).unwrap_or(0),
    }
}

/// A message at the foot (no Undo).
pub(crate) fn say(win: &RecipesWindow, text: Option<String>) {
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        win.set_can_undo(false);
        win.set_message(t.into());
    }
}

/// A message with Undo.
pub(crate) fn say_undo(win: &RecipesWindow, st: &mut Ui, text: &str, undo: Undo) {
    st.undo = Some(undo);
    win.set_can_undo(true);
    win.set_message(text.into());
}

/// Opens a menu of (words, value, red) for `what`; `at_action` draws it above the +.
pub(crate) fn menu(
    win: &RecipesWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String, bool)>,
) {
    menu_at(win, st, what, items, false);
}

/// A menu above the + (Books' New book · Scan a cookbook · Import a PDF book).
pub(crate) fn menu_at(
    win: &RecipesWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String, bool)>,
    at_action: bool,
) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, _, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: *danger,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v, _)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu_at_action(at_action);
    win.set_menu(1);
}

/// A menu with one item ticked (Sort).
pub(crate) fn menu_ticked(
    win: &RecipesWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String)>,
    ticked: &str,
) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, v)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: v == ticked,
            danger: false,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu_at_action(false);
    win.set_menu(1);
}

/// A choice dialog of (value, words) for `what`, with `now` chosen.
pub(crate) fn choose(
    win: &RecipesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    options: Vec<(String, String)>,
    now: &str,
) {
    win.set_choice_title(title.into());
    win.set_choice_index(options.iter().position(|(v, _)| v == now).unwrap_or(0) as i32);
    win.set_choice_options(strings(options.iter().map(|(_, n)| n.clone()).collect()));
    st.choosing = Some((what.into(), options.into_iter().map(|(v, _)| v).collect()));
    win.set_dialog(1);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn confirm(
    win: &RecipesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    button: &str,
    cancel: &str,
    danger: bool,
) {
    st.confirming = Some(what.into());
    win.set_confirm_title(title.into());
    win.set_confirm_body(body.into());
    win.set_confirm_button(button.into());
    win.set_confirm_cancel(cancel.into());
    win.set_confirm_other(SharedString::new());
    win.set_confirm_danger(danger);
    win.set_dialog(5);
}

/// A line of words (or a number, with `decimal`) asked for in a Plenty dialog.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_text(
    win: &RecipesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    label: &str,
    now: &str,
    main: &str,
    decimal: bool,
) {
    st.text_for = what.into();
    win.set_text_title(title.into());
    win.set_text_body(body.into());
    win.set_text_label(label.into());
    win.set_text_hint(SharedString::new());
    win.set_text_text(now.into());
    win.set_text_two(false);
    win.set_text_problem(SharedString::new());
    win.set_text_main(main.into());
    win.set_text_cancel(w("cancel").into());
    win.set_text_decimal(decimal);
    win.set_dialog(22);
}

/// Tick boxes in a Plenty dialog: (words, on, can change).
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_ticks(
    win: &RecipesWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    ticks: Vec<(String, bool, bool)>,
    main: &str,
    other: &str,
) {
    st.ticks_for = what.into();
    win.set_tk_title(title.into());
    win.set_tk_body(body.into());
    win.set_tk_main(main.into());
    win.set_tk_other(other.into());
    let rows: Vec<RTick> = ticks
        .into_iter()
        .map(|(l, on, enabled)| RTick {
            label: l.into(),
            on,
            enabled,
        })
        .collect();
    win.set_tk_ticks(ModelRc::new(VecModel::from(rows)));
    win.set_dialog(30);
}

/// The tick dialog's ticks now.
pub(crate) fn ticks_now(win: &RecipesWindow) -> Vec<bool> {
    use slint::Model;
    win.get_tk_ticks().iter().map(|t| t.on).collect()
}

/// Opens the date picker at `iso` (or today) for `what`.
pub(crate) fn ask_date(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    title: &str,
    iso: &str,
) {
    let d = iso
        .parse::<jiff::civil::Date>()
        .unwrap_or_else(|_| today_date());
    st.pdate = plenty_ui::pick::Date::new(i32::from(d.year()), d.month() as u32, d.day() as u32);
    st.date_for = what.into();
    win.set_dp_title(title.into());
    let order = plenty_ui::pick::date_order(&st.region(phone).date_format());
    win.set_dp_order(ModelRc::new(VecModel::from(order.to_vec())));
    show_date(win, st);
    win.set_dialog(21);
}

/// The date picked, as records keep it (`2026-12-24`).
pub(crate) fn picked_iso(st: &Ui) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        st.pdate.year, st.pdate.month, st.pdate.day
    )
}

/// A date for the screen in the region's format.
pub(crate) fn show_date_of(st: &Ui, phone: &dyn AppPhone, d: jiff::civil::Date) -> String {
    plenty_ui::settings::show_date(
        &st.region(phone).date_format(),
        (i32::from(d.year()), d.month() as u32, d.day() as u32),
    )
}

/// A picture as Slint shows it.
pub(crate) fn picture_image(bytes: &[u8], max_side: u32) -> Option<slint::Image> {
    let p = plenty_ui::picture::decode(
        bytes,
        &plenty_ui::picture::Read {
            max_side,
            upright: true,
        },
    )
    .ok()?;
    let rgba = p.to_rgba();
    let buf =
        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, p.width, p.height);
    Some(slint::Image::from_rgba8(buf))
}

thread_local! {
    /// Photos drawn small, by name, so lists don't decode them again.
    static THUMBS: RefCell<Vec<(String, slint::Image)>> = const { RefCell::new(Vec::new()) };
}

/// A recipe's photo as a small picture (kept for the lists), or None.
pub(crate) fn thumb(st: &Ui, name: &str) -> Option<slint::Image> {
    if name.is_empty() {
        return None;
    }
    if let Some(i) = THUMBS.with(|t| {
        t.borrow()
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, i)| i.clone())
    }) {
        return Some(i);
    }
    let path = st.t().photo_file(name)?;
    let img = picture_image(&std::fs::read(path).ok()?, 192)?;
    THUMBS.with(|t| {
        let mut t = t.borrow_mut();
        if t.len() > 300 {
            t.clear();
        }
        t.push((name.to_string(), img.clone()));
    });
    Some(img)
}

/// A photo full size (a recipe's card, a scanned page).
pub(crate) fn photo_image(st: &Ui, name: &str, side: u32) -> Option<slint::Image> {
    let path = st.t().photo_file(name)?;
    picture_image(&std::fs::read(path).ok()?, side)
}

/// A colour (0xRRGGBB) for Slint.
pub(crate) fn colour(rgb: u32) -> slint::Color {
    slint::Color::from_argb_encoded(0xFF00_0000 | rgb)
}

// ---------------------------------------------------------------- Settings

fn allowed(phone: &dyn AppPhone) -> pages::Allowed {
    pages::Allowed {
        notifications: phone.notifications_allowed(),
        camera: phone.camera_allowed(),
        alarms: phone.alarms_allowed(),
        full_screen: phone.full_screen_allowed(),
        dnd: phone.dnd_allowed(),
    }
}

/// The pages Recipes fills, or None for Plenty Core to build.
fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    {
        let t = st.t();
        let ha = pages::HaState {
            here: !recipes_logic::shop::ha_url(&t).is_empty(),
            joined,
        };
        if let Some(p) = pages::page(&t, id, allowed(phone), &ha) {
            return Some(p);
        }
    }
    if let Some(p) = othersync::page(st, phone, id) {
        return Some(p);
    }
    let t = st.t();
    match id {
        ids::PRIVACY => Some(plenty_ui::shared::with_privacy(
            pages::privacy(&t, &pages::online()),
            plenty_ui::privacy::sections(&st.privacy(), &t.state.shared),
        )),
        ids::BACKUPS => Some(recipes_logic::data::backups_page(
            &t,
            phone.has_backup_password(),
            joined,
            phone.now(),
        )),
        ids::CONNECT => {
            let c = client.as_ref();
            let welcome = if joined {
                None
            } else {
                st.welcome.as_ref().map(|(_, s)| {
                    (
                        s.person.clone().unwrap_or_default(),
                        s.house.clone().unwrap_or_default(),
                    )
                })
            };
            Some(plenty_ui::settings::connect(
                &plenty_ui::settings::Connect {
                    description: None,
                    note: None,
                    joined,
                    needs_rejoin: c.is_some_and(|c| c.needs_rejoin()),
                    server: c.and_then(|c| c.server_name()),
                    person: c.and_then(|c| c.person_name()),
                    device: c.and_then(|c| c.device_name()),
                    home: c.and_then(|c| c.home()),
                    away: c.and_then(|c| c.away()),
                    encrypted: match c {
                        Some(c) if c.needs_rejoin() => plenty_ui::settings::Encrypted::Rejoin,
                        Some(c) if c.is_key_checked() => plenty_ui::settings::Encrypted::Yes,
                        Some(c) if c.is_encrypted() => plenty_ui::settings::Encrypted::Unchecked,
                        _ => plenty_ui::settings::Encrypted::No,
                    },
                    last_sync: t.state.own.last_sync,
                    now: phone.now(),
                    last_problem: t.state.own.last_problem.clone(),
                    sync_now: st.sync_now.clone(),
                    waiting_for: None,
                    every: t.state.own.sync_minutes,
                    kinds: pages::kinds(&t),
                    stays_here: Vec::new(),
                    welcome_back: welcome,
                },
            ))
        }
        _ => None,
    }
}

pub(crate) fn show_settings(win: &RecipesWindow, st: &Ui, phone: &dyn AppPhone) {
    let _ = st.region(phone);
    let cx = st.ctx();
    let (page, ic) = {
        let s = st.t().state.shared.clone();
        let own = |id: &str| own_page(st, phone, id);
        (
            st.nav.page(&s, &cx, &own),
            st.nav.header_icon(&s, &cx, &own),
        )
    };
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                w("app_home_name")
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    let (img, has, is_app) = settings_header_icon(&ic, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

fn show_bin(win: &RecipesWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let r = st.region(phone);
    let offset = zone()
        .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or(jiff::Timestamp::UNIX_EPOCH))
        .seconds()
        / 60;
    let t = st.t();
    let items: Vec<BinItem> = t
        .bin()
        .unwrap_or_default()
        .iter()
        .map(|b| BinItem {
            title: b.recipe.name.clone().into(),
            line: plenty_ui::bin::line(
                b.deleted,
                now,
                i64::from(offset),
                &r.date_format(),
                r.use_24_hour(),
            )
            .into(),
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(t.state.shared.use_bin);
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

pub(crate) fn apply_look(win: &RecipesWindow, st: &Ui) {
    let t = st.t();
    let c = &t.state.shared.choices;
    apply_theme(win, c, true, BAR, ACCENT);
    TEXT_SCALE.with(|t| {
        t.set(match c.font_size {
            0 => 0.85,
            2 => 1.15,
            3 => 1.3,
            _ => 1.0,
        });
    });
    win.set_long_messages(c.long_messages);
    win.set_tab_labels(c.tab_labels == 0);
}

/// A Settings value: What this app sends, Plenty Connect's or Backups' choices, Recipes' own, or a shared one.
fn set_value(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
    row: Option<&Row>,
) {
    if let Some(kind) = row.and_then(Row::sends_kind) {
        let mut t = st.t();
        let on = matches!(v, Value::Bool(true));
        match kind {
            "settings" => t.state.own.send_settings = on,
            "mealplan" => t.state.own.send_plan = on,
            _ => t.state.own.send_recipes = on,
        }
        let _ = t.save_state();
        phone.run_job(jobs::SYNC, true);
        return;
    }
    {
        let mut t = st.t();
        let o = &mut t.state.own;
        let mut done = true;
        match (key, v) {
            ("sync_minutes", Value::Int(m)) => {
                o.sync_minutes = *m;
                phone.every(jobs::SYNC, *m);
            }
            ("every", Value::Text(e)) => {
                o.backup_every = e.clone();
                phone.every(jobs::BACKUP, if e == "OFF" { 0 } else { 360 });
            }
            ("keep", Value::Int(n)) => o.backup_keep = usize::try_from(*n).ok(),
            ("to_connect", Value::Bool(on)) => o.backup_to_connect = *on,
            ("unlock_timeout_duration_ms", Value::Int(ms)) => t.state.lock.after_ms = (*ms).max(0),
            _ => done = false,
        }
        if done {
            let _ = t.save_state();
            return;
        }
    }
    if key == "plenty_backup_password" {
        if matches!(v, Value::Bool(true)) {
            st.pass_for = "backup_password".into();
            ask_password(
                win,
                &w("plenty_backup_password"),
                &w("plenty_backup_password_info"),
                &w("ok"),
            );
        } else {
            let _ = phone.set_backup_password(None);
        }
        return;
    }
    let mine = {
        let mut t = st.t();
        pages::set(&mut t, key, v)
    };
    if mine {
        if key == "mode" || key == "tab" || key == "tab_shows" {
            screens::words(win, st);
        }
        if key == "sound" || key == "vibrate" || key == "ring_for" {
            let mut t = st.t();
            let _ = recipes_logic::timers::changed(&mut t, phone);
        }
        phone.run_job(jobs::SYNC, true);
        return;
    }
    let changed = {
        let mut t = st.t();
        let c = t.state.shared.set(key, v);
        if c && key == "plenty_secure_screen" {
            t.state.shared.screenshots_asked = true;
        }
        if c {
            let _ = t.save_state();
        }
        c
    };
    if changed {
        if key == "plenty_offline" || key == "plenty_proxy" {
            let problem = plenty_shell::privacy_round::apply(&st.t().state.shared);
            if problem.is_some() {
                say(win, problem);
            }
        }
        if key == "plenty_share_privately"
            || key == "plenty_plain_names"
            || key == "plenty_lock_exports"
        {
            let _ = plenty_shell::privacy_round::apply(&st.t().state.shared);
        }
        if key == "plenty_secure_screen" {
            phone.secure_screen(st.t().state.shared.hide_screens);
        }
        if key == "plenty_widget_style" || key == "plenty_bar_color" || key == "plenty_accent_color"
        {
            phone.widgets_changed();
        }
        apply_look(win, st);
    }
}

thread_local! {
    /// A file handed back from a picker, for `file_in`.
    static FILE_IN: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
}

/// Hands files back to the screen's thread, then `file_in(tag)` takes them.
pub(crate) fn hand_in(win: &slint::Weak<RecipesWindow>, tag: &str, got: Vec<Picked>) {
    let w3 = win.clone();
    let tag = tag.to_string();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(win) = w3.upgrade() {
            FILE_IN.with(|f| *f.borrow_mut() = got);
            win.invoke_file_in(tag.into());
        }
    });
}

/// The files handed back for `file_in`.
pub(crate) fn taken_in() -> Vec<Picked> {
    FILE_IN.with(|f| std::mem::take(&mut *f.borrow_mut()))
}

pub(crate) fn ask_password(win: &RecipesWindow, title: &str, body: &str, main: &str) {
    win.set_pw_title(title.into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("plenty_protect_password").into());
    win.set_pw_problem(SharedString::new());
    win.set_pw_main(main.into());
    win.set_pw_cancel(w("cancel").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(14);
}

fn local_stamp() -> String {
    let d = local_now();
    format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        d.year(),
        d.month(),
        d.day(),
        d.hour(),
        d.minute()
    )
}

/// Writes a backup into a folder: (folder, bytes, name, local time, how many to keep).
pub type BackupInto<'a> = dyn Fn(&str, &[u8], &str, &str, usize) -> Result<(), String> + 'a;

/// What the app does as it's left (false) and comes back (true).
type Life = RefCell<Option<Box<dyn Fn(bool)>>>;

/// Back up now (and the scheduled one): to the folder, and a copy on Plenty Connect when that's on (8 MB at most).
pub fn back_up(
    phone: &dyn Phone,
    client: Option<Arc<plenty_sync::Client>>,
    into: &BackupInto<'_>,
    k: &Arc<Mutex<Kept>>,
) -> Result<(), String> {
    let (made, folder, keep, to_connect) = {
        let t = kept::lock(k);
        (
            recipes_logic::data::backup(&t, local_now(), phone.now()),
            t.state.own.backup_folder.clone(),
            recipes_logic::data::keep(&t),
            t.state.own.backup_to_connect,
        )
    };
    let Some((name, bytes)) = made else {
        return Err(w("plenty_move_failed"));
    };
    let client = client.filter(|c| c.is_joined());
    if folder.is_none() && !(to_connect && client.is_some()) {
        return Err(w("plenty_backups_nowhere"));
    }
    let mut result = Ok(());
    if let Some(tree) = &folder {
        result = into(tree, &bytes, &name, &local_stamp(), keep);
    }
    if let (true, Some(c)) = (to_connect, client) {
        if bytes.len() > recipes_logic::data::CONNECT_MAX {
            if folder.is_none() {
                result = Err(w("rn_backup_8mb"));
            }
        } else if let Err(e) = c.upload(
            &format!("/api/v1/backups?app=recipes&name={name}"),
            &bytes,
            "application/zip",
        ) {
            if result.is_ok() && folder.is_none() {
                result = Err(e.message);
            }
        }
    }
    let mut t = kept::lock(k);
    recipes_logic::data::noted(&mut t, &result, phone.now());
    result
}

// ---------------------------------------------------------------- Plenty Connect

fn show_join(
    win: &RecipesWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

/// Join Plenty Connect (Plenty Core 0.33.0's one flow), from first open and Settings › Plenty Connect: "Use Plenty
/// Connect?" when another Plenty app here is joined, else Scan the QR code and Paste a join link. What it reads comes
/// to the app's own join screen; "Yes, use Plenty Connect" joins straight away.
pub(crate) fn open_join(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let syncs = vec![w("rc_sync_recipes"), w("rc_sync_plan")];
    let weak = win.as_weak();
    let st2 = st.clone();
    let phone2 = phone.clone();
    let join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>> =
        Box::new(move |link, now| {
            let Some(win) = weak.upgrade() else {
                return Ok(());
            };
            if now {
                if let Ok(mut s) = st2.try_borrow_mut() {
                    s.join_link = Some(link.clone());
                }
                let first = st2
                    .try_borrow()
                    .map(|s| !s.t().state.welcomed)
                    .unwrap_or(false);
                join(&win, phone2.as_ref(), link, None, first);
            } else if let Ok(mut s) = st2.try_borrow_mut() {
                show_join_link(&win, &mut s, phone2.as_ref(), link);
            }
            Ok(())
        });
    if let Some(host) = phone.join_host(&w("app_launcher_name"), syncs, join) {
        join_open(win, host);
    }
}

/// Help: Recipes' own questions, then the family's (Plenty Core 0.33.0's HelpScreen), with More help on the web
/// (plentysoftware.org, never GitHub) and Send feedback.
pub(crate) fn open_help(win: &RecipesWindow) {
    let own: Vec<(String, String)> = (1..=HELP_QUESTIONS)
        .map(|i| (w(&format!("rc_help_q{i}")), w(&format!("rc_help_a{i}"))))
        .collect();
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(ModelRc::new(VecModel::from(items)));
    win.set_screen(20);
}

/// How many of Recipes' own questions Help has (`rc_help_q1`…).
const HELP_QUESTIONS: usize = 13;

/// A join link scanned or pasted: the join screen, with the household's name fetched away from the screen.
fn start_join(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(link) = plenty_sync::link::JoinLink::read(text) else {
        say(win, Some(w("plenty_connect_bad_link")));
        return;
    };
    show_join_link(win, st, phone, link);
}

/// The join screen for a link (scanned, pasted or opened from outside), the household's name fetched away from the
/// screen.
fn show_join_link(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
) {
    st.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(7);
    let Some(c) = phone.client() else { return };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let preview = c.preview(&link).ok().flatten();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let person = preview.as_ref().and_then(|v| v.person.clone());
                show_join(
                    &win,
                    &link,
                    person.as_deref(),
                    &plenty_ui::join::State::Ready {
                        house: preview.map(|v| v.house),
                    },
                );
            }
        });
    });
}

/// Joins with the link, then the first sync runs.
fn join(
    win: &RecipesWindow,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
    name: Option<String>,
    first_open: bool,
) {
    let Some(c) = phone.client() else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let device = phone.device_name();
    let weak = win.as_weak();
    let shown_link = link.clone();
    std::thread::spawn(move || {
        let result = c
            .join(&link, &device, name.as_deref())
            .and_then(|_| c.hello())
            .map(|_| c.server_name().unwrap_or_default())
            .map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let state = match result {
                    Ok(house) => {
                        win.invoke_synced();
                        plenty_ui::join::State::Joined { house }
                    }
                    Err(e) => plenty_ui::join::State::Failed(e),
                };
                if first_open {
                    win.set_screen(7);
                }
                show_join(&win, &shown_link, None, &state);
            }
        });
    });
}

// ---------------------------------------------------------------- start

macro_rules! on {
    ($win:ident, $st:ident, $phone:ident, $set:ident, || $body:block) => {
        on!($win, $st, $phone, $set, | | $body)
    };
    ($win:ident, $st:ident, $phone:ident, $set:ident, |$($arg:pat_param),*| $body:block) => {{
        let w2 = $win.as_weak();
        let $st = $st.clone();
        let $phone = $phone.clone();
        $win.$set(move |$($arg),*| {
            let Some($win) = w2.upgrade() else { return };
            let _ = (&$win, &$st, &$phone);
            $body
        });
    }};
}
pub(crate) use on;

/// Borrows what's on screen for a callback, or does nothing when something else has it borrowed (never a double
/// borrow: that crashed Budget's Back).
macro_rules! st_mut {
    ($st:ident) => {
        match $st.try_borrow_mut() {
            Ok(s) => s,
            Err(_) => return,
        }
    };
}
pub(crate) use st_mut;

thread_local! {
    static LIFE: Life = const { RefCell::new(None) };
    static AFTER_CAMERA: AfterCamera = const { RefCell::new(None) };
}

/// A step that needs the camera.
pub(crate) type CameraStep = Box<dyn FnOnce(&dyn AppPhone)>;
type AfterCamera = RefCell<Option<CameraStep>>;

/// Runs `go` with the camera: now when it's allowed; otherwise Android asks first, and `go` runs when the person
/// comes back having allowed it.
pub(crate) fn with_camera(phone: &dyn AppPhone, go: CameraStep) {
    if phone.camera_allowed() {
        go(phone);
        return;
    }
    AFTER_CAMERA.with(|a| *a.borrow_mut() = Some(go));
    phone.ask("camera");
}

fn camera_answered(phone: &dyn AppPhone) {
    let Some(go) = AFTER_CAMERA.with(|a| a.borrow_mut().take()) else {
        return;
    };
    if phone.camera_allowed() {
        go(phone);
    }
}

/// Android's Stop (false) and Start (true), from the app's start-up (android.rs).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Some(f) = l.borrow().as_ref() {
            f(back);
        }
    });
}

/// Where Android's app-settings button opens the app.
pub const SETTINGS_PLACE: &str = "settings";
/// Where a `plentyconnect://join` link opens the app: this, then the link.
pub const JOIN_PLACE: &str = "join_link:";
/// Where a shared link (from the browser) opens the app: this, then the text.
pub const SHARED_PLACE: &str = "shared:";

/// Where the app was asked to open: the shortcuts (`add`, `plan`, `shop`), the widget (`recipe:<id>`, `plan`), the
/// timers (`cooking`), the scan (`scan`), Settings, a shared link.
fn open_at(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    use recipes_logic::widgets::{ADD, PLAN, RECIPE, SHOP};
    if let Some(id) = place.strip_prefix(RECIPE) {
        recipe::open_recipe(win, st, phone, id);
        return;
    }
    if let Some(text) = place.strip_prefix(SHARED_PLACE) {
        forms::open_add(win, st, phone, Some(text.to_string()));
        return;
    }
    match place {
        ADD => forms::open_add(win, st, phone, None),
        PLAN => screens::go_tab(win, st, phone, 2),
        SHOP => {
            if recipes_logic::shop::shows_tab(&st.t()) {
                screens::go_tab(win, st, phone, 4);
            } else {
                st.nav = Nav::default();
                st.nav.open(pages::SHOPPING);
                show_settings(win, st, phone);
                win.set_screen(1);
            }
        }
        recipes_logic::timers::OPEN => recipe::back_to_cooking(win, st, phone),
        recipes_logic::scan::OPEN => forms::open_scan(win, st, phone, None),
        SETTINGS_PLACE => {
            st.nav = Nav::default();
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        _ => {}
    }
}

/// Runs the app in `win`. `files`: the app's files folder (None on a computer); `opened_at`: where it was opened.
pub fn run(
    win: &RecipesWindow,
    files_dir: Option<PathBuf>,
    phone: Rc<dyn AppPhone>,
    opened_at: Option<String>,
) {
    phone.log("start");
    let _ = ZONE.set(phone.zone());
    let k = kept::kept(files_dir.as_deref(), phone.as_ref());
    let st = Rc::new(RefCell::new(Ui {
        k: k.clone(),
        nav: Nav::default(),
        tabs: screens::Tabs::default(),
        open: recipe::Open::default(),
        forms: forms::Forms::default(),
        undo: None,
        undo_words: String::new(),
        choosing: None,
        confirming: None,
        text_for: String::new(),
        ticks_for: String::new(),
        menu_for: String::new(),
        menu_values: Vec::new(),
        date_for: String::new(),
        pdate: plenty_ui::pick::Date::new(2026, 12, 15),
        ptime: plenty_ui::pick::Time::new(18, 0),
        country: phone.country(),
        ss_back: 0,
        join_link: None,
        pass_for: String::new(),
        sync_now: SyncNow::Idle,
        welcome: None,
        first_day: std::cell::Cell::new(None),
        importing: None,
        sharing: None,
        genuine: phone.genuine(),
    }));
    {
        let mut t = kept::lock(&k);
        let _ = t.empty_bin(phone.now(), false);
        let _ = recipes_logic::timers::catch_up(&mut t, phone.as_ref());
        let _ = recipes_logic::timers::changed(&mut t, phone.as_ref());
    }
    recipes_logic::act::refreshed(phone.as_ref());
    let first = !kept::lock(&k).state.welcomed;
    {
        let s = st.borrow();
        apply_look(win, &s);
        if Ui::joined(phone.as_ref()) {
            phone.every(jobs::SYNC, s.t().state.own.sync_minutes);
            phone.run_job(jobs::SYNC, true);
        }
        if s.t().state.own.backup_every != "OFF" {
            phone.every(jobs::BACKUP, 360);
        }
    }
    words(win, &mut st.borrow_mut());
    phone.watch_screenshots();
    if st.borrow().t().state.shared.hide_screens {
        phone.secure_screen(true);
    }
    welcome_words(win);
    if first {
        // "Use Plenty Connect?" is Join Plenty Connect's own first page now (Plenty Core 0.33.0)
        win.set_screen(2);
    } else {
        let mut s = st.borrow_mut();
        screens::go_tab(win, &mut s, phone.as_ref(), 0);
    }
    wire(win, &st, &phone);
    othersync::set_screen(win, &st, &phone);
    othersync::schedule(phone.as_ref(), st.borrow().t().state.own.sync_minutes);
    handle_opened(
        win,
        &mut st.borrow_mut(),
        phone.as_ref(),
        opened_at.as_deref(),
        first,
    );
    let lock = st.borrow().t().state.lock.clone();
    if lock.locks(now_ms()) {
        open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
    }
}

/// First open's one screen (handover §5.9).
fn welcome_words(win: &RecipesWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_launcher_name"), &w("rn_first_open"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_tagline(SharedString::new());
    win.set_fo_main(fo.main.into());
    win.set_fo_second(fo.second.into());
    win.set_fo_third(fo.third.into());
    win.set_fo_link(fo.link.into());
}

/// What the app was opened with: a join link, a shared link or a place (`open_at`).
fn handle_opened(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    opened_at: Option<&str>,
    first: bool,
) {
    if let Some(link) = opened_at.and_then(|p| p.strip_prefix(JOIN_PLACE)) {
        start_join(win, st, phone, link);
    } else if !first {
        if let Some(place) = opened_at {
            open_at(win, st, phone, place);
        }
    }
}

/// Back in front with something new from Android (a shortcut while Recipes was open): handled as at start.
fn opened_again(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let Some(opened) = phone.new_opening() else {
        return;
    };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    let first = !s.t().state.welcomed;
    handle_opened(win, &mut s, phone.as_ref(), opened.as_deref(), first);
}

fn words(win: &RecipesWindow, st: &mut Ui) {
    win.set_w_settings(w("rc_settings").into());
    win.set_w_more(w("rc_more").into());
    win.set_w_back(w("plenty_core_back").into());
    win.set_w_close(w("plenty_core_close").into());
    win.set_w_sort(w("rc_sort").into());
    win.set_w_use(w("rc_use").into());
    win.set_w_save(w("rc_save").into());
    win.set_w_done(w("plenty_done").into());
    let (save_title, _, _, dont) = plenty_ui::form::save_changes();
    win.set_w_save_title(save_title.into());
    win.set_w_dont_save(dont.into());
    win.set_w_cancel(w("cancel").into());
    win.set_w_delete(w("rc_delete").into());
    win.set_w_add(w("rc_shop_add").into());
    win.set_w_stop_selecting(w("rn_stop_selecting").into());
    win.set_w_favourite(w("rc_favourite").into());
    win.set_w_add_to_book(w("rc_add_to_book").into());
    win.set_w_share(w("rc_share").into());
    win.set_w_edit(w("rc_edit").into());
    win.set_confirm_cancel(w("cancel").into());
    win.set_qr_done(w("plenty_done").into());
    win.set_ss_title(w("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(
        fill(
            "plenty_core_screenshots_blocked_body",
            &[&w("app_launcher_name")],
        )
        .into(),
    );
    win.set_ss_question(
        fill(
            "plenty_core_screenshots_allow_title",
            &[&w("app_launcher_name")],
        )
        .into(),
    );
    win.set_ss_question_body(w("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(w("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(w("plenty_core_screenshots_keep_off").into());
    screens::words(win, st);
    recipe::words(win);
    forms::words(win);
}

/// Shows whatever's on screen again (after a hook, a sync, coming back).
pub(crate) fn refresh(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_screen() {
        0 => screens::show_main(win, st, phone),
        1 => show_settings(win, st, phone),
        10 => recipe::show_recipe(win, st, phone),
        11 => recipe::show_cooking(win, st, phone),
        15 => forms::show_scan(win, st, phone),
        16 => forms::show_history(win, st, phone),
        _ => {}
    }
}

fn wire(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    screens::wire(win, st, phone);
    recipe::wire(win, st, phone);
    forms::wire(win, st, phone);
    wire_dialogs(win, st, phone);
    wire_settings(win, st, phone);
    wire_start(win, st, phone);
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        kept::on_hooked(Box::new(move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(mut s) = st2.try_borrow_mut() else {
                return;
            };
            if s.sync_now == SyncNow::Syncing {
                let problem = s.t().state.own.last_problem.clone();
                s.sync_now = match problem {
                    Some(p) => SyncNow::Failed(p),
                    None => SyncNow::Synced,
                };
            }
            if win.get_dialog() == 0 && win.get_menu() == 0 {
                refresh(&win, &mut s, phone2.as_ref());
            }
        }));
    }
}

thread_local! {
    /// What Send once is sending (its title and words), for its "Bluetooth or another app".
    static SENDING: std::cell::RefCell<Option<(String, String)>> = const { std::cell::RefCell::new(None) };
}

/// Send once: words in a QR code; too big, over the Wi-Fi; else Android's share sheet.
pub(crate) fn send_once(win: &RecipesWindow, phone: &dyn AppPhone, title: &str, text: &str) {
    SENDING.with(|s| *s.borrow_mut() = Some((title.to_string(), text.to_string())));
    let nearby = phone.nearby();
    let body = text.to_string();
    let t2 = title.to_string();
    let plan = plenty_ui::send_once::plan(title, text, move || {
        let (host, package) = nearby?;
        let (offer, sender) =
            plenty_backup::lan::send(&host, &package, &t2, body.into_bytes()).ok()?;
        std::thread::spawn(move || {
            let _ = sender.join();
        });
        Some(offer.link())
    });
    win.set_so_title(plan.title.into());
    win.set_so_has_code(plan.qr.is_some());
    if let Some((wd, ht, px)) = plan.qr.as_deref().and_then(|q| plenty_ui::qr::rgba(q, 6)) {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(plan.qr_label.into());
    win.set_so_line(plan.line.into());
    win.set_so_another(plan.another_way.into());
    win.set_so_done(plan.done.into());
    win.set_dialog(13);
}

/// Shares a PDF: print it, or send it with another app.
pub(crate) fn share_pdf(
    win: &RecipesWindow,
    phone: &dyn AppPhone,
    name: &str,
    bytes: Vec<u8>,
    print: bool,
) {
    let file = format!("{}.pdf", name.replace(['/', '\\', ':'], " "));
    let r = if print {
        phone.print_pdf(&file, &bytes)
    } else {
        phone.share_files(&[(file, "application/pdf".into(), bytes)])
    };
    if let Err(e) = r {
        say(win, Some(e));
    }
}

fn wire_dialogs(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_dialog_back, || {
        let d = win.get_dialog();
        let mut s = st_mut!(st);
        if d == 13 {
            othersync::code_closed();
        }
        if d == 5 {
            let was = s.confirming.take();
            othersync::cancelled(was.as_deref());
        }
        if d == 1 {
            s.choosing = None;
        }
        win.set_dialog(0);
    });
    on!(win, st, phone, on_menu_picked, |i| {
        win.set_menu(0);
        let mut s = st_mut!(st);
        let what = std::mem::take(&mut s.menu_for);
        let values = std::mem::take(&mut s.menu_values);
        let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
            return;
        };
        if !screens::menu_picked(&win, &mut s, phone.as_ref(), &what, &v)
            && !recipe::menu_picked(&win, &mut s, phone.as_ref(), &what, &v)
        {
            forms::menu_picked(&win, &mut s, phone.as_ref(), &what, &v);
        }
    });
    on!(win, st, phone, on_chose, |i| {
        let mut s = st_mut!(st);
        if let Some((what, values)) = s.choosing.take() {
            let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
                return;
            };
            chose_own(&win, &mut s, phone.as_ref(), &what, &v);
            return;
        }
        let picked = s.nav.chose(usize::try_from(i).ok());
        if let Some((key, v)) = picked {
            set_value(&win, &mut s, phone.as_ref(), &key, &v, None);
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_confirmed, || {
        let mut s = st_mut!(st);
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_cancelled, || {
        let mut s = st_mut!(st);
        let was = s.confirming.take();
        if let Some(w0) = was.as_deref() {
            if forms::confirm_cancelled(&win, &mut s, phone.as_ref(), w0) {
                return;
            }
        }
        othersync::cancelled(was.as_deref());
    });
    on!(win, st, phone, on_confirm_other_tapped, || {
        let mut s = st_mut!(st);
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &format!("{what}:other"));
    });
    on!(win, st, phone, on_text_done, |text| {
        let mut s = st_mut!(st);
        let what = std::mem::take(&mut s.text_for);
        text_done(&win, &mut s, phone.as_ref(), &what, &text);
    });
    on!(win, st, phone, on_text_cancelled, || {
        st_mut!(st).text_for.clear();
    });
    on!(win, st, phone, on_tk_toggled, |i| {
        use slint::Model;
        let ticks = win.get_tk_ticks();
        if let Some(mut t) = ticks.row_data(usize::try_from(i).unwrap_or(usize::MAX)) {
            if t.enabled {
                t.on = !t.on;
                ticks.set_row_data(usize::try_from(i).unwrap_or(0), t);
            }
        }
    });
    on!(win, st, phone, on_tk_done, || {
        let mut s = st_mut!(st);
        let what = std::mem::take(&mut s.ticks_for);
        let ticks = ticks_now(&win);
        win.set_dialog(0);
        ticks_done(&win, &mut s, phone.as_ref(), &what, &ticks);
    });
    on!(win, st, phone, on_tk_other_tapped, || {
        let mut s = st_mut!(st);
        let what = s.ticks_for.clone();
        forms::ticks_other(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_tp_stepped, |p, by| {
        let mut s = st_mut!(st);
        s.ptime.step(p, by);
        show_time(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_tp_half, |pm| {
        let mut s = st_mut!(st);
        s.ptime.set_pm(pm);
        show_time(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_tp_use, || {});
    on!(win, st, phone, on_tp_other_pressed, || {});
    on!(win, st, phone, on_dp_stepped, |p, by| {
        let mut s = st_mut!(st);
        s.pdate.step(p, by);
        show_date(&win, &s);
    });
    on!(win, st, phone, on_dp_use, || {
        let mut s = st_mut!(st);
        let what = std::mem::take(&mut s.date_for);
        let iso = picked_iso(&s);
        if !screens::date_picked(&win, &mut s, phone.as_ref(), &what, &iso) {
            recipe::date_picked(&win, &mut s, phone.as_ref(), &what, &iso);
        }
    });
    on!(win, st, phone, on_so_another_way, || {
        win.set_dialog(0);
        // the pairing code's button is Done; Send once's opens Android's share sheet with the same words
        if othersync::code_closed() {
            return;
        }
        if let Some((title, text)) = SENDING.with(|s| s.borrow_mut().take()) {
            phone.share_text(&title, &text);
        }
    });
    on!(win, st, phone, on_so_closed, || {
        othersync::code_closed();
        SENDING.with(|s| *s.borrow_mut() = None);
    });
    on!(win, st, phone, on_pw_done, |text| {
        let s = st_mut!(st);
        let what = s.pass_for.clone();
        if what == "folder_pw" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            othersync::folder_password(&win, &s, phone.as_ref(), &text);
        } else if what == "backup_password" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            let r = phone.set_backup_password(Some(&text));
            say(
                &win,
                Some(r.map(|_| w("plenty_settings_saved")).unwrap_or_else(|e| e)),
            );
            show_settings(&win, &s, phone.as_ref());
        } else if let Some(kind) = what.strip_prefix("copy:") {
            win.set_dialog(0);
            take_copy(
                &win,
                &s,
                phone.as_ref(),
                kind,
                Some(text.to_string()).filter(|p| !p.is_empty()),
            );
        } else if let Some(bits) = what.strip_prefix("export:") {
            win.set_dialog(0);
            let ticks: Vec<bool> = bits.chars().map(|c| c == '1').collect();
            export_ticked(
                &win,
                &s,
                phone.as_ref(),
                Ticks::from_list(&ticks),
                "move_save",
                Some(text.to_string()).filter(|p| !p.is_empty()),
            );
        } else if what == "unlock" {
            win.set_dialog(0);
            drop(s);
            let mut s = st_mut!(st);
            forms::unlocked(&win, &mut s, phone.as_ref(), &text);
        }
    });
    on!(win, st, phone, on_pw_cancelled, || {
        let s = st_mut!(st);
        // Lock exports and backups is on: no password, no export
        if plenty_shell::privacy_round::lock_exports()
            && (s.pass_for.starts_with("copy:") || s.pass_for.starts_with("export:"))
        {
            return;
        }
        if let Some(kind) = s.pass_for.strip_prefix("copy:").map(str::to_string) {
            take_copy(&win, &s, phone.as_ref(), &kind, None);
        } else if let Some(bits) = s.pass_for.strip_prefix("export:").map(str::to_string) {
            let ticks: Vec<bool> = bits.chars().map(|c| c == '1').collect();
            export_ticked(
                &win,
                &s,
                phone.as_ref(),
                Ticks::from_list(&ticks),
                "move_save",
                None,
            );
        }
    });
    on!(win, st, phone, on_sh_place, |i| {
        let mut s = st_mut!(st);
        screens::share_place(&win, &mut s, usize::try_from(i).unwrap_or(0));
    });
    on!(win, st, phone, on_sh_right, |r, v| {
        let mut s = st_mut!(st);
        screens::share_right(&win, &mut s, usize::try_from(r).unwrap_or(0), v);
    });
    on!(win, st, phone, on_sh_done, || {
        let mut s = st_mut!(st);
        screens::share_done(&win, &mut s, phone.as_ref());
    });
}

fn show_time(win: &RecipesWindow, st: &Ui, phone: &dyn AppPhone) {
    let h24 = st.region(phone).use_24_hour();
    let shown = st.ptime.shown(h24);
    win.set_tp_hour(shown.hour.into());
    win.set_tp_minute(shown.minute.into());
    win.set_tp_pm(shown.pm);
    win.set_tp_h24(h24);
    win.set_tp_words(shown.words.into());
}

/// Plenty Connect's details for an export: joined, the household's name, the sync interval (never a key).
fn connect_json(phone: &dyn AppPhone, minutes: i64) -> Option<Vec<u8>> {
    let c = phone.client()?;
    Some(
        serde_json::json!({
            "joined": c.is_joined(),
            "house": c.server_name(),
            "interval": minutes,
        })
        .to_string()
        .into_bytes(),
    )
}

/// An export of what's ticked, saved or shared; locked when a password was given.
fn export_ticked(
    win: &RecipesWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    ticks: Ticks,
    kind: &str,
    password: Option<String>,
) {
    let out = {
        let t = st.t();
        let cj = connect_json(phone, t.state.own.sync_minutes);
        recipes_logic::data::export(&t, ticks, cj, local_now(), phone.now())
    };
    let Some((mut name, mime, plain)) = out else {
        say(win, Some(w("plenty_everything_nothing")));
        return;
    };
    let bytes = match password {
        // Lock exports and backups on (the privacy round): the open age format, which free tools on any computer open
        Some(p) if plenty_shell::privacy_round::lock_exports() => {
            let mut out = Vec::new();
            match plenty_privacy::lock::lock(&p, plain.as_slice(), &mut out) {
                Ok(_) => {
                    name = plenty_privacy::lock::locked_name(&name);
                    out
                }
                Err(e) => {
                    say(win, Some(e.to_string()));
                    return;
                }
            }
        }
        Some(p) => match plenty_crypto::locked::lock(&p, &plain, plenty_crypto::locked::ROUNDS) {
            Ok(b) => {
                name.push_str(".locked");
                b
            }
            Err(_) => {
                say(win, Some(w("plenty_move_failed")));
                return;
            }
        },
        None => plain,
    };
    if kind == "move_share" {
        if let Err(e) = phone.share_files(&[(name, mime, bytes)]) {
            say(win, Some(e));
        }
    } else {
        save_then_say(win, phone, &name, &mime, bytes, &w("plenty_settings_saved"));
    }
}

/// Transfer between devices' copy: everything, to a file or through the share sheet.
fn take_copy(
    win: &RecipesWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    kind: &str,
    password: Option<String>,
) {
    export_ticked(win, st, phone, Ticks::ALL, kind, password);
}

/// Saves a file where the person picks, then says `said`.
pub(crate) fn save_then_say(
    win: &RecipesWindow,
    phone: &dyn AppPhone,
    name: &str,
    mime: &str,
    bytes: Vec<u8>,
    said: &str,
) {
    let w3 = win.as_weak();
    let said = said.to_string();
    phone.save_file(
        name,
        mime,
        bytes,
        Box::new(move |ok| {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = w3.upgrade() {
                    win.set_can_undo(false);
                    if ok {
                        win.set_message(said.into());
                    }
                }
            });
        }),
    );
}

fn show_date(win: &RecipesWindow, st: &Ui) {
    let shown = st.pdate.shown();
    win.set_dp_day(shown.day.into());
    win.set_dp_month(shown.month.into());
    win.set_dp_year(shown.year.into());
    win.set_dp_words(shown.words.into());
}

/// A line of words or a number given.
fn text_done(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, text: &str) {
    // the dialogs that keep themselves open with their problem shown
    let keep_open = screens::text_done(win, st, phone, what, text)
        .or_else(|| recipe::text_done(win, st, phone, what, text))
        .or_else(|| forms::text_done(win, st, phone, what, text))
        .unwrap_or(false);
    if !keep_open {
        win.set_dialog(0);
    }
}

/// A choice made for something of Recipes'.
fn chose_own(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    if othersync::chose(win, st, phone, what, v) {
        return;
    }
    if screens::chose(win, st, phone, what, v) {
        return;
    }
    if recipe::chose(win, st, phone, what, v) {
        return;
    }
    forms::chose(win, st, phone, what, v);
}

/// Tick boxes given.
fn ticks_done(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, ticks: &[bool]) {
    match what {
        "export" => {
            st.pass_for = format!(
                "export:{}",
                ticks
                    .iter()
                    .map(|b| if *b { '1' } else { '0' })
                    .collect::<String>()
            );
            ask_password(
                win,
                &w("plenty_protect_title"),
                &w("plenty_protect_body"),
                &w("ok"),
            );
            // with Lock exports and backups on, a password is needed: Cancel, not Skip
            if !plenty_shell::privacy_round::lock_exports() {
                win.set_pw_cancel(w("plenty_protect_skip").into());
            }
        }
        "meals" => {
            let at = |i: usize| ticks.get(i).copied().unwrap_or(false);
            {
                let mut t = st.t();
                pages::set_meals(&mut t, at(0), at(1), at(3));
            }
            show_settings(win, st, phone);
        }
        _ => {
            if !screens::ticks_done(win, st, phone, what, ticks) {
                forms::ticks_done(win, st, phone, what, ticks);
            }
        }
    }
}

fn confirmed(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if othersync::confirmed(win, st, phone, what) {
        return;
    }
    if screens::confirmed(win, st, phone, what)
        || recipe::confirmed(win, st, phone, what)
        || forms::confirmed(win, st, phone, what)
    {
        return;
    }
    match what {
        "leave" | "leave_all" => {
            let Some(c) = phone.client() else { return };
            let all = what == "leave_all";
            let k = st.k.clone();
            let weak = win.as_weak();
            let zone = phone.zone();
            let now = phone.now();
            std::thread::spawn(move || {
                let r = c.leave(all).map_err(|e| e.message);
                if r.is_ok() {
                    let mut t = kept::lock(&k);
                    recipes_logic::connect::left(&mut t, &kept::Quiet { zone, now });
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(
                            r.map(|_| w("plenty_connect_left_keep"))
                                .unwrap_or_else(|e| e)
                                .into(),
                        );
                        win.invoke_tick();
                    }
                });
            });
            phone.every(jobs::SYNC, 0);
        }
        "bin_off" => {
            let mut t = st.t();
            t.state.shared.use_bin = false;
            let _ = t.save_state();
            drop(t);
            show_bin(win, st, phone);
        }
        "empty_bin" => {
            let _ = st.t().empty_bin(phone.now(), true);
            show_bin(win, st, phone);
        }
        "shop_empty" => {
            {
                let mut t = st.t();
                let _ = recipes_logic::shop::empty_here(&mut t, phone);
            }
            show_settings(win, st, phone);
        }
        "ha_forget" => {
            let _ = phone.set_ha_token(None);
            {
                let mut t = st.t();
                let _ = recipes_logic::shop::set_ha_url(&mut t, "");
            }
            say(win, Some(w("rs_ha_forgotten")));
            show_settings(win, st, phone);
        }
        "restock" => phone.open_link(recipes::shopping::RESTOCK_URL),
        "" => {}
        other => {
            let app = st.ctx().app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn do_action(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, d: plenty_ui::actions::Do) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            say(win, Some(w("plenty_crash_copied")));
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => {
            confirm(win, st, &then, &title, &body, &button, &w("cancel"), danger);
        }
        // Help and Send feedback: the app's own pages (Plenty Core 0.33.0's HelpScreen and FeedbackScreen)
        Do::Help => open_help(win),
        Do::Feedback => {
            win.set_feedback_details(phone.feedback_details().into());
            win.set_feedback_from(win.get_screen());
            win.set_screen(21);
        }
        Do::ResetSettings => {
            {
                let mut t = st.t();
                let _ = recipes_logic::data::reset_settings(&mut t);
            }
            apply_look(win, st);
            phone.secure_screen(st.t().state.shared.hide_screens);
            show_settings(win, st, phone);
        }
    }
}

fn settings_action(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if othersync::action(win, st, phone, id) || forms::settings_action(win, st, phone, id) {
        return;
    }
    match id {
        plenty_ui::privacy::CLEAR_SENT => {
            let _ = plenty_shell::privacy_round::action(id);
            show_settings(win, st, phone);
        }
        // Scan another device's code (Transfer between devices); joining is Plenty Core's own flow (open_join)
        "move_scan" => {
            let w3 = win.as_weak();
            with_camera(
                phone,
                Box::new(move |phone: &dyn AppPhone| {
                    phone.scan_code(
                        &w("plenty_scan_receive_prompt"),
                        Box::new(move |code| {
                            let Some(code) = code else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    win.invoke_file_in(format!("move:{code}").into());
                                }
                            });
                        }),
                    );
                }),
            );
        }
        "connect_this" => {
            if let Some((pkg, _)) = st.welcome.clone() {
                match phone.code_from(&pkg) {
                    Ok(link) => join(win, phone, link, None, false),
                    Err(e) => say(win, Some(e)),
                }
            }
        }
        "sync_now" => {
            st.sync_now = SyncNow::Syncing;
            phone.run_job(jobs::SYNC, true);
        }
        "leave" => confirm(
            win,
            st,
            "leave",
            &w("plenty_connect_leave"),
            &w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
            &w("plenty_connect_leave"),
            &w("cancel"),
            true,
        ),
        "leave_all" => confirm(
            win,
            st,
            "leave_all",
            &w("plenty_connect_leave_all"),
            &w("plenty_connect_leave_all_info"),
            &w("plenty_connect_leave_all"),
            &w("cancel"),
            true,
        ),
        "move_save" | "move_share" => {
            st.pass_for = format!("copy:{id}");
            ask_password(
                win,
                &w("plenty_protect_title"),
                &w("plenty_protect_body"),
                &w("ok"),
            );
            // with Lock exports and backups on, a password is needed: Cancel, not Skip
            if !plenty_shell::privacy_round::lock_exports() {
                win.set_pw_cancel(w("plenty_protect_skip").into());
            }
        }
        "move_nearby" => {
            let Some((host, package)) = phone.nearby() else {
                say(win, Some(w("plenty_move_no_wifi")));
                return;
            };
            let out = {
                let t = st.t();
                recipes_logic::data::export(
                    &t,
                    Ticks::ALL,
                    connect_json(phone, t.state.own.sync_minutes),
                    local_now(),
                    phone.now(),
                )
            };
            let Some((_, _, bytes)) = out else { return };
            match plenty_backup::lan::send(&host, &package, &w("app_launcher_name"), bytes) {
                Ok((offer, sender)) => {
                    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            &px, wd, ht,
                        );
                        win.set_qr(slint::Image::from_rgba8(buf));
                    }
                    win.set_qr_title(w("plenty_move_nearby").into());
                    win.set_qr_label(w("plenty_move_nearby_qr").into());
                    win.set_qr_hint(
                        fill("plenty_move_nearby_hint", &[&w("app_launcher_name")]).into(),
                    );
                    win.set_dialog(9);
                    let w3 = win.as_weak();
                    std::thread::spawn(move || {
                        let sent = sender.join().unwrap_or(false);
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w3.upgrade() {
                                if win.get_dialog() == 9 {
                                    win.set_dialog(0);
                                }
                                if sent {
                                    win.set_message(w("plenty_move_nearby_done").into());
                                }
                            }
                        });
                    });
                }
                Err(_) => say(win, Some(w("plenty_move_no_wifi"))),
            }
        }
        "whats_stored" => {
            let body = recipes_logic::data::whats_stored(&st.t());
            confirm(
                win,
                st,
                "",
                &w("plenty_whats_stored"),
                &body,
                &w("ok"),
                "",
                false,
            );
        }
        "backup_folder" => {
            let k = st.k.clone();
            let w3 = win.as_weak();
            phone.pick_folder(Box::new(move |tree| {
                let Some(tree) = tree else { return };
                {
                    let mut t = kept::lock(&k);
                    t.state.own.backup_folder = Some(tree);
                    if t.state.own.backup_every == "OFF" {
                        t.state.own.backup_every = "DAILY".into();
                    }
                    let _ = t.save_state();
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        win.invoke_tick();
                    }
                });
            }));
            phone.every(jobs::BACKUP, 360);
        }
        "backup_now" => {
            let r = back_up(
                phone,
                phone.client(),
                &|t, b, n, l, keep| phone.backup_into(t, b, n, l, keep),
                &st.k,
            );
            say(
                win,
                Some(r.map(|_| w("plenty_backups_done")).unwrap_or_else(|e| e)),
            );
        }
        "rc_add_widget" => {
            if !phone.add_widget() {
                say(win, Some(w("rs_widget_by_hand")));
            }
        }
        "meals_on_plan" => {
            let ticks = pages::meals_ticks(&st.t());
            ask_ticks(
                win,
                st,
                "meals",
                &w("rn_meals_on_plan"),
                &w("rn_meals_on_plan_info"),
                ticks,
                &w("rc_use"),
                "",
            );
        }
        "try_sound" => {
            let beep = recipes::json::text_or(
                &st.t().state.settings_of(recipes::settings::TIMERS),
                "sound",
                "beep",
            ) == "beep";
            if phone.try_sound(beep) {
                say(
                    win,
                    Some(pages::playing_words(if beep { "beep" } else { "alarm" })),
                );
            } else {
                say(win, Some(w("rs_try_sound_failed")));
            }
        }
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "camera" => {
            if phone.camera_allowed() {
                phone.open_system("app");
            } else {
                phone.ask("camera");
            }
        }
        "alarms" => phone.open_system("alarms"),
        "full_screen" => phone.open_system("full_screen"),
        "dnd" => phone.open_system("notification_policy"),
        "android_permissions" => phone.open_system("app"),
        "app_lock" => {
            let lock = st.t().state.lock.clone();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "bin" => {
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        "shop_empty" => {
            let body = pages::empty_list_words(&st.t());
            confirm(
                win,
                st,
                "shop_empty",
                &w("rs_shop_empty_here"),
                &body,
                &w("rs_shop_empty_here"),
                &w("cancel"),
                true,
            );
        }
        "ha_forget" => confirm(
            win,
            st,
            "ha_forget",
            &w("rs_ha_forget"),
            &w("rs_ha_forget_info"),
            &w("rs_ha_forget"),
            &w("cancel"),
            true,
        ),
        "restock" => confirm(
            win,
            st,
            "restock",
            &w("rc_shop_restock_title"),
            &w("rc_shop_restock_body"),
            &w("rc_shop_restock_open"),
            &w("rc_close"),
            false,
        ),
        other => {
            let app = st.ctx().app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

/// A page row tapped: Cooking history opens as a screen of the app's, in place of a page.
fn opened_own_screen(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) -> bool {
    let Some(top) = st.nav.stack.last().cloned() else {
        return false;
    };
    if top == pages::HISTORY {
        st.nav.back();
        forms::open_history(win, st, phone);
        return true;
    }
    false
}

fn wire_settings(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_open_settings, || {
        let mut s = st_mut!(st);
        s.nav = Nav::default();
        show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_settings_back, || {
        let mut s = st_mut!(st);
        if s.nav.back() {
            show_settings(&win, &s, phone.as_ref());
        } else {
            screens::words(&win, &mut s);
            screens::show_main(&win, &mut s, phone.as_ref());
            win.set_screen(0);
        }
    });
    on!(win, st, phone, on_settings_searched, |q| {
        let mut s = st_mut!(st);
        s.nav.query = q.to_string();
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_toggled, |sec, r, _on| {
        let mut s = st_mut!(st);
        let cx = s.ctx();
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        if let Some(row) = row {
            if let Tapped::Set(k, v) = s.nav.tap(&row) {
                set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row));
            }
        }
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_tapped, |sec, r| {
        let mut s = st_mut!(st);
        let cx = s.ctx();
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        let Some(row) = row else { return };
        match s.nav.tap(&row) {
            Tapped::Opened => {
                if opened_own_screen(&win, &mut s, phone.as_ref()) {
                    return;
                }
                let privacy = s.nav.stack.last().map(String::as_str) == Some(ids::PRIVACY);
                if privacy
                    && s.t().state.shared.ask_about_screenshots()
                    && !phone.can_notice_screenshots()
                {
                    s.ss_back = 1;
                    win.set_screen(9);
                }
            }
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_index(chosen as i32);
                win.set_choice_options(strings(options));
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row)),
            Tapped::Action(id) => {
                if !othersync::row_action(&win, &mut s, phone.as_ref(), &id, r as usize) {
                    settings_action(&win, &mut s, phone.as_ref(), &id)
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0): answered as they were before
            Tapped::Move(m) => settings_action(&win, &mut s, phone.as_ref(), m.id()),
            Tapped::Open(url) => phone.open_link(&url),
            // Settings › Plenty Connect's Join Plenty Connect: the one join flow (Plenty Core 0.33.0)
            Tapped::Join => {
                drop(s);
                open_join(&win, &st, &phone);
                return;
            }
            Tapped::Colour => {
                if let Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = row.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            Tapped::Nothing => {}
        }
        if win.get_screen() == 1 && win.get_dialog() == 0 {
            show_settings(&win, &s, phone.as_ref());
        }
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        wire_colour(win, move |key, c| {
            if let Some(win) = w2.upgrade() {
                let Ok(mut s) = st2.try_borrow_mut() else {
                    return;
                };
                set_value(
                    &win,
                    &mut s,
                    phone2.as_ref(),
                    key,
                    &Value::Int(i64::from(c)),
                    None,
                );
                show_settings(&win, &s, phone2.as_ref());
            }
        });
    }
    on!(win, st, phone, on_bin_restored, |i| {
        let s = st_mut!(st);
        let id = s
            .t()
            .bin()
            .unwrap_or_default()
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .map(|b| b.recipe.id.clone());
        if let Some(id) = id {
            let r = {
                let mut t = s.t();
                recipes_logic::act::bring_back(&mut t, phone.as_ref(), &id)
            };
            if r.is_err() {
                say(&win, Some(w("plenty_bin_restore_failed")));
            }
        }
        show_bin(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_bin_emptied, || {
        let mut s = st_mut!(st);
        confirm(
            &win,
            &mut s,
            "empty_bin",
            &w("plenty_bin_empty"),
            &w("plenty_bin_empty_sure"),
            &w("plenty_bin_empty"),
            &w("cancel"),
            true,
        );
    });
    on!(win, st, phone, on_bin_use_toggled, |on| {
        let mut s = st_mut!(st);
        if on {
            let mut t = s.t();
            t.state.shared.use_bin = true;
            let _ = t.save_state();
            drop(t);
            show_bin(&win, &s, phone.as_ref());
        } else {
            let (title, body, button, cancel) = plenty_ui::bin::turn_off();
            confirm(
                &win, &mut s, "bin_off", &title, &body, &button, &cancel, true,
            );
            win.set_bin_use(true);
        }
    });
    on!(win, st, phone, on_bin_export, || {
        let s = st_mut!(st);
        let text = serde_json::Value::Array(
            s.t()
                .bin()
                .unwrap_or_default()
                .iter()
                .map(|b| serde_json::Value::Object(b.to_json()))
                .collect(),
        )
        .to_string();
        phone.save_file(
            "plenty-recipes-bin.json",
            "application/json",
            text.into_bytes(),
            Box::new(|_| {}),
        );
    });
    // a file or a code handed back from a picker
    on!(win, st, phone, on_file_in, |tag| {
        let mut s = st_mut!(st);
        let tag = tag.to_string();
        if let Some(code) = tag.strip_prefix("join:") {
            start_join(&win, &mut s, phone.as_ref(), code);
            return;
        }
        forms::file_in(&win, &mut s, phone.as_ref(), &tag);
    });
}

fn wire_start(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_fo_start, || {
        let mut s = st_mut!(st);
        {
            let mut t = s.t();
            let _ = recipes_logic::act::welcomed(&mut t);
        }
        screens::go_tab(&win, &mut s, phone.as_ref(), 0);
    });
    on!(win, st, phone, on_fo_backup, || {
        let w3 = win.as_weak();
        phone.pick_file(
            "*/*",
            Box::new(move |got| {
                if let Some(got) = got {
                    hand_in(&w3, "first:", vec![got]);
                }
            }),
        );
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        win.on_fo_join(move || {
            if let Some(win) = w2.upgrade() {
                open_join(&win, &st2, &phone2);
            }
        });
    }
    on!(win, st, phone, on_fo_link_pressed, || {
        phone.open_link(plenty_ui::first_open::PRIVACY_URL);
    });
    // Help's More help on the web, and Send feedback's Email it and Report on GitHub (Plenty Core 0.33.0)
    on!(win, st, phone, on_help_web, || {
        let app = st.borrow().ctx().app;
        if let Some(plenty_ui::actions::Do::Open(url)) =
            plenty_ui::actions::action("help_web", &app, &phone.android())
        {
            phone.open_link(&url);
        }
    });
    on!(
        win,
        st,
        phone,
        on_feedback_send,
        |email, message, details| {
            let app = st.borrow().ctx().app;
            let form = plenty_ui::feedback::Form::new(&app, &phone.feedback_details());
            let link = if email {
                form.email(message.as_str(), details)
            } else {
                form.github(message.as_str(), details)
            };
            match link {
                Some(l) => phone.open_link(&l),
                None => say(&win, Some(w("plenty_core_feedback_empty"))),
            }
        }
    );
    on!(win, st, phone, on_join_back, || {
        let mut s = st_mut!(st);
        let welcomed = s.t().state.welcomed;
        if welcomed {
            s.nav = Nav::default();
            s.nav.open(ids::CONNECT);
            show_settings(&win, &s, phone.as_ref());
            win.set_screen(1);
        } else {
            win.set_screen(2);
        }
    });
    on!(win, st, phone, on_join_pressed, || {
        let mut s = st_mut!(st);
        let Some(link) = s.join_link.clone() else {
            return;
        };
        if win.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            let welcomed = s.t().state.welcomed;
            if welcomed {
                s.nav = Nav::default();
                s.nav.open(ids::CONNECT);
                show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            } else {
                {
                    let mut t = s.t();
                    let _ = recipes_logic::act::welcomed(&mut t);
                }
                screens::go_tab(&win, &mut s, phone.as_ref(), 0);
            }
            return;
        }
        let name = win.get_j_name().trim().to_string();
        let given = if win.get_j_locked() || name.is_empty() {
            None
        } else {
            Some(name)
        };
        show_join(&win, &link, None, &plenty_ui::join::State::Joining);
        join(&win, phone.as_ref(), link, given, false);
    });
    on!(win, st, phone, on_synced, || {
        let s = st_mut!(st);
        let m = s.t().state.own.sync_minutes;
        phone.every(jobs::SYNC, m);
        phone.run_job(jobs::SYNC, true);
    });
    on!(win, st, phone, on_tick, || {
        if let Ok(mut s) = st.try_borrow_mut() {
            if win.get_menu() == 0 && win.get_dialog() == 0 {
                refresh(&win, &mut s, phone.as_ref());
            }
        }
    });
    // App lock
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        let phone3 = phone.clone();
        wire_lock(
            win,
            move || st_get.borrow().t().state.lock.clone(),
            move |lock, outcome| {
                let Ok(s) = st_put.try_borrow() else { return };
                {
                    let mut t = s.t();
                    t.state.lock = lock;
                    let _ = t.save_state();
                }
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, phone3.as_ref());
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone2 = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                let Ok(mut s) = st_life.try_borrow_mut() else {
                    return;
                };
                if back {
                    let lock = s.t().state.lock.clone();
                    if !win.get_lock_shown() && lock.locks(now) {
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lock);
                        return;
                    }
                    {
                        let mut t = s.t();
                        let _ = recipes_logic::timers::catch_up(&mut t, phone2.as_ref());
                    }
                    if win.get_screen() == 11 {
                        recipe::cooking_screen(&s, phone2.as_ref(), true);
                    }
                    if win.get_dialog() == 0 && win.get_menu() == 0 {
                        refresh(&win, &mut s, phone2.as_ref());
                    }
                    drop(s);
                    camera_answered(phone2.as_ref());
                    opened_again(&win, &st_life, &phone2);
                } else {
                    // the screen goes back to normal the moment Cooking isn't in front
                    if win.get_screen() == 11 {
                        recipe::cooking_screen(&s, phone2.as_ref(), false);
                    }
                    if !win.get_lock_shown() {
                        let mut t = s.t();
                        t.state.lock.left(now);
                        let _ = t.save_state();
                    }
                }
            }));
        });
    }
    on!(win, st, phone, on_check_screenshot, || {
        let ask = st.borrow().t().state.shared.ask_about_screenshots();
        if !ask || !phone.screenshot_tried() {
            return;
        }
        let Ok(mut s) = st.try_borrow_mut() else {
            return;
        };
        s.ss_back = win.get_screen();
        win.set_screen(9);
    });
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(s) = st.try_borrow() else { return };
            let hide = {
                let mut t = s.t();
                t.state.shared.answer_screenshots(allow);
                let _ = t.save_state();
                t.state.shared.hide_screens
            };
            phone.secure_screen(hide);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show_settings(&win, &s, phone.as_ref());
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    /// Every word the app and its logic ask for by name is there (Recipes' own, or Plenty Core's).
    #[test]
    fn every_word_asked_for_is_there() {
        let sources = [
            include_str!("lib.rs"),
            include_str!("screens.rs"),
            include_str!("recipe.rs"),
            include_str!("forms.rs"),
            include_str!("othersync.rs"),
            include_str!("../../logic/src/act.rs"),
            include_str!("../../logic/src/connect.rs"),
            include_str!("../../logic/src/data.rs"),
            include_str!("../../logic/src/pages.rs"),
            include_str!("../../logic/src/scan.rs"),
            include_str!("../../logic/src/shop.rs"),
            include_str!("../../logic/src/timers.rs"),
            include_str!("../../logic/src/views.rs"),
            include_str!("../../logic/src/web.rs"),
            include_str!("../../logic/src/widgets.rs"),
            include_str!("../../logic/src/pdf.rs"),
        ];
        let mut missing = Vec::new();
        for s in sources {
            for call in ["w(\"", "fill(\"", "count(\""] {
                for (at, _) in s.match_indices(call) {
                    let before = s.get(..at).and_then(|b| b.chars().last());
                    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                        continue;
                    }
                    let part = s.get(at + call.len()..).unwrap_or("");
                    let key: String = part
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    let known = recipes::words::has(&key)
                        || recipes::words::has(&format!("{key}#one"))
                        || plenty_ui::words::has(&key);
                    if !key.is_empty() && !known {
                        missing.push(key);
                    }
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "missing words: {missing:?}");
    }
}
