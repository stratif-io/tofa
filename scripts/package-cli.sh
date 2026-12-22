#!/bin/sh
# Builds the CLI for one target and packs it the way the installer and Homebrew expect.
# usage: scripts/package-cli.sh <target>, which writes dist/tofa-<version>-<target>.tar.gz
set -eu
cd "$(dirname "$0")/.."

target="$1"
version="$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "tofa") | .version')"

cargo build --release --locked --target "$target" -p tofa
mkdir -p dist
tar -czf "dist/tofa-$version-$target.tar.gz" -C "target/$target/release" tofa
