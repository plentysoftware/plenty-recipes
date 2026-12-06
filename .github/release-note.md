**What's new in 0.20.0 (beta)**

Plenty Recipes is now a beta, along with every Plenty app and Plenty Connect 0.20.0. For the new server features, update your Plenty Connect server to 0.20.0 too.

- **Sync with your other phone.** Settings › Plenty Connect › **Other ways to sync**: pair your two phones once with a QR code and your recipes (with their photos), books, meal plan and Plenty Recipes' own shopping list stay in step over your Wi-Fi, encrypted, with no server. Or sync through a folder both phones can reach, locked with a password. Recipes kept on this phone only stay here.
- **Share with someone, once.** On a recipe, ⋮ › **Share with someone, once**, or a whole book from its ⋮ on Books: to a phone nearby with a QR code, or through another app.
- **Settings in the same order as every Plenty app.** Plenty Connect first, then Your data, Backups and the Recycle bin, then Recipes' own settings, Notifications (how cooking timers ring is here now), Permissions, Make it yours (the Today widget is here now), Accessibility, Language and region, Format, Privacy and security, and Help, Send feedback and About.
- **Permissions** has its own page: each permission, what it's for, whether it's allowed, and a tap to allow it. Cooking timers still ring through Do Not Disturb: its row is on this page.
- **Send feedback** now offers to email Plenty Software (no GitHub account needed) or report on GitHub, so the separate Email support row is gone.
- **Convert amounts** (Settings › Recipes and meal plan) uses your units from Settings › Format: metric or US, °C or °F. If you'd picked the other kind of units before, Format is set to match.
- **The week on Plan starts on the day set in Settings › Format.**
- **Taking a photo** now asks for the camera first, so it works on every phone.
- **The same look everywhere**: menus, pickers and questions look like the rest of the Plenty apps, text box hints are easier to read, and buttons and chips are easier to tap.
- **Your settings travel with you**: Plenty Recipes' own settings (sort order, shopping list, timers) now go in your settings file and when you move to a new phone. The Home Assistant token never does.

**Privacy and security**

- A recipe from someone else can't point its photo at a file outside the app's photos folder, and its "source" link only opens web pages.
- A plain http recipe link to a site out on the internet is fetched over https. Home Assistant over plain http is checked to still be on your home network every time, before the token is sent.
- Other apps can only open Settings at its first page.

**With a Plenty Connect 0.20.0 server:** removing a recipe's nutrition now removes it on your other phones too, and shopping items show in the web page's shopping view. A server that's full, or a recipe too big for it, now says so in plain words.

**What this does to data already here and on your server:** nothing is deleted. Each of your recipes goes up to your server once more after updating.
