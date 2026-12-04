use super::{RicChart, ShipInfo};
use contractors::conformance::chart::{Chart, Rejection};
use contractors::geometry::{Cell, Direction, Map};
use contractors::shared::{IslandId, ShipId};
use contractors::wind::wind_at;

/// Action-specific validation methods for a [`Chart`].
///
/// Implementations guarantee that each method inspects chart state without mutating it
/// and returns `Ok(Self::ValidatedAction)` only when the action is legal, or a
/// descriptive [`Rejection`] otherwise.
pub trait RicValidate: Chart {
    /// [`Action::Move`] validation.
    ///
    /// Guarantees the destination cell is within the archipelago, is not land,
    /// the ship exists and is alive, the move is not directly against the wind,
    /// and the destination cell is unoccupied.
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutsideArchipelago`] if `to` is outside the map.
    /// - [`Rejection::CellIsLand`] if `to` is land.
    /// - [`Rejection::NoSuchShip`] if `ship` does not exist or is sunk.
    /// - [`Rejection::AgainstTheWind`] if moving directly against the wind.
    /// - [`Rejection::CellOccupied`] if `to` is occupied by `ship` or another ship.
    fn validate_move(&self, ship: ShipId, to: Cell) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::Moor`] validation.
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutOfRange`] if mooring is not currently permitted/in range.
    fn validate_moor(&self, ship: ShipId, island: IslandId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::Declare`] validation.
    ///
    /// Guarantees `ship` exists, is alive, and is positioned on the treasure cell.
    ///
    /// # Errors
    ///
    /// - [`Rejection::NoSuchShip`] if `ship` does not exist or is sunk.
    /// - [`Rejection::OutsideArchipelago`] if `ship` is not on the treasure cell.
    fn validate_declare(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::ProposeAlliance`] validation.
    ///
    /// Guarantees both `from` and `to` exist, are alive, and are not already allied.
    ///
    /// # Errors
    ///
    /// - [`Rejection::NoSuchShip`] if either `from` or `to` does not exist or is sunk.
    /// - [`Rejection::AlreadyAllied`] if `from` and `to` are already allied.
    fn validate_propose(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// Resolves the movement [`Direction`] toward `to` from `info`, or rejects the move
    /// if `to` is already occupied by `ship`.
    ///
    /// # Errors
    ///
    /// Returns [`Rejection::CellOccupied`] with `by: ship` when `info.direction(to)`
    /// yields `None` (no valid/open direction to `to`, treated here as cell occupancy).
    fn resolve_direction(info: &ShipInfo, to: Cell, ship: ShipId) -> Result<Direction, Rejection> {
        if let Some(dir) = info.direction(to) {
            Ok(dir)
        } else {
            Err(Rejection::CellOccupied { by: ship })
        }
    }
}

impl RicValidate for RicChart {
    fn validate_move(&self, ship: ShipId, to: Cell) -> Result<Self::ValidatedAction, Rejection> {
        // Wants to move outside the archipelago
        if !self.map().contains(to) {
            Err(Rejection::OutsideArchipelago)
        // Ship want to start walking
        } else if self.map().is_land(to) {
            Err(Rejection::CellIsLand)
        // Check if this ship exists
        } else if let Some(info) = self.ships.get(&ship) {
            // Ship is dead
            if !info.ship_alive() {
                return Err(Rejection::NoSuchShip);
            }

            let move_dir = Self::resolve_direction(info, to, ship)?;
            let wind_dir = wind_at(self.weather_seed(), self.round());

            // Ship wants to move against the wind
            if wind_dir.relative_angle(move_dir) == 3 {
                return Err(Rejection::AgainstTheWind);
            }

            // Cell is occupied by another ship
            for (ship_id, info) in &self.ships {
                if ship == *ship_id {
                    continue;
                }

                Self::resolve_direction(info, to, *ship_id)?;
            }

            Ok(Self::ValidatedAction::Ok)
        } else {
            Err(Rejection::NoSuchShip)
        }
    }

    fn validate_moor(&self, _ship: ShipId, _island: IslandId) -> Result<Self::ValidatedAction, Rejection> {
        Err(Rejection::OutOfRange)
    }

    fn validate_declare(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        if let Some(info) = self.ships.get(&ship) {
            // Ship is dead
            if !info.ship_alive() {
                return Err(Rejection::NoSuchShip);
            }

            if info.direction(self.treasure).is_none() {
                Ok(Self::ValidatedAction::Ok)
            } else {
                Err(Rejection::OutsideArchipelago)
            }
        } else {
            Err(Rejection::NoSuchShip)
        }
    }

    fn validate_propose(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        if let Some(from_info) = self.ships.get(&from) {
            if !from_info.ship_alive() {
                return Err(Rejection::NoSuchShip);
            }

            if let Some(to_info) = self.ships.get(&to) {
                if !to_info.ship_alive() {
                    return Err(Rejection::NoSuchShip);
                }

                if self.alliances.contains(&(from, to)) || self.alliances.contains(&(to, from)) {
                    Err(Rejection::AlreadyAllied)
                } else {
                    Ok(Self::ValidatedAction::Ok)
                }
            } else {
                Err(Rejection::NoSuchShip)
            }
        } else {
            Err(Rejection::NoSuchShip)
        }
    }
}
