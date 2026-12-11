//! Here the ship decides what to do
//!
//! Now it always plays Hold.

use std::time::Instant;

use protocol::{Action, Letter};

use crate::memory::Knowledge;

// The decision that a ship makes in a round
#[derive(Debug)]
pub(crate) struct Decision {
    pub action: Action,      // the action to play
    pub outbox: Vec<Letter>, // the letters to send
}

#[derive(Clone, Copy, Debug)]
#[expect(dead_code, reason = "decide lo userà quando farà calcoli costosi")]
pub(crate) struct Deadline {
    pub think_until: Instant, // the time limit to make a decision
}

#[must_use] // avid to miss implementation of future things
pub(crate) fn decide(_knowledge: &Knowledge, _deadline: Deadline) -> Decision {
    Decision {
        action: Action::Hold,
        outbox: Vec::new(),
    }
}
