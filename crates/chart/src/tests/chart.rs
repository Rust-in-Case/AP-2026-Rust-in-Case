#[cfg(test)]
use crate::chart_ric::RicChart;
use contractors::conformance::chart::{
    generr_placing_cliffs, generr_placing_island, generr_placing_rocks, generr_placing_treasure, generr_solvable,
    generr_vision, generr_water_connected,
};

#[test]
fn vis() {
    generr_vision::<RicChart>();
}

#[test]
fn island() {
    generr_placing_island::<RicChart>();
}

#[test]
fn cliff() {
    generr_placing_cliffs::<RicChart>();
}

#[test]
fn rocks() {
    generr_placing_rocks::<RicChart>();
}

#[test]
fn water() {
    generr_water_connected::<RicChart>();
}

#[test]
fn treasure() {
    generr_placing_treasure::<RicChart>();
}

#[test]
fn solvable() {
    generr_solvable::<RicChart>();
}
