#[cfg(test)]
use crate::RicChart;
use crate::line;
use contractors::{
    conformance::chart::{
        generr_placing_cliffs, generr_placing_island, generr_placing_rocks, generr_placing_treasure, generr_solvable,
        generr_vision, generr_water_connected,
    },
    geometry::{Cell, Direction},
};

/* #[test]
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
} */

#[test]
fn edge() {
    let other = Cell { q: 4, r: -2 };

    let e: Vec<Cell> = line(Cell { q: 0, r: 0 }, other).collect();
    let b: Vec<u32> = line(Cell { q: 0, r: 0 }, other).map(|c| c.distance(other)).collect();

    println!("{:?}", e);
    println!("{:?}", b);
}
