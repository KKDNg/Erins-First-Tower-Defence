---
name: screenshots
description: Take screenshots of the EFTD web game (web/2/) with the layout grid on, to show the owner or to check a UI change. Use whenever a screen, card or drawing changes.
---

# Screenshots

1. If the change touched Rust, push first (skill: ship) and pull the new `web/2/eftd.wasm` from CI; the page needs the current .wasm.
2. Run `python3 tools/shots.py --out /tmp/eftd-shots [scene ...]` from the repo. `--list` shows the scenes (home, best-runs, round-card, cat-card, upgrade-pending, village-card, playing, game-over, ...). With no names it takes them all.
   - Add a scene to `SCENES` in the script for anything new; scenes are a few lines of JS using `window.EFTD` (`act`, `startGame(saveText)`, `set({...})`, `G` = the game).
   - Save text: `EFTD2|<rounds played>|<money>|<lives>|<cats>`; e.g. `EFTD2|54|1000|2323|` opens before round 55.
3. Look at each picture yourself before sending (crop or zoom to check small details). Fix what's off, then retake.
4. Send them with SendUserFile (display: attach). The grid and the game's own row and column numbers are always on in these, crops included; players never see them. For any other picture use `ruler.grab(pg, (left column, top row, right edge, bottom edge))` from `tools/ruler.py` on a page opened without `?grid=1`; never crop by hand, as that loses the numbers.
5. Test data (fake Best Runs, huge money) is only in the screenshot browser; say so if it shows.
