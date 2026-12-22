<!-- title: tofa remove: delete a 2FA account from the vault -->
<!-- description: Remove an account from your TOFA vault. It asks before it deletes, and does nothing when several accounts match. -->

# tofa remove

Remove an account from the vault, after a confirmation.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa remove <ID>
```

**Options**

| Option | Description |
|---|---|
| `<ID>` | Entry id or name (partial match) |

<!-- END auto:help -->

## Examples

By exact id:

```console
$ tofa remove GitHub:you
Passphrase:
Remove "GitHub:you"? [y/N] y
Removed "GitHub:you".
```

By the beginning of its name, when no other account has it:

```console
$ tofa remove GitHub
Passphrase:
Remove "GitHub:you"? [y/N] y
Removed "GitHub:you".
```

Cancel at the prompt:

```console
$ tofa remove GitHub:you
Passphrase:
Remove "GitHub:you"? [y/N] n
Aborted.
```

## Notes

- The prompt always defaults to **No** — pressing Enter alone keeps the entry.
- When several accounts match, `tofa` lists them and removes none.

## See also

- **[`tofa list`](./list.md)** — find the right id first.
- **[`tofa rename`](./rename.md)** — keep the entry but rename it.
