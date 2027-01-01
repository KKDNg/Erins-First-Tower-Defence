#!/usr/bin/env python3
"""Checks that no ready-made picture (`stamp`, `actingCat`) is cut off at its edges, for every cat, look and bloon,
and that the looks drawn only once (`STILL`) are exactly the ones in which nothing moves.
    python3 tools/check_pictures.py      should print [4584, {}]
"""
import asyncio, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
JS="""()=>{window.requestAnimationFrame=()=>0;const bad=[];let n=0;const edge=(cv,name)=>{n++;const x=cv.getContext('2d'),w=cv.width,h=cv.height;for(const r of [[0,0,w,1],[0,h-1,w,1],[0,0,1,h],[w-1,0,1,h]]){const d=x.getImageData(...r).data;for(let i=3;i<d.length;i+=4)if(d[i]>8){bad.push(name);return}}};
 const tiers=[[0,0,0]];for(let p=0;p<3;p++)for(const t of [3,4]){const q=[0,0,0];q[p]=t;tiers.push(q)}
 saving=true;busy=30;
 for(let k=0;k<10;k++)for(const t of tiers){const s=U*(k?1:2)/44;for(let f=0;f<12;f++){now=5000+f*377;stamps.clear();restingCat(300,200,s,k,t);edge([...stamps.values()][0].cv,'rest '+k+' '+t);
   if(k!==5)for(const [dx,dy] of [[1,0],[-1,0],[0,1],[0,-1]]){actors.clear();turns=9;oldest=0;attacks.set(77,{t:f*.03,last:f*.03,fly:f<8?1:.5,dx,dy,n:f,look:lookOf(t),to:[5,5]});actingCat(300,200,s,{id:77,k,tiers:t});edge(actors.get(77).cv,'act '+k+' '+t);attacks.delete(77)}}}
 for(let t=0;t<20;t++)for(const m of [0,1])for(const fz of [0,1])for(const fo of [0,1])for(const way of t<10?[0]:[0,1,2,3]){try{stamps.clear();bloonPic(300,200,U*.36,t,m,t<10?m:0,fz,m,.5,m,fo,way);for(const v of stamps.values())edge(v.cv,'bloon '+t)}catch(e){bad.push('err '+t+e)}}
 const keep=ctx;for(let k=0;k<10;k++)for(const t of tiers){const look=artOf(k,t);if(!look&&k!==CAFE)continue;const v=document.createElement('canvas'),seen=new Set();v.width=v.height=130;ctx=v.getContext('2d',{willReadFrequently:true});
   for(let i=-1;i<40;i++){now=5000+i*i*13.7+i*71;ctx.clearRect(0,0,130,130);drawCat(65,65,1,k,t);if(i>=0)seen.add(ctx.getImageData(0,0,130,130).data.join())}if((seen.size===1)!==isStill(k,look))bad.push('STILL '+k+' '+look+(seen.size>1?' moves '+seen.size:' never moves'))}ctx=keep;
 const c={};bad.forEach(b=>c[b]=(c[b]||0)+1);return [n,c]}"""
async def main():
    port=shots.serve()
    async with async_playwright() as p:
        b=await p.chromium.launch(args=["--no-sandbox"]); pg=await b.new_page(viewport={"width":844,"height":390},device_scale_factor=2)
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD && EFTD.hits().length"); print(await pg.evaluate(JS)); await b.close()
asyncio.run(main())
