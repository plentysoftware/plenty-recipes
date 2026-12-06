# Security and privacy

Plenty Recipes is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Apps or anyone else on its own.
- **Your data stays on the phone**, in the app's private storage, which other apps can't read.
- **No accidental cloud copies.** Android's cloud backup and device-to-device copy are switched off for the app
  (`allowBackup="false"` and `dataExtractionRules` excluding everything), so nothing ends up in Google's cloud.
  You move data yourself with *Your data › Move to a new phone*, through your own Plenty Connect server, or
  with your own other phone (Other ways to sync: paired by QR code, encrypted end to end, or a password-locked sync folder).
- **Encrypted when it leaves.** To a Plenty Connect server: every request is signed with a key made in the phone's
  hardware keystore (it can't be copied out), and the content is encrypted (P-256 key agreement, HKDF-SHA256,
  AES-256-GCM) to the server's key, which the phone checks against the fingerprint in the QR code. To another
  phone: encrypted with a one-time key that's only in the QR code, and only to a phone on the same Wi-Fi.
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings, Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Only the permissions it needs**, each explained when it's asked for.
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- Your Plenty Connect server can read the household's data (that's how its web page shows it). It's encrypted on
  the server's disk, so a copied disk or backup can't be read without its key. See plenty-connect's SECURITY.md.

What Plenty Recipes fetches from the internet, and only when you ask: the recipe page at a link you give it (or
share to it), and that recipe's photo. Nothing else, and nothing about you is sent. Scanned pages and PDFs are read
by Tesseract on the phone itself: the pictures never leave it, except to your own Plenty Connect server if you keep
the recipe there. Cooking timers stay on the phone and never sync.

### Links and your home network

- A recipe page out on the internet can't send the phone on to an address on your home network: a redirect from a
  public page to a private address (192.168..., 10..., fc00::/7, 100.64/10, the phone itself) is refused, and so is a
  photo a public page points there.
- A link another app shares in is fetched straight away only when it's out on the internet. One on your own network
  waits until you tap Get recipe, so another app can't make the phone call your router or NAS.
- The clipboard is only read when you tap Paste (so Android's "pasted from" notice only appears when you ask).

### Home Assistant (shopping list)

- With Plenty Connect, the shopping list goes to Home Assistant through your server, as a to-do on the household's
  Home Assistant list. Nothing about Home Assistant is kept on the phone.
- Without a server, the app can talk to Home Assistant itself. Its address and a long-lived access token are kept on
  the phone; the token is sealed (AES-256-GCM) with a key in the phone's hardware keystore and is never in backups,
  exports, settings files or anything sent to the server or another phone. It's only ever sent to the Home Assistant
  address it was saved for (a new address needs it pasted again), redirects aren't followed (so it can't be carried
  somewhere else), and plain http is only allowed for addresses on your home network, Tailscale or .local.
- Disconnect Home Assistant (Settings, Shopping list) forgets the address and the token.

### What can be handed to another app

Only three folders in the cache, one file at a time and only when you ask: the camera's photo, a scanned page
opened in the photo viewer, and a PDF card you choose to print or share. Never the recipes, their photos, the
thumbnails, the cooking history or anything else the app keeps.

### Shared books

A book is shared the same way a recipe is (just you, the household, or chosen people, each able to edit or only
view), and every recipe of yours in it is shared that way too. Only your own recipes are shared through your books;
other people's recipes in your books keep their owner's sharing. The server checks every change against who can
edit what, whatever a phone says.

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises below? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-recipes/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
