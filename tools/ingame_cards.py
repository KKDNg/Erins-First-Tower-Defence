#!/usr/bin/env python3
"""Cards as they appear in the game, full screen with the layout grid: a new bloon, a new property, a cat's stats, and the longest upgrade description.
    python3 tools/ingame_cards.py -> /tmp/send/In-Game *.png"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from playwright.async_api import async_playwright
TEAM = "for(const [k,x,y,t] of [[0,9,5,[2,0,1]],[2,8,11,[2,1,0]],[7,3,11,[1,0,0]],[4,1,1,[1,2,0]],[6,3,6,[0,1,0]]]){let b=null;for(let j=0;j<17;j++)for(let i=0;i<29;i++)if(G.can_place(k,i,j)){const d=(i-x)**2+(j-y)**2;if(!b||d<b[0])b=[d,i,j]}const id=G.place(k,b[1],b[2]);t.forEach((n,p)=>{for(let q=0;q<n;q++)G.upgrade(id,p+1)})}"
async def main():
    port = shots.serve(); os.makedirs("/tmp/send", exist_ok=True)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1155, "height": 700}, device_scale_factor=1.6); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready")
        async def shot(name, js): await pg.evaluate("js => new Function('G', js)(EFTD.G)", js); await pg.wait_for_timeout(500); (await ruler.grab(pg)).save(f"/tmp/send/In-Game {name}.png")
        await shot("New Bloon Card", "EFTD.startGame('EFTD2|44|9000|2323|');" + TEAM); await shot("New Property Card", "EFTD.startGame('EFTD2|47|9000|2323|');" + TEAM)
        await shot("Cat Card", "EFTD.startGame('EFTD2|44|9000|2323|');" + TEAM + "EFTD.set({roundCard:false,selected:catList().find(c=>c.k===0).id})")
        top = await pg.evaluate("""() => { const v = []; ctx.font = `400 100px ${FONT}`; for (let k = 0; k < 10; k++) for (let p = 1; p < 4; p++) for (let t = 1; t < 5; t++) { const d = text(G.up_desc(k, p, t)), [a, b] = splitDesc(d); v.push([d.length, k, p, t, text(G.up_name(k, p, t)), d, Math.max(ctx.measureText(a).width, ctx.measureText(b).width) * CARD_TEXT / 100]); } return [v.sort((a, b) => b[0] - a[0]).slice(0, 4), v.slice().sort((a, b) => b[6] - a[6]).slice(0, 3)]; }""")
        for x in top: print(*x, sep="\n")
        _, k, path, tier, *_ = top[0][0]
        await shot("Longest Description", f"EFTD.startGame('EFTD2|60|900000|2323|'); let id=0; for(let j=8;j<17&&!id;j++)for(let i=2;i<12&&!id;i++) if(G.can_place({k},i,j)) id=G.place({k},i,j); for(let q=0;q<{tier - 1};q++)G.upgrade(id,{path}); EFTD.set({{roundCard:false,selected:id}})")
        await pg.evaluate("localStorage.clear();EFTD.act('home')"); await pg.wait_for_timeout(300); await pg.screenshot(path="/tmp/m2.png")
        await b.close()
asyncio.run(main())
