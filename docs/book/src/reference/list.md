<!-- title: tofa list: your 2FA accounts and their current codes -->
<!-- description: List the accounts of your vault in the terminal. With --codes, each one comes with its current TOTP code and the seconds it has left. -->

# tofa list

List every account, in the order they were added. `--codes` adds the current
codes and the time they have left.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa list [OPTIONS]
```

**Options**

| Option | Description |
|---|---|
| `--codes` | Also display current codes and time remaining |

<!-- END auto:help -->

## Examples

The id of each account, which never changes, then its name:

```console
$ tofa list
Passphrase:
GitHub:you@1778000000  GitHub:you
Discord:you@1778000060  Discord:you
```

With their codes:

```console
$ tofa list --codes
Passphrase:
┌────────────────────────┬─────────────┬─────────┬─────────┐
│ id                     │ name        │ code    │ expires │
├────────────────────────┼─────────────┼─────────┼─────────┤
│ GitHub:you@1778000000  │ GitHub:you  │ 482 913 │ 21s     │
│ Discord:you@1778000060 │ Discord:you │ 705 224 │ 21s     │
└────────────────────────┴─────────────┴─────────┴─────────┘
```

## See also

- **[`tofa code`](./code.md)** — a single account, made for scripts.
- **[`tofa add`](./add.md)** — add an account.
