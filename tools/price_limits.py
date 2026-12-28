#!/usr/bin/env python3
"""How dear can the game get before a cat stops winning by itself? (step 1 of the Erin test)
Every price, shop and upgrades, times one number, until one of the six cats can no longer win all 100 rounds alone without losing a life.
No Cat Cafes, no stall cats; Dart Cat doesn't have to win.
   python3 tools/price_limits.py          the one number for all six, and which cat sets it (minutes)
   python3 tools/price_limits.py each     every cat's own number too (up to an hour)
Today's prices count as 1. About 1.1 to 1.3 means the Erin modifier (x 0.8, rounded up) is in them already."""
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
CATS = ["Super", "Ninja", "Cannon", "Sniper", "Mage", "Tack"]
env = dict(os.environ, CARGO_PROFILE_RELEASE_OPT_LEVEL="3", RUSTFLAGS="-C target-cpu=native", CARGO_TARGET_DIR="/tmp/fast")
subprocess.run("cargo build -q --release -p catpop_rules --bin plan".split(), env=env, check=True, stderr=subprocess.DEVNULL)
def won(cat, x):
    for climb in (600, 4000):   # a longer search before calling it lost
        t = subprocess.run(["/tmp/fast/release/plan", cat, f"all={x:.3f}", f"climb={climb}"], capture_output=True, text=True).stdout.strip().split("\n")[-1]
        if t.startswith("WON") and "lost []" in t: return True
    return False
def limit(cats, pool):
    """The highest number, to 1%, at which all of `cats` win, and the cats that stop just above it."""
    lose = lambda x: [c for c, ok in zip(cats, pool.map(lambda c: won(c, x), cats)) if not ok]
    if bad := lose(1.0): return None, bad
    good, x, bad = 1.0, 1.1, []
    while x < 12 and not (b := lose(x)): good, x = x, x * 1.1
    bad, top = b if x < 12 else [], x
    while top / good > 1.012:
        m = (top * good) ** 0.5
        if b := lose(m): top, bad = m, b
        else: good = m
    return good, bad
with ThreadPoolExecutor(os.cpu_count() or 2) as pool:
    n, who = limit(CATS, pool)
    if n is None: sys.exit(f"Today's prices are too dear: {', '.join(who)} can't win alone without losing a life. Prices have to come down first.")
    print(f"The one number: {n:.2f}, set by {', '.join(who)}. With the Erin modifier: x {n * 0.8:.2f} of today's prices.", flush=True)
    if "each" in sys.argv:
        for c in CATS:
            m, _ = limit([c], pool); print(f"{c}: {m:.2f}", flush=True)
