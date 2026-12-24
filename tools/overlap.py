#!/usr/bin/env python3
"""Do attack animations fit between attacks? Every Tier 3 and 4 build, with the other paths at Tier 2, at 1X, 4X and 8X.
    python3 tools/overlap.py      "most at once" should be 1 (Super Cat may overlap) and "cut short" 0
"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
JS="""()=>{window.requestAnimationFrame=()=>0;const N=['Dart','Mage','Tack','Cannon','Sniper','Cafe','Glue','Ice','Ninja','Super'],out=[];let T=1000;
 for(let k=0;k<10;k++){if(k===5)continue;for(let p=0;p<3;p++)for(const t of [3,4])for(const sp of [0,2,3]){attacks.clear();fx=[];EFTD.startGame(`EFTD2|${k===1||k===3?39:12}|9999999|2323|`);const G=EFTD.G;const id=G.place(k,2,3);for(let i=0;i<t;i++)G.upgrade(id,p+1);for(let q=0;q<3;q++)if(q!==p){G.upgrade(id,q+1);G.upgrade(id,q+1)}
   EFTD.set({roundCard:false});EFTD.act('play');speed=sp;const got=catList()[0];if(got.tiers[p]!==t)throw 'tiers '+got.tiers;let shots=0,over=0,cut=0,done=0,prev=null,maxT=0,best=0,sum=0,cnt=0;const seen=new Set();
   for(let f=0;f<260;f++){T+=1000/60;frame(T);const mine=fx.filter(e=>e.who===k&&(e.kind===0||e.kind===3||e.kind===4)&&e.t>=0);const bl=fx.filter(e=>e.kind===2&&e.t>=0);for(const e of mine)if(!seen.has(e)){seen.add(e);shots++}
     if(mine.length){cnt++;sum+=mine.length}best=Math.max(best,mine.length,bl.length);
     const a=attacks.get(id);if(a&&prev!==null&&a.t<prev-0.01){done++;if(prev<(typeof moveTime==='function'?moveTime(k,a.look2||lookOf(catList()[0].tiers))*0.8:0.32))cut++}prev=a?a.t:null}
   out.push([N[k]+' '+(p+1)+'-'+t+[' 1x','','  4x',' 8x'][sp],shots,'most at once',best,'avg',(sum/Math.max(1,cnt)).toFixed(2),'moves',done,'cut short',cut])}}
 return out}"""
SKIP="const D=draw;draw=dt=>{ctx.save();ctx.beginPath();ctx.rect(0,0,1,1);ctx.clip();drawCats(catList());drawFx(dt);ctx.restore()};"
async def main():
    port=shots.serve()
    async with async_playwright() as p:
        b=await p.chromium.launch(args=["--no-sandbox"]); pg=await b.new_page(viewport={"width":844,"height":390}); pg.on("pageerror",lambda e:print("ERR",e))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
        for x in (await pg.evaluate(SKIP), await pg.evaluate(JS))[1]: print(*x)
        await b.close()
asyncio.run(main())
