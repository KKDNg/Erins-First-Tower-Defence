#!/usr/bin/env python3
"""Everything that glows while it waits for a tap, moving: the first screen, a spot to buy, an upgrade, Sell, the game that just ended.
    python3 tools/glow.py -> /tmp/send/Glow.gif (one second, looping, layout grid on)"""
import asyncio, io, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from PIL import Image, ImageDraw, ImageFont
from playwright.async_api import async_playwright
shots.ROOT = os.path.normpath(os.path.join(shots.ROOT, ".."))
N, LOOP = 20, 1005.31   # frames, and one swell of the glow in ms (2 pi x 160)
RUNS = "[[88,2101,51234],[76,0,8120],[61,0,14093],[50,0,2412]].map(([round,lives,money])=>({round,lives,money,setup:'EFTD2|1|0|1|'}))"
UP = "EFTD.startGame('EFTD2|44|9000|2323|');(()=>{const G=EFTD.G;for(let y=8;y<16;y++)for(let x=9;x<14;x++)if(G.can_place(3,x,y)){EFTD.set({roundCard:false,selected:G.place(3,x,y),pending:3});return}})()"   # an upgrade that adds Range and Camo
SC = [("Tap Again To Buy", "EFTD.startGame('EFTD2|10|9000|2323|'); EFTD.set({roundCard:false, placing:0, preview:(()=>{for(let y=6;y<14;y++)for(let x=9;x<20;x++)if(EFTD.G.can_place(0,x,y))return [x,y]})()})", (4, 6, 14)),
      ("Tap Again To Upgrade", "EFTD.startGame('EFTD2|10|9000|2323|0:3:3:0:0:0:0:100'); EFTD.set({roundCard:false, selected:EFTD.G.cat_at(3,3), pending:2})", (15, 10, 15)),
      ("Tap Again To Sell", "EFTD.set({pending:-1})", (17, 3, 13)),
      ("The Game That Just Ended", f"localStorage.setItem('eftd-v2-best',JSON.stringify({RUNS}));EFTD.startGame('EFTD2|60|1587|40|');EFTD.act('play');EFTD.G.advance(400000)", (6, 10, 19)), ("Upgrade", UP, None)]
FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 19)
async def main():
    port = shots.serve(); got = []
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1155, "height": 700}); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_timeout(600); fr = []
        for i in range(N):
            await pg.evaluate("t => document.getAnimations().forEach(a => { a.pause(); a.currentTime = t; })", i * 1000 / N); fr.append(await ruler.grab(pg))
        got.append(("Choosing A Game", fr))
        await pg.goto(f"http://127.0.0.1:{port}/2/index.html"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        for name, js, at in SC:
            await pg.evaluate(js); await pg.wait_for_timeout(1500 if "Ended" in name else 400)
            t0 = await pg.evaluate("(() => { window.raf = window.requestAnimationFrame; window.requestAnimationFrame = () => 0; return now; })()"); t0 = (int(t0 / LOOP) + 2) * LOOP; fr = []
            for i in range(N):
                await pg.evaluate("t => frame(t)", t0 + i * LOOP / N); fr.append(await ruler.grab(pg, at and (at[0], at[1], at[0] + at[2], at[1] + round(at[2] * 0.6))))
            got.append((name, fr)); await pg.evaluate("window.requestAnimationFrame = window.raf; requestAnimationFrame(frame)")
        await b.close()
    def film(out): subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-framerate", "20", "-i", "/tmp/glowf/%02d.png", "-filter_complex", "split[a][b];[a]palettegen=stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4", "-loop", "0", out], check=True)
    os.makedirs("/tmp/glowf", exist_ok=True); os.makedirs("/tmp/send", exist_ok=True)
    for i, im in enumerate(got.pop()[1]): im.save(f"/tmp/glowf/{i:02d}.png")
    film("/tmp/send/Upgrade Glow.gif")
    g, cap, w = 14, 32, 500
    size = [(2 * w + g, round((2 * w + g) * got[0][1][0].height / got[0][1][0].width))] + [(w, 0)] * 4; h0 = size[0][1]; h = max(round(w * fr[0].height / fr[0].width) for _, fr in got[1:])
    at = [(g, g)] + [(g + i % 2 * (w + g), g + h0 + cap + g + i // 2 * (h + cap + g)) for i in range(4)]
    for i in range(N):
        im = Image.new("RGB", (2 * w + 3 * g, h0 + 2 * h + 3 * cap + 4 * g), "#E6ECDD"); d = ImageDraw.Draw(im)
        for (name, fr), (x, y), s in zip(got, at, size):
            d.text((x, y + 4), name, font=FONT, fill="#2C2C2A"); im.paste(fr[i].resize((s[0], round(s[0] * fr[i].height / fr[i].width)), Image.LANCZOS), (x, y + cap))
        im.save(f"/tmp/glowf/{i:02d}.png")
    film("/tmp/send/Glow.gif")
asyncio.run(main())
