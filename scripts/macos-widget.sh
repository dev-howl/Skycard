#!/usr/bin/env bash
set -euo pipefail

bundle=src-tauri/target/universal-apple-darwin/release/bundle
app="$bundle/macos/Skycard.app"
extension="$app/Contents/PlugIns/SkycardWidget.appex"
work_dir="$(mktemp -d)"
trap 'rm -r "$work_dir"' EXIT
mkdir -p "$app/Contents/PlugIns" "$bundle/dmg" "$work_dir/image"

# Build with Xcode's app-extension target so WidgetKit gets its native launch entry point.
xcodebuild -project macos-widget/SkycardWidget.xcodeproj -target SkycardWidget \
    -configuration Release -sdk macosx ARCHS="arm64 x86_64" ONLY_ACTIVE_ARCH=NO \
    CODE_SIGNING_ALLOWED=NO CONFIGURATION_BUILD_DIR="$work_dir/widget" build
ditto "$work_dir/widget/SkycardWidget.appex" "$extension"
plutil -lint "$extension/Contents/Info.plist"
xcrun lipo "$extension/Contents/MacOS/SkycardWidget" -verify_arch arm64 x86_64
xcrun lipo "$app/Contents/MacOS/skycard" -verify_arch arm64 x86_64

identity="${APPLE_SIGNING_IDENTITY:--}"
codesign --force --sign "$identity" --entitlements macos-widget/widget.entitlements "$extension"
codesign --force --sign "$identity" "$app"
codesign --verify --deep --strict --verbose=2 "$app"

archive="$bundle/macos/Skycard.app.tar.gz"
tar -czf "$archive" -C "$bundle/macos" Skycard.app
npm run tauri -- signer sign "$archive" --app-version "$(node -p "require('./package.json').version")"

ditto "$app" "$work_dir/image/Skycard.app"
ln -s /Applications "$work_dir/image/Applications"
hdiutil create -volname Skycard -srcfolder "$work_dir/image" -format UDZO \
    "$bundle/dmg/Skycard-0.1.12-macOS-universal.dmg"
