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
    if f == "index.html":   # one cat alone, just before round 100 (Dart: 79), to try (his request, 28 Dec); "My Game" brings back the game that was saved before
        solo = [l.split() for l in open(os.path.join(os.path.dirname(__file__), "solo_saves.txt"))]   # made with: plan Mage save=100
        bar = "".join(f'<button data-save="{t}">{k} {r}</button>' for k, r, t in solo) + '<button data-save="">My Game</button>'
        s = s.replace("</main>", f"""<nav>{bar}</nav></main>
<style>nav{{grid-area:20/2/21/33;display:flex;gap:calc(var(--u)*.3);align-items:center}}nav button{{flex:1;height:calc(var(--h)/20*.86);padding:0;border:0;border-radius:calc(var(--u)*.25);background:#82916E;color:#fff;font:700 calc(var(--u)*.55)/1 inherit;font-family:inherit;font-weight:700;font-size:calc(var(--u)*.55);touch-action:manipulation}}nav button:last-child{{background:#2C2C2A}}</style>
<script>
document.querySelectorAll("nav button").forEach(b => b.onclick = () => {{
  try {{
    const K = "eftd-v2-save", M = "eftd-v2-test-mine", on = localStorage.getItem(M);
    if (b.dataset.save) {{ if (on === null) localStorage.setItem(M, localStorage.getItem(K) || ""); localStorage.setItem(K, b.dataset.save); }}
    else if (on !== null) {{ if (on) localStorage.setItem(K, on); else localStorage.removeItem(K); localStorage.removeItem(M); }}
  }} catch (e) {{}}
  location.href = "2/index.html";
}});
</script>""")
    if f == "2/index.html": s = s.replace('const VERSION = "dev";', f'const VERSION = "test {sys.argv[2] if len(sys.argv) > 2 else ""}";')
    open(f"{out}/{f}", "w").write(s)
