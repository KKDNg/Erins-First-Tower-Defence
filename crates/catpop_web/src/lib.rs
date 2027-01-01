//! Web build of EFTD on the redesign's rules (`catpop_rules`): plain C-style
//! functions the page calls straight from WebAssembly (no extra tooling).
//! Lists come back as f32 buffers (read with `floats_ptr`), text as UTF-8
//! (read with `bytes_ptr`).

use std::cell::RefCell;

use catpop_core::GridPos;
use catpop_rules::bloons::{self, Dmg};
use catpop_rules::cats::{can_buy, Kind};
use catpop_rules::game::{self, Game};
use catpop_rules::modes;
use catpop_rules::rounds;

thread_local! {
    static GAME: RefCell<Game> = RefCell::new(fresh());
    static FLOATS: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static BYTES: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static COMMENTS: Vec<(String, String, String)> = rounds::comments();
}

const UPGRADE_TEXT: &str = include_str!("../../../data/v2/upgrade_text.csv");

fn fresh() -> Game {
    let mut g = Game::default();
    g.record = true;
    g
}

fn with<R>(f: impl FnOnce(&mut Game) -> R) -> R {
    GAME.with(|g| f(&mut g.borrow_mut()))
}

fn put_floats(v: Vec<f32>) -> u32 {
    let n = v.len() as u32;
    FLOATS.with(|b| *b.borrow_mut() = v);
    n
}

fn put_text(s: &str) -> u32 {
    BYTES.with(|b| *b.borrow_mut() = s.as_bytes().to_vec());
    s.len() as u32
}

fn kind(k: i32) -> Option<Kind> {
    Kind::ALL.get(k as usize).copied()
}

fn dmg_index(d: Dmg) -> f32 {
    match d {
        Dmg::Physical => 0.0,
        Dmg::Magical => 1.0,
        Dmg::Stall => 2.0,
        Dmg::Purrfect => 3.0,
        _ => 4.0,
    }
}

// ---- Stats for the cards ----

/// (damage, blimp bonus, pierce, speed, range, camo) as plain points: the page draws
/// one circle for every four (Range: one a cell). The Sniper reaches the whole map, shown as the top range, 8.
fn stat_points(g: &Game, k: Kind, bought: [u8; 3], helped: &catpop_rules::cats::Eff) -> [f32; 6] {
    // The circles show the cat's own stats: a Cat Cafe's help is never coloured in (the owner's rule, 28 Dec).
    let e = &g.data.eff(k, bought);
    let range = if k == Kind::Sniper { 8.0 } else { g.reach(k, e) };
    let camo = if helped.camo { 1.0 } else { 0.0 };
    if k == Kind::Cafe {
        return [0.0, 0.0, 0.0, 0.0, range, camo];
    }
    [e.damage as f32, e.blimp as f32, e.pierce as f32, e.aps, range, camo]
}

/// Whether these stats pop Black and White bloons (1 or 0 each).
fn pops_bw(k: Kind, e: &catpop_rules::cats::Eff) -> [f32; 2] {
    if k == Kind::Cafe {
        return [if e.has(catpop_rules::cats::PURR_TRAINING) { 1.0 } else { 0.0 }; 2];   // what it lets the cats near it pop
    }
    [bloons::BLACK, bloons::WHITE].map(|t| if bloons::immune(t, e.dmg) { 0.0 } else { 1.0 })
}

// ---- Buffers ----

#[unsafe(no_mangle)]
pub extern "C" fn kinds() -> i32 {
    Kind::ALL.len() as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn floats_ptr() -> *const f32 {
    FLOATS.with(|b| b.borrow().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn bytes_ptr() -> *const u8 {
    BYTES.with(|b| b.borrow().as_ptr())
}

/// Room for `n` bytes of text from the page (for `load_save`).
#[unsafe(no_mangle)]
pub extern "C" fn text_in(n: u32) -> *mut u8 {
    BYTES.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(n as usize, 0);
        b.as_mut_ptr()
    })
}

// ---- The Cat Wiki (his design, 1 Jan) ----
// A second copy of this module holds the wiki's game: one cat in the middle of a small looping road, with nothing to pay and no rounds.
// Everything else (cats, bloons, take_fx, cat_card...) is asked the same way as in the real game.

/// Start over with one cat of this kind standing in the middle of the wiki's map; its id.
#[unsafe(no_mangle)]
pub extern "C" fn wiki_new(k: i32) -> i32 {
    let Some(k) = kind(k) else { return 0 };
    with(|g| {
        *g = Game::wiki(k);
        g.cats.first().map_or(0, |c| c.id as i32)
    })
}

/// One more tier on a path (up is 1), or one less (0), for nothing; 1 if it happened.
#[unsafe(no_mangle)]
pub extern "C" fn wiki_tier(path: i32, up: i32) -> i32 {
    with(|g| g.wiki_tier(path as u8, up != 0)) as i32
}

/// Exactly these tiers, as far as the rules allow.
#[unsafe(no_mangle)]
pub extern "C" fn wiki_set(a: i32, b: i32, c: i32) {
    with(|g| g.wiki_set([a as u8, b as u8, c as u8]));
}

/// Send a bloon of this tier in from a side (0 left, 1 up, 2 right, 3 down); flags 1 camo, 2 regrow, 4 lightning, 8 fortified.
#[unsafe(no_mangle)]
pub extern "C" fn wiki_send(tier: i32, flags: i32, side: i32) {
    with(|g| {
        g.wiki_send(rounds::Item { tier: tier.max(0) as usize, camo: flags & 1 != 0, regrow: flags & 2 != 0, lightning: flags & 4 != 0, fortified: flags & 8 != 0 }, side.max(0) as usize)
    });
}

// ---- Game ----

#[unsafe(no_mangle)]
pub extern "C" fn reset() {
    with(|g| *g = fresh());
}

/// A new game in one of the five modes (0 is Erin Mode).
#[unsafe(no_mangle)]
pub extern "C" fn new_game(mode: i32) {
    with(|g| {
        *g = Game::in_mode(mode.max(0) as usize);
        g.record = true;
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn mode() -> i32 {
    with(|g| g.mode) as i32
}

/// Money and lives at the start of each mode, two numbers a mode, in the order of the New Game card.
#[unsafe(no_mangle)]
pub extern "C" fn modes() -> u32 {
    put_floats(modes::all().iter().flat_map(|m| [m.money as f32, m.lives as f32]).collect())
}

#[unsafe(no_mangle)]
pub extern "C" fn mode_name(i: i32) -> u32 {
    put_text(modes::all().get(i as usize).map_or("", |m| m.name))
}

/// The game between rounds as save text.
#[unsafe(no_mangle)]
pub extern "C" fn save_text() -> u32 {
    let t = with(|g| g.save_text());
    put_text(&t)
}

/// Resume from save text written by `text_in`. 1 if it loaded.
#[unsafe(no_mangle)]
pub extern "C" fn load_save(n: u32) -> i32 {
    let text = BYTES.with(|b| String::from_utf8_lossy(&b.borrow()[..n as usize]).into_owned());
    match Game::from_save(&text) {
        Some(mut loaded) => {
            loaded.record = true;
            with(|g| *g = loaded);
            1
        }
        None => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn step_seconds() -> f32 {
    game::DT
}

/// Play `steps` steps of the current round (nothing between rounds).
#[unsafe(no_mangle)]
pub extern "C" fn advance(steps: i32) {
    with(|g| {
        for _ in 0..steps.max(0) {
            if !g.in_round() {
                break;
            }
            g.step();
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn start_round() -> i32 {
    with(|g| g.start_round()) as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn in_round() -> i32 {
    with(|g| g.in_round()) as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn money() -> f64 {
    with(|g| g.money as f64)
}

/// All the savings on the map (S&Purr 500).
#[unsafe(no_mangle)]
pub extern "C" fn all_saved() -> f64 {
    with(|g| g.cats.iter().map(|c| c.saved).sum::<u64>() as f64)
}

/// One Cafe's savings, the most that can go in right now, and what is left of its limit this round.
#[unsafe(no_mangle)]
pub extern "C" fn saved(id: i32) -> f64 {
    with(|g| g.cats.iter().find(|c| c.id == id as u32).map_or(0, |c| c.saved) as f64)
}

#[unsafe(no_mangle)]
pub extern "C" fn can_deposit(id: i32) -> f64 {
    with(|g| g.can_deposit(id as u32) as f64)
}

#[unsafe(no_mangle)]
pub extern "C" fn deposit_left(id: i32) -> f64 {
    with(|g| g.deposit_left(id as u32) as f64)
}

#[unsafe(no_mangle)]
pub extern "C" fn deposit(id: i32, n: f64) -> i32 {
    with(|g| g.deposit(id as u32, n as u64)) as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn withdraw(id: i32, n: f64) -> i32 {
    with(|g| g.withdraw(id as u32, n as u64)) as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn lives() -> f64 {
    with(|g| g.lives.max(0) as f64)
}

/// Rounds played so far (the next round is this + 1).
#[unsafe(no_mangle)]
pub extern "C" fn rounds_played() -> i32 {
    with(|g| g.round as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn total_rounds() -> i32 {
    with(|g| g.rounds.len() as i32)
}

// ---- Map ----

#[unsafe(no_mangle)]
pub extern "C" fn map_width() -> i32 {
    with(|g| g.map.width)
}

#[unsafe(no_mangle)]
pub extern "C" fn map_height() -> i32 {
    with(|g| g.map.height)
}

/// Track centre points as x, y pairs, entrance first.
#[unsafe(no_mangle)]
pub extern "C" fn route() -> u32 {
    let v = with(|g| g.pts.iter().flat_map(|p| [p.0, p.1]).collect());
    put_floats(v)
}

/// One number per cell, row by row: 0 grass you can build on, 1 track, 2 neither.
#[unsafe(no_mangle)]
pub extern "C" fn cells() -> u32 {
    let v = with(|g| {
        let mut v = vec![2.0f32; (g.map.width * g.map.height) as usize];
        for y in 0..g.map.height {
            for x in 0..g.map.width {
                if g.map.is_buildable(GridPos::new(x, y)) {
                    v[(y * g.map.width + x) as usize] = 0.0;
                }
            }
        }
        for p in &g.map.route {
            v[(p.y * g.map.width + p.x) as usize] = 1.0;
        }
        v
    });
    put_floats(v)
}

// ---- Cat kinds (the shop) ----

#[unsafe(no_mangle)]
pub extern "C" fn kind_cost(k: i32) -> i32 {
    kind(k).map_or(0, |k| with(|g| g.data.base(k).cost as i32))
}

#[unsafe(no_mangle)]
pub extern "C" fn kind_tile(k: i32) -> i32 {
    kind(k).map_or(2, |k| with(|g| g.tile(k)))
}

/// How far a new cat would reach from this spot, Cat Cafe help included (the Sniper's is the whole map: 99).
#[unsafe(no_mangle)]
pub extern "C" fn reach_at(k: i32, x: i32, y: i32) -> f32 {
    match kind(k) {
        None => 0.0,
        Some(Kind::Sniper) => 99.0,
        Some(k) => with(|g| g.reach_at(k, GridPos::new(x, y))),
    }
}

/// How far a new cat of this kind reaches with no help.
#[unsafe(no_mangle)]
pub extern "C" fn kind_reach(k: i32) -> f32 {
    kind(k).map_or(0.0, |k| {
        if k == Kind::Sniper {
            return 99.0;
        }
        with(|g| {
            let e = g.data.eff(k, [0; 3]);
            g.reach(k, &e)
        })
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn up_name(k: i32, path: i32, tier: i32) -> u32 {
    let s = kind(k).map_or(String::new(), |k| with(|g| g.data.up(k, path as u8, tier as u8).map_or(String::new(), |u| u.name.clone())));
    put_text(&s)
}

#[unsafe(no_mangle)]
pub extern "C" fn up_desc(k: i32, path: i32, tier: i32) -> u32 {
    let i = k as usize * 12 + (path as usize - 1) * 4 + (tier as usize - 1);
    let s = UPGRADE_TEXT.lines().filter(|l| !l.starts_with('#')).nth(i).unwrap_or("");
    put_text(s)
}

// ---- Placing and the cats on the map ----

#[unsafe(no_mangle)]
pub extern "C" fn can_place(k: i32, x: i32, y: i32) -> i32 {
    kind(k).map_or(0, |k| with(|g| g.can_place(k, GridPos::new(x, y))) as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn place_cost(k: i32, x: i32, y: i32) -> i32 {
    kind(k).map_or(0, |k| with(|g| g.place_cost(k, GridPos::new(x, y))) as i32)
}

/// Place a cat; its id, or 0 if it can't go there or costs too much.
#[unsafe(no_mangle)]
pub extern "C" fn place(k: i32, x: i32, y: i32) -> i32 {
    kind(k).map_or(0, |k| with(|g| g.place(k, GridPos::new(x, y)).unwrap_or(0)) as i32)
}

/// The id of the cat standing on cell (x, y), or 0.
#[unsafe(no_mangle)]
pub extern "C" fn cat_at(x: i32, y: i32) -> i32 {
    with(|g| {
        g.cats
            .iter()
            .find(|c| {
                let n = g.tile(c.kind);
                x >= c.at.x && x < c.at.x + n && y >= c.at.y && y < c.at.y + n
            })
            .map_or(0, |c| c.id as i32)
    })
}

/// Every cat: id, kind, x, y, tier on paths 1-3, targeting, reach (10 numbers each).
#[unsafe(no_mangle)]
pub extern "C" fn cats() -> u32 {
    let v = with(|g| {
        g.cats
            .iter()
            .flat_map(|c| {
                let r = if c.kind == Kind::Sniper { 99.0 } else { g.reach(c.kind, &c.eff) };
                [c.id as f32, c.kind.i() as f32, c.at.x as f32, c.at.y as f32, c.bought[0] as f32, c.bought[1] as f32, c.bought[2] as f32, c.target as f32, r, game::attack_speed(&c.eff)]
            })
            .collect()
    });
    put_floats(v)
}

/// The left panel: for each cat in the shop's order, how many have the ability, how many are ready, the shortest wait, the whole cooldown, its path.
#[unsafe(no_mangle)]
pub extern "C" fn abilities() -> u32 {
    let v = with(|g| Kind::ALL.iter().flat_map(|&k| { let (n, ready, wait) = g.ability(k); let (path, full) = game::ABILITY[k.i()]; [n as f32, ready as f32, wait, full, path as f32] }).collect());
    put_floats(v)
}

/// 1 if this cat's ability could be used right now.
#[unsafe(no_mangle)]
pub extern "C" fn can_use_ability(k: i32) -> i32 {
    kind(k).is_some_and(|k| with(|g| g.can_use_ability(k))) as i32
}

/// Use this cat's ability. 1 if it worked.
#[unsafe(no_mangle)]
pub extern "C" fn use_ability(k: i32) -> i32 {
    kind(k).is_some_and(|k| with(|g| g.use_ability(k))) as i32
}

/// What the abilities have going: seconds of panic, of stopped time and until the cookies shoot; then how many hairballs, walls, napping cats,
/// waves, blankets and tunas, and where each is (x, y; for a wave or blanket x is its front; a tuna has three pairs: where, which way it flies, and its bites so far with the share of the wait for the next one).
#[unsafe(no_mangle)]
pub extern "C" fn doing() -> u32 {
    let v = with(|g| {
        let d = &g.doing;
        let naps: Vec<_> = g.cats.iter().filter(|c| c.nap > 0.0).map(|c| c.centre(1)).collect();
        let aim = d.aims.iter().copied().fold(0.0, f32::max);
        let mut v = vec![d.panic, d.stop, aim, d.balls.len() as f32, d.walls.len() as f32, naps.len() as f32, d.waves.len() as f32, d.blankets.len() as f32, d.tunas.len() as f32];
        let fronts = d.waves.iter().chain(&d.blankets).map(|&x| (x, 0.0));
        d.balls.iter().map(|b| b.0).chain(d.walls.iter().map(|w| g.pts[w.0])).chain(naps).chain(fronts).chain(d.tunas.iter().flat_map(|t| [t.at, t.dir, (t.bites as f32, t.next / catpop_rules::game::BITE_S)])).for_each(|p| v.extend([p.0, p.1]));
        v
    });
    put_floats(v)
}

/// The bloons burning in black flames: x, y, tier.
#[unsafe(no_mangle)]
pub extern "C" fn burning() -> u32 {
    let v = with(|g| g.bloons.iter().filter(|b| b.black_by > 0).flat_map(|b| { let p = g.pos(b.d); [p.0, p.1, b.t as f32] }).collect());
    put_floats(v)
}

/// The V.I.Purr: kind, x, y, tiers 1-3, pops; nothing if no cat has popped anything.
#[unsafe(no_mangle)]
pub extern "C" fn star() -> u32 {
    let v = with(|g| g.star().map_or(vec![], |c| [c.kind.i() as i64, c.at.x as i64, c.at.y as i64, c.bought[0] as i64, c.bought[1] as i64, c.bought[2] as i64, c.dealt as i64].map(|v| v as f32).to_vec()));
    put_floats(v)
}

/// What each Cat Cafe made in the round just played: id, money.
#[unsafe(no_mangle)]
pub extern "C" fn cafe_money() -> u32 {
    let v = with(|g| g.cats.iter().filter(|c| c.made > 0).flat_map(|c| [c.id as f32, c.made as f32]).collect());
    put_floats(v)
}

/// One cat for its card: kind, damage type, points (damage, blimp bonus, pierce, speed, range, camo),
/// tiers 1-3, targeting, sell value, next upgrade price on paths 1-3 (-1 if none),
/// pops Black, pops White.
#[unsafe(no_mangle)]
pub extern "C" fn cat_card(id: i32) -> u32 {
    let v = with(|g| {
        let Some(c) = g.cats.iter().find(|c| c.id == id as u32) else { return vec![] };
        let circ = stat_points(g, c.kind, c.bought, &c.eff);
        let d = if c.kind == Kind::Cafe { 4.0 } else { dmg_index(c.eff.dmg) };
        let mut v = vec![c.kind.i() as f32, d];
        v.extend(circ);
        v.extend(c.bought.map(|t| t as f32));
        v.push(c.target as f32);
        v.push(c.spent as f32);
        for p in 1..=3u8 {
            v.push(g.upgrade_cost(c.id, p).map_or(-1.0, |x| x as f32));
        }
        v.extend(pops_bw(c.kind, &c.eff));
        v
    });
    put_floats(v)
}

/// Points (damage, blimp bonus, pierce, speed, range, camo) a cat would have after buying the
/// next tier on `path`, then its damage type, pops Black, pops White, then id and new reach of every cat whose reach would change; empty if it can't.
#[unsafe(no_mangle)]
pub extern "C" fn preview(id: i32, path: i32) -> u32 {
    let v = with(|g| {
        let Some(c) = g.cats.iter().find(|c| c.id == id as u32) else { return vec![] };
        if !can_buy(c.bought, path as u8) {
            return vec![];
        }
        let mut b = c.bought;
        b[path as usize - 1] += 1;
        let mut cats = g.cats.clone();
        if let Some(cc) = cats.iter_mut().find(|x| x.id == c.id) {
            cc.bought = b;
        }
        game::refresh_cats(&g.data, &mut cats);
        let after = cats.iter().find(|x| x.id == c.id).unwrap();
        let mut v = stat_points(g, c.kind, b, &after.eff).to_vec();
        v.push(if c.kind == Kind::Cafe { 4.0 } else { dmg_index(after.eff.dmg) });
        v.extend(pops_bw(c.kind, &after.eff));
        // every cat whose reach would change, this one or one it helps: id, new reach
        for (a, b) in cats.iter().zip(&g.cats) {
            let to = g.reach(a.kind, &a.eff);
            if a.kind != Kind::Sniper && (to - g.reach(b.kind, &b.eff)).abs() > 0.01 {
                v.extend([a.id as f32, to]);
            }
        }
        v
    });
    put_floats(v)
}

#[unsafe(no_mangle)]
pub extern "C" fn upgrade(id: i32, path: i32) -> i32 {
    with(|g| g.upgrade(id as u32, path as u8)) as i32
}

/// Sell a cat for everything spent on it, a Cafe's savings included; the money it gave back.
#[unsafe(no_mangle)]
pub extern "C" fn sell(id: i32) -> i32 {
    with(|g| {
        let v = g.cats.iter().find(|c| c.id == id as u32).map_or(0, |c| c.worth() as i32);
        if g.sell(id as u32) { v } else { 0 }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn set_target(id: i32, t: i32) -> i32 {
    with(|g| match g.cats.iter_mut().find(|c| c.id == id as u32) {
        Some(c) => {
            c.target = t.rem_euclid(game::TARGETS.len() as i32) as u8;
            c.target as i32
        }
        None => -1,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn target_name(t: i32) -> u32 {
    put_text(game::TARGETS.get(t as usize).copied().unwrap_or(""))
}

// ---- Bloons and effects ----

/// Every bloon: tier, x, y, camo, regrow, frozen, glued, shell left 0-1,
/// lightning, fortified, way it is going (11 each).
#[unsafe(no_mangle)]
pub extern "C" fn bloons() -> u32 {
    let v = with(|g| {
        g.bloon_view()
            .flat_map(|(t, x, y, camo, regrow, frozen, glued, shell, lightning, fortified, way)| {
                [t as f32, x, y, camo as u8 as f32, regrow as u8 as f32, frozen as u8 as f32, glued as u8 as f32, shell, lightning as u8 as f32, fortified as u8 as f32, way as f32]
            })
            .collect()
    });
    put_floats(v)
}

/// Effects since the last call: kind, who, x0, y0, x1, y1 (6 each). See `game::FX_*`.
#[unsafe(no_mangle)]
pub extern "C" fn take_fx() -> u32 {
    let v = with(|g| g.fx.drain(..).flat_map(|f| [f.kind as f32, f.who as f32, f.x0, f.y0, f.x1, f.y1]).collect());
    put_floats(v)
}

#[unsafe(no_mangle)]
pub extern "C" fn bloon_name(t: i32) -> u32 {
    put_text(bloons::NAMES.get(t as usize).copied().unwrap_or(""))
}

/// How many bloon tiers there are (Red to Rainbow Fish Blimp).
#[unsafe(no_mangle)]
pub extern "C" fn bloon_tiers() -> i32 {
    bloons::N as i32
}

/// Hits a bloon's shell takes (Rainbow and Fish Blimps; 1 for the rest).
#[unsafe(no_mangle)]
pub extern "C" fn bloon_hits(t: i32) -> i32 {
    bloons::hits(t as usize) as i32
}

/// A bloon's speed, in cells a second.
#[unsafe(no_mangle)]
pub extern "C" fn bloon_speed(t: i32) -> f32 {
    bloons::speed(t as usize)
}

/// The `i`th bloon that `t` pops into, or -1 after the last.
#[unsafe(no_mangle)]
pub extern "C" fn bloon_child(t: i32, i: i32) -> i32 {
    bloons::children(t as usize).get(i as usize).map_or(-1, |&c| c as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn bloon_layers(t: i32) -> i32 {
    bloons::layers(t as usize) as i32
}

// ---- Rounds ----

/// Round `n`'s pre-round comment (rounds count from 1).
#[unsafe(no_mangle)]
pub extern "C" fn comment(n: i32) -> u32 {
    let s = COMMENTS.with(|c| c.get(n as usize - 1).map_or(String::new(), |x| x.1.clone()));
    put_text(&s)
}

/// The extra line on round `n`'s card ("" if none).
#[unsafe(no_mangle)]
pub extern "C" fn round_note(n: i32) -> u32 {
    let s = COMMENTS.with(|c| c.get(n as usize - 1).map_or(String::new(), |x| x.2.clone()));
    put_text(&s)
}

/// The new bloon or property round `n` introduces ("" if none).
#[unsafe(no_mangle)]
pub extern "C" fn new_bloon(n: i32) -> u32 {
    let s = COMMENTS.with(|c| c.get(n as usize - 1).map_or(String::new(), |x| x.0.clone()));
    put_text(&s)
}

/// Round `n`'s groups, in order: tier, camo, regrow, count, lightning, fortified
/// (one entry per bloon type).
#[unsafe(no_mangle)]
pub extern "C" fn upcoming(n: i32) -> u32 {
    let v = with(|g| {
        let Some(r) = g.rounds.get(n as usize - 1) else { return vec![] };
        let mut v = vec![];
        for grp in &r.groups {
            let k = grp.items.len() as u32;
            for (i, it) in grp.items.iter().enumerate() {
                let count = grp.count / k + u32::from((i as u32) < grp.count % k);
                v.extend([it.tier as f32, it.camo as u8 as f32, it.regrow as u8 as f32, count as f32, it.lightning as u8 as f32, it.fortified as u8 as f32]);
            }
        }
        v
    });
    put_floats(v)
}

/// Round `n`'s total RBE (layers: also its lives and cash).
#[unsafe(no_mangle)]
pub extern "C" fn round_rbe(n: i32) -> f64 {
    with(|g| g.rounds.get(n as usize - 1).map_or(0.0, |r| r.layers() as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_through_the_bridge() {
        reset();
        assert!(map_width() > 0);
        assert!(route() > 10);
        let n = cells();
        assert_eq!(n as i32, map_width() * map_height());
        assert_eq!(kinds(), 10);
        // place a Dart somewhere
        let mut id = 0;
        'outer: for y in 0..map_height() {
            for x in 0..map_width() {
                if can_place(0, x, y) == 1 {
                    id = place(0, x, y);
                    break 'outer;
                }
            }
        }
        assert!(id > 0);
        assert_eq!(cats(), 10);
        assert!(cat_card(id) > 10);
        assert!(preview(id, 1) == 9);   // six stats, damage type, Black, White
        assert!(up_desc(0, 1, 1) > 0);
        assert!(comment(1) > 0);
        assert_eq!(start_round(), 1);
        for _ in 0..20000 {
            advance(10);
            if in_round() == 0 {
                break;
            }
        }
        assert_eq!(rounds_played(), 1);
        assert!(take_fx() > 0);
        assert!(save_text() > 0);
        assert!(upcoming(2) >= 6);
        assert!(round_rbe(1) > 0.0);
    }
}
