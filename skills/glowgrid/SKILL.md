---
name: glowgrid-pixel-design
description: Use when designing or theming an interface, scene, wallpaper or lock screen in the Glowgrid style - one Noita-based pixel language (dark HUD panels in flat grey pixel frames, warm-white pixel type, gold accent, white-gold focus) over colourful worlds generated from a seed.
---

> Copied from RULES.md in the pixel_design_system repo. The world generator, tokens, kits and fonts live
> in that repo (core/noitaworld.js, tokens.json, kit/, fonts/).

> **Theming an interface (app, web page, desktop)?** Read `AGENTS.md` in the repo first: it says which
> kit file to copy for each platform and how to check the result with `tools/check.py`.

# Glowgrid design rules

Glowgrid is one pixel design language, based on the feel of Noita. It has two layers:

- **The UI chrome** never changes: near-black HUD panels in flat 2 px grey pixel frames, warm-white
  pixel text, gold as the one hot accent, and material colours (health, mana, flight, fire, water,
  toxic, blood, polymorph) only on bars, states and small markers.
- **The world** behind it is colourful and generated from a seed, the way a Noita run is: one of
  twelve biomes, with terrain, liquids, falling sand, props, particles and stepped light. The seed,
  not a theme name, decides what it looks like. Same seed, same world.

There are no themes, no theme switching and no paper or print layouts. Everything is pixel.

## 1. Principles

1. **One language.** Components, type, spacing, frames, focus and the gold accent are the same
   everywhere. Only the world changes, and only through its seed.
2. **Dark neutral chrome over a colourful world.** Colour belongs to the world and to states. Chrome
   is void, wall, panel and slot with grey frames.
3. **Gold is the one hot accent.** Primary actions, the selected tab, the gold counter, the active
   marker. If many things are gold, none of them is.
4. **Materials mean states.** Health red for errors and danger, mana blue for links and info, flight
   yellow for warnings, toxic green for success and online. Never as big fills.
5. **Every edge is a pixel step.** Radius 0. No blur, no gradients (dithers and stepped bands only),
   no offset drop shadows: a flat frame reads better.
6. **Every word is pixel type.** Ark Pixel for words (the 12 cut for UI chrome, the 10 cut for reading
   text), VT323 for numbers and code, Silkscreen for tiny labels. Ligatures always off. Ark Pixel has one
   weight: bold is a 1 px pixel-bold shadow, never font-weight 600/700.
7. **Focus is the frame.** The focused or selected thing's own frame turns white-gold. No second
   outline box, never purple.
8. **Things appear in place.** Motion is held steps on the 2 px grid. Nothing slides in from a side.
9. **Every world has a seed.** Record it next to the scene.
10. **Original art only.** Capture Noita's feel; never copy its sprites, logos, font files, UI assets
    or place names.

## 2. Tokens

One set, in [`tokens.json`](tokens.json) (`color`, `space`, `font`, `fontSize`, `ui`). Web names as
generated into [`kit/web/tokens.css`](kit/web/tokens.css):

| Token | Value | Role |
| --- | --- | --- |
| `--color-void` | #0B0A0E | Deepest background: the screen ground |
| `--color-wall` | #17141B | Cave wall: page backgrounds, raised strips, panel headers |
| `--color-panel` | #0F0E12 | HUD panels, cards, menus, dialogs, toasts |
| `--color-slot` | #1D1A20 | Inventory slots, inputs, wells, hover fills |
| `--color-frame` | #5D5862 | The 2 px frame of everything at rest |
| `--color-frame-lit` | #A39EA6 | Frame on hover; unlit icons |
| `--color-text` | #E9E5DC | Warm-white text |
| `--color-text-dim` | #8F8A84 | Secondary text, placeholders |
| `--color-focus` | #F3E9C6 | Focus and selection: the frame turns white-gold |
| `--color-earth-1..4` | #241B17 #3A2C25 #5A4436 #7D6048 | Earth ramp: empty bar parts, selection fill, dividers |
| `--color-moss` | #4B6B2E | Moss on ledges; a quiet good state |
| `--color-gold` | #E8B83C | The one hot accent |
| `--color-health` | #B8352B | Health bar; errors, destructive states |
| `--color-mana` | #3F86D6 | Mana bar; links, info |
| `--color-flight` | #D9A93A | Flight bar; warnings |
| `--color-fire` | #F07A22 | Burning, hot warnings |
| `--color-water` | #2F5FA6 | Water |
| `--color-toxic` | #86C43A | Success, online, done |
| `--color-blood` | #7E1420 | The danger button fill, critical |
| `--color-polymorph` | #9A5CC6 | Rare and special markers. Never focus. |
| `--color-shadow` | #000000 | The 2 px black line outside panels. Never an offset shadow. |

Spacing: `--spacing-px` 2, `-1` 4, `-2` 8, `-3` 12, `-4` 16, `-6` 24 px. Radius: `--radius-none` 0.
Frame and edge are 2 px. HUD bar 8 px tall inside its frame; inventory slot 40 px.

## 3. Type

| Role | Face | Size | Notes |
| --- | --- | --- | --- |
| Display | Ark Pixel 10 | 60 px (`--fs-display`), or 40 px | One per screen at most |
| Title | Ark Pixel 12, pixel bold | 24 px (`--fs-title`) | Section and panel titles |
| Body, messages, inputs | Ark Pixel 10 | 20 px (`--fs-body`), line height 1.4 | Reading text |
| UI chrome: labels, buttons, tabs, names, small text | Ark Pixel 12 | 12 px (`--fs-chrome`), line height 1.5 | Names use pixel bold |
| Numbers, code, hostnames, dates | VT323 | 20 px (`--fs-num`); 40 px (`--fs-big`) for stat values and clocks | Tabular figures |
| Tiny labels | Silkscreen | 8 px (`--fs-tiny`) or 16 px | Upper case |

Only these sizes: pixel faces stay crisp at whole multiples of their grid (Ark Pixel 12 at 12 and 24 px,
Ark Pixel 10 at 20, 40 and 60 px). Ark Pixel has one weight: never set font-weight 600/700 on it, set
`font-synthesis: none` (the generated `tokens.css` does it on `:root`), and make bold with
`text-shadow: var(--pixel-bold)` (`1px 0 0 currentColor`), the one text shadow allowed. Set
`font-variant-ligatures: none` on the text root (the generated `tokens.css` does it on `:root`): pixel faces can join
"fi" into a glyph that reads as "A". Ark Pixel is not on Google Fonts: web kits load
`fonts/ArkPixel/*.woff2` with the `@font-face` rules in `tokens.css` (relative URLs), and the Google Fonts link
carries only Silkscreen and VT323:
`https://fonts.googleapis.com/css2?family=Silkscreen&family=VT323&display=swap`.

## 4. Shape and surfaces

- **Panel:** `panel` fill, a 2 px `frame` border, and a 2 px `shadow` line outside it (a zero-offset
  spread, not a drop shadow). Header strip in `wall` with a 2 px frame line under it.
- **Slot, input, button:** `slot` fill, 2 px `frame` border. Hover lifts the frame to `frame-lit`.
- **Focus and selection:** the same frame turns `focus`. Inputs and the chat composer never get a
  second outline around the frame. A selected inventory slot or session row uses the same frame.
- **Primary button:** gold fill, void text. **Danger:** blood fill, health frame. **Ghost:** no fill.
- **Disabled:** text-dim on panel with a slot-coloured frame, no hover.
- **Bars:** HUD bars (health, mana, flight) are thin: 8 px of colour in a 2 px frame over `earth-1`,
  with a VT323 readout. Progress is a row of cells or a stepped bar, never a smooth gradient.
- **Scrims:** a 2 px black checker dither over a dimmed page, never a blur.
- **Icons:** 7×7 one-bit bitmaps drawn at 2 px per cell in the text colour ([`kit/icons`](kit/icons)).

## 5. The world layer

[`core/noitaworld.js`](core/noitaworld.js) paints it, with no dependencies (the Rust engine
[`core/noitaworld`](core/noitaworld) built to wasm; the desktop wallpaper and PNG tool run the same engine natively).

```js
NoitaWorld.draw(canvas, { seed: "max-l5", biome: "fungal", cell: 3, fps: 12 });
```

- **Seed:** a number or a string (FNV-1a hashed) feeds a mulberry32 generator. Without `biome` the seed
  picks one of the twelve. `NoitaWorld.info(seed)` gives the biome name, light and materials for a
  caption. Show the seed in VT323 next to every scene.
- **Pipeline:** noise terrain smoothed by a cellular automaton (or dunes, sky isles, vault rooms,
  temple bricks), depth-shaded solids with ore veins, liquids poured and settled by simulation, sand
  pours that pile up, waterfalls and lavafalls, props (torches, crystals, mushrooms, vines, chests,
  potions, bones, pipes, banners...), stepped three-ring light halos, a scrolling wall layer, and
  particles (embers, snow, spores, fireflies, bubbles, ash...).
- **Biomes** are world data in `tokens.json` under `world.biomes` (name, ramp, wall, ore, light,
  liquids, props, materials); `tools/build_tokens.py` writes them into the generator. To add a biome,
  add an entry there and rebuild. World colours are for the art only, never for chrome.
- **Cadence:** about 12 frames a second, held, drawn with `imageSmoothingEnabled = false` and
  `image-rendering: pixelated`. Under `prefers-reduced-motion` one still frame is drawn.
- **Text over a world** sits on a panel. Over bright biomes (dunes, isles, sanctum) put a 2 px dither
  scrim under any text that is not on a panel.

| Key | Biome | Look |
| --- | --- | --- |
| mines | Rustvein Mines | brown rock, gold veins, water and oil, sand pours |
| coal | Cinder Pits | black coal, ember seams, oil and lava |
| frost | Rimeglass Depths | blue ice, snow, icicles |
| fungal | Sporebloom Hollow | purple rock, pink glow, slime, spores |
| jungle | Verdant Tangle | green soil, vines, waterfalls, fireflies |
| magma | Magma Cradle | basalt, lava, lavafalls |
| vault | Drowned Vault | teal plates, pipes, toxic sludge |
| dunes | Sunscar Dunes | open sky, gold sand, oasis |
| isles | Cloudreach Isles | sky islands, grass, flowers |
| maw | Ashen Maw | flesh rock, bone, blood |
| prism | Prism Grotto | crystals, glow water, sparks |
| sanctum | Gilded Sanctum | white stone, gold trim, candles |


## 6. Motion

The full system is in [`MOTION.md`](MOTION.md). In short: things that travel ride springs, snapped to
the 2 px grid; colour and opacity change in held steps (80 ms press, 120 ms toggle). Things appear
where they live: opacity in four steps with a 2 px hop. Menus grow from their own edge. Hover hops
2 px, press sinks 2 px, focus snaps the frame in.

## 7. Do and don't

- **Do** keep chrome dark and neutral, put colour in the world and in states, make gold the one
  accent, show the seed, set every word in a pixel face, and check work with `tools/check.py` and a
  screenshot.
- **Don't** add a theme, a paper or print layout, rounded corners, offset drop shadows, blur, smooth
  gradients, purple focus, a second focus outline, smooth fonts, ligatures, things sliding in from
  the left, or copied game assets.
