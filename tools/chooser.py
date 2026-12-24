#!/usr/bin/env python3
"""The first screen (web/index.html), where a player chooses game 1 or 2.
    python3 tools/chooser.py pics     takes its two pictures again (web/pics)
    python3 tools/chooser.py          checks it: both games open, start and come back, saves stay apart; pictures in /tmp/chooser"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from playwright.async_api import async_playwright
WEB = os.path.normpath(os.path.join(shots.ROOT, "..")); shots.ROOT = WEB
async def pics(b, base):
    os.makedirs(WEB + "/pics", exist_ok=True)
    async def shot(n, wait, setup, clip):
        pg = await b.new_page(viewport={"width": 1200, "height": 700}, device_scale_factor=1.5); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"{base}{n}/index.html"); await pg.wait_for_function(wait); await pg.evaluate(setup); await pg.wait_for_timeout(7000)
        x, y, w, h = await pg.evaluate(clip); await pg.screenshot(path=f"{WEB}/pics/{n}.jpg", type="jpeg", quality=80, clip={"x": x, "y": y, "width": w, "height": h}); await pg.close()
    await shot(1, "G && hits.length", """() => { act('new_game'); loadText('catpop2|24|9000|2323|'); tipsDone = true; cardUp = false;
        const W0 = Math.floor(MW / CELL), H0 = Math.floor(MH / CELL); let n = 0;
        for (const [k, x, y] of [[0, .3, .3], [1, .45, .5], [2, .6, .35], [3, .35, .65], [4, .5, .3], [5, .7, .6], [0, .6, .7], [1, .25, .5]]) { let best = null;
          for (let i = 0; i < W0; i++) for (let j = 0; j < H0; j++) if (G.can_place(k, i, j)) { const d = (i - x * W0) ** 2 + (j - y * H0) ** 2; if (!best || d < best[0]) best = [d, i, j]; } if (best && G.place(k, best[1], best[2])) n++; }
        act('play'); return n; }""",
        "() => { const r = cv.getBoundingClientRect(), s = r.width / W, w = MW * mapScale * s, h = MH * mapScale * s, k = Math.min(w, h * 1.7) * 0.82; return [r.left + mapOX * s + (w - k) / 2, r.top + mapOY * s + (h - k / 1.7) / 2, k, k / 1.7]; }")
    await shot(2, "window.EFTD && EFTD.hits().length", """() => { EFTD.startGame('EFTD2|40|90000|2323|'); const G = EFTD.G;
        for (const [k, x, y] of [[0, 9, 5], [1, 13, 8], [2, 17, 6], [3, 11, 11], [4, 19, 10], [5, 15, 11], [6, 21, 6], [7, 8, 8], [8, 18, 3], [9, 14, 4]]) { let best = null;
          for (let i = 0; i < 29; i++) for (let j = 0; j < 17; j++) if (G.can_place(k, i, j)) { const d = (i - x) ** 2 + (j - y) ** 2; if (!best || d < best[0]) best = [d, i, j]; } if (best) G.place(k, best[1], best[2]); }
        EFTD.act('play'); }""",
        "() => { const a = onScreen(EFTD.mx(4), EFTD.my(1.5)), c = onScreen(EFTD.mx(25), EFTD.my(15)); const w = c[0] - a[0]; return [a[0], a[1], w, Math.min(c[1] - a[1], w / 1.6)]; }")
async def main():
    base = f"http://127.0.0.1:{shots.serve()}/"
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        if sys.argv[1:2] == ["pics"]: return await pics(b, base)
        os.makedirs("/tmp/chooser", exist_ok=True)
        for n, w, h, mob in (("phone", 844, 390, 1), ("upright", 390, 844, 1), ("desktop", 1440, 900, 0), ("pane", 760, 900, 0)):
            c = await b.new_context(viewport={"width": w, "height": h}, device_scale_factor=2, has_touch=bool(mob), is_mobile=bool(mob)); pg = await c.new_page(); pg.on("pageerror", lambda e: print("ERR", e)); out = []
            pg.on("response", lambda r: r.status >= 400 and "favicon" not in r.url and print("ERR", r.status, r.url))
            await pg.goto(base); await pg.wait_for_timeout(500); (await ruler.grab(pg) if n != "upright" else None) and (await ruler.grab(pg)).save(f"/tmp/chooser/{n}.png")
            await pg.goto(base); await pg.evaluate("localStorage.setItem('bloons-td-1-clone-save','catpop2|24|9000|2300|'); localStorage.setItem('eftd-v2-save','EFTD2|6|800|2323|')")
            for g, ready, find in ((1, "typeof G !== 'undefined' && G && hits.length", """k => { const h = hits.find(h => h[1] === k)[0], x = h[0] + h[2] / 2, y = h[1] + h[3] / 2, r = cv.getBoundingClientRect(); return turned ? [r.right - y * r.width / H, r.top + x * r.height / W] : [r.left + x * r.width / W, r.top + y * r.height / H]; }"""),
                                   (2, "window.EFTD && EFTD.hits().length", "k => { const h = EFTD.hits().filter(h => h[4] === k).pop(); return onScreen(h[0] + h[2] / 2, h[1] + h[3] / 2); }")):
                tap = pg.touchscreen.tap if mob else pg.mouse.click
                async def go(k): r = await pg.evaluate(find, k); await tap(*r); await pg.wait_for_timeout(500)
                bb = await pg.locator("a").nth(g - 1).bounding_box(); await tap(bb["x"] + bb["width"] / 2, bb["y"] + bb["height"] / 2)
                await pg.wait_for_url(f"**/{g}/index.html"); await pg.wait_for_function(ready); await pg.wait_for_timeout(400); await pg.screenshot(path=f"/tmp/chooser/{n}-{g}.png")
                await go("games"); await pg.wait_for_url(base + "index.html"); await pg.go_back(); await pg.wait_for_function(ready); await pg.wait_for_timeout(300)
                await go("continue"); out.append(await pg.evaluate("[G.lives(), " + ("inMenu]" if g == 1 else "screen]"))); await pg.goto(base + "index.html")
            print(n, out, await pg.evaluate("[localStorage.getItem('bloons-td-1-clone-save'), localStorage.getItem('eftd-v2-save')]")); await c.close()
        await b.close()
asyncio.run(main())
