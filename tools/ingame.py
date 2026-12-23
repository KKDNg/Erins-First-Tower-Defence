#!/usr/bin/env python3
"""Pictures of a cat attacking in a real round: no upgrades, then each Tier 3 and 4 look, with the layout grid on.
    python3 tools/ingame.py Mage [OUT_DIR]      writes "Mage Cat In The Game.png" (default /tmp/send)
Order: No Upgrades, 1-3, 1-4, 2-3 on the top row; 2-4, 3-3, 3-4 and 3-4 again, later in the shot, below."""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from PIL import Image
from playwright.async_api import async_playwright
KINDS = ["Dart", "Mage", "Tack", "Cannon", "Sniper", "Cafe", "Glue", "Ice", "Ninja", "Super"]
async def main(name, out):
    os.makedirs(out, exist_ok=True); k = KINDS.index(name); port = shots.serve(); kind = {"Ice": 3, "Glue": 4}.get(name, 0)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1156, "height": 646}, device_scale_factor=2); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); W = Image.new("RGB", (4 * 554 - 10, 2 * 486 - 10), "white")
        for j, (path, tier, at) in enumerate(((0, 0, .35), (1, 3, .35), (1, 4, .4), (2, 3, .4), (2, 4, .45), (3, 3, .4), (3, 4, .3), (3, 4, .6))):
            await pg.evaluate("""([k, path, tier]) => { EFTD.startGame('EFTD2|12|999999|2323|'); const G = EFTD.G, id = G.place(k, 2, 3); for (let i = 0; i < tier; i++) G.upgrade(id, path); EFTD.set({roundCard: false}); EFTD.act('play'); }""", [k, path, tier])
            try: await pg.wait_for_function(f"fx.some(e => e.kind === {kind} && e.who === {k} && e.t / e.life > {at} && e.t / e.life < {at + .2})", timeout=12000)
            except Exception: print("no attack caught for", path, tier)
            f = os.path.join(out, "_shot.png"); await pg.screenshot(path=f, clip={"x": 0, "y": 34, "width": 272, "height": 238}); W.paste(Image.open(f), ((j % 4) * 554, (j // 4) * 486)); os.remove(f)
        W.save(os.path.join(out, {"Sniper": "Sniper Cookie"}.get(name, name + " Cat") + " In The Game.png")); await b.close()
asyncio.run(main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "/tmp/send"))
