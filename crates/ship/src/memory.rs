//! Knowledge: it's the mutable state knowledge of the ship. It changes during the game

use std::collections::BTreeMap;

use contractors::clues::Clue;
use contractors::geometry::{Cell, DefaultMap};
use contractors::shared::{Params, Round, Seed, ShipId};
use protocol::Rejection;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UntrustedClue {
    pub from: ShipId,
    pub round: Round,
    pub clue: Clue,
}

#[derive(Debug)]
#[expect(
    dead_code,
    reason = "letti dai moduli di analisi non ancora scritti; togliere quando collegati"
)]
pub(crate) struct Knowledge {
    pub me: ShipId, // my ship id
    pub roster: Vec<ShipId>,
    pub params: Params,
    pub map: DefaultMap,
    pub wind_seed: Seed,
    pub last_known_round: Round, // from RoundOpen or RoundResult
    pub position: Option<Cell>,
    pub hull: u32,
    // the last received rejection, saving also the round
    pub last_rejection: Option<(Round, Rejection)>,
    // clues from letters, already checked if the cell is in the map
    // ! idea può essere fare overflow alle altre con cell fuori (da verificare)
    pub untrusted_clues: Vec<UntrustedClue>,
    // impossible clues received from the others
    pub impossible_clues_from: BTreeMap<ShipId, u32>,
}

impl Knowledge {
    // Store impossible clue received from a ship
    pub(crate) fn record_impossible_clue(&mut self, from: ShipId) {
        // ShipId by value since ShipId (u8) is Copy
        let n = self.impossible_clues_from.entry(from).or_insert(0);
        *n = n.saturating_add(1); // To avoid overflow (we colud have overflow with +1) saturating_add goes at max at u32::MAX
    }
}
