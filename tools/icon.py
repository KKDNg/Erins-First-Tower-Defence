#!/usr/bin/env python3
"""The home screen icon (his pick "A", 28 Dec): Dart Cat's face, big and in the middle, on Light Mint, drawn by game 2's own code.
    python3 tools/icon.py          writes web/icons and a picture of how a phone shows it (/tmp/send/Home Screen Icon.png)"""
import asyncio, base64, io, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from PIL import Image, ImageDraw
from playwright.async_api import async_playwright
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "web", "icons"); N = 1024
DRAW = """N => { window.requestAnimationFrame = () => 0; const c = document.createElement("canvas"); c.width = c.height = N; const keep = ctx, was = ell; ctx = c.getContext("2d");
  ctx.fillStyle = MINT; ctx.fillRect(0, 0, N, N);
  const s = N * 0.76 / 31.2;   // the face is 31.2 units tall with its outline, ears included, from -18.6 to 12.6
  let first = 2; ell = (...a) => { if (first-- > 0) return; was(...a); };   // no shadow and no body: only the face
  drawCat(N / 2, N / 2 + 3 * s, s, DART, [0, 0, 0]); ell = was; ctx = keep; return c.toDataURL("image/png"); }"""
async def main():
    port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        im = Image.open(io.BytesIO(base64.b64decode((await pg.evaluate(DRAW, N)).split(",")[1]))).convert("RGB"); await b.close()
    for f, n in (("apple-touch-icon", 180), ("icon-192", 192), ("icon-512", 512)): im.resize((n, n), Image.LANCZOS).save(f"{OUT}/{f}.png")
    os.makedirs("/tmp/send", exist_ok=True); r = Image.new("L", (N, N), 0); ImageDraw.Draw(r).rounded_rectangle((0, 0, N - 1, N - 1), int(N * 0.225), fill=255)
    s = Image.new("RGB", (960, 620), "#EDEFF2"); x = 60
    for n in (480, 180, 60): s.paste(im.resize((n, n), Image.LANCZOS), (x, 550 - n), r.resize((n, n), Image.LANCZOS)); x += n + 60
    s.save("/tmp/send/Home Screen Icon.png")
asyncio.run(main())
