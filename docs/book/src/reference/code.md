<!-- title: tofa code: print a 2FA code from the command line -->
<!-- description: Print the current TOTP code of an account, copy it with --copy, give bare digits to a script with --raw, or follow it live with --watch. -->

# tofa code

Print the current code of an account. Give its name, or enough of it to tell it apart.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa code [OPTIONS] <NAME>
```

**Options**

| Option | Description |
|---|---|
| `<NAME>` | Entry id or name (partial match) |
| `--raw` | Output bare digits without space (for scripting) |
| `--copy` | Copy to clipboard (the code by default; the otpauth:// URI when --uri is set) |
| `--watch` | Refresh every second until Ctrl+C |
| `--uri` | Print/copy the entry's `otpauth://` URI instead of the current code. Useful for moving an account to another authenticator app or piping into `tofa add --uri` |

<!-- END auto:help -->

## Examples

```console
$ tofa code GitHub:you
Passphrase:
482 913
```

Digits only, for scripts:

```console
$ tofa code GitHub:you --raw
Passphrase:
482913
```

To the clipboard:

```console
$ tofa code GitHub:you --copy
Passphrase:
482 913
Copied · GitHub:you
```

Kept up to date, until Ctrl+C:

```console
$ tofa code GitHub:you --watch
Passphrase:
GitHub:you   482 913   ██████████████░░░░░░   21s
```

As an `otpauth://` URI, to move one account to another authenticator without
exporting the whole vault. It holds the secret, the period, the digits and the
algorithm, so both apps give the same codes from then on:

```console
$ tofa code GitHub:you --uri
Passphrase:
otpauth://totp/GitHub%3Ayou?secret=JBSWY3DPEHPK3PXP&issuer=GitHub&algorithm=SHA1&digits=6&period=30
```

## Notes

- When several accounts match, `tofa` lists them and changes nothing:

  ```console
  $ tofa code Git
  Passphrase:
  Error: "Git" matches multiple accounts:
    GitHub:you (id: GitHub:you@1778000000)
    GitLab:me (id: GitLab:me@1778000060)
  Use the full id to disambiguate.
  ```
- The exit code is `0` when a code was printed, `1` otherwise. Everything but
  the code goes to stderr.

## See also

- **[`tofa list`](./list.md)** — every account at once.
- **[`tofa export --format uris`](./export.md)** — every account as an
  `otpauth://` URI, in one file.
- **[Recipe: clipboard](../recipes/clipboard.md)** — with the tools of each platform.
