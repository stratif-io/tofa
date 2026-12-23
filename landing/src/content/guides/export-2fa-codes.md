---
title: "Which authenticators let you export your codes? | TOFA"
description: "Fourteen authenticators and password managers: which ones give you your 2FA secret keys back, in which format, and whether the file is encrypted."
heading: "Which authenticators give you your codes back?"
answer: "Most do. Google Authenticator gives them as QR codes, and Aegis, 2FAS, Ente Auth, Proton Authenticator, Bitwarden, 1Password and KeePassXC as a file. Authy only sends them to those who ask in writing, under European law. Microsoft Authenticator gives nothing: to leave it, you set up every account again."
picture: "What twelve authenticators let you take away: QR codes, a file or links from ten of them, nothing from Microsoft Authenticator, and from Authy only if you ask in writing."
order: 7
published: 2026-12-23
checked: 2026-12-23
---

## App by app

Each name leads to the page, or to the code, that says so.

| App | Your keys come out as | Is the file encrypted? |
| --- | --- | --- |
| [Google Authenticator](https://support.google.com/accounts/answer/1066447) | QR codes in [its own format](/guides/otpauth-migration) | No |
| [Microsoft Authenticator](https://support.microsoft.com/en-us/authenticator/back-up-your-accounts-in-microsoft-authenticator) | **Nothing.** A backup goes to its cloud, for the same kind of phone | |
| [Authy](https://help.twilio.com/articles/19753420684059) | **Nothing**, unless you [ask in writing](/guides/export-authy): then a CSV file | Yes, with your backup password |
| [2FAS](https://github.com/twofas/2fas-android/blob/develop/core/locale/src/main/res/values/strings.xml) | A `.2fas` file | If you set a password |
| [Aegis](https://github.com/beemdevelopment/Aegis#features) | JSON, a list of links, a web page, or QR codes for Google Authenticator | JSON: if you want |
| [Ente Auth](https://ente.com/help/auth/migration/export) | A file, or a list of links | If you want |
| [Proton Authenticator](https://github.com/protonpass/android-authenticator/blob/main/features/exports/passwords/src/main/res/values/strings.xml) | A file | If you set a password |
| [Bitwarden Authenticator](https://bitwarden.com/help/authenticator-import-export/) | JSON or CSV | No |
| [Bitwarden](https://bitwarden.com/help/export-your-data/) | JSON | If you want |
| [1Password](https://support.1password.com/export/) | 1PUX or CSV | No |
| [KeePassXC](https://keepassxc.org/docs/KeePassXC_UserGuide#_exporting_databases) | CSV or XML | No, but the database itself is a file that you can keep |
| [FreeOTP](https://github.com/freeotp/freeotp-android/blob/master/BACKUP.md) | A backup, in XML | Yes, always |
| [FreeOTP+](https://github.com/helloworld1/FreeOTPPlus#readme) | JSON or a list of links | If you want |
| [TOFA](https://docs.tofa.stratif.io/reference/export.html) | JSON, a list of links, or QR codes | No, but the vault itself is a file that you can keep |

**Apple Passwords** is missing on purpose. It [exports a CSV file](https://support.apple.com/guide/passwords/export-mchl35b12625/mac) that is not encrypted, but Apple does not say whether the keys of your codes are in it. Try it with one account before you count on it.

## Why it matters

A code is worked out from a secret key and the time. Without the key, there is no second app, no spare and no way to leave: if the phone is lost, or if the app is shut down, you ask each site to let you in again. Authy closed its desktop apps [five months before the announced date](/guides/authy-desktop-alternative).

## An export is not a backup until you have tried it

1. Export your accounts, with a password if the app offers one.
2. Import the file in a second app, on another device.
3. Compare two or three codes at the same moment.
4. Put the file somewhere safe, or delete it if nothing encrypts it.

A list of links is the most useful format. Nearly every app reads `otpauth://` links, and you can read them yourself.

## Your phone app says no

With Authy, [ask for them](/guides/export-authy). Otherwise, the keys are only on the sites. Sign in to each one, turn two-factor off and on again, and scan the new QR code. While it is on your screen, scan it with two apps instead of one, and save the recovery codes. We wrote down [the order in which to do it](/guides/authy-desktop-alternative#in-which-order).

## Turn one format into another

TOFA reads the exports of Aegis, andOTP, 2FAS, Bitwarden, Ente Auth, FreeOTP+, KeePassXC and Raivo OTP when no password protects them, and the QR codes of Google Authenticator. It writes a list of links, all on your own computer:

```bash
tofa import aegis.json
tofa export --format uris --output accounts.txt
```

Delete both files when you are done.
