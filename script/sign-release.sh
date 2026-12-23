#!/bin/sh
# Signs a release for the app's updater: writes SHA256SUMS (the version and
# the SHA-256 of every asset) into the folder with the assets and signs it
# with minisign (SHA256SUMS.minisig). src/release_signature.rs reads both.
#
#   script/sign-release.sh <folder with the assets> <version> <secret key file>
#
# Fails when the key does not belong to assets/update-signing.pub, because
# no app would accept what it signed.
set -eu
public_key="$(cd "$(dirname "$0")/.." && pwd)/assets/update-signing.pub"
version=$2
secret_key=$(cd "$(dirname "$3")" && pwd)/$(basename "$3")
cd "$1"

if command -v sha256sum > /dev/null 2>&1; then
    sha256="sha256sum"
else
    sha256="shasum -a 256"
fi
rm -f SHA256SUMS SHA256SUMS.minisig
# Read before SHA256SUMS exists again, so it does not list itself.
assets=$(ls)
if [ -z "$assets" ]; then
    echo "No assets in $1" >&2
    exit 1
fi
# Asset names have no spaces (GitHub replaces them).
{
    echo "# pi-gpui $version"
    $sha256 $assets
} > SHA256SUMS
cat SHA256SUMS

minisign -S -s "$secret_key" -m SHA256SUMS -t "Pi GPUI $version" < /dev/null
minisign -V -p "$public_key" -m SHA256SUMS
