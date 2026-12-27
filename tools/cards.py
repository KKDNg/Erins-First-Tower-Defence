#!/usr/bin/env python3
"""Pictures of every cat card, straight from the real game with the layout grid on: one PNG per cat.

    python3 tools/cards.py [--out DIR]

Rows 1-3 are the three paths, tiers 1 to 4 left to right (nothing else bought). Row 4 is the cat as
bought, then its three fully upgraded builds. The exact numbers under each card come from data/v2.
"""
import argparse, asyncio, io, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image, ImageDraw, ImageFont
from playwright.async_api import async_playwright
import ruler, shots

NAMES = ["Dart Cat", "Mage Cat", "Tack Cat", "Cannon Cat", "Sniper Cookie", "Cat Cafe", "Glue Cat", "Ice Cat", "Ninja Cat", "Super Cat"]
rows = lambda f, sep: [l.rstrip("\n").split(sep) for l in open(f) if l.strip() and not l.startswith("#") and not l.startswith("cat" + sep)]
CATS = rows("data/v2/cats.csv", ","); UPS = rows("data/v2/upgrades.csv", "|")
n = lambda v: f"{v:g}"

def stats(k, b, spent):
    c = CATS[k]; f = [float(x) for x in c[1:11]]
    cost, rng, aps, stall, slow, blast, dmg, blimp, pierce, proj = f
    camo = c[12] == "true"; total = cost
    for u in UPS:
        if u[0] == c[0] and int(u[2]) <= b[int(u[1]) - 1]:
            d, bl, p, sp, r, bst, st, sl = map(float, u[3:11])
            dmg += d; blimp += bl; pierce += p; aps += sp; rng += r; blast += bst; stall += st; slow = min(1, slow + sl)
            camo |= u[11] == "1"; proj += float(u[12 - 0]) if len(u) > 14 else 0; total += float(u[-2])
    if c[0] == "Glue": slow = min(slow, .75)
    rtxt = "Whole Map" if rng > 60 else n(rng)
    if c[0] == "Cafe":
        speed = (10 if b[0] >= 2 else 0) + (10 if b[0] >= 3 else 0) + (20 if b[0] >= 4 else 0)
        give = []
        if speed: give.append(f"Speed +{speed}%")
        if b[0] >= 3: give.append("Pops Black And White")
        if b[0] >= 4: give.append("Damage +1")
        if b[1] >= 1: give.append("No Regrow")
        if b[1] >= 2: give.append("No Camo")
        if b[1] >= 3: give.append("No Lightning")
        if b[1] >= 4: give.append("No Fortified")
        m = []
        inc = 23 if b[2] >= 1 else 0
        if inc: m.append(f"{inc} A Round")
        if b[2] >= 2: m.append("10% Off")
        if b[2] >= 3: m.append("+1 A Layer In Its Circle")
        if b[2] >= 4: m.append("6.7% On Savings")
        return [f"Range {rtxt}  |  Total {spent}", "Gives: " + (", ".join((give + m)[:3]) or "More Range" if b != [0, 0, 0] else "Gives: Nothing Yet"[7:]), ", ".join((give + m)[3:]) or " "]
    l2 = f"Speed {n(aps)}  |  Range {rtxt}  |  Camo {'Yes' if camo else 'No'}"
    l1 = f"Damage {n(dmg)}  |  Blimp Bonus {n(blimp)}  |  Pierce {n(pierce)}"
    ex = [f"Total {spent}"]
    if c[0] == "Tack" and b[0] >= 3: ex.append("Hits All In Its Circle")
    elif proj > 1: ex.append(f"Projectiles {n(proj)}")
    if blast: ex.append(f"Blast {n(blast)}")
    if stall: ex.append(f"Stall {n(stall)} s")
    if slow and c[0] == "Glue": ex.append(f"Slow {n(slow * 100)}%")
    return [l1, l2, "  |  ".join(ex)]

async def main(out):
    os.makedirs(out, exist_ok=True); port = shots.serve()
    F = lambda s, b=False: ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if b else ""), s)
    async with async_playwright() as p:
        br = await p.chromium.launch(args=["--no-sandbox"])
        pg = await br.new_page(viewport={"width": 33 * 26, "height": 20 * 26}, device_scale_factor=2)
        errs = []; pg.on("pageerror", lambda e: errs.append(str(e)))
        await pg.goto(f"http://127.0.0.1:{port}/"); await pg.wait_for_function("window.EFTD")
        for k in range(10):
            cells = []
            for path in range(3):
                for t in range(1, 5):
                    b = [0, 0, 0]; b[path] = t; up = next(u for u in UPS if u[0] == CATS[k][0] and int(u[1]) == path + 1 and int(u[2]) == t)
                    cells.append((f"Path {path + 1}, Tier {t}: {up[-1]} ({up[-2]})", b))
            cells += [(f"No Upgrades ({CATS[k][1]})", [0, 0, 0])] + [(f"Fully Upgraded {'-'.join(map(str, b))}", b) for b in ([4, 2, 2], [2, 4, 2], [2, 2, 4])]
            U = 52; edge = round(U * 0.72); cw, ch, cap, head = 14 * U + edge, 17 * U + edge, 150, 58; gap = 24
            sheet = Image.new("RGB", (4 * (cw + gap) + gap, 90 + 4 * (ch + cap + head + gap)), "#E6ECDD"); d = ImageDraw.Draw(sheet)
            d.text((gap, 20), NAMES[k], font=F(48, True), fill="#2C2C2A")
            for i, (title, b) in enumerate(cells):
                r = await pg.evaluate("""([k,b])=>{ EFTD.startGame('EFTD2|0|999999|2323|'); const G=EFTD.G; let id=0;
                  for(let x=1;x<13&&!id;x++)for(let y=0;y<13&&!id;y++) if(G.can_place(k,x,y)) id=G.place(k,x,y);
                  let ok=true; b.forEach((n,p)=>{for(let i=0;i<n;i++) ok=ok&&!!G.upgrade(id,p+1)});
                  EFTD.set({selected:id,roundCard:false,pending:0}); const f=G.cat_card(id), a=new Float32Array(mem.buffer,G.floats_ptr(),f); return [id,ok,a[12]]; }""", [k, b])
                assert r[0] and r[1], (k, b, r)
                await pg.wait_for_timeout(60)
                im = await ruler.grab(pg, (16, 3, 30, 20))
                x, y = gap + (i % 4) * (cw + gap), 90 + (i // 4) * (ch + cap + head + gap)
                size = 28
                while d.textlength(title, font=F(size, True)) > cw: size -= 1
                d.text((x, y + 12), title, font=F(size, True), fill="#2C2C2A"); sheet.paste(im, (x, y + head))
                for j, l in enumerate(stats(k, b, r[2])):
                    size = 26
                    while d.textlength(l, font=F(size)) > cw: size -= 1
                    d.text((x, y + head + ch + 10 + j * 42), l, font=F(size), fill="#2C2C2A")
            sheet.convert("P", palette=Image.ADAPTIVE, colors=256).save(os.path.join(out, f"{k + 1:02d} {NAMES[k]} Cards.png"))
        await br.close(); print("errors:", errs[:3])

if __name__ == "__main__":
    a = argparse.ArgumentParser(); a.add_argument("--out", default="/tmp/eftd-cards"); asyncio.run(main(a.parse_args().out))
