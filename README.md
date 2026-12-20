# Picasa Rebirth

A cross-platform Rust ([GPUI](https://www.gpui.rs)) photo viewer and always-on-top transparent overlay app for **macOS**, **Windows**, and **Linux** (Ubuntu, Debian, Fedora, Arch), combining **One Photo Viewer** shortcuts, shaders, and PNG background removal with **Picasa** zoom/slide/filmstrip animations.

## Building & Installing

### macOS
```bash
./packaging/install-macos.sh
# Builds, signs, and installs "Picasa Rebirth.app" into /Applications (or ~/Applications) and ./dist/
```

### Windows
Run in PowerShell:
```powershell
.\packaging\windows\install-windows.ps1
# Builds PicasaRebirth.exe + picasa-rebirth.ico, installs Start Menu/Desktop shortcuts, and creates dist\PicasaRebirth-Windows.zip
```

### Linux Distros (Ubuntu / Debian / Fedora / Arch)
Install required system libraries for GPUI, GTK file dialogs, and clipboard support:
```bash
# Ubuntu / Debian
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-3-dev libxkbcommon-dev \
  libwayland-dev libgl1-mesa-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-x11-dev libfontconfig1-dev libfreetype6-dev libvulkan-dev clang libclang-dev
./packaging/install-linux.sh
# Or build portable .tar.gz and .deb packages:
./packaging/build-linux-packages.sh
```

### CLI Options
- `--screenshot <file.png>`: Render 120 frames without stealing focus, save window PNG, and exit.
- `--reset-config`: Reset configuration to defaults.
- `<path>`: Open an image file or folder at startup.
