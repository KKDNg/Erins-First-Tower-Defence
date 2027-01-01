#!/usr/bin/env python3
"""Every screen a player can meet, with the layout grid on, six to a picture, and every round card that shows something new.
    python3 tools/screens.py [OUT_DIR]     (default /tmp/send/screens)
Runs and money in them are made up."""
import asyncio, io, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ruler, shots
from PIL import Image, ImageDraw, ImageFont
from playwright.async_api import async_playwright
shots.ROOT = os.path.normpath(os.path.join(shots.ROOT, ".."))
TEAM = "0:9:4:2:0:4:2:0;2:8:11:4:2:2:1:0;1:13:8:1:4:2:1:0;9:17:6:2:4:2:0:0;7:11:11:4:2:0:1:0;4:0:4:2:4:2:0:0;5:14:9:0:2:4:0:0;8:21:9:4:2:2:0:0"
RUNS = [(88, 2101, 51234), (76, 0, 8120), (61, 0, 14093), (61, 0, 1587), (50, 0, 2412)]
best = lambda runs: "localStorage.setItem('eftd-v2-best', JSON.stringify([" + ",".join(f"{{round:{r},lives:{l},money:{m},setup:'EFTD2|{r - 1}|{m}|{l}|'+TEAM}}" for r, l, m in runs) + "]));"
start = lambda r, m, team="''": f"EFTD.startGame('EFTD2|{r}|{m}|2323|'+{team});"
SPOT = "const spot=(k,x0,y0)=>{let b=null;for(let y=0;y<17;y++)for(let x=0;x<33;x++)if(EFTD.G.can_place(k,x,y)){const d=(x-x0)**2+(y-y0)**2;if(!b||d<b[0])b=[d,x,y]}return [b[1],b[2]]};"
PUT = SPOT + "const put=(k,x,y,t=[0,0,0])=>{const s=spot(k,x,y),id=EFTD.G.place(k,...s);t.forEach((n,p)=>{for(let i=0;i<n;i++)EFTD.G.upgrade(id,p+1)});return id};"
CROWD = "for(const [k,x,y,t] of [[0,9,5,[2,0,4]],[1,13,8,[4,2,0]],[2,8,11,[4,2,2]],[9,17,6,[2,4,2]],[7,11,11,[4,2,0]],[4,1,1,[2,4,2]],[8,21,9,[4,2,2]],[6,19,11,[2,4,0]],[3,25,8,[2,4,0]],[5,14,9,[0,2,4]]]) put(k,x,y,t);"
CLEAR = "localStorage.clear();"
S = [  # name, JS, seconds to wait
    ("First Time: Main Menu", CLEAR + "EFTD.act('home')", .3),
    ("Main Menu With A Saved Game", "localStorage.setItem('eftd-v2-save','EFTD2|41|5200|2323|');EFTD.act('home')", .3),
    ("New Game: The Five Modes", CLEAR + "EFTD.act('home');EFTD.act('new')", .3),
    ("Best Runs: Which Mode", CLEAR + "EFTD.act('home');EFTD.act('best')", .3),
    ("Main Menu: Settings", "EFTD.act('home');EFTD.act('settings')", .3),
    ("Best Runs, Still Empty", CLEAR + "EFTD.act('home');EFTD.act('best');EFTD.act('bestMode',0);EFTD.act('bestMode',0)", .3),
    ("Best Runs", best(RUNS) + "EFTD.act('home');EFTD.act('best');EFTD.act('bestMode',0);EFTD.act('bestMode',0)", .3),
    ("Best Runs: View A Setup", best(RUNS) + "EFTD.act('home');EFTD.act('best');EFTD.act('bestMode',0);EFTD.act('bestMode',0);EFTD.act('view',JSON.parse(localStorage.getItem('eftd-v2-best'))[0])", .3),
    ("Round 1, With Its New Bloon", CLEAR + start(0, 2323), .3),
    ("A Round With Nothing New: No Card", start(1, 2400), .3),
    ("Placing A Cat: Choose A Spot", start(1, 2400) + "EFTD.act('shop',0)", .3),
    ("Placing A Cat: Tap Again To Buy", SPOT + start(1, 2400) + "EFTD.act('shop',0);EFTD.set({preview:spot(0,9,8)})", .7),
    ("Placing A Cat: That Spot Is Taken", start(1, 2400) + "EFTD.act('shop',0);EFTD.onTap(EFTD.mx(9.5),EFTD.my(1.5))", .3),
    ("Placing A Cat: Not Enough Money", SPOT + start(1, 300) + "EFTD.act('shop',9);EFTD.set({preview:spot(9,9,8)})", .7),
    ("Placing Near A Cat Cafe: Longer Reach", PUT + start(20, 90000) + "put(5,13,8,[0,0,0]);EFTD.act('shop',1);EFTD.set({preview:spot(1,14,8)})", .7),
    ("Placing A Cat Cafe: Cats It Helps In Green", PUT + start(20, 90000) + "put(0,9,9);put(1,11,8);put(2,9,7);put(8,19,8);EFTD.act('shop',5);EFTD.set({preview:spot(5,11,10)})", .7),
    ("A Cat's Card", PUT + start(20, 9000) + "EFTD.set({selected:put(0,8,8,[1,2,0]),roundCard:false})", .3),
    ("Its Card: An Upgrade Waiting For A Second Tap", PUT + start(20, 9000) + "EFTD.set({selected:put(0,8,8,[1,2,0]),roundCard:false,pending:2})", .7),
    ("Its Card: Sell Waiting For A Second Tap", PUT + start(20, 9000) + "EFTD.set({selected:put(0,8,8,[1,2,0]),roundCard:false,pending:-1})", .7),
    ("Its Card: Fully Upgraded, The Rest Locked", PUT + start(20, 90000) + "EFTD.set({selected:put(0,8,8,[2,4,2]),roundCard:false})", .3),
    ("Its Card: Can't Afford Anything", PUT + start(20, 100) + "EFTD.set({selected:put(0,8,8),roundCard:false})", .3),
    ("A Cat Cafe's Card", PUT + start(20, 90000) + "EFTD.set({selected:put(5,8,8,[2,4,1]),roundCard:false})", .3),
    ("A Cat Cafe With S&Purr 500", PUT + start(60, 90000) + "EFTD.set({selected:put(5,8,8,[2,1,4]),roundCard:false})", .3),
    ("Its Savings", "EFTD.G.deposit(EFTD.state().selected,1000);EFTD.act('bank');for(const d of [1,3,2,3])EFTD.act('bankKey',d)", .3),
    ("A Round Being Played", PUT + start(40, 900000) + CROWD + "EFTD.act('play')", 5),
    ("The Same Round At 16X", "EFTD.act('speed',4);EFTD.act('speed',4)", .25),
    ("Settings During A Game", PUT + start(40, 90000) + "EFTD.act('settings')", .3),
    ("After A Round: What The Cat Cafes Made", PUT + start(30, 900000) + "for(const [k,x,y,t] of [[5,9,9,[0,0,4]],[5,18,4,[0,0,3]],[9,9,8,[0,4,0]],[9,18,5,[0,4,0]],[9,14,9,[0,4,0]],[2,17,4,[4,2,2]],[5,24,8,[0,0,1]]]) put(k,x,y,t);EFTD.act('play');EFTD.G.advance(400000)", .9),
    ("The Last Round", start(99, 60000), .3),
    ("Round 100 Being Played", PUT + start(99, 900000) + CROWD + "EFTD.act('play')", 6),
    ("Game Over, A New Personal Best", best(RUNS[2:]) + "EFTD.startGame('EFTD2|70|1587|40|'+TEAM);EFTD.act('play');EFTD.G.advance(400000)", .7),
    ("Game Over, One Of The Best Runs", best(RUNS) + "EFTD.startGame('EFTD2|60|1587|40|'+TEAM);EFTD.act('play');EFTD.G.advance(400000)", .7),
    ("Game Over, Not One Of The Best", best(RUNS) + "EFTD.startGame('EFTD2|40|1587|40|');EFTD.act('play');EFTD.G.advance(400000)", .7),
    ("Winning Round 100", best([(100, 2101, 151234)] + RUNS[:4]) + "EFTD.startGame('EFTD2|99|0|2323|');EFTD.set({over:{won:true,row:0,run:JSON.parse(localStorage.getItem('eftd-v2-best'))[0]},card:'over',roundCard:false})", .7),
    ("Cat Wiki", "EFTD.act('home');EFTD.act('wiki')", 2.5), ("Cat Wiki, An Upgraded Cat", "EFTD.act('shop',1);for(let i=0;i<8;i++)EFTD.act('up',1)", 2.5),
    ("Back From The Wiki", "EFTD.act('wikiExit')", .3),
]
ONE = [  # the original game
    ("Main Menu", "localStorage.clear();checkSave()", .4), ("Settings", "act('settings')", .3), ("Best Runs", "act('close_settings');act('best')", .3),
    ("Before A Round", "act('close_best');act('new_game')", 1.2), ("A Cat's Card", "loadText('catpop2|24|9000|2323|');cardUp=false;tipsDone=true;(()=>{for(let y=4;y<20;y++)for(let x=8;x<25;x++)if(G.can_place(0,x,y)){const id=G.place(0,x,y);selected=id;return}})()", 1.2),
    ("A Round Being Played", "selected=0;for(const k of [0,1,2,3,4,5]){let n=0;for(let y=6;y<20&&!n;y+=1)for(let x=6+k*3;x<30&&!n;x++)if(G.can_place(k,x,y)){G.place(k,x,y);n=1}};act('play')", 5),
    ("Settings During A Game", "act('settings')", .3), ("Game Over", "act('close_settings');G.reset();resetUi();loadText('catpop2|40|100|5|');act('play');speed=16", 14),
]
FONT = lambda s: ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", s)
def sheet(pics, cols, path):
    w, h = pics[0][1].size; g, cap = 24, 58; rows = -(-len(pics) // cols)
    im = Image.new("RGB", (cols * (w + g) + g, rows * (h + cap + g) + g), "#E6ECDD"); d = ImageDraw.Draw(im)
    for i, (t, p) in enumerate(pics):
        x, y = g + i % cols * (w + g), g + i // cols * (h + cap + g); d.text((x, y + 8), t, font=FONT(30), fill="#2C2C2A"); im.paste(p, (x, y + cap))
    im.save(path)
async def main(out):
    os.makedirs(out, exist_ok=True); port = shots.serve(); base = f"http://127.0.0.1:{port}/"
    async with async_playwright() as p:
        b = await p.chromium.launch(args=["--no-sandbox"]); pics = []
        pg = await b.new_page(viewport={"width": 1140, "height": 660}, device_scale_factor=1); pg.on("pageerror", lambda e: print("ERR", e))
        async def snap(name, box=None): pics.append((name, await ruler.grab(pg, box)))
        await pg.goto(base); await pg.wait_for_timeout(700); await snap("Choose Game 1 Or 2")
        await pg.goto(base + "2/index.html"); await pg.wait_for_function("window.EFTD")
        for name, js, wait in S:
            await pg.evaluate("([js, TEAM]) => { flash = null; new Function('TEAM', js)(TEAM); }", [js, TEAM]); await pg.wait_for_timeout(int(wait * 1000)); await snap(name)
        pics = [(f"{i + 1}. {t}", q) for i, (t, q) in enumerate(pics)]
        for i in range(0, len(pics), 6): sheet(pics[i:i + 6], 2, f"{out}/Screens {i // 6 + 1}.png")
        print(len(pics), "screens"); pics.clear()
        new = await pg.evaluate("Array.from({length:100},(_,i)=>i+1).filter(n=>text(G.new_bloon(n)))")
        for n in new:
            await pg.evaluate(f"localStorage.clear();EFTD.startGame('EFTD2|{n - 1}|2323|2323|')"); await pg.wait_for_timeout(120)
            await snap(f"Round {n}", (7, 4, 28, 18))   # the card: middle of column 7 to middle of 27, middle of row 4 to middle of 17
        print(len(pics), "round cards"); sheet(pics, 4, f"{out}/New Bloon Cards.png"); pics.clear()
        for n in (36, 55):
            await pg.evaluate(f"localStorage.clear();EFTD.startGame('EFTD2|{n - 1}|9000|2323|')"); await pg.wait_for_timeout(200); await snap(f"Round {n}")
        sheet(pics, 1, f"{out}/Longest Comments.png"); pics.clear()
        await pg.goto(base + "1/index.html"); await pg.wait_for_function("typeof G !== 'undefined' && G && hits.length")
        for name, js, wait in ONE:
            await pg.evaluate(js); await pg.wait_for_timeout(int(wait * 1000)); await snap(name)
        sheet(pics, 2, f"{out}/Game 1 Screens.png"); await b.close()
asyncio.run(main(sys.argv[1] if len(sys.argv) > 1 else "/tmp/send/screens"))
