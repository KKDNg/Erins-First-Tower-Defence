//! Plays the 100 rounds with one kind of cat only, and says where it loses and to what:  solo Dart
//! No Cat Cafe and no stall cats, unless asked for:  solo Dart cafe  lets it build Cat Cafes too (his idea, 25 Dec). Before each round it tries out several plans on a copy of the game (buy a little
//! or a lot, or sell everything and start again, as selling gives everything back) and keeps the one that loses the fewest lives.
use catpop_rules::{bloons, bot::Bot, game::{touches, Bloon}, Game, Kind};
use std::collections::BTreeMap;

fn name(b: &Bloon) -> String {
    let mut s = String::new();
    for (on, w) in [(b.camo, "Camo "), (b.regrow_to.is_some(), "Regrow "), (b.fortified, "Fortified "), (b.lightning, "Lightning ")] {
        if on {
            s += w;
        }
    }
    s + bloons::NAMES[b.t]
}

/// Sells everything, then buys cats one by one on the best free spots, each finished before the next:
/// path `p` to its last tier and the others to tier 2, every second cat with path `q` instead.
fn uniform(h: &mut Game, spots: &[(f32, catpop_core::GridPos)], kind: Kind, p: u8, q: u8, deep: u8) {
    for id in h.cats.iter().map(|c| c.id).collect::<Vec<_>>() {
        h.sell(id);
    }
    let mut n = 0;
    for s in spots {
        if !h.can_place(kind, s.1) {
            continue;
        }
        let Some(id) = h.place(kind, s.1) else { return };
        h.cats.iter_mut().filter(|c| c.id == id).for_each(|c| c.target = 0); // every cat on First, Sniper Cookie too
        let main = if n % 2 == 0 { p } else { q };
        n += 1;
        for _ in 0..deep {
            h.upgrade(id, main);
        }
        if deep == 4 {
            for other in (1..=3u8).filter(|&o| o != main) {
                h.upgrade(id, other);
                h.upgrade(id, other);
            }
        }
    }
}

/// A whole team with Cat Cafes: `n` of them with one build where they help the best spots, then the cats, then Cat Cafes
/// that only earn money. Selling gives everything back, so money that isn't needed for cats this round can always earn.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Team {
    n: usize,
    help: [u8; 3],
    p: u8,
    q: u8,
    deep: u8,
    anywhere: bool,
    /// Whether spare money may go into Cafes that only earn (`solo Dart cafe help`: no).
    earns: bool,
    /// How much of the money goes to cats and the Cafes that help them.
    share: f32,
}

fn build(h: &mut Game, spots: &[(f32, catpop_core::GridPos)], cafes: &[(f32, catpop_core::GridPos)], kind: Kind, t: Team) {
    for id in h.cats.iter().map(|c| c.id).collect::<Vec<_>>() {
        h.sell(id);
    }
    let all = h.money;
    let rest = (all as f64 * (1.0 - t.share as f64)) as u64;
    h.money = all - rest;
    let size = h.tile(kind) as f32;
    let reach = h.data.eff(Kind::Cafe, t.help).range;
    let mut helped = vec![false; spots.len()];
    let top = spots.len().min(70);
    for _ in 0..t.n {
        let gain = |at: catpop_core::GridPos| -> f32 {
            let c = (at.x as f32 + 0.5, at.y as f32 + 0.5);
            (0..top).filter(|&i| !helped[i] && touches(c, reach, spots[i].1, size)).map(|i| spots[i].0).sum::<f32>()
                - 3.0 * (0..top).filter(|&i| touches(c, 0.0, spots[i].1, size)).map(|i| spots[i].0).fold(0.0, f32::max)
        };
        let Some(at) = cafes.iter().map(|s| s.1).filter(|&at| h.can_place(Kind::Cafe, at)).max_by(|a, b| gain(*a).total_cmp(&gain(*b))) else { break };
        let Some(id) = h.place(Kind::Cafe, at) else { break };
        for p in 1..=3u8 {
            for _ in 0..t.help[p as usize - 1] {
                h.upgrade(id, p);
            }
        }
        let c = (at.x as f32 + 0.5, at.y as f32 + 0.5);
        for i in 0..spots.len() {
            helped[i] |= touches(c, reach, spots[i].1, size);
        }
    }
    let mut order: Vec<usize> = (0..spots.len()).collect();
    order.sort_by(|&a, &b| (spots[b].0 * if helped[b] { 1.7 } else { 1.0 }).total_cmp(&(spots[a].0 * if helped[a] { 1.7 } else { 1.0 })));
    let mut n = 0;
    for i in order {
        if !h.can_place(kind, spots[i].1) {
            continue;
        }
        let Some(id) = h.place(kind, spots[i].1) else { break };
        h.cats.iter_mut().filter(|c| c.id == id).for_each(|c| c.target = 0); // every cat on First, Sniper Cookie too
        let main = if n % 2 == 0 { t.p } else { t.q };
        n += 1;
        for _ in 0..t.deep {
            h.upgrade(id, main);
        }
        if t.deep == 4 {
            for other in (1..=3u8).filter(|&o| o != main) {
                h.upgrade(id, other);
                h.upgrade(id, other);
            }
        }
    }
    h.money += rest;
    if t.earns {
        earn(h, cafes);
    }
}

/// Puts the money that is left into Cat Cafes that pay after every round: Loyalty Cards.
fn earn(h: &mut Game, cafes: &[(f32, catpop_core::GridPos)]) {
    for (cost, tiers) in [(875u64, 1)] {
        for s in cafes.iter().rev() {
            if h.money < cost {
                break;
            }
            if h.can_place(Kind::Cafe, s.1) {
                if let Some(id) = h.place(Kind::Cafe, s.1) {
                    for _ in 0..tiers {
                        h.upgrade(id, 3);
                    }
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind = Kind::ALL.into_iter().find(|k| k.name() == args[0]).expect("a cat's name, like Dart");
    let mut g = Game::default();
    let cafe = args.iter().any(|a| a == "cafe");
    // `risk=40`: up to 40 lives a round may be lost on purpose, if that leaves more money to earn with. Winning with one life left is enough (his rule, 25 Dec).
    let risk: i64 = args.iter().find_map(|a| a.strip_prefix("risk=")).map_or(0, |n| n.parse().unwrap());
    let mut team: Option<Team> = None;
    let mut bots = vec![];
    for anywhere in [false, true] {
        for (margin, eager) in [(1.5, false), (1.5, true), (3.0, true), (6.0, true), (12.0, true), (30.0, true), (100.0, true)] {
            let mut b = Bot::with_spots(&g, &[kind], anywhere);
            (b.margin, b.eager) = (Some(margin), eager);
            bots.push(b);
        }
    }
    let sees = (1..=3u8).any(|p| (1..=4u8).any(|t| { let mut b = [0; 3]; b[p as usize - 1] = t; g.data.eff(kind, b).camo }));
    let mut again = args.iter().any(|a| a == "on"); // after losing, carry on once with full lives, to see what would beat it next
    let mut last = (0, false); // the plan that worked last time goes first
    while !g.won() && !g.is_over() {
        let mut second: Option<(i64, Game, Team)> = None; // the best team with Cat Cafes, when none saves every life
        if cafe {
            let spots = |any: bool| &bots[if any { 7 } else { 0 }].spots[kind.i()];
            let cells = &bots[7].spots[Kind::Cafe.i()];
            // lives lost in the whole round, even past the end of the game, then the hits left on the toughest one that got through
            let lost = |h: &Game| -> (i64, u32) {
                let mut t = h.clone();
                (t.leaks, t.lives) = (Some(vec![]), i64::MAX / 2); // a round stops when the lives run out
                t.play_round();
                let l = t.leaks.unwrap();
                (l.iter().map(|x| x.1).sum(), l.iter().max_by_key(|x| x.1).map_or(0, |x| (x.0.hp + x.0.armour) as u32))
            };
            let allow = risk.min(g.lives - if g.round < 48 { 1600 } else { 700 }).max(0);
            let mut found: Option<((i64, u32), Game, Team)> = None;
            let mut attempt = |t: Team| -> bool {
                let mut h = g.clone();
                build(&mut h, spots(t.anywhere), cells, kind, t);
                let l = lost(&h);
                if found.as_ref().is_none_or(|f| l < f.0) {
                    found = Some((l, h, t));
                }
                l.0 <= allow
            };
            const SHARES: [f32; 8] = [0.05, 0.1, 0.2, 0.35, 0.5, 0.7, 0.85, 1.0];
            // the team that worked last time, with as little of the money as will do; then every other team
            let ok = team.is_some_and(|t| SHARES.iter().any(|&share| attempt(Team { share, ..t })));
            if !ok {
                'all: for n in [0usize, 1, 2, 4, 7, 12, 18, 26] {
                    for help in [[4u8, 2, 0], [2, 4, 0], [1, 2, 0]] {
                        for k in 0..54u8 {
                            let t = Team { n, help, p: k / 3 % 3 + 1, q: k % 3 + 1, deep: k / 9 % 3 + 2, anywhere: k >= 27, share: 1.0, earns: !args.iter().any(|a| a == "help") };
                            if attempt(t) {
                                break 'all;
                            }
                        }
                        if n == 0 {
                            break;
                        }
                    }
                }
            }
            let f = found.unwrap();
            if f.0.0 <= allow {
                (g, team) = (f.1, Some(f.2));
                if [20, 40, 48, 61, 74, 100].contains(&(g.round + 1)) {
                    let (cats, coffee): (Vec<_>, Vec<_>) = g.cats.iter().partition(|c| c.kind != Kind::Cafe);
                    println!("  round {}: lives {} | worth {} | {} cats, {} Cafes ({} with Moneymaker) | {:?}", g.round + 1, g.lives, g.money + g.cats.iter().map(|c| c.spent as u64).sum::<u64>(), cats.len(), coffee.len(), coffee.iter().filter(|c| c.bought[2] >= 3).count(), f.2);
                }
                g.play_round();
                continue;
            }
            println!("  teams with Cat Cafes lose at least {:?} in round {} ({:?})", f.0, g.round + 1, f.2);
            second = Some((f.0.0, f.1, f.2));
        }
        let mut plans = vec![last];
        plans.extend([false, true].into_iter().flat_map(|fresh| (0..bots.len()).map(move |i| (i, fresh))).filter(|p| *p != last));
        // whole teams of one or two finished builds
        plans.extend((bots.len()..bots.len() + 2 * 27).map(|i| (i, true)).filter(|p| *p != last));
        let mut best: Option<(i64, Game, (usize, bool))> = None;
        for (i, fresh) in plans {
            let mut h = g.clone();
            if i >= bots.len() {
                let j = i - bots.len();
                let k = j % 27;
                uniform(&mut h, &bots[if j < 27 { 0 } else { 7 }].spots[kind.i()], kind, (k / 3 % 3) as u8 + 1, (k % 3) as u8 + 1, (k / 9) as u8 + 2);
            } else if fresh {
                for id in h.cats.iter().map(|c| c.id).collect::<Vec<_>>() {
                    h.sell(id);
                }
            }
            while !h.cats.is_empty() || i < bots.len() {
                let had = h.money;
                bots[if i < bots.len() { i } else { 1 }].spend(&mut h);
                if h.money == had {
                    break;
                }
            }
            let mut t = h.clone();
            t.leaks = Some(vec![]);
            t.play_round();
            // lives lost to bloons this kind could have stopped; Camo ones don't count if it can never see them
            let lost: i64 = t.leaks.unwrap().iter().filter(|(b, _)| sees || !b.camo).map(|x| x.1).sum();
            if best.as_ref().is_none_or(|b| lost < b.0) {
                best = Some((lost, h, (i, fresh)));
            }
            if lost == 0 {
                break;
            }
        }
        let b = best.unwrap();
        (g, last) = match second {
            Some(f) if f.0 <= b.0 => {
                team = Some(f.2);
                (f.1, last)
            }
            _ => (b.1, (b.2.0, b.2.0 >= bots.len())),
        };
        g.leaks = Some(vec![]);
        let (left, cats) = (g.money, g.cats.clone());
        let r = g.play_round();
        if r.lives_lost == 0 {
            continue;
        }
        // what got through, and how many of the cats could have hurt it
        let mut by: BTreeMap<String, (u32, i64, usize)> = BTreeMap::new();
        let leaked = g.leaks.take().unwrap();
        for (b, n) in leaked.iter().cloned() {
            let can = cats.iter().filter(|c| (c.eff.camo || !b.camo) && !bloons::immune(b.t, c.eff.dmg)).count();
            let e = by.entry(name(&b)).or_insert((0, 0, can));
            e.0 += 1;
            e.1 += n;
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by_key(|x| -x.1.1);
        let what: Vec<String> = v.iter().take(6).map(|(k, (c, n, can))| format!("{c}x {k} ({n} lives, {can}/{} cats could hurt it)", cats.len())).collect();
        // the toughest thing that got through, and how much of it was left
        if let Some((b, _)) = leaked.iter().max_by_key(|x| x.1) {
            println!("  toughest: {} had {} hits left of {}", name(b), b.hp + b.armour, bloons::hits(b.t) + if b.fortified { catpop_rules::rounds::fortified(b.t) } else { 0 });
        }
        println!("round {} lost {} left {} | money unspent {left} | cats {} | {}", g.round, r.lives_lost, g.lives, cats.len(), what.join("; "));
        if g.is_over() && again {
            again = false;
            println!("-- LOST HERE; carrying on with 2323 lives");
            g.lives = 2323;
            g.money += catpop_rules::game::round_bonus(g.round as u32);
        }
    }
    let mut builds: BTreeMap<String, u32> = BTreeMap::new();
    for c in &g.cats {
        *builds.entry(format!("{}-{}-{}", c.bought[0], c.bought[1], c.bought[2])).or_default() += 1;
    }
    println!("{} {} | lives {} | cats {} | {:?}", if g.won() { "WON" } else { "LOST" }, g.round, g.lives, g.cats.len(), builds);
}
