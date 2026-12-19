# Plenty Recipes: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-recipes/releases/tag/v0.22.0 (pre-release, beta), from `main` 513e981, Release run 50492142740.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50493175938 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50494301416 and 50496341077 green; plentysoftware.org/apps/recipes/ shows 0.22.0.
- **Old releases:** 0.20.4 deleted; 0.21.0 kept as the fallback. Tags kept.

## 0.22.0 ready (18 Dec 2026, on `rust`; the main session releases)

On **Plenty Core v0.33.0** (the submodule at the tag, b75dbcd; before it Core `main` 43bf3ad; v0.32.0 is the same code). VERSION_CODE 11 (APKs 111, 112, 113). Release note: `.github/release-note.md`. Runs: **paused 19 Dec (laptop heat) while the Core v0.33.0 commit's (cf7c1ae) Build, Screens and Household ran on GitHub; not yet seen. Next: read every PROBLEM line of any red run, fix them in one push, then release (Recipes, Voice Recorder and Budget by this helper; Calculator by its own helper).** Code on v0.33.0, version, release note and this list are done.

**Plenty Core 0.32.0's changes, done:**
- `Tapped::Move(m)` answered as the moves were before (Save, Share, Nearby, From a file, Scan, What's stored all worked already); `Tapped::Open(url)` opens Help's Plenty Software row.
- **The restore** (your own recipes and meals back after a reinstall or on a new phone): Recipes keeps its own round, so it hands Plenty Connect's client `connect::Restore` (a `RestoreApp`, tested) before each round: each of yours from an old install, or of this install's name but missing here, is made again under its own id, moved on the server onto this install's name, and its photo fetched after. `AppInfo` already sent `group` and `install`.
- Slint from `plenty-core/tools/slint.sh` in Build, Release, Screens and `tools/build-rust.sh` (Household); `crates/app/Cargo.toml` names `../../../slint/…`; no `sed`. Licence `GPL-3.0-only` (workspace, app, About, deny.toml's note, the OCR compare tool).
- Photos (a dish, Scan's Pick photos) through Android's photo picker (`files::Pick::Image`).
- From older Cores (0.19.0 → 0.32.0): the privacy round's `privacy` in `Ctx` and `export` in `settings::App` (the file has a password and Plenty Connect details); the private keyboard (in `slint.sh`); own screens without a pinned bar (All ingredients while cooking, Add a recipe, Cooking history, a scanned page full size) take the gesture bar's inset outside their scroll; the rest (About's Core version, rows that grow, tap to type, Privacy last) came with Core.
- **The privacy round's pieces:** Offline mode, a proxy or Tor (Orbot) for the recipe pages and Home Assistant, What this app sent (`sent.json` beside the store, hosts and times only; Clear this list), Is this app genuine? in About. Recipes' own Privacy page (What leaves your phone) gets them as Plenty Core's own page does (a copy of Core's private `with_privacy`: a Core item, below).
- Screens: `PLENTY_SCREENS_BEFORE=tools/screens-before.sh` (screenshots allowed, plus made-up recipes, a book, this week's plan and cooking history as 0.20.4's files, taken over at the first start), 180 minutes for a whole walk, Gradle with 4 GB. Household also runs on `rust` (plenty-apps' shared check, with its reinstall and leave-and-join-again scenarios).

**Findings fixed** (Phone click-through 1.2.0 §20; alignment findings part 2 §1):
- UI 2: the empty screen's pot is centred in its own row (it sat at the layout's left).
- UI 3: Paste fetches a pasted link straight away (one tap, not Paste then Get it), and Enter in the link box fetches it.
- UI 4: a recipe with only a name no longer shows Effort "Easy" (the effort shows once it has ingredients or a method, or one is picked).
- UI 5: Serves has its own line in the editor (its label was squeezed beside Prep and Cook); the recipe page's − and + say "Fewer" and "More" (Plenty Core's Stepper reads "Fewer: Serves").
- Missing 6: search, sort, chips and + come back with the first recipe however the tab is shown again (only `show_main` set them, so after the first Save there was no search).
- Part 2 §1.1 (large text: bottom bar off screen) and §1.2 (Show over the lock screen did nothing): fixed on 18 Dec (612ba04, a40e570). §1.3 (no Core version in About): the move. §1.6 (walks ending early): Plenty Core 0.32.0's check now reports them; the made-up recipes give the walk more to see.
- Broken 1 (Join with the camera denied: no paste): **left for Plenty Core 0.33.0's one Join Plenty Connect flow** (the brief, step 5).

**Feature parity (0.22.0)** — 0.20.4's README and screens, the handover, the family review answers and the Standard 3.3.0:
- [x] From a link (shared or pasted), with photo, ingredients, steps and nutrition; only links you give it, over https, never into your own network
- [x] Scan a cookbook or a PDF on the phone, split into recipes with their pages, in the background with Stop, kept for later
- [x] The editor: tidy boxes or plain text, unsure lines highlighted, fractions, °F to °C, cups to grams, headings, split step
- [x] Find by ingredients (any or all), the time you have, effort
- [x] Cook step by step: a timer for every time in a step, extra timers, ringing like an alarm through silent and Do Not Disturb, over the lock screen; messy-hands taps, swipes and volume keys; text size; All ingredients
- [x] Meal plan by week, shared with the household; the week's shopping list added up; Meals on the plan
- [x] Shopping list with names changed first: Home Assistant (through Plenty Connect or straight from the app) or the Shop tab
- [x] Cooking history, Last cooked, Not cooked lately (sort and quick pick)
- [x] Nutrition per serve
- [x] PDFs: a recipe card, the week with its list, a whole book (A4), Print or Share
- [x] Today widget (from Make it yours, or the home screen's widget list)
- [x] Amounts in Format's units (Convert amounts)
- [x] Tablets and sideways: cards two across, ingredients beside the method
- [x] Books: scanned, PDF, your own; imports from Mealie, Nextcloud Cookbook, Paprika, Tandoor, schema.org JSON, plain text, a Plenty Recipes backup
- [x] Household sharing: private, the household, chosen people (edit or view only); a recipe in a shared book is shared with it; Share book
- [x] Share with someone, once: QR code over Wi-Fi or another app
- [x] Sync with another device and through a folder (Other ways to sync)
- [x] Plenty Connect: sync every 15 minutes or as picked, and soon after a change; the settings copy; **your own things back after a reinstall (new in 0.22.0)**
- [x] Your data: tick-box export and import (settings and Plenty Connect details too), Transfer between devices (all six buttons), What's stored, the settings file as readable JSON
- [x] Backups to a folder (and a locked copy on Plenty Connect), carrying the recycle bin
- [x] The recycle bin with Undo, explained once
- [x] Make it yours, Accessibility, Language and region, Format (the family's)
- [x] Privacy and security: App lock (fingerprint, PIN or pattern), Hide from screenshots, **Offline mode, a proxy or Tor, What this app sent (new in 0.22.0)**
- [x] About with App and Core versions, Credits, Privacy last, **Is this app genuine? (new)**; Help, Send feedback (email or GitHub), Plenty Software
- [x] Three icon shortcuts (Add a recipe, This week's plan, Shopping list); timer notification buttons (Pause or Carry on, +1 min, Stop)
- [x] Join Plenty Connect, one way (Plenty Core 0.33.0): Use Plenty Connect? when another Plenty app here is joined, else Scan the QR code and Paste a join link on one page, from first open and Settings; the camera asked for only on Scan
- [x] Share privately and plain file names when sharing (Plenty Core 0.33.0's `privacy_round`; `share_files` does it)
- [x] Lock exports and backups in the `age` format (Plenty Core 0.33.0): with the switch on, the copy and exports ask for a password and go out as `.age`
- [ ] Find from what's in your Restock pantry — **needs Declan** (0.20.4's README said "planned"; nothing was ever agreed for how Restock shares its pantry)
- [ ] A ring that doesn't show over the lock screen (Show over the lock screen off) — **needs Plenty Core** (the ring always shows; held since 15 Dec, the switch hidden until Core has it)

- [x] Help and Send feedback as the app's own pages (Plenty Core 0.33.0's HelpScreen and FeedbackScreen): the app's questions from its README, then the family's; More help on the web on plentysoftware.org
- [x] Choice dialogs act on one tap (ChoiceDialog); a dialog's only text box takes the focus
- [x] Debug builds signed with one key kept in the repo (`android/app/debug.keystore`), so each installs over the last on the test phone

**Left, and why:** real cookbook pages with the text reader (held for Declan since 15 Dec: no camera shots from here); a phone round (the main session's, after the move); screenshots and the inbox card for 0.22.0 (the main session's, with the phone round).

## Version

Released: **0.21.0 (beta), rewritten in Rust** (15 Dec 2026, `v0.21.0 at b38a3d2`), on `main` and `rust`, VERSION_CODE 10 (APKs 101, 102, 103), on **Plenty Core 0.19.0** (daec657, Recipes' pieces released). Before it: 0.20.4 (beta), Kotlin.

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline, the engine (`crates/recipes`), Plenty Core's pieces on `recipes-core` (`plenty-web`, the + menu, eleven icons, volume keys, `job`), `crates/logic` started.
- **Part 2 (15 Dec, done):** `crates/logic` finished; `crates/app` (every screen of handover §5, §6 and §7, Settings in the family order); `android/` (0.20.4's component names, channels and shortcut ids; `PlentyJob`); Build and Release as Budget's; the OCR compare (`ocr-compare.yml`).
- **Part 3 (15 Dec, the Pixel 9a check, done):** GitHub's arm64 debug APK on the Pixel with made-up data; 23 things fixed on `rust` in six batches (8a6d1d0 to b228c09) and one on Plenty Core's `recipes-core` (9d0c438, Check green; the submodule points at it); the PDFs moved to Plenty Core 0.18.0's A4 `document`. Screenshots: `/srv/plenty-inbox/4-Apps/Recipes/20261215 Recipes 0.21.0 Pixel screenshots/`.
- **Done:** Declan's click-test; `recipes-core` merged and released as Plenty Core 0.19.0, the submodule moved to it, then 0.21.0 released.

## Checked on the Pixel 9a (15 Dec, part 3)

- **The takeover:** 0.20.4-shaped files put in the new build's folder before its first open (7 recipes with photos and a scanned page, unknown fields, the bin, two books, the plan, cooking history, the own list, a kept scan, a running timer, three settings files, the shared settings): everything came across, first open skipped, the timer kept running (its alarm set for 0.20.4's end time) and rang; amounts moved to Convert amounts. The update over a real 0.20.4 can't be tried (a 0.20.4 debug build won't install beside Declan's apps: the shared permission, as Notes, Budget and Warranty found), so the logic's takeover test covers the rest.
- **Works:** the five tabs (search, chips, Tonight, Quick picks, sort; Find with Cook with…, time, effort; the plan's week, Add a meal, Which recipe? with Just write, hold for Open · Move · Take off with Undo; Books' + menu and ⋮; the own shopping list with Undo); a recipe (photo card, facts, serves, We cooked this, ingredients and method, ticks, nutrition, Where it's from, tags and books, ⋮); Cooking (tap halves, swipes, volume keys, Text size, All ingredients with ticks kept, the screen kept on and let go on leaving); Add a recipe; Paste text; the editor (Save your changes?, Don't save); a recipe link shared in (a public recipe page, with its photo); Scan a cookbook (Pick photos, Import a PDF book, Stop, Keep for later, Throw away, Carry on); imports (Paprika, Mealie zip and JSON, Nextcloud Cookbook, Tandoor, schema.org JSON, plain text); Choose what to export and import (tick boxes); Backups (a picked folder, Back up now, brought back in); Send once (QR code) and its share sheet (opened only); Settings in the family order ending Help, Send feedback, About, Plenty Software, and every page; the three icon shortcuts registered.
- **Timers:** a 1-minute timer rang through the phone's silent mode on the alarm sound, with the app in front and with its process ended (`am kill`); the Running timers notification's Pause (then Carry on), +1 min and Stop (sent to the app as the notification's buttons send them) and the ringing notification's Stop; a volume key while ringing left the step alone.
- **Scanning (made-up pages; ocrs):** a 4032 × 5694 photo-sized page read in about 2.5 s from picking to results; a 2-page PDF in about 3 s; 10 pages in about 5 s; 42 pages at about 0.6 s a page. Memory (`dumpsys meminfo`): about 150 MB in all at rest, up to about 370 MB while reading (native heap up to about 230 MB). The one-column page read well (one unsure line flagged); the two-column page split its first recipe right but cut the second in two at the column join, and read ⅓ and 1½ as "1?" and "11?". Real cookbook pages couldn't be photographed (no camera shots).
- **Fixed (`rust`, 8a6d1d0 to b228c09; Plenty Core `recipes-core` 9d0c438):** Cooking history, the week's list (as text or onto the shopping list) and a book's or the week's PDF hung the app (the kept things locked twice); Android's Back on a Settings page left Settings, and the bin's Back went to the tabs; the bottom bar kept the old tab; a swipe in Cooking also counted as a tap (two steps at once); holding a meal, a recipe card or an ingredient also tapped it on lifting; Change photo filled the whole photo (now a button on its corner); All ingredients' ticks had no tick; chips wrapped a line too early; Find's chips showed an empty box for ✕ (now ×); Send once's title said "Send Share with someone, once" and its Bluetooth or another app only closed it; the editor left a pasted or fetched recipe without asking, and went to the Recipes tab; Next to scan showed with no scanned page; "Start 20-25 minutes timer" (now "Start 20 min timer"); a paused timer's notification said Running; a volume key while ringing did nothing (now the alarm volume, as 0.20.4); Import a PDF book threw away a kept scan unasked; Scan more pages only opened the camera; "1 steps"; Stop reading started again at once; a long scan closed the app at its end (two readings at once, and Plenty Core's `PlentyJob` stopped before it was in the foreground); settings brought back from a file waited for the next start; the PDFs are A4 documents.
- **Checked again on the fixed build (0e0cbc7, a fresh install and a second takeover):** Back on Settings pages and the bin, the bottom bar, Cooking history, swipes and tap halves, holds, Send once's title and share sheet, the week onto the shopping list and as text, the recipe card's and the week's A4 PDFs in Android's print preview (not printed), Kept scan asked about, Stop reading then Carry on (42 pages, no crash, a quick Stop and Carry on too), Scan more pages' menu, a 0.20.4 timer ringing after the takeover with the ringing notification's +1 min, Paused in the notification. GitHub's debug builds are each signed with their own key, so a new one is a fresh install.
- **Not checked, and why:** over the lock screen and a timer before the first unlock (the phone mustn't be locked); through Do Not Disturb (the debug app has no Do Not Disturb access and the phone's settings are off limits); a volume key changing the alarm volume while ringing (it would change the phone's alarm volume); Take a photo and Scan's Take photos (no camera shots); real cookbook pages; Help and Plenty Software (they open Declan's own browser; Help's row is covered by Plenty Core 0.18.0's test); Send feedback's email or GitHub (opens his mail or browser); Plenty Connect, Home Assistant, Transfer, Sync with another device and through a folder (no server, Home Assistant or second phone for a debug build); the update over a real 0.20.4 (above); placing the Today widget (home screen off limits); tablets and sideways.

## Decisions made for Declan

- 15 Dec: **released 0.21.0 with ocrs as the text reader** before real cookbook pages were tried (made-up pages: 92% of words against Tesseract's 97%; usable speed and memory on the Pixel). People may notice: a scanned line now and then to correct; fractions like ⅓ read badly. Declan decides for good after real pages.
- Part 1's and part 2's decisions stand (0.21.0; `plenty-web` in Core; `PdfRenderer` and `pdf-writer`; `ocrs` with `Layout::Blocks`; files read as 0.20.4 reads them; unknown fields kept; photos linked, not copied; Plenty Connect's round the app's own on 0.20.4's bookkeeping; Your data's tick boxes; picked photos one at a time; the editor's tools add at the end of the box; the Today widget from Make it yours; the own list on the Shop tab until Where things go is chosen; a timer before the first unlock rings but its "Time's up" is noted after the unlock).
- 15 Dec (part 3, people may notice): **Stop reading pauses** a scan: what's found so far shows with Carry on, and opening the scan again reads on ("Reading paused: open the scan to carry on", 0.20.4's words). **Scan more pages** offers Take photos or Pick photos (0.20.4 only took photos; picked photos come one at a time) and isn't offered for a PDF book (0.20.4).
- 15 Dec (part 3, people may notice): Import a PDF book, or a PDF through Import a file, asks Carry on or Start a new one when a scan waits (it threw the kept one away). Carry on keeps the waiting scan and leaves the PDF unread.
- 15 Dec (part 3, people may notice): a **volume key while a timer rings** turns the alarm volume down or up (Android's own behaviour in 0.20.4; Plenty Core hands the key to the app while ringing).
- 15 Dec (part 3): the editor asks Save your changes? when leaving a new recipe that came from Paste text, a link or a file, and goes back where it came from (Add a recipe or Paste text).
- 15 Dec (part 3): a step's timer button names the time it sets ("Start 20 min timer" for "20-25 minutes"); a paused timer's notification says Paused.
- 15 Dec (part 3): the PDFs (a recipe, the week with its list, a book) are Plenty Core 0.18.0's A4 `document`: the title, headings, bullets, numbered steps, "[ ]" for the week's list, "1 of 3" at each foot; one that would pass 500 pages says so on one page.
- 15 Dec (part 3): bringing back your own export or backup adds its recipes and meals again beside what's there (0.20.4: "a fresh id for each, so importing the same file twice keeps both").
- 17 Dec: the old Kotlin app/ removed on rust; main gets it at the next release. Screens now checks the Rust app with Plenty Core's screens check on the six screens, as Calendar and Camera do. Before the first start, tools/screens-before.sh has the made-up person allow screenshots (shared_prefs/Prefs.xml, taken over at the first start): until that's answered the app hides itself, so every picture was black (Price Tracker's find, 17 Dec); a broken step fails the check. Household keeps plenty-apps' shared check (its scenarios and the release build), whose one Gradle task, android/'s :app:checkDebug or :app:checkRelease, builds the Rust library for the emulator first (tools/build-rust.sh), as Files and Music do; its pictures are still black (it has no step before the first start). The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with app/ (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay. tools/words.py read app/'s strings once; to run it again, take them from the old tag.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The app's own zip (on its own, or as `data/` in the Export everything file) gets a `bin` list in `plenty-recipes.json` (each of your binned recipes as 0.20.4's bin file held it, with `deleted`; 0.20.4 and older Rust builds ignore it) and their photos after the others'; bringing it in puts them back in the bin under their own ids with their times, never live, skipping ids already here and anything binned 30 days or more. Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (waiting for Declan's go)

- **The text reader:** part 2's compare (GitHub, made-up pages): `ocrs` 92% of words, Tesseract 97%. On the Pixel 9a (part 3, made-up pages): `ocrs` reads a page in about 0.5 to 1 s (2.5 s for a photo-sized one) using up to about 370 MB; one column reads well; on the two-column page the second recipe was cut in two at the column join (on GitHub both came out whole); small fractions come out as "?". Suggested (built): stay with `ocrs`; read real cookbook pages before deciding for good (they couldn't be photographed here). Tesseract needs your yes.
- **Show over the lock screen off** (Settings › Notifications): Plenty Core's ringing always shows Time's up over the lock screen. Suggested: Core gives a ring a "not over the lock screen" choice. Built: the switch is kept and travels.

## For the Plenty Core chat

- `recipes-core` (merged and released as Plenty Core 0.19.0): `plenty-web`, `PlentyMenu` `at-action`, eleven icons, volume keys for a screen, `job` (part 3: `finish` after the last progress, 9d0c438). 0.18.0 merged in. Released as 0.19.0.
- Asks: a ring that doesn't show over the lock screen; whether a screen reader is on (Cooking's tap halves should be off then); a multi-photo picker; a text box that can insert at its cursor.
- Family-wide, seen here: "N settings brought back. The app restarts to use them." (no Rust app restarts; Recipes now applies them at once); a dialog's text box doesn't take the focus (Extra timer); the Undo on a message is accent on a light card (low contrast); a just-finished long job's "Scan read" notification stays while a new one reads.

## For the Plenty Connect chat

- Nothing for the server. At release: the 0.21.0 listing words (handover §12).
