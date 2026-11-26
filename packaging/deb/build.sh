#!/usr/bin/env bash
set -euo pipefail

SOURCE_DIR="${1:-$(pwd)}"
VERSION="$(grep -m1 '^version' "$SOURCE_DIR/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')"
ARCH="$(dpkg --print-architecture)"
WORK="$(mktemp -d)"
PKG="$WORK/wallforge_${VERSION}_amd64"
mkdir -p "$PKG/DEBIAN" "$PKG/usr/bin"

cargo build --release --manifest-path "$SOURCE_DIR/Cargo.toml"
install -m 755 "$SOURCE_DIR/target/release/wallforge" "$PKG/usr/bin/wallforge"

cmake -S "$SOURCE_DIR" -B "$SOURCE_DIR/build" \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$PKG/usr"
cmake --install "$SOURCE_DIR/build"

cat > "$PKG/DEBIAN/control" <<EOF
Package: wallforge
Version: $VERSION
Architecture: $ARCH
Maintainer: Wallforge contributors <wallforge@example.invalid>
Depends: plasma-desktop, qml6-module-qtquick, qml6-module-qtquick-controls, qml6-module-qtquick-layouts, qml6-module-qtmultimedia, libqt6multimedia6, kwin
Recommends: plasma-workspace
Section: kde
Priority: optional
Description: Offline looping video wallpapers for KDE Plasma 6 on Wayland
 Wallforge plays local video files as KDE Plasma wallpapers, with configurable
 FPS, automatic pause for fullscreen windows, and safe fallback to a static
 Plasma wallpaper.
EOF

dpkg-deb --build "$PKG" "$SOURCE_DIR/packaging/deb/wallforge_${VERSION}_amd64.deb"
rm -rf "$WORK"
echo "Built: $SOURCE_DIR/packaging/deb/wallforge_${VERSION}_amd64.deb"
