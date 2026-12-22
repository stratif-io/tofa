<!-- title: TOFA security model: encryption, memory, network -->
<!-- description: How TOFA protects your 2FA secrets with Argon2id and AES-256-GCM, what it does not protect them from, and how to check what you install. -->

# Security model

## Threat model

`tofa` protects your TOTP secrets from:

- **Disk theft** — the vault is encrypted; without the passphrase the file is
  opaque.
- **Other users of the computer** — only your user can read the vault, and the
  files that `tofa` writes for you.

A secret leaves the vault in plain text only when you ask for it: with
`tofa export`, `tofa qr` and `tofa code --uri`, and with their equivalents in the
TUI and in the app.

`tofa` does **not** protect from:

- A keylogger, or any program that runs under your user while the vault is open.
- A malicious binary masquerading as `tofa` — see
  [Checking what you install](#checking-what-you-install).
- An older copy of the vault, in a backup or in a synced folder, whose
  passphrase was guessed or leaked. Changing the passphrase does not change the
  copies.

## Cryptography

| Primitive | Choice |
|---|---|
| Key derivation | Argon2id (m = 64 MiB, t = 3, p = 1) with a random 256-bit salt |
| Encryption | AES-256-GCM with a random 96-bit nonce |
| Integrity | Built into GCM (128-bit tag) |

The salt and the nonce are new each time the vault is saved, and stored next to
the ciphertext.

Vaults created by tofa 0.12 or older were derived with m = 32 MiB, and stay so,
which lets an older `tofa` open them. [`tofa rekey`](./reference/rekey.md) moves
them to the table above. Older versions cannot open the vault from then on.

## Atomic writes

The vault is written to a temporary file in the same directory, then renamed
into place. A crash leaves either the old vault or the new one, never half of
it.

## Memory

The TUI and the app keep the passphrase and the secrets in memory while the
vault is open, and erase them when it locks: after 10 minutes without a key or a
click, unless you [chose another delay](./getting-started/vault.md#locking), or
when you lock it yourself. The other commands erase them before they end. The
copies made on the way are erased as soon as they have served.

One copy escapes the TUI: the library that reads the keyboard can keep the last
text that you pasted until you quit. Typing the passphrase avoids it.

The window of the app is a web page, whose memory nobody can erase on demand. So,
besides the passphrase that you type in it, it only receives the names and the
codes, and a secret when you ask to see it or its QR code.

## Network

- The `tofa` command never contacts anything. `tofa cam`, like the camera button
  of the app, serves a page to the browser of this computer, at an address that
  changes each time, and nothing else on the network can reach it.
- The app contacts GitHub when it starts, then once a day, to look for updates.
  It sends nothing about you, and you can turn it off in the settings. An update
  is installed only if it was signed with the key of this project.

Every change to `tofa` is checked against a
[policy](https://github.com/stratif-io/tofa/blob/main/deny.toml) that refuses any
other library able to speak HTTP or TLS.

## Checking what you install

- `SHA256SUMS`, next to each [release](https://github.com/stratif-io/tofa/releases)
  of the command, holds the checksums of its archives. The shell installer and
  Homebrew check them for you.
- Everything is built in the open by the
  [release workflow](https://github.com/stratif-io/tofa/blob/main/.github/workflows/release.yml),
  from the tagged commit.

## Unsigned build

The macOS app is **not notarized** by Apple yet, so macOS refuses to open it the
first time. To allow it, once:

1. Open TOFA, and dismiss the warning.
2. Go to **System Settings → Privacy & Security**, scroll down to **Security**,
   and click **Open Anyway** next to TOFA.

Or, in a terminal:

```bash
xattr -dr com.apple.quarantine /Applications/Tofa.app
```

This removes the mark that macOS puts on what comes from the internet. Later
updates are installed by the app itself, and don't ask again.

You would rather build it yourself? With [Rust](https://rustup.rs) and
[Node.js](https://nodejs.org):

```bash
git clone https://github.com/stratif-io/tofa
cd tofa/tofa-app
npm ci
npx tauri build --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

The app lands in `target/release/bundle/macos/`.

## Reporting a vulnerability

Please open a private security advisory at
<https://github.com/stratif-io/tofa/security/advisories/new>.

The problems found so far are [published](https://github.com/stratif-io/tofa/security/advisories)
once they are fixed, with a way to know whether you were affected.
