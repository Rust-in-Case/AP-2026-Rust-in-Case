use super::{RicChart, ShipInfo};
use crate::ric_chart::island_info::IslandInfo;
use crate::{MapUpdatableCells, RicMap, RicMapErr};
use contractors::clues::{Axis, Bound, Clue};
use contractors::conformance::{GenErrItem, GenError};
use contractors::geometry::{Cell, Map, Terrain};
use contractors::islandtrait::island::Island;
use contractors::messages::messages::info_types::ShipStanding;
use contractors::shared::{IslandId, Params, Round, Seed, ShipId};
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

impl RicChart {
    /// Places `islands` [`Terrain::Island`] footprints of one or two cells each, away from corners
    /// and their neighbours, with no other land around them.
    ///
    /// Returns each new [`IslandId`] with its footprint cells. Ids are unique.
    ///
    /// # Errors
    ///
    /// [`GenError::CantPlace`] with [`GenErrItem::Island`] if a picked cell has land around it
    /// or no clear cell is left.
    pub(super) fn island_place<R: Rng + ?Sized, M: Map + MapUpdatableCells>(
        rng: &mut R,
        map: &mut M,
        islands: u8,
    ) -> Result<BTreeMap<IslandId, Vec<Cell>>, GenError> {
        let corners = map.corners();
        let mut excluded = BTreeSet::new();

        for c in corners {
            excluded.insert(c);
            excluded.extend(c.ring(1));
        }

        let mut island_ids = BTreeMap::new();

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

            let mut island_id = IslandId(rng.random());

            while island_ids.contains_key(&island_id) {
                island_id = IslandId(rng.random());
            }

            for island in &island_selected {
                if let Err(error) = map.update_cell(*island, Terrain::Island(island_id)) {
                    println!("{error:?}");
                    return Err(GenError::CantPlace {
                        item: GenErrItem::Island,
                    });
                }
            }

            island_ids.insert(island_id, island_selected);
        }

        Ok(island_ids)
    }

    /// Whether `candidate` has no land around it, ignoring cells outside the map and in `excluded`
    pub(super) fn island_filter(candidate: Cell, map: &impl Map, excluded: &[Cell]) -> bool {
        candidate
            .ring(1)
            .filter(|c| map.contains(*c) && !excluded.contains(c))
            .all(|c| !map.is_land(c))
    }

    /// Places `cliffs` [`Terrain::Cliff`] on clear cells with no land around them,
    /// away from corners and their neighbours
    ///
    /// # Errors
    ///
    /// [`GenError::CantPlace`] with [`GenErrItem::Cliff`] if a cliff cannot be placed within `retries` picks
    pub(super) fn cliff_place<'a, R: Rng, M: Map + MapUpdatableCells>(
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

    /// Places `rocks` [`Terrain::Rock`] on clear cells away from corners and their neighbours
    ///
    /// # Errors
    ///
    /// [`GenError::CantPlace`] with [`GenErrItem::Rock`] if no clear cell is left or `retries` is `0`
    pub(super) fn rock_place<'a, R: Rng, M: Map + MapUpdatableCells>(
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

    /// Whether every water cell is reachable from every other one through water.
    /// `true` for a map with no water.
    pub(super) fn water_connected<M: Map>(map: &M) -> bool {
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

    /// Picks a random cell among [`Self::treasure_candidates`] for the treasure
    ///
    /// # Errors
    ///
    /// [`GenError::CantPlace`] with [`GenErrItem::Treasure`] if there is no candidate
    pub(super) fn treasure_place<R: Rng, M: Map>(rng: &mut R, map: &M) -> Result<Cell, GenError> {
        let candidates = Self::treasure_candidates(map);
        let treasure_cell = candidates.choose(rng);

        let Some(&treasure_selected) = treasure_cell else {
            return Err(GenError::CantPlace {
                item: GenErrItem::Treasure,
            });
        };

        Ok(treasure_selected)
    }

    /// Water cells that can hold the treasure: not a rock, not a corner or next to one,
    /// and with no land around them
    pub(super) fn treasure_candidates<M: Map>(map: &M) -> Vec<Cell> {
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

    /// Generates one true [`Clue`] per island.
    ///
    /// Every clue holds for `treasure` and rules out at least `1 / islands`
    /// of the treasure candidates.
    ///
    /// # Errors
    ///
    /// [`GenError::Unsolvable`] if 100 picks in a row fail to give a useful clue
    pub(super) fn clues_generate<R: Rng, M: Map>(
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

    /// Generates a random [`Clue`] that holds for `treasure`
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

    /// Share of `candidates` that `clue` rules out, from `0.0` to `1.0`.
    /// `NaN` if `candidates` is empty.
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

    /// Checks that all `clues` together leave `treasure` as the only treasure candidate
    ///
    /// # Errors
    ///
    /// [`GenError::Unsolvable`] if `clues` is empty or does not narrow the candidates down to `treasure`
    pub(super) fn solvable<M: Map>(map: &M, clues: &[Clue], treasure: Cell) -> Result<(), GenError> {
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

    /// Builds an [`IslandInfo`] for each island, pairing islands and `clues` in order.
    /// Extra islands or clues are dropped.
    ///
    /// # Panics
    ///
    /// If any island gets a clue, while [`Self::island_create`] is unimplemented
    #[must_use]
    pub(super) fn clues_assign<R: Rng>(
        island_ids: &BTreeMap<IslandId, Vec<Cell>>,
        clues: &[Clue],
        rng: &mut R,
        params: &Params,
    ) -> BTreeMap<IslandId, IslandInfo> {
        /* let islands: BTreeMap<IslandId, IslandInfo> = */
        island_ids
            .iter()
            .zip(clues)
            .map(|((id, footprint), &clue)| {
                let seed: Seed = rng.random();
                let island = Self::island_create(*id, clue, seed, *params);

                (*id, IslandInfo::new(footprint, island))
            })
            .collect()

        /* islands */
    }

    /// Empty [`RicMap`], used when [`Self::map_generate`] fails
    #[must_use]
    pub(super) fn empty_map() -> RicMap {
        RicMap::empty()
    }

    /// Generates a hexagonal [`RicMap`] of `radius`, all [`Terrain::Clear`]
    ///
    /// # Errors
    ///
    /// [`RicMapErr::InvalidRadius`] if `radius` is out of bounds, or any error of [`RicMap::init`]
    pub(super) fn map_generate(radius: u32) -> Result<RicMap, RicMapErr> {
        let cells: BTreeMap<Cell, Terrain> = Self::cells_generate(radius)?;
        let map = RicMap::init(radius, cells)?;

        Ok(map)
    }

    /// Every cell of a hexagon of `radius`, all [`Terrain::Clear`]
    ///
    /// # Errors
    ///
    /// [`RicMapErr::InvalidRadius`] if `radius` is out of bounds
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
    ///
    /// # Panics
    ///
    /// Always: not implemented yet
    fn island_create(_island_id: IslandId, _clue: Clue, _seed: Seed, _params: Params) -> Box<dyn Island> {
        todo!()
    }

    /// Standing of every ship, in [`ShipId`] order
    ///
    /// # Panics
    ///
    /// If the chart does not hold exactly 6 ships
    pub(super) fn rank(&self) -> [ShipStanding; 6] {
        // Needed to order the ships
        let ships: BTreeSet<Ranking> = self
            .ships
            .iter()
            .map(|(id, info)| Ranking {
                ship: *id,
                full_clues: info.full_clues(),
                sunk_round: info.sunken(),
            })
            .collect();

        let ships: Vec<ShipStanding> = ships
            .iter()
            .map(|rnk| ShipStanding {
                ship: rnk.ship,
                full_clues: rnk.full_clues,
                sunk_round: rnk.sunk_round,
            })
            .collect();

        ships.try_into().expect("Expected exactly 6 ships standing")
    }

    /// One afloat ship per map corner, with `hull` points, ids `0` to `5` in corner order
    #[allow(clippy::cast_possible_truncation)]
    pub(super) fn ships_place<M: Map>(map: &M, hull: u32) -> BTreeMap<ShipId, ShipInfo> {
        let mut ships = BTreeMap::new();

        for (i, corner) in map.corners().into_iter().enumerate() {
            ships.insert(ShipId(i as u8), ShipInfo::new(hull, corner));
        }

        ships
    }
}

#[derive(PartialEq, Eq)]
struct Ranking {
    ship: ShipId,
    full_clues: u8,
    sunk_round: Option<Round>,
}

impl Ord for Ranking {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = self.full_clues.cmp(&other.full_clues);

        match order {
            Ordering::Equal => self.ship.cmp(&other.ship),
            _ => order,
        }
    }
}

impl PartialOrd for Ranking {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
