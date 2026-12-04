//! Chart implementation
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

mod ric_chart;
mod ric_map;
mod tests;

pub use ric_chart::{RicChart, line};
use ric_map::{MapUpdatableCells, RicMap, RicMapErr};
