//! The changes people make, each written straight away: save a recipe, delete it to the bin with Undo (the bin
//! explained once, Standard §6.5), bring it back, favourite, We cooked this, the plan, books, the own list. A change
//! to a record that came from Plenty Connect is marked to go back up; a delete of one is queued for the server.

use recipes::books;
use recipes::history;
use recipes::plan;
use recipes::recipe::{Book, PlanEntry, Recipe};

use crate::keep::{Kept, Problem};
use crate::phone::{jobs, tz, Ids, Phone};

/// What a delete says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deleted {
    /// "Moved to the bin · Undo".
    Undo,
    /// The first delete in the app: explain the bin once ("It's in the recycle bin"), then Undo.
    ExplainBin,
}

/// Saves a recipe (new or changed): marked changed now; one from the server goes back up; one kept on this phone
/// only that's in a shared book moves to your account.
pub fn save(k: &mut Kept, phone: &dyn Phone, mut r: Recipe) -> Result<(), Problem> {
    let now = phone.now();
    if r.id.is_empty() {
        r.id = Ids::of(phone).next();
    }
    if r.created == 0 {
        r.created = now;
    }
    r.modified = now;
    if !r.remote.is_empty() && !r.view_only {
        r.dirty = true;
    }
    books::kept_right(&mut r, &k.books);
    k.put_recipe(r, now)?;
    changed(phone);
    Ok(())
}

/// Deletes a recipe to the bin: your own meals with it come off the plan, and one from the server is deleted there
/// at the next sync. Someone else's recipe you can't edit only leaves this phone's lists the same way.
pub fn delete(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<Deleted, Problem> {
    let now = phone.now();
    let Some(r) = k.recipe(id).cloned() else {
        return Ok(Deleted::Undo);
    };
    k.bin_recipe(id, now)?;
    let mut p = k.plan.clone();
    plan::unplan(&mut p, id, &r.name);
    k.save_plan(p, now)?;
    if !r.remote.is_empty() {
        let d = (recipes::sync::RECIPES.to_string(), r.remote.clone());
        if !k.state.deletes.contains(&d) {
            k.state.deletes.push(d);
        }
    }
    let said = if k.state.told_bin {
        Deleted::Undo
    } else {
        k.state.told_bin = true;
        Deleted::ExplainBin
    };
    k.save_state()?;
    changed(phone);
    Ok(said)
}

/// Undo (or Bring it back): the recipe as it was (one from the server comes back as your own, and goes up again).
pub fn bring_back(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<bool, Problem> {
    let back = k.bring_back(id, phone.now())?;
    changed(phone);
    Ok(back.is_some())
}

/// Favourite or not (this phone's own: it never goes to Plenty Connect, as 0.20.4).
pub fn favourite(k: &mut Kept, phone: &dyn Phone, id: &str, on: bool) -> Result<(), Problem> {
    let Some(mut r) = k.recipe(id).cloned() else {
        return Ok(());
    };
    r.favourite = on;
    k.put_recipe(r, phone.now())
}

/// We cooked this: today, once a day. Returns whether it was added.
pub fn cooked(k: &mut Kept, phone: &dyn Phone, id: &str, serves: i64) -> Result<bool, Problem> {
    let Some(r) = k.recipe(id).cloned() else {
        return Ok(false);
    };
    let mut list = k.history.clone();
    let c = history::cooked(&Ids::of(phone).next(), &r, phone.now(), serves);
    if !history::add(&mut list, c, &tz(phone)) {
        return Ok(false);
    }
    k.save_history(list, phone.now())?;
    phone.widgets_changed();
    Ok(true)
}

/// Adds a meal to the plan.
pub fn add_meal(
    k: &mut Kept,
    phone: &dyn Phone,
    day: &str,
    slot: &str,
    recipe_id: &str,
    text: &str,
) -> Result<PlanEntry, Problem> {
    let mut e = PlanEntry::new(&Ids::of(phone).next(), day, slot);
    e.recipe_id = recipe_id.to_string();
    e.text = text.to_string();
    let mut p = k.plan.clone();
    p.push(e.clone());
    k.save_plan(p, phone.now())?;
    changed(phone);
    Ok(e)
}

/// Takes a meal off the plan (Undo puts the same meal back with [`put_meal_back`]); one from the server is deleted
/// there at the next sync.
pub fn take_off(k: &mut Kept, phone: &dyn Phone, id: &str) -> Result<Option<PlanEntry>, Problem> {
    let Some(e) = k.plan.iter().find(|e| e.id == id).cloned() else {
        return Ok(None);
    };
    let p: Vec<PlanEntry> = k.plan.iter().filter(|x| x.id != id).cloned().collect();
    k.save_plan(p, phone.now())?;
    if !e.remote.is_empty() {
        k.state
            .deletes
            .push((recipes::sync::PLAN.to_string(), e.remote.clone()));
        k.save_state()?;
    }
    changed(phone);
    Ok(Some(e))
}

/// Undo for Take off the plan.
pub fn put_meal_back(k: &mut Kept, phone: &dyn Phone, e: PlanEntry) -> Result<(), Problem> {
    k.state
        .deletes
        .retain(|(c, i)| !(c == recipes::sync::PLAN && *i == e.remote && !i.is_empty()));
    k.save_state()?;
    let mut p = k.plan.clone();
    p.push(e);
    k.save_plan(p, phone.now())?;
    changed(phone);
    Ok(())
}

/// Makes a new book (unless one has that name). Returns whether it was made.
pub fn new_book(k: &mut Kept, phone: &dyn Phone, name: &str) -> Result<bool, Problem> {
    let mut shelf = k.books.clone();
    if !books::add(&mut shelf, Book::named(name.trim())) {
        return Ok(false);
    }
    k.save_books(shelf, phone.now())?;
    Ok(true)
}

/// Adds things to the own shopping list. Returns how many were added or brought back.
pub fn add_to_list(k: &mut Kept, phone: &dyn Phone, names: &[String]) -> Result<usize, Problem> {
    let ids = Ids::of(phone);
    let mut list = k.shop.clone();
    let n = recipes::shopping::add_here(&mut list, names, || ids.next(), phone.now());
    k.save_shop(list, phone.now())?;
    phone.run_job(jobs::OTHER, false);
    Ok(n)
}

fn changed(phone: &dyn Phone) {
    phone.widgets_changed();
    phone.run_job(jobs::SYNC, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn delete_undo_and_the_plan() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_765_800_000_000, None);
        let mut k = Kept::open(dir.path()).unwrap();
        save(
            &mut k,
            &phone,
            Recipe {
                name: "Soup".into(),
                ..Recipe::default()
            },
        )
        .unwrap();
        let id = k.recipes[0].id.clone();
        assert_eq!(id.len(), 36);
        add_meal(&mut k, &phone, "2026-12-15", "dinner", &id, "").unwrap();
        assert_eq!(delete(&mut k, &phone, &id).unwrap(), Deleted::ExplainBin);
        assert!(k.recipes.is_empty() && k.plan.is_empty());
        assert!(bring_back(&mut k, &phone, &id).unwrap());
        assert_eq!(delete(&mut k, &phone, &id).unwrap(), Deleted::Undo);
        assert!(phone.jobs.borrow().contains(&"sync".to_string()));
    }

    #[test]
    fn from_the_server() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_765_800_000_000, None);
        let mut k = Kept::open(dir.path()).unwrap();
        let r = Recipe {
            id: "s1".into(),
            name: "Pav".into(),
            remote: "dev.r1".into(),
            rev: 3,
            ..Recipe::default()
        };
        k.put_recipe(r.clone(), 1).unwrap();
        save(&mut k, &phone, r).unwrap();
        assert!(k.recipe("s1").unwrap().dirty);
        delete(&mut k, &phone, "s1").unwrap();
        assert_eq!(
            k.state.deletes,
            vec![("recipes".to_string(), "dev.r1".to_string())]
        );
        let mut e = PlanEntry::new("m", "2026-12-15", "lunch");
        e.remote = "dev.m".into();
        k.save_plan(vec![e], 1).unwrap();
        let gone = take_off(&mut k, &phone, "m").unwrap().unwrap();
        assert_eq!(k.state.deletes.len(), 2);
        put_meal_back(&mut k, &phone, gone).unwrap();
        assert_eq!(k.state.deletes.len(), 1);
        assert_eq!(k.plan.len(), 1);
    }

    #[test]
    fn cooked_books_and_list() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(1_765_800_000_000, None);
        let mut k = Kept::open(dir.path()).unwrap();
        save(
            &mut k,
            &phone,
            Recipe {
                id: "r".into(),
                name: "Toast".into(),
                ..Recipe::default()
            },
        )
        .unwrap();
        assert!(cooked(&mut k, &phone, "r", 2).unwrap());
        assert!(!cooked(&mut k, &phone, "r", 2).unwrap());
        assert!(new_book(&mut k, &phone, "Nan").unwrap());
        assert!(!new_book(&mut k, &phone, "nan").unwrap());
        favourite(&mut k, &phone, "r", true).unwrap();
        assert!(k.recipe("r").unwrap().favourite);
        assert_eq!(
            add_to_list(&mut k, &phone, &["Milk".into(), "milk".into()]).unwrap(),
            1
        );
    }
}
