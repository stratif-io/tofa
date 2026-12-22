<!-- title: tofa cam: scan a 2FA QR code with your webcam -->
<!-- description: Show a TOTP QR code to the camera of your computer and its accounts are in the vault. The picture never leaves your machine. -->

# tofa cam

Show a QR code to the camera, in a page of your browser, to add its accounts.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa cam [OPTIONS]
```

**Options**

| Option | Description |
|---|---|
| `--camera <INDEX>` | Which camera to use when there are several, starting at 0 |
| `--name <NAME>` | Override the account name (default: derived from QR metadata) |

<!-- END auto:help -->

## Examples

```console
$ tofa cam
Passphrase:
Opening browser… if it does not open automatically visit:
  http://127.0.0.1:50795/f0873aa5e7be485fb476b3c73c3d4eda/
Sir Wink's got it. 😉
482 913  (21s)
```

With the second camera:

```console
$ tofa cam --camera 1
```

A migration QR adds all of its accounts at once:

```console
$ tofa cam
Passphrase:
...
Imported 3 account(s).
```

## Notes

- The page is served by `tofa` itself, on this computer only: neither the
  picture nor the accounts go anywhere else. Its address changes every time, and
  other pages cannot use it.
- Allow the browser to use the camera when it asks.
- As everywhere in TOFA, an account that is in the vault already is not added
  twice.

## See also

- **[`tofa scan`](./scan.md)** — when the QR code is on screen.
- **[`tofa add --qr`](./add.md)** — when it is in a file.
