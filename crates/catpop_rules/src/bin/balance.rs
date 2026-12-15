//! Plays the redesign's 100 rounds with the bot.
//!   balance report   play the rounds as they are in data/v2/rounds.csv
//!   balance size     size the draft rounds (data/v2/rounds_draft.csv) for a
//!                    relaxed game and write data/v2/rounds_sized.csv
//!   balance village  how fast the Village money upgrades pay back
use catpop_rules::{bot::Bot, game::RoundResult, rounds::Round, Game, Kind};

/// Bot kinds: the cats that pop (the bot leaves Ice and Glue to people).
const KINDS: [Kind; 8] = [Kind::Dart, Kind::Tack, Kind::Cannon, Kind::Wizard, Kind::Sniper, Kind::Ninja, Kind::Village, Kind::Super];
/// Relaxed: each round is this share of the biggest the bot clears
/// without losing a life.
const MARGIN: f32 = 0.7;

fn scaled(r: &Round, s: f32) -> Round {
    let mut r = r.clone();
    for g in &mut r.groups {
        let n = ((g.count as f32 * s).round() as u32).max(1);
        if n > 1 && g.count > 1 {
            g.gap_s *= (g.count - 1) as f32 / (n - 1) as f32;
        }
        g.count = n;
    }
    r
}

fn build(g: &Game) -> String {
    let mut v: Vec<String> = g.cats.iter().map(|c| format!("{}{}{}{}", &c.kind.name()[..2], c.bought[0], c.bought[1], c.bought[2])).collect();
    v.sort();
    v.join(" ")
}

fn line(g: &Game, r: &RoundResult, extra: &str) {
    println!("{:5} {:5} {:6} {:6} {:4} {:5.0} {:>6}  {}", g.round, r.lives_lost, g.lives, g.money, g.cats.len(), r.seconds, extra, build(g));
}

fn clean(g: &Game, r: &Round) -> bool {
    let mut t = g.clone();
    t.rounds[t.round] = r.clone();
    t.play_round().lives_lost == 0
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "report".into());
    let mut g = Game::default();
    let bot = Bot::new(&g, &KINDS);
    println!("round  lost  lives  money cats  secs  scale  build");
    if mode == "size" {
        let draft = catpop_rules::rounds::parse(&std::fs::read_to_string("data/v2/rounds_draft.csv").unwrap());
        let mut out = String::from("round,group,bloon,count,gap_s,delay_s\n");
        while !g.won() && !g.is_over() {
            bot.spend(&mut g);
            let base = &draft[g.round];
            // One-off first appearances stay a single bloon.
            let one_off = base.groups.len() == 1 && base.groups[0].count == 1;
            let s = if one_off {
                1.0
            } else {
                let (mut lo, mut hi) = (0.0f32, 0.125f32);
                while hi <= 1.0 / MARGIN && clean(&g, &scaled(base, hi)) {
                    lo = hi;
                    hi *= 2.0;
                }
                for _ in 0..6 {
                    let mid = (lo + hi) / 2.0;
                    if clean(&g, &scaled(base, mid)) { lo = mid } else { hi = mid }
                }
                (lo * MARGIN).clamp(0.1, 1.0)
            };
            let r = scaled(base, s);
            for (k, gr) in r.groups.iter().enumerate() {
                let names: Vec<String> = gr.items.iter().map(|i| {
                    let mut n = String::new();
                    if i.camo { n += "Camo " }
                    if i.regrow { n += "Regrow " }
                    n + catpop_rules::bloons::NAMES[i.tier]
                }).collect();
                out += &format!("{},{},{},{},{:.3},{}\n", r.number, k + 1, names.join("/"), gr.count, gr.gap_s, gr.delay_s);
            }
            g.rounds[g.round] = r;
            let res = g.play_round();
            line(&g, &res, &format!("{s:.2}"));
        }
        std::fs::write("data/v2/rounds_sized.csv", out).unwrap();
    } else if mode == "village" {
        // How fast would a Village's Treat Jar (x2) and Fish Market (x3)
        // pay for themselves, at the best spot for it?
        let d = &g.data;
        let ve = d.eff(Kind::Village, [0; 3]);
        let vr = d.base(Kind::Village).tile as f32 / 2.0 + ve.range;
        let jar: u32 = d.base(Kind::Village).cost + (1..=2).map(|t| d.up(Kind::Village, 1, t).unwrap().cost).sum::<u32>();
        let market = d.up(Kind::Village, 1, 3).unwrap().cost;
        println!("village reach {vr} cells; Village + Treat Jar costs {jar}, Fish Market {market} more");
        while !g.won() && !g.is_over() {
            bot.spend(&mut g);
            let before: Vec<(u32, u64)> = g.cats.iter().map(|c| (c.id, c.earned)).collect();
            let res = g.play_round();
            if g.round % 10 == 0 {
                let mut best = (0u64, 0usize);
                for y in 0..g.map.height {
                    for x in 0..g.map.width {
                        let at = catpop_core::GridPos::new(x, y);
                        if !g.can_place(Kind::Village, at) { continue; }
                        let c = (x as f32 + 1.0, y as f32 + 1.0);
                        let (mut sum, mut n) = (0u64, 0usize);
                        for cat in &g.cats {
                            if catpop_rules::game::touches(c, vr, cat.at, g.tile(cat.kind) as f32) {
                                let b = before.iter().find(|b| b.0 == cat.id).map_or(0, |b| b.1);
                                sum += cat.earned - b;
                                n += 1;
                            }
                        }
                        if sum > best.0 { best = (sum, n); }
                    }
                }
                println!("round {:3}: round cash {:6}; best spot covers {} cats earning {:5}/round -> Treat Jar pays back in {:.1} rounds, Fish Market in {:.1}",
                    g.round, res.cash, best.1, best.0, jar as f32 / best.0.max(1) as f32, market as f32 / best.0.max(1) as f32);
            }
        }
    } else {
        while !g.won() && !g.is_over() {
            bot.spend(&mut g);
            let res = g.play_round();
            line(&g, &res, "");
        }
    }
    println!("{}", if g.won() { "WON" } else { "LOST" });
}
