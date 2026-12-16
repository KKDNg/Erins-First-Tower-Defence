//! A playable game on the redesign's rules: place cats, upgrade them, and
//! play rounds. Attacks land at once (no flying darts), which is close
//! enough for balancing.

use crate::bloons::{self, Dmg};
use crate::cats::{self, can_buy, Data, Eff, Kind};
use crate::rounds::{self, Round};
use catpop_core::{maps::TRACK_1, GridPos, Map};

pub const DT: f32 = 1.0 / 30.0;
pub const START_MONEY: u64 = 1000;

/// Money for clearing a round: $200 after round 1, $2 less each round after.
pub fn round_bonus(round: u32) -> u64 {
    202u64.saturating_sub(2 * round as u64)
}
pub const START_LIVES: i64 = 2323;
const THAW_GUARD_S: f32 = 0.5;
const REGROW_S: f32 = 3.0;

#[derive(Debug, Clone)]
pub struct Bloon {
    pub t: usize,
    pub d: f32,
    pub hp: u32,
    pub camo: bool,
    pub regrow_to: Option<usize>,
    regrow_t: f32,
    /// Lowest tier it has been: layers above it grew back and pay nothing.
    lowest: usize,
    pub frozen: f32,
    guard: f32,
    glue: f32,
    glue_t: f32,
    perma_t: f32,
    stun: f32,
    zone: bool,
    alive: bool,
}

impl Bloon {
    fn new(t: usize, d: f32, camo: bool, regrow_to: Option<usize>) -> Bloon {
        Bloon {
            t, d, hp: bloons::hits(t), camo, regrow_to, regrow_t: 0.0, lowest: t,
            frozen: 0.0, guard: 0.0, glue: 0.0, glue_t: 0.0, perma_t: 0.0, stun: 0.0, zone: false, alive: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Cat {
    pub id: u32,
    pub kind: Kind,
    pub at: GridPos,
    pub bought: [u8; 3],
    /// Money spent on it (selling gives it all back).
    pub spent: u32,
    /// Money its pops have earned (for the balance report).
    pub earned: u64,
    /// Hits it has landed, shell hits included (for the value lab).
    pub dealt: u64,
    pub eff: Eff,
    cd: f32,
    timer: f32,
    burst: u32,
    count: u32,
}

impl Cat {
    pub fn fresh(id: u32, kind: Kind, at: GridPos, eff: Eff, spent: u32) -> Cat {
        Cat { id, kind, at, bought: [0; 3], spent, earned: 0, dealt: 0, eff, cd: 0.0, timer: 0.0, burst: 0, count: 0 }
    }

    pub fn centre(&self, tile: i32) -> (f32, f32) {
        let h = tile as f32 / 2.0;
        (self.at.x as f32 + h, self.at.y as f32 + h)
    }
}

#[derive(Debug, Clone, Default)]
pub struct RoundResult {
    pub lives_lost: u32,
    pub seconds: f32,
    pub cash: u64,
}

#[derive(Clone)]
pub struct Game {
    pub data: Data,
    pub map: Map,
    pub pts: Vec<(f32, f32)>,
    pub len: f32,
    pub rounds: Vec<Round>,
    /// Rounds played so far; the next one is `rounds[round]`.
    pub round: usize,
    pub money: u64,
    pub lives: i64,
    pub cats: Vec<Cat>,
    pub bloons: Vec<Bloon>,
    born: Vec<Bloon>,
    next_id: u32,
    clock: f32,
    /// Which cat's pops are being paid right now, and its money multiplier.
    payer: (usize, f32, u64),
    /// Fractions of a dollar from money multipliers, paid out as they add up.
    frac: f32,
}

impl Default for Game {
    fn default() -> Self {
        Game::new(Data::load(), rounds::load())
    }
}

impl Game {
    pub fn new(data: Data, rounds: Vec<Round>) -> Game {
        let map = Map::from_ascii(TRACK_1).expect("track 1");
        let pts: Vec<(f32, f32)> = map.route.iter().map(|p| (p.x as f32 + 0.5, p.y as f32 + 0.5)).collect();
        let len = pts.len() as f32;
        Game {
            data, map, pts, len, rounds, round: 0, money: std::env::var("START").ok().and_then(|v| v.parse().ok()).unwrap_or(START_MONEY), lives: START_LIVES,
            cats: vec![], bloons: vec![], born: vec![], next_id: 1, clock: 0.0, payer: (0, 1.0, 0), frac: 0.0,
        }
    }

    pub fn is_over(&self) -> bool {
        self.lives <= 0
    }
    pub fn won(&self) -> bool {
        self.lives > 0 && self.round >= self.rounds.len()
    }

    pub fn tile(&self, k: Kind) -> i32 {
        self.data.base(k).tile
    }

    /// Where on the track `d` cells from the entrance is.
    pub fn pos(&self, d: f32) -> (f32, f32) {
        let s = (d - 0.5).clamp(0.0, self.len - 1.0);
        let i = (s as usize).min(self.pts.len() - 2);
        let f = s - i as f32;
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
    }

    /// How far a cat reaches from its centre.
    pub fn reach(&self, k: Kind, e: &Eff) -> f32 {
        self.tile(k) as f32 / 2.0 + e.range
    }

    // ---- Building -------------------------------------------------------

    pub fn can_place(&self, k: Kind, at: GridPos) -> bool {
        let n = self.tile(k);
        let cells_ok = (0..n).all(|dy| (0..n).all(|dx| self.map.is_buildable(GridPos::new(at.x + dx, at.y + dy))));
        cells_ok
            && self.cats.iter().all(|c| {
                let m = self.tile(c.kind);
                !(c.at.x < at.x + n && at.x < c.at.x + m && c.at.y < at.y + n && at.y < c.at.y + m)
            })
    }

    /// Cat Café: the best Village discount reaching a tile.
    pub fn discount(&self, k: Kind, at: GridPos) -> f32 {
        let n = self.tile(k) as f32;
        self.cats
            .iter()
            .filter(|v| v.kind == Kind::Village && v.eff.discount > 0.0)
            .filter(|v| touches(v.centre(self.tile(Kind::Village)), self.reach(Kind::Village, &v.eff), at, n))
            .map(|v| v.eff.discount)
            .fold(0.0, f32::max)
    }

    pub fn place_cost(&self, k: Kind, at: GridPos) -> u32 {
        (self.data.base(k).cost as f32 * (1.0 - self.discount(k, at))).round() as u32
    }

    pub fn place(&mut self, k: Kind, at: GridPos) -> Option<u32> {
        let cost = self.place_cost(k, at);
        if self.money < cost as u64 || !self.can_place(k, at) {
            return None;
        }
        self.money -= cost as u64;
        let id = self.next_id;
        self.next_id += 1;
        let eff = self.data.eff(k, [0; 3]);
        self.cats.push(Cat::fresh(id, k, at, eff, cost));
        self.refresh();
        Some(id)
    }

    pub fn upgrade_cost(&self, id: u32, path: u8) -> Option<u32> {
        let c = self.cats.iter().find(|c| c.id == id)?;
        if !can_buy(c.bought, path) {
            return None;
        }
        let full = self.data.up(c.kind, path, c.bought[path as usize - 1] + 1)?.cost;
        Some((full as f32 * (1.0 - self.discount(c.kind, c.at))).round() as u32)
    }

    pub fn upgrade(&mut self, id: u32, path: u8) -> bool {
        let Some(cost) = self.upgrade_cost(id, path) else { return false };
        if self.money < cost as u64 {
            return false;
        }
        self.money -= cost as u64;
        let c = self.cats.iter_mut().find(|c| c.id == id).unwrap();
        c.bought[path as usize - 1] += 1;
        c.spent += cost;
        self.refresh();
        true
    }

    pub fn sell(&mut self, id: u32) -> bool {
        let Some(i) = self.cats.iter().position(|c| c.id == id) else { return false };
        self.money += self.cats[i].spent as u64;
        self.cats.remove(i);
        self.refresh();
        true
    }

    /// Recompute every cat's stats, with the best Village help in range.
    pub fn refresh(&mut self) {
        refresh_cats(&self.data, &mut self.cats);
    }

    // ---- Playing --------------------------------------------------------

    /// Play the next round to the end. Returns what happened.
    pub fn play_round(&mut self) -> RoundResult {
        let Some(r) = self.rounds.get(self.round).cloned() else { return RoundResult::default() };
        let mut spawns: Vec<(f32, rounds::Item)> = vec![];
        let mut t = 0.0;
        for g in &r.groups {
            t += g.delay_s;
            for i in 0..g.count {
                let it = g.items[i as usize % g.items.len()];
                spawns.push((t + i as f32 * g.gap_s, it));
            }
            t += g.count.saturating_sub(1) as f32 * g.gap_s;
        }
        spawns.sort_by(|a, b| b.0.total_cmp(&a.0));
        let (lives0, money0) = (self.lives, self.money);
        self.bloons.clear();
        self.clock = 0.0;
        for c in &mut self.cats {
            c.cd = 0.0;
            c.burst = 0;
        }
        let mut time = 0.0;
        while (!spawns.is_empty() || !self.bloons.is_empty()) && time < 1200.0 && self.lives > 0 {
            while spawns.last().is_some_and(|s| s.0 <= time) {
                let it = spawns.pop().unwrap().1;
                self.bloons.push(Bloon::new(it.tier, 0.0, it.camo, it.regrow.then_some(it.tier)));
            }
            self.tick();
            time += DT;
        }
        let lost = (lives0 - self.lives.max(0)) as u32;
        let cash = self.money - money0;
        self.round += 1;
        if self.lives > 0 {
            self.money += round_bonus(r.number);
            // Tip Jar: each Village pays after every round
            self.money += self.cats.iter().filter(|c| c.kind == Kind::Village).map(|c| c.eff.round_pay as u64).sum::<u64>();
        }
        RoundResult { lives_lost: lost, seconds: time, cash }
    }

    fn tick(&mut self) {
        self.clock += DT;
        // Move, thaw and regrow.
        for b in &mut self.bloons {
            if b.frozen > 0.0 {
                b.frozen -= DT;
                if b.frozen <= 0.0 {
                    b.guard = THAW_GUARD_S;
                }
                continue;
            }
            b.guard = (b.guard - DT).max(0.0);
            if b.stun > 0.0 {
                b.stun -= DT;
                continue;
            }
            let mut v = bloons::speed(b.t);
            if b.glue_t > 0.0 {
                b.glue_t -= DT;
                v *= 1.0 - b.glue;
            }
            if b.perma_t > 0.0 {
                b.perma_t -= DT;
                v *= 0.5;
            }
            if b.zone {
                v *= 0.5;
            }
            b.d += v * DT;
            if let Some(top) = b.regrow_to {
                b.regrow_t += DT;
                if b.regrow_t >= REGROW_S && b.t < top {
                    b.regrow_t = 0.0;
                    if let Some(up) = bloons::grows_into(b.t) {
                        b.t = up;
                        b.hp = bloons::hits(up);
                    }
                }
            }
        }
        let len = self.len;
        let mut lost = 0i64;
        self.bloons.retain(|b| {
            if b.d >= len {
                lost += bloons::lives(b.t) as i64;
                false
            } else {
                true
            }
        });
        self.lives -= lost;
        for b in &mut self.bloons {
            b.zone = false;
        }
        // Cats act, furthest-along bloon first.
        let pos: Vec<(f32, f32)> = self.bloons.iter().map(|b| self.pos(b.d)).collect();
        for ci in 0..self.cats.len() {
            self.act(ci, &pos);
        }
        self.bloons.retain(|b| b.alive);
        self.bloons.append(&mut self.born);
    }

    fn can_affect(&self, e: &Eff, b: &Bloon) -> bool {
        if !b.alive || (b.camo && !e.camo) {
            return false;
        }
        if e.dmg == Dmg::Stall {
            return !bloons::immune(b.t, Dmg::Stall) || e.has(cats::STICKY_BIG);
        }
        !bloons::immune(b.t, e.dmg) && (b.frozen <= 0.0 || matches!(e.dmg, Dmg::Magical | Dmg::Purrfect))
    }

    /// Bloons this cat could hit within `r` of `c`, furthest along first.
    fn targets(&self, e: &Eff, pos: &[(f32, f32)], c: (f32, f32), r: f32) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.bloons.len())
            .filter(|&i| {
                let p = pos[i];
                (p.0 - c.0).powi(2) + (p.1 - c.1).powi(2) <= r * r && self.can_affect(e, &self.bloons[i])
            })
            .collect();
        v.sort_by(|&a, &b| self.bloons[b].d.total_cmp(&self.bloons[a].d));
        v
    }

    /// Up to `n` hittable bloons nearest `p` within `r`, nearest first.
    fn near(&self, e: &Eff, pos: &[(f32, f32)], p: (f32, f32), r: f32, n: usize, skip: &[usize]) -> Vec<usize> {
        let mut v: Vec<(f32, usize)> = (0..self.bloons.len())
            .filter(|i| !skip.contains(i) && self.can_affect(e, &self.bloons[*i]))
            .map(|i| ((pos[i].0 - p.0).powi(2) + (pos[i].1 - p.1).powi(2), i))
            .filter(|(d2, _)| *d2 <= r * r)
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().take(n).map(|x| x.1).collect()
    }

    fn act(&mut self, ci: usize, pos: &[(f32, f32)]) {
        let k = self.cats[ci].kind;
        if k == Kind::Village {
            return;
        }
        let e = self.cats[ci].eff.clone();
        let c = self.cats[ci].centre(self.tile(k));
        let mut reach = if k == Kind::Sniper { 999.0 } else { self.reach(k, &e) };
        if e.has(cats::SEEKING) {
            reach *= 1.5;
        }
        self.payer = (ci, e.money, e.sp);

        // Always-on zones: Snow Globe and Glue Puddle.
        if e.has(cats::SNOW_GLOBE) || e.has(cats::GLUE_PUDDLE) {
            for i in self.targets(&e, pos, c, reach) {
                let b = &mut self.bloons[i];
                if e.has(cats::SNOW_GLOBE) {
                    b.zone = true;
                }
                if e.has(cats::GLUE_PUDDLE) {
                    b.glue = b.glue.max(e.slow);
                    b.glue_t = b.glue_t.max(5.0);
                }
            }
        }
        // Hairball: every 2.5 s it rolls along the track near the cat.
        if e.has(cats::HAIRBALL) {
            self.cats[ci].timer += DT;
            if self.cats[ci].timer >= 2.5 {
                let ts = self.targets(&e, pos, c, reach + 2.0);
                if !ts.is_empty() {
                    self.cats[ci].timer = 0.0;
                    for i in ts.into_iter().take(20) {
                        self.hit(i, e.damage, e.dmg);
                    }
                }
            }
        }

        let mut aps = e.aps;
        if e.has(cats::PARTY) && self.clock % 20.0 < 5.0 {
            aps *= 2.0;
        }
        if e.has(cats::CLONE) {
            aps *= 2.0;
        }
        let cat = &mut self.cats[ci];
        cat.cd -= DT;
        if cat.cd > 0.0 || aps <= 0.0 {
            return;
        }
        let ts = self.targets(&e, pos, c, reach);
        if ts.is_empty() {
            self.cats[ci].cd = 0.0;
            return;
        }
        if e.has(cats::SCAREDY) {
            let close = self.tile(k) as f32 / 2.0 + 1.0;
            if ts.iter().any(|&i| (pos[i].0 - c.0).hypot(pos[i].1 - c.1) <= close) {
                aps *= 3.0;
            }
        }
        let cat = &mut self.cats[ci];
        if cat.burst > 0 {
            cat.burst -= 1;
            cat.cd += 0.25;
        } else {
            cat.cd += 1.0 / aps;
            if e.has(cats::SNEEZE_FIT) {
                cat.burst = 2;
            }
        }
        cat.count += 1;
        let count = cat.count;
        let first = ts[0];

        match k {
            Kind::Dart => {
                let volleys = if e.has(cats::TRIPLE) { 3 } else { 1 };
                for v in 0..volleys.min(ts.len()) {
                    self.volley(&e, pos, ts[v], e.pierce as usize, 1.0);
                }
            }
            Kind::Tack => {
                // Eight spikes: each flies one way and pops `pierce` bloons.
                let mut by_dir: [Vec<(f32, usize)>; 8] = Default::default();
                for &i in &ts {
                    let a = (pos[i].1 - c.1).atan2(pos[i].0 - c.0);
                    let o = (((a / std::f32::consts::TAU) * 8.0).round() as i32).rem_euclid(8) as usize;
                    by_dir[o].push(((pos[i].0 - c.0).hypot(pos[i].1 - c.1), i));
                }
                for dir in &mut by_dir {
                    dir.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for &(_, i) in dir.iter().take(e.pierce as usize) {
                        self.hit(i, e.damage, e.dmg);
                    }
                }
            }
            Kind::Ice => {
                let all: Vec<usize> = if e.has(cats::BLIZZARD) { self.targets(&e, pos, c, 999.0) } else { vec![] };
                let n = if e.has(cats::SNOW_GLOBE) { usize::MAX } else { e.pierce as usize };
                for i in ts.into_iter().take(n) {
                    self.freeze(i, e.freeze_s, e.has(cats::PERMAFROST));
                }
                for i in all {
                    self.freeze(i, 0.5, e.has(cats::PERMAFROST));
                }
            }
            Kind::Glue => {
                let n = e.pierce as usize;
                let fresh: Vec<usize> = ts
                    .iter()
                    .copied()
                    .filter(|&i| self.bloons[i].glue_t <= 1.0 || self.bloons[i].glue < e.slow)
                    .take(n)
                    .collect();
                for i in fresh {
                    let b = &mut self.bloons[i];
                    b.glue = b.glue.max(e.slow);
                    b.glue_t = e.freeze_s;
                }
                if e.has(cats::PUDDLE) {
                    // the puddle glues whatever crosses it near the target
                    for i in self.near(&e, pos, pos[first], 1.0, 50, &[]) {
                        let b = &mut self.bloons[i];
                        b.glue = b.glue.max(e.slow);
                        b.glue_t = b.glue_t.max(e.freeze_s * 0.5);
                    }
                }
            }
            Kind::Cannon => {
                let bombs = if e.has(cats::DOUBLE_BARREL) { 2 } else { 1 };
                for v in 0..bombs.min(ts.len()) {
                    let p = pos[ts[v]];
                    for i in self.near(&e, pos, p, e.blast, 20, &[]) {
                        self.hit(i, e.damage, e.dmg);
                    }
                }
            }
            Kind::Wizard => {
                let (n, spread) = if e.has(cats::BRAT_TAMER) { (e.pierce + 4, 1.5) } else { (e.pierce, 1.0) };
                self.volley(&e, pos, first, n as usize, spread);
                if e.has(cats::FIREBALL) {
                    for i in self.near(&e, pos, pos[first], 1.0, 10, &[]) {
                        self.hit(i, e.damage, e.dmg);
                    }
                }
            }
            Kind::Sniper => {
                self.hit(first, e.damage, e.dmg);
                let mut done = vec![first];
                let mut at = pos[first];
                for _ in 0..e.bounces {
                    let Some(&j) = self.near(&e, pos, at, 2.0, 1, &done).first() else { break };
                    self.hit(j, e.damage, e.dmg);
                    done.push(j);
                    at = pos[j];
                }
                if e.has(cats::CRUMB) {
                    for i in self.near(&e, pos, pos[first], 1.0, 3, &done) {
                        self.hit(i, e.damage, e.dmg);
                    }
                }
            }
            Kind::Ninja => {
                self.volley(&e, pos, first, e.pierce as usize, 1.0);
                if e.has(cats::FLASH) && count % 3 == 0 {
                    for i in self.near(&e, pos, pos[first], 1.5, 50, &[]) {
                        if !bloons::immune(self.bloons[i].t, Dmg::Stall) {
                            self.bloons[i].stun = self.bloons[i].stun.max(1.0);
                        }
                    }
                }
            }
            Kind::Super => {
                if e.has(cats::SUN) {
                    // A beam from the cat through the target to the edge of its range.
                    let p = pos[first];
                    let l = (p.0 - c.0).hypot(p.1 - c.1).max(1e-3);
                    let dir = ((p.0 - c.0) / l, (p.1 - c.1) / l);
                    for i in ts {
                        let (x, y) = (pos[i].0 - c.0, pos[i].1 - c.1);
                        let along = x * dir.0 + y * dir.1;
                        if along >= 0.0 && (x * dir.1 - y * dir.0).abs() <= 0.6 {
                            self.hit(i, e.damage, e.dmg);
                        }
                    }
                } else {
                    self.volley(&e, pos, first, e.pierce as usize, 0.6);
                }
                if e.has(cats::ROBO) {
                    let ts2 = self.targets(&e, pos, c, reach);
                    if let Some(&j) = ts2.iter().find(|&&j| j != first) {
                        self.volley(&e, pos, j, e.pierce as usize, 0.6);
                    }
                }
            }
            Kind::Village => {}
        }
    }

    /// Hit `first`, then the bloons nearest it, `n` bloons in all.
    fn volley(&mut self, e: &Eff, pos: &[(f32, f32)], first: usize, n: usize, spread: f32) {
        self.hit(first, e.damage, e.dmg);
        if n > 1 {
            for i in self.near(e, pos, pos[first], spread, n - 1, &[first]) {
                self.hit(i, e.damage, e.dmg);
            }
        }
    }

    fn freeze(&mut self, i: usize, s: f32, perma: bool) {
        let b = &mut self.bloons[i];
        if b.guard > 0.0 || bloons::immune(b.t, Dmg::Stall) {
            return;
        }
        b.frozen = b.frozen.max(s);
        if perma {
            b.perma_t = 3.0 + s;
        }
    }

    /// Pop up to `layers` layers off bloon `i` with damage of type `ty`.
    fn hit(&mut self, i: usize, layers: u32, ty: Dmg) {
        let (ci, mult, sp) = self.payer;
        let mut left = layers;
        {
            let b = &mut self.bloons[i];
            if sp & cats::CLIPPERS != 0 {
                b.regrow_to = None;
            }
            if sp & cats::CRIPPLE != 0 && bloons::is_fish(b.t) {
                left += 2;
                b.glue = b.glue.max(0.5);
                b.glue_t = b.glue_t.max(2.0);
            }
        }
        while left > 0 {
            let b = &mut self.bloons[i];
            if !b.alive || bloons::immune(b.t, ty) {
                return;
            }
            if b.hp > 1 {
                let take = left.min(b.hp - 1);
                b.hp -= take;
                left -= take;
                self.cats[ci].dealt += take as u64;
                // Every layer is $1, shell hits included.
                self.frac += mult * take as f32;
                let whole = self.frac.floor();
                self.frac -= whole;
                self.money += whole as u64;
                self.cats[ci].earned += whole as u64;
                continue;
            }
            left -= 1;
            self.cats[ci].dealt += 1;
            b.regrow_t = 0.0;
            if b.t <= b.lowest {
                self.frac += mult;
                let whole = self.frac.floor();
                self.frac -= whole;
                self.money += whole as u64;
                self.cats[ci].earned += whole as u64;
            }
            let kids = bloons::children(b.t);
            if kids.is_empty() {
                b.alive = false;
                return;
            }
            for (n, &k) in kids.iter().enumerate().skip(1) {
                let mut nb = Bloon::new(k, (b.d - 0.2 * n as f32).max(0.0), b.camo, b.regrow_to);
                nb.frozen = b.frozen;
                self.born.push(nb);
            }
            b.t = kids[0];
            b.hp = bloons::hits(b.t);
            b.lowest = b.lowest.min(b.t);
        }
    }
}

/// Does a circle reach any part of a cat's square tile?
pub fn touches(c: (f32, f32), r: f32, at: GridPos, n: f32) -> bool {
    let x = c.0.clamp(at.x as f32, at.x as f32 + n);
    let y = c.1.clamp(at.y as f32, at.y as f32 + n);
    (x - c.0).hypot(y - c.1) <= r
}

/// Recompute every cat's stats, with the best Village help in range.
/// Two Villages don't stack: each kind of help comes from the best one.
pub fn refresh_cats(data: &Data, cats: &mut [Cat]) {
    let villages: Vec<((f32, f32), f32, Eff)> = cats
        .iter()
        .filter(|c| c.kind == Kind::Village)
        .map(|c| {
            let e = data.eff(Kind::Village, c.bought);
            (c.centre(data.base(Kind::Village).tile), data.base(Kind::Village).tile as f32 / 2.0 + e.range, e)
        })
        .collect();
    for i in 0..cats.len() {
        let (k, bought) = (cats[i].kind, cats[i].bought);
        let mut e = data.eff(k, bought);
        if k != Kind::Village {
            let (at, n) = (cats[i].at, data.base(k).tile as f32);
            // The base Village gives +1.0 range. Path 1 adds damage, pierce,
            // then speed; path 3 camo, stops regrowth, then Purr-fect.
            // Each kind of help comes from the best Village in range.
            let (mut dmg, mut pierce, mut spd, mut rng, mut money) = (0u32, 0u32, 0.0f32, 0.0f32, 1.0f32);
            let (mut camo, mut clip, mut purr) = (false, false, false);
            for (vc, vr, v) in &villages {
                if !touches(*vc, *vr, at, n) {
                    continue;
                }
                rng = rng.max(1.0);
                dmg = dmg.max(v.give_damage);
                pierce = pierce.max(v.give_pierce);
                spd = spd.max(v.give_speed);
                money = money.max(v.money);
                camo |= v.camo;
                clip |= v.has(cats::CLIPPERS);
                purr |= v.has(cats::PURR_TRAINING);
            }
            if e.damage > 0 {
                e.damage += dmg;
            }
            if e.dmg != Dmg::Stall {
                e.pierce += pierce;
            }
            if e.aps > 0.0 {
                e.aps += spd;
            }
            e.range += rng;
            e.money = money;
            e.camo |= camo;
            if clip {
                e.sp |= cats::CLIPPERS;
            }
            if purr && matches!(e.dmg, Dmg::Physical | Dmg::Magical) {
                e.dmg = Dmg::Purrfect;
            }
        }
        cats[i].eff = e;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(g: &Game, k: Kind) -> GridPos {
        // the free tile with the most track in reach
        let e = g.data.eff(k, [0; 3]);
        let r = g.reach(k, &e);
        let mut best = (0, GridPos::new(0, 0));
        for y in 0..g.map.height {
            for x in 0..g.map.width {
                let at = GridPos::new(x, y);
                if !g.can_place(k, at) {
                    continue;
                }
                let h = g.tile(k) as f32 / 2.0;
                let c = (x as f32 + h, y as f32 + h);
                let n = g.pts.iter().filter(|p| (p.0 - c.0).hypot(p.1 - c.1) <= r).count();
                if n > best.0 {
                    best = (n, at);
                }
            }
        }
        best.1
    }

    #[test]
    fn darts_pop_round_one() {
        let mut g = Game::default();
        let at = spot(&g, Kind::Dart);
        g.place(Kind::Dart, at).unwrap();
        g.place(Kind::Dart, spot(&g, Kind::Dart)).unwrap();
        let r = g.play_round();
        assert_eq!(r.lives_lost, 0, "{r:?}");
        assert_eq!(r.cash, 20); // round 1: 20 Reds, like BTD5
    }

    #[test]
    fn camo_needs_a_spotter() {
        let mut g = Game::default();
        g.rounds = vec![Round {
            number: 1,
            groups: vec![rounds::Group { items: rounds::parse_bloons("Camo Red").unwrap(), count: 5, gap_s: 1.0, delay_s: 0.0 }],
        }];
        g.money = 10_000;
        g.place(Kind::Dart, spot(&g, Kind::Dart)).unwrap();
        assert_eq!(g.clone().play_round().lives_lost, 5);
        g.place(Kind::Ninja, spot(&g, Kind::Ninja)).unwrap();
        assert_eq!(g.play_round().lives_lost, 0);
    }

    #[test]
    fn white_shrugs_off_darts() {
        let mut g = Game::default();
        g.rounds = vec![Round {
            number: 1,
            groups: vec![rounds::Group { items: rounds::parse_bloons("White").unwrap(), count: 3, gap_s: 1.0, delay_s: 0.0 }],
        }];
        g.money = 10_000;
        for _ in 0..3 {
            g.place(Kind::Dart, spot(&g, Kind::Dart)).unwrap();
        }
        assert_eq!(g.play_round().lives_lost, 3 * 15);
    }
}
