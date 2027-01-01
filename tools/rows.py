#!/usr/bin/env python3
"""Is every text in game 2 in the middle of its row? Goes through every screen in screens.py and every cat's card, records each text drawn, and lists those off centre.
    python3 tools/rows.py        (prints nothing but the count when all is well)
A text may also be in the middle of the two or three whole rows it belongs to (a button's price, the round number). Off by up to 3% of a row is ignored."""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "screens.py")).read().rsplit("asyncio.run(main", 1)[0]; ns = {"__file__": __file__}; exec(compile(src, "screens.py", "exec"), ns)
from playwright.async_api import async_playwright
HOOK = """() => { window.REC = []; still = (place, key, x, y, w, h, draw) => draw(); const P = CanvasRenderingContext2D.prototype, f = P.fillText; P.fillText = function (s, x, y, ...r) {
  if (window.ON && this.canvas === cv) { const m = this.getTransform(), k = this.measureText(/^[0-9+\\-.×/ ]+$/.test(s) ? '0' : 'H'), z = m.d / DPR; REC.push([String(s), (m.a * x + m.e) / DPR, (m.d * (y - (k.actualBoundingBoxAscent - k.actualBoundingBoxDescent) / 2) + m.f) / DPR, parseFloat(this.font.match(/([\\d.]+)px/)[1]) * z]); }
  return f.call(this, s, x, y, ...r); }; }"""
READ = """() => { const out = []; const y0 = typeof GRID0 === 'function' ? GRID0() : gy(0); for (const [s, x, y, z] of REC) { const r = (y - y0) / U; out.push([s, (x - gx(0)) / U + 1, r + 1, z / U]); } return out; }"""
async def main():
    port = shots.serve(); seen = {}
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1155, "height": 700}, device_scale_factor=2); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/2/index.html"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready"); await pg.evaluate(HOOK); total = 0
        async def look(name):
            nonlocal total
            await pg.evaluate("() => new Promise(ok => requestAnimationFrame(() => { REC.length = 0; ON = true; requestAnimationFrame(() => { ON = false; ok(); }); }))")
            for s, x, r, z in await pg.evaluate(READ):
                total += 1; off = r % 1 - 0.5
                if abs(off) > 0.03: seen.setdefault((s if not s.replace(".", "").isdigit() else "<number>", round(off, 2), int(r)), [name, round(x, 1), round(z, 2), 0])[3] += 1
        for name, js, wait in ns["S"]:
            await pg.evaluate("([js, TEAM]) => { flash = null; new Function('TEAM', js)(TEAM); }", [js, ns["TEAM"]]); await pg.wait_for_timeout(int(wait * 1000)); await look(name)
        for n in await pg.evaluate("Array.from({length:100},(_,i)=>i+1)"):
            await pg.evaluate(f"localStorage.clear();EFTD.startGame('EFTD2|{n - 1}|2323|2323|')"); await look(f"Round {n}")
        for k in range(10):
            for t in ("[0,0,0]", "[2,4,2]", "[4,2,2]", "[2,2,4]"):
                await pg.evaluate(ns["PUT"] + f"EFTD.startGame('EFTD2|20|900000|2323|');EFTD.set({{selected:put({k},8,8,{t}),roundCard:false}})"); await look(f"Card of cat {k} {t}")
        await b.close()
    print(total, "texts looked at,", len(seen), "kinds off centre")
    for (s, off, r), (name, x, z, c) in sorted(seen.items(), key=lambda v: v[1][0]): print(f"{off:+.2f}  row {r} col {x} size {z} x{c}  [{name}]  {s[:60]}")
asyncio.run(main())
