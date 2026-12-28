//! How long each ability's cooldown should be (his request, 28 Dec: "test and balance them").
//! For a round and a team of ordinary cats worth half of what holds the round, it counts the lives lost with one cat of each kind at tier 3,
//! at tier 4 without using the ability, and using it with each cooldown; then turns lives into the money of ordinary cats that saves as many.
//! A cooldown carries over from the round before, so each is played three times: ready at the start, and with a third and two thirds of it left.
//! It is used when the furthest bloon has come 35%, 60% or 85% of the way (three lines each; the best is what a sensible player gets).
//!   cooldown check 3     only the cooldowns the game has now, with 3 cats of each kind (1 if left out)
//!   cooldown > out.tsv      kind, when, team, round, special (1: its bloons have properties), holds ($), stats ($), then $ saved with each of TIMES
use catpop_core::GridPos;
use catpop_rules::{cats::Kind, bloons, game::ABILITY, Game};
const TEAMS: [(Kind, [u8; 3]); 3] = [(Kind::Mage, [0, 4, 2]), (Kind::Cannon, [2, 2, 3]), (Kind::Ninja, [0, 2, 3])];
const SPECIAL: [usize; 15] = [31, 32, 43, 48, 49, 54, 61, 62, 66, 74, 77, 81, 83, 87, 100];
const PLAIN: [usize; 12] = [26, 34, 38, 41, 46, 52, 57, 63, 69, 79, 88, 96];
const TIMES: [f32; 5] = [30.0, 60.0, 90.0, 120.0, 180.0];
const WHEN: [f32; 3] = [0.35, 0.6, 0.85];

fn now(g: &Game, k: Kind, when: f32) -> bool {
    let far = |all: bool| g.bloons.iter().filter(|b| all || !bloons::is_fish(b.t)).map(|b| b.d).fold(0.0, f32::max) / g.len;
    match k {
        Kind::Ninja | Kind::Cafe => !g.bloons.is_empty(),
        Kind::Glue => g.bloons.iter().any(|b| b.camo || b.regrow_to.is_some() || b.lightning || b.fortified) && far(true) > when / 2.0,
        Kind::Dart => far(false) > when,
        _ => far(true) > when,
    }
}

struct Lab { g: Game, order: Vec<GridPos>, many: usize }
impl Lab {
    fn new(k: Kind, b: [u8; 3], many: usize) -> Lab {
        let g = Game::default();
        let r = g.data.eff(k, b).range;
        let mut v: Vec<(usize, GridPos)> = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).filter(|&p| g.can_place(k, p))
            .map(|p| (g.pts.iter().filter(|q| (q.0 - p.x as f32 - 0.5).hypot(q.1 - p.y as f32 - 0.5) <= r).count(), p)).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.0));
        Lab { g, order: v.into_iter().map(|x| x.1).collect(), many }
    }
    /// Lives lost. `with`: a kind, its tier on the ability's path, and (cooldown, wait at the start) if it is used.
    fn play(&self, round: usize, team: (Kind, [u8; 3]), money: f64, with: Option<(Kind, u8, Option<(f32, f32, f32)>)>) -> f64 {
        let mut g = self.g.clone();
        (g.round, g.lives, g.money) = (round - 1, i64::MAX / 2, u64::MAX / 4);
        if let Some((k, tier, _)) = with {
            // A good spot, but not the best; a Ninja Cat beside the first cells of the path, a Cat Cafe in the middle of the team.
            let spots: Vec<GridPos> = if k == Kind::Ninja {
                g.map.route.iter().flat_map(|q| [(0, -1), (0, 1), (-1, 0), (1, 0)].map(|d| GridPos::new(q.x + d.0, q.y + d.1))).collect()
            } else { self.order.iter().skip(if k == Kind::Cafe { 4 } else { 12 }).copied().collect() };
            let mut n = 0;
            for at in spots {
                if n == self.many + if k == Kind::Sniper { 3 } else { 0 } { break; }
                if let Some(id) = g.place(k, at) {
                    if n < self.many { for _ in 0..tier { g.upgrade(id, ABILITY[k.i()].0); } } else { for p in [1, 2, 2, 3] { g.upgrade(id, p); } }   // three ordinary cookies beside it
                    n += 1;
                }
            }
        }
        let mut left = money as i64;
        for &at in &self.order {
            let was = g.money;
            let Some(id) = g.place(team.0, at) else { continue };
            'up: for p in [2u8, 3, 1] { for _ in 0..team.1[p as usize - 1] { if (was - g.money) as i64 > left { break 'up; } g.upgrade(id, p); } }
            let cost = (was - g.money) as i64;
            if cost > left { g.sell(id); break; }
            left -= cost;
        }
        let full = g.lives;
        let used = with.and_then(|w| w.2.map(|c| (w.0, c)));
        g.start_round();
        if let Some((k, (_, wait, _))) = used { g.cats.iter_mut().filter(|c| c.kind == k).for_each(|c| c.wait = wait); }
        let mut n = 0;
        while g.in_round() {
            g.step();
            n += 1;
            if let Some((k, (cd, _, when))) = used.filter(|_| n % 5 == 0) {
                if now(&g, k, when) && g.use_ability(k) {
                    g.cats.iter_mut().filter(|c| c.kind == k && c.wait > ABILITY[k.i()].1 - 0.01).for_each(|c| c.wait = cd);
                }
            }
        }
        (full - g.lives) as f64
    }
    fn holds(&self, round: usize, team: (Kind, [u8; 3])) -> f64 {
        let mut m = 400.0;
        while m < 1.5e6 && self.play(round, team, m, None) > 0.0 { m *= 1.15; }
        m
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check = args.first().is_some_and(|a| a == "check");
    let many = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(1);
    let jobs: Vec<(usize, usize)> = PLAIN.iter().chain(&SPECIAL).flat_map(|&r| (0..TEAMS.len()).map(move |t| (t, r))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let labs: Vec<Lab> = TEAMS.iter().map(|t| Lab::new(t.0, t.1, many)).collect();
    std::thread::scope(|s| for _ in 0..2 { s.spawn(|| loop {
        let Some(&(t, r)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { break };
        let (lab, team) = (&labs[t], TEAMS[t]);
        let m0 = lab.holds(r, team);
        // Lives lost against money, made to fall all the way.
        let mut curve: Vec<(f64, f64)> = (0..=12).map(|i| { let m = m0 * (0.1 + 0.075 * i as f64); (m, lab.play(r, team, m, None)) }).collect();
        curve.last_mut().unwrap().1 = 0.0;
        for i in (0..12).rev() { curve[i].1 = curve[i].1.max(curve[i + 1].1); }
        let worth = |l: f64| -> f64 {
            let l = l.max(0.0);
            if l >= curve[0].1 { return curve[0].0; }
            let i = curve.iter().position(|c| c.1 <= l).unwrap();
            let (a, b) = (curve[i - 1], curve[i]);
            a.0 + (b.0 - a.0) * (a.1 - l) / (a.1 - b.1)
        };
        for k in Kind::ALL {
            let m = m0 * 0.5;
            let three = worth(lab.play(r, team, m, Some((k, 3, None))));
            let idle = lab.play(r, team, m, Some((k, 4, None)));
            let four = worth(idle);
            for when in if matches!(k, Kind::Ninja | Kind::Cafe) { &WHEN[..1] } else { &WHEN[..] } {
                let times = if check { vec![ABILITY[k.i()].1] } else { TIMES.to_vec() };
                let v: Vec<String> = times.iter().map(|&c| { let s: f64 = [0.0, 1.0 / 3.0, 2.0 / 3.0].iter().map(|w| worth(lab.play(r, team, m, Some((k, 4, Some((c, c * w, *when)))))) - four).sum(); format!("{:.0}", s / 3.0) }).collect();
                println!("{}\t{when}\t{t}\t{r}\t{}\t{m0:.0}\t{:.0}\t{}", k.name(), SPECIAL.contains(&r) as u8, four - three, v.join("\t"));
            }
        }
    }); });
}
