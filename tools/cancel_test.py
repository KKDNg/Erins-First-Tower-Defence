#!/usr/bin/env python3
"""Putting a cat back: taps off the map, and the right mouse button.  python3 tools/cancel_test.py   (every line should say ok)"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
async def main():
    port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1440, "height": 900})
        pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        await pg.evaluate("addEventListener('contextmenu', e => window.menu = (window.menu || 0) + (e.defaultPrevented ? 0 : 1)); EFTD.startGame('EFTD2|6|5000|2323|')")
        async def at(js): return await pg.evaluate(f"(()=>{{{js}}})()")
        async def btn(k, a=None): return await pg.evaluate("([k,a])=>{const h=EFTD.hits().filter(h=>h[4]===k&&(a===null||h[5]===a)).pop();return onScreen(h[0]+h[2]/2,h[1]+h[3]/2)}", [k, a])
        async def click(xy, button="left"): await pg.mouse.click(*xy, button=button); await pg.wait_for_timeout(80)
        st = lambda: pg.evaluate("({...EFTD.state(), n: catList().length, round: EFTD.G.in_round()})")
        def check(name, ok): print("ok " if ok else "BAD", name)
        spot = await at("for(let y=3;y<14;y++)for(let x=1;x<12;x++)if(EFTD.G.can_place(2,x,y))return onScreen(EFTD.mx(x+.5),EFTD.my(y+.5))")
        off = {"the same cat": await btn("shop", 2), "another cat": await btn("shop", 4), "Play": await btn("play"), "Settings": await btn("settings"),
               "the top bar": await at("return onScreen(EFTD.gx(10),EFTD.gy(1))"), "the comment": await at("return onScreen(EFTD.gx(10),EFTD.gy(19.5))"), "the money": await at("return onScreen(EFTD.gx(31),EFTD.gy(.5))")}
        for name, xy in off.items():
            for pre in (0, 1):
                await click(await btn("shop", 2)); held = (await st())["placing"] == 2
                if pre: await click(spot)
                await click(xy); s = await st()
                check(f"tap {name}{' with a pink square' if pre else ''}", held and s["placing"] == -1 and not s["preview"] and not s["card"] and not s["round"] and not s["selected"])
        await click(await btn("shop", 2)); await click(spot); await click(spot, "right"); s = await st()
        check("right click on the pink square puts it back, buys nothing", s["placing"] == -1 and s["n"] == 0)
        await click(await btn("shop", 2), "right"); check("right click on the shop does nothing", (await st())["placing"] == -1)
        await click(await btn("play"), "right"); check("right click on Play does nothing", not (await st())["round"])
        await click(await btn("shop", 2)); await click(spot); await click(spot); check("left clicks still buy", (await st())["n"] == 1)
        await click(spot); a = (await st())["selected"]; await click(spot, "right"); check("right click closes the card", a and not (await st())["selected"])
        await click(spot, "right"); check("right click on a cat doesn't open its card", not (await st())["selected"])
        await click(await btn("settings")); await click(spot, "right"); check("right click leaves Settings open", (await st())["card"] == "settings")
        cash = await pg.evaluate("G.money()"); await pg.evaluate("EFTD.set({card: null, selected: catList()[0].id, pending: 1})"); await pg.wait_for_timeout(200); await click(await btn("shut")); s = await st(); check("the little cross closes the card, buys nothing", not s["selected"] and s["n"] == 1 and await pg.evaluate("G.money()") == cash)
        check("the browser's menu never opened", not await pg.evaluate("window.menu")); await b.close()
asyncio.run(main())
