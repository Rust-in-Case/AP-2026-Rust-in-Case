use contractors::conformance::chart::{Chart, GenErrItem, GenError};
use contractors::shared::Params;
use rand::RngExt;

/// Should implement all the [`Chart::generate()`] functions
///
/// # Panics
///
/// Panics if it doesn't implement some errors or a generation is not working
pub fn generate<C: Chart>() {
    generr_vision::<C>();
    generr_placing_island::<C>();
    generr_placing_cliffs::<C>();
    generr_placing_rocks::<C>();
    generr_water_connected::<C>();
    generr_placing_treasure::<C>();
    generr_solvable::<C>();
}

/// Checks if step 2 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_vision<C: Chart>() {
    struct TestCase {
        a_radius: u32,
        v_radius: u32,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 0,
            v_radius: 1,
            errors: true,
        },
        TestCase {
            a_radius: 1,
            v_radius: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            v_radius: 1,
            errors: false,
        },
    ];

    for case in cases {
        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.v_radius);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(gen_chart.err().unwrap(), GenError::VisionRangeTooHigh);
        } else if gen_chart.is_err() {
            assert_ne!(gen_chart.err().unwrap(), GenError::VisionRangeTooHigh);
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 3 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_island<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 1,
            errors: false,
        },
        TestCase {
            a_radius: 2,
            n_islands: 2,
            errors: true,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Island
                }
            );
        } else if gen_chart.is_err() {
            assert_ne!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Island
                }
            );
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 4 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_cliffs<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        n_cliffs: u16,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 0,
            n_cliffs: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 1,
            errors: false,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 2,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 1,
            n_cliffs: 1,
            errors: true,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands)
            .with_cliff_count(case.n_cliffs);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Cliff
                }
            );
        } else if gen_chart.is_err() {
            assert_ne!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Cliff
                }
            );
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 5 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_rocks<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        n_cliffs: u16,
        n_rocks: u16,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 1,
            errors: false,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 1,
            n_rocks: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 1,
            n_cliffs: 0,
            n_rocks: 7,
            errors: true,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands)
            .with_cliff_count(case.n_cliffs)
            .with_rock_count(case.n_rocks);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(gen_chart.err().unwrap(), GenError::CantPlace { item: GenErrItem::Rock });
        } else if gen_chart.is_err() {
            assert_ne!(gen_chart.err().unwrap(), GenError::CantPlace { item: GenErrItem::Rock });
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if water is connected (step 6)
///
/// # Panics
///
/// Ideally [`GenError::WaterNotConnected`] should never be true
pub fn generr_water_connected<C: Chart>() {
    let mut rng = rand::rng();

    for _ in 0..100 {
        let seed: u64 = rng.random();
        let params = Params::default();

        let gen_chart = C::generate(seed, &params);

        if gen_chart.is_err() {
            assert_ne!(gen_chart.err().unwrap(), GenError::WaterNotConnected);
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 5 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_treasure<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        n_cliffs: u16,
        n_rocks: u16,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 0,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 0,
            errors: false,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands)
            .with_cliff_count(case.n_cliffs)
            .with_rock_count(case.n_rocks);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Treasure
                }
            );
        } else if gen_chart.is_err() {
            assert_ne!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Treasure
                }
            );
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 9 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_solvable<C: Chart>() {
    let mut rng = rand::rng();

    let seed: u64 = rng.random();
    let params = Params::default()
        .with_archipelago_radius(10)
        .with_vision_range(1)
        .with_island_count(0)
        .with_cliff_count(0)
        .with_rock_count(0);

    let gen_chart = C::generate(seed, &params);

    assert!(gen_chart.is_err());
    assert_eq!(gen_chart.err().unwrap(), GenError::Unsolvable);
}
