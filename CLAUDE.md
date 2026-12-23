# EFTD (Erin's First Tower Defence)

A Bloons TD-style tower defence game with cats, made as a gift for Erin. Rules in Rust, front ends on the web and in Godot.

## Where things are
- `crates/catpop_rules`: the redesign's rules (10 cats, 100 rounds) and the balance bot (`bin/balance.rs`, `bin/lab.rs`).
- `crates/catpop_web` → `web/` (index.html + eftd.wasm): the web game, live at https://kkdng.github.io/Erins-First-Tower-Defence/ (one address; new versions replace it, no /v2/).
- `crates/catpop_core`: the old rules, still used by the PC game (`crates/catpop_godot` + `godot/`) until it's rebuilt on catpop_rules.
- `data/v2/*.csv`: exported from the "EFTD Reference" sheet (Claude Docs). Rounds and data compile in, so rebuild after editing.
- CI (`web-build.yml`) builds the .wasm for `main` only. On a branch, build it here: `apt-get install -y rustc-1.97 libstd-rust-1.97-dev-wasm32 lld`, then `RUSTC=/usr/bin/rustc-1.97 CARGO_TARGET_DIR=/tmp/wasmt cargo build -q --release -p catpop_web --target wasm32-unknown-unknown` and copy `catpop_web.wasm` to `web/eftd.wasm`.
- Owner's private test page (artifact "EFTD test build", slug b7ee6a06-754e-45b5-a319-a3f62b175a56): `python3 tools/test_page.py /home/claude/eftd-test "23 Dec"`, then publish_files to that slug. It is not the live site.
- Cards show points as circles: 2 points each, 10 circles (Range 3, Camo 1), filled to the nearest quarter.
- Upgrade look pictures: `python3 tools/looks.py /tmp/looks Dart Mage Tack` (looks are drawn by lookBehind/lookFront in web/index.html).
- Moving pictures of every attack and look: `python3 tools/attacks.py /tmp/attacks Dart Mage` (GIFs, half speed).
- How smooth a packed late round is: `python3 tools/busy.py` (frames a second, normal and slowed down). Things that repeat are drawn once with `stamp` in web/index.html.
- Card pictures (every cat, every upgrade): `python3 tools/cards.py --out /tmp/eftd-cards`.

## Commands (quiet versions)
- Build rules: `cargo build -q --release -p catpop_rules`
- Tests: `cargo test -q -p catpop_rules -p catpop_web 2>&1 | grep -E "test result|panicked|error"`
- Bot: `./target/release/balance report 2>&1 | tail -3` (money column is after the round's income)
- Stress test (strength of every build, 40 s): `./target/release/stress > /tmp/stress.csv` and `./target/release/stress money > /tmp/stress_money.txt`, then `python3 tools/stress_prices.py K` (K = 25 now) and `python3 tools/apply_prices.py`. Do this first, then the bot.
- CI: `gh run list -R KKDNg/erins-first-tower-defence -L 3`

## Standing rules
- Push to GitHub after every prompt that changes the game (skill: ship); say "nothing to push" otherwise.
- End every message with a "Still To Do" list.
- Lives stay at 2323. One mode. No music, pause button, keyboard shortcuts, retry-the-round or checkpoints.
- Secret messages: comments 1-50 start with their Leading Word; 51-99 end with their Trailing Word; round 100 is "Say yes. :)". Never invent letters or words: ask.
- No song lyrics. Upgrade descriptions are qualitative and silly.
- Title Case for labels (small words too, unit letters like "(s)" stay lowercase); sentences end with a full stop. Numbers have no commas.
- Every screenshot shown to the owner has the layout grid on (`?grid=1`; skill: screenshots). The grid is never shown to players.
- Cat Cafe is a cat tree with a sleeping cat on top: upgrades only add to it, and the cat never leaves (what it sits on may change).
- Balance by changing prices, not stats. Cheaper cats are the better deals; each shop cat costs more than the one before; tier 3 is the dearest on its path; no upgrade beats a fresh copy of the cat.
- Ask critical questions and suggest improvements. Ask when unsure.
- Noisy jobs (bot runs, CI logs, long test output) go to the `log-reader` helper agent, which returns only the answer.

## Compact instructions
When compacting, keep: the owner's latest requests and answers, open questions, the Still To Do list, the last pushed commit, and any file paths or numbers still being worked on. Drop: tool output, screenshots already reviewed, and finished steps.
