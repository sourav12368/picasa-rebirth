# Gemini design review, 2026-12-20

**Inspected:** [DESIGN.md](DESIGN.md) (632 lines), [SCREENS.md](SCREENS.md) (287), [LOGO.md](LOGO.md) (87), [HANDOVER.md](HANDOVER.md) §2, and [preview.png](../../packaging/logo/png/preview.png). **Not inspected:** `build_logo.py`, SVGs/icons, `PARITY.md`, `ARCHITECTURE.md`, `FEATURES.md`, `spike-blur.png`, or source code. Owner decisions in HANDOVER §2 are preserved.

### P1 — Fix before build
1. **Geometry collisions**
   - **Windows overlay min (`120×120`) < caption zone (`138×32`)** ([DESIGN.md §5.6](DESIGN.md)): Three `46×32` buttons overflow `120` px. Hide Min/Max or shrink targets below `180` px.
   - **Effects grid overflow** ([DESIGN.md §8.17](DESIGN.md), [SCREENS.md §3](SCREENS.md)): Fixed `140×104` previews overflow `288` px min panel (`2×140+32+8=320`). Size as `(panel_w−40)/2` at ~4:3.
   - **Filmstrip height conflict**: [DESIGN.md §8.16](DESIGN.md) fixes `88` px (`64+24`); [SCREENS.md §2](SCREENS.md) makes it dynamic (`thumb+24`, `120` at legacy `96`), shifting the pill from `y572` to `y540`. Unify both.
   - **Edit header offset**: [DESIGN.md §8.17](DESIGN.md) aligns the `52` px tab bar with the toolbar; [SCREENS.md §3](SCREENS.md) drops it beneath `32` px captions (`y32..84`). Specify exact inset.
2. **Spec contradictions**
   - **Sidebar section header**: [DESIGN.md §4](DESIGN.md) says `Headline` (`13/16` mac, `14/20` Win/Linux); [§8.1](DESIGN.md) says `11/14` (`12` Win/Linux).
   - **All-caps**: `COMMUNITY EDITION` in [SCREENS.md §6](SCREENS.md) violates [DESIGN.md §1/§4](DESIGN.md). Use sentence case.
   - **Incomplete `Theme` struct** ([DESIGN.md §2.6](DESIGN.md)): Missing `separator_strong`, `accent_hover/pressed`, `destructive_hover/tint`, `star_empty`, `success`, `warning`, `scrim`, `thumb_placeholder`, `grouped_bg`, `on_accent`, `selection_inactive`, `glass_*`, `on_glass*`, blocking §10.4 (no hex in components).
   - **Dark sidebar mismatch**: `#1A1A1A` (§2.3) vs `#1F1F1F` on Linux GNOME (§3.1).
3. **Accessibility & contrast**
   - **`star_empty` fails 3:1**: `#9E9E9E` (§2.2) is `2.6:1` on light; darken to `#757575`. Check dark `#757575` on `surface_raised` `#303030` too (`~2.9:1`).
   - **Glass over white photos**: Test composited `#1C1C1EC7` over `#FFFFFF` (`~#4E4E50`), where `#64B5F6` (`~3.7:1`) fails `4.5:1` for text.
   - **Focus & keyboard**: Add a `1` px contrast halo on photo `focus_ring`; reveal hover-only star chips on focus; add a keyboard reset key for bipolar sliders (§8.6).

### P2 — Hierarchy, legibility & OS limits
4. **Legibility**: `10 px` `Footnote`/`Caption` (macOS, §4) over scrims is tight; raise floor to `11 px`. Enumerate fixed-width numeric labels (`8 / 84`, `125%`, counts, crop dims) since GPUI lacks tabular numerals.
5. **Hierarchy & icons**:
   - Edit panel with an open Basic Fix shows two Primary CTAs (`Apply` + `Done`, §8.17), breaking §8.5; demote `Done` to Secondary while a tool is open.
   - `Fill light` duplicates across Basic Fixes and Tuning (§8.17).
   - Empty Library (§6) duplicates `Add Folder` (sidebar + card); hide sidebar button when empty.
   - Disambiguate reused Phosphor icons (§7): `circle-half` (3 uses), `sparkle`, `eye`, `arrow-counter-clockwise`, `check-circle`.
   - Tray count badge at `−8 px` (§8.14) risks clipping under scrolled rows.
6. **OS/GPUI limits**: Whole-window blur only; Windows `Blurred` showed black captions/flat grey (§3). Gate Wayland pass-through/topmost/global hotkeys and SSD caption suppression in §5.6. Drop or budget the `24×24` fake-blur pill (§3.1).

### P3 — Logo at icon sizes ([LOGO.md](LOGO.md), [preview.png](../../packaging/logo/png/preview.png))
Overlaps are cleanly luminous (no mud), and bare 16–32 px small marks stay crisp on light/dark. Three refinements:
- **Squircle shape**: Exponent `7` looks boxy/flat-sided in `preview.png`; soften toward `~4.5–5`.
- **48→64 px jump**: `mark-small` (48, wider aperture, no overlaps) shifts abruptly to `mark` (64). Harmonize aperture weight.
- **16/32 px `icns` plate**: Faint white rim disappears on light backgrounds and squeezes petals; strengthen rim (`#0000001A`) on 16/32 px plates.

## Resolution

1. Adopted the narrow caption and responsive grid rules. Kept the legacy filmstrip preference and defined header offsets in DESIGN and SCREENS.
2. Aligned section type, casing and opaque dark colour. The Theme example is incremental. Require each component state to resolve from the theme as it ships.
3. Increased empty-star contrast and added white glass text, a two-tone focus edge, keyboard star reveal and a focused reset key.
4. Set an 11 px text floor and reserved widths for counters and dimensions.
5. Kept one primary action in edit previews and one Add Folder action when empty. Inset the tray badge. Fill light shares a single adjustment across two routes. Keep repeated glyphs with named controls in distinct groups to preserve Phosphor consistency.
6. Removed simulated blur. Require capability checks for Wayland and avoid duplicate server controls.
7. Retain approved draft 2. The preview confirms clean overlaps and readable small marks. Changing the silhouette, aperture or plate now would undo the reviewed size-specific treatment. Recheck the rim against a native macOS Dock during platform QA.

These decisions change the specification. Verify the implemented screens again in the screenshot review.
