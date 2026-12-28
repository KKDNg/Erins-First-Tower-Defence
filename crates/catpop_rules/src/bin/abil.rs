//! What each ability is worth in money (his request, 28 Dec: test and balance). For a round, the smallest team of ordinary cats that
//! holds it without losing a life; then the same beside a few cats that have an ability, not used and used. What the tap saves on the
//! team is what it is worth.
//!   abil lone     one cat with an ability and nothing else: the lives lost in each round, not used and used
//!   abil          one cat with each ability     abil 5    five of each     abil 1 Ninja   only this cat
use catpop_core::GridPos;
use catpop_rules::{cats::Kind, game::{has_ability, ABILITY}, Game};

const ROUNDS: [usize; 16] = [20, 30, 40, 43, 50, 52, 55, 58, 61, 63, 66, 74, 80, 87, 95, 100];
/// The ordinary cats: good all-round teams of the one-cat search.
const TEAMS: [(Kind, [u8; 3]); 2] = [(Kind::Mage, [0, 4, 2]), (Kind::Cannon, [2, 2, 3])];

struct Lab { g: Game, order: Vec<GridPos>, first: GridPos }
impl Lab {
    fn new(k: Kind, b: [u8; 3]) -> Lab {
        let g = Game::default();
        let r = g.data.eff(k, b).range;
        let mut v: Vec<(usize, GridPos)> = (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| GridPos::new(x, y))).filter(|&p| g.can_place(k, p))
            .map(|p| (g.pts.iter().filter(|q| (q.0 - p.x as f32 - 0.5).hypot(q.1 - p.y as f32 - 0.5) <= r).count(), p)).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.0));
        let first = g.map.route.iter().find_map(|q| [(0, -1), (0, 1), (-1, 0), (1, 0)].iter().map(|d| GridPos::new(q.x + d.0, q.y + d.1)).find(|&p| g.can_place(k, p))).unwrap();
        Lab { g, order: v.into_iter().map(|x| x.1).collect(), first }
    }
    /// Lives lost and seconds, with this money in ordinary cats and `n` cats with an ability.
    fn play(&self, round: usize, team: (Kind, [u8; 3]), money: u64, with: Option<(Kind, usize, bool)>) -> (i64, f32) {
        let mut g = self.g.clone();
        g.round = round - 1;
        g.lives = i64::MAX / 2;
        g.money = u64::MAX / 4;
        let mut used = vec![];
        if let Some((k, n, _)) = with {
            // the ones with an ability on middling spots, so their own attacks don't decide it; a Ninja Cat at the start of the path
            for at in std::iter::once(self.first).filter(|_| k == Kind::Ninja).chain(self.order.iter().skip(self.order.len() * 2 / 3).copied()) {
                if used.len() == n { break; }
                if let Some(id) = g.place(k, at) {
                    used.push(at);
                    for _ in 0..4 { g.upgrade(id, ABILITY[k.i()].0); }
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
        let on = with.is_some_and(|w| w.2);
        assert!(with.is_none() || g.cats.iter().any(has_ability));
        g.start_round();
        let (mut n, mut s) = (0, 0.0);
        while g.in_round() {
            g.step();
            n += 1;
            s += 1.0 / 30.0;
            if on && n % 10 == 0 { g.use_abilities(); }
            if g.lives < full && money > 0 { return (full - g.lives, s); }
        }
        (full - g.lives.min(full), s)
    }
    /// The least money that holds the round: up in steps of 5% until it holds.
    fn least(&self, round: usize, team: (Kind, [u8; 3]), with: Option<(Kind, usize, bool)>, top: u64) -> u64 {
        let mut m = 250.0f64;
        while (m as u64) < top {
            if self.play(round, team, m as u64, with).0 == 0 { return m as u64; }
            m *= if m < 2000.0 { 1.25 } else { 1.05 };
        }
        top
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "lone") {
        let lab = Lab::new(Kind::Mage, [0, 4, 2]);
        let kinds: Vec<Kind> = Kind::ALL.into_iter().filter(|&k| k != Kind::Cafe).collect();
        println!("round\t{}", kinds.iter().map(|k| k.name()).collect::<Vec<_>>().join("\t"));
        for r in (16..=60).step_by(4) { println!("{r}\t{}", kinds.iter().map(|&k| format!("{}>{}", lab.play(r, TEAMS[0], 0, Some((k, 1, false))).0, lab.play(r, TEAMS[0], 0, Some((k, 1, true))).0)).collect::<Vec<_>>().join("\t")); }
        return;
    }
    let n: usize = args.first().and_then(|a| a.parse().ok()).unwrap_or(1);
    let only = args.get(1).and_then(|a| Kind::ALL.into_iter().find(|k| k.name() == a));
    let kinds: Vec<Kind> = Kind::ALL.into_iter().filter(|&k| k != Kind::Cafe && only.is_none_or(|o| o == k)).collect();
    println!("team\tround\tseconds\talone\t{}", kinds.iter().map(|k| format!("{0} idle\t{0} used", k.name())).collect::<Vec<_>>().join("\t"));
    std::thread::scope(|s| {
        for t in TEAMS {
            let kinds = &kinds;
            s.spawn(move || {
                let l = Lab::new(t.0, t.1);
                for r in ROUNDS {
                    let base = l.least(r, t, None, 2_000_000);
                    let secs = l.play(r, t, base, None).1;
                    let mut row = format!("{}\t{r}\t{secs:.0}\t{base}", t.0.name());
                    for &k in kinds { for on in [false, true] { row += &format!("\t{}", l.least(r, t, Some((k, n, on)), base * 2)); } }
                    println!("{row}");
                }
            });
        }
    });
}
