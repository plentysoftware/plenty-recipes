//! Cooking timers (0.20.4's `CookTimers`): each timer's sums (time left, Pause, Carry on, +1 min, Time's up), the
//! running-timers notification's words and buttons (handover §6.4), Keep ringing's choices, and 0.20.4's running
//! timers carried across the update (prefs `plenty_recipes_timers`, `list`) so one running while 0.21.0 installs
//! still rings. Ringing itself is Plenty Core's shell (`alarm`, `ring`).

use serde_json::{json, Value};

use crate::json::{self, Obj};
use crate::words::{fill, w};

/// A timer. `ends_at` is when a running one ends on the wall clock; `left` what's left while paused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer {
    /// Its id.
    pub id: String,
    /// What it's for ("Step 2"), or "" for a plain timer.
    pub label: String,
    /// How long it was set for, in ms (+1 min adds to it).
    pub total: i64,
    /// When a running one ends (ms since 1970).
    pub ends_at: i64,
    /// What's left while paused, in ms.
    pub left: i64,
    /// Running (not paused or rung).
    pub running: bool,
    /// The recipe it's for.
    pub recipe_id: String,
    /// The step it's for, or -1.
    pub step: i64,
    /// Rang: it stays at 0, "Time's up", until stopped or given another minute.
    pub rang: bool,
}

impl Timer {
    /// A new running timer of `seconds`, from `now`.
    pub fn start(
        id: &str,
        seconds: i64,
        label: &str,
        recipe_id: &str,
        step: i64,
        now: i64,
    ) -> Timer {
        let ms = seconds * 1000;
        Timer {
            id: id.to_string(),
            label: label.to_string(),
            total: ms,
            ends_at: now + ms,
            left: ms,
            running: true,
            recipe_id: recipe_id.to_string(),
            step,
            rang: false,
        }
    }

    /// What's left now, in ms.
    pub fn left_now(&self, now: i64) -> i64 {
        if self.running {
            (self.ends_at - now).max(0)
        } else {
            self.left
        }
    }

    /// Pause.
    pub fn pause(&mut self, now: i64) {
        self.left = self.left_now(now);
        self.running = false;
    }

    /// Carry on.
    pub fn resume(&mut self, now: i64) {
        self.ends_at = now + self.left;
        self.running = true;
        self.rang = false;
    }

    /// +1 min: a running one ends a minute later, a paused one has a minute more, and a rung one carries on with a
    /// minute (0.20.4's ringing +1 min: Carry on, then a minute).
    pub fn add_minute(&mut self, now: i64) {
        self.total += 60_000;
        if self.running {
            self.ends_at = self.ends_at.max(now) + 60_000;
        } else if self.rang {
            self.rang = false;
            self.running = true;
            self.ends_at = now + 60_000;
            self.left = 60_000;
        } else {
            self.left += 60_000;
        }
    }

    /// Rang.
    pub fn finished(&mut self) {
        self.running = false;
        self.left = 0;
        self.rang = true;
    }

    /// Its name for people: its label, else "Timer".
    pub fn title(&self) -> String {
        if self.label.trim().is_empty() {
            w("rc_timer")
        } else {
            self.label.clone()
        }
    }

    /// As 0.20.4 keeps it.
    pub fn to_json(&self) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), json!(self.id));
        o.insert("label".into(), json!(self.label));
        o.insert("total".into(), json!(self.total));
        o.insert("endsAt".into(), json!(self.ends_at));
        o.insert("left".into(), json!(self.left));
        o.insert("running".into(), json!(self.running));
        o.insert("recipe".into(), json!(self.recipe_id));
        o.insert("step".into(), json!(self.step));
        o.insert("rang".into(), json!(self.rang));
        o
    }

    /// From 0.20.4 (its running-clock end, `endsElapsed` and `boot`, doesn't survive a new app's first start: the
    /// wall-clock end is used, as 0.20.4 did after a restart).
    pub fn from_json(o: &Obj) -> Option<Timer> {
        let id = json::text(o, "id");
        if id.is_empty() || !o.contains_key("total") {
            return None;
        }
        Some(Timer {
            id,
            label: json::text(o, "label"),
            total: json::long_or(o, "total", 0),
            ends_at: json::long_or(o, "endsAt", 0),
            left: json::long_or(o, "left", 0),
            running: json::flag(o, "running"),
            recipe_id: json::text(o, "recipe"),
            step: json::int_or(o, "step", -1),
            rang: json::flag(o, "rang"),
        })
    }
}

/// 0.20.4's running timers (the `list` value of prefs `plenty_recipes_timers`).
pub fn read_list(text: &str) -> Vec<Timer> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_object)
            .filter_map(Timer::from_json)
            .collect(),
        _ => Vec::new(),
    }
}

/// The running-timers notification: its title, words, and which timer its buttons work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    /// "Step 2" for one timer, "3 timers running" for several.
    pub title: String,
    /// The soonest one's name for several, else "Running".
    pub text: String,
    /// When the soonest one ends (its clock counts down by itself).
    pub ends_at: i64,
    /// The timer the buttons work (the soonest).
    pub id: String,
    /// The buttons: (action, words): Pause or Carry on, +1 min, Stop.
    pub buttons: Vec<(String, String)>,
}

/// The notification for the running (and paused) timers, or `None` when there are none.
pub fn running(timers: &[Timer], now: i64) -> Option<Running> {
    let live: Vec<&Timer> = timers
        .iter()
        .filter(|t| !t.rang && (t.running && t.ends_at > now || !t.running && t.left > 0))
        .collect();
    let soonest = live
        .iter()
        .min_by_key(|t| (!t.running, t.left_now(now)))
        .copied()?;
    let (title, text) = if live.len() > 1 {
        (
            fill("rc_timers_running", &[&live.len().to_string()]),
            soonest.title(),
        )
    } else {
        let state = if soonest.running {
            "rn_timer_running_one"
        } else {
            "rn_timer_paused_one"
        };
        (soonest.title(), w(state))
    };
    let pause = if soonest.running {
        ("pause", w("rn_pause"))
    } else {
        ("resume", w("rn_carry_on"))
    };
    Some(Running {
        title,
        text,
        ends_at: soonest.ends_at,
        id: soonest.id.clone(),
        buttons: vec![
            (pause.0.to_string(), pause.1),
            ("minute".to_string(), w("rn_add_minute")),
            ("stop".to_string(), w("rn_stop")),
        ],
    })
}

/// Keep ringing's choices (`ring_for`, minutes; 0 until stopped).
pub const RING_FOR: [i64; 4] = [0, 1, 5, 10];

/// Extra timer's "How long?": minutes with decimals ("2.5", "1,5"), as seconds; `None` for nothing sensible
/// (0, below a second, more than 48 hours).
pub fn minutes_typed(typed: &str) -> Option<i64> {
    let m: f64 = typed.trim().replace(',', ".").parse().ok()?;
    let s = (m * 60.0).round();
    (1.0..=48.0 * 3600.0).contains(&s).then_some(s as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        let mut t = Timer::start("t", 600, "Step 2", "r1", 1, 1_000);
        assert_eq!(t.left_now(61_000), 540_000);
        t.pause(61_000);
        assert_eq!(t.left_now(999_999), 540_000);
        t.resume(100_000);
        assert_eq!(t.ends_at, 640_000);
        t.add_minute(200_000);
        assert_eq!((t.ends_at, t.total), (700_000, 660_000));
        t.finished();
        assert!(t.rang && !t.running);
        t.add_minute(800_000);
        assert!(t.running && !t.rang);
        assert_eq!(t.ends_at, 860_000);
        assert_eq!(Timer::from_json(&t.to_json()), Some(t.clone()));
        let old = read_list(
            r#"[{"id":"a","label":"","total":60000,"endsAt":5,"left":60000,"running":true,"recipe":"","step":-1,"rang":false,"endsElapsed":99,"boot":3},{"label":"no id"}]"#,
        );
        assert_eq!(old.len(), 1);
        assert_eq!(old[0].title(), "Timer");
        assert_eq!(minutes_typed("2.5"), Some(150));
        assert_eq!(minutes_typed("1,5"), Some(90));
        assert_eq!(minutes_typed("0"), None);
        assert_eq!(minutes_typed("abc"), None);
    }

    #[test]
    fn the_notification() {
        let a = Timer::start("a", 600, "Step 2", "", 1, 0);
        let mut b = Timer::start("b", 60, "", "", -1, 0);
        let one = running(std::slice::from_ref(&a), 1_000).unwrap();
        assert_eq!(
            (one.title.as_str(), one.text.as_str()),
            ("Step 2", "Running")
        );
        assert_eq!(one.buttons[0].1, "Pause");
        let two = running(&[a.clone(), b.clone()], 1_000).unwrap();
        assert_eq!(two.title, "2 timers running");
        assert_eq!((two.text.as_str(), two.id.as_str()), ("Timer", "b"));
        b.pause(1_000);
        let paused = running(std::slice::from_ref(&b), 1_000).unwrap();
        assert_eq!(
            paused.buttons[0],
            ("resume".to_string(), "Carry on".to_string())
        );
        b.finished();
        assert!(running(&[b], 1_000).is_none());
        assert!(running(&[], 0).is_none());
    }
}
