# Result: `RicGenerate` trait → `ChartGenerator` struct

Not committed (user asked: DO NOT COMMIT).

## Changes

- `crates/chart/src/ric_chart/generate/generate_trait.rs` → renamed to `generator.rs`.
  - `RicGenerate` trait and its `impl for RicChart` removed.
  - New `pub struct ChartGenerator { rng: ChaCha8Rng, map: RicMap, params: Params }`.
  - `new(seed, params)`: seeds the rng and builds the map (prints the error and uses an empty map on failure, as before).
  - `finish(self) -> (RicMap, u64)`: gives back the map and the next world seed (`rng.next_u64()`, same as before).
  - Public methods now take only what is not already in the struct:
    `island_place()`, `cliff_place()`, `rock_place()`, `water_connected()`, `treasure_place()`,
    `treasure_candidates()`, `clues_generate(treasure)`, `solvable(clues, treasure)`,
    `clues_assign(island_fp, clues)`, `ships_place()`.
  - `retries` argument replaced by `const RETRIES: u8 = 3`; `corners` taken from the map; counts and hull from `params`.
  - Private helpers (`cells_excluded`, `clue_single_gen`, `clue_eliminates`, `cell_random`, `island_create`) moved from `impl RicChart` to `impl ChartGenerator`; rng helpers use `self.rng`.
  - `empty_map`, `map_generate` folded into `new`.
- `chart_trait.rs`: `Chart::generate` builds a `ChartGenerator` after the radius check and calls the methods; unused `rand`/`rand_chacha` imports removed.
- `generate/mod.rs`, `ric_chart/mod.rs`: export `ChartGenerator` instead of `RicGenerate`.
- `lib.rs`: removed now-unused `RicMapErr` import.

The order of rng calls is unchanged, so the same seed gives the same chart as before.

## Validation

- `cargo fmt --all`: ok
- `cargo build -p chart`: ok, no warnings
- `cargo clippy -p chart`: no warnings (5 before, all from unused items)
- `cargo test -p chart`: 0 tests (the test module is commented out in `lib.rs`)

## Questions and answers

- Q: Is there a way to have better `RicGenerate` methods with fewer arguments and easier rng passing?
  A: Proposed either trimming derivable arguments, or a struct holding rng, map and params.
- Q (user): implement `pub struct ChartGenerator { rng: ChaCha8Rng, map: RicMap, params: Params }` and update the needed methods.
  A: Implemented as above.

## Follow-up: `retries` as a field

- Q (user): "retires should be a parameter of ChartGenerator"
  A: `const RETRIES` removed. `ChartGenerator` now has a `retries: u8` field, set through `new(seed, params, retries)`, and used by `cliff_place` and `rock_place`. `Chart::generate` passes `3`, the old value. The rock doc again says the call errors when `retries` is `0`.
- Validation: `cargo fmt --all` ok, `cargo clippy -p chart` no warnings.
