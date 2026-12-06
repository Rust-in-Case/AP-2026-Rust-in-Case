#[cfg(test)]
use crate::RicChart;
use contractors::conformance::chart::{
    generr_placing_cliffs, generr_placing_island, generr_placing_rocks, generr_placing_treasure, generr_solvable,
    generr_vision, generr_water_connected,
};

#[test]
fn vis() {
    generr_vision::<RicChart>();
}

#[test]
fn island_place() {
    generr_placing_island::<RicChart>();
}

#[test]
fn cliff_place() {
    generr_placing_cliffs::<RicChart>();
}

#[test]
fn rocks_place() {
    generr_placing_rocks::<RicChart>();
}

#[test]
fn water_connected() {
    generr_water_connected::<RicChart>();
}

#[test]
fn treasure_place() {
    generr_placing_treasure::<RicChart>();
}

#[test]
fn solvable() {
    generr_solvable::<RicChart>();
}
