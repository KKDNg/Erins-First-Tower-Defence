#!/usr/bin/env python3
"""Checks that every line on every cat card, fits at its full size, so all cards use the same letter sizes,
and that no round comment has to shrink by more than a tenth.
    python3 tools/check_text.py      prints the lines that are too wide (none when all is well)"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
JS = r"""()=>{ const bad=[], w=(s,z,b)=>{ctx.font=`${b?700:400} ${z*100}px ${FONT}`;return ctx.measureText(s).width/100}; let n=0, widest=0;
 for(let k=0;k<10;k++)for(let p=1;p<4;p++)for(let t=1;t<5;t++){ const nm=text(G.up_name(k,p,t)), d=text(G.up_desc(k,p,t)); if(w(nm,.68,1)>10.4)bad.push(nm);
   const [fx,joke]=splitDesc(d); if(!joke)bad.push('no joke: '+d);
   for(const l of [fx,joke]){n++;const x=w(l,CARD_TEXT,0);widest=Math.max(widest,x);if(x>14.5)bad.push(x.toFixed(1)+' '+nm+': '+l);} }
 for(let r=1;r<=100;r++){n++;const x=w(text(G.comment(r)),.55,0);if(x>(MAP_C-1.4)*1.12)bad.push(x.toFixed(1)+' round '+r);} return [n,widest.toFixed(2),bad]}"""
async def main():
    port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(); pg.on("pageerror", lambda e: print("ERR", e)); await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready")
        n, widest, bad = await pg.evaluate(JS); print(n, "lines, widest on a card", widest, "of 14.5 cells"); print("\n".join(bad)); await b.close()
asyncio.run(main())
