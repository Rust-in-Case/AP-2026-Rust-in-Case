mod apply;
mod chart_trait;
mod generate;
mod island;
mod outcome;
mod ship_info;
mod validate;
mod views;

use apply::RicApply;
pub use chart_trait::RicChart;
use generate::{ChartGenerator, IslandInfo};
use island::RicIslands;
use outcome::RicOutcome;
use ship_info::ShipInfo;
/*
pub use validate::line;
*/
use validate::{RicValidate, ValidatedAction};
use views::RicViews;
