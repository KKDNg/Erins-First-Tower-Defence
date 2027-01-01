#!/usr/bin/env python3
"""Every letter size in game 2, in cells, read from what the game really draws on every screen (screens.py), every round and every cat's card.
    python3 tools/fonts.py        (size, mono or not, bold or not, then which texts on which screens)"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "screens.py")).read().rsplit("asyncio.run(main", 1)[0]; ns = {"__file__": __file__}; exec(compile(src, "screens.py", "exec"), ns)
from playwright.async_api import async_playwright
HOOK = """() => { window.REC = []; still = (place, key, x, y, w, h, draw) => draw(); const P = CanvasRenderingContext2D.prototype, f = P.fillText; P.fillText = function (s, x, y, ...r) {
  if (window.ON && this.canvas === cv) { const m = this.getTransform(); REC.push([String(s), parseFloat(this.font.match(/([\\d.]+)px/)[1]) * m.d / DPR / U, /Mono/.test(this.font), /bold|[67]00/.test(this.font)]); }
  return f.call(this, s, x, y, ...r); }; }"""
async def main():
    port = shots.serve(); seen = {}
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1155, "height": 700}, device_scale_factor=2)
        await pg.goto(f"http://127.0.0.1:{port}/2/index.html"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready"); await pg.evaluate(HOOK)
        async def look(name):
            await pg.evaluate("() => new Promise(ok => requestAnimationFrame(() => { REC.length = 0; ON = true; requestAnimationFrame(() => { ON = false; ok(); }); }))")
            for s, z, mono, bold in await pg.evaluate("REC"): seen.setdefault((round(z, 2), mono, bold), {}).setdefault(name, set()).add(s)
        for name, js, wait in ns["S"]:
            await pg.evaluate("([js, TEAM]) => { flash = null; new Function('TEAM', js)(TEAM); }", [js, ns["TEAM"]]); await pg.wait_for_timeout(int(wait * 1000)); await look(name)
        for n in range(1, 101): await pg.evaluate(f"localStorage.clear();EFTD.startGame('EFTD2|{n - 1}|2323|2323|')"); await look("Rounds")
        for k in range(10):
            for t in ("[0,0,0]", "[2,4,2]", "[4,2,2]", "[2,2,4]"): await pg.evaluate(ns["PUT"] + f"EFTD.startGame('EFTD2|20|900000|2323|');EFTD.set({{selected:put({k},8,8,{t}),roundCard:false}})"); await look("Cat Cards")
        await b.close()
    for (z, mono, bold), where in sorted(seen.items(), key=lambda v: -v[0][0]):
        print(f"{z:.2f}{' mono' if mono else ''}{' bold' if bold else ''}")
        done = set()
        for name, texts in where.items():
            new = sorted(texts - done); done |= texts
            if new: print(f"    [{name}] " + " | ".join(t[:30] for t in new[:9]) + (f" ... {len(new)}" if len(new) > 9 else ""))
asyncio.run(main())
