"""Adds bloons to the rounds with Fish Blimps until each holds the RBE in the RBE column of the Rounds tab (his request,
26 Dec, after their shells went from 500 hits to 230). It never takes a bloon away or brings in a new kind, so every
comment still fits its round. More Fish Blimps come first, each colour keeping its share of the round's RBE; what is
left over is Rainbows, then a few small bloons.
Since 28 Dec no round has more than 99 of one kind (his rule; a test checks it), so it must not be run on every round again.
Usage: python3 tools/fit_rounds.py [show] [was=500] [rounds=61,74]   (edits data/v2/rounds.csv, or only shows the plan; writes /tmp/fit.json)
"was" is the shell HP the rounds were last fitted for, which sets each colour's share. The RBE column is TARGET in
sheet_rounds.py: change it there too when the sheet's changes."""
import itertools, json, sys
from sheet_rounds import TARGET   # the RBE column
HP = {l.split(",")[0]: int(l.split(",")[2]) for l in open("data/v2/bloons.csv") if l.count(",") == 2 and l.strip()[-1].isdigit()}
C = ["Red", "Orange", "Yellow", "Green", "Blue", "Indigo", "Violet", "Black", "White", "Rainbow"]
V = {}
for i, c in enumerate(C[:9]): V[c] = i + 1 if i < 8 else 8
V["Rainbow"] = sum(V.values()) + HP["Rainbow"]
for i, c in enumerate(C):
    n = c + " Fish Blimp"
    inside = 10 * V["Rainbow"] if i == 0 else V["Violet Fish Blimp"] if c == "White" else sum(V[k + " Fish Blimp"] for k in C[:9]) if c == "Rainbow" else V[C[i - 1] + " Fish Blimp"]
    V[n] = HP[n] + inside
# What the comments count, and the one special Fish Blimp of round 100: round -> colours that keep their number.
FIXED = {76: ("Green", "Yellow", "Red"), 88: ("Black",), 90: ("White",), 92: ("Black",), 98: ("Rainbow",)}   # 98 is "Forty" since 26 Dec
LAST = (91, 99)          # their comments mention the single bloon at the end
SAME = {94: (0, 1)}      # "opposites attract": as many White as Black
FLOOR, LONGEST = 0.3, 6.0   # seconds between two Fish Blimps, at the least and at the most
is_fish = lambda b: b.endswith("Fish Blimp")
def one(b):
    n = " ".join(w for w in b.split() if w not in ("Camo", "Regrow", "Lightning", "Fortified"))
    return V[n] + ((230 if is_fish(b) else 23) if "Fortified" in b else 0)
def rbe(b, n): p = b.split("/"); return sum(one(p[i % len(p)]) for i in range(n))

def fit(n, g, old_hp):
    """New counts for the round's groups [name, count, gap, turn, delay]."""
    target = TARGET[n - 1]; c = [x[1] for x in g]; now = lambda d: sum(rbe(x[0], k) for x, k in zip(g, d))
    stays = lambda x: x[0].startswith("Camo Regrow Lightning") or any(x[0].endswith(k + " Fish Blimp") for k in FIXED.get(n, ()))
    free = [i for i, x in enumerate(g) if is_fish(x[0]) and not stays(x)]
    rest = now([0 if i in free else k for i, k in enumerate(c)])
    # each colour's share of the RBE with the old shells
    shells = lambda b: 2 if "Fortified" in b else 1
    was = lambda b: one(b) + (old_hp - HP["Red Fish Blimp"]) * (depth(b) + shells(b) - 1)
    # small bloons that can fill the last few: a plain group, or a mix whose bloons are all worth the same (Black/White)
    worth = lambda b: {one(p) for p in b.split("/")}
    small = [i for i, x in enumerate(g) if not is_fish(x[0]) and "Rainbow" not in x[0] and len(worth(x[0])) == 1 and i > 0 and not (n in LAST and i == len(g) - 1)]
    share = [c[i] * was(g[i][0]) for i in free]; best = None
    ideal = [(target - rest) * s / sum(share) / one(g[i][0]) for i, s in zip(free, share)]
    for d in itertools.product(*[range(max(c[i], int(x) - 2), max(c[i], int(x) + 3) + 1) for i, x in zip(free, ideal)]):
        e = c[:]
        for i, k in zip(free, d): e[i] = k
        if n in SAME and e[SAME[n][0]] != e[SAME[n][1]]: continue
        gap = target - now(e)
        if gap < 0: continue
        key = sum(abs(k - x) for k, x in zip(d, ideal)) + gap / 640 + (0 if small else gap % V["Rainbow"] / 8)
        if best is None or key < best[0]: best = (key, e, gap)
    _, e, gap = best or (0, c[:], target - now(c))
    rb = [i for i, x in enumerate(g) if x[0] == "Rainbow"][-1]
    pick = None
    for add in itertools.product(*[range(0, 17) for _ in small]):
        left = gap - sum(a * max(worth(g[i][0])) for a, i in zip(add, small))
        if left < 0: continue
        key = (left % V["Rainbow"], sum(add), max(add, default=0))
        if pick is None or key < pick[0]: pick = (key, add, left // V["Rainbow"])
    e[rb] += pick[2]
    for a, i in zip(pick[1], small): e[i] += a
    return e, now(e)
def depth(b):
    """Shells inside one Fish Blimp of this kind, its own included."""
    n = " ".join(b.split()[-3:]); i = C.index(n.split()[0]) + 1
    return i if i < 9 else 8 if i == 9 else sum(range(1, 9)) + 8 + 1

def main():
    show = "show" in sys.argv; old = next((int(a[4:]) for a in sys.argv if a.startswith("was=")), HP["Red Fish Blimp"]); L = open("data/v2/rounds.csv").read().rstrip("\n").split("\n"); R = {}
    for i, l in enumerate(L):
        f = l.split(",")
        if f[0].isdigit(): R.setdefault(int(f[0]), []).append([f[2], int(f[3]), float(f[4]), float(f[5]), float(f[6]), i])
    only = [int(x) for a in sys.argv if a.startswith("rounds=") for x in a[7:].split(",")]   # rounds=61,74: only these
    out = []
    for n, g in R.items():
        if not any(is_fish(x[0]) for x in g) or only and n not in only: continue
        before = sum(rbe(x[0], x[1]) for x in g); new, after = fit(n, g, old); rows = []
        gaps = [x[2] for x in g if is_fish(x[0]) and x[1] > 1] or [1.5]
        for x, k in zip(g, new):
            o = x[1]; rows.append([x[0], o, k, x[2]])
            if k == o: continue
            # the group takes as long as before, so the round comes as thick and fast as it did
            low, top = (FLOOR, LONGEST) if is_fish(x[0]) else (0.04, 1.5)
            if o == 1: gap = turn = round(sum(gaps) / len(gaps), 2) if is_fish(x[0]) else 0.3
            else: r = (o - 1) / (k - 1); gap, turn = (min(top, max(low, v * r)) for v in (x[2], x[3]))
            x[1], x[2], x[3] = k, gap, turn; rows[-1][3] = round(gap, 2)
            f = L[x[5]].split(","); f[3:6] = [str(k), f"{gap:.2f}", f"{turn:.2f}"]; L[x[5]] = ",".join(f)
        send = sum(x[4] + (x[1] - 1) * x[2] for x in g)
        out.append(dict(round=n, target=TARGET[n - 1], before=before, after=after, send=round(send, 1), rows=rows))
        print(n, TARGET[n - 1], f"{before} -> {after}", "off", after - TARGET[n - 1], f"send {send:.0f} s;", "; ".join(f"{b.replace(' Fish Blimp', ' FB')} {o}>{k} @{t}" for b, o, k, t in rows if o != k))
    json.dump(out, open("/tmp/fit.json", "w"))
    if not show: open("data/v2/rounds.csv", "w").write("\n".join(L) + "\n")
if __name__ == "__main__": main()
