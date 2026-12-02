# Glowgrid for VS Code

The colour theme and the look and feel around it, in the
[Glowgrid](https://github.com/maxmaster55/pixal_design_system) pixel style.

## What it does

1. **Colour theme**: Glowgrid, the one Noita pixel palette: void ground, warm-white text, gold keywords,
   material colours (toxic green numbers, water-blue functions, polymorph-pink types) for the rest. Focus is
   the white-gold frame. It becomes the default theme when the extension is installed; change it with
   `Ctrl+K Ctrl+T`.
2. **Defaults** for things a theme cannot set: a block cursor that blinks instead of fading, no smooth
   scrolling or smooth caret, square selections, no ligatures, and VT323 in the integrated terminal. These
   are defaults only; anything you set yourself wins.
3. **UI style** (`ui.css`): square corners everywhere, a flat 2px black edge line on menus and popups
   (never a drop shadow), Ark Pixel 12 for the interface, Silkscreen section titles, VT323 in the status
   bar, and stepped hover changes.

## Applying the UI style

VS Code gives extensions no supported way to restyle its window, so the style is added to
VS Code's own stylesheet. There are two ways.

**Ordinary installations** (a .deb, .rpm, tarball or Windows/macOS install you can write to):
run **Glowgrid: Apply UI Style** from the command palette, then restart. Run
**Glowgrid: Remove UI Style** to undo it. A VS Code update removes the style; the extension
offers to put it back.

**Read-only installations** (NixOS, Snap): the command cannot write there and says so. On
NixOS, append `ui.css` when the package is built:

```nix
pkgs.vscode.overrideAttrs (old: {
  nativeBuildInputs = (old.nativeBuildInputs or [ ]) ++ [ pkgs.jq pkgs.openssl ];
  postFixup = (old.postFixup or "") + ''
    app=$out/lib/vscode/resources/app
    css=$app/out/vs/workbench/workbench.desktop.main.css
    { echo '/* glowgrid-ui:start */'; sed -e 's#/\*@[a-z]*\*/##g' ${./ui.css}; echo '/* glowgrid-ui:end */'; } >> "$css"
    sum=$(openssl dgst -sha256 -binary "$css" | base64 | tr -d '=')
    jq --arg s "$sum" '.checksums["vs/workbench/workbench.desktop.main.css"] = $s' "$app/product.json" > p.json && mv p.json "$app/product.json"
  '';
})
```

The last two lines update the checksum VS Code keeps for that file, so it does not warn
that the installation is corrupt.

## Settings

Each part of the UI style can be switched off (ordinary installations; re-apply after changing):

| Setting | Default | Controls |
| --- | --- | --- |
| `glowgrid.ui.squareCorners` | on | Square corners |
| `glowgrid.ui.edgeLines` | on | The 2px black edge line on floating things |
| `glowgrid.ui.interfaceFont` | on | Ark Pixel 12 for the interface |
| `glowgrid.ui.pixelLabels` | on | Silkscreen titles, VT323 status bar and badges |
| `glowgrid.ui.steppedMotion` | on | Hover and selection change in two steps |

To change the style itself, edit `ui.css`: each block sits between `/*@name*/` and `/*@end*/`.

## Fonts

Install Ark Pixel 12 (`fonts/ArkPixel/ArkPixel12-Regular.otf`; it is not on Google Fonts), Silkscreen and VT323
(both free, on Google Fonts and in the design system's `fonts/` folder). Without them VS Code falls back to its usual fonts.

## Regenerating the themes

`python3 generate.py` rewrites `themes/glowgrid-color-theme.json` from the palette in `tokens.json` and checks
contrast; `python3 generate.py --check` only checks.
