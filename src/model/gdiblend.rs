//! The model of runner/gdiblend.c's ops (spec/gdiblend.txt): AlphaBlend, TransparentBlt,
//! GradientFill, MaskBlt, PlgBlt.
//!
//! Sources (Microsoft Learn): "AlphaBlend", "BLENDFUNCTION" (the blend formulas),
//! "TransparentBlt", "GradientFill", "TRIVERTEX", "GRADIENT_RECT", "MaskBlt", "MAKEROP4",
//! "PlgBlt". The rounding of the formulas is what Windows' answers showed (golden blend).

use crate::spec::open;
use crate::spec::clause;
use super::gdi::{rop3, Brush, Gdi, Slot};
use super::{filled_mut, Fail, Res};
use crate::case::{color, num, Op};
use crate::spec::hit;
use super::gdiinvcmap::{Cell, Table};

fn n(op: &Op, i: usize) -> Res<i64> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}
fn n32(op: &Op, i: usize) -> Res<i32> {
    n(op, i).map(|v| v as i32)
}
fn slot(g: &Gdi, op: &Op, i: usize) -> Res<Slot> {
    super::gdi::get(&g.slots, n(op, i)?).cloned()
}

/// exact rational arithmetic for PlgBlt's forward texel scan conversion (None where an i128
/// would overflow: past that the pair is no longer the rational)
#[derive(Clone, Copy)]
struct PlgRat(i128, i128);

impl PlgRat {
    fn new(n: i128, d: i128) -> Option<Self> {
        fn gcd(mut a: u128, mut b: u128) -> u128 {
            while let Some(r) = a.checked_rem(b) {
                a = b;
                b = r;
            }
            a.max(1)
        }
        let (n, d) = if d < 0 { (n.checked_neg()?, d.checked_neg()?) } else { (n, d) };
        let g = i128::try_from(gcd(n.unsigned_abs(), d.unsigned_abs())).ok()?;
        Some(Self(n.checked_div(g)?, d.checked_div(g)?))
    }
    fn int(n: i64) -> Self {
        Self(i128::from(n), 1)
    }
    fn ceil(self) -> Option<i128> {
        self.0.checked_neg()?.checked_div_euclid(self.1)?.checked_neg()
    }
    fn add(self, o: Self) -> Option<Self> {
        Self::new(self.0.checked_mul(o.1)?.checked_add(o.0.checked_mul(self.1)?)?, self.1.checked_mul(o.1)?)
    }
    fn sub(self, o: Self) -> Option<Self> {
        Self::new(self.0.checked_mul(o.1)?.checked_sub(o.0.checked_mul(self.1)?)?, self.1.checked_mul(o.1)?)
    }
    fn mul(self, o: Self) -> Option<Self> {
        Self::new(self.0.checked_mul(o.0)?, self.1.checked_mul(o.1)?)
    }
    fn div(self, o: Self) -> Option<Self> {
        Self::new(self.0.checked_mul(o.1)?, self.1.checked_mul(o.0)?)
    }
    fn scale(self, k: i64) -> Option<Self> {
        Some(Self(self.0.checked_mul(i128::from(k))?, self.1))
    }
    fn lt(self, o: Self) -> Option<bool> {
        Some(self.0.checked_mul(o.1)? < o.0.checked_mul(self.1)?)
    }
}

#[derive(Clone, Copy)]
struct PlgCorner {
    x: PlgRat,
    y: PlgRat,
}

/// Rasterize one source texel's destination footprint. The ordering is deliberately taken on
/// the unscaled destination parallelogram and then applied to the scaled texel parallelogram:
/// win32k classifies before dividing the edge vectors, and the nonmonotonic order that can
/// produce is part of the measured output. (None where the exact arithmetic overflows: the
/// texel writes nothing.)
fn plg_texel_spans(
    pts: [(i64, i64); 3],
    order: [usize; 4],
    w: i64,
    h: i64,
    i: i64,
    j: i64,
) -> Option<Vec<(i64, i64, i64)>> {
    let [(x0, y0), (x1, y1), (x2, y2)] = pts;
    let edge = |to: i64, from: i64, d: i64| PlgRat::new(i128::from(to).checked_sub(i128::from(from))?, i128::from(d));
    let (ux, uy) = (edge(x1, x0, w)?, edge(y1, y0, w)?);
    let (vx, vy) = (edge(x2, x0, h)?, edge(y2, y0, h)?);
    let corner = |di: i64, dj: i64| -> Option<PlgCorner> {
        let (ii, jj) = (i.checked_add(di)?, j.checked_add(dj)?);
        Some(PlgCorner {
            x: PlgRat::int(x0).add(ux.scale(ii)?)?.add(vx.scale(jj)?)?,
            y: PlgRat::int(y0).add(uy.scale(ii)?)?.add(vy.scale(jj)?)?,
        })
    };
    let q = [corner(0, 0)?, corner(1, 0)?, corner(1, 1)?, corner(0, 1)?];
    let slope_of = |a: usize, b: usize| -> Option<PlgRat> {
        let uedge = matches!((a, b), (0, 1) | (1, 0) | (2, 3) | (3, 2));
        let vedge = matches!((a, b), (0, 3) | (3, 0) | (1, 2) | (2, 1));
        if uedge {
            if uy.0 != 0 { ux.div(uy) } else { Some(PlgRat::int(0)) }
        } else if vedge {
            if vy.0 != 0 { vx.div(vy) } else { Some(PlgRat::int(0)) }
        } else {
            None
        }
    };
    let [s0, s1, s2, s3] = order;
    let at = |k: usize| q.get(k).copied();
    let (q0, q1, q2, q3) = (at(s0)?, at(s1)?, at(s2)?, at(s3)?);
    let yb = [q0.y.ceil()?, q1.y.ceil()?, q2.y.ceil()?, q3.y.ceil()?];
    let eval = |from: PlgCorner, scan: i128, slope: PlgRat| -> Option<PlgRat> {
        from.x.add(PlgRat(scan, 1).sub(from.y)?.mul(slope)?)
    };
    let (e01, e02, e13, e23) = (slope_of(s0, s1)?, slope_of(s0, s2)?, slope_of(s1, s3)?, slope_of(s2, s3)?);
    let [yb0, yb1, yb2, yb3] = yb;
    let (mut x0, mut x1) = (eval(q0, yb0, e01)?, eval(q0, yb0, e02)?);
    let (mut x2, mut x3) = (eval(q1, yb1, e13)?, eval(q2, yb2, e23)?);
    // (the span between two edge positions: its row, its first column and its width)
    let span = |y: i128, a: PlgRat, b: PlgRat| -> Option<(i128, i128, i128)> {
        let (lo, hi) = if a.lt(b)? { (a, b) } else { (b, a) };
        let lo = lo.ceil()?;
        Some((y, lo, hi.ceil()?.checked_sub(lo)?))
    };
    let mut spans = Vec::new();
    let mut y = yb0;
    while y < yb1 {
        spans.push(span(y, x0, x1)?);
        x0 = x0.add(e01)?;
        x1 = x1.add(e02)?;
        y = y.checked_add(1)?;
    }
    while y < yb2 {
        spans.push(span(y, x2, x1)?);
        x2 = x2.add(e13)?;
        x1 = x1.add(e02)?;
        y = y.checked_add(1)?;
    }
    while y < yb3 {
        spans.push(span(y, x2, x3)?);
        x2 = x2.add(e13)?;
        x3 = x3.add(e23)?;
        y = y.checked_add(1)?;
    }
    Some(spans.into_iter().filter_map(|(y, x, width)| {
        let (y, x, width) = (i64::try_from(y).ok()?, i64::try_from(x).ok()?, i64::try_from(width).ok()?);
        (width > 0).then_some((y, x, width))
    }).collect())
}

/// win32k's vBound for the parallelogram a b c d (d opposite a): the bounding box of the four
/// corners, taken by opposite-corner pairs — the pair index is the xor of two orientation
/// comparisons (pair 0 is a and d, pair 1 is b and c), so the box need not be the geometric
/// min/max box for every winding (MEASURED: the clip sweeps transition exactly at this box
/// inflated by one pixel on the right and bottom)
fn plg_vbound([a, b, c, d]: [(i64, i64); 4]) -> (i64, i64, i64, i64) {
    let fx = (b.0 <= d.0) != (b.0 > a.0);
    let fy = (b.1 <= d.1) != (b.1 > a.1);
    let (mut l, mut r) = if fx { (b.0, c.0) } else { (a.0, d.0) };
    let (mut t, mut bot) = if fy { (b.1, c.1) } else { (a.1, d.1) };
    if l > r {
        (l, r) = (r, l);
    }
    if t > bot {
        (t, bot) = (bot, t);
    }
    (l, t, r, bot)
}

// Source unit cells run along the opposite destination axis. Clip the
// interval of edges first, keeping the original anchor for the offset.
fn turn_axis(anchor: i64, end: i64, limit: i64) -> impl Iterator<Item = (i64, i64)> {
    (anchor.min(end).max(0)..anchor.max(end).min(limit)).map(move |p| {
        let offset = if end > anchor { p.wrapping_sub(anchor) } else { anchor.wrapping_sub(1).wrapping_sub(p) };
        (p, offset)
    })
}

// A masked rectangle samples the centers even when shrinking. A negative
// extent mirrors the colors, leaving the mask in device order.
fn masked_axis(origin: i64, extent: i64, size: i64, limit: i64) -> impl Iterator<Item = (i64, i64)> {
    let left = if extent < 0 { origin.saturating_add(extent).saturating_add(1) } else { origin };
    let length = extent.saturating_abs();
    (left.max(0)..left.saturating_add(length).min(limit)).map(move |x| {
        let i = i128::from(x.wrapping_sub(left));
        let num = i.wrapping_mul(2).wrapping_add(1).wrapping_mul(i128::from(size));
        let pos = num.checked_div(i128::from(length).wrapping_mul(2)).unwrap_or_default();
        (x, i64::try_from(pos).unwrap_or_default())
    })
}

/// PlgBlt's forward scan conversion: every source texel is a small parallelogram, scan-converted
/// in destination space in row-major source order. Later texels overwrite earlier ones where the
/// integerized footprints overlap.
///
/// The writer clips the spans through the effective clip region's scans intersected with the
/// parallelogram's bounding box inflated by one on the right and bottom — but only when the scan
/// does not already cover that box; a covering scan writes freely within itself (MEASURED by the
/// clip sweeps: the suppression of fringe endpoint pixels vanishes exactly when the clip rect
/// grows to cover the inflated box). The surface is a single scan here. And the write loop
/// abandons the rest of a span at the first pixel landing outside the bitmap's memory rather
/// than skipping it, so a span starting left of the first row loses its in-bounds tail too.
/// (None where the coordinates' arithmetic overflows: nothing more is written.)
fn plg_forward(
    pts: [(i64, i64); 3],
    sx: i64,
    sy: i64,
    w: i64,
    h: i64,
    srcw: i64,
    srch: i64,
    dstw: i64,
    dsth: i64,
    bottom_up: bool,
    mut put: impl FnMut(i64, i64, i64, i64),
) -> Option<()> {
    let [(x0, y0), (x1, y1), (x2, y2)] = pts;
    let (ux, uy, vx, vy) = (x1.checked_sub(x0)?, y1.checked_sub(y0)?, x2.checked_sub(x0)?, y2.checked_sub(y0)?);
    if ux.checked_mul(vy)? == uy.checked_mul(vx)? {
        return Some(());
    }
    let far = (x1.checked_add(vx)?, y1.checked_add(vy)?);
    let full = [(x0, y0), (x1, y1), far, (x2, y2)];
    let mut order = [0usize, 1, 2, 3];
    order.sort_by_key(|&k| full.get(k).map(|&(x, y)| (y, x)));
    let (l, t) = (sx.max(0), sy.max(0));
    let (r, b) = (sx.checked_add(w)?.min(srcw), sy.checked_add(h)?.min(srch));
    let (bl, bt, br, bb) = plg_vbound([(x0, y0), (x1, y1), (x2, y2), far]);
    let (br1, bb1) = (br.checked_add(1)?, bb.checked_add(1)?);
    let cover = 0 <= bl && dstw >= br1 && 0 <= bt && dsth >= bb1;
    let (xw0, xw1, yw0, yw1) = if cover {
        (0, dstw, 0, dsth)
    } else {
        (bl.max(0), br1.min(dstw), bt.max(0), bb1.min(dsth))
    };
    let size = dstw.checked_mul(dsth)?;
    for syabs in t..b {
        for sxabs in l..r {
            let (i, j) = (sxabs.checked_sub(sx)?, syabs.checked_sub(sy)?);
            for (y, x, width) in plg_texel_spans(pts, order, w, h, i, j).unwrap_or_default() {
                if y < yw0 || y >= yw1 {
                    continue;
                }
                for xx in x..x.checked_add(width)? {
                    let row = if bottom_up { dsth.checked_sub(1)?.checked_sub(y)? } else { y };
                    let mem = row.checked_mul(dstw)?.checked_add(xx)?;
                    if !(0..size).contains(&mem) {
                        break;
                    }
                    if xx >= xw0 && xx < xw1 {
                        put(xx, y, i, j);
                    }
                }
            }
        }
    }
    Some(())
}

/// s * a / 255 + d * (255 - a) / 255 for one 8 bit channel
pub fn mix(s: u32, d: u32, a: u32) -> u32 {
    hit(clause::GDI_ALPHA_ROUND);
    (s * a + d * (255 - a) + 127) / 255
}

/// 0xAARRGGBB channels of a 32 bpp value
fn ch(v: u32, i: u32) -> u32 {
    v >> (8 * i) & 255
}

/// AlphaBlend of one pixel: source and destination as 32 bpp values (BGRA)
pub fn alpha(s: u32, d: u32, sca: u32, per_pixel: bool) -> u32 {
    if !per_pixel {
        let mut r = 0;
        hit(clause::GDI_ALPHA_CONSTANT);
        for i in 0..4 {
            r |= mix(ch(s, i), ch(d, i), sca) << (8 * i);
        }
        return r;
    }
    hit(clause::GDI_ALPHA_PERPIXEL);
    let sa = ch(s, 3);
    if sa == 255 {
        // MEASURED: an opaque source pixel blends as with the constant alpha alone
        hit(clause::GDI_ALPHA_OPAQUE);
        return alpha(s, d, sca, false);
    }
    // the source scaled by the constant alpha, then source over destination; the channels are
    // added as one 32 bit word (MEASURED: a channel over 255 carries into the next one)
    hit(clause::GDI_ALPHA_CARRY);
    let sa = (sa * sca + 127) / 255;
    let mut r = 0u32;
    for i in 0..4 {
        let sc = (ch(s, i) * sca + 127) / 255;
        r = r.wrapping_add((sc + (ch(d, i) * (255 - sa) + 127) / 255) << (8 * i));
    }
    r
}

pub fn op(g: &mut Gdi, op: &Op, out: &mut Vec<String>) -> Res<bool> {
    let t0 = op.tok[0].as_str();
    if !matches!(t0, "alphablend" | "transparent" | "gradrect" | "gradtri" | "maskblt" | "plgblt" | "halftone") {
        return Ok(false);
    }
    let k = n(op, 1)? as usize;
    let d = slot(g, op, 1)?;
    if d.ext.mapped() {
        return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
    }
    match t0 {
        "alphablend" | "transparent" => {
            let (x, y, w, h) = (n32(op, 2)?, n32(op, 3)?, n32(op, 4)?, n32(op, 5)?);
            let s = slot(g, op, 6)?;
            let (sx, sy, sw, sh) = (n32(op, 7)?, n32(op, 8)?, n32(op, 9)?, n32(op, 10)?);
            let (sca, pp, key) = if t0 == "alphablend" { (n(op, 11)? as u32, n(op, 12)? != 0, 0) } else { (0, false, color(op.tok.get(11).ok_or(Fail::Bad)?).ok_or(Fail::Bad)?) };
            if w <= 0 || h <= 0 || sw <= 0 || sh <= 0 {
                if t0 == "transparent" {
                    // MEASURED: any extent of 0 or less fails, drawing nothing
                    hit(clause::GDI_TRANS_EXTENTS);
                    out.push("ret 0".into());
                    return Ok(true);
                }
                // MEASURED: a negative source extent fails; then any extent of 0 succeeds
                // drawing nothing; then a negative destination extent fails
                hit(clause::GDI_ALPHA_EXTENTS);
                let ok = sw >= 0 && sh >= 0 && (w == 0 || h == 0 || sw == 0 || sh == 0);
                out.push(format!("ret {}", ok as u8));
                return Ok(true);
            }
            if t0 == "alphablend" {
                hit(clause::GDI_ALPHA_SRCRECT);
                if sx < 0 || sy < 0 || sx + sw > s.s.w || sy + sh > s.s.h {
                    out.push("ret 0".into());
                    return Ok(true);
                }
                if pp && s.s.bpp != 32 {
                    // MEASURED: AC_SRC_ALPHA needs a 32 bpp source
                    hit(clause::GDI_ALPHA_PPFORMAT);
                    out.push("ret 0".into());
                    return Ok(true);
                }
            } else if sx < 0 || sy < 0 || sx + sw > s.s.w || sy + sh > s.s.h {
                // MEASURED: a source rectangle not wholly in the source fails, drawing nothing
                hit(clause::GDI_TRANS_SRCOUT);
                out.push("ret 0".into());
                return Ok(true);
            }
            let at = |i: i32, sn: i32, n: i32, flat: bool| -> i32 {
                if sn == n {
                    return i;
                }
                // MEASURED: the pixel StretchBlt's COLORONCOLOR takes
                hit(if t0 == "alphablend" { clause::GDI_ALPHA_STRETCH } else { clause::GDI_TRANS_STRETCH });
                super::gdi::sample(i, sn, n, flat)
            };
            if s.s.bpp <= 8 || (s.s.bpp == 1) != (d.s.bpp == 1) {
                // MEASURED: sources with a color table (monochrome too) go through their colors
                hit(if t0 == "alphablend" { clause::GDI_ALPHA_FORMATS } else { clause::GDI_TRANS_FORMATS });
            }
            let translate = super::gdi::Translation::for_depth(if t0 == "alphablend" { 32 } else { 0 }, &d.s);
            if t0 == "transparent" && d.s.bpp == 1 {
                hit(clause::GDI_FMT_NEAREST);
                // MEASURED (trans16 runner probes, hundreds of impulses): into a monochrome
                // destination the conversion is the palette's nearer entry by unweighted
                // squared RGB exactly as BitBlt (16 bpp channels expand by bit replication;
                // white iff r+g+b sums to 383 or more) — there is no inversion; the inversion
                // reading was the bit order below. Positionally each row converts into bytes
                // accumulated LSB-first: the covered positions of every memory byte shift in
                // order, so position k of a byte's n-position run lands at bit (8-n)+k, minus
                // one when the run ends before the byte end (a partial flush shifts once
                // more). The bit commits at the memory position that bit belongs to in the
                // surface's MSB-first layout — or vanishes if that position is outside the
                // surface. Keyed-out pixels occupy their shift positions but write nothing.
                // ASM-VERBATIM (win32kfull vTransparentScan 0xf6000, mono-destination branch):
                // each scan runs a shift-register byte machine — the accumulator seeds as
                // destbyte & mask[x0%8] (mask = cumulative MSB bits 00/80/c0/e0/f0/f8/fc/fe),
                // every pixel ORs its converted bit in at bit 7, then the accumulator shifts
                // right one — except when the pixel completes a byte (position %8 == 7), which
                // writes the byte and resets the accumulator to ZERO (interior bytes do not
                // reseed — uncovered positions of any byte the scan touches pollute to 0).
                // A scan ending mid-byte flushes (acc & mask[x%8]) | (dest & ~mask[x%8]).
                // Simulation of this decoding matches the xsweep probe corpus 170/170.
                const MASK: [u8; 8] = [0x00, 0x80, 0xc0, 0xe0, 0xf0, 0xf8, 0xfc, 0xfe];
                let keyq = s.s.from_rgb(key);
                let dsl = filled_mut(&mut g.slots, k)?;
                for j in 0..h {
                    let py = y + j;
                    if py < 0 || py >= dsl.s.h {
                        continue;
                    }
                    let (xlo, xhi) = (x.max(0), (x + w).min(dsl.s.w));
                    if xlo >= xhi {
                        continue;
                    }
                    let mut bits: Vec<u8> = Vec::new();
                    for xx in xlo..xhi {
                        let i = xx - x;
                        let sv = s.s.get(sx + at(i, sw, w, sh == h), sy + at(j, sh, h, sw == w));
                        // MEASURED (trans16 key probes): the key compares in the source's own
                        // quantized space — #010203 keys black pixels out of a 565 source and
                        // #000040 does not. ASM: a keyed-out pixel is not skipped — it ORs in
                        // the destination bit at its own position of the current byte (the
                        // conversion runs on a composite of non-key source over the existing
                        // destination); the byte read there always predates this scan's writes
                        // (only the low bit reaches bit 7 of the accumulator)
                        bits.push(u8::from((if sv == keyq { dsl.s.get(xx, py) } else { dsl.s.from_rgb(s.s.to_rgb(sv)) }) & 1 != 0));
                    }
                    let row = dsl.s.rows.get_mut(usize::try_from(py).ok().ok_or(Fail::Bad)?).ok_or(Fail::Bad)?;
                    let mask = |xx: usize| MASK.get(xx % 8).copied().ok_or(Fail::Bad);
                    let mut xx = usize::try_from(xlo).ok().ok_or(Fail::Bad)?;
                    let mut acc: u8 = row.get(xx / 8).ok_or(Fail::Bad)? & mask(xx)?;
                    for bit in bits {
                        acc |= bit << 7;
                        if xx % 8 == 7 {
                            *row.get_mut(xx / 8).ok_or(Fail::Bad)? = acc;
                            acc = 0;
                        } else {
                            acc >>= 1;
                        }
                        xx = xx.wrapping_add(1);
                    }
                    if xx % 8 != 0 {
                        let m = mask(xx)?;
                        let byte = row.get_mut(xx / 8).ok_or(Fail::Bad)?;
                        *byte = acc & m | *byte & !m;
                    }
                }
                out.push("ret 1".into());
                return Ok(true);
            }
            let dsl = filled_mut(&mut g.slots, k)?;
            for j in 0..h {
                for i in 0..w {
                    let (px, py) = (x + i, y + j);
                    if !dsl.visible(px, py) {
                        continue;
                    }
                    let sv = s.s.get(sx + at(i, sw, w, sh == h), sy + at(j, sh, h, sw == w));
                    let dv = dsl.s.get(px, py);
                    let nv = if t0 == "transparent" {
                        hit(clause::GDI_TRANS_KEY);
                        if s.s.to_rgb(sv) == key {
                            continue;
                        }
                        // MEASURED: through the color, even between equal formats (32 bpp: x = 0)
                        hit(clause::GDI_TRANS_COPY);
                        // MEASURED (monoprobe/matrix/uniform): the conversion itself is the
                        // palette's nearer entry by unweighted squared RGB exactly as BitBlt
                        // does (asm-confirmed: ulGetNearestFromPalentryNoExactMatchFirst sums
                        // per-channel d^2)
                        let cv = dsl.s.from_rgb(s.s.to_rgb(sv));
                        cv
                    } else {
                        // (other formats: as 32 bpp colors, alpha 0)
                        // MEASURED (alpha-palette-*, alpha-stretch-*): a source of another
                        // format blends with alpha 255 when it has a color table or is
                        // stretched, 0 otherwise and at a constant alpha of 255
                        let opaque = (s.s.bpp <= 8 || w != sw || h != sh) && sca < 255;
                        let s32 = match s.s.bpp {
                            32 => sv,
                            _ => s.s.to_rgb(sv) | if opaque { 0xff00_0000 } else { 0 },
                        };
                        let d32 = if dsl.s.bpp == 32 { dv } else { dsl.s.to_rgb(dv) };
                        let r = alpha(s32, d32, sca, pp);
                        if dsl.s.bpp == 32 { r } else { translate.color(&dsl.s, r & 0xffffff)? }
                    };
                    dsl.s.set(px, py, nv);
                }
            }
            out.push("ret 1".into());
        }
        "maskblt" => {
            let (x, y, w, h) = (n32(op, 2)?, n32(op, 3)?, n32(op, 4)?, n32(op, 5)?);
            let s = slot(g, op, 6)?;
            let (sx, sy) = (n32(op, 7)?, n32(op, 8)?);
            let m = if op.tok.get(9).is_some_and(|t| t == "none") { None } else { Some(slot(g, op, 9)?) };
            let (mx, my, rop) = (n32(op, 10)?, n32(op, 11)?, n(op, 12)? as u32);
            if !s.s.same_format(&d.s) {
                hit(clause::GDI_MASK_FORMATS);
            }
            let (fore, back) = ((rop >> 16 & 255) as u8, (rop >> 24) as u8);
            let Some(m) = m else {
                hit(clause::GDI_MASK_NONE);
                let r = g.blt(k, x, y, w, h, Some((n(op, 6)? as usize, sx, sy)), rop & 0xffffff, false)?;
                out.push(format!("ret {}", r as u8));
                return Ok(true);
            };
            let (mut x, mut y, mut w, mut h, mut sx, mut sy, mut mx, mut my) = (x, y, w, h, sx, sy, mx, my);
            if w < 0 || h < 0 {
                // MEASURED: a negative width or height moves the destination, source and mask
                // origins back by it and draws unmirrored
                hit(clause::GDI_MASK_NEGATIVE);
                if w < 0 {
                    (x, sx, mx, w) = (x + w, sx + w, mx + w, -w);
                }
                if h < 0 {
                    (y, sy, my, h) = (y + h, sy + h, my + h, -h);
                }
            }
            if w == 0 || h == 0 {
                // MEASURED: nothing to draw, and the call succeeds
                hit(clause::GDI_MASK_EMPTY);
                out.push("ret 1".into());
                return Ok(true);
            }
            // MEASURED: nothing lands where the destination and the source overlap: the call
            // succeeds; otherwise the mask must hold the whole rectangle
            hit(clause::GDI_MASK_OUTSIDE);
            let lands = |p: i32, sp: i32, e: i32, de: i32, se: i32| (-p).max(-sp).max(0) < e.min(de - p).min(se - sp);
            if lands(x, sx, w, d.s.w, s.s.w) && lands(y, sy, h, d.s.h, s.s.h) && (mx < 0 || my < 0 || mx + w > m.s.w || my + h > m.s.h) {
                out.push("ret 0".into());
                return Ok(true);
            }
            hit(clause::GDI_MASK_ROP4);
            let pv = match &d.brush {
                Brush::Solid(c) => d.s.from_rgb(*c),
                _ => return Err(Fail::Unmodeled(open::GDI_SHAPE_BRUSH)),
            };
            let tr = super::gdi::Translation::for_depth(s.s.bpp, &d.s);
            let dsl = filled_mut(&mut g.slots, k)?;
            let mask = dsl.s.mask();
            for j in 0..h {
                for i in 0..w {
                    let (px, py) = (x + i, y + j);
                    if !dsl.visible(px, py) {
                        continue;
                    }
                    if sx + i < 0 || sy + j < 0 || sx + i >= s.s.w || sy + j >= s.s.h || mx + i >= m.s.w || my + j >= m.s.h {
                        continue;
                    }
                    let idx = if m.s.get(mx + i, my + j) == 1 { fore } else { back };
                    let dv = dsl.s.get(px, py);
                    dsl.s.set(px, py, rop3(idx, pv, tr.pixel(&s.s, &dsl.s, s.s.get(sx + i, sy + j))?, dv) & mask);
                }
            }
            out.push("ret 1".into());
        }
        "halftone" => {
            hit(clause::GDI_GRAD_HALFTONE);
            filled_mut(&mut g.slots, k)?.ext.palette = super::gdiline::Palette::Halftone;
            out.push("halftone 1".into());
        }
        "gradrect" | "gradtri" => {
            let (mode, from, nv) = match (t0, n(op, 2)?) {
                ("gradtri", _) => (Grad::Triangle, 2, 3),
                (_, 0) => (Grad::H, 3, 2),
                (_, 1) => (Grad::V, 3, 2),
                _ => return Err(Fail::Bad),
            };
            let mut v = [Vert::default(); 3];
            for (i, vi) in v.iter_mut().enumerate().take(nv) {
                let k = from + 6 * i;
                let c16 = |j: usize| -> Res<i64> { n(op, k + j).map(|c| c & 0xffff) };
                *vi = Vert { x: n32(op, k)?, y: n32(op, k + 1)?, c: [c16(2)?, c16(3)?, c16(4)?, c16(5)?] };
            }
            let dsl = filled_mut(&mut g.slots, k)?;
            let ok = gradient(dsl, mode, v)?;
            out.push(format!("ret {}", ok as u8));
        }
        "plgblt" => {
            let p: Vec<i64> = (2..8).map(|i| n(op, i)).collect::<Res<_>>()?;
            let [p0, p1, p2, p3, p4, p5] = <[i64; 6]>::try_from(p).ok().ok_or(Fail::Bad)?;
            let s = slot(g, op, 8)?;
            let (sx, sy, w, h) = (n(op, 9)?, n(op, 10)?, n(op, 11)?, n(op, 12)?);
            if w <= 0 || h <= 0 || sx < 0 || sy < 0 {
                return Err(Fail::Unmodeled(open::GDI_PLG_MAP));
            }
            let ((x0, y0), (ax, ay), (bx, by)) = ((p0, p1), (p2.wrapping_sub(p0), p3.wrapping_sub(p1)), (p4.wrapping_sub(p0), p5.wrapping_sub(p1)));
            let masked = op.tok.len() > 13;
            let quarter = !masked && ax == 0 && by == 0 && ay.unsigned_abs() == w.unsigned_abs() && bx.unsigned_abs() == h.unsigned_abs();
            let direct = matches!(d.s.bpp, 24 | 32) && !d.s.f565
                && !s.s.ddb && !d.s.ddb
                && d.mode == 1 && !s.ext.mapped()
                && sx.saturating_add(w) <= i64::from(s.s.w)
                && sy.saturating_add(h) <= i64::from(s.s.h)
                && i128::from(ax).wrapping_mul(i128::from(by)) != i128::from(ay).wrapping_mul(i128::from(bx));
            let bgr = direct && matches!(s.s.bpp, 24 | 32) && !s.s.f565;
            let expand = direct && quarter && s.s.bpp == 16 && super::arch() == 32;
            if masked || !s.s.same_format(&d.s) {
                hit(clause::GDI_PLG_MAP);
                if !bgr && !expand {
                    return Err(Fail::Unmodeled(open::GDI_PLG_MAP));
                }
                // Surf reads 24-bit pixels with a zero high byte and writes
                // only their three BGR bytes. The footprint stays the same.
                if !masked && bgr {
                    hit(clause::GDI_PLG_BGR);
                }
            }
            let mask = if masked {
                if super::arch() != 32 || op.tok.len() != 16 {
                    return Err(Fail::Unmodeled(open::GDI_PLG_MAP));
                }
                let m = slot(g, op, 13)?.s;
                let (mx, my) = (n(op, 14)?, n(op, 15)?);
                if m.ddb || m.bpp != 1 || mx < 0 || my < 0
                    || mx.saturating_add(w) > i64::from(m.w) || my.saturating_add(h) > i64::from(m.h)
                {
                    return Err(Fail::Unmodeled(open::GDI_PLG_MAP));
                }
                Some((m, mx, my))
            } else {
                None
            };
            let rectangle = ay == 0 && bx == 0 && ax != 0 && by != 0;
            let bottom_up = masked && !d.s.topdown;
            let dsl = filled_mut(&mut g.slots, k)?;
            let (dw, dh) = (i64::from(dsl.s.w), i64::from(dsl.s.h));
            // MEASURED (plgprobe2): a source rectangle reaching past the source bitmap is no
            // error — the pixels whose source position lands outside the bitmap are not
            // written (the destination keeps its value)
            let mut put = |x: i64, y: i64, u: i64, v: i64| {
                if let Some((m, mx, my)) = &mask {
                    let (Ok(i), Ok(j)) = (i32::try_from(mx.wrapping_add(u)), i32::try_from(my.wrapping_add(v))) else { return };
                    if m.get(i, j) == 0 {
                        return;
                    }
                }
                let u = if rectangle && ax < 0 { w.wrapping_sub(1).wrapping_sub(u) } else { u };
                let v = if rectangle && by < 0 { h.wrapping_sub(1).wrapping_sub(v) } else { v };
                let (x, y) = (x as i32, y as i32);
                let (Some(su), Some(sv)) = (sx.checked_add(u), sy.checked_add(v)) else { return };
                if dsl.visible(x, y) && su >= 0 && sv >= 0 && su < i64::from(s.s.w) && sv < i64::from(s.s.h) {
                    // (in the source bitmap, so in i32)
                    if let (Ok(su), Ok(sv)) = (i32::try_from(su), i32::try_from(sv)) {
                        let pixel = s.s.get(su, sv);
                        dsl.s.set(x, y, if expand { s.s.to_rgb(pixel) } else { pixel });
                    }
                }
            };
            if rectangle && masked {
                for (y, v) in masked_axis(y0, by, h, dh) {
                    for (x, u) in masked_axis(x0, ax, w, dw) {
                        put(x, y, u, v);
                    }
                }
            } else if rectangle {
                // Rectangular PlgBlt follows the same sampling and shrink modes.
                hit(clause::GDI_PLG_RECT);
                let Ok(source) = usize::try_from(n(op, 8)?) else { return Err(Fail::Bad) };
                let coord = |v| i32::try_from(v).ok().ok_or(Fail::Bad);
                g.stretch(k, coord(x0)?, coord(y0)?, coord(ax)?, coord(by)?, source,
                    coord(sx)?, coord(sy)?, coord(w)?, coord(h)?, 0xcc0020)?;
            } else if quarter && (bgr || expand) && super::arch() == 32 {
                hit(clause::GDI_PLG_TURN);
                for (y, u) in turn_axis(y0, p3, dh) {
                    for (x, v) in turn_axis(x0, p4, dw) {
                        put(x, y, u, v);
                    }
                }
            } else if quarter {
                // MEASURED: a quarter turn of the source's size: each destination pixel takes the
                // source pixel under its center
                hit(clause::GDI_PLG_TURN);
                let dd = ax * by - ay * bx;
                let twice = 2 * dd;
                for y in (y0 - h - 1)..=(y0 + w + 1) {
                    for x in (x0 - h - 1)..=(x0 + w + 1) {
                        let (dx, dy) = (2 * (x - x0) + 1, 2 * (y - y0) + 1);
                        let u = (w * (dx * by - dy * bx)).div_euclid(twice);
                        let v = (h * (ax * dy - ay * dx)).div_euclid(twice);
                        if (0..w).contains(&u) && (0..h).contains(&v) {
                            put(x, y, u, v);
                        }
                    }
                }
            } else {
                // win32k's scan conversion is forward, not pointwise inverse: every source
                // texel is its own small parallelogram, rasterized in destination space in
                // row-major source order; overlaps are overwritten by the later texel
                hit(clause::GDI_PLG_FORWARD);
                // (an overflow of the parallelogram's arithmetic writes no more)
                let _ = plg_forward(
                    [(x0, y0), (p2, p3), (p4, p5)],
                    sx,
                    sy,
                    w,
                    h,
                    i64::from(s.s.w),
                    i64::from(s.s.h),
                    dw,
                    dh,
                    bottom_up,
                    |x, y, u, v| put(x, y, u, v),
                );
            }

            out.push("ret 1".into());
        }
        _ => return Err(Fail::Bad),
    }
    Ok(true)
}

/// GradientFill's modes
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grad {
    H,
    V,
    Triangle,
}

/// a TRIVERTEX in device coordinates: red, green, blue, alpha (16 bit)
#[derive(Clone, Copy, Default, Debug)]
pub struct Vert {
    pub x: i32,
    pub y: i32,
    pub c: [i64; 4],
}

/// MEASURED: the 4x4 ordered dither of 16 bpp gradients
pub const BAYER4: [[i64; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// how a gradient's channel value (a 16 bit fraction num / den, den > 0) becomes 8 bits
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Round {
    /// rectangles: the value truncated (MEASURED, GDI.GRAD.RECTH)
    Floor,
    /// triangles: red, green and blue vertex values above 0xff00 count as 0xff00, then the
    /// value rounds to 16 bits, halves up, then truncates (MEASURED, GDI.GRAD.TRIROUND)
    Nearest16,
}

/// a gradient channel as 8 bits
pub fn c8(num: i64, den: i64, r: Round) -> u32 {
    let v = match r {
        Round::Floor => num.div_euclid(den),
        Round::Nearest16 => (2 * num + den).div_euclid(2 * den),
    };
    (v >> 8) as u8 as u32
}

/// one pixel of a gradient whose channel `i` (red, green, blue, alpha) is `num(i) / den`
/// (16 bit), in `s`'s format; None where it is not known yet
fn grad_pixel(s: &super::gdi::Surf, inv: Option<(&Table, bool)>, num: impl Fn(usize) -> i64, den: i64, r: Round, x: i32, y: i32) -> Res<u32> {
    let (num, den) = (|i: usize| if den < 0 { -num(i) } else { num(i) }, den.abs());
    let c = |i: usize| c8(num(i), den, r);
    match (s.bpp, r) {
        (32, _) => Ok(c(3) << 24 | c(0) << 16 | c(1) << 8 | c(2)),
        (24, _) => Ok(c(0) << 16 | c(1) << 8 | c(2)),
        (16, _) => {
            hit(clause::GDI_GRAD_DITHER16);
            let d = BAYER4[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize];
            // (the 16 bit value as the format's 8 bit channels take it, GDI.GRAD.RECTH or
            // GDI.GRAD.TRIROUND)
            let v16 = |i: usize| match r {
                Round::Floor => num(i) / den,
                Round::Nearest16 => (2 * num(i) + den).div_euclid(2 * den),
            };
            // (5 bits from 1/128 steps; 5-6-5's green, 6 bits from 1/64 steps)
            let cn = |i: usize, unit: i64, max: i64| dither16(v16(i), d, unit, max);
            Ok(if s.f565 { cn(0, 128, 31) << 11 | cn(1, 64, 63) << 5 | cn(2, 128, 31) } else { cn(0, 128, 31) << 10 | cn(1, 128, 31) << 5 | cn(2, 128, 31) })
        }
        (1 | 4 | 8, _) => {
            hit(clause::GDI_GRAD_INDEXED);
            let (inv, halftone) = inv.ok_or(Fail::Bad)?;
            let six = s.bpp == 8 && halftone;
            let m = if six { &DITHER6 } else { &DITHER3 };
            let d = i64::from(m[y.rem_euclid(16) as usize][x.rem_euclid(16) as usize]);
            // (each channel to a 5 bit cell of GDI's inverse color table)
            let cell = |i: usize| -> u8 { cell5(s.bpp == 1, six, i64::from(c(i)), d) };
            // (a cell GDI's table builder never writes: Windows reads what that memory held.
            // FITTED: zero — most hole reads in the goldens are zero; the nonzero ones, which
            // differ between the x86 and x86-64 executors, are recycled pool memory)
            let v = match inv.get(Cell::of(cell(0), cell(1), cell(2))) {
                Some(v) => v,
                None => {
                    super::approx(open::GDI_GRAD_HOLE)?;
                    0
                }
            };
            Ok(u32::from(v))
        }
        _ => Err(Fail::Bad),
    }
}

/// GDI.GRAD.DITHER16: a 16 bit channel value `v16` as `max`'s bits, in steps of `unit`, with the
/// 4x4 matrix's value `d` added before the sixteenth is taken
pub fn dither16(v16: i64, d: i64, unit: i64, max: i64) -> u32 {
    u32::try_from(((v16 / unit + d) / 16).clamp(0, max)).unwrap_or(0)
}

/// GDI.GRAD.INDEXED, GDI.GRAD.HALFTONE: an 8 bit channel `v` with the 16x16 matrix's value `d`
/// as the 5 bit cell of GDI's inverse table: 1 bpp black or white, a halftone palette 6 levels,
/// otherwise 0, 128 or 255
pub fn cell5(mono: bool, six: bool, v: i64, d: i64) -> u8 {
    if mono {
        if v + 2 * d >= 255 { 31 } else { 0 }
    } else if six {
        // (6 levels: 0, 51, .. 204 by 51s, 255 from 255 on)
        u8::try_from(if v + d >= 255 { 255 } else { 51 * ((v + d) / 51) } >> 3).unwrap_or(0)
    } else {
        match v + d {
            ..=127 => 0,
            128..=254 => 16,
            _ => 31,
        }
    }
}

/// the 16x16 ordered dither of 8 bpp gradients with a halftone palette selected (clean-room
/// note on win32kfull)
pub const DITHER6: [[u8; 16]; 16] = [
    [3, 28, 9, 35, 4, 30, 11, 36, 3, 29, 10, 35, 5, 30, 11, 37],
    [41, 16, 48, 22, 43, 17, 49, 24, 42, 16, 48, 22, 43, 18, 50, 24],
    [6, 32, 0, 25, 8, 33, 1, 27, 6, 32, 0, 26, 8, 34, 2, 27],
    [44, 19, 38, 12, 46, 20, 40, 14, 45, 19, 38, 13, 46, 21, 40, 14],
    [5, 31, 12, 37, 4, 29, 10, 36, 6, 31, 12, 38, 4, 30, 10, 36],
    [44, 18, 50, 24, 42, 16, 48, 23, 44, 18, 50, 25, 42, 17, 49, 23],
    [8, 34, 2, 28, 7, 32, 0, 26, 9, 34, 2, 28, 7, 33, 1, 26],
    [47, 21, 40, 15, 45, 20, 39, 13, 47, 22, 41, 15, 46, 20, 39, 14],
    [3, 29, 9, 35, 5, 30, 11, 37, 3, 28, 9, 35, 4, 30, 11, 36],
    [41, 16, 48, 22, 43, 17, 49, 24, 41, 15, 47, 22, 43, 17, 49, 23],
    [6, 32, 0, 25, 8, 33, 1, 27, 6, 31, 0, 25, 7, 33, 1, 27],
    [45, 19, 38, 13, 46, 21, 40, 14, 44, 19, 38, 12, 46, 20, 39, 14],
    [5, 31, 12, 37, 4, 29, 10, 36, 5, 31, 11, 37, 3, 29, 10, 35],
    [44, 18, 50, 25, 42, 17, 49, 23, 43, 18, 50, 24, 42, 16, 48, 23],
    [9, 34, 2, 28, 7, 33, 1, 26, 8, 34, 2, 27, 7, 32, 0, 26],
    [47, 21, 41, 15, 45, 20, 39, 13, 47, 21, 40, 15, 45, 19, 39, 13],
];

/// the 16x16 ordered dither of gradients into color tables (clean-room note on win32kfull,
/// copied as it is: 126 four times, no 127)
pub const DITHER3: [[u8; 16]; 16] = [
    [8, 72, 24, 88, 12, 76, 28, 92, 9, 73, 25, 89, 13, 77, 29, 93],
    [104, 40, 120, 56, 108, 44, 124, 60, 105, 41, 121, 57, 109, 45, 125, 61],
    [16, 80, 0, 64, 20, 84, 4, 68, 17, 81, 1, 65, 21, 85, 5, 69],
    [112, 48, 96, 32, 116, 52, 100, 36, 113, 49, 97, 33, 117, 53, 101, 37],
    [14, 78, 30, 94, 10, 74, 26, 90, 15, 79, 31, 95, 11, 75, 27, 91],
    [110, 46, 126, 62, 106, 42, 122, 58, 111, 47, 126, 63, 107, 43, 123, 59],
    [22, 86, 6, 70, 18, 82, 2, 66, 23, 87, 7, 71, 19, 83, 3, 67],
    [118, 54, 102, 38, 114, 50, 98, 34, 119, 55, 103, 39, 115, 51, 99, 35],
    [9, 73, 25, 89, 13, 77, 29, 93, 8, 72, 24, 88, 12, 76, 28, 92],
    [105, 41, 121, 57, 109, 45, 125, 61, 104, 40, 120, 56, 108, 44, 124, 60],
    [17, 81, 1, 65, 21, 85, 5, 69, 16, 80, 0, 64, 20, 84, 4, 68],
    [113, 49, 97, 33, 117, 53, 101, 37, 112, 48, 96, 32, 116, 52, 100, 36],
    [15, 79, 31, 95, 11, 75, 27, 91, 14, 78, 30, 94, 10, 74, 26, 90],
    [111, 47, 126, 63, 107, 43, 123, 59, 110, 46, 126, 62, 106, 42, 122, 58],
    [23, 87, 7, 71, 19, 83, 3, 67, 22, 86, 6, 70, 18, 82, 2, 66],
    [119, 55, 103, 39, 115, 51, 99, 35, 118, 54, 102, 38, 114, 50, 98, 34],
];


/// x of the edge (x1, y1)-(x2, y2) at row y, followed from its right end
fn edge(y: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    if x2 > x1 {
        x2 + (y - y2) * (x2 - x1) / (y2 - y1)
    } else {
        x1 + (y - y1) * (x2 - x1) / (y2 - y1)
    }
}

/// GradientFill of one rectangle (v[0], v[1]) or triangle into `d`; false when it fails
pub fn gradient(d: &mut Slot, mode: Grad, mut v: [Vert; 3]) -> Res<bool> {
    // (GDI's inverse table of the bitmap's color table, GDI.GRAD.INDEXED)
    let inv = (d.s.bpp <= 8).then(|| super::gdiinvcmap::gradient_table(d.s.bpp, &d.s.pal));
    let halftone = d.ext.palette == super::gdiline::Palette::Halftone;
    let vis = |d: &Slot, x: i32, y: i32| d.visible(x, y);
    match mode {
        Grad::H | Grad::V => {
            hit(if mode == Grad::H { clause::GDI_GRAD_RECTH } else { clause::GDI_GRAD_RECTV });
            // MEASURED: the colors follow the vertices sorted along the gradient
            let (a, b) = if mode == Grad::H { (v[0].x, v[1].x) } else { (v[0].y, v[1].y) };
            if b < a {
                v.swap(0, 1);
            }
            let (l, r) = (v[0].x.min(v[1].x), v[0].x.max(v[1].x));
            let (t, btm) = (v[0].y.min(v[1].y), v[0].y.max(v[1].y));
            let (l, r) = if mode == Grad::H { (v[0].x, v[1].x) } else { (l, r) };
            let (t, btm) = if mode == Grad::V { (v[0].y, v[1].y) } else { (t, btm) };
            for y in t..btm {
                for x in l..r {
                    if !vis(d, x, y) {
                        continue;
                    }
                    let (pos, len) = if mode == Grad::H { ((x - v[0].x) as i64, (v[1].x - v[0].x) as i64) } else { ((y - v[0].y) as i64, (v[1].y - v[0].y) as i64) };
                    let p = grad_pixel(&d.s, inv.as_deref().map(|t| (t, halftone)), |i| v[0].c[i] * (len - pos) + v[1].c[i] * pos, len, Round::Floor, x, y)?;
                    d.s.set(x, y, p);
                }
            }
            Ok(true)
        }
        Grad::Triangle => {
            hit(clause::GDI_GRAD_TRIANGLE);
            v.sort_by_key(|p| p.y);
            hit(clause::GDI_GRAD_TRIROUND);
            for p in v.iter_mut() {
                for c in &mut p.c[..3] {
                    *c = (*c).min(0xff00);
                }
            }
            let det = ((v[2].y - v[1].y) * (v[2].x - v[0].x) - (v[2].x - v[1].x) * (v[2].y - v[0].y)) as i64;
            let (l, r) = (v[0].x.min(v[1].x).min(v[2].x), v[0].x.max(v[1].x).max(v[2].x));
            let (t, b) = (v[0].y.max(0), v[2].y.min(d.s.h));
            if l.max(0) >= r.min(d.s.w) || t >= b {
                return Ok(true);
            }
            if det == 0 {
                return Ok(false);
            }
            for y in t..b {
                let x1 = if y < v[1].y { edge(y, v[0].x, v[0].y, v[1].x, v[1].y) } else { edge(y, v[1].x, v[1].y, v[2].x, v[2].y) };
                let x2 = edge(y, v[0].x, v[0].y, v[2].x, v[2].y);
                for x in x1.min(x2).max(l.max(0))..x1.max(x2).min(r.min(d.s.w)) {
                    if !vis(d, x, y) {
                        continue;
                    }
                    let (px, py) = (x as i64, y as i64);
                    let l1 = (v[1].y - v[2].y) as i64 * (px - v[2].x as i64) - (v[1].x - v[2].x) as i64 * (py - v[2].y as i64);
                    let l2 = (v[2].y - v[0].y) as i64 * (px - v[2].x as i64) - (v[2].x - v[0].x) as i64 * (py - v[2].y as i64);
                    let p = grad_pixel(&d.s, inv.as_deref().map(|t| (t, halftone)), |i| v[0].c[i] * l1 + v[1].c[i] * l2 + v[2].c[i] * (det - l1 - l2), det, Round::Nearest16, x, y)?;
                    d.s.set(x, y, p);
                }
            }
            Ok(true)
        }
    }
}
