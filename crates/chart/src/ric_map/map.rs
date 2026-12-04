use super::{RicMap, RicMapErr};
use contractors::geometry::{Cell, Terrain};
use std::collections::BTreeMap;

impl RicMap {
    /// Checks if the radius is `<= (i32::MAX / 2)`
    pub fn radius_bound(radius: u32) -> bool {
        radius <= (i32::MAX / 2) as u32
    }

    /// An empty [`RicMap`], useful for recovering errors
    pub fn empty() -> Self {
        Self {
            radius: 0,
            cells: BTreeMap::new(),
        }
    }

    /// Creates a new [`RicMap`]
    ///
    /// # Errors
    ///
    /// Returns a [`RicMapErr::InvalidRadius`] if the `radius` is not valid.
    ///
    /// Returns a [`RicMapErr::CellsOutside`] If there are [`Cell`]s outside `radius`
    pub fn init(radius: u32, cells: BTreeMap<Cell, Terrain>) -> Result<Self, RicMapErr> {
        if !Self::radius_bound(radius) {
            return Err(RicMapErr::InvalidRadius);
        }

        let center = Cell { q: 0, r: 0 };

        let _ = cells
            .iter()
            .all(|(c, _)| c.distance(center) <= radius)
            .ok_or(RicMapErr::CellsOutside);

        Ok(Self { radius, cells })
    }
}
