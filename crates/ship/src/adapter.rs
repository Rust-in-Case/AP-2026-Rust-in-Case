//! Translate the incoming messages to use them how we need in our ship
//!
//! for messages and views just change here

//! ALL that comes from a rival is controlled here (EVITARE panic a causa di parsing di roba strana e evitare OVERFLOW)

use contractors::clues::Clue;
use contractors::geometry::{DefaultMap, Map};
use contractors::shared::{Round, TurnToken};
use protocol::{Delivered, Event, Rejection, ShipToAdmiralty, ShipView, Welcome};

use crate::memory::{Knowledge, UntrustedClue};
use crate::strategy::Decision;

// The initial knowledge that we get from Welcome
pub(crate) fn knowledge_from_welcome(w: Welcome) -> Knowledge {
    Knowledge {
        me: w.ship,
        roster: w.roster,
        params: w.params,
        map: w.map,
        wind_seed: w.weather_seed,
        last_known_round: 0,
        position: None,
        hull: w.params.hull_strength,
        last_rejection: None,
        untrusted_clues: Vec::new(),
        impossible_clues_from: std::collections::BTreeMap::new(),
    }
}

// Store what the ship see in the a round
pub(crate) fn observe_view(k: &mut Knowledge, round: Round, view: &ShipView) {
    k.last_known_round = k.last_known_round.max(round);
    if let Some(cell) = view.position {
        k.position = Some(cell);
    }
    k.hull = view.hull;
    // TODO(memory): registrare view.visible_ships nelle schede dei rivali.
}

// Store the events at round end
pub(crate) fn observe_events(_k: &mut Knowledge, _events: &[Event]) {
    // TODO(memory): alleanze, dichiarazioni, colpi.
}

// Store the letters that the ship has received (sender is trusted, content is not)

// ! If a Cell is outside the map, it is discarted (Clue::holds panics i think)
// We still save them as demostrated impossible clues
pub(crate) fn observe_inbox(k: &mut Knowledge, inbox: &[Delivered]) {
    for letter in inbox {
        for &clue in &letter.clues {
            if is_safe_clue(&k.map, clue) {
                k.untrusted_clues.push(UntrustedClue {
                    from: letter.from,
                    round: letter.round,
                    clue,
                });
            } else {
                log::info!("indizio impossibile da {:?} scartato", letter.from);
                k.record_impossible_clue(letter.from);
            }
        }
        // TODO(diplomacy): interpretare `letter.text`. NON CREDO CHE SERVA
    }
}

// Is safe to evaluate a clue if all the cells are inside the map
//
// The cells have coordinates in `i32::MAX / 2`, this because of DefaultMap implementation

pub(crate) fn is_safe_clue(map: &DefaultMap, clue: Clue) -> bool {
    match clue {
        Clue::Within { centre, .. } | Clue::Beyond { centre, .. } => map.contains(centre),
        Clue::Nearer { a, b } => map.contains(a) && map.contains(b),
        // it is sure that is in the map
        Clue::HalfPlane { .. } => true,
        _ => false,
    }
}

// Store the last rejection
pub(crate) fn observe_rejection(k: &mut Knowledge, round: Round, reason: Rejection) {
    k.last_rejection = Some((round, reason));
}

// from Decision to ShipToAdmirality
pub(crate) fn submit(round: Round, token: TurnToken, decision: Decision) -> ShipToAdmiralty {
    ShipToAdmiralty::Submit {
        round,
        token,
        action: decision.action,
        outbox: decision.outbox,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use contractors::clues::{Axis, Bound};
    use contractors::geometry::{Cell, Terrain};
    use contractors::shared::{Params, ShipId};

    use super::*;

    /// Un mare di sola acqua libera, per i test.
    pub(crate) fn open_sea(radius: u32) -> DefaultMap {
        let cells = Cell { q: 0, r: 0 }.disc(radius).map(|c| (c, Terrain::Clear));
        DefaultMap::try_new(radius, cells).expect("mare aperto valido")
    }

    fn knowledge() -> Knowledge {
        knowledge_from_welcome(Welcome {
            ship: ShipId(0),
            roster: ShipId::ALL.to_vec(),
            params: Params::default(),
            map: open_sea(12),
            weather_seed: 1,
        })
    }

    fn letter(from: u8, clues: Vec<Clue>) -> Delivered {
        Delivered {
            round: 4,
            from: ShipId(from),
            clues,
            text: String::new(),
        }
    }

    #[test]
    fn clues_inside_the_map_are_safe() {
        let map = open_sea(12);
        let inside = Cell { q: 3, r: -2 };
        assert!(is_safe_clue(
            &map,
            Clue::Within {
                centre: inside,
                radius: 4
            }
        ));
        assert!(is_safe_clue(
            &map,
            Clue::Beyond {
                centre: inside,
                radius: 1
            }
        ));
        assert!(is_safe_clue(
            &map,
            Clue::Nearer {
                a: inside,
                b: Cell { q: 0, r: 0 }
            }
        ));
        let half = Clue::HalfPlane {
            axis: Axis::S,
            bound: Bound::AtLeast(i32::MIN),
        };
        assert!(is_safe_clue(&map, half));
    }

    #[test]
    fn clues_with_extreme_cells_are_rejected() {
        let map = open_sea(12);
        let evil = Cell { q: i32::MIN, r: 0 };
        assert!(!is_safe_clue(
            &map,
            Clue::Within {
                centre: evil,
                radius: 3
            }
        ));
        assert!(!is_safe_clue(
            &map,
            Clue::Nearer {
                a: Cell { q: 0, r: 0 },
                b: evil
            }
        ));
        assert!(!is_safe_clue(
            &map,
            Clue::Beyond {
                centre: Cell { q: 13, r: 0 },
                radius: 0
            }
        ));
    }

    #[test]
    fn inbox_keeps_good_clues_and_counts_impossible_ones() {
        let mut k = knowledge();
        let good = Clue::Within {
            centre: Cell { q: 1, r: 1 },
            radius: 5,
        };
        let evil = Clue::Within {
            centre: Cell { q: i32::MIN, r: 0 },
            radius: 5,
        };
        observe_inbox(&mut k, &[letter(3, vec![good, evil, evil])]);

        assert_eq!(k.untrusted_clues.len(), 1);
        assert_eq!(k.untrusted_clues[0].from, ShipId(3));
        assert_eq!(k.impossible_clues_from.get(&ShipId(3)), Some(&2));
        // Tutto ciò che è stato tenuto si può valutare senza panic.
        for u in &k.untrusted_clues {
            let _ = u.clue.holds(Cell { q: 0, r: 0 });
        }
    }
}
