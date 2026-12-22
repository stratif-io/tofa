# Security policy

## Reporting a vulnerability

Please don't open an issue: everybody would read it before there is a fix. Open a
[private advisory](https://github.com/stratif-io/tofa/security/advisories/new)
instead, with the version (`tofa --version`, or *About* in the app), your system,
and how to reproduce the problem. Please leave your own secrets out.

Fixes go to the latest release, of the command and of the app.

## What TOFA protects

The [security model](https://docs.tofa.stratif.io/security.html) says what the
vault protects, from whom, and how. In particular:

- Secrets never leave the computer. The app only contacts GitHub, to look for
  updates, and the command contacts nothing.
  [`deny.toml`](./deny.toml) refuses any other dependency that speaks HTTP or TLS,
  on each change.
- The pages of the app load nothing from outside: see `csp` in
  [`tauri.conf.json`](./tofa-app/src-tauri/tauri.conf.json).
