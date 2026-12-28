#!/usr/bin/env python3
"""Every price (shop and upgrades) times one number, rounded UP to the price steps (his request, 28 Dec):
   python3 tools/scale_prices.py 1.122 0.8 [write]
The first number is the dearest the game can get with every test still won without losing a life (`plan Super all=1.12`, `PRICES=1.25 balance`),
the second his 80%. No price goes up, and each tier stays dearer than the one before."""
import math, sys
X = float(sys.argv[1]) * float(sys.argv[2]); WRITE = "write" in sys.argv
def up(p):
    v = p * X - 1e-6
    a = math.ceil(v / 50) * 50
    return max(50, a if a <= 1000 else math.ceil(v / 250) * 250)
def after(last): return last + (50 if last < 1000 else 250)
def do(path, sep, col, reset):
    out, last, key = [], 0, None
    for l in open(path).read().split("\n"):
        f = l.split(sep)
        if l.startswith("#") or len(f) <= col or not f[col].strip().isdigit(): out.append(l); continue
        k = reset(f)
        if k != key: key, last = k, 0
        old = int(f[col]); new = min(old, max(up(old), after(last) if last else 0)); last = new
        if new != old: print(f"{' '.join(f[:3]) if sep == '|' else f[0]:14} {f[-1] if sep == '|' else 'Shop':22} {old:6} > {new}")
        f[col] = str(new); out.append(sep.join(f))
    if WRITE: open(path, "w").write("\n".join(out))
do("data/v2/cats.csv", ",", 1, lambda f: "shop")
do("data/v2/upgrades.csv", "|", 13, lambda f: (f[0], f[1]))
