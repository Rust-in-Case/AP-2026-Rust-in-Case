# Result

## Changes (not committed, as asked)

- `crates/chart/src/lib.rs`: `mod tests;` enabled behind `#[cfg(test)]`.
- `crates/chart/src/tests/mod.rs`: `mod chart;` (conformance suite) disabled here instead, since `island_create` is still `todo!()`;
  added `mod chart_generator;` and `mod ric_map;`.
- `crates/chart/src/ric_chart/mod.rs`: `ChartGenerator` and `ShipInfo` re-exported as `pub(crate)` so the tests can reach them.
- `crates/chart/src/tests/ric_map.rs` (9 tests): `new` (hexagon size `3r²+3r+1`, all clear, radius bound), `empty`,
  `contains`/`terrain`/`is_land`/`is_water` outside the map, `corners`, `update_cell` inside/outside, `water_cells`/`clear_cells`.
- `crates/chart/src/tests/chart_generator.rs` (19 tests): `new` (map, invalid radius), determinism per seed, `done` weather seed,
  island/cliff/rock placement rules and counts, failure paths (no room, `retries = 0`, no treasure candidates),
  zero counts, `water_connected`, `treasure_candidates`, `treasure_place`, `clues_generate`, `solvable`,
  `clues_assign` with no clues, `ships_place`.
  Placement tests run seeds `0..32`, check invariants on every seed that succeeds and assert at least one does.

## Validation

- `cargo test -p chart`: 28 passed.
- `cargo clippy -p chart --tests`: no warnings.
- `cargo fmt --all --check`: passes.

## Not covered

- `water_connected` returning `false`: the generator's map is private, so a disconnected map cannot be built from tests.
- `clues_assign` with clues: panics, `island_create` is `todo!()`.

## Noticed in passing

- `RicMap::new` discards the `CellsOutside` check (`let _ = ...`), so that error is never returned.

## Questions and answers

None.
