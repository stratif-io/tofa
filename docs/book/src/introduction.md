<!-- title: TOFA documentation: 2FA codes in the terminal -->
<!-- description: Install TOFA, import your accounts, print TOTP codes from the command line and use them in scripts. Offline and encrypted, on macOS and Linux. -->

# TOFA documentation

![The same 2FA code in a shell, in the full-screen terminal and in the Mac app](./three-faces.webp)

TOFA is an open-source authenticator for macOS and Linux terminals, and the Mac
menu bar. Your 2FA codes stay offline, in one encrypted file: no account, no
cloud, no telemetry.

These pages are about the `tofa` command and its full-screen terminal. The menu
bar app opens the same vault: you can get it from
[the site](https://tofa.stratif.io/#install), and see all three at work there.

## Start here

- **[Install it](./getting-started/installation.md)**, with one line of `curl`,
  Homebrew or Cargo.
- **[Quick start](./getting-started/quick-start.md)**: a vault, an account, a
  code.
- **[Import your accounts](./reference/import.md)** from Google Authenticator,
  Aegis, 2FAS, Bitwarden and others.

## Then

- **[Command reference](./reference/overview.md)**: every command, with options
  taken from the source.
- **[Recipes](./recipes/scripting.md)**: codes in scripts, in the clipboard, or
  in another authenticator.
- **[Security model](./security.md)**: what the vault protects, what it does not,
  and how.
- **[Guides](https://tofa.stratif.io/guides)**, on the site: leaving Google
  Authenticator or Authy, AWS without a phone, and how the other tools compare.
