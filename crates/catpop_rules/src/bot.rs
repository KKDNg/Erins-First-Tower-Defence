//! A sensible computer player for the redesign's rules.
//!
//! Before each round it spends its money on whatever adds the most
//! "team strength" per dollar. Team strength is a few pools of popping
//! power (everything, Black, White, camo, and single-target power for
//! Fish Blimps), each worth up to what the next few rounds
//! need, so the bot covers what's coming instead of piling on one thing.

use crate::bloons::{self, Dmg};
use crate::cats::{self, can_buy, Eff, Kind};
use crate::game::{refresh_cats, Cat, Game};
use crate::rounds::Round;
use catpop_core::GridPos;

/// A pool of popping power: who can help (spots camo? not Magical? not
/// Physical?) and against what (crowds, or one big bloon).
struct Pool {
    camo: bool,
    heavy: bool,
    forbid: Option<Dmg>,
}
const POOL: [Pool; 10] = [
    Pool { camo: false, heavy: false, forbid: None },
    Pool { camo: false, heavy: false, forbid: Some(Dmg::Magical) },
    Pool { camo: false, heavy: false, forbid: Some(Dmg::Physical) },
    Pool { camo: true, heavy: false, forbid: None },
    Pool { camo: true, heavy: false, forbid: Some(Dmg::Magical) },
    Pool { camo: true, heavy: false, forbid: Some(Dmg::Physical) },
    Pool { camo: false, heavy: true, forbid: None },
    Pool { camo: false, heavy: true, forbid: Some(Dmg::Magical) },
    Pool { camo: false, heavy: true, forbid: Some(Dmg::Physical) },
    Pool { camo: true, heavy: true, forbid: None },
];
const POOLS: usize = 10;

#[derive(Clone, Copy, Debug)]
enum Action {
    /// A new cat, with `n` tiers bought on `path` straight away.
    Place(Kind, GridPos, u8, u8),
    /// `n` more tiers on `path`.
    Upgrade(u32, u8, u8),
    /// Sell a cat and put a better one on the same spot, with `n` tiers on `path`.
    Replace(u32, Kind, u8, u8),
}

pub struct Bot {
    /// The kinds the bot may buy.
    pub kinds: Vec<Kind>,
    /// Free tiles per kind, best track coverage first.
    pub spots: Vec<Vec<(f32, GridPos)>>,
    /// Never saves up: always buys the best thing it can afford.
    pub eager: bool,
    /// Plans for this many times what the next rounds need, instead of the usual 1.5.
    pub margin: Option<f32>,
}

impl Bot {
    pub fn new(g: &Game, kinds: &[Kind]) -> Bot {
        Self::with_spots(g, kinds, false)
    }

    /// `anywhere`: cats may stand on any free cell, not only where the owner's strategy puts their kind.
    pub fn with_spots(g: &Game, kinds: &[Kind], anywhere: bool) -> Bot {
        let mut spots = vec![vec![]; Kind::ALL.len()];
        for k in Kind::ALL {
            let e = g.data.eff(k, [0; 3]);
            let n = g.tile(k);
            let h = n as f32 / 2.0;
            let r = g.reach(k, &e);
            let mut v = vec![];
            for y in 0..g.map.height {
                for x in 0..g.map.width {
                    let at = GridPos::new(x, y);
                    if g.can_place(k, at) {
                        v.push((cover(g, (x as f32 + h, y as f32 + h), r, k), at));
                    }
                }
            }
            // The owner's strategy: edges are for Snipers only; Tack, Ice
            // and Cannon go at U-bends; everything else fills the middle.
            v.retain(|&(_, at)| {
                if anywhere {
                    return true;
                }
                let edge = at.x == 0 || at.y == 0 || at.x + n >= g.map.width || at.y + n >= g.map.height;
                match k {
                    Kind::Sniper => edge,
                    Kind::Tack | Kind::Ice | Kind::Glue | Kind::Cannon => !edge && legs(g, (at.x as f32 + h, at.y as f32 + h), r.max(1.5) + 0.5) >= 2,
                    _ => !edge,
                }
            });
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            spots[k.i()] = v;
        }
        Bot { kinds: kinds.to_vec(), spots, eager: false, margin: None }
    }

    /// Whether the owner's strategy lets kind `k` stand at `at`.
    fn allowed(&self, k: Kind, at: Option<GridPos>) -> bool {
        at.map_or(false, |at| self.spots[k.i()].iter().any(|s| s.1 == at))
    }

    /// What the next few rounds need from each pool, in layers per second.
    fn needs(g: &Game) -> [f32; POOLS] {
        let mut need = [0.0f32; POOLS];
        // Crowds: the next 3 rounds. Bloons only some cats can pop (Black,
        // White, camo, Fish Blimps): the next 6, so the right cats
        // are in place before those rounds arrive.
        for (i, r) in g.rounds.iter().skip(g.round).take(6).enumerate() {
            let n = round_needs(r);
            for k in 0..POOLS {
                if k == 0 && i >= 3 {
                    continue;
                }
                need[k] = need[k].max(n[k]);
            }
        }
        need
    }

    fn score(g: &Game, cats: &[Cat], need: &[f32; POOLS]) -> f32 {
        let mut pool = [0.0f32; POOLS];
        // Stall cats keep bloons in everyone else's range for longer:
        // bloon-seconds of stall per second, which multiplies the crowd
        // pools (Fish Blimps can't be stalled, so not the
        // heavy ones).
        let mut stall = 0.0f32;
        let mut sticky = 0.0f32;
        for c in cats {
            if c.eff.has(cats::STICKY_BIG) {
                let e = &c.eff;
                sticky += e.aps * e.pierce.max(1) as f32 * e.freeze_s * e.slow * cover_cached(g, c, g.reach(c.kind, e));
            }
            if c.eff.dmg == Dmg::Stall {
                let e = &c.eff;
                let n = e.pierce.max(1) as f32;
                stall += e.aps * n * e.freeze_s * e.slow * cover_cached(g, c, g.reach(c.kind, e));
            }
        }
        let boost = 1.0 + (stall * 0.15).min(0.6);
        // Thick And Creamy also slows Fish Blimps.
        let heavy_boost = 1.0 + (sticky * 0.15).min(0.6);
        for c in cats {
            if c.kind == Kind::Cafe {
                continue;
            }
            let e = &c.eff;
            let r = if c.kind == Kind::Sniper { 999.0 } else { g.reach(c.kind, e) };
            let cv = cover_cached(g, c, r);
            let (p, single) = real_power(g, c);
            if e.dmg == Dmg::Stall && e.damage == 0 {
                continue;
            }
            // Stall cats with damage hit as Purr-fect.
            let dm = if e.dmg == Dmg::Stall { Dmg::Purrfect } else { e.dmg };
            for (k, d) in POOL.iter().enumerate() {
                if (d.camo && !e.camo) || d.forbid == Some(dm) {
                    continue;
                }
                pool[k] += if d.heavy { single } else { p } * cv;
            }
        }
        for (k, d) in POOL.iter().enumerate() {
            pool[k] *= if d.heavy { heavy_boost } else { boost };
        }
        let mut s = pool[0] * 1e-3;
        // A bloon your cats can't touch leaks whole, so the gated pools
        // (Black, White, camo, big bloons) count three times.
        for k in 0..POOLS {
            if need[k] > 0.0 {
                let w = if k == 0 { 1.0 } else { gated_weight() };
                s += w * need[k] * (1.0 - (-pool[k] / need[k]).exp());
            }
        }
        s
    }

    fn try_action(g: &Game, a: Action) -> Option<(Vec<Cat>, u32)> {
        let mut cats = g.cats.clone();
        let (i, path, n, mut cost) = match a {
            Action::Place(k, at, path, n) => {
                cats.push(new_cat(k, at, g.data.eff(k, [0; 3])));
                (cats.len() - 1, path, n, g.data.base(k).cost)
            }
            Action::Upgrade(id, path, n) => (cats.iter().position(|c| c.id == id)?, path, n, 0),
            Action::Replace(id, k, path, n) => {
                let j = cats.iter().position(|c| c.id == id)?;
                let old = cats.remove(j);
                let at = replace_at(g, &old, k)?;
                cats.push(new_cat(k, at, g.data.eff(k, [0; 3])));
                // selling pays back everything spent on the old cat
                let base = g.data.base(k).cost;
                (cats.len() - 1, path, n, base.saturating_sub(old.spent).max(50))
            }
        };
        for _ in 0..n {
            let c = &mut cats[i];
            if !can_buy(c.bought, path) {
                return None;
            }
            let t = c.bought[path as usize - 1] + 1;
            cost += g.data.up(c.kind, path, t)?.cost;
            c.bought[path as usize - 1] = t;
        }
        refresh_cats(&g.data, &mut cats);
        Some((cats, cost))
    }

    fn best(&self, g: &Game) -> Option<(Action, u32)> {
        let mut need = Self::needs(g);
        if let Some(m) = self.margin {
            need.iter_mut().for_each(|n| *n *= m / 1.5);
        }
        let now = Self::score(g, &g.cats, &need);
        let mut options: Vec<(f32, u32, Action)> = vec![];
        for &k in &self.kinds {
            let picks: Vec<GridPos> = if k == Kind::Cafe {
                // where the most cats would be in its circle
                let e = g.data.eff(k, [0; 3]);
                let r = g.reach(k, &e);
                let mut v: Vec<(usize, GridPos)> = self.spots[k.i()]
                    .iter()
                    .filter(|s| g.can_place(k, s.1))
                    .map(|s| {
                        let c = (s.1.x as f32 + 0.5, s.1.y as f32 + 0.5);
                        let n = g.cats.iter().filter(|o| crate::game::touches(c, r, o.at, g.tile(o.kind) as f32)).count();
                        (n, s.1)
                    })
                    .collect();
                v.sort_by(|a, b| b.0.cmp(&a.0));
                v.into_iter().take(6).map(|x| x.1).collect()
            } else {
                self.spots[k.i()].iter().find(|s| g.can_place(k, s.1)).map(|s| s.1).into_iter().collect()
            };
            for at in picks {
                for (path, n) in [(1u8, 0u8), (1, 1), (1, 2), (1, 3), (1, 4), (2, 1), (2, 2), (2, 3), (2, 4), (3, 1), (3, 2), (3, 3), (3, 4)] {
                    let a = Action::Place(k, at, path, n);
                    if let Some((cats, cost)) = Self::try_action(g, a) {
                        options.push(((Self::score(g, &cats, &need) - now) / cost as f32, cost, a));
                    }
                }
            }
        }
        for c in &g.cats {
            for path in 1..=3u8 {
                for n in 1..=4u8 {
                    let a = Action::Upgrade(c.id, path, n);
                    if let Some((cats, cost)) = Self::try_action(g, a) {
                        options.push(((Self::score(g, &cats, &need) - now) / cost as f32, cost, a));
                    }
                }
            }
        }
        // Sell an old cat on a good spot for a better one on the same spot.
        for c in g.cats.iter() {
            for &k in self.kinds.iter() {
                if !self.allowed(k, replace_at(g, c, k)) {
                    continue;
                }
                for (path, n) in [(1u8, 0u8), (1, 1), (2, 1), (3, 1), (1, 2), (2, 2), (3, 2), (1, 3), (2, 3), (3, 3)] {
                    let a = Action::Replace(c.id, k, path, n);
                    if let Some((cats, cost)) = Self::try_action(g, a) {
                        options.push(((Self::score(g, &cats, &need) - now) / cost as f32, cost, a));
                    }
                }
            }
        }
        options.retain(|o| o.0 > 0.0);
        if std::env::var("BOT_DEBUG").ok().and_then(|v| v.parse::<usize>().ok()) == Some(g.round) {
            let mut o = options.clone();
            o.sort_by(|a, b| b.0.total_cmp(&a.0));
            eprintln!("round {} money {} need {:?}", g.round + 1, g.money, need.map(|x| x.round()));
            for x in o.iter().take(8) {
                eprintln!("  {:.4} ${} {:?}", x.0, x.1, x.2);
            }
        }
        let best = options.iter().cloned().max_by(|a, b| a.0.total_cmp(&b.0))?;
        let affordable = options.iter().cloned().filter(|o| o.1 as u64 <= g.money).max_by(|a, b| a.0.total_cmp(&b.0));
        // Save up for the best thing if two rounds of income will cover it;
        // otherwise buy the best thing that's affordable now.
        let income: u64 = g.rounds.iter().skip(g.round).take(2).map(|r| r.layers() + crate::game::round_bonus(r.number)).sum();
        match affordable {
            Some(n) if n.1 == best.1 && n.0 == best.0 => Some((n.2, n.1)),
            Some(n) if self.eager || best.1 as u64 > g.money + income => Some((n.2, n.1)),
            _ => Some((best.2, best.1)),
        }
    }

    /// Would the cats on the map get through the next few rounds without losing a life?
    fn safe(g: &Game) -> bool {
        let mut h = g.clone();
        h.record = false;
        (0..4).all(|_| h.won() || h.play_round().lives_lost == 0)
    }

    /// The Cat Cafe money upgrade (path 3) that pays for itself soonest: where, how many tiers, price, rounds to pay back.
    fn money_plan(&self, g: &Game) -> Option<(Option<u32>, GridPos, u8, u32, f32)> {
        if !self.kinds.contains(&Kind::Cafe) {
            return None;
        }
        let left = (g.rounds.len() - g.round) as f32;
        let cash = g.last.as_ref().map_or(0.0, |r| r.cash as f32);
        let all: f32 = g.cats.iter().map(|c| c.earned as f32).sum::<f32>().max(1.0);
        // What Tip Jar would add: a round's pay for the cats in the circle that have none yet.
        let tips = |at: GridPos, r: f32| {
            let c = (at.x as f32 + 0.5, at.y as f32 + 0.5);
            cash * g.cats.iter().filter(|o| o.kind != Kind::Cafe && o.eff.money < 1.5 && crate::game::touches(c, r, o.at, g.tile(o.kind) as f32)).map(|o| o.earned as f32).sum::<f32>() / all
        };
        let mut places: Vec<(Option<u32>, GridPos, [u8; 3], f32, u32)> = g.cats.iter().filter(|c| c.kind == Kind::Cafe).map(|c| (Some(c.id), c.at, c.bought, c.eff.range, 0)).collect();
        let r = g.data.eff(Kind::Cafe, [0; 3]).range;
        if let Some(at) = self.spots[Kind::Cafe.i()].iter().map(|s| s.1).filter(|&at| g.can_place(Kind::Cafe, at)).max_by(|a, b| tips(*a, r).total_cmp(&tips(*b, r))) {
            places.push((None, at, [0; 3], r, g.place_cost(Kind::Cafe, at)));
        }
        let mut best: Option<(Option<u32>, GridPos, u8, u32, f32)> = None;
        for (id, at, mut b, r, mut cost) in places {
            let mut gain = 0.0;
            let mut n = 0;
            while can_buy(b, 3) {
                b[2] += 1;
                n += 1;
                cost += g.data.up(Kind::Cafe, 3, b[2]).unwrap().cost;
                gain += match b[2] {
                    1 => cats::INCOME_1 as f32,
                    3 => tips(at, r),
                    4 => cats::INCOME_4 as f32,
                    _ => 0.0,
                };
                let back = cost as f32 / gain.max(0.01);
                if back < left * 0.6 && best.as_ref().map_or(true, |x| back < x.4) {
                    best = Some((id, at, n, cost, back));
                }
            }
        }
        best
    }

    pub fn spend(&self, g: &mut Game) {
        // Money first, but only while the cats it has can look after themselves: then it buys the Cat Cafe
        // upgrade that pays back soonest, or saves up for it if ten rounds of income will do.
        while let Some((id, at, n, cost, _)) = self.money_plan(g) {
            let income = g.last.as_ref().map_or(0, |r| r.cash) + g.cats.iter().map(|c| c.eff.income as u64).sum::<u64>();
            if g.money + 10 * income < cost as u64 || !Self::safe(g) {
                break;
            }
            if g.money < cost as u64 {
                return;
            }
            let Some(id) = id.or_else(|| g.place(Kind::Cafe, at)) else { break };
            if !(0..n).all(|_| g.upgrade(id, 3)) {
                break;
            }
        }
        for _ in 0..200 {
            let Some((a, cost)) = self.best(g) else { return };
            if g.money < cost as u64 {
                return;
            }
            let ok = match a {
                Action::Place(k, at, path, n) => match g.place(k, at) {
                    Some(id) => (0..n).all(|_| g.upgrade(id, path)),
                    None => false,
                },
                Action::Upgrade(id, path, n) => (0..n).all(|_| g.upgrade(id, path)),
                Action::Replace(id, k, path, n) => {
                    let at = g.cats.iter().find(|c| c.id == id).and_then(|c| replace_at(g, c, k));
                    match at {
                        Some(at) if g.sell(id) => match g.place(k, at) {
                            Some(nid) => (0..n).all(|_| g.upgrade(nid, path)),
                            None => false,
                        },
                        _ => false,
                    }
                }
            };
            if !ok {
                return;
            }
        }
    }
}

/// Where kind `k` would stand in place of `old`: centred on the old cat's
/// tile, and only if it fits inside it.
fn replace_at(g: &Game, old: &Cat, k: Kind) -> Option<GridPos> {
    let (a, b) = (g.tile(old.kind), g.tile(k));
    (b <= a).then(|| GridPos::new(old.at.x + (a - b) / 2, old.at.y + (a - b) / 2))
}

fn new_cat(kind: Kind, at: GridPos, eff: Eff) -> Cat {
    Cat::fresh(u32::MAX, kind, at, eff, 0)
}

thread_local! {
    /// Measured popping power per (kind, tiers): (crowd, single), each
    /// per unit of track cover, from a short simulation like the lab's.
    static MEASURED: std::cell::RefCell<std::collections::HashMap<(usize, [u8; 3]), (f32, f32)>> = Default::default();
    static COVER: std::cell::RefCell<std::collections::HashMap<(i32, i32, usize, u32), f32>> = Default::default();
}

fn cover_cached(g: &Game, c: &Cat, r: f32) -> f32 {
    let key = (c.at.x, c.at.y, c.kind.i(), r.to_bits());
    COVER.with(|m| *m.borrow_mut().entry(key).or_insert_with(|| cover(g, c.centre(g.tile(c.kind)), r, c.kind)))
}

/// How many separate stretches of track pass within `r` of a point: 2 or
/// more means a U-bend (the track comes back past the same spot).
fn legs(g: &Game, c: (f32, f32), r: f32) -> u32 {
    let mut n = 0;
    let mut last: Option<usize> = None;
    for (i, p) in g.pts.iter().enumerate() {
        if (p.0 - c.0).hypot(p.1 - c.1) <= r {
            if last.map_or(true, |l| i > l + 3) {
                n += 1;
            }
            last = Some(i);
        }
    }
    n
}

/// How much of the track a cat covers, 0 to 1.
fn cover(g: &Game, c: (f32, f32), r: f32, k: Kind) -> f32 {
    if k == Kind::Sniper {
        return 1.0;
    }
    let n = g.pts.iter().filter(|p| (p.0 - c.0).hypot(p.1 - c.1) <= r).count() as f32;
    1.0 - (-n / 6.0).exp()
}

/// One cat at its best spot against a steady stream: hits dealt per second.
fn sim(kind: Kind, build: [u8; 3], stream: &str, count: u32, gap: f32) -> (f32, f32) {
    use crate::rounds::{parse_bloons, Group};
    let mut g = Game::default();
    g.money = 10_000_000;
    // best spot by cover at this build's range
    let e = g.data.eff(kind, build);
    let n = g.tile(kind);
    let h = n as f32 / 2.0;
    let r = if kind == Kind::Sniper { 999.0 } else { g.reach(kind, &e) };
    let mut best = (-1.0f32, GridPos::new(0, 0));
    for y in 0..g.map.height {
        for x in 0..g.map.width {
            let at = GridPos::new(x, y);
            if g.can_place(kind, at) {
                let c = cover(&g, (x as f32 + h, y as f32 + h), r, kind);
                if c > best.0 {
                    best = (c, at);
                }
            }
        }
    }
    let Some(id) = g.place(kind, best.1) else { return (0.0, 1.0) };
    for (p, &t) in build.iter().enumerate() {
        for _ in 0..t {
            if !g.upgrade(id, p as u8 + 1) {
                return (0.0, best.0.max(0.01));
            }
        }
    }
    g.rounds = vec![Round { number: 1, groups: vec![Group { items: parse_bloons(stream).unwrap(), count, gap_s: gap, turn_s: gap, delay_s: 0.0 }] }];
    g.lives = 1 << 40;
    g.play_round();
    (g.cats[0].dealt as f32 / (count as f32 * gap), best.0.max(0.01))
}

/// Measured (crowd, single) power per unit of cover for a kind and tiers.
fn measured(kind: Kind, build: [u8; 3]) -> (f32, f32) {
    if kind == Kind::Cafe {
        return (0.0, 0.0);
    }
    MEASURED.with(|m| {
        if let Some(v) = m.borrow().get(&(kind.i(), build)) {
            return *v;
        }
        let (crowd, cv) = sim(kind, build, "Yellow/Green/Blue/Indigo/Violet/Rainbow", 300, 0.1);
        let (single, cv2) = sim(kind, build, "Red Fish Blimp", 3, 12.0);
        let v = (crowd / cv, single / cv2);
        m.borrow_mut().insert((kind.i(), build), v);
        v
    })
}

/// Popping power of a cat as it stands: measured for its own tiers, scaled
/// by how much other cats (a Village) change its stats.
fn real_power(g: &Game, c: &Cat) -> (f32, f32) {
    let (mc, ms) = measured(c.kind, c.bought);
    let own = g.data.eff(c.kind, c.bought);
    let (hc, hs) = power(c.kind, &own);
    let (ac, as_) = power(c.kind, &c.eff);
    let rc = if hc > 0.0 { ac / hc } else { 1.0 };
    let rs = if hs > 0.0 { as_ / hs } else { 1.0 };
    (mc * rc, ms * rs)
}

/// Rough popping power: (layers per second on a crowd, on one big bloon).
pub fn power(k: Kind, e: &Eff) -> (f32, f32) {
    let d = e.damage as f32;
    let a = e.aps * if e.has(cats::PARTY) { 1.125 } else { 1.0 };
    let p = e.pierce.max(1) as f32;
    let n = e.projectiles.max(1) as f32;
    let one = a * (d + e.blimp as f32);
    let (crowd, single) = match k {
        Kind::Dart | Kind::Mage | Kind::Ninja => (a * n * p * d * 0.7, one),
        Kind::Tack if e.x.fire_ring => (a * p * d * 0.7, one),
        Kind::Tack => (a * n * p * d * 0.3, one),
        Kind::Cannon => (a * n * d * (p + 4.0 * e.blast) * 0.7, one),
        Kind::Sniper => (a * d * (1.0 + e.pierce as f32), one),
        Kind::Super => (a * n * p * d * 0.8, one),
        // Stall cats only pop once an upgrade gives them damage.
        Kind::Ice | Kind::Glue => (a * p * d * 0.5, one),
        Kind::Cafe => (0.0, 0.0),
    };
    (crowd, single)
}

/// Layers per second a round throws at you, by pool.
pub fn round_needs(r: &Round) -> [f32; POOLS] {
    let span = r.span().max(8.0);
    let mut n = [0.0f32; POOLS];
    for g in &r.groups {
        for i in 0..g.count {
            let it = g.items[i as usize % g.items.len()];
            for (k, d) in POOL.iter().enumerate() {
                if d.camo && !it.camo {
                    continue;
                }
                n[k] += count_in(it.tier, &|t| {
                    let gated = match d.forbid {
                        None => true,
                        Some(f) => bloons::immune(t, f),
                    };
                    match (gated, d.heavy) {
                        (false, _) => 0,
                        // a Black or White bloon blocks everything inside it
                        (true, false) if d.forbid.is_some() => bloons::layers(t),
                        (true, false) => 1,
                        (true, true) if t >= bloons::FISH => bloons::hits(t),
                        (true, true) => 0,
                    }
                }) as f32;
                // A Fortified shell takes 23 times the hits: a big one is a job for heavy hitters.
                if it.fortified && d.forbid.map_or(true, |f| !bloons::immune(it.tier, f)) {
                    let extra = (crate::rounds::FORTIFIED - 1) * bloons::hits(it.tier);
                    if !d.heavy || extra >= 200 {
                        // They come in one burst, not spread over the round: plan as if it lasted 8 s
                        // (Fish Blimps are slow enough for the usual average).
                        let burst = if bloons::is_fish(it.tier) { 1.0 } else { span / 8.0 };
                        n[k] += extra as f32 * burst;
                    }
                }
            }
        }
    }
    // Plan for more than the estimate: leaking is far worse than overbuying.
    let margin: f32 = std::env::var("BOT_MARGIN").ok().and_then(|v| v.parse().ok()).unwrap_or(1.5);
    for v in &mut n {
        *v = *v / span * margin;
    }
    n
}

fn count_in(t: usize, f: &dyn Fn(usize) -> u32) -> u32 {
    f(t) + bloons::children(t).iter().map(|&c| count_in(c, f)).sum::<u32>()
}

fn gated_weight() -> f32 {
    std::env::var("BOT_GATED").ok().and_then(|v| v.parse().ok()).unwrap_or(10.0)
}
