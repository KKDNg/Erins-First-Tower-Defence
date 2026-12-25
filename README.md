# EFTD: Erin's First Tower Defence

A tower defence game with cats, made as a gift for Erin.

Play it in a browser: https://kkdng.github.io/Erins-First-Tower-Defence/

On Windows: run `desktop/bin/EFTD.exe` (both games, no internet needed).

## Layout

- `web/`: the screen where you pick a game, the first game (`web/1/`) and the new one (`web/2/`).
- `desktop/`: the Windows program, `web/` in a window of its own.
- `crates/catpop_rules`: the new game's rules and its balance bot.
- `crates/catpop_web`: the rules as `web/2/eftd.wasm`.
- `crates/catpop_core`: the grid and map, and the first rules.
- `data/`: numbers synced from the design sheet.

## Run the tests

```
cargo test
```
