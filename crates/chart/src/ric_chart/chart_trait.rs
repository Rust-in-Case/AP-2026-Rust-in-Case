///! Trait implementation
use super::{RicValidate, ShipInfo};
use crate::RicMap;
use contractors::clues::Clue;
use contractors::conformance::chart::{Action, Chart, GenError, Outcome, Rejection, Report, ShipView, SpectatorView};
use contractors::geometry::{Cell, Map};
use contractors::islandtrait::island::{Island, IslandInit};
use contractors::shared::{IslandId, Params, Round, Seed, ShipId};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

/* #[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Moves the Ship to a neighboring cell.
    Move {
        /// Destination cell.
        to: Cell,
    },

    /// Attempts to moor the Ship at an Island.
    Moor {
        /// Identifier of the Island where the Ship intends to moor.
        island: IslandId,
    },

    /// Requests a Clue from the Island where the Ship is moored.
    AskClue,

    /// Attempts to bombard another Ship.
    Bombard {
        /// Identifier of the Ship being targeted.
        target: ShipId,
    },

    /// Proposes an alliance to another Ship.
    ProposeAlliance {
        /// Identifier of the Ship receiving the proposal.
        to: ShipId,
    },

    /// Accepts an existing alliance proposal.
    AcceptAlliance {
        /// Identifier of the Ship that proposed the alliance.
        proposer: ShipId,
    },

    /// Breaks the Ship's current alliance.
    BreakAlliance,

    /// Declares that the Treasure is located at the Ship's current cell.
    Declare,

    /// Performs no action during the round.
    Hold,
} */

/// A reference [`Chart::ValidatedAction`]
#[derive(Debug)]
pub enum RicValidatedAction {
    Ok,
}

/// A reference [`Chart`]
pub struct RicChart {
    map: RicMap,
    round: Round,
    // pub(crate) _islands: Vec<Box<dyn Island>>,
    params: Params,
    pub(crate) treasure: Cell,
    w_seed: Seed,
    pub(crate) ships: BTreeMap<ShipId, ShipInfo>,
    pub(crate) alliances: Vec<(ShipId, ShipId)>,
    pub(crate) winner: Option<ShipId>,
}

impl Chart for RicChart {
    type ValidatedAction = RicValidatedAction;

    /// Generate the archipelago, returns a [`GenError`] if some step fails
    ///
    /// # Panics
    ///
    /// # Errors
    ///
    /// See [`GenError`] definitions
    fn generate(seed: Seed, params: &Params) -> Result<Self, GenError> {
        // 1. Seed reproducible random generator from the generation stream (not wall clock).
        let mut rng: ChaCha8Rng = ChaCha8Rng::seed_from_u64(seed);

        let radius = params.archipelago_radius;

        // 2. Create sea hex grid of `archipelago_radius` . Reject if radius ≤ `vision_range`.
        if radius <= params.vision_range {
            return Err(GenError::VisionRangeTooHigh);
        }
        dbg!("Passed 2");

        let mut map = match Self::map_generate(radius) {
            Ok(val) => val,
            Err(error) => {
                println!("{error:?}");
                Self::empty_map()
            }
        };
        dbg!("Generated a map");

        // 3. Place `island_count` connected island footprints.
        let island_ids = Self::island_place(&mut rng, &mut map, params.island_count)?;
        dbg!("Placed islands");

        let retries = 3;

        // 4. Place `cliff_count` cliffs (must not touch islands or sea corners/adjacent cells)
        Self::cliff_place(&mut rng, &mut map, params.cliff_count, retries)?;
        dbg!("Placed cliffs");

        // 5. Place `rock_count` rocks on clear water (never on corners or adjacent cells).
        Self::rock_place(&mut rng, &mut map, params.rock_count, retries)?;
        dbg!("Placed rocks");

        // 6. Connectivity Check: Verify clear water is fully connected without crossing rocks
        if !Self::water_connected(&map) {
            return Err(GenError::WaterNotConnected);
        }
        dbg!("Water is connected");

        // 7. Treasure Placement: Select clear water cell not adjacent to land/corners. Retry if impossible.
        let treasure = Self::treasure_place(&mut rng, &map)?;
        dbg!("Treasure placed");

        // 8. Assign one CLUE to each Island (Section 4).
        let clues: Vec<Clue> = Self::clues_generate(&mut rng, treasure, params.island_count, &map, map.corners())?;
        dbg!("Clues generated");

        // let islands = Self::clues_assign(&island_ids, &clues, &mut rng, params);
        dbg!("Clues assigned");

        // 9. Solvability Check: Verify full clue intersection equals exactly 1 cell. Advance seed and retry if failed
        Self::solvable(&map, &clues, treasure)?;
        dbg!("Solvable!");

        let ships = Self::ships_place(&map, params.hull_strength);

        Ok(Self {
            map,
            round: 0,
            params: *params,
            // _islands: islands,
            treasure,
            w_seed: rng.next_u64(),
            ships,
            alliances: vec![],
            winner: None,
        })
    }

    /// Decide whether an action is legal. The only way to obtain a `ValidatedAction`.
    ///
    /// # Errors
    ///
    /// See [`Rejection`] definitions
    fn validate(&self, ship: ShipId, action: &Action) -> Result<Self::ValidatedAction, Rejection> {
        if !self.ships.contains_key(&ship) {
            return Err(Rejection::NoSuchShip);
        }

        match action {
            Action::Move { to } => self.validate_move(ship, *to),
            Action::Moor { island } => self.validate_moor(ship, *island),
            Action::AskClue => Ok(Self::ValidatedAction::Ok),
            Action::Bombard { target } => Ok(Self::ValidatedAction::Ok),
            Action::ProposeAlliance { to } => self.validate_propose(ship, *to),
            Action::AcceptAlliance { proposer } => Ok(Self::ValidatedAction::Ok),
            Action::BreakAlliance => Ok(Self::ValidatedAction::Ok),
            Action::Declare => self.validate_declare(ship),
            Action::Hold => Ok(Self::ValidatedAction::Ok),
            _ => Err(Rejection::OutsideArchipelago),
        }

        // Ok(Self::ValidatedAction::Ok)
    }

    /// Apply an already validated action. Cannot fail.
    fn apply(&mut self, action: Self::ValidatedAction) -> Vec<Report> {
        todo!()
    }

    /// End of round: the round number advances and the Islands take their turn.
    fn advance_round(&mut self) -> Vec<Report> {
        self.round += 1;
        todo!()
    }

    /// What a Ship is permitted to see.
    fn view_for(&self, ship: ShipId) -> Option<ShipView> {
        todo!()
    }

    /// What a spectator sees: everything.
    fn spectator_view(&self) -> SpectatorView {
        todo!()
    }

    /// Outcome of the game
    fn outcome(&self) -> Option<Outcome> {
        if let Some(winner) = self.winner {
            Some(Outcome::Declared {
                winner,
                treasure: self.treasure,
            })
        } else if self.round == self.params.round_cap {
            Some(Outcome::RoundCap { ranking: self.rank() })
        } else {
            Some(Outcome::AllSunk { ranking: self.rank() })
        }
    }

    /// Parameters passed at [`Chart::generate()`]
    fn params(&self) -> Params {
        self.params
    }

    /// The [`Chart`] [`Map`]
    fn map(&self) -> &impl Map {
        &self.map
    }

    /// The weather [`Seed`]
    fn weather_seed(&self) -> Seed {
        self.w_seed
    }

    /// The current [`Round`]
    fn round(&self) -> Round {
        self.round
    }
}
