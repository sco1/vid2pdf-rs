#!/usr/bin/env bash
# Assemble vid2pdf.app from a built vid2pdf-gui binary, with an ad-hoc signature.
#
# Usage, on macOS:
#
#     build_utils/bundle_macos.sh <binary> <version> <out_dir>
#
# For example, after `cargo build --release --package vid2pdf-gui`:
#
#     build_utils/bundle_macos.sh target/release/vid2pdf-gui 0.1.0 dist
#
# writes dist/vid2pdf.app, replacing any existing bundle there. <version> must be numbers
# separated by dots (e.g. 0.1.0), as macOS requires for CFBundleVersion.

set -euo pipefail

if [[ $# -ne 3 ]]; then
    echo "usage: $0 <binary> <version> <out_dir>" >&2
    exit 2
fi
binary=$1
version=$2
out_dir=$3

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "error: macOS bundles must be assembled on macOS" >&2
    exit 1
fi
if [[ ! -f "$binary" ]]; then
    echo "error: binary '$binary' not found" >&2
    exit 1
fi
if [[ ! "$version" =~ ^[0-9]+(\.[0-9]+){0,2}$ ]]; then
    echo "error: version '$version' must be up to three dot-separated numbers, e.g. 0.1.0" >&2
    exit 1
fi

repo=$(cd "$(dirname "$0")/.." && pwd)
plist_template="$repo/assets/macos/Info.plist"
icon="$repo/assets/icon/app_icon.icns"

app="$out_dir/vid2pdf.app"
contents="$app/Contents"
rm -rf "$app"
mkdir -p "$contents/MacOS" "$contents/Resources"

sed "s/@VERSION@/$version/g" "$plist_template" > "$contents/Info.plist"
plutil -lint "$contents/Info.plist" > /dev/null

# Named as the plist declares, so the two cannot disagree
executable=$(/usr/libexec/PlistBuddy -c "Print :CFBundleExecutable" "$contents/Info.plist")
icon_name=$(/usr/libexec/PlistBuddy -c "Print :CFBundleIconFile" "$contents/Info.plist")
cp "$binary" "$contents/MacOS/$executable"
chmod 755 "$contents/MacOS/$executable"
cp "$icon" "$contents/Resources/$icon_name.icns"

# Apple Silicon only runs signed code. Assembling the bundle invalidates the signature the
# linker gave the binary, so sign the bundle as a whole; "-" is an ad-hoc signature.
codesign --force --sign - "$app"
codesign --verify --strict "$app"

echo "$app"
