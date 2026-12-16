//! Plays the redesign's 100 rounds with the bot.
//!   balance report   play the rounds as they are in data/v2/rounds.csv
//!   balance size     size the draft rounds (data/v2/rounds_draft.csv) for a
//!                    relaxed game and write data/v2/rounds_sized.csv
use catpop_rules::{bot::Bot, game::RoundResult, rounds::Round, Game, Kind};

/// Bot kinds: the cats that pop (the bot leaves Ice and Glue to people).
// The owner's strategy: Tack, Ice, Glue and Cannon at U-bends, Snipers on the
// edges, Darts (later swapped for Ninjas) and Wizards everywhere else, and
// Villages (People Watching gives camo sight to the cats around them).
const KINDS: [Kind; 9] = [Kind::Dart, Kind::Tack, Kind::Ice, Kind::Glue, Kind::Cannon, Kind::Wizard, Kind::Sniper, Kind::Ninja, Kind::Village];
/// Relaxed: each round is this share of the biggest the bot clears
/// without losing a life.
/// Each round is this share of the biggest the bot clears cleanly (SIZE_MARGIN to change).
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
    let mut kinds = KINDS.to_vec();
    // Testing switch: BOT_VILLAGE=1 lets the bot use Villages too.
    if std::env::var("BOT_VILLAGE").is_ok() {
        kinds.push(Kind::Village);
    }
    let bot = Bot::new(&g, &kinds);
    println!("round  lost  lives  money cats  secs  scale  build");
    if mode == "size" {
        let margin: f32 = std::env::var("SIZE_MARGIN").ok().and_then(|v| v.parse().ok()).unwrap_or(MARGIN);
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
                while hi <= 1.0 / margin && clean(&g, &scaled(base, hi)) {
                    lo = hi;
                    hi *= 2.0;
                }
                for _ in 0..6 {
                    let mid = (lo + hi) / 2.0;
                    if clean(&g, &scaled(base, mid)) { lo = mid } else { hi = mid }
                }
                (lo * margin).clamp(0.1, 1.0)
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
    } else {
        while !g.won() && !g.is_over() {
            bot.spend(&mut g);
            let res = g.play_round();
            line(&g, &res, "");
        }
    }
    println!("{}", if g.won() { "WON" } else { "LOST" });
}
