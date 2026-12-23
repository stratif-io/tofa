<!-- title: tofa rename: change the name of a 2FA account -->
<!-- description: Give an account of your TOFA vault another name. Its secret and its codes stay the same. -->

# tofa rename

Change the name of an account. Its id, its secret and its codes stay the same.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa rename <ID> <NEW_NAME>
```

**Options**

| Option | Description |
|---|---|
| `<ID>` | Entry id or name (partial match) |
| `<NEW_NAME>` | What to call it from now on |

<!-- END auto:help -->

## Examples

```console
$ tofa rename GitHub:you GitHub:me
Passphrase:
Renamed "GitHub:you" → "GitHub:me"
```

## Notes

- Two accounts cannot have the same name: `Error: "GitHub:me" already exists.`

## See also

- **[`tofa list`](./list.md)** — the names and the ids.
- **[`tofa remove`](./remove.md)** — when you don't need the account anymore.
