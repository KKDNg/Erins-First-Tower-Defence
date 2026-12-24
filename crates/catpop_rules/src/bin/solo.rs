//! Plays the 100 rounds with one kind of cat only, and says where it loses and to what:  solo Dart
//! No Cat Cafe and no stall cats. Before each round it tries out several plans on a copy of the game (buy a little
//! or a lot, or sell everything and start again, as selling gives everything back) and keeps the one that loses the fewest lives.
use catpop_rules::{bloons, bot::Bot, game::Bloon, Game, Kind};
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind = Kind::ALL.into_iter().find(|k| k.name() == args[0]).expect("a cat's name, like Dart");
    let mut g = Game::default();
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
        (g, last) = (b.1, (b.2.0, b.2.0 >= bots.len()));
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
            println!("  toughest: {} had {} hits left of {}", name(b), b.hp, bloons::hits(b.t) * if b.fortified { catpop_rules::rounds::FORTIFIED } else { 1 });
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
    println!("{} {} | cats {} | {:?}", if g.won() { "WON" } else { "LOST" }, g.round, g.cats.len(), builds);
}
