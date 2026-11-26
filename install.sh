#!/usr/bin/env bash
# Wallforge installer: downloads the latest .deb from GitHub Releases and installs it.
set -euo pipefail

REPO="${WALLFORF_REPO:-YOUR_GITHUB_USERNAME/wallforge}"
API="https://api.github.com/repos/$REPO/releases/latest"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

command -v curl >/dev/null 2>&1 || { echo "curl is required." >&2; exit 1; }
command -v apt >/dev/null 2>&1 || { echo "This installer supports Debian-based systems with apt." >&2; exit 1; }

echo "Fetching the latest Wallforge release..."
ASSET_URL="$(curl -fsSL "$API" | grep -o '"browser_download_url": *"[^"]*\.deb"' | head -n1 | sed 's/.*"\(https[^"]*\.deb\)"/\1/')"

if [[ -z "$ASSET_URL" ]]; then
  echo "No .deb asset found in the latest GitHub release." >&2
  echo "Open https://github.com/$REPO/releases and download it manually." >&2
  exit 1
fi

DEB="$TMP/$(basename "$ASSET_URL")"
echo "Downloading $ASSET_URL"
curl -fL --retry 3 -o "$DEB" "$ASSET_URL"

echo "Installing $DEB"
sudo apt install -y "$DEB"

echo
echo "Wallforge installed."
echo "Try:"
echo "  wallforge add ~/Videos/Wallpapers"
echo "  wallforge set ~/Videos/Wallpapers/ocean.mp4"
echo "  wallforge status"
