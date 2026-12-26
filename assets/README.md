# The ePubLift icon

`logo.svg` is the master: a grey and an orange bookmark ribbon over the app's
LCD page, the orange one hanging higher (the book after the upgrade). Drawn
2026-12-06 in the desktop app's palette (graphite `#2C2D30`, LCD `#CBD0C7`,
orange `#E85E22`). Every other file is rendered from it with
[resvg](https://github.com/linebender/resvg) (pure Rust) and, for macOS,
`iconutil`; nothing renders it at build time.

| File | Size | Used by |
|---|---|---|
| `assets/logo.png` | 512 | README, GitHub organisation avatar |
| `epublift-gui/assets/AppIcon.icns` | 16–1024 | macOS app bundle (`gui-release.yml`) |
| `epublift-gui/assets/AppIcon.ico` | 16–256 | Windows program file (`epublift-gui/build.rs`) |
| `epublift-gui/windows/Assets/` | 16–600 | Microsoft Store package (`epublift-gui/windows/README.md`) |
| `assets/logo.svg` as `ePubLift.svg` | vector | Linux applications menu (`epublift-gui/linux/add-to-menu.sh`) |
| `epublift-gui/assets/icon-256.png` | 256 | desktop app window and taskbar (`app_icon` in `main.rs`) |
| `epublift-web/static/favicon.svg` | vector | web favicon |
| `epublift-web/static/favicon-32.png` | 32 | web favicon fallback, `/favicon.ico` |
| `epublift-web/static/apple-touch-icon.png` | 180 | iOS home screen |

After a change to `logo.svg`, render them again:

```sh
cargo install resvg
d=$(mktemp -d)/AppIcon.iconset; mkdir -p "$d"
for s in 16 32 128 256 512; do
  resvg -w $s -h $s assets/logo.svg "$d/icon_${s}x${s}.png"
  resvg -w $((s*2)) -h $((s*2)) assets/logo.svg "$d/icon_${s}x${s}@2x.png"
done
iconutil -c icns "$d" -o epublift-gui/assets/AppIcon.icns
for s in 16 20 24 32 40 48 64 256; do resvg -w $s -h $s assets/logo.svg "$d/$s.png"; done
python3 -I epublift-gui/tools/ico.py epublift-gui/assets/AppIcon.ico "$d"/{16,20,24,32,40,48,64,256}.png
resvg -w 256 -h 256 assets/logo.svg epublift-gui/assets/icon-256.png
resvg -w 512 -h 512 assets/logo.svg assets/logo.png
epublift-gui/tools/msix_icons.sh
cp assets/logo.svg epublift-web/static/favicon.svg
resvg -w 32 -h 32 assets/logo.svg epublift-web/static/favicon-32.png
resvg -w 180 -h 180 assets/logo.svg epublift-web/static/apple-touch-icon.png
```

The web build embeds its three files, so the image is built again after a
change; the desktop app embeds `icon-256.png`.
