#!/usr/bin/env python3
# Where a busy round spends its time in the page (a profile: own and inclusive milliseconds).   python3 tools/profile.py [cases], cases as in busy.py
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
            pg=await b.new_page(viewport={"width":844,"height":390},device_scale_factor=2); pg.on("pageerror",lambda e:print("ERR",e))
            await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
            c=await pg.evaluate("""([rnd,n])=>{EFTD.startGame(`EFTD2|${rnd-1}|99999999|2323|`);const G=EFTD.G;let c=0,t=0,sd=7;const R=()=>(sd=(sd*16807)%2147483647)/2147483647;
              while(c<n&&t++<20000){const k=c%10,x=Math.floor(R()*32),y=Math.floor(R()*19),id=G.place(k,x,y);if(id<1)continue;const q=1+Math.floor(c/10)%3,tier=Math.floor(c/30)%2?3:4;for(let i=0;i<tier;i++)G.upgrade(id,q);for(let j=1;j<4;j++)if(j!==q){G.upgrade(id,j);G.upgrade(id,j);}c++;}
              EFTD.set({roundCard:false});window.TT={};window.wrapT=(name,f)=>function(...a){const s=performance.now();const r=f.apply(this,a);TT[name]=(TT[name]||0)+performance.now()-s;return r};
              drawCats=wrapT('cats',drawCats);drawFx=wrapT('fx',drawFx);drawBloon=wrapT('bloons',drawBloon);drawMap=wrapT('map',drawMap);drawPanel=wrapT('panel',drawPanel);takeFx=wrapT('takeFx',takeFx);frame=wrapT('frame',frame);
              EFTD.act('play');return catList().length}""",[rnd,n])
            cd=await pg.context.new_cdp_session(pg); await cd.send("Emulation.setCPUThrottlingRate",{"rate":slow})
            await pg.evaluate("s=>{speed=s}",sp); await pg.wait_for_timeout(3000)
            await cd.send("Profiler.enable"); await cd.send("Profiler.setSamplingInterval",{"interval":200}); await cd.send("Profiler.start"); await pg.wait_for_timeout(8000); pr=(await cd.send("Profiler.stop"))["profile"]
            import collections; nodes={n["id"]:n for n in pr["nodes"]}; self_t=collections.Counter(); dt=pr["timeDeltas"]
            for i,sid in enumerate(pr["samples"]): self_t[sid]+=dt[i]
            agg=collections.Counter()
            for sid,t in self_t.items(): cf=nodes[sid]["callFrame"]; agg[(cf["functionName"] or "?")+":"+str(cf["lineNumber"])+" "+cf["url"][-12:]]+=t
            par={}
            for n in pr["nodes"]:
                for c in n.get("children",[]): par[c]=n["id"]
            inc=collections.Counter()
            for sid,t in self_t.items():
                seen=set(); x=sid
                while x:
                    cf=nodes[x]["callFrame"]; nm=(cf["functionName"] or "?")+":"+str(cf["lineNumber"])
                    if nm not in seen: inc[nm]+=t; seen.add(nm)
                    x=par.get(x)
            print("INCLUSIVE"); [print(f"{t/1000:8.0f} ms  {k}") for k,t in inc.most_common(40)]
            tot=sum(agg.values()); print("PROFILE total ms",tot/1000); [print(f"{t/1000:8.0f} ms {t/tot*100:4.1f}%  {k}") for k,t in agg.most_common(22)]
            for w in range(3):
                r=await pg.evaluate("""()=>new Promise(res=>{for(const k in TT)TT[k]=0;let l=performance.now(),k=0,ws=[],mb=0,mf=0;const t0=l;const tick=()=>{const q=performance.now();ws.push(q-l);l=q;k++;mb=Math.max(mb,floats(EFTD.G.bloons()).length/10);mf=Math.max(mf,fx.length);if(q-t0>3000){ws.sort((a,b)=>a-b);const o={};for(const n in TT)o[n]=+(TT[n]/k).toFixed(1);res({fps:Math.round(k/(q-t0)*1000),slow95:Math.round(ws[Math.floor(ws.length*.95)]),bloons:mb,fx:mf,ms:o})}else requestAnimationFrame(tick)};requestAnimationFrame(tick)})""")
                print(f"r{rnd} cats{c} speed{sp} cpu1/{slow}",json.dumps(r))
                if w==0: await pg.screenshot(path=f"/tmp/busy_{rnd}_{n}_{slow}.png")
            await pg.close()
        await b.close()
asyncio.run(main())
