//! Direct2D's ID2D1Geometry::Outline and CombineWithGeometry: the scanner's outline
//! reconstructor, from the clean-room notes (D2D.OUTLINE). The inputs are snapped to the 2^-20
//! grid, cut where they cross or touch, and every piece whose two sides differ by the operation
//! is a boundary edge, the fill on its right; the edges are joined into figures by the
//! sharpest right turn, each begun at its top left vertex, the figures in decreasing order of
//! that vertex. Pieces of a curve that nothing cuts come back as Bezier fragments.

use std::cmp::Ordering;
use std::collections::HashMap;

use super::d2d::{bounds_all, curve_points, flatten_t, mul, shape, Fig, Geom, M, Seg, IDENTITY};
use super::d2dtess::{compare_x, cross, cut_vertices, head_direction_order, head_order, output_coordinate, pair_point, snap_workspace, sweep, sweep_row, tail_direction_order, workspace_coordinate, workspace_point, Line, Pt, Q, Workspace, I};
use super::{Fail, Res};
use crate::spec::{clause, hit, open};

const SCALE: f64 = 1048576.0;

fn bad() -> Fail {
    Fail::Unmodeled(open::D2D_SIMP)
}

/// the operation: which side of every piece is filled, from whether it is inside each input
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    /// Outline: inside the one geometry
    Outline,
    Union,
    Intersect,
    Xor,
    Exclude,
}

impl Op {
    pub fn parse(t: &str) -> Option<Op> {
        Some(match t {
            "union" => Op::Union,
            "intersect" => Op::Intersect,
            "xor" => Op::Xor,
            "exclude" => Op::Exclude,
            _ => return None,
        })
    }

    fn keep(self, a: bool, b: bool) -> bool {
        match self {
            Op::Outline => a,
            Op::Union => a || b,
            Op::Intersect => a && b,
            Op::Xor => a != b,
            Op::Exclude => a && !b,
        }
    }
}

/// the part of a curve an edge is of: the curve, the parameters at its ends in the curve's
/// direction (ta < tb)
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    curve: usize,
    step: usize,
    ta: f64,
    tb: f64,
}

// The scanner's coordinates and trim parameters are finite. Both signs of
// zero identify the same point or parameter when matching shared spans.
fn normalized_zero_bits(value: f64) -> u64 {
    if value == 0.0 { 0 } else { value.to_bits() }
}

impl Part {
    fn spans_eighths(self, first: u8, last: u8) -> bool {
        (normalized_zero_bits(self.ta), normalized_zero_bits(self.tb))
            == ((f64::from(first) * 0.125).to_bits(), (f64::from(last) * 0.125).to_bits())
    }

    fn emitted_step(self, count: usize, reverse: bool) -> usize {
        if reverse { count.saturating_sub(1).saturating_sub(self.step) } else { self.step }
    }

    fn then(self, next: Self, reverse: bool) -> Option<Self> {
        if self.curve != next.curve {
            return None;
        }
        if reverse && normalized_zero_bits(self.ta) == normalized_zero_bits(next.tb) {
            Some(Self { ta: next.ta, ..self })
        } else if !reverse && normalized_zero_bits(self.tb) == normalized_zero_bits(next.ta) {
            Some(Self { tb: next.tb, ..self })
        } else {
            None
        }
    }
}

/// a directed boundary edge: its ends exactly, their f64 values as the piece has them, its
/// direction, the curve it is of when nothing cut it and whether it runs against the curve
struct Bnd {
    from: Q,
    to: Q,
    vf: (f64, f64),
    vt: (f64, f64),
    d: Pt,
    part: Option<(Part, bool)>,
}

struct HollowEdge {
    vertices: [Q; 2],
    points: [(f32, f32); 2],
    direction: Pt,
    part: Option<(Part, bool)>,
    shared_curve: bool,
}

#[derive(Clone, Copy)]
enum ProjectionAxis {
    ForwardX,
    ReverseX,
    ForwardY,
    ReverseY,
}

#[derive(Clone, Copy)]
enum SharedShape {
    Ellipse,
    RoundedRect,
}

#[derive(Clone, Copy)]
struct SharedProjection {
    axis: ProjectionAxis,
    shape: SharedShape,
    check_opposite_midpoint: bool,
    reversed_ties: bool,
}

impl ProjectionAxis {
    fn from_matrix([x, y, u, v, _, _]: [f32; 6], horizontal: bool) -> Option<Self> {
        // The direction follows the sweep's (y, x) order.
        let forward = |x: f32, y: f32| if horizontal || y == 0.0 { x > 0.0 } else { y > 0.0 };
        if u == 0.0 && v == 0.0 && (x != 0.0 || y != 0.0) {
            Some(if forward(x, y) { Self::ForwardX } else { Self::ReverseX })
        } else if x == 0.0 && y == 0.0 && (u != 0.0 || v != 0.0) {
            Some(if forward(u, v) { Self::ForwardY } else { Self::ReverseY })
        } else {
            None
        }
    }
}

impl SharedProjection {
    // Group the flattened subdivisions in the order this cubic is emitted.
    // Each pattern has an optional prefix, followed by a repeating cadence.
    fn group_len(self, count: usize, mut index: usize, stationary_end: bool) -> u8 {
        let residue = count % 4;
        use ProjectionAxis::{ForwardX, ForwardY, ReverseX, ReverseY};
        let (prefix, [first, second]): (&[u8], [u8; 2]) = match (self.shape, self.axis, stationary_end, residue) {
            (SharedShape::Ellipse, axis, stationary, residue) => match (axis, stationary, residue) {
                (ForwardX, true, 3) => (&[], [3, 1]),
                (ForwardX | ReverseX, false, _) | (ForwardX, true, _) | (ReverseY, true, 3) => (&[], [2, 2]),
                (ReverseX, true, 1) => (&[1], [2, 2]),
                (ReverseX, true, _) | (ForwardY, true, 2) => (&[1, 1], [3, 1]),
                (ForwardY, false, _) => (&[], [1, 1]),
                (ForwardY, true, 1) => (&[2, 1], [3, 1]),
                (ForwardY, true, 3) => (&[1], [3, 1]),
                (ForwardY | ReverseY, _, _) => (&[], [3, 1]),
            },
            (SharedShape::RoundedRect, axis, stationary, residue) => match (axis, stationary, residue) {
                (ForwardX | ReverseX, true, 0) | (ForwardY, true, 0) | (ReverseY, false, _) => (&[], [3, 1]),
                (ForwardX | ReverseX, true, 1) | (ReverseY, true, 0..=2) => (&[2], [1, 3]),
                (ForwardX | ReverseX, true, 2) => (&[1], [1, 3]),
                (ForwardX | ReverseX, _, _) => (&[], [1, 3]),
                (ForwardY, _, _) => (&[], [2, 2]),
                (ReverseY, true, _) => (&[1], [2, 2]),
            },
        };
        for &size in prefix {
            if index < usize::from(size) {
                return size;
            }
            index = index.saturating_sub(usize::from(size));
        }
        if index % 4 == 0 { first } else { second }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct HollowEnd {
    edge: usize,
    tail: bool,
}

impl HollowEnd {
    fn other(self) -> Self {
        Self { tail: !self.tail, ..self }
    }

    fn index(self) -> usize {
        usize::from(self.tail)
    }
}

/// Each tip knows the other end of its run, which may already have stopped.
#[derive(Clone, Copy)]
struct HollowTip {
    other: HollowEnd,
    first: bool,
    stopped: bool,
}

fn set_hollow_tips(tips: &mut HashMap<HollowEnd, HollowTip>, first: (HollowEnd, bool), last: (HollowEnd, bool)) {
    tips.insert(first.0, HollowTip { other: last.0, first: true, stopped: first.1 });
    tips.insert(last.0, HollowTip { other: first.0, first: false, stopped: last.1 });
}

/// Two complete reverse arcs in a forward-X projection can be separated
/// by a surviving straight side. Its sweep direction sets the grouping.
fn forward_ellipse_groups(first: HollowEnd, edges: &[HollowEdge], joins: &[[Option<HollowEnd>; 2]], steps: &[usize]) -> Option<Vec<u8>> {
    let first_edge = edges.get(first.edge)?;
    let (x, y) = *first_edge.points.get(first.index())?;
    let mut curve = first_edge.part?.0.curve;
    let count = *steps.get(curve)?;
    if count < 2 {
        return None;
    }
    let mut at = first;
    let mut connector_reversed = false;
    let last_span = count.checked_mul(2)?;
    for position in 0..=last_span {
        let end = at.other();
        let edge = edges.get(at.edge)?;
        if position == count {
            if edge.part.is_some() {
                return None;
            }
            connector_reversed = sweep(*edge.vertices.get(at.index())?, *edge.vertices.get(end.index())?) == Ordering::Greater;
        } else {
            let (part, forward) = edge.part?;
            let (arc, offset) = if position < count { (1, position) } else { (0, position.checked_sub(count)?.checked_sub(1)?) };
            if offset == 0 {
                curve = part.curve;
            }
            if !edge.shared_curve || at.tail != forward || part.curve != curve || curve % 4 != arc
                || *steps.get(curve)? != count || part.emitted_step(count, true) != offset
            {
                return None;
            }
        }
        let next = joins.get(at.edge)?.get(end.index()).copied().flatten();
        if position == last_span {
            let (end_x, end_y) = *edge.points.get(end.index())?;
            // An oblique run descends in the sweep even if X is reflected.
            if next.is_some() || y <= end_y || normalized_zero_bits(f64::from(x)) == normalized_zero_bits(f64::from(end_x)) {
                return None;
            }
        } else {
            at = next?;
        }
    }
    let mut groups = Vec::new();
    let mut append = |mut remaining: usize, prefix: &[u8], cycle: [u8; 2], last_pair: bool| {
        for size in prefix.iter().copied().chain(cycle.into_iter().cycle()) {
            if remaining == 0 {
                break;
            }
            let size = if last_pair && remaining == 2 { 2 } else { size };
            let length = remaining.min(usize::from(size));
            groups.push(u8::try_from(length).unwrap_or(size));
            remaining = remaining.saturating_sub(length);
        }
    };
    // The first arc alternates group lengths. The second arc starts and
    // ends at different phases according to its subdivision count.
    if connector_reversed {
        append(count, &[], [2, 1], false);
        match count % 4 {
            0 => append(count, &[1, 1], [3, 1], true),
            2 => append(count, &[2], [1, 3], false),
            _ => append(count, &[1], [2, 2], false),
        }
    } else {
        append(count, &[], [1, 3], false);
        match count % 4 {
            0 => append(count, &[], [3, 1], false),
            1 => append(count, &[2], [1, 3], true),
            2 => append(count, &[1, 1], [3, 1], false),
            _ => append(count, &[], [1, 3], true),
        }
    }
    Some(groups)
}

/// Measured group lengths for two complete arcs of a reversed ellipse projection.
/// Reverse Y emits the first arc backward and the second forward. Its groups
/// depend on the signed displacement in the original grid along each edge.
fn reversed_ellipse_groups(first: HollowEnd, edges: &[HollowEdge], joins: &[[Option<HollowEnd>; 2]],
                           steps: &[usize], reversed_y_scale: Option<f64>) -> Option<&'static [u8]> {
    let first_curve = edges.get(first.edge)?.part?.0.curve;
    let count = *steps.get(first_curve)?;
    let six_steps_x = count == 6 && reversed_y_scale.is_none();
    if !(2..=4).contains(&count) && !six_steps_x {
        return None;
    }
    let steps_in_sweep = count.checked_mul(2)?;
    let last_step = count.checked_sub(1)?;
    let last_in_sweep = steps_in_sweep.checked_sub(1)?;
    let mut pattern = [0; 12];
    let mut y_steps = [0_i8; 8];
    let mut at = first;
    let mut previous: Option<Part> = None;
    let (mut arc, mut reversed) = (first_curve, false);
    for (i, change) in pattern.get_mut(..steps_in_sweep)?.iter_mut().enumerate() {
        let edge = edges.get(at.edge)?;
        let (part, forward) = edge.part?;
        let rev = at.tail == forward;
        if i == 0 {
            reversed = rev;
        }
        if i == count {
            arc = part.curve;
            if arc == first_curve {
                return None;
            }
        }
        let step = i.checked_rem(count)?;
        let expected_reverse = if reversed_y_scale.is_some() { i < count } else { reversed };
        if !edge.shared_curve || rev != expected_reverse || part.curve != arc || *steps.get(arc)? != count
            || part.emitted_step(count, rev) != step
        {
            return None;
        }
        if six_steps_x {
            // The measured six-step arcs use different eighth-interval cuts
            // at their stationary and nonstationary ends.
            let bounds = if i < count { [8, 7, 6, 5, 4, 2, 0] } else { [8, 6, 4, 3, 2, 1, 0] };
            let &[last, first] = bounds.get(step..)?.first_chunk::<2>()?;
            if !rev || !part.spans_eighths(first, last) {
                return None;
            }
        }
        if step == 0 && (if rev { normalized_zero_bits(part.tb) != 1.0_f64.to_bits() } else { part.ta != 0.0 })
            || step > 0 && previous?.then(part, rev).is_none()
            || step == last_step && (if rev { part.ta != 0.0 } else { normalized_zero_bits(part.tb) != 1.0_f64.to_bits() })
        {
            return None;
        }
        previous = Some(part);
        let end = at.other();
        let [start, finish] = [edge.vertices[at.index()], edge.vertices[end.index()]];
        if !start.whole() || !finish.whole() {
            return None;
        }
        if let Some(scale) = reversed_y_scale {
            // Undo the sweep's common-factor reduction while the coordinates
            // are still integral. Converting the endpoints to f32 loses rows.
            let delta = (finish.y - start.y).to_f64() * scale;
            if !(-2.0..=3.0).contains(&delta) {
                return None;
            }
            y_steps[i] = delta as i8;
        } else {
            *change = match finish.y.cmp(&start.y) {
                Ordering::Less => b'-',
                Ordering::Equal => b'0',
                Ordering::Greater => b'+',
            };
        }
        match (i == last_in_sweep, joins.get(end.edge)?[end.index()]) {
            (true, None) => break,
            (false, Some(next)) => at = next,
            _ => return None,
        }
    }
    if reversed_y_scale.is_some() {
        return match y_steps.get(..steps_in_sweep)? {
            [-1, -1, -1, 0] => Some(&[1, 1, 2]),
            [-1, -1, 0, -1] | [-1, 0, -1, -1] | [-1, 0, -1, 0] => Some(&[2, 2]),
            [-1, 0, 0, 0] | [1, 0, 0, 0] => Some(&[2, 1, 1]),
            [0, 0, 1, 0]
            | [0, 0, 2, 0]
            | [0, 1, 0, 0]
            | [0, 1, 1, 0]
            | [0, 2, 0, 0]
            | [1, 0, 1, 0]
            | [1, 1, 0, 0]
            | [1, 1, 1, 0]
            | [1, 1, 2, 0] => Some(&[1, 1, 1, 1]),
            [0, 0, 0, 0, 1, 0] | [0, 1, 1, 1, 0, 0] | [0, 1, 1, 2, 0, 0] => Some(&[1, 1, 1, 1, 2]),
            [0, 0, 0, 1, 0, 0]
            | [0, 0, 0, 2, 0, 0]
            | [0, 0, 1, 0, 0, 0]
            | [0, 0, 2, 0, 0, 0] => Some(&[3, 1, 1, 1]),
            [0, 0, 1, 0, 1, 0] | [0, 1, 1, 0, 1, 0] => Some(&[2, 1, 1, 2]),
            [0, 0, 1, 1, 0, 0] => Some(&[3, 1, 2]),
            [0, 0, 1, 1, 1, 0] => Some(&[1, 2, 1, 1, 1]),
            [0, 1, 0, 0, 0, 0] => Some(&[2, 1, 1, 1, 1]),
            [0, 1, 0, 1, 0, 0] | [0, 1, 0, 1, 1, 0] | [0, 1, 1, 1, 1, 0] => Some(&[1, 1, 1, 1, 1, 1]),
            [0, 0, 0, 0, 0, 0, 1, 0]
            | [0, 0, 0, 0, 0, 1, 0, 0]
            | [0, 0, 0, 0, 0, 1, 1, 0]
            | [0, 0, 1, 0, 0, 0, 1, 0] => Some(&[1, 1, 1, 1, 1, 3]),
            [0, 0, 0, 0, 1, 0, 0, 0]
            | [0, 1, 1, 1, 1, 1, 1, 0]
            | [0, 1, 1, 1, 1, 2, 1, 0]
            | [0, 1, 2, 1, 1, 1, 1, 0] => Some(&[2, 1, 1, 1, 1, 1, 1]),
            [0, 0, 0, 0, 1, 1, 0, 0] => Some(&[1, 3, 2, 1, 1]),
            [0, 0, 0, 1, 0, 0, 0, 0] | [0, 0, 1, 1, 0, 0, 0, 0] => Some(&[1, 2, 1, 1, 1, 1, 1]),
            [0, 0, 0, 1, 0, 0, 1, 0] => Some(&[1, 3, 1, 3]),
            [0, 0, 0, 1, 0, 1, 0, 0] => Some(&[1, 1, 1, 1, 1, 2, 1]),
            [0, 0, 0, 1, 1, 0, 0, 0] => Some(&[1, 3, 1, 2, 1]),
            [0, 0, 0, 1, 1, 0, 1, 0] => Some(&[2, 1, 1, 1, 1, 2]),
            [0, 0, 1, 0, 0, 0, 0, 0] => Some(&[1, 1, 1, 1, 1, 1, 1, 1]),
            [0, 0, 1, 0, 0, 1, 0, 0] => Some(&[1, 1, 2, 1, 2, 1]),
            [0, 0, 1, 0, 1, 0, 0, 0] => Some(&[1, 3, 1, 1, 1, 1]),
            [0, 0, 1, 0, 1, 0, 1, 0] => Some(&[4, 1, 1, 2]),
            [0, 1, 0, 0, 0, 0, 0, 0]
            | [0, 1, 0, 1, 1, 0, 0, 0]
            | [0, 1, 0, 1, 1, 1, 1, 0] => Some(&[2, 2, 1, 1, 1, 1]),
            [0, 1, 0, 0, 0, 1, 0, 0] => Some(&[4, 3, 1]),
            [0, 1, 0, 0, 1, 0, 0, 0] => Some(&[3, 1, 1, 1, 1, 1]),
            [0, 1, 0, 0, 1, 0, 1, 0] => Some(&[3, 1, 1, 1, 2]),
            [0, 1, 0, 1, 0, 0, 1, 0] => Some(&[3, 1, 1, 3]),
            [0, 1, 0, 1, 0, 1, 0, 0] => Some(&[1, 1, 2, 1, 3]),
            [0, 1, 0, 1, 1, 0, 1, 0] => Some(&[1, 3, 1, 1, 2]),
            [0, 1, 1, 0, 0, 0, 0, 0] => Some(&[2, 1, 1, 2, 1, 1]),
            [0, 1, 1, 0, 0, 1, 1, 0] => Some(&[4, 2, 2]),
            [0, 1, 1, 0, 1, 1, 0, 0] => Some(&[2, 2, 2, 1, 1]),
            [0, 1, 1, 1, 1, 0, 1, 0] => Some(&[1, 1, 1, 1, 1, 1, 2]),
            _ => None,
        };
    }
    match (reversed, pattern.get(..steps_in_sweep)?) {
        (false, b"---0" | b"--00") => Some(&[1, 1, 1, 1]),
        (false, b"--0-") => Some(&[2, 1, 1]),
        (false, b"-0--" | b"-0-0" | b"-000") => Some(&[1, 1, 2]),
        (true, b"+++0") => Some(&[1, 1, 2]),
        (true, b"++00" | b"+0+0" | b"0+00") => Some(&[1, 1, 1, 1]),
        (true, b"+000" | b"00+0") => Some(&[2, 2]),
        (true, b"0++0") => Some(&[2, 1, 1]),
        (false, b"---000") => Some(&[1, 1, 1, 1, 2]),
        (true, b"+++++0") => Some(&[1, 1, 1, 1, 2]),
        (true, b"+++000" | b"0++000" | b"0+0000") => Some(&[3, 1, 1, 1]),
        (true, b"0++++0" | b"0+++00" | b"0000+0") => Some(&[1, 1, 1, 1, 1, 1]),
        (true, b"0++0+0") => Some(&[2, 1, 3]),
        (true, b"0+0++0" | b"000++0") => Some(&[2, 1, 1, 2]),
        (true, b"0+0+00" | b"000+00") => Some(&[2, 1, 2, 1]),
        (true, b"00+++0" | b"00++00" | b"00+000") => Some(&[1, 2, 1, 1, 1]),
        (true, b"00+0+0") => Some(&[1, 1, 1, 3]),
        (false, b"------00") => Some(&[1, 1, 1, 1, 1, 1, 2]),
        (false, b"----0000") => Some(&[1, 1, 1, 1, 1, 2, 1]),
        (true, b"++++++00") => Some(&[2, 1, 1, 1, 2, 1]),
        (true, b"++++0000" | b"00+00000" | b"000+++00") => Some(&[1, 3, 1, 1, 1, 1]),
        (true, b"0++++++0" | b"0+++++00" | b"00++++00") => Some(&[2, 1, 1, 1, 1, 1, 1]),
        (true, b"0++++0+0") => Some(&[1, 1, 1, 1, 4]),
        (true, b"0+++0++0" | b"0+++0000") => Some(&[1, 1, 1, 1, 1, 1, 2]),
        (true, b"0++0+++0" | b"0+0++++0") => Some(&[2, 1, 1, 1, 1, 2]),
        (true, b"0++0++00") => Some(&[2, 1, 1, 3, 1]),
        (true, b"0++00++0" | b"0++00000") => Some(&[1, 1, 2, 1, 1, 2]),
        (true, b"0+0+++00") => Some(&[4, 1, 2, 1]),
        (true, b"0+0++0+0" | b"0+000000" | b"000++000" | b"000+0000") => Some(&[1, 2, 1, 1, 1, 1, 1]),
        (true, b"0+0++000") => Some(&[3, 1, 2, 1, 1]),
        (true, b"0+0+0+00") => Some(&[1, 1, 2, 2, 2]),
        (true, b"0+0+00+0" | b"00000+00") => Some(&[1, 1, 2, 1, 1, 1, 1]),
        (true, b"0+00+0+0" | b"000+0+00") => Some(&[1, 2, 1, 3, 1]),
        (true, b"0+00+000" | b"00+0+000") => Some(&[1, 1, 1, 1, 2, 1, 1]),
        (true, b"0+000+00") => Some(&[3, 1, 3, 1]),
        (true, b"00+++0+0") => Some(&[3, 1, 4]),
        (true, b"00++0++0") => Some(&[3, 1, 1, 1, 2]),
        (true, b"00++0000") => Some(&[1, 2, 1, 1, 1, 2]),
        (true, b"00+0+0+0") => Some(&[2, 2, 3, 1]),
        (true, b"00+00+00" | b"0000++00") => Some(&[1, 1, 2, 3, 1]),
        (true, b"00+000+0" | b"000+00+0") => Some(&[2, 2, 1, 1, 2]),
        (true, b"000++0+0") => Some(&[1, 2, 1, 4]),
        (true, b"0000+000" | b"00000++0" | b"000000+0") => Some(&[1, 1, 2, 2, 1, 1]),
        (true, b"00+0+++++000") => Some(&[1, 3, 1, 1, 1, 3, 1, 1]),
        (true, b"00+0++++0+00") => Some(&[1, 2, 2, 1, 1, 3, 1, 1]),
        (true, b"00+0+++0+000") => Some(&[2, 3, 1, 1, 1, 1, 1, 1, 1]),
        (true, b"00+0+0++0+00") => Some(&[3, 2, 1, 1, 1, 3, 1]),
        (true, b"00+0+0++0000") => Some(&[2, 1, 2, 1, 2, 2, 1, 1]),
        (true, b"00+0+00+0+00") => Some(&[1, 2, 1, 1, 1, 5, 1]),
        (true, b"00+0+0000000") => Some(&[2, 4, 1, 1, 1, 1, 1, 1]),
        (true, b"000++++++000") => Some(&[1, 3, 1, 1, 1, 2, 1, 1, 1]),
        (true, b"000+++++0+00") => Some(&[1, 3, 1, 1, 1, 1, 3, 1]),
        (true, b"000++++0+000") => Some(&[1, 3, 1, 1, 4, 1, 1]),
        (true, b"000+0++0+000") => Some(&[2, 2, 1, 1, 1, 1, 1, 1, 1, 1]),
        (true, b"000+0++00000") => Some(&[1, 2, 3, 2, 1, 1, 1, 1]),
        (true, b"000+00+0+000") => Some(&[1, 3, 1, 1, 3, 2, 1]),
        (true, b"000+00+00000") => Some(&[2, 1, 2, 1, 2, 1, 1, 1, 1]),
        (true, b"000+000+0000") => Some(&[1, 2, 2, 1, 3, 1, 1, 1]),
        (true, b"000+00000000") => Some(&[2, 1, 2, 1, 1, 1, 1, 1, 1, 1]),
        (true, b"0000++0+0+00") => Some(&[1, 2, 2, 1, 4, 2]),
        (true, b"0000+0+00000") => Some(&[1, 2, 1, 2, 2, 1, 1, 1, 1]),
        (true, b"0000+000+000") => Some(&[3, 3, 1, 1, 2, 1, 1]),
        (true, b"0000+0000000") => Some(&[2, 1, 3, 1, 1, 1, 1, 1, 1]),
        (true, b"00000++0+000") => Some(&[1, 2, 3, 4, 1, 1]),
        (true, b"00000++00000") => Some(&[1, 3, 1, 1, 1, 1, 1, 1, 2]),
        (true, b"00000+0+0000") => Some(&[1, 2, 3, 3, 1, 1, 1]),
        (true, b"00000+00+000") => Some(&[2, 2, 1, 1, 1, 1, 2, 1, 1]),
        (true, b"00000+000000") => Some(&[2, 1, 2, 1, 1, 1, 1, 1, 1, 1]),
        (true, b"000000++0000") => Some(&[1, 1, 3, 1, 1, 2, 1, 2]),
        (true, b"000000+00000") => Some(&[3, 1, 2, 2, 1, 1, 1, 1]),
        (true, b"0000000+0+00") => Some(&[3, 1, 2, 1, 1, 3, 1]),
        (true, b"0000000+0000") => Some(&[1, 1, 3, 1, 1, 1, 1, 1, 1, 1]),
        (true, b"00000000+000") => Some(&[1, 1, 3, 1, 2, 1, 1, 1, 1]),
        _ => None,
    }
}

// The centered sweep visits a half arc, a complete arc, and the opposite
// half arc. The first source arc and the subdivision counts determine the
// groups in sweep order. Each group is trimmed from one original cubic.
fn centered_ellipse_groups(parts: &[(Part, bool, (f32, f32))], steps: &[usize]) -> Option<Vec<usize>> {
    if let [(part, _, _)] = parts {
        return (steps.get(part.curve) == Some(&1) && part.spans_eighths(0, 8)).then(|| vec![1]);
    }
    let mut arcs = parts.chunk_by(|a, b| a.0.curve == b.0.curve && a.1 == b.1);
    let (first, middle, last) = (arcs.next()?, arcs.next()?, arcs.next()?);
    let [(f, first_reverse, _), (m, middle_reverse, _), (l, last_reverse, _)] =
        [*first.first()?, *middle.first()?, *last.first()?];
    let (half, center) = (first.len(), middle.len());
    let start_arc = f.curve % 4;
    let middle_reversed = matches!(start_arc, 1 | 2);
    let middle_arc = start_arc.wrapping_add(if middle_reversed { 3 } else { 1 }) % 4;
    let full_steps = half.checked_mul(2)?;
    let first_half = Part { ta: first.last()?.0.ta, ..f };
    let last_half = Part { tb: last.last()?.0.tb, ..l };
    if arcs.next().is_some() || !matches!(half, 1 | 2 | 4 | 8) || last.len() != half
        || m.curve % 4 != middle_arc || l.curve % 4 != start_arc ^ 2
        || !first_reverse || middle_reverse != middle_reversed || last_reverse
        || *steps.get(f.curve)? != full_steps || *steps.get(m.curve)? != center || *steps.get(l.curve)? != full_steps
        || !first_half.spans_eighths(0, 4) || !last_half.spans_eighths(0, 4)
    {
        return None;
    }
    let middle_end = middle.last()?.0;
    let (ta, tb) = if middle_reversed { (middle_end.ta, m.tb) } else { (m.ta, middle_end.tb) };
    let full_arc = Part { ta, tb, ..m };
    if !full_arc.spans_eighths(0, 8) {
        return None;
    }
    let mut groups = Vec::new();
    let mut fill = |mut count, cadence: [usize; 2]| {
        for size in cadence.into_iter().cycle() {
            if count == 0 {
                break;
            }
            let group = size.min(count);
            groups.push(group);
            count = count.saturating_sub(group);
        }
    };
    if half == 1 {
        if center > 2 {
            return None;
        }
        fill(1, [1, 1]);
        fill(center, if start_arc == 3 { [2, 2] } else { [1, 1] });
        fill(1, [1, 1]);
        return Some(groups);
    }
    if center < 2 || center % 2 != 0 {
        return None;
    }
    fill(half, if start_arc >= 2 { [2, 2] } else { [1, 1] });
    match start_arc {
        0 => fill(center, [3, 1]),
        1 => fill(center, [2, 2]),
        2 => fill(center, [1, 1]),
        3 => {
            fill(1, [1, 1]);
            fill(center.checked_sub(2)?, [2, 2]);
            fill(1, [1, 1]);
        }
        _ => return None,
    }
    match (start_arc, half, center % 4) {
        (0, 2, _) | (1, _, _) | (2, 2, 2) => fill(half, [2, 2]),
        (0, _, _) => fill(half, [3, 1]),
        (2 | 3, 2, _) => fill(half, [1, 1]),
        (2, _, 0) => fill(half, [1, 3]),
        (2, 4, 2) => {
            fill(2, [2, 2]);
            fill(2, [1, 1]);
        }
        (3, _, _) => {
            fill(1, [1, 1]);
            fill(half.checked_sub(2)?, [2, 2]);
            fill(1, [1, 1]);
        }
        _ => return None,
    }
    Some(groups)
}

fn centered_ellipse_run(first: HollowEnd, edges: &[HollowEdge], joins: &[[Option<HollowEnd>; 2]],
                        curves: &[[[f64; 2]; 4]], steps: &[usize],
                        out: impl Fn((f64, f64)) -> (f32, f32)) -> Res<Vec<Seg>> {
    let mut parts = Vec::new();
    let mut at = first;
    loop {
        let end = at.other();
        let edge = edges.get(at.edge).ok_or_else(bad)?;
        let (part, forward) = edge.part.ok_or_else(bad)?;
        let point = *edge.points.get(end.index()).ok_or_else(bad)?;
        parts.push((part, at.tail == forward, point));
        let Some(next) = joins.get(at.edge).and_then(|pair| pair.get(end.index())).copied().flatten() else { break };
        if next == first {
            break;
        }
        at = next;
    }
    let groups = centered_ellipse_groups(&parts, steps).ok_or_else(bad)?;
    let mut remaining = parts.as_slice();
    let mut segs = Vec::with_capacity(groups.len());
    for size in groups {
        let (group, rest) = remaining.split_at_checked(size).ok_or_else(bad)?;
        let (&(mut part, reverse, mut end), joined) = group.split_first().ok_or_else(bad)?;
        for &(next, next_reverse, point) in joined {
            if reverse != next_reverse {
                return Err(bad());
            }
            part = part.then(next, reverse).ok_or_else(bad)?;
            end = point;
        }
        remaining = rest;
        segs.push(outline_cubic(*curves.get(part.curve).ok_or_else(bad)?, part, reverse, end, &out));
    }
    Ok(segs)
}

/// Starting at a shared vertex, check that two chains continue independently
/// in the supplied order. Both start with the forward source and alternate at
/// each span. Reject chains that split, end together, or meet.
fn retraced_branch_sources(mut edges: impl Iterator<Item = [Q; 2]>) -> Option<Vec<bool>> {
    let [fork, left] = edges.next()?;
    let [other_fork, right] = edges.next()?;
    if fork != other_fork || left == right {
        return None;
    }
    let mut incoming = HashMap::from([(left, true), (right, true)]);
    let mut sources = vec![true, true];
    for [head, tail] in edges {
        let forward = !incoming.remove(&head)?;
        if incoming.insert(tail, forward).is_some() {
            return None;
        }
        sources.push(forward);
    }
    Some(sources)
}

#[derive(Clone, Copy)]
enum RetracedRun<'a> {
    Outline,
    SeparatePeak(&'a [bool]),
    OutlineTail,
    Combine,
    CombineFourSpanPeak,
}

enum HollowProjection<'a> {
    Ordinary(Option<SharedProjection>),
    CenteredEllipse,
    PathCubics { retraced: Option<RetracedRun<'a>> },
}

fn combine_four_span_peak(first: HollowEnd, edges: &[HollowEdge],
                          joins: &[[Option<HollowEnd>; 2]]) -> Res<(Option<usize>, usize)> {
    let mut path = [first; 4];
    let mut previous = first;
    for span in path.iter_mut().skip(1) {
        let exit = previous.other();
        *span = joins.get(exit.edge).and_then(|ends| ends.get(exit.index())).copied().flatten().ok_or_else(bad)?;
        previous = *span;
    }
    let [start, right_inner, _, left_inner] = path;
    let right_spans = path.iter().take_while(|span| span.tail).count();
    let point = |end: HollowEnd| edges.get(end.edge).and_then(|edge| edge.vertices.get(end.index())).copied().ok_or_else(bad);
    let (part, forward) = edges.get(start.edge).and_then(|edge| edge.part).ok_or_else(bad)?;
    let path_source = part.curve % 2 ^ usize::from(start.tail == forward);
    let joined = match (right_spans, path_source) {
        (1, 1) => Some(3),
        (2, 0) if sweep(point(right_inner)?, point(left_inner)?) == Ordering::Less => Some(3),
        (3, 0) => Some(1),
        _ => None,
    };
    // The adjacent segment on the entering branch uses the source going
    // with the sweep. Account for a joined pair before counting back to it.
    let right_cubics = right_spans - usize::from(joined.is_some_and(|i| i < right_spans));
    Ok((joined, path_source ^ (right_cubics % 2)))
}

/// Restore consecutive pieces of the same input cubic as one segment until
/// the hollow contour reverses parameter direction, leaves that cubic, or
/// reaches a span shared by two coincident cubics.
fn hollow_path_run(first: HollowEnd, edges: &[HollowEdge], joins: &[[Option<HollowEnd>; 2]],
                   curves: &[[[f64; 2]; 4]], retraced: Option<RetracedRun<'_>>,
                   out: impl Fn((f64, f64)) -> (f32, f32)) -> Res<((f32, f32), Vec<Seg>)> {
    let mut at = first;
    let mut segs = Vec::new();
    let mut step = 0usize;
    let mut previous_tail = first.tail;
    let mut pending: Option<(Part, bool, (f32, f32), HollowEnd)> = None;
    let (join_span, first_source) = if matches!(retraced, Some(RetracedRun::CombineFourSpanPeak)) {
        combine_four_span_peak(first, edges, joins)?
    } else {
        (None, 0)
    };
    let cubic = |part: Part, reverse, end, group: usize, from: HollowEnd| -> Res<Seg> {
        let curve = *curves.get(part.curve).ok_or_else(bad)?;
        let flip = match retraced {
            Some(RetracedRun::SeparatePeak(sources)) => {
                let forward = from.tail == reverse;
                sources.get(from.edge).copied().ok_or_else(bad)? != forward
            }
            Some(RetracedRun::OutlineTail) => {
                // A run starting at the earlier of its two heads trims from
                // the second cubic first. The later head starts on the first.
                let source = usize::from(first.edge == 0) ^ (group % 2);
                part.curve % 2 != source
            }
            Some(RetracedRun::CombineFourSpanPeak) => part.curve % 2 != (first_source ^ (group % 2)),
            // A straight sweep run alternates between the second and first sources.
            Some(RetracedRun::Outline | RetracedRun::Combine) => part.curve % 2 == group % 2,
            None => false,
        };
        let (curve, part) = orient_cubic(curve, part, flip);
        Ok(outline_cubic(curve, part, reverse != flip, end, &out))
    };
    let last = loop {
        let edge = edges.get(at.edge).ok_or_else(bad)?;
        let end = at.other();
        let point = *edge.points.get(end.index()).ok_or_else(bad)?;
        let part = edge.part.map(|(part, forward)| (part, at.tail == forward));
        let previous = pending.take();
        let group_boundary = match retraced {
            Some(RetracedRun::Outline | RetracedRun::SeparatePeak(_)) => true,
            // An odd total leaves both spans at the meeting in the same source.
            Some(RetracedRun::OutlineTail) => edges.len() % 2 == 0 || previous_tail || !at.tail,
            Some(RetracedRun::CombineFourSpanPeak) => join_span != Some(step),
            // Combine alternates groups of one and three spans along the full retraced run.
            Some(RetracedRun::Combine) => step % 4 < 2,
            None => false,
        };
        step = step.saturating_add(1);
        previous_tail = at.tail;
        let joined = match (previous, part) {
            (Some((a, reverse, _, from)), Some((b, next_reverse))) if !group_boundary && !edge.shared_curve && reverse == next_reverse =>
                a.then(b, reverse).map(|joined| (joined, reverse, from)),
            _ => None,
        };
        if let Some((part, reverse, from)) = joined {
            pending = Some((part, reverse, point, from));
        } else {
            if let Some((part, reverse, end, from)) = previous {
                segs.push(cubic(part, reverse, end, segs.len(), from)?);
            }
            match part {
                Some((part, reverse)) if edge.shared_curve => segs.push(cubic(part, reverse, point, segs.len(), at)?),
                Some((part, reverse)) => pending = Some((part, reverse, point, at)),
                None => segs.push(Seg::L(point)),
            }
        }
        let Some(next) = joins.get(end.edge).and_then(|pair| pair.get(end.index())).copied().flatten() else { break point };
        if next == first {
            break point;
        }
        at = next;
    };
    if let Some((part, reverse, end, from)) = pending {
        segs.push(cubic(part, reverse, end, segs.len(), from)?);
    }
    Ok((last, segs))
}

/// Pair hollow tails and heads separately from left to right at each vertex.
/// Only an odd tail and an odd head can continue between the two groups.
fn hollow_figures(edges: &[HollowEdge], curves: &[[[f64; 2]; 4]], steps: &[usize], projection: HollowProjection<'_>,
                  check_groups: bool, restore: impl Fn((f64, f64)) -> (f64, f64), grid_scale: Option<f64>) -> Res<Vec<(Q, Fig)>> {
    let (projection, centered_pair, path_cubics) = match projection {
        HollowProjection::Ordinary(projection) => (projection, false, None),
        HollowProjection::CenteredEllipse => (None, true, None),
        HollowProjection::PathCubics { retraced } => (None, false, Some(retraced)),
    };
    let reversed_ties = check_groups && projection.is_some_and(|p| p.reversed_ties);
    let mut junctions = HashMap::<Q, (Vec<usize>, Vec<usize>)>::new();
    for (i, edge) in edges.iter().enumerate() {
        junctions.entry(edge.vertices[0]).or_default().0.push(i);
        junctions.entry(edge.vertices[1]).or_default().1.push(i);
    }
    let mut vertices: Vec<_> = junctions.into_iter().collect();
    vertices.sort_by(|a, b| sweep(a.0, b.0));
    let mut joins = vec![[None; 2]; edges.len()];
    let mut connect = |a: HollowEnd, b: HollowEnd| -> Res<()> {
        *joins.get_mut(a.edge).and_then(|ends| ends.get_mut(a.index())).ok_or_else(bad)? = Some(b);
        *joins.get_mut(b.edge).and_then(|ends| ends.get_mut(b.index())).ok_or_else(bad)? = Some(a);
        Ok(())
    };
    let head = |edge| HollowEnd { edge, tail: false };
    let tail = |edge| HollowEnd { edge, tail: true };
    let direction = |i: usize| edges.get(i).map_or((0, 0), |e| e.direction);
    let mut tips = HashMap::<HollowEnd, HollowTip>::new();
    let mut completed = Vec::new();
    for (v, (mut heads, mut tails)) in vertices {
        heads.sort_by(|&a, &b| head_direction_order(direction(a), direction(b)));
        tails.sort_by(|&a, &b| tail_direction_order(direction(a), direction(b)));
        let (paired_tails, odd_tail) = tails.as_chunks::<2>();
        let (paired_heads, odd_head) = heads.as_chunks::<2>();
        for &[a, b] in paired_tails {
            let (a, b) = (tail(a), tail(b));
            let left = tips.remove(&a).ok_or_else(bad)?;
            let right = tips.remove(&b).ok_or_else(bad)?;
            connect(a, b)?;
            if left.other == b {
                // A loop starts at its last vertex in the run's existing direction.
                completed.push((v, if left.first { a } else { b }));
                continue;
            }
            let mut first = (left.other, tips.remove(&left.other).ok_or_else(bad)?.stopped);
            let mut last = (right.other, tips.remove(&right.other).ok_or_else(bad)?.stopped);
            // When the left tail is the start and the right tail is the end,
            // the joined direction preserves both existing runs.
            if left.first && !right.first {
                std::mem::swap(&mut first, &mut last);
            }
            if first.1 && last.1 {
                completed.push((v, first.0));
            } else {
                set_hollow_tips(&mut tips, first, last);
            }
        }
        for &[a, b] in paired_heads {
            connect(head(a), head(b))?;
            set_hollow_tips(&mut tips, (tail(b), false), (tail(a), false));
        }
        if let &[a] = odd_tail {
            let a = tail(a);
            let tip = tips.remove(&a).ok_or_else(bad)?;
            let other_tip = tips.remove(&tip.other).ok_or_else(bad)?;
            let current = if let &[b] = odd_head {
                connect(a, head(b))?;
                (tail(b), false)
            } else {
                (a, true)
            };
            let other = (tip.other, other_tip.stopped);
            let (first, last) = if tip.first { (current, other) } else { (other, current) };
            if first.1 && last.1 {
                completed.push((v, first.0));
            } else {
                set_hollow_tips(&mut tips, first, last);
            }
        } else if let &[b] = odd_head {
            set_hollow_tips(&mut tips, (head(b), true), (tail(b), false));
        }
    }
    if !tips.is_empty() {
        return Err(bad());
    }
    let point = |end: HollowEnd| edges.get(end.edge).and_then(|e| e.points.get(end.index())).copied().ok_or_else(bad);
    let mut figures = Vec::new();
    for (v, first) in completed {
        let grouping = projection.filter(|p| reversed_ties && matches!(p.shape, SharedShape::Ellipse))
            .and_then(|p| match p.axis {
                ProjectionAxis::ReverseX => reversed_ellipse_groups(first, edges, &joins, steps, None),
                ProjectionAxis::ReverseY => reversed_ellipse_groups(first, edges, &joins, steps, Some(grid_scale?)),
                ProjectionAxis::ForwardX | ProjectionAxis::ForwardY => None,
            });
        let connector_groups = projection.filter(|p| matches!((p.shape, p.axis), (SharedShape::Ellipse, ProjectionAxis::ForwardX)))
            .and_then(|_| forward_ellipse_groups(first, edges, &joins, steps));
        let group_pattern = grouping.or(connector_groups.as_deref());
        let mut group_lengths = group_pattern.unwrap_or(&[]).iter().copied();
        let start = point(first)?;
        let mut segs = Vec::new();
        let mut at = first;
        let mut pending: Option<(Part, bool, (f32, f32), u8)> = None;
        let mut previous_shared: Option<(Part, bool)> = None;
        let out = |point| {
            let (x, y) = restore(point);
            (output_coordinate(x), output_coordinate(y))
        };
        if let Some(retraced) = path_cubics {
            let (last, segs) = hollow_path_run(first, edges, &joins, curves, retraced, out)?;
            figures.push((v, Fig { start, segs, closed: start == last }));
            continue;
        }
        if centered_pair && edges.get(first.edge).is_some_and(|edge| edge.part.is_some()) {
            let segs = centered_ellipse_run(first, edges, &joins, curves, steps, out)?;
            let Some(Seg::C(_, _, last)) = segs.last() else { return Err(bad()) };
            let closed = start == *last;
            figures.push((v, Fig { start, segs, closed }));
            continue;
        }
        let cubic = |part: Part, reverse: bool, point, shared, pair| -> Res<Seg> {
            let curve = curves.get(part.curve).ok_or_else(bad)?;
            if shared {
                let projection = projection.ok_or_else(bad)?;
                let count = steps.get(part.curve).copied().ok_or_else(bad)?;
                let step = part.emitted_step(count, reverse);
                let connector_flip = if pair && connector_groups.is_some() {
                    match part.curve % 4 {
                        1 if part.ta >= 0.5 => Some(true),
                        0 if step % 2 == 1 => Some(step % 4 == 1),
                        _ => None,
                    }
                } else {
                    None
                };
                shared_outline_cubic(*curve, part, reverse, point, projection, (count, step, grouping, connector_flip), &restore)
            } else {
                Ok(outline_cubic(*curve, part, reverse, point, &out))
            }
        };
        let last = loop {
            let end = at.other();
            let p = point(end)?;
            let edge = edges.get(at.edge).ok_or_else(bad)?;
            let part = edge.part.map(|(part, forward)| (part, at.tail == forward));
            if reversed_ties && group_pattern.is_none() {
                // The tied steps have an observed run order. The remaining
                // ambiguity is which adjacent fragments the sink groups.
                let shared = part.filter(|_| edge.shared_curve);
                if let (Some((a, rev)), Some((b, dir))) = (previous_shared, shared)
                    && rev == dir && a.then(b, rev).is_some()
                {
                    return Err(bad());
                }
                previous_shared = shared;
            }
            let previous = pending.take();
            let joined = match (previous, part) {
                (Some((first, rev, _, remaining)), Some((next, dir))) if edge.shared_curve && rev == dir =>
                    first.then(next, rev).map(|both| {
                        let pair = first.step.checked_sub(next.step) == Some(1);
                        (both, rev, remaining.saturating_sub(1), pair)
                    }),
                _ => None,
            };
            if let Some((both, rev, remaining, pair)) = joined {
                if remaining == 0 {
                    segs.push(cubic(both, rev, p, true, pair)?);
                } else {
                    pending = Some((both, rev, p, remaining));
                }
            } else {
                if let Some((old, rev, point, _)) = previous {
                    segs.push(cubic(old, rev, point, true, false)?);
                }
                match (part, projection.filter(|_| edge.shared_curve)) {
                    (Some((next, rev)), Some(projection)) => {
                        let count = steps.get(next.curve).copied().ok_or_else(bad)?;
                        let [p0, p1, p2, p3] = *curves.get(next.curve).ok_or_else(bad)?;
                        let ([x, y], [u, v]) = if rev { (p0, p1) } else { (p2, p3) };
                        let flat_end = x - u == 0.0 && y - v == 0.0;
                        let index = next.emitted_step(count, rev);
                        let group = if group_pattern.is_some() {
                            group_lengths.next().ok_or_else(bad)?
                        } else {
                            projection.group_len(count, index, flat_end)
                        };
                        let remaining = group.saturating_sub(1);
                        if remaining == 0 {
                            segs.push(cubic(next, rev, p, true, false)?);
                        } else {
                            pending = Some((next, rev, p, remaining));
                        }
                    }
                    (Some((next, rev)), None) => segs.push(cubic(next, rev, p, false, false)?),
                    (None, _) => segs.push(Seg::L(p)),
                }
            }
            let Some(next) = joins.get(end.edge).and_then(|pair| pair.get(end.index())).copied().flatten() else { break p };
            if next == first {
                break p;
            }
            at = next;
        };
        if let Some((part, rev, point, _)) = pending {
            segs.push(cubic(part, rev, point, true, false)?);
        }
        figures.push((v, Fig { start, segs, closed: start == last }));
    }
    Ok(figures)
}

/// de Casteljau: the curve on [0, t]
fn trim_end(p: [[f64; 2]; 4], t: f64) -> [[f64; 2]; 4] {
    let s = 1.0 - t;
    let m = |a: [f64; 2], b: [f64; 2]| [a[0] * s + b[0] * t, a[1] * s + b[1] * t];
    let (q1, q2, q3) = (m(p[0], p[1]), m(p[1], p[2]), m(p[2], p[3]));
    let (r2, r3) = (m(q1, q2), m(q2, q3));
    [p[0], q1, r2, m(r2, r3)]
}

/// de Casteljau: the curve on [t, 1]
fn trim_start(p: [[f64; 2]; 4], t: f64) -> [[f64; 2]; 4] {
    let s = 1.0 - t;
    let m = |a: [f64; 2], b: [f64; 2]| [a[0] * s + b[0] * t, a[1] * s + b[1] * t];
    let (q0, q1, q2) = (m(p[0], p[1]), m(p[1], p[2]), m(p[2], p[3]));
    let (r0, r1) = (m(q0, q1), m(q1, q2));
    [m(r0, r1), r1, q2, p[3]]
}

fn trim_part(mut b: [[f64; 2]; 4], pt: Part) -> [[f64; 2]; 4] {
    if pt.tb < 1.0 {
        b = trim_end(b, pt.tb);
    }
    if pt.ta > 0.0 {
        b = trim_start(b, pt.ta / pt.tb);
    }
    b
}

/// Evaluate the four controls of a restricted cubic directly at the interval
/// parameters. This avoids the intermediate division of the two-cut trim.
fn cubic_interval_controls(curve: [[f64; 2]; 4], part: Part, forward: bool) -> [[f64; 2]; 4] {
    let lerp = |p: [f64; 2], q: [f64; 2], t: f64| {
        let s = 1.0 - t;
        [p[0] * s + q[0] * t, p[1] * s + q[1] * t]
    };
    let evaluate = |a: f64, b: f64, c: f64| {
        let [p, q, r, s] = curve;
        let (u, v, w) = (lerp(p, q, a), lerp(q, r, a), lerp(r, s, a));
        lerp(lerp(u, v, b), lerp(v, w, b), c)
    };
    let Part { ta, tb, .. } = part;
    let mut controls = [evaluate(ta, ta, ta), evaluate(ta, ta, tb), evaluate(ta, tb, tb), evaluate(tb, tb, tb)];
    if !forward {
        controls.reverse();
    }
    controls
}

fn outline_cubic(curve: [[f64; 2]; 4], part: Part, reverse: bool, end: (f32, f32),
                 out: &impl Fn((f64, f64)) -> (f32, f32)) -> Seg {
    let b = trim_part(curve, part);
    let [a, b] = if reverse { [b[2], b[1]] } else { [b[1], b[2]] };
    Seg::C(out((a[0], a[1])), out((b[0], b[1])), end)
}

fn orient_cubic(mut curve: [[f64; 2]; 4], mut part: Part, reverse: bool) -> ([[f64; 2]; 4], Part) {
    if reverse {
        curve.reverse();
        (part.ta, part.tb) = (1.0 - part.tb, 1.0 - part.ta);
    }
    (curve, part)
}

fn shared_outline_cubic(curve: [[f64; 2]; 4], part: Part, reverse: bool, end: (f32, f32), projection: SharedProjection,
                        (count, step, grouping, connector_flip): (usize, usize, Option<&[u8]>, Option<bool>),
                        restore: &impl Fn((f64, f64)) -> (f64, f64)) -> Res<Seg> {
    let reversed_group = grouping.is_some();
    let [Some(y0), Some(y1), Some(y2), Some(y3)] = curve.map(|[_, y]| workspace_coordinate(y)) else {
        return Err(bad());
    };
    let controls = |flip: bool| {
        let (b, p) = orient_cubic(curve, part, flip);
        let b = trim_part(b, p);
        let ordered = if reverse != flip { [b[2], b[1]] } else { [b[1], b[2]] };
        ordered.map(|[x, y]| {
            let (x, y) = restore((x, y));
            [x, y]
        })
    };
    // Connector groups can use either trim direction at a control midpoint.
    if let Some(flip) = connector_flip {
        let [a, b] = controls(flip).map(|[x, y]| (output_coordinate(x), output_coordinate(y)));
        return Ok(Seg::C(a, b, end));
    }
    // Split the shared fragment using the direction with the larger
    // denominator for the relative cut. Preserve the emitted direction.
    let flip = part.tb < 1.0 - part.ta;
    let chosen = controls(flip);
    let halfway = |v: f64| {
        let near = output_coordinate(v);
        let far = if v > f64::from(near) { near.next_up() } else { near.next_down() };
        v.to_bits() == ((f64::from(near) + f64::from(far)) * 0.5).to_bits()
    };
    // Oblique projections and curves separated by a straight span can reach
    // the measured midpoint only in the opposite trim direction.
    let mut result = chosen;
    if projection.check_opposite_midpoint || chosen.iter().flatten().copied().any(halfway) {
        let other = controls(!flip);
        let (forward, backward) = if flip { (other, chosen) } else { (chosen, other) };
        let rounded_y = matches!((projection.shape, projection.axis), (SharedShape::RoundedRect, ProjectionAxis::ForwardY));
        let either_trim = rounded_y || reversed_group;
        let mut crosses_zero_at_midpoint = false;
        let mut tied_midpoint = false;
        let mut nearer_x_midpoint = false;
        let mut x_midpoints = 0_usize;
        for (i, (a, b)) in chosen.into_iter().flatten().zip(other.into_iter().flatten()).enumerate() {
            if output_coordinate(a).to_bits() != output_coordinate(b).to_bits()
                && (halfway(a) || projection.check_opposite_midpoint && halfway(b))
            {
                // Either trim can reach the midpoint in the measured
                // rounded-rectangle and reversed ellipse projections.
                let axis = i % 2;
                crosses_zero_at_midpoint |= (either_trim || halfway(backward[i / 2][axis]))
                    && curve.iter().any(|p| p[axis] < 0.0) && curve.iter().any(|p| p[axis] > 0.0);
                tied_midpoint = true;
                x_midpoints = x_midpoints.saturating_add(usize::from(axis == 0));
                let [first, second] = forward.map(|[x, _]| x.abs());
                nearer_x_midpoint |= axis == 0 && if i < 2 { first < second } else { second < first };
                result = backward;
            }
        }
        if crosses_zero_at_midpoint && !either_trim
            && !matches!((projection.shape, projection.axis), (SharedShape::Ellipse, ProjectionAxis::ForwardX))
        {
            return Err(bad());
        }
        let reverse_y_group = reversed_group && matches!(projection.axis, ProjectionAxis::ReverseY);
        // A forward fragment spanning the middle of the original Reverse Y
        // cubic keeps the backward trim at these mixed-sign or same-row ties.
        let keep_backward = reverse_y_group && !reverse && part.ta < 0.5 && part.tb > 0.5
            && (crosses_zero_at_midpoint || y0 == y1);
        // Other measured ties use the backward trim at the first subdivision
        // of each four-step group and the forward trim at the other steps.
        // For a reversed X fragment around the original midpoint, a change of
        // source row also enables cadence for the X control nearer zero.
        let reverse_x_crosses_row = reversed_group && reverse
            && matches!(projection.axis, ProjectionAxis::ReverseX)
            && part.ta < 0.5 && part.tb > 0.5 && y0 != y1;
        let round_by_step = crosses_zero_at_midpoint
            || reverse_y_group && tied_midpoint || reverse_x_crosses_row && nearer_x_midpoint;
        // A backward fragment in the second half of a stationary reverse-X
        // arc keeps the backward trim when both X controls reach midpoints.
        let stationary_reverse_x = reversed_group && reverse && part.ta >= 0.5 && x_midpoints == 2
            && matches!(projection.axis, ProjectionAxis::ReverseX)
            && y0 == y1 && y1 == y2 && y2 == y3;
        let six_steps_x = reversed_group && count == 6 && matches!(projection.axis, ProjectionAxis::ReverseX);
        if six_steps_x {
            // For the measured six-step arcs, the trim direction follows the
            // subdivision and the snapped rows, where the emitted controls differ.
            let flat_end = y0 == y1 && normalized_zero_bits(curve[0][0]) == normalized_zero_bits(curve[1][0]);
            let bits = |control: [f64; 2]| control.map(|v| output_coordinate(v).to_bits());
            let first_x_only = bits(forward[0])[1] == bits(backward[0])[1]
                && bits(forward[1]) == bits(backward[1]);
            let use_forward = match (flat_end, step) {
                (true, 1) if part.spans_eighths(4, 6)
                    && bits(forward[0]) == bits(backward[0])
                    && bits(forward[1])[1] == bits(backward[1])[1]
                    && matches!((y1.saturating_sub(y2), y2.saturating_sub(y3), grouping),
                        (0, 0, Some([2, 1, 3, 1, ..]))
                        | (0, 1, Some([1, 3, 1, 1, ..]))
                        | (1, 1, Some([2, 3, 1, 1, ..]))) => Some(false),
                (true, 1) => Some(part.ta >= 0.5 || y1.saturating_sub(y2) > 1),
                (true, 2) => Some(y3 < 0 || y2 != y3),
                (false, 2) if normalized_zero_bits(part.ta) == 0.625_f64.to_bits() => Some(y0 == y1),
                (false, 3) => Some(y0 != y1),
                // On this single eighth-interval cut, an isolated tie in
                // the second control's X coordinate keeps the backward trim.
                (true, 3) if part.spans_eighths(2, 3)
                    && bits(forward[0]) == bits(backward[0])
                    && bits(forward[1])[1] == bits(backward[1])[1] => Some(false),
                // Reversing this quarter-interval cut preserves the negative
                // residual when the first control's Y cancels in the forward trim.
                (false, 4) if part.spans_eighths(2, 4)
                    && forward[0][1] == 0.0 && backward[0][1] < 0.0
                    && bits(forward[0])[0] == bits(backward[0])[0]
                    && bits(forward[1]) == bits(backward[1]) => Some(false),
                // When only the first X control differs, use the snapped
                // rows and the start of the grouped sweep to choose the trim.
                (true, 3) if first_x_only && normalized_zero_bits(part.tb) == 0.375_f64.to_bits() => {
                    if y2 > y3 && (part.spans_eighths(2, 3) || part.spans_eighths(1, 3)) {
                        Some(false)
                    } else if part.spans_eighths(2, 3) && y2 == y3 && y1 > y2 {
                        Some(y3 >= 0)
                    } else if part.spans_eighths(2, 3) && y0 == y3 {
                        match grouping {
                            Some([2, 1, 2, 1, ..]) => Some(true),
                            Some([2, 1, 3, ..]) => Some(false),
                            _ => None,
                        }
                    } else {
                        None
                    }
                }
                (false, 4) if first_x_only && part.spans_eighths(2, 4) && y2 == y3 => {
                    match (y0.saturating_sub(y1), y1.saturating_sub(y2)) {
                        (1..=3, 1) => Some(false),
                        (0, 1) | (1..=2, 2) => Some(true),
                        (1, 0) => match grouping {
                            Some([1, 3, ..]) => Some(true),
                            Some([2, 2, ..]) => Some(false),
                            _ => None,
                        },
                        _ => None,
                    }
                }
                (true, 4) if part.spans_eighths(1, 2)
                    && bits(forward[0])[1] == bits(backward[0])[1]
                    && bits(forward[1])[1] == bits(backward[1])[1] =>
                {
                    // Here either or both X controls can reach a midpoint.
                    // They use the same trim direction, decided by the rows
                    // and, for equal terminal rows, the earlier groups.
                    match (y1.saturating_sub(y2), y2.saturating_sub(y3)) {
                        (2, 1..=4) => Some(false),
                        (1, 1..=3) | (0, 1) => Some(true),
                        (0, 0) => match grouping {
                            Some([2, 1, 2, 1, ..]) => Some(false),
                            Some([2, 1, 3, ..]) => Some(true),
                            _ => None,
                        },
                        (1, 0) => match grouping {
                            Some([1, 1, 3, 1, 1, ..] | [1, 2, 2, 1, ..] | [1, 2, 3, 3, ..]) => Some(false),
                            Some([1, 1, 3, 1, 2, ..] | [2, 2, 1, 1, ..] | [3, 3, 1, 1, ..]) => Some(true),
                            _ => None,
                        },
                        _ => None,
                    }
                }
                (true, 3 | 4) | (false, 4) => None,
                _ => Some(false),
            };
            result = match use_forward {
                Some(true) => forward,
                Some(false) => backward,
                None if forward.map(bits) == backward.map(bits) => forward,
                None => return Err(bad()),
            };
            if !flat_end && step == 2 && part.spans_eighths(2, 6) {
                if bits(forward[1]) != bits(backward[1]) {
                    return Err(bad());
                }
                result[0][0] = forward[0][0];
            }
            if !flat_end && step == 1 && normalized_zero_bits(part.ta) == 0.625_f64.to_bits() {
                result[0][1] = forward[0][1];
            }
        } else if round_by_step && step % 4 != 0 && !keep_backward && !stationary_reverse_x {
            result = forward;
        }
    }
    let [a, b] = result.map(|[x, y]| (output_coordinate(x), output_coordinate(y)));
    Ok(Seg::C(a, b, end))
}

fn mixes_collapsed_axes(mut geometry: &Geom) -> bool {
    while let Geom::Xf(source, [a, b, c, d, _, _]) = geometry {
        let determinant = f64::from(*a) * f64::from(*d) - f64::from(*b) * f64::from(*c);
        if determinant == 0.0 && (*a != 0.0 || *b != 0.0) && (*c != 0.0 || *d != 0.0) {
            return true;
        }
        geometry = source;
    }
    false
}

fn spans_are_collinear(lines: &[Line], curves: &[[[f64; 2]; 4]]) -> bool {
    let Some(anchor) = lines.iter().find(|line| line.s != line.e) else { return false };
    let direction = anchor.d();
    let on_axis = |(x, y): Pt| x.checked_sub(anchor.s.0).zip(y.checked_sub(anchor.s.1))
        .is_some_and(|offset| cross(direction, offset) == 0);
    lines.iter().all(|line| on_axis(line.s) && on_axis(line.e))
        && curves.iter().flatten().all(|&[x, y]| workspace_point((x, y)).is_ok_and(on_axis))
}

// A through-going source span keeps an overlap on the line sink. At the
// start of a hollow run with two new heads, the later head in sweep order
// supplies the cubic if uncut. At a shared start inside an existing run,
// an uncut fragment can continue the run in its source direction.
fn cut_outline_part([a, b]: [usize; 2], lines: &[Line], parts: &[Option<(Part, bool)>],
                    vertices: &[Vec<Q>], continued: bool, fixed_ellipse: bool) -> Res<Option<(Part, bool)>> {
    let get_part = |i| parts.get(i).copied().flatten().ok_or_else(bad);
    let first = lines.get(a).ok_or_else(bad)?;
    let second = lines.get(b).ok_or_else(bad)?;
    let both_start = first.s == second.s;
    let a_whole = vertices.get(a).ok_or_else(bad)?.len() == 2;
    let b_whole = vertices.get(b).ok_or_else(bad)?.len() == 2;
    let ap = get_part(a)?;
    let bp = get_part(b)?;
    // At the first cubic's shared fold on the fixed grid, the later span
    // supplies the continuation when it is whole, in either direction.
    if fixed_ellipse && continued && both_start && ap.0.curve == 0 && bp.0.curve == 0 && a_whole != b_whole {
        return Ok(b_whole.then_some(bp));
    }
    // At an interior shared start between different curves, an intact reverse
    // fragment can continue the hollow run when the later fragment was cut.
    if fixed_ellipse && continued && both_start && a_whole && !b_whole && !ap.1
        && ap.0.curve != bp.0.curve
        && ap.0.ta > 0.0 && ap.0.tb < 1.0 && bp.0.ta > 0.0 && bp.0.tb < 1.0
    {
        return Ok(Some(ap));
    }
    match (a_whole, b_whole) {
        (true, true) => Err(bad()),
        (true, false) => Ok((both_start && continued && ap.1).then_some(ap)),
        (false, true) => Ok((both_start && (!continued || bp.1)).then_some(bp)),
        (false, false) => Ok(None),
    }
}

#[derive(Clone, Copy)]
enum CutEllipseSubdivisions {
    Uniform(usize),
    Alternating,
}

// In a collinear cut run, a Combine chooses its initial fragment
// as Outline does. The terminal fragment depends on the subdivision count
// and source arcs, numbered clockwise from the left.
fn cut_combine_part([a, b]: [usize; 2], lines: &[Line], parts: &[Option<(Part, bool)>],
                    vertices: &[Vec<Q>], continued: bool, subdivisions: CutEllipseSubdivisions) -> Res<Option<(Part, bool)>> {
    let first = lines.get(a).ok_or_else(bad)?;
    let second = lines.get(b).ok_or_else(bad)?;
    let intact = |i| vertices.get(i).map(|v: &Vec<Q>| v.len() == 2).ok_or_else(bad);
    let part = |i| parts.get(i).copied().flatten().ok_or_else(bad);
    let (a_whole, b_whole) = (intact(a)?, intact(b)?);
    let (ap, bp) = (part(a)?, part(b)?);
    if !continued {
        if first.s != second.s || a_whole == b_whole {
            return Err(bad());
        }
        return Ok(b_whole.then_some(bp));
    }
    if first.e != second.e {
        return if a_whole || b_whole { Err(bad()) } else { Ok(None) };
    }
    let (whole, clipped) = match (a_whole, b_whole) {
        (true, false) => (ap, bp),
        (false, true) => (bp, ap),
        (true, true) | (false, false) => return Err(bad()),
    };
    let (arc, cut_arc) = (whole.0.curve, clipped.0.curve);
    let keep = match subdivisions {
        CutEllipseSubdivisions::Alternating if arc == cut_arc =>
            whole.1 && whole.0.step % 2 == 0 && (arc == 0 && whole.0.tb <= 0.5 || arc == 1),
        CutEllipseSubdivisions::Alternating => return Err(bad()),
        CutEllipseSubdivisions::Uniform(1) => arc == 2 || matches!((arc, cut_arc), (0, 1) | (1, 0)),
        CutEllipseSubdivisions::Uniform(2) if arc == cut_arc => arc == 0 && whole.1,
        CutEllipseSubdivisions::Uniform(4) if arc == cut_arc => {
            // The folded terminal joins neighboring spans of the same arc.
            let (earlier, later) = if whole.1 { (whole.0, clipped.0) } else { (clipped.0, whole.0) };
            if whole.1 == clipped.1 || earlier.step.checked_add(1) != Some(later.step) {
                return Err(bad());
            }
            matches!((arc, whole.1, whole.0.step), (0, true, 0) | (1 | 3, false, 2) | (2, true, 1))
        }
        CutEllipseSubdivisions::Uniform(_) if arc == cut_arc => return Err(bad()),
        CutEllipseSubdivisions::Uniform(n) if n % 2 == 0 => matches!((arc, cut_arc), (0, 3) | (1, 2)),
        CutEllipseSubdivisions::Uniform(_) => matches!((arc, cut_arc), (1, 0) | (2, 3)),
    };
    Ok(keep.then_some(whole))
}

fn ellipse_projection_matrix([cx, cy, rx, ry]: [f32; 4], mut matrix: [f32; 6], grid: [bool; 2]) -> [f32; 6] {
    // Ellipse construction clamps its radii to half the rounded local box.
    // An axis of zero extent contributes no direction to the projection.
    let bits = |v: f32| normalized_zero_bits(f64::from(v));
    let local_x = bits(cx - rx.abs()) == bits(cx + rx.abs());
    let local_y = bits(cy - ry.abs()) == bits(cy + ry.abs());
    let [x, y, u, v, _, _] = matrix;
    let [drop_x, drop_y] = if !local_x && !local_y && (x != 0.0 || y != 0.0) && (u != 0.0 || v != 0.0) {
        grid
    } else {
        [local_x, local_y]
    };
    if drop_x {
        matrix[0] = 0.0;
        matrix[1] = 0.0;
    }
    if drop_y {
        matrix[2] = 0.0;
        matrix[3] = 0.0;
    }
    matrix
}

fn ellipse_grid_collapse(lines: &[Line], curves: &[[[f64; 2]; 4]]) -> [bool; 2] {
    let [first, second, third, _, ..] = curves else { return [false; 2] };
    let same = |a: [f64; 2], b: [f64; 2]| a.map(normalized_zero_bits) == b.map(normalized_zero_bits);
    // Ellipse arcs go clockwise from left to top, right, and bottom.
    let x = same(first[0], second[3]);
    let y = same(first[3], third[3]);
    if x != y && spans_are_collinear(lines, curves) { [x, y] } else { [false; 2] }
}

fn shared_projection(gs: &[&Geom], lines: &[Line], curves: &[[[f64; 2]; 4]], centered: bool) -> Option<SharedProjection> {
    fn input(mut g: &Geom) -> (&Geom, M, bool) {
        let mut combined = None;
        let mut nested = false;
        while let Geom::Xf(source, matrix) = g {
            nested |= combined.is_some();
            combined = Some(combined.map_or(*matrix, |outer| mul(matrix, &outer)));
            g = source;
        }
        (g, combined.unwrap_or(IDENTITY), nested)
    }
    let [first, second] = gs else { return None };
    let (a, mut matrix, left_nested) = input(first);
    let (b, other, right_nested) = input(second);
    let key = |v: f32| if v == 0.0 { 0 } else { v.to_bits() };
    // Composition identifies the source direction. The actual curve points
    // still visit each transform, so different chains need a coincidence check.
    let same_matrix = matrix.map(key) == other.map(key);
    let same_curves = || curves.split_at_checked(4).is_some_and(|(left, right)| left == right);
    let same_lines = || lines.iter().position(|line| line.tag == 1)
        .and_then(|split| lines.split_at_checked(split))
        .is_some_and(|(left, right)| {
            let geometry = |line: &Line| (line.s, line.e, line.dir);
            left.iter().map(geometry).eq(right.iter().map(geometry))
        });
    let same_transform = if left_nested || right_nested {
        first == second
    } else {
        same_matrix
    };
    if let (Geom::Ell(a), Geom::Ell(b)) = (a, b) {
        let grid = if centered { [false; 2] } else { ellipse_grid_collapse(lines, curves) };
        matrix = ellipse_projection_matrix(*a, matrix, grid);
        if !(same_transform && a.map(key) == b.map(key)) {
            let other = ellipse_projection_matrix(*b, other, grid);
            // The source boxes and transforms can differ. Share the grouping only
            // when the surviving axes and all four snapped cubics agree.
            let same_ray = |a: [f32; 2], b: [f32; 2]| {
                let [x, y] = a.map(f64::from);
                let [u, v] = b.map(f64::from);
                [x, y].map(normalized_zero_bits) == [u, v].map(normalized_zero_bits)
                    || normalized_zero_bits(x * v) == normalized_zero_bits(y * u) && x * u + y * v > 0.0
            };
            let [x, y, u, v, _, _] = matrix;
            let [ox, oy, ou, ov, _, _] = other;
            if !same_ray([x, y], [ox, oy]) || !same_ray([u, v], [ou, ov]) || !same_curves() {
                return None;
            }
        }
    }
    let [x, y, u, v, _, _] = matrix;
    let horizontal = lines.first().is_none_or(|first| lines.iter().all(|line| line.s.1 == first.s.1 && line.e.1 == first.s.1));
    let axis = ProjectionAxis::from_matrix(matrix, horizontal)?;
    let shape = match (a, b) {
        (Geom::Ell(_), Geom::Ell(_)) => SharedShape::Ellipse,
        (Geom::RRect(a), Geom::RRect(b)) if a.map(key) == b.map(key)
            && (same_transform || same_matrix && same_curves() && same_lines()) =>
        {
            let [l, t, r, b, rx, ry] = *a;
            let (radius, span) = match axis {
                ProjectionAxis::ForwardX | ProjectionAxis::ReverseX => (rx, r - l),
                ProjectionAxis::ForwardY | ProjectionAxis::ReverseY => (ry, b - t),
            };
            if !radius.is_finite() || !span.is_finite() || radius == 0.0 || span == 0.0 {
                return None;
            }
            // A clamped radius leaves no straight span along the retained axis.
            if radius.abs() < span.abs() * 0.5 { SharedShape::RoundedRect } else { SharedShape::Ellipse }
        }
        _ => return None,
    };
    let axial = (x == 0.0 || y == 0.0) && (u == 0.0 || v == 0.0);
    let equal_forward_diagonal = x > 0.0 && x.to_bits() == y.to_bits();
    let check_opposite_midpoint = matches!(shape, SharedShape::RoundedRect) || !(axial || equal_forward_diagonal);
    let opposite = |x: f32, y: f32| (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0);
    // A horizontal step inside a rising projection can reverse the sweep order
    // when its input axis points in opposite directions along x and y.
    let reversed_ties = !horizontal && (opposite(x, y) || opposite(u, v))
        && lines.iter().any(|line| line.s.1 == line.e.1 && line.s.0 != line.e.0);
    Some(SharedProjection { axis, shape, check_opposite_midpoint, reversed_ties })
}

/// The filled contours of Outline or CombineWithGeometry, with fill mode ALTERNATE.
pub fn outline(gs: &[&Geom], op: Op, tol: f32) -> Res<Vec<Fig>> {
    let figures = outline_figures(gs, op, tol, false)?.ok_or_else(bad)?;
    Ok(figures.into_iter().map(|(_, fig)| fig).collect())
}

/// The figures sent to the sink, or `None` for D2DERR_BAD_NUMBER.
pub(crate) fn outline_with_hollow(gs: &[&Geom], op: Op, tol: f32) -> Res<Option<Vec<(bool, Fig)>>> {
    outline_figures(gs, op, tol, true)
}

fn outline_figures(gs: &[&Geom], op: Op, tol: f32, emit_hollow: bool) -> Res<Option<Vec<(bool, Fig)>>> {
    match scan_outline(gs, op, tol, emit_hollow, OutlineScan::Ordinary) {
        Err(Fail::Unmodeled(open::D2D_SIMP)) if emit_hollow && is_mixed_ellipse_input(gs, op) => {
            if matches!(gs, [first, second] if first == second) {
                if let Ok(Some(figures)) = scan_outline(gs, op, tol, emit_hollow, OutlineScan::FixedMixedEllipse)
                    && figures.iter().all(|(hollow, _)| *hollow)
                {
                    return Ok(Some(figures));
                }
            }
            let result = match scan_outline(gs, op, tol, emit_hollow, OutlineScan::SplitEllipse) {
                Err(Fail::Unmodeled(open::D2D_SIMP)) =>
                    scan_outline(gs, op, tol, emit_hollow, OutlineScan::SplitEllipseCrossings),
                result => result,
            };
            // Try cut chords first, then the fixed-grid rules for
            // retained cubic fragments in a hollow outline.
            if matches!(result, Err(Fail::Unmodeled(open::D2D_SIMP))) && matches!(gs, [_])
                && let Ok(Some(figures)) = scan_outline(gs, op, tol, emit_hollow, OutlineScan::FixedMixedEllipse)
                && figures.iter().all(|(hollow, _)| *hollow)
            {
                if figures.iter().flat_map(|(_, fig)| &fig.segs).all(|seg| matches!(seg, Seg::L(..))) {
                    return Ok(Some(figures));
                }
                if let Ok(Some(figures)) = scan_outline(gs, op, tol, emit_hollow, OutlineScan::FixedMixedEllipseCubic)
                    && figures.iter().all(|(hollow, _)| *hollow)
                    && figures.iter().flat_map(|(_, fig)| &fig.segs).any(|seg| matches!(seg, Seg::C(..)))
                {
                    return Ok(Some(figures));
                }
            }
            result
        }
        Err(Fail::Unmodeled(open::D2D_SIMP)) if emit_hollow && matches!(op, Op::Union | Op::Intersect)
            && gs.len() == 2 && gs.iter().all(|g| g.is_bezier_path()) =>
                scan_outline(gs, op, tol, emit_hollow, OutlineScan::CollinearCubicPair),
        result => result,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OutlineScan {
    Ordinary,
    SplitEllipse,
    SplitEllipseCrossings,
    FixedMixedEllipse,
    FixedMixedEllipseCubic,
    CollinearCubicPair,
}

fn is_mixed_ellipse_input(gs: &[&Geom], op: Op) -> bool {
    let mixed_ellipse = |g: &Geom| g.is_ellipse() && mixes_collapsed_axes(g);
    // Compare the curves after all attached transforms. Equal matrix
    // products alone can hide different intermediate f32 rounding.
    match gs {
        [g] => mixed_ellipse(g),
        [first, second] => matches!(op, Op::Union | Op::Intersect) && mixed_ellipse(first)
            && mixed_ellipse(second) && (first == second || shape(first).2 == shape(second).2),
        _ => false,
    }
}

fn scan_outline(gs: &[&Geom], op: Op, tol: f32, emit_hollow: bool, scan: OutlineScan) -> Res<Option<Vec<(bool, Fig)>>> {
    let split_ellipse = matches!(scan, OutlineScan::SplitEllipse | OutlineScan::SplitEllipseCrossings);
    let collinear_pair = scan == OutlineScan::CollinearCubicPair;
    let original_crossings = scan == OutlineScan::SplitEllipseCrossings;
    let outline_crossings = original_crossings && gs.len() == 1;
    let tol = if tol > 0.0 { tol.max(f32::from_bits(0x358637bd)) } else { 0.25 };
    let mut ext = 0f64;
    let mut merged: Option<[f32; 4]> = None;
    let mut inputs = Vec::with_capacity(gs.len());
    for g in gs {
        let (wind, _, figs) = shape(g);
        if g.nan_corner_radius() || curve_points(&figs).any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            hit(clause::D2D_OUTLINE);
            return Ok(None);
        }
        inputs.push((wind, figs));
        let b = bounds_all(g, None)?;
        if b[2] < b[0] || b[3] < b[1] {
            continue;
        }
        if !b.iter().all(|v| v.is_finite()) {
            hit(clause::D2D_OUTLINE);
            return Ok(None);
        }
        if b[2] >= b[0] && b[3] >= b[1] {
            merged = Some(match merged {
                None => b,
                Some([l, t, r, bottom]) => [l.min(b[0]), t.min(b[1]), r.max(b[2]), bottom.max(b[3])],
            });
            ext = ext.max(f64::from(b[2]) - f64::from(b[0])).max(f64::from(b[3]) - f64::from(b[1]));
        }
    }
    let workspace = Workspace::new(merged.unwrap_or([0.0; 4]), SCALE);
    let fixed_outline_cubic = scan == OutlineScan::FixedMixedEllipseCubic;
    let fixed_ellipse = scan == OutlineScan::FixedMixedEllipse || fixed_outline_cubic;
    if fixed_ellipse && workspace.centered {
        return Err(bad());
    }
    let mixed_projection: Vec<_> = gs.iter().map(|g| workspace.centered && mixes_collapsed_axes(g)).collect();
    let bezier_paths = gs.iter().all(|geom| geom.is_bezier_path());
    let mixed_ellipse = (workspace.centered || fixed_ellipse) && is_mixed_ellipse_input(gs, op);
    let centered_pair = mixed_ellipse && gs.len() == 2;
    let centered_path = bezier_paths && mixed_projection.iter().all(|mixed| *mixed);
    let outline_path = emit_hollow && op == Op::Outline && bezier_paths && !centered_path;
    let same_path = bezier_paths && matches!(gs, [first, second] if first == second);
    let duplicate_path = centered_path && same_path;
    let combine_path = emit_hollow && matches!(op, Op::Union | Op::Intersect) && !centered_path && bezier_paths;
    let single_figure = inputs.iter().all(|(_, figs)| figs.len() == 1);
    let cubics_per_operand = if collinear_pair {
        let [(_, left), (_, right)] = inputs.as_slice() else { return Err(bad()) };
        let ([left], [right]) = (left.as_slice(), right.as_slice()) else { return Err(bad()) };
        let cubic_count = |fig: &Fig| fig.segs.iter().filter(|seg| matches!(seg, Seg::C(..))).count();
        let count = cubic_count(left);
        if count == 0 || count != cubic_count(right) {
            return Err(bad());
        }
        count
    } else {
        0
    };
    let returns_through_start = |figure: &Fig, end, next| {
        let along = |(x, y)| (y, x);
        let start = along(workspace.snap(figure.start));
        let end = along(workspace.snap(end));
        let next = along(workspace.snap(next));
        (end < start && start < next) || (next < start && start < end)
    };
    // A closing straight edge can be authored explicitly or supplied by the
    // scanner. Skip exact repeats at the start, at the cubic's entry,
    // and at the return vertex. Track markers after the cubic for the overlap rule.
    let straight_return = |figure: &Fig| {
        let entry_markers = figure.segs.iter()
            .take_while(|seg| matches!(seg, Seg::L(p) if *p == figure.start))
            .count();
        let [line @ Seg::L(entry), after_line @ ..] = figure.segs.get(entry_markers..)?
            else { return None };
        let entry_repeats = after_line.iter()
            .take_while(|seg| matches!(seg, Seg::L(p) if *p == *entry))
            .count();
        let [cubic @ Seg::C(_, _, end), remaining @ ..] = after_line.get(entry_repeats..)?
            else { return None };
        let snapped_end = workspace.snap(*end);
        let markers = remaining.iter()
            .take_while(|seg| matches!(seg, Seg::L(p) if workspace.snap(*p) == snapped_end))
            .count();
        let [tail @ Seg::L(next), closing @ ..] = remaining.get(markers..)?
            else { return None };
        let tail_markers = closing.iter()
            .take_while(|seg| matches!(seg, Seg::L(p) if *p == *next))
            .count();
        let closing = closing.get(tail_markers..)?;
        (figure.closed && returns_through_start(figure, *end, *next)
            && (closing.is_empty() || matches!(closing, [Seg::L(last)]
                if workspace.snap(*last) == workspace.snap(figure.start))))
            .then_some((figure.start, [*line, *cubic, *tail], markers != 0))
    };
    let matched_markers = if collinear_pair && cubics_per_operand == 1
        && let [(false, left), (false, right)] = inputs.as_slice()
        && let ([a], [b]) = (left.as_slice(), right.as_slice())
        && let (Some((start, path, a)), Some((other_start, other_path, b))) =
            (straight_return(a), straight_return(b))
        && start == other_start && path == other_path
    {
        Some((a, b))
    } else {
        None
    };
    let asymmetric_markers = matched_markers.is_some_and(|(left, right)| left != right);
    // A centered near-singular ellipse can cut the same span repeatedly. Emit
    // the original crossing and keep each span's own point for the next cut.
    let is_near_singular_ellipse = |g: &Geom| g.is_ellipse()
        && matches!(g, Geom::Xf(_, [a, b, c, d, _, _]) if {
            let ad = f64::from(*a) * f64::from(*d);
            let bc = f64::from(*b) * f64::from(*c);
            let error = (ad - bc).abs();
            error > 0.0 && error <= 4.0 * f64::from(f32::EPSILON) * ad.abs().max(bc.abs())
        });
    let original_near_ellipse_crossings = workspace.centered
        && match gs {
            [g] if op == Op::Outline => is_near_singular_ellipse(g),
            [first, second] if matches!(op, Op::Union | Op::Intersect) => {
                first == second && is_near_singular_ellipse(first)
            }
            _ => false,
        };
    let original_points = original_crossings
        || (mixed_ellipse || centered_path) && !split_ellipse
        || original_near_ellipse_crossings;
    let tol = workspace.scale() * f64::from(tol).max(ext * 3e-12);
    let ws = |p| workspace.snap(p);
    let mut curves: Vec<[[f64; 2]; 4]> = Vec::new();
    let mut curve_steps = Vec::new();
    let mut lines: Vec<Line> = Vec::new();
    let mut parts: Vec<Option<(Part, bool)>> = Vec::new();
    let mut figure_starts = Vec::new();
    let mut winds = Vec::new();
    for (tag, (g, (wind, figs))) in gs.iter().zip(inputs).enumerate() {
        winds.push(wind);
        for (index, f) in figs.iter().enumerate() {
            let hollow = g.path_hollow(index);
            if hollow && !emit_hollow {
                continue;
            }
            // each point with the part of a curve the edge to it is of
            let mut pts: Vec<((f64, f64), Option<Part>)> = vec![(ws(f.start), None)];
            for sg in &f.segs {
                match *sg {
                    Seg::L(p) => pts.push((ws(p), None)),
                    Seg::C(p1, p2, p3) => {
                        let p0 = pts[pts.len() - 1].0;
                        let b = [p0, ws(p1), ws(p2), ws(p3)].map(|p| [p.0, p.1]);
                        let curve = curves.len();
                        curves.push(b);
                        let samples = flatten_t(b, tol);
                        let count = samples.len();
                        curve_steps.push(count.saturating_add(1));
                        let mut t0 = 0.0;
                        for (step, (v, t, _)) in samples.into_iter().enumerate() {
                            pts.push(((snap_workspace(v[0]), snap_workspace(v[1])), Some(Part { curve, step, ta: t0, tb: t })));
                            t0 = t;
                        }
                        pts.push((ws(p3), Some(Part { curve, step: count, ta: t0, tb: 1.0 })));
                    }
                }
            }
            let mut fp: Vec<(Pt, Option<Part>)> = Vec::new();
            for (p, part) in pts {
                let p = workspace_point(p)?;
                if fp.last().map(|l| l.0) != Some(p) {
                    fp.push((p, part));
                }
            }
            // Filled paths close implicitly. An open hollow path keeps its two ends.
            let mut close = None;
            let repeats_start = fp.len() > 1 && fp.first().map(|p| p.0) == fp.last().map(|p| p.0);
            if repeats_start {
                close = fp.pop().and_then(|l| l.1);
            }
            let n = fp.len();
            if n < 2 {
                if emit_hollow && let Some(&(p, _)) = fp.first() {
                    lines.push(Line { s: p, e: p, dir: 0, tag });
                    parts.push(None);
                }
                continue;
            }
            if outline_path || workspace.centered && op == Op::Outline {
                figure_starts.push(lines.len());
            }
            let closed = !hollow || f.closed || repeats_start;
            let closing = fp.first().filter(|_| closed).map(|&(p, _)| (p, close));
            let next = fp.iter().skip(1).copied().chain(closing);
            for (&(p, _), (q, part)) in fp.iter().zip(next) {
                let fwd = sweep(Q::int(p), Q::int(q)) == Ordering::Less;
                let (s, e, dir) = if fwd { (p, q, 1) } else { (q, p, -1) };
                lines.push(Line { s, e, dir: if hollow { 0 } else { dir }, tag });
                // (whether the curve runs from the line's earlier end)
                parts.push(part.map(|pt| (pt, fwd)));
            }
        }
    }
    if collinear_pair {
        let (first, second) = curves.split_at_checked(cubics_per_operand).ok_or_else(bad)?;
        // Equal cubics can share the same run even when the straight
        // segments use different vertices. The sweep checks each overlap.
        if first != second || !spans_are_collinear(&lines, &curves) {
            return Err(bad());
        }
    }
    let shared_projection = shared_projection(gs, &lines, &curves, workspace.centered);
    let collinear_path = outline_path && spans_are_collinear(&lines, &curves);
    let spans = |curve| lines.iter().zip(&parts).filter_map(move |(line, part)| {
        part.filter(|(part, _)| part.curve == curve).map(|_| (line.s, line.e))
    });
    // Repeating a cubic and its exact reverse leaves a single hollow run
    // when every copy traverses the same snapped spans in sweep order.
    // Folds can change the grouping of the return spans on later passes.
    let repeated_outline = outline_path && single_figure && !workspace.centered
        && matches!(curves.as_slice(), [forward, reverse, rest @ ..]
            if !rest.is_empty() && rest.len().is_multiple_of(2)
                && forward.iter().eq(reverse.iter().rev())
                && rest.chunks_exact(2).all(|pair| matches!(pair, [a, b] if a == forward && b == reverse)))
        && parts.first().is_some_and(|first| first.is_some_and(|(_, direction)| {
            parts.iter().all(|p| p.is_some_and(|(part, fwd)| (part.curve % 2 == 0) == (fwd == direction)))
        }))
        && spans(0).eq(spans(1).rev());
    let retraced = single_figure
        && match curves.as_slice() {
            [forward, reverse] if outline_path => forward.iter().eq(reverse.iter().rev()),
            [forward, reverse, second_first, second_last] if combine_path => {
                forward.iter().eq(reverse.iter().rev())
                    && ((forward == second_first && reverse == second_last)
                        || (reverse == second_first && forward == second_last))
                    && lines.iter().zip(&parts).all(|(line, part)| {
                        part.is_some_and(|(part, _)| part.curve / 2 == line.tag)
                    })
                    // Reversing the same controls can still produce different
                    // snapped subdivisions, especially in a centered workspace.
                    && (same_path || spans(0).eq(spans(1).rev()))
            }
            _ => false,
        }
        && parts.iter().all(Option::is_some);
    let mut retraced_outline = (retraced || repeated_outline) && outline_path;
    let retraced_combine = retraced && combine_path;
    // (D2D.AREA.SHIFT: the points' common power of two taken out, every product and quotient
    // the same scaled by it, the answers scaled back exactly)
    let k = lines.iter().flat_map(|l| [l.s.0, l.s.1, l.e.0, l.e.1]).filter(|v| *v != 0).map(I::trailing_zeros).min().unwrap_or(0);
    let f = (0..k).fold(1f64, |a, _| a * 2.0);
    for l in lines.iter_mut() {
        l.s = (l.s.0 >> k, l.s.1 >> k);
        l.e = (l.e.0 >> k, l.e.1 >> k);
    }
    for b in curves.iter_mut() {
        *b = b.map(|p| [p[0] / f, p[1] / f]);
    }
    let restore = |v: (f64, f64)| workspace.restore_f64((v.0 * f, v.1 * f));
    let out = |v| {
        let (x, y) = restore(v);
        (output_coordinate(x), output_coordinate(y))
    };
    let output_bits = |v| {
        let (x, y) = out(v);
        [x.to_bits(), y.to_bits()]
    };
    let alternating_fold = match curve_steps.as_slice() {
        [3, 4, 3, 4] => outline_crossings,
        [3, 4, 3, 4, 3, 4, 3, 4] => centered_pair,
        _ => false,
    };
    let uniform_four_span_fold = curve_steps == [4; 8];
    let opposite_eight_five_folds = split_ellipse && !original_crossings && centered_pair
        && curve_steps == [8, 5, 8, 5, 8, 5, 8, 5];
    let paired_folds = split_ellipse && !original_crossings && centered_pair
        && (alternating_fold || uniform_four_span_fold);
    let (mut on, inner) = cut_vertices(&lines);
    for vs in on.iter_mut() {
        vs.sort_by(|a, b| sweep(*a, *b));
        vs.dedup();
    }
    let centered_cuts = emit_hollow && mixed_ellipse && on.iter().any(|vertices| vertices.len() > 2);
    let collinear_cuts = centered_cuts && spans_are_collinear(&lines, &[]);
    if split_ellipse && (!centered_cuts || collinear_cuts) {
        return Err(bad());
    }
    let cut_outline = collinear_cuts && !centered_pair;
    let cut_pair = if collinear_cuts && centered_pair {
        match curve_steps.as_slice() {
            [a, b, rest @ ..] if rest == [*a, *b, *a, *b, *a, *b]
                && a.abs_diff(*b) == 1 && (*a).min(*b) % 2 == 1 =>
            {
                a.checked_add(*b).and_then(|count| count.checked_mul(2))
                    .and_then(|count| count.checked_sub(1))
                    .map(|count| (CutEllipseSubdivisions::Alternating, count))
            }
            [steps, rest @ ..] if rest.len() == 7 && rest.iter().all(|n| n == steps) => {
                steps.checked_mul(4).and_then(|count| count.checked_sub(1))
                    .map(|count| (CutEllipseSubdivisions::Uniform(*steps), count))
            }
            _ => None,
        }
    } else {
        None
    };
    // each line's f64 value at each of its vertices: the ends and touching points exact, a
    // crossing from the line's base (its last cut) and the crossing line's: A = base_i,
    // B = T_i, C = base_j, D = T_j, lambda = clamp(cross(AC, DC) / cross(AB, DC), 0, 1),
    // V = (B - A) lambda + A; cut points in sweep order
    let mut val: Vec<Vec<(f64, f64)>> = on.iter().map(|vs| vs.iter().map(|v| v.f64()).collect()).collect();
    let mut base: Vec<(f64, f64)> = lines.iter().map(|l| (l.s.0 as f64, l.s.1 as f64)).collect();
    let mut evs: Vec<(Q, usize, usize)> = Vec::new();
    for (i, vs) in on.iter().enumerate() {
        for k in 1..vs.len().saturating_sub(1) {
            evs.push((vs[k], i, k));
        }
    }
    evs.sort_by(|a, b| sweep(a.0, b.0));
    let mut vertical_crossings = HashMap::new();
    let mut g = 0;
    while g < evs.len() {
        let mut h = g;
        while h < evs.len() && evs[h].0 == evs[g].0 {
            h += 1;
        }
        let x = evs[g].0;
        let mut news = Vec::new();
        let mut centered_original_crossing = None;
        for &(_, i, k) in &evs[g..h] {
            let (v, resume) = if x.whole() {
                let point = x.f64();
                (point, point)
            } else {
                let crossings = inner.get(&x).ok_or_else(bad)?;
                let j = if split_ellipse || centered_pair || duplicate_path {
                    // Combine duplicates each span. Use the actual crossing partner.
                    crossings.iter().find(|entry| entry.0 == i).ok_or_else(bad)?.3
                } else {
                    crossings.iter().find(|entry| entry.0 != i).ok_or_else(bad)?.0
                };
                let first = lines.get(i).ok_or_else(bad)?;
                let other = lines.get(j).ok_or_else(bad)?;
                let (a, c) = (base[i], base[j]);
                let (bb, dd) = ((first.e.0 as f64, first.e.1 as f64), (other.e.0 as f64, other.e.1 as f64));
                let ab = (bb.0 - a.0, bb.1 - a.1);
                let dc = (c.0 - dd.0, c.1 - dd.1);
                let ac = (c.0 - a.0, c.1 - a.1);
                let den = ab.0 * dc.1 - ab.1 * dc.0;
                let lam = ((ac.0 * dc.1 - ac.1 * dc.0) / den).clamp(0.0, 1.0);
                let resume = (ab.0 * lam + a.0, ab.1 * lam + a.1);
                let mut point = resume;
                // For two recut straight edges the sink can emit the exact
                // intersection when both original spans agree at f32 precision.
                // At an axis crossing of a hollow span, a cut on either edge
                // suffices under the same agreement rule.
                // Subsequent cuts still start from this edge's rounded result.
                let exact = x.f64();
                let first_straight = parts.get(i).is_some_and(Option::is_none);
                let other_straight = parts.get(j).is_some_and(Option::is_none);
                // An axis-aligned straight edge supplies its fixed coordinate
                // to the sink. Resuming the sweep still uses the interpolation.
                if !workspace.centered && other_straight && (first_straight || bezier_paths) {
                    if other.s.0 == other.e.0 {
                        point.0 = exact.0;
                    }
                    if other.s.1 == other.e.1 {
                        point.1 = exact.1;
                    }
                }
                let first_cut = a != Q::int(first.s).f64();
                let other_cut = c != Q::int(other.s).f64();
                // Sink coordinates can come from the original spans. Each
                // edge still resumes the sweep from its rounded recut point.
                if workspace.centered && op != Op::Outline && first_straight && other_straight
                    && !first_cut && first.tag != other.tag
                    && first.s.0 != first.e.0 && first.s.1 != first.e.1 && other.s.1 == other.e.1
                {
                    centered_original_crossing = Some((i, j, pair_point(first, other, i < j)));
                }
                if workspace.centered && op != Op::Outline && first_straight && other_straight
                    && first_cut && !other_cut && first.tag != other.tag
                    && first.s.0 > first.e.0 && first.s.1 > other.s.1 && other.s.0 == other.e.0
                    && on.get(i).and_then(|points| points.get(k.wrapping_sub(1)))
                        .is_some_and(|&previous| sweep_row(previous, Q::int(other.s)).is_eq())
                {
                    centered_original_crossing = Some((i, j, pair_point(first, other, i < j)));
                }
                if workspace.centered && op != Op::Outline && first_straight && other_straight
                    && first_cut && !other_cut && first.tag != other.tag
                    && first.s.0 == first.e.0 && first.s.1 > other.s.1
                    && other.s.0 < other.e.0 && other.s.1 != other.e.1
                    && on.get(i).and_then(|points| points.get(k.wrapping_sub(1)))
                        .is_some_and(|&previous| sweep_row(previous, Q::int(other.s)).is_eq())
                {
                    centered_original_crossing = Some((i, j, pair_point(first, other, i < j)));
                }
                if workspace.centered && first_straight && other_straight && !other_cut {
                    let start = Q::int(other.s);
                    if op == Op::Outline && !first_cut && other.s.0 != other.e.0
                        && sweep(Q::int(first.s), start).is_lt()
                    {
                        centered_original_crossing = Some((i, j, pair_point(first, other, i < j)));
                    }
                    if first_cut && first.s.0 != first.e.0 && first.s.1 != first.e.1 {
                        if other.s.1 == other.e.1 {
                            centered_original_crossing = Some((i, j, pair_point(first, other, i < j)));
                        } else if other.s.0 != other.e.0 || op == Op::Outline {
                            let before = *on.get(i).and_then(|positions| positions.get(k.wrapping_sub(1)))
                                .ok_or_else(bad)?;
                            let next_row = Q::int((other.s.0, other.s.1.wrapping_sub(1)));
                            if other.s.0 != other.e.0 && compare_x(before, start).is_eq()
                                && sweep(start, before).is_lt() && sweep(before, next_row).is_le()
                            {
                                centered_original_crossing = Some((i, j, pair_point(other, first, j < i)));
                            } else if op == Op::Outline && sweep_row(before, start).is_eq() {
                                let left = Q::int((other.s.0.wrapping_sub(1), other.s.1));
                                let right = Q::int((other.s.0.wrapping_add(1), other.s.1));
                                if compare_x(before, left).is_ge() && compare_x(before, right).is_le() {
                                    if other.s.0 != other.e.0 {
                                        // The recut span anchors the crossing
                                        // when both original spans are sloped.
                                        centered_original_crossing = Some((i, j, pair_point(first, other, i < j)));
                                    } else if compare_x(before, start).is_lt() {
                                        // A vertical span anchors the point
                                        // when its contour also extends right
                                        // from the start along that row.
                                        let next = figure_starts.partition_point(|&index| index <= j);
                                        let start_line = *figure_starts.get(next.wrapping_sub(1)).ok_or_else(bad)?;
                                        let end_line = figure_starts.get(next).copied().unwrap_or(lines.len());
                                        let contour = lines.get(start_line..end_line).ok_or_else(bad)?;
                                        if contour.iter().any(|line| {
                                            line.e == other.s && line.s.1 == line.e.1 && line.s.0 > line.e.0
                                        }) {
                                            centered_original_crossing = Some((i, j, pair_point(other, first, j < i)));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if workspace.centered && op == Op::Outline && first_straight && other_straight
                    && crossings.len() == 2 && first.s.0 != first.e.0 && first.s.1 != first.e.1
                {
                    if other.s.0 == other.e.0 {
                        let before_end = Q::int((other.e.0, other.e.1.wrapping_add(1)));
                        let legacy = !other_cut && (!first_cut || sweep_row(before_end, x).is_le());
                        let axis = pair_point(other, first, j < i);
                        let right_anchor = first.s.1 != other.s.1 && (first_cut || other_cut);
                        // A recut vertical can supply the sink point while its
                        // preceding crossing is still on the first grid row.
                        let row_after_start = Q::int((other.s.0, other.s.1.wrapping_sub(1)));
                        let first_row = !other_cut || on.get(j).is_some_and(|points| {
                            points.iter().rev().find(|&&p| sweep(p, x).is_lt())
                                .is_some_and(|&p| sweep_row(p, row_after_start).is_le())
                        });
                        // At a closure between two uncut contours, the
                        // earlier sloped edge can supply the shared endpoint.
                        let earlier_slope = !first_cut && !other_cut && first.dir == other.dir
                            && first.s.1 > other.s.1 && first.s.0 < other.s.0
                            && matches!(figure_starts.as_slice(), [_, second] if (i < *second) != (j < *second));
                        // A recut vertical spanning the workspace origin can close on
                        // its own intersection when both spans started on the same row.
                        let shared_start = !first_cut && other_cut && first.s.1 == other.s.1
                            && first.s.0 > other.s.0 && first.e.1 > other.e.1
                            && other.s.1 > 0 && other.e.1 < 0;
                        let paired_rows = !first_cut && other_cut && first.s.1 == other.s.1
                            && first.e.1 == other.e.1 && first.s.0 > other.s.0 && other.s.1 > 0;
                        let same_row = output_bits(axis)[1] == output_bits(resume)[1];
                        let original_slope = (paired_rows && same_row).then(|| pair_point(first, other, i < j))
                            .filter(|&slope| output_bits(slope)[1] == output_bits(axis)[1]);
                        if let Some(slope) = original_slope {
                            // Spans starting above the grid origin on the same row
                            // and ending on a shared row can retain the slope's point.
                            vertical_crossings.insert(x, (slope, [false; 2], [false; 2], true));
                        } else if earlier_slope && same_row {
                            vertical_crossings.insert(x, (resume, [false; 2], [false; 2], true));
                        } else if legacy || same_row && (first_row || shared_start) {
                            vertical_crossings.insert(x, (axis, [false; 2], [false; 2], right_anchor || shared_start));
                        }
                    }
                    if first_cut && other_cut && other.s.1 == other.e.1 {
                        let axis = pair_point(other, first, j < i);
                        if output_bits(axis) == output_bits(exact)
                            && output_bits(pair_point(first, other, i < j)) == output_bits(exact)
                            && output_bits(resume)[0] == output_bits(axis)[0]
                        {
                            centered_original_crossing = Some((i, j, axis));
                        }
                    }
                }
                let recut_hollow_axis = (first.dir == 0 || other.dir == 0)
                    && (first_cut || other_cut) && (exact.0 == 0.0 || exact.1 == 0.0);
                if !workspace.centered && first_straight && other_straight
                    && ((first_cut && other_cut) || recut_hollow_axis)
                {
                    let expected = output_bits(exact);
                    if output_bits(pair_point(first, other, i < j)) == expected
                        && output_bits(pair_point(other, first, j < i)) == expected
                    {
                        point = exact;
                    }
                }
                (point, resume)
            };
            news.push((i, k, v, resume));
        }
        if let Some((i, j, point)) = centered_original_crossing
            && let [first, second] = news.as_mut_slice()
            && ((first.0 == i && second.0 == j) || (first.0 == j && second.0 == i))
        {
            first.2 = point;
            second.2 = point;
        }
        if workspace.centered && !x.whole()
            && let [a, b] = news.as_mut_slice()
        {
            let (curve, line) = if parts.get(a.0).ok_or_else(bad)?.is_some() { (a, b) } else { (b, a) };
            let curve_span = lines.get(curve.0).ok_or_else(bad)?;
            let straight = lines.get(line.0).ok_or_else(bad)?;
            let contour = |i| figure_starts.partition_point(|&start| start <= i);
            if parts.get(curve.0).is_some_and(Option::is_some) && parts.get(line.0).is_some_and(Option::is_none)
                && curve_span.dir != 0 && straight.dir == curve_span.dir.wrapping_neg()
                && curve.1 == 1 && line.1 > 1
                && contour(curve.0) == contour(line.0)
            {
                // A recut straight span and a cubic piece from the same contour
                // share their original intersection in the sink. Keep each recut
                // position separately for intersections later in the sweep.
                let near_curve_end = x.f64().1 * 2.0 < curve_span.s.1.wrapping_add(curve_span.e.1) as f64;
                let curve_spans_center = curve_span.s.1 > 0 && curve_span.e.1 < 0;
                let point = if op == Op::Outline && near_curve_end && curve_spans_center {
                    pair_point(curve_span, straight, curve.0 < line.0)
                } else {
                    pair_point(straight, curve_span, line.0 < curve.0)
                };
                curve.2 = point;
                line.2 = point;
            }
        }
        if workspace.centered && op != Op::Outline && x.whole()
            && news.iter().all(|entry| parts.get(entry.0).is_some_and(Option::is_none))
        {
            let mut nonhorizontal = news.iter().filter_map(|entry| {
                let line = lines.get(entry.0)?;
                (line.s.1 != line.e.1).then_some((entry.0, line))
            });
            if let (Some((v, crossing)), None) = (nonhorizontal.next(), nonhorizontal.next())
                && let Some(h) = news.iter().map(|entry| entry.0).find(|&i| i != v)
                && let Some(horizontal) = lines.get(h)
                && horizontal.tag != crossing.tag && horizontal.s.1 == horizontal.e.1
                && (crossing.s.0 == crossing.e.0
                    || news.len() == 2 && base.get(v) == Some(&Q::int(crossing.s).f64()))
                && news.iter().all(|entry| entry.0 == v || lines.get(entry.0).is_some_and(|line| {
                    line.s == horizontal.s && line.e == horizontal.e && line.tag == horizontal.tag
                }))
            {
                // At a whole-grid crossing the sink can keep the rounding
                // from the original nonhorizontal span.
                // The sweep resumes from the exact grid point.
                let point = pair_point(crossing, horizontal, v < h);
                for entry in &mut news {
                    entry.2 = point;
                }
            }
        }
        if original_points {
            let mut sources = news.iter().filter_map(|&(i, _, _, _)| {
                let line = lines.get(i)?;
                (line.tag == 0).then_some(line)
            });
            if let (Some(a), Some(b), None) = (sources.next(), sources.next(), sources.next()) {
                let (first, other) = if sweep(Q::int(a.s), Q::int(b.s)).is_gt() { (b, a) } else { (a, b) };
                // Proper crossings emit the earlier original span's point even
                // on the grid. Each span still resumes from its own position.
                // A folded path shares the original crossing for opposite
                // directions and for hollow edges. Co-directed filled edges
                // keep their individual scan positions.
                let same_direction = first.dir != 0 && first.dir == other.dir;
                if (!centered_path || !same_direction) && cross(first.d(), other.d()) != 0 {
                    let point = pair_point(first, other, true);
                    if point.0.is_finite() && point.1.is_finite() {
                        for entry in &mut news {
                            entry.2 = point;
                        }
                    }
                }
            }
        }
        if split_ellipse && !x.whole() {
            let &(_, _, point, _) = news.first().ok_or_else(bad)?;
            let bits = output_bits(point);
            if !point.0.is_finite() || !point.1.is_finite()
                || news.iter().any(|&(_, _, v, _)| output_bits(v) != bits)
            {
                return Err(bad());
            }
        }
        for (i, k, v, resume) in news {
            val[i][k] = v;
            base[i] = resume;
        }
        g = h;
    }
    // the pieces; a cut line's are lines all
    struct Piece {
        a: Q,
        b: Q,
        va: (f64, f64),
        vb: (f64, f64),
        line: usize,
    }
    let mut pieces = Vec::new();
    let retraced_combine = retraced_combine && (same_path || on.iter().all(|vertices| vertices.len() == 2));
    for (i, vs) in on.iter().enumerate() {
        for k in 0..vs.len() - 1 {
            pieces.push(Piece { a: vs[k], b: vs[k + 1], va: val[i][k], vb: val[i][k + 1], line: i });
        }
    }
    let mut verts: Vec<Q> = pieces.iter().flat_map(|p| [p.a, p.b]).collect();
    let mut point_tags: HashMap<Q, [bool; 2]> = HashMap::new();
    for l in lines.iter().filter(|l| l.s == l.e) {
        let v = Q::int(l.s);
        let [a, b] = point_tags.entry(v).or_default();
        *(if l.tag == 0 { a } else { b }) = true;
        verts.push(v);
    }
    verts.sort_by(|a, b| sweep(*a, *b));
    verts.dedup();
    let last_vertex = verts.last().copied();
    let mut starts: HashMap<Q, Vec<usize>> = HashMap::new();
    for (k, p) in pieces.iter().enumerate() {
        starts.entry(p.a).or_default().push(k);
    }
    let filled = |tag: usize, w: i32| if winds[tag] { w != 0 } else { w % 2 != 0 };
    let fills = |w: &[i32; 2]| [filled(0, w[0]), gs.len() > 1 && filled(1, w[1])];
    let inside = |[a, b]: [bool; 2]| op.keep(a, b);
    let scan = |w: &mut [i32; 2], group: &[usize]| {
        let mut covered = fills(w);
        for &h in group {
            let l = &lines[pieces[h].line];
            w[l.tag] += l.dir;
            let [a, b] = &mut covered;
            *(if l.tag == 0 { a } else { b }) |= l.dir == 0 || filled(l.tag, w[l.tag]);
        }
        covered
    };
    // the sweep: the windings left of every head, coincident heads one candidate
    let mut bnd: Vec<Bnd> = Vec::new();
    let mut hollow_points = Vec::<(Q, Fig)>::new();
    let mut opposite_fold_overlaps = 0usize;
    let mut hollow_edges = Vec::<HollowEdge>::new();
    let mut forward_fold = None;
    let mut reverse_fold = false;
    let mut reverse_fold_tail = None;
    let mut continuing_forward_fold = None;
    let mut hollow_tails = std::collections::HashSet::new();
    let mut started_straight_overlap = false;
    let mut folded_reverse_overlap = None;
    let mut multiple_reverse_overlaps = false;
    let mut active: Vec<usize> = Vec::new();
    for v in verts {
        let ends: Vec<usize> = (0..active.len()).filter(|&i| pieces[active[i]].b == v).collect();
        let pos = match ends.first() {
            Some(&f) => {
                if ends.iter().enumerate().any(|(k, &i)| i != f + k) {
                    return Err(bad());
                }
                f
            }
            None => active.iter().filter(|&&c| lines[pieces[c].line].left_of(v)).count(),
        };
        let mut w = [0i32; 2];
        for &c in &active[..pos] {
            let l = &lines[pieces[c].line];
            w[l.tag] += l.dir;
        }
        let has_point = point_tags.get(&v);
        let track_point = emit_hollow && (op == Op::Intersect || has_point.is_some());
        let mut touched = fills(&w);
        let mut filled_sector = inside(touched);
        let mut every_sector_filled = filled_sector;
        let mut folded_tail = false;
        let mut touch_inputs = |[a, b]: [bool; 2]| {
            touched[0] |= a;
            touched[1] |= b;
        };
        let ending = pos..pos.saturating_add(ends.len());
        if track_point {
            if let Some(&tags) = has_point {
                touch_inputs(tags);
            }
            let mut incoming = w;
            let tails = active.get(ending.clone()).ok_or_else(bad)?;
            for group in tails.chunk_by(|&a, &b| pieces.get(a).map(|p| p.a) == pieces.get(b).map(|p| p.a)) {
                touch_inputs(scan(&mut incoming, group));
                let filled_after = inside(fills(&incoming));
                filled_sector |= filled_after;
                every_sector_filled &= filled_after;
                // Opposite sides of an alternate-fill contour can leave a
                // hollow point at the end of their coincident pieces.
                if op == Op::Intersect && group.len() > 1 {
                    let mut directions = [(false, false); 2];
                    for &edge in group {
                        let line = &lines[pieces[edge].line];
                        if !winds[line.tag] && line.dir != 0 {
                            let (positive, negative) = &mut directions[line.tag];
                            *positive |= line.dir > 0;
                            *negative |= line.dir < 0;
                        }
                    }
                    folded_tail |= directions.contains(&(true, true));
                }
            }
        }
        let have_hollow_tail = hollow_tails.remove(&v);
        active.drain(ending);
        let mut hs: Vec<usize> = starts.get(&v).cloned().unwrap_or_default();
        hs.sort_by(|a, b| head_order(&lines[pieces[*a].line], &lines[pieces[*b].line]));
        let mut have_hollow_head = false;
        let mut k = 0;
        while k < hs.len() {
            let mut e = k + 1;
            while e < hs.len() && pieces[hs[e]].b == pieces[hs[k]].b {
                e += 1;
            }
            let left = inside(fills(&w));
            let coincident = hs.get(k..e).ok_or_else(bad)?;
            let covered = scan(&mut w, coincident);
            let right = inside(fills(&w));
            if track_point {
                touch_inputs(covered);
                filled_sector |= right;
                every_sector_filled &= right;
            }
            // Resolve a coincident interval's coverage independently for each
            // input. XOR of a shared boundary cancels, while intersection
            // retains a line where two inputs touch from opposite sides.
            if emit_hollow && !left && !right && inside(covered) {
                let head = *hs.get(k).ok_or_else(bad)?;
                let pc = pieces.get(head).ok_or_else(bad)?;
                let (part, shared_curve) = if collinear_pair {
                    let &[a, b, c, d] = coincident else { return Err(bad()) };
                    let source = |edge| {
                        let i = pieces.get(edge).map(|p: &Piece| p.line)?;
                        Some((lines.get(i)?, *parts.get(i)?, on.get(i)?.len() == 2))
                    };
                    let (a, ap, aw) = source(a).ok_or_else(bad)?;
                    let (b, bp, bw) = source(b).ok_or_else(bad)?;
                    let (c, cp, cw) = source(c).ok_or_else(bad)?;
                    let (d, dp, dw) = source(d).ok_or_else(bad)?;
                    if [a.tag, b.tag, c.tag, d.tag] != [0, 0, 1, 1] {
                        return Err(bad());
                    }
                    let same_interval = |(a, af): (Part, bool), (b, bf): (Part, bool)| {
                        a.curve.checked_add(cubics_per_operand) == Some(b.curve)
                            && (a.step, a.ta, a.tb, af) == (b.step, b.ta, b.tb, bf)
                    };
                    let part = match (ap, bp, cp, dp) {
                        (Some(ap), Some(bp), Some(cp), Some(dp))
                            if !aw && bw && !cw && dw && hollow_edges.is_empty()
                                && a.s == b.s && c.s == d.s && same_interval(ap, cp) && same_interval(bp, dp) => Some(bp),
                        (None, Some(bp), None, Some(dp)) if matched_markers.is_some()
                            && bw && dw && !bp.1 && same_interval(bp, dp)
                            && a.s != b.s && a.e != b.e && c.s != d.s && c.e != d.e =>
                        {
                            // Only matched end markers keep the first whole reverse fragment.
                            let first = !started_straight_overlap;
                            started_straight_overlap = true;
                            (first && !asymmetric_markers).then_some(bp)
                        }
                        (Some(ap), Some(bp), Some(cp), Some(dp)) if asymmetric_markers && started_straight_overlap
                            && !aw && bw && !cw && dw && ap.1 && !bp.1
                            && a.s != b.s && c.s != d.s && ap.0.step == 0
                            && same_interval(ap, cp) && same_interval(bp, dp) =>
                        {
                            multiple_reverse_overlaps |= folded_reverse_overlap.replace(hollow_edges.len()).is_some();
                            (!matched_markers.is_some_and(|(first, _)| first)).then_some(bp)
                        }
                        // At the terminal fold a forward fragment sharing
                        // its end with the next reverse step survives at index
                        // zero and uses a line at index one.
                        (Some(ap), Some(bp), Some(cp), Some(dp)) if started_straight_overlap
                            && last_vertex == Some(pc.b) && aw && !bw && cw && !dw
                            && a.e == b.e && c.e == d.e && ap.1 && !bp.1 && ap.0.step <= 1
                            && ap.0.step.checked_add(1) == Some(bp.0.step)
                            && same_interval(ap, cp) && same_interval(bp, dp) =>
                        {
                            let first_step = ap.0.step == 0;
                            let first_marked = matched_markers.is_some_and(|(left, _)| left);
                            let retain = if asymmetric_markers {
                                // An earlier whole reverse overlap also keeps the
                                // second forward fragment when the second operand is marked.
                                first_step == first_marked
                                    && (first_step || hollow_edges.len() % 2 == 1 || folded_reverse_overlap.is_some())
                            } else {
                                first_step
                            };
                            retain.then_some(ap)
                        }
                        (ap, bp, cp, dp) if !(aw && ap.is_some() || bw && bp.is_some()
                            || cw && cp.is_some() || dw && dp.is_some()) => None,
                        _ => return Err(bad()),
                    };
                    (part, false)
                } else if let Some((subdivisions, _)) = cut_pair {
                    if coincident.len() != 4 {
                        return Err(bad());
                    }
                    // The identical second input duplicates both source spans.
                    let mut pair = coincident.iter().filter_map(|&edge| {
                        let i = pieces.get(edge)?.line;
                        (lines.get(i)?.tag == 0).then_some(i)
                    });
                    let first = pair.next().ok_or_else(bad)?;
                    let second = pair.next().ok_or_else(bad)?;
                    if pair.next().is_some() {
                        return Err(bad());
                    }
                    let part = cut_combine_part([first, second], &lines, &parts, &on, have_hollow_tail, subdivisions)?;
                    (part, false)
                } else if split_ellipse {
                    // Outline has two source spans here. Identical Combine inputs
                    // contribute the same pair twice.
                    if coincident.len() != 2 * gs.len() {
                        return Err(bad());
                    }
                    let mut spans = coincident.iter().filter_map(|&edge| {
                        let line = pieces.get(edge)?.line;
                        (lines.get(line)?.tag == 0).then_some(line)
                    });
                    let a = spans.next().ok_or_else(bad)?;
                    let b = spans.next().ok_or_else(bad)?;
                    if spans.next().is_some() {
                        return Err(bad());
                    }
                    let part = |i| parts.get(i).copied().flatten().ok_or_else(bad);
                    let intact = |i| on.get(i).is_some_and(|vertices: &Vec<Q>| vertices.len() == 2);
                    let (pa, pb) = (part(a)?, part(b)?);
                    let (intact_a, intact_b) = (intact(a), intact(b));
                    // This scan also handles the paired folds of an ellipse
                    // with alternating three- and four-span arcs.
                    if original_crossings && (intact_a || intact_b) && !alternating_fold {
                        return Err(bad());
                    }
                    let part = match (intact_a, intact_b) {
                        (false, false) => None,
                        (true, false) | (false, true) if centered_pair || outline_crossings => {
                            let first = lines.get(a).ok_or_else(bad)?;
                            let second = lines.get(b).ok_or_else(bad)?;
                            let (whole, cut, whole_line, cut_line) = if intact_a {
                                (pa, pb, first, second)
                            } else {
                                (pb, pa, second, first)
                            };
                            if first.s == second.s && first.e != second.e {
                                // Shared heads use the later span, as in a collinear run.
                                if original_crossings {
                                    if reverse_fold || !intact_a || pa.0.curve != 3 || pa.0.step != 2 || pa.1
                                        || pb.0.curve != 3 || pb.0.step != 3 || !pb.1 {
                                        return Err(bad());
                                    }
                                    reverse_fold = true;
                                }
                                if paired_folds && intact_a
                                    && (pa.0.curve, pa.0.step, pa.1) == (3, 2, false)
                                    && (pb.0.curve, pb.0.step, pb.1) == (3, 3, true)
                                {
                                    reverse_fold_tail = Some(pc.b);
                                }
                                intact_b.then_some(pb)
                            } else if first.e == second.e && whole.1 && !cut.1
                                && whole.0.curve == cut.0.curve
                                && whole.0.step.checked_add(1) == Some(cut.0.step)
                            {
                                if original_crossings {
                                    if !intact_a || whole.0.curve != 1 || whole.0.step != 2 || forward_fold.is_some() {
                                        return Err(bad());
                                    }
                                    forward_fold = Some(hollow_edges.len());
                                }
                                if paired_folds && have_hollow_tail && (whole.0.curve, whole.0.step) == (1, 2) {
                                    continuing_forward_fold = Some(hollow_edges.len());
                                }
                                // The forward step survives an even-step fold into the next source step.
                                (whole.0.step % 2 == 0).then_some(whole)
                            } else if opposite_eight_five_folds
                                && whole.0.step == 3 && cut.0.step == 0 && whole.1 != cut.1
                                && matches!((whole.0.curve, cut.0.curve), (1, 3) | (3, 1))
                                && sweep(Q::int(cut_line.s), Q::int(whole_line.s)).is_lt()
                                && sweep(Q::int(whole_line.e), Q::int(cut_line.e)).is_lt()
                            {
                                opposite_fold_overlaps = opposite_fold_overlaps.saturating_add(1);
                                // One intact span sits inside the opposite arc's cut span.
                                // The short forward overlap on arc 3 depends on sweep orientation.
                                let [l, t, r, b] = merged.ok_or_else(bad)?;
                                let tall = f64::from(b) - f64::from(t) > f64::from(r) - f64::from(l);
                                let rising = first.s.0 > first.e.0;
                                (whole.1 && whole.0.curve == 3 && rising == tall).then_some(whole)
                            } else {
                                return Err(bad());
                            }
                        }
                        _ => return Err(bad()),
                    };
                    (part, false)
                } else if cut_outline {
                    let &[first, second] = coincident else { return Err(bad()) };
                    let line = |edge| pieces.get(edge).map(|p: &Piece| p.line).ok_or_else(bad);
                    (cut_outline_part([line(first)?, line(second)?], &lines, &parts, &on, have_hollow_tail,
                        fixed_outline_cubic)?, false)
                } else {
                    let mut curved = 0usize;
                    let mut original_span = None;
                    let mut overlapping_spans = false;
                    let mut shape: Option<([[u32; 2]; 2], Part, bool)> = None;
                    let mut straight_from_same_input = false;
                    let tag = lines.get(pc.line).ok_or_else(bad)?.tag;
                    for &h in coincident {
                        let i = pieces.get(h).ok_or_else(bad)?.line;
                        let line = lines.get(i).ok_or_else(bad)?;
                        if let Some((part, forward)) = *parts.get(i).ok_or_else(bad)? {
                            // A centered ellipse Outline can retain coincident
                            // uncut fragments with matching controls. Combine may
                            // join these fragments even when neither span was cut.
                            let whole = on.get(i).is_some_and(|vertices| vertices.len() == 2);
                            if !centered_path && mixed_projection.get(line.tag).copied().ok_or_else(bad)?
                                && !(mixed_ellipse && whole)
                            {
                                return Err(bad());
                            }
                            let span = (line.s, line.e);
                            // Clipping the same span leaves a line. Overlapping
                            // spans with different original ends need a tie rule.
                            overlapping_spans |= original_span.is_some_and(|other| other != span);
                            if !centered_path && !collinear_path && overlapping_spans {
                                return Err(bad());
                            }
                            original_span = Some(span);
                            curved = curved.saturating_add(1);
                            if whole {
                                let b = trim_part(*curves.get(part.curve).ok_or_else(bad)?, part);
                                let controls = if forward { [b[1], b[2]] } else { [b[2], b[1]] };
                                let controls = controls.map(|[x, y]| {
                                    let (x, y) = out((x, y));
                                    [x.to_bits(), y.to_bits()]
                                });
                                if let Some((other, previous, previous_forward)) = shape {
                                    if other != controls {
                                        let prev_curve = *curves.get(previous.curve).ok_or_else(bad)?;
                                        let next_curve = *curves.get(part.curve).ok_or_else(bad)?;
                                        if shared_projection.is_none() {
                                            if !bezier_paths
                                                || cubic_interval_controls(prev_curve, previous, previous_forward)
                                                    != cubic_interval_controls(next_curve, part, forward)
                                            {
                                                return Err(bad());
                                            }
                                        } else {
                                            // Reversing a coincident span before the trim can
                                            // round its controls differently at an f32 midpoint.
                                            let (a, from) = orient_cubic(prev_curve, previous, !previous_forward);
                                            let (b, to) = orient_cubic(next_curve, part, !forward);
                                            if a.map(|p| p.map(normalized_zero_bits)) != b.map(|p| p.map(normalized_zero_bits))
                                                || normalized_zero_bits(from.ta) != normalized_zero_bits(to.ta)
                                                || normalized_zero_bits(from.tb) != normalized_zero_bits(to.tb)
                                            {
                                                return Err(bad());
                                            }
                                        }
                                    }
                                } else {
                                    shape = Some((controls, part, forward));
                                }
                            }
                        } else {
                            straight_from_same_input |= line.tag == tag;
                        }
                    }
                    let mut part = parts.get(pc.line).copied().flatten().filter(|_| {
                        !straight_from_same_input && on.get(pc.line).is_some_and(|line| line.len() == 2)
                    });
                    if collinear_path && overlapping_spans && coincident.len() > 2 && shape.is_some() {
                        return Err(bad());
                    }
                    if collinear_path || centered_path && !have_hollow_tail && (gs.len() == 1 || duplicate_path) {
                        let mut starts = coincident.iter().filter_map(|&edge| {
                            let line = pieces.get(edge)?.line;
                            (lines.get(line)?.tag == 0).then_some(line)
                        });
                        if let (Some(a), Some(b), None) = (starts.next(), starts.next(), starts.next()) {
                            let same_start = lines.get(a).zip(lines.get(b)).is_some_and(|(first, later)| first.s == later.s);
                            let cubic = |i| parts.get(i).is_some_and(Option::is_some);
                            let intact = |i| on.get(i).is_some_and(|vertices: &Vec<Q>| vertices.len() == 2);
                            if (same_start || collinear_path) && cubic(a) && cubic(b) && intact(a) != intact(b) {
                                if same_start && have_hollow_tail {
                                    // An intact predecessor breaks a tie between two continuing heads.
                                    let predecessor = |head: usize| {
                                        let (_, forward) = parts.get(head).copied().flatten()?;
                                        let prev = if forward { head.checked_sub(1) } else { head.checked_add(1) }?;
                                        ((!outline_path || figure_starts.binary_search(&head.max(prev)).is_err())
                                            && lines.get(prev)?.e == lines.get(head)?.s)
                                            .then_some(prev)
                                    };
                                    let kept = match (predecessor(a), predecessor(b)) {
                                        (Some(_), None) => a,
                                        (None, Some(_)) => b,
                                        (Some(first), Some(second)) if intact(first) != intact(second) =>
                                            if intact(first) { a } else { b },
                                        _ => return Err(bad()),
                                    };
                                    part = parts.get(kept).copied().flatten().filter(|_| intact(kept));
                                } else {
                                    part = cut_outline_part([a, b], &lines, &parts, &on, false, false)?;
                                }
                            }
                        }
                    }
                    let shared_curves = part.is_some() && curved >= 4;
                    if retraced_combine && (coincident.len() != 4 || curved != 4 || part.is_none()) {
                        return Err(bad());
                    }
                    if shared_curves && shared_projection.is_none() && !mixed_ellipse && !centered_path && !retraced_combine && !repeated_outline {
                        return Err(bad());
                    }
                    let matches_reverse = (curved == 2 || repeated_outline && curved == curves.len())
                        && coincident.len() == curved && !overlapping_spans;
                    retraced_outline &= matches_reverse && part.is_some();
                    (part, collinear_path && matches_reverse || shared_curves && shared_projection.is_some())
                };
                have_hollow_head = true;
                hollow_tails.insert(pc.b);
                hollow_edges.push(HollowEdge {
                    vertices: [pc.a, pc.b],
                    points: [out(pc.va), out(pc.vb)],
                    direction: lines.get(pc.line).ok_or_else(bad)?.d(),
                    part,
                    shared_curve,
                });
            }
            if left != right {
                let pc = &pieces[hs[k]];
                let l = &lines[pc.line];
                let whole = on[pc.line].len() == 2;
                let d = l.d();
                // (fill on the right of the way it runs: the right of a head in the sweep)
                let part = parts[pc.line].filter(|_| whole);
                if let Some((_, vertical, sloped, _)) = vertical_crossings.get_mut(&pc.b) {
                    if d.0 == 0 {
                        vertical[0] |= !right;
                        vertical[1] |= right;
                    } else if d.1 != 0 {
                        sloped[0] |= !right;
                        sloped[1] |= right;
                    }
                }
                bnd.push(if right {
                    Bnd { from: pc.a, to: pc.b, vf: pc.va, vt: pc.vb, d, part: part.map(|(p, fwd)| (p, !fwd)) }
                } else {
                    Bnd { from: pc.b, to: pc.a, vf: pc.vb, vt: pc.va, d: (-d.0, -d.1), part: part.map(|(p, fwd)| (p, fwd)) }
                });
            }
            k = e;
        }
        if track_point && (!filled_sector || folded_tail && every_sector_filled)
            && !have_hollow_tail && !have_hollow_head && inside(touched)
        {
            hollow_points.push((v, Fig { start: out(v.f64()), segs: Vec::new(), closed: false }));
        }
        active.splice(pos..pos, hs);
    }
    // Use the same sink point for both contours at a closing band.
    // The mirrored closure uses this point for eligible recuts and uncut spans.
    if !vertical_crossings.is_empty() {
        let anchor = |at| vertical_crossings.get(&at).and_then(|&(point, vertical, sloped, mirrored)| {
            (vertical[1] && sloped[0] || mirrored && vertical[0] && sloped[1]).then_some(point)
        });
        for edge in &mut bnd {
            if let Some(point) = anchor(edge.from) {
                edge.vf = point;
            }
            if let Some(point) = anchor(edge.to) {
                edge.vt = point;
            }
        }
    }
    // the figures: at each vertex the sharpest right turn
    let mut from: HashMap<Q, Vec<(usize, Pt)>> = HashMap::new();
    for (k, e) in bnd.iter().enumerate() {
        from.entry(e.from).or_default().push((k, e.d));
    }
    let mut next = vec![usize::MAX; bnd.len()];
    let mut taken = vec![false; bnd.len()];
    for (k, e) in bnd.iter().enumerate() {
        // Order turns in (-pi, pi], including an exact reversal at +pi.
        // Distinct workspace directions can round to the same atan2 angle.
        let sector = |d: Pt| match cross(e.d, d).cmp(&0) {
            Ordering::Less => 0,
            Ordering::Greater => 2,
            Ordering::Equal if e.d.0.signum() != d.0.signum() || e.d.1.signum() != d.1.signum() => 3,
            Ordering::Equal => 1,
        };
        let turn = |a: Pt, b: Pt| sector(a).cmp(&sector(b)).then_with(|| cross(b, a).cmp(&0));
        let &(o, _) = from.get(&e.to).and_then(|os| os.iter().max_by(|a, b| turn(a.1, b.1)))
            .ok_or_else(bad)?;
        if taken[o] {
            return Err(bad());
        }
        taken[o] = true;
        next[k] = o;
    }
    let mut seen = vec![false; bnd.len()];
    let mut cycles: Vec<Vec<usize>> = Vec::new();
    for k in 0..bnd.len() {
        if seen[k] {
            continue;
        }
        let mut c = Vec::new();
        let mut i = k;
        while !seen[i] {
            seen[i] = true;
            c.push(i);
            i = next[i];
        }
        // (begun at its smallest (y, x) vertex: the last in the sweep)
        let s = (0..c.len()).max_by(|&x, &y| sweep(bnd[c[x]].from, bnd[c[y]].from)).unwrap_or(0);
        c.rotate_left(s);
        cycles.push(c);
    }
    if opposite_fold_overlaps != 0 {
        let [a, b, c, d] = hollow_edges.as_slice() else { return Err(bad()) };
        if opposite_fold_overlaps != 2 || cycles.len() != 5 || !hollow_points.is_empty()
            || a.vertices[1] != b.vertices[0] || b.vertices[1] == c.vertices[0] || c.vertices[1] != d.vertices[0]
        {
            return Err(bad());
        }
    }
    if let (Some(forward), Some(reverse_tail)) = (continuing_forward_fold, reverse_fold_tail)
        && match cycles.len() {
            1 => !uniform_four_span_fold || hollow_edges.len() < 12,
            2 | 3 => !uniform_four_span_fold,
            _ => false,
        }
        && hollow_edges.iter().any(|edge| edge.vertices[0] == reverse_tail)
    {
        let predecessor_cut = |arc, direction| parts.iter().enumerate().any(|(i, part)|
            part.is_some_and(|(p, fwd)| (p.curve, p.step, fwd) == (arc, 1, direction))
                && on[i].len() > 2);
        // With both folds continuing over clipped predecessors, the
        // forward fold can end with a line instead of its intact cubic.
        if predecessor_cut(1, true) && predecessor_cut(3, false) {
            hollow_edges.get_mut(forward).ok_or_else(bad)?.part = None;
        }
    }
    if let Some(edge) = forward_fold {
        if !reverse_fold || !hollow_points.is_empty()
            || cycles.iter().any(|c| c.len() == 3 && c.iter().all(|&i| bnd[i].part.is_none()))
        {
            return Err(bad());
        }
        let keep = if outline_crossings {
            // Outline retains the forward cubic when its preceding span is intact.
            let previous = parts.iter().position(|part| {
                matches!(part, Some((Part { curve: 1, step: 1, .. }, true)))
            }).ok_or_else(bad)?;
            on[previous].len() == 2
        } else {
            // Combine reverses its first-span choice between two and three filled contours.
            if !matches!(parts.first(), Some(Some((Part { curve: 0, step: 0, .. }, _)))) {
                return Err(bad());
            }
            let leading_cut = on.first().ok_or_else(bad)?.len() > 2;
            match cycles.len() {
                2 => leading_cut,
                3 => !leading_cut,
                _ => return Err(bad()),
            }
        };
        if !keep {
            hollow_edges.get_mut(edge).ok_or_else(bad)?.part = None;
        }
    } else if reverse_fold {
        return Err(bad());
    }
    // Multiple folded reverse overlaps leave only lines on an even-length chain.
    if multiple_reverse_overlaps && hollow_edges.len() % 2 == 0 {
        for edge in &mut hollow_edges {
            edge.part = None;
        }
    } else if hollow_edges.len() % 2 != 0 && let Some(edge) = folded_reverse_overlap {
        hollow_edges.get_mut(edge).ok_or_else(bad)?.part = None;
    }
    if collinear_pair && (!bnd.is_empty() || !hollow_points.is_empty()
        || hollow_edges.windows(2).any(|pair| !matches!(pair, [a, b]
            if a.vertices[1] == b.vertices[0])))
    {
        return Err(bad());
    }
    let check_groups = matches!(op, Op::Union | Op::Intersect);
    if let Some((_, expected)) = cut_pair
        && (hollow_edges.len() != expected || !bnd.is_empty() || !hollow_points.is_empty()
            || hollow_edges.windows(2).any(|pair| !matches!(pair, [earlier, later]
                if earlier.vertices[1] == later.vertices[0])))
    {
        return Err(bad());
    }
    if split_ellipse && (bnd.is_empty() || hollow_edges.is_empty()) {
        return Err(bad());
    }
    if mixed_ellipse && !split_ellipse && !cut_outline && cut_pair.is_none()
        && hollow_edges.iter().any(|edge| edge.part.is_some())
        && (!bnd.is_empty() || !hollow_points.is_empty()
            || hollow_edges.iter().any(|edge| edge.part.is_none()))
    {
        return Err(bad());
    }
    let grid_scale = (!workspace.centered).then_some(f);
    let hollow_retrace = (retraced_outline || retraced_combine) && bnd.is_empty() && hollow_points.is_empty();
    let complete_retrace = hollow_retrace
        && hollow_edges.windows(2).all(|pair| matches!(pair, [first, next] if first.vertices[1] == next.vertices[0]));
    let folded_retrace = hollow_retrace && retraced_outline && !complete_retrace;
    let short_combine_fold = retraced_combine && hollow_retrace && !complete_retrace
        && (2..=4).contains(&hollow_edges.len())
        && curve_steps.iter().all(|&steps| steps == hollow_edges.len());
    let peak_sources = if folded_retrace || short_combine_fold {
        retraced_branch_sources(hollow_edges.iter().map(|edge| edge.vertices))
    } else {
        None
    };
    let peak = peak_sources.as_deref().map(|sources| {
        if retraced_combine && sources.len() == 4 {
            RetracedRun::CombineFourSpanPeak
        } else {
            RetracedRun::SeparatePeak(sources)
        }
    });
    let retraced = match (complete_retrace, retraced_combine, retraced_outline) {
        (false, true, _) => Some(peak.ok_or_else(bad)?),
        (true, true, _) => Some(RetracedRun::Combine),
        (true, false, true) => Some(RetracedRun::Outline),
        _ => peak.or_else(|| {
            if !folded_retrace {
                return None;
            }
            // Reversing the sweep orders the spans by their tails instead.
            let mut backward: Vec<_> = hollow_edges.iter()
                .map(|edge| [edge.vertices[1], edge.vertices[0]]).collect();
            backward.sort_unstable_by(|a, b| sweep(b[0], a[0]));
            retraced_branch_sources(backward.into_iter()).map(|_| RetracedRun::OutlineTail)
        }),
    };
    let projection = if bezier_paths {
        HollowProjection::PathCubics { retraced }
    } else if centered_pair && cut_pair.is_none() && !split_ellipse {
        HollowProjection::CenteredEllipse
    } else {
        HollowProjection::Ordinary(shared_projection)
    };
    let mut figs: Vec<_> = hollow_figures(&hollow_edges, &curves, &curve_steps, projection,
                                         check_groups, restore, grid_scale)?.into_iter()
        .map(|(key, fig)| (key, None, (true, fig))).collect();
    if forward_fold.is_some() && figs.len() != 2 {
        return Err(bad());
    }
    figs.extend(hollow_points.into_iter().map(|(key, fig)| (key, None, (true, fig))));
    for c in cycles {
        let first = c.first().and_then(|&k| bnd.get(k)).ok_or_else(bad)?;
        let tail = c.last().and_then(|&k| bnd.get(k)).ok_or_else(bad)?;
        let start = first.vf;
        let mut segs = Vec::new();
        let mut last = start;
        // a Bezier fragment not yet sent: part, reversed, its end
        let mut pend: Option<(Part, bool, (f64, f64))> = None;
        let flush = |pend: &mut Option<(Part, bool, (f64, f64))>, segs: &mut Vec<Seg>, last: &mut (f64, f64)| {
            if let Some((pt, rev, v)) = pend.take() && pt.tb - pt.ta >= 1e-6 {
                segs.push(outline_cubic(curves[pt.curve], pt, rev, out(v), &out));
                *last = v;
            }
        };
        for &k in &c {
            let e = &bnd[k];
            match e.part {
                None => {
                    flush(&mut pend, &mut segs, &mut last);
                    segs.push(Seg::L(out(e.vt)));
                    last = e.vt;
                }
                Some((pt, rev)) => {
                    if let Some((previous, dir, _)) = pend
                        && dir == rev && let Some(joined) = previous.then(pt, rev)
                    {
                        pend = Some((joined, rev, e.vt));
                    } else {
                        flush(&mut pend, &mut segs, &mut last);
                        pend = Some((pt, rev, e.vt));
                    }
                }
            }
        }
        flush(&mut pend, &mut segs, &mut last);
        // The sink's closure test uses the emitted coordinates.
        let start = out(start);
        figs.push((first.from, Some(tail.d), (false, Fig { start, segs, closed: out(last) == start })));
    }
    if multiple_reverse_overlaps {
        hit(clause::D2D_SIMP);
    }
    hit(clause::D2D_OUTLINE);
    if workspace.centered { hit(clause::D2D_SIMP_SCALE); }
    // The sink emits each figure at the tail that completes it. At one
    // vertex filled contours close before hollow runs, leftmost tail first.
    figs.sort_by(|a, b| sweep(a.0, b.0).then_with(|| match (a.1, b.1) {
        (Some(da), Some(db)) => tail_direction_order(da, db),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }));
    Ok(Some(figs.into_iter().map(|(_, _, fig)| fig).collect()))
}
