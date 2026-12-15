# Plenty Recipes: the rewrite inventory

Everything 0.20.4 does (handover §10, checked against its code), then the rewrite's new things. It's the definition of done (Standard §19.2). Marks: **E** = in the engine (`crates/recipes`, with tests), **L** = in the app logic (`crates/logic`), **A** = in the app, **P** = seen working on the Pixel 9a. A thing is done when it has every mark it needs.

## Screens

| Screen | Marks |
|---|---|
| Recipes (Tonight, quick picks with Not cooked lately, the kept-scan card, the book chip, select) | E (search, chips, sort, Tonight) |
| Find (Cook with…, any or all, time, effort) | E |
| Plan (weeks, day cards, Add a meal, Move, Take off with Undo, ⋮ Print or share the week, the week's list) | E (weeks, label, Meals on the plan, Tonight, the week's list) |
| Books (+ menu: New book, Scan a cookbook, Import a PDF book; ⋮ per book) | E (rename, delete, share and its widening) |
| Shop (own list and Home Assistant's; ⋮ Send the list as text, Clear ticked) | E (own list's rules, Home Assistant's calls, the server's records) |
| A recipe (top bar, photo card, facts, serves − +, We cooked this, ingredients and method, notes, nutrition, pinned Start cooking and Add to plan; phone and two panes) | E (scaling, Convert amounts, step timers, nutrition, last cooked) |
| Cooking (timers in the bar, steps, For this step, Back and Next 72dp, messy hands) | E (step times, the step's ingredients scaled) |
| All ingredients while cooking (new) | E (the scaled list) |
| Time's up | |
| Add a recipe (From a website, Paste text, Scan, Write my own, Import a file) | E (reading a page, text, files) |
| Scan a cookbook (photos, picked photos, PDF; reading; results; keep for later) | E (splitting into recipes with their pages, unsure lines, the kept scan's file) |
| Editor (Tidy, Plain text, Next to scan; Add a fraction, °F to °C, Cups → g, Split step, Heading) | E (plain text both ways, °F to °C, cups to grams) |
| Add to book · Add a meal · Share and Send once | E (Send once both ways) |
| Cooking history (sub-page, Clear in red) | E |
| Recycle bin (Bring it back, Empty bin) | E (30 days from the real delete, restore rules) |
| First open (one screen; Use Plenty Connect?) | |
| Settings: main page and every page of handover §7 | E (keys, defaults, rules, phone-only) |

## Features

- [ ] From a link (share sheet or paste), with photo, ingredients, steps and nutrition — E (schema.org JSON-LD and microdata via Core's `plenty-web`; the safe-hop rule in Core)
- [ ] Scan a cookbook or PDF on the phone, split into recipes with their pages, in the background, kept for later — E (splitting, unsure lines, session file)
- [ ] The editor: tidy boxes or plain text, unsure lines, fractions, °F to °C, cups to grams, split step, headings — E (text, units)
- [ ] Find by ingredients (any or all), time and effort — E
- [ ] Cook step by step, timers from steps, extra timers, ringing through silent and Do Not Disturb, over the lock screen — E (step times, timer sums and 0.20.4's running timers carried over)
- [ ] Meal plan by week, shared with the household, the week's shopping list — E
- [ ] Shopping list: names changed first; Home Assistant (server or app) or the own list on the Shop tab; Restock note — E
- [ ] Cooking history, last cooked, Not cooked lately sort — E
- [ ] Nutrition per serve — E
- [ ] PDF: recipe card, the week, a book — (Core's `plenty-pdf`, `notes-core`'s A4 pages)
- [ ] Today widget — E (today's meals)
- [ ] Amounts in Format's units — E
- [ ] Tablets and sideways: tiles; ingredients beside the method
- [ ] Books: scanned, PDF, your own; imports from Mealie, Nextcloud Cookbook, Paprika, Tandoor — E
- [ ] Household sharing: private, household, chosen people (edit or view only); a recipe in a shared book is shared with it — E (merge and effective sharing, 0.20.4's vectors)
- [ ] Share once: QR code over Wi-Fi or another app, photos included — E (`PLENTYRECIPES1:` both ways, the photo budget)
- [ ] Sync with another device and through a folder — E (record shapes: `recipe`, `book` (`book.<name>`), `meal`, `shop`; photos by hash)
- [ ] Your data: tick-box export and import (settings too), Transfer between devices — E (the app's zip both ways)
- [ ] The shared look, connect and privacy pieces (Standard §8 to §11)
- [ ] For tinkerers: settings as readable JSON, What's stored — E (settings rules)
- [ ] Send feedback: email or GitHub
- [ ] **New:** messy-hands cooking (taps, swipes, volume keys, text size) · Not cooked lately quick pick · three icon shortcuts · timer notification buttons · Meals on the plan (E) · All ingredients while cooking (E)

## Data (handover §9)

| Where (0.20.4) | Holds | Marks |
|---|---|---|
| `files/Recipes/recipes/<id>.json` | one recipe each, every field, unknown ones kept | E L |
| `files/Recipes/photos/` | photos and scanned pages (`<hex>.jpg`, `h_<hash>.jpg`) | E (names checked) L |
| `files/Recipes/bin/` | deleted recipes and when (`deleted`) | E L |
| `files/Recipes/books.json` | name, kind, pages, share | E L |
| `files/Recipes/plan.json` | id, day, slot, recipe, text, serves, from, remote, rev, dirty, was | E L |
| `files/Recipes/history.json` | id, recipe, name, at, serves | E L |
| `files/shopping_here.json` | the own list | E L |
| `files/scan/session.json`, `files/scan/pages/` | a kept scan | E L |
| `files/recipes_photo_hashes.json`, `recipes_photo_sha.json`, `recipes_remote_deletes.txt` | sync bookkeeping | E L |
| prefs `plenty_recipes`, `plenty_recipes_shop`, `plenty_recipes_timer_settings` | settings (`ha_url`, `told_restock` phone-only; `units` → `convert`) | E L |
| the Home Assistant token (Keystore alias `plenty_recipes_ha_token`) | sealed; never exported | |
| prefs `plenty_recipes_timers` (`list`) | running timers | E L |

- [ ] Plenty Connect: `recipes` and `mealplan`, shapes unchanged (`ownShare`, `bookShares`, `photoFile`, `null` nutrition), cursors `recipes-v1` and `mealplan-v1`, local ids `s` + 22 of the server id's hash, the plan's `name` — E
- [ ] Home Assistant through the server: `todo` records (`list`, `haList`, `title`, `done`, `order`, `shopping`) — E
- [ ] The own export `plenty-recipes-YYYY-MM-DD-HHmm.zip`, both ways — E
- [ ] Imports: own zip, Mealie (JSON and zip), Nextcloud Cookbook, Paprika, Tandoor, schema.org JSON, a web page, plain text; 200 MB, unpack budget, safe names — E (samples in `crates/recipes/testdata/` and built in the tests)
- [ ] Settings file rules: `sort`, `mode`, `tab_shows`, `ha_list`, `sound`; `plan_other` (new) — E

## Permissions, notifications, widget, shortcuts

- Permissions: internet; notifications; exact alarm (`USE_EXACT_ALARM`, `SCHEDULE_EXACT_ALARM` to Android 12); full-screen intent; notification policy access; foreground service (special use for scanning, system exempted for ringing); boot completed; vibrate; wake lock; camera only when a photo is taken. Photos through Android's picker.
- Channels (ids kept): `timers` (Running timers), `ringing` (Timers going off), `scan` (Reading scanned pages: "Reading your scanned pages", "Scan read: check your recipes", "Reading paused: open the scan to carry on").
- The Today widget (today's meals, "Nothing planned today. Tap to plan."), Widget style. Shortcuts `add`, `plan`, `shop` (new). No Quick Settings tile.
