#!/bin/sh
# Installs the CLI of dist/ with the installer people use, then drives what it installed.
set -eu
cd "$(dirname "$0")/.."

folder="$(mktemp -d)"
trap 'rm -rf "$folder"' EXIT

version="$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "tofa") | .version')"
(cd dist && shasum -a 256 -- *.tar.gz) > "$folder/SHA256SUMS"
cp dist/*.tar.gz "$folder"

VERSION="$version" INSTALL_DIR="$folder/bin" DOWNLOAD_URL="file://$folder" sh scripts/install.sh
scripts/smoke-test.sh "$folder/bin/tofa"
