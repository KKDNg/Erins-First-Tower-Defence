#!/usr/bin/env python3
"""Everything that glows while it waits for a tap, dimmest and brightest: the first screen, a spot to buy, an upgrade, Sell, the game just ended. python3 tools/glow.py -> /tmp/send/Glow.png"""
import asyncio, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
ROOT2 = shots.ROOT; shots.ROOT = os.path.normpath(os.path.join(ROOT2, ".."))
SC = {"spot": "EFTD.startGame('EFTD2|10|9000|2323|'); EFTD.set({roundCard:false, placing:0, preview:(()=>{for(let y=6;y<14;y++)for(let x=8;x<20;x++)if(EFTD.G.can_place(0,x,y))return [x,y]})()})",
      "upgrade": "EFTD.startGame('EFTD2|10|9000|2323|0:3:3:0:0:0:0:100'); EFTD.set({roundCard:false, selected:EFTD.G.cat_at(3,3), pending:2})",
      "sell": "EFTD.set({pending:-1})"}
async def main():
    port = shots.serve(); out = []
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1000, "height": 500}, device_scale_factor=1); pg.on("pageerror", lambda e: print("ERR", e))
        async def take(n, peak):
            f = f"/tmp/glow-{n}-{peak}.png"; await pg.screenshot(path=f); out.append(f)
        await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_timeout(500)
        for peak in (0, 1):
            await pg.evaluate("t => document.getAnimations().forEach(a => { a.pause(); a.currentTime = t; })", 500 if peak else 0.01); await take("choose", peak)
        await pg.goto(f"http://127.0.0.1:{port}/2/index.html?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        for n, js in SC.items():
            await pg.evaluate(js); await pg.wait_for_timeout(300)
            for peak in (0, 1):
                await pg.evaluate("want => new Promise(ok => { const f = () => { if (want ? pulse() > 0.96 : pulse() < 0.04) ok(); else requestAnimationFrame(f); }; f(); })", peak); await take(n, peak)
        await b.close()
    k = len(out) // 2; os.makedirs("/tmp/send", exist_ok=True)
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", *sum((["-i", f] for f in out), []), "-filter_complex", "".join(f"[{2*i}][{2*i+1}]hstack[r{i}];" for i in range(k)) + "".join(f"[r{i}]" for i in range(k)) + f"vstack={k}", "/tmp/send/Glow.png"], check=True)
asyncio.run(main())
