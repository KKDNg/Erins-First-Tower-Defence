#!/usr/bin/env python3
"""Pictures of upgrade looks, drawn by the real page with the layout grid on.
    python3 tools/looks.py OUT_DIR Dart Mage Tack     one PNG per cat: each path's tier 3 and 4, big and at game size"""
import asyncio, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
KINDS = ["Dart", "Mage", "Tack", "Cannon", "Sniper", "Cafe", "Glue", "Ice", "Ninja", "Super"]
UPS = [l.rstrip("\n").split("|") for l in open("data/v2/upgrades.csv") if "|" in l and l[0] != "#"]
JS = """([k,name,L,size])=>{ U=Math.min(W/34,H/19);OX=(W-U*34)/2;OY=(H-U*19)/2; window.draw=function(dt){ ctx.setTransform(DPR,0,0,DPR,0,0); ctx.fillStyle="#C4FCE4"; ctx.fillRect(0,0,W,H);
 ctx.fillStyle="#B6F3D7"; for(let y=0;y<19;y++)for(let x=y%2;x<34;x+=2)ctx.fillRect(gx(x),gy(y),U+.5,U+.5);
 rbox(...cell(0,0,34,1),0,PAPER,null); txt(name+" Upgrades",gx(17),gy(.5),U*.7,INK,"center",true);
 L.forEach(([n,t],i)=>{const c=i%4,r=Math.floor(i/4),x=1+c*8,y=1+r*9; rbox(...cell(x,y+8,8,1),4,PAPER,EDGE,1); txt(n,gx(x+4),gy(y+8.5),U*.5,INK,"center",true,U*7.6);
  if(t) drawCat(gx(x+4),gy(y+4.5),U*7/56,k,t); else L.filter((_,j)=>j%4).forEach(([,q],j)=>{const nn=tileOf(k); drawCat(gx(x+1.6+(j%3)*2.4),gy(y+2.6+Math.floor(j/3)*3),U*nn/44,k,q);}); });
 drawGrid(); } }"""
async def main(out, names):
    os.makedirs(out, exist_ok=True); port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1156, "height": 646}, device_scale_factor=2)
        pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        for n in names:
            k = KINDS.index(n); up = lambda q, t: next(u[-1] for u in UPS if u[0] == n and u[1] == str(q) and u[2] == str(t))
            L = [("No Upgrades", [0, 0, 0])] + [(f"{up(q, 3)} (Tier 3)", [3 * (q == i) for i in (1, 2, 3)]) for q in (1, 2, 3)]
            L += [("In The Game", None)] + [(f"{up(q, 4)} (Tier 4)", [4 * (q == i) for i in (1, 2, 3)]) for q in (1, 2, 3)]
            await pg.evaluate(JS, [k, n + (" Cookie" if n == "Sniper" else " Cat"), L, 0]); await pg.wait_for_timeout(450)
            await pg.screenshot(path=f"{out}/{n} Cat Upgrades.png")
        await b.close()
asyncio.run(main(sys.argv[1], sys.argv[2:]))
