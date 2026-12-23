<!-- title: tofa rekey: change the passphrase of the vault -->
<!-- description: Change the passphrase that locks your 2FA secrets. The vault is replaced in one step, so the old one is intact if anything goes wrong. -->

# tofa rekey

Change the vault passphrase. Asks for the current passphrase, then the new
one twice.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa rekey
```

<!-- END auto:help -->

## Examples

```console
$ tofa rekey
Current passphrase:
New passphrase:
Confirm new passphrase:
Passphrase updated.
```

## Notes

- The vault is replaced in one step: if anything goes wrong, the old one is
  intact.
- This also moves a vault made by tofa 0.12 or older to a
  [stronger key derivation](../security.md#cryptography). Those versions cannot
  open it afterwards.
- A window that has the vault open asks for the new passphrase.

## See also

- **[Vault & passphrase](../getting-started/vault.md)** — where it lives, when it locks.
- **[Security model](../security.md)** — how it is encrypted.
