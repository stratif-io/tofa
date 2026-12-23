---
title: "Google Authenticator on a Mac: what to do | TOFA"
description: "Google makes no Authenticator for the Mac. How to have the same codes on your computer in a few minutes, while your phone keeps working."
heading: "Google Authenticator on a Mac: there is none. Do this."
answer: "Google makes Authenticator for Android, iPhone and iPad only. But your codes are not tied to it: transfer your accounts to an app that runs on your Mac, and both show the same six digits. It takes a few minutes, and your phone keeps working."
picture: "The same code, 856 429, in the authenticator of a phone and in TOFA on a Mac."
order: 1
published: 2026-12-23
checked: 2026-12-23
---

## Why there is no Mac app, and why it matters little

Google's [own help](https://support.google.com/accounts/answer/1066447) covers Android, iPhone and iPad, and the App Store lists [its app](https://apps.apple.com/us/app/google-authenticator/id388497605) for the last two only. If you find a program for your computer that has this name, somebody else made it: see who, before you give it your accounts.

A code does not come from Google either. Your phone works it out from two things, a secret key and the time, as [a public standard](https://www.rfc-editor.org/rfc/rfc6238) says. Every app that has the key shows the same code. So you need to bring the keys over, once.

## On your phone, show the QR code

- **iPhone and iPad:** open the menu of Google Authenticator, then **Transfer accounts**, then **Export accounts**.
- **Android:** open the menu, then **Transfer codes**, then **Export codes**.

Choose your accounts, and a QR code appears. If you have many, there are several of them, and you need them all.

## On your Mac, read it

[Install TOFA](/#install), then create your vault, the encrypted file that will hold your accounts:

```bash
tofa init
```

Now show your phone to the camera of the computer:

```bash
tofa cam
```

This opens a page in your browser. Your own computer serves it, and the picture goes nowhere. Do it once for each QR code. An account that is in already is not added twice.

There is another way on an iPhone: take a screenshot of the QR code, send it to your Mac with AirDrop, and give it to TOFA.

```bash
tofa import ~/Downloads/IMG_0001.PNG
```

On Android, [screenshots are blocked there](https://2fas.com/support/2fas-auth-mobile-app/how-to-move-transfer-tokens-codes-from-google-authenticator-to-2fas/), so use the camera. And if you would rather click, the [Mac app](/#install) does the same with **Add account**, then **Camera** or **Open files**.

## Get your codes

A piece of the name is enough:

```bash
tofa code github --copy
```

Without `--copy`, the code is printed. And `tofa`, on its own, shows all of them in full screen.

Compare one with your phone. The same digits? Then it works. Delete the screenshot on both devices, because whoever has it has your codes. And if Google Authenticator offers to remove the accounts that you exported, keep them: that is your spare.

## Is it as safe as on a phone?

It protects you from the same common danger: a password that leaked, or that you use twice, opens nothing without a code. What you give up is the second device. A program that already runs as you, while your vault is open, could take the codes as well.

So keep the accounts that open all the others, such as your main mailbox, on your phone or on a security key. The [security model](https://docs.tofa.stratif.io/security.html) says what TOFA protects you from, and what it does not.

## When something else suits you better

- **You want the same codes everywhere, in sync.** TOFA does not sync. [Ente Auth](https://ente.com/auth/) and [Proton Authenticator](https://proton.me/authenticator) do, on phones and on computers.
- **You use a password manager.** Apple Passwords, 1Password, Bitwarden and KeePassXC make these codes too.
- **You are on Windows.** TOFA is not there yet. Ente Auth, Proton Authenticator, 1Password, Bitwarden and KeePassXC are.
- **You only want to see your iPhone from your Mac.** [iPhone Mirroring](https://support.apple.com/en-us/120421) does that since macOS Sequoia, though not in the European Union.

Our [list of apps for the Mac](/guides/mac-authenticator-apps) says which ones are still looked after.
