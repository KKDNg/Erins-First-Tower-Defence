#!/usr/bin/env python3
"""The New Game, Best Runs, Settings and Game Over cards with the entire screen around them, on a computer (1920 x 1080) and a phone (852 x 393).
    python3 tools/mode_cards.py -> /tmp/send/screen/N *.png, and all of the phone's in one: Phone.png"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from PIL import Image
from playwright.async_api import async_playwright
RUN = "localStorage.setItem('eftd-v2-best', JSON.stringify([[88,2101,51234],[76,1840,8120],[61,1212,14093]].map(([round,lives,money]) => ({round,lives,money,map:2,setup:'EFTD2|1|0|1|'}))));"
S = [("1 New Game", "act('new')"), ("2 New Game Tapped Once", "act('new');act('mode',1)"), ("3 Best Runs", "act('best')"), ("4 Best Runs Tapped Once", "act('best');act('bestMode',3)"),
     ("5 Best Runs Of A Mode", RUN + "act('best');act('bestMode',0);act('bestMode',0)"), ("6 Settings Main Menu", "act('settings')"), ("7 Settings In A Game", "startGame(null,1);roundCard=false;act('settings')")]
async def main():
    port = shots.serve(); out = "/tmp/send/screen"; os.makedirs(out, exist_ok=True); phone = []
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for w, h, k in ((1920, 1080, 1), (852, 393, 2)):
            pg = await b.new_page(viewport={"width": w, "height": h}, device_scale_factor=k); pg.on("pageerror", lambda e: print("ERR", e))
            for name, js in S:
                await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready"); await pg.evaluate(js); await pg.wait_for_timeout(900)
                im = await ruler.grab(pg); im.save(f"{out}/{name}.png") if w == 1920 else phone.append(im)
            await pg.close()
        await b.close()
    a, c = phone[0].size; a, c = max(i.width for i in phone), max(i.height for i in phone); o = Image.new("RGB", (a * 2 + 20, (c + 20) * 4), "#FFFFFF")
    for i, im in enumerate(phone): o.paste(im, (i % 2 * (a + 20), i // 2 * (c + 20)))
    o.save(f"{out}/Phone.png")
asyncio.run(main())
