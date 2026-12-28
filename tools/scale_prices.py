#!/usr/bin/env python3
"""The Erin modifier (step 2 of the Erin test): each cat's upgrade prices times its own limit times 0.8, rounded UP to the price steps:
   python3 tools/scale_prices.py Super=1.18 Ninja=4.57 [write]
The limits come from tools/price_limits.py. Cats not named keep their prices. Each tier stays dearer than the one before.
Shop prices aren't touched: they are tested at 1.25 times, so 0.8 brings them back to what they are."""
import math, sys
X = {a.split("=")[0]: float(a.split("=")[1]) * 0.8 for a in sys.argv[1:] if "=" in a}
def up(v):
    a = math.ceil((v - 1e-6) / 50) * 50
    return max(50, a if a <= 1000 else math.ceil((v - 1e-6) / 250) * 250)
out, last, key = [], 0, None
for l in open("data/v2/upgrades.csv").read().split("\n"):
    f = l.split("|")
    if f[0] in X and len(f) > 13:
        if (f[0], f[1]) != key: key, last = (f[0], f[1]), 0
        old = int(f[13]); new = max(up(old * X[f[0]]), last + (50 if last < 1000 else 250) if last else 0); last = new
        if new != old: print(f"{f[0]:7}{f[1]}-{f[2]} {f[14]:22} {old:6} > {new}")
        f[13] = str(new); l = "|".join(f)
    out.append(l)
if "write" in sys.argv: open("data/v2/upgrades.csv", "w").write("\n".join(out))
