# tofa destroy

Permanently delete the vault file. **There is no undo.**

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa destroy
```

<!-- END auto:help -->

## Examples

```console
$ tofa destroy
Passphrase:
Destroy vault at /Users/you/Library/Application Support/tofa/vault.enc? [y/N] y
Vault destroyed.
```

Anything but `y` leaves it alone:

```console
$ tofa destroy
Passphrase:
Destroy vault at /Users/you/Library/Application Support/tofa/vault.enc? [y/N]
Aborted.
```

## Notes

- There is no backup, no trash and no way back. Make sure that you can still
  sign in everywhere without these codes.

## See also

- **[`tofa export`](./export.md)** — keep a copy first.
- **[`tofa rekey`](./rekey.md)** — change the passphrase and keep the accounts.
