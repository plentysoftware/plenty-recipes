//! Reading recipe files (0.20.4's `Importers`): Plenty Recipes' own zip, Mealie (JSON and zip), Nextcloud Cookbook
//! (a folder per recipe), Paprika (`.paprikarecipes`: a zip of gzipped JSON with the photo inside), Tandoor (a zip of
//! zips), schema.org JSON (one, a list or a `@graph`), a saved web page, and plain text ("# Name", "## Ingredients",
//! "## Method"). The formats are facts, read with our own code.
//!
//! Limits (handover §8): the file itself is at most [`MAX_FILE`]; everything unpacked from it, nested zips included,
//! at most [`MAX_UNPACKED`] (a zip or gzip bomb stops there, and stops the whole import); at most [`MAX_ENTRIES`]
//! entries; entry names with `..` are skipped; photo names are only ever ones the app makes. A recipe that can't be
//! read is skipped, not the import.
//!
//! The engine never decodes pictures: a photo comes back as bytes in [`Got::photos`], and the recipe's `photo` (and
//! `pages`) name it with [`PHOTO_MARK`] until the app logic has made it a JPEG in the photos folder.

use std::io::Read;

use base64::Engine as _;
use serde_json::Value;

use crate::durations;
use crate::ingredient;
use crate::json::{self, Obj};
use crate::recipe::{Book, Cooked, Ingredient, PlanEntry, Recipe, ShopItem, REMOTE};
use crate::schema;
use crate::text;

/// The biggest file brought in (200 MB).
pub const MAX_FILE: u64 = 200 * 1024 * 1024;
/// The most a file may unpack to, all of it together (256 MB, 0.20.4's).
pub const MAX_UNPACKED: u64 = 256 * 1024 * 1024;
/// The most entries a zip may have.
pub const MAX_ENTRIES: usize = 50_000;
/// A photo still in [`Got::photos`]: `photo` and `pages` hold this, then its key.
pub const PHOTO_MARK: &str = "import:";

/// Why an import stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Too big, or unpacks to too much ("That file is too big to bring in (200 MB at most).").
    TooBig,
    /// Not a file this app can read ("Couldn't open that file.").
    Unreadable,
}

impl Problem {
    /// The words for people.
    pub fn words(&self) -> String {
        crate::words::w(match self {
            Problem::TooBig => "rn_too_big",
            Problem::Unreadable => "rn_cant_open",
        })
    }
}

/// What a file held.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Got {
    /// The recipes (ids as the file had them; give them fresh ones with [`fresh`]).
    pub recipes: Vec<Recipe>,
    /// Books.
    pub books: Vec<Book>,
    /// Meals on the plan.
    pub plan: Vec<PlanEntry>,
    /// Cooking history.
    pub history: Vec<Cooked>,
    /// Photos by key, as the file had them (any picture format).
    pub photos: Vec<(String, Vec<u8>)>,
    /// The app's own shopping list (a Plenty Recipes file that had it ticked).
    pub shop: Vec<ShopItem>,
    /// Recipes that waited in the bin (a Plenty Recipes backup from 17 Dec on), their photos keyed as the recipes'.
    pub bin: Vec<crate::bin::Binned>,
}

impl Got {
    fn recipes(recipes: Vec<Recipe>) -> Got {
        Got {
            recipes,
            ..Got::default()
        }
    }

    fn keep_photo(&mut self, bytes: Vec<u8>) -> String {
        let key = format!("{PHOTO_MARK}{}", self.photos.len());
        self.photos.push((key.clone(), bytes));
        key
    }

    /// A photo's bytes by its key.
    pub fn photo(&self, key: &str) -> Option<&[u8]> {
        self.photos
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, b)| b.as_slice())
    }
}

struct Budget {
    left: u64,
}

impl Budget {
    fn read(&mut self, input: &mut dyn Read) -> Result<Vec<u8>, Problem> {
        let mut out = Vec::new();
        let mut limited = input.take(self.left + 1);
        limited
            .read_to_end(&mut out)
            .map_err(|_| Problem::Unreadable)?;
        let n = out.len() as u64;
        if n > self.left {
            return Err(Problem::TooBig);
        }
        self.left -= n;
        Ok(out)
    }
}

fn is_zip(b: &[u8]) -> bool {
    b.len() > 4 && b.first() == Some(&0x50) && b.get(1) == Some(&0x4b)
}

fn is_gzip(b: &[u8]) -> bool {
    b.len() > 2 && b.first() == Some(&0x1f) && b.get(1) == Some(&0x8b)
}

fn unzip(bytes: &[u8], budget: &mut Budget) -> Result<Vec<(String, Vec<u8>)>, Problem> {
    let mut z =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| Problem::Unreadable)?;
    if z.len() > MAX_ENTRIES {
        return Err(Problem::TooBig);
    }
    let mut out = Vec::new();
    for i in 0..z.len() {
        let Ok(mut e) = z.by_index(i) else { continue };
        let Ok(name) = e.name() else { continue };
        let path = name.replace('\\', "/");
        let path = path.trim_start_matches('/').to_string();
        if e.is_dir() || path.split('/').any(|p| p == "..") {
            continue;
        }
        let data = budget.read(&mut e)?;
        out.push((path, data));
    }
    Ok(out)
}

fn gunzip(b: &[u8], budget: &mut Budget) -> Result<Vec<u8>, Problem> {
    budget.read(&mut flate2::read::GzDecoder::new(b))
}

/// Reads a file (`name` is its file name, when known: a text file's name names its recipe).
pub fn read(bytes: &[u8], name: Option<&str>) -> Result<Got, Problem> {
    if bytes.len() as u64 > MAX_FILE {
        return Err(Problem::TooBig);
    }
    read_limited(bytes, name, MAX_UNPACKED)
}

/// [`read`] with another unpacking limit (tests use a small one).
pub(crate) fn read_limited(
    bytes: &[u8],
    name: Option<&str>,
    max_unpacked: u64,
) -> Result<Got, Problem> {
    read_with(bytes, name, &mut Budget { left: max_unpacked })
}

fn read_with(bytes: &[u8], name: Option<&str>, budget: &mut Budget) -> Result<Got, Problem> {
    if is_gzip(bytes) {
        let inner = gunzip(bytes, budget)?;
        return read_with(&inner, name.map(|n| n.trim_end_matches(".gz")), budget);
    }
    if !is_zip(bytes) {
        let t = String::from_utf8_lossy(bytes);
        let t = t.trim();
        if t.starts_with('{') || t.starts_with('[') {
            return json_recipes(t).map(Got::recipes).ok_or(Problem::Unreadable);
        }
        let lower = t.to_lowercase();
        if lower.contains("<html") || t.contains("application/ld+json") {
            return Ok(Got::recipes(schema::from_html(t, "")));
        }
        let hint = name.map(|n| n.rsplit_once('.').map_or(n, |(a, _)| a));
        return Ok(Got::recipes(text::parse(t, hint).into_iter().collect()));
    }
    let files = unzip(bytes, budget)?;
    let get = |p: &str| files.iter().find(|(k, _)| k == p).map(|(_, v)| v);
    if let Some(own) = get("plenty-recipes.json") {
        return own_export(&String::from_utf8_lossy(own), &files);
    }
    if files
        .iter()
        .any(|(k, _)| k.to_lowercase().ends_with(".paprikarecipe"))
    {
        let mut got = Got::default();
        for (k, v) in &files {
            if !k.to_lowercase().ends_with(".paprikarecipe") {
                continue;
            }
            if let Some(r) = paprika(v, budget, &mut got)? {
                got.recipes.push(r);
            }
        }
        return Ok(got);
    }
    if files
        .iter()
        .any(|(k, _)| k.to_lowercase().ends_with(".zip"))
    {
        let mut got = Got::default();
        for (k, inner) in &files {
            if !k.to_lowercase().ends_with(".zip") {
                continue;
            }
            let entries = match unzip(inner, budget) {
                Ok(e) => e,
                Err(Problem::TooBig) => return Err(Problem::TooBig),
                Err(_) => continue,
            };
            let Some(recipe_json) = entries
                .iter()
                .find(|(n, _)| n.to_lowercase().ends_with("recipe.json"))
                .and_then(|(_, b)| json::object(&String::from_utf8_lossy(b)))
            else {
                continue;
            };
            let image = entries
                .iter()
                .find(|(n, _)| n.rsplit('/').next().unwrap_or(n).starts_with("image"))
                .map(|(_, b)| b.clone());
            if let Some(r) = tandoor(&recipe_json, image, &mut got) {
                got.recipes.push(r);
            }
        }
        return Ok(got);
    }
    // Nextcloud Cookbook: a folder per recipe (recipe.json, schema.org, and full.jpg); Mealie:
    // recipes/<slug>/<slug>.json with its images
    let mut got = Got::default();
    for (path, b) in &files {
        if !path.to_lowercase().ends_with(".json") {
            continue;
        }
        let folder = path.rsplit_once('/').map_or("", |(f, _)| f);
        let Some(found) = json_recipes(&String::from_utf8_lossy(b)) else {
            continue;
        };
        for mut r in found {
            let pic = files.iter().find(|(p, _)| {
                let dir = p.rsplit_once('/').map_or("", |(f, _)| f);
                let file = p.rsplit('/').next().unwrap_or(p).to_lowercase();
                (dir == folder || dir == format!("{folder}/images"))
                    && (file.starts_with("full")
                        || file.starts_with("original")
                        || file.starts_with("min-original")
                        || file.ends_with(".jpg")
                        || file.ends_with(".webp")
                        || file.ends_with(".png"))
            });
            r.photo = match pic {
                Some((_, bytes)) => got.keep_photo(bytes.clone()),
                None if r.photo.starts_with(REMOTE) => String::new(),
                None => r.photo.clone(),
            };
            got.recipes.push(r);
        }
    }
    Ok(got)
}

fn own_export(text: &str, files: &[(String, Vec<u8>)]) -> Result<Got, Problem> {
    let o = json::object(text).ok_or(Problem::Unreadable)?;
    let mut got = Got::default();
    let mut seen: Vec<(String, String)> = Vec::new();
    let mut photo = |n: &str, got: &mut Got| -> String {
        if n.is_empty() {
            return String::new();
        }
        if let Some((_, k)) = seen.iter().find(|(name, _)| name == n) {
            return k.clone();
        }
        let path = format!("photos/{n}");
        let Some((_, b)) = files.iter().find(|(p, _)| *p == path) else {
            return String::new();
        };
        let key = got.keep_photo(b.clone());
        seen.push((n.to_string(), key.clone()));
        key
    };
    for r in json::objects(&o, "recipes") {
        let mut r = Recipe::from_json(r, 0);
        r.photo = photo(&r.photo.clone(), &mut got);
        r.pages = r
            .pages
            .clone()
            .iter()
            .map(|p| photo(p, &mut got))
            .filter(|p| !p.is_empty())
            .collect();
        got.recipes.push(r);
    }
    for b in json::objects(&o, crate::export::BIN_KEY)
        .into_iter()
        .take(10_000)
    {
        let mut b = crate::bin::Binned::from_json(b);
        b.recipe.photo = photo(&b.recipe.photo.clone(), &mut got);
        b.recipe.pages = b
            .recipe
            .pages
            .clone()
            .iter()
            .map(|p| photo(p, &mut got))
            .filter(|p| !p.is_empty())
            .collect();
        got.bin.push(b);
    }
    got.books = json::objects(&o, "books")
        .into_iter()
        .map(Book::from_json)
        .collect();
    got.plan = json::objects(&o, "plan")
        .into_iter()
        .map(PlanEntry::from_json)
        .collect();
    got.history = json::objects(&o, "history")
        .into_iter()
        .map(Cooked::from_json)
        .collect();
    got.shop = json::objects(&o, "shopping")
        .into_iter()
        .map(ShopItem::from_json)
        .filter(|i| !i.name.trim().is_empty())
        .collect();
    Ok(got)
}

/// Recipes in JSON: schema.org (one, a list, or a `@graph`), or Mealie's own JSON (one, or a list under
/// `recipes`). `None` when it isn't JSON.
pub fn json_recipes(text: &str) -> Option<Vec<Recipe>> {
    let v: Value = serde_json::from_str(text).ok()?;
    let objs: Vec<&Obj> = match &v {
        Value::Array(a) => a.iter().filter_map(Value::as_object).collect(),
        Value::Object(o) => vec![o],
        _ => Vec::new(),
    };
    let mut out = Vec::new();
    for o in objs {
        let is_schema = o.contains_key("recipeIngredient")
            || json::text(o, "@type").eq_ignore_ascii_case("Recipe")
            || o.contains_key("@graph");
        if is_schema {
            match schema::from_json(o, "") {
                Some(r) => out.push(r),
                None => {
                    let blocks = [v.clone()];
                    out.extend(
                        plenty_web::things_of_type(&blocks, "Recipe")
                            .into_iter()
                            .filter_map(|x| schema::from_json(x, "")),
                    );
                }
            }
        } else if o.contains_key("recipe_ingredient") || o.contains_key("recipeInstructions") {
            out.extend(mealie(o));
        } else if o.contains_key("recipes") {
            for r in json::objects(o, "recipes") {
                if let Some(x) = mealie(r).or_else(|| schema::from_json(r, "")) {
                    out.push(x);
                }
            }
        }
    }
    Some(out)
}

fn array<'a>(o: &'a Obj, keys: &[&str]) -> &'a [Value] {
    keys.iter()
        .find_map(|k| o.get(*k).and_then(Value::as_array))
        .map_or(&[], Vec::as_slice)
}

/// Mealie's recipe JSON (snake_case; ingredients with `note`, `display`, `quantity`, `unit`, `food`, `title`).
fn mealie(o: &Obj) -> Option<Recipe> {
    let name = json::text(o, "name");
    let mut lines = Vec::new();
    for x in array(o, &["recipe_ingredient", "recipeIngredient"]) {
        match x {
            Value::String(s) => lines.push(Ingredient::line(s)),
            Value::Object(i) => {
                let title = json::text(i, "title");
                let mut t = json::text(i, "display");
                if t.is_empty() {
                    let q = json::text(i, "quantity");
                    let q = if matches!(q.as_str(), "0" | "0.0" | "null") {
                        String::new()
                    } else {
                        q
                    };
                    let name_of = |k: &str| {
                        i.get(k)
                            .and_then(Value::as_object)
                            .map(|u| json::text(u, "name"))
                            .unwrap_or_default()
                    };
                    t = [q, name_of("unit"), name_of("food"), json::text(i, "note")]
                        .into_iter()
                        .filter(|s| !s.trim().is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                }
                if t.is_empty() {
                    t = json::text(i, "original_text");
                }
                if !title.trim().is_empty() {
                    lines.push(Ingredient::heading(&title));
                }
                if !t.trim().is_empty() {
                    lines.push(Ingredient::line(t.trim()));
                }
            }
            _ => {}
        }
    }
    let steps: Vec<String> = array(o, &["recipe_instructions", "recipeInstructions"])
        .iter()
        .filter_map(|x| match x {
            Value::String(s) => Some(s.clone()),
            Value::Object(s) => Some(json::text(s, "text")).filter(|t| !t.is_empty()),
            _ => None,
        })
        .collect();
    if name.is_empty() && lines.is_empty() {
        return None;
    }
    let mut tags: Vec<String> = Vec::new();
    for t in array(o, &["tags"]) {
        let w = match t {
            Value::Object(x) => json::text(x, "name"),
            Value::String(s) => s.clone(),
            _ => String::new(),
        };
        tags.push(w);
    }
    for c in array(o, &["recipe_category"]) {
        if let Value::Object(x) = c {
            tags.push(json::text(x, "name"));
        }
    }
    let mut kept: Vec<String> = Vec::new();
    for t in tags {
        if !t.trim().is_empty() && !kept.contains(&t) {
            kept.push(t);
        }
    }
    let or = |a: &str, b: &str| {
        let x = json::text(o, a);
        if x.is_empty() && !o.contains_key(a) {
            json::text(o, b)
        } else {
            x
        }
    };
    let prep_words = durations::words_minutes(&or("prep_time", "prepTime"));
    let notes: Vec<String> = json::objects(o, "notes")
        .into_iter()
        .map(|n| {
            [json::text(n, "title"), json::text(n, "text")]
                .into_iter()
                .filter(|s| !s.trim().is_empty())
                .collect::<Vec<_>>()
                .join(": ")
        })
        .collect();
    let serves = first_number(&or("recipe_yield", "recipeYield")).unwrap_or_else(|| {
        o.get("recipe_servings")
            .and_then(json::number_of)
            .map_or(0, |f| f.trunc() as i64)
    });
    Some(Recipe {
        name: if name.is_empty() {
            "Untitled recipe".to_string()
        } else {
            name
        },
        description: json::text(o, "description"),
        ingredients: lines,
        steps,
        prep_minutes: if prep_words > 0 {
            prep_words
        } else {
            durations::iso_minutes(&json::text(o, "prepTime"))
        },
        cook_minutes: durations::words_minutes(&or("perform_time", "cook_time")),
        total_minutes: durations::words_minutes(&json::text(o, "total_time")),
        serves,
        tags: kept,
        source_url: or("org_url", "orgURL"),
        notes: notes.join("\n"),
        ..Recipe::default()
    })
}

fn first_number(s: &str) -> Option<i64> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    s.get(start..)?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse::<i32>()
        .ok()
        .map(i64::from)
}

fn strip_step_number(s: &str) -> String {
    let t = s.trim();
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        if let Some(after) = t.get(digits..).and_then(|r| r.strip_prefix(['.', ')'])) {
            if after.starts_with(char::is_whitespace) {
                return after.trim_start().to_string();
            }
        }
    }
    t.to_string()
}

/// One Paprika recipe: gzipped JSON with the photo inside it.
fn paprika(gz: &[u8], budget: &mut Budget, got: &mut Got) -> Result<Option<Recipe>, Problem> {
    let raw = match gunzip(gz, budget) {
        Ok(r) => r,
        Err(Problem::TooBig) => return Err(Problem::TooBig),
        Err(_) => return Ok(None),
    };
    let Some(o) = json::object(&String::from_utf8_lossy(&raw)) else {
        return Ok(None);
    };
    let photo_data: String = json::text(&o, "photo_data")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let photo = if photo_data.is_empty() {
        String::new()
    } else {
        match base64::engine::general_purpose::STANDARD.decode(photo_data.as_bytes()) {
            Ok(b) => got.keep_photo(b),
            Err(_) => String::new(),
        }
    };
    let ingredients = json::text(&o, "ingredients")
        .split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            if l.ends_with(':') && ingredient::parse(l).amount.is_none() {
                Ingredient::heading(l.trim_end_matches(':'))
            } else {
                Ingredient::line(l)
            }
        })
        .collect();
    let steps = json::text(&o, "directions")
        .split('\n')
        .map(strip_step_number)
        .filter(|s| !s.is_empty())
        .collect();
    let name = json::text(&o, "name");
    Ok(Some(Recipe {
        name: if name.is_empty() {
            "Untitled recipe".to_string()
        } else {
            name
        },
        description: json::text(&o, "description"),
        ingredients,
        steps,
        notes: json::text(&o, "notes"),
        prep_minutes: durations::words_minutes(&json::text(&o, "prep_time")),
        cook_minutes: durations::words_minutes(&json::text(&o, "cook_time")),
        total_minutes: durations::words_minutes(&json::text(&o, "total_time")),
        serves: first_number(&json::text(&o, "servings")).unwrap_or(0),
        tags: json::strings(&o, "categories"),
        source_url: json::text(&o, "source_url"),
        source_name: json::text(&o, "source"),
        photo,
        favourite: json::flag(&o, "on_favorites"),
        ..Recipe::default()
    }))
}

/// One Tandoor recipe (`recipe.json`): its steps hold their ingredients.
fn tandoor(o: &Obj, image: Option<Vec<u8>>, got: &mut Got) -> Option<Recipe> {
    let steps = json::objects(o, "steps");
    let mut ings = Vec::new();
    let mut text = Vec::new();
    for s in &steps {
        let heading = json::text(s, "name");
        let si = json::objects(s, "ingredients");
        if !heading.trim().is_empty() && !si.is_empty() && steps.len() > 1 {
            ings.push(Ingredient::heading(&heading));
        }
        for x in si {
            let name_of = |k: &str| {
                x.get(k)
                    .and_then(Value::as_object)
                    .map(|u| json::text(u, "name"))
                    .unwrap_or_default()
            };
            if json::flag(x, "is_header") {
                let mut h = name_of("food");
                if h.is_empty() {
                    h = json::text(x, "note");
                }
                ings.push(Ingredient::heading(&h));
                continue;
            }
            let amount = x.get("amount").and_then(json::number_of).unwrap_or(0.0);
            let note = json::text(x, "note");
            let line = [
                if amount > 0.0 && !json::flag(x, "no_amount") {
                    ingredient::format(amount)
                } else {
                    String::new()
                },
                name_of("unit"),
                name_of("food"),
                if note.trim().is_empty() {
                    String::new()
                } else {
                    format!(", {note}")
                },
            ]
            .into_iter()
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .replace(" ,", ",");
            if !line.trim().is_empty() {
                ings.push(Ingredient::line(&line));
            }
        }
        for para in json::text(s, "instruction").split("\n\n") {
            let p = para.trim();
            if !p.is_empty() {
                text.push(p.to_string());
            }
        }
    }
    let name = json::text(o, "name");
    if name.is_empty() && ings.is_empty() {
        return None;
    }
    let tags = json::objects(o, "keywords")
        .into_iter()
        .map(|k| json::text(k, "name"))
        .collect();
    Some(Recipe {
        name: if name.is_empty() {
            "Untitled recipe".to_string()
        } else {
            name
        },
        description: json::text(o, "description"),
        ingredients: ings,
        steps: text,
        prep_minutes: json::int(o, "working_time"),
        cook_minutes: json::int(o, "waiting_time"),
        serves: json::int(o, "servings"),
        tags,
        source_url: json::text(o, "source_url"),
        photo: image.map(|b| got.keep_photo(b)).unwrap_or_default(),
        ..Recipe::default()
    })
}

/// What's brought in made the person's own (0.20.4's import): a fresh id for each recipe (so the same file twice
/// keeps both), private, on their account, and not anyone else's; books just theirs (a book's sharing names people
/// on one server); the history and meals pointed at the fresh ids (a meal whose recipe wasn't in the file keeps its
/// words, or is left out when it has none). `new_id` makes each fresh id; `now` is when.
pub fn fresh(mut got: Got, mut new_id: impl FnMut() -> String, now: i64) -> Got {
    let mut ids: Vec<(String, String)> = Vec::new();
    for r in &mut got.recipes {
        let id = new_id();
        ids.push((r.id.clone(), id.clone()));
        r.id = id;
        r.remote.clear();
        r.rev = 0;
        r.dirty = false;
        r.owner.clear();
        r.view_only = false;
        r.share = "private".into();
        r.place = crate::recipe::place::ACCOUNT.into();
        if r.created == 0 {
            r.created = now;
        }
        r.modified = now;
    }
    let map = |old: &str| {
        ids.iter()
            .find(|(o, _)| o == old && !old.is_empty())
            .map(|(_, n)| n.clone())
    };
    for b in &mut got.books {
        b.share = "private".into();
    }
    got.history = got
        .history
        .iter()
        .filter_map(|h| {
            map(&h.recipe_id).map(|rid| Cooked {
                id: new_id(),
                recipe_id: rid,
                ..h.clone()
            })
        })
        .collect();
    got.plan = got
        .plan
        .iter()
        .filter_map(|e| {
            let rid = map(&e.recipe_id).unwrap_or_default();
            if rid.is_empty() && e.text.trim().is_empty() {
                return None;
            }
            let mut m = e.clone();
            m.id = new_id();
            m.recipe_id = rid;
            m.from.clear();
            m.remote.clear();
            m.rev = 0;
            m.dirty = false;
            Some(m)
        })
        .collect();
    got
}

#[cfg(test)]
mod tests;
