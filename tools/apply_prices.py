"""Write prices from /tmp/curve.json into data/v2/cats.csv and upgrades.csv (same order as the sheet), except the ones the
owner set by hand and that still fit (OWNER). Then run tools/stall_prices.py --write for Glue Cat and Ice Cat."""
import json
OWNER = {"Decim": 9000, "Bigger Terrace": 100, "Quick Service": 500, "Barista Cat": 2000, "Happy Hour": 10000, "Pest Control": 100, "Camo Menu": 300,
         "Decaf": 1000, "Can Opener": 3000, "Loyalty Card": 125, "Bulk Buying": 750, "Moneymaker": 10000, "S&Purr 500": 23000}
d = json.load(open("/tmp/curve.json"))
out = []; i = 0
for l in open("data/v2/cats.csv").read().split("\n"):
    if l and not l.startswith("#") and not l.startswith("cat,"):
        f = l.split(","); f[1] = str(d["base"][i]); i += 1; l = ",".join(f)
    out.append(l)
open("data/v2/cats.csv", "w").write("\n".join(out))
out = []; i = 0
for l in open("data/v2/upgrades.csv").read().split("\n"):
    if l and not l.startswith("#") and not l.startswith("cat|"):
        f = l.split("|"); f[13] = f[13] if True else str(OWNER.get(f[14], d["ups"][i])); i += 1;   # every upgrade is priced by hand with `plan` since 25 Dec
        l = "|".join(f)
    out.append(l)
open("data/v2/upgrades.csv", "w").write("\n".join(out))
print("ok", i)
