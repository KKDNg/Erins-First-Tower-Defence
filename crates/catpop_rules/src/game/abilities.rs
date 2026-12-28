//! The ten abilities (the owner's design, 28 Dec): one tier 4 of each cat gives a button in the left panel. One tap uses one cat,
//! and its cooldown runs only during a round. They work on every kind of bloon, Camo and Fish Blimps too, unless their notes say otherwise.
use super::*;

/// The path whose tier 4 has the ability, and its cooldown in seconds, in the shop's order.
pub const ABILITY: [(u8, f32); 10] = [
    (1, 45.0),  // Juggernaut Hairball: rolls straight across the map, from left to right, along the rows its cat is on, and flattens every ordinary bloon it touches
    (1, 120.0),  // Full Moon Surge: washes every bloon back along the path
    (3, 90.0),  // The V Word: every cat attacks twice as fast for a while
    (2, 45.0),  // Blimp Buster: takes three quarters off the strongest bloon
    (3, 45.0),  // Accept All Cookies: every Sniper Cookie shoots every bloon once
    (1, 120.0),  // Nine Lives: nine lives for each cat on the map
    (3, 60.0),  // Weighted Blanket: every bloon loses its special powers for good
    (1, 60.0),  // Mahapadma: time stops
    (3, 60.0),  // Amaterasu: a wall of black flames beside the cat for the rest of the round
    (1, 120.0),  // Solar Flare: naps, then pops every ordinary bloon and halves every Fish Blimp
];
/// A hairball crosses the map in this many seconds; half its height, in cells.
const HAIRBALL_S: f32 = 4.0;
pub const HAIRBALL_R: f32 = 2.5;
const SURGE: f32 = 10.0;
const SURGE_S: f32 = 1.0;
const PANIC_S: f32 = 10.0;
const NINE: i64 = 9;
const STOP_S: f32 = 5.0;
const STOP_BLIMP_S: f32 = 2.5;
/// Amaterasu: a burning bloon, and everything inside it, takes 1 damage this often until it is gone (his number).
const BLACK_S: f32 = 2.3;
const NAP_S: f32 = 3.0;

/// What the abilities are doing in the round being played.
#[derive(Debug, Clone, Default)]
pub struct Doing {
    /// Hairballs rolling across the map: where their middle is, and whose.
    pub balls: Vec<((f32, f32), u32)>,
    /// How much further the wave still pushes, in cells.
    pub wave: f32,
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
            c.kind == k && has_ability(c) && c.wait <= 0.0 && (k != Kind::Ninja || self.beside(c.at).is_some_and(|w| self.doing.walls.iter().all(|x| x.0 != w)))
        })
    }

    /// For the panel: how many of this cat have the ability, how many are ready, and the shortest wait of the rest.
    pub fn ability(&self, k: Kind) -> (usize, usize, f32) {
        let mine = || self.cats.iter().filter(|c| c.kind == k && has_ability(c));
        let wait = mine().map(|c| c.wait).filter(|&w| w > 0.0).fold(f32::INFINITY, f32::min);
        (mine().count(), mine().filter(|c| c.wait <= 0.0).count(), if wait.is_finite() { wait } else { 0.0 })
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
            Kind::Dart => self.doing.balls.push(((-HAIRBALL_R, self.cats[ci].centre(2).1), id)),
            Kind::Mage => self.doing.wave = SURGE,
            Kind::Tack => self.doing.panic = PANIC_S,
            Kind::Cannon => {
                let left = |b: &Bloon| if bloons::is_fish(b.t) { b.hp + b.armour } else { bloons::layers(b.t) - bloons::hits(b.t) + b.hp + b.armour };
                let strength = |b: &Bloon| bloons::layers(b.t) - bloons::hits(b.t) + b.hp + b.armour;
                let Some(i) = (0..self.bloons.len()).max_by_key(|&i| strength(&self.bloons[i])) else { return false };
                let p = self.pos(self.bloons[i].d);
                self.show(FX_ABILITY, k, p);
                self.damage(i, (left(&self.bloons[i]) * 3).div_ceil(4), Dmg::Purrfect);
            }
            Kind::Sniper => {
                let n = self.bloons.len();
                for c in 0..self.cats.len() {
                    if self.cats[c].kind != Kind::Sniper {
                        continue;
                    }
                    self.payer = c;
                    let e = self.cats[c].eff.damage;
                    for i in 0..n {
                        if self.bloons[i].alive {
                            self.hit(i, e, Dmg::Purrfect);
                        }
                    }
                }
            }
            Kind::Cafe => {
                let n = NINE * self.cats.len() as i64;
                self.lives += n;
                self.start.0 += n;
            }
            Kind::Glue => {
                for b in &mut self.bloons {
                    (b.camo, b.regrow_to, b.lightning, b.fortified, b.armour) = (false, None, false, false, 0);
                }
            }
            Kind::Ice => {
                self.doing.stop = STOP_S;
                for b in &mut self.bloons {
                    b.stop = b.stop.max(if bloons::is_fish(b.t) { STOP_BLIMP_S } else { STOP_S });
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

    fn show(&mut self, kind: u8, k: Kind, p: (f32, f32)) {
        if self.record {
            self.fx.push(Fx { kind, who: k.i() as u8, x0: p.0, y0: p.1, x1: 0.0, y1: 0.0 });
        }
    }

    /// Pop an ordinary bloon and everything inside it, paid like any other pop.
    fn flatten(&mut self, i: usize) {
        let b = &self.bloons[i];
        let mine = bloons::layers(b.t) - if b.fortified { 0 } else { bloons::hits(b.t) - b.hp };
        let pays = if b.t <= b.lowest { mine } else { bloons::layers(b.lowest) };   // layers that grew back pay nothing
        let (t, p, by) = (b.t, self.pos(b.d), self.payer);
        self.cats[by].dealt += (mine + b.armour) as u64;
        self.pay(i, pays);
        self.bloons[i].alive = false;
        if self.record {
            self.fx.push(Fx { kind: FX_POP, who: t as u8, x0: p.0, y0: p.1, x1: 0.0, y1: 0.0 });
        }
    }

    /// The end of Solar Flare's nap.
    pub(super) fn flare(&mut self, ci: usize) {
        self.payer = ci;
        let c = self.cats[ci].centre(1);
        self.show(FX_ABILITY, Kind::Super, c);
        for i in 0..self.bloons.len() {
            if !self.bloons[i].alive {
                continue;
            }
            if bloons::is_fish(self.bloons[i].t) {
                let n = (self.bloons[i].hp + self.bloons[i].armour).div_ceil(2);
                self.damage(i, n, Dmg::Purrfect);
            } else {
                self.flatten(i);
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
        if self.doing.wave > 0.0 {
            let push = (SURGE / SURGE_S * DT).min(self.doing.wave);
            self.doing.wave -= push;
            self.bloons.iter_mut().for_each(|b| b.d = (b.d - push).max(0.0));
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
            let x = x + (self.map.width as f32 + 2.0 * HAIRBALL_R) / HAIRBALL_S * DT;
            self.doing.balls[n].0.0 = x;
            let Ok(c) = self.cats.binary_search_by_key(&by, |c| c.id) else { continue };
            self.payer = c;
            for i in 0..self.bloons.len() {
                let b = &self.bloons[i];
                let p = self.pos(b.d);
                if b.alive && !bloons::is_fish(b.t) && (p.0 - x).hypot(p.1 - y) <= HAIRBALL_R + 0.3 {
                    self.flatten(i);
                }
            }
        }
        let end = self.map.width as f32 + HAIRBALL_R;
        self.doing.balls.retain(|b| b.0.0 < end);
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
        if !self.live || self.bloons.is_empty() {
            return;
        }
        let far = self.bloons.iter().map(|b| b.d).fold(0.0, f32::max) / self.len;
        let small = self.bloons.iter().filter(|b| !bloons::is_fish(b.t)).map(|b| b.d).fold(0.0, f32::max) / self.len;
        let fish = self.bloons.iter().any(|b| bloons::is_fish(b.t));
        let special = self.bloons.iter().filter(|b| b.camo || b.regrow_to.is_some() || b.lightning || b.fortified).count();
        for (k, when) in [
            (Kind::Ninja, true), (Kind::Cafe, true), (Kind::Glue, special > 0 && self.spawns.is_empty()), (Kind::Cannon, fish && far > 0.2),
            (Kind::Sniper, far > 0.5), (Kind::Tack, far > 0.5), (Kind::Dart, small > 0.7), (Kind::Super, far > 0.75), (Kind::Mage, far > 0.85), (Kind::Ice, far > 0.9),
        ] {
            if when {
                self.use_ability(k);
            }
        }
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
    fn hairball_flattens_ordinary_bloons_only() {
        // Standing still, one of each beside the cat's rows, and a Red far above or below them.
        let mut g = play(Kind::Dart, &[]);
        let y = g.cats[0].centre(2).1;
        let at = |far: bool| (0..g.pts.len()).map(|i| i as f32 + 0.5).find(|&d| { let off = (g.pos(d).1 - y).abs(); if far { off > 4.0 } else { off < 1.5 } }).unwrap();
        let (near, far) = (at(false), at(true));
        g.bloons = [("Rainbow", near), ("Red", near), ("Red Fish Blimp", near), ("Red", far)].iter().map(|&(n, d)| { let mut b = Bloon::new(bloons::by_name(n).unwrap(), d, false, None); b.stop = 99.0; b }).collect();
        g.cats[0].eff.aps = 0.0;
        let cash = g.money;
        g.use_ability(Kind::Dart);
        run(&mut g, 4.1);
        assert!(g.bloons.len() == 2 && g.bloons.iter().any(|b| b.hp == 230) && g.doing.balls.is_empty(), "{:?}", g.bloons);
        assert_eq!((g.money - cash, g.cats[0].dealt), (68, 68));
    }

    #[test]
    fn surge_blanket_and_stopped_time() {
        let mut g = play(Kind::Mage, &[("Red Fish Blimp", 60.0), ("Red", 5.0)]);
        g.cats[0].eff.aps = 0.0;
        g.use_ability(Kind::Mage);
        run(&mut g, 1.0);
        assert!((g.bloons[0].d - 52.25).abs() < 0.2 && g.bloons[1].d < 1.0, "{:?}", g.bloons);
        let mut g = play(Kind::Glue, &[("Red Fish Blimp", 60.0)]);
        (g.bloons[0].fortified, g.bloons[0].armour, g.bloons[0].camo, g.bloons[0].lightning) = (true, 230, true, true);
        g.use_ability(Kind::Glue);
        assert!((g.bloons[0].fortified, g.bloons[0].armour, g.bloons[0].camo, g.bloons[0].lightning) == (false, 0, false, false));
        let mut g = play(Kind::Ice, &[("Red Fish Blimp", 60.0), ("Black", 70.0)]);
        g.cats[0].eff.aps = 0.0;
        g.use_ability(Kind::Ice);
        run(&mut g, 2.4);
        assert_eq!((g.bloons[0].d, g.bloons[1].d), (60.0, 70.0));
        run(&mut g, 2.5);
        assert!(g.bloons[0].d > 64.0 && g.bloons[1].d == 70.0);
        run(&mut g, 1.0);
        assert!(g.bloons[1].d > 72.0);
    }

    #[test]
    fn black_flames_last_the_round_and_never_add_up() {
        let mut g = play(Kind::Ninja, &[("Red Fish Blimp", 8.0), ("White", 8.0)]);
        g.cats[0].eff.aps = 0.0;
        g.cats[0].eff.x.amaterasu = false;
        g.use_ability(Kind::Ninja);
        assert_eq!(g.doing.walls, [(9, g.cats[0].id)]);
        run(&mut g, 24.0);
        // The White and the seven layers inside it are gone, one every 2.3 s; the blimp has lost ten.
        assert_eq!((g.bloons.len(), g.bloons[0].hp), (1, 220));
        g.doing.walls.push((g.bloons[0].d as usize + 1, 99));
        run(&mut g, 2.3);
        assert_eq!(g.bloons[0].hp, 219, "a second wall does nothing to it");
        g.bloons.clear();
        g.step();
        assert!(g.doing.walls.is_empty(), "gone with the round");
    }

    #[test]
    fn the_big_hits() {
        let mut g = play(Kind::Cannon, &[("Red Fish Blimp", 60.0), ("Orange Fish Blimp", 50.0), ("Red", 99.0)]);
        g.use_ability(Kind::Cannon);
        assert_eq!((g.bloons[0].hp, g.bloons[1].hp), (230, 230 - 173));
        let mut g = play(Kind::Super, &[("Rainbow", 60.0), ("Red Fish Blimp", 50.0)]);
        g.use_ability(Kind::Super);
        run(&mut g, 2.9);
        assert!(g.bloons.len() == 2 && g.bloons[1].hp == 230, "still asleep");
        g.cats[0].eff.aps = 0.0;
        run(&mut g, 0.2);
        assert_eq!((g.bloons.len(), g.bloons[0].hp), (1, 115));
        let mut g = play(Kind::Sniper, &[("Black", 60.0), ("Red Fish Blimp", 50.0), ("Red", 9.0)]);
        g.use_ability(Kind::Sniper);
        assert_eq!((g.bloons[1].hp, g.bloons.len()), (228, 2), "2 damage each, so the Red is gone");
        let mut g = play(Kind::Tack, &[("Rainbow Fish Blimp", 60.0)]);
        g.use_ability(Kind::Tack);
        run(&mut g, 9.0);
        assert!(g.doing.panic > 0.9 && g.doing.panic < 1.1);
    }
}
