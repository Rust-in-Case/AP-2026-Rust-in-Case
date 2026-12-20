//! Modules for the [`Map`] used by [`RicMap`]
mod errors;
mod map;
mod map_trait;
mod mutable;

pub use errors::RicMapErr;
pub use map_trait::RicMap;
pub use mutable::MapUpdatableCells;
