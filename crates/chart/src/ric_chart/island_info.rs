use contractors::clues::Clue;
use contractors::geometry::Cell;
use contractors::islandtrait::island::Island;

pub struct IslandInfo {
    pub(super) footprint: Vec<Cell>,
    pub(super) clue: Clue,
    island: Box<dyn Island>,
}

impl IslandInfo {
    pub fn island(&self) -> &dyn Island {
        self.island.as_ref()
    }

    pub fn new(footprint: &[Cell], clue: Clue, island: Box<dyn Island>) -> Self {
        Self {
            footprint: footprint.to_owned(),
            clue,
            island,
        }
    }
}
