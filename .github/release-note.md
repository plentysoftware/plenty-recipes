**Plenty Recipes 0.21.0 (beta)**

Rewritten in Rust on Plenty Core. Everything is where it was, with easier cooking for messy hands (tap or swipe the step, or use the volume keys), buttons on running timers, shortcuts from the icon, and a choice of which meals show on the plan. Your recipes, photos, books, meal plan, cooking history, shopping list, a scan you kept, running timers and settings come across by themselves, and Home Assistant keeps working without typing the token again.

**New**

- **Cooking with messy hands:** tap the right half of the step for the next one and the left half to go back, swipe left or right, or use the volume keys (down for next, up for back; while a timer rings they quieten it as usual). Back and Next are bigger. **⋮ › Text size** makes the step Large or Larger.
- **All ingredients while cooking:** **⋮ › All ingredients** shows the whole list, scaled, with your ticks kept.
- **Buttons on running timers:** the Running timers notification has Pause (or Carry on), +1 min and Stop.
- **Shortcuts:** press and hold the icon for Add a recipe, This week's plan and Shopping list.
- **Meals on the plan:** Settings › Recipes and meal plan › Meals on the plan picks which meals each day has (breakfast, lunch, dinner, other).
- **Not cooked lately** is a quick pick on the Recipes tab.

**Changed to match the other Plenty apps**

- Search is on the Recipes tab only; Find has its own ingredient box.
- A recipe has the usual top bar (back, its name, Favourite, Share, Edit, ⋮), with its photo in a card under it and Change photo on the card.
- Deleting a recipe moves it straight to the recycle bin with Undo (the first time explains the bin once). Taking a meal off the plan and a thing off the shopping list have Undo too.
- Books has one + with New book, Scan a cookbook and Import a PDF book.
- Plan's week PDF and Shop's Send the list as text and Clear ticked are under ⋮; the Shop tab is called Shop.
- The editor has one Save at the bottom, and asks "Save your changes?" if you leave with changes.
- Weeks read "14 – 20 December".
- First open is one screen; Settings, Cooking history, the recycle bin, Make it yours and About are Plenty Core's, the same in every Plenty app. The Today widget is added from Make it yours.
- "Your other devices" and "Sync with another device", as in every Plenty app.
- Choose what to export and import have tick boxes for recipes and photos, books, the meal plan, cooking history, this app's own shopping list, settings and Plenty Connect details.
- Scan a cookbook: **Stop reading** pauses, showing the recipes found so far with **Carry on**; **Scan more pages** lets you take a photo or pick one.
- The PDFs of a recipe, the week and a book are A4 pages with headings, numbered steps and "1 of 3" at the foot, and Print opens Android's print preview.

**Everything 0.20.4 did, still here**

- Recipes from a link (shared from your browser or pasted), with their photo, ingredients, steps and nutrition; only links you give it are fetched, over https, and a page on the internet can never send the app into your own network.
- Scan a cookbook or a PDF on the phone: every recipe split out with its pages, in the background with Stop, kept for later.
- The editor: tidy boxes or plain text, lines the scan wasn't sure of highlighted, fractions, °F to °C, cups to grams, a new step, headings.
- Find by ingredients (any or all), the time you have and effort.
- Cook step by step with a timer for every time in a step, extra timers, ringing like an alarm through silent and Do Not Disturb, over the lock screen.
- The meal plan by week, shared with the household, and the week's shopping list added up, with each name changed first.
- The shopping list on Home Assistant (through Plenty Connect or straight from the app) or on the Shop tab.
- Cooking history, Last cooked, and sorting by Not cooked lately.
- Nutrition per serve, amounts in your units from Settings › Format (Convert amounts), the Today widget, tablets and sideways with ingredients beside the method.
- Books (scanned, PDF, your own), imports from Mealie, Nextcloud Cookbook, Paprika and Tandoor, and PDFs of a recipe, the week or a book.
- Household sharing on Plenty Connect (private, the household, or chosen people who can edit or only view; a recipe in a shared book is shared with it), Share with someone, once (QR code or another app), Sync with another device or through a folder, Your data, Transfer between devices, Backups, the settings file, What's stored, App lock and Hide from screenshots.

