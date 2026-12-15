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
        b"fake".to_vec()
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
    fn log(&self, line: &str) {
        self.logged.borrow_mut().push(line.into());
    }
}
