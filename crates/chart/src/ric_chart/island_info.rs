use contractors::clues::Clue;
use contractors::geometry::Cell;
use contractors::islandtrait::island::Island;

pub struct IslandInfo {
    pub(super) footprint: Vec<Cell>,
    pub(super) clue: Clue,
    island: Box<dyn Island>,
}

impl IslandInfo {
    pub fn island(&self) -> &Box<dyn Island> {
        &self.island
    }

    pub fn new(footprint: &Vec<Cell>, clue: Clue, island: Box<dyn Island>) -> Self {
        Self {
            footprint: footprint.clone(),
            clue,
            island,
        }
    }
}
