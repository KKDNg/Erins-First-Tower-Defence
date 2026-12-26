#!/usr/bin/env python3
"""The first screen on phones with a camera in the way: nothing may sit under it. Pictures in /tmp/camera (black is the camera).
    python3 tools/camera.py"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from playwright.async_api import async_playwright
shots.ROOT = os.path.normpath(os.path.join(shots.ROOT, ".."))
async def main():
    os.makedirs("/tmp/camera", exist_ok=True); port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for n, w, h, ins in (("no-camera", 844, 390, {}), ("sideways", 874, 402, dict(left=62, right=62, bottom=21)), ("upright", 402, 874, dict(top=62, bottom=34))):
            c = await b.new_context(viewport={"width": w, "height": h}, device_scale_factor=2, has_touch=True, is_mobile=True); pg = await c.new_page()
            await (await c.new_cdp_session(pg)).send("Emulation.setSafeAreaInsetsOverride", {"insets": ins}); await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_timeout(500)
            bx = [await pg.locator("a").nth(i).bounding_box() for i in (0, 1)]; k = ("y", "height", h, "top", "bottom") if h > w else ("x", "width", w, "left", "right")
            lo, hi = bx[0][k[0]], bx[1][k[0]] + bx[1][k[1]]; cell = (k[2] - 2 * ins.get(k[3], 0)) / 33
            print(n, "cards", round(lo, 1), "to", round(hi, 1), "of", k[2], "| columns", round((lo - ins.get(k[3], 0)) / cell + 1, 2), "to", round((hi - ins.get(k[3], 0)) / cell + 1, 2), "| clear" if lo >= ins.get(k[3], 0) and hi <= k[2] - ins.get(k[3], 0) else "| UNDER THE CAMERA")
            if ins: await pg.evaluate("up => { const d = document.createElement('div'); d.style.cssText = 'position:fixed;background:#000;border-radius:99px;' + (up ? 'left:138px;top:14px;width:126px;height:37px' : 'left:14px;top:138px;width:37px;height:126px'); document.body.append(d); }", h > w)
            if h > w: await pg.screenshot(path=f"/tmp/camera/{n}.png")
            else: (await ruler.grab(pg)).save(f"/tmp/camera/{n}.png")
        await b.close()
asyncio.run(main())
