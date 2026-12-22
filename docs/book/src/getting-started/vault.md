<!-- title: The TOFA vault: where it is, when it locks, how to share it -->
<!-- description: Where TOFA keeps your 2FA secrets on macOS and Linux, when it locks, how to change its passphrase, and what to know before you sync the file. -->

# Vault & passphrase

The vault is a single AES-256-GCM-encrypted file containing every account's
secret. The passphrase you set during `tofa init` is the only key — losing it
makes the vault unrecoverable.

## Where it lives

| OS | Default path |
|---|---|
| macOS | `~/Library/Application Support/tofa/vault.enc` |
| Linux | `~/.config/tofa/vault.enc` |

Override with the `--vault <PATH>` flag (works on every command) or the
`TOFA_VAULT` env var.

Only your user can read the file.

## Locking

The TUI and the app keep the vault open while you use them, and lock it after
**10 minutes** without a key or a click. Change that with `--lock-after
<SECONDS>` or `TOFA_LOCK_AFTER` in the TUI (0 = never), and in the settings of
the app. Every other command asks for the passphrase each time: there is no
daemon.

## One vault, several windows

The CLI, the TUI and the app can have the same vault open. A change is always
made on the file as it is at that moment, so none overwrites another, and the
other windows show it. They take turns with `vault.enc.lock`, an empty file next
to the vault.

Computers that share the file through iCloud Drive, Dropbox or Syncthing cannot
see each other's lock, and a WebDAV drive has none at all. Change the vault in one
place at a time there: of two changes made at the same moment, one would be lost.

## Changing the passphrase

```bash
tofa rekey
```

You'll be asked for the current and new passphrases. The vault is rewritten
atomically.

This also moves a vault made by tofa 0.12 or older to a
[stronger key derivation](../security.md#cryptography). Those versions cannot
open it afterwards: update tofa on every machine that shares the vault first.

## Destroying the vault

```bash
tofa destroy
```

Permanently deletes the vault file. There is no undo.

## See also

- **[`tofa init`](../reference/init.md)** · **[`tofa rekey`](../reference/rekey.md)** · **[`tofa destroy`](../reference/destroy.md)**
- **[Security model](../security.md)** for the cryptographic details.
