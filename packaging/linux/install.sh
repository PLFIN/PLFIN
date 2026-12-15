#!/usr/bin/env sh
# Installs the unpacked PLFIN release into the current user's XDG prefix.
#
# Usage:
#   ./install.sh
#   PREFIX=/usr/local ./install.sh
set -eu

PREFIX="${PREFIX:-$HOME/.local}"
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

install -Dm755 "$HERE/plfin-bin" "$PREFIX/bin/plfin-bin"
install -Dm755 "$HERE/plfin" "$PREFIX/bin/plfin"
install -Dm644 "$HERE/com.plfin.PLFIN.desktop" \
  "$PREFIX/share/applications/com.plfin.PLFIN.desktop"
install -Dm644 "$HERE/plfin.svg" \
  "$PREFIX/share/icons/hicolor/scalable/apps/plfin.svg"
install -Dm644 "$HERE/plfin.png" \
  "$PREFIX/share/icons/hicolor/256x256/apps/plfin.png"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true
fi

printf 'Installed PLFIN into %s\n' "$PREFIX"
printf 'Make sure %s/bin is on your PATH.\n' "$PREFIX"
