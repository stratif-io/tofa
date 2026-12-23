---
title: "otpauth-migration links: decode them offline | TOFA"
description: "What is inside the otpauth-migration QR code of Google Authenticator, and how to get your keys out of it on your own computer, without a website."
heading: How to open an otpauth-migration link.
answer: "One command opens it, on your own computer, and another turns it into ordinary links. It is what the QR code of Google Authenticator holds when you transfer accounts: their names and their secret keys. So never paste it into a website: whoever has this link has your codes."
picture: "The bytes of one account in an otpauth-migration link, field by field: secret, name, issuer, algorithm, digits and type."
order: 4
published: 2026-12-23
checked: 2026-12-23
---

## Open it on your computer

[Install TOFA](/#install), create a vault with `tofa init`, then use the command that fits:

- `tofa scan` when the QR code is on your screen
- `tofa import transfer.png` when it is in a picture
- `tofa cam` when it is on your phone: show it to the camera

You already have the text of the link? Save it in a file rather than on the command line, where your shell would remember it:

```bash
tofa import link.txt
```

Now ask for ordinary links, which nearly every authenticator accepts:

```bash
tofa export --format uris --output -
```

```text
otpauth://totp/GitHub%3Asirwink?secret=JBSWY3DPEHPK3PXP&issuer=GitHub&algorithm=SHA1&digits=6&period=30
```

The key is there in full, after `secret=`. This one is an example, and opens nothing. Yours do: delete the picture and the file once you are done.

## What the link holds

Here is a complete one, with a single fake account:

```text
otpauth-migration://offline?data=CiMKCkhlbGxvId6tvu8SB3NpcndpbmsaBkdpdEh1YiABKAEwAhABGAEgACgA
```

What follows `data=` is a [Protocol Buffers](https://protobuf.dev/) message in Base64. Google has never documented it. Others worked it out, field by field:

| Field | Number | What it says |
| --- | --- | --- |
| `secret` | 1 | The key, in raw bytes. Written in Base32, it is the one that sites show you. |
| `name` | 2 | The account, often an e-mail address |
| `issuer` | 3 | The site |
| `algorithm` | 4 | 1 for SHA-1, 2 for SHA-256, 3 for SHA-512, 4 for MD5 |
| `digits` | 5 | 1 for six digits, 2 for eight |
| `type` | 6 | 1 for a counter (HOTP), 2 for the clock (TOTP) |
| `counter` | 7 | The next value, for a counter |

After the accounts come a version number and, when they do not all fit in one QR code, the place of this one among the others: scan them all. The [complete schema](https://github.com/dim13/otpauth/blob/master/migration/migration.proto) is on GitHub.

**There is no field for the period.** An account whose codes last sixty seconds cannot be described, and the app that receives it will believe that they last thirty. If the codes are wrong after a transfer, look there first.

## Other tools that decode it

Both are open source, and run on your own machine:

- [extract_otp_secrets](https://github.com/scito/extract_otp_secrets), in Python, reads the camera, pictures and text files. It writes JSON or CSV.
- [otpauth](https://github.com/dim13/otpauth), in Go, is the decoder that the schema above comes from.

There are websites that do it too. They may well be honest, but you would be giving them every key at once, and you cannot check what they keep.

## Make one yourself

The way back works as well. This draws all the accounts of your vault as such a QR code, for a phone that has Google Authenticator:

```bash
tofa qr --all
```

An account that does not change every thirty seconds would arrive broken, so TOFA refuses to mix it with the others. `tofa qr --all --multi --output-dir codes` gives an ordinary QR code for each account instead.
