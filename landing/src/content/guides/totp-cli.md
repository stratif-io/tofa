---
title: "TOTP on the command line: 5 tools compared | TOFA"
description: "oathtool, pass-otp, cotp, totp-cli and TOFA: how each one prints a 2FA code in a terminal, where it keeps your keys, and when to choose it."
heading: "A 2FA code in your terminal: five tools compared."
answer: "If your script already has the key, oathtool is enough. To keep your accounts, take a tool with an encrypted vault: pass-otp if you use pass, otherwise cotp, totp-cli or TOFA. They all print the same six digits. What differs is where your keys sleep."
picture: "Five commands, oathtool, pass otp, cotp, totp-cli and tofa, next to the one code that they all print: 856 429."
order: 5
published: 2026-12-23
checked: 2026-12-23
---

## The five, side by side

| Tool | Prints a code | Your keys are in | Last release |
| --- | --- | --- | --- |
| [oathtool](https://oath-toolkit.codeberg.page/) | `oathtool --totp -b @key.txt` | Whatever you give it | October 2026 |
| [pass-otp](https://github.com/pass-extension/pass-otp) | `pass otp github` | A GPG file for each account | November 2018 |
| [cotp](https://github.com/replydev/cotp) | `cotp extract --issuer GitHub` | One file: Argon2id, XChaCha20 | October 2026 |
| [totp-cli](https://github.com/yitsushi/totp-cli) | `totp-cli generate work github` | One file, encrypted by age | February 2025 |
| [TOFA](https://github.com/stratif-io/tofa) | `tofa code github` | One file: Argon2id, AES-256 | December 2026 |

We gave all five the same key, `JBSWY3DPEHPK3PXP`, and asked them at the same second: they gave the same code. TOTP is a public standard, [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238), so you can move from one to another, or keep two.

Do your codes live in a password manager already? Its own command prints them, and you may need nothing else:

- 1Password: `op item get GitHub --otp`
- KeePassXC: `keepassxc-cli show --totp vault.kdbx GitHub`
- Ente Auth: `ente auth code view github`

## Never write the key in the command

Many examples on the web look like this one:

```bash
oathtool --totp -b JBSWY3DPEHPK3PXP
```

While it runs, any program on the machine can read the key in the list of processes. Your shell also writes it in its history, and there it stays. Give oathtool a file, or its standard input:

```bash
oathtool --totp -b @key.txt
get-my-key | oathtool --totp -b -
```

That leaves one question, which is why the other four exist: what protects `key.txt`?

## Which one to choose

**oathtool** does one thing, and nearly every Linux distribution has it. Choose it when something else keeps the key: a secret store, a test, a build.

**pass-otp** adds codes to [pass](https://www.passwordstore.org/), the password manager made of GPG files. Choose it if you already live there. The last release is from 2018, but the project still receives changes.

**cotp** has the widest reach: codes based on a counter, Steam, Yandex, and output in JSON for your scripts. It also has a full-screen interface.

**totp-cli** sorts accounts by namespace, `work` or `home`, and runs on Windows. You type each key yourself: the only file that it imports is its own.

**TOFA** is ours, so read this with that in mind. It imports from nine other apps, reads the QR codes on your screen, and has a menu bar app for the Mac on the same vault. It has no counter-based codes, no JSON output and no version for Windows, and it asks for its passphrase at each command.

- `tofa scan` adds the QR code that is on your screen.
- `tofa code github` prints `482 913`. With `--copy`, the code goes to the clipboard, and with `--raw` to a script, as `482913`.
- `tofa` shows every account, full screen.

## Feed the code to another command

A tool that prints bare digits can answer for you wherever a command takes a code:

```bash
gem push my-gem-1.0.0.gem --otp $(tofa code rubygems --raw)
```

The passphrase is still asked in the terminal, and only the digits go to the command. [The AWS guide](/guides/aws-cli-mfa) shows it at work, and the [documentation](https://docs.tofa.stratif.io/recipes/scripting.html) has more.
