20261214 · Plenty Recipes design handover · 1.0.0

# Plenty Recipes: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Recipes again in Rust on Plenty Core. **From:** the Plenty Recipes design chat, 14 December 2026, after reading the repo (`main` at dfac1d2 and `ci-results`, 0.20.4), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, Plenty Core's look changes 1.2.0, `plenty-ui` (its Settings builder, words and icons) and the app's card. **Replaces:** `20261212 Plenty Recipes rewrite handover 1.1.0.md`; move that one to `9-Old/`.

Plenty Recipes is turn 6 of 14. Plenty Core's first apps (Calculator, then turns 2 to 5) come first, so by the time this starts `plenty-ui` should already have the shared pieces this handover leans on. Where it doesn't, fix `plenty-ui` first (Standard §17 rule 9), never the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. The new things in this release
7. Settings
8. Rules the engine must keep
9. Data: what's kept, the takeover, sync, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments); commits as `Declan Plenty <support@plentysoftware.org>`; hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"; plain Australian English, "people" never "users"; every document for Declan named `YYYYMMDD Title X.Y.Z` with the same as its first line; exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7): what you'll build, in what order, the crates, how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it, or any other project's code (Fossify, Tesseract4Android, Mealie, Nextcloud Cookbook). File formats (schema.org Recipe, Paprika's, Mealie's, Tandoor's) are facts to read, not code to copy.
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures** are in `4-Apps/Recipes/Designs/` (list in §16), drawn in the true black theme. Where a screen has no picture, today's app is the design, as §5 describes. Today's screenshots are on `ci-results` in `screens/shots/` (and `screens-tablet/`, `screens-sideways/` and the rest). The live design canvas is Declan's, in Claude ("Plenty Recipes design").

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **The six new things in §6 go into the rewrite release itself** | Declan's call, the same exception Calculator, Warranty, Weather, To Do and Budget have to Standard §19.6. Build and check everything today's app does first (§13 step 11), then add §6 before release. The release note says both. |
| **Every fix in §4 goes in**, including the recipe screen getting a normal top bar (§4 #6) | Standard §5.3 "a thing's own screen" and the layout sheet page 3. It's the most visible change; Declan approved it. |
| **Forms get one Save, pinned full-width at the bottom** (no ✓ in the top bar) | Decided family-wide in the Warranty and To Do chats; Standard §5.3 "one clear Save". |
| **First open is one screen** | As Calculator and Talk. Recipes has Plenty Connect, so Join Plenty Connect is the third button. |
| **Settings row icons are Plenty Core's** (paintbrush, ruler, plain gear, Plenty Connect logo, outline feedback) | Declan wants every icon and Settings icon to be the family standard. |
| **The "Coming later" Restock pantry note stays** in Settings › Recipes and meal plan | Nothing is dropped without Declan's say-so. |
| **The outline go covers the crates** in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| Approved earlier and still standing | Recipes added to a shared book are shared with it; the shopping list's first use asks Home Assistant or the app's own list; the Shop tab can be hidden or show Home Assistant's list; cooking history; PDF cards; nutrition per serve; the Today widget; timers ring like an alarm through Do Not Disturb. Sarah does more of the cooking: her opinion counts. |

## 3. The app: what stays the same

- **Name:** Plenty Recipes · home screen "Recipes".
- **App ID:** `org.plentysoftware.recipes` (debug `.debug`), the same release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #2E4A2A · accent #C2401F. **Icon:** `Designs/Plenty Recipes.svg`, unchanged (an open cookbook with a steaming pot); keep the themed one-colour icon.
- **Version:** next after 0.20.4. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up.
- **Bottom bar:** Recipes · Find · Plan · Books · Shop (Shop only when Settings › Shopping list says so).
- **Plenty Connect:** recipes, books (through the recipes), meal plan; the shopping list only through Home Assistant on the server. Other ways to sync: another device (paired by QR code) and a folder.
- **Internet:** the recipe links people give it (and their photos), over https, never redirecting into the person's own network; their Plenty Connect server; Home Assistant if connected in the app; the paired device on the same Wi-Fi.
- **App decisions that stick** (from the card): Send once sends the app's own zip as `PLENTYRECIPES1:` text, plain text from older phones still comes in; amounts convert to Format's units, never a Recipes unit setting; the Home Assistant token never leaves the phone, its address and the Restock note are `phoneOnly`; a recipe page is fetched over https and can never redirect to the person's own network.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | Search bar | On every tab, always "Search recipes or an ingredient"; typing on another tab jumps to Recipes | **Only on Recipes.** Find has its own ingredient box; Plan, Books and Shop have nothing to search (layout sheet: "wherever there's something to search"). |
| 2 | Bottom bar | The chosen tab's pill is the accent | A lighter shade of the app colour (`plenty-ui`'s pill). The accent never goes on a bar (Standard §5.1). |
| 3 | Plan's top bar | A PDF icon beside the cog | Under **⋮**: "Print or share the week". Icons are only search, filter, sort, ⋮, cog. |
| 4 | Books | "New book" and "Import a PDF book" buttons at the top, and a + that opens Add a recipe: three main actions | **One +**, opening a `plenty-ui` menu: **New book** · **Scan a cookbook** · **Import a PDF book**. Inside a book's recipe list (Recipes with the book's chip), + still adds a recipe into that book. |
| 5 | Shop | Title "Shopping list"; "Send the list as text" a button at the foot; "Clear ticked" a chip | Title **"Shop"** (the tab's name, Standard §5.1). **⋮**: Send the list as text · Clear ticked. The ticked-off group keeps its label. |
| 6 | A recipe | No top bar: the photo fills the top, with round white buttons over it | The **normal top bar**: back · the recipe's name · Favourite · Share (only on your own) · Edit (not on view-only) · ⋮. The photo becomes a rounded card under it with **Change photo** on it. Everything else as today (§5.6). |
| 7 | Deleting a recipe | "Delete X? It goes to the recycle bin for 30 days…" with Delete / Cancel | Straight to the bin with **"Moved to the bin · Undo"** (Standard §5.3, prefer Undo). The first delete in the app explains the bin once (`plenty-ui`'s "It's in the recycle bin"). The same for Take off the plan and removing a shopping item. |
| 8 | Cooking | A cog in the top bar (Timer settings) | No cog on a sub-screen. **⋮**: Timer settings · Extra timer · All ingredients (§6.6). |
| 9 | Editor | Save is a ✓ in the top bar | **Save pinned full-width at the bottom.** Leaving with changes asks once: "Save your changes?" Save / Don't save. |
| 10 | First open | Four pages: Welcome, a long privacy page with "I agree, carry on", Bring in a backup, Join your household server | **One screen** (§5.9). If this phone already joined Plenty Connect in another app, "Use Plenty Connect?" with the household's name follows, one tap. |
| 11 | Settings main page | A big "Settings" title with a cog on the plain background; search bar under it; no header card; white icons on accent-filled tiles; the "Recipes" label in the accent | `plenty-ui`'s main page: top bar "Settings" with the search bar in it, then the centred header card, then rows with **Plenty Core's line icons tinted in the accent**, no tiles. Section labels small and grey. |
| 12 | Settings sub-pages | Header card first, then the search bar below it; labels in the accent | Top bar holds the page name and search bar; the header card comes under it (layout sheet page 5). Values line up in one colour. |
| 13 | Cooking history | Its own screen style, with a bin icon in the top bar for Clear | The sub-page style: header card, the list, **Clear cooking history** in red at the bottom behind a Plenty dialog. |
| 14 | Recycle bin | Its own style (bin icon to empty, "Put back") | `plenty-ui`'s `RecycleBin`: header card, **Bring it back** on each, **Empty bin** red at the bottom behind a dialog. |
| 15 | Make it yours | "Light or dark: Follow phone", "True black in dark mode", "Use the Plenty Apps colours"; the Today widget row added below | `plenty-ui`'s page: **Widgets** first (Add the Today widget · Widget style), **Theme** (Light / Dark / True black), App colour, Accent, Same colours in every Plenty app, Home Assistant colour, then Style, Corners, Spacing, Names under the tabs. On takeover keep whatever the person chose (Follow phone shows only while it's carried over). |
| 16 | About | Fossify credited; Privacy third | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: each crate (§11), schema.org Recipe (CC BY-SA 3.0), Mealie and Nextcloud Cookbook (ideas). No Fossify, no Tesseract4Android. |
| 17 | Words | "Sync with your other phone", "Move to a new phone", "Bring in"; "your other phone" in the shopping notes; plan weeks as "6 Dec – 12 Dec" | Plenty Core's words: **"Sync with another device"**, **"Transfer between devices"**, **"Bring in a copy"**; "your other devices"; weeks as **"14 – 20 December"** (across months "29 December – 4 January"). |
| 18 | Hidden settings | `plan_breakfast` and `plan_lunch` are saved and travel in settings files, but no row shows them | The **Meals on the plan** row (§6.5). |

## 5. The screens

**The frame every screen shares:** the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar; rounded cards on the plain background; the bottom bar on the five main tabs only; no light/dark toggle anywhere. Everything comes from `plenty-ui`. Nothing is typed into the app.

### 5.1 Recipes (`Designs/20261214 Plenty Recipes Recipes tab.png`)

- **Top bar:** "Recipes" · Sort · cog. Search bar "Search recipes or an ingredient" (every word must match the recipe's name, ingredients, tags or books). **Chips:** All · Mine · Family · Favourites, plus the book's name as a fifth chip when a book is open.
- **With nothing searched and All chosen:** the kept-scan card ("A scan you haven't finished", its pages or reading progress, **Carry on**) when there is one; **Tonight** (today's dinner from the plan, else the last meal today: "Dinner · Today"); **Quick picks** chips: Under 30 min (Find with 30 min) · Easy (Find with Easy) · **Not cooked lately** (§6.2) · Cook with… (Find).
- **List label:** "24 recipes", or "Found 3" while searching. **Recipe card:** photo (64, rounded) or the tinted pot when there's none, name (two lines at most), "35 min · Easy", then the accent line ("Sarah's", "Uses tomato and basil", "Dinner · Today"), a heart when it's a favourite.
- **Sort** (a `plenty-ui` menu, ticked choice, remembered): Newest first · A to Z · Quickest first · Not cooked lately.
- **+** (accent, bottom right): Add a recipe. Hidden when there are no recipes (the empty card has its own button).
- **Empty:** "No recipes yet" · "Paste a link from a recipe website, scan a cookbook, paste text, or write your own." · **Add a recipe**. **No match:** "No recipes match."
- **Back** clears the search, then the chip, then goes to Recipes from another tab, then closes the app.
- **Select** (long-press, new to this list per Standard §5.3): the top bar shows the count and Favourite · Add to book · Delete, with ⋮ for Share with someone, once.

### 5.2 Find (`…Find.png`)

- **Top bar:** "Find" · cog. No search bar.
- **Cook with…** card: the ingredients as removable chips ("Remove tomato"), the box "Add an ingredient, then tap done" (commas add several), and **Has any of these / Has all of these** once there are two or more.
- **Time I have:** 15 min · 30 min · 45 min · 1 h · Any. **Effort:** Easy · Medium · Weekend project (several can be on).
- **Results:** "2 recipes", each card saying "Uses tomato and basil"; most matches first, then quickest. Nothing picked: "Pick an ingredient, a time or an effort". None: "Nothing matches all of that. Try fewer ingredients, or more time."
- No +.

### 5.3 Plan (`…Plan.png`)

- **Top bar:** "Plan" · ⋮ (Print or share the week) · cog.
- **Week row:** ‹ "14 – 20 December" › (Previous week / Next week). The week starts on Format's first day of the week.
- **Week card** (only when the week's recipes have ingredients): "23 ingredients this week" · "Onto your shopping list, as text, or printed with the week." · **List** (menu: Add to shopping list · Send the list as text · Print or share the week). *Drawn above the days so it's in view; today it's after Sunday. Either is fine: keep it above.*
- **Day cards:** day short name and number; today outlined in the accent. Each meal: "Dinner" (accent) and the recipe's name, plus "· Sarah" when someone else added it. Tap a recipe meal to open it; tap a written meal, or hold any, for the menu: Open · Move to another day · Take off the plan (red, with Undo). **+ Add a meal** on every day.
- **Add a meal:** Which meal? (the meals turned on in §6.5) → Which recipe? (searchable, "Search, or write a meal (like Leftovers)", "Just write "…"").
- **+:** Add a meal for today. Tablets and sideways: days as tiles.

### 5.4 Books (`…Books.png`)

- **Top bar:** "Books" · cog.
- **Book cards:** a coloured spine, name, "Scanned · 18 recipes" (or PDF / Your book), "Shared: The household" in the accent when shared, a ⋮ button ("Options for …"): Open · Share book · Share with someone, once · Print or share as PDF · Rename · Delete book (red; its recipes stay).
- **How books work** card at the foot (today's words).
- **+:** the menu in §4 #4. **Empty:** "No books yet. Scan a cookbook, bring in a PDF one, or make a book to group recipes."
- Share book needs Plenty Connect: "Sharing a book needs Plenty Connect. Join your household's server in Settings first." Messages: "Book shared. Every recipe of yours in it is shared too." / the moved-to-your-account count / "Book is just yours again. Its recipes keep their own sharing."

### 5.5 Shop (`…Shop.png`)

- Shows only when Settings › Shopping list turns the Shop tab on. **Top bar:** "Shop" · ⋮ (Send the list as text, own list only · Clear ticked) · cog.
- A line: "Your shopping list." or "Home Assistant's Shopping List list. Ticking something off here ticks it off there."
- **Add row:** "Add something to buy" · **Add**. Then "4 to buy" with tick rows (✕ removes, own list only, with Undo), then "2 ticked off". A note at the foot (today's words, with "your other devices").
- Home Assistant's list is read fresh each time the tab opens ("Getting your shopping list…"); problems show in a card in plain words.

### 5.6 A recipe (`…Recipe.png`)

- **Top bar** (§4 #6). **Photo card** (or the tinted pot) with **Change photo** (menu: Take a photo · Pick a photo · Remove the photo, red). Under it: whose and where from ("Yours · From Dishes with Dee"), "Shared through Weeknights" in the accent, the description.
- **Facts:** Time · Effort · Serves with − and + (48dp; every amount scales; with no serves set: "This recipe doesn't say how many it serves, so amounts stay as written. Set it in Edit.").
- "Last cooked 2 weeks ago" (or "Not cooked yet") · **We cooked this** (once a day: "Added to your cooking history" / "Already in your cooking history today").
- **Ingredients · 8 | Method · 5 steps** switch on a phone; side by side on a tablet or sideways. Ingredients tick off (amounts bold, converted when Convert amounts is on); hold one to add just it to the shopping list; **Add to shopping list** button and "Just one thing? Press and hold it." Method: numbered steps, a "Start 10 min timer" chip for each time in a step.
- Then Notes, Nutrition per serve (when Show nutrition is on: "For one serve, as the recipe gives it. A guide only."), Where it's from (web links only open), Tags and books chips.
- **Pinned at the bottom:** **Start cooking** (accent) · **Add to plan** (outlined: pick a day, then the meal).
- **⋮:** Add to shopping list · We cooked this · Print or share as PDF · Share with someone, once · Share as text · Add to book (tick boxes and New book) · Make a copy of my own (not on view-only) · Delete (red, §4 #7).

### 5.7 Cooking (`…Cooking.png`)

- **Top bar:** ✕ ("Stop cooking") · the recipe's name, with "The screen stays on while you cook" under it when that's on · ⋮ (§4 #8). **Running timers** sit in the top bar: what it's for ("Step 2"), the countdown (tabular figures), Pause/Carry on, Stop; when done the card turns accent with "Time's up", **+1 min** and **Stop**.
- **Body:** progress segments, "STEP 3 OF 5", the step in big text with its times highlighted, **Start 10 min timer** (accent, the first; others outlined), **Change the time** / **Set a timer** and **Extra timer** ("How long?" minutes, decimals allowed). **For this step:** the ingredients the step names, scaled.
- **Bottom:** **Back** (outlined) and **Next step** / **Done** (accent), both 72dp tall. Done adds it to the cooking history and closes.
- **Messy hands** (§6.1).
- No steps: "No method yet." and Extra timer.

### 5.8 Add a recipe (`…Add a recipe.png`)

- **Top bar:** back · "Add a recipe". **From a website** card: "Paste a recipe link" box · **Paste** (fills from the clipboard; "There's no web link on the clipboard…") · the hint line · **Get it**. A link to the person's own network asks first: "That link is on your own network. Check it, then tap Get recipe."
- **Or bring it in another way:** Scan a cookbook · Paste text ("Paste the recipe here", **Sort it out**) · Write my own · Import a file — each with today's short line.
- Today's privacy line at the foot. A link shared from the browser lands here and starts at once.
- Failures: "Couldn't get that recipe" · "You can copy the recipe's text from the page and paste it in instead."; "That page doesn't have a recipe in it that the app can read."; "That isn't a web link."; files: "Couldn't open that file.", "That file is too big to bring in (200 MB at most).", "No recipes found in that file."

### 5.9 First open (one screen) (`…First open.png`)

- The icon, "Plenty Recipes", and: "Your recipes, plan and lists stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads or tracking. Only recipe links you give it are fetched from the web."
- **Start fresh** (main) · **Bring in a backup** (outlined) · **Join Plenty Connect** (outlined, with the one-colour Plenty Connect icon) · "Read the privacy policy" (opens `https://apps.plentysoftware.org/privacy/`, stays on the screen).
- Then "Use Plenty Connect?" if the phone already joined elsewhere (choosing Recipes and Meal plan), then the Recipes tab. Nothing else is asked: the shopping list asks on first use; notifications when the first timer starts; the camera when a photo is taken.

### 5.10 Screens kept as today (no picture)

- **Scan a cookbook:** Take photos / Pick photos / a PDF; book name ("Which book? Like Nan's recipe folder"); reading on the phone in the background with a notification and Stop ("Reading page 3 of 12"); results "3 ready · 1 to check", each recipe "8 ingredients · 5 steps" or "Check this", Leave this one out, Scan more pages, **Save 4 recipes** (pinned). Leaving asks **Keep for later** / **Throw away**; reopening a kept one asks **Carry on** / **Start a new one**.
- **Editor:** "New recipe" / "Edit recipe"; **Tidy view | Plain text | Next to scan** (with the scanned page above, tap for full size); boxes for name, a line about it, prep and cook minutes, serves, effort (Work it out / Easy / Medium / Weekend project), ingredients (one a line; "For the gravy:" is a heading), method (blank line between steps), notes, nutrition per serve, tags, books, web link; highlighted unsure lines ("Check 3 lines"); the tool row: Add a fraction · Change °F to °C · Cups → g · Split step · Heading. Save pinned (§4 #9).
- **Time's up** (ring screen, over the lock screen when allowed): the timer's name, **+1 min**, **Stop**.
- **Share with someone, once:** `plenty-ui`'s Send once (QR code over Wi-Fi, or another app).
- **Share** (a recipe or book): `plenty-ui`'s share sheet (private, the household, chosen people with can edit / view only).

## 6. The new things in this release

Build after the rest checks out (§13).

### 6.1 Cooking with messy hands
- Back and Next are 72dp tall (drawn).
- **Tap the step:** a tap on the right half of the step text goes to the next step, the left half back. With TalkBack on, the tap halves are off (TalkBack uses the Back and Next buttons). No swiping turns off swipes only, not taps.
- **Swipe** left or right for next and back, unless Accessibility › No swiping is on.
- **Volume keys:** volume down is next, volume up is back, only on this screen and only while no timer is ringing (then they quieten it as usual). A ⓘ in Timer settings explains it.
- **Bigger step text:** ⋮ › Text size (Normal / Large / Larger), remembered on this phone.
- Keep the screen on stays on by default.

### 6.2 Quick picks: "Not cooked lately"
Replaces Favourites in Quick picks (Favourites is already a chip in the top bar). Tap: the Recipes list sorted by Not cooked lately, without changing the saved sort.

### 6.3 Icon shortcuts
Hold the icon: **Add a recipe** (`add`) · **This week's plan** (`plan`) · **Shopping list** (`shop`, shown only when the Shop tab is on; otherwise opens Settings › Shopping list). Shell (Kotlin), opening the app at a place (`plenty_shell`).

### 6.4 Running-timer notification buttons
The "Running timers" notification shows each timer with **Pause** (or **Carry on**), **+1 min** and **Stop**. One timer: its own buttons; several: "3 timers running" and the soonest's buttons. Ringing keeps **+1 min** and **Stop**.

### 6.5 Meals on the plan (a setting)
Settings › Recipes and meal plan › **Meals on the plan**: tick boxes Breakfast (off) · Lunch (on) · Dinner (on, can't be turned off) · Other (on). Uses today's keys `plan_breakfast`, `plan_lunch`; new keys `plan_other` (true). Which meal? offers only the ticked ones; meals already planned in a hidden slot still show.

### 6.6 All ingredients while cooking
Cooking › ⋮ › **All ingredients**: a sheet-free sub-screen (back arrow) with the scaled list, tick boxes kept from the recipe screen.

## 7. Settings

### 7.1 The main page (`Designs/20261214 Plenty Recipes Settings main page.png`)

Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back, "Settings", search bar. Header card: icon, **Recipes**, "Your recipes, meal plan and cooking timers." No words under rows; accent icons; › on rows that open a page.

1. **Plenty Connect** (Plenty Connect logo) · **Other ways to sync** (sync)
2. **Your data** (data) · **Backups** (backup) · **Recycle bin** (bin)
3. **Recipes** (label): **Recipes and meal plan** (recipes) · **Shopping list** (basket) · **Cooking history** (history)
4. **Notifications** (bell)
5. **Permissions** (shield)
6. **Look and feel** (label): **Make it yours** (paintbrush) · **Accessibility** · **Language and region** (globe) · **Format** (ruler)
7. **Privacy and security** (lock)
8. ~~Advanced~~: none
9. **Help and About** (label): **Help** · **Send feedback** (outline bubble) · **About**

The app's own icons (recipes, basket, history, books, plan) are converted from today's drawables by Plenty Core's `tools/icons/convert.py --from … rc` or redrawn on the 24 grid, 2 wide, round ends.

### 7.2 Recipes and meal plan (`…Settings Recipes and meal plan.png`)
Header: "Recipes and meal plan" · "How recipes are shown, and who sees the meal plan."

| Section | Row | Values · default | Key | ⓘ |
|---|---|---|---|---|
| Recipes | Serves, for new recipes | 1 to 12 · **4** | `default_serves` | today's words |
| | Sort recipes by | Newest first / A to Z / Quickest first / Not cooked lately · **Newest first** | `sort` (`recent`, `az`, `quick`, `cooked`) | — |
| | Convert amounts | switch · **off** | `convert` | today's words |
| | Show nutrition | switch · **on** | `show_nutrition` | today's words |
| Meal plan | Meals on the plan (new) | tick boxes · **Lunch, dinner, other** | `plan_breakfast`, `plan_lunch`, `plan_other` | "Which meals each day has on the plan." |
| | Share the meal plan with the household | switch · **on** | `family_plan` | today's words |
| | note | "The week starts on the day set in Settings › Format." | | |
| Coming later | note | today's Restock pantry words | | |

### 7.3 Shopping list (`…Settings Shopping list.png`)
Header: "Shopping list" · today's line.
- Where things go (Home Assistant / Plenty Recipes' own list; `mode`, "" until first chosen) · Shop tab (switch; `tab`, and `tab_for_ha` while Home Assistant) · Shop tab shows (Home Assistant's list / Plenty Recipes' own list; `tab_shows`; only with Home Assistant and the tab on).
- **Home Assistant:** the note (server or no server) · Home Assistant list (`ha_list`, `ha_list_name`) · Connect Home Assistant here / Change Home Assistant (address and long-lived token; the dialog's words as today) · Disconnect Home Assistant (red, only when connected) · About Restock.
- **Plenty Recipes' own list:** the note ("…your other devices…") · Empty this list (red, the count; behind a Plenty dialog).

### 7.4 Notifications (`…Settings Notifications.png`)
Header: "Notifications" · today's line. **Timers:** Sound (Kitchen timer beep / Your phone's alarm sound; `sound`) · Hear it (plays for a few seconds on the alarm volume; "Playing: …") · Vibrate (`vibrate`, on) · Keep ringing (Until I stop it / 1 / 5 / 10 minutes; `ring_for`, 0) · Show over the lock screen (`lock_screen`, on) · Keep the screen on while cooking (`screen_on`, on) · the note. **Android:** Notification settings.

### 7.5 The shared pages, as they apply here
- **Plenty Connect:** what syncs: Recipes · Meal plan; Sync now; the "wasn't kept" messages (today's words, `rc_sync_*`).
- **Other ways to sync:** Sync with another device · Sync through a folder (`plenty-sync`, with photos as files; the shopping list travels only this way).
- **Your data:** Choose what to export / import (tick boxes: **Recipes and photos · Books · Meal plan · Cooking history · Shopping list (this app's own) · Settings · Plenty Connect details**) · Transfer between devices · the app's own format and the other apps' imports (§9) · On this phone: What's stored · Reset all settings (red).
- **Backups:** Plenty Core's: daily or weekly to a folder, the backup password, newest 8, a locked copy on Plenty Connect (8 MB or less; most recipe collections with photos will be bigger, so the folder is the usual place).
- **Recycle bin:** deleted recipes (with photos and pages), 30 days.
- **Permissions:** Notifications · Alarms (Android 12 only) · Full-screen alerts · Do Not Disturb access · Camera, each with today's reason; the photos and internet notes under them.
- **Make it yours:** §4 #15. Widgets: Add the Today widget (today's words, and the by-hand line when the launcher can't).
- **Privacy and security:** App lock · Hide from screenshots · **What leaves your phone** (today's `rs_privacy` words, "other devices") · Our promise.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #16.

## 8. Rules the engine must keep

- **Reading web pages:** https only; follow redirects safely and never into private, loopback or link-local addresses (an address on the person's own network is fetched only after they confirm it, §5.8); a size cap on the page and on each photo; read schema.org Recipe JSON-LD (one, a list, or a `@graph`), then microdata, as today; nutrition from `NutritionInformation`.
- **Ingredients:** today's parser is the guide: amounts with fractions and unicode fractions (½), ranges (2–3), units, the item; scaling keeps nice fractions; "2 eggs" and spoons never convert; headings end in a colon. Today's `ParsersTest.kt` cases become test vectors.
- **Convert amounts:** to Format's units (metric g, ml, °C or US cups, oz, °F); cups to grams only for the common ingredients in today's table; the recipe itself never changes. Australian cup 250 mL, tablespoon 20 mL where the recipe says so.
- **Times in steps:** "20 minutes", "1 hour 15 min", "1½ hours", "10–15 minutes" (the first number) each get a timer; today's `Durations` cases are vectors.
- **Effort when unset:** worked out from time, ingredient count and steps, as today (`guessEffort`).
- **Find:** "tomato" matches "cherry tomatoes", "tomato paste", "tinned tomatoes" (plural endings dropped), in ingredients or the name.
- **Timers:** exact alarms; ring on the alarm stream (through silent, and through Do Not Disturb when alarms are allowed there or DND access is given); survive a restart, a time change and an app update (`BOOT_COMPLETED`, `TIME_SET`, `MY_PACKAGE_REPLACED`); +1 min; ring for the chosen time; a foreground service while ringing.
- **Scanning:** read on the phone; split pages into recipes by headings and the ingredient/method pattern, as today; keep each recipe's pages; mark unsure lines (low confidence); save after each page so Android closing the app loses nothing.
- **Imports:** a 200 MB cap per file and an unpack budget across nested zips (zip bombs stop); photo names only ever as the app makes them (`isSafeName`); a bad recipe inside is skipped, not the import.

## 9. Data: what's kept, the takeover, sync, import and export

**What today's app keeps** (the takeover reads these once, checks them, and moves them into Plenty Core's store):

| Where | Holds | Kept? |
|---|---|---|
| `files/Recipes/recipes/<id>.json` | one recipe each (`v` 1: id, name, description, ingredients ("## " marks a heading), steps, notes, prepMinutes, cookMinutes, totalMinutes, serves, yield, effort, tags, books, sourceUrl, sourceName, photo, pages, favourite, created, modified, share, place, owner, viewOnly, unsure, remote, rev, dirty, nutrition) | Yes, every field, unknown ones too (rule 4) |
| `files/Recipes/photos/` | photos and scanned pages (`<hex>.jpg`, `h_<hash>.jpg`) | Yes |
| `files/Recipes/bin/` | deleted recipes and when | Yes, into Plenty Core's bin (keep the 30 days from the original date) |
| `files/Recipes/books.json` | name, kind (`mine`, `scanned`, `pdf`), pages, share | Yes |
| `files/Recipes/plan.json` | id, day (yyyy-MM-dd), slot (`breakfast`, `lunch`, `dinner`, `other`), recipeId, text, serves, from, remote, rev, dirty, was | Yes |
| `files/Recipes/history.json` | id, recipe, name, at, serves | Yes |
| `files/shopping_here.json` | the app's own list: id, name, done, added | Yes (this phone's; travels by other-device sync only) |
| `files/scan/` | a kept scan (`session.json`, `pages/`) | Yes: a kept scan must still be there |
| `files/recipes_photo_hashes.json`, `recipes_photo_sha.json`, `recipes_remote_deletes.txt` | sync bookkeeping | Carry across, or rebuild without re-uploading or doubling anything |
| prefs `plenty_recipes`, `plenty_recipes_shop`, `plenty_recipes_timer_settings` | the settings in §7 | Yes; `ha_url`, `told_restock` stay `phoneOnly` |
| the Home Assistant token (sealed with Keystore alias `plenty_recipes_ha_token`) | | Stays in the Keystore; the shell unseals it. Never exported |
| prefs `plenty_recipes_timers` | running timers | Carry across so a timer running during the update still rings |

- **Plenty Connect:** collections **`recipes`** and **`mealplan`**, record shapes unchanged (`bookShares` included); pull cursors `recipes-v1` and `mealplan-v1`; photos by hash. The shopping list on the server goes through the existing Home Assistant path (`todo` records, list name) only. Nothing changes on the server (Standard §19).
- **Other-device sync** (`PlentySync`): kinds `recipe`, `book` (ids `book.<name>`), `meal`, `shop`; photos as files; the same on-disk shape so a Kotlin phone and a Rust phone pair (Standard §19.3).
- **The app's own export:** `plenty-recipes-YYYY-MM-DD-HHmm.zip` (recipes, photos, books, plan, history), readable both ways: old files into the new app, new files into 0.20.4.
- **Imports:** Plenty Recipes zip · Mealie (JSON and zip) · Nextcloud Cookbook · Paprika (`.paprikarecipes`, gzipped JSON with the photo) · Tandoor (zip of zips) · schema.org JSON · PDF (to Scan) · plain text ("# Name", "## Ingredients", "## Method").
- **Exports besides the zip:** the recipe as text; PDF card (A4, "Made with Plenty Recipes · date"), the week with its list, a whole book.
- **Send once:** `PLENTYRECIPES1:` + the zip; plain text in.
- **Settings file:** the shared readable JSON; today's rules (`sort`, `mode`, `tab_shows`, `ha_list` `^todo\.[a-z0-9_]+$`, `sound`); add `plan_other` boolean.
- **Limits:** imports 200 MB; Send once's photo budget as today; Plenty Connect copy of backups 8 MB.

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:** Recipes (with Tonight, quick picks, the kept-scan card, book chip, select) · Find · Plan · Books · Shop (own list and Home Assistant's) · A recipe (phone and two panes) · Cooking · All ingredients · Time's up · Add a recipe · Paste text · Scan a cookbook (photos, picked photos, PDF; reading; results; keep for later) · Editor (Tidy, Plain text, Next to scan) · Add to book · Add a meal · Share and Send once · Cooking history · Recycle bin · First open · Settings and every page in §7.

**Features (from the listing, checked against the code):**
- [ ] From a link (share sheet or paste), with photo, ingredients, steps and nutrition
- [ ] Scan a cookbook or PDF on the phone, split into recipes with their pages, in the background, kept for later
- [ ] The editor: tidy boxes or plain text, unsure lines, fractions, °F to °C, cups to grams, split step, headings
- [ ] Find by ingredients (any or all), time and effort
- [ ] Cook step by step, timers from steps, extra timers, ringing through silent and Do Not Disturb, over the lock screen
- [ ] Meal plan by week, shared with the household, the week's shopping list
- [ ] Shopping list: names changed first; Home Assistant (server or app) or the own list on the Shop tab; Restock note
- [ ] Cooking history, last cooked, Not cooked lately sort
- [ ] Nutrition per serve
- [ ] PDF: recipe card, the week, a book
- [ ] Today widget
- [ ] Amounts in Format's units
- [ ] Tablets and sideways: tiles; ingredients beside the method
- [ ] Books: scanned, PDF, your own; imports from Mealie, Nextcloud Cookbook, Paprika, Tandoor
- [ ] Household sharing: private, household, chosen people (edit or view only); a recipe in a shared book is shared with it
- [ ] Share once: QR code over Wi-Fi or another app, photos included
- [ ] Sync with another device and through a folder
- [ ] Your data: tick-box export and import (settings too), Transfer between devices
- [ ] The shared look, connect and privacy pieces (Standard §8 to §11)
- [ ] For tinkerers: settings as readable JSON, What's stored
- [ ] Send feedback: email or GitHub
- [ ] **New:** messy-hands cooking (taps, swipes, volume keys, text size) · Not cooked lately quick pick · three icon shortcuts · timer notification buttons · Meals on the plan · All ingredients while cooking

**Permissions:** internet; notifications; exact alarm (`USE_EXACT_ALARM`, `SCHEDULE_EXACT_ALARM` to Android 12); full-screen intent; notification policy access; foreground service (special use for scanning, system exempted for ringing); boot completed; vibrate; wake lock; camera only when a photo is taken. Photos through Android's picker (no permission).

**Notifications:** Running timers (`timers`) · Timers going off (`ringing`) · Reading scanned pages (`scan`): "Reading your scanned pages", "Scan read: check your recipes", "Reading paused: open the scan to carry on". Keep the channel ids.

**Widget, shortcuts:** the Today widget (today's meals, tap one to open; "Nothing planned today. Tap to plan."), following Widget style; the three shortcuts (§6.3). No Quick Settings tile.

## 11. Crates

Candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline. Use Plenty Core's piece instead wherever it has one (rule 9).

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Reading text in scans (OCR) | `ocrs` (with `rten`) | MIT or Apache-2.0 | Decided: try first. Pure Rust. Compare on real cookbook pages (two columns, fractions, small type) against Tesseract through a crate (`leptess` or `tesseract`, wraps C++, Apache-2.0); pick on accuracy and speed and say which in the outline. Ship the English model inside the app (no downloads). |
| Web pages | `scraper` (on `html5ever`) | ISC / MIT or Apache-2.0 | JSON-LD scripts and microdata. Fetching through Plenty Core's network piece (https, safe redirects), else `ureq` with `rustls`. |
| PDF pages into pictures for scanning | `hayro` | MIT or Apache-2.0 | Pure Rust; if it can't draw real cookbook PDFs well, `pdfium-render` (wraps PDFium, say so). |
| Making PDFs (cards, week, book) | `krilla` | MIT or Apache-2.0 | Fonts embedded; A4. |
| Zips and gzip (export, imports, Send once) | `zip`, `flate2` | MIT / MIT or Apache-2.0 | Probably in Plenty Core already. |
| Photos (shrink, rotate, JPEG) | `image` | MIT or Apache-2.0 | |
| JSON | `serde`, `serde_json` | MIT or Apache-2.0 | In Plenty Core. |
| Dates (weeks, history) | `jiff` | MIT or Unlicense | If Plenty Core doesn't already pick one. |
| Ingredient parsing, units, cups to grams, step times, recipe splitting, Find | our own code | — | Small and specific. |
| Home Assistant (in-app) | our own code on the network piece | — | Four calls (`todo/add_item`, `get_items`, `update_item`, `remove_completed_items`). |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), if they aren't there by turn 6:**
1. `plenty-ui` **pinned Save** at the foot of a form screen (Warranty and To Do need it too).
2. `plenty-ui` **FAB menu**: + opening a short `PlentyMenu` above it (Books here; others will want it).
3. `plenty-ui` **selection top bar** for lists (count, actions, ⋮).
4. `plenty-shell` **timers**: exact alarms that ring on the alarm stream through DND, a ringing foreground service, a full-screen Time's up, boot/time/update re-arming, and notification action buttons (Clock needs all of this too: build it once).
5. `plenty-shell` **volume keys** handed to a screen that asks for them (Cooking; maybe Camera later).
6. `plenty-shell` **background job with progress notification and Stop** (scanning; Voice Recorder's transcription too).
7. **OCR in Plenty Core**, not in Recipes: Camera and Budget read text too (Standard §17 names all three), so the chosen crate lives behind one shared `ocr` piece.
8. `plenty-ui` **icons**: recipes, basket, history, books, plan, timer, camera, link, heart, share, edit, pause, stop, play (or converted per app).

**For the Plenty Connect chat:**
1. Nothing for the server: collections, records and the Home Assistant path stay as they are (Standard §19.1).
2. `apps.py` and the website listing at 0.21.0: add messy-hands cooking, the timer notification buttons, shortcuts and Meals on the plan to Recipes' feature list.
3. Standard §19.6: note Declan's exception for Plenty Recipes (new things in the rewrite release).
4. Standard §5.3: forms get one pinned Save at the bottom, no ✓ in the top bar (decided in three apps now).

## 13. Order of work

1. **Outline** to Declan (crates, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The engine:** the store and takeover reader, the ingredient parser, scaling, conversion, step times, effort, Find, with vectors from today's tests (`ParsersTest`, `UpdateTest`, `SyncPartsTest`, `PhoneSyncTest`, `Recipes0201Test`).
4. **Reading:** web pages, then imports (each format), then text, then OCR and scanning.
5. **Screens:** Recipes, Find, Plan, Books, Shop, a recipe, Cooking, Add, the editor, Scan.
6. **Timers** and ringing, then the cooking history.
7. **Shopping list:** own list, Home Assistant in the app, through the server.
8. **Settings**, every page in §7.
9. **Data:** the takeover (§9), export and import both ways, Backups, Transfer, Send once, PDFs.
10. **Sync:** Plenty Connect (records, photos, sharing, books), other-device and folder sync with a Kotlin phone.
11. **Shell:** the Today widget. **Check against the inventory (§10)** with every check green.
12. **The new things** (§6).
13. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was, with easier cooking for messy hands (tap or swipe the step, or use the volume keys), buttons on running timers, shortcuts from the icon, and a choice of which meals show on the plan." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for the engine (every example in §8 and today's tests as vectors), each import format (a sample file of each in `testdata/`), the takeover, and export and import both ways.
- **Build, screens** (all six); read every screenshot, because this is a first release on Plenty Core. The screens check must open a recipe, Cooking, Add, the editor, Scan, Shop (on), Cooking history and the bin, which today's run never reaches.
- **Household check**, debug and release: recipes with photos, a shared book, the plan (household and private), deletes, a Kotlin phone alongside a Rust phone on the same account; nothing doubles (today's 0.3.1 doubled-meal case is a vector).
- **Takeover test:** install 0.20.4; add recipes with photos and scanned pages, books (one shared), the plan, history, the own shopping list, Home Assistant connected in the app, a kept scan, a running timer, changed settings, items in the bin; update; everything is there, the timer still rings, Home Assistant still works without re-entering the token, nothing re-uploads.
- **Timers:** ring on silent; through Do Not Disturb with DND access; over the lock screen; after a reboot; +1 min; Keep ringing limits.
- **Accessibility:** every icon spoken; 48dp; contrast in all three themes (the accent text on dark is the lighter tint `plenty-ui` picks); largest text with nothing cut off; Cooking's tap halves announced as Back and Next.

## 15. Still open

- **OCR crate:** `ocrs` or Tesseract, after testing on real pages (§11).
- **PDF drawing crate:** `hayro` or `pdfium-render`, after testing on real cookbook PDFs.
- **Make it yours extras** (Style, Corners, Spacing): kept, as Plenty Core decided; Declan can drop them family-wide later.
- **"Phone" in pairing and Send once steps** ("Send to a phone nearby"): left as Plenty Core has them until a family decision says "device".

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Recipes/Handovers/`
- The updated card (`README.md`) → `/srv/plenty-inbox/4-Apps/Recipes/README.md` (replacing the old one)
- The pictures → `/srv/plenty-inbox/4-Apps/Recipes/Designs/`
- `20261212 Plenty Recipes rewrite handover 1.1.0.md` → `/srv/plenty-inbox/9-Old/`

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty Recipes Recipes tab.png` | Recipes: search only here, chips, Tonight, Not cooked lately, cards, the pill in the app colour (§5.1) |
| `20261214 Plenty Recipes Find.png` | Find, no search bar (§5.2) |
| `20261214 Plenty Recipes Plan.png` | Plan with ⋮ for the week's PDF (§5.3) |
| `20261214 Plenty Recipes Books.png` | Books with the + menu open (§5.4) |
| `20261214 Plenty Recipes Shop.png` | Shop titled by its tab, ⋮ (§5.5) |
| `20261214 Plenty Recipes Recipe.png` | A recipe with the normal top bar (§5.6) |
| `20261214 Plenty Recipes Cooking.png` | Cooking: timer in the bar, big Back and Next, no cog (§5.7) |
| `20261214 Plenty Recipes Add a recipe.png` | Add a recipe (§5.8) |
| `20261214 Plenty Recipes First open.png` | First open, one screen (§5.9) |
| `20261214 Plenty Recipes Settings main page.png` | The main page in its fixed order with Plenty Core's icons (§7.1) |
| `20261214 Plenty Recipes Settings Recipes and meal plan.png` | A sub-page with Meals on the plan (§7.2) |
| `20261214 Plenty Recipes Settings Shopping list.png` | Shopping list (§7.3) |
| `20261214 Plenty Recipes Settings Notifications.png` | Timers on Notifications (§7.4) |
