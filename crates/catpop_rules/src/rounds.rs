//! The 100 rounds (Rounds tab, exported to data/v2/rounds.csv).

use crate::bloons;

const ROUNDS_CSV: &str = include_str!("../../../data/v2/rounds.csv");

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub tier: usize,
    pub camo: bool,
    pub regrow: bool,
    pub lightning: bool,
    pub fortified: bool,
}

/// How many more hits a fortified bloon's own shell takes (his numbers, 27 Dec; it was 23 times as many): a Fish Blimp's doubles.
pub fn fortified(tier: usize) -> u32 {
    if bloons::is_fish(tier) { 230 } else { 23 }
}

impl Item {
    /// Hits its own shell takes.
    pub fn hits(&self) -> u32 {
        bloons::hits(self.tier) + if self.fortified { fortified(self.tier) } else { 0 }
    }
    /// Red Bloon Equivalent: what it costs in lives.
    pub fn rbe(&self) -> u32 {
        bloons::layers(self.tier) + self.hits() - bloons::hits(self.tier)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// Several items take turns: "Black/Yellow" sends Black, Yellow, ...
    pub items: Vec<Item>,
    pub count: u32,
    /// Time between bloons.
    pub gap_s: f32,
    /// A mixed group ("Black/Yellow"): time between one turn through the
    /// mix and the next.
    pub turn_s: f32,
    /// Time before the group starts.
    pub delay_s: f32,
}

impl Group {
    /// When bloon `i` enters, counted from the group's first.
    pub fn offset(&self, i: u32) -> f32 {
        let turns = if self.items.len() > 1 { i / self.items.len() as u32 } else { 0 };
        (i - turns) as f32 * self.gap_s + turns as f32 * self.turn_s
    }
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
            .map(|g| (0..g.count).map(|i| g.items[i as usize % g.items.len()].rbe() as u64).sum::<u64>())
            .sum()
    }
    /// Seconds from the first bloon to the last one entering.
    pub fn span(&self) -> f32 {
        self.groups.iter().map(|g| g.delay_s + g.offset(g.count.saturating_sub(1))).sum()
    }
}

/// "Camo Regrow Rainbow/White/Black": words in front of the first item
/// apply to every item; words in front of a later item apply to it alone.
pub fn parse_bloons(s: &str) -> Option<Vec<Item>> {
    const WORDS: [&str; 4] = ["Camo ", "Regrow ", "Lightning ", "Fortified "];
    let mut all = [false; 4];
    let mut out = vec![];
    for (i, part) in s.split('/').enumerate() {
        let mut p = part.trim();
        let mut has = [false; 4];
        while let Some((w, r)) = WORDS.iter().enumerate().find_map(|(w, word)| p.strip_prefix(word).map(|r| (w, r))) {
            has[w] = true;
            p = r.trim_start();
        }
        if i == 0 {
            all = has;
        }
        let on = |w: usize| has[w] || all[w];
        out.push(Item { tier: bloons::by_name(p)?, camo: on(0), regrow: on(1), lightning: on(2), fortified: on(3) });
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
            turn_s: f[5].parse().unwrap(),
            delay_s: f[6].parse().unwrap(),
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
        assert!(r[99].groups.iter().any(|g| g.items.iter().any(|i| i.fortified && i.camo && i.regrow && i.lightning)));
        let it = parse_bloons("Camo Regrow Rainbow/White/Camo Black").unwrap();
        assert!(it.iter().all(|i| i.camo && i.regrow));
        let it = parse_bloons("Violet/Rainbow/Camo White").unwrap();
        assert_eq!(it.iter().map(|i| i.camo).collect::<Vec<_>>(), [false, false, true]);
    }

    /// The counts after "Upcoming" have room for two digits (the owner's rule, 28 Dec).
    /// Round 39 is black and yellow all the way (his answer), so the bar shows its rest after the first 99 of each.
    #[test]
    fn no_count_passes_99() {
        for r in load() {
            let mut n: Vec<(Item, u32)> = vec![];
            for g in &r.groups {
                for i in 0..g.count {
                    let it = g.items[i as usize % g.items.len()].clone();
                    match n.iter_mut().find(|x| x.0 == it) {
                        Some(x) => x.1 += 1,
                        None => n.push((it, 1)),
                    }
                }
            }
            for (it, k) in n {
                assert!(k <= 99 || r.number == 39, "round {}: {k} of {it:?}", r.number);
            }
        }
    }
}

/// Each round's new bloon or property (if any), its pre-round comment and
/// any extra line for the round card, from data/v2/comments.csv. Index 0 is round 1.
pub fn comments() -> Vec<(String, String, String)> {
    let mut v = vec![(String::new(), String::new(), String::new()); 100];
    for line in include_str!("../../../data/v2/comments.csv").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let mut f = line.splitn(4, '|');
        let (Some(r), Some(nb), Some(c)) = (f.next(), f.next(), f.next()) else { continue };
        let note = f.next().unwrap_or("");
        if let Ok(r) = r.parse::<usize>() {
            if (1..=v.len()).contains(&r) {
                v[r - 1] = (nb.to_string(), c.to_string(), note.to_string());
            }
        }
    }
    v
}
