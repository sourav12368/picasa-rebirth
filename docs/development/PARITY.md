# Feature routes for the GPUI rebuild

This is a design map. The checkboxes in [FEATURES.md](FEATURES.md) track verification. Each ID links to the complete requirement, including its ranges, defaults, exceptions and timing. IDs follow the 259 main entries and two indented screenshot checks in reading order.

The Viewer menu opens from right click or the corner More button. Settings opens with Ctrl+, or Cmd+, and Edit opens from the pill. Keys in editing rows also work from the focused Viewer canvas. Text entry and modal controls take precedence. A dash means automatic behaviour or a control with no separate shortcut. Shared commands use the same handler from every surface.

The old toolbar becomes a configurable command group with overflow. The refreshed palette, mark and component geometry follow [DESIGN.md](DESIGN.md). Preserve the legacy behaviour, user settings and narrow overlay controls. For deletion, the menu always requests Trash. Shift+Delete on the canvas requests permanent deletion using its own prompt preference.


## Command line, startup, process model

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F001](FEATURES.md#L18) | Shell | Capture PNG after settling | --screenshot FILE |
| [F002](FEATURES.md#L19) | Shell | Inactive window and Windows bottom level | --screenshot FILE |
| [F003](FEATURES.md#L20) | Shell | macOS launch without activation | --screenshot FILE |
| [F004](FEATURES.md#L21) | Shell | Replace config with defaults | --reset-config |
| [F005](FEATURES.md#L22) | Library or Viewer | Launch with folder or file | path argument |
| [F006](FEATURES.md#L23) | Shell | Windows release console suppression | — |
| [F007](FEATURES.md#L24) | Shell | Initial bounds from saved size or 1280×720 | — |
| [F008](FEATURES.md#L25) | Shell | Resize floor 120×120 | — |
| [F009](FEATURES.md#L26) | Shell | Alpha-capable surface even under opaque fills | — |
| [F010](FEATURES.md#L27) | Shell | Restore native frame per style and fullscreen | — |
| [F011](FEATURES.md#L28) | Shell | Restore pin | — |
| [F012](FEATURES.md#L29) | Shell | Restore saved origin | — |
| [F013](FEATURES.md#L30) | Shell | Restore eligible native fullscreen | — |
| [F014](FEATURES.md#L31) | Shell | macOS elevated launch policy | — |
| [F015](FEATURES.md#L32) | Shell | System font resolution per OS | — |
| [F016](FEATURES.md#L33) | Shell | App title | — |
| [F017](FEATURES.md#L34) | Library or Viewer | Single and multiple path handlers | Drop files or folders |
| [F018](FEATURES.md#L35) | Overlay | macOS release elevation on exit | — |

## Configuration

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F019](FEATURES.md#L42) | Settings · Advanced | Block config writes | — |
| [F020](FEATURES.md#L43) | Settings · Appearance | Border style | F12 |
| [F021](FEATURES.md#L44) | Settings · Appearance | Border width | — |
| [F022](FEATURES.md#L45) | Settings · Appearance | Chrome opacity | — |
| [F023](FEATURES.md#L46) | Settings · Appearance | Rounded corners | — |
| [F024](FEATURES.md#L47) | Settings · Appearance | Light, Dark and Mixed, migrate saved menu preference | Ctrl+F7, Ctrl+F6 |
| [F025](FEATURES.md#L48) | Settings · Appearance | Border colour and legacy lift | — |
| [F026](FEATURES.md#L49) | Viewer | Background picker including custom | F6, F7, F8 |
| [F027](FEATURES.md#L50) | Settings · General | Remember background, position, size and fullscreen | — |
| [F028](FEATURES.md#L51) | Shell | Track normal bounds and fullscreen state | — |
| [F029](FEATURES.md#L52) | Overlay | Pin | F4 |
| [F030](FEATURES.md#L53) | Overlay | Opacity slider | Alt+Up or Down |
| [F031](FEATURES.md#L56) | Viewer | Move entire window | F3, Shift inverts drag |
| [F032](FEATURES.md#L57) | Settings · Advanced | Accept legacy fit_window_at_resize in JSON without runtime effect | — |
| [F033](FEATURES.md#L58) | Viewer | Stretch small images | Ctrl+Up or Down |
| [F034](FEATURES.md#L59) | Viewer | Slideshow › Loop | — |
| [F035](FEATURES.md#L60) | Viewer | Slideshow › Shuffle | — |
| [F036](FEATURES.md#L61) | Viewer | Slideshow › Zoom effect | — |
| [F037](FEATURES.md#L62) | Settings · Appearance | Smooth zoom and slide | — |
| [F038](FEATURES.md#L63) | Settings · General | Wheel switches images | — |
| [F039](FEATURES.md#L64) | Settings · General | Escape exits | — |
| [F040](FEATURES.md#L65) | Settings · General | Maximum step rate | — |
| [F041](FEATURES.md#L66) | Settings · Advanced | Nearest sampling threshold | — |
| [F042](FEATURES.md#L67) | Settings · General | Natural sort and include subfolders | — |
| [F043](FEATURES.md#L68) | Settings · Appearance | Auto-hide edge arrows | — |
| [F044](FEATURES.md#L71) | Settings · Appearance | Toolbar, filmstrip, auto-hide, animation and thumbnail size | Ctrl+1, Ctrl+2, Ctrl+3 |
| [F045](FEATURES.md#L72) | Viewer | Information displayed › Title fields | — |
| [F046](FEATURES.md#L73) | Viewer | Info card | Ctrl+D |
| [F047](FEATURES.md#L74) | Settings · Appearance | Configure all 19 toolbar commands | — |
| [F048](FEATURES.md#L77) | Viewer | Slideshow › Interval presets | — |
| [F049](FEATURES.md#L78) | Settings · General | Start slideshow on open | — |
| [F050](FEATURES.md#L79) | Edit · Basic Fixes | Eraser size | Ctrl+Shift+wheel |
| [F051](FEATURES.md#L80) | Edit · Basic Fixes | Colour key sample size | Ctrl+Alt+wheel |
| [F052](FEATURES.md#L81) | Settings · Appearance | Viewer colour correction | — |
| [F053](FEATURES.md#L84) | Settings · General | JPEG quality | — |
| [F054](FEATURES.md#L85) | Settings · General | Default save format | — |
| [F055](FEATURES.md#L86) | Settings · Advanced | Read legacy save_dialog_disable without changing dialog behaviour | — |
| [F056](FEATURES.md#L87) | Settings · Advanced | Read legacy refresh_image_if_edited without enabling refresh | — |
| [F057](FEATURES.md#L88) | Library or Viewer | Remember last open directory | — |
| [F058](FEATURES.md#L89) | Settings · Advanced | Separate trash and permanent delete prompt preferences | — |
| [F059](FEATURES.md#L90) | Settings · Shortcuts | Restore active keymap | — |
| [F060](FEATURES.md#L91) | Settings · Advanced | Raw JSON, Apply & Save, Reset | Shift+F2, Ctrl+T |
| [F061](FEATURES.md#L92) | Edit · Tuning | All 12 colour parameters and defaults | — |

## Keyboard shortcuts

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F062](FEATURES.md#L99) | Viewer | Previous | Left, R |
| [F063](FEATURES.md#L100) | Viewer | Next | Right, F |
| [F064](FEATURES.md#L101) | Viewer | Frame step | PageUp, PageDown |
| [F065](FEATURES.md#L102) | Viewer | Play or pause slideshow | Space |
| [F066](FEATURES.md#L105) | Viewer | Pan | Hold W, A, S, D |
| [F067](FEATURES.md#L106) | Viewer | Continuous zoom | Hold Up or Down |
| [F068](FEATURES.md#L107) | Viewer | Incremental or fine zoom | +, =, − with optional Alt |
| [F069](FEATURES.md#L108) | Viewer | Fit or actual size | 0, E, Ctrl+0 |
| [F070](FEATURES.md#L109) | Viewer | Fit with or without enlargement | Ctrl+Up, Ctrl+Down |
| [F071](FEATURES.md#L110) | Viewer | Move entire window | F3 |
| [F072](FEATURES.md#L111) | Viewer | Reload original | F5 |
| [F073](FEATURES.md#L112) | Viewer | Fullscreen | F11 |
| [F074](FEATURES.md#L113) | Viewer | Cycle border | F12 |
| [F075](FEATURES.md#L114) | Viewer | Toolbar, filmstrip, auto-hide | Ctrl+1, Ctrl+2, Ctrl+3 |
| [F076](FEATURES.md#L115) | Viewer | Info card | Ctrl+D |
| [F077](FEATURES.md#L118) | Viewer | Rotate left or right | Ctrl+Left or Right |
| [F078](FEATURES.md#L119) | Edit · Basic Fixes | Mirror horizontally | Shift+Left or Right |
| [F079](FEATURES.md#L120) | Edit · Basic Fixes | Mirror vertically | Shift+Up or Down |
| [F080](FEATURES.md#L121) | Edit · Basic Fixes | Free rotation | Alt+Left or Right, release Alt to reset base |
| [F081](FEATURES.md#L122) | Edit · Basic Fixes | Select visible area | Ctrl+A |
| [F082](FEATURES.md#L123) | Edit · Basic Fixes | Apply crop | Enter |
| [F083](FEATURES.md#L124) | Viewer | Fill selection or trash photo, permanent deletion only by explicit shortcut | Delete, Shift+Delete |
| [F084](FEATURES.md#L125) | Edit · Basic Fixes | Inpaint selection | Insert |
| [F085](FEATURES.md#L126) | Viewer | Copy, cut, paste | Ctrl+C, Ctrl+X, Ctrl+V |
| [F086](FEATURES.md#L127) | Edit · Effects | Noise removal | Ctrl+N |
| [F087](FEATURES.md#L128) | Edit · Basic Fixes | Resize sheet | Ctrl+R |
| [F088](FEATURES.md#L129) | Edit · Tuning | Reset and redo colour | Ctrl+Q, Ctrl+W |
| [F089](FEATURES.md#L130) | Viewer | Reset all | Ctrl+Z |
| [F090](FEATURES.md#L133) | Library or Viewer | Open | Ctrl+O |
| [F091](FEATURES.md#L134) | Viewer | Open with, reveal, wallpaper | Ctrl+E, Ctrl+F, Ctrl+B |
| [F092](FEATURES.md#L135) | Viewer | Rename, config, reveal config | F2, Shift+F2, Ctrl+F2 |
| [F093](FEATURES.md#L136) | Settings · Advanced | Config editor | Ctrl+T |
| [F094](FEATURES.md#L137) | Viewer | EXIF, map or missing GPS notice | Ctrl+I, Shift+I |
| [F095](FEATURES.md#L138) | Viewer | Print preview, direct print | Ctrl+P, Shift+P |
| [F096](FEATURES.md#L139) | Viewer | GIF maker, animation playback | Ctrl+G, Shift+G |
| [F097](FEATURES.md#L140) | Viewer | Shortcuts, macros | Ctrl+K, Ctrl+M |
| [F098](FEATURES.md#L141) | Viewer | Help, release notes | F1, Ctrl+F1 |
| [F099](FEATURES.md#L144) | Viewer | Pin, close | F4, Alt+F4 |
| [F100](FEATURES.md#L145) | Viewer | Black, white, transparent, combined dark or light | F6, F7, F8, Ctrl+F6, Ctrl+F7 |
| [F101](FEATURES.md#L146) | Overlay | Adjust opacity with feedback | Alt+Up or Down |
| [F102](FEATURES.md#L147) | Overlay | Ghost toggle | Alt+G |
| [F103](FEATURES.md#L148) | Overlay | Hand over and recover | Backslash |
| [F104](FEATURES.md#L149) | Viewer | Exit preference, crop, menu, info, slideshow and fullscreen or minimize priority | Escape |
| [F105](FEATURES.md#L150) | Viewer | Ignore suppressed or unmapped commands | — |

## Mouse, trackpad and pointer behaviour

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F106](FEATURES.md#L154) | Viewer | Pointer-anchored zoom | Wheel |
| [F107](FEATURES.md#L155) | Viewer | Previous or next in step mode | Wheel without Ctrl |
| [F108](FEATURES.md#L156) | Edit · Basic Fixes | Eraser and key sample sizing | Ctrl+Shift+wheel, Ctrl+Alt+wheel |
| [F109](FEATURES.md#L157) | Viewer | Trackpad zoom | Pinch |
| [F110](FEATURES.md#L158) | Viewer | Fit or actual size | Double left click |
| [F111](FEATURES.md#L159) | Viewer | Fit or actual size | Middle click |
| [F112](FEATURES.md#L160) | Viewer | Zoom to rectangle | Middle drag |
| [F113](FEATURES.md#L161) | Viewer | Pan or move window | Left drag, Shift to invert |
| [F114](FEATURES.md#L162) | Edit · Basic Fixes | Erase | Ctrl+Shift+left click or drag |
| [F115](FEATURES.md#L163) | Edit · Basic Fixes | Colour key | Ctrl+Alt+left click or drag |
| [F116](FEATURES.md#L164) | Viewer | Sample background | Ctrl+Alt+Shift+left click |
| [F117](FEATURES.md#L165) | Edit · Basic Fixes | Crop with optional aspect lock | Right drag |
| [F118](FEATURES.md#L166) | Viewer | Context menu | Right click |
| [F119](FEATURES.md#L167) | Viewer | Dismiss menu | Left or middle click outside |
| [F120](FEATURES.md#L168) | Edit · Basic Fixes | Brush outline tracks zoom | — |
| [F121](FEATURES.md#L169) | Edit · Basic Fixes | Selection size and Crop, Copy, Fill, Inpaint bar | Enter, Ctrl+C, Delete, Insert |
| [F122](FEATURES.md#L170) | Viewer | Edge navigation and tooltips | Left or Right, edge hover |
| [F123](FEATURES.md#L171) | Viewer | Hide idle fullscreen pointer | — |
| [F124](FEATURES.md#L172) | Viewer | Reveal top controls | Hover top edge |
| [F125](FEATURES.md#L173) | Viewer | Reveal filmstrip | Hover bottom edge |

## Context menu

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F126](FEATURES.md#L179) | Viewer menu | Copy and paste | Ctrl+C, Ctrl+V |
| [F127](FEATURES.md#L180) | Viewer menu | Open, Save, Save as | Ctrl+O, Ctrl+S, Ctrl+Alt+S |
| [F128](FEATURES.md#L181) | Viewer menu | Save selection as PNG | Ctrl+Shift+S |
| [F129](FEATURES.md#L182) | Viewer menu | Open with, reveal, wallpaper, trash | Ctrl+E, Ctrl+F, Ctrl+B, Delete |
| [F130](FEATURES.md#L183) | Viewer menu | Crop › Apply, select visible, clear and aspect | Enter, Ctrl+A, Esc |
| [F131](FEATURES.md#L184) | Viewer menu | Rotate › Quarter turns, mirrors, angle | Ctrl+Left or Right, Shift+arrows, Alt+Left or Right |
| [F132](FEATURES.md#L185) | Viewer menu | Resize and colour adjustment | Ctrl+R for resize |
| [F133](FEATURES.md#L186) | Viewer menu | Slideshow › Playback, interval and all toggles | Space |
| [F134](FEATURES.md#L187) | Viewer menu | Background & PNG › Ghost 58%, opacity, auto-remove, tolerance, fills and brush sizes | Alt+G, Alt+Up or Down, F6–F8, brush chords F108–F116 |
| [F135](FEATURES.md#L188) | Viewer menu | Direct background rows | F6, F7, F8 |
| [F136](FEATURES.md#L189) | Viewer menu | Border › Style, corners, width and alpha | F12 |
| [F137](FEATURES.md#L190) | Viewer menu | Information displayed › EXIF and title flags | Ctrl+I |
| [F138](FEATURES.md#L191) | Viewer menu | More settings › All configuration, utility and editing commands in linked row | Ctrl+1–3, Ctrl+F6 or F7, Ctrl+K, Ctrl+M, Ctrl+G, Ctrl+N, Shift+F2, Ctrl+F2, Ctrl+F1, F3, F4 |
| [F139](FEATURES.md#L192) | Viewer menu | Pin, fullscreen, pass, info, strip, print, help and exit | F4, F11, Backslash, Ctrl+D, Ctrl+2, Ctrl+P, F1, Alt+F4 |

## Windows, dialogs and overlays

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F140](FEATURES.md#L197) | Viewer | Adaptive title summary and narrow heights | — |
| [F141](FEATURES.md#L198) | Viewer | Style-dependent title visibility | Top edge hover |
| [F142](FEATURES.md#L199) | Viewer | macOS native traffic lights | — |
| [F143](FEATURES.md#L200) | Viewer | Windows and Linux fullscreen, minimize, maximize and close | F11, Alt+F4 |
| [F144](FEATURES.md#L201) | Overlay | Pass, Ghost and pin with status | Backslash, Alt+G, F4 |
| [F145](FEATURES.md#L202) | Viewer | Title movement, maximize and menu | Drag, double click, right click |
| [F146](FEATURES.md#L203) | Viewer | Original aperture glyph in chrome | — |
| [F147](FEATURES.md#L206) | Viewer | Configurable command group and overflow with all 19 actions | Ctrl+1, action keys F062–F104 and F126–F139 |
| [F148](FEATURES.md#L207) | Settings · Appearance | Configure toolbar visibility checklist | — |
| [F149](FEATURES.md#L210) | Viewer | Filmstrip tile sizing, active border and scrolling | Ctrl+2, horizontal scroll |
| [F150](FEATURES.md#L211) | Viewer | Thumbnail fade and pop | — |
| [F151](FEATURES.md#L212) | Viewer | Loading pulse | — |
| [F152](FEATURES.md#L213) | Viewer | Center selected thumbnail | — |
| [F153](FEATURES.md#L214) | Viewer | Worker thumbnail decode cap | — |
| [F154](FEATURES.md#L217) | Viewer | Caption card, file dimensions, temporary note and close | Ctrl+D |
| [F155](FEATURES.md#L220) | Viewer | Timed status toast | — |
| [F156](FEATURES.md#L223) | Viewer | Zoom percentage HUD | — |
| [F157](FEATURES.md#L226) | Library | Compact or expanded empty card with edition and drop hint | Drop, Ctrl+O |
| [F158](FEATURES.md#L229) | Edit · Tuning | Full legacy slider ranges, increments and toggles | — |
| [F159](FEATURES.md#L230) | Edit · Tuning | Reset and redo mark dirty | Ctrl+Q, Ctrl+W |
| [F160](FEATURES.md#L231) | Settings · Appearance | Viewer colour sliders excluding alpha and reset | — |
| [F161](FEATURES.md#L234) | Edit · Basic Fixes | Resize dimensions, aspect lock and percent | Ctrl+R |
| [F162](FEATURES.md#L237) | Viewer | EXIF table, Copy text and Map | Ctrl+I, Shift+I |
| [F163](FEATURES.md#L240) | Settings · Shortcuts | Replace mappings with presets | Ctrl+K |
| [F164](FEATURES.md#L241) | Settings · Shortcuts | Record original and replacement, delete, clear, save and open | Ctrl+K |
| [F165](FEATURES.md#L242) | Settings · Shortcuts | Selectable mapping list | Ctrl+K |
| [F166](FEATURES.md#L245) | Viewer · Macros | Recorder, delay, loops, presets, playback, step list and file controls | Ctrl+M |
| [F167](FEATURES.md#L248) | Viewer · GIF maker | Count, timing, dimensions, loop, status, create and close | Ctrl+G |
| [F168](FEATURES.md#L251) | Viewer · Print | Paper, orientation, centering, rotation, margins, scale and print | Ctrl+P, Shift+P |
| [F169](FEATURES.md#L254) | Viewer · Rename | Prefilled name and extension preservation | F2, Enter |
| [F170](FEATURES.md#L257) | Viewer · Delete | Separate confirmations, suppression, next photo and feedback | Delete, Shift+Delete |
| [F171](FEATURES.md#L260) | Viewer · Help | Mouse, tools and shortcut reference | F1 |
| [F172](FEATURES.md#L261) | Viewer · About | Current version and GPUI credits | Ctrl+F1 |
| [F173](FEATURES.md#L264) | Settings · Appearance | Light and dark visuals with DESIGN tokens | Ctrl+F7, Ctrl+F6 |
| [F174](FEATURES.md#L267) | Viewer | Style-specific double border | F12 |
| [F175](FEATURES.md#L270) | Shell | Original refined five-petal mark in chrome and empty state | — |

## Animations and timing constants

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F176](FEATURES.md#L274) | Viewer | Log zoom spring | Zoom inputs F067–F070 and F106–F112 |
| [F177](FEATURES.md#L275) | Viewer | Zoom and dimension bounds | — |
| [F178](FEATURES.md#L276) | Viewer | Smooth or linear scaling | Wheel |
| [F179](FEATURES.md#L277) | Viewer | Anchor under cursor | Wheel |
| [F180](FEATURES.md#L278) | Viewer | Fit padding and stretch limits | 0, E, Ctrl+0 |
| [F181](FEATURES.md#L279) | Viewer | Directional slide and crossfade | Left or Right |
| [F182](FEATURES.md#L280) | Viewer | Exponential and smoothstep easing | — |
| [F183](FEATURES.md#L281) | Viewer | Strip scaling and reveal timing | — |
| [F184](FEATURES.md#L282) | Viewer | Zoom HUD lifetime | — |
| [F185](FEATURES.md#L283) | Viewer | Toast lifetime and refresh | — |
| [F186](FEATURES.md#L284) | Viewer | Animated GIF and WebP frame scheduling | Shift+G |
| [F187](FEATURES.md#L285) | Viewer | Slideshow intervals and stop at end | Space |
| [F188](FEATURES.md#L286) | Viewer | Nearest sampling when idle at threshold | — |
| [F189](FEATURES.md#L287) | Viewer | Suppress transitions for capture or disabled motion | --screenshot FILE |

## Image pipeline, formats, editing

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F190](FEATURES.md#L292) | Library or Viewer | Supported extension filter | Ctrl+O |
| [F191](FEATURES.md#L293) | Library or Viewer | Report unsupported formats and correct stale format claims | Ctrl+O |
| [F192](FEATURES.md#L294) | Viewer | Decode animated or still photo | — |
| [F193](FEATURES.md#L295) | Viewer · Save as | Format filters and JPEG conversion | Ctrl+Alt+S |
| [F194](FEATURES.md#L296) | Library | Natural or plain folder ordering | — |
| [F195](FEATURES.md#L297) | Library | Folder scan with recursion preference | — |
| [F196](FEATURES.md#L298) | Viewer | Loop and shuffled navigation | Left, Right |
| [F197](FEATURES.md#L299) | Library or Viewer | Single folder or file with siblings | Drop one path |
| [F198](FEATURES.md#L300) | Library or Viewer | Filter and sort multiple photos | Multi-drop or Ctrl+O |
| [F199](FEATURES.md#L301) | Library or Viewer | Remembered multi-select picker | Ctrl+O |
| [F200](FEATURES.md#L304) | Viewer | Bounded neighbour prefetch | — |
| [F201](FEATURES.md#L305) | Library or Viewer | Bounded thumbnail workers and uploads | — |
| [F202](FEATURES.md#L306) | Viewer | Refresh metadata, dimensions and caption on load | — |
| [F203](FEATURES.md#L307) | Viewer | Load error toast | — |
| [F204](FEATURES.md#L310) | Edit · Basic Fixes | Quarter turns and mirrors | Ctrl+Left or Right, Shift+arrows |
| [F205](FEATURES.md#L311) | Edit · Basic Fixes | Free rotation from base | Alt+Left or Right |
| [F206](FEATURES.md#L312) | Edit · Basic Fixes | Clamped pixel crop | Enter |
| [F207](FEATURES.md#L313) | Edit · Basic Fixes | Select visible or entire image | Ctrl+A |
| [F208](FEATURES.md#L314) | Edit · Basic Fixes | Fill selection and prefer PNG if transparent | Delete |
| [F209](FEATURES.md#L315) | Edit · Basic Fixes | Border-based inpaint | Insert |
| [F210](FEATURES.md#L316) | Edit · Effects | Edge-preserving noise removal | Ctrl+N |
| [F211](FEATURES.md#L317) | Edit · Tuning | Ordered colour transform and preview | — |
| [F212](FEATURES.md#L318) | Edit · Basic Fixes | Rectangular background brush | Ctrl+Shift+drag |
| [F213](FEATURES.md#L319) | Edit · Basic Fixes | Replace sampled colours globally | Ctrl+Alt+drag |
| [F214](FEATURES.md#L320) | Edit · Basic Fixes | Auto-remove via border flood fill and tolerance | — |
| [F215](FEATURES.md#L321) | Viewer | Custom background eyedropper | Ctrl+Alt+Shift+click |
| [F216](FEATURES.md#L322) | Viewer | Detect transparency for export | — |
| [F217](FEATURES.md#L323) | Edit · Basic Fixes | Lanczos resize | Ctrl+R |
| [F218](FEATURES.md#L324) | Edit · Tuning | Reset all, reset colour and redo | Ctrl+Z, Ctrl+Q, Ctrl+W |
| [F219](FEATURES.md#L325) | Viewer | Render save, reopen Save as and prompt for PNG | Ctrl+S, Ctrl+Alt+S |
| [F220](FEATURES.md#L326) | Viewer | Save rendered selection | Ctrl+Shift+S |
| [F221](FEATURES.md#L327) | Viewer | Rendered copy, cut and selection-aware paste | Ctrl+C, Ctrl+X, Ctrl+V |
| [F222](FEATURES.md#L328) | Viewer · GIF maker | Scale, resize and encode frame sequence | Ctrl+G |
| [F223](FEATURES.md#L329) | Viewer · Info | Read file and EXIF fields | Ctrl+I |
| [F224](FEATURES.md#L330) | Viewer · Info | Format byte counts | — |
| [F225](FEATURES.md#L331) | Viewer · Info | Signed GPS coordinates | — |
| [F226](FEATURES.md#L332) | Viewer · Info | Open map URL | Shift+I |

## Key remapping and macros

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F227](FEATURES.md#L336) | Settings · Shortcuts | Display chords and None | Ctrl+K |
| [F228](FEATURES.md#L337) | Viewer | Resolve remapped or suppressed keys before dispatch | — |
| [F229](FEATURES.md#L338) | Settings · Shortcuts | Save and open JSON mappings | Ctrl+K |
| [F230](FEATURES.md#L339) | Settings · Shortcuts | Apply keymap presets | Ctrl+K |
| [F231](FEATURES.md#L340) | Viewer · Macros | JSON steps, timed execution and loop stack | Ctrl+M |
| [F232](FEATURES.md#L341) | Viewer · Macros | Rotate left or right, save and next presets | Ctrl+M |

## Window and overlay behaviour

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F233](FEATURES.md#L345) | Overlay | Promote pin across frames and save | F4 |
| [F234](FEATURES.md#L346) | Overlay | Reassert pin on timer and focus events | — |
| [F235](FEATURES.md#L347) | Overlay | Ghost opacity and elevation | Alt+G, Alt+Up or Down |
| [F236](FEATURES.md#L348) | Overlay | Detect transparent state | — |
| [F237](FEATURES.md#L349) | Overlay | Apply alpha once by platform | — |
| [F238](FEATURES.md#L350) | Overlay | Opaque photo hint | — |
| [F239](FEATURES.md#L351) | Overlay | Pass input, pin and restore control | Backslash |
| [F240](FEATURES.md#L352) | Overlay | Borderless monitor bounds | F11 |
| [F241](FEATURES.md#L353) | Viewer | Select native or overlay fullscreen | F11 |
| [F242](FEATURES.md#L354) | Viewer | System decorations per border style | F12 |
| [F243](FEATURES.md#L355) | Shell | Remember normal bounds | — |
| [F244](FEATURES.md#L356) | Viewer | Transparent or configured clear colour | F6, F7, F8 |
| [F245](FEATURES.md#L357) | Overlay | Pause macOS elevation around native dialogs | — |

## Theme and chrome

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F246](FEATURES.md#L360) | Settings · Appearance | Dark, Light and Mixed border palettes | Ctrl+F6 or Ctrl+F7 for paired modes |
| [F247](FEATURES.md#L361) | Viewer | Combined background and theme changes | Ctrl+F6, Ctrl+F7 |
| [F248](FEATURES.md#L362) | Viewer | Style-specific title and border rendering | F12 |

## macOS platform hooks

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F249](FEATURES.md#L381) | Overlay · macOS | Accessory or Regular activation | — |
| [F250](FEATURES.md#L382) | Overlay · macOS | Spaces, cycling and fullscreen collection behaviour | — |
| [F251](FEATURES.md#L383) | Overlay · macOS | Elevation levels | — |
| [F252](FEATURES.md#L384) | Overlay · macOS | Visibility, focus and active space recovery | — |
| [F253](FEATURES.md#L385) | Overlay · macOS | Window alpha, layer, background and shadow | — |
| [F254](FEATURES.md#L386) | Overlay · macOS | Run-loop elevation and input watchdog | — |
| [F255](FEATURES.md#L387) | Overlay · macOS | Global recovery hotkeys | Backslash, Option+Backslash |

## Feedback, frames and persistence

| ID | Screen | Control or behaviour | Shortcut or gesture |
|---|---|---|---|
| [F256](FEATURES.md#L390) | Viewer | All operation success and failure notices | — |
| [F257](FEATURES.md#L391) | Viewer | Dirty filename marker | — |
| [F258](FEATURES.md#L392) | Viewer | Frame selection and playback | PageUp, PageDown, Shift+G |
| [F259](FEATURES.md#L393) | Viewer | Lazy colour texture and identity fast path | — |
| [F260](FEATURES.md#L394) | Viewer | Exclude viewer correction from export and clipboard | Ctrl+S, Ctrl+C |
| [F261](FEATURES.md#L395) | Settings | Autosave preference changes unless blocked | — |

## Dropped (ponytail)

Legacy fields without behaviour remain readable for migration. Unsupported codecs in F191 were never implemented.

Stage 8 audit:
- F041 nearest sampling threshold: GPUI 0.3 `paint_image` has no sampler choice. The slider is removed, `scaling_threshold` is still read.
- Animate thumbnail loading (`thumbnail_animations`) and the title info toggles (`show_app_name` to `show_filesize`) have no consumer in the GPUI Viewer. The toggle is removed, the fields are still read.
- Not testable on this Windows machine: macOS accessory policy, Spaces, NSWindow levels, Carbon hotkeys and macOS screenshot activation (FEATURES lines 20, 31, 35, 381-387).
- Stage 8 connected `subfolders_at_folder_open` (sibling scan) and `zoom_effect` (slideshow zoom 1.0008 per 60 Hz frame). Both compile and run but were not exercised by an automated check.
- Unticked items elsewhere in FEATURES.md have code in the earlier stages. They were not individually re-exercised in stage 8 and stay unticked.
