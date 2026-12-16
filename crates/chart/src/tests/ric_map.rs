use crate::contractors::{Cell, IslandId, Map, Terrain};
use crate::ric_map::RicMapErr;
use crate::{MapUpdatableCells, RicMap};

const CENTRE: Cell = Cell { q: 0, r: 0 };

/// Cells in a hexagon of `radius`: `3r² + 3r + 1`
fn hex_count(radius: u32) -> usize {
    (3 * radius * radius + 3 * radius + 1) as usize
}

#[test]
fn new_has_hexagon_of_clear_cells() {
    for radius in [0, 1, 2, 5, 12] {
        let map = RicMap::new(radius).unwrap();

        assert_eq!(map.radius(), radius);
        assert_eq!(map.clear_cells().count(), hex_count(radius));
        assert!(!map.contains(Cell {
            q: radius.cast_signed() + 1,
            r: 0
        }));
        assert!(CENTRE.disc(radius).all(|c| map.contains(c)));
    }
}

#[test]
fn new_rejects_too_large_radius() {
    assert_eq!(RicMap::new(u32::MAX), Err(RicMapErr::InvalidRadius));
    assert_eq!(RicMap::new((i32::MAX / 2) as u32 + 1), Err(RicMapErr::InvalidRadius));
}

#[test]
fn empty_has_no_cells() {
    let map = RicMap::empty();

    assert_eq!(map.radius(), 0);
    assert!(!map.contains(CENTRE));
    assert_eq!(map.terrain(CENTRE), None);
    assert_eq!(map.water_cells().count(), 0);
}

#[test]
fn contains_and_terrain_outside() {
    let map = RicMap::new(3).unwrap();
    let outside = Cell { q: 4, r: 0 };

    assert!(map.contains(Cell { q: 3, r: -3 }));
    assert!(!map.contains(outside));
    assert_eq!(map.terrain(outside), None);
    assert!(!map.is_land(outside));
    assert!(!map.is_water(outside));
}

#[test]
fn corners_are_on_the_edge() {
    let radius = 4;
    let map = RicMap::new(radius).unwrap();
    let corners = map.corners();

    for (i, c) in corners.iter().enumerate() {
        assert!(map.contains(*c));
        assert_eq!(c.distance(CENTRE), radius);
        assert!(!corners[i + 1..].contains(c), "duplicate corner {c:?}");
    }
}

#[test]
fn corners_of_radius_zero_are_centre() {
    assert_eq!(RicMap::new(0).unwrap().corners(), [CENTRE; 6]);
}

#[test]
fn update_cell_changes_terrain() {
    let mut map = RicMap::new(2).unwrap();
    let rock = Cell { q: 1, r: 0 };
    let cliff = Cell { q: -1, r: 0 };
    let island = Cell { q: 0, r: 1 };

    map.update_cell(rock, Terrain::Rock).unwrap();
    map.update_cell(cliff, Terrain::Cliff).unwrap();
    map.update_cell(island, Terrain::Island(IslandId(7))).unwrap();

    assert_eq!(map.terrain(rock), Some(Terrain::Rock));
    assert!(map.is_water(rock) && !map.is_land(rock));
    assert!(map.is_land(cliff) && !map.is_water(cliff));
    assert_eq!(map.terrain(island), Some(Terrain::Island(IslandId(7))));
    assert!(map.contains(rock) && map.contains(cliff) && map.contains(island));
}

#[test]
fn update_cell_outside_fails_and_keeps_map() {
    let mut map = RicMap::new(2).unwrap();
    let outside = Cell { q: 3, r: 0 };

    assert_eq!(map.update_cell(outside, Terrain::Rock), Err(RicMapErr::CellsOutside));
    assert!(!map.contains(outside));
    assert_eq!(map, RicMap::new(2).unwrap());
}

#[test]
fn water_and_clear_cells_follow_terrain() {
    let mut map = RicMap::new(2).unwrap();
    let rock = Cell { q: 1, r: 0 };
    let cliff = Cell { q: -1, r: 0 };

    map.update_cell(rock, Terrain::Rock).unwrap();
    map.update_cell(cliff, Terrain::Cliff).unwrap();

    let water: Vec<Cell> = map.water_cells().collect();
    let clear: Vec<Cell> = map.clear_cells().collect();

    assert_eq!(water.len(), hex_count(2) - 1);
    assert!(water.contains(&rock) && !water.contains(&cliff));
    assert_eq!(clear.len(), hex_count(2) - 2);
    assert!(!clear.contains(&rock) && !clear.contains(&cliff));
}
