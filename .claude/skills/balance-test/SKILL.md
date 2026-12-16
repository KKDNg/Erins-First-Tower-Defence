---
name: balance-test
description: Run the EFTD balance bot over the 100 rounds and report only the result. Use when the owner changes prices or rounds, or asks whether the game can be beaten.
---

# Balance test

1. Rebuild (data compiles in): `cargo build -q --release -p catpop_rules`
2. Hand the run to the `log-reader` helper agent, asking for: WON or LOST, the round lost (if any), lives left, and the rounds where lives were lost. Command for it:
   `./target/release/balance report 2>&1 | awk '$2 > 0 || /WON|LOST/'`
   (columns: round, lives lost, lives left, money after the round's income, ...). If the helper isn't available, run that command yourself; it prints only the rounds that lost lives and the verdict.
3. Report to the owner in a sentence or two. Don't paste the table.

## Switches (environment variables)
`PRICE_SCALE`, `PRICE_<Kind>` (e.g. `PRICE_Ninja=900`), `START`, `BOT_VILLAGE`, `BOT_MARGIN`, `BOT_SAVE`, `BOT_DEBUG=<round>`, `SIZE_MARGIN`.

## Other tools
- `./target/release/balance size`: re-size rounds (changes data; ask first).
- `./target/release/lab`, `lab spots`, `lab stall`: popping power per $1000, spot quality, Ice/Glue value.

## Rules for fixes
Change prices, not stats. Cheaper cats are the better deals; each shop cat costs more than the one before; the second of each pair costs more than the first; each tier is a slightly worse deal than the one before; tier 3 is the dearest on its path; no upgrade beats a fresh copy of the cat.
