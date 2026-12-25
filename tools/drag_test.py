#!/usr/bin/env python3
"""Dragging cats out of the shop in game 2, with a finger (phone, upright phone) and a mouse (desktop).
    python3 tools/drag_test.py [pictures folder]      every line should say ok
"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots, ruler
from playwright.async_api import async_playwright
OUT = sys.argv[1] if len(sys.argv) > 1 else None
# the finger that holds the cat over the middle of a cell (searched for, so the lift isn't copied here), as screen pixels; null if no spot on the screen does
FINGER = """([k, x, y, mouse]) => { const n = tileOf(k), keep = [drag, placing]; let best = null, bd = 0.05; placing = k; drag = {out: true, mouse, x: gx(x + n / 2), y: 0};
  for (let i = 0; i <= 400; i++) { drag.y = H * i / 400; const d = Math.abs(dragAim()[1] - y - n / 2); if (d < bd) { bd = d; best = onScreen(drag.x, drag.y); } } [drag, placing] = keep; return best; }"""
async def main():
    port = shots.serve(); bad = 0
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for name, w, h, touch in (("phone", 844, 390, 1), ("upright", 390, 844, 1), ("desktop", 1440, 900, 0), ("wide", 1920, 900, 0)):
            c = await b.new_context(viewport={"width": w, "height": h}, device_scale_factor=2 if touch else 1, has_touch=bool(touch), is_mobile=bool(touch)); pg = await c.new_page()
            pg.on("pageerror", lambda e: print("ERR", e)); cdp = await c.new_cdp_session(pg); at = {}
            await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
            def check(what, ok):
                nonlocal bad; bad += not ok; print("ok " if ok else "BAD", name, what)
            async def send(kind, i=0):
                await cdp.send("Input.dispatchTouchEvent", {"type": kind, "touchPoints": [{"x": x, "y": y, "id": n} for n, (x, y) in at.items()]}); await pg.wait_for_timeout(30)
            async def down(xy, i=0):
                at[i] = xy
                if touch: await send("touchStart")
                else: await pg.mouse.move(*xy); await pg.mouse.down()
            async def move(xy, i=0, steps=6):
                a = at[i]
                for s in range(1, steps + 1):
                    at[i] = [a[0] + (xy[0] - a[0]) * s / steps, a[1] + (xy[1] - a[1]) * s / steps]
                    if touch: await send("touchMove")
                    else: await pg.mouse.move(*at[i])
                await pg.wait_for_timeout(60)
            async def up(i=0):
                del at[i]
                if touch: await send("touchMove" if at else "touchEnd")   # a move with one finger fewer lifts that one; an end lifts them all
                else: await pg.mouse.up()
                await pg.wait_for_timeout(60)
            async def tap(xy): await down(xy); await up()
            async def btn(k, a=None): return await pg.evaluate("([k,a])=>{const h=EFTD.hits().filter(h=>h[4]===k&&(a===null||h[5]===a)).pop();return onScreen(h[0]+h[2]/2,h[1]+h[3]/2)}", [k, a])
            async def start(save="EFTD2|24|9000|2323|"): await pg.evaluate("s => EFTD.startGame(s)", save); await pg.wait_for_timeout(120)
            async def finger(k, x, y): return await pg.evaluate(FINGER, [k, x, y, not touch])
            async def drop(k, x, y): await down(await btn("shop", k)); await move(await finger(k, x, y)); await up()
            st = lambda: pg.evaluate("({...EFTD.state(), n: catList().length, cats: catList().map(c => [c.k, c.x, c.y]), money: G.money(), drag: !!drag, spot: drag && drag.spot, said: flash && now - flash.t < 1400 ? flash.s : ''})")
            async def pic(what):
                if OUT: os.makedirs(OUT, exist_ok=True); (await ruler.grab(pg)).save(f"{OUT}/{name}-{what}.png")
            await start()
            for k, size in ((0, "2 x 2"), (2, "1 x 1")):   # Dart Cat takes 2 x 2 cells, the others one
                open_ = await pg.evaluate("k => { const v = []; for (let y = 0; y < MAP_R; y++) for (let x = 0; x < MAP_C; x++) if (G.can_place(k, x, y) === 1) v.push([x, y]); return v; }", k)
                miss = [q for q in open_ if not await finger(k, *q)]; check(f"a finger can reach all {len(open_)} open {size} spots", open_ and not miss)
            for k, *q in ((0, *(await pg.evaluate("(() => { for (let x = 0; x < MAP_C; x++) if (G.can_place(0, x, 15) === 1) return [x, 15]; })()"))), (0, 23, 0), (2, 0, 0), (2, 28, 0), (2, 14, 16), (2, 28, 16), (2, 0, 16)):
                await start(); cash = (await st())["money"]; await drop(k, *q); s = await st(); check(f"{'Dart' if k == 0 else 'Tack'} dropped on column {q[0] + 1}, row {q[1] + 3}: bought there", s["cats"] == [[k, *q]] and s["money"] < cash and s["placing"] == -1 and not s["drag"] and not s["selected"])
            await start(); await down(await btn("shop", 1)); await pic("1-pressed"); await move([(a + b) / 2 for a, b in zip(await btn("shop", 1), await btn("play"))], steps=8); s = await st()
            check("over the shop it is held, with no spot", s["placing"] == 1 and s["drag"] and not s["spot"]); await pic("2-over-shop"); await up(); s = await st(); check("let go over the shop: put back", s["placing"] == -1 and s["n"] == 0 and not await pg.evaluate("G.in_round()"))
            await start(); await down(await btn("shop", 2)); await move(await pg.evaluate("onScreen(mx(10.5), my(8.5))")); s = await st(); gap = 8 - s["spot"][1]
            check("the cat is above the finger" if touch else "the cat is right under the mouse", s["spot"][0] == 10 and (2 <= gap <= 3 if touch else gap == 0)); await pic("5-held")
            if not touch: await move(await pg.evaluate("onScreen(mx(14.5), my(MAP_R + 0.5))")); await up(); s = await st(); check("let go on the comment under the map: put back", s["n"] == 0 and s["placing"] == -1)
            else: await up()
            await start(); path = await pg.evaluate("(() => { for (let y = 5; y < 12; y++) for (let x = 3; x < 25; x++) if (G.can_place(2, x, y) !== 1) return [x, y]; })()")
            await down(await btn("shop", 2)); await move(await finger(2, *path)); s = await st(); near = s["spot"]; await pic("3-snapped")
            check("over the path it snaps beside it", near and near != path and max(abs(near[0] - path[0]), abs(near[1] - path[1])) <= 2 and await pg.evaluate("s => G.can_place(2, ...s) === 1", near)); await up(); check("and is bought there", (await st())["cats"] == [[2, *near]])
            await start(); shop = await btn("shop", 3); await down(shop); await move(await finger(3, 14, 8)); await move(shop); await up(); s = await st(); check("dragged out and back to its button: put back", s["placing"] == -1 and s["n"] == 0)
            await down(shop); await move([shop[0] + 3, shop[1] + 3], steps=2); await up(); s = await st(); check("a tap that wobbles still picks it up", s["placing"] == 3 and not s["drag"])
            spot = await pg.evaluate("onScreen(mx(14.5), my(16.5))"); await tap(spot); check("then a tap shows the pink square", (await st())["preview"] == [14, 16]); await tap(spot); check("and a second tap buys", (await st())["cats"] == [[3, 14, 16]])
            await start(); await tap(await btn("shop", 0)); await drop(4, 14, 16); check("holding one cat, another can be dragged out", (await st())["cats"] == [[4, 14, 16]])
            await start("EFTD2|24|50|2323|"); await drop(2, 14, 16); s = await st(); check("not enough money: says so, buys nothing", s["n"] == 0 and s["placing"] == -1 and s["said"] == "Not Enough Money Yet.")
            await start("EFTD2|24|9000|2323|2:14:16:0:0:0:0:100"); one = (await st())["cats"]; await down(await btn("shop", 5)); await move(await finger(5, 13, 16)); await pic("4-cat-cafe"); check("a Cat Cafe lights up the cats it would help", await pg.evaluate("helpedBy(catList()).size") == 1); await up(); check("and is bought beside them", (await st())["n"] == len(one) + 1)
            await start(); await pg.evaluate("EFTD.act('play')"); await pg.wait_for_timeout(300); await drop(2, 14, 16); check("works during a round", (await st())["n"] == 1 and await pg.evaluate("G.in_round()"))
            await start(); await down(await btn("shop", 0)); await move(await finger(0, 14, 8)); await pg.evaluate("placing = -1"); await up(); s = await st(); check("the game ending in the middle of a drag buys nothing", s["n"] == 0 and not s["drag"])
            await start(); await tap(await btn("settings")); await down(shop); await move(await finger(3, 14, 8)); await up(); s = await st(); check("nothing can be dragged behind Settings", s["n"] == 0 and s["placing"] == -1); await pg.evaluate("card = null")
            if touch:
                await start(); await down(await btn("shop", 2)); await move(await finger(2, 14, 16)); await down(await btn("play"), 1); await up(1); s = await st(); check("a second finger does nothing while dragging", s["drag"] and not await pg.evaluate("G.in_round()")); await up(); check("and the cat still lands", (await st())["cats"] == [[2, 14, 16]])
                await start(); await down(await btn("shop", 0)); await move(await finger(0, 14, 8)); at.clear(); await cdp.send("Input.dispatchTouchEvent", {"type": "touchCancel", "touchPoints": []}); await pg.wait_for_timeout(60); s = await st(); check("a touch the phone cancels puts it back", s["n"] == 0 and s["placing"] == -1 and not s["drag"])
            else:
                await start(); await down(await btn("shop", 0)); await move(await finger(0, 14, 8)); await pg.mouse.down(button="right"); await pg.wait_for_timeout(50); mid = await st(); await pg.mouse.up(button="right"); await up(); s = await st()
                check("the right button puts it back", mid["placing"] == -1 and s["n"] == 0 and s["placing"] == -1 and not s["drag"] and not s["selected"]); await drop(2, 14, 16); check("and the next drag works", (await st())["n"] == 1)
            await c.close()
        await b.close()
    print("all ok" if not bad else f"{bad} BAD")
asyncio.run(main())
