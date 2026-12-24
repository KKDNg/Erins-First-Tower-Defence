#!/usr/bin/env python3
"""Every bloon and Fish Blimp, plain and Fortified, big: python3 tools/fortified.py -> /tmp/send/Fortified Look.png"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
JS = """()=>{ ctx.setTransform(DPR,0,0,DPR,0,0); OX=OY=0; U=W/45; ctx.fillStyle='#C4FCE4'; ctx.fillRect(0,0,W,H); ctx.strokeStyle='rgba(255,0,128,0.25)'; ctx.lineWidth=1;
 ctx.beginPath(); for(let c=0;c<=45;c++){ctx.moveTo(c*U,0);ctx.lineTo(c*U,H)} for(let r=0;r<=33;r++){ctx.moveTo(0,r*U);ctx.lineTo(W,r*U)} ctx.stroke();
 const row=(name,y,f,up=2)=>{txt(name,0.4*U,(y-up)*U,U*.7,INK,'left',true); for(let i=0;i<10;i++) f((2.4+i*4.4)*U,y*U,i)};
 row('Fortified Bloons',3.2,(x,y,i)=>drawBloon(x,y,U*1.1,i,0,0,0,0,1,0,1)); row('Fortified And Regrow, Camo, Lightning',8,(x,y,i)=>drawBloon(x,y,U*1.1,[0,3,4,5,6,1,2,9,9,9][i],i>4&&i<8||i===9?1:0,i<5||i===9?1:0,0,0,1,i===8||i===9?1:0,1));
 row('Fortified Fish Blimps',13.4,(x,y,i)=>drawBloon(x,y,U*1.6/fishL(10+i),10+i,0,0,0,0,1,0,1,0),2.6); row('Going Down',20,(x,y,i)=>drawBloon(x,y,U*1.6/fishL(10+i),10+i,0,0,0,0,1,0,1,1),2.9); row('Going Up',26,(x,y,i)=>drawBloon(x,y,U*1.6/fishL(10+i),10+i,0,0,0,0,1,0,1,3),2.6);
 row('At Their Real Size',31,(x,y,i)=>{bloonPic(x-U,y,U*.36,i,0,0,0,0,1,0,1,0);bloonPic(x+U*.7,y,U*.36,10+i,0,0,0,0,1,0,1,0)},1.6); }"""
async def main():
    port = shots.serve(); os.makedirs("/tmp/send", exist_ok=True)
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1350, "height": 990}, device_scale_factor=2); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready.then(() => { window.requestAnimationFrame = () => 0; })"); await pg.wait_for_timeout(150); await pg.evaluate(JS); await pg.screenshot(path="/tmp/send/Fortified Look.png"); await b.close()
asyncio.run(main())
