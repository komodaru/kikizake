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

/// the on/off lengths of a geometric pen's dash cycle in units of the pen width,
/// alternating from on (MEASURED cap-tip to cap-tip: dash 3/1, dot 1/1, dashdot 3/1/1/1,
/// dashdotdot 3/1/1/1/1/1)
fn wide_dash_units(style: i64) -> Option<&'static [i64]> {
    match style & 0xf {
        1 => Some(&[3, 1]),
        2 => Some(&[1, 1]),
        3 => Some(&[3, 1, 1, 1]),
        4 => Some(&[3, 1, 1, 1, 1, 1]),
        _ => None,
    }
}

/// the floor of the exact length of a 28.4 segment
fn fixed_len(a: (i64, i64), b: (i64, i64)) -> i64 {
    let dx = i128::from(b.0) - i128::from(a.0);
    let dy = i128::from(b.1) - i128::from(a.1);
    let sq = dx * dx + dy * dy;
    if sq <= 0 {
        return 0;
    }
    let mut x = (sq as f64).sqrt() as i128;
    while x * x > sq {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= sq {
        x += 1;
    }
    i64::try_from(x).unwrap_or(i64::MAX)
}

/// the point at `off` of travel along the segment a..b of length `len`, truncating
fn fixed_at(a: (i64, i64), b: (i64, i64), off: i64, len: i64) -> (i64, i64) {
    if len <= 0 || off <= 0 {
        return a;
    }
    if off >= len {
        return b;
    }
    let (len, off) = (i128::from(len), i128::from(off));
    let x = (i128::from(a.0) * (len - off) + i128::from(b.0) * off) / len;
    let y = (i128::from(a.1) * (len - off) + i128::from(b.1) * off) / len;
    (i64::try_from(x).unwrap_or(i64::MAX), i64::try_from(y).unwrap_or(i64::MAX))
}

/// the pieces of a 28.4 polyline the dash cycle inks, each with the direction of travel at
/// its start point. The pattern alternates on/off from on and repeats
fn cut_dash_pieces(pts: &[(i64, i64)], pat: &[i64]) -> Vec<(Vec<(i64, i64)>, (i64, i64))> {
    let mut out = Vec::new();
    let mut segs = Vec::new();
    for pair in pts.windows(2) {
        let len = fixed_len(pair[0], pair[1]);
        if len > 0 {
            segs.push((pair[0], pair[1], len));
        }
    }
    if segs.is_empty() || pat.iter().any(|&p| p <= 0) {
        return out;
    }
    let (mut si, mut off, mut pi, mut pe) = (0usize, 0i64, 0usize, 0i64);
    let mut cur: Vec<(i64, i64)> = Vec::new();
    let mut cur_dir = (0i64, 0i64);
    loop {
        let (a, b, len) = segs[si];
        let step = (len - off).min(pat[pi] - pe);
        let on = pi % 2 == 0;
        if on {
            if cur.is_empty() {
                cur.push(fixed_at(a, b, off, len));
                cur_dir = (b.0 - a.0, b.1 - a.1);
            }
            let endpos = fixed_at(a, b, off + step, len);
            if cur.last() != Some(&endpos) {
                cur.push(endpos);
            }
        }
        pe += step;
        if pe >= pat[pi] {
            if on && !cur.is_empty() {
                out.push((std::mem::take(&mut cur), cur_dir));
            }
            pi = (pi + 1) % pat.len();
            pe = 0;
        }
        if off + step >= len {
            si += 1;
            off = 0;
            if si >= segs.len() {
                break;
            }
        } else {
            off += step;
        }
    }
    if !cur.is_empty() {
        out.push((cur, cur_dir));
    }
    out
}

/// the piece shortened at its end by `amount` of travel; one of no more travel than that
/// collapses to its start point
fn shrink_end(piece: &[(i64, i64)], amount: i64) -> Vec<(i64, i64)> {
    let mut total = 0i64;
    for pair in piece.windows(2) {
        total += fixed_len(pair[0], pair[1]);
    }
    if total <= amount {
        return piece.first().map(|&p| vec![p]).unwrap_or_default();
    }
    let keep = total - amount;
    let mut out = vec![piece[0]];
    let mut acc = 0i64;
    for (i, pair) in piece.windows(2).enumerate() {
        let l = fixed_len(pair[0], pair[1]);
        if acc + l >= keep {
            let at = fixed_at(pair[0], pair[1], keep - acc, l);
            if out.last() != Some(&at) {
                out.push(at);
            }
            let _ = i;
            break;
        }
        out.push(pair[1]);
        acc += l;
    }
    out
}

/// the contour of a square-capped dot of no length: a square of the pen width centered at
/// the point and oriented along the direction of travel, in 28.4
fn square_dot(c: (i64, i64), dir: (i64, i64), width: i64) -> Vec<(i64, i64)> {
    let len = fixed_len((0, 0), dir);
    if len <= 0 {
        return Vec::new();
    }
    let half = i128::from(width) / 2;
    let (dx, dy) = (i128::from(dir.0), i128::from(dir.1));
    let len = i128::from(len);
    let ux = dx * half / len;
    let uy = dy * half / len;
    let vx = -dy * half / len;
    let vy = dx * half / len;
    let (cx, cy) = (i128::from(c.0), i128::from(c.1));
    let at = |sx: i128, sy: i128| {
        (
            i64::try_from(cx + sx * ux + sy * vx).unwrap_or(i64::MAX),
            i64::try_from(cy + sx * uy + sy * vy).unwrap_or(i64::MAX),
        )
    };
    vec![at(1, 1), at(1, -1), at(-1, -1), at(-1, 1)]
}

impl Slot {
    /// widened contours filled WINDING with the pen color through ROP2
    fn fill_wide(&mut self, contours: Vec<Vec<(i64, i64)>>, color: u32) {
        let v = self.solid_color(color);
        let polys: Vec<Vec<(i32, i32)>> = contours
            .iter()
            .map(|f| f.iter().map(|&(x, y)| (i32::try_from(x).unwrap_or(i32::MAX), i32::try_from(y).unwrap_or(i32::MAX))).collect())
            .collect();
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
        let fixed: Vec<(i64, i64)> = pts.iter().map(|&(x, y)| (i64::from(x).saturating_mul(16), i64::from(y).saturating_mul(16))).collect();
        if let Pen::Ext { style, width: w, color } = &self.ext.pen {
            if style & 0x10000 != 0 && style & 0xf != 0 {
                use super::gdiwide::Cap;
                let Some(units) = wide_dash_units(*style) else { return Err(Fail::Unmodeled(open::GDI_PEN_EXT)) };
                let width = w.saturating_mul(16);
                let cap = match style & 0x300 {
                    0x100 => Cap::Square,
                    0x200 => Cap::Flat,
                    _ => Cap::Round,
                };
                let join = match style & 0x3000 {
                    0x1000 => super::gdiwide::Join::Bevel,
                    0x2000 => super::gdiwide::Join::Miter,
                    _ => super::gdiwide::Join::Round,
                };
                // MEASURED: the pattern lengths run cap-tip to cap-tip — round and square
                // caps reach half a width beyond the segment ends, so the segment loses a
                // full width at its end and a piece of no more than that is a dot at its
                // start; flat caps keep the segment (geodash-* probes)
                let pat: Vec<i64> = units.iter().map(|&u| u.saturating_mul(width)).collect();
                let mut contours = Vec::new();
                for (piece, dir) in cut_dash_pieces(&fixed, &pat) {
                    let piece = if cap == Cap::Flat { piece } else { shrink_end(&piece, width) };
                    if piece.len() < 2 {
                        if cap == Cap::Square {
                            if let Some(&c) = piece.first() {
                                contours.push(square_dot(c, dir, width));
                            }
                            continue;
                        }
                        if cap == Cap::Flat {
                            continue;
                        }
                    }
                    let Some(cs) = super::gdiwide::widen_open_fixed(&piece, width, cap, join) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
                    contours.extend(cs);
                }
                self.fill_wide(contours, *color);
                return Ok(true);
            }
        }
        let Some((width, cap, join, color)) = wide_params(&self.ext.pen) else { return Ok(false) };
        let Some(contours) = super::gdiwide::widen_open_fixed(&fixed, width, cap, join) else { return Err(Fail::Unmodeled(open::GDI_PEN_WIDE)) };
        self.fill_wide(contours, color);
        Ok(true)
    }
    /// a line from a to b (28.4 device points) with a pen of width 1 its transform stretches
    /// (`stretched`), both ends drawn, on whole pixels in GM_COMPATIBLE. MEASURED: a transform scaling both axes alike draws the
    /// round pen of the scaled width (fraclineadv-32, -33, -40, -41; fracmirror-7 and every
    /// eighth), any other one the ellipse that pen becomes (GDI.MAP.DRAWADV)
    fn stretched_line(&mut self, a: (i64, i64), b: (i64, i64), whole: bool) -> Res<()> {
        let (color, m) = (self.stretched_color()?, self.linear()?);
        use super::gdiwide::{hobby_pen, widen_open_pen, Cap, Join};
        let end = |p: (i64, i64)| if whole { (super::gdipenxf::snap_pixel(p.0), super::gdipenxf::snap_pixel(p.1)) } else { p };
        let contours = if super::gdipenxf::uniform(m) {
            let width = (f64::from(m[0]).abs() * 16.0).round() as i64;
            let pen = hobby_pen(i128::from(width)).ok_or(Fail::Unmodeled(open::GDI_PEN_WIDE))?;
            widen_open_pen(&[end(a), end(b)], width, Cap::Round, Join::Round, pen).ok_or(Fail::Unmodeled(open::GDI_PEN_WIDE))?
        } else {
            super::gdiwide::widen_stretched([end(a), end(b)], m)
        };
        self.fill_wide(contours, color);
        Ok(())
    }
    /// the outline of a rectangle through a rotating or shearing transform with such a pen, its
    /// corners in 28.4
    fn stretched_outline(&mut self, q: [(i64, i64); 4]) -> Res<()> {
        let (color, m) = (self.stretched_color()?, self.linear()?);
        let contours = super::gdiwide::widen_stretched_corners(q, m).ok_or(Fail::Unmodeled(open::GDI_MAP_DRAW))?;
        self.fill_wide(contours, color);
        Ok(())
    }
    /// the linear part of the slot's device matrix
    fn linear(&self) -> Res<super::gdipenxf::Linear> {
        let [a, b, c, d, _, _] = self.ext.map.device_matrix()?;
        Ok([a, b, c, d])
    }
    /// a solid pen's color; a dashed one stretched is open
    fn stretched_color(&self) -> Res<u32> {
        match self.ext.pen {
            Pen::Plain { style: 0 | 6, color, .. } => Ok(color),
            _ => Err(Fail::Unmodeled(open::GDI_PEN_WIDE)),
        }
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
            hit(clause::GDI_MAP_DRAWADV);
            let p = points(op, 2)?;
            if p.len() != 2 {
                return Err(Fail::Bad);
            }
            let m = &sl.ext.map;
            let corner = |x: i32, y: i32| m.world_to_fix((x, y));
            let q = [corner(p[0].0, p[0].1)?, corner(p[1].0, p[0].1)?, corner(p[1].0, p[1].1)?, corner(p[0].0, p[1].1)?];
            let wide = stretched(m.device_matrix()?, &sl.ext.pen);
            let r = super::rgn::fix_polygon_pixels(&[q.iter().map(|v| (v.0 as i32, v.1 as i32)).collect()], false);
            for b in r.rects() {
                sl.fill_shape(b.0, b.1, b.2, b.3)?;
            }
            if wide {
                sl.stretched_outline(q)?;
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
            // MEASURED (xform fraclineadv-*, draw-34, draw-49): a line through a GM_ADVANCED world
            // transform keeps its ends in 28.4 (GDI.LINE.GIQ), its pen of width 1 cosmetic or
            // stretched (GDI.MAP.DRAWADV)
            let to = (low32(n(op, 2)?), low32(n(op, 3)?));
            hit(clause::GDI_MAP_DRAWADV);
            let m = &sl.ext.map;
            let (p0, p1) = (m.world_to_fix(pos)?, m.world_to_fix(to)?);
            if stretched(m.device_matrix()?, &sl.ext.pen) {
                sl.stretched_line(p0, p1, false)?;
            } else {
                sl.line_fix(Fix28(p0.0, p0.1), Fix28(p1.0, p1.1))?;
            }
            sl.ext.pos = to;
            out.push("ret 1".into());
            return Ok(true);
        }
        let Some((d, from)) = super::gdixform::device_op(&mut sl.ext.map, pos, op)? else {
            return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
        };
        // MEASURED (xform fracmirror-*, draw-45, fracclip-*): in GM_COMPATIBLE a pen of width 1
        // follows the mapping's x stretch alone: cosmetic below 3/2 whatever y does (4/3 measured),
        // stretched from there (3/2 measured), between ends on whole pixels
        if t0 == "lineto" && matches!(sl.ext.pen, Pen::Plain { width: 1, .. }) {
            let (w, e) = (i64::from(sl.ext.map.wext.0), i64::from(sl.ext.map.ve_points().0));
            if e.saturating_abs().saturating_mul(2) >= w.saturating_abs().saturating_mul(3) {
                let to = (low32(n(op, 2)?), low32(n(op, 3)?));
                let (a, b) = (sl.ext.map.lp_to_fix(pos)?, sl.ext.map.lp_to_fix(to)?);
                hit(clause::GDI_MAP_DRAWPTS);
                sl.stretched_line(a, b, true)?;
                sl.ext.pos = to;
                out.push("ret 1".into());
                return Ok(true);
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

/// whether a GM_ADVANCED transform makes a pen of width 1 more than a cosmetic one: MEASURED,
/// when it takes a logical unit along either axis to 3/2 pixels, a width that rounds to 2 (penline
/// stretch-94 at 1.46, xform draw-13, draw-22 at √2 cosmetic; stretch-10, stretch-22 and up stretched)
fn stretched(m: [f32; 6], pen: &Pen) -> bool {
    let [a, b, c, d, _, _] = m.map(f64::from);
    matches!(pen, Pen::Plain { width: 1, style, .. } if *style != 5) && (a * a + b * b).max(c * c + d * d) >= 2.25
}
