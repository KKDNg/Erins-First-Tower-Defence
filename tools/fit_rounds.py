"""Fits rounds 45-100 to the RBE column of the Rounds tab without rebuilding them: every row, bloon and
Fish Blimp stays where it can, and the Rainbows (then the last small bloons) make up the difference.
Usage: python3 tools/fit_rounds.py <sheet.xlsx>   (edits data/v2/rounds.csv, writes /tmp/fit.json)"""
import json, sys, itertools, openpyxl
H = dict(Red=1, Orange=2, Yellow=3, Green=4, Blue=5, Indigo=6, Violet=7, Black=8, White=8, Rainbow=64)
F = dict(Red=1140, Orange=1640, Yellow=2140, Green=2640, Blue=3140, Indigo=3640, Violet=4140, Black=4640, White=4640, Rainbow=28260)
KEEP = (91, 99)   # their comments mention the single bloon at the end
def one(b):
    w = b.split(); fish = w[-1] == "Blimp"; c = w[-3] if fish else w[-1]
    v = F[c] if fish else H[c]
    if "Fortified" in w: v += 22 * (500 if fish else 20 if c == "Rainbow" else 1)
    return v
def rbe(b, n): p = b.split("/"); return sum(one(p[i % len(p)]) for i in range(n))
def main():
    w = openpyxl.load_workbook(sys.argv[1], data_only=True)["Rounds"]
    T = {int(r[0].value): int(r[7].value) for r in w.iter_rows(min_row=2) if isinstance(r[0].value, (int, float))}
    L = open("data/v2/rounds.csv").read().rstrip("\n").split("\n")
    R = {}
    for i, l in enumerate(L):
        f = l.split(",")
        if f[0].isdigit(): R.setdefault(int(f[0]), []).append([i, f[2], int(f[3]), float(f[4]), float(f[5]), float(f[6])])
    out = []
    for n in range(45, 101):
        g = R[n]; old = [x[2] for x in g]; cur = lambda c: sum(rbe(x[1], k) for x, k in zip(g, c)); c = old[:]
        rb = [i for i, x in enumerate(g) if x[1] == "Rainbow"]; big = [i for i, x in enumerate(g) if "Fish" in x[1]]
        # Rainbows first; a Fish Blimp only goes when the Rainbows can't cover it (fewest Blimps
        # removed, then the Rainbow count closest to the old one, at least a fifth of it)
        if n == 48:
            c = [3, 152, 6]   # by hand: a Fortified Rainbow is 504 now, so ten would be twice the round
        else:
            R0 = sum(old[i] for i in rb); choice = None
            for total in range(0, 5):
                for rem in itertools.product(*[range(0, min(total, old[i] - 1) + 1) for i in big]):
                    if sum(rem) != total: continue
                    d = c[:]
                    for i, k in zip(big, rem): d[i] -= k
                    for i in rb: d[i] = 0
                    k = (T[n] - cur(d)) // 64
                    if k < max(len(rb), R0 // 5): continue
                    if n == 92 and d[1] != old[1] or n == 94 and d[0] != d[1]: continue   # counts their comments mention
                    key = (max(rem, default=0), abs(k - R0), rem)
                    if choice is None or key < choice[0]: choice = (key, d, k)
                if choice and choice[2] <= 2 * R0 + 20: break
            _, c, k = choice
            for i in rb: c[i] = max(1, k * old[i] // R0)
            c[rb[-1]] += k - sum(c[i] for i in rb)
            small = [i for i, x in enumerate(g) if i not in rb and i not in big and i > 0 and not (n in KEEP and i == len(g) - 1)]
            best = (T[n] - cur(c), 0, c)
            if small:
                for back in range(0, 3):
                    d = c[:]
                    if back:
                        if not rb or d[rb[-1]] <= back: continue
                        d[rb[-1]] -= back
                    rngs = [range(max(1, d[i] - 8), d[i] + 9) if d[i] < 40 else range(d[i] - 4, d[i] + 5) for i in small]
                    for v in itertools.product(*rngs):
                        e = d[:]
                        for i, k in zip(small, v): e[i] = k
                        gap = T[n] - cur(e)
                        key = (abs(gap), sum(abs(a - b) for a, b in zip(e, old) ))
                        if gap >= 0 and key < best[:2]: best = (*key, e)
            c = best[2]
        for x, k, o in zip(g, c, old):
            if k == o: continue
            # same time on screen: spread the bloons over the group's old length
            parts = len(x[1].split("/")); cap = 6.0 if "Fish" in x[1] else 1.5
            r = (o - 1) / (k - 1) if k > 1 and o > 1 else 1
            gap, turn = (0.0, 0.0) if k == 1 else (min(cap, x[3] * r), min(cap * parts, x[4] * r))
            if k > 1 and o == 1: gap = turn = 0.3
            if k > 1: gap, turn = max(0.04, gap), max(0.04, turn)
            x[2], x[3], x[4] = k, gap, turn
            f = L[x[0]].split(","); f[3] = str(k); f[4] = f"{gap:.2f}"; f[5] = f"{turn:.2f}"; L[x[0]] = ",".join(f)
        out.append(dict(round=n, target=T[n], before=cur(old), after=cur(c), rows=[[x[1], o, k, round(x[3], 2), round(x[4], 2)] for x, o, k in zip(g, old, c)]))
    open("data/v2/rounds.csv", "w").write("\n".join(L) + "\n")
    json.dump(out, open("/tmp/fit.json", "w"))
    for r in out:
        print(r["round"], r["target"], r["before"], "->", r["after"], "off", r["after"] - r["target"], "; ".join(f"{b.replace(' Fish Blimp',' FB')} {o}>{k}" for b, o, k, *_ in r["rows"] if o != k))
main()
