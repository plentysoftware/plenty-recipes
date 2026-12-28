# Household check: org.plentysoftware.recipes.debug

## Problems

- The Plenty Connect app didn't join the test household
- Reinstall: the new install didn't get a device of its own (it would write over the old install's things)
- Leave and join again: the app wasn't joined to Plenty Connect after the reinstall (its Plenty Connect page offers to join)
- screenshots allowed in org.plentysoftware.recipes.debug before its first start (run-as)

Screen: normal, 1080x2400, text 1x (set up by the workflow)


## Plenty Connect app first


- screenshots allowed in org.plentysoftware.connect.debug before its first start (run-as)

![Plenty Connect app: didn't join](shots/001-plenty-connect-app-didn-t-join.png)  
Plenty Connect app: didn't join


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: main screen](shots/003-light-main-screen.png)  
light: main screen

![light: tab Recipes](shots/004-light-tab-recipes.png)  
light: tab Recipes

![light: tab Find](shots/005-light-tab-find.png)  
light: tab Find

![light: tab Plan](shots/006-light-tab-plan.png)  
light: tab Plan

![light: tab Books](shots/007-light-tab-books.png)  
light: tab Books

![light: tab Shop](shots/008-light-tab-shop.png)  
light: tab Shop

![light: top bar More](shots/009-light-top-bar-more.png)  
light: top bar More

![light: settings](shots/010-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/011-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect](shots/012-settings-plenty-connect-join-plenty-connect.png)  
Settings > Plenty Connect > Join Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect](shots/013-settings-plenty-connect-join-plenty-connect-yes-use-plenty-c.png)  
Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:A72dk8lnlVQ6kQRqBoSXLlfEa7z9rAVFBFf_IsXpmI8805DjiQ", "dev_tJGu7AVX.", "removed", null], ["s1:dS0a9MY269CZZ3KHEkHm5QU7Vx8-q1n8Xnv5rZqGeznaVbEn9NU", "dev_PHdhIDaQ.", "on", null], ["s1:wpeB3lCYdDteVB-0K6PTL42aJxVMYA8efyrZG2_WzwEBbZXOQ23V91EqgXvMCl-nZggcvwW9", "dev_V5NVO6a8.", "on", null]], "records": {"recipes": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}, "mealplan": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}}}

- screenshots allowed in org.plentysoftware.recipes.debug before its first start (run-as)

![reinstalled: first open 1](shots/014-reinstalled-first-open-1.png)  
reinstalled: first open 1

- uninstalled and installed again: {"devices": [["s1:A72dk8lnlVQ6kQRqBoSXLlfEa7z9rAVFBFf_IsXpmI8805DjiQ", "dev_tJGu7AVX.", "removed", null], ["s1:dS0a9MY269CZZ3KHEkHm5QU7Vx8-q1n8Xnv5rZqGeznaVbEn9NU", "dev_PHdhIDaQ.", "on", null], ["s1:wpeB3lCYdDteVB-0K6PTL42aJxVMYA8efyrZG2_WzwEBbZXOQ23V91EqgXvMCl-nZggcvwW9", "dev_V5NVO6a8.", "on", null]], "records": {"recipes": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}, "mealplan": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}}}

![reinstalled: main screen](shots/015-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/016-plenty-connect-page.png)  
Plenty Connect page

![Plenty Connect page: no Disconnect this app](shots/017-plenty-connect-page-no-disconnect-this-app.png)  
Plenty Connect page: no Disconnect this app
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries shopping list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): from the old phone, a plain one, a WAV meeting with a description, transcript and markers, a FLAC
  song idea and a 41 MB WAV lecture (sent in pieces); one from the work phone; and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.35.5 on port 8787, data in /data
```
