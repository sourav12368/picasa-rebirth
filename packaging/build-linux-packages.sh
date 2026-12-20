#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

echo "Building optimized Linux release binary..."
cargo build --release
python3 "$ROOT_DIR/packaging/generate_icons.py" "$ROOT_DIR"
rm -rf "$ROOT_DIR/packaging/macos/AppIcon.iconset"

DIST_DIR="$ROOT_DIR/dist/picasa-rebirth-linux-x86_64"
rm -rf "$DIST_DIR"
mkdir -p "$DIST_DIR/bin" "$DIST_DIR/share/applications" "$DIST_DIR/share/icons/hicolor/512x512/apps" "$DIST_DIR/share/icons/hicolor/scalable/apps"
cp "$ROOT_DIR/target/release/one-photo-viewer" "$DIST_DIR/bin/picasa-rebirth"
cp "$ROOT_DIR/packaging/linux/picasa-rebirth.png" "$DIST_DIR/share/icons/hicolor/512x512/apps/picasa-rebirth.png"
cp "$ROOT_DIR/packaging/linux/picasa-rebirth.svg" "$DIST_DIR/share/icons/hicolor/scalable/apps/picasa-rebirth.svg"
cp -r "$ROOT_DIR"/packaging/linux/hicolor/* "$DIST_DIR/share/icons/hicolor/"
cat > "$DIST_DIR/share/applications/picasa-rebirth.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Picasa Rebirth
Comment=Fast GPU photo viewer with background removal, animated filmstrip, and transparent overlay mode
Exec=picasa-rebirth %F
Icon=picasa-rebirth
Terminal=false
Categories=Graphics;Viewer;2DGraphics;
MimeType=image/png;image/jpeg;image/gif;image/bmp;image/webp;image/tiff;inode/directory;
DESKTOP
tar -czf "$ROOT_DIR/dist/picasa-rebirth-linux.tar.gz" -C "$ROOT_DIR/dist" "picasa-rebirth-linux-x86_64"

if command -v dpkg-deb >/dev/null 2>&1; then
  ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
  DEB_ROOT="$ROOT_DIR/dist/deb_pkg"
  rm -rf "$DEB_ROOT"
  mkdir -p "$DEB_ROOT/DEBIAN" "$DEB_ROOT/usr/bin" "$DEB_ROOT/usr/share/applications" "$DEB_ROOT/usr/share/icons/hicolor/512x512/apps" "$DEB_ROOT/usr/share/icons/hicolor/scalable/apps"
  cp "$ROOT_DIR/target/release/one-photo-viewer" "$DEB_ROOT/usr/bin/picasa-rebirth"
  cp "$ROOT_DIR/packaging/linux/picasa-rebirth.png" "$DEB_ROOT/usr/share/icons/hicolor/512x512/apps/picasa-rebirth.png"
  cp "$ROOT_DIR/packaging/linux/picasa-rebirth.svg" "$DEB_ROOT/usr/share/icons/hicolor/scalable/apps/picasa-rebirth.svg"
  cp -r "$ROOT_DIR"/packaging/linux/hicolor/* "$DEB_ROOT/usr/share/icons/hicolor/"
  cp "$DIST_DIR/share/applications/picasa-rebirth.desktop" "$DEB_ROOT/usr/share/applications/picasa-rebirth.desktop"
  cat > "$DEB_ROOT/DEBIAN/control" <<CTL
Package: picasa-rebirth
Version: 1.21.0
Section: graphics
Priority: optional
Architecture: $ARCH
Maintainer: Picasa Rebirth
Description: Fast Rust/GPUI photo viewer with animated filmstrip and transparent overlay
CTL
  dpkg-deb --build "$DEB_ROOT" "$ROOT_DIR/dist/picasa-rebirth_1.21.0_${ARCH}.deb"
  rm -rf "$DEB_ROOT"
fi
echo "Linux packages ready in $ROOT_DIR/dist/"
