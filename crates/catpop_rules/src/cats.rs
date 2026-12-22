//! The ten cats (Towers tab) and their three upgrade paths of four tiers (Upgrades tab).

use crate::bloons::Dmg;

const CATS_CSV: &str = include_str!("../../../data/v2/cats.csv");
const UPGRADES_CSV: &str = include_str!("../../../data/v2/upgrades.csv");

/// In the Towers tab's order (the shop order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Dart,
    Mage,
    Tack,
    Cannon,
    Sniper,
    Cafe,
    Glue,
    Ice,
    Ninja,
    Super,
}

impl Kind {
    pub const ALL: [Kind; 10] = [
        Kind::Dart, Kind::Mage, Kind::Tack, Kind::Cannon, Kind::Sniper,
        Kind::Cafe, Kind::Glue, Kind::Ice, Kind::Ninja, Kind::Super,
    ];
    pub fn i(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        ["Dart", "Mage", "Tack", "Cannon", "Sniper", "Cafe", "Glue", "Ice", "Ninja", "Super"][self.i()]
    }
    pub fn full_name(self) -> &'static str {
        [
            "Dart Cat", "Mage Cat", "Tack Cat", "Cannon Cat", "Sniper Cookie",
            "Cat Cafe", "Glue Cat", "Ice Cat", "Ninja Cat", "Super Cat",
        ][self.i()]
    }
    pub fn parse(s: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(s.trim()))
    }
}

/// Highest tier on a path, and the most tiers the other paths can reach.
pub const TOP_TIER: u8 = 4;
pub const SIDE_TIER: u8 = 2;

#[derive(Debug, Clone)]
pub struct Base {
    pub cost: u32,
    /// Cells from the centre of the cat.
    pub range: f32,
    pub aps: f32,
    pub freeze_s: f32,
    /// Share of speed a stall takes away (Ice 1 = a full stop, Glue 0.5).
    pub slow: f32,
    pub blast: f32,
    pub damage: u32,
    pub blimp: u32,
    pub pierce: u32,
    pub projectiles: u32,
    pub dmg: Dmg,
    pub camo: bool,
    /// Width of the square tile in cells (Dart 2, the others 1).
    pub tile: i32,
}

/// One row of the Upgrades tab: every number is added to the cat's stat.
#[derive(Debug, Clone)]
pub struct Upgrade {
    pub kind: Kind,
    pub path: u8,
    pub tier: u8,
    pub cost: u32,
    pub damage: u32,
    pub blimp: u32,
    pub pierce: u32,
    pub speed: f32,
    pub range: f32,
    pub blast: f32,
    pub stall: f32,
    pub slow: f32,
    pub camo: bool,
    pub projectiles: u32,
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
        let num = |s: &str| s.parse::<f32>().unwrap_or(0.0);
        // Testing switch: PRICE_SCALE=0.6 scales every price.
        let scale: f32 = std::env::var("PRICE_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        let sc = |c: u32| ((c as f32 * scale / 5.0).round() * 5.0).max(5.0) as u32;
        let mut base = vec![];
        for f in rows(CATS_CSV, ',') {
            let k = Kind::parse(f[0]).expect("unknown cat");
            assert_eq!(k.i(), base.len(), "cats.csv must follow the Towers tab order");
            base.push(Base {
                // Testing switch: PRICE_Ninja=1200 and so on.
                cost: std::env::var(format!("PRICE_{}", f[0])).ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| sc(f[1].parse().unwrap())),
                range: num(f[2]),
                aps: num(f[3]),
                freeze_s: num(f[4]),
                slow: num(f[5]),
                blast: num(f[6]),
                damage: num(f[7]) as u32,
                blimp: num(f[8]) as u32,
                pierce: num(f[9]) as u32,
                projectiles: num(f[10]) as u32,
                dmg: Dmg::parse(f[11]),
                camo: f[12] == "true",
                tile: f[13].parse().unwrap(),
            });
        }
        let ups = rows(UPGRADES_CSV, '|')
            .map(|f| Upgrade {
                kind: Kind::parse(f[0]).expect("unknown cat"),
                path: f[1].parse().unwrap(),
                tier: f[2].parse().unwrap(),
                damage: num(f[3]) as u32,
                blimp: num(f[4]) as u32,
                pierce: num(f[5]) as u32,
                speed: num(f[6]),
                range: num(f[7]),
                blast: num(f[8]),
                stall: num(f[9]),
                slow: num(f[10]),
                camo: f[11] == "1",
                projectiles: num(f[12]) as u32,
                cost: sc(f[13].parse().unwrap()),
                name: f[14].into(),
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

    /// Stats with upgrades bought (no Cat Cafe help yet).
    pub fn eff(&self, k: Kind, bought: [u8; 3]) -> Eff {
        let b = self.base(k);
        let mut e = Eff {
            range: b.range,
            aps: b.aps,
            damage: b.damage,
            blimp: b.blimp,
            pierce: b.pierce,
            projectiles: b.projectiles,
            dmg: b.dmg,
            camo: b.camo,
            freeze_s: b.freeze_s,
            blast: b.blast,
            slow: b.slow,
            money: 1.0,
            discount: 0.0,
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
/// be used (unlike BTD6, which allows two), but only one can pass tier 2.
pub fn can_buy(bought: [u8; 3], path: u8) -> bool {
    let p = path as usize - 1;
    if path == 0 || path > 3 || bought[p] >= TOP_TIER {
        return false;
    }
    let mut after = bought;
    after[p] += 1;
    // One path can go to tier 4; the other two stop at tier 2.
    after.iter().filter(|&&t| t > SIDE_TIER).count() <= 1
}

// Specials built in by slot (everything else comes from the sheet's columns).
/// Stall cats that can also hit Fish Blimps (Ice Cat's Absolute Frost, Glue Cat's Blimp Glue).
pub const STICKY_BIG: u64 = 1 << 0;
/// Cat Cafe: bloons in range stop regrowing (Pest Control).
pub const CLIPPERS: u64 = 1 << 1;
/// Cat Cafe: cats in range deal Purr-fect damage (Secret Menu).
pub const PURR_TRAINING: u64 = 1 << 2;
/// Cat Cafe: every 20 s, cats in range attack faster for 5 s (Double Espresso).
pub const PARTY: u64 = 1 << 3;

/// A cat's stats right now.
#[derive(Debug, Clone, PartialEq)]
pub struct Eff {
    pub range: f32,
    pub aps: f32,
    pub damage: u32,
    /// Extra layers against Fish Blimps.
    pub blimp: u32,
    pub pierce: u32,
    pub projectiles: u32,
    pub dmg: Dmg,
    pub camo: bool,
    pub freeze_s: f32,
    pub blast: f32,
    /// Share of speed a stall takes away.
    pub slow: f32,
    /// Cat Cafe: money multiplier for pops by cats in its range.
    pub money: f32,
    /// Cat Cafe: share taken off cats bought or upgraded in its range.
    pub discount: f32,
    /// Cat Cafe: speed added (as a share) to every cat in its range.
    pub give_speed: f32,
    pub sp: u64,
}

impl Eff {
    pub fn has(&self, s: u64) -> bool {
        self.sp & s != 0
    }

    fn apply(&mut self, u: &Upgrade) {
        self.damage += u.damage;
        self.blimp += u.blimp;
        self.pierce += u.pierce;
        self.aps += u.speed;
        self.range += u.range;
        self.blast += u.blast;
        self.freeze_s += u.stall;
        self.slow = (self.slow + u.slow).min(1.0);
        self.projectiles += u.projectiles;
        self.camo |= u.camo;
        // Slot specials. The Cat Cafe's buffs have no columns, so they live here.
        match (u.kind, u.path, u.tier) {
            (Kind::Glue, 3, 3) | (Kind::Ice, 1, 4) => self.sp |= STICKY_BIG,
            (Kind::Cafe, 1, 2) => self.give_speed += 0.10,
            (Kind::Cafe, 1, 3) => self.give_speed += 0.10,
            (Kind::Cafe, 1, 4) => self.give_speed += 0.20,
            (Kind::Cafe, 2, 1) => self.sp |= CLIPPERS,
            (Kind::Cafe, 2, 3) => self.sp |= PURR_TRAINING,
            (Kind::Cafe, 2, 4) => self.sp |= PARTY,
            (Kind::Cafe, 3, 1) => self.discount = 0.10,
            (Kind::Cafe, 3, 2) => self.discount = 0.15,
            (Kind::Cafe, 3, 3) => self.money = 1.25,
            (Kind::Cafe, 3, 4) => self.money = 1.5,
            _ => {}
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
        assert_eq!(d.ups.len(), 120);
        // Dart: Chonky Paws (+1 pierce), Fat Cat Energy, then Window Perch (+0.5 range), Eagle Eyes (camo).
        let e = d.eff(Kind::Dart, [2, 0, 2]);
        assert_eq!((e.damage, e.pierce, e.blimp, e.range, e.camo), (1, 2, 1, 3.0, true));
        let s = d.eff(Kind::Sniper, [4, 0, 0]);
        assert_eq!((s.damage, s.blimp), (12, 20));
        let sup = d.eff(Kind::Super, [0, 2, 4]);
        assert_eq!(sup.range, 6.0 + 2.0);
        assert_eq!(d.eff(Kind::Tack, [0, 0, 4]).projectiles, 32);
        assert!(d.eff(Kind::Ice, [4, 0, 0]).has(STICKY_BIG));
        assert!(d.eff(Kind::Glue, [0, 0, 3]).has(STICKY_BIG));
    }

    #[test]
    fn three_paths_one_to_tier_4() {
        assert!(can_buy([2, 2, 0], 1));
        assert!(can_buy([2, 2, 0], 3));
        assert!(can_buy([3, 2, 2], 1));
        assert!(!can_buy([3, 2, 2], 2));
        assert!(!can_buy([3, 0, 0], 4));
        assert!(!can_buy([4, 0, 0], 1));
        assert!(can_buy([3, 1, 0], 2));
        assert!(!can_buy([3, 2, 2], 4));
        assert!(!can_buy([2, 2, 2], 4));
    }
}
