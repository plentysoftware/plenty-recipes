//! Scan a cookbook (handover §5.10, §8): photos taken or picked, or a PDF's pages, read on the phone by Plenty Core's
//! text reader (`plenty-ocr`, `Layout::Blocks` so a two-column page reads one column then the other), one page at a
//! time as a long job ("Reading page 3 of 12", with Stop), saved after every page so Android closing the app loses
//! at most that page, then split into recipes by the engine's rules (each with its pages, unsure lines marked).
//! Leaving asks Keep for later or Throw away; a kept scan waits on the Recipes tab. 0.20.4's kept scan (`session.json`)
//! is the same shape.

use recipes::recipe::{book_kind, Book, Recipe};
use recipes::takeover::{Scan, ScanPage};

use crate::keep::{Kept, Problem};
use crate::phone::{Ids, Phone};
use crate::{count, fill, w};

/// The scan's channel (0.20.4's id).
pub const CHANNEL: &str = "scan";
/// The "Scan read" notification's number.
pub const DONE_ID: i32 = 4301;
/// Where the scan's notifications open the app.
pub const OPEN: &str = "scan";
/// A PDF page is drawn this wide for reading (about 200 dpi on A4, 0.20.4's size).
pub const PDF_WIDTH: u32 = 1650;

/// What reading asks of the phone: the text reader, and a PDF's pages as pictures (Android's `PdfRenderer`).
pub trait Reader {
    /// Reads a picture (RGBA), its lines top to bottom.
    fn read(&self, rgba: &[u8], width: u32, height: u32) -> Result<String, String>;
    /// A PDF's page drawn `width` wide: (width, height, RGBA).
    fn pdf_page(&self, _pdf: &str, _index: usize, _width: u32) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
}

/// Starts a new scan (any kept one is thrown away first).
pub fn start(k: &mut Kept, book: &str, is_pdf: bool) -> Result<(), Problem> {
    throw_away(k)?;
    k.state.scan = Some(Scan {
        book: book.trim().to_string(),
        is_pdf,
        pages: Vec::new(),
        found: Vec::new(),
    });
    k.save_state()
}

/// Adds photos (taken or picked) as pages: each kept as a JPEG in the photos folder.
pub fn add_photos(k: &mut Kept, phone: &dyn Phone, photos: &[Vec<u8>]) -> Result<usize, Problem> {
    let mut n = 0;
    for bytes in photos {
        let Some(name) = crate::data::keep_photo(k, phone, bytes) else {
            continue;
        };
        if let Some(s) = k.state.scan.as_mut() {
            s.pages.push(ScanPage {
                uri: String::new(),
                pdf: String::new(),
                pdf_index: 0,
                image: name,
                text: None,
            });
            n += 1;
        }
    }
    k.save_state()?;
    Ok(n)
}

/// Where a scanned PDF is kept while it's read.
pub fn pdf_dir(k: &Kept) -> std::path::PathBuf {
    k.photos().with_file_name("scan")
}

/// Adds a PDF's pages: the PDF kept in the scan's folder, `pages` of them.
pub fn add_pdf(
    k: &mut Kept,
    phone: &dyn Phone,
    bytes: &[u8],
    pages: usize,
) -> Result<usize, Problem> {
    let dir = pdf_dir(k);
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.pdf", Ids::of(phone).next()));
    std::fs::write(&path, bytes)?;
    let p = path.to_string_lossy().to_string();
    if let Some(s) = k.state.scan.as_mut() {
        s.is_pdf = true;
        for i in 0..pages {
            s.pages.push(ScanPage {
                uri: String::new(),
                pdf: p.clone(),
                pdf_index: i64::try_from(i).unwrap_or(0),
                image: String::new(),
                text: None,
            });
        }
    }
    k.save_state()?;
    Ok(pages)
}

/// How far reading has got: (read, of).
pub fn progress(k: &Kept) -> (usize, usize) {
    k.state
        .scan
        .as_ref()
        .map(|s| (s.pages.len() - s.unread(), s.pages.len()))
        .unwrap_or((0, 0))
}

/// The long job's words: "Reading page 3 of 12".
pub fn reading_words(k: &Kept) -> String {
    let (done, of) = progress(k);
    fill(
        "rc_reading_page",
        &[&(done + 1).min(of).to_string(), &of.to_string()],
    )
}

/// Reads the next page that hasn't been read, saves what it read straight away, and gives back whether there's more.
pub fn read_next(k: &mut Kept, phone: &dyn Phone, reader: &dyn Reader) -> Result<bool, Problem> {
    let Some(s) = k.state.scan.clone() else {
        return Ok(false);
    };
    let Some(at) = s.pages.iter().position(|p| p.text.is_none()) else {
        return Ok(false);
    };
    let Some(page) = s.pages.get(at).cloned() else {
        return Ok(false);
    };
    let mut image = page.image.clone();
    let picture = if !page.pdf.is_empty() {
        let drawn = reader.pdf_page(
            &page.pdf,
            usize::try_from(page.pdf_index).unwrap_or(0),
            PDF_WIDTH,
        );
        if let Some((w0, h0, rgba)) = &drawn {
            // the page kept as a photo, so the recipe found on it can show it
            let argb = rgba
                .as_chunks::<4>()
                .0
                .iter()
                .map(|[r, g, b, _]| u32::from_be_bytes([255, *r, *g, *b]))
                .collect();
            if let Some(jpeg) = plenty_ui::picture::Picture::from_argb(*w0, *h0, argb)
                .and_then(|p| p.to_jpeg(80).ok())
            {
                let name = Ids::of(phone).photo();
                if std::fs::write(k.photos().join(&name), jpeg).is_ok() {
                    image = name;
                }
            }
        }
        drawn
    } else {
        k.photo_file(&page.image)
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| {
                plenty_ui::picture::decode(
                    &b,
                    &plenty_ui::picture::Read {
                        max_side: plenty_ocr_side(),
                        upright: true,
                    },
                )
                .ok()
            })
            .map(|p| (p.width, p.height, p.to_rgba()))
    };
    let text = match picture {
        Some((pw, ph, rgba)) => reader.read(&rgba, pw, ph).unwrap_or_default(),
        None => String::new(),
    };
    if let Some(s) = k.state.scan.as_mut() {
        if let Some(p) = s.pages.get_mut(at) {
            p.text = Some(text);
            p.image = image;
        }
        if s.unread() == 0 {
            s.found = found_in(s);
        }
    }
    k.save_state()?;
    Ok(k.state.scan.as_ref().is_some_and(|s| s.unread() > 0))
}

/// The longest side a photo is read at (Plenty Core's reader shrinks anything bigger).
fn plenty_ocr_side() -> u32 {
    2400
}

/// The recipes in what's been read, each with its pages' photos.
pub fn found_in(s: &Scan) -> Vec<Recipe> {
    let texts: Vec<String> = s
        .pages
        .iter()
        .map(|p| p.text.clone().unwrap_or_default())
        .collect();
    recipes::text::split(&texts)
        .into_iter()
        .map(|(mut r, on)| {
            r.pages = on
                .iter()
                .filter_map(|i| s.pages.get(*i))
                .map(|p| p.image.clone())
                .filter(|i| !i.is_empty())
                .collect();
            r
        })
        .collect()
}

/// One found recipe needs checking (unsure lines, or no ingredients or method).
pub fn needs_check(r: &Recipe) -> bool {
    !r.unsure.is_empty() || r.ingredients.is_empty() || r.steps.is_empty()
}

/// A found recipe's line: "8 ingredients · 5 steps", or why to check it.
pub fn found_line(r: &Recipe) -> String {
    if !r.unsure.is_empty() {
        count("rc_check_lines", i64::try_from(r.unsure.len()).unwrap_or(0))
    } else if r.ingredients.is_empty() {
        w("rc_check_no_ingredients")
    } else if r.steps.is_empty() {
        w("rc_check_no_steps")
    } else {
        // "8 ingredients · 1 step" (0.20.4's one line said "1 steps")
        let n = |x: usize| i64::try_from(x).unwrap_or(0);
        format!(
            "{} · {}",
            count(
                "rn_ingredients_count",
                n(r.ingredients.iter().filter(|i| !i.heading).count())
            ),
            count("rn_steps_count", n(r.steps.len()))
        )
    }
}

/// The results' heading: "3 ready · 1 to check".
pub fn results_words(s: &Scan) -> String {
    let check = s.found.iter().filter(|r| needs_check(r)).count();
    let ready = s.found.len() - check;
    let mut parts = vec![fill("rc_n_ready", &[&ready.to_string()])];
    if check > 0 {
        parts.push(fill("rc_n_to_check", &[&check.to_string()]));
    }
    parts.join(" · ")
}

/// Leave this one out.
pub fn leave_out(k: &mut Kept, index: usize) -> Result<(), Problem> {
    if let Some(s) = k.state.scan.as_mut() {
        if index < s.found.len() {
            s.found.remove(index);
        }
    }
    k.save_state()
}

/// A found recipe after it was checked in the editor.
pub fn replace_found(k: &mut Kept, index: usize, mut r: Recipe) -> Result<(), Problem> {
    r.unsure.clear();
    if let Some(s) = k.state.scan.as_mut() {
        if let Some(f) = s.found.get_mut(index) {
            *f = r;
        }
    }
    k.save_state()
}

/// Save N recipes: each into the book (made if it's new, a scanned or PDF book with its page count), and the scan
/// is done. Returns how many.
pub fn save_found(k: &mut Kept, phone: &dyn Phone) -> Result<usize, Problem> {
    let Some(s) = k.state.scan.take() else {
        return Ok(0);
    };
    let now = phone.now();
    let book = s.book.trim().to_string();
    if !book.is_empty() {
        let mut shelf = k.books.clone();
        match shelf
            .iter_mut()
            .find(|b| b.name.eq_ignore_ascii_case(&book))
        {
            Some(b) => b.pages += i64::try_from(s.pages.len()).unwrap_or(0),
            None => shelf.push(Book {
                kind: if s.is_pdf {
                    book_kind::PDF
                } else {
                    book_kind::SCANNED
                }
                .into(),
                pages: i64::try_from(s.pages.len()).unwrap_or(0),
                ..Book::named(&book)
            }),
        }
        k.save_books(shelf, now)?;
    }
    let ids = Ids::of(phone);
    let n = s.found.len();
    let serves = recipes::json::int(
        &k.state.settings_of(recipes::settings::RECIPES),
        "default_serves",
    );
    for mut r in s.found {
        r.id = ids.next();
        r.created = now;
        r.modified = now;
        if r.serves == 0 {
            r.serves = serves;
        }
        if !book.is_empty() && !r.books.contains(&book) {
            r.books.push(book.clone());
        }
        if r.photo.is_empty() {
            r.photo = r.pages.first().cloned().unwrap_or_default();
        }
        recipes::books::kept_right(&mut r, &k.books);
        k.put_recipe(r, now)?;
    }
    remove_pdfs(k);
    k.save_state()?;
    crate::act::changed(phone);
    Ok(n)
}

fn remove_pdfs(k: &Kept) {
    if let Ok(list) = std::fs::read_dir(pdf_dir(k)) {
        for e in list.flatten() {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Throw away: the scan and its pages that no recipe uses.
pub fn throw_away(k: &mut Kept) -> Result<(), Problem> {
    let Some(s) = k.state.scan.take() else {
        return Ok(());
    };
    let used: Vec<String> = k
        .recipes
        .iter()
        .flat_map(|r| std::iter::once(r.photo.clone()).chain(r.pages.clone()))
        .collect();
    for p in s.photos() {
        if !used.contains(&p) {
            if let Some(f) = k.photo_file(&p) {
                let _ = std::fs::remove_file(f);
            }
        }
    }
    remove_pdfs(k);
    k.save_state()
}

/// The kept scan's card on the Recipes tab: its line (pages, or reading progress).
pub fn kept_line(k: &Kept) -> Option<String> {
    let s = k.state.scan.as_ref().filter(|s| !s.is_empty())?;
    let (done, of) = progress(k);
    Some(if done < of {
        fill(
            "rc_reading_page",
            &[&(done + 1).to_string(), &of.to_string()],
        )
    } else if !s.found.is_empty() {
        results_words(s)
    } else {
        count("rc_pages_n", i64::try_from(of).unwrap_or(0))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    struct Pretend;

    impl Reader for Pretend {
        fn read(&self, _rgba: &[u8], _w: u32, _h: u32) -> Result<String, String> {
            Ok("Pikelets\nServes 4\nIngredients\n1 cup self-raising flour\n1 egg\n3/4 cup milk\nMethod\nWhisk it all.\nCook spoonfuls in a pan.".into())
        }
        fn pdf_page(&self, _pdf: &str, _i: usize, _w: u32) -> Option<(u32, u32, Vec<u8>)> {
            Some((2, 2, vec![255; 16]))
        }
    }

    #[test]
    fn photos_read_split_kept_and_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let f = Fake::new(1_796_511_600_000, None);
        start(&mut k, "Nan's folder", false).unwrap();
        let jpeg = plenty_ui::picture::Picture::from_argb(4, 4, vec![0xFFFF_FFFF; 16])
            .unwrap()
            .to_jpeg(80)
            .unwrap();
        assert_eq!(
            add_photos(&mut k, &f, &[jpeg.clone(), b"not a picture".to_vec()]).unwrap(),
            1
        );
        add_pdf(&mut k, &f, b"%PDF-1.4", 1).unwrap();
        assert_eq!(progress(&k), (0, 2));
        assert_eq!(reading_words(&k), "Reading page 1 of 2");
        assert!(read_next(&mut k, &f, &Pretend).unwrap());
        // Android closed the app here: what was read is still there
        let mut k = Kept::open(dir.path()).unwrap();
        assert_eq!(progress(&k), (1, 2));
        assert!(!read_next(&mut k, &f, &Pretend).unwrap());
        let s = k.state.scan.clone().unwrap();
        assert!(!s.found.is_empty());
        assert_eq!(s.found[0].name, "Pikelets");
        assert!(!s.found[0].pages.is_empty());
        assert!(kept_line(&k).unwrap().contains("ready"));
        let n = save_found(&mut k, &f).unwrap();
        assert_eq!(n, s.found.len());
        assert!(k.state.scan.is_none());
        assert_eq!(k.books[0].name, "Nan's folder");
        assert_eq!(k.books[0].kind, "pdf");
        assert!(k
            .recipes
            .iter()
            .all(|r| r.books == vec!["Nan's folder".to_string()]));
    }
}
