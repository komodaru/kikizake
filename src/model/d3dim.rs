//! The software rasterizers of Direct3D immediate mode (RGB, MMX and ramp): triangle setup, the
//! edge walk and the Gouraud spans, as the clean-room notes on d3dim700 (10.0.26100.5074)
//! describe them, each fitted to Windows' answers (spec/d3d7.txt D3D7.TRI.*, D3D7.GOURAUD).
//!
//! The rasterizer runs the x87 unit in single precision rounding toward zero (its divides,
//! products and float-to-int conversions), while its SSE arithmetic rounds to nearest: each step
//! below says which it takes. Rust's f32 operations are the SSE ones.
use super::{Fail, Res};

/// 1 − 2^-23, the ceiling helper's addend
const E: f32 = f32::from_bits(0x3f7f_fffe);
/// 2^31, the edge walk's fraction scale
const TWO31: f32 = f32::from_bits(0x4f00_0000);

/// an x87 result: the exact value (an f64 holding a product of two f32s exactly, or a quotient
/// precise enough to decide the f32 below it) rounded toward zero to f32: its sign, exponent and
/// top 23 fraction bits (0 below f32's normal range, infinity above it)
fn x87(x: f64) -> f32 {
    let b = x.to_bits();
    let sign = u32::from(b >> 63 == 1) << 31;
    let exp = i64::try_from(b >> 52 & 0x7ff).unwrap_or(0);
    let e = exp.wrapping_sub(1023 - 127);
    let man = u32::try_from(b >> 29 & 0x7f_ffff).unwrap_or(0);
    match (exp, u32::try_from(e)) {
        (0, _) | (_, Err(_)) | (_, Ok(0)) => f32::from_bits(sign),
        (_, Ok(e @ 1..=254)) => f32::from_bits(sign | e << 23 | man),
        (_, Ok(_)) => f32::from_bits(sign | 0x7f80_0000),
    }
}

pub(crate) fn x87_div(a: f32, b: f32) -> f32 {
    x87(f64::from(a) / f64::from(b))
}

pub(crate) fn x87_mul(a: f32, b: f32) -> f32 {
    x87(f64::from(a) * f64::from(b))
}

/// float to int toward zero (the x87 fistp under chop, or cvttss2si), from its bits; None for
/// 2^62 and above or not finite
pub(crate) fn trunc(v: f32) -> Option<i64> {
    let b = v.to_bits();
    let exp = i64::from(b >> 23 & 0xff).wrapping_sub(127);
    let man = i64::from(b & 0x7f_ffff | 0x80_0000);
    let mag = match exp {
        ..0 => 0,
        0..=22 => man.checked_shr(u32::try_from(23i64.wrapping_sub(exp)).ok()?)?,
        23..=61 => man.checked_shl(u32::try_from(exp.wrapping_sub(23)).ok()?)?,
        62.. => return None,
    };
    Some(if b >> 31 == 1 { mag.wrapping_neg() } else { mag })
}

/// ICEIL: x + (1 − 2^-23) rounded to nearest, then truncated, for x > 0 (a whole x from 2 up
/// gives x + 1); truncation (the ceiling) for x ≤ 0
fn iceil(v: f32) -> Option<i64> {
    if v > 0.0 { trunc(v + E) } else { trunc(v) }
}

/// IFLOOR: x − (1 − 2^-23) rounded to nearest, then truncated, for x < 0 (a whole x from −2
/// down gives x − 1); truncation for x ≥ 0
fn ifloor(v: f32) -> Option<i64> {
    if v < 0.0 { trunc(v - E) } else { trunc(v) }
}

/// the low 16 bits (the 8.8 colour words wrap)
fn low16(v: i64) -> u16 {
    u16::try_from(v.rem_euclid(1 << 16)).unwrap_or(0)
}

/// the four channels' sums a + k · b (an SSE product and add each)
fn add_scaled(a: &mut [f32; 4], k: f32, b: [f32; 4]) {
    for (x, y) in a.iter_mut().zip(b) {
        *x += k * y;
    }
}

/// the four channels' sums a + b
fn add(a: &mut [f32; 4], b: [f32; 4]) {
    for (x, y) in a.iter_mut().zip(b) {
        *x += y;
    }
}

/// a span's i-th pixel: its first colour plus i steps, each word wrapping
fn along(c0: [u16; 4], i: i64, step: [i64; 4]) -> [u16; 4] {
    let mut c = [0u16; 4];
    for ((o, s), d) in c.iter_mut().zip(c0).zip(step) {
        *o = low16(i64::from(s).wrapping_add(i.wrapping_mul(d)));
    }
    c
}

/// an integer below 2^24 in magnitude as f32, exactly (two 16-bit halves); None above
pub(crate) fn f32_of(v: i64) -> Option<f32> {
    if v.unsigned_abs() >= 1 << 24 {
        return None;
    }
    raster_long(v)
}

/// Both 16-bit halves and their power-of-two shift are exact in f32. Only
/// the final addition rounds, including for a LONG outside the exact range.
fn raster_long(v: i64) -> Option<f32> {
    let hi = i16::try_from(v >> 16).ok()?;
    let lo = u16::try_from(v & 0xffff).ok()?;
    Some(f32::from(hi) * 65536.0 + f32::from(lo))
}

/// one edge's walk: its column on the current row and a 31-bit error term
#[derive(Clone, Copy, Debug)]
struct Edge {
    x: i64,
    err: u32,
    istep: i64,
    fstep: u32,
    cstep: i64,
}

/// whether a row step carried (took cstep) or not
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Plain,
    Carry,
}

impl Edge {
    /// the starting column and fractional error before applying a slope
    fn anchor(x0: f32) -> Option<(i64, u32)> {
        let x = iceil(x0)?;
        let frac = x0 - raster_long(ifloor(x0)?)?;
        let f = trunc(x87_mul(frac, TWO31))?;
        let err = u32::try_from(f.wrapping_sub(1) & 0x7fff_ffff).ok()?;
        Some((x, err))
    }

    /// the edge through x0 on its first row with this slope
    fn new(x0: f32, slope: f32, advances: bool) -> Option<Edge> {
        let (x, err) = Self::anchor(x0)?;
        let istep = trunc(slope)?;
        let Some(whole) = raster_long(istep) else {
            // An edge used for one scan row only contributes its first column.
            if advances {
                return None;
            }
            crate::spec::hit(crate::spec::clause::D3D7_TRI_CLIP);
            return Some(Edge { x, err, istep: 0, fstep: 0, cstep: 0 });
        };
        let fs = trunc(x87_mul(slope - whole, TWO31))?;
        // (the fraction's bits as the 32-bit add sees them: negative for a negative slope)
        let fstep = u32::try_from(fs.rem_euclid(1 << 32)).ok()?;
        let cstep = if slope < 0.0 { istep.wrapping_sub(1) } else { istep.wrapping_add(1) };
        Some(Edge { x, err, istep, fstep, cstep })
    }
    fn step(&mut self) -> Step {
        self.err = self.err.wrapping_add(self.fstep);
        if self.err & 0x8000_0000 != 0 {
            self.err &= 0x7fff_ffff;
            self.x = self.x.wrapping_add(self.cstep);
            Step::Carry
        } else {
            self.x = self.x.wrapping_add(self.istep);
            Step::Plain
        }
    }
}

/// Signed distance outside the target at the side where the walk starts.
fn clip_excess(x: i64, side: i64, reversed: bool) -> i64 {
    if reversed { x.wrapping_sub(side) } else { side.wrapping_sub(x) }
}

/// a vertex in pixels (f32) with its diffuse color's channels B, G, R, A
#[derive(Clone, Copy, Debug)]
pub struct Vert {
    pub x: f32,
    pub y: f32,
    pub c: [u8; 4],
}

/// the clip rectangle, exclusive right and bottom
#[derive(Clone, Copy, Debug)]
pub struct Clip {
    pub l: i64,
    pub t: i64,
    pub r: i64,
    pub b: i64,
}

impl Clip {
    pub(crate) fn contains(self, x: i64, y: i64) -> bool {
        (self.l..self.r).contains(&x) && (self.t..self.b).contains(&y)
    }

    pub(crate) fn intersect(self, other: Self) -> Self {
        Self { l: self.l.max(other.l), t: self.t.max(other.t), r: self.r.min(other.r), b: self.b.min(other.b) }
    }
}

fn row_span_len(start: i64, end: i64, reversed: bool) -> i64 {
    if reversed { start.wrapping_sub(end) } else { end.wrapping_sub(start) }
}

/// Start column and length of a span limited to the horizontal clip interval.
fn clipped_row_span(long: i64, short: i64, clip: Clip, reversed: bool) -> (i64, i64) {
    if reversed {
        let start = long.min(clip.r.wrapping_sub(1));
        (start, row_span_len(start, short.max(clip.l.wrapping_sub(1)), reversed))
    } else {
        let start = long.max(clip.l);
        (start, row_span_len(start, short.min(clip.r), reversed))
    }
}

/// which walker drew a triangle
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Walker {
    /// the triangle lies inside horizontally: spans unclamped (past the right side on in memory)
    NoClip,
    /// crossing a side, or a span too wide: each row cut at the sides, in chunks
    Clip,
}

/// one written pixel: its row and column as the span walks them (a NoClip span may run past
/// the right side) and its colour B, G, R, A in 8.8 (8-bit value the high byte)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Px {
    pub x: i64,
    pub y: i64,
    pub c: [u16; 4],
}

/// one trapezoid as the walker hands it its spans: its row count, and each row's chunks (start
/// x, pixel count; none for an empty row), until the walker stops
#[derive(Debug, Default)]
pub struct Trap {
    pub rows: i64,
    /// its first row
    pub first: i64,
    /// (start x, pixel count, the f32 attribute accumulators B, G, R, A in 8.8 at its start)
    pub row: Vec<Vec<(i64, i64, [f32; 4])>>,
    /// the long edge left the target here: no row after this one
    pub stopped: bool,
}

/// a rasterized triangle
#[derive(Debug)]
pub struct Raster {
    pub walker: Walker,
    pub px: Vec<Px>,
    /// spans walked right to left
    pub reversed: bool,
    /// the upper and lower trapezoids the walker was called with
    pub traps: Vec<Trap>,
    /// the attributes' f32 change per pixel along a span (negated for spans right to left)
    pub step: [f32; 4],
    /// a whole bottom vertex's row left out by ICEIL (D3D7.TRI.EDGE)
    pub whole_bottom: bool,
}

/// the vertices top, middle, bottom by y alone, ties in call order except that B and C level
/// below A put C first; and whether that order is an odd permutation
fn sort(a: Vert, b: Vert, c: Vert) -> ([Vert; 3], bool) {
    if b.y >= a.y {
        if c.y >= b.y {
            ([a, b, c], false)
        } else if c.y >= a.y {
            ([a, c, b], true)
        } else {
            ([c, a, b], false)
        }
    } else if c.y > b.y {
        if c.y < a.y { ([b, c, a], false) } else { ([b, a, c], true) }
    } else {
        ([c, b, a], true)
    }
}

/// the colour attribute: per channel its x and y gradients (8.8 per pixel) and accumulators
#[derive(Clone, Copy, Debug)]
struct Colors {
    dx: [f32; 4],
    dy: [f32; 4],
}

/// the pixels and Gouraud colours of triangle (a, b, c) in call order, None when nothing is
/// drawn; `gouraud` false: the colours are the first vertex's, whole
pub fn raster(v: [Vert; 3], clip: Clip, gouraud: bool) -> Res<Option<Raster>> {
    raster_as(v, clip, gouraud, Attrs::Rgb)
}

/// which attributes the setup interpolates: the RGB rasterizers' colours, or the ramp device's
/// index and alpha (TriSetup_DIdx: the alpha 256 times larger, a span as long as the RGB walk's
/// unless a step reaches 2^30)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attrs {
    Rgb,
    Ramp,
}

/// raster() for the given attributes
pub fn raster_as(v: [Vert; 3], clip: Clip, gouraud: bool, attrs: Attrs) -> Res<Option<Raster>> {
    let bad = || Fail::Unmodeled(crate::spec::open::D3D7_TRI_CLIP);
    let fl = |v: i64| raster_long(v).ok_or_else(bad);
    let [va, vb, vc] = v;
    let ([t, m, bo], _flip) = sort(va, vb, vc);
    let (px_, py_) = (m.x - t.x, m.y - t.y);
    let (qx, qy) = (bo.x - t.x, bo.y - t.y);
    let det = py_ * qx - qy * px_;
    if det == 0.0 {
        return Ok(None);
    }
    let reversed = det > 0.0;
    let (mut ytop, mut ybot) = (iceil(t.y).ok_or_else(bad)?, iceil(bo.y).ok_or_else(bad)?);
    if ytop >= clip.b || ybot <= clip.t {
        return Ok(None);
    }
    let xs = [iceil(t.x).ok_or_else(bad)?, iceil(m.x).ok_or_else(bad)?, iceil(bo.x).ok_or_else(bad)?];
    let (xmin, xmax) = (xs.iter().copied().min().unwrap_or(0), xs.iter().copied().max().unwrap_or(0));
    let width = xmax.wrapping_sub(xmin);
    if !(xmin < clip.r && xmax > clip.l && width > 0) {
        return Ok(None);
    }
    let inside_h = xmin >= clip.l && xmax <= clip.r;
    let mut ymid = iceil(m.y).ok_or_else(bad)?;
    ytop = ytop.max(clip.t);
    ymid = ymid.max(clip.t);
    if ymid > clip.b {
        ymid = clip.b;
        ybot = clip.b;
    } else {
        ybot = ybot.min(clip.b);
    }
    if ybot <= ytop {
        return Ok(None);
    }
    let whole_bottom = bo.y.fract() == 0.0 && iceil(bo.y) == trunc(bo.y);
    let slope_l = x87_div(qx, qy);
    let fdy = fl(ytop)? - t.y;
    let pl = fdy * slope_l;
    let xl0 = pl + t.x;
    let mut long = Edge::new(xl0, slope_l, ybot.saturating_sub(ytop) > 1).ok_or_else(bad)?;
    let mut e1 = if ymid > ytop {
        let s1 = px_ / py_;
        Some(Edge::new(s1 * fdy + t.x, s1, ymid.saturating_sub(ytop) > 1).ok_or_else(bad)?)
    } else {
        None
    };
    let mut e2 = if ybot > ymid {
        let s2 = (bo.x - m.x) / (bo.y - m.y);
        Some(Edge::new((fl(ymid)? - m.y) * s2 + m.x, s2, ybot.saturating_sub(ymid) > 1).ok_or_else(bad)?)
    } else {
        None
    };
    // (spans walked right to left: every column the last covered one, ICEIL − 1)
    if reversed {
        for e in [Some(&mut long), e1.as_mut(), e2.as_mut()].into_iter().flatten() {
            e.x = e.x.wrapping_sub(1);
        }
    }
    // the colours: gradients from 1/det rounded toward zero
    let col = if gouraud {
        let i = x87_div(1.0, det);
        let (a, b, c, d) = (px_ * i, py_ * i, qx * i, qy * i);
        let mut dx = [0f32; 4];
        let mut dy = [0f32; 4];
        for ((((gx, gy), ct), cm), cb) in dx.iter_mut().zip(dy.iter_mut()).zip(t.c).zip(m.c).zip(bo.c) {
            let d1 = fl(i64::from(cm).wrapping_sub(i64::from(ct)))? * 256.0;
            let d2 = fl(i64::from(cb).wrapping_sub(i64::from(ct)))? * 256.0;
            *gx = b * d2 - d * d1;
            *gy = c * d1 - a * d2;
        }
        Colors { dx, dy }
    } else {
        Colors { dx: [0.0; 4], dy: [0.0; 4] }
    };
    let base = if gouraud { t.c } else { va.c };
    let (dir, side) = if reversed { (-1i64, clip.r.wrapping_sub(1)) } else { (1, clip.l) };
    let sdx = col.dx.map(|g| if reversed { -g } else { g });
    // the per-pixel steps in 8.8; a colour changing by 128 levels a pixel or more: every pixel
    // its own span
    let steep = match attrs {
        Attrs::Rgb => sdx.iter().any(|g| g.abs() >= 32768.0),
        // (|256 · dA/dx| from 2^30 in 16.16)
        Attrs::Ramp => sdx.get(3).is_some_and(|g| g.abs() >= f32::from_bits(0x4a80_0000)),
    };
    let pstep = sdx.map(|g| trunc(g).unwrap_or(0));
    let max_span = if steep { 1 } else { 0x100 };
    let walker = if inside_h && width <= max_span { Walker::NoClip } else { Walker::Clip };
    // the first row's anchor: the long edge's pixel, held to the clip rectangle
    let x_first = if reversed { long.x.min(side) } else { long.x.max(side) };
    let fdx = (fl(x_first)? - xl0) + pl;
    let mut acc = [0f32; 4];
    for (((o, gx), gy), cb) in acc.iter_mut().zip(col.dx).zip(col.dy).zip(base) {
        *o = (fdx * gx + f32::from(cb) * 256.0) + fdy * gy;
    }
    let mut step_nc = col.dy;
    add_scaled(&mut step_nc, fl(long.istep)?, col.dx);
    let mut step_c = step_nc;
    add_scaled(&mut step_c, if long.cstep > long.istep { 1.0 } else { -1.0 }, col.dx);
    let outside = |x: i64| if reversed { x > side } else { x < side };
    // (how far the long edge's pixel lies outside its side, in pixels: negative inside)
    let beyond = |x: i64| clip_excess(x, side, reversed);
    let mut parked = walker == Walker::Clip && outside(long.x);
    let start16 = |a: [f32; 4]| -> [u16; 4] { a.map(|v| trunc(v).map_or(0, low16)) };
    let at = |x0: i64, i: i64| x0.wrapping_add(dir.wrapping_mul(i));
    let mut out = Vec::new();
    let mut traps: Vec<Trap> = Vec::new();
    if e1.is_some() {
        traps.push(Trap { rows: ymid.wrapping_sub(ytop), first: ytop, ..Trap::default() });
    }
    if e2.is_some() {
        traps.push(Trap { rows: ybot.wrapping_sub(ymid), first: ymid, ..Trap::default() });
    }
    let rows = (ytop..ymid).map(|y| (y, true)).chain((ymid..ybot).map(|y| (y, false)));
    for (y, upper) in rows {
        let short = if upper { e1.as_ref() } else { e2.as_ref() };
        let Some(short) = short else { continue };
        let ti = if upper || e1.is_none() { 0 } else { 1 };
        let mut chunks = Vec::new();
        let xs = short.x;
        match walker {
            Walker::NoClip => {
                let n = row_span_len(long.x, xs, reversed);
                let c0 = start16(acc);
                if n > 0 {
                    chunks.push((long.x, n, acc));
                }
                for i in 0..n.max(0) {
                    out.push(Px { x: at(long.x, i), y, c: along(c0, i, pstep) });
                }
            }
            Walker::Clip => {
                let ended = if reversed { long.x < clip.l && long.cstep <= 0 } else { long.x >= clip.r && long.cstep >= 0 };
                if ended {
                    if let Some(t) = traps.get_mut(ti) {
                        t.stopped = true;
                    }
                    break;
                }
                let (start, n) = clipped_row_span(long.x, xs, clip, reversed);
                let mut tmp = acc;
                let mut done = 0i64;
                while done < n {
                    let len = n.wrapping_sub(done).min(max_span);
                    if done > 0 {
                        // (a further chunk of the row: from a copy, by the previous chunk's length)
                        add_scaled(&mut tmp, fl(max_span)?, sdx);
                    }
                    let c0 = start16(tmp);
                    chunks.push((at(start, done), len, tmp));
                    for i in 0..len {
                        out.push(Px { x: at(start, done.wrapping_add(i)), y, c: along(c0, i, pstep) });
                    }
                    done = done.wrapping_add(len);
                }
            }
        }
        if let Some(t) = traps.get_mut(ti) {
            t.row.push(chunks);
        }
        // Step the edge and plane only when a subsequent scan row will use them.
        // A single-row slope can reach a LONG limit outside the visible row.
        if y == ybot.wrapping_sub(1) {
            break;
        }
        let st = long.step();
        if let Some(e) = if upper { e1.as_mut() } else { e2.as_mut() } {
            e.step();
        }
        let along_edge = if st == Step::Carry { step_c } else { step_nc };
        match (walker, parked) {
            (Walker::NoClip, _) => add(&mut acc, along_edge),
            // (parked at the side: straight down, then back onto the long edge when it returns)
            (Walker::Clip, true) => {
                add(&mut acc, col.dy);
                if !outside(long.x) {
                    add_scaled(&mut acc, fl(beyond(long.x).wrapping_neg())?, sdx);
                    parked = false;
                }
            }
            (Walker::Clip, false) => {
                add(&mut acc, along_edge);
                if outside(long.x) {
                    add_scaled(&mut acc, fl(beyond(long.x))?, sdx);
                    parked = true;
                }
            }
        }
    }
    Ok(Some(Raster { walker, px: out, reversed, traps, step: sdx, whole_bottom }))
}

/// PointDiamondCheck: whether an endpoint (fx, fy) in 16ths from its pixel's centre lies in
/// that pixel's diamond, corners by the diagonal's bias
fn diamond(fx: i64, fy: i64, diag: bool, bias: bool) -> bool {
    let d = fx.abs().wrapping_add(fy.abs());
    d < 8 || (fx == if bias { -8 } else { 8 } && fy == 0) || (fy == 8 && fx == 0) || (diag && d == 8 && if bias { fx < 0 && fy > 0 } else { fx > 0 && fy > 0 })
}

/// the pixels (x, y) of the software rasterizers' line from v[0] to v[1] (16ths of a pixel,
/// already on the 28.4 grid), in walking order (D3D7.LINE, from the clean-room notes on
/// d3dim700's LineSetup and WalkLinePattern): the major pixels from the start's to the end's,
/// each end kept by its diamond (the last one inside it by LASTPIXEL), each pixel's minor index
/// from the f32 start and a 31-bit error step
pub fn line(v: [(i64, i64); 2], lastpixel: bool) -> Res<Vec<(i64, i64)>> {
    Ok(walk_line(v, lastpixel)?.px)
}

/// a software line as LineSetup leaves it: its pixels in walking order (skipped ones included),
/// the start's distance `off` in 16ths to its first major centre and inv = 16 / |D|, which the
/// attributes step by (clean-room notes D.3)
pub struct LineWalk {
    pub px: Vec<(i64, i64)>,
    off: i64,
    inv: f32,
}

impl LineWalk {
    /// the span colour words (B, G, R, A in 8.8, low 16 bits) of each pixel from the start's
    /// bytes c0 to the end's c1 (flat: c1 = c0): MEASURED (d3d7dev fillgouraud-*-2 on RGB and MMX)
    /// start = grad · offp + c0 << 8 with offp = off / 16 (0 when negative), grad = ((c1 − c0) << 8)
    /// · inv, each pixel trunc(acc), 0 when below (an overshoot past the end's 0: MEASURED, 23
    /// pixels of fillgouraud-*-2 on both rasterizers and both DLLs), then acc += grad, all in f32
    pub fn colours(&self, c0: [u8; 4], c1: [u8; 4]) -> Res<Vec<[u16; 4]>> {
        let bad = || Fail::Bad;
        let f = |v: i64| f32_of(v).ok_or_else(bad);
        let offp = f(self.off)? * f32::from_bits(0x3d80_0000);
        let offp = if offp < 0.0 { 0.0 } else { offp };
        let mut grad = [0f32; 4];
        let mut acc = [0f32; 4];
        for (((g, a), &b0), &b1) in grad.iter_mut().zip(acc.iter_mut()).zip(&c0).zip(&c1) {
            let (b0, b1) = (i64::from(b0), i64::from(b1));
            *g = f(b1.wrapping_sub(b0).wrapping_mul(256))? * self.inv;
            *a = (*g * offp) + f(b0.wrapping_mul(256))?;
        }
        let mut out = Vec::with_capacity(self.px.len());
        for _ in &self.px {
            let mut c = [0u16; 4];
            for ((o, a), g) in c.iter_mut().zip(acc.iter_mut()).zip(grad) {
                *o = low16(trunc(*a).ok_or_else(bad)?.max(0));
                *a += g;
            }
            out.push(c);
        }
        Ok(out)
    }
}

/// d3dim700's LineSetup and WalkLinePattern (line)
pub fn walk_line(v: [(i64, i64); 2], lastpixel: bool) -> Res<LineWalk> {
    walk_line_with_clip(v, lastpixel, None)
}

/// Pixels inside the clip, sampled at the same phase as the whole walk.
pub(crate) fn line_pixels_in(v: [(i64, i64); 2], lastpixel: bool, clip: Clip) -> Res<Vec<(i64, i64)>> {
    Ok(walk_line_with_clip(v, lastpixel, Some(clip))?.px)
}

fn walk_line_with_clip(v: [(i64, i64); 2], lastpixel: bool, clip: Option<Clip>) -> Res<LineWalk> {
    let bad = || Fail::Bad;
    let none = LineWalk { px: Vec::new(), off: 0, inv: 0.0 };
    let [(x0, y0), (x1, y1)] = v;
    let (dx, dy) = (x1.wrapping_sub(x0), y1.wrapping_sub(y0));
    if dx == 0 && dy == 0 {
        return Ok(none);
    }
    let xmajor = dx.abs() >= dy.abs();
    let diag = dx.abs() == dy.abs();
    let bias = diag && (dx > 0) == (dy > 0);
    let b = i64::from(bias);
    let pix = |(x, y): (i64, i64)| ((x.wrapping_add(7).wrapping_add(b)) >> 4, y.wrapping_add(7) >> 4);
    let ((px0, py0), (px1, py1)) = (pix(v[0]), pix(v[1]));
    let inside = |(x, y): (i64, i64), (px, py): (i64, i64)| diamond(x.wrapping_sub(px.wrapping_mul(16)), y.wrapping_sub(py.wrapping_mul(16)), diag, bias);
    let (start_in, end_in) = (inside(v[0], (px0, py0)), inside(v[1], (px1, py1)));
    // (start, end, start pixel, end pixel, delta) along the major axis, the other delta and the
    // start's minor coordinate (plus 7, in 16ths)
    let (s, e, mut c0, mut ce, d, od, m16) = if xmajor { (x0, x1, px0, px1, dx, dy, y0) } else { (y0, y1, py0, py1, dy, dx, x0) };
    let st = if d >= 0 { 1 } else { -1 };
    let c16 = |c: i64| c.wrapping_mul(16);
    if !start_in && !(if d >= 0 { s < c16(c0) } else { s > c16(c0) }) {
        c0 = c0.wrapping_add(st);
    }
    let keep_end = if end_in { lastpixel } else if d >= 0 { c16(ce) < e } else { c16(ce) > e };
    if !keep_end {
        ce = ce.wrapping_sub(st);
    }
    let count = (if d >= 0 { ce.wrapping_sub(c0) } else { c0.wrapping_sub(ce) }).wrapping_add(1);
    if count <= 0 {
        return Ok(none);
    }
    let f = |v: i64| f32_of(v).ok_or_else(bad);
    let sixteenth = f32::from_bits(0x3d80_0000);
    let off = if d >= 0 { c16(c0).wrapping_sub(s) } else { s.wrapping_sub(c16(c0)) };
    let inv = 16.0 / f(d.abs())?;
    let slope = (f(od)? * inv) * sixteenth;
    let m0 = ((f(off)? * sixteenth) * slope) + f(m16.wrapping_add(7))? * sixteenth;
    let i0 = ifloor(m0).ok_or_else(bad)?;
    let two31 = f32::from_bits(0x4f00_0000);
    // IFLOOR can move an exact negative integer down by one. When the
    // positive minor step is exactly one, the resulting 2^31 error starts
    // the walk at LONG_MIN.
    let fraction = trunc((m0 - f(i0)?) * two31).ok_or_else(bad)?;
    let frac = i128::from(if slope.to_bits() == 1.0_f32.to_bits() && fraction == 1 << 31 {
        i64::from(i32::MIN)
    } else {
        fraction
    });
    let s31 = i128::from(trunc(slope * two31).ok_or_else(bad)?);
    let (first, end) = if let Some(clip) = clip {
        let (lo, hi) = if xmajor { (clip.l, clip.r) } else { (clip.t, clip.b) };
        let (first, end) = if st > 0 {
            (lo.saturating_sub(c0), hi.saturating_sub(c0))
        } else {
            (c0.saturating_sub(hi).saturating_add(1), c0.saturating_sub(lo).saturating_add(1))
        };
        (first.max(0), end.min(count))
    } else {
        (0, count)
    };
    let mut out = Vec::new();
    for k in first..end {
        let minor = i128::from(i0).wrapping_add(frac.wrapping_add(i128::from(k).wrapping_mul(s31)).div_euclid(1 << 31));
        let minor = i64::try_from(minor).ok().ok_or_else(bad)?;
        let major = c0.wrapping_add(k.wrapping_mul(st));
        let (x, y) = if xmajor { (major, minor) } else { (minor, major) };
        if clip.is_none_or(|clip| clip.contains(x, y)) {
            out.push((x, y));
        }
    }
    Ok(LineWalk { px: out, off, inv })
}

#[cfg(test)]
#[test]
fn viewport_line_walk_matches_filtering_the_whole_walk() {
    let clips = [
        Clip { l: -3, t: -1, r: 5, b: 4 },
        Clip { l: 2, t: 3, r: 3, b: 8 },
        Clip { l: 20, t: 20, r: 25, b: 25 },
    ];
    for endpoints in [
        [(-65_535, -34_137), (65_520, 34_256)],
        [(-65_535, 940), (65_520, -819)],
        [(-32_888, -65_535), (33_001, 65_520)],
        [(1_138, -65_535), (-1_008, 65_520)],
        [(-8, 8), (63, -40)],
        [(15, 9), (56, 56)],
        [(16, 32), (16, 32)],
    ] {
        for vertices in [endpoints, [endpoints[1], endpoints[0]]] {
            for lastpixel in [false, true] {
                let whole = walk_line(vertices, lastpixel).unwrap();
                for clip in clips {
                    let expected: Vec<_> = whole.px.iter().copied().filter(|&(x, y)| clip.contains(x, y)).collect();
                    assert_eq!(line_pixels_in(vertices, lastpixel, clip).unwrap(), expected);
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn viewport_pixels_are_the_intersection_in_target_coordinates() {
    // On each axis membership depends only on the order of the four edges
    // and the sampled coordinate. Five ranks cover every order, with ties.
    let bounds: Vec<_> = (0..5).flat_map(|lo| (0..5).map(move |hi| (lo, hi))).collect();
    for &(lo, hi) in &bounds {
        for &(left, right) in &bounds {
            let view_x = Clip { l: lo, t: 0, r: hi, b: 1 };
            let view_y = Clip { l: 0, t: lo, r: 1, b: hi };
            let rect_x = Clip { l: left, t: 0, r: right, b: 1 };
            let rect_y = Clip { l: 0, t: left, r: 1, b: right };
            let clipped_x = view_x.intersect(rect_x);
            let clipped_y = view_y.intersect(rect_y);
            for at in 0..5 {
                let in_view = lo <= at && at < hi;
                let in_clear = left <= at && at < right;
                assert_eq!(view_x.contains(at, 0), in_view);
                assert_eq!(view_y.contains(0, at), in_view);
                assert_eq!((clipped_x.l..clipped_x.r).contains(&at), in_view && in_clear);
                assert_eq!((clipped_y.t..clipped_y.b).contains(&at), in_view && in_clear);
                // Each inactive axis must still reject a point outside it.
                assert!(!view_x.contains(at, 1) && !view_y.contains(1, at));
            }
        }
    }
}

#[cfg(kani)]
mod proofs {
    use super::{clip_excess, iceil, raster_long, trunc, x87_div, Edge};

    #[kani::proof]
    fn raster_long_matches_the_executor_float_conversion() {
        let value = kani::any::<i32>();
        let raster = raster_long(i64::from(value)).unwrap();
        assert_eq!(raster.to_bits(), (value as f32).to_bits());
    }

    #[kani::proof]
    fn long_scan_rounding_brackets_the_coordinate() {
        // The executor rounds its signed sixteenth-pixel input to f32, then divides by 16.
        let value = kani::any::<i32>();
        let y = raster_long(i64::from(value)).unwrap() / 16.0;
        let row = iceil(y).unwrap();
        // Compare in f64 to keep exact integer rows even near the LONG limits.
        let y = f64::from(y);
        assert!(y <= row as f64);
        assert!((row - 1) as f64 <= y);
    }

    #[kani::proof]
    fn bounded_scan_anchors_fit_edge_setup() {
        let x = f32::from_bits(kani::any());
        kani::assume(x.abs() <= 1_073_741_824.0);
        let (column, _) = Edge::anchor(x).unwrap();
        assert!(raster_long(column).is_some() && raster_long(column - 1).is_some());
        assert!(column.unsigned_abs() <= (1 << 30) + 1);
        assert!((column - 1).unsigned_abs() <= (1 << 30) + 2);
    }

    #[kani::proof]
    fn advancing_scan_edges_have_a_positive_height() {
        let top = f32::from_bits(kani::any());
        let bottom = f32::from_bits(kani::any());
        kani::assume(top.abs() <= 134217728.0 && bottom.abs() <= 134217728.0 && top <= bottom);
        let first = iceil(top).unwrap();
        let last = iceil(bottom).unwrap();
        if last.saturating_sub(first) > 1 {
            assert!(bottom - top >= 0.25);
        }
    }

    #[kani::proof]
    fn advancing_scan_edge_steps_fit_long() {
        let dx = f32::from_bits(kani::any());
        let dy = f32::from_bits(kani::any());
        kani::assume(dx.abs() <= 268435456.0 && (0.25..=268435456.0).contains(&dy));
        let sse = trunc(dx / dy).unwrap();
        let x87 = trunc(x87_div(dx, dy)).unwrap();
        assert!(sse.unsigned_abs() <= 1 << 30 && x87.unsigned_abs() <= 1 << 30);
        assert!(raster_long(sse).is_some() && raster_long(x87).is_some());
    }

    #[kani::proof]
    fn first_rgb_scan_row_is_between_the_edge_ends() {
        let frac = |v: i32| raster_long(i64::from(v)).unwrap() / 16.0;
        let first = frac(kani::any());
        let last = frac(kani::any());
        let top = i64::from(kani::any::<u8>());
        let bottom = 1 + i64::from(kani::any::<u8>());
        kani::assume(first < last && top < bottom);
        assert!(last - first >= 0.0625);
        let row = iceil(first).unwrap().max(top);
        if row < iceil(last).unwrap().min(bottom) {
            let offset = raster_long(row).unwrap() - first;
            assert!((0.0..=last - first).contains(&offset));
        }
    }

    #[kani::proof]
    fn first_ramp_scan_row_has_a_bounded_offset() {
        let first = f32::from_bits(kani::any());
        let last = f32::from_bits(kani::any());
        let bottom = 1 + i64::from(kani::any::<u8>());
        let quantum = 1.0 / 16_777_216.0;
        kani::assume((0.0..=256.0).contains(&first) && (0.0..=256.0).contains(&last));
        kani::assume(last - first >= quantum);
        let row = iceil(first).unwrap();
        if row < iceil(last).unwrap().min(bottom) {
            let offset = raster_long(row).unwrap() - first;
            assert!(offset.abs() <= 2.0 * (last - first));
        }
    }

    #[kani::proof]
    fn positive_ramp_scan_rows_have_a_bounded_edge_offset() {
        let first = f32::from_bits(kani::any());
        let last = f32::from_bits(kani::any());
        let bottom = 1 + i64::from(kani::any::<u8>());
        let row = i64::from(kani::any::<u8>());
        kani::assume((0.0..=256.0).contains(&first) && (0.0..=256.0).contains(&last));
        kani::assume(last - first >= 1.0 / 16_777_216.0);
        let begin = iceil(first).unwrap();
        let end = iceil(last).unwrap().min(bottom);
        if row > 0 && (begin..end).contains(&row) {
            let scan_y = raster_long(row).unwrap();
            let offset = scan_y - first;
            assert!((first..=last).contains(&scan_y));
            assert!((0.0..=last - first).contains(&offset));
        }
    }

    #[kani::proof]
    fn ramp_normal_offset_within_height_has_ordered_fields() {
        let height: f32 = kani::any();
        let offset: f32 = kani::any();
        kani::assume(height.is_normal() && offset.is_normal());
        kani::assume((0.0..=height).contains(&offset));
        let height_bits = height.to_bits();
        let offset_bits = offset.to_bits();
        let he = (height_bits >> 23) & 255;
        let oe = (offset_bits >> 23) & 255;
        assert!(oe <= he);
        assert!(oe != he || (offset_bits & 0x7f_ffff) <= (height_bits & 0x7f_ffff));
    }

    #[kani::proof]
    fn ramp_normal_horizontal_delta_has_bounded_fields() {
        let delta: f32 = kani::any();
        kani::assume(delta.is_normal() && delta.abs() <= 256.0);
        let bits = delta.abs().to_bits();
        let exponent = bits >> 23;
        assert!(exponent <= 135);
        assert!(exponent != 135 || bits & 0x7f_ffff == 0);
    }

    #[kani::proof]
    fn first_ramp_row_extrapolates_only_from_one_grid_step() {
        let w = 1 + i64::from(kani::any::<u8>());
        let h = 1 + i64::from(kani::any::<u8>());
        let y = f32::from_bits(kani::any());
        let x = f32::from_bits(kani::any());
        let slope = f32::from_bits(kani::any());
        kani::assume((0.0..=h as f32).contains(&y) && (0.0..=w as f32).contains(&x));
        kani::assume(slope.is_finite());

        // The clip projection produces coordinates on this grid.
        let grid = y * 16_777_216.0;
        kani::assume(f64::from(grid) == trunc(grid).unwrap() as f64);
        let row = iceil(y).unwrap();
        kani::assume(row == 0);
        if y > 0.0 {
            assert_eq!(grid, 1.0);
        } else {
            let offset = raster_long(row).unwrap() - y;
            let (column, _) = Edge::anchor(offset * slope + x).unwrap();
            assert!((0..=w + 1).contains(&column));
        }
    }

    #[kani::proof]
    fn first_ramp_row_extrapolated_columns_fit_the_surface_width_bound() {
        let width = 1 + i64::from(kani::any::<u8>());
        let width_f = raster_long(width).unwrap();
        let x = f32::from_bits(kani::any());
        let dx = f32::from_bits(kani::any());
        let dy = f32::from_bits(kani::any());
        let grid_step = 1.0 / 16_777_216.0;
        kani::assume((0.0..=width_f).contains(&x) && dx.abs() <= width_f);
        kani::assume((grid_step..=256.0).contains(&dy));

        let slope = if kani::any::<bool>() { x87_div(dx, dy) } else { dx / dy };
        let (column, _) = Edge::anchor(-grid_step * slope + x).unwrap();
        assert!((-width..=2 * width + 1).contains(&column));
    }

    #[kani::proof]
    fn ramp_tiny_operands_keep_displacement_within_anchor_error() {
        let slope: f32 = kani::any();
        let offset: f32 = kani::any();
        kani::assume(slope.abs() <= 4_294_967_296.0);
        kani::assume((0.0..=256.0).contains(&offset));
        kani::assume(slope.abs() < f32::MIN_POSITIVE || offset < f32::MIN_POSITIVE);
        let displacement = offset * slope;
        assert!(displacement.abs() <= 1.0 / 4096.0);
    }

    #[kani::proof]
    fn ramp_product_rounding_preserves_anchor_slack() {
        let dx: f32 = kani::any();
        let exact: f64 = kani::any();
        let epsilon = 1.0f32 / 4096.0;
        kani::assume(dx.abs() <= 256.0);
        kani::assume(exact.abs() <= f64::from(dx.abs()) + f64::from(epsilon / 2.0));
        kani::assume(exact == 0.0 || dx.is_sign_negative() == exact.is_sign_negative());
        let partial = exact as f32;
        assert!((dx.min(0.0) - epsilon..=dx.max(0.0) + epsilon).contains(&partial));
    }

    #[kani::proof]
    fn bounded_exact_ramp_displacement_preserves_initial_column() {
        let width = 1 + i64::from(kani::any::<u8>());
        let max_x = raster_long(width).unwrap();
        let start_x: f32 = kani::any();
        let end_x: f32 = kani::any();
        let exact: f64 = kani::any();
        let slack = 1.0f64 / 8192.0;
        kani::assume((0.0..=max_x).contains(&start_x) && (0.0..=max_x).contains(&end_x));

        let dx = end_x - start_x;
        kani::assume(exact.abs() <= f64::from(dx.abs()) + slack);
        kani::assume(exact == 0.0 || dx.is_sign_negative() == exact.is_sign_negative());
        let (column, _) = Edge::anchor(start_x + exact as f32).unwrap();
        assert!((0..=width + 1).contains(&column));
    }

    #[kani::proof]
    fn bounded_ramp_displacement_preserves_neighboring_anchor() {
        let width = 1 + i64::from(kani::any::<u8>());
        let max_x = raster_long(width).unwrap();
        let start_x = f32::from_bits(kani::any());
        let end_x = f32::from_bits(kani::any());
        let displacement = f32::from_bits(kani::any());
        kani::assume((0.0..=max_x).contains(&start_x) && (0.0..=max_x).contains(&end_x));

        let dx = end_x - start_x;
        // Treat the interpolation error as a premise. This checks the
        // rounding and column conversion performed by the actual anchor.
        let error = 1.0 / 4096.0;
        kani::assume((dx.min(0.0) - error..=dx.max(0.0) + error).contains(&displacement));
        let (column, _) = Edge::anchor(start_x + displacement).unwrap();
        assert!((0..=width + 1).contains(&column));
    }

    #[kani::proof]
    fn active_ramp_edge_has_a_bounded_first_column() {
        let x = f32::from_bits(kani::any());
        let dx = f32::from_bits(kani::any());
        let dy = f32::from_bits(kani::any());
        let offset = f32::from_bits(kani::any());
        kani::assume((0.0..=256.0).contains(&x));
        kani::assume(dx.abs() <= 256.0);
        kani::assume((1.0 / 16_777_216.0..=256.0).contains(&dy));
        kani::assume(offset.abs() <= dy * 2.0);
        let slope = if kani::any::<bool>() { x87_div(dx, dy) } else { dx / dy };
        assert!(slope.abs() <= 4_294_967_296.0);
        assert!(trunc(slope).is_some());
        let column = offset * slope + x;
        assert!(column.abs() <= 1_073_741_824.0);
    }

    #[kani::proof]
    fn active_rgb_edge_has_a_bounded_first_column() {
        let x = f32::from_bits(kani::any());
        let dx = f32::from_bits(kani::any());
        let dy = f32::from_bits(kani::any());
        let offset = f32::from_bits(kani::any());
        kani::assume(x.abs() <= 134_217_728.0);
        kani::assume(dx.abs() <= 268_435_456.0);
        kani::assume((0.0625..=268_435_456.0).contains(&dy));
        kani::assume((0.0..=dy).contains(&offset));
        let use_x87 = kani::any::<bool>();
        let slope = if use_x87 { x87_div(dx, dy) } else { dx / dy };
        let column = offset * slope + x;
        assert!(column.abs() <= 1_073_741_824.0);
        assert!(trunc(slope).is_some());
    }

    #[kani::proof]
    fn long_edge_slope_fits_its_fraction_accumulator() {
        let slope = f32::from_bits(kani::any());
        kani::assume(trunc(slope).and_then(raster_long).is_some());
        let edge = Edge::new(0.0, slope, true).unwrap();
        let fraction = i32::from_ne_bytes(edge.fstep.to_ne_bytes());
        if fraction != 0 {
            assert_eq!(edge.cstep - edge.istep, if fraction < 0 { -1 } else { 1 });
        }
    }

    #[kani::proof]
    fn rgb_unclipped_vertex_columns_bound_horizontal_coordinates() {
        let w = 1 + i64::from(kani::any::<u8>());
        let x = raster_long(i64::from(kani::any::<i32>())).unwrap() / 16.0;
        let column = iceil(x).unwrap();
        kani::assume((0..=w).contains(&column));
        assert!(x >= -0.9375);
        if w == 1 {
            assert!(x <= 1.0);
        } else {
            assert!(x <= raster_long(w).unwrap() - 0.0625);
        }
    }

    #[kani::proof]
    fn rgb_active_scan_rows_stay_between_edge_endpoints() {
        let y0 = raster_long(i64::from(kani::any::<i32>())).unwrap() / 16.0;
        let y1 = raster_long(i64::from(kani::any::<i32>())).unwrap() / 16.0;
        let height = 1 + i64::from(kani::any::<u8>());
        let row = i64::from(kani::any::<u8>());
        let first = iceil(y0).unwrap().max(0);
        let end = iceil(y1).unwrap().min(height);
        kani::assume((first..end).contains(&row));
        assert!(y0 <= raster_long(first).unwrap());
        assert!(raster_long(row).unwrap() <= y1);
    }

    #[kani::proof]
    fn rgb_unclipped_horizontal_differences_are_exact() {
        let start = kani::any::<i16>();
        let end = kani::any::<i16>();
        kani::assume((-15..=4096).contains(&start) && (-15..=4096).contains(&end));
        let x0 = f32::from(start) / 16.0;
        let x1 = f32::from(end) / 16.0;
        assert_eq!(f64::from(x1 - x0), f64::from(x1) - f64::from(x0));
    }

    #[kani::proof]
    fn small_scan_anchors_bound_the_fixed_point_position() {
        let x = f32::from_bits(kani::any());
        kani::assume((-1.0..=257.0).contains(&x));
        let (column, err) = Edge::anchor(x).unwrap();
        let fixed = column as f64 + f64::from(err) / 2_147_483_648.0;
        let exact = f64::from(x);
        // The SSE fraction calculation can round before conversion to 31 bits.
        let roundoff = 1.0 / 2_097_152.0;
        assert!(fixed >= exact - roundoff);
        assert!(fixed <= exact + 2.0 + roundoff);
        if x <= 1.0 + 1.0 / 64.0 {
            assert!(fixed <= exact + 1.0 + roundoff);
        }
        if x > -1.0 {
            assert!(column >= 0);
        }
    }

    #[kani::proof]
    fn small_scan_steps_preserve_the_slope_to_one_fractional_unit() {
        let slope = f32::from_bits(kani::any());
        // At most 257 pixels across, with at least a sixteenth of a pixel in Y.
        kani::assume(slope.abs() <= 257.0 * 16.0);
        let edge = Edge::new(0.0, slope, true).unwrap();
        let fraction = i32::from_ne_bytes(edge.fstep.to_ne_bytes());
        let step = edge.istep as f64 + f64::from(fraction) / 2_147_483_648.0;
        assert!((step - f64::from(slope)).abs() <= 1.0 / 2_147_483_648.0);
    }

    #[kani::proof]
    fn unclipped_neighbor_columns_bound_emitted_pixels() {
        let w = 1 + i64::from(kani::any::<u8>());
        let first_row = kani::any::<bool>();
        let left = if first_row { 0 } else { -1 };
        let long = kani::any::<i64>();
        let short = kani::any::<i64>();
        kani::assume((left..=w + 1).contains(&long) && (left..=w + 1).contains(&short));
        let reversed = kani::any::<bool>();
        let bias = i64::from(reversed);
        let start = long.wrapping_sub(bias);
        let n = super::row_span_len(start, short.wrapping_sub(bias), reversed);
        if n > 0 {
            let i = kani::any::<i64>();
            kani::assume((0..n).contains(&i));
            let dir = if reversed { -1i64 } else { 1 };
            let x = start.wrapping_add(dir.wrapping_mul(i));
            assert!((left..=w).contains(&x));
        }
    }

    #[kani::proof]
    fn advancing_edge_columns_stay_in_the_walk_range() {
        let row = i64::from(kani::any::<u8>());
        let x = kani::any::<i64>();
        let istep = kani::any::<i64>();
        let fraction = kani::any::<i32>();
        let cstep = istep.wrapping_add(if fraction < 0 { -1 } else { 1 });

        // Initial columns include the right-to-left bias. Each step of an
        // advancing edge is bounded by the slope's integer part and one carry.
        let max_step = (1i64 << 30) + 1;
        let bound = (1i64 << 30) + 2 + row * max_step;
        kani::assume(istep.unsigned_abs() <= 1 << 30 && x.unsigned_abs() <= bound as u64);
        let mut edge = Edge {
            x,
            istep,
            cstep,
            err: kani::any::<u32>() & 0x7fff_ffff,
            fstep: u32::from_ne_bytes(fraction.to_ne_bytes()),
        };

        // The carry implements a signed fixed-point step, preserving a
        // 31-bit fractional accumulator after either direction of carry.
        let fixed = |e: Edge| i128::from(e.x) * (1 << 31) + i128::from(e.err);
        let old = fixed(edge);
        edge.step();
        assert!(edge.err < 1 << 31);
        assert_eq!(fixed(edge), old + i128::from(istep) * (1 << 31) + i128::from(fraction));
        assert!(edge.x.unsigned_abs() <= (bound + max_step) as u64);
        assert!(edge.x.unsigned_abs() <= 1 << 40);
    }

    #[kani::proof]
    fn clipped_triangle_chunks_stay_in_the_target() {
        let long = kani::any::<i64>();
        let short = kani::any::<i64>();
        let column = 1 + i64::from(kani::any::<u8>());
        let clip = super::Clip { l: 0, t: 0, r: column, b: 1 };
        let reversed = kani::any::<bool>();
        kani::assume(long.unsigned_abs() <= 1 << 40 && short.unsigned_abs() <= 1 << 40);
        let (start, n) = super::clipped_row_span(long, short, clip, reversed);
        if n > 0 {
            let done = kani::any::<i64>();
            kani::assume((0..n).contains(&done));
            let limit = if kani::any() { 1 } else { 256 };
            let len = n.wrapping_sub(done).min(limit);
            let i = kani::any::<i64>();
            kani::assume((0..len).contains(&i));
            let dir = if reversed { -1i64 } else { 1 };
            let x = start.wrapping_add(dir.wrapping_mul(done.wrapping_add(i)));
            assert!((0..column).contains(&x));
        }
    }

    #[kani::proof]
    fn crossing_the_clip_side_keeps_the_plane_offset_in_long() {
        let x = kani::any::<i64>();
        let step = kani::any::<i64>();
        let side = i64::from(kani::any::<u8>());
        let reversed = kani::any::<bool>();
        // Even 256 steps at the full advancing-edge bound fit this column range.
        kani::assume(x.unsigned_abs() <= 1 << 40);
        kani::assume(step.unsigned_abs() <= (1 << 30) + 1);
        let old = clip_excess(x, side, reversed);
        let next = clip_excess(x + step, side, reversed);
        if (old > 0) != (next > 0) {
            assert!(next.unsigned_abs() <= step.unsigned_abs());
            assert!(raster_long(next).is_some());
            assert!(raster_long(-next).is_some());
        }
    }
}
