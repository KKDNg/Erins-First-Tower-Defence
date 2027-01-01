//! A playable game on the redesign's rules: place cats, upgrade them, and
//! play rounds. Attacks land at once (no flying darts), which is close
//! enough for balancing.

use crate::bloons::{self, Dmg};
use crate::cats::{self, can_buy, Data, Eff, Kind};
use crate::modes;
use crate::rounds::{self, Round};
use catpop_core::{GridPos, Map};

mod abilities;
pub use abilities::{ability_reach, has_ability, Doing, ABILITY, BITE_S};

/// The track from the sheet's Map tab.
pub const TRACK: &str = include_str!("../../../data/v2/map.txt");

pub const DT: f32 = 1.0 / 30.0;

/// The Cat Wiki's map, the same for every cat (his choice, 1 Jan): the roads meet a 2 x 2 block (`n` = 2) in the middle of the left half, and a cat with a one-cell tile stands in its top left cell. Its cells (`#` is road), the route
/// (four roads one after the other: left, up, right, down, each running up to the cat), each road's first and last place in that route,
/// and where the cat stands.
pub fn wiki_crossroads(n: i32) -> (String, Vec<GridPos>, Vec<(f32, f32)>, GridPos) {
    let (w, h, x0) = (33usize, 17usize, 7i32);
    let y0 = 7;
    let roads: [Vec<(i32, i32)>; 4] = [
        (0..x0).map(|x| (x, y0)).collect(),
        (0..y0).map(|y| (x0, y)).collect(),
        (x0 + n..=15).rev().map(|x| (x, y0)).collect(),
        (y0 + n..h as i32).rev().map(|y| (x0, y)).collect(),
    ];
    let mut rows = vec![vec!['.'; w]; h];
    let (mut route, mut arms) = (vec![], vec![]);
    for r in &roads {
        arms.push((route.len() as f32, (route.len() + r.len() - 1) as f32));
        for &(x, y) in r {
            rows[y as usize][x as usize] = '#';
            route.push(GridPos::new(x, y));
        }
    }
    (rows.iter().map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("\n"), route, arms, GridPos::new(x0, y0))
}


/// Money for clearing a round (Round Bonus column of the Rounds tab):
/// $100 after round 1, $1 less each round after.
pub fn round_bonus(round: u32) -> u64 {
    101u64.saturating_sub(round as u64)
}
const THAW_GUARD_S: f32 = 0.23;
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
    /// Its own shell takes more hits (`rounds::fortified`); what pops out of it is normal.
    pub fortified: bool,
    /// Fortified: hits its casing still takes, before its own.
    pub armour: u32,
    /// What a Cat Cafe's circle switches off right now (cats::NO_...), and the Moneymaker (its id) it is in, or 0.
    off: u16,
    jar: u32,
    regrow_t: f32,
    /// Lowest tier it has been: layers above it grew back and pay nothing.
    lowest: usize,
    /// The id of the cat whose tuna is eating it, or 0.
    bitten: u32,
    pub frozen: f32,
    guard: f32,
    glue: f32,
    glue_t: f32,
    /// Ice Cat's Cold Aura: a separate, small slow that adds to glue's.
    cold_t: f32,
    /// The glue on it carries into what pops out of it, and makes a Fish Blimp take more damage.
    glue_carry: bool,
    glue_amp: bool,
    /// Hundredths of a layer still owed by the extra damage (so 23% adds up exactly).
    amp_acc: u32,
    perma_t: f32,
    /// Hairballs that have already hit it (the ball's cat id, 0 to 63, as a bit): a ball hits each bloon once as it passes.
    rolled: u64,
    stun: f32,
    alive: bool,
    burn_t: f32,
    burn_p: f32,
    burn_cd: f32,
    /// The id of the cat that lit it, so selling another cat can't change who it was.
    burn_by: u32,
    vuln: bool,
    thaw_slow: bool,
    /// Frozen by Mahapadma: every hit does 1 more damage until it thaws.
    brittle: bool,
    /// Caught by Full Moon Surge's wave: it doesn't walk until the wave is gone.
    held: bool,
    /// Amaterasu's ability: the cat whose black flames it burns in (0 for none), and the seconds to the next damage.
    pub black_by: u32,
    black_cd: f32,
}

impl Bloon {
    /// Whether a Cat Cafe's circle has switched this off (cats::NO_...) where the bloon is now.
    fn lacks(&self, what: u64) -> bool {
        self.off as u64 & what != 0
    }

    /// One coming in at the start of a road, as the round lists it.
    fn entering(it: &rounds::Item, d: f32) -> Bloon {
        let armour = if it.fortified { rounds::fortified(it.tier) } else { 0 };
        Bloon { lightning: it.lightning, fortified: it.fortified, armour, ..Bloon::new(it.tier, d, it.camo, it.regrow.then_some(it.tier)) }
    }

    fn new(t: usize, d: f32, camo: bool, regrow_to: Option<usize>) -> Bloon {
        Bloon {
            lightning: false, fortified: false, armour: 0, off: 0, jar: 0,
            t, d, hp: bloons::hits(t), camo, regrow_to, regrow_t: 0.0, lowest: t,
            frozen: 0.0, guard: 0.0, glue: 0.0, glue_t: 0.0, cold_t: 0.0, glue_carry: false, glue_amp: false, amp_acc: 0, perma_t: 0.0, rolled: 0, stun: 0.0, alive: true,
            burn_t: 0.0, burn_p: 1.0, burn_cd: 0.0, burn_by: 0, vuln: false, thaw_slow: false, brittle: false,
            held: false, black_by: 0, bitten: 0, black_cd: 0.0,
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
    /// Cat Cafe: the money it made in the round just played (income and tips), shown above it.
    pub made: u64,
    /// Cat Cafe: the savings in its S&Purr 500, interest included, and how much of this round's limit is used up.
    pub saved: u64,
    pub deposited: u64,
    /// Cat Cafe: what its Moneymaker earned this round.
    tips: u64,
    pub eff: Eff,
    /// Index into TARGETS.
    pub target: u8,
    /// Its ability: seconds until it is ready again (see `abilities`), and of Solar Flare's nap.
    pub wait: f32,
    pub nap: f32,
    cd: f32,
    timer: f32,
    burst: u32,
    count: u32,
    spans: Spans,
}

impl Cat {
    pub fn fresh(id: u32, kind: Kind, at: GridPos, eff: Eff, spent: u32) -> Cat {
        Cat { id, kind, at, bought: [0; 3], spent, earned: 0, dealt: 0, made: 0, saved: 0, deposited: 0, tips: 0, eff, target: first_target(kind), wait: 0.0, nap: 0.0, cd: 0.0, timer: 0.0, burst: 0, count: 0, spans: Spans::default() }
    }

    /// What selling it gives back: everything paid for it, and its savings, up to 99999.
    pub fn worth(&self) -> u64 {
        (self.spent as u64 + self.saved).min(cats::SELL_MAX)
    }

    pub fn centre(&self, tile: i32) -> (f32, f32) {
        let h = tile as f32 / 2.0;
        (self.at.x as f32 + h, self.at.y as f32 + h)
    }
}

/// The stretches of track (as distances from the entrance, furthest first) that pass within `r` of a
/// cat. A cat only has to look at the bloons on these, not at every bloon on the map.
#[derive(Debug, Clone, Copy, Default)]
struct Spans {
    r: f32,
    n: u8,
    at: [(f32, f32); 4],
}

impl Spans {
    /// Never misses: if there are more than 4 stretches, the last one takes in the rest.
    fn new(pts: &[(f32, f32)], c: (f32, f32), r: f32) -> Spans {
        let mut out = Spans { r, ..Spans::default() };
        let last = pts.len() - 2;
        for i in (0..=last).rev() {
            let (a, b) = (pts[i], pts[i + 1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((c.0 - a.0) * dx + (c.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            if (a.0 + dx * t - c.0).hypot(a.1 + dy * t - c.1) > r + 0.01 {
                continue;
            }
            let lo = if i == 0 { f32::NEG_INFINITY } else { i as f32 + 0.5 };
            let hi = if i == last { f32::INFINITY } else { i as f32 + 1.5 };
            let n = out.n as usize;
            if n > 0 && (out.at[n - 1].0 <= hi || n == out.at.len()) {
                out.at[n - 1].0 = lo;
            } else {
                out.at[n] = (lo, hi);
                out.n += 1;
            }
        }
        out
    }
}

/// Working lists for one step, kept between steps so they aren't made again each time.
/// A copy of a game starts with empty ones.
#[derive(Default)]
struct Scratch {
    /// Where each bloon was when the cats started acting, and how far along.
    pos: Vec<(f32, f32)>,
    snap: Vec<f32>,
    /// A key for each bloon (see `key`), sorted: furthest along first. Only good while `sorted`.
    order: Vec<u64>,
    sorted: bool,
    /// For the acid puddles: the next place in `order` still to look at.
    skip: Vec<u32>,
    /// The most any bloon has been knocked back since `snap`.
    knocked: f32,
    /// The bloons by map cell (a linked list for each), built when first needed.
    head: Vec<u32>,
    next: Vec<u32>,
    gridded: bool,
}

impl Clone for Scratch {
    fn clone(&self) -> Self {
        Scratch::default()
    }
}

const NONE: u32 = u32::MAX;

/// Sorts bloons furthest along first, then by place in the list: the distance in the top half
/// (turned upside down, so bigger comes first), the place in the bottom half.
fn key(d: f32, i: usize) -> u64 {
    let b = d.to_bits();
    let up = b ^ if b >> 31 == 1 { u32::MAX } else { 1 << 31 };
    ((!up as u64) << 32) | i as u64
}

/// Like `key`, with the strongest tier before everything: 5 bits for the tier, 32 for the distance, 27 for the place in the list.
fn strength(b: &Bloon, i: usize) -> u64 {
    ((bloons::N - 1 - b.t) as u64) << 59 | key(b.d, 0) >> 5 | i as u64
}
const PLACE: u64 = (1 << 27) - 1;

/// The first place from `k` on that leads to itself; the ones passed on the way are pointed further along for next time.
fn unlit(skip: &mut [u32], mut k: usize) -> usize {
    while skip[k] as usize != k {
        skip[k] = skip[skip[k] as usize];
        k = skip[k] as usize;
    }
    k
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
/// A hit bounces off an immune bloon: `who` is the bloon's kind.
pub const FX_TINK: u8 = 6;
/// An ability landing: `who` is the cat's kind.
pub const FX_ABILITY: u8 = 7;

/// Targeting: which bloon in range a cat aims at.
pub const TARGETS: [&str; 3] = ["First", "Last", "Strong"];
/// What a cat aims at when it's bought: Sniper Cookie the strongest bloon (the owner's request, 31 Dec), every other cat the first. Loaded cats keep their own.
pub fn first_target(k: Kind) -> u8 {
    if k == Kind::Sniper { 2 } else { 0 }
}

/// Saves keep the numbers from when there was a "Close" (2) before Strong (3), so older saves still load right.
fn target_to_save(t: u8) -> u8 {
    if t == 2 { 3 } else { t }
}
fn target_from_save(n: i64) -> u8 {
    match n {
        1 => 1,
        3 => 2,
        _ => 0,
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
    /// Which of `modes::all` is being played.
    pub mode: usize,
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
    /// The cat the pops are credited to.
    payer: usize,
    /// What Cat Cafes do to bloons along the track, every 1/32 of a cell: (switched off, Moneymaker's id). Empty without such a Cafe.
    zones: std::sync::Arc<Vec<(u16, u32)>>,
    /// The Cafes `zones` was worked out for.
    zoned: Vec<Circle>,
    /// Bloons that popped while glued (Weighted Blanket): which one, while it is still the same step, and where.
    party_pops: Vec<(Option<usize>, (f32, f32))>,
    /// Acid puddles on the track: (distance, seconds left, cat that made it).
    puddles: Vec<(f32, f32, u32)>,
    scratch: Scratch,
    /// What the abilities have going this round, and the cooldowns that sold cats left behind.
    pub doing: Doing,
    owed: Vec<(Kind, f32)>,
    /// Fractions of a dollar from money multipliers, paid out as they add up.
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
    /// What got through this round, when asked for (the one-cat test): the bloon and the lives it took.
    pub leaks: Option<Vec<(Bloon, i64)>>,
    /// The Cat Wiki's game (his design, 1 Jan): one cat where four short roads meet, nothing costs anything and no round ever ends.
    pub wiki: bool,
    /// The wiki's four roads, each as its first and last cell along the route: a bloon stops on the last one, in front of the cat.
    pub arms: Vec<(f32, f32)>,
}

impl Default for Game {
    fn default() -> Self {
        // Erin Mode; MODE=4 plays the testing tools in another one (see `modes`).
        Game::in_mode(std::env::var("MODE").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
    }
}

/// Attacks a second, with every boost counted.
pub fn attack_speed(e: &Eff) -> f32 {
    e.aps
}

impl Game {
    /// A new game in one of the five modes; one that doesn't exist becomes Erin Mode.
    pub fn in_mode(mode: usize) -> Game {
        let all = modes::all();
        let mode = if mode < all.len() { mode } else { 0 };
        let mut data = Data::load();
        modes::set_prices(&mut data, all[mode].percent);
        let mut g = Game::new(data, rounds::load());
        (g.mode, g.lives) = (mode, all[mode].lives);
        g.money = std::env::var("START").ok().and_then(|v| v.parse().ok()).unwrap_or(all[mode].money);
        g
    }

    fn new(data: Data, rounds: Vec<Round>) -> Game {
        Game::with_track(data, rounds, TRACK)
    }

    fn with_track(data: Data, rounds: Vec<Round>, track: &str) -> Game {
        Game::with_map(data, rounds, Map::from_ascii(track).expect("track"))
    }

    fn with_map(data: Data, rounds: Vec<Round>, map: Map) -> Game {
        let pts: Vec<(f32, f32)> = map.route.iter().map(|p| (p.x as f32 + 0.5, p.y as f32 + 0.5)).collect();
        let len = pts.len() as f32;
        Game {
            data, map, pts, len, rounds, mode: 0, round: 0, money: 0, lives: 0,
            cats: vec![], bloons: vec![], born: vec![], next_id: 1, clock: 0.0, payer: 0, zones: Default::default(), zoned: vec![], party_pops: vec![], puddles: vec![], scratch: Scratch::default(), doing: Doing::default(), owed: vec![],
            spawns: vec![], time: 0.0, live: false, start: (0, 0), last: None, record: false, fx: vec![], leaks: None, wiki: false, arms: vec![],
        }
    }

    /// The Cat Wiki's game: a kind of cat alone in the middle of the left half of a 33 x 17 map, with a short road coming in from each side
    /// (left, up, right, down) and stopping right beside it. A bloon stays where its road ends, in front of the cat. Money and lives are so
    /// many that they never run out.
    pub fn wiki(k: Kind) -> Game {
        let data = Data::load();
        let (cells, route, arms, at) = wiki_crossroads(2);
        let map = Map::from_ascii_loose(&cells, route).expect("wiki map");
        let mut g = Game::with_map(data, rounds::load(), map);
        (g.wiki, g.live, g.record, g.lives, g.money, g.arms) = (true, true, true, 1 << 30, 1 << 30, arms);
        g.place(k, at);
        g.money = 1 << 30;   // what the cat cost comes back
        g
    }

    /// Send a bloon in from one of the four sides (0 left, 1 up, 2 right, 3 down).
    pub fn wiki_send(&mut self, it: rounds::Item, side: usize) {
        let Some(&(first, last)) = self.arms.get(side % 4) else { return };
        // Some cats pop nothing, or not every colour, and no bloon ever leaves: past a dozen on one road the one that has waited longest goes.
        let mut here = self.bloons.iter().enumerate().filter(|(_, b)| b.d >= first && b.d < last + 1.0).map(|(i, _)| i);
        if let (Some(oldest), true) = (here.next(), here.count() + 1 >= WIKI_ROAD_MAX) {
            self.bloons.remove(oldest);
        }
        self.bloons.push(Bloon::entering(&it, first + 0.5));
    }

    /// One more tier on a path, for nothing; false if it can't go further.
    pub fn wiki_up(&mut self, path: u8) -> bool {
        let Some(c) = self.cats.first_mut().filter(|c| can_buy(c.bought, path)) else { return false };
        c.bought[path as usize - 1] += 1;
        self.refresh();
        true
    }

    /// Every upgrade taken back (the Reset button; he wanted no other way down, 1 Jan).
    pub fn wiki_reset(&mut self) {
        self.cats.iter_mut().for_each(|c| c.bought = [0; 3]);
        self.refresh();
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

    /// The way the track goes at `d`: 0 right, 1 down, 2 left, 3 up.
    pub fn heading(&self, d: f32) -> u8 {
        let i = ((d - 0.5).clamp(0.0, self.len - 1.0) as usize).min(self.pts.len() - 2);
        let (dx, dy) = (self.pts[i + 1].0 - self.pts[i].0, self.pts[i + 1].1 - self.pts[i].1);
        match (dx.abs() > dy.abs(), dx > 0.0, dy > 0.0) {
            (true, true, _) => 0,
            (true, false, _) => 2,
            (false, _, true) => 1,
            (false, _, false) => 3,
        }
    }

    /// How far a cat reaches from its centre.
    pub fn reach(&self, _: Kind, e: &Eff) -> f32 {
        e.range
    }

    /// How far a new cat would reach from this spot, with the help of any Cat Cafe that covers it.
    pub fn reach_at(&self, k: Kind, at: GridPos) -> f32 {
        let mut cats: Vec<Cat> = self.cats.iter().filter(|c| c.kind == Kind::Cafe).cloned().collect();
        cats.push(Cat::fresh(0, k, at, self.data.eff(k, [0; 3]), 0));
        refresh_cats(&self.data, &mut cats);
        self.reach(k, &cats.last().unwrap().eff)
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
            .filter(|v| v.kind == Kind::Cafe && v.eff.discount > 0.0)
            .filter(|v| touches(v.centre(self.tile(Kind::Cafe)), self.reach(Kind::Cafe, &v.eff), at, n))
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
        let tier = c.bought[path as usize - 1] + 1;
        let full = self.data.up(c.kind, path, tier)?.cost;
        // The Cat Cafe discount covers upgrades of tier 3 or less, but never a Cat Cafe's own.
        let off = if tier <= 3 && c.kind != Kind::Cafe { self.discount(c.kind, c.at) } else { 0.0 };
        Some((full as f32 * (1.0 - off)).round() as u32)
    }

    pub fn upgrade(&mut self, id: u32, path: u8) -> bool {
        let Some(cost) = self.upgrade_cost(id, path) else { return false };
        if self.money < cost as u64 {
            return false;
        }
        self.money -= cost as u64;
        let c = self.cats.iter_mut().find(|c| c.id == id).unwrap();
        let had = has_ability(c);
        c.bought[path as usize - 1] += 1;
        c.spent += cost;
        if !had && has_ability(c) {
            self.take_owed(id);
        }
        self.refresh();
        true
    }

    pub fn sell(&mut self, id: u32) -> bool {
        let Some(i) = self.cats.iter().position(|c| c.id == id) else { return false };
        self.money += self.cats[i].worth();
        self.owe(i);
        self.cats.remove(i);
        self.refresh();
        true
    }

    fn saver(&self, id: u32) -> Option<usize> {
        self.cats.iter().position(|c| c.id == id && c.eff.has(cats::INTEREST))
    }

    /// What this round's limit and the room left in the savings still allow, whatever money there is.
    pub fn deposit_left(&self, id: u32) -> u64 {
        self.saver(id).map_or(0, |i| (cats::DEPOSIT_MAX - self.cats[i].deposited).min(cats::SAVINGS_MAX.saturating_sub(self.cats[i].saved)))
    }

    /// The most this Cafe can take right now: what is left of its limit for the round, or all the money there is.
    pub fn can_deposit(&self, id: u32) -> u64 {
        self.deposit_left(id).min(self.money)
    }

    /// Put money into this Cafe's savings.
    pub fn deposit(&mut self, id: u32, n: u64) -> bool {
        let Some(i) = self.saver(id).filter(|_| n > 0 && n <= self.can_deposit(id)) else { return false };
        self.money -= n;
        self.cats[i].saved += n;
        self.cats[i].deposited += n;
        true
    }

    /// Take money out, as much as she likes. What went in this round can go back in, so a mistake costs nothing.
    pub fn withdraw(&mut self, id: u32, n: u64) -> bool {
        let Some(i) = self.saver(id).filter(|&i| n > 0 && n <= self.cats[i].saved) else { return false };
        self.cats[i].saved -= n;
        self.cats[i].deposited = self.cats[i].deposited.saturating_sub(n);
        self.money += n;
        true
    }

    /// Recompute every cat's stats, with the best Village help in range.
    pub fn refresh(&mut self) {
        refresh_cats(&self.data, &mut self.cats);
        // Where on the track Cat Cafes do something to the bloons themselves.
        const HERE: u64 = cats::NO_REGROW | cats::NO_CAMO | cats::NO_LIGHTNING | cats::NO_FORTIFIED;
        let cafes: Vec<Circle> = self.cats.iter()
            .filter(|c| c.kind == Kind::Cafe && c.eff.sp & (HERE | cats::MONEYMAKER) != 0)
            .map(|c| (c.centre(self.tile(Kind::Cafe)), c.eff.range, (c.eff.sp & HERE) as u16, if c.eff.has(cats::MONEYMAKER) { c.id } else { 0 }))
            .collect();
        if cafes == self.zoned {
            return;   // only another cat was bought or upgraded: the circles are where they were
        }
        let zones = if cafes.is_empty() {
            vec![]
        } else {
            (0..=(self.len * ZONE) as usize).map(|i| {
                let p = self.pos((i as f32 + 0.5) / ZONE);
                cafes.iter().filter(|c| (p.0 - c.0.0).hypot(p.1 - c.0.1) <= c.1).fold((0, 0), |z, c| (z.0 | c.2, if z.1 > 0 { z.1 } else { c.3 }))
            }).collect()
        };
        (self.zones, self.zoned) = (std::sync::Arc::new(zones), cafes);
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
            c.made = 0;
            c.tips = 0;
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
            self.bloons.push(Bloon::entering(&it, 0.0));
        }
        self.tick();
        self.time += DT;
        if !self.wiki && ((self.spawns.is_empty() && self.bloons.is_empty()) || self.time >= 1200.0 || self.lives <= 0) {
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
            // Cat Cafe income (path 3, tier 1), and what each one made, for the screen: income, Moneymaker and interest.
            for c in self.cats.iter_mut().filter(|c| c.kind == Kind::Cafe) {
                self.money += c.eff.income as u64;
                c.made = c.eff.income as u64 + c.tips;
            }
            // S&Purr 500: interest on each Cafe's own savings, added to them.
            for c in self.cats.iter_mut().filter(|c| c.eff.has(cats::INTEREST)) {
                let interest = (c.saved * cats::INTEREST_PER_1000 / 1000).min(cats::SAVINGS_MAX.saturating_sub(c.saved));   // whole dollars, rounded down, until it is full
                c.saved += interest;
                c.made += interest;
            }
        }
        self.cats.iter_mut().for_each(|c| (c.deposited, c.nap) = (0, 0.0));
        self.doing = Doing::default();
        self.puddles.clear();
        self.party_pops.clear();
        self.last = Some(RoundResult { lives_lost: lost, seconds: self.time, cash });
    }

    /// The game between rounds as text, to save and resume later.
    pub fn save_text(&self) -> String {
        let cats: Vec<String> = self
            .cats
            .iter()
            .map(|c| {
                // Savings only when there are any: saves without them look as they always did.
                let bank = if c.saved > 0 { format!(":{}:{}", c.saved, c.deposited) } else { String::new() };
                format!("{}:{}:{}:{}:{}:{}:{}:{}{bank}", c.kind.i(), c.at.x, c.at.y, c.bought[0], c.bought[1], c.bought[2], target_to_save(c.target), c.spent)
            })
            .collect();
        // What each cat has popped, in the same order, for the star of the game; nothing before the first pop.
        let pops: Vec<String> = self.cats.iter().map(|c| c.dealt.to_string()).collect();
        // Then the cooldowns of their abilities, only while one is running.
        let waits = self.waits_text();
        let pops = if !waits.is_empty() || self.cats.iter().any(|c| c.dealt > 0) { format!("|{}", pops.join(";")) } else { String::new() };
        let pops = if waits.is_empty() { pops } else { format!("{pops}|{waits}") };
        // Erin Mode is written as saves always were, the others as "EFTD2:1" and so on.
        let head = if self.mode == 0 { "EFTD2".to_string() } else { format!("EFTD2:{}", self.mode) };
        format!("{head}|{}|{}|{}|{}{pops}", self.round, self.money, self.lives, cats.join(";"))
    }

    /// The V.I.Purr (his idea, 28 Dec): the cat on the map that popped the most, every hit on a Fish Blimp counted; none before the first pop.
    pub fn star(&self) -> Option<&Cat> {
        self.cats.iter().filter(|c| c.dealt > 0).min_by_key(|c| std::cmp::Reverse(c.dealt))
    }

    /// Resume from `save_text`.
    pub fn from_save(text: &str) -> Option<Game> {
        let f: Vec<&str> = text.trim().split('|').collect();
        let mode = match f[0].strip_prefix("EFTD2")? {
            "" => 0,   // Erin Mode, and every save from before there were modes
            m => m.strip_prefix(':')?.parse().ok()?,
        };
        if !(5..=7).contains(&f.len()) || mode >= modes::all().len() {
            return None;
        }
        let mut g = Game::in_mode(mode);
        g.round = f[1].parse().ok()?;
        g.money = f[2].parse().ok()?;
        g.lives = f[3].parse().ok()?;
        let pops: Vec<u64> = f.get(5).map_or(vec![], |p| p.split(';').map(|x| x.parse().unwrap_or(0)).collect());   // a save from before 28 Dec has none
        let (waits, owed) = f.get(6).map_or(Default::default(), |w| Game::read_waits(w));
        g.owed = owed;
        for (n, c) in f[4].split(';').filter(|c| !c.is_empty()).enumerate() {
            let v: Vec<i64> = c.split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
            // A Cafe with savings has two more: what is saved, and this round's deposits.
            if v.len() != 8 && v.len() != 10 {
                return None;
            }
            let kind = *Kind::ALL.get(v[0] as usize)?;
            let bought = [v[3] as u8, v[4] as u8, v[5] as u8];
            let at = GridPos::new(v[1] as i32, v[2] as i32);
            if !g.can_place(kind, at) {
                g.money += (v[7] + v.get(8).unwrap_or(&0)) as u64;   // saved on an older map: its spot is path now, so refund it
                continue;
            }
            let id = g.next_id;
            g.next_id += 1;
            let mut cat = Cat::fresh(id, kind, at, g.data.eff(kind, bought), v[7] as u32);
            cat.bought = bought;
            if v.len() == 10 {
                (cat.saved, cat.deposited) = (v[8] as u64, (v[9] as u64).min(cats::DEPOSIT_MAX));
            }
            cat.target = target_from_save(v[6]);
            cat.dealt = pops.get(n).copied().unwrap_or(0);
            cat.wait = waits.get(n).copied().unwrap_or(0.0);
            g.cats.push(cat);
        }
        g.refresh();
        (g.round <= g.rounds.len()).then_some(g)
    }

    /// The bloons on the track: (tier, x, y, camo, regrow, frozen, glued, shell left 0-1,
    /// lightning, fortified, way it is going: 0 right, 1 down, 2 left, 3 up).
    #[allow(clippy::type_complexity)]
    pub fn bloon_view(&self) -> impl Iterator<Item = (usize, f32, f32, bool, bool, bool, bool, f32, bool, bool, u8)> + '_ {
        self.bloons.iter().map(|b| {
            let (x, y) = self.pos(b.d);
            // In a Cat Cafe's circle it looks as if it had lost what the Cafe switches off.
            let on = |s: u64| !b.lacks(s);
            let cased = b.fortified && on(cats::NO_FORTIFIED);
            let (left, full) = if cased { (b.hp + b.armour, bloons::hits(b.t) + rounds::fortified(b.t)) } else { (b.hp, bloons::hits(b.t)) };
            (b.t, x, y, b.camo && on(cats::NO_CAMO), b.regrow_to.is_some() && on(cats::NO_REGROW), b.frozen > 0.0, b.glue_t > 0.0, left as f32 / full.max(1) as f32, b.lightning && on(cats::NO_LIGHTNING), cased, self.heading(b.d))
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
                    b.brittle = false;
                    if b.thaw_slow {
                        b.perma_t = 2.3;
                    }
                }
                continue;
            }
            b.guard = (b.guard - DT).max(0.0);
            if b.stun > 0.0 {
                b.stun -= DT;
                continue;
            }
            if b.held {
                continue;
            }
            let mut v = bloons::speed(b.t);
            if b.lightning && !b.lacks(cats::NO_LIGHTNING) {
                v *= LIGHTNING;
            }
            // Glue, the Ice Cat's cold aura and its slow after a thaw add up (his rule, 1 Jan), to 90% at most.
            let mut slow = 0.0;
            if b.glue_t > 0.0 {
                b.glue_t -= DT;
                slow += b.glue;
            }
            if b.cold_t > 0.0 {
                b.cold_t -= DT;
                slow += 0.23;
            }
            if b.perma_t > 0.0 {
                b.perma_t -= DT;
                slow += 0.5;
            }
            v *= 1.0 - f32::min(slow, 0.9);
            b.d += v * DT;
            if let Some(top) = b.regrow_to.filter(|_| !b.lacks(cats::NO_REGROW)) {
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
        if !self.arms.is_empty() {   // the wiki's bloons stop where their road ends
            for b in &mut self.bloons {
                if let Some(a) = road(&self.arms, b.d) {
                    b.d = b.d.min(a.1 + 0.5);
                }
            }
        }
        let len = self.len;
        let mut lost = 0i64;
        let leaks = &mut self.leaks;
        self.bloons.retain(|b| {
            if b.d >= len {
                let mut n = bloons::lives(b.t) as i64;
                if b.fortified {
                    n += rounds::fortified(b.t) as i64;
                }
                lost += n;
                if let Some(v) = leaks {
                    v.push((b.clone(), n));
                }
                false
            } else {
                true
            }
        });
        self.lives -= lost;
        for b in &mut self.bloons {
            (b.off, b.jar) = self.zones.get((b.d * ZONE) as usize).copied().unwrap_or_default();
        }
        self.abilities();
        // Acid puddles set bloons crossing them burning.
        self.puddles.iter_mut().for_each(|p| p.1 -= DT);
        self.puddles.retain(|p| p.1 > 0.0);
        if !self.puddles.is_empty() {
            self.sort_bloons();
            // The newest puddle a bloon is in lights it, so they are gone through newest first and every bloon is looked at once, however many
            // puddles lie on top of each other: `skip` leads from a place in the order to the next bloon that isn't lit yet.
            let Scratch { order, skip, .. } = &mut self.scratch;
            skip.clear();
            skip.extend(0..=order.len() as u32);
            for &(d, _, by) in self.puddles.iter().rev() {
                let mut k = unlit(skip, order.partition_point(|&k| self.bloons[k as u32 as usize].d - d >= 0.5));
                while k < order.len() {
                    let b = &mut self.bloons[order[k] as u32 as usize];
                    if d - b.d >= 0.5 {
                        break;
                    }
                    if b.alive {
                        if b.burn_t <= 0.0 {
                            b.burn_cd = 0.0;
                        }
                        b.burn_t = b.burn_t.max(1.5);
                        b.burn_p = 1.0;
                        b.burn_by = by;
                    }
                    skip[k] = k as u32 + 1;
                    k = unlit(skip, k + 1);
                }
            }
        }
        // Burning bloons lose a layer a second, paid to the cat that lit them (nobody, once it is sold).
        for i in 0..self.bloons.len() {
            let b = &mut self.bloons[i];
            if !b.alive || b.burn_t <= 0.0 {
                continue;
            }
            b.burn_t -= DT;
            b.burn_cd -= DT;
            if b.burn_cd > 0.0 {
                continue;
            }
            // Cats are in the order they were placed, so their ids only go up.
            let Ok(by) = self.cats.binary_search_by_key(&b.burn_by, |c| c.id) else { continue };
            b.burn_cd = b.burn_p;
            self.payer = by;
            self.hit(i, 1, Dmg::Purrfect);
        }
        // Cats act, furthest-along bloon first.
        let mut pos = std::mem::take(&mut self.scratch.pos);
        pos.clear();
        pos.extend(self.bloons.iter().map(|b| self.pos(b.d)));
        self.scratch.snap.clear();
        self.scratch.snap.extend(self.bloons.iter().map(|b| b.d));
        self.scratch.knocked = 0.0;
        self.scratch.sorted = false;
        self.scratch.gridded = false;
        for ci in 0..self.cats.len() {
            self.act(ci, &pos);
        }
        self.scratch.pos = pos;
        // The bloon numbers change now, so a pop still waiting keeps only its place.
        self.party_pops.iter_mut().for_each(|p| p.0 = None);
        self.bloons.retain(|b| b.alive);
        self.bloons.append(&mut self.born);
    }

    /// Put `scratch.order` right: furthest along first, ties in the order of the list.
    fn sort_bloons(&mut self) {
        if self.scratch.sorted {
            return;
        }
        let order = &mut self.scratch.order;
        order.clear();
        order.extend(self.bloons.iter().enumerate().map(|(i, b)| key(b.d, i)));
        order.sort_unstable();
        self.scratch.sorted = true;
    }

    /// Bloon `i`, which was at `from`, has been pushed back: move it to its new place in the order.
    fn pushed(&mut self, i: usize, from: f32) {
        let to = self.bloons[i].d;
        if let Some(&was) = self.scratch.snap.get(i) {
            self.scratch.knocked = self.scratch.knocked.max(was - to);
        }
        if !self.scratch.sorted {
            return;
        }
        let order = &mut self.scratch.order;
        // A bloon that popped out of another this step isn't in the order yet.
        let Ok(old) = order.binary_search(&key(from, i)) else { return };
        let new = key(to, i);
        let after = old + order[old..].partition_point(|&k| k <= new) - 1;
        order[old..=after].rotate_left(1);
        order[after] = new;
    }

    /// Bloons a cat attacks. That includes the ones immune to its damage (Black to Magical, White to Physical): it
    /// tries anyway, the hit does nothing, and it uses up the shot's Pierce (the owner's rule, 24 Dec).
    fn can_attack(&self, e: &Eff, b: &Bloon) -> bool {
        if !b.alive || (b.camo && !e.camo && !b.lacks(cats::NO_CAMO)) {
            return false;
        }
        if e.dmg == Dmg::Stall {
            return !bloons::immune(b.t, Dmg::Stall) || (e.has(cats::STICKY_BIG) && bloons::is_fish(b.t));
        }
        b.frozen <= 0.0 || matches!(e.dmg, Dmg::Magical | Dmg::Purrfect)
    }

    /// Bloons a cat's attack does something to.
    fn can_affect(&self, e: &Eff, b: &Bloon) -> bool {
        self.can_attack(e, b) && (e.dmg == Dmg::Stall || !bloons::immune(b.t, e.dmg))
    }

    /// The first `most` bloons cat `ci` would attack within `r` of `c`, furthest along first.
    fn targets(&mut self, ci: usize, e: &Eff, pos: &[(f32, f32)], c: (f32, f32), r: f32, most: usize) -> Vec<usize> {
        if self.bloons.is_empty() {
            return Vec::new();
        }
        if self.cats[ci].spans.r != r {
            self.cats[ci].spans = Spans::new(&self.pts, c, r);
        }
        self.sort_bloons();
        let spans = self.cats[ci].spans;
        let (order, bloons) = (&self.scratch.order, &self.bloons);
        // `pos` is from before any knockback this step, so look that much further back.
        let slack = self.scratch.knocked + 0.01;
        let mut v = Vec::new();
        let mut done = 0;
        for &(lo, hi) in &spans.at[..spans.n as usize] {
            let mut k = done.max(order.partition_point(|&k| bloons[k as u32 as usize].d > hi + 0.01));
            while k < order.len() {
                let i = order[k] as u32 as usize;
                if bloons[i].d < lo - slack {
                    break;
                }
                let p = pos[i];
                if (p.0 - c.0).powi(2) + (p.1 - c.1).powi(2) <= r * r && self.can_attack(e, &bloons[i]) {
                    v.push(i);
                    if v.len() == most {
                        return v;
                    }
                }
                k += 1;
            }
            done = k;
        }
        v
    }

    fn cell_of(&self, p: (f32, f32)) -> (usize, usize) {
        ((p.0.max(0.0) as usize).min(self.map.width as usize - 1), (p.1.max(0.0) as usize).min(self.map.height as usize - 1))
    }

    /// Up to `n` bloons it would attack nearest `p` within `r`, nearest first.
    fn near(&mut self, e: &Eff, pos: &[(f32, f32)], p: (f32, f32), r: f32, n: usize, skip: &[usize]) -> Vec<usize> {
        if n == 0 {
            return Vec::new();
        }
        let w = self.map.width as usize;
        if !self.scratch.gridded {
            let mut head = std::mem::take(&mut self.scratch.head);
            let mut next = std::mem::take(&mut self.scratch.next);
            head.clear();
            head.resize(w * self.map.height as usize, NONE);
            next.clear();
            next.resize(pos.len(), NONE);
            for (i, &q) in pos.iter().enumerate() {
                let (x, y) = self.cell_of(q);
                next[i] = head[y * w + x];
                head[y * w + x] = i as u32;
            }
            (self.scratch.head, self.scratch.next, self.scratch.gridded) = (head, next, true);
        }
        let (x0, y0) = self.cell_of((p.0 - r - 0.01, p.1 - r - 0.01));
        let (x1, y1) = self.cell_of((p.0 + r + 0.01, p.1 + r + 0.01));
        let mut v: Vec<(f32, usize)> = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let mut i = self.scratch.head[y * w + x];
                while i != NONE {
                    let j = i as usize;
                    i = self.scratch.next[j];
                    let d2 = (pos[j].0 - p.0).powi(2) + (pos[j].1 - p.1).powi(2);
                    if d2 <= r * r && !skip.contains(&j) && self.can_attack(e, &self.bloons[j]) {
                        v.push((d2, j));
                    }
                }
            }
        }
        let order = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        if v.len() > n {
            v.select_nth_unstable_by(n, order);
            v.truncate(n);
        }
        v.sort_unstable_by(order);
        v.into_iter().map(|x| x.1).collect()
    }

    fn act(&mut self, ci: usize, pos: &[(f32, f32)]) {
        let k = self.cats[ci].kind;
        if k == Kind::Cafe {
            return;
        }
        let e = self.cats[ci].eff.clone();
        if self.cats[ci].nap > 0.0 {
            self.cats[ci].nap -= DT;
            if self.cats[ci].nap <= 0.0 {
                self.flare(ci);
            }
            return;
        }
        let c = self.cats[ci].centre(self.tile(k));
        let reach = if k == Kind::Sniper { 999.0 } else { self.reach(k, &e) };
        self.payer = ci;
        // Always-on: Cold Aura slows everything in range a little.
        if e.x.cold_aura {
            for i in self.targets(ci, &e, pos, c, reach, usize::MAX) {
                let b = &mut self.bloons[i];
                b.cold_t = b.cold_t.max(0.2);
            }
        }
        // Crow Illusion: a decoy shoves the leaders back and stalls them.
        if e.x.decoy {
            self.cats[ci].timer += DT;
            if self.cats[ci].timer >= 8.0 {
                let mut ts = self.targets(ci, &e, pos, c, reach, usize::MAX);
                ts.retain(|&i| self.can_affect(&e, &self.bloons[i]));
                if let Some(&first) = ts.first() {
                    self.cats[ci].timer = 0.0;
                    for i in self.near(&e, pos, pos[first], 1.5, usize::MAX, &[]) {
                        if !self.can_affect(&e, &self.bloons[i]) {
                            continue;
                        }
                        let b = &mut self.bloons[i];
                        if !bloons::immune(b.t, Dmg::Stall) {
                            b.stun = b.stun.max(0.8);
                        }
                        if !bloons::is_fish(b.t) {
                            let from = b.d;
                            b.d = (from - 1.0).max(road_start(&self.arms, from));
                            self.pushed(i, from);
                        }
                    }
                }
            }
        }
        // Amaterasu: every 3.5 s the strongest bloon (Fish Blimps first) burns in black flames.
        if e.x.amaterasu {
            self.cats[ci].timer += DT;
            if self.cats[ci].timer >= 3.5 {
                let mut ts = self.targets(ci, &e, pos, c, reach, usize::MAX);
                ts.retain(|&i| self.can_affect(&e, &self.bloons[i]));
                let pick = ts.iter().copied().max_by_key(|&i| (bloons::is_fish(self.bloons[i].t), self.bloons[i].t));
                if let Some(i) = pick {
                    self.cats[ci].timer = 0.0;
                    self.hit(i, 12, Dmg::Purrfect);
                }
            }
        }

        let aps = attack_speed(&e);
        self.cats[ci].cd -= if self.doing.panic > 0.0 { abilities::PANIC_X * DT } else { DT };   // The V Word: every cat 2.3 times as fast
        // A cat with many Cat Cafes attacks more than once in a step (30 a second), so nothing limits its speed. The screen draws one attack a step.
        let show = self.record;
        while self.cats[ci].cd <= 0.0 && aps > 0.0 {
            if !self.attack(ci, e.clone(), aps, pos, c, reach) {
                self.cats[ci].cd = 0.0;
                break;
            }
            self.record = false;
        }
        self.record = show;
    }

    /// One attack; false if there is nothing to attack.
    fn attack(&mut self, ci: usize, mut e: Eff, aps: f32, pos: &[(f32, f32)], c: (f32, f32), reach: f32) -> bool {
        let k = self.cats[ci].kind;
        // How many targets the attack looks at, so a cat in front of thousands of bloons doesn't list them all to hit one.
        let shots = e.projectiles.max(1) as usize;
        let want = match k {
            Kind::Dart | Kind::Mage | Kind::Ninja | Kind::Super | Kind::Cannon => shots.max(if e.x.crows { 4 } else { 1 }),
            Kind::Sniper => 1,
            Kind::Tack if e.x.fire_ring => e.pierce.max(1) as usize,
            _ => usize::MAX,
        };
        let aim = self.cats[ci].target;
        let mut ts = self.targets(ci, &e, pos, c, reach, if aim == 0 { want } else { usize::MAX });
        if k == Kind::Ice {
            ts.retain(|&i| Self::can_freeze(&e, &self.bloons[i]));   // it waits for something it can freeze
        }
        if ts.is_empty() {
            return false;
        }
        let cat = &mut self.cats[ci];
        cat.cd += 1.0 / aps;
        cat.count += 1;
        let count = cat.count;
        if e.x.crit_every > 0 && count % e.x.crit_every == 0 {
            e.damage *= 2;
        }
        match aim {
            1 => ts.reverse(),
            2 => {
                // Only the ones it will shoot at are put in order: a few are picked out one by one, many are sorted.
                let mut v: Vec<u64> = ts.iter().map(|&i| strength(&self.bloons[i], i)).collect();
                let n = want.min(v.len());
                if n < 8 {
                    for k in 0..n {
                        let best = (k..v.len()).min_by_key(|&j| v[j]).unwrap();
                        v.swap(k, best);
                    }
                } else {
                    v.sort_unstable();
                }
                ts.clear();
                ts.extend(v[..n].iter().map(|&k| (k & PLACE) as usize));
            }
            _ => {}
        }
        let first = ts[0];
        if self.record {
            let p = pos[first];
            let kind = match k {
                Kind::Ice => FX_FREEZE,
                Kind::Glue => FX_GLUE,
                _ => FX_SHOT,
            };
            let (x1, y1) = if kind == FX_FREEZE { (reach, 0.0) } else { p };
            self.fx.push(Fx { kind, who: k.i() as u8, x0: c.0, y0: c.1, x1, y1 });
        }

        match k {
            Kind::Dart | Kind::Mage | Kind::Ninja | Kind::Super => {
                // Each projectile flies at a different bloon and pops `pierce` bloons.
                let spread = if k == Kind::Super { 0.6 } else { 1.0 };
                for v in 0..shots.min(ts.len()) {
                    self.volley(&e, pos, ts[v], e.pierce.max(1) as usize, spread);
                }
            }
            Kind::Tack if e.x.fire_ring => {
                // Hissy Fit and Ring Of Fire: fire all the way round, on every bloon in the circle, up to `pierce`.
                for &i in ts.iter().take(e.pierce.max(1) as usize) {
                    self.hit(i, e.damage, e.dmg);
                }
            }
            Kind::Tack => {
                // `projectiles` spikes in a ring: each flies one way and pops `pierce` bloons.
                let n = shots;
                let mut by_dir: Vec<Vec<(f32, usize)>> = vec![vec![]; n];
                for &i in &ts {
                    let a = (pos[i].1 - c.1).atan2(pos[i].0 - c.0);
                    let o = (((a / std::f32::consts::TAU) * n as f32).round() as i32).rem_euclid(n as i32) as usize;
                    by_dir[o].push(((pos[i].0 - c.0).hypot(pos[i].1 - c.1), i));
                }
                for dir in &mut by_dir {
                    dir.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for &(_, i) in dir.iter().take(e.pierce.max(1) as usize) {
                        self.hit(i, e.damage, e.dmg);
                    }
                }
            }
            Kind::Ice => {
                for i in self.within_pierce(&ts, e.pierce.max(1)) {
                    // Hit first, freeze what is left: popping a frozen bloon would let it out again.
                    if e.damage > 0 {
                        self.hit(i, e.damage, Dmg::Purrfect);
                    }
                    if self.bloons[i].alive {
                        self.freeze(i, &e);
                    }
                }
            }
            Kind::Glue => {
                let thin = |b: &Bloon| b.glue_t <= 1.0 || b.glue < e.slow;   // not glued yet, nearly dry, or glued by something weaker
                // Pierce is the layers it glues, as for Ice Cat. A blast (Money Shot, Size Queen) glues the bloons round the
                // one aimed at instead, with 4 more layers for each cell of blast, as a Cannon Cat's bomb does.
                let id = self.cats[ci].id;
                ts.retain(|&i| thin(&self.bloons[i]));
                let caught = match ts.first().copied().filter(|_| e.blast > 0.0) {
                    Some(f) => {
                        // `near` gives only bloons this cat can attack, so what is left to ask is whether they are in its own reach too.
                        let mine = |j: usize| (pos[j].0 - c.0).powi(2) + (pos[j].1 - c.1).powi(2) <= reach * reach;
                        let mut cand = self.near(&e, pos, pos[f], e.blast, usize::MAX, &[f]);
                        cand.retain(|&j| mine(j) && thin(&self.bloons[j]));
                        cand.insert(0, f);
                        self.within_pierce(&cand, e.pierce.max(1) + (4.0 * e.blast).round() as u32)
                    }
                    None => self.within_pierce(&ts, e.pierce.max(1)),
                };
                for i in caught {
                    let b = &mut self.bloons[i];
                    b.glue = b.glue.max(e.slow);
                    b.glue_t = e.freeze_s;
                    b.glue_carry = e.x.carry;
                    b.glue_amp = e.x.amp;
                    if e.x.acid {
                        // Gluing it again keeps the drip going rather than starting its 3 s over.
                        if b.burn_t <= 0.0 {
                            b.burn_cd = 3.0;
                            b.burn_p = 3.0;
                            b.burn_by = id;
                        }
                        b.burn_t = b.burn_t.max(e.freeze_s);
                    }
                    if e.damage > 0 {
                        self.hit(i, e.damage, Dmg::Purrfect);
                    }
                }
            }
            Kind::Cannon => {
                // A bomb hits the bloons within its blast, up to pierce + 4 per cell of blast radius.
                let cap = e.pierce.max(1) as usize + (4.0 * e.blast).round() as usize;
                for v in 0..shots.min(ts.len()) {
                    let p = pos[ts[v]];
                    if self.record {
                        self.fx.push(Fx { kind: FX_BLAST, who: k.i() as u8, x0: p.0, y0: p.1, x1: e.blast, y1: 0.0 });
                    }
                    for i in self.near(&e, pos, p, e.blast.max(0.3), cap, &[]) {
                        self.hit(i, e.damage, e.dmg);
                    }
                }
            }
            Kind::Sniper => {
                // One shot at the target, then `pierce` more bloons nearby (bounces, shrapnel).
                self.hit(first, e.damage, e.dmg);
                let mut done = vec![first];
                let mut at = pos[first];
                for _ in 0..e.pierce {
                    let Some(&j) = self.near(&e, pos, at, 2.0, 1, &done).first() else { break };
                    self.hit(j, e.damage, e.dmg);
                    done.push(j);
                    at = pos[j];
                }
            }
            Kind::Cafe => {}
        }
        // Specials that ride on top of the attack.
        if e.x.chain > 0 {
            for i in self.near(&e, pos, pos[first], 2.5, e.x.chain as usize, &[first]) {
                let works = self.can_affect(&e, &self.bloons[i]);
                self.hit(i, e.damage, e.dmg);
                if works && !bloons::immune(self.bloons[i].t, Dmg::Stall) {
                    self.bloons[i].stun = self.bloons[i].stun.max(0.3);
                }
            }
        }
        if e.x.quake && count % 5 == 0 {
            for i in self.near(&e, pos, pos[first], 1.5, usize::MAX, &[]) {
                if self.can_affect(&e, &self.bloons[i]) && !bloons::immune(self.bloons[i].t, Dmg::Stall) {
                    self.bloons[i].stun = self.bloons[i].stun.max(1.5);
                }
            }
        }
        if e.x.crows && count % 4 == 0 {
            for v in 1..ts.len().min(4) {
                self.volley(&e, pos, ts[v], 6, 1.0);
            }
        }
        if e.x.bomb && count % 4 == 0 {
            for i in self.near(&e, pos, pos[first], 1.0 + e.blast, usize::MAX, &[]) {
                self.hit(i, e.damage * 2, e.dmg);
            }
        }
        for (j, was) in std::mem::take(&mut self.party_pops) {
            let (at, skip) = match j {
                Some(j) => (pos[j], Some(j)),
                None => (was, None),
            };
            for i in self.near(&e, pos, at, 1.5, usize::MAX, skip.as_slice()) {
                if !bloons::immune(self.bloons[i].t, Dmg::Stall) {
                    self.bloons[i].stun = self.bloons[i].stun.max(1.0);
                }
            }
        }
        true
    }

    /// The bloons a stall cat's attack reaches: every layer of a bloon counts towards the pierce (the
    /// owner's rule), and the bloon that uses up the last of it is still caught, however many it has.
    fn within_pierce(&self, ts: &[usize], pierce: u32) -> Vec<usize> {
        let mut left = pierce;
        ts.iter()
            .copied()
            .take_while(|&i| {
                let go = left > 0;
                left = left.saturating_sub(bloons::layer(self.bloons[i].t));
                go
            })
            .collect()
    }

    /// Hit `first`, then the bloons nearest it, `n` bloons in all.
    fn volley(&mut self, e: &Eff, pos: &[(f32, f32)], first: usize, n: usize, spread: f32) {
        self.hit(first, e.damage, e.dmg);
        let mut struck = self.near(e, pos, pos[first], spread, n - 1, &[first]);
        for &i in &struck {
            self.hit(i, e.damage, e.dmg);
        }
        if e.x.cleave {
            // Susanoo's swords cleave: each one also hits up to 3 more bloons beside the one it struck, the nearest it hasn't hit yet.
            struck.push(first);
            for i in self.near(e, pos, pos[first], e.blast, 3, &struck) {
                self.hit(i, e.damage, e.dmg);
            }
        }
    }

    /// A frozen bloon can't be frozen again until it has thawed and walked for THAW_GUARD_S, so no number of Ice Cats holds one for good
    /// (his rules, 29 Dec). Only No Escape can. Fish Blimps need Grauhorn.
    fn can_freeze(e: &Eff, b: &Bloon) -> bool {
        (e.x.rethaw || (b.frozen <= 0.0 && b.guard <= 0.0)) && (!bloons::immune(b.t, Dmg::Stall) || (e.has(cats::STICKY_BIG) && bloons::is_fish(b.t)))
    }

    fn freeze(&mut self, i: usize, e: &Eff) {
        let b = &mut self.bloons[i];
        if !Self::can_freeze(e, b) {
            return;
        }
        b.brittle |= e.x.brittle;
        b.frozen = b.frozen.max(e.freeze_s);
        b.thaw_slow = e.x.slow_thaw;
        if e.x.strip_regrow {
            b.regrow_to = None;
        }
    }

    /// Pay $1 for each of `n` layers of bloon `i`, and $1 more each in a Moneymaker's circle (the Cafe's own `tips`).
    fn pay(&mut self, i: usize, n: u32) {
        let (n, jar) = (n as u64, self.bloons[i].jar);
        let extra = match self.cats.binary_search_by_key(&jar, |c| c.id) {
            Ok(j) if jar > 0 => {
                self.cats[j].tips += n;
                n
            }
            _ => 0,
        };
        self.money += n + extra;
        self.cats[self.payer].earned += n + extra;
    }

    /// Pop up to `layers` layers off bloon `i` with damage of type `ty`.
    fn hit(&mut self, i: usize, layers: u32, ty: Dmg) {
        // An immune bloon shrugs off the whole hit: no pop, no push, no burn.
        if bloons::immune(self.bloons[i].t, ty) {
            if self.record {
                let (t, p) = (self.bloons[i].t, self.pos(self.bloons[i].d));
                self.fx.push(Fx { kind: FX_TINK, who: t as u8, x0: p.0, y0: p.1, x1: 0.0, y1: 0.0 });
            }
            return;
        }
        let ci = self.payer;
        let mut left = layers;
        let mut knocked_from = None;
        {
            let e = &self.cats[ci].eff;
            let b = &mut self.bloons[i];
            if e.x.strip_regrow {
                b.regrow_to = None;
            }
            let fish = bloons::is_fish(b.t);
            if fish {
                left += e.blimp;
                if e.x.cripple {
                    b.glue = b.glue.max(0.5);
                    b.glue_t = b.glue_t.max(2.0);
                }
            }
            if b.vuln {
                left += 1;
            }
            if e.x.vuln {
                b.vuln = true;
            }
            if b.frozen > 0.0 && b.brittle {
                left += 1;
            }
            if fish && b.glue_t > 0.0 && b.glue_amp {
                b.amp_acc += left * 23;   // Weighted Blanket: 23% more, in exact hundredths
                left += b.amp_acc / 100;
                b.amp_acc %= 100;
            }
            if !fish {
                if e.x.knock > 0.0 {
                    knocked_from = Some(b.d);
                    b.d = (b.d - e.x.knock).max(road_start(&self.arms, b.d));
                }
                if e.x.stun_hit > 0.0 {
                    b.stun = b.stun.max(e.x.stun_hit);
                }
            }
            if e.x.burn {
                b.burn_t = 3.0;
                b.burn_p = 1.0;
                b.burn_by = self.cats[ci].id;
            }
            // Mage Cat's Swamp Mist, Ninja Cat's decoy: hits also stall.
            if e.dmg != Dmg::Stall && e.freeze_s > 0.0 && e.slow > 0.0 && !bloons::immune(b.t, Dmg::Stall) {
                b.glue = b.glue.max(e.slow);
                b.glue_t = b.glue_t.max(e.freeze_s);
            }
        }
        if let Some(from) = knocked_from {
            self.pushed(i, from);
        }
        self.damage(i, left, ty);
    }

    /// `left` damage to bloon `i`, with none of the cat's extras, credited to `payer`.
    fn damage(&mut self, i: usize, mut left: u32, ty: Dmg) {
        let ci = self.payer;
        while left > 0 {
            let b = &mut self.bloons[i];
            if !b.alive || bloons::immune(b.t, ty) {
                return;
            }
            // Fortified: the casing takes hits first, unless a Can Opener's circle has it off.
            if b.armour > 0 && !b.lacks(cats::NO_FORTIFIED) {
                let take = left.min(b.armour);
                b.armour -= take;
                left -= take;
                self.cats[ci].dealt += take as u64;
                continue;
            }
            if b.hp > 1 {
                let take = left.min(b.hp - 1);
                b.hp -= take;
                left -= take;
                self.cats[ci].dealt += take as u64;
                // $1 a layer (a Rainbow has 23). A Fish Blimp's shell pays
                // only when it pops, and a fortified shell pays no extra
                // (both are settled at the pop).
                if !bloons::is_fish(b.t) && !b.fortified && b.t <= b.lowest {
                    self.pay(i, take);
                }
                continue;
            }
            left -= 1;
            self.cats[ci].dealt += 1;
            b.regrow_t = 0.0;
            if b.glue_t > 0.0 && self.cats[ci].eff.x.glue_party {
                let d = b.d;
                let p = self.pos(d);
                self.party_pops.push((Some(i), p));
            }
            let b = &mut self.bloons[i];
            if b.glue_t > 0.0 && self.cats[ci].eff.x.puddle {
                let d = self.bloons[i].d;
                self.puddles.push((d, 5.0, self.cats[ci].id));
            }
            let b = &mut self.bloons[i];
            let (bt, bd) = (b.t, b.d);
            if b.t <= b.lowest {
                let pays = if b.fortified && !bloons::is_fish(b.t) { bloons::hits(b.t) } else { 1 };
                self.pay(i, pays);
            }
            if self.record {
                let p = self.pos(bd);
                self.fx.push(Fx { kind: FX_POP, who: bt as u8, x0: p.0, y0: p.1, x1: 0.0, y1: 0.0 });
            }
            let b = &mut self.bloons[i];
            // One hit can't do more than a Rainbow's or Fish Blimp's shell has left, unless it could take everything inside as well:
            // then the whole bloon is deleted, like the Sniper's hit (his rule, 31 Dec, 6:59 pm).
            let kids = bloons::children(b.t);
            let shell = b.t == bloons::RAINBOW || bloons::is_fish(b.t);
            let doomed = shell && left >= bloons::layers(b.t) - bloons::hits(b.t);
            let spare = left;
            if shell && !doomed {
                left = 0;
            }
            if kids.is_empty() {
                b.alive = false;
                return;
            }
            let before = self.born.len();
            let b = &mut self.bloons[i];
            let start = road_start(&self.arms, b.d);
            for (n, &k) in kids.iter().enumerate().skip(1) {
                let mut nb = Bloon::new(k, (b.d - 0.2 * n as f32).max(start), b.camo, b.regrow_to);
                nb.guard = if b.frozen > 0.0 { THAW_GUARD_S } else { b.guard };   // what was inside the ice comes out free (his rule, 29 Dec)
                nb.lightning = b.lightning;
                if b.glue_carry && b.glue_t > 0.0 {
                    (nb.glue, nb.glue_t, nb.glue_carry, nb.glue_amp) = (b.glue, b.glue_t, true, b.glue_amp);   // Tied Up: the glue goes on
                }
                nb.held = b.held;
                (nb.black_by, nb.black_cd) = (b.black_by, b.black_cd);
                (nb.off, nb.jar) = (b.off, b.jar);
                self.born.push(nb);
            }
            if b.frozen > 0.0 {
                (b.frozen, b.brittle, b.guard) = (0.0, false, THAW_GUARD_S);
            }
            b.t = kids[0];
            b.fortified = false;
            b.armour = 0;
            b.hp = bloons::hits(b.t);
            b.lowest = b.lowest.min(b.t);
            if doomed {
                // Everything that came out is hit as hard as what was left, so none of it survives. It only stands at the end of the list while it is hit.
                let (kids, mark) = (self.born.split_off(before), self.bloons.len());
                for k in kids {
                    let at = self.bloons.len();
                    self.bloons.push(k);
                    self.damage(at, spare, ty);
                }
                self.bloons.truncate(mark);
            }
        }
    }
}

/// Does a circle reach any part of a cat's square tile?
pub fn touches(c: (f32, f32), r: f32, at: GridPos, n: f32) -> bool {
    let x = c.0.clamp(at.x as f32, at.x as f32 + n);
    let y = c.1.clamp(at.y as f32, at.y as f32 + n);
    (x - c.0).hypot(y - c.1) <= r
}

/// The wiki's road that holds the place `d` (first and last cell); none in the game, which has one road for everything.
fn road(arms: &[(f32, f32)], d: f32) -> Option<(f32, f32)> {
    arms.iter().copied().find(|a| d >= a.0 && d < a.1 + 1.0)
}

/// As far back as a bloon at `d` can be pushed: the start of its own road.
fn road_start(arms: &[(f32, f32)], d: f32) -> f32 {
    road(arms, d).map_or(0.0, |a| a.0 + 0.5)
}

/// The most bloons waiting on one of the wiki's roads.
const WIKI_ROAD_MAX: usize = 12;

/// A Cat Cafe that does something to bloons: its middle, how far it reaches, what it switches off, and its id if it is a Moneymaker.
type Circle = ((f32, f32), f32, u16, u32);

/// Entries a cell in `Game::zones`.
const ZONE: f32 = 32.0;

/// The base Cat Cafe gives cats in its range this much range.
pub const CAFE_RANGE: f32 = 1.0;

/// Recompute every cat's stats, with the best Cat Cafe help in range.
/// Speed from every Cafe in range adds up, with no limit (the owner's design, 28 Dec): each gives a share of the cat's own speed. The rest is on or off, so it counts once.
pub fn refresh_cats(data: &Data, cats: &mut [Cat]) {
    let cafes: Vec<((f32, f32), f32, Eff)> = cats
        .iter()
        .filter(|c| c.kind == Kind::Cafe)
        .map(|c| {
            let e = data.eff(Kind::Cafe, c.bought);
            (c.centre(data.base(Kind::Cafe).tile), e.range, e)
        })
        .collect();
    for i in 0..cats.len() {
        let (k, bought) = (cats[i].kind, cats[i].bought);
        let mut e = data.eff(k, bought);
        if k != Kind::Cafe {
            let (at, n) = (cats[i].at, data.base(k).tile as f32);
            let (mut spd, mut purr, mut near) = (0.0f32, false, false);
            for (vc, vr, v) in &cafes {
                if !touches(*vc, *vr, at, n) {
                    continue;
                }
                near = true;
                spd += v.give_speed;
                purr |= v.has(cats::PURR_TRAINING);
            }
            if near {
                e.range += CAFE_RANGE;
            }
            if e.aps > 0.0 {
                e.aps *= 1.0 + spd;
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

    pub fn spot(g: &Game, k: Kind) -> GridPos {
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
    fn shells_soak_up_extra_damage() {
        let mut g = Game::default();
        g.money = 100_000;
        g.place(Kind::Sniper, GridPos::new(0, 0)).unwrap();
        g.bloons.push(Bloon::new(bloons::RAINBOW, 10.0, false, None));
        // A hit too small for everything inside only pops the shell (a Rainbow's whole contents are 44 more than its 23).
        g.hit(0, 66, Dmg::Purrfect);
        assert_eq!((g.bloons[0].t, g.cats[0].dealt), (bloons::WHITE, 23));
        // A hit that could take everything inside deletes the whole bloon, and pays for all of it (his rule, 31 Dec, 6:59 pm).
        let mut g = Game::default();
        g.money = 100_000;
        g.place(Kind::Sniper, GridPos::new(0, 0)).unwrap();
        g.bloons.push(Bloon::new(bloons::RAINBOW, 10.0, false, None));
        g.hit(0, 67, Dmg::Purrfect);
        g.bloons.retain(|b| b.alive);
        assert_eq!((g.bloons.len(), g.cats[0].dealt), (0, 67));
        // The same for a Fish Blimp: its shell is 230 and its ten Rainbows are 670 more.
        for (hit, left) in [(899, 10), (900, 0)] {
            let mut g = Game::default();
            g.money = 100_000;
            g.place(Kind::Sniper, GridPos::new(0, 0)).unwrap();
            g.bloons.push(Bloon::new(bloons::FISH, 10.0, false, None));
            g.hit(0, hit, Dmg::Purrfect);
            g.bloons.append(&mut g.born);
            g.bloons.retain(|b| b.alive);
            assert_eq!(g.bloons.len(), left, "{hit}");
        }
    }

    /// Which of a row of bloons, a tenth of a cell apart, one attack of a Ninja Cat's first projectile hits.
    fn one_sword(build: [u8; 3], tier: usize, n: usize) -> (Vec<usize>, u32) {
        let mut g = Game::wiki(Kind::Ninja);
        (1..=3u8).for_each(|p| (0..build[p as usize - 1]).for_each(|_| assert!(g.wiki_up(p))));
        let e = g.cats[0].eff.clone();
        g.bloons = (0..n).map(|i| Bloon::new(tier, 6.5 - 0.1 * i as f32, false, None)).collect();
        let pos: Vec<_> = g.bloons.iter().map(|b| g.pos(b.d)).collect();
        g.volley(&e, &pos, 0, e.pierce as usize, 1.0);
        ((0..n).filter(|&i| !g.bloons[i].alive || g.bloons[i].hp < bloons::hits(tier)).collect(), e.pierce)
    }

    #[test]
    fn susanoo_cleaves_the_bloons_right_beside_what_it_struck() {
        // Whether the sword pops what it hits (Reds) or not (Fish Blimps), the next three in the row are cleaved, none skipped.
        for tier in [0, bloons::FISH] {
            for n in [3, 5, 7, 12] {
                let (hit, pierce) = one_sword([4, 0, 0], tier, n);
                assert_eq!(hit, (0..n.min(pierce as usize + 3)).collect::<Vec<_>>(), "tier {tier}, {n} in a row");
            }
        }
    }

    #[test]
    fn only_susanoo_cleaves() {
        for build in [[0, 0, 0], [3, 2, 2], [0, 0, 2], [2, 2, 4], [2, 4, 2]] {
            let (hit, pierce) = one_sword(build, bloons::FISH, 12);
            assert_eq!(hit.len(), pierce as usize, "{build:?}");   // Exploding Clone's Blast is for its tag
        }
    }

    #[test]
    fn bulk_buying_skips_the_cafe_itself() {
        let mut g = Game::default();
        g.money = 1_000_000;
        let id = g.place(Kind::Cafe, spot(&g, Kind::Cafe)).unwrap();
        g.upgrade(id, 3);
        g.upgrade(id, 3);
        assert_eq!(g.upgrade_cost(id, 3), Some(g.data.up(Kind::Cafe, 3, 3).unwrap().cost));
        let c = g.cats[0].at;
        let near = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).find(|&p| (p.x - c.x).abs() <= 1 && (p.y - c.y).abs() <= 1 && g.can_place(Kind::Mage, p)).unwrap();
        let m = g.place(Kind::Mage, near).unwrap();
        assert!(g.upgrade_cost(m, 1).unwrap() < g.data.up(Kind::Mage, 1, 1).unwrap().cost);
    }

    #[test]
    fn each_glue_pierce_is_one_more_layer() {
        for (buys, glued) in [(0, 1), (1, 3), (2, 5)] {
            let mut g = Game::default();
            g.money = 1_000_000;
            let id = g.place(Kind::Glue, spot(&g, Kind::Glue)).unwrap();
            for _ in 0..buys {
                g.upgrade(id, 2);
            }
            let c = g.cats[0].centre(1);
            let d = (0..(g.len * 10.0) as usize).map(|i| i as f32 / 10.0).find(|&d| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) < 1.2 }).unwrap();
            for _ in 0..20 {
                g.bloons.push(Bloon::new(0, d, false, None));
            }
            let pos: Vec<(f32, f32)> = g.bloons.iter().map(|b| g.pos(b.d)).collect();
            g.act(0, &pos);
            assert_eq!(g.bloons.iter().filter(|b| b.glue_t > 0.0).count(), glued);
        }
    }

    #[test]
    fn a_glue_blast_glues_the_bloons_round_the_aimed_one() {
        for (path, buys, glued) in [(1, 4, 5), (3, 3, 7)] {
            let mut g = Game::default();
            g.money = 1_000_000;
            let id = g.place(Kind::Glue, spot(&g, Kind::Glue)).unwrap();
            for _ in 0..buys {
                g.upgrade(id, path);
            }
            let c = g.cats[0].centre(1);
            let d = (0..(g.len * 10.0) as usize).map(|i| i as f32 / 10.0).find(|&d| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) < 1.2 }).unwrap();
            for _ in 0..20 {
                g.bloons.push(Bloon::new(0, d, false, None));
            }
            let pos: Vec<(f32, f32)> = g.bloons.iter().map(|b| g.pos(b.d)).collect();
            g.act(0, &pos);
            assert_eq!(g.bloons.iter().filter(|b| b.glue_t > 0.0).count(), glued);
        }
    }

    /// A Fish Blimp crawling past Ice Cats: how far it gets in 20 seconds, and the longest it is held still.
    fn blimp_past_ice(tiers: [u8; 3], cats: usize) -> (f32, f32) {
        let mut g = Game::default();
        g.money = 10_000_000;
        let at = spot(&g, Kind::Ice);
        for _ in 0..cats {
            let id = g.place(Kind::Ice, at).or_else(|| { let s = spot(&g, Kind::Ice); g.place(Kind::Ice, s) }).unwrap();
            for p in 1..=3u8 {
                for _ in 0..tiers[p as usize - 1] {
                    g.upgrade(id, p);
                }
            }
        }
        let c = g.cats[0].centre(1);
        let d = (0..(g.len * 10.0) as usize).map(|i| i as f32 / 10.0).find(|&d| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) < 1.4 }).unwrap();
        g.bloons.push(Bloon::new(bloons::FISH, d, false, None));
        g.bloons[0].hp = 1_000_000;
        let (mut still, mut worst) = (0.0f32, 0.0f32);
        for _ in 0..(20.0 / DT) as usize {
            let was = g.bloons[0].d;
            g.tick();
            if g.bloons.is_empty() {
                return (99.0, worst); // off the end of the track
            }
            still = if g.bloons[0].d > was { 0.0 } else { still + DT };
            worst = worst.max(still);
        }
        (g.bloons[0].d - d, worst)
    }

    #[test]
    fn grauhorn_freezes_blimps_but_never_for_good() {
        assert_eq!(blimp_past_ice([2, 0, 0], 1).1, 0.0, "only from Tier 3");
        for cats in [1, 4, 12] {
            for tiers in [[3, 0, 0], [4, 2, 0], [4, 0, 2]] {
                let (moved, worst) = blimp_past_ice(tiers, cats);
                assert!((0.4..1.1).contains(&worst), "{tiers:?} x{cats}: held for {worst}");
                println!("{tiers:?} x{cats}: moved {moved}, held {worst}");
                assert!(moved > 2.0, "{tiers:?} x{cats}: moved {moved}");
            }
        }
    }

    #[test]
    fn only_no_escape_can_freeze_for_good() {
        let held = |tiers: [u8; 3], cats: usize| {
            let mut g = Game::default();
            g.money = 10_000_000;
            for n in 0..cats {
                let at = spot(&g, Kind::Ice);
                let id = g.place(Kind::Ice, at).unwrap();
                (1..=3u8).for_each(|p| (0..tiers[p as usize - 1]).for_each(|_| assert!(g.upgrade(id, p))));
                g.cats[n].cd = (n as f32 * 0.618).fract();
            }
            let c = g.cats[0].centre(1);
            let d = (0..(g.len * 10.0) as usize).map(|i| i as f32 / 10.0).find(|&d| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) < 1.4 }).unwrap();
            g.bloons.push(Bloon::new(bloons::RAINBOW, d, false, None));
            g.bloons[0].hp = 1_000_000;
            for _ in 0..(120.0 / DT) as usize { g.tick(); }
            !g.bloons.is_empty()
        };
        assert!(!held([0, 0, 0], 1) && !held([0, 3, 2], 12) && !held([2, 2, 4], 12) && !held([4, 2, 2], 12));
        assert!(held([0, 4, 0], 1));
    }

    #[test]
    fn what_was_inside_the_ice_comes_out_free() {
        let mut g = Game::default();
        g.money = 1_000_000;
        g.place(Kind::Mage, spot(&g, Kind::Mage)).unwrap();
        let ice = g.data.eff(Kind::Ice, [0, 0, 0]);
        assert_eq!(ice.freeze_s, 0.5);
        g.bloons.push(Bloon::new(bloons::RAINBOW, 10.0, false, None));
        g.bloons[0].hp = 1;
        g.freeze(0, &ice);
        assert!(g.bloons[0].frozen == 0.5);
        g.hit(0, 1, Dmg::Magical);
        g.bloons.append(&mut g.born);
        assert!(g.bloons.len() == 9 && g.bloons.iter().all(|b| b.frozen == 0.0 && b.guard == THAW_GUARD_S));
    }

    #[test]
    fn layers_count_towards_a_stall_cats_pierce() {
        let mut g = Game::default();
        let caught = |g: &mut Game, t: usize, pierce: u32| {
            g.bloons = (0..20).map(|_| Bloon::new(t, 5.0, false, None)).collect();
            g.within_pierce(&(0..20).collect::<Vec<_>>(), pierce).len()
        };
        assert_eq!(caught(&mut g, 0, 8), 8); // Reds: one layer each
        assert_eq!(caught(&mut g, 3, 8), 2); // Greens: four
        assert_eq!(caught(&mut g, 6, 8), 2); // Violets: seven, and one layer left catches another
        assert_eq!(caught(&mut g, 6, 7), 1);
        // Its place in the order, not its HP or what is inside: Black and White 8, Rainbow 9, Red Fish Blimp 10, Rainbow Fish Blimp 18.
        assert_eq!([7, 8, bloons::RAINBOW, bloons::FISH, bloons::FISH + 9].map(bloons::layer), [8, 8, 9, 10, 18]);
        assert_eq!(caught(&mut g, bloons::RAINBOW, 32), 4);
        assert_eq!(caught(&mut g, bloons::FISH, 32), 4);
        assert_eq!(caught(&mut g, bloons::FISH + 9, 32), 2);
    }

    #[test]
    fn mahapadma_makes_frozen_bloons_brittle_for_every_cat() {
        let mut g = Game::default();
        g.money = 1_000_000;
        let dart = g.place(Kind::Dart, spot(&g, Kind::Dart)).unwrap();
        g.bloons.push(Bloon::new(bloons::FISH, 10.0, false, None));
        let ci = g.cats.iter().position(|c| c.id == dart).unwrap();
        g.payer = ci;
        let hp = g.bloons[0].hp;
        g.hit(0, 1, Dmg::Physical);
        assert_eq!(hp - g.bloons[0].hp, 1);
        let ice = g.data.eff(Kind::Ice, [4, 0, 0]);
        g.freeze(0, &ice);
        let dart_eff = g.cats[ci].eff.clone();
        assert!(!g.can_affect(&dart_eff, &g.bloons[0]), "a frozen blimp is like any frozen bloon: Magical and Purr-fect only");
        g.hit(0, 1, Dmg::Physical);
        assert_eq!(hp - g.bloons[0].hp, 3);
    }

    #[test]
    fn slow_drip_drips_while_the_glue_holds() {
        let mut g = Game::default();
        g.money = 1_000_000;
        let id = g.place(Kind::Glue, spot(&g, Kind::Glue)).unwrap();
        g.upgrade(id, 1);
        g.upgrade(id, 1);
        let c = g.cats[0].centre(1);
        let d = (0..(g.len * 10.0) as usize).map(|i| i as f32 / 10.0).find(|&d| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) < 1.2 }).unwrap();
        g.bloons.push(Bloon::new(bloons::RAINBOW, d, false, None));
        let pos = vec![g.pos(d)];
        g.act(0, &pos);
        for _ in 0..(1.0 / DT) as usize {
            g.bloons[0].burn_t -= DT;
            g.bloons[0].burn_cd -= DT;
            g.bloons[0].glue_t = 0.5;
            g.cats[0].cd = 0.0;
            g.act(0, &pos);
        }
        assert!(g.bloons[0].burn_cd < 2.1, "gluing again must not start the drip over: {}", g.bloons[0].burn_cd);
    }

    /// How far a Red bloon walks in one tick with these slows on it.
    fn walked(glue: f32, cold: f32, thaw: f32) -> f32 {
        let mut g = Game::default();
        let mut b = Bloon::new(0, 1.0, false, None);
        if glue > 0.0 {
            (b.glue, b.glue_t) = (glue, 1.0);
        }
        if cold > 0.0 {
            b.cold_t = 1.0;
        }
        if thaw > 0.0 {
            b.perma_t = 1.0;
        }
        g.bloons.push(b);
        g.tick();
        g.bloons[0].d - 1.0
    }

    #[test]
    fn glue_and_ice_slows_add_up_to_ninety_percent() {
        let full = walked(0.0, 0.0, 0.0);
        let close = |a: f32, b: f32| (a - b).abs() < full * 0.001;
        assert!(close(walked(0.5, 0.0, 0.0), full * 0.5));
        assert!(close(walked(0.5, 1.0, 0.0), full * 0.27));   // glue and a cold aura: 50% + 23%
        assert!(close(walked(0.5, 0.0, 1.0), full * 0.1));   // glue and a slow thaw: 100%, held at 90%
        assert!(close(walked(0.75, 1.0, 1.0), full * 0.1));
    }

    #[test]
    fn tied_up_glue_goes_on_into_what_pops_out_and_a_blanket_adds_damage_to_glued_blimps() {
        let mut g = Game::default();
        g.money = 1_000_000;
        let id = g.place(Kind::Glue, spot(&g, Kind::Glue)).unwrap();
        g.upgrade(id, 2);
        g.upgrade(id, 2);
        assert!(g.cats[0].eff.x.carry && !g.cats[0].eff.x.amp);
        let mut b = Bloon::new(bloons::RAINBOW, 5.0, false, None);
        (b.glue, b.glue_t, b.glue_carry) = (0.5, 5.0, true);
        g.bloons.push(b);
        g.payer = 0;
        g.hit(0, 23, Dmg::Purrfect);   // a Rainbow's shell: the rest of it comes out as kids
        g.bloons.append(&mut g.born);
        let glued = g.bloons.iter().filter(|b| b.alive && b.glue_t > 0.0).count();
        assert!(glued >= 2, "every bloon that came out should still be glued: {glued}");
        let mut g = Game::default();
        g.money = 1_000_000;
        let id = g.place(Kind::Glue, spot(&g, Kind::Glue)).unwrap();
        for _ in 0..3 {
            g.upgrade(id, 3);
        }
        g.upgrade(id, 3);
        assert!(g.cats[0].eff.x.amp);
        let mut b = Bloon::new(bloons::FISH, 5.0, false, None);
        (b.glue, b.glue_t, b.glue_amp) = (0.5, 5.0, true);
        g.bloons.push(b);
        let (before, mut plain) = (g.bloons[0].hp, Bloon::new(bloons::FISH, 5.0, false, None));
        g.payer = 0;
        g.hit(0, 100, Dmg::Purrfect);
        let lost = before - g.bloons[0].hp;
        g.bloons.push({ plain.glue_t = 0.0; plain });
        let plain_before = g.bloons[1].hp;
        g.hit(1, 100, Dmg::Purrfect);
        let plain_lost = plain_before - g.bloons[1].hp;
        assert_eq!(plain_lost, 100);
        assert_eq!(lost, 123);
    }

    #[test]
    fn headings_follow_the_arrows() {
        let g = Game::default();
        for i in 0..g.pts.len() - 1 {
            let h = g.heading(i as f32 + 0.9);
            let (dx, dy) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][h as usize];
            assert!((g.pts[i].0 + dx - g.pts[i + 1].0).abs() < 0.01 && (g.pts[i].1 + dy - g.pts[i + 1].1).abs() < 0.01, "cell {i}");
        }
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
        // Fortune Cookie sees them.
        let id = g.place(Kind::Sniper, spot(&g, Kind::Sniper)).unwrap();
        assert!(g.upgrade(id, 2));
        assert_eq!(g.play_round().lives_lost, 0);
    }

    #[test]
    fn fortified_and_fish_blimp_money() {
        let one = |b: &str| Round {
            number: 1,
            groups: vec![rounds::Group { items: rounds::parse_bloons(b).unwrap(), count: 1, gap_s: 0.0, turn_s: 0.0, delay_s: 0.0 }],
        };
        // Escaping: a fortified Red costs its 24 hits.
        let mut g = Game::default();
        g.rounds = vec![one("Fortified Red")];
        assert_eq!(g.play_round().lives_lost, 24);
        // Popped: a fortified Rainbow still pays $1 a layer, a Red Fish Blimp's shell only $1.
        for (name, cash) in [("Fortified Rainbow", 67), ("Red Fish Blimp", 671)] {
            let mut g = Game::default();
            g.money = 1_000_000;
            g.rounds = vec![one(name)];
            // Super is Physical and White shrugs that off, so Mages share the work.
            for n in 0..24 {
                let k = if n % 2 == 0 { Kind::Super } else { Kind::Mage };
                let id = g.place(k, spot(&g, k)).unwrap();
                for _ in 0..4 {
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

    #[test]
    fn hissy_fit_tack_cats_pop_white() {
        // Physical can't touch White; from path 1 tier 3 the Tack Cat is Purr-fect.
        let lost = |tier: usize| {
            let mut g = Game::default();
            g.rounds = vec![Round {
                number: 1,
                groups: vec![rounds::Group { items: rounds::parse_bloons("White").unwrap(), count: 3, gap_s: 1.0, turn_s: 1.0, delay_s: 0.0 }],
            }];
            g.money = 1_000_000;
            for _ in 0..6 {
                let id = g.place(Kind::Tack, spot(&g, Kind::Tack)).unwrap();
                for _ in 0..tier {
                    g.upgrade(id, 1);
                }
            }
            g.play_round().lives_lost
        };
        assert_eq!(lost(2), 3 * 8);
        assert_eq!((lost(3), lost(4)), (0, 0));
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    fn steps_a_round_and_saves() {
        let mut g = Game::default();
        g.record = true;
        let id = g.place(Kind::Dart, GridPos::new(2, 2)).or_else(|| {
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

    #[test]
    fn a_saved_cat_on_the_path_is_refunded() {
        // one Cafe on the entrance, one on the grass in the corner
        let at = Game::default().map.route[0];
        let g = Game::from_save(&format!("EFTD2|3|100|2323|4:{}:{}:0:0:0:0:625;4:0:0:0:0:0:0:625", at.x, at.y)).expect("loads");
        assert_eq!((g.cats.len(), g.money), (1, 725));
    }

    /// The circle shown while placing a cat is the reach it really has once it's there.
    #[test]
    fn placing_shows_the_reach_a_cafe_gives() {
        let mut g = Game::default();
        g.money = 1_000_000;
        g.place(Kind::Cafe, GridPos::new(10, 8)).unwrap();
        let mut helped = 0;
        for k in [Kind::Dart, Kind::Mage, Kind::Super] {
            for y in 0..g.map.height {
                for x in 0..g.map.width {
                    let at = GridPos::new(x, y);
                    if !g.can_place(k, at) {
                        continue;
                    }
                    let shown = g.reach_at(k, at);
                    let id = g.place(k, at).unwrap();
                    assert_eq!(shown, g.cats.iter().find(|c| c.id == id).unwrap().eff.range);
                    helped += (shown > g.data.eff(k, [0; 3]).range) as u32;
                    g.sell(id);
                }
            }
        }
        assert!(helped > 0);
    }

    /// The fire Tack Cat hits every bloon in its circle, up to its Pierce, wherever they are; the plain one needs them in its eight lines.
    #[test]
    fn the_fire_tack_cat_hits_all_round() {
        for (n, tiers) in [(3usize, [3u8, 0, 0]), (10, [3, 0, 0]), (10, [4, 0, 0])] {
            let mut g = Game::default();
            g.money = 1_000_000;
            let at = GridPos::new(10, 8);
            let id = g.place(Kind::Tack, at).unwrap();
            assert!((0..tiers[0]).all(|_| g.upgrade(id, 1)));
            let e = g.cats[0].eff.clone();
            let c = g.cats[0].centre(1);
            let d = (0..1500).map(|i| i as f32 * 0.1).find(|&d| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) < e.range - 0.3 }).unwrap();
            g.start_round();
            g.spawns.clear();
            g.bloons = (0..n).map(|_| Bloon::new(6, d, false, None)).collect();   // all in one direction
            g.tick();
            let hit = g.bloons.iter().filter(|b| b.t < 6 || !b.alive).count();
            assert_eq!(hit, n.min(e.pierce as usize), "{tiers:?}");
        }
    }

    /// Cats attack bloons they can't pop: nothing happens to the bloon, and the shot is used up.
    #[test]
    fn immune_bloons_are_attacked_and_shrug_it_off() {
        for (k, t) in [(Kind::Dart, bloons::WHITE), (Kind::Mage, bloons::BLACK), (Kind::Cannon, bloons::BLACK), (Kind::Sniper, bloons::WHITE)] {
            let mut g = Game::default();
            g.money = 1_000_000;
            g.record = true;
            let (at, d) = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y)))
                .filter(|&p| g.can_place(k, p))
                .find_map(|p| (4..60).map(|d| d as f32).find(|&d| { let q = g.pos(d); (q.0 - p.x as f32 - 0.5).hypot(q.1 - p.y as f32 - 0.5) < 1.2 }).map(|d| (p, d))).unwrap();
            g.place(k, at).unwrap();
            g.start_round();
            g.spawns.clear();
            g.bloons = vec![Bloon::new(t, d, false, None)];
            g.fx.clear();
            g.tick();
            assert!(g.fx.iter().any(|f| f.kind != FX_TINK), "{k:?} should attack");
            assert!(g.fx.iter().any(|f| f.kind == FX_TINK && f.who as usize == t), "{k:?} should tink");
            assert_eq!((g.bloons.len(), g.bloons[0].t, g.cats[0].dealt), (1, t, 0), "{k:?}");
        }
        // A dart that meets a White first (1 pierce) doesn't reach the Red behind it.
        let mut g = Game::default();
        g.money = 1_000_000;
        let e = g.data.eff(Kind::Dart, [0; 3]);
        g.place(Kind::Dart, (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).find(|&p| g.can_place(Kind::Dart, p)).unwrap()).unwrap();
        g.bloons = vec![Bloon::new(bloons::WHITE, 5.0, false, None), Bloon::new(0, 4.9, false, None)];
        let pos: Vec<(f32, f32)> = g.bloons.iter().map(|b| g.pos(b.d)).collect();
        g.payer = 0;
        g.volley(&e, &pos, 0, 1, 1.0);
        assert!(g.bloons.iter().all(|b| b.alive));
        g.volley(&e, &pos, 0, 2, 1.0);
        assert!(g.bloons[0].alive && !g.bloons[1].alive);
    }

    #[test]
    fn cafe_income_is_paid_after_the_round() {
        let mut g = Game::default();
        g.money = 100000;
        let at = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).find(|&p| g.can_place(Kind::Cafe, p)).unwrap();
        let id = g.place(Kind::Cafe, at).unwrap();
        let c = g.cats.iter().position(|c| c.id == id).unwrap();
        g.cats[c].bought = [0, 0, 1];
        g.refresh();
        let before = g.money;
        g.start_round();
        for _ in 0..100000 {
            if !g.live { break; }
            g.step();
        }
        assert_eq!(g.money - before, cats::INCOME_1 as u64 + crate::game::round_bonus(1));
        assert_eq!(g.cats[c].made, cats::INCOME_1 as u64);
    }

    /// The number shown above a Cat Cafe is exactly the extra money it brought in.
    #[test]
    fn cafe_shows_what_it_made() {
        let play = |tiers: u8| {
            let mut g = Game::default();
            g.money = 10_000_000;
            let c = GridPos::new(10, 8);
            let id = g.place(Kind::Cafe, c).unwrap();
            let near = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y)))
                .find(|&p| g.can_place(Kind::Mage, p) && (p.x - c.x).abs() + (p.y - c.y).abs() == 1).unwrap();
            g.place(Kind::Mage, near).unwrap();
            for _ in 0..tiers {
                assert!(g.upgrade(id, 3));
            }
            g.round = 9;
            let before = g.money;
            g.play_round();
            let made = g.cats.iter().find(|c| c.id == id).unwrap().made;
            (g.money - before, made)
        };
        let (plain, none) = play(0);
        assert_eq!(none, 0);
        for t in 1..=4 {
            let (all, made) = play(t);
            assert_eq!(all - plain, made, "tier {t}");
            assert!(made >= cats::INCOME_1 as u64 + if t >= 3 { 1 } else { 0 });
        }
    }

    /// A Cat Cafe with these upgrades beside the track, and a spot (in cells along it) in the middle of its circle and one far outside.
    fn cafe_by_the_track(b: [u8; 3]) -> (Game, f32, f32) {
        let mut g = Game::default();
        g.money = 1_000_000;
        g.place(Kind::Cafe, super::tests::spot(&g, Kind::Cafe)).unwrap();
        g.cats[0].bought = b;
        g.refresh();
        let c = g.cats[0].centre(1);
        let far = |d: f32| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) };
        let ds: Vec<f32> = (10..(g.len as usize - 10) * 4).map(|i| i as f32 / 4.0).collect();
        let near = ds.iter().copied().min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
        let out = ds.iter().copied().max_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
        (g, near, out)
    }

    /// Path 2 (the owner's design): in the circle a bloon's ability stops working, and it is back once the bloon is out.
    #[test]
    fn cafe_switches_off_what_bloons_can_do() {
        // Lightning: normal speed inside, 2.3 times that outside.
        let (mut g, near, out) = cafe_by_the_track([0, 3, 0]);
        let moved = |g: &mut Game, d: f32| {
            let mut b = Bloon::new(0, d, true, Some(2));
            b.lightning = true;
            g.bloons = vec![b];
            g.tick();
            let was = g.bloons[0].d;
            g.tick();
            (g.bloons[0].d - was) / DT / bloons::speed(0)
        };
        assert!((moved(&mut g, near) - 1.0).abs() < 0.02);
        // Regrow and Camo: nothing grows back, and a cat that can't see Camo can hit it.
        let e = g.data.eff(Kind::Dart, [0; 3]);
        assert!(g.can_attack(&e, &g.bloons[0]));
        let t = g.bloons[0].regrow_t;
        g.tick();
        assert_eq!(g.bloons[0].regrow_t, t);
        assert!((moved(&mut g, out) - LIGHTNING).abs() < 0.02);
        assert!(!g.can_attack(&e, &g.bloons[0]));
        assert!(g.bloons[0].regrow_t > 0.0);
    }

    #[test]
    fn can_opener_takes_the_casing_off_inside_only() {
        let (mut g, near, out) = cafe_by_the_track([0, 4, 0]);
        let fish = bloons::FISH;
        let put = |g: &mut Game, d: f32| {
            let mut b = Bloon::new(fish, d, false, None);
            b.fortified = true;
            b.armour = rounds::fortified(fish);
            g.bloons = vec![b];
            g.tick();
        };
        let own = bloons::hits(fish);
        // Inside, the hits go straight to the blimp, and the casing is still there when it leaves.
        put(&mut g, near);
        g.hit(0, own - 1, Dmg::Purrfect);
        assert_eq!((g.bloons[0].t, g.bloons[0].hp, g.bloons[0].armour), (fish, 1, 230));
        g.bloons[0].d = out;
        g.tick();
        g.hit(0, 230, Dmg::Purrfect);
        assert_eq!((g.bloons[0].t, g.bloons[0].hp, g.bloons[0].armour), (fish, 1, 0));
        // Inside, its own hits are all it takes.
        put(&mut g, near);
        g.hit(0, own, Dmg::Purrfect);
        assert_ne!(g.bloons[0].t, fish);
        // Outside, that only takes the casing off.
        put(&mut g, out);
        g.hit(0, own, Dmg::Purrfect);
        assert_eq!((g.bloons[0].t, g.bloons[0].hp, g.bloons[0].armour), (fish, own, 0));
    }

    /// Moneymaker counts the layers popped in its circle, whoever pops them, and only those.
    #[test]
    fn moneymaker_pays_inside_only() {
        for (inside, pay) in [(true, 2), (false, 1)] {
            let (mut g, near, out) = cafe_by_the_track([0, 0, 3]);
            g.bloons = vec![Bloon::new(1, if inside { near } else { out }, false, None)];
            g.tick();
            let before = g.money;
            g.hit(0, 2, Dmg::Purrfect);
            assert_eq!(g.money - before, 2 * pay);
        }
    }

    /// S&Purr 500 (the owner's design, 28 Dec): each Cafe has its own savings: at most 2323 in a round, 6.7% interest rounded down, and as much out as she likes.
    #[test]
    fn savings_accounts() {
        let mut g = Game::default();
        g.money = 5_000_000;
        for _ in 0..3 {
            g.place(Kind::Cafe, super::tests::spot(&g, Kind::Cafe)).unwrap();
        }
        let ids: Vec<u32> = g.cats.iter().map(|c| c.id).collect();
        let (a, b, plain) = (ids[0], ids[1], ids[2]);
        assert!(!g.deposit(a, 1), "no savings without the upgrade");
        g.cats[0].bought = [0, 0, 4];
        g.cats[1].bought = [0, 0, 4];
        g.refresh();
        g.money = 10_000;
        assert!(!g.deposit(plain, 1) && !g.deposit(a, 0) && !g.deposit(a, 2324));
        assert!(g.deposit(a, 2000) && !g.deposit(a, 324) && g.deposit(a, 323) && !g.deposit(a, 1));
        // The other Cafe has a limit and savings of its own.
        assert!(g.deposit(b, 1000) && !g.withdraw(b, 1001));
        assert_eq!((g.money, g.cats[0].saved, g.cats[1].saved), (6677, 2323, 1000));
        // What went in this round can come out and go back in.
        assert!(g.withdraw(a, 23) && !g.deposit(a, 24) && g.deposit(a, 23));
        g.start_round();
        g.spawns.clear();
        g.step();
        assert!(!g.live);
        // 6.7% of 2323 is 155.6; the money in hand earns nothing.
        assert_eq!((g.cats[0].saved, g.cats[1].saved, g.money), (2323 + 155, 1067, 6677 + round_bonus(1) + 2 * cats::INCOME_1 as u64));
        assert_eq!((g.can_deposit(a), g.can_deposit(b)), (2323, 2323), "a new round, a new limit");
        // They are in the save, and come back.
        assert!(g.deposit(a, 100));
        let h = Game::from_save(&g.save_text()).unwrap();
        assert_eq!((h.cats[0].saved, h.cats[0].deposited, h.cats[1].saved, h.money, h.save_text()), (2578, 100, 1067, g.money, g.save_text()));
        // Out, all of it; and selling a Cafe gives its savings back too.
        let before = g.money;
        assert!(!g.withdraw(a, 2579) && g.withdraw(a, 2578));
        assert_eq!(g.money, before + 2578);
        let spent = g.cats[1].spent as u64;
        g.sell(b);
        assert_eq!(g.money, before + 2578 + 1067 + spent);
    }

    /// The V.I.Purr is the cat that popped the most, the first one bought if two are level, and the counts are in the save.
    #[test]
    fn the_star_of_the_game() {
        let mut g = Game::default();
        g.money = 5_000_000;
        assert!(g.star().is_none());
        for k in [Kind::Dart, Kind::Mage, Kind::Tack] {
            g.place(k, super::tests::spot(&g, k)).unwrap();
        }
        assert!(g.star().is_none() && g.save_text().split('|').count() == 5);
        (g.cats[1].dealt, g.cats[2].dealt) = (48213, 48213);
        assert_eq!(g.star().unwrap().kind, Kind::Mage);
        g.cats[2].dealt += 1;
        let h = Game::from_save(&g.save_text()).unwrap();
        assert_eq!((h.star().unwrap().kind, h.star().unwrap().dealt, h.save_text()), (Kind::Tack, 48214, g.save_text()));
        let (id, old) = (g.cats[2].id, g.save_text().rsplit_once('|').unwrap().0.to_string());
        g.sell(id);
        assert_eq!(g.star().unwrap().kind, Kind::Mage, "a sold cat is out");
        assert!(Game::from_save(&old).unwrap().star().is_none(), "an older save starts counting from nothing");
    }

    /// Savings stop at 99999 (the owner's rule, 28 Dec): interest and deposits only fill them up to it, and taking some out makes them earn again.
    #[test]
    fn savings_stop_at_five_digits() {
        let mut g = Game::default();
        g.money = 5_000_000;
        g.place(Kind::Cafe, super::tests::spot(&g, Kind::Cafe)).unwrap();
        g.cats[0].bought = [0, 0, 4];
        g.refresh();
        let a = g.cats[0].id;
        let end = |g: &mut Game| {
            g.start_round();
            g.spawns.clear();
            g.step();
        };
        let mut rounds = 0;
        while g.cats[0].saved < cats::SAVINGS_MAX {
            assert!(g.deposit(a, g.can_deposit(a)));
            end(&mut g);
            rounds += 1;
        }
        assert_eq!((g.cats[0].saved, rounds), (99_999, 21));
        assert!(g.can_deposit(a) == 0 && !g.deposit(a, 1));
        end(&mut g);
        assert_eq!(g.cats[0].saved, 99_999);
        assert!(g.withdraw(a, 10) && !g.deposit(a, 11) && g.deposit(a, 4));
        end(&mut g);
        assert_eq!(g.cats[0].saved, 99_999);
        assert!(g.withdraw(a, 50_000));
        end(&mut g);
        assert_eq!(g.cats[0].saved, 49_999 + 3_349);
        // Selling stops there too, so what is over it is lost unless it is taken out first.
        g.cats[0].spent = 35_025;
        g.cats[0].saved = 99_999;
        let (before, mut h) = (g.money, g.clone());
        assert!(g.sell(a));
        assert_eq!(g.money, before + 99_999);
        assert!(h.withdraw(a, 99_999) && h.sell(a));
        assert_eq!(h.money, before + 99_999 + 35_025);
    }

    /// Path 1 (the owner's design, 28 Dec): each full Cafe adds half of the cat's own speed, with no limit; Black and White count once, and damage never changes.
    #[test]
    fn cafe_speed_adds_up() {
        let mut g = Game::default();
        g.money = 5_000_000;
        let c = super::tests::spot(&g, Kind::Super);
        g.place(Kind::Super, c).unwrap();
        g.cats[0].bought = [0, 4, 0];
        g.refresh();
        let own = g.data.eff(Kind::Super, [0, 4, 0]);
        for n in 1..=6 {
            let at = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y)))
                .find(|&p| touches((p.x as f32 + 0.5, p.y as f32 + 0.5), 2.0, c, 1.0) && g.can_place(Kind::Cafe, p)).unwrap();
            let id = g.place(Kind::Cafe, at).unwrap();
            g.cats.iter_mut().find(|c| c.id == id).unwrap().bought = [4, 0, 0];
            g.refresh();
            let e = &g.cats[0].eff;
            assert!((e.aps / own.aps - (1.0 + 0.5 * n as f32)).abs() < 0.001, "{n} Cafes: {}", e.aps);
            assert_eq!((e.damage, e.dmg, e.range), (own.damage, Dmg::Purrfect, own.range + CAFE_RANGE));
        }
        // It really attacks that often: 80 times a second, more than there are steps.
        let c = g.cats[0].centre(1);
        let d = (0..(g.len * 10.0) as usize).map(|i| i as f32 / 10.0).find(|&d| { let p = g.pos(d); (p.0 - c.0).hypot(p.1 - c.1) < 3.0 }).unwrap();
        let pos = vec![g.pos(d)];
        let was = g.cats[0].count;
        for _ in 0..(1.0 / DT).round() as usize {
            g.bloons = vec![Bloon::new(bloons::RAINBOW, d, false, None)];
            g.act(0, &pos);
        }
        let n = (g.cats[0].count - was) as i64;
        assert!((n - (own.aps * 4.0) as i64).abs() <= 3, "{n} attacks in a second");
    }

    /// "Close" is gone: an older save's Close becomes First, and its Strong stays Strong.
    #[test]
    fn sniper_cookie_starts_on_strong() {
        let mut g = Game::default();
        g.money = 1_000_000;
        for k in [Kind::Dart, Kind::Sniper, Kind::Super] {
            let id = g.place(k, super::tests::spot(&g, k)).unwrap();
            let c = g.cats.iter().find(|c| c.id == id).unwrap();
            assert_eq!(TARGETS[c.target as usize], if k == Kind::Sniper { "Strong" } else { "First" });
        }
        // a cookie the player put on First stays there after loading
        g.cats.iter_mut().for_each(|c| c.target = 0);
        assert!(Game::from_save(&g.save_text()).unwrap().cats.iter().all(|c| c.target == 0));
    }

    #[test]
    fn targets_in_older_saves() {
        let mut g = Game::default();
        g.money = 10_000;
        let at = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).find(|&p| g.can_place(Kind::Mage, p)).unwrap();
        g.place(Kind::Mage, at).unwrap();
        for (saved, name) in [(0, "First"), (1, "Last"), (2, "First"), (3, "Strong")] {
            let paid = g.data.base[Kind::Mage.i()].cost;
            let text = g.save_text().replace(&format!(":0:{paid}"), &format!(":{saved}:{paid}"));
            let back = Game::from_save(&text).unwrap();
            assert_eq!(TARGETS[back.cats[0].target as usize], name);
            assert_eq!(Game::from_save(&back.save_text()).unwrap().cats[0].target, back.cats[0].target);
        }
    }
}

/// Only Ninja Cat's Susanoo has a blast among the cats that throw volleys.
#[cfg(test)]
mod wiki_tests {
    use super::*;

    #[test]
    fn the_wiki_road_goes_once_round_every_cat_and_each_can_pop_a_red_bloon() {
        for k in Kind::ALL {
            let mut g = Game::wiki(k);
            assert_eq!(g.cats.len(), 1, "{k:?} stands in the middle");
            assert!(g.wiki && g.live);
            if k == Kind::Cafe {
                continue;
            }
            for _i in 0..4 {
                g.wiki_send(rounds::Item { tier: 0, camo: false, regrow: false, lightning: false, fortified: false }, _i);
            }
            for _ in 0..(30 * 40) {
                g.step();
            }
            let dealt = g.cats[0].dealt;
            assert!(dealt > 0 || matches!(k, Kind::Glue | Kind::Ice), "{k:?} popped nothing (dealt {dealt})");
            assert!(g.live, "the wiki's round never ends");
        }
    }

    #[test]
    fn a_bloon_stops_where_its_road_ends_in_front_of_the_cat() {
        for k in [Kind::Cafe, Kind::Dart] {
            let mut g = Game::wiki(k);
            let it = rounds::Item { tier: 9, camo: false, regrow: false, lightning: false, fortified: true };
            for side in 0..4 { g.wiki_send(it, side); }
            if k == Kind::Dart { g.cats[0].target = 0; }
            for _ in 0..30 * 60 { if k == Kind::Cafe { g.step(); } else { break; } }
            if k == Kind::Cafe {
                assert_eq!(g.bloons.len(), 4, "nothing leaves");
                for b in &g.bloons {
                    let end = g.arms.iter().find(|a| b.d >= a.0 && b.d < a.1 + 1.0).unwrap().1 + 0.5;
                    assert!((b.d - end).abs() < 0.01, "stopped at {} of {end}", b.d);
                }
            }
        }
    }

    #[test]
    fn upgrades_cost_nothing_keep_the_rule_and_reset_takes_them_all_back() {
        let mut g = Game::wiki(Kind::Dart);
        assert!((0..4).all(|_| g.wiki_up(1)) && !g.wiki_up(1), "tier 4 is the top");
        assert!(g.wiki_up(2) && g.wiki_up(2) && !g.wiki_up(2), "the others stop at tier 2");
        assert_eq!((g.cats[0].bought, g.money), ([4, 2, 0], 1 << 30), "nothing was spent");
        let strong = g.cats[0].eff.clone();
        g.wiki_reset();
        assert!(g.cats[0].bought == [0; 3] && g.cats[0].eff != strong);
    }

    #[test]
    fn bloons_that_cant_be_popped_dont_pile_up_for_ever() {
        let mut g = Game::wiki(Kind::Cafe);
        for n in 0..400 {
            g.wiki_send(rounds::Item { tier: n % 10, camo: false, regrow: false, lightning: false, fortified: false }, n % 4);
            g.step();
        }
        assert_eq!(g.bloons.len(), 4 * WIKI_ROAD_MAX);
        for a in &g.arms {
            assert_eq!(g.bloons.iter().filter(|b| b.d >= a.0 && b.d < a.1 + 1.0).count(), WIKI_ROAD_MAX);
        }
    }

    /// A cat that pushes bloons back (Super Cat's paths 2 and 3 here) must not push one on to the road before its own.
    #[test]
    fn a_bloon_that_is_pushed_back_stays_on_its_own_road() {
        for side in 0..4 {
            let mut g = Game::wiki(Kind::Super);
            assert!([2, 2, 2, 2, 3, 3].iter().all(|&p| g.wiki_up(p)));   // the longest reach, the fastest shots and the push
            g.wiki_send(rounds::Item { tier: bloons::FISH + 9, camo: false, regrow: false, lightning: false, fortified: false }, side);
            g.bloons[0].t = bloons::RAINBOW;
            g.bloons[0].hp = 100_000;
            let a = g.arms[side];
            for _ in 0..30 * 30 {
                g.step();
                assert!(g.bloons.iter().all(|b| b.d >= a.0 + 0.5 && b.d < a.1 + 1.0), "side {side}: {}", g.bloons[0].d);
            }
        }
    }
}
