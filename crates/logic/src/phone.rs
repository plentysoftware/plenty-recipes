//! What Recipes' logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell; in
//! tests, `fake` answers and remembers what was asked. Everything has a harmless default.

use std::cell::Cell;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

/// The phone, as Recipes' logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// Random bytes for new ids (the shell's random source; tests give fixed ones).
    fn seed(&self) -> Vec<u8>;
    /// The app's own folder (holding 0.20.4's `files/` and `shared_prefs/`), or None on a computer.
    fn app_dir(&self) -> Option<PathBuf>;
    /// Where the Rust app keeps its store and photos (`files/rust` in the app's folder on the phone).
    fn data_dir(&self) -> Option<PathBuf> {
        self.app_dir().map(|d| d.join("files").join("rust"))
    }
    /// Draws the Today widget again.
    fn widgets_changed(&self) {}
    /// Runs a background job soon (a sync after a change), on a network when `network`.
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job in `secs` seconds.
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Runs a background job every `minutes` (0: stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Shows a notification (the running timers', the scan's).
    fn show(&self, _notice: &Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Whether Recipes may show notifications at all.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Sets every timer's ring at once (Plenty Core's `alarm::plan`): an empty list cancels them all.
    fn plan_rings(&self, _rings: &[plenty_shell::alarm::Ring]) {}
    /// Stops the ringing (a timer stopped from the app or its notification).
    fn stop_ringing(&self) {}
    /// The kitchen timer beep's address inside the app (`android.resource://…/raw/rc_beep`), or "".
    fn beep_sound(&self) -> String {
        String::new()
    }
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self, _list: &[plenty_shell::shortcut::Shortcut]) {}
    /// The phone's country ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// Whether the phone shows the 24-hour clock (None: not known).
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// A line in the phone's log: ids and counts only, never a recipe's words.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// Today, on the phone.
pub fn today(phone: &dyn Phone) -> jiff::civil::Date {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).date())
        .unwrap_or_default()
}

/// New ids (UUIDs, as 0.20.4's) from the phone's random source: each one the SHA-256 of the seed, the moment and a
/// count, so two ids are never the same.
pub struct Ids {
    seed: Vec<u8>,
    n: Cell<u64>,
}

impl Ids {
    /// Ids from the phone.
    pub fn of(phone: &dyn Phone) -> Ids {
        let mut seed = phone.seed();
        seed.extend_from_slice(&phone.now().to_le_bytes());
        Ids::new(seed)
    }

    /// Ids from a seed taken earlier (work on another thread).
    pub fn new(seed: Vec<u8>) -> Ids {
        Ids {
            seed,
            n: Cell::new(0),
        }
    }

    fn bytes(&self) -> [u8; 16] {
        let n = self.n.get() + 1;
        self.n.set(n);
        let mut h = Sha256::new();
        h.update(&self.seed);
        h.update(n.to_le_bytes());
        let d = h.finalize();
        let mut b = [0u8; 16];
        for (o, i) in b.iter_mut().zip(d.iter()) {
            *o = *i;
        }
        b
    }

    /// A new UUID.
    pub fn next(&self) -> String {
        recipes::ids::uuid(self.bytes())
    }

    /// A new photo name ("3f9c2a1b-7d4.jpg").
    pub fn photo(&self) -> String {
        recipes::ids::photo_name(self.bytes())
    }
}

/// A notification with more to it (Plenty Core's `notify::Notice` on the phone): the running timers', the scan's.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// Its channel.
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// Up to three buttons: (its id, its words).
    pub actions: Vec<(String, String)>,
    /// It stays until the app takes it away.
    pub ongoing: bool,
    /// A clock in it that keeps time by itself: (the moment, counting down to it if true).
    pub clock: Option<(i64, bool)>,
    /// The place a tap opens.
    pub open: String,
    /// No sound or buzz.
    pub silent: bool,
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
    /// Sync with your other devices and the folder.
    pub const OTHER: &str = "other_sync";
    /// Drawing the Today widget.
    pub const WIDGETS: &str = "widgets";
    /// Reading a scan's pages (the long job).
    pub const SCAN: &str = "scan";
}
