//! The pen of width 1 through a transform that stretches it past a cosmetic line and is not a
//! uniform diagonal scale (GDI.MAP.DRAWADV): the ellipse a circle of diameter one logical unit
//! becomes, as a polygon in 28.4 that gdiwide widens a line or a rectangle's outline with.
//! MEASURED: golden xform draw-*, fraclineadv-*,
//! fracmirror-*, penline stretch-*, penrect stretchrect-*.

/// a transform's linear part: x' = x m[0] + y m[2], y' = x m[1] + y m[3]
pub type Linear = [f32; 4];
/// a pen's vertices in 28.4 once around in the Hobby pens' order, each opposite the one half the
/// ring further; the first is the opposite of the transform's second radius, or the vertex after it
pub type Ring = Vec<(i32, i32)>;

/// a quarter ellipse's Bézier control points leave its ends by this much of the other radius,
/// 4/3 (√2 - 1): over a diameter, half of it, as a fraction (to 11 digits, where a diameter below
/// has 9)
const QUARTER: (i64, i64) = (27_614_237_492, 100_000_000_000);

/// whether a transform scales both axes alike, and only scales
pub fn uniform([a, b, c, d]: Linear) -> bool {
    let same = |x: f32, y: f32| x.partial_cmp(&y) == Some(std::cmp::Ordering::Equal);
    same(b, 0.0) && same(c, 0.0) && same(a.abs(), d.abs())
}

/// half a pixel in 28.4
const HALF: i32 = 8;

/// a transformed unit vector in 28.4, halves away from zero (a transform past 2^20 pixels a unit
/// draws off any surface)
fn unit(x: f32, y: f32) -> (i32, i32) {
    let fix = |v: f32| super::gdiarc::trunc((v * 16.0).round().clamp(-16_777_216.0, 16_777_216.0));
    (fix(x), fix(y))
}

fn cross(a: (i32, i32), b: (i32, i32)) -> i64 {
    i64::from(a.0).saturating_mul(i64::from(b.1)).saturating_sub(i64::from(a.1).saturating_mul(i64::from(b.0)))
}

fn neg(p: (i32, i32)) -> (i32, i32) {
    (p.0.saturating_neg(), p.1.saturating_neg())
}

/// the pen a transform's linear part makes of a circle one logical unit across. MEASURED: the
/// two conjugate radii in 28.4, walked from the first one's opposite, two quarters between them,
/// their control points rounded up after the first radius and down before the second, flattened
/// as any curve; a pen not over half a pixel thick across its longer radius is that radius and half a pixel along the
/// axis further from it
pub fn pen(m: Linear) -> Ring {
    let (a, mut b) = (neg(unit(m[0], m[1])), neg(unit(m[2], m[3])));
    if cross(a, b) < 0 {
        b = neg(b);
    }
    let length2 = |v: (i32, i32)| i64::from(v.0).saturating_mul(i64::from(v.0)).saturating_add(i64::from(v.1).saturating_mul(i64::from(v.1)));
    let long = if length2(a) >= length2(b) { a } else { b };
    let area = i128::from(cross(a, b));
    // (area / |long| is the pen's thickness across it: at most half a pixel)
    let ring = if area.saturating_mul(area) <= i128::from(length2(long)).saturating_mul(64) {
        let axis = if shallow(long) { (0, HALF) } else { (HALF, 0) };
        // (fracclip-14: walked the way the quarters are, to the longer radius)
        [vec![if cross(axis, long) < 0 { neg(axis) } else { axis }], vec![(half(long.0), half(long.1))]]
    } else {
        quarters(a, b)
    };
    let [first, second] = ring;
    let opposite = |quarter: &Ring| -> Ring { quarter.iter().copied().map(neg).collect() };
    // (backward from the second radius's opposite)
    let around = [opposite(&second), first.clone(), second, opposite(&first)].concat();
    let mut corners = hull(around.clone());
    corners.reverse();
    let start = around.first().into_iter().chain(around.iter().skip(1).rev()).find_map(|v| corners.iter().position(|c| c == v));
    corners.rotate_left(start.unwrap_or(0));
    corners
}

/// whether a direction is within 45 degrees of the x axis, 45 itself not and 135 so (MEASURED:
/// penrect stretchrect-71, penline stretch-222)
fn shallow((x, y): (i32, i32)) -> bool {
    match x.saturating_abs().cmp(&y.saturating_abs()) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Equal => x.signum() != y.signum(),
        std::cmp::Ordering::Less => false,
    }
}

/// half of it, halves away from zero
fn half(v: i32) -> i32 {
    v.saturating_add(v.signum()) / 2
}

/// half the ellipse of conjugate diameters a and b, from a's end to just before b's and from
/// there to just before a's opposite
fn quarters(a: (i32, i32), b: (i32, i32)) -> [Ring; 2] {
    // a diameter's control offset down to a whole 1/16 of a pixel, doubled as the diameters are
    let down = |v: i32| {
        let whole = i64::from(v).saturating_mul(QUARTER.0).div_euclid(QUARTER.1);
        i32::try_from(whole).unwrap_or(0).saturating_mul(2)
    };
    let up = |v: i32| down(v.saturating_neg()).saturating_neg();
    let (u, v) = ((down(a.0), down(a.1)), (up(b.0), up(b.1)));
    let plus = |p: (i32, i32), q: (i32, i32)| (p.0.saturating_add(q.0), p.1.saturating_add(q.1));
    let at = |p: (i32, i32)| (half(p.0), half(p.1));
    let first = [at(a), at(plus(a, v)), at(plus(b, u)), at(b)];
    let second = [at(b), at(plus(b, neg(u))), at(plus(neg(a), v)), at(neg(a))];
    [first, second].map(|quarter| {
        let mut ring = vec![quarter[0]];
        ring.extend(super::bezier::flatten_reporting_large(quarter, || {}));
        ring.pop();
        ring
    })
}

/// the convex hull, corners only, in the order the quarters are walked
fn hull(mut points: Ring) -> Ring {
    points.sort_unstable();
    points.dedup();
    let chain = |points: &mut dyn Iterator<Item = (i32, i32)>| {
        let mut out: Ring = Vec::new();
        for p in points {
            while let [.., q, r] = out.as_slice() {
                let (q, r) = (*q, *r);
                let (e, f) = ((r.0.saturating_sub(q.0), r.1.saturating_sub(q.1)), (p.0.saturating_sub(q.0), p.1.saturating_sub(q.1)));
                if cross(e, f) > 0 {
                    break;
                }
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut ring = chain(&mut points.iter().copied());
    ring.extend(chain(&mut points.iter().rev().copied()));
    ring
}

/// a 28.4 coordinate rounded to the nearest whole pixel, halves up
pub fn snap_pixel(v: i64) -> i64 {
    v.saturating_add(8).div_euclid(16).saturating_mul(16)
}
