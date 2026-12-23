<!-- title: tofa qr: show a 2FA account as a QR code in the terminal -->
<!-- description: Print the QR code of a TOTP account in the terminal, save it as a PNG, or export every account as one QR code that Google Authenticator reads. -->

# tofa qr

Print a QR code for one account in the terminal, or export QRs for one or
all accounts to disk.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa qr [OPTIONS] [NAME]
```

**Options**

| Option | Description |
|---|---|
| `<NAME>` | Entry id or name (partial match) |
| `--all` | Export all accounts as a migration QR |
| `--multi` | Emit one otpauth:// QR per entry instead of a single migration QR. Requires `--all` and `--output-dir`. Preserves period/algorithm/digits for every entry — use this when the migration format would refuse because the selection mixes 30s and non-30s entries |
| `--output <PATH>` | Save QR as PNG instead of displaying in terminal (single-QR modes) |
| `--output-dir <DIR>` | Directory to write per-entry PNGs into when using `--multi` |

<!-- END auto:help -->

## Examples

Print one account's QR in the terminal (scannable from a phone camera held
up to the screen):

```console
$ tofa qr GitHub:you
Passphrase:
█▀▀▀▀▀█ ▀▀█▀▀ █▀▀▀▀▀█
█ ███ █  ▀ ▀▀ █ ███ █
█ ▀▀▀ █ ▀█▀▄  █ ▀▀▀ █
▀▀▀▀▀▀▀ ▀ ▀▀▀ ▀▀▀▀▀▀▀
...
```

Save as a PNG instead of printing:

```console
$ tofa qr GitHub:you --output github-you.png
Passphrase:
QR saved to github-you.png
```

Export every account as a single migration QR (Google Authenticator format —
scan it with the Authenticator app to import everything at once):

```console
$ tofa qr --all --output migration.png
Passphrase:
QR saved to migration.png
```

If the selection mixes 30s and non-30s entries, the migration format
can't carry them. Use `--multi` to write one `otpauth://` PNG per
entry instead — period, digits, and algorithm are preserved per file:

```console
$ tofa qr --all --multi --output-dir ~/tofa-qrs
Passphrase:
Wrote 12 QR PNG(s) to /Users/you/tofa-qrs
```

The files are numbered in the order of the vault: `01-GitHub_you.png`,
`02-Discord_you.png`, …

## Notes

- A QR code **is** the secret, in a form that any camera can read: treat the
  files like passwords. Only your user can read them.
- Terminal QRs use Unicode block characters and need a font with full block
  support (most modern fonts do).
- The migration format is the same one Google Authenticator uses — any reader
  that handles `otpauth-migration://` will accept the result.
- `--multi` is the right mode when the migration format refuses your
  selection (mixed periods) or when the receiving app prefers
  per-account QRs. The output round-trips through `tofa import` —
  zip the directory (`zip -r tofa-qrs.zip ~/tofa-qrs`) and import the
  archive.

## See also

- **[`tofa export`](./export.md)** — JSON dump for offline backups.
- **[`tofa add`](./add.md)** with `--qr` — the inverse: read a QR image.
