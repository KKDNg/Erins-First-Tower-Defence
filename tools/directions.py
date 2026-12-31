#!/usr/bin/env python3
"""Moving pictures (GIF) of a cat attacking in the four directions (West, East, North, South), with each tier 3 and 4 look, drawn by the real page with the layout grid on.
    python3 tools/directions.py OUT_DIR [Dart Mage ...]      needs ffmpeg"""
import asyncio, os, shutil, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import shots
from playwright.async_api import async_playwright
KINDS = ["Dart", "Mage", "Tack", "Cannon", "Sniper", "Cafe", "Glue", "Ice", "Ninja", "Super"]
rows = lambda f, sep: [l.rstrip("\n").split(sep) for l in open(f) if sep in l and l[0] != "#"]
UPS = rows("data/v2/upgrades.csv", "|"); CATS = {r[0]: r for r in rows("data/v2/cats.csv", ",")}
FPS, SECS, SLOW = 25, 2.4, 2   # SECS of game time, shown SLOW times slower so the shots can be seen
SETUP = """([k,name,L,secs])=>{ window.requestAnimationFrame=()=>0; const R=1+9*Math.ceil(L.length/4); U=Math.min(W/34,H/R);OX=(W-U*34)/2;OY=(H-U*R)/2; let T=0; const cells=L.map(([n,t,shots,dir],i)=>({n,t,i,dir,id:9000+i,fx:[],per:shots?secs/shots:0,next:0,a:null}));
 window.step=(dt)=>{ T+=dt; now=T*1000; ctx.setTransform(DPR,0,0,DPR,0,0); ctx.globalAlpha=1; ctx.fillStyle="#C4FCE4"; ctx.fillRect(0,0,W,H); ctx.fillStyle="#B6F3D7"; for(let y=0;y<19;y++)for(let x=y%2;x<34;x+=2)ctx.fillRect(gx(x),gy(y),U+.5,U+.5);
  rbox(...cell(0,0,34,1),0,PAPER,null); txt(name,gx(17),gy(.5),U*.7,INK,"center",true); speed=0;
  for(const c of cells){ if(!c.t){ if(c.n) txt(c.n,gx(5),gy(14.5),U*.62,INK,"center",true,U*7.4); continue; } const x=1+(c.i%4)*8,y=1+Math.floor(c.i/4)*9, two=k===DART, Z=two?1.55:k===CAFE?4:k===NINJA||k===SUPER?2.05:2.5, ring=k===TACK||k===ICE, CX=ring||k===CAFE||c.dir?4:two?2.6:2.2, CY=k===CAFE?5:4.4, bx0=ring?(k===ICE?1.15:1.25):two?(c.dir?2.3:2.65):1.72, by0=ring?-.55:-.5, D=c.dir||"E", bx=D==="W"?-bx0:D==="N"||D==="S"?0:bx0, by=D==="N"?-2.4:D==="S"?2:by0;   // the bloon is West, East, North or South of the cat
   rbox(...cell(x,y+8,8,1),4,PAPER,EDGE,1); txt(c.n,gx(x+4),gy(y+8.5),U*.5,INK,"center",true,U*7.6);
   ctx.save(); ctx.beginPath(); ctx.rect(...cell(x,y,8,8)); ctx.clip(); ctx.translate(gx(x+CX),gy(y+CY)); ctx.scale(k===CAFE?1:Z,k===CAFE?1:Z); ctx.translate(-mx(0),-my(0)); const big=k===CAFE?Z:1;   // the Cafe is drawn big, not enlarged, so it stays sharp

   const look=lookOf(c.t); 
   if(c.per && T>=c.next-1e-6){ c.next+=c.per; const kind=k===ICE?3:k===GLUE?4:0, e={kind,who:k,x0:0,y0:0,x1:kind===3?1.5:bx,y1:kind===3?0:by,t:0,look}; e.life=shotLife(e); e.pace=shotPace(e,c.per); e.reach=1.6; e.at=[[bx,by]]; c.fx.push(e); c.hit=T+(kind===0&&k!==SNIPER?Math.min(.22,e.life-.02):k===GLUE?Math.min(.3,e.life*.45):.02);
     const m=Math.hypot(bx,by); if(!c.a||c.a.t>moveTime(k,look)*.9)c.a={t:0,last:0,fly:c.a?c.a.fly:0,dx:bx/m,dy:by/m}; else c.a.last=0; c.a.look=look; c.a.to=[bx,by]; e.n=e.hits=c.a.n=c.n2=(c.n2||0)+1; }
   if(c.hit&&T>=c.hit){ c.hit=0; c.popped=T; if(k===CANNON){const b={kind:2,who:k,x0:bx,y0:by,x1:look&&look[0]===1?1.15:.95,t:0,look};b.life=shotLife(b);b.pace=shotPace(b,c.per);c.fx.push(b);} if(k!==GLUE&&k!==ICE)c.fx.push({kind:1,who:0,x0:bx,y0:by,t:0,life:.2}); }
   if(c.a){ c.a.t+=dt*movePace(k,look,c.per,1); c.a.last+=dt; c.a.fly=Math.max(0,Math.min(1,c.a.fly+(c.a.last<.45?dt*7:-dt*4))); attacks.set(c.id,c.a); }
   if(k!==CAFE){ const since=c.popped===undefined?9:T-c.popped, r=U*.36; if(since>.16||k===GLUE||k===ICE) drawBloon(mx(bx),my(by)-r*.3,r,0,0,0,k===ICE&&since<.6?1:0,k===GLUE&&since<.6?1:0,1,0,0); }
   if(k===NINJA) drawMoons(dt);
   drawAttacker(mx(0),my(0)-U*.15*big,U*big*(two?2:1)/44,{id:c.id,k,tiers:c.t}); attacks.delete(c.id);
   const keep=fx; fx=c.fx; drawFx(dt); c.fx=fx; fx=keep; ctx.restore(); }
  drawGrid(); }; }"""
async def main(out, names):
    os.makedirs(out, exist_ok=True); port = shots.serve()
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"])
        for n in names:
            k = KINDS.index(n); mine = [u for u in UPS if u[0] == n]; up = lambda q, t: next(u for u in mine if u[1] == str(q) and u[2] == str(t))
            aps = lambda q, t: float(CATS[n][3]) + sum(float(up(q, i)[6]) for i in range(1, t + 1)) if q else float(CATS[n][3])
            count = lambda v: max(1, round(v * SECS))
            looks = [("No Upgrades", [0, 0, 0], count(aps(0, 0)))] + [(f"{up(q, t)[-1]} (Tier {t})", [t * (q == i) for i in (1, 2, 3)], count(aps(q, t))) for t in (3, 4) for q in (1, 2, 3)]
            if os.environ.get("LOOKS"): looks = [l for l in looks if any(w in l[0] for w in os.environ["LOOKS"].split(","))]   # LOOKS="Spiky,Juggernaut" films only those looks
            title = {"Sniper": "Sniper Cookie", "Cafe": "Cat Cafe"}.get(n, n + " Cat")
            for part, rows in [(f"Part {i // 2 + 1}", looks[i:i + 2]) for i in range(0, len(looks), 2)]:   # two looks a sheet, so the layout grid covers the whole page
                L = [(f"{r[0].split(' (')[0]}: {d}", r[1], r[2], d[0]) for r in rows for d in ("West", "East", "North", "South")]
                H = round(1156 * (1 + 9 * len(rows)) / 34)
                pg = await b.new_page(viewport={"width": 1156, "height": H}); pg.on("pageerror", lambda e: print("ERR", n, e))
                await pg.goto(f"http://127.0.0.1:{port}/?grid=1"); await pg.wait_for_function("window.EFTD && EFTD.hits().length")
                await pg.evaluate("c => { sideCheek = c; }", os.environ.get("CHEEK", "blend")); await pg.evaluate(SETUP, [k, f"{title} Directions: West, East, North, South ({part})", L, SECS]); d = tempfile.mkdtemp(); N = round(FPS * SECS * SLOW)
                for i in range(2 * N):   # the first loop warms up; the second is filmed, so it repeats smoothly
                    await pg.evaluate(f"step({1 / FPS / SLOW})")
                    if i >= N: await pg.screenshot(path=f"{d}/{i - N:03d}.png")
                f = os.path.join(out, f"{title} Directions ({part}){os.environ.get('TAG', '')}.gif")
                subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-framerate", str(FPS), "-i", f"{d}/%03d.png", "-vf", "split[a][b];[a]palettegen=max_colors=200:stats_mode=full[p];[b][p]paletteuse=dither=none", "-loop", "0", f], check=True)
                print(f, os.path.getsize(f) // 1024, "KB"); shutil.rmtree(d); await pg.close()
        await b.close()
asyncio.run(main(sys.argv[1], sys.argv[2:] or KINDS))
