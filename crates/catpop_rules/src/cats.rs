//! The ten cats (Towers tab) and their three upgrade paths (Upgrades tab).

use crate::bloons::Dmg;

const CATS_CSV: &str = include_str!("../../../data/v2/cats.csv");
const UPGRADES_CSV: &str = include_str!("../../../data/v2/upgrades.csv");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Dart,
    Tack,
    Ice,
    Glue,
    Cannon,
    Wizard,
    Sniper,
    Ninja,
    Village,
    Super,
}

impl Kind {
    pub const ALL: [Kind; 10] = [
        Kind::Dart, Kind::Tack, Kind::Ice, Kind::Glue, Kind::Cannon,
        Kind::Wizard, Kind::Sniper, Kind::Ninja, Kind::Village, Kind::Super,
    ];
    pub fn i(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        ["Dart", "Tack", "Ice", "Glue", "Cannon", "Wizard", "Sniper", "Ninja", "Village", "Super"][self.i()]
    }
    pub fn full_name(self) -> &'static str {
        [
            "Dart Cat", "Tack Cat", "Ice Cat", "Glue Cat", "Cannon Cat",
            "Wizard Cat", "Sniper Cookie", "Ninja Cat", "Village", "Super Cat",
        ][self.i()]
    }
    pub fn parse(s: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(s.trim()))
    }
}

#[derive(Debug, Clone)]
pub struct Base {
    pub cost: u32,
    /// Cells beyond the edge of the cat's tile.
    pub range: f32,
    pub aps: f32,
    pub freeze_s: f32,
    pub blast: f32,
    pub damage: u32,
    pub pierce: u32,
    pub dmg: Dmg,
    pub camo: bool,
    /// Width of the square tile in cells (Dart 3, Ninja 1, others 2).
    pub tile: i32,
}

#[derive(Debug, Clone)]
pub struct Upgrade {
    pub kind: Kind,
    pub path: u8,
    pub tier: u8,
    pub cost: u32,
    pub stat: String,
    pub change: String,
    pub value: String,
    pub name: String,
}

/// Everything read from the sheet. The balancer changes prices in here.
#[derive(Debug, Clone)]
pub struct Data {
    pub base: Vec<Base>,
    pub ups: Vec<Upgrade>,
}

impl Data {
    pub fn load() -> Data {
        let rows = |src: &'static str, sep: char| {
            src.lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .skip(1)
                .map(move |l| l.split(sep).map(str::trim).collect::<Vec<_>>())
        };
        let num = |s: &str, d: f32| s.parse::<f32>().unwrap_or(d);
        let mut base = vec![];
        for f in rows(CATS_CSV, ',') {
            let k = Kind::parse(f[0]).expect("unknown cat");
            assert_eq!(k.i(), base.len(), "cats.csv must follow the Towers tab order");
            base.push(Base {
                cost: f[1].parse().unwrap(),
                range: num(f[2], 0.0),
                aps: num(f[3], 0.0),
                freeze_s: num(f[4], 0.0),
                blast: num(f[5], 0.0),
                damage: num(f[6], 0.0) as u32,
                pierce: num(f[7], 0.0) as u32,
                dmg: Dmg::parse(f[8]),
                camo: f[9] == "true",
                tile: f[10].parse().unwrap(),
            });
        }
        let ups = rows(UPGRADES_CSV, '|')
            .map(|f| Upgrade {
                kind: Kind::parse(f[0]).expect("unknown cat"),
                path: f[1].parse().unwrap(),
                tier: f[2].parse().unwrap(),
                cost: f[3].parse().unwrap(),
                stat: f[4].into(),
                change: f[5].into(),
                value: f[6].into(),
                name: f[7].into(),
            })
            .collect();
        Data { base, ups }
    }

    pub fn base(&self, k: Kind) -> &Base {
        &self.base[k.i()]
    }

    pub fn up(&self, k: Kind, path: u8, tier: u8) -> Option<&Upgrade> {
        self.ups.iter().find(|u| u.kind == k && u.path == path && u.tier == tier)
    }

    pub fn up_mut(&mut self, k: Kind, path: u8, tier: u8) -> Option<&mut Upgrade> {
        self.ups.iter_mut().find(|u| u.kind == k && u.path == path && u.tier == tier)
    }

    /// Stats with upgrades bought (no Village help yet).
    pub fn eff(&self, k: Kind, bought: [u8; 3]) -> Eff {
        let b = self.base(k);
        let mut e = Eff {
            range: b.range,
            aps: b.aps,
            damage: b.damage,
            pierce: b.pierce.max(1),
            dmg: b.dmg,
            camo: b.camo,
            freeze_s: b.freeze_s,
            blast: b.blast,
            slow: if k == Kind::Glue { 0.125 } else { 0.0 },
            bounces: 0,
            money: 1,
            sp: 0,
        };
        for path in 1..=3u8 {
            for tier in 1..=bought[path as usize - 1] {
                let Some(u) = self.up(k, path, tier) else { continue };
                e.apply(u);
            }
        }
        e
    }
}

/// Upgrade tiers bought on each of the three paths. All three paths can
/// be used (unlike BTD6, which allows two), but only one can reach tier 3.
pub fn can_buy(bought: [u8; 3], path: u8) -> bool {
    let p = path as usize - 1;
    if path == 0 || path > 3 || bought[p] >= 3 {
        return false;
    }
    let mut after = bought;
    after[p] += 1;
    after.iter().filter(|&&t| t >= 3).count() <= 1
}

// Specials: tier 3 effects (and Village helpers) built in by name.
pub const HAIRBALL: u32 = 1 << 0;
pub const TRIPLE: u32 = 1 << 1;
pub const SCAREDY: u32 = 1 << 2;
pub const PERMAFROST: u32 = 1 << 3;
pub const BLIZZARD: u32 = 1 << 4;
pub const SNEEZE_FIT: u32 = 1 << 5;
pub const SNOW_GLOBE: u32 = 1 << 6;
pub const GLUE_HOSE: u32 = 1 << 7;
pub const GLUE_PUDDLE: u32 = 1 << 8;
pub const DOUBLE_BARREL: u32 = 1 << 9;
pub const FIREBALL: u32 = 1 << 10;
pub const BRAT_TAMER: u32 = 1 << 11;
pub const CRUMB: u32 = 1 << 12;
pub const FLASH: u32 = 1 << 13;
pub const CLONE: u32 = 1 << 14;
pub const SUN: u32 = 1 << 15;
pub const ROBO: u32 = 1 << 16;
pub const SHARPER: u32 = 1 << 17;
pub const CATNIP: u32 = 1 << 18;
pub const RADAR: u32 = 1 << 19;
pub const PARTY: u32 = 1 << 20;
pub const LOOKOUT: u32 = 1 << 21;
pub const TOWN_SQUARE: u32 = 1 << 22;
pub const ARMOURY: u32 = 1 << 23;
pub const CATNIP_TEA: u32 = 1 << 24;
pub const FUROCIOUS: u32 = 1 << 25;
pub const TEAM_SPIRIT: u32 = 1 << 26;

const SPECIALS: [(&str, u32); 27] = [
    ("Hairball", HAIRBALL), ("Triple Darts", TRIPLE), ("Scaredy Cat", SCAREDY),
    ("Permafrost", PERMAFROST), ("Blizzard", BLIZZARD), ("Sneezing Fit", SNEEZE_FIT),
    ("Snow Globe", SNOW_GLOBE), ("Glue Hose", GLUE_HOSE), ("Glue Puddle", GLUE_PUDDLE),
    ("Double Barrel", DOUBLE_BARREL), ("Catnip Fireball", FIREBALL), ("Brat Tamer", BRAT_TAMER),
    ("Crumb Shot", CRUMB), ("Flash Bomb", FLASH), ("Shadow Clone", CLONE), ("Sun Cat", SUN),
    ("Robo Cat", ROBO), ("Sharper Supplies", SHARPER), ("Catnip", CATNIP),
    ("Radar Whiskers", RADAR), ("Catnip Party", PARTY), ("Lookout Post", LOOKOUT),
    ("Town Square", TOWN_SQUARE), ("Armoury", ARMOURY), ("Catnip Tea", CATNIP_TEA),
    ("Fur-ocious", FUROCIOUS), ("Team Spirit", TEAM_SPIRIT),
];

/// A cat's stats right now.
#[derive(Debug, Clone, PartialEq)]
pub struct Eff {
    pub range: f32,
    pub aps: f32,
    pub damage: u32,
    pub pierce: u32,
    pub dmg: Dmg,
    pub camo: bool,
    pub freeze_s: f32,
    pub blast: f32,
    /// Glue: fraction of speed taken away.
    pub slow: f32,
    pub bounces: u32,
    /// Village: money multiplier for pops by cats in its range.
    pub money: u32,
    pub sp: u32,
}

impl Eff {
    pub fn has(&self, s: u32) -> bool {
        self.sp & s != 0
    }

    fn apply(&mut self, u: &Upgrade) {
        let vals: Vec<&str> = u.value.split(',').map(str::trim).collect();
        let f = |i: usize| vals.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let st = u.stat.as_str();
        if st.starts_with("Pierce") && st.contains("Layers") {
            self.pierce = f(0) as u32;
            self.damage = f(1) as u32;
        } else if st.starts_with("Pierce") {
            self.pierce = f(0) as u32;
        } else if st.starts_with("Layers per hit") {
            self.damage = f(0) as u32;
            if st.contains("Damage type") {
                self.dmg = Dmg::parse(vals.get(1).unwrap_or(&""));
            }
        } else if st == "Damage type" {
            self.dmg = Dmg::parse(&u.value);
        } else if st == "Attacks per second" {
            self.aps *= f(0);
        } else if st == "Range" {
            self.range += f(0);
        } else if st == "Freeze time" {
            self.freeze_s *= f(0);
        } else if st == "Slow" {
            self.slow = f(0);
        } else if st == "Blast radius" {
            self.blast *= f(0);
        } else if st == "Bounces" {
            self.bounces = f(0) as u32;
        } else if st == "Money from pops" {
            self.money = f(0) as u32;
        }
        if matches!(u.name.as_str(), "Eagle Eye" | "Crystal Ball" | "X-Ray Vision") {
            self.camo = true;
        }
        if let Some(&(_, s)) = SPECIALS.iter().find(|(n, _)| *n == u.name) {
            self.sp |= s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loads_the_sheet() {
        let d = Data::load();
        assert_eq!(d.base.len(), 10);
        assert_eq!(d.ups.len(), 90);
        let e = d.eff(Kind::Dart, [3, 0, 2]);
        assert_eq!((e.pierce, e.damage, e.range, e.camo), (2, 5, 3.0, true));
        assert_eq!(d.eff(Kind::Ice, [0; 3]).pierce, 6);
        let s = d.eff(Kind::Sniper, [3, 0, 0]);
        assert_eq!((s.damage, s.dmg), (9, Dmg::Purrfect));
        assert!(d.eff(Kind::Super, [0, 3, 0]).has(ROBO));
    }
    #[test]
    fn three_paths_one_to_tier_3() {
        assert!(can_buy([2, 2, 0], 1));
        assert!(can_buy([2, 2, 0], 3));
        assert!(can_buy([3, 2, 2], 2) == false);
        assert!(can_buy([2, 2, 2], 3));
        assert!(!can_buy([3, 2, 0], 2));
        assert!(can_buy([3, 1, 0], 2));
        assert!(!can_buy([3, 0, 0], 1));
    }
}
