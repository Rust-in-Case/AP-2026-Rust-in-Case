use contractors::islandtrait::island::{
    HistoryResponse, Island, IslandInit, IslandResponse, MoorResponse, OptionalServiceResponse,
};
use contractors::islandtrait::types::{Clue, Round, ShipId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct WhisperAtoll {
    clue: Clue,
    radius: u32,
    round: Round,
    moored: Option<ShipId>,
    wait: Option<u32>,
    served: BTreeSet<ShipId>,
    departed: BTreeMap<ShipId, Round>,
    history: BTreeMap<ShipId, Vec<Round>>,
}

impl WhisperAtoll {
    fn get_weak_clue(&self, rem: u32) -> Option<Clue> {
        for steps in (1..=(rem + 1)).rev() {
            if let Ok(c) = self.clue.weaken(self.radius, steps)
                && c.is_weaker_than(self.clue) == Ok(true)
            {
                return Some(c);
            }
        }
        None
    }
}

impl Island for WhisperAtoll {
    fn new(init: IslandInit) -> Self {
        Self {
            clue: init.clue,
            radius: init.params.archipelago_radius,
            round: 1,
            moored: None,
            wait: None,
            served: BTreeSet::new(),
            departed: BTreeMap::new(),
            history: BTreeMap::new(),
        }
    }

    fn moor(&mut self, ship: ShipId) {
        if self.can_moor(ship) != MoorResponse::Accepted {
            return;
        }
        self.moored = Some(ship);
        if self.served.contains(&ship) {
            self.wait = None;
        } else {
            self.wait = Some(3);
        }

        let entry = self.history.entry(ship).or_default();
        entry.push(self.round);
        entry.sort_unstable();
    }

    fn can_moor(&self, ship: ShipId) -> MoorResponse {
        if self.moored == Some(ship) {
            return MoorResponse::Refused;
        }
        if self.moored.is_some() {
            return MoorResponse::NoBerth;
        }
        if self.departed.get(&ship) == Some(&self.round) {
            return MoorResponse::Refused;
        }
        MoorResponse::Accepted
    }

    fn is_moored(&self, ship: ShipId) -> bool {
        self.moored == Some(ship)
    }

    fn leave_berth(&mut self, ship: ShipId) {
        if self.moored == Some(ship) {
            self.moored = None;
            self.wait = None;
            self.departed.insert(ship, self.round);
        }
    }

    fn ask_clue(&mut self, ship: ShipId) -> IslandResponse {
        if self.moored != Some(ship) {
            return IslandResponse::Refused;
        }
        if self.served.contains(&ship) {
            return IslandResponse::NothingMore;
        }

        let rem = self.wait.unwrap_or(0);
        if rem > 0 {
            if let Some(weak) = self.get_weak_clue(rem) {
                return IslandResponse::Respond(weak);
            }
            return IslandResponse::Wait(rem);
        }

        self.served.insert(ship);
        self.wait = None;
        IslandResponse::Respond(self.clue)
    }

    fn remaining_wait(&self, ship: ShipId) -> Option<u32> {
        if self.moored == Some(ship) { self.wait } else { None }
    }

    fn has_more_to_offer(&self, ship: ShipId) -> bool {
        !self.served.contains(&ship)
    }

    fn round_advance(&mut self, round: Round) {
        self.round = round;
        if let Some(w) = &mut self.wait
            && *w > 0
        {
            *w -= 1;
        }
    }

    fn ask_history(&mut self, requester: ShipId) -> HistoryResponse {
        if self.moored != Some(requester) {
            return OptionalServiceResponse::Refused;
        }
        let mut res = BTreeMap::new();
        for (&ship, rounds) in &self.history {
            if ship != requester && !rounds.is_empty() {
                res.insert(ship, rounds.clone());
            }
        }
        OptionalServiceResponse::Accepted(res)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contractors::geometry::Cell;
    use contractors::islandtrait::types::Params;

    fn setup(clue: Clue, radius: u32) -> WhisperAtoll {
        WhisperAtoll::new(IslandInit {
            clue,
            seed: 99,
            params: Params::default().with_archipelago_radius(radius),
        })
    }

    #[test]
    fn test_weak_clues_and_reset() {
        let clue = Clue::Within {
            centre: Cell { q: 1, r: -1 },
            radius: 2,
        };
        let mut island = setup(clue, 20);
        let s1 = ShipId(1);

        island.moor(s1);
        assert!(matches!(island.ask_clue(s1), IslandResponse::Respond(_)));

        // uscita anticipata resetta timer e blocca ri-attracco nello stesso turno
        island.round_advance(2);
        island.leave_berth(s1);
        assert_eq!(island.can_moor(s1), MoorResponse::Refused);

        island.round_advance(3);
        island.moor(s1);
        assert_eq!(island.remaining_wait(s1), Some(3));

        island.round_advance(4);
        island.round_advance(5);
        island.round_advance(6);
        assert_eq!(island.ask_clue(s1), IslandResponse::Respond(clue));
        assert_eq!(island.ask_clue(s1), IslandResponse::NothingMore);
    }

    #[test]
    fn test_rival_history() {
        let clue = Clue::Within {
            centre: Cell { q: 0, r: 0 },
            radius: 3,
        };
        let mut island = setup(clue, 15);
        let s1 = ShipId(1);
        let s2 = ShipId(2);

        island.moor(s1);
        island.leave_berth(s1);

        island.round_advance(2);
        island.moor(s2);
        let expected = BTreeMap::from([(s1, vec![1])]);
        assert_eq!(island.ask_history(s2), OptionalServiceResponse::Accepted(expected));
    }
}
