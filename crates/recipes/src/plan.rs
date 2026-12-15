//! The meal plan (0.20.4's Plan tab and `PlanDialogs`): weeks from Format's first day ("14 – 20 December"), each
//! day's meals in the day's order, Meals on the plan (handover §6.5), Tonight, moving a meal, and what happens to
//! meals when their recipe goes.

use jiff::civil::{Date, Weekday};

use crate::recipe::{slot, PlanEntry, Recipe};
use crate::words::{fill, w};

/// The week holding `day`, starting on `first` (Format's first day of the week): its seven days.
pub fn week_of(day: Date, first: Weekday) -> [Date; 7] {
    let back = i64::from(day.weekday().since(first));
    let start = day.checked_sub(jiff::Span::new().days(back)).unwrap_or(day);
    let mut out = [start; 7];
    for (i, d) in out.iter_mut().enumerate() {
        *d = start
            .checked_add(jiff::Span::new().days(i as i64))
            .unwrap_or(start);
    }
    out
}

/// The week before or after (`by` weeks).
pub fn shift(start: Date, by: i64) -> Date {
    start
        .checked_add(jiff::Span::new().days(7 * by))
        .unwrap_or(start)
}

fn month(d: Date) -> String {
    w(&format!("rn_month_{}", d.month()))
}

/// A week in words: "14 – 20 December", across months "29 December – 4 January"; across years the years too.
///
/// ```
/// let d = jiff::civil::date(2026, 12, 14);
/// let week = recipes::plan::week_of(d, jiff::civil::Weekday::Monday);
/// assert_eq!(recipes::plan::week_words(&week), "14 – 20 December");
/// ```
pub fn week_words(week: &[Date; 7]) -> String {
    let (a, b) = (week[0], week[6]);
    if a.year() != b.year() {
        fill(
            "rn_week_two_years",
            &[
                &a.day().to_string(),
                &month(a),
                &a.year().to_string(),
                &b.day().to_string(),
                &month(b),
                &b.year().to_string(),
            ],
        )
    } else if a.month() != b.month() {
        fill(
            "rn_week_two_months",
            &[
                &a.day().to_string(),
                &month(a),
                &b.day().to_string(),
                &month(b),
            ],
        )
    } else {
        fill(
            "rn_week_one_month",
            &[&a.day().to_string(), &b.day().to_string(), &month(b)],
        )
    }
}

/// A slot's name ("Dinner").
pub fn slot_name(s: &str) -> String {
    w(match s {
        slot::BREAKFAST => "rc_breakfast",
        slot::LUNCH => "rc_lunch",
        slot::OTHER => "rc_other_meal",
        _ => "rc_dinner",
    })
}

/// Meals on the plan (`plan_breakfast` off, `plan_lunch` on, `plan_other` on; Dinner always).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meals {
    /// Breakfast.
    pub breakfast: bool,
    /// Lunch.
    pub lunch: bool,
    /// Other.
    pub other: bool,
}

impl Default for Meals {
    fn default() -> Meals {
        Meals {
            breakfast: false,
            lunch: true,
            other: true,
        }
    }
}

impl Meals {
    /// The slots Which meal? offers, in the day's order.
    pub fn offered(&self) -> Vec<&'static str> {
        slot::ALL
            .into_iter()
            .filter(|s| match *s {
                slot::BREAKFAST => self.breakfast,
                slot::LUNCH => self.lunch,
                slot::OTHER => self.other,
                _ => true,
            })
            .collect()
    }
}

fn slot_order(s: &str) -> usize {
    slot::ALL.iter().position(|x| *x == s).unwrap_or(2)
}

/// A day's meals in the day's order (a meal in a slot that's turned off still shows).
pub fn day(plan: &[PlanEntry], day: Date) -> Vec<&PlanEntry> {
    let key = day.to_string();
    let mut out: Vec<&PlanEntry> = plan.iter().filter(|e| e.day == key).collect();
    out.sort_by_key(|e| slot_order(&e.slot));
    out
}

/// Tonight: today's dinner from the plan with a recipe, else the last meal today with one.
pub fn tonight<'a>(
    plan: &'a [PlanEntry],
    recipes: &'a [Recipe],
    today: Date,
) -> Option<(&'a PlanEntry, &'a Recipe)> {
    let key = today.to_string();
    let entries: Vec<&PlanEntry> = plan
        .iter()
        .filter(|e| e.day == key && !e.recipe_id.is_empty())
        .collect();
    let e = entries
        .iter()
        .find(|e| e.slot == slot::DINNER)
        .or_else(|| entries.last())?;
    let r = recipes.iter().find(|r| r.id == e.recipe_id)?;
    Some((e, r))
}

/// The recipes on a week's plan, each once (for the week's list).
pub fn week_recipes<'a>(
    plan: &[PlanEntry],
    recipes: &'a [Recipe],
    week: &[Date; 7],
) -> Vec<&'a Recipe> {
    let days: Vec<String> = week.iter().map(Date::to_string).collect();
    let mut out: Vec<&Recipe> = Vec::new();
    for e in plan.iter().filter(|e| days.contains(&e.day)) {
        if let Some(r) = recipes.iter().find(|r| r.id == e.recipe_id) {
            if !out.iter().any(|x| x.id == r.id) {
                out.push(r);
            }
        }
    }
    out
}

/// Moves a meal to another day; one that came from the server goes back up changed.
pub fn move_to(e: &mut PlanEntry, day: Date) {
    e.day = day.to_string();
    if !e.remote.is_empty() {
        e.dirty = true;
    }
}

/// A recipe that's gone (to the bin, or no longer shared): your own meals with it come off the plan; meals that came
/// from the server (your other device's, the household's) aren't yours to take off, so they stay, by its name.
pub fn unplan(plan: &mut Vec<PlanEntry>, recipe_id: &str, name: &str) {
    plan.retain(|e| e.recipe_id != recipe_id || !e.remote.is_empty());
    for e in plan.iter_mut().filter(|e| e.recipe_id == recipe_id) {
        e.recipe_id.clear();
        if e.text.is_empty() {
            e.text = name.to_string();
        }
    }
}

/// A meal's name as shown: its words, else its recipe's name.
pub fn meal_name(e: &PlanEntry, recipes: &[Recipe]) -> String {
    if !e.text.is_empty() {
        return e.text.clone();
    }
    recipes
        .iter()
        .find(|r| r.id == e.recipe_id)
        .map(|r| r.name.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn weeks() {
        let w = week_of(date(2026, 12, 17), Weekday::Monday);
        assert_eq!(w[0], date(2026, 12, 14));
        assert_eq!(week_words(&w), "14 – 20 December");
        let s = week_of(date(2026, 12, 17), Weekday::Sunday);
        assert_eq!(s[0], date(2026, 12, 13));
        let across = week_of(date(2027, 1, 1), Weekday::Tuesday);
        assert_eq!(week_words(&across), "29 December 2026 – 4 January 2027");
        let months = week_of(date(2026, 12, 2), Weekday::Saturday);
        assert_eq!(week_words(&months), "28 November – 4 December");
        assert_eq!(shift(date(2026, 12, 14), -1), date(2026, 12, 7));
    }

    #[test]
    fn meals_tonight_and_unplan() {
        assert_eq!(Meals::default().offered(), ["lunch", "dinner", "other"]);
        assert_eq!(
            Meals {
                breakfast: true,
                lunch: false,
                other: false
            }
            .offered(),
            ["breakfast", "dinner"]
        );
        assert_eq!(slot_name("other"), "Other");
        let recipes = vec![
            Recipe {
                id: "r1".into(),
                name: "Soup".into(),
                ..Recipe::default()
            },
            Recipe {
                id: "r2".into(),
                name: "Toast".into(),
                ..Recipe::default()
            },
        ];
        let mut lunch = PlanEntry::new("m1", "2026-12-15", "lunch");
        lunch.recipe_id = "r2".into();
        let mut dinner = PlanEntry::new("m2", "2026-12-15", "dinner");
        dinner.recipe_id = "r1".into();
        let mut breakfast = PlanEntry::new("m3", "2026-12-15", "breakfast");
        breakfast.text = "Muesli".into();
        let mut theirs = PlanEntry::new("m4", "2026-12-16", "dinner");
        theirs.recipe_id = "r1".into();
        theirs.remote = "dev.x".into();
        let mut plan = vec![dinner, lunch, breakfast, theirs];
        let (e, r) = tonight(&plan, &recipes, date(2026, 12, 15)).unwrap();
        assert_eq!((e.id.as_str(), r.name.as_str()), ("m2", "Soup"));
        let order: Vec<&str> = day(&plan, date(2026, 12, 15))
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(order, ["m3", "m1", "m2"]);
        let week = week_of(date(2026, 12, 15), Weekday::Monday);
        assert_eq!(week_recipes(&plan, &recipes, &week).len(), 2);
        unplan(&mut plan, "r1", "Soup");
        assert_eq!(plan.len(), 3);
        assert_eq!(meal_name(&plan[2], &recipes), "Soup");
        assert!(plan[2].recipe_id.is_empty());
        move_to(&mut plan[2], date(2026, 12, 18));
        assert!(plan[2].dirty);
        assert!(tonight(&plan, &recipes, date(2026, 12, 15)).is_some());
    }
}
