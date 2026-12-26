#!/bin/bash
# Tries the test build on a simulated iPhone: run.sh <EFTD.app> <folder for the results>
# Three runs of the PC game's own check (both games load, a packed round, saves kept): the first, after closing the app,
# and after iOS has emptied the browser's storage. Then pictures, with where the grid is, for tools/iphone.py.
set -euo pipefail
APP="$1"; OUT="$2"; ID=com.kkdng.eftd; HERE="$(cd "$(dirname "$0")" && pwd)"; mkdir -p "$OUT"
DEV=$(xcrun simctl list devices available -j | python3 -c "
import json, sys
all = [(r, d) for r, ds in json.load(sys.stdin)['devices'].items() if 'iOS' in r for d in ds]
best = [d for r, d in sorted(all, key=lambda x: [int(n) for n in x[0].rsplit('iOS-', 1)[1].split('-')], reverse=True) if d['name'].startswith('iPhone') and d['name'].endswith(' Pro')]
print(best[0]['udid']); print(best[0]['name'], file=sys.stderr)")
xcrun simctl boot "$DEV"; xcrun simctl bootstatus "$DEV" -b > /dev/null
xcrun simctl install "$DEV" "$APP"
DATA=$(xcrun simctl get_app_container "$DEV" $ID data)
run() {   # run <name> <seconds at most>: starts the app with the EFTD_... settings and waits for its answer
  rm -f "$DATA/Documents/out.txt"
  xcrun simctl launch --terminate-running-process "$DEV" $ID > /dev/null
  for ((i = 0; i < $2; i++)); do [ -s "$DATA/Documents/out.txt" ] && break; sleep 1; done
  cp "$DATA/Documents/out.txt" "$OUT/$1.txt" || { echo "no answer in $1"; xcrun simctl io "$DEV" screenshot "$OUT/$1-stuck.png"; return 1; }
  echo "--- $1"; cat "$OUT/$1.txt"; echo
}
export SIMCTL_CHILD_EFTD_JS; SIMCTL_CHILD_EFTD_JS="$(cat "$HERE/../../desktop/src/check.js")"
run check-first 180
sleep 2; run check-again 180
sleep 2; SIMCTL_CHILD_EFTD_WIPE=1 run check-wiped 180
for s in first game1 game2 round; do
  export SIMCTL_CHILD_EFTD_PAGE; SIMCTL_CHILD_EFTD_PAGE=$(sed -n "s|^// page: ||p" "$HERE/$s.js")
  SIMCTL_CHILD_EFTD_JS="$(cat "$HERE/where.js" "$HERE/$s.js")"
  run "$s" 60; xcrun simctl io "$DEV" screenshot "$OUT/$s.png"
done
grep -q "^end$" "$OUT/check-first.txt"
grep -q "^end$" "$OUT/check-again.txt"; grep -q "save from last time: kept" "$OUT/check-again.txt"
grep -q "^end$" "$OUT/check-wiped.txt"; grep -q "save from last time: kept" "$OUT/check-wiped.txt"
# the round's first column starts after the camera
python3 -c "import json, sys; x = json.load(open('$OUT/round.txt'))[0]; print('camera strip', x); sys.exit(x < 40)"
