# TOFA

A TOTP authenticator for the terminal. Your 2FA codes stay offline, in one encrypted
file: no phone, no account, no cloud.

[![The same code, at the same second, in a shell, in the full-screen terminal and in the Mac app](https://raw.githubusercontent.com/stratif-io/tofa/main/docs/readme/film-still.webp)](https://tofa.stratif.io/#film)

```bash
cargo install tofa
```

Or `cargo binstall tofa`, which has nothing to compile. Then:

| Type | To |
| --- | --- |
| `tofa init` | create the vault, locked with your passphrase |
| `tofa scan` | add the QR codes that are on your screen |
| `tofa import export.json` | bring over the accounts of another app |
| `tofa code github --copy` | put a code in the clipboard |
| `tofa code aws --raw` | print its digits alone, for a script |
| `tofa` | see every account, full screen |

- **Imports** from Google Authenticator, Aegis, andOTP, 2FAS, Bitwarden, Raivo, Ente Auth,
  KeePassXC and FreeOTP+, and gives everything back whenever you like.
- **Encrypted** with AES-256-GCM. Argon2id makes the key from your passphrase, with 64 MiB of
  memory and three passes.
- **Offline**: the command never opens a connection.

For macOS and Linux. There is a menu bar app for the Mac too, on the same vault.

**[Website](https://tofa.stratif.io)** · **[Documentation](https://docs.tofa.stratif.io)** ·
**[Security model](https://docs.tofa.stratif.io/security.html)** ·
**[Source](https://github.com/stratif-io/tofa)**
