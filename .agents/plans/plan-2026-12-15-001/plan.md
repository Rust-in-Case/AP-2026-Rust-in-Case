# Plan: update Chart docs (skip RicApply)

Scope: doc comments only in `crates/chart/src/ric_chart/` except `apply.rs`. No logic changes.

1. Fix wrong docs (copy-paste in `island_place`, wrong error lists in `RicValidate`, broken intra-doc links like `GenErrorItem`, `Clues`, `RicMap::InvalidRadius`).
2. Add missing docs on items that lack them (`ValidatedAction`, `line`, `RicIslands`, `RicViews`, `IslandInfo`, `ShipInfo` getters).
3. Add `# Panics` where code can panic (`todo!()` in `island_create`/`advance_round`, `unwrap` in `KeyedSource::get`).
4. Validate: `cargo fmt --all --check`, `cargo doc -p chart --document-private-items` has no new warnings, `cargo build`.
