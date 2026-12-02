//! Translation: messages -> `info_for_the_ship`
//!
//! All the things that comes from rivals are checked here,
//! before going into Knowledge

use std::collections::{BTreeMap, BTreeSet};

use contractors::clues::Clue;
use contractors::geometry::{DefaultMap, Map};
use contractors::shared::{Params, Round, Seed, ShipId, TurnToken};
use protocol::{AdmiraltyToShip, Delivered, Event, Rejection, ShipStatus, ShipToAdmiralty, ShipView};

use crate::memory::{Knowledge, UntrustedClue};
use crate::strategy::Decision;

// the ship messages from admirality
pub type Inbound = AdmiraltyToShip<DefaultMap>;

// Welcome fields to create the initial knowledge
pub(crate) struct WelcomeInfo {
    pub ship: ShipId,
    pub roster: Vec<ShipId>,
    pub params: Params,
    pub map: DefaultMap,
    pub weather_seed: Seed,
}

// builds the initial knoledge from welcome
pub(crate) fn knowledge_from_welcome(w: WelcomeInfo) -> Knowledge {
    Knowledge {
        me: w.ship,
        roster: w.roster,
        params: w.params,
        map: w.map,
        weather_seed: w.weather_seed,
        round: 0,
        position: None,
        hull: w.params.hull_strength,
        moored: false,
        ally: None,
        owned_clues: BTreeSet::new(),
        last_rejections: None,
        untrusted_clues: Vec::new(),
        impossible_clues_from: BTreeMap::new(),
    }
}

// Stores what the ship sees in a rund
pub(crate) fn observe_view(k: &mut Knowledge, round: Round, view: &ShipView) {
    k.round = k.round.max(round);
    match &view.ship_status {
        ShipStatus::Afloat {
            position,
            hull,
            moored,
            ally,
            owned_clues,
        } => {
            k.position = Some(*position);
            k.hull = *hull;
            k.moored = *moored;
            k.ally = *ally;
            k.owned_clues.clone_from(owned_clues);
        }

        ShipStatus::Sunk { .. } => k.hull = 0,
    }
    // TODO(memory): registrare `view.view` (navi in vista) nelle schede dei rivali.
}

// Stores the events when the round ends
pub(crate) fn observe_events(_k: &mut Knowledge, _events: &[Event]) {
    // TODO(memory): alleanze, dichiarazioni, colpi, quando il WG definisce `Event`.
}

// Stores rejections received in RoundResult
pub(crate) fn observe_rejections(k: &mut Knowledge, round: Round, rejected: Vec<Rejection>) {
    if !rejected.is_empty() {
        k.last_rejections = Some((round, rejected));
    }
}

// Stores the letters (sender is trusted, content is not (più problemi possibili))
//
// Cell out of the map are discarted (Clue::holds() could panic)
// We still save them since they are demostrated lies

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
        // TODO(diplomacy): interpretare `letter.text`. MEGLIO DI NO, PARSING POTREBBE CAUSRE PANIC
    }
}

// We evaluate a clue if and only if all the cells are in the map
//  coordinates up to i32::MAX / 2 (DefaultMap implementation)

pub(crate) fn is_safe_clue(map: &DefaultMap, clue: Clue) -> bool {
    match clue {
        Clue::Within { centre, .. } | Clue::Beyond { centre, .. } => map.contains(centre),
        Clue::Nearer { a, b } => map.contains(a) && map.contains(b),
        // Usa solo le coordinate della cella valutata, che è nostra e nella mappa.
        Clue::HalfPlane { .. } => true,
        _ => false,
    }
}

// Mapper: Decision -> ShipToAdmirality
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

    use super::*;

    /// Un mare di sola acqua libera, per i test.
    pub(crate) fn open_sea(radius: u32) -> DefaultMap {
        let cells = Cell { q: 0, r: 0 }.disc(radius).map(|c| (c, Terrain::Clear));
        DefaultMap::try_new(radius, cells).expect("mare aperto valido")
    }

    /// Una vista minima: nave a galla al centro, nessuno in vista.
    pub(crate) fn afloat_view(position: Cell, hull: u32) -> ShipView {
        ShipView {
            view: Vec::new(),
            ship_status: ShipStatus::Afloat {
                position,
                hull,
                moored: false,
                ally: None,
                owned_clues: BTreeSet::new(),
            },
        }
    }

    fn knowledge() -> Knowledge {
        knowledge_from_welcome(WelcomeInfo {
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
    fn view_updates_own_state() {
        let mut k = knowledge();
        let mut view = afloat_view(Cell { q: 2, r: -1 }, 2);
        if let ShipStatus::Afloat { moored, ally, .. } = &mut view.ship_status {
            *moored = true;
            *ally = Some(ShipId(4));
        }
        observe_view(&mut k, 7, &view);
        assert_eq!(k.round, 7);
        assert_eq!(k.position, Some(Cell { q: 2, r: -1 }));
        assert_eq!(k.hull, 2);
        assert!(k.moored);
        assert_eq!(k.ally, Some(ShipId(4)));
    }

    #[test]
    fn empty_rejections_keep_the_previous_ones() {
        let mut k = knowledge();
        observe_rejections(&mut k, 3, vec![Rejection::AgainstTheWind]);
        observe_rejections(&mut k, 4, Vec::new());
        assert_eq!(k.last_rejections, Some((3, vec![Rejection::AgainstTheWind])));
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
