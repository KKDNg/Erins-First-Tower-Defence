#!/usr/bin/env python3
"""Every Fish Blimp swimming all four ways, at its real size against the grid, drawn by the real page.
    python3 tools/fish.py [OUT_DIR]      writes "Fish Blimps.png" (default /tmp/send)"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
JS = """()=>{ ctx.setTransform(DPR,0,0,DPR,0,0); OX=OY=0; U=W/45; ctx.fillStyle=PAPER; ctx.fillRect(0,0,W,H);
 ctx.strokeStyle='rgba(255,0,128,0.3)'; ctx.lineWidth=1; const X0=3;
 const rows=[['Left',2,4],['Right',0,4],['Up',3,4],['Down',1,4],['Hurt',0,4],['Camo',2,4],['Fortified',1,4],['Regrow',0,4]]; let y=2; const names=['Red','Orange','Yellow','Green','Blue','Indigo','Violet','Black','White','Rainbow'];
 for(const [n,w,h] of rows){ ctx.fillStyle='#C4FCE4'; ctx.fillRect(X0*U,y*U,42*U,h*U); y+=h; }
 ctx.beginPath(); for(let c=X0;c<=45;c++){ctx.moveTo(c*U,2*U);ctx.lineTo(c*U,y*U)} for(let r=2;r<=y;r++){ctx.moveTo(X0*U,r*U);ctx.lineTo(45*U,r*U)} ctx.stroke();
 for(let i=0;i<10;i++) txt(names[i],(X0+2.1+i*4.2)*U,1.2*U,U*.75,INK,'center',true);
 y=2; for(const [n,w,h] of rows){ line(0,y*U,45*U,y*U,EDGE,1.5); txt(n,1.5*U,(y+h/2)*U,U*.6,INK,'center',true); for(let i=0;i<10;i++) bloonPic((X0+2.1+i*4.2)*U,(y+h/2+(n==='Hurt'?.35:0))*U,U*.36,10+i,n==='Camo'?1:0,n==='Regrow'?1:0,0,0,n==='Hurt'?1-i*.08:1,0,n==='Fortified'?1:0,w); y+=h; } return y}"""
async def main(out):
    os.makedirs(out, exist_ok=True); port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pg = await b.new_page(viewport={"width": 1350, "height": 1020}, device_scale_factor=2); pg.on("pageerror", lambda e: print("ERR", e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); await pg.evaluate("document.fonts.ready.then(() => { window.requestAnimationFrame = () => 0; })"); await pg.wait_for_timeout(150); print("rows", await pg.evaluate(JS)); await pg.screenshot(path=os.path.join(out, "Fish Blimps.png")); await b.close()
asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "/tmp/send"))
