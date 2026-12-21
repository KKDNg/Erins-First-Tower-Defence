#!/usr/bin/env python3
"""Builds the 100 rounds to the RBE column of the sheet's Rounds tab.

Writes data/v2/rounds.csv (the game reads it) and data/v2/rounds_sheet.json
(the same groups, for copying into the Rounds tab).
"""
import json

NAMES = ["Red", "Orange", "Yellow", "Green", "Blue", "Indigo", "Violet", "Black", "White", "Rainbow"]
NAMES += [n + " Fish Blimp" for n in NAMES]
RBE = dict(zip(NAMES, [1, 2, 3, 4, 5, 6, 7, 8, 8, 50, 1000, 1500, 2000, 2500, 3000, 3500, 4000, 4500, 4500, 27000]))
SHELL = {n: (500 if "Fish" in n else 6 if n == "Rainbow" else 1) for n in NAMES}
WORDS = ["Camo", "Regrow", "Lightning", "Fortified"]

# The sheet's RBE column, rounds 1-100.
TARGET = """20 35 35 71 59 57 75 92 90 204 78 80 169 145 151 152 48 240 141 66 230 176 154 43 210 207 535 138 260 207
406 495 72 778 1015 760 1202 1157 1620 616 2040 517 1198 1150 2289 684 1598 2752 4771 3540 2030 3447 2248 4872 5296 2496
4344 5780 4270 3164 6530 8247 14413 6264 18966 7496 6410 5628 6680 13184 9280 10280 11256 18054 25402 6240 22596 26382
45804 16656 44506 52320 25080 51480 30704 27040 63008 63600 64384 2756 71160 117408 62936 178112 80860 238952 69984
327456 47424 67200"""
TARGET = [int(x) for x in TARGET.split()]
# 21 Dec: the owner raised the RBE of rounds 50-100 to 23 times these.
LATE = 23
BASE = TARGET
TARGET = [t * LATE if rnd >= 50 else t for rnd, t in enumerate(BASE, 1)]

# BTD6 round lengths in seconds (bloonswiki.com, List of rounds in BTD6).
BTD6_S = """17.5 19 16.7 17.3 16.5 18.7 26.8 28.9 19 48 19.2 17.4 32.2 26.6 25 16 5 26.8 15.8 5.3 18.1 8 6.8 9 21.1
14.5 34.3 5 15.3 13.1 15.9 28 25.3 36 33.8 21 43.5 29.1 37.9 1 46.2 11.6 9.3 23.7 53.1 7 24.7 55.7 50 29 24.1 20.6 35
19.4 29.8 16.2 26.2 44 26.2 1 20 48.3 42.3 9.5 62 22.8 26.4 8.4 42.1 41.1 16.6 21.7 27 82.4 22.6 1.8 58.9 90 60 2 26.5
35.7 60.2 25 10 20.9 10 14.6 20.7 11.9 30 35 20 15 50.8 32.1 5 30 12 0.1"""
BTD6_S = [float(x) for x in BTD6_S.split()]

# Property column of the sheet: which round's first group carries it.
PROPERTY = {8: "Lightning", 31: "Lightning", 32: "Regrow", 43: "Camo", 48: "Fortified", 49: "Regrow", 54: "Lightning",
            61: "Fortified", 62: "Camo", 66: "Regrow", 74: "Fortified", 77: "Lightning", 81: "Camo", 83: "Regrow",
            87: "Fortified"}

STYLE = {}
for debut in (1, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95):
    for i, s in enumerate(["large", "medium", "small", "tight"]):
        STYLE[debut + i] = s
STYLE.update({24: "song", 39: "song", 49: "mix", 54: "calm", 59: "tightmix"})

# Which bloons make up each round: (bloons, share of the round's RBE).
# A share of 0 takes whatever RBE is left.
R, O, Y, G, B, I, V, K, W, X = NAMES[:10]
rF, oF, yF, gF, bF, iF, vF, kF, wF, xF = NAMES[10:]
def mix(*n): return "/".join(n)
RECIPE = {
    1: [(R, 0)], 2: [(R, 0)], 3: [(R, 0)], 4: [(R, 0)],
    5: [(O, 0)], 6: [(O, .5), (R, 0)], 7: [(R, .25), (O, 0)], 8: [(O, .2), (R, .3), (O, 0)], 9: [(R, .2), (O, 0)],
    10: [(Y, 0)], 11: [(O, .3), (Y, 0)], 12: [(Y, .5), (O, 0)], 13: [(O, .3), (Y, .5), (mix(Y, O), 0)], 14: [(R, .2), (O, .3), (Y, 0)],
    15: [(G, 0)], 16: [(Y, .4), (G, 0)], 17: [(G, 0)], 18: [(G, .5), (Y, 0)], 19: [(Y, .3), (mix(G, Y), .3), (G, 0)],
    20: [(B, 0)], 21: [(G, .4), (B, 0)], 22: [(B, .6), (mix(G, Y), 0)], 23: [(B, 0)],
    25: [(I, 0)], 26: [(B, .4), (I, 0)], 27: [(G, .25), (B, .35), (I, 0)], 28: [(I, 0)], 29: [(Y, .3), (B, .3), (I, 0)],
    30: [(V, 0)], 31: [(B, .4), (I, .3), (V, 0)], 32: [(I, .3), (mix(B, I, V), .4), (V, 0)], 33: [(V, 0)], 34: [(G, .2), (B, .3), (mix(I, V), 0)],
    35: [(K, 0)], 36: [(V, .4), (K, 0)], 37: [(mix(B, I, V), .3), (K, 0)], 38: [(V, .3), (K, .4), (mix(K, V), 0)],
    40: [(W, 0)], 41: [(K, .4), (W, 0)], 42: [(mix(K, W), .7), (V, 0)], 43: [(K, .3), (W, .3), (mix(K, W, V), 0)], 44: [(mix(K, W), .5), (V, .2), (K, 0)],
    45: [(X, 0)], 46: [(mix(K, W), .4), (X, 0)], 47: [(V, .15), (mix(K, W), .3), (X, 0)], 48: [(X, .15), (mix(K, W), .35), (X, 0)],
    51: [(mix(K, W), .3), (X, 0)], 52: [(rF, .29), (X, .5), (mix(K, W), 0)], 53: [(rF, .45), (X, 0)],
    55: [(X, .2), (oF, .57), (X, 0)], 56: [(X, .4), (rF, .4), (mix(K, W), 0)], 57: [(rF, .46), (oF, .35), (X, 0)],
    58: [(X, .3), (rF, .35), (oF, .26), (mix(K, W), 0)],
    60: [(yF, .63), (X, 0)], 61: [(rF, 0)], 62: [(rF, .25), (oF, .36), (X, 0)], 63: [(yF, .42), (oF, .31), (rF, .2), (X, 0)],
    64: [(rF, .32), (oF, .48), (X, 0)],
    65: [(gF, .79), (X, .1), (rF, 0)], 66: [(yF, .53), (rF, .27), (X, 0)], 67: [(yF, .31), (gF, .39), (rF, 0)],
    68: [(oF, .53), (rF, .35), (X, 0)], 69: [(gF, .37), (yF, .3), (oF, .22), (X, 0)],
    70: [(bF, .68), (yF, .15), (X, 0)], 71: [(gF, .54), (yF, .21), (rF, .21), (X, 0)], 72: [(bF, .29), (gF, .48), (yF, 0)],
    73: [(bF, .53), (gF, .22), (yF, .18), (X, 0)],
    74: [(yF, .72), (gF, .14), (X, 0)],
    75: [(iF, .55), (bF, .23), (gF, .2), (X, 0)], 76: [(gF, .4), (yF, .32), (rF, .16), (X, 0)],
    77: [(bF, .4), (iF, .31), (gF, .22), (X, 0)], 78: [(iF, .53), (bF, .34), (rF, .11), (X, 0)],
    79: [(iF, .38), (bF, .33), (gF, .22), (X, 0)],
    80: [(vF, .48), (iF, .21), (bF, .18), (X, 0)], 81: [(vF, .36), (iF, .31), (bF, .2), (yF, 0)],
    82: [(vF, .46), (iF, .27), (bF, .17), (X, 0)], 83: [(vF, .32), (iF, .28), (gF, .3), (X, 0)],
    84: [(vF, .47), (iF, .27), (bF, .23), (X, 0)],
    85: [(kF, .59), (vF, .26), (X, 0)], 86: [(kF, .5), (vF, .3), (iF, .13), (X, 0)],
    87: [(kF, .25), (vF, .32), (iF, .28), (X, 0)], 88: [(kF, .5), (vF, .25), (bF, .19), (X, 0)],
    89: [(kF, .42), (vF, .31), (iF, .22), (X, 0)],
    90: [(wF, 0)], 91: [(wF, .38), (kF, .32), (vF, .22), (X, 0)], 92: [(wF, .27), (kF, .27), (vF, .24), (iF, 0)],
    93: [(wF, .36), (kF, .29), (vF, .19), (X, 0)], 94: [(wF, .28), (kF, .28), (vF, .22), (iF, 0)],
    95: [(xF, .67), (kF, .17), (wF, 0)], 96: [(xF, .68), (wF, .15), (kF, .11), (X, 0)], 97: [(vF, .4), (wF, .26), (kF, .26), (X, 0)],
    98: [(xF, .74), (wF, .11), (kF, .11), (vF, 0)], 99: [(kF, .28), (wF, .28), (vF, .25), (iF, 0)],
}

FILL_ORDER = ["Rainbow", "White", "Black", "Violet", "Indigo", "Blue", "Green", "Yellow", "Orange", "Red"]
DEBUT = dict(zip(NAMES, [1, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95]))


def item_rbe(name):
    words = name.split()
    fort = "Fortified" in words
    base = " ".join(w for w in words if w not in WORDS)
    return RBE[base] + (22 * SHELL[base] if fort else 0)


def rbe_of(bloons, count):
    parts = bloons.split("/")
    return sum(item_rbe(parts[i % len(parts)]) for i in range(count))


def count_for(bloons, rbe):
    parts = bloons.split("/")
    each = sum(item_rbe(p) for p in parts) / len(parts)
    return max(1, round(rbe / each))


def filler(rnd, left, groups):
    """Top up with small bloons so the round's RBE comes out exactly."""
    last = groups[-1][0]
    while left > 0:
        for n in FILL_ORDER:
            if DEBUT[n] < rnd and RBE[n] <= left or n == "Red":
                c = left // RBE[n]
                # merge into an existing plain group of the same bloon
                for g in groups:
                    if g[0] == n:
                        g[1] += c
                        break
                else:
                    groups.append([n, c])
                left -= c * RBE[n]
                break


def compose(rnd):
    # Rounds 61 and 90 are built straight to the target: at the old size one
    # blimp alone was over it. The rest keep their mix, with 23 times the count.
    if rnd >= 50 and rnd not in (61, 90):
        return [[bloons, n * LATE] for bloons, n in build(rnd, BASE[rnd - 1])]
    return build(rnd, TARGET[rnd - 1])


def build(rnd, target):
    prop = PROPERTY.get(rnd)
    if rnd == 24:  # "song" pattern with one camo Red on the end
        return [["Blue", 4], [mix(G, Y, O, R), 4], [mix(B, R), 4], ["Camo Red", 1]]
    if rnd == 39:  # black and yellow, three verses
        each = target // 11
        c = [each // 3, each // 3, each - 2 * (each // 3)]
        groups = [[mix(K, Y), 2 * n] for n in c]
        filler(rnd, target - each * 11, groups)
        return groups
    if rnd == 49:  # Skittles: regrowing rainbows, then every colour
        groups = [["Regrow Rainbow", 30], [mix(R, O, Y, G, B, I, V), 7 * 40], ["Rainbow", 0]]
        groups[2][1] = (target - 30 * 50 - 40 * 28) // 50
        filler(rnd, target - sum(rbe_of(*g) for g in groups), groups)
        return groups
    if rnd == 54:  # calm before the storm
        groups = [["Lightning Red", 12], ["Rainbow", 0]]
        groups[1][1] = (target - 12) // 50
        filler(rnd, target - sum(rbe_of(*g) for g in groups), groups)
        return groups
    if rnd == 59:  # tight mix
        groups = [[mix(K, W), 60], [X, 30], [rF, 2], [mix(V, X), 10]]
        filler(rnd, target - sum(rbe_of(*g) for g in groups), groups)
        return groups
    if rnd == 50:
        return finish(rnd, [[rF, 3]], target)
    if rnd == 100:  # one fortified, everything Rainbow Fish Blimp, then a plain one
        return finish(rnd, [["Camo Regrow Lightning Fortified " + xF, 1], [xF, 1]], target)
    groups = []
    for k, (bloons, share) in enumerate(RECIPE[rnd]):
        if k == 0 and prop:
            bloons = "/".join(f"{prop} {p}" for p in bloons.split("/"))
        used = sum(rbe_of(*g) for g in groups)
        rest = target - used
        if share:
            want = share * target
        else:
            want = rest
        if rest <= 0:
            break
        parts = bloons.split("/")
        if "Fish" in bloons and share == 0 and k > 0:
            n = rest // item_rbe(parts[0])
        elif share == 0:
            each = sum(item_rbe(p) for p in parts) / len(parts)
            n = int(rest // each)
            while n and rbe_of(bloons, n) > rest:
                n -= 1
        else:
            n = count_for(bloons, min(want, rest))
            # a small introduction of a new property, not the whole round
            if k == 0 and prop in ("Lightning", "Regrow", "Fortified") and rnd in (8, 32, 48):
                n = {8: 6, 32: 8, 48: 10}[rnd]
        if n:
            groups.append([bloons, n])
    return finish(rnd, groups, target)


def finish(rnd, groups, target):
    filler(rnd, target - sum(rbe_of(*g) for g in groups), groups)
    return groups


def timing(rnd, groups):
    """(gap between bloons, gap between turns of a mix, gap before the group)."""
    style = STYLE.get(rnd, "mix" if rnd % 2 else "medium")
    total = min(max(BTD6_S[rnd - 1], 8.0), 15.0 if rnd <= 10 else 60.0)
    # share of the round spent sending bloons (the rest is pauses between groups)
    busy = {"large": .9, "medium": .8, "small": .65, "tight": .5, "song": .7, "mix": .75, "calm": .75, "tightmix": .5}[style]
    if len(groups) == 1:
        busy = {"large": 1.0, "medium": .8, "small": .65, "tight": .5}.get(style, busy)
    pause = (total * (1 - busy)) / max(1, len(groups) - 1)
    weight = [rbe_of(*g) ** 0.5 for g in groups]
    out = []
    for k, (bloons, n) in enumerate(groups):
        slot = total * busy * weight[k] / sum(weight)
        step = slot / max(1, n - 1)
        big = "Fish" in bloons
        step = min(step, 6.0 if big else 1.5)
        step = max(step, (0.2 if rnd >= 50 else 0.6) if big else (0.02 if rnd >= 50 else 0.04))
        parts = len(bloons.split("/"))
        if style == "calm" and k == 0:
            gap, turn = 0.12, 0.0
        elif style == "calm":
            gap, turn = 0.02, 0.0
        elif parts > 1:  # quick within a turn of the mix, a beat between turns
            gap = max(0.02 if rnd >= 50 else 0.04, step * 0.6)
            turn = max(gap, step * parts - gap * (parts - 1))
        else:
            gap, turn = step, 0.0
        if n == 1:
            gap = turn = 0.0
        delay = 0.0 if k == 0 else (3.0 if style == "calm" else max(0.5, pause))
        out.append((round(gap, 2), round(turn, 2), round(delay, 1)))
    return out


def main():
    rows, sheet = [], []
    for rnd in range(1, 101):
        groups = compose(rnd)
        got = sum(rbe_of(*g) for g in groups)
        times = timing(rnd, groups)
        span = 0.0
        out = []
        for k, ((bloons, n), (gap, turn, delay)) in enumerate(zip(groups, times)):
            parts = len(bloons.split("/"))
            turns = (n - 1) // parts if parts > 1 else 0
            span += delay + (n - 1 - turns) * gap + turns * turn
            rows.append(f"{rnd},{k + 1},{bloons},{n},{gap:.2f},{turn if parts > 1 else gap:.2f},{delay}")
            out.append([bloons, n, gap, turn if parts > 1 and n > parts else None, delay if k else None])
        sheet.append({"round": rnd, "rbe": got, "target": TARGET[rnd - 1], "seconds": round(span, 1), "groups": out})
    head = ("# The Rounds tab of the design sheet, built by tools/sheet_rounds.py to its RBE column.\n"
            "# Times in seconds: gap_s between bloons, turn_s between turns of a mix, delay_s before the group.\n"
            "round,group,bloon,count,gap_s,turn_s,delay_s\n")
    open("data/v2/rounds.csv", "w").write(head + "\n".join(rows) + "\n")
    json.dump(sheet, open("data/v2/rounds_sheet.json", "w"))
    off = [(s["round"], s["rbe"], s["target"]) for s in sheet if s["rbe"] != s["target"]]
    print("groups", len(rows), "max bloons", max(sum(g[1] for g in s["groups"]) for s in sheet),
          "longest", max(s["seconds"] for s in sheet))
    print("RBE differs (round, got, target):", off)


if __name__ == "__main__":
    main()
