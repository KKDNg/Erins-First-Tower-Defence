#!/usr/bin/env python3
"""Moving picture of a Fish Blimp popping in a real round (animation 2 of 5, 31 Dec), with the layout grid on.
    python3 tools/blimp_pop.py [OUT_DIR] [ROUND]     Blimp Pop.gif and stills (default /tmp/send/blimp 55)
Plays the round at top speed until the first shell breaks, then films 3.5 s at the game's true speed (the page's clock is stepped by hand)."""
import asyncio, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from playwright.async_api import async_playwright
FPS = 15
CLOCK = "(() => { let q = [], t = 0; window.requestAnimationFrame = f => q.push(f); window.step = n => { while (n--) { t += 1000 / 60; const r = q; q = []; r.forEach(f => f(t)); } }; })()"
FULL = "0:4:11:4:0:0:0:3000;1:3:8:4:0:0:0:3000;2:20:14:0:0:4:0:3000;3:5:5:0:4:0:0:5000;4:14:5:0:0:4:0:5000;4:0:0:0:0:4:0:5000;5:7:6:4:2:0:0:5000;6:20:7:0:0:4:0:5000;7:16:8:4:0:2:0:5000;8:8:10:0:0:4:0:5000;9:27:7:4:0:0:0:9000"
TEAM = "3:5:5:0:4:0:0:5000;4:14:5:0:0:4:0:5000;4:8:8:0:0:4:0:5000"   # a clean stage: a Cannon Cat and two Sniper Cookies, so the pop can be seen
async def main(out, rnd):
    os.makedirs(out, exist_ok=True); port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 832, "height": 427}, device_scale_factor=3); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.add_init_script(CLOCK); await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD", polling=100); await pg.evaluate("document.fonts.ready.then(() => step(2))")
        await pg.evaluate("([s]) => { localStorage.clear(); EFTD.startGame(s); EFTD.set({roundCard: false, speed: 0}); step(2); EFTD.act('play'); }", [f"EFTD2|{rnd - 1}|60120|2323|{TEAM}"])
        for _ in range(3000):
            await pg.evaluate("step(3)")
            if await pg.evaluate("bursts.length > 0"): break
        else: print("no pop"); return
        bx, by = await pg.evaluate("[bursts[0].x, bursts[0].y]"); box = (max(1, bx + 3 - 7), max(1, by + 3 - 4.5), min(40, bx + 3 + 7), min(21, by + 3 + 4.5)); print("burst at", bx, by)
        gif = os.path.join(out, "Blimp Pop.gif"); ff = None
        for f in range(int(3.5 * FPS)):
            await pg.evaluate("step(4)"); im = await ruler.grab(pg, box)
            if f in (1, 3, 6, 10, 20, 40): im.save(os.path.join(out, f"pop_{f:02d}.png"))
            if ff is None: ff = subprocess.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{im.width}x{im.height}", "-r", str(FPS), "-i", "-", "-vf", "split[a][b];[a]palettegen[p];[b][p]paletteuse", gif], stdin=subprocess.PIPE)
            ff.stdin.write(im.tobytes())
        ff.stdin.close(); ff.wait(); print(os.path.getsize(gif) / 1e6, "MB bursts", await pg.evaluate("bursts.length"), "lying", await pg.evaluate("scrapLayer.list.length"))
        # the scraps stay on the ground until the round ends, then fade (his idea, 31 Dec)
        for _ in range(4000):
            await pg.evaluate("step(30)")
            if not await pg.evaluate("EFTD.G.in_round()"): break
        print("round over; lying", await pg.evaluate("scrapLayer.list.length"), "sweep", await pg.evaluate("scrapLayer.sweep > 0"))
        (await ruler.grab(pg, box)).save(os.path.join(out, "round_end.png")); await pg.evaluate("step(70)"); (await ruler.grab(pg, box)).save(os.path.join(out, "fading.png")); await pg.evaluate("step(120)")
        print("after the fade; lying", await pg.evaluate("scrapLayer.list.length"), "sweep", await pg.evaluate("scrapLayer.sweep"))
        await b.close()
if __name__ == "__main__": asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "/tmp/send/blimp", int(sys.argv[2]) if len(sys.argv) > 2 else 55))
