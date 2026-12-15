use contractors::geometry::Cell;
use contractors::shared::ShipId;
use contractors::views::KeyedSource;

type VecShipPositions = Vec<(ShipId, Option<Cell>)>;

/// Position of ship of the game. Return type of [`ShipInfo<Cell>`]
#[derive(Debug)]
pub struct ShipPositions {
    pos: VecShipPositions,
}

impl ShipPositions {
    /// Generates an empty [`ShipPositions`]
    pub fn new() -> Self {
        Self { pos: vec![] }
    }

    /// Generates a [`ShipPositions`] from a set of [`VecShipPositions`]
    pub fn from(pos: VecShipPositions) -> Self {
        Self { pos }
    }

    /// Returns the positions of Ships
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
            .unwrap()
    }
}
