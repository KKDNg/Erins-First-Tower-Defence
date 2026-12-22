"""Price curve: strength per dollar falls with the price, logarithmically.
ratio(P) = 1 - B * ln(P / P0): a $P0 item is the reference deal, dearer items get less strength per dollar.
Fair value F is what an item's strength is worth at the reference deal; the price P solves  P * ratio(P) = K * F.
Usage: python3 tools/towers_curve.py K [B]   (prints the new base costs and upgrade costs)"""
import math, sys, json
sys.path.insert(0, "tools")
import towers_calc as tc
from towers_data import U
P0 = 100.0
def ratio(P, B): return max(0.05, 1 - B * math.log(max(P, 1.0) / P0))
def price(F, B):
    lo, hi = 1.0, 1e6
    for _ in range(80):
        mid = (lo + hi) / 2
        if mid * ratio(mid, B) < F: lo = mid
        else: hi = mid
    return hi
def fair():
    out = {}
    for cat in tc.ORDER:
        rows = [x for x in U if x[0] == cat]
        c0 = tc.COST[cat]; v0 = tc.V(cat, []) or 1
        for path in (1, 2, 3):
            chain = []
            for x in sorted([r for r in rows if r[1] == path], key=lambda r: r[2]):
                before = tc.V(cat, chain); chain.append(x); after = tc.V(cat, chain)
                g = (after - before) / v0 + x[6] + (0.3 if x[4][8] else 0)
                if cat in ("Cat Cafe", "Glue Cat", "Ice Cat"):
                    g = [0.25, 0.45, 0.8, 1.3][x[2] - 1] * (1.2 if (cat == "Cat Cafe" and path == 3) else 1) + x[6] * 0.5
                g = max(g, 0.08 * x[2])
                out[(cat, path, x[2])] = c0 * g
    return out
def rnd(p): return int(round(p / 5) * 5) if p < 500 else int(round(p / 10) * 10) if p < 2000 else int(round(p / 50) * 50)
def build(K, B):
    F = fair(); up = {}
    for cat in tc.ORDER:
        for path in (1, 2, 3):
            prev = 0
            for t in range(1, 5):
                p = price(K * F[(cat, path, t)], B)
                p = max(p, prev * 1.15)   # tier 4 dearest on its path
                up[(cat, path, t)] = p; prev = p
    base = [price(K * tc.COST[c], B) for c in tc.ORDER]
    return [rnd(b) for b in base], {k: rnd(v) for k, v in up.items()}
if __name__ == "__main__":
    K = float(sys.argv[1]); B = float(sys.argv[2]) if len(sys.argv) > 2 else 0.1
    base, up = build(K, B)
    ok = all(base[i] < base[i + 1] for i in range(9))
    print("shop order rises:", ok, base)
    ups = [up[(c, p, t)] for c in tc.ORDER for p in (1, 2, 3) for t in (1, 2, 3, 4)]
    print("max upgrade", max(ups))
    json.dump({"base": base, "ups": ups}, open("/tmp/curve.json", "w"))
