//! Knowledge: the whole knowledge of our ship.
//!
//! Da aggiungere mano a mano:
//! (schede dei rivali, Isole visitate, insieme dei candidati, ...).

use std::collections::{BTreeMap, BTreeSet};

use contractors::clues::Clue;
use contractors::geometry::{Cell, DefaultMap};
use contractors::shared::{Params, Round, Seed, ShipId};
use protocol::Rejection;

// To define a clue received from another ship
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
    pub me: ShipId,
    pub roster: Vec<ShipId>,
    pub params: Params,
    pub map: DefaultMap,
    pub weather_seed: Seed,
    // last round that we know, from RoundOpen o RoundResult
    pub round: Round,
    pub position: Option<Cell>,
    pub hull: u32,
    // from the last ShipView
    pub moored: bool,
    // if i have an alliance
    pub ally: Option<ShipId>,
    // clues that i own based on the chart, from the last ShipView
    pub owned_clues: BTreeSet<Clue>,
    // rejection received from the last round when had at leat one rejection
    pub last_rejections: Option<(Round, Vec<Rejection>)>,
    // clues received from letters, already checked
    pub untrusted_clues: Vec<UntrustedClue>,
    // impossible clues send from the ships (cells not in the map)
    pub impossible_clues_from: BTreeMap<ShipId, u32>,
}

impl Knowledge {
    // Stores an impossible clue received from a ship
    pub(crate) fn record_impossible_clue(&mut self, from: ShipId) {
        let n = self.impossible_clues_from.entry(from).or_insert(0);
        *n = n.saturating_add(1);
    }
}
