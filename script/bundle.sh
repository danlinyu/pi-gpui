#!/bin/sh
# Builds the app bundle in target/release. Run it with `open` so macOS treats
# the app as responsible for its plugins: permission prompts (microphone,
# speech recognition) then name the app and use the descriptions in its
# Info.plist. A bare binary started from a terminal inherits the terminal's.
#
# With SIGN_IDENTITY (a "Developer ID Application: ..." certificate in the
# keychain) this is the release: "Pi GPUI.app", dev.pi-gpui.app.
#
# Without it this is "Pi GPUI Dev.app", dev.pi-gpui.dev, an app of its own, as
# Zed's local builds are "Zed Dev". macOS ties a permission (Accessibility,
# Screen Recording) to the app's id and its signature, and an ad-hoc
# signature is different in every build. Under the release's name and id a
# local build would take the release's permissions over, and lose them for
# both at the next build or update.
set -eu
cd "$(dirname "$0")/.."
cargo build --release
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
if [ -n "${SIGN_IDENTITY:-}" ]; then
    name="Pi GPUI"
    identifier="dev.pi-gpui.app"
else
    name="Pi GPUI Dev"
    identifier="dev.pi-gpui.dev"
fi
app="target/release/$name.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/pi-gpui "$app/Contents/MacOS/pi-gpui"
# Built-in plugins travel inside the bundle, so the app never reads the
# source tree (which may live in a folder macOS guards, like ~/Documents).
if [ -d plugins ]; then
    cp -R plugins "$app/Contents/Resources/plugins"
fi
script/copy-host-programs.sh "$app/Contents/Resources/host"
sed -e "s/__VERSION__/$version/g" \
    -e "s/dev\.pi-gpui\.app/$identifier/g" \
    -e "s|<string>Pi GPUI</string>|<string>$name</string>|g" \
    resources/Info.plist > "$app/Contents/Info.plist"
if [ -z "${SIGN_IDENTITY:-}" ]; then
    # pi-gpui:// links keep opening the installed app, not a local build.
    /usr/libexec/PlistBuddy -c "Delete :CFBundleURLTypes" "$app/Contents/Info.plist"
fi
cp resources/AppIcon.icns "$app/Contents/Resources/AppIcon.icns"
# The bundled JetBrains Mono font is distributed under this license.
cp assets/fonts/OFL.txt "$app/Contents/Resources/JetBrainsMono-OFL.txt"
cp LICENSE "$app/Contents/Resources/LICENSE"
script/third-party-licenses.sh target/release/pi-gpui \
    "$app/Contents/Resources/THIRD_PARTY_LICENSES.txt"
# The release is signed for distribution: hardened runtime and a secure
# timestamp, as notarization requires. For the local build an ad-hoc
# signature is enough to run it on this Mac.
if [ -n "${SIGN_IDENTITY:-}" ]; then
    # Every Mac program inside is signed on its own, also those that only run
    # on a server.
    codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" \
        "$app"/Contents/Resources/host/*-apple-darwin
    codesign --force --options runtime --timestamp \
        --entitlements resources/entitlements.plist \
        --sign "$SIGN_IDENTITY" "$app"
    codesign --verify --strict --verbose=2 "$app"
else
    codesign --force --sign - "$app"
fi
echo "$app"
