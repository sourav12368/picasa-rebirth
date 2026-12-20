#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

echo "Building optimized release binary..."
cargo build --release

python3 "$ROOT_DIR/packaging/generate_icons.py" "$ROOT_DIR"
rm -rf "$ROOT_DIR/packaging/macos/AppIcon.iconset"

BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_SVG_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"
ICON_PNG_DIR="$HOME/.local/share/icons/hicolor/512x512/apps"
mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_SVG_DIR" "$ICON_PNG_DIR"

install -m 755 "$ROOT_DIR/target/release/one-photo-viewer" "$BIN_DIR/picasa-rebirth"
ln -sf "$BIN_DIR/picasa-rebirth" "$BIN_DIR/one-photo-viewer"

cp "$ROOT_DIR/packaging/linux/picasa-rebirth.svg" "$ICON_SVG_DIR/picasa-rebirth.svg"
cp "$ROOT_DIR/packaging/linux/picasa-rebirth.png" "$ICON_PNG_DIR/picasa-rebirth.png"
for n in 16 24 32 48; do
  mkdir -p "$HOME/.local/share/icons/hicolor/${n}x${n}/apps"
  cp "$ROOT_DIR/packaging/linux/hicolor/${n}x${n}/apps/picasa-rebirth.png" "$HOME/.local/share/icons/hicolor/${n}x${n}/apps/picasa-rebirth.png"
done

cat > "$APP_DIR/picasa-rebirth.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Picasa Rebirth
Comment=Fast GPU photo viewer with background removal, animated filmstrip, and transparent overlay mode
Exec=$BIN_DIR/picasa-rebirth %F
Icon=picasa-rebirth
Terminal=false
Categories=Graphics;Viewer;2DGraphics;
MimeType=image/png;image/jpeg;image/gif;image/bmp;image/webp;image/tiff;inode/directory;
DESKTOP

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" || true
echo "Installed cleanly to $BIN_DIR/picasa-rebirth"
