#!/bin/sh
# Builds pi-gpui-host for every system it can run on, into
# target/host-programs. The app carries all four, so it can put the right one
# on a server. Runs on a Mac: the Linux builds are static and need no C code,
# so Rust's own linker is enough.
set -eu
cd "$(dirname "$0")/.."
target_dir=${CARGO_TARGET_DIR:-target}
out=target/host-programs
mkdir -p "$out"
for target in ${1:-aarch64-apple-darwin x86_64-apple-darwin x86_64-unknown-linux-musl aarch64-unknown-linux-musl}; do
    rustup target add "$target" >/dev/null 2>&1
    case $target in
        *-musl) flags="-C linker=rust-lld -C linker-flavor=ld.lld" ;;
        *) flags="" ;;
    esac
    RUSTFLAGS=$flags cargo build --locked -p pi-gpui-host --profile host --target "$target"
    cp "$target_dir/$target/host/pi-gpui-host" "$out/pi-gpui-host-$target"
done
ls -l "$out"
