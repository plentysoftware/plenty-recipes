//! The Today widget (0.20.4's `TodayWidget`, its provider name and layout kept so placed widgets stay): today's meals
//! from the plan, a tap on one opening its recipe ("Nothing planned today. Tap to plan." when there are none),
//! following Make it yours's Widget style. And the icon's three shortcuts (handover §6.3): Add a recipe (`add`), This
//! week's plan (`plan`), Shopping list (`shop`: the Shop tab when it's on, else Settings › Shopping list).

use plenty_shell::shortcut::{Shortcut, ShortcutIcon};
use plenty_shell::widget::{Backdrop, WidgetView};

use crate::keep::Kept;
use crate::phone::{today, Phone};
use crate::{fill, w};

/// The widget's layout (`res/layout/rc_widget_today.xml`, 0.20.4's).
pub const LAYOUT: &str = "rc_widget_today";
/// The widget's class: 0.20.4's provider, kept so placed widgets keep working.
pub const CLASS: &str = "org.plentysoftware.recipes.TodayWidget";
/// Shortcut: Add a recipe.
pub const ADD: &str = "add";
/// Shortcut: This week's plan.
pub const PLAN: &str = "plan";
/// Shortcut: Shopping list.
pub const SHOP: &str = "shop";
/// A recipe the widget opens: this, then its id.
pub const RECIPE: &str = "recipe:";
/// The widget's lines.
pub const LINES: usize = 4;

/// What the widget shows; `style` is Make it yours's Widget style (0 the app, 1 light, 2 dark).
pub fn widget(k: &Kept, phone: &dyn Phone, widget_style: i32) -> WidgetView {
    let backdrop = match widget_style {
        1 => Backdrop::Light,
        2 => Backdrop::Dark,
        _ => Backdrop::App(crate::BAR),
    };
    let ink = if widget_style == 1 {
        0xFF16_1A1F
    } else {
        0xFFFF_FFFF
    };
    let t = today(phone);
    let rows = recipes::cooking::today_rows(&k.plan, &k.recipes, t);
    let day = crate::views::long_day(t);
    let mut v = WidgetView::new(LAYOUT)
        .backdrop("rc_widget_root", backdrop)
        .open("rc_widget_root", PLAN)
        .text("rc_widget_title", &fill("rc_widget_today_x", &[&day]))
        .text_colour("rc_widget_title", ink)
        .text_colour("rc_widget_empty", ink)
        .shown("rc_widget_empty", rows.is_empty())
        .text("rc_widget_empty", &w("rc_widget_empty"))
        .open("rc_widget_empty", PLAN);
    for i in 0..LINES {
        let id = format!("rc_widget_line{}", i + 1);
        match rows.get(i) {
            Some(r) => {
                let place = if r.recipe_id.is_empty() {
                    PLAN.to_string()
                } else {
                    format!("{RECIPE}{}", r.recipe_id)
                };
                v = v
                    .shown(&id, true)
                    .text(&id, &format!("{} · {}", r.meal, r.name))
                    .text_colour(&id, ink)
                    .open(&id, &place);
            }
            None => v = v.shown(&id, false),
        }
    }
    v
}

/// The icon's shortcuts.
pub fn shortcuts() -> Vec<Shortcut> {
    [
        (ADD, "rc_add_recipe", "add"),
        (PLAN, "rn_short_plan", "plan"),
        (SHOP, "rc_shop_title", "shop"),
    ]
    .iter()
    .map(|(id, words, icon)| {
        Shortcut::new(id, &w(words), id).icon(ShortcutIcon::Drawable(format!("rc_sc_{icon}")))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use recipes::recipe::{PlanEntry, Recipe};

    #[test]
    fn todays_meals_or_nothing_planned() {
        let d = tempfile::tempdir().unwrap();
        let mut k = Kept::open(d.path()).unwrap();
        // 15 December 2026, 10 am in Brisbane
        let f = Fake::new(1_796_947_200_000, None);
        let enc = widget(&k, &f, 0).encode().join("\n");
        assert!(enc.contains("Nothing planned today"));
        k.put_recipe(
            Recipe {
                id: "r1".into(),
                name: "Soup".into(),
                ..Recipe::default()
            },
            1,
        )
        .unwrap();
        let day = today(&f).to_string();
        let mut m = PlanEntry::new("m1", &day, "dinner");
        m.recipe_id = "r1".into();
        k.save_plan(vec![m], 1).unwrap();
        let enc = widget(&k, &f, 0).encode().join("\n");
        assert!(enc.contains("Dinner · Soup"));
        assert!(enc.contains("recipe:r1"));
        crate::act::refreshed(&f);
        assert_eq!(
            *f.shortcuts.borrow(),
            vec!["add".to_string(), "plan".into(), "shop".into()]
        );
    }
}
