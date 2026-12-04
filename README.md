<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Recipes icon">
</p>

<h1 align="center">Plenty Recipes</h1>

<p align="center">
  <strong>What's for dinner, sorted.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-recipes/releases"><img alt="Testing version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-recipes?include_prereleases&label=testing&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-recipes/releases/latest"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://apps.plentysoftware.org/recipes/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-recipes"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://apps.plentysoftware.org/recipes/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://apps.plentysoftware.org/recipes/shots/1.webp" width="200" alt="Plenty Recipes: main screen">
  <img src="https://apps.plentysoftware.org/recipes/shots/2.webp" width="200" alt="Plenty Recipes: Find, tab 2 of 4">
  <img src="https://apps.plentysoftware.org/recipes/shots/3.webp" width="200" alt="Plenty Recipes: Plan, tab 3 of 4">
  <img src="https://apps.plentysoftware.org/recipes/shots/4.webp" width="200" alt="Plenty Recipes: Books, tab 4 of 4">
</p>

Plenty Recipes keeps the family's recipes in one place: saved from a link, scanned from a cookbook, pasted from a message or written yourself. Find something by what's in the fridge, the time you have or how much effort you feel like, plan the week's meals, and cook with timers that ring like an alarm. It can share everything with your household through your own Plenty Connect server.

> **Testing.** Plenty Recipes is in testing (versions 0.x; the badge above shows the newest). It works, but expect rough edges, and back up anything important. Releases marked "(testing)" may not have been tried on a phone yet.

## What it does

- **From a link**: Share a recipe page from your browser (or paste the link) and it's saved with its photo, ingredients and steps.
- **Scan a cookbook**: Photograph page after page, or bring in a PDF: every recipe is read on the phone and split out on its own, with its page kept beside it. A long scan carries on in the background and can be kept for later.
- **A real editor**: Tidy boxes or one page of plain text, highlighted lines the scan wasn't sure of, fractions, °F to °C and cups to grams.
- **Find**: By ingredients (tomato finds tomato pasta, bruschetta and shakshuka), by the time you have, and by effort.
- **Cook**: Step by step, big and clear, with a timer button on every step that has a time in it. Timers ring through silent and Do Not Disturb.
- **Meal plan**: The week at a glance, shared with the household, and the week's shopping list added up.
- **Tablets and sideways**: Recipes, plan days and books as tiles, and a recipe's ingredients beside its method.
- **Books**: Scanned cookbooks, PDF books and your own collections, with Mealie, Nextcloud Cookbook, Paprika and Tandoor imports.
- **Household sharing**: Recipes and the plan on your household server: private, the whole household, or just some people, each able to edit or only view.
- **Plenty Connect**: sync and back up with your household's own server, over an encrypted link. Scan its QR code once and every Plenty app on the phone can join; an app installed later says Welcome back and joins with a tap. Syncs every 15 minutes (or as often as you pick) and a few seconds after you change something.
- **Move your data**: back up to a folder you pick, or send it to another phone by QR code over Wi-Fi.
- **Make it yours** and **Accessibility**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, date format, light, dark or true black, text size, contrast and more.
- **Privacy and security**: App lock (fingerprint, PIN or pattern) and Hide from screenshots.
- **For tinkerers**: save your settings as a readable JSON file, bring them into another phone, and see exactly what the app stores.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://apps.plentysoftware.org/recipes/](https://apps.plentysoftware.org/recipes/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Recipes. |
| **Obtainium** | [Add Plenty Recipes to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-recipes), or add `https://github.com/plentysoftware/plenty-recipes`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-recipes/releases/latest). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Build

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-recipes
cd plenty-recipes
./gradlew :app:assembleFossDebug
```

## Credits

Built on [Tesseract OCR](https://github.com/tesseract-ocr/tesseract), [Tesseract4Android](https://github.com/adaptech-cz/Tesseract4Android), [Fossify Commons](https://github.com/FossifyOrg/Commons) and [Fossify Clock (its timers)](https://github.com/FossifyOrg/Clock). Thank you to everyone who made them.

| Also uses | Licence |
|---|---|
| [Tesseract OCR](https://github.com/tesseract-ocr/tesseract) | Apache-2.0 |
| [Tesseract4Android](https://github.com/adaptech-cz/Tesseract4Android) | Apache-2.0 |

And the libraries in every Plenty app (Android Jetpack, Material Components, Glide, ZXing and more): [every one, with its licence](https://apps.plentysoftware.org/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, and on your own Plenty Connect server if you join one.

## Part of Plenty Apps

<p align="center"><a href="https://apps.plentysoftware.org/"><img src="https://apps.plentysoftware.org/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://apps.plentysoftware.org/talk/"><img src="https://apps.plentysoftware.org/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://apps.plentysoftware.org/phone/"><img src="https://apps.plentysoftware.org/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://apps.plentysoftware.org/messages/"><img src="https://apps.plentysoftware.org/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://apps.plentysoftware.org/contacts/"><img src="https://apps.plentysoftware.org/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://apps.plentysoftware.org/calendar/"><img src="https://apps.plentysoftware.org/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://apps.plentysoftware.org/notes/"><img src="https://apps.plentysoftware.org/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://apps.plentysoftware.org/to-do/"><img src="https://apps.plentysoftware.org/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://apps.plentysoftware.org/clock/"><img src="https://apps.plentysoftware.org/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://apps.plentysoftware.org/calculator/"><img src="https://apps.plentysoftware.org/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://apps.plentysoftware.org/voice-recorder/"><img src="https://apps.plentysoftware.org/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://apps.plentysoftware.org/wallet/"><img src="https://apps.plentysoftware.org/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://apps.plentysoftware.org/music/"><img src="https://apps.plentysoftware.org/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://apps.plentysoftware.org/files/"><img src="https://apps.plentysoftware.org/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://apps.plentysoftware.org/maps/"><img src="https://apps.plentysoftware.org/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://apps.plentysoftware.org/connect/"><img src="https://apps.plentysoftware.org/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://apps.plentysoftware.org/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
