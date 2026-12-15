use contractors::clues::Clue;
use contractors::geometry::{Cell, Direction};
use contractors::shared::Round;
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// Chart-side state of one ship.
///
/// Ordered by full-strength clues, then by total clues learnt.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipInfo {
    hull: u32,
    pub(super) position: Cell,
    clues: BTreeSet<Clue>,
    full_clues: u8,
    sunken: Option<Round>,
}

impl ShipInfo {
    /// Afloat ship at `position` with `hull` points and no clues
    pub fn new(hull: u32, position: Cell) -> Self {
        Self {
            hull,
            position,
            clues: BTreeSet::new(),
            full_clues: 0,
            sunken: None,
        }
    }

    /// Whether the hull is above `0`
    pub fn ship_alive(&self) -> bool {
        self.hull > 0
    }

    /// Removes `amount` hull points, stopping at `0`.
    /// Records `round` as the sinking round when the hull reaches `0`.
    pub fn damage(&mut self, amount: u32, round: Round) {
        self.hull = self.hull.saturating_sub(amount);

        if self.hull == 0 {
            self.sunken = Some(round);
        }
    }

    /// Calculates the direction between the ship position and another [`Cell`]
    ///
    /// Returns a `Some(Direction)` or `None` if the cell is the same
    #[allow(clippy::cast_possible_truncation)]
    #[allow(clippy::cast_sign_loss)]
    pub fn direction(&self, other: Cell) -> Option<Direction> {
        let dq = f64::from(other.q - self.position.q);
        let dr = f64::from(other.r - self.position.r);

        if dq == 0.0 && dr == 0.0 {
            return None;
        }

        // Pointy-top hex basis in screen space (+x right, +y down):
        // East (1, 0)      -> (sqrt(3),  0)     -> 0 deg
        // SouthEast (0, 1) -> (sqrt(3)/2, 1.5)  -> 60 deg
        let x = 3.0_f64.sqrt() * (dq + dr * 0.5);
        let y = 1.5 * dr;

        let angle_deg = y.atan2(x).to_degrees().rem_euclid(360.0);
        let sector = ((angle_deg + 30.0) / 60.0).floor() as usize % 6;

        Some(match sector {
            1 => Direction::SouthEast,
            2 => Direction::SouthWest,
            3 => Direction::West,
            4 => Direction::NorthWest,
            5 => Direction::NorthEast,
            _ => Direction::East,
        })
    }

    /// Remaining hull points; `0` means the ship has sunk
    pub fn hull(&self) -> u32 {
        self.hull
    }

    /// Adds `clue` to the known clues. Counts it as full strength if `full`,
    /// even when the clue was already known.
    pub fn clue_learn(&mut self, clue: Clue, full: bool) {
        self.clues.insert(clue);

        if full {
            self.full_clues += 1;
        }
    }

    /// Copy of the clues the ship knows
    pub fn clues(&self) -> BTreeSet<Clue> {
        self.clues.clone()
    }

    /// Number of full-strength clues learnt
    pub fn full_clues(&self) -> u8 {
        self.full_clues
    }

    /// Round the ship sank in, or `None` if afloat
    pub fn sunken(&self) -> Option<u32> {
        self.sunken
    }
}

impl PartialOrd for ShipInfo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let order = self.full_clues.cmp(&other.full_clues);

        match order {
            Ordering::Equal => Some(self.clues.len().cmp(&other.clues.len())),
            _ => Some(order),
        }
    }
}
