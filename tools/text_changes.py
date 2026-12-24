#!/usr/bin/env python3
"""A From / To picture of the upgrade descriptions that changed since a commit: python3 tools/text_changes.py [REF] -> /tmp/send/Description Changes.png"""
import subprocess, sys
from PIL import Image, ImageDraw, ImageFont
F = lambda s, b=1: ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/DejaVuSans{'-Bold' if b else ''}.ttf", s)
P = "data/v2/upgrade_text.csv"; new = open(P).read().split("\n")[1:121]
old = subprocess.run(["git", "show", f"{sys.argv[1] if len(sys.argv) > 1 else 'HEAD'}:{P}"], capture_output=True, text=True).stdout.split("\n")[1:121]
rows = [l.split("|") for l in open("data/v2/upgrades.csv") if l[0] != "#"]; names = [r[rows[0].index("name\n") if "name\n" in rows[0] else rows[0].index("name")].strip() for r in rows[1:]]
CATS = ["Dart Cat", "Mage Cat", "Tack Cat", "Cannon Cat", "Sniper Cookie", "Cat Cafe", "Glue Cat", "Ice Cat", "Ninja Cat", "Super Cat"]
def split(a, b):   # leave out the joke at the end when it is the same in both
    A, B = a.split(". "), b.split(". ")
    while len(A) > 1 and len(B) > 1 and A[-1] == B[-1]: A.pop(); B.pop()
    return [". ".join(x).rstrip(".") + "." for x in (A, B)]
ch = [(i, *split(a, b)) for i, (a, b) in enumerate(zip(old, new)) if a != b]; H, W = 34, 1500
im = Image.new("RGB", (W, 90 + len(ch) * H + len({i // 12 for i, _, _ in ch}) * 52), "#F7FFFB"); d = ImageDraw.Draw(im); y, last = 62, -1
for x, t, c in ((24, "Upgrade", "#4E5A44"), (330, "From", "#4E5A44"), (915, "To", "#189349")): d.text((x, 20), t, font=F(20), fill=c)
for k, (i, a, b) in enumerate(ch):
    if i // 12 != last: last = i // 12; d.rectangle((0, y + 6, W, y + 44), fill="#82916E"); d.text((24, y + 13), CATS[last], font=F(19), fill="#fff"); y += 52
    if k % 2: d.rectangle((0, y - 3, W, y + H - 4), fill="#E3F7EC")
    d.text((24, y + 3), names[i], font=F(16), fill="#2C2C2A")
    for x, t, c in ((330, a, "#7A3B3B"), (915, b, "#0F6B34")):
        s = 17
        while F(s, 0).getlength(t) > 570: s -= 1
        d.text((x, y + 3), t, font=F(s, 0), fill=c)
    y += H
im.save("/tmp/send/Description Changes.png"); print(len(ch), "changed")
