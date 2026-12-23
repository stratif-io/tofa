---
title: "Export Google Authenticator, step by step | TOFA"
description: "How to take your accounts out of Google Authenticator on Android and iPhone, which apps read its QR code, and how to get the secret keys for the others."
heading: "How to take your accounts out of Google Authenticator."
answer: "On Android, open the menu, then Transfer codes and Export codes. On an iPhone, Transfer accounts and Export accounts. You get a QR code with all your accounts in it. Many authenticators read it as it is. For the others, open it on your computer, and copy your keys one by one."
picture: "A phone shows one QR code. It holds eight accounts: GitHub, npm, AWS, Cloudflare, Stripe, GitLab, Docker and Google."
order: 2
published: 2026-12-23
checked: 2026-12-23
---

## Get the QR code

1. Open Google Authenticator, then its menu.
2. On Android, choose **Transfer codes**, then **Export codes**. On an iPhone or an iPad, choose **Transfer accounts**, then **Export accounts**.
3. Select your accounts, and go on until a QR code appears. If you have many, there are several of them.

These are [Google's own steps](https://support.google.com/accounts/answer/1066447). There is no file to save: the QR code is all you get. It holds your secret keys, and no password protects it, so treat it like a sheet with all your passwords.

## Give it to another authenticator

According to their own pages, these apps read it directly:

- [2FAS](https://2fas.com/support/2fas-auth-mobile-app/how-to-move-transfer-tokens-codes-from-google-authenticator-to-2fas/): **Settings**, **Import Tokens**, **Google Authenticator**.
- [Ente Auth](https://ente.com/help/auth/migration/import): **Settings**, **Data**, **Import codes**, **Google Authenticator**.
- [Aegis](https://github.com/beemdevelopment/Aegis#features), on Android, lists it among the apps that it imports.
- [Bitwarden Authenticator](https://bitwarden.com/help/authenticator-import-export/), not to be confused with the password manager, imports it as a QR code.
- [Proton Authenticator](https://proton.me/support/authenticator) lists it too.

If the QR code is on the very phone that has to read it, take a screenshot and choose it as a picture. Android blocks screenshots there: show it to a second device instead.

## Put it on your computer

[Install TOFA](/#install), create a vault with `tofa init`, then use the command that fits:

- `tofa cam` opens the camera: hold your phone in front of it.
- `tofa import transfer.png` reads a picture.
- `tofa scan` reads the screen of your computer.

Your accounts are now in one encrypted file on your computer, and `tofa code github` prints a code.

## Give it to an app that cannot read it

Apple Passwords, 1Password, Bitwarden and KeePassXC want one key at a time. Once your accounts are in TOFA, ask for the link of each one:

```bash
tofa code github --uri
```

```text
otpauth://totp/GitHub%3Asirwink?secret=JBSWY3DPEHPK3PXP&issuer=GitHub&algorithm=SHA1&digits=6&period=30
```

The setup key is what stands between `secret=` and the next `&`. Copy it, then paste it here:

- [Apple Passwords](https://support.apple.com/guide/passwords/verification-codes-mchl873a6e72/mac): open the account, **Edit**, **Set Up Code**, **Setup Key**.
- [1Password](https://support.1password.com/one-time-passwords/): open the login, **Edit**, **Add More**, **One-Time Password**.
- [KeePassXC](https://keepassxc.org/docs/KeePassXC_UserGuide#_adding_totp_to_an_entry): right-click the entry, **TOTP**, **Set up TOTP**.
- [Bitwarden](https://bitwarden.com/help/integrated-authenticator/): edit the login, then the field **Authenticator key**.

An app that takes a list of links, such as Ente Auth, can have them all at once:

```bash
tofa export --format uris --output accounts.txt
```

## Check, then clean up

1. Compare a code in both apps, at the same moment.
2. Sign in to one site with the new app.
3. Delete the screenshots, on the phone too, then `accounts.txt`, and empty the trash.
4. Keep the old app for a few weeks. Two apps can hold the same accounts, and one of them is your spare.

## If the codes are wrong

**All of them?** The clock of one device is off. Codes depend on the time: let the system set it.

**Only one?** It may last longer than thirty seconds. Google's QR code [has no room for that](/guides/otpauth-migration), so the new app believes that it lasts thirty. Set that account up again on its site.
