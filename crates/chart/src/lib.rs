//! Chart implementation
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

pub(crate) mod contractors;
mod ric_chart;
mod ric_map;
// Don't run tests for now, missing a lot of items
/* mod tests; */

pub use ric_chart::{RicChart /* line */};
use ric_map::{MapUpdatableCells, RicMap, RicMapErr};
