use contractors::geometry::Cell;
use contractors::islandtrait::island::Island;

pub struct IslandInfo {
    pub(super) footprint: Vec<Cell>,
    island: Box<dyn Island>,
}

impl IslandInfo {
    pub fn island(&self) -> &dyn Island {
        self.island.as_ref()
    }

    pub fn island_mut(&mut self) -> &mut dyn Island {
        self.island.as_mut()
    }

    pub fn new(footprint: &[Cell], island: Box<dyn Island>) -> Self {
        Self {
            footprint: footprint.to_owned(),
            island,
        }
    }
}
