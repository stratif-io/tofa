#!/bin/sh
# Drives a tofa binary from a terminal, as a person would, in a vault of its own.
# usage: scripts/smoke-test.sh <path to tofa>
set -eu

folder="$(mktemp -d)"
trap 'rm -rf "$folder"' EXIT
export TOFA="$1" TOFA_VAULT="$folder/vault.json"

"$TOFA" --version
if "$TOFA" list </dev/null >/dev/null 2>&1; then
  echo "listing accounts without a vault should fail" >&2
  exit 1
fi

expect <<'EXPECT'
set timeout 20

proc shows {text} {
  expect {
    -exact $text {}
    timeout { puts "\nnot shown in time: $text"; exit 1 }
    eof     { puts "\nended without showing: $text"; exit 1 }
  }
}

proc answers {prompt reply} {
  shows $prompt
  send -- "$reply\r"
}

proc succeeds {} {
  expect eof
  set status [lindex [wait] 3]
  if {$status != 0} { puts "\nexited with status $status"; exit 1 }
}

spawn $env(TOFA) init
answers "Passphrase:" "a passphrase for this test"
answers "Confirm passphrase:" "a passphrase for this test"
succeeds

spawn $env(TOFA) add --name "Smoke Test" --secret JBSWY3DPEHPK3PXP
answers "Passphrase:" "a passphrase for this test"
succeeds

spawn $env(TOFA) list
answers "Passphrase:" "a passphrase for this test"
shows "Smoke Test"
succeeds
EXPECT

echo "It works."
