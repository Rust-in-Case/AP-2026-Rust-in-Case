use super::RicChart;
use crate::contractors::{Cell, Chart, IslandId, IslandResponse, Map, ShipId, Terrain};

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

        if !ship_info.ship_alive() {
            return;
        }

        let Some(island_id) = self.moored.get(&ship) else {
            return;
        };

        let Some(island_info) = self.islands.get_mut(island_id) else {
            return;
        };

        island_info.island_mut().leave_berth(ship);
        self.moored.remove_entry(&ship);
    }

    fn apply_moor(&mut self, ship: ShipId, island: IslandId) {
        let Some(island_info) = self.islands.get_mut(&island) else {
            return;
        };

        island_info.island_mut().moor(ship);
        self.moored.insert(ship, island);
    }

    fn apply_askclue(&mut self, ship: ShipId, island: IslandId) {
        let Some(ship_info) = self.ships.get_mut(&ship) else {
            return;
        };

        let Some(island_info) = self.islands.get_mut(&island) else {
            return;
        };

        let resp = island_info.island_mut().ask_clue(ship);

        match resp {
            IslandResponse::NothingMore => {
                todo!()
            }
            IslandResponse::Refused => {
                todo!()
            }
            IslandResponse::Wait(_time) => {
                todo!()
            }
            IslandResponse::Respond(clue) => {
                let full = self.clues.contains(&clue);
                ship_info.clue_learn(clue, full);
            }
            _ => {
                todo!()
            }
        }
    }

    fn apply_bombard(&mut self, _from: ShipId, _to: ShipId) {
        todo!();
    }

    fn apply_proposal(&mut self, from: ShipId, to: ShipId) {
        if self.proposals.contains(&(from, to)) {
            return;
        }

        self.proposals.push((from, to));
    }

    fn apply_alliance(&mut self, from: ShipId, to: ShipId) {
        if !self.alliances.contains(&(from, to)) {
            return;
        }

        self.proposals
            .iter()
            .position(|(f, t)| (f, t) == (&from, &to))
            .map(|index| self.proposals.remove(index));

        self.alliances.push((from, to));
    }

    fn apply_break(&mut self, ship: ShipId) {
        self.alliances
            .iter()
            .position(|(from, to)| from == &ship || to == &ship)
            .map(|index| self.alliances.remove(index));
    }

    fn apply_declare(&mut self, ship: ShipId) {
        if !self.ships.contains_key(&ship) {
            return;
        }

        self.winner = Some(ship);
    }
}
