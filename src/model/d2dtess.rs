//! Direct2D's ID2D1Geometry::Tessellate: the fill tessellator of d2d1.dll's scanner, from the
//! clean-room notes (D2D.TESS). The figures are snapped to the 1/64 grid as integers, cut where
//! they cross or touch, and swept vertex by vertex from the largest (y, x) down; each filled
//! band between a left and a right boundary keeps the chain of its vertices not yet cut into
//! triangles, and every vertex added to an end cuts off the ears that turn the right way.
//! Triangles come out as they are cut.

use std::cmp::Ordering;
use std::collections::HashMap;

use super::d2d::{apply, bounds, bounds_all, curve_points, for_each_flattened_point, shape, Fig, Geom, Seg, P};
use super::wide::W;
use super::{Fail, Res};
use crate::spec::{clause, hit, open};

pub(crate) type I = i128;
type Crossings = HashMap<Q, Vec<(usize, I, I, usize)>>;

/// a point of the workspace as an exact fraction (x / d, y / d), d > 0, in lowest terms
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Q {
    pub x: W,
    pub y: W,
    pub d: W,
}

impl Q {
    pub fn int(p: Pt) -> Q {
        Q { x: W::from(p.0), y: W::from(p.1), d: W::ONE }
    }

    pub fn new(x: W, y: W, d: W) -> Q {
        let g = W::gcd(W::gcd(x, y), d).max(W::ONE);
        let g = if d.is_neg() { -g } else { g };
        Q { x: W::div(x, g), y: W::div(y, g), d: W::div(d, g) }
    }

    /// whether it is a workspace point (an integer one)
    pub fn whole(&self) -> bool {
        self.d == W::ONE
    }

    /// the point in f64, each coordinate's numerator and denominator rounded
    pub fn f64(&self) -> (f64, f64) {
        if self.whole() { (self.x.to_f64(), self.y.to_f64()) } else { (self.x.to_f64() / self.d.to_f64(), self.y.to_f64() / self.d.to_f64()) }
    }
}

pub(crate) fn compare_x(a: Q, b: Q) -> Ordering {
    (a.x * b.d).cmp(&(b.x * a.d))
}

/// the sweep order: Less when `a` comes first (larger y, then larger x); the products (about
/// 2^246 at most) fit
pub(crate) fn sweep(a: Q, b: Q) -> Ordering {
    sweep_row(a, b).then_with(|| compare_x(b, a))
}

pub(crate) fn sweep_row(a: Q, b: Q) -> Ordering {
    (b.y * a.d).cmp(&(a.y * b.d))
}

/// CLineSegmentIntersection's fraction along `l` of its crossing with `o`, in f64 as Windows
/// computes it: the pair as A -> B and C -> D (each from its earlier end), `first` whether `l`
/// is A -> B; den = AB x DC, along AB AC x DC / den, along CD AB x AC / den, clamped to [0, 1]
fn pair_lambda(l: &Line, o: &Line, first: bool) -> f64 {
    let f = |p: Pt| (p.0 as f64, p.1 as f64);
    let (ab, cd) = if first { (l, o) } else { (o, l) };
    let (a, b, c, d) = (f(ab.s), f(ab.e), f(cd.s), f(cd.e));
    let v_ab = (b.0 - a.0, b.1 - a.1);
    let v_dc = (c.0 - d.0, c.1 - d.1);
    let v_ac = (c.0 - a.0, c.1 - a.1);
    let den = v_ab.0 * v_dc.1 - v_ab.1 * v_dc.0;
    let num = if first { v_ac.0 * v_dc.1 - v_ac.1 * v_dc.0 } else { v_ab.0 * v_ac.1 - v_ac.0 * v_ab.1 };
    (num / den).clamp(0.0, 1.0)
}

/// Evaluate the crossing from one line's original endpoints.
pub(crate) fn pair_point(l: &Line, other: &Line, first: bool) -> (f64, f64) {
    span_point(l, pair_lambda(l, other, first))
}

fn span_point(l: &Line, lambda: f64) -> (f64, f64) {
    let (sx, sy, ex, ey) = (l.s.0 as f64, l.s.1 as f64, l.e.0 as f64, l.e.1 as f64);
    ((ex - sx) * lambda + sx, (ey - sy) * lambda + sy)
}

/// an integer workspace point
pub(crate) type Pt = (I, I);

pub(crate) fn cross(a: Pt, b: Pt) -> I {
    a.0 * b.1 - a.1 * b.0
}

/// an input segment, `s` the end swept first; `dir` +1 when the figure runs from s to e
pub(crate) struct Line {
    pub s: Pt,
    pub e: Pt,
    pub dir: i32,
    /// Source contour for Tessellate, or input geometry for Combine.
    pub tag: usize,
}

impl Line {
    pub fn d(&self) -> Pt {
        (self.e.0 - self.s.0, self.e.1 - self.s.1)
    }

    /// whether the point is right of the line (the line passes left of it)
    pub fn left_of(&self, v: Q) -> bool {
        let d = self.d();
        let w = W::from;
        w(d.0) * (v.y - w(self.s.1) * v.d) - w(d.1) * (v.x - w(self.s.0) * v.d) > W::ZERO
    }
}

/// tails left to right: by dx / dy of the way back to the earlier end, a horizontal one last
pub(crate) fn tail_order(a: &Line, b: &Line) -> Ordering {
    tail_direction_order(a.d(), b.d())
}

pub(crate) fn tail_direction_order(da: Pt, db: Pt) -> Ordering {
    // (the way back is -d, dy > 0)
    match (da.1 == 0, db.1 == 0) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => (da.0 * db.1).cmp(&(db.0 * da.1)),
    }
}

/// heads left to right: by dx / -dy of the first edge, a horizontal one first
pub(crate) fn head_order(a: &Line, b: &Line) -> Ordering {
    head_direction_order(a.d(), b.d())
}

pub(crate) fn head_direction_order(da: Pt, db: Pt) -> Ordering {
    match (da.1 == 0, db.1 == 0) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => (da.0 * -db.1).cmp(&(db.0 * -da.1)),
    }
}

/// a piece of a line between two of the vertices on it
struct Edge {
    a: Q,
    b: Q,
    line: usize,
}

/// an active chain: its edge and its classification
#[derive(Clone, Copy)]
struct Chain {
    edge: usize,
    usable: bool,
    /// the fill is on its right (a band's left boundary)
    left: bool,
    /// the end of its band's vertex list it holds
    r: Option<usize>,
}

#[derive(Clone, Copy)]
struct BandPosition {
    event: usize,
    crossing_row: Option<usize>,
    right_intersection: Option<(f64, f64)>,
    horizontal_ear_y: Option<f64>,
    horizontal_span: Option<usize>,
    ear_crossing: Option<EarCrossing>,
}

#[derive(Clone, Copy)]
struct EarCrossing {
    exact: (f64, f64),
    left: (f64, f64),
    right: (f64, f64),
}

/// Two grid vertices can follow a crossing while the band retains the
/// crossing from its previous boundary. Choose its coordinates for the
/// determinant only. Emission still uses the stored points.
fn cubic_ear_vertex(
    left: bool, [p, a, b]: [(f64, f64); 3], [incoming, middle, oldest]: [BandPosition; 3], cross: f64,
) -> (f64, f64) {
    let Some(crossing) = oldest.ear_crossing else { return b };
    if incoming.crossing_row.is_some() || middle.crossing_row.is_some() || !(p.1 < a.1 && a.1 < b.1) {
        return b;
    }
    let gap = incoming.event.saturating_sub(middle.event);
    let rightward = p.0 < a.0 && a.0 < b.0;
    let leftward = p.0 > a.0 && a.0 > b.0;
    if middle.event.checked_sub(1) != Some(oldest.event) {
        // At a later right-side ear, a left-span crossing can still use its
        // exact coordinates after other vertices were swept between them.
        let use_exact = !left && cross >= 0.0 && gap >= 5 && rightward
            && b.0 < 0.0 && a.1 <= 0.0 && a.1.abs() < b.1 && b == crossing.left;
        return if use_exact { crossing.exact } else { b };
    }
    if left {
        if gap >= 3 && (rightward && p.0 < 0.0 || leftward && a.0 <= 0.0) {
            return crossing.right;
        }
        if gap >= 3 && p.0 > 0.0 && a.0 > 0.0 && b.0 > 0.0 && a.1 == 0.0
            && (cross < 0.0 || leftward)
        {
            return crossing.left;
        }
    } else if cross >= 0.0 {
        if rightward && p.0 < 0.0 && a.0 >= 0.0 {
            if gap >= 3 && p.1 < 0.0 && a.1 > 0.0 {
                return if a.0 == 0.0 { crossing.left } else { crossing.exact };
            }
            if gap == 1 && a.1 == 0.0 { return crossing.right; }
        }
        if gap >= 3 && rightward && p.0 > 0.0 && p.1 < 0.0 && a.1.partial_cmp(&1.0) == Some(Ordering::Equal) {
            return crossing.left;
        }
    }
    b
}

/// a vertex of a band's list
struct Node {
    v: (f64, f64),
    position: BandPosition,
    prev: Option<usize>,
    next: Option<usize>,
}

struct Bands {
    nodes: Vec<Node>,
    out: Vec<[(f64, f64); 3]>,
    centered_cubic: bool,
}

fn bad() -> Fail {
    Fail::Unmodeled(open::D2D_SIMP)
}

impl Bands {
    fn node(&mut self, v: (f64, f64), position: BandPosition) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node { v, position, prev: None, next: None });
        id
    }

    fn get(&self, id: usize) -> Res<&Node> {
        self.nodes.get(id).ok_or_else(bad)
    }

    fn get_mut(&mut self, id: usize) -> Res<&mut Node> {
        self.nodes.get_mut(id).ok_or_else(bad)
    }

    fn link(&mut self, before: usize, after: usize) -> Res<()> {
        self.get_mut(before)?.next = Some(after);
        self.get_mut(after)?.prev = Some(before);
        Ok(())
    }

    /// AddLeft / AddRight: the vertex at the chain's end of its band, ears cut while the
    /// cross product is below zero (f64, strict; empty triangles of rounded crossings too)
    fn add(&mut self, c: &mut Chain, p: (f64, f64), position: BandPosition) -> Res<()> {
        let end = c.r.ok_or_else(bad)?;
        let r = self.node(p, position);
        let py = position.horizontal_ear_y.unwrap_or(p.1);
        if c.left {
            self.link(r, end)?;
            while let Some(a) = self.get(r)?.next && let Some(b) = self.get(a)?.next {
                let (av, bv) = (self.get(a)?, self.get(b)?);
                let (aa, bb) = (av.v, bv.v);
                let ay = av.position.horizontal_ear_y.unwrap_or(aa.1);
                let by = bv.position.horizontal_ear_y.unwrap_or(bb.1);
                let (dx, dy) = (aa.0 - p.0, ay - py);
                let cr = (by - ay) * dx - dy * (bb.0 - aa.0);
                let (bx, by) = cubic_ear_vertex(true, [(p.0, py), (aa.0, ay), (bb.0, by)], [position, av.position, bv.position], cr);
                let cr = (by - ay) * dx - dy * (bx - aa.0);
                if !(cr < 0.0) {
                    break;
                }
                self.out.push([aa, p, bb]);
                self.link(r, b)?;
            }
        } else {
            self.link(end, r)?;
            while let Some(a) = self.get(r)?.prev && let Some(b) = self.get(a)?.prev {
                let (av, bv) = (self.get(a)?, self.get(b)?);
                let (aa, bb) = (av.v, bv.v);
                let ay = av.position.horizontal_ear_y.unwrap_or(aa.1);
                let by = bv.position.horizontal_ear_y.unwrap_or(bb.1);
                let (dx, dy) = (p.0 - aa.0, py - ay);
                let cr = (aa.0 - bb.0) * dy - (ay - by) * dx;
                let (bx, ear_y) = cubic_ear_vertex(false, [(p.0, py), (aa.0, ay), (bb.0, by)], [position, av.position, bv.position], cr);
                let cr = (aa.0 - bx) * dy - (ay - ear_y) * dx;
                if !(cr < 0.0) {
                    break;
                }
                // At the center of a cubic, two successive grid vertices can
                // follow an uncut crossing on the right boundary. When the
                // ear is collinear from the incoming vertex, test it with the
                // intersection on the right span, keeping the emitted vertex.
                if self.centered_cubic
                    && position.crossing_row.is_none() && av.position.crossing_row.is_none()
                    && bv.position.event.checked_add(1) == Some(av.position.event)
                    && av.position.event.checked_add(1) == Some(position.event)
                    && bb.0 > aa.0 && aa.0 > p.0 && by > ay && ay > py
                    && let Some((x, y)) = bv.position.right_intersection
                    && dy * (bb.0 - p.0) - dx * (by - py) == 0.0
                    && (aa.0 - x) * dy - (ay - y) * dx >= 0.0
                {
                    break;
                }
                self.out.push([p, aa, bb]);
                self.link(b, r)?;
            }
        }
        c.r = Some(r);
        Ok(())
    }

    /// CreateBands: heads paired left and right into new bands of the one vertex; an
    /// unpaired last one carries on the band of the last tail
    fn create(&mut self, hs: &mut [Chain], list: &[usize], tr: Option<&Chain>, v: (f64, f64), position: BandPosition) -> Res<()> {
        let (pairs, remainder) = list.as_chunks::<2>();
        for &[left, right] in pairs {
            if !hs.get(left).ok_or_else(bad)?.left || hs.get(right).ok_or_else(bad)?.left {
                return Err(bad());
            }
            let n = self.node(v, position);
            hs.get_mut(left).ok_or_else(bad)?.r = Some(n);
            hs.get_mut(right).ok_or_else(bad)?.r = Some(n);
        }
        if let &[last] = remainder {
            hs.get_mut(last).ok_or_else(bad)?.r = Some(tr.and_then(|tail| tail.r).ok_or_else(bad)?);
        }
        Ok(())
    }
}

/// the vertices on every line, in no order and possibly repeated: its ends, crossings, touching points, overlaps'
/// ends; and for every crossing off the grid the lines it is inside, each with its fraction
/// along the line from its earlier end (numerator, denominator)
pub(crate) fn cut_vertices(lines: &[Line]) -> (Vec<Vec<Q>>, Crossings) {
    cuts_impl::<true>(lines)
}

fn cuts_impl<const FILTER: bool>(lines: &[Line]) -> (Vec<Vec<Q>>, Crossings) {
    let mut on: Vec<Vec<Q>> = lines.iter().map(|l| vec![Q::int(l.s), Q::int(l.e)]).collect();
    let mut inner = Crossings::new();
    let within = |p: Pt, l: &Line| p.0 >= l.s.0.min(l.e.0) && p.0 <= l.s.0.max(l.e.0) && p.1 >= l.s.1.min(l.e.1) && p.1 <= l.s.1.max(l.e.1);
    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            let (l1, l2) = (&lines[i], &lines[j]);
            // Closed vertical intervals must overlap for the spans to meet.
            // Equality includes horizontal lines and shared endpoints.
            if FILTER && (l1.s.1.max(l1.e.1) < l2.s.1.min(l2.e.1)
                || l2.s.1.max(l2.e.1) < l1.s.1.min(l1.e.1)) {
                continue;
            }
            let (r, q) = (l1.d(), l2.d());
            let w = (l2.s.0 - l1.s.0, l2.s.1 - l1.s.1);
            let mut den = cross(r, q);
            if den == 0 {
                let direction = if r == (0, 0) { q } else { r };
                if cross(w, direction) != 0 {
                    continue;
                }
                for p in [l2.s, l2.e] {
                    if within(p, l1) && (!FILTER || p != l1.s && p != l1.e) {
                        on[i].push(Q::int(p));
                    }
                }
                for p in [l1.s, l1.e] {
                    if within(p, l2) && (!FILTER || p != l2.s && p != l2.e) {
                        on[j].push(Q::int(p));
                    }
                }
                continue;
            }
            let (mut tn, mut un) = (cross(w, q), cross(w, r));
            if den < 0 {
                (den, tn, un) = (-den, -tn, -un);
            }
            if tn < 0 || tn > den || un < 0 || un > den {
                continue;
            }
            let w = W::from;
            let v = Q::new(w(l1.s.0) * w(den) + w(tn) * w(r.0), w(l1.s.1) * w(den) + w(tn) * w(r.1), w(den));
            on[i].push(v);
            on[j].push(v);
            if !v.whole() {
                let e = inner.entry(v).or_default();
                for (k, num, o) in [(i, tn, j), (j, un, i)] {
                    if !e.iter().any(|x| x.0 == k) {
                        e.push((k, num, den, o));
                    }
                }
            }
        }
    }
    (on, inner)
}

#[cfg(test)]
#[test]
fn filtered_cuts_keep_the_same_sorted_vertices_and_crossings() {
    let check = |lines: &[Line]| {
        let (mut old, old_inner) = cuts_impl::<false>(lines);
        let (mut new, new_inner) = cut_vertices(lines);
        for points in old.iter_mut().chain(&mut new) {
            points.sort_by(|a, b| sweep(*a, *b));
            points.dedup();
        }
        assert_eq!(new, old);
        assert_eq!(new_inner, old_inner);
    };
    let points: Vec<Pt> = (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))).collect();
    let spans: Vec<_> = points.iter().flat_map(|&s| points.iter().map(move |&e| (s, e))).collect();
    let line = |(s, e), dir, tag| Line { s, e, dir, tag };
    // Every directed pair, including zero length, horizontal, overlaps,
    // endpoint touching, reversed spans and off-grid crossings.
    for &a in &spans {
        for &b in &spans {
            check(&[line(a, 1, 0), line(b, -1, 1)]);
        }
    }
    // Shared rational crossing and duplicate spans in different positions:
    // the original per-crossing ordered line/parameter indices must match.
    let a = ((-1, -1), (2, 2));
    let b = ((-1, 2), (2, -1));
    let c = ((0, -1), (1, 2));
    check(&[line(a, 1, 0), line(b, -1, 1), line(c, 1, 1), line(a, -1, 2), line(b, 1, 0)]);
    let bound = 1i128 << 48;
    check(&[
        line(((-bound, -bound), (bound, bound)), 1, 0),
        line(((-bound, bound), (bound, -bound)), -1, 1),
        line(((0, -bound), (0, bound)), 1, 2),
        line(((bound, bound), (bound, bound)), -1, 2),
    ]);
}

const WORKSPACE_LIMIT: f64 = 281474976710656.0;
const TESS_BOUNDS_LIMIT: f32 = 524_287.0;

#[derive(Clone, Copy)]
struct WorkspaceAxis {
    center: f64,
    grid_origin: f64,
    scale: f64,
    inverse: f64,
}

impl WorkspaceAxis {
    fn scale_for_extent(extent: f64) -> f64 {
        WORKSPACE_LIMIT / (extent * 1.5 + 2.0)
    }

    fn centered(lo: f64, hi: f64) -> Self {
        let center = 0.5 * hi + 0.5 * lo;
        let scale = Self::scale_for_extent(hi - lo);
        let inverse = 1.0 / scale;
        let grid_origin = (scale * center + 0.5).floor();
        Self { center: grid_origin * inverse, grid_origin, scale, inverse }
    }

    fn snap(self, v: f32) -> f64 {
        snap_workspace((f64::from(v) - self.center) * self.scale)
    }

    fn restore(self, v: f64) -> f64 {
        v * self.inverse + self.center
    }
}

/// The scanner's fixed grid, or the two centered grids selected from the geometry's bounds.
pub struct Workspace {
    x: WorkspaceAxis,
    y: WorkspaceAxis,
    pub centered: bool,
}

impl Workspace {
    pub fn new(bounds: [f32; 4], scale: f64) -> Self {
        let bounds = bounds.map(f64::from);
        Self::fixed(bounds, scale).unwrap_or_else(|| Self::centered(bounds))
    }

    fn fixed([l, t, r, b]: [f64; 4], scale: f64) -> Option<Self> {
        let lower_fits = |v| (v - 1.0) * scale * 1.5 > -WORKSPACE_LIMIT;
        let upper_fits = |v| (v + 1.0) * scale * 1.5 < WORKSPACE_LIMIT;
        if lower_fits(l) && lower_fits(t) && upper_fits(r) && upper_fits(b) {
            let axis = WorkspaceAxis { center: 0.0, grid_origin: 0.0, scale, inverse: 1.0 / scale };
            Some(Self { x: axis, y: axis, centered: false })
        } else {
            None
        }
    }

    fn centered([l, t, r, b]: [f64; 4]) -> Self {
        Self {
            x: WorkspaceAxis::centered(l, r),
            y: WorkspaceAxis::centered(t, b),
            centered: true,
        }
    }

    /// The grid axes as `(center, scale, inverse)` in x then y order, for exact workspace proofs.
    pub fn axes(&self) -> [[f64; 3]; 2] {
        [[self.x.center, self.x.scale, self.x.inverse], [self.y.center, self.y.scale, self.y.inverse]]
    }

    pub fn snap(&self, p: P) -> (f64, f64) {
        (self.x.snap(p.0), self.y.snap(p.1))
    }

    pub(crate) fn restore(&self, (x, y): (f64, f64)) -> P {
        let (x, y) = self.restore_f64((x, y));
        (output_coordinate(x), output_coordinate(y))
    }

    pub(crate) fn restore_f64(&self, (x, y): (f64, f64)) -> (f64, f64) {
        (self.x.restore(x), self.y.restore(y))
    }

    /// A distant hollow figure can put the grid origin far from the fill.
    /// The measured straight paths with a positive origin restore the vertex
    /// and origin separately, which can round differently near zero.
    fn restore_hollow_lines(&self, (x, y): (f64, f64)) -> P {
        let restore = |axis: WorkspaceAxis, v: f64| {
            let coordinate = if axis.grid_origin.is_sign_positive() {
                v / axis.scale + axis.grid_origin / axis.scale
            } else {
                (v + axis.grid_origin) * axis.inverse
            };
            output_coordinate(coordinate)
        };
        (restore(self.x, x), restore(self.y, y))
    }

    pub(crate) fn scale(&self) -> f64 {
        self.x.scale.max(self.y.scale)
    }

    pub(crate) fn inverse_area_scale(&self) -> f64 {
        self.x.inverse * self.y.inverse
    }
}

pub(crate) fn output_coordinate(v: f64) -> f32 {
    v as f32
}

pub fn snap_workspace(u: f64) -> f64 {
    (if u >= 0.0 { u + 0.5 } else { u - 0.5 }).trunc()
}

/// Bound the scanner inputs before casting, so no invalid float can silently saturate.
pub(crate) fn workspace_coordinate(v: f64) -> Option<I> {
    if v.abs() <= WORKSPACE_LIMIT && v.fract() == 0.0 {
        Some(v as I)
    } else {
        None
    }
}

pub(crate) fn workspace_point((x, y): (f64, f64)) -> Res<Pt> {
    Ok((workspace_coordinate(x).ok_or_else(bad)?, workspace_coordinate(y).ok_or_else(bad)?))
}

/// Fit the tessellation grid and tolerance floor to the same expanded bounds
/// once the geometry no longer fits the fixed scanner.
fn tessellation_workspace(bounds: [f32; 4], has_hollow_cubic: bool) -> (Workspace, f64) {
    let bounds = bounds.map(f64::from);
    let limit = f64::from(TESS_BOUNDS_LIMIT);
    let [l, t, r, b] = bounds;
    let (ws, [l, t, r, b]) = if let Some(ws) = Workspace::fixed(bounds, 64.0) {
        let tolerance_bounds = if has_hollow_cubic { bounds } else { bounds.map(|v| v.clamp(-limit, limit)) };
        (ws, tolerance_bounds)
    } else {
        let expanded = [l.min(-limit), t.min(-limit), r.max(limit), b.max(limit)];
        (Workspace::centered(expanded), expanded)
    };
    (ws, (r - l).max(b - t))
}

/// The figures snapped to the scanner's grid.
fn workspace(figs: &[Fig], tol: f32, extent: f64, ws: &Workspace) -> Res<Vec<Vec<Pt>>> {
    let point = |p| ws.snap(p);
    let tol = ws.scale() * f64::from(tol).max(extent * 3e-12);
    let mut all = Vec::new();
    for f in figs {
        let mut pts = vec![point(f.start)];
        for sg in &f.segs {
            let end = match *sg {
                Seg::L(p) => point(p),
                Seg::C(p1, p2, p3) => {
                    let p0 = pts[pts.len() - 1];
                    let end = point(p3);
                    let b = [p0, point(p1), point(p2), end].map(|(x, y)| [x, y]);
                    for_each_flattened_point(b, tol, |[x, y], _, _| {
                        pts.push((snap_workspace(x), snap_workspace(y)));
                    });
                    end
                }
            };
            pts.push(end);
        }
        all.push(pts.into_iter().map(workspace_point).collect::<Res<Vec<_>>>()?);
    }
    Ok(all)
}

fn axis_aligned(g: &Geom) -> bool {
    match g {
        Geom::Xf(source, [_, xy, yx, _, _, _]) => *xy == 0.0 && *yx == 0.0 && axis_aligned(source),
        Geom::Rect(_) | Geom::Ell(_) | Geom::RRect(_) | Geom::Path { .. } | Geom::BezierPath { .. } => true,
    }
}

/// MEASURED (D2D.TESS, from the clean-room notes; golden d2d-32/-64: tess-*, parea-*, carea-*
/// bit for bit): the triangles ID2D1Geometry::Tessellate gives its sink, in order, each as
/// three points
pub fn tessellate(g: &Geom, tol: f32) -> Res<Vec<[P; 3]>> {
    tessellate_sink(g, tol)?.ok_or_else(bad)
}

/// The sink's triangles, or `None` for D2DERR_BAD_NUMBER.
pub(super) fn tessellate_sink(g: &Geom, tol: f32) -> Res<Option<Vec<[P; 3]>>> {
    // The number check includes hollow figures, which supply no fill edges.
    let (wind, curved, mut figs) = shape(g);
    let (mut nan, mut infinite) = curve_points(&figs).flat_map(|(x, y)| [x, y])
        .fold((false, false), |(nan, infinite), v| (nan || v.is_nan(), infinite || v.is_infinite()));
    let axis_aligned = axis_aligned(g);
    if (nan || infinite) && curved && axis_aligned && let Geom::Xf(source, m) = g {
        let [l, t, r, b] = bounds(source, None)?;
        if [l, t, r, b].into_iter().all(f32::is_finite) {
            // An axis-aligned curve is checked at its bounds, which can be
            // infinite even when an interior control point scales to NaN.
            let (x0, y0) = apply(m, l, t);
            let (x1, y1) = apply(m, r, b);
            let corners = [x0, y0, x1, y1];
            nan = corners.into_iter().any(f32::is_nan);
            infinite = corners.into_iter().any(f32::is_infinite);
        }
    }
    if nan || g.nan_corner_radius() {
        hit(clause::D2D_TESS);
        return Ok(Some(Vec::new()));
    }
    if infinite {
        hit(clause::D2D_TESS);
        // An off-axis cubic with infinite points has indeterminate curve bounds.
        return Ok((curved && !axis_aligned || g.is_bezier_path() && figs.iter().any(Fig::has_nonfinite_cubic)).then(Vec::new));
    }
    let source_count = figs.len();
    let mut index = 0..;
    figs.retain(|_| !index.next().is_some_and(|i| g.path_hollow(i)));
    if figs.is_empty() {
        return Ok(Some(Vec::new()));
    }
    // Fit the scanner to all figures, including hollow figures.
    let has_hollow = figs.len() != source_count;
    let cubic = g.is_bezier_path();
    let b = if has_hollow { bounds_all(g, None)? } else { bounds(g, None)? };
    if b[2] < b[0] || b[3] < b[1] || b.iter().any(|v| v.is_nan()) {
        return Ok(Some(Vec::new()));
    }
    if !b.iter().all(|v| v.is_finite()) {
        hit(clause::D2D_TESS);
        return Ok(None);
    }
    let (ws, extent) = tessellation_workspace(b, has_hollow && cubic);
    let figs = workspace(&figs, tol, extent, &ws)?;
    let sc = scan_workspace::<false>(wind, &figs, ws.centered && cubic, &mut ignore_boundary)?;
    hit(clause::D2D_TESS);
    if ws.centered { hit(clause::D2D_SIMP_SCALE); }
    let restore = |p| {
        if has_hollow && ws.centered && !cubic { ws.restore_hollow_lines(p) } else { ws.restore(p) }
    };
    Ok(Some(sc.tris.into_iter().map(|t| t.map(restore)).collect()))
}

/// what the scanner's sweep gives: the tessellator's triangles in workspace units, and CArea's
/// sum of the cross products of the filled region's boundary edges
pub struct Scan {
    pub tris: Vec<[(f64, f64); 3]>,
    pub acc: f64,
}

/// the scanner's sweep of integer figures (below 2^31 workspace units, the crossing test exact in 256-bit products) by a fill mode
pub fn scan(wind: bool, figs: &[Vec<Pt>]) -> Res<Scan> {
    scan_workspace::<false>(wind, figs, false, &mut ignore_boundary)
}

/// Observe the boundary's exact rational vertices and the binary64 points
/// actually used by CArea, in its original addition order. Coordinates are
/// those of the reduced workspace, before restoring the common power of two.
/// This diagnostic enables exact geometric laws without mistaking measured
/// floating-point anchor changes for a different filled boundary.
#[doc(hidden)]
pub fn scan_observing_boundary(
    wind: bool,
    figs: &[Vec<Pt>],
    mut observe: impl FnMut([[W; 3]; 2], [(f64, f64); 2], bool),
) -> Res<Scan> {
    scan_workspace::<true>(wind, figs, false, &mut |a, b, p, q, left| {
        observe([[a.x, a.y, a.d], [b.x, b.y, b.d]], [p, q], left);
    })
}

fn ignore_boundary(_: Q, _: Q, _: (f64, f64), _: (f64, f64), _: bool) {}

fn scan_workspace<const OBSERVE: bool>(
    wind: bool,
    figs: &[Vec<Pt>],
    centered_cubic: bool,
    observe: &mut impl FnMut(Q, Q, (f64, f64), (f64, f64), bool),
) -> Res<Scan> {
    // (Windows' workspace holds integers to 2^48 in f64; every product and quotient here is
    // the same after a common power of two is taken out of all the points, so figures whose
    // points share one are swept that much smaller and the answers scaled back exactly)
    let k = figs.iter().flatten().flat_map(|p| [p.0, p.1]).filter(|v| *v != 0).map(i128::trailing_zeros).min().unwrap_or(0);
    if k == 0 {
        return scan_in::<OBSERVE>(wind, figs, W::ONE, centered_cubic, observe);
    }
    hit(clause::D2D_AREA_SHIFT);
    let small: Vec<Vec<(i128, i128)>> = figs.iter().map(|f| f.iter().map(|p| (p.0 >> k, p.1 >> k)).collect()).collect();
    let sc = scan_in::<OBSERVE>(wind, &small, W::ONE.shl(k), centered_cubic, observe)?;
    let f = (0..k).fold(1f64, |a, _| a * 2.0);
    Ok(Scan { tris: sc.tris.into_iter().map(|t| t.map(|v| (v.0 * f, v.1 * f))).collect(), acc: sc.acc * f * f })
}

/// Do the other edges from the two peaks join below the crossing spans?
fn joined_peak_returns(lines: &[Line], left: usize, right: usize) -> bool {
    let return_end = |index| {
        let edge: &Line = &lines[index];
        let mut others = lines.iter().enumerate().filter(|&(i, line)| {
            i != index && line.tag == edge.tag && line.s == edge.s
        });
        let (_, other) = others.next()?;
        others.next().is_none().then_some(other.e)
    };
    let Some((a, b)) = return_end(left).zip(return_end(right)) else { return false };
    if a == b {
        return true;
    }
    // A slanted connector joins the same bands when each return reaches
    // beyond the end of the crossing span from its own peak.
    if a.1 != b.1
        && (sweep(Q::int(a), Q::int(lines[left].e)).is_le()
            || sweep(Q::int(b), Q::int(lines[right].e)).is_le())
    {
        return false;
    }
    let (first, last) = if sweep(Q::int(a), Q::int(b)).is_lt() { (a, b) } else { (b, a) };
    lines.iter().any(|edge| edge.tag == lines[left].tag && edge.s == first && edge.e == last)
}

// The stem of a triangle is retraced in two monotone runs. The runs may be
// split at different vertices, but the three noncollinear sides stay together.
fn retraced_triangle_stem(lines: &[Line], stem: &Line) -> bool {
    let start = lines.partition_point(|line| line.tag < stem.tag);
    let end = lines.partition_point(|line| line.tag <= stem.tag);
    let contour = &lines[start..end];
    let on_stem = |line: &Line| {
        cross(line.d(), stem.d()) == 0
            && cross((line.s.0 - stem.s.0, line.s.1 - stem.s.1), stem.d()) == 0
    };
    let Some(side_start) = (0..contour.len()).find(|&i| {
        !on_stem(&contour[i]) && on_stem(&contour[(i + contour.len() - 1) % contour.len()])
    }) else { return false };
    let mut path = contour[side_start..].iter().chain(&contour[..side_start]);
    let first = &contour[side_start];
    let attach = if first.dir > 0 { first.s } else { first.e };
    let mut previous_direction = (0, 0);
    let mut sides = 0;
    let mut return_point = attach;
    let first_stem = loop {
        let Some(line) = path.next() else { return false };
        if on_stem(line) {
            break line;
        }
        let (dx, dy) = line.d();
        let dir = I::from(line.dir);
        let direction = (dx * dir, dy * dir);
        let dot = previous_direction.0 * direction.0 + previous_direction.1 * direction.1;
        // Forward collinear pieces belong to the same triangle side.
        if cross(previous_direction, direction) != 0 || dot <= 0 {
            sides += 1;
        }
        previous_direction = direction;
        return_point = if line.dir > 0 { line.e } else { line.s };
    };
    if sides != 3 || attach != return_point {
        return false;
    }
    let mut direction = first_stem.dir;
    let mut turns = 0;
    for line in path {
        if !on_stem(line) {
            return false;
        }
        if line.dir != direction {
            turns += 1;
            direction = line.dir;
        }
    }
    turns == 1
}

// In Alternate fill, two opposite spans that end at the same vertex can
// cross a boundary without contributing a boundary of their own. Once the
// overlapping spans have been cut together, a crossing from the right that
// continues through their common end uses the boundary and the second span.
fn crossing_past_shared_end(
    pair: &[(usize, I, I, usize)],
    crossings: &Crossings,
    lines: &[Line],
    edges: &[Edge],
    tails: &[Chain],
    heads: &[Chain],
) -> Option<(f64, f64)> {
    let ([_, _, _], [tl, tm, tr], [hl, hm, hr]) = (pair, tails, heads) else { return None };
    let (a, b, incoming) = (&edges[tl.edge], &edges[tm.edge], &edges[tr.edge]);
    let outgoing = &edges[hl.edge];
    if tl.usable || tm.usable || !tr.usable || !hl.usable || hm.usable || hr.usable
        || tr.left != hl.left || outgoing.line != incoming.line
    {
        return None;
    }
    let (first, second, boundary) = (&lines[a.line], &lines[b.line], &lines[incoming.line]);
    if first.tag == second.tag || first.dir == second.dir || first.s == second.s
        || first.e != second.e || cross(first.d(), second.d()) != 0
        || a.a != b.a || !crossings.contains_key(&a.a)
        || !sweep(Q::int(boundary.s), Q::int(first.s)).is_lt()
        || !sweep(Q::int(boundary.s), Q::int(second.s)).is_lt()
        || !sweep(Q::int(first.e), Q::int(boundary.e)).is_lt()
        || sweep(outgoing.b, Q::int(first.e)).is_lt()
    {
        return None;
    }
    Some(pair_point(boundary, second, incoming.line < b.line))
}

// Some crossings evaluate the incoming right span instead of the left span.
// The resulting doubles determine whether a near-collinear band emits an ear.
fn intersection_point(
    pair: &[(usize, I, I, usize)],
    crossings: &Crossings,
    points: &HashMap<Q, (f64, f64)>,
    lines: &[Line],
    edges: &[Edge],
    tails: &[Chain],
    heads: &[Chain],
    peaks: &[bool],
    separate_sweep_rows: &[bool],
    figs: &[Vec<Pt>],
    workspace_factor: W,
) -> Res<(f64, f64)> {
    let mut incoming = None;
    for &entry in pair {
        let line = lines.get(entry.0).ok_or_else(bad)?;
        if incoming.is_none_or(|(_, other)| tail_order(line, other).is_lt()) {
            incoming = Some((entry, line));
        }
    }
    let ((mut k, _, _, mut o), _) = incoming.ok_or_else(bad)?;
    // At a three-edge crossing, a retraced span that starts first supplies
    // the intersection even though its two directions cancel for filling.
    if let &[(a, _, _, _), (b, _, _, _), (c, _, _, _)] = pair {
        for (first, second, crossing) in [(a, b, c), (a, c, b), (b, c, a)] {
            let (out, back, across) = (&lines[first], &lines[second], &lines[crossing]);
            if out.s == back.s && out.e == back.e && out.dir != back.dir
                && sweep(Q::int(out.s), Q::int(across.s)).is_lt()
            {
                return Ok(pair_point(out, across, first < crossing));
            }
            let (early, later, anchor) = if sweep(Q::int(out.s), Q::int(back.s)).is_lt() {
                (out, back, first)
            } else {
                (back, out, second)
            };
            // When the crossing passes rightward through a triangle's
            // retraced stem, the first edge supplies the floating-point point
            // if both stem edges enter before the crossing edge and the first
            // stem edge also ends first.
            if early.dir != later.dir && early.s != later.s
                && early.tag == later.tag && early.tag == across.tag
                && separate_sweep_rows[early.tag]
                && sweep(Q::int(later.s), Q::int(across.s)).is_lt()
                && sweep(Q::int(early.e), Q::int(later.e)).is_le()
                && cross(early.d(), later.d()) == 0
                && cross((later.s.0 - early.s.0, later.s.1 - early.s.1), early.d()) == 0
                && cross(early.d(), across.d()) > 0
                && retraced_triangle_stem(lines, early)
            {
                return Ok(pair_point(early, across, anchor < crossing));
            }
        }
    }
    if let ([_, _], [tl, tr], [hl, hr]) = (pair, tails, heads) {
        let left = edges.get(tl.edge).ok_or_else(bad)?;
        let right = edges.get(tr.edge).ok_or_else(bad)?;
        if left.line == k && right.line == o {
            let left_line = lines.get(k).ok_or_else(bad)?;
            let right_line = lines.get(o).ok_or_else(bad)?;
            let left_first = left.a == Q::int(left_line.s);
            let right_first = right.a == Q::int(right_line.s);
            let separate_contours = left_line.tag != right_line.tag;
            let same_start_row = left_line.s.1 == right_line.s.1;
            let right_starts_earlier = sweep(right.a, left.a) == Ordering::Less;
            let right_ends_later = sweep(Q::int(right_line.e), Q::int(left_line.e)) != Ordering::Less;
            // At an exchange of the right boundary, an earlier incoming right
            // piece can also supply the point after both spans have been cut.
            // For converging spans, use the right piece if the preceding
            // cuts were with edges from the same peak of a third contour.
            // One edge can supply both cuts if it starts at or before the left span.
            let converging = left_line.e.0 > left_line.s.0 && right_line.e.0 < right_line.s.0;
            let partner_before_crossing = |edge: &Edge| {
                let record = crossings.get(&edge.a)?;
                if record.len() != 2 {
                    return None;
                }
                let entry = record.iter().find(|e| e.0 == edge.line)?;
                lines.get(entry.3)
            };
            // The two horizontals at a shared vertex can leave a tiny ear
            // between crossings that round to the same interpolated point.
            if separate_contours && left_first && !right_first
                && left_line.s.0 == left_line.e.0
                && tl.usable && tl.left && tr.usable && !tr.left
                && hl.usable && hl.left && hr.usable && !hr.left
                && partner_before_crossing(right).is_some_and(|prior| {
                    prior.tag != left_line.tag && prior.tag != right_line.tag
                        && prior.s.1 == prior.e.1 && prior.e == left_line.s
                        && lines.iter().any(|next| {
                            next.tag != left_line.tag && next.tag != right_line.tag && next.tag != prior.tag
                                && next.s == left_line.s && next.e.1 == next.s.1 && next.e.0 < next.s.0
                        })
                })
            {
                let projected = pair_point(right_line, left_line, o < k);
                let exact = left.b.f64();
                let shared_y = left.a.f64().1;
                let below_shared_row = projected.1 < shared_y && exact.1 != projected.1;
                let rounded_to_shared_row = projected.1.partial_cmp(&shared_y) == Some(Ordering::Equal)
                    && exact.0.partial_cmp(&projected.0) == Some(Ordering::Equal)
                    && exact.1 < projected.1;
                if (below_shared_row || rounded_to_shared_row) && points.get(&right.a) == Some(&projected) {
                    return Ok(exact);
                }
            }
            let shared_predecessor = if converging && !left_first && !right_first {
                match (partner_before_crossing(left), partner_before_crossing(right)) {
                    // Recut pieces of one contour can have crossed the same edge.
                    (Some(a), Some(b)) if !separate_contours => {
                        std::ptr::eq(a, b) && right_ends_later
                            && sweep(Q::int(left_line.s), Q::int(right_line.s)).is_lt()
                    }
                    (Some(a), Some(b)) => a.tag == b.tag && a.tag != left_line.tag
                        && a.tag != right_line.tag && a.s == b.s
                        && (a.e != b.e || sweep(Q::int(a.s), Q::int(left_line.s)) != Ordering::Greater),
                    _ => false,
                }
            } else {
                false
            };
            let right_exchange = (right_first || (!left_first && (!converging || shared_predecessor)))
                && right_starts_earlier && tr.usable
                && !tl.usable && !hl.usable && hr.usable
                && edges.get(hr.edge).ok_or_else(bad)?.line == k;
            let left_exchange = left_first && !right_first && tl.usable && tl.left
                && !tr.usable && hl.usable && hl.left && !hr.usable
                && edges.get(hl.edge).ok_or_else(bad)?.line == o;
            // The other edge from the left peak can cut the incoming right
            // span before it takes over the left boundary at a shared vertex.
            if left_exchange && separate_contours && !same_start_row && sweep(left.a, right.a).is_lt()
                && edges[edges.partition_point(|edge| edge.line < o)].b == right.a
                && let Some(prior) = partner_before_crossing(right)
                && prior.tag == left_line.tag
            {
                let from_left_peak = prior.s == left_line.s;
                let ends_before_exchange = sweep(Q::int(prior.e), right.b).is_lt();
                // For a shared lower endpoint, use the span with the earlier
                // start row when the prior edge reaches that endpoint too,
                // or has already ended on a leftward run from the left peak.
                let by_start_row = figs[right_line.tag].contains(&left_line.e)
                    && (prior.e == left_line.e
                        || (from_left_peak && left_line.e.0 < left_line.s.0 && ends_before_exchange));
                let keep_left = if by_start_row {
                    left_line.s.1 > right_line.s.1
                } else {
                    from_left_peak && figs[left_line.tag].iter().any(|p| figs[right_line.tag].contains(p))
                };
                if keep_left {
                    return Ok(pair_point(left_line, right_line, k < o));
                }
            }
            if left_exchange && separate_contours && same_start_row
                && (!right_ends_later || left_line.s.0 == left_line.e.0
                    || compare_x(right.a, Q::int(left_line.s)).is_lt())
            {
                let left_point = pair_point(left_line, right_line, k < o);
                // The previous cut can keep both coordinates on the left span
                // when it comes from the left peak and ends low enough, or
                // when it starts above or level with that peak, to its right,
                // and rejoins the left span at the shared end.
                if converging && partner_before_crossing(right).is_some_and(|prior| {
                    let same_peak = prior.s == left_line.s && prior.e.1 <= right_line.e.1;
                    let shared_end = prior.e == left_line.e
                        && prior.s.0 > left_line.s.0 && prior.s.1 >= left_line.s.1;
                    prior.tag == left_line.tag && (same_peak || shared_end)
                }) {
                    return Ok(left_point);
                }
                let x = pair_point(right_line, left_line, o < k).0;
                return Ok((x, left_point.1));
            }
            // At a band merge the earlier right span is on its first piece
            // from a peak. A left span from a separate contour can already
            // be cut if the starts were level, or start below its own peak
            // if both spans are uncut and the right ends last.
            let left_peak = peaks.get(k) == Some(&true);
            let closes_bands = tl.usable && !tl.left && tr.usable && tr.left && !hl.usable && !hr.usable;
            let merge = (left_first || (separate_contours && same_start_row))
                && right_first && right_starts_earlier
                && closes_bands
                && (left_peak || (separate_contours && left_first && right_ends_later))
                && peaks.get(o) == Some(&true)
                && (separate_contours || right_ends_later);
            // For these single-contour merges the right span ends first. It keeps
            // the crossing when the outgoing right piece is cut first, or when
            // both spans have been cut and the right one has no further cuts.
            // For uncut spans from two peaks, the same choice applies when
            // their other edges meet at a vertex or join via a connecting edge,
            // including when both crossing spans run leftward.
            let single_contour_merge = !separate_contours && right_starts_earlier && !right_ends_later
                && sweep(Q::int(right_line.s), Q::int(left_line.s)).is_lt()
                && closes_bands
                && ((left_first && right_first
                    && ((converging && sweep(edges[hl.edge].b, edges[hr.edge].b).is_lt())
                        || joined_peak_returns(lines, k, o)))
                    || (!left_first && !right_first && left_line.e.0 > left_line.s.0
                        && right_line.e.0 > right_line.s.0 && edges[hl.edge].b == Q::int(right_line.e)));
            // When both boundaries continue, an earlier uncut right span of
            // the same contour can supply the crossing.
            // With separate contours, a cut by a horizontal ending at their
            // shared vertex can give the right span the earlier start.
            let both_boundaries_continue = tl.usable && tl.left && tr.usable && !tr.left
                && hl.usable && hl.left && hr.usable && !hr.left;
            let two_boundary_exchange = !separate_contours && right_first && !left_first
                && right_starts_earlier && both_boundaries_continue;
            let recut_right_exchange = separate_contours && left_first && !right_first
                && right_starts_earlier && both_boundaries_continue
                && figs[right_line.tag].contains(&left_line.s)
                && partner_before_crossing(right).is_some_and(|prior| {
                    prior.e == left_line.s && prior.s.1 == prior.e.1
                });
            let nearly_parallel = || {
                let (a, b) = (left_line.d(), right_line.d());
                // One grid step of direction error bounds each term by the
                // other component's magnitude. The sweep may use a reduced grid.
                let magnitude = [a.0, a.1, b.0, b.1].into_iter().map(i128::abs).sum::<i128>();
                W::from(cross(a, b).abs()) * workspace_factor <= W::from(magnitude)
            };
            // Snapping almost parallel spans apart can produce a crossing
            // after their shared vertex. Keep the original right span when the
            // left span was already cut by an edge incident to that vertex.
            let rightward_overlap = separate_contours && !left_first && right_first
                && right_starts_earlier && right_ends_later
                && left_line.e.0 > left_line.s.0 && right_line.e.0 > right_line.s.0
                && figs[left_line.tag].contains(&right_line.s)
                && (tl.usable && tr.usable || hl.usable && hr.usable)
                && partner_before_crossing(left).is_some_and(|edge| edge.s == right_line.s || edge.e == right_line.s)
                // At a band closure the measured right anchor uses a steep span.
                && (hl.usable || hr.usable || right_line.d().1.abs() >= right_line.d().0)
                && nearly_parallel();
            // The right span can also keep the intersection when adjacent
            // bands exchange leftward or close there, if a third contour
            // cut the right span first. An uncut pair that continues on both
            // sides of one band can also use the right span.
            let leftward_overlap = separate_contours && left_first && right_starts_earlier
                && !right_ends_later && sweep(Q::int(right_line.s), Q::int(left_line.s)).is_lt()
                && left_line.e.0 < left_line.s.0 && right_line.e.0 < right_line.s.0
                && figs[left_line.tag].contains(&right_line.e)
                && (if right_first {
                    tl.usable && tl.left && tr.usable && !tr.left
                        && hl.usable && hl.left && hr.usable && !hr.left
                } else {
                    tl.usable && !tl.left && tr.usable && tr.left
                        && (hl.usable && !hl.left && hr.usable && hr.left || !hl.usable && !hr.usable)
                        && partner_before_crossing(right).is_some_and(|edge| {
                            edge.tag != left_line.tag && edge.tag != right_line.tag && edge.s.0 < edge.e.0 && edge.s.1 != edge.e.1
                        })
                })
                && nearly_parallel();
            // A thin tip in the right contour can cut the left span twice
            // within one grid row. Use the right span if it preserves their
            // descending heights and the left span would reverse them.
            let thin_tip_exchange = separate_contours && !left_first && !right_first
                && right_starts_earlier && converging
                && tl.usable && !tl.left && tr.usable && tr.left
                && hl.usable && !hl.left && hr.usable && hr.left
                && partner_before_crossing(left).is_some_and(|edge| {
                    edge.tag == right_line.tag && edge.e == right_line.e && edge.s != right_line.s
                })
                && {
                    // These products fit in W: the cross-multiplied heights
                    // use at most about 246 bits before grid reduction, which
                    // removes at least as many bits as workspace_factor restores.
                    let row_gap = left.a.y.wrapping_mul(right.b.d)
                        .wrapping_sub(right.b.y.wrapping_mul(left.a.d));
                    row_gap > W::ZERO
                        && row_gap.wrapping_mul(workspace_factor) < left.a.d.wrapping_mul(right.b.d)
                        && left.a.f64().1 > right.b.f64().1
                        && points.get(&left.a).is_some_and(|&(_, y)| {
                            pair_point(left_line, right_line, k < o).1 > y
                                && pair_point(right_line, left_line, o < k).1 < y
                        })
                };
            // When the steep side starts at a peak and its other edge reaches the
            // start of the opposing span, use the vertical side at the exchange.
            let vertical_peak_exchange = !separate_contours && left_first && right_first && right_starts_earlier
                && !left_peak && peaks.get(o) == Some(&true) && right_line.s.0 == right_line.e.0
                && tl.usable && tl.left && tr.usable && !tr.left
                && hl.usable && hl.left && hr.usable && !hr.left
                && lines.iter().any(|line| line.tag == left_line.tag
                    && line.s == right_line.s && line.e == left_line.s);
            // A vertical peak span can keep the crossing after its previous
            // partner leaves the sweep. With distinct prior cuts the sloped
            // span ends between the two preceding endpoints in X. With a
            // shared prior cut the vertical span keeps its partner's direction.
            let recut_vertical_exchange = !separate_contours && !left_first && !right_first
                && right_line.s.0 == right_line.e.0 && left_line.s.0 != left_line.e.0
                && peaks.get(o) == Some(&true)
                && sweep(Q::int(right_line.s), Q::int(left_line.s)).is_lt()
                && sweep(Q::int(right_line.e), Q::int(left_line.e)).is_gt()
                && tl.usable && tr.usable && hl.usable && hr.usable
                && tl.left != tr.left && hl.left != hr.left
                && partner_before_crossing(left).zip(partner_before_crossing(right)).is_some_and(|(a, b)| {
                    let shared = std::ptr::eq(a, b);
                    let preceding_run_ended = sweep(Q::int(b.e), right.b).is_lt();
                    preceding_run_ended
                        && ((right_starts_earlier && !shared && !tl.left && left_peak && left_line.dir == right_line.dir
                            && a.dir == b.dir && b.dir != right_line.dir
                            && b.e.0 < left_line.e.0 && left_line.e.0 < a.e.0)
                            || (!right_starts_earlier && shared && !left_peak && left_line.dir != right_line.dir
                                && b.dir == right_line.dir))
                });
            // Both outside fill boundaries can continue from cuts made on the
            // same row by edges from a common lower peak. The earlier right
            // piece then supplies the floating-point crossing.
            let outer_boundary_exchange = !separate_contours && !left_first && !right_first
                && converging && same_start_row && right_starts_earlier && sweep_row(left.a, right.a).is_eq()
                && tl.usable && !tl.left && tr.usable && tr.left
                && hl.usable && !hl.left && hr.usable && hr.left
                && partner_before_crossing(left).zip(partner_before_crossing(right))
                    .is_some_and(|(a, b)| a.s == b.s && a.tag == left_line.tag
                        && b.tag == left_line.tag && a.s.1 < left_line.s.1);
            // When one contour exchanges its left boundary, the previously
            // cut right piece supplies the crossing if it started first.
            // A prior cut with the other edge from the left peak can also
            // supply the crossing once that other edge is out of the sweep.
            let left_boundary_anchor = left_exchange && (separate_contours || right_starts_earlier
                || partner_before_crossing(right).is_some_and(|prior| {
                    let prior_end = Q::int(prior.e);
                    // Count the distance in the original workspace units so
                    // reducing coordinates cannot widen the one-row comparison.
                    let row_delta = prior_end.y * right.b.d - right.b.y;
                    let ends_past_start_on_row = prior.e.0 > right_line.s.0 && row_delta >= W::ZERO
                        && row_delta * workspace_factor < right.b.d;
                    prior.tag == left_line.tag && prior.s == left_line.s
                        && sweep(prior_end, right.b).is_lt() && !ends_past_start_on_row
                }));
            // On a converging exchange of two recut spans, the right span can
            // supply the crossing when its preceding cut shares the left
            // span's endpoint and the right continuation ends first.
            let recut_left_boundary_anchor = !separate_contours && !left_first && !right_first && converging && right_starts_earlier
                && tl.usable && tl.left && !tr.usable && hl.usable && hl.left && !hr.usable
                && edges[hl.edge].line == o && edges[hr.edge].line == k
                && sweep(edges[hl.edge].b, edges[hr.edge].b).is_lt()
                && partner_before_crossing(right).is_some_and(|prior| prior.tag == left_line.tag && prior.e == left_line.e);
            // At a band split, the earlier recut right piece supplies the
            // crossing even when the outgoing pieces are cut further along.
            let split_band = !separate_contours && !left_first && !right_first && right_starts_earlier
                && !tl.usable && !tr.usable && hl.usable && !hl.left && hr.usable && hr.left;
            // A recut left span can also merge into an earlier, longer right
            // span when the next piece of the left span ends first.
            // An earlier rightward crossing can also bring that left piece
            // into the right span before the merge.
            let recut_band_merge = !separate_contours && !left_first && right_first && converging
                && right_starts_earlier && right_ends_later && closes_bands
                && (sweep(Q::int(right_line.s), Q::int(left_line.s)).is_lt()
                    || partner_before_crossing(left).is_some_and(|prior| {
                        prior.tag == left_line.tag && prior.e.0 > prior.s.0
                            && sweep(Q::int(prior.s), Q::int(left_line.s)).is_lt()
                            && sweep(Q::int(prior.e), Q::int(right_line.e)).is_lt()
                            && prior.e.0 > right_line.s.0
                    })) && {
                    let (a, b) = (&edges[hl.edge], &edges[hr.edge]);
                    let (left_out, right_out) = if a.line == k { (a, b) } else { (b, a) };
                    left_out.line == k && right_out.line == o && sweep(left_out.b, right_out.b).is_lt()
                };
            let separate_contour_recut_merge = separate_contours && closes_bands && !left_first && right_starts_earlier
                && if right_first {
                    left_line.e.1 == right_line.e.1
                } else if converging {
                    // The prior right cut can lead into the original left
                    // start. The two cuts can also come from a third
                    // contour's common peak between two peak-started spans.
                    let right_prior = partner_before_crossing(right);
                    let joins_left_start = right_prior.is_some_and(|edge| edge.tag == left_line.tag && edge.e == left_line.s);
                    let shared_peak = left_peak && peaks.get(o) == Some(&true)
                        && partner_before_crossing(left).zip(right_prior).is_some_and(|(a, b)| {
                            a.tag == b.tag && a.s == b.s && a.tag != left_line.tag && a.tag != right_line.tag
                        });
                    joins_left_start || shared_peak
                } else {
                    false
                };
            if right_exchange || left_boundary_anchor || recut_left_boundary_anchor || merge
                || single_contour_merge || two_boundary_exchange || recut_right_exchange || rightward_overlap || leftward_overlap || thin_tip_exchange
                || vertical_peak_exchange || recut_vertical_exchange || outer_boundary_exchange
                || split_band || recut_band_merge || separate_contour_recut_merge
            {
                std::mem::swap(&mut k, &mut o);
            }
        }
    }
    let l = lines.get(k).ok_or_else(bad)?;
    let other = lines.get(o).ok_or_else(bad)?;
    let point = pair_point(l, other, k < o);
    // If the binary64 determinants cancel, retain the interpolation
    // from the same endpoints using the fraction computed by the sweep.
    if (point.0.is_nan() || point.1.is_nan())
        && let Some(&(_, numerator, denominator, _)) = pair.iter().find(|&&(line, _, _, partner)| line == k && partner == o)
    {
        return Ok(span_point(l, W::from(numerator).to_f64() / W::from(denominator).to_f64()));
    }
    Ok(point)
}

fn scan_in<const OBSERVE: bool>(wind: bool, figs: &[Vec<Pt>], workspace_factor: W, centered_cubic: bool,
    observe: &mut impl FnMut(Q, Q, (f64, f64), (f64, f64), bool),
) -> Res<Scan> {
    // (the workspace holds integers to 2^48: the exact fractions in 256 bits reach that far)
    if figs.iter().flatten().any(|p| !(p.0.abs() <= 1 << 48 && p.1.abs() <= 1 << 48)) {
        return Err(bad());
    }
    let mut acc = 0f64;
    let filled = |w: i32| if wind { w != 0 } else { w % 2 != 0 };

    // the input lines, each from its earlier end
    let mut lines = Vec::new();
    let figs: Vec<Vec<Pt>> = figs.iter().map(|f| {
        let mut out: Vec<Pt> = Vec::new();
        for &p in f {
            if out.last() != Some(&p) {
                out.push(p);
            }
        }
        while out.len() > 1 && out.first() == out.last() {
            out.pop();
        }
        out
    }).filter(|f| f.len() > 1).collect();
    let sweep_rows: Vec<[I; 2]> = figs.iter().map(|f| {
        let y = f[0].1;
        f.iter().fold([y, y], |[low, high], &(_, y)| [low.min(y), high.max(y)])
    }).collect();
    // Other contours in the same sweep rows can change the crossing
    // anchor, even when they are disjoint from the triangle.
    let separate_sweep_rows: Vec<bool> = sweep_rows.iter().enumerate().map(|(i, &[low, high])| {
        sweep_rows.iter().enumerate().all(|(j, &[other_low, other_high])| {
            i == j || high < other_low || other_high < low
        })
    }).collect();
    let mut peaks = Vec::new();
    for (contour, f) in figs.iter().enumerate() {
        let first = lines.len();
        let mut heads_at = HashMap::new();
        let next = f.iter().skip(1).chain(f.first());
        for (&p, &q) in f.iter().zip(next) {
            let (s, e, dir) = if sweep(Q::int(p), Q::int(q)) == Ordering::Less { (p, q, 1) } else { (q, p, -1) };
            lines.push(Line { s, e, dir, tag: contour });
            let heads = heads_at.entry(s).or_insert(0_usize);
            *heads = heads.saturating_add(1);
        }
        let added = lines.get(first..).ok_or_else(bad)?;
        peaks.extend(added.iter().map(|line| heads_at.get(&line.s).is_some_and(|&n| n > 1)));
    }
    let (mut on, inner) = cut_vertices(&lines);
    // A crossing gets one f64 copy during its sweep event, when its incoming
    // and outgoing boundaries are known. Integer vertices are already exact.
    let mut at: HashMap<Q, (f64, f64)> = HashMap::new();
    let mut edges = Vec::new();
    for (k, vs) in on.iter_mut().enumerate() {
        vs.sort_by(|a, b| sweep(*a, *b));
        vs.dedup();
        for (&a, &b) in vs.iter().zip(vs.iter().skip(1)) {
            edges.push(Edge { a, b, line: k });
        }
        for &v in vs.iter() {
            if v.whole() {
                at.insert(v, v.f64());
            }
        }
    }
    let mut verts: Vec<Q> = at.keys().chain(inner.keys()).copied().collect();
    verts.sort_by(|a, b| sweep(*a, *b));
    let mut starts: HashMap<Q, Vec<usize>> = HashMap::new();
    for (k, e) in edges.iter().enumerate() {
        starts.entry(e.a).or_default().push(k);
    }

    let mut bands = Bands { nodes: Vec::new(), out: Vec::new(), centered_cubic };
    let mut active: Vec<Chain> = Vec::new();
    let edge = |id: usize| edges.get(id).ok_or_else(bad);
    let line = |id| lines.get(edge(id)?.line).ok_or_else(bad);
    let mut previous_crossing = None;
    let mut horizontal_ear_heights = HashMap::new();
    for (event, v) in verts.into_iter().enumerate() {
        let mut ends = Vec::new();
        for (index, chain) in active.iter().enumerate() {
            if edge(chain.edge)?.b == v {
                ends.push(index);
            }
        }
        let pos = match ends.first() {
            Some(&f) => {
                if ends.iter().copied().ne((f..).take(ends.len())) {
                    return Err(bad());
                }
                f
            }
            None => active.iter().try_fold(0usize, |count, chain| {
                count.checked_add(usize::from(line(chain.edge)?.left_of(v))).ok_or_else(bad)
            })?,
        };
        let end = pos.checked_add(ends.len()).filter(|&end| end <= active.len()).ok_or_else(bad)?;
        let mut tails: Vec<Chain> = active.drain(pos..end).collect();
        let mut heads = starts.get(&v).into_iter().flatten()
            .map(|&id| Ok((id, line(id)?))).collect::<Res<Vec<_>>>()?;
        heads.sort_by(|(_, a), (_, b)| head_order(a, b));
        // Classification: the winding left of each head, a pass from the left.
        let mut winding = active.get(..pos).ok_or_else(bad)?.iter().try_fold(0i32, |winding, chain| {
            winding.checked_add(line(chain.edge)?.dir).ok_or_else(bad)
        })?;
        let mut hs = Vec::new();
        for (id, line) in heads {
            let left_filled = filled(winding);
            winding = winding.checked_add(line.dir).ok_or_else(bad)?;
            let right_filled = filled(winding);
            hs.push(Chain { edge: id, usable: left_filled != right_filled, left: right_filled, r: None });
        }
        // Coincident heads: consecutive significant ones to the same vertex, both left out.
        let usable = |chains: &[Chain]| chains.iter().enumerate()
            .filter_map(|(id, chain)| chain.usable.then_some(id)).collect::<Vec<_>>();
        let mut significant = usable(&hs).into_iter().peekable();
        while let Some(left) = significant.next() {
            let Some(&right) = significant.peek() else { break };
            let left_end = edge(hs.get(left).ok_or_else(bad)?.edge)?.b;
            let right_end = edge(hs.get(right).ok_or_else(bad)?.edge)?.b;
            if left_end == right_end {
                hs.get_mut(left).ok_or_else(bad)?.usable = false;
                hs.get_mut(right).ok_or_else(bad)?.usable = false;
                significant.next();
            }
        }
        let ut = usable(&tails);
        let uh = usable(&hs);
        let crossing = inner.get(&v);
        let crossing_row = crossing.map(|_| {
            let row = previous_crossing
                .filter(|&(previous, _)| sweep_row(previous, v).is_eq())
                .map_or(event, |(_, row)| row);
            previous_crossing = Some((v, row));
            row
        });
        let right_intersection = match (crossing, tails.as_slice()) {
            (Some(pair), [left, right]) if pair.len() == 2 => {
                let (a, b) = (edge(left.edge)?, edge(right.edge)?);
                let (l, r) = (line(left.edge)?, line(right.edge)?);
                if a.a == Q::int(l.s) && b.a == Q::int(r.s) {
                    let point = pair_point(r, l, b.line < a.line);
                    point.1.is_finite().then_some(point)
                } else {
                    None
                }
            }
            _ => None,
        };
        let p = if let Some(crossing) = crossing {
            let shared_end = if wind { None } else {
                crossing_past_shared_end(crossing, &inner, &lines, &edges, &tails, &hs)
            };
            let cubic_crossing = if centered_cubic && crossing.len() == 2
                && let ([left, right], [first, second]) = (tails.as_slice(), hs.as_slice())
            {
                let (left_tail, right_tail) = (edge(left.edge)?, edge(right.edge)?);
                let (left_span, right_span) = (line(left.edge)?, line(right.edge)?);
                // At this exchange the uncut right span finishes near
                // the grid center, and its original intersection supplies
                // the crossing for both chains.
                let doubled_row = v.y.shl(1);
                let midpoint = |span: &Line| W::from(span.s.1.wrapping_add(span.e.1)) * v.d;
                let left_first = left_tail.a == Q::int(left_span.s);
                let right_first = right_tail.a == Q::int(right_span.s);
                let uncut_right_anchor = !left_first && right_first
                    && right_span.s.1 > 0 && right_span.e.1 > left_span.e.1
                    && (right_span.e.1 < 0 || right_span.e.1 == 0 && left_span.e.0 > left_span.s.0)
                    && doubled_row < midpoint(right_span);
                // A recut right span that surrounds the uncut left span
                // can keep its original intersection at this exchange.
                let recut_right_anchor = left_first && !right_first
                    && right_span.s.1 > left_span.s.1 && right_span.e.1 < left_span.e.1
                    && (right_span.e.0 > right_span.s.0 || left_span.e.1 > 0 || doubled_row > midpoint(left_span));
                // A long span centered on the Y grid can exchange places with
                // a shorter span without either span being cut beforehand.
                let centered = |outer: &Line, inner: &Line| {
                    outer.s.1 > inner.s.1 && outer.e.1 < inner.e.1
                        && outer.s.1 > 0 && outer.e.1 < 0
                        && outer.s.1.wrapping_add(outer.e.1).unsigned_abs() <= 1
                };
                let leftward = left_span.e.0 < left_span.s.0 && right_span.e.0 < right_span.s.0;
                let centered_uncut_anchor = left_first && right_first
                    && (centered(right_span, left_span) && (leftward || v.y.is_neg())
                        || centered(left_span, right_span) && leftward && v.y > W::ZERO);
                // A previous cut left of the origin can also leave the
                // centered right span as the source at the next exchange.
                let left_cut_anchor = left_first && !right_first && centered(right_span, left_span)
                    && right_tail.a.x.is_neg();
                let same_exchange = left_tail.line == edge(second.edge)?.line && right_tail.line == edge(first.edge)?.line
                    && left_span.tag == right_span.tag && left_span.dir != right_span.dir;
                // An earlier cut with an edge ending right of the origin
                // can retain the centered left span at this exchange.
                let keep_left_after_cut = same_exchange && uncut_right_anchor
                    && centered(left_span, right_span) && v.y > W::ZERO
                    && inner.get(&left_tail.a).is_some_and(|previous| {
                        previous.len() == 2 && previous.iter().any(|&(index, _, _, _)| {
                            index != left_tail.line
                                && lines.get(index).is_some_and(|span| span.tag == left_span.tag && span.e.0 > 0)
                        })
                    });
                if keep_left_after_cut {
                    Some(pair_point(left_span, right_span, left_tail.line < right_tail.line))
                } else {
                    (same_exchange && (uncut_right_anchor || recut_right_anchor || centered_uncut_anchor || left_cut_anchor))
                        .then(|| pair_point(right_span, left_span, right_tail.line < left_tail.line))
                }
            } else {
                None
            };
            let point = match shared_end.or(cubic_crossing) {
                Some(point) => point,
                None => intersection_point(
                    crossing, &inner, &at, &lines, &edges, &tails, &hs, &peaks, &separate_sweep_rows, &figs, workspace_factor,
                )?,
            };
            at.insert(v, point);
            point
        } else {
            *at.get(&v).ok_or_else(bad)?
        };
        // A horizontal span can remain level for ear tests through its next
        // grid crossing even when the vertices retain their computed heights.
        let horizontal_ear_y = match (crossing, tails.as_slice(), hs.as_slice()) {
            (Some(pair), [l, r], [hl, hr]) if pair.len() == 2
                && l.usable && !l.left && r.usable && r.left && !hl.usable && !hr.usable =>
            {
                let (le, re) = (edge(l.edge)?, edge(r.edge)?);
                let (left, right) = (line(l.edge)?, line(r.edge)?);
                let y = W::from(right.s.1).to_f64();
                if left.tag == right.tag && right.s.1 == right.e.1 && p.1 < y
                    && le.a == Q::int(left.s) && re.a == Q::int(right.s)
                    && let Some(next) = [hl, hr].into_iter().map(|head| &edges[head.edge])
                        .find(|edge| edge.line == re.line && edge.b.whole() && edge.b != Q::int(right.e))
                    && lines.iter().any(|other| other.tag == left.tag && other.s == left.s
                        && other.e != left.e && other.e.1 == left.e.1)
                {
                    horizontal_ear_heights.insert(next.b, y);
                    Some(y)
                } else {
                    None
                }
            }
            _ => None,
        };
        // A crossing on the grid still takes its floating-point coordinates
        // from the sloped span when both spans cross in their interiors.
        let p = if crossing.is_none() && v.whole() && let [l, r] = tails.as_slice() {
            let (a, b) = (edge(l.edge)?, edge(r.edge)?);
            let (la, lb) = (line(l.edge)?, line(r.edge)?);
            let interior = |l: &Line| v != Q::int(l.s) && v != Q::int(l.e);
            if interior(la) && interior(lb) && (la.s.1 == la.e.1) != (lb.s.1 == lb.e.1) {
                let point = if la.s.1 == la.e.1 {
                    pair_point(lb, la, b.line < a.line)
                } else {
                    pair_point(la, lb, a.line < b.line)
                };
                at.insert(v, point);
                point
            } else {
                p
            }
        } else {
            p
        };
        let following_ear_y = horizontal_ear_heights.remove(&v);
        let horizontal_span = crossing.and_then(|pair| pair.iter().find_map(|entry| {
            let line = lines.get(entry.0)?;
            (line.s.1 == line.e.1).then_some(entry.0)
        }));
        let ear_crossing = match (crossing, tails.as_slice()) {
            (Some(pair), [left, right]) if centered_cubic && pair.len() == 2 => {
                let (a, b) = (edge(left.edge)?, edge(right.edge)?);
                let (l, r) = (line(left.edge)?, line(right.edge)?);
                Some(EarCrossing {
                    exact: v.f64(),
                    left: pair_point(l, r, a.line < b.line),
                    right: right_intersection.unwrap_or_else(|| pair_point(r, l, b.line < a.line)),
                })
            }
            _ => None,
        };
        let position = BandPosition {
            event, crossing_row, right_intersection, horizontal_ear_y: horizontal_ear_y.or(following_ear_y), horizontal_span, ear_crossing,
        };
        // 1. the tails, left to right, each adds the vertex
        for &t in &ut {
            // (CArea: the edge's x0 y1 - x1 y0, added for a left boundary, taken away for a right)
            let tail = tails.get_mut(t).ok_or_else(bad)?;
            let start = &edge(tail.edge)?.a;
            let a = at.get(start).ok_or_else(bad)?;
            if OBSERVE {
                observe(*start, v, *a, p, tail.left);
            }
            let c = a.0 * p.1 - p.0 * a.1;
            if tail.left {
                acc += c;
            } else {
                acc -= c;
            }
            bands.add(tail, p, position)?;
        }
        let tl = ut.first().and_then(|&id| tails.get(id)).copied();
        let tr = ut.last().and_then(|&id| tails.get(id)).copied();
        match (uh.first(), tl) {
            (None, None) => {}
            (None, Some(tl)) => {
                // 2. no heads: the bands close, or two meet
                if !tl.left {
                    let (Some(a), Some(b)) = (tl.r, tr.and_then(|t| t.r)) else { return Err(bad()) };
                    if ut.len() < 2 {
                        return Err(bad());
                    }
                    if let Some(pr) = bands.get(a)?.prev {
                        bands.link(pr, b)?;
                    } else {
                        let left = active.get_mut(..pos).ok_or_else(bad)?.iter_mut().rfind(|chain| chain.usable).ok_or_else(bad)?;
                        left.r = Some(b);
                        bands.get_mut(b)?.prev = None;
                    }
                }
            }
            (Some(&h0), _) => {
                // 3. heads
                let mut rest: &[usize] = &uh;
                if !hs.get(h0).ok_or_else(bad)?.left {
                    if let Some(tl) = tl {
                        hs.get_mut(h0).ok_or_else(bad)?.r = tl.r;
                        rest = uh.split_first().ok_or_else(bad)?.1;
                    } else {
                        // a vertex inside a band: split it at its latest vertex
                        let &[_, ref inner @ .., right_head] = uh.as_slice() else { return Err(bad()) };
                        if right_head == h0 || !hs.get(right_head).ok_or_else(bad)?.left {
                            return Err(bad());
                        }
                        let left = active.get(..pos).ok_or_else(bad)?.iter().rfind(|chain| chain.usable).ok_or_else(bad)?;
                        let mut split = left.r.ok_or_else(bad)?;
                        while let Some(next) = bands.get(split)?.next {
                            let (a, b) = (bands.get(split)?, bands.get(next)?);
                            // Interpolation can perturb the height of crossings on the same row.
                            // Prefer their exact sweep order. Crossings of the same horizontal
                            // span can keep the computed height when choosing the split.
                            let before = if a.position.crossing_row.is_some()
                                && a.position.crossing_row == b.position.crossing_row
                            {
                                // Tied output heights of uncut crossings can
                                // still differ when evaluated on the right spans.
                                match (a.position.right_intersection, b.position.right_intersection) {
                                    (Some((_, y)), Some((_, z))) if a.v.1.partial_cmp(&b.v.1) == Some(Ordering::Equal)
                                        && y.partial_cmp(&z) != Some(Ordering::Equal) => y > z,
                                    _ if a.v.1 > b.v.1 && a.position.horizontal_span.is_some()
                                        && a.position.horizontal_span == b.position.horizontal_span => true,
                                    _ => a.position.event < b.position.event,
                                }
                            } else {
                                match a.v.1.partial_cmp(&b.v.1) {
                                    Some(Ordering::Greater) => true,
                                    Some(Ordering::Equal) => a.v.0 > b.v.0,
                                    Some(Ordering::Less) | None => false,
                                }
                            };
                            if !before {
                                break;
                            }
                            split = next;
                        }
                        let root = bands.get(split)?;
                        let next = root.next;
                        let duplicate = bands.node(root.v, root.position);
                        if let Some(next) = next {
                            bands.link(duplicate, next)?;
                        } else {
                            let right = active.get_mut(pos..).ok_or_else(bad)?.iter_mut().find(|chain| chain.usable).ok_or_else(bad)?;
                            right.r = Some(duplicate);
                        }
                        bands.get_mut(split)?.next = None;
                        let left = hs.get_mut(h0).ok_or_else(bad)?;
                        left.r = Some(split);
                        bands.add(left, p, position)?;
                        let right = hs.get_mut(right_head).ok_or_else(bad)?;
                        right.r = Some(duplicate);
                        bands.add(right, p, position)?;
                        bands.create(&mut hs, inner, None, p, position)?;
                        rest = &[];
                    }
                }
                let rest = rest.to_vec();
                bands.create(&mut hs, &rest, tr.as_ref(), p, position)?;
            }
        }
        active.splice(pos..pos, hs);
    }
    Ok(Scan { tris: bands.out, acc })
}
