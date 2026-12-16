#!/usr/bin/env bash
# Before the Screens check's first start (screens.yml, after the APK is installed), with adb on hand:
#   - the made-up person has already answered "Allow screenshots in this app?" with Allow (shared_prefs/Prefs.xml,
#     which the Rust app takes over at its first start). Until it's answered the app hides itself from screenshots, so
#     every picture came out black (found by Price Tracker's check, 17 Dec);
#   - then the app's test data, if it has a seed script (PLENTY_PKG set, as plenty-apps' shared check ran it).
# A broken step fails the check.
# Usage: screens-before.sh <package> [seed script]
set -euo pipefail
pkg="${1:?the package of the app}"
seed="${2:-}"
adb shell am force-stop "$pkg"
printf '%s\n' "<?xml version='1.0' encoding='utf-8' standalone='yes' ?>" '<map>' \
  '    <boolean name="plenty_screenshots_asked" value="true" />' \
  '    <boolean name="plenty_secure_screen" value="false" />' '</map>' |
  adb exec-in "run-as $pkg sh -c 'mkdir -p shared_prefs && cat > shared_prefs/Prefs.xml'"
[ "$(adb shell "run-as $pkg cat shared_prefs/Prefs.xml" | grep -c 'plenty_secure_screen" value="false"')" = 1 ] || { echo "screenshots: not allowed"; exit 1; }
echo "screenshots allowed"
if [ -n "$seed" ]; then
  PLENTY_PKG="$pkg" bash "$seed"
fi
