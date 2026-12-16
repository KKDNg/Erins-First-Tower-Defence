//! Bloon tiers from the Bloons tab, in ascending order of layers:
//! Red .. White (0-8), Rainbow (9), Ceramic (10), then the ten Fish
//! Blimps Red .. Rainbow (11-20).

pub const N: usize = 21;
pub const BLACK: usize = 7;
pub const WHITE: usize = 8;
pub const VIOLET: usize = 6;
pub const RAINBOW: usize = 9;
pub const CERAMIC: usize = 10;
pub const FISH: usize = 11;
pub const BLACK_FISH: usize = 18;
pub const WHITE_FISH: usize = 19;

pub const NAMES: [&str; N] = [
    "Red", "Orange", "Yellow", "Green", "Blue", "Indigo", "Violet", "Black", "White", "Rainbow", "Ceramic",
    "Red Fish Blimp", "Orange Fish Blimp", "Yellow Fish Blimp", "Green Fish Blimp", "Blue Fish Blimp",
    "Indigo Fish Blimp", "Violet Fish Blimp", "Black Fish Blimp", "White Fish Blimp", "Rainbow Fish Blimp",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dmg {
    Physical,
    Magical,
    Stall,
    Purrfect,
    Support,
}

impl Dmg {
    pub fn parse(s: &str) -> Dmg {
        match s.trim() {
            "Physical" => Dmg::Physical,
            "Magical" => Dmg::Magical,
            "Stall" => Dmg::Stall,
            "Purrfect" | "Purr-fect" => Dmg::Purrfect,
            _ => Dmg::Support,
        }
    }
}

pub fn by_name(s: &str) -> Option<usize> {
    NAMES.iter().position(|n| n.eq_ignore_ascii_case(s.trim()))
}

pub fn is_fish(t: usize) -> bool {
    t >= FISH
}

const BLOONS_CSV: &str = include_str!("../../../data/v2/bloons.csv");

/// One row of data/v2/bloons.csv: speed (Bloons tab) and hits to pop
/// (Hits To Pop in the Bloons tab: 1, a Ceramic's clay shell, a Fish Blimp's HP).
fn table() -> &'static [(f32, u32); N] {
    static T: std::sync::OnceLock<[(f32, u32); N]> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut v = [(0.0, 0); N];
        for line in BLOONS_CSV.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split(',').map(str::trim).collect();
            let i = by_name(f[0]).unwrap_or_else(|| panic!("unknown bloon {}", f[0]));
            v[i] = (f[1].parse().expect("speed"), f[2].parse().expect("hits"));
        }
        assert!(v.iter().all(|&(s, h)| s > 0.0 && h > 0), "every bloon needs a speed and hits");
        v
    })
}

/// Cells per second.
pub fn speed(t: usize) -> f32 {
    table()[t].0
}

/// Hits the tier takes before it pops.
pub fn hits(t: usize) -> u32 {
    table()[t].1
}

/// What it pops into. The first child carries on as the same bloon.
pub fn children(t: usize) -> &'static [usize] {
    const C: [&[usize]; N] = [
        &[], &[0], &[1], &[2], &[3], &[4], &[5], &[6, 6], &[6, 6],
        &[6, 5, 4, 3, 2, 1, 0],
        &[9; 5],
        &[10; 5],
        &[11], &[12], &[13], &[14], &[15], &[16], &[17, 17], &[17, 17],
        &[17, 16, 15, 14, 13, 12, 11],
    ];
    C[t]
}

/// Lives lost if it escapes: one per layer, like its cash (Bloons tab).
pub fn lives(t: usize) -> u32 {
    layers(t)
}

/// Total hits to clear it completely.
pub fn layers(t: usize) -> u32 {
    hits(t) + children(t).iter().map(|&c| layers(c)).sum::<u32>()
}

/// Money for clearing it: $1 a layer, shell hits included.
pub fn cash(t: usize) -> u32 {
    layers(t)
}

/// A Regrow bloon grows back one tier at a time, up to where it started,
/// and never past Violet.
pub fn grows_into(t: usize) -> Option<usize> {
    (t < VIOLET).then_some(t + 1)
}

/// Black (and the Black Fish Blimp) shrug off Magical; White (and its
/// Fish Blimp) shrug off Physical; Ceramics and Fish Blimps can't be
/// frozen or glued.
pub fn immune(t: usize, d: Dmg) -> bool {
    match d {
        Dmg::Magical => t == BLACK || t == BLACK_FISH,
        Dmg::Physical => t == WHITE || t == WHITE_FISH,
        Dmg::Stall => t >= CERAMIC,
        Dmg::Purrfect => false,
        Dmg::Support => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_the_bloons_tab() {
        assert_eq!(layers(7), 15);
        assert_eq!(layers(8), 15);
        assert_eq!(layers(RAINBOW), 29);
        assert_eq!(layers(CERAMIC), 155);
        assert_eq!(layers(FISH), 825);
        assert_eq!(layers(FISH + 6), 2175);
        assert_eq!(layers(FISH + 7), 4750);
        assert_eq!(layers(FISH + 9), 10125);
        assert_eq!(grows_into(VIOLET), None);
        assert!((speed(N - 1) - 4.0).abs() < 1e-5);
        assert!((speed(FISH) - 2.0).abs() < 1e-5);
    }
}
