use contractors::geometry::Cell;
use contractors::shared::ShipId;
use contractors::views::KeyedSource;

type VecShipPositions = Vec<(ShipId, Option<Cell>)>;

/// Ship positions, as a [`KeyedSource`]
#[derive(Debug)]
pub struct ShipPositions {
    pos: VecShipPositions,
}

impl ShipPositions {
    /// No positions
    pub fn new() -> Self {
        Self { pos: vec![] }
    }

    /// Wraps `pos` as is
    pub fn from(pos: VecShipPositions) -> Self {
        Self { pos }
    }

    /// The wrapped positions, in insertion order
    pub fn pos(&self) -> &VecShipPositions {
        &self.pos
    }
}

impl KeyedSource for ShipPositions {
    type Key = ShipId;
    type Value = Option<Cell>;

    fn iter(&self) -> Box<dyn Iterator<Item = (Self::Key, &Self::Value)> + '_> {
        Box::new(self.pos.iter().map(|(id, pos)| (*id, pos)))
    }

    fn get(&self, key: Self::Key) -> &Self::Value {
        self.pos
            .iter()
            .find_map(|(id, pos)| if *id == key { Some(pos) } else { None })
            .unwrap_or(&None)
    }
}
