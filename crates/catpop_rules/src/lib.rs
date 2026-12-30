//! The redesign's rules, straight from the design sheet (data/v2).
//!
//! The live web and PC games still run on `catpop_core`'s older rules;
//! this crate is what the balance bot plays until the redesign is built.

pub mod bloons;
pub mod cats;
pub mod game;
pub mod modes;
pub mod rounds;
pub mod bot;

pub use bloons::Dmg;
pub use cats::{Data, Kind};
pub use game::Game;
