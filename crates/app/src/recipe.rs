//! A recipe (handover §5.6: the normal top bar, the photo card with Change photo, facts with Serves − +, We cooked
//! this, Ingredients and Method side by side on a tablet, the pinned Start cooking and Add to plan), Cooking (§5.7
//! and §6.1: timers in the bar, the step in big text, tap halves, swipes and the volume keys, the screen kept on,
//! For this step, Back and Next 72dp, Text size) and All ingredients while cooking (§6.6). Also where Back goes from
//! every screen past the tabs.

use std::cell::RefCell;
use std::rc::Rc;

use recipes::cooking;
use recipes::recipe::{nutrition, Recipe};
use recipes::settings::{RECIPES, TIMERS};
use recipes::units::Shown;
use recipes_logic::views;
use recipes_logic::{count, fill, w};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::screens::{add_to_list, delete_recipes, open_share, pdf_menu, start_add_meal};
use crate::{
    ask_date, ask_text, ask_ticks, chip_rows, confirm, menu, on, photo_image, say, st_mut, strings,
    today_date, AppPhone, RFact, RLine, RStep, RTimer, RecipesWindow, Ui,
};

/// The recipe open, and Cooking.
#[derive(Default)]
pub(crate) struct Open {
    pub(crate) id: String,
    pub(crate) serves: i64,
    pub(crate) ticked: Vec<usize>,
    /// Each step's timers (seconds, and their words).
    pub(crate) timers: Vec<Vec<(i64, String)>>,
    /// Where Back goes from the recipe: 0 the tabs, 16 Cooking history.
    pub(crate) back_to: i32,
    /// Cooking: the step (0-based), its timers, cooking now.
    pub(crate) step: usize,
    pub(crate) step_timers: Vec<(i64, String)>,
    pub(crate) cooking: bool,
    /// The running timers shown in the bar, by id.
    pub(crate) bar_timers: Vec<String>,
}

pub(crate) fn words(win: &RecipesWindow) {
    win.set_v_change_photo(w("rc_change_photo").into());
    win.set_v_serves_label(w("rc_serves").into());
    win.set_v_fewer(w("rc_fewer_serves").into());
    win.set_v_more_serves(w("rc_more_serves").into());
    win.set_v_no_serves(w("rc_no_serves_set").into());
    win.set_v_cooked_button(w("rc_we_cooked_this").into());
    win.set_v_ingredients_label(w("rc_ingredients").into());
    win.set_v_no_ingredients(w("rc_no_ingredients").into());
    win.set_v_shop_button(w("rc_shop_add_button").into());
    win.set_v_shop_tip(w("rc_shop_long_press_tip").into());
    win.set_v_method_label(w("rc_method").into());
    win.set_v_no_steps(w("rc_no_steps").into());
    win.set_v_notes_label(w("rc_notes").into());
    win.set_v_nutrition_label(w("rc_nutrition_per_serve").into());
    win.set_v_nutrition_note(w("rc_nutrition_note").into());
    win.set_v_source_label(w("rc_source").into());
    win.set_v_tags_label(w("rc_tags_books").into());
    win.set_v_start(w("rc_start_cooking").into());
    win.set_v_add_plan(w("rc_add_to_plan").into());
    win.set_c_stop_label(w("rc_leave_cooking").into());
    win.set_c_pause(w("rc_pause").into());
    win.set_c_resume(w("rc_resume").into());
    win.set_c_minute(w("rc_add_minute").into());
    win.set_c_stop(w("rc_stop_timer").into());
    win.set_c_times_up(w("rc_times_up").into());
    win.set_c_extra(w("rc_extra_timer").into());
    win.set_c_for_label(w("rc_for_this_step").into());
    win.set_c_back(w("rc_back").into());
    win.set_c_tap_back(w("rc_back").into());
    win.set_c_tap_next(w("rc_next_step").into());
    win.set_ai_title(w("rn_all_ingredients").into());
}

fn shown(st: &Ui, phone: &dyn AppPhone) -> (Shown, bool, bool) {
    let convert = recipes::json::flag(&st.t().state.settings_of(RECIPES), "convert");
    let (metric, fahrenheit) = st.metric(phone);
    (Shown::of(convert, metric), convert, fahrenheit)
}

fn nutrient_word(key: &str) -> String {
    w(match key {
        nutrition::ENERGY => "rc_n_energy",
        "protein" => "rc_n_protein",
        "fat" => "rc_n_fat",
        "saturatedFat" => "rc_n_saturated",
        "carbohydrate" => "rc_n_carbs",
        "sugar" => "rc_n_sugar",
        "fibre" => "rc_n_fibre",
        _ => "rc_n_sodium",
    })
}

/// Opens a recipe.
pub(crate) fn open_recipe(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(serves) = st.t().recipe(id).map(|r| r.serves) else {
        return;
    };
    if st.open.id != id {
        st.open.ticked.clear();
    }
    st.open.id = id.to_string();
    st.open.serves = serves;
    st.open.back_to = if win.get_screen() == 16 { 16 } else { 0 };
    win.set_v_beside(st.open.back_to == 0);
    win.set_v_part(0);
    show_recipe(win, st, phone);
    // two columns: another recipe chosen from the list beside it opens at the same depth (Plenty Core 0.33.0)
    if win.get_screen() == 10 {
        win.invoke_refocus();
    }
    win.set_screen(10);
}

fn lines_of(r: &Recipe, factor: f64, how: Shown, ticked: &[usize]) -> Vec<RLine> {
    cooking::all_ingredients(r, factor, how)
        .into_iter()
        .map(|l| RLine {
            text: l.text.clone().into(),
            heading: l.heading,
            ticked: ticked.contains(&l.index),
            spoken: l.text.into(),
        })
        .collect()
}

/// Shows the open recipe.
pub(crate) fn show_recipe(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(r) = st.t().recipe(&st.open.id).cloned() else {
        win.set_screen(0);
        return;
    };
    let (how, convert, fahrenheit) = shown(st, phone);
    let show_nutrition = recipes::json::flag(&st.t().state.settings_of(RECIPES), "show_nutrition");
    win.set_v_title(r.name.clone().into());
    win.set_v_favourite(r.favourite);
    win.set_v_can_share(r.is_mine());
    win.set_v_can_edit(!r.view_only);
    let photo = if r.photo.is_empty() {
        None
    } else {
        photo_image(st, &r.photo, 1200)
    };
    win.set_v_has_photo(photo.is_some());
    win.set_v_photo(photo.unwrap_or_default());
    win.set_v_photo_spoken(fill("rc_photo_of", &[&r.name]).into());
    let mut whose = if r.is_mine() {
        w("rn_yours")
    } else {
        views::whose(&r)
    };
    if !r.source_name.is_empty() {
        whose = format!("{whose} · {}", fill("rn_from_x", &[&r.source_name]));
    }
    if r.view_only {
        whose = format!("{whose} · {}", w("rc_view_only"));
    }
    win.set_v_whose(whose.into());
    let shared_books: Vec<String> = {
        let t = st.t();
        r.books
            .iter()
            .filter(|b| {
                t.books
                    .iter()
                    .any(|x| &x.name == *b && recipes::books::is_shared(&x.share))
            })
            .cloned()
            .collect()
    };
    win.set_v_shared(
        if shared_books.is_empty() {
            String::new()
        } else {
            fill(
                "rc_shared_through_books",
                &[&recipes::find::words(&shared_books)],
            )
        }
        .into(),
    );
    win.set_v_description(r.description.clone().into());
    let mut facts = Vec::new();
    let t = recipes::durations::short(r.minutes());
    if !t.is_empty() {
        facts.push(RFact {
            label: w("rc_time").into(),
            value: t.into(),
        });
    }
    // a recipe with only a name has no effort to guess ("Easy" for nothing read as a fact; the click-through)
    if r.effort.is_some() || r.ingredients.iter().any(|i| !i.heading) || !r.steps.is_empty() {
        facts.push(RFact {
            label: w("rc_effort").into(),
            value: views::effort_words(r.effort_or_guess()).into(),
        });
    }
    win.set_v_facts(ModelRc::new(VecModel::from(facts)));
    win.set_v_has_serves(r.serves > 0);
    win.set_v_serves(i32::try_from(st.open.serves).unwrap_or(0));
    let last = views::last_cooked(&st.t(), &r.id, phone.now(), &crate::zone(), &|then| {
        views::ago(then, phone.now())
    });
    win.set_v_last_cooked(last.into());
    let n_ing = r.ingredients.iter().filter(|i| !i.heading).count();
    win.set_v_parts(strings(vec![
        fill("rc_ingredients_n", &[&n_ing.to_string()]),
        fill("rc_method_n", &[&r.steps.len().to_string()]),
    ]));
    let factor = cooking::factor(r.serves, st.open.serves);
    win.set_v_lines(ModelRc::new(VecModel::from(lines_of(
        &r,
        factor,
        how,
        &st.open.ticked,
    ))));
    let mut timers = Vec::new();
    let steps: Vec<RStep> = r
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (text, found) = cooking::step(s, convert, fahrenheit);
            let t: Vec<(i64, String)> =
                found.iter().map(|f| (f.seconds, f.words.clone())).collect();
            let chips = t
                .iter()
                .map(|(secs, words)| fill("rc_start_timer_x", &[&timer_words(*secs, words)]))
                .collect();
            timers.push(t);
            RStep {
                number: (i + 1).to_string().into(),
                text: text.into(),
                timers: strings(chips),
            }
        })
        .collect();
    st.open.timers = timers;
    win.set_v_steps(ModelRc::new(VecModel::from(steps)));
    win.set_v_notes(r.notes.clone().into());
    let nut: Vec<RFact> = if show_nutrition {
        nutrition::KEYS
            .iter()
            .filter_map(|k| {
                let v = r.nutrition_of(k);
                (!v.is_empty()).then(|| RFact {
                    label: nutrient_word(k).into(),
                    value: v.into(),
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    win.set_v_nutrition(ModelRc::new(VecModel::from(nut)));
    win.set_v_source(r.source_url.clone().into());
    let mut tags: Vec<String> = r.tags.clone();
    tags.extend(r.books.iter().cloned());
    win.set_v_tags(chip_rows(win, &tags, &[]));
}

/// A step's timer as its button says it: "10 min", "1 hr 15" (a range, "20-25 minutes", by its first number, the
/// time the timer is set for); seconds as the step words them.
fn timer_words(seconds: i64, words: &str) -> String {
    if seconds >= 60 && seconds % 60 == 0 {
        recipes::durations::short(seconds / 60)
    } else {
        words.to_string()
    }
}

fn recipe(st: &Ui) -> Option<Recipe> {
    st.t().recipe(&st.open.id).cloned()
}

/// The open recipe's ingredients as shopping names (scaled lines named for shopping).
fn shop_names(st: &Ui, only: Option<usize>) -> Vec<String> {
    let Some(r) = recipe(st) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for (i, ing) in r.ingredients.iter().enumerate() {
        if ing.heading || only.is_some_and(|o| o != i) {
            continue;
        }
        let n = recipes::shopping::name(&ing.text);
        if !n.is_empty() && !out.iter().any(|x| x.eq_ignore_ascii_case(&n)) {
            out.push(n);
        }
    }
    out
}

fn cooked(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let added = {
        let id = st.open.id.clone();
        let serves = st.open.serves;
        let mut t = st.t();
        recipes_logic::act::cooked(&mut t, phone, &id, serves).unwrap_or(false)
    };
    say(
        win,
        Some(w(if added {
            "rc_cooked_added"
        } else {
            "rc_cooked_already"
        })),
    );
}

// ---------------------------------------------------------------- cooking

/// The screen kept on (Keep the screen on while cooking) and the volume keys handed over, while Cooking is in front.
pub(crate) fn cooking_screen(st: &Ui, phone: &dyn AppPhone, on: bool) {
    let keep = recipes::json::flag(&st.t().state.settings_of(TIMERS), "screen_on");
    phone.keep_screen_on(on && keep);
    phone.volume_keys(on);
}

fn start_cooking(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.open.step = 0;
    st.open.cooking = true;
    cooking_screen(st, phone, true);
    win.set_c_listening(true);
    show_cooking(win, st, phone);
    win.set_screen(11);
}

/// Back to Cooking from a timer's notification (or the recipes when nothing's cooking).
pub(crate) fn back_to_cooking(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.open.cooking && recipe(st).is_some() {
        cooking_screen(st, phone, true);
        show_cooking(win, st, phone);
        win.set_screen(11);
    } else {
        let id = st
            .t()
            .state
            .timers
            .first()
            .map(|t| t.recipe_id.clone())
            .unwrap_or_default();
        if !id.is_empty() && st.t().recipe(&id).is_some() {
            open_recipe(win, st, phone, &id);
            start_cooking(win, st, phone);
        } else {
            crate::screens::go_tab(win, st, phone, 0);
        }
    }
}

const TEXT_SIZES: [f32; 3] = [24.0, 30.0, 36.0];

/// Shows Cooking: the step, its timers, For this step, the running timers in the bar.
pub(crate) fn show_cooking(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(r) = recipe(st) else {
        win.set_screen(0);
        return;
    };
    let (how, convert, fahrenheit) = shown(st, phone);
    let screen_on = recipes::json::flag(&st.t().state.settings_of(TIMERS), "screen_on");
    let size = st.t().state.own.text_size;
    win.set_c_title(r.name.clone().into());
    win.set_c_subtitle(
        if screen_on {
            w("rc_screen_stays_on")
        } else {
            String::new()
        }
        .into(),
    );
    win.set_c_text_size(
        TEXT_SIZES
            .get(usize::try_from(size).unwrap_or(0))
            .copied()
            .unwrap_or(24.0),
    );
    let n = r.steps.len();
    let reader = phone.screen_reader();
    win.set_c_taps(!reader);
    win.set_c_swipes(!st.t().state.shared.choices.no_swiping);
    win.set_c_steps(i32::try_from(n).unwrap_or(0));
    win.set_c_step(i32::try_from(st.open.step).unwrap_or(0));
    if n == 0 {
        win.set_c_step_label(SharedString::new());
        win.set_c_text(w("rc_no_steps").into());
        win.set_c_timer_buttons(strings(Vec::new()));
        win.set_c_change_time(SharedString::new());
        win.set_c_for(strings(Vec::new()));
        win.set_c_next(w("rc_done_cooking").into());
    } else {
        let i = st.open.step.min(n - 1);
        let raw = r.steps.get(i).cloned().unwrap_or_default();
        let (text, found) = cooking::step(&raw, convert, fahrenheit);
        win.set_c_step_label(
            fill("rc_step_x_of_y", &[&(i + 1).to_string(), &n.to_string()])
                .to_uppercase()
                .into(),
        );
        win.set_c_text(text.into());
        st.open.step_timers = found.iter().map(|f| (f.seconds, f.words.clone())).collect();
        win.set_c_timer_buttons(strings(
            st.open
                .step_timers
                .iter()
                .map(|(secs, words)| fill("rc_start_timer_x", &[&timer_words(*secs, words)]))
                .collect(),
        ));
        win.set_c_change_time(
            w(if found.is_empty() {
                "rc_set_timer"
            } else {
                "rc_change_time"
            })
            .into(),
        );
        let factor = cooking::factor(r.serves, st.open.serves);
        let for_step: Vec<String> = cooking::for_step(&r, &raw)
            .iter()
            .map(|ing| cooking::line(&ing.text, factor, how))
            .collect();
        win.set_c_for(strings(for_step));
        win.set_c_next(
            w(if i + 1 >= n {
                "rc_done_cooking"
            } else {
                "rc_next_step"
            })
            .into(),
        );
    }
    show_bar_timers(win, st, phone);
}

fn show_bar_timers(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let t = st.t();
    let mut ids = Vec::new();
    let rows: Vec<RTimer> = t
        .state
        .timers
        .iter()
        .map(|x| {
            ids.push(x.id.clone());
            let (title, left) = recipes_logic::timers::shown(x, now);
            RTimer {
                title: title.into(),
                left: left.into(),
                running: x.running,
                rung: x.rang,
            }
        })
        .collect();
    drop(t);
    st.open.bar_timers = ids;
    win.set_c_timers(ModelRc::new(VecModel::from(rows)));
}

fn step_by(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, by: i32) {
    let n = recipe(st).map_or(0, |r| r.steps.len());
    if by > 0 && st.open.step + 1 >= n {
        // Done: into the cooking history, and Cooking closes
        cooked(win, st, phone);
        stop_cooking(win, st, phone);
        return;
    }
    if by < 0 {
        st.open.step = st.open.step.saturating_sub(1);
    } else {
        st.open.step += 1;
    }
    show_cooking(win, st, phone);
}

fn stop_cooking(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.open.cooking = false;
    win.set_c_listening(false);
    cooking_screen(st, phone, false);
    show_recipe(win, st, phone);
    win.set_screen(10);
}

fn start_timer(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, seconds: i64, label: &str) {
    if !phone.notifications_allowed() {
        phone.ask("notifications");
    }
    let id = st.open.id.clone();
    let step = i64::try_from(st.open.step).unwrap_or(-1);
    {
        let mut t = st.t();
        let _ = recipes_logic::timers::start(&mut t, phone, seconds, label, &id, step);
    }
    say(
        win,
        Some(fill(
            "rc_timer_started",
            &[&recipes::durations::clock(seconds * 1000)],
        )),
    );
    if win.get_screen() == 11 {
        show_bar_timers(win, st, phone);
    }
}

fn step_label(st: &Ui) -> String {
    fill("rc_step_n", &[&(st.open.step + 1).to_string()])
}

// ---------------------------------------------------------------- answers

pub(crate) fn menu_picked(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "recipe" => {
            let id = st.open.id.clone();
            match v {
                "shop" => {
                    let names = shop_names(st, None);
                    add_to_list(win, st, names, &w("rc_shop_add_title"));
                }
                "cooked" => cooked(win, st, phone),
                "pdf" => {
                    if let Some(r) = recipe(st) {
                        let bytes = recipes_logic::pdf::card(
                            &r,
                            &crate::show_date_of(st, phone, today_date()),
                        );
                        pdf_menu(win, st, &r.name, bytes);
                    }
                }
                "once" => {
                    let text = {
                        let t = st.t();
                        t.recipe(&id).and_then(|r| {
                            recipes::export::send_text(
                                std::slice::from_ref(r),
                                &recipes_logic::data::Folder(&t),
                            )
                            .ok()
                        })
                    };
                    let name = recipe(st).map(|r| r.name).unwrap_or_default();
                    if let Some(text) = text {
                        crate::send_once(win, phone, &name, &text);
                    }
                }
                "text" => {
                    if let Some(r) = recipe(st) {
                        phone.share_text(&r.name, &recipes::text::to_text(&r));
                    }
                }
                "book" => {
                    let (books, mine) = {
                        let t = st.t();
                        let all: Vec<String> = recipes::books::all(&t.books, &t.recipes)
                            .into_iter()
                            .map(|b| b.name)
                            .collect();
                        let mine = t.recipe(&id).map(|r| r.books.clone()).unwrap_or_default();
                        (all, mine)
                    };
                    let ticks = books
                        .iter()
                        .map(|b| (b.clone(), mine.contains(b), true))
                        .collect();
                    ask_ticks(
                        win,
                        st,
                        "recipe_books",
                        &w("rc_add_to_book"),
                        "",
                        ticks,
                        &w("rc_use"),
                        &w("rc_new_book_dots"),
                    );
                }
                "copy" => {
                    let new_id = {
                        let mut t = st.t();
                        recipes_logic::act::copy_of(&mut t, phone, &id)
                            .ok()
                            .flatten()
                    };
                    if let Some(n) = new_id {
                        open_recipe(win, st, phone, &n);
                    }
                }
                "delete" => {
                    delete_recipes(win, st, phone, vec![id]);
                    let back = st.open.back_to;
                    if back == 16 {
                        crate::forms::open_history(win, st, phone);
                    } else {
                        crate::screens::go_tab(win, st, phone, win.get_tab());
                    }
                }
                _ => {}
            }
        }
        "photo" => match v {
            "take" => {
                let weak = win.as_weak();
                crate::with_camera(
                    phone,
                    Box::new(move |phone: &dyn AppPhone| {
                        phone.take_photo(Box::new(move |got| {
                            if let Some(b) = got {
                                crate::hand_in(
                                    &weak,
                                    "photo:",
                                    vec![crate::Picked {
                                        bytes: b,
                                        ..Default::default()
                                    }],
                                );
                            }
                        }));
                    }),
                );
            }
            "pick" => {
                let weak = win.as_weak();
                phone.pick_photos(
                    false,
                    Box::new(move |got| {
                        let files = got
                            .into_iter()
                            .map(|b| crate::Picked {
                                bytes: b,
                                ..Default::default()
                            })
                            .collect();
                        crate::hand_in(&weak, "photo:", files);
                    }),
                );
            }
            "remove" => {
                if let Some(mut r) = recipe(st) {
                    r.photo.clear();
                    let mut t = st.t();
                    let _ = recipes_logic::act::save(&mut t, phone, r);
                }
                show_recipe(win, st, phone);
            }
            _ => {}
        },
        "plan_slot" => {
            st.tabs.add_slot = v.to_string();
            let today = today_date().to_string();
            ask_date(win, st, phone, "plan_day", &w("rc_add_to_plan"), &today);
        }
        "cooking" => match v {
            "timer_settings" => {
                cooking_screen(st, phone, false);
                st.nav = plenty_ui::shared::Nav::default();
                st.nav.open(plenty_ui::settings::ids::NOTIFICATIONS);
                crate::show_settings(win, st, phone);
                win.set_screen(1);
            }
            "extra" => extra_timer(win, st),
            "all" => {
                show_all(win, st, phone);
                win.set_screen(12);
            }
            "size" => {
                let now = st.t().state.own.text_size.to_string();
                crate::choose(
                    win,
                    st,
                    "text_size",
                    &w("rn_text_size"),
                    vec![
                        ("0".into(), w("rn_size_normal")),
                        ("1".into(), w("rn_size_large")),
                        ("2".into(), w("rn_size_larger")),
                    ],
                    &now,
                );
            }
            _ => {}
        },
        _ => return false,
    }
    true
}

fn extra_timer(win: &RecipesWindow, st: &mut Ui) {
    ask_text(
        win,
        st,
        "extra_timer",
        &w("rc_extra_timer"),
        "",
        &w("rc_how_long"),
        "",
        &w("rc_start"),
        true,
    );
    win.set_text_label(w("rc_minutes").into());
}

fn show_all(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(r) = recipe(st) else { return };
    let (how, _, _) = shown(st, phone);
    let factor = cooking::factor(r.serves, st.open.serves);
    win.set_ai_lines(ModelRc::new(VecModel::from(lines_of(
        &r,
        factor,
        how,
        &st.open.ticked,
    ))));
}

pub(crate) fn chose(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    if what != "text_size" {
        return false;
    }
    {
        let mut t = st.t();
        t.state.own.text_size = v.parse().unwrap_or(0);
        let _ = t.save_state();
    }
    show_cooking(win, st, phone);
    true
}

pub(crate) fn confirmed(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    let _ = (win, st, phone);
    let _ = what;
    false
}

pub(crate) fn text_done(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> Option<bool> {
    match what {
        "extra_timer" | "change_time" => {
            let Some(secs) = recipes::timers::minutes_typed(text) else {
                win.set_text_problem(w("rn_how_long_problem").into());
                return Some(true);
            };
            let label = if what == "change_time" {
                step_label(st)
            } else {
                String::new()
            };
            start_timer(win, st, phone, secs, &label);
            Some(false)
        }
        "recipe_new_book" => {
            let id = st.open.id.clone();
            {
                let mut t = st.t();
                let _ = recipes_logic::act::set_in_book(&mut t, phone, &id, text.trim(), true);
            }
            show_recipe(win, st, phone);
            Some(false)
        }
        _ => None,
    }
}

pub(crate) fn date_picked(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    iso: &str,
) -> bool {
    if what != "plan_day" {
        return false;
    }
    let id = st.open.id.clone();
    let slot = st.tabs.add_slot.clone();
    {
        let mut t = st.t();
        let _ = recipes_logic::act::add_meal(&mut t, phone, iso, &slot, &id, "");
    }
    say(win, Some(w("rc_added_to_plan")));
    true
}

/// Back from a screen past the tabs.
pub(crate) fn screen_back(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, screen: i32) {
    match screen {
        10 => {
            if st.open.back_to == 16 {
                crate::forms::open_history(win, st, phone);
            } else {
                crate::screens::go_tab(win, st, phone, win.get_tab());
            }
        }
        11 => stop_cooking(win, st, phone),
        12 => {
            show_cooking(win, st, phone);
            win.set_screen(11);
        }
        17 => crate::forms::picture_back(win, st, phone),
        _ => crate::forms::screen_back(win, st, phone, screen),
    }
}

pub(crate) fn wire(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_v_back, || {
        let mut s = st_mut!(st);
        screen_back(&win, &mut s, phone.as_ref(), 10);
    });
    on!(win, st, phone, on_v_favourite_tapped, || {
        let mut s = st_mut!(st);
        let id = s.open.id.clone();
        {
            let mut t = s.t();
            let on = !t.recipe(&id).is_some_and(|r| r.favourite);
            let _ = recipes_logic::act::favourite(&mut t, phone.as_ref(), &id, on);
        }
        show_recipe(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_v_share_tapped, || {
        let mut s = st_mut!(st);
        let id = s.open.id.clone();
        open_share(&win, &mut s, phone.as_ref(), &format!("recipe:{id}"));
    });
    on!(win, st, phone, on_v_edit_tapped, || {
        let mut s = st_mut!(st);
        let id = s.open.id.clone();
        crate::forms::open_editor(&win, &mut s, phone.as_ref(), Some(&id), None);
    });
    on!(win, st, phone, on_v_more, || {
        let mut s = st_mut!(st);
        let Some(r) = recipe(&s) else { return };
        let mut items = vec![
            (w("rc_shop_add_button"), "shop".to_string(), false),
            (w("rc_we_cooked_this"), "cooked".into(), false),
            (w("rc_pdf_card"), "pdf".into(), false),
            (w("rc_send_once"), "once".into(), false),
            (w("rc_share_as_text"), "text".into(), false),
            (w("rc_add_to_book"), "book".into(), false),
        ];
        if !r.view_only {
            items.push((w("rc_make_copy"), "copy".into(), false));
        }
        items.push((w("rc_delete"), "delete".into(), true));
        menu(&win, &mut s, "recipe", items);
    });
    on!(win, st, phone, on_v_photo_tapped, || {
        let mut s = st_mut!(st);
        let has = recipe(&s).is_some_and(|r| !r.photo.is_empty());
        let mut items = vec![
            (w("rc_take_photo"), "take".to_string(), false),
            (w("rc_pick_photo"), "pick".into(), false),
        ];
        if has {
            items.push((w("rc_remove_photo"), "remove".into(), true));
        }
        menu(&win, &mut s, "photo", items);
    });
    on!(win, st, phone, on_v_serves_step, |by| {
        let mut s = st_mut!(st);
        s.open.serves = (s.open.serves + i64::from(by)).clamp(1, 99);
        show_recipe(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_v_cooked, || {
        let mut s = st_mut!(st);
        cooked(&win, &mut s, phone.as_ref());
        show_recipe(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_v_line_tapped, |i| {
        let mut s = st_mut!(st);
        let Some(r) = recipe(&s) else { return };
        let lines = cooking::all_ingredients(&r, 1.0, Shown::AsWritten);
        let Some(l) = lines.get(usize::try_from(i).unwrap_or(usize::MAX)) else {
            return;
        };
        if let Some(at) = s.open.ticked.iter().position(|x| *x == l.index) {
            s.open.ticked.remove(at);
        } else {
            s.open.ticked.push(l.index);
        }
        if win.get_screen() == 12 {
            show_all(&win, &mut s, phone.as_ref());
        } else {
            show_recipe(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_v_line_held, |i| {
        let mut s = st_mut!(st);
        let names = shop_names(&s, usize::try_from(i).ok());
        add_to_list(&win, &mut s, names, &w("rc_shop_add_one"));
    });
    on!(win, st, phone, on_v_shop, || {
        let mut s = st_mut!(st);
        let names = shop_names(&s, None);
        add_to_list(&win, &mut s, names, &w("rc_shop_add_title"));
    });
    on!(win, st, phone, on_v_timer, |si, ti| {
        let mut s = st_mut!(st);
        let Some((secs, _)) = s
            .open
            .timers
            .get(usize::try_from(si).unwrap_or(999))
            .and_then(|t| t.get(usize::try_from(ti).unwrap_or(999)))
            .cloned()
        else {
            return;
        };
        s.open.step = usize::try_from(si).unwrap_or(0);
        let label = step_label(&s);
        start_timer(&win, &mut s, phone.as_ref(), secs, &label);
    });
    on!(win, st, phone, on_v_source_tapped, || {
        let s = st_mut!(st);
        if let Some(r) = recipe(&s) {
            // only web links open
            if r.source_url.starts_with("https://") || r.source_url.starts_with("http://") {
                phone.open_link(&r.source_url);
            }
        }
    });
    on!(win, st, phone, on_v_start_tapped, || {
        let mut s = st_mut!(st);
        start_cooking(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_v_plan_tapped, || {
        let mut s = st_mut!(st);
        let offered = views::meals_offered(&s.t());
        let items = offered
            .into_iter()
            .map(|(slot, words)| (words, slot, false))
            .collect();
        menu(&win, &mut s, "plan_slot", items);
        let _ = start_add_meal;
    });
    // cooking
    on!(win, st, phone, on_c_close, || {
        let mut s = st_mut!(st);
        stop_cooking(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_c_more, || {
        let mut s = st_mut!(st);
        let items = vec![
            (w("rc_timer_settings"), "timer_settings".to_string(), false),
            (w("rc_extra_timer"), "extra".into(), false),
            (w("rn_all_ingredients"), "all".into(), false),
            (w("rn_text_size"), "size".into(), false),
        ];
        menu(&win, &mut s, "cooking", items);
    });
    on!(win, st, phone, on_c_go, |by| {
        let mut s = st_mut!(st);
        step_by(&win, &mut s, phone.as_ref(), by);
    });
    on!(win, st, phone, on_c_volume, || {
        // volume down is next, volume up is back (only on Cooking, only while nothing rings: the shell sees to that)
        let Some(up) = phone.volume_key() else { return };
        let mut s = st_mut!(st);
        step_by(&win, &mut s, phone.as_ref(), if up { -1 } else { 1 });
    });
    on!(win, st, phone, on_c_start_timer, |i| {
        let mut s = st_mut!(st);
        if let Some((secs, _)) = s
            .open
            .step_timers
            .get(usize::try_from(i).unwrap_or(999))
            .cloned()
        {
            let label = step_label(&s);
            start_timer(&win, &mut s, phone.as_ref(), secs, &label);
        }
    });
    on!(win, st, phone, on_c_change, || {
        let mut s = st_mut!(st);
        let now = s
            .open
            .step_timers
            .first()
            .map(|(secs, _)| (secs / 60).to_string())
            .unwrap_or_default();
        ask_text(
            &win,
            &mut s,
            "change_time",
            &w("rc_change_time"),
            "",
            &w("rc_minutes"),
            &now,
            &w("rc_start"),
            true,
        );
    });
    on!(win, st, phone, on_c_extra_tapped, || {
        let mut s = st_mut!(st);
        extra_timer(&win, &mut s);
    });
    on!(win, st, phone, on_c_timer_pause, |i| {
        let mut s = st_mut!(st);
        let Some(id) = s
            .open
            .bar_timers
            .get(usize::try_from(i).unwrap_or(999))
            .cloned()
        else {
            return;
        };
        {
            let mut t = s.t();
            let running = t.state.timers.iter().any(|x| x.id == id && x.running);
            let _ = if running {
                recipes_logic::timers::pause(&mut t, phone.as_ref(), &id)
            } else {
                recipes_logic::timers::resume(&mut t, phone.as_ref(), &id)
            };
        }
        show_bar_timers(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_c_timer_minute, |i| {
        let mut s = st_mut!(st);
        let Some(id) = s
            .open
            .bar_timers
            .get(usize::try_from(i).unwrap_or(999))
            .cloned()
        else {
            return;
        };
        {
            let mut t = s.t();
            let _ = recipes_logic::timers::add_minute(&mut t, phone.as_ref(), &id);
        }
        show_bar_timers(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_c_timer_stop, |i| {
        let mut s = st_mut!(st);
        let Some(id) = s
            .open
            .bar_timers
            .get(usize::try_from(i).unwrap_or(999))
            .cloned()
        else {
            return;
        };
        {
            let mut t = s.t();
            let _ = recipes_logic::timers::stop(&mut t, phone.as_ref(), &id);
        }
        show_bar_timers(&win, &mut s, phone.as_ref());
    });
    let _ = (count, confirm);
}
