# Result: Chart docs updated

## Changes

Doc comments only, in `crates/chart/src/ric_chart/` (not `apply.rs`, as asked). No logic changed.

- `chart.rs`: fixed `island_place` (was copy-pasted from `cliff_place`), fixed broken links (`GenErrorItem`, `Clues`, `RicMap::InvalidRadius`), rewrote every helper doc to state what it guarantees, added `# Panics` to `island_create`, `clues_assign`, `rank`.
- `chart_trait.rs`: documented `RicChart` and its fields, added `# Panics` to `generate` and `advance_round` (`todo!()`).
- `validate.rs`: error lists now match the code (removed `NoSuchShip`/`NotAdjacentToIsland`, which do not exist; added `NotANeighbour`, `TargetHasSunk`, `NoSuchProposal`, `NotAllied`), fixed `Action::*` links, documented `line` and `ValidatedAction`, added `# Panics` to `validate_bombard`.
- `views/*`, `island.rs`, `island_info.rs`, `ship_info.rs`: documented undocumented items, `# Panics` on both `KeyedSource::get` (`unwrap`).

## Validation

- `cargo fmt --all -- --check`: pass.
- `cargo clippy -p chart --all-targets`: 0 warnings.
- `cargo doc -p chart --document-private-items`: 19 -> 3 warnings; the 3 left are in `ric_map`, out of scope.

## Bugs found while documenting (not fixed, docs only)

- `validate_bombard`: `curr - prev` on `u32` overflows (panics in debug) whenever distances along the line decrease, which is the normal case.
- `outcome` returns `Some(AllSunk)` while the game is still running; it never returns `None`.

## Questions and answers

None.
