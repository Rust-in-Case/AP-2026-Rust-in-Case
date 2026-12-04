use crate::validate_propose;

use super::{MapUpdatableCells, RicMap, RicMapErr, validate_declare, validate_moor, validate_move};
use contractors::clues::{Axis, Bound, Clue};
use contractors::conformance::chart::{Chart, GenErrItem, GenError, Outcome, Rejection, Report, ShipStanding};
use contractors::geometry::{Cell, Direction, Map, Terrain};
use contractors::islandtrait::island::{Island, IslandInit};
use contractors::shared::{IslandId, Params, Round, Seed, ShipId};
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Debug;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ShipInfo {
    pub(crate) hull: u32,
    pub(crate) position: Cell,
    pub(crate) clues: u16,
    pub(crate) full_clues: u8,
    pub(crate) sunken: Option<Round>,
}

#[non_exhaustive]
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
}

/// A reference [`Chart`]
pub struct RicChart {
    pub(crate) map: RicMap,
    round: Round,
    // _islands: Vec<Box<dyn Island>>,
    params: Params,
    pub(crate) treasure: Cell,
    pub(crate) w_seed: Seed,
    pub(crate) ships: BTreeMap<ShipId, ShipInfo>,
    pub(crate) alliances: Vec<(ShipId, ShipId)>,
    winner: Option<ShipId>,
}

/// A reference [`Chart::ValidatedAction`]
#[derive(Debug)]
pub enum RicValidatedAction {
    Ok,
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

        Ok(Self {
            map,
            round: 0,
            params: *params,
            // _islands: islands,
            _treasure: treasure,
            w_seed: rng.next_u64(),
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
            Action::Move { to } => validate_move::<Self>(&self, ship, *to),
            Action::Moor { island } => validate_moor::<Self>(&self, ship, *island),
            Action::AskClue => Ok(Self::ValidatedAction::Ok),
            Action::Bombard { target } => Ok(Self::ValidatedAction::Ok),
            Action::ProposeAlliance { to } => validate_propose::<Self>(&self, ship, *to),
            Action::AcceptAlliance { proposer } => Ok(Self::ValidatedAction::Ok),
            Action::BreakAlliance => Ok(Self::ValidatedAction::Ok),
            Action::Declare => validate_declare::<Self>(&self, ship),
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

impl RicChart {
    /// Place `param.cliff_count` [`Terrain::Cliff`]
    ///
    /// # Errors
    ///
    /// Returns [`GenError::CantPlace { item: GenErrorItem::Cliff }`] if cannot place any cliff after n-`retries`
    fn island_place<R: Rng + ?Sized, M: Map + MapUpdatableCells>(
        rng: &mut R,
        map: &mut M,
        islands: u8,
    ) -> Result<Vec<IslandId>, GenError> {
        let corners = map.corners();
        let mut excluded = BTreeSet::new();

        for c in corners {
            excluded.insert(c);
            excluded.extend(c.ring(1));
        }

        let mut island_ids = vec![];

        for _ in 0..islands {
            let candidates: Vec<Cell> = map.clear_cells().filter(|c| !excluded.contains(c)).collect();

            if candidates.is_empty() {
                return Err(GenError::CantPlace {
                    item: GenErrItem::Island,
                });
            }

            let island_cell = (0..1).find_map(|_| {
                let island_candidate = candidates.choose(rng)?;

                let mut island_fp: Vec<Cell> = vec![];

                if Self::island_filter(*island_candidate, map, &island_fp) {
                    island_fp.push(*island_candidate);
                }

                if island_fp.is_empty() {
                    return None;
                }

                let footprint: u8 = rng.random_range(0..=2);

                for _ in 2..=footprint {
                    if let Some(cell) = island_candidate
                        .ring(1)
                        .filter(|c| map.contains(*c))
                        .find(|c| Self::island_filter(*c, map, &island_fp))
                    {
                        island_fp.push(cell);
                    } else {
                        break;
                    }
                }

                Some(island_fp)
            });

            let Some(island_selected) = island_cell else {
                return Err(GenError::CantPlace {
                    item: GenErrItem::Island,
                });
            };

            if island_selected.is_empty() {
                return Err(GenError::CantPlace {
                    item: GenErrItem::Island,
                });
            }

            for island in island_selected {
                let island_id = IslandId(rng.random());

                if let Err(error) = map.update_cell(island, Terrain::Island(island_id)) {
                    println!("{error:?}");
                    return Err(GenError::CantPlace {
                        item: GenErrItem::Island,
                    });
                }

                island_ids.push(island_id);
            }
        }

        Ok(island_ids)
    }

    /// Check for possible [`Island`] footprint candidate
    fn island_filter(candidate: Cell, map: &impl Map, excluded: &[Cell]) -> bool {
        candidate
            .ring(1)
            .filter(|c| map.contains(*c) && !excluded.contains(c))
            .all(|c| !map.is_land(c))
    }

    /// Place `param.cliff_count` [`Terrain::Cliff`]
    ///
    /// # Errors
    ///
    /// Returns [`GenError::CantPlace { item: GenErrorItem::Cliff }`] if cannot place any cliff after n-`retries`
    fn cliff_place<'a, R: Rng, M: Map + MapUpdatableCells>(
        rng: &mut R,
        map: &'a mut M,
        cliffs: u16,
        retries: u8,
    ) -> Result<&'a mut M, GenError> {
        let corners = map.corners();
        let mut excluded = BTreeSet::new();

        for c in corners {
            excluded.insert(c);
            excluded.extend(c.ring(1));
        }

        for _ in 0..cliffs {
            let candidates: Vec<Cell> = map.clear_cells().filter(|c| !excluded.contains(c)).collect();

            let cliff_cell = (0..retries).find_map(|_| {
                let cliff_candidate = candidates.choose(rng)?;

                cliff_candidate
                    .ring(1)
                    .filter(|c| map.contains(*c))
                    .all(|c| !map.is_land(c))
                    .then_some(cliff_candidate)
            });

            let Some(cliff_selected) = cliff_cell else {
                return Err(GenError::CantPlace {
                    item: GenErrItem::Cliff,
                });
            };

            if let Err(error) = map.update_cell(*cliff_selected, Terrain::Cliff) {
                println!("{error:?}");
                return Err(GenError::CantPlace {
                    item: GenErrItem::Cliff,
                });
            }
        }

        Ok(map)
    }

    /// Place `param.rock_count` [`Terrain::Rock`]
    ///
    /// # Errors
    ///
    /// Returns [`GenError::CantPlace { item: GenErrorItem::Rock }`] if cannot place any rock after n-`retries`
    fn rock_place<'a, R: Rng, M: Map + MapUpdatableCells>(
        rng: &mut R,
        map: &'a mut M,
        rocks: u16,
        retries: u8,
    ) -> Result<&'a mut M, GenError> {
        let corners = map.corners();
        let mut excluded = BTreeSet::new();

        for cell in corners {
            excluded.insert(cell);
            excluded.extend(cell.ring(1));
        }

        for _ in 0..rocks {
            let candidates: Vec<Cell> = map.clear_cells().filter(|c| !excluded.contains(c)).collect();

            let rock_cell = (0..retries).find_map(|_| {
                let rock_candidate = candidates.choose(rng)?;

                Some(rock_candidate)
            });

            let Some(rock_selected) = rock_cell else {
                return Err(GenError::CantPlace { item: GenErrItem::Rock });
            };

            if let Err(error) = map.update_cell(*rock_selected, Terrain::Rock) {
                println!("{error:?}");
                return Err(GenError::CantPlace { item: GenErrItem::Rock });
            }
        }

        Ok(map)
    }

    /// Checks wether water is connected
    fn water_connected<M: Map>(map: &M) -> bool {
        let total = map.water_cells().count();
        if total == 0 {
            return true;
        }

        let Some(start) = map.water_cells().next() else {
            return true;
        };

        let mut visited: BTreeSet<Cell> = BTreeSet::new();
        let mut queue = VecDeque::new();

        visited.insert(start);
        queue.push_back(start);

        while let Some(cell) = queue.pop_front() {
            for next in cell.ring(1) {
                if map.contains(next) && map.is_water(next) && visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }

        visited.len() == total
    }

    /// Finds a cell for the treasure
    ///
    /// # Errors
    ///
    /// Returns [`GenError::CantPlace { item: GenErrorItem::Treasure }`] if a cell cannot be found
    fn treasure_place<R: Rng, M: Map>(rng: &mut R, map: &M) -> Result<Cell, GenError> {
        let candidates = Self::treasure_candidates(map);
        let treasure_cell = candidates.choose(rng);

        let Some(treasure_selected) = treasure_cell else {
            return Err(GenError::CantPlace {
                item: GenErrItem::Treasure,
            });
        };

        Ok(*treasure_selected)
    }

    /// Filters and return a vector containing the possible candidates for a treasure
    fn treasure_candidates<M: Map>(map: &M) -> Vec<Cell> {
        let corners = map.corners();
        let mut excluded = BTreeSet::new();

        for c in corners {
            excluded.insert(c);
            excluded.extend(c.ring(1));
        }

        map.water_cells()
            .filter(|c| {
                // Not a corner not adjacent to one
                // Nor a rock
                if excluded.contains(c) || map.terrain(*c).is_some_and(|t| t == Terrain::Rock) {
                    false
                } else {
                    c.ring(1)
                        .filter(|c_neib| map.contains(*c_neib))
                        .all(|c_neib| !map.is_land(c_neib))
                }
            })
            .collect()
    }

    /// Generates and assign a [`Clue`] to an [`Island`]
    ///
    /// # Errors
    ///
    /// [`GenError::Unsolvable`] if an [`Island`] cannot have a [`Clues`]
    fn clues_generate<R: Rng, M: Map>(
        rng: &mut R,
        treasure: Cell,
        islands: u8,
        map: &M,
        corners: [Cell; 6],
    ) -> Result<Vec<Clue>, GenError> {
        let radius = map.radius().cast_signed();
        let num_islands = usize::from(islands);

        let mut clues: Vec<Clue> = vec![];

        let elim_thrshold = 1. / f64::from(islands);
        let treasure_candidates = Self::treasure_candidates(map);

        let mut retries: u8 = 0;

        while clues.len() < num_islands && retries < 100 {
            let clue = Self::clue_single_gen(rng, corners, treasure, radius);

            if clue.holds(treasure) && Self::clue_eliminates(&clue, &treasure_candidates) >= elim_thrshold {
                clues.push(clue);
                retries = 0;
            } else {
                retries += 1;
            }
        }

        if clues.len() == num_islands {
            Ok(clues)
        } else {
            Err(GenError::Unsolvable)
        }
    }

    /// Generate a true [`Clue`]
    fn clue_single_gen<R: Rng>(rng: &mut R, corners: [Cell; 6], treasure: Cell, radius: i32) -> Clue {
        let clue_type: u8 = rng.random_range(0..=3);

        // Clue::Within
        if clue_type == 0 {
            let centre = Self::cell_random(rng, treasure, radius);
            let max_dist = corners.map(|c| centre.distance(c)).iter().max().unwrap().to_owned();

            let min_dist = centre.distance(treasure);

            Clue::Within {
                centre,
                radius: rng.random_range(min_dist..=max_dist),
            }

        // Clue::Beyond
        } else if clue_type == 1 {
            let centre = Self::cell_random(rng, treasure, radius);
            let max_dist = centre.distance(treasure).saturating_sub(1);

            Clue::Beyond {
                centre,
                radius: rng.random_range(0..=max_dist),
            }
        // Clue::HalfPlane
        } else if clue_type == 2 {
            let rng_axis: u8 = rng.random_range(0..=2);
            let rng_bound: u8 = rng.random_range(0..=1);

            let axis = match rng_axis {
                1 => Axis::R,
                2 => Axis::S,
                _ => Axis::Q, // also matches 0 but clippy complains
            };

            let treasure_prop = match rng_axis {
                1 => treasure.r,
                2 => treasure.s(),
                _ => treasure.q, // also matches 0 but clippy complains
            };

            Clue::HalfPlane {
                axis,
                bound: if rng_bound == 0 {
                    let min_val = -radius;
                    let max_val = treasure_prop;

                    let k = rng.random_range(min_val..=max_val);

                    Bound::AtLeast(k)
                } else {
                    let min_val = treasure_prop;
                    let max_val = radius;

                    let k = rng.random_range(min_val..=max_val);

                    Bound::AtMost(k)
                },
            }

        // Clue::Nearer
        } else {
            let cell_1 = Self::cell_random(rng, treasure, radius);
            let cell_2 = Self::cell_random(rng, treasure, radius);

            if cell_1.q == cell_2.q && cell_1.r == cell_2.r {
                return Self::clue_single_gen(rng, corners, treasure, radius);
            }

            let c1_dist = treasure.distance(cell_1);
            let c2_dist = treasure.distance(cell_2);

            match c1_dist.cmp(&c2_dist) {
                Ordering::Less => Clue::Nearer { a: cell_1, b: cell_2 },
                Ordering::Greater => Clue::Nearer { a: cell_2, b: cell_1 },
                Ordering::Equal => Self::clue_single_gen(rng, corners, treasure, radius),
            }
        }
    }

    /// Calculates how much a [`Clue`] eliminates
    #[allow(clippy::cast_precision_loss)]
    #[must_use]
    fn clue_eliminates(clue: &Clue, candidates: &[Cell]) -> f64 {
        let total = candidates.len();
        let filtered = total - candidates.iter().filter(|c| clue.holds(**c)).count();

        (filtered as f64) / (total as f64)
    }

    /// Helper function to pick a random [`Cell`] within a `radius`
    /// that is not the treasure's [`Cell`]
    fn cell_random<R: Rng>(rng: &mut R, treasure: Cell, radius: i32) -> Cell {
        let q_rand = rng.random_range(-radius..=radius);
        let r_rand = rng.random_range(-radius..=radius);

        if treasure.q == q_rand && treasure.r == r_rand {
            Self::cell_random(rng, treasure, radius)
        } else {
            Cell { q: q_rand, r: r_rand }
        }
    }

    /// Checks wether game is solvable
    ///
    /// # Errors
    ///
    /// [`GenError::Unsolvable`] if the game is unsolvable
    fn solvable<M: Map>(map: &M, clues: &[Clue], treasure: Cell) -> Result<(), GenError> {
        if clues.is_empty() {
            return Err(GenError::Unsolvable);
        }

        let mut candidates = Self::treasure_candidates(map);
        candidates.retain(|cell| clues.iter().all(|clue| clue.holds(*cell)));

        if candidates.len() != 1 || candidates[0] != treasure {
            Err(GenError::Unsolvable)
        } else {
            Ok(())
        }
    }

    /// Assigns a [`Clue`] to an [`Island`]
    #[must_use]
    fn clues_assign<R: Rng>(
        island_ids: &[IslandId],
        clues: &[Clue],
        rng: &mut R,
        params: &Params,
    ) -> Vec<Box<dyn Island>> {
        let islands: Vec<Box<dyn Island>> = island_ids
            .iter()
            .zip(clues)
            .map(|(&id, &clue)| {
                let seed: Seed = rng.random();
                Self::island_create(id, clue, seed, *params)
            })
            .collect();

        islands
    }

    /// Empty [`RicMap`], used to recover invalid `map_generate`
    #[must_use]
    fn empty_map() -> RicMap {
        RicMap::empty()
    }

    /// Generates a new [`RicMap`]
    ///
    /// # Errors
    ///
    /// see [`RicMap::init`]
    fn map_generate(radius: u32) -> Result<RicMap, RicMapErr> {
        let cells: BTreeMap<Cell, Terrain> = Self::cells_generate(radius)?;
        let map = RicMap::init(radius, cells)?;

        Ok(map)
    }

    /// Generate a `BTreeMap<Cell,Terrain>` cells
    ///
    /// # Errors
    ///
    /// [`RicMap::InvalidRadius`] if the `radius` exceeds the bounds
    fn cells_generate(radius: u32) -> Result<BTreeMap<Cell, Terrain>, RicMapErr> {
        if !RicMap::radius_bound(radius) {
            return Err(RicMapErr::InvalidRadius);
        }

        let rad: i32 = radius.cast_signed();
        let neg_rad: i32 = -rad;

        let mut cells: BTreeMap<Cell, Terrain> = BTreeMap::new();

        for q in neg_rad..=rad {
            let r_min = neg_rad.max(neg_rad.saturating_sub(q));
            let r_max = rad.min(rad.saturating_sub(q));

            for r in r_min..=r_max {
                cells.insert(Cell { q, r }, Terrain::Clear);
            }
        }

        Ok(cells)
    }

    /// Creates an [`Island`]
    fn island_create(island_id: IslandId, clue: Clue, seed: Seed, params: Params) -> Box<dyn Island> {
        todo!()
    }

    /// Ranking of the sips
    fn rank(&self) -> [ShipStanding; 6] {
        todo!()
    }
}
