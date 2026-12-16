use contractors::islandtrait::island::{
    Island, IslandInit, IslandResponse, MoorResponse, OptionalServiceResponse, RepairHullResponse,
};
use contractors::islandtrait::types::{Clue, Round, ShipId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct ShipyardIsland {
    clue: Clue,
    moored: BTreeSet<ShipId>,
    wait_timers: BTreeMap<ShipId, u32>,
    served: BTreeSet<ShipId>,
    repair_cd: BTreeMap<ShipId, u32>,
}

impl Island for ShipyardIsland {
    fn new(init: IslandInit) -> Self {
        Self {
            clue: init.clue,
            moored: BTreeSet::new(),
            wait_timers: BTreeMap::new(),
            served: BTreeSet::new(),
            repair_cd: BTreeMap::new(),
        }
    }

    fn moor(&mut self, ship: ShipId) {
        if self.can_moor(ship) != MoorResponse::Accepted {
            return;
        }
        self.moored.insert(ship);
        if !self.served.contains(&ship) {
            self.wait_timers.entry(ship).or_insert(2);
        }
    }

    fn can_moor(&self, ship: ShipId) -> MoorResponse {
        if self.moored.contains(&ship) {
            return MoorResponse::Refused;
        }
        if self.moored.len() >= 2 {
            return MoorResponse::NoBerth;
        }
        MoorResponse::Accepted
    }

    fn is_moored(&self, ship: ShipId) -> bool {
        self.moored.contains(&ship)
    }

    fn leave_berth(&mut self, ship: ShipId) {
        self.moored.remove(&ship);
    }

    fn ask_clue(&mut self, ship: ShipId) -> IslandResponse {
        if !self.moored.contains(&ship) {
            return IslandResponse::Refused;
        }
        if self.served.contains(&ship) {
            return IslandResponse::NothingMore;
        }

        let wait = *self.wait_timers.entry(ship).or_insert(2);
        if wait > 0 {
            return IslandResponse::Wait(wait);
        }

        self.wait_timers.remove(&ship);
        self.served.insert(ship);
        IslandResponse::Respond(self.clue)
    }

    fn remaining_wait(&self, ship: ShipId) -> Option<u32> {
        if self.served.contains(&ship) {
            return None;
        }
        self.wait_timers.get(&ship).copied()
    }

    fn has_more_to_offer(&self, ship: ShipId) -> bool {
        !self.served.contains(&ship)
    }

    fn round_advance(&mut self, _round: Round) {
        for ship in &self.moored {
            if let Some(w) = self.wait_timers.get_mut(ship)
                && *w > 0
            {
                *w -= 1;
            }
        }

        let mut expired = Vec::new();
        for (ship, cd) in &mut self.repair_cd {
            if *cd > 1 {
                *cd -= 1;
            } else {
                expired.push(*ship);
            }
        }
        for ship in expired {
            self.repair_cd.remove(&ship);
        }
    }

    fn repair_hull(&mut self, ship: ShipId) -> RepairHullResponse {
        if !self.moored.contains(&ship) || self.repair_cd.contains_key(&ship) {
            return OptionalServiceResponse::Refused;
        }
        self.repair_cd.insert(ship, 3);
        OptionalServiceResponse::Accepted(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contractors::clues::{Axis, Bound};
    use contractors::islandtrait::types::Params;

    fn setup() -> ShipyardIsland {
        ShipyardIsland::new(IslandInit {
            clue: Clue::HalfPlane {
                axis: Axis::Q,
                bound: Bound::AtLeast(3),
            },
            seed: 42,
            params: Params::default(),
        })
    }

    #[test]
    fn test_moor_and_clue_pause() {
        let mut island = setup();
        let s1 = ShipId(1);
        let s2 = ShipId(2);
        let s3 = ShipId(3);

        island.moor(s1);
        island.moor(s2);
        assert_eq!(island.can_moor(s3), MoorResponse::NoBerth);

        island.round_advance(1);
        island.leave_berth(s1);
        island.round_advance(2);
        assert_eq!(island.remaining_wait(s1), Some(1));

        island.moor(s1);
        island.round_advance(3);
        assert!(matches!(island.ask_clue(s1), IslandResponse::Respond(_)));
        assert_eq!(island.ask_clue(s1), IslandResponse::NothingMore);
    }

    #[test]
    fn test_repair_cooldown() {
        let mut island = setup();
        let s1 = ShipId(1);

        island.moor(s1);
        assert_eq!(island.repair_hull(s1), OptionalServiceResponse::Accepted(1));
        assert_eq!(island.repair_hull(s1), OptionalServiceResponse::Refused);

        island.round_advance(1);
        island.round_advance(2);
        island.round_advance(3);
        assert_eq!(island.repair_hull(s1), OptionalServiceResponse::Accepted(1));
    }
}
