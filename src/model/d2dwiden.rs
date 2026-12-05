//! Direct2D's widener (CPen / CWidener with the polygon sink), from the clean-room notes
//! (D2D.WIDEN): a figure widened by a circular pen in device space into its left rail and its
//! right rail, all in f64; lines offset along their normal, curves flattened and offset along
//! their own normal at every point, miter joins (limit 10) on the outer side of a corner and
//! the spine point on the inner one, flat caps. ID2D1Geometry::Widen hands the rails on as one
//! open figure each; DrawGeometry fills them as one WINDING polygon per figure.

use super::d2d::{flatten_t, single, Fig, Geom, Seg, M, P};
use super::{Fail, Res};
use crate::spec::{clause, hit, open};

use std::cmp::Ordering;

type V = (f64, f64);

fn sub(a: V, b: V) -> V {
    (a.0 - b.0, a.1 - b.1)
}

fn add(a: V, b: V) -> V {
    (a.0 + b.0, a.1 + b.1)
}

fn scale(a: V, k: f64) -> V {
    (a.0 * k, a.1 * k)
}

fn dot(a: V, b: V) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn cross(a: V, b: V) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// a segment in device space: a line to a point, or a cubic through its control points
#[derive(Clone, Copy)]
enum DSeg {
    L(V),
    C(V, V, V),
}

/// the line join at a corner
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Join {
    /// MITER with this limit (in pen radii)
    Miter(f64),
    Bevel,
    MiterOrBevel(f64),
    /// FORCE_ROUND_LINE_JOIN (ellipses, rounded rectangles): their corners are smooth
    Round,
}

impl Join {
    pub(super) fn parse(n: i64, limit: f32) -> Option<Self> {
        match n {
            0 => Some(Self::Miter(f64::from(limit))),
            1 => Some(Self::Bevel),
            2 => Some(Self::Round),
            3 => Some(Self::MiterOrBevel(f64::from(limit))),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Stroke {
    pub(super) caps: [Cap; 2],
    pub(super) join: Join,
}

pub(super) struct DashPattern<'a> {
    pub(super) cap: Cap,
    pub(super) lengths: &'a [f32],
    pub(super) offset: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DashContour {
    Path,
    Round,
    Rectangle,
    LineRectangle,
    PointRectangle,
}

impl DashContour {
    pub(super) fn for_rectangle(rect @ [l, t, r, b]: [f32; 4]) -> Self {
        if rect.into_iter().any(|value| !value.is_finite()) {
            return Self::Rectangle;
        }
        match (l.partial_cmp(&r), t.partial_cmp(&b)) {
            (Some(Ordering::Equal), Some(Ordering::Equal)) => Self::PointRectangle,
            (Some(Ordering::Equal), _) | (_, Some(Ordering::Equal)) => Self::LineRectangle,
            _ => Self::Rectangle,
        }
    }

    pub(super) fn for_geometry(geometry: &Geom, round: bool) -> Self {
        if round {
            return Self::Round;
        }
        match geometry {
            Geom::Rect(rect) => Self::for_rectangle(*rect),
            Geom::Xf(source, [a, b, c, d, _, _]) => {
                let source_contour = Self::for_geometry(source, false);
                let diagonal = *b == 0.0 && *c == 0.0;
                let positive_scale = diagonal && *a > 0.0 && *d > 0.0;
                let preserves_point = source_contour == Self::PointRectangle
                    && [a, b, c, d].into_iter().all(|v| v.is_finite())
                    && (diagonal || *a == 0.0 && *d == 0.0);
                if positive_scale || preserves_point { source_contour } else { Self::Path }
            }
            Geom::Ell(_) | Geom::RRect(_) | Geom::Path { .. } | Geom::BezierPath { .. } => Self::Path,
        }
    }

    pub(super) fn is_collapsed_rectangle(self) -> bool {
        matches!(self, Self::LineRectangle | Self::PointRectangle)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Cap {
    Flat,
    Square,
    Round,
    Triangle,
}

impl Cap {
    pub(super) fn parse(n: i64) -> Option<Self> {
        match n {
            0 => Some(Self::Flat),
            1 => Some(Self::Square),
            2 => Some(Self::Round),
            3 => Some(Self::Triangle),
            _ => None,
        }
    }

    fn segments(self, center: V, from: V, to: V, outward: V) -> Vec<DSeg> {
        let tip = add(center, outward);
        match self {
            Self::Flat => vec![DSeg::L(to)],
            Self::Square => vec![DSeg::L(add(from, outward)), DSeg::L(add(to, outward)), DSeg::L(to)],
            Self::Triangle => vec![DSeg::L(tip), DSeg::L(to)],
            Self::Round => {
                let kappa = 4.0 * (2.0f64.sqrt() - 1.0) / 3.0;
                let along = scale(outward, kappa);
                let from_mid = add(tip, scale(sub(from, center), kappa));
                let to_mid = add(tip, scale(sub(to, center), kappa));
                vec![DSeg::C(add(from, along), from_mid, tip), DSeg::C(to_mid, add(to, along), to)]
            }
        }
    }
}

/// the pen's shape in device space
#[derive(Clone, Copy)]
enum Shape {
    /// a circle of radius R: radius vectors are device vectors
    Circle,
    /// an ellipse, the unit circle through M (row 0 negated when M turns over), with its inverse:
    /// radius vectors are unit vectors in the pen's own space
    Ellipse { m: [f64; 4], inv: [f64; 4] },
}

struct Pen {
    r: f64,
    refine: f64,
    shape: Shape,
}

impl Pen {
    /// radiusVector: v (a device tangent) in the pen's space at the pen's radius
    fn rad(&self, v: V) -> V {
        let u = match self.shape {
            Shape::Circle => v,
            Shape::Ellipse { inv, .. } => ((v.1 * inv[2]) + (v.0 * inv[0]), (v.1 * inv[3]) + (v.0 * inv[1])),
        };
        let f = self.r / ((u.1 * u.1) + (u.0 * u.0)).sqrt();
        (u.0 * f, u.1 * f)
    }

    /// a turn of 90 degrees, in device space: the offset of a radius vector (rail 0 p - off,
    /// rail 1 p + off)
    fn off(&self, rad: V) -> V {
        let q = (-rad.1, rad.0);
        match self.shape {
            Shape::Circle => q,
            Shape::Ellipse { m, .. } => ((q.0 * m[0]) + (q.1 * m[2]), (q.1 * m[3]) + (q.0 * m[1])),
        }
    }

    /// penVec: a radius vector in device space
    fn vec(&self, rad: V) -> V {
        match self.shape {
            Shape::Circle => rad,
            Shape::Ellipse { m, .. } => ((rad.0 * m[0]) + (rad.1 * m[2]), (rad.1 * m[3]) + (rad.0 * m[1])),
        }
    }
}

fn unmodeled() -> Fail {
    Fail::Unmodeled(open::D2D_RT)
}

/// the end of a rail
fn end(rail: &[DSeg]) -> Res<V> {
    match rail.last() {
        Some(DSeg::L(p) | DSeg::C(_, _, p)) => Ok(*p),
        None => Err(unmodeled()),
    }
}

/// BezierDistance: the control point distance, in radii, of the cubic arc of a turn whose
/// cosine is dt / R^2 (4/3 tan of a quarter of it)
fn bezier_distance(dt: f64, r: f64) -> f64 {
    let rr = r * r;
    let c2 = (rr + dt) * 0.5;
    if c2 < 0.0 {
        return 0.0;
    }
    let s2 = rr - c2;
    if s2 <= 0.0 {
        return 0.0;
    }
    let sn = s2.sqrt();
    let num = (r - c2.sqrt()) * (4.0 / 3.0);
    if sn * 1e-6 >= num { 0.0 } else { num / sn }
}

/// RoundCorner: the arc from p0 (radius vector `from` around the spine point) to p3 (`to`):
/// a line when the turn is within the refinement, one cubic up to 90 degrees, else two split at
/// the bisector
fn round_corner(pen: &Pen, at: V, p0: V, p3: V, from: V, to: V, sweep: bool) -> Vec<DSeg> {
    let dt = dot(from, to);
    if dt > pen.refine {
        return vec![DSeg::L(p3)];
    }
    let rr = pen.r * pen.r;
    if dt >= 0.0 {
        let d = bezier_distance(dt, pen.r);
        return vec![DSeg::C(add(p0, scale(pen.vec(from), d)), sub(p3, scale(pen.vec(to), d)), p3)];
    }
    let re = from.0 * to.0 - from.1 * to.1;
    let im = to.0 * from.1 + from.0 * to.1;
    let mut mx = ((rr + re) * 0.5).abs().sqrt();
    let mut my = ((rr - re) * 0.5).abs().sqrt() * if im > 0.0 { 1.0 } else { -1.0 };
    let c = if sweep { (-to.1) * mx + to.0 * my } else { to.1 * mx + (-to.0) * my };
    if c < 0.0 {
        mx = -mx;
        my = -my;
    }
    let c2 = ((mx * to.0 + my * to.1).abs() + rr) * 0.5;
    let mut d = 0.0;
    if !(c2 < 0.0) && rr - c2 > 0.0 {
        let sn = (rr - c2).sqrt();
        let num = (pen.r - c2.sqrt()) * (4.0 / 3.0);
        if !(sn * 1e-6 >= num) {
            d = num / sn;
        }
    }
    let q = if sweep { (-my, mx) } else { (my, -mx) };
    let pm = add(at, pen.vec(q));
    let mm = scale(pen.vec((mx, my)), d);
    vec![DSeg::C(add(p0, scale(pen.vec(from), d)), sub(pm, mm), pm), DSeg::C(add(pm, mm), sub(p3, scale(pen.vec(to), d)), p3)]
}

struct Rails {
    /// rail 0, the spine point minus the offset (left in y-down device space)
    l: Vec<DSeg>,
    /// rail 1
    r: Vec<DSeg>,
    /// the radius vector the rails were last offset by
    rad: V,
    /// the spine point
    at: V,
}

impl DSeg {
    fn end(&self) -> V {
        match *self { Self::L(p) | Self::C(_, _, p) => p }
    }

    fn sink(&self) -> Seg {
        match *self {
            Self::L(p) => Seg::L(sink_point(p)),
            Self::C(a, b, c) => Seg::C(sink_point(a), sink_point(b), sink_point(c)),
        }
    }
}

fn sink_point((x, y): V) -> P {
    (single(x), single(y))
}

impl Rails {
    fn polygon(&self, start: Option<Vec<DSeg>>, finish: &[DSeg]) -> Res<Fig> {
        let right = self.r.first().ok_or_else(unmodeled)?.end();
        let skip = usize::from(start.is_some());
        let mut segs: Vec<_> = start.into_iter().flatten().map(|s| s.sink()).collect();
        segs.extend(self.l.iter().skip(skip).map(DSeg::sink));
        segs.extend(finish.iter().map(DSeg::sink));
        for pair in self.r.windows(2).rev() {
            let [last, next] = pair else { return Err(unmodeled()); };
            let p = sink_point(last.end());
            segs.push(match *next {
                DSeg::L(_) => Seg::L(p),
                DSeg::C(a, b, _) => Seg::C(sink_point(b), sink_point(a), p),
            });
        }
        Ok(Fig { start: sink_point(right), segs, closed: false })
    }

    /// DoCorner, polygon sink: the outer rail gets the miter (or the clipped miter's two
    /// points, or nothing: a bevel), then the next segment's offset point; the inner rail the
    /// spine point, then the next offset point
    fn corner(&mut self, pen: &Pen, vin: V, vout: V, join: Join) -> Res<()> {
        let rad_out = pen.rad(vout);
        let o = pen.off(rad_out);
        let c = self.at;
        let (next_l, next_r) = (sub(c, o), add(c, o));
        let det = cross(vin, vout);
        let dt = dot(vin, vout);
        let parallel = dt.abs() * 1e-4 >= det.abs();
        if parallel {
            if dt > 0.0 {
                return Ok(());
            }
            hit(clause::D2D_WIDEN_TURN);
            // The reversal exchanges the recorded endpoints. The next segment uses its own radius.
            if let Join::Miter(lim) = join {
                let (left, right) = (end(&self.l)?, end(&self.r)?);
                let extension = scale(pen.vec(self.rad), lim.max(1.0));
                self.l.extend([add(left, extension), add(right, extension), right].map(DSeg::L));
                self.r.extend([add(right, extension), add(left, extension), left].map(DSeg::L));
                self.rad = rad_out;
                return Ok(());
            }
            if matches!(join, Join::Bevel | Join::MiterOrBevel(_)) {
                let (left, right) = (end(&self.l)?, end(&self.r)?);
                self.l.push(DSeg::L(right));
                self.r.push(DSeg::L(left));
                self.rad = rad_out;
                return Ok(());
            }
        }
        // A round reversal puts the arc on rail 1 and the spine point on rail 0.
        let outer_left = !parallel && det > 0.0;
        let lim = match join {
            Join::Miter(l) | Join::MiterOrBevel(l) => l.max(1.0),
            Join::Bevel => 0.0,
            Join::Round => {
                // a round join: the inner rail to the spine point and on, the outer one the arc
                hit(clause::D2D_WIDEN_ARC);
                let (outer, inner, next, inext) = if outer_left { (&mut self.l, &mut self.r, next_l, next_r) } else { (&mut self.r, &mut self.l, next_r, next_l) };
                inner.extend([DSeg::L(c), DSeg::L(inext)]);
                let p0 = end(outer)?;
                outer.extend(round_corner(pen, c, p0, next, self.rad, rad_out, !outer_left));
                self.rad = rad_out;
                return Ok(());
            }
        };
        let (cur, next) = if outer_left { (end(&self.l)?, next_l) } else { (end(&self.r)?, next_r) };
        let dot_r = -dot(rad_out, self.rad);
        let rr = pen.r * pen.r;
        let ll = lim * pen.r;
        let d = sub(next, cur);
        let (n_in, n_out) = (cross(d, vout), cross(d, vin));
        let valid = if det < 0.0 { n_in < 0.0 && n_out > 0.0 && det < n_in * 1e-6 } else { n_in > 0.0 && n_out < 0.0 && det > n_in * 1e-6 };
        let mut pts = Vec::new();
        let miter = if join == Join::Bevel {
            None
        } else if !valid {
            (dot_r < 0.0).then_some(next)
        } else {
            let m = add(cur, scale(vin, n_in / det));
            let a = (rr * lim) * lim;
            (((a - (rr + rr)) * rr) >= a * dot_r).then_some(m)
        };
        match miter {
            Some(m) => pts.push(m),
            None if matches!(join, Join::Miter(_)) => {
                // the miter clipped at lim radii from the corner
                let den = (rr + dot_r) / 2.0;
                if den > 0.0 {
                    let den = den.sqrt();
                    let num = (rr - dot_r) / 2.0;
                    let num = if num < 0.0 { 0.0 } else { num.sqrt() };
                    let s = (ll - num).max(0.0);
                    if den > s * 1e-6 {
                        let s = s / den;
                        pts.push(add(cur, scale(pen.vec(self.rad), s)));
                        pts.push(sub(next, scale(pen.vec(rad_out), s)));
                    }
                }
            }
            None => {}
        }
        if !matches!(join, Join::Miter(_)) || !lim.is_infinite() || miter.is_some() {
            pts.push(next);
        }
        let inner = if outer_left { next_r } else { next_l };
        let pts = pts.into_iter().map(DSeg::L);
        if outer_left {
            self.l.extend(pts);
            self.r.extend([DSeg::L(c), DSeg::L(inner)]);
        } else {
            self.r.extend(pts);
            self.l.extend([DSeg::L(c), DSeg::L(inner)]);
        }
        self.rad = rad_out;
        Ok(())
    }

    /// both rails to p, offset by the radius vector
    fn to(&mut self, pen: &Pen, p: V, rad: V) {
        let o = pen.off(rad);
        self.l.push(DSeg::L(sub(p, o)));
        self.r.push(DSeg::L(add(p, o)));
        self.rad = rad;
        self.at = p;
    }

    /// Offset a flattened curve station, refining a tight turn along its chord.
    fn curve_point(&mut self, pen: &Pen, pt: V, tangent: V, last: bool, [previous, incoming]: [V; 2]) -> Res<V> {
        let rad = if dot(tangent, tangent) >= 1e-12 { pen.rad(tangent) } else { self.rad };
        if dot(rad, self.rad) >= pen.refine {
            let o = pen.off(rad);
            let (nl, nr) = (sub(pt, o), add(pt, o));
            let (cl, cr) = (end(&self.l)?, end(&self.r)?);
            if (nr.1 - cr.1) * (nl.1 - cl.1) + (nr.0 - cr.0) * (nl.0 - cl.0) > 0.0 {
                self.to(pen, pt, rad);
                return Ok(tangent);
            }
        }
        let chord = sub(pt, previous);
        if !(dot(chord, chord) > 1e-12) {
            return Ok(incoming);
        }
        hit(clause::D2D_WIDEN_ARC);
        let chord_rad = pen.rad(chord);
        self.round_to(pen, chord_rad, previous, incoming, chord)?;
        self.to(pen, pt, chord_rad);
        if last {
            self.round_to(pen, rad, pt, chord, tangent)?;
            Ok(tangent)
        } else {
            Ok(chord)
        }
    }

    /// RoundTo, polygon sink: the refinement of a curve turning tighter than the pen, at the
    /// spine point `c` from the current radius vector to `rad_new`: the outer rail the arc, the
    /// inner one the spine point and its new offset point, and rail 0 a closed pie of the pen
    /// on the inner side (its old and new inner points, the arc between, the spine point)
    fn round_to(&mut self, pen: &Pen, rad_new: V, c: V, vin: V, vout: V) -> Res<()> {
        let o = pen.off(rad_new);
        let (n0, n1) = (sub(c, o), add(c, o));
        let outer0 = cross(vin, vout) > 0.0;
        let old_in = if outer0 { end(&self.r)? } else { end(&self.l)? };
        if outer0 {
            let p0 = end(&self.l)?;
            self.l.extend(round_corner(pen, c, p0, n0, self.rad, rad_new, false));
            self.r.extend([DSeg::L(c), DSeg::L(n1)]);
        } else {
            let p0 = end(&self.r)?;
            self.r.extend(round_corner(pen, c, p0, n1, self.rad, rad_new, true));
            self.l.extend([DSeg::L(c), DSeg::L(n0)]);
        }
        let (a, b, from, to) = if outer0 { (old_in, n1, scale(self.rad, -1.0), scale(rad_new, -1.0)) } else { (n0, old_in, rad_new, self.rad) };
        let keep = end(&self.l)?;
        self.l.push(DSeg::L(a));
        self.l.extend(round_corner(pen, c, a, b, from, to, false));
        self.l.extend([b, c, a, keep].map(DSeg::L));
        self.rad = rad_new;
        self.at = c;
        Ok(())
    }
}

/// the tangents a cubic starts and ends with (a control point at the end skipped while
/// within the fuzz)
fn tangents(p0: V, c1: V, c2: V, c3: V, tol: f64) -> (V, V) {
    let fuzz = tol * tol * 1e-4;
    let pick = |vs: [V; 3], f: f64| vs.into_iter().find(|v| dot(*v, *v) > f).unwrap_or(vs[2]);
    (pick([sub(c1, p0), sub(c2, p0), sub(c3, p0)], fuzz), pick([sub(c3, c2), sub(c3, c1), sub(c3, p0)], fuzz / 8.0))
}

const MIN_FLATTENING_TOLERANCE: f32 = f32::from_bits(0x358637bd);

fn flattening_tolerance(tol: f32) -> f64 {
    f64::from(if tol > 0.0 { tol.max(MIN_FLATTENING_TOLERANCE) } else { 0.25 })
}

fn line_transform(m: &M, (x, y): P) -> V {
    let [a, b, c, d, e, f] = m.map(f64::from);
    let (x, y) = (f64::from(x), f64::from(y));
    ((a * x + c * y) + e, (b * x + d * y) + f)
}

fn short_line(from: V, to: V, tol: f64) -> bool {
    let d = sub(to, from);
    dot(d, d) <= tol * 1e-4
}

fn short_cubic(start: V, controls: [V; 3], tol: f64) -> bool {
    let fuzz = tol * tol * 1e-4;
    controls.into_iter().all(|point| {
        let delta = sub(point, start);
        dot(delta, delta) <= fuzz
    })
}

fn curve_transform(m: &M, (x, y): P) -> V {
    let p = ((m[0] * x + m[2] * y) + m[4], (m[1] * x + m[3] * y) + m[5]);
    (f64::from(p.0), f64::from(p.1))
}

fn make_pen(m: &M, w: f32, tol: f64) -> Res<Option<Pen>> {
    let hw = w.abs() * 0.5;
    let pm = [hw * m[0], hw * m[1], hw * m[2], hw * m[3]];
    // Rmax, the pen ellipse's largest semi-axis, in f32
    let rmax = if pm[1] == 0.0 && pm[2] == 0.0 {
        let (a, b) = (pm[0].abs(), pm[3].abs());
        if a.is_nan() || b.is_nan() { f32::NAN } else { a.max(b) }
    } else {
        let a = pm[0] * pm[0] + pm[1] * pm[1];
        let b = pm[0] * pm[2] + pm[3] * pm[1];
        let c = pm[3] * pm[3] + pm[2] * pm[2];
        let s = (((b * 4.0) * b) + (a - c) * (a - c)).sqrt();
        ((s + (c + a)) * 0.5).sqrt()
    };
    let rmax = f64::from(rmax);
    let p = pm.map(f64::from);
    let eps2 = (0.004 * tol) * (0.004 * tol);
    let (r, shape) = if p[0] == p[3] && p[1] == -p[2] {
        let n2 = p[1] * p[1] + p[0] * p[0];
        if !(n2 >= eps2) {
            return Ok(None);
        }
        (n2.sqrt(), Shape::Circle)
    } else {
        hit(clause::D2D_WIDEN_PEN);
        let n2 = (p[1] * p[1] + p[0] * p[0]) + (p[3] * p[3] + p[2] * p[2]);
        let mut det = p[3] * p[0] - p[1] * p[2];
        if !(n2 >= eps2) || !(det.abs() >= eps2) {
            return Ok(None);
        }
        let mut m = p;
        if det < 0.0 {
            m[0] = -m[0];
            m[1] = -m[1];
            det = -det;
        }
        let inv = 1.0 / det;
        (1.0, Shape::Ellipse { m, inv: [m[3] * inv, (-m[1]) * inv, (-m[2]) * inv, inv * m[0]] })
    };
    if !r.is_finite() {
        return Err(unmodeled());
    }
    let rr = r * r;
    let refine = if tol > rmax {
        rr * -2.0
    } else {
        let g = 1.0 - tol / rmax;
        rr * (((g + g) * g) - 1.0)
    };
    Ok(Some(Pen { r, refine, shape }))
}

pub(super) fn has_pen(m: &M, w: f32, tol: f32) -> Res<bool> {
    Ok(make_pen(m, w, flattening_tolerance(tol))?.is_some())
}

/// the rails of every figure, f32, as Widen sends them: the right rail's start, the left rail,
/// the right rail back to its start. `m` the world transform, `w` the stroke width, `round` the
/// segments flagged FORCE_ROUND_LINE_JOIN, `tol` the flattening tolerance
pub fn widen(figs: &[Fig], round: bool, m: &M, w: f32, tol: f32) -> Res<Vec<Fig>> {
    widen_with_style(figs, round, m, w, tol, Stroke { caps: [Cap::Flat; 2], join: Join::Miter(10.0) })
}

pub(super) fn widen_with_style(figs: &[Fig], round: bool, m: &M, w: f32, tol: f32, style: Stroke) -> Res<Vec<Fig>> {
    Ok(widen_stroke(figs, round, m, w, tol, style)?.0)
}

pub(super) fn widen_for_draw(
    figs: &[Fig], round: bool, m: &M, w: f32, style: Option<Stroke>,
) -> Res<(Vec<Fig>, bool)> {
    let style = style.unwrap_or(Stroke { caps: [Cap::Flat; 2], join: Join::Miter(10.0) });
    widen_stroke(figs, round, m, w, 0.25, style)
}

fn widen_stroke(
    figs: &[Fig], round: bool, m: &M, w: f32, tol: f32, style: Stroke,
) -> Res<(Vec<Fig>, bool)> {
    let [start_cap, end_cap] = style.caps;
    let corner = |skipped| if round || style.join == Join::Round { Join::Round } else if skipped { Join::Miter(1.0) } else { style.join };
    let tol = flattening_tolerance(tol);
    let Some(pen) = make_pen(m, w, tol)? else { return Ok((Vec::new(), false)); };
    let lf = |p: P| line_transform(m, p);
    let cf = |p| curve_transform(m, p);
    let mut out = Vec::new();
    let mut skipped_short_cubic = false;
    for f in figs {
        let start = lf(f.start);
        // Discard the compact arc figure's zero-length sides before the
        // line and cubic transforms can round their common points differently.
        let mut source = f.start;
        let mut final_zero_cubic = false;
        let mut segs: Vec<_> = f.segs.iter().filter_map(|s| match *s {
            Seg::L(p) if round && source == p => None,
            Seg::L(p) => {
                source = p;
                final_zero_cubic = false;
                Some((DSeg::L(lf(p)), false))
            }
            Seg::C(a, b, c) => {
                let end = cf(c);
                // A zero-length source cubic can still have a device extent due to rounding.
                final_zero_cubic = source == a && a == b && b == c;
                let empty = final_zero_cubic && short_cubic(lf(source), [end; 3], tol);
                source = c;
                Some((DSeg::C(cf(a), cf(b), end), empty))
            }
        }).collect();
        let last_pt = segs.iter().rfind(|(_, empty)| !empty).map(|(segment, _)| segment.end());
        if f.closed && (!(round || final_zero_cubic) || source != f.start) && last_pt.is_some_and(|e| e != start) {
            segs.push((DSeg::L(start), false));
        }
        let mut rails: Option<Rails> = None;
        let mut first = (0.0, 0.0);
        let mut last_t = (0.0, 0.0);
        let mut p = start;
        let mut skipped = false;
        let mut skipped_at_start = false;
        for (sg, empty) in segs {
            let (t0, t1) = match sg {
                DSeg::L(q) => (sub(q, p), sub(q, p)),
                DSeg::C(a, b, c) => tangents(p, a, b, c, tol),
            };
            let q = match sg {
                DSeg::L(q) | DSeg::C(_, _, q) => q,
            };
            let degenerate = empty || match sg {
                DSeg::L(q) => short_line(p, q, tol),
                DSeg::C(a, b, c) => {
                    let short = short_cubic(p, [a, b, c], tol);
                    skipped_short_cubic |= short;
                    short
                },
            };
            if degenerate {
                skipped = true;
                skipped_at_start |= rails.is_none();
                continue;
            }
            let join = corner(skipped);
            skipped = false;
            match &mut rails {
                None => {
                    let mut rs = Rails { l: Vec::new(), r: Vec::new(), rad: (0.0, 0.0), at: p };
                    rs.to(&pen, p, pen.rad(t0));
                    rails = Some(rs);
                    first = t0;
                }
                Some(rs) => {
                    // (a round join of smooth segments: no turn)
                    rs.corner(&pen, last_t, t0, join)?;
                }
            }
            let Some(rs) = &mut rails else { return Err(unmodeled()) };
            match sg {
                DSeg::L(q) => {
                    // AcceptLinePoint: the offset the rails hold (a corner straight within
                    // the fuzz keeps the last one, a curve's end tangent's)
                    let rad = rs.rad;
                    rs.to(&pen, q, rad);
                }
                DSeg::C(a, b, c) => {
                    hit(clause::D2D_WIDEN_CURVE);
                    let bz = [p, a, b, c].map(|v| [v.0, v.1]);
                    let mut pts: Vec<(V, V, bool)> = flatten_t(bz, tol).into_iter().map(|(v, _, t)| ((v[0], v[1]), (t[0], t[1]), false)).collect();
                    pts.push((c, t1, true));
                    // AcceptCurvePoint: each point offset along its tangent, unless the turn
                    // from the last is past the refinement or a rail would run backwards
                    // The first refinement starts from the pen direction retained at the join.
                    let (mut prev_p, mut prev_t) = (p, pen.vec(rs.rad));
                    for (pt, tg, last) in pts {
                        prev_t = rs.curve_point(&pen, pt, tg, last, [prev_p, prev_t])?;
                        prev_p = pt;
                    }
                }
            }
            last_t = t1;
            p = q;
        }
        let Some(mut rs) = rails else {
            if !f.segs.is_empty() {
                let caps = if f.closed { [Cap::Round; 2] } else { style.caps };
                let tangent = (f64::from(m[0]), f64::from(m[1]));
                out.push(cap_pair(&pen, start, tangent, caps));
            }
            continue;
        };
        if f.closed {
            rs.at = start;
            // The seam includes the skipped segments on either side of the starting point.
            rs.corner(&pen, last_t, first, corner(skipped || skipped_at_start))?;
        }
        let opposite = end(&rs.r)?;
        let finish = if f.closed || end_cap == Cap::Flat {
            vec![DSeg::L(opposite)]
        } else {
            // The rails may retain the pen direction of a preceding, nearly parallel segment.
            let outward = pen.vec(rs.rad);
            end_cap.segments(p, end(&rs.l)?, opposite, outward)
        };
        out.push(rs.polygon(None, &finish)?);
        if !f.closed && start_cap != Cap::Flat {
            let outward = scale(pen.vec(pen.rad(first)), -1.0);
            let start_right = rs.r.first().ok_or_else(unmodeled)?.end();
            let start_left = rs.l.first().ok_or_else(unmodeled)?.end();
            let body = start_cap.segments(start, start_right, start_left, outward);
            let segs = body.iter().map(DSeg::sink).chain(std::iter::once(Seg::L(sink_point(start_right)))).collect();
            out.push(Fig { start: sink_point(start_right), segs, closed: false });
        }
    }
    hit(clause::D2D_WIDEN);
    Ok((out, skipped_short_cubic))
}

#[derive(Clone, Copy)]
struct CurveChord {
    entry: V,
    exit: V,
    first: bool,
    last: bool,
}

struct DashChord {
    start: V,
    finish: V,
    source_length: Option<f64>,
    curve: Option<CurveChord>,
    zero_side: Option<V>,
    skipped: bool,
}

struct DashEdge {
    start: V,
    finish: V,
    tangent: V,
    from: f64,
    to: f64,
    from_error: f64,
    // A shared pattern station can travel a different source distance on each line.
    station_to_source: f64,
    pattern_to_source: f64,
    pattern_phase: f64,
    pattern_cycles: f64,
    direction: V,
    length: f64,
    curve: Option<CurveChord>,
    group_start: f64,
    group_station: f64,
    group_phase: f64,
    group_cycles: f64,
    skipped: bool,
}

impl DashEdge {
    fn distance(&self, at: f64) -> f64 {
        if at <= self.from { 0.0 }
        else { (((at - self.from) - self.from_error) * self.station_to_source).max(0.0) }
    }

    fn point(&self, at: f64, cut_distance: Option<f64>) -> V {
        if at >= self.to { self.finish }
        else { self.point_at_distance(cut_distance.unwrap_or_else(|| self.distance(at))) }
    }

    fn point_at_distance(&self, distance: f64) -> V {
        add(self.start, scale(self.direction, distance))
    }

    fn tangent_at(&self, at: f64, cut_distance: Option<f64>) -> V {
        let Some(curve) = self.curve else { return self.direction; };
        if at >= self.to { curve.exit }
        else { self.tangent_at_distance(curve, cut_distance.unwrap_or_else(|| self.distance(at))) }
    }

    fn tangent_at_distance(&self, curve: CurveChord, distance: f64) -> V {
        // The curve station buffer stores cumulative chord lengths.
        let t = distance / ((self.group_start + self.length) - self.group_start);
        add(scale(curve.exit, t), scale(curve.entry, 1.0 - t))
    }

    // The gap end is in the old cycle and the dot end is in the new one. Evaluate both
    // positions in the curve's local coordinates so a rounding difference can reach the rails.
    fn dot_distances(&self, dot: DotBoundary) -> [f64; 2] {
        let cycles = dot.cycle - self.group_cycles;
        let end = -dot.phase - self.group_phase;
        let begin = dot.period - dot.phase - self.group_phase;
        [((begin + (cycles - 1.0) * dot.period - self.group_station) * self.station_to_source).max(0.0),
         ((end + cycles * dot.period - self.group_station) * self.station_to_source).max(0.0)]
    }

    fn entry(&self) -> V {
        self.curve.map_or(self.tangent, |curve| curve.entry)
    }

    fn exit(&self) -> V {
        self.curve.map_or(self.tangent, |curve| curve.exit)
    }
}

fn rectangle_perpendicular(m: &M, side: usize) -> V {
    let [a, b, c, d, _, _] = m.map(f64::from);
    match side % 4 {
        0 => (d, -c),
        1 => (-b, a),
        2 => (-d, c),
        _ => (b, -a),
    }
}

fn rectangle_zero_tangent(m: &M, side: usize) -> V {
    let [a, b, c, d, _, _] = m.map(f64::from);
    let orientation = (a * d - b * c).signum();
    scale(rectangle_perpendicular(m, side), orientation)
}

fn dash_chords(fig: &Fig, contour: DashContour, m: &M, tol: f64) -> Vec<DashChord> {
    let round = contour == DashContour::Round;
    let mut chords = Vec::new();
    let mut source = fig.start;
    let mut start = line_transform(m, source);
    let mut skipped = false;
    let close = fig.closed.then_some(Seg::L(fig.start));
    for (index, seg) in fig.segs.iter().copied().chain(close).enumerate() {
        match seg {
            Seg::L(p) => {
                if source == p {
                    if matches!(contour, DashContour::Rectangle | DashContour::LineRectangle) {
                        // A line rectangle keeps this perpendicular under reflection.
                        let tangent = if contour == DashContour::LineRectangle {
                            rectangle_perpendicular(m, index)
                        } else {
                            rectangle_zero_tangent(m, index)
                        };
                        // A collapsed side contributes a perpendicular to the
                        // transformed line at the same dash station.
                        if tangent != (0.0, 0.0) {
                            chords.push(DashChord {
                                start, finish: start, source_length: Some(0.0),
                                curve: None, zero_side: Some(tangent), skipped: false,
                            });
                        }
                        continue;
                    }
                    // Closing an already coincident figure does not add an authored segment.
                    skipped |= !round && index < fig.segs.len();
                    continue;
                }
                let finish = line_transform(m, p);
                // A rectangle contributes its authored, nonzero sides even
                // when a path line of that length would be dropped.
                let too_short = match contour {
                    DashContour::Rectangle | DashContour::LineRectangle | DashContour::PointRectangle => start == finish,
                    DashContour::Path | DashContour::Round => short_line(start, finish, tol),
                };
                if too_short {
                    skipped |= !round;
                    continue;
                }
                let delta = (f64::from(p.0) - f64::from(source.0), f64::from(p.1) - f64::from(source.1));
                chords.push(DashChord {
                    start, finish, source_length: Some(dot(delta, delta).sqrt()), curve: None, zero_side: None, skipped,
                });
                source = p;
                start = finish;
            }
            Seg::C(a, b, c) => {
                let [a, b, finish] = [a, b, c].map(|p| curve_transform(m, p));
                if short_cubic(start, [a, b, finish], tol) {
                    skipped |= !round;
                    continue;
                }
                let (mut entry, end) = tangents(start, a, b, finish, tol);
                let bezier = [start, a, b, finish].map(|(x, y)| [x, y]);
                let stations = flatten_t(bezier, tol);
                let rest = stations.into_iter().map(|([x, y], _, [tx, ty])| ((x, y), (tx, ty), false));
                let mut first = true;
                for (point, exit, last) in rest.chain(std::iter::once((finish, end, true))) {
                    if point == start {
                        if first && last {
                            // A returning cubic can keep both tangents without advancing the dash.
                            let curve = Some(CurveChord { entry, exit, first, last });
                            chords.push(DashChord { start, finish: point, source_length: None, curve, zero_side: None, skipped });
                        }
                        if last && !first {
                            if let Some(curve) = chords.last_mut().and_then(|chord| chord.curve.as_mut()) {
                                curve.exit = exit;
                                curve.last = true;
                            }
                        }
                        continue;
                    }
                    let curve = Some(CurveChord { entry, exit, first, last });
                    chords.push(DashChord { start, finish: point, source_length: None, curve, zero_side: None, skipped: first && skipped });
                    start = point;
                    entry = exit;
                    first = false;
                }
                source = c;
            }
        }
        skipped = false;
    }
    // A skipped authored tail contributes to the join across a stationary seam.
    if fig.closed && skipped && chords.iter().all(|chord| chord.start == chord.finish) {
        if let Some(head) = chords.first_mut() {
            head.skipped = true;
        }
    }
    chords
}

fn advance_dash_phase(phase: f64, distance: f64, period: f64, cycle_end: f64) -> (f64, f64) {
    let left = cycle_end - phase;
    if distance < left {
        (phase + distance, 0.0)
    } else {
        let cycles = 1.0 + ((distance - left) / period).floor();
        ((distance - cycles * period) + phase, cycles)
    }
}

fn dash_edges(fig: &Fig, contour: DashContour, m: &M, tol: f64, raw_phase: f64, raw_period: f64, base_scale: f64) -> Res<Vec<DashEdge>> {
    let [a, b, c, d, _, _] = m.map(f64::from);
    let inv = 1.0 / (d * a - b * c);
    let [a, b, c, d] = [d * inv, -b * inv, -c * inv, a * inv];
    // Pull the source-space Euclidean metric back through the world transform.
    let (xx, xy, yy) = (a * a + b * b, 2.0 * (a * c + b * d), c * c + d * d);
    let period = raw_period.max(MIN_DASH_PERIOD);
    let cycle_end = period - raw_phase * base_scale;
    let mut edges = Vec::new();
    let mut at = 0.0;
    let mut curve_length = 0.0;
    let mut curve_source_length = 0.0;
    // Carry a separate cursor in original pattern units for locally scaled lines.
    let mut pattern_length = 0.0;
    let mut pattern_phase = 0.0;
    let mut pattern_cycles = 0.0;
    let pattern_end = raw_period - raw_phase;
    let mut actual_cycles = 0.0;
    let (mut actual_phase, mut source_phase) = (0.0f64, 0.0f64);
    for DashChord { start, finish, source_length, curve, zero_side, skipped } in dash_chords(fig, contour, m, tol) {
        let tangent = sub(finish, start);
        if start == finish && let Some(tangent) = zero_side.or_else(|| curve.map(|curve| curve.entry)) {
            edges.push(DashEdge {
                start, finish, tangent, from: at, to: at, from_error: 0.0,
                station_to_source: 1.0, direction: tangent, length: 0.0, curve, skipped,
                pattern_to_source: 1.0, pattern_phase, pattern_cycles,
                group_start: curve_source_length, group_station: curve_length, group_phase: actual_phase, group_cycles: actual_cycles,
            });
            continue;
        }
        let (tx, ty) = tangent;
        let length = (xx * tx * tx + xy * tx * ty + yy * ty * ty).sqrt();
        let direction = scale(tangent, 1.0 / length);
        let stretch = dot(tangent, tangent).sqrt() / source_length.unwrap_or(length);
        let pattern_to_source = (MIN_DASH_PERIOD / (raw_period * stretch)).max(1.0);
        let station_to_source = pattern_to_source / base_scale;
        let distance = source_length.unwrap_or(length) / station_to_source;
        let to = at + distance;
        if !(to > at && to.is_finite() && length > 0.0 && length.is_finite()) {
            return Err(unmodeled());
        }
        // Source distances place shared line vertices. Curve lengths use the flattened chords.
        let mut from_error = actual_phase - source_phase;
        if from_error.abs() > period * 0.5 {
            from_error -= period.copysign(from_error);
        }
        edges.push(DashEdge {
            start, finish, tangent, from: at, to, from_error, station_to_source, direction, length, curve, skipped,
            pattern_to_source, pattern_phase, pattern_cycles,
            group_start: curve_source_length, group_station: curve_length, group_phase: actual_phase, group_cycles: actual_cycles,
        });
        curve_length += length / station_to_source;
        curve_source_length += length;
        pattern_length += length * pattern_to_source.recip();
        if curve.is_none_or(|curve| curve.last) {
            let (phase, cycles) = advance_dash_phase(actual_phase, curve_length, period, cycle_end);
            actual_phase = phase;
            actual_cycles += cycles;
            let (phase, cycles) = advance_dash_phase(pattern_phase, pattern_length, raw_period, pattern_end);
            pattern_phase = phase;
            pattern_cycles += cycles;
            pattern_length = 0.0;
            source_phase = advance_dash_phase(source_phase, source_length.map_or(curve_length, |_| distance), period, cycle_end).0;
            curve_length = 0.0;
            curve_source_length = 0.0;
        }
        at = to;
    }
    Ok(edges)
}

#[derive(Clone, Copy)]
struct DotBoundary {
    cycle: f64,
    phase: f64,
    period: f64,
}

#[derive(Clone, Copy)]
struct DashSpan {
    from: f64,
    to: f64,
    cut_distances: [Option<f64>; 2],
    starts_figure: bool,
    joins_seam: bool,
    terminal_boundary: bool,
    cuts_before_tail: bool,
    dot_boundary: Option<DotBoundary>,
}

fn dash_phase(period: f64, offset: f64) -> Res<f64> {
    if !(period > 0.0) {
        return Err(unmodeled());
    }
    // An in-range offset keeps its f64 product. Windows reduces a wrapped offset in f32.
    if (0.0..period).contains(&offset) {
        return Ok(offset);
    }
    let (offset, cycle) = (single(offset), single(period));
    if cycle.is_infinite() {
        return Ok(0.0);
    }
    let magnitude = offset.abs();
    let quotient = (magnitude / cycle).trunc();
    // The native signed conversion yields the minimum integer on overflow.
    let signed_limit = f32::from_bits(0x4f00_0000);
    let quotient = if quotient < signed_limit { quotient } else { -signed_limit };
    let remainder = magnitude - quotient * cycle;
    let wrapped = if offset < 0.0 { cycle - remainder } else { remainder };
    let phase = f64::from(wrapped.clamp(0.0, cycle));
    Ok(if (0.0..period).contains(&phase) { phase } else { 0.0 })
}

const MIN_DASH_PERIOD: f64 = 0.1f32 as f64;

// Project boundaries in the original pattern units before converting to source
// distance. Each line advances the phase, as does the final chord of a source
// curve. Earlier chords use the cumulative distance within that curve.
#[derive(Default)]
struct ScaledDashCursor {
    edge: usize,
    phase: f64,
    cycles: f64,
}

impl ScaledDashCursor {
    fn cut(&mut self, edges: &[DashEdge], prefix: f64, cycle: f64, offset: f64, period: f64) -> (f64, Option<f64>) {
        while let Some(edge) = edges.get(self.edge) {
            if edge.length == 0.0 {
                self.edge = self.edge.saturating_add(1);
                continue;
            }
            let phase = prefix - offset - self.phase;
            let source = (phase + (cycle - self.cycles) * period) * edge.pattern_to_source;
            let distance = source - edge.group_start;
            let end_of_group = edge.curve.is_none_or(|curve| curve.last);
            if end_of_group && (distance - edge.length).abs() < 1e-6 {
                self.edge = self.edge.saturating_add(1);
                self.phase = prefix - offset;
                self.cycles = cycle;
                return (edge.to, None);
            }
            if distance <= edge.length {
                // Stationary cubics can precede the first advancing edge at station zero.
                if edge.from == 0.0 && distance < 0.0 {
                    return (distance / edge.station_to_source, None);
                }
                let distance = distance.max(0.0);
                let at = edge.from + distance / edge.station_to_source;
                return (at, (at < edge.to).then_some(distance));
            }
            if end_of_group {
                let length = (edge.group_start + edge.length) * edge.pattern_to_source.recip();
                let (phase, cycles) = advance_dash_phase(self.phase, length, period, period - offset);
                self.phase = phase;
                self.cycles += cycles;
            }
            self.edge = self.edge.saturating_add(1);
        }
        (f64::INFINITY, None)
    }
}

fn dash_spans(lengths: &[f64], raw_phase: f64, raw_period: f64, scale: f64, edges: &[DashEdge], closed: bool) -> Res<Vec<DashSpan>> {
    let phase = raw_phase * scale;
    let period = raw_period.max(MIN_DASH_PERIOD);
    let length = edges.last().map_or(0.0, |edge| edge.to);
    let has_stationary_tail = edges.last().is_some_and(|edge| edge.length == 0.0);
    let last_station_scale = edges.iter().rfind(|edge| edge.length > 0.0).map_or(1.0, |edge| edge.station_to_source);
    let join_margin = edges.iter().map(|edge| 1e-6 / edge.station_to_source).fold(1e-6, f64::max);
    let local_line_cuts = scale > 1.0 || edges.iter().any(|edge| edge.station_to_source.to_bits() != 1.0f64.to_bits());
    let clamped = edges.iter().any(|edge| edge.pattern_to_source > 1.0);
    let mut scaled_cursor = clamped.then(ScaledDashCursor::default);
    let mut from = -phase;
    let mut from_distance = None;
    let mut adjustment = 0.0;
    let mut phase_reset_line = None;
    let mut spans: Vec<DashSpan> = Vec::new();
    let mut cycle = 0.0;
    let mut raw_prefix = 0.0;
    for (index, dash) in lengths.iter().cycle().take(65_536).enumerate() {
        let wraps = index > 0 && index.is_multiple_of(lengths.len());
        if wraps {
            cycle += 1.0;
            raw_prefix = 0.0;
        }
        raw_prefix += dash;
        let prefix = (raw_prefix * scale).min(period);
        let offset = if cycle > 0.0 { cycle * period } else { 0.0 };
        let nominal = (prefix - phase) + offset + adjustment;
        let (to, to_distance) = if let Some(cursor) = &mut scaled_cursor {
            cursor.cut(edges, raw_prefix, cycle, raw_phase, raw_period)
        } else {
            let to = dash_join_near(edges, nominal, join_margin).map_or(nominal, |join| {
                // Consuming a boundary at the vertex resets the phase for subsequent intervals.
                adjustment += join - nominal;
                // A closed contour also resets when a gap ends exactly at the join.
                if index.is_multiple_of(2) || (closed && join.to_bits() == nominal.to_bits()) {
                    let next = edges.partition_point(|edge| edge.to <= join);
                    phase_reset_line = edges.get(next).filter(|edge| {
                        edge.curve.is_none() && edge.from.to_bits() == join.to_bits()
                    });
                }
                join
            });
            // An unsnapped line cut uses the pattern's original units locally before conversion.
            // Constructing the distance from scaled absolute stations can change the final bit.
            let to_distance = if local_line_cuts && to.to_bits() == nominal.to_bits() && adjustment == 0.0 {
                let edge = edges.get(edges.partition_point(|edge| edge.to <= to));
                let line_cut = edge.filter(|edge| edge.curve.is_none() && edge.from < to);
                line_cut.filter(|edge| scale > 1.0 || edge.station_to_source.to_bits() != 1.0f64.to_bits()).map(|edge| {
                    if edge.station_to_source.to_bits() == 1.0f64.to_bits() {
                        let start = edge.from * scale.recip();
                        let cycles = ((start + raw_phase) / raw_period).floor();
                        let phase = (start - cycles * raw_period) + raw_phase;
                        (((raw_prefix - phase) + (cycle - cycles) * raw_period) * scale - edge.from_error).max(0.0)
                    } else {
                        let phase = raw_prefix - raw_phase - edge.pattern_phase;
                        let cycles = (cycle - edge.pattern_cycles) * raw_period;
                        ((phase + cycles) * edge.pattern_to_source).max(0.0)
                    }
                })
            } else {
                None
            };
            let to_distance = to_distance.or_else(|| {
                // A reset at the join starts the next straight chord at its vertex.
                // Subsequent chords retain their accumulated stations.
                let edge = phase_reset_line?;
                (edge.from < to && to < edge.to).then(|| (to - edge.from) * edge.station_to_source)
            });
            (to, to_distance)
        };
        // A cut slightly before or after the closing station consumes the endpoint.
        // An exact cut follows the usual closed-contour handling.
        let near_closed_seam = closed && to.partial_cmp(&length) != Some(Ordering::Equal);
        let terminal_delta = (to - length) * last_station_scale;
        if (!closed || near_closed_seam) && length > 0.0
            && (terminal_delta.abs() < 1e-6 || (terminal_delta < 0.0 && to_distance.is_none()
                && edges.last().is_some_and(|edge| {
                    if edge.curve.is_some() || edge.length == 0.0 {
                        return false;
                    }
                    // A cut before a straight tail can reach its endpoint in the local metric.
                    let authored_length = (edge.to - edge.from) * last_station_scale;
                    let local_shortfall = edge.length - (terminal_delta + authored_length);
                    (0.0..1e-6).contains(&local_shortfall)
                })))
        {
            if index % 2 == 0 {
                spans.push(DashSpan { from: from.max(0.0).min(length), to: length, cut_distances: [from_distance, None],
                    starts_figure: from < 0.0 || index == 0, joins_seam: false, terminal_boundary: true,
                    cuts_before_tail: has_stationary_tail && from < length, dot_boundary: None });
            } else if !closed && !has_stationary_tail && spans.last().is_none_or(|s| s.to < length) {
                // A gap ending before a returning cubic does not create a terminal dot.
                spans.push(DashSpan { from: length, to: length, cut_distances: [None; 2], starts_figure: false,
                    joins_seam: false, terminal_boundary: true, cuts_before_tail: false, dot_boundary: None });
            }
            return Ok(spans);
        }
        if from > length || from >= length && (closed || spans.last().is_some_and(|s| s.to >= length)) {
            return Ok(spans);
        }
        if index % 2 == 0 && to >= 0.0 {
            let dot_boundary = (scaled_cursor.is_none() && wraps && *dash == 0.0).then_some(DotBoundary { cycle, phase, period });
            spans.push(DashSpan {
                from: from.max(0.0),
                to: to.min(length),
                cut_distances: [from_distance, to_distance],
                starts_figure: from < 0.0 || index == 0,
                joins_seam: closed && to > length,
                terminal_boundary: false,
                cuts_before_tail: false,
                dot_boundary,
            });
        }
        from = to;
        from_distance = to_distance;
    }
    Err(unmodeled())
}

fn cap_pair(pen: &Pen, p: V, t: V, [start, finish]: [Cap; 2]) -> Fig {
    let rad = pen.rad(t);
    let offset = pen.off(rad);
    let along = pen.vec(rad);
    let (r, l) = (add(p, offset), sub(p, offset));
    let mut segs = start.segments(p, r, l, scale(along, -1.0));
    segs.extend(finish.segments(p, l, r, along));
    Fig { start: sink_point(r), segs: segs.iter().map(DSeg::sink).collect(), closed: false }
}

fn widen_rectangle_point(pen: &Pen, p: V, join: Join, zero_pattern: bool) -> Res<Fig> {
    // The four sides have zero length but retain their device-axis directions.
    let tangents = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    widen_rectangle_sides(pen, [p; 4], tangents, join, zero_pattern)
}

fn widen_line_rectangle(pen: &Pen, fig: &Fig, m: &M, join: Join) -> Res<Fig> {
    let [Seg::L(a), Seg::L(b), Seg::L(c)] = fig.segs.as_slice() else { return Err(Fail::Bad); };
    let [p, q, r, s] = [fig.start, *a, *b, *c].map(|point| line_transform(m, point));
    // The all-zero dash walk retains the perpendicular before the orientation correction.
    let tangents = [(p, q, 0), (q, r, 1), (r, s, 2), (s, p, 3)].map(|(from, to, side)| {
        let tangent = sub(to, from);
        if tangent == (0.0, 0.0) { rectangle_perpendicular(m, side) } else { tangent }
    });
    widen_rectangle_sides(pen, [p, q, r, s], tangents, join, true)
}

fn widen_rectangle_sides(pen: &Pen, points: [V; 4], tangents: [V; 4], join: Join, emit_sides: bool) -> Res<Fig> {
    let [p, q, r, s] = points;
    let [first, second, third, fourth] = tangents;
    let rad = pen.rad(first);
    let off = pen.off(rad);
    let (left, right) = (DSeg::L(sub(p, off)), DSeg::L(add(p, off)));
    let mut rails = Rails { l: vec![left], r: vec![right], rad, at: p };
    for (point, tangent, next) in [(q, first, second), (r, second, third), (s, third, fourth), (p, fourth, first)] {
        if emit_sides {
            rails.to(pen, point, rails.rad);
        }
        rails.corner(pen, tangent, next, join)?;
    }
    rails.polygon(Some(vec![left]), &[right])
}

fn dash_join_near(edges: &[DashEdge], at: f64, margin: f64) -> Option<f64> {
    let pos = edges.partition_point(|edge| edge.to <= at - margin);
    let length = edges.last()?.to;
    edges.iter().skip(pos)
        .take_while(|edge| edge.to < at + margin && edge.to < length)
        .find(|edge| edge.length > 0.0 && edge.curve.is_none_or(|curve| curve.last)
            && (edge.to - at).abs() * edge.station_to_source < 1e-6)
        .map(|edge| edge.to)
}

fn dash_polygon(pen: &Pen, edges: &[DashEdge], span: DashSpan, join: Join, caps: [Cap; 2], closed: bool) -> Res<Fig> {
    let last = edges.last().ok_or_else(unmodeled)?;
    let mut first_index = edges.partition_point(|edge| edge.to <= span.from).min(edges.len().saturating_sub(1));
    if span.starts_figure && span.from == 0.0 {
        first_index = 0;
    } else if span.terminal_boundary && span.from.partial_cmp(&last.to) == Some(Ordering::Equal) {
        // A terminal dot at a pattern boundary uses the advancing edge's cap.
        if let Some(i) = edges.iter().rposition(|edge| edge.length > 0.0) {
            first_index = i;
        }
    }
    let first = edges.get(first_index).ok_or_else(unmodeled)?;
    let dot = span.dot_boundary.zip(first.curve).filter(|_| span.from > first.from && span.from < first.to);
    let dot = dot.map(|(dot, curve)| (first.dot_distances(dot), curve));
    let start = dot.map_or_else(|| first.point(span.from, span.cut_distances[0]),
        |([from, _], _)| first.point_at_distance(from));
    let mut rails = Rails { l: Vec::new(), r: Vec::new(), rad: (0.0, 0.0), at: start };
    let mut tangent = first.entry();
    let direction = if first.length == 0.0 {
        first.entry()
    } else if span.from == 0.0 && span.to == 0.0 && first.curve.is_none()
        && first.station_to_source.to_bits() != 1.0f64.to_bits()
    {
        // A dot at the figure start keeps the original line tangent for its caps.
        first.tangent
    } else {
        dot.map_or_else(|| first.tangent_at(span.from, span.cut_distances[0]), |([from, _], curve)| first.tangent_at_distance(curve, from))
    };
    let (mut previous, mut incoming) = (start, direction);
    rails.to(pen, start, pen.rad(direction));
    let first_right = rails.r.first().ok_or_else(unmodeled)?.end();
    let first_left = rails.l.first().ok_or_else(unmodeled)?.end();
    let cap = caps[0].segments(start, first_right, first_left, scale(pen.vec(pen.rad(direction)), -1.0));
    let covers_stationary_seam = closed && last.to == 0.0 && span.joins_seam;
    let last_index = edges.len().saturating_sub(1);
    let mut last_edge = edges.partition_point(|edge| edge.to < span.to).min(last_index);
    if covers_stationary_seam {
        last_edge = last_index;
    } else if span.starts_figure && span.from == 0.0 && span.to == 0.0 && first.length == 0.0 {
        last_edge = edges.partition_point(|edge| edge.to == 0.0).min(last_index);
    } else if span.to.partial_cmp(&last.to) == Some(Ordering::Equal) && span.from < span.to && !span.terminal_boundary {
        // A collapsed closing side contributes its join across the dash seam.
        let closing_sides = edges.iter().skip(last_edge.saturating_add(1)).take_while(|edge| {
            edge.length == 0.0 && edge.to.partial_cmp(&span.to) == Some(Ordering::Equal)
                && (edge.curve.is_some() || span.joins_seam)
        });
        last_edge = last_edge.saturating_add(closing_sides.count());
    }
    if span.from < last.to || covers_stationary_seam {
        for (i, edge) in edges.iter().enumerate().skip(first_index).take(last_edge.saturating_sub(first_index).saturating_add(1)) {
            if i != first_index && edge.curve.is_none_or(|curve| curve.first) {
                let join = if edge.skipped && join != Join::Round { Join::Miter(1.0) } else { join };
                rails.corner(pen, tangent, edge.entry(), join)?;
                incoming = edge.entry();
            }
            tangent = edge.exit();
            let direction = dot.map_or_else(|| edge.tangent_at(span.to, span.cut_distances[1]), |([_, to], curve)| edge.tangent_at_distance(curve, to));
            let point = dot.map_or_else(|| edge.point(span.to, span.cut_distances[1]),
                |([_, to], _)| edge.point_at_distance(to));
            if let Some(curve) = edge.curve {
                if curve.first {
                    // Begin the cubic with the pen direction retained by the join or dash cap.
                    incoming = pen.vec(rails.rad);
                }
                incoming = rails.curve_point(pen, point, direction, curve.last || i == last_edge, [previous, incoming])?;
            } else {
                if edge.length > 0.0 {
                    rails.to(pen, point, rails.rad);
                }
                incoming = edge.tangent;
            }
            previous = point;
        }
        if (span.to < last.to || closed && !span.joins_seam || span.cuts_before_tail)
            && span.to > span.from && edges.get(last_edge).is_some_and(|e| e.curve.is_none() && e.to.to_bits() == span.to.to_bits())
        {
            rails.to(pen, rails.at, rails.rad);
        }
    }
    if span.joins_seam {
        let head = edges.first().ok_or_else(unmodeled)?;
        let join = if head.skipped && join != Join::Round { Join::Miter(1.0) } else { join };
        rails.corner(pen, tangent, head.entry(), join)?;
    }
    let finish = caps[1].segments(rails.at, end(&rails.l)?, end(&rails.r)?, pen.vec(rails.rad));
    rails.polygon(Some(cap), &finish)
}

#[derive(Default)]
pub(super) struct DashedOutline {
    pub(super) figures: Vec<Fig>,
    pub(super) used_collapsed_side: bool,
}

pub(super) fn widen_dashed(figs: &[Fig], contour: DashContour, m: &M, w: f32, tol: f32, stroke: Stroke, dash: DashPattern<'_>) -> Res<DashedOutline> {
    // The point's corner walk uses the minimum tolerance for NaN.
    let tol = if contour == DashContour::PointRectangle && tol.is_nan() {
        MIN_FLATTENING_TOLERANCE
    } else {
        tol
    };
    let tol = flattening_tolerance(tol);
    let Some(pen) = make_pen(m, w, tol)? else { return Ok(DashedOutline::default()); };
    let join = if contour == DashContour::Round { Join::Round } else { stroke.join };
    let w = w.abs();
    let mut lengths: Vec<_> = dash.lengths.iter().map(|&x| f64::from(x.abs()) * f64::from(w)).collect();
    if lengths.len() % 2 == 1 {
        lengths.extend_from_within(..);
    }
    let period: f64 = lengths.iter().sum();
    let zero_pattern = period == 0.0;
    let phase = if contour.is_collapsed_rectangle() && zero_pattern {
        0.0
    } else {
        dash_phase(period, f64::from(dash.offset) * f64::from(w))?
    };
    if contour == DashContour::LineRectangle && zero_pattern {
        let figures = figs.iter().map(|fig| widen_line_rectangle(&pen, fig, m, join)).collect::<Res<Vec<_>>>()?;
        hit(clause::D2D_WIDEN);
        hit(clause::D2D_WIDEN_DASH);
        return Ok(DashedOutline { used_collapsed_side: !figures.is_empty(), figures });
    }
    if contour == DashContour::PointRectangle {
        let mut start = 0.0;
        let in_dash = phase == 0.0 || lengths.iter().enumerate().any(|(i, length)| {
            let end = start + length;
            let active = i % 2 == 0 && start < phase && phase <= end;
            start = end;
            active
        });
        hit(clause::D2D_WIDEN);
        hit(clause::D2D_WIDEN_DASH);
        if !in_dash {
            return Ok(DashedOutline::default());
        }
        let figures = figs.iter()
            .map(|fig| widen_rectangle_point(&pen, line_transform(m, fig.start), join, zero_pattern))
            .collect::<Res<Vec<_>>>()?;
        return Ok(DashedOutline { used_collapsed_side: !figures.is_empty(), figures });
    }
    let scale = (MIN_DASH_PERIOD / period).max(1.0);
    let mut out = Vec::new();
    let mut used_collapsed_side = false;
    for fig in figs {
        let edges = dash_edges(fig, contour, m, tol, phase, period, scale)?;
        let (Some(first), Some(last)) = (edges.first(), edges.last()) else {
            if !fig.segs.is_empty()
                && dash_spans(&lengths, phase, period, scale, &[], false)?.first().is_some_and(|s| s.starts_figure)
            {
                let caps = if fig.closed { [Cap::Round; 2] } else { stroke.caps };
                let tangent = (f64::from(m[0]), f64::from(m[1]));
                out.push(cap_pair(&pen, line_transform(m, fig.start), tangent, caps));
            }
            continue;
        };
        // Test the phase at station zero before closing a loop with no advancing chord.
        let stationary_loop = fig.closed && last.to == 0.0;
        let mut spans = dash_spans(&lengths, phase, period, scale, &edges, fig.closed && !stationary_loop)?;
        if stationary_loop {
            // A gap ending here does not start a new dash on the closed loop.
            spans.retain(|span| span.starts_figure);
            if let Some(span) = spans.first_mut() {
                span.joins_seam = true;
            }
        }
        let at_start = spans.first().is_some_and(|s| s.starts_figure);
        if contour == DashContour::LineRectangle {
            used_collapsed_side |= edges.iter().filter(|edge| edge.length == 0.0).any(|edge| {
                let at = edge.from;
                spans.iter().any(|span| {
                    span.from < at && at < span.to
                        || at == 0.0 && span.starts_figure
                        || (at == 0.0 || at.partial_cmp(&last.to) == Some(Ordering::Equal)) && span.joins_seam
                })
            });
        }
        for &span in &spans {
            let start = if span.starts_figure { Cap::Flat } else { dash.cap };
            let finish = if span.joins_seam && at_start { Cap::Flat }
                else if !fig.closed && span.to.to_bits() == last.to.to_bits() && !span.cuts_before_tail { stroke.caps[1] } else { dash.cap };
            out.push(dash_polygon(&pen, &edges, span, join, [start, finish], fig.closed)?);
        }
        let [start, finish] = if fig.closed {
            [if spans.last().is_some_and(|s| s.joins_seam) { Cap::Flat } else { dash.cap }, Cap::Flat]
        } else {
            [stroke.caps[0], dash.cap]
        };
        if at_start && start != Cap::Flat {
            out.push(cap_pair(&pen, first.start, first.entry(), [start, finish]));
        }
    }
    hit(clause::D2D_WIDEN);
    hit(clause::D2D_WIDEN_DASH);
    Ok(DashedOutline { figures: out, used_collapsed_side })
}
