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
        let mut ups: Vec<Upgrade> = rows(UPGRADES_CSV, '|')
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
        // Kept in the order of the Upgrades tab (cat, path, tier), so one is found without searching.
        ups.sort_by_key(|u| Data::slot(u.kind, u.path, u.tier));
        assert!(ups.iter().enumerate().all(|(i, u)| Data::slot(u.kind, u.path, u.tier) == Some(i)), "every cat needs 3 paths of 4 tiers");
        Data { base, ups }
    }

    pub fn base(&self, k: Kind) -> &Base {
        &self.base[k.i()]
    }

    /// Where an upgrade is in `ups`.
    fn slot(k: Kind, path: u8, tier: u8) -> Option<usize> {
        ((1..=3).contains(&path) && (1..=4).contains(&tier)).then(|| k.i() * 12 + (path as usize - 1) * 4 + tier as usize - 1)
    }

    pub fn up(&self, k: Kind, path: u8, tier: u8) -> Option<&Upgrade> {
        self.ups.get(Data::slot(k, path, tier)?)
    }

    pub fn up_mut(&mut self, k: Kind, path: u8, tier: u8) -> Option<&mut Upgrade> {
        self.ups.get_mut(Data::slot(k, path, tier)?)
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
            discount: 0.0,
            give_speed: 0.0,
            income: 0,
            sp: 0,
            x: Sp::default(),
        };
        for path in 1..=3u8 {
            for tier in 1..=bought[path as usize - 1] {
                let Some(u) = self.up(k, path, tier) else { continue };
                e.apply(u);
            }
        }
        // Glue never stops a bloon completely, or one cat could hold a Fish Blimp for good.
        if k == Kind::Glue {
            e.slow = e.slow.min(GLUE_MAX_SLOW);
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
/// Stall cats that can also freeze or glue Fish Blimps (Ice Cat's Mahapadma, Glue Cat's Size Queen).
pub const STICKY_BIG: u64 = 1 << 0;
/// Cat Cafe path 2 (his design, 27 Dec): while a bloon is in the Cafe's circle its ability stops working, and it comes back when the bloon leaves.
/// Regrow (Pest Control), Camo (Camo Menu), Lightning (Decaf) and Fortified (Can Opener).
pub const NO_REGROW: u64 = 1 << 4;
pub const NO_CAMO: u64 = 1 << 5;
pub const NO_LIGHTNING: u64 = 1 << 6;
pub const NO_FORTIFIED: u64 = 1 << 7;
/// Cat Cafe path 3: every layer popped in its circle pays $1 more (Moneymaker).
pub const MONEYMAKER: u64 = 1 << 8;
/// Cat Cafe path 3: 6.7% interest after every round on the money deposited, rounded down, until the savings are full (his answers, 28 Dec); every Cafe with it has savings of its own (S&Purr 500).
pub const INTEREST: u64 = 1 << 9;
/// What it pays on every $1000.
pub const INTEREST_PER_1000: u64 = 67;
/// The most that can be deposited in one Cafe in one round; taking money out has no limit.
pub const DEPOSIT_MAX: u64 = 2323;
/// The most one Cafe's savings can hold: five digits, so they always fit their button. Full savings earn nothing more (the owner's rule, 28 Dec).
pub const SAVINGS_MAX: u64 = 99_999;
/// The most selling a cat gives back, for the same reason (the owner's rule, 28 Dec). Only a Cafe with a lot of savings can be worth more.
pub const SELL_MAX: u64 = 99_999;
/// Cat Cafe: cats in range pop Black and White too (Barista Cat).
pub const PURR_TRAINING: u64 = 1 << 2;
/// Glue slows bloons by 75% at most.
pub const GLUE_MAX_SLOW: f32 = 0.75;
/// Cat Cafe path 3: money paid after every round (Loyalty Card).
pub const INCOME_1: u32 = 23;

/// Special abilities built in by slot (cat, path, tier); the sheet's Effect text says what they do.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sp {
    /// Every Nth attack is a critical hit (double damage).
    pub crit_every: u32,
    /// Cells a hit bloon is pushed back along the track.
    pub knock: f32,
    pub strip_regrow: bool,
    /// Tack Cat's fire hits everything in its circle at once, up to its Pierce, not in eight directions (the owner's rule).
    pub fire_ring: bool,
    /// Seconds a hit bloon is stunned.
    pub stun_hit: f32,
    /// Hit bloons burn: one layer a second for 3 s.
    pub burn: bool,
    /// Extra bloons a hit chains to (and briefly stuns).
    pub chain: u32,
    /// Every 5th attack stuns the bloons around the target.
    pub quake: bool,
    /// Susanoo: every 4th swing of the sword is a giant one (3 more bloons, pierce 6).
    pub crows: bool,
    /// Susanoo: each sword also hits up to 3 bloons beside the one it struck, as far as its Blast reaches.
    pub cleave: bool,
    /// Every 4th attack throws an explosive tag.
    pub bomb: bool,
    /// Every 3.5 s the strongest bloon is tagged and blasted.
    pub amaterasu: bool,
    /// Bloons in range are slowed a little.
    pub cold_aura: bool,
    /// Can freeze a bloon right after it thaws.
    pub rethaw: bool,
    /// Bloons stay slow after thawing.
    pub slow_thaw: bool,
    /// Bloons it freezes take 1 more damage from every hit until they thaw (Mahapadma).
    pub brittle: bool,
    /// Bloons hit take one extra layer from every cat's attacks.
    pub vuln: bool,
    /// A glued bloon that pops stuns the bloons around it.
    pub glue_party: bool,
    /// Glue carries on into what pops out of a glued bloon (Tied Up).
    pub carry: bool,
    /// Glued Fish Blimps take 23% more damage (Weighted Blanket).
    pub amp: bool,
    /// Hits slow Fish Blimps even though they can't be glued.
    pub cripple: bool,
    /// Glued bloons lose a layer every 3 s while the glue lasts (Slow Drip).
    pub acid: bool,
    /// A bloon that pops while glued leaves an acid puddle on the track (Money Shot).
    pub puddle: bool,
    /// Every 8 s a crow decoy pushes bloons back and stalls them 0.8 s.
    pub decoy: bool,
}

/// A cat's stats right now.
#[derive(Debug, Clone, PartialEq)]
pub struct Eff {
    pub x: Sp,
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
    /// Cat Cafe: share taken off cats bought or upgraded in its range.
    pub discount: f32,
    /// Cat Cafe: speed added (as a share) to every cat in its range.
    pub give_speed: f32,
    /// Cat Cafe: money paid into the bank after every round.
    pub income: u32,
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
            (Kind::Glue, 3, 3) | (Kind::Ice, 1, 3) => self.sp |= STICKY_BIG,
            // Hissy Fit and Ring Of Fire: fire hits as both Physical and Magical (the owner's rule).
            (Kind::Tack, 1, 3) => self.dmg = Dmg::Purrfect,
            // Plasma Vision: from here on Super Cat pops both Black and White (the owner's rule).
            (Kind::Super, 1, 2) => self.dmg = Dmg::Purrfect,
            // Early quality of life: these fix the one colour each cat can't pop (Lasagna Belly, Jasmine Tea, Heavy Bombs, Choc-Chip, Phoenix Fire).
            (Kind::Dart, 1, 2) | (Kind::Mage, 3, 2) | (Kind::Cannon, 1, 2) | (Kind::Sniper, 1, 1) | (Kind::Ninja, 3, 1) => self.dmg = Dmg::Purrfect,
            (Kind::Cafe, 1, 2) => self.give_speed += 0.10,
            (Kind::Cafe, 1, 3) => {
                self.give_speed += 0.10;
                self.sp |= PURR_TRAINING;
            }
            (Kind::Cafe, 1, 4) => {
                self.give_speed += 0.30;
            }
            // Path 2 switches off what makes a bloon special, inside the circle.
            (Kind::Cafe, 2, 1) => self.sp |= NO_REGROW,
            (Kind::Cafe, 2, 2) => self.sp |= NO_CAMO,
            (Kind::Cafe, 2, 3) => self.sp |= NO_LIGHTNING,
            (Kind::Cafe, 2, 4) => self.sp |= NO_FORTIFIED,
            // Path 3 is money: a fixed income, a discount, $1 more a layer popped in the circle, interest.
            (Kind::Cafe, 3, 1) => self.income += INCOME_1,
            (Kind::Cafe, 3, 2) => self.discount = 0.10,
            (Kind::Cafe, 3, 3) => self.sp |= MONEYMAKER,
            (Kind::Cafe, 3, 4) => self.sp |= INTEREST,
            _ => {}
        }
        // The other specials.
        let x = &mut self.x;
        match (u.kind, u.path, u.tier) {
            (Kind::Dart, 3, 3) => x.crit_every = 10,
            (Kind::Dart, 3, 4) => x.crit_every = 5,
            (Kind::Mage, 1, 3) => (x.knock, x.strip_regrow) = (0.4, true),
            (Kind::Mage, 2, 4) => x.quake = true,
            (Kind::Tack, 1, 3) => { x.burn = true; x.fire_ring = true; }
            (Kind::Mage, 3, 3) | (Kind::Ninja, 3, 3) => x.burn = true,
            (Kind::Mage, 3, 4) => x.chain = 4,
            (Kind::Cannon, 1, 3) => x.knock = 0.5,
            (Kind::Cannon, 1, 4) => x.stun_hit = 1.0,
            (Kind::Sniper, 1, 4) => x.cripple = true,
            (Kind::Glue, 1, 2) => x.acid = true,
            (Kind::Glue, 1, 4) => { x.puddle = true; }
            (Kind::Ninja, 2, 3) => x.decoy = true,
            (Kind::Glue, 3, 3) => x.glue_party = true,
            (Kind::Glue, 2, 2) => x.carry = true,
            (Kind::Glue, 3, 4) => x.amp = true,
            (Kind::Ice, 2, 3) => x.slow_thaw = true,
            (Kind::Ice, 1, 3) => x.strip_regrow = true,
            (Kind::Ice, 1, 4) => x.brittle = true,
            (Kind::Ice, 2, 2) => x.cold_aura = true,
            (Kind::Ice, 2, 4) => x.rethaw = true,
            (Kind::Ninja, 1, 4) => (x.crows, x.cleave) = (true, true),
            (Kind::Ninja, 2, 2) => x.strip_regrow = true,
            (Kind::Ninja, 2, 4) => x.vuln = true,
            (Kind::Ninja, 3, 2) => x.bomb = true,
            (Kind::Ninja, 3, 4) => x.amaterasu = true,
            (Kind::Super, 3, 1) => x.knock = 0.3,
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
        // Dart: Chonky Paws (+1 pierce), Lasagna Belly, then Window Perch (+0.5 range), Vacant Stare (camo).
        let e = d.eff(Kind::Dart, [2, 0, 2]);
        assert_eq!((e.damage, e.pierce, e.blimp, e.range, e.camo), (1, 2, 0, 3.0, true));
        let s = d.eff(Kind::Sniper, [4, 0, 0]);
        assert_eq!((s.damage, s.blimp), (31, 8));
        let sup = d.eff(Kind::Super, [0, 2, 4]);
        assert_eq!(sup.range, 7.5);
        assert_eq!(d.eff(Kind::Tack, [0, 0, 4]).projectiles, 32);
        assert!(d.eff(Kind::Ice, [3, 0, 0]).has(STICKY_BIG));
        assert!(d.eff(Kind::Glue, [0, 0, 3]).has(STICKY_BIG));
    }

    #[test]
    fn specials_follow_their_slots() {
        let d = Data::load();
        // Early quality of life: every cat that pops can fix the colour it can't pop by tier 2, except Tack Cat (tier 3).
        for (k, b) in [(Kind::Dart, [2, 0, 0]), (Kind::Mage, [0, 0, 2]), (Kind::Cannon, [2, 0, 0]), (Kind::Sniper, [1, 0, 0]), (Kind::Ninja, [0, 0, 1]), (Kind::Super, [2, 0, 0])] {
            assert_ne!(d.eff(k, [0; 3]).dmg, Dmg::Purrfect);
            assert_eq!(d.eff(k, b).dmg, Dmg::Purrfect, "{k:?}");
        }
        // Only low-cost cats can see Camo, and Super Cat's X-Ray Vision and Ninja Cat's Sharingan Gaze (the owner's rule).
        for k in Kind::ALL {
            let sees = d.eff(k, [2, 2, 2]).camo && k != Kind::Cafe;
            assert_eq!(sees, matches!(k, Kind::Dart | Kind::Mage | Kind::Tack | Kind::Cannon | Kind::Sniper | Kind::Ninja | Kind::Super), "{k:?}");
            assert!(!d.eff(k, [0; 3]).camo);
        }
        assert_eq!(d.eff(Kind::Tack, [2, 2, 2]).dmg, Dmg::Physical);
        assert_eq!(d.eff(Kind::Tack, [3, 2, 2]).dmg, Dmg::Purrfect);
        assert_eq!(d.eff(Kind::Tack, [4, 2, 2]).dmg, Dmg::Purrfect);
        assert_eq!(d.eff(Kind::Tack, [2, 4, 2]).dmg, Dmg::Physical);
        assert_eq!(d.eff(Kind::Super, [1, 4, 2]).dmg, Dmg::Physical);
        assert_eq!(d.eff(Kind::Super, [2, 0, 0]).dmg, Dmg::Purrfect);
        assert_eq!(d.eff(Kind::Super, [2, 4, 2]).dmg, Dmg::Purrfect);
        assert_eq!(d.eff(Kind::Dart, [0, 0, 4]).x.crit_every, 5);
        assert_eq!(d.eff(Kind::Mage, [0, 0, 4]).x.chain, 4);
        assert!(d.eff(Kind::Ninja, [0, 4, 0]).x.vuln);
        assert!(d.eff(Kind::Ninja, [0, 0, 4]).x.amaterasu);
        assert!(!d.eff(Kind::Ice, [0, 1, 0]).x.cold_aura);
        assert!(d.eff(Kind::Ice, [0, 2, 0]).x.cold_aura);
    }

    /// The owner's rule: multiples of 50 up to 1000 and of 250 from there, so 10% off is a whole number. Shop prices rise from cat to cat, and tiers rise along each path.
    #[test]
    fn prices_keep_to_the_steps() {
        let d = Data::load();
        let ok = |p: u32| p > 0 && p % if p < 1000 { 50 } else { 250 } == 0;
        let mut shop = 0;
        for k in Kind::ALL {
            let base = d.base(k).cost as u32;
            assert!(ok(base) && base > shop, "{k:?} {base}");
            shop = base;
            for path in 1..=3 {
                let mut last = 0;
                for tier in 1..=4 {
                    let p = d.up(k, path, tier).unwrap().cost as u32;
                    assert!(ok(p) && p > last, "{k:?} {path}-{tier} {p}");
                    last = p;
                }
            }
        }
    }

    /// The cards hold eight circles of 4 points, and some cat fills each of them exactly (the owner's rule, 28 Dec).
    /// Range is a circle a cell: 7.5 is the most, as all 8 are Sniper Cookie's, without counting a Cat Cafe's help, which the circles never show.
    #[test]
    fn every_build_keeps_to_the_stat_limits() {
        let d = Data::load();
        let mut top = (0, 0, 0, 0.0f32, 0.0f32);
        for k in Kind::ALL {
            for b in (0..125u32).map(|n| [(n % 5) as u8, (n / 5 % 5) as u8, (n / 25) as u8]) {
                if b.iter().filter(|&&t| t > SIDE_TIER).count() > 1 {
                    continue;
                }
                let e = d.eff(k, b);
                let range = if k == Kind::Sniper { 0.0 } else { e.range };
                top = (top.0.max(e.damage), top.1.max(e.blimp), top.2.max(e.pierce), top.3.max(e.aps), top.4.max(range));
            }
        }
        assert_eq!(top, (32, 32, 32, 32.0, 7.5));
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
