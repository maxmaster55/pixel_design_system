# Glowgrid

**One Noita-based pixel language, over worlds grown from a seed.** Glowgrid is a design system for
screen interfaces: apps, dashboards, chat, bars and desktops. The chrome is always the same: dark
HUD panels in flat 2 px grey pixel frames, warm-white pixel type, gold as the one hot accent. The
colour comes from behind it: a living pixel world (falling sand, liquids, props, particles) that a
seed generates, the way a new run does.

![A seeded world header: seed alchemy, the Cloudreach Isles biome, behind a HUD panel with the seed controls](docs/images/world.png)

There are no themes. Type a seed and you get a world; the same seed always gives the same one.

## Start here

| File | What it is |
| --- | --- |
| [`AGENTS.md`](AGENTS.md) | **Hand this to an agent.** The look in a few lines, which file to copy for each platform, and how to check the result. |
| [`RULES.md`](RULES.md) | The design rules: tokens, type, shape, focus, the world layer and its twelve biomes. |
| [`COMPONENTS.md`](COMPONENTS.md) | Every component: purpose, states, motion, and which platforms have it. |
| [`MOTION.md`](MOTION.md) | Springs on the pixel grid, stepped effects, appearing in place. |
| [`kit/web/demo.html`](kit/web/demo.html) | The live catalogue, opening on a seeded world. Open it in a browser; every animation has a replay button. |

## The language

![Foundations: the palette, the type scale and the frame and focus rules](docs/images/foundations.png)

- **Chrome:** void, wall, panel and slot greys; a 2 px `frame` around everything; `text` warm white.
- **Gold** is the only hot accent. **Materials** (health, mana, flight, fire, water, toxic, blood,
  polymorph) mark bars, states and small markers.
- **Focus** turns the frame itself white-gold. Never a second outline, never purple.
- **Type:** Ark Pixel for every word (12 cut at 12 and 24 px, 10 cut at 20, 40 and 60 px), VT323 for numbers
  and code, Silkscreen for tiny labels at 8 and 16 px. One weight: bold is a 1 px shadow. Ligatures off.
- **Shape:** radius 0, no offset shadows, no blur, no gradients.
- **Motion:** held steps on the 2 px grid. Things appear in place; hover hops 2 px, press sinks 2 px.

## HUD and chat components

![HUD: health, mana and flight bars, gold counters, inventory slots with rarity bands, a wand card, an item tooltip and the message log](docs/images/hud.png)

![A Hermes-style chat: session rows, a tool call card and the focused composer with its white-gold frame](docs/images/chat.png)

![Buttons: primary, default, ghost, danger, disabled and busy; icon buttons; a segmented control](docs/images/actions.png)

About 70 components in all, from buttons and toggles to slots, wand cards and session rows. The
[Hermes](kit/hermes/) skin and dashboard theme use the same language.

## Seeded worlds

```html
<canvas id="world" style="width:100%;height:320px"></canvas>
<script src="core/noitaworld.js"></script>
<script>
  const w = NoitaWorld.draw(document.getElementById("world"), { seed: "max-l5", cell: 3 });
  caption.textContent = `seed ${w.seed} · ${w.biome}`;   // always show the seed
</script>
```

`seed` is a number or any string. Leave out `biome` and the seed picks one of twelve; pass a key
(`mines`, `frost`, `fungal`, `jungle`, `magma`, `vault`, `dunes`, `isles`, `maw`, `prism`,
`sanctum`, `coal`) to force it. Under reduced motion it draws one still frame.

Every world is alive: a falling-sand simulation runs each frame, so sand piles and slides, water and
lava flow and level, lava turns water to steam and rubble, fire spreads through vines and oil, and
smoke rises. Sources keep it moving forever without flooding. The same engine runs the
[living desktop wallpaper](kit/desktop/README.md#living-wallpaper).

![Six seconds of seed alchemy (Cloudreach Isles): water falls off the islands, petals drift](docs/images/live-alchemy.gif)

More loops: [seed ember (Magma Cradle)](docs/images/live-ember.gif), [seed hourglass (Rustvein Mines)](docs/images/live-hourglass.gif).
Rendered with `noitaworld png --sequence 90 --cell 3 --seed alchemy 960x540 f.png` and `ffmpeg -framerate 15 -i f-%03d.png ...`.

![The twelve biomes](docs/images/biomes.png)

## Quick start (web)

```html
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Silkscreen&family=VT323&display=swap">
<link rel="stylesheet" href="kit/web/tokens.css">   <!-- also loads Ark Pixel from fonts/ArkPixel/ -->
<link rel="stylesheet" href="kit/web/glowgrid-ui.css">
<script src="kit/web/icons.js"></script>
<script src="kit/web/glowgrid-ui.js"></script>

<body class="gg">
  <div class="gg-panel">
    <div class="gg-head"><span class="gg-name">Inventory</span></div>
    <div class="gg-body">
      <div class="gg-gauge health" style="--v:72%"><i></i><span class="gg-value">72</span></div>
      <div class="gg-slots"><button class="gg-slot selected" data-rarity="rare"><i data-gg-icon="flame"></i></button></div>
      <button class="gg-btn primary">Equip</button>
    </div>
  </div>
</body>
```

## What's in here

| Path | What it is |
| --- | --- |
| [`tokens.json`](tokens.json) | The one source of truth: the UI palette, spacing, type, motion, the terminal palette, and the world's biomes and liquids. |
| [`core/noitaworld/`](core/noitaworld/) | The world engine (Rust): generation and the falling-sand simulation, for every target. |
| [`core/noitaworld.js`](core/noitaworld.js) | The engine for the web: its wasm build and a thin loader (`tools/build_world_js.py`). No dependencies. |
| [`kit/`](kit/) | Ready-made files: web CSS and JS, the Hermes skin, generated tokens for GTK 4, Qt Quick, Rust, kitty, the Linux console and Noctalia, 36 pixel icons, and the platform kits (GTK, QML components, niri and fuzzel, VS Code, Neovim, cursors), all in the one Noita look. [`tools/noitaworld-cli`](tools/noitaworld-cli) renders a seeded world as a desktop wallpaper and [`kit/desktop/noitaworld-wallpaper`](kit/desktop/noitaworld-wallpaper) runs it live (see [`kit/desktop`](kit/desktop/README.md)). |
| [`tools/build_tokens.py`](tools/build_tokens.py) | Regenerates every token file and the generator's biome table from `tokens.json`. `--check` fails if anything is stale. |
| [`tools/check.py`](tools/check.py) | Checks files against the rules: corners, offset shadows, blur, purple focus, gradients, off-palette colours, fonts, ligatures, motion. |
| [`tools/build_single.py`](tools/build_single.py) | One self-contained HTML catalogue in `dist/`. |
| [`tools/icons.py`](tools/icons.py) | Lists the icons and exports them as SVG. |
| [`fonts/`](fonts/) | Ark Pixel 10 and 12 (.otf and web .woff2 subsets), Silkscreen and VT323 (.ttf), with their OFL licenses. |
| [`skills/glowgrid/SKILL.md`](skills/glowgrid/SKILL.md) | The rules packaged as a Claude skill. Copy the folder into a project's `.claude/skills/`. |

```sh
python3 tools/check.py path/to/your/ui      # did I apply it correctly?
python3 tools/build_tokens.py               # after editing tokens.json
python3 tools/build_single.py               # one self-contained catalogue
```

## In a real app

[Pixelscale](https://github.com/maxmaster55/pixelscale), a Tailscale panel in GTK 4, uses the GTK
stylesheet from the kit (that stylesheet is being moved to the Noita look).

## Licenses

The fonts (Ark Pixel from github.com/TakWolf/ark-pixel-font, Silkscreen and VT323 from Google Fonts) are under
the SIL Open Font License 1.1 (`OFL.txt` in each folder): free
to use, embed and bundle, not to sell on their own. Everything else is original work in this
repository. Glowgrid captures the feel of Noita; it uses none of its sprites, fonts or UI assets.
