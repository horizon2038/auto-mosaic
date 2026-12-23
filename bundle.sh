#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release --locked
app="dist/Auto Mosaic.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp assets/Info.plist "$app/Contents/Info.plist"
cp LICENSE assets/AutoMosaic.icns "$app/Contents/Resources/"
install -m 755 target/release/auto-mosaic "$app/Contents/MacOS/auto-mosaic"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
printf 'Built %s\n' "$app"
