<!-- title: tofa scan: read the 2FA QR codes on your screen -->
<!-- description: Add every TOTP QR code that is visible on your displays, Google Authenticator transfers included. On macOS, Wayland and X11. -->

# tofa scan

Capture every connected display and import every QR code visible —
single accounts, Google Authenticator migration QRs, or a printout
showing many at once. A spinner reports per-pass progress while the
scanner runs.

> A code can be missed on a screen that shows many small ones. Zoom in on it and
> scan again: accounts that are in the vault already are not added twice.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa scan [OPTIONS]
```

**Options**

| Option | Description |
|---|---|
| `--name <NAME>` | Override the account name (only applied when exactly one entry is found) |

<!-- END auto:help -->

## Examples

Show a TOTP QR somewhere on screen (browser, password manager, etc.), then:

```console
$ tofa scan
Passphrase:
Imported 11 account(s).
If a QR code is missing, zoom in on it and scan again.
```

Override the account name (only applied when the scan yields exactly
one entry):

```console
$ tofa scan --name "GitHub:work"
Passphrase:
Imported 1 account(s).
482 913  (21s)
If a QR code is missing, zoom in on it and scan again.
```

Re-running the scan with QRs already in the vault — duplicates are
counted and skipped, so it's safe to retry:

```console
$ tofa scan
...
Imported 0 account(s). Skipped 3 duplicate(s).
...
```

## How it works

- **Capture.** macOS uses `screencapture -D N` per display (one PNG
  per monitor). Wayland uses `grim`; X11 uses `scrot -m` and falls
  back to `gnome-screenshot`. The CLI captures every connected
  display; multi-monitor setups are first-class.
- **Decode.** Each capture is run through a small resolution ladder
  (native ≤3840 → 1920 with both Lanczos3 and Triangle filters → 1280
  → 960). Filter diversity helps marginal QRs decode that would
  otherwise sit just below the detector's threshold. Early termination
  stops once two consecutive passes find nothing new.
- **Progress.** A stderr spinner shows the current screen, current
  rescale width, and running count of decoded URIs.

## Notes

- On first macOS run, the system prompts for **Screen Recording**
  permission. Grant it in System Settings → Privacy & Security if the
  scan returns nothing.
- Linux requires one of `grim` (Wayland), `scrot` (X11), or
  `gnome-screenshot` (single-display fallback) on `$PATH`.
- Every QR code on screen is read. The ones that are not about 2FA are ignored.
- The pictures of your screens are deleted as soon as they have been read.

## See also

- **[`tofa cam`](./cam.md)** — webcam-based scanner.
- **[`tofa import`](./import.md)** — same dispatcher, but for files
  (single-QR, multi-QR, zip, JSON, …).
- **[`tofa add`](./add.md)** — `--qr <PATH>` for a single QR image on
  disk.
