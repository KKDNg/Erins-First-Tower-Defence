#!/usr/bin/env python3
"""The two main menus take exactly the same space (his rule, 25 Dec): checks every button on 5 screens, and draws both side by side.
    python3 tools/menus.py        picture: /tmp/send/Main Menus.png"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from PIL import Image, ImageDraw
from playwright.async_api import async_playwright
shots.ROOT = os.path.normpath(os.path.join(shots.ROOT, ".."))
READY = {1: "typeof G !== 'undefined' && G && hits.length && document.fonts.status === 'loaded'", 2: "window.EFTD && EFTD.hits().length"}
SPOTS = {1: """() => { const r = cv.getBoundingClientRect(), at = (x, y) => turned ? [r.right - y * r.width / H, r.top + x * r.height / W] : [r.left + x * r.width / W, r.top + y * r.height / H];
              return Object.fromEntries(hits.filter(h => h[1] !== "noop").map(([b, k]) => [k.replace("new_game", "new"), [...at(b[0], b[1]), ...at(b[0] + b[2], b[1] + b[3])]])); }""",
         2: "() => Object.fromEntries(EFTD.hits().filter(h => typeof h[4] === 'string' && h[4] !== 'noop').map(h => [h[4], [...onScreen(h[0], h[1]), ...onScreen(h[0] + h[2], h[1] + h[3])]]))"}
async def main():
    base, pics, worst = f"http://127.0.0.1:{shots.serve()}/", [], 0; os.makedirs("/tmp/send", exist_ok=True)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for name, w, h, mob in (("phone", 844, 390, 1), ("upright", 390, 844, 1), ("desktop", 1440, 900, 0), ("wide", 1900, 700, 0), ("pane", 760, 900, 0)):
            for save in (0, 1):
                got = {}
                for g in (1, 2):
                    c = await b.new_context(viewport={"width": w, "height": h}, device_scale_factor=2, has_touch=bool(mob), is_mobile=bool(mob)); pg = await c.new_page(); pg.on("pageerror", lambda e: print("ERR", e))
                    await pg.goto(base)
                    if save: await pg.evaluate("localStorage.setItem('bloons-td-1-clone-save','catpop2|24|9000|2300|'); localStorage.setItem('eftd-v2-save','EFTD2|24|800|2323|')")
                    await pg.goto(f"{base}{g}/index.html"); await pg.wait_for_function(READY[g]); await pg.wait_for_timeout(700); got[g] = await pg.evaluate(SPOTS[g])
                    if name == "phone": pics.append((g, save, await ruler.grab(pg)))
                    else: await pg.screenshot(path=f"/tmp/menus-{name}-{save}-{g}.png")
                    await c.close()
                wk = got[2].pop("wiki", None)   # game 2 alone has the Cat Wiki button (his request, 1 Jan), which shares the last line: Best Runs and Settings share its last line and are narrower there, so they are left out; the card, New Game, Continue and Choose Game are still compared
                for k in (("best", "settings") if wk else ()): got[1].pop(k, None); got[2].pop(k, None)
                off = max(abs(x - y) for k in got[1] for x, y in zip(got[1][k], got[2].get(k, [9e9] * 4))) if got[1].keys() == got[2].keys() else 9e9; worst = max(worst, off)
                print(name, "with a saved game" if save else "no saved game", sorted(got[1]), f"furthest apart {off:.2f} px")
        await b.close()
    pics.sort(key=lambda x: (x[1], x[0])); w, h = pics[0][2].size; out = Image.new("RGB", (w * 2 + 90, (h + 70) * 2 + 20), "#E6EADD"); d = ImageDraw.Draw(out)
    for i, (g, save, im) in enumerate(pics):
        x, y = 30 + (i % 2) * (w + 30), 10 + (i // 2) * (h + 70); d.text((x, y + 12), f"Game {g}, " + ("With A Saved Game" if save else "No Saved Game"), font=ruler.FONT(30), fill="#2C2C2A"); out.paste(im, (x, y + 55))
    out.save("/tmp/send/Main Menus.png"); print("ok" if worst < 0.5 else "NOT THE SAME")
asyncio.run(main())
