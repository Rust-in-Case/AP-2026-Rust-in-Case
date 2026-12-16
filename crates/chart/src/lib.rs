//! Chart implementation
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

pub(crate) mod contractors;
mod ric_chart;
mod ric_map;
#[cfg(test)]
mod tests;

pub use ric_chart::{RicChart /* line */};
use ric_map::{MapUpdatableCells, RicMap};
