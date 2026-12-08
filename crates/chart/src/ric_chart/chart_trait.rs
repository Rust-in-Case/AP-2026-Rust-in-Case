//! Trait implementation
use super::{IslandInfo, RicApply, RicValidate, ShipInfo, ValidatedAction};
use crate::RicMap;
use contractors::clues::Clue;
use contractors::conformance::chart::{Action, Chart, GenError, Outcome, Rejection, Report, ShipView, SpectatorView};
use contractors::geometry::{Cell, Map};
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

/// Rust in Case [`Chart`]
pub struct RicChart {
    map: RicMap,
    round: Round,
    clues: Vec<Clue>,
    pub(super) islands: BTreeMap<IslandId, IslandInfo>,
    pub(super) moored: BTreeMap<ShipId, IslandId>,
    params: Params,
    pub(super) treasure: Cell,
    w_seed: Seed,
    pub(super) ships: BTreeMap<ShipId, ShipInfo>,
    pub(super) alliances: Vec<(ShipId, ShipId)>,
    pub(super) proposals: Vec<(ShipId, ShipId)>,
    pub(super) winner: Option<ShipId>,
}

impl Chart for RicChart {
    type ValidatedAction = ValidatedAction;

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
        let island_fp = Self::island_place(&mut rng, &mut map, params.island_count)?;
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

        let islands = Self::clues_assign(&island_fp, &clues, &mut rng, params);
        dbg!("Clues assigned");

        // 9. Solvability Check: Verify full clue intersection equals exactly 1 cell. Advance seed and retry if failed
        Self::solvable(&map, &clues, treasure)?;
        dbg!("Solvable!");

        let ships = Self::ships_place(&map, params.hull_strength);

        Ok(Self {
            map,
            round: 0,
            clues,
            params: *params,
            islands,
            moored: BTreeMap::new(),
            treasure,
            w_seed: rng.next_u64(),
            ships,
            alliances: vec![],
            proposals: vec![],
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
            Action::AskClue => self.validate_askclue(ship),
            Action::Bombard { target } => self.validate_bombard(ship, *target),
            Action::ProposeAlliance { to } => self.validate_proposal(ship, *to),
            Action::AcceptAlliance { proposer } => self.validate_alliance(*proposer, ship),
            Action::BreakAlliance => self.validate_break(ship),
            Action::Declare => self.validate_declare(ship),
            Action::Hold => Ok(ValidatedAction::Hold),
            _ => Err(Rejection::OutsideArchipelago),
        }
    }

    /// Apply an already validated action. Cannot fail.
    fn apply(&mut self, action: Self::ValidatedAction) {
        match action {
            ValidatedAction::Move { ship, to } => self.apply_move(ship, to),
            ValidatedAction::Moor { ship, island } => self.apply_moor(ship, island),
            ValidatedAction::AskClue { ship, island } => self.apply_askclue(ship, island),
            ValidatedAction::Bombard { from, to } => self.apply_bombard(from, to),
            ValidatedAction::ProposeAlliance { from, to } => self.apply_proposal(from, to),
            ValidatedAction::AcceptAlliance { from, to } => self.apply_alliance(from, to),
            ValidatedAction::BreakAlliance { ship } => self.apply_break(ship),
            ValidatedAction::Declare { ship } => self.apply_declare(ship),
            ValidatedAction::Hold => (),
        }
    }

    /// End of round: the round number advances and the Islands take their turn.
    fn advance_round(&mut self) -> Vec<Report> {
        self.round += 1;
        todo!()
    }

    /// What a Ship is permitted to see.
    fn view_for(&self, _ship: ShipId) -> Option<ShipView> {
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

    fn is_sunken(&self, ship_id: ShipId) -> bool {
        if let Some(ship) = self.ships.get(&ship_id) {
            ship.ship_alive()
        } else {
            true
        }
    }

    fn learn(&mut self, _to: ShipId, _clues: &[Clue]) {
        todo!()
    }
}
