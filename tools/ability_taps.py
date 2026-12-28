#!/usr/bin/env python3
"""The abilities take two taps (his rule, 28 Dec): the first only makes the button glow, anything else puts it back.   python3 tools/ability_taps.py"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import abilities, shots
from playwright.async_api import async_playwright
async def main():
    port = shots.serve(); bad = 0
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 832, "height": 427}); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.add_init_script(abilities.CLOCK); await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD", polling=100); await pg.evaluate("document.fonts.ready.then(() => step(5))")
        async def start(rnd, wait): await pg.evaluate("([s, n]) => { localStorage.clear(); EFTD.startGame(s); EFTD.set({roundCard: false, speed: 0}); step(2); if (n) { EFTD.act('play'); step(n); } }", [f"EFTD2|{rnd - 1}|60120|2323|{abilities.TEAM}", wait])
        async def tap(k):
            x, y = await pg.evaluate("k => { const h = EFTD.hits().find(h => h[4] === 'ability' && h[5] === k); return onScreen(h[0] + h[2] / 2, h[1] + h[3] / 2); }", k); await pg.mouse.click(x, y); await pg.evaluate("step(3)")
        async def state(k): return await pg.evaluate("k => [EFTD.state().armed, floats(EFTD.G.abilities())[k * 5 + 1]]", k)
        def check(what, ok):
            nonlocal bad; bad += not ok; print("ok " if ok else "BAD", what)
        await start(58, 0); await tap(1); check("nothing happens before a round", await state(1) == [-1, 1])
        await start(58, 900)
        for k in range(10):
            n = (await state(k))[1]; await tap(k); one = await state(k); await tap(k); two = await state(k); check(f"{abilities.FILMS[k][0]}: one tap glows, the second uses it", one == [k, n] and two == [-1, n - 1])
        await start(58, 600); await tap(0); await tap(1); check("another ability takes over", await state(0) == [1, 1])
        await pg.evaluate("{ const [x, y] = onScreen(mx(12.5), my(8.5)); EFTD.onTap(x, y); step(3); }"); check("a tap on the map puts it back", (await state(1)) == [-1, 1])
        await tap(1); await pg.evaluate("EFTD.act('settings'); step(3)"); check("so does Settings", (await state(1))[0] == -1)
        await start(20, 60); await tap(3); check("no Fish Blimp: the tuna says so and stays", await state(3) == [-1, 1])
        await b.close()
    print("all ok" if not bad else f"{bad} BAD")
asyncio.run(main())
