#!/usr/bin/env bash
# Before the Screens check's first start (screens.yml, after the APK is installed), with adb on hand:
#   - the made-up person has already answered "Allow screenshots in this app?" with Allow (shared_prefs/Prefs.xml,
#     which the Rust app takes over at its first start). Until it's answered the app hides itself from screenshots, so
#     every picture came out black (found by Price Tracker's check, 17 Dec);
#   - made-up recipes, a book, this week's plan and cooking history, as 0.20.4 kept them (files/Recipes/...), which
#     the app takes over at its first start, so the Screens pictures show lists, a recipe, cooking and the editor
#     (Plenty Core 0.32.0's PLENTY_SCREENS_BEFORE; nothing here is anyone's real data);
#   - then the app's test data, if it has a seed script (PLENTY_PKG set, as plenty-apps' shared check ran it).
# A broken step fails the check.
# Usage: screens-before.sh <package> [seed script]
set -euo pipefail
pkg="${1:-${PLENTY_PKG:?the package of the app}}"
seed="${2:-}"
adb shell am force-stop "$pkg"
tmp="$(mktemp)"
printf '%s\n' "<?xml version='1.0' encoding='utf-8' standalone='yes' ?>" '<map>' \
  '    <boolean name="plenty_screenshots_asked" value="true" />' \
  '    <boolean name="plenty_secure_screen" value="false" />' '</map>' > "$tmp"
# through /data/local/tmp, as the seeds do (adb exec-in doesn't run a quoted shell line)
adb push "$tmp" /data/local/tmp/plenty-prefs.xml >/dev/null
adb shell chmod 644 /data/local/tmp/plenty-prefs.xml
adb shell "run-as $pkg sh -c 'mkdir -p shared_prefs && cp /data/local/tmp/plenty-prefs.xml shared_prefs/Prefs.xml'"
adb shell rm -f /data/local/tmp/plenty-prefs.xml
rm -f "$tmp"
[ "$(adb shell "run-as $pkg cat shared_prefs/Prefs.xml" | grep -c 'plenty_secure_screen" value="false"')" = 1 ] || { echo "screenshots: not allowed"; exit 1; }
echo "screenshots allowed"
# made-up recipes (0.20.4's files: one per recipe, books, the plan and the history), taken over at the first start.
# Every step's time is hours long, so a timer the walk starts never rings during it and puts its ringing screen in
# front of a later page (the tablet's walk met "Step 3" ringing over Help).
d="$(mktemp -d)"
mkdir -p "$d/Recipes/recipes"
recipe() { # id name description prep cook serves effort tags ingredients(;) steps(;)
  python3 - "$@" > "$d/Recipes/recipes/$1.json" <<'PY'
import json, sys
i, name, about, prep, cook, serves, effort, tags, ingr, steps = sys.argv[1:11]
print(json.dumps({"v": 1, "id": i, "name": name, "description": about, "prepMinutes": int(prep),
    "cookMinutes": int(cook), "serves": int(serves), "effort": effort, "tags": [t for t in tags.split(";") if t],
    "books": ["Weeknights"] if i != "seed-scones" else [], "ingredients": ingr.split(";"), "steps": steps.split(";"),
    "created": 1797000000000, "updated": 1797000000000}))
PY
}
recipe seed-soup "Pumpkin soup" "Thick, for winter" 15 30 6 easy "Winter;Soup" \
  "## Soup;1 kg pumpkin, chopped;1 brown onion, diced;1 L vegetable stock;## To serve;Cream;Crusty bread" \
  "Soften the onion in a little oil, then add the pumpkin and stock.;Slow-cook on low for 8 hours.;Blend until smooth and serve with cream."
recipe seed-pasta "Tomato pasta" "Quick and cheap" 5 15 4 easy "Quick;Vegetarian" \
  "400 g spaghetti;2 tbsp olive oil;2 cloves garlic, sliced;800 g tinned tomatoes;Basil leaves" \
  "Cook the spaghetti until tender.;Warm the garlic in the oil, add the tomatoes and leave to simmer for 9 hours.;Toss with the pasta and basil."
recipe seed-scones "Scones" "Light, with jam and cream" 10 12 8 medium "Baking" \
  "3 cups self-raising flour;1 cup cream;1 cup lemonade;Pinch of salt" \
  "Heat the oven to 220 °C.;Mix everything into a soft dough, cover and rest for 10 hours.;Cut rounds and bake until golden."
today="$(date +%F)"; tomorrow="$(date -d tomorrow +%F)"
printf '%s' '[{"name":"Weeknights","kind":"mine","pages":0}]' > "$d/Recipes/books.json"
printf '%s' "[{\"id\":\"seed-m1\",\"day\":\"$today\",\"slot\":\"dinner\",\"recipe\":\"seed-soup\",\"text\":\"\",\"serves\":6,\"from\":\"\",\"remote\":\"\"},{\"id\":\"seed-m2\",\"day\":\"$tomorrow\",\"slot\":\"dinner\",\"recipe\":\"seed-pasta\",\"text\":\"\",\"serves\":4,\"from\":\"\",\"remote\":\"\"}]" > "$d/Recipes/plan.json"
printf '%s' '[{"id":"seed-c1","recipe":"seed-scones","name":"Scones","at":1797000000000,"serves":8}]' > "$d/Recipes/history.json"
tar -C "$d" -cf "$d.tar" Recipes
adb push "$d.tar" /data/local/tmp/plenty-seed.tar >/dev/null
adb shell chmod 644 /data/local/tmp/plenty-seed.tar
adb shell "run-as $pkg sh -c 'mkdir -p files && cd files && tar -xf /data/local/tmp/plenty-seed.tar'"
adb shell rm -f /data/local/tmp/plenty-seed.tar
rm -rf "$d" "$d.tar"
[ "$(adb shell "run-as $pkg ls files/Recipes/recipes" | grep -c '^seed-')" = 3 ] || { echo "made-up recipes: not put in"; exit 1; }
echo "made-up recipes put in"
if [ -n "$seed" ]; then
  PLENTY_PKG="$pkg" bash "$seed"
fi
