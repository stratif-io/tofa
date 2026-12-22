<!-- title: tofa add: add a 2FA account from a key, a link or a QR code -->
<!-- description: Add TOTP accounts from the terminal: a base32 secret, otpauth:// and otpauth-migration:// links, or a picture of one or several QR codes. -->

# tofa add

Add accounts to the vault: from a base32 `--secret`, from `otpauth://` URIs, or
from a picture of QR codes.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa add [OPTIONS] <--secret <BASE32>|--uri <URI>|--qr <PATH>>
```

**Options**

| Option | Description |
|---|---|
| `--name <NAME>` | Account name (required when using --secret) |
| `--secret <BASE32>` | Base32-encoded TOTP secret |
| `--uri <URI>` | One or several otpauth:// or otpauth-migration:// URIs |
| `--qr <PATH>` | Path to a picture of one or several QR codes |

<!-- END auto:help -->

## Examples

From a base32 secret:

```console
$ tofa add --name "GitHub:you" --secret JBSWY3DPEHPK3PXP
Passphrase:
Sir Wink's got it. 😉
482 913  (21s)
```

From an `otpauth://` URI, which holds the name:

```console
$ tofa add --uri "otpauth://totp/GitHub:you?secret=JBSWY3DPEHPK3PXP&issuer=GitHub"
```

From a picture of a QR code:

```console
$ tofa add --qr ~/Downloads/github-qr.png
```

A migration QR (Google Authenticator export) holds many accounts, and all of
them are added. The ones that are in the vault already are skipped:

```console
$ tofa add --qr ~/Downloads/migration.png
Passphrase:
Imported 3 account(s). Skipped 2 duplicate(s).
```

An account that tofa cannot generate codes for is left out, and named:

```console
$ tofa add --uri "otpauth://hotp/Bank:you?secret=JBSWY3DPEHPK3PXP&counter=1"
Error: Nothing could be imported: Bank:you (counter-based codes are not supported).
```

## Notes

- Give exactly one of `--secret`, `--uri` and `--qr`. `--secret` needs a
  `--name`; the others hold a name, which `--name` replaces.
- An account is a duplicate when its **name** *and* its **secret** are in the
  vault already. The same name with a new secret, or the same secret under
  another name, is a new account. The TUI, the app and `tofa import` follow the
  same rule.
- Adding a single account that is in the vault already is an error:
  `Error: "GitHub:you" is already in the vault.`

## See also

- **[`tofa scan`](./scan.md)** — read the QR codes that are on screen.
- **[`tofa cam`](./cam.md)** — show a QR code to the camera.
- **[`tofa import`](./import.md)** — import the export of another authenticator.
