use super::Ranking;
use crate::RicChart;
use crate::contractors::{Chart, ShipStanding};
use contractors::messages::harness_prelude::Outcome;
use std::collections::BTreeSet;

pub trait RicOutcome: Chart {
    /// Backs [`Chart::outcome`].
    fn outcome_calc(&self) -> Option<Outcome>;
}

impl RicOutcome for RicChart {
    fn outcome_calc(&self) -> Option<Outcome> {
        if let Some(winner) = self.winner {
            Some(Outcome::Declared {
                winner,
                treasure: self.treasure,
            })
        } else if self.round() == self.params().round_cap {
            Some(Outcome::RoundCap { ranking: self.rank() })
        } else if self.ships.iter().all(|(_, info)| !info.ship_alive()) {
            Some(Outcome::AllSunk { ranking: self.rank() })
        } else {
            None
        }
    }
}

impl RicChart {
    /// Standing of every ship, in [`ShipId`] order
    ///
    /// # Panics
    ///
    /// If the chart does not hold exactly 6 ships
    #[expect(clippy::expect_used, reason = "a chart always holds 6 ships, one per map corner")]
    fn rank(&self) -> [ShipStanding; 6] {
        // Needed to order the ships
        let ships: BTreeSet<Ranking> = self
            .ships
            .iter()
            .map(|(id, info)| Ranking {
                ship: *id,
                full_clues: info.full_clues(),
                sunk_round: info.sunken(),
            })
            .collect();

        let ships: Vec<ShipStanding> = ships
            .iter()
            .map(|rnk| ShipStanding {
                ship: rnk.ship,
                full_clues: rnk.full_clues,
                sunk_round: rnk.sunk_round,
            })
            .collect();

        ships.try_into().expect("Expected exactly 6 ships standing")
    }
}
