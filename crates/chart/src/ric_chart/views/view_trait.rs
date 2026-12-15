use super::{ShipInfoViews, ShipPositions};
use crate::RicChart;
use contractors::conformance::Chart;
use contractors::shared::ShipId;
use contractors::views::{ShipStatus, ShipView, SpectatorView};

pub trait RicViews: Chart {
    /// Facade for [`Chart::view_for`]
    fn view_ship(&self, ship: ShipId) -> Option<ShipView>;
    /// Facade for [`Chart::spectator_view`]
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
        let views: Vec<(ShipId, Option<ShipView>)> =
            self.ships.keys().map(|ship| (*ship, self.view_for(*ship))).collect();

        SpectatorView {
            ship_position: Box::new(ShipPositions::new()),
            ship_views: Box::new(ShipInfoViews::from(views)),
            events: vec![],
        }
    }
}

impl RicChart {
    /// Returns a list of ship positions and their allies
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
