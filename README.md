<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Recipes icon">
</p>

<h1 align="center">Plenty Recipes</h1>

<p align="center">
  <strong>What's for dinner, and what to buy.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-recipes/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-recipes?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-recipes/releases"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://plentysoftware.org/apps/recipes/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-recipes"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://plentysoftware.org/apps/recipes/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://plentysoftware.org/apps/recipes/shots/1.webp" width="200" alt="Plenty Recipes: main screen">
  <img src="https://plentysoftware.org/apps/recipes/shots/2.webp" width="200" alt="Plenty Recipes: Find, tab 2 of 4">
  <img src="https://plentysoftware.org/apps/recipes/shots/3.webp" width="200" alt="Plenty Recipes: Plan, tab 3 of 4">
  <img src="https://plentysoftware.org/apps/recipes/shots/4.webp" width="200" alt="Plenty Recipes: Books, tab 4 of 4">
</p>

Plenty Recipes keeps the family's recipes together: saved from a link, scanned from a cookbook, pasted from a message or written yourself. Find something by what's in the fridge, the time you have or how much effort you feel like, plan the week's meals, and cook with timers that ring like an alarm. It can share everything with your household through your own Plenty Connect server. Rebuilt in Rust from 0.21.0.

> **Beta.** Plenty Recipes is in beta (versions 0.x; the badge above shows the newest). It works and people use it every day, but expect the odd rough edge, and back up anything important. Releases are marked "(beta)".
>
> **0.22.0 (beta), released 19 Dec 2026:** on Plenty Core 0.33.0, the same shared code as every other Plenty app.

## What it does

- **From a link**: Share a recipe page from your browser (or paste the link) and it's saved with its photo, ingredients and steps.
- **Scan a cookbook**: Photograph page after page, or bring in a PDF: every recipe is read on the phone and split out on its own, with its page kept beside it. A long scan carries on in the background and can be kept for later.
- **A real editor**: Tidy boxes or one page of plain text, highlighted lines the scan wasn't sure of, fractions, °F to °C and cups to grams.
- **Find**: By ingredients (tomato finds tomato pasta, bruschetta and shakshuka), by the time you have, and by effort.
- **Cook**: Step by step, big and clear, with a timer button on every step that has a time in it. Timers ring through silent and Do Not Disturb, with Pause, +1 min and Stop on the notification. With messy hands: tap either half of the step, swipe, or use the volume keys; and make the text bigger.
- **Meal plan**: The week at a glance, shared with the household, and the week's shopping list added up.
- **Shopping list**: Send a recipe's ingredients (or the whole week's) to your shopping list, changing each name first so it matches what you buy. It goes to Home Assistant's shopping list (through your Plenty Connect server, or straight from the app), where Restock picks it up too, or to a list in the app on its own Shop tab.
- **Cooking history**: "We cooked this" (or finishing a recipe step by step) keeps a log; each recipe shows when it was last made, and you can sort by what you haven't cooked lately.
- **Nutrition per serve**: Filled in from recipe pages that give it, or typed in yourself.
- **Print or share**: A clean A4 card of a recipe, the week's plan with its shopping list, or a whole book, as a PDF.
- **Shortcuts**: Hold the icon for Add a recipe, This week's plan and Shopping list.
- **Today widget**: Today's meals on your home screen; tap one to open the recipe.
- **Amounts your way**: As written, or converted to your units from Settings › Format: metric (g, ml, °C) or US (cups, oz, °F), without changing the recipe.
- **Tablets and sideways**: Recipes, plan days and books as tiles, and a recipe's ingredients beside its method.
- **Books**: Scanned cookbooks, PDF books and your own collections, with Mealie, Nextcloud Cookbook, Paprika and Tandoor imports.
- **Household sharing**: Recipes, whole books and the plan on your household server: private, the whole household, or just some people, each able to edit or only view. A recipe added to a shared book is shared with it.
- **Share with someone, once**: send a recipe or a whole book to a phone nearby with a QR code (over Wi-Fi), or through another app, no server needed.
- **Your other phone**: keep your recipes (with their photos), books, meal plan and shopping list in step with your other phone without a server (paired once with a QR code, encrypted, over Wi-Fi), or through a folder you both sync (Settings › Plenty Connect › Other ways to sync).
- **Plenty Connect**: sync and back up with your household's own server, over an encrypted link. Scan its QR code once and every Plenty app on the phone can join; an app installed later says Welcome back and joins with a tap. Syncs every 15 minutes (or as often as you pick) and a few seconds after you change something.
- **Your data**: export and import with tick boxes for exactly what goes in (your settings file too), and moving to a new phone by QR code over Wi-Fi.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, date format, light, dark or true black, text size, contrast and more.
- **Privacy and security**: App lock (fingerprint, PIN or pattern) and Hide from screenshots.
- **For tinkerers**: save your settings as a readable JSON file (Your data › Choose what to export), bring them into another phone, and see exactly what the app stores (Your data › What's stored).
- **Send feedback**: email support (no account needed) or open a GitHub issue, whichever suits you.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://plentysoftware.org/apps/recipes/](https://plentysoftware.org/apps/recipes/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Recipes. |
| **Obtainium** | [Add Plenty Recipes to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-recipes), or add `https://github.com/plentysoftware/plenty-recipes`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-recipes/releases). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Recipes

<details>
<summary><b>How do I save a recipe from a website?</b></summary>

Share the page from your browser to Plenty Recipes (or paste the link): it's saved with its photo, ingredients and steps. Only links you give it are fetched from the web.

</details>

<details>
<summary><b>How do I scan a cookbook?</b></summary>

Choose **Scan a cookbook** and photograph page after page, or bring in a PDF. Every recipe is read on your phone (nothing is uploaded) and split out on its own, with its page kept beside it. A long scan carries on in the background. Lines it wasn't sure of are highlighted: check them against the page.

</details>

<details>
<summary><b>Will timers ring if my phone is on silent?</b></summary>

Yes: cooking timers ring like an alarm, through silent and Do Not Disturb. Use **Try the sound** in settings to hear it.

</details>

<details>
<summary><b>How do I share recipes and the meal plan with my family?</b></summary>

Join Plenty Connect. Each recipe can be private, for the whole household, or some people (each able to edit or only view). Turn on the family meal plan in settings and everyone sees what's for dinner and can add meals.

</details>

<details>
<summary><b>How do I share a whole book?</b></summary>

On the **Books** tab, tap **⋮** on the book and **Share book**. Pick the household or some people, each able to edit or only view. Every recipe of yours in the book is shared that way too, as well as however it's shared on its own, and so is any recipe you add to the book later. A recipe that was on this phone only moves to your account so it can be shared. Unshare the book and its recipes go back to their own sharing.

</details>

<details>
<summary><b>How does the shopping list work?</b></summary>

On a recipe, tap **Add to shopping list** under the ingredients (or press and hold one ingredient, or use the week's **List** button on Plan). Each thing shows with its name ready to change: call it what you call it in the shop or in Restock ("Frozen peas and corn", not just "peas and corn"), untick anything you have, and tap **Add to shopping list**.

The first time, it asks where your list lives:

- **Home Assistant**: things go on Home Assistant's Shopping List (or another to-do list you pick). With Plenty Connect and Home Assistant set up on the server, it goes through the server and Plenty To Do shows it too. Without a server, connect Home Assistant in **Settings > Shopping list** with its address and a long-lived access token.
- **Plenty Recipes' own list**: a Shop tab appears at the bottom. This list stays on this phone: it isn't backed up or synced.

Change it any time in **Settings > Shopping list**, where you can also turn the Shop tab on to see Home Assistant's list in the app.

</details>

<details>
<summary><b>Does it send the shopping list to Restock?</b></summary>

Yes, through Home Assistant: Restock picks up what's added to Home Assistant's shopping list. Finding recipes from what's in your Restock pantry is planned.

</details>

<details>
<summary><b>How do I keep track of what we've cooked?</b></summary>

Tap **We cooked this** on a recipe, or tap **Done** at the end of cooking step by step. Each recipe shows when it was last made, **Settings > Cooking history** lists everything (tap ✕ to take one out), and **Sort > Not cooked lately** brings back old favourites. The history is kept with your recipes and in your backups.

</details>

<details>
<summary><b>How do I print a recipe or the week's plan?</b></summary>

On a recipe, tap **⋮ > Print or share as PDF**. On Plan, tap the PDF button at the top for the week (with its shopping list). On Books, **⋮ > Print or share as PDF** makes the whole book. Choose **Print** (Android's printing can also save a PDF) or **Share**.

</details>

<details>
<summary><b>How do I add the Today widget?</b></summary>

**Settings > Recipes and meal plan > Add the Today widget**, or press and hold your home screen, tap **Widgets** and find Plenty Recipes. It shows today's meals from your plan; tap one to open its recipe.

</details>

<details>
<summary><b>Can I bring my recipes from another app?</b></summary>

Yes: Mealie, Nextcloud Cookbook, Paprika and Tandoor exports, a PDF, or a Plenty Recipes backup.

</details>

<details>
<summary><b>Can it convert cups and °F?</b></summary>

Yes. Turn on **Settings > Recipes and meal plan > Convert amounts** and every recipe shows in your units from **Settings > Format** (metric: g, ml, °C, or US: cups, oz, °F) without changing it. In the editor you can also turn cups into grams for common ingredients and °F into °C for good.

</details>

<details>
<summary><b>What permissions does it need?</b></summary>

What cooking timers need: notifications, alarms (to ring on time), full-screen alerts (Time's up over the lock screen) and, if you like, Do Not Disturb (to ring through it). The camera only when you take a photo. **Settings > Permissions** shows each one, what it's for, and lets you allow it. Photos need no permission: you pick them one at a time with Android's photo picker.

</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://plentysoftware.org/apps/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Two phones of your own can also stay in step with no server at all (**Settings › Plenty Connect › Other ways to sync**). Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://plentysoftware.org/apps/#install), F-Droid updates them for you. If you installed by hand from GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.20.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, your other phone if you pair them, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Your data › Choose what to export**: tick what goes in (your data, your settings, your Plenty Connect details) and save one file, locked with a password if you like. Keep it somewhere safe, like a USB stick or a cloud folder. **Settings › Backups** makes automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Your data › Move to a new phone**, and follow the steps on both phones. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file with **Choose what to export** on the old phone and bring it in with **Choose what to import** on the new one.

</details>

<details>
<summary><b>Can my two phones stay the same without a server?</b></summary>

Yes. In **Settings › Plenty Connect › Other ways to sync**, choose **Sync with your other phone** on both phones and scan the code one shows with the other (check both show the same six numbers). After that they stay in step whenever they're on the same Wi-Fi, encrypted from phone to phone. The last change wins, and something deleted on one phone goes to the other's recycle bin. **Sync through a folder** does the same through a folder both phones can see (a USB stick, Syncthing, a cloud folder), locked with a password. Each app's page says what it keeps in step.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Choose what to import**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in **Settings › Recycle bin** (some apps have it in their menu too): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup (in **Settings › Backups**), so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, **Share with someone** sends one thing to a phone nearby with a QR code, or through any app.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>An app asks me to join again</b></summary>

From version 0.20.0 the link between phone and server must be encrypted, and phones that joined before Plenty Connect 0.2.0 can't do that. Scan a new code (the server's **Add a device**, or **Join all my apps** in the Plenty Connect app) and everything carries on: nothing on the phone or the server is lost.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Plenty Connect** (with **Other ways to sync**), **Your data**, **Backups** and the **Recycle bin**, then the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region**, **Format**, **Privacy and security**, and **Help**, **Send feedback** and **About**. An app with real technical settings has **Advanced** just before Help; rows an app has nothing for aren't there (Plenty Calculator has no Plenty Connect). **Search settings** at the top finds any setting.

</details>

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>What does the Permissions page show?</b></summary>

**Settings › Permissions** lists every permission the app uses, what it's for in plain words and whether it's allowed. Tap one to allow it, or to open Android's page for it. **App permissions** at the bottom opens all of them in Android's settings.

</details>

<details>
<summary><b>Where are units, dates and the 12 or 24-hour clock?</b></summary>

**Settings › Format**: units and measurements, currency, how dates are written, 12 or 24-hour time and the first day of the week. Each starts from your region (**Settings › Language and region**), and you can change any of them. They're the same setting in every Plenty app.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick only **Settings**, then bring the file in on the other phone with **Choose what to import**. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset all settings** (**Your data › On this phone**) puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's **Settings › Permissions**, allow notifications and **Alarms and reminders** if it lists them, and set battery use to **Unrestricted**. [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into **Settings › Send feedback** (email Plenty Software, or report it on GitHub) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

**Settings › Send feedback**: **Email Plenty Software** (no account needed; tick the box to add the app and Android versions and the phone's model, and it shows exactly what goes in), or **Report on GitHub** (needs a GitHub account; everyone can see it). Or email [support@plentysoftware.org](mailto:support@plentysoftware.org) yourself. Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-recipes/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

Plenty Recipes is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev)). GitHub Actions builds every APK (`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-recipes
cd plenty-recipes
cargo test --workspace
(cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
sh plenty-core/tools/ocr-models.sh android/app/src/main/assets
./gradlew -p android assembleDebug
```

## Credits

- [ocrs](https://github.com/robertknight/ocrs) and [RTen](https://github.com/robertknight/rten), by Robert Knight (MIT or Apache-2.0): reading scanned pages on the phone.
- [Ocrs models](https://github.com/robertknight/ocrs-models) by Robert Knight (CC BY-SA 4.0, trained on the HierText dataset by Google Research): built into the app, checked against their SHA-256.

Every library it uses, with its licence: [the credits page](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, and on your own Plenty Connect server if you join one.

What Plenty Recipes reaches over the network, and nothing else:

- **Recipe links you give it**, and their photos. A page out on the internet can't send the phone on to an address on your home network, and a link another app sends in is only fetched straight away when it's out on the internet.
- **Your own Plenty Connect server**, if you join one, over its encrypted link.
- **Your other phone**, only if you pair it (Other ways to sync): straight to it on your Wi-Fi, encrypted, or through a sync folder you pick (locked with a password).
- **Home Assistant**, only if you use it for the shopping list: through your Plenty Connect server, or straight from the app with an address and a long-lived access token. That token is sealed with a key in the phone's keystore and is never in backups, exports, settings files or anything sent to the server or another phone. Plain http is only allowed for addresses on your home network (or Tailscale, or .local), and a name is checked to still point there each time. A recipe link given as plain http to a site out on the internet is fetched over https.

Scans and PDFs are read on the phone. Photos are picked one at a time with Android's photo picker, so the app never sees the rest of your photos. Plenty Recipes' own shopping list stays on the phone, and your other phone if you pair them (not backed up, and not on Plenty Connect). Your cooking history goes in your backups with your recipes. Only a PDF card you choose to print or share, the camera's photo and a scanned page opened in the photo viewer can ever be handed to another app.

## Part of Plenty Apps

<p align="center"><a href="https://plentysoftware.org/apps/"><img src="https://plentysoftware.org/apps/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://plentysoftware.org/apps/talk/"><img src="https://plentysoftware.org/apps/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://plentysoftware.org/apps/phone/"><img src="https://plentysoftware.org/apps/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://plentysoftware.org/apps/messages/"><img src="https://plentysoftware.org/apps/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://plentysoftware.org/apps/contacts/"><img src="https://plentysoftware.org/apps/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://plentysoftware.org/apps/calendar/"><img src="https://plentysoftware.org/apps/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://plentysoftware.org/apps/notes/"><img src="https://plentysoftware.org/apps/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://plentysoftware.org/apps/to-do/"><img src="https://plentysoftware.org/apps/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://plentysoftware.org/apps/clock/"><img src="https://plentysoftware.org/apps/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://plentysoftware.org/apps/calculator/"><img src="https://plentysoftware.org/apps/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://plentysoftware.org/apps/voice-recorder/"><img src="https://plentysoftware.org/apps/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://plentysoftware.org/apps/wallet/"><img src="https://plentysoftware.org/apps/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://plentysoftware.org/apps/music/"><img src="https://plentysoftware.org/apps/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://plentysoftware.org/apps/files/"><img src="https://plentysoftware.org/apps/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://plentysoftware.org/apps/weather/"><img src="https://plentysoftware.org/apps/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://plentysoftware.org/apps/warranty/"><img src="https://plentysoftware.org/apps/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://plentysoftware.org/apps/gallery/"><img src="https://plentysoftware.org/apps/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://plentysoftware.org/apps/mail/"><img src="https://plentysoftware.org/apps/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://plentysoftware.org/apps/maps/"><img src="https://plentysoftware.org/apps/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://plentysoftware.org/apps/plants/"><img src="https://plentysoftware.org/apps/brand/icons/plants.svg" width="52" alt="Plenty Plants" title="Plenty Plants"></a> <a href="https://plentysoftware.org/apps/camera/"><img src="https://plentysoftware.org/apps/brand/icons/camera.svg" width="52" alt="Plenty Camera" title="Plenty Camera"></a> <a href="https://plentysoftware.org/apps/budget/"><img src="https://plentysoftware.org/apps/brand/icons/budget.svg" width="52" alt="Plenty Budget" title="Plenty Budget"></a> <a href="https://plentysoftware.org/apps/connect/"><img src="https://plentysoftware.org/apps/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://plentysoftware.org/apps/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
