//! Cooking timers on the phone (handover §5.7, §6.4, §8): each running timer is an exact alarm through Plenty Core's
//! `alarm` (set all at once: a stopped one is gone from the plan), ringing like an alarm through `ring` (the alarm
//! stream, through silent and Do Not Disturb, over the lock screen, +1 min and Stop, for Keep ringing's minutes),
//! set again after a restart, a time change or the update itself. The Running timers notification counts down by
//! itself and has Pause (or Carry on), +1 min and Stop for the soonest timer. 0.20.4's channel ids are kept.

use crate::phone::Notice;
use plenty_shell::alarm::{Event, Ring, Vibration};
use recipes::json;
use recipes::settings::TIMERS;
use recipes::timers::{self as rules, Timer};

use crate::keep::{Kept, Problem};
use crate::phone::{Ids, Phone};
use crate::w;

/// The running timers' channel (0.20.4's id).
pub const CHANNEL_RUNNING: &str = "timers";
/// The timers going off channel (0.20.4's id).
pub const CHANNEL_RINGING: &str = "ringing";
/// The Running timers notification's number.
pub const NOTICE_ID: i32 = 4201;
/// A timer's ring id: this, then the timer's id.
pub const RING: &str = "timer:";
/// A notification button: this, then `pause:`, `resume:`, `minute:` or `stop:` and the timer's id.
pub const BUTTON: &str = "timer:";
/// Where the notification and the ring open the app: cooking (or the recipes when nothing's cooking).
pub const OPEN: &str = "cooking";

/// A timer's ring, from its settings.
fn ring_of(t: &Timer, k: &Kept, phone: &dyn Phone) -> Ring {
    let p = k.state.settings_of(TIMERS);
    let sound = if json::text_or(&p, "sound", "beep") == "beep" {
        phone.beep_sound()
    } else {
        String::new()
    };
    let vibration = if json::flag(&p, "vibrate") {
        Vibration::new(
            &[0, 500, 400, 500, 400, 500, 1200],
            &[0, 255, 0, 255, 0, 255, 0],
        )
        .unwrap_or_else(|_| Vibration::none())
    } else {
        Vibration::none()
    };
    let mut r = Ring::new(&format!("{RING}{}", t.id), t.ends_at);
    r.title = t.title();
    r.text = w("rc_times_up");
    r.snooze = w("rn_add_minute");
    r.stop = w("rn_stop");
    r.sound = sound;
    r.vibration = vibration;
    r.stop_after_min = u32::try_from(json::int(&p, "ring_for")).unwrap_or(0);
    r.background = crate::BAR;
    r.accent = crate::ACCENT;
    r.channel = CHANNEL_RINGING.into();
    r.open = OPEN.into();
    r
}

/// Every running timer's ring.
pub fn rings(k: &Kept, phone: &dyn Phone) -> Vec<Ring> {
    let now = phone.now();
    k.state
        .timers
        .iter()
        .filter(|t| t.running && t.ends_at > now)
        .map(|t| ring_of(t, k, phone))
        .collect()
}

/// The Running timers notification, or None when nothing is running or paused.
pub fn notice(k: &Kept, now: i64) -> Option<Notice> {
    let r = rules::running(&k.state.timers, now)?;
    let soonest = k.state.timers.iter().find(|t| t.id == r.id)?;
    Some(Notice {
        id: NOTICE_ID,
        channel: CHANNEL_RUNNING.into(),
        title: r.title,
        text: r.text,
        actions: r
            .buttons
            .into_iter()
            .map(|(a, words)| (format!("{BUTTON}{a}:{}", r.id), words))
            .collect(),
        ongoing: true,
        clock: soonest.running.then_some((r.ends_at, true)),
        open: OPEN.into(),
        silent: true,
    })
}

/// After any change: kept, every ring set again, the notification shown (or taken away).
pub fn changed(k: &mut Kept, phone: &dyn Phone) -> Result<(), Problem> {
    k.save_state()?;
    phone.plan_rings(&rings(k, phone));
    match notice(k, phone.now()) {
        Some(n) => phone.show(&n),
        None => phone.hide(NOTICE_ID),
    }
    Ok(())
}

/// Starts a timer of `seconds` ("Step 2"). Returns it.
pub fn start(
    k: &mut Kept,
    phone: &dyn Phone,
    seconds: i64,
    label: &str,
    recipe_id: &str,
    step: i64,
) -> Result<Timer, Problem> {
    let t = Timer::start(
        &Ids::of(phone).next(),
        seconds,
        label,
        recipe_id,
        step,
        phone.now(),
    );
    k.state.timers.push(t.clone());
    changed(k, phone)?;
    Ok(t)
}

fn with(
    k: &mut Kept,
    phone: &dyn Phone,
    id: &str,
    f: impl FnOnce(&mut Timer, i64),
) -> Result<(), Problem> {
    let now = phone.now();
    if let Some(t) = k.state.timers.iter_mut().find(|t| t.id == id) {
        f(t, now);
    }
    changed(k, phone)
}

/// Pause.
pub fn pause(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<(), Problem> {
    with(k, phone, id, |t, now| t.pause(now))
}

/// Carry on.
pub fn resume(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<(), Problem> {
    with(k, phone, id, |t, now| t.resume(now))
}

/// +1 min (a ringing one stops ringing and carries on with a minute).
pub fn add_minute(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<(), Problem> {
    let was_rung = k.state.timers.iter().any(|t| t.id == id && t.rang);
    with(k, phone, id, |t, now| t.add_minute(now))?;
    if was_rung {
        phone.stop_ringing();
    }
    Ok(())
}

/// Stop: the timer goes (and stops ringing if it was).
pub fn stop(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<(), Problem> {
    let was_rung = k.state.timers.iter().any(|t| t.id == id && t.rang);
    k.state.timers.retain(|t| t.id != id);
    changed(k, phone)?;
    if was_rung {
        phone.stop_ringing();
    }
    Ok(())
}

/// Timers that have rung and not yet been stopped ("Time's up" cards in the bar).
pub fn rung(k: &Kept) -> Vec<&Timer> {
    k.state.timers.iter().filter(|t| t.rang).collect()
}

/// Running timers whose time has passed while nothing heard it (the app was closed): marked rung.
pub fn catch_up(k: &mut Kept, phone: &dyn Phone) -> Result<bool, Problem> {
    let now = phone.now();
    let mut any = false;
    for t in k
        .state
        .timers
        .iter_mut()
        .filter(|t| t.running && t.ends_at <= now)
    {
        t.finished();
        any = true;
    }
    if any {
        changed(k, phone)?;
    }
    Ok(any)
}

/// Plenty Core's alarm events for the timers' rings. Returns whether anything changed.
pub fn event(k: &mut Kept, phone: &dyn Phone, e: &Event) -> Result<bool, Problem> {
    let id_of = |ring: &str| ring.strip_prefix(RING).map(str::to_string);
    match e {
        Event::Fired { id } | Event::Missed { id, .. } | Event::TimedOut { id } => {
            let Some(tid) = id_of(id) else {
                return Ok(false);
            };
            if let Some(t) = k.state.timers.iter_mut().find(|t| t.id == tid) {
                t.finished();
            }
            changed(k, phone)?;
            Ok(true)
        }
        Event::Snooze { id } => {
            let Some(tid) = id_of(id) else {
                return Ok(false);
            };
            add_minute(k, phone, &tid)?;
            Ok(true)
        }
        Event::Stop { id } => {
            let Some(tid) = id_of(id) else {
                return Ok(false);
            };
            k.state.timers.retain(|t| t.id != tid);
            changed(k, phone)?;
            Ok(true)
        }
        Event::Reset { .. } => {
            catch_up(k, phone)?;
            changed(k, phone)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// A Running timers notification button (`timer:pause:<id>`…). Returns whether it was one.
pub fn button(k: &mut Kept, phone: &dyn Phone, action: &str) -> Result<bool, Problem> {
    let Some(rest) = action.strip_prefix(BUTTON) else {
        return Ok(false);
    };
    let Some((what, id)) = rest.split_once(':') else {
        return Ok(false);
    };
    match what {
        "pause" => pause(k, phone, id)?,
        "resume" => resume(k, phone, id)?,
        "minute" => add_minute(k, phone, id)?,
        "stop" => stop(k, phone, id)?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// A timer in the top bar: its name, the countdown ("4:58"), and whether it's running or rung.
pub fn shown(t: &Timer, now: i64) -> (String, String) {
    (t.title(), recipes::durations::clock(t.left_now(now)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn start_pause_ring_add_a_minute_and_stop() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_000_000, None);
        let t = start(&mut k, &f, 600, "Step 2", "r1", 1).unwrap();
        assert_eq!(f.rings.borrow().len(), 1);
        assert_eq!(f.rings.borrow()[0].at, 1_000_000 + 600_000);
        let n = notice(&k, 1_000_000).unwrap();
        assert_eq!(n.title, "Step 2");
        assert_eq!(n.actions.len(), 3);
        assert_eq!(n.actions[0].0, format!("timer:pause:{}", t.id));
        assert!(button(&mut k, &f, &format!("timer:pause:{}", t.id)).unwrap());
        assert!(f.rings.borrow().is_empty(), "a paused timer doesn't ring");
        assert!(notice(&k, 1_000_000).unwrap().clock.is_none());
        resume(&mut k, &f, &t.id).unwrap();
        event(
            &mut k,
            &f,
            &Event::Fired {
                id: format!("timer:{}", t.id),
            },
        )
        .unwrap();
        assert_eq!(rung(&k).len(), 1);
        assert!(f.hidden.get(), "nothing running: the notification goes");
        event(
            &mut k,
            &f,
            &Event::Snooze {
                id: format!("timer:{}", t.id),
            },
        )
        .unwrap();
        assert!(rung(&k).is_empty());
        assert_eq!(f.rings.borrow().len(), 1);
        stop(&mut k, &f, &t.id).unwrap();
        assert!(k.state.timers.is_empty() && f.rings.borrow().is_empty());
        // one running when the phone restarted, already past: it's rung
        start(&mut k, &f, 60, "", "", -1).unwrap();
        f.now.set(2_000_000);
        event(
            &mut k,
            &f,
            &Event::Reset {
                why: plenty_shell::alarm::Reset::Boot,
            },
        )
        .unwrap();
        assert_eq!(rung(&k).len(), 1);
        assert_eq!(
            shown(rung(&k)[0], 2_000_000),
            ("Timer".to_string(), "0:00".to_string())
        );
    }
}
