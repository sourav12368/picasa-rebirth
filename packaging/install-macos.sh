#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

APP_NAME="Picasa Rebirth.app"
DIST_APP="$ROOT_DIR/dist/$APP_NAME"
INSTALL_DIR="/Applications"
if [ ! -w "$INSTALL_DIR" ]; then
  INSTALL_DIR="$HOME/Applications"
  mkdir -p "$INSTALL_DIR"
fi
TARGET_APP="$INSTALL_DIR/$APP_NAME"

echo "Building optimized release binary..."
cargo build --release

echo "Generating Picasa Rebirth icons (flipped opposite-color logo)..."
python3 "$ROOT_DIR/packaging/generate_icons.py" "$ROOT_DIR"
ICONSET_DIR="$ROOT_DIR/packaging/macos/AppIcon.iconset"
ICNS_PATH="$ROOT_DIR/packaging/macos/AppIcon.icns"
iconutil -c icns "$ICONSET_DIR" -o "$ICNS_PATH"
rm -rf "$ICONSET_DIR"

echo "Packaging app bundle at $DIST_APP..."
rm -rf "$DIST_APP" "$ROOT_DIR/dist/One Photo Viewer.app"
mkdir -p "$DIST_APP/Contents/MacOS" "$DIST_APP/Contents/Resources"
cp "$ROOT_DIR/target/release/one-photo-viewer" "$DIST_APP/Contents/MacOS/one-photo-viewer"
cp "$ROOT_DIR/packaging/macos/Info.plist" "$DIST_APP/Contents/Info.plist"
cp "$ICNS_PATH" "$DIST_APP/Contents/Resources/AppIcon.icns"
chmod +x "$DIST_APP/Contents/MacOS/one-photo-viewer"
codesign --force --deep --sign - "$DIST_APP"

echo "Installing to $TARGET_APP..."
rm -rf "$TARGET_APP" "$INSTALL_DIR/One Photo Viewer.app"
cp -R "$DIST_APP" "$TARGET_APP"
codesign --force --deep --sign - "$TARGET_APP"

LSREG="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [ -x "$LSREG" ]; then
  "$LSREG" -f "$TARGET_APP" >/dev/null 2>&1 || true
fi

echo "Installed cleanly: $TARGET_APP"
