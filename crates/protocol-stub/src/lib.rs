//! STUB PROVVISORIO dei soli **messaggi** del protocollo.
//!
//! I tipi di base (`ShipId`, `Cell`, `Params`, `TurnToken`, `Clue`, la mappa,
//! ...) arrivano dal codice comune dei contractor. Qui ci sono solo i tipi dei
//! crate `messages` e `views`, che nel codice comune sono ancora vuoti.
//! Quando il WG li pubblica, questo crate sparisce e nella Ship cambia solo
//! `adapter.rs` (più gli `use` dei test).

use contractors::clues::Clue;
use contractors::geometry::{Cell, DefaultMap};
use contractors::shared::{IslandId, Params, Round, Seed, ShipId, TurnToken};

#[derive(Clone, Debug)]
pub struct Welcome {
    pub ship: ShipId,
    pub roster: Vec<ShipId>,
    pub params: Params,
    /// Tipo concreto e owned (il Protocol diceva `Map`, che è un trait).
    pub map: DefaultMap,
    pub weather_seed: Seed,
}

/// PROVVISORIO: la forma vera la decide il WG (Protocol, sezione 13.4).
#[derive(Clone, Debug, Default)]
pub struct ShipView {
    pub position: Option<Cell>,
    pub hull: u32,
    pub visible_ships: Vec<(ShipId, Cell)>,
}

/// PROVVISORIO: la forma vera la decide il WG (Protocol, sezione 13.3).
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Event {
    AllianceFormed { a: ShipId, b: ShipId },
    AllianceBroken { a: ShipId, b: ShipId },
    Declared { by: ShipId, cell: Cell },
}

/// PROVVISORIO: sottoinsieme della bozza del Protocol (sezione 11.1).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rejection {
    WrongRound { open: Round },
    StaleToken,
    NotANeighbour,
    OutsideArchipelago,
    CellIsLand,
    CellOccupied,
    AgainstTheWind,
    TooMuchMail,
}

#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EndReason {
    Sunk,
    Declared,
    RoundCap,
}

/// PROVVISORIO (Protocol, sezione 13.6).
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub ranking: Vec<ShipId>,
}

#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Action {
    Move { to: Cell },
    Moor { island: IslandId },
    AskClue,
    Bombard { target: ShipId },
    ProposeAlliance { to: ShipId },
    AcceptAlliance { proposer: ShipId },
    BreakAlliance,
    Declare,
    Hold,
}

/// Quello che una Ship spedisce (Protocol, sezione 9.1).
#[derive(Clone, Debug)]
pub struct Letter {
    pub to: ShipId,
    pub clues: Vec<Clue>,
    pub text: String,
}

/// Quello che una Ship riceve: il mittente lo aggiunge l'Admiralty.
#[derive(Clone, Debug)]
pub struct Delivered {
    pub round: Round,
    pub from: ShipId,
    pub clues: Vec<Clue>,
    pub text: String,
}

#[non_exhaustive]
#[derive(Debug)]
pub enum AdmiraltyToShip {
    Welcome(Welcome),
    RoundOpen {
        round: Round,
        deadline_ms: u32,
        view: ShipView,
        token: TurnToken,
    },
    RoundResult {
        round: Round,
        view: ShipView,
        events: Vec<Event>,
        inbox: Vec<Delivered>,
    },
    Rejected {
        round: Round,
        reason: Rejection,
    },
    GameOver {
        round: Round,
        reason: EndReason,
        outcome: Option<Outcome>,
    },
}

#[non_exhaustive]
#[derive(Debug)]
pub enum ShipToAdmiralty {
    Submit {
        round: Round,
        token: TurnToken,
        action: Action,
        outbox: Vec<Letter>,
    },
}
