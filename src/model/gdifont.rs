//! What GDI measures of a TrueType font from the font's own tables (spec/gditext.txt,
//! GDI.TEXT.*): TEXTMETRIC, GetCharWidth32, GetCharABCWidths, GetTextExtentPoint32 and
//! GetTextExtentExPoint. The rules are the ones Windows' answers showed for the fonts the suite
//! writes (golden text mfont-*); Microsoft Learn ("TEXTMETRIC", "GetCharABCWidths",
//! "OS/2 table") says what the fields are, not how they are rounded.
//!
//! Every scaling is exact: a value in font units times a rational scale, rounded half up.

use crate::ttf::Parsed;

/// a font selected into a DC: a font file the case added (its index) and what CreateFont asked
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextFont {
    pub file: usize,
    /// lfHeight (0: the default height)
    pub height: i64,
    pub weight: Weight,
    pub slant: Slant,
}

/// lfItalic
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slant {
    Upright,
    /// synthesized: the suite's fonts have no italic face
    Italic,
}

impl Slant {
    pub fn of(v: i64) -> Option<Slant> {
        match v {
            0 => Some(Slant::Upright),
            1 => Some(Slant::Italic),
            _ => None,
        }
    }
}

/// the weights the model knows (CreateFont's FW_NORMAL and FW_BOLD)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Normal,
    Bold,
}

impl Weight {
    pub fn of(w: i64) -> Option<Weight> {
        match w {
            400 => Some(Weight::Normal),
            700 => Some(Weight::Bold),
            _ => None,
        }
    }
    pub fn value(self) -> i64 {
        match self {
            Weight::Normal => 400,
            Weight::Bold => 700,
        }
    }
    /// the pixel a synthesized bold adds to an advance and a black box
    fn extra(self) -> i64 {
        match self {
            Weight::Normal => 0,
            Weight::Bold => 1,
        }
    }
}

/// font units to pixels: v * num / den (den > 0)
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scale {
    num: i64,
    den: i64,
}

/// n / d rounded half up (d > 0)
fn rnd(n: i64, d: i64) -> i64 {
    (2 * n + d).div_euclid(2 * d)
}

/// n / d rounded up (d > 0)
fn ceil(n: i64, d: i64) -> i64 {
    -(-n).div_euclid(d)
}

/// the synthesized italic's shear of a point y (1/64 pixel, up) along x: y times 0x5700 / 2^16,
/// rounded half away from 0 (GDI.TEXT.ITALIC)
fn shear(y: i64) -> i64 {
    let p = y * 0x5700;
    (p + 0x8000 - i64::from(p < 0)) >> 16
}

impl Sized {
    /// a font unit on the rounded ppem in 1/64 pixel
    fn q(&self, v: i64) -> i64 {
        rnd(v * self.ppem * 64, self.upm)
    }
    /// a glyph point in 1/64 pixel, sheared when the italic is synthesized
    fn point(&self, x: i64, y: i64) -> (i64, i64) {
        let (x, y) = (self.q(x), self.q(y));
        match self.slant {
            Slant::Upright => (x, y),
            Slant::Italic => (x + shear(y), y),
        }
    }
}

impl Scale {
    fn px(self, v: i64) -> i64 {
        rnd(v * self.num, self.den)
    }
}

/// TEXTMETRIC's fields that depend on the font
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tm {
    pub height: i64,
    pub ascent: i64,
    pub descent: i64,
    pub internal: i64,
    pub external: i64,
    pub ave: i64,
    pub max: i64,
    pub weight: i64,
    pub pitch: i64,
    /// tmItalic
    pub italic: i64,
}

/// what the measuring takes from a font and the request
#[derive(Clone, Copy, Debug)]
struct Sized {
    scale: Scale,
    /// ppem rounded to a whole pixel (the outlines' grid)
    ppem: i64,
    upm: i64,
    /// the ascent and the (signed) descent in font units
    a: i64,
    d: i64,
    bold: Weight,
    slant: Slant,
}

fn sized(p: &Parsed, f: TextFont) -> Option<Sized> {
    let hh = p.hhea?;
    let upm = p.upm as i64;
    // (MEASURED: with OS/2 the ascent and the descent are usWinAscent and usWinDescent, the
    // descent taken as signed; the cell is their sum. Without it they are head's yMax and
    // -yMin and the cell is hhea's ascender - descender)
    let (a, d, cell) = match &p.os2 {
        Some(o) => {
            let (a, d) = (o.win.0 as i64, o.win.1 as i16 as i64);
            (a, d, a + d)
        }
        None => (p.head_box.3 as i64, -(p.head_box.1 as i64), hh.0 as i64 - hh.1 as i64),
    };
    if upm <= 0 || cell <= 0 {
        return None;
    }
    // (MEASURED: lfHeight 0 is -16; below 0 it is the em in pixels, above 0 the cell)
    let h = if f.height == 0 { -16 } else { f.height };
    // (italic only shears the outline afterwards: it is measured at the same scale, GDI.TEXT.TM)
    let scale = if (1..=60).contains(&h) {
        // Measure advances and vertical metrics at the fractional em.
        let fixed = rnd(h.checked_mul(65536)?, cell);
        if fixed.checked_mul(upm)? < 98304 {
            Scale { num: 2, den: upm }
        } else {
            Scale { num: fixed, den: 65536 }
        }
    } else if (-60..=-1).contains(&f.height) {
        let pixels = h.checked_neg()?.max(2);
        Scale { num: rnd(pixels.checked_mul(65536)?, upm), den: 65536 }
    } else if h < 0 {
        Scale { num: -h, den: upm }
    } else {
        Scale { num: h, den: cell }
    };
    Some(Sized { scale, ppem: rnd(scale.num * upm, scale.den), upm, a, d, bold: f.weight, slant: f.slant })
}

/// GetTextMetrics (GDI.TEXT.TM, GDI.TEXT.AVE)
pub fn metrics(p: &Parsed, f: TextFont) -> Option<Tm> {
    let z = sized(p, f)?;
    let hh = p.hhea?;
    let s = z.scale;
    let ascent = s.px(z.a);
    let descent = s.px(z.d).max(0);
    let height = ascent + descent;
    let e = match &p.os2 {
        Some(_) => hh.2 as i64 - ((z.a + z.d) - (hh.0 as i64 - hh.1 as i64)),
        None => hh.2 as i64,
    };
    let bw = p.head_box.2 as i64 - p.head_box.0 as i64;
    let bold = z.bold.extra();
    // (MEASURED: the average is OS/2 xAvgCharWidth; 0 there: half the font's box; no OS/2:
    // two thirds of it)
    let ave = match &p.os2 {
        Some(o) if o.avg != 0 => s.px(o.avg as i64),
        Some(_) => rnd(bw * s.num, 2 * s.den),
        None => rnd(2 * bw * s.num, 3 * s.den),
    } + bold;
    let fixed = p.post.is_some_and(|x| x.2 != 0);
    // (MEASURED: TMPF_TRUETYPE | TMPF_VECTOR, | TMPF_FIXED_PITCH (its sense reversed) when
    // the font is proportional; a fixed font without OS/2 is FF_MODERN, 0x30, too)
    let pitch = match (fixed, p.os2.is_some()) {
        (false, _) => 7,
        (true, true) => 6,
        (true, false) => 0x36,
    };
    Some(Tm { height, ascent, descent, internal: height - z.ppem, external: s.px(e.max(0)), ave, max: s.px(bw) + bold, weight: f.weight.value(), pitch, italic: match f.slant {
        Slant::Upright => 0,
        Slant::Italic => 255,
    } })
}

/// the height of the opaque background's rows: the ascent with the descent NOT clamped —
/// a negative-descent font's box is shorter than tmHeight (GDI.TEXT.DRAW, measured with the
/// 7e473004 font's negative win descent: h-8 fills 7 rows, h-12 10, h-14 12)
pub fn cell_height(p: &Parsed, f: TextFont) -> Option<(i64, i64)> {
    let z = sized(p, f)?;
    let m = metrics(p, f)?;
    Some((m.ascent, z.scale.px(z.d)))
}

/// GetCharWidth32 of a code point (GDI.TEXT.WIDTH): the advance scaled, the bold pixel added
/// where the rounded advance is not 0
pub fn width(p: &Parsed, f: TextFont, c: u32) -> Option<i64> {
    let z = sized(p, f)?;
    let adv = p.hmtx.get(crate::ttf::glyph_of(p, c) as usize)?.0 as i64;
    let advance = z.scale.px(adv);
    Some(advance + if advance > 0 { z.bold.extra() } else { 0 })
}

/// GetCharABCWidths' answer for a character
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Abc {
    pub a: i64,
    pub b: i64,
    pub c: i64,
    pub black: Black,
}

/// where the black box came from
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Black {
    /// the outline's box
    Box,
    /// the outline lies outside the ascent and the descent: an empty box of 1 pixel
    Outside,
}

/// GetCharABCWidths of a code point (GDI.TEXT.ABC, GDI.TEXT.ABCEMPTY); None for a glyph with no
/// outline (not measured)
pub fn abc(p: &Parsed, f: TextFont, c: u32) -> Option<Abc> {
    let z = sized(p, f)?;
    let w = width(p, f, c)?;
    let (b, _) = p.glyphs.get(crate::ttf::glyph_of(p, c) as usize)?.as_ref()?;
    let (x0, y0, x1, y1) = (b.0 as i64, b.1 as i64, b.2 as i64, b.3 as i64);
    // The em-height request compares pixel rows. A thin outline keeps one
    // row starting at its rounded lower edge, even across a signed descent.
    let cell_request = z.slant == Slant::Upright && (f.height == -1 || (1..=60).contains(&f.height));
    let large_upright = z.slant == Slant::Upright && ((-200..=-41).contains(&f.height) || (cell_request && z.ppem <= 251));
    let large_italic = z.slant == Slant::Italic && ((-200..=-41).contains(&f.height) || ((1..=60).contains(&f.height) && z.ppem <= 251));
    // MEASURED: the sheared box stops one pixel left of the font's box.
    let font_left = match z.slant {
        Slant::Upright => None,
        Slant::Italic => Some(i64::from(p.head_box.0).checked_mul(z.scale.num)?.div_euclid(z.scale.den).checked_sub(1)?),
    };
    // The outline loses a pixel at 51 ppem and every 50 ppem after that. The cell,
    // advance and font-wide bound keep the original scale.
    let grow = if (large_upright || large_italic) && z.bold == Weight::Bold {
        z.ppem.checked_sub(1)? / 50
    } else {
        0
    };
    let font_right = if (large_upright && grow > 0) || (cell_request && z.bold == Weight::Bold) {
        let xmax = i64::from(p.head_box.2).checked_mul(z.scale.num)?.checked_mul(16)?;
        Some(ceil(rnd(xmax, z.scale.den), 16).checked_add(1)?)
    } else {
        None
    };
    let full = z;
    let z = Sized { ppem: z.ppem.checked_sub(grow)?, ..z };
    let outside = if large_upright || (-40..=-2).contains(&f.height) {
        let bottom = ceil(z.q(y0).checked_sub(32)?, 64);
        let top = bottom.checked_add(1)?.max(z.q(y1).checked_add(32)?.div_euclid(64));
        let (lo, hi) = clip_rows(&z);
        top.checked_add(grow)? <= lo || bottom >= hi
    } else {
        y1 < -z.d || y0 > z.a
    };
    if outside {
        return Some(Abc { a: 0, b: 1, c: w - 1, black: Black::Outside });
    }
    // (MEASURED: the box on the rounded ppem, snapped to 1/64 pixel; its left edge rounded
    // half down, its right edge half up; italic: the box of the sheared points)
    let (l, r) = match z.slant {
        Slant::Upright => (z.q(x0), z.q(x1)),
        Slant::Italic => {
            let (_, contours) = p.glyphs.get(crate::ttf::glyph_of(p, c) as usize)?.as_ref()?;
            // MEASURED: a large bold italic loses the pixel across only; the shear uses the full height.
            let xs: Vec<i64> = contours.iter().flatten().map(|&(x, y)| z.q(i64::from(x)) + shear(full.q(i64::from(y)))).collect();
            (*xs.iter().min()?, *xs.iter().max()?)
        }
    };
    let a = ceil(l - 32, 64);
    let a = font_left.map_or(a, |limit| a.max(limit));
    let right = (r + 32).div_euclid(64);
    let b = (right - a).max(1).checked_add(z.bold.extra())?.checked_add(grow)?;
    let b = match font_right {
        Some(limit) => b.min(limit.checked_sub(a)?.max(1)),
        None => b,
    };
    Some(Abc { a, b, c: w - a - b, black: Black::Box })
}

/// a width with the character extra (GDI.TEXT.EXTRAEXTENT): a negative extra leaves an
/// upright character at least 1 pixel wide, one of width 0 at 0 — an italic one whose width
/// the extra eats entirely keeps its width (MEASURED: mext-11/27)
pub(super) fn with_extra(w: i64, extra: i64, italic: bool) -> i64 {
    if w + extra > 0 {
        return w + extra;
    }
    if italic {
        return w;
    }
    (w + extra).max(w.min(1))
}

/// GetTextExtentPoint32 (GDI.TEXT.EXTENT, GDI.TEXT.EXTRAEXTENT): the widths' sum, each
/// with the character extra, the font's height
pub fn extent(p: &Parsed, f: TextFont, s: &[u32], extra: i64) -> Option<(i64, i64)> {
    let (_, x, h, _) = layout(p, f, s, extra)?;
    Some((x, h))
}

/// GetTextExtentExPoint (GDI.TEXT.EXTENT): the characters that fit in max, each one's
/// running width, and the whole extent
pub fn extent_ex(p: &Parsed, f: TextFont, s: &[u32], max: i64, extra: i64) -> Option<(usize, Vec<i64>, (i64, i64))> {
    let mut dx = Vec::new();
    let mut x = 0;
    for &c in s {
        x += with_extra(width(p, f, c)?, extra, f.slant == Slant::Italic);
        dx.push(x);
    }
    let fit = dx.iter().take_while(|&&v| v <= max).count();
    dx.truncate(fit);
    Some((fit, dx, extent(p, f, s, extra)?))
}

/// a glyph's outline as the suite writes it: rectangles in font units, each one contour of
/// its corners (x0, y0), (x0, y1), (x1, y1), (x1, y0); None for any other outline
fn rects(p: &Parsed, g: u16) -> Option<Vec<(i64, i64, i64, i64)>> {
    let Some(Some((_, contours))) = p.glyphs.get(g as usize) else {
        return if (g as usize) < p.glyphs.len() { Some(Vec::new()) } else { None };
    };
    contours
        .iter()
        .map(|c| match c.as_slice() {
            &[(x0, y0), (xa, y1), (x1, yb), (xc, yc)] if xa == x0 && yb == y1 && xc == x1 && yc == y0 && x0 < x1 && y0 < y1 => Some((x0 as i64, y0 as i64, x1 as i64, y1 as i64)),
            _ => None,
        })
        .collect()
}

/// a pixel of a glyph's grid: (x, y) is the pixel [x, x + 1) x [y, y + 1), y up from the
/// baseline
pub type Px = (i64, i64);

/// The range of centre indices in [lo / den, hi / den], including a centre
/// exactly on an edge. Keep the crossings rational until the last division.
fn centres(lo: i128, hi: i128, den: i128) -> Option<(i64, i64)> {
    let half = den.checked_mul(32)?;
    let step = den.checked_mul(64)?;
    let first = half.checked_sub(lo)?.checked_div_euclid(step)?.checked_neg()?;
    let last = hi.checked_sub(half)?.checked_div_euclid(step)?;
    Some((i64::try_from(first).ok()?, i64::try_from(last).ok()?))
}

/// A contour on the sampling grid. The upper edge is the lower edge
/// translated by (dx, dy); dx is zero for upright glyphs.
struct Stroke {
    left: i64,
    right: i64,
    bottom: i64,
    top: i64,
    dx: i64,
    dy: i64,
}

impl Stroke {
    fn of(z: &Sized, (l, b, r, t): (i64, i64, i64, i64), k: i64) -> Option<Self> {
        let (left, bottom) = z.point(l, b);
        let (upper, top) = z.point(l, t);
        let right = z.point(r, b).0;
        Some(Self {
            left: left.checked_mul(k)?,
            right: right.checked_mul(k)?,
            bottom: bottom.checked_mul(k)?,
            top: top.checked_mul(k)?,
            dx: upper.checked_sub(left)?.checked_mul(k)?,
            dy: top.checked_sub(bottom)?.checked_mul(k)?,
        })
    }

    fn row(&self, j: i64) -> Option<(i64, i64)> {
        if self.dx == 0 {
            return centres(self.left.into(), self.right.into(), 1);
        }
        let dy = i128::from(self.dy);
        let y = j.checked_mul(64)?.checked_add(32)?;
        let shift = i128::from(self.dx).checked_mul(i128::from(y.checked_sub(self.bottom)?))?;
        let x = |a: i64| i128::from(a).checked_mul(dy)?.checked_add(shift);
        centres(x(self.left)?, x(self.right)?, dy)
    }

    fn column(&self, i: i64) -> Option<(i64, i64)> {
        if self.dx == 0 {
            return centres(self.bottom.into(), self.top.into(), 1);
        }
        // The right side is the lower crossing; clip both to the horizontal edges.
        let dx = i128::from(self.dx);
        let x = i.checked_mul(64)?.checked_add(32)?;
        let bottom = i128::from(self.bottom).checked_mul(dx)?;
        let top = i128::from(self.top).checked_mul(dx)?;
        let y = |a: i64| bottom.checked_add(i128::from(x.checked_sub(a)?).checked_mul(self.dy.into())?);
        centres(y(self.right)?.max(bottom), y(self.left)?.min(top), dx)
    }
}

/// The outline snapped to 1/64 pixel on the rounded ppem, sheared for synthesized
/// italic, then scaled by k. Scan each contour, but resolve dropout against *all*
/// contours. The lower/left neighbour wins unless outside the glyph's bounds
/// (GDI.TEXT.BITMAP, GDI.TEXT.ITALIC; mgray-5, mgray-27, mgray-31 and sweep-*).
fn samples(z: &Sized, r: &[(i64, i64, i64, i64)], k: i64) -> Option<std::collections::BTreeSet<Px>> {
    let strokes = r.iter().map(|&e| Stroke::of(z, e, k)).collect::<Option<Vec<_>>>()?;
    let mut lit = std::collections::BTreeSet::new();
    let (Some(mx), Some(my)) = (strokes.iter().map(|s| s.left).min(), strokes.iter().map(|s| s.bottom).min()) else {
        return Some(lit);
    };
    let (bx, by) = (ceil(mx - 32, 64), ceil(my - 32, 64));
    let drop = |lo: i64, hi: i64, bound: i64| if lo < bound { (hi, lo) } else { (lo, hi) };
    let (mut across, mut down) = (Vec::new(), Vec::new());
    for s in strokes {
        let (x0, x1) = centres(s.left.into(), s.right.checked_add(s.dx)?.into(), 1)?;
        let (y0, y1) = centres(s.bottom.into(), s.top.into(), 1)?;
        // Unmeasured degeneracies: a vanishing italic height, or an upright
        // rectangle between centres on both axes.
        match z.slant {
            Slant::Italic if s.dy == 0 => return None,
            Slant::Upright if x0 > x1 && y0 > y1 => return None,
            Slant::Upright | Slant::Italic => {}
        }
        for j in y0..=y1 {
            let (first, last) = s.row(j)?;
            if first > last {
                across.push((drop(last, first, bx), j));
            }
            lit.extend((first..=last).map(|i| (i, j)));
        }
        for i in x0..=x1 {
            let (first, last) = s.column(i)?;
            if first > last {
                down.push((i, drop(last, first, by)));
            }
        }
    }
    // Resolve rows against the centre samples, columns against those plus row dropouts.
    let spans = lit.clone();
    for ((p, o), j) in across {
        if !spans.contains(&(o, j)) {
            lit.insert((p, j));
        }
    }
    let rows = lit.clone();
    for (i, (p, o)) in down {
        if !rows.contains(&(i, o)) {
            lit.insert((i, p));
        }
    }
    Some(lit)
}

/// GetGlyphOutline's answer for a bitmap format
#[derive(Clone, Debug, PartialEq)]
pub struct Bits {
    /// the buffer's size (0: an empty glyph, no buffer)
    pub size: usize,
    /// gmBlackBoxX, gmBlackBoxY, gmptGlyphOrigin
    pub black: (i64, i64),
    pub origin: (i64, i64),
    pub inc: i64,
    /// the bitmap, its rows top down, each a whole number of DWORDs
    pub bytes: Vec<u8>,
}

/// GetGlyphOutline's bitmap formats the model knows
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// GGO_METRICS: the black box of GGO_BITMAP
    Metrics,
    /// GGO_BITMAP: 1 bit per pixel
    Mono,
    /// GGO_GRAY2_BITMAP: a byte per pixel, 0 to 4
    Gray2,
    /// GGO_GRAY4_BITMAP: a byte per pixel, 0 to 16
    Gray4,
    /// GGO_GRAY8_BITMAP: a byte per pixel, 0 to 64
    Gray8,
}

impl Format {
    pub fn of(f: i64) -> Option<Format> {
        match f {
            0 => Some(Format::Metrics),
            1 => Some(Format::Mono),
            4 => Some(Format::Gray2),
            5 => Some(Format::Gray4),
            6 => Some(Format::Gray8),
            _ => None,
        }
    }
}

/// a glyph's pixels with their values (Mono: 1; GrayN: the samples lit of a k x k grid, k 2,
/// 4 or 8), bold
/// applied: each pixel adds its left neighbour's value, at most the format's top
/// (GDI.TEXT.BITMAP, GDI.TEXT.GRAY)
fn pixels(z: &Sized, r: &[(i64, i64, i64, i64)], f: Format) -> Option<std::collections::BTreeMap<Px, i64>> {
    let (k, top) = match f {
        Format::Metrics | Format::Mono => (1, 1),
        Format::Gray2 => (2, 4),
        Format::Gray4 => (4, 16),
        Format::Gray8 => (8, 64),
    };
    let mut v = std::collections::BTreeMap::new();
    for (i, j) in samples(z, r, k)? {
        *v.entry((i.div_euclid(k), j.div_euclid(k))).or_insert(0) += 1;
    }
    Some(match z.bold {
        Weight::Normal => v,
        Weight::Bold => {
            let mut b = std::collections::BTreeMap::new();
            for (&(i, j), &n) in &v {
                for p in [(i, j), (i + 1, j)] {
                    let e = b.entry(p).or_insert(0);
                    *e = (*e + n).min(top);
                }
            }
            b
        }
    })
}

/// GetGlyphOutline of a code point (GDI.TEXT.BITMAP, GDI.TEXT.GRAY): the bitmap of every pixel
/// lit, the black box its rows within the ascent and the descent; None where the model does not
/// know the glyph
pub fn glyph(p: &Parsed, f: TextFont, c: u32, fmt: Format) -> Option<Bits> {
    let z = sized(p, f)?;
    let r = rects(p, crate::ttf::glyph_of(p, c))?;
    let inc = width(p, f, c)?;
    let v = pixels(&z, &r, fmt)?;
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (v.keys().map(|k| k.0).min(), v.keys().map(|k| k.0).max(), v.keys().map(|k| k.1).min(), v.keys().map(|k| k.1).max()) else {
        return Some(Bits { size: if fmt == Format::Metrics { 1 } else { 0 }, black: (1, 1), origin: (0, 0), inc, bytes: Vec::new() });
    };
    let w = x1 - x0 + 1;
    let stride = match fmt {
        Format::Metrics | Format::Mono => (w + 31) / 32 * 4,
        Format::Gray2 | Format::Gray4 | Format::Gray8 => (w + 3) / 4 * 4,
    };
    let mut bytes = vec![0u8; (stride * (y1 - y0 + 1)) as usize];
    for (&(i, j), &n) in &v {
        let at = ((y1 - j) * stride) as usize;
        match fmt {
            Format::Metrics | Format::Mono => bytes[at + ((i - x0) / 8) as usize] |= 0x80 >> ((i - x0) % 8),
            Format::Gray2 | Format::Gray4 | Format::Gray8 => bytes[at + (i - x0) as usize] = n as u8,
        }
    }
    let (lo, hi) = clip_rows(&z);
    // Windows still returns the complete buffer when the entire outline is
    // outside the cell. Only the reported box is empty (mgray-0 and mgray-22).
    let mut rows = v.keys().map(|k| k.1).filter(|j| (lo..hi).contains(j));
    let (black, origin) = match rows.next() {
        Some(j) => {
            let (r0, r1) = rows.fold((j, j), |(a, b), j| (a.min(j), b.max(j)));
            ((w, r1 - r0 + 1), (x0, r1 + 1))
        }
        None if z.slant == Slant::Italic => ((1, 1), (0, 0)),
        None => return None, // outside the cell upright: still unmeasured
    };
    let size = match fmt {
        Format::Metrics => 1,
        Format::Mono | Format::Gray2 | Format::Gray4 | Format::Gray8 => bytes.len(),
    };
    if fmt == Format::Metrics {
        bytes.clear();
    }
    Some(Bits { size, black, origin, inc, bytes })
}

/// the rows of a glyph's black box and of what TextOut draws: from the descent below the
/// baseline (signed) to the ascent (GDI.TEXT.BITMAP)
fn clip_rows(z: &Sized) -> (i64, i64) {
    (-z.scale.px(z.d), z.scale.px(z.a))
}

/// a string's advance of each character (its width with the extra, at least the width's own
/// minimum) and the width, height and ascent of the whole (GDI.TEXT.DRAW)
pub fn layout(p: &Parsed, f: TextFont, s: &[u32], extra: i64) -> Option<(Vec<i64>, i64, i64, i64)> {
    let adv: Vec<i64> = s.iter().map(|&c| width(p, f, c).map(|w| with_extra(w, extra, f.slant == Slant::Italic))).collect::<Option<_>>()?;
    let m = metrics(p, f)?;
    // Measured for italic with nonzero character extra only: extents
    // use the signed cell, unlike TEXTMETRIC's clamped descent (mext-22).
    let height = if extra == 0 || f.slant == Slant::Upright { m.height } else { m.ascent.checked_add(cell_height(p, f)?.1)? };
    let width = adv.iter().try_fold(0i64, |x, w| x.checked_add(*w))?;
    Some((adv, width, height, m.ascent))
}

/// the x span of a string's lit pixels relative to its origin: the pen at 0, each character's
/// pixels with the bold pixel, no dropout extras beyond what the scan lights (GDI.TEXT.DRAW)
pub fn ink_span(p: &Parsed, f: TextFont, s: &[u32], adv: &[i64]) -> Option<(i64, i64)> {
    let z = sized(p, f)?;
    let mut pen = 0;
    let mut out: Option<(i64, i64)> = None;
    for (at, &c) in s.iter().enumerate() {
        let r = rects(p, crate::ttf::glyph_of(p, c))?;
        for ((i, _), _) in pixels(&z, &r, Format::Mono)? {
            let x = pen + i;
            out = Some(match out {
                None => (x, x + 1),
                Some((lo, hi)) => (lo.min(x), hi.max(x + 1)),
            });
        }
        pen += adv.get(at).copied().unwrap_or(0);
    }
    Some(out.unwrap_or((0, 0)))
}

/// the pixels a string lights with its origin at (x, y) and the pen moving by each character's
/// advance: each character's GGO_BITMAP pixels within the rows of the ascent and the descent
/// (GDI.TEXT.DRAW)
pub fn string_pixels(p: &Parsed, f: TextFont, s: &[u32], x: i64, y: i64, adv: &[i64], ascent: i64) -> Option<Vec<(i64, i64)>> {
    let z = sized(p, f)?;
    let (lo, hi) = clip_rows(&z);
    let mut pen = x;
    let mut out = Vec::new();
    for (at, &c) in s.iter().enumerate() {
        let r = rects(p, crate::ttf::glyph_of(p, c))?;
        for ((i, j), _) in pixels(&z, &r, Format::Mono)? {
            if (lo..hi).contains(&j) {
                out.push((pen + i, y + ascent - j - 1));
            }
        }
        pen += adv.get(at).copied().unwrap_or(0);
    }
    Some(out)
}

/// the pixels TextOut lights for a string at (x, y), TA_TOP | TA_LEFT, in device coordinates
/// (GDI.TEXT.DRAW): each character's GGO_BITMAP pixels within its black box's rows, its
/// baseline tmAscent below y, the pen moving by each character's width
pub fn text_pixels(p: &Parsed, f: TextFont, s: &[u32], x: i64, y: i64) -> Option<Vec<(i64, i64)>> {
    let z = sized(p, f)?;
    let asc = metrics(p, f)?.ascent;
    let (lo, hi) = clip_rows(&z);
    let mut pen = x;
    let mut out = Vec::new();
    for &c in s {
        let r = rects(p, crate::ttf::glyph_of(p, c))?;
        for ((i, j), _) in pixels(&z, &r, Format::Mono)? {
            if (lo..hi).contains(&j) {
                out.push((pen + i, y + asc - j - 1));
            }
        }
        pen += width(p, f, c)?;
    }
    Some(out)
}
