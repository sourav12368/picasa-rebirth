# Picasa Rebirth 2.0 - Design System

"A stock macOS app built by Apple in collaboration with Google."
Target: Rust + GPUI, identical on macOS, Windows 11 and Ubuntu. Light theme by default, optional dark.
All values are hex / px (1 px = 1 GPUI `px()` = 1 pt on macOS at 1x). Hex8 values are `#RRGGBBAA`
and map straight to `gpui::rgba(0xRRGGBBAA)`.

Sources studied: taste-skill (art direction), apple-design-skill (HIG tokens, materials, liquid glass),
awesome-design-md/apple (photography-first restraint), VSCO / Apple Notes iOS notes (darkroom editing
chrome, bipolar hairline slider), Material UI colour palette (`packages/mui-material/src/colors`:
blue, grey, red, green, amber, cyan). Treated as reference data only.

---

## 1. Principles

1. **The photo is the only colour.** Chrome is neutral grey; one blue accent; the five logo hues appear
   only as tiny label dots and in the logo itself.
2. **Glass is a functional layer, never content.** Frosted material is allowed on exactly four things:
   sidebar, toolbar, viewer pill/filmstrip, Photo Tray. The photo grid, viewer canvas and edit sliders are
   flat and opaque (apple-design-skill, `materials`: "Don't use Liquid Glass in the content layer").
3. **Apple structure, Material colour.** Apple supplies layout, spacing, type scale, controls and
   motion; Google Material supplies the tonal palette, the 12% divider, the dark-elevation overlay and
   the snackbar/toast.
4. **Quiet and dense like a Mac app.** 13 px body, 28 px controls, 4/8 grid. Space, not boxes, separates
   groups. No cards-in-cards, no decorative rules.
5. **One accent, one state language.** Accent blue = selected, focused, primary, active. Everything
   else is neutral. Destructive is red, rating is amber, nothing else carries meaning.
6. **Edit and view modes are a darkroom.** Viewer and edit panel always use the dark token set, even in
   the light theme (as Apple Photos and VSCO do).
7. **Every OS gets its own type and caption buttons, same layout.** No faux-Mac on Windows: same
   geometry, native font, native window controls.
8. **Motion explains, never decorates.** Short, interruptible, critically damped; respects reduce-motion.

### Avoid (generic AI look)
- Purple/indigo-to-pink gradients, glow, neon, coloured drop shadows, gradient buttons, gradient text.
- Glassmorphism everywhere (every card translucent), blur behind the photo grid, frosted panels over
  content that must be read.
- Card trios, badge soup, emoji icons, uppercase tracked "eyebrow" labels, decorative dividers,
  rainbow-tinted toolbars. (taste-skill: skip eyebrows, badges, glow, invented marks, routine arrows.)
- More than one filled/primary button per view; more than one accent colour; coloured icons in chrome.
- Pure-black or pure-white UI surfaces in chrome (use the greys below); thin (Light/Thin) weights in small text.
- Bundling SF Pro or any proprietary font. Never ship tooltips/dialogs with dev-speak.

---

## 2. Colour tokens

Palette source: Material UI `colors/*.ts` tones, quoted as `Family tone`. Derived values say so.
Contrast figures are WCAG ratios computed for the pair shown (text >= 4.5, graphics >= 3).

### 2.1 Why this blue
Material Blue 700 anchors the interface. The brighter draft 2 cyan and blue remain reserved for the mark and labels.

### 2.2 Light theme (default)

| Token | Value | Source / note |
|---|---|---|
| `window_bg` (fallback under materials) | `#F5F5F5` | Grey 100 |
| `sidebar_tint` (over blur, see section 3) | `#EEEEEE` | Grey 200, alpha per OS |
| `toolbar_tint` | `#FAFAFA` | Grey 50, alpha per OS |
| `content_bg` (grid, settings window) | `#FAFAFA` | Grey 50 |
| `surface_raised` (popover, menu, sheet, tray) | `#FFFFFF` | white |
| `grouped_bg` (settings groups) | `#FFFFFF` on `#F5F5F5` window | Grey 100 |
| `viewer_backdrop` | `#0A0A0A` | derived near-black (photo "darkroom"; same in both themes) |
| `label` | `#212121` | Grey 900; 13.9:1 on sidebar `#EEEEEE` |
| `label_secondary` | `#616161` | Grey 700; 5.9:1 on `#FAFAFA`, 5.3:1 on `#EEEEEE` |
| `label_tertiary` (disabled, decorative only) | `#9E9E9E` | Grey 500; 2.6:1, never for needed text |
| `placeholder` | `#616161` | = secondary (tertiary fails 4.5) |
| `separator` | `#0000001F` | MUI `palette.divider` = rgba(0,0,0,0.12) |
| `separator_strong` | `#00000029` | 0.16 |
| `control_fill` (secondary button, field, segmented track) | `#7676801F` | Apple fill-2 rgba(118,118,128,0.12), neutral |
| `control_fill_hover` / `pressed` | `#7676802E` / `#7676803D` | 0.18 / 0.24 |
| `hover_fill` (borderless, sidebar hover, menu hover on neutral rows) | `#0000000D` | 5% black |
| `accent` (fills, ring, switch) | `#1976D2` | Blue 700; white text on it 4.6:1 |
| `accent_hover` | `#1565C0` | Blue 800; white text 5.75:1 |
| `accent_pressed` | `#0D47A1` | Blue 900 |
| `accent_text` (links, icon-on-light, selected-row icon) | `#1565C0` | Blue 800; 5.5:1 on `#FAFAFA`, 4.95:1 on `#EEEEEE` |
| `accent_tint` (selected sidebar row, active icon button) | `#1976D229` | Blue 700 @ 16% |
| `on_accent` | `#FFFFFF` | |
| `selection_inactive` (window not key) | `#00000017` | 9% black grey, no hue |
| `focus_ring` | `#1976D299` outer 3 px (60%) + `#1976D2` 1 px inner edge | Blue 700 |
| `destructive` | `#D32F2F` | Red 700; 4.8:1 on `#FAFAFA` |
| `destructive_hover` / tint | `#C62828` / `#D32F2F1F` | Red 800 / Red 700 @ 12% |
| `star` fill | `#FFB300` with 1 px stroke `#B45309` | Amber 600 with a darker edge for contrast |
| `star_empty` stroke | `#757575` | Grey 600 |
| `success` | `#388E3C` | Green 700 |
| `warning` | `#F57C00` | Orange 700 |
| `scrim` (sheet backdrop) | `#00000052` | 32% |
| `thumb_placeholder` | `#EEEEEE` | Grey 200 |

### 2.3 Dark theme

| Token | Value | Source / note |
|---|---|---|
| `window_bg` | `#1A1A1A` | derived, Grey 900 x 0.8 |
| `sidebar_tint` | `#1A1A1A` | alpha per OS |
| `toolbar_tint` | `#212121` | Grey 900, alpha per OS |
| `content_bg` | `#212121` | Grey 900 |
| `surface_raised` (popover, menu, sheet, tray) | `#303030` | Material dark elevation overlay 2dp (7% white on Grey 900) |
| `grouped_bg` | `#2B2B2B` on `#1A1A1A` window | Material overlay 1dp-2dp (derived) |
| `viewer_backdrop` | `#0A0A0A` | same as light |
| `label` | `#F5F5F5` | Grey 100; 14.8:1 on `#212121` |
| `label_secondary` | `#BDBDBD` | Grey 400; 8.6:1 on `#212121` |
| `label_tertiary` | `#757575` | Grey 600; 3.5:1, disabled only |
| `placeholder` | `#BDBDBD` | |
| `separator` | `#FFFFFF1F` | MUI dark divider rgba(255,255,255,0.12) |
| `separator_strong` | `#FFFFFF2E` | 0.18 |
| `control_fill` | `#7676803D` | Apple fill-2 dark 0.24 |
| `control_fill_hover` / `pressed` | `#76768052` / `#76768066` | 0.32 / 0.40 |
| `hover_fill` | `#FFFFFF14` | 8% white |
| `accent_fill` (primary button, switch, selected check) | `#1976D2` | Blue 700; white text 4.6:1 |
| `accent` (ring, link, icon, slider fill) | `#64B5F6` | Blue 300; 7.3:1 on `#212121`, 7.9:1 on `#1A1A1A` |
| `accent_hover` fill | `#1565C0` | Blue 800 for white text |
| `accent_pressed` fill | `#0D47A1` | Blue 900 |
| `accent_text` | `#90CAF9` | Blue 200 |
| `accent_tint` | `#64B5F633` | Blue 300 @ 20% |
| `on_accent` | `#FFFFFF` | |
| `selection_inactive` | `#FFFFFF24` | |
| `focus_ring` | `#64B5F699` outer 3 px + `#64B5F6` 1 px | Blue 300 |
| `destructive` | `#EF5350` | Red 400; 4.6:1 on `#212121` |
| `destructive_tint` | `#EF53501F` | |
| `star` | `#FFC107` (no stroke needed) | Amber 500; 10:1 |
| `star_empty` | `#9E9E9E` | Grey 500 |
| `success` | `#81C784` | Green 300 |
| `warning` | `#FFB74D` | Orange 300 |
| `scrim` | `#00000080` | 50% |
| `thumb_placeholder` | `#424242` | Grey 800 |

### 2.4 Always-dark surfaces (viewer, edit panel, pill, filmstrip, toast)
Use the **dark** token set regardless of theme, with these overrides:
- `glass_dark_tint` `#1C1C1E` (alpha per section 3), `glass_border` `#FFFFFF24` (1 px inner),
  `glass_highlight` `#FFFFFF14` (1 px top edge).
- `on_glass` `#FFFFFF` (icons/labels), `on_glass_secondary` `#FFFFFFB3` (70%), `on_glass_disabled` `#FFFFFF59`.
- Use `#64B5F6` for viewer icons and white for text on glass. Add a 1 px black halo and white inner line to photo focus rings.
- Toast = Material snackbar: `#323232` @ 94% (`#323232F0`), text `#FFFFFF` (12.8:1), action text Blue 200 `#90CAF9` (7.3:1).

### 2.5 Logo-harmony label colours (colour labels / tags only)
The five complementary petal colours, used as 8 px dots, 3 px edge stripes on a cell, and chart fills.
Never for text, buttons or backgrounds.

| Label | Hex |
|---|---|
| Cyan | `#1EC6D6` |
| Blue | `#4C85FF` |
| Magenta | `#E263BC` |
| Green | `#76DB58` |
| Amber | `#FFB21F` |

### 2.6 Rust token skeleton (put in `src/ui/theme.rs`)

Extend this subset with each token from §§2.2–2.4 as its first consumer lands. Include all control states and glass tokens in the theme module. Use light accent for accent_fill and dark destructive hover `#FF8A80`.

```rust
pub struct Theme {
    pub window_bg: Rgba, pub sidebar_tint: Rgba, pub toolbar_tint: Rgba, pub content_bg: Rgba,
    pub raised: Rgba, pub viewer_bg: Rgba, pub label: Rgba, pub label2: Rgba, pub label3: Rgba,
    pub separator: Rgba, pub control_fill: Rgba, pub hover_fill: Rgba,
    pub accent: Rgba, pub accent_fill: Rgba, pub accent_text: Rgba, pub accent_tint: Rgba,
    pub destructive: Rgba, pub star: Rgba, pub focus_ring: Rgba,
}
pub fn light() -> Theme { Theme {
    window_bg: rgba(0xF5F5F5FF), sidebar_tint: rgba(0xEEEEEEFF), toolbar_tint: rgba(0xFAFAFAFF),
    content_bg: rgba(0xFAFAFAFF), raised: rgba(0xFFFFFFFF), viewer_bg: rgba(0x0A0A0AFF),
    label: rgba(0x212121FF), label2: rgba(0x616161FF), label3: rgba(0x9E9E9EFF),
    separator: rgba(0x0000001F), control_fill: rgba(0x7676801F), hover_fill: rgba(0x0000000D),
    accent: rgba(0x1976D2FF), accent_fill: rgba(0x1976D2FF), accent_text: rgba(0x1565C0FF),
    accent_tint: rgba(0x1976D229), destructive: rgba(0xD32F2FFF), star: rgba(0xFFB300FF),
    focus_ring: rgba(0x1976D299),
} }
pub fn dark() -> Theme { Theme {
    window_bg: rgba(0x1A1A1AFF), sidebar_tint: rgba(0x1A1A1AFF), toolbar_tint: rgba(0x212121FF),
    content_bg: rgba(0x212121FF), raised: rgba(0x303030FF), viewer_bg: rgba(0x0A0A0AFF),
    label: rgba(0xF5F5F5FF), label2: rgba(0xBDBDBDFF), label3: rgba(0x757575FF),
    separator: rgba(0xFFFFFF1F), control_fill: rgba(0x7676803D), hover_fill: rgba(0xFFFFFF14),
    accent: rgba(0x64B5F6FF), accent_fill: rgba(0x1976D2FF), accent_text: rgba(0x90CAF9FF),
    accent_tint: rgba(0x64B5F633), destructive: rgba(0xEF5350FF), star: rgba(0xFFC107FF),
    focus_ring: rgba(0x64B5F699),
} }
```
Provide the theme as a GPUI `Global`; components read `cx.global::<Theme>()`. Appearance setting:
Light (default) / Dark / Match system. Viewer and edit panel call `dark()` locally.

---

## 3. Materials / frosted glass

GPUI blurs the **whole window** (`WindowBackgroundAppearance`), not individual views. So the recipe is:
the window is created non-opaque; every region paints an RGBA tint; regions that must read as solid
(content grid, viewer canvas, settings, dialogs) paint alpha = 1.0 and therefore hide the blur. The
sidebar (full height, left) is the primary glass surface; the toolbar is a thin tinted strip over content.
There is no in-window backdrop blur in GPUI, so toolbar/pill/tray over scrolling content are high-alpha
tints (legibility first), and frosted look comes from the window blur only where the desktop shows through.

```rust
WindowOptions {
    titlebar: Some(TitlebarOptions { title: None, appears_transparent: true,
        traffic_light_position: Some(point(px(16.), px(20.))) }), // macOS; ignored elsewhere
    window_background: pick_background(),  // see table
    window_decorations: if cfg!(target_os = "macos") { None } else { Some(WindowDecorations::Client) },
    window_min_size: Some(size(px(120.), px(120.))), // default size 1280 x 720
    ..Default::default()
}
```
GPUI 0.3.0 compiled all four variants. The Windows spike showed a black caption
and flat grey sidebar in Blurred mode. Use Opaque with solid sidebar and toolbar
tokens whenever effects are disabled or the compositor cannot supply the material.
Keep caption controls on a painted surface even when the title bar is transparent.

### 3.1 Per-OS background and tint alphas

| Surface | macOS (`Blurred`) | Windows 11 22H2+ (`MicaBackdrop`) | Windows 10 / 11 older (`Blurred` = acrylic) | Linux (KDE Wayland/X11 `Blurred`) | Linux GNOME/other (`Opaque`) |
|---|---|---|---|---|---|
| Sidebar light | `#EEEEEE` @ 72% (`#EEEEEEB8`) | `#F3F3F3` @ 50% (`#F3F3F380`) | `#F3F3F3` @ 80% (`#F3F3F3CC`) | as macOS | solid `#EEEEEE` |
| Sidebar dark | `#1A1A1A` @ 72% (`#1A1A1AB8`) | `#202020` @ 55% (`#2020208C`) | `#202020` @ 78% (`#202020C7`) | as macOS | solid `#1A1A1A` |
| Toolbar light | `#FAFAFA` @ 88% (`#FAFAFAE0`) | same | same | same | solid `#FAFAFA` |
| Toolbar dark | `#212121` @ 88% (`#212121E0`) | same | same | same | solid `#212121` |
| Content | 100% opaque | 100% | 100% | 100% | 100% |
| Viewer backdrop | 100% `#0A0A0A` | 100% | 100% | 100% | 100% |
| Pill / filmstrip (always dark) | `#1C1C1E` @ 78% (`#1C1C1EC7`) | same | same | same | `#1C1C1E` @ 90% |
| Photo Tray light | `#FFFFFF` @ 92% (`#FFFFFFEB`) | same | same | same | solid |
| Photo Tray dark | `#303030` @ 92% (`#303030EB`) | same | same | same | solid |
| Popover / menu / sheet | opaque `raised` | opaque | opaque | opaque | opaque |

Rules:
- Window inactive (not key): sidebar alpha +14 pts (more opaque), essential icons/labels to `label_secondary`, selection to `selection_inactive`.
- **Reduce transparency** (OS setting on macOS `accessibilityDisplayShouldReduceTransparency`, Windows
  "Transparency effects" off, or our Settings > Appearance toggle): all alphas -> 100%, window `Opaque`.
  Linux default = `Opaque` unless the compositor is KDE (detect `XDG_CURRENT_DESKTOP`) or the user enables it.
- Toolbar bottom hairline (`separator`) appears only when content is scrolled (scroll-edge behaviour);
  sidebar right edge always has a 1 px `separator`.
- Use tint only for the pill. Do not sample the photo for a simulated material.
- Specular edge: all floating glass (pill, tray, toast) gets 1 px inner border `glass_border`/`separator`
  and a 1 px top highlight; no coloured glow.

---

## 4. Typography

Use the platform UI font; never bundle SF Pro (licence). Resolve at startup: first installed family in
the list wins (`cx.text_system().all_font_names()`), cache the result; fall back to GPUI's default sans.

| OS | Family list (in order) | Notes |
|---|---|---|
| macOS | `".SystemUIFont"` (GPUI alias for SF) | SF Pro Text/Display optical sizing is automatic |
| Windows | `"Segoe UI Variable Text"`, `"Segoe UI Variable"`, `"Segoe UI"` | Win 11 ships Variable; Win 10 gets Segoe UI |
| Linux | `"Ubuntu"`, `"Cantarell"`, `"Noto Sans"`, `"DejaVu Sans"` | Ubuntu has no 600: map "semibold" to 500 (Medium) on Ubuntu, 700 on Cantarell/Noto if no 600 |

Mono (shortcut key-caps, file sizes): `"SF Mono"`/`"Menlo"` (mac), `"Cascadia Mono"`/`"Consolas"` (win),
`"Ubuntu Mono"`/`"DejaVu Sans Mono"` (linux). Do not use letter-spacing or tabular-figure tricks (GPUI lacks them);
give numeric labels a fixed width to avoid jitter.

Scale mirrors macOS HIG (13 pt body, 10 pt floor). Windows/Linux get +1 px on body-sized styles because
Segoe/Ubuntu have a smaller x-height than SF at the same size. Values: size / line-height, weight.

| Style | macOS | Windows / Linux | Weight | Used for |
|---|---|---|---|---|
| Large title | 26 / 32 | 28 / 36 | 400 (emphasised 700) | Welcome/empty-state title only |
| Title | 22 / 26 | 22 / 28 | 600 | Sheet titles, settings pane titles |
| Title 3 | 15 / 20 | 16 / 22 | 600 | Folder sticky header name |
| Headline | 13 / 16 | 14 / 20 | 600 | Toolbar title, panel titles |
| Body | 13 / 16 | 14 / 20 | 400 | Sidebar rows, menu items, buttons, fields |
| Callout | 12 / 15 | 13 / 18 | 400 | Slider labels, segmented labels, tooltips |
| Subhead | 11 / 14 | 12 / 16 | 400 | Counts, dates, secondary lines |
| Footnote | 11 / 14 | 11 / 14 | 400 | Cell chips, key-caps, value read-outs |
| Caption | 11 / 14 | 11 / 14 | 500 | Badges (count on tray), micro labels (min size anywhere) |

Rules: sentence case everywhere ("Basic fixes" is allowed to follow Picasa's "Basic Fixes" in tab labels
only); no all-caps; secondary lines use `label_secondary`; truncate with ellipsis in the middle for
filenames (keep extension), at end otherwise. A user "Interface size" setting scales all type and
control heights by 0.9 / 1.0 / 1.15 / 1.3.

---

## 5. Spacing, shape, elevation, chrome metrics

Reserve 64 px for the position counter, 44 for zoom, 48 for folder counts and 112 for crop dimensions. Expand for longer localized or scaled values.

### 5.1 Spacing (4/8 grid)
`2, 4, 8, 12, 16, 20, 24, 32, 48`. Defaults: window content margin 16; between grouped controls 8;
between sections 20-24; sidebar horizontal padding 10 (rows inset 8 inside it); panel padding 16.

### 5.2 Radii (concentric: inner = outer - padding)
| Token | px | Used for |
|---|---|---|
| `r_xs` | 4 | tags, key-caps, tooltip, filmstrip thumb |
| `r_sm` | 6 | buttons, fields, segmented inner thumb, sidebar rows, grid thumbnails, tray thumbs |
| `r_md` | 8 | segmented outer track, group boxes in settings (10) |
| `r_lg` | 10 | menus, popovers |
| `r_xl` | 14 | sheets, Photo Tray, edit tool tiles |
| `r_pill` | height / 2 | viewer pill, search field (14 at 28 h), toast, switch |
OS window corners are drawn by the OS on macOS/Windows; Linux CSD: top corners 12.

### 5.3 Borders
Hairline = 1 px `separator` (use 0.5 px visual weight via the 12% alpha, not thinner geometry).
Controls: no border by default (fill only); fields get 1 px `separator_strong` inner border on focus
replaced by the focus ring. Floating glass: 1 px `glass_border`.

### 5.4 Shadows (GPUI `BoxShadow { color, offset, blur_radius, spread_radius }`)
Chrome has none; only floating things do.

| Level | Light | Dark | Used for |
|---|---|---|---|
| `e1` | 0 1 2 `#0000001F`, 0 0 0 0.5 `#00000014` | 0 1 2 `#00000066` | segmented selected thumb, cell hover chip, slider thumb |
| `e2` | 0 2 8 `#0000001F` | 0 2 8 `#00000066` | Photo Tray, search field when focused, toolbar when scrolled |
| `e3` | 0 8 24 `#0000002E`, 0 0 0 0.5 `#0000001F` | 0 8 24 `#00000080` + 1 px top `#FFFFFF14` | menu, popover, tooltip, toast |
| `e4` | 0 16 48 `#00000047` | 0 16 48 `#000000A6` | sheet/modal, viewer pill, settings window (Linux CSD) |
Product shadow under a photo resting on the viewer: none (backdrop is already black).

### 5.5 Hit targets
macOS: 28 default control height, 20 minimum (HIG). Windows/Linux: 32 default, 24 minimum (WCAG 2.2).
Toolbar icon buttons: 32 x 32 hit area on all OSes (glyph 16-18). Viewer pill buttons 36 x 36. Grid cell,
sidebar row, menu row hit = full row/cell. Never below 24 x 24.

### 5.6 Window chrome metrics
- **Unified toolbar height: 52** on all OSes, content vertically centred (32 px buttons at y = 10).
- **macOS:** `appears_transparent: true`; traffic lights at `point(16, 20)` (12 px circles, 8 px gaps;
  centre y = 26). Sidebar is full height; its top 52 px is a drag region holding the traffic lights
  (reserve 78 x 52) and, on the right, the sidebar-toggle button. Verify the position visually against
  the real traffic lights at 1x and 2x.
- **Windows 11:** client-drawn caption buttons, top-right, each **46 x 32**, glyph 10 px (draw with
  Phosphor `minus`, `square`, `copy-simple`, `x` at 10 px regular); hover `hover_fill`; close hover bg
  `#C42B1C` with white glyph (5.7:1). Mark with `window_control_area(WindowControlArea::{Min,Max,Close})`
  so Snap Layouts and native hit-testing work. Toolbar reserves 138 px on the right.
  Below 180 px keep Close and move Minimize and Maximize into More. Suppress custom buttons with server captions. Caption zone is 32 high at top-right; the 52 px toolbar's right group sits beneath/left of it - keep the
  search field and view controls left of `window_width - 138 - 12` when there is no room.
- **Linux (Ubuntu/GNOME/KDE):** CSD with rounded top corners 12, resize border 8 px (inside shadow
  margin 24), caption buttons 28 x 28 round, glyph 12, 6 px gaps, right-aligned, 12 px from the edge,
  hover fill `hover_fill`, close hover `destructive`. Double-click the toolbar toggles maximise.
- Min window 120 x 120 for overlays. Below 960 x 620 collapse the sidebar and move overflowing actions into More. Use a scrolling sheet for editing below 640 px wide. Full layout starts at 960 x 620; default 1280 x 720. Sidebar width 240 (min 200, max 320, drag handle 6 px
  hit, resizes live). Edit panel width 320 (min 288, max 400). Photo Tray height 88 (empty: 44).
- Menu bar: macOS uses the real global menu (`cx.set_menus`); Windows/Linux get an in-toolbar "..." overflow menu
  and the full command list on right-click; every command also has a keymap entry.

---

## 6. Motion

Principle: interruptible, critically damped (no bounce). Keep the existing Picasa feel:
photo slide 0.32 s, zoom spring omega 16 rad/s (about 0.3 s settle), 1:1 toggle omega 9.5 rad/s
(about 0.55 s), already implemented in `app.rs` (`SlideTransitionState`, `critically_damped_spring`);
port that math, do not re-tune it.

| Name | Duration / params | Easing | Used for |
|---|---|---|---|
| `press` | 80 ms | ease-out | button/cell press feedback (scale 0.98 on cells, fill step on buttons) |
| `hover` | 120 ms | ease-out | hover fills, chips fade in, tooltip fade |
| `base` | 200 ms | `ease_out` | fades, toast in, pill show/hide, selection ring |
| `panel` | 280 ms | `cubic-bezier(0.32, 0.72, 0, 1)` | edit panel slide-in/out, sidebar collapse, tray rise, sheet in |
| `slide` | 320 ms | same bezier | viewer photo-to-photo slide (existing 0.32 s) |
| `open` | 320 ms | same bezier | grid cell -> viewer shared-element zoom (animate from the cell rect to fit-rect), reverse on close |
| `zoom` | spring omega 16 (wheel/pinch), 9.5 (1:1 toggle) | critically damped (damping ratio 1.0) | viewer zoom/pan; velocity-carrying, retargetable mid-flight |
| `sheet_out` | 200 ms | ease-in | sheet/popover dismiss |
| `toast` | in 200 ms (slide up 12 px + fade), dwell 3 s (5 s with action), out 160 ms | ease-out / ease-in | toasts |

- Pill and filmstrip auto-hide after 2.5 s without pointer movement or key input; fade `base`; reappear
  on any mouse move in 120 ms. Never hide while a menu/popover from them is open or the pointer is over them.
- Tooltip delay 500 ms (instant when another tooltip was visible < 300 ms ago).
- Slider drag: no animation on value, thumb scales 1.0 -> 1.12 over `press`.
- **Reduce motion** (OS flag: macOS `accessibilityDisplayShouldReduceMotion`, Windows `SPI_GETCLIENTAREAANIMATION`,
  or existing config `smooth_animations = false`): all moves and zooms become a 120 ms crossfade or a cut; spring zoom uses omega 40.
- Cache easing closures; do not allocate per frame; request frames only while an animation is active.

---

## 7. Iconography

**[Phosphor Icons](https://github.com/phosphor-icons/core) (@phosphor-icons/core 2.1.1, MIT)** - Regular weight for rest state, **Fill** for selected/active state, no Duotone.
Why: (1) MIT, no attribution UI needed beyond the licence file; (2) 1,200+ icons x 6 weights with true
regular/fill pairs, which is exactly the SF Symbols outline/fill behaviour Apple uses for selected sidebar
and tab items (star -> star-fill, folder -> folder-open/fill); (3) 1.5 px stroke at 24 px, rounded joins,
optically close to SF Symbols regular; (4) flat monochrome SVG renders through GPUI's `svg()` as a
tintable mask, so one file serves both themes; (5) Lucide (ISC) has no fill variant and a heavier 2 px
default. Do not mix libraries. Ship only the icons listed below (embed via `rust-embed` AssetSource,
include the upstream licence) and add a unit test that every name in the `Icon` enum resolves to an embedded file.

Sizes: 16 px (sidebar rows, toolbar compact, menus), 18 px (toolbar buttons, viewer pill), 20 px (edit
tool tiles), 24 px (empty states), 10-12 px (caption buttons, disclosure chevrons). Colour = `label_secondary`
at rest, `label` on hover, `accent_text` when active/selected. Icons are never coloured by hue except
star (amber) and destructive (red).

If a name is not found in the pinned Phosphor release, pick the nearest in the same family and record it in
the enum doc comment; do not invent glyphs.

| Area | Icon (Phosphor name) | Fill variant |
|---|---|---|
| Library root | `images` | `images-fill` selected |
| Folder (collapsed / open) | `folder` / `folder-open` | `folder` fill when selected |
| Year group disclosure | `caret-right`, `caret-down` | |
| Calendar / date | `calendar-blank` | |
| All photos / recent | `clock-counter-clockwise` | |
| Starred / rating | `star` | `star` fill = rated |
| Tags / colour labels | `tag` | |
| Trash | `trash` | |
| Search | `magnifying-glass` | |
| Clear field | `x-circle` (fill) | |
| Sidebar toggle | `sidebar-simple` | |
| Grid / list / size | `squares-four`, `rows`, `list` | |
| Sort / filter | `arrows-down-up`, `funnel-simple` | |
| Thumbnail size small / large | `image` at 12 px / 18 px | |
| Select | `check-circle` | `check-circle` fill = selected badge |
| Rotate left / right | `arrow-counter-clockwise`, `arrow-clockwise` | |
| Flip | `flip-horizontal`, `flip-vertical` | |
| Crop | `crop` | |
| Straighten | `ruler` | |
| Resize | `corners-out` | |
| Zoom in / out / fit / 100% | `magnifying-glass-plus`, `magnifying-glass-minus`, `frame-corners`, `arrows-out-simple` | |
| Slideshow / play / pause | `presentation` (slideshow), `play`, `pause` | |
| Prev / next | `caret-left`, `caret-right` | |
| Info / EXIF | `info` | `info` fill active |
| Share / export | `export` (up-arrow-from-tray), `share-network` | |
| Save / download | `download-simple` | |
| Print | `printer` | |
| Copy / clipboard / paste | `copy`, `clipboard`, `clipboard-text` | |
| Rename / edit text | `pencil-simple`, `text-aa` (Text tool) | |
| Edit panel toggle | `sliders-horizontal` | `sliders-horizontal` fill active |
| Basic Fixes tab | `magic-wand` | |
| Tuning tab | `sliders` | |
| Effects tab | `sparkle` | |
| Auto enhance | `sparkle` | |
| Red-eye | `eye` | |
| Retouch | `bandaids` | |
| Fill light | `sun-dim` | |
| Highlights / shadows | `circle-half`, `circle-half-tilt` | |
| Exposure | `sun` | |
| Contrast | `circle-half` | |
| Colour temperature | `thermometer-simple` | |
| Saturation | `drop` | |
| Sharpen | `triangle` | |
| Background removal | `selection-background` | |
| Eraser | `eraser` | |
| Palette / colour picker | `palette`, `eyedropper` | |
| GIF maker / film | `gif`, `film-strip` | |
| Macros (record / run) | `record`, `play-circle` | |
| Undo / redo / reset | `arrow-u-up-left`, `arrow-u-up-right`, `arrow-counter-clockwise` | |
| Overlay mode (ghost) | `ghost` | |
| Click-through | `cursor-click` | |
| Always on top / pin | `push-pin` | `push-pin` fill active |
| Opacity | `circle-half` | |
| Show / hide | `eye`, `eye-slash` | |
| Photo Tray | `tray` | |
| Settings / keymap | `gear`, `keyboard`, `command` | |
| Camera / metadata | `camera`, `aperture` | |
| Map / location | `map-pin` | |
| Warning / success | `warning`, `check-circle` | |
| More | `dots-three` | |
| Close / add / remove | `x`, `plus`, `minus` | |
| Caption buttons (Win/Linux) | `minus`, `square`, `copy-simple`, `x` | |

Every row is a decision, not an option list.

---

## 8. Component specs

Common: states are default / hover / pressed / focused (keyboard) / disabled (opacity 0.4 on content,
no pointer) / selected. Focus ring = `focus_ring` 3 px outside + 1 px inner edge, radius = control radius + 2 (offset 0).
Heights below are macOS values; Windows/Linux add +4 to control heights (28 -> 32) and use 14 px body.

### 8.1 Sidebar (240 wide, `sidebar_tint`, section 3)
- Top 52 px: drag region (traffic lights on macOS); app/library title is not repeated here.
- Section header ("Library", "2026"): height 24, left inset 18, at **11/14 semibold**
  `label_secondary` (mac: 11; win/linux: 12), disclosure `caret-down` 10 px appears on hover at right (inset 12).
  Click toggles collapse (200 ms height ease).
- Row: height 28, margin 0 10, radius 6, padding 0 8, icon 16 (`label_secondary`, `accent_text` when selected,
  Fill variant when selected), gap 8, title Body `label` (ellipsis), count Subhead `label_secondary` right-aligned
  (min width 24). Year groups: header row then folders indented 12.
- Hover `hover_fill`; selected `accent_tint` (title stays `label`, icon accent); selected + window inactive
  `selection_inactive`; pressed adds 4% darker; dragging a photo onto a folder row highlights it with a 2 px `accent` inset ring.
- Folders: right-click menu (Reveal, Rename, Remove from Library). No critical actions pinned at the bottom;
  bottom 12 px holds only a quiet "+ Add Folder" borderless button (Body, `accent_text`).

### 8.2 Toolbar (52, `toolbar_tint`, over content)
Left to right: [title block: folder name Headline + "142 photos" Subhead secondary, left inset 16] ...
flex ... [thumbnail-size slider group] [view segmented] [sort icon-button with menu] [search field]
[Edit-panel toggle icon-button]. Gaps 8, groups separated by 12, right inset 16 (138 reserved on Windows).
Icon buttons use 32 x 32 hit, 28 visual, radius 6.

### 8.3 Search field
Height 28 (32 win/linux), width 180, expands to 260 on focus over `base`. Fill `control_fill`, radius 14 (pill).
`magnifying-glass` 14 px `label_secondary` at left inset 8; placeholder "Search" `placeholder`; `x-circle` fill 14 px
at right when non-empty. Focus: `focus_ring`; Esc clears then blurs. Cmd/Ctrl+F focuses in Library only. Viewer keeps Show in folder.

### 8.4 Segmented control
Track height 28 (32), padding 2, radius 8, fill `control_fill`. Selected thumb: light `#FFFFFF`, dark `#616161` (Grey 700),
radius 6, shadow `e1`, slides 200 ms. Label Callout `label` (selected 500), icon 16 or text; min segment width 32 (icon) / 64 (text).
Inactive window: thumb loses shadow. Keyboard: arrow keys move and select.

### 8.5 Buttons
| Variant | Height | Fill / text | Hover | Pressed |
|---|---|---|---|---|
| Primary | 28 (32), padding 0 14, radius 6 | `accent_fill` / `#FFFFFF`, Body 600 | `accent_hover` | `accent_pressed` |
| Secondary | same | `control_fill` / `label`, Body | `control_fill_hover` | `control_fill_pressed` |
| Borderless (text) | same | transparent / `accent_text`, Body | `hover_fill` | 2x `hover_fill` |
| Destructive | same | `destructive_tint` / `destructive` (filled red `#D32F2F` + white only in confirm dialogs) | darker tint | darker |
| Icon | 32 x 32 hit, 28 visual, radius 6 | transparent / icon `label_secondary` 16-18 | `hover_fill`, icon `label` | 2x fill |
| Icon (toggled on) | same | `accent_tint` / icon `accent_text` | slightly darker tint | |
Disabled 0.4 opacity. At most one Primary per view/sheet. Default button in a sheet responds to Enter; Esc cancels.

### 8.6 Slider
Track 4 px high, radius 2, `control_fill_hover`; fill `accent`; thumb 16 px circle `#FFFFFF`, 0.5 px `#00000026` ring, shadow `e1`
(dark theme thumb `#F5F5F5`); drag scales to 18 px. Hit height 24. Value tooltip above the thumb while dragging.
**Bipolar** (Tuning sliders; VSCO style): track 2 px `separator_strong`, fill from the centre mark (4 px tick) towards the thumb; double-click or
Alt-click or 0 with a bipolar slider focused resets to centre; value read-out Footnote right-aligned, fixed width 36. Thumbnail-size slider: width 120, small `image` 12 px and large `image` 18 px icons at the ends, keyboard step 8 px.
Arrow keys +/-1%, Shift +/-10%.

### 8.7 Toggle (switch)
38 x 22, radius 11, knob 18 `#FFFFFF` shadow `e1`, 2 px inset. Off: light `#7676803D`, dark `#7676805C`; on: `accent_fill`.
200 ms knob slide. Label on the left in Body, switch on the right (settings rows). Identical on all OSes.

### 8.8 Popover / menu
Menu: `raised` opaque, radius 10, padding 4, shadow `e3`, 0.5 px `separator` border, min width 180. Item height 24 (28 win/linux),
radius 5, padding 0 10, icon 16 left optional, Body; shortcut right in `label_secondary`. Hover/keyboard focus = solid
`accent_fill` with white text and white icons (macOS menu behaviour). Separators 1 px `separator` inset 8 and 4 px vertical margin.
Destructive items `destructive` text (hover: red fill white text). Submenu opens at 200 ms hover. Popover: same surface, radius 10,
arrow-less, 8 px offset from anchor, padding 12, dismiss on outside click/Esc. Appear: fade + 4 px translate, 120 ms.

### 8.9 Sheet / modal
Width 420 (confirm) / 520 (forms), radius 14, `raised`, shadow `e4`, padding 20, scrim `scrim`. Title 3 (15/16, 600) for confirms,
Title (22, 600) for forms; body Callout `label_secondary`; buttons right-aligned, gap 8, Primary last. On macOS the sheet drops from the
toolbar edge (translateY -12 -> 0, `panel`); Windows/Linux centre-fade. Destructive confirm: button label names the action
("Delete 12 photos"), not "OK"; secondary is Cancel.

### 8.10 Tooltip
Dark chip both themes: `#212121` @ 96% (`#212121F5`), text `#FFFFFF` Callout, padding 4 8, radius 4, shadow `e3`, delay 500 ms,
max width 260; shows action name + shortcut in `label_secondary`-on-dark `#BDBDBD`.

### 8.11 Toast
Capsule, height 36, padding 0 16, `#323232F0`, text `#FFFFFF` Callout, optional borderless action in `#90CAF9`, shadow `e3`.
Bottom-centre, 16 px above the tray/filmstrip/pill; one at a time (replace); motion per section 6. Used for: copied to clipboard, exported, moved to Trash (with Undo).

### 8.12 Photo grid cell
- Layout: justified-square grid; thumbnail edge from slider 80-320 (default 160), gutter 4, outer margin 16. Image `cover`-cropped to 1:1,
  radius 6; "Show full photo" setting switches to `contain` on `thumb_placeholder`.
- Placeholder `thumb_placeholder` until loaded, then 200 ms fade-in; never a spinner.
- Hover or keyboard focus (>= 120 px cells): top-right 24 px circle star-toggle chip and bottom-left filename chip (Footnote, white on `#00000099`, radius 4,
  max 80% width, ellipsis), fade `hover` 120 ms. No scale/zoom on hover.
- Starred: always-visible filled star 14 px (`star`, outlined) inside a 22 px `#00000099` circle, bottom-right.
- Selected: 3 px `accent` ring outside the image (radius 8), image inset by nothing, plus 20 px circle badge top-left (`accent_fill`, white `check` 12);
  selection overlay `accent` @ 12% on the image. Window inactive: ring `selection_inactive` colour.
- Keyboard cursor (not selected): 2 px `accent` ring offset 2.
- In Photo Tray: small 6 px `accent` dot top-left inside the image.
- Colour labels: 3 px stripe of the label colour (section 2.5) on the cell's bottom edge, 8 px dot in the info panel.
- Marquee select: fill `accent` @ 12%, 1 px `accent` border. Click/Shift-click/Cmd-or-Ctrl-click/Cmd-or-Ctrl-A as native.
- Drag out: 50% opacity ghost thumbnail with count badge.

### 8.13 Folder sticky header
Height 44 (when stuck: 36 compact), padding 0 16, background `content_bg` @ 92% (`#FAFAFAEB` / `#212121EB`), 1 px `separator` bottom only
while stuck. Left: name Title 3 (15, 600) `label`; below or beside: date range + "142 photos" Subhead `label_secondary` (single line:
`Name  -  Mar 2026  -  142 photos`, separators are `label3`). Right (fade in on header hover): borderless buttons "Select all", "Slideshow",
icon `dots-three`. Next header pushes the stuck one off (no overlap). Collapse is not supported (YAGNI).

### 8.14 Photo Tray
Floating card docked at the bottom of the content area, inset 12 left/right/bottom, radius 14, `raised` @ 92%, 1 px `separator`, shadow `e2`.
Height 88 (thumbs 56 + padding 16), slides up `panel`; empty state = 44 px collapsed capsule with `tray` icon + "Drop photos here to hold a selection" Subhead secondary.
Left: scrolling thumbnails 56 x 56, radius 6, gap 6; hover shows a `x` remove chip; first-in-first. Count badge Caption `accent_fill` pill at
card top-left, inset 4 px. Right group (gap 4, icon buttons with labels in tooltip; labels visible when width >= 900):
Rotate left, Rotate right, Slideshow, Export, Print, `dots-three` (GIF, Copy, Rename...), then 1 px divider, **Clear** (borderless), then Delete (icon, `destructive`).
Tray photos can be dragged between folders/sidebar. Use the tray disclosure button. Ctrl+T retains the config editor.

### 8.15 Viewer control pill (always dark)
Floating capsule, bottom-centre, 16 px above the filmstrip (or above the window bottom when the filmstrip is hidden), height 44, padding 0 8,
gap 2, `glass_dark_tint` @ 78%, 1 px `glass_border`, top highlight, shadow `e4`. Buttons 36 x 36 round (hover `#FFFFFF1F`, pressed `#FFFFFF33`,
active `#64B5F633` + icon `#90CAF9`), icons 18 px `on_glass`. Groups separated by 1 x 16 `#FFFFFF29`:
`prev | next`, `play`, `rotate-left | rotate-right`, `zoom-out | 100%/Fit label (Footnote, 44 wide, click toggles fit/1:1) | zoom-in`, `star | info | edit (sliders-horizontal)`.
Tooltips with shortcuts. Auto-hides (section 6). A top-left capsule button "Library" (`caret-left` + text) 32 high sits under/next to the traffic lights and hides with the pill;
the Library button always returns to the grid. Preserve the Escape priority and double-click preferences in FEATURES.md.
Zoom HUD: transient centred chip "125%" for 900 ms (existing behaviour), Callout white on `#000000A6`, radius 14.

### 8.16 Filmstrip (always dark)
Full-width bottom strip, height = thumb edge + 24 (88 at 64, 120 at 96), `glass_dark_tint` @ 78% with 1 px top `glass_border`; padding 12 16; square thumbs using the saved size (64 illustrated, cover), radius 4, gap 6; current =
2 px `#FFFFFF` ring and opacity 1.0, others opacity 0.75, hover 1.0; centres the current item with 200 ms scroll; click selects (slide transition),
wheel scrolls horizontally. Slides down out of view with the pill; `Ctrl+2` toggles it persistently.

### 8.17 Edit panel (always dark)
Right side, width 320, background `#1C1C1E` @ 96% (opaque on Linux/GNOME), 1 px left `separator`, no shadow. Slides in `panel`; the viewer canvas re-fits to the
remaining width (animate the fit, do not overlay the photo). Header (52 high, starting at y32 below Windows captions and y0 when clear): segmented control with three segments
**Basic Fixes / Tuning / Effects** (icons `magic-wand`, `sliders`, `sparkle` + text; text-only below 300 px), padding 0 16. Scroll body padding 16, section gaps 20.
Sticky footer 56 high: left `Undo` / `Redo` icon buttons + borderless `Reset`; right Primary **Done** (secondary while Apply is present); a borderless `Revert to original` in the overflow menu.
- **Basic Fixes:** 2-column grid of tool tiles (each (320-32-8)/2 = 140 x 64, radius 14, fill `#FFFFFF14`, icon 20 over label Callout, hover `#FFFFFF1F`).
  Fill light opens the same adjustment as Tuning. Tiles: Auto enhance (accent-tinted, first), Crop, Straighten, Red-eye, Retouch, Fill light, Text, Resize, Remove background, Flip, Rotate, Colour picker. Choosing a tool expands an inline options
  area below the grid (accordion 280 ms) with its sliders + `Apply` Primary / `Cancel`; one open at a time. Crop shows aspect chips (Original, 1:1, 4:3, 16:9, Free) as a segmented wrap.
- **Tuning:** vertical list of bipolar sliders (section 8.6): Fill light, Highlights, Shadows, Exposure, Contrast, Colour temperature (track allowed a 2-stop blue-to-amber gradient, the only gradient in the app), Saturation, Sharpen.
  Row: label Callout `on_glass` left, value Footnote right (`on_glass_secondary`), slider below; row height 52. Changes preview live (debounce render 16 ms), commit on release.
- **Effects:** 2-column grid of preview thumbnails with width (panel width − 40)/2 and height 104/140 of width, radius 6, label Footnote under (centred); selected = 2 px `#64B5F6` ring;
  below grid an "Amount" slider appears for the chosen effect. "None" first.
- Overlay mode controls (ghost, click-through, always on top, opacity) are **not** in the edit panel: they live in the toolbar overflow menu and
  a compact corner group (see 8.18).

### 8.18 Compact corner group (the old text toolbar)
Capsule (height 36, glass_dark or `raised` depending on mode) at top-right of the viewer under the window controls: `push-pin` (always on top),
`ghost` (overlay), `cursor-click` (click-through), opacity popover. Active = `accent_tint` + icon `accent_text`. Hidden in Library mode; shown in
viewer with the pill's auto-hide rules. Menu overflow `dots-three` lists the remaining commands (Print, GIF maker, Macros, Metadata, Clipboard).

### 8.19 Settings window
Separate window 560 wide, height fits pane (max 640), not resizable, centred; opened with Cmd/Ctrl+,. Background `window_bg`, toolbar 52 with
icon-tab buttons (56 x 44: icon 20 + Footnote label; selected = `accent_text` icon and `accent_tint` radius 8): General, Appearance, Shortcuts, Overlay, Advanced.
Pane: padding 20 24; groups = `grouped_bg` boxes, radius 10, 1 px `separator` hairline between rows inset 12; row height 36 (44 with description);
label Body left, control right (toggle, segmented, popup button, slider); description Subhead `label_secondary` below the label. Section title Subhead
semibold `label_secondary` above each group (inset 12). Shortcuts pane (keymap editor): rows `action name` + key-cap chips (Footnote mono, radius 4,
fill `control_fill`, 1 px `separator`, padding 2 6); click row -> chip becomes "Press keys..." with `focus_ring`; conflicts shown with `warning` icon + Subhead text;
`Reset` borderless per row and a global one. Appearance: Light / Dark / Match system (segmented with small preview glyphs), "Reduce transparency", "Interface size".
Changes apply immediately; no OK/Apply buttons.

---

## 9. The "Apple x Google" signature

What reads as **Apple**:
- Unified 52 px toolbar, full-height translucent sidebar with 28 px rows and quiet 11 px section headers.
- 13 px system font, sentence case, 4/8 grid, concentric radii, hairline separators, restrained shadows that appear only on floating layers.
- Native window controls per OS, native font per OS, sheets that drop from the toolbar, menu hover in solid accent.
- Fill-state icons for selection (Phosphor Regular -> Fill) like SF Symbols.
- Photo darkroom for viewing/editing (always-dark viewer and panel).

What reads as **Google**:
- The Material tonal palette is the entire colour system: Grey 50/100/200 neutrals, Blue 700/300 accent, Red 700/400, Amber star,
  MUI 12% divider, Material dark-elevation overlays instead of pure black cards, the snackbar toast (`#323232`).
- Contrast-first accent choice (every text/fill pair is >= 4.5:1, listed in section 2).
- Picasa DNA: Photo Tray, folder-first library with sticky headers, Basic Fixes / Tuning / Effects, colour labels in the five logo hues.
- A friendly rounded, slightly softer geometry (6-14 px radii, capsule pills) rather than Apple's sharp 5 px legacy corners.

Signature moments (keep, they are the identity): (1) accent blue between the logo's cyan and electric-blue petals;
(2) the five-colour label dots that echo the logo; (3) the cell -> viewer shared-element zoom with the 0.32 s Picasa slide; (4) the bipolar
hairline sliders in Tuning; (5) the frosted pill that vanishes when you stop moving the mouse.

---

## 10. Implementation checklist for the UI workers
1. `ui/theme.rs` (tokens above, `Global`), `ui/fonts.rs` (family resolution), `ui/icons.rs` (enum + embedded SVGs + test), `ui/motion.rs` (easing + spring).
2. Window setup per section 3/5.6 behind a `platform_chrome()` helper; one place for per-OS differences (`cfg!`).
3. Build components in this order: Button/IconButton, Segmented, Slider, Toggle, SearchField, Menu/Popover, Sheet, Tooltip, Toast, then Sidebar, Toolbar, Grid cell + sticky header, Tray, Viewer pill + filmstrip, Edit panel, Settings.
4. Every component takes colours from `Theme` only (no hex in component code), sizes from constants in `ui/metrics.rs`.
5. Run a contrast test over the token pairs listed in section 2 (unit test using the WCAG formula) so palette changes cannot regress accessibility.
6. Test matrix: macOS light/dark, Windows 11 Mica light/dark, Ubuntu GNOME (opaque) and KDE (blur), at 100% / 150% / 200% scale, with Reduce transparency and Reduce motion on.
