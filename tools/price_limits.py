#!/usr/bin/env python3
"""How dear can each cat get before it stops winning by itself? (step 1 of the Erin test, 15-20 min)
Each cat's prices go up until it can no longer win all 100 rounds alone without losing a life: shop prices to 2 times today's (each cat must
cost more than the one before, so they can't move apart), upgrades as far as they go. No Cat Cafes, no stall cats; Dart doesn't have to win.
   python3 tools/price_limits.py [Super Ninja ...]
Then: python3 tools/scale_prices.py with the line it ends with. The Original prices (Challenge Mode's, MODE=4) count as 1, with 2323 money at the start as when they were found."""
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
CATS = sys.argv[1:] or ["Super", "Ninja", "Cannon", "Sniper", "Mage", "Tack"]
env = dict(os.environ, CARGO_PROFILE_RELEASE_OPT_LEVEL="3", RUSTFLAGS="-C target-cpu=native", CARGO_TARGET_DIR="/tmp/fast")
subprocess.run("cargo build -q --release -p catpop_rules --bin plan".split(), env=env, check=True, stderr=subprocess.DEVNULL)
def won(cat, ups):
    for climb in (600, 4000):   # a longer search before calling it lost
        t = subprocess.run(["/tmp/fast/release/plan", cat, "shop=2", f"ups={ups:.3f}", f"climb={climb}"], capture_output=True, text=True, env=dict(os.environ, MODE="4", START="2323")).stdout.strip().split("\n")[-1]
        if t.startswith("WON") and "lost []" in t: return True
    return False
def limit(cat):
    good, x = 0, 1.0
    if not won(cat, x):
        top = x
        while x > 0.3 and not won(cat, x): top, x = x, x / 1.1
        good, x = x, top
    else:
        while x < 40 and won(cat, x): good, x = x, x * 1.25
    while x / good > 1.02:
        m = (x * good) ** 0.5
        if won(cat, m): good = m
        else: x = m
    return cat, good
with ThreadPoolExecutor(os.cpu_count() or 2) as pool:
    found = []
    for c, g in pool.map(limit, CATS): found.append(f"{c}={g:.2f}"); print(found[-1], flush=True)
print("python3 tools/scale_prices.py shop=2", *found, "write")
