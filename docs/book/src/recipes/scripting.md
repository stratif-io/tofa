<!-- title: 2FA codes in shell scripts: AWS, aws-vault, RubyGems -->
<!-- description: Give a TOTP code to a command without reading it: AWS CLI, aws-vault, RubyGems and VPNs, with the passphrase typed or kept in the Keychain. -->

# Codes in your scripts

`tofa code NAME --raw` prints six digits and nothing else. The passphrase is asked
on the terminal, not on the standard output, so the command works inside `$( )`:

```bash
aws sts get-session-token \
  --serial-number arn:aws:iam::123456789012:mfa/laptop \
  --token-code $(tofa code aws --raw)
```

If the account does not exist, or if the passphrase is wrong, nothing is printed
and the exit status is 1. In a script, stop there rather than send an empty code:

```bash
code=$(tofa code aws --raw) || exit 1
```

## Commands that take a code

| Command | How |
| --- | --- |
| AWS CLI | `--token-code $(tofa code aws --raw)`, as above. [More ways](https://tofa.stratif.io/guides/aws-cli-mfa), with sessions and roles. |
| [aws-vault](https://github.com/ByteNess/aws-vault) | `mfa_process = tofa code aws --raw`, once, in the profile of `~/.aws/config` |
| RubyGems | `gem push my-gem-1.0.0.gem --otp $(tofa code rubygems --raw)` |
| [saml2aws](https://github.com/Versent/saml2aws) | `saml2aws login --mfa-token=$(tofa code okta --raw)` |
| [openfortivpn](https://github.com/adrienverge/openfortivpn) | `--otp=$(tofa code vpn --raw)` |

We ran the first three from end to end, with a stand-in for the server that
receives the code. The other two are written from the manual of each command.

Many others ask for the code in the terminal: SSH servers, VPNs, `sudo` on some
machines. Copy it first, then paste it:

```bash
tofa code bastion --copy && ssh bastion
```

And some take no code at all. PyPI, crates.io, Docker Hub and `git push` want a
token, and npm no longer accepts new authenticator apps since October 2025.

## When nobody can type the passphrase

`tofa` reads `TOFA_PASSPHRASE` when it is set, and says so on the standard error.
Let your system keep it, rather than a file.

**On macOS**, put it in the Keychain once. The command asks for it, so that it
does not stay in the history of your shell:

```bash
security add-generic-password -a "$USER" -s tofa -w
```

Then read it where you need it:

```bash
TOFA_PASSPHRASE=$(security find-generic-password -s tofa -w) tofa code aws --raw
```

**On Linux**, the Secret Service does the same:

```bash
secret-tool store --label=TOFA service tofa
```

```bash
TOFA_PASSPHRASE=$(secret-tool lookup service tofa) tofa code aws --raw
```

**With 1Password**, `op read "op://Personal/tofa/passphrase"` gives it back.

### What it costs

Your vault is then as open as your session: any program that runs as you can ask
for the passphrase in the same way. That may be fine for a code that you need
twenty times a day, and wrong for your main mailbox. A second vault keeps them
apart: give its path with `--vault`, or in `TOFA_VAULT`.

Do not bring a vault to a CI server. There, a code that a machine gives to itself
proves nothing: use the tokens of the service, or its trusted publishing.

## A command of your own

This one, saved as `otp` in your path, copies the code of any account:

```bash
#!/usr/bin/env bash
set -eu
export TOFA_PASSPHRASE="$(security find-generic-password -s tofa -w)"
tofa code "$1" --copy
```
