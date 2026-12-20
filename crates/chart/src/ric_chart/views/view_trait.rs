use super::{ShipInfoViews, ShipPositions};
use crate::RicChart;
use crate::contractors::{Cell, Chart, ShipId, ShipStatus, ShipView, SpectatorView};

/// Builds the views a [`Chart`] hands to ships and spectators
pub trait RicViews: Chart {
    /// Backs [`Chart::view_for`].
    ///
    /// `None` if `ship` does not exist. A sunk ship sees only its own position and its
    /// sinking stats; an afloat ship also sees its living ally.
    fn view_ship(&self, ship: ShipId) -> Option<ShipView>;
    /// Backs [`Chart::spectator_view`].
    ///
    /// Holds the [`RicViews::view_ship`] of every ship. Positions and events are empty for now.
    fn view_spectator(&self) -> SpectatorView;
}

impl RicViews for RicChart {
    fn view_ship(&self, ship: ShipId) -> Option<ShipView> {
        let info = self.ships.get(&ship)?;
        let positions = self.ship_positions(ship);

        if let Some(sunk_round) = info.sunken() {
            return Some(ShipView {
                ship_position: Box::new(positions),
                ship_status: ShipStatus::Sunk {
                    sunk_round,
                    full_strength_clues_at_sinking: usize::from(info.full_clues()),
                },
            });
        }

        let ally = positions.pos().iter().map(|(id, _)| *id).find(|id| *id != ship);

        Some(ShipView {
            ship_position: Box::new(positions),
            ship_status: ShipStatus::Afloat {
                position: info.position,
                hull: info.hull(),
                moored: self.moored.contains_key(&ship),
                ally,
                owned_clues: info.clues(),
            },
        })
    }

    fn view_spectator(&self) -> SpectatorView {
        let ships: Vec<(ShipId, Option<Cell>)> = self
            .ships
            .iter()
            .map(|(ship, info)| (*ship, Some(info.position)))
            .collect();

        let views: Vec<(ShipId, Option<ShipView>)> =
            self.ships.keys().map(|ship| (*ship, self.view_for(*ship))).collect();

        SpectatorView {
            ship_position: Box::new(ShipPositions::from(ships)),
            ship_views: Box::new(ShipInfoViews::from(views)),
            events: vec![],
        }
    }
}

impl RicChart {
    /// Position of `ship`, followed by its ally's if both are afloat.
    /// Empty if `ship` does not exist.
    fn ship_positions(&self, ship: ShipId) -> ShipPositions {
        let Some(info) = self.ships.get(&ship) else {
            return ShipPositions::new();
        };

        let mut pos = vec![(ship, Some(info.position))];

        // Don't insert allied views if the ship is dead
        if !info.ship_alive() {
            return ShipPositions::from(pos);
        }

        self.alliances
            .iter()
            .find_map(|(a, b)| {
                if a == &ship {
                    Some(*b)
                } else if b == &ship {
                    Some(*a)
                } else {
                    None
                }
            })
            .and_then(|ally_id| {
                let ally_info = self.ships.get(&ally_id)?;
                if ally_info.ship_alive() {
                    pos.push((ally_id, Some(ally_info.position)));
                }
                Some(ally_id)
            });

        ShipPositions::from(pos)
    }
}
