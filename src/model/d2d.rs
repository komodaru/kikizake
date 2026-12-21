//! Direct2D: an executable specification of d2d1.dll's matrix helpers, stroke styles, the
//! simple and path geometries (bounds, FillContainsPoint, ComputeArea, ComputeLength,
//! CompareWithGeometry, the counts, the geometry sink's states) and of drawing solid rectangles
//! and polygons into a 32bppPBGRA WIC bitmap render target.
//!
//! Sources (Microsoft Learn): "D2D1MakeRotateMatrix", "D2D1MakeSkewMatrix",
//! "D2D1InvertMatrix", "D2D1IsMatrixInvertible", "D2D1_STROKE_STYLE_PROPERTIES",
//! "ID2D1Factory::CreateStrokeStyle", "ID2D1StrokeStyle::GetDashes", "ID2D1Geometry::GetBounds",
//! "ID2D1Geometry::FillContainsPoint", "ID2D1Geometry::ComputeArea",
//! "ID2D1Geometry::ComputeLength", "ID2D1Geometry::CompareWithGeometry",
//! "D2D1_GEOMETRY_RELATION", "ID2D1PathGeometry::Open", "ID2D1PathGeometry::GetFigureCount",
//! "ID2D1SimplifiedGeometrySink::Close", "D2D1_FILL_MODE", "ID2D1RenderTarget::Clear",
//! "ID2D1RenderTarget::FillRectangle", "D2D1_ANTIALIAS_MODE", "Supported Pixel Formats and Alpha
//! Modes". Each clause the model applies is in spec/d2d.txt, measured ones with their golden.

use crate::spec::open;
use crate::spec::clause;
use super::{Fail, Res};
use crate::case::{num, Op};
use crate::spec::hit;

pub const E_INVALIDARG: u32 = 0x8007_0057;
pub const D2DERR_WRONG_STATE: u32 = 0x8899_0001;
const WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT: u32 = 0x8898_2f80;
pub const E_NOINTERFACE: u32 = 0x8000_4002;

/// a float token: a decimal, or 0x<bits> (as the executor reads it)
pub fn fl(t: &str) -> Option<f32> {
    if let Some(h) = t.strip_prefix("0x") {
        return u32::from_str_radix(h, 16).ok().map(f32::from_bits);
    }
    t.parse::<f64>().ok().map(single)
}

/// Round a double-precision intermediate at a boundary where Direct2D stores it as f32.
pub(super) fn single(value: f64) -> f32 {
    value as f32
}

pub fn hex(v: f32) -> String {
    format!("{:08x}", v.to_bits())
}

/// a 3x2 matrix: m11 m12 m21 m22 dx dy
pub type M = [f32; 6];
pub const IDENTITY: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// a point through m (row vector times matrix, as D2D1_MATRIX_3X2_F::TransformPoint)
pub fn apply(m: &M, x: f32, y: f32) -> (f32, f32) {
    (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5])
}

/// a then b
pub fn mul(a: &M, b: &M) -> M {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

/// D2D1InvertMatrix and D2D1IsMatrixInvertible: (invertible, the matrix after). MEASURED (golden
/// d2d-32/-64, all 55 matrices bit for bit): the reciprocal of the f32 determinant, invertible
/// when it is finite (so a subnormal determinant is not, an infinite one is), each element
/// times it.
pub fn invert(m: &M) -> (bool, M) {
    if let Some(inverse) = inverse_matrix(m) {
        hit(clause::D2D_INV);
        (true, inverse)
    } else {
        hit(clause::D2D_INV_SINGULAR);
        (false, *m)
    }
}

fn inverse_matrix(m: &M) -> Option<M> {
    let [a, b, c, d, x, y] = *m;
    let i = 1.0 / (a * d - b * c);
    i.is_finite().then(|| [d * i, -b * i, -c * i, a * i, (c * y - d * x) * i, (b * x - a * y) * i])
}

/// the x86 "indefinite" NaN an invalid operation gives
pub const INDEFINITE: u32 = 0xffc0_0000;

/// a f32 function computed in f64 of the f32 argument and rounded (D2D1SinCos, D2D1Tan:
/// MEASURED bit for bit on 43 angles): a NaN argument comes back, an infinite one gives the
/// indefinite NaN
pub fn via_f64(a: f32, f: fn(f64) -> f64) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a.is_infinite() {
        return f32::from_bits(INDEFINITE);
    }
    single(f(f64::from(a)))
}

/// pi / 180 as f32
const DEG: f32 = std::f32::consts::PI / 180.0;

/// D2D1MakeRotateMatrix. MEASURED (golden d2d-32/-64, 60 angles bit for bit): the angle reduced
/// to 0 <= r < 360 in f32 (fmod, plus 360 when negative); a multiple of 90 degrees gives the
/// exact sine and cosine; else sin and cos (in f64, rounded) of r * (pi / 180 as f32);
/// dx = cx (1 - cos) - cy (-sin), dy = cy (1 - cos) - cx sin, in f32. A NaN or infinite angle
/// makes every element that NaN (the indefinite one for an infinity), m21 with its sign flipped.
pub fn rotate(angle: f32, cx: f32, cy: f32) -> M {
    if !angle.is_finite() {
        hit(clause::D2D_ROT_NAN);
        let n = if angle.is_nan() { angle.to_bits() } else { INDEFINITE };
        let v = f32::from_bits(n);
        return [v, v, f32::from_bits(n ^ 0x8000_0000), v, v, v];
    }
    let mut r = angle % 360.0;
    if r < 0.0 {
        r += 360.0;
    }
    let (s, c) = if r % 90.0 == 0.0 {
        hit(clause::D2D_ROT_RIGHT);
        [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][(r / 90.0) as usize]
    } else {
        hit(clause::D2D_ROT);
        let t = f64::from(r * DEG);
        (single(t.sin()), single(t.cos()))
    };
    let (m11, m12, m21, m22) = (c, s, -s, c);
    [m11, m12, m21, m22, cx * (1.0 - m11) - cy * m21, cy * (1.0 - m22) - cx * m12]
}

/// D2D1MakeSkewMatrix. MEASURED (golden d2d-32/-64, 38 skews bit for bit): m12 tan(angleY), m21
/// tan(angleX) (f64 tan of the angle times pi / 180 as f32, rounded), the diagonal 1,
/// dx = cx - (cx + cy m21), dy = cy - (cx m12 + cy) in f32
pub fn skew(ax: f32, ay: f32, cx: f32, cy: f32) -> M {
    hit(clause::D2D_SKEW);
    let tx = via_f64(ax * DEG, f64::tan);
    let ty = via_f64(ay * DEG, f64::tan);
    let (m11, m12, m21, m22) = (1.0f32, ty, tx, 1.0f32);
    // (m11 and m22 are 1: cx m11 is cx)
    [m11, m12, m21, m22, cx - (cx + cy * m21), cy - (cx * m12 + cy)]
}

/// D2D1ConvertColorSpace. MEASURED (golden d2d-32/-64, cs-*): a space other than sRGB (1) or
/// scRGB (2) on either side gives four zeros; the same space gives the color as given; between
/// them the color channels are clamped to 0..1 (NaN to 0) and the alpha kept; 0 and 1 map to
/// themselves, the curve between is open (near the IEC 61966-2-1 formulas, off by up to 3 ulps)
pub fn convert_space(from: i64, to: i64, c: &[f32]) -> Res<Vec<f32>> {
    if !(1..=2).contains(&from) || !(1..=2).contains(&to) {
        hit(clause::D2D_CS_OTHER);
        return Ok(vec![0.0; 4]);
    }
    if from == to {
        hit(clause::D2D_CS_SAME);
        return Ok(c.to_vec());
    }
    let mut o = c.to_vec();
    for v in o.iter_mut().take(3) {
        if v.is_nan() || *v <= 0.0 {
            *v = 0.0;
        } else if *v >= 1.0 {
            *v = 1.0;
        } else {
            hit(clause::D2D_CS_CURVE);
            *v = if from == 1 { srgb_to_linear(*v) } else { linear_to_srgb(*v) };
        }
    }
    hit(clause::D2D_CS_CLAMP);
    Ok(o)
}

/// MEASURED (D2D.CS.CURVE, csd-1-2, csr-1-2): sRGB to scRGB in f32 as v / 12.92 up to 0.04045,
/// above it pow((v + 0.055) / 1.055, 2.4) with the quotient in f32 and the power correctly
/// rounded
pub fn srgb_to_linear(v: f32) -> f32 {
    if v > 0.04045 {
        single(f64::from((v + 0.055) / 1.055).powf(f64::from(2.4f32)))
    } else {
        v / 12.92
    }
}

/// MEASURED (D2D.CS.CURVE, csd-2-1, csr-2-1): scRGB to sRGB in f32 as v 12.92 below 0.0031308,
/// else 1.055 pow(v, 1 / 2.4) - 0.055, 1 / 2.4 an f32 and the power correctly rounded
pub fn linear_to_srgb(v: f32) -> f32 {
    if v < 0.0031308 {
        v * 12.92
    } else {
        1.055 * single(f64::from(v).powf(f64::from(1.0f32 / 2.4))) - 0.055
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub pts: Vec<(f32, f32)>,
    pub closed: bool,
    pub hollow: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Geom {
    Rect([f32; 4]),
    Ell([f32; 4]),
    RRect([f32; 6]),
    Path { wind: bool, figs: Vec<Figure> },
    BezierPath { wind: bool, figs: Vec<PathFigure> },
    Xf(Box<Geom>, M),
}

impl Geom {
    pub(crate) fn path_hollow(&self, index: usize) -> bool {
        match self {
            Geom::Path { figs, .. } => figs.get(index).is_some_and(|f| f.hollow),
            Geom::BezierPath { figs, .. } => figs.get(index).is_some_and(|f| f.hollow),
            Geom::Xf(g, _) => g.path_hollow(index),
            Geom::Rect(_) | Geom::Ell(_) | Geom::RRect(_) => false,
        }
    }

    pub(super) fn is_ellipse(&self) -> bool {
        match self {
            Geom::Ell(_) => true,
            Geom::Xf(g, _) => g.is_ellipse(),
            Geom::Rect(_) | Geom::RRect(_) | Geom::Path { .. } | Geom::BezierPath { .. } => false,
        }
    }

    pub(super) fn is_bezier_path(&self) -> bool {
        match self {
            Geom::BezierPath { .. } => true,
            Geom::Xf(g, _) => g.is_bezier_path(),
            Geom::Rect(_) | Geom::Ell(_) | Geom::RRect(_) | Geom::Path { .. } => false,
        }
    }

    pub(crate) fn filled(&self) -> std::borrow::Cow<'_, Geom> {
        use std::borrow::Cow;
        match self {
            Geom::Path { wind, figs } if figs.iter().any(|f| f.hollow) =>
                Cow::Owned(Geom::Path { wind: *wind, figs: figs.iter().filter(|f| !f.hollow).cloned().collect() }),
            Geom::BezierPath { wind, figs } if figs.iter().any(|f| f.hollow) =>
                Cow::Owned(Geom::BezierPath { wind: *wind, figs: figs.iter().filter(|f| !f.hollow).cloned().collect() }),
            Geom::Xf(g, m) => match g.filled() {
                Cow::Borrowed(_) => Cow::Borrowed(self),
                Cow::Owned(g) => Cow::Owned(Geom::Xf(Box::new(g), *m)),
            },
            Geom::Path { .. } | Geom::BezierPath { .. } | Geom::Rect(_) | Geom::Ell(_) | Geom::RRect(_) => Cow::Borrowed(self),
        }
    }

    pub(super) fn nan_corner_radius(&self) -> bool {
        match self {
            Geom::RRect([.., rx, ry]) => rx.is_nan() || ry.is_nan(),
            Geom::Xf(g, _) => g.nan_corner_radius(),
            Geom::Rect(_) | Geom::Ell(_) | Geom::Path { .. } | Geom::BezierPath { .. } => false,
        }
    }

    fn is_axis_aligned_rectangle(&self) -> bool {
        match self {
            Geom::Rect(_) => true,
            Geom::Xf(inner, [a, b, c, d, _, _]) => {
                ((*b == 0.0 && *c == 0.0) || (*a == 0.0 && *d == 0.0)) && inner.is_axis_aligned_rectangle()
            }
            Geom::Path { figs, .. } => {
                let [Figure { pts, closed: true, hollow: false }] = figs.as_slice() else { return false };
                let &[(ax, ay), (bx, by), (cx, cy), (dx, dy)] = pts.as_slice() else { return false };
                let same = |a: f32, b| a.partial_cmp(&b) == Some(std::cmp::Ordering::Equal);
                !same(ax, cx) && !same(ay, cy) && (
                    (same(ay, by) && same(bx, cx) && same(cy, dy) && same(dx, ax))
                    || (same(ax, bx) && same(by, cy) && same(cx, dx) && same(dy, ay))
                )
            }
            Geom::Ell(_) | Geom::RRect(_) | Geom::BezierPath { .. } => false,
        }
    }

    /// Device bounds of a geometry classified as an axis-aligned rectangle.
    fn rectangle_device_bounds(&self, world: &M) -> Option<[f32; 4]> {
        let point = |(x, y)| [x, y, x, y];
        let union = |[l, t, r, b]: [f32; 4], [x, y, u, v]: [f32; 4]| [lo(l, x), lo(t, y), hi(r, u), hi(b, v)];
        match self {
            Geom::Rect([l, t, r, b]) => Some(union(point(apply(world, *l, *t)), point(apply(world, *r, *b)))),
            Geom::Path { figs, .. } => figs.first().and_then(|fig| {
                fig.pts.iter().map(|&(x, y)| point(apply(world, x, y))).reduce(union)
            }),
            Geom::Xf(inner, matrix) => inner.rectangle_device_bounds(&mul(matrix, world)),
            Geom::Ell(_) | Geom::RRect(_) | Geom::BezierPath { .. } => None,
        }
    }

    fn rejects_nonfinite_fill(&self) -> bool {
        match self {
            Geom::Rect(coords) | Geom::Ell(coords) => coords.iter().any(|v| !v.is_finite()),
            Geom::RRect([l, t, r, b, rx, ry]) => {
                if rx.is_infinite() || ry.is_infinite() {
                    hit(clause::D2D_FILL_GEOMETRY_NONFINITE);
                }
                [l, t, r, b].into_iter().any(|v| !v.is_finite()) || rx.is_nan() || ry.is_nan()
            }
            Geom::Path { figs, .. } => figs.iter().filter(|f| !f.hollow).flat_map(|f| &f.pts).any(|(x, y)| !x.is_finite() || !y.is_finite()),
            Geom::BezierPath { figs, .. } => figs.iter().filter(|f| !f.hollow)
                .flat_map(|f| fig_points(&f.curve)).any(|(x, y)| !x.is_finite() || !y.is_finite()),
            Geom::Xf(g, m) => m.iter().any(|v| !v.is_finite()) || g.rejects_nonfinite_fill(),
        }
    }

    fn rejects_layer_curve(&self) -> bool {
        // Shape construction can overflow the ellipse box before any transform.
        // An infinite rounded corner radius still clamps to half the box.
        match self {
            Geom::Ell([cx, cy, rx, ry]) => {
                let (rx, ry) = (rx.abs(), ry.abs());
                [cx - rx, cx + rx, cy - ry, cy + ry].into_iter().any(|v| !v.is_finite())
            }
            Geom::RRect([_, _, _, _, rx, ry]) => rx.is_nan() || ry.is_nan(),
            Geom::Xf(g, _) => g.rejects_layer_curve(),
            Geom::Rect(_) | Geom::Path { .. } | Geom::BezierPath { .. } => false,
        }
    }

    /// the geometry as a set of figures and a transform, when it is made of straight lines
    fn lines(&self) -> Option<(bool, Vec<Figure>, M)> {
        match self {
            Geom::Rect(r) => Some((false, vec![rect_figure(r)], IDENTITY)),
            Geom::Path { wind, figs } => Some((*wind, figs.clone(), IDENTITY)),
            Geom::Xf(g, m) => g.lines().map(|(w, f, m0)| (w, f, mul(&m0, m))),
            _ => None,
        }
    }
}

/// a rectangle as the closed figure of its corners, clockwise from the top left
fn rect_figure(&[l, t, r, b]: &[f32; 4]) -> Figure {
    Figure { pts: vec![(l, t), (r, t), (r, b), (l, b)], closed: true, hollow: false }
}

pub type P = (f32, f32);

/// a segment as a sink is given it: a line to a point, or a cubic Bezier through two control
/// points to a point
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    L(P),
    C(P, P, P),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fig {
    pub start: P,
    pub segs: Vec<Seg>,
    pub closed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PathFigure {
    pub curve: Fig,
    pub hollow: bool,
}

impl Fig {
    pub(super) fn has_nonfinite_cubic(&self) -> bool {
        let nonfinite = |(x, y): P| !x.is_finite() || !y.is_finite();
        let mut prev = self.start;
        for seg in &self.segs {
            match *seg {
                Seg::L(end) => prev = end,
                Seg::C(a, b, end) => {
                    if [prev, a, b, end].into_iter().any(nonfinite) {
                        return true;
                    }
                    prev = end;
                }
            }
        }
        false
    }

    fn has_invalid_cubic_bounds(&self) -> bool {
        let invalid = |start: f32, a: f32, b: f32, end: f32| {
            if !a.is_finite() || !b.is_finite() {
                return true;
            }
            let incoming = a - start;
            let outgoing = end - b;
            if (!start.is_finite() || !end.is_finite())
                && !((incoming > 0.0 && outgoing > 0.0) || (incoming < 0.0 && outgoing < 0.0))
            {
                return true;
            }
            let Some([incoming, middle, outgoing]) = cubic_extremum_slopes(start, a, b, end) else {
                return false;
            };
            let middle = f64::from(middle);
            let discriminant = middle * middle - f64::from(incoming) * f64::from(outgoing);
            discriminant.is_nan() || discriminant == f64::INFINITY
        };
        let mut start = self.start;
        for seg in &self.segs {
            match *seg {
                Seg::L(end) => start = end,
                Seg::C(a, b, end) => {
                    if invalid(start.0, a.0, b.0, end.0) || invalid(start.1, a.1, b.1, end.1) {
                        return true;
                    }
                    start = end;
                }
            }
        }
        false
    }

    fn transformed(&self, m: &M) -> Self {
        self.transform_segments(m, |(x, y)| apply(m, x, y))
    }

    fn transformed_for_simplify(&self, m: &M) -> Self {
        if *m == IDENTITY {
            self.transform_segments(m, |p| p)
        } else if m[1] == 0.0 && m[2] == 0.0 {
            // The sink transforms BeginFigure separately. With a diagonal
            // matrix, it applies each segment coordinate's own scale and shift.
            self.transform_segments(m, |(x, y)| (x * m[0] + m[4], y * m[3] + m[5]))
        } else {
            self.transformed(m)
        }
    }

    fn transform_segments(&self, m: &M, a: impl Fn(P) -> P) -> Self {
        Self {
            start: apply(m, self.start.0, self.start.1),
            segs: self.segs.iter().map(|s| match *s { Seg::L(p) => Seg::L(a(p)), Seg::C(p, q, r) => Seg::C(a(p), a(q), a(r)) }).collect(),
            closed: self.closed,
        }
    }
}

/// The geometry's fill mode, FORCE_ROUND_LINE_JOIN flag and figures.
pub fn shape(g: &Geom) -> (bool, bool, Vec<Fig>) {
    shape_with(g, Fig::transformed)
}

fn shape_with(g: &Geom, transform: fn(&Fig, &M) -> Fig) -> (bool, bool, Vec<Fig>) {
    match g {
        Geom::Rect([l, t, r, b]) => {
            // (MEASURED, simp-rect: the rectangle put in order, three lines from the top left
            // corner clockwise, the fourth side is the close)
            let (l, r, t, b) = (&lo(*l, *r), &hi(*l, *r), &lo(*t, *b), &hi(*t, *b));
            (false, false, vec![Fig { start: (*l, *t), segs: vec![Seg::L((*r, *t)), Seg::L((*r, *b)), Seg::L((*l, *b))], closed: true }])
        }
        Geom::Path { wind, figs } => (
            *wind,
            false,
            figs.iter().map(|f| Fig { start: f.pts[0], segs: f.pts[1..].iter().map(|&p| Seg::L(p)).collect(), closed: f.closed }).collect(),
        ),
        Geom::BezierPath { wind, figs } => (*wind, false, figs.iter().map(|f| f.curve.clone()).collect()),
        Geom::Ell([cx, cy, rx, ry]) => {
            // (MEASURED, simp-ell-*: from the left end clockwise, four cubics with a line of no
            // length (or an ulp) to the end of each of the first three; a negative radius counts
            // as its size. From the clean-room notes: an ellipse is the rounded rectangle of its
            // f32 box with the radii cut to half the box's sides)
            hit(clause::D2D_ARCS);
            let (rx, ry) = (rx.abs(), ry.abs());
            let (l, r, t, b) = (cx - rx, cx + rx, cy - ry, cy + ry);
            let half = |lo: f32, hi: f32| if lo > hi { 0.0 } else { (hi - lo) * 0.5 };
            let rx = if rx > half(l, r) { half(l, r) } else { rx };
            let ry = if ry > half(t, b) { half(t, b) } else { ry };
            (false, true, vec![rrect_fig(rrect_points(l, t, r, b, rx, ry))])
        }
        Geom::RRect([l, t, r, b, rx, ry]) => {
            // (MEASURED, simp-rrect-*: the rectangle put in order, each radius taken as its size
            // and cut to half the side; from the top of the left side clockwise, a cubic for
            // every corner and a line along every side, of no length when the radius is half)
            hit(clause::D2D_ARCS);
            let (l, r, t, b) = (lo(*l, *r), hi(*l, *r), lo(*t, *b), hi(*t, *b));
            (false, true, vec![rrect_fig(rrect_points(l, t, r, b, rx.abs(), ry.abs()))])
        }
        Geom::Xf(g, m) => {
            let (wind, round, figs) = shape_with(g, transform);
            let figs = figs.iter().map(|f| transform(f, m)).collect();
            (wind, round, figs)
        }
    }
}

/// MEASURED (D2D.FLATTEN, flat-*): a cubic is flattened by forward differencing in f32 on
/// halved and doubled steps (milcore's CBezierFlattener): the step is halved while the second
/// derivative at either end of it (six times the control points' second differences, largest
/// coordinate) exceeds six times the tolerance and the step is above 1/1024, after each step
/// halved again while the one at its end does, else doubled while both are within a quarter
/// of that and the step count allows; the points come after `p0`, the last one `p3` itself
/// the float CBezierFlattener works in: f32 for Simplify, f64 in the scanner's workspace
pub trait Flt: Copy + PartialOrd + std::ops::Add<Output = Self> + std::ops::Sub<Output = Self> + std::ops::Mul<Output = Self> {
    const ZERO: Self;
    fn k(v: f32) -> Self;
    fn abs(self) -> Self;
}
impl Flt for f32 {
    const ZERO: Self = 0.0;
    fn k(v: f32) -> Self { v }
    fn abs(self) -> Self { f32::abs(self) }
}
impl Flt for f64 {
    const ZERO: Self = 0.0;
    fn k(v: f32) -> Self { f64::from(v) }
    fn abs(self) -> Self { f64::abs(self) }
}

pub fn flatten(p0: P, p1: P, p2: P, p3: P, tol: f32) -> Vec<P> {
    hit(clause::D2D_FLATTEN);
    let mut out: Vec<P> = flatten_in([[p0.0, p0.1], [p1.0, p1.1], [p2.0, p2.1], [p3.0, p3.1]], tol).into_iter().map(|v| (v[0], v[1])).collect();
    out.push(p3);
    out
}

/// the points CBezierFlattener makes between the ends of a cubic
pub fn flatten_in<T: Flt>(b: [[T; 2]; 4], tol: T) -> Vec<[T; 2]> {
    flatten_t(b, tol).into_iter().map(|(v, _, _)| v).collect()
}

/// flatten_in with each point's parameter on the curve (the sum of the steps taken to it) and
/// the widener's tangent there, 6 E1 - E2 - 2 E3 of the differences (twice the derivative)
pub fn flatten_t<T: Flt>(b: [[T; 2]; 4], tol: T) -> Vec<([T; 2], f64, [T; 2])> {
    let mut points = Vec::new();
    for_each_flattened_point(b, tol, |point, parameter, tangent| {
        points.push((point, parameter, tangent));
    });
    points
}

pub(super) fn for_each_flattened_point<T: Flt>(
    b: [[T; 2]; 4], tol: T, mut emit: impl FnMut([T; 2], f64, [T; 2]),
) {
    type V<T> = [T; 2];
    let sub = |a: V<T>, b: V<T>| [a[0] - b[0], a[1] - b[1]];
    let add = |a: V<T>, b: V<T>| [a[0] + b[0], a[1] + b[1]];
    let sc = |a: V<T>, k: f32| [a[0] * T::k(k), a[1] * T::k(k)];
    let error = |[x, y]: V<T>| [x.abs(), y.abs()];
    // The maximum selects Y on an unordered comparison.
    let norm = |a: V<T>| { let [x, y] = error(a); if x > y { x } else { y } };
    let tol = if tol >= T::ZERO { tol } else { T::ZERO } * T::k(6.0);
    let quarter = tol * T::k(0.25);
    let [b0, b1, b2, b3] = b;
    let mut e0 = b0;
    let mut e1 = sub(b3, b0);
    let mut e2 = sc(add(sub(b1, sc(b2, 2.0)), b3), 6.0);
    let mut e3 = sc(add(sub(b0, sc(b1, 2.0)), b2), 6.0);
    let mut steps: u32 = 1;
    let mut size: f64 = 1.0;
    const MIN: f64 = 1.0 / 1024.0;
    let halve = |e1: &mut V<T>, e2: &mut V<T>, e3: &mut V<T>, steps: &mut u32, size: &mut f64| {
        *e2 = sc(add(*e2, *e3), 0.125);
        *e1 = sc(sub(*e1, *e2), 0.5);
        *e3 = sc(*e3, 0.25);
        *steps *= 2;
        *size *= 0.5;
    };
    // (a NaN compares false: no halving)
    while (norm(e2) > tol || norm(e3) > tol) && size > MIN {
        halve(&mut e1, &mut e2, &mut e3, &mut steps, &mut size);
    }
    let mut t = 0f64;
    while steps > 1 {
        e0 = add(e0, e1);
        let pt = e2;
        e1 = add(e1, pt);
        e2 = sub(add(e2, pt), e3);
        e3 = pt;
        t += size;
        emit(e0, t, sub(sub(sc(e1, 6.0), e2), sc(e3, 2.0)));
        steps -= 1;
        if norm(e2) > tol && size > MIN {
            halve(&mut e1, &mut e2, &mut e3, &mut steps, &mut size);
        } else {
            while steps % 2 == 0 {
                let tmp = sub(sc(e2, 2.0), e3);
                if !error(e3).into_iter().chain(error(tmp)).all(|v| v <= quarter) {
                    break;
                }
                e1 = add(sc(e1, 2.0), e2);
                e3 = sc(e3, 4.0);
                e2 = sc(tmp, 4.0);
                steps /= 2;
                size *= 2.0;
            }
        }
    }
}

/// the figures with every cubic flattened (Simplify's LINES option)
pub fn flat_figs(figs: &[Fig], tol: f32) -> Vec<Fig> {
    figs.iter()
        .map(|f| {
            let mut cur = f.start;
            let mut segs = Vec::new();
            for s in &f.segs {
                match *s {
                    Seg::L(p) => {
                        segs.push(Seg::L(p));
                        cur = p;
                    }
                    Seg::C(a, b, c) => {
                        segs.extend(flatten(cur, a, b, c, tol).into_iter().map(Seg::L));
                        cur = c;
                    }
                }
            }
            Fig { start: f.start, segs, closed: f.closed }
        })
        .collect()
}

/// the geometry as straight-line figures and a transform: curves flattened with `tol`
pub fn flat_lines(g: &Geom, tol: f32) -> (bool, Vec<Figure>, M) {
    if let Some(l) = g.lines() {
        return l;
    }
    let (wind, _, figs) = shape(g);
    let figs = flat_figs(&figs, tol).into_iter().enumerate()
        .map(|(index, f)| line_figure(f, g.path_hollow(index)))
        .collect();
    (wind, figs, IDENTITY)
}

fn line_figure(fig: Fig, hollow: bool) -> Figure {
    let pts = std::iter::once(fig.start).chain(fig.segs.into_iter().map(|s| match s {
        Seg::L(p) | Seg::C(_, _, p) => p,
    })).collect();
    Figure { pts, closed: fig.closed, hollow }
}

/// D2D1_GEOMETRY_SIMPLIFICATION_OPTION, as the executor names it
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Simplification {
    CubicsAndLines,
    Lines,
}

impl Simplification {
    fn parse(t: Option<&str>) -> Res<Simplification> {
        match t {
            Some("cubics") => Ok(Simplification::CubicsAndLines),
            Some("lines") => Ok(Simplification::Lines),
            _ => Err(Fail::Bad),
        }
    }
}

pub fn widen_rect([l, t, r, b]: [f32; 4], w: f32, join: super::d2dwiden::Join) -> Vec<(bool, Fig)> {
    use super::d2dwiden::Join;
    let (l, t, r, b) = (lo(l, r), lo(t, b), hi(l, r), hi(t, b));
    let hw = w.abs() * 0.5;
    let rect = |l: f32, t: f32, r: f32, b: f32| Fig { start: (l, t), segs: vec![Seg::L((r, t)), Seg::L((r, b)), Seg::L((l, b))], closed: true };
    let outer = |offset| {
        let p = [
            (l - hw, t - offset), (l - offset, t - hw), (r + offset, t - hw), (r + hw, t - offset),
            (r + hw, b + offset), (r + offset, b + hw), (l - offset, b + hw), (l - hw, b + offset),
        ];
        let [start, rest @ ..] = p;
        Fig { start, segs: rest.into_iter().map(Seg::L).collect(), closed: true }
    };
    let corner_limit = std::f64::consts::SQRT_2;
    let outer = match join {
        Join::Round => rrect_fig(rrect_points(l - hw, t - hw, r + hw, b + hw, hw, hw)),
        Join::Bevel => outer(0.0),
        Join::MiterOrBevel(limit) if limit.is_nan() || limit < corner_limit => outer(0.0),
        Join::Miter(limit) if limit < corner_limit => {
            let cut = (super::d2dtess::output_coordinate(limit) * std::f32::consts::SQRT_2 - 1.0).max(0.0) * hw;
            outer(cut)
        }
        Join::Miter(_) | Join::MiterOrBevel(_) => rect(l - hw, t - hw, r + hw, b + hw),
    };
    let mut figs = vec![(join == Join::Round, outer)];
    if r - l > w.abs() && b - t > w.abs() {
        figs.push((false, rect(l + hw, t + hw, r - hw, b - hw)));
    }
    figs
}

/// what a sink is told for a shape, as the executor prints it
/// what Widen gives the sink (D2D.WIDEN): an axis-aligned rectangle its outer rectangle and,
/// when wider and taller than the stroke, its inner one (ALTERNATE); anything else (WINDING)
/// the widener's rails of every figure as one open figure
fn widen_text(g: &Geom, w: f32, tol: f32, world: Option<&M>, style: Option<super::d2dwiden::Stroke>) -> Res<(String, u32)> {
    use super::d2dwiden::Join;
    if let Geom::Rect(r) = g {
        let join = style.map_or(Join::Miter(10.0), |s| s.join);
        let mut figs = widen_rect(*r, w, join);
        if let Some(m) = world && *m != IDENTITY {
            figs = figs.iter().map(|(rounded, f)| (*rounded, f.transformed(m))).collect();
        }
        hit(clause::D2D_WIDEN);
        let answer = if join == Join::Round { round_widen_text(&figs) }
            else { sink_figures(false, false, figs.iter().map(|(_, f)| (false, f))) };
        return Ok((answer, 0));
    }
    if let Some(mut figs) = round_widen(g, w) {
        if let Some(m) = world && *m != IDENTITY {
            figs = figs.iter().map(|(rounded, f)| (*rounded, f.transformed(m))).collect();
        }
        return Ok((round_widen_text(&figs), 0));
    }
    widen_path_text(g, w, tol, world, style)
}

pub fn widen_path_text(g: &Geom, w: f32, tol: f32, world: Option<&M>, style: Option<super::d2dwiden::Stroke>) -> Res<(String, u32)> {
    let invalid_number = |m: &M| {
        hit(clause::D2D_WIDEN);
        if super::d2dwiden::has_pen(m, w, tol).map_err(|_| Fail::Unmodeled(open::D2D_SIMP))? {
            Ok((String::new(), 0x88990011))
        } else {
            Ok((sink_text(true, false, &[]), 0))
        }
    };
    if let Some(m @ [a, b, c, d, x, y]) = world {
        if [a, b, c, d].iter().any(|v| !v.is_finite()) {
            return Ok((sink_text(true, false, &[]), 0));
        }
        if !x.is_finite() || !y.is_finite() {
            return invalid_number(m);
        }
    }
    let rect = if world.is_some()
        && let Geom::Xf(source, [a, b, c, d, _, _]) = g
        && matches!(source.as_ref(), Geom::Rect(_))
        && ((*a == 0.0 && *d == 0.0) || (*b == 0.0 && *c == 0.0))
    {
        Some(Geom::Rect(bounds(g, None)?))
    } else {
        None
    };
    let (_, round, figs) = shape(rect.as_ref().unwrap_or(g));
    let world = world.unwrap_or(&IDENTITY);
    if g.nan_corner_radius() || curve_points(&figs).any(|(x, y)| !x.is_finite() || !y.is_finite()) {
        return invalid_number(world);
    }
    let figs = if let Some(style) = style {
        super::d2dwiden::widen_with_style(&figs, round, world, w, tol, style)
    } else {
        super::d2dwiden::widen(&figs, round, world, w, tol)
    }.map_err(|_| Fail::Unmodeled(open::D2D_SIMP))?;
    Ok((sink_text(true, false, &figs), 0))
}

/// MEASURED (D2D.WIDEN.ROUND, from the clean-room notes; golden d2d-32/-64: widentight-2): a
/// circle, or a rounded rectangle of equal radii, is widened by CCompactShape's special case,
/// not the widener: its box grown by f32(|w| 0.5) with the radius grown by it, and when the box
/// is wider and higher than |w| the box shrunk by it, with the radius less it when above it,
/// else sharp; filled ALTERNATE. Each rounded figure with a flag of FORCE_ROUND_LINE_JOIN
fn round_widen(g: &Geom, w: f32) -> Option<Vec<(bool, Fig)>> {
    let (l, t, r, b, rx, ry) = match *g {
        Geom::Ell([cx, cy, rx, ry]) => {
            let (rx, ry) = (rx.abs(), ry.abs());
            let (l, r, t, b) = (cx - rx, cx + rx, cy - ry, cy + ry);
            let half = |lo: f32, hi: f32| if lo > hi { 0.0 } else { (hi - lo) * 0.5 };
            (l, t, r, b, if rx > half(l, r) { half(l, r) } else { rx }, if ry > half(t, b) { half(t, b) } else { ry })
        }
        Geom::RRect([l, t, r, b, rx, ry]) => {
            if rx.is_nan() || ry.is_nan() {
                return None;
            }
            let (l, r, t, b) = (lo(l, r), hi(l, r), lo(t, b), hi(t, b));
            (l, t, r, b, (0.5 * (r - l)).min(rx.abs()), (0.5 * (b - t)).min(ry.abs()))
        }
        Geom::Rect(_) | Geom::Path { .. } | Geom::BezierPath { .. } | Geom::Xf(..) => return None,
    };
    // (the radii as stored, compared as f32)
    if rx.partial_cmp(&ry) != Some(std::cmp::Ordering::Equal) {
        return None;
    }
    let [l, t, r, b] = if [l, t, r, b].into_iter().any(f32::is_nan) || rx.is_infinite() {
        NAN_BOUNDS
    } else {
        [l, t, r, b]
    };
    let aw = w.abs();
    let hw = aw * 0.5;
    let radius = hw + rx;
    // With a zero corner radius the compact outline uses positive zero at its top.
    let top = if radius == 0.0 { (t - hw) + 0.0 } else { t - hw };
    let mut figs = vec![(true, rrect_fig(rrect_points(l - hw, top, r + hw, b + hw, radius, radius)))];
    if r - l > aw && b - t > aw {
        let (l, t, r, b) = (l + hw, t + hw, r - hw, b - hw);
        figs.push(if rx > hw {
            (true, rrect_fig(rrect_points(l, t, r, b, rx - hw, rx - hw)))
        } else {
            (false, Fig { start: (l, t), segs: vec![Seg::L((r, t)), Seg::L((r, b)), Seg::L((l, b))], closed: true })
        });
    }
    hit(clause::D2D_WIDEN_ROUND);
    Some(figs)
}

/// the special case's figures as the sink gets them: one SetFillMode(ALTERNATE), and the
/// segment flags once, at the first rounded figure
fn round_widen_text(figs: &[(bool, Fig)]) -> String {
    let mut o = String::from(" F 0");
    let mut flag = false;
    for (round, f) in figs {
        o += &format!(" B {} {} 0", hex(f.start.0), hex(f.start.1));
        // (MEASURED, widenround-2: a sharp rectangle after a rounded one sets no flags again)
        if *round && !flag {
            o += " S 2";
            flag = true;
        }
        for s in &f.segs {
            match *s {
                Seg::L(p) => o += &format!(" L {} {}", hex(p.0), hex(p.1)),
                Seg::C(a, b, c) => o += &format!(" C {} {} {} {} {} {}", hex(a.0), hex(a.1), hex(b.0), hex(b.1), hex(c.0), hex(c.1)),
            }
        }
        o += &format!(" E {}", u32::from(f.closed));
    }
    o
}

/// Simplify emits the original join on the first chord and round joins on later chords.
fn flattened_path_sink(wind: bool, figs: &[Fig], geometry: &Geom, tol: f32) -> String {
    let mut o = format!(" F {}", u32::from(wind));
    let mut round = false;
    for (idx, f) in figs.iter().enumerate() {
        let hollow = geometry.path_hollow(idx);
        o += &format!(" B {} {} {}", hex(f.start.0), hex(f.start.1), u32::from(hollow));
        let mut cur = f.start;
        let mut line = |p: P, curved_join| {
            if round != curved_join {
                o += if curved_join { " S 2" } else { " S 0" };
                round = curved_join;
            }
            o += &format!(" L {} {}", hex(p.0), hex(p.1));
        };
        for s in &f.segs {
            cur = match *s {
                Seg::L(p) => {
                    line(p, false);
                    p
                }
                Seg::C(a, b, p) => {
                    for (i, v) in flatten(cur, a, b, p, tol).into_iter().enumerate() {
                        line(v, i != 0);
                    }
                    p
                }
            };
        }
        if round {
            o += " S 0";
            round = false;
        }
        o += &format!(" E {}", u32::from(f.closed));
    }
    o
}

pub fn sink_text(wind: bool, round: bool, figs: &[Fig]) -> String {
    sink_figures(wind, round, figs.iter().map(|fig| (false, fig)))
}

fn sink_figures<'a>(wind: bool, round: bool, figs: impl Iterator<Item = (bool, &'a Fig)>) -> String {
    let mut o = format!(" F {}", u32::from(wind));
    if round {
        o += " S 2";
    }
    for (hollow, f) in figs {
        o += &format!(" B {} {} {}", hex(f.start.0), hex(f.start.1), u32::from(hollow));
        for s in &f.segs {
            match *s {
                Seg::L(p) => o += &format!(" L {} {}", hex(p.0), hex(p.1)),
                Seg::C(a, b, c) => o += &format!(" C {} {} {} {} {} {}", hex(a.0), hex(a.1), hex(b.0), hex(b.1), hex(c.0), hex(c.1)),
            }
        }
        o += &format!(" E {}", u32::from(f.closed));
    }
    o
}

/// the smaller and larger of two floats as SSE's minss / maxss pick them (a NaN in the second
/// place comes back)
fn lo(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}
fn hi(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// MEASURED: bounds through a transform of anything with a NaN, or of an ellipse with a NaN
/// even without one, are four NaNs with every bit set
const NAN_BOUNDS: [f32; 4] = [f32::from_bits(!0); 4];

/// MEASURED (D2D.BOUNDS.ELLXF/RRECTXF: every value of cbounds/ell-xf/rrect-xf/xfb-*): milcore's CBounds in floats: the bounds of the
/// transformed points, and of each cubic's value where a coordinate's derivative is 0; the
/// derivative's zeros are those of a(1-t)^2 + 2b t(1-t) + c t^2 (a, b, c the control points'
/// differences in f32), solved as a quadratic in s = (1-t)/t (|a| > |c|) or t/(1-t) in f64,
/// each positive root kept as an f32 and turned into t in f32 (none when |b| 1e-6 in f32 is above
/// both |a| and |c|); the value is
/// a s^3 + 3b t s^2 + 3c t^2 s + d t^3 in f32
fn cubic_extremum_slopes(a: f32, b: f32, c: f32, d: f32) -> Option<[f32; 3]> {
    if (b - a) * (d - b) >= 0.0 && (c - a) * (d - c) >= 0.0 {
        return None;
    }
    let (a, b, c) = (b - a, c - b, d - c);
    let fuzz = b.abs() * f32::from_bits(0x358637bd);
    (!(fuzz > a.abs() && fuzz > c.abs())).then_some([a, b, c])
}

fn curve_zeros(a: f32, b: f32, c: f32, d: f32) -> Vec<f32> {
    let Some([a, b, c]) = cubic_extremum_slopes(a, b, c, d) else {
        return vec![];
    };
    let roots = |a: f32, b: f32, c: f32| -> Vec<f32> {
        let (a, b, c) = (f64::from(a), f64::from(b), f64::from(c));
        let d = b * b - a * c;
        if !(d > 0.0) {
            return vec![];
        }
        let d = d.sqrt();
        [(-b - d) / a, (-b + d) / a].into_iter().map(single).filter(|&r| r > 0.0).collect()
    };
    if a.abs() > c.abs() {
        roots(a, b, c).into_iter().map(|r| 1.0 / (1.0 + r)).collect()
    } else {
        roots(c, b, a).into_iter().map(|r| r / (1.0 + r)).collect()
    }
}
fn cubic_at(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let (t2, s) = (t * t, 1.0 - t);
    let s2 = s * s;
    a * s * s2 + 3.0 * b * t * s2 + 3.0 * c * t2 * s + d * t * t2
}

fn curve_bounds(g: &Geom, m: &M) -> Res<[f32; 4]> {
    let (_, _, figs) = shape(g);
    let clause = match g {
        Geom::RRect(_) => clause::D2D_BOUNDS_RRECTXF,
        _ => clause::D2D_BOUNDS_ELLXF,
    };
    // A nonfinite transformed point invalidates both axes before evaluating skewed extrema.
    if !axis_preserving(m)
        && curve_points(&figs).any(|(x, y)| {
            let (x, y) = apply(m, x, y);
            !x.is_finite() || !y.is_finite()
        })
    {
        hit(clause);
        return Ok(NAN_BOUNDS);
    }
    let b = figure_bounds(&figs, |p| apply(m, p.0, p.1));
    if !b.iter().any(|v| v.is_nan()) {
        hit(clause);
    }
    Ok(b)
}

fn figure_bounds(figs: &[Fig], tp: impl Fn(P) -> P) -> [f32; 4] {
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    let mut nan = false;
    let upd = |b: &mut [f32; 4], p: P| {
        if p.0 < b[0] { b[0] = p.0 }
        if p.0 > b[2] { b[2] = p.0 }
        if p.1 < b[1] { b[1] = p.1 }
        if p.1 > b[3] { b[3] = p.1 }
    };
    for f in figs {
        let mut cur = tp(f.start);
        upd(&mut b, cur);
        for sg in &f.segs {
            match *sg {
                Seg::L(p) => {
                    cur = tp(p);
                    upd(&mut b, cur);
                }
                Seg::C(p1, p2, p3) => {
                    let (q1, q2, q3) = (tp(p1), tp(p2), tp(p3));
                    upd(&mut b, q3);
                    nan |= q1.0.is_nan() || q1.1.is_nan() || q2.0.is_nan() || q2.1.is_nan();
                    for t in curve_zeros(cur.0, q1.0, q2.0, q3.0) {
                        let x = cubic_at(cur.0, q1.0, q2.0, q3.0, t);
                        if x < b[0] { b[0] = x } else if x > b[2] { b[2] = x }
                        nan |= x.is_nan();
                    }
                    for t in curve_zeros(cur.1, q1.1, q2.1, q3.1) {
                        let y = cubic_at(cur.1, q1.1, q2.1, q3.1, t);
                        if y < b[1] { b[1] = y } else if y > b[3] { b[3] = y }
                        nan |= y.is_nan();
                    }
                    cur = q3;
                }
            }
        }
    }
    if nan {
        return NAN_BOUNDS;
    }
    // Keep the empty-axis sentinel if no endpoint or extremum supplied that coordinate.
    for axis in 0..2 {
        if b[axis] > b[axis + 2] {
            b[axis] = f32::MAX;
            b[axis + 2] = -f32::MAX;
        }
    }
    b
}

/// GetBounds, `m` the world transform (None: NULL)
pub fn bounds(g: &Geom, m: Option<&M>) -> Res<[f32; 4]> {
    bounds_impl(g, m, false)
}

/// Bounds of all contours, including hollow figures used to fit scanner workspaces.
pub(crate) fn bounds_all(g: &Geom, m: Option<&M>) -> Res<[f32; 4]> {
    bounds_impl(g, m, true)
}

fn bounds_impl(g: &Geom, m: Option<&M>, include_hollow: bool) -> Res<[f32; 4]> {
    match (g, m) {
        (Geom::Rect([l, t, r, b]) | Geom::RRect([l, t, r, b, ..]), None) => {
            // (MEASURED: the rectangle put in order, a rounded one's radii not mattering)
            hit(if matches!(g, Geom::Rect(_)) { clause::D2D_BOUNDS_RECT } else { clause::D2D_BOUNDS_RRECT });
            if [l, t, r, b].iter().any(|v| v.is_nan()) {
                hit(clause::D2D_BOUNDS_NAN);
            }
            Ok([lo(*l, *r), lo(*t, *b), hi(*l, *r), hi(*t, *b)])
        }
        (Geom::Rect(r), Some(m)) => {
            hit(clause::D2D_BOUNDS_RECTXF);
            Ok(rectangle_bounds(*r, m))
        }
        (Geom::RRect([l, t, r, b, ..]), Some(m)) if axis_preserving(m) => {
            hit(clause::D2D_BOUNDS_RRECTXF);
            Ok(rectangle_bounds([*l, *t, *r, *b], m))
        }
        (Geom::RRect(_), Some(m)) => curve_bounds(g, m),
        (Geom::Path { figs, .. }, _) => line_bounds(figs, m, include_hollow),
        (Geom::BezierPath { figs, .. }, _) => {
            let has_hollow = figs.iter().any(|f| f.hollow);
            let g = if include_hollow { std::borrow::Cow::Borrowed(g) } else { g.filled() };
            let (_, _, curves) = shape(&g);
            if curves.is_empty() {
                return line_bounds(&[], m, include_hollow);
            }
            let transformed;
            // A path without hollow figures can project its local box through a scale and translation.
            let box_transform = m.filter(|m| m[1] == 0.0 && m[2] == 0.0 && !has_hollow);
            let curves = if let Some(m) = m.filter(|m| box_transform.is_none() && **m != IDENTITY) {
                // GetBounds and Simplify both scale segment coordinates independently for a diagonal matrix.
                transformed = curves.iter().map(|fig| fig.transformed_for_simplify(m)).collect::<Vec<_>>();
                &transformed
            } else {
                &curves
            };
            hit(clause::D2D_BOUNDS_PATH);
            if curve_points(curves).any(|(x, y)| x.is_nan() || y.is_nan()) || curves.iter().any(Fig::has_invalid_cubic_bounds) {
                hit(clause::D2D_BOUNDS_PATHNAN);
                return Ok(NAN_BOUNDS);
            }
            let b = figure_bounds(curves, |p| p);
            Ok(box_transform.map_or(b, |m| rectangle_bounds(b, m)))
        }
        (Geom::Ell([cx, cy, rx, ry]), _) => {
            if cx.is_nan() || cy.is_nan() || !rx.is_finite() || !ry.is_finite() {
                hit(clause::D2D_BOUNDS_NAN);
                return Ok(NAN_BOUNDS);
            }
            if let Some(m) = m && !axis_preserving(m) {
                return curve_bounds(g, m);
            }
            hit(clause::D2D_BOUNDS_ELL);
            let (rx, ry) = (rx.abs(), ry.abs());
            let (l, mut t, mut r, b) = (cx - rx, cy - ry, cx + rx, cy + ry);
            // A zero-width ellipse retains its left bound's sign. A zero-height
            // ellipse retains its bottom bound's sign.
            if r.partial_cmp(&l) == Some(std::cmp::Ordering::Equal) { r = l; }
            if t.partial_cmp(&b) == Some(std::cmp::Ordering::Equal) { t = b; }
            let local = [l, t, r, b];
            Ok(m.map_or(local, |m| rectangle_bounds(local, m)))
        }
        (Geom::Xf(inner, m0), _) => {
            hit(clause::D2D_XF);
            // A missing world transform leaves the stored matrix available as-is.
            let combined = m.map(|m| mul(m0, m));
            bounds_impl(inner, Some(combined.as_ref().unwrap_or(m0)), include_hollow)
        }
    }
}

/// GetBounds of a rectangle through a world transform.
fn rectangle_bounds([l, t, r, b]: [f32; 4], m: &M) -> [f32; 4] {
    let (l, t, r, b) = (lo(l, r), lo(t, b), hi(l, r), hi(t, b));
    let corners = [apply(m, l, t), apply(m, r, t), apply(m, l, b), apply(m, r, b)];
    let axis_bounds = |[first, rest @ ..]: [f32; 4]| {
        // A NaN after the first corner invalidates the axis. A lone arithmetic
        // NaN in the initial corner remains in both extrema.
        if rest.into_iter().any(f32::is_nan) {
            hit(clause::D2D_BOUNDS_NAN);
            return [NAN_BOUNDS[0]; 2];
        }
        if first.is_nan() {
            hit(clause::D2D_BOUNDS_NAN);
            return [f32::from_bits(0xffc0_0000); 2];
        }
        // The first corner at an extremum supplies its sign when zeros tie.
        let mut min = first;
        let mut max = first;
        for v in rest {
            if v < min { min = v; }
            if v > max { max = v; }
        }
        [min, max]
    };
    let [l, r] = axis_bounds(corners.map(|p| p.0));
    let [t, b] = axis_bounds(corners.map(|p| p.1));
    [l, t, r, b]
}

/// An attached axis-aligned transform reorders a collapsed rectangle before dashing.
fn folded_dash_rectangle(g: &Geom) -> Option<Geom> {
    let Geom::Xf(source, m) = g else { return None; };
    let Geom::Rect(rect) = source.as_ref() else { return None; };
    use super::d2dwiden::DashContour;
    if !axis_preserving(m) || m.iter().any(|v| !v.is_finite())
        || DashContour::for_rectangle(*rect) != DashContour::LineRectangle
    {
        return None;
    }
    let folded = rectangle_bounds(*rect, m);
    folded.iter().all(|v| v.is_finite()).then_some(Geom::Rect(folded))
}

/// GetBounds of a path: its figures' points through the world transform.
fn line_bounds(figs: &[Figure], m: Option<&M>, include_hollow: bool) -> Res<[f32; 4]> {
    let points = figs.iter().filter(|f| include_hollow || !f.hollow).flat_map(|f| f.pts.iter().copied().enumerate());
    hit(clause::D2D_BOUNDS_PATH);
    if points.clone().next().is_none() {
        return Ok([f32::INFINITY, f32::INFINITY, f32::MAX, f32::MAX]);
    }
    let box_transform = m.filter(|m| m[1] == 0.0 && m[2] == 0.0 && !figs.iter().any(|f| f.hollow));
    let transform = m.filter(|m| box_transform.is_none() && **m != IDENTITY);
    let mut b = [f32::MAX, f32::MAX, -f32::MAX, -f32::MAX];
    for (index, (x, y)) in points {
        let (x, y) = transform.map_or((x, y), |m| {
            if index > 0 && m[1] == 0.0 && m[2] == 0.0 {
                (x * m[0] + m[4], y * m[3] + m[5])
            } else {
                apply(m, x, y)
            }
        });
        if x.is_nan() || y.is_nan() {
            hit(clause::D2D_BOUNDS_PATHNAN);
            return Ok(NAN_BOUNDS);
        }
        if x < b[0] {
            b[0] = x;
        }
        if y < b[1] {
            b[1] = y;
        }
        if x > b[2] {
            b[2] = x;
        }
        if y > b[3] {
            b[3] = y;
        }
    }
    Ok(box_transform.map_or(b, |m| rectangle_bounds(b, m)))
}

fn segs(p: &[(f64, f64)]) -> Vec<((f64, f64), (f64, f64))> {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).collect()
}

fn cross(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// the figures as polygons (f64, transformed), each closed for filling
fn polys(figs: &[Figure], m: &M) -> Vec<Vec<(f64, f64)>> {
    figs.iter().filter(|f| !f.hollow).map(|f| f.pts.iter().map(|&(x, y)| {
        let (x, y) = apply(m, x, y);
        (f64::from(x), f64::from(y))
    }).collect()).collect()
}

/// the winding number of p (rays to +x; p on no side)
fn winding(ps: &[Vec<(f64, f64)>], p: (f64, f64)) -> i32 {
    let mut w = 0;
    for poly in ps {
        for (a, b) in segs(poly) {
            if a.1 <= p.1 && b.1 > p.1 && cross(a, b, p) > 0.0 {
                w += 1;
            } else if b.1 <= p.1 && a.1 > p.1 && cross(a, b, p) < 0.0 {
                w -= 1;
            }
        }
    }
    w
}

fn dist_seg(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx * dx + dy * dy;
    let t = if l == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l).clamp(0.0, 1.0) };
    ((a.0 + t * dx - p.0).powi(2) + (a.1 + t * dy - p.1).powi(2)).sqrt()
}

/// FillContainsPoint
pub fn contains(g: &Geom, x: f32, y: f32, tol: f32) -> Res<bool> {
    let p = (f64::from(x), f64::from(y));
    let ftol = if tol == 0.0 { 0.25 } else { tol };
    let (wind, figs, m) = flat_lines(g, ftol);
    let curved = g.lines().is_none();
    if curved {
        hit(if matches!(g, Geom::RRect(_)) { clause::D2D_IN_RRECT } else { clause::D2D_IN_ELL });
    }
    let ps = polys(&figs, &m);
    let d = ps.iter().flat_map(|q| segs(q)).map(|(a, b)| dist_seg(p, a, b)).fold(f64::INFINITY, f64::min);
    // (MEASURED: a tolerance of 0 is the default 0.25; inside when strictly nearer than it)
    let tol = if tol == 0.0 { hit(clause::D2D_IN_TOL0); 0.25 } else { f64::from(tol) };
    hit(clause::D2D_IN_TOL);
    if curved && d < tol * 2.0 {
        hit(clause::D2D_IN_ELLNEAR);
    }
    if d < tol {
        return Ok(true);
    }
    // (MEASURED: 0.2505 from a side with the tolerance 0.25 is out)
    if d < tol + 1e-3 {
        hit(clause::D2D_IN_EDGE);
    }
    let w = winding(&ps, p);
    hit(if wind { clause::D2D_IN_WIND } else { clause::D2D_IN_ALT });
    Ok(if wind { w != 0 } else { w % 2 != 0 })
}

/// the area the fill mode fills: the figures (open ones as closed) cut into slabs at every
/// vertex and crossing, in each slab the inside spans by the winding at its middle, trapezoids
pub fn region_area(ps: &[Vec<(f64, f64)>], wind: bool) -> f64 {
    region_area2(ps, wind, &[], false, |a, _| a)
}

type Edge = ((f64, f64), (f64, f64));

/// the area where `keep(in a, in b)` holds, a and b each by its own fill mode (as region_area)
pub fn region_area2(a: &[Vec<(f64, f64)>], wa: bool, b: &[Vec<(f64, f64)>], wb: bool, keep: impl Fn(bool, bool) -> bool) -> f64 {
    let tagged = |ps: &[Vec<(f64, f64)>], tag: bool| -> Vec<(Edge, bool)> { ps.iter().flat_map(|p| segs(p)).filter(|(p, q)| p.1.partial_cmp(&q.1) != Some(std::cmp::Ordering::Equal)).map(|e| (e, tag)).collect() };
    let mut edges = tagged(a, false);
    edges.extend(tagged(b, true));
    let mut ys: Vec<f64> = a.iter().chain(b.iter()).flatten().map(|p| p.1).collect();
    for &((a, b), _) in &edges {
        for &((c, d), _) in &edges {
            let den = (b.0 - a.0) * (d.1 - c.1) - (b.1 - a.1) * (d.0 - c.0);
            if den == 0.0 {
                continue;
            }
            let t = ((c.0 - a.0) * (d.1 - c.1) - (c.1 - a.1) * (d.0 - c.0)) / den;
            let u = ((c.0 - a.0) * (b.1 - a.1) - (c.1 - a.1) * (b.0 - a.0)) / den;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                ys.push(a.1 + t * (b.1 - a.1));
            }
        }
    }
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    let inside = |n: i32, wind: bool| if wind { n != 0 } else { n % 2 != 0 };
    let mut area = 0.0;
    for w in ys.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        let ym = (y0 + y1) / 2.0;
        let x = |e: &Edge, y: f64| e.0 .0 + (y - e.0 .1) * (e.1 .0 - e.0 .0) / (e.1 .1 - e.0 .1);
        let mut act: Vec<&(Edge, bool)> = edges.iter().filter(|(e, _)| e.0 .1.min(e.1 .1) <= y0 && e.0 .1.max(e.1 .1) >= y1).collect();
        act.sort_by(|p, q| x(&p.0, ym).total_cmp(&x(&q.0, ym)));
        let (mut na, mut nb, mut w0, mut w1, mut from): (i32, i32, f64, f64, Option<&Edge>) = (0, 0, 0.0, 0.0, None);
        for (e, tag) in act {
            let was = keep(inside(na, wa), inside(nb, wb));
            let dir = (e.1 .1 - e.0 .1).signum() as i32;
            if *tag {
                nb += dir;
            } else {
                na += dir;
            }
            let now = keep(inside(na, wa), inside(nb, wb));
            if !was && now {
                from = Some(e);
            } else if was && !now {
                let f = from.unwrap_or(e);
                w0 += x(e, y0) - x(f, y0);
                w1 += x(e, y1) - x(f, y1);
            }
        }
        area += (w0 + w1) / 2.0 * (y1 - y0);
    }
    area
}

/// ComputeArea's workspace: every point, control points too, scaled by 2^20 about the origin
/// and rounded half away from zero to an integer (f64); the scale back is 2^-20 per axis
const AREA_SCALE: f64 = 1048576.0;

/// an ellipse's or rounded rectangle's figure from its 16 points: a cubic per corner, a line
/// along every side
fn rrect_fig(p: [P; 16]) -> Fig {
    let mut segs = Vec::new();
    for k in 0..4 {
        segs.push(Seg::C(p[4 * k + 1], p[4 * k + 2], p[4 * k + 3]));
        if k < 3 {
            segs.push(Seg::L(p[4 * k + 4]));
        }
    }
    Fig { start: p[0], segs, closed: true }
}

/// the f32 points of an ellipse or rounded rectangle (D2D.ARCS, from the clean-room notes): the rectangle's
/// corners and its radii (each cut to half its side), one minus kappa times each radius in f64
/// rounded to f32, from the top of the left side clockwise: [start, then per corner a cubic's
/// three points and the side's end]
fn rrect_points(l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32) -> [P; 16] {
    const IN: f64 = 0.44771525016920655;
    let half_x = 0.5 * (r - l);
    let half_y = 0.5 * (b - t);
    let rx = if half_x < rx { half_x } else { rx };
    let ry = if half_y < ry { half_y } else { ry };
    let kx = single(f64::from(rx) * IN);
    let ky = single(f64::from(ry) * IN);
    [
        (l, t + ry), (l, t + ky), (l + kx, t), (l + rx, t),
        (r - rx, t), (r - kx, t), (r, t + ky), (r, t + ry),
        (r, b - ry), (r, b - ky), (r - kx, b), (r - rx, b),
        (l + rx, b), (l + kx, b), (l, b - ky), (l, b - ry),
    ]
}

/// Convert the user tolerance to the scanner's workspace units.
pub(crate) fn area_tolerance(tol: f32, ext: f64, sx: f64, sy: f64) -> f64 {
    let tol = if tol > 0.0 { tol.max(f32::from_bits(0x358637bd)) } else { 0.25 };
    sx.max(sy) * f64::from(tol).max(ext * 3e-12)
}

/// The figures ComputeArea's scanner sweeps, in workspace units, and the fill mode.
fn area_figures(g: &Geom, tol: f64, ws: impl Fn(P) -> (f64, f64)) -> (bool, Vec<Vec<(f64, f64)>>) {
    let (wind, _, figs) = match g {
        Geom::BezierPath { .. } => shape(&g.filled()),
        Geom::Ell(_) | Geom::RRect(_) | Geom::Rect(_) | Geom::Xf(..) => {
            if g.is_bezier_path() { shape(&g.filled()) } else { shape(g) }
        }
        Geom::Path { wind, figs } => {
            return (*wind, figs.iter().filter(|f| !f.hollow).map(|f| f.pts.iter().map(|&p| ws(p)).collect()).collect());
        }
    };
    // (the flattened points are rounded to integers too, half away from zero)
    let r = |u: f64| (if u >= 0.0 { u + 0.5 } else { u - 0.5 }).trunc();
    let mut all = Vec::new();
    for f in &figs {
        let mut out = vec![ws(f.start)];
        for sg in &f.segs {
            match *sg {
                Seg::L(p) => out.push(ws(p)),
                Seg::C(p1, p2, p3) => {
                    let p0 = out[out.len() - 1];
                    let b = [p0, ws(p1), ws(p2), ws(p3)].map(|p| [p.0, p.1]);
                    out.extend(flatten_in(b, tol).into_iter().map(|v| (r(v[0]), r(v[1]))));
                    out.push(ws(p3));
                }
            }
        }
        all.push(out);
    }
    (wind, all)
}

/// whether two figures' edges cross or touch anywhere but at shared ends of neighbours (exact
/// for integers below 2^26)
fn simple_polygon(p: &[(f64, f64)]) -> bool {
    let n = p.len();
    let e: Vec<Edge> = (0..n).map(|i| (p[i], p[(i + 1) % n])).filter(|(a, b)| a != b).collect();
    let m = e.len();
    for i in 0..m {
        for j in i + 1..m {
            if j == i + 1 || (i == 0 && j == m - 1) {
                continue;
            }
            let ((a, b), (c, d)) = (e[i], e[j]);
            if meet(a, b, c, d) {
                return false;
            }
        }
    }
    true
}

/// ComputeArea of what is not a rectangle. MEASURED (D2D.AREA.POLY, from the clean-room notes on
/// CArea, the scanner's workspace; large curved figures D2D.AREA.CURVE): points snapped to the 2^-20 grid (area_snap), curves
/// flattened there in f64 and their points snapped; the area is half the sum of the cross
/// products of the filled region's boundary edges, times 2^-20 2^-20, in f64, as an f32
fn scanner_area(g: &Geom, tol: f32) -> Res<Measure> {
    let bb = bounds_all(g, None)?;
    if bb[2] < bb[0] || bb[3] < bb[1] {
        return Ok(Measure::Value(0.0));
    }
    let ext = (f64::from(bb[2]) - f64::from(bb[0])).max(f64::from(bb[3]) - f64::from(bb[1]));
    // (MEASURED, ell-area-4: bounds not finite fail with D2DERR_BAD_NUMBER, the area untouched)
    if !ext.is_finite() {
        return Ok(Measure::BadNumber);
    }
    let workspace = super::d2dtess::Workspace::new(bb, AREA_SCALE);
    let inside = !workspace.centered;
    if workspace.centered {
        hit(clause::D2D_AREA_HUGE);
        if !matches!(g, Geom::Path { .. }) {
            hit(clause::D2D_AREA_CURVE);
        }
    }
    let scale = workspace.scale();
    let figs = area_figures(g, area_tolerance(tol, ext, scale, scale), |p| workspace.snap(p));
    let inv2 = workspace.inverse_area_scale();
    let (wind, figs) = figs;
    let a = if let [f] = figs.as_slice() && (matches!(g, Geom::Ell(_) | Geom::RRect(_)) || inside && simple_polygon(f)) {
        let n = f.len();
        (0..n).map(|i| f[i].0 * f[(i + 1) % n].1 - f[(i + 1) % n].0 * f[i].1).sum::<f64>().abs() * 0.5
    } else {
        // (crossings: the scanner's sweep, the boundary of what the fill mode fills cut at
        // its crossings, their points the f64 copies the tessellator shares)
        let figs: Vec<Vec<(i128, i128)>> = figs.iter().map(|f| f.iter().map(|p| (p.0 as i128, p.1 as i128)).collect()).collect();
        let acc = super::d2dtess::scan(wind, &figs)?.acc;
        if acc < 0.0 { 0.0 } else { acc * 0.5 }
    };
    hit(clause::D2D_AREA_POLY);
    Ok(Measure::Value(single(inv2 * a)))
}

/// what ComputeArea / ComputeLength answer
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Measure {
    Value(f32),
    /// D2DERR_BAD_NUMBER, the out value left as it was
    BadNumber,
}

/// ComputeArea. MEASURED (golden d2d-32/-64, 66 paths of up to three figures, self-crossing and
/// overlapping ones too): the area the fill mode fills, open figures filled as closed
pub fn area(g: &Geom, tol: f32) -> Res<Measure> {
    if let Geom::Rect([l, t, r, b]) = g {
        hit(clause::D2D_AREA_RECT);
        return Ok(Measure::Value(((r - l) * (b - t)).abs()));
    }
    if let Geom::Xf(..) = g && let Some((wind, figs, m)) = g.lines() {
        // (MEASURED, xbounds-*: a rectangle through a transform, exact)
        hit(clause::D2D_AREA_POLY);
        return Ok(Measure::Value(single(region_area(&polys(&figs, &m), wind))));
    }
    scanner_area(g, tol)
}

/// ComputeLength. MEASURED (golden d2d-32/-64, 66 paths bit for bit): each side's length as
/// sqrt(dx dx + dy dy) in f32, summed in f32 in order over every figure, the closing side of a
/// closed figure included
pub fn length(g: &Geom, tol: f32) -> Res<f32> {
    let (_, figs, m) = flat_lines(g, tol);
    if g.lines().is_none() {
        hit(clause::D2D_LEN_CURVE);
    }
    hit(clause::D2D_LEN);
    let mut sum = 0f32;
    for f in figs {
        let p: Vec<P> = if g.is_bezier_path() {
            // The flattened points already use the transformed path coordinates.
            f.pts
        } else {
            f.pts.iter().map(|&(x, y)| apply(&m, x, y)).collect()
        };
        let n = p.len();
        for i in 0..if f.closed { n } else { n - 1 } {
            let (a, b) = (p[i], p[(i + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            sum += (dx * dx + dy * dy).sqrt();
        }
    }
    Ok(sum)
}

/// CompareWithGeometry of two rectangles (D2D1_GEOMETRY_RELATION: 1 disjoint, 2 is contained, 3
/// contains, 4 overlap)
/// whether two closed segments have a point in common
fn meet(p: (f64, f64), q: (f64, f64), r: (f64, f64), t: (f64, f64)) -> bool {
    let (d1, d2, d3, d4) = (cross(r, t, p), cross(r, t, q), cross(p, q, r), cross(p, q, t));
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0)) {
        return true;
    }
    let on = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| cross(a, b, c) == 0.0 && dist_seg(c, a, b) == 0.0;
    on(r, t, p) || on(r, t, q) || on(p, q, r) || on(p, q, t)
}

/// CompareWithGeometry of any two geometries: by the areas of their flattenings (0.25) and of
/// what both fill
fn shape_relation(a: &Geom, b: &Geom) -> Res<u32> {
    let poly = |g: &Geom| {
        let (w, f, m) = flat_lines(g, 0.25);
        (polys(&f, &m), w)
    };
    let ((pa, wa), (pb, wb)) = (poly(a), poly(b));
    let both = region_area2(&pa, wa, &pb, wb, |x, y| x && y);
    let (aa, ab) = (region_area(&pa, wa), region_area(&pb, wb));
    // (MEASURED, cmpg-12, -19, -28: outlines that only touch, at a point or along a side, are
    // OVERLAP, as closed sets)
    let touch = pa.iter().flat_map(|p| segs(p)).any(|(p, q)| pb.iter().flat_map(|r| segs(r)).any(|(r, t)| meet(p, q, r, t)));
    hit(clause::D2D_CMP_SHAPE);
    Ok(if both == 0.0 && !touch {
        1
    } else if both == 0.0 {
        4
    } else if both.partial_cmp(&aa) == Some(std::cmp::Ordering::Equal) {
        2
    } else if both.partial_cmp(&ab) == Some(std::cmp::Ordering::Equal) {
        3
    } else {
        4
    })
}

pub fn relation(a: &Geom, b: &Geom) -> Res<u32> {
    let (Geom::Rect(a), Geom::Rect(b)) = (a, b) else { return shape_relation(a, b) };
    let n = |r: &[f32; 4]| [r[0].min(r[2]), r[1].min(r[3]), r[0].max(r[2]), r[1].max(r[3])];
    let (a, b) = (n(a), n(b));
    hit(clause::D2D_CMP);
    // (MEASURED: as closed sets, no tolerance: touching is OVERLAP, equal is IS_CONTAINED, a
    // gap of 1/8 is DISJOINT)
    let inside = |p: [f32; 4], q: [f32; 4]| p[0] >= q[0] && p[1] >= q[1] && p[2] <= q[2] && p[3] <= q[3];
    Ok(if a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1] {
        1
    } else if inside(a, b) {
        2
    } else if inside(b, a) {
        3
    } else {
        4
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum SinkState {
    #[default]
    New,
    Open,
    Closed,
    Failed,
}

#[derive(Default)]
struct Sink {
    made: bool,
    sink: bool,
    state: SinkState,
    infig: bool,
    error: bool,
    figs: u32,
    segs: u32,
    open_segs: u32,
}

/// A WIC or compatible render target and its drawing state.
#[derive(Clone)]
pub struct Target {
    alpha_only: bool,
    alpha: BitmapAlpha,
    /// The backing bitmap of a compatible target keeps its creation DPI.
    bitmap_dpi: Option<(f32, f32)>,
    pub w: usize,
    pub h: usize,
    /// B G R A each
    pub px: Vec<[u8; 4]>,
    pub st: DrawState,
    /// dots per inch, x and y
    pub dpi: (f32, f32),
    /// the drawing state block, once made: what its last save held (None: never saved)
    pub block: Option<Option<DrawState>>,
    /// the clips and layers pushed, innermost last
    pub stack: Vec<Pushed>,
    /// the error state's error, once in it
    pub fault: Option<Fault>,
    /// the pixels and the stack at BeginDraw (an error state throws the frame's drawing away)
    pub begin: (Vec<[u8; 4]>, Vec<Pushed>),
    /// pushes less pops in this frame
    pub depth: i64,
    /// the bitmaps made on this target, by slot
    pub bitmaps: [Option<Bitmap>; 4],
}

/// D2D1_ALPHA_MODE
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BitmapAlpha {
    Unknown = 0,
    Premultiplied = 1,
    Straight = 2,
    Ignore = 3,
}

impl BitmapAlpha {
    fn parse(word: &str) -> Option<Self> {
        match word {
            "unknown" => Some(Self::Unknown),
            "premul" => Some(Self::Premultiplied),
            "straight" => Some(Self::Straight),
            "ignore" => Some(Self::Ignore),
            _ => None,
        }
    }
}

/// A B8G8R8A8 or A8 bitmap. Pixel copies use the stored bytes.
#[derive(Clone, PartialEq, Debug)]
pub struct Bitmap {
    alpha_only: bool,
    alpha: BitmapAlpha,
    pub w: usize,
    pub h: usize,
    dpi: (f32, f32),
    pub px: Vec<[u8; 4]>,
}

impl Bitmap {
    fn pixel_size(&self) -> [f32; 2] {
        [self.w as f32, self.h as f32]
    }

    fn dip_size(&self) -> [f32; 2] {
        let [w, h] = self.pixel_size();
        [w * 96.0 / self.dpi.0, h * 96.0 / self.dpi.1]
    }

    fn has_drawable_size(&self) -> bool {
        self.dip_size().into_iter().all(|v| v.is_finite() && v > 0.0)
    }

    /// Clip in bitmap DIPs, then return the source rectangle in texels and in DIPs.
    fn sampling_rect(&self, source: Option<[f32; 4]>) -> Option<([f32; 4], [f32; 4])> {
        let [width, height] = self.dip_size();
        let [w, h] = self.pixel_size();
        let Some([l, t, r, b]) = source else {
            return Some(([0.0, 0.0, w, h], [0.0, 0.0, width, height]));
        };
        let [l, r] = bitmap_source_axis(l, r, width)?;
        let [t, b] = bitmap_source_axis(t, b, height)?;
        let pixel = |v: f32, dips, pixels, dpi| {
            if v.partial_cmp(&dips) == Some(std::cmp::Ordering::Equal) { pixels } else { v * (dpi / 96.0) }
        };
        Some(([
            pixel(l, width, w, self.dpi.0), pixel(t, height, h, self.dpi.1),
            pixel(r, width, w, self.dpi.0), pixel(b, height, h, self.dpi.1),
        ], [l, t, r, b]))
    }
}

/// D2D1_EXTEND_MODE
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extend {
    Clamp,
    Wrap,
    Mirror,
}

impl Extend {
    fn parse(t: &str) -> Option<Self> {
        match t {
            "clamp" => Some(Self::Clamp),
            "wrap" => Some(Self::Wrap),
            "mirror" => Some(Self::Mirror),
            _ => None,
        }
    }
    /// texel i of a row or column of n (n > 0) by this mode
    fn index(self, i: i64, n: usize) -> usize {
        // All texture lengths come from modeled bitmaps or gradient lookup tables.
        let Ok(n) = i64::try_from(n) else { return 0; };
        let k = match self {
            Self::Clamp => i.clamp(0, n - 1),
            Self::Wrap => i.rem_euclid(n),
            Self::Mirror => {
                let p = i.rem_euclid(2 * n);
                if p < n { p } else { 2 * n - 1 - p }
            }
        };
        usize::try_from(k).unwrap_or_default()
    }
}

/// which axis a linear sample lerps along first (D2D.BITMAP.LINEAR)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lerp {
    ColumnsFirst,
    /// down the columns kept to 7 more bits (floored), then across, floored (bbrushwx-*)
    Weighed,
    RowsFirst,
}

/// D2D1_BITMAP_INTERPOLATION_MODE
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Interp {
    Nearest,
    Linear,
}

impl Interp {
    fn parse(t: &str) -> Option<Self> {
        match t {
            "nearest" => Some(Self::Nearest),
            "linear" => Some(Self::Linear),
            _ => None,
        }
    }
}

/// One axis of DrawBitmap's source rectangle after moving the outside sides onto the bitmap.
pub(crate) fn bitmap_source_axis(a: f32, b: f32, extent: f32) -> Option<[f32; 2]> {
    if a.is_nan() || b.is_nan() { return None; }
    let start = lo(a, b).max(0.0);
    let end = hi(a, b).min(extent);
    (start.is_finite() && end.is_finite() && start.partial_cmp(&end) != Some(std::cmp::Ordering::Equal)).then_some([start, end])
}

/// where a pixel center falls in a bitmap: DrawBitmap's destination rectangle onto its source
/// rectangle, or through the inverse of a bitmap brush's transform (to pixels)
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Rect { dst: [f32; 4], src: [f32; 4] },
    /// the brush's matrix times the world's, and the world's alone
    Brush { m: M, world: M },
}

/// The inverse device-to-bitmap transform used by an opacity mask.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MaskMap {
    Texels(M),
    NormalizedAligned(M),
    /// coefficients, the scanline anchor (first covered pixel center x, first
    /// scanline row), and the attribute values at the anchor
    NormalizedFilteredV(M, [f32; 4]),
}

/// what a fill puts down at each pixel (premultiplied B G R A)
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paint<'a> {
    Solid([u8; 4]),
    Bitmap { bmp: &'a Bitmap, place: Place, ext: (Extend, Extend), interp: Interp, opacity: f32 },
    OpacityMask { bmp: &'a Bitmap, map: MaskMap, color: [i64; 4] },
    /// A gradient ramp and the brush opacity.
    Ramp(&'a Ramp, f32),
}

/// a gradient's interpolation space (D2D1_GAMMA)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gamma {
    /// D2D1_GAMMA_2_2: the stops' sRGB values interpolated as they are
    Srgb,
    /// D2D1_GAMMA_1_0: interpolated in linear light
    Linear,
}

/// a gradient stop: its position and straight (not premultiplied) RGBA, 0..1
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub pos: f32,
    pub c: [f32; 4],
}

/// a linear gradient brush realized as Direct2D does (from the clean-room notes on
/// LinearGradientBrushDataWrapper, CalcTextureSize, CGradientTextureGenerator): a ramp of n
/// premultiplied B G R A texels, a pixel center's texel coordinate u (0..1 across the ramp),
/// sampled bilinearly with 1/256 weights by the extend mode
#[derive(Debug, PartialEq)]
pub struct Ramp {
    pub tex: Vec<[u8; 4]>,
    u: Along,
    ext: Extend,
    radial: bool,
    horizontal_span: Option<HorizontalRamp>,
    vertical_span: Option<VerticalRamp>,
}

/// Horizontal sampling uses signed 16.16 when the span fits, and floating point otherwise.
#[derive(Debug, PartialEq)]
enum HorizontalRamp {
    Fixed { left: usize, start: i64, step: i64 },
    Wide { left: usize, right: usize, origin: usize, start: f32, step: f32, extend: Extend },
}

impl HorizontalRamp {
    const BAND_COLUMNS: usize = 16;
    const LANES: usize = 4;

    fn sample(&self, x: usize, n: usize) -> Option<(i64, u32)> {
        match *self {
            Self::Fixed { left, start, step } if x >= left => {
                let distance = i64::try_from(x.checked_sub(left)?).ok()?;
                Some(fixed_ramp_sample((start + step * distance + 128) >> 8))
            }
            Self::Wide { left, right, origin, start, step, extend } if (left..right).contains(&x) => {
                let (band_columns, lanes) = (Self::BAND_COLUMNS, Self::LANES);
                let tile = x.saturating_sub(x % band_columns);
                let band = tile.max(left);
                let end = right.min(tile.saturating_add(band_columns));
                let offset = x.saturating_sub(band);
                let lane = offset % lanes;
                let anchor = start + step * device_coord(band.saturating_sub(origin));
                let stride = step * device_coord(lanes);
                let scale = device_coord(n);
                let full_group = end.saturating_sub(x.saturating_sub(lane)) >= lanes;
                let aligned_group = band == tile && full_group;
                // An aligned group can offset each lane in texel space
                // before advancing it by a group.
                let advance_texels = || {
                    let mut p = (anchor + step * device_coord(lane)) * scale - 0.5;
                    for _ in 0..offset / Self::LANES {
                        p += stride * scale;
                    }
                    p
                };
                let position = if aligned_group && extend == Extend::Wrap {
                    advance_texels()
                } else {
                    let mut u = anchor;
                    for _ in 0..offset / Self::LANES {
                        u += stride;
                    }
                    if full_group {
                        u += step * device_coord(lane);
                    } else {
                        // A short group finishes with scalar additions.
                        for _ in 0..lane {
                            u += step;
                        }
                    }
                    let p = u * scale - 0.5;
                    // At this magnitude, adjacent f32 positions are more
                    // than one eight-bit interpolation step apart.
                    if aligned_group && extend == Extend::Mirror && step > 0.0 && p.abs() >= 65_536.0 {
                        advance_texels()
                    } else {
                        p
                    }
                };
                // A signed 24.8 overflow has zero phase in these periodic ramps.
                if position.abs() >= 8_388_608.0 {
                    Some((0, 0))
                } else {
                    Some(ramp_texel(position, 0.5))
                }
            }
            Self::Fixed { .. } | Self::Wide { .. } => None,
        }
    }
}

/// A vertical rectangle advances its floating-point texture position within each eight-row band.
#[derive(Debug, PartialEq)]
struct VerticalRamp {
    top: usize,
    start: f32,
    step: f32,
}

impl VerticalRamp {
    fn sample(&self, y: usize, n: usize) -> (i64, u32) {
        const BAND_ROWS: usize = 8;
        let band = (y - y % BAND_ROWS).max(self.top);
        let mut u = self.start + self.step * device_coord(band - self.top);
        for _ in band..y {
            u += self.step;
        }
        let fixed = ramp_index(((u * device_coord(n) - 0.5) * 256.0).round_ties_even());
        fixed_ramp_sample(fixed)
    }
}

/// how a pixel finds its place u on a ramp
#[derive(Debug, PartialEq)]
enum Along {
    /// a linear gradient: u = a x + b y + c
    Linear { u: [f32; 3], round: bool },
    /// a radial gradient (D2D.GRAD.RADIAL): the mapping into the unit circle, the half texel,
    /// the ellipse's radius there, the focal point when the origin is offset
    Radial { m: M, h: f32, r: f32, focal: Option<Focal>, offset_first: bool },
}

/// a radial gradient's focal point mapped (ou, ov), times k, and whether it is inside
#[derive(Debug, PartialEq)]
struct Focal {
    o: P,
    ok: P,
    inside: bool,
}

const RADIAL_FOCAL_LIMIT: f32 = 32768.0;

/// the stop epsilon of CreateWellFormedGradientArray
const STOP_EPS: f32 = f32::from_bits(0x35a00000);

/// a float to a byte: nearest, ties up, clamped
fn rnd_up(x: f32) -> u8 {
    let r = x.round_ties_even();
    let r = if (r - x).partial_cmp(&-0.5) == Some(std::cmp::Ordering::Equal) { r + 1.0 } else { r };
    r.clamp(0.0, 255.0) as u8
}

pub fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|k| (1.0 - t) * a[k] + t * b[k])
}

/// the stops as the ramp generator takes them: sorted, a stop at 0 and at 1, runs of one
/// position cut to their first and last; and the colors of the ramp's two end texels
pub fn well_formed(mut st: Vec<Stop>) -> (Vec<Stop>, [f32; 4], [f32; 4]) {
    let close = |a: f32, b: f32| ((a - b) / if b == 0.0 { 1.0 } else { b }).abs() < STOP_EPS;
    let near0 = |p: f32| p.abs() < STOP_EPS;
    let at = |a: Stop, b: Stop, pos: f32| mix(a.c, b.c, (pos - a.pos) / (b.pos - a.pos));
    st.sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap_or(std::cmp::Ordering::Equal));
    if st.first().is_some_and(|s| s.pos.is_nan()) {
        // A leading NaN leaves no lower stop for the interpolation at zero.
        let c = [0.0; 4];
        return (vec![Stop { pos: 0.0, c }, Stop { pos: 1.0, c }], c, c);
    }
    let n = st.len();
    let mut out: Vec<Stop> = Vec::new();
    let first;
    let mut r;
    if st[0].pos >= 0.0 && st[0].pos.abs() >= STOP_EPS {
        out.push(Stop { pos: 0.0, c: st[0].c });
        first = st[0].c;
        r = 0;
    } else {
        r = 0;
        while r < n && st[r].pos < 0.0 && !near0(st[r].pos) {
            r += 1;
        }
        if r == n {
            out.push(Stop { pos: 0.0, c: st[n - 1].c });
            first = st[n - 1].c;
        } else if near0(st[r].pos) {
            first = st[r].c;
            while r + 1 < n && near0(st[r + 1].pos) {
                r += 1;
            }
            out.push(Stop { pos: 0.0, c: st[r].c });
            r += 1;
        } else {
            let c = at(st[r - 1], st[r], 0.0);
            out.push(Stop { pos: 0.0, c });
            first = c;
        }
    }
    // (a run of one position: its first and its last, the last at the first's position)
    let mut run = 1;
    while r < n && st[r].pos < 1.0 && !close(st[r].pos, 1.0) {
        let prev = out[out.len() - 1];
        if close(prev.pos, st[r].pos) {
            if run >= 2 {
                let k = out.len() - 1;
                out[k].c = st[r].c;
            } else {
                out.push(Stop { pos: prev.pos, c: st[r].c });
            }
            run += 1;
        } else {
            out.push(st[r]);
            run = 1;
        }
        r += 1;
    }
    let last;
    if r == n {
        last = st[n - 1].c;
        out.push(Stop { pos: 1.0, c: last });
    } else if close(st[r].pos, 1.0) {
        out.push(Stop { pos: 1.0, c: st[r].c });
        while r + 1 < n && close(st[r + 1].pos, 1.0) {
            r += 1;
        }
        last = st[r].c;
    } else {
        let c = if r == 0 { st[0].c } else { at(st[r - 1], st[r], 1.0) };
        out.push(Stop { pos: 1.0, c });
        last = c;
    }
    (out, first, last)
}

/// D2D1_GAMMA_1_0's stops: r, g, b from sRGB to linear (f32), alpha as it is
/// a gradient's stops as its ramp takes them: in linear light for gamma 1.0, made well formed
pub fn ramp_stops(stops: &[Stop], gamma: Gamma) -> (Vec<Stop>, [f32; 4], [f32; 4]) {
    let mut st = stops.to_vec();
    if gamma == Gamma::Linear {
        for v in &mut st {
            let c = v.c.map(|x| x.clamp(0.0, 1.0));
            v.c = [stop_to_linear(c[0]), stop_to_linear(c[1]), stop_to_linear(c[2]), c[3]];
        }
    }
    well_formed(st)
}

fn stop_to_linear(x: f32) -> f32 {
    if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        x
    } else {
        srgb_to_linear(x)
    }
}

/// a texel from an interpolated color: clamped, premultiplied (B G R A)
pub fn post(c: [f32; 4], gamma: Gamma) -> [u8; 4] {
    let c = c.map(|v| v.clamp(0.0, 1.0));
    let a = c[3];
    match gamma {
        Gamma::Srgb => {
            let ch = |v: f32| rnd_up((v * a) * 255.0);
            [ch(c[2]), ch(c[1]), ch(c[0]), rnd_up(a * 255.0)]
        }
        Gamma::Linear => {
            let a8 = rnd_up(a * 255.0);
            let enc = |v: f32| -> u8 {
                if v <= 0.0 {
                    0
                } else if v >= 1.0 {
                    255
                } else {
                    let i = f64::from(rnd_up_wide(v * 3354.0)) / 3354.0;
                    let s = if i < 0.0031308 { 12.92 * i } else { 1.055 * i.powf(1.0 / 2.4) - 0.055 };
                    (255.0 * s).round().clamp(0.0, 255.0) as u8
                }
            };
            let pm = |ch: u8| -> u8 {
                match a8 {
                    255 => ch,
                    0 => 0,
                    _ => {
                        let t = u32::from(ch) * u32::from(a8) + 128;
                        ((t + (t >> 8)) >> 8) as u8
                    }
                }
            };
            [pm(enc(c[2])), pm(enc(c[1])), pm(enc(c[0])), a8]
        }
    }
}

/// rnd_up without the byte clamp
fn rnd_up_wide(x: f32) -> u32 {
    let r = x.round_ties_even();
    let r = if (r - x).partial_cmp(&-0.5) == Some(std::cmp::Ordering::Equal) { r + 1.0 } else { r };
    r.max(0.0) as u32
}

/// FillGradientSpan: m texels, each the color at its center, or where a stop falls inside it
/// the colors of its pieces weighed by their widths
pub fn fill_span(st: &[Stop], m: u16, gamma: Gamma) -> Vec<[u8; 4]> {
    let mf = f32::from(m);
    let dt = 1.0 / mf;
    let half = dt * 0.5;
    let mut out = Vec::with_capacity(usize::from(m));
    let mut k = 0;
    let mut i = 0;
    while i < m {
        let (prev, next) = (st[k], st[k + 1]);
        let e = (next.pos * mf).floor().clamp(0.0, mf) as u16;
        while i < e {
            let t = ((f32::from(i) * dt + half) - prev.pos) / (next.pos - prev.pos);
            out.push(post(mix(prev.c, next.c, t), gamma));
            i += 1;
        }
        if i >= m {
            break;
        }
        let (lo, hi) = (f32::from(i) * dt, f32::from(i.saturating_add(1)) * dt);
        i += 1;
        let mut acc = [0f32; 4];
        loop {
            let (prev, next) = (st[k], st[k + 1]);
            let a = lo.max(prev.pos);
            let ov = hi.min(next.pos) - a;
            if ov >= 0.0 && ov.abs() >= STOP_EPS {
                let t = ((ov * 0.5 + a) - prev.pos) / (next.pos - prev.pos);
                let c = mix(prev.c, next.c, t);
                let w = ov * mf;
                acc = [0, 1, 2, 3].map(|j| acc[j] + c[j] * w);
            }
            if hi > next.pos {
                if k + 2 >= st.len() {
                    break;
                }
                k += 1;
                if st[k].pos == st[k + 1].pos {
                    if k + 2 >= st.len() {
                        break;
                    }
                    k += 1;
                }
                continue;
            }
            break;
        }
        out.push(post(acc, gamma));
    }
    out
}

impl Ramp {
    /// A degenerate one-texel gradient. Linear clamp mixes its endpoint colors, radial clamp
    /// uses the last stop, and wrap or mirror integrates the entire stop interval.
    fn one_texel(stops: &[Stop], gamma: Gamma, ext: Extend, radial: bool) -> Ramp {
        let (stops, first, last) = ramp_stops(stops, gamma);
        let tex = match ext {
            Extend::Clamp if radial => vec![post(last, gamma)],
            Extend::Clamp => vec![post(mix(first, last, 0.5), gamma)],
            Extend::Wrap | Extend::Mirror => fill_span(&stops, 1, gamma),
        };
        Ramp { horizontal_span: None, vertical_span: None, tex, u: Along::Linear { u: [0.0; 3], round: true }, ext, radial }
    }

    /// A linear gradient from s to e in brush space under the world transform w.
    pub fn linear(w: &M, s: P, e: P, stops: &[Stop], gamma: Gamma, ext: Extend) -> Option<Ramp> {
        if [s.0, s.1, e.0, e.1].into_iter().any(|v| !v.is_finite()) && w.iter().all(|v| v.is_finite()) {
            return Some(Self::one_texel(stops, gamma, ext, false));
        }
        if s.0 - e.0 == 0.0 && s.1 - e.1 == 0.0 {
            return Some(Self::one_texel(stops, gamma, ext, false));
        }
        let p0 = apply(w, s.0, s.1);
        let mut p1 = apply(w, e.0, e.1);
        let q = (s.0 - (e.1 - s.1), (e.0 - s.0) + s.1);
        let p2 = apply(w, q.0, q.1);
        let n = (p2.0 - p0.0, -(p2.1 - p0.1));
        let ln = (n.0 * n.0 + n.1 * n.1).sqrt();
        if ln != 0.0 && ln.is_finite() {
            let k = 1.0 / ln;
            let n = (n.0 * k, n.1 * k);
            let d = (p1.1 - p0.1) * n.0 + (p1.0 - p0.0) * n.1;
            // Keep the transformed endpoint when the squared projection
            // underflows. This preserves the mapped brush direction.
            if d * d != 0.0 {
                p1 = (d * n.1 + p0.0, d * n.0 + p0.1);
            }
        }
        let dist = |a: P, b: P| ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
        let len = if dist(p0, p2) > 0.0 { dist(p0, p1) } else { f32::NAN };
        let cnt = if len.is_nan() {
            1
        } else {
            let fl = len.max(0.0).min(1024.0).floor() as u16;
            match ext {
                Extend::Clamp => fl.saturating_add(2),
                Extend::Wrap | Extend::Mirror => fl.max(1),
            }
        };
        let tn = if cnt >= 1024 { 1024 } else { cnt.next_power_of_two() };
        let (s0, s1) = match ext {
            Extend::Clamp if tn != 1 => (1.0f32, f32::from(tn.saturating_sub(1))),
            Extend::Clamp | Extend::Wrap | Extend::Mirror => (0.0, f32::from(tn)),
        };
        let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
        let l2 = dy * dy + dx * dx;
        // A NaN squared length can come from overflow in the transformed endpoints.
        if l2 == 0.0 || l2.is_nan() {
            return Some(Self::one_texel(stops, gamma, ext, false));
        }
        let k = if ext == Extend::Clamp && tn == 2 {
            // Two end texels use one device pixel of distance per texel.
            1.0 / l2.sqrt()
        } else {
            (s1 - s0) / l2
        };
        let (m11, m21) = (dx * k, dy * k);
        let m31 = if ext == Extend::Clamp && tn == 2 && (dx == 0.0 || dy == 0.0) {
            // With a single device axis, use the realized unit step to place the first texel.
            s0 - (m21 * p0.1 + m11 * p0.0)
        } else {
            s0 - (dy * p0.1 + dx * p0.0) * k
        };
        let r = 1.0 / f32::from(tn);
        let u = Along::Linear { u: [m11 * r, m21 * r, m31 * r], round: false };
        let (st, first, last) = ramp_stops(stops, gamma);
        let tex = match ext {
            Extend::Clamp if tn == 1 => vec![post(mix(first, last, 0.5), gamma)],
            Extend::Clamp => {
                let mut t = vec![post(first, gamma)];
                t.extend(fill_span(&st, tn.saturating_sub(2), gamma));
                t.push(post(last, gamma));
                t
            }
            Extend::Wrap | Extend::Mirror => fill_span(&st, tn, gamma),
        };
        Some(Ramp { horizontal_span: None, vertical_span: None, tex, u, ext, radial: false })
    }

    /// MEASURED (D2D.GRAD.RADIAL, from the clean-room notes; golden d2d-32/-64: grad-* radial,
    /// gradfit-* radial bit for bit): a radial gradient centered at c with radii rx, ry and its
    /// origin offset by o, under the world transform w; None where the mapping has no inverse
    #[allow(clippy::too_many_arguments)]
    pub fn radial(target: &M, brush: Option<&M>, c: P, o: P, rx: f32, ry: f32, stops: &[Stop], gamma: Gamma, ext: Extend) -> Option<Ramp> {
        if rx == 0.0 || ry == 0.0 || [c.0, c.1, o.0, o.1, rx, ry].into_iter().any(|v| !v.is_finite()) {
            return Some(Self::one_texel(stops, gamma, ext, true));
        }
        let w = brush.map_or(*target, |b| mul(b, target));
        let map = |x: f32, y: f32| ((y * w[2] + x * w[0]) + w[4], (y * w[3] + x * w[1]) + w[5]);
        let c0 = map(c.0, c.1);
        let px = map(c.0 + rx, c.1);
        let py = map(c.0, c.1 + ry);
        let focus = (c.0 + o.0, c.1 + o.1);
        let po = map(focus.0, focus.1);
        // A nonfinite ellipse or a NaN in the mapped focus collapses the ramp.
        // An infinite focus can enter the sampler when the ellipse is finite.
        if [c0, px, py].into_iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) || po.0.is_nan() || po.1.is_nan() {
            return Some(Self::one_texel(stops, gamma, ext, true));
        }
        let dist = |a: P, b: P| { let (dx, dy) = (a.0 - b.0, a.1 - b.1); (dx * dx + dy * dy).sqrt() };
        // (maxss: a NaN first gives the second)
        let mx = |a: f32, b: f32| if a > b { a } else { b };
        let len = mx(mx(dist(c0, px), dist(c0, py)), dist(c0, po));
        let sz = if len.is_nan() { 1024.0 } else { len.clamp(0.0, 1024.0) };
        let fl = sz.floor() as u16;
        let cnt = match ext {
            Extend::Clamp => fl.saturating_add(1),
            Extend::Wrap | Extend::Mirror => fl.max(1),
        };
        let tn = cnt.next_power_of_two().min(1024);
        if tn == 1 {
            return Some(Self::one_texel(stops, gamma, ext, true));
        }
        let (st, _, last) = ramp_stops(stops, gamma);
        let (tex, s1) = match ext {
            Extend::Clamp => {
                let mut t = fill_span(&st, tn.saturating_sub(1), gamma);
                t.push(post(last, gamma));
                (t, f32::from(tn.saturating_sub(1)))
            }
            Extend::Wrap | Extend::Mirror => (fill_span(&st, tn, gamma), f32::from(tn)),
        };
        // the rectangle (s0, s0)-(s1, s1) onto the parallelogram at c0, px, py, inverted, over n
        let (l, t, r, b) = (0f32, 0f32, s1, s1);
        let ((x0, y0), (x1, y1), (x2, y2)) = (c0, px, py);
        let (bt, tb, rl, tt, lr, ll) = (b - t, t - b, r - l, t - t, l - r, l - l);
        let tl = t * l;
        let d = ((tb * l) - (rl * t)) + ((b * r) - tl);
        let inv = 1.0 / d;
        let m11 = (((bt * x1) + (tb * x0)) + (tt * x2)) * inv;
        let m12 = (((bt * y1) + (tb * y0)) + (tt * y2)) * inv;
        let m21 = (((ll * x1) + (lr * x0)) + (rl * x2)) * inv;
        let m22 = (((ll * y1) + (lr * y0)) + (rl * y2)) * inv;
        let (brtl, tlbl, tlrt) = ((b * r) - tl, tl - (b * l), tl - (r * t));
        let m31 = (((tlbl * x1) + (brtl * x0)) + (tlrt * x2)) * inv;
        let m32 = (((tlbl * y1) + (brtl * y0)) + (tlrt * y2)) * inv;
        let det = m11 * m22 - m12 * m21;
        let i = 1.0 / det;
        // A collapsed ellipse and any nonfinite reciprocal use the constant ramp.
        if !i.is_finite() {
            return Some(Self::one_texel(stops, gamma, ext, true));
        }
        let k = 1.0 / f32::from(tn);
        let mut m: M = [i * m22, -m12 * i, -m21 * i, i * m11, (m21 * m32 - m22 * m31) * i, (m12 * m31 - m11 * m32) * i];
        // A centered clamped ellipse whose mapped axes follow the device axes
        // uses separate reciprocals for the slopes. Translation still uses the
        // determinant reciprocal.
        if ext == Extend::Clamp && o.0 == 0.0 && o.1 == 0.0 && det.is_finite() {
            if m12 == 0.0 && m21 == 0.0 {
                m[0] = 1.0 / m11;
                m[3] = 1.0 / m22;
            } else if m11 == 0.0 && m22 == 0.0 {
                m[1] = 1.0 / m21;
                m[2] = 1.0 / m12;
            }
        }
        let m = m.map(|v| v * k);
        let h = 0.5 / f32::from(tn);
        let rr = s1 / f32::from(tn);
        let focal = (o.0 != 0.0 || o.1 != 0.0).then(|| {
            // Realize the focus in brush-transformed coordinates. The target
            // transform is part of the matrix that normalizes that point.
            let (x, y) = brush.map_or(focus, |b| apply(b, focus.0, focus.1));
            let ou = apply(&mul(target, &m), x, y);
            let kk = 1.0 - 0.5 / s1.ceil();
            let inside = f64::from(rr * rr) - 1e-6 > f64::from(ou.0 * ou.0 + ou.1 * ou.1);
            Focal { o: ou, ok: (ou.0 * kk, ou.1 * kk), inside }
        });
        // An infinite coefficient in the centered clamp mapping selects the first texel.
        let m = if focal.is_none() && ext == Extend::Clamp && m.iter().any(|v| v.is_infinite()) {
            [0.0; 6]
        } else {
            m
        };
        let [a, b, c, d, _, _] = m;
        // With opposing slopes, the additions can cancel at large intermediate
        // coordinates. At 2^15 the f32 spacing reaches the sampler's 1/256 step.
        let steep_cancellation = a * c < 0.0 && b * d < 0.0
            && a.abs().max(c.abs()) >= RADIAL_FOCAL_LIMIT
            && b.abs().max(d.abs()) >= RADIAL_FOCAL_LIMIT;
        let offset_first = focal.is_none() || steep_cancellation;
        Some(Ramp { horizontal_span: None, vertical_span: None, tex, u: Along::Radial { m, h, r: rr, focal, offset_first }, ext, radial: true })
    }

    fn set_rectangle_span(&mut self, shape: &Geom, world: &M, target: &Target) {
        let Along::Linear { u: [a, b, c], round: true } = self.u else { return };
        if (a == 0.0) == (b == 0.0) || self.tex.len() <= 1 {
            return;
        }
        let Some([shape_left, shape_top, shape_right, shape_bottom]) = shape.rectangle_device_bounds(world) else { return };
        if !shape_left.is_finite() || !shape_top.is_finite() || !shape_right.is_finite() {
            return;
        }
        let first_pixel = |v: f32| pixel_index(f64::from(match target.st.aa {
            Antialias::Aliased => (v - 0.5).ceil(),
            Antialias::PerPrimitive => v.floor(),
        }));
        // The covered part of the backing raster determines the texture span.
        let (backing_left, backing_top, backing_right) = target.stack.iter().fold(
            (0, 0, target.w),
            |(left, top, right), item| {
                let surface = match item {
                    Pushed::Clip { clip, .. } => clip.surface(),
                    Pushed::Layer(layer) => layer.surface,
                };
                (left.max(surface[0]), top.max(surface[1]), right.min(surface[2]))
            },
        );
        let left = first_pixel(shape_left).max(backing_left);
        let top = first_pixel(shape_top).max(backing_top);
        let right = first_pixel(shape_right).min(backing_right);
        if a == 0.0 {
            let start = b * (device_coord(top) + 0.5) + c;
            if top < target.h && start.is_finite() && b.is_finite() {
                self.vertical_span = Some(VerticalRamp { top, start, step: b });
            }
            return;
        }
        if left >= target.w {
            return;
        }
        let n = device_coord(self.tex.len());
        let step = a * n;
        let start = step * (device_coord(left) + 0.5) + (c * n - 0.5);
        let to_fixed = |v: f32| -> Option<i64> {
            let rounded = f64::from(v * 65536.0).round_ties_even();
            (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&rounded).then_some(rounded as i64)
        };
        if let (Some(start), Some(step)) = (to_fixed(start), to_fixed(step)) {
            let Ok(distance) = i64::try_from(target.w - 1 - left) else { return };
            let last = start + step * distance;
            if i32::try_from(last).is_ok() {
                self.horizontal_span = Some(HorizontalRamp::Fixed { left, start, step });
                return;
            }
        }
        if self.ext == Extend::Clamp || left >= right {
            return;
        }
        let (left, right, origin, fractional) = if target.st.aa == Antialias::PerPrimitive {
            let on_pixels = |bounds: &[f32]| bounds.iter().all(|v| v.fract() == 0.0);
            let aligned_clips = target.stack.iter().all(|item| match item {
                Pushed::Clip { clip, .. } => clip.aa == Antialias::Aliased || on_pixels(&clip.r),
                Pushed::Layer(_) => false,
            });
            let fractional = !on_pixels(&[shape_left, shape_right]);
            // In a single group, fractional row coverage scales the color from the
            // same horizontal samples as a fully covered row.
            let single_group = right - left <= HorizontalRamp::LANES
                && left / HorizontalRamp::BAND_COLUMNS == (right - 1) / HorizontalRamp::BAND_COLUMNS;
            if !shape_bottom.is_finite() || !aligned_clips
                || (!on_pixels(&[shape_top, shape_bottom]) && (fractional || !single_group))
            {
                return;
            }
            // Eight horizontal samples per pixel, using the same edge tie as
            // the antialiased scan converter. The visible fringe sets the phase
            // and only fully covered pixels form the wide sampling run.
            let sample_edge = |v: f32| (v * 8.0 - 0.5).ceil() * 0.125;
            let sample_left = sample_edge(shape_left);
            let sample_right = sample_edge(shape_right);
            let first_full = pixel_index(f64::from(sample_left.ceil())).max(backing_left);
            let past_full = pixel_index(f64::from(sample_right.floor())).min(backing_right);
            let origin = pixel_index(f64::from(sample_left.floor())).max(backing_left);
            (first_full, past_full, origin, fractional)
        } else {
            (left, right, left, false)
        };
        if left >= right {
            return;
        }
        let texel_bias = c * n - 0.5;
        let start = step * (device_coord(left) + 0.5) + texel_bias;
        let last = step * (device_coord(right) - 0.5) + texel_bias;
        let outside_fixed = |first: f32, last: f32| (first >= 32768.0 && last >= 32768.0)
            || (first < -32768.0 && last < -32768.0);
        let u = a * (device_coord(origin) + 0.5) + c;
        // The fractional run also tests the unshifted texture positions at
        // its phase origin and its last fully covered pixel.
        let last_full = a * (device_coord(right.saturating_sub(1)) + 0.5) + c;
        if start.is_finite() && last.is_finite() && outside_fixed(start, last)
            && (!fractional || outside_fixed(u * n, last_full * n))
        {
            self.horizontal_span = Some(HorizontalRamp::Wide { left, right, origin, start: u, step: a, extend: self.ext });
        }
    }

    /// the color at pixel (x, y): u at its center; linear: texel position u n - 1/2, the
    /// fraction and interpolated byte rounded for axis-aligned rectangles, floored otherwise.
    /// Radial gradients always floor the weight and interpolated byte in the WARP sampler.
    fn at(&self, x: usize, y: usize, opacity: f32) -> [u8; 4] {
        let full_opacity = opacity.to_bits() == 1.0f32.to_bits();
        if self.tex.len() == 1 && !full_opacity {
            let pixel = self.tex.first().copied().unwrap_or_default();
            if !self.radial && matches!(self.u, Along::Linear { round: true, .. }) {
                return scale_by(pixel, u32::from(rounded_byte(opacity * 255.0)));
            }
            return pixel.map(|c| rounded_byte((f32::from(c) / 255.0) * opacity * 255.0));
        }
        let (cx, cy) = device_pixel_center(x, y);
        let n = self.tex.len();
        let (u, round) = match &self.u {
            Along::Linear { u, round } => {
                let [a, b, c] = *u;
                // The general sampler contracts the negative single-axis step with the offset.
                let short_clamp = !round && self.ext == Extend::Clamp && n == 2;
                let sample = if short_clamp && a < 0.0 && b == 0.0 {
                    a.mul_add(cx, c)
                } else if short_clamp && b < 0.0 && a == 0.0 {
                    b.mul_add(cy, c)
                } else {
                    (a * cx + b * cy) + c
                };
                (sample, *round)
            }
            Along::Radial { m, h, r, focal, offset_first } => {
                let [a, b, c, d, tx, ty] = *m;
                let (px, py) = if *offset_first {
                    (a * cx + (c * cy + tx), b * cx + (d * cy + ty))
                } else {
                    ((a * cx + c * cy) + tx, (b * cx + d * cy) + ty)
                };
                let (h, r) = (*h, *r);
                let u = match focal {
                    None => (px * px + py * py).sqrt().max(h),
                    Some(f) => {
                        let (ou, ov) = f.o;
                        let (dx, dy) = (px - ou, py - ov);
                        let t = dx * ov + dy * -ou;
                        let cr = t * t;
                        let dd = dx * dx + dy * dy;
                        let disc = (r * r) * dd - cr;
                        let num = r * dd + r * dd;
                        let den = (4.0 * disc).sqrt() - ((ou * dx + ou * dx) + (ov * dy + ov * dy));
                        let u = num / den;
                        let (ex, ey) = (px - f.ok.0, py - f.ok.1);
                        let near = ex * ex + ey * ey < h * h;
                        let w = if u > RADIAL_FOCAL_LIMIT { 1.0 } else { u };
                        let alt = if u < 0.0 && !f.inside { 1.0 - h } else { h };
                        let mut u = if u < h { alt } else { w };
                        if disc < 0.0 {
                            u = 1.0 - h;
                        }
                        if near {
                            u = h;
                        }
                        u
                    }
                };
                let p = u * n as f32 - 0.5;
                let fixed = (p * 256.0).floor();
                // A signed 24.8 coordinate at or above 2^31 addresses texel zero
                // for both periodic modes. Clamp addresses the endpoint.
                let periodic_limit = f32::from_bits(0x4f00_0000);
                let q = if self.ext != Extend::Clamp && fixed >= periodic_limit { 0 } else { ramp_index(fixed) };
                let (i, w) = fixed_ramp_sample(q);
                let (c0, c1) = (self.tex[self.ext.index(i, n)], self.tex[self.ext.index(i + 1, n)]);
                let ([b0, g0, r0, a0], [b1, g1, r1, a1]) = (c0, c1);
                return [(b0, b1), (g0, g1), (r0, r1), (a0, a1)].map(|(lo, hi)| {
                    let sample = u32::from(lo) * (256 - w) + u32::from(hi) * w;
                    if full_opacity {
                        u8::try_from(sample >> 8).unwrap_or_default()
                    } else {
                        // Preserve seven fraction bits, then apply opacity to the
                        // normalized channel before converting it back to a byte.
                        gradient_sample_with_opacity(sample, opacity)
                    }
                });
            }
        };
        let p = u * n as f32 - 0.5;
        let (fraction_bias, channel_bias) = if round { (0.5, 128) } else { (0.0, 0) };
        let sample = self.horizontal_span.as_ref().and_then(|span| span.sample(x, n));
        let (i, w) = if let Some(sample) = sample {
            sample
        } else if let Some(span) = self.vertical_span.as_ref().filter(|span| y >= span.top) {
            span.sample(y, n)
        } else {
            ramp_texel(p, fraction_bias)
        };
        let (c0, c1) = (self.tex[self.ext.index(i, n)], self.tex[self.ext.index(i.saturating_add(1), n)]);
        let pixel = [0, 1, 2, 3].map(|k| {
            let sample = u32::from(c0[k]) * (256 - w) + u32::from(c1[k]) * w;
            if !full_opacity && !round {
                gradient_sample_with_opacity(sample, opacity)
            } else {
                u8::try_from((sample + channel_bias) >> 8).unwrap_or_default()
            }
        });
        if round && !full_opacity { scale_by(pixel, u32::from(rounded_byte(opacity * 255.0))) } else { pixel }
    }
}

fn gradient_sample_with_opacity(sample: u32, opacity: f32) -> u8 {
    let sample = u16::try_from(sample >> 1).unwrap_or_default();
    let normalized = f32::from(sample) / (128.0 * 255.0);
    rounded_byte((normalized * opacity) * 255.0)
}

/// a byte scaled by k / 255 rounded
fn scale_by(p: [u8; 4], k: u32) -> [u8; 4] {
    p.map(|b| ((u32::from(b) * k + 127) / 255) as u8)
}

/// WARP's byte product, x f / 255 as (t + (t >> 8) + 128) >> 8 with t = x f (warp-blend notes)
pub fn mul8(p: [u8; 4], k: u32) -> [u8; 4] {
    p.map(|b| {
        let t = u32::from(b) * k;
        ((t + (t >> 8) + 128) >> 8) as u8
    })
}

impl Paint<'_> {
    /// MEASURED (D2D.BITMAP.NEAREST, D2D.BITMAP.LINEAR, D2D.BBRUSH): the color at pixel (x, y)
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        match *self {
            Paint::Solid(c) => c,
            Paint::Bitmap { bmp, place, ext, interp, opacity } => texel_at(bmp, place, ext, interp, opacity, x, y),
            Paint::OpacityMask { bmp, map, color } => {
                let mask = opacity_mask_sample(bmp, map, x, y);
                opacity_mask_color(color, mask)
            }
            Paint::Ramp(r, opacity) => r.at(x, y, opacity),
        }
    }
}

// Backing dimensions are at most 2^23 and ramp tables are smaller still.
fn device_coord(index: usize) -> f32 {
    single(f64::from(u32::try_from(index).unwrap_or(u32::MAX)))
}

fn ramp_index(position: f32) -> i64 {
    position as i64
}

fn fixed_ramp_sample(position: i64) -> (i64, u32) {
    let [fraction, ..] = position.to_le_bytes();
    (position >> 8, u32::from(fraction))
}

fn ramp_texel(position: f32, fraction_bias: f32) -> (i64, u32) {
    let whole = position.floor();
    (ramp_index(whole), ((position - whole) * 256.0 + fraction_bias).floor() as u32)
}

/// Device pixels are sampled at their centers in the single-precision transform.
fn device_pixel_center(x: usize, y: usize) -> P {
    (device_coord(x) + 0.5, device_coord(y) + 0.5)
}

// Interpolating equal alpha at both taps is independent of the weight.
fn opacity_mask_ignores_x(bmp: &Bitmap) -> bool {
    bmp.px.chunks_exact(bmp.w).all(|row| row.iter().all(|pixel| pixel[3] == row[0][3]))
}

fn opacity_mask_ignores_y(bmp: &Bitmap) -> bool {
    let mut rows = bmp.px.chunks_exact(bmp.w);
    let first = rows.next().unwrap_or_default();
    rows.all(|row| row.iter().zip(first).all(|(a, b)| a[3] == b[3]))
}

/// Include a pixel beyond each rounded edge for aliased rasterization.
fn opacity_mask_visible_axis(low: f32, high: f32, extent: u16) -> std::ops::Range<i32> {
    if !low.is_finite() || !high.is_finite() {
        return 0..i32::from(extent);
    }
    let limit = f32::from(extent);
    let first = (low.floor() - 1.0).clamp(0.0, limit) as i32;
    let end = (high.ceil() + 1.0).clamp(0.0, limit) as i32;
    first..end
}

/// Distance of the visible affine pixel-center samples from the interpolation weight boundaries.
fn opacity_mask_phase_clear(
    matrix: M, origin_bound: [f64; 2], target: [usize; 2], visible: &[std::ops::Range<i32>; 2],
    rounding: [bool; 2], bmp: &Bitmap,
) -> bool {
    let fixed = |v: f32, scale: f32, bound: f32| {
        let scaled = v * scale;
        (v.abs() <= bound && scaled.fract() == 0.0).then_some(scaled as i32)
    };
    let [a, b, c, d, tx, ty] = matrix;
    let [Some(a), Some(b), Some(c), Some(d), Some(tx), Some(ty)] = [
        fixed(a, 128.0, 32.0), fixed(b, 128.0, 32.0),
        fixed(c, 128.0, 32.0), fixed(d, 128.0, 32.0),
        fixed(tx, 32768.0, 512.0), fixed(ty, 32768.0, 512.0),
    ] else { return false };
    // The bounded coefficients fit in 13 signed bits plus the positive endpoint.
    // Their pairwise products and the determinant all fit in i32.
    let ad = a.wrapping_mul(d);
    let bc = b.wrapping_mul(c);
    let determinant = ad.wrapping_sub(bc).abs();
    let [Ok(w), Ok(h)] = target.map(u16::try_from) else { return false };
    if determinant == 0 {
        return false;
    }
    let gcd = |mut a: i32, mut b: i32| {
        while b != 0 {
            (a, b) = (b, a.rem_euclid(b));
        }
        a
    };
    let [visible_x, visible_y] = visible;
    let [x, y] = origin_bound;
    let denominator = f64::from(determinant);
    let condition = (f64::from(ad.abs()) + f64::from(bc.abs())) / denominator;
    let between = |dx: i32, dy: i32, round| {
        let (weight_steps, lattice_multiplier, period, boundary) = if round {
            (512, 2, determinant.wrapping_mul(2), determinant)
        } else {
            (256, 1, determinant, 0)
        };
        let step = 128_i32.wrapping_mul(weight_steps);
        // Evaluate the inverse at (1/2, 1/2), using the translation's fixed-point units.
        // The half-texel shift is a whole number of weight steps and leaves the residue unchanged.
        let origin_term = |s: i32, t: i32| i64::from(s).wrapping_mul(i64::from(16384_i32.wrapping_sub(t)));
        let numerator = origin_term(dx, tx).wrapping_add(origin_term(dy, ty)).wrapping_mul(lattice_multiplier);
        // Moving one pixel adds step*dx or step*dy to the numerator. All pixel
        // centers therefore share this residue up to a multiple of the lattice spacing.
        // For nearest rounding only odd half-weights are boundaries.
        let step_x = step.wrapping_mul(dx);
        let step_y = step.wrapping_mul(dy);
        let spacing = gcd(gcd(period, step_x.abs()), step_y.abs());
        // Allow for binary32 inversion, translation composition and shader evaluation.
        // Use magnitudes before cancellation, including the terms in the determinant.
        let extent = 128.0 * (f64::from(dx.abs()) * (f64::from(w) + x) + f64::from(dy.abs()) * (f64::from(h) + y))
            / denominator;
        let error = 32.0 * f64::from(f32::EPSILON) * (1.0 + extent * condition);
        let origin = numerator.wrapping_sub(i64::from(boundary));
        let clear = |value: i64, modulus: i32| {
            let residue = value.rem_euclid(i64::from(modulus));
            let margin = residue.min(i64::from(modulus).wrapping_sub(residue)) as f64 / (denominator * f64::from(weight_steps));
            margin > error
        };
        // If the full lattice can approach a boundary, check only the bounded set of
        // pixels the destination could cover. Row and column numbers fit in u16.
        clear(origin, spacing) || visible_y.clone().all(|y| {
            let row = origin.wrapping_add(i64::from(y).wrapping_mul(i64::from(step_y)));
            visible_x.clone().all(|x| {
                let value = row.wrapping_add(i64::from(x).wrapping_mul(i64::from(step_x)));
                clear(value, period)
            })
        })
    };
    let [round_x, round_y] = rounding;
    (between(d, c.wrapping_neg(), round_x) || opacity_mask_ignores_x(bmp))
        && (between(b.wrapping_neg(), a, round_y) || opacity_mask_ignores_y(bmp))
}

// The sampler keeps seven fractional bits in its filtered alpha.
const OPACITY_MASK_FILTER_MAX: f32 = 128.0 * 255.0;

// Both weights are in 0..=256 and sum to 256.
fn interpolate_mask_weights(first: u32, second: u32, weight: u32) -> u32 {
    first.wrapping_mul(256_u32.wrapping_sub(weight))
        .wrapping_add(second.wrapping_mul(weight))
}

fn opacity_mask_color(color: [i64; 4], mask: f32) -> [u8; 4] {
    let [r, g, b, a] = color.map(normalized_brush_byte);
    // WARP modulates the premultiplied brush before converting to bytes.
    let channel = |value| rounded_byte(((value * a) * mask) * 255.0);
    [channel(b), channel(g), channel(r), rounded_byte((a * mask) * 255.0)]
}

/// Bound the filtered alpha and check that the resulting color or composited A8 byte is fixed.
fn opacity_mask_color_clear(bmp: &Bitmap, color: [i64; 4], background: Option<f32>, sample: [f64; 2], margin: [f64; 2]) -> bool {
    if !sample.into_iter().all(f64::is_finite) || margin.into_iter().any(|value| value >= 1.0) {
        return false;
    }
    let last_x = bmp.w.saturating_sub(1);
    let last_y = bmp.h.saturating_sub(1);
    let positions = |sample: f64, margin: f64, last_texel: usize| {
        let limit = last_texel.saturating_mul(256);
        // Floor and ceil include both truncation and rounding to nearest.
        let low = pixel_index(((sample - margin - 0.5) * 256.0).floor()).min(limit);
        let high = pixel_index(((sample + margin - 0.5) * 256.0).ceil()).min(limit);
        // Extrema occur at interval endpoints or at texel centers,
        // since the interpolation is monotone between centers.
        let first_center = (low | 255).saturating_add(1);
        [low, high].into_iter().chain((first_center..high).step_by(256))
    };
    let [u, v] = sample;
    let [mu, mv] = margin;
    let xs = positions(u, mu, last_x);
    let ys = positions(v, mv, last_y);
    let alpha = |x: usize, y: usize| u32::from(bmp.px[y.wrapping_mul(bmp.w).wrapping_add(x)][3]);
    let column_bounds = |x| {
        ys.clone().map(|q| {
            let top = q >> 8;
            let fy = (q & 255) as u32;
            let bottom = top.saturating_add(1).min(last_y);
            interpolate_mask_weights(alpha(x, top), alpha(x, bottom), fy) >> 1
        }).fold((u32::MAX, 0), |(low, high), value| (low.min(value), high.max(value)))
    };
    // Bound each column independently. Horizontal interpolation has
    // nonnegative weights, so these bounds also enclose every pair of columns.
    let (low, high) = xs.fold((u32::MAX, 0), |(low, high), q| {
        let left = q >> 8;
        let fx = (q & 255) as u32;
        let (left_low, left_high) = column_bounds(left);
        let (right_low, right_high) = column_bounds(left.saturating_add(1).min(last_x));
        (low.min(interpolate_mask_weights(left_low, right_low, fx) >> 8),
            high.max(interpolate_mask_weights(left_high, right_high, fx) >> 8))
    });
    let low = low as f32 / OPACITY_MASK_FILTER_MAX;
    let high = high as f32 / OPACITY_MASK_FILTER_MAX;
    if let Some(background) = background {
        let a = normalized_brush_byte(color[3]);
        let alpha_low = a * low;
        let alpha_high = a * high;
        // A8 rounds only after blending. Bound the two terms independently,
        // since rounding prevents assuming the sum is monotone in alpha.
        let lower = alpha_low + background * (1.0 - alpha_high);
        let upper = alpha_high + background * (1.0 - alpha_low);
        if rounded_byte(lower * 255.0) == rounded_byte(upper * 255.0) {
            return true;
        }
        // In real arithmetic the blend is monotone in the incoming alpha.
        // The subtract, multiply and add in the binary32 blend each round
        // by at most EPSILON on this range. Keep one further EPSILON for
        // evaluating the real-arithmetic bound in binary64.
        let blend = |alpha: f32| {
            let alpha = f64::from(alpha);
            alpha + f64::from(background) * (1.0 - alpha)
        };
        let error = 4.0 * f64::from(f32::EPSILON);
        let lower = single(blend(alpha_low) - error);
        let upper = single(blend(alpha_high) + error);
        rounded_byte(lower * 255.0) == rounded_byte(upper * 255.0)
    } else {
        opacity_mask_color(color, low) == opacity_mask_color(color, high)
    }
}

/// Check the weight boundaries directly when the composed matrix is off the fixed-point grid.
fn opacity_mask_affine_ratio_clear(
    matrix: M, origin_bound: [f64; 2], target: &Target, visible: &[std::ops::Range<i32>; 2],
    rounding: [bool; 2], bmp: &Bitmap, color: Option<[i64; 4]>,
) -> bool {
    let [a, b, c, d, tx, ty] = matrix.map(f64::from);
    if ![a, b, c, d].into_iter().all(|v| (-32.0..=32.0).contains(&v))
        || ![tx, ty].into_iter().all(|v| (-512.0..=512.0).contains(&v))
    {
        return false;
    }
    let [Ok(w), Ok(h)] = [target.w, target.h].map(u16::try_from) else { return false };
    let det = a * d - b * c;
    let condition = ((a * d).abs() + (b * c).abs()) / det.abs();
    if !condition.is_finite() || condition > 8.0 {
        return false;
    }
    let [xs, ys] = visible;
    let margin = |dx: f64, dy: f64| {
        let extent = (dx.abs() * (f64::from(w) + origin_bound[0])
            + dy.abs() * (f64::from(h) + origin_bound[1])) / det.abs();
        64.0 * f64::from(f32::EPSILON) * (1.0 + extent * condition)
    };
    let clear = |sample: f64, margin: f64, size: f32, round| {
        // The half-texel shift is a whole number of weight steps.
        let boundary = if round { 0.5 } else { 0.0 };
        let first_edge = 0.5 + (1.0 - boundary) / 256.0;
        let last_edge = f64::from(size) - 0.5 - boundary / 256.0;
        if sample + margin < first_edge || sample - margin > last_edge {
            return true;
        }
        let weight = sample * 256.0 - boundary;
        (weight - weight.round()).abs() > 256.0 * margin
    };
    let mu = margin(d, -c);
    let mv = margin(-b, a);
    let equal_taps = |u: f64, v: f64, vary_x| {
        // A varying weight is immaterial if the two taps have the same
        // alpha at every reachable row or column of the other axis.
        if mu >= 1.0 || mv >= 1.0 || !u.is_finite() || !v.is_finite() {
            return false;
        }
        let taps = |sample: f64, margin: f64, limit: usize| {
            let last = limit.saturating_sub(1);
            let first = pixel_index((sample - margin - 0.5).floor()).min(last);
            let end = pixel_index((sample + margin - 0.5).floor() + 1.0).min(last);
            first..=end
        };
        let xx = taps(u, mu, bmp.w);
        let yy = taps(v, mv, bmp.h);
        let (along, across) = if vary_x { (xx, yy) } else { (yy, xx) };
        across.into_iter().all(|j| {
            let alpha = |i| {
                let (x, y) = if vary_x { (i, j) } else { (j, i) };
                bmp.px.get(y.checked_mul(bmp.w)?.checked_add(x)?).map(|p| p[3])
            };
            let Some(first) = alpha(*along.start()) else { return false };
            along.clone().all(|i| alpha(i) == Some(first))
        })
    };
    let [round_x, round_y] = rounding;
    let [width, height] = bmp.pixel_size();
    let ignores_x = opacity_mask_ignores_x(bmp);
    let ignores_y = opacity_mask_ignores_y(bmp);
    ys.clone().all(|y| xs.clone().all(|x| {
        let cx = f64::from(x) + 0.5 - tx;
        let cy = f64::from(y) + 0.5 - ty;
        let u = (d * cx - c * cy) / det;
        let v = (-b * cx + a * cy) / det;
        ((ignores_x || clear(u, mu, width, round_x) || equal_taps(u, v, true))
            && (ignores_y || clear(v, mv, height, round_y) || equal_taps(u, v, false)))
            || color.is_some_and(|color| {
                let background = if target.alpha_only {
                    let index = (y as usize).wrapping_mul(target.w).wrapping_add(x as usize);
                    let Some(pixel) = target.px.get(index) else { return false };
                    Some(f32::from(pixel[3]) / 255.0)
                } else {
                    None
                };
                opacity_mask_color_clear(bmp, color, background, [u, v], [mu, mv])
            })
    }))
}

/// Whether each sampler axis rounds the quantized weight to nearest.
fn opacity_mask_weight_rounding(bmp: &Bitmap) -> [bool; 2] {
    let row_dwords = if bmp.alpha_only { bmp.w.div_ceil(4) } else { bmp.w };
    [!bmp.w.is_power_of_two(), !row_dwords.is_power_of_two() || !bmp.h.is_power_of_two()]
}

// WARP reconstructs the normalized texture gradients from the mapped
// origin and unit vectors. The two f32 roundings here matter even with
// a pure translation (d2dlimits opacity-mask-filtered-quarter-stripe-*).
fn opacity_mask_basis(src: [f32; 4], dst: [f32; 4], world: &M, [w, h]: [f32; 2]) -> Option<M> {
    // Clipping to a bitmap DIP extent can leave a non-dyadic edge.
    // Solve in binary64 and round each final coefficient just once.
    let axis = |l, r, x, y| {
        let [l, r, x, y] = [l, r, x, y].map(f64::from);
        (single((y - x) / (r - l)), single((x * r - y * l) / (r - l)))
    };
    let (sx, tx) = axis(src[0], src[2], dst[0], dst[2]);
    let (sy, ty) = axis(src[1], src[3], dst[1], dst[3]);
    // Normalize only after the world transform has applied the target DPI.
    let [a, b, c, d, x, y] = mul(&[sx, 0.0, 0.0, sy, tx, ty], world);
    let [a, b, c, d, x, y] = inverse_matrix(&[w * a, w * b, h * c, h * d, x, y])?;
    // The walker coefficients are the plane-equation fit over the triangle's
    // vertex attributes (WARP's SetupTriangleAttrSSE): the vertices evaluate at
    // unit positions with the sampler's accumulation order — (a*x + c*y) + t —
    // and the y coefficient is the difference of the two attribute deltas, so
    // its cancellation deviates further than the x coefficient's single
    // subtraction (measured bit-exact against the captured attribute values).
    let fit = |p: f32, q: f32, t: f32| {
        let dv10 = (p + t) - t;
        let dv20 = ((p + q) + t) - t;
        (dv10, dv20 - dv10)
    };
    let (na, nc) = fit(a, c, x);
    let (nb, nd) = fit(b, d, y);
    Some([na, nb, nc, nd, x, y])
}

fn opacity_mask_sample(bmp: &Bitmap, map: MaskMap, x: usize, y: usize) -> f32 {
    if bmp.alpha == BitmapAlpha::Ignore {
        return 1.0;
    }
    let (u, v) = match map {
        MaskMap::Texels(inverse) => {
            let [a, b, c, d, tx, ty] = inverse.map(f64::from);
            let (x, y) = (x as f64, y as f64);
            (single(a * x + c * y + tx - 0.5), single(b * x + d * y + ty - 0.5))
        }
        MaskMap::NormalizedAligned(inverse) => {
            let (cx, cy) = device_pixel_center(x, y);
            let (u, v) = apply(&inverse, cx, cy);
            // Round to f32 in texels before shifting to the texel centers.
            let [w, h] = bmp.pixel_size();
            (u * w - 0.5, v * h - 0.5)
        }
        MaskMap::NormalizedFilteredV([a, b, c, d, tx, ty], [xa, ya, u0, v0]) => {
            let _ = (xa, ya, u0, v0);
            // WARP's scan conversion walks the attributes incrementally: the row walker
            // carries the y coefficient and translation from the target origin down the
            // scanlines, each scanline start adds the half-step x contribution, and the
            // x walker accumulates the coefficient per pixel on the full coordinate
            // (d2dlimits opacity-mask-filtered-nearest sweep: rows split below their
            // ties uniformly and the column spacing matches the accumulation noise).
            let mut rowu = 0.5 * c + tx;
            let mut rowv = 0.5 * d + ty;
            for _ in 0..(y as i64) {
                rowu += c;
                rowv += d;
            }
            let mut u = rowu + 0.5 * a;
            let mut v = rowv + 0.5 * b;
            for _ in 0..(x as i64) {
                u += a;
                v += b;
            }
            let [w, h] = bmp.pixel_size();
            (u * w - 0.5, v * h - 0.5)
        }
    };
    // The sampler uses eight fractional bits. It selects vertical rounding from
    // the height and the row width in bytes, rounded up to a multiple of four.
    let position = |coord: f32, round: bool| {
        // The sampler converts the whole scaled texel coordinate in one fixed-point
        // quantization — texel = fixed sar 8, weight = fixed and 255 — matching the
        // cvtps2dq extraction of the WARP shader (nearest-even for the round variant,
        // truncation for the floor variant).
        let scaled = coord * 256.0;
        let fixed = if round { scaled.round_ties_even() } else { scaled.floor() } as i64;
        ((fixed >> 8) as i64, (fixed & 0xff) as u32)
    };
    let [round_x, round_y] = opacity_mask_weight_rounding(bmp);
    let (i, fx) = position(u, round_x);
    let (j, fy) = position(v, round_y);
    let alpha = |x, y| {
        let x = Extend::Clamp.index(x, bmp.w);
        let y = Extend::Clamp.index(y, bmp.h);
        u32::from(bmp.px[y * bmp.w + x][3])
    };
    // The vertical pass keeps seven fractional bits. The horizontal pass
    // truncates back to that precision before the sample modulates the brush.
    let col = |x| interpolate_mask_weights(alpha(x, j), alpha(x, j.saturating_add(1)), fy) >> 1;
    let filtered = interpolate_mask_weights(col(i), col(i.saturating_add(1)), fx) >> 8;
    filtered as f32 / OPACITY_MASK_FILTER_MAX
}

fn texel_at(bmp: &Bitmap, place: Place, ext: (Extend, Extend), interp: Interp, opacity: f32, x: usize, y: usize) -> [u8; 4] {
    {
        let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
        // (MEASURED, bbrush-7 against bbrushx-7: an axis aligned mapping lerps down the
        // columns first, a mapping that mixes x into v or y into u lerps along the rows first)
        let order = match place {
            Place::Rect { .. } => Lerp::ColumnsFirst,
            // (MEASURED, bbrushfit-xf1: a world transform that shears, neither keeping nor
            // swapping the axes, weighs the four texels at once)
            Place::Brush { world, .. } if (world[1] != 0.0 || world[2] != 0.0) && (world[0] != 0.0 || world[3] != 0.0) => Lerp::Weighed,
            Place::Brush { m, .. } if m[1] == 0.0 && m[2] == 0.0 => Lerp::ColumnsFirst,
            Place::Brush { .. } => Lerp::RowsFirst,
        };
        let floor_u = order == Lerp::Weighed && bmp.w.is_power_of_two();
        let floor_v = floor_u && bmp.h.is_power_of_two();
        let (u, v) = match place {
            Place::Rect { dst, src } => {
                let [dl, dt, dr, db] = dst.map(f64::from);
                let [sl, st, sr, sb] = src.map(f64::from);
                (sl + (cx - dl) * (sr - sl) / (dr - dl), st + (cy - dt) * (sb - st) / (db - dt))
            }
            Place::Brush { m, .. } => {
                // The power-of-two width selects the f32 inverse setup for weighted linear sampling.
                let uv = if interp == Interp::Linear && floor_u {
                    inverse_matrix(&m).map(|inverse| apply(&inverse, single(cx), single(cy)))
                        .filter(|(u, v)| u.is_finite() && v.is_finite())
                } else {
                    None
                };
                uv.map(|(u, v)| (f64::from(u), f64::from(v))).unwrap_or_else(|| {
                    let m = m.map(f64::from);
                    let det = m[0] * m[3] - m[1] * m[2];
                    let (px, py) = (cx - m[4], cy - m[5]);
                    ((m[3] * px - m[2] * py) / det, (-m[1] * px + m[0] * py) / det)
                })
            }
        };
        let texel = |i: i64, j: i64| {
            let mut pixel = bmp.px[ext.1.index(j, bmp.h) * bmp.w + ext.0.index(i, bmp.w)];
            if bmp.alpha == BitmapAlpha::Ignore {
                pixel[3] = 255;
            }
            pixel
        };
        // Mixed-axis draws scale the normalized sample before conversion to bytes.
        let weighed_opacity = order == Lerp::Weighed && opacity < 1.0;
        let apply_opacity = |sample| rounded_byte((sample * opacity) * 255.0);
        if weighed_opacity {
            hit(clause::D2D_BITMAP_OPACITY);
        }
        let c = match interp {
            Interp::Nearest => {
                let c = texel(u.floor() as i64, v.floor() as i64);
                if weighed_opacity {
                    return c.map(|b| apply_opacity(f32::from(b) / 255.0));
                }
                c
            }
            Interp::Linear => {
                let (u, v) = (u - 0.5, v - 0.5);
                let (mut i, mut j) = (u.floor() as i64, v.floor() as i64);
                let fraction = |v: f64, floor| {
                    let bias = if floor { 0.0 } else { 0.5 };
                    ((v - v.floor()) * 256.0 + bias).floor() as u32
                };
                let (mut fu, mut fv) = (fraction(u, floor_u), fraction(v, floor_v));
                if fu == 256 {
                    fu = 0;
                    i += 1;
                }
                if fv == 256 {
                    fv = 0;
                    j += 1;
                }
                let lerp = |a: u32, b: u32, f: u32| (a * (256 - f) + b * f + 128) / 256;
                let (a, b, c, d) = (texel(i, j), texel(i + 1, j), texel(i, j + 1), texel(i + 1, j + 1));
                std::array::from_fn(|k| {
                    let (a, b, c, d) = (u32::from(a[k]), u32::from(b[k]), u32::from(c[k]), u32::from(d[k]));
                    match order {
                        Lerp::ColumnsFirst => lerp(lerp(a, c, fv), lerp(b, d, fv), fu) as u8,
                        Lerp::RowsFirst => lerp(lerp(a, b, fu), lerp(c, d, fu), fv) as u8,
                        Lerp::Weighed => {
                            let sample = ((a * (256 - fv) + c * fv) >> 1) * (256 - fu)
                                + ((b * (256 - fv) + d * fv) >> 1) * fu;
                            if weighed_opacity {
                                // Retain seven fraction bits through opacity scaling.
                                let sample = u16::try_from(sample >> 8).unwrap_or_default();
                                apply_opacity(f32::from(sample) / (128.0 * 255.0))
                            } else {
                                (sample >> 15) as u8
                            }
                        }
                    }
                })
            }
        };
        let opacity = u32::from(rounded_byte(opacity * 255.0));
        if weighed_opacity || opacity == 255 {
            c
        } else {
            hit(clause::D2D_BITMAP_OPACITY);
            scale_by(c, opacity)
        }
    }
}

pub const D2DERR_POP_CALL_DID_NOT_MATCH_PUSH: u32 = 0x8899_0014;
pub const D2DERR_PUSH_POP_UNBALANCED: u32 = 0x8899_0016;
const D2DERR_RENDER_TARGET_HAS_LAYER_OR_CLIPRECT: u32 = 0x8899_0017;
const D2DERR_EXCEEDS_MAX_BITMAP_SIZE: u32 = 0x8899_001d;
pub const D2DERR_LAYER_ALREADY_IN_USE: u32 = 0x8899_0013;

/// D2D1_ANTIALIAS_MODE
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Antialias {
    PerPrimitive,
    Aliased,
}

impl Antialias {
    fn parse(t: &str) -> Option<Self> {
        match t {
            "per" => Some(Self::PerPrimitive),
            "aliased" => Some(Self::Aliased),
            _ => None,
        }
    }
    /// the enum's value
    fn code(self) -> u32 {
        match self {
            Self::PerPrimitive => 0,
            Self::Aliased => 1,
        }
    }
}

/// what a drawing state block saves and restores
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DrawState {
    pub m: M,
    pub aa: Antialias,
    pub tags: (u64, u64),
}

/// a new target's state, and a never saved block's
pub const FRESH: DrawState = DrawState { m: IDENTITY, aa: Antialias::PerPrimitive, tags: (0, 0) };

const MAX_BITMAP_SIZE: u32 = 8_388_608;
// The rasterizer materializes the full surface and snapshots it for clips and layers.
const MAX_MODELED_COMPATIBLE_PIXELS: usize = 1_048_576;

fn render_target_info([w, h]: [u32; 2], [dpi_x, dpi_y]: [f32; 2], format: u32, alpha: BitmapAlpha, state: DrawState) -> String {
    let (width, height) = (w as f32 * 96.0 / dpi_x, h as f32 * 96.0 / dpi_y);
    format!("info size {} {} px {w} {h} dpi {} {} max {MAX_BITMAP_SIZE} fmt {format} {} aa {} xform {} tags {} {}",
        hex(width), hex(height), hex(dpi_x), hex(dpi_y), alpha as u32,
        state.aa.code(), mhex(&state.m), state.tags.0, state.tags.1)
}

fn compatible_target_size(
    parent: &Target, desired_dips: Option<[f32; 2]>, desired_pixels: Option<[u32; 2]>,
) -> Result<([u32; 2], [f32; 2]), u32> {
    let parent_dpi = [parent.dpi.0, parent.dpi.1];
    let pixels = if let Some(pixels) = desired_pixels {
        pixels
    } else if let Some([width, height]) = desired_dips {
        // Round the f32 product before dividing and rounding up to whole pixels.
        let rounded = [(width * parent_dpi[0] / 96.0).ceil(), (height * parent_dpi[1] / 96.0).ceil()];
        if rounded.iter().any(|value| !(0.0..=MAX_BITMAP_SIZE as f32).contains(value)) {
            return Err(D2DERR_EXCEEDS_MAX_BITMAP_SIZE);
        }
        rounded.map(|value| value as u32)
    } else {
        [parent.w as u32, parent.h as u32]
    };
    if pixels.iter().any(|&value| value > MAX_BITMAP_SIZE) {
        return Err(D2DERR_EXCEEDS_MAX_BITMAP_SIZE);
    }
    let Some(dips) = desired_dips else { return Ok((pixels, parent_dpi)) };
    if !dips.iter().all(|&value| value >= 0.0) {
        return Err(E_INVALIDARG);
    }
    let dpi = std::array::from_fn(|i| if pixels[i] == 0 { parent_dpi[i] } else { pixels[i] as f32 / dips[i] * 96.0 });
    if !dpi.iter().all(|&value| value > 0.0) {
        return Err(E_INVALIDARG);
    }
    Ok((pixels, dpi))
}

/// a pushed axis-aligned clip: the rectangle in pixels (the bounds of the given one through the
/// transform when pushed), its antialias mode
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Clip {
    pub r: [f32; 4],
    pub aa: Antialias,
}

/// the error state: its error, and whether EndDraw throws the frame's drawing away
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fault {
    pub hr: u32,
    pub drawn: Drawn,
    pub tags: (u64, u64),
}

/// what an error state does to what the frame drew before it
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drawn {
    Kept,
    Dropped,
}

#[derive(Clone, PartialEq, Debug)]
enum LayerComposition {
    Mask(Vec<u32>),
    CopyBacking,
    Unmodeled,
}

/// a pushed layer: the pixels under it, its backing bounds, and the PopLayer operation
#[derive(Clone, PartialEq, Debug)]
pub struct Layer {
    pub below: Vec<[u8; 4]>,
    pub opacity: u32,
    /// Device pixels backed by the layer while it is pushed.
    pub surface: [usize; 4],
    composition: LayerComposition,
}

/// what PushAxisAlignedClip and PushLayer push; each pop takes its own kind off the top
#[derive(Clone, PartialEq, Debug)]
pub enum Pushed {
    Clip { clip: Clip, before: Option<Vec<[u8; 4]>> },
    Layer(Layer),
}

fn transformed_corners(m: &M, [l, t, r, b]: [f32; 4]) -> [P; 4] {
    [apply(m, l, t), apply(m, r, t), apply(m, r, b), apply(m, l, b)]
}

/// The device-space bounds of the four transformed rectangle corners.
fn corner_bounds(cs: [P; 4]) -> [f32; 4] {
    let lo = |v: [f32; 4]| v.into_iter().fold(f32::INFINITY, f32::min);
    let hi = |v: [f32; 4]| v.into_iter().fold(f32::NEG_INFINITY, f32::max);
    let (xs, ys) = (cs.map(|p| p.0), cs.map(|p| p.1));
    [lo(xs), lo(ys), hi(xs), hi(ys)]
}

/// Enumerate matching pixels from the current and saved surfaces.
fn paired_pixels<'a>(
    pixels: &'a mut [[u8; 4]],
    saved: &'a [[u8; 4]],
    width: usize,
) -> impl Iterator<Item = (usize, usize, &'a mut [u8; 4], [u8; 4])> {
    let width = width.max(1);
    pixels.chunks_mut(width).zip(saved.chunks(width)).enumerate().flat_map(|(y, (px, before))| {
        px.iter_mut().zip(before).enumerate().map(move |(x, (pixel, &previous))| (x, y, pixel, previous))
    })
}

fn pixel_index(position: f64) -> usize {
    position as usize
}

fn pixel_bounds(b: [f64; 4]) -> [usize; 4] {
    let [l, t, r, b] = b;
    [l.floor(), t.floor(), r.ceil(), b.ceil()].map(pixel_index)
}

fn intersect_bounds([l, t, r, b]: [usize; 4], [ml, mt, mr, mb]: [usize; 4]) -> [usize; 4] {
    [l.max(ml), t.max(mt), r.min(mr), b.min(mb)]
}

impl Clip {
    fn collapsed(&self) -> bool {
        let [left, top, right, bottom] = self.r;
        left >= right || top >= bottom
    }

    fn surface(&self) -> [usize; 4] {
        let b = self.r.map(f64::from);
        let b = match self.aa {
            Antialias::Aliased => b.map(|v| (v - 0.5).ceil()),
            // A collapsed clip keeps only the fractional corner at its origin.
            Antialias::PerPrimitive if self.collapsed() => [b[0], b[1], b[0], b[1]],
            Antialias::PerPrimitive => b,
        };
        pixel_bounds(b)
    }
}

impl Layer {
    /// MEASURED (D2D.LAYER): combine the layer with the surface saved at the push.
    fn composite(&self, top: &[[u8; 4]], w: usize) -> Res<Vec<[u8; 4]>> {
        let mut px = self.below.clone();
        match &self.composition {
            LayerComposition::Mask(cover) => {
                for ((pixel, &source), &k) in px.iter_mut().zip(top).zip(cover) {
                    if k != 0 {
                        let source = mul8(source, self.opacity);
                        *pixel = over(mul8(source, k), *pixel);
                    }
                }
            }
            LayerComposition::CopyBacking => {
                let [l, t, r, b] = self.surface;
                for (x, y, pixel, source) in paired_pixels(&mut px, top, w) {
                    if (l..r).contains(&x) && (t..b).contains(&y) {
                        *pixel = mul8(source, self.opacity);
                    }
                }
            }
            LayerComposition::Unmodeled => return Err(Fail::Unmodeled(open::D2D_RT)),
        }
        Ok(px)
    }
}

impl Target {
    /// Apply DIP-to-pixel scaling after the caller's drawing-state transform.
    fn device_matrix(&self) -> M {
        let m = self.st.m;
        if self.dpi == (96.0, 96.0) {
            return m;
        }
        let (x, y) = (self.dpi.0 / 96.0, self.dpi.1 / 96.0);
        [m[0] * x, m[1] * y, m[2] * x, m[3] * y, m[4] * x, m[5] * y]
    }

    /// With a layer still pushed, the backing rectangle contains its raw pixels.
    fn view(&self) -> Vec<[u8; 4]> {
        let mut px = self.px.clone();
        for p in self.stack.iter().rev() {
            if let Pushed::Layer(l) = p {
                let [left, top, right, bottom] = l.surface;
                for (x, y, pixel, previous) in paired_pixels(&mut px, &l.below, self.w) {
                    if x < left || x >= right || y < top || y >= bottom {
                        *pixel = previous;
                    }
                }
            }
        }
        px
    }

    /// MEASURED (D2D.RT.FAULT): the error state; the first error stays
    fn fail(&mut self, hr: u32, drawn: Drawn) {
        hit(clause::D2D_RT_FAULT);
        self.fault.get_or_insert(Fault { hr, drawn, tags: self.st.tags });
    }

    fn bitmap_pixels(&self) -> Vec<[u8; 4]> {
        let mut pixels = self.view();
        if self.alpha_only {
            for pixel in &mut pixels {
                pixel[..3].fill(0);
            }
        }
        pixels
    }

    pub fn new(w: usize, h: usize) -> Self {
        Target { alpha_only: false, alpha: BitmapAlpha::Premultiplied, bitmap_dpi: None,
            w, h, px: vec![[0; 4]; w * h], st: FRESH, dpi: (96.0, 96.0), block: None, stack: Vec::new(), fault: None, begin: (vec![[0; 4]; w * h], Vec::new()), depth: 0, bitmaps: [None, None, None, None] }
    }

    fn pixel_size(&self) -> [f32; 2] {
        [self.w as f32, self.h as f32]
    }

    fn clipped_surface(&self) -> [usize; 4] {
        let mut rect = [0, 0, self.w, self.h];
        for p in self.stack.iter().rev() {
            let Pushed::Clip { clip, .. } = p else { break };
            rect = intersect_bounds(rect, clip.surface());
        }
        rect
    }

    /// Rasterize into the integer backing rectangle of active clips.
    fn keep_clipped(&mut self, before: &[[u8; 4]]) {
        if !matches!(self.stack.last(), Some(Pushed::Clip { .. })) {
            return;
        }
        let [left, top, right, bottom] = self.clipped_surface();
        for (x, y, pixel, previous) in paired_pixels(&mut self.px, before, self.w) {
            if x < left || x >= right || y < top || y >= bottom {
                *pixel = previous;
            }
        }
    }

    /// At PopAxisAlignedClip, restore the saved background in each fractional strip.
    fn finish_clip(&mut self, c: Clip, previous: Option<Clip>, below: &[[u8; 4]]) {
        if c.collapsed() {
            return;
        }
        let skip: [bool; 4] = std::array::from_fn(|s| previous.is_some_and(|p| p.r[s] == c.r[s]));
        let [left, top, right, bottom] = c.r;
        let l = left.max(0.0);
        let t = top.max(0.0);
        let [w, h] = self.pixel_size();
        let r = right.min(w);
        let b = bottom.min(h);
        let [x0, y0, x1, y1] = c.surface();
        for (x, y, pixel, destination) in paired_pixels(&mut self.px, below, self.w) {
            if x < x0 || x >= x1 || y < y0 || y >= y1 || *pixel == destination {
                continue;
            }
            let horizontal = strip_backgrounds(x as f32, l, r, [skip[0], skip[2]]);
            let vertical = strip_backgrounds(y as f32, t, b, [skip[1], skip[3]]);
            for by in vertical {
                for bx in horizontal.clone() {
                    let op = 1.0 - (1.0 - bx) * (1.0 - by);
                    blend_clip(pixel, destination, op);
                }
            }
        }
    }
}

/// Background coverages of the strips crossing this pixel, in low-to-high edge order.
/// When both edges round into the same pixel, each contributes its own strip.
fn strip_backgrounds(pixel: f32, lo: f32, hi: f32, [skip_lo, skip_hi]: [bool; 2]) -> impl Iterator<Item = f32> + Clone {
    let lo_pixel = lo.floor();
    let hi_pixel = hi.ceil();
    let low = if pixel == lo_pixel { lo - lo_pixel } else { 0.0 };
    let high = if pixel == hi_pixel - 1.0 { hi_pixel - hi } else { 0.0 };
    // A shared edge contributes zero coverage, but its strip still crosses the other axis.
    [
        (low > 0.0 || high == 0.0).then_some(if skip_lo { 0.0 } else { low }),
        (high > 0.0).then_some(if skip_hi { 0.0 } else { high }),
    ].into_iter().flatten()
}

/// The clip blend's unrounded byte product `Mul8(x, f) = x f + (x f >> 8)`
/// (D2D.CLIP.BLEND).
pub fn clip_mul8(x: u8, f: u32) -> u32 {
    let t = u32::from(x) * f;
    t + (t >> 8)
}

/// A fractional clip strip's coverage as a byte: rounded to 1/256, then to the nearest byte,
/// both ties up (D2D.CLIP.BLEND).
pub fn clip_coverage_byte(background: f32) -> u32 {
    let o256 = (background * 256.0 + 0.5).floor();
    ((o256 * 255.0 / 256.0 + 0.5).floor() as u32).min(255)
}

/// One channel of an antialiased clip pop: `(Mul8(before, o) + Mul8(drawn, 255 - o) + 128) >> 8`
/// held to a byte (D2D.CLIP.BLEND).
pub fn clip_blend_channel(before: u8, drawn: u8, o: u32) -> u8 {
    ((clip_mul8(before, o) + clip_mul8(drawn, 255 - o) + 128) >> 8).min(255) as u8
}

/// Quantize the strip's area and blend it with the saved background using WARP's integer lerp.
fn blend_clip(pixel: &mut [u8; 4], destination: [u8; 4], background: f32) {
    let o = clip_coverage_byte(background);
    let source = *pixel;
    *pixel = std::array::from_fn(|c| clip_blend_channel(destination[c], source[c], o));
}

/// a straight color (r, g, b, a as 0..255) as the premultiplied bytes Clear and an opaque brush
/// write, B G R A
pub fn premultiply(c: [i64; 4]) -> [u8; 4] {
    premultiply_o(c, 1.0)
}

fn rounded_byte(v: f32) -> u8 {
    v.round_ties_even() as u8
}

fn normalized_brush_byte(value: i64) -> f32 {
    value as f32 / 255.0
}

/// MEASURED (D2D.OPACITY): a brush's opacity multiplies the alpha in f32 before premultiplying
pub fn premultiply_o(c: [i64; 4], o: f32) -> [u8; 4] {
    // brush opacity is clamped to 0..1 before it scales the alpha (D2D.OPACITY)
    let a = normalized_brush_byte(c[3]) * o.clamp(0.0, 1.0);
    let ch = |v| rounded_byte(normalized_brush_byte(v) * a * 255.0);
    [ch(c[2]), ch(c[1]), ch(c[0]), rounded_byte(a * 255.0)]
}


/// source over: a premultiplied source over a premultiplied destination
pub fn over(s: [u8; 4], d: [u8; 4]) -> [u8; 4] {
    let inv = 255 - u32::from(s[3]);
    let mut o = [0u8; 4];
    for i in 0..4 {
        o[i] = (u32::from(s[i]) + (u32::from(d[i]) * inv + 127) / 255).min(255) as u8;
    }
    o
}

/// source over as WARP's own rasterizer blends (warp-blend notes, D2D.STROKE.POLY): in
/// integers, ((s << 8) + Mul8(d, 255 - sa) + 128) >> 8 with Mul8(x, f) = t + (t >> 8), t = x f
pub fn over_warp(s: [u8; 4], d: [u8; 4]) -> [u8; 4] {
    let inv = 255 - u32::from(s[3]);
    let mut o = [0u8; 4];
    for i in 0..4 {
        let t = u32::from(d[i]) * inv;
        o[i] = ((((u32::from(s[i])) << 8) + t + (t >> 8) + 128) >> 8).min(255) as u8;
    }
    o
}

#[derive(Default)]
pub struct D2d {
    g: [Option<Geom>; 8],
    sink: Sink,
    t: Option<Target>,
    /// Parents suspended by BeginDraw on compatible targets, outermost first.
    parents: Vec<Target>,
}

fn bitmap_bytes(hex: &str) -> Res<Vec<u8>> {
    (0..hex.len() / 2)
        .map(|i| hex.get(2 * i..2 * i + 2).and_then(|byte| u8::from_str_radix(byte, 16).ok()))
        .collect::<Option<_>>()
        .ok_or(Fail::Bad)
}

fn f(op: &Op, i: usize) -> Res<f32> {
    op.tok.get(i).and_then(|t| fl(t)).ok_or(Fail::Bad)
}
fn n(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}
fn floats<const N: usize>(words: &[String; N]) -> Res<[f32; N]> {
    let mut values = [0.0; N];
    for (value, word) in values.iter_mut().zip(words) {
        *value = fl(word).ok_or(Fail::Bad)?;
    }
    Ok(values)
}

fn color_words([r, g, b, a]: &[String; 4]) -> Res<[i64; 4]> {
    Ok([num(r).ok_or(Fail::Bad)?, num(g).ok_or(Fail::Bad)?,
        num(b).ok_or(Fail::Bad)?, num(a).ok_or(Fail::Bad)?])
}

fn optional_floats<const N: usize>(words: &mut &[String]) -> Res<Option<[f32; N]>> {
    if let [first, rest @ ..] = *words && first == "null" {
        *words = rest;
        return Ok(None);
    }
    let (fields, rest) = words.split_first_chunk::<N>().ok_or(Fail::Bad)?;
    let values = floats(fields)?;
    *words = rest;
    Ok(Some(values))
}

fn mat(op: &Op, at: usize) -> Res<M> {
    floats(op.tok.get(at..).and_then(|words| words.first_chunk()).ok_or(Fail::Bad)?)
}
fn mhex(m: &M) -> String {
    m.iter().map(|v| hex(*v)).collect::<Vec<_>>().join(" ")
}

struct StrokeInput {
    caps: [i64; 3],
    join: i64,
    miter: f32,
    dash_style: i64,
    offset: f32,
    dashes: Vec<f32>,
}

impl StrokeInput {
    fn parse(op: &Op, at: usize, dash_at: usize) -> Res<Self> {
        let arg = |offset| at.saturating_add(offset);
        let dashes: Vec<f32> = (dash_at..op.tok.len()).map(|i| f(op, i)).collect::<Res<_>>()?;
        if dashes.len() > 32 {
            return Err(Fail::Bad);
        }
        Ok(Self {
            caps: [n(op, at)?, n(op, arg(1))?, n(op, arg(2))?],
            join: n(op, arg(3))?,
            miter: f(op, arg(4))?,
            dash_style: n(op, arg(5))?,
            offset: f(op, arg(6))?,
            dashes,
        })
    }

    fn valid_enums(&self) -> bool {
        self.caps.iter().all(|c| (0..=3).contains(c)) && (0..=3).contains(&self.join)
            && (0..=5).contains(&self.dash_style)
    }

    fn valid_pattern(&self) -> bool {
        (self.dash_style == 5) != self.dashes.is_empty()
    }

    fn style(&self) -> Res<super::d2dwiden::Stroke> {
        use super::d2dwiden::{Cap, Join, Stroke};
        let [start, end, _] = self.caps;
        Ok(Stroke {
            caps: [Cap::parse(start).ok_or(Fail::Bad)?, Cap::parse(end).ok_or(Fail::Bad)?],
            join: Join::parse(self.join, self.miter).ok_or(Fail::Bad)?,
        })
    }

    fn pattern(&self) -> &[f32] {
        match self.dash_style {
            1 => &[2.0, 2.0],
            2 => &[0.0, 2.0],
            3 => &[2.0, 2.0, 0.0, 2.0],
            4 => &[2.0, 2.0, 0.0, 2.0, 0.0, 2.0],
            _ => &self.dashes,
        }
    }
}

impl D2d {
    fn slot(op: &Op, i: usize) -> Res<usize> {
        let g = n(op, i)?;
        if !(0..8).contains(&g) {
            return Err(Fail::Bad);
        }
        usize::try_from(g).ok().ok_or(Fail::Bad)
    }

    fn bitmap_slot(value: i64) -> Res<usize> {
        usize::try_from(value).ok().filter(|&index| index < 4).ok_or(Fail::Bad)
    }

    // Bitmap copy coordinates are UINT fields read from Windows LONG tokens.
    fn bitmap_coord(word: &str) -> Res<usize> {
        let value = crate::case::windows_long(word).ok_or(Fail::Bad)?;
        usize::try_from(value.cast_unsigned()).ok().ok_or(Fail::Bad)
    }

    /// the geometry in slot token i; None when there is none ("nogeom" printed)
    fn geom(&self, op: &Op, i: usize, out: &mut Vec<String>) -> Res<Option<Geom>> {
        let g = Self::slot(op, i)?;
        let geometry = self.g.get(g).ok_or(Fail::Bad)?;
        if geometry.is_none() {
            out.push("nogeom".into());
        }
        Ok(geometry.clone())
    }

    pub fn op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        let t = &op.tok;
        let command = t.first().ok_or(Fail::Bad)?.as_str();
        let len = t.len();
        let want = |k: usize| (len == k).ok_or(Fail::Bad);
        match command {
            "d2rot" => {
                let (a, cx, cy) = (f(op, 1)?, f(op, 2)?, f(op, 3)?);
                want(4)?;
                out.push(format!("rot {}", mhex(&rotate(a, cx, cy))));
            }
            "d2skew" => {
                let (ax, ay, cx, cy) = (f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?);
                want(5)?;
                out.push(format!("skew {}", mhex(&skew(ax, ay, cx, cy))));
            }
            "d2inv" => {
                let m = mat(op, 1)?;
                want(7)?;
                let (ok, r) = invert(&m);
                out.push(format!("inv {} {} {}", u32::from(ok), u32::from(ok), mhex(&r)));
            }
            "d2sincos" | "d2tan" => {
                let a = f(op, 1)?;
                want(2)?;
                hit(clause::D2D_TRIG);
                out.push(if command == "d2tan" {
                    format!("tan {}", hex(via_f64(a, f64::tan)))
                } else {
                    format!("sincos {} {}", hex(via_f64(a, f64::sin)), hex(via_f64(a, f64::cos)))
                });
            }
            "d2vec3" => {
                let (x, y, z) = (f(op, 1)?, f(op, 2)?, f(op, 3)?);
                want(4)?;
                // (MEASURED: in f32, so overflowing and underflowing squares stay so)
                hit(clause::D2D_VEC3);
                out.push(format!("vec3 {}", hex((x * x + y * y + z * z).sqrt())));
            }
            "d2cs" => {
                let (from, to) = (n(op, 1)?, n(op, 2)?);
                let c: Vec<f32> = (3..7).map(|i| f(op, i)).collect::<Res<_>>()?;
                want(7)?;
                out.push(format!("cs {}", convert_space(from, to, &c)?.iter().map(|v| hex(*v)).collect::<Vec<_>>().join(" ")));
            }
            "d2stroke" => self.stroke(op, out)?,
            "d2rect" | "d2ell" | "d2rrect" => {
                let g = Self::slot(op, 1)?;
                let k = if command == "d2rrect" { 6 } else { 4 };
                want(2 + k)?;
                let v: Vec<f32> = (0..k).map(|i| f(op, 2 + i)).collect::<Res<_>>()?;
                hit(clause::D2D_CREATE);
                *self.g.get_mut(g).ok_or(Fail::Bad)? = Some(match (command, v.as_slice()) {
                    ("d2rect", &[l, top, r, b]) => Geom::Rect([l, top, r, b]),
                    ("d2ell", &[l, top, r, b]) => Geom::Ell([l, top, r, b]),
                    (_, &[l, top, r, b, rx, ry]) => Geom::RRect([l, top, r, b, rx, ry]),
                    _ => return Err(Fail::Bad),
                });
                out.push(format!("{} 00000000", command.strip_prefix("d2").ok_or(Fail::Bad)?));
            }
            "d2xf" => {
                let g = Self::slot(op, 1)?;
                let src = self.geom(op, 2, out)?;
                let m = mat(op, 3)?;
                want(9)?;
                let Some(src) = src else { return Ok(true) };
                hit(clause::D2D_XF);
                *self.g.get_mut(g).ok_or(Fail::Bad)? = Some(Geom::Xf(Box::new(src), m));
                out.push("xf 00000000".into());
            }
            "d2path" => {
                let g = Self::slot(op, 1)?;
                let wind = match t.get(2).map(String::as_str) {
                    Some("wind") => true,
                    Some("alt") => false,
                    _ => return Err(Fail::Bad),
                };
                let mut figs = Vec::new();
                let mut curved = false;
                let coordinate = |token: Option<&str>| token.and_then(fl).ok_or(Fail::Bad).map(|v| {
                    // The x86 executor's float return quiets a signaling NaN.
                    if super::arch() == 32 && v.is_nan() { f32::from_bits(v.to_bits() | 0x0040_0000) } else { v }
                });
                let point = |x, y| -> Res<P> { Ok((coordinate(x)?, coordinate(y)?)) };
                // The figure begun by "m" or "h" and still waiting for "z" or "o".
                let mut open: Option<PathFigure> = None;
                let mut tokens = t.iter().skip(3).map(String::as_str);
                while let Some(token) = tokens.next() {
                    match token {
                        begin @ ("m" | "h") => {
                            if open.is_some() {
                                return Err(Fail::Bad);
                            }
                            let start = point(tokens.next(), tokens.next())?;
                            open = Some(PathFigure { curve: Fig { start, segs: Vec::new(), closed: false }, hollow: begin == "h" });
                        }
                        "z" | "o" => {
                            let Some(mut fig) = open.take() else {
                                return Err(Fail::Bad);
                            };
                            fig.curve.closed = token == "z";
                            figs.push(fig);
                        }
                        _ => {
                            let Some(fig) = &mut open else {
                                return Err(Fail::Bad);
                            };
                            if token == "c" {
                                let a = point(tokens.next(), tokens.next())?;
                                let b = point(tokens.next(), tokens.next())?;
                                let end = point(tokens.next(), tokens.next())?;
                                fig.curve.segs.push(Seg::C(a, b, end));
                                curved = true;
                            } else {
                                fig.curve.segs.push(Seg::L(point(Some(token), tokens.next())?));
                            }
                        }
                    }
                }
                if open.is_some() {
                    return Err(Fail::Bad);
                }
                hit(clause::D2D_PATH);
                *self.g.get_mut(g).ok_or(Fail::Bad)? = Some(if curved {
                    Geom::BezierPath { wind, figs }
                } else {
                    Geom::Path { wind, figs: figs.into_iter().map(|f| line_figure(f.curve, f.hollow)).collect() }
                });
                out.push("path 00000000 00000000".into());
            }
            "d2sink" => self.sink(op, out)?,
            "d2widenstyle" => {
                let geometry = self.geom(op, 1, out)?;
                let width = f(op, 2)?;
                let tolerance = f(op, 3)?;
                let world = match t.get(11).map(String::as_str) {
                    Some("dashes") | None => None,
                    Some(_) => Some(mat(op, 11)?),
                };
                let after_world = if world.is_some() { 17usize } else { 11 };
                let dash_at = match t.get(after_world).map(String::as_str) {
                    None => after_world,
                    Some("dashes") if len > after_world.saturating_add(1) => after_world.saturating_add(1),
                    Some(_) => return Err(Fail::Bad),
                };
                let Some(geometry) = geometry else { return Ok(true) };
                let input = StrokeInput::parse(op, 4, dash_at)?;
                if !input.valid_enums() || !input.valid_pattern() {
                    out.push(format!("widenstyle stroke hr {E_INVALIDARG:08x}"));
                    return Ok(true);
                }
                let dash = input.caps[2];
                let style = input.style()?;
                let lengths = input.pattern();
                let (figures, hr) = if input.dash_style == 0 {
                    widen_text(&geometry, width, tolerance, world.as_ref(), Some(style))?
                } else {
                    use super::d2dwiden::{Cap, DashContour, DashPattern, widen_dashed};
                    let folded = folded_dash_rectangle(&geometry);
                    let dashed_geometry = folded.as_ref().unwrap_or(&geometry);
                    let (_, round, source_figs) = shape(dashed_geometry);
                    let contour = DashContour::for_geometry(dashed_geometry, round);
                    if lengths.iter().any(|x| x.is_nan())
                        || !contour.is_collapsed_rectangle() && lengths.iter().all(|x| *x == 0.0)
                    {
                        widen_path_text(&geometry, width, tolerance, world.as_ref(), Some(style))?
                    } else {
                        let cap = Cap::parse(dash).ok_or(Fail::Bad)?;
                        let pattern = DashPattern { cap, lengths, offset: input.offset };
                        let outline = widen_dashed(&source_figs, contour, world.as_ref().unwrap_or(&IDENTITY), width, tolerance, style, pattern)
                            .map_err(|failure| match failure {
                                Fail::Unmodeled(_) => Fail::Unmodeled(open::D2D_SIMP),
                                other @ (Fail::Bad | Fail::Empty | Fail::Crash | Fail::Stalled | Fail::NoInput(_)) => other,
                            })?;
                        if world.is_none() && outline.used_collapsed_side {
                            (String::new(), 0x88990011)
                        } else {
                            (sink_text(true, false, &outline.figures), 0)
                        }
                    }
                };
                out.push(format!("widenstyle{figures} hr {hr:08x}"));
            }
            "d2simp" | "d2outline" | "d2widen" | "d2combine" | "d2tess" => {
                let g = self.geom(op, 1, out)?;
                let mut at = 2;
                let mut simp = None;
                let mut other = None;
                let mut width = 0.0;
                match command {
                    "d2simp" => {
                        simp = Some(Simplification::parse(t.get(2).map(String::as_str))?);
                        at = 3;
                    }
                    "d2widen" => {
                        width = f(op, 2)?;
                        at = 3;
                    }
                    "d2combine" => {
                        other = self.geom(op, 2, out)?;
                        if !matches!(t.get(3).map(String::as_str), Some("union" | "intersect" | "xor" | "exclude")) {
                            return Err(Fail::Bad);
                        }
                        at = 4;
                    }
                    _ => {}
                }
                let optional = len.saturating_sub(at);
                let world = if command == "d2widen" && matches!(optional, 6 | 7) {
                    Some(mat(op, len.saturating_sub(6))?)
                } else {
                    None
                };
                let explicit_tol = len > at && optional != 6;
                if explicit_tol {
                    f(op, at)?;
                }
                if world.is_none() && len > at + 1 {
                    return Err(Fail::Bad);
                }
                let Some(g) = g else { return Ok(true) };
                if command == "d2tess" {
                    let tol = if len > at { f(op, at)? } else { 0.25 };
                    if let Some(ts) = super::d2dtess::tessellate_sink(&g, tol)? {
                        let body: String = ts.iter().map(|t| format!(" T {} {} {} {} {} {}", hex(t[0].0), hex(t[0].1), hex(t[1].0), hex(t[1].1), hex(t[2].0), hex(t[2].1))).collect();
                        out.push(format!("tess{body} hr 00000000"));
                    } else {
                        out.push("tess hr 88990011".into());
                    }
                    return Ok(true);
                }
                if command == "d2widen" {
                    let tol = if explicit_tol { f(op, at)? } else { 0.25 };
                    let (figures, hr) = widen_text(&g, width, tol, world.as_ref(), None)?;
                    out.push(format!("widen{figures} hr {hr:08x}"));
                    return Ok(true);
                }
                if command == "d2outline" || command == "d2combine" {
                    let tol = if len > at { f(op, at)? } else { 0.25 };
                    let figs = match &other {
                        None => super::d2dbool::outline_with_hollow(&[&g], super::d2dbool::Op::Outline, tol)?,
                        Some(b) => {
                            let mode = t.get(3).and_then(|m| super::d2dbool::Op::parse(m)).ok_or(Fail::Bad)?;
                            super::d2dbool::outline_with_hollow(&[&g, b], mode, tol)?
                        }
                    };
                    let name = command.strip_prefix("d2").ok_or(Fail::Bad)?;
                    if let Some(figs) = figs {
                        let body = sink_figures(false, false, figs.iter().map(|(hollow, fig)| (*hollow, fig)));
                        out.push(format!("{name}{body} hr 00000000"));
                    } else {
                        out.push(format!("{name} hr 88990011"));
                    }
                    return Ok(true);
                }
                let Some(simp) = simp else { return Err(Fail::Unmodeled(open::D2D_SIMP)) };
                hit(clause::D2D_SIMPLIFY);
                let tol = if len > at { f(op, at)? } else { 0.25 };
                let (wind, round, figs) = shape_with(&g, Fig::transformed_for_simplify);
                if simp == Simplification::Lines && g.is_bezier_path() {
                    out.push(format!("simp{} hr 00000000", flattened_path_sink(wind, &figs, &g, tol)));
                    return Ok(true);
                }
                let figs = match simp {
                    Simplification::CubicsAndLines => figs,
                    Simplification::Lines => flat_figs(&figs, tol),
                };
                let figures = figs.iter().enumerate().map(|(i, f)| (g.path_hollow(i), f));
                out.push(format!("simp{} hr 00000000", sink_figures(wind, round, figures)));
            }
            "d2bounds" => {
                let g = self.geom(op, 1, out)?;
                let m = if len > 2 { Some(mat(op, 2)?) } else { None };
                if len != 2 && len != 8 {
                    return Err(Fail::Bad);
                }
                let Some(g) = g else { return Ok(true) };
                let b = bounds(&g, m.as_ref())?;
                out.push(format!("bounds 00000000 {} {} {} {}", hex(b[0]), hex(b[1]), hex(b[2]), hex(b[3])));
            }
            "d2in" => {
                let g = self.geom(op, 1, out)?;
                let (x, y) = (f(op, 2)?, f(op, 3)?);
                let tol = if len > 4 { f(op, 4)? } else { 0.25 };
                if len != 4 && len != 5 {
                    return Err(Fail::Bad);
                }
                let Some(g) = g else { return Ok(true) };
                out.push(format!("in 00000000 {}", u32::from(contains(&g, x, y, tol)?)));
            }
            "d2area" | "d2len" => {
                let g = self.geom(op, 1, out)?;
                let tol = if len > 2 { f(op, 2)? } else { 0.25 };
                if len > 3 {
                    return Err(Fail::Bad);
                }
                let Some(g) = g else { return Ok(true) };
                let v = if command == "d2area" { area(&g, tol)? } else { Measure::Value(length(&g, tol)?) };
                let name = command.strip_prefix("d2").ok_or(Fail::Bad)?;
                match v {
                    Measure::Value(v) => out.push(format!("{name} 00000000 {}", hex(v))),
                    Measure::BadNumber => out.push(format!("{name} 88990011 {}", hex(-1.0))),
                }
            }
            "d2cmp" => {
                let a = self.geom(op, 1, out)?;
                let b = self.geom(op, 2, out)?;
                want(3)?;
                let (Some(a), Some(b)) = (a, b) else { return Ok(true) };
                out.push(format!("cmp 00000000 {}", relation(&a, &b)?));
            }
            "d2count" => {
                let g = self.geom(op, 1, out)?;
                want(2)?;
                let Some(g) = g else { return Ok(true) };
                let (figures, segments) = match g {
                    Geom::Path { figs, .. } =>
                        (figs.len(), figs.iter().map(|f| f.pts.len() - 1 + usize::from(f.closed)).sum::<usize>()),
                    Geom::BezierPath { figs, .. } =>
                        (figs.len(), figs.iter().map(|f| f.curve.segs.len().saturating_add(usize::from(f.curve.closed))).sum()),
                    Geom::Rect(_) | Geom::Ell(_) | Geom::RRect(_) | Geom::Xf(..) => {
                        hit(clause::D2D_COUNT_NOPATH);
                        out.push("count nopath".into());
                        return Ok(true);
                    }
                };
                hit(clause::D2D_COUNT);
                out.push(format!("count 00000000 {figures} 00000000 {segments}"));
            }
            "d2target" | "d2aa" | "d2xform" | "d2clear" | "d2fill" | "d2fillg" | "d2fillo" | "d2fillell" | "d2fillrrect" | "d2fillmesh" | "d2brush" | "d2read" | "d2bmp" | "d2bmpwic" | "d2bmpinfo" | "d2bmpcopy" | "d2bmprt" | "d2bmpmem" | "d2drawbmp" | "d2bbrush" | "d2opacitymask" | "d2line" => self.draw(op, out)?,
            "d2info" | "d2compatible" | "d2compatbegin" | "d2compatend" | "d2dpi" | "d2tags" | "d2flush" | "d2state" | "d2clip" | "d2unclip" | "d2layer" | "d2poplayer" => self.state(op, out)?,
            // (gradients, geometry strokes: D2D.GRAD, D2D.GRAD.RADIAL, D2D.STROKE.POLY)
            "d2drawg" | "d2drawgstyle" | "d2drawrect" | "d2drawell" | "d2drawrrect" => self.draw(op, out)?,
            "d2grad" | "d2gradg" => self.draw(op, out)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// the target's state ops: d2info, d2dpi, d2tags, d2flush, d2state, d2clip, d2unclip
    fn state(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        let t = &op.tok;
        let command = t.first().ok_or(Fail::Bad)?.as_str();
        let len = t.len();
        let want = |n: usize| (len == n).ok_or(Fail::Bad);
        match command {
            "d2info" => {
                want(1)?;
                let Some(tg) = &self.t else { out.push("nort".into()); return Ok(()) };
                // GetSize computes pixel size times 96 / dpi in f32.
                hit(clause::D2D_RT_INFO);
                out.push(render_target_info([tg.w as u32, tg.h as u32], [tg.dpi.0, tg.dpi.1],
                    if tg.alpha_only { 65 } else { 87 }, tg.alpha, tg.st));
            }
            "d2compatible" | "d2compatbegin" => {
                let mut words = t.get(1..).ok_or(Fail::Bad)?;
                let dips = optional_floats::<2>(&mut words)?;
                let (pixels, fields) = match words {
                    [first, rest @ ..] if first == "null" => (None, rest),
                    [w, h, rest @ ..] => {
                        let coord = |word: &str| crate::case::windows_long(word)
                            .map(i32::cast_unsigned).ok_or(Fail::Bad);
                        (Some([coord(w)?, coord(h)?]), rest)
                    }
                    _ => return Err(Fail::Bad),
                };
                let [format, alpha, options] = fields else { return Err(Fail::Bad); };
                let (explicit_alpha_only, default_format) = match format.as_str() {
                    "a8" => (Some(true), false),
                    "bgra" => (Some(false), false),
                    "unknown" => (None, false),
                    "null" => (None, true),
                    _ => return Err(Fail::Bad),
                };
                let alpha = BitmapAlpha::parse(alpha).ok_or(Fail::Bad)?;
                let alpha = if default_format || alpha == BitmapAlpha::Unknown { BitmapAlpha::Premultiplied } else { alpha };
                let gdi = match options.as_str() {
                    "none" => false,
                    "gdi" => true,
                    _ => return Err(Fail::Bad),
                };
                let Some(parent) = &self.t else { out.push("nort".into()); return Ok(()) };
                let begin = command == "d2compatbegin";
                hit(if begin { clause::D2D_RT_COMPATIBLE_SESSION } else { clause::D2D_RT_COMPATIBLE });
                let alpha_only = explicit_alpha_only.unwrap_or(parent.alpha_only);
                if (alpha_only && (gdi || alpha == BitmapAlpha::Ignore)) || (!alpha_only && alpha == BitmapAlpha::Straight) {
                    out.push(format!("compatible {WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT:08x}"));
                    return Ok(());
                }
                match compatible_target_size(parent, dips, pixels) {
                    Ok((pixels, dpi)) => {
                        out.push("compatible 00000000".into());
                        if begin {
                            let [w, h] = pixels.map(|v| v as usize);
                            if w.saturating_mul(h) > MAX_MODELED_COMPATIBLE_PIXELS {
                                return Err(Fail::Unmodeled(open::D2D_RT));
                            }
                            let mut child = Target::new(w, h);
                            child.alpha_only = alpha_only;
                            child.alpha = alpha;
                            child.dpi = (dpi[0], dpi[1]);
                            child.bitmap_dpi = Some(child.dpi);
                            if alpha == BitmapAlpha::Ignore {
                                child.px.fill([0, 0, 0, 255]);
                                child.begin.0.fill([0, 0, 0, 255]);
                            }
                            self.parents.push(self.t.replace(child).ok_or(Fail::Bad)?);
                            return Ok(());
                        }
                        out.push(render_target_info(pixels, dpi, if alpha_only { 65 } else { 87 }, alpha, FRESH));
                        out.push(format!("compatbmp 00000000 {} {}", hex(dpi[0]), hex(dpi[1])));
                    }
                    Err(hr) => out.push(format!("compatible {hr:08x}")),
                }
            }
            "d2compatend" => {
                want(2)?;
                let slot = if t[1] == "null" {
                    None
                } else {
                    let slot = crate::case::windows_long(&t[1]).ok_or(Fail::Bad)?;
                    Some(Self::bitmap_slot(i64::from(slot))?)
                };
                let Some(parent) = self.parents.pop() else { out.push("nocompat".into()); return Ok(()) };
                let child = self.t.replace(parent).ok_or(Fail::Bad)?;
                hit(clause::D2D_RT_COMPATIBLE_SESSION);
                let (hr, (tag1, tag2)) = if let Some(fault) = child.fault {
                    (fault.hr, fault.tags)
                } else if child.depth != 0 {
                    (D2DERR_PUSH_POP_UNBALANCED, child.st.tags)
                } else {
                    (0, (0, 0))
                };
                out.push(format!("compatend {hr:08x} {tag1} {tag2}"));
                if hr == 0 && let Some(slot) = slot {
                    let bitmap = Bitmap {
                        alpha_only: child.alpha_only, alpha: child.alpha, w: child.w, h: child.h,
                        dpi: child.bitmap_dpi.ok_or(Fail::Bad)?, px: child.bitmap_pixels(),
                    };
                    self.t.as_mut().ok_or(Fail::Bad)?.bitmaps[slot] = Some(bitmap);
                    out.push("compatexport 00000000".into());
                }
            }
            "d2dpi" => {
                let (x, y) = (f(op, 1)?, f(op, 2)?);
                want(3)?;
                let Some(tg) = &mut self.t else { out.push("nort".into()); return Ok(()) };
                hit(clause::D2D_RT_DPI);
                // (MEASURED: (0, 0) is 96 96, a pair of positives is kept, anything else leaves the
                // dpi as it was)
                if x == 0.0 && y == 0.0 {
                    tg.dpi = (96.0, 96.0);
                } else if x > 0.0 && y > 0.0 {
                    tg.dpi = (x, y);
                }
            }
            "d2tags" => {
                let (a, b) = (n(op, 1)?, n(op, 2)?);
                want(3)?;
                let Some(tg) = &mut self.t else { out.push("nort".into()); return Ok(()) };
                hit(clause::D2D_RT_TAGS);
                tg.st.tags = (a.cast_unsigned(), b.cast_unsigned());
            }
            "d2flush" => {
                want(1)?;
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                hit(clause::D2D_RT_FLUSH);
                if let Some(Fault { hr, drawn, tags: (a, b) }) = tg.fault.take() {
                    if drawn == Drawn::Dropped {
                        (tg.px, tg.stack) = tg.begin.clone();
                    }
                    if !tg.stack.is_empty() {
                        tg.px = tg.view();
                        tg.stack.clear();
                    }
                    tg.depth = 0;
                    tg.begin = (tg.px.clone(), Vec::new());
                    out.push(format!("flush {hr:08x} {a} {b}"));
                } else {
                    out.push("flush 00000000 0 0".into());
                }
            }
            "d2state" => {
                let save = match t.get(1).map(String::as_str) {
                    Some("save") => true,
                    Some("restore") => false,
                    _ => return Err(Fail::Bad),
                };
                want(2)?;
                let Some(tg) = &mut self.t else { out.push("nort".into()); return Ok(()) };
                hit(clause::D2D_RT_STATE);
                let block = tg.block.get_or_insert(None);
                if save {
                    *block = Some(tg.st);
                } else {
                    tg.st = block.unwrap_or(FRESH);
                }
            }
            "d2clip" => {
                let r = [f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?];
                let aa = t.get(5).and_then(|t| Antialias::parse(t)).ok_or(Fail::Bad)?;
                want(6)?;
                let Some(tg) = &mut self.t else { out.push("nort".into()); return Ok(()) };
                // (MEASURED, D2D.CLIP.XF: through the transform the clip is the bounds of the
                // rectangle's corners)
                let m = tg.device_matrix();
                if m != IDENTITY {
                    hit(clause::D2D_CLIP_XF);
                }
                hit(match aa {
                    Antialias::Aliased => clause::D2D_CLIP_ALIASED,
                    Antialias::PerPrimitive => clause::D2D_CLIP_BLEND,
                });
                if tg.fault.is_some() {
                    return Ok(());
                }
                let before = (aa == Antialias::PerPrimitive).then(|| tg.px.clone());
                let clip = Clip { r: corner_bounds(transformed_corners(&m, r)), aa };
                tg.stack.push(Pushed::Clip { clip, before });
                tg.depth = tg.depth.checked_add(1).ok_or(Fail::Bad)?;
            }
            "d2layer" => {
                let r = [f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?];
                let mut o = f(op, 5)?;
                let end = match t.as_slice() {
                    _ if matches!(len, 6 | 7) => len,
                    [head @ .., kind, red, green, blue, alpha, brush_opacity]
                        if kind == "solid" && matches!(head.len(), 6 | 7) => {
                        for channel in [red, green, blue] {
                            num(channel).ok_or(Fail::Bad)?;
                        }
                        let alpha = num(alpha).ok_or(Fail::Bad)?.clamp(0, 255);
                        let alpha = f32::from(u8::try_from(alpha).ok().ok_or(Fail::Bad)?) / 255.0;
                        let brush_opacity = fl(brush_opacity).ok_or(Fail::Bad)?.clamp(0.0, 1.0);
                        // Combine both opacities before layer_push quantizes them to a byte.
                        o = (alpha * brush_opacity) * o.clamp(0.0, 1.0);
                        head.len()
                    }
                    _ => return Err(Fail::Bad),
                };
                let mask = if end == 7 { Some(Self::slot(op, 6)?) } else { None };
                let mask = match mask {
                    Some(i) => match self.g.get(i).ok_or(Fail::Bad)? {
                        Some(g) => Some(g.clone()),
                        None => return Err(Fail::Bad),
                    },
                    None => None,
                };
                let Some(tg) = &mut self.t else { out.push("nort".into()); return Ok(()) };
                if tg.fault.is_some() {
                    return Ok(());
                }
                // (MEASURED, D2D.LAYER: the layer's content is drawn on a transparent surface;
                // at the pop each pixel inside the content bounds is scaled by the opacity byte
                // floor(o 255 + 0.5), then by the mask's coverage byte (D2D.FILL.AACOVER), and
                // put over what was under it)
                hit(clause::D2D_LAYER);
                // (MEASURED, D2D.LAYER.BOUNDS, layerx-*: without a mask the content bounds are
                // rasterized antialiased like a fill; a mask made of lines is first cut to the
                // bounds as geometry, in f64, and the piece is rasterized, so the cut adds
                // vertices that snap like any other)
                let whole_target = |a: f32, b: f32| a.min(b) <= f32::MIN && a.max(b) >= f32::MAX;
                let unbounded = whole_target(r[0], r[2]) || whole_target(r[1], r[3]);
                let same_infinity = |a: f32, b: f32| a.is_infinite() && a.to_bits() == b.to_bits();
                let empty_content = r.into_iter().any(f32::is_nan)
                    || (!unbounded && (same_infinity(r[0], r[2]) || same_infinity(r[1], r[3])));
                let world = tg.device_matrix();
                let [a, b, c, d, _, _] = world;
                let axis_aligned = (b == 0.0 && c == 0.0) || (a == 0.0 && d == 0.0);
                let [_, height] = tg.pixel_size();
                let (inside, surface) = match mask {
                    None if empty_content => (vec![0; tg.px.len()], [0.0; 4]),
                    None if unbounded => device_layer_bounds(tg, r),
                    None if r.into_iter().any(f32::is_infinite) => {
                        let corners = transformed_corners(&world, r);
                        let bounds = if corners.iter().any(|&(x, y)| x.is_nan() || y.is_nan()) {
                            [0.0; 4]
                        } else {
                            corner_bounds(corners).map(f64::from)
                        };
                        // A nonfinite transform normally leaves the saved background at PopLayer.
                        // The right side at infinity still copies if the left side has finite Y.
                        let copy = world.iter().all(|v| v.is_finite())
                            || corners.iter().all(|&(x, y)| {
                                x.is_infinite() && if x.is_sign_negative() { y.is_finite() } else { y.is_infinite() }
                            });
                        let inside = (!copy).then(|| vec![0; tg.px.len()]);
                        return layer_push(tg, inside, o, bounds);
                    }
                    None => {
                        let corners = transformed_corners(&world, r);
                        if world.iter().any(|v| !v.is_finite()) {
                            if corners.iter().any(|&(x, y)| x.is_nan() || y.is_nan()) {
                                return layer_push(tg, Some(vec![0; tg.px.len()]), o, [0.0; 4]);
                            }
                            let bounds = corner_bounds(corners);
                            let left = corners.iter().filter_map(|&(x, y)| (x == f32::NEG_INFINITY).then_some(y));
                            let last = RECTANGLE_DIAGONAL_GUARD - 1.0;
                            let beyond_guard = bounds[0] == f32::NEG_INFINITY
                                && (left.clone().all(|y| y < -last) || left.clone().all(|y| y > last));
                            // The backing remains visible while pushed even if the cut
                            // has no coverage at PopLayer.
                            let collapsed = r[0].partial_cmp(&r[2]) == Some(std::cmp::Ordering::Equal)
                                || r[1].partial_cmp(&r[3]) == Some(std::cmp::Ordering::Equal);
                            let empty = collapsed || beyond_guard || (bounds[3] - bounds[1]).is_infinite()
                                || corners.iter().any(|&(_, y)| y.is_infinite());
                            return layer_push(tg, empty.then(|| vec![0; tg.px.len()]), o, bounds.map(f64::from));
                        }
                        let bounds = corner_bounds(corners);
                        if corners.iter().all(|&(x, y)| x.is_finite() && y.is_finite())
                            && (axis_aligned && layer_edge_overflow(bounds)
                                || lost_layer_scanline(corners, height))
                        {
                            return layer_push(tg, None, o, bounds.map(f64::from));
                        }
                        let (wind, ps) = fixed_polys(tg, &Geom::Rect(r), Frame::Antialiased, CurveClip::StrokeOrLayer, OverflowDiscard::Unsupported)?;
                        (samples16(tg, &ps, wind), bounds.map(f64::from))
                    }
                    Some(authored) => {
                        hit(clause::D2D_LAYER_MASK);
                        let g = authored.filled();
                        if g.rejects_layer_curve() {
                            hit(clause::D2D_LAYER_CURVE);
                            return layer_push(tg, Some(vec![0; tg.px.len()]), o, [0.0; 4]);
                        }
                        let m = world;
                        let local = bounds(&g, None)?;
                        let [left, top, right, bottom] = local;
                        let collapsed = local.into_iter().all(f32::is_finite)
                            && (left.partial_cmp(&right) == Some(std::cmp::Ordering::Equal)
                                || top.partial_cmp(&bottom) == Some(std::cmp::Ordering::Equal));
                        if collapsed || empty_content {
                            // A mask with empty local bounds skips the content cut.
                            // Shear can still give its line an enclosing pixel rectangle.
                            let surface = if collapsed { bounds(&g, Some(&m))?.map(f64::from) } else { [0.0; 4] };
                            return layer_push(tg, Some(vec![0; tg.px.len()]), o, surface);
                        }
                        let path_bounds = (unbounded && g.is_bezier_path()
                            && m.iter().all(|v| v.is_finite()) && !g.rejects_nonfinite_fill())
                            .then(|| bounds(&g, Some(&m))).transpose()?;
                        if path_bounds.is_some_and(|b| b[0].is_nan() && b[2].is_nan()) {
                            // A cubic path with undefined horizontal bounds has no layer surface.
                            hit(clause::D2D_LAYER_CURVE);
                            return layer_push(tg, None, o, [0.0; 4]);
                        }
                        if let Some(surface) = layer_axis_overflow(local, (!unbounded).then_some(r), &m)
                            && !g.rejects_nonfinite_fill() && g.lines().is_none()
                        {
                            hit(clause::D2D_LAYER_CURVE);
                            let guard = f64::from(RECTANGLE_DIAGONAL_GUARD);
                            if let Some([left, top, right, bottom]) = path_bounds
                                && left == f32::NEG_INFINITY && right == f32::INFINITY
                                && top.is_finite() && bottom.is_finite()
                                && (surface[0] > guard || surface[2] < -guard)
                            {
                                // Composed bounds retain the backing when the staged mask misses the scan strip.
                                let backing = [left, top, right, bottom].map(f64::from);
                                return layer_push(tg, Some(vec![0; tg.px.len()]), o, backing);
                            }
                            return layer_push(tg, None, o, surface);
                        }
                        if unbounded && !g.rejects_nonfinite_fill() {
                            if m.iter().any(|v| !v.is_finite()) {
                                return layer_push(tg, Some(vec![0; tg.px.len()]), o, [0.0; 4]);
                            }
                            let bounds = if let Some(bounds) = path_bounds { bounds } else { bounds(&g, Some(&m))? };
                            let surface = bounds.map(f64::from);
                            if let Some((_, figures, local)) = g.lines() {
                                if scan_products_can_overflow(bounds) {
                                    let transform = mul(&local, &m);
                                    let contours = figures.iter()
                                        .map(|f| f.pts.iter().map(|&(x, y)| apply(&transform, x, y)));
                                    if finite_mask_copies(contours, height) {
                                        return layer_push(tg, None, o, surface);
                                    }
                                }
                            } else if !bounds[1].is_finite() || !bounds[3].is_finite() {
                                hit(clause::D2D_LAYER_CURVE);
                                return layer_push(tg, None, o, [0.0; 4]);
                            } else if bounds.iter().any(|p| p.abs() >= FIXED_SCAN_LIMIT) {
                                let (wind, _, figures) = shape(&Geom::Xf(Box::new(g.clone().into_owned()), m));
                                if curve_points(&figures).all(|(x, y)| x.is_finite() && y.is_finite()) {
                                    hit(clause::D2D_LAYER_CURVE);
                                    let inside = clip_flattened_figures_to_guard(&figures, Frame::Antialiased, GuardAxis::X)
                                        .map(|ps| samples16(tg, &ps, wind))
                                        .or_else(|| if matches!(g.as_ref(), Geom::BezierPath { .. }) {
                                            wide_cubic_layer_coverage(tg, &figures, wind, bounds)
                                        } else {
                                            None
                                        });
                                    // A failed cut leaves the backing surface to be copied.
                                    return layer_push(tg, inside, o, surface);
                                }
                                if bounds[0].is_infinite() || bounds[2].is_infinite() {
                                    hit(clause::D2D_LAYER_CURVE);
                                    // The bounds retain the backing even when the stencil
                                    // cannot be prepared from the overflowing coordinates.
                                    let diagonal = m[1] == 0.0 && m[2] == 0.0;
                                    let composition = if g.is_ellipse() && diagonal {
                                        LayerComposition::CopyBacking
                                    } else if diagonal && let Geom::Xf(inner, attached) = g.as_ref()
                                        && matches!(inner.as_ref(), Geom::BezierPath { .. })
                                        && attached[1] == 0.0 && attached[2] == 0.0
                                        && attached.iter().all(|v| v.is_finite())
                                        && let Some(inverse) = inverse_matrix(attached)
                                    {
                                        let infinite_translation = inverse[4].is_infinite() || inverse[5].is_infinite();
                                        let misses_origin = inverse.iter().all(|&v| v == 0.0) && {
                                            // An all-zero inverse maps the clip to the source origin.
                                            let (_, _, source) = shape(inner);
                                            let points = curve_points(&source);
                                            points.clone().all(|(x, _)| x < 0.0)
                                                || points.clone().all(|(x, _)| x > 0.0)
                                                || points.clone().all(|(_, y)| y < 0.0)
                                                || points.clone().all(|(_, y)| y > 0.0)
                                        };
                                        if infinite_translation || misses_origin {
                                            LayerComposition::Mask(vec![0; tg.px.len()])
                                        } else {
                                            LayerComposition::Unmodeled
                                        }
                                    } else if let Geom::Xf(inner, attached) = g.as_ref()
                                        && let Geom::BezierPath { figs, wind } = inner.as_ref()
                                        && attached[0] == 0.0 && attached[3] == 0.0
                                        && m[0] == 0.0 && m[3] == 0.0
                                        && attached.iter().all(|v| v.is_finite())
                                    {
                                        // Undefined composed bounds from a hollow contour prevent allocation.
                                        if matches!(g, std::borrow::Cow::Owned(_))
                                            && self::bounds(&authored, Some(&m))?.into_iter().all(f32::is_nan)
                                        {
                                            return layer_push(tg, None, o, [0.0; 4]);
                                        }
                                        if local.into_iter().all(f32::is_nan) {
                                            // The failed attached cut still copies the composed backing.
                                            LayerComposition::CopyBacking
                                        } else {
                                            exchanged_cubic_composition(figs, *wind, attached, &m, local, tg, surface)
                                        }
                                    } else if let Geom::Xf(inner, attached) = g.as_ref()
                                        && let Geom::RRect([l, _, r, _, rx, _]) = inner.as_ref()
                                        && attached[0] == 0.0 && attached[3] == 0.0
                                        && m[0] == 0.0 && m[3] == 0.0
                                        && top == f32::NEG_INFINITY && bottom == f32::INFINITY
                                    {
                                        let (l, r) = (lo(*l, *r), hi(*l, *r));
                                        let radius = rx.abs().min((r - l) * 0.5);
                                        // Test the ends of the straight edges in the attached frame.
                                        let edge_y = [l + radius, r - radius].map(|x| x * attached[1] + attached[5]);
                                        let [first, second] = edge_y;
                                        let beyond_right_guard = |infinite: f32, finite: f32| {
                                            infinite.is_infinite() && infinite * m[2] < 0.0
                                                && finite.is_finite()
                                                && finite * m[2] + m[4] > RECTANGLE_DIAGONAL_GUARD - 1.0
                                        };
                                        if edge_y.into_iter().any(f32::is_nan) {
                                            LayerComposition::Unmodeled
                                        } else if edge_y.into_iter().all(f32::is_infinite)
                                            || beyond_right_guard(first, second) || beyond_right_guard(second, first)
                                        {
                                            LayerComposition::Mask(vec![0; tg.px.len()])
                                        } else {
                                            LayerComposition::CopyBacking
                                        }
                                    } else {
                                        LayerComposition::Unmodeled
                                    };
                                    return push_layer(tg, composition, o, surface);
                                }
                            }
                            let (wind, ps) = fixed_polys(tg, &g, Frame::Antialiased, CurveClip::StrokeOrLayer, OverflowDiscard::Unsupported)?;
                            let inside = samples16(tg, &ps, wind);
                            return layer_push(tg, Some(inside), o, surface);
                        }
                        // An isolated infinity is clamped before cutting a geometric mask.
                        let r = r.map(|v| v.clamp(f32::MIN, f32::MAX));
                        let Some((wind, figs, m0)) = g.lines() else {
                            // (MEASURED, D2D.LAYER.CURVE, from the clean-room notes: a mask with
                            // curves whose bounds through the transform lie within the content
                            // bounds' is not cut, but filled as it is, its cubics cut by the
                            // fill's curve rasterizer)
                            let mb = bounds(&g, Some(&m))?;
                            let q = transformed_corners(&m, r);
                            let (ql, qt) = q.iter().fold((f32::INFINITY, f32::INFINITY), |a, p| (lo(a.0, p.0), lo(a.1, p.1)));
                            let (qr, qb) = q.iter().fold((f32::NEG_INFINITY, f32::NEG_INFINITY), |a, p| (hi(a.0, p.0), hi(a.1, p.1)));
                            let axis = m[1] == 0.0 && m[2] == 0.0;
                            hit(clause::D2D_LAYER_CURVE);
                            let wide_local = local.into_iter().any(|v| v.abs() >= FIXED_SCAN_LIMIT);
                            let finite_world = m.into_iter().all(f32::is_finite);
                            let nonfinite_world = !unbounded && !finite_world;
                            // A finite transform can exceed the curve rasterizer's
                            // range even when the mask fits in layer coordinates.
                            let device_overflow = !wide_local
                                && mb.into_iter().any(|v| !v.is_finite() || v.abs() > f32::MAX / 64.0)
                                && finite_world && !g.rejects_nonfinite_fill();
                            if nonfinite_world || (local.into_iter().all(f32::is_finite) && (wide_local || device_overflow)) {
                                let [l, t, r, b] = [lo(r[0], r[2]), lo(r[1], r[3]), hi(r[0], r[2]), hi(r[1], r[3])];
                                let frame = Frame::Antialiased;
                                let contains_mask = l <= left && t <= top && right <= r && bottom <= b;
                                let overlaps_mask = right >= l && bottom >= t && left <= r && top <= b;
                                // An explicitly nonfinite transform retains backing only through a local cut.
                                if nonfinite_world && (contains_mask || !overlaps_mask) {
                                    return layer_push(tg, Some(vec![0; tg.px.len()]), o, [0.0; 4]);
                                }
                                if contains_mask {
                                    let (wind, _, figures) = shape(&Geom::Xf(Box::new(g.clone().into_owned()), m));
                                    if curve_points(&figures).all(|(x, y)| x.is_finite() && y.is_finite()) {
                                        let inside = clip_flattened_figures_to_guard(&figures, frame, GuardAxis::X)
                                            .map(|ps| samples16(tg, &ps, wind));
                                        return layer_push(tg, inside, o, mb.map(f64::from));
                                    }
                                }
                                if (device_overflow || !contains_mask) && overlaps_mask {
                                    let (wind, _, figures) = shape(&g);
                                    if let Some(device) = cut_wide_layer_curves(&figures, [l, t, r, b], &m, nonfinite_world) {
                                        hit(clause::D2D_LAYER_CUT);
                                        let surface = figure_bounds(&device, |p| p).map(f64::from);
                                        let mut points = curve_points(&device);
                                        if points.clone().any(|(x, y)| x.is_infinite() || y.is_infinite()) {
                                            let y_overflow = points.clone().any(|(_, y)| y.is_infinite());
                                            let near = points.any(|(x, y)| x.abs().max(y.abs()) < RECTANGLE_DIAGONAL_GUARD);
                                            let inside = (y_overflow && !near).then(|| vec![0; tg.px.len()]);
                                            return layer_push(tg, inside, o, surface);
                                        }
                                        let inside = clip_flattened_figures_to_guard(&device, frame, GuardAxis::X)
                                            .map(|ps| samples16(tg, &ps, wind));
                                        return layer_push(tg, inside, o, surface);
                                    }
                                }
                            }
                            if !(axis && mb[0] >= ql && mb[1] >= qt && mb[2] <= qr && mb[3] <= qb) {
                                // (MEASURED, D2D.LAYER.CUT, from the clean-room notes: else the
                                // mask is cut by two strip clippers, x then y, in f32: a cubic
                                // within the strip kept, one leaving it flattened at 0.25 and
                                // its lines clipped)
                                hit(clause::D2D_LAYER_CUT);
                                let (wind, _, figs) = shape(&g);
                                let mode = CurveClip::StrokeOrLayer;
                                let figs = strip_clip(strip_clip(figs, 0, lo(r[0], r[2]), hi(r[0], r[2]), mode), 1, lo(r[1], r[3]), hi(r[1], r[3]), mode);
                                let a = |p: P| apply(&m, p.0, p.1);
                                let figs: Vec<Fig> = figs.into_iter().map(|f| Fig {
                                    start: a(f.start),
                                    segs: f.segs.iter().map(|s| match *s {
                                        Seg::L(p) => Seg::L(a(p)),
                                        Seg::C(p, q, u) => Seg::C(a(p), a(q), a(u)),
                                    }).collect(),
                                    closed: true,
                                }).collect();
                                let ps = fixed_curves(tg, &figs, Frame::Antialiased, mode)?;
                                let inside = samples16(tg, &ps, wind);
                                return layer_push(tg, Some(inside), o, figure_bounds(&figs, |p| p).map(f64::from));
                            }
                            let (wind, ps) = fixed_polys(tg, &g, Frame::Antialiased, CurveClip::StrokeOrLayer, OverflowDiscard::Unsupported)?;
                            let inside = samples16(tg, &ps, wind);
                            return layer_push(tg, Some(inside), o, mb.map(f64::from));
                        };
                        let quad = transformed_corners(&m, r);
                        let mask_transform = mul(&m0, &m);
                        if axis_aligned && quad.iter().all(|&(x, y)| x.is_finite() && y.is_finite())
                            && let Some([ml, mt, mr, mb]) = straight_rectangle_bounds(&figs, &mask_transform)
                        {
                            // The content cut intersects the mask in its local coordinates.
                            // A nonfinite f32 edge intersection prevents the layer allocation.
                            let (_, _, local) = shape(&g);
                            let mode = CurveClip::GeometryFill;
                            let cut = strip_clip(strip_clip(local, 0, lo(r[0], r[2]), hi(r[0], r[2]), mode),
                                1, lo(r[1], r[3]), hi(r[1], r[3]), mode);
                            if curve_points(&cut).any(|(x, y)| !x.is_finite() || !y.is_finite()) {
                                return layer_push(tg, Some(vec![0; tg.px.len()]), o, [0.0; 4]);
                            }
                            let [l, t, r, b] = corner_bounds(quad);
                            let bounds = [l.max(ml), t.max(mt), r.min(mr), b.min(mb)];
                            if bounds[0] < bounds[2] && bounds[1] < bounds[3] && layer_edge_overflow(bounds) {
                                return layer_push(tg, None, o, bounds.map(f64::from));
                            }
                        }
                        // Cut straight masks in their local space, Y then X, using the
                        // single-precision determinant for each new vertex.
                        let (_, _, local) = shape(&g);
                        let mode = CurveClip::GeometryFill;
                        let y_cut = strip_clip(local, 1, lo(r[1], r[3]), hi(r[1], r[3]), mode);
                        let failed_y_cut = curve_points(&y_cut).any(|(x, y)| !x.is_finite() || !y.is_finite());
                        let local = strip_clip(y_cut, 0, lo(r[0], r[2]), hi(r[0], r[2]), mode);
                        let device: Vec<_> = local.iter().map(|f| f.transformed(&m)).collect();
                        let (polygons, surface) = if curve_points(&local).any(|(x, y)| !x.is_finite() || !y.is_finite()) {
                            let copies = failed_mask_copies(&device, height);
                            let has_extent = copies || failed_mask_has_surface(&device);
                            // A failed Y strip or an unmixed local Y coordinate can
                            // leave no contour from which to allocate the backing rectangle.
                            if !has_extent && (failed_y_cut || m[2] == 0.0 || m[3] == 0.0) {
                                return layer_push(tg, Some(vec![0; tg.px.len()]), o, [0.0; 4]);
                            }
                            // Keep the device-space clipping path for a failed local cut.
                            let quad = quad.map(|(x, y)| (f64::from(x), f64::from(y)));
                            let polygons: Vec<_> = polys(&figs, &mask_transform).iter()
                                .map(|p| clip_convex(p, &quad)).collect();
                            let surface = polygons.iter().flatten().fold(
                                [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY],
                                |b, &(x, y)| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)],
                            );
                            if copies {
                                return layer_push(tg, None, o, surface);
                            }
                            if !has_extent {
                                return layer_push(tg, Some(vec![0; tg.px.len()]), o, surface);
                            }
                            (polygons, surface)
                        } else {
                            let bounds = figure_bounds(&device, |p| p);
                            let surface = bounds.map(f64::from);
                            let contours = device.iter().map(|f| curve_points(std::slice::from_ref(f)));
                            if scan_products_can_overflow(bounds) && finite_mask_copies(contours.clone(), height) {
                                return layer_push(tg, None, o, surface);
                            }
                            let polygons = contours.map(|points| points
                                .map(|(x, y)| (f64::from(x), f64::from(y))).collect()).collect();
                            (polygons, surface)
                        };
                        let cut: Vec<_> = polygons.into_iter()
                            .filter_map(|p| {
                                if p.iter().all(in_fixed_scan) { Some(p) } else { clip_scan_guard(&p) }
                            }).filter(|p| p.len() >= 3).collect();
                        let fixed: Vec<_> = cut.into_iter().map(|p| {
                            p.into_iter().map(|(x, y)| (Frame::Antialiased.snap(x), Frame::Antialiased.snap(y))).collect()
                        }).collect();
                        (samples16(tg, &fixed, wind), surface)
                    }
                };
                return layer_push(tg, Some(inside), o, surface);
            }
            "d2poplayer" | "d2unclip" => {
                want(1)?;
                let Some(tg) = &mut self.t else { out.push("nort".into()); return Ok(()) };
                if tg.fault.is_some() {
                    // A rejected layer push still pairs with a pop before a target copy.
                    tg.depth = tg.depth.saturating_sub(1).max(0);
                    return Ok(());
                }
                // The previous frame's stack still affects drawing, but only pushes
                // made after the current BeginDraw can be popped.
                if tg.depth == 0 {
                    hit(clause::D2D_CLIP_UNBALANCED);
                    tg.fail(D2DERR_PUSH_POP_UNBALANCED, Drawn::Kept);
                    return Ok(());
                }
                match (command, tg.stack.last()) {
                    ("d2poplayer", Some(Pushed::Layer(l))) => {
                        let l = l.clone();
                        tg.px = l.composite(&tg.px, tg.w)?;
                        tg.stack.pop();
                        tg.keep_clipped(&l.below);
                    }
                    ("d2unclip", Some(Pushed::Clip { .. })) => {
                        if let Some(Pushed::Clip { clip, before: Some(before) }) = tg.stack.pop() {
                            let previous = match tg.stack.last() {
                                Some(Pushed::Clip { clip, .. }) if clip.aa == Antialias::PerPrimitive => Some(*clip),
                                _ => None,
                            };
                            tg.finish_clip(clip, previous, &before);
                        }
                    }
                    _ => {
                        tg.fail(D2DERR_POP_CALL_DID_NOT_MATCH_PUSH, Drawn::Kept);
                        return Ok(());
                    }
                }
                tg.depth = tg.depth.checked_sub(1).ok_or(Fail::Bad)?;
            }
            _ => return Err(Fail::Bad),
        }
        Ok(())
    }

    fn stroke(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        let input = StrokeInput::parse(op, 1, 8)?;
        hit(clause::D2D_STROKE_ENUM);
        if !input.valid_enums() {
            out.push(format!("stroke hr {E_INVALIDARG:08x}"));
            return Ok(());
        }
        if !input.valid_pattern() {
            hit(clause::D2D_STROKE_DASHES);
            out.push(format!("stroke hr {E_INVALIDARG:08x}"));
            return Ok(());
        }
        // (MEASURED: any miter limit, offset and dash value is kept as given, NaN, infinite and
        // negative ones included)
        hit(clause::D2D_STROKE_VALUES);
        let StrokeInput { caps: [start, end, dash], join, miter, dash_style: style, offset, .. } = input;
        // (MEASURED: the predefined styles' patterns, in stroke widths, whatever the caps)
        let pattern = input.pattern();
        if (1..=4).contains(&style) {
            hit(clause::D2D_STROKE_PATTERN);
        }
        hit(clause::D2D_STROKE_GET);
        let mut s = format!("stroke = {start} {end} {dash} {join} {} {style} {} {}", hex(miter), hex(offset), pattern.len());
        for d in pattern {
            s += " ";
            s += &hex(*d);
        }
        out.push(s);
        Ok(())
    }

    fn sink(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        let k = &mut self.sink;
        k.made = true;
        let mut s = String::from("sink");
        let mut words = op.tok.iter().skip(1);
        while let Some(command) = words.next() {
            match command.as_str() {
                "open" => {
                    hit(clause::D2D_SINK_OPEN);
                    if k.state == SinkState::New {
                        k.state = SinkState::Open;
                        k.sink = true;
                        s += " open 00000000";
                    } else {
                        s += &format!(" open {D2DERR_WRONG_STATE:08x}");
                    }
                }
                "close" => {
                    if !k.sink {
                        s += " close -";
                    } else if k.state == SinkState::Open && !k.error && !k.infig {
                        hit(clause::D2D_SINK_CLOSE);
                        k.state = SinkState::Closed;
                        s += " close 00000000";
                    } else {
                        hit(clause::D2D_SINK_ERROR);
                        // (MEASURED: a second Close leaves the closed geometry as it was)
                        if k.state != SinkState::Closed {
                            k.state = SinkState::Failed;
                        }
                        s += &format!(" close {D2DERR_WRONG_STATE:08x}");
                    }
                }
                "count" => {
                    if k.state == SinkState::Closed {
                        hit(clause::D2D_COUNT);
                        s += &format!(" count 00000000 {} 00000000 {}", k.figs, k.segs);
                    } else {
                        // (MEASURED: D2DERR_WRONG_STATE, the counts not written)
                        hit(clause::D2D_SINK_COUNT);
                        s += &format!(" count {D2DERR_WRONG_STATE:08x} 57005 {D2DERR_WRONG_STATE:08x} 57005");
                    }
                }
                "begin" | "line" => {
                    for _ in 0..2 {
                        words.next().and_then(|word| fl(word)).ok_or(Fail::Bad)?;
                    }
                    if k.sink {
                        if k.state != SinkState::Open {
                            // (MEASURED: ignored once closed)
                            hit(clause::D2D_SINK_AFTER);
                        } else if command == "begin" {
                            if k.infig {
                                k.error = true;
                            }
                            k.infig = true;
                            k.open_segs = 0;
                        } else if !k.infig {
                            k.error = true;
                        } else {
                            k.open_segs = k.open_segs.checked_add(1).ok_or(Fail::Bad)?;
                        }
                    }
                }
                "end" => {
                    if k.sink {
                        if k.state != SinkState::Open {
                            hit(clause::D2D_SINK_AFTER);
                        } else if !k.infig {
                            k.error = true;
                        } else {
                            k.figs = k.figs.checked_add(1).ok_or(Fail::Bad)?;
                            k.segs = k.segs.checked_add(k.open_segs).and_then(|segs| segs.checked_add(1)).ok_or(Fail::Bad)?;
                        }
                        k.infig = false;
                    }
                }
                "fill" => {
                    if !matches!(words.next().map(String::as_str), Some("alt" | "wind")) {
                        return Err(Fail::Bad);
                    }
                    if k.infig || k.figs > 0 {
                        // (MEASURED: accepted after a figure; the counts are not changed)
                        hit(clause::D2D_SINK_FILL);
                    }
                }
                _ => return Err(Fail::Bad),
            }
        }
        out.push(s);
        Ok(())
    }

    fn draw(&mut self, op: &Op, out: &mut Vec<String>) -> Res<()> {
        let t = &op.tok;
        let command = t.first().ok_or(Fail::Bad)?.as_str();
        if !self.parents.is_empty() && command == "d2read" { return Err(Fail::Bad); }
        let len = t.len();
        let color = |at| color_words(t.get(at..).and_then(|words| words.first_chunk()).ok_or(Fail::Bad)?);
        match command {
            "d2target" => {
                if !self.parents.is_empty() { return Err(Fail::Bad); }
                let (w, h) = (n(op, 1)?, n(op, 2)?);
                if len != 3 || !(1..=64).contains(&w) || !(1..=64).contains(&h) {
                    return Err(Fail::Bad);
                }
                hit(clause::D2D_TARGET);
                let w = usize::try_from(w).ok().ok_or(Fail::Bad)?;
                let h = usize::try_from(h).ok().ok_or(Fail::Bad)?;
                self.t = Some(Target::new(w, h));
                out.push("target 00000000".into());
                return Ok(());
            }
            "d2aa" => {
                let al = t.get(1).and_then(|t| Antialias::parse(t)).ok_or(Fail::Bad)?;
                if len != 2 {
                    return Err(Fail::Bad);
                }
                if let Some(tg) = &mut self.t {
                    tg.st.aa = al;
                    return Ok(());
                }
            }
            "d2xform" => {
                let m = mat(op, 1)?;
                if len != 7 {
                    return Err(Fail::Bad);
                }
                if let Some(tg) = &mut self.t {
                    tg.st.m = m;
                    return Ok(());
                }
            }
            "d2clear" => {
                let mut c = color(1)?;
                if len != 5 {
                    return Err(Fail::Bad);
                }
                if let Some(tg) = &mut self.t {
                    hit(clause::D2D_CLEAR);
                    if tg.fault.is_some() {
                        return Ok(());
                    }
                    let before = tg.px.clone();
                    if tg.alpha == BitmapAlpha::Ignore {
                        c[3] = 255;
                    }
                    let p = premultiply(c);
                    tg.px.iter_mut().for_each(|q| *q = p);
                    tg.keep_clipped(&before);
                    return Ok(());
                }
            }
            "d2grad" | "d2gradg" => {
                let geometry = command == "d2gradg";
                let (first, shape) = if geometry {
                    (2, self.g.get(Self::slot(op, 1)?).ok_or(Fail::Bad)?.clone())
                } else {
                    (5, Some(Geom::Rect([f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?])))
                };
                let [kind, gamma, extend, rest @ ..] = t.get(first..).ok_or(Fail::Bad)? else {
                    return Err(Fail::Bad);
                };
                let lin = match kind.as_str() {
                    "lin" => true,
                    "rad" => false,
                    _ => return Err(Fail::Bad),
                };
                let gamma = match gamma.as_str() {
                    "22" => Gamma::Srgb,
                    "10" => Gamma::Linear,
                    _ => return Err(Fail::Bad),
                };
                let ext = Extend::parse(extend).ok_or(Fail::Bad)?;
                let (args, rest) = rest.split_at_checked(if lin { 4 } else { 6 }).ok_or(Fail::Bad)?;
                let (count, rest) = rest.split_first().ok_or(Fail::Bad)?;
                let stop_count = num(count).and_then(|n| usize::try_from(n).ok())
                    .filter(|&n| n <= 12).ok_or(Fail::Bad)?;
                let stop_fields = stop_count.checked_mul(5).ok_or(Fail::Bad)?;
                let (stops, brush) = rest.split_at_checked(stop_fields).ok_or(Fail::Bad)?;
                let (opacity, brush) = match brush {
                    [] => (1.0, None),
                    [opacity, matrix @ ..] if matrix.len() == 6 => {
                        hit(if lin { clause::D2D_GRAD_LINEAR_BRUSH } else { clause::D2D_GRAD_RADIAL_BRUSH });
                        let opacity = fl(opacity).ok_or(Fail::Bad)?;
                        (if opacity.is_nan() { 0.0 } else { opacity.clamp(0.0, 1.0) },
                            Some(floats(matrix.first_chunk().ok_or(Fail::Bad)?)?))
                    }
                    _ => return Err(Fail::Bad),
                };
                let stops = stops.as_chunks::<5>().0.iter().map(|[pos, r, g, b, a]| {
                    let c = [r, g, b, a].map(|v| num(v).map(|v| v as f32 / 255.0));
                    let [Some(r), Some(g), Some(b), Some(a)] = c else { return Err(Fail::Bad); };
                    Ok(Stop { pos: fl(pos).ok_or(Fail::Bad)?, c: [r, g, b, a] })
                }).collect::<Res<Vec<_>>>()?;
                let args = args.iter().map(|word| fl(word).ok_or(Fail::Bad)).collect::<Res<Vec<_>>>()?;
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                let Some(shape) = shape else {
                    out.push("nogeom".into());
                    return Ok(());
                };
                if stops.is_empty() {
                    hit(clause::D2D_GRAD);
                    out.push("grad 80070057".into());
                    return Ok(());
                }
                let world = tg.device_matrix();
                if world.iter().any(|v| !v.is_finite()) {
                    hit(clause::D2D_GRAD);
                    if !lin { hit(clause::D2D_GRAD_RADIAL); }
                    return Ok(());
                }
                let [a, b, c, d, x, y] = world.map(f64::from);
                if a * d - b * c == 0.0 && x.is_finite() && y.is_finite()
                    && args.iter().all(|v| v.is_finite()) {
                    // A rank-deficient world transform leaves no area to fill.
                    hit(clause::D2D_GRAD);
                    if !lin { hit(clause::D2D_GRAD_RADIAL); }
                    return Ok(());
                }
                let mut ramp = match args.as_slice() {
                    &[sx, sy, ex, ey] => {
                        let mapping = brush.as_ref().map_or(world, |brush| mul(brush, &world));
                        if mapping.iter().any(|v| !v.is_finite()) {
                            Some(Ramp::one_texel(&stops, gamma, ext, false))
                        } else {
                            Ramp::linear(&mapping, (sx, sy), (ex, ey), &stops, gamma, ext)
                        }
                    }
                    &[cx, cy, ox, oy, rx, ry] => {
                        hit(clause::D2D_GRAD_RADIAL);
                        if brush.is_some_and(|m| m.into_iter().any(|v| !v.is_finite())) {
                            Some(Ramp::one_texel(&stops, gamma, ext, true))
                        } else {
                            Ramp::radial(&world, brush.as_ref(), (cx, cy), (ox, oy), rx, ry, &stops, gamma, ext)
                        }
                    }
                    _ => return Err(Fail::Bad),
                }.ok_or(Fail::Unmodeled(open::D2D_RT))?;
                if tg.fault.is_some() {
                    return Ok(());
                }
                hit(clause::D2D_GRAD);
                if geometry && shape.rejects_nonfinite_fill() {
                    hit(clause::D2D_FILL_GEOMETRY_NONFINITE);
                    return Ok(());
                }
                if let Along::Linear { round, .. } = &mut ramp.u {
                    *round = axis_preserving(&world) && shape.is_axis_aligned_rectangle();
                }
                ramp.set_rectangle_span(&shape, &world, tg);
                // The gradient can still be sensitive to its sampling phase
                // after the rasterizer discards an overflowing figure.
                let constant = ramp.tex.first().is_some_and(|first| ramp.tex.iter().all(|pixel| pixel == first));
                let discard = if constant {
                    OverflowDiscard::Measured
                } else {
                    OverflowDiscard::Fitted
                };
                let before = tg.px.clone();
                fill_with(tg, &shape, &Paint::Ramp(&ramp, opacity), Blend::Shader, discard)?;
                tg.keep_clipped(&before);
                return Ok(());
            }
            "d2fillmesh" => {
                let words = t.get(5..).ok_or(Fail::Bad)?;
                let (triangles, remainder) = words.as_chunks::<6>();
                if !remainder.is_empty() {
                    return Err(Fail::Bad);
                }
                let color = premultiply(color(1)?);
                let triangles = triangles.iter().map(|words| {
                    let [ax, ay, bx, by, cx, cy] = floats(words)?;
                    Ok([(ax, ay), (bx, by), (cx, cy)])
                }).collect::<Res<Vec<_>>>()?;
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                hit(clause::D2D_RT_MESH);
                out.push("mesh 00000000".into());
                if tg.st.aa != Antialias::Aliased {
                    tg.fail(D2DERR_WRONG_STATE, Drawn::Kept);
                } else if tg.fault.is_none() {
                    fill_mesh(tg, &triangles, color)?;
                }
                return Ok(());
            }
            "d2fill" | "d2fillg" | "d2fillo" | "d2fillell" | "d2fillrrect" => {
                let (g, c, o) = if command == "d2fillell" {
                    if len != 9 {
                        return Err(Fail::Bad);
                    }
                    (Some(Geom::Ell([f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?])), color(5)?, 1.0)
                } else if command == "d2fillrrect" {
                    if len != 11 {
                        return Err(Fail::Bad);
                    }
                    let shape = [f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?, f(op, 5)?, f(op, 6)?];
                    (Some(Geom::RRect(shape)), color(7)?, 1.0)
                } else if command == "d2fillg" {
                    let g = Self::slot(op, 1)?;
                    let c = color(2)?;
                    if len != 6 {
                        return Err(Fail::Bad);
                    }
                    (self.g.get(g).ok_or(Fail::Bad)?.clone(), c, 1.0)
                } else {
                    let r = [f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?];
                    let c = color(5)?;
                    let o = if command == "d2fillo" { f(op, 9)? } else { 1.0 };
                    if len != if command == "d2fillo" { 10 } else { 9 } {
                        return Err(Fail::Bad);
                    }
                    (Some(Geom::Rect(r)), c, o)
                };
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                let Some(g) = g else {
                    out.push("nogeom".into());
                    return Ok(());
                };
                if matches!(command, "d2fillell" | "d2fillrrect") {
                    hit(clause::D2D_RT_FILL_PRIMITIVE);
                }
                if o != 1.0 {
                    hit(clause::D2D_OPACITY);
                }
                if tg.fault.is_some() {
                    return Ok(());
                }
                if matches!(command, "d2fillg" | "d2fillell" | "d2fillrrect")
                    && (tg.device_matrix().iter().any(|v| !v.is_finite()) || g.rejects_nonfinite_fill())
                {
                    hit(clause::D2D_FILL_GEOMETRY_NONFINITE);
                    return Ok(());
                }
                let before = tg.px.clone();
                fill(tg, &g, &Paint::Solid(premultiply_o(c, o)))?;
                tg.keep_clipped(&before);
                return Ok(());
            }
            "d2drawg" | "d2drawgstyle" | "d2drawrect" | "d2drawell" | "d2drawrrect" => {
                let (g, width_at) = match command {
                    "d2drawrect" => (Some(Geom::Rect([f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?])), 5),
                    "d2drawell" => (Some(Geom::Ell([f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?])), 5),
                    "d2drawrrect" => (Some(Geom::RRect([
                        f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?, f(op, 5)?, f(op, 6)?,
                    ])), 7),
                    _ => (self.g.get(Self::slot(op, 1)?).ok_or(Fail::Bad)?.clone(), 2),
                };
                let w = f(op, width_at)?;
                let c = color(width_at + 1)?;
                let color_end = width_at + 5;
                let style_at = match command {
                    "d2drawgstyle" => Some(color_end),
                    "d2drawrect" | "d2drawell" | "d2drawrrect" if t.get(color_end).is_some_and(|word| word == "style") => {
                        Some(color_end + 1)
                    }
                    _ if len == color_end => None,
                    _ => return Err(Fail::Bad),
                };
                let input = if let Some(at) = style_at {
                    let dash_at = at + 7;
                    let dash_at = match t.get(dash_at).map(String::as_str) {
                        None => dash_at,
                        Some("dashes") if len > dash_at + 1 => dash_at + 1,
                        _ => return Err(Fail::Bad),
                    };
                    Some(StrokeInput::parse(op, at, dash_at)?)
                } else {
                    None
                };
                let Some(tg) = &mut self.t else {
                    if input.is_some() && g.is_none() {
                        out.push("nogeom".into());
                    }
                    out.push("nort".into());
                    return Ok(());
                };
                let Some(g) = g else {
                    out.push("nogeom".into());
                    return Ok(());
                };
                if input.as_ref().is_some_and(|s| !s.valid_enums() || !s.valid_pattern()) {
                    let name = command.strip_prefix("d2").ok_or(Fail::Bad)?;
                    out.push(format!("{name} stroke hr {E_INVALIDARG:08x}"));
                    return Ok(());
                }
                if tg.fault.is_some() {
                    return Ok(());
                }
                let world = tg.device_matrix();
                if command == "d2drawrect" && input.is_none() {
                    let Geom::Rect(rect) = g else { return Err(Fail::Bad) };
                    if !w.is_finite() || rect.into_iter().chain(world).any(|v| !v.is_finite()) {
                        hit(clause::D2D_STROKE_RECT);
                        return Ok(());
                    }
                    return draw_rect_stroke(tg, rect, w, c, true);
                }
                if !w.is_finite() || world.iter().any(|v| !v.is_finite()) || g.rejects_nonfinite_fill() {
                    hit(clause::D2D_STROKE_INF);
                    return Ok(());
                }
                use super::d2dwiden::{Cap, DashContour, DashPattern, Join, widen_dashed, widen_for_draw};
                let style = input.as_ref().map(StrokeInput::style).transpose()?;
                let dashed = input.as_ref().filter(|style| style.dash_style != 0);
                let special = if dashed.is_none() {
                    if let Geom::Rect(rect) = g {
                        let join = style.map_or(Join::Miter(10.0), |stroke| stroke.join);
                        if matches!(join, Join::Miter(limit) | Join::MiterOrBevel(limit) if limit >= std::f64::consts::SQRT_2) {
                            return draw_rect_stroke(tg, rect, w, c, false);
                        }
                        Some(widen_rect(rect, w, join))
                    } else {
                        round_widen(&g, w)
                    }
                } else {
                    None
                };
                let (wind, polys, skipped_short_cubic) = if let Some(figs) = special {
                    (false, figs.into_iter().map(|(_, f)| f.transformed(&world)).collect(), false)
                } else {
                    let folded = dashed.and_then(|_| folded_dash_rectangle(&g));
                    let dashed_geometry = folded.as_ref().unwrap_or(&g);
                    let (_, round, figs) = shape(dashed_geometry);
                    if curve_points(&figs).any(|(x, y)| !x.is_finite() || !y.is_finite()) {
                        hit(clause::D2D_STROKE_INF);
                        return Ok(());
                    }
                    let (polys, skipped) = if let Some((input, style)) = dashed.zip(style) {
                        let lengths = input.pattern();
                        let contour = DashContour::for_geometry(dashed_geometry, round);
                        if lengths.iter().any(|x| x.is_nan())
                            || !contour.is_collapsed_rectangle() && lengths.iter().all(|x| *x == 0.0)
                        {
                            widen_for_draw(&figs, round, &world, w, Some(style))?
                        } else {
                            let cap = Cap::parse(input.caps[2]).ok_or(Fail::Bad)?;
                            let pattern = DashPattern { cap, lengths, offset: input.offset };
                            (widen_dashed(&figs, contour, &world, w, 0.25, style, pattern)?.figures, false)
                        }
                    } else {
                        widen_for_draw(&figs, round, &world, w, style)?
                    };
                    (true, polys, skipped)
                };
                hit(clause::D2D_STROKE_POLY);
                let before = tg.px.clone();
                fill_figs(tg, wind, &polys, &Paint::Solid(premultiply(c)), Blend::Warp, skipped_short_cubic)?;
                tg.keep_clipped(&before);
                return Ok(());
            }
            "d2bmp" | "d2bmpwic" => {
                let from_wic = command == "d2bmpwic";
                let i = n(op, 1)?;
                let (w, h) = (n(op, 2)?, n(op, 3)?);
                let mut words = t.get(4..).ok_or(Fail::Bad)?;
                let source = words.first().map(String::as_str);
                let alpha_only = source == Some("a8");
                let bgr = from_wic && source == Some("bgr");
                let straight_bgra = from_wic && source == Some("straight-bgra");
                if alpha_only || bgr || straight_bgra {
                    words = words.split_first().ok_or(Fail::Bad)?.1;
                }
                let null_properties = from_wic && words.first().is_some_and(|word| word == "nullprops");
                let mut format_matches = true;
                if null_properties {
                    words = words.split_first().ok_or(Fail::Bad)?.1;
                } else if let [flag, format, rest @ ..] = words && from_wic && flag == "format" {
                    format_matches = match format.as_str() {
                        "unknown" => true,
                        "a8" => alpha_only,
                        "bgra" => !alpha_only,
                        _ => return Err(Fail::Bad),
                    };
                    words = rest;
                }
                let mut alpha = if let [flag, alpha, rest @ ..] = words && !null_properties && flag == "alpha" {
                    words = rest;
                    BitmapAlpha::parse(alpha).ok_or(Fail::Bad)?
                } else if from_wic {
                    BitmapAlpha::Unknown
                } else {
                    BitmapAlpha::Premultiplied
                };
                if let [flag, x, y, rest @ ..] = words && from_wic && flag == "wicdpi" {
                    // The imported bitmap's DPI comes from its Direct2D properties.
                    fl(x).ok_or(Fail::Bad)?;
                    fl(y).ok_or(Fail::Bad)?;
                    words = rest;
                }
                let dpi = if let [flag, x, y, rest @ ..] = words && !null_properties && flag == "dpi" {
                    words = rest;
                    (fl(x).ok_or(Fail::Bad)?, fl(y).ok_or(Fail::Bad)?)
                } else if from_wic {
                    (0.0, 0.0)
                } else {
                    (96.0, 96.0)
                };
                let bytes_per_pixel = if alpha_only { 1 } else { 4 };
                let [hexs] = words else { return Err(Fail::Bad); };
                let slot = Self::bitmap_slot(i)?;
                let dimension = |value| usize::try_from(value).ok().filter(|size| (1..=16).contains(size)).ok_or(Fail::Bad);
                let (w, h) = (dimension(w)?, dimension(h)?);
                let hex_len = w.checked_mul(h).and_then(|count| count.checked_mul(bytes_per_pixel))
                    .and_then(|bytes| bytes.checked_mul(2)).ok_or(Fail::Bad)?;
                if hexs.len() != hex_len {
                    return Err(Fail::Bad);
                }
                let bytes = bitmap_bytes(hexs)?;
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                hit(if from_wic { clause::D2D_BITMAP_WIC } else { clause::D2D_BITMAP });
                let destination = tg.bitmaps.get_mut(slot).ok_or(Fail::Bad)?;
                *destination = None;
                let dpi = if null_properties {
                    (96.0, 96.0)
                } else if dpi == (0.0, 0.0) {
                    tg.dpi
                } else {
                    dpi
                };
                if from_wic && alpha == BitmapAlpha::Unknown {
                    alpha = if alpha_only || straight_bgra {
                        BitmapAlpha::Straight
                    } else if bgr {
                        BitmapAlpha::Ignore
                    } else {
                        BitmapAlpha::Premultiplied
                    };
                }
                let supported_alpha = match alpha {
                    BitmapAlpha::Premultiplied => !bgr,
                    BitmapAlpha::Straight => alpha_only,
                    BitmapAlpha::Ignore => !alpha_only,
                    BitmapAlpha::Unknown => false,
                };
                let failure = if !(dpi.0 > 0.0 && dpi.1 > 0.0) {
                    Some(E_INVALIDARG)
                } else if !supported_alpha {
                    Some(WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT)
                } else {
                    (!format_matches).then_some(E_INVALIDARG)
                };
                if let Some(hr) = failure {
                    out.push(format!("bmp {hr:08x}"));
                    return Ok(());
                }
                let px = if alpha_only {
                    bytes.into_iter().map(|alpha| [0, 0, 0, alpha]).collect()
                } else {
                    bytes.as_chunks::<4>().0.to_vec()
                };
                *destination = Some(Bitmap { alpha_only, alpha, w, h, dpi, px });
                out.push("bmp 00000000".into());
                return Ok(());
            }
            "d2bmpinfo" => {
                let slot = Self::bitmap_slot(n(op, 1)?)?;
                if len != 2 {
                    return Err(Fail::Bad);
                }
                let Some(tg) = &self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                let Some(bmp) = tg.bitmaps.get(slot).ok_or(Fail::Bad)? else {
                    out.push("nobmp".into());
                    return Ok(());
                };
                hit(clause::D2D_BITMAP);
                let [width, height] = bmp.dip_size();
                let (x, y) = bmp.dpi;
                let format = if bmp.alpha_only { 65 } else { 87 };
                out.push(format!("bmpinfo size {} {} px {} {} dpi {} {} fmt {format} {}",
                    hex(width), hex(height), bmp.w, bmp.h, hex(x), hex(y), bmp.alpha as u32));
                return Ok(());
            }
            "d2bmpcopy" | "d2bmprt" => {
                let from_target = command == "d2bmprt";
                let dst = Self::bitmap_slot(n(op, 1)?)?;
                let src = if from_target { None } else { Some(Self::bitmap_slot(n(op, 2)?)?) };
                let mut at = if from_target { 2usize } else { 3usize };
                let mut coords = |count: usize| -> Res<Option<Vec<usize>>> {
                    if t.get(at).is_some_and(|word| word == "null") {
                        at = at.saturating_add(1);
                        return Ok(None);
                    }
                    let end = at.checked_add(count).ok_or(Fail::Bad)?;
                    let values = t.get(at..end).ok_or(Fail::Bad)?.iter().map(|word| Self::bitmap_coord(word))
                        .collect::<Res<Vec<_>>>()?;
                    at = end;
                    Ok(Some(values))
                };
                let point = coords(2)?;
                let rect = coords(4)?;
                if at != len {
                    return Err(Fail::Bad);
                }
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                let Some(destination) = tg.bitmaps.get(dst).ok_or(Fail::Bad)? else {
                    out.push("nobmp".into());
                    return Ok(());
                };
                let output = if let Some(src) = src {
                    let Some(source) = tg.bitmaps.get(src).ok_or(Fail::Bad)? else {
                        out.push("nobmp".into());
                        return Ok(());
                    };
                    let same_format = source.alpha_only == destination.alpha_only
                        && (source.alpha_only || source.alpha == destination.alpha);
                    (src == dst || !same_format).then_some(E_INVALIDARG)
                } else {
                    match tg.fault {
                        Some(fault) if fault.hr != D2DERR_LAYER_ALREADY_IN_USE => Some(fault.hr),
                        _ if tg.depth != 0 => Some(D2DERR_RENDER_TARGET_HAS_LAYER_OR_CLIPRECT),
                        Some(fault) => Some(fault.hr),
                        None => (destination.alpha_only != tg.alpha_only
                            || (!tg.alpha_only && destination.alpha != tg.alpha)).then_some(E_INVALIDARG),
                    }
                };
                hit(clause::D2D_BITMAP);
                let verb = if from_target { "bmprt" } else { "bmpcopy" };
                if let Some(hr) = output {
                    out.push(format!("{verb} {hr:08x}"));
                    return Ok(());
                }

                // Snapshot a bitmap source before borrowing its destination slot.
                let pixels;
                let (source_w, source_h) = if let Some(src) = src {
                    let bitmap = tg.bitmaps.get(src).and_then(Option::as_ref).ok_or(Fail::Bad)?;
                    pixels = bitmap.px.clone();
                    (bitmap.w, bitmap.h)
                } else {
                    pixels = tg.bitmap_pixels();
                    (tg.w, tg.h)
                };
                let [x, y] = match point.as_deref() {
                    Some(&[x, y]) => [x, y],
                    None => [0, 0],
                    Some(_) => return Err(Fail::Bad),
                };
                let [l, t, r, b] = match rect.as_deref() {
                    Some(&[l, t, r, b]) => [l, t, r, b],
                    None => [0, 0, source_w, source_h],
                    Some(_) => return Err(Fail::Bad),
                };
                let width = r.min(source_w).saturating_sub(l).min(destination.w.saturating_sub(x));
                let height = b.min(source_h).saturating_sub(t).min(destination.h.saturating_sub(y));
                if width != 0 && height != 0 {
                    let destination = tg.bitmaps.get_mut(dst).and_then(Option::as_mut).ok_or(Fail::Bad)?;
                    let source_rows = pixels.chunks_exact(source_w).skip(t).take(height);
                    let destination_rows = destination.px.chunks_exact_mut(destination.w).skip(y).take(height);
                    if source_rows.len() != height || destination_rows.len() != height {
                        return Err(Fail::Bad);
                    }
                    let source_end = l.checked_add(width).ok_or(Fail::Bad)?;
                    let destination_end = x.checked_add(width).ok_or(Fail::Bad)?;
                    for (source, dest) in source_rows.zip(destination_rows) {
                        let source = source.get(l..source_end).ok_or(Fail::Bad)?;
                        dest.get_mut(x..destination_end).ok_or(Fail::Bad)?.copy_from_slice(source);
                    }
                }
                out.push(format!("{verb} 00000000"));
                return Ok(());
            }
            "d2bmpmem" => {
                let slot = Self::bitmap_slot(n(op, 1)?)?;
                let (rect, pitch, hex) = match t.get(2..).ok_or(Fail::Bad)? {
                    [whole, pitch, hex] if whole == "null" => (None, pitch, hex),
                    [l, t, r, b, pitch, hex] => (Some([
                        Self::bitmap_coord(l)?, Self::bitmap_coord(t)?,
                        Self::bitmap_coord(r)?, Self::bitmap_coord(b)?,
                    ]), pitch, hex),
                    _ => return Err(Fail::Bad),
                };
                let pitch = Self::bitmap_coord(pitch)?;
                if hex.len() % 2 != 0 {
                    return Err(Fail::Bad);
                }
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                let Some(bmp) = tg.bitmaps.get_mut(slot).ok_or(Fail::Bad)? else {
                    out.push("nobmp".into());
                    return Ok(());
                };
                let [l, t, r, b] = rect.unwrap_or([0, 0, bmp.w, bmp.h]);
                if l >= r || t >= b || r > bmp.w || b > bmp.h {
                    return Err(Fail::Bad);
                }
                let rows = b.checked_sub(t).ok_or(Fail::Bad)?;
                let pixel_size = if bmp.alpha_only { 1 } else { 4 };
                let row_bytes = r.checked_sub(l).and_then(|width| width.checked_mul(pixel_size)).ok_or(Fail::Bad)?;
                let required = rows.saturating_sub(1).checked_mul(pitch)
                    .and_then(|start| start.checked_add(row_bytes)).ok_or(Fail::Bad)?;
                if required > hex.len() / 2
                    || !hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                {
                    return Err(Fail::Bad);
                }
                let bytes = bitmap_bytes(hex)?;
                hit(clause::D2D_BITMAP);
                let destination = bmp.px.chunks_exact_mut(bmp.w).skip(t).take(rows);
                if destination.len() != rows {
                    return Err(Fail::Bad);
                }
                for (row, dest) in destination.enumerate() {
                    let start = row.checked_mul(pitch).ok_or(Fail::Bad)?;
                    let end = start.checked_add(row_bytes).ok_or(Fail::Bad)?;
                    let source = bytes.get(start..end).ok_or(Fail::Bad)?;
                    let dest = dest.get_mut(l..r).ok_or(Fail::Bad)?;
                    if bmp.alpha_only {
                        for (pixel, &alpha) in dest.iter_mut().zip(source) {
                            *pixel = [0, 0, 0, alpha];
                        }
                    } else {
                        dest.copy_from_slice(source.as_chunks::<4>().0);
                    }
                }
                out.push("bmpmem 00000000".into());
                return Ok(());
            }
            "d2opacitymask" => {
                let slot = Self::bitmap_slot(n(op, 1)?)?;
                if !matches!(t.get(2).map(String::as_str), Some("graphics" | "natural" | "gdi")) {
                    return Err(Fail::Bad);
                }
                let color = color(3)?;
                let mut words = t.get(7..).ok_or(Fail::Bad)?;
                let destination = optional_floats::<4>(&mut words)?;
                let source = optional_floats::<4>(&mut words)?;
                if !words.is_empty() {
                    return Err(Fail::Bad);
                }
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                if tg.fault.is_some() {
                    return Ok(());
                }
                let Some(bmp) = tg.bitmaps.get(slot).ok_or(Fail::Bad)?.clone() else { return Ok(()) };
                if tg.st.aa != Antialias::Aliased {
                    tg.fail(D2DERR_WRONG_STATE, Drawn::Kept);
                    return Ok(());
                }
                hit(clause::D2D_OPACITY);
                let [w, h] = bmp.pixel_size();
                let full = [0.0, 0.0, w, h];
                let order = |[l, t, r, b]: [f32; 4]| [lo(l, r), lo(t, b), hi(l, r), hi(t, b)];
                if !bmp.has_drawable_size() {
                    return Ok(());
                }
                let Some((src, [left, top, right, bottom])) = bmp.sampling_rect(source) else { return Ok(()) };
                let (w, h) = (right - left, bottom - top);
                let dst = destination.map_or([0.0, 0.0, w, h], order);
                let world = tg.device_matrix();
                if dst.into_iter().chain(world).any(|v| !v.is_finite())
                    || dst[2] <= dst[0] || dst[3] <= dst[1]
                {
                    return Ok(());
                }
                let sx = (dst[2] - dst[0]) / (src[2] - src[0]);
                let sy = (dst[3] - dst[1]) / (src[3] - src[1]);
                let map = [sx, 0.0, 0.0, sy, dst[0] - src[0] * sx, dst[1] - src[1] * sy];
                // Evaluate the inverse at device pixel centers.
                let source_to_device = mul(&map, &world);
                let mut to_device = source_to_device;
                to_device[4] -= 0.5;
                to_device[5] -= 0.5;
                let Some(inverse) = inverse_matrix(&to_device) else { return Ok(()) };
                let [_, _, _, _, x, y] = inverse;
                let texel_centers = unit_axis_transform(&inverse)
                    && (x - 0.5).fract() == 0.0 && (y - 0.5).fract() == 0.0;
                let constant_alpha = bmp.alpha == BitmapAlpha::Ignore
                    || bmp.px.iter().all(|pixel| pixel[3] == bmp.px[0][3]);
                let mut basis = None;
                // A zero-alpha brush has the same contribution for every sampled mask.
                if !texel_centers && !constant_alpha && color[3] != 0 {
                    let bounded_color = color.into_iter().all(|c| (0..=255).contains(&c)).then_some(color);
                    // The scale uses the source rectangle after clipping to the bitmap.
                    // Power-of-two extents and ratios preserve dyadic sample positions
                    // through the inverse, within the bounded binary32 coordinate grid.
                    let dyadic_scale = |scale| matches!(scale, 0.5 | 1.0 | 2.0 | 4.0 | 8.0 | 16.0);
                    let dyadic_dpi = |dpi| matches!(dpi, 48.0 | 96.0 | 192.0 | 384.0);
                    let on_grid = |v: f32, steps: f32| v.abs() <= 512.0 && (v * steps).fract() == 0.0;
                    let within_grid = |v| on_grid(v, 16.0);
                    let power_of_two_extents = bmp.w.is_power_of_two() && bmp.h.is_power_of_two();
                    let translation_grid = if power_of_two_extents { 2048.0 } else { 4096.0 };
                    let between_weights = |scale: f32, offset: f32, round, visible: Option<(f64, i32, i32)>| {
                        let fractional_bits = if visible.is_some() { 6 } else { 4 };
                        let unit = 1_u8.wrapping_shl(fractional_bits);
                        let ticks = scale * f32::from(unit);
                        if !(0.25..=16.0).contains(&scale) || !(-512.0..=512.0).contains(&offset) {
                            return None;
                        }
                        if ticks.fract() != 0.0 || (offset * translation_grid).fract() != 0.0 {
                            // A cropped rectangle can have a non-dyadic scale.
                            // Check its visible pixel centers against the device-space
                            // distance between consecutive filter weight boundaries.
                            let (margin, first, end) = visible?;
                            let period = f64::from(scale) / 256.0;
                            let half_period = if round { period * 0.5 } else { 0.0 };
                            return Some((first..end).all(|i| {
                                let center = f64::from(i) + 0.5;
                                let residue = (center - f64::from(offset) - half_period).rem_euclid(period);
                                residue.min(period - residue) > margin
                            }));
                        }
                        // Reduce the scale to its smallest dyadic denominator.
                        let ticks = ticks as i32;
                        let shift = ticks.trailing_zeros().min(fractional_bits);
                        let denominator = unit.wrapping_shr(shift);
                        if denominator > 4 && visible.is_none() {
                            return None;
                        }
                        let numerator = ticks.wrapping_shr(shift);
                        let denominator = f64::from(denominator);
                        let steps = if round { 512.0 } else { 256.0 };
                        let origin = f64::from(offset) * (steps * denominator);
                        // For scale N/D, pixel centers advance by steps*D/N.
                        // The floor changes at integer weights and nearest at odd
                        // half-weights. The pixel center and half-texel offsets
                        // vanish modulo the power of two shared by the step and N
                        // (2N for nearest), so only the translation contributes.
                        let (period, boundary) = if round {
                            (numerator.wrapping_mul(2), numerator)
                        } else {
                            (numerator, 0)
                        };
                        let spacing = f64::from(1_i32.wrapping_shl(period.trailing_zeros()));
                        let residue = (origin + f64::from(boundary)).rem_euclid(spacing);
                        let clearance = residue.min(spacing - residue) / (steps * denominator);
                        let Some((margin, first, end)) = visible else { return Some(clearance > 0.0) };
                        if clearance > margin {
                            return Some(true);
                        }
                        // For a finite draw only the centers in its visible interval
                        // can reach a boundary. Visit at most one full weight period.
                        let period = f64::from(period);
                        let step = steps * denominator;
                        let count = end.saturating_sub(first).min((period / spacing) as i32);
                        Some((0..count).all(|i| {
                            let center = f64::from(first.saturating_add(i)) + 0.5;
                            let residue = (center * step - origin - f64::from(boundary)).rem_euclid(period);
                            residue.min(period - residue) > margin * step
                        }))
                    };
                    let rounding = opacity_mask_weight_rounding(&bmp);
                    let exact_phase = |sx, sy, x, y, [round_x, round_y]: [bool; 2]| {
                        (power_of_two_extents && dyadic_scale(sx) && dyadic_scale(sy)
                            && within_grid(x) && within_grid(y))
                            || (between_weights(sx, x, round_x, None) == Some(true)
                                && between_weights(sy, y, round_y, None) == Some(true))
                    };
                    let [a, b, c, d, tx, ty] = source_to_device;
                    let (device_sx, device_sy, device_rounding) = if b == 0.0 && c == 0.0 {
                        (a.abs(), d.abs(), rounding)
                    } else {
                        let [round_x, round_y] = rounding;
                        (c.abs(), b.abs(), [round_y, round_x])
                    };
                    let scaled_axes = axis_preserving(&world) && world[..4].iter().all(|v| {
                        matches!(v.abs(), 0.0 | 0.25 | 0.5 | 1.0 | 2.0 | 4.0)
                    });
                    // A single shear with dyadic diagonal factors has a dyadic inverse.
                    let shear = |off_axis: f32, diagonal: f32| {
                        let ratio = (off_axis / diagonal).abs();
                        ratio > 0.0 && ratio <= 2.0 && (ratio * 8.0).fract() == 0.0
                    };
                    let dyadic_shear = dyadic_scale(a.abs()) && dyadic_scale(d.abs())
                        && ((b == 0.0 && shear(c, d)) || (c == 0.0 && shear(b, a)));
                    // Equal-magnitude diagonals with orthogonal columns have a
                    // power-of-two determinant after removing the two axis scales.
                    let diagonal_scale = |v: f32| {
                        matches!(v.abs(), 0.125 | 0.25 | 0.5 | 1.0 | 2.0 | 4.0 | 8.0 | 16.0 | 32.0)
                    };
                    let diagonal_axes = diagonal_scale(a) && diagonal_scale(c)
                        && a.abs().to_bits() == b.abs().to_bits()
                        && c.abs().to_bits() == d.abs().to_bits();
                    let fine_grid = |v: f32| v.abs() <= 512.0 && (v * 128.0).fract() == 0.0;
                    let affine_phase = power_of_two_extents && (dyadic_shear || diagonal_axes)
                        && src.into_iter().all(within_grid)
                        && [tx, ty, world[4], world[5]].into_iter().all(fine_grid);
                    let origin_bound = || {
                        let [wx, wy, vx, vy, ox, oy] = world.map(f64::from);
                        let origin_x = f64::from(dst[0].abs()) + f64::from(src[0] * sx);
                        let origin_y = f64::from(dst[1].abs()) + f64::from(src[1] * sy);
                        [
                            wx.abs() * origin_x + vx.abs() * origin_y + ox.abs(),
                            wy.abs() * origin_x + vy.abs() * origin_y + oy.abs(),
                        ]
                    };
                    let measured_dpi = |v: f32| (48.0..=384.0).contains(&v) && (v / 24.0).fract() == 0.0;
                    let measured_dpis = [bmp.dpi.0, bmp.dpi.1, tg.dpi.0, tg.dpi.1].into_iter().all(measured_dpi);
                    let visible_samples = || {
                        let [Ok(w), Ok(h)] = [tg.w, tg.h].map(u16::try_from) else { return None };
                        let [cl, ct, cr, cb] = tg.clipped_surface();
                        let [Ok(cl), Ok(ct), Ok(cr), Ok(cb)] = [cl, ct, cr, cb].map(i32::try_from) else { return None };
                        let [left, top, right, bottom] = rectangle_bounds(dst, &world);
                        let x = opacity_mask_visible_axis(left, right, w);
                        let y = opacity_mask_visible_axis(top, bottom, h);
                        Some([x.start.max(cl)..x.end.min(cr), y.start.max(ct)..y.end.min(cb)])
                    };
                    let bounded_axis_phase = || {
                        if !measured_dpis
                            || !axis_preserving(&world)
                            || !world[..4].iter().all(|value| value.abs() <= 4.0 && (value * 4.0).fract() == 0.0)
                            || !src.into_iter().chain(world[4..].iter().copied()).all(within_grid)
                        {
                            return false;
                        }
                        let [Ok(w), Ok(h)] = [tg.w, tg.h].map(u16::try_from) else { return false };
                        let [x, y] = origin_bound();
                        // Bound the device-space effect of binary32 operations
                        // using the inputs before cancellation and the target span.
                        let error = |extent, origin| {
                            32.0 * f64::from(f32::EPSILON) * (1.0 + f64::from(extent) + origin)
                        };
                        let [rx, ry] = device_rounding;
                        let Some(visible) = visible_samples() else { return false };
                        let [xs, ys] = &visible;
                        if let (Some(clear_x), Some(clear_y)) = (
                            between_weights(device_sx, tx, rx, Some((error(w, x), xs.start, xs.end))),
                            between_weights(device_sy, ty, ry, Some((error(h, y), ys.start, ys.end))),
                        ) {
                            let (ignores_x, ignores_y) = if b == 0.0 && c == 0.0 {
                                (opacity_mask_ignores_x(&bmp), opacity_mask_ignores_y(&bmp))
                            } else {
                                (opacity_mask_ignores_y(&bmp), opacity_mask_ignores_x(&bmp))
                            };
                            if (clear_x || ignores_x) && (clear_y || ignores_y) {
                                return true;
                            }
                        }
                        dst.into_iter().all(within_grid)
                            && (0.25..=16.0).contains(&device_sx)
                            && (0.25..=16.0).contains(&device_sy)
                            && opacity_mask_affine_ratio_clear(
                                source_to_device, [x, y], tg, &visible, rounding, &bmp, bounded_color,
                            )
                    };
                    let axis_phase = src.into_iter().chain(world[4..].iter().copied()).all(within_grid)
                        // Retain the established bound on the local origin for unit transforms.
                        && ((unit_axis_transform(&world) && exact_phase(sx, sy, map[4], map[5], rounding))
                            || (scaled_axes && exact_phase(device_sx, device_sy, tx, ty, device_rounding)));
                    let separated_phase = || {
                        if axis_preserving(&world) || tg.w > 64 || tg.h > 64 || !measured_dpis
                            || !src.into_iter().all(within_grid)
                            || !(0.125..=64.0).contains(&sx) || !(0.125..=64.0).contains(&sy)
                            || !world[..4].iter().all(|v| v.abs() <= 8.0 && (v * 32.0).fract() == 0.0)
                        {
                            return false;
                        }
                        let exact_scale = |value: f32, start, end, first, last| {
                            (value * 8.0).fract() == 0.0
                                && (f64::from(end) - f64::from(start)).to_bits()
                                    == (f64::from(value) * (f64::from(last) - f64::from(first))).to_bits()
                        };
                        let origin = origin_bound();
                        let target = [tg.w, tg.h];
                        let Some(visible) = visible_samples() else { return false };
                        if exact_scale(sx, dst[0], dst[2], src[0], src[2])
                            && exact_scale(sy, dst[1], dst[3], src[1], src[3])
                            && opacity_mask_phase_clear(source_to_device, origin, target, &visible, rounding, &bmp)
                        {
                            return true;
                        }
                        dst.into_iter().chain(world[4..].iter().copied()).all(within_grid)
                            && opacity_mask_affine_ratio_clear(source_to_device, origin, tg, &visible, rounding, &bmp, bounded_color)
                    };
                    // A unit translation of the full power-of-two bitmap preserves
                    // every bit of the 1/256 weight grid through normalization.
                    let translated = power_of_two_extents && source.is_none()
                        && matches!(bmp.dpi, (96.0, 96.0)) && matches!(world, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
                        && matches!((sx, sy), (1.0, 1.0)) && dst.into_iter().all(|v| on_grid(v, 256.0));
                    // Test the normalized basis directly for bounded, axis-preserving
                    // maps, including reflected and exchanged axes at a filter tie.
                    let dip_src = [left, top, right, bottom];
                    if axis_preserving(&world)
                        && [bmp.w, bmp.h, tg.w, tg.h].into_iter().all(|size| size <= 64)
                        && [bmp.dpi.0, bmp.dpi.1, tg.dpi.0, tg.dpi.1].into_iter().all(|v| (48.0..=384.0).contains(&v))
                        && dip_src.into_iter().chain(dst).chain(world).all(|v| v.abs() <= 512.0)
                        && [device_sx, device_sy].into_iter().all(|s| (0.25..=16.0).contains(&s))
                    {
                        basis = opacity_mask_basis(dip_src, dst, &world, bmp.dip_size());
                    }
                    // The sampler replicates WARP's own arithmetic: coefficients through
                    // the plane setup below, separately rounded multiply-adds, fixed
                    // point weights. The exactness families remain as documentation of
                    // where the replication was first proven; the filtered path is exact
                    // throughout the measured grid (d2dlimits opacity-mask-filtered-*).
                    let exact_filter = basis.is_some() || translated || (dyadic_dpi(bmp.dpi.0) && dyadic_dpi(bmp.dpi.1)
                        && (axis_phase || affine_phase)) || separated_phase() || bounded_axis_phase();
                    let _ = exact_filter;
                }
                // For aligned samples WARP transforms the pixel center in normalized
                // texture space first. Inverting after shifting by half a pixel changes
                // which side of a texel center the f32 sample lands on.
                let normalized = if let Some(inverse) = basis {
                    Some(MaskMap::NormalizedAligned(inverse))
                } else if texel_centers {
                    let mut aligned = map;
                    aligned[0] *= full[2];
                    aligned[3] *= full[3];
                    inverse_matrix(&mul(&aligned, &world)).map(MaskMap::NormalizedAligned)
                } else if !constant_alpha && bmp.dpi != (96.0, 96.0) {
                    // Fit the filtered path in normalized texture space. Build the local
                    // transform in DIPs, then apply the full bitmap's logical extent.
                    let sx = (dst[2] - dst[0]) / w;
                    let sy = (dst[3] - dst[1]) / h;
                    let [width, height] = bmp.dip_size();
                    let filtered = [sx * width, 0.0, 0.0, sy * height, dst[0] - left * sx, dst[1] - top * sy];
                    inverse_matrix(&mul(&filtered, &world)).map(|inv| {
                        let [a, b, c, d, tx, ty] = inv;
                        // The floor-rounded sampler variant (power-of-two bitmap) carries
                        // the coefficients through the value truncation of the plane setup;
                        // the nearest-even variant keeps the inverse values exact.
                        let floor_variant = bmp.w.is_power_of_two() && bmp.h.is_power_of_two();
                        let [a, b, c, d] = if floor_variant {
                            [(a + tx) - tx, (b + ty) - ty, (c + tx) - tx, (d + ty) - ty]
                        } else {
                            [a, b, c, d]
                        };
                        // WARP's scan conversion walks scanlines incrementally: the base
                        // attribute is evaluated at the first covered pixel center of the
                        // first scanline, then accumulated by the y coefficient per row.
                        let x0 = world[0] * dst[0] + world[2] * dst[1] + world[4];
                        let y0 = world[1] * dst[0] + world[3] * dst[1] + world[5];
                        let xa = (x0 - 0.5).ceil() + 0.5;
                        let ya = (y0 - 0.5).ceil();
                        let u0 = a * xa + c * (ya + 0.5) + tx;
                        let v0 = b * xa + d * (ya + 0.5) + ty;
                        MaskMap::NormalizedFilteredV([a, b, c, d, tx, ty], [xa, ya, u0, v0])
                    })
                } else {
                    None
                };
                let paint = Paint::OpacityMask { bmp: &bmp, map: normalized.unwrap_or(MaskMap::Texels(inverse)), color };
                let before = tg.px.clone();
                fill_with(tg, &Geom::Rect(dst), &paint, Blend::Warp, OverflowDiscard::Unsupported)?;
                tg.keep_clipped(&before);
                return Ok(());
            }
            "d2drawbmp" | "d2bbrush" => {
                let i = n(op, 1)?;
                let draw = command == "d2drawbmp";
                let word = |k: usize| t.get(k).map(String::as_str).unwrap_or("");
                let destination = if draw && word(2) == "null" {
                    None
                } else {
                    Some([f(op, 2)?, f(op, 3)?, f(op, 4)?, f(op, 5)?])
                };
                let (o, interp, ext, rest) = if draw {
                    let (alpha, filter, source) = if destination.is_none() { (3, 4, 5) } else { (6, 7, 8) };
                    (f(op, alpha)?, Interp::parse(word(filter)).ok_or(Fail::Bad)?, (Extend::Clamp, Extend::Clamp), source)
                } else {
                    let ext = (Extend::parse(word(6)).ok_or(Fail::Bad)?, Extend::parse(word(7)).ok_or(Fail::Bad)?);
                    (1.0, Interp::parse(word(8)).ok_or(Fail::Bad)?, ext, 9)
                };
                let fields = t.get(rest..).ok_or(Fail::Bad)?;
                let extra = if fields.is_empty() { None } else if fields.len() == if draw { 4 } else { 6 } {
                    Some(fields.iter().map(|word| fl(word).ok_or(Fail::Bad)).collect::<Res<Vec<f32>>>()?)
                } else {
                    return Err(Fail::Bad);
                };
                let slot = Self::bitmap_slot(i)?;
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                let Some(bmp) = tg.bitmaps.get(slot).ok_or(Fail::Bad)? else { return Ok(()) };
                if tg.fault.is_some() {
                    return Ok(());
                }
                if bmp.alpha_only {
                    tg.fail(WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT, Drawn::Kept);
                    return Ok(());
                }
                if !bmp.has_drawable_size() {
                    return Ok(());
                }
                let bmp = bmp.clone();
                let world = tg.device_matrix();
                let (r, place, opacity) = if draw {
                    hit(match interp {
                        Interp::Nearest => clause::D2D_BITMAP_NEAREST,
                        Interp::Linear => clause::D2D_BITMAP_LINEAR,
                    });
                    // (MEASURED, bmpx-0, bmpsrcfit-*, bmpsrcmore-*: the source rectangle is put in order, then
                    // each side past the bitmap is moved onto it, the destination rectangle
                    // staying, so what is left stretches over all of it; a side moved past the
                    // other turns the rectangle round onto the texels beyond that edge, which the
                    // clamp repeats, either interpolation; one of no width or height draws nothing)
                    hit(clause::D2D_BITMAP_SRC);
                    let source = extra.as_deref().map(|e| [e[0], e[1], e[2], e[3]]);
                    let Some((src, [left, top, right, bottom])) = bmp.sampling_rect(source) else { return Ok(()) };
                    let r = match destination {
                        Some([l, t, r, b]) if [l, t, r, b].into_iter().all(f32::is_finite) =>
                            [lo(l, r), lo(t, b), hi(l, r), hi(t, b)],
                        Some(_) => return Ok(()),
                        None => [0.0, 0.0, right - left, bottom - top],
                    };
                    if r[2] <= r[0] || r[3] <= r[1] {
                        return Ok(());
                    }
                    let opacity = if o.is_nan() { 0.0 } else { o.clamp(0.0, 1.0) };
                    let place = if world == IDENTITY {
                        Place::Rect { dst: r, src }
                    } else {
                        let (sx, sy) = ((r[2] - r[0]) / (src[2] - src[0]), (r[3] - r[1]) / (src[3] - src[1]));
                        let bm = [sx, 0.0, 0.0, sy, r[0] - src[0] * sx, r[1] - src[1] * sy];
                        Place::Brush { m: mul(&bm, &world), world }
                    };
                    (r, place, opacity)
                } else {
                    hit(clause::D2D_BBRUSH);
                    let mut m = extra.as_deref().map_or(IDENTITY, |e| [e[0], e[1], e[2], e[3], e[4], e[5]]);
                    let sx = 96.0 / bmp.dpi.0;
                    let sy = 96.0 / bmp.dpi.1;
                    m[0] *= sx;
                    m[1] *= sx;
                    m[2] *= sy;
                    m[3] *= sy;
                    (destination.ok_or(Fail::Bad)?, Place::Brush { m: mul(&m, &world), world }, 1.0)
                };
                let paint = Paint::Bitmap { bmp: &bmp, place, ext, interp, opacity };
                let before = tg.px.clone();
                fill(tg, &Geom::Rect(r), &paint)?;
                tg.keep_clipped(&before);
                return Ok(());
            }
            "d2line" => {
                let v = [f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?, f(op, 5)?];
                let c = color(6)?;
                if len != 10 {
                    return Err(Fail::Bad);
                }
                let Some(tg) = &mut self.t else {
                    out.push("nort".into());
                    return Ok(());
                };
                if tg.fault.is_some() {
                    return Ok(());
                }
                let world = tg.device_matrix();
                let h = v[4] * 0.5;
                // (MEASURED, D2D.STROKE.LINE: a line with flat caps is the rectangle of its
                // length and the width about it)
                hit(clause::D2D_STROKE_LINE);
                if v.into_iter().chain(world).any(|value| !value.is_finite()) {
                    return Ok(());
                }
                let (dx, dy) = (v[2] - v[0], v[3] - v[1]);
                let length = (dx * dx + dy * dy).sqrt();
                if length == 0.0 || !length.is_finite() {
                    return Ok(());
                }
                let [xx, xy, yx, yy, _, _] = world;
                if tg.st.aa == Antialias::Aliased && (dx == 0.0 || dy == 0.0)
                    && axis_preserving(&world)
                {
                    // Build the end cap from the transformed unit tangent and length.
                    // Adding the tangent back can move an exact grid tie by one ULP.
                    let inverse = 1.0 / length;
                    let (ux, uy) = (dx * inverse, dy * inverse);
                    let (x0, y0) = apply(&world, v[0], v[1]);
                    let x1 = x0 + (ux * xx + uy * yx) * length;
                    let y1 = y0 + (ux * xy + uy * yy) * length;
                    let (nx, ny) = (-uy * h, ux * h);
                    let (sx, sy) = (nx * xx + ny * yx, nx * xy + ny * yy);
                    let device = [
                        (x0 + sx, y0 + sy), (x1 + sx, y1 + sy),
                        (x1 - sx, y1 - sy), (x0 - sx, y0 - sy),
                    ];
                    if device.iter().all(|(x, y)| x.abs() <= FIXED_SCAN_LIMIT && y.abs() <= FIXED_SCAN_LIMIT) {
                        // The aliased axis-aligned stroke snaps device edges to 1/256
                        // pixel before testing pixel centers (D2D.STROKE.LINE).
                        let polygon = device.into_iter()
                            .map(|(x, y)| (snap_axis_edge(Frame::Aliased, f64::from(x)), snap_axis_edge(Frame::Aliased, f64::from(y))))
                            .collect();
                        let before = tg.px.clone();
                        fill_fixed(tg, true, &[polygon], Frame::Aliased, false, &Paint::Solid(premultiply(c)), Blend::Shader);
                        tg.keep_clipped(&before);
                        return Ok(());
                    }
                }
                let (nx, ny) = (-dy / length * h, dx / length * h);
                let corners = vec![
                    (v[0] + nx, v[1] + ny), (v[2] + nx, v[3] + ny),
                    (v[2] - nx, v[3] - ny), (v[0] - nx, v[1] - ny),
                ];
                let figs = vec![Figure { pts: corners, closed: true, hollow: false }];
                let before = tg.px.clone();
                fill(tg, &Geom::Path { wind: true, figs }, &Paint::Solid(premultiply(c)))?;
                tg.keep_clipped(&before);
                return Ok(());
            }
            "d2brush" => {
                let c = [f(op, 1)?, f(op, 2)?, f(op, 3)?, f(op, 4)?];
                if len != 5 {
                    return Err(Fail::Bad);
                }
                if self.t.is_some() {
                    hit(clause::D2D_BRUSH);
                    out.push(format!("brush {} {} {} {} {}", hex(c[0]), hex(c[1]), hex(c[2]), hex(c[3]), hex(1.0)));
                    return Ok(());
                }
            }
            _ => {
                if len != 1 {
                    return Err(Fail::Bad);
                }
                if let Some(tg) = &mut self.t {
                    hit(clause::D2D_READ);
                    // (MEASURED, D2D.RT.FAULT: after an error the frame's drawing is thrown away
                    // and EndDraw gives the error; D2D.CLIP.UNBALANCED: pushes and pops of the
                    // frame that do not balance give D2DERR_PUSH_POP_UNBALANCED, what is pushed
                    // stays pushed into the next frame, and the bitmap holds the layers put down)
                    let hr = match tg.fault.take() {
                        Some(f) => {
                            match f.drawn {
                                Drawn::Dropped => (tg.px, tg.stack) = tg.begin.clone(),
                                Drawn::Kept => {}
                            }
                            f.hr
                        }
                        None if tg.depth != 0 => {
                            hit(clause::D2D_CLIP_UNBALANCED);
                            D2DERR_PUSH_POP_UNBALANCED
                        }
                        None => 0,
                    };
                    tg.depth = 0;
                    tg.begin = (tg.px.clone(), tg.stack.clone());
                    let view = tg.view();
                    out.push(format!("end {hr:08x}"));
                    out.push(format!("px 0 {} {} 32", tg.w, tg.h));
                    for y in 0..tg.h {
                        out.push(view[y * tg.w..(y + 1) * tg.w].iter().flat_map(|p| p.iter()).map(|b| format!("{b:02x}")).collect());
                    }
                    return Ok(());
                }
            }
        }
        out.push("nort".into());
        Ok(())
    }
}

/// CStripClipper: closed figures cut to lo <= v <= hi on one axis (0 x, 1 y), in f32: a cubic
/// whose control points all lie within kept as it is, any other flattened at 0.25 (D2D.FLATTEN)
/// and its lines cut where they cross a side
fn strip_clip(figs: Vec<Fig>, ax: usize, lo: f32, hi: f32, mode: CurveClip) -> Vec<Fig> {
    let c = |p: P| if ax == 0 { p.0 } else { p.1 };
    let mut out = Vec::new();
    for f in figs {
        // the figure's edges, cubics leaving the strip flattened
        let mut segs = Vec::new();
        let mut cur = f.start;
        for s in &f.segs {
            match *s {
                Seg::L(p) => {
                    segs.push(Seg::L(p));
                    cur = p;
                }
                Seg::C(a, b, d) => {
                    let points = [cur, a, b, d].map(c);
                    if points.into_iter().all(|v| v >= lo && v <= hi) {
                        segs.push(Seg::C(a, b, d));
                    } else if mode == CurveClip::GeometryFill
                        && (points.into_iter().all(|v| v < lo) || points.into_iter().all(|v| v > hi))
                    {
                        // The whole control hull is outside one side of this strip.
                        segs.push(Seg::L(d));
                    } else {
                        let flat = flatten(cur, a, b, d, 0.25);
                        if mode == CurveClip::GeometryFill && flat.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
                            return Vec::new();
                        }
                        segs.extend(flat.into_iter().map(Seg::L));
                    }
                    cur = d;
                }
            }
        }
        if cur != f.start {
            segs.push(Seg::L(f.start));
        }
        // each side in turn (Sutherland-Hodgman), the cut point found along the edge in f32
        let mut fig = (f.start, segs);
        for (bound, keep_hi) in [(lo, true), (hi, false)] {
            let inside = |p: P| if keep_hi { c(p) >= bound } else { c(p) <= bound };
            let cut = |p: P, q: P| {
                let (x, y) = (c(p), c(q));
                let (a, b) = if ax == 0 { (p.1, q.1) } else { (p.0, q.0) };
                let intersection = match mode {
                    CurveClip::GeometryFill => ((b - a) * bound + (a * y - b * x)) / (y - x),
                    CurveClip::StrokeOrLayer => a + (b - a) * ((bound - x) / (y - x)),
                };
                if ax == 0 { (bound, intersection) } else { (intersection, bound) }
            };
            let (start, segs) = fig;
            let mut res: Vec<Seg> = Vec::new();
            let mut p = start;
            for s in segs {
                let q = match s {
                    Seg::L(q) | Seg::C(_, _, q) => q,
                };
                match (inside(p), inside(q)) {
                    (true, true) => res.push(s),
                    (true, false) => res.push(Seg::L(cut(p, q))),
                    (false, true) => {
                        res.push(Seg::L(cut(p, q)));
                        res.push(Seg::L(q));
                    }
                    (false, false) => {}
                }
                p = q;
            }
            // (the figure starts where its last edge ends)
            let st = match res.last() {
                Some(Seg::L(q) | Seg::C(_, _, q)) => *q,
                None => start,
            };
            fig = (st, res);
        }
        if !fig.1.is_empty() {
            out.push(Fig { start: fig.0, segs: fig.1, closed: true });
        }
    }
    out
}

/// Recognize a rectangle stored as a single straight figure in device coordinates.
fn straight_rectangle_bounds(figs: &[Figure], m: &M) -> Option<[f32; 4]> {
    let [figure] = figs else { return None };
    let points = match figure.pts.as_slice() {
        [corners @ .., last] if corners.len() == 4 && corners.first() == Some(last) => corners,
        points => points,
    };
    let &[a, b, c, d] = points else { return None };
    let corners = [a, b, c, d].map(|(x, y)| apply(m, x, y));
    if !corners.iter().all(|&(x, y)| x.is_finite() && y.is_finite()) {
        return None;
    }
    let [l, t, r, b] = corner_bounds(corners);
    aligned_rectangle(&corners, [l, t, r, b]).then_some([l, t, r, b])
}

fn aligned_rectangle(corners: &[P], [l, t, r, b]: [f32; 4]) -> bool {
    if l >= r || t >= b {
        return false;
    }
    let expected = [(l, t), (r, t), (r, b), (l, b)];
    let mut clockwise = None;
    let mut visits = 0;
    for (&a, &p) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        if a == p {
            continue;
        }
        let (x, y) = p;
        let direction = if a.1.partial_cmp(&y) == Some(std::cmp::Ordering::Equal) && (y <= t || y >= b) {
            (a.0 < x) == (y <= t)
        } else if a.0.partial_cmp(&x) == Some(std::cmp::Ordering::Equal) && (x <= l || x >= r) {
            (a.1 < y) == (x >= r)
        } else {
            return false;
        };
        if clockwise.is_some_and(|last| last != direction) {
            return false;
        }
        clockwise = Some(direction);
        visits += usize::from(expected.contains(&p));
    }
    visits == expected.len()
}

/// The vertical edge setup of an axis-aligned layer can overflow before rasterization.
fn layer_edge_overflow([l, t, r, b]: [f32; 4]) -> bool {
    ((b - t) * l.abs().max(r.abs())).is_infinite()
}

/// Compose an axis-exchanged cubic mask with finite attached X and overflowing Y.
fn exchanged_cubic_composition(
    figures: &[PathFigure],
    wind: bool,
    attached: &M,
    world: &M,
    [left, top, right, bottom]: [f32; 4],
    tg: &Target,
    bounds: [f64; 4],
) -> LayerComposition {
    if !(left.is_finite() && right.is_finite() && (top.is_infinite() || bottom.is_infinite())
        && !(top.is_nan() || bottom.is_nan()))
    {
        return LayerComposition::Unmodeled;
    }
    let Some(inverse) = inverse_matrix(attached) else { return LayerComposition::Unmodeled };
    if inverse[4].is_infinite() || inverse[5].is_infinite() {
        return LayerComposition::Mask(vec![0; tg.px.len()]);
    }
    if !(inverse[4].is_nan() || inverse[5].is_nan()) {
        return LayerComposition::Unmodeled;
    }

    let [figure] = figures else { return LayerComposition::Unmodeled };
    let segments = figure.curve.segs.as_slice();
    let first_line = segments.iter().position(|seg| matches!(seg, Seg::L(_))).unwrap_or(segments.len());
    let (curves, lines) = segments.split_at(first_line);
    let Some(Seg::C(_, _, curve_end)) = curves.last() else { return LayerComposition::Unmodeled };
    let vertical = |(x, _): P| x * attached[1] + attached[5];
    let start = vertical(figure.curve.start);
    let end = vertical(*curve_end);
    let opposite_ends = curves.len() == 1 && top == f32::NEG_INFINITY && bottom == f32::INFINITY
        && start.is_infinite() && end.is_infinite() && start.is_sign_negative() != end.is_sign_negative();
    let finite_curves = start.is_finite() && curves.iter().all(|seg| matches!(seg, Seg::C(a, b, p)
        if [*a, *b, *p].into_iter().all(|p| vertical(p).is_finite())));
    if !(opposite_ends || finite_curves) {
        return LayerComposition::Unmodeled;
    }

    // The figure is filled as closed. The straight part includes its implicit closing edge.
    let attached_point = |p: P| (p.1 * attached[2] + attached[4], vertical(p));
    let mut vertices = Vec::with_capacity(lines.len().saturating_add(2));
    vertices.push(attached_point(*curve_end));
    for seg in lines {
        let Seg::L(p) = *seg else { return LayerComposition::Unmodeled };
        let p = attached_point(p);
        if p.1.is_nan() {
            return LayerComposition::Unmodeled;
        }
        vertices.push(p);
    }
    vertices.push(attached_point(figure.curve.start));

    let guard = RECTANGLE_DIAGONAL_GUARD - 1.0;
    let device_x = |y: f32| y * world[2] + world[4];
    let device = |(x, y): P| (device_x(y), x * world[1] + world[5]);
    let discarded_tail = if !opposite_ends
        && matches!(curves, [Seg::C(_, _, join), Seg::C(..)] if device(attached_point(*join)).0 > guard)
        && let [start, a, b, c, end, ..] = vertices.as_slice()
        && [start, a, b, c].iter().all(|p| p.1.is_finite()) && end.1.is_infinite()
        && device_x(c.1) <= guard
    {
        // A terminal at the X guard can be discarded when both Y cuts round past it.
        let tail = [*a, *b, *c].map(device);
        wide_tail_misses_guard(tail, guard) || rounded_right_y_guard(tail, guard).is_some()
    } else {
        false
    };
    for (index, &[(_, a), (_, b)]) in vertices.array_windows::<2>().enumerate() {
        // A terminal point discarded by the Y strip cannot select a backing copy.
        if discarded_tail && index == 3 {
            continue;
        }
        // Only the finite end of a line reaching infinity can select a full backing copy.
        if a.is_finite() != b.is_finite() {
            let finite = if a.is_finite() { a } else { b };
            if device_x(finite) <= guard {
                return LayerComposition::CopyBacking;
            }
        }
    }

    if !opposite_ends {
        let past_guard = |p: P| {
            let (x, y) = attached_point(p);
            let x_device = device_x(y);
            x_device.is_finite() && x_device > guard && (x * world[1] + world[5]).is_finite()
        };
        if vertices.iter().any(|p| p.1.is_infinite())
            && vertices.iter().all(|&(_, y)| y.is_infinite() || device_x(y) > guard)
            && past_guard(figure.curve.start)
            && curves.iter().all(|seg| matches!(seg, Seg::C(a, b, end) if [*a, *b, *end].into_iter().all(past_guard)))
        {
            // The finite cubic and line vertices are entirely beyond the guard.
            return LayerComposition::Mask(vec![0; tg.px.len()]);
        }
        let composition = bounded_exchanged_cubic_mask(tg, wind, curves, &vertices, attached_point, device, bounds);
        return if discarded_tail && matches!(composition, LayerComposition::Unmodeled) {
            LayerComposition::CopyBacking
        } else {
            composition
        };
    }
    // The remaining consecutive finite vertices form closed polygons for the mask.
    let mut polygons = Vec::new();
    for run in vertices.split(|p| p.1.is_infinite()).filter(|run| run.len() >= 3) {
        let points: Vec<_> = run.iter().map(|&(x, y)| (device_x(y), x * world[1] + world[5])).collect();
        if !points.iter().all(|(x, y)| x.is_finite() && y.is_finite()) {
            return LayerComposition::Unmodeled;
        }
        let Some(polygon) = guard_polygon(&points, Frame::Antialiased, GuardAxis::X) else { return LayerComposition::Unmodeled };
        polygons.push(polygon);
    }
    layer_mask(samples16(tg, &polygons, wind))
}

fn layer_terminal_intersection(b: P, c: P, guard: f32) -> f32 {
    if b.0 == guard {
        return b.1;
    }
    let t = (f64::from(guard) - f64::from(b.0)) / (f64::from(c.0) - f64::from(b.0));
    b.1 - single((f64::from(b.1) - f64::from(c.1)) * t)
}

fn layer_diagonal_intercept(intersection: f32, guard: f32, width: usize) -> Option<i64> {
    let offset = (f64::from(guard) - f64::from(intersection)) * 0.5;
    // The diagonal includes samples exactly on the edge.
    (0.0..width as f64).contains(&offset).then(|| 2 * (8.0 * offset).floor() as i64 + 1)
}

fn crossed_y_diagonal_intercept([a, b, c]: [P; 3], guard: f32, width: usize) -> Option<i64> {
    let upper = guard_crossing((b.1, b.0), (c.1, c.0), guard);
    if upper >= guard {
        let far = guard_crossing((a.1, a.0), (b.1, b.0), guard);
        // A crossing at the corner uses a strict diagonal through zero.
        return (upper == guard || far <= guard).then_some(0);
    }
    let upper = (upper, guard);
    let intersection = if c.1 < -guard {
        let lower = guard_crossing((b.1, b.0), (c.1, c.0), -guard);
        if lower <= guard {
            return None;
        }
        layer_terminal_intersection(upper, (lower, -guard), guard)
    } else {
        let intersection = guard_crossing(upper, c, guard);
        // The corner keeps the strict diagonal within one Y coordinate step.
        if intersection.is_finite() && intersection >= guard - 1.0 / 32.0 {
            return Some(0);
        }
        intersection
    };
    layer_diagonal_intercept(intersection, guard, width)
}

fn common_outer_y_guard(a: P, c: P, guard: f32) -> Option<f32> {
    if a.1 < -guard && c.1 < -guard {
        Some(-guard)
    } else if a.1 > guard && c.1 > guard {
        Some(guard)
    } else {
        None
    }
}

fn rounded_right_y_guard([a, b, c]: [P; 3], guard: f32) -> Option<f32> {
    if !(a.0 >= guard && c.0 >= guard && (a.0 == guard || c.0 == guard) && b.0 <= guard && b.1.abs() < guard)
        || ![a, b, c].into_iter().all(|(x, y)| x.is_finite() && y.is_finite())
    {
        return None;
    }
    let y = common_outer_y_guard(a, c, guard)?;
    [(a, b), (b, c)].into_iter().all(|(a, b)| {
        let x = guard_crossing((a.1, a.0), (b.1, b.0), y);
        x.is_finite() && x > guard
    }).then_some(y)
}

fn wide_tail_misses_guard([a, b, c]: [P; 3], guard: f32) -> bool {
    if a.0 > guard || ![a, b, c].into_iter().all(|(x, y)| x.is_finite() && y.is_finite()) {
        return false;
    }
    if [a, b, c].into_iter().all(|p| p.1 > guard) || [a, b, c].into_iter().all(|p| p.1 < -guard) {
        return true;
    }
    if a.1.abs() <= guard || (c.1.abs() <= guard && c.0 <= guard) || (b.1.abs() <= guard && b.0 <= guard) {
        return false;
    }
    // The first vertex is discarded. Any retained vertices and all Y cuts
    // must be strictly right of the X guard, including positive overflow.
    [(a, b), (b, c)].into_iter().all(|(from, to)| {
        [-guard, guard].into_iter().all(|y| {
            if y < from.1.min(to.1) || y > from.1.max(to.1) {
                return true;
            }
            let x = guard_crossing((from.1, from.0), (to.1, to.0), y);
            x > guard
        })
    })
}

/// Join the finite ends of each run around the discarded infinite vertices.
fn bounded_exchanged_cubic_mask(
    tg: &Target,
    wind: bool,
    curves: &[Seg],
    vertices: &[P],
    attached: impl Fn(P) -> P,
    device: impl Fn(P) -> P,
    bounds: [f64; 4],
) -> LayerComposition {
    let no = LayerComposition::Unmodeled;
    let Some(first_cut) = vertices.iter().position(|p| p.1.is_infinite()) else { return no };
    let Some(last_cut) = vertices.iter().rposition(|p| p.1.is_infinite()) else { return no };
    let Some((start, suffix)) = vertices.get(last_cut.saturating_add(1)..).and_then(<[P]>::split_first) else { return no };
    let Some(prefix) = vertices.get(1..first_cut) else { return no };
    let Some(middle) = vertices.get(first_cut..=last_cut) else { return no };
    let mut segs = Vec::new();
    segs.extend(suffix.iter().copied().map(|p| Seg::L(device(p))));
    for &segment in curves {
        let Seg::C(a, b, c) = segment else { return no };
        segs.push(Seg::C(device(attached(a)), device(attached(b)), device(attached(c))));
    }
    segs.extend(prefix.iter().copied().map(|p| Seg::L(device(p))));
    let mut figures = vec![Fig { start: device(*start), segs, closed: true }];
    for run in middle.split(|p| p.1.is_infinite()).filter(|run| run.len() >= 3) {
        if let Some((first, rest)) = run.split_first() {
            let segs = rest.iter().copied().map(|p| Seg::L(device(p))).collect();
            figures.push(Fig { start: device(*first), segs, closed: true });
        }
    }
    let frame = Frame::Antialiased;
    let surface = layer_surface(tg, bounds);
    let mut copy_if_clipping_fails = false;
    if curve_points(&figures).any(|(x, y)| !(x.abs() <= FIXED_SCAN_LIMIT && y.abs() <= FIXED_SCAN_LIMIT)) {
        if wide_curve_copies_backing(&figures) {
            return LayerComposition::CopyBacking;
        }
        // A trailing endpoint at positive infinity keeps the original
        // backing bounds. A straight continuation beyond the guard can
        // connect directly to the first cubic.
        let guard = RECTANGLE_DIAGONAL_GUARD - 1.0;
        if let [figure] = figures.as_mut_slice()
            && let [Seg::L(start), Seg::C(a, b, join), Seg::C(c, d, end), tail @ ..] = figure.segs.as_slice()
            && end.0 == f32::INFINITY && figure.start.0.is_finite() && figure.start.0 > guard
            && c.0 < -guard && d.0 > guard && start.0 < -guard
            && tail.iter().all(|seg| matches!(seg, Seg::L(p) if p.0.is_finite()))
            && [start.0, a.0, b.0, join.0].into_iter().all(f32::is_finite)
            && [figure.start, *start, *a, *b, *join, *c, *d, *end].into_iter().all(|(_, y)| y.abs() <= 64.0)
        {
            let tail_beyond_guard = tail.iter().all(|seg| matches!(seg, Seg::L(p) if p.0 > guard));
            let compact_tail = tail.iter().all(|seg| matches!(seg, Seg::L(p) if p.1.abs() <= 64.0));
            // These vertices can stay in the original backing bounds
            // while being omitted from the mask: their entire contour
            // continuation lies beyond the X guard, even across a Y cut.
            let finite_tail = tail.iter().all(|seg| matches!(seg, Seg::L(p) if p.1.is_finite()));
            let omit_wide_tail = tail_beyond_guard && finite_tail;
            let initial_crossings_defined = wide_mask_crossings_are_defined(figure.start, *start, guard);
            let indeterminate_y_cut = |pair: &[Seg]| {
                let [Seg::L(a), Seg::L(b)] = pair else { return false };
                [-guard, guard].into_iter().any(|y| {
                    a.1.min(b.1) < y && y < a.1.max(b.1)
                        && guard_crossing((a.1, a.0), (b.1, b.0), y).is_nan()
                })
            };
            let x_at_y_cut = |a: P, b: P, y| guard_crossing((a.1, a.0), (b.1, b.0), y);
            let y_cuts_overflow_to = |a: P, b: P, side: f32| {
                let lower = a.1.min(b.1);
                let overflows = |y| x_at_y_cut(a, b, y).to_bits() == side.to_bits();
                lower < guard && a.1.max(b.1) > guard && overflows(guard)
                    && (lower >= -guard || overflows(-guard))
            };
            if finite_tail && initial_crossings_defined
                && wide_cubic_x_differences_fit(start.0, a.0, b.0, join.0)
                && let [Seg::L(left), Seg::L(center), Seg::L(right)] = tail
                && left.0 < -guard && center.0.abs() <= guard && right.0 > guard
                && center.1 > guard
                && y_cuts_overflow_to(*left, *center, f32::NEG_INFINITY)
                && y_cuts_overflow_to(*center, *right, f32::INFINITY)
            {
                // Every crossed Y guard sends the left and right edges to opposite sides.
                return LayerComposition::CopyBacking;
            }
            if finite_tail && initial_crossings_defined
                && wide_cubic_x_differences_fit(start.0, a.0, b.0, join.0)
                && let [Seg::L(left), Seg::L(center), Seg::L(right)] = tail
                && left.0 < -guard && right.0 > guard
                && left.1 < -guard && right.1 < -guard
                && center.1 > -guard && center.1 <= guard
                && x_at_y_cut(*left, *center, -guard) == f32::NEG_INFINITY
                && x_at_y_cut(*center, *right, -guard).is_nan()
            {
                // A left overflow and an indeterminate right cut at the lower guard
                // select the original backing even if the center is outside X.
                return LayerComposition::CopyBacking;
            }
            if finite_tail && initial_crossings_defined
                && wide_cubic_x_differences_fit(start.0, a.0, b.0, join.0)
                && let [Seg::L(left), Seg::L(center), Seg::L(right)] = tail
                && left.0 < -guard && center.0.abs() <= guard && right.0 > guard
                && left.1 < -guard && center.1 > -guard && center.1 <= guard
                && (-guard..=guard).contains(&right.1)
                && x_at_y_cut(*left, *center, -guard) < -guard
            {
                // The only Y cut stays beyond the left X guard.
                return LayerComposition::CopyBacking;
            }
            // Both Y cuts can overflow to the right. Later vertices
            // beyond the same X guard still leave just the first cubic.
            let overflows_to_right = if let [Seg::L(a), Seg::L(b), remaining @ ..] = tail
                && a.0.abs() <= guard && a.1 < -guard
                && b.0 > guard && b.1 > guard
                && remaining.iter().all(|seg| matches!(seg, Seg::L(p) if p.0 > guard))
            {
                y_cuts_overflow_to(*a, *b, f32::INFINITY)
            } else {
                false
            };
            let right_y_cuts = if let [Seg::L(a), Seg::L(b), Seg::L(c)] = tail
                && a.0.abs() <= guard && b.0 >= -guard && c.0 > guard
                && a.1 < -guard && b.1 > -guard && b.1 < guard && c.1 > guard
            {
                Some([b.0, x_at_y_cut(*a, *b, -guard), x_at_y_cut(*b, *c, guard)])
            } else {
                None
            };
            let usable_first_cubic = finite_tail && initial_crossings_defined
                && wide_cubic_x_differences_fit(start.0, a.0, b.0, join.0);
            // Finite cuts use the backing when the join or continuation reaches inside the guard.
            let backing_at_guard = right_y_cuts.is_some_and(|xs @ [_, lower, upper]| {
                (join.0.to_bits() == guard.to_bits() && xs.into_iter().all(|x| x >= guard))
                    || (lower.is_finite() && upper.is_finite()
                        && (join.0 <= guard || xs.into_iter().any(|x| x <= guard)))
            });
            let first_edge_finite_y_cuts = if let [Seg::L(a), Seg::L(b), Seg::L(c)] = tail
                && a.0.abs() <= guard && b.0 >= -guard && c.0 > guard
                && a.1 < -guard && b.1 > guard && c.1 > guard
            {
                let lower = x_at_y_cut(*a, *b, -guard);
                let upper = x_at_y_cut(*a, *b, guard);
                (lower.is_finite() && upper.is_finite()).then_some([b.0, lower, upper])
            } else {
                None
            };
            let first_edge_enters_guard = first_edge_finite_y_cuts.is_some_and(|[_, lower, upper]| {
                join.0 <= guard || lower <= guard || upper <= guard
            });
            let tail_cuts_past_right = if usable_first_cubic && right_y_cuts.is_none() && first_edge_finite_y_cuts.is_none()
                && let [Seg::L(a), Seg::L(b), Seg::L(c)] = tail
                && a.0.abs() <= guard && b.0 >= -guard && c.0 > guard && a.1.abs() > guard
                && [a, b, c].into_iter().all(|p| p.1.abs().to_bits() != guard.to_bits())
            {
                // A vertex discarded by the Y strip only contributes through its cuts.
                let mut cuts = [(*a, *b), (*b, *c)].into_iter().flat_map(|(from, to)| {
                    [-guard, guard].into_iter().filter_map(move |y| {
                        (from.1.min(to.1) < y && y < from.1.max(to.1)).then(|| x_at_y_cut(from, to, y))
                    })
                });
                cuts.try_fold(b.1.abs() > guard || b.0 > guard, |all_right, x| {
                    (x.is_finite() || x == f32::INFINITY).then_some(all_right && x > guard)
                })
            } else {
                None
            };
            let tail_starts_inside = matches!(tail, [Seg::L(a), Seg::L(b), Seg::L(c)]
                if a.0.abs() <= guard && a.1.abs() <= guard && b.0 >= -guard && c.0 > guard);
            let copy_remaining_y_cuts = tail_cuts_past_right.is_some_and(|all_right| !all_right || join.0 <= guard);
            let crossed_y_cuts = if usable_first_cubic
                && let [Seg::L(a), Seg::L(b), Seg::L(c)] = tail
                && a.0 >= guard && c.0 > guard && b.0.abs() <= guard
                && a.1.abs() > guard && b.1.abs() > guard && a.1.signum() != b.1.signum()
                && c.1 * a.1.signum() > -guard
            {
                let y = guard.copysign(a.1);
                let entry = x_at_y_cut(*a, *b, y);
                entry.is_finite().then_some((y, entry > guard))
            } else {
                None
            };
            let outer_y_cuts = if usable_first_cubic
                && let [Seg::L(a), Seg::L(b), Seg::L(c)] = tail
                && a.0 >= guard && c.0 > guard && b.0 <= guard && b.1.abs() < guard
            {
                let cuts = if c.1.abs() < guard && a.1.abs() > guard {
                    let y = guard.copysign(a.1);
                    let cut = x_at_y_cut(*a, *b, y);
                    cut.is_finite().then_some((y, cut > guard))
                } else if a.0 > guard && let Some(y) = common_outer_y_guard(*a, *c, guard) {
                    let cuts = [x_at_y_cut(*a, *b, y), x_at_y_cut(*b, *c, y)];
                    cuts.into_iter().all(f32::is_finite).then(|| (y, cuts.into_iter().all(|x| x > guard)))
                } else {
                    None
                };
                // A middle vertex beyond the left guard uses this path for backing copies.
                cuts.filter(|&(_, all_right)| b.0 >= -guard || !all_right || join.0 <= guard)
            } else {
                None
            };
            let y_cuts = crossed_y_cuts.or(outer_y_cuts);
            if y_cuts.is_some_and(|(_, all_right)| join.0 <= guard || !all_right) {
                return LayerComposition::CopyBacking;
            }
            if usable_first_cubic && join.0 > guard
                && let [Seg::L(a), Seg::L(b), Seg::L(c)] = tail
                && let Some(y) = y_cuts.map(|(y, _)| y).or_else(|| rounded_right_y_guard([*a, *b, *c], guard))
            {
                let origin = frame.snap(0.0);
                let right = frame.snap(tg.w as f64);
                let join_y = frame.snap(f64::from(join.1));
                // The Y cuts can leave a diagonal from the B-C edge.
                // It reverses the sample coverage on both sides of the join.
                let intercept = if crossed_y_cuts.is_some() {
                    (y < 0.0).then(|| crossed_y_diagonal_intercept([*a, *b, *c], guard, tg.w)).flatten()
                } else if (y < 0.0 || c.1.abs() < guard) && b.1 > 0.0 {
                    let intersection = if c.1.abs() < guard {
                        guard_crossing(*b, *c, guard)
                    } else {
                        layer_terminal_intersection(*b, *c, guard)
                    };
                    layer_diagonal_intercept(intersection, guard, tg.w)
                } else {
                    None
                };
                if let Some(intercept) = intercept {
                    let bottom = frame.snap(tg.h as f64);
                    let join_y = join_y.clamp(origin, bottom);
                    let diagonal = vec![(origin, origin), (origin + intercept, origin), (bottom + intercept, bottom), (origin, bottom)];
                    let below = vec![(origin, join_y), (right, join_y), (right, bottom), (origin, bottom)];
                    let samples = samples16(tg, &[diagonal, below], false);
                    return mask_inside_backing(tg, samples, surface);
                }
                // Otherwise the Y cuts keep the horizontal strip.
                let strip = vec![(origin, origin), (right, origin), (right, join_y), (origin, join_y)];
                let samples = samples16(tg, &[strip], wind);
                return mask_inside_backing(tg, samples, surface);
            }
            if usable_first_cubic && (backing_at_guard || first_edge_enters_guard || copy_remaining_y_cuts || tail_starts_inside) {
                hit(clause::D2D_RT);
                return LayerComposition::CopyBacking;
            }
            let beyond_right_at_both_y_cuts = right_y_cuts.or(first_edge_finite_y_cuts)
                .is_some_and(|xs| xs.into_iter().all(|x| x > guard)) || tail_cuts_past_right == Some(true);
            let discarded_tail = matches!(tail, [Seg::L(a), Seg::L(b), Seg::L(c)]
                if wide_tail_misses_guard([*a, *b, *c], guard));
            copy_if_clipping_fails = usable_first_cubic && matches!(tail, [Seg::L(a), Seg::L(b), Seg::L(c)]
                if a.0 <= guard && c.0 > guard && (a.0 < -guard || b.0 < -guard));
            if (overflows_to_right || beyond_right_at_both_y_cuts || discarded_tail)
                && join.0 > guard && usable_first_cubic
            {
                figure.segs.truncate(2);
            } else if !compact_tail && !omit_wide_tail && finite_tail && tail.windows(2).any(indeterminate_y_cut) {
                if join.0 <= guard || !initial_crossings_defined {
                    return LayerComposition::CopyBacking;
                }
                let offscreen_tail = tail.iter().all(|seg| matches!(seg, Seg::L(p) if p.0.abs() > guard));
                if offscreen_tail && wide_cubic_x_differences_fit(start.0, a.0, b.0, join.0) {
                    // A tail edge beyond the left guard spanning both Y
                    // guards makes the layer copy its original backing.
                    if tail.windows(2).any(|pair| matches!(pair,
                        [Seg::L(a), Seg::L(b)] if a.0 < -guard && b.0 < -guard
                            && a.1.min(b.1) < -guard && a.1.max(b.1) > guard))
                    {
                        return LayerComposition::CopyBacking;
                    }
                    figure.segs.truncate(2);
                }
            } else if compact_tail || omit_wide_tail {
                if !initial_crossings_defined {
                    return LayerComposition::CopyBacking;
                }
                if tail_beyond_guard {
                    if join.0 <= guard || !wide_cubic_x_differences_fit(start.0, a.0, b.0, join.0) {
                        return LayerComposition::CopyBacking;
                    }
                    if compact_tail {
                        figure.segs.remove(2);
                    } else {
                        figure.segs.truncate(2);
                    }
                }
            }
        }
        if let (Some((last, end, chord)), [_, Seg::C(a, b, _)]) =
            (wide_overflowing_trailing_cubic(&mut figures), curves)
        {
            // In the attached mask space, two overflowing inner control
            // coefficients keep the backing copy even beyond the guard.
            let controls_overflow =
                (attached(*a).1 * 3.0).is_infinite() && (attached(*b).1 * 3.0).is_infinite();
            if !chord || controls_overflow {
                return LayerComposition::CopyBacking;
            }
            *last = Seg::L(end);
        }
        let polygons = clip_wide_exchanged_curves(&figures, frame)
            .or_else(|| symmetric_exchanged_cubic_band(&figures, frame).map(|band| vec![band]));
        let Some(polygons) = polygons else {
            // An unrenderable tail spanning both X guards copies the full backing.
            return if copy_if_clipping_fails { LayerComposition::CopyBacking } else { no };
        };
        return mask_inside_backing(tg, samples16(tg, &polygons, wind), surface);
    }
    let Some(polygons) = clip_flattened_figures_to_guard(&figures, frame, GuardAxis::X) else { return no };
    let samples = samples16(tg, &polygons, wind);
    let ordered = |p: f32, a: f32, b: f32, q: f32| {
        (p <= a && a <= b && b <= q) || (p >= a && a >= b && b >= q)
    };
    let same = |p: f32, a, b, q| {
        [a, b, q].iter().all(|v| p.partial_cmp(v) == Some(std::cmp::Ordering::Equal))
    };
    let [Some(left), Some(top), Some(right), Some(bottom)] =
        surface.map(|v| u8::try_from(v).ok().map(f32::from)) else { return no };
    let straight_or_outside = figures.iter().all(|figure| {
        let mut start = figure.start;
        figure.segs.iter().all(|seg| match *seg {
            Seg::L(end) => {
                start = end;
                true
            }
            Seg::C(a, b, end) => {
                let (x, y) = start;
                start = end;
                let controls = [(x, y), a, b, end];
                (same(y, a.1, b.1, end.1) && ordered(x, a.0, b.0, end.0))
                    || (same(x, a.0, b.0, end.0) && ordered(y, a.1, b.1, end.1))
                    || controls.iter().all(|p| p.0 <= left - 1.0)
                    || controls.iter().all(|p| p.0 >= right + 1.0)
                    || controls.iter().all(|p| p.1 <= top - 1.0)
                    || controls.iter().all(|p| p.1 >= bottom + 1.0)
            }
        })
    });
    if straight_or_outside {
        // A cubic with all of its controls beyond one side contributes no
        // curved boundary inside the backing. The straight edges still rasterize.
        return mask_inside_backing(tg, samples, surface);
    }
    // A curved run can preserve the destination when both the guard cut
    // and the fixed-point curve scan find no covered samples.
    if samples.iter().all(|&p| p == 0)
        && fixed_curves(tg, &figures, frame, CurveClip::StrokeOrLayer).is_ok_and(|ps| {
            samples16(tg, &ps, wind).iter().all(|&p| p == 0)
        })
    {
        return layer_mask(samples);
    }
    no
}

fn wide_curve_copies_backing(figures: &[Fig]) -> bool {
    let [figure] = figures else { return false };
    let [Seg::L(start), Seg::C(a, b, end), tail @ ..] = figure.segs.as_slice() else { return false };
    // This contour has a cubic and a straight return crossing the guard.
    // Any straight edges after the cubic close on the far side of the guard.
    // When the cubic's initial X differences overflow, native copies the backing.
    start.0 < -FIXED_SCAN_LIMIT && end.0 > FIXED_SCAN_LIMIT && figure.start.0 > FIXED_SCAN_LIMIT
        && tail.iter().all(|seg| matches!(seg, Seg::L(end) if end.0 > FIXED_SCAN_LIMIT))
        && curve_points(figures).all(|(x, y)| x.abs() <= f32::MAX / 4.0 && y.abs() <= 64.0)
        && !wide_cubic_x_differences_fit(start.0, a.0, b.0, end.0)
}

// Two cubics follow a straight crossing. The first cubic's overflow
// keeps the backing copy. On the trailing curve, a positive-infinite
// initial X second difference or a negative-infinite final one can use
// the offscreen chord or keep the backing copy.
fn wide_overflowing_trailing_cubic(figures: &mut [Fig]) -> Option<(&mut Seg, P, bool)> {
    if !curve_points(figures).all(|(_, y)| y.abs() <= 64.0) {
        return None;
    }
    let [figure] = figures else { return None };
    let [Seg::L(start), Seg::C(a, b, join), last, tail @ ..] = figure.segs.as_mut_slice() else {
        return None;
    };
    let Seg::C(c, d, end) = *last else { return None };
    // The trailing inner controls can project to infinities. The chord
    // endpoints, first cubic and enclosing straight edges remain finite.
    if ![figure.start.0, start.0, a.0, b.0, join.0, end.0].into_iter().all(f32::is_finite) {
        return None;
    }
    let guard = RECTANGLE_DIAGONAL_GUARD - 1.0;
    let [_, d2, d3, _] = wide_cubic_x_differences(join.0, c.0, d.0, end.0);
    // The backing is also copied when the first cubic cannot be flattened.
    let first_fits = wide_cubic_x_differences_fit(start.0, a.0, b.0, join.0);
    // The chord still needs the initial straight edge to cross the guard.
    // Indeterminate intersection products leave the original backing in use.
    let chord = first_fits && join.0 > guard && d2 == f32::NEG_INFINITY
        && wide_mask_crossings_are_defined(figure.start, *start, guard);
    (start.0 < -guard && c.0 < -guard && d.0 > guard
        && end.0 > guard && figure.start.0 > guard
        && tail.iter().all(|seg| matches!(seg, Seg::L(p) if p.0.is_finite() && p.0 > guard))
        && (!first_fits || d2 == f32::NEG_INFINITY || d3 == f32::INFINITY))
        .then_some((last, end, chord))
}

fn wide_mask_crossings_are_defined(start: P, end: P, guard: f32) -> bool {
    [-guard, guard].into_iter().all(|x| !guard_crossing(start, end, x).is_nan())
}

fn wide_cubic_x_differences(start: f32, a: f32, b: f32, end: f32) -> [f32; 4] {
    let dx = end - start;
    let d2 = (a - b * 2.0 + end) * 6.0;
    let d3 = (start - a * 2.0 + b) * 6.0;
    [dx, d2, d3, d2 + d3]
}

fn wide_cubic_x_differences_fit(start: f32, a: f32, b: f32, end: f32) -> bool {
    wide_cubic_x_differences(start, a, b, end).into_iter().all(f32::is_finite)
}

/// Flatten in device-space f32 before the two guard cuts. Check the
/// initial forward differences before the flattener can lose a cubic.
fn clip_wide_exchanged_curves(figures: &[Fig], frame: Frame) -> Option<Vec<Vec<(i64, i64)>>> {
    if !curve_points(figures).all(|(x, y)| x.is_finite() && y.abs() <= 64.0) {
        return None;
    }
    for figure in figures {
        let mut x = figure.start.0;
        for segment in &figure.segs {
            match *segment {
                Seg::L(end) => x = end.0,
                Seg::C(a, b, end) => {
                    // Check the initial X differences and the sum used by the first halving.
                    if !wide_cubic_x_differences_fit(x, a.0, b.0, end.0) {
                        return None;
                    }
                    x = end.0;
                }
            }
        }
    }
    clip_flattened_figures_to_guard(figures, frame, GuardAxis::XWideLayer)
}

/// The symmetric wide cubic and the straight return cross the target near
/// their halfway points. The two crossings bound a horizontal strip.
fn symmetric_exchanged_cubic_band(figures: &[Fig], frame: Frame) -> Option<Vec<(i64, i64)>> {
    let [figure] = figures else { return None };
    let [Seg::L(start), Seg::C(a, b, end)] = figure.segs.as_slice() else { return None };
    let x = figure.start.0;
    // The guard is small compared with the horizontal span. Check that the
    // guard cut's products and sums remain finite before taking its crossings.
    let minimum_x = f32::from_bits(0x4f80_0000); // 2^32
    if !(x >= minimum_x && x.is_finite())
        || [end.0, b.0, -start.0, -a.0].map(f32::to_bits) != [x.to_bits(); 4]
    {
        return None;
    }
    let ys = [start.1, a.1, b.1, end.1, figure.start.1];
    if !ys.iter().all(|y| y.abs() <= 64.0) {
        return None;
    }
    let max_y = ys.into_iter().map(f32::abs).fold(0.0, f32::max);
    let width = f64::from(x) * 2.0;
    if width * f64::from(max_y) > f64::from(f32::MAX) * (1.0 - 4.0 * f64::from(f32::EPSILON)) {
        return None;
    }
    let [start, a, b, end, tail] = ys.map(f64::from);
    let curve = (start + 3.0 * a + 3.0 * b + end) / 8.0;
    let line = (start + tail) / 2.0;
    // The measured strip reconstruction applies between antialias sample
    // rows, where small changes in the guard crossing do not move a sample.
    if [curve, line].into_iter().any(|y| {
        let sample_row = y * 8.0 - 0.5;
        (sample_row - sample_row.round()).abs() <= 1.0 / 256.0
    }) {
        return None;
    }
    let [top, bottom] = [curve.min(line), curve.max(line)].map(|y| frame.snap(y));
    let right = frame.snap(f64::from(RECTANGLE_DIAGONAL_GUARD - 1.0));
    let left = right.checked_neg()?;
    Some(vec![(left, top), (right, top), (right, bottom), (left, bottom)])
}

fn mask_inside_backing(tg: &Target, mut samples: Vec<u64>, [left, top, right, bottom]: [usize; 4]) -> LayerComposition {
    for (y, row) in samples.chunks_mut(tg.w.max(1)).enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            if !(left..right).contains(&x) || !(top..bottom).contains(&y) {
                *pixel = 0;
            }
        }
    }
    layer_mask(samples)
}

fn layer_axis_overflow(
    [mut left, mut top, mut right, mut bottom]: [f32; 4], content: Option<[f32; 4]>, m: &M,
) -> Option<[f64; 4]> {
    let &[a, b, c, d, dx, dy] = m;
    let (x_scale, y_scale, x_offset, y_offset, swapped) = if b == 0.0 && c == 0.0 {
        (a, d, dx, dy, false)
    } else if a == 0.0 && d == 0.0 {
        (b, c, dy, dx, true)
    } else {
        return None;
    };
    if x_scale == 0.0 || y_scale == 0.0 || !m.iter().all(|v| v.is_finite())
        || ![left, top, right, bottom].into_iter().all(f32::is_finite)
    {
        return None;
    }
    if let Some([l, t, r, b]) = content {
        left = left.max(l.min(r));
        top = top.max(t.min(b));
        right = right.min(l.max(r));
        bottom = bottom.min(t.max(b));
    }
    if left >= right || top >= bottom {
        return None;
    }
    let x0 = left * x_scale + x_offset;
    let x1 = right * x_scale + x_offset;
    let y0 = top * y_scale + y_offset;
    let y1 = bottom * y_scale + y_offset;
    if y0.is_infinite() || y1.is_infinite() {
        return Some([0.0; 4]);
    }
    if !(x0.is_infinite() || x1.is_infinite()) {
        return None;
    }
    let (l, t, r, b) = (x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1));
    Some(if swapped { [t, l, b, r] } else { [l, t, r, b] }.map(f64::from))
}

/// When an axis spans the whole f32 range, unmasked content bounds are a device-space
/// scissor. The pop covers all pixels in its outward-rounded rectangle.
fn device_layer_bounds(tg: &Target, r: [f32; 4]) -> (Vec<u64>, [f64; 4]) {
    let [l, t, r, b] = r.map(f64::from);
    let bounds = [l.min(r), t.min(b), l.max(r), t.max(b)];
    if bounds[0] >= bounds[2] || bounds[1] >= bounds[3] {
        return (vec![0; tg.px.len()], bounds);
    }
    let [left, top, right, bottom] = pixel_bounds(bounds);
    let inside = (0..tg.h).flat_map(|y| (0..tg.w).map(move |x| {
        if (left..right).contains(&x) && (top..bottom).contains(&y) { u64::MAX } else { 0 }
    })).collect();
    (inside, bounds)
}

fn layer_mask(samples: Vec<u64>) -> LayerComposition {
    LayerComposition::Mask(samples.into_iter().map(|s| Samples::Mask.byte(s.count_ones())).collect())
}

/// PushLayer after its coverage: the error of a layer pushed again, else the layer put on the
/// stack over a transparent surface
fn layer_push(tg: &mut Target, inside: Option<Vec<u64>>, o: f32, bounds: [f64; 4]) -> Res<()> {
    let composition = inside.map_or(LayerComposition::CopyBacking, layer_mask);
    push_layer(tg, composition, o, bounds)
}

fn layer_surface(tg: &Target, bounds: [f64; 4]) -> [usize; 4] {
    let [l, t, r, b] = bounds;
    let bounds = if l < r && t < b { pixel_bounds(bounds) } else { [0; 4] };
    let mut surface = intersect_bounds([0, 0, tg.w, tg.h], bounds);
    for p in &tg.stack {
        if let Pushed::Clip { clip, .. } = p {
            surface = intersect_bounds(surface, clip.surface());
        }
    }
    surface
}

fn push_layer(tg: &mut Target, composition: LayerComposition, o: f32, bounds: [f64; 4]) -> Res<()> {
    // (MEASURED, D2D.LAYER.INUSE: the one ID2D1Layer pushed again while pushed is
    // D2DERR_LAYER_ALREADY_IN_USE)
    if tg.stack.iter().rev().take(tg.depth as usize).any(|p| matches!(p, Pushed::Layer(_))) {
        hit(clause::D2D_LAYER_INUSE);
        tg.depth = tg.depth.checked_add(1).ok_or(Fail::Bad)?;
        tg.fail(D2DERR_LAYER_ALREADY_IN_USE, Drawn::Dropped);
        return Ok(());
    }
    let surface = layer_surface(tg, bounds);
    let [left, top, right, bottom] = surface;
    let composition = if matches!(composition, LayerComposition::Unmodeled) && (left >= right || top >= bottom) {
        LayerComposition::CopyBacking
    } else {
        composition
    };
    let opacity = (o * 255.0).round_ties_even().clamp(0.0, 255.0) as u32;
    let below = std::mem::replace(&mut tg.px, vec![[0; 4]; tg.w * tg.h]);
    tg.stack.push(Pushed::Layer(Layer { below, opacity, surface, composition }));
    tg.depth = tg.depth.checked_add(1).ok_or(Fail::Bad)?;
    Ok(())
}

/// MEASURED (D2D.STROKE.RECT, from the clean-room notes): DrawRectangle's
/// FastWidenAxisAlignedRectangleToRects, in f32 in the rectangle's own space: when |w| is
/// wider or higher than it, the rectangle grown by |w| / 2; else the eight rectangles of the
/// corners and sides between it grown and shrunk by |w| / 2, each at least empty
pub fn rect_stroke([l, t, r, b]: [f32; 4], w: f32) -> Vec<Figure> {
    // (the rectangle put in order as the geometry stores it)
    let (l, r, t, b) = (lo(l, r), hi(l, r), lo(t, b), hi(t, b));
    let aw = w.abs();
    let hw = aw * 0.5;
    let rect = |l: f32, t: f32, r: f32, b: f32| Figure { pts: vec![(l, t), (hi(r, l), t), (hi(r, l), hi(b, t)), (l, hi(b, t))], closed: true, hollow: false };
    if aw > r - l || aw > b - t {
        return vec![rect(l - hw, t - hw, r + hw, b + hw)];
    }
    vec![
        rect(l - hw, t - hw, l + hw, t + hw),
        rect(l + hw, t - hw, r - hw, t + hw),
        rect(r - hw, t - hw, r + hw, t + hw),
        rect(l - hw, t + hw, l + hw, b - hw),
        rect(r - hw, t + hw, r + hw, b - hw),
        rect(l - hw, b - hw, l + hw, b + hw),
        rect(l + hw, b - hw, r - hw, b + hw),
        rect(r - hw, b - hw, r + hw, b + hw),
    ]
}

fn draw_rect_stroke(tg: &mut Target, rect: [f32; 4], width: f32, color: [i64; 4], wind: bool) -> Res<()> {
    hit(clause::D2D_STROKE_RECT);
    let figs = rect_stroke(rect, width);
    let paint = Paint::Solid(premultiply(color));
    let before = tg.px.clone();
    let frame = match tg.st.aa {
        Antialias::Aliased => Frame::Aliased,
        Antialias::PerPrimitive => Frame::Antialiased,
    };
    // With coverage enabled, the one-rectangle stroke uses the solid rectangle path.
    let handled = (frame == Frame::Aliased || figs.len() == 1)
        && fill_device_rectangles(tg, &figs, wind, &paint, false, frame);
    if !(handled || figs.len() > 1 && fill_transformed_stroke_tiles(tg, &figs, &paint, frame)?) {
        fill(tg, &Geom::Path { wind, figs }, &paint)?;
    }
    tg.keep_clipped(&before);
    Ok(())
}

fn unit_axis_transform(&[a, b, c, d, _, _]: &M) -> bool {
    (b == 0.0 && c == 0.0 && a.abs() == 1.0 && d.abs() == 1.0)
        || (a == 0.0 && d == 0.0 && b.abs() == 1.0 && c.abs() == 1.0)
}

fn axis_preserving(&[xx, xy, yx, yy, _, _]: &M) -> bool {
    (xy == 0.0 && yx == 0.0) || (xx == 0.0 && yy == 0.0)
}

fn snap_axis_edge(frame: Frame, value: f64) -> i64 {
    frame.snap((value * 256.0).round_ties_even() / 256.0)
}

fn device_rectangles(figs: &[Figure], world: &M) -> Vec<Vec<P>> {
    figs.iter().filter(|fig| !fig.hollow).map(|fig| {
        fig.pts.iter().map(|&(x, y)| apply(world, x, y)).collect()
    }).collect()
}

fn fill_device_rectangles(tg: &mut Target, figs: &[Figure], wind: bool, paint: &Paint, axis: bool, frame: Frame) -> bool {
    let world = tg.device_matrix();
    if !axis_preserving(&world) {
        return false;
    }
    let device = device_rectangles(figs, &world);
    if !device.iter().flatten().all(|(x, y)| x.is_finite() && y.is_finite()) {
        return false;
    }
    let last = RECTANGLE_DIAGONAL_GUARD - 1.0;
    if device.iter().flatten().any(|(x, y)| x.abs() > last || y.abs() > last) {
        let clipped: Option<Vec<_>> = device.iter().map(|tile| {
            let &[a, b, c, d] = tile.as_slice() else { return None };
            clip_finite_contour(&[a, b, c, d], last)
        }).collect();
        let Some(clipped) = clipped else { return false };
        // Keep the half-pixel shift in f32 in the aliased strip path.
        let frame = if frame == Frame::Aliased { Frame::AliasedWarp } else { frame };
        let fixed: Vec<_> = clipped.into_iter().map(|poly| {
            poly.into_iter().map(|(x, y)| (frame.snap(x), frame.snap(y))).collect()
        }).collect();
        fill_fixed(tg, wind, &fixed, frame, axis, paint, Blend::Shader);
        return true;
    }
    let fixed: Vec<_> = device.into_iter().map(|poly| {
        poly.into_iter().map(|(x, y)| (snap_axis_edge(frame, f64::from(x)), snap_axis_edge(frame, f64::from(y)))).collect()
    }).collect();
    fill_fixed(tg, wind, &fixed, frame, axis, paint, Blend::Shader);
    true
}

fn fill_transformed_stroke_tiles(tg: &mut Target, figs: &[Figure], paint: &Paint, frame: Frame) -> Res<bool> {
    let world = tg.device_matrix();
    let axis = axis_preserving(&world);
    if axis && frame != Frame::Antialiased {
        return Ok(false);
    }
    let [xx, xy, yx, yy, _, _] = world;
    let determinant = xx * yy - xy * yx;
    if frame == Frame::Aliased && !determinant.is_finite() {
        return Ok(false);
    }
    let device = device_rectangles(figs, &world);
    if !device.iter().flatten().all(|(x, y)| x.is_finite() && y.is_finite()) {
        return Ok(false);
    }
    let last = RECTANGLE_DIAGONAL_GUARD - 1.0;
    if device.iter().flatten().any(|(x, y)| x.abs() > last || y.abs() > last) {
        fill_wide_stroke_tiles(tg, &device, last, paint, frame);
        return Ok(true);
    }
    if axis {
        return Ok(false);
    }
    if frame == Frame::Antialiased {
        let polygons: Vec<_> = device.iter().map(|tile| {
            tile.iter().map(|&(x, y)| (frame.snap(f64::from(x)), frame.snap(f64::from(y)))).collect()
        }).collect();
        fill_fixed(tg, false, &polygons, frame, false, paint, Blend::ShaderWithWarpCoverage);
        return Ok(true);
    }
    let Ok(width) = u16::try_from(tg.w) else { return Ok(false) };
    let Ok(height) = u16::try_from(tg.h) else { return Ok(false) };
    let viewport = |size: u16| {
        let size = f32::from(size);
        (2.0 / size, size * 0.5)
    };
    let ((sx, ox), (sy, oy)) = (viewport(width), viewport(height));
    // WARP projects each of the eight tiles through the viewport in f32.
    // Store 1/256-pixel coordinates with the pixel centers on integer pixels.
    let project = |value: f32, scale: f32| value * scale - 1.0;
    let snap = |value: f32, offset: f32| {
        let screen = value * offset + offset;
        (screen * 256.0).round_ties_even() as i64 - 128
    };
    let mut fixed = Vec::new();
    for tile in device {
        let &[top_left, top_right, bottom_right, bottom_left] = tile.as_slice() else { return Ok(false) };
        for triangle in [[top_left, top_right, bottom_left], [top_right, bottom_right, bottom_left]] {
            let projected = triangle.map(|(x, y)| (project(x, sx), project(y, sy)));
            let clipped = if projected.iter().any(|(x, y)| x.abs() > 1.0 || y.abs() > 1.0) {
                super::warp::clip_viewport_polygon(&projected)?
            } else {
                projected.into()
            };
            let polygon: Vec<_> = clipped.into_iter().map(|(x, y)| (snap(x, ox), snap(y, oy))).collect();
            let Some((&origin, rest)) = polygon.split_first() else { continue };
            for edge in rest.windows(2) {
                let &[a, b] = edge else { continue };
                let area = (a.0 - origin.0) * (b.1 - origin.1) - (a.1 - origin.1) * (b.0 - origin.0);
                // The positive orientation requires a positive f32 determinant.
                // Snapping can collapse or reverse a subpixel-wide triangle.
                if area != 0 && (area > 0) == (determinant > 0.0) {
                    fixed.push(vec![origin, a, b]);
                }
            }
        }
    }
    // Adjacent triangles can overlap after rounding under a nearly singular transform.
    // Each fragment blends separately, including fragments in the same pixel.
    for triangle in fixed {
        fill_aliased(tg, true, &[triangle], 256, false, paint, Blend::Shader);
    }
    Ok(true)
}

/// Beyond the viewport bounds, clip each tile to the Y and X strips in f32.
fn fill_wide_stroke_tiles(tg: &mut Target, device: &[Vec<P>], last: f32, paint: &Paint, frame: Frame) {
    // The aliased half-pixel offset rounds to f32 before converting to 28.4.
    let frame = if frame == Frame::Aliased { Frame::AliasedWarp } else { frame };
    let mut polygons = Vec::new();
    for tile in device {
        let &[a, b, c, d] = tile.as_slice() else { continue };
        // A segment created by rounding the vertices must not gain area in the cut.
        let Some(second) = [b, c, d].into_iter().find(|&point| point != a) else { continue };
        if [b, c, d].into_iter().all(|point| point == a || point == second) {
            continue;
        }
        let Some(clipped) = clip_finite_contour(&[a, b, c, d], last) else { continue };
        polygons.push(clipped.into_iter().map(|(x, y)| (frame.snap(x), frame.snap(y))).collect());
    }
    if frame == Frame::Antialiased {
        // All tiles contribute to one alternate-fill mask before blending.
        fill_fixed(tg, false, &polygons, frame, false, paint, Blend::ShaderWithWarpCoverage);
    } else {
        for polygon in polygons {
            fill_fixed(tg, true, &[polygon], frame, false, paint, Blend::Shader);
        }
    }
}

/// how a fill's pixels are blended: through d2d1's shaders (rounded / 255), or by WARP's own
/// rasterizer in integers (a stroke's polygon, D2D.STROKE.POLY)
#[derive(Clone, Copy, PartialEq)]
enum Blend {
    Shader,
    ShaderWithWarpCoverage,
    Warp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OverflowDiscard {
    Unsupported,
    Measured,
    Fitted,
}

fn fill(tg: &mut Target, g: &Geom, paint: &Paint) -> Res<()> {
    let discard = if matches!(paint, Paint::Solid(_)) {
        OverflowDiscard::Measured
    } else {
        OverflowDiscard::Unsupported
    };
    fill_with(tg, g, paint, Blend::Shader, discard)
}

fn fill_with(tg: &mut Target, g: &Geom, paint: &Paint, blend: Blend, discard: OverflowDiscard) -> Res<()> {
    let world = tg.device_matrix();
    if let Geom::Rect(rect) = g
        && (rect.iter().any(|v| !v.is_finite())
            || matches!(paint, Paint::Solid(_)) && world.iter().any(|v| !v.is_finite()))
    {
        hit(clause::D2D_FILL_RECT);
        return Ok(());
    }
    let frame = match tg.st.aa {
        Antialias::Aliased if blend == Blend::Warp => Frame::AliasedWarp,
        Antialias::Aliased => Frame::Aliased,
        Antialias::PerPrimitive => Frame::Antialiased,
    };
    if frame != Frame::AliasedWarp && matches!(paint, Paint::Solid(_))
        && let Geom::Rect(rect) = g
        && fill_device_rectangles(tg, &[rect_figure(rect)], false, paint, true, frame)
    {
        return Ok(());
    }
    let (wind, ps) = fixed_polys(tg, g, frame, CurveClip::GeometryFill, discard)?;
    let axis = matches!(g, Geom::Rect(_)) && world[1] == 0.0 && world[2] == 0.0;
    let blend = if frame == Frame::Antialiased && blend == Blend::Shader {
        let [a, b, c, d, _, _] = world;
        let rectangle = ((b == 0.0 && c == 0.0) || (a == 0.0 && d == 0.0)) && g.is_axis_aligned_rectangle();
        let warp_coverage = match paint {
            Paint::Solid(_) => !rectangle,
            Paint::Ramp(ramp, _) => !rectangle || ramp.radial,
            Paint::Bitmap { .. } | Paint::OpacityMask { .. } => false,
        };
        if warp_coverage { Blend::ShaderWithWarpCoverage } else { blend }
    } else {
        blend
    };
    fill_fixed(tg, wind, &ps, frame, axis, paint, blend);
    Ok(())
}

/// fill_with of figures (with cubics) already in device space
fn fill_figs(tg: &mut Target, wind: bool, figs: &[Fig], paint: &Paint, blend: Blend, skipped_short_cubic: bool) -> Res<()> {
    let frame = match tg.st.aa {
        Antialias::Aliased if blend == Blend::Warp => Frame::AliasedWarp,
        Antialias::Aliased => Frame::Aliased,
        Antialias::PerPrimitive => Frame::Antialiased,
    };
    // Entirely collapsed flat caps retrace their lines and cover no area.
    if figs.iter().all(stroke_retraces_line) {
        return Ok(());
    }
    let ps = if skipped_short_cubic && wide_cap_outlines(figs) {
        clip_flattened_figures_to_guard(figs, frame, GuardAxis::X).unwrap_or_default()
    } else {
        match clip_wide_stroke_outline(tg, figs, frame) {
            Some(clipped) => clipped,
            None => fixed_curves(tg, figs, frame, CurveClip::StrokeOrLayer)?,
        }
    };
    fill_fixed(tg, wind, &ps, frame, false, paint, blend);
    Ok(())
}

fn stroke_retraces_line(figure: &Fig) -> bool {
    let [Seg::L(point), Seg::L(end)] = figure.segs.as_slice() else { return false };
    *end == figure.start && [point, end].into_iter().all(|(x, y)| x.is_finite() && y.is_finite())
}

/// A widened figure reduced to caps fits the device strip cut.
fn wide_cap_outlines(figs: &[Fig]) -> bool {
    if figs.iter().any(|fig| fig.closed || fig.segs.len() > 6) {
        return false;
    }
    let mut wide = false;
    for (x, y) in curve_points(figs) {
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        wide |= x.abs().max(y.abs()) > FIXED_SCAN_LIMIT;
    }
    wide
}

/// the pixels of fixed-point polygons, filled by the fill mode and blended
fn fill_fixed(tg: &mut Target, wind: bool, ps: &[Vec<(i64, i64)>], frame: Frame, axis: bool, paint: &Paint, blend: Blend) {
    match frame {
        Frame::Antialiased => {
            put_coverage(tg, coverage16(tg, ps, wind), paint, blend);
        }
        Frame::Aliased | Frame::AliasedWarp => fill_aliased(tg, wind, ps, 16, axis, paint, blend),
    }
}

fn fill_aliased(tg: &mut Target, wind: bool, ps: &[Vec<(i64, i64)>], pixel: i64, axis: bool, paint: &Paint, blend: Blend) {
    if matches!(paint, Paint::Solid(src) if src[3] != 255) {
        hit(clause::D2D_FILL_OVER);
    }
    for (i, inside) in cover_aliased(tg, ps, wind, pixel).into_iter().enumerate() {
        if inside {
            hit(if axis { clause::D2D_FILL_RECT } else { clause::D2D_FILL_POLY });
            if tg.alpha_only && let Paint::OpacityMask { bmp, map, color } = *paint {
                // A8 combines the sampled mask and brush alpha with the destination
                // before rounding the result to a byte.
                let alpha = (color[3] as f32 / 255.0) * opacity_mask_sample(bmp, map, i % tg.w, i / tg.w);
                let background = f32::from(tg.px[i][3]) / 255.0;
                let result = rounded_byte((alpha + background * (1.0 - alpha)) * 255.0);
                tg.px[i] = [0, 0, 0, result];
                continue;
            }
            let src = paint.at(i % tg.w, i / tg.w);
            tg.px[i] = match blend {
                Blend::Warp => over_warp(src, tg.px[i]),
                Blend::Shader | Blend::ShaderWithWarpCoverage => over(src, tg.px[i]),
            };
        }
    }
}

/// the two rasterizers' fixed point frames
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frame {
    /// Pixel centers at the 28.4 grid's integers. Halfway values go to the lower coordinate.
    Aliased,
    /// WARP's own rasterizer, aliased (D2D.STROKE.POLY), using f32 before taking the ceiling.
    AliasedWarp,
    /// eighths of a pixel: ceil(16 v) - 1 (then times 8, D2D.FILL.AA28)
    Antialiased,
}

impl Frame {
    fn snap_vertex(self, v: f64) -> i64 {
        if self == Frame::Antialiased {
            hit(clause::D2D_FILL_AA28);
            // The rasterizer shifts the device vertex by half a pixel in
            // single precision before converting it to the 28.4 grid.
            ((16.0 * single(v)) - 8.0).ceil() as i64 + 7
        } else {
            self.snap(v)
        }
    }

    fn snap(self, v: f64) -> i64 {
        match self {
            Frame::Aliased => (16.0 * v - 8.0).ceil() as i64,
            Frame::AliasedWarp => ((single(v) * 16.0) - 8.0).ceil() as i64,
            Frame::Antialiased => snap16(v),
        }
    }
}

const SCAN_GUARD: f32 = 65536.0;
const FIXED_SCAN_LIMIT: f32 = 8388608.0;
const RECTANGLE_DIAGONAL_GUARD: f32 = 524288.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CurveClip {
    GeometryFill,
    StrokeOrLayer,
}

enum GuardClip {
    Contours(Vec<Vec<(f64, f64)>>),
    CancelFill,
}

#[derive(Clone, Copy)]
enum GuardAxis {
    X,
    XWideLayer,
    Y,
    YWithProductRetry,
}

fn guard_crossing((a, u): P, (b, v): P, bound: f32) -> f32 {
    (u * (bound - b) - v * (bound - a)) / (a - b)
}

/// Both cuts on an edge use its endpoints at the start of the strip.
fn clip_guard_axis(points: &[P], last: f32, axis: GuardAxis) -> Option<Vec<P>> {
    clip_axis_range(points, -last, last, axis, true)
}

fn clip_axis_range(points: &[P], low: f32, high: f32, axis: GuardAxis, finite_only: bool) -> Option<Vec<P>> {
    let axes = |(x, y)| if matches!(axis, GuardAxis::X | GuardAxis::XWideLayer) { (x, y) } else { (y, x) };
    let mut clipped = Vec::new();
    for (start, end) in points.iter().zip(points.iter().cycle().skip(1)) {
        let (a, u) = axes(*start);
        let (b, v) = axes(*end);
        let [first, second] = if a < b { [low, high] } else { [high, low] };
        for (bound, opposite) in [(first, second), (second, first)] {
            if a.min(b) < bound && bound < a.max(b) {
                let delta = a - b;
                // A wide layer can keep a finite intersection even when
                // the X difference overflows. Validate the quotient below.
                if finite_only && !delta.is_finite() && !matches!(axis, GuardAxis::XWideLayer) {
                    return None;
                }
                let mut other = guard_crossing((a, u), (b, v), bound);
                if !other.is_finite() && matches!(axis, GuardAxis::YWithProductRetry) {
                    other = u * ((bound - b) / delta) - v * ((bound - a) / delta);
                }
                if matches!(axis, GuardAxis::XWideLayer) && other.is_infinite()
                    && a.min(b) < opposite && opposite < a.max(b)
                    && guard_crossing((a, u), (b, v), opposite).to_bits() == other.to_bits()
                {
                    // A horizontal guard edge with two identical overflowed
                    // heights lands above the first row of the destination.
                    other = low;
                }
                if finite_only && !other.is_finite() {
                    return None;
                }
                clipped.push(axes((bound, other)));
            }
        }
        if b >= low && b <= high {
            clipped.push(*end);
        }
    }
    Some(clipped)
}

/// Cut the flattened mask in layer coordinates before the target transform.
fn cut_wide_layer_curves(
    figs: &[Fig], [l, t, r, b]: [f32; 4], world: &M, nonfinite_world: bool,
) -> Option<Vec<Fig>> {
    let finite_world = world.iter().all(|v| v.is_finite());
    // With an infinite X scale, zero local X produces a NaN X. Those vertices
    // still contribute their finite Y to the backing bounds.
    let ignore_nan_x = nonfinite_world && world[0].is_infinite() && world[1] == 0.0 && world[2] == 0.0
        && world[3..].iter().all(|v| v.is_finite());
    let mut device = Vec::new();
    for (fig, flat) in figs.iter().zip(flat_figs(figs, 0.25)) {
        let mut start = fig.start;
        // A wide cubic entirely inside the Y strip can first leave the
        // content while clipping X. Preserve that order for its contour.
        let x_first = fig.segs.iter().any(|seg| match *seg {
            Seg::L(end) => {
                start = end;
                false
            }
            Seg::C(a, b0, end) => {
                let hull = [start, a, b0, end];
                start = end;
                let [left, top, right, bottom] = corner_bounds(hull);
                top >= t && bottom <= b && bottom - top >= FIXED_SCAN_LIMIT
                    && right > l && left < r && (left < l || right > r)
            }
        });
        let points: Vec<_> = fig_points(&flat).collect();
        if points.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            return fig_points(fig).all(|(x, y)| x.is_finite() && y.is_finite()).then(Vec::new);
        }
        let (first, second) = if x_first {
            ((l, r, GuardAxis::X), (t, b, GuardAxis::Y))
        } else {
            ((t, b, GuardAxis::Y), (l, r, GuardAxis::X))
        };
        // The second strip can remove an infinite crossing from the first.
        let cut = clip_axis_range(&points, first.0, first.1, first.2, false)?;
        if cut.iter().any(|(x, y)| x.is_nan() || y.is_nan()) {
            return Some(Vec::new());
        }
        let mut cut_xy = clip_axis_range(&cut, second.0, second.1, second.2, false)?;
        if cut_xy.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            return Some(Vec::new());
        }
        if cut_xy.len() < 2 {
            continue;
        }
        for (x, y) in &mut cut_xy {
            (*x, *y) = apply(world, *x, *y);
        }
        if cut_xy.iter().any(|(x, y)| (!ignore_nan_x && x.is_nan()) || y.is_nan()) {
            return (finite_world || nonfinite_world).then(Vec::new);
        }
        let mut edges = cut_xy.into_iter();
        let start = edges.next()?;
        device.push(Fig { start, segs: edges.map(Seg::L).collect(), closed: true });
    }
    if !finite_world && !nonfinite_world
        && curve_points(&device).any(|(x, y)| x.is_infinite() || y.is_infinite())
    {
        return None;
    }
    Some(device)
}

fn device_points(points: impl IntoIterator<Item = P>) -> Vec<(f64, f64)> {
    points.into_iter().map(|(x, y)| (f64::from(x), f64::from(y))).collect()
}

fn clip_finite_contour(points: &[P], last: f32) -> Option<Vec<(f64, f64)>> {
    let points = clip_guard_axis(points, last, GuardAxis::Y)?;
    clip_guard_axis(&points, last, GuardAxis::X).map(device_points)
}

/// A Y cut can add a third far vertex. If the far products still overflow,
/// retain the endpoints adjacent to the finite edge for projection.
fn projected_y_cap(points: &[P], last: f32) -> Option<[P; 4]> {
    let &[a, b, c, d, e] = points else { return None };
    for [p, q, r, s, t] in [[a, b, c, d, e], [b, c, d, e, a], [c, d, e, a, b], [d, e, a, b, c], [e, a, b, c, d]] {
        let max_near = p.0.abs().max(q.0.abs()).max(last);
        if [r, s, t].into_iter().all(|v| v.0.abs() > max_near && v.0.is_sign_negative() == r.0.is_sign_negative())
            && [r, s, t].into_iter().any(|v| (v.0 * v.1).is_infinite())
            && [(q, r), (r, s), (s, t), (t, p)].into_iter().any(|(u, v)| {
                u.1.abs().to_bits() == last.to_bits() && u.1.to_bits() == v.1.to_bits()
            })
        {
            return Some([p, q, r, t]);
        }
    }
    None
}

/// The finite edge is opposite two endpoints well beyond the same X guard.
fn projected_quad_edges(corners: [P; 4]) -> Option<(P, P, P, P, bool)> {
    let [a, b, c, d] = corners;
    for [from, to, far_to, far_from] in [[a, b, c, d], [b, c, d, a], [c, d, a, b], [d, a, b, c]] {
        if far_to.0.abs().min(far_from.0.abs()) <= from.0.abs().max(to.0.abs())
            || far_from.0.is_sign_negative() != far_to.0.is_sign_negative()
        {
            continue;
        }
        if from.1 < to.1 && far_from.1 < far_to.1 {
            return Some((from, to, far_from, far_to, true));
        }
        if to.1 < from.1 && far_to.1 < far_from.1 {
            return Some((to, from, far_to, far_from, false));
        }
    }
    None
}

/// Clip a wide straight contour. An overflowing product at the far side can
/// move a visible edge during projection into the fixed-point scan range.
fn clip_wide_contour(points: &[(f64, f64)], target_width: usize, target_height: usize, frame: Frame) -> Option<GuardClip> {
    let to_device = |(x, y): (f64, f64)| (single(x), single(y));
    let clipped = match points {
        &[a, b, c] => clip_wide_device_contour(&[a, b, c].map(to_device), target_width, target_height, frame),
        &[a, b, c, d] => clip_wide_device_contour(&[a, b, c, d].map(to_device), target_width, target_height, frame),
        &[a, b, c, d, e] => clip_wide_device_contour(&[a, b, c, d, e].map(to_device), target_width, target_height, frame),
        _ => None,
    }?;
    // A projected contour still needs to fit the fixed-point scan converter.
    if let GuardClip::Contours(polygons) = &clipped {
        let limit = f64::from(FIXED_SCAN_LIMIT);
        if !polygons.iter().flatten().all(|&(x, y)| x.abs() <= limit && y.abs() <= limit) {
            return None;
        }
    }
    Some(clipped)
}

fn wide_triangle_cancels_fill(points: &[P], last: f32, height: f32) -> bool {
    let vertices = points.iter().copied();
    if !vertices.clone().any(|(x, y)| x.abs() <= last && y.abs() <= last) {
        return false;
    }
    let mut finite = false;
    let mut nan = false;
    for numerator in scan_intercepts(vertices.clone(), height) {
        if numerator.is_infinite() {
            return false;
        }
        finite |= numerator.is_finite();
        nan |= numerator.is_nan();
    }
    if !finite || !nan {
        return false;
    }
    scan_edges(vertices).any(|((x0, y0), (x1, y1))| {
        y0 < -last && y1 > last && (x0 < 0.0) != (x1 < 0.0)
            && guard_crossing((y0, x0), (y1, x1), -last).is_nan()
            && guard_crossing((y0, x0), (y1, x1), last).is_nan()
    })
}

fn clip_wide_device_contour(points: &[P], target_width: usize, target_height: usize, frame: Frame) -> Option<GuardClip> {
    let last = RECTANGLE_DIAGONAL_GUARD - 1.0;
    if let &[a, b, c] = points {
        let [l, t, r, b] = corner_bounds([a, b, c, a]);
        if !(l.abs().max(r.abs()) * t.abs().max(b.abs())).is_infinite() {
            return None;
        }
        // The wide triangle enters the X cut after the Y cut has reduced
        // its endpoints to the guard band.
        if let Some(clipped) = clip_finite_contour(points, last) {
            return Some(GuardClip::Contours(vec![clipped]));
        }
        return wide_triangle_cancels_fill(points, last, target_height as f32)
            .then_some(GuardClip::CancelFill);
    }
    if let Some(collapsed) = projected_y_cap(points, last) {
        if let Some(projected) = clip_wide_device_contour(&collapsed, target_width, target_height, frame) {
            return Some(projected);
        }
        if let Some(clipped) = clip_scan_guard(&device_points(collapsed)) {
            return Some(GuardClip::Contours(vec![clipped]));
        }
        let height = u32::try_from(target_height).ok()?;
        return Some(if negative_scan_overflow(collapsed.into_iter(), height as f32) {
            GuardClip::CancelFill
        } else {
            GuardClip::Contours(Vec::new())
        });
    }
    let &[a, b, c, d] = points else { return None };
    let corners = [a, b, c, d];
    let [l, t, r, b] = corner_bounds(corners);
    let rect = aligned_rectangle(&corners, [l, t, r, b]);
    if (l.abs().max(r.abs()) * t.abs().max(b.abs())).is_finite() {
        if !rect {
            return None;
        }
        if let Some(clipped) = clip_finite_contour(&corners, last) {
            return Some(GuardClip::Contours(vec![clipped]));
        }
        if frame == Frame::Aliased && (l < -last || r > last) && (l - r).is_finite() {
            let x0 = l.max(-last);
            let x1 = r.min(last);
            if x0 >= x1 {
                return Some(GuardClip::Contours(Vec::new()));
            }
            // Recompute Y at each clipped endpoint before snapping the
            // horizontal edge to the fixed-point scan grid.
            let rectangle = corners.map(|(x, y)| {
                let cut = x.clamp(x0, x1);
                let mut height = y;
                if cut != x {
                    let intersection = (y * (cut - r) - y * (cut - l)) / (l - r);
                    if intersection.is_finite() {
                        height = intersection;
                    }
                }
                (f64::from(cut), f64::from(height.clamp(-SCAN_GUARD, SCAN_GUARD)))
            });
            return Some(GuardClip::Contours(vec![rectangle.to_vec()]));
        }
        // Preserve near edges directly when clipping the remaining bounds.
        let (l, t, r, b) = (l.max(-SCAN_GUARD), t.max(-SCAN_GUARD), r.min(SCAN_GUARD), b.min(SCAN_GUARD));
        if l >= r || t >= b {
            return Some(GuardClip::Contours(Vec::new()));
        }
        // Preserve each rectangle's winding when combining contours.
        let rectangle = corners.map(|(x, y)| (f64::from(x.clamp(l, r)), f64::from(y.clamp(t, b))));
        return Some(GuardClip::Contours(vec![rectangle.to_vec()]));
    }
    let (far_top, far_bottom, (near_top, t), (near, b), downward) = if rect {
        let (far, near) = if l.abs() > r.abs() { (l, r) } else { (r, l) };
        // The surviving vertical edge determines the winding of the replacement.
        let x_key = |x: f32| if x == 0.0 { 0 } else { x.to_bits() };
        let near_key = x_key(near);
        let downward = corners.iter().zip(corners.iter().cycle().skip(1)).any(|(a, z)| {
            x_key(a.0) == near_key && x_key(z.0) == near_key && a.1 < z.1
        });
        ((far, t), (far, b), (near, t), (near, b), downward)
    } else {
        let (top, bottom, far_top, far_bottom, downward) = projected_quad_edges(corners)?;
        (far_top, far_bottom, top, bottom, downward)
    };
    let far = far_bottom.0;
    let mixed_y = (b > last) != (far_bottom.1 > last) || (t < -last) != (far_top.1 < -last);
    let finite_bottom_product = (far * b).is_finite();
    if mixed_y {
        // An overflowing Y intersection can be recovered by dividing the
        // weights first. Limit the retry to far X magnitudes near the
        // threshold for overflow in a product with the guard.
        let retry_limit = (f32::MAX / last) * 4.0;
        let top_inside = t >= -last && far_top.1 >= -last;
        let retry_at_top = if far < 0.0 { top_inside || t <= 0.0 } else { top_inside && t != 0.0 };
        let can_retry = far_top.0.abs().max(far.abs()) <= retry_limit
            && b.to_bits() != last.to_bits()
            && retry_at_top;
        let axis = if can_retry {
            GuardAxis::YWithProductRetry
        } else {
            GuardAxis::Y
        };
        let y_cut = clip_guard_axis(&corners, last, axis)?;
        if let Some(points) = clip_guard_axis(&y_cut, last, GuardAxis::X) {
            return Some(GuardClip::Contours(vec![device_points(points)]));
        }
        // Retry projection with the Y cut in place. These vertices all lie
        // within the Y guard, so the second pass only handles the X extent.
        return clip_wide_device_contour(&y_cut, target_width, target_height, frame);
    }
    if finite_bottom_product && (far * far_bottom.1).is_infinite() {
        // Keep the original endpoints for the ordinary strip cut. A crossing
        // can leave a finite edge even when the original far endpoint overflows.
        return clip_finite_contour(&corners, last).map(|p| GuardClip::Contours(vec![p]));
    }
    // The diagonal can reach the target even if its finite edge lies past the guard.
    if b <= 0.0 || finite_bottom_product {
        return None;
    }
    let corner = 0.5 - f64::from(RECTANGLE_DIAGONAL_GUARD);
    let width = f64::from(u32::try_from(target_width).ok()?);
    let depth = f64::from(u32::try_from(target_height).ok()?) + 1.0;
    let exceeds_guard = b.max(near) > last;
    let top_product = far_top.0 * t;
    let top_overflow = top_product.is_infinite();
    let upper_left = t > 0.0 && far < 0.0 && !top_overflow;
    let upper_band_top = if !top_overflow && far_top.1.to_bits() != t.to_bits() {
        let cut = last.copysign(far);
        let top = (far_top.1 * (cut - near_top) - t * (cut - far_top.0)) / (far_top.0 - near_top);
        f64::from(if top.is_finite() { top } else { t })
    } else if upper_left && frame == Frame::Aliased {
        // The horizontal edge can raise the top by one rounding step.
        f64::from(t.max(top_product / far_top.0))
    } else {
        f64::from(t)
    };
    let projected_contours = |start: f64, depth: f64| {
        let x = f64::from(near);
        let depth = depth.min(x - start);
        // A negative far edge with a finite upper product fills the left
        // side above the top of the original rectangle.
        let top = if upper_left { upper_band_top.min(depth) } else { 0.0 };
        let at_top = start + top;
        let mut polygons = Vec::new();
        if top < depth {
            polygons.push(vec![(at_top, top), (x, top), (x, depth), (start + depth, depth)]);
        }
        if top > 0.0 {
            let left = start.min(0.0) - 1.0;
            polygons.push(vec![(left, top), (at_top, top), (start, 0.0), (left, 0.0)]);
        }
        if !downward {
            for polygon in &mut polygons {
                polygon.reverse();
            }
        }
        GuardClip::Contours(polygons)
    };
    let upper_x = f64::from(near_top);
    let projected_span = |near: f32, b: f32| {
        // Preserve the full diagonal from the centered guard corner.
        // Rounding it at the top of the target loses subpixel steps.
        let (x, b) = (f64::from(near), f64::from(b));
        let edge_top = if rect { x } else { upper_x };
        let mut polygons = vec![vec![(corner, corner), (edge_top, corner), (edge_top, f64::from(t)), (x, b)]];
        if upper_left {
            // Above the top, subtract the full band to keep the other
            // side of the diagonal with the opposite winding.
            let top = upper_band_top;
            polygons.push(vec![(corner, top), (edge_top, top), (edge_top, corner), (corner, corner)]);
        } else if t > 0.0 && top_overflow {
            polygons.push(vec![(upper_x, f64::from(t)), (upper_x, corner), (corner, corner)]);
        } else if t > 0.0 && far > 0.0 {
            // Extend the upper band to the right guard, then subtract the
            // area to the right of the diagonal ending at its top edge.
            let top = upper_band_top;
            let right = f64::from(last);
            polygons.push(vec![(edge_top, corner), (right, corner), (right, top), (edge_top, top)]);
            polygons.push(vec![(right, top), (right, corner), (corner, corner)]);
        }
        if !downward {
            for polygon in &mut polygons {
                polygon.reverse();
            }
        }
        GuardClip::Contours(polygons)
    };
    // Numerator of the finite or far edge's intersection with the bottom guard.
    let bottom_numerator = |x0: f32, x1: f32| x1 * (last - t) - x0 * (last - b);
    let far_numerator = far_bottom.0 * (last - far_top.1) - far_top.0 * (last - far_bottom.1);
    let sloped_far = far_top.0.to_bits() != far_bottom.0.to_bits();
    let far_clip_x = if sloped_far {
        far_numerator / (far_bottom.1 - far_top.1)
    } else {
        far
    };
    if b > last && sloped_far && far_numerator.is_finite() && (far_clip_x * last).is_finite() {
        return clip_finite_contour(&corners, last).map(|p| GuardClip::Contours(vec![p]));
    }
    if !rect && f64::from(t) >= depth && near_top >= -last && near >= -last {
        // The finite edge starts below all output rows. Its Y cut decides
        // which endpoint crosses the right guard and bounds the projected band.
        let clipped = if b > last && (far_clip_x * last).is_infinite() && far_numerator.is_finite() {
            Some((bottom_numerator(near_top, near) / (b - t), last))
        } else if b <= last {
            Some((near, b))
        } else {
            None
        };
        if let Some((x, y)) = clipped
            && t < y
            && (near_top > last) != (x > last)
            && (top_overflow || (near_top > last) == (far > 0.0))
        {
            // Keep the rounded intersection even when it lands just past y.
            let height = (y * (last - near_top) - t * (last - x)) / (x - near_top);
            if !height.is_finite() {
                return None;
            }
            let (right, height) = (f64::from(last), f64::from(height));
            let mut polygons = vec![vec![(right, height), (right, corner), (corner, corner)]];
            let (left_x, left_y) = if near_top > last {
                (f64::from(x), f64::from(y))
            } else if top_overflow {
                (upper_x, f64::from(t))
            } else {
                (corner, height)
            };
            polygons.push(vec![(corner, corner), (right, corner), (right, left_y), (left_x, left_y)]);
            // A lower endpoint crossing out to the right fills the opposite
            // side of the surviving edge when the far side is on the left.
            if downward == (far < 0.0 && near_top <= last) {
                for polygon in &mut polygons {
                    polygon.reverse();
                }
            }
            return Some(GuardClip::Contours(polygons));
        }
    }
    if upper_left && exceeds_guard {
        if t >= last || near < -last {
            return Some(GuardClip::Contours(Vec::new()));
        }
        let mut draw_lower = false;
        let mut near_at_guard = near;
        if b > last {
            // Intersect the vertical edges with the horizontal guard.
            // Both products round before the subtraction in the numerator.
            near_at_guard = bottom_numerator(near_top, near) / (b - t);
            if near_at_guard < -last {
                return Some(GuardClip::Contours(Vec::new()));
            }
            // An edge inside the guard can cancel other contours even
            // when this rectangle is entirely left of the target.
            if far_numerator.is_infinite() {
                return Some(GuardClip::CancelFill);
            }
            draw_lower = (far_clip_x * last).is_finite();
            if !rect && !draw_lower && near_at_guard <= last {
                return Some(projected_span(near_at_guard, last));
            }
            if near < 0.0 && (rect || near_top <= 0.0) {
                return Some(GuardClip::Contours(Vec::new()));
            }
            if !draw_lower && near_at_guard <= last {
                let start = f64::from(((near_at_guard - last) * 8.0).ceil() / 16.0);
                return Some(projected_contours(start, depth));
            }
        }
        if !draw_lower {
            // The upper band ends at the diagonal to the clipped right edge.
            let right = f64::from(last);
            let top = upper_band_top;
            let mut polygons = vec![
                vec![(corner, top), (right, top), (right, corner), (corner, corner)],
                vec![(corner, corner), (right, corner), (right, top)],
            ];
            if !downward {
                for polygon in &mut polygons {
                    polygon.reverse();
                }
            }
            return Some(GuardClip::Contours(polygons));
        }
        // A lower band crossing both X guards has no original top endpoint.
        let top = if frame == Frame::Aliased && near > last {
            f64::from(top_product / far)
        } else {
            upper_band_top
        }.min(depth);
        let right = f64::from(near).min(width + 1.0);
        let mut band = if rect {
            vec![(-1.0, depth), (right, depth), (right, top), (-1.0, top)]
        } else {
            vec![(-f64::from(last), f64::from(last)), (f64::from(near_at_guard), f64::from(last)),
                (f64::from(near_top), upper_band_top), (-f64::from(last), upper_band_top)]
        };
        if downward {
            band.reverse();
        }
        return Some(GuardClip::Contours(vec![band]));
    }
    if near.abs() > FIXED_SCAN_LIMIT {
        return None;
    }
    if t < -last && near > 0.0 {
        // The top cut also overflows the far edge. With both X edges
        // outside the guard on the right, it drops only this contour.
        return Some(if far < 0.0 || near <= last { GuardClip::CancelFill }
            else { GuardClip::Contours(Vec::new()) });
    }
    if !rect && t <= 0.0 && b > last && far < 0.0 && near >= -last
        && far_numerator.is_infinite()
    {
        return Some(GuardClip::CancelFill);
    }
    let clip_bottom = b > last && (far > 0.0 || t > 0.0 && top_overflow && far_numerator.is_finite());
    let (near, b) = if clip_bottom && near >= -last && t >= -last {
        if near > last && near_top > last {
            return Some(GuardClip::Contours(Vec::new()));
        }
        let clipped_x = bottom_numerator(near_top, near) / (b - t);
        if !rect && clipped_x > last {
            return Some(GuardClip::Contours(Vec::new()));
        }
        if far_numerator.is_infinite() {
            return Some(GuardClip::CancelFill);
        }
        if clipped_x.abs() > last || t >= last {
            return Some(GuardClip::Contours(Vec::new()));
        }
        if (far_clip_x * last).is_finite() {
            // The clipped edge can be rasterized without a replacement diagonal.
            let mut band = vec![(upper_x, f64::from(t)), (f64::from(clipped_x), f64::from(last)),
                (f64::from(last), f64::from(last)), (f64::from(last), f64::from(t))];
            if !downward {
                band.reverse();
            }
            return Some(GuardClip::Contours(vec![band]));
        }
        (clipped_x, last)
    } else {
        (near, b)
    };
    if near > 0.0 || near >= -last && b <= last && t >= -last {
        // The finite corner has to fit in the guard's last whole pixel.
        if near.max(b) > last {
            let failed_edge = b > last && (far < 0.0 || near <= last);
            return Some(if failed_edge { GuardClip::CancelFill }
                else { GuardClip::Contours(Vec::new()) });
        }
        return Some(projected_span(near, b));
    }
    // The larger measured range still uses the lower diagonal when a top
    // above the target has a finite product.
    if (t < -SCAN_GUARD || b > SCAN_GUARD)
        && (b.max(near.abs()) > 4.0 * SCAN_GUARD || t < 0.0 && (far * t).is_infinite())
    {
        return None;
    }
    let top_overflow = t > 0.0 && top_overflow;
    let (x, t, b) = (f64::from(near), f64::from(t), f64::from(b));
    let height = if x < b { b - 1.0 / 16.0 } else { b };
    if t > height {
        return None;
    }
    let diagonal = x - height;
    let start = t.max(0.0);
    let mut polygons = vec![vec![(diagonal + start, start), (x, start), (x, height)]];
    if t > 0.0 {
        let at_top = diagonal + t;
        // Above the finite vertical edge, the second diagonal limits the span
        // when the upper product also overflows. Otherwise the far side caps it.
        let upper = if top_overflow {
            let end = if x < t { x + 1.0 / 16.0 } else { x };
            vec![(diagonal, 0.0), (end - t, 0.0), (end, t), (at_top, t)]
        } else if far > 0.0 {
            let right = x.max(width + 1.0);
            vec![(diagonal, 0.0), (right, 0.0), (right, t), (at_top, t)]
        } else {
            // The lower diagonal is the right edge of this span. Keep its
            // direction while reversing the winding of the upper polygon.
            let left = diagonal.min(0.0) - 1.0;
            vec![(left, t), (at_top, t), (diagonal, 0.0), (left, 0.0)]
        };
        polygons.push(upper);
    }
    if !downward {
        for polygon in &mut polygons {
            polygon.reverse();
        }
    }
    Some(GuardClip::Contours(polygons))
}

/// MEASURED (D2D.FILL.FIXED, D2D.FILL.AACURVE): a geometry through the transform as closed
/// polygons in 1/16 pixel of the frame: straight figures' points snapped, a curve's four points
/// snapped and flattened in that fixed point by WPF's Bezier32
fn fixed_polys(tg: &Target, g: &Geom, frame: Frame, mode: CurveClip, discard: OverflowDiscard) -> Res<(bool, Vec<Vec<(i64, i64)>>)> {
    let world = tg.device_matrix();
    hit(clause::D2D_FILL_FIXED);
    if let Some((wind, mut figs, m0)) = g.lines() {
        figs.retain(|f| !f.hollow);
        let transform = mul(&m0, &world);
        let mut ps = polys(&figs, &transform);
        let finite = |points: &[(f64, f64)]| {
            points.iter().all(|&(x, y)| x.is_finite() && y.is_finite())
        };
        let mut sheared_overflow_stages = None;
        if ps.iter().any(|points| !finite(points)) {
            let [xx, xy, yx, yy, _, _] = transform.map(f64::from);
            let determinant = xx * yy - xy * yx;
            let unsupported = || Fail::Unmodeled(open::D2D_RT);
            if mode != CurveClip::GeometryFill || determinant == 0.0
                || transform.iter().any(|v| !v.is_finite())
            {
                return Err(unsupported());
            }
            let edge = f64::from(RECTANGLE_DIAGONAL_GUARD);
            let guard = f64::from(RECTANGLE_DIAGONAL_GUARD - 1.0);
            let mut stages = Vec::new();
            if world != IDENTITY {
                stages.push(&world);
            }
            let mut geom = g;
            while let Geom::Xf(inner, matrix) = geom {
                stages.push(matrix);
                geom = inner;
            }
            let mut cancel = false;
            let mut discarded_sheared_overflow = false;
            for (points, figure) in ps.iter().zip(&figs).filter(|(points, _)| !finite(points)) {
                let outside = |swap| {
                    let axes = points.iter().map(|&(x, y)| if swap { (y, x) } else { (x, y) });
                    axes.clone().any(|(along, _)| along.is_infinite())
                        && axes.clone().all(|(_, across)| across.abs() < guard)
                        && (axes.clone().all(|(along, _)| along >= edge)
                            || axes.clone().all(|(along, _)| along <= -edge))
                };
                if outside(false) || outside(true) {
                    continue;
                }
                // The vertical cut can discard the infinite points when all
                // finite heights are past the same edge of the guard.
                let heights = points.iter().map(|&(_, y)| y).filter(|y| y.is_finite());
                let outside_y = points.iter().any(|&(_, y)| y.is_infinite())
                    && points.iter().all(|&(x, y)| x.abs() < guard && !y.is_nan())
                    && heights.clone().next().is_some()
                    && (heights.clone().all(|y| y >= edge) || heights.clone().all(|y| y <= -edge));
                if outside_y {
                    continue;
                }
                // The horizontal straddle instead cancels when the finite
                // points are past the left edge and the other X values are +inf.
                let crosses_x = points.iter().any(|&(x, _)| x == f64::INFINITY)
                    && points.iter().any(|&(x, _)| x.is_finite())
                    && points.iter().all(|&(x, y)| {
                        (x == f64::INFINITY || x <= -edge) && y.abs() < guard
                    });
                let crosses_left = points.iter().any(|&(x, _)| x == f64::NEG_INFINITY)
                    && points.iter().any(|&(x, _)| x.is_finite())
                    && points.iter().all(|&(x, y)| {
                        (x == f64::NEG_INFINITY || x >= edge) && y.abs() < guard
                    });
                let mut final_stage_cancels = false;
                let mut discard_early_y = false;
                if crosses_left {
                    let mut mapped = figure.pts.clone();
                    for (index, matrix) in stages.iter().enumerate().rev() {
                        for (x, y) in &mut mapped {
                            (*x, *y) = apply(matrix, *x, *y);
                        }
                        if index == 0 {
                            final_stage_cancels = mapped.iter().any(|&(x, _)| x == f32::NEG_INFINITY)
                                && mapped.iter().any(|&(x, _)| x.is_finite())
                                && mapped.iter().all(|&(x, y)| {
                                    (x == f32::NEG_INFINITY || f64::from(x) >= edge)
                                        && f64::from(y).abs() < guard
                                });
                            break;
                        }
                        if mapped.iter().all(|&(x, y)| x.is_finite() && y.is_finite()) {
                            continue;
                        }
                        // An infinite height can be discarded before the later
                        // transforms move that axis into the leftward X direction.
                        let remaining = stages[..index].iter().rev().fold(IDENTITY, |m, n| mul(&m, n));
                        discard_early_y = discard != OverflowDiscard::Unsupported
                            && remaining.iter().all(|v| v.is_finite())
                            && (remaining[0] == 0.0 || matches!(frame, Frame::Aliased | Frame::Antialiased))
                            && remaining[3] == 0.0
                            && remaining[1] != 0.0 && remaining[2] != 0.0
                            && mapped.iter().any(|&(_, y)| y.is_infinite())
                            && mapped.iter().any(|&(_, y)| y.is_finite())
                            && mapped.iter().all(|&(x, y)| {
                                f64::from(x).abs() < guard
                                    && (y.is_finite() || y * remaining[2] == f32::NEG_INFINITY)
                            });
                        discarded_sheared_overflow |= discard_early_y && remaining[0] != 0.0;
                        break;
                    }
                }
                if discard_early_y {
                    // The discard is measured at the fitted gradient boundaries too
                    // (d2dlimits fill-gradient-overflow-fitted-*): the infinite height
                    // is cut before the remaining stages shear it into the scan range.
                    continue;
                }
                let reaches_guard = points.iter().any(|&(x, y)| x.abs() < guard && y.abs() < guard);
                if !crosses_x && !final_stage_cancels && !reaches_guard {
                    return Err(unsupported());
                }
                cancel = true;
            }
            if cancel {
                hit(clause::D2D_FILL_GEOMETRY_NONFINITE);
                return Ok((wind, Vec::new()));
            }
            if discarded_sheared_overflow {
                // The finite figures still use the individual transforms on
                // this raster path, including the remaining nested stages.
                sheared_overflow_stages = Some(stages);
            }
            let limit = f64::from(FIXED_SCAN_LIMIT);
            if ps.iter().filter(|points| finite(points)).flatten()
                .any(|&(x, y)| x.abs() > limit || y.abs() > limit)
            {
                return Err(unsupported());
            }
            // Keep the source figures aligned with the polygons inside the guard.
            hit(clause::D2D_FILL_GEOMETRY_NONFINITE);
            let mut keep = ps.iter().map(|points| finite(points));
            figs.retain(|_| keep.next() == Some(true));
            ps.retain(|points| finite(points));
        }
        let needs_clip = ps.iter().flatten().any(|p| p.0.abs() > f64::from(FIXED_SCAN_LIMIT) || p.1.abs() > f64::from(FIXED_SCAN_LIMIT));
        if needs_clip {
            // (MEASURED, D2D.FILL.HUGE, fillhuge-*: a vertex past 2^23 pixels still fills,
            // the figure cut far outside the target first; where it is cut does not reach a
            // pixel)
            hit(clause::D2D_FILL_HUGE);
            let mut clipped = Vec::new();
            for (p, figure) in ps.iter().zip(&figs) {
                // A companion wholly inside the guard keeps its original
                // vertices. Preserve their attached-transform rounding.
                if mode == CurveClip::GeometryFill && frame == Frame::Aliased && p.len() >= 3
                    && p.iter().all(|&(x, y)| x.abs().max(y.abs()) < f64::from(SCAN_GUARD))
                {
                    let staged: Vec<_> = figure.pts.iter().map(|&(x, y)| {
                        let (x, y) = if m0 == IDENTITY { (x, y) } else { apply(&m0, x, y) };
                        let (x, y) = apply(&world, x, y);
                        (f64::from(x), f64::from(y))
                    }).collect();
                    if staged.iter().all(|&(x, y)| x.abs().max(y.abs()) < f64::from(SCAN_GUARD)) {
                        clipped.push(staged);
                        continue;
                    }
                }
                if mode == CurveClip::GeometryFill && let Some(rectangle) = clip_wide_contour(p, tg.w, tg.h, frame) {
                    match rectangle {
                        GuardClip::Contours(polygons) => clipped.extend(polygons),
                        GuardClip::CancelFill => {
                            clipped.clear();
                            break;
                        }
                    }
                    continue;
                }
                if let Some(guarded) = clip_scan_guard(p) {
                    if guarded.len() >= 3 {
                        clipped.push(guarded);
                    }
                } else if negative_scan_overflow(
                    figure.pts.iter().map(|&(x, y)| apply(&transform, x, y)), tg.pixel_size()[1],
                ) {
                    // A failed left edge cancels the fill, including other contours.
                    clipped.clear();
                    break;
                }
            }
            ps = clipped;
        }
        // An attached geometry transform stores f32 vertices before the target's
        // half-pixel shift. Clipped polygons already have vertices in device space.
        // Wide geometry bounds move the half-pixel shift to the snap, even
        // when the only filled figure exceeding the bound is offscreen.
        let aliased_path = !needs_clip && frame == Frame::Aliased;
        let shifted = aliased_path && sheared_overflow_stages.is_none()
            && (mode != CurveClip::GeometryFill
                || !line_bounds(&figs, Some(&m0), false).is_ok_and(|bounds| {
                    rectangle_bounds(bounds, &world).iter().any(|v| v.abs() > RECTANGLE_DIAGONAL_GUARD - 1.0)
                }));
        let staged_aa = frame == Frame::Antialiased && sheared_overflow_stages.is_some();
        if aliased_path || staged_aa {
            let mut m = world;
            if shifted {
                m[4] -= 0.5;
                m[5] -= 0.5;
            }
            for (points, fig) in ps.iter_mut().zip(&figs) {
                for (p, &(x, y)) in points.iter_mut().zip(&fig.pts) {
                    let (x, y) = if let Some(stages) = &sheared_overflow_stages {
                        stages.iter().rev().fold((x, y), |(x, y), stage| apply(stage, x, y))
                    } else {
                        let (x, y) = if m0 == IDENTITY { (x, y) } else { apply(&m0, x, y) };
                        apply(&m, x, y)
                    };
                    if !(x.abs() <= 2.0 * FIXED_SCAN_LIMIT && y.abs() <= 2.0 * FIXED_SCAN_LIMIT) {
                        return Err(Fail::Unmodeled(open::D2D_RT));
                    }
                    *p = (f64::from(x), f64::from(y));
                }
            }
        }
        let snap = |v: f64| {
            if shifted {
                (16.0 * v).ceil() as i64
            } else if needs_clip {
                frame.snap(v)
            } else {
                frame.snap_vertex(v)
            }
        };
        return Ok((wind, ps.iter().map(|p| p.iter().map(|&(x, y)| (snap(x), snap(y))).collect()).collect()));
    }
    let (wind, _, figs) = shape(&Geom::Xf(Box::new(g.filled().into_owned()), world));
    Ok((wind, fixed_curves(tg, &figs, frame, mode)?))
}

pub(super) fn curve_points(figs: &[Fig]) -> impl Iterator<Item = P> + Clone + '_ {
    figs.iter().flat_map(fig_points)
}

fn fig_points(f: &Fig) -> impl Iterator<Item = P> + Clone + '_ {
    let segments = f.segs.iter().flat_map(|s| match *s {
        Seg::L(p) => [Some(p), None, None],
        Seg::C(a, b, c) => [Some(a), Some(b), Some(c)],
    });
    std::iter::once(f.start).chain(segments.flatten())
}

/// Beyond the scan range, check whether the far control points share a diagonal.
fn has_wide_diagonal(figs: &[Fig]) -> bool {
    let mut far = curve_points(figs).filter(|(x, y)| x.abs().max(y.abs()) >= FIXED_SCAN_LIMIT);
    let Some((x, y)) = far.next() else { return false };
    let same_sign = x.is_sign_negative() == y.is_sign_negative();
    x.abs().to_bits() == y.abs().to_bits() && far.all(|(x, y)| {
        x.abs().to_bits() == y.abs().to_bits() && (x.is_sign_negative() == y.is_sign_negative()) == same_sign
    })
}

/// Flatten in device space, then clip to the guard along Y before X.
fn clip_flattened_figures_to_guard(figs: &[Fig], frame: Frame, x_axis: GuardAxis) -> Option<Vec<Vec<(i64, i64)>>> {
    guard_flattened_figures(figs, matches!(x_axis, GuardAxis::XWideLayer), |points| {
        guard_polygon(points, frame, x_axis)
    })
}

fn guard_flattened_figures(
    figs: &[Fig], require_finite: bool,
    clip: impl Fn(&[P]) -> Option<Vec<(i64, i64)>>,
) -> Option<Vec<Vec<(i64, i64)>>> {
    flat_figs(figs, 0.25).iter().map(|f| {
        let points: Vec<_> = fig_points(f).collect();
        if require_finite && points.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            return None;
        }
        clip(&points)
    }).collect()
}

/// Measured wide outlines are flattened before their scan cut. A contour
/// collapsed to three points or a single wide axis can use the stroke scan.
fn clip_wide_stroke_outline(tg: &Target, figs: &[Fig], frame: Frame) -> Option<Vec<Vec<(i64, i64)>>> {
    let (mut x_extent, mut y_extent) = (0.0_f32, 0.0_f32);
    for (x, y) in curve_points(figs) {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        x_extent = x_extent.max(x.abs());
        y_extent = y_extent.max(y.abs());
    }
    if x_extent.min(y_extent) <= FIXED_SCAN_LIMIT || !figs.iter().any(|fig| {
        let mut distinct = Vec::with_capacity(4);
        fig_points(fig).any(|p| {
            if !distinct.contains(&p) {
                distinct.push(p);
            }
            distinct.len() == 4
        })
    }) {
        return None;
    }
    let may_cancel = figs.len() == 1 && (x_extent * y_extent).is_infinite();
    // Strongly contracted device transforms can still use the stroke scan
    // even when the resulting outline extends beyond both fixed axes.
    let project = tg.device_matrix()[..4].iter().any(|value| value.abs() >= 1.0 / 1024.0);
    if !project && !may_cancel {
        return None;
    }
    let clipped = guard_flattened_figures(figs, true, |points| {
        let last = RECTANGLE_DIAGONAL_GUARD - 1.0;
        match clip_guard_axis(points, last, GuardAxis::Y) {
            Some(cut_y) if project => clip_guard_polygon_x(&cut_y, last, frame, GuardAxis::X),
            None if may_cancel && opposed_scan_overflow(points, tg.pixel_size()[1]) => Some(Vec::new()),
            _ => None,
        }
    })?;
    hit(clause::D2D_FILL_HUGE);
    Some(clipped)
}

fn opposed_scan_overflow(points: &[P], height: f32) -> bool {
    let mut positive = false;
    let mut negative = false;
    for numerator in scan_intercepts(points.iter().copied(), height) {
        if numerator.is_finite() {
            return false;
        }
        positive |= numerator == f32::INFINITY;
        negative |= numerator == f32::NEG_INFINITY;
    }
    positive && negative
}

/// Retry a failed horizontal mask cut with the curve fill rasterizer.
fn wide_cubic_layer_coverage(tg: &Target, figs: &[Fig], wind: bool, bounds: [f32; 4]) -> Option<Vec<u64>> {
    let guard = RECTANGLE_DIAGONAL_GUARD - 1.0;
    if bounds[0] > -FIXED_SCAN_LIMIT || bounds[2] < FIXED_SCAN_LIMIT
        || curve_points(figs).any(|(_, y)| y.abs() > guard)
    {
        return None;
    }
    for fig in figs {
        let mut start = fig.start;
        for segment in fig.segs.iter().copied().chain([Seg::L(fig.start)]) {
            match segment {
                Seg::L(end) => {
                    if [-guard, guard].into_iter().any(|x| {
                        start.0.min(end.0) < x && x < start.0.max(end.0)
                            && guard_crossing(start, end, x).is_nan()
                    }) {
                        // An indeterminate intersection on an authored line
                        // leaves the backing copy in place.
                        return None;
                    }
                    start = end;
                }
                Seg::C(_, _, end) => start = end,
            }
        }
    }
    let polys = fixed_curves(tg, figs, Frame::Antialiased, CurveClip::GeometryFill).ok()?;
    let mut coverage = samples16(tg, &polys, wind);
    let [left, top, right, bottom] = pixel_bounds(bounds.map(f64::from));
    let mut covered = false;
    let mut uncovered = false;
    for (y, row) in coverage.chunks_mut(tg.w.max(1)).enumerate() {
        for (x, sample) in row.iter_mut().enumerate() {
            if (left..right).contains(&x) && (top..bottom).contains(&y) {
                covered |= *sample != 0;
                uncovered |= *sample != u64::MAX;
            } else {
                *sample = 0;
            }
        }
    }
    (covered && uncovered).then_some(coverage)
}

/// Clip a closed polygon to the device guard before snapping its vertices.
fn guard_polygon(points: &[P], frame: Frame, x_axis: GuardAxis) -> Option<Vec<(i64, i64)>> {
    let last = RECTANGLE_DIAGONAL_GUARD - 1.0;
    let cut_y = clip_guard_axis(points, last, GuardAxis::Y)?;
    clip_guard_polygon_x(&cut_y, last, frame, x_axis)
}

fn clip_guard_polygon_x(points: &[P], last: f32, frame: Frame, x_axis: GuardAxis) -> Option<Vec<(i64, i64)>> {
    let cut_xy = clip_guard_axis(points, last, x_axis)?;
    Some(cut_xy.into_iter()
        .map(|(x, y)| (frame.snap(f64::from(x)), frame.snap(f64::from(y))))
        .collect())
}

/// figures with cubics, in device space, in fixed point: the cubics cut up by WPF's Bezier32
/// (Bezier64 when that overflows)
fn fixed_curves(tg: &Target, figs: &[Fig], frame: Frame, mode: CurveClip) -> Res<Vec<Vec<(i64, i64)>>> {
    hit(clause::D2D_FILL_CURVE);
    hit(clause::D2D_FILL_AACURVE);
    let mut needs_clip = false;
    for (x, y) in curve_points(figs) {
        let extent = x.abs().max(y.abs());
        if !x.is_finite() || !y.is_finite() {
            if mode == CurveClip::GeometryFill {
                hit(clause::D2D_FILL_CURVE_WIDE);
                return Ok(Vec::new());
            }
            return Err(Fail::Unmodeled(open::D2D_RT));
        }
        if mode == CurveClip::StrokeOrLayer && extent > f32::MAX / 64.0 {
            return Err(Fail::Unmodeled(open::D2D_RT));
        }
        needs_clip |= extent > FIXED_SCAN_LIMIT;
    }
    let clipped;
    let figs = if needs_clip {
        hit(clause::D2D_FILL_HUGE);
        let limit = match mode {
            CurveClip::GeometryFill => {
                hit(clause::D2D_FILL_CURVE_WIDE);
                if has_wide_diagonal(figs) {
                    // A nonfinite strip crossing suppresses the whole fill.
                    return Ok(clip_flattened_figures_to_guard(figs, frame, GuardAxis::X).unwrap_or_default());
                }
                FIXED_SCAN_LIMIT
            }
            CurveClip::StrokeOrLayer => SCAN_GUARD,
        };
        let cut_x = strip_clip(figs.to_vec(), 0, -limit, limit, mode);
        clipped = strip_clip(cut_x, 1, -limit, limit, mode);
        // Indeterminate crossings use the fixed-point snap's NaN conversion.
        // Infinite or still oversized coordinates cannot enter the scan grid.
        if mode == CurveClip::GeometryFill
            && curve_points(&clipped).any(|(x, y)| x.abs().max(y.abs()) > 2.0 * FIXED_SCAN_LIMIT)
        {
            return Ok(Vec::new());
        }
        &clipped
    } else {
        figs
    };
    let snap = |v| {
        if needs_clip { frame.snap(v) } else { frame.snap_vertex(v) }
    };
    let s = |p: P| (snap(f64::from(p.0)), snap(f64::from(p.1)));
    // (the target in 28.4: in the antialiased frame WPF's 28.4 point plus 8)
    let clip = match frame {
        Frame::Aliased | Frame::AliasedWarp => [0, 0, 16 * tg.w as i64, 16 * tg.h as i64],
        Frame::Antialiased => [8, 8, 16 * tg.w as i64 + 8, 16 * tg.h as i64 + 8],
    };
    let mut ps = Vec::new();
    for f in figs {
        let mut poly = vec![s(f.start)];
        for seg in &f.segs {
            match *seg {
                Seg::L(p) => poly.push(s(p)),
                Seg::C(a, b, c) => {
                    let p0 = *poly.last().ok_or(Fail::Bad)?;
                    let q = [p0, s(a), s(b), s(c)];
                    poly.extend(hfd32(q, clip).unwrap_or_else(|| hfd64(q, clip)));
                }
            }
        }
        ps.push(poly);
    }
    Ok(ps)
}

/// The edges of closed polygons in fixed point (top, bottom, first row, row past the
/// last, winding direction). A scan row is active when y0 <= row * unit < y1.
fn fixed_edges(ps: &[Vec<(i64, i64)>], scale: i64, unit: i64) -> Vec<((i64, i64), (i64, i64), i64, i64, i32)> {
    let mut edges = Vec::new();
    for poly in ps {
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            let (mut p0, mut p1) = ((a.0 * scale, a.1 * scale), (b.0 * scale, b.1 * scale));
            let mut d = 1;
            if p1.1 < p0.1 {
                std::mem::swap(&mut p0, &mut p1);
                d = -1;
            }
            let (ys, ye) = (ceil_div(p0.1, unit), ceil_div(p1.1, unit));
            if ye > ys {
                edges.push((p0, p1, ys, ye, d));
            }
        }
    }
    edges
}

/// on row j, the spans [X_left, X_right) inside by the fill mode, x ceiled on the row
fn spans(edges: &[((i64, i64), (i64, i64), i64, i64, i32)], j: i64, wind: bool, unit: i64, act: &mut Vec<(i64, i32)>) -> Vec<(i64, i64)> {
    act.clear();
    for &(p0, p1, ys, ye, d) in edges {
        if ys <= j && j < ye {
            let dy = p1.1 - p0.1;
            let row = unit * j - p0.1;
            let num = p0.0 * dy + row * (p1.0 - p0.0);
            if num.rem_euclid(unit * dy) == 0 || row == 0 {
                // (a sample exactly on an edge, or an edge starting on the row: the ceiling
                // and [ceil(y0), ceil(y1)) put it on the left and top side)
                hit(clause::D2D_FILL_EDGE);
            }
            act.push((ceil_div(num, unit * dy), d));
        }
    }
    act.sort();
    let mut out = Vec::new();
    let mut w = 0;
    for k in 0..act.len().saturating_sub(1) {
        w += act[k].1;
        if if wind { w != 0 } else { w % 2 != 0 } {
            out.push((act[k].0, act[k + 1].0));
        }
    }
    out
}

/// MEASURED (D2D.FILL.FIXED): aliased, the pixels of the spans on each pixel row
fn cover_aliased(tg: &Target, ps: &[Vec<(i64, i64)>], wind: bool, pixel: i64) -> Vec<bool> {
    let edges = fixed_edges(ps, 1, pixel);
    let mut out = vec![false; tg.w * tg.h];
    let mut act = Vec::new();
    for j in 0..tg.h as i64 {
        for (a, b) in spans(&edges, j, wind, pixel, &mut act) {
            for c in a.max(0)..b.min(tg.w as i64) {
                out[j as usize * tg.w + c as usize] = true;
            }
        }
    }
    out
}

fn fill_mesh(tg: &mut Target, triangles: &[[P; 3]], color: [u8; 4]) -> Res<()> {
    let before = tg.px.clone();
    let transform = tg.device_matrix();
    let [width, height] = tg.pixel_size();
    let (sx, sy) = (2.0 / width, 2.0 / height);
    let (ox, oy) = (width * 0.5, height * 0.5);
    let snap = |value: f32, offset: f32| ((value * offset + offset) * 256.0).round_ties_even() as i64;
    let mut covered = vec![false; tg.px.len()];
    for triangle in triangles {
        let triangle = triangle.map(|(x, y)| {
            let (x, y) = apply(&transform, x, y);
            (x * sx - 1.0, y * sy - 1.0)
        });
        if triangle.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            continue;
        }
        let clipped = if triangle.iter().any(|(x, y)| x.abs() > 1.0 || y.abs() > 1.0) {
            super::warp::clip_viewport_polygon(&triangle)?
        } else {
            triangle.into()
        };
        let Some((&head, rest)) = clipped.split_first() else { continue; };
        if rest.len() < 2 {
            continue;
        }
        // A clipped source triangle is one coverage region. Input triangles blend in order.
        covered.fill(false);
        for pair in rest.windows(2) {
            let fragment = [head, pair[0], pair[1]];
            let [(ax, ay), (bx, by), (cx, cy)] = fragment.map(|(x, y)| (f64::from(x), f64::from(y)));
            let winding = ax * (by - cy) + bx * (cy - ay) + cx * (ay - by);
            let fixed = fragment.map(|(x, y)| [snap(x, ox), snap(y, oy)]);
            mesh_triangle(&mut covered, tg.w, tg.h, fixed, winding);
        }
        for (pixel, &hit) in tg.px.iter_mut().zip(&covered) {
            if hit {
                *pixel = over_warp(color, *pixel);
            }
        }
    }
    tg.keep_clipped(&before);
    Ok(())
}

fn mesh_triangle(covered: &mut [bool], width: usize, height: usize, mut triangle: [[i64; 2]; 3], winding: f64) {
    let [[ax, ay], [bx, by], [cx, cy]] = triangle;
    let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    // Snapping can reverse a thin clipped fragment. It then contributes no coverage.
    if area == 0 || winding == 0.0 || (area > 0) != (winding > 0.0) {
        return;
    }
    if area < 0 {
        triangle.swap(1, 2);
    }
    let edges = std::array::from_fn::<_, 3, _>(|i| {
        let [ax, ay] = triangle[i];
        let [bx, by] = triangle[(i + 1) % 3];
        let (dx, dy) = (bx - ax, by - ay);
        (ax, ay, dx, dy, dy < 0 || dy == 0 && dx > 0)
    });
    let first_pixel = |axis: usize| {
        let fixed = triangle.iter().map(|p| p[axis]).min().unwrap_or(0);
        ((fixed - 128).div_euclid(256).max(0)) as usize
    };
    let last_pixel = |axis: usize| {
        let fixed = triangle.iter().map(|p| p[axis]).max().unwrap_or(0);
        ((fixed - 128).div_euclid(256).max(0)) as usize + 1
    };
    for y in first_pixel(1)..last_pixel(1).min(height) {
        for x in first_pixel(0)..last_pixel(0).min(width) {
            let (px, py) = (x as i64 * 256 + 128, y as i64 * 256 + 128);
            covered[y * width + x] |= edges.iter().all(|&(ax, ay, dx, dy, top_left)| {
                let distance = dx * (py - ay) - dy * (px - ax);
                distance > 0 || distance == 0 && top_left
            });
        }
    }
}

fn put_coverage(tg: &mut Target, cov: Vec<u32>, paint: &Paint, blend: Blend) {
    hit(clause::D2D_FILL_AACOVER);
    for (i, n) in cov.into_iter().enumerate() {
        if n == 0 {
            continue;
        }
        let src = paint.at(i % tg.w, i / tg.w);
        let p = &mut tg.px[i];
        // The coverage byte is (n * 4 * 255 + 128) >> 8 for n of 64 samples.
        // Apply coverage to each premultiplied channel before source-over.
        hit(clause::D2D_FILL_AABLEND);
        let k = Samples::Fill.byte(n);
        *p = match blend {
            Blend::Warp => over_warp(mul8(src, k), *p),
            Blend::Shader => over(scale_by(src, k), *p),
            Blend::ShaderWithWarpCoverage => over(mul8(src, k), *p),
        };
    }
}

/// Sutherland-Hodgman: a polygon cut to a convex quadrilateral (corners in either order)
fn in_fixed_scan(&(x, y): &(f64, f64)) -> bool {
    let limit = f64::from(FIXED_SCAN_LIMIT);
    x.abs() < limit && y.abs() < limit
}

/// The scanner cannot use a contour if the guard cut leaves an out-of-range vertex.
fn clip_scan_guard(p: &[(f64, f64)]) -> Option<Vec<(f64, f64)>> {
    let g = f64::from(SCAN_GUARD);
    let clipped = clip_convex(p, &[(-g, -g), (g, -g), (g, g), (-g, g)]);
    clipped.iter().all(in_fixed_scan).then_some(clipped)
}

fn scan_edges(points: impl Iterator<Item = P> + Clone) -> impl Iterator<Item = (P, P)> {
    points.clone().zip(points.clone().skip(1).chain(points.take(1))).filter_map(move |(a, b)| {
        let (top, bottom) = if a.1 < b.1 { (a, b) } else { (b, a) };
        (top.1 < bottom.1).then_some((top, bottom))
    })
}

fn scan_numerator(((x0, y0), (x1, y1)): (P, P)) -> f32 {
    x0 * y1 - x1 * y0
}

/// Signed intercept numerators of edges that cross the target's vertical extent.
fn scan_intercepts(points: impl Iterator<Item = P> + Clone, height: f32) -> impl Iterator<Item = f32> {
    scan_edges(points).filter(move |(top, bottom)| top.1 < height && bottom.1 > 0.0)
        .map(scan_numerator)
}

fn negative_scan_overflow(points: impl Iterator<Item = P> + Clone, height: f32) -> bool {
    scan_intercepts(points, height).any(|v| v.is_infinite() && v.is_sign_negative())
}

/// Two finite coordinate products can overflow when subtracted.
fn scan_products_can_overflow([l, t, r, b]: [f32; 4]) -> bool {
    l.abs().max(r.abs()) * t.abs().max(b.abs()) > f32::MAX * 0.5
}

/// A finite straight contour can still overflow the scan setup on more than one edge.
fn finite_mask_copies<Points: Iterator<Item = P> + Clone>(
    mut contours: impl Iterator<Item = Points> + Clone,
    height: f32,
) -> bool {
    contours.clone().flatten().all(|(x, y)| x.is_finite() && y.is_finite())
        && contours.any(|points| {
            let bounds = points.clone().fold(
                [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
                |[l, t, r, b], (x, y)| [l.min(x), t.min(y), r.max(x), b.max(y)],
            );
            if layer_edge_overflow(bounds) && aligned_rectangle(&points.clone().collect::<Vec<_>>(), bounds) {
                return true;
            }
            let mut negative = false;
            let mut active_overflow = false;
            let mut finite_right = false;
            let mut outside_overflow = false;
            for edge in scan_edges(points) {
                let (top, bottom) = edge;
                let numerator = scan_numerator(edge);
                let overflow = numerator == f32::INFINITY || numerator.is_nan();
                if top.1 < height && bottom.1 > 0.0 {
                    negative |= numerator == f32::NEG_INFINITY;
                    active_overflow |= overflow;
                    finite_right |= numerator.is_finite() && numerator >= 0.0;
                } else {
                    outside_overflow |= overflow;
                }
            }
            negative && (active_overflow || (finite_right && outside_overflow))
        })
}

/// A failed cut can still copy when the left edge reaches infinity and the right edge is finite.
fn failed_mask_copies(figures: &[Fig], height: f32) -> bool {
    if !curve_points(figures).any(|(x, y)| x.is_infinite() && x.is_sign_negative()
        && y.is_infinite() && y.is_sign_positive()) {
        return false;
    }
    let mut left = false;
    let mut right = false;
    for figure in figures {
        let points: Vec<_> = curve_points(std::slice::from_ref(figure)).collect();
        for v in scan_intercepts(points.iter().copied(), height) {
            if v.is_infinite() {
                if v.is_sign_positive() {
                    return false;
                }
                left = true;
            }
            right |= v.is_finite() && v > 0.0;
        }
    }
    left && right
}

/// A failed strip retains an extent with three distinct finite points or an infinite corner.
fn failed_mask_has_surface(figures: &[Fig]) -> bool {
    figures.iter().any(|figure| {
        let mut finite = [None; 2];
        for (x, y) in curve_points(std::slice::from_ref(figure)) {
            if x.is_infinite() && y.is_infinite() {
                return true;
            }
            let point = Some((x, y));
            if x.is_finite() && y.is_finite() && !finite.contains(&point) {
                let Some(slot) = finite.iter_mut().find(|seen| seen.is_none()) else { return true; };
                *slot = point;
            }
        }
        false
    })
}

fn lost_layer_scanline(corners: [P; 4], height: f32) -> bool {
    let limit = FIXED_SCAN_LIMIT;
    corners.iter().any(|&(x, y)| x.abs() > limit || y.abs() > limit)
        && negative_scan_overflow(corners.into_iter(), height)
        && clip_scan_guard(&corners.map(|(x, y)| (f64::from(x), f64::from(y)))).is_none()
}

fn clip_convex(p: &[(f64, f64)], q: &[(f64, f64); 4]) -> Vec<(f64, f64)> {
    let area: f64 = (0..4).map(|k| cross0(q[k], q[(k + 1) % 4])).sum();
    let mut out = p.to_vec();
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) % 4]);
        let side = |p: (f64, f64)| ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)) * area.signum();
        let input = std::mem::take(&mut out);
        for i in 0..input.len() {
            let (c, d) = (input[(i + input.len() - 1) % input.len()], input[i]);
            let (sc, sd) = (side(c), side(d));
            if sd >= 0.0 {
                if sc < 0.0 {
                    let t = sc / (sc - sd);
                    out.push((c.0 + t * (d.0 - c.0), c.1 + t * (d.1 - c.1)));
                }
                out.push(d);
            } else if sc >= 0.0 {
                let t = sc / (sc - sd);
                out.push((c.0 + t * (d.0 - c.0), c.1 + t * (d.1 - c.1)));
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

fn cross0(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// what a count of 8 x 8 samples is the coverage of
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Samples {
    /// a filled primitive's edge (D2D.FILL.AABLEND)
    Fill,
    /// a layer's bounds and mask (D2D.LAYER.MASK)
    Mask,
}

impl Samples {
    /// MEASURED: the byte of n samples of 64; the two differ only at n = 32 (128 against 127,
    /// layerfit-*: the half covered column of the mask sweep)
    fn byte(self, n: u32) -> u32 {
        debug_assert!(n <= 64);
        match self {
            Self::Fill => (n * 4 * 255 + 0x80) >> 8,
            Self::Mask => (n * 4 * 255 + 0x7f) >> 8,
        }
    }
}

/// MEASURED (D2D.FILL.AA28): a coordinate in 1/16 pixel, ceil(16 v) - 1
fn snap16(v: f64) -> i64 {
    hit(clause::D2D_FILL_AA28);
    (16.0 * v).ceil() as i64 - 1
}

/// the coverage of closed polygons in 1/16 pixel (D2D.FILL.AA28): samples in eighths
fn coverage16(tg: &Target, ps: &[Vec<(i64, i64)>], wind: bool) -> Vec<u32> {
    samples16(tg, ps, wind).into_iter().map(u64::count_ones).collect()
}

/// which of each pixel's 64 samples (bit 8 row + column) closed polygons in 1/16 pixel cover
fn samples16(tg: &Target, ps: &[Vec<(i64, i64)>], wind: bool) -> Vec<u64> {
    let edges = fixed_edges(ps, 8, 16);
    let mut out = vec![0u64; tg.w * tg.h];
    let cols = 8 * tg.w as i64;
    let mut act = Vec::new();
    for j in 0..8 * tg.h as i64 {
        for (a, b) in spans(&edges, j, wind, 16, &mut act) {
            for c in a.max(0)..b.min(cols) {
                out[(j >> 3) as usize * tg.w + (c >> 3) as usize] |= 1 << ((j & 7) * 8 + (c & 7));
            }
        }
    }
    out
}

/// the ceiling of a / b, b > 0
fn ceil_div(a: i64, b: i64) -> i64 {
    -(-a).div_euclid(b)
}

/// The forward differences of a hardware flattener (hfd32's 64-bit ones, hfd64's 128-bit
/// ones): halving the step (the differences of a curve evaluated twice as often)
fn hfd_halve<T>(e: &mut [T; 4])
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Shr<i32, Output = T>,
{
    let [a, b, c, d] = *e;
    let c = (c + d) >> 3;
    *e = [a, (b - c) >> 1, c, d >> 2];
}

/// and one step along the curve
fn hfd_step<T>(e: &mut [T; 4])
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T>,
{
    let [a, b, c, d] = *e;
    *e = [a + b, b + c, c + (c - d), c];
}

/// WPF's Bezier32 (bezier.cpp, HfdBasis32): a cubic in 28.4 fixed point flattened by forward
/// differences; the points after the start, the last the end. None when it does not fit
/// (Bezier64's case)
pub fn hfd32(p: [(i64, i64); 4], clip: [i64; 4]) -> Option<Vec<(i64, i64)>> {
    const INITIAL: i64 = 10;
    const ADDITIONAL: i64 = 3;
    const SHIFT: i64 = INITIAL + ADDITIONAL;
    const MAX_ERROR: i64 = 24 << ((2 * INITIAL) / 3);
    const INITIAL_TEST: i64 = 24 << INITIAL;
    const TEST: i64 = INITIAL_TEST << ADDITIONAL;
    #[derive(Clone, Copy)]
    struct Hfd {
        e: [i64; 4],
    }
    impl Hfd {
        fn init(p1: i64, p2: i64, p3: i64, p4: i64) -> Option<Hfd> {
            let mut h = Hfd { e: [p1 << INITIAL, (p4 - p1) << INITIAL, 6 * (p2 - p3 - p3 + p4), 6 * (p1 - p2 - p2 + p3)] };
            if h.error() >= MAX_ERROR {
                return None;
            }
            h.e[2] <<= INITIAL;
            h.e[3] <<= INITIAL;
            Some(h)
        }
        fn error(&self) -> i64 {
            self.e[2].abs().max(self.e[3].abs())
        }
        fn parent_error4(&self) -> i64 {
            self.e[3].abs().max((self.e[2] + self.e[2] - self.e[3]).abs())
        }
        fn value(&self) -> i64 {
            (self.e[0] + (1 << (SHIFT - 1))) >> SHIFT
        }
        fn lazy_halve(&mut self, shift: i64) {
            self.e[2] = (self.e[2] + self.e[3]) >> 1;
            self.e[1] = (self.e[1] - (self.e[2] >> shift)) >> 1;
        }
        fn steady(&mut self, shift: i64) {
            self.e[0] <<= ADDITIONAL;
            self.e[1] <<= ADDITIONAL;
            let l = shift - ADDITIONAL;
            if l < 0 {
                self.e[2] <<= -l;
                self.e[3] <<= -l;
            } else {
                self.e[2] >>= l;
                self.e[3] >>= l;
            }
        }
        fn halve(&mut self) {
            hfd_halve(&mut self.e);
        }
        fn double(&mut self) {
            self.e[1] += self.e[1] + self.e[2];
            self.e[3] <<= 2;
            self.e[2] = (self.e[2] << 3) - self.e[3];
        }
        fn step(&mut self) {
            hfd_step(&mut self.e);
        }
    }
    let xs = p.map(|q| q.0);
    let ys = p.map(|q| q.1);
    let bound = [xs.into_iter().min()? - 16, ys.into_iter().min()? - 16, xs.into_iter().max()? + 16, ys.into_iter().max()? + 16];
    let rel = p.map(|q| (q.0 - bound[0], q.1 - bound[1]));
    if rel.iter().any(|q| (q.0 | q.1) & 0xffff_c000 != 0) {
        return None;
    }
    let mut x = Hfd::init(rel[0].0, rel[1].0, rel[2].0, rel[3].0)?;
    let mut y = Hfd::init(rel[0].1, rel[1].1, rel[2].1, rel[3].1)?;
    let mut steps: i64 = 1;
    let mut shift = 0;
    let meets = bound[0] < clip[2] && bound[1] < clip[3] && bound[2] > clip[0] && bound[3] > clip[1];
    if meets {
        loop {
            let test = INITIAL_TEST << shift;
            if x.error() <= test && y.error() <= test {
                break;
            }
            shift += 2;
            x.lazy_halve(shift);
            y.lazy_halve(shift);
            steps <<= 1;
        }
    }
    x.steady(shift);
    y.steady(shift);
    x.step();
    y.step();
    steps -= 1;
    let mut out = Vec::new();
    loop {
        out.push((x.value() + bound[0], y.value() + bound[1]));
        if steps == 0 {
            return Some(out);
        }
        if x.error().max(y.error()) > TEST {
            x.halve();
            y.halve();
            steps <<= 1;
        }
        while steps & 1 == 0 && x.parent_error4() <= TEST >> 2 && y.parent_error4() <= TEST >> 2 {
            x.double();
            y.double();
            steps >>= 1;
        }
        steps -= 1;
        x.step();
        y.step();
    }
}

/// WPF's Bezier64 (bezier.cpp, HfdBasis64), for a cubic Bezier32 cannot take: 28 fraction
/// bits, a coarse subdivision whose pieces are flattened again to 3 << 31
pub fn hfd64(p: [(i64, i64); 4], clip: [i64; 4]) -> Vec<(i64, i64)> {
    const FRACTION: i64 = 28;
    const ERROR_HIGH: i128 = ((6 * (1i128 << 15)) >> (32 - FRACTION)) << 32;
    const ERROR_LOW: i128 = 3i128 << 31;
    #[derive(Clone, Copy)]
    struct Hfd {
        e: [i128; 4],
    }
    impl Hfd {
        fn init(p1: i64, p2: i64, p3: i64, p4: i64) -> Hfd {
            let (p1, p2, p3, p4) = (i128::from(p1), i128::from(p2), i128::from(p3), i128::from(p4));
            let e2 = p2 - p3 - p3 + p4;
            let e3 = p1 - p2 - p2 + p3;
            Hfd { e: [p1 << FRACTION, (p4 - p1) << FRACTION, (3 * e2) << (FRACTION + 1), (3 * e3) << (FRACTION + 1)] }
        }
        fn error(&self) -> i128 {
            self.e[2].abs().max(self.e[3].abs())
        }
        fn parent_error(&self) -> i128 {
            (self.e[3] << 2).abs().max(((self.e[2] << 3) - (self.e[3] << 2)).abs())
        }
        fn value(&self) -> i64 {
            ((self.e[0] + (1 << (FRACTION - 1))) >> FRACTION) as i64
        }
        fn untransform(&self) -> [i64; 4] {
            let e = self.e;
            let p2 = e[1] * 3;
            let mut p1 = p2 * 2 - e[2];
            let mut p2 = p1 * 2 - e[3];
            p1 -= e[3] * 2;
            p1 /= 18;
            p2 /= 18;
            p1 += e[0];
            p2 += e[0];
            let p3 = e[0] + e[1];
            let r = |v: i128| ((v + (1 << (FRACTION - 1))) >> FRACTION) as i64;
            [r(e[0]), r(p1), r(p2), r(p3)]
        }
        fn halve(&mut self) {
            hfd_halve(&mut self.e);
        }
        fn double(&mut self) {
            self.e[1] = (self.e[1] << 1) + self.e[2];
            self.e[3] <<= 2;
            self.e[2] = (self.e[2] << 3) - self.e[3];
        }
        fn step(&mut self) {
            hfd_step(&mut self.e);
        }
    }
    let mut xh = Hfd::init(p[0].0, p[1].0, p[2].0, p[3].0);
    let mut yh = Hfd::init(p[0].1, p[1].1, p[2].1, p[3].1);
    let mut high: i64 = 1;
    while xh.error() > ERROR_HIGH || yh.error() > ERROR_HIGH {
        high <<= 1;
        xh.halve();
        yh.halve();
    }
    let (mut xl, mut yl) = (xh, yh);
    let mut low: i64 = 0;
    let mut out = Vec::new();
    loop {
        if low == 0 {
            let (ax, ay) = (xh.untransform(), yh.untransform());
            xl = Hfd::init(ax[0], ax[1], ax[2], ax[3]);
            yl = Hfd::init(ay[0], ay[1], ay[2], ay[3]);
            low = 1;
            let bound = [ax.into_iter().min().unwrap_or(0) - 16, ay.into_iter().min().unwrap_or(0) - 16, ax.into_iter().max().unwrap_or(0) + 16, ay.into_iter().max().unwrap_or(0) + 16];
            if bound[0] < clip[2] && bound[1] < clip[3] && bound[2] > clip[0] && bound[3] > clip[1] {
                while xl.error() > ERROR_LOW || yl.error() > ERROR_LOW {
                    low <<= 1;
                    xl.halve();
                    yl.halve();
                }
            }
            high -= 1;
            if high != 0 {
                xh.step();
                yh.step();
                if xh.error() > ERROR_HIGH || yh.error() > ERROR_HIGH {
                    high <<= 1;
                    xh.halve();
                    yh.halve();
                }
                while high & 1 == 0 && xh.parent_error() <= ERROR_HIGH && yh.parent_error() <= ERROR_HIGH {
                    xh.double();
                    yh.double();
                    high >>= 1;
                }
            }
        }
        xl.step();
        yl.step();
        out.push((xl.value(), yl.value()));
        low -= 1;
        if low == 0 && high == 0 {
            return out;
        }
        if xl.error() > ERROR_LOW || yl.error() > ERROR_LOW {
            low <<= 1;
            xl.halve();
            yl.halve();
        }
        while low & 1 == 0 && xl.parent_error() <= ERROR_LOW && yl.parent_error() <= ERROR_LOW {
            xl.double();
            yl.double();
            low >>= 1;
        }
    }
}
