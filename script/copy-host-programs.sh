#!/bin/sh
# Puts the programs script/host-programs.sh built into an app: the app copies
# the right one to a server. Usage: copy-host-programs.sh FOLDER
# A local build may do without them and then cannot set up new servers; with
# REQUIRE_HOST_PROGRAMS (releases) a missing one is an error.
set -eu
cd "$(dirname "$0")/.."
mkdir -p "$1"
for target in aarch64-apple-darwin x86_64-apple-darwin \
    x86_64-unknown-linux-musl aarch64-unknown-linux-musl; do
    program="target/host-programs/pi-gpui-host-$target"
    if [ -f "$program" ]; then
        cp "$program" "$1/"
        chmod 755 "$1/pi-gpui-host-$target"
    elif [ -n "${REQUIRE_HOST_PROGRAMS:-}" ]; then
        echo "$program is missing; run script/host-programs.sh" >&2
        exit 1
    else
        echo "warning: $program is missing, the build cannot set up such servers" >&2
    fi
done
