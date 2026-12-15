use contractors::geometry::Cell;
use contractors::islandtrait::island::Island;

/// An island and the cells it covers
pub struct IslandInfo {
    /// Cells of the island, never empty when built by the chart
    pub(super) footprint: Vec<Cell>,
    island: Box<dyn Island>,
}

impl IslandInfo {
    /// The island
    pub fn island(&self) -> &dyn Island {
        self.island.as_ref()
    }

    /// The island, mutably
    pub fn island_mut(&mut self) -> &mut dyn Island {
        self.island.as_mut()
    }

    /// Pairs `island` with a copy of `footprint`
    pub fn new(footprint: &[Cell], island: Box<dyn Island>) -> Self {
        Self {
            footprint: footprint.to_owned(),
            island,
        }
    }
}
