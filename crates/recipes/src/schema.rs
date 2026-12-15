//! Recipes in the schema.org "Recipe" format (0.20.4's `SchemaRecipe`): what almost every recipe website puts in its
//! pages for search engines (JSON-LD), what older pages mark up as microdata, and what Nextcloud Cookbook and Mealie
//! save. The page itself is read by Plenty Core's `plenty-web`; the format's fields are facts read here.

use serde_json::{json, Map, Value};

use crate::durations;
use crate::ingredient;
use crate::json::{self, Obj};
use crate::recipe::{nutrition, Ingredient, Recipe, REMOTE};

/// Text with HTML tags and entities taken out (`<br>` as a line break).
pub fn plain(s: &str) -> String {
    plenty_web::plain(s)
}

/// Every schema.org Recipe in a web page, most complete first; microdata when the page has no JSON-LD recipe.
pub fn from_html(html: &str, page_url: &str) -> Vec<Recipe> {
    let page = plenty_web::Page::parse(html);
    let blocks = page.json_ld();
    let mut out: Vec<Recipe> = plenty_web::things_of_type(&blocks, "Recipe")
        .into_iter()
        .filter_map(|o| from_json(o, page_url))
        .collect();
    if out.is_empty() {
        if let Some(mut r) = microdata(&page) {
            r.source_url = page_url.to_string();
            out.push(r);
        }
    }
    out.sort_by_key(|r| std::cmp::Reverse(r.ingredients.len() + r.steps.len()));
    out
}

/// The picture a page offers (its `og:image`), for a recipe without one.
pub fn og_image(html: &str) -> Option<String> {
    plenty_web::Page::parse(html).meta("og:image")
}

fn strings(v: Option<&Value>) -> Vec<String> {
    match v {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(a)) => a.iter().flat_map(|x| strings(Some(x))).collect(),
        Some(Value::Object(o)) => {
            let t = json::text(o, "text");
            let t = if t.is_empty() {
                json::text(o, "name")
            } else {
                t
            };
            if t.is_empty() {
                Vec::new()
            } else {
                vec![t]
            }
        }
        Some(other) => vec![other.to_string()],
    }
}

fn strip_number(s: &str) -> String {
    let t = s.trim();
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        let rest = t.get(digits..).unwrap_or("");
        if let Some(after) = rest.strip_prefix(['.', ')']) {
            if after.starts_with(char::is_whitespace) {
                return after.trim_start().to_string();
            }
        }
    }
    t.to_string()
}

/// `recipeInstructions`: text, a list of texts, `HowToStep`s, or `HowToSection`s holding steps (the section's name
/// becomes a "Name:" line before its steps).
fn steps(v: Option<&Value>) -> Vec<String> {
    match v {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(s)) => plain(s)
            .split('\n')
            .map(strip_number)
            .filter(|s| !s.is_empty())
            .collect(),
        Some(Value::Array(a)) => a.iter().flat_map(|x| steps(Some(x))).collect(),
        Some(Value::Object(o)) => {
            if json::text(o, "@type").eq_ignore_ascii_case("HowToSection") {
                let name = plain(&json::text(o, "name"));
                let inner = steps(o.get("itemListElement"));
                if !name.is_empty() && !inner.is_empty() {
                    let mut out = vec![format!("{name}:")];
                    out.extend(inner);
                    out
                } else {
                    inner
                }
            } else {
                let t = json::text(o, "text");
                let t = plain(if t.is_empty() {
                    o.get("name").and_then(Value::as_str).unwrap_or("")
                } else {
                    &t
                });
                if t.is_empty() {
                    Vec::new()
                } else {
                    vec![t]
                }
            }
        }
        _ => Vec::new(),
    }
}

fn image(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Array(a) => a.iter().find_map(|x| image(Some(x))),
        Value::Object(o) => {
            let u = json::text(o, "url");
            let u = if u.is_empty() {
                json::text(o, "contentUrl")
            } else {
                u
            };
            (!u.is_empty()).then_some(u)
        }
        _ => None,
    }
}

fn first_number(s: &str) -> Option<i64> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    let digits: String = s
        .get(start..)?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse::<i32>().ok().map(i64::from)
}

/// `recipeYield`: the number of people, and the words when it isn't people ("24 biscuits").
fn yield_of(v: Option<&Value>) -> (i64, String) {
    let all = strings(v);
    let n = all.iter().find_map(|s| first_number(s)).unwrap_or(0);
    let words = all
        .iter()
        .find(|s| s.chars().any(char::is_alphabetic))
        .cloned()
        .unwrap_or_default();
    let lower = words.to_lowercase();
    let people = words.is_empty()
        || ["serv", "people", "person", "portion"]
            .iter()
            .any(|w| lower.contains(w));
    (n, if people { String::new() } else { words })
}

/// One schema.org Recipe object as a recipe; `None` when it has no name, ingredients or steps. Its photo is the
/// page's address marked [`REMOTE`] until it's fetched.
pub fn from_json(o: &Obj, page_url: &str) -> Option<Recipe> {
    let name = plain(&json::text(o, "name"));
    let ingredients: Vec<String> =
        strings(o.get("recipeIngredient").or_else(|| o.get("ingredients")))
            .iter()
            .map(|s| plain(s))
            .filter(|s| !s.is_empty())
            .collect();
    let steps = steps(o.get("recipeInstructions"));
    if name.is_empty() && ingredients.is_empty() && steps.is_empty() {
        return None;
    }
    let (serves, yield_text) = yield_of(o.get("recipeYield"));
    let mut tags: Vec<String> = Vec::new();
    let keywords: Vec<String> = strings(o.get("keywords"))
        .iter()
        .flat_map(|k| k.split(',').map(str::to_string).collect::<Vec<_>>())
        .collect();
    for t in strings(o.get("recipeCategory"))
        .into_iter()
        .chain(strings(o.get("recipeCuisine")))
        .chain(keywords)
    {
        let t = plain(&t).trim().to_string();
        if !t.is_empty()
            && t.chars().count() < 30
            && !tags.iter().any(|x| x.to_lowercase() == t.to_lowercase())
        {
            tags.push(t);
        }
    }
    tags.truncate(12);
    let author = match o.get("author") {
        Some(Value::Object(a)) => json::text(a, "name"),
        Some(Value::Array(a)) => a
            .first()
            .and_then(Value::as_object)
            .map(|x| json::text(x, "name"))
            .unwrap_or_default(),
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    let site = page_url
        .split_once("://")
        .map_or(page_url, |(_, r)| r)
        .split('/')
        .next()
        .unwrap_or("");
    let site = site.strip_prefix("www.").unwrap_or(site);
    let source_name = [site.to_string(), plain(&author)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let prep = json::text(o, "prepTime");
    let cook = json::text(o, "cookTime");
    Some(Recipe {
        name: if name.is_empty() {
            "Untitled recipe".to_string()
        } else {
            name
        },
        description: plain(&json::text(o, "description"))
            .chars()
            .take(600)
            .collect(),
        ingredients: ingredients
            .iter()
            .map(|l| {
                if l.ends_with(':') && ingredient::parse(l).amount.is_none() {
                    Ingredient::heading(l.trim_end_matches(':'))
                } else {
                    Ingredient::line(l)
                }
            })
            .collect(),
        steps: steps
            .into_iter()
            .filter(|s| !s.ends_with(':') || s.chars().count() > 40)
            .collect(),
        prep_minutes: durations::iso_minutes(&prep),
        cook_minutes: durations::iso_minutes(&cook),
        total_minutes: if prep.is_empty() && cook.is_empty() {
            durations::iso_minutes(&json::text(o, "totalTime"))
        } else {
            0
        },
        serves,
        yield_text,
        tags,
        source_url: if page_url.is_empty() {
            json::text(o, "url")
        } else {
            page_url.to_string()
        },
        source_name,
        photo: image(o.get("image"))
            .map(|i| format!("{REMOTE}{}", resolve(page_url, &i)))
            .unwrap_or_default(),
        nutrition: nutrition_of(o.get("nutrition")),
        ..Recipe::default()
    })
}

/// schema.org `NutritionInformation` (per serve, as most sites give it): what's there, tidied ("320 calories" →
/// "320 kcal"), any markup dropped.
pub fn nutrition_of(v: Option<&Value>) -> Vec<(String, String)> {
    let n = match v {
        Some(Value::Object(o)) => o,
        Some(Value::Array(a)) => match a.first().and_then(Value::as_object) {
            Some(o) => o,
            None => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    nutrition::KEYS
        .iter()
        .filter_map(|key| {
            let field = nutrition::schema(key)?;
            let raw = plain(&json::text(n, field).replace("&nbsp;", " "));
            if raw.trim().is_empty() || raw == "null" {
                return None;
            }
            let t = nutrition::tidy(key, &raw);
            (!t.is_empty()).then(|| ((*key).to_string(), t))
        })
        .collect()
}

/// An address made whole against the page it came from (as it is when there's no page).
pub fn resolve(base: &str, href: &str) -> String {
    if base.is_empty() {
        return href.to_string();
    }
    let r = plenty_web::resolve(base, href);
    if r.is_empty() {
        href.to_string()
    } else {
        r
    }
}

/// Older pages mark recipes up in the HTML itself (`itemprop="recipeIngredient"`).
fn microdata(page: &plenty_web::Page) -> Option<Recipe> {
    let mut ings = page.microdata("recipeIngredient");
    if ings.is_empty() {
        ings = page.microdata("ingredients");
    }
    if ings.is_empty() {
        return None;
    }
    let steps: Vec<String> = page
        .microdata("recipeInstructions")
        .iter()
        .flat_map(|s| {
            s.split('\n')
                .map(|x| x.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|s| !s.is_empty())
        .collect();
    let name = page
        .microdata("name")
        .into_iter()
        .next()
        .unwrap_or_else(|| page.title());
    Some(Recipe {
        name: if name.is_empty() {
            "Untitled recipe".to_string()
        } else {
            name
        },
        ingredients: ings.iter().map(|i| Ingredient::line(i)).collect(),
        steps,
        ..Recipe::default()
    })
}

/// A recipe in schema.org form, for the exports other recipe apps read (Nextcloud Cookbook, Mealie).
pub fn to_json(r: &Recipe) -> Obj {
    let mut o = Map::new();
    o.insert("@context".into(), json!("https://schema.org"));
    o.insert("@type".into(), json!("Recipe"));
    o.insert("name".into(), json!(r.name));
    if !r.description.is_empty() {
        o.insert("description".into(), json!(r.description));
    }
    o.insert(
        "recipeIngredient".into(),
        Value::Array(
            r.ingredients
                .iter()
                .map(|i| {
                    Value::String(if i.heading {
                        format!("{}:", i.text)
                    } else {
                        i.text.clone()
                    })
                })
                .collect(),
        ),
    );
    o.insert(
        "recipeInstructions".into(),
        Value::Array(
            r.steps
                .iter()
                .map(|s| json!({"@type": "HowToStep", "text": s}))
                .collect(),
        ),
    );
    if r.prep_minutes > 0 {
        o.insert("prepTime".into(), json!(format!("PT{}M", r.prep_minutes)));
    }
    if r.cook_minutes > 0 {
        o.insert("cookTime".into(), json!(format!("PT{}M", r.cook_minutes)));
    }
    if r.minutes() > 0 {
        o.insert("totalTime".into(), json!(format!("PT{}M", r.minutes())));
    }
    if r.serves > 0 {
        o.insert("recipeYield".into(), json!(r.serves.to_string()));
    }
    if !r.tags.is_empty() {
        o.insert("keywords".into(), json!(r.tags.join(",")));
    }
    if !r.source_url.is_empty() {
        o.insert("url".into(), json!(r.source_url));
    }
    if !r.nutrition.is_empty() {
        let mut n = Map::new();
        n.insert("@type".into(), json!("NutritionInformation"));
        for (k, v) in &r.nutrition {
            if let Some(f) = nutrition::schema(k) {
                n.insert(f.into(), json!(v));
            }
        }
        o.insert("nutrition".into(), Value::Object(n));
    }
    o
}

#[cfg(test)]
mod tests;
