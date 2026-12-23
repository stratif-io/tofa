---
title: "AWS CLI with MFA, without your phone | TOFA"
description: "Give the AWS CLI its six-digit MFA code from your terminal: get-session-token, mfa_process with aws-vault, and when aws login spares you all of it."
heading: "AWS CLI with MFA, without your phone."
answer: "If you can use aws login or IAM Identity Center, do: your browser signs you in, and no code has to be typed. With the access keys of an IAM user, the AWS CLI wants six digits, because no passkey works there. Register your computer as one more MFA device, and one command gives them."
picture: "The command aws sts get-session-token takes its code, 419 359, from tofa code aws --raw."
order: 8
published: 2026-12-23
checked: 2026-12-23
---

## Do you need a code at all?

Often not. Since version 2.32.0, [`aws login`](https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sign-in.html) signs you in through the browser, where a passkey or a security key works, and renews your credentials for up to twelve hours. If your company uses IAM Identity Center, `aws sso login` does the same.

What is left is access keys, with a policy that demands MFA. AWS [says it plainly](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_mfa_fido_supported_configurations.html): passkeys and security keys are not supported in the AWS CLI. It has to be a code.

## Register your computer as an MFA device

A user can have [up to eight MFA devices](https://docs.aws.amazon.com/IAM/latest/UserGuide/id_credentials_mfa_enable_virtual.html), so your phone stays as it is.

1. In the IAM console, open your user, then **Security credentials**, then **Assign MFA device**.
2. Name it after your computer, choose **Authenticator app**, then **Show QR code**.
3. Leave the QR code on your screen, and add it to [TOFA](/#install):

```bash
tofa scan --name aws
```

4. AWS wants two codes in a row. This shows them as they come:

```bash
tofa code aws --watch
```

Then note the identifier of the device, which looks like `arn:aws:iam::123456789012:mfa/laptop`.

## Open a session

```bash
export MFA_DEVICE=arn:aws:iam::123456789012:mfa/laptop

aws sts get-session-token \
  --serial-number $MFA_DEVICE \
  --token-code $(tofa code aws --raw)
```

TOFA asks for your passphrase, and only the six digits go to AWS. The answer holds temporary keys, good for [12 hours, or up to 36](https://docs.aws.amazon.com/cli/latest/reference/sts/get-session-token.html). To use them at once in this shell:

```bash
read -r AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN <<< "$(
  aws sts get-session-token \
    --serial-number $MFA_DEVICE \
    --token-code $(tofa code aws --raw) \
    --query 'Credentials.[AccessKeyId,SecretAccessKey,SessionToken]' \
    --output text
)"
export AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN
```

## With aws-vault, one line for good

[aws-vault](https://github.com/ByteNess/aws-vault) keeps your access keys in the keychain of your system, and can run a command to get the code. Add this to `~/.aws/config`:

```ini
[profile work]
mfa_serial = arn:aws:iam::123456789012:mfa/laptop
mfa_process = tofa code aws --raw
```

From then on, whatever you run through it has its session, Terraform included:

```bash
aws-vault exec work -- terraform plan
```

The [first aws-vault](https://github.com/99designs/aws-vault), by 99designs, is no longer maintained. This is the fork that goes on.

## With a profile that takes a role

When a profile has `role_arn` and `mfa_serial`, the AWS CLI asks for the code itself, and no option can answer for you. Copy it first, then paste it:

```bash
tofa code aws --copy
aws s3 ls --profile admin
```

It asks once, then [keeps the credentials](https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-role.html) until they expire. [`aws configure mfa-login`](https://docs.aws.amazon.com/cli/latest/reference/configure/mfa-login.html), since version 2.30.3, asks in the same way, and saves the session in a profile.

## Is it still a second factor?

The usual accident is a file, `~/.aws/credentials`, that ends up in a repository, a backup or a container. With MFA, those keys are not enough, and that stays true here: your vault has a passphrase of its own, which TOFA asks for each time.

A program that runs as you while you work is another matter. It could take the keys and the code. For an account that can delete production, use `aws login` with a security key.

Do not write the passphrase in a script to save a few keystrokes. The [documentation](https://docs.tofa.stratif.io/recipes/scripting.html) shows how to keep it in the keychain, and what that costs.
