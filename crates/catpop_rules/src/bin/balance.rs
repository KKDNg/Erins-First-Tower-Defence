//! Plays the 100 rounds in data/v2/rounds.csv with the bot:  balance report
use catpop_rules::{bot::Bot, game::RoundResult, Game, Kind};

/// Bot kinds: every cat in the shop. BOT_ONLY=Dart,Ice limits it to some kinds.
// The owner's strategy: Tack, Ice, Glue and Cannon at U-bends, Snipers on the
// edges, Darts (later swapped for Ninjas) and Wizards everywhere else, and
// Villages (People Watching gives camo sight to the cats around them).
const KINDS: [Kind; 10] = [Kind::Dart, Kind::Tack, Kind::Ice, Kind::Glue, Kind::Cannon, Kind::Mage, Kind::Sniper, Kind::Ninja, Kind::Cafe, Kind::Super];
fn build(g: &Game) -> String {
    let mut v: Vec<String> = g.cats.iter().map(|c| format!("{}{}{}{}", if c.kind == Kind::Cafe { "Cf" } else { &c.kind.name()[..2] }, c.bought[0], c.bought[1], c.bought[2])).collect();
    v.sort();
    v.join(" ")
}

fn line(g: &Game, r: &RoundResult, extra: &str) {
    println!("{:5} {:5} {:6} {:6} {:4} {:5.0} {:>6}  {}", g.round, r.lives_lost, g.lives, g.money, g.cats.len(), r.seconds, extra, build(g));
}

fn main() {
    let mut g = Game::default();
    let mut kinds = KINDS.to_vec();
    if let Ok(only) = std::env::var("BOT_ONLY") {
        let names: Vec<&str> = only.split(',').collect();
        kinds.retain(|k| names.contains(&k.name()));
    }
    // Testing switch: BOT_NO_CAFE=1 plays without any Cat Cafe (it uses them otherwise, money path included).
    if std::env::var("BOT_NO_CAFE").is_ok() {
        kinds.retain(|&k| k != Kind::Cafe);
    }
    // PRICES=1.2 plays with every price, shop and upgrades, times 1.2, and stops at the first life lost: how dear can the game get? (28 Dec)
    let times = std::env::var("PRICES").ok().and_then(|x| x.parse::<f64>().ok());
    if let Some(x) = times {
        g.data.base.iter_mut().for_each(|b| b.cost = (b.cost as f64 * x).round() as _);
        g.data.ups.iter_mut().for_each(|u| u.cost = (u.cost as f64 * x).round() as _);
    }
    let bot = Bot::new(&g, &kinds);
    println!("round  lost  lives  money cats  secs  scale  build");
    while !g.won() && !g.is_over() {
        bot.spend(&mut g);
        let res = g.play_round();
        line(&g, &res, "");
        if times.is_some() && res.lives_lost > 0 { break; }
    }
    println!("{}", if g.won() { "WON" } else { "LOST" });
}
