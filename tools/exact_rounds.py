#!/usr/bin/env python3
"""Puts every round exactly on the RBE column of the Rounds tab with the fewest changes (his request, 28 Dec): a few Rainbows and small bloons
more or less, a Fish Blimp only when that can't do it. Never more than 99 of one kind, never a new kind, and what a comment counts stays.
    python3 tools/exact_rounds.py [write]     (edits data/v2/rounds.csv; /tmp/exact.json holds the changed rows)
Round 48 stays smaller on purpose (his yes, 27 Dec), round 39 is black and yellow all the way, and round 63 (only Rainbows and Fish Blimps before) got one Violet by hand."""
import collections, itertools, json, sys
from fit_rounds import one, rbe, FIXED, is_fish
from sheet_rounds import TARGET
SKIP = {48, 39, 63}; ONE = {(91, "Orange"), (99, "Red")}; WORDS = ("Camo", "Regrow", "Lightning", "Fortified")
def shown(g):
    c = collections.Counter()
    for b, n in g:
        p = b.split("/")
        for i in range(n): c[p[i % len(p)]] += 1
    return max(c.values())
def solve(n, g):
    need = TARGET[n - 1] - sum(rbe(b, c) for b, c in g)
    if not need: return None
    opts = []
    for i, (b, c) in enumerate(g):
        k = len(b.split("/")); fixed = (n, b) in ONE or any(b.endswith(x + " Fish Blimp") for x in FIXED.get(n, ())) or (n == 94 and i < 2)
        v = sum(one(p) for p in b.split("/"))
        if fixed: d = [(0, 0, 0)]
        elif is_fish(b): d = [(x, x * v, 200 * abs(x)) for x in range(-5, 4) if c + x > 0]
        elif k > 1: d = [(x * k, x * v, 3 * abs(x)) for x in range(-3, 4)]
        elif "Rainbow" in b: d = [(x, x * v, 2 * abs(x) + (0 if x <= 0 else 6)) for x in range(-min(c - 1, 60), 25)]
        else: d = [(x, x * v, abs(x)) for x in range(-(c - 1), 13)]
        opts.append(d)
    if n == 94: opts[0] = [(x, x * 2 * one("White Fish Blimp"), 400 * abs(x)) for x in range(-2, 2)]   # as many White as Black
    # cheapest way to every sum, group by group
    best = {0: (0, ())}
    for d in opts:
        nxt = {}
        for s, (cost, how) in best.items():
            for x, dv, dc in d:
                t = s + dv; q = cost + dc
                if t not in nxt or q < nxt[t][0]: nxt[t] = (q, how + (x,))
        best = nxt if len(nxt) < 60000 else dict(sorted(nxt.items(), key=lambda z: z[1][0])[:60000])
    how = list(best[need][1])
    if n == 94: how[1] = how[0]
    return how
def main():
    L = open("data/v2/rounds.csv").read().rstrip("\n").split("\n"); R = {}; row = 1; out = []
    for i, l in enumerate(L):
        f = l.split(",")
        if f[0].isdigit(): row += 1; R.setdefault(int(f[0]), []).append((f, i, row))
    for n, g in R.items():
        if n in SKIP: continue
        old = [(f[2], int(f[3])) for f, _, _ in g]; how = solve(n, old)
        if how is None: continue
        new = [(b, c + x) for (b, c), x in zip(old, how)]; after = sum(rbe(b, c) for b, c in new)
        assert after == TARGET[n - 1] and shown(new) <= 99, (n, after, shown(new))
        print(n, "; ".join(f"{b.replace(' Fish Blimp', ' FB')} {c}>{c + x}" for (b, c), x in zip(old, how) if x))
        for (f, i, r), x in zip(g, how):
            if not x: continue
            c = int(f[3]); k = c + x; low, top = (0.3, 6.0) if is_fish(f[2]) else (0.04, 1.5)
            if k == 1: gap = turn = 0.0
            elif c == 1: gap = turn = 0.3
            else: q = (c - 1) / (k - 1); gap, turn = (min(top, max(low, float(v) * q)) for v in f[4:6])   # the group takes as long as before
            f[3:6] = [str(k), f"{gap:.2f}", f"{turn:.2f}"]; L[i] = ",".join(f); out.append([r, k, float(f[4]), float(f[5]) if "/" in f[2] and f[4] != f[5] else None, f[2], n])
    json.dump(out, open("/tmp/exact.json", "w"))
    if "write" in sys.argv: open("data/v2/rounds.csv", "w").write("\n".join(L) + "\n")
if __name__ == "__main__": main()
