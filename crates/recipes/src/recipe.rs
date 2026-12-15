//! The records, in 0.20.4's shapes exactly (`Recipe.kt`, `History.kt`, `Shopping.kt`): a recipe (`v` 1), its
//! ingredients ("## " marks a heading in the file), a book, a meal on the plan, a time something was cooked, and a
//! thing on the app's own shopping list. Every field 0.20.4 writes is read the way it read it, fields this version
//! doesn't know are kept and written back (Standard §9.2), and fields 0.20.4 leaves out when empty are left out.

use serde_json::{json, Map, Value};

use crate::ingredient;
use crate::json::{self, Obj};

/// How much work a recipe is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effort {
    /// "easy".
    Easy,
    /// "medium".
    Medium,
    /// "project" (shown as Weekend project).
    Project,
}

impl Effort {
    /// Every effort, in order.
    pub const ALL: [Effort; 3] = [Effort::Easy, Effort::Medium, Effort::Project];

    /// The word in the file.
    pub fn key(self) -> &'static str {
        match self {
            Effort::Easy => "easy",
            Effort::Medium => "medium",
            Effort::Project => "project",
        }
    }

    /// From the word in the file.
    pub fn of(key: &str) -> Option<Effort> {
        Effort::ALL.into_iter().find(|e| e.key() == key)
    }
}

/// Where a recipe is kept: on your Plenty Connect account (the default), the household's, or this phone only.
pub mod place {
    /// Your account.
    pub const ACCOUNT: &str = "account";
    /// The household's.
    pub const FAMILY: &str = "family";
    /// This phone only (never synced).
    pub const DEVICE: &str = "device";
}

/// A web page's photo still to be fetched, kept in [`Recipe::photo`] with this mark.
pub const REMOTE: &str = "remote:";

/// A photo's file name as the app makes them ("3f9c2a1b-7d4.jpg", "h_<hash>.jpg"): letters, numbers, `_ . -`,
/// never a path. Names from elsewhere (an import, Plenty Connect, another device) are only used when they're one of
/// these, so one can never reach outside the photos folder.
///
/// ```
/// use recipes::recipe::is_safe_name;
/// assert!(is_safe_name("3f9c2a1b7d4e.jpg"));
/// assert!(!is_safe_name("../shared_prefs/Prefs.xml"));
/// ```
pub fn is_safe_name(name: &str) -> bool {
    let n = name.chars().count();
    let mut chars = name.chars();
    (1..=120).contains(&n)
        && !name.contains("..")
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

/// One line of a recipe's ingredients as written ("2 cups plain flour, sifted"), or a heading ("For the gravy").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    /// The words, as the person wrote them (a heading without its colon).
    pub text: String,
    /// A sub-heading, not something to buy.
    pub heading: bool,
}

impl Ingredient {
    /// A line.
    pub fn line(text: &str) -> Ingredient {
        Ingredient {
            text: text.to_string(),
            heading: false,
        }
    }

    /// A heading.
    pub fn heading(text: &str) -> Ingredient {
        Ingredient {
            text: text.to_string(),
            heading: true,
        }
    }

    /// The line read into its parts.
    pub fn parsed(&self) -> ingredient::Parsed {
        ingredient::parse(&self.text)
    }

    /// As the file has it ("## " before a heading).
    pub fn to_file(&self) -> String {
        if self.heading {
            format!("## {}", self.text)
        } else {
            self.text.clone()
        }
    }

    /// From the file.
    pub fn from_file(s: &str) -> Ingredient {
        match s.strip_prefix("## ") {
            Some(h) => Ingredient::heading(h),
            None => Ingredient::line(s),
        }
    }
}

/// Nutrition for one serve: the keys kept, in the order shown (an Australian nutrition panel's order).
pub mod nutrition {
    /// Energy's key.
    pub const ENERGY: &str = "calories";
    /// Every key, in order.
    pub const KEYS: [&str; 8] = [
        ENERGY,
        "protein",
        "fat",
        "saturatedFat",
        "carbohydrate",
        "sugar",
        "fibre",
        "sodium",
    ];

    /// The unit each is usually written in.
    pub fn unit(key: &str) -> &'static str {
        match key {
            ENERGY => "kcal",
            "sodium" => "mg",
            k if KEYS.contains(&k) => "g",
            _ => "",
        }
    }

    /// schema.org's `NutritionInformation` name for each.
    pub fn schema(key: &str) -> Option<&'static str> {
        Some(match key {
            ENERGY => "calories",
            "protein" => "proteinContent",
            "fat" => "fatContent",
            "saturatedFat" => "saturatedFatContent",
            "carbohydrate" => "carbohydrateContent",
            "sugar" => "sugarContent",
            "fibre" => "fiberContent",
            "sodium" => "sodiumContent",
            _ => return None,
        })
    }

    /// "12" → "12 g" (a number alone gets its usual unit); "320 calories" → "320 kcal"; at most 40 characters.
    ///
    /// ```
    /// use recipes::recipe::nutrition::tidy;
    /// assert_eq!(tidy("calories", "320"), "320 kcal");
    /// assert_eq!(tidy("protein", " 12 "), "12 g");
    /// ```
    pub fn tidy(key: &str, raw: &str) -> String {
        let t: String = raw
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(40)
            .collect();
        if t.is_empty() {
            return String::new();
        }
        let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        let is_number = match t.split_once(['.', ',']) {
            Some((a, b)) => digits(a) && digits(b),
            None => digits(&t),
        };
        if is_number {
            return format!("{t} {}", unit(key));
        }
        replace_word_calories(&t)
    }

    fn replace_word_calories(t: &str) -> String {
        let lower = t.to_lowercase();
        let mut out = String::new();
        let mut i = 0;
        let bytes = lower.as_bytes();
        while i < t.len() {
            let rest = lower.get(i..).unwrap_or("");
            let before_ok = i == 0
                || !bytes
                    .get(i - 1)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
            let after = i + "calories".len();
            let after_ok = !bytes
                .get(after)
                .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
            if rest.starts_with("calories") && before_ok && after_ok && t.is_char_boundary(after) {
                out.push_str("kcal");
                i = after;
            } else if let Some(c) = t.get(i..).and_then(|s| s.chars().next()) {
                out.push(c);
                i += c.len_utf8();
            } else {
                break;
            }
        }
        out
    }
}

/// A recipe. Every field the person can't see is optional, so files from older or newer versions still open.
#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
    /// Its id (a UUID; "s" and a hash for one that came from Plenty Connect).
    pub id: String,
    /// Its name.
    pub name: String,
    /// A line about it.
    pub description: String,
    /// The ingredients, in order.
    pub ingredients: Vec<Ingredient>,
    /// The method's steps.
    pub steps: Vec<String>,
    /// Notes.
    pub notes: String,
    /// Minutes, 0 when not known.
    pub prep_minutes: i64,
    /// Minutes, 0 when not known.
    pub cook_minutes: i64,
    /// Total time when that's all the source gave (otherwise prep + cook).
    pub total_minutes: i64,
    /// How many it serves, 0 when not known.
    pub serves: i64,
    /// "Makes 24 biscuits", when the yield isn't a number of people (`yield` in the file).
    pub yield_text: String,
    /// The effort picked, if any.
    pub effort: Option<Effort>,
    /// Tags.
    pub tags: Vec<String>,
    /// The books it's in, by name.
    pub books: Vec<String>,
    /// The web page it came from.
    pub source_url: String,
    /// Where it came from, in words ("dishes.com · Dee").
    pub source_name: String,
    /// The photo's file name, a web photo still to fetch ([`REMOTE`]), or "".
    pub photo: String,
    /// The scanned pages it came from (file names).
    pub pages: Vec<String>,
    /// A favourite.
    pub favourite: bool,
    /// When it was made (ms since 1970).
    pub created: i64,
    /// When it last changed (ms since 1970).
    pub modified: i64,
    /// How it's shared on Plenty Connect ("private", "household", "people:…").
    pub share: String,
    /// Where it's kept ([`place`]).
    pub place: String,
    /// Someone else's, shared with you: their name; "" when it's yours.
    pub owner: String,
    /// Shared with you to see only.
    pub view_only: bool,
    /// Lines the importer wasn't sure of (indexes into the ingredients).
    pub unsure: Vec<i64>,
    /// The server's id for one that came from Plenty Connect.
    pub remote: String,
    /// The server's revision of it.
    pub rev: i64,
    /// Changed here since it came from the server.
    pub dirty: bool,
    /// Nutrition for one serve by [`nutrition`] key, as written ("320 kcal").
    pub nutrition: Vec<(String, String)>,
    /// Fields this version doesn't know, kept as they were.
    pub extra: Obj,
}

impl Default for Recipe {
    fn default() -> Recipe {
        Recipe {
            id: String::new(),
            name: String::new(),
            description: String::new(),
            ingredients: Vec::new(),
            steps: Vec::new(),
            notes: String::new(),
            prep_minutes: 0,
            cook_minutes: 0,
            total_minutes: 0,
            serves: 0,
            yield_text: String::new(),
            effort: None,
            tags: Vec::new(),
            books: Vec::new(),
            source_url: String::new(),
            source_name: String::new(),
            photo: String::new(),
            pages: Vec::new(),
            favourite: false,
            created: 0,
            modified: 0,
            share: "private".to_string(),
            place: place::ACCOUNT.to_string(),
            owner: String::new(),
            view_only: false,
            unsure: Vec::new(),
            remote: String::new(),
            rev: 0,
            dirty: false,
            nutrition: Vec::new(),
            extra: Obj::new(),
        }
    }
}

/// The fields 0.20.4 knows.
const KNOWN: [&str; 31] = [
    "v",
    "id",
    "name",
    "description",
    "ingredients",
    "steps",
    "notes",
    "prepMinutes",
    "cookMinutes",
    "totalMinutes",
    "serves",
    "yield",
    "effort",
    "tags",
    "books",
    "sourceUrl",
    "sourceName",
    "photo",
    "pages",
    "favourite",
    "created",
    "modified",
    "share",
    "place",
    "owner",
    "viewOnly",
    "unsure",
    "remote",
    "rev",
    "dirty",
    "nutrition",
];

/// Effort worked out when none was picked (0.20.4's `guessEffort`): from the time and the number of ingredients and
/// steps.
///
/// ```
/// use recipes::recipe::{guess_effort, Effort};
/// assert_eq!(guess_effort(25, 6, 4), Effort::Easy);
/// assert_eq!(guess_effort(180, 6, 4), Effort::Project);
/// assert_eq!(guess_effort(45, 12, 8), Effort::Medium);
/// ```
pub fn guess_effort(minutes: i64, ingredients: usize, steps: usize) -> Effort {
    if (1..=30).contains(&minutes) && ingredients <= 10 && steps <= 6 {
        Effort::Easy
    } else if minutes > 120 || ingredients > 18 || steps > 12 {
        Effort::Project
    } else if minutes == 0 && ingredients <= 8 && steps <= 5 {
        Effort::Easy
    } else {
        Effort::Medium
    }
}

impl Recipe {
    /// Its time: the total when the source gave only that, else prep and cook together.
    pub fn minutes(&self) -> i64 {
        if self.total_minutes > 0 {
            self.total_minutes
        } else {
            self.prep_minutes + self.cook_minutes
        }
    }

    /// Yours (not someone else's shared with you).
    pub fn is_mine(&self) -> bool {
        self.owner.is_empty()
    }

    /// The effort picked, else worked out.
    pub fn effort_or_guess(&self) -> Effort {
        self.effort.unwrap_or_else(|| {
            guess_effort(
                self.minutes(),
                self.ingredients.iter().filter(|i| !i.heading).count(),
                self.steps.len(),
            )
        })
    }

    /// Every word a search finds it by, lower case.
    pub fn search_text(&self) -> String {
        let mut parts: Vec<&str> = vec![
            &self.name,
            &self.description,
            &self.notes,
            &self.source_name,
        ];
        parts.extend(self.ingredients.iter().map(|i| i.text.as_str()));
        parts.extend(self.steps.iter().map(String::as_str));
        parts.extend(self.tags.iter().map(String::as_str));
        parts.extend(self.books.iter().map(String::as_str));
        parts.join("\n").to_lowercase()
    }

    /// A nutrition value by key ("" when not known).
    pub fn nutrition_of(&self, key: &str) -> &str {
        self.nutrition
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    }

    /// The recipe as 0.20.4 writes it (its fields in 0.20.4's order, empty ones left out as it leaves them out),
    /// then the fields this version doesn't know.
    pub fn to_json(&self) -> Obj {
        let mut o = Map::new();
        o.insert("v".into(), json!(1));
        o.insert("id".into(), json!(self.id));
        o.insert("name".into(), json!(self.name));
        put_text(&mut o, "description", &self.description);
        o.insert(
            "ingredients".into(),
            Value::Array(
                self.ingredients
                    .iter()
                    .map(|i| Value::String(i.to_file()))
                    .collect(),
            ),
        );
        o.insert("steps".into(), json!(self.steps));
        put_text(&mut o, "notes", &self.notes);
        put_int(&mut o, "prepMinutes", self.prep_minutes);
        put_int(&mut o, "cookMinutes", self.cook_minutes);
        put_int(&mut o, "totalMinutes", self.total_minutes);
        put_int(&mut o, "serves", self.serves);
        put_text(&mut o, "yield", &self.yield_text);
        if let Some(e) = self.effort {
            o.insert("effort".into(), json!(e.key()));
        }
        put_list(&mut o, "tags", &self.tags);
        put_list(&mut o, "books", &self.books);
        put_text(&mut o, "sourceUrl", &self.source_url);
        put_text(&mut o, "sourceName", &self.source_name);
        put_text(&mut o, "photo", &self.photo);
        put_list(&mut o, "pages", &self.pages);
        if self.favourite {
            o.insert("favourite".into(), json!(true));
        }
        o.insert("created".into(), json!(self.created));
        o.insert("modified".into(), json!(self.modified));
        o.insert("share".into(), json!(self.share));
        o.insert("place".into(), json!(self.place));
        put_text(&mut o, "owner", &self.owner);
        if self.view_only {
            o.insert("viewOnly".into(), json!(true));
        }
        if !self.unsure.is_empty() {
            o.insert("unsure".into(), json!(self.unsure));
        }
        put_text(&mut o, "remote", &self.remote);
        put_int(&mut o, "rev", self.rev);
        if self.dirty {
            o.insert("dirty".into(), json!(true));
        }
        let n: Obj = self
            .nutrition
            .iter()
            .filter(|(_, v)| !v.trim().is_empty())
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect();
        if !n.is_empty() {
            o.insert("nutrition".into(), Value::Object(n));
        }
        for (k, v) in &self.extra {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
        o
    }

    /// A recipe read as 0.20.4 reads it. `now` stands in for a missing `created` or `modified`; a missing id stays
    /// "" (the caller gives it one). Photo and page names that aren't the app's own are dropped (a web photo still to
    /// fetch is kept).
    pub fn from_json(o: &Obj, now: i64) -> Recipe {
        let photo = json::text(o, "photo");
        Recipe {
            id: json::text(o, "id"),
            name: json::text(o, "name"),
            description: json::text(o, "description"),
            ingredients: json::strings(o, "ingredients")
                .iter()
                .map(|s| Ingredient::from_file(s))
                .collect(),
            steps: json::strings(o, "steps"),
            notes: json::text(o, "notes"),
            prep_minutes: json::int(o, "prepMinutes"),
            cook_minutes: json::int(o, "cookMinutes"),
            total_minutes: json::int(o, "totalMinutes"),
            serves: json::int(o, "serves"),
            yield_text: json::text(o, "yield"),
            effort: Effort::of(&json::text(o, "effort")),
            tags: json::strings(o, "tags"),
            books: json::strings(o, "books"),
            source_url: json::text(o, "sourceUrl"),
            source_name: json::text(o, "sourceName"),
            photo: if photo.starts_with(REMOTE) || is_safe_name(&photo) {
                photo
            } else {
                String::new()
            },
            pages: json::strings(o, "pages")
                .into_iter()
                .filter(|p| is_safe_name(p))
                .collect(),
            favourite: json::flag(o, "favourite"),
            created: json::long_or(o, "created", now),
            modified: json::long_or(o, "modified", now),
            share: json::text_or(o, "share", "private"),
            place: json::text_or(o, "place", place::ACCOUNT),
            owner: json::text(o, "owner"),
            view_only: json::flag(o, "viewOnly"),
            unsure: match o.get("unsure") {
                Some(Value::Array(a)) => a
                    .iter()
                    .map(|v| json::number_of(v).map(|f| f.trunc() as i64).unwrap_or(0))
                    .collect(),
                _ => Vec::new(),
            },
            remote: json::text(o, "remote"),
            rev: json::long_or(o, "rev", 0),
            dirty: json::flag(o, "dirty"),
            nutrition: read_nutrition(o.get("nutrition")),
            extra: json::others(o, &KNOWN),
        }
    }
}

fn read_nutrition(v: Option<&Value>) -> Vec<(String, String)> {
    let Some(Value::Object(n)) = v else {
        return Vec::new();
    };
    n.iter()
        .filter(|(k, _)| nutrition::KEYS.contains(&k.as_str()))
        .filter_map(|(k, v)| {
            let words = match v {
                Value::Null => return None,
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let t = json::take(words.trim(), 40);
            (!t.is_empty()).then(|| (k.clone(), t))
        })
        .collect()
}

fn put_text(o: &mut Obj, key: &str, v: &str) {
    if !v.is_empty() {
        o.insert(key.into(), json!(v));
    }
}

fn put_int(o: &mut Obj, key: &str, v: i64) {
    if v > 0 {
        o.insert(key.into(), json!(v));
    }
}

fn put_list(o: &mut Obj, key: &str, v: &[String]) {
    if !v.is_empty() {
        o.insert(key.into(), json!(v));
    }
}

/// A book's kind.
pub mod book_kind {
    /// One the person made.
    pub const MINE: &str = "mine";
    /// A scanned cookbook.
    pub const SCANNED: &str = "scanned";
    /// An imported PDF.
    pub const PDF: &str = "pdf";
}

/// A shelf of recipes: a scanned cookbook, an imported PDF, or one the person made. Known by its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    /// Its name.
    pub name: String,
    /// [`book_kind`].
    pub kind: String,
    /// Pages scanned or in the PDF.
    pub pages: i64,
    /// How it's shared ("private" when just yours).
    pub share: String,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

impl Book {
    /// A book of your own, not shared.
    pub fn named(name: &str) -> Book {
        Book {
            name: name.to_string(),
            kind: book_kind::MINE.to_string(),
            pages: 0,
            share: "private".to_string(),
            extra: Obj::new(),
        }
    }

    /// As 0.20.4 writes it (`share` only when it isn't private).
    pub fn to_json(&self) -> Obj {
        let mut o = Map::new();
        o.insert("name".into(), json!(self.name));
        o.insert("kind".into(), json!(self.kind));
        o.insert("pages".into(), json!(self.pages));
        if self.share != "private" {
            o.insert("share".into(), json!(self.share));
        }
        for (k, v) in &self.extra {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
        o
    }

    /// As 0.20.4 reads it.
    pub fn from_json(o: &Obj) -> Book {
        let share = json::text_or(o, "share", "private");
        Book {
            name: json::text(o, "name"),
            kind: json::text_or(o, "kind", book_kind::MINE),
            pages: json::int(o, "pages"),
            share: if share.is_empty() {
                "private".to_string()
            } else {
                share
            },
            extra: json::others(o, &["name", "kind", "pages", "share"]),
        }
    }
}

/// A meal slot on the plan.
pub mod slot {
    /// Breakfast.
    pub const BREAKFAST: &str = "breakfast";
    /// Lunch.
    pub const LUNCH: &str = "lunch";
    /// Dinner.
    pub const DINNER: &str = "dinner";
    /// Other ("Bake", "Snacks").
    pub const OTHER: &str = "other";
    /// Every slot, in the day's order.
    pub const ALL: [&str; 4] = [BREAKFAST, LUNCH, DINNER, OTHER];
}

/// One meal on the plan: a day (yyyy-MM-dd), which meal, and a recipe or just words ("Leftovers").
#[derive(Debug, Clone, PartialEq)]
pub struct PlanEntry {
    /// Its id.
    pub id: String,
    /// The day, yyyy-MM-dd.
    pub day: String,
    /// [`slot`].
    pub slot: String,
    /// The recipe's id, or "".
    pub recipe_id: String,
    /// Words instead of (or as well as) a recipe.
    pub text: String,
    /// Serves, 0 when not set.
    pub serves: i64,
    /// Who put it on the plan: "" (you, here), "me" (your other device), or a name.
    pub from: String,
    /// The server's id, for one that came from it.
    pub remote: String,
    /// The server's revision.
    pub rev: i64,
    /// Changed here (moved to another day) since it came from the server.
    pub dirty: bool,
    /// Yours from another device, kept as this phone's when you left the server: the record it was.
    pub was: String,
    /// Fields this version doesn't know.
    pub extra: Obj,
}

impl PlanEntry {
    /// A meal of your own.
    pub fn new(id: &str, day: &str, slot: &str) -> PlanEntry {
        PlanEntry {
            id: id.to_string(),
            day: day.to_string(),
            slot: slot.to_string(),
            recipe_id: String::new(),
            text: String::new(),
            serves: 0,
            from: String::new(),
            remote: String::new(),
            rev: 0,
            dirty: false,
            was: String::new(),
            extra: Obj::new(),
        }
    }

    /// As 0.20.4 writes it.
    pub fn to_json(&self) -> Obj {
        let mut o = Map::new();
        o.insert("id".into(), json!(self.id));
        o.insert("day".into(), json!(self.day));
        o.insert("slot".into(), json!(self.slot));
        o.insert("recipe".into(), json!(self.recipe_id));
        o.insert("text".into(), json!(self.text));
        o.insert("serves".into(), json!(self.serves));
        o.insert("from".into(), json!(self.from));
        o.insert("remote".into(), json!(self.remote));
        put_int(&mut o, "rev", self.rev);
        if self.dirty {
            o.insert("dirty".into(), json!(true));
        }
        put_text(&mut o, "was", &self.was);
        for (k, v) in &self.extra {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
        o
    }

    /// As 0.20.4 reads it (a missing id stays "": the caller gives it one).
    pub fn from_json(o: &Obj) -> PlanEntry {
        PlanEntry {
            id: json::text(o, "id"),
            day: json::text(o, "day"),
            slot: json::text_or(o, "slot", slot::DINNER),
            recipe_id: json::text(o, "recipe"),
            text: json::text(o, "text"),
            serves: json::int(o, "serves"),
            from: json::text(o, "from"),
            remote: json::text(o, "remote"),
            rev: json::long_or(o, "rev", 0),
            dirty: json::flag(o, "dirty"),
            was: json::text(o, "was"),
            extra: json::others(
                o,
                &[
                    "id", "day", "slot", "recipe", "text", "serves", "from", "remote", "rev",
                    "dirty", "was",
                ],
            ),
        }
    }
}

/// One time something was cooked: the recipe (and its name then, in case it's deleted later) and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cooked {
    /// Its id.
    pub id: String,
    /// The recipe's id.
    pub recipe_id: String,
    /// The recipe's name when it was cooked.
    pub name: String,
    /// When (ms since 1970).
    pub at: i64,
    /// Serves, 0 when not set.
    pub serves: i64,
}

impl Cooked {
    /// As 0.20.4 writes it.
    pub fn to_json(&self) -> Obj {
        let mut o = Map::new();
        o.insert("id".into(), json!(self.id));
        o.insert("recipe".into(), json!(self.recipe_id));
        o.insert("name".into(), json!(self.name));
        o.insert("at".into(), json!(self.at));
        put_int(&mut o, "serves", self.serves);
        o
    }

    /// As 0.20.4 reads it.
    pub fn from_json(o: &Obj) -> Cooked {
        Cooked {
            id: json::text(o, "id"),
            recipe_id: json::text(o, "recipe"),
            name: json::text(o, "name"),
            at: json::long_or(o, "at", 0),
            serves: json::int(o, "serves"),
        }
    }
}

/// One thing on a shopping list (the app's own, or Home Assistant's, where `id` is its id there).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopItem {
    /// Its id.
    pub id: String,
    /// What to buy.
    pub name: String,
    /// Ticked off.
    pub done: bool,
    /// When it was added (ms since 1970).
    pub added: i64,
    /// Its revision on Plenty Connect (Home Assistant through the server).
    pub rev: i64,
}

impl ShopItem {
    /// As 0.20.4 writes the own list's items.
    pub fn to_json(&self) -> Obj {
        let mut o = Map::new();
        o.insert("id".into(), json!(self.id));
        o.insert("name".into(), json!(self.name));
        o.insert("done".into(), json!(self.done));
        o.insert("added".into(), json!(self.added));
        o
    }

    /// As 0.20.4 reads them.
    pub fn from_json(o: &Obj) -> ShopItem {
        ShopItem {
            id: json::text(o, "id"),
            name: json::text(o, "name"),
            done: json::flag(o, "done"),
            added: json::long_or(o, "added", 0),
            rev: 0,
        }
    }
}

#[cfg(test)]
mod tests;
