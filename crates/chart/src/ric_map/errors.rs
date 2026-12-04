use thiserror::Error;

/// Error types for [`RicMap`]
#[derive(Error, Debug, PartialEq, Eq)]
pub enum RicMapErr {
    /// The radius exceeds `i32::MAX / 2`, or the expected cell count
    /// cannot be computed using `u32` arithmetic.
    #[error("invalid map radius")]
    InvalidRadius,
    /// Cells outside the map boundaries
    #[error("cell outside map boundaries")]
    CellsOutside,
}
