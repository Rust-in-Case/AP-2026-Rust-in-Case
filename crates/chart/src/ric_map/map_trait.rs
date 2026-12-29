//! Trait implementation
use crate::contractors::{Cell, Map, Terrain};
use std::collections::BTreeMap;

/// The [`Map`], used in [`RicChart`]
#[derive(Debug, PartialEq, Default)]
pub struct RicMap {
    pub(super) radius: u32,
    pub(super) cells: BTreeMap<Cell, Terrain>,
}

impl Map for RicMap {
    fn radius(&self) -> u32 {
        self.radius
    }

    fn contains(&self, cell: Cell) -> bool {
        self.cells.contains_key(&cell)
    }

    fn terrain(&self, cell: Cell) -> Option<Terrain> {
        self.cells.get(&cell).copied()
    }

    fn is_land(&self, cell: Cell) -> bool {
        self.terrain(cell).is_some_and(|t| t.is_land())
    }

    fn is_water(&self, cell: Cell) -> bool {
        self.terrain(cell).is_some_and(|t| t.is_water())
    }

    fn corners(&self) -> [Cell; 6] {
        let rad = self.radius().cast_signed();
        [
            Cell { q: rad, r: 0 },
            Cell { q: rad, r: -rad },
            Cell { q: 0, r: -rad },
            Cell { q: -rad, r: 0 },
            Cell { q: -rad, r: rad },
            Cell { q: 0, r: rad },
        ]
    }

    fn water_cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.cells
            .iter()
            .filter(|&(_, &terrain)| terrain.is_water())
            .map(|(&cell, _)| cell)
    }

    fn clear_cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.cells
            .iter()
            .filter(|&(_, &terrain)| terrain == Terrain::Clear)
            .map(|(&cell, _)| cell)
    }
}
