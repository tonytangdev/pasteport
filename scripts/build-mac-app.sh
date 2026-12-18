#!/bin/sh
# Builds target/Pasteport.app. It is signed for this Mac only: a copy
# downloaded by someone else would be refused until it is notarised.
set -eu

app=target/Pasteport.app
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

cargo build --release --locked
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/pasteport "$app/Contents/MacOS/pasteport"
cp packaging/macos/Info.plist "$app/Contents/Info.plist"
for key in CFBundleShortVersionString CFBundleVersion; do
    plutil -insert "$key" -string "$version" "$app/Contents/Info.plist"
done

# The iOS app's icon, so that there is one picture to change.
icons=$(mktemp -d)/Pasteport.iconset
mkdir "$icons"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z $size $size ios/App/Assets.xcassets/AppIcon.appiconset/icon.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    sips -z $double $double ios/App/Assets.xcassets/AppIcon.appiconset/icon.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns --output "$app/Contents/Resources/Pasteport.icns" "$icons"
rm -r "$(dirname "$icons")"

codesign --force --sign - "$app"
echo "Built $app"
