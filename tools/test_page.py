#!/usr/bin/env python3
"""Makes the owner's private test page (a Claude artifact) from web/: python3 tools/test_page.py OUT_DIR LABEL
The chooser and both games, minus the phone icons; publish OUT_DIR's files under the same paths, never to the live site."""
import os, re, shutil, sys
out = sys.argv[1]; shutil.rmtree(out, ignore_errors=True)
shutil.copytree("web", out, ignore=shutil.ignore_patterns("icons", "manifest.json", "*.txt"))
for f in ("index.html", "1/index.html", "2/index.html"):
    s = open(f"{out}/{f}").read()
    s = re.sub(r'<link rel="(manifest|apple-touch-icon)"[^>]*>\n', "", s).replace(", viewport-fit=cover", "")
    if f == "index.html": s = s.replace("<title>Erin's First Tower Defence</title>", "<title>EFTD test build</title>\n<meta name=\"claude:search\" content=\"Two cat tower defence games in the style of Bloons TD, played on a grid map: a first screen to choose game 1 or 2, then place cats along a track to pop bloons, upgrade them and keep your lives. A playable test build.\">")
    if f == "2/index.html": s = s.replace('const VERSION = "dev";', f'const VERSION = "test {sys.argv[2] if len(sys.argv) > 2 else ""}";')
    open(f"{out}/{f}", "w").write(s)
