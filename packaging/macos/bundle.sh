#!/usr/bin/env bash
# Usage: bundle.sh <version> <outdir>  -> <outdir>/Rustepad.app
set -euo pipefail
version=$1; out=$2
app="$out/Rustepad.app"
rm -rf "$app"; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/rustepad "$app/Contents/MacOS/rustepad"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
iconset=$(mktemp -d)/Rustepad.iconset; mkdir -p "$iconset"
for s in 16 32 128 256 512; do
  sips -z $s $s packaging/icon.png --out "$iconset/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) packaging/icon.png --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Rustepad.icns"
codesign --force --deep -s - "$app"   # ad-hoc signature (required to run on Apple silicon)
