<a href="https://tofa.stratif.io">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/header-still.svg">
    <img src="docs/readme/header.svg" alt="Leave your phone in your pocket." width="100%">
  </picture>
</a>

# TOFA

An open-source authenticator for **your terminal** and **your Mac's menu bar**.
Your 2FA codes stay in one encrypted file on your machine: no phone, no account, no cloud.

```bash
curl -fsSL https://tofa.stratif.io/install.sh | sh
```

For macOS and Linux. Also with [Homebrew, Cargo, or as a Mac app](#install).

**[Website](https://tofa.stratif.io)** · **[Docs](https://docs.tofa.stratif.io/)** · **[Releases](https://github.com/stratif-io/tofa/releases)** · **[Discussions](https://github.com/stratif-io/tofa/discussions)**

## Scan it once, keep it forever

<a href="https://tofa.stratif.io/#film">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/film-still.webp">
    <img src="docs/readme/film.webp" alt="The film of TOFA: the computer reads the QR code of a site, its vault keeps the account, and the code is there when a site asks for it" width="100%">
  </picture>
</a>

*All of TOFA, in half a minute. [Watch it with sound](https://tofa.stratif.io/#film).*

```bash
tofa init                 # once: makes your vault, one encrypted file
tofa scan                 # a site shows a QR code: reads it on your screen, and keeps it
tofa code github --copy   # a site asks for a code: copies it, ready to paste
```

## Three ways to take a code

| In your shell | In a full-screen terminal | In your Mac's menu bar |
| --- | --- | --- |
| **`tofa code github --copy`** | **`tofa`** | **Click Sir Wink** |
| Prints a code, or copies it. A piece of the name is enough. | All your accounts and the time they have left. `/` finds one, `y` copies it, `space` shows it in big digits. | Type three letters, click the code. It locks itself when you leave. |

All three read the same file. And a script never has to show the code at all:

```bash
aws sts get-session-token \
  --serial-number $MFA_DEVICE \
  --token-code $(tofa code aws --raw)
```

TOFA asks for your passphrase, and only the six digits go to AWS. It works with [aws-vault, RubyGems and others](https://docs.tofa.stratif.io/recipes/scripting.html) too.

## Install

**The command**, for macOS and Linux:

```bash
curl -fsSL https://tofa.stratif.io/install.sh | sh
```

Or with Homebrew, which asks you to trust it first:

```bash
brew install stratif-io/tofa/tofa
```

Or with Cargo (`cargo binstall tofa` works too, and has nothing to compile):

```bash
cargo install tofa
```

**The Mac app** is [a download away](https://github.com/stratif-io/tofa/releases/latest/download/Tofa.dmg), and keeps itself up to date. Or with Homebrew:

```bash
brew install --cask stratif-io/tofa/tofa
```

> [!NOTE]
> **macOS stops the app the first time**, because Apple has not notarized it yet ([why](https://docs.tofa.stratif.io/security.html#unsigned-build)). Run this once:
>
> ```bash
> xattr -dr com.apple.quarantine /Applications/Tofa.app
> ```
>
> Or open TOFA, dismiss the warning, then click **Open Anyway** in **System Settings → Privacy & Security**.

## Bring your accounts

Export from the app you use today, then give the file to TOFA. Your phone keeps working: both show the same codes.

```bash
tofa import transfer.png
```

| Your app | What it gives you |
| --- | --- |
| **Google Authenticator** | The QR code of “Transfer accounts” |
| **Aegis**, **andOTP**, **2FAS**, **Bitwarden** | JSON export, without a password |
| **Raivo OTP** | JSON or ZIP export |
| **Ente Auth** | Plain-text export |
| **KeePassXC** | CSV export |
| **FreeOTP+** | JSON export, or a list of links |
| **Anything with a QR code** | `tofa scan` reads your screens, `tofa cam` your camera, `tofa add --qr` a picture |

**1Password** and **Apple Passwords** are next. **Authy** has no export button, but [there is a way out](https://tofa.stratif.io/guides/export-authy). **Microsoft Authenticator** only saves to its own cloud: set those accounts up again. [Ask for another app](https://github.com/stratif-io/tofa/issues/new).

## Your vault

- **Encrypted.** AES-256-GCM, with a key that Argon2id makes from your passphrase. The passphrase never touches the disk.
- **Local.** One file: `~/Library/Application Support/tofa/vault.enc` on macOS, `~/.config/tofa/vault.enc` on Linux. The `tofa` command never opens a connection. The Mac app only asks GitHub for new versions, and you can turn that off.
- **Locked.** After ten minutes unused, or the delay you choose.
- **Yours alone.** Nobody can recover it if you lose the file or the passphrase. Keep a copy: sync the file, run `tofa export`, print the codes with `tofa qr`, or click **Save all** in the app.

The [security model](https://docs.tofa.stratif.io/security.html) says what this protects you from, and what it does not.

## Next to the others

| | TOFA | Ente Auth | KeePassXC | 1Password | Aegis | Google | Authy |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| Codes in a full-screen terminal | ✅ | | | | | | |
| Codes from a command | ✅ | ✅ | ✅ | ✅ | | | |
| Reads the QR codes on your screen | ✅ | | | ✅ | | | |
| App for your computer | ✅ | ✅ | ✅ | ✅ | | | |
| Works without an account | ✅ | ✅ | ✅ | | ✅ | ✅ | |
| Open source | ✅ | ✅ | ✅ | | ✅ | | |
| Gives you your secrets back | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | |
| App for your phone | | ✅ | | ✅ | ✅ | ✅ | ✅ |
| Syncs by itself | | ✅ | | ✅ | | ✅ | ✅ |

What each app says it does in December 2026. TOFA has no phone app and no sync: it is one file on your computer, next to the phone that you already have. Something wrong? [Open a pull request](https://github.com/stratif-io/tofa/pulls).

In more detail: [authenticators for the Mac](https://tofa.stratif.io/guides/mac-authenticator-apps), [codes on the command line](https://tofa.stratif.io/guides/totp-cli), and [which apps give you your codes back](https://tofa.stratif.io/guides/export-2fa-codes).

## Contributing

Bug reports, requests for another app and pull requests are welcome: start with [CONTRIBUTING.md](./CONTRIBUTING.md), or open a [discussion](https://github.com/stratif-io/tofa/discussions). If TOFA saves you a trip to your phone, a star helps others find it.

Not to be confused with OpenTofu, Tofu Authenticator, or the npm package `@ribaunt/tofa`: this TOFA is on [tofa.stratif.io](https://tofa.stratif.io), and not on npm.

Built with [Rust](https://www.rust-lang.org), [Ratatui](https://ratatui.rs) and [Tauri](https://tauri.app), on the cryptography of [RustCrypto](https://github.com/RustCrypto). [MIT](./LICENSE) © Carlo Abi Chahine
