#!/usr/bin/env python3
"""Checks the ground layers (scraps, crumbs, shed bits): any number of items cost nothing to keep, survive a resize, and fade at the round's end.   python3 tools/layer_test.py"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
async def main():
    port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 844, "height": 390}, device_scale_factor=2); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        await pg.evaluate("EFTD.startGame('EFTD2|54|99999|2323|'); EFTD.set({roundCard: false}); EFTD.act('play')"); await pg.wait_for_timeout(500)
        r = await pg.evaluate("""() => { const t = performance.now(); for (let i = 0; i < 5000; i++) crumbLayer.add({t: now, x: (i * 7) % 33, y: (i * 3) % 17, a: i % 100 / 100}); return [crumbLayer.count, crumbLayer.pending.length] }""")
        await pg.wait_for_timeout(400); r2 = await pg.evaluate("[crumbLayer.count, crumbLayer.pending.length, !!crumbLayer.cv]")
        print("added 5000:", r, "-> a moment later (painted, forgotten):", r2, "OK" if r2[1] == 0 and r2[2] else "FAIL")
        await pg.set_viewport_size({"width": 640, "height": 300}); await pg.wait_for_timeout(500)
        print("after resize:", await pg.evaluate("[crumbLayer.count, crumbLayer.key]"))
        await pg.screenshot(path="/tmp/layer_resized.png")
        await pg.evaluate("crumbLayer.end()"); await pg.wait_for_timeout(3000); print("after the fade:", await pg.evaluate("[crumbLayer.count, !!crumbLayer.cv]"))
        await b.close()
asyncio.run(main())
