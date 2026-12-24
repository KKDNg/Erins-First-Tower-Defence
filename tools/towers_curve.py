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
def load_csv():
    """Put the sheet's current stats (data/v2) into the power model."""
    cats = [l.rstrip("\n").split(",") for l in open("data/v2/cats.csv") if l.strip() and not l.startswith("#") and not l.startswith("cat,")]
    ups = [l.rstrip("\n").split("|") for l in open("data/v2/upgrades.csv") if l.strip() and not l.startswith("#") and not l.startswith("cat|")]
    for i, c in enumerate(cats):
        b = list(tc.BASE[tc.ORDER[i]])
        b[0], b[1], b[2], b[3] = float(c[7]), float(c[8]), float(c[9]), float(c[3])
        b[4] = float(c[2]) if c[2] != "99" else 0
        tc.BASE[tc.ORDER[i]] = tuple(b)
    new = []
    for old, u in zip(tc.U, ups):
        assert (old[0].split()[-1] if old[0].startswith("Cat") else old[0].split()[0])[:4] == u[0][:4] and old[1] == int(u[1]) and old[2] == int(u[2]), (old[:3], u[:3])
        st = (float(u[3]), float(u[4]), float(u[5]), float(u[6]), float(u[7]), float(u[8]), float(u[9]), float(u[10]), float(u[11]))
        new.append((old[0], old[1], old[2], old[3], st, old[5], old[6], old[7], old[8]))
    tc.U[:] = new
    import towers_data
    towers_data.U[:] = new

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
def rnd(p):
    """The owner's rule (24 Dec): multiples of 50 up to 1000, of 250 from there, so Cat Cafe's 10% off is always a whole number."""
    q = max(50, int(round(p / 50.0)) * 50)
    return q if q < 1000 else int(round(p / 250.0)) * 250


def step(p):
    """From one price to the next: 100 under 1000 (50 looks too close on a card), 250 from there."""
    return 250 if p >= 1000 else min(100, 1000 - p)


CAFE3 = {1: 750, 2: 1000, 3: 3000, 4: 3750}   # Cat Cafe path 3 is money: priced by payback, not by the power model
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
    base = [rnd(b) for b in base]
    for i in range(1, 10):
        if base[i] <= base[i - 1]: base[i] = base[i - 1] + step(base[i - 1])
    out = {}
    for cat in tc.ORDER:
        for path in (1, 2, 3):
            prev = 0
            for t in range(1, 5):
                p = rnd(up[(cat, path, t)])
                if cat == "Cat Cafe" and path == 3: p = CAFE3[t]
                if p <= prev: p = prev + step(prev)   # each tier dearer than the one before
                out[(cat, path, t)] = p; prev = p
    return base, out
if __name__ == "__main__":
    load_csv()
    K = float(sys.argv[1]); B = float(sys.argv[2]) if len(sys.argv) > 2 else 0.1
    base, up = build(K, B)
    ok = all(base[i] < base[i + 1] for i in range(9))
    print("shop order rises:", ok, base)
    ups = [up[(c, p, t)] for c in tc.ORDER for p in (1, 2, 3) for t in (1, 2, 3, 4)]
    print("max upgrade", max(ups))
    json.dump({"base": base, "ups": ups}, open("/tmp/curve.json", "w"))
