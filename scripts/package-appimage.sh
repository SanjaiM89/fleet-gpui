#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"
VERSION="${VERSION:-0.1.0}"
ARCH="x86_64"
OUTDIR="$ROOT/dist"
APPDIR="$ROOT/target/appimage/Keel.AppDir"
mkdir -p "$OUTDIR"
rm -rf "$APPDIR"
cargo build --release -p keel
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/256x256/apps"
cp target/release/keel "$APPDIR/usr/bin/keel"
cp packaging/linux/keel.desktop "$APPDIR/usr/share/applications/keel.desktop"
# simple icon placeholder from existing asset if present
if [ -f assets/imported/icons/folder.svg ]; then cp assets/imported/icons/folder.svg "$APPDIR/usr/share/icons/hicolor/256x256/apps/keel.svg"; fi
ln -sf usr/bin/keel "$APPDIR/AppRun"
cp packaging/linux/keel.desktop "$APPDIR/keel.desktop"
if [ -f "$APPDIR/usr/share/icons/hicolor/256x256/apps/keel.svg" ]; then ln -sf usr/share/icons/hicolor/256x256/apps/keel.svg "$APPDIR/keel.svg"; fi
APPIMAGE="$OUTDIR/keel-${VERSION}-${ARCH}.AppImage"
if command -v appimagetool >/dev/null 2>&1; then
  appimagetool "$APPDIR" "$APPIMAGE"
elif command -v linuxdeploy >/dev/null 2>&1; then
  linuxdeploy --appdir "$APPDIR" --output appimage || true
else
  echo "appimagetool/linuxdeploy not found; AppDir prepared at $APPDIR" >&2
  echo "NO_APPIMAGETOOL" > "$OUTDIR/.appimage-status"
  exit 0
fi
sha256sum "$APPIMAGE" | tee "$OUTDIR/keel-${VERSION}-${ARCH}.AppImage.sha256"
