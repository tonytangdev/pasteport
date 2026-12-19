#!/bin/sh
# Builds target/PhonePaste.app, signed for this Mac only: macOS refuses a copy
# that someone else downloads. .github/workflows/release.yml signs the one that
# people download.
#
# With a version (build-mac-app.sh 1.2.3) it is the app of a release, which runs
# on Intel Macs too. Without one it is quicker to build and only runs here.
set -eu

app=target/PhonePaste.app
version=${1:-}

# Both the compiler and the linker of C code read it, and Info.plist says the same.
MACOSX_DEPLOYMENT_TARGET=$(plutil -extract LSMinimumSystemVersion raw packaging/macos/Info.plist)
export MACOSX_DEPLOYMENT_TARGET

if [ -n "$version" ]; then
    # Only a release knows its version, so only a release updates itself: one you
    # built is signed by somebody else.
    export PHONEPASTE_VERSION="$version"
    set --
    for target in aarch64-apple-darwin x86_64-apple-darwin; do
        rustup target add "$target"
        cargo build --release --locked --target "$target"
        set -- "$@" "target/$target/release/phonepaste"
    done
    mkdir -p target/universal
    program=target/universal/phonepaste
    lipo -create "$@" -output "$program"
else
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
    cargo build --release --locked
    program=target/release/phonepaste
fi

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$program" "$app/Contents/MacOS/phonepaste"
cp packaging/macos/Info.plist "$app/Contents/Info.plist"
cp assets/arrival.wav "$app/Contents/Resources/arrival.wav"
for key in CFBundleShortVersionString CFBundleVersion; do
    plutil -insert "$key" -string "$version" "$app/Contents/Info.plist"
done

# The iOS app's icon, so that there is one picture to change.
icons=$(mktemp -d)/PhonePaste.iconset
mkdir "$icons"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z $size $size ios/App/Assets.xcassets/AppIcon.appiconset/icon.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    sips -z $double $double ios/App/Assets.xcassets/AppIcon.appiconset/icon.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil --convert icns --output "$app/Contents/Resources/PhonePaste.icns" "$icons"
rm -r "$(dirname "$icons")"

codesign --force --sign - "$app"
echo "Built $app"
