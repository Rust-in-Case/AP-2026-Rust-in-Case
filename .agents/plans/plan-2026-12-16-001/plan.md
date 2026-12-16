# Plan: replace `RicGenerate` trait with `ChartGenerator` struct

Scope: `crates/chart/src/ric_chart/generate/` and `Chart::generate` in `chart_trait.rs`. No behaviour change, no commit.

1. Rename `generate/generate_trait.rs` to `generate/generator.rs`; replace the trait and its `impl` with `pub struct ChartGenerator { rng, map, params }`.
2. Methods take `&self` / `&mut self` instead of `rng`, `map`, counts and `params`:
   - `new(seed, params)` seeds the rng and builds the map (falls back to an empty map on error, as before).
   - `island_place`, `cliff_place`, `rock_place`, `treasure_place`, `clues_generate(treasure)`, `clues_assign(fp, clues)`.
   - `water_connected`, `treasure_candidates`, `solvable(clues, treasure)`, `ships_place`, `island_filter`.
   - `finish(self) -> (RicMap, u64)` hands back the map and the next world seed.
   - `retries` becomes `const RETRIES: u8 = 3`; `corners` comes from the map; counts from `params`.
3. Move private helpers (`cells_excluded`, `clue_single_gen`, `clue_eliminates`, `cell_random`, `island_create`) from `impl RicChart` to `impl ChartGenerator`; the rng-using ones use `self.rng`.
4. Update `Chart::generate` and module exports.
5. Validate: `cargo fmt --all`, `cargo build`, `cargo clippy -p chart`, `cargo test -p chart`.

## Follow-up: `retries` as a field

6. Replace `const RETRIES` with a `retries: u8` field set by `ChartGenerator::new(seed, params, retries)`; `Chart::generate` passes `3`.
