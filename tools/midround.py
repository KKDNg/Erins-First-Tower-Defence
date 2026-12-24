#!/usr/bin/env python3
"""A busy moment in the middle of a round at 1X, 2X, 4X and 8X, filmed at true speed with the layout grid on (phone shape).
    python3 tools/midround.py [OUT_DIR] [ROUND]      writes "Mid Round 1X.png", 2X, 4X and 8X, and "Mid Round At Every Speed.mp4" (default /tmp/send, 62)
The page's clock is stepped by hand, so the film is smooth however slow this machine is; it says nothing about smoothness on a phone."""
import asyncio, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
CLOCK = "(() => { let q = [], t = 0; window.requestAnimationFrame = f => q.push(f); window.step = n => { while (n--) { t += 1000 / 60; const r = q; q = []; r.forEach(f => f(t)); } }; })()"
# cat, path, tier: a mixed team, each placed on the free grass nearest the start with the path beside it
TEAM = [(0, 1, 3), (7, 1, 2), (2, 1, 3), (1, 2, 3), (3, 1, 3), (5, 1, 2), (0, 2, 3), (6, 1, 2), (8, 1, 3), (4, 1, 3), (9, 1, 2), (2, 2, 3), (1, 1, 3), (3, 2, 3), (8, 2, 3), (9, 2, 2), (4, 2, 3), (0, 3, 3)]
SETUP = """([round, team]) => { EFTD.startGame(`EFTD2|${round - 1}|999999|2323|`); const G = EFTD.G; EFTD.set({roundCard: false}); let n = 0;
  const spots = []; for (let c = 2; c < 20; c++) for (let r = 2; r < 15; r++) spots.push([c, r]);
  let i = 0; for (const [k, path, tier] of team) for (; i < spots.length; i += 1) { const id = G.place(k, ...spots[i]); if (catList().some(c => c.id === id)) { for (let j = 0; j < tier; j++) G.upgrade(id, path); n++; i += 5; break; } }
  EFTD.act('play'); return n; }"""
async def main(out, rnd):
    os.makedirs(out, exist_ok=True); port = shots.serve(); mp4 = os.path.join(out, "Mid Round At Every Speed.mp4")
    ff = subprocess.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "image2pipe", "-framerate", "30", "-c:v", "mjpeg", "-i", "-", "-vf", "scale=1464:-2", "-c:v", "libx264", "-crf", "21", "-pix_fmt", "yuv420p", "-movflags", "+faststart", mp4], stdin=subprocess.PIPE)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 915, "height": 412}, device_scale_factor=2); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.add_init_script(CLOCK); await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_function("window.EFTD", polling=100); await pg.evaluate("document.fonts.ready.then(() => step(5))")
        print("cats:", await pg.evaluate(SETUP, [rnd, TEAM])); await pg.evaluate("step(400)")
        for name, frames in (("1X", 240), ("2X", 180), ("4X", 105), ("8X", 104)):
            if name == "8X": await pg.evaluate(SETUP, [rnd, TEAM]); await pg.evaluate("for (let i = 0; i < 3; i++) EFTD.act('play'); step(50)")   # from the start again, or the round would be over
            for f in range(frames):
                await pg.evaluate("step(2)"); ff.stdin.write(await pg.screenshot(type="jpeg", quality=90))
                if f == (40 if name == '8X' else 100): await pg.screenshot(path=os.path.join(out, f"Mid Round {name}.png")); print(name, await pg.evaluate("[EFTD.G.in_round(), EFTD.G.lives(), SPEEDS[speed]]"))
            print("end", await pg.evaluate("[EFTD.G.in_round(), EFTD.G.lives()]")); await pg.evaluate("EFTD.act('play')")
        await b.close()
    ff.stdin.close(); ff.wait()
asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "/tmp/send", int(sys.argv[2]) if len(sys.argv) > 2 else 62))
