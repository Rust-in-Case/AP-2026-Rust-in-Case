#[cfg(test)]
use crate::RicChart;
use contractors::conformance::{
    /* advance_round, apply, */ generate, is_sunken, /* learn, */ map, /* outcome, */ params,
    /* round, */ spectator_view, /* validate, */ view_for, weather_seed,
};

/*
#[test]
fn test_all() {
    all::<RicChart>();
}
*/

#[test]
fn test_generate() {
    generate::<RicChart>();
}

#[test]
fn test_params() {
    params::<RicChart>();
}

#[test]
fn test_map() {
    map::<RicChart>();
}

#[test]
fn test_weather_seed() {
    weather_seed::<RicChart>();
}

#[test]
fn test_is_sunken() {
    is_sunken::<RicChart>();
}

#[test]
fn test_spectator_view() {
    spectator_view::<RicChart>();
}

#[test]
fn test_view_for() {
    view_for::<RicChart>();
}

/* #[test]
fn test_validate() {
    validate::<RicChart>();
}

#[test]
fn test_apply() {
    apply::<RicChart>();
}

#[test]
fn test_round() {
    round::<RicChart>();
}

#[test]
fn test_outcome() {
    outcome::<RicChart>();
}

#[test]
fn test_advance_round() {
    advance_round::<RicChart>();
}

#[test]

fn test_learn() {
    learn::<RicChart>();
} */
