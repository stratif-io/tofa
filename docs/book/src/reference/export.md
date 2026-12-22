<!-- title: tofa export: get your TOTP secrets back, as JSON or links -->
<!-- description: Write every account to a plain-text file, as JSON or as otpauth:// links that most authenticator apps import. Nothing locks you in. -->

# tofa export

Write every account to a file in **plain text**: as JSON, which `tofa import`
reads back, or as a list of `otpauth://` URIs, which most authenticators read.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa export [OPTIONS]
```

**Options**

| Option | Description |
|---|---|
| `--output <PATH>` | Where to write, or `-` for the standard output. Defaults to `tofa-export-<date>` in the current directory |
| `--format <FORMAT>` | Output format. Defaults to `json` for backwards compatibility |

<!-- END auto:help -->

## Examples

To a dated file in the current directory:

```console
$ tofa export
Passphrase:
⚠  This file contains your secrets in plain text.
   Store it securely and delete it after use.
3 account(s) exported to tofa-export-2026-12-22.json
```

As URIs, one per line, in a file of your choice:

```console
$ tofa export --format uris --output accounts.txt
```

To another program:

```bash
tofa export --output - | jq length
```

The JSON is a list of accounts:

```json
[
  {
    "id": "GitHub:you@1778000000",
    "name": "GitHub:you",
    "secret": "JBSWY3DPEHPK3PXP",
    "created_at": "2026-05-05",
    "period": 30,
    "digits": 6,
    "algorithm": "SHA1"
  }
]
```

## Notes

- The file is **not encrypted**. Only your user can read it, but any program you
  run can: put it on an encrypted disk, and delete it after use.
- Both formats keep the period, the digits and the algorithm.

## See also

- **[`tofa import`](./import.md)** — reads both formats back.
- **[`tofa code <name> --uri`](./code.md)** — the URI of a single account.
- **[`tofa qr`](./qr.md)** — QR codes instead of text.
