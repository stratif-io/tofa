<!-- title: tofa init: create an encrypted vault for 2FA codes -->
<!-- description: Create the vault that holds your TOTP secrets, locked with a passphrase that only you know. Run it once, before any other command. -->

# tofa init

Create a new encrypted vault. Run this once before any other command.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa init
```

<!-- END auto:help -->

## Examples

```console
$ tofa init
Passphrase:
Confirm passphrase:
Vault created at /Users/you/Library/Application Support/tofa/vault.enc
```

Somewhere else:

```console
$ tofa --vault ~/secrets/work-vault.enc init
$ TOFA_VAULT=~/secrets/work-vault.enc tofa init
```

## Notes

- Nobody can recover the passphrase, or the accounts without it.
- A vault that exists already is never overwritten.

## See also

- **[`tofa rekey`](./rekey.md)** — change the passphrase later.
- **[Vault & passphrase](../getting-started/vault.md)** — where it lives, when it locks.
