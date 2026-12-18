//! Add a recipe (handover §5.8: from a website, Paste text, Scan a cookbook, Write my own, Import a file), the
//! editor (§5.10: Tidy view, Plain text, Next to scan; the tool row; one pinned Save; "Save your changes?"), Scan a
//! cookbook (photos, picked photos, a PDF; reading in the background with Stop; the results; Keep for later or Throw
//! away), Cooking history (§4 #13), Which recipe? for Add a meal, a scanned page full size, and Your data's files.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use plenty_ui::list_pick;
use recipes::recipe::{nutrition, Effort, Ingredient, Recipe};
use recipes_logic::data::Ticks;
use recipes_logic::{count, fill, w};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::{
    ask_password, ask_text, ask_ticks, chip_rows, choose, confirm, hand_in, on, photo_image, say,
    show_settings, st_mut, strings, taken_in, AppPhone, ListPickAction, ListPickItem, Picked,
    RCooked, RFound, RecipesWindow, SettingsRowData, SettingsSectionData, Ui,
};

/// What the forms remember while they're open.
#[derive(Default)]
pub(crate) struct Forms {
    /// Add a recipe: the book it goes into (Add from inside a book).
    pub(crate) into_book: Option<String>,
    /// The editor: the recipe as it was when the editor opened, what it's for (`new`, `edit:<id>`, `found:<n>`),
    /// and where Back goes.
    pub(crate) editing: Option<Recipe>,
    pub(crate) edit_for: String,
    pub(crate) edit_back: i32,
    pub(crate) print: String,
    pub(crate) nutrition: Vec<String>,
    /// Add a recipe's link: the host confirmed on the person's own network.
    pub(crate) confirmed: Option<String>,
    /// Scan: a picture shown full size goes back to this screen.
    pub(crate) picture_back: i32,
    /// Which recipe?: the recipes' ids shown.
    pub(crate) picker: Vec<String>,
    /// Cooking history's rows' ids.
    pub(crate) history: Vec<String>,
    /// A file locked with a password, waiting for it.
    pub(crate) locked: Option<Picked>,
    pub(crate) lock_for: String,
    /// The editor's view last shown (the boxes and the plain text follow each other).
    pub(crate) last_view: i32,
    /// Scan: reading was stopped here; what's found so far shows, and Carry on (or opening the scan again) reads on.
    pub(crate) scan_paused: bool,
}

pub(crate) fn words(win: &RecipesWindow) {
    win.set_a_title(w("rc_add_recipe").into());
    win.set_a_website(w("rc_from_website").into());
    win.set_a_link_label(w("rc_paste_link").into());
    win.set_a_paste(w("rc_paste").into());
    win.set_a_hint(w("rc_paste_link_info").into());
    win.set_a_get(w("rc_get_it").into());
    win.set_a_busy_line(w("rc_preparing").into());
    win.set_a_other_label(w("rc_other_ways").into());
    win.set_a_private(w("rc_private_note").into());
    let row = |title: &str, line: &str, icon: &str| SettingsRowData {
        kind: 2,
        title: w(title).into(),
        line: w(line).into(),
        value: SharedString::new(),
        on: false,
        danger: false,
        colour: slint::Color::default(),
        icon: plenty_ui::icons::svg(icon)
            .and_then(|b| slint::Image::load_from_svg_data(b).ok())
            .unwrap_or_default(),
        has_icon: true,
        opens: true,
        info: SharedString::new(),
        own_colours: false,
    };
    let ways = vec![
        row("rc_scan_cookbook", "rc_scan_cookbook_info", "camera"),
        row("rc_paste_text", "rc_paste_text_info", "copy"),
        row("rc_write_own", "rc_write_own_info", "edit"),
        row("rc_import_file", "rc_import_file_info", "import"),
    ];
    win.set_a_ways(ModelRc::new(VecModel::from(vec![SettingsSectionData {
        label: SharedString::new(),
        rows: ModelRc::new(VecModel::from(ways)),
    }])));
    win.set_e_name_label(w("rc_name").into());
    win.set_e_about_label(w("rc_description").into());
    win.set_e_prep_label(w("rc_prep_min").into());
    win.set_e_cook_label(w("rc_cook_min").into());
    win.set_e_serves_label(w("rc_serves").into());
    win.set_e_effort_label(w("rc_effort").into());
    win.set_e_efforts(strings(vec![
        w("rc_effort_auto"),
        w("rc_effort_easy"),
        w("rc_effort_medium"),
        w("rc_effort_project"),
    ]));
    win.set_e_ingredients_label(w("rc_ingredients").into());
    win.set_e_ingredients_hint(w("rc_ingredients_info").into());
    win.set_e_method_label(w("rc_method").into());
    win.set_e_method_hint(w("rc_steps_info").into());
    win.set_e_notes_label(w("rc_notes").into());
    win.set_e_nutrition_label(w("rc_nutrition_per_serve").into());
    win.set_e_nutrition_names(strings(
        nutrition::KEYS
            .iter()
            .map(|k| format!("{} ({})", nutrient(k), nutrition::unit(k)))
            .collect(),
    ));
    win.set_e_tags_label(w("rc_tags_hint").into());
    win.set_e_books_label(w("rn_books_hint").into());
    win.set_e_source_label(w("rc_source_hint").into());
    win.set_e_plain_label(w("rc_plain_hint").into());
    win.set_e_scan_spoken(w("rc_scanned_page").into());
    win.set_sc_title(w("rc_scan_cookbook").into());
    win.set_sc_book_label(w("rc_book_name_hint").into());
    win.set_sc_take(w("rc_take_photos").into());
    win.set_sc_pick(w("rc_from_gallery").into());
    win.set_sc_pdf(w("rc_import_pdf_book").into());
    win.set_sc_how_title(w("rc_scan_how").into());
    win.set_sc_how(w("rc_scan_how_body").into());
    win.set_sc_reading_info(w("rc_reading_info").into());
    win.set_sc_stop(w("rc_stop_reading").into());
    win.set_sc_check_word(w("rc_edit").into());
    win.set_sc_leave_out(w("rc_leave_out").into());
    win.set_sc_more(w("rc_scan_more").into());
    win.set_sc_resume(w("rc_scan_carry_on").into());
    win.set_sc_none(w("rc_none_found").into());
    win.set_h_title(w("rs_history").into());
    win.set_h_empty(w("rc_history_empty").into());
    win.set_h_clear(w("rc_history_clear").into());
    win.set_pk_title(w("rc_which_recipe").into());
    win.set_pk_hint(w("rc_search_or_write").into());
    win.set_pt_title(w("rc_paste_text").into());
    win.set_pt_body(w("rc_paste_text_body").into());
    win.set_pt_label(w("rc_paste_here").into());
    win.set_pt_button(w("rc_sort_it_out").into());
}

fn nutrient(key: &str) -> String {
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

// ---------------------------------------------------------------- add a recipe

/// Opens Add a recipe; a link shared from the browser starts at once.
pub(crate) fn open_add(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    shared: Option<String>,
) {
    win.set_a_problem(SharedString::new());
    win.set_a_problem_line(SharedString::new());
    win.set_a_busy(false);
    st.forms.confirmed = None;
    win.set_screen(13);
    match shared {
        Some(text) => {
            if let Some(link) = recipes_logic::web::link_in(&text) {
                win.set_a_link(link.into());
                get_link(win, st, phone);
            } else {
                // recipe words shared, not a link: they're sorted out like pasted text
                win.set_pt_text(text.into());
                paste_done(win, st, phone);
            }
        }
        None => win.set_a_link(SharedString::new()),
    }
}

fn get_link(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let link = win.get_a_link().to_string();
    if link.trim().is_empty() {
        win.set_a_problem(w("rc_paste_link_first").into());
        return;
    }
    let Some(net) = phone.web() else {
        win.set_a_problem(w("rc_link_failed").into());
        return;
    };
    let confirmed = st
        .forms
        .confirmed
        .clone()
        .filter(|h| plenty_web::host_of(&link) == *h)
        .is_some();
    win.set_a_problem(SharedString::new());
    win.set_a_problem_line(SharedString::new());
    win.set_a_busy(true);
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let got = recipes_logic::web::get(net.as_ref(), &link, confirmed);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = weak.upgrade() else { return };
            WEB.with(|g| *g.borrow_mut() = Some(got));
            win.invoke_file_in("web:".into());
        });
    });
}

type WebAnswer = Result<recipes_logic::web::Got, recipes_logic::web::Failed>;

thread_local! {
    static WEB: RefCell<Option<WebAnswer>> = const { RefCell::new(None) };
}

fn link_got(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_a_busy(false);
    let Some(got) = WEB.with(|g| g.borrow_mut().take()) else {
        return;
    };
    match got {
        Ok(g) => {
            let mut r = g.recipe;
            if let Some(bytes) = g.photo {
                r.photo =
                    recipes_logic::data::keep_photo(&st.t(), phone, &bytes).unwrap_or_default();
            }
            open_editor(win, st, phone, None, Some(r));
        }
        Err(recipes_logic::web::Failed::AskFirst(host)) => {
            st.forms.confirmed = Some(host);
            win.set_a_problem(w("rc_link_check_first").into());
        }
        Err(f) => {
            let (title, line) = f.words();
            win.set_a_problem(title.into());
            win.set_a_problem_line(line.into());
        }
    }
}

fn paste_done(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let text = win.get_pt_text().to_string();
    // Send once's code from another phone: the recipes in it come in
    if let Some(bytes) = recipes::export::from_send_text(&text) {
        let r = {
            let mut t = st.t();
            recipes_logic::data::bring_in(
                &mut t,
                phone,
                &bytes,
                Some("plenty-recipes.zip"),
                Ticks::ALL,
            )
        };
        match r {
            Ok((b, _)) => {
                say(win, Some(b.words));
                crate::screens::go_tab(win, st, phone, 0);
            }
            Err(e) => win.set_pt_problem(e.into()),
        }
        return;
    }
    match recipes::text::parse(&text, None) {
        Some(r) => {
            win.set_pt_problem(SharedString::new());
            open_editor(win, st, phone, None, Some(r));
        }
        None => win.set_pt_problem(w("rc_import_nothing").into()),
    }
}

// ---------------------------------------------------------------- the editor

fn ingredients_text(r: &Recipe) -> String {
    r.ingredients
        .iter()
        .map(|i| {
            if i.heading {
                format!("{}:", i.text)
            } else {
                i.text.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn ingredients_from(text: &str) -> Vec<Ingredient> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            if l.ends_with(':') && !recipes::text::looks_like_ingredient(l) {
                Ingredient::heading(l.trim_end_matches(':').trim())
            } else {
                Ingredient::line(l)
            }
        })
        .collect()
}

fn steps_from(text: &str) -> Vec<String> {
    text.replace('\r', "")
        .split("\n\n")
        .map(|s| {
            s.split('\n')
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(" ")
                .trim()
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect()
}

fn list_from(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in text.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        if !out.iter().any(|o| o.eq_ignore_ascii_case(t)) {
            out.push(t.to_string());
        }
    }
    out
}

fn fill_editor(win: &RecipesWindow, st: &mut Ui, r: &Recipe) {
    win.set_e_name(r.name.clone().into());
    win.set_e_name_problem(SharedString::new());
    win.set_e_about(r.description.clone().into());
    let num = |n: i64| if n > 0 { n.to_string() } else { String::new() };
    win.set_e_prep(num(r.prep_minutes).into());
    win.set_e_cook(num(r.cook_minutes).into());
    win.set_e_serves(num(r.serves).into());
    win.set_e_effort(match r.effort {
        Some(Effort::Easy) => 1,
        Some(Effort::Medium) => 2,
        Some(Effort::Project) => 3,
        None => 0,
    });
    win.set_e_ingredients(ingredients_text(r).into());
    win.set_e_method(r.steps.join("\n\n").into());
    win.set_e_notes(r.notes.clone().into());
    st.forms.nutrition = nutrition::KEYS
        .iter()
        .map(|k| {
            r.nutrition_of(k)
                .trim_end_matches(&[' ', 'g', 'k', 'c', 'a', 'l', 'm'][..])
                .to_string()
        })
        .collect();
    win.set_e_nutrition(strings(st.forms.nutrition.clone()));
    win.set_e_tags(r.tags.join(", ").into());
    win.set_e_books(r.books.join(", ").into());
    win.set_e_source(r.source_url.clone().into());
    win.set_e_plain(recipes::text::to_text(r).into());
    let n = r.unsure.len();
    win.set_e_check(
        if n > 0 {
            format!(
                "{} · {}",
                count("rc_check_lines", i64::try_from(n).unwrap_or(0)),
                w("rc_unsure_info")
            )
        } else {
            String::new()
        }
        .into(),
    );
}

/// The recipe as the editor's boxes have it now (the plain text, when that's the view).
fn editor_recipe(win: &RecipesWindow, st: &Ui) -> Recipe {
    let base = st.forms.editing.clone().unwrap_or_default();
    if win.get_e_view() == 1 {
        let mut r = recipes::text::parse(&win.get_e_plain(), None).unwrap_or_default();
        r.id = base.id.clone();
        r.photo = base.photo.clone();
        r.pages = base.pages.clone();
        r.created = base.created;
        r.share = base.share.clone();
        r.place = base.place.clone();
        r.owner = base.owner.clone();
        r.remote = base.remote.clone();
        r.rev = base.rev;
        r.favourite = base.favourite;
        r.extra = base.extra.clone();
        if r.books.is_empty() {
            r.books = base.books.clone();
        }
        return r;
    }
    let num = |s: SharedString| s.trim().parse::<i64>().unwrap_or(0).clamp(0, 100_000);
    let mut r = base;
    r.name = win.get_e_name().trim().to_string();
    r.description = win.get_e_about().trim().to_string();
    r.prep_minutes = num(win.get_e_prep());
    r.cook_minutes = num(win.get_e_cook());
    r.total_minutes = 0;
    r.serves = num(win.get_e_serves()).min(1000);
    r.effort = match win.get_e_effort() {
        1 => Some(Effort::Easy),
        2 => Some(Effort::Medium),
        3 => Some(Effort::Project),
        _ => None,
    };
    r.ingredients = ingredients_from(&win.get_e_ingredients());
    r.steps = steps_from(&win.get_e_method());
    r.notes = win.get_e_notes().trim().to_string();
    r.nutrition = nutrition::KEYS
        .iter()
        .zip(st.forms.nutrition.iter())
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| ((*k).to_string(), nutrition::tidy(k, v)))
        .collect();
    r.tags = list_from(&win.get_e_tags());
    r.books = list_from(&win.get_e_books());
    r.source_url = win.get_e_source().trim().to_string();
    r
}

fn print_of(r: &Recipe) -> String {
    serde_json::Value::Object(r.to_json()).to_string()
}

/// Opens the editor: a recipe to change (`id`), or a new one (`draft`, or blank for Write my own).
pub(crate) fn open_editor(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: Option<&str>,
    draft: Option<Recipe>,
) {
    let (r, title, for_) = match id {
        Some(id) => {
            let Some(r) = st.t().recipe(id).cloned() else {
                return;
            };
            (r, w("rc_edit_recipe"), format!("edit:{id}"))
        }
        None => {
            let serves = recipes::json::int(
                &st.t().state.settings_of(recipes::settings::RECIPES),
                "default_serves",
            );
            let mut r = draft.unwrap_or_default();
            if r.serves == 0 && r.source_url.is_empty() {
                r.serves = serves;
            }
            if let Some(b) = &st.forms.into_book {
                if !r.books.contains(b) {
                    r.books.push(b.clone());
                }
            }
            (r, w("rc_new_recipe"), "new".to_string())
        }
    };
    open_editor_with(win, st, phone, r, &title, &for_);
}

fn open_editor_with(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    r: Recipe,
    title: &str,
    for_: &str,
) {
    st.forms.edit_back = win.get_screen();
    st.forms.editing = Some(r.clone());
    st.forms.edit_for = for_.to_string();
    win.set_e_title(title.into());
    win.set_e_view(0);
    st.forms.last_view = 0;
    fill_editor(win, st, &r);
    let scan = r.pages.first().and_then(|p| photo_image(st, p, 1400));
    // Next to scan only for a recipe with a scanned page (0.20.4)
    let mut views = vec![w("rc_tidy_view"), w("rc_plain_text")];
    if scan.is_some() {
        views.push(w("rc_next_to_scan"));
    }
    win.set_e_views(strings(views));
    win.set_e_has_scan(scan.is_some());
    win.set_e_scan(scan.unwrap_or_default());
    let tools = vec![
        w("rc_tool_fraction"),
        w("rc_tool_celsius"),
        w("rc_tool_cups"),
        w("rc_tool_split"),
        w("rc_tool_heading"),
    ];
    win.set_e_tools(chip_rows(win, &tools, &[]));
    st.forms.print = print_of(&editor_recipe(win, st));
    let _ = phone;
    win.set_screen(14);
}

/// Leaving would lose something: the boxes were changed, or it's a new recipe brought in (pasted, from a link or
/// a scan) that hasn't been saved yet.
fn editor_changed(win: &RecipesWindow, st: &Ui) -> bool {
    let r = editor_recipe(win, st);
    print_of(&r) != st.forms.print
        || (st.forms.edit_for == "new"
            && (!r.ingredients.is_empty() || !r.steps.is_empty() || !r.source_url.is_empty()))
}

fn editor_close(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.forms.editing = None;
    match st.forms.edit_back {
        15 => {
            show_scan(win, st, phone);
            win.set_screen(15);
        }
        10 => {
            crate::recipe::show_recipe(win, st, phone);
            win.set_screen(10);
        }
        // back to Add a recipe or Paste text, where it came from
        back @ (13 | 19) => win.set_screen(back),
        _ => crate::screens::go_tab(win, st, phone, 0),
    }
}

fn editor_save(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let r = editor_recipe(win, st);
    if r.name.trim().is_empty() {
        win.set_e_name_problem(w("rc_needs_name").into());
        win.set_e_view(0);
        return;
    }
    let for_ = st.forms.edit_for.clone();
    if let Some(n) = for_
        .strip_prefix("found:")
        .and_then(|n| n.parse::<usize>().ok())
    {
        {
            let mut t = st.t();
            let _ = recipes_logic::scan::replace_found(&mut t, n, r);
        }
        st.forms.editing = None;
        show_scan(win, st, phone);
        win.set_screen(15);
        return;
    }
    let mut r = r;
    r.unsure.clear();
    let name = r.name.clone();
    let id = {
        let mut t = st.t();
        let _ = recipes_logic::act::save(&mut t, phone, r);
        t.recipes.first().map(|x| x.id.clone()).unwrap_or_default()
    };
    st.forms.editing = None;
    st.forms.into_book = None;
    say(win, Some(fill("rc_saved_x", &[&name])));
    crate::recipe::open_recipe(win, st, phone, &id);
    st.open.back_to = 0;
}

fn editor_tool(win: &RecipesWindow, st: &mut Ui, i: i32) {
    match i {
        0 => {
            let options = ["½", "⅓", "¼", "¾", "⅔", "⅛"]
                .iter()
                .map(|f| ((*f).to_string(), (*f).to_string()))
                .collect();
            choose(win, st, "fraction", &w("rc_tool_fraction"), options, "½");
        }
        1 => {
            let m = win.get_e_method().to_string();
            let after = recipes::units::fahrenheit_to_celsius(&m);
            let ing = win.get_e_ingredients().to_string();
            let ing_after = recipes::units::fahrenheit_to_celsius(&ing);
            if after == m && ing_after == ing {
                say(win, Some(w("rc_nothing_to_convert")));
            }
            win.set_e_method(after.into());
            win.set_e_ingredients(ing_after.into());
        }
        2 => {
            let ing = win.get_e_ingredients().to_string();
            let after = recipes::units::cups_to_grams(&ing);
            if after == ing {
                say(win, Some(w("rc_nothing_to_convert")));
            }
            win.set_e_ingredients(after.into());
        }
        3 => {
            // a new step after the last (the boxes can't say where the cursor is)
            let m = win.get_e_method().to_string();
            win.set_e_method(format!("{}\n\n", m.trim_end()).into());
        }
        _ => {
            let ing = win.get_e_ingredients().to_string();
            let sep = if ing.trim().is_empty() { "" } else { "\n" };
            win.set_e_ingredients(
                format!("{}{sep}{} :", ing.trim_end(), w("rc_tool_heading_text")).into(),
            );
        }
    }
}

// ---------------------------------------------------------------- scan a cookbook

/// Opens Scan a cookbook: a kept scan carries on (asked first when `ask` is None), or a new one starts.
pub(crate) fn open_scan(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    carry_on: Option<bool>,
) {
    // opening the scan reads on where it was stopped ("Reading paused: open the scan to carry on")
    st.forms.scan_paused = false;
    let kept = st.t().state.scan.clone().filter(|s| !s.is_empty());
    match (kept, carry_on) {
        (Some(_), Some(true)) => {}
        (Some(s), None) => {
            let what = recipes_logic::scan::kept_line(&st.t()).unwrap_or_else(|| s.book.clone());
            confirm(
                win,
                st,
                "scan_carry_on",
                &w("rc_scan_carry_on_title"),
                &fill("rc_scan_carry_on_body", &[&what]),
                &w("rc_scan_carry_on"),
                &w("rc_scan_start_new"),
                false,
            );
            return;
        }
        _ => {
            let mut t = st.t();
            let _ = recipes_logic::scan::throw_away(&mut t);
        }
    }
    win.set_sc_book(
        st.t()
            .state
            .scan
            .as_ref()
            .map(|s| s.book.clone())
            .unwrap_or_default()
            .into(),
    );
    win.set_sc_book_problem(SharedString::new());
    show_scan(win, st, phone);
    win.set_screen(15);
}

/// Shows the scan's stage.
pub(crate) fn show_scan(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let s = st.t().state.scan.clone();
    let reading = phone_scanning(phone) && s.as_ref().is_some_and(|s| s.unread() > 0);
    match s {
        Some(s) if reading => {
            let (done, of) = recipes_logic::scan::progress(&st.t());
            win.set_sc_stage(1);
            win.set_sc_reading(recipes_logic::scan::reading_words(&st.t()).into());
            win.set_sc_progress(if of > 0 { done as f32 / of as f32 } else { 0.0 });
            let _ = s;
        }
        Some(s) if !s.pages.is_empty() && (s.unread() == 0 || st.forms.scan_paused) => {
            win.set_sc_stage(2);
            let paused = s.unread() > 0;
            win.set_sc_paused(paused);
            // a PDF book has all its pages (0.20.4)
            win.set_sc_more_shown(!s.is_pdf && !paused);
            let mut results = recipes_logic::scan::results_words(&s);
            if paused {
                let (done, of) = recipes_logic::scan::progress(&st.t());
                results = format!(
                    "{}\n{results}",
                    fill("rn_scan_paused", &[&done.to_string(), &of.to_string()])
                );
            }
            win.set_sc_results(results.into());
            let found: Vec<RFound> = s
                .found
                .iter()
                .map(|r| RFound {
                    name: if r.name.is_empty() {
                        w("rc_untitled")
                    } else {
                        r.name.clone()
                    }
                    .into(),
                    line: recipes_logic::scan::found_line(r).into(),
                    check: recipes_logic::scan::needs_check(r),
                })
                .collect();
            win.set_sc_save(count("rc_save_n", i64::try_from(found.len()).unwrap_or(0)).into());
            win.set_sc_found(ModelRc::new(VecModel::from(found)));
        }
        Some(s) if !s.pages.is_empty() => {
            // pages waiting to be read (reading was stopped, or Android closed the app): reading carries on
            win.set_sc_stage(1);
            win.set_sc_reading(recipes_logic::scan::reading_words(&st.t()).into());
            let (done, of) = recipes_logic::scan::progress(&st.t());
            win.set_sc_progress(if of > 0 { done as f32 / of as f32 } else { 0.0 });
            if !phone_scanning(phone) {
                phone.start_scan();
            }
        }
        _ => win.set_sc_stage(0),
    }
}

fn phone_scanning(phone: &dyn AppPhone) -> bool {
    phone.scan_running()
}

fn scan_started(win: &RecipesWindow, st: &mut Ui) -> bool {
    let book = win.get_sc_book().trim().to_string();
    if st.t().state.scan.is_none() {
        let mut t = st.t();
        let _ = recipes_logic::scan::start(&mut t, &book, false);
    } else if let Some(s) = st.t().state.scan.as_mut() {
        if !book.is_empty() {
            s.book = book;
        }
    }
    true
}

fn pages_in(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, photos: Vec<Vec<u8>>) {
    if photos.is_empty() {
        return;
    }
    scan_started(win, st);
    let n = {
        let mut t = st.t();
        recipes_logic::scan::add_photos(&mut t, phone, &photos).unwrap_or(0)
    };
    if n == 0 {
        say(win, Some(w("rc_cant_read_photo")));
        return;
    }
    if !phone.notifications_allowed() {
        phone.ask("notifications");
    }
    phone.start_scan();
    show_scan(win, st, phone);
}

thread_local! {
    /// A PDF brought in while a kept scan waits: read once the person says to start a new scan.
    static PENDING_PDF: RefCell<Option<Picked>> = const { RefCell::new(None) };
}

/// A kept scan waits: asks Carry on (it) or Start a new one (`what` says what then happens), and says whether it asked.
fn ask_about_kept_scan(win: &RecipesWindow, st: &mut Ui, what: &str) -> bool {
    let Some(s) = st.t().state.scan.clone().filter(|s| !s.is_empty()) else {
        return false;
    };
    let line = recipes_logic::scan::kept_line(&st.t()).unwrap_or_else(|| s.book.clone());
    confirm(
        win,
        st,
        what,
        &w("rc_scan_carry_on_title"),
        &fill("rc_scan_carry_on_body", &[&line]),
        &w("rc_scan_carry_on"),
        &w("rc_scan_start_new"),
        false,
    );
    true
}

/// Import a PDF book (Books' + menu): a PDF straight into Scan (a kept scan is asked about first, never thrown away
/// unasked).
pub(crate) fn pick_pdf_book(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if ask_about_kept_scan(win, st, "scan_pdf_book") {
        return;
    }
    open_scan(win, st, phone, Some(false));
    pick_pdf(win, phone);
}

fn pick_pdf(win: &RecipesWindow, phone: &dyn AppPhone) {
    let weak = win.as_weak();
    phone.pick_file(
        "application/pdf",
        Box::new(move |got| {
            if let Some(g) = got {
                hand_in(&weak, "pdf:", vec![g]);
            }
        }),
    );
}

fn pdf_in(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, f: Picked) {
    let Some(pages) = phone.pdf_pages(&f.bytes).filter(|n| *n > 0) else {
        say(win, Some(w("rc_cant_open_file")));
        return;
    };
    scan_started(win, st);
    if win.get_sc_book().trim().is_empty() {
        let name = f
            .name
            .trim_end_matches(".pdf")
            .trim_end_matches(".PDF")
            .to_string();
        if let Some(s) = st.t().state.scan.as_mut() {
            s.book = name.clone();
        }
        win.set_sc_book(name.into());
    }
    {
        let mut t = st.t();
        let _ = recipes_logic::scan::add_pdf(&mut t, phone, &f.bytes, pages);
    }
    phone.start_scan();
    show_scan(win, st, phone);
}

// ---------------------------------------------------------------- cooking history

/// Opens Cooking history (Settings › Cooking history).
pub(crate) fn open_history(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    show_history(win, st, phone);
    win.set_screen(16);
}

pub(crate) fn show_history(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_h_info(w("rc_history_info").into());
    // the date's format first: it reads the settings, and the kept things can't be locked twice (it hung)
    let format = st.region(phone).date_format();
    let (rows, ids): (Vec<RCooked>, Vec<String>) = {
        let t = st.t();
        t.history
            .iter()
            .map(|c| {
                let here = t.recipe(&c.recipe_id).is_some();
                let day = jiff::Timestamp::from_millisecond(c.at)
                    .map(|x| x.to_zoned(crate::zone()).date())
                    .unwrap_or_default();
                let mut line = plenty_ui::settings::show_date(
                    &format,
                    (i32::from(day.year()), day.month() as u32, day.day() as u32),
                );
                if c.serves > 0 {
                    line = format!("{line} · {}", fill("rc_serves_n", &[&c.serves.to_string()]));
                }
                if !here {
                    line = format!("{line} · {}", w("rc_history_gone"));
                }
                (
                    RCooked {
                        title: c.name.clone().into(),
                        line: line.into(),
                        remove_spoken: fill("rc_history_remove_x", &[&c.name]).into(),
                    },
                    c.id.clone(),
                )
            })
            .unzip()
    };
    st.forms.history = ids;
    win.set_h_rows(ModelRc::new(VecModel::from(rows)));
}

// ---------------------------------------------------------------- which recipe? (Add a meal)

/// Opens Which recipe? for Add a meal.
pub(crate) fn open_picker(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_pk_search(SharedString::new());
    show_picker(win, st, "");
    let _ = phone;
    win.set_screen(18);
}

fn show_picker(win: &RecipesWindow, st: &mut Ui, q: &str) {
    let (items, ids): (Vec<ListPickItem>, Vec<String>) = {
        let t = st.t();
        recipes::find::list(
            &t.recipes,
            &recipes::find::Chip::All,
            q,
            recipes::find::Sort::AToZ,
            &[],
        )
        .into_iter()
        .map(|r| {
            let img = crate::thumb(st, &r.photo);
            (
                ListPickItem {
                    id: r.id.clone().into(),
                    icon: slint::Image::default(),
                    has_icon: false,
                    name: r.name.clone().into(),
                    line: recipes_logic::views::facts_line(r).into(),
                    value: SharedString::new(),
                    has_picture: img.is_some(),
                    picture: img.unwrap_or_default(),
                    chosen: false,
                    spoken: r.name.clone().into(),
                },
                r.id.clone(),
            )
        })
        .unzip()
    };
    st.forms.picker = ids;
    win.set_pk_items(ModelRc::new(VecModel::from(items)));
    let adds = if q.trim().is_empty() {
        Vec::new()
    } else {
        vec![ListPickAction {
            id: "write".into(),
            icon: plenty_ui::icons::svg("edit")
                .and_then(|b| slint::Image::load_from_svg_data(b).ok())
                .unwrap_or_default(),
            label: fill("rc_just_write", &[q.trim()]).into(),
        }]
    };
    win.set_pk_add_label(SharedString::new());
    win.set_pk_adds(ModelRc::new(VecModel::from(adds)));
    let _ = list_pick::Item::default;
}

fn add_meal(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, recipe_id: &str, text: &str) {
    let (day, slot) = (st.tabs.add_day.clone(), st.tabs.add_slot.clone());
    {
        let mut t = st.t();
        let _ = recipes_logic::act::add_meal(&mut t, phone, &day, &slot, recipe_id, text);
    }
    say(win, Some(w("rc_added_to_plan")));
    crate::screens::go_tab(win, st, phone, 2);
}

// ---------------------------------------------------------------- a scanned page

/// Back from a picture.
pub(crate) fn picture_back(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let back = st.forms.picture_back;
    win.set_screen(back);
    let _ = phone;
}

// ---------------------------------------------------------------- answers

pub(crate) fn screen_back(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, screen: i32) {
    match screen {
        13 => crate::screens::go_tab(win, st, phone, win.get_tab()),
        14 => {
            if editor_changed(win, st) {
                win.set_f_asking(true);
            } else {
                editor_close(win, st, phone);
            }
        }
        15 => scan_back(win, st, phone),
        16 => {
            st.nav = plenty_ui::shared::Nav::default();
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        18 => crate::screens::go_tab(win, st, phone, 2),
        19 => {
            win.set_screen(13);
        }
        _ => crate::screens::go_tab(win, st, phone, 0),
    }
}

fn scan_back(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let has = st.t().state.scan.as_ref().is_some_and(|s| !s.is_empty());
    if has {
        confirm(
            win,
            st,
            "scan_leave",
            &w("rc_leave_scan"),
            &w("rc_leave_scan_body"),
            &w("rc_scan_keep"),
            &w("rc_scan_throw_away"),
            false,
        );
    } else {
        let mut t = st.t();
        let _ = recipes_logic::scan::throw_away(&mut t);
        drop(t);
        crate::screens::go_tab(win, st, phone, 0);
    }
}

pub(crate) fn menu_picked(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    let _ = (st, phone);
    match (what, v) {
        ("scan_more", "take") => win.invoke_sc_take_tapped(),
        ("scan_more", "pick") => win.invoke_sc_pick_tapped(),
        _ => return false,
    }
    true
}

pub(crate) fn chose(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    match what {
        "fraction" => {
            let ing = win.get_e_ingredients().to_string();
            win.set_e_ingredients(format!("{ing}{v}").into());
        }
        "ha_list" => {
            let name = HA_LISTS
                .with(|l| {
                    l.borrow()
                        .iter()
                        .find(|(e, _)| e == v)
                        .map(|(_, n)| n.clone())
                })
                .unwrap_or_default();
            {
                let mut t = st.t();
                recipes_logic::pages::set(
                    &mut t,
                    "ha_list",
                    &plenty_ui::settings::Value::Text(v.into()),
                );
                recipes_logic::pages::set(
                    &mut t,
                    "ha_list_name",
                    &plenty_ui::settings::Value::Text(name),
                );
            }
            show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

thread_local! {
    static HA_LISTS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn confirmed(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "scan_carry_on" => open_scan(win, st, phone, Some(true)),
        // Carry on with the kept scan: the PDF isn't read
        "scan_pdf_book" | "scan_pdf_file" => {
            PENDING_PDF.with(|p| *p.borrow_mut() = None);
            open_scan(win, st, phone, Some(true));
        }
        "scan_leave" => {
            phone.stop_scan();
            crate::screens::go_tab(win, st, phone, 0);
        }
        "history_clear" => {
            {
                let mut t = st.t();
                let _ = recipes_logic::act::clear_history(&mut t, phone);
            }
            say(win, Some(w("rc_history_cleared")));
            show_history(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// The confirm dialog's Cancel, for those whose Cancel does something (Start a new one, Throw away).
pub(crate) fn confirm_cancelled(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "scan_carry_on" => {
            open_scan(win, st, phone, Some(false));
            true
        }
        "scan_pdf_book" => {
            open_scan(win, st, phone, Some(false));
            pick_pdf(win, phone);
            true
        }
        "scan_pdf_file" => {
            open_scan(win, st, phone, Some(false));
            if let Some(f) = PENDING_PDF.with(|p| p.borrow_mut().take()) {
                pdf_in(win, st, phone, f);
            }
            true
        }
        "scan_leave" => {
            phone.stop_scan();
            {
                let mut t = st.t();
                let _ = recipes_logic::scan::throw_away(&mut t);
            }
            crate::screens::go_tab(win, st, phone, 0);
            true
        }
        _ => false,
    }
}

pub(crate) fn text_done(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) -> Option<bool> {
    match what {
        "ha_connect" => {
            let token = win.get_text_text2().trim().to_string();
            let token = if token.is_empty() {
                phone.ha_token().unwrap_or_default()
            } else {
                token
            };
            let (Some(net), false) = (phone.ha_net(), token.is_empty()) else {
                win.set_text_problem(w("rs_ha_token_hint").into());
                return Some(true);
            };
            match recipes_logic::shop::connect(net.as_ref(), text, &token) {
                Ok((url, lists)) => {
                    if let Err(e) = phone.set_ha_token(Some(&token)) {
                        win.set_text_problem(e.into());
                        return Some(true);
                    }
                    {
                        let mut t = st.t();
                        let _ = recipes_logic::shop::set_ha_url(&mut t, &url);
                    }
                    say(
                        win,
                        Some(recipes_logic::pages::ha_connected_words(lists.len())),
                    );
                    show_settings(win, st, phone);
                    Some(false)
                }
                Err(e) => {
                    win.set_text_problem(e.into());
                    Some(true)
                }
            }
        }
        "select_new_book" | "recipe_new_book_from_ticks" => {
            let name = text.trim().to_string();
            if name.is_empty() {
                return Some(false);
            }
            {
                let mut t = st.t();
                if what == "select_new_book" {
                    for id in st.tabs.selected.clone() {
                        let _ = recipes_logic::act::set_in_book(&mut t, phone, &id, &name, true);
                    }
                } else {
                    let id = st.open.id.clone();
                    let _ = recipes_logic::act::set_in_book(&mut t, phone, &id, &name, true);
                }
            }
            st.tabs.selected.clear();
            crate::refresh(win, st, phone);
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
    match what {
        "recipe_books" => {
            let id = st.open.id.clone();
            let books: Vec<String> = {
                let t = st.t();
                recipes::books::all(&t.books, &t.recipes)
                    .into_iter()
                    .map(|b| b.name)
                    .collect()
            };
            {
                let mut t = st.t();
                for (i, b) in books.iter().enumerate() {
                    let on = ticks.get(i).copied().unwrap_or(false);
                    let _ = recipes_logic::act::set_in_book(&mut t, phone, &id, b, on);
                }
            }
            crate::recipe::show_recipe(win, st, phone);
        }
        "import" => {
            let Some(f) = st.importing.take() else {
                return true;
            };
            bring_in(win, st, phone, &f, Ticks::from_list(ticks));
        }
        _ => return false,
    }
    true
}

/// The tick dialog's other button (New book…).
pub(crate) fn ticks_other(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    let _ = phone;
    let next = match what {
        "select_book" => "select_new_book",
        "recipe_books" => "recipe_new_book_from_ticks",
        _ => return,
    };
    win.set_dialog(0);
    ask_text(
        win,
        st,
        next,
        &w("rc_new_book"),
        "",
        &w("rc_name"),
        "",
        &w("rc_save"),
        false,
    );
}

/// A locked file's password given.
pub(crate) fn unlocked(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, password: &str) {
    let Some(f) = st.forms.locked.take() else {
        return;
    };
    match plenty_crypto::locked::unlock(&f.bytes, password) {
        Ok(plain) => {
            let g = Picked { bytes: plain, ..f };
            let tag = std::mem::take(&mut st.forms.lock_for);
            file_picked(win, st, phone, &tag, g);
        }
        Err(_) => {
            st.forms.locked = Some(f);
            st.pass_for = "unlock".into();
            ask_password(
                win,
                &w("plenty_protect_open_title"),
                &w("plenty_protect_open_body"),
                &w("plenty_protect_open"),
            );
            win.set_pw_problem(w("plenty_protect_wrong").into());
        }
    }
}

fn bring_in(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, f: &Picked, ticks: Ticks) {
    let r = {
        let mut t = st.t();
        recipes_logic::data::bring_in(&mut t, phone, &f.bytes, Some(&f.name), ticks)
    };
    match r {
        Ok((b, opened)) => {
            let mut said = b.words;
            if let Some(o) = opened {
                let after = plenty_backup::everything::connect_after(
                    &o,
                    true,
                    Ui::joined(phone),
                    plenty_sync::family::INTERVALS,
                );
                if let Some(m) = after.interval {
                    let mut t = st.t();
                    t.state.own.sync_minutes = i64::from(m);
                    let _ = t.save_state();
                }
                if let Some(house) = after.say_rejoin {
                    said = format!(
                        "{said}\n{}",
                        plenty_ui::words::word("plenty_everything_did_connect")
                            .replace("%1$s", &house)
                    );
                }
            }
            // settings brought back take effect now (the look, and the page showing)
            crate::apply_look(win, st);
            if win.get_screen() == 1 {
                show_settings(win, st, phone);
            }
            say(win, Some(said));
        }
        Err(e) => say(win, Some(e)),
    }
}

/// A file from a picker (after any password): what it's for decides.
fn file_picked(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str, f: Picked) {
    if f.bytes.len() as u64 > recipes::imports::MAX_FILE {
        say(win, Some(w("rc_file_too_big")));
        return;
    }
    if plenty_crypto::locked::is_locked(&f.bytes) {
        st.forms.locked = Some(f);
        st.forms.lock_for = tag.to_string();
        st.pass_for = "unlock".into();
        ask_password(
            win,
            &w("plenty_protect_open_title"),
            &w("plenty_protect_open_body"),
            &w("plenty_protect_open"),
        );
        return;
    }
    match tag {
        "first:" => {
            bring_in(win, st, phone, &f, Ticks::ALL);
            {
                let mut t = st.t();
                let _ = recipes_logic::act::welcomed(&mut t);
            }
            crate::screens::go_tab(win, st, phone, 0);
        }
        "choose_import:" => {
            let Some(held) = recipes_logic::data::holds(&f.bytes, Some(&f.name)) else {
                say(win, Some(w("rc_cant_open_file")));
                return;
            };
            let words = Ticks::words();
            let ticks: Vec<(String, bool, bool)> = words
                .into_iter()
                .zip(held.to_list())
                .map(|(l, h)| (l, h, h))
                .collect();
            st.importing = Some(f);
            ask_ticks(
                win,
                st,
                "import",
                plenty_ui::words::word("plenty_data_choose_import"),
                "",
                ticks,
                &w("rc_use"),
                "",
            );
        }
        "move:" => bring_in(win, st, phone, &f, Ticks::ALL),
        _ => {
            // Import a file (Add a recipe, Your data): a PDF goes to Scan, the rest come in as recipes
            if f.bytes.starts_with(b"%PDF") {
                if ask_about_kept_scan(win, st, "scan_pdf_file") {
                    PENDING_PDF.with(|p| *p.borrow_mut() = Some(f));
                    return;
                }
                open_scan(win, st, phone, Some(false));
                pdf_in(win, st, phone, f);
                return;
            }
            let r = {
                let mut t = st.t();
                recipes_logic::data::bring_in(&mut t, phone, &f.bytes, Some(&f.name), Ticks::ALL)
            };
            match r {
                Ok((b, _)) => {
                    say(win, Some(b.words));
                    if b.recipes.len() == 1 {
                        if let Some(id) = b.recipes.first() {
                            crate::recipe::open_recipe(win, st, phone, id);
                        }
                    } else if win.get_screen() == 13 {
                        crate::screens::go_tab(win, st, phone, 0);
                    }
                }
                Err(e) => say(win, Some(e)),
            }
        }
    }
}

/// Files and answers handed back from another thread.
pub(crate) fn file_in(win: &RecipesWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) {
    match tag {
        "web:" => return link_got(win, st, phone),
        "ha_fetched" => return crate::screens::ha_fetched(win, st),
        "ha_refetch" => {
            st.tabs.ha = None;
            crate::screens::fetch_ha(win, st, phone);
            return crate::screens::show_main(win, st, phone);
        }
        "ha_lists" => {
            let lists = HA_LISTS.with(|l| l.borrow().clone());
            if lists.is_empty() {
                say(win, Some(w("rc_shop_no_lists")));
                return;
            }
            let now = recipes::json::text(
                &st.t().state.settings_of(recipes::settings::SHOP),
                "ha_list",
            );
            choose(win, st, "ha_list", &w("rs_shop_which_list"), lists, &now);
            return;
        }
        _ => {}
    }
    if let Some(code) = tag.strip_prefix("move:").filter(|c| !c.is_empty()) {
        // a Transfer between devices code scanned: fetched over the Wi-Fi
        let Some(offer) = plenty_backup::lan::Offer::parse(code) else {
            say(win, Some(w("plenty_connect_bad_link")));
            return;
        };
        let weak = win.as_weak();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if plenty_backup::lan::receive(&offer, &mut bytes).is_ok() {
                hand_in(
                    &weak,
                    "move:",
                    vec![Picked {
                        bytes,
                        ..Default::default()
                    }],
                );
            }
        });
        return;
    }
    let files = taken_in();
    match tag {
        "photo:" => {
            let Some(f) = files.into_iter().next() else {
                return;
            };
            let name = recipes_logic::data::keep_photo(&st.t(), phone, &f.bytes);
            match name {
                Some(n) => {
                    if let Some(mut r) = st.t().recipe(&st.open.id).cloned() {
                        r.photo = n;
                        let mut t = st.t();
                        let _ = recipes_logic::act::save(&mut t, phone, r);
                    }
                    crate::recipe::show_recipe(win, st, phone);
                }
                None => say(win, Some(w("rc_cant_read_photo"))),
            }
        }
        "scan_photos:" => pages_in(win, st, phone, files.into_iter().map(|f| f.bytes).collect()),
        "pdf:" => {
            if let Some(f) = files.into_iter().next() {
                pdf_in(win, st, phone, f);
            }
        }
        _ => {
            for f in files {
                file_picked(win, st, phone, tag, f);
            }
        }
    }
}

/// Settings rows that are Recipes' own: Your data's files, Home Assistant.
pub(crate) fn settings_action(
    win: &RecipesWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
) -> bool {
    match id {
        "choose_export" => {
            let ticks = Ticks::words()
                .into_iter()
                .enumerate()
                .map(|(i, l)| (l, i != 6 || Ui::joined(phone), i != 6 || Ui::joined(phone)))
                .collect();
            ask_ticks(
                win,
                st,
                "export",
                plenty_ui::words::word("plenty_data_choose_export"),
                "",
                ticks,
                &w("rn_export"),
                "",
            );
        }
        "choose_import" | "move_from_file" => {
            let weak = win.as_weak();
            let tag = if id == "choose_import" {
                "choose_import:"
            } else {
                "move:"
            };
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        hand_in(&weak, tag, vec![got]);
                    }
                }),
            );
        }
        "rc_import_file" => {
            let weak = win.as_weak();
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    if let Some(got) = got {
                        hand_in(&weak, "import:", vec![got]);
                    }
                }),
            );
        }
        "ha_connect" => {
            let url = recipes_logic::shop::ha_url(&st.t());
            let has = phone.ha_token().is_some();
            ask_text(
                win,
                st,
                "ha_connect",
                &w(if url.is_empty() {
                    "rs_ha_connect"
                } else {
                    "rs_ha_change"
                }),
                &w("rs_ha_connect_body"),
                &w("rs_ha_address_hint"),
                &url,
                &w("rs_ha_connect_button"),
                false,
            );
            win.set_text_two(true);
            win.set_text_secret2(true);
            win.set_text_label2(
                w(if has {
                    "rs_ha_token_keep_hint"
                } else {
                    "rs_ha_token_hint"
                })
                .into(),
            );
            win.set_text_hint2(w("rs_ha_token_private").into());
            win.set_text_text2(SharedString::new());
        }
        "ha_list" => {
            say(win, Some(w("rs_shop_finding_lists")));
            let client = phone.client();
            let net = phone.ha_net();
            let url = recipes_logic::shop::ha_url(&st.t());
            let token = phone.ha_token();
            let weak = win.as_weak();
            std::thread::spawn(move || {
                let mut lists = Vec::new();
                if let Some(c) = client.filter(|c| c.is_joined()) {
                    if let Some(l) = c
                        .hello()
                        .ok()
                        .as_ref()
                        .and_then(recipes_logic::shop::server_lists)
                    {
                        lists = l;
                    }
                }
                if lists.is_empty() {
                    if let (Some(n), Some(t)) = (net, token) {
                        if !url.is_empty() {
                            lists = recipes_logic::shop::app_lists(n.as_ref(), &url, &t)
                                .unwrap_or_default();
                        }
                    }
                }
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(win) = weak.upgrade() else { return };
                    HA_LISTS.with(|h| *h.borrow_mut() = lists);
                    win.invoke_file_in("ha_lists".into());
                });
            });
        }
        _ => return false,
    }
    true
}

pub(crate) fn wire(win: &RecipesWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_a_paste_tapped, || {
        let text = phone.paste().unwrap_or_default();
        match recipes_logic::web::link_in(&text) {
            // a pasted link is fetched straight away: one tap, not Paste then Get it (the click-through)
            Some(l) => {
                win.set_a_link(l.into());
                let mut s = st_mut!(st);
                get_link(&win, &mut s, phone.as_ref());
            }
            None => win.set_a_problem(w("rc_paste_no_link").into()),
        }
    });
    on!(win, st, phone, on_a_get_tapped, || {
        let mut s = st_mut!(st);
        get_link(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_a_way, |_s, r| {
        let mut s = st_mut!(st);
        match r {
            0 => open_scan(&win, &mut s, phone.as_ref(), None),
            1 => {
                win.set_pt_text(SharedString::new());
                win.set_pt_problem(SharedString::new());
                win.set_screen(19);
            }
            2 => open_editor(&win, &mut s, phone.as_ref(), None, None),
            _ => {
                settings_action(&win, &mut s, phone.as_ref(), "rc_import_file");
            }
        }
    });
    on!(win, st, phone, on_pt_done, || {
        let mut s = st_mut!(st);
        paste_done(&win, &mut s, phone.as_ref());
    });
    // the editor
    on!(win, st, phone, on_e_back, || {
        let mut s = st_mut!(st);
        screen_back(&win, &mut s, phone.as_ref(), 14);
    });
    on!(win, st, phone, on_e_save, || {
        let mut s = st_mut!(st);
        editor_save(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_throw, || {
        let mut s = st_mut!(st);
        editor_close(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_e_view_picked, |i| {
        let mut s = st_mut!(st);
        // the boxes and the plain text follow each other
        let prev = s.forms.last_view;
        if i == 1 && prev != 1 {
            let r = editor_recipe_view(&win, &s, 0);
            win.set_e_plain(recipes::text::to_text(&r).into());
        } else if i != 1 && prev == 1 {
            let r = editor_recipe_view(&win, &s, 1);
            let keep = s.forms.editing.clone();
            fill_editor(&win, &mut s, &r);
            s.forms.editing = keep;
        }
        s.forms.last_view = i;
    });
    on!(win, st, phone, on_e_tool, |i| {
        let mut s = st_mut!(st);
        editor_tool(&win, &mut s, i);
    });
    on!(win, st, phone, on_e_scan_tapped, || {
        let mut s = st_mut!(st);
        let page = s
            .forms
            .editing
            .as_ref()
            .and_then(|r| r.pages.first().cloned())
            .unwrap_or_default();
        if let Some(img) = photo_image(&s, &page, 3000) {
            win.set_pv_photo(img);
            win.set_pv_title(w("rc_scanned_page").into());
            s.forms.picture_back = 14;
            win.set_screen(17);
        }
    });
    on!(win, st, phone, on_e_nutrition_edited, |i, text| {
        let mut s = st_mut!(st);
        if let Some(v) = s.forms.nutrition.get_mut(usize::try_from(i).unwrap_or(99)) {
            *v = text.to_string();
        }
    });
    // scan
    on!(win, st, phone, on_sc_back, || {
        let mut s = st_mut!(st);
        scan_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sc_take_tapped, || {
        let weak = win.as_weak();
        crate::with_camera(
            phone.as_ref(),
            Box::new(move |phone: &dyn AppPhone| {
                phone.take_photo(Box::new(move |got| {
                    if let Some(b) = got {
                        hand_in(
                            &weak,
                            "scan_photos:",
                            vec![Picked {
                                bytes: b,
                                ..Default::default()
                            }],
                        );
                    }
                }));
            }),
        );
    });
    on!(win, st, phone, on_sc_pick_tapped, || {
        let weak = win.as_weak();
        phone.pick_photos(
            true,
            Box::new(move |got| {
                hand_in(
                    &weak,
                    "scan_photos:",
                    got.into_iter()
                        .map(|b| Picked {
                            bytes: b,
                            ..Default::default()
                        })
                        .collect(),
                );
            }),
        );
    });
    on!(win, st, phone, on_sc_pdf_tapped, || {
        pick_pdf(&win, phone.as_ref());
    });
    // Stop reading: paused (it started again straight away), what's found so far shows with Carry on
    on!(win, st, phone, on_sc_stop_tapped, || {
        phone.stop_scan();
        let mut s = st_mut!(st);
        s.forms.scan_paused = true;
        show_scan(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sc_resume_tapped, || {
        let mut s = st_mut!(st);
        s.forms.scan_paused = false;
        show_scan(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sc_poll, || {
        let Ok(mut s) = st.try_borrow_mut() else {
            return;
        };
        show_scan(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_sc_found_tapped, |i| {
        let mut s = st_mut!(st);
        let r = s
            .t()
            .state
            .scan
            .as_ref()
            .and_then(|x| x.found.get(usize::try_from(i).unwrap_or(999)).cloned());
        if let Some(r) = r {
            open_editor_with(
                &win,
                &mut s,
                phone.as_ref(),
                r,
                &w("rc_edit_recipe"),
                &format!("found:{i}"),
            );
        }
    });
    on!(win, st, phone, on_sc_leave, |i| {
        let mut s = st_mut!(st);
        {
            let mut t = s.t();
            let _ = recipes_logic::scan::leave_out(&mut t, usize::try_from(i).unwrap_or(999));
        }
        show_scan(&win, &mut s, phone.as_ref());
    });
    // Scan more pages: another photo, taken or picked (picked ones come one at a time)
    on!(win, st, phone, on_sc_more_tapped, || {
        let mut s = st_mut!(st);
        crate::menu(
            &win,
            &mut s,
            "scan_more",
            vec![
                (w("rc_take_photos"), "take".into(), false),
                (w("rc_from_gallery"), "pick".into(), false),
            ],
        );
    });
    on!(win, st, phone, on_sc_save_tapped, || {
        let mut s = st_mut!(st);
        let n = {
            let mut t = s.t();
            recipes_logic::scan::save_found(&mut t, phone.as_ref()).unwrap_or(0)
        };
        say(
            &win,
            Some(count("rc_imported", i64::try_from(n).unwrap_or(0))),
        );
        crate::screens::go_tab(&win, &mut s, phone.as_ref(), 0);
    });
    // cooking history
    on!(win, st, phone, on_h_tapped, |i| {
        let mut s = st_mut!(st);
        let id = s
            .forms
            .history
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned();
        let rid = id.and_then(|id| {
            s.t()
                .history
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.recipe_id.clone())
        });
        if let Some(rid) = rid.filter(|r| s.t().recipe(r).is_some()) {
            crate::recipe::open_recipe(&win, &mut s, phone.as_ref(), &rid);
        }
    });
    on!(win, st, phone, on_h_removed, |i| {
        let mut s = st_mut!(st);
        let Some(id) = s
            .forms
            .history
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned()
        else {
            return;
        };
        let gone = s.t().history.iter().find(|c| c.id == id).cloned();
        {
            let mut t = s.t();
            let _ = recipes_logic::act::remove_cooked(&mut t, phone.as_ref(), &id);
        }
        if let Some(c) = gone {
            let said = fill("rn_history_removed", &[&c.name]);
            crate::say_undo(&win, &mut s, &said, crate::Undo::Cooked(c));
        }
        show_history(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_h_clear_tapped, || {
        let mut s = st_mut!(st);
        confirm(
            &win,
            &mut s,
            "history_clear",
            &w("rc_history_clear"),
            &w("rc_history_clear_body"),
            &w("rc_history_clear"),
            &w("cancel"),
            true,
        );
    });
    // which recipe?
    on!(win, st, phone, on_pk_searched, |q| {
        let mut s = st_mut!(st);
        show_picker(&win, &mut s, &q);
    });
    on!(win, st, phone, on_pk_picked, |id| {
        let mut s = st_mut!(st);
        add_meal(&win, &mut s, phone.as_ref(), &id, "");
    });
    on!(win, st, phone, on_pk_add, |_id| {
        let mut s = st_mut!(st);
        let text = win.get_pk_search().trim().to_string();
        if !text.is_empty() {
            add_meal(&win, &mut s, phone.as_ref(), "", &text);
        }
    });
    let _ = (Arc::<()>::default, |m: ModelRc<SharedString>| m.row_count());
}

/// The recipe as one view of the editor has it (0 the boxes, 1 the plain text).
fn editor_recipe_view(win: &RecipesWindow, st: &Ui, view: i32) -> Recipe {
    let was = win.get_e_view();
    win.set_e_view(view);
    let r = editor_recipe(win, st);
    win.set_e_view(was);
    r
}
