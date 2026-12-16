# Plan: tests for `ric_map` and `chart_generator`

Scope: `crates/chart/src/tests/`, plus visibility tweaks so tests can reach the types. No commit.

1. Enable `mod tests;` (behind `#[cfg(test)]`) in `lib.rs`; keep the conformance `mod chart;` disabled in `tests/mod.rs`
   (it calls `island_create`, still `todo!()`).
2. `ric_chart/mod.rs`: `pub(crate) use` for `ChartGenerator` and `ShipInfo`.
3. `tests/ric_map.rs`: `new` (cell count `3r²+3r+1`, all clear, radius 0, invalid radius), `empty`,
   `Map` trait methods (contains, terrain, is_land/is_water, corners, water/clear cells), `update_cell` in/out of bounds.
4. `tests/chart_generator.rs`: on default `Params` and a fixed seed, check invariants:
   determinism, island/cliff/rock counts and placement rules, corner exclusion, treasure candidates,
   clues hold and `solvable`, `ships_place`, `water_connected`, error paths (`retries = 0`, too many islands, empty clues).
5. Validate: `cargo fmt --all`, `cargo test -p chart`, `cargo clippy -p chart --tests`.
