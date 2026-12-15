use super::*;
use std::io::Write;

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (n, b) in entries {
        z.start_file(*n, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn gz(b: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(b).unwrap();
    e.finish().unwrap()
}

#[test]
fn plain_text_html_and_json() {
    let got = read(
        include_bytes!("../../testdata/plain.txt"),
        Some("toast.txt"),
    )
    .unwrap();
    assert_eq!(got.recipes[0].name, "Toast");
    assert_eq!(got.recipes[0].serves, 2);
    let got = read(
        b"1 cup flour\n1 egg\nMix them and bake for twenty minutes until golden.",
        Some("pancakes.txt"),
    )
    .unwrap();
    assert_eq!(got.recipes[0].name, "pancakes");
    let page = read(include_bytes!("../../testdata/page-jsonld.html"), None).unwrap();
    assert_eq!(page.recipes[0].name, "Pavlova");
    let list = read(include_bytes!("../../testdata/schema-list.json"), None).unwrap();
    assert_eq!(
        list.recipes
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>(),
        ["One", "Two"]
    );
    let graph = read(
        br#"{"@graph":[{"@type":"Recipe","name":"G","recipeIngredient":["1 egg"]}]}"#,
        None,
    )
    .unwrap();
    assert_eq!(graph.recipes[0].name, "G");
    assert_eq!(read(b"{ not json", None), Err(Problem::Unreadable));
}

#[test]
fn mealie() {
    let got = read(include_bytes!("../../testdata/mealie.json"), None).unwrap();
    let r = &got.recipes[0];
    assert_eq!(r.name, "Mealie lasagne");
    assert_eq!(r.serves, 6);
    assert_eq!((r.prep_minutes, r.cook_minutes), (20, 60));
    assert_eq!(r.ingredients[0], Ingredient::heading("Sauce"));
    assert_eq!(r.ingredients[1].text, "500 g beef mince");
    assert_eq!(r.ingredients[2].text, "1 jar passata");
    assert_eq!(r.ingredients[3].text, "salt to taste");
    assert_eq!(r.steps.len(), 2);
    assert_eq!(r.tags, ["Dinner", "Italian"]);
    assert_eq!(r.notes, "Tip: Rest before cutting");
    assert_eq!(r.source_url, "https://example.com/lasagne");
    // Mealie's zip: recipes/<slug>/<slug>.json with images/original.webp
    let z = zip_of(&[
        (
            "recipes/lasagne/lasagne.json",
            include_bytes!("../../testdata/mealie.json"),
        ),
        ("recipes/lasagne/images/original.webp", b"RIFFpic"),
    ]);
    let got = read(&z, Some("mealie.zip")).unwrap();
    assert_eq!(got.recipes.len(), 1);
    assert_eq!(
        got.photo(&got.recipes[0].photo),
        Some(b"RIFFpic".as_slice())
    );
}

#[test]
fn nextcloud_cookbook() {
    let z = zip_of(&[
        ("Soup/recipe.json", br#"{"@type":"Recipe","name":"Soup","recipeIngredient":["1 onion"],"image":"https://x/a.jpg"}"#),
        ("Soup/full.jpg", b"\xff\xd8jpeg"),
        ("Bread/recipe.json", br#"{"@type":"Recipe","name":"Bread","recipeIngredient":["1 kg flour"],"image":"https://x/b.jpg"}"#),
    ]);
    let got = read(&z, None).unwrap();
    assert_eq!(got.recipes.len(), 2);
    let soup = got.recipes.iter().find(|r| r.name == "Soup").unwrap();
    assert_eq!(got.photo(&soup.photo), Some(b"\xff\xd8jpeg".as_slice()));
    // no picture in its folder: a web photo isn't fetched for an import
    let bread = got.recipes.iter().find(|r| r.name == "Bread").unwrap();
    assert_eq!(bread.photo, "");
}

#[test]
fn paprika() {
    let one = gz(br#"{"name":"Paprika pie","ingredients":"Pastry:\n1 sheet pastry\n\n2 apples","directions":"1. Line the tin.\n2. Bake.","servings":"Serves 6","prep_time":"15 min","categories":["Dessert"],"on_favorites":true,"source":"Nan","photo_data":"/9j/AAAA"}"#);
    let z = zip_of(&[
        ("Paprika pie.paprikarecipe", &one),
        ("Broken.paprikarecipe", b"not gzip"),
    ]);
    let got = read(&z, Some("export.paprikarecipes")).unwrap();
    assert_eq!(got.recipes.len(), 1);
    let r = &got.recipes[0];
    assert_eq!(r.ingredients[0], Ingredient::heading("Pastry"));
    assert_eq!(r.ingredients.len(), 3);
    assert_eq!(r.steps, ["Line the tin.", "Bake."]);
    assert_eq!((r.serves, r.prep_minutes), (6, 15));
    assert!(r.favourite);
    assert_eq!(r.source_name, "Nan");
    assert_eq!(
        got.photo(&r.photo),
        Some([0xffu8, 0xd8, 0xff, 0x00, 0x00, 0x00].as_slice())
    );
}

#[test]
fn tandoor() {
    let recipe = br#"{"name":"Tandoor curry","servings":4,"working_time":15,"waiting_time":40,"keywords":[{"name":"Curry"}],
      "steps":[{"name":"Paste","instruction":"Blend.","ingredients":[{"amount":2,"unit":{"name":"tbsp"},"food":{"name":"curry paste"},"note":"mild"}]},
               {"name":"Cook","instruction":"Simmer.\n\nServe.","ingredients":[{"is_header":true,"food":{"name":"Rice"}},{"amount":0.5,"no_amount":false,"unit":{"name":"cup"},"food":{"name":"rice"},"note":""}]}]}"#;
    let inner = zip_of(&[("recipe.json", recipe), ("image.jpg", b"img")]);
    let z = zip_of(&[("curry.zip", &inner), ("bad.zip", b"PKnot really")]);
    let got = read(&z, None).unwrap();
    let r = &got.recipes[0];
    assert_eq!(r.ingredients[0], Ingredient::heading("Paste"));
    assert_eq!(r.ingredients[1].text, "2 tbsp curry paste, mild");
    assert_eq!(r.ingredients[3], Ingredient::heading("Rice"));
    assert_eq!(r.ingredients[4].text, "½ cup rice");
    assert_eq!(r.steps, ["Blend.", "Simmer.", "Serve."]);
    assert_eq!((r.serves, r.prep_minutes, r.cook_minutes), (4, 15, 40));
    assert_eq!(got.photo(&r.photo), Some(b"img".as_slice()));
}

#[test]
fn limits() {
    // a zip bomb: one entry that unpacks to more than everything allowed
    const LIMIT: u64 = 1024 * 1024;
    let big = vec![0u8; (LIMIT + 10) as usize];
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    z.start_file(
        "plenty-recipes.json",
        zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated),
    )
    .unwrap();
    z.write_all(&big).unwrap();
    let bomb = z.finish().unwrap().into_inner();
    drop(big);
    assert!(bomb.len() < 64 * 1024);
    assert_eq!(read_limited(&bomb, None, LIMIT), Err(Problem::TooBig));
    // a gzip bomb too, and nested zips count together
    let g = gz(&vec![b'a'; (LIMIT + 10) as usize]);
    assert_eq!(read_limited(&g, None, LIMIT), Err(Problem::TooBig));
    let half = vec![b'{'; (LIMIT / 2 + 10) as usize];
    let inner = zip_of(&[("recipe.json", &half)]);
    let nested = zip_of(&[("a.zip", &inner), ("b.zip", &inner)]);
    assert_eq!(read_limited(&nested, None, LIMIT), Err(Problem::TooBig));
    // the file itself
    assert_eq!(MAX_FILE, 200 * 1024 * 1024, "the file limit");
    // entries trying to climb out are skipped
    let z = zip_of(&[(
        "../evil/recipe.json",
        br#"{"@type":"Recipe","name":"Evil","recipeIngredient":["x"]}"#,
    )]);
    assert!(read(&z, None).unwrap().recipes.is_empty());
    assert_eq!(
        Problem::TooBig.words(),
        "That file is too big to bring in (200 MB at most)."
    );
}
