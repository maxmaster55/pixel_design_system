#!/usr/bin/env python3
"""Check files against the Glowgrid rules. Run it on whatever you just themed.

    python3 tools/check.py PATH [PATH ...]      files or folders (css, scss, html, qml, js, ts, rs, kdl, conf, ini, toml, svg)
    python3 tools/check.py --json PATH          machine-readable findings
    python3 tools/check.py --list-colors        print every colour the palette allows

Exit status: 0 clean, 1 at least one error, 2 bad usage. Warnings do not fail the run.

Rules
  radius         error    a corner radius other than 0
  offset-shadow  error    a box-shadow or text-shadow moved off its element (an offset drop shadow); inset lines are fine,
                          and so is the pixel bold, `text-shadow: 1px 0 0 currentColor`
  soft-shadow    error    a blurred shadow (frames and lines are spread-only: blur 0)
  blur           error    filter/backdrop-filter blur
  purple-focus   error    a purple colour on a focus or selection rule (focus is white-gold, `focus` token)
  gradient       warning  a CSS gradient (shade with dithers and stepped bands; hard-stop repeats are fine, silence with the marker)
  color          error    a hex colour that is not in tokens.json (the message names the nearest token)
  font           warning  a font family other than Ark Pixel 10, Ark Pixel 12, VT323 and Silkscreen (and generic fallbacks)
  ark-size       error    Ark Pixel text with a literal px size off its grid: 12/24 for Ark Pixel 12, 20/40/60 for Ark Pixel 10
  ark-weight     error    Ark Pixel text with font-weight 600/700/bold: it has one weight, bold is the pixel-bold shadow
  ligatures      warning  a text root (html, body, :root, .gg, #root, window, *) sets a font but the file never turns ligatures off
  easing         warning  a transition over 300 ms, a one-shot animation over 1600 ms, or a transition eased without steps()
A line containing `glowgrid-allow` is skipped. Standard library only.
"""
import colorsys
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXTS = {".css", ".scss", ".html", ".htm", ".qml", ".js", ".ts", ".tsx", ".jsx", ".rs", ".lua", ".kdl", ".conf", ".ini", ".toml", ".svg", ".vue", ".svelte"}
STYLE_EXTS = {".css", ".scss", ".html", ".htm", ".vue", ".svelte"}
FONTS = {"ark pixel 10", "ark pixel 12", "fusion pixel 8", "silkscreen", "vt323", "monospace", "ui-monospace", "inherit", "initial", "unset"}
# Ark Pixel cut -> the font sizes (px) that are whole multiples of its grid; --font-* names are the tokens.css variables
ARK_SIZES = {"ark pixel 12": (12, 24), "ark pixel 10": (20, 40, 60)}
ARK_VARS = {"var(--font-chrome)": "ark pixel 12", "fusion pixel 8", "var(--font-pixel)": "ark pixel 10"}
PIXEL_BOLD = "1px 0 0 currentcolor"
TEXT_ROOT = re.compile(r"(^|[\s,>])(html|body|:root|\.gg|#root|window|\*)(?=$|[\s,.:#\[{>])")


def palette():
    """hex (lower case, 6 digits) -> token name, for every colour in tokens.json."""
    t = json.loads((ROOT / "tokens.json").read_text())
    out = {}

    def walk(node, path):
        if isinstance(node, dict):
            if isinstance(node.get("value"), str) and re.fullmatch(r"#[0-9a-fA-F]{6}", node["value"]):
                out.setdefault(node["value"].lower(), path)
            for k, v in node.items():
                walk(v, f"{path}.{k}" if path else k)
        elif isinstance(node, list):
            for i, v in enumerate(node):
                walk(v, f"{path}[{i}]")
        elif isinstance(node, str) and re.fullmatch(r"#[0-9a-fA-F]{6}", node):
            out.setdefault(node.lower(), path)

    walk(t, "")
    return out


def norm(hex_color):
    h = hex_color.lower()
    if len(h) in (4, 5):
        h = "#" + "".join(c * 2 for c in h[1:4])
    return h[:7]


def nearest(hex_color, pal):
    r, g, b = (int(hex_color[i:i + 2], 16) for i in (1, 3, 5))
    best = min(pal, key=lambda p: (int(p[1:3], 16) - r) ** 2 + (int(p[3:5], 16) - g) ** 2 + (int(p[5:7], 16) - b) ** 2)
    return best, pal[best]


def is_purple(hex_color):
    r, g, b = (int(hex_color[i:i + 2], 16) / 255 for i in (1, 3, 5))
    h, s, v = colorsys.rgb_to_hsv(r, g, b)
    return 0.68 <= h <= 0.9 and s > 0.25 and v > 0.25


RE_RADIUS = re.compile(r"(border(?:-[a-z]+){0,2}-radius|geometry-corner-radius|(?<![a-zA-Z_])radius(?:[A-Z][a-zA-Z]*)?)\s*[:=]?\s*([^;{}\n]*)")
RE_SHADOW = re.compile(r"(box-shadow|text-shadow|-gtk-icon-shadow)\s*:\s*([^;{}]*)")
RE_HEX = re.compile(r"#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3})(?![0-9a-zA-Z_-])")
RE_FONT = re.compile(r"font-family\s*:\s*([^;{}]*)")
RE_FONT_SIZE = re.compile(r"font-size\s*:\s*(\d*\.?\d+)px")
RE_BOLD = re.compile(r"font-weight\s*:\s*(600|700|bold)\b")
RE_TIME = re.compile(r"(transition|animation)(?:-duration)?\s*:\s*([^;{}]*)")
RE_MS = re.compile(r"(\d*\.?\d+)(ms|s)\b")
RE_SELECTOR = re.compile(r"([^{};]*)\{")
COLOR_WORD = re.compile(r"^(#[0-9a-fA-F]+|(rgba?|hsla?|color-mix)\(.*\)|var\(--(color|gg)[^)]*\)|@[\w-]+|transparent|currentcolor|black|white|[a-z]+)$", re.I)


def shadow_parts(value):
    """Each comma-separated shadow as (inset, [offset-x, offset-y, blur, spread] tokens), colours dropped."""
    for part in re.split(r",(?![^(]*\))", value):
        toks = re.findall(r"[\w#.%-]+\([^()]*(?:\([^()]*\)[^()]*)*\)|[^\s]+", part.strip())
        inset = "inset" in toks
        lengths = [t for t in toks if t != "inset" and not COLOR_WORD.match(t)]
        yield part.strip(), inset, lengths


def nonzero(tok):
    """A length token that is not plainly zero; variables and calc() count as non-zero (they cannot be resolved here)."""
    m = re.fullmatch(r"-?(\d*\.?\d+)(px|em|rem|pt|%)?", tok)
    return float(m.group(1)) != 0 if m else True


def check_text(path, text, pal):
    findings = []

    def add(line, rule, level, msg):
        findings.append({"file": str(path), "line": line, "rule": rule, "level": level, "message": msg})

    is_code = path.suffix in {".rs", ".js", ".ts", ".tsx", ".jsx", ".qml", ".lua"}
    turns_ligatures_off = re.search(r"font-variant-ligatures\s*:\s*none|[\"']liga[\"']\s*(0|off)|disable_ligatures", text) is not None
    selector = ""
    for n, line in enumerate(text.splitlines(), 1):
        for m in RE_SELECTOR.finditer(line):
            selector = m.group(1).strip()
        if "glowgrid-allow" in line:
            continue
        s = line.strip()

        m = RE_RADIUS.search(line)
        if m and not s.startswith(("//", "#", "*", "/*")):
            val = m.group(2).split("/*")[0].split("//")[0].strip()
            nums = re.findall(r"-?\d*\.?\d+", val)
            # only a literal non-zero number counts; expressions and variables are left alone
            if nums and re.fullmatch(r"[\d.\spxemr%-]+", val) and any(float(x) != 0 for x in nums):
                add(n, "radius", "error", f"corner radius '{val}'. Glowgrid corners are square: use 0.")

        for m in RE_SHADOW.finditer(line):
            if m.group(2).strip().lower().replace("!important", "").strip() in ("none", "", PIXEL_BOLD) or "var(--" in m.group(2) and not re.search(r"\d|calc", m.group(2)):
                continue
            for part, inset, lens in shadow_parts(m.group(2)):
                if len(lens) < 2:
                    continue
                if not inset and (nonzero(lens[0]) or nonzero(lens[1])):
                    add(n, "offset-shadow", "error", f"shadow '{part}' is an offset drop shadow. Use a flat 2px frame (border, or a zero-offset spread) instead.")
                elif len(lens) >= 3 and nonzero(lens[2]):
                    add(n, "soft-shadow", "error", f"shadow '{part}' is blurred. Frames and lines are hard: blur 0.")

        if re.search(r"(?:backdrop-)?filter\s*:\s*[^;]*blur\(", line):
            add(n, "blur", "error", "blur filter. Glowgrid surfaces are solid.")
        if re.search(r"(?<!repeating-)(linear|radial|conic)-gradient\(", line):
            add(n, "gradient", "warning", "gradient. Shade with a dither or stepped bands, or a flat token colour.")

        focus_ctx = re.search(r"focus|selected|selection|:checked", line, re.I) or re.search(r"focus|selected", selector, re.I)
        if focus_ctx and "polymorph" in line:
            add(n, "purple-focus", "error", "polymorph on a focus or selection rule. Focus is the white-gold `focus` token, never purple.")

        for m in RE_HEX.finditer(line):
            raw = m.group(0)
            # in code, '#' also starts attributes, ids and comments: only quoted values count
            if is_code and not re.search(r"[\"'`]" + re.escape(raw), line):
                continue
            h = norm(raw)
            if focus_ctx and is_purple(h):
                add(n, "purple-focus", "error", f"{raw} is purple on a focus or selection rule. Focus is white-gold ({nearest('#f3e9c6', pal)[0]}).")
            if h not in pal:
                near, name = nearest(h, pal)
                add(n, "color", "error", f"{raw} is not in the palette. Nearest: {near} ({name}).")

        m = RE_FONT.search(line)
        if m and "var(" not in m.group(1):
            for fam in m.group(1).split(","):
                f = fam.replace("!important", "").strip().strip("\"'").lower()
                if f and f not in FONTS:
                    add(n, "font", "warning", f"font '{fam.strip()}'. The faces are Ark Pixel 10 and 12 (words), VT323 (numbers, code) and Silkscreen (tiny labels).")
        # Ark Pixel text, judged only where the family and the size or weight share a line
        first = m.group(1).split(",")[0].replace("!important", "").strip() if m else ""
        ark = ARK_VARS.get(first, first.strip("\"'").lower())
        if ark in ARK_SIZES:
            for size in RE_FONT_SIZE.findall(line):
                if float(size) not in ARK_SIZES[ark]:
                    add(n, "ark-size", "error", f"{size}px on {ark.title()}. It is only crisp at {'/'.join(map(str, ARK_SIZES[ark]))} px.")
            if RE_BOLD.search(line):
                add(n, "ark-weight", "error", "bold weight on Ark Pixel. It has one weight: use text-shadow: 1px 0 0 currentColor.")
        if m and path.suffix in STYLE_EXTS and not turns_ligatures_off and TEXT_ROOT.search(selector):
            add(n, "ligatures", "warning", f"'{selector}' sets a font but this file never sets font-variant-ligatures: none (pixel faces can join \"fi\" into one glyph).")

        for m in RE_TIME.finditer(line):
            val = m.group(2)
            if "var(" in val or "infinite" in val:
                continue
            times = [float(a) * (1000 if u == "s" else 1) for a, u in RE_MS.findall(val)]
            limit = 300 if m.group(1) == "transition" else 1600
            if times and max(times) > limit:
                add(n, "easing", "warning", f"{m.group(1)} of {int(max(times))} ms. State changes are 80-300 ms; reveals at most 1600 ms.")
            elif times and m.group(1) == "transition" and "steps(" not in val and re.search(r"\b(ease|ease-in|ease-out|ease-in-out|cubic-bezier)\b", val):
                add(n, "easing", "warning", "eased transition. Use steps(n) so it moves in held frames.")
    return findings


def files(paths):
    for p in paths:
        p = Path(p)
        if p.is_dir():
            for f in sorted(p.rglob("*")):
                if not (f.is_file() and f.suffix in EXTS) or any(part in {".git", "node_modules", "target", "dist", "build"} for part in f.parts):
                    continue
                yield f
        elif p.is_file():
            yield p
        else:
            print(f"check.py: no such file or folder: {p}", file=sys.stderr)
            sys.exit(2)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    pal = palette()
    if "--list-colors" in sys.argv:
        for h, name in sorted(pal.items(), key=lambda kv: kv[1]):
            print(f"{h}  {name}")
        return 0
    if not args:
        print(__doc__)
        return 2
    found, count = [], 0
    for f in files(args):
        count += 1
        try:
            found += check_text(f, f.read_text(errors="replace"), pal)
        except OSError as e:
            print(f"check.py: {f}: {e}", file=sys.stderr)
    errors = sum(1 for x in found if x["level"] == "error")
    if "--json" in sys.argv:
        print(json.dumps({"files": count, "errors": errors, "warnings": len(found) - errors, "findings": found}, indent=2))
    else:
        for x in found:
            print(f"{x['file']}:{x['line']}: {x['level']} [{x['rule']}] {x['message']}")
        print(f"{count} files checked: {errors} errors, {len(found) - errors} warnings")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
