use super::{RicChart, RicIslands, ShipInfo};
use contractors::conformance::Chart;
use contractors::geometry::{Cell, Direction, Map};
use contractors::islandtrait::island::MoorResponse;
use contractors::shared::{IslandId, ShipId};
use contractors::views::Rejection;
use contractors::wind::wind_at;

/// Action-specific validation methods for a [`Chart`].
///
/// Implementations guarantee that each method inspects chart state without mutating it
/// and returns `Ok(())` only when the action is legal, or a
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
    /// - [`Rejection::IslandRefused`]
    /// - [`Rejection::NotAdjacentToIsland`]
    fn validate_moor(&self, ship: ShipId, island: IslandId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::Declare`] validation.
    ///
    /// Guarantees `ship` exists, is alive, and is positioned on the treasure cell.
    ///
    /// # Errors
    ///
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
    fn validate_proposal(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::AcceptAlliance`] validation.
    ///
    /// Guarantees both `from` and `to` exist, are alive, and are not already allied.
    ///
    /// # Errors
    ///
    /// - [`Rejection::NoSuchShip`] if either `from` or `to` does not exist or is sunk.
    /// - [`Rejection::AlreadyAllied`] if `from` and `to` are already allied.
    fn validate_alliance(&self, from: ShipId, to: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::BreakAlliance`] validation.
    fn validate_break(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::AskClue`] validation.
    ///
    /// # Errors
    ///
    /// - [`Rejection::NotMoored`]
    /// - [`Rejection::OutsideArchipelago`]
    /// - [`Rejection::IslandRefused`]
    fn validate_askclue(&self, ship: ShipId) -> Result<Self::ValidatedAction, Rejection>;

    /// [`Action::Bombard`] validation.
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

        let Some(mut water_cells) = self.island_water_cells(island) else {
            return Err(Rejection::OutOfRange);
        };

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
            .is_sorted_by(|prev, curr| curr - prev <= 1)
        {
            Ok(ValidatedAction::Bombard { from, to })
        } else {
            Err(Rejection::NotVisible)
        }
    }
}

impl RicChart {
    /// Checks wether or not a ship exists and is alive
    ///
    /// # Errors
    ///
    /// - [`Rejection::OutsideArchipelago`]
    /// - [`Rejection::TargetHasSunk`]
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

    /// Checks if a [`ShipId`] is already allied
    ///
    /// # Errors
    ///
    /// [`Rejection::AlreadyAllied`]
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

    /// Resolves the movement [`Direction`] toward `to` from `info`, or rejects the move
    /// if `to` is already occupied by `ship`.
    ///
    /// # Errors
    ///
    /// [`Rejection::CellOccupied`]
    fn valid_direction(info: &ShipInfo, to: Cell) -> Result<Direction, Rejection> {
        if let Some(dir) = info.direction(to) {
            Ok(dir)
        } else {
            Err(Rejection::CellOccupied)
        }
    }
}

use std::iter;

pub fn line(start: Cell, end: Cell) -> impl Iterator<Item = Cell> {
    let distance = start.distance(end);

    // Convert the endpoints and deltas once, not on every step
    let (start_q, start_r) = (f64::from(start.q), f64::from(start.r));
    let delta_q = f64::from(end.q - start.q);
    let delta_r = f64::from(end.r - start.r);
    let len = f64::from(distance);

    (1..=distance).flat_map(move |step| {
        let t = f64::from(step) / len;
        let q = start_q + delta_q * t;
        let r = start_r + delta_r * t;

        // Opposite nudges break ties on either side of an edge
        let cell_a = round_cell(q + 0.000_001, r + 0.000_001);
        let cell_b = round_cell(q - 0.000_001, r - 0.000_001);

        let second = (cell_a.q != cell_b.q || cell_a.r != cell_b.r).then_some(cell_b);
        iter::once(cell_a).chain(second)
    })
}

/// Rounds fractional axial coordinates to the nearest hex.
#[allow(clippy::cast_precision_loss)]
#[allow(clippy::cast_possible_truncation)]
fn round_cell(q: f64, r: f64) -> Cell {
    let s = -q - r;
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());

    // Recompute the component with the largest error so q + r + s == 0
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }

    Cell {
        q: rq as i32,
        r: rr as i32,
    }
}

#[derive(Debug)]
pub enum ValidatedAction {
    Move { ship: ShipId, to: Cell },
    Moor { ship: ShipId, island: IslandId },
    AskClue { ship: ShipId, island: IslandId },
    Bombard { from: ShipId, to: ShipId },
    ProposeAlliance { from: ShipId, to: ShipId },
    AcceptAlliance { from: ShipId, to: ShipId },
    BreakAlliance { ship: ShipId },
    Declare { ship: ShipId },
    Hold,
}
