//! Getting the Ship from one cell to another under the wind.
//!
//! - Lists the legal moves from a cell: a neighbour, inside the sea, water,
//!   not straight into the wind, not occupied (Main 5.4).
//! - Plans routes with a time-dependent A*: the wind changes every round but
//!   is known in advance through `wind_at`, so waiting can beat tacking.
//! - Weighs rocks as a cost in hull, not a ban: entering one is legal but
//!   takes half the full hull (Main 2.2).
//!
//! Pure functions of the map, the wind and the known positions: no channels,
//! no clock. All hex arithmetic comes from the shared geometry library.
