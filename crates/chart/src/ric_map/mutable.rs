use super::{RicMap, RicMapErr};
use contractors::geometry::{Cell, Map, Terrain};
use std::fmt::Debug;

/// Trait for updating cells without recreating a new [`Map`] every time
pub trait MapUpdatableCells: Map {
    type MapErr: Debug;

    /// Updates cells inside a [`Map`], without recreating the [`Map`]
    fn update_cell(&mut self, cell: Cell, terrain: Terrain) -> Result<(), Self::MapErr>;
}

impl MapUpdatableCells for RicMap {
    type MapErr = RicMapErr;

    fn update_cell(&mut self, cell: Cell, terrain: Terrain) -> Result<(), Self::MapErr> {
        if !self.contains(cell) {
            return Err(RicMapErr::CellsOutside);
        }

        self.cells.insert(cell, terrain);
        Ok(())
    }
}
