<!-- title: tofa command reference: commands, options, variables -->
<!-- description: Every tofa command, the global options, and the environment variables TOFA_VAULT, TOFA_LOCK_AFTER and TOFA_PASSPHRASE. -->

# CLI reference

Every `tofa` command. The synopsis and the options of each page are taken from
the source, and the build fails when they no longer match it.

Without a command, `tofa` opens the TUI.

## Global options

| Option | Description |
|---|---|
| `--vault <PATH>` | Override the vault path. Reads from `TOFA_VAULT` env var as fallback. |
| `--lock-after <SECONDS>` | Lock the TUI after this long without a key. 600 by default, 0 = never. Reads from `TOFA_LOCK_AFTER` as fallback. |
| `--help`, `-h` | Print help. |
| `--version`, `-V` | Print the version. |

## Environment variables

| Variable | Effect |
|---|---|
| `TOFA_VAULT` | Default vault path when `--vault` is not given. |
| `TOFA_LOCK_AFTER` | Default delay of `--lock-after`. |
| `TOFA_PASSPHRASE` | If set, used instead of an interactive prompt. **Avoid in production** — `tofa` prints a warning to stderr when it reads this. |

## Commands

| Command | Purpose |
|---|---|
| [`init`](./init.md) | Create a new encrypted vault. |
| [`list`](./list.md) | List every account. |
| [`code`](./code.md) | Print the current TOTP code for one account. |
| [`add`](./add.md) | Add an account from secret, URI, or QR. |
| [`remove`](./remove.md) | Remove an account. |
| [`rename`](./rename.md) | Rename an account. |
| [`qr`](./qr.md) | Show or save the QR code of one account, or of all of them. |
| [`rekey`](./rekey.md) | Change the vault passphrase. |
| [`export`](./export.md) | Write every account as JSON or as a list of `otpauth://` URIs. |
| [`import`](./import.md) | Import from any supported file: single- or multi-QR images, migration QRs, JSON / CSV / TXT exports from other authenticators, or a zip archive of any of the above. |
| [`scan`](./scan.md) | Capture every connected display and import every QR visible on screen. |
| [`cam`](./cam.md) | Open the webcam and wait for a QR. |
| [`completions`](./completions.md) | Print shell completions. |
| [`destroy`](./destroy.md) | Permanently delete the vault. |
