#!/usr/bin/env python3
"""Inline the web kit into one self-contained HTML file, for sharing or hosting.

    python3 tools/build_single.py [OUT]     default OUT: dist/glowgrid-components.html

Takes kit/web/demo.html and replaces its local <link> and <script src> with the files' contents.
"""
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WEB = ROOT / "kit/web"


def inline_css(href, out):
    """The stylesheet's text, with its relative url(...) paths (the @font-face files) rewritten to work from `out`."""
    def rebase(m):
        target = (WEB / m.group(2)).resolve()
        return f'url({m.group(1)}{os.path.relpath(target, out.parent.resolve())}{m.group(1)})'
    return re.sub(r'url\((["\']?)(?!data:|https?:|#)([^"\')]+)\1\)', rebase, (WEB / href).read_text())


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "dist/glowgrid-components.html"
    html = (WEB / "demo.html").read_text()
    html = re.sub(r'<link rel="stylesheet" href="(?!https?:)([^"]+)">', lambda m: "<style>\n" + inline_css(m.group(1), out) + "</style>", html)
    html = re.sub(r'<script src="(?!https?:)([^"]+)"></script>', lambda m: "<script>\n" + (WEB / m.group(1)).read_text().replace("</script", "<\\/script") + "</script>", html)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(html)
    print(f"wrote {out} ({len(html) // 1024} KB)")


if __name__ == "__main__":
    main()
