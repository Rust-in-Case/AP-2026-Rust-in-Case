use super::RicChart;
use contractors::conformance::chart::Chart;
use contractors::geometry::{Cell, Map, Terrain};
use contractors::shared::{IslandId, ShipId};

pub trait RicApply: Chart {
    fn apply_move(&mut self, ship: ShipId, to: Cell);
    fn apply_moor(&mut self, ship: ShipId, island: IslandId);
    fn apply_askclue(&mut self, ship: ShipId, island: IslandId);
    fn apply_bombard(&mut self, from: ShipId, to: ShipId);
    fn apply_proposal(&mut self, from: ShipId, to: ShipId);
    fn apply_alliance(&mut self, from: ShipId, to: ShipId);
    fn apply_break(&mut self, ship: ShipId);
    fn apply_declare(&mut self, ship: ShipId);
}

impl RicApply for RicChart {
    fn apply_move(&mut self, ship: ShipId, to: Cell) {
        let damage = if self.map().terrain(to) == Some(Terrain::Rock) {
            self.params().hull_strength / 2
        } else {
            0
        };

        let round = self.round();

        let Some(ship_info) = self.ships.get_mut(&ship) else {
            return;
        };

        ship_info.position = to;
        ship_info.damage(damage, round);

        let Some(island_id) = self.moored.get(&ship) else {
            return;
        };

        let Some(island_info) = self.islands.get_mut(island_id) else {
            return;
        };

        island_info.island_mut().leave_berth(ship);
        self.moored.remove_entry(&ship);
    }

    fn apply_moor(&mut self, _ship: ShipId, _island: IslandId) {
        todo!();
    }

    fn apply_askclue(&mut self, _ship: ShipId, _island: IslandId) {
        todo!();
    }

    fn apply_bombard(&mut self, _from: ShipId, _to: ShipId) {
        todo!();
    }

    fn apply_proposal(&mut self, _from: ShipId, _to: ShipId) {
        todo!();
    }

    fn apply_alliance(&mut self, _from: ShipId, _to: ShipId) {
        todo!();
    }

    fn apply_break(&mut self, _ship: ShipId) {
        todo!();
    }

    fn apply_declare(&mut self, _ship: ShipId) {
        todo!();
    }
}
