use crate::contractors::{Round, ShipId};
use std::cmp::Ordering;

#[derive(PartialEq, Eq)]
pub struct Ranking {
    pub ship: ShipId,
    pub full_clues: u8,
    pub sunk_round: Option<Round>,
}

impl Ord for Ranking {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = self.full_clues.cmp(&other.full_clues);

        match order {
            Ordering::Equal => self.ship.cmp(&other.ship),
            _ => order,
        }
    }
}

impl PartialOrd for Ranking {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
