//! [`Chart`] implementation for [`RicChart`]
use super::{IslandInfo, RicApply, RicValidate, RicViews, ShipInfo, ValidatedAction};
use crate::RicMap;
use contractors::clues::Clue;
use contractors::conformance::{Chart, GenError};
use contractors::geometry::{Cell, Map};
use contractors::messages::messages::info_types::{Action, Outcome};
use contractors::shared::{IslandId, Params, Round, Seed, ShipId};
use contractors::views::{Rejection, Report, ShipView, SpectatorView};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

/// Rust in Case [`Chart`]: the full, authoritative state of one game.
///
/// Built only by [`Chart::generate`], so a value always has a connected sea,
/// one ship per corner, and clues that pin down exactly one treasure cell.
pub struct RicChart {
    /// The archipelago
    map: RicMap,
    /// Current round, starting at `0`
    round: Round,
    /// The full-strength clue of each island
    clues: Vec<Clue>,
    /// Islands by id
    pub(super) islands: BTreeMap<IslandId, IslandInfo>,
    /// Island each moored ship is at
    pub(super) moored: BTreeMap<ShipId, IslandId>,
    /// Game parameters the chart was generated with
    params: Params,
    /// The treasure cell
    pub(super) treasure: Cell,
    /// Seed of the wind stream
    w_seed: Seed,
    /// Ships by id, sunk ones included
    pub(super) ships: BTreeMap<ShipId, ShipInfo>,
    /// Active alliances, one pair each
    pub(super) alliances: Vec<(ShipId, ShipId)>,
    /// Pending proposals as `(proposer, target)`
    pub(super) proposals: Vec<(ShipId, ShipId)>,
    /// Ship that declared the treasure, if any
    pub(super) winner: Option<ShipId>,
}

impl Chart for RicChart {
    type ValidatedAction = ValidatedAction;

    /// # Panics
    ///
    /// If generation reaches clue assignment with at least one island,
    /// while `RicChart::island_create` is unimplemented
    fn generate(seed: Seed, params: &Params) -> Result<Self, GenError> {
        // 1. Seed reproducible random generator from the generation stream (not wall clock).
        let mut rng: ChaCha8Rng = ChaCha8Rng::seed_from_u64(seed);

        let radius = params.archipelago_radius;

        // 2. Create sea hex grid of `archipelago_radius` . Reject if radius ≤ `vision_range`.
        if radius <= params.vision_range {
            return Err(GenError::VisionRangeTooHigh);
        }
        // dbg!("Passed 2");

        let mut map = match Self::map_generate(radius) {
            Ok(val) => val,
            Err(error) => {
                println!("{error:?}");
                Self::empty_map()
            }
        };
        // dbg!("Generated a map");

        // 3. Place `island_count` connected island footprints.
        let island_fp = Self::island_place(&mut rng, &mut map, params.island_count)?;
        // dbg!("Placed islands");

        let retries = 3;

        // 4. Place `cliff_count` cliffs (must not touch islands or sea corners/adjacent cells)
        Self::cliff_place(&mut rng, &mut map, params.cliff_count, retries)?;
        // dbg!("Placed cliffs");

        // 5. Place `rock_count` rocks on clear water (never on corners or adjacent cells).
        Self::rock_place(&mut rng, &mut map, params.rock_count, retries)?;
        // dbg!("Placed rocks");

        // 6. Connectivity Check: Verify clear water is fully connected without crossing rocks
        if !Self::water_connected(&map) {
            return Err(GenError::WaterNotConnected);
        }
        // dbg!("Water is connected");

        // 7. Treasure Placement: Select clear water cell not adjacent to land/corners. Retry if impossible.
        let treasure = Self::treasure_place(&mut rng, &map)?;

        // 8. Assign one CLUE to each Island (Section 4).
        let clues: Vec<Clue> = Self::clues_generate(&mut rng, treasure, params.island_count, &map, map.corners())?;

        let islands = Self::clues_assign(&island_fp, &clues, &mut rng, params);
        // dbg!("Clues assigned");

        // 9. Solvability Check: Verify full clue intersection equals exactly 1 cell. Advance seed and retry if failed
        Self::solvable(&map, &clues, treasure)?;
        // dbg!("Solvable!");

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

    fn validate(&self, ship: ShipId, action: &Action) -> Result<Self::ValidatedAction, Rejection> {
        if !self.ships.contains_key(&ship) {
            return Err(Rejection::OutsideArchipelago);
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

    /// # Panics
    ///
    /// Always: not implemented yet
    fn advance_round(&mut self) -> Vec<Report> {
        self.round += 1;
        todo!()
    }

    fn view_for(&self, ship: ShipId) -> Option<ShipView> {
        Self::view_ship(self, ship)
    }

    fn spectator_view(&self) -> SpectatorView {
        Self::view_spectator(self)
    }

    fn outcome(&self) -> Option<Outcome> {
        if let Some(winner) = self.winner {
            Some(Outcome::Declared {
                winner,
                treasure: self.treasure,
            })
        } else if self.round == self.params.round_cap {
            Some(Outcome::RoundCap { ranking: self.rank() })
        } else if self.ships.iter().all(|(_, info)| !info.ship_alive()) {
            Some(Outcome::AllSunk { ranking: self.rank() })
        } else {
            None
        }
    }

    fn params(&self) -> Params {
        self.params
    }

    fn map(&self) -> &impl Map {
        &self.map
    }

    fn weather_seed(&self) -> Seed {
        self.w_seed
    }

    fn round(&self) -> Round {
        self.round
    }

    fn is_sunken(&self, ship_id: ShipId) -> bool {
        if let Some(ship) = self.ships.get(&ship_id) {
            !ship.ship_alive()
        } else {
            true
        }
    }

    fn learn(&mut self, to: ShipId, clues: &[Clue]) {
        let Some(info) = self.ships.get_mut(&to) else {
            return;
        };

        for clue in clues {
            let full = self.clues.contains(clue);

            info.clue_learn(*clue, full);
        }
    }
}
