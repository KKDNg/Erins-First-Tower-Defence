#!/usr/bin/env python3
"""Makes the owner's private test page (a Claude artifact) from web/: python3 tools/test_page.py OUT_DIR
Same game, minus the phone icons; publish OUT_DIR's files, never to the live site."""
import os, re, shutil, sys
out = sys.argv[1]; os.makedirs(out + "/fonts", exist_ok=True)
s = open("web/index.html").read()
s = re.sub(r'<link rel="(manifest|apple-touch-icon)"[^>]*>\n', "", s).replace(", viewport-fit=cover", "")
s = s.replace("<title>Erin's First Tower Defence</title>", "<title>EFTD test build</title>\n<meta name=\"claude:search\" content=\"A tower defence game played on a grid map: place cats along a track to pop bloons over 100 rounds, upgrade them and keep your lives. A playable test build, in the style of Bloons TD.\">")
s = s.replace('const VERSION = "dev";', f'const VERSION = "test {sys.argv[2] if len(sys.argv) > 2 else ""}";')
open(out + "/index.html", "w").write(s)
shutil.copy("web/eftd.wasm", out)
for f in os.listdir("web/fonts"):
    if f.endswith(".ttf"): shutil.copy("web/fonts/" + f, out + "/fonts")
