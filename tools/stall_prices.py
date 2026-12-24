"""Ice Cat and Glue Cat upgrade prices, from `target/release/stress stall > /tmp/stall.csv` (3 minutes).
A freeze or a slow makes every cat around it stronger, so an upgrade is worth the share it adds to a team
x what that team cost, averaged over an early, a middle and a late team of four cats. Weights as in
stress_prices.py (71% bloons, 29% Fish Blimps). Never less than FLOOR; tiers rise.
Changes only those two cats in data/v2/upgrades.csv, so run it after apply_prices.py.
Usage: python3 tools/stall_prices.py [--write]"""
import csv, sys
sys.path.insert(0, "tools")
from stress_prices import rnd, step
FLOOR = [250, 500, 750, 1000]
V = {}
for r in csv.DictReader(open("/tmp/stall.csv")):
    k = (r["cat"].split()[0], int(r["p1"]), int(r["p2"]), int(r["p3"]))
    share = .71 * (.9 * float(r["crowd"]) + .1 * min(float(r["camo"]), 1)) + .29 * float(r["blimp"])
    V[k] = V.get(k, 0) + share * int(r["team"]) / 3
P = {}
for c in ("Glue", "Ice"):
    for p in range(3):
        prev = 0
        for t in range(1, 5):
            def v(t, o): x = [o] * 3; x[p] = t; return V[(c, *x)]
            g = (v(t, 0) - v(t - 1, 0) + v(t, 2) - v(t - 1, 2)) / 2
            n = max(rnd(max(g, 1)), FLOOR[t - 1])
            if n <= prev: n = prev + step(prev)
            P[c, p + 1, t] = prev = n
            print(c, p + 1, t, "worth", round(g), "price", n)
if "--write" in sys.argv:
    f = "data/v2/upgrades.csv"; L = open(f).read().split("\n")
    for i, l in enumerate(L):
        x = l.split("|")
        if len(x) > 13 and x[0].split()[0] in ("Glue", "Ice"): x[13] = str(P[x[0].split()[0], int(x[1]), int(x[2])]); L[i] = "|".join(x)
    open(f, "w").write("\n".join(L))
