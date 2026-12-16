use super::{ValidatedAction, line};
use crate::contractors::{Cell, Chart, Direction, IslandId, Map, MoorResponse, Rejection, ShipId, wind_at};
use crate::ric_chart::{RicChart, RicIslands, ShipInfo};

/// Action-specific validation methods for a [`Chart`].
///
/// Implementations guarantee that each method inspects chart state without mutating it
/// and returns the matching [`ValidatedAction`] only when the action is legal, or a
/// descriptive [`Rejection`] otherwise.
///
/// Every method that takes a ship first checks it exists and is afloat, and rejects with
/// [`Rejection::OutsideArchipelago`] (unknown ship) or [`Rejection::TargetHasSunk`] (sunk ship).
pub trait RicValidate: Chart {
    /// [`Action::Move`](contractors::messages::messages::info_types::Action::Move) validation.
    ///
    /// Guarantees `to` is inside the archipelago, is water, is a neighbour of `ship`,
    /// is not directly against the current wind, and holds no ship.
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutsideArchipelago`] if `to` is outside the map or `ship` does not exist.
    /// - [`Rejection::CellIsLand`] if `to` is land.
    /// - [`Rejection::TargetHasSunk`] if `ship` is sunk.
    /// - [`Rejection::CellOccupied`] if `to` is the ship's own cell or holds another ship.
    /// - [`Rejection::NotANeighbour`] if `to` is more than one cell away.
    /// - [`Rejection::AgainstTheWind`] if moving directly against the wind.
    fn validate_move(&self, ship: ShipId, to: Cell) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::Moor`](contractors::messages::messages::info_types::Action::Moor) validation.
    ///
    /// Guarantees `ship` sits on a water cell next to `island` and the island accepts it.
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutOfRange`] if `island` does not exist or `ship` is not next to it.
    /// - [`Rejection::IslandRefused`] if the island refuses the ship or has no free berth.
    fn validate_moor(&self, ship: ShipId, island: IslandId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::Declare`](contractors::messages::messages::info_types::Action::Declare) validation.
    ///
    /// Guarantees `ship` exists, is alive, and is positioned on the treasure cell.
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutsideArchipelago`] if `ship` is not on the treasure cell.
    fn validate_declare(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::ProposeAlliance`](contractors::messages::messages::info_types::Action::ProposeAlliance) validation.
    ///
    /// Guarantees both `from` and `to` exist, are alive, and neither is in an alliance.
    ///
    /// # Errors
    ///
    /// - [`Rejection::AlreadyAllied`] if `from` or `to` is already allied, with its ally.
    fn validate_proposal(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::AcceptAlliance`](contractors::messages::messages::info_types::Action::AcceptAlliance) validation.
    ///
    /// `from` is the proposer, `to` the accepting ship. Guarantees both exist, are alive,
    /// neither is in an alliance, and `from` has a pending proposal to `to`.
    ///
    /// # Errors
    ///
    /// - [`Rejection::AlreadyAllied`] if `from` or `to` is already allied, with its ally.
    /// - [`Rejection::NoSuchProposal`] if `from` never proposed to `to`.
    fn validate_alliance(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::BreakAlliance`](contractors::messages::messages::info_types::Action::BreakAlliance) validation.
    ///
    /// Guarantees `ship` exists, is alive, and is in an alliance.
    ///
    /// # Errors
    ///
    /// - [`Rejection::NotAllied`] if `ship` has no ally.
    fn validate_break(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::AskClue`](contractors::messages::messages::info_types::Action::AskClue) validation.
    ///
    /// Guarantees `ship` exists, is alive, is moored at an existing island,
    /// and that island still has a clue to give it.
    ///
    /// # Errors
    ///
    /// - [`Rejection::NotMoored`] if `ship` is not moored, by the chart or by the island.
    /// - [`Rejection::OutsideArchipelago`] if the island it is moored at does not exist.
    /// - [`Rejection::IslandRefused`] if the island has nothing more to offer `ship`.
    fn validate_askclue(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::Bombard`](contractors::messages::messages::info_types::Action::Bombard) validation.
    ///
    /// Guarantees both ships exist and are alive, `to` is within `vision_range` of `from`,
    /// and the water cells on the [`line()`] between them pass the line-of-sight check.
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutOfRange`] if `to` is farther than `vision_range`.
    /// - [`Rejection::NotVisible`] if the line-of-sight check fails.
    fn validate_bombard(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection>;
}

impl RicValidate for RicChart {
    fn validate_move(&self, ship: ShipId, to: Cell) -> Result<Self::ValidatedAction, Rejection> {
        // Wants to move outside the archipelago
        if !self.map().contains(to) {
            return Err(Rejection::OutsideArchipelago);
        }

        // Ship want to start walking
        if self.map().is_land(to) {
            return Err(Rejection::CellIsLand);
        }

        // Check if this ship exists
        let info = self.ship_exists_alive(ship)?;
        let distance = info.position.distance(to);

        if distance == 0 {
            return Err(Rejection::CellOccupied);
        }

        if distance > 1 {
            return Err(Rejection::NotANeighbour);
        }

        let move_dir = Self::valid_direction(&info, to)?;
        let wind_dir = wind_at(self.weather_seed(), self.round());

        // Ship wants to move against the wind
        if wind_dir.relative_angle(move_dir) == 3 {
            return Err(Rejection::AgainstTheWind);
        }

        // Cell is occupied by another ship
        for (&ship_id, info) in &self.ships {
            if ship == ship_id {
                continue;
            }

            // Returns [`Rejection::CellOccupied`] if there is another ship there
            Self::valid_direction(info, to)?;
        }

        Ok(ValidatedAction::Move { ship, to })
    }

    fn validate_moor(&self, ship: ShipId, island: IslandId) -> Result<Self::ValidatedAction, Rejection> {
        let info = self.ship_exists_alive(ship)?;

        let Some(island_dyn) = self.island_get(island) else {
            return Err(Rejection::OutOfRange);
        };

        let mut water_cells = self.island_water_cells(island);

        if water_cells.any(|c| info.position == c) {
            match island_dyn.can_moor(ship) {
                MoorResponse::Accepted => Ok(ValidatedAction::Moor { ship, island }),
                // MoorResponse::Refused => Err(Rejection::IslandRefused),
                // MoorResponse::NoBerth => Err(Rejection::IslandRefused),
                _ => Err(Rejection::IslandRefused),
            }
        } else {
            Err(Rejection::OutOfRange)
        }
    }

    fn validate_declare(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        let info = self.ship_exists_alive(ship)?;

        if info.position == self.treasure {
            Ok(ValidatedAction::Declare { ship })
        } else {
            Err(Rejection::OutsideArchipelago)
        }
    }

    fn validate_proposal(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        self.ship_exists_alive(from)?;
        self.ship_exists_alive(to)?;

        self.check_alliance(from, to)?;

        Ok(ValidatedAction::ProposeAlliance { from, to })
    }

    fn validate_alliance(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        self.ship_exists_alive(from)?;
        self.ship_exists_alive(to)?;

        self.check_alliance(from, to)?;

        if self.proposals.contains(&(from, to)) {
            Ok(ValidatedAction::AcceptAlliance { from, to })
        } else {
            Err(Rejection::NoSuchProposal)
        }
    }

    fn validate_break(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        self.ship_exists_alive(ship)?;

        if self
            .alliances
            .iter()
            .position(|(from, to)| from == &ship || to == &ship)
            .is_some()
        {
            Ok(ValidatedAction::BreakAlliance { ship })
        } else {
            Err(Rejection::NotAllied)
        }
    }

    fn validate_askclue(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        self.ship_exists_alive(ship)?;

        let Some(&island) = self.moored.get(&ship) else {
            return Err(Rejection::NotMoored);
        };

        let Some(island_dyn) = self.island_get(island) else {
            return Err(Rejection::OutsideArchipelago);
        };

        if !island_dyn.is_moored(ship) {
            return Err(Rejection::NotMoored);
        }

        if !island_dyn.has_more_to_offer(ship) {
            return Err(Rejection::IslandRefused);
        }
        Ok(ValidatedAction::AskClue { ship, island })
    }

    fn validate_bombard(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection> {
        let from_info = self.ship_exists_alive(from)?;
        let to_info = self.ship_exists_alive(to)?;

        let start_pos = from_info.position;
        let end_pos = to_info.position;

        if start_pos.distance(end_pos) > self.params().vision_range {
            return Err(Rejection::OutOfRange);
        }

        if line(start_pos, end_pos)
            .filter(|&c| self.map().is_water(c))
            .map(|c| c.distance(end_pos))
            .is_sorted_by(|prev, curr| *curr <= prev + 1)
        {
            Ok(ValidatedAction::Bombard { from, to })
        } else {
            Err(Rejection::NotVisible)
        }
    }
}

impl RicChart {
    /// Returns a copy of the ship's [`ShipInfo`] if it exists and is alive
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutsideArchipelago`] if `ship` does not exist.
    /// - [`Rejection::TargetHasSunk`] if `ship` is sunk.
    fn ship_exists_alive(&self, ship: ShipId) -> Result<ShipInfo, Rejection> {
        let Some(info) = self.ships.get(&ship) else {
            return Err(Rejection::OutsideArchipelago);
        };

        // Ship is dead
        if info.ship_alive() {
            Ok(info.clone())
        } else {
            Err(Rejection::TargetHasSunk)
        }
    }

    /// Checks that neither `from` nor `to` is in an alliance
    ///
    /// # Errors
    ///
    /// [`Rejection::AlreadyAllied`] with the ally of the first ship found in an alliance
    fn check_alliance(&self, from: ShipId, to: ShipId) -> Result<(), Rejection> {
        if let Some(&(ally_1, ally_2)) = self
            .alliances
            .iter()
            .find(|(ally_1, ally_2)| ally_1 == &from || ally_2 == &from || ally_1 == &to || ally_2 == &to)
        {
            if ally_1 == from || ally_2 == from {
                Err(Rejection::AlreadyAllied { with: ally_2 })
            } else {
                Err(Rejection::AlreadyAllied { with: ally_1 })
            }
        } else {
            Ok(())
        }
    }

    /// Resolves the movement [`Direction`] from `info`'s position toward `to`
    ///
    /// # Errors
    ///
    /// [`Rejection::CellOccupied`] if `to` is the ship's own position
    fn valid_direction(info: &ShipInfo, to: Cell) -> Result<Direction, Rejection> {
        if let Some(dir) = info.direction(to) {
            Ok(dir)
        } else {
            Err(Rejection::CellOccupied)
        }
    }
}
