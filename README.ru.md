# Wallforge

Офлайн зацикленные видеообои для KDE Plasma 6 на Wayland.

## Установка

```bash
curl -fsSL https://raw.githubusercontent.com/YOUR_GITHUB_USERNAME/wallforge/main/install.sh -o install-wallforge.sh
bash install-wallforge.sh
```

Установщик скачивает последний `.deb` из GitHub Releases и устанавливает его через `apt`.

## Использование

```bash
wallforge add ~/Видео/Обои
wallforge set ~/Видео/Обои/ocean.mp4
wallforge status
wallforge pause
wallforge resume
```

Затем откройте **Параметры системы → Обои** и выберите **Wallforge Video Wallpaper**.

## Удаление

```bash
curl -fsSL https://raw.githubusercontent.com/YOUR_GITHUB_USERNAME/wallforge/main/uninstall.sh | bash
```

## Сборка из исходников

```bash
make test
make build
make deb
```
