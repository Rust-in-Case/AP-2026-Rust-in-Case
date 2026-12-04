use super::{RicChart, RicValidatedAction, ShipInfo};
use contractors::conformance::chart::{Chart, Rejection};
use contractors::geometry::{Cell, Direction, Map};
use contractors::shared::{IslandId, ShipId};
use contractors::wind::wind_at;

/// [`Action::Move`] validation
///
/// # Errors
///
/// [`Rejection::OutsideArchipelago`]  
///
/// [`Rejection::CellIsLand`]  
///
/// [`Rejection::NoSuchShip`]  
///
/// [`Rejection::AgainstTheWind`]  
pub fn validate_move<C: Chart<ValidatedAction = RicValidatedAction>>(
    chart: &RicChart,
    ship: ShipId,
    to: Cell,
) -> Result<C::ValidatedAction, Rejection> {
    // Wants to move outside the archipelago
    if !chart.map.contains(to) {
        Err(Rejection::OutsideArchipelago)
    // Ship want to start walking
    } else if chart.map.is_land(to) {
        Err(Rejection::CellIsLand)
    // Check if this ship exists
    } else if let Some(info) = chart.ships.get(&ship) {
        // Ship is dead
        if !ship_alive(info) {
            return Err(Rejection::NoSuchShip);
        }

        let move_dir = direction_to(info.position, to, ship)?;
        let wind_dir = wind_at(chart.w_seed, chart.round());

        // Ship wants to move against the wind
        if wind_dir.relative_angle(move_dir) == 3 {
            return Err(Rejection::AgainstTheWind);
        }

        // Cell is occupied by another ship
        for (ship_id, info) in chart.ships.iter() {
            if ship == *ship_id {
                continue;
            }

            direction_to(info.position, to, *ship_id)?;
        }

        Ok(RicValidatedAction::Ok)
    } else {
        Err(Rejection::NoSuchShip)
    }
}

/// [`Action::Moor`] validation
///
/// # Errors
///
///
pub fn validate_moor<C: Chart<ValidatedAction = RicValidatedAction>>(
    chart: &RicChart,
    ship: ShipId,
    island: IslandId,
) -> Result<C::ValidatedAction, Rejection> {
    Err(Rejection::OutOfRange)
}

/// [`Action::Declare`] validation
///
/// # Errors
///
/// [`Rejection::OutsideArchipelago`]  
///
/// [`Rejection::NoSuchShip`]  
pub fn validate_declare<C: Chart<ValidatedAction = RicValidatedAction>>(
    chart: &RicChart,
    ship: ShipId,
) -> Result<C::ValidatedAction, Rejection> {
    if let Some(info) = chart.ships.get(&ship) {
        // Ship is dead
        if !ship_alive(info) {
            return Err(Rejection::NoSuchShip);
        }

        if info.position == chart.treasure {
            Ok(RicValidatedAction::Ok)
        } else {
            Err(Rejection::OutsideArchipelago)
        }
    } else {
        Err(Rejection::NoSuchShip)
    }
}

/// [`Action::ProposeAlliance`] validation
///
/// # Errors
///
/// [`Rejection::AlreadyAllied`]  
///
/// [`Rejection::NoSuchShip`]  
pub fn validate_propose<C: Chart<ValidatedAction = RicValidatedAction>>(
    chart: &RicChart,
    from: ShipId,
    to: ShipId,
) -> Result<C::ValidatedAction, Rejection> {
    if let Some(from_info) = chart.ships.get(&from) {
        if !ship_alive(from_info) {
            return Err(Rejection::NoSuchShip);
        }

        if let Some(to_info) = chart.ships.get(&to) {
            if !ship_alive(to_info) {
                return Err(Rejection::NoSuchShip);
            }

            if chart.alliances.contains(&(from, to)) || chart.alliances.contains(&(to, from)) {
                Err(Rejection::AlreadyAllied)
            } else {
                Ok(RicValidatedAction::Ok)
            }
        } else {
            Err(Rejection::NoSuchShip)
        }
    } else {
        Err(Rejection::NoSuchShip)
    }
}

/// Direction between two cells
fn direction_to(from: Cell, to: Cell, ship_id: ShipId) -> Result<Direction, Rejection> {
    let dq = f64::from(to.q - from.q);
    let dr = f64::from(to.r - from.r);

    if dq == 0.0 && dr == 0.0 {
        return Err(Rejection::CellOccupied { by: ship_id });
    }

    // Pointy-top hex basis in screen space (+x right, +y down):
    // East (1, 0)      -> (sqrt(3),  0)     -> 0 deg
    // SouthEast (0, 1) -> (sqrt(3)/2, 1.5)  -> 60 deg
    let x = 3.0_f64.sqrt() * (dq + dr * 0.5);
    let y = 1.5 * dr;

    let angle_deg = y.atan2(x).to_degrees().rem_euclid(360.0);
    let sector = ((angle_deg + 30.0) / 60.0).floor() as usize % 6;

    Ok(match sector {
        0 => Direction::East,
        1 => Direction::SouthEast,
        2 => Direction::SouthWest,
        3 => Direction::West,
        4 => Direction::NorthWest,
        5 => Direction::NorthEast,
        _ => Direction::East,
    })
}

/// Check if a ship is still alive (from [`ShipInfo`])
fn ship_alive(info: &ShipInfo) -> bool {
    info.hull > 0
}
