#!/usr/bin/env python3
"""Step 2 of the Erin test: the dearest upgrade prices that still just barely pass become the Original prices (upgrades.csv), rounded UP to the price steps:
   python3 tools/scale_prices.py shop=2 Super=1.1 Ninja=0.95 ... [write]
Each number is how many times today's Original prices the limit was (tools/price_limits.py prints the whole line). Each mode takes its own share of them
(modes.csv, `modes.rs`), so nothing else is applied here. Shop prices are the same in every mode: half of what `shop` says, so shop=2 leaves them alone.
A cat with no number of its own (Dart, Cafe, Glue, Ice have no test) stays as it is. Each tier stays dearer than the one before, each shop cat too."""
import math, sys
X = {a.split("=")[0]: float(a.split("=")[1]) * (0.5 if a.startswith("shop=") else 1) for a in sys.argv[1:] if "=" in a}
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
            old = int(f[cost]); new = after(old * x, last); last = new
            if new != old: print(f"{' '.join(f[:3]) if rows == '|' else f[0]:12} {f[14] if len(f) > 14 else '':22} {old:6} > {new}")
            f[cost] = str(new); l = rows.join(f)
        out.append(l)
    if "write" in sys.argv: open(path, "w").write("\n".join(out))
S = X.get("shop", 1)
run("data/v2/cats.csv", 1, ",", lambda f: ("shop", S))
run("data/v2/upgrades.csv", 13, "|", lambda f: ((f[0], f[1]), X.get(f[0], 1)))
