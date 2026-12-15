//! Getting a recipe from a link (handover §5.8, §8; 0.20.4's `Readers`): only the link the person gives is fetched,
//! straight from that website, as a phone's browser asks for it (0.20.4's User-Agent), the page at most 6 MB, its
//! photo at most 12 MB, at most five redirects, each checked before it's followed (Plenty Core's
//! `plenty_web::next_hop`): never on to the phone itself or the person's own network, and plain http becomes https.
//! A link that is itself on their own network (a home Mealie) is fetched only after they confirm it, and then plain
//! http only to that one host. The page is read by the engine (schema.org JSON-LD, then microdata); the photo is the
//! recipe's, else the page's `og:image`.

use std::net::IpAddr;

use recipes::recipe::{Recipe, REMOTE};

/// The biggest page taken.
pub const MAX_PAGE: u64 = 6 * 1024 * 1024;
/// The biggest photo taken.
pub const MAX_PHOTO: u64 = 12 * 1024 * 1024;
/// The most redirects followed.
pub const MAX_HOPS: usize = 5;
/// How a phone's browser names itself (0.20.4's).
pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Mobile Safari/537.36";

/// One hop's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hop {
    /// Sent on somewhere else (the `Location`, as given).
    Redirect(String),
    /// The answer and its content type.
    Page(Vec<u8>, String),
}

/// The network, as getting a recipe needs it (Plenty Core's `fetch_hop` and the system's look-up on the phone).
pub trait Net {
    /// Fetches one address, never following a redirect. `plain_host`: the one host plain http may reach.
    fn hop(
        &self,
        url: &str,
        max_bytes: u64,
        accept: &str,
        plain_host: Option<&str>,
    ) -> Result<Hop, String>;
    /// Looks a host up.
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>>;
}

/// Why a recipe couldn't be got, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failed {
    /// "That isn't a web link."
    NotWeb,
    /// The link is on the person's own network: ask first ("That link is on your own network. Check it, then tap
    /// Get recipe.").
    AskFirst(String),
    /// "Couldn't get that recipe" (the page couldn't be fetched).
    Fetch,
    /// "That page doesn't have a recipe in it that the app can read."
    NoRecipe,
}

impl Failed {
    /// The title and the line under it.
    pub fn words(&self) -> (String, String) {
        match self {
            Failed::NotWeb => (crate::w("rc_link_not_web"), String::new()),
            Failed::AskFirst(_) => (crate::w("rc_link_check_first"), String::new()),
            Failed::Fetch => (crate::w("rc_link_failed"), crate::w("rc_link_failed_body")),
            Failed::NoRecipe => (crate::w("rc_link_no_recipe"), String::new()),
        }
    }
}

/// A link tidied: the first web address in what was pasted or shared (a share often has words around it).
pub fn link_in(text: &str) -> Option<String> {
    plenty_web::find_url(text).or_else(|| {
        let t = text.trim();
        (t.starts_with("http://") || t.starts_with("https://")).then(|| t.to_string())
    })
}

/// Fetches `url`, checking every hop; `confirmed`: the own-network host the person confirmed.
fn fetch(
    net: &dyn Net,
    url: &str,
    max: u64,
    accept: &str,
    confirmed: Option<&str>,
) -> Result<(Vec<u8>, String, String), Failed> {
    let resolve = |h: &str| net.resolve(h);
    let mut address = url.to_string();
    for _ in 0..=MAX_HOPS {
        let next = plenty_web::next_hop(&address, confirmed, &resolve).map_err(|p| match p {
            plenty_web::HopProblem::NotWeb => Failed::NotWeb,
            plenty_web::HopProblem::OwnNetwork => Failed::Fetch,
        })?;
        match net
            .hop(&next, max, accept, confirmed)
            .map_err(|_| Failed::Fetch)?
        {
            Hop::Redirect(to) => address = plenty_web::resolve(&next, &to),
            Hop::Page(body, kind) => return Ok((body, kind, next)),
        }
    }
    Err(Failed::Fetch)
}

/// What came from a link: the recipe (its photo still to be kept) and the photo's bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Got {
    /// The recipe read from the page (no id yet).
    pub recipe: Recipe,
    /// Its photo, when the page had one that could be fetched.
    pub photo: Option<Vec<u8>>,
}

/// Gets the recipe a link points to. `confirmed`: true once the person confirmed a link on their own network.
/// Runs the network: never on the screen's thread.
pub fn get(net: &dyn Net, link: &str, confirmed: bool) -> Result<Got, Failed> {
    let Some(url) = link_in(link) else {
        return Err(Failed::NotWeb);
    };
    let host = plenty_web::host_of(&url);
    let resolve = |h: &str| net.resolve(h);
    let local = !plenty_web::is_public(&url, &resolve);
    if local && !confirmed {
        if host.is_empty() {
            return Err(Failed::NotWeb);
        }
        return Err(Failed::AskFirst(host));
    }
    let confirmed_host = local.then_some(host.as_str());
    let (body, kind, at) = fetch(
        net,
        &url,
        MAX_PAGE,
        "text/html,application/xhtml+xml",
        confirmed_host,
    )?;
    let html = plenty_web::page_text(&body, &kind);
    let mut found = recipes::schema::from_html(&html, &at);
    if found.is_empty() {
        return Err(Failed::NoRecipe);
    }
    let mut recipe = found.remove(0);
    if recipe.source_url.is_empty() {
        recipe.source_url = url.clone();
    }
    let picture = recipe
        .photo
        .strip_prefix(REMOTE)
        .map(str::to_string)
        .or_else(|| recipes::schema::og_image(&html).map(|i| plenty_web::resolve(&at, &i)));
    recipe.photo.clear();
    // the photo only ever from out on the internet (or the same confirmed host)
    let photo = picture.and_then(|p| {
        fetch(net, &p, MAX_PHOTO, "image/*", confirmed_host)
            .ok()
            .map(|(b, _, _)| b)
            .filter(|b| !b.is_empty())
    });
    Ok(Got { recipe, photo })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeNet {
        asked: RefCell<Vec<String>>,
    }

    const PAGE: &str = r#"<html><head><meta property="og:image" content="/pav.jpg">
        <script type="application/ld+json">{"@context":"https://schema.org","@type":"Recipe","name":"Pavlova",
        "recipeIngredient":["4 egg whites","1 cup caster sugar"],"recipeInstructions":"Whisk. Bake for 1 hour.",
        "recipeYield":"8"}</script></head></html>"#;

    impl Net for FakeNet {
        fn hop(&self, url: &str, _m: u64, _a: &str, _p: Option<&str>) -> Result<Hop, String> {
            self.asked.borrow_mut().push(url.to_string());
            Ok(match url {
                "https://example.com/pav" => Hop::Redirect("/recipes/pav".into()),
                "https://example.com/recipes/pav" => {
                    Hop::Page(PAGE.as_bytes().to_vec(), "text/html".into())
                }
                "https://example.com/pav.jpg" => Hop::Page(vec![1, 2, 3], "image/jpeg".into()),
                "https://example.com/evil" => Hop::Redirect("http://192.168.1.1/admin".into()),
                _ => return Err("no".into()),
            })
        }
        fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
            let ip = if host.ends_with(".lan") {
                "192.168.1.20"
            } else {
                "93.184.216.34"
            };
            Some(vec![ip.parse().ok()?])
        }
    }

    #[test]
    fn a_link_its_redirect_and_its_photo() {
        let net = FakeNet {
            asked: RefCell::new(Vec::new()),
        };
        let got = get(&net, "Look at this: http://example.com/pav !", false).unwrap();
        assert_eq!(got.recipe.name, "Pavlova");
        assert_eq!(got.recipe.ingredients.len(), 2);
        assert_eq!(got.photo, Some(vec![1, 2, 3]));
        // plain http became https before anything was asked
        assert!(net.asked.borrow().iter().all(|a| a.starts_with("https://")));
        // a page out on the internet can't send the app into the home network
        assert_eq!(
            get(&net, "https://example.com/evil", false).unwrap_err(),
            Failed::Fetch
        );
        assert!(!net.asked.borrow().iter().any(|a| a.contains("192.168")));
        // a link on the person's own network asks first
        assert_eq!(
            get(&net, "http://mealie.lan:9000/r/1", false).unwrap_err(),
            Failed::AskFirst("mealie.lan".into())
        );
        assert_eq!(get(&net, "not a link", false).unwrap_err(), Failed::NotWeb);
    }
}
