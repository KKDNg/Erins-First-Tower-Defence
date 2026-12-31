#!/usr/bin/env python3
"""Moving pictures of the ten abilities, used in real rounds, with the layout grid on (his request, 28 Dec).
    python3 tools/abilities.py [OUT_DIR] [KINDS]     one GIF each, at the game's true 1X speed (default /tmp/send/abilities, all: 0,1,...,9)
Pink rings mark the two taps on the button (the first makes it glow). The page's clock is stepped by hand, so the film is smooth however slow this machine is."""
import asyncio, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from PIL import ImageDraw
from playwright.async_api import async_playwright
FPS = 15
CLOCK = "(() => { let q = [], t = 0; window.requestAnimationFrame = f => q.push(f); window.step = n => { while (n--) { t += 1000 / 60; const r = q; q = []; r.forEach(f => f(t)); } }; })()"
TEAM = "0:4:11:4:0:0:0:3000;1:3:8:4:0:0:0:3000;2:20:14:0:0:4:0:3000;3:5:5:0:4:0:0:5000;4:14:5:0:0:4:0:5000;4:0:0:0:0:4:0:5000;5:7:6:4:2:0:0:5000;6:20:7:0:0:4:0:5000;7:16:8:4:0:2:0:5000;8:8:10:0:0:4:0:5000;9:27:7:4:0:0:0:9000"
# name, round, seconds before the film starts, seconds filmed after the tap
FILMS = [("Juggernaut Hairball", 58, 14, 10.5), ("Full Moon Surge", 58, 14, 11), ("The V Word", 58, 14, 6), ("Blimp Buster", 61, 14, 7), ("Accept All Cookies", 58, 14, 6),
         ("Nine Lives", 58, 14, 9), ("Weighted Blanket", 49, 9, 10), ("Mahapadma", 58, 14, 7), ("Amaterasu", 61, 10, 11), ("Solar Flare", 58, 14, 9.5),
         ("Weighted Blanket Camo", 43, 9, 10, 6), ("Weighted Blanket Fortified", 61, 12, 10, 6)]   # a 5th number: which ability to tap, when it is not the film's own number (10 and 11: the blanket on rounds with camo and fortified bloons)
async def main(out, kinds):
    os.makedirs(out, exist_ok=True); port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for k in kinds:
            name, rnd, wait, secs, *ab = FILMS[k]; secs = float(os.environ.get('SECS', secs));   # SECS=34 films longer (to see how long a mark on the ground lasts)
            k = ab[0] if ab else k; pg = await b.new_page(viewport={"width": 832, "height": 427}, device_scale_factor=1.25); pg.on("pageerror", lambda e: print("ERR", e))
            await pg.add_init_script(CLOCK); await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD", polling=100); await pg.evaluate("document.fonts.ready.then(() => step(5))")
            await pg.evaluate("([s, n]) => { localStorage.clear(); EFTD.startGame(s); EFTD.set({roundCard: false, speed: 0}); step(2); EFTD.act('play'); step(n); }", [f"EFTD2|{rnd - 1}|60120|2323|{TEAM}", int(wait * 60)])
            x, y = await pg.evaluate("k => { const h = EFTD.hits().find(h => h[4] === 'ability' && h[5] === k); return onScreen(h[0] + h[2] / 2, h[1] + h[3] / 2); }", k)
            gif = os.path.join(out, name + ".gif"); ff = None; before, first = FPS * 2, FPS   # the frames of the second and the first tap
            for f in range(before + int(secs * FPS)):
                if f in (first, before): await pg.mouse.click(x, y)
                await pg.evaluate("step(4)"); im = await ruler.grab(pg)
                n = first if f < first + 2 else before
                if n - 7 <= f < n + 2:
                    m = im.height - round(427 * 1.25); r = 30 - 1.6 * min(n - f, 7) if f < n else 34 + 4 * (f - n); d = ImageDraw.Draw(im); cx, cy = x * 1.25 + m, y * 1.25 + m
                    d.ellipse((cx - r, cy - r, cx + r, cy + r), outline="#D81B78", width=5)
                if ff is None: ff = subprocess.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{im.width}x{im.height}", "-r", str(FPS), "-i", "-", "-vf", "split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle", "-loop", "0", gif], stdin=subprocess.PIPE)
                ff.stdin.write(im.tobytes())
            ff.stdin.close(); ff.wait(); print(name, f"{os.path.getsize(gif) / 1e6:.1f} MB", await pg.evaluate("[EFTD.G.lives(), ...floats(EFTD.G.abilities()).slice(%d, %d)]" % (k * 5, k * 5 + 3)), flush=True); await pg.close()
        await b.close()
if __name__ == "__main__": asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "/tmp/send/abilities", [int(n) for n in sys.argv[2].split(",")] if len(sys.argv) > 2 else range(10)))
