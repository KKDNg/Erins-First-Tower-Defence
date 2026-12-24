"""Prices from the stress test (target/release/stress > /tmp/stress.csv; target/release/stress money > /tmp/stress_money.txt).
Strength V of a build = what it pops, weighted like the 100 rounds: 71% bloons, 29% Fish Blimp shells
(the average round's share), with a tenth of the bloon part only for builds that can see Camo.
A price P gives strength per dollar  ratio(P) = 1 - B ln(P / 100)  of the reference deal, so
P x ratio(P) = K x V. Then the owner's rules: shop prices rise, tiers rise, no upgrade beats a fresh
copy of the cat, multiples of 50 up to 1000 and of 250 from there.
Usage: python3 tools/stress_prices.py K [B]   (writes /tmp/curve.json for tools/apply_prices.py)"""
import csv, json, math, re, sys
sys.path.insert(0, "tools")
from towers_curve import price, rnd, step
PAYBACK = 15   # Cat Cafe path 3 is money: each tier pays for itself in about 15 rounds
def cafe3(path="/tmp/stress_money.txt"):
    """Prices for Cat Cafe path 3 from `stress money`: what each tier earns a round x PAYBACK
    (Bulk Buying costs what it saves on one team of four cats)."""
    t = open(path).read(); out = {2: rnd(float(re.search(r"10% of it \$(\d+)", t)[1]))}
    for n in (1, 3, 4): out[n] = rnd(PAYBACK * float(re.search(rf"tier {n}: \$(\d+)", t)[1]))
    return out
ORDER = ["Dart", "Mage", "Tack", "Cannon", "Sniper", "Cafe", "Glue", "Ice", "Ninja", "Super"]
def load(path="/tmp/stress.csv"):
    V = {}
    for r in csv.DictReader(open(path)):
        c, m, f = (float(r[k]) for k in ("crowd", "camo", "blimp"))
        V[r["cat"].split()[0] if r["cat"].split()[0] in ORDER else r["cat"].split()[-1], int(r["p1"]), int(r["p2"]), int(r["p3"])] = .71 * (.9 * c + .1 * m) + .29 * f
    return V
FLOOR = [100, 250, 350, 500]   # the least each tier costs
def isotonic(xs):
    """Closest rising sequence (in log terms)."""
    b = []
    for x in xs:
        b.append([math.log(x), 1])
        while len(b) > 1 and b[-2][0] > b[-1][0]:
            y, n = b.pop(); z, m = b.pop(); b.append([(y * n + z * m) / (n + m), n + m])
    return [math.exp(v) for v, n in b for _ in range(n)]
def build(K, B=0.1, V=None):
    CAFE3 = cafe3()
    V = V or load()
    # The shop prices stay as they are in cats.csv (the owner's), unless --shop is given.
    base = [int(l.split(",")[1]) for l in open("data/v2/cats.csv") if l.strip() and l[0] != "#" and not l.startswith("cat,")]
    if "--shop" in sys.argv:
        base = [rnd(p) for p in isotonic([price(K * max(V[c, 0, 0, 0], 0.5), B) for c in ORDER])]
        for i in range(1, 10):
            if base[i] <= base[i - 1]: base[i] = base[i - 1] + step(base[i - 1])
    ups, gains = [], []
    for c, b0 in zip(ORDER, base):
        v0 = max(V[c, 0, 0, 0], 0.5)
        for p in range(3):
            prev = 0
            for t in range(1, 5):
                def v(t, o): x = [o] * 3; x[p] = t; return V[(c, *x)]
                # the step's gain, averaged over a bare cat and one with its other paths at tier 2
                g = max((v(t, 0) - v(t - 1, 0) + v(t, 2) - v(t - 1, 2)) / 2, 0.08 * t * v0)
                P = max(FLOOR[t - 1], rnd(max(price(K * g, B), g * b0 / v0 if c not in ("Glue", "Ice", "Cafe") else 0)))
                if c == "Cafe" and p == 2: P = CAFE3[t]
                if P <= prev: P = prev + step(prev)
                ups.append(P); gains.append(g); prev = P
    return base, ups, gains
if __name__ == "__main__":
    K = float(sys.argv[1]); B = float(sys.argv[2]) if len(sys.argv) > 2 and sys.argv[2][0] != "-" else 0.1
    base, ups, gains = build(K, B)
    json.dump({"base": base, "ups": ups}, open("/tmp/curve.json", "w"))
    V = load()
    for i, c in enumerate(ORDER):
        print(f"{c:7} {base[i]:6}  V {V[c,0,0,0]:6.1f}  ", " | ".join(" ".join(str(x) for x in ups[i*12+p*4:i*12+p*4+4]) for p in range(3)))
