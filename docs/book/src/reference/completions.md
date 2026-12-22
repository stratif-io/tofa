<!-- title: tofa completions: zsh, bash, fish, PowerShell, Elvish -->
<!-- description: Print the shell completions of the tofa command, for zsh, bash, fish, PowerShell and Elvish. -->

# tofa completions

Print shell completions for `tofa`. Pipe the output into your shell's
completion directory.

<!-- BEGIN auto:help -->
**Synopsis**

```
tofa completions <SHELL>
```

**Options**

| Option | Description |
|---|---|
| `<SHELL>` | Shell that will read them |

<!-- END auto:help -->

## Examples

zsh:

```bash
tofa completions zsh > ~/.zsh/completions/_tofa
```

bash:

```bash
tofa completions bash > /usr/local/etc/bash_completion.d/tofa
```

fish:

```bash
tofa completions fish > ~/.config/fish/completions/tofa.fish
```

## Notes

- Supported shells: `bash`, `zsh`, `fish`, `powershell`, `elvish`.
- Output is plain text — safe to redirect to a file.

## See also

- **[Recipe: completions setup](../recipes/completions-setup.md)** — full
  install instructions per shell, including `fpath` setup for zsh.
