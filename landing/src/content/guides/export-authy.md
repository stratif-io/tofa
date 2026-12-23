---
title: "How to export your accounts from Authy | TOFA"
description: "Authy has no export button, but European law lets you ask Twilio for your 2FA keys. What to write, what you receive, and how to open the file."
heading: "How to get your accounts out of Authy."
answer: "The app has no export. But if you turned its backups on, Twilio keeps your secret keys, encrypted, and European law lets you ask for a copy. You send one message, wait a few weeks, then open the file with your backup password. Without that password, you set up every account again."
picture: "Five accounts of an exported file. Two are decrypted, and show their codes. The keys of the other three are still encrypted."
order: 3
published: 2026-12-23
checked: 2026-12-23
---

## What you need

- **Authy's backups, turned on.** They are [a choice](https://www.twilio.com/en-us/blog/how-the-authy-two-factor-backups-work). Without them, your keys are only inside your phone, and Twilio has nothing to send.
- **Your backup password.** Twilio [does not have it](https://www.twilio.com/en-us/blog/how-the-authy-two-factor-backups-work). If you forgot it, nobody can open the file.
- **A right to your data.** The [European Union](https://gdpr-info.eu/art-15-gdpr/) gives you one. Elsewhere, Twilio's [privacy notice](https://www.twilio.com/en-us/legal/privacy) says that it depends on your law: ask anyway.

With ten accounts, an evening is enough to [set them up again](/guides/authy-desktop-alternative#move-one-account), and each one gets a new key. With fifty, send the message today, and move the important ones while you wait.

## 1. Ask for your keys

Write to `privacy@twilio.com`, from the address that Authy knows:

```text
Hello,

I use Authy, and I live in [your country]. Under articles 15 and 20 of the GDPR, please send me a copy of the personal data of my account, in a format that a computer can read.

Please include the encrypted seed of each of my tokens, with the salt and the initialization vector (IV) that are needed to decrypt it.

My phone number in Authy: [number]
My email address in Authy: [address]
```

It asks in fewer words for what [Thomas Steiner's letter](https://blog.tomayac.com/2026/10/17/getting-my-totp-data-out-of-twilios-authy-app-thanks-to-the-gdpr/) asked for, and got, in October 2026.

They first make sure that it is you: they want your addresses and phone numbers, old ones too, and a code that they send to your phone. Then you wait. It took [two weeks](https://gist.github.com/gboudreau/94bb0c11a6209c82418d01a59d958c93?permalink_comment_id=6036432#gistcomment-6036432) for one person, and [a little more than a month](https://gist.github.com/gboudreau/94bb0c11a6209c82418d01a59d958c93?permalink_comment_id=5898969#gistcomment-5898969) for another.

## 2. Open the file

You get a link to two CSV files. The one with “Exported Tokens” in its name has four columns: `name`, `encrypted_seed`, `salt` and `iv`.

[This script](https://github.com/serbbil/Authy-GDPR-Export-Decryption/tree/1995e8d22414d44016453421a253d1636a9504de) decrypts it on your own computer. We have read the version behind this link from the first line to the last: it sends nothing anywhere. Its page says how to start it. It asks for your backup password, then for the file, and it understands the quotation marks that Twilio sometimes puts around whole lines.

Answer `y` to its last question. It writes one link for each account, in `decrypted_tokens.txt`.

## 3. Move in

Any app that reads a list of `otpauth://` links will do, such as [Ente Auth](https://ente.com/help/auth/migration/import). With TOFA:

```bash
tofa import decrypted_tokens.txt
```

Compare a few codes with those of Authy, at the same moment. If Authy shows seven digits for an account, set that one up again: the script does not write how many digits a code has, and apps then make six.

Then delete both files. `decrypted_tokens.txt` holds all your keys, and nothing encrypts it.

We ran steps 2 and 3 from end to end on a file that we had encrypted ourselves, in the format that Twilio sends. We have not sent the letter ourselves.

## What no longer works

Many articles explain how to get the keys out of an old version of the desktop app. The [person who found the trick](https://gist.github.com/gboudreau/94bb0c11a6209c82418d01a59d958c93) now warns that Authy changed its servers, and that the old app can no longer sign in. What is left asks for a rooted Android phone, or for spying on the traffic of an iPhone.

Authy's own help says that exporting is [not supported](https://help.twilio.com/articles/19753420684059), and does not mention this right.
