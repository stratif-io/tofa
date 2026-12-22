<!-- title: Import Aegis or andOTP accounts on a computer -->
<!-- description: Export your 2FA accounts from Aegis or andOTP on Android, then import the file on macOS or Linux with one command. -->

# Importing from Aegis or andOTP

`tofa import` reads the JSON export format used by Aegis and andOTP — and
also 2FAS, Bitwarden, FreeOTP+, Raivo, KeePassXC CSV, Ente Auth's plain
text URI list, single- and multi-QR images, Google Authenticator
migration QRs, and zip archives mixing any of the above. See the
[`tofa import`](../reference/import.md) reference for the full list.

## Aegis (Android)

1. In Aegis: **Settings → Import & Export → Export → Plain text**.
2. Transfer the file to your machine (`scp`, AirDrop, USB).
3. Import:

```bash
tofa import ~/Downloads/aegis-export.json
```

The file is plain text: delete it after a successful import, and empty the
trash. Deleting does not erase the blocks of an SSD, so only ever put such a file
on an encrypted disk (FileVault, LUKS).

## andOTP

Use **Backups → Plain-text → Backup**. Same import command. Same caveat about
the export being plain text.

## Migration QR codes

Google Authenticator exports as a QR-encoded URL (`otpauth-migration://`).
Three ways to bring it in:

- `tofa scan`, when the QR code is on your screen. It looks at every screen, and
  reads several QR codes in one pass.
- `tofa cam`, when it is on your phone. Show it to the camera.
- `tofa import ~/Downloads/migration.png`, when it is in a picture.

[What is inside such a QR code](https://tofa.stratif.io/guides/otpauth-migration),
and [how to get it on each phone](https://tofa.stratif.io/guides/export-google-authenticator).

## Backup printouts (multi-QR images)

If you exported your vault from another tool as a printable page of
QRs, pass the PNG / JPG straight to `tofa import` — the dispatcher
finds and imports every QR on the page in one shot. This is also how
the desktop app's **Save all** zip round-trips back into a vault.

```bash
tofa import ~/Downloads/backup-printout.png
```
