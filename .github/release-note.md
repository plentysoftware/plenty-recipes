**What's new in 0.4.0 (testing)**

- **Shopping list.** On a recipe, tap **Add to shopping list** (or press and hold one ingredient, or use the week's **List** on Plan). Every name is ready to change before it's added, so "peas and corn" can go on as "Frozen peas and corn", and you can untick what you've already got.
  - The first time, it asks where your list lives. **Home Assistant**: things go on its Shopping List (or another list you pick), through your Plenty Connect server when Home Assistant is set up there, or straight from the app with its address and a token. Restock picks them up from Home Assistant too (the ⓘ says more). **Plenty Recipes' own list**: a new **Shop** tab, kept on this phone only.
  - **Settings > Shopping list** changes it any time, turns the Shop tab on or off, and can show Home Assistant's list on the Shop tab (tick things off there and they're ticked off in Home Assistant).
- **Share whole books.** Books > ⋮ > **Share book**: the household or some people, each able to edit or only view. Every recipe of yours in the book is shared with it, including ones you add later. A recipe shows when it's shared through a book.
- **Cooking history.** **We cooked this** on a recipe (or **Done** at the end of cooking) keeps a log. Each recipe shows when it was last made, **Settings > Cooking history** lists everything, and **Sort > Not cooked lately** brings back old favourites. It's kept in your backups.
- **Nutrition per serve**, filled in from recipe pages that give it, or typed in the editor. Shown on the recipe (turn it off in Settings if you like).
- **Print or share as PDF**: a clean A4 card of a recipe, the week's plan with its shopping list (PDF button on Plan), or a whole book.
- **Today widget**: today's meals on your home screen. Tap one to open its recipe. Settings > Recipes and meal plan > **Add the Today widget**.
- **Amounts your way** (Settings > Recipes and meal plan > Amounts): as written, metric (g, ml, °C) or US (cups, oz, °F). The recipe itself doesn't change.
- **Scaling reaches every amount in a line**: "2 cups (500 ml) milk" and "Butter, 125 g" both change with the serves. A tin's size ("20 cm") doesn't.
- **Settings > Permissions**: everything the app may do, what each is for, and where to change it.
- **Help, About and Email support**: Help is up to date; About links the website, what's new, privacy and security notes; **Email support** writes to Plenty Software without a GitHub account.
- **Easier to read and use**: the link box on Add a recipe has readable hint text on a line of its own, with **Paste** and **Get recipe** under it; every text box in the app now looks the same.

**Privacy and security**

- The clipboard is only read when you tap **Paste** (no more "pasted from" notice when Add opens).
- A recipe page out on the internet can't send the phone on to an address on your home network, and a link another app shares in is only fetched straight away when it's out on the internet.
- Only a PDF you choose, the camera's photo and a page opened in the photo viewer can be handed to another app.
- A Home Assistant token kept in the app is sealed with a key in the phone's keystore, only ever sent to the address it was saved for, and never in backups, exports or settings files.

**What this does to data already here and on your server:** nothing is deleted. Each of your recipes goes up once more after updating (it now carries how its books are shared, for your other phones). Plenty Recipes' own shopping list isn't backed up or synced.
