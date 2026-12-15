# Plenty Recipes: status

## Version

Released: **0.20.4 (beta)**, Kotlin, on `main`. On `rust`: **0.21.0 (beta), rewritten in Rust** on Plenty Core (submodule on branch `recipes-core`, 0.18.0 merged in), VERSION_CODE 10 (APKs 101, 102, 103). Not released: part 3 (the Pixel 9a) comes first.

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline, the engine (`crates/recipes`), Plenty Core's pieces on `recipes-core` (`plenty-web`, the + menu, eleven icons, volume keys, `job`), `crates/logic` started.
- **Part 2 (15 Dec, done):** `crates/logic` finished (Plenty Connect's round, other-device and folder sync, Your data, Backups, web import, Home Assistant, timers, scanning, the plan, the shopping list, PDFs, the widget, shortcuts; 17 tests); `crates/app` (every screen of handover §5, §6 and §7, Settings in the family order); `android/` (0.20.4's component names, channels and shortcut ids; `PlentyJob`); Build and Release as Budget's; the OCR compare (`ocr-compare.yml`, made-up cookbook pages). Build green on GitHub with three debug APKs.
- **Part 3:** the Pixel 9a (see "Check first"), fixes, Plenty Core released with Recipes' pieces, the recipe card, week and book on 0.18.0's A4 `document`, then 0.21.0.

## Check first on the Pixel (part 3)

1. Install over 0.20.4 with recipes, photos, a book, the plan, history, the own list, a kept scan, a running timer and Home Assistant connected: everything there, the timer still rings, Home Assistant works without the token typed again, nothing re-uploads.
2. A timer on silent, through Do Not Disturb and over the lock screen; the notification's Pause, +1 min, Stop.
3. Cooking: tap halves, swipes, the volume keys (and not while ringing), the screen staying on and going back to normal.
4. A recipe link shared from the browser; a link on the home network asks first.
5. Scan two cookbook pages and a PDF: speed, memory, Stop, Keep for later, reopening.
6. Plenty Connect with a 0.20.4 phone in the same household: recipes, books and the plan both ways, nothing doubled.

## Decisions made for Declan

- Part 1's decisions stand (0.21.0; `plenty-web` in Core; `PdfRenderer` and `pdf-writer`; `ocrs` with `Layout::Blocks`; files read as 0.20.4 reads them; unknown fields kept; photos linked, not copied).
- 15 Dec: **Plenty Connect's round is the app's own** on the engine's shapes (as Budget's), with 0.20.4's bookkeeping taken over (pull places, what was sent and at which revision). Your own records go up once more after the update (the new app words its JSON differently), on top of their revision, so nothing doubles. Restoring "your own things from an old install" isn't needed: they come down as yours.
- 15 Dec: **Your data's tick boxes:** data alone is the app's own zip (0.20.4 reads it); with Settings or Plenty Connect details ticked it goes in Plenty Core's Export everything file around that zip. The own shopping list goes in only when ticked (a `shopping` key 0.20.4 reads past).
- 15 Dec: **picked photos come one at a time** (Plenty Core's picker opens one file); Scan more pages adds the next.
- 15 Dec: **the editor's tools add at the end of the box** (a fraction, a heading, a new step): plenty-ui's text box can't say where the cursor is.
- 15 Dec: Core 0.18.0 merged into `recipes-core` (57c0c74): **Print** uses Android's printing (`print`); the PDFs still use Plenty Core's list pages (moving them to 0.18.0's A4 `document` is part 3).
- 15 Dec: **the Today widget is added from Make it yours › Widgets** (Plenty Core's page), not Recipes and meal plan.
- 15 Dec: **before Where things go is chosen the own list is the Shop tab's**, as 0.20.4 (the tab was on by default).
- 15 Dec: a timer going off before the phone's first unlock rings (Plenty Core keeps the plan) but its "Time's up" is only noted after the unlock.
- 15 Dec: First open draws the icon whole (`whole-icon`); shared words are Plenty Core's (`plenty_perm_camera`, `plenty_perm_notifications`, `plenty_core_allow_notifications`, `plenty_core_back`, `plenty_bin_told`).

## Held (waiting for Declan's go)

- **The text reader:** on three made-up cookbook pages (`ocr-compare.yml`, run 49483293466) `ocrs` read 92% of the words (264 of 284) and Tesseract 97% (277 of 284); both split the two-column page into its two recipes with every ingredient line (`ocrs` in `Layout::Blocks`; in rows it ran the columns together); neither read the small ½ ¼ ¾ ⅓ ⅔ (0 of 7); `ocrs` took about 1 s a page on GitHub's computer. Suggested: stay with `ocrs` (pure Rust, nothing to download; Tesseract wraps C++ and needs your yes), and read real cookbook pages on the Pixel in part 3 before deciding for good. Built: `ocrs`; the editor's Add a fraction stays.

- **Show over the lock screen off** (Settings › Notifications): Plenty Core's ringing always shows Time's up over the lock screen. Suggested: Core gives a ring a "not over the lock screen" choice (For the Plenty Core chat). Built: the switch is kept and travels, and Time's up shows over the lock screen whatever it says.

## For the Plenty Core chat

- `recipes-core` (not merged, not released): `plenty-web`, `PlentyMenu` `at-action`, eleven icons, volume keys for a screen, `job`. 0.18.0 merged in (57c0c74). Release as 0.19.0.
- Asks: a ring that doesn't show over the lock screen (above); whether a screen reader is on (Cooking's tap halves should be off then); a multi-photo picker; a text box that can insert at its cursor.

## For the Plenty Connect chat

- Nothing for the server. At release: the 0.21.0 listing words (handover §12).
