#!/usr/bin/env bash
set -euo pipefail

bundle=src-tauri/target/universal-apple-darwin/release/bundle
app="$bundle/macos/Skycard.app"
extension="$app/Contents/PlugIns/SkycardWidget.appex"
work_dir="$(mktemp -d)"
trap 'rm -r "$work_dir"' EXIT
mkdir -p "$extension/Contents/MacOS" "$bundle/dmg" "$work_dir/image"
cp macos-widget/Info.plist "$extension/Contents/Info.plist"
plutil -lint "$extension/Contents/Info.plist"

sdk="$(xcrun --sdk macosx --show-sdk-path)"
for arch in arm64 x86_64; do
    xcrun swiftc -sdk "$sdk" -target "$arch-apple-macos14.0" -parse-as-library -application-extension -O \
        macos-widget/SkycardWidget.swift -o "$work_dir/SkycardWidget-$arch"
done
xcrun lipo -create "$work_dir/SkycardWidget-arm64" "$work_dir/SkycardWidget-x86_64" \
    -output "$extension/Contents/MacOS/SkycardWidget"
xcrun lipo -verify_arch arm64 x86_64 "$extension/Contents/MacOS/SkycardWidget"
xcrun lipo -verify_arch arm64 x86_64 "$app/Contents/MacOS/skycard"

identity="${APPLE_SIGNING_IDENTITY:--}"
codesign --force --sign "$identity" --entitlements macos-widget/widget.entitlements "$extension"
codesign --force --sign "$identity" "$app"
codesign --verify --deep --strict --verbose=2 "$app"

ditto "$app" "$work_dir/image/Skycard.app"
ln -s /Applications "$work_dir/image/Applications"
hdiutil create -volname Skycard -srcfolder "$work_dir/image" -format UDZO \
    "$bundle/dmg/Skycard-0.1.0-macOS-universal.dmg"
