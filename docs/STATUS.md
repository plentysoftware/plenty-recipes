# Plenty Recipes: status

## Version

0.20.1 (beta), December 2026. Shared code: plenty-apps 807f0c0.

## What it does now

Recipes from web pages, scans, photos and other apps (Paprika, Mealie, Tandoor); books, meal plan, shopping list (here or Home Assistant), cook mode with timers; Plenty Connect and phone-to-phone sync.

## In 0.20.1

- Send once sends recipes and books with their photos (`RecipesData.sendText`, prefix `PLENTYRECIPES1:`); plain text still accepted from older phones.
- The Plenty Connect page names a recipe or meal the server didn't keep and says why, plus how many more.
- `ha_url` and `told_restock` are `phoneOnly`.
- Move to a new phone over Wi-Fi works (network config allows plain http, checked to your own network only).
- Shared code 807f0c0; Screens and Household run on p3-* branches.

## Held (waiting for Declan's go)

- Nothing.

## Known issues

- A 0.20.0 phone can't read the new Send once code (it only takes plain text).

## Click-test first

- Send once a recipe with photos to another phone over Wi-Fi; then a whole book.
- Move to a new phone over Wi-Fi.

## For the Plenty Connect chat

- Nothing.
