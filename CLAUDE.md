# EFTD (Erin's First Tower Defence)

A Bloons TD-style tower defence game with cats, made as a gift for Erin. Rules in Rust, front ends on the web and in Godot.

## Start here
- **All current work is on branch `sheet-update-21dec`, not `main`** (the owner's choice: the live site still has the old game until he says so). Push the branch only: `git -c push.negotiate=true push -q origin sheet-update-21dec`.
- Read the project doc `claude/handover.md` first (where things stand, his latest answers, Still To Do), then `claude/roadmap.md` for history.

## Where things are
- `crates/catpop_rules`: the redesign's rules (10 cats, 100 rounds) and the balance bot (`bin/balance.rs`, `bin/lab.rs`).
- **Two games, one address (his request, 25 Dec; Erin wants both):** `web/index.html` is the first screen, where she picks 1 or 2. `web/1/` is the first game as it was live (from `main`, commit bee5e50; its .wasm is final, don't rebuild it or change the game); `web/2/` is the new game. Each main menu has a small "Choose Game" button back. Both are called Erin's First Tower Defence: the main menus say that in small letters over a big "1" or "2" (his answer, 25 Dec), and both are a card in the middle with the map and a parade of bloons behind it (his request; `drawMenu`, `menuMap`). The two cards take exactly the same space (his rule, 25 Dec: 15 wide, 16 tall, columns 10-24, rows 3-18, same buttons and lettering): only the colours, the background and the cats differ (6 bigger ones in game 1, 10 in game 2). Change both together and run `python3 tools/menus.py`, which checks and draws them side by side. Their saves and Best Runs have different names, so never rename the storage keys. Check: `python3 tools/chooser.py`; take its two pictures again: `python3 tools/chooser.py pics`.
- `crates/catpop_web` → `web/2/` (index.html + eftd.wasm): the new web game. Live address: https://kkdng.github.io/Erins-First-Tower-Defence/ (new versions replace it).
- `crates/catpop_core`: the old rules, still used by the PC game (`crates/catpop_godot` + `godot/`) until it's rebuilt on catpop_rules.
- `data/v2/*.csv`: exported from the "EFTD Reference" sheet (Claude Docs). Rounds and data compile in, so rebuild after editing.
- Map: `data/v2/map.txt` mirrors the sheet's Map tab. S entrance, E exit, blank (`.`) grass, and `>` `<` `v` `^` for the way bloons go from each path cell (paths may touch; `#` still works where it's clear). The map's size is the bordered area on the tab. After a size change, set `MAP_C`/`MAP_R` in web/2/index.html; the rest follows.
- CI (`web-build.yml`) builds the .wasm for `main` only. On a branch, build it here: `apt-get install -y rustc-1.97 libstd-rust-1.97-dev-wasm32 lld`, then `RUSTC=/usr/bin/rustc-1.97 CARGO_TARGET_DIR=/tmp/wasmt cargo build -q --release -p catpop_web --target wasm32-unknown-unknown` and copy `catpop_web.wasm` to `web/2/eftd.wasm`.
- Owner's private test page (artifact "EFTD test build", slug b7ee6a06-754e-45b5-a319-a3f62b175a56): `python3 tools/test_page.py /home/claude/eftd-test "23 Dec"`, then publish_files to that slug, all files under the same paths (1/, 2/, pics/). It is not the live site.
- Cards show points as circles, one in each cell: 5 circles of 4 points, so a quarter is 1 point (Range: 3 circles of 2 cells, a quarter is half a cell; Camo: 1).
- Upgrade look pictures: `python3 tools/looks.py /tmp/looks Dart Mage Tack` (looks are drawn by lookBehind/lookFront in web/2/index.html).
- Moving pictures of every attack and look: `python3 tools/attacks.py /tmp/attacks Dart Mage` (GIFs, half speed).
- How smooth a packed late round is: `python3 tools/busy.py` (frames a second, normal and slowed down). Things that repeat are drawn once with `stamp` in web/2/index.html.
- Fish Blimps are fish-shaped party balloons with a knot and string (the owner's wish: they must read as balloons, not fish): four pictures each (`drawFish`; ways 0 right, 1 down, 2 left, 3 up, from `heading` in the rules), each kind 7% bigger than the last (`fishL`). Art sheet: `python3 tools/fish.py`.
- Fortified is a riveted steel casing around everything but the top, where the bloon's colours still show (his design, 25 Dec; `casing`). A Regrow Fish Blimp has a small pink heart. Pictures: `python3 tools/fortified.py`.
- A busy round at 1X, 2X, 4X and 8X (pictures and a film): `python3 tools/midround.py`.
- A cat attacking in real rounds: `python3 tools/ingame.py Mage` (8 pictures in one, in /tmp/send).
- Checks after any drawing change: `python3 tools/tap_test.py` (phone, upright, desktop, pane), `python3 tools/check_pictures.py` (nothing cut off), `python3 tools/overlap.py` (animations fit between attacks).
- Attack code in web/2/index.html: `drawAttacker` (the cat's movement), `lookBehind`/`lookFront` (looks, which read `pose` while attacking), `mageShot`, `ninja`, `superShot`, `icing`, `gluing`, `blast` and `drawFx` (shots), `shotLife` (seconds), `shotPace`/`movePace` (speeds them up to fit the cat's real attack speed and the game speed).
- The cat card is 16 wide and 17 tall (always from the middle of column 14 to 29, wherever the cat is; rows 3-19); its rows are listed above `drawCatCard`.
- Every screen a player can meet, every new-bloon card and the longest comments: `python3 tools/screens.py` (pictures in /tmp/send/screens).
- Cards as they look in the game, full screen: `python3 tools/ingame_cards.py`.
- Card pictures (every cat, every upgrade): `python3 tools/cards.py --out /tmp/eftd-cards`.

- One handover only (his answer, 25 Dec): the project doc `claude/handover.md`, one page. Update it in place after every change, move finished things to `claude/roadmap.md`, and never make a second handoff file.

## Commands (quiet versions)
- Build rules: `cargo build -q --release -p catpop_rules`
- Tests: `cargo test -q -p catpop_rules -p catpop_web 2>&1 | grep -E "test result|panicked|error"`
- Bot: `./target/release/balance report 2>&1 | tail -3` (money column is after the round's income). It uses Cat Cafes (Cf in the list), money path included, whenever its cats are safe for 4 rounds; `BOT_NO_CAFE=1` plays without any.
- One kind of cat alone, no Cat Cafe or stall cats (his request, 25 Dec): `./target/release/solo Dart` (add `on` to carry on once after losing). It says what got through and why; results in the project doc `claude/one-cat-runs.md`. He said not to change prices because of it.
- What freezing or gluing blimps is worth: `./target/release/lab blimp`.
- Stress test (strength of every build, 40 s): `./target/release/stress > /tmp/stress.csv` and `./target/release/stress money > /tmp/stress_money.txt`, then `python3 tools/stress_prices.py K` (K = 25 now) and `python3 tools/apply_prices.py`. Do this first, then the bot.
- `apply_prices.py` overwrites the upgrade prices except the owner's own that still fit (`OWNER` in it). Last time (24 Dec) only the upgrades whose stats changed took the new price; the others kept theirs, because repricing all of them made the bot lose.
- Ice Cat and Glue Cat upgrades are priced by how much stronger they make the cats around them (early, middle and late team): `./target/release/stress stall > /tmp/stall.csv` (3 min), then `python3 tools/stall_prices.py --write`, always after `apply_prices.py`.
- CI: `gh run list -R KKDNg/erins-first-tower-defence -L 3`

## Standing rules
- Push to GitHub after every prompt that changes the game (skill: ship); say "nothing to push" otherwise.
- End every message with a "Still To Do" list.
- Lives stay at 2323. One mode. No music, pause button, keyboard shortcuts, retry-the-round or checkpoints.
- Secret messages: comments 1-50 start with their Leading Word; 51-99 end with their Trailing Word; round 100 is "Say yes. :)". Never invent letters or words: ask.
- Themes from shows and films (Naruto, Avatar, Superman, Akame Ga Kill) live in names and descriptions only: draw original cats, never the characters or their signature designs.
- Sniper Cookie has no projectiles (it hits at once) and every cookie always holds a sniper rifle.
- While placing a cat, its circle grows to the reach it would really have on that spot, with a Cat Cafe's help (`reach_at`). Placing a Cat Cafe lights up in green the cats it would help (`helpedBy`).
- While holding a cat to place, a tap anywhere off the map (shop, Play and Settings included) only puts it back, a different cat in the shop included (his answer). The right mouse button does nothing except that, or closing a cat's card; the browser's menu never opens (`letGo`).
- Everything that waits for a second tap (a spot to buy, an upgrade, Sell) glows very strongly: a wide halo that never goes out, a ring running outwards, a thick edge and a flashing white line, in a deeper Cherry Blossom Pink, red for Sell (`glow`; he asked twice for more, 24 and 25 Dec, so never tone it down; moving picture of them all: `python3 tools/glow.py`). On the first screen only the part with the number glows, blue for 1 and green for 2 (his request, 25 Dec; CSS in web/index.html), and one tap opens a game. The game that just ended glows the same way on the Game Over card. Clear Best Runs and New Game never ask for a second tap (his answer, 25 Dec).
- Placing a cat shows no card. The line under the map says what to do, never what the cat does.
- Attack effects stay small, never hide the bloons for long, and keep the cat's face clear. Ice Cat and Tack Cat show their range first, with a different circle for each upgrade.
- The cat card has a little cross in column 29, row 3, that closes it too (his request, 25 Dec; tap area columns 28-29, rows 3-4). A tap anywhere outside the cat card closes it, buttons included (tapping another cat opens that cat's card). Speeds are 1X, 2X, 4X, 8X and 16X, shown as one to five triangles.
- Stall cats (Ice, Glue): every layer of a bloon (its RBE) counts towards their Pierce, and the bloon that uses up the last of it is still caught (`within_pierce`). The owner doesn't want arbitrary target limits. Frozen Fish Blimps thaw in half the time.
- Cats attack every bloon they can see, also the ones immune to their damage (Black to Magical, White to Physical, and those Fish Blimps): the hit does nothing at all, and it uses up the shot and its Pierce (`can_attack`, `can_affect`). The bloon shows small grey sparks and "Tink" (`tink`, FX_TINK; owner's yes), kept to a few at once.
- Theme: Erin's favourite colours, set once at the top of web/2/index.html: Sage #82916E, Steel Teal #518F97, Light Mint #C4FCE4, Kelly Green #189349, Cherry Blossom Pink #FCC4DC. Use only these (or lighter/darker versions) for the map, panels and buttons. Red stays for warnings; cats and bloons keep their own colours.
- Glue Cat's jokes stay innuendo: nothing explicit in the pictures.
- Every text and number is vertically in the middle of its row, or of the two or three whole rows its button or heading takes (his rule, 25 Dec). Check after any layout change: `python3 tools/rows.py` (game 2; the only ones allowed off are drawings, the Cat Cafe's rising money, blimp HP, and +0.49 to +0.50, which is the middle of two rows) and `python3 tools/first_screen_rows.py`.
- Mobile first: one landscape layout, and a computer just shows it bigger.
- No song lyrics. Every upgrade description says what the upgrade does first, then a short joke, which is always the last sentence (the card puts it on its own line). No numbers inside the sentences (his rule, 25 Dec); only the short "+1 Speed" labels keep theirs. Cat Cafe is the exception: its sentences keep their numbers, as its card can't show them any other way (his answer, 25 Dec). One format (his rule): labels first, in the order of the card's stats, then ":" and a sentence with a capital, as in "+2 Blimp Bonus, +0.5 Range: Some shots hit double."; no colon when there are only labels or no labels. What changed since a commit: `python3 tools/text_changes.py REF`. All cards use the same letter sizes: check with `python3 tools/check_text.py`.
- Title Case for labels (small words too, unit letters like "(s)" stay lowercase); sentences end with a full stop. Numbers have no commas.
- Every screenshot shown to the owner has the layout grid on, with the game's own row and column numbers around the edge, crops included: a card cut out of columns 14-29 says 14 to 29 (his rule, 25 Dec). Always take them with `tools/ruler.py` (`ruler.grab(pg, box)`), never crop by hand (skill: screenshots). The grid is never shown to players.
- Cat Cafe is a cat tree with a sleeping cat on top: upgrades only add to it, and the cat never leaves (what it sits on may change).
- When a round ends, each Cat Cafe that made money shows it in green: it appears just above the Cafe, slowly rises, fades and is gone in 2 s (`drawMade`: income plus its Tip Jar's extra). The round card waits until then so it doesn't hide them. Picture: `python3 tools/shots.py cafe-money`.
- The round card (`drawRoundCard`) shows only when a round has a new bloon or property (his rule, 25 Dec), in the style of game 1's cards: from the middle of column 5 to the middle of column 25, rows 6-16. A new bloon has Speed circles (1.5 cells a second each, filled exactly), HP, Lives Lost and Pops Into (each thing it pops into has a cell of its own, columns 16-24); a new property has no stats, only a big picture of it on a bloon and what it does (his request). No "Press Play" line.
- The Game Over and Best Runs card (`drawBest`) is 17 wide and 14 tall (columns 7-23, rows 4-17 in the game; Best Runs from the menu has no message and is 12 tall), its numbers lined up on the right in each column, with every line of text in the middle of its own row (owner's request). Its layout is listed above the function. Its message (his words, 25 Dec): "Proud of you, sweet girl!" after 100 rounds or a new personal best (first place only, his answer), otherwise "You're cute."; never "Out Of Lives". The list keeps 5 runs at most; the game that just ended stays as a sixth line if it didn't make it (his answer).
- Sound when Play starts a round: only for rounds whose bloons have a property (`roundSounds`), and never round 100 (owner's rules): Lightning (something speeds past, his idea), Fortified (the owner's own armour recording, one trimmed cut of 2.1 s, his answer 25 Dec, he confirmed its licence allows it: kept as base64 in `ARMOUR`, so cut long lines when grepping web/2/index.html), Camo (a cloak switching on: shimmer, two pulses, a deep whoosh; made in code after the shape of a clip he sent, never the clip itself, which is from a commercial game) and Regrow (a healing chime: a sweep up, then a warm glow; made in code, after the feel of a famous game's healing jingle he sent, never that tune or clip). All but Fortified are made from tones and noise in code, no cat sounds. Listen: `python3 tools/sounds.py` (one MP3, with a list of times); it also checks that none is silent or too loud.
- Path identities (owner's idea, 24 Dec; project doc `claude/path-identities.md`): each path has a job (Raw Damage, Blimp Destroyer, Cleaver, Control...). Tiers 1-2 hold the early quality of life: every cat that pops can fix the colour it can't pop. Only low-cost cats (Dart to Sniper) can see Camo, and Super Cat's X-Ray Vision. Glue Cat's Double Team and Big Toy swapped paths, so `artOf` finds their drawings.
- Tack Cat with Hissy Fit or Ring Of Fire hits every bloon in its circle at once, up to its Pierce, not in eight directions (owner's rule, `fire_ring`).
- Selling always gives back everything paid, Franchise included (owner's answer).
- Price steps (owner's rule): multiples of 50 up to 1000 and of 250 from there, so Cat Cafe's 10% off is always whole. A test checks it.
- Balance by changing prices, not stats. Cheaper cats are the better deals; each shop cat costs more than the one before; tier 3 is the dearest on its path; no upgrade beats a fresh copy of the cat.
- Ask critical questions and suggest improvements. Ask when unsure.
- Noisy jobs (bot runs, CI logs, long test output) go to the `log-reader` helper agent, which returns only the answer.

## Compact instructions
When compacting, keep: the owner's latest requests and answers, open questions, the Still To Do list, the last pushed commit, and any file paths or numbers still being worked on. Drop: tool output, screenshots already reviewed, and finished steps.
