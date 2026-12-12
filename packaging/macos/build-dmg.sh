#!/usr/bin/env bash
# Wraps the release binary in a macOS app bundle ("Learning Rust.app") and
# packs that into a drag-to-install disk image.
#
# Run on macOS after building the binary:
#   cargo build --release --target aarch64-apple-darwin
#   packaging/macos/build-dmg.sh aarch64-apple-darwin
#
# Output: target/<target>/release/learning-rust-<target>.dmg
set -euo pipefail

target="${1:?usage: $0 <target-triple>}"

cd "$(dirname "$0")/../.."

bin_name="learning-rust"
app_name="Learning Rust"
release_dir="target/${target}/release"
bundle_dir="${release_dir}/bundle"
app="${bundle_dir}/${app_name}.app"
dmg="${release_dir}/${bin_name}-${target}.dmg"

version="$(cargo metadata --no-deps --format-version 1 \
  | jq -r --arg name "$bin_name" '.packages[] | select(.name == $name) | .version')"

# An app bundle is just a directory with a fixed layout:
#   Learning Rust.app/Contents/Info.plist        metadata
#   Learning Rust.app/Contents/MacOS/<binary>    the executable
rm -rf "$bundle_dir"
mkdir -p "${app}/Contents/MacOS"
cp "${release_dir}/${bin_name}" "${app}/Contents/MacOS/${bin_name}"
sed "s/@VERSION@/${version}/g" packaging/macos/Info.plist > "${app}/Contents/Info.plist"

# Ad-hoc signature ("-"): not tied to an Apple Developer ID, so Gatekeeper
# still asks for confirmation, but it seals the bundle (Info.plist included).
codesign --force --sign - "$app"

# The disk image shows the app next to a link to /Applications, so users can
# install it by dragging one onto the other.
staging="${bundle_dir}/dmg"
mkdir -p "$staging"
cp -R "$app" "$staging/"
ln -s /Applications "${staging}/Applications"

rm -f "$dmg"
hdiutil create -volname "$app_name" -srcfolder "$staging" -format UDZO "$dmg"

echo "Created ${dmg}"
