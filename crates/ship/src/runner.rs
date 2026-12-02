//! Ship's lifecylce: receives messages from admirality,
//! answers respecting the deadline, ends on `GameOver`
//!
//!
//! all the messages logic is in [`Runner::handle`]

use std::time::{Duration, Instant};

use contractors::geometry::DefaultMap;
use contractors::shared::Round;
use crossbeam_channel::{Receiver, Sender};
use protocol::{AdmiraltyToShip, ShipToAdmiralty};

use crate::adapter::{self, Inbound, WelcomeInfo};
use crate::memory::Knowledge;
use crate::strategy::{self, Deadline};

// percentage of the deadline that we use to make computation (da migliorare (?TARARE I PESI?))
const THINK_SHARE_PERCENT: u64 = 70;

// Plays the game. returns on:
//     - GameOver,
//     - one channel is closed

#[allow(clippy::needless_pass_by_value)] // to own
pub fn run(inbound: Receiver<AdmiraltyToShip<DefaultMap>>, outbound: Sender<ShipToAdmiralty>) {
    let mut runner = Runner::default();
    for msg in &inbound {
        let received_at = Instant::now(); // our deadline is based on when we received it (è sempre corretto?)
        match runner.handle(msg, received_at) {
            Step::Continue => {}
            Step::Reply(reply) => {
                if outbound.send(reply).is_err() {
                    log::warn!(target: runner.target(), "canale verso l'Admiralty chiuso: esco");
                    return;
                }
            }
            Step::Stop => return,
        }
    }
    log::warn!(target: runner.target(), "canale dall'Admiralty chiuso: esco");
}

// Enum to describe what the ship needs to do after a message
#[derive(Debug)]
pub(crate) enum Step {
    Continue,
    Reply(ShipToAdmiralty),
    Stop,
}

// runner's state: knowledge, last round answered
#[derive(Debug, Default)]
pub(crate) struct Runner {
    knowledge: Option<Knowledge>,
    last_answered: Option<Round>,
    log_target: Option<String>,
}

impl Runner {
    /// Target dei log: `ship::<id>` (Main 10.4), oppure `ship` prima di `Welcome`.
    fn target(&self) -> &str {
        self.log_target.as_deref().unwrap_or("ship")
    }

    pub(crate) fn handle(&mut self, msg: Inbound, received_at: Instant) -> Step {
        log::debug!(target: self.target(), "ricevuto {msg:?}");
        match msg {
            AdmiraltyToShip::Welcome {
                ship,
                roster,
                params,
                map,
                weather_seed,
            } => {
                if self.knowledge.is_some() {
                    log::warn!(target: self.target(), "secondo Welcome ignorato");
                    return Step::Continue;
                }
                self.log_target = Some(format!("ship::{}", ship.0));
                let info = WelcomeInfo {
                    ship,
                    roster,
                    params,
                    map,
                    weather_seed,
                };
                self.knowledge = Some(adapter::knowledge_from_welcome(info));
                Step::Continue
            }

            AdmiraltyToShip::RoundOpen {
                round,
                deadline_ms,
                view,
                token,
            } => {
                let Some(k) = self.knowledge.as_mut() else {
                    log::warn!(target: "ship", "RoundOpen {round} prima di Welcome: ignorato");
                    return Step::Continue;
                };
                if self.last_answered.is_some_and(|last| round <= last) {
                    log::warn!(target: self.target(), "RoundOpen {round} già risposto: ignorato");
                    return Step::Continue;
                }
                adapter::observe_view(k, round, &view);
                let deadline = Deadline {
                    think_until: received_at + think_time(deadline_ms),
                };
                let decision = strategy::decide(k, deadline);
                self.last_answered = Some(round);
                log::info!(target: self.target(), "round {round}: {:?}", decision.action);
                Step::Reply(adapter::submit(round, token, decision))
            }

            AdmiraltyToShip::RoundResult {
                round,
                view,
                events,
                inbox,
                rejected,
            } => {
                if !rejected.is_empty() {
                    log::info!(target: self.target(), "round {round}: rifiutato {rejected:?}");
                }
                if let Some(k) = self.knowledge.as_mut() {
                    adapter::observe_view(k, round, &view);
                    adapter::observe_events(k, &events);
                    adapter::observe_inbox(k, &inbox);
                    adapter::observe_rejections(k, round, rejected);
                }
                Step::Continue
            }

            AdmiraltyToShip::GameOver { round, reason, .. } => {
                log::info!(target: self.target(), "fine partita al round {round}: {reason:?}");
                Step::Stop
            }
        }
    }
}

// How much time do we have for computation
fn think_time(deadline_ms: u32) -> Duration {
    Duration::from_millis(u64::from(deadline_ms) * THINK_SHARE_PERCENT / 100)
}

#[cfg(test)]
mod tests {
    use contractors::geometry::Cell;
    use contractors::shared::{Params, ShipId, TurnToken};
    use protocol::{Action, EndReason, Rejection, SunkReason};

    use super::*;
    use crate::adapter::tests::{afloat_view, open_sea};

    fn welcome() -> Inbound {
        AdmiraltyToShip::Welcome {
            ship: ShipId(2),
            roster: ShipId::ALL.to_vec(),
            params: Params::default(),
            map: open_sea(12),
            weather_seed: 42,
        }
    }

    fn round_open(round: Round, token: u64) -> Inbound {
        AdmiraltyToShip::RoundOpen {
            round,
            deadline_ms: 500,
            view: afloat_view(Cell { q: 0, r: -12 }, 3),
            token: TurnToken::new(token),
        }
    }

    fn handle(r: &mut Runner, msg: Inbound) -> Step {
        r.handle(msg, Instant::now())
    }

    #[test]
    fn answers_round_open_with_same_round_and_token() {
        let mut r = Runner::default();
        handle(&mut r, welcome());
        match handle(&mut r, round_open(1, 777)) {
            Step::Reply(ShipToAdmiralty::Submit {
                round,
                token,
                action,
                outbox,
            }) => {
                assert_eq!(round, 1);
                assert_eq!(token, TurnToken::new(777));
                assert_eq!(action, Action::Hold);
                assert!(outbox.is_empty());
            }
            other => panic!("attesa una Submit, ottenuto {other:?}"),
        }
    }

    #[test]
    fn ignores_round_open_before_welcome() {
        let mut r = Runner::default();
        assert!(matches!(handle(&mut r, round_open(1, 1)), Step::Continue));
    }

    #[test]
    fn answers_each_round_only_once() {
        let mut r = Runner::default();
        handle(&mut r, welcome());
        assert!(matches!(handle(&mut r, round_open(5, 1)), Step::Reply(_)));
        assert!(matches!(handle(&mut r, round_open(5, 2)), Step::Continue));
        assert!(matches!(handle(&mut r, round_open(4, 3)), Step::Continue));
        assert!(matches!(handle(&mut r, round_open(6, 4)), Step::Reply(_)));
    }

    #[test]
    fn ignores_a_second_welcome() {
        let mut r = Runner::default();
        handle(&mut r, welcome());
        handle(&mut r, round_open(1, 1));
        handle(&mut r, welcome());
        // Se il secondo Welcome avesse azzerato lo stato, risponderebbe di nuovo al round 1.
        assert!(matches!(handle(&mut r, round_open(1, 2)), Step::Continue));
    }

    #[test]
    fn records_rejections_from_round_result() {
        let mut r = Runner::default();
        handle(&mut r, welcome());
        let msg = AdmiraltyToShip::RoundResult {
            round: 3,
            view: afloat_view(Cell { q: 0, r: -12 }, 3),
            events: Vec::new(),
            inbox: Vec::new(),
            rejected: vec![Rejection::CellOccupied { by: ShipId(1) }],
        };
        assert!(matches!(handle(&mut r, msg), Step::Continue));
        let k = r.knowledge.as_ref().expect("Welcome ricevuto");
        assert_eq!(
            k.last_rejections,
            Some((3, vec![Rejection::CellOccupied { by: ShipId(1) }]))
        );
    }

    #[test]
    fn stops_on_game_over() {
        let mut r = Runner::default();
        let msg = AdmiraltyToShip::GameOver {
            round: 9,
            reason: EndReason::Sunk(SunkReason::Shot(ShipId(4))),
            outcome: None,
        };
        assert!(matches!(handle(&mut r, msg), Step::Stop));
    }

    #[test]
    fn think_time_leaves_a_margin() {
        assert_eq!(think_time(500), Duration::from_millis(350));
        assert_eq!(think_time(0), Duration::ZERO);
        // Nessun overflow anche con valori assurdi.
        assert!(think_time(u32::MAX) > Duration::ZERO);
    }
}
