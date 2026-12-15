//! Plenty Recipes' OCR compare (CI only).
//!
//! - `read <models> <picture>...`: reads each picture with Plenty Core's text reader in both layouts, writing
//!   `<picture>.ocrs-blocks.txt` (what Recipes uses: columns read one after the other) and `<picture>.ocrs-rows.txt`,
//!   and the time each took.
//! - `score <folder> <reader>...`: for every `<page>.truth.txt` in the folder, scores each reader's
//!   `<page>.<reader>.txt`: the true words found, the fractions found, and the recipes and ingredient lines Recipes'
//!   own splitter finds in it. Prints a Markdown table.

use std::collections::HashMap;
use std::path::Path;

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || ",.;:()".contains(c))
        .map(|w| w.trim().to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

const FRACTIONS: [&str; 12] = [
    "½", "⅓", "¼", "¾", "⅔", "⅛", "1/2", "1/3", "1/4", "3/4", "2/3", "1/8",
];

fn fraction_of(f: &str) -> &str {
    match f {
        "1/2" => "½",
        "1/3" => "⅓",
        "1/4" => "¼",
        "3/4" => "¾",
        "2/3" => "⅔",
        "1/8" => "⅛",
        o => o,
    }
}

fn fractions(text: &str) -> HashMap<String, usize> {
    let mut out = HashMap::new();
    for f in FRACTIONS {
        let n = text.matches(f).count();
        if n > 0 {
            *out.entry(fraction_of(f).to_string()).or_insert(0) += n;
        }
    }
    out
}

fn read(models: &str, pictures: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let reader = plenty_ocr::TextReader::from_folder(Path::new(models))?;
    for path in pictures {
        let img = image::open(path)?.to_rgba8();
        for (layout, name) in [
            (plenty_ocr::Layout::Blocks, "ocrs-blocks"),
            (plenty_ocr::Layout::Rows, "ocrs-rows"),
        ] {
            let started = std::time::Instant::now();
            let text = reader.read_rgba(img.as_raw(), img.width(), img.height(), layout)?;
            std::fs::write(
                format!("{}.{name}.txt", path.trim_end_matches(".png")),
                text,
            )?;
            eprintln!("{path} {name}: {} ms", started.elapsed().as_millis());
        }
    }
    Ok(())
}

fn score(dir: &str, readers: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut pages: Vec<String> = std::fs::read_dir(dir)?
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter_map(|n| n.strip_suffix(".truth.txt").map(str::to_string))
        .collect();
    pages.sort();
    println!(
        "| Page | Reader | True words found | Fractions found | Recipes found | Ingredient lines |"
    );
    println!("|---|---|---|---|---|---|");
    let mut totals: HashMap<String, (usize, usize, usize, usize)> = HashMap::new();
    for p in &pages {
        let truth = std::fs::read_to_string(Path::new(dir).join(format!("{p}.truth.txt")))?;
        let want = words(&truth);
        let want_f = fractions(&truth);
        let want_split = recipes::text::split(&[truth.clone()]);
        let want_lines: usize = want_split
            .iter()
            .map(|(r, _)| r.ingredients.iter().filter(|i| !i.heading).count())
            .sum();
        for r in readers {
            let got = std::fs::read_to_string(Path::new(dir).join(format!("{p}.{r}.txt")))
                .unwrap_or_default();
            let mut have: HashMap<String, usize> = HashMap::new();
            for w in words(&got) {
                *have.entry(w).or_insert(0) += 1;
            }
            let mut found = 0;
            for w in &want {
                if let Some(n) = have.get_mut(w) {
                    if *n > 0 {
                        *n -= 1;
                        found += 1;
                    }
                }
            }
            let got_f = fractions(&got);
            let f_found: usize = want_f
                .iter()
                .map(|(k, n)| (*n).min(got_f.get(k).copied().unwrap_or(0)))
                .sum();
            let f_want: usize = want_f.values().sum();
            let split = recipes::text::split(&[got.clone()]);
            let lines: usize = split
                .iter()
                .map(|(r, _)| r.ingredients.iter().filter(|i| !i.heading).count())
                .sum();
            println!(
                "| {p} | {r} | {found} of {} ({}%) | {f_found} of {f_want} | {} of {} | {lines} of {want_lines} |",
                want.len(),
                found * 100 / want.len().max(1),
                split.len(),
                want_split.len()
            );
            let t = totals.entry(r.clone()).or_insert((0, 0, 0, 0));
            t.0 += found;
            t.1 += want.len();
            t.2 += f_found;
            t.3 += f_want;
        }
    }
    println!();
    println!("| Reader | All true words found | All fractions found |");
    println!("|---|---|---|");
    for r in readers {
        let t = totals.get(r).copied().unwrap_or_default();
        println!(
            "| {r} | {} of {} ({}%) | {} of {} |",
            t.0,
            t.1,
            t.0 * 100 / t.1.max(1),
            t.2,
            t.3
        );
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((cmd, rest)) if cmd == "read" => {
            let (models, pictures) = rest.split_first().ok_or("the models folder")?;
            read(models, pictures)
        }
        Some((cmd, rest)) if cmd == "score" => {
            let (dir, readers) = rest.split_first().ok_or("the folder")?;
            score(dir, readers)
        }
        _ => Err("read <models> <picture>... | score <folder> <reader>...".into()),
    }
}
