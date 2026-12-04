# Glowgrid components

Every component in the system, what it is for, its states, and how it moves. The web kit
(`kit/web`) implements all of them in the Noita look; the GTK and QML columns say what exists there
today.

See them live: open [`kit/web/demo.html`](kit/web/demo.html), or build one shareable file with
`python3 tools/build_single.py`. Motion names refer to [`MOTION.md`](MOTION.md): spatial movement uses
springs drawn on the pixel grid, effects use held steps and appear in place.

**Reading the tables.** *Class* is the web class; the markup to copy is in `demo.html`.
*Motion* names the primitive and when it plays. GTK: ● styled in `kit/gtk4/glowgrid.css`,
○ a stock widget the stylesheet restyles, blank = build it from `.row`/`.panel`. QML: the
component file in `kit/qml`, or blank.

## Rules every component follows

1. Square corners. `border-radius` is always 0.
2. No offset drop shadows. A thing is a flat fill in a 2 px grey `frame`; panels add a 2 px black
   line outside the frame (a zero-offset spread).
3. Fills are flat token colours: `panel`, `slot`, `wall`, `void`. No gradients; shade with a
   dither or stepped bands.
4. Gold is the one hot accent: at rest a surface has at most one gold thing. Material colours
   (health, mana, flight, toxic, fire, water, blood, polymorph) mark bars and states only.
5. Type: Ark Pixel for every word (12 cut at 12/24 px for chrome and titles, 10 cut at 20/40/60 px for reading
   text), VT323 for numbers, code, hostnames and dates, Silkscreen 8 px for tiny labels. Bold is the pixel
   bold shadow, never font-weight. Ligatures off.
6. The frame is the state: `frame` at rest, `frame-lit` on hover, `focus` (white-gold) when focused
   or selected. Never a second outline box, never purple.
7. Motion is primary. Position and size ride springs drawn on the 2 px grid; colour and opacity
   change in held steps; things appear in place. Hover hops 2 px, press sinks 2 px.

## HUD

| Component | Class | States | Motion | GTK | QML |
| --- | --- | --- | --- | --- | --- |
| Slot | `gg-slot` (+ `selected`, `data-rarity="uncommon / rare / epic / legendary / cursed"`), rows in `gg-slots` | empty, filled, hover, selected, focus | frame steps (press) | | |
| Wand card | `gg-wand` (+ `selected`) | rest, selected | none | | |
| Item tooltip | `gg-item` | shown | appears in place | | |
| Stat row | `p.gg-statrow` (+ `up` / `down`) | | the value flashes when it changes | | `GgLabel` + `GgValue` |
| Bar | `gg-gauge` + `health` / `mana` / `flight` (gold otherwise), fill `--v` | any level | fills in 8 steps when it appears | | |
| Gold counter | `gg-gold` | | the amount rides a ticker | | |
| Message log | `gg-log` of `gg-logline` (+ `old`) | new, old | a new line appears in place; older lines dim | | |
| Swatch | `gg-swatch` with `--c` | | none | | |
| Session row | `gg-session` (`aria-current="true"` for the open one) | rest, hover, current, focus | frame steps (press) | | |
| World | `gg-world` around a `<canvas>` drawn by `NoitaWorld.draw` | seeded | 12 frames a second; one still frame under reduced motion | | |

## Actions

| Component | Class | States | Motion | GTK | QML |
| --- | --- | --- | --- | --- | --- |
| Button | `gg-btn` + `primary` / `ghost` / `danger` | rest, hover, pressed, focus, disabled, busy | hover lights the frame and hops 2 px; press sinks 2 px; `busy` runs a 5-cell chase | ● `button.text` | `GgButton` |
| Icon button | `gg-iconbtn` | rest, hover, pressed, focus, disabled | hover lights the frame; press sinks 2 px | ● `button.icon` | |
| Segmented control | `gg-segment` | one segment gold | colour steps over 80 ms | | |
| Link | `gg-link` | rest, hover | underline becomes a filled block (press) | | |

## Inputs

| Component | Class | States | Motion | GTK | QML |
| --- | --- | --- | --- | --- | --- |
| Text field | `gg-input` in `gg-field` | rest, hover, focus, invalid, disabled | on focus the frame itself turns white-gold; `invalid` plays shake once | ○ entry | |
| Launcher input | `gg-input value` | as text field | gold block caret | | |
| Text area | `textarea.gg-input` | as text field | as text field | ○ | |
| Select | `select.gg-input` | closed, open | its menu unfolds | ○ dropdown | |
| Toggle | `gg-switch` (+ `power`), input `role="switch"` | off, on, focus, disabled | the thumb travels on the fast spring and overshoots its stop (3 held steps without the script); the track colour steps | ○ switch, `switch.power` | `GgSwitch` |
| Checkbox / radio | `gg-check` | off, on, focus | mark appears in one step | ○ | |
| Slider | `gg-range` | rest, dragging, focus | thumb follows the pointer; no easing | ○ scale | |
| Stepper | `gg-stepper` | value, at limit | the value flashes on each change | | |
| Chip | `gg-chip` | rest, removing | removed in one step | | |
| Drop zone | `gg-dropzone` (+ `over`) | rest, drag-over | dashed outline turns toxic in one step | ● `.dropzone` | |

## Navigation

| Component | Class | States | Motion | GTK | QML |
| --- | --- | --- | --- | --- | --- |
| Bar | `gg-bar` | | none; its contents animate | | reference: nixos_conf `Bar.qml` |
| Workspace cells | `gg-cells-ws` | empty, occupied, active | the active cell is gold; changes in one step | | |
| Clock | `gg-clock` | | changes on the minute, no animation | | |
| Tabs | `gg-tabs` / `gg-tab` | rest, hover, selected, focus | shared element: one gold bar travels between tabs on the fast spring (`data-gg-indicator`); the new page appears in place | ● `.tabs`, `button.tab` | |
| Sidebar | `gg-nav` | rest, hover, current | a 2 px gold rail steps in on the current item | | |
| Breadcrumbs | `gg-crumbs` | | none | | |
| Pagination | `gg-pager` | rest, hover, current, focus | colour steps (press) | | |
| Steps | `gg-steps` | done, now, to do | the current cell breathes | | |
| Menu | `gg-menu` | closed, open, item active | unfolds from its top edge (160 ms), vanishes (120 ms) | ○ popover | |
| Launcher | `gg-launcher` | empty, results, item active | assembles from cells; results appear | | |
| Key cap | `gg-kbd` | | none | | |

## Containers

| Component | Class | States | Motion | GTK | QML |
| --- | --- | --- | --- | --- | --- |
| Panel | `gg-panel` (+ `lit` / `selected`) with `gg-head`, `gg-body`, `gg-foot` | rest, lit, selected | assembles, or grows from its own edge | ● `.panel`, `.head`, `.page`, `.foot` | `GgPanel` |
| Card | `gg-card` (+ `interactive`) | rest, hover, pressed, focus | interactive: hops 2 px and lights its frame; sinks 2 px on press | | `GgPanel` |
| Row | `gg-row` (+ `selected`) | rest, hover, selected | frame steps (press); lists appear 30 ms apart; reordering travels (`ggReorder`) | ● `.row`, `.row.me` | |
| Group heading | `gg-group` | | appears with its list | ● `.group` | `GgLabel` |
| Window frame | `gg-window` (+ `focused`) | focused, unfocused | assembles on open, disassembles on close (280 / 220 ms) | reference: `kit/desktop/niri.kdl` | |
| Dialog | `gg-scrim` + `gg-dialog` | closed, open | container transform from the control that opened it (expressive spring), or cell assembly; the scrim (a 2 px dither, never a blur) appears in one step | | |
| Drawer | `gg-drawer` | closed, open | appears in place at the right edge; its rows follow | | |
| Accordion | `details.gg-accordion` | closed, open | the marker cell turns gold (toggle); content appears | | |
| Tooltip | `gg-tooltip[data-tip]` | hidden, shown | appears in 2 steps | ○ tooltip | |
| Divider | `gg-divider` (+ `dashed`) | | none | | |

## Feedback

| Component | Class | States | Motion | GTK | QML |
| --- | --- | --- | --- | --- | --- |
| Toast | `gg-toast` in `gg-toasts`; `ggToast()` | entering, shown, leaving | appears in place, stays 4 s, vanishes | ● `.toast` (footer line) | |
| Banner | `gg-banner` + `good` / `warn` / `bad` | | wipes in place when it appears | | |
| Progress cells | `gg-cells` with `full` / `done` / `failed` | running, done, failed | cells fill one at a time (toggle); all turn toxic when done | ● `.cell` | `GgCells` |
| Spinner | `gg-spinner` | | 8-cell chase at 12 frames a second | ● `.spark` | |
| Skeleton | `gg-skeleton` | | one gold cell scans across, 12 steps a second | | |
| Status cell | `gg-dot` + `on` / `focal` / `alert` | unlit, lit | lit cells breathe between two levels (alert faster) | ● `.dot` | |
| Pill | `gg-pill` (+ `ghost`) | | none | ● `.pill` | |
| Badge | `gg-badge` (+ `quiet`) | | flashes when the count changes | ● `.count` | |
| On-screen display | `gg-osd` | | appears; cells follow the value in whole cells | | |
| Empty state | `gg-empty` | | appears in place | ● `.message` | |

## Data

| Component | Class | States | Motion | GTK | QML |
| --- | --- | --- | --- | --- | --- |
| Stat tile | `gg-stat` | | the value rides a spring to its new number (`ggTicker`), or counts up in 10 held steps, then flashes | | `GgPanel` + `GgValue` |
| Bar chart | `gg-bars` | | columns grow from the baseline in 8 steps, 30 ms apart | | |
| Meter | `gg-meter` | | columns change in whole steps | | `GgCells { rising: true }` |
| Table | `gg-table` | | rows appear on first load | | |
| Calendar | `gg-calendar` | today, other month | none | | reference: nixos_conf `Widgets.qml` |
| Timeline | `gg-timeline` | done, now, to do | the current cell breathes | | |
| Avatar | `gg-avatar` | | none | | |
| Terminal block | `gg-term`, `gg-cursor` | | text types at 10 characters a second; cursor blinks at 1 Hz | | |

## Desktop pieces

| Component | Class | Motion | Reference implementation |
| --- | --- | --- | --- |
| Lock screen clock | `gg-bigclock` | none | nixos_conf `noctalia/config.toml` |
| Login box | `gg-login` | pins turn gold one per key; shake on a wrong password | |
| Notification | `gg-toast` | appears in place at the screen edge | |
| Tray icon | 3×3 lattice on a 16×16 grid | cells change in one step | pixelscale `src/icons.rs` |
| Cursor | 16×16 art pixels | busy cursor is the 8-cell chase | `kit/cursor` |
| Wallpaper | a seeded world, `NoitaWorld.draw` at cell 3 or 4 | 12 frames a second; still under reduced motion | `core/noitaworld.js` |

## Foundations

| Thing | Where |
| --- | --- |
| Colour, type and size tokens | `tokens.json`, generated into every `kit/*/tokens*` file |
| World biomes and liquids | `tokens.json` `world`, generated into `core/noitaworld/src/tokens.rs` (the engine; the web gets it through `core/noitaworld.js`) |
| Type roles | `gg-display`, `gg-label`, `gg-value`, `gg-name`, `gg-hint` |
| Icons | 36 one-bit 7×7 icons in `kit/icons/icons.json`; `tools/icons.py` exports SVG |
| Heading marker | `gg-heading`: a gold square before the title |
