//! Books and their sharing (0.20.4's `BookShares` and the book parts of `RecipeStore`). A book is shared the same way
//! a recipe is (just you, the household, or some people, each able to edit or only view), and every recipe of yours
//! in it is shared that way as well as however the recipe itself is shared: the wider of the two wins, person by
//! person. A recipe added to a shared book later is shared with it. Share strings are Plenty Core's
//! (`plenty_model::share`).

use plenty_model::share::{Kind, Right, Share};

use crate::recipe::{place, Book, Recipe};

fn rank(r: Option<Right>) -> u8 {
    match r {
        Some(Right::Edit) => 2,
        Some(Right::View) => 1,
        None => 0,
    }
}

fn wider(a: Option<Right>, b: Option<Right>) -> Option<Right> {
    if rank(a) >= rank(b) {
        a
    } else {
        b
    }
}

/// Two sharings together: everyone either one reaches, each with the most either gives them.
///
/// ```
/// assert_eq!(recipes::books::merge("private", "people:sarah=edit"), "people:sarah=edit");
/// assert_eq!(recipes::books::merge("household:view", "household"), "household");
/// ```
pub fn merge(a: &str, b: &str) -> String {
    let x = Share::parse(Some(a));
    let y = Share::parse(Some(b));
    if !x.is_shared() {
        return y.format();
    }
    if !y.is_shared() {
        return x.format();
    }
    let mut people: Vec<String> = Vec::new();
    for (p, _) in x.people.iter().chain(y.people.iter()) {
        if !people.contains(p) {
            people.push(p.clone());
        }
    }
    if x.kind == Kind::Household || y.kind == Kind::Household {
        let everyone = [&x, &y]
            .into_iter()
            .filter(|s| s.kind == Kind::Household)
            .map(|s| Some(if s.view { Right::View } else { Right::Edit }))
            .fold(None, wider)
            .unwrap_or(Right::Edit);
        let exceptions = people
            .into_iter()
            .filter_map(|p| {
                let r = wider(x.right_of(&p), y.right_of(&p)).unwrap_or(everyone);
                (r != everyone).then_some((p, r))
            })
            .collect();
        Share {
            kind: Kind::Household,
            view: everyone == Right::View,
            people: exceptions,
        }
        .format()
    } else {
        let list = people
            .into_iter()
            .map(|p| {
                let r = wider(x.right_of(&p), y.right_of(&p)).unwrap_or(Right::View);
                (p, r)
            })
            .collect();
        Share {
            kind: Kind::People,
            view: false,
            people: list,
        }
        .format()
    }
}

/// Whether a share string shares with anyone.
pub fn is_shared(share: &str) -> bool {
    Share::parse(Some(share)).is_shared()
}

/// Whether `me` can change something `owner` shared this way.
pub fn can_edit(share: &str, owner: &str, me: &str) -> bool {
    owner == me || Share::parse(Some(share)).right_of(me) == Some(Right::Edit)
}

/// How a recipe of yours is shared on the server: its own sharing, widened by every shared book it's in.
pub fn effective(own: &str, books: &[String], shelf: &[Book]) -> String {
    books
        .iter()
        .filter_map(|n| shelf.iter().find(|b| &b.name == n))
        .filter(|b| is_shared(&b.share))
        .fold(own.to_string(), |acc, b| merge(&acc, &b.share))
}

/// Every book: the saved ones, then books a recipe names that aren't saved yet (shared with you, or from an
/// import), each once, none without a name.
pub fn all(saved: &[Book], recipes: &[Recipe]) -> Vec<Book> {
    let mut out: Vec<Book> = saved.to_vec();
    for r in recipes {
        for n in &r.books {
            if !out.iter().any(|b| &b.name == n) {
                out.push(Book::named(n));
            }
        }
    }
    out.retain(|b| !b.name.trim().is_empty());
    out
}

/// Adds a book unless one with the same name (in any case) is there.
pub fn add(saved: &mut Vec<Book>, b: Book) -> bool {
    if saved
        .iter()
        .any(|x| x.name.to_lowercase() == b.name.to_lowercase())
    {
        return false;
    }
    saved.push(b);
    true
}

/// A recipe from the server and changed here goes back up; one only here just changes.
fn changed_here(r: &mut Recipe) {
    r.dirty = !r.remote.is_empty() && !r.view_only;
}

/// Renames a book: the shelf and every recipe in it. Returns the recipes that changed.
pub fn rename(saved: &mut [Book], recipes: &mut [Recipe], from: &str, to: &str) -> Vec<String> {
    for b in saved.iter_mut().filter(|b| b.name == from) {
        b.name = to.to_string();
    }
    let mut changed = Vec::new();
    for r in recipes
        .iter_mut()
        .filter(|r| r.books.iter().any(|b| b == from))
    {
        for b in r.books.iter_mut().filter(|b| *b == from) {
            *b = to.to_string();
        }
        changed_here(r);
        changed.push(r.id.clone());
    }
    changed
}

/// Deletes a book: its recipes stay (in no book, or their other books) and stop being shared through it. Returns
/// the recipes that changed.
pub fn delete(saved: &mut Vec<Book>, recipes: &mut [Recipe], name: &str) -> Vec<String> {
    saved.retain(|b| b.name != name);
    let mut changed = Vec::new();
    for r in recipes
        .iter_mut()
        .filter(|r| r.books.iter().any(|b| b == name))
    {
        r.books.retain(|b| b != name);
        changed_here(r);
        changed.push(r.id.clone());
    }
    changed
}

/// Shares a book: every recipe of yours in it is shared that way too (now, and any added later); yours kept on this
/// phone only move to your account, as a shared book can't hold them back. Returns how many moved and the recipes
/// that changed.
pub fn share(
    saved: &mut Vec<Book>,
    recipes: &mut [Recipe],
    name: &str,
    share: &str,
) -> (usize, Vec<String>) {
    let mut b = saved
        .iter()
        .find(|b| b.name == name)
        .cloned()
        .unwrap_or_else(|| Book::named(name));
    saved.retain(|x| x.name != name);
    b.share = share.to_string();
    saved.push(b);
    let shared = is_shared(share);
    let mut moved = 0;
    let mut changed = Vec::new();
    for r in recipes
        .iter_mut()
        .filter(|r| r.is_mine() && r.books.iter().any(|b| b == name))
    {
        if shared && r.place == place::DEVICE {
            r.place = place::ACCOUNT.to_string();
            moved += 1;
        }
        r.dirty = !r.remote.is_empty();
        changed.push(r.id.clone());
    }
    (moved, changed)
}

/// Book sharing heard from your other devices (it travels with your recipes): kept, nothing else changed. Returns
/// whether anything changed.
pub fn learn_shares(saved: &mut Vec<Book>, shares: &[(String, String)]) -> bool {
    let mut any = false;
    for (n, sh) in shares {
        match saved.iter_mut().find(|b| &b.name == n) {
            Some(b) if &b.share != sh => {
                b.share = sh.clone();
                any = true;
            }
            Some(_) => {}
            None => {
                let mut b = Book::named(n);
                b.share = sh.clone();
                saved.push(b);
                any = true;
            }
        }
    }
    any
}

/// A recipe of yours kept on this phone only that's in a shared book goes to your account, to be shared with it.
pub fn kept_right(r: &mut Recipe, shelf: &[Book]) {
    let in_shared = r.is_mine()
        && r.books
            .iter()
            .any(|n| shelf.iter().any(|b| &b.name == n && is_shared(&b.share)));
    if r.place == place::DEVICE && in_shared {
        r.place = place::ACCOUNT.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn right(share: &str, p: &str) -> Option<Right> {
        Share::parse(Some(share)).right_of(p)
    }

    #[test]
    fn book_sharing_widens() {
        // UpdateTest.bookSharingWidens
        assert_eq!(merge("private", "people:sarah=edit"), "people:sarah=edit");
        let both = merge("people:dad=view", "people:sarah=edit");
        assert_eq!(Share::parse(Some(&both)).kind, Kind::People);
        assert_eq!(right(&both, "dad"), Some(Right::View));
        assert_eq!(right(&both, "sarah"), Some(Right::Edit));
        assert_eq!(
            right(&merge("people:sarah=view", "people:sarah=edit"), "sarah"),
            Some(Right::Edit)
        );
        let h = merge("household:view", "people:sarah=edit");
        assert_eq!(Share::parse(Some(&h)).kind, Kind::Household);
        assert_eq!(right(&h, "mum"), Some(Right::View));
        assert_eq!(right(&h, "sarah"), Some(Right::Edit));
        assert_eq!(merge("household:view", "household"), "household");
        assert_eq!(merge("people:dad=view", "private"), "people:dad=view");
    }

    #[test]
    fn effective_sharing_from_books() {
        // UpdateTest.effectiveSharingFromBooks
        let mut weeknights = Book::named("Weeknights");
        weeknights.share = "people:sarah=edit".into();
        let shelf = vec![weeknights, Book::named("Mine")];
        let names = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            effective("private", &names(&["Weeknights", "Mine"]), &shelf),
            "people:sarah=edit"
        );
        assert_eq!(effective("private", &names(&["Mine"]), &shelf), "private");
        assert_eq!(effective("private", &[], &shelf), "private");
        assert!(can_edit("people:sarah=edit", "dad", "sarah"));
        assert!(!can_edit("household:view", "dad", "sarah"));
        assert!(can_edit("private", "dad", "dad"));
    }

    #[test]
    fn shelf_changes() {
        let mut saved = vec![Book::named("Nan")];
        let mut rs = vec![
            Recipe {
                id: "a".into(),
                books: vec!["Nan".into(), "Other".into()],
                place: place::DEVICE.into(),
                ..Recipe::default()
            },
            Recipe {
                id: "b".into(),
                books: vec!["Nan".into()],
                remote: "dev.b".into(),
                ..Recipe::default()
            },
            Recipe {
                id: "c".into(),
                books: vec!["Nan".into()],
                owner: "Sam".into(),
                ..Recipe::default()
            },
        ];
        let names: Vec<String> = all(&saved, &rs).into_iter().map(|b| b.name).collect();
        assert_eq!(names, ["Nan", "Other"]);
        assert!(!add(&mut saved, Book::named("nan")));
        let (moved, changed) = share(&mut saved, &mut rs, "Nan", "household");
        assert_eq!((moved, changed.len()), (1, 2));
        assert_eq!(rs[0].place, place::ACCOUNT);
        assert!(rs[1].dirty);
        assert_eq!(rename(&mut saved, &mut rs, "Nan", "Nanna's").len(), 3);
        assert_eq!(rs[2].books, ["Nanna's"]);
        assert_eq!(delete(&mut saved, &mut rs, "Nanna's").len(), 3);
        assert!(saved.is_empty());
        assert_eq!(rs[0].books, ["Other"]);
        assert!(learn_shares(
            &mut saved,
            &[("Weeknights".into(), "household".into())]
        ));
        assert!(!learn_shares(
            &mut saved,
            &[("Weeknights".into(), "household".into())]
        ));
        let mut r = Recipe {
            books: vec!["Weeknights".into()],
            place: place::DEVICE.into(),
            ..Recipe::default()
        };
        kept_right(&mut r, &saved);
        assert_eq!(r.place, place::ACCOUNT);
    }
}
