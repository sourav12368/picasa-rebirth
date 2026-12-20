# Picasa Rebirth User Guide

A simple, step-by-step guide to using Picasa Rebirth. No technical knowledge needed.

## Contents

1. [Installing](#1-installing)
2. [First launch and the Library](#2-first-launch-and-the-library)
3. [Opening a single photo without importing](#3-opening-a-single-photo-without-importing)
4. [The Viewer](#4-the-viewer)
5. [Editing](#5-editing)
6. [Slideshow](#6-slideshow)
7. [Overlay and Ghost mode](#7-overlay-and-ghost-mode)
8. [Right-click menus](#8-right-click-menus)
9. [Settings, keyboard shortcuts and macros](#9-settings-keyboard-shortcuts-and-macros)
10. [Uninstalling](#10-uninstalling)
11. [Troubleshooting and FAQ](#11-troubleshooting-and-faq)

---

## 1. Installing

Download the file for your system from the [Releases page](https://github.com/sourav12368/picasa-rebirth/releases/latest).

### Windows
1. Download `PicasaRebirth-Windows.zip` and unzip it anywhere (for example your Documents folder).
2. Double-click `PicasaRebirth.exe`.
3. **First-launch warning:** Windows SmartScreen may say "Windows protected your PC", because the app is not code-signed yet. Click **More info**, then **Run anyway**. You only need to do this once.

There is no installer in the download. The app runs straight from the folder. To get Start Menu and Desktop shortcuts and an "Open with" entry for photos, see [the install script note](#faq-install-script).

### macOS
> **Note:** the macOS and Linux downloads for 2.0.0 are coming soon. Until they appear on the Releases page, see [Build from source](../README.md#build-from-source).

1. Download and unzip `PicasaRebirth-macOS.zip`.
2. Drag **Picasa Rebirth.app** into your **Applications** folder.
3. **First-launch warning:** the app is not signed or notarized yet, so macOS may refuse to open it. **Right-click the app, choose Open**, then click **Open** in the dialog. After that it opens normally.

### Linux
> **Note:** the macOS and Linux downloads for 2.0.0 are coming soon. Until they appear on the Releases page, see [Build from source](../README.md#build-from-source).

1. Download and unzip `PicasaRebirth-Linux.zip`. It contains a `.deb` package and a `tar.gz`.
2. On Ubuntu or Debian, install the `.deb`:
   ```sh
   sudo apt install ./picasa-rebirth_2.0.0_*.deb
   ```
   On other systems, extract `picasa-rebirth-linux.tar.gz` and run `bin/picasa-rebirth`.
3. Start **Picasa Rebirth** from your application menu, or type `picasa-rebirth` in a terminal.

If the app does not start, see [Missing libraries on Linux](#faq-linux).

---

## 2. First launch and the Library

When you start the app you see the **Library**, your home screen.

<img src="images/library.png" alt="The Library" width="720">

### Adding folders
- Click **Add Folder** at the bottom of the sidebar, or press `Ctrl+Shift+O`.
- You can also **drag a folder** from your file manager onto the window.
- The app only reads your folders. Your photos stay where they are.

### Finding your way around
- **Sidebar:** your folders are grouped by **year** and show how many photos each has. Click a folder to see only its photos.
- **All photos** shows everything. **Starred** shows only the photos you starred.
- **Search** (top right) filters photos by name as you type.
- **Thumbnail size:** drag the slider at the top to make thumbnails bigger or smaller.
- **Select all** (top right of a folder section) selects every photo in that folder.
- The small button with two arrows changes the sort order.
- The moon / sun button switches between dark and light themes.

### Stars
Open a photo and click the star in the control bar (or choose **Star** in the right-click menu) to mark a favourite. Starred photos appear under **Starred** in the sidebar.

### The Photo Tray
The bar at the bottom of the Library is the **Photo Tray**. Drop photos there to hold a small selection. Click **Actions...** to work on the held photos:

- Play slideshow
- Export PNG copies...
- Rotate left or right and export...
- Print first photo...
- Make GIF...
- Copy first photo
- Rename first photo...
- Move to Trash...

Double-click any thumbnail to open it in the Viewer.

---

## 3. Opening a single photo without importing

You do **not** have to add a folder to the Library just to look at a picture. Any of these open a photo straight in the Viewer:

- **Double-click** an image file in your file manager (if Picasa Rebirth is your default viewer).
- Right-click an image and choose **Open with > Picasa Rebirth**.
- Press `Ctrl+O` in the app and pick a file.
- **Drag** an image file onto the app window.

The other photos in the same folder are available as a filmstrip and with the arrow keys, but nothing is added to your Library.

Supported formats include JPEG, PNG, GIF, BMP, TIFF, WebP, ICO, TGA, DDS, HDR, QOI and PNM.

---

## 4. The Viewer

The Viewer is a dark, full-window view with a floating control bar at the bottom.

<img src="images/viewer-filmstrip.png" alt="The Viewer with filmstrip" width="720">

### Moving between photos
- Press `Left` and `Right`, click the arrows in the control bar, or click a thumbnail in the filmstrip.
- Click **Library** (top left) to go back to the Library.

### Zoom, fit and pan
- `+` and `-` zoom in and out. The mouse wheel also zooms.
- Press `0` to switch between **Fit** (whole photo visible) and **100%**.
- When zoomed in, drag the photo to move it, or use `W` `A` `S` `D`.

### The filmstrip
The row of thumbnails under the photo is the **filmstrip**. Show or hide it with `Ctrl+2`, or choose **Show filmstrip** in the right-click menu. `Ctrl+3` makes it auto-hide.

### Info, rotate, star
- `Ctrl+D` shows or hides the **info** bar (file name, size and more). `Ctrl+I` opens the full EXIF details.
- `Ctrl+Left` and `Ctrl+Right` rotate the photo.
- Click the star to mark it as a favourite.

### Animated GIFs
GIFs and other animations play automatically. Press `Shift+G` to play or pause the animation, and `PageUp` / `PageDown` to step through its frames.

### Other handy keys
`F11` fullscreen, `F5` reload the photo, `Delete` move to Trash, `F2` rename.

---

## 5. Editing

Open a photo and click the **Edit** button (the sliders icon in the control bar), or choose **Edit** in the right-click menu. The edit panel slides in on the right.

<img src="images/edit-panel.png" alt="The Edit panel" width="720">

The panel has three tabs:

| Tab | What it does |
|---|---|
| **Basic Fixes** | Auto enhance, Crop, Straighten, Red-eye, Retouch, Fill light, Text, Resize, Remove background, Flip, Rotate, Colour picker and Noise removal |
| **Tuning** | Sliders for Fill light, Highlights, Shadows, Exposure, Contrast, Temperature, Saturation, Sharpen, Hue, Gamma, Tint, Red, Green, Blue and Opacity |
| **Effects** | One-click looks: Monochrome, Sepia, Warm, Cool, Negative, Soft focus and Vivid (choose **None** to remove) |

### Working with the tools
1. Pick a tool. Follow the hint shown (for example "Drag across the image to select a crop").
2. Adjust the sliders or the selection.
3. Click **Apply** to keep the change, or **Cancel** to drop it.

### Undo, Redo and Reset
At the bottom of the panel:
- **Undo** and **Redo** step back and forward through your edits.
- **Reset** goes back to the original photo.
- **Done** closes the panel and keeps your changes.

### Save vs Save as
Your edits are not written to disk until you save.
- **Save** (`Ctrl+S`) replaces the original file.
- **Save as...** (`Ctrl+Alt+S`) saves a new file and leaves the original untouched. Choose this if you are unsure.

Both are also in the right-click menu. The default save format and JPEG quality are in **Settings > General**.

---

## 6. Slideshow

Press `Space` in the Viewer to **start or pause** the slideshow. A small label at the top shows what is happening, such as "Slideshow · 7.5 s" or "Paused".

<img src="images/slideshow-popover.png" alt="Slideshow interval popover" width="720">

### Choosing the timing
Click the small interval button next to the play button in the control bar (it shows something like `3s`). A popover opens with:

- **Presets:** 2 s, 3 s, 5 s, 10 s, 15 s, 30 s or 60 s. Click one to choose it.
- **Manual advance:** no timer. The photo changes only when you move it yourself.
- **Manual timer:** type any number of seconds from 0.5 to 3600 in the box and click **Set**. For example `7.5`.
- **Play** or **Pause** starts or stops the slideshow from the popover.

You can also open the right-click menu and use **Slideshow interval**, or set everything in **Settings > General > Slideshow**.

### Manual advance
In manual advance mode the slideshow runs full-screen and moves on only when you press the arrow keys or click. It is ideal for presenting photos at your own pace.

### Stopping
Press `Space` again to pause. `Esc` also stops the slideshow (if a menu or popover is open, the first `Esc` closes that instead).

In **Settings > General > Slideshow** you can also turn on **Start slideshow on open** and a **Ken-Burns zoom effect**.

---

## 7. Overlay and Ghost mode

These features turn the Viewer into a reference window that floats over your other apps. They are handy for tracing, comparing or following a picture while you work.

<img src="images/ghost-mode.png" alt="Ghost mode with the opacity slider" width="720">

| Feature | Key | What it does |
|---|---|---|
| **Pin** (always on top) | `F4` | Keeps the window above all others |
| **Ghost** | `Alt+G` | Makes the window see-through (58% by default) and pins it |
| **Opacity** | `Alt+Up` / `Alt+Down` | Change see-through level in 5% steps. The opacity slider is in the menu under **Overlay** |
| **Click-through ("Pass")** | `\` | Lets your mouse clicks go to the app **behind** the window |
| **Border style** | `F12` | Cycles through border styles |
| **Fullscreen** | `F11` | Fullscreen, also available in overlay mode |

The **Pin**, **Ghost**, **Pass** and zoom-level buttons are also shown at the top right of the Viewer.

### Getting control back after click-through
When click-through is on, the window ignores your mouse, so you cannot click it. To get control back, **press the backslash key (`\`)** at any time. Picasa Rebirth shows a message saying screen control has returned to it. If you ever lose track, `Alt+G` and `F4` toggle ghost and pin again.

> Click-through needs support from your operating system. If your system does not support it, the app shows a message instead of switching it on.

---

## 8. Right-click menus

Right-click anywhere in the Library or Viewer and the menu opens **right at your pointer**.

<img src="images/viewer-menu.png" alt="Viewer right-click menu" width="720">

**In the Library:** Open Image..., Add Folder..., Show filmstrip, and the submenus View, Overlay and Tools.

**In the Viewer:** Edit, Library, Open..., Save, Save as..., Slideshow, Slideshow interval, Star, Info, Rotate left, Rotate right, Show filmstrip, and the submenus:
- **View**: previous / next photo, zoom, Fit / 100%, background (black, white, transparent), theme, border, rounded corners, move/zoom window and fullscreen.
- **Overlay**: Always on top, Ghost overlay, Opacity slider and Hand over control.
- **Tools**: Files and tools..., Settings..., Shortcuts..., Macros..., Config editor..., Help and About.

Items with a tick are switched on. Keyboard shortcuts are shown on the right of each item.

**Files and tools...** opens a list of file actions: Save, Save as, Copy, Cut, Paste, Show in folder, Open with..., Set as wallpaper, Rename, Print, EXIF, Show on map, Make GIF and Move to Trash.

---

## 9. Settings, keyboard shortcuts and macros

Open Settings with `Ctrl+,` or from the right-click menu under **Tools**.

<img src="images/settings-dark.png" alt="Settings window in dark theme" width="720">

| Tab | What you can change |
|---|---|
| **General** | Opening and window behaviour, navigation (loop, shuffle, step rate), slideshow options, default save format and JPEG quality |
| **Appearance** | Theme (Light, Dark, System, Mixed), reduced transparency, smooth zoom, interface size, toolbar, filmstrip and thumbnail size |
| **Shortcuts** | See every shortcut and remap keys |
| **Overlay** | Pin, ghost opacity, border and chrome options |
| **Advanced** | Raw config and read-only options |

### Most useful shortcuts

| Action | Keys |
|---|---|
| Previous / next photo | `Left` / `Right` (also `R` / `F`) |
| Zoom in / out | `+` / `-` (or `Up` / `Down`) |
| Fit / 100% | `0` (or `E`) |
| Pan | `W` `A` `S` `D` |
| Start / pause slideshow | `Space` |
| Start / stop slideshow (separate keys) | `F9` / `F10` |
| Play / pause animation, step frames | `Shift+G`, `PageUp` / `PageDown` |
| Rotate left / right | `Ctrl+Left` / `Ctrl+Right` |
| Mirror horizontally / vertically | `Shift+Left` or `Shift+Right` / `Shift+Up` or `Shift+Down` |
| Toggle toolbar / filmstrip / auto-hide filmstrip | `Ctrl+1` / `Ctrl+2` / `Ctrl+3` |
| Info bar | `Ctrl+D` |
| Fullscreen | `F11` |
| Reload photo | `F5` |
| Move/zoom the whole window | `F3` |
| Black / white / transparent background | `F6` / `F7` / `F8` |
| Dark / light theme | `Ctrl+F6` / `Ctrl+F7` |
| Pin / ghost / click-through | `F4` / `Alt+G` / `\` |
| Ghost opacity | `Alt+Up` / `Alt+Down` |
| Border style | `F12` |
| Open photo | `Ctrl+O` |
| Add folder | `Ctrl+Shift+O` |
| Save / Save as | `Ctrl+S` / `Ctrl+Alt+S` |
| Copy / Cut / Paste | `Ctrl+C` / `Ctrl+X` / `Ctrl+V` |
| Open with another app | `Ctrl+E` |
| Show in folder | `Ctrl+F` |
| Set as wallpaper | `Ctrl+B` |
| Rename | `F2` |
| Move to Trash / delete permanently | `Delete` / `Shift+Delete` |
| EXIF details / show on map | `Ctrl+I` / `Shift+I` |
| Make GIF | `Ctrl+G` |
| Print / print directly | `Ctrl+P` / `Shift+P` |
| Settings / Shortcuts / Macros | `Ctrl+,` / `Ctrl+K` / `Ctrl+M` |
| Config editor | `Ctrl+T` |
| Help / About | `F1` / `Ctrl+F1` |
| Back / close dialogs | `Esc` |

### Changing a shortcut
1. Open **Settings > Shortcuts** (`Ctrl+K`).
2. Click **Record remap**.
3. Press the **original** key, then press the **new** key you want it to do.
4. Click **Apply & Save**.

There are ready-made presets such as **Disable Space**, **Exit by Escape** and **Simplify Ctrl**. **Reset all** clears your changes.

### Macros
A macro replays a list of key presses on many photos, which is great for repetitive jobs.
1. Press `Ctrl+M` to open **Macros**.
2. Click **Record Keys**, do your steps, then **Stop Recording**. Or load a preset such as **Rotate Right + Save + Next**.
3. Use **Loop Start** and **Loop End** to repeat steps, and **Add Delay** to wait between them.
4. Click **Run** to play it. **Stop Run** cancels. **Save macro** and **Open macro** keep your macros as files.

---

## 10. Uninstalling

- **Windows:** delete the folder you unzipped. If you used the install script, also delete `%LOCALAPPDATA%\Programs\Picasa Rebirth` and the Start Menu and Desktop shortcuts.
- **macOS:** drag **Picasa Rebirth.app** from Applications to the Trash.
- **Linux:** `sudo apt remove picasa-rebirth` if you used the `.deb`, or delete the extracted folder.

To also remove your settings, delete the settings folder listed in [Where settings are stored](#faq-settings).

---

## 11. Troubleshooting and FAQ

**Windows says "Windows protected your PC".**
This is SmartScreen, because the app is not code-signed. Click **More info**, then **Run anyway**.

**macOS says the app cannot be opened or is from an unidentified developer.**
Right-click the app, choose **Open**, then click **Open**. You only need to do this once. You can also allow it in **System Settings > Privacy & Security**.

<a id="faq-linux"></a>
**Linux: the app does not start or complains about a missing library.**
The app needs common desktop libraries. On Ubuntu or Debian install them with:
```sh
sudo apt-get install -y libgtk-3-0 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 libfontconfig1 libfreetype6 libvulkan1
```
Then start it again from a terminal (`picasa-rebirth`) to see any message.

<a id="faq-install-script"></a>
**How do I get Start Menu shortcuts and "Open with" on Windows?**
If you have the source code, run `packaging/windows/install-windows.ps1` in PowerShell. It installs for your user only, adds Start Menu and Desktop shortcuts, and registers Picasa Rebirth in "Open with" for images. It does not change your default photo app.

**Click-through is on and I cannot click the window.**
Press `\` to take control back. See [Overlay and Ghost mode](#7-overlay-and-ghost-mode).

**Why do I see an empty Library?**
You need to add a folder first (`Ctrl+Shift+O`). Or just open a photo directly with `Ctrl+O`.

**The app is behaving strangely after a change in Settings.**
Reset everything by starting the app with `--reset-config`, for example from a terminal:
```sh
PicasaRebirth.exe --reset-config      # Windows
picasa-rebirth --reset-config         # Linux
```

<a id="faq-settings"></a>
**Where are my settings stored?**
In a file called `picasa_rebirth.config.json` inside your user configuration folder (a `PicasaRebirth` folder on Windows and macOS, a `picasa-rebirth` folder on Linux). Typical locations:

| OS | Folder |
|---|---|
| Windows | `%APPDATA%\PicasaRebirth\Picasa Rebirth\config` |
| macOS | `~/Library/Application Support/com.PicasaRebirth.Picasa-Rebirth` |
| Linux | `~/.config/picasa-rebirth` |

Saved keymaps are in a `keymaps` folder and macros in a `macro` folder next to it. You can open the folder from the app with `Ctrl+F2` (**Reveal config folder**).

**Does the app change my original photos?**
Only when you click **Save**. Use **Save as...** to keep the original.

**Is it affiliated with Google?**
No. Picasa is a trademark of Google LLC. Picasa Rebirth is an independent fan tribute.

**Found a bug?**
Please [open an issue](https://github.com/sourav12368/picasa-rebirth/issues/new/choose).
