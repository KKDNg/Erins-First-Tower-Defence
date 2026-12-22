#!/usr/bin/env python3
"""Exports the sheet's Towers and Upgrades tabs to data/v2 (cats.csv, upgrades.csv, upgrade_text.csv).

Usage: python3 tools/sheet_towers.py EFTD_Reference.xlsx   (an export of the whole workbook)
"""
import sys, openpyxl

KEYS = {"Dart Cat": "Dart", "Mage Cat": "Mage", "Tack Cat": "Tack", "Cannon Cat": "Cannon", "Sniper Cookie": "Sniper",
        "Cat Cafe": "Cafe", "Glue Cat": "Glue", "Ice Cat": "Ice", "Ninja Cat": "Ninja", "Super Cat": "Super"}

def g(x):
    if x is None or x == "": return ""
    return ("%g" % x) if isinstance(x, (int, float)) else str(x)

wb = openpyxl.load_workbook(sys.argv[1], data_only=True)
t = wb["Towers"]
head = [c.value for c in t[1]]
col = {h: i for i, h in enumerate(head)}
out = ["# Exported from the Towers tab of the design sheet (22 Dec: ten cats, Mage and Cat Cafe, four upgrade tiers).",
       "# range = cells from the centre of the cat (a blank Range is the whole map); aps = Speed (attacks per second); freeze_s = Stall Duration;",
       "# slow = share of speed a stall takes away (Ice 1 = a full stop, Glue 0.5); damage = layers per hit; blimp = extra layers against Fish Blimps;",
       "# pierce = bloons per attack; projectiles = shots per attack; tile = footprint in cells.",
       "cat,cost,range,aps,freeze_s,slow,blast,damage,blimp,pierce,projectiles,type,camo,tile"]
for r in t.iter_rows(min_row=2, max_row=11, values_only=True):
    v = lambda h: r[col[h]]
    rng = v("Range (Cells)")
    out.append(",".join([KEYS[r[0]], g(v("Base Cost")), g(rng) if rng not in (None, "") else "99", g(v("Speed")),
        g(v("Stall Duration (s)")), g(v("Stall Slow (%)")), g(v("Blast Radius (Cells)")), g(v("Damage")),
        g(v("Damage Bonus Against Blimps")), g(v("Pierce")), g(v("Projectiles")), v("Damage Type"),
        "true" if v("Camo") else "false", v("Tiles (Cells)")[0]]))
open("data/v2/cats.csv", "w").write("\n".join(out) + "\n")

u = wb["Upgrades"]
head = [c.value for c in u[1]]
col = {h: i for i, h in enumerate(head)}
rows = ["# Exported from the Upgrades tab of the design sheet (22 Dec: four tiers per path; every number is added to the cat's stat).",
        "# Specials are built into the rules by slot (cat, path, tier), so names can change.",
        "cat|path|tier|damage|blimp|pierce|speed|range|blast|stall|slow|camo|projectiles|cost|name"]
text = ["# Upgrade descriptions from the \"Upgrades\" tab (Description column), in the same row order as upgrades.csv."]
for r in u.iter_rows(min_row=2, max_row=121, values_only=True):
    v = lambda h: r[col[h]]
    rows.append("|".join([KEYS[r[0]], g(v("Path")), g(v("Tier")), g(v("Damage")), g(v("Blimp Damage Bonus")), g(v("Pierce")),
        g(v("Speed")), g(v("Range")), g(v("Blast Radius")), g(v("Stall Duration (s)")), g(v("Slow (%)")),
        g(v("Camo")), g(v("Projectiles")), g(v("Cost")), v("Name")]))
    text.append(v("Description"))
open("data/v2/upgrades.csv", "w").write("\n".join(rows) + "\n")
open("data/v2/upgrade_text.csv", "w").write("\n".join(text) + "\n")
print("cats 10, upgrades", len(rows) - 3)
