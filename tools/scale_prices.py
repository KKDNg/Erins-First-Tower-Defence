#!/usr/bin/env python3
"""The Erin modifier (step 2 of the Erin test): the dearest prices that still just barely pass, times 0.5 (his number since 30 Dec; it was 0.8),
rounded UP to the price steps:   python3 tools/scale_prices.py shop=2 Super=1.9 Ninja=1.9 ... [write]
Each number is how many times today's prices the limit was (tools/price_limits.py prints the whole line). `shop` is for every shop price.
A cat with no number of its own (Dart, Cafe, Glue, Ice have no test) takes the one for the shop, so with shop=2 it stays as it is.
Each tier stays dearer than the one before, each shop cat too. Loyalty Card stays 125."""
import math, sys
MOD = 0.5
X = {a.split("=")[0]: float(a.split("=")[1]) * MOD for a in sys.argv[1:] if "=" in a}
def up(v):
    a = math.ceil((v - 1e-6) / 50) * 50
    return max(50, a if a <= 1000 else math.ceil((v - 1e-6) / 250) * 250)
def after(v, last): return max(up(v), last + (50 if last < 1000 else 250) if last else 0)
def run(path, cost, rows, each):
    out, last, key = [], 0, None
    for l in open(path).read().split("\n"):
        f = l.split(rows)
        if len(f) > cost and f[cost].isdigit():
            k, x = each(f)
            if k != key: key, last = k, 0
            old = int(f[cost]); new = 125 if old == 125 else after(old * x, last); last = new
            if new != old: print(f"{' '.join(f[:3]) if rows == '|' else f[0]:12} {f[14] if len(f) > 14 else '':22} {old:6} > {new}")
            f[cost] = str(new); l = rows.join(f)
        out.append(l)
    if "write" in sys.argv: open(path, "w").write("\n".join(out))
S = X.get("shop", 1)
run("data/v2/cats.csv", 1, ",", lambda f: ("shop", S))
run("data/v2/upgrades.csv", 13, "|", lambda f: ((f[0], f[1]), X.get(f[0], S)))
