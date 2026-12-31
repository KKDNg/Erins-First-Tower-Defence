#!/usr/bin/env python3
"""Moving picture of the win celebration after round 100 (animation 1 of 5, 31 Dec), with the layout grid on.
    python3 tools/cheer.py [OUT_DIR]     Cheer.gif and a few stills (default /tmp/send/cheer)
Plays the Mage Cat's round 100 from tools/solo_saves.txt at top speed, then films the cheer at the game's true speed (the page's clock is stepped by hand)."""
import asyncio, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from playwright.async_api import async_playwright
FPS = 15
CLOCK = "(() => { let q = [], t = 0; window.requestAnimationFrame = f => q.push(f); window.step = n => { while (n--) { t += 1000 / 60; const r = q; q = []; r.forEach(f => f(t)); } }; })()"
async def main(out):
    os.makedirs(out, exist_ok=True); port = shots.serve(); save = [l.split(" ", 2)[2].strip() for l in open(os.path.join(os.path.dirname(__file__), "solo_saves.txt")) if l.startswith("Mage")][0]
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 832, "height": 427}, device_scale_factor=1.25); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.add_init_script(CLOCK); await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD", polling=100); await pg.evaluate("document.fonts.ready.then(() => step(2))")
        await pg.evaluate("([s]) => { localStorage.clear(); EFTD.startGame(s); EFTD.set({roundCard: false, speed: 6}); step(2); EFTD.act('play'); }", [save])
        for _ in range(4000):
            await pg.evaluate("step(30)")
            if await pg.evaluate("cheer !== null"): break
        else: print("no win"); return
        print("won, lives", await pg.evaluate("EFTD.G.lives()"))
        gif = os.path.join(out, "Cheer.gif"); ff = None
        for f in range(int(5.6 * FPS)):
            await pg.evaluate("step(4)"); im = await ruler.grab(pg)
            if f in (3, 15, 30, 50): im.save(os.path.join(out, f"cheer_{f:02d}.png"))
            if ff is None: ff = subprocess.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{im.width}x{im.height}", "-r", str(FPS), "-i", "-", "-vf", "split[a][b];[a]palettegen[p];[b][p]paletteuse", gif], stdin=subprocess.PIPE)
            ff.stdin.write(im.tobytes())
        ff.stdin.close(); ff.wait(); print(os.path.getsize(gif) / 1e6, "MB", await pg.evaluate("EFTD.state().card"))
        await b.close()
if __name__ == "__main__": asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "/tmp/send/cheer"))
