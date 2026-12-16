use crate::RicMap;
use crate::contractors::{Cell, Clue, GenErrItem, GenError, IslandId, Map, Params, Seed, ShipId, Terrain};
use crate::ric_chart::{ChartGenerator, ShipInfo};
use std::collections::{BTreeMap, BTreeSet};

const RETRIES: u8 = 3;
const SEEDS: std::ops::Range<Seed> = 0..32;

/// Corners and their neighbours: no item may be placed there
fn excluded(map: &RicMap) -> BTreeSet<Cell> {
    map.corners()
        .into_iter()
        .flat_map(|c| std::iter::once(c).chain(c.ring(1)))
        .collect()
}

fn land_cells(map: &RicMap) -> impl Iterator<Item = Cell> + '_ {
    Cell { q: 0, r: 0 }.disc(map.radius()).filter(|c| map.is_land(*c))
}

/// Islands, cliffs and rocks placed, or `None` if any step failed for this seed
fn placed(seed: Seed, params: Params) -> Option<(ChartGenerator, BTreeMap<IslandId, Vec<Cell>>)> {
    let mut generator = ChartGenerator::new(seed, params, RETRIES);
    let islands = generator.island_place().ok()?;
    generator.cliff_place().ok()?;
    generator.rock_place().ok()?;
    Some((generator, islands))
}

/// Every seed that places everything, asserting there is at least one
fn placed_all(params: Params) -> Vec<(ChartGenerator, BTreeMap<IslandId, Vec<Cell>>)> {
    let all: Vec<_> = SEEDS.filter_map(|seed| placed(seed, params)).collect();
    assert!(!all.is_empty(), "no seed in {SEEDS:?} could place every item");
    all
}

#[test]
fn new_builds_clear_map_of_params_radius() {
    let params = Params::default();
    let (map, _) = ChartGenerator::new(0, params, RETRIES).done();

    assert_eq!(map, RicMap::new(params.archipelago_radius).unwrap());
}

#[test]
fn new_with_invalid_radius_gives_empty_map() {
    let params = {
        let mut p = Params::default();
        p.archipelago_radius = u32::MAX;
        p
    };
    let (map, _) = ChartGenerator::new(0, params, RETRIES).done();

    assert_eq!(map, RicMap::empty());
}

#[test]
fn same_seed_same_chart() {
    for seed in SEEDS {
        let a = placed(seed, Params::default()).map(|(g, i)| (g.done(), i));
        let b = placed(seed, Params::default()).map(|(g, i)| (g.done(), i));
        assert_eq!(a, b, "seed {seed}");
    }
}

#[test]
fn done_weather_seed_depends_on_seed() {
    let weather = |seed| ChartGenerator::new(seed, Params::default(), RETRIES).done().1;

    assert_eq!(weather(1), weather(1));
    assert_ne!(weather(1), weather(2));
}

#[test]
fn island_place_respects_rules() {
    let params = Params::default();

    for (generator, islands) in placed_all(params) {
        let (map, _) = generator.done();
        let excluded = excluded(&map);

        assert_eq!(islands.len(), usize::from(params.island_count));

        for (id, footprint) in &islands {
            assert!((1..=2).contains(&footprint.len()), "footprint {footprint:?}");
            if let [a, b] = footprint[..] {
                assert_eq!(a.distance(b), 1, "footprint not contiguous");
            }

            for cell in footprint {
                assert_eq!(map.terrain(*cell), Some(Terrain::Island(*id)));
                assert!(!excluded.contains(cell), "island on corner zone {cell:?}");
                // Only its own footprint may touch it
                assert!(cell.ring(1).all(|n| !map.is_land(n) || footprint.contains(&n)));
            }
        }

        let total: usize = islands.values().map(Vec::len).sum();
        assert_eq!(
            land_cells(&map)
                .filter(|c| matches!(map.terrain(*c), Some(Terrain::Island(_))))
                .count(),
            total
        );
    }
}

#[test]
fn island_place_fails_without_room() {
    // Radius 2: only the centre is outside the corner zone, so a second island cannot fit
    let params = {
        let mut p = Params::default();
        p.archipelago_radius = 2;
        p.island_count = 2;
        p
    };

    for seed in SEEDS {
        assert_eq!(
            ChartGenerator::new(seed, params, RETRIES).island_place(),
            Err(GenError::CantPlace {
                item: GenErrItem::Island
            })
        );
    }
}

#[test]
fn cliff_place_respects_rules() {
    let params = Params::default();

    for (generator, _) in placed_all(params) {
        let (map, _) = generator.done();
        let excluded = excluded(&map);
        let cliffs: Vec<Cell> = land_cells(&map)
            .filter(|c| map.terrain(*c) == Some(Terrain::Cliff))
            .collect();

        assert_eq!(cliffs.len(), usize::from(params.cliff_count));
        for cliff in cliffs {
            assert!(!excluded.contains(&cliff));
            assert!(cliff.ring(1).all(|n| !map.is_land(n)), "land next to cliff {cliff:?}");
        }
    }
}

#[test]
fn rock_place_respects_rules() {
    let params = Params::default();

    for (generator, _) in placed_all(params) {
        let (map, _) = generator.done();
        let excluded = excluded(&map);

        let rocks: Vec<Cell> = map
            .water_cells()
            .filter(|c| map.terrain(*c) == Some(Terrain::Rock))
            .collect();

        assert_eq!(rocks.len(), usize::from(params.rock_count));
        assert!(rocks.iter().all(|c| !excluded.contains(c)));
    }
}

#[test]
fn zero_retries_cannot_place_cliffs_or_rocks() {
    let mut generator = ChartGenerator::new(0, Params::default(), 0);

    assert_eq!(
        generator.cliff_place(),
        Err(GenError::CantPlace {
            item: GenErrItem::Cliff
        })
    );
    assert_eq!(
        generator.rock_place(),
        Err(GenError::CantPlace { item: GenErrItem::Rock })
    );
}

#[test]
fn zero_counts_place_nothing() {
    let params = {
        let mut p = Params::default();
        p.island_count = 0;
        p.cliff_count = 0;
        p.rock_count = 0;
        p
    };
    let (generator, islands) = placed(0, params).unwrap();
    let (map, _) = generator.done();

    assert!(islands.is_empty());
    assert_eq!(map, RicMap::new(params.archipelago_radius).unwrap());
}

#[test]
fn water_connected_on_open_and_empty_maps() {
    assert!(ChartGenerator::new(0, Params::default(), RETRIES).water_connected());

    let empty = {
        let mut p = Params::default();
        p.archipelago_radius = u32::MAX;
        p
    };
    assert!(ChartGenerator::new(0, empty, RETRIES).water_connected());
}

#[test]
fn treasure_candidates_respect_rules() {
    for (generator, _) in placed_all(Params::default()) {
        let candidates = generator.treasure_candidates();
        let (map, _) = generator.done();
        let excluded = excluded(&map);

        assert!(!candidates.is_empty());
        for c in candidates {
            assert_eq!(map.terrain(c), Some(Terrain::Clear), "{c:?}");
            assert!(!excluded.contains(&c));
            assert!(c.ring(1).all(|n| !map.is_land(n)));
        }
    }
}

#[test]
fn treasure_candidates_on_open_map_skip_only_corner_zone() {
    let generator = ChartGenerator::new(0, Params::default(), RETRIES);
    let candidates: BTreeSet<Cell> = generator.treasure_candidates().into_iter().collect();
    let (map, _) = generator.done();
    let excluded = excluded(&map);

    let expected: BTreeSet<Cell> = map.water_cells().filter(|c| !excluded.contains(c)).collect();
    assert_eq!(candidates, expected);
}

#[test]
fn treasure_place_picks_a_candidate() {
    for (mut generator, _) in placed_all(Params::default()) {
        let treasure = generator.treasure_place().unwrap();
        assert!(generator.treasure_candidates().contains(&treasure));
    }
}

#[test]
fn treasure_place_fails_without_candidates() {
    // Radius 1: every cell is a corner or next to one
    let params = {
        let mut p = Params::default();
        p.archipelago_radius = 1;
        p
    };

    assert_eq!(
        ChartGenerator::new(0, params, RETRIES).treasure_place(),
        Err(GenError::CantPlace {
            item: GenErrItem::Treasure
        })
    );
}

#[test]
fn clues_generate_gives_true_clues() {
    let params = Params::default();
    let mut generated = 0;

    for (mut generator, _) in placed_all(params) {
        let treasure = generator.treasure_place().unwrap();
        let Ok(clues) = generator.clues_generate(treasure) else {
            continue;
        };

        generated += 1;
        assert_eq!(clues.len(), usize::from(params.island_count));
        assert!(clues.iter().all(|c| c.holds(treasure)), "{clues:?}");
    }

    assert!(generated > 0, "no seed generated clues");
}

#[test]
fn solvable_needs_clues_pinning_the_treasure() {
    let generator = ChartGenerator::new(0, Params::default(), RETRIES);
    let candidates = generator.treasure_candidates();
    let (treasure, other) = (candidates[0], candidates[1]);
    let pin = Clue::Within {
        centre: treasure,
        radius: 0,
    };

    assert_eq!(generator.solvable(&[], treasure), Err(GenError::Unsolvable));
    assert_eq!(generator.solvable(&[pin], treasure), Ok(()));
    assert_eq!(generator.solvable(&[pin], other), Err(GenError::Unsolvable));
    // True for every candidate: does not narrow anything down
    let loose = Clue::Within {
        centre: treasure,
        radius: 100,
    };
    assert_eq!(generator.solvable(&[loose], treasure), Err(GenError::Unsolvable));
}

#[test]
fn clues_assign_without_clues_is_empty() {
    let (mut generator, islands) = placed_all(Params::default()).remove(0);

    assert!(generator.clues_assign(&islands, &[]).is_empty());
}

#[test]
fn ships_place_one_per_corner() {
    let params = Params::default();
    let generator = ChartGenerator::new(0, params, RETRIES);
    let ships = generator.ships_place();
    let (map, _) = generator.done();

    let expected: BTreeMap<ShipId, ShipInfo> = (0u8..)
        .zip(map.corners())
        .map(|(i, corner)| (ShipId(i), ShipInfo::new(params.hull_strength, corner)))
        .collect();
    assert_eq!(ships, expected);
}
