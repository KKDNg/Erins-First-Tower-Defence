#!/usr/bin/env python3
"""Everything that glows while it waits for a tap, moving: the first screen, a spot to buy, an upgrade, Sell, the game that just ended.
    python3 tools/glow.py -> /tmp/send/Glow.gif (one second, looping, layout grid on)"""
import asyncio, io, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from PIL import Image, ImageDraw, ImageFont
from playwright.async_api import async_playwright
shots.ROOT = os.path.normpath(os.path.join(shots.ROOT, ".."))
N, LOOP = 20, 1005.31   # frames, and one swell of the glow in ms (2 pi x 160)
RUNS = "[[88,2101,51234],[76,0,8120],[61,0,14093],[50,0,2412]].map(([round,lives,money])=>({round,lives,money,setup:'EFTD2|1|0|1|'}))"
SC = [("Tap Again To Buy", "EFTD.startGame('EFTD2|10|9000|2323|'); EFTD.set({roundCard:false, placing:0, preview:(()=>{for(let y=6;y<14;y++)for(let x=9;x<20;x++)if(EFTD.G.can_place(0,x,y))return [x,y]})()})", (4, 5, 14)),
      ("Tap Again To Upgrade", "EFTD.startGame('EFTD2|10|9000|2323|0:3:3:0:0:0:0:100'); EFTD.set({roundCard:false, selected:EFTD.G.cat_at(3,3), pending:2})", (15, 8, 16)),
      ("Tap Again To Sell", "EFTD.set({pending:-1})", (15, 1, 16)),
      ("The Game That Just Ended", f"localStorage.setItem('eftd-v2-best',JSON.stringify({RUNS}));EFTD.startGame('EFTD2|60|1587|40|');EFTD.act('play');EFTD.G.advance(400000)", (5, 7, 19))]
FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 19)
async def main():
    port = shots.serve(); got = []
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1155, "height": 700}); pg.on("pageerror", lambda e: print("ERR", e))
        shot = lambda clip: pg.screenshot(clip=clip)
        await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_timeout(600); fr = []
        for i in range(N):
            await pg.evaluate("t => document.getAnimations().forEach(a => { a.pause(); a.currentTime = t; })", i * 1000 / N); fr.append(await shot({"x": 0, "y": 0, "width": 1155, "height": 700}))
        got.append(("Choosing A Game", fr))
        await pg.goto(f"http://127.0.0.1:{port}/2/index.html?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        for name, js, (c, r, w) in SC:
            await pg.evaluate(js); await pg.wait_for_timeout(1500 if "Ended" in name else 400)
            x, y, x2 = await pg.evaluate(f"(() => {{ const a = onScreen(EFTD.gx({c}), EFTD.gy({r})), b = onScreen(EFTD.gx({c + w}), 0); return [a[0], a[1], b[0]]; }})()")
            t0 = await pg.evaluate("(() => { window.raf = window.requestAnimationFrame; window.requestAnimationFrame = () => 0; return now; })()"); t0 = (int(t0 / LOOP) + 2) * LOOP; fr = []
            for i in range(N):
                await pg.evaluate("t => frame(t)", t0 + i * LOOP / N); fr.append(await shot({"x": x, "y": y, "width": x2 - x, "height": (x2 - x) * 0.6}))
            got.append((name, fr)); await pg.evaluate("window.requestAnimationFrame = window.raf; requestAnimationFrame(frame)")
        await b.close()
    os.makedirs("/tmp/glowf", exist_ok=True); os.makedirs("/tmp/send", exist_ok=True); g, cap, w = 14, 32, 500
    size = [(2 * w + g, int((2 * w + g) * 700 / 1155))] + [(w, int(w * 0.6))] * 4; h0 = size[0][1]; h = size[1][1]
    at = [(g, g)] + [(g + i % 2 * (w + g), g + h0 + cap + g + i // 2 * (h + cap + g)) for i in range(4)]
    for i in range(N):
        im = Image.new("RGB", (2 * w + 3 * g, h0 + 2 * h + 3 * cap + 4 * g), "#E6ECDD"); d = ImageDraw.Draw(im)
        for (name, fr), (x, y), s in zip(got, at, size):
            d.text((x, y + 4), name, font=FONT, fill="#2C2C2A"); im.paste(Image.open(io.BytesIO(fr[i])).convert("RGB").resize(s, Image.LANCZOS), (x, y + cap))
        im.save(f"/tmp/glowf/{i:02d}.png")
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-framerate", "20", "-i", "/tmp/glowf/%02d.png", "-filter_complex", "split[a][b];[a]palettegen=stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4", "-loop", "0", "/tmp/send/Glow.gif"], check=True)
asyncio.run(main())
