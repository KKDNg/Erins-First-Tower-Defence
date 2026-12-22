"""Write prices from /tmp/curve.json into data/v2/cats.csv and upgrades.csv (same order as the sheet)."""
import json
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
        f = l.split("|"); f[13] = str(d["ups"][i]); i += 1; l = "|".join(f)
    out.append(l)
open("data/v2/upgrades.csv", "w").write("\n".join(out))
print("ok", i)
