//! Value lab: one cat at its best spot against a steady stream, popping
//! power per $1000 spent, for every build.
//!   lab            crowd (Yellow..Rainbow and Ceramics) and blimp tests
use catpop_rules::{bot::Bot, cats::can_buy, rounds::{parse_bloons, Group, Round}, Game, Kind};

fn test(kind: Kind, build: [u8; 3], stream: &str, count: u32, gap: f32) -> Option<(f32, u32)> {
    let mut g = Game::default();
    g.money = 10_000_000;
    let bot = Bot::new(&g, &[kind]);
    let at = bot.spots[kind.i()].first()?.1;
    let id = g.place(kind, at)?;
    for (p, &n) in build.iter().enumerate() {
        for _ in 0..n {
            if !g.upgrade(id, p as u8 + 1) {
                return None;
            }
        }
    }
    let cost = g.cats[0].spent;
    g.rounds = vec![Round { number: 1, groups: vec![Group { items: parse_bloons(stream).unwrap(), count, gap_s: gap, delay_s: 0.0 }] }];
    g.lives = 1 << 40;
    g.play_round();
    let earned = g.cats[0].dealt as f32;
    let window = count as f32 * gap;
    Some((earned / window, cost))
}

fn builds() -> Vec<[u8; 3]> {
    let mut v = vec![[0, 0, 0]];
    for p in 0..3 {
        for t in 1..=3u8 {
            let mut b = [0; 3];
            b[p] = t;
            v.push(b);
        }
    }
    for a in 0..3 {
        for b in 0..3 {
            if a != b {
                let mut x = [0; 3];
                x[a] = 3;
                x[b] = 2;
                v.push(x);
            }
        }
    }
    v.push([3, 2, 2]);
    v.push([2, 3, 2]);
    v.push([2, 2, 3]);
    v.retain(|b| {
        // must be reachable one tier at a time
        let mut cur = [0u8; 3];
        for p in 0..3 {
            for _ in 0..b[p] {
                if !can_buy(cur, p as u8 + 1) { return false; }
                cur[p] += 1;
            }
        }
        true
    });
    v
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("spots") { spot_counts(); return; }
    println!("cat      build  cost   crowd/s  per$1k   blimp/s  per$1k");
    for k in Kind::ALL {
        if matches!(k, Kind::Ice | Kind::Glue | Kind::Village) {
            continue;
        }
        for b in builds() {
            let Some((crowd, cost)) = test(k, b, "Yellow/Green/Blue/Indigo/Violet/Rainbow/Ceramic", 600, 0.1) else { continue };
            let (blimp, _) = test(k, b, "Red Fish Blimp", 4, 15.0).unwrap_or((0.0, cost));
            println!("{:8} {}{}{}  {:5}  {:7.1}  {:6.2}  {:7.1}  {:6.2}", k.name(), b[0], b[1], b[2], cost, crowd, crowd / cost as f32 * 1000.0, blimp, blimp / cost as f32 * 1000.0);
        }
    }
}

#[allow(dead_code)]
fn spot_counts() {
    let g = Game::default();
    let bot = Bot::new(&g, &Kind::ALL);
    for k in Kind::ALL {
        eprintln!("{:8} {} spots, best cover {:.2}", k.name(), bot.spots[k.i()].len(), bot.spots[k.i()].first().map_or(0.0, |s| s.0));
    }
}
