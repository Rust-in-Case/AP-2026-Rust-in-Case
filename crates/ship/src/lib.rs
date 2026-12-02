//! Ship
//!
//! #![`allow(dead_code)`] se warning per codice non usato

mod adapter;
mod diplomacy;
mod inference;
mod memory;
mod navigation;
mod runner;
mod safety;
mod strategy;

pub use runner::run;
