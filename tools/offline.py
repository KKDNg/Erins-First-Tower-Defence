#!/usr/bin/env python3
"""Offline play (web/sw.js): both games open, start and finish a round with the internet off, saves stay, and an update takes over whole.
    python3 tools/offline.py"""
import asyncio, functools, http.server, os, re, shutil, tempfile, threading
from playwright.async_api import async_playwright
WEB = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "web")
class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass
def stamp(d, v):
    for f in ("2/index.html", "sw.js"):
        s = open(f"{d}/{f}").read(); s, n = re.subn(r'const VERSION = "[^"]*";', f'const VERSION = "{v}";', s, count=1); assert n == 1, f; open(f"{d}/{f}", "w").write(s)
async def main():
    have = {os.path.relpath(os.path.join(p, f), WEB) for p, _, fs in os.walk(WEB) for f in fs if f != "sw.js" and not f.endswith(".txt")}
    sw = open(WEB + "/sw.js").read(); listed = set(re.findall(r'"([^"\s]+\.\w+)"', sw[sw.index("const FILES"):sw.index("];")]))
    assert have == listed, f"sw.js's list is wrong: missing {have - listed}, extra {listed - have}"
    d = tempfile.mkdtemp(); top = d + "/Erins-First-Tower-Defence"; shutil.copytree(WEB, top); stamp(top, "aaaaaaa")
    make = lambda port: http.server.ThreadingHTTPServer(("127.0.0.1", port), functools.partial(Quiet, directory=d))
    s = make(0); port = s.server_address[1]; threading.Thread(target=s.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{port}/Erins-First-Tower-Defence/"
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); c = await b.new_context(viewport={"width": 844, "height": 390}); pg = await c.new_page(); errs = []
        pg.on("pageerror", lambda e: errs.append(str(e)))
        keys = lambda: pg.evaluate("caches.keys()")
        async def until(want):
            for _ in range(80):
                if await pg.evaluate("v => caches.has('eftd-'+v)", want) and await pg.evaluate("v => caches.open('eftd-'+v).then(c => c.keys()).then(k => k.length)", want) == len(listed) and await pg.evaluate("!!navigator.serviceWorker.controller"): return
                await pg.wait_for_timeout(100)
            raise SystemExit(f"{want} never arrived: {await keys()}")
        await pg.goto(base + "?offline=1"); await until("aaaaaaa"); print("one visit online:", await keys())
        s.shutdown(); s.server_close()   # the internet is off: nothing answers any more
        async def play(what):
            for n, page in ((0, ""), (1, "1/index.html"), (2, "2/index.html")):
                await pg.goto(base + page)
                if n == 0: assert await pg.evaluate("[...document.images].every(i => i.complete && i.naturalWidth > 0)"), "pictures"
                if n == 1: await pg.wait_for_function("typeof G !== 'undefined' && G && hits.length")
                if n == 2:
                    await pg.wait_for_function("window.EFTD && EFTD.hits().length"); assert await pg.evaluate("document.fonts.ready.then(() => document.fonts.check('700 20px \"Atkinson Hyperlegible Next\"'))")
                    r = await pg.evaluate("() => { EFTD.startGame('EFTD2|1|5000|2323|'); EFTD.act('play'); EFTD.G.advance(400000); return 0; }"); await pg.wait_for_timeout(400)
                    print(what, "game 2, version", await pg.evaluate("VERSION"), "save:", await pg.evaluate("localStorage.getItem('eftd-v2-save')"))
                else: print(what, ["first screen", "game 1"][n], "opens")
        await play("offline:")
        assert (await pg.evaluate("localStorage.getItem('eftd-v2-save')") or "").startswith("EFTD2|2|")
        # back online with a new version: the page open now keeps working, the next one is new, and the save is still there
        stamp(top, "bbbbbbb"); s = make(port); threading.Thread(target=s.serve_forever, daemon=True).start()
        await pg.goto(base + "?offline=1"); await until("bbbbbbb"); print("update:", await keys())
        await pg.goto(base + "2/index.html"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); assert await pg.evaluate("VERSION") == "bbbbbbb"
        assert (await pg.evaluate("localStorage.getItem('eftd-v2-save')")).startswith("EFTD2|2|"), "the save is gone"
        # a half-finished update never takes over
        stamp(top, "ccccccc"); q = open(top + "/2/index.html").read().replace('"ccccccc"', '"bbbbbbb"'); open(top + "/2/index.html", "w").write(q)
        await pg.goto(base + "?offline=1"); await pg.wait_for_timeout(1500); assert "eftd-ccccccc" not in await keys(), "a half update was kept"
        stamp(top, "ddddddd"); await pg.goto(base + "?offline=1"); await until("ddddddd"); await pg.wait_for_timeout(1000); k = await keys(); print("next update:", k); assert "eftd-aaaaaaa" not in k
        s.shutdown(); s.server_close(); await play("offline again:"); print("page errors:", errs or "none"); await b.close()
    shutil.rmtree(d)
asyncio.run(main())
