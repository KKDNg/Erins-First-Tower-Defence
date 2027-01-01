#!/usr/bin/env python3
"""Taps through the menu, places a cat, buys and starts a round on a phone, an upright phone, a desktop and a small pane.
    python3 tools/tap_test.py      each line should read [turned?, 2173, 1, 1], with no ERR lines
"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
async def main():
    port=shots.serve()
    async with async_playwright() as p:
        b=await p.chromium.launch(args=["--no-sandbox"])
        for n,w,h,mob in (("phone",844,390,1),("upright",390,844,1),("desktop",1440,900,0),("pane",760,900,0)):
            c=await b.new_context(viewport={"width":w,"height":h},device_scale_factor=2,has_touch=bool(mob),is_mobile=bool(mob)); pg=await c.new_page(); pg.on("pageerror",lambda e:print("ERR",e))
            await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
            await pg.evaluate("localStorage.setItem('eftd-v2-save','EFTD2|6|800|2323|')"); await pg.wait_for_timeout(300); await pg.screenshot(path=f"/tmp/menu-{n}.png")
            async def tap(k,a=None):
                r=await pg.evaluate("([k,a])=>{const h=EFTD.hits().filter(h=>h[4]===k&&(a===null||h[5]===a)).pop();const x=h[0]+h[2]/2,y=h[1]+h[3]/2;return onScreen(x,y)}",[k,a])
                await (pg.touchscreen.tap(*r) if mob else pg.mouse.click(*r)); await pg.wait_for_timeout(150)
            await tap("new"); await pg.wait_for_timeout(200); await tap("mode",0); await tap("mode",0); await pg.wait_for_timeout(200); await tap("shop",2)
            r=await pg.evaluate("()=>{for(let y=3;y<14;y++)for(let x=1;x<12;x++)if(EFTD.G.can_place(2,x,y)){const a=EFTD.mx(x+.5),b=EFTD.my(y+.5);return onScreen(a,b)}}")
            await pg.wait_for_timeout(100); await pg.screenshot(path=f"/tmp/pick-{n}.png")
            for i in range(2):
                await (pg.touchscreen.tap(*r) if mob else pg.mouse.click(*r)); await pg.wait_for_timeout(150)
                if i==0: await pg.screenshot(path=f"/tmp/place-{n}.png")
            await tap("play"); await pg.wait_for_timeout(2500)
            print(n,await pg.evaluate("[turned,EFTD.G.money(),EFTD.G.in_round(),catList().length]")); await pg.screenshot(path=f"/tmp/game-{n}.png"); await c.close()
        await b.close()
asyncio.run(main())
