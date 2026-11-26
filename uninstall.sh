#!/usr/bin/env bash
set -euo pipefail
command -v apt >/dev/null 2>&1 || { echo "This uninstaller supports Debian-based systems with apt." >&2; exit 1; }
sudo apt remove -y wallforge
sudo apt autoremove -y
