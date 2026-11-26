# Wallforge

Offline looping video wallpapers for KDE Plasma 6 on Wayland.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/YOUR_GITHUB_USERNAME/wallforge/main/install.sh -o install-wallforge.sh
bash install-wallforge.sh
```

The installer downloads the latest `.deb` from GitHub Releases and installs it with `apt`.

## Use

```bash
wallforge add ~/Videos/Wallpapers
wallforge set ~/Videos/Wallpapers/ocean.mp4
wallforge status
wallforge pause
wallforge resume
```

Then open **System Settings → Wallpaper** and select **Wallforge Video Wallpaper**.

## Remove

```bash
curl -fsSL https://raw.githubusercontent.com/YOUR_GITHUB_USERNAME/wallforge/main/uninstall.sh | bash
```

## Build from source

```bash
make test
make build
make deb
```

Russian documentation: `README.ru.md`.
