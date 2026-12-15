# Plenty Recipes: the rewrite inventory

Everything 0.20.4 does (handover §10, checked against its code), then the rewrite's new things. It's the definition of done (Standard §19.2). Marks (part 2, 15 Dec: L and A everywhere they're needed; part 3, 15 Dec: P where it was seen working on the Pixel 9a with made-up data, after part 3's fixes): **E** = in the engine (`crates/recipes`, with tests), **L** = in the app logic (`crates/logic`), **A** = in the app, **P** = seen working on the Pixel 9a. A thing is done when it has every mark it needs.

## Screens

| Screen | Marks |
|---|---|
| Recipes (Tonight, quick picks with Not cooked lately, the kept-scan card, the book chip, select) | E L A P |
| Find (Cook with…, any or all, time, effort) | E L A P |
| Plan (weeks, day cards, Add a meal, Move, Take off with Undo, ⋮ Print or share the week, the week's list) | E L A P (days stacked on a tablet too, not tiles) |
| Books (+ menu: New book, Scan a cookbook, Import a PDF book; ⋮ per book) | E L A P |
| Shop (own list and Home Assistant's; ⋮ Send the list as text, Clear ticked) | E L A P (own list; Home Assistant not tried) |
| A recipe (top bar, photo card, facts, serves − +, We cooked this, ingredients and method, notes, nutrition, pinned Start cooking and Add to plan; phone and two panes) | E L A P (phone) |
| Cooking (timers in the bar, steps, For this step, Back and Next 72dp, messy hands) | E L A P |
| All ingredients while cooking (new) | E A P |
| Time's up | L P (Plenty Core's ringing; its notification's +1 min and Stop; not over the lock screen) |
| Add a recipe (From a website, Paste text, Scan, Write my own, Import a file) | E L A P |
| Scan a cookbook (photos, picked photos, PDF; reading; results; keep for later) | E L A P (picked photos one at a time; made-up pages, no camera) |
| Editor (Tidy, Plain text, Next to scan; Add a fraction, °F to °C, Cups → g, Split step, Heading) | E A P (the tools add at the end of the box) |
| Add to book · Add a meal · Share and Send once | E L A P (Add a meal, Send once and its share sheet) |
| Cooking history (sub-page, Clear in red) | E L A P |
| Recycle bin (Bring it back, Empty bin) | E L A P |
| First open (one screen; Use Plenty Connect?) | A (skipped after the takeover, as it should be) |
| Settings: main page and every page of handover §7 | E L A P |

## Features

- [x] From a link (share sheet or paste), with photo, ingredients, steps and nutrition — E (schema.org JSON-LD and microdata via Core's `plenty-web`; the safe-hop rule in Core) · L A P (shared from another app, a public recipe page)
- [x] Scan a cookbook or PDF on the phone, split into recipes with their pages, in the background, kept for later — E (splitting, unsure lines, session file) · L A P (made-up pages and PDFs; Stop, Keep for later)
- [x] The editor: tidy boxes or plain text, unsure lines, fractions, °F to °C, cups to grams, split step, headings — E (text, units) · L A P
- [x] Find by ingredients (any or all), time and effort — E · L A P
- [x] Cook step by step, timers from steps, extra timers, ringing through silent and Do Not Disturb, over the lock screen — E (step times, timer sums and 0.20.4's running timers carried over) · L A P (through silent; a 0.20.4 timer rang after the takeover; not through Do Not Disturb or over the lock screen)
- [x] Meal plan by week, shared with the household, the week's shopping list — E · L A P (on this phone)
- [x] Shopping list: names changed first; Home Assistant (server or app) or the own list on the Shop tab; Restock note — E · L A
- [x] Cooking history, last cooked, Not cooked lately sort — E · L A P
- [x] Nutrition per serve — E · L A P
- [x] PDF: recipe card, the week, a book — Plenty Core 0.18.0's A4 `document` (part 3), Print through Android's printing · L A P
- [x] Today widget — E (today's meals) · L A
- [x] Amounts in Format's units — E · L A P
- [x] Tablets and sideways: recipe cards two across; ingredients beside the method (plan days stay stacked) · A
- [x] Books: scanned, PDF, your own; imports from Mealie, Nextcloud Cookbook, Paprika, Tandoor — E · L A P (each with made-up files)
- [x] Household sharing: private, household, chosen people (edit or view only); a recipe in a shared book is shared with it — E (merge and effective sharing, 0.20.4's vectors) · L A
- [x] Share once: QR code over Wi-Fi or another app, photos included — E (`PLENTYRECIPES1:` both ways, the photo budget) · L A P (the code and the share sheet opened; nothing sent)
- [x] Sync with another device and through a folder — E (record shapes: `recipe`, `book` (`book.<name>`), `meal`, `shop`; photos by hash) · L A
- [x] Your data: tick-box export and import (settings too), Transfer between devices — E (the app's zip both ways) · L A P (export, import, Backups out and in; not Transfer)
- [x] The shared look, connect and privacy pieces (Standard §8 to §11) · L A
- [x] For tinkerers: settings as readable JSON, What's stored — E (settings rules) · L A
- [x] Send feedback: email or GitHub · L A
- [x] **New:** messy-hands cooking (taps, swipes, volume keys, text size) · Not cooked lately quick pick · three icon shortcuts · timer notification buttons · Meals on the plan (E) · All ingredients while cooking (E) · L A P (all but the shortcuts)

## Data (handover §9)

| Where (0.20.4) | Holds | Marks |
|---|---|---|
| `files/Recipes/recipes/<id>.json` | one recipe each, every field, unknown ones kept | E L P |
| `files/Recipes/photos/` | photos and scanned pages (`<hex>.jpg`, `h_<hash>.jpg`) | E (names checked) L P |
| `files/Recipes/bin/` | deleted recipes and when (`deleted`) | E L P |
| `files/Recipes/books.json` | name, kind, pages, share | E L P |
| `files/Recipes/plan.json` | id, day, slot, recipe, text, serves, from, remote, rev, dirty, was | E L P |
| `files/Recipes/history.json` | id, recipe, name, at, serves | E L P |
| `files/shopping_here.json` | the own list | E L P |
| `files/scan/session.json`, `files/scan/pages/` | a kept scan | E L P |
| `files/recipes_photo_hashes.json`, `recipes_photo_sha.json`, `recipes_remote_deletes.txt` | sync bookkeeping | E L |
| prefs `plenty_recipes`, `plenty_recipes_shop`, `plenty_recipes_timer_settings` | settings (`ha_url`, `told_restock` phone-only; `units` → `convert`) | E L P |
| the Home Assistant token (Keystore alias `plenty_recipes_ha_token`) | sealed; never exported | |
| prefs `plenty_recipes_timers` (`list`) | running timers | E L P |

- [x] Plenty Connect: `recipes` and `mealplan`, shapes unchanged (`ownShare`, `bookShares`, `photoFile`, `null` nutrition), cursors `recipes-v1` and `mealplan-v1`, local ids `s` + 22 of the server id's hash, the plan's `name` — E · L A
- [x] Home Assistant through the server: `todo` records (`list`, `haList`, `title`, `done`, `order`, `shopping`) — E · L A
- [x] The own export `plenty-recipes-YYYY-MM-DD-HHmm.zip`, both ways — E · L A P
- [x] Imports: own zip, Mealie (JSON and zip), Nextcloud Cookbook, Paprika, Tandoor, schema.org JSON, a web page, plain text; 200 MB, unpack budget, safe names — E (samples in `crates/recipes/testdata/` and built in the tests) · L A P (each format with made-up files; a web page shared in)
- [x] Settings file rules: `sort`, `mode`, `tab_shows`, `ha_list`, `sound`; `plan_other` (new) — E · L A

## Permissions, notifications, widget, shortcuts

- Permissions: internet; notifications; exact alarm (`USE_EXACT_ALARM`, `SCHEDULE_EXACT_ALARM` to Android 12); full-screen intent; notification policy access; foreground service (special use for scanning, system exempted for ringing); boot completed; vibrate; wake lock; camera only when a photo is taken. Photos through Android's picker.
- Channels (ids kept; part 3: all three seen on the Pixel): `timers` (Running timers), `ringing` (Timers going off), `scan` (Reading scanned pages: "Reading your scanned pages", "Scan read: check your recipes", "Reading paused: open the scan to carry on").
- The Today widget (today's meals, "Nothing planned today. Tap to plan."), Widget style. Shortcuts `add`, `plan`, `shop` (new). No Quick Settings tile.
