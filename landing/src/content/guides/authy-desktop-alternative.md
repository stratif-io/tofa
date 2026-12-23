---
title: "Authy Desktop has ended: how to move your codes | TOFA"
description: "Authy for Mac, Windows and Linux ended in March 2024, and has no export button. What can replace it, and how to move your accounts one at a time."
heading: "Authy Desktop has ended. How to move your codes."
answer: "Authy closed its apps for Mac, Windows and Linux on 19 March 2024, and the phone app has no export. So you move one site at a time: sign in with Authy, set two-factor up again, and scan the new QR code with the new app. If you have many accounts, European law also lets you ask Twilio for your keys."
picture: "The command tofa scan reads the QR code of GitHub on the screen of the computer."
order: 6
published: 2026-12-23
checked: 2026-12-23
---

## What happened

Twilio, the company behind Authy, [closed the desktop apps](https://www.twilio.com/en-us/changelog/end-of-life--eol--of-twilio-authy-desktop-apps) five months earlier than it had first said. The phone apps go on. Its help says that exporting your accounts is [not supported](https://help.twilio.com/articles/19753420684059).

There is one way around: under European law, Twilio has to [send you your keys](/guides/export-authy) if you ask. It takes a few weeks, so it is worth it when you have dozens of accounts. Otherwise, move them one at a time, as below.

## Choose where to go

| You want | Look at |
| --- | --- |
| The same codes on your phone and on your computer | [Ente Auth](https://ente.com/auth/) or [Proton Authenticator](https://proton.me/authenticator). Both are free and open source, and sync. |
| Codes next to your passwords | 1Password, Bitwarden, KeePassXC or Apple Passwords |
| Codes on your computer only, offline, in a terminal or in the menu bar of your Mac | [TOFA](/). It has no phone app, does not sync, and does not run on Windows. |

You can also take two. The QR code of a site can be scanned more than once: with your computer, then with your phone. Both will show the same codes, and one is the spare of the other.

## Move one account

1. Sign in to the site with a code from Authy.
2. In its security settings, ask for a new authenticator app. Some sites want you to turn two-factor off first, then on again.
3. A QR code appears. Leave it on your screen, and add it:

```bash
tofa scan
```

4. The site asks for a code, to be sure that it worked:

```bash
tofa code github
```

5. Save the recovery codes that the site gives you, somewhere else than on this computer.
6. Sign out, sign in with the new code, and only then remove the account from Authy.

## In which order

Begin with an account that matters little, to learn the steps. Then take your main mailbox, because it can reset nearly all the others. Then your password manager, your domain names, your servers and your code. The rest can wait for the next time that you sign in there.

The list of accounts in Authy is your checklist. Keep the app on your phone until it is empty.

## Do not get stuck again

Before you choose an authenticator, look for its way out. [This table](/guides/export-2fa-codes) says which ones give you your keys back. TOFA writes them all with one command, `tofa export`, or as QR codes that a phone can read.
