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
    /// Share of speed a stall takes away (Ice 1 = a full stop, Glue 0.5).
    pub slow: f32,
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
        // Testing switch: PRICE_SCALE=0.6 scales every price.
        let scale: f32 = std::env::var("PRICE_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        let sc = |c: u32| ((c as f32 * scale / 25.0).round() * 25.0).max(25.0) as u32;
        let mut base = vec![];
        for f in rows(CATS_CSV, ',') {
            let k = Kind::parse(f[0]).expect("unknown cat");
            assert_eq!(k.i(), base.len(), "cats.csv must follow the Towers tab order");
            base.push(Base {
                // Testing switch: PRICE_Ninja=1200 and so on.
                cost: std::env::var(format!("PRICE_{}", f[0])).ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| sc(f[1].parse().unwrap())),
                range: num(f[2], 0.0),
                aps: num(f[3], 0.0),
                freeze_s: num(f[4], 0.0),
                slow: num(f[5], 0.0),
                blast: num(f[6], 0.0),
                damage: num(f[7], 0.0) as u32,
                pierce: num(f[8], 0.0) as u32,
                dmg: Dmg::parse(f[9]),
                camo: f[10] == "true",
                tile: f[11].parse().unwrap(),
            });
        }
        let ups = rows(UPGRADES_CSV, '|')
            .map(|f| {
                // Stat 1 / Value 1 and Stat 2 / Value 2, kept as comma lists.
                // Every number adds to its stat; a word sets it.
                let two = !f[5].is_empty();
                let join = |a: &str, b: &str| if two { format!("{a}, {b}") } else { a.to_string() };
                Upgrade {
                    kind: Kind::parse(f[0]).expect("unknown cat"),
                    path: f[1].parse().unwrap(),
                    tier: f[2].parse().unwrap(),
                    stat: join(f[3], f[5]),
                    change: join("Add", "Add"),
                    value: join(f[4], f[6]),
                    cost: sc(f[7].parse().unwrap()),
                    name: f[8].into(),
                }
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
            slow: b.slow,
            bounces: 0,
            money: 1.0,
            round_pay: 0,
            discount: 0.0,
            give_damage: 0,
            give_pierce: 0,
            give_speed: 0.0,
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
pub const HAIRBALL: u64 = 1 << 0;
pub const TRIPLE: u64 = 1 << 1;
pub const SCAREDY: u64 = 1 << 2;
pub const PERMAFROST: u64 = 1 << 3;
pub const BLIZZARD: u64 = 1 << 4;
pub const SNEEZE_FIT: u64 = 1 << 5;
pub const SNOW_GLOBE: u64 = 1 << 6;
pub const GLUE_HOSE: u64 = 1 << 7;
pub const GLUE_PUDDLE: u64 = 1 << 8;
pub const DOUBLE_BARREL: u64 = 1 << 9;
pub const FIREBALL: u64 = 1 << 10;
pub const BRAT_TAMER: u64 = 1 << 11;
pub const CRUMB: u64 = 1 << 12;
pub const FLASH: u64 = 1 << 13;
pub const CLONE: u64 = 1 << 14;
pub const SUN: u64 = 1 << 15;
pub const ROBO: u64 = 1 << 16;
pub const SHARPER: u64 = 1 << 17;
pub const CATNIP: u64 = 1 << 18;
pub const RADAR: u64 = 1 << 19;
pub const PARTY: u64 = 1 << 20;
pub const LOOKOUT: u64 = 1 << 21;
pub const TOWN_SQUARE: u64 = 1 << 22;
pub const ARMOURY: u64 = 1 << 23;
pub const CATNIP_TEA: u64 = 1 << 24;
pub const FUROCIOUS: u64 = 1 << 25;
pub const TEAM_SPIRIT: u64 = 1 << 26;

pub const PUDDLE: u64 = 1 << 27;
pub const CRIPPLE: u64 = 1 << 28;
pub const SEEKING: u64 = 1 << 29;
pub const CLIPPERS: u64 = 1 << 30;
pub const PURR_TRAINING: u64 = 1 << 31;
/// Glue Cat path 3, tier 3 (Thick And Creamy): glue sticks to Ceramics and Fish Blimps too.
pub const STICKY_BIG: u64 = 1 << 32;

const SPECIALS: [(&str, u64); 33] = [
    ("Hairball", HAIRBALL), ("Triple Darts", TRIPLE), ("Scaredy Cat", SCAREDY),
    ("Permafrost", PERMAFROST), ("Blizzard", BLIZZARD), ("Sneezing Fit", SNEEZE_FIT),
    ("Snow Globe", SNOW_GLOBE), ("Glue Hose", GLUE_HOSE), ("Glue Puddle", GLUE_PUDDLE),
    ("Double Barrel", DOUBLE_BARREL), ("Catnip Fireball", FIREBALL), ("Brat Tamer", BRAT_TAMER),
    ("Crumb Shot", CRUMB), ("Flash Bomb", FLASH), ("Shadow Clone (old)", CLONE), ("Sun Cat", SUN),
    ("Robo Cat", ROBO), ("Sharper Supplies", SHARPER), ("Catnip", CATNIP),
    ("Radar Whiskers", RADAR), ("Catnip Party", PARTY), ("Lookout Post", LOOKOUT),
    ("Town Square", TOWN_SQUARE), ("Armoury", ARMOURY), ("Catnip Tea", CATNIP_TEA),
    ("Fur-ocious", FUROCIOUS), ("Team Spirit", TEAM_SPIRIT), ("Glue Puddle", PUDDLE),
    ("Cripple Fish", CRIPPLE), ("Sharingan", SEEKING), ("Hedge Clippers", CLIPPERS),
    ("Purr-fect Training", PURR_TRAINING), ("Last Kitten Of Krypton", SUN),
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
    pub money: f32,
    /// Village: money it pays after every round.
    pub round_pay: u32,
    /// Village: share taken off cats bought or upgraded in its range.
    pub discount: f32,
    /// Village: damage, pierce and speed added to every cat in its range.
    pub give_damage: u32,
    pub give_pierce: u32,
    pub give_speed: f32,
    pub sp: u64,
}

impl Eff {
    pub fn has(&self, s: u64) -> bool {
        self.sp & s != 0
    }

    fn apply(&mut self, u: &Upgrade) {
        // One row can change several stats: "Damage, Range" / "Add" / "1, 0.5".
        let split = |x: &str| x.split(',').map(str::trim).map(String::from).collect::<Vec<_>>();
        // "Special" takes no number, so it's skipped when pairing stats with values.
        let (mut stats, mut changes, mut vals) = (split(&u.stat), split(&u.change), split(&u.value));
        if stats.len() > 1 && stats[0].eq_ignore_ascii_case("special") {
            stats.remove(0);
            if changes.len() > 1 { changes.remove(0); }
            if vals.len() > 1 { vals.remove(0); }
        }
        for (i, st) in stats.iter().enumerate() {
            let ch = changes.get(i).or(changes.first()).map(String::as_str).unwrap_or("");
            let v = vals.get(i).map(String::as_str).unwrap_or("");
            let f = v.parse::<f32>().unwrap_or(0.0);
            // Labels are matched whatever their capitals ("Set To" = "Set to").
            let ch = ch.to_ascii_lowercase();
            let add = ch.starts_with("add");
            let num = |cur: f32| if add { cur + f } else if ch.starts_with("multiply") { cur * f } else { f };
            match st.to_ascii_lowercase().as_str() {
                "damage" | "layers per hit" => self.damage = num(self.damage as f32) as u32,
                s if s.starts_with("pierce") => self.pierce = num(self.pierce as f32) as u32,
                "speed" | "attacks per second" => self.aps = num(self.aps),
                "range" => self.range = num(self.range),
                "stall duration" | "freeze time" => self.freeze_s = num(self.freeze_s),
                "slow" => self.slow = num(self.slow),
                "blast radius" => self.blast = num(self.blast),
                "bounces" => self.bounces = num(self.bounces as f32) as u32,
                "damage type" => self.dmg = Dmg::parse(v),
                "camo detection" => self.camo = true,
                "money from pops" => self.money = num(self.money),
                "money per round" => self.round_pay = num(self.round_pay as f32) as u32,
                "discount" => self.discount = f,
                "damage (cats in range)" => self.give_damage = num(self.give_damage as f32) as u32,
                "pierce (cats in range)" => self.give_pierce = num(self.give_pierce as f32) as u32,
                "speed (cats in range)" => self.give_speed = num(self.give_speed),
                _ => {}
            }
        }
        // Specials go by slot, so the sheet's names can change freely.
        if u.stat.to_ascii_lowercase().contains("special") {
            let s = match (u.kind, u.path, u.tier) {
                (Kind::Dart, 3, 3) => HAIRBALL,
                (Kind::Ice, 3, 3) => BLIZZARD,
                (Kind::Cannon, 3, 3) => DOUBLE_BARREL,
                (Kind::Wizard, 3, 3) => BRAT_TAMER,
                (Kind::Sniper, 3, 3) => CRIPPLE,
                (Kind::Ninja, 3, 3) => SEEKING,
                (Kind::Village, 3, 2) => CLIPPERS,
                (Kind::Village, 3, 3) => PURR_TRAINING,
                (Kind::Super, 3, 3) => SUN,
                _ => SPECIALS.iter().find(|(n, _)| *n == u.name).map_or(0, |&(_, s)| s),
            };
            self.sp |= s;
        }
        // Thick And Creamy (Glue path 3, tier 3): besides its slow, the glue
        // sticks to Ceramics and Fish Blimps too.
        if (u.kind, u.path, u.tier) == (Kind::Glue, 3, 3) {
            self.sp |= STICKY_BIG;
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
        assert_eq!((e.damage, e.pierce, e.range), (3, 3, 3.0));
        let s = d.eff(Kind::Sniper, [0, 0, 2]);
        assert_eq!((s.camo, s.dmg), (true, Dmg::Purrfect));
        let sup = d.eff(Kind::Super, [2, 0, 1]);
        assert_eq!((sup.damage, sup.pierce, sup.range), (3, 3, 9.0));
        assert_eq!(d.eff(Kind::Glue, [1, 0, 0]).freeze_s, 1.0);
        assert_eq!(d.eff(Kind::Glue, [0, 0, 3]).slow, 0.75);
        let plasma = d.eff(Kind::Super, [0, 0, 3]);
        assert!(plasma.has(SUN));
        assert_eq!(plasma.range, 5.0 + 3.0 + 1.0 + 1.0);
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
