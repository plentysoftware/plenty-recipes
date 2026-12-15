# Plenty Recipes: status

## Version

Released: **0.20.4 (beta)**, Kotlin, on `main`. In progress on `rust`: **0.21.0 (beta), rewritten in Rust** on Plenty Core (submodule at branch `recipes-core`, from 0.17.0), VERSION_CODE 10 (APKs 101, 102, 103).

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, in progress):** the outline (`docs/20261215 Plenty Recipes Rust outline 1.0.0.md`, also in the inbox); the engine (`crates/recipes`); Plenty Core's pieces on `recipes-core`; `crates/logic` if time allows. Work went ahead straight after the outline, on the family's earlier answers (Declan: keep flowing when earlier answers cover it).
- **Part 2:** the rest of `crates/logic`, `crates/app` (every screen of handover §5 and §7 and the six new things), `android/`, Build and Release as Budget's, an OCR compare on made-up cookbook pages, GitHub's APK with the text reader's models. Merge `notes-core` (Core 0.18.0) into `recipes-core` once it's on `main` (printing, A4 pages).
- **Part 3:** the Pixel 9a check, fixes, Plenty Core released with Recipes' pieces, then 0.21.0.

## Decisions made for Declan

- 15 Dec: **version 0.21.0**, VERSION_CODE 10 (APKs ×10 + 1, 2, 3), not a handover number (family answer 73, Standard §15).
- 15 Dec: **work went ahead on the family's earlier answers** without waiting for a go on the outline (Declan, 15 Dec: keep flowing when the answers cover it).
- 15 Dec: **reading web pages is a Plenty Core piece** (`plenty-web`, with `scraper`): JSON-LD, meta, microdata, words, character sets, addresses and the safe-hop rule. Recipes is the second app to read pages (after Warranty, which has its own copy), so Standard §4.5 puts it in Core; Warranty moves to it with its next update. A JSON-LD `@type` written as "http://schema.org/Recipe" now counts as a Recipe (0.20.4 missed those). People may notice: a few more pages import.
- 15 Dec: **PDF pages to pictures are Android's `PdfRenderer`** through Core's shell (Standard §4.3, Declan's yes), so neither `hayro` nor `pdfium-render` (handover §11, §15) is needed. **Writing PDFs is Core's `plenty-pdf`** (`pdf-writer`, Helvetica): ½, ¼, ¾ print as they are; ⅓, ⅔, ⅛ and other fractions Helvetica lacks will print as 1/3, 2/3, 1/8. People may notice.
- 15 Dec: **the text reader is `ocrs`** in Core's `plenty-ocr`, `Layout::Blocks` for cookbook pages (Standard §4.4, as Budget). The handover's comparison against Tesseract on cookbook pages runs in part 2 (made-up pages in GitHub Actions) and part 3 (real pages on the Pixel). Tesseract only with Declan's yes.
- 15 Dec: **files are read as 0.20.4 reads them** (`optInt` takes "4" as 4, `null` and missing take the default) and **written as JSON 0.20.4 reads**, not byte for byte as Android's `JSONObject` lays it out (0.20.4 only ever parses its files and exports). Exact where it matters: `PLENTYRECIPES1:`, photo names (`isSafeName`, `h_<hash>.jpg`), record field names and kinds, the plan record's `name`, the local id `s` + 22.
- 15 Dec: **fields this version doesn't know are kept** in recipes, books and meals (Standard §9.2), where 0.20.4 dropped them.
- 15 Dec: the engine never decodes pictures: imports hand photos back as bytes and the app logic makes them JPEGs in the photos folder (Core's `picture`), so the engine stays testable without the phone.
- 15 Dec: Meals on the plan adds `plan_other` (on); Dinner can't be turned off; a meal already in a hidden slot still shows (handover §6.5).

## Held (waiting for Declan's go)

- Nothing. Every question the handover leaves open is answered by the family's earlier answers or the Standard (above).

## For the Plenty Core chat

- `recipes-core` (not merged, not released): `plenty-web` (Warranty should move to it), and the pieces listed in the outline. Release it as 0.18.x/0.19.0 after `notes-core`.

## For the Plenty Connect chat

- Nothing for the server (collections, records and the Home Assistant path unchanged). At release: the 0.21.0 listing words (handover §12).
