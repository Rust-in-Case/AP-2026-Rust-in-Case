//! Il ciclo di vita della nave: riceve i messaggi dell'Admiralty, risponde
//! entro la scadenza, termina su `GameOver`.
//!
//! È l'unico modulo che tocca i canali. La logica di ogni messaggio sta in
//! [`Runner::handle`], che non usa canali né thread: si testa direttamente.

use std::time::{Duration, Instant};

use contractors::shared::Round;
use crossbeam_channel::{Receiver, Sender};
use protocol::{AdmiraltyToShip, ShipToAdmiralty};

use crate::adapter;
use crate::memory::Knowledge;
use crate::strategy::{self, Deadline};

/// Quota della deadline che usiamo per pensare: il resto è margine per
/// l'invio e per la latenza dello scheduler.
const THINK_SHARE_PERCENT: u64 = 70;

/// Gioca una partita. Ritorna quando arriva `GameOver` o quando
/// l'Admiralty chiude uno dei due canali. Non va mai in panic.
///
/// Prende possesso delle due estremità: è il thread della nave a tenerle.
#[allow(clippy::needless_pass_by_value)] // il thread deve possedere le sue estremità
pub fn run(inbound: Receiver<AdmiraltyToShip>, outbound: Sender<ShipToAdmiralty>) {
    let mut runner = Runner::default();
    for msg in &inbound {
        let received_at = Instant::now(); // la deadline parte dalla ricezione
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

/// Cosa fare dopo aver gestito un messaggio.
#[derive(Debug)]
pub(crate) enum Step {
    Continue,
    Reply(ShipToAdmiralty),
    Stop,
}

/// Lo stato del runner: la conoscenza (dopo `Welcome`) e l'ultimo round a
/// cui abbiamo risposto, per non rispondere due volte.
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

    pub(crate) fn handle(&mut self, msg: AdmiraltyToShip, received_at: Instant) -> Step {
        log::debug!(target: self.target(), "ricevuto {msg:?}");
        match msg {
            AdmiraltyToShip::Welcome(welcome) => {
                if self.knowledge.is_some() {
                    log::warn!(target: self.target(), "secondo Welcome ignorato");
                    return Step::Continue;
                }
                self.log_target = Some(format!("ship::{}", welcome.ship.0));
                self.knowledge = Some(adapter::knowledge_from_welcome(welcome));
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
            } => {
                if let Some(k) = self.knowledge.as_mut() {
                    adapter::observe_view(k, round, &view);
                    adapter::observe_events(k, &events);
                    adapter::observe_inbox(k, &inbox);
                }
                Step::Continue
            }

            AdmiraltyToShip::Rejected { round, reason } => {
                log::info!(target: self.target(), "round {round}: azione rifiutata ({reason:?})");
                if let Some(k) = self.knowledge.as_mut() {
                    adapter::observe_rejection(k, round, reason);
                }
                Step::Continue
            }

            AdmiraltyToShip::GameOver { round, reason, .. } => {
                log::info!(target: self.target(), "fine partita al round {round}: {reason:?}");
                Step::Stop
            }

            // L'enum è #[non_exhaustive]: le varianti nuove si ignorano.
            other => {
                log::warn!(target: self.target(), "messaggio sconosciuto ignorato: {other:?}");
                Step::Continue
            }
        }
    }
}

/// Quanto tempo concedere a `decide`, dato il `deadline_ms` del round.
fn think_time(deadline_ms: u32) -> Duration {
    Duration::from_millis(u64::from(deadline_ms) * THINK_SHARE_PERCENT / 100)
}

#[cfg(test)]
mod tests {
    use contractors::shared::{Params, ShipId, TurnToken};
    use protocol::{Action, EndReason, Rejection, ShipView, Welcome};

    use super::*;
    use crate::adapter::tests::open_sea;

    fn welcome() -> AdmiraltyToShip {
        AdmiraltyToShip::Welcome(Welcome {
            ship: ShipId(2),
            roster: ShipId::ALL.to_vec(),
            params: Params::default(),
            map: open_sea(12),
            weather_seed: 42,
        })
    }

    fn round_open(round: Round, token: u64) -> AdmiraltyToShip {
        AdmiraltyToShip::RoundOpen {
            round,
            deadline_ms: 500,
            view: ShipView::default(),
            token: TurnToken::new(token),
        }
    }

    fn handle(r: &mut Runner, msg: AdmiraltyToShip) -> Step {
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
    fn records_rejections() {
        let mut r = Runner::default();
        handle(&mut r, welcome());
        let msg = AdmiraltyToShip::Rejected {
            round: 3,
            reason: Rejection::AgainstTheWind,
        };
        assert!(matches!(handle(&mut r, msg), Step::Continue));
        let k = r.knowledge.as_ref().expect("Welcome ricevuto");
        assert_eq!(k.last_rejection, Some((3, Rejection::AgainstTheWind)));
    }

    #[test]
    fn stops_on_game_over() {
        let mut r = Runner::default();
        let msg = AdmiraltyToShip::GameOver {
            round: 9,
            reason: EndReason::Sunk,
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
