#!/usr/bin/env python3
"""The first screen's title and numbers, measured from the picture: each middle should end in .5 (the middle of a row). tools/rows.py checks everything else in game 2."""
import asyncio, io, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
import numpy as np
from PIL import Image
from playwright.async_api import async_playwright
shots.ROOT = os.path.normpath(os.path.join(shots.ROOT, ".."))
async def main():
    port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for w, h in ((1155, 700), (844, 390), (1440, 900)):
            pg = await b.new_page(viewport={"width": w, "height": h}, device_scale_factor=2); await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_timeout(500)
            await pg.add_style_tag(content="*{animation:none!important}b::before,b::after{display:none!important}"); out = []
            for sel in ("h1", "a:nth-of-type(1) b", "a:nth-of-type(2) b"):
                bb = await pg.locator(sel).bounding_box(); im = np.asarray(Image.open(io.BytesIO(await pg.screenshot(clip=bb))).convert("RGB")).astype(int)[10:-10]
                x = im.shape[1]; d = abs(im - im[0, x // 2]).sum(2) > 200; rows = np.where(d[:, int(x * .3):int(x * .7)].any(1))[0]; out.append(round((bb["y"] + 5 + (rows[0] + rows[-1] + 1) / 4) / (h / 20) + 1, 2))
            print(f"{w}x{h}", "title", out[0], "numbers", out[1:])
        await b.close()
asyncio.run(main())
