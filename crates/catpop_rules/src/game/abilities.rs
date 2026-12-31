//! The ten abilities (the owner's design, 28 Dec): one tier 4 of each cat gives a button in the left panel. One tap uses one cat,
//! and its cooldown runs only during a round. They work on every kind of bloon, Camo and Fish Blimps too, unless their notes say otherwise.
use super::*;

/// The path whose tier 4 has the ability, and its cooldown in seconds, in the shop's order.
pub const ABILITY: [(u8, f32); 10] = [
    (1, 90.0),  // Juggernaut Hairball: as tall as the map, rolls across it from right to left and hits every ordinary bloon it passes for 23
    (1, 60.0),  // Full Moon Surge: a wave crosses the map from right to left; bloons it reaches ride it where left is backwards, and stand still where it isn't, until it is gone
    (3, 120.0),  // The V Word: every cat attacks twice as fast for a while
    (2, 45.0),  // Blimp Buster: the cat launches a tuna at the first, last or strongest Fish Blimp (its Target); it takes three bites, 230 damage together, and the last one splashes the Fish Blimps close by for 230 each
    (3, 45.0),  // Accept All Cookies: every Sniper Cookie shoots every bloon once
    (1, 90.0),  // Nine Lives: nine lives for each cat on the map
    (3, 30.0),  // Weighted Blanket: sweeps the map from right to left, and what it passes loses its special powers for good
    (1, 120.0),  // Mahapadma: freezes everything on the map, Fish Blimps too, for 2.3 s
    (3, 30.0),  // Amaterasu: a wall of black flames beside the cat for the rest of the round
    (1, 120.0),  // Solar Flare: naps, then hits every bloon on the map for 230
];
/// What a hairball does to every ordinary bloon it passes (his number, 31 Dec): a Rainbow's whole shell, so a Fortified one survives with half.
const HAIRBALL_HIT: u32 = 23;
/// A hairball crosses the map in this many seconds. It is as tall as the map.
const HAIRBALL_S: f32 = 2.3;
/// Seconds the wave and the blanket take from the right edge to the left.
const SURGE_S: f32 = 2.3;
const BLANKET_S: f32 = 2.3;
/// The tuna's speed, in cells a second.
const TUNA: f32 = 11.5;
/// What its three bites do together, and what the splash does to every other Fish Blimp it reaches (his number, 30 Dec): a whole shell without a casing.
const TUNA_HIT: u32 = 230;
/// Seconds between its bites, and how far the splash of the last one reaches, in cells.
pub const BITE_S: f32 = 0.23;
pub const SPLASH: f32 = 2.3;
/// Accept All Cookies: seconds of aiming before every cookie shoots.
pub const AIM_S: f32 = 2.3;
const PANIC_S: f32 = 23.0;
/// The V Word: how many times as fast every cat attacks while it lasts.
pub const PANIC_X: f32 = 2.3;
const NINE: i64 = 9;
const STOP_S: f32 = 2.3;
/// Amaterasu: a burning bloon, and everything inside it, takes 1 damage this often until it is gone (his number).
const BLACK_S: f32 = 1.0;
const NAP_S: f32 = 2.3;
/// What Solar Flare does to everything on the map when its nap ends (his number, 31 Dec): a Rainbow's shell ten times over: every bloon takes 230; one that can't take that much with everything inside is deleted whole, and a Fish Blimp only loses its shell.
const FLARE_HIT: u32 = 230;

/// Where a tuna is, which way it flies, whose it is; then its bites so far, seconds to the next one, and what they still have to take.
#[derive(Debug, Clone, Copy)]
pub struct Tuna {
    pub at: (f32, f32),
    pub dir: (f32, f32),
    by: u32,
    pub bites: u32,
    pub next: f32,
    left: u32,
}

/// What the abilities are doing in the round being played.
#[derive(Debug, Clone, Default)]
pub struct Doing {
    /// Hairballs rolling across the map: where their middle is, and whose.
    pub balls: Vec<((f32, f32), u32)>,
    /// Waves and blankets on their way from right to left: where the front is.
    pub waves: Vec<f32>,
    pub blankets: Vec<f32>,
    /// Tunas in the air or at their meal.
    pub tunas: Vec<Tuna>,
    /// Seconds until the cookies shoot, one for each tap.
    pub aims: Vec<f32>,
    /// Seconds of panic left.
    pub panic: f32,
    /// Seconds time still stands still.
    pub stop: f32,
    /// Walls of black flames: the cell of the path, and whose.
    pub walls: Vec<(usize, u32)>,
}

pub fn has_ability(c: &Cat) -> bool {
    c.bought[ABILITY[c.kind.i()].0 as usize - 1] >= 4
}

impl Game {
    /// The first cell of the path beside a cat's own cell, as the bloons meet it.
    fn beside(&self, at: GridPos) -> Option<usize> {
        self.map.route.iter().position(|p| (p.x - at.x).abs() + (p.y - at.y).abs() == 1)
    }

    /// The cat the next tap would use: one that is ready, and for a Ninja Cat one beside a piece of path that isn't burning yet.
    fn next_up(&self, k: Kind) -> Option<usize> {
        self.cats.iter().position(|c| {
            c.kind == k && has_ability(c) && c.wait <= 0.0 && (k != Kind::Cannon || self.bloons.iter().any(|b| bloons::is_fish(b.t))) && (k != Kind::Ninja || self.beside(c.at).is_some_and(|w| self.doing.walls.iter().all(|x| x.0 != w)))
        })
    }

    /// For the panel: how many of this cat have the ability, how many are ready, and the shortest wait of the rest.
    pub fn ability(&self, k: Kind) -> (usize, usize, f32) {
        let mine = || self.cats.iter().filter(|c| c.kind == k && has_ability(c));
        let wait = mine().map(|c| c.wait).filter(|&w| w > 0.0).fold(f32::INFINITY, f32::min);
        (mine().count(), mine().filter(|c| c.wait <= 0.0).count(), if wait.is_finite() { wait } else { 0.0 })
    }

    /// Whether a tap would do something right now.
    pub fn can_use_ability(&self, k: Kind) -> bool {
        self.live && self.next_up(k).is_some()
    }

    /// Use one. Only during a round; false if none is ready.
    pub fn use_ability(&mut self, k: Kind) -> bool {
        if !self.live {
            return false;
        }
        let Some(ci) = self.next_up(k) else { return false };
        self.payer = ci;
        let id = self.cats[ci].id;
        match k {
            Kind::Dart => {
                let r = self.map.height as f32 / 2.0;
                self.doing.balls.push(((self.map.width as f32 + r, r), id));
            }
            Kind::Mage => self.doing.waves.push(self.map.width as f32),
            Kind::Tack => self.doing.panic = PANIC_S,
            Kind::Cannon => {
                let at = self.cats[ci].centre(1);
                self.doing.tunas.push(Tuna { at, dir: (1.0, 0.0), by: id, bites: 0, next: 0.0, left: 0 });
            }
            Kind::Sniper => self.doing.aims.push(AIM_S),
            Kind::Cafe => {
                let n = NINE * self.cats.len() as i64;
                self.lives += n;
                self.start.0 += n;
            }
            Kind::Glue => self.doing.blankets.push(self.map.width as f32),
            Kind::Ice => {
                self.doing.stop = STOP_S;
                for b in &mut self.bloons {
                    (b.frozen, b.brittle) = (b.frozen.max(STOP_S), true);
                }
            }
            Kind::Ninja => {
                let w = self.beside(self.cats[ci].at).unwrap();
                self.doing.walls.push((w, id));
            }
            Kind::Super => self.cats[ci].nap = NAP_S,
        }
        self.cats[ci].wait = ABILITY[k.i()].1;
        // What a tap popped is cleared away, and what came out of it joins the rest, as at the end of a step.
        self.bloons.retain(|b| b.alive);
        self.bloons.append(&mut self.born);
        true
    }

    /// Tunas fly at the Fish Blimp their cat's Target means (first, last or strongest), follow it, and hold on to it for three bites.
    fn fly_tunas(&mut self) {
        for mut t in std::mem::take(&mut self.doing.tunas) {
            let Ok(c) = self.cats.binary_search_by_key(&t.by, |c| c.id) else {
                self.bloons.iter_mut().filter(|b| b.bitten == t.by).for_each(|b| b.bitten = 0);
                continue;
            };
            self.payer = c;
            if t.bites > 0 {
                let meal = (0..self.bloons.len()).find(|&i| self.bloons[i].alive && self.bloons[i].bitten == t.by);
                let Some(i) = meal else {
                    self.splash(t.at, None);   // something else popped it: the tuna falls back with its splash
                    continue;
                };
                t.at = self.pos(self.bloons[i].d);
                t.next -= DT;
                if t.next <= 0.0 {
                    self.bite(&mut t, i);
                }
                if t.bites < 3 {
                    self.doing.tunas.push(t);
                }
                continue;
            }
            let fish = (0..self.bloons.len()).filter(|&i| self.bloons[i].alive && bloons::is_fish(self.bloons[i].t));
            let far = |i: &usize| self.bloons[*i].d;
            let Some(i) = (match self.cats[c].target {
                1 => fish.min_by(|a, b| far(a).total_cmp(&far(b))),
                2 => fish.max_by(|a, b| self.bloons[*a].t.cmp(&self.bloons[*b].t).then(far(a).total_cmp(&far(b)))),
                _ => fish.max_by(|a, b| far(a).total_cmp(&far(b))),
            }) else {
                self.cats[c].wait = 0.0;   // the last one popped while it was in the air: she can throw it again
                continue;
            };
            let p = self.pos(self.bloons[i].d);
            let (dx, dy) = (p.0 - t.at.0, p.1 - t.at.1);
            let (far, go) = (dx.hypot(dy).max(0.001), TUNA * DT);
            if far <= go + 0.3 {
                t.at = p;
                t.left = TUNA_HIT;
                self.bloons[i].bitten = t.by;
                self.bite(&mut t, i);
            } else {
                (t.at, t.dir) = ((t.at.0 + dx / far * go, t.at.1 + dy / far * go), (dx / far, dy / far));
            }
            self.doing.tunas.push(t);
        }
    }

    /// One bite of three; the last one makes the splash.
    fn bite(&mut self, t: &mut Tuna, i: usize) {
        let n = t.left.div_ceil(3 - t.bites);
        t.left -= n;
        t.bites += 1;
        t.next = BITE_S;
        self.damage(i, n, Dmg::Purrfect);
        if t.bites == 3 {
            self.bloons[i].bitten = 0;
            self.splash(t.at, Some(i));
        } else if self.record {
            self.fx.push(Fx { kind: FX_ABILITY, who: Kind::Cannon.i() as u8, x0: t.at.0, y0: t.at.1, x1: t.bites as f32, y1: 0.0 });
        }
    }

    /// The splash does as much to every other Fish Blimp close by as the bites did to the first.
    fn splash(&mut self, at: (f32, f32), meal: Option<usize>) {
        if self.record {
            self.fx.push(Fx { kind: FX_ABILITY, who: Kind::Cannon.i() as u8, x0: at.0, y0: at.1, x1: 3.0, y1: 0.0 });
        }
        for i in 0..self.bloons.len() {
            let (b, p) = (&self.bloons[i], self.pos(self.bloons[i].d));
            if b.alive && Some(i) != meal && bloons::is_fish(b.t) && (p.0 - at.0).hypot(p.1 - at.1) <= SPLASH {
                self.damage(i, TUNA_HIT, Dmg::Purrfect);
            }
        }
    }

    fn show(&mut self, kind: u8, k: Kind, p: (f32, f32)) {
        if self.record {
            self.fx.push(Fx { kind, who: k.i() as u8, x0: p.0, y0: p.1, x1: 0.0, y1: 0.0 });
        }
    }

    /// The end of Solar Flare's nap.
    pub(super) fn flare(&mut self, ci: usize) {
        self.payer = ci;
        let c = self.cats[ci].centre(1);
        self.show(FX_ABILITY, Kind::Super, c);
        // Everything on the map takes 230. A bloon that can't take that much, with everything inside it, is deleted whole; one that can
        // (a Fish Blimp with its Rainbows) only loses its own shell, and what is inside stays (his answers, 31 Dec, 6:54 and 6:58 pm).
        for i in 0..self.bloons.len() {
            if !self.bloons[i].alive {
                continue;
            }
            let b = &self.bloons[i];
            if bloons::total_hits(b.t) + b.armour <= FLARE_HIT {
                self.erase(i);
            } else {
                self.damage(i, FLARE_HIT, Dmg::Purrfect);
            }
        }
    }

    /// Hit a bloon until it and everything that comes out of it is gone, paid like any other pop.
    fn erase(&mut self, i: usize) {
        let before = self.born.len();
        let mut work = vec![i];
        while let Some(j) = work.pop() {
            while self.bloons[j].alive {
                self.damage(j, FLARE_HIT, Dmg::Purrfect);
                let kids = self.born.split_off(before);
                for k in kids {
                    work.push(self.bloons.len());
                    self.bloons.push(k);
                }
            }
        }
    }

    /// One step of everything the abilities have going, before the cats act.
    pub(super) fn abilities(&mut self) {
        // Cooldowns, those of cats that were sold included.
        self.cats.iter_mut().for_each(|c| c.wait = (c.wait - DT).max(0.0));
        self.owed.iter_mut().for_each(|o| o.1 -= DT);
        self.owed.retain(|o| o.1 > 0.0);
        self.doing.panic = (self.doing.panic - DT).max(0.0);
        self.doing.stop = (self.doing.stop - DT).max(0.0);
        // The wave: whatever its front has reached rides along where going left is going backwards, and otherwise stands still until it is gone.
        let wide = self.map.width as f32;
        self.doing.waves.iter_mut().for_each(|x| *x -= wide / SURGE_S * DT);
        self.doing.waves.retain(|&x| x > 0.0);
        for i in 0..self.bloons.len() {
            let mut d = self.bloons[i].d;
            let mut held = false;
            for &front in &self.doing.waves {
                if self.pos(d).0 < front {
                    continue;
                }
                held = true;
                while d > 0.55 && self.pos(d).0 > front && self.pos(d - 0.05).0 < self.pos(d).0 - 0.01 {
                    d -= 0.05;
                }
            }
            // What was caught by a wave stays caught while there is one, also when its front has gone past.
            let b = &mut self.bloons[i];
            (b.d, b.held) = (d, held || b.held && !self.doing.waves.is_empty());
        }
        self.doing.blankets.iter_mut().for_each(|x| *x -= wide / BLANKET_S * DT);
        for i in 0..self.bloons.len() {
            let x = self.pos(self.bloons[i].d).0;
            if self.doing.blankets.iter().any(|&front| x >= front) {
                let b = &mut self.bloons[i];
                (b.camo, b.regrow_to, b.lightning, b.fortified, b.armour) = (false, None, false, false, 0);
            }
        }
        self.doing.blankets.retain(|&x| x > 0.0);
        self.fly_tunas();
        self.doing.aims.iter_mut().for_each(|t| *t -= DT);
        let shoot = self.doing.aims.iter().filter(|&&t| t <= 0.0).count();
        self.doing.aims.retain(|&t| t > 0.0);
        for _ in 0..shoot {
            self.show(FX_ABILITY, Kind::Sniper, (0.0, 0.0));
            for c in (0..self.cats.len()).filter(|&c| self.cats[c].kind == Kind::Sniper).collect::<Vec<_>>() {
                self.payer = c;
                for i in 0..self.bloons.len() {
                    if self.bloons[i].alive {
                        self.hit(i, self.cats[c].eff.damage, Dmg::Purrfect);
                    }
                }
            }
        }
        // Black flames: whatever is on a burning cell catches fire, once and for good.
        for w in 0..self.doing.walls.len() {
            let (cell, by) = self.doing.walls[w];
            for b in self.bloons.iter_mut().filter(|b| b.black_by == 0 && (b.d - 0.5 - cell as f32).abs() <= 0.5) {
                (b.black_by, b.black_cd) = (by, BLACK_S);
            }
        }
        for i in 0..self.bloons.len() {
            let b = &mut self.bloons[i];
            if !b.alive || b.black_by == 0 {
                continue;
            }
            b.black_cd -= DT;
            if b.black_cd > 0.0 {
                continue;
            }
            b.black_cd += BLACK_S;
            let by = b.black_by;
            // Paid to the cat that lit it; once that cat is sold, its flames do nothing more, like every other burn.
            if let Ok(c) = self.cats.binary_search_by_key(&by, |c| c.id) {
                self.payer = c;
                self.damage(i, 1, Dmg::Purrfect);
            }
        }
        for n in 0..self.doing.balls.len() {
            let ((x, y), by) = self.doing.balls[n];
            let x = x - (wide + 2.0 * y) / HAIRBALL_S * DT;   // y, the middle of the map, is also its half height
            self.doing.balls[n].0.0 = x;
            let Ok(c) = self.cats.binary_search_by_key(&by, |c| c.id) else { continue };
            self.payer = c;
            for i in 0..self.bloons.len() {
                let b = &self.bloons[i];
                let p = self.pos(b.d);
                let bit = 1u64 << (by & 63);
                if b.alive && !bloons::is_fish(b.t) && b.rolled & bit == 0 && (p.0 - x).hypot(p.1 - y) <= y + 0.3 {
                    let before = self.bloons[i].t;
                    self.bloons[i].rolled |= bit;
                    self.damage(i, HAIRBALL_HIT, Dmg::Purrfect);   // once to each bloon it passes, and to what comes out of it while it is still over it
                    if self.bloons[i].alive && self.bloons[i].t != before {
                        self.bloons[i].rolled &= !bit;   // a new bloon came out of the shell: it gets its own hit on the next step
                    }
                }
            }
        }
        self.doing.balls.retain(|b| b.0.0 > -b.0.1);
        self.scratch.sorted = false;
    }

    /// Selling gives everything back, so a cooldown stays with the kind of cat: the next one to get the ability takes it over.
    /// Otherwise selling a used cat and buying it again would skip the wait.
    pub(super) fn owe(&mut self, i: usize) {
        if has_ability(&self.cats[i]) && self.cats[i].wait > 0.0 {
            self.owed.push((self.cats[i].kind, self.cats[i].wait));
        }
    }
    pub(super) fn take_owed(&mut self, id: u32) {
        let i = self.cats.iter().position(|c| c.id == id).unwrap();
        let k = self.cats[i].kind;
        if let Some(n) = (0..self.owed.len()).filter(|&n| self.owed[n].0 == k).max_by(|&a, &b| self.owed[a].1.total_cmp(&self.owed[b].1)) {
            self.cats[i].wait = self.owed.swap_remove(n).1;
        }
    }

    /// The cooldowns as text: one for each cat, then `+kind:seconds` for each that a sold cat left behind. Empty if nothing is waiting.
    pub(super) fn waits_text(&self) -> String {
        if self.owed.is_empty() && self.cats.iter().all(|c| c.wait <= 0.0) {
            return String::new();
        }
        let s = |w: f32| if w > 0.0 { format!("{w:.1}") } else { "0".into() };
        self.cats.iter().map(|c| s(c.wait)).collect::<Vec<_>>().join(";") + &self.owed.iter().map(|o| format!("+{}:{}", o.0.i(), s(o.1))).collect::<String>()
    }
    pub(super) fn read_waits(text: &str) -> (Vec<f32>, Vec<(Kind, f32)>) {
        let mut parts = text.split('+');
        let waits = parts.next().unwrap_or("").split(';').map(|w| w.parse().unwrap_or(0.0)).collect();
        let owed = parts.filter_map(|o| { let (k, w) = o.split_once(':')?; Some((*Kind::ALL.get(k.parse::<usize>().ok()?)?, w.parse().ok()?)) }).collect();
        (waits, owed)
    }

    /// A simple player, for the tests: uses each ability about when a person would.
    pub fn use_abilities(&mut self) {
        for k in Kind::ALL {
            if ability_reach(self, k) {
                self.use_ability(k);
            }
        }
    }
}

/// Whether a person would use this ability about now, for the tests.
pub fn ability_reach(g: &Game, k: Kind) -> bool {
    if !g.live || g.bloons.is_empty() {
        return false;
    }
    let far = g.bloons.iter().map(|b| b.d).fold(0.0, f32::max) / g.len;
    let small = g.bloons.iter().filter(|b| !bloons::is_fish(b.t)).map(|b| b.d).fold(0.0, f32::max) / g.len;
    match k {
        Kind::Ninja | Kind::Cafe => true,
        Kind::Glue => g.spawns.is_empty() && g.bloons.iter().any(|b| b.camo || b.regrow_to.is_some() || b.lightning || b.fortified),
        Kind::Cannon => far > 0.2 && g.bloons.iter().any(|b| bloons::is_fish(b.t)),
        Kind::Sniper | Kind::Tack => far > 0.5,
        Kind::Dart => small > 0.7,
        Kind::Super => far > 0.75,
        Kind::Mage => far > 0.85,
        Kind::Ice => far > 0.9,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game in round 1 with nothing coming but these bloons, and one cat of this kind that has its ability.
    fn play(k: Kind, bs: &[(&str, f32)]) -> Game {
        let mut g = Game::default();
        g.money = 1_000_000;
        let at = if k == Kind::Ninja { (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).find(|&p| g.can_place(k, p) && g.beside(p) == Some(9)).unwrap() } else { super::super::tests::spot(&g, k) };
        let id = g.place(k, at).unwrap();
        for _ in 0..4 {
            assert!(g.upgrade(id, ABILITY[k.i()].0));
        }
        g.start_round();
        g.spawns.clear();
        g.bloons = bs.iter().map(|&(n, d)| Bloon::new(bloons::by_name(n).unwrap(), d, false, None)).collect();
        g
    }
    fn run(g: &mut Game, s: f32) {
        for _ in 0..(s / DT).round() as usize {
            g.step();
        }
    }

    #[test]
    fn the_button_and_its_cooldown() {
        let mut g = play(Kind::Cafe, &[("Rainbow Fish Blimp", 5.0)]);
        assert_eq!(g.ability(Kind::Cafe), (1, 1, 0.0));
        let was = g.lives;
        assert!(g.use_ability(Kind::Cafe) && !g.use_ability(Kind::Cafe) && !g.use_ability(Kind::Ice));
        assert_eq!(g.lives, was + 9, "nine lives for the one cat on the map, over 2323 too");
        let full = ABILITY[Kind::Cafe.i()].1;
        run(&mut g, 10.0);
        assert!((g.ability(Kind::Cafe).2 - (full - 10.0)).abs() < 0.1);
        // Between rounds it stands still, and it is in the save.
        g.bloons.clear();
        g.step();
        let left = g.ability(Kind::Cafe).2;
        assert!(!g.live && left > 10.0 && !g.use_ability(Kind::Cafe));
        let h = Game::from_save(&g.save_text()).unwrap();
        assert!((h.ability(Kind::Cafe).2 - left).abs() < 0.06 && h.save_text() == g.save_text());
        // Selling it and buying it again doesn't skip the wait.
        let (id, at) = (g.cats[0].id, g.cats[0].at);
        g.sell(id);
        let mut g = Game::from_save(&g.save_text()).unwrap();
        let id = g.place(Kind::Cafe, at).unwrap();
        for _ in 0..4 {
            g.upgrade(id, 1);
        }
        assert!(g.ability(Kind::Cafe).1 == 0 && (g.ability(Kind::Cafe).2 - left).abs() < 0.2);
    }

    #[test]
    fn hairball_hits_ordinary_bloons_once_for_23() {
        // Standing still all along the path, so in every row of the map.
        let mut g = play(Kind::Dart, &[]);
        let n = g.len as usize;
        g.bloons = (0..n).map(|i| { let mut b = Bloon::new(if i == 40 { bloons::by_name("Red Fish Blimp").unwrap() } else { 0 }, i as f32 + 0.5, false, None); b.frozen = 99.0; b }).collect();
        g.cats[0].eff.aps = 0.0;
        let cash = g.money;
        g.use_ability(Kind::Dart);
        run(&mut g, 1.1);
        assert!(g.bloons.len() > 20 && g.bloons.iter().all(|b| b.t > 0 || g.pos(b.d).0 < 26.0), "it comes from the right");
        run(&mut g, 1.4);
        assert!(g.bloons.len() == 1 && g.bloons[0].hp == 230 && g.doing.balls.is_empty(), "{:?}", g.bloons);
        assert_eq!((g.money - cash, g.cats[0].dealt), (n as u64 - 1, n as u64 - 1));
    }

    #[test]
    fn the_hairball_hits_each_bloon_once_for_23() {
        let mut g = play(Kind::Dart, &[]);
        g.cats[0].eff.aps = 0.0;
        let rainbow = bloons::by_name("Rainbow").unwrap();
        let mut plain = Bloon::new(rainbow, 20.5, false, None);
        let mut strong = Bloon::new(rainbow, 22.5, false, None);
        (strong.fortified, strong.armour) = (true, 23);
        (plain.frozen, strong.frozen) = (99.0, 99.0);
        g.bloons = vec![plain, strong];
        g.use_ability(Kind::Dart);
        run(&mut g, 8.0);
        assert!(g.doing.balls.is_empty());
        assert_eq!(g.bloons.len(), 1, "the plain Rainbow is gone: {:?}", g.bloons);
        assert_eq!((g.bloons[0].armour, g.bloons[0].hp), (0, 23), "the Fortified one lost its casing, once, and nothing more");
    }

    #[test]
    fn the_wave_pushes_left_only_where_left_is_back() {
        let mut g = play(Kind::Mage, &[]);
        g.cats[0].eff.aps = 0.0;
        let find = |ways: [u8; 2]| (4..g.len as usize - 5).map(|i| i as f32 + 0.5).find(|&d| g.heading(d) == ways[0] && g.heading(d + 1.0) == ways[0] && g.heading(d - 2.0) == ways[1]).unwrap();
        let (right, down, left) = (find([0, 0]), find([1, 1]), find([2, 2]));
        let red = bloons::by_name("Rainbow Fish Blimp").unwrap();   // a quarter of a cell a second
        g.bloons = [right, down, left].iter().map(|&d| Bloon::new(red, d, false, None)).collect();
        g.use_ability(Kind::Mage);
        run(&mut g, 2.2);
        let d: Vec<f32> = g.bloons.iter().map(|b| b.d).collect();
        assert!(d[0] < right - 1.5 && g.heading(d[0]) != 2, "{d:?} {right}");
        for (now, was) in [(d[1], down), (d[2], left)] {
            let caught = (1.0 - g.pos(was).0 / g.map.width as f32) * SURGE_S * 0.25;
            assert!(now >= was && now - was < caught + 0.1, "stands still once it is caught: {now} {was}");
        }
        run(&mut g, 2.0);
        assert!(g.bloons[1].d > d[1] + 0.4 && !g.bloons[1].held, "and goes on when the wave is gone");
    }

    #[test]
    fn blanket_and_stopped_time() {
        let mut g = play(Kind::Glue, &[("Red Fish Blimp", 60.0)]);
        g.cats[0].eff.aps = 0.0;
        (g.bloons[0].fortified, g.bloons[0].armour, g.bloons[0].camo, g.bloons[0].lightning) = (true, 230, true, true);
        g.use_ability(Kind::Glue);
        run(&mut g, 0.3);
        assert!(g.bloons[0].camo, "it hasn't come that far yet");
        run(&mut g, 2.2);
        assert!((g.bloons[0].fortified, g.bloons[0].armour, g.bloons[0].camo, g.bloons[0].lightning) == (false, 0, false, false) && g.doing.blankets.is_empty());
        let mut g = play(Kind::Ice, &[("Red Fish Blimp", 60.0), ("Black", 70.0)]);
        g.cats[0].eff.aps = 0.0;
        g.use_ability(Kind::Ice);
        run(&mut g, 2.25);
        assert_eq!((g.bloons[0].d, g.bloons[1].d), (60.0, 70.0), "everything stands still for 2.3 seconds, Fish Blimps too");
        run(&mut g, 1.0);
        assert!(g.bloons[0].d > 61.5);
        assert!(g.bloons[1].d > 73.0);
    }

    #[test]
    fn black_flames_last_the_round_and_never_add_up() {
        let mut g = play(Kind::Ninja, &[("Red Fish Blimp", 8.0), ("White", 8.0)]);
        g.cats[0].eff.aps = 0.0;
        g.cats[0].eff.x.amaterasu = false;
        g.use_ability(Kind::Ninja);
        assert_eq!(g.doing.walls, [(9, g.cats[0].id)]);
        run(&mut g, 10.8);
        // The White and the seven layers inside it are gone, one every second; the blimp has lost ten.
        assert_eq!((g.bloons.len(), g.bloons[0].hp), (1, 220));
        g.doing.walls.push((g.bloons[0].d as usize + 1, 99));
        run(&mut g, 1.0);
        assert_eq!(g.bloons[0].hp, 219, "a second wall does nothing to it");
        g.bloons.clear();
        g.step();
        assert!(g.doing.walls.is_empty(), "gone with the round");
    }

    #[test]
    fn the_big_hits() {
        // The tuna goes for the first, the last or the strongest Fish Blimp, as the cat's Target says, and never for anything else.
        let shells = |g: &Game| g.bloons.iter().filter(|b| bloons::is_fish(b.t)).map(|b| b.hp + b.armour).collect::<Vec<_>>();
        for (target, left) in [(0u8, 1usize), (1, 1), (2, 2)] {
            let mut g = play(Kind::Cannon, &[("Red Fish Blimp", 60.0), ("Orange Fish Blimp", 50.0), ("Red Fish Blimp", 40.0), ("Red", 99.0)]);
            g.cats[0].eff.aps = 0.0;
            g.cats[0].target = target;
            assert!(g.use_ability(Kind::Cannon));
            run(&mut g, 4.0);
            let far = g.bloons.iter().filter(|b| bloons::is_fish(b.t)).map(|b| b.d).fold(0.0, f32::max);
            assert!(shells(&g).iter().all(|&h| h == 230) && shells(&g).len() >= left && (target != 0 || far < 60.0), "{target}: one shell gone, the others whole");
        }
        // Three bites of a Fortified one, 230 in all, and 230 more to each Fish Blimp the splash reaches.
        let mut g = play(Kind::Cannon, &[("Red Fish Blimp", 60.0), ("Red Fish Blimp", 58.0), ("Red Fish Blimp", 40.0), ("Red", 59.0)]);
        g.cats[0].eff.aps = 0.0;
        for i in 0..2 {
            (g.bloons[i].fortified, g.bloons[i].armour) = (true, 230);
        }
        g.use_ability(Kind::Cannon);
        let mut seen = vec![460];
        for _ in 0..(4.0 / DT) as usize {
            g.step();
            if shells(&g)[0] != *seen.last().unwrap() {
                seen.push(shells(&g)[0]);
            }
        }
        assert_eq!(seen, [460, 383, 306, 230], "three bites");
        assert_eq!((shells(&g), g.bloons.len()), (vec![230, 230, 230], 4));
        assert!(g.doing.tunas.is_empty() && g.bloons.iter().all(|b| b.bitten == 0));
        // Two ordinary ones side by side both pop.
        let mut g = play(Kind::Cannon, &[("Red Fish Blimp", 60.0), ("Red Fish Blimp", 58.0)]);
        g.cats[0].eff.aps = 0.0;
        g.use_ability(Kind::Cannon);
        run(&mut g, 4.0);
        assert!(shells(&g).is_empty() && g.doing.tunas.is_empty());
        let mut g = play(Kind::Cannon, &[("Red", 99.0)]);
        assert!(!g.can_use_ability(Kind::Cannon) && !g.use_ability(Kind::Cannon), "no Fish Blimp, no tuna");
        let mut g = play(Kind::Super, &[("Rainbow", 60.0), ("Red Fish Blimp", 50.0)]);
        g.use_ability(Kind::Super);
        run(&mut g, 2.2);
        assert!(g.bloons.len() == 2 && g.bloons[1].hp == 230, "still asleep");
        g.cats[0].eff.aps = 0.0;
        run(&mut g, 0.2);
        assert!(g.bloons.len() == 10 && g.bloons.iter().all(|b| b.t == bloons::RAINBOW), "the Rainbow is deleted whole; the Fish Blimp loses its shell and its ten Rainbows stay {:?}", g.bloons.iter().map(|b| b.t).collect::<Vec<_>>());
        let mut g = play(Kind::Sniper, &[("Black", 60.0), ("Red Fish Blimp", 50.0), ("Red", 9.0)]);
        g.cats[0].eff.aps = 0.0;
        g.use_ability(Kind::Sniper);
        run(&mut g, 2.0);
        assert_eq!(g.bloons.len(), 3, "still aiming");
        run(&mut g, 0.5);
        assert_eq!((g.bloons[1].hp, g.bloons.len()), (228, 2), "2 damage each, so the Red is gone");
        let mut g = play(Kind::Tack, &[("Rainbow Fish Blimp", 60.0)]);
        g.use_ability(Kind::Tack);
        run(&mut g, 22.0);
        assert!(g.doing.panic > 0.9 && g.doing.panic < 1.1);
    }
}
