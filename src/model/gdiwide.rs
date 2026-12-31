//! Wide pen geometry: win32k's Hobby pen, caps and joins in 28.4 fixed point, ported from
//! the measured sake implementation. Turns an open polyline into the closed contours to fill;
//! the scan and ROP2 application happen in gdiline. On zero-length lines the pen vertices
//! placed on an integer pixel are pulled 1/16 of a pixel inward (MEASURED).

use super::gdipenxf::Linear;
use super::gdixform::{inverse, through};
use std::cmp::Ordering;

/// a 28.4 fixed point
type Pt = (i128, i128);

/// the shape of a line's ends
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Round,
    Square,
    Flat,
}

/// the shape of a polyline's bends
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Round,
    Bevel,
    Miter,
}

/// Hobby pen 1 pixel (MEASURED through WidenPath)
const HOBBY1: &[(i32, i32)] = &[(0, -8), (-8, 0), (0, 8), (8, 0)];
const HOBBY2: &[(i32, i32)] = &[(8, -16), (-8, -16), (-16, 0), (-8, 16), (8, 16), (16, 0)];
const HOBBY3: &[(i32, i32)] = &[(8, -24), (-8, -24), (-24, -8), (-24, 8), (-8, 24), (8, 24), (24, 8), (24, -8)];
const HOBBY4: &[(i32, i32)] = &[(8, -32), (-8, -32), (-24, -24), (-32, -8), (-32, 8), (-24, 24), (-8, 32), (8, 32), (24, 24), (32, 8), (32, -8), (24, -24)];
const HOBBY5: &[(i32, i32)] = &[(8, -40), (-8, -40), (-24, -32), (-32, -24), (-40, -8), (-40, 8), (-32, 24), (-24, 32), (-8, 40), (8, 40), (24, 32), (32, 24), (40, 8), (40, -8), (32, -24), (24, -32)];
const HOBBY6: &[(i32, i32)] = &[(8, -48), (-8, -48), (-24, -40), (-40, -24), (-48, -8), (-48, 8), (-40, 24), (-24, 40), (-8, 48), (8, 48), (24, 40), (40, 24), (48, 8), (48, -8), (40, -24), (24, -40)];
const HOBBY: [&[(i32, i32)]; 6] = [HOBBY1, HOBBY2, HOBBY3, HOBBY4, HOBBY5, HOBBY6];
/// below this width (28.4) the pen is a Hobby pen: 6.5 pixels
const HOBBY_LIMIT: i128 = 104;

fn add(a: i128, b: i128) -> i128 {
    a.saturating_add(b)
}
fn sub(a: i128, b: i128) -> i128 {
    a.saturating_sub(b)
}
fn mul(a: i128, b: i128) -> i128 {
    a.saturating_mul(b)
}
fn neg(a: i128) -> i128 {
    a.saturating_neg()
}
fn floor_div(value: i128, divisor: i128) -> i128 {
    value.div_euclid(divisor)
}

/// the Hobby pen of a width; wider flattened elliptical pens are unmeasured
pub fn hobby_pen(width: i128) -> Option<&'static [(i32, i32)]> {
    if width >= HOBBY_LIMIT {
        return None;
    }
    let n = floor_div(add(width, 8), 16).clamp(1, 6);
    HOBBY.get(usize::try_from(n.wrapping_sub(1)).unwrap_or(0)).copied()
}

/// the index `step` places after `index` around a ring of n
fn ring_step(index: usize, step: usize, n: usize) -> usize {
    index.wrapping_add(step).checked_rem(n).unwrap_or(0)
}

fn vertex(pen: &[(i32, i32)], index: usize) -> Pt {
    let (x, y) = pen.get(index).copied().unwrap_or((0, 0));
    (i128::from(x), i128::from(y))
}

/// a pen vertex 1/16 of a pixel nearer the pen's centre on each axis it leaves
fn inward(q: Pt) -> Pt {
    (sub(q.0, q.0.signum()), sub(q.1, q.1.signum()))
}

/// rounds to the half-pixel (8/16) grid, away from zero on ties
fn half_pixel(value: i128) -> i128 {
    let magnitude = floor_div(add(value.saturating_abs(), 4), 8);
    mul(value.signum(), mul(8, magnitude))
}

/// the pen's left and right draw vertices for a segment: when an edge runs parallel the
/// vertex further along the direction (normalized rightward, or downward on steep lines)
/// is taken — MEASURED in the real machine's WidenPath
fn draw_vertices(pen: &[(i32, i32)], dx: i128, dy: i128) -> (usize, usize) {
    let n = pen.len();
    let axis_vertex = pen.iter().any(|&(_, y)| y == 0);
    let adx = dx.saturating_abs();
    let ady = dy.saturating_abs();
    let steep = ady > mul(2, adx) || (ady == mul(2, adx) && axis_vertex);
    let negative = if steep { dy < 0 } else { dx < 0 || (dx == 0 && dy < 0) };
    let sign = if negative { -1 } else { 1 };
    let mut best = 0usize;
    let mut best_h = i128::MIN;
    let mut best_along = i128::MIN;
    for (index, &(x32, y32)) in pen.iter().enumerate() {
        let (x, y) = (i128::from(x32), i128::from(y32));
        let h = sub(mul(dy, x), mul(dx, y));
        let along = mul(sign, add(mul(dx, x), mul(dy, y)));
        if h > best_h || (h == best_h && along > best_along) {
            best_h = h;
            best_along = along;
            best = index;
        }
    }
    let half = n / 2;
    (best, ring_step(best, half, n))
}

/// the draw vertices of a stretched pen, in gdipenxf's order: the first of the first half's
/// furthest vertices, or the last of the second half's where it is further still — MEASURED
/// where an edge runs parallel (penline stretch-20, -22, -40, -64, -72, -96, -112, -114) and on a
/// point, where every vertex ties (stretch-16, stretch-42)
fn stretched_draw_vertices(pen: &[(i32, i32)], dx: i128, dy: i128) -> (usize, usize) {
    let n = pen.len();
    let half = n / 2;
    let reach = |index: usize| {
        let (x, y) = vertex(pen, index);
        sub(mul(dy, x), mul(dx, y))
    };
    // (max_by_key keeps the last of equals)
    let near = (0..half).rev().max_by_key(|&i| reach(i)).unwrap_or(0);
    let far = (half..n).max_by_key(|&i| reach(i)).unwrap_or(0);
    let best = if reach(far) > reach(near) { far } else { near };
    (best, ring_step(best, half, n))
}

/// rational num/den rounded onto the half-pixel grid: win32k's `8 floor((v + 4) / 8)`
fn round_half_grid(num: i128, den: i128) -> i128 {
    mul(8, floor_div(add(num, mul(4, den)), mul(8, den)))
}

/// the perpendicular vector of a flat side line, from the pen's center: the boundary point
/// whose tangent parallels the segment, parabola-interpolated between the draw vertex and
/// its neighbors as a rational, onto the half-pixel grid: biased a half unit by direction for a
/// Hobby pen; for a stretched one, `stretched_side`
fn flat_vector(pen: &[(i32, i32)], stretched: bool, axis_path: bool, dx0: i128, dy0: i128) -> Pt {
    let flip = dx0 < 0 || (dx0 == 0 && dy0 < 0);
    let dx = if flip { neg(dx0) } else { dx0 };
    let dy = if flip { neg(dy0) } else { dy0 };
    let nx = neg(dy);
    let ny = dx;
    let n = pen.len();
    let mut best = 0usize;
    let mut best_h = i128::MIN;
    for (index, &(x32, y32)) in pen.iter().enumerate() {
        let h = add(mul(nx, i128::from(x32)), mul(ny, i128::from(y32)));
        if h > best_h {
            best_h = h;
            best = index;
        }
    }
    let previous = vertex(pen, ring_step(best, n.wrapping_sub(1), n));
    let next = vertex(pen, ring_step(best, 1, n));
    let draw = vertex(pen, best);
    let hp = add(mul(nx, previous.0), mul(ny, previous.1));
    let hn = add(mul(nx, next.0), mul(ny, next.1));
    let (near, high_near, high_other) = if hp >= hn { (previous, hp, hn) } else { (next, hn, hp) };
    let den = add(sub(best_h, high_near), sub(best_h, high_other));
    let (vx, vy) = if den <= 0 {
        if stretched { stretched_grid(draw) } else { draw }
    } else if stretched {
        // (the pen's half from the second radius's opposite on, which gdipenxf's order walks back)
        let first = !(1..=n / 2).contains(&best);
        // (toward the draw vertex, from the edge to its nearer neighbor)
        let share = sub(best_h, high_near);
        let side = if hp >= hn { stretched_side(previous, draw, first, share, den) } else { stretched_side(draw, next, first, neg(share), den) };
        stretched_grid(side)
    } else {
        let wnum = sub(high_near, high_other);
        let den = mul(2, den);
        // (the coordinate times den)
        let between = |d: i128, b: i128| add(mul(d, den), mul(sub(b, d), wnum));
        let toward = |value: i128, sign: i128| round_half_grid(add(value, mul(sign, den / 2)), den);
        // With dx normalized positive, an ascending axis-path side breaks
        // a tie in its biased y coordinate toward the smaller grid point.
        let y = between(draw.1, near.1);
        let biased = add(y, mul(dx.signum(), den / 2));
        let tie = i128::from(axis_path && dy < 0);
        (toward(between(draw.0, near.0), dy.signum()), round_half_grid(sub(biased, tie), den))
    };
    if flip { (neg(vx), neg(vy)) } else { (vx, vy) }
}

/// where a side leaves a stretched pen, in 28.4: from the middle of the edge from tail to head, in
/// the pen's order, along it by the share num/den of its length, back where num is negative —
/// MEASURED (every flat side of penline stretch-*, penrect stretchrect-*, miterlimit-*, sidehalf-*): the
/// middle rounded down in the pen's first half and so up in the other, its opposite, the share to
/// nearest, halves on toward the head
fn stretched_side(tail: Pt, head: Pt, first: bool, num: i128, den: i128) -> Pt {
    let coordinate = |t: i128, h: i128| {
        let sum = add(t, h);
        let middle = if first { sum.div_euclid(2) } else { neg(neg(sum).div_euclid(2)) };
        let edge = sub(h, t);
        add(middle, mul(edge.signum(), round_ratio(mul(edge.saturating_abs(), num), den)))
    };
    (coordinate(tail.0, head.0), coordinate(tail.1, head.1))
}

/// a stretched pen's side onto the half-pixel grid, halves toward the center in x and away from
/// it in y (MEASURED: penrect stretchrect-14, -16, -17, -38, -45)
fn stretched_grid((x, y): Pt) -> Pt {
    (mul(x.signum(), half_pixel(sub(x.saturating_abs(), 1))), half_pixel(y))
}

/// compares `2a / sqrt(len2)` with integer b, squaring by sign
fn cmp_scaled_sqrt(a: i128, len2: i128, b: i128) -> Ordering {
    if a == 0 {
        return 0i128.cmp(&b);
    }
    if b == 0 {
        return a.cmp(&0);
    }
    let a_negative = a < 0;
    let b_negative = b < 0;
    if a_negative != b_negative {
        return if a_negative { Ordering::Less } else { Ordering::Greater };
    }
    let am = mul(2, a.saturating_abs());
    let bm = b.saturating_abs();
    let left = mul(am, am);
    let right = mul(mul(bm, bm), len2);
    let magnitude_order = left.cmp(&right);
    if a_negative { magnitude_order.reverse() } else { magnitude_order }
}

/// compares `a / sqrt(len2) + 1/2` with integer q
fn cmp_halfsqrt_to_int(a: i128, len2: i128, q: i128) -> Ordering {
    let b = sub(mul(2, q), 1);
    cmp_scaled_sqrt(a, len2, b)
}

/// the floor of `a / sqrt(len2) + 1/2`, scanning integers (the range stays within a radius)
fn floor_halfsqrt(a: i128, len2: i128, limit: i128) -> i128 {
    let lo = neg(add(limit, 1));
    let hi = add(limit, 1);
    let mut answer = lo;
    let mut q = lo;
    while q <= hi {
        if cmp_halfsqrt_to_int(a, len2, q) == Ordering::Less {
            break;
        }
        answer = q;
        q = add(q, 1);
    }
    answer
}

/// a square cap's extension along the segment: the half width projected onto the segment,
/// rounded to the nearest integer
fn square_extension(width: i128, dx: i128, dy: i128) -> Pt {
    let len2 = add(mul(dx, dx), mul(dy, dy));
    if len2 == 0 {
        return (0, 0);
    }
    let radius = width / 2;
    let limit = add(radius, 1);
    (floor_halfsqrt(mul(dx, radius), len2, limit), floor_halfsqrt(mul(dy, radius), len2, limit))
}

#[derive(Clone, Copy)]
struct Seg {
    dx: i128,
    dy: i128,
    left: usize,
    right: usize,
    perpendicular: Pt,
    extension: Pt,
}

/// the bend's turning direction: 0 straight, the sign picks the outer side (win32k's rule
/// on a reversal)
fn turn_sign(ax: i128, ay: i128, bx: i128, by: i128) -> i128 {
    let cross = sub(mul(ax, by), mul(ay, bx));
    if cross != 0 {
        return cross.signum();
    }
    if add(mul(ax, bx), mul(ay, by)) >= 0 {
        return 0;
    }
    let sx = if ax >= 0 { 1 } else { -1 };
    let sy = if ay >= 0 { 1 } else { -1 };
    let swap = ay.saturating_abs() > ax.saturating_abs() || (ay.saturating_abs() == ax.saturating_abs() && ay > 0);
    if (mul(sx, sy) < 0) != swap { -1 } else { 1 }
}

/// rational num/den rounded nearest, halves toward positive infinity
fn round_ratio(num: i128, den: i128) -> i128 {
    floor_div(add(mul(2, num), den), mul(2, den))
}

#[derive(Clone, Copy)]
struct PathLimit {
    radius_squared: f32,
    negative_turn: bool,
}

impl PathLimit {
    // #656: the incoming axis parameter is rounded to FLOAT before
    // multiplication by the length. The left rail is traversed backward.
    fn axis_tip(self, sa: Pt, da: Pt, sb: Pt, db: Pt) -> Option<Pt> {
        let (s, d, t, e) = if self.negative_turn { (sa, da, sb, db) } else { (sb, db, sa, da) };
        let scalar = |v| i32::try_from(v).ok().map(|n| super::d2d::single(f64::from(n)));
        let (dx, dy) = (scalar(d.0)?, scalar(d.1)?);
        let (ex, ey) = (scalar(e.0)?, scalar(e.1)?);
        let (wx, wy) = (scalar(sub(t.0, s.0))?, scalar(sub(t.1, s.1))?);
        let ratio = (wx * ey - wy * ex) / (dx * ey - dy * ex);
        let step = |v: f32| i128::from(super::gdiarc::trunc((v * ratio).round()));
        Some((add(s.0, step(dx)), add(s.1, step(dy))))
    }

    // MEASURED (#656): only the limit test uses whole pixels. Keep the tip
    // itself in 28.4. Round both coordinates down for a negative cross
    // product in device coordinates, up for a positive one.
    fn accepts(self, tip: Pt) -> bool {
        let bias = if self.negative_turn { 0 } else { 15 };
        let x = floor_div(add(tip.0, bias), 16);
        let y = floor_div(add(tip.1, bias), 16);
        let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) else { return false };
        let (x, y) = (f64::from(x), f64::from(y));
        x * x + y * y <= f64::from(self.radius_squared)
    }
}

/// the miter's intersection, or None past the limit (win32k falls back to a bevel)
fn miter_point(sa: Pt, da: Pt, sb: Pt, db: Pt, width: i128, path_limit: Option<PathLimit>) -> Option<Pt> {
    let (numx, numy, den) = miter_ratio(sa, da, sb, db)?;
    let tip = (round_ratio(numx, den), round_ratio(numy, den));
    if let Some(limit) = path_limit {
        let tip = if super::arch() == 32 { limit.axis_tip(sa, da, sb, db)? } else { tip };
        return limit.accepts(tip).then_some(tip);
    }
    let length2 = add(mul(numx, numx), mul(numy, numy));
    let maximum = mul(mul(10, width), den);
    if mul(4, length2) > mul(maximum, maximum) {
        return None;
    }
    Some(tip)
}

/// where the line through sa along da meets the one through sb along db, to 1/16 of a pixel;
/// None for parallel lines, and past ten half widths of the pen, five units before the transform
/// m: the tip taken back through it as DPtoLP does (GDI.XFORM.WORLDINV), each axis to the nearest
/// whole unit, halves away from zero (MEASURED: penrect miterlimit-*, stretchrect-*)
fn miter_tip(m: Linear, sa: Pt, da: Pt, sb: Pt, db: Pt) -> Option<Pt> {
    const LIMIT: f64 = 5.0;
    let (numx, numy, den) = miter_ratio(sa, da, sb, db)?;
    let tip = (round_ratio(numx, den), round_ratio(numy, den));
    let pixels = |v: i128| i32::try_from(v).map(|v| super::d2d::single(f64::from(v) / 16.0)).ok();
    let (x, y) = through(inverse(m)?, (pixels(tip.0)?, pixels(tip.1)?));
    let (x, y) = (f64::from(x).round(), f64::from(y).round());
    (x * x + y * y <= LIMIT * LIMIT).then_some(tip)
}

/// that intersection as x and y over a positive denominator
fn miter_ratio(sa: Pt, da: Pt, sb: Pt, db: Pt) -> Option<(i128, i128, i128)> {
    let den = sub(mul(da.0, db.1), mul(da.1, db.0));
    if den == 0 {
        return None;
    }
    let wx = sub(sb.0, sa.0);
    let wy = sub(sb.1, sa.1);
    let tnum = sub(mul(wx, db.1), mul(wy, db.0));
    let numx = add(mul(sa.0, den), mul(da.0, tnum));
    let numy = add(mul(sa.1, den), mul(da.1, tnum));
    Some(if den < 0 { (neg(numx), neg(numy), neg(den)) } else { (numx, numy, den) })
}

/// a small fixed-point vector to double precision, for angle ordering only (exact here)
fn small_float(value: i128) -> f64 {
    f64::from(i32::try_from(value).unwrap_or(0))
}

/// assembles the contour of an open polyline
struct Outliner<'a> {
    width: i128,
    path_radius_squared: Option<f32>,
    four_point_join: bool,
    cap: Cap,
    join: Join,
    pen: &'a [(i32, i32)],
    round_round: bool,
    round_join_sides: bool,
    #[cfg(test)]
    eager_segment_data: bool,
    /// the transform gdipenxf stretched the pen by; None for a Hobby pen
    stretched: Option<Linear>,
    closed: bool,
    max_x: i128,
    points: Vec<Pt>,
    out: Vec<Vec<Pt>>,
}

impl<'a> Outliner<'a> {
    fn new(width: i128, cap: Cap, join: Join, pen: &'a [(i32, i32)]) -> Outliner<'a> {
        let max_x = pen.iter().map(|&(x, _)| i128::from(x).saturating_abs()).max().unwrap_or(0);
        Outliner {
            width,
            path_radius_squared: None,
            four_point_join: false,
            cap,
            join,
            pen,
            round_round: cap == Cap::Round && join == Join::Round,
            round_join_sides: join == Join::Round && (cap != Cap::Flat || std::env::var("WIDEFLATSIDES").is_ok()),
            #[cfg(test)]
            eager_segment_data: false,
            stretched: None,
            closed: false,
            max_x,
            points: Vec::new(),
            out: Vec::new(),
        }
    }

    fn measured_path(&self) -> bool {
        (self.four_point_join || self.path_radius_squared.is_some()) && super::arch() == 32
    }

    fn seg(&self, a: Pt, b: Pt) -> Seg {
        let dx = sub(b.0, a.0);
        let dy = sub(b.1, a.1);
        let choose = if self.stretched.is_some() { stretched_draw_vertices } else { draw_vertices };
        // At 45 degrees the one-pixel diamond takes the support
        // further down instead of further right.
        let (left, right) = if self.four_point_join && self.width == 16 && dx == neg(dy) {
            let (l, r) = choose(self.pen, dy, dx);
            (r, l)
        } else {
            choose(self.pen, dx, dy)
        };
        // The square extension is read only by a square cap. If both
        // side selectors use the pen's vertices, neither reads the flat side.
        #[cfg(test)]
        let eager = self.eager_segment_data;
        #[cfg(not(test))]
        let eager = false;
        Seg {
            dx,
            dy,
            left,
            right,
            perpendicular: if eager || !self.round_round || !self.round_join_sides {
                flat_vector(self.pen, self.stretched.is_some(), self.measured_path(), dx, dy)
            } else {
                (0, 0)
            },
            extension: if eager || self.cap == Cap::Square {
                square_extension(self.width, dx, dy)
            } else {
                (0, 0)
            },
        }
    }

    fn push(&mut self, p: Pt, v: Pt) {
        if std::env::var_os("KIKIZAKE_WIDE_DEBUG3").is_some() {
            eprintln!("    push rel=({},{})", v.0, v.1);
        }
        if std::env::var_os("KIKIZAKE_WIDE_DEBUG").is_some() {
            eprintln!("push p=({},{}) v=({},{}) -> ({},{})", p.0, p.1, v.0, v.1, add(p.0, v.0), add(p.1, v.1));
        }
        self.points.push((add(p.0, v.0), add(p.1, v.1)));
    }

    /// the pen vertex at p, pulled 1/16 inward when p lies on an integer pixel
    fn pen_at(&mut self, p: Pt, index: usize) {
        let q = vertex(self.pen, index);
        let on_pixel = p.0.rem_euclid(16) == 0 && p.1.rem_euclid(16) == 0;
        self.push(p, if on_pixel { inward(q) } else { q });
    }

    /// walk the pen's vertices from a to b in the pen's order
    fn walk(&mut self, p: Pt, a: usize, b: usize, include_a: bool, include_b: bool) {
        if include_a {
            self.pen_at(p, a);
        }
        if a == b {
            return;
        }
        let n = self.pen.len();
        let mut k = ring_step(a, 1, n);
        while k != b {
            self.pen_at(p, k);
            k = ring_step(k, 1, n);
        }
        if include_b {
            self.pen_at(p, b);
        }
    }

    /// the ring walked backwards from a down to b: the intermediate vertices in decreasing
    /// index order, endpoints per the flags — EXPERIMENT for the left contour's outer joins
    fn walk_rev(&mut self, p: Pt, a: usize, b: usize, include_a: bool, include_b: bool) {
        if include_a {
            self.pen_at(p, a);
        }
        if a != b {
            let n = self.pen.len();
            let mut k = ring_step(a, n.wrapping_sub(1), n);
            while k != b {
                self.pen_at(p, k);
                k = ring_step(k, n.wrapping_sub(1), n);
            }
        }
        if include_b {
            self.pen_at(p, b);
        }
    }

    /// the pen vertices inside the wedge from offset a to offset b; vertices on the boundary
    /// rays are taken per the flags — angle order in double atan2 like the reference, ray
    /// membership in integer cross products
    fn wedge(&mut self, p: Pt, a: Pt, b: Pt, start_include: bool, end_include: bool) {
        let tau = std::f64::consts::TAU;
        let start_angle = small_float(a.1).atan2(small_float(a.0));
        let angle_of = |q: Pt| {
            let angle = small_float(q.1).atan2(small_float(q.0));
            let mut value = (start_angle - angle) % tau;
            if value < 0.0 {
                value += tau;
            }
            value
        };
        let on_ray = |ray: Pt, q: Pt| sub(mul(ray.0, q.1), mul(ray.1, q.0)) == 0 && add(mul(ray.0, q.0), mul(ray.1, q.1)) > 0;
        let width_angle = if on_ray(a, b) { tau } else { angle_of(b) };
        let mut list: Vec<(f64, usize)> = Vec::new();
        for index in 0..self.pen.len() {
            let q = vertex(self.pen, index);
            if on_ray(a, q) {
                if start_include {
                    list.push((0.0, index));
                }
            } else if on_ray(b, q) {
                if end_include {
                    list.push((width_angle, index));
                }
            } else {
                let angle = angle_of(q);
                if angle < width_angle {
                    list.push((angle, index));
                }
            }
        }
        if std::env::var("WEDGEORDER").as_deref() == Ok("ring") {
            list.sort_by_key(|&(_, index)| index);
        } else if std::env::var("WEDGEORDER").as_deref() == Ok("ringrev") {
            list.sort_by_key(|&(_, index)| std::cmp::Reverse(index));
        } else if std::env::var("WEDGEORDER").as_deref() == Ok("angledesc") {
            list.sort_by(|left, right| right.0.total_cmp(&left.0));
        } else {
            list.sort_by(|left, right| left.0.total_cmp(&right.0));
        }
        for (_, index) in list {
            self.pen_at(p, index);
        }
    }

    fn join_side(&self, seg: &Seg, right: bool) -> Pt {
        if self.round_join_sides {
            let q = vertex(self.pen, if right { seg.right } else { seg.left });
            (half_pixel(q.0), half_pixel(q.1))
        } else if right {
            seg.perpendicular
        } else {
            (neg(seg.perpendicular.0), neg(seg.perpendicular.1))
        }
    }

    fn cap_side(&self, seg: &Seg, right: bool) -> Pt {
        if self.round_round {
            let q = vertex(self.pen, if right { seg.right } else { seg.left });
            (half_pixel(q.0), half_pixel(q.1))
        } else if right {
            seg.perpendicular
        } else {
            (neg(seg.perpendicular.0), neg(seg.perpendicular.1))
        }
    }

    /// Compare the neighbors of the support along its outward normal.
    fn include_first(&self, seg: &Seg, q: usize) -> bool {
        let n = self.pen.len();
        let height = |i| {
            let (x, y) = vertex(self.pen, i);
            sub(mul(seg.dy, x), mul(seg.dx, y))
        };
        let a = height(ring_step(q, n.wrapping_sub(1), n));
        let b = height(ring_step(q, 1, n));
        if q == seg.left { a >= b } else { a <= b }
    }

    /// Width 3, flat caps and round joins. The inner arc is traversed
    /// between two copies of the side-center-side triple.
    fn flat_arc(&mut self, p: Pt, from: &Seg, to: &Seg, right: bool, inner: bool) {
        let support = |s: &Seg| if right { s.right } else { s.left };
        let (a, b) = (support(from), support(to));
        if a == b {
            return;
        }
        let v = vertex(self.pen, b);
        let repeat = v.0.saturating_abs() == self.max_x && mul(v.0, v.1) < 0;
        // Adjacent supports leave no inner fan unless the outer
        // reverse walk added the repeated support.
        if inner && ring_step(a, 1, self.pen.len()) == b && !(right && repeat) {
            return;
        }
        self.walk(p, a, b, self.include_first(from, a), !self.include_first(to, b));
        if !right && repeat {
            self.pen_at(p, b);
        }
    }

    /// the cap at p: at the start going around behind the segment, at the end ahead of it
    fn cap_at(&mut self, p: Pt, seg: &Seg, start: bool) {
        if self.cap == Cap::Round {
            let first_right = !start;
            let first = self.cap_side(seg, first_right);
            let second = self.cap_side(seg, !first_right);
            self.push(p, first);
            if self.measured_path() && !self.round_round {
                // #656: select the first vertex of the half ring before
                // snapping the perpendicular to the half-pixel grid.
                let n = self.pen.len();
                let q = if start { seg.left } else { seg.right };
                let skip = !self.include_first(seg, q);
                let first = ring_step(q, usize::from(skip), n);
                for i in 0..n / 2 {
                    self.pen_at(p, ring_step(first, i, n));
                }
            } else if self.round_round {
                let from = if start { seg.left } else { seg.right };
                let to = if start { seg.right } else { seg.left };
                self.walk(p, from, to, false, false);
            } else {
                // MEASURED (wp21/22 probes): the fan is a half-open ring walk — the start
                // cap takes its end-ray vertex and the end cap its start-ray vertex
                self.wedge(p, first, (neg(first.0), neg(first.1)), !start, start);
            }
            self.push(p, second);
            return;
        }
        let first = self.cap_side(seg, !start);
        let second = self.cap_side(seg, start);
        if self.cap == Cap::Square {
            let extension = if start { (neg(seg.extension.0), neg(seg.extension.1)) } else { seg.extension };
            self.push(p, (add(first.0, extension.0), add(first.1, extension.1)));
            self.push(p, (add(second.0, extension.0), add(second.1, extension.1)));
        } else {
            self.push(p, first);
            self.push(p, second);
        }
    }

    /// one side of a join at p, going from before to after along the contour
    fn join_at(&mut self, p: Pt, before: &Seg, after: &Seg, right: bool, outer: bool) {
        if std::env::var_os("KIKIZAKE_WIDE_DEBUG").is_some() {
            eprintln!("join_at p=({},{}) before d=({},{}) after d=({},{}) right={} outer={}", p.0, p.1, before.dx, before.dy, after.dx, after.dy, right, outer);
        }
        if std::env::var_os("KIKIZAKE_WIDE_DEBUG2").is_some() {
            let da0 = if right { before.right } else { before.left };
            let db0 = if right { after.right } else { after.left };
            eprintln!("  da={} db={} npen={}", da0, db0, self.pen.len());
        }
        let sa = self.join_side(before, right);
        let sb = self.join_side(after, right);
        let da = if right { before.right } else { before.left };
        let db = if right { after.right } else { after.left };
        // Equal quantized sides share one point on each rail. Otherwise
        // even a miter coincident with a neighboring vertex has its own entry.
        if (self.measured_path() && sa == sb) || (self.round_join_sides && da == db) {
            self.push(p, sa);
            return;
        }
        self.push(p, sa);
        if outer {
            match self.join {
                Join::Round => {
                    if self.round_join_sides {
                        let q = vertex(self.pen, db);
                        let (x, y) = (after.dx.saturating_abs(), after.dy.saturating_abs());
                        let steep = y > x || (self.four_point_join && y == x);
                        let include = !right && steep && q.0.saturating_abs() == self.max_x && mul(q.0, q.1) <= 0;
                        if !right && self.closed {
                            // MEASURED (wclosed probes): the left contour of a closed figure
                            // walks outer round joins backward through the ring, end vertices
                            // only when strictly inside the perpendicular span (cross tests)
                            let perp_a = (before.dy, neg(before.dx));
                            let perp_b = (after.dy, neg(after.dx));
                            let va = vertex(self.pen, da);
                            let vb = vertex(self.pen, db);
                            let cross_a = sub(mul(perp_a.0, va.1), mul(perp_a.1, va.0));
                            let cross_b = sub(mul(perp_b.0, vb.1), mul(perp_b.1, vb.0));
                            let inc_a = cross_a < 0;
                            let inc_b = if std::env::var("WIDEREVDB").is_ok() { cross_b > 0 } else { false };
                            self.walk_rev(p, da, db, inc_a, inc_b);
                        } else {
                            self.walk(p, da, db, false, include);
                        }
                    } else if self.four_point_join {
                        self.flat_arc(p, before, after, right, false);
                    } else {
                        let anti = sa.0 == neg(sb.0) && sa.1 == neg(sb.1);
                        self.wedge(p, sa, sb, !anti, !anti);
                    }
                }
                Join::Bevel => {}
                Join::Miter => {
                    let (da, db) = ((before.dx, before.dy), (after.dx, after.dy));
                    let tip = match self.stretched {
                        Some(m) => miter_tip(m, sa, da, sb, db),
                        None => {
                            // The outer rail is the right one exactly on a negative turn.
                            let limit = self.path_radius_squared.map(|radius_squared| PathLimit {
                                radius_squared, negative_turn: right,
                            });
                            miter_point(sa, da, sb, db, self.width, limit)
                        }
                    };
                    if let Some(miter) = tip {
                        self.push(p, miter);
                    }
                }
            }
        } else {
            if self.four_point_join {
                self.points.push(p);
                if self.cap == Cap::Flat {
                    self.push(p, sb);
                    self.flat_arc(p, after, before, right, true);
                    self.push(p, sa);
                    self.points.push(p);
                }
            } else if std::env::var("WIDEINNER").as_deref() == Ok("pure") {
                // EXPERIMENT: the RE two-path architecture emits only the +/- draw vector
                // endpoints at an inner join — no centre point, no fan
            } else {
                self.points.push(p);
                if self.join == Join::Round && self.cap == Cap::Flat {
                    self.push(p, sb);
                    match std::env::var("WIDEWEDGE").as_deref() {
                        Ok("swap") => self.wedge(p, sa, sb, false, false),
                        Ok("inc") => self.wedge(p, sb, sa, true, true),
                        Ok("inca") => self.wedge(p, sb, sa, true, false),
                        Ok("incb") => self.wedge(p, sb, sa, false, true),
                        Ok("none") => {},
                        Ok("excl") => self.wedge(p, sb, sa, false, false),
                        // MEASURED (wp23 probe, widen-4-11): the inner flat-cap round join
                        // takes the wedge with both boundary vertices included
                        _ => self.wedge(p, sb, sa, true, true),
                    }
                    self.push(p, sa);
                    self.points.push(p);
                }
            }
        }
        self.push(p, sb);
    }

    /// flush the gathered vertices as one closed figure
    fn flush(&mut self) {
        let mut figure: Vec<Pt> = Vec::new();
        let keep_tip = self.measured_path();
        let mut last: Option<Pt> = None;
        for point in self.points.iter().copied() {
            if keep_tip || last != Some(point) {
                figure.push(point);
                last = Some(point);
            }
        }
        while figure.len() >= 2 && figure.first() == figure.last() {
            figure.pop();
        }
        if figure.len() >= 3 {
            self.out.push(figure);
        }
        self.points.clear();
    }

    /// the closed figures gathered
    fn figures(self) -> Vec<Vec<(i64, i64)>> {
        let narrow = |v: i128| i64::try_from(v).unwrap_or(i64::MAX);
        self.out.into_iter().map(|figure| figure.into_iter().map(|(x, y)| (narrow(x), narrow(y))).collect()).collect()
    }

    /// a zero-length figure: the whole pen on round caps, nothing otherwise
    fn dot(&mut self, p: Pt) {
        if self.cap != Cap::Round {
            return;
        }
        if self.stretched.is_some() {
            // MEASURED (stretch-42): a line of no length, its two draw vertices to half a pixel
            let seg = self.seg(p, (add(p.0, 1), p.1));
            self.cap_at(p, &seg, true);
            self.cap_at(p, &seg, false);
        } else {
            for index in 0..self.pen.len() {
                self.pen_at(p, index);
            }
        }
        self.flush();
    }

    /// the contour of an open polyline: start cap, right side, end cap, left side
    fn open(&mut self, path: &[Pt]) {
        if path.len() < 2 {
            if let Some(&point) = path.first() {
                self.dot(point);
            }
            return;
        }
        let mut segs = Vec::new();
        for pair in path.windows(2) {
            let (Some(&a), Some(&b)) = (pair.first(), pair.get(1)) else { continue };
            segs.push(self.seg(a, b));
        }
        let (Some(&first_point), Some(&last_point), Some(first_seg), Some(last_seg)) = (path.first(), path.last(), segs.first(), segs.last()) else { return };
        self.cap_at(first_point, first_seg, true);
        for index in 0..segs.len().saturating_sub(1) {
            let (Some(s), Some(t), Some(&p)) = (segs.get(index), segs.get(index.wrapping_add(1)), path.get(index.wrapping_add(1))) else { continue };
            let turn = turn_sign(s.dx, s.dy, t.dx, t.dy);
            if turn == 0 {
                let side = self.join_side(s, true);
                self.push(p, side);
            } else {
                self.join_at(p, s, t, true, turn < 0);
            }
        }
        self.cap_at(last_point, last_seg, false);
        for index in (1..segs.len()).rev() {
            let (Some(s), Some(t), Some(&p)) = (segs.get(index), segs.get(index.wrapping_sub(1)), path.get(index)) else { continue };
            let turn = turn_sign(t.dx, t.dy, s.dx, s.dy);
            if turn == 0 {
                let side = self.join_side(s, false);
                self.push(p, side);
            } else {
                self.join_at(p, s, t, false, turn > 0);
            }
        }
        self.flush();
    }
}

/// consecutive duplicates removed
fn distinct(points: &[(i64, i64)]) -> Vec<Pt> {
    let mut out: Vec<Pt> = Vec::new();
    for &(x, y) in points {
        let point = (i128::from(x), i128::from(y));
        if out.last().copied() != Some(point) {
            out.push(point);
        }
    }
    while out.len() >= 2 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// the closed contours of an open polyline under a wide pen, vertices in 28.4 without a
/// repeated closing point; fill them WINDING. None on pens of 6.5 pixels or wider.
pub fn widen_open_fixed(points: &[(i64, i64)], width: i64, cap: Cap, join: Join) -> Option<Vec<Vec<(i64, i64)>>> {
    let width = i128::from(width);
    let pen = hobby_pen(width)?;
    widen_open_pen(points, i64::try_from(width).unwrap_or(i64::MAX), cap, join, pen)
}

// Three-point paths with a measured axis-aligned entry.
fn measured_entry(start: (i64, i64), bend: (i64, i64), end: (i64, i64)) -> bool {
    let x86 = super::arch() == 32;
    (start.1 == bend.1 && start.0 != bend.0 && end.1 != bend.1 && (start.0 < bend.0 || x86))
        || (x86 && start.0 == bend.0 && start.1 != bend.1 && end.0 != bend.0)
}

fn check_open_four(points: [(i64, i64); 4], max_step: i128) -> Option<()> {
    if super::arch() != 32 || points.iter().any(|&(x, y)| x.rem_euclid(16) != 0 || y.rem_euclid(16) != 0) {
        return None;
    }
    let [a, b, c, d] = points.map(|(x, y)| (i128::from(x), i128::from(y)));
    let edge = |p: Pt, q: Pt| (sub(q.0, p.0), sub(q.1, p.1));
    let (u, v, w) = (edge(a, b), edge(b, c), edge(c, d));
    let parallel = |p: Pt, q: Pt| mul(p.0, q.1) == mul(p.1, q.0);
    if a == d || parallel(u, v) || parallel(v, w) {
        return None;
    }
    [u, v, w].iter().all(|&(x, y)| x.saturating_abs() <= max_step && y.saturating_abs() <= max_step).then_some(())
}

pub(super) fn open_join(
    points: [(i64, i64); 4], stroke: &super::gdiline::Pen,
) -> Option<Vec<Vec<(i64, i64)>>> {
    use super::gdiline::Pen;
    check_open_four(points, 16 * 20)?;
    let (width, cap, join) = match stroke {
        Pen::Plain { style: 0, width: w @ (1 | 3), .. } => (*w, Cap::Round, Join::Round),
        Pen::Ext { style: 0x10000, width: 3, .. } => (3, Cap::Round, Join::Round),
        Pen::Ext { style: 0x10100, width: 4, .. } => (4, Cap::Square, Join::Round),
        Pen::Ext { style: 0x10200, width: 3, .. } => (3, Cap::Flat, Join::Round),
        Pen::Ext { style: 0x11000, width: 5, .. } => (5, Cap::Round, Join::Bevel),
        Pen::Plain { .. } | Pen::Ext { .. } | Pen::Null => return None,
    };
    let width = mul(16, i128::from(width));
    let mut outliner = Outliner::new(width, cap, join, hobby_pen(width)?);
    outliner.four_point_join = true;
    outliner.round_join_sides = join == Join::Round && cap != Cap::Flat;
    Some(outline_open(&points, outliner))
}

/// #656: one open figure, two noncollinear turns in device coordinates.
pub(super) fn open_miter(
    points: [(i64, i64); 4], stroke: &super::gdiline::Pen, limit: f32,
) -> Option<Vec<Vec<(i64, i64)>>> {
    use super::gdiline::Pen;
    let Pen::Ext { width: width @ 1..=6, style, .. } = stroke else { return None };
    let cap = match *style {
        0x12000 => Cap::Round,
        0x12200 => Cap::Flat,
        _ => return None,
    };
    if !matches!(limit, 2.0 | 10.0) {
        return None;
    }
    // The larger sweep scaled the (-9,13) edge up to 512 times.
    let max_step = if *width == 5 && limit.to_bits() == 10.0f32.to_bits() { 16 * 13 * 512 } else { 16 * 20 };
    check_open_four(points, max_step)?;
    let radius = limit * f32::from(i16::try_from(*width).ok()?) / 2.0;
    let width = mul(16, i128::from(*width));
    let mut outliner = Outliner::new(width, cap, Join::Miter, hobby_pen(width)?);
    outliner.path_radius_squared = Some(radius * radius);
    Some(outline_open(&points, outliner))
}

pub(super) fn widen_path_open(points: &[(i64, i64)], width: i64, cap: Cap, join: Join, limit: f32) -> Option<Vec<Vec<(i64, i64)>>> {
    let width = i128::from(width);
    let mut outliner = Outliner::new(width, cap, join, hobby_pen(width)?);
    if let [start, bend, end] = points
        && cap == Cap::Flat && (join == Join::Miter || (super::arch() == 32 && join == Join::Bevel))
        && measured_entry(*start, *bend, *end)
    {
        let radius = limit * (f32::from(i16::try_from(width).ok()?) / 32.0);
        outliner.path_radius_squared = Some(radius * radius);
    }
    Some(outline_open(points, outliner))
}

#[cfg(test)]
#[test]
fn segment_terms_are_identical_where_consumed_and_outlines_match() {
    let cases: &[&[(i64, i64)]] = &[
        &[(0, 0), (64, 0), (64, 64), (16, 80)],
        &[(16, -16), (-32, 48), (80, 16), (32, -64)],
        &[(0, 0), (0, 0), (32, 32), (-64, 16)],
        &[(5, 7)],
        &[(0, 0), (64, -64)],
    ];
    for arch in [32, 64] {
        super::ModelContext::recorded(arch, "").evaluate(|| {
            for width in [16, 48, 64, 80] {
                let pen = hobby_pen(width).unwrap();
                for cap in [Cap::Round, Cap::Flat, Cap::Square] {
                    for join in [Join::Round, Join::Bevel, Join::Miter] {
                        for four in [false, true] {
                            let make = |eager| {
                                let mut o = Outliner::new(width, cap, join, pen);
                                o.eager_segment_data = eager;
                                o.four_point_join = four;
                                if four {
                                    o.round_join_sides = join == Join::Round && cap != Cap::Flat;
                                }
                                if join == Join::Miter {
                                    o.path_radius_squared = Some(100.0);
                                }
                                o
                            };
                            let demand = make(false);
                            let d = demand.seg((0, 0), (64, 16));
                            let e = make(true).seg((0, 0), (64, 16));
                            assert_eq!((d.dx, d.dy, d.left, d.right), (e.dx, e.dy, e.left, e.right));
                            assert_eq!(d.extension, if cap == Cap::Square { e.extension } else { (0, 0) });
                            assert_eq!(d.perpendicular, if demand.round_round && demand.round_join_sides { (0, 0) } else { e.perpendicular });
                            for points in cases {
                                assert_eq!(outline_open(points, make(false)), outline_open(points, make(true)), "{arch} {width} {cap:?} {join:?} {four} {points:?}");
                                assert_eq!(outline_closed(points, make(false)), outline_closed(points, make(true)), "{arch} {width} {cap:?} {join:?} {four} {points:?}");
                            }
                        }
                    }
                }
            }
            // The transformed pen and dot path use the same side selectors.
            let m = [1.5, 0.25, -0.5, 2.0];
            let pen = super::gdipenxf::pen(m);
            let make = |eager| {
                let mut o = Outliner::new(0, Cap::Round, Join::Round, &pen);
                o.stretched = Some(m);
                o.eager_segment_data = eager;
                o
            };
            for points in cases {
                assert_eq!(outline_open(points, make(false)), outline_open(points, make(true)));
                assert_eq!(outline_closed(points, make(false)), outline_closed(points, make(true)));
            }
        });
    }
}

#[test]
fn widen_flat_miter_boundary() {
    // Windows i686 (#656), GetPath with 16 logical units per pixel after
    // WidenPath. Each pair of adjacent FLOAT limits changes just one vertex.
    for (width, start, end, below, at, index, tip) in [
        (32, (-960, 0), (0, 640), 0x3fb5_04f3, 0x3fb5_04f4, 8, (16, -16)),
        (80, (-960, 0), (0, -640), 0x3f90_d0c2, 0x3f90_d0c3, 3, (40, 40)),
        (80, (-960, 0), (0, 640), 0x3fb8_9aad, 0x3fb8_9aae, 8, (40, -40)),
        (32, (-960, 0), (-768, 160), 0x4120_cc4a, 0x4120_cc4b, 8, (154, -16)),
        (80, (960, 0), (0, 640), 0x3fd9_3924, 0x3fd9_3925, 3, (-40, -40)),
        (32, (960, 0), (768, -160), 0x4110_e2db, 0x4110_e2dc, 8, (-154, 16)),
        (80, (0, -960), (-640, 0), 0x3fd9_3924, 0x3fd9_3925, 8, (40, 40)),
        (32, (0, -960), (160, -768), 0x4110_e2db, 0x4110_e2dc, 3, (-16, 154)),
        (80, (0, 960), (-640, 0), 0x3fb8_9aad, 0x3fb8_9aae, 3, (40, -40)),
        (32, (0, 960), (160, 768), 0x4110_e2db, 0x4110_e2dc, 8, (-16, -154)),
    ] {
        let points = [start, (0, 0), end];
        let outline = |join, bits| widen_path_open(&points, width, Cap::Flat, join, f32::from_bits(bits)).unwrap();
        let mut bevel = outline(Join::Bevel, below);
        assert_eq!(outline(Join::Miter, below), bevel);
        let contour = bevel.first_mut().unwrap();
        assert_eq!(contour.len(), 9);
        contour.insert(index, tip);
        assert_eq!(outline(Join::Miter, at), bevel);
    }
}

#[test]
fn widen_axis_join_vertices() {
    // GetPath at 16 logical units per pixel, i686 (#656).
    for (width, start, end, expected) in [
        // Identical sides: no center excursion on the inner rail.
        (16, (-128, 0), (144, -160), vec![(-128, -8), (-128, 8), (0, 8), (144, -152), (144, -168), (0, -8)]),
        // Different sides: the tip may coincide with the preceding vertex.
        (16, (0, -128), (48, 48), vec![(8, -128), (-8, -128), (-8, 0), (-8, 0), (0, 8), (48, 56), (48, 40), (0, -8), (0, 0), (8, 0)]),
        // Side tie, negative half-unit tip, and parameter rounding.
        (16, (-128, 0), (112, -128), vec![(-128, -8), (-128, 8), (0, 8), (1, 8), (8, 0), (120, -128), (104, -128), (-8, 0), (0, 0), (0, -8)]),
        (16, (128, 0), (-16, 256), vec![(128, 8), (128, -8), (0, -8), (-8, -8), (-8, 0), (-24, 256), (-8, 256), (8, 0), (0, 0), (0, 8)]),
        (32, (0, -416), (256, -112), vec![(16, -416), (-16, -416), (-16, 0), (-16, 26), (8, 16), (264, -96), (248, -128), (-8, -16), (0, 0), (16, 0)]),
    ] {
        let points = [start, (0, 0), end];
        let outline = |join| widen_path_open(&points, width, Cap::Flat, join, 100.0).unwrap();
        assert_eq!(outline(Join::Miter).as_slice(), std::slice::from_ref(&expected));
        let mut bevel = expected;
        if bevel.len() == 10 {
            bevel.remove(3);
        }
        assert_eq!(outline(Join::Bevel), [bevel]);
    }
}

/// the widening with the pen vertices given directly (a transform's scaled Hobby pen):
/// the vertex list must be even, centered and point-symmetric
pub fn widen_open_pen(points: &[(i64, i64)], width: i64, cap: Cap, join: Join, pen: &[(i32, i32)]) -> Option<Vec<Vec<(i64, i64)>>> {
    Some(outline_open(points, Outliner::new(i128::from(width), cap, join, pen)))
}

/// a line under the pen a transform m stretches (gdipenxf::pen), round at its ends
pub(super) fn widen_stretched(line: [(i64, i64); 2], m: Linear) -> Vec<Vec<(i64, i64)>> {
    let pen = super::gdipenxf::pen(m);
    // (round caps and joins take their sides from the pen's vertices, never its width)
    let mut outliner = Outliner::new(0, Cap::Round, Join::Round, &pen);
    outliner.stretched = Some(m);
    outline_open(&line, outliner)
}

fn outline_open(points: &[(i64, i64)], mut outliner: Outliner) -> Vec<Vec<(i64, i64)>> {
    outliner.open(&distinct(points));
    outliner.figures()
}

/// A closed Ellipse whose four cubics each split once. The corners of
/// the flattened octagon retain the original endpoint tangents (#656).
pub(super) fn widen_ellipse(
    quarters: [[(i64, i64); 2]; 4], clockwise: bool, stroke: &super::gdiline::Pen,
) -> Option<Vec<Vec<(i64, i64)>>> {
    use super::gdiline::Pen;
    let (width, perpendicular) = match stroke {
        Pen::Plain { width: w @ (1 | 3), style: 0, .. }
        | Pen::Ext { width: w @ (3 | 5), style: 0x10000, .. }
        | Pen::Ext { width: w @ 4, style: 0x10100, .. } => (*w, false),
        Pen::Ext { width: w @ (3 | 5), style: 0x10200 | 0x11000 | 0x12000, .. } => (*w, true),
        Pen::Plain { .. } | Pen::Ext { .. } | Pen::Null => return None,
    };
    let pen = hobby_pen(mul(i128::from(width), 16))?;
    let step = if clockwise { pen.len().checked_sub(1)? } else { 1 };
    let sign = if clockwise { 1 } else { -1 };
    let normals = [(1, 0), (0, sign), (-1, 0), (0, neg(sign)), (1, 0)];
    let extreme = |(x, y): Pt| {
        let (left, right) = draw_vertices(pen, neg(mul(sign, y)), mul(sign, x));
        if clockwise { left } else { right }
    };
    let mut outer = Vec::new();
    let mut inner = Vec::new();
    let opposite = |(x, y): Pt| (neg(x), neg(y));
    let offset = |(x, y): (i64, i64), (u, v): Pt| {
        (add(i128::from(x), u), add(i128::from(y), v))
    };
    for (i, ([mid, end], pair)) in quarters.into_iter().zip(normals.windows(2)).enumerate() {
        let &[a, b] = pair else { return None };
        let (start, finish) = (extreme(a), extreme(b));
        let (first, last) = (vertex(pen, start), vertex(pen, finish));
        let fan = |q| offset(mid, if mid.0 % 16 == 0 && mid.1 % 16 == 0 { inward(q) } else { q });
        let across = [offset(mid, opposite(first)), offset(mid, (0, 0)), offset(mid, opposite(last))];
        inner.extend(across);
        outer.push(offset(mid, first));
        // Clockwise arcs can include the initial pen vertex twice.
        if clockwise && (i == 2 || (width == 1 && i == 0)) {
            outer.push(fan(first));
        }
        let mut index = ring_step(start, step, pen.len());
        while index != finish {
            outer.push(fan(vertex(pen, index)));
            index = ring_step(index, step, pen.len());
        }
        outer.push(offset(mid, last));
        if perpendicular {
            if !clockwise && i == 3 {
                inner.push(fan(opposite(last)));
            }
            let back = pen.len().checked_sub(step)?;
            let mut index = ring_step(finish, back, pen.len());
            while index != start {
                inner.push(fan(opposite(vertex(pen, index))));
                index = ring_step(index, back, pen.len());
            }
            inner.extend(across);
        }
        // At a cubic boundary the two tangents coincide.
        let radius = mul(8, i128::from(width));
        let q = if perpendicular { (mul(radius, b.0), mul(radius, b.1)) } else { last };
        outer.push(offset(end, q));
        inner.push(offset(end, opposite(q)));
    }
    let [right, mut left] = if clockwise { [inner, outer] } else { [outer, inner] };
    left.reverse();
    [right, left].into_iter().map(|rail| {
        rail.into_iter().map(|(x, y)| Some((i64::try_from(x).ok()?, i64::try_from(y).ok()?))).collect()
    }).collect()
}

/// WidenPath on a single integer rectangle (#656). Keep the direction
/// of traversal: it selects the outside rail and the miter rounding.
pub(super) fn joined_rectangle(
    points: [(i64, i64); 4], stroke: &super::gdiline::Pen, limit: f32,
) -> Option<Vec<Vec<(i64, i64)>>> {
    use super::gdiline::Pen;
    let (width, join) = match stroke {
        Pen::Plain { style: 0, width: w @ (1 | 3), .. } => (*w, Join::Round),
        Pen::Ext { style: 0x10000, width: 3, .. } => (3, Join::Round),
        Pen::Ext { style: 0x10100, width: 4, .. } => (4, Join::Round),
        Pen::Ext { style: 0x11000, width: 5, .. } => (5, Join::Bevel),
        Pen::Ext { style: 0x12000, width: 5, .. } if limit.is_finite() && limit >= 1.0 => (5, Join::Miter),
        Pen::Plain { .. } | Pen::Ext { .. } | Pen::Null => return None,
    };
    if points.iter().any(|&(x, y)| x.rem_euclid(16) != 0 || y.rem_euclid(16) != 0) {
        return None;
    }
    let [a, b, c, d] = points.map(|(x, y)| (i128::from(x), i128::from(y)));
    if a.0 == c.0 || a.1 == c.1
        || !((b == (a.0, c.1) && d == (c.0, a.1)) || (b == (c.0, a.1) && d == (a.0, c.1)))
    {
        return None;
    }
    let fixed = mul(16, i128::from(width));
    // Closed figures have no cap. Round and square caps give identical
    // side points; flat caps follow the separate flat_round_rectangle rule.
    let mut out = Outliner::new(fixed, Cap::Round, join, hobby_pen(fixed)?);
    for right in [true, false] {
        for (prev, p, next) in [(a, b, c), (b, c, d), (c, d, a), (d, a, b)] {
            let before = out.seg(prev, p);
            let after = out.seg(p, next);
            let sa = out.join_side(&before, right);
            let sb = out.join_side(&after, right);
            let negative_turn = turn_sign(before.dx, before.dy, after.dx, after.dy) < 0;
            out.push(p, sa);
            if right != negative_turn {
                out.points.push(p);
            } else {
                match join {
                    Join::Round if right => out.walk(p, before.right, after.right, false, false),
                    Join::Round => {
                        // A vertical entry repeats the left support if
                        // its coordinates have opposite signs or one is zero.
                        let v = vertex(out.pen, before.left);
                        let repeat = before.dx == 0 && mul(v.0, v.1) <= 0;
                        out.walk_rev(p, before.left, after.left, repeat, false);
                    }
                    Join::Bevel => {}
                    Join::Miter => {
                        let radius = 2.5 * limit;
                        let bound = PathLimit { radius_squared: radius * radius, negative_turn };
                        let tip = (add(sa.0, sb.0), add(sa.1, sb.1));
                        if bound.accepts(tip) {
                            out.push(p, tip);
                        }
                    }
                }
            }
            out.push(p, sb);
        }
        if !right {
            out.points.reverse();
        }
        out.flush();
    }
    Some(out.figures())
}

// WidenPath, width 3 with flat caps and round joins (#656). The two
// contours do not use the same arc at every corner, even on a square.
pub(super) fn flat_round_rectangle(points: &[(i64, i64)]) -> Option<Vec<Vec<(i64, i64)>>> {
    let &[a, b, c, d] = points else { return None };
    if points.iter().any(|&(x, y)| x.rem_euclid(16) != 0 || y.rem_euclid(16) != 0) {
        return None;
    }
    let normal = |(x, y): (i64, i64), (u, v): (i64, i64)| {
        match (y.saturating_sub(v).signum(), u.saturating_sub(x).signum()) {
            n @ (0, -1 | 1) | n @ (-1 | 1, 0) => Some(n),
            _ => None,
        }
    };
    let mut contours = Vec::new();
    for side in [1_i64, -1] {
        let mut rail = Vec::new();
        for (prev, p, next) in [(a, b, c), (b, c, d), (c, d, a), (d, a, b)] {
            let (ax, ay) = normal(prev, p)?;
            let (bx, by) = normal(p, next)?;
            let turn = ax.wrapping_mul(by).wrapping_sub(ay.wrapping_mul(bx));
            if turn == 0 {
                return None;
            }
            let offset = |u: i64, v: i64| {
                let along = |a, b| side.wrapping_mul(u.wrapping_mul(a).wrapping_add(v.wrapping_mul(b)));
                (p.0.saturating_add(along(ax, bx)), p.1.saturating_add(along(ay, by)))
            };
            let quadrant = (ax.wrapping_add(bx), ay.wrapping_add(by));
            let extra = side < 0 && quadrant == (1, 1);
            if side != turn {
                rail.push(offset(24, 0));
                if extra {
                    rail.push(offset(23, -7));
                }
                rail.extend([offset(23, 7), offset(7, 23), offset(0, 24)]);
            } else {
                let across = [offset(24, 0), p, offset(0, 24)];
                rail.extend(across);
                if quadrant != (-1, -1) {
                    if extra {
                        rail.push(offset(-7, 23));
                    }
                    rail.extend([offset(7, 23), offset(23, 7)]);
                }
                rail.extend(across);
            }
        }
        if side < 0 {
            rail.reverse();
        }
        contours.push(rail);
    }
    Some(contours)
}

#[test]
fn widen_flat_round_rectangle() {
    // Rectangle(0, 0, 2, 2), GetPath with 16 logical units per pixel.
    let outline = |p: &[_]| widen_closed_fixed(p, 48, Cap::Flat, Join::Round).unwrap();
    assert_eq!(outline(&[(16, 0), (0, 0), (0, 16), (16, 16)]), [
        vec![
            (0, -24), (-7, -23), (-23, -7), (-24, 0), (-24, 16), (-23, 23),
            (-7, 39), (0, 40), (16, 40), (23, 39), (39, 23), (40, 16),
            (40, 0), (39, -7), (23, -23), (16, -24),
        ],
        vec![
            (16, 24), (16, 0), (-8, 0), (-7, 7), (9, 23), (16, 24),
            (16, 0), (-8, 0), (-8, 16), (16, 16), (16, -8), (9, -7),
            (-7, 9), (-7, 23), (-8, 16), (16, 16), (16, -8), (0, -8),
            (0, 16), (24, 16), (23, 9), (7, -7), (0, -8), (0, 16),
            (24, 16), (24, 0), (0, 0), (0, 24), (24, 0), (0, 0),
            (0, 24),
        ],
    ]);
    assert_eq!(outline(&[(16, 16), (0, 16), (0, 0), (16, 0)]), [
        vec![
            (0, -8), (0, 16), (24, 16), (23, 9), (7, -7), (0, -8),
            (0, 16), (24, 16), (24, 0), (0, 0), (0, 24), (7, 23),
            (23, 7), (24, 0), (0, 0), (0, 24), (16, 24), (16, 0),
            (-8, 0), (-7, 7), (9, 23), (16, 24), (16, 0), (-8, 0),
            (-8, 16), (16, 16), (16, -8), (-8, 16), (16, 16), (16, -8),
        ],
        vec![
            (16, 40), (23, 39), (39, 23), (40, 16), (40, 0), (39, -7),
            (23, -23), (16, -24), (0, -24), (-7, -23), (-23, -7), (-23, 7),
            (-24, 0), (-24, 16), (-23, 23), (-7, 39), (0, 40),
        ],
    ]);
    assert!(flat_round_rectangle(&[(0, 0), (16, 0), (32, 16), (16, 16)]).is_none());
    assert!(flat_round_rectangle(&[(0, 0), (16, 0), (16, 0), (0, 0)]).is_none());
}

/// the contours of a closed figure under a wide pen: the right side walked forward as one
/// closed loop and the left side as another, a join at every vertex and no caps
pub fn widen_closed_fixed(points: &[(i64, i64)], width: i64, cap: Cap, join: Join) -> Option<Vec<Vec<(i64, i64)>>> {
    if super::arch() == 32 && width == 48 && cap == Cap::Flat && join == Join::Round
        && let Some(contours) = flat_round_rectangle(points)
    {
        return Some(contours);
    }
    let width = i128::from(width);
    Some(outline_closed(points, Outliner::new(width, cap, join, hobby_pen(width)?)))
}

/// a rectangle's four transformed corners under the pen its transform m stretches
/// (gdipenxf::pen), mitered (MEASURED: xform draw-31, draw-52, penrect stretchrect-*); None where the
/// transform or the rectangle leaves fewer than three corners apart
pub(super) fn widen_stretched_corners(corners: [(i64, i64); 4], m: Linear) -> Option<Vec<Vec<(i64, i64)>>> {
    let pen = super::gdipenxf::pen(m);
    let mut outliner = Outliner::new(0, Cap::Round, Join::Miter, &pen);
    outliner.stretched = Some(m);
    let figures = outline_closed(&corners, outliner);
    (!figures.is_empty()).then_some(figures)
}

fn outline_closed(points: &[(i64, i64)], mut outliner: Outliner) -> Vec<Vec<(i64, i64)>> {
    let path = distinct(points);
    if path.len() < 3 {
        return Vec::new();
    }
    let n = path.len();
    outliner.closed = true;
    // the ring closes: segment i runs pi -> p(i+1 mod n)
    let segs: Vec<Seg> = (0..n).filter_map(|i| Some(outliner.seg(*path.get(i)?, *path.get(ring_step(i, 1, n))?))).collect();
    for right in [true, false] {
        outliner.points.clear();
        // walk the segments forward, emitting the join at each segment's end vertex
        for i in 0..n {
            let end = ring_step(i, 1, n);
            let (Some(before), Some(after), Some(&p)) = (segs.get(i), segs.get(end), path.get(end)) else { continue };
            let turn = turn_sign(before.dx, before.dy, after.dx, after.dy);
            let outer = if right { turn < 0 } else { turn > 0 };
            outliner.join_at(p, before, after, right, outer);
        }
        if !right {
            // the inner loop winds the other way: the same joins in reverse sequence
            outliner.points.reverse();
        }
        outliner.flush();
    }
    outliner.figures()
}

// === win32k two-pipe widener (RE-verified architecture — kzwork/re/RE-WIDENER.md) ===
// The real widener keeps LEFT and RIGHT emission pipes per figure: leading/trailing edge
// endpoints split across both pipes, fan vertices walk the half-ring table with parity
// flipping at the wrap, centres zigzag into one pipe, and the right pipe drains reversed.

/// win32k's static half-ring tables (extracted from .rdata — entries in scan order)
const HALF1: &[(i32, i32)] = &[(0, 8), (8, 0), (0, -8), (-8, 0)];
const HALF2: &[(i32, i32)] = &[(8, 16), (16, 0), (8, -16), (-8, -16), (-16, 0)];
const HALF3: &[(i32, i32)] = &[(24, 8), (24, -8), (8, -24), (-8, -24), (-24, -8), (-24, 8)];
const HALF4: &[(i32, i32)] = &[(32, 8), (32, -8), (24, -24), (8, -32), (-8, -32), (-24, -24), (-32, -8), (-32, 8)];
const HALF5: &[(i32, i32)] = &[(40, 8), (40, -8), (32, -24), (24, -32), (8, -40), (-8, -40), (-24, -32), (-32, -24), (-40, -8), (-40, 8)];
const HALF6: &[(i32, i32)] = &[(48, 8), (48, -8), (40, -24), (24, -40), (8, -48), (-8, -48), (-24, -40), (-40, -24), (-48, -8), (-48, 8)];
const HALVES: [&[(i32, i32)]; 6] = [HALF1, HALF2, HALF3, HALF4, HALF5, HALF6];

fn half_ring(width: i128) -> Option<&'static [(i32, i32)]> {
    if width >= HOBBY_LIMIT {
        return None;
    }
    let n = floor_div(add(width, 8), 16).clamp(1, 6);
    HALVES.get(usize::try_from(n.wrapping_sub(1)).unwrap_or(0)).copied()
}

fn hval(half: &[(i32, i32)], idx: usize, par: bool) -> (i128, i128) {
    let (x, y) = vertex(half, ring_step(idx, 0, half.len()));
    if par { (neg(x), neg(y)) } else { (x, y) }
}

/// the ring walk order: forward through the half array, parity flipping at the wrap
fn walk_order(half: &[(i32, i32)]) -> Vec<(usize, bool)> {
    let n = half.len();
    let mut out = Vec::new();
    let (mut idx, mut par) = (0usize, false);
    for _ in 0..n.saturating_mul(2) {
        out.push((idx, par));
        idx = idx.wrapping_add(1);
        let wrapped = idx >= n;
        if wrapped {
            idx = 0;
        }
        par ^= wrapped;
    }
    out
}

/// the support position: the scan-order position maximizing the dot with the left
/// perpendicular, ties taken by the LAST maximum (MEASURED against widen-4-11)
fn support_pos(half: &[(i32, i32)], dx: i128, dy: i128) -> (usize, bool) {
    let px = neg(dy);
    let py = dx;
    let mut best: Option<i128> = None;
    let mut cand = (0usize, false);
    for (idx, par) in walk_order(half) {
        let (x, y) = hval(half, idx, par);
        let d = add(mul(x, px), mul(y, py));
        if best.is_none() || d >= best.unwrap_or(0) {
            best = Some(d);
            cand = (idx, par);
        }
    }
    cand
}

/// a widener record: support position, the edge vector, and the boundary crosses
#[derive(Clone, Copy)]
struct PipeRec {
    idx: usize,
    par: bool,
    vec: Pt,
    c18: i128,
    c20: i128,
}

fn pipe_rec(half: &[(i32, i32)], dx: i128, dy: i128) -> PipeRec {
    let (idx, par) = support_pos(half, dx, dy);
    let vec = hval(half, idx, par);
    // the boundary crosses: perpendicular crosses of the ring edges before/after the
    // support vertex — MEASURED fit for widen-4-11's fan endpoint inclusion
    let n = half.len();
    let (x0, y0) = hval(half, idx.wrapping_add(n).wrapping_sub(1), false);
    let (x1, y1) = hval(half, idx, false);
    let (x2, y2) = hval(half, idx.wrapping_add(1), false);
    let px = neg(dy);
    let py = dx;
    let cross = |ex: i128, ey: i128| sub(mul(ey, px), mul(ex, py)).saturating_abs();
    let cp = cross(sub(x1, x0), sub(y1, y0));
    let cn = cross(sub(x2, x1), sub(y2, y1));
    PipeRec { idx, par, vec, c18: cp, c20: cn }
}

/// pull 1/16 inward, applied to fan vertices at integer centres
fn pull1(x: i128, y: i128) -> (i128, i128) {
    let px = if x > 0 { sub(x, 1) } else if x < 0 { add(x, 1) } else { x };
    let py = if y > 0 { sub(y, 1) } else if y < 0 { add(y, 1) } else { y };
    (px, py)
}

/// forward fan emission into the left pipe (0x14d4e4: negate by parity, then pull)
fn emit_fwd(half: &[(i32, i32)], pipe: &mut Vec<Pt>, center: Pt, idx: usize, par: bool) {
    let (x, y) = hval(half, idx, false);
    let integer = center.0 % 16 == 0 && center.1 % 16 == 0;
    let (x, y) = if integer {
        let (nx, ny) = if par { (neg(x), neg(y)) } else { (x, y) };
        pull1(nx, ny)
    } else if par {
        (neg(x), neg(y))
    } else {
        (x, y)
    };
    pipe.push((add(center.0, x), add(center.1, y)));
}

/// backward fan emission into the right pipe with inverted parity
fn emit_bk(half: &[(i32, i32)], pipe: &mut Vec<Pt>, center: Pt, idx: usize, par: bool) {
    emit_fwd(half, pipe, center, idx, !par);
}

/// the fan walker: steps the ring from the in-record's position to the out-record's,
/// emitting interior positions; endpoint inclusion gated on the boundary crosses
fn fan_walk(half: &[(i32, i32)], left: &mut Vec<Pt>, right: &mut Vec<Pt>, center: Pt, inrec: &PipeRec, outrec: &PipeRec, fwd: bool) -> usize {
    if (inrec.idx, inrec.par) == (outrec.idx, outrec.par) {
        return 0;
    }
    let n = half.len();
    let mut count = 0usize;
    if fwd {
        if inrec.c18 <= inrec.c20 {
            emit_fwd(half, left, center, inrec.idx, inrec.par);
        }
    } else if inrec.c18 > inrec.c20 {
        emit_bk(half, right, center, inrec.idx, inrec.par);
    }
    let (mut idx, mut par) = (inrec.idx, inrec.par);
    for _ in 0..64 {
        idx = if fwd { idx.wrapping_add(1) } else { idx.wrapping_sub(1) };
        let wrapped = idx >= n;
        if wrapped {
            idx = if fwd { 0 } else { n.wrapping_sub(1) };
        }
        par ^= wrapped;
        if idx == outrec.idx && par == outrec.par {
            if fwd {
                if outrec.c18 > outrec.c20 {
                    emit_fwd(half, left, center, idx, par);
                }
            } else if outrec.c18 <= outrec.c20 {
                emit_bk(half, right, center, idx, par);
            }
            return count;
        }
        if fwd {
            emit_fwd(half, left, center, idx, par);
        } else {
            emit_bk(half, right, center, idx, par);
        }
        count = count.wrapping_add(1);
    }
    count
}

/// vAddRoundJoin's emission sequence (RE-verified on widen-4-11: 32/32 exact)
fn join_pipes(half: &[(i32, i32)], left: &mut Vec<Pt>, right: &mut Vec<Pt>, center: Pt, inrec: &PipeRec, outrec: &PipeRec, r14: bool) {
    let iv = inrec.vec;
    let ov = outrec.vec;
    left.push((add(center.0, iv.0), add(center.1, iv.1)));
    right.push((sub(center.0, iv.0), sub(center.1, iv.1)));
    if iv == ov {
        return;
    }
    if r14 {
        let cnt = fan_walk(half, left, right, center, inrec, outrec, true);
        right.push(center);
        right.push((sub(center.0, ov.0), sub(center.1, ov.1)));
        if cnt != 0 {
            fan_walk(half, left, right, center, outrec, inrec, false);
        }
        right.push((sub(center.0, iv.0), sub(center.1, iv.1)));
        right.push(center);
        left.push((add(center.0, ov.0), add(center.1, ov.1)));
        right.push((sub(center.0, ov.0), sub(center.1, ov.1)));
    } else {
        let cnt = fan_walk(half, left, right, center, inrec, outrec, false);
        left.push(center);
        left.push((add(center.0, ov.0), add(center.1, ov.1)));
        if cnt != 0 {
            fan_walk(half, left, right, center, outrec, inrec, true);
        }
        left.push((add(center.0, iv.0), add(center.1, iv.1)));
        left.push(center);
        left.push((add(center.0, ov.0), add(center.1, ov.1)));
        right.push((sub(center.0, ov.0), sub(center.1, ov.1)));
    }
}

/// the turn direction as win32k computes it: sign of the cross of consecutive directions
fn pipe_turn(ax: i128, ay: i128, bx: i128, by: i128) -> i128 {
    sub(mul(ax, by), mul(ay, bx)).signum()
}


/// the two-pipe closed widener: joins at every vertex, pipes stitched into two loops.
/// EXPERIMENT: the two-pipe architecture applied to closed figures. Call this
/// helper directly in research; it is not a verified rule of the checked model.
pub fn widen_closed_pipes(points: &[(i64, i64)], width: i64) -> Option<Vec<Vec<(i64, i64)>>> {
    let width128 = i128::from(width);
    let half = half_ring(width128)?;
    let path = distinct(points);
    if path.len() < 3 {
        return Some(Vec::new());
    }
    let n = path.len();
    let mut dirs = Vec::new();
    for i in 0..n {
        let a = path.get(i).copied().unwrap_or((0, 0));
        let b = path.get(ring_step(i, 1, n)).copied().unwrap_or((0, 0));
        dirs.push((sub(b.0, a.0), sub(b.1, a.1)));
    }
    let recs: Vec<PipeRec> = dirs.iter().map(|&(dx, dy)| pipe_rec(half, dx, dy)).collect();
    let mut left: Vec<Pt> = Vec::new();
    let mut right: Vec<Pt> = Vec::new();
    for i in 0..n {
        let end = ring_step(i, 1, n);
        let center = path.get(end).copied().unwrap_or((0, 0));
        let before = recs.get(i).copied()?;
        let after = recs.get(end).copied()?;
        let (dxa, dya) = dirs.get(i).copied().unwrap_or((0, 0));
        let (dxb, dyb) = dirs.get(end).copied().unwrap_or((0, 0));
        let turn = pipe_turn(dxa, dya, dxb, dyb);
        join_pipes(half, &mut left, &mut right, center, &before, &after, turn <= 0);
    }
    let mut figures = Vec::new();
    let pipes = [left, right];
    for pipe in pipes {
        let mut converted = Vec::new();
        let mut last: Option<Pt> = None;
        for p in pipe {
            if Some(p) != last {
                converted.push((i64::try_from(p.0).unwrap_or(i64::MAX), i64::try_from(p.1).unwrap_or(i64::MAX)));
                last = Some(p);
            }
        }
        if converted.len() >= 3 {
            figures.push(converted);
        }
    }
    Some(figures)
}
