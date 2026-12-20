# Picasa Rebirth 2.0 screen guide

Use [DESIGN](DESIGN.md) for tokens, type and motion, [PARITY](PARITY.md) for each
legacy command and its control (F001 through F261, including both nested screenshot
checks), and [ARCHITECTURE](ARCHITECTURE.md) for ownership and implementation order.
The diagrams specify logical pixels at 100% scale. Labels in brackets describe
controls. Render the Phosphor glyphs with accessible names. Counts, names and dates
here are examples drawn from an imagined library. Never seed a real library with them.

## 1. Library

~~~text
                       1280 x 720
<------ 240 ------><---------------------- 1040 -------------------------->
+------------------+------------------------------------------------------+
| o o o   [panel]  | All photos     [-o---] [Grid|List] [Sort] [Search]   | 52
|                  | 238 photos                                [Edit] ... |
+------------------+------------------------------------------------------+
| Library          | Lisbon    Jun 10-12, 2026   84 photos    [Select] ...| 44
| > All photos 238 |                                                      |
|   Starred     15 |  +------+ +------+ +------+ +------+ +------+ +----+ |
|                  |  |v     | |      | |      | |      | |      | |    | |
| v 2026           |  |      | |      | |      | |      | |      | |    | | 160
|   Lisbon      84 |  |    * | |      | |      | |      | |      | |    | |
|   Cascais     32 |  +------+ +------+ +------+ +------+ +------+ +----+ |
| v 2025           |  +------+ +------+ +------+ +------+ +------+ +----+ |
|   Algarve    122 |  |      | |      | |      | |      | |      | |    | |
|                  |                  (scroll)                            |
|                  |  +[2]---------------------------------------------+  |
|                  |  |[56][56]    [Rotate L/R] [Play] [Export] [Print]|  | 88
| [+ Add Folder]   |  |                             [...] Clear Delete |  |
|                  |  +------------------------------------------------+  | 12 bottom
+------------------+------------------------------------------------------+
~~~

- The 52 px top band is a single toolbar. Only the title/count stack uses two lines.
  Reserve 78 x 52 for native macOS lights. On Windows reserve 138 x 32 on the right
  for three 46 px caption targets. On Ubuntu allow three 28 px buttons with 6 px
  gaps and 12 px end inset. Mark only free space draggable. Never draw a second
  caption over server decorations. Use solid painted chrome if blur fails as in
  [the Windows test](spike-blur.png).
- Resize the full-height sidebar from 200 to 320 via a 6 px handle. Year headings
  are 24 high and collapse their 28 px rows. Left/Right collapse and expand.
  Choose a folder to focus its section. Right-click for Reveal, Rename and Remove
  from Library. Removing a reference leaves files on disk. Pin Add Folder 12 px
  above the edge and keep the tree scrollable.
- The 120 px slider changes the target edge from 80 to 320 in 8 px keyboard
  steps. Use 16 px outer insets, 4 px gaps and at least one column. At 1040 px,
  six 160 px cells plus five gaps leave 28 px spare inside the margins. Share
  that space among columns, distributing fractional pixels at layout time.
  Preserve the first visible path on resize. A 44 px folder header compacts
  to 36 while pinned. The next pushes it out. Expose Select all, Slideshow
  and More on hover **and** keyboard focus.
- Draw visible cells first. Fill missing cells with the placeholder token, fade
  decoded images in over 200 ms and show an error badge with Retry on decode
  failure. Preserve aspect in both cover and Show full photo. Do not insert
  a late decode into a cell recycled for another path.
- Arrow keys move focus. Click selects, Shift extends, Cmd/Ctrl toggles, and
  dragging empty space selects a rectangle. Cmd/Ctrl+A selects the filtered set.
  Use the 3 px ring and check badge for selection, a separate 2 px focus ring,
  and a 6 px dot for held items. Offset the dot past the check when both apply.
  Double-click or Enter opens Viewer. Edit opens that photo with its tools visible.
  Restore scroll, filter and focus on return.
- Cmd/Ctrl+F opens Library search (180 to 260 on focus). Escape clears, then
  leaves the field. Let the title truncate first, then move view/sort/edit into
  More. Below 960 wide or 620 high, collapse the sidebar into a temporary drawer.
- Drag selected paths to the tray or use Hold in Photo Tray in the selection
  menu. Deduplicate by path, retain order across folders, and keep the tray
  independent of selection changes. Drag held photos to a destination folder
  with a 2 px inset target ring. Show destination and conflicts before moving.
  The tray is 12 px from both content edges and bottom, with 56 px thumbnails
  and 6 px gaps. Reserve enough scroll padding to reach the last row. Use one
  horizontal action group, icons below 900 px and overflow on tighter widths.
  Remove and Clear release held paths. Delete names the count, confirms when
  configured and moves files to Trash. Keep failed items selected with a reason.
  The disclosure collapses to 44 px. Ctrl+T remains the config editor.

## 2. Viewer

~~~text
+---------------------------- 1280 x 720 --------------------------------+
| [< Library]    Lisbon 008.jpg     8 / 84              [caption area]   |
|                                               [Pin Ghost Pass % ...]   | 36
|            +----------------------------------------------+            |
|            |                                              |            |
|  [<]       |                 photo at Fit                 |       [>]  |
|            |                 (125% HUD)                   |            |
|            +----------------------------------------------+            |
|               ( < > | Play | L R | - Fit + | * i Edit )                | 44
|                                                                        | 16
+------------------------------------------------------------------------+ y632
|      [64] [64] [64] [64] [[current]] [64] [64] [64] [64] [64]          | 88
+------------------------------------------------------------------------+
~~~

The photo uses the entire available canvas behind floating controls. Default to
the dark viewer in either app theme. Honour an explicit black, white or transparent
background. Keep pixel colours independent of chrome. Use a 32 px Library button
clear of caption targets. Double-click the photo to toggle Fit and 100%. Preserve
cursor-anchored wheel and pinch zoom, pan, window drag, crop and zoom boxes.
Use the original 320 ms slide and spring rates in DESIGN section 6. With reduced
motion cut or crossfade within 120 ms. Keep rotation previews proportional.

The centred pill sits at y572 with the illustrated strip, y660 without. Use
36 px targets, 2 px gaps, 8 px end padding and a 44 px zoom readout. Zoom HUD
lasts 900 ms. The filmstrip centres the current item over 200 ms. Its height
equals the saved thumbnail edge plus 24 px (88 at 64, 120 at legacy 96).
Keep Ctrl+2 visibility and Ctrl+3 auto-hide preferences. In auto-hide mode reveal
within the bottom edge plus 30 px beyond thumbnail size. Hide idle chrome after
2.5 s with a 200 ms fade, reveal in 120 ms on movement or key input. Keep it
visible during hover, focus, scrubbing or attached menus. Preserve the 2 s
fullscreen cursor timeout, 70 px navigation zones and legacy top reveal zones.
On narrow canvases retain previous, next and More first, with all actions in
More. Below the width of three targets expose a single keyboard-reachable menu.

Right-click canvas/title or use More for the full command tree. Ctrl+1 toggles
the configurable quick actions. Ctrl+F reveals the file. Ctrl+D toggles the info
card and Ctrl+I opens scrollable EXIF rows with Copy text and GPS
when present. Keep F2 rename, Ctrl+P print preview, Ctrl+G GIF maker and Ctrl+M
macros accessible there. Scope commands to the active photo, independently
of the tray. Menu Delete moves to Trash. Canvas Shift+Delete requests permanent deletion and honours its separate prompt preference. In the viewer's Escape handler, honour exit-by-Escape first,
then clear crop, dismiss the context menu, hide info, or stop slideshow and
leave fullscreen (otherwise minimize), in order. Use Library to return to grid.

## 3. Edit panel

~~~text
<--------------------- 960 ---------------------><--------- 320 --------->
+------------------------------------------------+-----------------------+
| [< Library]                                    | Basic | Tuning | FX   | 52
|                                                +-----------------------+
|           +-----------------------+            |  [ Enhance ] [ Crop ] |
|           |  +---------------+    |            |  [Straighten][Red-eye]| 64 tiles
|           |  |               |    |            |  [ Retouch ] [Light ] |
|           |  |     crop      |    |            |  [ Text    ] [Resize] |
|           |  +---------------+    |            |  [Remove BG] [ Flip ] |
|           |  1200 x 900  [Crop]   |            |  [ Rotate  ] [Pick  ] |
|           +-----------------------+            |  Aspect   [4:3    v] |
|                                                |  [Cancel]    [Apply] |
|            ( viewer controls )                 +-----------------------+
|                                                | Undo Redo Reset Done  | 56
+------------------------------------------------+-----------------------+
~~~

Slide the always-dark panel in over 280 ms. Refit within the remaining canvas,
including pill and strip alignment. Keep the header below any overlapping
system caption buttons. Start at y32 on Windows or y0 when clear. Use full labels Basic Fixes, Tuning, Effects. At panel
widths below 300 remove icons first. Body padding is 16, tile gap 8, section
gap 20. Two columns at 320 give 140 px tiles. Clamp panel width to 288–400.
Below 640 window width use a scrolling sheet with a collapsible preview.
Scroll only the body between fixed tabs and footer. Keep Apply primary and Done secondary while previewing.

- Basic Fixes expands one inline tool. Crop provides quick ratios and all 18
  presets via More. Enter applies. Keep Copy, Delete, Inpaint and Clear by
  the selection. Resize exposes original dimensions and aspect locking.
  Remove background includes tolerance, eraser and sample sizes and the
  existing Ctrl+Shift brush and Ctrl+Alt sampling gestures.
- Tuning uses 52 px rows, 36 px value columns and bipolar sliders. Keep
  legacy colour controls, correction and noise removal reachable alongside
  the named adjustments. Preview against the unmodified input, coalesce
  changes over 16 ms and commit once on release. Alt-click, double-click or focused slider key 0
  centres a control. Ctrl+Q resets colour and Ctrl+W restores it.
- Effects uses previews sized to half the panel width minus 20 px, scaled from 140 x 104 at 320 px, with captions and None first. Show Amount
  for the selected effect. Render from the current working image. Discard
  stale previews after selection or photo changes.
- Cancel discards the pending preview. Undo/Redo act on committed changes.
  Done returns to Viewer with the working image. Save (Ctrl+S), Save as
  (Ctrl+Alt+S) and Save selection as PNG (Ctrl+Shift+S) remain distinct.
  Report write failures and retain the working image for retry.

## 4. Settings

~~~text
                 560 x up to 640
+-----------------------------------------------------+
| General   Appearance   Shortcuts   Overlay   Advanced| 52
+-----------------------------------------------------+
|  Keyboard shortcuts                                 |
|  +-----------------------------------------------+  |
|  | Open image                 [Ctrl] [O]   Reset |  | 36
|  | Show in folder             [Ctrl] [F]   Reset |  |
|  | Rotate left                [Press keys...]    |  |
|  |   Already assigned to another action          |  | 44
|  +-----------------------------------------------+  |
|  [Record remap] [Presets] [Open] [Save] [More]      |
|                                      [Reset all]    |
+-----------------------------------------------------+
~~~

Cmd/Ctrl+comma opens a centred, separate window. Use 56 x 44 icon tabs,
20 px vertical and 24 px horizontal padding and 10 px group radii.
Scroll the pane within the available display height. Apply ordinary changes
immediately. General covers opening, navigation, remembered state and
slideshow. Appearance covers Light (default), Dark, Match system, legacy
Mixed menu colours, motion, transparency, interface size and toolbar
configuration. Overlay holds border, opacity, pin and window behaviour.
Advanced links to config text, file location, quality and macros. Keep text editing separate from immediate preferences.

Ctrl+K selects Shortcuts. Support direct chip editing and two-step Record
Remap (original then new), collision warnings with action names, presets,
Delete selected, Clear all and keymap JSON load/save. During capture, suppress
normal dispatch. Show the effective chord on menu rows and tooltips. Keep
the menu command available even when a shortcut has been disabled.

## 5. Overlay and Ghost

~~~text
                  720 x 480
+-----------------------------------------------------+
| [< Library]                  [Pin* Ghost 58% Pass ...] 36
|                                                     |
|           (photo over the desktop)                  |
|                              +--------------------+ |
|                              | Opacity        58% | | 8 offset
|                              | ---o-------------- | |
|                              | 25 45 65 85 100    | |
|                              +--------------------+ |
|             ( Press \ to take control )             | 36
+-----------------------------------------------------+
~~~

The top-right group sits below window controls. Pin (F4), Ghost (Alt+G),
Pass (backslash) and opacity have separate state. Ghost sets 58% and pins,
or restores 100% when below 95%. Alt+Up/Down changes opacity by 5 percentage
points within 10–100%. Below 99% force transparent background. Apply alpha
once, to the window on macOS and to image content elsewhere. Keep F3 window
move/zoom, Shift inversion, F11 overlay bounds, F12 border styles and the
existing fullscreen exclusions. Preserve custom border width and rounding.
Below 180 px keep only Close in the Windows caption zone and move Minimize and Maximize into More. Disable unavailable Wayland operations with an explanation. At 120 x 120 collapse controls into More, keeping the return hint readable.

Pass closes menus and forces topmost. Verify an independent way back before
passing pointer input through. Show the return chord before enabling it.
Retain Windows polling and macOS global hotkeys with the 180 ms arm delay.
Test real pointer delivery to a harmless underlying window, recovery after
focus loss and unpinning. If a compositor cannot provide safe recovery,
disable Pass with an explanation. Never indicate success from a style bit
alone. Screenshot mode must never arm this behaviour.

## 6. Empty Library

~~~text
<------ 240 ------><----------------- 1040 ----------------->
+------------------+----------------------------------------+
|          [panel] | All photos   0 photos            [...] | 52
+------------------+----------------------------------------+
| Library          |                                        |
| > All photos   0 |      +--------- 470 x 196 --------+    |
|   Starred      0 |      | [mark] Picasa Rebirth      |    |
|                  |      |      Community edition     |    |
|                  |      | Drop an image or folder    |    |
|                  |      | [Open Image] [Add Folder]  |    |
|                  |      | Shortcuts   Notes   Ghost  |    |
|                  |      +----------------------------+    |
|                  | ( Drop photos here to hold a selection ) 44
+------------------+----------------------------------------+
~~~

Centre the welcome group between toolbar and tray. Use the original project
mark from packaging/logo, with clear space per [LOGO](LOGO.md). Include
the right-click tools hint, Ctrl+O, F1, About / Notes and current Ghost
percentage. Below 470 available pixels wrap controls. Below 260 show the
compact mark and name with commands in More. Offer the same actions by
keyboard and drop. A dropped folder populates Library. Opening an individual
image enters Viewer. Keep available photos when part of an import fails.

Distinguish an empty folder (choose another folder), no search matches
(clear filter), scanning (real progress only) and unreadable locations
(retry or choose another). Keep held photos visible through these states.

## Shared interaction checks

Use platform UI fonts and system scale. Check 100%, 150% and 200%, light
and dark, with transparency and motion both reduced. Ensure text labels
remain legible over bright and dark images. Expose names, selected state,
slider values and errors to accessibility APIs. Provide 24 px minimum
targets even for smaller glyphs. Tab and Shift+Tab traverse logical groups.
Arrows move within a group. Enter or Space activates focused buttons.
Use a visible focus ring and preserve focus through virtualized list updates.
Keep pointer-only affordances visible during keyboard navigation.

Scope text input, rename, key capture, config and confirmation dialogs
ahead of viewer shortcuts. Trap focus in modal sheets and restore the
invoking control on dismissal. Size confirmations to 420 px and forms
to 520 px, capped to available space with scrollable bodies. Name the
destructive action, support Cancel and never let a key repeat double-submit.
Verify every overflow path without a mouse. The [feature inventory](FEATURES.md)
remains the acceptance checklist. A diagram does not establish coverage.
