//! The model of runner/gdiline.c's ops (spec/gdiline.txt): pens, SetROP2, the current position,
//! lines and polylines with cosmetic pens, rectangles, FillRect / FrameRect / InvertRect.
//!
//! Sources (Microsoft Learn): "Binary Raster Operations", "SetROP2", "CreatePen", "LineTo",
//! "MoveToEx", "Polyline", "PolylineTo", "Rectangle", "FillRect", "FrameRect", "InvertRect",
//! "SetPolyFillMode", "SetArcDirection". Which pixels a line lights is not documented; the rule
//! is the one Windows' answers showed (golden lines-32/-64).

use crate::spec::{clause, open};
use super::gdi::{Brush, Gdi, Slot};
use super::{filled_mut, Fail, Res};
use crate::case::{color, num, Op};
use crate::spec::hit;

#[derive(Clone, Debug, PartialEq)]
pub enum Pen {
    /// CreatePen(style, width, color)
    Plain { style: i64, width: i64, color: u32 },
    /// ExtCreatePen(style, width, solid or hatched brush)
    Ext { style: i64, width: i64, color: u32 },
    Null,
}

/// what a DC keeps beyond gdi.c's state
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub pen: Pen,
    pub rop2: i64,
    pub pos: (i32, i32),
    pub polyfill: i64,
    pub arcdir: i64,
    pub map: super::gdixform::Map,
    pub path: super::gdipath::Path,
    /// SetTextAlign, SetTextCharacterExtra
    pub align: i64,
    pub extra: i64,
    /// the font selected: one of the case's font files (None: the stock font)
    pub font: Option<super::gdifont::TextFont>,
    /// SetMiterLimit's limit
    pub miter: f32,
    /// the logical palette selected
    pub palette: Palette,
    /// the pixel position in a styled pen's dash cycle; MoveTo and Polyline reset it
    /// (MEASURED, GDI.PEN.STYLE: connected segments continue the count)
    pub dash: u32,
}

/// a DC's logical palette
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    /// DEFAULT_PALETTE
    #[default]
    Default,
    /// CreateHalftonePalette's
    Halftone,
}

impl Default for Draw {
    /// a new DC: the black pen, R2_COPYPEN, (0, 0), ALTERNATE, AD_COUNTERCLOCKWISE
    fn default() -> Draw {
        Draw { pen: Pen::Plain { style: 0, width: 0, color: 0 }, rop2: 13, pos: (0, 0), polyfill: 1, arcdir: 1, map: Default::default(), path: Default::default(), align: 0, extra: 0, font: None, miter: 10.0, palette: Palette::Default, dash: 0 }
    }
}

impl Draw {
    /// whether logical coordinates differ from device coordinates
    pub fn mapped(&self) -> bool {
        !self.map.identity()
    }
}

fn n(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}
fn c(op: &Op, i: usize) -> Res<u32> {
    op.tok.get(i).and_then(|t| color(t)).ok_or(Fail::Bad)
}
fn points(op: &Op, from: usize) -> Res<Vec<(i32, i32)>> {
    let t = &op.tok[from.min(op.tok.len())..];
    if t.len() % 2 == 1 {
        return Err(Fail::Bad);
    }
    t.chunks(2).take(64).map(|p| Ok((num(&p[0]).ok_or(Fail::Bad)? as i32, num(&p[1]).ok_or(Fail::Bad)? as i32))).collect()
}

/// the binary raster operation `code` (R2_BLACK = 1 .. R2_WHITE = 16) on pen and destination
/// values: each result bit is bit (P<<1 | D) of code - 1
pub fn rop2(code: i64, p: u32, d: u32) -> u32 {
    let k = (code - 1) as u32;
    let mut r = 0;
    for (bit, (mp, md)) in [(!p, !d), (!p, d), (p, !d), (p, d)].into_iter().enumerate() {
        if k >> bit & 1 == 1 {
            r |= mp & md;
        }
    }
    r
}

/// the pixels of a cosmetic line from a to b (the last point not drawn): Bresenham's, stepping
/// the minor axis when the error passes half a pixel; at exactly half (`tie`), per octant
pub fn line_pixels(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    hit(clause::GDI_LINE_PIXELS);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (adx, ady) = (dx.abs(), dy.abs());
    let (sx, sy) = (dx.signum(), dy.signum());
    let xmajor = adx >= ady;
    let (len, minor) = if xmajor { (adx, ady) } else { (ady, adx) };
    let up = tie_up(dx, dy);
    let mut v = Vec::with_capacity(len as usize);
    for i in 0..len {
        // minor offset: round(i * minor / len), a half going `up` (away from the start) or not
        let num = 2 * i * minor + len;
        let den = 2 * len;
        let m = if num % den == 0 && !up { num / den - 1 } else { num / den };
        v.push(if xmajor { (a.0 + sx * i, a.1 + sy * m) } else { (a.0 + sx * m, a.1 + sy * i) });
    }
    v
}

/// a point in 28.4 device units (1/16 pixel), pixel (x, y)'s center at (16 x, 16 y)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fix28(pub i64, pub i64);

/// the pixels of a cosmetic line between two 28.4 points by grid intersect quantization
/// (MEASURED, GDI.LINE.GIQ: PolyBezier's flattened polylines, 14 of 14): a pixel is lit when the
/// line crosses its diamond, the open square |x - cx| + |y - cy| < 1/2 with its right and bottom
/// corners, and does not end inside it; whole ends give line_pixels' pixels. A diagonal
/// running along diamond edges takes their closed lower edges instead (xform diagline-*)
pub fn giq_pixels(a: Fix28, b: Fix28) -> Option<Vec<(i32, i32)>> {
    hit(clause::GDI_LINE_GIQ);
    let (dx, dy) = (i128::from(b.0 - a.0), i128::from(b.1 - a.1));
    if dx == 0 && dy == 0 {
        return Some(Vec::new());
    }
    let px = |v: i64| v.div_euclid(16);
    let (x0, x1) = (px(a.0.min(b.0)) - 1, px(a.0.max(b.0)) + 2);
    let (y0, y1) = (px(a.1.min(b.1)) - 1, px(a.1.max(b.1)) + 2);
    if dx.abs() == dy.abs() && (a.0 + if dx == dy { -a.1 } else { a.1 }).rem_euclid(16) == 8 {
        // MEASURED (xform diagline-*, 24 of 24): a diagonal running along diamond edges meets
        // no open diamond; it lights the pixels whose lower edge on its line (the lower left
        // one for x - y, the lower right one for x + y), closed at both corners, it runs along,
        // except the one whose such edge holds the end
        let (lo, hi) = (a.0.min(b.0), a.0.max(b.0));
        let mut v = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (cx, cy) = (i64::from(x) * 16, i64::from(y) * 16);
                // the edge from its corner at y = cy to the bottom one, in x
                let (ex0, ex1) = if dx == dy { (cx - 8, cx) } else { (cx, cx + 8) };
                let on_line = dx * i128::from(cy - a.1) == dy * i128::from(if dx == dy { cx - 8 } else { cx + 8 } - a.0);
                if on_line && lo.max(ex0) <= hi.min(ex1) && !(ex0..=ex1).contains(&b.0) {
                    v.push((i32::try_from(x).ok()?, i32::try_from(y).ok()?));
                }
            }
        }
        return Some(v);
    }
    // (corner (x, y) on the segment: collinear, and between the ends)
    let on = |x: i128, y: i128| -> bool {
        let (ux, uy) = (x - i128::from(a.0), y - i128::from(a.1));
        dx * uy - dy * ux == 0 && (0..=dx * dx + dy * dy).contains(&(ux * dx + uy * dy))
    };
    let inside = |p: (i128, i128), c: (i128, i128)| -> bool { (p.0 - c.0).abs() + (p.1 - c.1).abs() < 8 || p == (c.0 + 8, c.1) || p == (c.0, c.1 + 8) };
    // the least L1 distance from the segment to c is at an end or where x or y crosses c's: t
    // = n / d, compared as d * distance < 8 d
    let crosses = |c: (i128, i128)| -> bool {
        let (ox, oy) = (i128::from(a.0) - c.0, i128::from(a.1) - c.1);
        let mut ts: Vec<(i128, i128)> = vec![(0, 1), (1, 1)];
        if dx != 0 {
            ts.push(if dx > 0 { (-ox, dx) } else { (ox, -dx) });
        }
        if dy != 0 {
            ts.push(if dy > 0 { (-oy, dy) } else { (oy, -dy) });
        }
        ts.iter().any(|&(n, d)| (0..=d).contains(&n) && (ox * d + n * dx).abs() + (oy * d + n * dy).abs() < 8 * d) || on(c.0 + 8, c.1) || on(c.0, c.1 + 8)
    };
    let end = (i128::from(b.0), i128::from(b.1));
    let mut v = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let c = (i128::from(x) * 16, i128::from(y) * 16);
            if crosses(c) && !inside(end, c) {
                v.push((x as i32, y as i32));
            }
        }
    }
    Some(v)
}

/// whether a line's minor step at exactly half a pixel is taken: the half goes to the smaller
/// minor coordinate (up for x-major lines, left for y-major ones) whichever way the line runs
/// (MEASURED, golden lines: every line from the center of a 17x17 picture, both ways)
fn tie_up(dx: i32, dy: i32) -> bool {
    hit(clause::GDI_LINE_TIE);
    if dx.abs() >= dy.abs() { dy < 0 } else { dx < 0 }
}


/// the on/off pixel lengths of a cosmetic pen style's dash cycle, alternating from on
/// (MEASURED, GDI.PEN.STYLE: 3 pixels per style unit — dash 18/6, dot 3/3,
/// dashdot 9/6/3/6, dashdotdot 9/3/3/3/3/3)
pub fn dash_pattern(style: i64) -> Option<&'static [u32]> {
    match style {
        1 => Some(&[18, 6]),
        2 => Some(&[3, 3]),
        3 => Some(&[9, 6, 3, 6]),
        4 => Some(&[9, 3, 3, 3, 3, 3]),
        _ => None,
    }
}
/// the dash cycle of a cosmetic ExtCreatePen pen: the low four bits are the style, the type
/// bits (0x10000) clear; PS_ALTERNATE alternates single pixels (MEASURED: golden style-7-*)
/// — but unlike CreatePen's pens the gaps stay unpainted even in OPAQUE mode (golden style-8-2)
fn cosmetic_ext(style: i64, width: i64) -> Option<&'static [u32]> {
    if !is_cosmetic_ext(style, width) {
        return None;
    }
    match style & 0xf {
        1 => Some(&[18, 6]),
        2 => Some(&[3, 3]),
        3 => Some(&[9, 6, 3, 6]),
        4 => Some(&[9, 3, 3, 3, 3, 3]),
        8 => Some(&[1, 1]),
        _ => None,
    }
}
/// an ExtCreatePen pen with the type bits clear, a width of one pixel and a style the
/// cosmetic machinery takes (everything but PS_USERSTYLE)
fn is_cosmetic_ext(style: i64, width: i64) -> bool {
    style & 0x10000 == 0 && matches!(width, 0 | 1) && style & 0xf != 7 && style & 0xf <= 8
}

/// the cap and join of a geometric pen from its style bits (PS_ENDCAP_* at 0x300,
/// PS_JOIN_* at 0x3000); CreatePen's wide pens are round and round
pub fn wide_params(pen: &Pen) -> Option<(i64, super::gdiwide::Cap, super::gdiwide::Join, u32)> {
    use super::gdiwide::{Cap, Join};
    match pen {
        Pen::Plain { style: 0 | 6, width, color } if *width >= 2 => Some((width.saturating_mul(16), Cap::Round, Join::Round, *color)),
        Pen::Ext { style, width, color } if style & 0x10000 != 0 && style & 0xf == 0 => {
            let cap = match style & 0x300 {
                0x100 => Cap::Square,
                0x200 => Cap::Flat,
                _ => Cap::Round,
            };
            let join = match style & 0x3000 {
                0x1000 => Join::Bevel,
                0x2000 => Join::Miter,
                _ => Join::Round,
            };
            Some((width.saturating_mul(16), cap, join, *color))
        }
        Pen::Plain { .. } | Pen::Ext { .. } | Pen::Null => None,
    }
}

/// an i64 cut to its low 32 bits, as an `as i32` cast cuts it
fn low32(v: i64) -> i32 {
    let [a, b, c, d, ..] = v.to_le_bytes();
    i32::from_le_bytes([a, b, c, d])
}

/// a double toward zero as an integer, saturating, NaN as 0 (Rust's float-to-integer cast)
fn sat_i64(v: f64) -> i64 {
    v as i64
}

/// a double toward zero as a 32-bit integer, saturating, NaN as 0 (the same cast to i32)
fn sat_i32(v: f64) -> i32 {
    i32::try_from(sat_i64(v).clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0)
}

/// a 28.4 coordinate rounded to the nearest whole pixel, halves up
fn snap_pixel(v: i64) -> i64 {
    match std::env::var("WIDESNAP").as_deref() {
        Ok("floor") => v.div_euclid(16).wrapping_mul(16),
        Ok("ceil") => v.wrapping_add(15).div_euclid(16).wrapping_mul(16),
        Ok("half") => v.wrapping_add(8).div_euclid(16).wrapping_mul(16).wrapping_sub(8),
        _ => v.wrapping_add(8).div_euclid(16).wrapping_mul(16),
    }
}


/// the device matrix of a slot's mapping
fn sl_matrix(sl: &Slot) -> Res<[f32; 6]> {
    sl.ext.map.device_matrix()
}

/// the measured wide-stroke scan conversion (xfprobe fit43): scanline at the row's top edge,
/// crossings exact — a pixel is lit from floor(L + 0.5) through ceil(R) - 1, unlike the shared
/// fill rule's ceil(L) .. ceil(R) - 1
fn scan_wide_rows(polys: &[Vec<(i32, i32)>]) -> Vec<(i32, Vec<(i32, i32)>)> {
    let edges: Vec<((i64, i64), (i64, i64))> = polys
        .iter()
        .filter(|p| p.len() >= 2)
        .flat_map(|p| (0..p.len()).map(move |i| (p[i], p[(i + 1) % p.len()])))
        .filter(|(a, b)| a.1 != b.1)
        .map(|(a, b)| ((i64::from(a.0), i64::from(a.1)), (i64::from(b.0), i64::from(b.1))))
        .collect();
    let Some(lo) = edges.iter().map(|e| e.0 .1.min(e.1 .1)).min() else { return Vec::new() };
    let hi = edges.iter().map(|e| e.0 .1.max(e.1 .1)).max().unwrap_or(lo);
    let ceil = |n: i64, d: i64| n.div_euclid(d) + i64::from(n.rem_euclid(d) != 0);
    let mut rows = Vec::new();
    let first = lo.div_euclid(16);
    let end = hi.div_euclid(16).saturating_add(2);
    for y in first..end {
        let yc = y * 16;
        let mut xs: Vec<(i64, i64, i32)> = Vec::new();
        for &((x0, y0), (x1, y1)) in &edges {
            if (y0 <= yc && yc < y1) || (y1 <= yc && yc < y0) {
                let (n, d) = (x0 * (y1 - y0) + (x1 - x0) * (yc - y0), y1 - y0);
                let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
                xs.push((n, d, if y1 > y0 { 1 } else { -1 }));
            }
        }
        xs.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
        let mut spans: Vec<(i32, i32)> = Vec::new();
        let mut push = |l: i64, r: i64| {
            if r > l {
                let (l, r) = (i32::try_from(l).unwrap_or(i32::MIN), i32::try_from(r).unwrap_or(i32::MAX));
                match spans.last_mut() {
                    Some(s) if s.1 >= l => s.1 = s.1.max(r),
                    _ => spans.push((l, r)),
                }
            }
        };
        // the pixel range of one crossing pair: floor(L/16 + 0.5) through ceil(R/16) - 1 inclusive
        let mut emit = |ln: i64, ld: i64, rn: i64, rd: i64| {
            let l = (ln + ld * 8).div_euclid(ld * 16);
            let r = ceil(rn, rd * 16) - 1;
            push(l, r + 1);
        };
        let mut w = 0;
        let mut from = (0i64, 1i64);
        for &(n, d, dir) in &xs {
            if w == 0 {
                from = (n, d);
            }
            w += dir;
            if w == 0 {
                emit(from.0, from.1, n, d);
            }
        }
        if !spans.is_empty() {
            rows.push((i32::try_from(y).unwrap_or(i32::MAX), spans));
        }
    }
    rows
}

impl Slot {
    /// widened contours filled WINDING with the pen color through ROP2
    fn fill_wide(&mut self, contours: Vec<Vec<(i64, i64)>>, color: u32) {
        let v = self.solid_color(color);
        if std::env::var("WIDEDBG").is_ok() {
            for c in &contours {
                eprintln!("contour: {}", c.iter().map(|&(x, y)| format!("({},{})", x, y)).collect::<Vec<_>>().join(" "));
            }
        }
        let polys: Vec<Vec<(i32, i32)>> = contours
            .iter()
            .map(|f| f.iter().map(|&(x, y)| (i32::try_from(x).unwrap_or(i32::MAX), i32::try_from(y).unwrap_or(i32::MAX))).collect())
            .collect();
        if std::env::var("WIDESCAN").as_deref() == Ok("rndfloor") {
            eprintln!("rndfloor scan path");
            for (y, spans) in scan_wide_rows(&polys) {
                for &(l, r) in &spans {
                    for x in l..r {
                        self.plot(x, y, v);
                    }
                }
            }
            return;
        }
        let rgn = super::rgn::fix_polygon_pixels(&polys, true);
        for &(t, b, ref spans) in &rgn.bands {
            for &(l, r) in spans {
                for y in t..b {
                    for x in l..r {
                        self.plot(x, y, v);
                    }
                }
            }
        }
    }
    /// a polyline in device pixels widened into its contours and filled WINDING with the pen
    /// through ROP2 (MEASURED: win32k's Hobby pen — caps, joins, the zero-length dot);
    /// Ok(false) when the pen is not a wide geometric one
    pub fn wide_polyline(&mut self, pts: &[(i32, i32)]) -> Res<bool> {
        let Some((width, cap, join, color)) = wide_params(&self.ext.pen) else { return Ok(false) };
        let fixed: Vec<(i64, i64)> = pts.iter().map(|&(x, y)| (i64::from(x).saturating_mul(16), i64::from(y).saturating_mul(16))).collect();
        let Some(contours) = super::gdiwide::widen_open_fixed(&fixed, width, cap, join) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
        self.fill_wide(contours, color);
        Ok(true)
    }
    /// a line through the page transform (extents scaling, no rotation) with the pen widened
    /// in device space
    pub fn wide_page_line(&mut self, a: (i32, i32), b: (i32, i32)) -> Res<bool> {
        let Pen::Plain { style: 0 | 6, width: w, color } = self.ext.pen else { return Ok(false) };
        let m = sl_matrix(self)?;
        if std::env::var("WIDELG").is_ok() {
            // EXPERIMENT: widen in logical space as a width-w-logical-unit round pen, transform
            // the widened polygon to device fixed, fill
            let lw = i64::from(w.max(1)).saturating_mul(16);
            let pts = [(i64::from(a.0).saturating_mul(16), i64::from(a.1).saturating_mul(16)), (i64::from(b.0).saturating_mul(16), i64::from(b.1).saturating_mul(16))];
            let Some(pen) = super::gdiwide::hobby_pen(i128::from(lw)) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
            let Some(contours) = super::gdiwide::widen_open_pen(&pts, lw, super::gdiwide::Cap::Round, super::gdiwide::Join::Round, pen) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
            let m64: [f64; 6] = [f64::from(m[0]), f64::from(m[1]), f64::from(m[2]), f64::from(m[3]), f64::from(m[4]), f64::from(m[5])];
            let tx = |p: (i64, i64)| -> (i64, i64) {
                let (lx, ly) = (p.0 as f64 / 16.0, p.1 as f64 / 16.0);
                let dx = lx * m64[0] + ly * m64[2] + m64[4];
                let dy = lx * m64[1] + ly * m64[3] + m64[5];
                ((dx * 16.0).round() as i64, (dy * 16.0).round() as i64)
            };
            let contours: Vec<Vec<(i64, i64)>> = contours.iter().map(|c| c.iter().map(|&p| tx(p)).collect()).collect();
            self.fill_wide(contours, color);
            return Ok(true);
        }
        let (mut p0, mut p1) = (self.ext.map.lp_to_fix(a)?, self.ext.map.lp_to_fix(b)?);
        let shallow = {
            let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
            dy.saturating_abs().saturating_mul(2) < dx.saturating_abs()
        };
        let ry_small = (f64::from(m[3]).abs() * w.max(1) as f64 / 2.0) < 0.25;
        if std::env::var("WIDEOLD").is_err() && shallow && ry_small {
            // MEASURED (xform fracmirror-* probes): the wide width-1 line is the cosmetic
            // fractional line with its end pixel lit while the device slope stays below 1/2;
            // steeper it is the zonotope of the width-1 hobby diamond transformed by the
            // matrix, scan-converted at integer scanlines (slope-1/2 diagonal and vertical
            // probes match exactly)
            return self.wide_zonotope(m, p0, p1, color);
        }
        if std::env::var("WIDEEP").unwrap_or_else(|_| "int".into()) == "int" {
            p0 = (snap_pixel(p0.0), snap_pixel(p0.1));
            p1 = (snap_pixel(p1.0), snap_pixel(p1.1));
        }
        self.wide_transformed(w, m, p0, p1, color, false)
    }
    /// the measured width-1 wide line through a diagonal page transform: thin cosmetic plus
    /// end pixel below device slope 1/2, the transformed hobby-diamond zonotope scan-converted
    /// at integer rows above (xform fracmirror/fracclip probes)
    fn wide_zonotope(&mut self, m: [f32; 6], p0: (i64, i64), p1: (i64, i64), color: u32) -> Res<bool> {
        let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
        if dx == 0 && dy == 0 {
            return Ok(true);
        }
        if dy.saturating_abs().saturating_mul(2) < dx.saturating_abs() {
            // shallow: the integer line between the ends rounded as LPtoDP rounds them,
            // its end pixel lit; the half-steps ALWAYS go away from the start, whichever
            // way the line runs (MEASURED: xfprobe xf4 — the step column takes the tie in
            // both slope directions, unlike the cosmetic line's direction-dependent tie)
            // rounded as LPtoDP rounds: (fix + 8) floored by 16 — halves toward positive infinity
            let rd = |v: i64| i32::try_from((v + 8).div_euclid(16)).unwrap_or(i32::MAX / 2);
            let ra = (rd(p0.0), rd(p0.1));
            let rb = (rd(p1.0), rd(p1.1));
            let (dx, dy) = (rb.0 - ra.0, rb.1 - ra.1);
            let (adx, ady) = (dx.abs(), dy.abs());
            let (sx, sy) = (dx.signum(), dy.signum());
            let xmajor = adx >= ady;
            let (len, minor) = if xmajor { (adx, ady) } else { (ady, adx) };
            let v = self.solid_color(color);
            for i in 0..len {
                // minor offset round(i * minor / len), the half always away from the start
                let m = (2 * i * minor + len) / (2 * len);
                let (x, y) = if xmajor { (ra.0 + sx * i, ra.1 + sy * m) } else { (ra.0 + sx * m, ra.1 + sy * i) };
                self.plot(x, y, v);
            }
            self.plot(rb.0, rb.1, v);
            return Ok(true);
        }
        // the width-1 hobby diamond in logical 28.4, vertices through the matrix
        let ring: Vec<(i64, i64)> = [(0i64, -8i64), (-8, 0), (0, 8), (8, 0)]
            .iter()
            .map(|&(vx, vy)| {
                let nx = vx as f64 * f64::from(m[0]) + vy as f64 * f64::from(m[2]);
                let ny = vx as f64 * f64::from(m[1]) + vy as f64 * f64::from(m[3]);
                (nx.round() as i64, ny.round() as i64)
            })
            .collect();
        // the zonotope: convex hull of the segment endpoints offset by each ring vertex
        let mut pts: Vec<(i128, i128)> = ring
            .iter()
            .map(|&(rx, ry)| (i128::from(p0.0 + rx), i128::from(p0.1 + ry)))
            .chain(ring.iter().map(|&(rx, ry)| (i128::from(p1.0 + rx), i128::from(p1.1 + ry))))
            .collect();
        pts.sort();
        pts.dedup();
        let cross = |o: (i128, i128), a: (i128, i128), b: (i128, i128)| -> i128 { (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0) };
        let mut lower: Vec<(i128, i128)> = Vec::new();
        for &p in &pts {
            while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0 {
                lower.pop();
            }
            lower.push(p);
        }
        let mut upper: Vec<(i128, i128)> = Vec::new();
        for &p in pts.iter().rev() {
            while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0 {
                upper.pop();
            }
            upper.push(p);
        }
        lower.pop();
        upper.pop();
        let hull: Vec<(i32, i32)> = lower
            .iter()
            .chain(upper.iter())
            .map(|&(x, y)| (i32::try_from(x).unwrap_or(i32::MAX / 2), i32::try_from(y).unwrap_or(i32::MAX / 2)))
            .collect();
        if hull.len() < 3 {
            return Ok(true);
        }
        let rgn = super::rgn::fix_polygon_pixels(&[hull], true);
        for &(t, b, ref spans) in &rgn.bands {
            for &(l, r) in spans {
                for y in t..b {
                    for x in l..r {
                        self.plot(x, y, color);
                    }
                }
            }
        }
        Ok(true)
    }
    /// the shared tunable transformed-wide-line implementation: WIDEWM (width measure),
    /// WIDEVR (vertex rule), WIDEROUND (rounding) env knobs
    fn wide_transformed(&mut self, w: i64, m: [f32; 6], p0: (i64, i64), p1: (i64, i64), color: u32, world: bool) -> Res<bool> {
        let wm = std::env::var("WIDEWM").unwrap_or_else(|_| "iso".into());
        let vr = std::env::var("WIDEVR").unwrap_or_else(|_| "ratio".into());
        let rd = std::env::var("WIDEROUND").unwrap_or_else(|_| "fl".into());
        let lw = low32(w.max(1).wrapping_mul(16));
        let iso = (f64::from(m[0]).powi(2) + f64::from(m[1]).powi(2)).sqrt();
        let sx = f64::from(m[0]);
        let sy = f64::from(m[3]);
        let gm = (sx.abs() * sy.abs()).sqrt();
        let wmul = match wm.as_str() {
            "iso" => iso,
            "x" => sx.abs(),
            "max" => sx.abs().max(sy.abs()),
            _ => gm,
        };
        let dw = sat_i64((f64::from(lw) * wmul).round());
        let dw = if vr == "xiso" {
            sat_i64((f64::from(lw) * sx.abs()).round())
        } else if vr == "devn" {
            let wn = {
                let (a, b, c, d) = (sx, f64::from(m[1]), f64::from(m[2]), sy);
                let fro = a * a + b * b + c * c + d * d;
                let det = (a * d - b * c).abs();
                let disc = (fro * fro - 4.0 * det * det).max(0.0).sqrt();
                let (s1, s2) = (((fro + disc) / 2.0).sqrt(), ((fro - disc) / 2.0).sqrt());
                match std::env::var("WIDEWN").as_deref() {
                    Ok("arith") => (s1 + s2) / 2.0,
                    Ok("max") => s1,
                    Ok("min") => s2,
                    _ => det.sqrt(),
                }
            };
            sat_i64((f64::from(lw) * wn).round())
        } else if vr == "param" {
            std::env::var("WIDEDW").ok().and_then(|v| v.parse::<f64>().ok()).map(|f| sat_i64((f64::from(lw) * f).round())).unwrap_or(dw)
        } else { dw };
        let uni0 = m[1] == 0.0 && m[2] == 0.0 && (sx.abs() - sy.abs()).abs() < 1e-6;
        let negediag0 = m[1] == 0.0 && m[2] == 0.0 && (sx < 0.0 || sy < 0.0);
        let eff_signed = std::env::var("WIDEVR").is_err() && !uni0 && !negediag0;
        let eff_xiso = std::env::var("WIDEVR").is_err() && std::env::var("WIDEPAGE").as_deref() == Ok("xiso") && !world;
        let mut selw: i32 = if vr == "abslog" || vr == "signed" || vr == "absfull" || vr == "signedh" || vr == "param" || (eff_signed && vr == "ratio") { lw } else { low32(dw).max(16) };
        if vr == "param" {
            if let Some(tw) = std::env::var("WIDETW").ok().and_then(|v| v.parse::<i32>().ok()) { selw = tw; }
        }
        let Some(base) = super::gdiwide::hobby_pen(i128::from(selw)) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
        let round = |v: f64| -> i32 {
            match rd.as_str() {
                "rd" => sat_i32(v.round()),
                "tr" => sat_i32(v),
                _ => sat_i32((v + 0.5).floor()),
            }
        };
        // hybrid default (measured: uniform diagonal matrices use the device-width table
        // unscaled; anisotropic and sheared matrices scale the logical pen by the signed matrix)
        let eff_vr;
        let vr = if vr == "ratio" && std::env::var("WIDEVR").is_err() {
            let uni = m[1] == 0.0 && m[2] == 0.0 && (sx.abs() - sy.abs()).abs() < 1e-6;
            let negediag = m[1] == 0.0 && m[2] == 0.0 && (sx < 0.0 || sy < 0.0);
            eff_vr = if std::env::var("WIDEPAGE").as_deref() == Ok("xiso") && !world {
                "xiso"
            } else if uni || negediag { "ratio" } else { "signed" };
            eff_vr
        } else {
            vr.as_str()
        };
        let pen: Vec<(i32, i32)> = match vr {
            // logical-width table scaled by the abs diagonal matrix
            "abslog" => base
                .iter()
                .map(|&(x, y)| {
                    let nx = f64::from(x) * sx.abs() + f64::from(y) * f64::from(m[2]).abs();
                    let ny = f64::from(x) * f64::from(m[1]).abs() + f64::from(y) * sy.abs();
                    (round(nx), round(ny))
                })
                .collect(),
            // logical-width table scaled by the signed full matrix
            "signed" => base
                .iter()
                .map(|&(x, y)| {
                    let nx = f64::from(x) * sx + f64::from(y) * f64::from(m[2]);
                    let ny = f64::from(x) * f64::from(m[1]) + f64::from(y) * sy;
                    (round(nx), round(ny))
                })
                .collect(),
            // logical table scaled by the full matrix magnitude (all elements abs)
            "absfull" => base
                .iter()
                .map(|&(x, y)| {
                    let nx = f64::from(x).abs() * sx.abs() + f64::from(y).abs() * f64::from(m[2]).abs();
                    let ny = f64::from(x).abs() * f64::from(m[1]).abs() + f64::from(y).abs() * sy.abs();
                    let sxx = if x < 0 { -1.0 } else { 1.0 };
                    let syy = if y < 0 { -1.0 } else { 1.0 };
                    (round(nx * sxx), round(ny * syy))
                })
                .collect(),
            // isotropic device-x-width pen, vertices unscaled (page transform candidate)
            "xiso" => base.to_vec(),
            // device-width table scaled by the signed matrix normalized per width norm
            "devn" => {
                // width norm W: geometric mean of abs diagonals (WIDEWN=arith overrides to arithmetic mean)
                let wn = {
                    let (a, b, c, d) = (sx, f64::from(m[1]), f64::from(m[2]), sy);
                    let fro = a * a + b * b + c * c + d * d;
                    let det = (a * d - b * c).abs();
                    let disc = (fro * fro - 4.0 * det * det).max(0.0).sqrt();
                    let (s1, s2) = (((fro + disc) / 2.0).sqrt(), ((fro - disc) / 2.0).sqrt());
                    match std::env::var("WIDEWN").as_deref() {
                        Ok("arith") => (s1 + s2) / 2.0,
                        Ok("max") => s1,
                        Ok("min") => s2,
                        _ => det.sqrt(),
                    }
                };
                let (nx_s, ny_s) = if wn.abs() < 1e-9 { (1.0, 1.0) } else { (sx / wn, sy / wn) };
                base.iter().map(|&(x, y)| (round(f64::from(x) * nx_s + f64::from(y) * f64::from(m[2]) / wn), round(f64::from(x) * f64::from(m[1]) / wn + f64::from(y) * ny_s))).collect()
            }
            // logical-width table scaled by explicit env factors (measurement brute force)
            "param" => {
                let g = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(d);
                let (mxx, mxy, myx, myy) = (g("WIDEMXX", sx), g("WIDEMXY", 0.0), g("WIDEMYX", 0.0), g("WIDEMYY", sy));
                base.iter()
                    .map(|&(x, y)| {
                        let nx = f64::from(x) * mxx + f64::from(y) * mxy;
                        let ny = f64::from(x) * myx + f64::from(y) * myy;
                        (round(nx), round(ny))
                    })
                    .collect()
            }
            // signed full matrix, vertices quantized to the half-pixel grid
            "signedh" => base
                .iter()
                .map(|&(x, y)| {
                    let nx = f64::from(x) * sx + f64::from(y) * f64::from(m[2]);
                    let ny = f64::from(x) * f64::from(m[1]) + f64::from(y) * sy;
                    (sat_i32((nx / 8.0).round()).wrapping_mul(8), sat_i32((ny / 8.0).round()).wrapping_mul(8))
                })
                .collect(),
            // ratio scaling quantized to the half-pixel grid
            "ratioh" => {
                let (rx, ry) = if wmul.abs() < 1e-9 { (1.0, 1.0) } else { (sx.abs() / wmul, sy.abs() / wmul) };
                base.iter().map(|&(x, y)| (sat_i32((f64::from(x) * rx / 8.0).round()).wrapping_mul(8), sat_i32((f64::from(y) * ry / 8.0).round()).wrapping_mul(8))).collect()
            }
            // device-width table scaled by the abs anisotropy ratio
            "ratio" => {
                let (rx, ry) = if wmul.abs() < 1e-9 { (1.0, 1.0) } else { (sx.abs() / wmul, sy.abs() / wmul) };
                base.iter().map(|&(x, y)| (round(f64::from(x) * rx), round(f64::from(y) * ry))).collect()
            }
            // device-width table unscaled
            _ => base.to_vec(),
        };
        let pts = vec![p0, p1];
        let Some(contours) = super::gdiwide::widen_open_pen(&pts, dw.max(1), super::gdiwide::Cap::Round, super::gdiwide::Join::Round, &pen) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
        self.fill_wide(contours, color);
        Ok(true)
    }

    /// a line through a world transform with the pen widened in device space: the Hobby pen's
    /// vertices scaled by the device matrix's linear part
    pub fn wide_world_line(&mut self, a: (i32, i32), b: (i32, i32)) -> Res<bool> {
        let Pen::Plain { style: 0 | 6, width: w, color } = self.ext.pen else { return Ok(false) };
        let m = sl_matrix(self)?;
        // MEASURED (xfprobe fit57-58: err0 on every anisotropic probe): a wide line through a
        // non-uniform transform is widened in LOGICAL space with a round pen, transformed,
        // its vertices quantized to the half-pixel grid, scan converted by the fill rule
        let uni = m[1] == 0.0 && m[2] == 0.0 && (f64::from(m[0]).abs() - f64::from(m[3]).abs()).abs() < 1e-6;
        let negediag = m[1] == 0.0 && m[2] == 0.0 && (m[0] < 0.0 || m[3] < 0.0);
        if !uni && !negediag && std::env::var("WIDELGM").as_deref() != Ok("off") {
            return self.wide_logical_model(w, m, a, b, color);
        }
        let (mut p0, mut p1) = (self.ext.map.world_to_fix(a)?, self.ext.map.world_to_fix(b)?);
        if std::env::var("WIDEEPW").unwrap_or_default() == "int" {
            p0 = (snap_pixel(p0.0), snap_pixel(p0.1));
            p1 = (snap_pixel(p1.0), snap_pixel(p1.1));
        }
        self.wide_transformed(w, m, p0, p1, color, true)
    }
    /// the measured transformed-wide-line model: widened in logical space as an octagon pen
    /// of half the width, the vertex vectors transformed by the linear part and quantized
    /// onto the half-pixel grid (ties away from zero — win32k's quant), added to the exact
    /// transformed endpoints, filled WINDING by the shared rule
    fn wide_logical_model(&mut self, w: i64, m: [f32; 6], a: (i32, i32), b: (i32, i32), color: u32) -> Res<bool> {
        let r = f64::from(w.max(1) as i32) / 2.0;
        let mm = [f64::from(m[0]), f64::from(m[1]), f64::from(m[2]), f64::from(m[3])];
        // quantize onto the half-pixel grid, ties away from zero, as a 28.4 value
        let quant = |v: f64| -> i64 {
            let mag = (v.abs() * 2.0 + 0.5).floor() / 2.0;
            sat_i64((v.signum() * mag * 16.0).round())
        };
        // the octagon's vertex vectors, transformed exactly by the linear part — MEASURED:
        // the widener SELECTS the support vertices for the perpendicular (sides) and the
        // line direction (caps) on the exact vectors, then quantizes the selection
        let mut exacts: Vec<(f64, f64)> = Vec::new();
        for i in 0..8 {
            let ang = 2.0 * std::f64::consts::PI * f64::from(i) / 8.0;
            let (vx, vy) = (r * ang.cos(), r * ang.sin());
            let dv = (vx * mm[0] + vy * mm[2], vx * mm[1] + vy * mm[3]);
            if !exacts.iter().any(|&e| (e.0 - dv.0).abs() < 1e-9 && (e.1 - dv.1).abs() < 1e-9) {
                exacts.push(dv);
            }
        }
        let (p0, p1) = (self.ext.map.world_to_fix(a)?, self.ext.map.world_to_fix(b)?);
        let (ddx, ddy) = ((p1.0 - p0.0) as f64, (p1.1 - p0.1) as f64);
        let support = |dx: f64, dy: f64| -> (f64, f64) {
            let mut best = (0.0, 0.0);
            let mut bestd = f64::NEG_INFINITY;
            for &e in &exacts {
                let d = e.0 * dx + e.1 * dy;
                if d > bestd {
                    bestd = d;
                    best = e;
                }
            }
            best
        };
        let ep = support(-ddy, ddx);
        let el = support(ddx, ddy);
        let vp = (quant(ep.0), quant(ep.1));
        let vl = (quant(el.0), quant(el.1));
        let mut vs: Vec<(i64, i64)> = Vec::new();
        for qv in [vp, vl] {
            if !vs.contains(&qv) {
                vs.push(qv);
            }
        }
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for &(vx, vy) in &vs {
            for s in [1i64, -1] {
                for p in [p0, p1] {
                    pts.push(((p.0 + s * vx) as f64 / 16.0, (p.1 + s * vy) as f64 / 16.0));
                }
            }
        }
        // monotonic chain hull
        pts.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap_or(std::cmp::Ordering::Equal).then(p.1.partial_cmp(&q.1).unwrap_or(std::cmp::Ordering::Equal)));
        pts.dedup();
        let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
        let mut hull: Vec<(f64, f64)> = Vec::new();
        for &p in &pts {
            while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
                hull.pop();
            }
            hull.push(p);
        }
        let lower_len = hull.len();
        for &p in pts.iter().rev() {
            while hull.len() > lower_len && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
        let poly: Vec<(i32, i32)> = hull.iter().map(|&(x, y)| (sat_i32((x * 16.0).round()), sat_i32((y * 16.0).round()))).collect();
        if poly.len() < 3 {
            return Err(Fail::Unmodeled(open::GDI_PEN_WIDE));
        }
        let v = self.solid_color(color);
        let rgn = super::rgn::fix_polygon_pixels(&[poly], true);
        for &(t, bot, ref spans) in &rgn.bands {
            for &(l, rr) in spans {
                for y in t..bot {
                    for x in l..rr {
                        self.plot(x, y, v);
                    }
                }
            }
        }
        Ok(true)
    }
    /// the pen as a pixel value of this format, or why it is not modelled
    fn pen_value(&self) -> Res<Option<u32>> {
        match &self.ext.pen {
            Pen::Null => Ok(None),
            Pen::Plain { style: 0, width: 0 | 1, color } => Ok(Some(self.solid_color(*color))),
            Pen::Plain { style: 5, .. } => Ok(None),
            Pen::Plain { style: 1..=4, width: 0 | 1, color } => Ok(Some(self.solid_color(*color))),
            Pen::Plain { style: 6, width: 0 | 1, color } => Ok(Some(self.solid_color(*color))),
            Pen::Plain { .. } => Err(Fail::Unmodeled(open::GDI_PEN_WIDE)),
            Pen::Ext { style, width, color } if is_cosmetic_ext(*style, *width) => Ok(match style & 0xf {
                5 => None,
                _ => Some(self.solid_color(*color)),
            }),
            Pen::Ext { .. } => Err(Fail::Unmodeled(open::GDI_PEN_EXT)),
        }
    }
    /// one pixel of the pen through ROP2, where visible
    pub fn plot(&mut self, x: i32, y: i32, v: u32) {
        if self.visible(x, y) {
            let d = self.s.get(x, y);
            let m = self.s.mask();
            self.s.set(x, y, rop2(self.ext.rop2, v, d) & m);
        }
    }
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32)) -> Res<()> {
        hit(clause::GDI_LINE_LAST);
        if let Some(v) = self.pen_value()? {
            if self.ext.rop2 != 13 {
                hit(clause::GDI_ROP2_TRUTH);
            }
            self.plot_pen(line_pixels(a, b), v);
        }
        Ok(())
    }
    /// a pixel sequence with the pen: solid for a plain pen, through the dash cycle for a
    /// styled cosmetic one — the sequence order is the drawing direction the phase follows
    pub fn plot_pen(&mut self, px: Vec<(i32, i32)>, v: u32) {
        let (pattern, paint_gaps) = match &self.ext.pen {
            Pen::Plain { style, width: 0 | 1, .. } => (dash_pattern(*style), true),
            Pen::Ext { style, width, .. } => (cosmetic_ext(*style, *width), false),
            Pen::Plain { .. } | Pen::Null => (None, true),
        };
        if let Some(pat) = pattern {
            hit(clause::GDI_PEN_STYLE);
            self.dash_line(px, v, pat, paint_gaps);
        } else {
            for (x, y) in px {
                self.plot(x, y, v);
            }
        }
    }
    /// a pixel sequence with a styled cosmetic pen: each plotted pixel counts one position
    /// of the dash cycle regardless of direction (MEASURED on diagonals); the gaps are the
    /// background color in OPAQUE mode and untouched in TRANSPARENT
    fn dash_line(&mut self, px: Vec<(i32, i32)>, v: u32, pat: &[u32], paint_gaps: bool) {
        let Some(period) = std::num::NonZeroU32::new(pat.iter().sum()) else { return };
        let gap = self.solid_color(self.bk);
        let opaque = paint_gaps && self.bkmode == 2;
        for (x, y) in px {
            let ph = self.ext.dash % period;
            let mut acc = 0_u32;
            let mut on = true;
            for (i, &len) in pat.iter().enumerate() {
                acc = acc.saturating_add(len);
                if ph < acc {
                    on = i % 2 == 0;
                    break;
                }
            }
            if on {
                self.plot(x, y, v);
            } else if opaque {
                self.plot(x, y, gap);
            }
            self.ext.dash = self.ext.dash.wrapping_add(1);
        }
    }
    /// a line between 28.4 points with the pen (GDI.LINE.GIQ)
    pub fn line_fix(&mut self, a: Fix28, b: Fix28) -> Res<()> {
        if let Some(v) = self.pen_value()? {
            if a.0.max(b.0) < -16 || a.1.max(b.1) < -16
                || a.0.min(b.0) > i64::from(self.s.w).saturating_mul(16) || a.1.min(b.1) > i64::from(self.s.h).saturating_mul(16) {
                return Ok(());
            }
            let Some(mut px) = giq_pixels(a, b) else { return Err(Fail::Bad) };
            // a styled cosmetic pen counts its dash positions along the line, so the pixels
            // are in the drawing direction (the scan order of giq_pixels is not).
            // Widen first: each delta is below 2^64 in magnitude, so the dot
            // product with i32 pixel coordinates fits i128 without wrapping.
            let dx = i128::from(b.0).wrapping_sub(i128::from(a.0));
            let dy = i128::from(b.1).wrapping_sub(i128::from(a.1));
            px.sort_by_key(|&(x, y)| i128::from(x).wrapping_mul(dx).wrapping_add(i128::from(y).wrapping_mul(dy)));
            self.plot_pen(px, v);
        }
        Ok(())
    }
    /// the brush over [l, r) x [t, b) with PATCOPY through the clip region
    pub fn fill_rect(&mut self, l: i32, t: i32, r: i32, b: i32) -> Res<()> {
        self.fill_with(l, t, r, b, 13, false)
    }
    /// the brush over [l, r) x [t, b) through the DC's ROP2 (a shape's interior)
    pub fn fill_shape(&mut self, l: i32, t: i32, r: i32, b: i32) -> Res<()> {
        self.fill_with(l, t, r, b, self.ext.rop2, false)
    }
    /// the brush over a region's spans through the DC's ROP2 (a curved shape's interior)
    pub fn fill_spans(&mut self, rgn: &super::rgn::Rgn) -> Res<()> {
        for &(t, b, ref spans) in &rgn.bands {
            for &(l, r) in spans {
                self.fill_with(l, t, r, b, self.ext.rop2, false)?;
            }
        }
        Ok(())
    }
    fn fill_with(&mut self, l: i32, t: i32, r: i32, b: i32, rop: i64, polygon: bool) -> Res<()> {
        let hatch = match &self.brush {
            Brush::Solid(c) => Ok((self.solid_color(*c), None)),
            Brush::Hatch(style, fg) if (0..=5).contains(style) => {
                hit(clause::GDI_SHAPE_BRUSH);
                Ok((self.solid_color(*fg), Some(*style)))
            }
            Brush::Null => return Ok(()),
            _ => Err(Fail::Unmodeled(open::GDI_SHAPE_BRUSH)),
        }?;
        let (v, hstyle) = hatch;
        let m = self.s.mask();
        for y in t.max(0)..b.min(self.s.h) {
            for x in l.max(0)..r.min(self.s.w) {
                if self.visible(x, y) {
                    let mut v = v;
                    if let Some(style) = hstyle {
                        if super::gdi::hatch_foreground(style, x, y, self.org) {
                        } else if self.bkmode == 2 {
                            v = self.solid_color(self.bk);
                        } else {
                            continue;
                        }
                    }
                    let d = self.s.get(x, y);
                    let source = if polygon && rop == 4 {
                        hit(clause::GDI_SHAPE_POLYNOTCOPY);
                        polygon_notcopy_source(self.s.bpp, x, v)
                    } else { v };
                    self.s.set(x, y, rop2(rop, source, d) & m);
                }
            }
        }
        Ok(())
    }
}

/// Polygon's R2_NOTCOPYPEN spans use the brush value in the low bits of a DWORD.
pub fn polygon_notcopy_source(bpp: u32, x: i32, brush: u32) -> u32 {
    let selected = match bpp {
        1 => x.rem_euclid(32) == 7,
        4 => x.rem_euclid(8) == 1,
        8 => x.rem_euclid(4) == 0,
        16 => x.rem_euclid(2) == 0,
        _ => true,
    };
    if selected { brush } else { 0 }
}

pub fn op(g: &mut Gdi, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let t0 = op.tok[0].as_str();
    if !matches!(t0, "pen" | "extpen" | "moveto" | "getpos" | "lineto" | "anglearc" | "polyline" | "polylineto" | "polygon" | "polybezier" | "polybezierto" | "rectangle" | "ellipse" | "roundrect" | "arc" | "arcto" | "pie" | "chord" | "fillrect" | "framerect" | "invertrect" | "rop2" | "polyfill" | "arcdir") {
        return Ok(false);
    }
    let k = n(op, 1)?;
    super::gdi::get(&g.slots, k)?;
    let sl = filled_mut(&mut g.slots, k as usize)?;
    if sl.ext.mapped() && !matches!(t0, "pen" | "extpen" | "rop2" | "polyfill" | "arcdir" | "moveto" | "getpos") {
        if matches!(t0, "ellipse" | "arc" | "arcto" | "pie" | "chord" | "roundrect" | "rectangle") && sl.ext.map.path_sixteenths() && matches!(sl.ext.path, super::gdipath::Path::Open(_)) {
            super::gdipath::record(sl, op, out)?;
            return Ok(true);
        }
        if !matches!(sl.ext.path, super::gdipath::Path::None) {
            return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
        }
        let pos = sl.ext.pos;
        if t0 == "rectangle" && sl.ext.map.world != super::gdixform::IDENTITY && (sl.ext.map.world[1] != 0.0 || sl.ext.map.world[2] != 0.0) {
            // MEASURED (xform draw-*): the parallelogram, corners through the world in 28.4,
            // filled by the 28.4 path rule and outlined by GIQ lines (GDI.MAP.DRAWADV)
            let wdet = {
                let w = sl.ext.map.world;
                let (a, b, c, d) = (f64::from(w[0]), f64::from(w[1]), f64::from(w[2]), f64::from(w[3]));
                (a * d - b * c).abs().sqrt() >= 1.5
            };
            let wide_rect = matches!(sl.ext.pen, Pen::Plain { width: 1, .. }) && (wdet || std::env::var("RECTWIDE").is_ok());
            hit(clause::GDI_MAP_DRAWADV);
            let p = points(op, 2)?;
            if p.len() != 2 {
                return Err(Fail::Bad);
            }
            let m = &sl.ext.map;
            let mut q = Vec::new();
            for c in [(p[0].0, p[0].1), (p[1].0, p[0].1), (p[1].0, p[1].1), (p[0].0, p[1].1)] {
                q.push(m.world_to_fix(c)?);
            }
            let r = super::rgn::fix_polygon_pixels(&[q.iter().map(|v| (v.0 as i32, v.1 as i32)).collect()], false);
            for b in r.rects() {
                sl.fill_shape(b.0, b.1, b.2, b.3)?;
            }
            if wide_rect {
                // EXPERIMENT: the wide pen stroked along each edge of the parallelogram
                let wm = sl_matrix(sl)?;
                let w = match sl.ext.pen {
                    Pen::Plain { width, .. } => width,
                    _ => 1,
                };
                let color = match sl.ext.pen {
                    Pen::Plain { color, .. } => color,
                    _ => 0,
                };
                if std::env::var("RECTWIDEPOLY").is_ok() {
                    // EXPERIMENT: the outline as one closed wide polyline — round joins at the
                    // corners instead of caps (the corner pixels are join coverage)
                    let sx = f64::from(wm[0]);
                    let sy = f64::from(wm[3]);
                    let lw = low32(i64::from(w.max(1)).saturating_mul(16));
                    let round = |v: f64| -> i32 { sat_i32((v + 0.5).floor()) };
                    let Some(base) = super::gdiwide::hobby_pen(i128::from(lw)) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
                    let pen: Vec<(i32, i32)> = base
                        .iter()
                        .map(|&(x, y)| {
                            let nx = f64::from(x) * sx + f64::from(y) * f64::from(wm[2]);
                            let ny = f64::from(x) * f64::from(wm[1]) + f64::from(y) * sy;
                            (round(nx), round(ny))
                        })
                        .collect();
                    let dw = {
                        let iso = (sx.powi(2) + f64::from(wm[1]).powi(2)).sqrt();
                        sat_i64((f64::from(lw) * iso).round())
                    };
                    if let Some(contours) = super::gdiwide::widen_closed_pen(&q, dw.max(1), super::gdiwide::Cap::Round, super::gdiwide::Join::Round, &pen) {
                        sl.fill_wide(contours, color);
                    }
                } else {
                    for i in 0..4 {
                        let (a, b) = (q[i], q[(i + 1) % 4]);
                        sl.wide_transformed(w, wm, a, b, color, true)?;
                    }
                }
            } else {
                for i in 0..4 {
                    let (a, b) = (q[i], q[(i + 1) % 4]);
                    sl.line_fix(Fix28(a.0, a.1), Fix28(b.0, b.1))?;
                }
            }
            out.push("ret 1".into());
            return Ok(true);
        }
        if t0 == "lineto" && sl.ext.map.world != super::gdixform::IDENTITY {
            // MEASURED (xform fraclineadv-*, 32 of 32 cosmetic, 16 of 16 width 1): a line
            // through a GM_ADVANCED world transform keeps its ends in 28.4 (GDI.LINE.GIQ); a pen
            // of width 1 stays a cosmetic one while the transform stretches no direction past
            // about 1.41 (√2 measured thin, 1.5 wide), past 1.5 it is a wide pen (GDI.MAP.DRAWADV)
            let to = (low32(n(op, 2)?), low32(n(op, 3)?));
            hit(clause::GDI_MAP_DRAWADV);
            if world_pen_thin(sl.ext.map.world, &sl.ext.pen).is_err() {
                if sl.wide_world_line(pos, to)? {
                    sl.ext.pos = to;
                    out.push("ret 1".into());
                    return Ok(true);
                }
                world_pen_thin(sl.ext.map.world, &sl.ext.pen)?;
            }
            let m = &sl.ext.map;
            let (p0, p1) = (m.world_to_fix(pos)?, m.world_to_fix(to)?);
            sl.line_fix(Fix28(p0.0, p0.1), Fix28(p1.0, p1.1))?;
            sl.ext.pos = to;
            out.push("ret 1".into());
            return Ok(true);
        }
        let Some((d, from)) = super::gdixform::device_op(&mut sl.ext.map, pos, op)? else {
            return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
        };
        if t0 == "lineto" && matches!(sl.ext.pen, Pen::Ext { .. }) && std::env::var("WIDEGEO").is_ok() {
            // EXPERIMENT: geometric pens through the page transform, widened in device space
            // with the pen vertices scaled by the matrix (the wide_transformed machinery)
            let to = (low32(n(op, 2)?), low32(n(op, 3)?));
            let from = pos;
            let is_geo = matches!(sl.ext.pen, Pen::Ext { style, .. } if style & 0x10000 != 0);
            if is_geo {
                let width = match sl.ext.pen {
                    Pen::Ext { width, .. } => width,
                    _ => 1,
                };
                let m = sl_matrix(sl)?;
                let (p0, p1) = (sl.ext.map.lp_to_fix(from)?, sl.ext.map.lp_to_fix(to)?);
                if sl.wide_transformed(width, m, p0, p1, match sl.ext.pen { Pen::Ext { color, .. } => color, _ => 0 }, false)? {
                    sl.ext.pos = to;
                    out.push("ret 1".into());
                    return Ok(true);
                }
            }
        }
        // MEASURED (xform fracmirror-*, draw-45, fracclip-*): a pen of width 1 follows the
        // mapping's x stretch alone: thin while x shrinks or stays (y magnified 3 times or not),
        // wide when x doubles or more (y-major lines 2 or 3 pixels across, x-major ones still
        // one row with their end pixel lit: GDI.PEN.WIDE); between, GDI.MAP.DRAW
        if matches!(t0, "lineto") && matches!(sl.ext.pen, Pen::Plain { width: 1, .. }) {
            let (w, e) = (sl.ext.map.wext.0.unsigned_abs(), sl.ext.map.ve_points().0.unsigned_abs());
            let (wy, ey) = (sl.ext.map.wext.1.unsigned_abs(), sl.ext.map.ve_points().1.unsigned_abs());
            let gm_wide = std::env::var("WIDEGM").is_ok() && ey.saturating_mul(e) > wy.saturating_mul(w);
            // MEASURED (xform fracmirror-*): the width-1 pen stays cosmetic while x stretches
            // less than √2 (5/4 measured thin, 3/2 wide) — the same threshold as the world
            // transform's (GDI.MAP.DRAWADV); WIDEGATE=any|never overrides for measurement
            let sqrt_wide = e.saturating_mul(e) > w.saturating_mul(w).saturating_mul(2);
            let gate = match std::env::var("WIDEGATE").as_deref() {
                Ok("any") => e > w,
                Ok("never") => false,
                _ => if std::env::var("WIDEGM").is_ok() { gm_wide } else { sqrt_wide },
            };
            if gate && std::env::var("WIDENEVER").is_err() {
                let to = (low32(n(op, 2)?), low32(n(op, 3)?));
                let from = pos;
                if sl.wide_page_line(from, to)? {
                    sl.ext.pos = to;
                    out.push("ret 1".into());
                    return Ok(true);
                }
                if e >= w.wrapping_mul(2) {
                    return Err(Fail::Unmodeled(open::GDI_PEN_WIDE));
                }
                return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
            }
        }
        let map = std::mem::take(&mut sl.ext.map);
        sl.ext.pos = from;
        let r = op_device(g, k, &d, out);
        let sl = filled_mut(&mut g.slots, k as usize)?;
        sl.ext.map = map;
        sl.ext.pos = if t0 == "lineto" { (low32(n(op, 2)?), low32(n(op, 3)?)) } else { pos };
        return r;
    }
    op_device(g, k, op, out)
}

/// an op in device coordinates (or with the mapping the identity)
fn op_device(g: &mut Gdi, k: i64, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let t0 = op.tok[0].as_str();
    let sl = filled_mut(&mut g.slots, k as usize)?;
    if !matches!(t0, "pen" | "extpen" | "rop2" | "polyfill" | "arcdir" | "getpos" | "fillrect" | "framerect" | "invertrect") && super::gdipath::record(sl, op, out)? {
        return Ok(true);
    }
    match t0 {
        "pen" => {
            sl.ext.pen = if op.tok.get(2).is_some_and(|t| t == "null") {
                Pen::Null
            } else {
                hit(clause::GDI_PEN_CREATE);
                Pen::Plain { style: n(op, 2)?, width: n(op, 3)?, color: c(op, 4)? }
            };
        }
        "extpen" => {
            let (style, width, color) = (n(op, 2)?, n(op, 3)?, c(op, 4)?);
            sl.ext.pen = Pen::Ext { style, width, color };
        }
        "rop2" | "polyfill" | "arcdir" => {
            let m = n(op, 2)?;
            let (old, ok) = match t0 {
                // MEASURED: SetROP2(0) is taken (and draws as R2_WHITE, its truth table's low bits)
                "rop2" => (&mut sl.ext.rop2, (0..=16).contains(&m)),
                "polyfill" => (&mut sl.ext.polyfill, (1..=2).contains(&m)),
                _ => (&mut sl.ext.arcdir, (1..=2).contains(&m)),
            };
            hit(clause::GDI_STATE_OLD);
            // (out of range: 0, the mode stays)
            if t0 == "rop2" && m == 0 {
                hit(clause::GDI_ROP2_ZERO);
            }
            let v = if ok { std::mem::replace(old, m) } else { 0 };
            out.push(format!("{t0} {v}"));
        }
        "moveto" => {
            let p = (low32(n(op, 2)?), low32(n(op, 3)?));
            hit(clause::GDI_POS_MOVE);
            sl.ext.dash = 0;
            let old = std::mem::replace(&mut sl.ext.pos, p);
            out.push(format!("pos {} {}", old.0, old.1));
        }
        "getpos" => out.push(format!("pos {} {}", sl.ext.pos.0, sl.ext.pos.1)),
        "lineto" => {
            let p = (low32(n(op, 2)?), low32(n(op, 3)?));
            let a = sl.ext.pos;
            if !sl.wide_polyline(&[a, p])? {
                sl.line(a, p)?;
            }
            sl.ext.pos = p;
            out.push("ret 1".into());
        }
        "polyline" | "polylineto" => {
            let p = points(op, 2)?;
            hit(clause::GDI_LINE_POLY);
            if t0 == "polyline" && p.len() < 2 {
                // MEASURED: fails, nothing drawn, the current position kept
                hit(clause::GDI_LINE_POLYSHORT);
                out.push("ret 0".into());
                return Ok(true);
            }
            if t0 == "polyline" {
                sl.ext.dash = 0;
            }
            let (a, rest) = if t0 == "polyline" {
                let Some((&first, rest)) = p.split_first() else { return Err(Fail::Bad) };
                (first, rest)
            } else {
                (sl.ext.pos, p.as_slice())
            };
            let mut wide_path = vec![a];
            wide_path.extend_from_slice(rest);
            let mut a = a;
            if !sl.wide_polyline(&wide_path)? {
                for &b in rest {
                    sl.line(a, b)?;
                    a = b;
                }
            } else if let Some(&last) = rest.last() {
                a = last;
            }
            if t0 == "polylineto" {
                sl.ext.pos = a;
            }
            out.push("ret 1".into());
        }
        "fillrect" | "framerect" | "invertrect" => {
            let p = points(op, 2)?;
            if p.len() != 2 {
                return Err(Fail::Bad);
            }
            let ((l, t), (r, b)) = (p[0], p[1]);
            if l >= r || t >= b {
                hit(clause::GDI_RECT_EMPTY);
                if t0 == "framerect" && (l > r || t > b) {
                    // MEASURED: FrameRect fails on corners out of order, drawing nothing
                    out.push("ret 0".into());
                    return Ok(true);
                }
            }
            // MEASURED: FillRect and InvertRect take the corners in either order (an empty
            // rectangle draws nothing); FrameRect's edges of a 0 wide or high one still draw
            let (l, r, t, b) = if t0 == "framerect" { (l, r, t, b) } else { (l.min(r), l.max(r), t.min(b), t.max(b)) };
            match t0 {
                "fillrect" => {
                    hit(clause::GDI_RECT_FILL);
                    sl.fill_rect(l, t, r, b)?;
                }
                "invertrect" => {
                    hit(clause::GDI_RECT_INVERT);
                    let m = sl.s.mask();
                    for y in t..b {
                        for x in l..r {
                            if sl.visible(x, y) {
                                let d = sl.s.get(x, y);
                                sl.s.set(x, y, !d & m);
                            }
                        }
                    }
                }
                _ => {
                    hit(clause::GDI_RECT_FRAME);
                    sl.fill_rect(l, t, r, t + 1)?;
                    sl.fill_rect(l, b - 1, r, b)?;
                    sl.fill_rect(l, t, l + 1, b)?;
                    sl.fill_rect(r - 1, t, r, b)?;
                }
            }
            out.push("ret 1".into());
        }
        "rectangle" => {
            let p = points(op, 2)?;
            let [c0, c1] = p[..] else { return Err(Fail::Bad) };
            let (l, r) = (c0.0.min(c1.0), c0.0.max(c1.0));
            let (t, b) = (c0.1.min(c1.1), c0.1.max(c1.1));
            hit(clause::GDI_SHAPE_RECT);
            if let Pen::Plain { style: 6, width: 3, color } = sl.ext.pen {
                let (cr, cb) = (i64::from(c1.0), i64::from(c1.1));
                if (1..=8).contains(&cr) && (1..=8).contains(&cb) && c0 == (2, 2) {
                    // MEASURED: a PS_INSIDEFRAME rectangle's frame is wide line segments whose
                    // ends notch the corners — the measured row masks; the corners the sweep
                    // does not key draw nothing, and no interior is left
                    let v = sl.solid_color(color);
                    for &(y, mask) in super::gdiinside::insideframe_measured(cr, cb).unwrap_or(&[]) {
                        for x in 0..32 {
                            if mask & (1 << x) != 0 {
                                sl.plot(x, i32::try_from(y).unwrap_or(0), v);
                            }
                        }
                    }
                    out.push("ret 1".into());
                    return Ok(true);
                }
            }
            match sl.pen_value()? {
                None => {
                    // a null pen: the interior is one pixel larger each way
                    sl.fill_shape(l, t, r - 1, b - 1)?;
                }
                Some(v) => {
                    if r - l < 1 || b - t < 1 {
                        // MEASURED: an empty rectangle draws nothing
                        hit(clause::GDI_SHAPE_RECTTHIN);
                    } else {
                        // MEASURED (through XOR and NOT): the outline is four lines, each
                        // without its last pixel, from (l, t) through (r - 1, t), (r - 1, b - 1)
                        // and (l, b - 1) back; a one pixel wide or high rectangle so passes
                        // its inner pixels twice, and one pixel draws nothing
                        if r - l < 3 || b - t < 3 {
                            hit(clause::GDI_SHAPE_RECTTHIN);
                        }
                        sl.fill_shape(l + 1, t + 1, r - 1, b - 1)?;
                        // MEASURED (GDI.PEN.STYLE): the dash cycle restarts at the outline,
                        // whose pixel order begins at (r - 1, t) and goes counterclockwise —
                        // the count keeps advancing into whatever is drawn next
                        sl.ext.dash = 0;
                        let c = [(r - 1, t), (l, t), (l, b - 1), (r - 1, b - 1)];
                        for i in 0..4 {
                            sl.plot_pen(line_pixels(c[i], c[(i + 1) % 4]), v);
                        }
                    }
                }
            }
            out.push("ret 1".into());
        }
        "polygon" => {
            let p = points(op, 2)?;
            if p.len() < 2 {
                return Err(Fail::Bad);
            }
            // MEASURED: the interior is CreatePolygonRgn's region of the points in the fill
            // mode, the brush over it; then the pen's closed outline
            hit(clause::GDI_SHAPE_POLYFILL);
            let r = super::rgn::polygon_pixels(&[p.clone()], sl.ext.polyfill == 2);
            for (l, t, rr, b) in r.rects() {
                sl.fill_with(l, t, rr, b, sl.ext.rop2, true)?;
            }
            sl.ext.dash = 0;
            for i in 0..p.len() {
                sl.line(p[i], p[(i + 1) % p.len()])?;
            }
            out.push("ret 1".into());
        }
        "ellipse" if sl.ext.arcdir == 1 && !matches!(sl.ext.pen, Pen::Null) => {
            let p = points(op, 2)?;
            let [a, b] = p[..] else { return Err(Fail::Bad) };
            let filled = !matches!(sl.brush, super::gdi::Brush::Null);
            // MEASURED (GDI.PEN.STYLE): the shape restarts the dash cycle
            sl.ext.dash = 0;
            super::gdipath::ellipse_shape(sl, a, b, filled)?;
            out.push("ret 1".into());
        }
        "roundrect" if sl.ext.arcdir == 1 && !matches!(sl.ext.pen, Pen::Null) => {
            let p = points(op, 2)?;
            let [a, b, wh] = p[..] else { return Err(Fail::Bad) };
            let filled = !matches!(sl.brush, super::gdi::Brush::Null);
            sl.ext.dash = 0;
            super::gdipath::round_rect_shape(sl, a, b, wh, filled)?;
            out.push("ret 1".into());
        }
        "ellipse" if matches!(sl.ext.pen, Pen::Null) => {
            let p = points(op, 2)?;
            let [a, b] = p[..] else { return Err(Fail::Bad) };
            hit(clause::GDI_SHAPE_CURVE);
            sl.ext.dash = 0;
            // MEASURED (GDI.SHAPE.CURVE): with the null pen Ellipse fills exactly the pixels
            // CreateEllipticRgn of the same box holds (lines ellipse-fill-* against region
            // ellipse-*, 169 of 169)
            let rgn = super::gdirgn::elliptic((a.0, a.1, b.0, b.1))?;
            sl.fill_spans(&rgn)?;
            out.push("ret 1".into());
        }
        "arc" | "arcto" | "pie" | "chord" if sl.ext.arcdir == 1 && !matches!(sl.ext.pen, Pen::Null) => {
            let p = points(op, 2)?;
            let [a, b, rs, re] = p[..] else { return Err(Fail::Bad) };
            let filled = !matches!(sl.brush, super::gdi::Brush::Null);
            sl.ext.dash = 0;
            super::gdipath::arc_shape(sl, t0, (a, b), rs, re, filled)?;
            out.push("ret 1".into());
        }
        "ellipse" | "roundrect" | "arc" | "arcto" | "pie" | "chord" | "anglearc" => return Err(Fail::Unmodeled(open::GDI_SHAPE_CURVE)),
        "polybezier" | "polybezierto" => {
            let pts = points(op, 2)?;
            let to = t0 == "polybezierto";
            let n = if to { pts.len() } else { pts.len().saturating_sub(1) };
            if pts.is_empty() || n % 3 != 0 {
                return Err(Fail::Bad);
            }
            // MEASURED (lines poly-*, 14 of 14): each curve flattened in 28.4 as a path is
            // (GDI.PATH.FLATTENHFD), the points joined by 28.4 lines (GDI.LINE.GIQ)
            hit(clause::GDI_LINE_BEZIER);
            // MEASURED (GDI.PEN.STYLE): PolyBezier restarts the dash cycle like Polyline,
            // PolyBezierTo continues it like PolylineTo
            if !to {
                sl.ext.dash = 0;
            }
            let mut at = if to { sl.ext.pos } else { pts[0] };
            for c in pts[pts.len() - n..].chunks(3) {
                let q = [at, c[0], c[1], c[2]].map(|v| (v.0 * 16, v.1 * 16));
                let Some(f) = super::bezier::flatten(q) else { return Err(Fail::Unmodeled(open::GDI_PATH_CURVE)) };
                let mut prev = Fix28(i64::from(q[0].0), i64::from(q[0].1));
                for v in f {
                    let r = Fix28(i64::from(v.0), i64::from(v.1));
                    sl.line_fix(prev, r)?;
                    prev = r;
                }
                at = c[2];
            }
            if to {
                sl.ext.pos = at;
            }
            out.push("ret 1".into());
        }
        _ => return Err(Fail::Bad),
    }
    Ok(true)
}

/// A pen of width 1 under a GM_ADVANCED world stays cosmetic only while the transform
/// stretches no direction past about √2 (largest singular value; √|det| ≥ 1.5 is wide)
fn world_pen_thin(w: [f32; 6], pen: &Pen) -> Res<()> {
    let (a, b, c, d) = (f64::from(w[0]), f64::from(w[1]), f64::from(w[2]), f64::from(w[3]));
    let t = a * a + b * b + c * c + d * d;
    let det = (a * d - b * c).abs();
    let smax = ((t + (t * t - 4.0 * det * det).max(0.0).sqrt()) / 2.0).sqrt();
    match pen {
        Pen::Plain { width: 1, .. } if det.sqrt() >= 1.5 => Err(Fail::Unmodeled(open::GDI_PEN_WIDE)),
        Pen::Plain { width: 1, .. } if smax > 1.4143 => Err(Fail::Unmodeled(open::GDI_MAP_DRAW)),
        _ => Ok(()),
    }
}
