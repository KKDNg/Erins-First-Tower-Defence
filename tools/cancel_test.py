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
               "the top bar": await at("return onScreen(EFTD.gx(10),EFTD.gy(1))"), "the comment": await at("return onScreen(EFTD.gx(10),EFTD.gy(19.5))"), "the money": await at("return onScreen(EFTD.gx(35),EFTD.gy(.5))")}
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
        for name in ("the top bar", "the comment", "the money"):   # none of these closes a cat's card
            if not (await st())["selected"]: await click(spot)
            await click(off[name]); check(f"{name} leaves a cat's card open", (await st())["selected"])
        await click(await btn("settings")); s = await st(); check("Settings closes the cat's card", s["card"] == "settings" and not s["selected"]); await click(await btn("settings")); await click(spot); check("and it opens again after it", (await st())["selected"])
        await click(await btn("up", 1)); check("an upgrade can still be chosen", (await st())["pending"] == 1)
        keep = await pg.evaluate("G.save_text() && text(G.save_text())"); await click(await btn("play")); s = await st(); check("Play starts the round and leaves the card open", s["round"] and s["selected"])
        await pg.evaluate("EFTD.startGame('EFTD2|4|5000|2323|2:3:3:0:0:0:0:350')"); await pg.evaluate("EFTD.set({selected: catList()[0].id})"); await pg.wait_for_timeout(150); s = await st(); check("a new bloon's card closes the cat's card", not s["selected"] and s["roundCard"])
        await pg.evaluate("EFTD.startGame('EFTD2|2|5000|2323|2:3:3:0:0:0:0:350')"); await pg.evaluate("EFTD.set({selected: catList()[0].id})"); await pg.wait_for_timeout(150); check("a round with nothing new leaves it open", (await st())["selected"])
        await click(await btn("shop", 0)); s = await st(); check("picking a cat in the shop closes the card", not s["selected"] and s["placing"] == 0); await click(off["the top bar"])
        await pg.evaluate("EFTD.set({selected: catList()[0].id})"); await pg.wait_for_timeout(100); await click(await at("const c = catList()[0], left = cardLeft(c) > 0; return onScreen(EFTD.mx(left ? 9.5 : 25.5), EFTD.my(16.5))")); check("a tap on the other half of the map closes it", not (await st())["selected"])
        await pg.evaluate("s => EFTD.startGame(s)", keep); await pg.wait_for_timeout(100); await pg.evaluate("EFTD.set({roundCard: false})")
        await click(await btn("settings")); await click(spot, "right"); check("right click leaves Settings open", (await st())["card"] == "settings")
        cash = await pg.evaluate("G.money()"); await pg.evaluate("EFTD.set({card: null, selected: catList()[0].id, pending: 1})"); await pg.wait_for_timeout(200); await click(await btn("shut")); s = await st(); check("the little cross closes the card, buys nothing", not s["selected"] and s["n"] == 1 and await pg.evaluate("G.money()") == cash)
        hidden = await pg.evaluate("""() => { const G = EFTD.G; let n = 0; for (let k = 0; k < 10; k++) for (let x = 0; x < 33; x++) { const z = tileOf(k), l = cardLeft({x, k}) + 0.5, r = l + CARD_W - 0.5; if (x + z <= 33 && Math.min(x + z, r) - Math.max(x, l) > z / 2) n++; } return n; }"""); check("at most half of a cat is under its own card", hidden == 0)
        for x, side in ((3, "right"), (22, "left")):
            await pg.evaluate("x => { const G = EFTD.G; let b; for (let j = 0; j < 17; j++) for (let i = 0; i < 33; i++) if (G.can_place(1, i, j)) { const d = Math.abs(i - x) + Math.abs(j - 8); if (!b || d < b[0]) b = [d, i, j]; } EFTD.set({selected: G.place(1, b[1], b[2]), pending: 0}); }", x); await pg.wait_for_timeout(150)
            left = await pg.evaluate("Math.round((EFTD.hits().find(h => h[4] === 'card')[0] - EFTD.gx(0)) / EFTD.U() * 2) / 2"); check(f"a cat near column {x + 1} has its card on the {side}", left == (16.5 if side == "right" else 0.5))
            names = []
            for _ in range(4): names.append(await pg.evaluate("text(G.target_name(floats(G.cat_card(selected))[11]))")); await click(await btn("target"))
            check("Target goes First, Last, Strong, First", names == ["First", "Last", "Strong", "First"]); await click(await btn("shut"))
        await click(await btn("settings")); await click(await btn("speed", 3)); check("one tap on a speed only makes it glow", await pg.evaluate("SPEEDS[speed]") == 1); await click(await btn("sound")); await click(await btn("sound")); await click(await btn("speed", 3)); check("a tap elsewhere lets go of it", await pg.evaluate("SPEEDS[speed]") == 1); await click(await btn("speed", 3)); check("a second tap in Settings sets the speed and stays open", await pg.evaluate("SPEEDS[speed]") == 8 and (await st())["card"] == "settings")
        await click(off["the comment"]); await click(await btn("play")); await click(await btn("play")); check("Play in a round leaves the speed alone", (await st())["round"] and await pg.evaluate("SPEEDS[speed]") == 8)
        await pg.reload(); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); check("the speed is remembered", await pg.evaluate("SPEEDS[speed]") == 8)
        await pg.evaluate("EFTD.startGame('EFTD2|24|5000|2000|1:3:3:0:0:0:0:250')"); await pg.wait_for_timeout(150); now = "[G.rounds_played(), G.lives(), catList().length, EFTD.state().card]"
        await click(await btn("settings")); await click(await btn("restart")); await click(await btn("sound")); await click(await btn("sound")); await click(await btn("restart")); check("one tap on Restart Game only makes it glow", await pg.evaluate(now) == [24, 2000, 1, "settings"])
        await click(await btn("restart")); check("a second tap starts from round 1", await pg.evaluate(now) == [0, 2323, 0, None])
        await pg.evaluate("EFTD.act('play')"); await pg.wait_for_timeout(300); await click(await btn("settings")); await click(await btn("restart")); await click(await btn("restart")); await pg.wait_for_timeout(200); check("it works in the middle of a round too", not (await st())["round"] and await pg.evaluate("floats(G.bloons()).length") == 0)
        await pg.evaluate("EFTD.act('home'); EFTD.act('settings')"); await pg.wait_for_timeout(150); check("the main menu's Settings has no way to clear the Best Runs", sorted(set(await pg.evaluate("EFTD.hits().map(h => h[4])"))) in (["card", "close", "full", "sound", "speed"], ["card", "close", "sound", "speed"]))
        check("the browser's menu never opened", not await pg.evaluate("window.menu")); await b.close()
asyncio.run(main())
