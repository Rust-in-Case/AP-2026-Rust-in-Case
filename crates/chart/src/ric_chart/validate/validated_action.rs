use crate::contractors::{Cell, IslandId, ShipId};

/// An action that passed [`RicValidate`] against the chart state it was checked on.
///
/// Only the validators build it, so holding one means the action was legal at check time.
#[derive(Debug)]
pub enum ValidatedAction {
    /// `ship` sails to the neighbouring cell `to`.
    Move { ship: ShipId, to: Cell },
    /// `ship` moors at `island`.
    Moor { ship: ShipId, island: IslandId },
    /// `ship` asks the `island` it is moored at for a clue.
    AskClue { ship: ShipId, island: IslandId },
    /// `from` fires at `to`.
    Bombard { from: ShipId, to: ShipId },
    /// `from` proposes an alliance to `to`.
    ProposeAlliance { from: ShipId, to: ShipId },
    /// `to` accepts the alliance proposed by `from`.
    AcceptAlliance { from: ShipId, to: ShipId },
    /// `ship` leaves its alliance.
    BreakAlliance { ship: ShipId },
    /// `ship` declares it found the treasure.
    Declare { ship: ShipId },
    /// The ship does nothing this round.
    Hold,
}
