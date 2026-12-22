//! The pen of width 1 through a transform that stretches it past a cosmetic line and is not a
//! uniform diagonal scale (GDI.MAP.DRAWADV): the ellipse a circle of diameter one logical unit
//! becomes, as a polygon in 28.4, and the contours a line or a rectangle's outline fills with
//! it. MEASURED: golden xform draw-*, fraclineadv-*, fracmirror-*.

use super::gdiwide::{half_pixel, inward, miter_tip, HOBBY1};

/// a 28.4 fixed point
pub type Pt = (i64, i64);
/// a contour to fill WINDING
pub type Contour = Vec<Pt>;
/// a transform's linear part: x' = x m[0] + y m[2], y' = x m[1] + y m[3]
pub type Linear = [f32; 4];

/// how far (in pixels) an ellipse's quarter may leave its chord before it gets its middle vertex
const FLATNESS: f64 = 0.25;
/// (√2 - 1) / 2: the distance of a quarter's middle from its chord, over |A + B|
const SAGITTA: f64 = (std::f64::consts::SQRT_2 - 1.0) / 2.0;

/// a pen vertex: where the transform puts it, and where it is drawn
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Vertex {
    /// to 1/16 of a pixel
    exact: Pt,
    /// to the half pixel, never the centre
    drawn: Pt,
}

impl Vertex {
    fn new(x: f64, y: f64) -> Vertex {
        // (in range: a matrix large enough to saturate here draws off any surface)
        let exact = ((x * 16.0).round() as i64, (y * 16.0).round() as i64);
        let drawn = match half(exact) {
            (0, 0) if exact.0.saturating_abs() >= exact.1.saturating_abs() => (if exact.0 >= 0 { 8 } else { -8 }, 0),
            (0, 0) => (0, if exact.1 >= 0 { 8 } else { -8 }),
            v => v,
        };
        Vertex { exact, drawn }
    }
    fn opposite(self) -> Vertex {
        let neg = |p: Pt| (p.0.saturating_neg(), p.1.saturating_neg());
        Vertex { exact: neg(self.exact), drawn: neg(self.drawn) }
    }
}

/// a pen vertex about the point p: 1/16 of a pixel nearer it where p is a whole pixel
fn pulled(p: Pt, v: Pt) -> Pt {
    if p.0.rem_euclid(16) != 0 || p.1.rem_euclid(16) != 0 {
        return v;
    }
    let (x, y) = inward((i128::from(v.0), i128::from(v.1)));
    (narrow(x), narrow(y))
}

fn half(p: Pt) -> Pt {
    let one = |v: i64| narrow(half_pixel(i128::from(v)));
    (one(p.0), one(p.1))
}

fn narrow(v: i128) -> i64 {
    i64::try_from(v).unwrap_or(if v < 0 { i64::MIN } else { i64::MAX })
}

fn add(a: Pt, b: Pt) -> Pt {
    (a.0.saturating_add(b.0), a.1.saturating_add(b.1))
}

fn sub(a: Pt, b: Pt) -> Pt {
    (a.0.saturating_sub(b.0), a.1.saturating_sub(b.1))
}

fn cross(a: Pt, b: Pt) -> i128 {
    i128::from(a.0).saturating_mul(i128::from(b.1)).saturating_sub(i128::from(a.1).saturating_mul(i128::from(b.0)))
}

/// the transformed pen's vertices once around, each opposite the one half the ring further
struct Pen(Vec<Vertex>);

impl Pen {
    /// the ellipse of radius half a logical unit: its two conjugate radii, each quarter between
    /// them split once in the middle where it leaves its chord by more than FLATNESS
    fn ellipse(m: Linear) -> Pen {
        let [a0, a1, b0, b1] = m.map(|v| f64::from(v) / 2.0);
        // (walked in the order of increasing angle, whichever way the transform turns)
        let (a, b) = if a0 * b1 - a1 * b0 >= 0.0 { ((a0, a1), (b0, b1)) } else { ((b0, b1), (a0, a1)) };
        let mut ring = Vec::new();
        for (p, q) in [(a, b), (b, (-a.0, -a.1))] {
            ring.push(Vertex::new(p.0, p.1));
            let s = (p.0 + q.0, p.1 + q.1);
            if s.0.abs().max(s.1.abs()) * SAGITTA > FLATNESS {
                ring.push(Vertex::new(s.0 * std::f64::consts::FRAC_1_SQRT_2, s.1 * std::f64::consts::FRAC_1_SQRT_2));
            }
        }
        Pen::closed(ring)
    }
    /// the one pixel Hobby pen
    fn pixel() -> Pen {
        let vertex = |&(x, y): &(i32, i32)| (i64::from(x), i64::from(y));
        Pen(HOBBY1.iter().rev().map(vertex).map(|v| Vertex { exact: v, drawn: v }).collect())
    }
    /// half a ring and its opposite
    fn closed(mut ring: Vec<Vertex>) -> Pen {
        let other: Vec<Vertex> = ring.iter().map(|v| v.opposite()).collect();
        ring.extend(other);
        Pen(ring)
    }
    /// the pen a segment along d is drawn with: the ellipse, or the one pixel pen where the
    /// ellipse's half thickness across the segment is under a third of a pixel
    fn across(m: Linear, d: Pt) -> Pen {
        let (dx, dy) = (d.0 as f64, d.1 as f64);
        let [a0, a1, b0, b1] = m.map(f64::from);
        // (twice the half thickness times |d|: the transform's transpose on the normal)
        let (u, v) = (a1 * dx - a0 * dy, b1 * dx - b0 * dy);
        if 9.0 * (u * u + v * v) < 4.0 * (dx * dx + dy * dy) { Pen::pixel() } else { Pen::ellipse(m) }
    }
    /// the vertex furthest to the left of direction d (seen with y down)
    fn side(&self, d: Pt) -> usize {
        let mut best = (0, i128::MIN);
        for (i, v) in self.0.iter().enumerate() {
            let h = cross(v.exact, d);
            if h > best.1 {
                best = (i, h);
            }
        }
        best.0
    }
    fn at(&self, i: usize) -> Pt {
        self.0.iter().cycle().nth(i).map_or((0, 0), |v| v.drawn)
    }
    /// the vertices from index `from` half way around, about the point p: the ends as drawn, those
    /// between pulled 1/16 of a pixel inward where p is a whole pixel
    fn cap(&self, p: Pt, from: usize, out: &mut Contour) {
        let n = self.0.len() / 2;
        for k in 0..=n {
            let v = self.at(from.saturating_add(k));
            out.push(add(p, if k == 0 || k == n { v } else { pulled(p, v) }));
        }
    }
    /// a segment with a round cap at each end; a point is the whole pen
    fn stroke(&self, a: Pt, b: Pt) -> Contour {
        if a == b {
            return self.0.iter().map(|v| add(a, pulled(a, v.drawn))).collect();
        }
        let i = self.side(sub(b, a));
        let mut out = Vec::new();
        self.cap(b, i, &mut out);
        self.cap(a, i.saturating_add(self.0.len() / 2), &mut out);
        out
    }
}

/// a line from a to b, both ends drawn; `whole` first takes them to whole pixels (halves up),
/// its pen still the one of the direction before (fracclip-14: 1 in 4 before, 1 in 2 after)
pub fn line(m: Linear, a: Pt, b: Pt, whole: bool) -> Contour {
    let pen = Pen::across(m, sub(b, a));
    let end = |p: Pt| if whole { (snap_pixel(p.0), snap_pixel(p.1)) } else { p };
    pen.stroke(end(a), end(b))
}

/// a 28.4 coordinate rounded to the nearest whole pixel, halves up
pub fn snap_pixel(v: i64) -> i64 {
    v.saturating_add(8).div_euclid(16).saturating_mul(16)
}

/// the outline of a rectangle's four transformed corners: each side the pen's two side vertices
/// along it, each corner's outside filled to its miter. (A rectangle's corners are square before
/// the transform, where the miter limit applies, so none is past it.)
pub fn outline(m: Linear, q: [Pt; 4]) -> Vec<Contour> {
    let [a, b, c, d] = q;
    // (the outside is left of the walk one way around, right the other)
    let turn = cross(sub(b, a), sub(c, b));
    let sides = [(a, b), (b, c), (c, d), (d, a)].map(|(p, r)| {
        let along = sub(r, p);
        let pen = Pen::across(m, along);
        let i = pen.side(along);
        let outer = pen.at(if turn >= 0 { i } else { i.saturating_add(pen.0.len() / 2) });
        (p, r, along, outer)
    });
    let mut out = Vec::new();
    for (i, &(p, r, along, v)) in sides.iter().enumerate() {
        out.push(wound(vec![add(p, v), add(r, v), sub(r, v), sub(p, v)]));
        let Some(&(_, _, next, u)) = sides.iter().cycle().nth(i.saturating_add(1)) else { continue };
        let wide = |p: Pt| (i128::from(p.0), i128::from(p.1));
        if let Some(tip) = miter_tip(wide(v), wide(along), wide(u), wide(next)) {
            out.push(wound(vec![r, add(r, v), add(r, (narrow(tip.0), narrow(tip.1))), add(r, u)]));
        }
    }
    out
}

/// a convex contour walked so that its area is positive: overlapping ones then fill as their
/// union, each pixel once
fn wound(mut c: Contour) -> Contour {
    let area = c.iter().zip(c.iter().cycle().skip(1)).fold(0i128, |s, (&p, &q)| s.saturating_add(cross(p, q)));
    if area < 0 {
        c.reverse();
    }
    c
}
