//! A playable game on the redesign's rules: place cats, upgrade them, and
//! play rounds. Attacks land at once (no flying darts), which is close
//! enough for balancing.

use crate::bloons::{self, Dmg};
use crate::cats::{self, can_buy, Data, Eff, Kind};
use crate::rounds::{self, Round};
use catpop_core::{GridPos, Map};

/// The track from the sheet's Map tab.
pub const TRACK: &str = include_str!("../../../data/v2/map.txt");

pub const DT: f32 = 1.0 / 30.0;
pub const START_MONEY: u64 = 2323;

/// Money for clearing a round (Round Bonus column of the Rounds tab):
/// $100 after round 1, $1 less each round after.
pub fn round_bonus(round: u32) -> u64 {
    101u64.saturating_sub(round as u64)
}
pub const START_LIVES: i64 = 2323;
const THAW_GUARD_S: f32 = 0.5;
const REGROW_S: f32 = 2.3;
/// Lightning bloons move this many times faster.
const LIGHTNING: f32 = 2.3;

#[derive(Debug, Clone)]
pub struct Bloon {
    pub t: usize,
    pub d: f32,
    pub hp: u32,
    pub camo: bool,
    pub regrow_to: Option<usize>,
    pub lightning: bool,
    /// Its own shell is 23 times tougher; what pops out of it is normal.
    pub fortified: bool,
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
            lightning: false, fortified: false,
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
    /// Index into TARGETS.
    pub target: u8,
    cd: f32,
    timer: f32,
    burst: u32,
    count: u32,
}

impl Cat {
    pub fn fresh(id: u32, kind: Kind, at: GridPos, eff: Eff, spent: u32) -> Cat {
        Cat { id, kind, at, bought: [0; 3], spent, earned: 0, dealt: 0, eff, target: 0, cd: 0.0, timer: 0.0, burst: 0, count: 0 }
    }

    pub fn centre(&self, tile: i32) -> (f32, f32) {
        let h = tile as f32 / 2.0;
        (self.at.x as f32 + h, self.at.y as f32 + h)
    }
}

/// Something for the screen to draw: an attack, a pop, a blast.
#[derive(Debug, Clone, Copy)]
pub struct Fx {
    pub kind: u8,
    /// The cat kind (for SHOT) or bloon tier (for POP).
    pub who: u8,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}
pub const FX_SHOT: u8 = 0;
pub const FX_POP: u8 = 1;
/// Cannon blast at (x0, y0), radius x1.
pub const FX_BLAST: u8 = 2;
/// Ice sneeze around (x0, y0), radius x1.
pub const FX_FREEZE: u8 = 3;
pub const FX_GLUE: u8 = 4;
/// Plasma beam from (x0, y0) to (x1, y1).
pub const FX_BEAM: u8 = 5;

/// Targeting: which bloon in range a cat aims at.
pub const TARGETS: [&str; 4] = ["First", "Last", "Close", "Strong"];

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
    /// The round being played: bloons still to come, as (time, bloon), latest first.
    spawns: Vec<(f32, rounds::Item)>,
    time: f32,
    live: bool,
    start: (i64, u64),
    /// How the last finished round went.
    pub last: Option<RoundResult>,
    /// Whether to record `fx` (the screen wants them; the bot doesn't).
    pub record: bool,
    pub fx: Vec<Fx>,
}

impl Default for Game {
    fn default() -> Self {
        Game::new(Data::load(), rounds::load())
    }
}

impl Game {
    pub fn new(data: Data, rounds: Vec<Round>) -> Game {
        let map = Map::from_ascii(TRACK).expect("track");
        let pts: Vec<(f32, f32)> = map.route.iter().map(|p| (p.x as f32 + 0.5, p.y as f32 + 0.5)).collect();
        let len = pts.len() as f32;
        Game {
            data, map, pts, len, rounds, round: 0, money: std::env::var("START").ok().and_then(|v| v.parse().ok()).unwrap_or(START_MONEY), lives: START_LIVES,
            cats: vec![], bloons: vec![], born: vec![], next_id: 1, clock: 0.0, payer: (0, 1.0, 0), frac: 0.0,
            spawns: vec![], time: 0.0, live: false, start: (0, 0), last: None, record: false, fx: vec![],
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
        if !self.start_round() {
            return RoundResult::default();
        }
        while self.live {
            self.step();
        }
        self.last.clone().unwrap_or_default()
    }

    /// Whether a round is being played.
    pub fn in_round(&self) -> bool {
        self.live
    }

    /// Start the next round. False if one is already going, or none are left.
    pub fn start_round(&mut self) -> bool {
        if self.live || self.lives <= 0 {
            return false;
        }
        let Some(r) = self.rounds.get(self.round).cloned() else { return false };
        let mut spawns: Vec<(f32, rounds::Item)> = vec![];
        let mut t = 0.0;
        for g in &r.groups {
            t += g.delay_s;
            for i in 0..g.count {
                let it = g.items[i as usize % g.items.len()];
                spawns.push((t + g.offset(i), it));
            }
            t += g.offset(g.count.saturating_sub(1));
        }
        spawns.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.spawns = spawns;
        self.start = (self.lives, self.money);
        self.bloons.clear();
        self.clock = 0.0;
        self.time = 0.0;
        for c in &mut self.cats {
            c.cd = 0.0;
            c.burst = 0;
        }
        self.live = true;
        true
    }

    /// Play one step (DT seconds) of the round.
    pub fn step(&mut self) {
        if !self.live {
            return;
        }
        while self.spawns.last().is_some_and(|s| s.0 <= self.time) {
            let it = self.spawns.pop().unwrap().1;
            let mut b = Bloon::new(it.tier, 0.0, it.camo, it.regrow.then_some(it.tier));
            b.lightning = it.lightning;
            b.fortified = it.fortified;
            b.hp = it.hits();
            self.bloons.push(b);
        }
        self.tick();
        self.time += DT;
        if (self.spawns.is_empty() && self.bloons.is_empty()) || self.time >= 1200.0 || self.lives <= 0 {
            self.finish_round();
        }
    }

    fn finish_round(&mut self) {
        let number = self.rounds[self.round].number;
        let lost = (self.start.0 - self.lives.max(0)) as u32;
        let cash = self.money - self.start.1;
        self.live = false;
        self.spawns.clear();
        self.bloons.clear();
        self.round += 1;
        if self.lives > 0 {
            self.money += round_bonus(number);
            // Tip Jar: each Village pays after every round
            self.money += self.cats.iter().filter(|c| c.kind == Kind::Village).map(|c| c.eff.round_pay as u64).sum::<u64>();
        }
        self.last = Some(RoundResult { lives_lost: lost, seconds: self.time, cash });
    }

    /// The game between rounds as text, to save and resume later.
    pub fn save_text(&self) -> String {
        let cats: Vec<String> = self
            .cats
            .iter()
            .map(|c| format!("{}:{}:{}:{}:{}:{}:{}:{}", c.kind.i(), c.at.x, c.at.y, c.bought[0], c.bought[1], c.bought[2], c.target, c.spent))
            .collect();
        format!("EFTD2|{}|{}|{}|{}", self.round, self.money, self.lives, cats.join(";"))
    }

    /// Resume from `save_text`.
    pub fn from_save(text: &str) -> Option<Game> {
        let f: Vec<&str> = text.trim().split('|').collect();
        if f.len() != 5 || f[0] != "EFTD2" {
            return None;
        }
        let mut g = Game::default();
        g.round = f[1].parse().ok()?;
        g.money = f[2].parse().ok()?;
        g.lives = f[3].parse().ok()?;
        for c in f[4].split(';').filter(|c| !c.is_empty()) {
            let v: Vec<i64> = c.split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
            if v.len() != 8 {
                return None;
            }
            let kind = *Kind::ALL.get(v[0] as usize)?;
            let bought = [v[3] as u8, v[4] as u8, v[5] as u8];
            let id = g.next_id;
            g.next_id += 1;
            let mut cat = Cat::fresh(id, kind, GridPos::new(v[1] as i32, v[2] as i32), g.data.eff(kind, bought), v[7] as u32);
            cat.bought = bought;
            cat.target = (v[6] as u8).min(3);
            g.cats.push(cat);
        }
        g.refresh();
        (g.round <= g.rounds.len()).then_some(g)
    }

    /// The bloons on the track: (tier, x, y, camo, regrow, frozen, glued, shell left 0-1,
    /// lightning, fortified).
    pub fn bloon_view(&self) -> impl Iterator<Item = (usize, f32, f32, bool, bool, bool, bool, f32, bool, bool)> + '_ {
        self.bloons.iter().map(|b| {
            let (x, y) = self.pos(b.d);
            let full = bloons::hits(b.t).max(1) as f32 * if b.fortified { rounds::FORTIFIED as f32 } else { 1.0 };
            (b.t, x, y, b.camo, b.regrow_to.is_some(), b.frozen > 0.0, b.glue_t > 0.0, b.hp as f32 / full, b.lightning, b.fortified)
        })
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
            if b.lightning {
                v *= LIGHTNING;
            }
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
                if b.fortified {
                    lost += (rounds::FORTIFIED - 1) as i64 * bloons::hits(b.t) as i64;
                }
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
        let mut ts = ts;
        match self.cats[ci].target {
            1 => ts.reverse(),
            2 => ts.sort_by(|&a, &b| {
                let da = (pos[a].0 - c.0).hypot(pos[a].1 - c.1);
                let db = (pos[b].0 - c.0).hypot(pos[b].1 - c.1);
                da.total_cmp(&db)
            }),
            3 => ts.sort_by(|&a, &b| self.bloons[b].t.cmp(&self.bloons[a].t).then(self.bloons[b].d.total_cmp(&self.bloons[a].d))),
            _ => {}
        }
        let first = ts[0];
        if self.record {
            let p = pos[first];
            let kind = match k {
                Kind::Ice => FX_FREEZE,
                Kind::Glue => FX_GLUE,
                Kind::Super if e.has(cats::SUN) => FX_BEAM,
                _ => FX_SHOT,
            };
            let (x1, y1) = if kind == FX_FREEZE { (reach, 0.0) } else if kind == FX_BEAM {
                let l = (p.0 - c.0).hypot(p.1 - c.1).max(1e-3);
                (c.0 + (p.0 - c.0) / l * reach, c.1 + (p.1 - c.1) / l * reach)
            } else { p };
            self.fx.push(Fx { kind, who: k.i() as u8, x0: c.0, y0: c.1, x1, y1 });
        }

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
                    if self.record {
                        self.fx.push(Fx { kind: FX_BLAST, who: k.i() as u8, x0: p.0, y0: p.1, x1: e.blast, y1: 0.0 });
                    }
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
                // $1 a layer (a Rainbow has six). A Fish Blimp's shell pays
                // only when it pops, and a fortified shell pays no extra
                // (both are settled at the pop).
                if !bloons::is_fish(b.t) && !b.fortified && b.t <= b.lowest {
                    self.frac += mult * take as f32;
                    let whole = self.frac.floor();
                    self.frac -= whole;
                    self.money += whole as u64;
                    self.cats[ci].earned += whole as u64;
                }
                continue;
            }
            left -= 1;
            self.cats[ci].dealt += 1;
            b.regrow_t = 0.0;
            let (bt, bd) = (b.t, b.d);
            if b.t <= b.lowest {
                let pays = if b.fortified && !bloons::is_fish(b.t) { bloons::hits(b.t) } else { 1 };
                self.frac += mult * pays as f32;
                let whole = self.frac.floor();
                self.frac -= whole;
                self.money += whole as u64;
                self.cats[ci].earned += whole as u64;
            }
            if self.record {
                let p = self.pos(bd);
                self.fx.push(Fx { kind: FX_POP, who: bt as u8, x0: p.0, y0: p.1, x1: 0.0, y1: 0.0 });
            }
            let b = &mut self.bloons[i];
            let kids = bloons::children(b.t);
            if kids.is_empty() {
                b.alive = false;
                return;
            }
            for (n, &k) in kids.iter().enumerate().skip(1) {
                let mut nb = Bloon::new(k, (b.d - 0.2 * n as f32).max(0.0), b.camo, b.regrow_to);
                nb.frozen = b.frozen;
                nb.lightning = b.lightning;
                self.born.push(nb);
            }
            b.t = kids[0];
            b.fortified = false;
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
            groups: vec![rounds::Group { items: rounds::parse_bloons("Camo Red").unwrap(), count: 5, gap_s: 1.0, turn_s: 1.0, delay_s: 0.0 }],
        }];
        g.money = 10_000;
        g.place(Kind::Dart, spot(&g, Kind::Dart)).unwrap();
        assert_eq!(g.clone().play_round().lives_lost, 5);
        g.place(Kind::Ninja, spot(&g, Kind::Ninja)).unwrap();
        assert_eq!(g.play_round().lives_lost, 0);
    }

    #[test]
    fn fortified_and_fish_blimp_money() {
        let one = |b: &str| Round {
            number: 1,
            groups: vec![rounds::Group { items: rounds::parse_bloons(b).unwrap(), count: 1, gap_s: 0.0, turn_s: 0.0, delay_s: 0.0 }],
        };
        // Escaping: a fortified Red costs its 23 hits.
        let mut g = Game::default();
        g.rounds = vec![one("Fortified Red")];
        assert_eq!(g.play_round().lives_lost, 23);
        // Popped: a fortified Rainbow still pays $1 a layer, a Red Fish Blimp's shell only $1.
        for (name, cash) in [("Fortified Rainbow", 50), ("Red Fish Blimp", 501)] {
            let mut g = Game::default();
            g.money = 1_000_000;
            g.rounds = vec![one(name)];
            for _ in 0..12 {
                let id = g.place(Kind::Super, spot(&g, Kind::Super)).unwrap();
                for _ in 0..3 {
                    g.upgrade(id, 1);
                }
            }
            let r = g.play_round();
            assert_eq!((r.lives_lost, r.cash), (0, cash), "{name}");
        }
    }

    #[test]
    fn white_shrugs_off_darts() {
        let mut g = Game::default();
        g.rounds = vec![Round {
            number: 1,
            groups: vec![rounds::Group { items: rounds::parse_bloons("White").unwrap(), count: 3, gap_s: 1.0, turn_s: 1.0, delay_s: 0.0 }],
        }];
        g.money = 10_000;
        for _ in 0..3 {
            g.place(Kind::Dart, spot(&g, Kind::Dart)).unwrap();
        }
        assert_eq!(g.play_round().lives_lost, 3 * 8);
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    fn steps_a_round_and_saves() {
        let mut g = Game::default();
        g.record = true;
        let id = g.place(Kind::Dart, GridPos::new(4, 4)).or_else(|| {
            (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).find_map(|p| g.clone().place(Kind::Dart, p).map(|_| p)).and_then(|p| g.place(Kind::Dart, p))
        });
        assert!(id.is_some());
        assert!(g.start_round());
        assert!(g.in_round());
        let mut steps = 0;
        while g.in_round() && steps < 100_000 {
            g.step();
            steps += 1;
        }
        assert_eq!(g.round, 1);
        assert!(!g.fx.is_empty());
        let t = g.save_text();
        let h = Game::from_save(&t).expect("loads");
        assert_eq!(h.save_text(), t);
        assert_eq!(h.cats.len(), 1);
    }

    #[test]
    fn every_round_has_a_comment() {
        let c = crate::rounds::comments();
        assert!(c.iter().all(|x| !x.1.is_empty()));
        assert_eq!(c[49].0, "Red Fish Blimp");
    }
}
