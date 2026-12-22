# tofa-core

The library behind [TOFA](https://tofa.stratif.io), a TOTP authenticator for the terminal and the
Mac menu bar: its encrypted vault (Argon2id and AES-256-GCM), its codes, its QR codes, and its
imports from Google Authenticator, Aegis, andOTP, 2FAS, Bitwarden, Raivo, Ente Auth, KeePassXC and
FreeOTP+.

It is published because [`tofa`](https://crates.io/crates/tofa) needs it. It follows the needs of
TOFA, so any version may change it.

The [security model](https://docs.tofa.stratif.io/security.html) says how the vault is protected.
