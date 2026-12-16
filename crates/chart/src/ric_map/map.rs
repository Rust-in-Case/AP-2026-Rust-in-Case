use super::{RicMap, RicMapErr};
use crate::contractors::{Cell, Terrain};
use std::collections::BTreeMap;

impl RicMap {
    /// Checks if the radius is `<= (i32::MAX / 2)`
    fn radius_bound(radius: u32) -> bool {
        radius <= (i32::MAX / 2) as u32
    }

    /// Every cell of a hexagon of `radius`, all [`Terrain::Clear`]
    ///
    /// # Errors
    ///
    /// [`RicMapErr::InvalidRadius`] if `radius` is out of bounds
    fn cells_generate(radius: u32) -> Result<BTreeMap<Cell, Terrain>, RicMapErr> {
        if !Self::radius_bound(radius) {
            return Err(RicMapErr::InvalidRadius);
        }

        let rad: i32 = radius.cast_signed();
        let neg_rad: i32 = -rad;

        let mut cells: BTreeMap<Cell, Terrain> = BTreeMap::new();

        for q in neg_rad..=rad {
            let r_min = neg_rad.max(neg_rad.saturating_sub(q));
            let r_max = rad.min(rad.saturating_sub(q));

            for r in r_min..=r_max {
                cells.insert(Cell { q, r }, Terrain::Clear);
            }
        }

        Ok(cells)
    }

    /// An empty [`RicMap`], useful for recovering errors
    pub fn empty() -> Self {
        Self {
            radius: 0,
            cells: BTreeMap::new(),
        }
    }

    /// Creates a new [`RicMap`] given a radius
    ///
    /// # Errors
    ///
    /// - [`RicMapErr::InvalidRadius`] If the `radius` is not valid.
    /// - [`RicMapErr::CellsOutside`] If there are [`Cell`]s outside `radius`
    pub fn new(radius: u32) -> Result<Self, RicMapErr> {
        let cells: BTreeMap<Cell, Terrain> = Self::cells_generate(radius)?;

        let center = Cell { q: 0, r: 0 };
        let _ = cells
            .iter()
            .all(|(c, _)| c.distance(center) <= radius)
            .ok_or(RicMapErr::CellsOutside);

        Ok(Self { radius, cells })
    }
}
