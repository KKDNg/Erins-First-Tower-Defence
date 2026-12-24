//! Value lab: one cat at its best spot against a steady stream, popping
//! power per $1000 spent, for every build.
//!   lab            crowd (Yellow..Rainbow ) and blimp tests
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
    g.rounds = vec![Round { number: 1, groups: vec![Group { items: parse_bloons(stream).unwrap(), count, gap_s: gap, turn_s: gap, delay_s: 0.0 }] }];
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
    if std::env::args().nth(1).as_deref() == Some("stall") { stall_report(); return; }
    if std::env::args().nth(1).as_deref() == Some("blimp") { blimp_report(); return; }
    println!("cat      build  cost   crowd/s  per$1k   blimp/s  per$1k");
    for k in Kind::ALL {
        if matches!(k, Kind::Ice | Kind::Glue | Kind::Cafe) {
            continue;
        }
        for b in builds() {
            let Some((crowd, cost)) = test(k, b, "Yellow/Green/Blue/Indigo/Violet/Rainbow", 600, 0.1) else { continue };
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

/// Extra hits a Tack Cat at a U-bend lands with one stall cat beside it.
#[allow(dead_code)]
fn stall_uplift(hitter: Kind, stall: Kind, build: [u8; 3], stream: &str, count: u32, gap: f32) -> (f32, u32, u64) {
    let run = |with: bool| -> (u64, u32) {
        let mut g = Game::default();
        g.money = 10_000_000;
        let bot = Bot::new(&g, &[hitter, stall]);
        let tack_at = bot.spots[hitter.i()][0].1;
        let tid = g.place(hitter, tack_at).unwrap();
        let mut spent = 0;
        if with {
            // the best stall spot that's free and covers the same stretch as the Tack
            let tc = (tack_at.x as f32 + 1.0, tack_at.y as f32 + 1.0);
            let mut spots: Vec<_> = bot.spots[stall.i()].clone();
            spots.sort_by(|a, b| {
                let da = (a.1.x as f32 + 1.0 - tc.0).hypot(a.1.y as f32 + 1.0 - tc.1);
                let db = (b.1.x as f32 + 1.0 - tc.0).hypot(b.1.y as f32 + 1.0 - tc.1);
                da.total_cmp(&db)
            });
            let before = g.money;
            let id = spots.iter().find_map(|s| g.place(stall, s.1)).unwrap();
            for (p, &t) in build.iter().enumerate() {
                for _ in 0..t {
                    assert!(g.upgrade(id, p as u8 + 1));
                }
            }
            spent = (before - g.money) as u32;
        }
        g.rounds = vec![Round { number: 1, groups: vec![Group { items: parse_bloons(stream).unwrap(), count, gap_s: gap, turn_s: gap, delay_s: 0.0 }] }];
        g.lives = 1 << 40;
        let lost = g.play_round().lives_lost as u64;
        let _ = tid;
        (lost, spent)
    };
    let (alone, _) = run(false);
    let (with, spent) = run(true);
    // lives saved by adding the stall cat
    (alone as f32 - with as f32, spent, alone)
}

#[allow(dead_code)]
fn stall_report() {
    println!("partner stream            stall build spent  lost-alone  saved  saved/$1k");
    for (hitter, stream, count, gap) in [
        (Kind::Tack, "Violet", 150u32, 0.4f32),
        (Kind::Dart, "Indigo", 150, 0.4),
        (Kind::Cannon, "Violet", 150, 0.4),
        (Kind::Tack, "Red Fish Blimp", 2, 20.0),
    ] {
        for k in [Kind::Ice, Kind::Glue] {
            for b in [[0, 0, 0], [2, 0, 0], [0, 2, 0], [0, 0, 2], [2, 2, 0], [3, 2, 0], [2, 3, 0], [0, 2, 3]] {
                let (c, spent, alone) = stall_uplift(hitter, k, b, stream, count, gap);
                println!("{:7} {:16}  {:5} {}{}{}  {:5}  {:10}  {:5.0}  {:9.1}", hitter.name(), stream, k.name(), b[0], b[1], b[2], spent, alone, c, 1000.0 * c / spent as f32);
            }
        }
    }
}

#[allow(dead_code)]
fn g_can(_k: Kind, b: [u8; 3]) -> bool {
    b.iter().filter(|&&t| t == 3).count() <= 1
}

/// Damage a fixed team does to one Fortified Fish Blimp passing by, with each stall build beside it: what freezing or gluing blimps is worth.
fn blimp_report() {
    println!("blimp                       stall build  spent   team damage   times as much");
    for stream in ["Fortified Red Fish Blimp", "Fortified Blue Fish Blimp"] {
        let run = |stall: Option<(Kind, [u8; 3])>| -> (u64, u64) {
            let mut g = Game::default();
            g.money = 10_000_000;
            let bot = Bot::new(&g, &[Kind::Dart, Kind::Ninja, Kind::Mage, Kind::Ice, Kind::Glue]);
            let mut spent = 0;
            if let Some((k, b)) = stall {
                let m = g.money;
                let id = bot.spots[k.i()].iter().find_map(|s| g.place(k, s.1)).unwrap();
                for (p, &t) in b.iter().enumerate() {
                    for _ in 0..t { assert!(g.upgrade(id, p as u8 + 1)); }
                }
                spent = m - g.money;
            }
            for (k, b) in [(Kind::Dart, [2u8, 4, 2]), (Kind::Ninja, [2, 2, 0]), (Kind::Mage, [2, 2, 3]), (Kind::Dart, [2, 2, 4])] {
                // beside the stall cat's favourite spot
                let c = bot.spots[Kind::Ice.i()][0].1;
                let mut s = bot.spots[k.i()].clone();
                s.sort_by_key(|x| (x.1.x - c.x).pow(2) + (x.1.y - c.y).pow(2));
                let id = s.iter().find_map(|x| g.place(k, x.1)).unwrap();
                for (p, &t) in b.iter().enumerate() {
                    for _ in 0..t { assert!(g.upgrade(id, p as u8 + 1)); }
                }
            }
            g.rounds = vec![Round { number: 1, groups: vec![Group { items: parse_bloons(stream).unwrap(), count: 1, gap_s: 1.0, turn_s: 1.0, delay_s: 0.0 }] }];
            g.lives = 1 << 40;
            g.play_round();
            (g.cats.iter().map(|c| c.dealt).sum(), spent)
        };
        let (alone, _) = run(None);
        println!("{stream:26}  none              0   {alone:11}");
        for (k, b) in [(Kind::Ice, [3, 2, 2]), (Kind::Ice, [4, 0, 0]), (Kind::Ice, [4, 2, 2]), (Kind::Glue, [2, 2, 3]), (Kind::Glue, [2, 2, 4]), (Kind::Ninja, [2, 4, 2])] {
            let (with, spent) = run(Some((k, b)));
            println!("{stream:26}  {:5} {}{}{}  {spent:7}   {with:11}   {:.2}", k.name(), b[0], b[1], b[2], with as f64 / alone as f64);
        }
    }
}
