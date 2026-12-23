<!-- title: Install TOFA, a 2FA command line for macOS and Linux -->
<!-- description: Install the tofa command with one line of curl, with Homebrew or with Cargo, or build it from source. An open-source TOTP authenticator for the terminal. -->

# Installation

This is TOFA, the authenticator of [tofa.stratif.io](https://tofa.stratif.io). It
is not OpenTofu, nor Tofu Authenticator, and it is not on npm: the package that has
this name there is another project.

## Shell installer (macOS or Linux)

The quickest way — no Rust required:

```bash
curl -fsSL https://tofa.stratif.io/install.sh | sh
```

Installs to `~/.local/bin/tofa`. To pin a specific version:

```bash
curl -fsSL https://tofa.stratif.io/install.sh | VERSION=0.12.2 sh
```

## Homebrew (macOS or Linux)

```bash
brew install stratif-io/tofa/tofa
```

TOFA has its own tap, so Homebrew asks you to trust it first. If you had added the
tap before, and Homebrew now refuses to load it, trust it once:

```bash
brew trust stratif-io/tofa
```

## The Mac app

The menu bar app is apart, and opens the same vault:

```bash
brew install --cask stratif-io/tofa/tofa
```

Or [download it](https://github.com/stratif-io/tofa/releases/latest/download/Tofa.dmg)
and drag it to Applications. Apple has not notarized it yet, so macOS stops it the
first time: [how to let it through](../security.md#unsigned-build).

## Cargo (from crates.io)

```bash
cargo install tofa
```

It compiles on your machine. If you have
[cargo-binstall](https://github.com/cargo-bins/cargo-binstall), this takes the
program of the release instead, in a few seconds:

```bash
cargo binstall tofa
```

## From source

`tofa` is written in Rust. Install [rustup](https://rustup.rs) (1.89 or newer),
then:

```bash
git clone https://github.com/stratif-io/tofa
cd tofa
cargo install --path tofa
```

The binary `tofa` lands in `~/.cargo/bin`.

## Verify the install

```bash
tofa --version
```

## What's next

Create your first vault: see **[Quick start](./quick-start.md)**.
