#!/usr/bin/env python3
"""Screenshots of the web game (web/) with the layout grid on.

    python3 tools/shots.py [--out DIR] [scene ...]

Serves web/ on a local port, opens the page in Chrome (Playwright) at 1140x660,
and saves one PNG per scene. With no scene names it takes them all; --list shows them.
Page errors are printed at the end. Needs: pip install playwright, and Chrome.
"""
import argparse, asyncio, functools, http.server, os, sys, threading
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler
from playwright.async_api import async_playwright

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "web", "2")
BEST = "[{round:88,lives:2101,money:51234,setup:'EFTD2|87|3000|2101|0:9:3:2:0:1:0:500;7:14:8:0:2:3:1:3000'}]"

def place(kinds, ups=0):
    """JS: place one of each kind on the first free spots, each upgraded `ups` times on path 1."""
    return f"""(()=>{{const G=EFTD.G, ids=[]; for(const k of {kinds}){{ let done=false;
      for(let y=2;y<16&&!done;y++)for(let x=8;x<28&&!done;x++) if(G.can_place(k,x,y)){{ const id=G.place(k,x,y); for(let i=0;i<{ups};i++) G.upgrade(id,1); ids.push(id); done=true; }} }} return ids; }})()"""

# name -> list of steps: ("js", code) runs code, ("wait", ms) waits
SCENES = {
    "home": [("js", "localStorage.setItem('eftd-v2-save','EFTD2|6|800|2323|'); EFTD.act('home')")],
    "home-settings": [("js", "EFTD.act('home'); EFTD.act('settings')")],
    "best-runs": [("js", f"localStorage.setItem('eftd-v2-best', JSON.stringify({BEST})); EFTD.act('home'); EFTD.act('best'); EFTD.act('bestMode', 0); EFTD.act('bestMode', 0)")],
    "round-card": [("js", "EFTD.startGame('EFTD2|0|2323|2323|')")],
    "round-card-fish": [("js", "EFTD.startGame('EFTD2|60|1000|2323|')")],
    "shop-card": [("js", "EFTD.startGame('EFTD2|0|2323|2323|'); EFTD.act('shop', 0)")],
    "cat-card": [("js", "EFTD.startGame('EFTD2|0|2323|2323|')"), ("js", f"EFTD.set({{selected: {place('[0]')}[0], roundCard: false}})")],
    "upgrade-pending": [("js", "EFTD.startGame('EFTD2|0|2323|2323|')"), ("js", f"EFTD.set({{selected: {place('[0]')}[0], roundCard: false, pending: 1}})")],
    "village-card": [("js", "EFTD.startGame('EFTD2|10|5000|2323|')"), ("js", f"EFTD.set({{selected: {place('[8]')}[0], roundCard: false}})")],
    "playing": [("js", "EFTD.startGame('EFTD2|30|20000|2323|')"), ("js", place("[2,3,0,7,5]", 2)), ("js", "EFTD.act('play')"), ("wait", 6000)],
    # what Cat Cafes made, just after a round: S&Purr 500, Moneymaker and Loyalty Card (kind 5)
    "cafe-money": [("js", "EFTD.startGame('EFTD2|30|900000|2323|')"),
                   ("js", "(()=>{const G=EFTD.G; for(const [k,x,y,t] of [[5,9,9,4],[5,18,4,3],[5,0,0,1],[5,28,11,4],[9,9,8,0],[9,18,5,0],[2,17,4,0],[2,9,10,0]]){ const id=G.place(k,x,y); if(!id) console.log('no room',x,y); for(let i=0;i<t;i++) G.upgrade(id,3); }})()"),
                   ("js", "EFTD.act('play'); EFTD.G.advance(400000)"), ("wait", 900)],
    "round-100": [("js", "EFTD.startGame('EFTD2|99|60000|2323|')")],
    "props": [("js", "EFTD.startGame('EFTD2|99|60000|2323|')"), ("js", "EFTD.act('play')"), ("wait", 5000)],
    "settings-in-game": [("js", "EFTD.startGame('EFTD2|0|2323|2323|'); EFTD.act('settings')")],
    "game-over": [("js", f"localStorage.setItem('eftd-v2-best', JSON.stringify({BEST})); EFTD.startGame('EFTD2|60|100|40|')"),
                  ("js", "EFTD.act('play'); EFTD.G.advance(400000)"), ("wait", 600)],
}

def serve():
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    handler = functools.partial(Quiet, directory=ROOT)
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv.server_address[1]

async def main(out, names):
    os.makedirs(out, exist_ok=True)
    port = serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path=os.environ.get("CHROME") or None, args=["--no-sandbox"])
        errors = []
        for name in names:
            pg = await b.new_page(viewport={"width": 1140, "height": 660}, device_scale_factor=1.5)
            pg.on("pageerror", lambda e, n=name: errors.append(f"{n}: {e}"))
            await pg.goto(f"http://127.0.0.1:{port}/")
            await pg.wait_for_function("window.EFTD", timeout=15000)
            for kind, arg in SCENES[name]:
                if kind == "js": await pg.evaluate(arg)
                else: await pg.wait_for_timeout(arg)
            await pg.wait_for_timeout(350)
            (await ruler.grab(pg)).save(os.path.join(out, f"{name}.png"))
            await pg.close()
        await b.close()
    print(f"{len(names)} screenshots in {out}")
    for e in errors: print("ERROR", e)

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default="/tmp/eftd-shots")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("scenes", nargs="*")
    a = ap.parse_args()
    if a.list: print("\n".join(SCENES)); raise SystemExit
    bad = [s for s in a.scenes if s not in SCENES]
    if bad: raise SystemExit(f"unknown scene(s): {bad}; try --list")
    asyncio.run(main(a.out, a.scenes or list(SCENES)))
