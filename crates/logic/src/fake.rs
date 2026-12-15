//! A pretend phone for tests: a clock that can be moved, a folder, and what was asked of it.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use crate::phone::Phone;

/// The pretend phone.
pub struct Fake {
    /// Now (ms).
    pub now: Cell<i64>,
    /// The app's folder.
    pub dir: Option<PathBuf>,
    /// Jobs asked for.
    pub jobs: RefCell<Vec<String>>,
    /// Times the widget was drawn again.
    pub widgets: Cell<usize>,
    /// Log lines.
    pub logged: RefCell<Vec<String>>,
    /// The rings set last.
    pub rings: RefCell<Vec<plenty_shell::alarm::Ring>>,
    /// Notifications shown.
    pub shown: RefCell<Vec<crate::phone::Notice>>,
    /// A notification was taken away.
    pub hidden: Cell<bool>,
    /// The shortcuts set last (their ids).
    pub shortcuts: RefCell<Vec<String>>,
}

impl Fake {
    /// A phone in Brisbane at `now`, with `dir` as its app folder.
    pub fn new(now: i64, dir: Option<PathBuf>) -> Fake {
        Fake {
            now: Cell::new(now),
            dir,
            jobs: RefCell::new(Vec::new()),
            widgets: Cell::new(0),
            logged: RefCell::new(Vec::new()),
            rings: RefCell::new(Vec::new()),
            shown: RefCell::new(Vec::new()),
            hidden: Cell::new(false),
            shortcuts: RefCell::new(Vec::new()),
        }
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
    fn zone(&self) -> String {
        "Australia/Brisbane".into()
    }
    fn seed(&self) -> Vec<u8> {
        // a different seed each time, so ids made in the same millisecond differ
        let n = self.logged.borrow().len() + self.jobs.borrow().len() + self.shown.borrow().len();
        let mut s = b"fake".to_vec();
        s.extend_from_slice(&n.to_le_bytes());
        s.extend_from_slice(&self.widgets.get().to_le_bytes());
        s.extend_from_slice(
            &COUNTER
                .with(|c| {
                    let v = c.get() + 1;
                    c.set(v);
                    v
                })
                .to_le_bytes(),
        );
        s
    }
    fn app_dir(&self) -> Option<PathBuf> {
        self.dir.clone()
    }
    fn widgets_changed(&self) {
        self.widgets.set(self.widgets.get() + 1);
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.into());
    }
    fn show(&self, n: &crate::phone::Notice) {
        self.hidden.set(false);
        self.shown.borrow_mut().push(n.clone());
    }
    fn hide(&self, _id: i32) {
        self.hidden.set(true);
    }
    fn plan_rings(&self, rings: &[plenty_shell::alarm::Ring]) {
        *self.rings.borrow_mut() = rings.to_vec();
    }
    fn set_shortcuts(&self, list: &[plenty_shell::shortcut::Shortcut]) {
        *self.shortcuts.borrow_mut() = list.iter().map(|s| s.id.clone()).collect();
    }
    fn log(&self, line: &str) {
        self.logged.borrow_mut().push(line.into());
    }
}

thread_local! {
    static COUNTER: Cell<u64> = const { Cell::new(0) };
}
