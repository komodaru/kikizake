//! The HAL and T&L HAL devices of Direct3D 7 on Windows' runner: ddraw translates them to its
//! Direct3D 9 driver interface, which WARP (d3d10warp) serves on a machine without a GPU. Its
//! aliased lines, as the clean-room notes on ddraw 10.0.26100.7309 and d3d10warp describe them,
//! fitted to Windows' answers (spec/d3d7.txt D3D7.LINE.HW).
//!
//! WARP takes a pretransformed position as 24.8 fixed point of x + 1/2 (its pixel centres at
//! i + 1/2): exact for our sixteenths. Its per-pixel line test is single precision (Rust's f32
//! operations, rounded to nearest, no fused multiply-add).
use super::{Fail, Res};

/// a coordinate in 16ths of a pixel (D3D7's centres on whole numbers) in WARP's 256ths, its
/// centres at i + 1/2
fn fixed(v: i64) -> i128 {
    i128::from(v).wrapping_mul(16).wrapping_add(128)
}

/// a rational n / d (d > 0) rounded to the nearest f32, ties to even; None past f32's normal range
fn ratio_f32(n: i128, d: i128) -> Option<f32> {
    if d <= 0 {
        return None;
    }
    if n == 0 {
        return Some(0.0);
    }
    let (a, b) = (n.unsigned_abs(), d.unsigned_abs());
    // a / b = q · 2^e with q of 24 bits: shift the larger side so the quotient has 24 bits
    let mut e = i32::try_from(a.ilog2()).ok()?.wrapping_sub(i32::try_from(b.ilog2()).ok()?).wrapping_sub(23);
    let parts = |e: i32| -> Option<(u128, u128, u128)> {
        let (num, den) = if e >= 0 { (a, b.checked_shl(u32::try_from(e).ok()?)?) } else { (a.checked_shl(u32::try_from(e.wrapping_neg()).ok()?)?, b) };
        Some((num.checked_div(den)?, num.checked_rem(den)?, den))
    };
    let (mut q, mut r, mut den) = parts(e)?;
    if q < 1 << 23 {
        e = e.wrapping_sub(1);
        (q, r, den) = parts(e)?;
    }
    let r2 = r.checked_mul(2)?;
    if r2 > den || (r2 == den && q & 1 == 1) {
        q = q.wrapping_add(1);
    }
    if q == 1 << 24 {
        q >>= 1;
        e = e.wrapping_add(1);
    }
    let exp = u32::try_from(e.wrapping_add(150)).ok().filter(|x| (1..=254).contains(x))?;
    let man = u32::try_from(q & 0x7f_ffff).ok()?;
    Some(f32::from_bits(u32::from(n < 0) << 31 | exp << 23 | man))
}

/// the pixels WARP's aliased line from v[0] to v[1] (16ths of a pixel, D3D7's pixel centres on
/// whole numbers) lights in a target w × h; LASTPIXEL plays no part (neither ddraw nor WARP reads
/// it). The setup is single precision step by step: an endpoint inside its diamond moved to its
/// centre less a 256th along the major axis, the slope a divide of the deltas as they stand, the
/// deltas updated in place
pub fn line(v: [(i64, i64); 2], w: i64, h: i64) -> Res<Vec<bool>> {
    let bad = || Fail::Bad;
    let n = usize::try_from(w.checked_mul(h).ok_or_else(bad)?).ok().ok_or_else(bad)?;
    let mut cover = vec![false; n];
    // in 256ths of a pixel: X = 16 x + 128 (x + 1/2 in 16ths times 16)
    let p = |(x, y): (i64, i64)| (fixed(x), fixed(y));
    let (s0, s1) = (p(v[0]), p(v[1]));
    if s0 == s1 {
        return Ok(cover);
    }
    let xmajor = s1.0.wrapping_sub(s0.0).abs() >= s1.1.wrapping_sub(s0.1).abs();
    // the pixel centre an endpoint belongs to: ceil(X) − 1/2, in 256ths
    let centre = |a: i128| a.wrapping_add(255).div_euclid(256).wrapping_mul(256).wrapping_sub(128);
    let inside = |q: (i128, i128)| {
        let (cx, cy) = (centre(q.0), centre(q.1));
        let d = q.0.wrapping_sub(cx).abs().wrapping_add(q.1.wrapping_sub(cy).abs());
        d < 128 || (d == 128 && (q.1 > cy || (q.1 == cy && !xmajor && q.0 > cx)))
    };
    let (i0, i1) = (inside(s0), inside(s1));
    if i0 && i1 && (centre(s0.0), centre(s0.1)) == (centre(s1.0), centre(s1.1)) {
        return Ok(cover);
    }
    let f = |a: i128| ratio_f32(a, 256).ok_or_else(bad);
    let (x0, y0, x1, y1) = (f(s0.0)?, f(s0.1)?, f(s1.0)?, f(s1.1)?);
    let (mut dx, mut dy) = (x1 - x0, y1 - y0);
    let step = |d: f32| if d > 0.0 { f32::from_bits(0x3b80_0000) } else { -f32::from_bits(0x3b80_0000) };
    let (mut sx, mut sy) = (x0, y0);
    if i0 {
        let (cx, cy) = (f(centre(s0.0))?, f(centre(s0.1))?);
        let (mx, my) = if xmajor {
            let mx = (x0 - cx) + step(dx);
            (mx, (dy / dx) * mx)
        } else {
            let my = (y0 - cy) + step(dy);
            ((dx / dy) * my, my)
        };
        sx = x0 - mx;
        sy = y0 - my;
        dx += mx;
        dy += my;
    }
    if i1 {
        let (cx, cy) = (f(centre(s1.0))?, f(centre(s1.1))?);
        let (e, g) = if xmajor {
            let e = ((dx + sx) - cx) + step(dx);
            (e, (dy / dx) * e)
        } else {
            let g = ((dy + sy) - cy) + step(dy);
            ((dx / dy) * g, g)
        };
        dx -= e;
        dy -= g;
    }
    let idx = (dx != 0.0).then(|| -1.0 / dx);
    let idy = (dy != 0.0).then(|| -1.0 / dy);
    // the bounds: 1/2 strict, or the next float above for v always and for u on a y-major line
    let hi = f32::from_bits(0x3f00_0001);
    let uhi = if xmajor { 0.5 } else { hi };
    for j in 0..h {
        for i in 0..w {
            let (px, py) = (f32::from(i16::try_from(i).ok().ok_or_else(bad)?) + 0.5, f32::from(i16::try_from(j).ok().ok_or_else(bad)?) + 0.5);
            let (ax, ay) = (sx - px, sy - py);
            let mut lit = false;
            if let Some(idx) = idx {
                let tx = ax * idx;
                if (0.0..=1.0).contains(&tx) {
                    let v = tx * dy + ay;
                    lit |= -0.5 < v && v < hi;
                }
            }
            if let Some(idy) = idy {
                let ty = ay * idy;
                if (0.0..=1.0).contains(&ty) {
                    let u = ty * dx + ax;
                    lit |= -0.5 < u && u < uhi;
                }
            }
            if lit && let Some(c) = usize::try_from(j.wrapping_mul(w).wrapping_add(i)).ok().and_then(|k| cover.get_mut(k)) {
                *c = true;
            }
        }
    }
    Ok(cover)
}

/// convert a position in sixteenths to WARP subpixels with the half-pixel offset
pub fn fixed_point((x, y): (i64, i64)) -> (i128, i128) {
    (fixed(x), fixed(y))
}

/// WARP's plane of one colour channel over a triangle (D3D7.GOURAUD, the HAL): set up in single
/// precision from vertex 0 as ddraw hands the triangle on
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    ddx: f32,
    ddy: f32,
    c: f32,
}

impl Plane {
    /// the plane through the channel values a (bytes, read as a / 255) at v (16ths of a pixel,
    /// D3D7's pixel centres on whole numbers); None for a triangle of no area
    pub fn new(v: [(i64, i64); 3], a: [u8; 3]) -> Res<Option<Plane>> {
        let [Some(a0), Some(a1), Some(a2)] = a.map(|b| ratio_f32(i128::from(b), 255)) else { return Err(Fail::Bad) };
        Self::from_fixed(v.map(fixed_point), [a0, a1, a2])
    }

    pub fn from_fixed([p0, p1, p2]: [(i128, i128); 3], [a0, a1, a2]: [f32; 3]) -> Res<Option<Plane>> {
        let bad = || Fail::Bad;
        let sub = i128::wrapping_sub;
        let det = sub(sub(p1.0, p0.0).wrapping_mul(sub(p2.1, p0.1)), sub(p2.0, p0.0).wrapping_mul(sub(p1.1, p0.1)));
        if det == 0 {
            return Ok(None);
        }
        let px = |n: i128| ratio_f32(n, 256).ok_or_else(bad);
        let (x0, y0) = (px(p0.0)?, px(p0.1)?);
        let (e1x, e2x) = (px(sub(p1.0, p0.0))?, px(sub(p0.0, p2.0))?);
        let (e1y, e2y) = (px(sub(p0.1, p1.1))?, px(sub(p2.1, p0.1))?);
        // 1 / f32(f32(det) · 2^-16): the fixed determinant in pixels squared
        let inv = 1.0 / (ratio_f32(det, 1).ok_or_else(bad)? * f32::from_bits(0x3780_0000));
        let (d1, d2) = (a1 - a0, a2 - a0);
        let ddx = (d1 * e2y + d2 * e1y) * inv;
        let ddy = (d1 * e2x + d2 * e1x) * inv;
        Ok(Some(Plane { ddx, ddy, c: (a0 - ddx * x0) - ddy * y0 }))
    }

    /// the channel at the centre of pixel (x, y)
    pub fn at(self, x: i64, y: i64) -> Res<f32> {
        let bad = || Fail::Bad;
        let c = |i: i64| ratio_f32(i128::from(i).wrapping_mul(2).wrapping_add(1), 2).ok_or_else(bad);
        Ok((c(y)? * self.ddy + self.c) + c(x)? * self.ddx)
    }
}

/// a line's own attribute plane (SetupLineAttr1, clean-room notes D.4): MEASURED (d3d7dev
/// fillgouraud-7-hal-2, -tnl-2) along the major axis only, from the two ends' values a (bytes,
/// read as a / 255): g = (a1 − a0) · (1 / Δmajor), c = a0 − g · X0 (x-major; Y0 y-major), X0 the
/// start in WARP's coordinates
#[derive(Clone, Copy, Debug)]
pub struct LinePlane {
    g: f32,
    c: f32,
    xmajor: bool,
}

impl LinePlane {
    pub fn new(v: [(i64, i64); 2], a: [u8; 2]) -> Res<LinePlane> {
        let [Some(a0), Some(a1)] = a.map(|b| ratio_f32(i128::from(b), 255)) else { return Err(Fail::Bad) };
        LinePlane::from_fixed(v.map(|(x, y)| (fixed(x), fixed(y))), [a0, a1])
    }

    /// the plane from the ends in WARP's 256ths and their values as floats (a cut end's
    /// interpolated: cut_line)
    pub fn from_fixed(v: [(i128, i128); 2], a: [f32; 2]) -> Res<LinePlane> {
        let bad = || Fail::Bad;
        let px = |n: i128| ratio_f32(n, 256).ok_or_else(bad);
        let [(x0, y0), (x1, y1)] = v;
        let xmajor = x1.wrapping_sub(x0).abs() >= y1.wrapping_sub(y0).abs();
        let (s0, s1) = if xmajor { (px(x0)?, px(x1)?) } else { (px(y0)?, px(y1)?) };
        let d = s1 - s0;
        if d == 0.0 {
            return Err(bad());
        }
        let inv = 1.0 / d;
        let [a0, a1] = a;
        let g = (a1 - a0) * inv;
        Ok(LinePlane { g, c: a0 - g * s0, xmajor })
    }

    /// the value at the centre of pixel (x, y)
    pub fn at(self, x: i64, y: i64) -> Res<f32> {
        let bad = || Fail::Bad;
        let c = |i: i64| ratio_f32(i128::from(i).wrapping_mul(2).wrapping_add(1), 2).ok_or_else(bad);
        Ok(if self.xmajor { self.c + c(x)? * self.g } else { c(y)? * self.g + self.c })
    }
}

/// a line end in WARP's clipper: clip-space x, y, w, its distances inside the sides Left,
/// Right, Top, Bottom (negative outside) and its attributes
#[derive(Clone, Copy)]
struct CutEnd<const N: usize> {
    x: f32,
    y: f32,
    w: f32,
    d: [f32; 4],
    a: [f32; N],
}

/// a line as WARP's line setup takes it after its clipper: the ends in 256ths of a pixel (x +
/// 1/2) and their attributes
pub struct CutLine<const N: usize> {
    pub v: [(i128, i128); 2],
    pub a: [[f32; N]; 2],
}

/// WARP's ClipLine for a pretransformed line (rhw 1) on a w × h viewport at the origin, from the
/// clean-room notes F: no guard band, so an end outside x + 1/2 in 0..w or y + 1/2 in 0..h is
/// cut. Clip space x = (((sx + 1/2) − w/2) · cw) · f32(1/(w/2)), y with −f32(1/(h/2)), each an f32
/// operation; the distances w + x, w − x, w − y, w + y; per side an end outside replaced by in +
/// (out − in) · d_in / (d_in − d_out) for every value (position, the distances, the attributes),
/// the differences in f32 and the rest in double, rounded once; both ends then back on the
/// screen as RNE((((1/w) · x) · (w/2) + w/2) · 256). None when the line lies wholly outside a side;
/// the ends as they are when none is cut
pub fn cut_line<const N: usize>(v: [(i64, i64); 2], a: [[f32; N]; 2], w: i64, h: i64) -> Res<Option<CutLine<N>>> {
    let bad = || Fail::Bad;
    let f = |n: i128| ratio_f32(n, 1).ok_or_else(bad);
    let (hw, hh) = (ratio_f32(i128::from(w), 2).ok_or_else(bad)?, ratio_f32(i128::from(h), 2).ok_or_else(bad)?);
    let (ix, iy) = (ratio_f32(2, i128::from(w)).ok_or_else(bad)?, -ratio_f32(2, i128::from(h)).ok_or_else(bad)?);
    let half = f32::from_bits(0x3f00_0000);
    let sixteenth = f32::from_bits(0x3d80_0000);
    let [(x0, y0), (x1, y1)] = v;
    let [a0, a1] = a;
    let end = |x: i64, y: i64, a: [f32; N]| -> Res<CutEnd<N>> {
        let (sx, sy) = (f(i128::from(x))? * sixteenth + half, f(i128::from(y))? * sixteenth + half);
        let cw = 1.0f32;
        let (cx, cy) = (((sx - hw) * cw) * ix, ((sy - hh) * cw) * iy);
        Ok(CutEnd { x: cx, y: cy, w: cw, d: [cw + cx, cw - cx, cw - cy, cw + cy], a })
    };
    let mut p = [end(x0, y0, a0)?, end(x1, y1, a1)?];
    let mut cut = false;
    for side in 0..4usize {
        let [e0, e1] = p;
        let (Some(&d0), Some(&d1)) = (e0.d.get(side), e1.d.get(side)) else { return Err(bad()) };
        let (inside, outside, first_out) = match (d0 >= 0.0, d1 >= 0.0) {
            (true, true) => continue,
            (false, false) => return Ok(None),
            (true, false) => (e0, e1, false),
            (false, true) => (e1, e0, true),
        };
        cut = true;
        let (din, dout) = if first_out { (d1, d0) } else { (d0, d1) };
        let lerp = |qi: f32, qo: f32| crate::model::gppath::to32(crate::model::gdiplus::Round::Nearest, f64::from(qi) + f64::from(qo - qi) * f64::from(din) / f64::from(din - dout));
        let mut n = CutEnd { x: lerp(inside.x, outside.x), y: lerp(inside.y, outside.y), w: lerp(inside.w, outside.w), d: [0.0; 4], a: [0.0; N] };
        for ((o, &qi), &qo) in n.d.iter_mut().zip(&inside.d).zip(&outside.d) {
            *o = lerp(qi, qo);
        }
        for ((o, &qi), &qo) in n.a.iter_mut().zip(&inside.a).zip(&outside.a) {
            *o = lerp(qi, qo);
        }
        p = if first_out { [n, inside] } else { [inside, n] };
    }
    if !cut {
        return Ok(Some(CutLine { v: v.map(|(x, y)| (fixed(x), fixed(y))), a }));
    }
    let screen = |e: &CutEnd<N>| -> Res<(i128, i128)> {
        let iw = 1.0 / e.w;
        let q = |c: f32, scale: f32, off: f32| -> Res<i128> {
            let v = (((iw * c) * scale) + off) * 256.0;
            crate::model::d3dim::trunc(v.round_ties_even()).map(i128::from).ok_or_else(bad)
        };
        Ok((q(e.x, hw, hw)?, q(e.y, -hh, hh)?))
    };
    let [e0, e1] = p;
    Ok(Some(CutLine { v: [screen(&e0)?, screen(&e1)?], a: [e0.a, e1.a] }))
}

/// a clipped viewport vertex and its interpolated channels
pub struct TriVertex<const N: usize> {
    pub pos: (i128, i128),
    pub attrs: [f32; N],
}

/// How a clipped polygon sets up its diffuse-only Gouraud planes.
pub enum FanDiffuse {
    Original,
    Clipped,
    NextVertex,
}

/// a triangle as WARP's clipper hands it to its setup
pub enum TriCut<const N: usize> {
    /// no vertex outside the viewport: the triangle as it is
    Whole,
    /// every vertex outside one side: nothing drawn
    Gone,
    /// Polygon vertices in 256ths of a pixel, drawn as a fan from the first.
    Fan {
        vertices: Vec<TriVertex<N>>,
        diffuse: FanDiffuse,
    },
}

/// WARP's ClipTriangle for a pretransformed triangle (rhw 1) on a w × h viewport at the origin,
/// from the clean-room notes F.6: rotate the vertices so the one of least x (then least y) comes
/// first, then run Sutherland–Hodgman over the active sides Left, Right, Top, Bottom. Each
/// crossing is interpolated as for a line. Screen conversion clamps to the viewport before
/// rounding to subpixels. The right and bottom activation limits at corners are measured in
/// d3d7shade (viewport-clip-*, clip-corner-fan-*, clip-scaled-viewport-*).
pub fn cut_tri<const N: usize>(v: [(i64, i64); 3], attrs: [[f32; N]; 3], w: i64, h: i64, pin_planes: bool) -> Res<TriCut<N>> {
    let bad = || Fail::Bad;
    let ends: Vec<CutEnd<N>> = v.into_iter().zip(attrs).map(|((x, y), a)| clip_end(x, y, a, w, h)).collect::<Res<_>>()?;
    let out = |e: &CutEnd<N>, k: usize| e.d.get(k).is_some_and(|&d| d < 0.0);
    let right = w.wrapping_mul(16).wrapping_sub(8);
    let bottom = h.wrapping_mul(16).wrapping_sub(8);
    // A corner vertex in the last half pixel from the right or bottom viewport limit
    // does not activate that side. Its screen position is still clamped after the cuts.
    let activates = |coord: i64, other, edge: i64, far| {
        coord > edge && (coord > edge.wrapping_add(8) || (-8..=far).contains(&other))
    };
    let any = |k| match k {
        1 => v.iter().any(|&(x, y)| activates(x, y, right, bottom)),
        3 => v.iter().any(|&(x, y)| activates(y, x, bottom, right)),
        _ => ends.iter().any(|e| out(e, k)),
    };
    if (0..4).all(|k| !any(k)) {
        return Ok(TriCut::Whole);
    }
    if (0..4).any(|k| ends.iter().all(|e| out(e, k))) {
        return Ok(TriCut::Gone);
    }
    // (least x first, then least y; the winding kept)
    let first = (0..3usize).min_by(|&i, &j| {
        let (a, b) = (v.get(i).copied().unwrap_or_default(), v.get(j).copied().unwrap_or_default());
        a.0.cmp(&b.0).then(a.1.cmp(&b.1))
    }).ok_or_else(bad)?;
    let mut poly: Vec<CutEnd<N>> = ends.iter().cycle().skip(first).take(3).copied().collect();
    for k in 0..4usize {
        if !any(k) {
            continue;
        }
        let mut next = Vec::with_capacity(poly.len().wrapping_add(1));
        for i in 0..poly.len() {
            let (Some(&cur), Some(&prev)) = (poly.get(i), poly.get(i.checked_sub(1).unwrap_or(poly.len().wrapping_sub(1)))) else { return Err(bad()) };
            let (ic, ip) = (!out(&cur, k), !out(&prev, k));
            let crossing = |inside: &CutEnd<N>, outside: &CutEnd<N>| -> Res<CutEnd<N>> {
                let mut point = cut(k, inside, outside)?;
                if pin_planes {
                    match k {
                        0 => point.x = -point.w,
                        1 => point.x = point.w,
                        2 => point.y = point.w,
                        _ => point.y = -point.w,
                    }
                    point.d = [point.w + point.x, point.w - point.x, point.w - point.y, point.w + point.y];
                }
                Ok(point)
            };
            match (ip, ic) {
                (true, true) => next.push(cur),
                (true, false) => next.push(crossing(&prev, &cur)?),
                (false, true) => {
                    next.push(crossing(&cur, &prev)?);
                    next.push(cur);
                }
                (false, false) => {}
            }
        }
        poly = next;
    }
    if poly.len() < 3 {
        return Ok(TriCut::Gone);
    }
    let skip_right = !any(1) && v.iter().any(|&(x, _)| x > right);
    let skip_bottom = !any(3) && v.iter().any(|&(_, y)| y > bottom);
    let clamped = |e: &CutEnd<N>| skip_right && e.x > e.w || skip_bottom && e.y < -e.w;
    // A clamped anchor moves the diffuse fan origin forward by one vertex.
    // The next vertex may also lie beyond the viewport (d3d7shade clip-diffuse-next-anchor-*).
    // A lone left cut also advances the anchor when screen conversion clamps
    // a bottom vertex. A polygon with additional cuts follows the usual rule.
    let lower_left = any(0) && !any(1) && !any(2) && skip_bottom && poly.iter().any(|e| e.y < -e.w);
    let diffuse = if lower_left || poly.first().is_some_and(clamped) {
        FanDiffuse::NextVertex
    } else if poly.iter().any(clamped) {
        FanDiffuse::Clipped
    } else {
        FanDiffuse::Original
    };
    let vertices = poly.iter().map(|e| Ok(TriVertex { pos: screen(e, w, h)?, attrs: e.a })).collect::<Res<_>>()?;
    Ok(TriCut::Fan { vertices, diffuse })
}

/// a TL end (16ths of a pixel, rhw 1) in WARP's clip space on a w × h viewport
fn clip_end<const N: usize>(x: i64, y: i64, a: [f32; N], w: i64, h: i64) -> Res<CutEnd<N>> {
    let bad = || Fail::Bad;
    let f = |n: i128| ratio_f32(n, 1).ok_or_else(bad);
    let (hw, hh) = (ratio_f32(i128::from(w), 2).ok_or_else(bad)?, ratio_f32(i128::from(h), 2).ok_or_else(bad)?);
    let (ix, iy) = (ratio_f32(2, i128::from(w)).ok_or_else(bad)?, -ratio_f32(2, i128::from(h)).ok_or_else(bad)?);
    let half = f32::from_bits(0x3f00_0000);
    let sixteenth = f32::from_bits(0x3d80_0000);
    let (sx, sy) = (f(i128::from(x))? * sixteenth + half, f(i128::from(y))? * sixteenth + half);
    let cw = 1.0f32;
    let (cx, cy) = (((sx - hw) * cw) * ix, ((sy - hh) * cw) * iy);
    Ok(CutEnd { x: cx, y: cy, w: cw, d: [cw + cx, cw - cx, cw - cy, cw + cy], a })
}

/// Clip vertices with homogeneous w = 1 against the four viewport planes.
pub(super) fn clip_viewport_polygon(points: &[(f32, f32)]) -> Res<Vec<(f32, f32)>> {
    let mut polygon: Vec<CutEnd<0>> = points.iter().map(|&(x, y)| CutEnd {
        x, y, w: 1.0, d: [1.0 + x, 1.0 - x, 1.0 + y, 1.0 - y], a: [],
    }).collect();
    for side in 0..4 {
        let Some(&last) = polygon.last() else { break };
        let inside = |point: &CutEnd<0>| point.d.get(side).is_some_and(|&distance| distance >= 0.0);
        let mut previous = last;
        let mut next = Vec::new();
        for &vertex in &polygon {
            match (inside(&previous), inside(&vertex)) {
                (true, false) => next.push(cut(side, &previous, &vertex)?),
                (false, true) => next.push(cut(side, &vertex, &previous)?),
                (true, true) | (false, false) => {}
            }
            if inside(&vertex) {
                next.push(vertex);
            }
            previous = vertex;
        }
        polygon = next;
    }
    Ok(polygon.into_iter().map(|p| (p.x.clamp(-1.0, 1.0), p.y.clamp(-1.0, 1.0))).collect())
}

/// the crossing of side k from the end inside to the one outside: in + (out − in) · d_in /
/// (d_in − d_out) for every value, the differences in f32, the rest in double rounded once
fn cut<const N: usize>(k: usize, inside: &CutEnd<N>, outside: &CutEnd<N>) -> Res<CutEnd<N>> {
    let (Some(&din), Some(&dout)) = (inside.d.get(k), outside.d.get(k)) else { return Err(Fail::Bad) };
    let lerp = |qi: f32, qo: f32| crate::model::gppath::to32(crate::model::gdiplus::Round::Nearest, f64::from(qi) + f64::from(qo - qi) * f64::from(din) / f64::from(din - dout));
    let mut n = CutEnd { x: lerp(inside.x, outside.x), y: lerp(inside.y, outside.y), w: lerp(inside.w, outside.w), d: [0.0; 4], a: [0.0; N] };
    for ((o, &qi), &qo) in n.d.iter_mut().zip(&inside.d).zip(&outside.d) {
        *o = lerp(qi, qo);
    }
    for ((o, &qi), &qo) in n.a.iter_mut().zip(&inside.a).zip(&outside.a) {
        *o = lerp(qi, qo);
    }
    Ok(n)
}

/// a clipped end back on the screen in 256ths: x, y clamped to ±w, RNE((((1/w) · x) · scale +
/// off) · 256)
fn screen<const N: usize>(e: &CutEnd<N>, w: i64, h: i64) -> Res<(i128, i128)> {
    let bad = || Fail::Bad;
    let (hw, hh) = (ratio_f32(i128::from(w), 2).ok_or_else(bad)?, ratio_f32(i128::from(h), 2).ok_or_else(bad)?);
    let iw = 1.0 / e.w;
    let q = |c: f32, scale: f32, off: f32| -> Res<i128> {
        let c = c.clamp(-e.w, e.w);
        let v = (((iw * c) * scale) + off) * 256.0;
        crate::model::d3dim::trunc(v.round_ties_even()).map(i128::from).ok_or_else(bad)
    };
    Ok((q(e.x, hw, hw)?, q(e.y, -hh, hh)?))
}

/// a float written to an n-bit UNORM channel: RNE(clamp(v, 0, 1) · (2^n − 1)), denormals as 0
pub fn unorm(v: f32, bits: u32) -> Res<u32> {
    let bad = || Fail::Bad;
    if !(1..=16).contains(&bits) {
        return Err(bad());
    }
    let max = (1u32 << bits).wrapping_sub(1);
    let v = if v.is_subnormal() || v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
    let s = v * ratio_f32(i128::from(max), 1).ok_or_else(bad)?;
    let q = crate::model::d3dim::trunc(s.round_ties_even()).ok_or_else(bad)?;
    u32::try_from(q).ok().ok_or_else(bad)
}
