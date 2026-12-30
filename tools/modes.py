#!/usr/bin/env python3
"""The five modes: plays through them with real taps (New Game card, start values, prices, saves, restart, Best Runs of each mode) on 4 screens, and takes the pictures.
    python3 tools/modes.py        pictures: /tmp/send/Modes *.png"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from playwright.async_api import async_playwright
WANT = [("Erin Mode", 2323, 2323), ("Easy Mode", 2000, 1000), ("Normal Mode", 1500, 500), ("Hard Mode", 1000, 250), ("Challenge Mode", 500, 1)]
bad = []
def check(what, ok):
    if not ok: bad.append(what); print("BAD", what)
async def main():
    port = shots.serve(); os.makedirs("/tmp/send", exist_ok=True)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for name, w, h, mob in (("phone", 844, 390, 1), ("upright", 390, 844, 1), ("desktop", 1280, 800, 0), ("pane", 760, 900, 0)):
            c = await b.new_context(viewport={"width": w, "height": h}, device_scale_factor=2, has_touch=bool(mob), is_mobile=bool(mob)); pg = await c.new_page(); pg.on("pageerror", lambda e: (bad.append(str(e)), print("ERR", e)))
            await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready; prefs.full = false"); ev = pg.evaluate
            async def tap(a, arg=None):
                await pg.wait_for_timeout(120)
                at = await ev("([a, g]) => { const h = EFTD.hits().find(h => h[4] === a && (g === null || h[5] === g)); return h && onScreen(h[0] + h[2] / 2, h[1] + h[3] / 2); }", [a, arg])
                check(f"{name}: a {a} {arg} button", at)
                if at: await (pg.touchscreen.tap(*at) if mob else pg.mouse.click(*at))
                await pg.wait_for_timeout(120)
            async def pic(what):
                await pg.wait_for_timeout(300)
                if name == "desktop": (await ruler.grab(pg)).save(f"/tmp/send/Modes {what}.png")
                if name == "phone": await pg.screenshot(path=f"/tmp/modes-phone-{what}.png")
            now = "[G.mode(), G.money(), G.lives(), G.rounds_played(), EFTD.state().screen, EFTD.state().card]"
            await ev("localStorage.clear(); EFTD.act('home')"); await tap("new"); await pic("New Game")
            await tap("close"); check(f"{name}: the cross goes back", (await ev(now))[4:] == ["menu", None])
            await tap("settings"); await pic("Settings From The Menu"); await tap("close"); check(f"{name}: the cross closes the menu's Settings", (await ev(now))[4:] == ["menu", None])
            top = []
            for i, (mode, money, lives) in enumerate(WANT):
                await tap("new"); await tap("mode", (i + 1) % 5); await tap("mode", i); s = await ev(now); check(f"{name}: one tap on {mode} only makes it glow {s}", s[4:] == ["menu", "modes"] and await ev("pickMode") == i)
                if i == 1: await pic("New Game Glowing")
                await tap("close"); await tap("new"); check(f"{name}: closing the card forgets it", await ev("pickMode") == -1); await tap("mode", i); await tap("mode", i); s = await ev(now); check(f"{name}: {mode} starts {s}", s[:5] == [i, money, lives, 0, "game"] and await ev("modeName(G.mode())") == mode)
                top.append(await ev("(() => { G.load_save(sendText(text(G.save_text()).split('|').map((v, i) => i === 2 ? 50000 : v).join('|'))); let id = 0; for (let x = 0; x < 30 && !id; x++) id = G.place(0, x, 4); const v = [floats(G.cat_card(id))[12]]; for (let t = 0; t < 4; t++) { const m = G.money(); G.upgrade(id, 3); v.push(m - G.money()); } return v; })()"))
                # one round without cats: some lives go, or the game is over
                await ev(f"startGame(null, {i}); roundCard = false; EFTD.act('play'); G.advance(400000)"); await pg.wait_for_timeout(300); s = await ev(now)
                if mode == "Challenge Mode": check(f"{name}: one bloon ends Challenge Mode {s}", s[5] == "over")
                else:
                    check(f"{name}: {mode} goes on {s}", s[3] == 1 and 0 < s[2] < lives)
                    await tap("settings"); await tap("close"); check(f"{name}: the cross closes Settings", (await ev(now))[4:] == ["game", None]); await tap("settings")
                    if i == 0: await pic("Settings In A Game")
                    await tap("restart"); await tap("restart"); s = await ev(now); check(f"{name}: restart keeps {mode} {s}", s[:4] == [i, money, lives, 0])
                    await ev("roundCard = false; EFTD.act('play'); G.advance(400000)"); await pg.wait_for_timeout(300); await ev("EFTD.act('home')"); await pg.wait_for_timeout(150)
                    if i == 3: await pic("Main Menu")
                    await pg.reload(); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await ev("prefs.full = false"); await tap("continue"); s = await ev(now); check(f"{name}: Continue keeps {mode} {s}", s[0] == i and s[3] == 1)
                # a game that ends in round 30: its Best Runs only
                await ev(f"startGame('EFTD2{':' + str(i) if i else ''}|{29 + i}|{100 + i}|1|'); EFTD.act('play'); G.advance(400000)"); await pg.wait_for_timeout(300); s = await ev(now); check(f"{name}: over in {mode} {s}", s[5] == "over")
                if i == 3: await pic("Game Over")
                await tap("again"); s = await ev(now); check(f"{name}: play again keeps {mode} {s}", s[:4] == [i, money, lives, 0] and s[4] == "game"); await ev("EFTD.act('home')")
            check(f"{name}: prices rise from mode to mode {top}", all(x[t] <= y[t] for x, y in zip(top, top[1:]) for t in range(5)))
            await tap("best"); await pic("Best Runs Which Mode"); runs = []
            for i in range(5):
                await tap("bestMode", i); check(f"{name}: one tap in Best Runs only picks {i}", (await ev(now))[5] == "bests" and await ev("pickMode") == i)
                if i == 3: await pic("Best Runs Which Mode Tapped")
                await tap("bestMode", i); runs.append([await ev("bestMode"), await ev("readBest(bestMode).map(r => r.round)")]); (await pic("Best Runs") if i == 3 else None); await tap("best")
            check(f"{name}: each mode has its own Best Runs {runs}", sorted(r[0] for r in runs) == [0, 1, 2, 3, 4] and all(r[1] == [29 + r[0]] for r in runs)); await tap("close")
            # runs and a save from before there were modes
            await ev("localStorage.setItem('eftd-v2-best', JSON.stringify([{round: 61, lives: 40, money: 5, setup: 'EFTD2|60|5|40|', map: 2}])); localStorage.setItem('eftd-v2-save', 'EFTD2|60|5|40|'); EFTD.act('home')"); await tap("best")
            check(f"{name}: old Best Runs are Erin Mode's", await ev("[readBest(0).length, readBest(1).length]") == [1, 0]); await tap("close"); await tap("continue"); check(f"{name}: an old save is Erin Mode", (await ev(now))[:4] == [0, 5, 40, 60])
            print(name, "done", top); await c.close()
        await b.close()
    print("all ok" if not bad else f"{len(bad)} BAD"); sys.exit(bool(bad))
asyncio.run(main())
