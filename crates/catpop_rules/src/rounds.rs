//! The 100 rounds (Rounds tab, exported to data/v2/rounds.csv).

use crate::bloons;

const ROUNDS_CSV: &str = include_str!("../../../data/v2/rounds.csv");

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub tier: usize,
    pub camo: bool,
    pub regrow: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// Several items take turns: "Black/Yellow" sends Black, Yellow, ...
    pub items: Vec<Item>,
    pub count: u32,
    pub gap_s: f32,
    pub delay_s: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Round {
    pub number: u32,
    pub groups: Vec<Group>,
}

impl Round {
    pub fn layers(&self) -> u64 {
        self.groups
            .iter()
            .map(|g| (0..g.count).map(|i| bloons::layers(g.items[i as usize % g.items.len()].tier) as u64).sum::<u64>())
            .sum()
    }
    /// Seconds from the first bloon to the last one entering.
    pub fn span(&self) -> f32 {
        self.groups.iter().map(|g| g.delay_s + g.count.saturating_sub(1) as f32 * g.gap_s).sum()
    }
}

/// "Camo Regrow Rainbow/White/Black": words in front of the first item
/// apply to every item; words in front of a later item apply to it alone.
pub fn parse_bloons(s: &str) -> Option<Vec<Item>> {
    let mut all = (false, false);
    let mut out = vec![];
    for (i, part) in s.split('/').enumerate() {
        let mut p = part.trim();
        let (mut camo, mut regrow) = (false, false);
        loop {
            if let Some(r) = p.strip_prefix("Camo ") {
                camo = true;
                p = r.trim_start();
            } else if let Some(r) = p.strip_prefix("Regrow ") {
                regrow = true;
                p = r.trim_start();
            } else {
                break;
            }
        }
        if i == 0 {
            all = (camo, regrow);
        }
        out.push(Item { tier: bloons::by_name(p)?, camo: camo || all.0, regrow: regrow || all.1 });
    }
    Some(out)
}

pub fn load() -> Vec<Round> {
    parse(ROUNDS_CSV)
}

pub fn parse(src: &str) -> Vec<Round> {
    let mut rounds: Vec<Round> = vec![];
    for line in src.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split(',').map(str::trim).collect();
        let n: u32 = f[0].parse().unwrap();
        let g = Group {
            items: parse_bloons(f[2]).unwrap_or_else(|| panic!("round {n}: unknown bloon {:?}", f[2])),
            count: f[3].parse().unwrap(),
            gap_s: f[4].parse().unwrap(),
            delay_s: f[5].parse().unwrap(),
        };
        match rounds.last_mut() {
            Some(r) if r.number == n => r.groups.push(g),
            _ => rounds.push(Round { number: n, groups: vec![g] }),
        }
    }
    rounds
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hundred_rounds() {
        let r = load();
        assert_eq!(r.len(), 100);
        assert_eq!(r[99].groups.len(), 1); // round 100: the Rainbow Fish Blimp debut
        let it = parse_bloons("Camo Regrow Rainbow/White/Camo Black").unwrap();
        assert!(it.iter().all(|i| i.camo && i.regrow));
        let it = parse_bloons("Ceramic/Rainbow/Camo White").unwrap();
        assert_eq!(it.iter().map(|i| i.camo).collect::<Vec<_>>(), [false, false, true]);
    }
}

/// Each round's pre-round comment and the new bloon it introduces (if any),
/// from data/v2/comments.csv. Index 0 is round 1.
pub fn comments() -> Vec<(String, String)> {
    let mut v = vec![(String::new(), String::new()); 100];
    for line in include_str!("../../../data/v2/comments.csv").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let mut f = line.splitn(3, '|');
        let (Some(r), Some(nb), Some(c)) = (f.next(), f.next(), f.next()) else { continue };
        if let Ok(r) = r.parse::<usize>() {
            if (1..=v.len()).contains(&r) {
                v[r - 1] = (nb.to_string(), c.to_string());
            }
        }
    }
    v
}
