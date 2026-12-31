#!/usr/bin/env python3
# Rules cost per step of a packed round (milliseconds, 100 steps at a time), no drawing.   python3 tools/step_bench.py [cases]
"""How smoothly a packed late round runs, with a mix of all ten cats, fully upgraded.
    python3 tools/busy.py ['[[round, cats, speed 0-2, slowdown 1-4], ...]']      prints frames a second and milliseconds spent per part"""
import asyncio, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
CASES=[(100,60,2,1),(100,60,2,2),(98,60,2,1),(98,60,2,2)] if len(sys.argv)<2 else json.loads(sys.argv[1])
async def main():
    port=shots.serve()
    async with async_playwright() as p:
        b=await p.chromium.launch(args=["--no-sandbox"])
        for rnd,n,sp,slow in CASES:
            pg=await b.new_page(viewport={"width":844,"height":390},device_scale_factor=2); pg.on("console",lambda m:print("C",m.text)); pg.on("pageerror",lambda e:print("ERR",e))
            await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
            c=await pg.evaluate("""([rnd,n])=>{EFTD.startGame(`EFTD2|${rnd-1}|99999999|2323|`);const G=EFTD.G;let c=0,t=0,sd=7;const R=()=>(sd=(sd*16807)%2147483647)/2147483647;
              while(c<n&&t++<20000){const k=c%10,x=Math.floor(R()*32),y=Math.floor(R()*19),id=G.place(k,x,y);if(id<1)continue;const q=1+Math.floor(c/10)%3,tier=Math.floor(c/30)%2?3:4;for(let i=0;i<tier;i++)G.upgrade(id,q);for(let j=1;j<4;j++)if(j!==q){G.upgrade(id,j);G.upgrade(id,j);}c++;}
              EFTD.set({roundCard:false});window.TT={};window.wrapT=(name,f)=>function(...a){const s=performance.now();const r=f.apply(this,a);TT[name]=(TT[name]||0)+performance.now()-s;return r};
              drawCats=wrapT('cats',drawCats);drawFx=wrapT('fx',drawFx);drawBloon=wrapT('bloons',drawBloon);drawMap=wrapT('map',drawMap);drawPanel=wrapT('panel',drawPanel);takeFx=wrapT('takeFx',takeFx);frame=wrapT('frame',frame);
              EFTD.act('play');return catList().length}""",[rnd,n])
            await pg.wait_for_timeout(1500)
            r=await pg.evaluate("""()=>{const G=EFTD.G;window.frame=()=>{};window.requestAnimationFrame=()=>0;const out=[];for(let w=0;w<10;w++){const bl=G.bloons();const t=performance.now();G.advance(100);out.push([bl,((performance.now()-t)/100).toFixed(3)])}return out}""")
            print("step ms",rnd,n,r); await pg.close()
        await b.close()
asyncio.run(main())
