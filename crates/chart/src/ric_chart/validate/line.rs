use crate::contractors::Cell;
use std::iter;

/// Cells crossed by the straight line from `start` to `end`.
///
/// Excludes `start`, includes `end`, and yields cells in order from `start`.
/// When the line runs exactly along an edge, both cells touching that edge are yielded.
/// Yields nothing if `start == end`.
pub fn line(start: Cell, end: Cell) -> impl Iterator<Item = Cell> {
    let distance = start.distance(end);

    // Convert the endpoints and deltas once, not on every step
    let (start_q, start_r) = (f64::from(start.q), f64::from(start.r));
    let delta_q = f64::from(end.q - start.q);
    let delta_r = f64::from(end.r - start.r);
    let len = f64::from(distance);

    (1..=distance).flat_map(move |step| {
        let t = f64::from(step) / len;
        let q = start_q + delta_q * t;
        let r = start_r + delta_r * t;

        // Opposite nudges break ties on either side of an edge
        let cell_a = round_cell(q + 0.000_001, r + 0.000_001);
        let cell_b = round_cell(q - 0.000_001, r - 0.000_001);

        let second = (cell_a.q != cell_b.q || cell_a.r != cell_b.r).then_some(cell_b);
        iter::once(cell_a).chain(second)
    })
}

/// Rounds fractional axial coordinates to the nearest hex.
#[allow(clippy::cast_precision_loss)]
#[allow(clippy::cast_possible_truncation)]
fn round_cell(q: f64, r: f64) -> Cell {
    let s = -q - r;
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());

    // Recompute the component with the largest error so q + r + s == 0
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }

    Cell {
        q: rq as i32,
        r: rr as i32,
    }
}
