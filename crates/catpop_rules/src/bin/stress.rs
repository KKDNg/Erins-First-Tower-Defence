//! Stress test: waves of bloons that keep growing until they overwhelm one
//! build, to measure how strong it is.
//!   stress            every build of every cat, as CSV
//!   stress money      what Cat Cafe path 3 earns
//!   stress stall      how much stronger Ice and Glue make an early, a middle and a late team (as CSV)
//!   stress weights    what the 100 rounds are made of
//!
//! Waves last 10 s and each sends 50% more layers than the last, from as
//! thin as round 1 to thicker than round 100. The score is the average
//! layers a second popped over all of them; "breaks" is the density at which
//! more than half a wave first gets past. Fish Blimps are scored on a line
//! of shells that never break, as damage a second.
//! Ice, Glue and the Cat Cafe are scored by how much they add to a standard
//! team of four cats standing around them.
use catpop_core::GridPos;
use catpop_rules::{bloons::{self, Dmg}, rounds::{self, parse_bloons, Group, Round}, Game, Kind};

const WAVE_S: f32 = 10.0;
const GROWTH: f32 = 1.5;
/// Layers a second in the first and last waves: the rounds run from about 5 to 1000.
const FIRST: f32 = 6.0;
const LAST: f32 = 1600.0;
const MIX: [&str; 10] = ["Red", "Violet", "Orange", "Black", "Yellow", "White", "Green", "Rainbow", "Blue", "Indigo"];
const TEAM: [(Kind, [u8; 3]); 4] = [(Kind::Mage, [2, 2, 0]), (Kind::Tack, [2, 2, 0]), (Kind::Cannon, [2, 2, 0]), (Kind::Ninja, [2, 2, 0])];
const TEAM_CAMO: [(Kind, [u8; 3]); 4] = [(Kind::Mage, [2, 2, 0]), (Kind::Tack, [2, 2, 0]), (Kind::Cannon, [2, 2, 0]), (Kind::Tack, [2, 2, 0])];

/// The same places in the middle and late in the game. A freeze or a slow multiplies what the cats around it do, so it is worth more there.
const MIDDLE: [(Kind, [u8; 3]); 4] = [(Kind::Mage, [2, 2, 3]), (Kind::Tack, [2, 2, 3]), (Kind::Cannon, [3, 2, 2]), (Kind::Ninja, [3, 2, 2])];
const LATE: [(Kind, [u8; 3]); 4] = [(Kind::Mage, [2, 2, 4]), (Kind::Tack, [4, 2, 2]), (Kind::Cannon, [4, 2, 2]), (Kind::Ninja, [2, 2, 4])];

fn support(k: Kind) -> bool {
    matches!(k, Kind::Ice | Kind::Glue | Kind::Cafe)
}

/// In the mixed crowd, Black or White (and what's inside them) is about 15%
/// of the layers. A cat that can't pop one of them is scored on 85% of its
/// popping, so bloons it can never pop don't end the run early.
const IMMUNE: f32 = 0.85;

fn fair_fight(base: &Game) -> (Game, Vec<f32>) {
    let mut g = base.clone();
    let mut f = vec![1.0; g.cats.len()];
    for (c, f) in g.cats.iter_mut().zip(&mut f) {
        if matches!(c.eff.dmg, Dmg::Physical | Dmg::Magical) {
            c.eff.dmg = Dmg::Purrfect;
            *f = IMMUNE;
        }
    }
    (g, f)
}

fn dealt(g: &Game, f: &[f32]) -> f32 {
    g.cats.iter().zip(f).map(|(c, f)| c.dealt as f32 * f).sum()
}

/// Waves from thin to far thicker than most rounds: the average layers a
/// second popped, and the density (layers a second) at which more than half
/// of a wave first gets past.
fn crowd(base: &Game, prefix: &str) -> (f32, f32) {
    crowd_to(base, prefix, LAST)
}

fn crowd_to(base: &Game, prefix: &str, last: f32) -> (f32, f32) {
    let (base, f) = fair_fight(base);
    let mut layers = FIRST * WAVE_S;
    let mut at = 0usize;
    let (mut total, mut waves) = (0.0f32, 0u32);
    let mut broke = 0.0f32;
    while layers <= last * WAVE_S {
        let mut items = vec![];
        let mut sum = 0.0;
        while sum < layers {
            let it = parse_bloons(&format!("{prefix}{}", MIX[at % MIX.len()])).unwrap()[0];
            sum += bloons::layers(it.tier) as f32;
            items.push(it);
            at += 1;
        }
        let n = items.len() as u32;
        let mut g = base.clone();
        g.lives = 1 << 40;
        g.round = 0;
        g.rounds = vec![Round { number: 1, groups: vec![Group { items, count: n, gap_s: WAVE_S / n as f32, turn_s: WAVE_S / n as f32, delay_s: 0.0 }] }];
        let lost = g.play_round().lives_lost as f32;
        total += dealt(&g, &f) / WAVE_S;
        waves += 1;
        if lost * 2.0 > sum && broke == 0.0 {
            broke = sum / WAVE_S;
        }
        layers *= GROWTH;
    }
    (total / waves as f32, if broke == 0.0 { last } else { broke })
}

fn blimps(base: &Game) -> f32 {
    let mut g = base.clone();
    g.lives = 1 << 40;
    g.round = 0;
    let (n, gap) = (24, 1.0);
    g.rounds = vec![Round { number: 1, groups: vec![Group { items: parse_bloons("Fortified Red Fish Blimp").unwrap(), count: n, gap_s: gap, turn_s: gap, delay_s: 0.0 }] }];
    g.play_round();
    dealt(&g, &vec![1.0; g.cats.len()]) / (n as f32 * gap)
}

fn give(g: &mut Game, k: Kind, at: GridPos, build: [u8; 3]) -> bool {
    let Some(id) = g.place(k, at) else { return false };
    (0..3).all(|p| (0..build[p]).all(|_| g.upgrade(id, p as u8 + 1)))
}

fn centre(g: &Game, k: Kind, at: GridPos) -> (f32, f32) {
    let h = g.tile(k) as f32 / 2.0;
    (at.x as f32 + h, at.y as f32 + h)
}

/// Free tiles with the most track in reach, best first.
fn spots(g: &Game, k: Kind, r: f32) -> Vec<GridPos> {
    let mut v = vec![];
    for y in 0..g.map.height {
        for x in 0..g.map.width {
            let at = GridPos::new(x, y);
            if g.can_place(k, at) {
                let c = centre(g, k, at);
                v.push((g.pts.iter().filter(|p| (p.0 - c.0).hypot(p.1 - c.1) <= r).count(), at));
            }
        }
    }
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().map(|x| x.1).collect()
}

fn rich() -> Game {
    let mut g = Game::default();
    g.money = 1 << 40;
    g
}

/// (mixed crowd, camo crowd, Fish Blimps, price, breaking point)
fn score(k: Kind, build: [u8; 3], stage: usize) -> (f32, f32, f32, u32, f32) {
    let mut g = rich();
    if !support(k) {
        let r = if k == Kind::Sniper { 999.0 } else { g.data.eff(k, build).range };
        let mut best = (-1.0f32, 0.0f32, 0.0f32, 0u32, 0.0f32);
        let n = if k == Kind::Sniper { 1 } else { 4 };
        for at in spots(&g, k, r).into_iter().take(n) {
            let mut h = g.clone();
            if !give(&mut h, k, at, build) {
                continue;
            }
            let (c, broke) = crowd(&h, "");
            best.4 = best.4.max(broke);
            let b = blimps(&h);
            best.0 = best.0.max(c);
            best.2 = best.2.max(b);
            if h.cats[0].eff.camo {
                best.1 = best.0;
            }
            best.3 = h.cats[0].spent;
        }
        return best;
    }
    // A tile with plenty of track near it, and the team on the best tiles around it.
    let at = spots(&g, k, 2.5)[0];
    let c0 = centre(&g, k, at);
    let mut placed = rich();
    assert!(give(&mut placed, k, at, [0; 3]));
    let team = |g: &mut Game, team: &[(Kind, [u8; 3])]| {
        for &(tk, tb) in team {
            let r = g.data.eff(tk, tb).range;
            // chosen with the support cat's tile taken, so both runs use the same tiles
            let pick = spots(g, tk, r).into_iter().find(|&s| {
                let c = centre(g, tk, s);
                s != at && (c.0 - c0.0).hypot(c.1 - c0.1) <= 2.0
            });
            assert!(give(g, tk, pick.expect("room for the team"), tb));
        }
    };
    let (mut without, mut without_camo) = (rich(), rich());
    team(&mut without, [&TEAM, &MIDDLE, &LATE][stage]);
    team(&mut without_camo, [&TEAM_CAMO, &MIDDLE, &LATE][stage]);
    let (mut with, mut with_camo) = (without.clone(), without_camo.clone());
    if !give(&mut with, k, at, build) || !give(&mut with_camo, k, at, build) {
        return (0.0, 0.0, 0.0, 0, 0.0);
    }
    g = with;
    let cost = g.cats.last().unwrap().spent;
    let (c, broke) = crowd_to(&g, "", LASTS[stage]);
    (c - crowd_to(&without, "", LASTS[stage]).0, crowd_to(&with_camo, "Camo ", LASTS[stage]).0 - crowd_to(&without_camo, "Camo ", LASTS[stage]).0, {
        // A build that stops Fish Blimps for good would score without end; the most a
        // 75% slow can add is three times the team's own damage.
        let alone = blimps(&without);
        (blimps(&g) - alone).min(3.0 * alone)
    }, cost, broke)
}

/// How much stronger each Ice and Glue build makes the four cats around it, at three stages of the game: the share it adds
/// to what they pop in crowds, in camo crowds and against Fish Blimps, and what those four cats cost.
fn stall() {
    println!("cat,p1,p2,p3,stage,crowd,camo,blimp,team");
    let jobs: Vec<(Kind, [u8; 3], usize)> = [Kind::Ice, Kind::Glue].into_iter().flat_map(|k| builds().into_iter().flat_map(move |b| (0..3).map(move |s| (k, b, s)))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            sc.spawn(|| loop {
                let Some(&(k, b, st)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                let (c, m, f, _, _) = score(k, b, st);
                let (tc, tm, tf, cost) = alone(k, st);
                println!("{},{},{},{},{st},{:.4},{:.4},{:.4},{cost}", k.name(), b[0], b[1], b[2], c / tc, m / tm, f / tf);
            });
        }
    });
}

/// The team of a stage by itself, on the tiles it gets around that stall cat: crowd, camo crowd, blimps, price.
/// A strong team pops everything the usual waves hold, which would hide what a stall cat adds, so its waves go on for longer.
const LASTS: [f32; 3] = [LAST, LAST * 4.0, LAST * 8.0];

fn alone(k: Kind, stage: usize) -> (f32, f32, f32, u32) {
    let at = spots(&rich(), k, 2.5)[0];
    let c0 = centre(&rich(), k, at);
    let make = |t: &[(Kind, [u8; 3])]| {
        let mut g = rich();
        for &(tk, tb) in t {
            let r = g.data.eff(tk, tb).range;
            let pick = spots(&g, tk, r).into_iter().find(|&s| { let c = centre(&g, tk, s); s != at && (c.0 - c0.0).hypot(c.1 - c0.1) <= 2.0 });
            assert!(give(&mut g, tk, pick.expect("room"), tb));
        }
        g
    };
    let (a, b) = (make([&TEAM, &MIDDLE, &LATE][stage]), make([&TEAM_CAMO, &MIDDLE, &LATE][stage]));
    (crowd_to(&a, "", LASTS[stage]).0, crowd_to(&b, "Camo ", LASTS[stage]).0, blimps(&a), a.cats.iter().map(|c| c.spent).sum())
}

fn builds() -> Vec<[u8; 3]> {
    let mut v = vec![[0; 3]];
    for p in 0..3 {
        for t in 0..=4u8 {
            for o in [0u8, 2] {
                let mut b = [o; 3];
                b[p] = t;
                if !v.contains(&b) {
                    v.push(b);
                }
            }
        }
    }
    v
}

fn weights() {
    let (mut shell, mut plain, mut camo) = (0u64, 0u64, 0u64);
    fn shells(t: usize) -> u64 {
        (if bloons::is_fish(t) { bloons::hits(t) as u64 } else { 0 }) + bloons::children(t).iter().map(|&c| shells(c)).sum::<u64>()
    }
    for r in rounds::load() {
        for g in &r.groups {
            for i in 0..g.count {
                let it = g.items[i as usize % g.items.len()];
                let s = shells(it.tier);
                let rest = bloons::layers(it.tier) as u64 - s;
                shell += s;
                if it.camo { camo += rest } else { plain += rest }
            }
        }
    }
    // how thick the rounds are: layers a second, shells left out
    let mut d: Vec<(u32, f32)> = rounds::load().iter().map(|r| {
        let l: u64 = r.groups.iter().flat_map(|g| (0..g.count).map(move |i| g.items[i as usize % g.items.len()].tier)).map(|t| bloons::layers(t) as u64 - shells(t)).sum();
        (r.number, l as f32 / r.span().max(8.0))
    }).collect();
    for (n, x) in d.iter().step_by(7) { print!("{n}:{x:.0} "); }
    d.sort_by(|a, b| a.1.total_cmp(&b.1));
    println!("\ndensity 10/25/50/75/90%: {:.0} {:.0} {:.0} {:.0} {:.0}", d[10].1, d[25].1, d[50].1, d[75].1, d[90].1);
    let all = (shell + plain + camo) as f32;
    println!("plain {:.3} camo {:.3} blimp shells {:.3} of {} layers", plain as f32 / all, camo as f32 / all, shell as f32 / all, all);
}

/// What Cat Cafe's money path earns, in dollars a round: the same team of
/// four stands in its circle and plays each of the 100 rounds, with and
/// without the upgrade. The discount is what it takes off that team's price.
fn money() {
    let mut base = rich();
    let at = spots(&base, Kind::Cafe, 2.5)[0];
    let c0 = centre(&base, Kind::Cafe, at);
    assert!(give(&mut base, Kind::Cafe, at, [0; 3]));
    let mut full = 0u32;
    for (tk, tb) in TEAM {
        let r = base.data.eff(tk, tb).range;
        let s = spots(&base, tk, r).into_iter().find(|&s| {
            let c = centre(&base, tk, s);
            (c.0 - c0.0).hypot(c.1 - c0.1) <= 2.0
        });
        assert!(give(&mut base, tk, s.expect("room"), tb));
        full += base.cats.last().unwrap().spent;
    }
    println!("team ${full}, 10% of it ${}", full / 10);
    let play = |build: u8| -> Vec<u64> {
        let mut g = base.clone();
        let id = g.cats[0].id;
        for _ in 0..build {
            assert!(g.upgrade(id, 3));
        }
        (0..100).map(|n| {
            let mut h = g.clone();
            h.round = n;
            h.lives = 1 << 40;
            let before = h.money;
            h.play_round();
            h.money - before
        }).collect()
    };
    let runs: Vec<Vec<u64>> = std::thread::scope(|s| (0..=4u8).map(|t| { let play = &play; s.spawn(move || play(t)) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    for t in 1..=4 {
        let gain = |a: usize, b: usize| (a..b).map(|n| runs[t][n] as f32 - runs[t - 1][n] as f32).sum::<f32>() / (b - a) as f32;
        println!("tier {t}: ${:.0} a round over all 100 (rounds 1-25 ${:.0}, 26-50 ${:.0}, 51-75 ${:.0}, 76-100 ${:.0})", gain(0, 100), gain(0, 25), gain(25, 50), gain(50, 75), gain(75, 100));
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("money") {
        return money();
    }
    if std::env::args().nth(1).as_deref() == Some("weights") {
        return weights();
    }
    if std::env::args().nth(1).as_deref() == Some("stall") {
        return stall();
    }
    let jobs: Vec<(Kind, [u8; 3])> = Kind::ALL.into_iter().flat_map(|k| builds().into_iter().map(move |b| (k, b))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&(k, b)) = jobs.get(i) else { return };
                let r = score(k, b, 0);
                out.lock().unwrap().push((i, k, b, r));
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|x| x.0);
    println!("cat,p1,p2,p3,crowd,camo,blimp,cost,breaks");
    for (_, k, b, r) in out {
        println!("{},{},{},{},{:.2},{:.2},{:.2},{},{:.0}", k.name(), b[0], b[1], b[2], r.0, r.1, r.2, r.3, r.4);
    }
}
