//! GDI into DIB sections: an executable specification of PatBlt / BitBlt with the 256 ternary
//! raster operations, brushes, brush origin, clipping and pixel format conversion.
//!
//! Sources (Microsoft Learn): "Ternary Raster Operations" (the operation index is bits 16..23 of
//! the code; result bit = index bit number (P<<2 | S<<1 | D)), "BitBlt function" (format
//! conversion, monochrome rules), "PatBlt function", "Brush Origin", "IntersectClipRect".
//! Where the documentation says nothing, the rule chosen is marked `MEASURED` once Windows'
//! answers confirmed it, or the case is left `unmodeled` (only checked against Windows).

use crate::spec::{clause, open};
use super::{filled, filled_mut, Fail, Res};
use crate::case::{color, num, Op};
use crate::rng::XorShift32;
use crate::spec::hit;
pub use super::gdiline::Draw;
use super::rgn::{Rgn, SetOp, NULLREGION, SIMPLEREGION};

/// ternary raster operation on whole words: each result bit is bit (p<<2|s<<1|d) of `idx`
pub fn rop3(idx: u8, p: u32, s: u32, d: u32) -> u32 {
    let mut r = 0;
    for k in 0..8u32 {
        if idx >> k & 1 == 1 {
            let mp = if k & 4 != 0 { p } else { !p };
            let ms = if k & 2 != 0 { s } else { !s };
            let md = if k & 1 != 0 { d } else { !d };
            r |= mp & ms & md;
        }
    }
    r
}

/// whether the operation's result depends on the source (pattern, destination)
pub fn uses_s(idx: u8) -> bool {
    (idx >> 2 & 0x33) != (idx & 0x33)
}
pub fn uses_p(idx: u8) -> bool {
    (idx >> 4 & 0x0f) != (idx & 0x0f)
}
pub fn uses_d(idx: u8) -> bool {
    (idx >> 1 & 0x55) != (idx & 0x55)
}

/// Sample a 1-bit DIB brush in its realized destination format. A general ROP
/// uses an unsigned starting offset, as do packed targets and short tiles.
fn mono_pattern_pixel(p: &Surf, dest: &Surf, general: bool, (ox, oy): (i32, i32), (x, y): (i32, i32), left: i32) -> u32 {
    let bytes = (dest.bpp / 8).max(1);
    let channels = i64::from(bytes);
    let origin = i64::from(ox);
    let offset = |x| i64::from(x).wrapping_sub(origin).wrapping_mul(channels);
    let u = if general || dest.bpp == 4 || p.w <= 3 {
        let phase = u32::from_ne_bytes(left.wrapping_sub(ox).to_ne_bytes()).wrapping_mul(bytes);
        i64::from(phase).wrapping_add(i64::from(x).wrapping_sub(i64::from(left)).wrapping_mul(channels))
    } else {
        offset(x)
    };
    let row = y.wrapping_sub(oy).rem_euclid(p.h);
    let sample = |col: i64| p.get(i32::try_from(col.rem_euclid(i64::from(p.w))).unwrap_or_default(), row);
    let col = u.div_euclid(channels);
    let v = sample(col);
    let shift = u32::try_from(u.rem_euclid(channels)).unwrap_or_default().wrapping_mul(8);
    let color = p.to_rgb(v);
    if dest.bpp == 24 && shift != 0 {
        let next = p.to_rgb(sample(col.wrapping_add(1)));
        ((color & 0xff_ffff) >> shift) | ((next << 24u32.wrapping_sub(shift)) & 0xff_ffff)
    } else {
        dest.from_rgb(color)
    }
}

fn hatch_foreground(style: i64, x: i32, y: i32, (ox, oy): (i32, i32)) -> bool {
    let x = x.wrapping_sub(ox).rem_euclid(8);
    let y = y.wrapping_sub(oy).rem_euclid(8);
    let (horizontal, vertical, down, up) = (y == 3, x == 4, x == y, x.wrapping_add(y) == 7);
    match style {
        0 => horizontal,
        1 => vertical,
        2 => down,
        3 => up,
        4 => horizontal || vertical,
        5 => down || up,
        _ => false,
    }
}

/// a DIB section: rows top to bottom (whatever the memory order: the model needs none), each
/// `stride` bytes as in memory
#[derive(Clone, Debug, PartialEq)]
pub struct Surf {
    pub w: i32,
    pub h: i32,
    pub bpp: u32,
    pub f565: bool,
    /// memory order of the rows (what `fill` and the executor's memory see)
    pub topdown: bool,
    /// the color table (0xRRGGBB), for bpp <= 8
    pub pal: Vec<u32>,
    pub stride: usize,
    pub rows: Vec<Vec<u8>>,
    /// a device-dependent bitmap (gdiddb.c): rows WORD aligned, top to bottom in memory
    pub ddb: bool,
}

pub fn default_palette(bpp: u32) -> Vec<u32> {
    const VGA: [u32; 16] = [0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xc0c0c0, 0x808080, 0xff0000, 0x00ff00, 0xffff00, 0x0000ff, 0xff00ff, 0x00ffff, 0xffffff];
    match bpp {
        1 => vec![0, 0xffffff],
        4 => VGA.to_vec(),
        8 => (0..256u32).map(|i| ((i >> 5 & 7) * 255 / 7) << 16 | ((i >> 2 & 7) * 255 / 7) << 8 | (i & 3) * 255 / 3).collect(),
        _ => Vec::new(),
    }
}

/// GetDIBits preserves a matching color table. Conversions use the
/// system palette, whose two grays differ in order from our DIB initializer.
fn readback_palette(src: &Surf, bpp: u32) -> Vec<u32> {
    if bpp == src.bpp {
        return src.pal.clone();
    }
    if bpp == 8 {
        let mut pal = vec![0, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xc0c0c0, 0xc0dcc0, 0xa6caf0];
        pal.extend((10..246u32).map(|i| (i & 7) << 21 | (i & 56) << 10 | i & 192));
        pal.extend([0xfffbf0, 0xa0a0a4, 0x808080, 0xff0000, 0x00ff00, 0xffff00, 0x0000ff, 0xff00ff, 0x00ffff, 0xffffff]);
        return pal;
    }
    let mut pal = default_palette(bpp);
    if bpp == 4 {
        pal.swap(7, 8);
    }
    pal
}

impl Surf {
    pub fn new(w: i32, h: i32, bpp: u32, f565: bool, topdown: bool, pal: Vec<u32>) -> Surf {
        let stride = ((w as usize * bpp as usize + 31) / 32) * 4;
        Surf { w, h, bpp, f565, topdown, pal, stride, rows: vec![vec![0; stride]; h as usize], ddb: false }
    }
    /// a DDB: 1 bpp black and white, or the screen's format (32 bpp)
    pub fn ddb(w: i32, h: i32, bpp: u32) -> Surf {
        let stride = (w as usize * bpp as usize).div_ceil(16) * 2;
        let pal = if bpp == 1 { vec![0, 0xffffff] } else { Vec::new() };
        Surf { w, h, bpp, f565: false, topdown: true, pal, stride, rows: vec![vec![0; stride]; h as usize], ddb: true }
    }
    pub fn mask(&self) -> u32 {
        if self.bpp == 32 { !0 } else { (1u32 << self.bpp) - 1 }
    }
    pub fn get(&self, x: i32, y: i32) -> u32 {
        let r = &self.rows[y as usize];
        let x = x as usize;
        match self.bpp {
            1 => (r[x / 8] >> (7 - x % 8) & 1) as u32,
            4 => (r[x / 2] >> if x % 2 == 0 { 4 } else { 0 } & 15) as u32,
            8 => r[x] as u32,
            16 => u16::from_le_bytes([r[2 * x], r[2 * x + 1]]) as u32,
            24 => u32::from_le_bytes([r[3 * x], r[3 * x + 1], r[3 * x + 2], 0]),
            _ => u32::from_le_bytes([r[4 * x], r[4 * x + 1], r[4 * x + 2], r[4 * x + 3]]),
        }
    }
    pub fn set(&mut self, x: i32, y: i32, v: u32) {
        let bpp = self.bpp;
        let r = &mut self.rows[y as usize];
        let x = x as usize;
        match bpp {
            1 => {
                let b = 7 - x % 8;
                r[x / 8] = r[x / 8] & !(1 << b) | ((v & 1) as u8) << b;
            }
            4 => {
                let sh = if x % 2 == 0 { 4 } else { 0 };
                r[x / 2] = r[x / 2] & !(15 << sh) | ((v & 15) as u8) << sh;
            }
            8 => r[x] = v as u8,
            16 => r[2 * x..2 * x + 2].copy_from_slice(&(v as u16).to_le_bytes()),
            24 => r[3 * x..3 * x + 3].copy_from_slice(&v.to_le_bytes()[..3]),
            _ => r[4 * x..4 * x + 4].copy_from_slice(&v.to_le_bytes()),
        }
    }
    /// a pixel value as a color (0xRRGGBB)
    pub fn to_rgb(&self, v: u32) -> u32 {
        if self.bpp == 16 {
            hit(clause::GDI_FMT_EXPAND);
        }
        let x5 = |c: u32| c << 3 | c >> 2;
        match self.bpp {
            1 | 4 | 8 => self.pal[v as usize],
            16 | 32 if self.f565 => x5(v >> 11 & 31) << 16 | ((v >> 5 & 63) << 2 | (v >> 5 & 63) >> 4) << 8 | x5(v & 31),
            16 => x5(v >> 10 & 31) << 16 | x5(v >> 5 & 31) << 8 | x5(v & 31),
            _ => v & 0xffffff,
        }
    }
    /// Realize a COLORREF. min_by_key keeps the first entry on an equal distance.
    pub fn from_rgb(&self, c: u32) -> u32 {
        let (r, g, b) = (c >> 16 & 255, c >> 8 & 255, c & 255);
        if self.bpp > 8 {
            hit(clause::GDI_FMT_NARROW);
        }
        match self.bpp {
            1 | 4 | 8 => {
                let distance = |&(_, &e): &(usize, &u32)| {
                    let square = |a: u32, b| a.abs_diff(b).pow(2);
                    square(r, e >> 16 & 255).saturating_add(square(g, e >> 8 & 255)).saturating_add(square(b, e & 255))
                };
                let Some((index, &entry)) = self.pal.iter().enumerate().min_by_key(distance) else { return 0 };
                hit(if entry & 0xffffff == c & 0xffffff { clause::GDI_FMT_EXACT } else { clause::GDI_FMT_CLOSEST });
                u32::try_from(index).unwrap_or_default()
            }
            16 | 32 if self.f565 => (r >> 3) << 11 | (g >> 2) << 5 | b >> 3,
            16 => (r >> 3) << 10 | (g >> 3) << 5 | b >> 3,
            _ => c,
        }
    }
    /// whether raw values carry over unchanged between two surfaces
    pub fn same_format(&self, o: &Surf) -> bool {
        self.bpp == o.bpp && (self.bpp > 8 || self.pal == o.pal) && (!matches!(self.bpp, 16 | 32) || self.f565 == o.f565)
    }
}

/// True-color transfers to 8 bpp use GDI's inverse table, shared with gradients.
/// Build once per transfer. Indexed inputs translate their palette directly.
pub(super) struct Translation(Option<super::gdiinvcmap::Table>);

impl Translation {
    fn new(src: &Surf, dest: &Surf) -> Self {
        Self::for_depth(src.bpp, dest)
    }

    pub(super) fn for_depth(bpp: u32, dest: &Surf) -> Self {
        Self((dest.bpp == 8 && bpp > 8).then(|| super::gdiinvcmap::table(&dest.pal)))
    }

    pub(super) fn pixel(&self, src: &Surf, dest: &Surf, value: u32) -> Res<u32> {
        if src.same_format(dest) {
            hit(clause::GDI_FMT_RAW);
            return Ok(value);
        }
        self.color(dest, src.to_rgb(value))
    }

    /// MaskBlt reads the inverse table's holes as zero (MEASURED: the colormap memory
    /// starts zeroed), unlike gradients where they are still unmodeled.
    pub(super) fn pixel_hole_zero(&self, src: &Surf, dest: &Surf, value: u32) -> Res<u32> {
        match self.pixel(src, dest, value) {
            Err(Fail::Unmodeled(open::GDI_GRAD_HOLE)) => Ok(0),
            r => r,
        }
    }

    pub(super) fn color(&self, dest: &Surf, rgb: u32) -> Res<u32> {
        if let Some(table) = &self.0 {
            hit(clause::GDI_FMT_INVERSE);
            let [b, g, r, _] = rgb.to_le_bytes();
            let cell = super::gdiinvcmap::Cell::of(r >> 3, g >> 3, b >> 3);
            return table.get(cell).map(u32::from).ok_or(Fail::Unmodeled(open::GDI_GRAD_HOLE));
        }
        Ok(dest.from_rgb(rgb))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Brush {
    Solid(u32),
    Hatch(i64, u32),
    Pattern(Surf),
    Null,
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub s: Surf,
    pub text: u32,
    pub bk: u32,
    pub bkmode: i64,
    pub org: (i32, i32),
    /// the clip region (device coordinates), None = no clip region
    pub clip: Option<Rgn>,
    pub brush: Brush,
    /// SetStretchBltMode (a memory DC starts with BLACKONWHITE)
    pub mode: i64,
    /// the state the other GDI modules keep (pen, mapping, path, ...)
    pub ext: Draw,
}

impl Slot {
    /// a new memory DC with this bitmap: black text, white background, opaque, the white stock
    /// brush, BLACKONWHITE
    pub fn new(s: Surf) -> Slot {
        Slot { s, text: 0, bk: 0xffffff, bkmode: 2, org: (0, 0), clip: None, brush: Brush::Solid(0xffffff), mode: 1, ext: Draw::default() }
    }
    /// A solid color absent from a monochrome table uses the background
    /// bit for the DC background itself and its complement for other colors.
    pub(super) fn solid_color(&self, c: u32) -> u32 {
        if self.s.bpp == 1 && !self.s.pal.contains(&c) {
            return self.s.from_rgb(self.bk) ^ u32::from(c != self.bk);
        }
        self.s.from_rgb(c)
    }

    /// whether a device pixel may change (in the bitmap and the clip region)
    pub fn visible(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.s.w && y < self.s.h && self.clip.as_ref().is_none_or(|c| c.contains(x, y))
    }
}

#[derive(Default)]
pub struct Gdi {
    pub slots: [Option<Slot>; 8],
    /// gdirgn.c's region slots
    pub rgns: [Option<Rgn>; 8],
    /// gditext.c's font files added with AddFontMemResourceEx, in order
    pub fonts: Vec<crate::ttf::Parsed>,
}

fn n(op: &Op, i: usize) -> Result<i64, Fail> {
    op.tok.get(i).and_then(|t| num(t)).ok_or(Fail::Bad)
}
fn c(op: &Op, i: usize) -> Result<u32, Fail> {
    op.tok.get(i).and_then(|t| color(t)).ok_or(Fail::Bad)
}

/// slot k of v; Empty when the runner has that slot unset (it prints bad line N and goes on)
pub fn get<T>(v: &[Option<T>], k: i64) -> Result<&T, Fail> {
    match v.get(k as usize) {
        Some(Some(s)) => Ok(s),
        Some(None) => Err(Fail::Empty),
        None => Err(Fail::Bad),
    }
}

/// Destination coordinates and the source spans contributing to them.
/// The last source pixel in a span is the one COLORONCOLOR would select.
/// Mirror only the part of the requested source that exists on the bitmap.
fn stretch_axis(dst: (i32, i32, i32), src: (i32, i32, i32), flat: bool, combine: bool) -> Vec<(i32, std::ops::Range<i32>)> {
    let (x, w, limit) = dst;
    let (sx, sw, source_limit) = src;
    let (start, n) = stretch_bounds(x, w);
    let (origin, sn) = stretch_bounds(sx, sw);
    let mirror = (w < 0) != (sw < 0);
    let left = origin.max(0);
    let right = origin.saturating_add(sn).min(source_limit);
    if left >= right {
        return Vec::new();
    }
    let pick = |i| origin.saturating_add(sample(i, sn, n, flat));
    (start.max(0)..start.saturating_add(n).min(limit)).filter_map(|px| {
        let i = px.saturating_sub(start);
        let last = pick(i);
        if !(left..right).contains(&last) {
            return None;
        }
        let first = if combine && sn > n {
            if i == 0 { left } else { pick(i.saturating_sub(1)).saturating_add(1).max(left) }
        } else {
            last
        };
        let past = last.saturating_add(1);
        let span = if mirror {
            let sum = left.saturating_add(right);
            sum.saturating_sub(past)..sum.saturating_sub(first)
        } else {
            first..past
        };
        Some((px, span))
    }).collect()
}

fn stretch_bounds(start: i32, extent: i32) -> (i32, i32) {
    if extent < 0 {
        (start.saturating_add(extent.saturating_add(1)), extent.saturating_abs())
    } else {
        (start, extent)
    }
}

impl Gdi {
    pub fn new() -> Gdi {
        Self::default()
    }
    fn slot(&mut self, op: &Op, i: usize) -> Result<&mut Slot, Fail> {
        let k = n(op, i)?;
        match self.slots.get_mut(k as usize) {
            Some(Some(s)) => Ok(s),
            Some(None) => Err(Fail::Empty),
            None => Err(Fail::Bad),
        }
    }

    /// runs one op; Ok(true) when it was a GDI op
    pub fn op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        let t0 = op.tok[0].as_str();
        if matches!(t0, "patblt" | "bitblt" | "stretchblt" | "getpixel" | "setpixel" | "clip") && self.slot(op, 1)?.ext.mapped() {
            let sl = self.slot(op, 1)?;
            let pos = sl.ext.pos;
            let Some((d, _)) = super::gdixform::device_op(&mut sl.ext.map, pos, op)? else {
                if t0 == "patblt" && n(op, 6)? == 0xf0_0021 && sl.ext.map.world != super::gdixform::IDENTITY {
                    // MEASURED (draw-4, draw-37, draw-40): PatBlt through a rotating or shearing
                    // world transform fills its parallelogram, corners in 28.4, as a path's fill
                    // (GDI.PATH.FILLFIX; GDI.MAP.DRAWPTS)
                    hit(clause::GDI_MAP_DRAWPTS);
                    let (x, y, w, h) = (n(op, 2)? as i32, n(op, 3)? as i32, n(op, 4)? as i32, n(op, 5)? as i32);
                    let m = &sl.ext.map;
                    let mut q = Vec::new();
                    for c in [(x, y), (x + w, y), (x + w, y + h), (x, y + h)] {
                        let f = m.world_to_fix(c)?;
                        q.push((f.0 as i32, f.1 as i32));
                    }
                    let r = super::rgn::fix_polygon_pixels(&[q], false);
                    for b in r.rects() {
                        sl.fill_shape(b.0, b.1, b.2, b.3)?;
                    }
                    out.push("ret 1".into());
                    return Ok(true);
                }
                return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
            };
            let map = std::mem::take(&mut self.slot(op, 1)?.ext.map);
            let r = self.op(&d, out);
            self.slot(op, 1)?.ext.map = map;
            return r;
        }
        match t0 {
            "dib" => {
                let Ok(k) = usize::try_from(n(op, 1)?) else { return Err(Fail::Bad) };
                let slot = self.slots.get_mut(k).ok_or(Fail::Bad)?;
                let (w, h, bpp) = (n(op, 2)?, n(op, 3)?, n(op, 4)?);
                let mut i = 5;
                let mut topdown = true;
                if op.tok.get(i).is_some_and(|t| t == "td" || t == "bu") {
                    topdown = op.tok[i] == "td";
                    i += 1;
                }
                let f565 = op.tok.get(i).is_some_and(|t| t == "565");
                if f565 {
                    i += 1;
                }
                // MEASURED (probe over bit counts 0..=33, widths -4..=16384, heights -4..=1024
                // and the 565 mask on every depth): the depth is exactly one of 1, 4, 8, 16, 24,
                // 32 — every other value 0..=33 fails with ERROR_INVALID_PARAMETER's 0 — the
                // width positive (0 and the negatives fail), the height positive (0 fails; a
                // negative height flips the row order sign at the API but the executor does not
                // survive its own bookkeeping there, so nothing past zero is measurable). The
                // 565 masks are accepted on 16 and 32 bpp — on 32 the pixels are 565 values in
                // the low bytes of each four-byte cell (probe m32-solid) — and fail on 24; on a
                // paletted depth the executor's color-table branch makes the token inert. Size
                // itself is unbounded up to memory: 16384 x 16384 creates fine.
                if h < 0 {
                    hit(clause::GDI_DIB_PARAMS);
                    return Err(Fail::Unmodeled(open::GDI_DIB_PARAMS));
                }
                hit(clause::GDI_DIB_PARAMS);
                if bpp == 2 {
                    hit(clause::GDI_DIB_TWOBIT);
                }
                if w < 1 || h < 1 || !matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32) || (f565 && bpp == 24) {
                    *slot = None;
                    out.push("dib failed 0".into());
                    return Ok(true);
                }
                let f565 = f565 && bpp > 8;
                let mut pal = default_palette(bpp as u32);
                for (j, t) in op.tok[i..].iter().enumerate().take(pal.len()) {
                    pal[j] = color(t).ok_or(Fail::Bad)?;
                }
                // (a memory DC's defaults: black text, white background, opaque, the white stock brush)
                *slot = Some(Slot::new(Surf::new(w as i32, h as i32, bpp as u32, f565, topdown, pal)));
            }
            "fill" => {
                let seed = n(op, 2)? as u32;
                let s = &mut self.slot(op, 1)?.s;
                let mut r = XorShift32::new(seed);
                // (memory order: a bottom-up DIB's first memory row is the picture's last)
                for m in 0..s.h as usize {
                    let y = if s.topdown { m } else { s.h as usize - 1 - m };
                    for b in s.rows[y].iter_mut() {
                        *b = r.next() as u8;
                    }
                }
            }
            "poke" => {
                let (x, y) = (n(op, 2)? as i32, n(op, 3)? as i32);
                let hex = op.tok.get(4).ok_or(Fail::Bad)?.clone();
                let s = &mut self.slot(op, 1)?.s;
                if s.bpp < 8 || x < 0 || y < 0 || x >= s.w || y >= s.h {
                    return Err(Fail::Bad);
                }
                let bytes = (s.bpp / 8) as usize;
                for i in 0..bytes.min(hex.len() / 2) {
                    s.rows[y as usize][x as usize * bytes + i] = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| Fail::Bad)?;
                }
            }
            "dump" => {
                let k = n(op, 1)?;
                let s = &self.slot(op, 1)?.s;
                out.push(format!("px {} {} {} {}", k, s.w, s.h, s.bpp));
                let bytes = (s.w as usize * s.bpp as usize + 7) / 8;
                for r in &s.rows {
                    out.push(r[..bytes].iter().map(|b| format!("{b:02x}")).collect());
                }
            }
            "brush" => {
                let kind = op.tok.get(2).ok_or(Fail::Bad)?.clone();
                let b = match kind.as_str() {
                    "solid" => Brush::Solid(c(op, 3)?),
                    "hatch" => {
                        let style = op.tok.get(3).and_then(|s| crate::case::windows_long(s)).ok_or(Fail::Bad)?;
                        let color = c(op, 4)?;
                        hit(clause::GDI_BRUSH_HATCH);
                        if !(0..=11).contains(&style) {
                            out.push("brush failed".into());
                            return Ok(true);
                        }
                        Brush::Hatch(i64::from(style), color)
                    }
                    "dib" => {
                        let mut p = self.slot(op, 3)?.s.clone();
                        // (the executor packs the DIB as BI_RGB: a 5-6-5 picture is read as 5-5-5)
                        p.f565 = false;
                        Brush::Pattern(p)
                    }
                    "null" => Brush::Null,
                    _ => return Err(Fail::Bad),
                };
                self.slot(op, 1)?.brush = b;
            }
            "text" => self.slot(op, 1)?.text = c(op, 2)?,
            "bk" => self.slot(op, 1)?.bk = c(op, 2)?,
            "bkmode" => self.slot(op, 1)?.bkmode = n(op, 2)?,
            "org" => {
                let (x, y) = (n(op, 2)? as i32, n(op, 3)? as i32);
                self.slot(op, 1)?.org = (x, y);
            }
            "clip" => {
                let r = (n(op, 2)? as i32, n(op, 3)? as i32, n(op, 4)? as i32, n(op, 5)? as i32);
                hit(clause::GDI_CLIP_INTERSECT);
                if r.0 > r.2 || r.1 > r.3 {
                    // MEASURED: the corners in either order
                    hit(clause::GDI_CLIP_UNORDERED);
                }
                let sl = self.slot(op, 1)?;
                if sl.ext.mapped() {
                    return Err(Fail::Unmodeled(open::GDI_MAP_DRAW));
                }
                let q = Rgn::rect(r.0, r.1, r.2, r.3);
                // MEASURED: COMPLEXREGION (3) whatever the result, but NULLREGION (1) when a clip
                // region was there and the result is empty because the rectangle is, or the
                // clip region was not a single rectangle (an empty one included)
                hit(clause::GDI_CLIP_RESULT);
                let ret = match &sl.clip {
                    None => 3,
                    Some(c) => {
                        hit(clause::GDI_CLIP_AGAIN);
                        let v = c.combine(&q, SetOp::And);
                        let r = if v.kind() == NULLREGION && (c.kind() != SIMPLEREGION || q.kind() == NULLREGION) { 1 } else { 3 };
                        sl.clip = Some(v);
                        r
                    }
                };
                if sl.clip.is_none() {
                    sl.clip = Some(q);
                }
                out.push(format!("clip {ret}"));
            }
            "noclip" => self.slot(op, 1)?.clip = None,
            "mode" => self.slot(op, 1)?.mode = n(op, 2)?,
            "stretchblt" => {
                let v: Vec<i32> = (2..12).filter(|&i| i != 6).map(|i| n(op, i).map(|v| v as i32)).collect::<Result<_, _>>()?;
                let (k, ks) = (n(op, 1)? as usize, n(op, 6)? as usize);
                self.slot(op, 1)?;
                self.slot(op, 6)?;
                let (x, y, w, h, sx, sy, sw, sh, rop) = (v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8] as u32);
                if filled(&self.slots, k)?.mode == 4 {
                    let r = self.stretch_halftone(k, x, y, w, h, ks, sx, sy, sw, sh, rop)?;
                    out.push(format!("ret {}", r as u8));
                } else if w == sw && h == sh {
                    // (an unscaled StretchBlt is BitBlt)
                    hit(clause::GDI_STRETCH_SAME);
                    let r = self.blt(k, x, y, w, h, Some((ks, sx, sy)), rop, false)?;
                    out.push(format!("ret {}", r as u8));
                } else {
                    let r = self.stretch(k, x, y, w, h, ks, sx, sy, sw, sh, rop)?;
                    out.push(format!("ret {}", r as u8));
                }
            }
            "getpixel" | "setpixel" => {
                let (x, y) = (n(op, 2)? as i32, n(op, 3)? as i32);
                let c = if t0 == "setpixel" { Some(c(op, 4)?) } else { None };
                let sl = self.slot(op, 1)?;
                let inside = sl.visible(x, y);
                hit(if c.is_some() { clause::GDI_PIXEL_SET } else { clause::GDI_PIXEL_GET });
                if !inside {
                    out.push("pixel invalid".into());
                } else if let Some(c) = c {
                    if sl.s.bpp == 1 {
                        hit(clause::GDI_PIXEL_SETMONO);
                    }
                    let v = sl.s.from_rgb(c);
                    sl.s.set(x, y, v);
                    out.push(format!("pixel {:06x}", sl.s.to_rgb(v)));
                } else {
                    out.push(format!("pixel {:06x}", sl.s.to_rgb(sl.s.get(x, y))));
                }
            }
            "getdibits" | "setdibits" => {
                let bpp = n(op, 2)? as u32;
                let f565 = op.tok.get(3).is_some_and(|t| t == "565");
                let seed = if t0 == "setdibits" { n(op, if f565 { 4 } else { 3 })? as u32 } else { 0 };
                let sl = self.slot(op, 1)?;
                let (w, h) = (sl.s.w, sl.s.h);
                // MEASURED: GetDIBits to 16 bpp gives the bitmap's own 16 bpp format, else 5-5-5,
                // whatever masks BI_BITFIELDS asks for (pixel golden)
                let f565 = if t0 == "getdibits" && bpp == 16 && f565 {
                    hit(clause::GDI_DIBITS_GET16);
                    sl.s.bpp == 16 && sl.s.f565
                } else {
                    f565
                };
                let pal = if bpp <= 8 && t0 == "getdibits" {
                    hit(clause::GDI_DIBITS_GETPAL);
                    readback_palette(&sl.s, bpp)
                } else {
                    default_palette(bpp)
                };
                let mut o = Surf::new(w, h, bpp, f565, true, pal);
                if (bpp == 1) != (sl.s.bpp == 1) {
                    hit(clause::GDI_BLT_MONO);
                }
                hit(if t0 == "getdibits" { clause::GDI_DIBITS_GET } else { clause::GDI_DIBITS_SET });
                if t0 == "getdibits" {
                    let translate = Translation::new(&sl.s, &o);
                    for y in 0..h {
                        for x in 0..w {
                            let v = sl.s.get(x, y);
                            o.set(x, y, translate.pixel(&sl.s, &o, v)?);
                        }
                    }
                    out.push(format!("dibits {h}"));
                    if !o.pal.is_empty() {
                        let mut line = String::from("pal");
                        for color in &o.pal {
                            line.push_str(&format!(" {color:06x}"));
                        }
                        out.push(line);
                    }
                    let bytes = (w as usize * bpp as usize + 7) / 8;
                    for r in &o.rows {
                        out.push(r[..bytes].iter().map(|b| format!("{b:02x}")).collect());
                    }
                } else {
                    let mut r = XorShift32::new(seed);
                    for row in o.rows.iter_mut() {
                        for b in row.iter_mut() {
                            *b = r.next() as u8;
                        }
                    }
                    let translate = Translation::new(&o, &sl.s);
                    for y in 0..h {
                        for x in 0..w {
                            let v = o.get(x, y);
                            let d = translate.pixel(&o, &sl.s, v)?;
                            sl.s.set(x, y, d);
                        }
                    }
                    out.push(format!("setdibits {h}"));
                }
            }
            "patblt" => {
                let (x, y, w, h, rop) = (n(op, 2)?, n(op, 3)?, n(op, 4)?, n(op, 5)?, n(op, 6)?);
                let k = n(op, 1)? as usize;
                self.slot(op, 1)?;
                let r = self.blt(k, x as i32, y as i32, w as i32, h as i32, None, rop as u32, true)?;
                out.push(format!("ret {}", r as u8));
            }
            "bitblt" => {
                let (x, y, w, h) = (n(op, 2)?, n(op, 3)?, n(op, 4)?, n(op, 5)?);
                let (sx, sy, rop) = (n(op, 7)?, n(op, 8)?, n(op, 9)?);
                let k = n(op, 1)? as usize;
                let ks = n(op, 6)? as usize;
                self.slot(op, 1)?;
                self.slot(op, 6)?;
                let r = self.blt(k, x as i32, y as i32, w as i32, h as i32, Some((ks, sx as i32, sy as i32)), rop as u32, false)?;
                out.push(format!("ret {}", r as u8));
            }
            _ => {
                // (the other GDI modules' ops, one line each)
                for m in [super::gdiline::op, super::gdirgn::op, super::gdixform::op, super::gdipath::op, super::gditext::op, super::gdiblend::op, super::gdiddb::op] {
                    if m(self, op, out)? {
                        return Ok(true);
                    }
                }
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// StretchBlt, scaled: COLORONCOLOR (and any mode when no axis shrinks) samples the source
    /// pixel under each destination pixel's center, floor((2i + 1) * sw / 2w) (Bresenham-like
    /// DDA, golden stretch random-*)
    #[allow(clippy::too_many_arguments)]
    pub fn stretch(&mut self, k: usize, x: i32, y: i32, w: i32, h: i32, ks: usize, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> Res<bool> {
        let dest = filled(&self.slots, k)?;
        let mode = dest.mode;
        if mode == 4 {
            return self.stretch_halftone(k, x, y, w, h, ks, sx, sy, sw, sh, rop);
        }
        let src = &filled(&self.slots, ks)?.s;
        if w < 0 || h < 0 || sw < 0 || sh < 0 {
            hit(clause::GDI_STRETCH_MIRROR);
        }
        if !uses_s(rop.to_le_bytes()[2]) {
            return self.blt(k, x, y, w, h, None, rop, false);
        }
        let combine = matches!(mode, 1 | 2) && (sw.saturating_abs() > w.saturating_abs() || sh.saturating_abs() > h.saturating_abs());
        if combine {
            hit(clause::GDI_STRETCH_COMBINE);
        }
        let outside = |a, n, limit| {
            let (lo, size) = stretch_bounds(a, n);
            lo < 0 || lo.saturating_add(size) > limit
        };
        if outside(sx, sw, src.w) || outside(sy, sh, src.h) {
            hit(clause::GDI_STRETCH_SRCOUT);
        }
        let flat = (w < 0) == (sw < 0) && (h < 0) == (sh < 0) && w.abs_diff(sw) <= 1 && h.abs_diff(sh) <= 1;
        let xs = stretch_axis((x, w, dest.s.w), (sx, sw, src.w), flat, combine);
        let ys = stretch_axis((y, h, dest.s.h), (sy, sh, src.h), flat, combine);
        // Direct copies and the one-pixel adjustment skip absent source pixels.
        // Other ROPs read a source-format bitmap, zero outside the valid spans.
        let visible = |a, n, limit| {
            let (lo, size) = stretch_bounds(a, n);
            let start = lo.max(0);
            (start, lo.saturating_add(size).min(limit).saturating_sub(start))
        };
        let direct = flat || rop.to_le_bytes()[2] == 0xcc;
        let (x0, y0, width, height) = if direct {
            let (Some(&(x0, _)), Some(&(y0, _))) = (xs.first(), ys.first()) else { return Ok(true) };
            (x0, y0, i32::try_from(xs.len()).unwrap_or_default(), i32::try_from(ys.len()).unwrap_or_default())
        } else {
            let (x0, width) = visible(x, w, dest.s.w);
            let (y0, height) = visible(y, h, dest.s.h);
            if width <= 0 || height <= 0 {
                return Ok(true);
            }
            (x0, y0, width, height)
        };
        hit(clause::GDI_STRETCH_SAMPLE);
        // Only the visible part needs storage, even for huge logical rectangles.
        let format = if direct { &dest.s } else { src };
        let mut tmp = Surf::new(width, height, format.bpp, format.f565, true, format.pal.clone());
        let raw = src.same_format(&tmp);
        for (py, rows) in &ys {
            for (px, cols) in &xs {
                let mut value = if mode == 1 { !0 } else { 0 };
                for qy in rows.clone() {
                    for qx in cols.clone() {
                        let v = src.get(qx, qy);
                        let v = if raw { v } else { tmp.from_rgb(src.to_rgb(v)) };
                        value = if mode == 1 { value & v } else { value | v };
                    }
                }
                tmp.set(px.saturating_sub(x0), py.saturating_sub(y0), value);
            }
        }
        let temp = Slot::new(tmp);
        Self::paint(filled_mut(&mut self.slots, k)?, (x0, y0, width, height), Some((&temp, 0, 0)), rop, false)
    }

    /// HALFTONE StretchBlt (MEASURED, issue #655): reduction is a fixed-point box filter plus
    /// an unsharp correction of (box - neighbor) >> 2 per adjacent output pixel (>> 3 when both
    /// axes shrink), all in units of 1/8192 per axis. Weights are a Bresenham split of exactly
    /// 8192 over the window by cumulative coverage, so uniform input reproduces exactly.
    /// Expansion and same size replicate the center sample ((2i + 1) * sn - 1) / (2dn).
    #[allow(clippy::too_many_arguments)]
    fn stretch_halftone(&mut self, k: usize, x: i32, y: i32, w: i32, h: i32, ks: usize, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> Res<bool> {
        let dest = filled(&self.slots, k)?;
        let src = &filled(&self.slots, ks)?.s;
        // the measured pipeline: positive extents, byte-channel formats, source inside the bitmap
        // expansion engages a different, unmeasured resampling filter whenever it mixes with
        // reduction; pure expansion replicates (MEASURED eximp) but is left out with it
        if w <= 0 || h <= 0 || sw <= 0 || sh <= 0 || (w > sw && sh > h) || (h > sh && sw > w) || !src.same_format(&dest.s) || !matches!(src.bpp, 24 | 32) {
            return Err(Fail::Unmodeled(open::GDI_STRETCH_HALFTONE_MISC));
        }
        if sx < 0 || sy < 0 || sx.saturating_add(sw) > src.w || sy.saturating_add(sh) > src.h {
            return Err(Fail::Unmodeled(open::GDI_STRETCH_HALFTONE_MISC));
        }
        hit(clause::GDI_STRETCH_HALFTONE);
        const Q: i64 = 8192;
        // per output pixel on one axis: the contributing source offsets (inside the source
        // rectangle) with weights in units of 1/Q
        fn axis(sn: i32, dn: i32) -> Vec<Vec<(i32, i64)>> {
            const Q: i64 = 8192;
            if sn <= dn {
                return (0..dn).map(|o| vec![(o.wrapping_mul(2).wrapping_add(1).wrapping_mul(sn).wrapping_sub(1).wrapping_div(dn.wrapping_mul(2)), Q)]).collect();
            }
            (0..dn).map(|o| {
                let ce = |i: i32| -> i64 {
                    let e = o.wrapping_add(1).wrapping_mul(sn).min(i.wrapping_add(1).wrapping_mul(dn)).wrapping_sub(o.wrapping_mul(sn));
                    i64::from(e.clamp(0, sn))
                };
                let mut ws = Vec::new();
                let last = o.wrapping_add(1).wrapping_mul(sn).wrapping_add(dn).wrapping_sub(1).wrapping_div(dn);
                let first = o.wrapping_mul(sn).wrapping_div(dn);
                for i in first..last {
                    let here = ce(i).wrapping_mul(Q).wrapping_div(i64::from(sn));
                    let prev = if i == 0 { 0 } else { ce(i.wrapping_sub(1)).wrapping_mul(Q).wrapping_div(i64::from(sn)) };
                    let w = here.wrapping_sub(prev);
                    if w != 0 {
                        ws.push((i, w));
                    }
                }
                ws
            }).collect()
        }
        let xw = axis(sw, w);
        let yw = axis(sh, h);
        let (sx_shrinks, sy_shrinks) = (sw > w, sh > h);
        // MEASURED (stretch golden ht-random-*): byte 3 of 32 bpp comes out zero, not filtered
        let bytes = 3usize;
        let wi = usize::try_from(w).unwrap_or_default();
        let hi = usize::try_from(h).unwrap_or_default();
        let mut tmp = Surf::new(w, h, src.bpp, src.f565, true, src.pal.clone());
        let px = |v: [u8; 4], c: usize| i64::from(v.get(c).copied().unwrap_or(0));
        if sx_shrinks && sy_shrinks {
            // MEASURED (ht-random-29's exact values, imp116's impulse answers): when both axes
            // shrink the pipeline is separable — a pass along x whose rows are rounded to bytes
            // (nearest, not the floor of the final output), then a pass along y on those bytes —
            // the corrections ride each pass at an eighth of its quantum (shift 3 at Q scale)
            let shi = usize::try_from(sh).unwrap_or_default();
            let mut inter = vec![vec![[0u8; 4]; wi]; shi];
            for (j, irow) in inter.iter_mut().enumerate() {
                let mut rowbox = vec![[0i64; 4]; wi];
                for (ox, rb) in rowbox.iter_mut().enumerate() {
                    let mut acc = [0i64; 4];
                    if let Some(ws) = xw.get(ox) {
                        for &(rx, wxv) in ws {
                            let v = src.get(sx.wrapping_add(rx), sy.wrapping_add(i32::try_from(j).unwrap_or_default())).to_le_bytes();
                            for (c, a) in acc.iter_mut().enumerate().take(bytes) {
                                *a = a.wrapping_add(px(v, c).wrapping_mul(wxv));
                            }
                        }
                    }
                    *rb = acc;
                }
                let cell = |xx: usize, c: usize| rowbox.get(xx).and_then(|r| r.get(c)).copied().unwrap_or(0);
                for (ox, out) in irow.iter_mut().enumerate() {
                    for (c, ob) in out.iter_mut().enumerate().take(bytes) {
                        let mut v = cell(ox, c);
                        for nb in [ox.wrapping_sub(1), ox.saturating_add(1)] {
                            if (nb != ox.wrapping_sub(1) || ox > 0) && nb < wi {
                                v = v.wrapping_add(cell(ox, c).wrapping_sub(cell(nb, c)) >> 3);
                            }
                        }
                        *ob = u8::try_from((v.wrapping_add(1 << 12) >> 13).clamp(0, 255)).unwrap_or_default();
                    }
                }
            }
            for ox in 0..wi {
                let mut colbox = vec![[0i64; 4]; hi];
                for (oy, cb) in colbox.iter_mut().enumerate() {
                    let mut acc = [0i64; 4];
                    if let Some(ws) = yw.get(oy) {
                        for &(ry, wyv) in ws {
                            let ryv = usize::try_from(ry).unwrap_or_default();
                            for c in 0..bytes {
                                let iv = inter.get(ryv).and_then(|r| r.get(ox)).and_then(|p| p.get(c)).copied().unwrap_or(0);
                                if let Some(a) = acc.get_mut(c) {
                                    *a = a.wrapping_add(i64::from(iv).wrapping_mul(wyv));
                                }
                            }
                        }
                    }
                    *cb = acc;
                }
                let cell = |yy: usize, c: usize| colbox.get(yy).and_then(|r| r.get(c)).copied().unwrap_or(0);
                for oy in 0..hi {
                    let mut outb = [0u8; 4];
                    for c in 0..bytes {
                        let mut v = cell(oy, c);
                        for nb in [oy.wrapping_sub(1), oy.saturating_add(1)] {
                            if (nb != oy.wrapping_sub(1) || oy > 0) && nb < hi {
                                v = v.wrapping_add(cell(oy, c).wrapping_sub(cell(nb, c)) >> 3);
                            }
                        }
                        if let Some(ob) = outb.get_mut(c) {
                            *ob = u8::try_from((v >> 13).clamp(0, 255)).unwrap_or_default();
                        }
                    }
                    tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), u32::from_le_bytes(outb));
                }
            }
        } else {
            // one filtered axis (or none): the direct product pipeline, floor throughout
            let shift = 2;
            let mut boxsum = vec![vec![[0i64; 4]; wi]; hi];
            for (oy, brow) in boxsum.iter_mut().enumerate() {
                for (ox, bx) in brow.iter_mut().enumerate() {
                    let mut acc = [0i64; 4];
                    if let (Some(ys), Some(xs)) = (yw.get(oy), xw.get(ox)) {
                        for &(ry, wyv) in ys {
                            for &(rx, wxv) in xs {
                                let v = src.get(sx.wrapping_add(rx), sy.wrapping_add(ry)).to_le_bytes();
                                for (c, a) in acc.iter_mut().enumerate().take(bytes) {
                                    *a = a.wrapping_add(px(v, c).wrapping_mul(wxv).wrapping_mul(wyv));
                                }
                            }
                        }
                    }
                    *bx = acc;
                }
            }
            let cell = |xx: usize, yy: usize, c: usize| boxsum.get(yy).and_then(|r| r.get(xx)).and_then(|p| p.get(c)).copied().unwrap_or(0);
            for oy in 0..hi {
                for ox in 0..wi {
                    let mut outb = [0u8; 4];
                    for c in 0..bytes {
                        let mut v = cell(ox, oy, c);
                        if sx_shrinks {
                            for nb in [ox.wrapping_sub(1), ox.saturating_add(1)] {
                                if (nb != ox.wrapping_sub(1) || ox > 0) && nb < wi {
                                    v = v.wrapping_add(cell(ox, oy, c).wrapping_sub(cell(nb, oy, c)) >> shift);
                                }
                            }
                        }
                        if sy_shrinks {
                            for nb in [oy.wrapping_sub(1), oy.saturating_add(1)] {
                                if (nb != oy.wrapping_sub(1) || oy > 0) && nb < hi {
                                    v = v.wrapping_add(cell(ox, oy, c).wrapping_sub(cell(ox, nb, c)) >> shift);
                                }
                            }
                        }
                        if let Some(ob) = outb.get_mut(c) {
                            *ob = u8::try_from((v >> 26).clamp(0, 255)).unwrap_or_default();
                        }
                    }
                    tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), u32::from_le_bytes(outb));
                }
            }
        }
        let temp = Slot::new(tmp);
        Self::paint(filled_mut(&mut self.slots, k)?, (x, y, w, h), Some((&temp, 0, 0)), rop, false)
    }

    /// PatBlt (src None) and BitBlt into slot `k`
    #[allow(clippy::too_many_arguments)]
    pub fn blt(&mut self, k: usize, x: i32, y: i32, w: i32, h: i32, src: Option<(usize, i32, i32)>, rop: u32, pat: bool) -> Res<bool> {
        if w < 0 || h < 0 {
            hit(if pat { clause::GDI_BLT_PATNEG } else { clause::GDI_BLT_NEGATIVE });
        }
        // Both rectangles extend backwards on a negative axis. Their
        // displacement stays constant, so the copy never flips pixels.
        let (dx, dy) = (w.min(0), h.min(0));
        let (x, y) = (x.saturating_add(dx), y.saturating_add(dy));
        let (w, h) = (w.saturating_abs(), h.saturating_abs());
        let src = src.map(|(k, sx, sy)| (k, sx.saturating_add(dx), sy.saturating_add(dy)));
        let needs_source = uses_s(rop.to_le_bytes()[2]);
        if src.is_some_and(|(ks, ..)| ks == k) && needs_source {
            hit(clause::GDI_BLT_OVERLAP);
        }
        let snapshot = src.filter(|_| needs_source)
            .map(|(ks, sx, sy)| filled(&self.slots, ks).map(|s| (s.clone(), sx, sy))).transpose()?;
        let sp = snapshot.as_ref().map(|(s, sx, sy)| (s, *sx, *sy));
        Self::paint(filled_mut(&mut self.slots, k)?, (x, y, w, h), sp, rop, pat)
    }

    fn paint(d: &mut Slot, (x, y, w, h): (i32, i32, i32, i32), sp: Option<(&Slot, i32, i32)>, rop: u32, pat: bool) -> Res<bool> {
        let idx = rop.to_le_bytes()[2];
        let sp = sp.filter(|_| uses_s(idx));
        if rop & 0xc000_0000 != 0 {
            hit(clause::GDI_ROP3_FLAGS);
        }
        if pat && uses_s(idx) {
            hit(clause::GDI_PATBLT_SRCOP);
            return Ok(false);
        }
        hit(clause::GDI_ROP3_TRUTH);
        if rop & 0xffff != 0 {
            hit(clause::GDI_ROP3_LOWWORD);
        }
        hit(if pat { clause::GDI_PATBLT_ROPS } else if uses_s(idx) { clause::GDI_BLT_CONVERT } else { clause::GDI_ROP3_NOSRC });
        let pattern_used = uses_p(idx);
        if pattern_used {
            match &d.brush {
                Brush::Null => {
                    hit(clause::GDI_BRUSH_NULL);
                    return Ok(true);
                }
                Brush::Hatch(..) => hit(clause::GDI_BRUSH_HATCH),
                Brush::Pattern(p) if p.bpp == 1 && d.s.bpp == 1 => {
                    return Err(Fail::Unmodeled(open::GDI_BRUSH_MONOPATTERN));
                }
                Brush::Solid(_) => hit(if d.s.bpp <= 8 { clause::GDI_BRUSH_SOLIDPAL } else { clause::GDI_BRUSH_SOLID }),
                Brush::Pattern(_) => {
                    hit(clause::GDI_BRUSH_DIBPATTERN);
                    hit(clause::GDI_BRUSH_ORIGIN);
                }
            }
        }
        if let Some((s, ..)) = &sp && (s.s.bpp == 1) != (d.s.bpp == 1) {
            hit(if s.s.ddb && s.s.bpp == 1 || d.s.ddb && d.s.bpp == 1 { clause::GDI_DDB_MONOBLT } else { clause::GDI_BLT_MONO });
        }
        let sp = sp.map(|(s, sx, sy)| (s, sx, sy, Translation::new(&s.s, &d.s)));
        let pattern = match &d.brush {
            Brush::Pattern(p) if pattern_used => Translation::new(p, &d.s),
            Brush::Pattern(_) | Brush::Solid(_) | Brush::Hatch(..) | Brush::Null => Translation(None),
        };
        hit(clause::GDI_FMT_LAYOUT);
        hit(clause::GDI_BLT_CLIP);
        let (x0, y0, x1, y1) = (x.max(0), y.max(0), x.saturating_add(w).min(d.s.w), y.saturating_add(h).min(d.s.h));
        if pattern_used && matches!(&d.brush, Brush::Pattern(p) if p.bpp == 1) {
            hit(clause::GDI_BRUSH_MONOPATTERN_TILE);
        }
        // The 24-bit general ROP path shifts a patterned hatch's byte stream when
        // the clipped span starts to the left of the brush origin.
        let general_pattern = !matches!(idx, 0x0f | 0x5a | 0xf0);
        let hatch_phase = d.s.bpp == 24 && general_pattern;
        let source_left = sp.as_ref().map_or(x0, |(_, sx, ..)| x0.max(x.saturating_sub(*sx)));
        let clip = &d.clip;
        let span_left = |px, py| {
            let spans = clip.as_ref().map_or(&[][..], |r| r.spans_at(py));
            spans.iter().find(|&&(l, r)| l <= px && px < r).map_or(source_left, |&(l, _)| source_left.max(l))
        };
        let mask = d.s.mask();
        let solid = match &d.brush {
            Brush::Solid(c) if pattern_used => d.solid_color(*c),
            _ => 0,
        };
        for py in y0..y1 {
            for px in x0..x1 {
                if !d.visible(px, py) {
                    continue;
                }
                let sv = match &sp {
                    None => 0,
                    Some((s, sx, sy, translate)) => {
                        let (qx, qy) = (sx.saturating_sub(x).saturating_add(px), sy.saturating_sub(y).saturating_add(py));
                        if qx < 0 || qy < 0 || qx >= s.s.w || qy >= s.s.h {
                            // source pixels outside the source bitmap draw nothing
                            hit(clause::GDI_BLT_SRCOUT);
                            continue;
                        }
                        let v = s.s.get(qx, qy);
                        if s.s.ddb && s.s.bpp == 1 && d.s.bpp != 1 {
                            d.s.from_rgb(if v == 1 { d.bk } else { d.text })
                        } else if d.s.ddb && d.s.bpp == 1 && s.s.bpp != 1 {
                            u32::from(v == s.s.from_rgb(s.bk))
                        } else {
                            translate.pixel(&s.s, &d.s, v)?
                        }
                    }
                };
                let pv = match &d.brush {
                    Brush::Hatch(style, fg) if pattern_used => {
                        let tile = |x| if hatch_foreground(*style, x, py, d.org) { *fg } else { d.bk };
                        let color = match style {
                            0..=5 => {
                                let shift = hatch_phase && span_left(px, py) < d.org.0;
                                if shift {
                                    // 16 bytes into the tile: G and R of pixel five, then B of six.
                                    (tile(px.wrapping_add(5)) >> 8) | ((tile(px.wrapping_add(6)) & 255) << 16)
                                } else {
                                    tile(px)
                                }
                            }
                            6 | 7 => *fg,
                            8 | 9 => d.text,
                            10 | 11 => d.bk,
                            _ => return Err(Fail::Bad),
                        };
                        d.s.from_rgb(color)
                    }
                    Brush::Pattern(p) if p.bpp == 1 => {
                        if pattern_used {
                            mono_pattern_pixel(p, &d.s, general_pattern, d.org, (px, py), span_left(px, py))
                        } else {
                            0
                        }
                    }
                    Brush::Pattern(p) if pattern_used => {
                        let v = p.get(px.wrapping_sub(d.org.0).rem_euclid(p.w), py.wrapping_sub(d.org.1).rem_euclid(p.h));
                        if d.s.bpp == 1 && !d.s.pal.contains(&p.to_rgb(v)) {
                            return Err(Fail::Unmodeled(open::GDI_FMT_NEAREST));
                        }
                        pattern.pixel(p, &d.s, v)?
                    }
                    _ => solid,
                };
                let dv = d.s.get(px, py);
                d.s.set(px, py, rop3(idx, pv, sv, dv) & mask);
            }
        }
        Ok(true)
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;
    /// rop3 is the documented truth table on every bit, for every operation and operands
    #[kani::proof]
    fn rop3_truth_table() {
        let (idx, p, s, d): (u8, u32, u32, u32) = (kani::any(), kani::any(), kani::any(), kani::any());
        let bit: u32 = kani::any();
        kani::assume(bit < 32);
        let k = (p >> bit & 1) << 2 | (s >> bit & 1) << 1 | (d >> bit & 1);
        assert_eq!(rop3(idx, p, s, d) >> bit & 1, (idx as u32) >> k & 1);
    }
}

/// MEASURED (golden stretch-32/-64): the source pixel StretchBlt takes for destination pixel
/// `i` of `n` from `sn`: the one under its center, floor((2i + 1) sn / 2n); but with the other
/// direction also within one pixel and no reflection, one pixel more or fewer than the source repeats or drops the last
pub fn sample(i: i32, sn: i32, n: i32, flat: bool) -> i32 {
    hit(clause::GDI_STRETCH_DDA);
    if flat && n.saturating_add(1) == sn {
        return i;
    }
    if flat && n == sn.saturating_add(1) {
        return i.min(sn.saturating_sub(1));
    }
    let twice = |x| i64::from(x).saturating_mul(2);
    let numerator = twice(i).saturating_add(1).saturating_mul(i64::from(sn));
    i32::try_from(numerator / twice(n).max(1)).unwrap_or_default()
}
