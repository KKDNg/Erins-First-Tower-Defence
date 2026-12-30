//! One kind of cat, searched as widely as time allows (his request, 25 Dec: "try every possible team"). No Cat Cafes (his request, 27 Dec).
//!   plan Dart            plays the 100 rounds with that cat alone and says where lives go
//!   plan Dart cafe       lets it build Cat Cafes too, as the tests did before 27 Dec
//!   plan Dart limit      with endless money: which rounds can't be held because the map is full
//!   plan Dart p=100,250,...  with these twelve upgrade prices;  climb=3000 searches longer;  show lists the teams
//!   plan Dart save=100   also prints the game as it stands before round 100 (or the round it loses), as the page saves it (`SAVE ...`)
//!   plan Dart all=1.3    with its shop price and its upgrade prices times 1.3 exactly, to find where it stops winning (28 Dec); shop=1.25 ups=2 scale the two apart
//!   plan Dart x=1.2      with its upgrade prices times 1.2 (on the price steps), before changing them for real
//! Selling gives everything back, so each round is a fresh question: which team for the money there is loses the fewest lives?
//! For a round that no known team holds it tries every build, then Cat Cafes in many numbers, builds and places, every pair of the best
//! builds, both useful targets, and then changes the best team cat by cat. Money the team doesn't need goes to Cat Cafes that earn.
use catpop_core::GridPos;
use catpop_rules::{game::{refresh_cats, round_bonus, touches, Cat}, Game, Kind};

type B = [u8; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape { nc: usize, cb: B, a: B, b: B, mix: u8, m: usize, target: u8 }

struct Lab { g: Game, k: Kind, cells: Vec<GridPos>, spots: Vec<GridPos>, seen: Vec<Vec<f32>>, evals: u64, cafe: bool, rng: std::cell::Cell<u64> }
#[derive(Clone)]
struct Team { cats: Vec<Cat>, cost: u64 }
/// Lives lost, hits left on what got through, money popped.
#[derive(Clone, Copy, Debug)]
struct Res { lives: i64, hp: i64, cash: u64 }
impl Res { fn score(&self) -> i64 { self.lives * 100 + self.hp } }

const CAFE_BUILDS: [B; 4] = [[4, 2, 0], [2, 4, 0], [4, 2, 2], [2, 2, 2]];

impl Lab {
    fn new(k: Kind) -> Lab {
        let g = Game::default();
        let all = |k: Kind| -> Vec<GridPos> { (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).filter(|&p| g.can_place(k, p)).collect() };
        let (cells, spots) = (all(Kind::Cafe), all(k));
        let h = g.tile(k) as f32 / 2.0;
        // how much of the track each spot sees, for every half cell of range up to 7
        let seen = (0..15).map(|r| spots.iter().map(|s| {
            let c = (s.x as f32 + h, s.y as f32 + h);
            if k == Kind::Sniper { 1.0 } else { g.pts.iter().filter(|p| (p.0 - c.0).hypot(p.1 - c.1) <= r as f32 / 2.0).count() as f32 }
        }).collect()).collect();
        Lab { g, k, cells, spots, seen, evals: 0, cafe: false, rng: std::cell::Cell::new(88172645463325252) }
    }
    fn rnd(&self, n: usize) -> usize { let mut x = self.rng.get(); x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.rng.set(x); (x % n as u64) as usize }
    /// What a cat with this build costs; `off`: under a Cat Cafe with Bulk Buying.
    fn price(&self, k: Kind, b: B, off: bool) -> u64 {
        let cut = |p: u32, yes: bool| if yes { (p as f32 * 0.9).round() as u64 } else { p as u64 };
        let mut c = cut(self.g.data.base(k).cost as u32, off);
        for p in 1..=3u8 { for t in 1..=b[p as usize - 1] { c += cut(self.g.data.up(k, p, t).unwrap().cost as u32, off && t <= 3); } }
        c
    }
    fn cat(&self, id: u32, k: Kind, at: GridPos, b: B, target: u8) -> Cat {
        let mut c = Cat::fresh(id, k, at, self.g.data.eff(k, b), 0);
        c.bought = b; c.target = target; c
    }
    fn cost(&self, cats: &[Cat]) -> u64 {
        let n = self.g.tile(self.k) as f32;
        let bulk: Vec<_> = cats.iter().filter(|c| c.kind == Kind::Cafe && c.bought[2] >= 2).map(|c| (c.centre(1), self.g.data.eff(Kind::Cafe, c.bought).range)).collect();
        cats.iter().map(|c| self.price(c.kind, c.bought, c.kind != Kind::Cafe && bulk.iter().any(|b| touches(b.0, b.1, c.at, n)))).sum()
    }
    fn overlap(&self, a: (Kind, GridPos), b: (Kind, GridPos)) -> bool {
        let (m, n) = (self.g.tile(a.0), self.g.tile(b.0));
        a.1.x < b.1.x + n && b.1.x < a.1.x + m && a.1.y < b.1.y + n && b.1.y < a.1.y + m
    }
    fn build(&self, s: Shape, money: u64) -> Team {
        let n = self.g.tile(self.k) as f32;
        let r = self.g.data.eff(self.k, s.a).range.max(self.g.data.eff(self.k, s.b).range).min(5.0);
        let (near, far) = (&self.seen[((r + 1.0) * 2.0) as usize], &self.seen[(r * 2.0) as usize]);
        let speed = if s.cb[0] == 4 { 1.4 } else if s.cb[1] == 4 { 1.35 } else { 1.2 };
        let mut left = money;
        let mut cats: Vec<Cat> = vec![];
        let mut cov = vec![false; self.spots.len()];
        let cr = self.g.data.eff(Kind::Cafe, s.cb).range;
        if s.nc > 0 {
            let mut v: Vec<f32> = near.clone(); v.sort_by(|a, b| b.total_cmp(a));
            let bar = v[s.m.min(v.len() - 1)];
            let cp = self.price(Kind::Cafe, s.cb, false);
            for _ in 0..s.nc {
                if left < cp { break; }
                let mut best = (-1e9f32, None);
                for &at in &self.cells {
                    if cats.iter().any(|c| c.at == at) { continue; }
                    let c = (at.x as f32 + 0.5, at.y as f32 + 0.5);
                    let mut gain = 0.0; let mut hurt = 0.0f32;
                    for i in 0..self.spots.len() {
                        if near[i] < bar { continue; }
                        if self.overlap((Kind::Cafe, at), (self.k, self.spots[i])) { hurt = hurt.max(near[i]); continue; }
                        if !cov[i] && touches(c, cr, self.spots[i], n) { gain += near[i] * speed - far[i]; }
                    }
                    if gain - hurt > best.0 { best = (gain - hurt, Some(at)); }
                }
                let Some(at) = best.1 else { break };
                left -= cp;
                cats.push(self.cat(cats.len() as u32 + 1, Kind::Cafe, at, s.cb, 0));
                let c = (at.x as f32 + 0.5, at.y as f32 + 0.5);
                for i in 0..self.spots.len() { cov[i] |= touches(c, cr, self.spots[i], n); }
            }
        }
        let val = |i: usize| if cov[i] { near[i] * speed } else { far[i] };
        let mut order: Vec<usize> = (0..self.spots.len()).collect();
        order.sort_by(|&a, &b| val(b).total_cmp(&val(a)));
        let mut taken = vec![false; (self.g.map.width * self.g.map.height) as usize];
        let w = self.g.map.width; let t = self.g.tile(self.k);
        for c in &cats { taken[(c.at.y * w + c.at.x) as usize] = true; }
        let bulk = s.nc > 0 && s.cb[2] >= 2;
        let mut j = 0;
        for i in order {
            let at = self.spots[i];
            if val(i) <= 0.0 { break; }
            if (0..t * t).any(|q| taken[((at.y + q / t) * w + at.x + q % t) as usize]) { continue; }
            let want = match s.mix { 0 => s.a, 1 => if j % 2 == 0 { s.a } else { s.b }, 2 => if j % 3 < 2 { s.a } else { s.b }, _ => if j % 5 < 4 { s.a } else { s.b } };
            let mut b = want;
            // the last cat gets as many of its upgrades as there is money for
            while self.price(self.k, b, bulk && cov[i]) > left {
                let Some(p) = (0..3).filter(|&p| b[p] > 0).max_by_key(|&p| b[p]) else { break };
                b[p] -= 1;
            }
            let c = self.price(self.k, b, bulk && cov[i]);
            if c > left { break; }
            left -= c; j += 1;
            for q in 0..t * t { taken[((at.y + q / t) * w + at.x + q % t) as usize] = true; }
            cats.push(self.cat(cats.len() as u32 + 1, self.k, at, b, s.target));
            if b != want { break; }
        }
        Team { cats, cost: money - left }
    }
    fn eval(&mut self, round: usize, cats: &[Cat], stop: i64) -> Res {
        self.evals += 1;
        let g = &mut self.g;
        (g.round, g.money, g.lives, g.leaks) = (round, 0, i64::MAX / 2, Some(vec![]));
        g.cats = cats.to_vec();
        refresh_cats(&g.data, &mut g.cats);
        g.start_round();
        let full = i64::MAX / 2;
        while g.in_round() {
            g.step();
            if (full - g.lives) * 100 > stop { g.lives = 0; }
        }
        let l = g.leaks.take().unwrap();
        // what it earned, without the round's bonus (paid only when it holds)
        let income: u64 = g.cats.iter().map(|c| c.eff.income as u64).sum();
        let cash = if g.lives > 0 { g.money - income } else { 0 };
        g.cats.clear();
        Res { lives: l.iter().map(|x| x.1).sum(), hp: l.iter().map(|x| (x.0.hp + x.0.armour) as i64).sum(), cash: cash + income }
    }
    fn builds() -> Vec<B> {
        let mut v = vec![];
        for a in 0..5u8 { for b in 0..5u8 { for c in 0..5u8 { if [a, b, c].iter().filter(|&&t| t > 2).count() <= 1 { v.push([a, b, c]); } } } }
        v
    }
    /// The widest search: the best shapes for this round and money, then the best team made by changing one cat at a time.
    fn deep(&mut self, round: usize, money: u64, good: i64, climb: usize) -> (Vec<(i64, Shape)>, Team, Res) {
        let mut all: Vec<(i64, Shape)> = vec![];
        let none: B = [0; 3];
        macro_rules! go { ($s:expr) => {{ let s: Shape = $s; let t = self.build(s, money); let cap = all.iter().map(|x| x.0).min().unwrap_or(i64::MAX / 4).max(3_000_000); let r = self.eval(round, &t.cats, cap); all.push((r.score(), s)); }} }
        for a in Self::builds() {
            for (nc, cb) in [(0, none), (1, [4, 2, 0]), (4, [4, 2, 0]), (4, [2, 4, 0])] {
                if nc > 0 && !self.cafe { continue; }
                go!(Shape { nc, cb, a, b: a, mix: 0, m: 30, target: 0 });
            }
        }
        all.sort_by_key(|x| x.0);
        let mut top: Vec<B> = vec![]; for x in &all { if !top.contains(&x.1.a) { top.push(x.1.a); } } top.truncate(10);
        if self.cafe { for &a in top.iter().take(5) {
            for nc in [1, 2, 3, 5, 7, 10, 14, 20] { for cb in CAFE_BUILDS { for m in [12, 40, 90] {
                go!(Shape { nc, cb, a, b: a, mix: 0, m, target: 0 });
            } } }
        } }
        all.sort_by_key(|x| x.0);
        let mut conf: Vec<Shape> = vec![]; for x in &all { if !conf.iter().any(|c| (c.nc, c.cb, c.m) == (x.1.nc, x.1.cb, x.1.m)) { conf.push(x.1); } } conf.truncate(3);
        for c in conf { for &a in &top { for &b in &top { if a != b { for mix in [1, 2, 3] { if mix == 1 && a > b { continue; } go!(Shape { a, b, mix, ..c }); } } } } }
        all.sort_by_key(|x| x.0);
        for i in 0..12 { let s = all[i].1; for target in [1, 2] { go!(Shape { target, ..s }); } }
        all.sort_by_key(|x| x.0);
        // from the best shape and, if that gets stuck, from the best ones built on another upgrade (hundreds of plain cats look good, but may not pop White at all)
        let mut starts: Vec<Shape> = vec![]; for x in &all { if !starts.iter().any(|s| s.a == x.1.a) { starts.push(x.1); } } starts.truncate(8);
        let mut won: Option<(Team, Res)> = None;
        for start in starts {
        let mut team = self.build(start, money);
        let mut res = self.eval(round, &team.cats, i64::MAX / 4);
        // cat by cat: another build, another place, another target, one more or one fewer
        let bs = Self::builds();
        for _ in 0..climb {
            if res.score() <= good { break; }
            let mut t = team.cats.clone();
            for _ in 0..1 + self.rnd(3) {
                if t.is_empty() { break; }
                let i = self.rnd(t.len());
                match self.rnd(6) {
                    0 | 1 if t[i].kind != Kind::Cafe => { let b = if self.rnd(3) > 0 { top[self.rnd(top.len())] } else { bs[self.rnd(bs.len())] }; t[i].bought = b; }
                    2 => { let l = if t[i].kind == Kind::Cafe { self.cells.len() } else { self.spots.len() }; let j = self.rnd(l); let (k, p) = if t[i].kind == Kind::Cafe { (Kind::Cafe, self.cells[j]) } else { (self.k, self.spots[j]) }; if !(0..t.len()).any(|q| q != i && self.overlap((k, p), (t[q].kind, t[q].at))) { t[i].at = p; } }
                    3 if t[i].kind != Kind::Cafe => { t[i].target = self.rnd(3) as u8; }
                    4 => { t.swap_remove(i); }
                    _ => { let cafe = self.cafe && self.rnd(6) == 0; let (k, p, b) = if cafe { (Kind::Cafe, self.cells[self.rnd(self.cells.len())], CAFE_BUILDS[self.rnd(4)]) } else { (self.k, self.spots[self.rnd(self.spots.len())], top[self.rnd(top.len())]) };
                        if !t.iter().any(|c| self.overlap((k, p), (c.kind, c.at))) { t.push(self.cat(0, k, p, b, 0)); } }
                }
            }
            // spend what is left on more of the same
            let mut cost = self.cost(&t);
            for _ in 0..12 { if cost >= money { break; } let p = self.spots[self.rnd(self.spots.len())]; if t.iter().any(|c| self.overlap((self.k, p), (c.kind, c.at))) { continue; } let c = self.cat(0, self.k, p, top[self.rnd(3.min(top.len()))], 0); t.push(c); let n = self.cost(&t); if n > money { t.pop(); } else { cost = n; } }
            if cost > money { continue; }
            for (i, c) in t.iter_mut().enumerate() { c.id = i as u32 + 1; }
            let r = self.eval(round, &t, res.score());
            if r.score() <= res.score() { (team, res) = (Team { cats: t, cost }, r); }
        }
        if won.as_ref().is_none_or(|w| res.score() < w.1.score()) { won = Some((team, res)); }
        if won.as_ref().unwrap().1.score() <= good { break; }
        }
        let (team, res) = won.unwrap();
        (all, team, res)
    }
}

/// What money that isn't needed earns in Cat Cafes after a round: Loyalty Cards, 150 Cafes at most.
fn earns(m: u64) -> u64 { (m / 875).min(150) * 23 }

fn step(p: f64) -> u32 { let p = p.max(50.0); if p < 1000.0 { ((p / 50.0).round() * 50.0) as u32 } else { ((p / 250.0).round() * 250.0) as u32 } }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let k = Kind::ALL.into_iter().find(|k| k.name() == args[0]).expect("a cat's name, like Dart");
    let num = |key: &str, d: f64| args.iter().find_map(|a| a.strip_prefix(key)).map_or(d, |v| v.parse().unwrap());
    let climb = num("climb=", 600.0) as usize;
    let mut l = Lab::new(k);
    l.cafe = args.iter().any(|a| a == "cafe");
    let x = num("x=", 1.0);
    if x != 1.0 {
        for p in 1..=3u8 { let mut last = 0; for t in 1..=4u8 { let u = l.g.data.up_mut(k, p, t).unwrap(); let mut v = step(u.cost as f64 * x).max([100, 250, 350, 500][t as usize - 1]); if v <= last { v = step(last as f64 + if last < 1000 { 50.0 } else { 250.0 }); } u.cost = v as _; last = v; } }
    }
    let all = num("all=", 1.0);
    let (shop, ups) = (num("shop=", all), num("ups=", all));
    if shop != 1.0 || ups != 1.0 {
        let base = &mut l.g.data.base[k.i()].cost;
        *base = (*base as f64 * shop).round() as _;
        for p in 1..=3u8 { for t in 1..=4u8 { let c = &mut l.g.data.up_mut(k, p, t).unwrap().cost; *c = (*c as f64 * ups).round() as _; } }
    }
    // its twelve upgrade prices, path by path:  p=100,250,450,600,...
    if let Some(v) = args.iter().find_map(|a| a.strip_prefix("p=")) {
        for (i, c) in v.split(',').enumerate() { l.g.data.up_mut(k, i as u8 / 4 + 1, i as u8 % 4 + 1).unwrap().cost = c.parse().unwrap(); }
    }
    for p in 1..=3u8 { print!("{} ", (1..=4u8).map(|t| l.g.data.up(k, p, t).unwrap().cost.to_string()).collect::<Vec<_>>().join("/")); }
    println!();
    if args.iter().any(|a| a == "limit") {
        for r in [48usize, 61, 62, 74, 79, 84, 90, 95, 98, 100] {
            let (all, t, res) = l.deep(r - 1, 100_000_000, 0, climb);
            println!("round {r}: lives lost {} hits left {} | {} cats {} Cafes, worth {} | {:?}", res.lives, res.hp, t.cats.iter().filter(|c| c.kind != Kind::Cafe).count(), t.cats.iter().filter(|c| c.kind == Kind::Cafe).count(), t.cost, all[0].1);
        }
        return;
    }
    let (mut w, mut lives) = (l.g.money, l.g.lives);
    let mut pool: Vec<Shape> = Lab::builds().into_iter().filter(|b| b.iter().sum::<u8>() < 3).map(|a| Shape { nc: 0, cb: [0; 3], a, b: a, mix: 0, m: 30, target: 0 }).collect();
    let (mut worst, mut deeps) = (vec![], 0);
    let show = args.iter().any(|a| a == "show");
    let save_at = num("save=", 0.0) as usize;
    let save = |l: &Lab, r: usize, cats: &[Cat], w: u64, lives: i64| {
        let mut g = l.g.clone();
        g.round = r;
        g.lives = lives as _;
        g.money = w - l.cost(cats);
        g.cats = cats.iter().enumerate().map(|(i, c)| { let mut c = c.clone(); c.id = i as u32 + 1; c.spent = l.price(c.kind, c.bought, false) as u32; c }).collect();
        println!("SAVE {} {}", r + 1, g.save_text());
    };
    for r in 0..100usize {
        let mut done = None;
        'find: for i in (0..pool.len()).rev().take(40) {
            // the full money first: if that doesn't hold, less won't
            let t = l.build(pool[i], w);
            let full = l.eval(r, &t.cats, 0);
            if full.score() > 0 { continue; }
            done = Some((t.cost, full));
            for s in [0.05, 0.1, 0.15, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9] {
                let t = l.build(pool[i], (w as f64 * s) as u64);
                let res = l.eval(r, &t.cats, 0);
                if res.score() == 0 { done = Some((t.cost, res)); break; }
            }
            if show { let mut m = std::collections::BTreeMap::new(); let c = done.unwrap().0; for c in &l.build(pool[i], c).cats { *m.entry(format!("{}{}-{}-{}", if c.kind == Kind::Cafe { "Cafe " } else { "" }, c.bought[0], c.bought[1], c.bought[2])).or_insert(0) += 1; } println!("    round {} worth {w}, team {c}: {m:?}", r + 1); }
            if r + 1 == save_at { let c = done.unwrap().0; save(&l, r, &l.build(pool[i], c).cats, w, lives as i64); }
            let s = pool.remove(i); pool.push(s);
            break 'find;
        }
        let (cost, res, note) = match done {
            Some((c, r)) => (c, r, String::new()),
            None => {
                deeps += 1;
                let (all, t, res) = l.deep(r, w, 0, climb);
                for x in all.iter().take(6).rev() { pool.push(x.1); }
                if r + 1 == save_at || (save_at > 0 && res.lives >= lives as i64) { save(&l, r, &t.cats, w, lives as i64); }
                if show { let mut m = std::collections::BTreeMap::new(); for c in &t.cats { *m.entry(format!("{}{}-{}-{}", if c.kind == Kind::Cafe { "Cafe " } else { "" }, c.bought[0], c.bought[1], c.bought[2])).or_insert(0) += 1; } println!("   *round {} worth {w}, team {}: {m:?}", r + 1, t.cost); }
                let note = format!("{} cats {} Cafes | {:?}", t.cats.iter().filter(|c| c.kind != Kind::Cafe).count(), t.cats.iter().filter(|c| c.kind == Kind::Cafe).count(), all[0].1);
                (t.cost, res, note)
            }
        };
        if res.lives > 0 { worst.push((r + 1, res.lives)); println!("  round {} worth {w}: loses {} lives, hits left {} | {note}", r + 1, res.lives, res.hp); }
        lives -= res.lives;
        if lives <= 0 { println!("LOST {} | worth {w} | {} tries, {deeps} wide searches", r + 1, l.evals); return; }
        w += res.cash + round_bonus(r as u32 + 1) + if l.cafe { earns(w - cost.min(w)) } else { 0 };
    }
    println!("WON | lives {lives} | lost {worst:?} | worth {w} | {} tries, {deeps} wide searches", l.evals);
}
