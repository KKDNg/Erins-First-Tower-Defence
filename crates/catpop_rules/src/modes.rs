//! The five difficulty modes (the owner's design, 31 Dec). Everything works the same in each of them:
//! only the money and lives at the start and the price of upgrades differ. Shop prices are the same everywhere.
use crate::cats::{Data, Kind};

const TABLE: &str = include_str!("../../../data/v2/modes.csv");

#[derive(Debug, Clone, PartialEq)]
pub struct Mode {
    pub name: &'static str,
    pub money: u64,
    pub lives: i64,
    /// Upgrades cost this many % of the Original price.
    pub percent: u32,
}

/// In the order of the New Game card; 0 is Erin Mode.
pub fn all() -> Vec<Mode> {
    TABLE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("name,"))
        .filter_map(|l| {
            let f: Vec<&'static str> = l.split(',').map(str::trim).collect();
            Some(Mode { name: f[0], money: f.get(1)?.parse().ok()?, lives: f.get(2)?.parse().ok()?, percent: f.get(3)?.parse().ok()? })
        })
        .collect()
}

/// `percent` of a price, rounded up to the price steps: multiples of 50 up to 1000 and of 250 from there.
fn share(price: u32, percent: u32) -> u32 {
    let v = price * percent;
    let fine = v.div_ceil(5000) * 50;
    if fine <= 1000 { fine } else { v.div_ceil(25000) * 250 }
}

/// Turn the Original prices into a mode's. Each tier stays dearer than the one before on its path.
pub fn set_prices(data: &mut Data, percent: u32) {
    for k in Kind::ALL {
        for path in 1..=3 {
            let mut last = 0;
            for tier in 1..=4 {
                let Some(up) = data.up_mut(k, path, tier) else { continue };
                let price = share(up.cost, percent).max(if last == 0 { 50 } else { last + if last < 1000 { 50 } else { 250 } });
                up.cost = price;
                last = price;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn five_modes_from_his_table() {
        let m = all();
        assert_eq!(m.len(), 5);
        assert_eq!((m[0].name, m[0].money, m[0].lives, m[0].percent), ("Erin Mode", 2323, 2323, 23));
        assert_eq!((m[4].name, m[4].money, m[4].lives, m[4].percent), ("Challenge Mode", 750, 1, 100));
        for w in m.windows(2) {
            assert!(w[0].money > w[1].money && w[0].lives > w[1].lives && w[0].percent < w[1].percent, "each mode is harder than the one before");
        }
    }

    /// Every mode's prices keep to the owner's steps and rise along each path; no upgrade is dearer in an easier mode; the last mode has the Original prices and the shop is the same in all.
    #[test]
    fn prices_in_every_mode() {
        let original = Data::load();
        let games: Vec<Game> = (0..all().len()).map(Game::in_mode).collect();
        for k in Kind::ALL {
            assert!(games.iter().all(|g| g.data.base(k).cost == original.base(k).cost));
            for path in 1..=3 {
                for (i, g) in games.iter().enumerate() {
                    let mut last = 0;
                    for tier in 1..=4 {
                        let p = g.data.up(k, path, tier).unwrap().cost;
                        assert!(p % if p < 1000 { 50 } else { 250 } == 0 && p > last, "{k:?} {path}-{tier} {p} in mode {i}");
                        assert!(i == 0 || p >= games[i - 1].data.up(k, path, tier).unwrap().cost);
                        last = p;
                    }
                }
                for tier in 1..=4 {
                    assert_eq!(games[4].data.up(k, path, tier).unwrap().cost, original.up(k, path, tier).unwrap().cost);
                }
            }
        }
    }

    /// A save remembers its mode; one from before there were modes is Erin Mode.
    #[test]
    fn saves_remember_the_mode() {
        for i in 0..all().len() {
            let g = Game::in_mode(i);
            let m = &all()[i];
            assert_eq!((g.mode, g.money, g.lives), (i, m.money, m.lives));
            let back = Game::from_save(&g.save_text()).unwrap();
            assert_eq!((back.mode, back.money, back.lives), (i, m.money, m.lives));
            assert_eq!(back.data.up(Kind::Super, 1, 4).unwrap().cost, g.data.up(Kind::Super, 1, 4).unwrap().cost);
        }
        assert_eq!(Game::from_save("EFTD2|23|100|2000|").unwrap().mode, 0);
        assert!(Game::from_save("EFTD2:9|23|100|2000|").is_none());
    }

    /// One life is one life: the first bloon through ends a Challenge Mode game.
    #[test]
    fn one_life_in_challenge_mode() {
        let mut g = Game::in_mode(4);
        assert!(g.start_round());
        while g.in_round() {
            g.step();
        }
        assert!(g.is_over());
    }
}
