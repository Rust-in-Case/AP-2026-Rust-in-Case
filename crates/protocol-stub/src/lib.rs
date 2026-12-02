//! Provisional protocol messages, until the WG merges the real ones.
//!
//! The shared `messages` and `views` crates are still empty on `main` of the
//! common code. This crate mirrors the drafts on the `messages-testing` and
//! `views-feat-implementation` branches, built on the contractors' shared
//! types, so that switching to the real crates later only changes imports.
//!
//! Known differences from the drafts:
//! - `ShipView` has no `Report` (that type is not on `main` yet).
//! - `ShipToAdmiralty` and `AdmiraltyToShip` cannot derive `Clone`:
//!   `TurnToken` is `Clone` only on the draft branch, not at the revision we
//!   depend on.

use std::collections::BTreeSet;

use contractors::clues::Clue;
use contractors::geometry::{Cell, Map};
use contractors::shared::{IslandId, Params, Round, Seed, ShipId, TurnToken};

// ---------------------------------------------------------------------------
// Views (draft: views-feat-implementation)
// ---------------------------------------------------------------------------

/// What a Ship knows about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShipStatus {
    Afloat {
        position: Cell,
        hull: u32,
        moored: bool,
        ally: Option<ShipId>,
        owned_clues: BTreeSet<Clue>,
    },
    Sunk {
        sunk_round: Round,
        full_strength_clues_at_sinking: usize,
    },
}

/// What a Ship sees: the Ships in sight (its own and its ally's) and itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipView {
    pub view: Vec<(ShipId, Cell)>,
    pub ship_status: ShipStatus,
}

// ---------------------------------------------------------------------------
// Info types (draft: messages-testing, messages/info_types)
// ---------------------------------------------------------------------------

/// One action per round (Protocol 7.1).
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

/// Still to be decided by the WG (Protocol 13.3).
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Event {
    ToBeDecided,
}

/// Why an action or a submission was refused (Protocol 11.1).
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Rejection {
    WrongRound { open: Round },
    StaleToken,
    NotANeighbour,
    OutsideArchipelago,
    CellIsLand,
    CellOccupied { by: ShipId },
    AgainstTheWind,
    NotAdjacentToIsland,
    NoBerth,
    IslandRefused,
    NotMoored,
    OutOfRange,
    NotVisible,
    NoSuchShip,
    AlreadyAllied,
    NoSuchProposal,
    NotAllied,
    TargetHasSunk,
    TooMuchMail,
    TooManyClues,
    TooManyChars,
}

/// Why a Ship's game ended.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EndReason {
    Sunk(SunkReason),
    Declared,
    RoundCap,
}

/// How a Ship sank: a Ship always learns who shot it (Main 5.5).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SunkReason {
    HitRock,
    Shot(ShipId),
}

/// One line of the final ranking.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ShipStanding {
    pub ship: ShipId,
    pub full_clues: u8,
    pub sunk_round: Option<Round>,
}

/// How the whole game ended.
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    Declared { winner: ShipId, treasure: Cell },
    RoundCap { ranking: [ShipStanding; 6] },
    AllSunk { ranking: [ShipStanding; 6] },
}

/// What a Ship sends (Protocol 9.1).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Letter {
    pub to: ShipId,
    pub clues: Vec<Clue>,
    pub text: String,
}

/// What a Ship receives: the Admiralty adds the sender.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Delivered {
    pub round: Round,
    pub from: ShipId,
    pub clues: Vec<Clue>,
    pub text: String,
}

/// A letter as the Cartographer sees it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Relayed {
    pub round: Round,
    pub from: ShipId,
    pub to: ShipId,
    pub clues: Vec<Clue>,
    pub text: String,
}

// ---------------------------------------------------------------------------
// Messages (draft: messages-testing, messages/message_types/ship_messages.rs)
// ---------------------------------------------------------------------------

/// Ship → Admiralty.
#[derive(Debug, PartialEq, Eq)]
pub enum ShipToAdmiralty {
    Submit {
        round: Round,
        token: TurnToken,
        action: Action,
        /// At most 3 letters (Protocol 9.1).
        outbox: Vec<Letter>,
    },
}

/// Admiralty → Ship, generic over the map type like the draft.
/// (No `Clone`: see the note on `TurnToken` at the top.)
#[derive(Debug, PartialEq, Eq)]
pub enum AdmiraltyToShip<T: Map + Clone + PartialEq + Eq> {
    /// Always the first message a Ship receives.
    Welcome {
        ship: ShipId,
        roster: Vec<ShipId>,
        params: Params,
        map: T,
        weather_seed: Seed,
    },
    RoundOpen {
        round: Round,
        deadline_ms: u32,
        view: ShipView,
        token: TurnToken,
    },
    /// Rejections travel here, not in a message of their own mid-round.
    RoundResult {
        round: Round,
        view: ShipView,
        events: Vec<Event>,
        inbox: Vec<Delivered>,
        rejected: Vec<Rejection>,
    },
    /// The Ship must stop after this.
    GameOver {
        round: Round,
        reason: EndReason,
        outcome: Option<Outcome>,
    },
}
