use super::RicChart;
use contractors::conformance::Chart;
use contractors::geometry::{Cell, Map};
use contractors::islandtrait::island::Island;
use contractors::shared::IslandId;
use std::collections::HashSet;

/// Island lookups on a [`Chart`]
pub trait RicIslands: Chart {
    /// The island with id `island`, or `None` if it does not exist
    fn island_get(&self, island: IslandId) -> Option<&dyn Island>;

    /// Water cells touching the footprint of `island`, or `None` if it does not exist.
    fn island_water_cells(&self, island: IslandId) -> impl Iterator<Item = Cell> + '_;
}

impl RicIslands for RicChart {
    fn island_get(&self, island: IslandId) -> Option<&dyn Island> {
        if let Some(info) = self.islands.get(&island) {
            Some(info.island())
        } else {
            None
        }
    }

    fn island_water_cells(&self, island: IslandId) -> impl Iterator<Item = Cell> + '_ {
        let mut visited = HashSet::new();

        self.islands
            .get(&island)
            .into_iter()
            .flat_map(|info| info.footprint.iter())
            .flat_map(|cliff| cliff.ring(1))
            .filter(move |n| self.map().contains(*n) && self.map().is_water(*n) && visited.insert(*n))
    }
}
