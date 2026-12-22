import math, itertools, sys
sys.path.insert(0, "tools")
from towers_data import U
ORDER = ["Dart Cat","Mage Cat","Tack Cat","Cannon Cat","Sniper Cookie","Cat Cafe","Glue Cat","Ice Cat","Ninja Cat","Super Cat"]
# base: d,b,p,s,r,blast,stall_s,slow,camo ; basemult
BASE = {
 "Dart Cat":(1,0,1,2,2,0,0,0,0,1), "Mage Cat":(1,0,2,3,3,0,0,0,0,1), "Tack Cat":(1,0,2,2,1,0,0,0,0,4),
 "Cannon Cat":(1,0,1,2,3,1,0,0,0,1), "Sniper Cookie":(2,0,0,1,0,0,0,0,0,1), "Cat Cafe":(0,0,0,0,3,0,0,0,0,1),
 "Glue Cat":(0,0,0,2,3.5,0,0.5,0.5,0,1), "Ice Cat":(0,0,8,1,1.5,0,1.25,1.0,0,1),
 "Ninja Cat":(1,0,2,4,4,0,0,0,1,1), "Super Cat":(1,0,3,6,6,0,0,0,0,1)}
COST = {"Dart Cat":100,"Mage Cat":330,"Tack Cat":540,"Cannon Cat":600,"Sniper Cookie":700,"Cat Cafe":800,
        "Glue Cat":900,"Ice Cat":1000,"Ninja Cat":1100,"Super Cat":2900}
CAPS = dict(d=20,b=20,p=20,s=20)
def power(cat, d,b,p,s,r,bl,sd,sl,m):
    rf = 3.0 if cat=="Sniper Cookie" else math.sqrt(max(r,0.5))
    pe = max(p,1) + 4*bl
    dw = 0.25 if cat in ('Glue Cat','Ice Cat') else 1
    crowd = d*dw*pe*s*m*rf
    blimp = (d+b)*s*m*rf
    stall = 2.0*sl*sd*max(p,1)*s*rf if (sd and sl and cat in ('Glue Cat','Ice Cat')) else 0
    return crowd + 0.5*blimp + stall
def state(cat, ups):
    b = BASE[cat]; v = list(b[:9]); m = b[9]
    for x in ups:
        for i,a in enumerate(x[4]): v[i]+=a
        m *= x[5]
    v[7]=min(v[7],1.0)
    return v, m
def V(cat, ups):
    v,m = state(cat, ups); return power(cat,*v[:2],*v[2:3],*v[3:4],*v[4:5],v[5],v[6],v[7],m)
def tier_r(t): return [0.95,0.9,0.85,0.8][t-1]
def prices():
    out = {}
    for cat in ORDER:
        rows = [x for x in U if x[0]==cat]
        c0 = COST[cat]; v0 = V(cat, []) or 1
        for path in (1,2,3):
            chain = []
            for x in sorted([r for r in rows if r[1]==path], key=lambda r:r[2]):
                before = V(cat, chain); chain.append(x); after = V(cat, chain)
                g = (after-before)/v0 + x[6] + (0.3 if x[4][8] else 0)
                if cat in ("Cat Cafe","Glue Cat","Ice Cat"): g = [0.25,0.45,0.8,1.3][x[2]-1]*(1.2 if (cat=="Cat Cafe" and path==3) else 1) + x[6]*0.5
                g = max(g, 0.08*x[2])
                p = c0*g/tier_r(x[2])
                out[(cat,path,x[2])] = p
            # top tier dearest on its path
            for t in range(2,5):
                if out[(cat,path,t)] < out[(cat,path,t-1)]*1.15: out[(cat,path,t)] = out[(cat,path,t-1)]*1.15
    def rnd(p): return int(round(p/5)*5) if p<500 else int(round(p/10)*10) if p<2000 else int(round(p/50)*50)
    return {k:rnd(v) for k,v in out.items()}
def check():
    msgs = []
    for cat in ORDER:
        rows = {(r[1],r[2]):r for r in U if r[0]==cat}
        for top in (1,2,3):
            for lo in itertools.product((0,1,2),repeat=2):
                others=[p for p in (1,2,3) if p!=top]
                ups=[rows[(top,t)] for t in range(1,5)]
                for p,k in zip(others,lo): ups+= [rows[(p,t)] for t in range(1,k+1)]
                v,m = state(cat,ups)
                for name,i in (("damage",0),("blimp",1),("pierce",2),("speed",3)):
                    if v[i]>CAPS[{"damage":"d","blimp":"b","pierce":"p","speed":"s"}[name]]: msgs.append((cat,name,v[i],top,lo))
                if v[4]-BASE[cat][4]>2: msgs.append((cat,"range gain",v[4]-BASE[cat][4],top,lo))
    return msgs
if __name__=="__main__":
    P = prices()
    print("caps:", check() or "ok")
    for cat in ORDER:
        print(cat, COST[cat], "V0=%.1f"%V(cat,[]), "deal=%.4f"%(V(cat,[])/COST[cat]))
        for path in (1,2,3): print("  path",path,[P[(cat,path,t)] for t in range(1,5)])
