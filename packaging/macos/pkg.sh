#!/usr/bin/env bash
# Usage: pkg.sh <version> <Rustepad.app> <out.pkg>
# Installer with two checkboxes: the app (always) and the `rustepad` terminal command.
set -euo pipefail
version=$1; app=$2; out=$3
work=$(mktemp -d)
mkdir -p "$work/app-root" "$work/cli-root/usr/local/bin"
cp -R "$app" "$work/app-root/Rustepad.app"
install -m 755 packaging/macos/rustepad-cli "$work/cli-root/usr/local/bin/rustepad"
pkgbuild --root "$work/app-root" --install-location /Applications \
  --identifier io.github.sedi98.Rustepad.app --version "$version" "$work/app.pkg"
pkgbuild --root "$work/cli-root" \
  --identifier io.github.sedi98.Rustepad.cli --version "$version" "$work/cli.pkg"
sed "s/@VERSION@/$version/g" packaging/macos/distribution.xml > "$work/distribution.xml"
productbuild --distribution "$work/distribution.xml" --package-path "$work" "$out"
