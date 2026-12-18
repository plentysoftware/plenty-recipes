//! The five tabs (handover §5.1 to §5.5): Recipes (search only here, the chips, Tonight, Quick picks with Not cooked
//! lately, the kept scan, the cards, selecting), Find (Cook with…, any or all, time, effort), Plan (weeks from
//! Format's first day, day cards, Add a meal with Meals on the plan, Move, Take off with Undo, the week's list),
//! Books (one + with a menu, ⋮ per book, sharing), Shop (the own list or Home Assistant's). Also the shopping list's
//! dialogs (names changed first; the first-use question) and the share sheet.

use std::cell::RefCell;
use std::rc::Rc;

use jiff::civil::Date;
use plenty_ui::share::{Place, Sheet};
use recipes::find::{Ask, Sort};
use recipes::recipe::{Effort, ShopItem};
use recipes_logic::views::{self, Card};
use recipes_logic::{count, fill, w};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    ask_date, ask_text, ask_ticks, chip_rows, colour, confirm, kept, menu, menu_at, menu_ticked,
    on, say, say_undo, st_mut, strings, thumb, today_date, AppPhone, RBook, RCard, RCardRow, RDay,
    RMeal, RName, RecipesWindow, TickRowData, Ui, Undo,
};

/// What the tabs remember while the app is open.
#[derive(Default)]
pub(crate) struct Tabs {
    /// Recipes: the chip, the search, the open book (the fifth chip), a sort for this look only.
    pub(crate) chip: usize,
    pub(crate) query: String,
    pub(crate) book: Option<String>,
    pub(crate) sort_once: Option<Sort>,
    pub(crate) shown: Vec<String>,
    pub(crate) selected: Vec<String>,
    pub(crate) tonight: Option<String>,
    /// Find.
    pub(crate) ask: Ask,
    pub(crate) found: Vec<String>,
    /// Plan: weeks from this one, the days shown, each day's meals' ids.
    pub(crate) week: i64,
    pub(crate) days: Vec<Date>,
    pub(crate) meals: Vec<Vec<String>>,
    /// Add a meal: the day, then the slot.
    pub(crate) add_day: String,
    pub(crate) add_slot: String,
    /// A meal being moved, or opened from its menu.
    pub(crate) meal: String,
    /// Books shown, by name; the book whose ⋮ is open.
    pub(crate) books: Vec<String>,
    pub(crate) book_menu: String,
    /// Shop: the own list's rows shown (to buy, ticked), Home Assistant's list as last fetched.
    pub(crate) buy_ids: Vec<String>,
    pub(crate) got_ids: Vec<String>,
    pub(crate) ha: Option<Vec<ShopItem>>,
    pub(crate) ha_list: Option<(String, String)>,
    pub(crate) ha_status: String,
    pub(crate) ha_fetching: bool,
    /// The shopping names dialog: the names, ticked, and what to do after.
    pub(crate) names: Vec<(bool, String)>,
}

/// The Shop tab is there.
pub(crate) fn has_shop(st: &Ui) -> bool {
    recipes_logic::shop::shows_tab(&st.t())
}

pub(crate) fn words(win: &RecipesWindow, st: &mut Ui) {
    let icon = |name: &str| {
        plenty_ui::icons::svg(name)
            .and_then(|b| slint::Image::load_from_svg_data(b).ok())
            .unwrap_or_default()
    };
    let mut list = vec![
        ("rc_tab_recipes", "recipes"),
        ("rc_tab_find", "search"),
        ("rc_tab_plan", "plan"),
        ("rc_tab_books", "book"),
    ];
    if has_shop(st) {
        list.push(("rc_tab_shop", "basket"));
    }
    let tabs: Vec<crate::Tab> = list
        .iter()
        .map(|(k, i)| crate::Tab {
            label: w(k).into(),
            icon: icon(i),
            action: false,
        })
        .collect();
    win.set_tabs(ModelRc::new(VecModel::from(tabs)));
    if win.get_tab() > 3 && !has_shop(st) {
        win.set_tab(0);
    }
    win.set_search_hint(w("rc_search").into());
    win.set_r_empty_title(SharedString::new());
    win.set_r_scan_title(w("rc_scan_waiting").into());
    win.set_r_scan_button(w("rc_scan_carry_on").into());
    win.set_r_tonight_label(w("rc_tonight").into());
    win.set_r_picks_label(w("rc_quick_picks").into());
    win.set_r_nothing(w("rc_nothing_found").into());
    win.set_f_cook_with(w("rc_cook_with").into());
    win.set_f_remove_word(w("rc_remove_x").into());
    win.set_f_add_hint(w("rc_add_ingredient").into());
    win.set_f_any_all(strings(vec![w("rc_has_any"), w("rc_has_all")]));
    win.set_f_time_label(w("rc_time_i_have").into());
    win.set_f_effort_label(w("rc_effort").into());
    win.set_p_earlier(w("rc_previous_week").into());
    win.set_p_later(w("rc_next_week").into());
    win.set_p_list_line(w("rn_week_list_line").into());
    win.set_p_list_button(w("rc_list").into());
    win.set_p_add_meal(w("rc_add_meal").into());
    win.set_b_empty(w("rc_no_books").into());
    win.set_b_how_title(w("rc_books_how").into());
    win.set_b_how_body(w("rc_books_how_body").into());
    win.set_s_add_hint(w("rc_shop_add_hint").into());
}

fn card_of(st: &Ui, c: &Card, selected: bool) -> RCard {
    let img = thumb(st, &c.photo);
    let mut spoken = c.name.clone();
    for part in [&c.line, &c.accent] {
        if !part.is_empty() {
            spoken.push_str(", ");
            spoken.push_str(part);
        }
    }
    if c.favourite {
        spoken.push_str(", ");
        spoken.push_str(&w("rc_favourite"));
    }
    if selected {
        spoken.push_str(", ");
        spoken.push_str(&w("rc_selected"));
    }
    RCard {
        id: c.id.clone().into(),
        name: c.name.clone().into(),
        line: c.line.clone().into(),
        accent: c.accent.clone().into(),
        has_photo: img.is_some(),
        photo: img.unwrap_or_default(),
        favourite: c.favourite,
        selected,
        spoken: spoken.into(),
    }
}

/// Opens a tab.
pub(crate) fn go_tab(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    words(win, st);
    let i = if i == 4 && !has_shop(st) { 0 } else { i };
    st.tabs.selected.clear();
    win.set_tab(i);
    if i == 4 {
        st.tabs.ha = None;
        fetch_ha(win, st, phone);
    }
    show_main(win, st, phone);
    win.set_screen(0);
}

/// Shows the tab that's open.
pub(crate) fn show_main(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let tab = win.get_tab();
    win.set_selecting(!st.tabs.selected.is_empty() && tab == 0);
    win.set_select_count(
        count(
            "rn_selected_n",
            i64::try_from(st.tabs.selected.len()).unwrap_or(0),
        )
        .into(),
    );
    win.set_searchable(tab == 0);
    win.set_has_sort(tab == 0);
    win.set_has_more(tab == 2 || tab == 4);
    win.set_has_add(tab == 0 || tab == 2 || tab == 3);
    win.set_add_label(
        w(match tab {
            2 => "rc_add_meal",
            3 => "rc_new_book",
            _ => "rc_add_recipe",
        })
        .into(),
    );
    win.set_main_title(
        w(match tab {
            1 => "rc_tab_find",
            2 => "rc_tab_plan",
            3 => "rc_tab_books",
            4 => "rc_tab_shop",
            _ => "rc_tab_recipes",
        })
        .into(),
    );
    if tab == 0 {
        let chips = views::chips(st.tabs.book.as_deref());
        win.set_chips(strings(chips));
        win.set_chip(i32::try_from(st.tabs.chip).unwrap_or(0));
    } else {
        win.set_chips(strings(Vec::new()));
    }
    match tab {
        1 => show_find(win, st),
        2 => show_plan(win, st, phone),
        3 => show_books(win, st),
        4 => show_shop(win, st),
        _ => show_recipes(win, st),
    }
}

fn show_recipes(win: &RecipesWindow, st: &mut Ui) {
    let (cards, label, empty, tonight, scan) = {
        let t = st.t();
        let chip = views::chip_of(st.tabs.chip, st.tabs.book.as_deref());
        let how = st.tabs.sort_once.unwrap_or_else(|| views::sort_of(&t));
        let (cards, label) = views::recipes_tab(&t, &chip, &st.tabs.query, how);
        (
            cards,
            label,
            t.recipes.is_empty() && t.state.scan.is_none(),
            views::tonight(&t, today_date()),
            recipes_logic::scan::kept_line(&t),
        )
    };
    let front = st.tabs.query.trim().is_empty() && st.tabs.chip == 0 && st.tabs.sort_once.is_none();
    if empty {
        win.set_r_empty_title(w("rc_empty_title").into());
        win.set_r_empty_line(w("rc_empty_body").into());
        win.set_r_empty_button(w("rc_add_recipe").into());
        win.set_has_add(false);
        // while empty: one line and one button, no search, sort or chips (Standard §6.2)
        win.set_searchable(false);
        win.set_has_sort(false);
        win.set_chips(strings(Vec::new()));
    } else {
        win.set_r_empty_title(SharedString::new());
        // the first recipe brings them back, however the tab was shown again (the click-through found no search
        // with one recipe: only show_main set them)
        win.set_searchable(true);
        win.set_has_sort(true);
        win.set_has_add(true);
        let chips = views::chips(st.tabs.book.as_deref());
        win.set_chips(strings(chips));
        win.set_chip(i32::try_from(st.tabs.chip).unwrap_or(0));
    }
    win.set_r_front(front);
    win.set_r_has_scan(scan.is_some());
    win.set_r_scan_line(scan.unwrap_or_default().into());
    win.set_r_has_tonight(tonight.is_some());
    st.tabs.tonight = tonight.as_ref().map(|c| c.id.clone());
    if let Some(c) = &tonight {
        win.set_r_tonight(card_of(st, c, false));
    }
    let picks = vec![
        w("rc_under_30"),
        w("rc_effort_easy"),
        w("rn_not_cooked_lately"),
        w("rc_cook_with"),
    ];
    win.set_r_picks(chip_rows(win, &picks, &[]));
    win.set_r_list_label(label.into());
    st.tabs.shown = cards.iter().map(|c| c.id.clone()).collect();
    let across = if win.get_wide() { 2 } else { 1 };
    let rcards: Vec<RCard> = cards
        .iter()
        .map(|c| card_of(st, c, st.tabs.selected.contains(&c.id)))
        .collect();
    win.set_r_has_cards(!rcards.is_empty());
    let rows: Vec<RCardRow> = rcards
        .chunks(across)
        .enumerate()
        .map(|(i, ch)| RCardRow {
            cards: ModelRc::new(VecModel::from(ch.to_vec())),
            start: i32::try_from(i * across).unwrap_or(0),
        })
        .collect();
    win.set_r_rows(ModelRc::new(VecModel::from(rows)));
}

const TIMES: [i64; 5] = [15, 30, 45, 60, 0];

fn show_find(win: &RecipesWindow, st: &mut Ui) {
    let ask = st.tabs.ask.clone();
    let names: Vec<String> = ask.ingredients.iter().map(|i| format!("{i} ×")).collect();
    win.set_f_ingredients(chip_rows(win, &names, &vec![true; names.len()]));
    win.set_f_two(ask.ingredients.len() > 1);
    win.set_f_need_all(i32::from(ask.need_all));
    let times = vec![
        w("rn_15_min"),
        w("rc_under_30").replace("Under ", ""),
        w("rn_45_min"),
        w("rn_1_hour"),
        w("rc_any_time"),
    ];
    let on: Vec<bool> = TIMES
        .iter()
        .map(|m| ask.max_minutes == *m && (*m > 0 || !ask.is_empty()))
        .collect();
    win.set_f_times(chip_rows(win, &times, &on));
    let efforts: Vec<String> = Effort::ALL
        .iter()
        .map(|e| views::effort_words(*e))
        .collect();
    let eon: Vec<bool> = Effort::ALL
        .iter()
        .map(|e| ask.efforts.contains(e))
        .collect();
    win.set_f_efforts(chip_rows(win, &efforts, &eon));
    if ask.is_empty() {
        win.set_f_results_label(SharedString::new());
        win.set_f_cards(ModelRc::new(VecModel::from(Vec::<RCard>::new())));
        win.set_f_nothing(w("rc_pick_something").into());
        st.tabs.found.clear();
        return;
    }
    let cards = views::find_results(&st.t(), &ask);
    st.tabs.found = cards.iter().map(|c| c.id.clone()).collect();
    win.set_f_results_label(count("rc_recipes_n", i64::try_from(cards.len()).unwrap_or(0)).into());
    win.set_f_nothing(w("rc_find_nothing").into());
    let rc: Vec<RCard> = cards.iter().map(|c| card_of(st, c, false)).collect();
    win.set_f_cards(ModelRc::new(VecModel::from(rc)));
}

/// The week shown: its seven days.
pub(crate) fn week_days(st: &Ui, phone: &dyn AppPhone) -> [Date; 7] {
    let start = recipes::plan::week_of(today_date(), st.week_start(phone));
    let first = recipes::plan::shift(start[0], st.tabs.week * 7);
    recipes::plan::week_of(first, st.week_start(phone))
}

fn show_plan(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let week = week_days(st, phone);
    win.set_p_week(recipes::plan::week_words(&week).into());
    let (days, list) = {
        let t = st.t();
        (
            views::week(&t, &week, today_date()),
            views::week_card(&t, &week),
        )
    };
    win.set_p_has_list(list.is_some());
    win.set_p_list_title(list.unwrap_or_default().into());
    st.tabs.days = week.to_vec();
    let mut ids = Vec::new();
    let rdays: Vec<RDay> = days
        .iter()
        .map(|d| {
            let (meals, meal_ids): (Vec<RMeal>, Vec<String>) = d
                .meals
                .iter()
                .map(|m| {
                    (
                        RMeal {
                            slot: m.slot.clone().into(),
                            name: m.name.clone().into(),
                        },
                        m.id.clone(),
                    )
                })
                .unzip();
            ids.push(meal_ids);
            RDay {
                short: d.short.clone().into(),
                number: d.number.clone().into(),
                long: d.long.clone().into(),
                today: d.today,
                meals: ModelRc::new(VecModel::from(meals)),
                add_spoken: fill("rc_add_meal_on", &[&d.long]).into(),
            }
        })
        .collect();
    st.tabs.meals = ids;
    win.set_p_days(ModelRc::new(VecModel::from(rdays)));
}

const SPINES: [u32; 6] = [0xC2401F, 0x2E7D5B, 0x3B6EA8, 0xB8860B, 0x7B4FA0, 0x8C5A3C];

fn show_books(win: &RecipesWindow, st: &mut Ui) {
    let books = views::books(&st.t());
    st.tabs.books = books.iter().map(|b| b.name.clone()).collect();
    let rows: Vec<RBook> = books
        .iter()
        .enumerate()
        .map(|(i, b)| RBook {
            name: b.name.clone().into(),
            line: b.line.clone().into(),
            shared: b.shared.clone().into(),
            colour: colour(SPINES.get(i % SPINES.len()).copied().unwrap_or(0xC2401F)),
            options_spoken: fill("rc_book_options_x", &[&b.name]).into(),
        })
        .collect();
    win.set_b_books(ModelRc::new(VecModel::from(rows)));
}

fn tick_rows(items: &[&ShopItem], own: bool) -> ModelRc<TickRowData> {
    let rows: Vec<TickRowData> = items
        .iter()
        .map(|i| TickRowData {
            title: i.name.clone().into(),
            line: SharedString::new(),
            ticked: i.done,
            own,
            remove_spoken: fill("rc_remove_x", &[&i.name]).into(),
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}

fn show_shop(win: &RecipesWindow, st: &mut Ui) {
    let ha = recipes_logic::shop::tab_is_ha(&st.t());
    let list_name = st
        .tabs
        .ha_list
        .as_ref()
        .map(|(_, n)| n.clone())
        .unwrap_or_else(|| w("rc_shop_ha_shopping"));
    win.set_s_line(recipes_logic::shop::tab_line(&st.t(), &list_name).into());
    win.set_s_can_add(true);
    let items: Vec<ShopItem> = if ha {
        st.tabs.ha.clone().unwrap_or_default()
    } else {
        st.t().shop.clone()
    };
    let buy: Vec<&ShopItem> = items.iter().filter(|i| !i.done).collect();
    let got: Vec<&ShopItem> = items.iter().filter(|i| i.done).collect();
    st.tabs.buy_ids = buy.iter().map(|i| i.id.clone()).collect();
    st.tabs.got_ids = got.iter().map(|i| i.id.clone()).collect();
    win.set_s_to_buy_label(count("rc_shop_to_buy", i64::try_from(buy.len()).unwrap_or(0)).into());
    win.set_s_got_label(count("rc_shop_got", i64::try_from(got.len()).unwrap_or(0)).into());
    win.set_s_to_buy(tick_rows(&buy, !ha));
    win.set_s_got(tick_rows(&got, !ha));
    win.set_s_note(
        w(if ha {
            "rc_shop_tab_ha_note"
        } else {
            "rn_shop_here_note"
        })
        .into(),
    );
    win.set_s_status(
        if ha && st.tabs.ha_fetching && st.tabs.ha.is_none() {
            w("rc_shop_loading")
        } else if ha {
            st.tabs.ha_status.clone()
        } else {
            String::new()
        }
        .into(),
    );
    win.set_s_empty(
        if items.is_empty() && !(ha && st.tabs.ha.is_none()) {
            w("rc_shop_empty")
        } else {
            String::new()
        }
        .into(),
    );
}

// ---------------------------------------------------------------- Home Assistant, away from the screen

/// Which Home Assistant this phone can use, and its lists: the server's when it's connected there, else the
/// app's own, else none. Runs the network.
pub(crate) enum Via {
    Server(Arc<plenty_sync::Client>, Vec<(String, String)>),
    App(
        Arc<dyn recipes_logic::shop::HaNet + Send + Sync>,
        String,
        String,
        Vec<(String, String)>,
    ),
}

use std::sync::Arc;

fn via(
    phone_client: Option<Arc<plenty_sync::Client>>,
    net: Option<Arc<dyn recipes_logic::shop::HaNet + Send + Sync>>,
    url: String,
    token: Option<String>,
) -> Result<Via, String> {
    if let Some(c) = phone_client.filter(|c| c.is_joined()) {
        if let Some(lists) = c
            .hello()
            .ok()
            .as_ref()
            .and_then(recipes_logic::shop::server_lists)
        {
            return Ok(Via::Server(c, lists));
        }
    }
    match (net, token) {
        (Some(n), Some(t)) if !url.is_empty() => {
            let lists = recipes_logic::shop::app_lists(n.as_ref(), &url, &t)?;
            Ok(Via::App(n, url, t, lists))
        }
        _ => Err(w("rc_shop_no_ha")),
    }
}

fn lists_of(v: &Via) -> &[(String, String)] {
    match v {
        Via::Server(_, l) => l,
        Via::App(_, _, _, l) => l,
    }
}

/// Fetches Home Assistant's list for the Shop tab ("Getting your shopping list…").
pub(crate) fn fetch_ha(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if !recipes_logic::shop::tab_is_ha(&st.t()) || st.tabs.ha_fetching {
        return;
    }
    st.tabs.ha_fetching = true;
    let client = phone.client();
    let net = phone.ha_net();
    let url = recipes_logic::shop::ha_url(&st.t());
    let token = phone.ha_token();
    let picked = recipes::json::text(
        &st.t().state.settings_of(recipes::settings::SHOP),
        "ha_list",
    );
    let k = st.k.clone();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let r = via(client, net, url, token).and_then(|v| {
            let list = recipes::shopping::pick_list(lists_of(&v), &picked)
                .cloned()
                .ok_or_else(|| w("rc_shop_no_lists"))?;
            let items = match &v {
                Via::Server(c, _) => {
                    recipes_logic::shop::server_rows(&kept::ClientServer(c), &list.0)?
                        .into_iter()
                        .map(|(i, _)| i)
                        .collect()
                }
                Via::App(n, u, t, _) => recipes_logic::shop::app_items(n.as_ref(), u, t, &list.0)?,
            };
            Ok((list, items))
        });
        let _ = k;
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = weak.upgrade() else { return };
            HA_ANSWER.with(|h| *h.borrow_mut() = Some(r));
            win.invoke_file_in("ha_fetched".into());
        });
    });
}

type HaAnswer = Result<((String, String), Vec<ShopItem>), String>;

thread_local! {
    static HA_ANSWER: RefCell<Option<HaAnswer>> = const { RefCell::new(None) };
}

/// Home Assistant's list came back.
pub(crate) fn ha_fetched(win: &RecipesWindow, st: &mut Ui) {
    st.tabs.ha_fetching = false;
    match HA_ANSWER.with(|h| h.borrow_mut().take()) {
        Some(Ok((list, items))) => {
            st.tabs.ha_list = Some(list);
            st.tabs.ha = Some(items);
            st.tabs.ha_status.clear();
        }
        Some(Err(e)) => {
            st.tabs.ha = Some(Vec::new());
            st.tabs.ha_status = e;
        }
        None => {}
    }
    if win.get_screen() == 0 && win.get_tab() == 4 {
        show_shop(win, st);
    }
}

/// Something done to Home Assistant's list (tick, clear ticked, add), then it's fetched again.
fn ha_do(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, what: HaDo) {
    let client = phone.client();
    let net = phone.ha_net();
    let url = recipes_logic::shop::ha_url(&st.t());
    let token = phone.ha_token();
    let picked = recipes::json::text(
        &st.t().state.settings_of(recipes::settings::SHOP),
        "ha_list",
    );
    let weak = win.as_weak();
    let seed = phone.seed();
    let now = phone.now();
    let zone = phone.zone();
    std::thread::spawn(move || {
        let quiet = SeedPhone { now, zone, seed };
        let r = via(client, net, url, token).and_then(|v| {
            let list = recipes::shopping::pick_list(lists_of(&v), &picked)
                .cloned()
                .ok_or_else(|| w("rc_shop_no_lists"))?;
            match (&v, &what) {
                (Via::Server(c, _), HaDo::Add(names)) => recipes_logic::shop::server_add(
                    &kept::ClientServer(c),
                    &quiet,
                    &list.0,
                    &list.1,
                    names,
                )?,
                (Via::App(n, u, t, _), HaDo::Add(names)) => {
                    recipes_logic::shop::app_add(n.as_ref(), u, t, &list.0, names)?
                }
                (Via::Server(c, _), HaDo::Tick(id, done)) => recipes_logic::shop::server_set_done(
                    &kept::ClientServer(c),
                    &list.0,
                    std::slice::from_ref(id),
                    *done,
                )?,
                (Via::App(n, u, t, _), HaDo::Tick(id, done)) => {
                    recipes_logic::shop::app_set_done(n.as_ref(), u, t, &list.0, id, *done)?
                }
                (Via::Server(c, _), HaDo::Clear) => {
                    recipes_logic::shop::server_clear_done(&kept::ClientServer(c), &list.0)?
                }
                (Via::App(n, u, t, _), HaDo::Clear) => {
                    recipes_logic::shop::app_clear_done(n.as_ref(), u, t, &list.0)?
                }
            }
            Ok(match &what {
                HaDo::Add(names) => recipes_logic::shop::added_ha_words(names.len(), &list.1),
                _ => String::new(),
            })
        });
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = weak.upgrade() else { return };
            match r {
                Ok(said) => {
                    if !said.is_empty() {
                        win.set_can_undo(false);
                        win.set_message(said.into());
                    }
                }
                Err(e) => {
                    win.set_can_undo(false);
                    win.set_message(format!("{} {e}", w("rc_shop_ha_failed")).into());
                }
            }
            win.invoke_file_in("ha_refetch".into());
        });
    });
}

enum HaDo {
    Add(Vec<String>),
    Tick(String, bool),
    Clear,
}

/// A phone for a thread: the time and a seed for ids.
struct SeedPhone {
    now: i64,
    zone: String,
    seed: Vec<u8>,
}

impl recipes_logic::phone::Phone for SeedPhone {
    fn now(&self) -> i64 {
        self.now
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> Vec<u8> {
        self.seed.clone()
    }
    fn app_dir(&self) -> Option<std::path::PathBuf> {
        None
    }
}

// ---------------------------------------------------------------- the shopping list's dialogs

/// Add to shopping list: the names, each changeable first (handover §5.6, §7.3). The first time, the question.
pub(crate) fn add_to_list(win: &RecipesWindow, st: &mut Ui, names: Vec<String>, title: &str) {
    if names.is_empty() {
        say(win, Some(w("rc_shop_nothing")));
        return;
    }
    st.tabs.names = names.into_iter().map(|n| (true, n)).collect();
    let mode = recipes_logic::shop::mode(&st.t());
    win.set_sn_title(title.into());
    win.set_sn_body(
        w(if mode == recipes::shopping::MODE_HA {
            "rc_shop_goes_ha"
        } else {
            "rc_shop_goes_here"
        })
        .into(),
    );
    win.set_sn_main(w("rc_shop_add").into());
    win.set_sn_problem(SharedString::new());
    win.set_sn_tip(
        if mode == recipes::shopping::MODE_HA {
            w("rc_shop_restock_short")
        } else {
            String::new()
        }
        .into(),
    );
    show_names(win, st);
    win.set_dialog(31);
}

fn show_names(win: &RecipesWindow, st: &Ui) {
    let rows: Vec<RName> = st
        .tabs
        .names
        .iter()
        .map(|(on, n)| RName {
            on: *on,
            text: n.clone().into(),
            spoken: fill("rc_shop_include_x", &[n]).into(),
        })
        .collect();
    win.set_sn_names(ModelRc::new(VecModel::from(rows)));
}

fn names_done(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let names: Vec<String> = st
        .tabs
        .names
        .iter()
        .filter(|(on, n)| *on && !n.trim().is_empty())
        .map(|(_, n)| n.trim().to_string())
        .collect();
    if names.is_empty() {
        win.set_sn_problem(w("rc_shop_none_ticked").into());
        return;
    }
    win.set_dialog(0);
    let mode = recipes_logic::shop::mode(&st.t());
    if mode.is_empty() {
        // the first use asks: Home Assistant (when there might be one) or the app's own list
        st.tabs.names = names.into_iter().map(|n| (true, n)).collect();
        let ha_here = !recipes_logic::shop::ha_url(&st.t()).is_empty();
        let joined = Ui::joined(phone);
        if ha_here || joined {
            let body = w(if joined {
                "rc_shop_first_ha_server"
            } else {
                "rc_shop_first_ha_app"
            });
            confirm(
                win,
                st,
                "shop_first",
                &w("rc_shop_first_title"),
                &body,
                &w("rc_shop_use_ha"),
                &w("rc_shop_keep_here"),
                false,
            );
        } else {
            set_mode(st, recipes::shopping::MODE_HERE);
            let names: Vec<String> = st.tabs.names.iter().map(|(_, n)| n.clone()).collect();
            add_here(win, st, phone, &names);
            say(win, Some(w("rc_shop_first_here_body")));
        }
        return;
    }
    if mode == recipes::shopping::MODE_HA {
        ha_do(win, st, phone, HaDo::Add(names));
    } else {
        add_here(win, st, phone, &names);
    }
}

fn set_mode(st: &mut Ui, mode: &str) {
    let mut t = st.t();
    recipes_logic::pages::set(
        &mut t,
        "mode",
        &plenty_ui::settings::Value::Text(mode.into()),
    );
    t.state.shop_asked = true;
    let _ = t.save_state();
}

fn add_here(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, names: &[String]) {
    let said = {
        let mut t = st.t();
        recipes_logic::shop::add_here(&mut t, phone, names)
    };
    words(win, st);
    say(win, said.ok());
}

// ---------------------------------------------------------------- the share sheet

/// Opens the share sheet for a recipe (`recipe:<id>`) or a book (`book:<name>`).
pub(crate) fn open_share(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    let people: Vec<(String, String)> = phone.client().map(|c| c.people()).unwrap_or_default();
    let me = phone
        .client()
        .and_then(|c| c.person_id())
        .unwrap_or_default();
    let people: Vec<(String, String)> = people.into_iter().filter(|(p, _)| *p != me).collect();
    let joined = Ui::joined(phone);
    let (share, place, title) = {
        let t = st.t();
        if let Some(id) = what.strip_prefix("recipe:") {
            let Some(r) = t.recipe(id) else { return };
            let place = match r.place.as_str() {
                recipes::recipe::place::FAMILY => Place::Family,
                recipes::recipe::place::DEVICE => Place::Device,
                _ => Place::Account,
            };
            (r.share.clone(), place, fill("rc_share_book_x", &[&r.name]))
        } else {
            let name = what.strip_prefix("book:").unwrap_or("");
            let share = recipes::books::all(&t.books, &t.recipes)
                .into_iter()
                .find(|b| b.name == name)
                .map(|b| b.share)
                .unwrap_or_default();
            let place = if recipes::books::is_shared(&share) {
                Place::Family
            } else {
                Place::Account
            };
            (share, place, fill("rc_share_book_x", &[name]))
        }
    };
    let sheet = Sheet::new(
        Some(&share),
        place,
        &people,
        joined,
        what.starts_with("recipe:"),
        true,
    );
    st.sharing = Some((sheet, what.to_string()));
    win.set_sh_title(title.into());
    win.set_sh_rights(plenty_ui::words::word("plenty_share_rights_info").into());
    win.set_sh_off(plenty_ui::words::word("plenty_share_off").into());
    win.set_sh_view(plenty_ui::words::word("plenty_share_view").into());
    win.set_sh_edit(plenty_ui::words::word("plenty_share_edit").into());
    show_share(win, st);
    win.set_dialog(32);
}

fn show_share(win: &RecipesWindow, st: &Ui) {
    let Some((sheet, _)) = &st.sharing else {
        return;
    };
    let places: Vec<crate::SharePlace> = sheet
        .place_rows()
        .into_iter()
        .map(|p| crate::SharePlace {
            title: p.title.into(),
            info: p.info.into(),
            on: p.on,
            warn: p.warn,
        })
        .collect();
    win.set_sh_places(ModelRc::new(VecModel::from(places)));
    win.set_sh_note(sheet.family_note().unwrap_or_default().into());
    let people: Vec<crate::SharePerson> = sheet
        .people_rows()
        .into_iter()
        .map(|p| crate::SharePerson {
            name: p.name.into(),
            sub: p.sub.into(),
            right: p.right,
            allow_off: p.allow_off,
        })
        .collect();
    win.set_sh_people(ModelRc::new(VecModel::from(people)));
}

pub(crate) fn share_place(win: &RecipesWindow, st: &mut Ui, i: usize) {
    let Some((sheet, _)) = st.sharing.as_mut() else {
        return;
    };
    if let Some(p) = sheet.place_rows().get(i) {
        sheet.set_place(p.place);
    }
    show_share(win, st);
}

pub(crate) fn share_right(win: &RecipesWindow, st: &mut Ui, row: usize, right: i32) {
    if let Some((sheet, _)) = st.sharing.as_mut() {
        sheet.set_right(row, right);
    }
    show_share(win, st);
}

pub(crate) fn share_done(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((sheet, what)) = st.sharing.take() else {
        return;
    };
    let (share, place) = sheet.result();
    let said = {
        let mut t = st.t();
        if let Some(id) = what.strip_prefix("recipe:") {
            if let Some(mut r) = t.recipe(id).cloned() {
                r.place = match place {
                    Place::Family => recipes::recipe::place::FAMILY,
                    Place::Device => recipes::recipe::place::DEVICE,
                    Place::Account => recipes::recipe::place::ACCOUNT,
                }
                .into();
                r.share = share;
                let _ = recipes_logic::act::save(&mut t, phone, r);
            }
            None
        } else {
            let name = what.strip_prefix("book:").unwrap_or("");
            let share = if place == Place::Family {
                share
            } else {
                "private".into()
            };
            recipes_logic::act::share_book(&mut t, phone, name, &share).ok()
        }
    };
    say(win, said);
    crate::refresh(win, st, phone);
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
        "sort" => {
            {
                let mut t = st.t();
                recipes_logic::pages::set(
                    &mut t,
                    "sort",
                    &plenty_ui::settings::Value::Text(v.into()),
                );
            }
            st.tabs.sort_once = None;
            show_main(win, st, phone);
        }
        "books_add" => match v {
            "new" => ask_text(
                win,
                st,
                "new_book",
                &w("rc_new_book"),
                "",
                &w("rc_name"),
                "",
                &w("rc_save"),
                false,
            ),
            "scan" => crate::forms::open_scan(win, st, phone, None),
            "pdf" => crate::forms::pick_pdf_book(win, st, phone),
            _ => {}
        },
        "book" => {
            let name = st.tabs.book_menu.clone();
            match v {
                "open" => open_book(win, st, phone, &name),
                "share" => {
                    if Ui::joined(phone) {
                        open_share(win, st, phone, &format!("book:{name}"));
                    } else {
                        say(win, Some(w("rc_book_share_needs_connect")));
                    }
                }
                "once" => {
                    let text = {
                        let t = st.t();
                        let rs: Vec<recipes::recipe::Recipe> = t
                            .recipes
                            .iter()
                            .filter(|r| r.books.contains(&name))
                            .cloned()
                            .collect();
                        recipes::export::send_text(&rs, &recipes_logic::data::Folder(&t)).ok()
                    };
                    if let Some(text) = text {
                        crate::send_once(win, phone, &name, &text);
                    }
                }
                "pdf" => {
                    // today's date before the lock: it reads the settings too
                    let day = crate::show_date_of(st, phone, today_date());
                    let bytes = {
                        let t = st.t();
                        let rs: Vec<&recipes::recipe::Recipe> = t
                            .recipes
                            .iter()
                            .filter(|r| r.books.contains(&name))
                            .collect();
                        recipes_logic::pdf::book(&name, &rs, &day)
                    };
                    pdf_menu(win, st, &name, bytes);
                }
                "rename" => ask_text(
                    win,
                    st,
                    "rename_book",
                    &w("rc_rename"),
                    "",
                    &w("rc_name"),
                    &name,
                    &w("rc_save"),
                    false,
                ),
                "delete" => confirm(
                    win,
                    st,
                    "delete_book",
                    &w("rc_delete_book"),
                    &fill("rc_delete_book_body", &[&name]),
                    &w("rc_delete"),
                    &w("cancel"),
                    true,
                ),
                _ => {}
            }
        }
        "plan_more" | "week_list" => match v {
            "add" => {
                let names = week_names(st, phone);
                add_to_list(win, st, names, &w("rc_shop_week_title"));
            }
            "text" => {
                let text = {
                    // the week before the lock: it reads the settings too (it hung)
                    let week = week_days(st, phone);
                    let t = st.t();
                    let rs = recipes::plan::week_recipes(&t.plan, &t.recipes, &week);
                    recipes::shopping::week_text(&rs)
                };
                phone.share_text(&w("rc_shop_week_title"), &text);
            }
            "pdf" => {
                let bytes = week_pdf(st, phone);
                let name = fill(
                    "rc_pdf_week_file",
                    &[&recipes::plan::week_words(&week_days(st, phone))],
                );
                pdf_menu(win, st, &name, bytes);
            }
            _ => {}
        },
        "pdf" => {
            if let Some((name, bytes)) = PDF.with(|p| p.borrow_mut().take()) {
                crate::share_pdf(win, phone, &name, bytes, v == "print");
            }
        }
        "meal" => {
            let id = st.tabs.meal.clone();
            match v {
                "open" => {
                    let rid = st
                        .t()
                        .plan
                        .iter()
                        .find(|e| e.id == id)
                        .map(|e| e.recipe_id.clone())
                        .unwrap_or_default();
                    if !rid.is_empty() {
                        crate::recipe::open_recipe(win, st, phone, &rid);
                    }
                }
                "move" => {
                    let day = st
                        .t()
                        .plan
                        .iter()
                        .find(|e| e.id == id)
                        .map(|e| e.day.clone())
                        .unwrap_or_default();
                    ask_date(win, st, phone, "move_meal", &w("rc_move_day"), &day);
                }
                "off" => {
                    let gone = {
                        let mut t = st.t();
                        recipes_logic::act::take_off(&mut t, phone, &id)
                            .ok()
                            .flatten()
                    };
                    if let Some(e) = gone {
                        say_undo(win, st, &w("rn_taken_off"), Undo::Meal(e));
                    }
                    show_main(win, st, phone);
                }
                _ => {}
            }
        }
        "shop_more" => match v {
            "text" => {
                let text = recipes_logic::shop::as_text(&st.t().shop);
                phone.share_text(&w("rc_shop_title"), &text);
            }
            "clear" => {
                if recipes_logic::shop::tab_is_ha(&st.t()) {
                    ha_do(win, st, phone, HaDo::Clear);
                } else {
                    {
                        let mut t = st.t();
                        let _ = recipes_logic::shop::clear_ticked_here(&mut t, phone);
                    }
                    show_main(win, st, phone);
                }
            }
            _ => {}
        },
        "select_more" => {
            if v == "once" {
                let text = {
                    let t = st.t();
                    let rs: Vec<recipes::recipe::Recipe> = t
                        .recipes
                        .iter()
                        .filter(|r| st.tabs.selected.contains(&r.id))
                        .cloned()
                        .collect();
                    recipes::export::send_text(&rs, &recipes_logic::data::Folder(&t)).ok()
                };
                let n = i64::try_from(st.tabs.selected.len()).unwrap_or(0);
                if let Some(text) = text {
                    crate::send_once(win, phone, &recipes_logic::count("rc_recipes_n", n), &text);
                }
            }
        }
        _ => return false,
    }
    true
}

thread_local! {
    static PDF: RefCell<Option<(String, Vec<u8>)>> = const { RefCell::new(None) };
}

/// Print or share a PDF made.
pub(crate) fn pdf_menu(win: &RecipesWindow, st: &mut Ui, name: &str, bytes: Vec<u8>) {
    PDF.with(|p| *p.borrow_mut() = Some((name.to_string(), bytes)));
    menu(
        win,
        st,
        "pdf",
        vec![
            (w("rc_pdf_print"), "print".into(), false),
            (w("rc_pdf_share"), "share".into(), false),
        ],
    );
}

fn week_names(st: &Ui, phone: &dyn AppPhone) -> Vec<String> {
    // the week before the lock: it reads the settings too (it hung)
    let week = week_days(st, phone);
    let t = st.t();
    let rs = recipes::plan::week_recipes(&t.plan, &t.recipes, &week);
    let mut out: Vec<String> = Vec::new();
    for l in recipes::shopping::week_lines(&rs) {
        let n = recipes::shopping::name(&l);
        if !n.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(&n)) {
            out.push(n);
        }
    }
    out
}

fn week_pdf(st: &Ui, phone: &dyn AppPhone) -> Vec<u8> {
    let week = week_days(st, phone);
    // today's date before the lock: it reads the settings too
    let day = crate::show_date_of(st, phone, today_date());
    let t = st.t();
    let days: Vec<(String, Vec<String>)> = views::week(&t, &week, today_date())
        .into_iter()
        .map(|d| {
            (
                d.long,
                d.meals
                    .into_iter()
                    .map(|m| format!("{} · {}", m.slot, m.name))
                    .collect(),
            )
        })
        .collect();
    let rs = recipes::plan::week_recipes(&t.plan, &t.recipes, &week);
    let list = recipes::shopping::week_lines(&rs);
    let title = fill(
        "rc_pdf_week_title",
        &[&views::long_day(week[0]), &views::long_day(week[6])],
    );
    recipes_logic::pdf::week(&title, &days, &list, &day)
}

/// Opens a book: the Recipes tab with its chip.
pub(crate) fn open_book(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, name: &str) {
    st.tabs.book = Some(name.to_string());
    st.tabs.chip = 4;
    st.tabs.query.clear();
    win.set_main_search(SharedString::new());
    go_tab(win, st, phone, 0);
}

pub(crate) fn chose(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "add_meal_slot" => {
            st.tabs.add_slot = v.to_string();
            crate::forms::open_picker(win, st, phone);
        }
        _ => return false,
    }
    true
}

pub(crate) fn confirmed(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "delete_book" => {
            let name = st.tabs.book_menu.clone();
            {
                let mut t = st.t();
                let _ = recipes_logic::act::delete_book(&mut t, phone, &name);
            }
            if st.tabs.book.as_deref() == Some(&name) {
                st.tabs.book = None;
                st.tabs.chip = 0;
            }
            show_main(win, st, phone);
        }
        "shop_first" | "shop_first:other" => {
            let ha = what == "shop_first";
            set_mode(
                st,
                if ha {
                    recipes::shopping::MODE_HA
                } else {
                    recipes::shopping::MODE_HERE
                },
            );
            let names: Vec<String> = st.tabs.names.iter().map(|(_, n)| n.clone()).collect();
            if ha {
                ha_do(win, st, phone, HaDo::Add(names));
            } else {
                add_here(win, st, phone, &names);
            }
            words(win, st);
        }
        "bin_explained" => {
            let words0 = std::mem::take(&mut st.undo_words);
            if let Some(u) = st.undo.clone() {
                say_undo(win, st, &words0, u);
            }
        }
        _ => return false,
    }
    true
}

pub(crate) fn text_done(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> Option<bool> {
    match what {
        "new_book" => {
            let made = {
                let mut t = st.t();
                recipes_logic::act::new_book(&mut t, phone, text).unwrap_or(false)
            };
            if !made && !text.trim().is_empty() {
                win.set_text_problem(w("rn_book_taken").into());
                return Some(true);
            }
            show_main(win, st, phone);
            Some(false)
        }
        "rename_book" => {
            let from = st.tabs.book_menu.clone();
            let ok = {
                let mut t = st.t();
                recipes_logic::act::rename_book(&mut t, phone, &from, text).unwrap_or(false)
            };
            if !ok {
                win.set_text_problem(w("rn_book_taken").into());
                return Some(true);
            }
            if st.tabs.book.as_deref() == Some(&from) {
                st.tabs.book = Some(text.trim().to_string());
            }
            show_main(win, st, phone);
            Some(false)
        }
        _ => None,
    }
}

pub(crate) fn ticks_done(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    ticks: &[bool],
) -> bool {
    if what != "select_book" {
        return false;
    }
    let books: Vec<String> = {
        let t = st.t();
        recipes::books::all(&t.books, &t.recipes)
            .into_iter()
            .map(|b| b.name)
            .collect()
    };
    {
        let mut t = st.t();
        for id in st.tabs.selected.clone() {
            for (i, b) in books.iter().enumerate() {
                if ticks.get(i).copied().unwrap_or(false) {
                    let _ = recipes_logic::act::set_in_book(&mut t, phone, &id, b, true);
                }
            }
        }
    }
    st.tabs.selected.clear();
    show_main(win, st, phone);
    true
}

pub(crate) fn date_picked(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    iso: &str,
) -> bool {
    if what != "move_meal" {
        return false;
    }
    if let Ok(d) = iso.parse::<Date>() {
        let id = st.tabs.meal.clone();
        let mut t = st.t();
        let _ = recipes_logic::act::move_meal(&mut t, phone, &id, d);
    }
    show_main(win, st, phone);
    true
}

/// Deletes recipes to the bin with Undo; the first delete explains the bin once.
pub(crate) fn delete_recipes(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    ids: Vec<String>,
) {
    let mut explain = false;
    {
        let mut t = st.t();
        for id in &ids {
            if let Ok(recipes_logic::act::Deleted::ExplainBin) =
                recipes_logic::act::delete(&mut t, phone, id)
            {
                explain = true;
            }
        }
    }
    let said = w("rn_moved_to_bin");
    if explain {
        st.undo = Some(Undo::Deleted(ids));
        st.undo_words = said;
        let title = plenty_ui::words::word("plenty_bin_told_title").to_string();
        let body = plenty_ui::words::word("plenty_bin_told").replace("%1$d", "30");
        confirm(win, st, "bin_explained", &title, &body, &w("ok"), "", false);
    } else {
        say_undo(win, st, &said, Undo::Deleted(ids));
    }
}

/// Undo.
fn undo(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(u) = st.undo.take() else { return };
    {
        let mut t = st.t();
        match u {
            Undo::Deleted(ids) => {
                for id in ids {
                    let _ = recipes_logic::act::bring_back(&mut t, phone, &id);
                }
            }
            Undo::Meal(e) => {
                let _ = recipes_logic::act::put_meal_back(&mut t, phone, e);
            }
            Undo::Shop(i) => {
                let _ = recipes_logic::shop::put_back_here(&mut t, phone, i);
            }
            Undo::Cooked(c) => {
                let mut list = t.history.clone();
                list.push(c);
                let now = phone.now();
                let _ = t.save_history(list, now);
            }
        }
    }
    win.set_message(SharedString::new());
    crate::refresh(win, st, phone);
}

/// Back on the tabs: clears the search, then the chip, then goes to Recipes, then the app closes (the window does).
fn tabs_back(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if win.get_tab() != 0 {
        go_tab(win, st, phone, 0);
    } else if !st.tabs.query.is_empty() || !win.get_main_search().is_empty() {
        st.tabs.query.clear();
        win.set_main_search(SharedString::new());
        show_main(win, st, phone);
    } else if st.tabs.chip != 0 || st.tabs.sort_once.is_some() {
        st.tabs.chip = 0;
        st.tabs.book = None;
        st.tabs.sort_once = None;
        show_main(win, st, phone);
    }
}

pub(crate) fn wire(win: &RecipesWindow, st: &Rc<RefCell<crate::Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_screen_back, || {
        let mut s = st_mut!(st);
        let screen = win.get_screen();
        match screen {
            10..=19 => {
                crate::recipe::screen_back(&win, &mut s, phone.as_ref(), screen);
            }
            _ => {
                screens_home(&win, &mut s, phone.as_ref());
            }
        }
    });
    on!(win, st, phone, on_tabs_back, || {
        let mut s = st_mut!(st);
        tabs_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_tab_chosen, |i| {
        let mut s = st_mut!(st);
        go_tab(&win, &mut s, phone.as_ref(), i);
    });
    on!(win, st, phone, on_main_searched, |q| {
        let mut s = st_mut!(st);
        s.tabs.query = q.to_string();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_chip_chosen, |i| {
        let mut s = st_mut!(st);
        s.tabs.chip = usize::try_from(i).unwrap_or(0);
        if s.tabs.chip != 4 {
            s.tabs.book = None;
        }
        s.tabs.sort_once = None;
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sort_tapped, || {
        let mut s = st_mut!(st);
        let now = views::sort_of(&s.t()).key().to_string();
        let items = [
            ("rc_sort_recent", "recent"),
            ("rc_sort_az", "az"),
            ("rc_sort_quick", "quick"),
            ("rc_sort_cooked", "cooked"),
        ]
        .iter()
        .map(|(k, v)| (w(k), (*v).to_string()))
        .collect();
        menu_ticked(&win, &mut s, "sort", items, &now);
    });
    on!(win, st, phone, on_more_tapped, || {
        let mut s = st_mut!(st);
        if win.get_tab() == 2 {
            menu(
                &win,
                &mut s,
                "plan_more",
                vec![(w("rc_pdf_week"), "pdf".into(), false)],
            );
        } else {
            let ha = recipes_logic::shop::tab_is_ha(&s.t());
            let mut items = Vec::new();
            if !ha {
                items.push((w("rc_shop_send_text"), "text".into(), false));
            }
            items.push((w("rc_shop_clear_ticked"), "clear".into(), false));
            menu(&win, &mut s, "shop_more", items);
        }
    });
    on!(win, st, phone, on_add_tapped, || {
        let mut s = st_mut!(st);
        match win.get_tab() {
            2 => start_add_meal(&win, &mut s, phone.as_ref(), &today_date().to_string()),
            3 => {
                let items = vec![
                    (w("rc_new_book"), "new".into(), false),
                    (w("rc_scan_cookbook"), "scan".into(), false),
                    (w("rc_import_pdf_book"), "pdf".into(), false),
                ];
                menu_at(&win, &mut s, "books_add", items, true);
            }
            _ => {
                let book = if s.tabs.chip == 4 {
                    s.tabs.book.clone()
                } else {
                    None
                };
                s.forms.into_book = book;
                crate::forms::open_add(&win, &mut s, phone.as_ref(), None);
            }
        }
    });
    on!(win, st, phone, on_r_empty_tapped, || {
        let mut s = st_mut!(st);
        crate::forms::open_add(&win, &mut s, phone.as_ref(), None);
    });
    on!(win, st, phone, on_r_scan_tapped, || {
        let mut s = st_mut!(st);
        crate::forms::open_scan(&win, &mut s, phone.as_ref(), Some(true));
    });
    on!(win, st, phone, on_r_pick, |i| {
        let mut s = st_mut!(st);
        match i {
            0 | 1 => {
                s.tabs.ask = Ask::default();
                if i == 0 {
                    s.tabs.ask.max_minutes = 30;
                } else {
                    s.tabs.ask.efforts = vec![Effort::Easy];
                }
                go_tab(&win, &mut s, phone.as_ref(), 1);
            }
            2 => {
                // the list sorted by Not cooked lately, without changing the saved sort
                s.tabs.sort_once = Some(Sort::NotCookedLately);
                show_main(&win, &mut s, phone.as_ref());
            }
            _ => go_tab(&win, &mut s, phone.as_ref(), 1),
        }
    });
    on!(win, st, phone, on_r_card_tapped, |i| {
        let mut s = st_mut!(st);
        let Some(id) = s
            .tabs
            .shown
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        if !s.tabs.selected.is_empty() {
            toggle_selected(&mut s, &id);
            show_main(&win, &mut s, phone.as_ref());
        } else {
            crate::recipe::open_recipe(&win, &mut s, phone.as_ref(), &id);
        }
    });
    on!(win, st, phone, on_r_card_held, |i| {
        let mut s = st_mut!(st);
        if let Some(id) = s
            .tabs
            .shown
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            toggle_selected(&mut s, &id);
            show_main(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_r_tonight_tapped, || {
        let mut s = st_mut!(st);
        if let Some(id) = s.tabs.tonight.clone() {
            crate::recipe::open_recipe(&win, &mut s, phone.as_ref(), &id);
        }
    });
    on!(win, st, phone, on_select_close, || {
        let mut s = st_mut!(st);
        s.tabs.selected.clear();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_favourite, || {
        let mut s = st_mut!(st);
        {
            let mut t = s.t();
            let all_fav = s
                .tabs
                .selected
                .iter()
                .all(|id| t.recipe(id).is_some_and(|r| r.favourite));
            for id in s.tabs.selected.clone() {
                let _ = recipes_logic::act::favourite(&mut t, phone.as_ref(), &id, !all_fav);
            }
        }
        s.tabs.selected.clear();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_book, || {
        let mut s = st_mut!(st);
        let books: Vec<(String, bool, bool)> = {
            let t = s.t();
            recipes::books::all(&t.books, &t.recipes)
                .into_iter()
                .map(|b| (b.name, false, true))
                .collect()
        };
        ask_ticks(
            &win,
            &mut s,
            "select_book",
            &w("rc_add_to_book"),
            "",
            books,
            &w("rc_add_to_book"),
            &w("rc_new_book_dots"),
        );
    });
    on!(win, st, phone, on_select_delete, || {
        let mut s = st_mut!(st);
        let ids = std::mem::take(&mut s.tabs.selected);
        delete_recipes(&win, &mut s, phone.as_ref(), ids);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_select_more, || {
        let mut s = st_mut!(st);
        menu(
            &win,
            &mut s,
            "select_more",
            vec![(w("rc_send_once"), "once".into(), false)],
        );
    });
    on!(win, st, phone, on_undo, || {
        let mut s = st_mut!(st);
        undo(&win, &mut s, phone.as_ref());
    });
    // Find
    on!(win, st, phone, on_f_added, |text| {
        let mut s = st_mut!(st);
        s.tabs.ask.add_typed(&text);
        win.set_f_typed(SharedString::new());
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_removed, |i| {
        let mut s = st_mut!(st);
        let i = usize::try_from(i).unwrap_or(usize::MAX);
        if i < s.tabs.ask.ingredients.len() {
            s.tabs.ask.ingredients.remove(i);
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_any_all_picked, |i| {
        let mut s = st_mut!(st);
        s.tabs.ask.need_all = i == 1;
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_time, |i| {
        let mut s = st_mut!(st);
        let m = TIMES
            .get(usize::try_from(i).unwrap_or(4))
            .copied()
            .unwrap_or(0);
        s.tabs.ask.max_minutes = if s.tabs.ask.max_minutes == m { 0 } else { m };
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_effort, |i| {
        let mut s = st_mut!(st);
        if let Some(e) = Effort::ALL.get(usize::try_from(i).unwrap_or(9)).copied() {
            if let Some(at) = s.tabs.ask.efforts.iter().position(|x| *x == e) {
                s.tabs.ask.efforts.remove(at);
            } else {
                s.tabs.ask.efforts.push(e);
            }
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_card_tapped, |i| {
        let mut s = st_mut!(st);
        if let Some(id) = s
            .tabs
            .found
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            crate::recipe::open_recipe(&win, &mut s, phone.as_ref(), &id);
        }
    });
    // Plan
    on!(win, st, phone, on_p_step, |by| {
        let mut s = st_mut!(st);
        s.tabs.week += i64::from(by);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_p_list, || {
        let mut s = st_mut!(st);
        let items = vec![
            (w("rc_shop_add_button"), "add".into(), false),
            (w("rc_week_send_text"), "text".into(), false),
            (w("rc_pdf_week"), "pdf".into(), false),
        ];
        menu(&win, &mut s, "week_list", items);
    });
    on!(win, st, phone, on_p_meal_tapped, |d, m| {
        let mut s = st_mut!(st);
        let Some(id) = s
            .tabs
            .meals
            .get(usize::try_from(d).unwrap_or(99))
            .and_then(|l| l.get(usize::try_from(m).unwrap_or(99)))
            .cloned()
        else {
            return;
        };
        let rid = s
            .t()
            .plan
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.recipe_id.clone())
            .unwrap_or_default();
        let here = !rid.is_empty() && s.t().recipe(&rid).is_some();
        if here {
            crate::recipe::open_recipe(&win, &mut s, phone.as_ref(), &rid);
        } else {
            meal_menu(&win, &mut s, &id, false);
        }
    });
    on!(win, st, phone, on_p_meal_held, |d, m| {
        let mut s = st_mut!(st);
        let Some(id) = s
            .tabs
            .meals
            .get(usize::try_from(d).unwrap_or(99))
            .and_then(|l| l.get(usize::try_from(m).unwrap_or(99)))
            .cloned()
        else {
            return;
        };
        let has = s
            .t()
            .plan
            .iter()
            .any(|e| e.id == id && !e.recipe_id.is_empty());
        meal_menu(&win, &mut s, &id, has);
    });
    on!(win, st, phone, on_p_add, |d| {
        let mut s = st_mut!(st);
        if let Some(day) = s.tabs.days.get(usize::try_from(d).unwrap_or(99)).copied() {
            start_add_meal(&win, &mut s, phone.as_ref(), &day.to_string());
        }
    });
    // Books
    on!(win, st, phone, on_b_tapped, |i| {
        let mut s = st_mut!(st);
        if let Some(name) = s
            .tabs
            .books
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        {
            open_book(&win, &mut s, phone.as_ref(), &name);
        }
    });
    on!(win, st, phone, on_b_options, |i| {
        let mut s = st_mut!(st);
        let Some(name) = s
            .tabs
            .books
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        s.tabs.book_menu = name;
        let items = vec![
            (w("rc_open"), "open".into(), false),
            (w("rc_share_book"), "share".into(), false),
            (w("rc_send_book_once"), "once".into(), false),
            (w("rc_book_pdf_card"), "pdf".into(), false),
            (w("rc_rename"), "rename".into(), false),
            (w("rc_delete_book"), "delete".into(), true),
        ];
        menu(&win, &mut s, "book", items);
    });
    // Shop
    on!(win, st, phone, on_s_added, |text| {
        let mut s = st_mut!(st);
        let name = text.trim().to_string();
        if name.is_empty() {
            return;
        }
        win.set_s_typed(SharedString::new());
        if recipes_logic::shop::tab_is_ha(&s.t()) {
            ha_do(&win, &mut s, phone.as_ref(), HaDo::Add(vec![name]));
        } else {
            {
                let mut t = s.t();
                let _ = recipes_logic::act::add_to_list(&mut t, phone.as_ref(), &[name]);
            }
            show_main(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_s_toggled, |ticked, i| {
        let mut s = st_mut!(st);
        let ids = if ticked {
            &s.tabs.got_ids
        } else {
            &s.tabs.buy_ids
        };
        let Some(id) = ids.get(usize::try_from(i).unwrap_or(usize::MAX)).cloned() else {
            return;
        };
        if recipes_logic::shop::tab_is_ha(&s.t()) {
            if let Some(list) = s.tabs.ha.as_mut() {
                if let Some(it) = list.iter_mut().find(|x| x.id == id) {
                    it.done = !ticked;
                }
            }
            ha_do(&win, &mut s, phone.as_ref(), HaDo::Tick(id, !ticked));
        } else {
            let mut t = s.t();
            let _ = recipes_logic::shop::tick_here(&mut t, phone.as_ref(), &id, !ticked);
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_removed, |ticked, i| {
        let mut s = st_mut!(st);
        let ids = if ticked {
            &s.tabs.got_ids
        } else {
            &s.tabs.buy_ids
        };
        let Some(id) = ids.get(usize::try_from(i).unwrap_or(usize::MAX)).cloned() else {
            return;
        };
        let gone = {
            let mut t = s.t();
            recipes_logic::shop::remove_here(&mut t, phone.as_ref(), &id)
                .ok()
                .flatten()
        };
        if let Some(g) = gone {
            let said = fill("rn_removed_x", &[&g.name]);
            say_undo(&win, &mut s, &said, Undo::Shop(g));
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    // the shopping names dialog
    on!(win, st, phone, on_sn_toggled, |i| {
        let mut s = st_mut!(st);
        if let Some(n) = s
            .tabs
            .names
            .get_mut(usize::try_from(i).unwrap_or(usize::MAX))
        {
            n.0 = !n.0;
        }
        show_names(&win, &s);
    });
    on!(win, st, phone, on_sn_edited, |i, text| {
        let mut s = st_mut!(st);
        if let Some(n) = s
            .tabs
            .names
            .get_mut(usize::try_from(i).unwrap_or(usize::MAX))
        {
            n.1 = text.to_string();
        }
    });
    on!(win, st, phone, on_sn_done, || {
        let mut s = st_mut!(st);
        names_done(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sn_tip_tapped, || {
        let mut s = st_mut!(st);
        win.set_dialog(0);
        confirm(
            &win,
            &mut s,
            "restock",
            &w("rc_shop_restock_title"),
            &w("rc_shop_restock_body"),
            &w("rc_shop_restock_open"),
            &w("rc_close"),
            false,
        );
    });
}

fn screens_home(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    words(win, st);
    show_main(win, st, phone);
    win.set_screen(0);
}

fn toggle_selected(st: &mut Ui, id: &str) {
    if let Some(at) = st.tabs.selected.iter().position(|x| x == id) {
        st.tabs.selected.remove(at);
    } else {
        st.tabs.selected.push(id.to_string());
    }
}

fn meal_menu(win: &RecipesWindow, st: &mut Ui, id: &str, open: bool) {
    st.tabs.meal = id.to_string();
    let mut items = Vec::new();
    if open {
        items.push((w("rc_open"), "open".into(), false));
    }
    items.push((w("rc_move_day"), "move".into(), false));
    items.push((w("rc_remove_from_plan"), "off".into(), true));
    menu(win, st, "meal", items);
}

/// Add a meal: Which meal? (the meals turned on), then Which recipe?
pub(crate) fn start_add_meal(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, day: &str) {
    st.tabs.add_day = day.to_string();
    let offered = views::meals_offered(&st.t());
    if offered.len() == 1 {
        st.tabs.add_slot = offered.first().map(|(s, _)| s.clone()).unwrap_or_default();
        crate::forms::open_picker(win, st, phone);
        return;
    }
    choose(
        win,
        st,
        "add_meal_slot",
        &w("rc_which_meal"),
        offered,
        views::DEFAULT_SLOT,
    );
}

use crate::choose;
