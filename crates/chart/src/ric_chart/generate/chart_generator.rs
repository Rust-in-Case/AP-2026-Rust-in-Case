use super::IslandInfo;
use crate::contractors::{
    Axis, Bound, Cell, Clue, GenErrItem, GenError, Island, IslandId, IslandInit, Map, Params, Seed, ShipId, Terrain,
};
use crate::ric_chart::ShipInfo;
use crate::{MapUpdatableCells, RicMap};
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// State of one chart generation: the seeded rng, the map being built and the [`Params`].
///
/// Every random pick comes from the rng seeded in [`Self::new`],
/// so the same seed and params always give the same chart.
pub struct ChartGenerator {
    rng: ChaCha8Rng,
    map: RicMap,
    params: Params,
    /// Picks per cliff or rock before giving up
    retries: u8,
}

impl ChartGenerator {
    /// Seeds the rng from `seed` and builds an all [`Terrain::Clear`] map of
    /// `params.archipelago_radius`. Cliffs and rocks get `retries` picks each.
    ///
    /// If the radius is invalid the error is printed and the map is empty.
    pub fn new(seed: Seed, params: Params, retries: u8) -> Self {
        let map = match RicMap::new(params.archipelago_radius) {
            Ok(map) => map,
            Err(error) => {
                println!("{error:?}");
                RicMap::empty()
            }
        };

        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            map,
            params,
            retries,
        }
    }

    /// Ends generation, giving back the map and a weather seed
    pub fn done(mut self) -> (RicMap, Seed) {
        (self.map, self.rng.next_u64())
    }

    /// Places `params.island_count` [`Terrain::Island`] footprints of one or two cells each,
    /// away from corners and their neighbours, with no other land around them.
    ///
    /// Returns each new [`IslandId`] with its footprint cells. Ids are unique.
    ///
    /// # Errors
    ///
    /// [`GenError::CantPlace`] with [`GenErrItem::Island`] if a picked cell has land around it
    /// or no clear cell is left.
    pub fn island_place(&mut self) -> Result<BTreeMap<IslandId, Vec<Cell>>, GenError> {
        let corners = self.map.corners();
        let map = &mut self.map;
        let rng = &mut self.rng;

        let mut island_ids = BTreeMap::new();
        let mut candidates: Vec<Cell> = map.clear_cells().filter(|&c| !Self::near_corner(&corners, c)).collect();

        for _ in 0..self.params.island_count {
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

            for &island in &island_selected {
                if let Err(error) = map.update_cell(island, Terrain::Island(island_id)) {
                    println!("{error:?}");
                    return Err(GenError::CantPlace {
                        item: GenErrItem::Island,
                    });
                }
                candidates.retain(|&c| c != island);
            }

            island_ids.insert(island_id, island_selected);
        }

        Ok(island_ids)
    }

    /// Whether `candidate` has no land around it, ignoring cells outside the map and in `excluded`
    fn island_filter(candidate: Cell, map: &impl Map, excluded: &[Cell]) -> bool {
        candidate
            .ring(1)
            .filter(|c| map.contains(*c) && !excluded.contains(c))
            .all(|c| !map.is_land(c))
    }

    /// Places `params.cliff_count` [`Terrain::Cliff`] on clear cells with no land around them,
    /// away from corners and their neighbours
    ///
    /// # Errors
    ///
    /// [`GenError::CantPlace`] with [`GenErrItem::Cliff`] if a cliff cannot be placed within `retries` picks
    pub fn cliff_place(&mut self) -> Result<(), GenError> {
        let corners = self.map.corners();
        let map = &mut self.map;
        let rng = &mut self.rng;

        let mut candidates: Vec<Cell> = map.clear_cells().filter(|&c| !Self::near_corner(&corners, c)).collect();

        for _ in 0..self.params.cliff_count {
            let cliff_cell = (0..self.retries).find_map(|_| {
                let cliff_candidate = candidates.choose(rng)?;

                cliff_candidate
                    .ring(1)
                    .filter(|c| map.contains(*c))
                    .all(|c| !map.is_land(c))
                    .then_some(cliff_candidate)
            });

            let Some(&cliff_selected) = cliff_cell else {
                return Err(GenError::CantPlace {
                    item: GenErrItem::Cliff,
                });
            };

            if let Err(error) = map.update_cell(cliff_selected, Terrain::Cliff) {
                println!("{error:?}");
                return Err(GenError::CantPlace {
                    item: GenErrItem::Cliff,
                });
            }

            candidates.retain(|&c| c != cliff_selected);
        }

        Ok(())
    }

    /// Places `params.rock_count` [`Terrain::Rock`] on clear cells away from corners and their neighbours
    ///
    /// # Errors
    ///
    /// [`GenError::CantPlace`] with [`GenErrItem::Rock`] if no clear cell is left or `retries` is `0`
    pub fn rock_place(&mut self) -> Result<(), GenError> {
        let corners = self.map.corners();
        let map = &mut self.map;
        let rng = &mut self.rng;

        let mut candidates: Vec<Cell> = map.clear_cells().filter(|&c| !Self::near_corner(&corners, c)).collect();

        for _ in 0..self.params.rock_count {
            let rock_cell = (0..self.retries).find_map(|_| {
                let rock_candidate = candidates.choose(rng)?;

                Some(rock_candidate)
            });

            let Some(&rock_selected) = rock_cell else {
                return Err(GenError::CantPlace { item: GenErrItem::Rock });
            };

            if let Err(error) = map.update_cell(rock_selected, Terrain::Rock) {
                println!("{error:?}");
                return Err(GenError::CantPlace { item: GenErrItem::Rock });
            }

            candidates.retain(|&c| c != rock_selected);
        }

        Ok(())
    }

    /// Whether every water cell is reachable from every other one through water.
    /// `true` for a map with no water.
    pub fn water_connected(&self) -> bool {
        let map = &self.map;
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
                if map.is_water(next) && visited.insert(next) {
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
    pub fn treasure_place(&mut self) -> Result<Cell, GenError> {
        let candidates = self.treasure_candidates();

        let Some(&treasure_selected) = candidates.choose(&mut self.rng) else {
            return Err(GenError::CantPlace {
                item: GenErrItem::Treasure,
            });
        };

        Ok(treasure_selected)
    }

    /// Water cells that can hold the treasure: not a rock, not a corner or next to one,
    /// and with no land around them
    pub fn treasure_candidates(&self) -> Vec<Cell> {
        let corners = self.map.corners();
        let map = &self.map;

        map.water_cells()
            .filter(|&c| {
                // Not a corner not adjacent to one
                // Nor a rock
                if Self::near_corner(&corners, c) || map.terrain(c).is_some_and(|t| t == Terrain::Rock) {
                    false
                } else {
                    c.ring(1)
                        .filter(|&c_neib| map.contains(c_neib))
                        .all(|c_neib| !map.is_land(c_neib))
                }
            })
            .collect()
    }

    /// Generates one true [`Clue`] per island (`params.island_count`).
    ///
    /// Every clue holds for `treasure` and rules out at least `1 / islands`
    /// of the treasure candidates.
    ///
    /// # Errors
    ///
    /// [`GenError::Unsolvable`] if 100 picks in a row fail to give a useful clue
    pub fn clues_generate(&mut self, treasure: Cell) -> Result<Vec<Clue>, GenError> {
        let radius = self.map.radius().cast_signed();
        let islands = self.params.island_count;
        let num_islands = usize::from(islands);

        let mut clues: Vec<Clue> = vec![];

        let elim_thrshold = 1. / f64::from(islands);
        let treasure_candidates = self.treasure_candidates();

        let mut retries: u8 = 0;

        while clues.len() < num_islands && retries < 100 {
            let clue = self.clue_single_gen(treasure, radius);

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

    /// Checks that all `clues` together leave `treasure` as the only treasure candidate
    ///
    /// # Errors
    ///
    /// [`GenError::Unsolvable`] if `clues` is empty or does not narrow the candidates down to `treasure`
    pub fn solvable(&self, clues: &[Clue], treasure: Cell) -> Result<(), GenError> {
        if clues.is_empty() {
            return Err(GenError::Unsolvable);
        }

        let mut candidates = self.treasure_candidates();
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
    /// If there is at least one island and one clue, while `island_create` is unimplemented
    pub fn clues_assign(
        &mut self,
        island_ids: &BTreeMap<IslandId, Vec<Cell>>,
        clues: &[Clue],
    ) -> BTreeMap<IslandId, IslandInfo> {
        island_ids
            .iter()
            .zip(clues)
            .map(|((id, footprint), &clue)| {
                let island = self.island_create(clue);

                (*id, IslandInfo::new(footprint, island))
            })
            .collect()
    }

    /// One afloat ship per map corner, with `params.hull_strength` points, ids `0` to `5` in corner order
    #[allow(clippy::cast_possible_truncation)]
    pub fn ships_place(&self) -> BTreeMap<ShipId, ShipInfo> {
        let mut ships = BTreeMap::new();

        for (i, corner) in self.map.corners().into_iter().enumerate() {
            ships.insert(ShipId(i as u8), ShipInfo::new(self.params.hull_strength, corner));
        }

        ships
    }

    /// List of corners and adjacent cells
    fn near_corner(corners: &[Cell; 6], cell: Cell) -> bool {
        corners.iter().any(|&corner| corner.distance(cell) <= 1)
    }

    /// Generates a random [`Clue`] that holds for `treasure`
    fn clue_single_gen(&mut self, treasure: Cell, radius: i32) -> Clue {
        let clue_type: u8 = self.rng.random_range(0..=3);
        let corners = self.map.corners();

        // Clue::Within
        if clue_type == 0 {
            let centre = self.cell_random(treasure, radius);
            let Some(max_dist) = corners.iter().map(|&c| centre.distance(c)).max() else {
                return self.clue_single_gen(treasure, radius);
            };

            let min_dist = centre.distance(treasure);

            Clue::Within {
                centre,
                radius: self.rng.random_range(min_dist..=max_dist),
            }

        // Clue::Beyond
        } else if clue_type == 1 {
            let centre = self.cell_random(treasure, radius);
            let max_dist = centre.distance(treasure).saturating_sub(1);

            Clue::Beyond {
                centre,
                radius: self.rng.random_range(0..=max_dist),
            }
        // Clue::HalfPlane
        } else if clue_type == 2 {
            let rng_axis: u8 = self.rng.random_range(0..=2);
            let rng_bound: u8 = self.rng.random_range(0..=1);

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

                    let k = self.rng.random_range(min_val..=max_val);

                    Bound::AtLeast(k)
                } else {
                    let min_val = treasure_prop;
                    let max_val = radius;

                    let k = self.rng.random_range(min_val..=max_val);

                    Bound::AtMost(k)
                },
            }

        // Clue::Nearer
        } else {
            let cell_1 = self.cell_random(treasure, radius);
            let cell_2 = self.cell_random(treasure, radius);

            if cell_1.q == cell_2.q && cell_1.r == cell_2.r {
                return self.clue_single_gen(treasure, radius);
            }

            let c1_dist = treasure.distance(cell_1);
            let c2_dist = treasure.distance(cell_2);

            match c1_dist.cmp(&c2_dist) {
                Ordering::Less => Clue::Nearer { a: cell_1, b: cell_2 },
                Ordering::Greater => Clue::Nearer { a: cell_2, b: cell_1 },
                Ordering::Equal => self.clue_single_gen(treasure, radius),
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
    fn cell_random(&mut self, treasure: Cell, radius: i32) -> Cell {
        let q_rand = self.rng.random_range(-radius..=radius);
        let r_rand = self.rng.random_range(-radius..=radius);

        if treasure.q == q_rand && treasure.r == r_rand {
            self.cell_random(treasure, radius)
        } else {
            Cell { q: q_rand, r: r_rand }
        }
    }

    /// Creates an [`Island`]
    ///
    /// # Panics
    ///
    /// Always: not implemented yet
    fn island_create(&mut self, clue: Clue) -> Box<dyn Island> {
        use island::{ShipyardIsland, WhisperAtoll};

        let n_islands: u8 = 2;
        let islands = self.rng.random_range(0..n_islands);
        let seed: Seed = self.rng.random();

        match islands {
            1 => Box::new(ShipyardIsland::new(IslandInit {
                clue,
                seed,
                params: self.params,
            })),
            _ => Box::new(WhisperAtoll::new(IslandInit {
                clue,
                seed,
                params: self.params,
            })),
        }
    }
}
