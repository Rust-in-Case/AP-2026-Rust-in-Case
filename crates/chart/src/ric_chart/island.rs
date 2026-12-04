use super::RicChart;
use contractors::conformance::chart::Chart;
use contractors::geometry::{Cell, Map};
use contractors::islandtrait::island::Island;
use contractors::shared::IslandId;

pub trait RicIslands: Chart {
    fn island_get(&self, island: IslandId) -> Option<&Box<dyn Island>>;

    fn island_water_cells(&self, island: IslandId) -> Option<impl Iterator<Item = Cell>>;
}

impl RicIslands for RicChart {
    fn island_get(&self, island: IslandId) -> Option<&Box<dyn Island>> {
        if let Some(info) = self.islands.get(&island) {
            Some(info.island())
        } else {
            None
        }
    }

    fn island_water_cells(&self, island: IslandId) -> Option<impl Iterator<Item = Cell>> {
        if let Some(info) = self.islands.get(&island) {
            Some(
                info.footprint
                    .iter()
                    .flat_map(|c| c.ring(1).filter(|n| self.map().contains(*n) && self.map().is_water(*n))),
            )
        } else {
            None
        }
    }
}
