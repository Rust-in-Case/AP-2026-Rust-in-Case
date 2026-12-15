use super::RicChart;
use contractors::conformance::Chart;
use contractors::geometry::{Cell, Map};
use contractors::islandtrait::island::Island;
use contractors::shared::IslandId;

/// Island lookups on a [`Chart`]
pub trait RicIslands: Chart {
    /// The island with id `island`, or `None` if it does not exist
    fn island_get(&self, island: IslandId) -> Option<&dyn Island>;

    /// Water cells touching the footprint of `island`, or `None` if it does not exist.
    fn island_water_cells(&self, island: IslandId) -> Option<impl Iterator<Item = Cell>>;
}

impl RicIslands for RicChart {
    fn island_get(&self, island: IslandId) -> Option<&dyn Island> {
        if let Some(info) = self.islands.get(&island) {
            Some(info.island())
        } else {
            None
        }
    }

    fn island_water_cells(&self, island: IslandId) -> Option<impl Iterator<Item = Cell>> {
        self.islands.get(&island).map(|info| {
            info.footprint
                .iter()
                .flat_map(|c| c.ring(1).filter(|n| self.map().contains(*n) && self.map().is_water(*n)))
        })
    }
}
