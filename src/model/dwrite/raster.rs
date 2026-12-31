//! IDWriteGlyphRunAnalysis: the alpha texture of a glyph run (the fonts' glyphs are
//! rectangles, so coverage is a matter of where their edges fall): every mode is the aliased
//! rasterizer on a grid of samples, the samples then counted (or filtered) into pixels.
use crate::spec::clause;
use super::super::Res;
use crate::spec::hit;
use crate::ttf::Parsed;

/// how a mode samples: nx by ny samples a pixel, and each glyph's origin snapped to 1/qx and
/// 1/qy of a pixel (0: not snapped)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub nx: i64,
    pub ny: i64,
    pub qx: i64,
    pub qy: i64,
}

/// each glyph's rectangles (x0, y0, x1, y1), y down, in 1/64 of a sample: its points scaled and
/// rounded to 1/64 pixel, at the pen position snapped to the grid, the pen moved by each advance
/// (adv4 / 4 pixels) from the unsnapped origin
/// how design units become 26.6 pixels
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scale {
    /// v em / upm rounded
    Direct,
    /// MEASURED (golden dwrite, fitgdi and fit cases, GDI with grid fit disabled): through a
    /// scale of em / upm rounded to 16.16, v times it rounded to 26.6
    Fixed16,
}

/// a design coordinate in 1/64 pixel at em pixels per em, Scale::Direct: the TrueType scaler's
/// scale record (the clean-room notes, kikizake-re/dwrite, scl_InitializeScaling, Follow-up B): ppem 128 / 2^g over upm 2 / 2^g,
/// g the common power of 2; a power of 2 divisor (upm one) shifts, half up below zero too
/// (MEASURED, golden dwrite, rastertie, gdisideupm), another divides, half away from zero, and
/// a numerator past 32767 (ppem / 2^g > 255) multiplies by its 16.16 ratio, half away from zero
pub fn direct(v: i64, em: i64, upm: i64) -> i64 {
    let (mut n, mut d) = (em << 16, upm << 16);
    let t = (n | d).trailing_zeros() as i64;
    if t > 1 {
        n >>= t - 1;
        d >>= t - 1;
    }
    let numer = if n < 0x200_0000 {
        n * 64
    } else {
        d >>= 6;
        n
    };
    let away = |x: i64, d: i64| if x >= 0 { (x + d / 2) / d } else { -((d / 2 - x) / d) };
    if numer > 0x7fff {
        let fixed = away(numer << 16, d).clamp(i32::MIN as i64, i32::MAX as i64);
        let m = v * fixed;
        ((m + 0x8000 - (m < 0) as i64) >> 16).clamp(i32::MIN as i64, i32::MAX as i64)
    } else if (d as u64).is_power_of_two() {
        (v * numer + d / 2) >> d.trailing_zeros()
    } else {
        away(v * numer, d)
    }
}

/// a design coordinate in 1/64 pixel through em / upm rounded to a 16.16 number (DW.RUN.FIT.GDI:
/// the clean-room notes, kikizake-re/dwrite, Follow-up E; MEASURED, golden dwrite, nofittie):
/// DWrite's fixed multiply of 64 v by the scale, half up but a negative exact half away from zero
pub fn fixed16(v: i64, em: i64, upm: i64) -> i64 {
    let s16 = ((em << 17) / upm + 1) >> 1;
    let m = 64 * v * s16;
    (m + 0x8000 - (m < 0) as i64) >> 16
}

/// Adjacent off-curve controls in 26.6 pixels (x right, y up).
/// The implicit join is in 1/64 *sample*, with y down, before translation.
pub fn cleartype_join(a: (i32, i32), b: (i32, i32)) -> (i64, i64) {
    // Two i32 controls times either grid dimension fit in i64.
    let x = i64::from(a.0).saturating_add(i64::from(b.0));
    let y = i64::from(a.1).saturating_add(i64::from(b.1));
    (x.saturating_mul(3), y.saturating_mul(-5).div_euclid(2))
}

/// each glyph's rectangles of the run on the mode's grid (see Grid)
pub fn rects(p: &Parsed, em: i64, g: Grid, scale: Scale, x4: i64, y4: i64, run: &[(u16, i64)]) -> Vec<Vec<(i64, i64, i64, i64)>> {
    let upm = p.upm as i64;
    let sc = |v: i16| match scale {
        Scale::Direct => direct(v as i64, em, upm),
        Scale::Fixed16 => fixed16(v as i64, em, upm),
    };
    // (a position in 1/64 sample snapped to 1/q pixel, a step of 64 n / q of them)
    let snap = |v: i64, n: i64, q: i64| if q == 0 { v } else { (v + 32 * n / q).div_euclid(64 * n / q) * (64 * n / q) };
    let mut pen = x4 * 16 * g.nx;
    let oy = snap(y4 * 16 * g.ny, g.ny, g.qy);
    let mut v = Vec::new();
    for &(gid, adv) in run {
        let gid = if gid >= p.num_glyphs { 0 } else { gid };
        let at = snap(pen, g.nx, g.qx);
        let mut gv = Vec::new();
        if let Some(Some((_, contours))) = p.glyphs.get(gid as usize) {
            for c in contours {
                let xs = c.iter().map(|q| q.0);
                let ys = c.iter().map(|q| q.1);
                let (fx0, fx1) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
                let (fy0, fy1) = (ys.clone().min().unwrap_or(0), ys.max().unwrap_or(0));
                gv.push((at + sc(fx0) * g.nx, oy - sc(fy1) * g.ny, at + sc(fx1) * g.nx, oy - sc(fy0) * g.ny));
            }
        }
        v.push(gv);
        pen += adv * 16 * g.nx;
    }
    v
}

/// the union of rectangles (each [lo, hi] along a scan line) crossing the scan line at `c`
fn spans(r: &[(i64, i64, i64, i64)], c: i64, horizontal: bool) -> Vec<(i64, i64)> {
    let mut v: Vec<(i64, i64)> = r.iter().filter(|q| if horizontal { q.1 <= c && c <= q.3 } else { q.0 <= c && c <= q.2 }).map(|q| if horizontal { (q.0, q.2) } else { (q.1, q.3) }).collect();
    v.sort();
    let mut m: Vec<(i64, i64)> = Vec::new();
    for s in v {
        match m.last_mut() {
            Some(l) if s.0 <= l.1 => l.1 = l.1.max(s.1),
            _ => m.push(s),
        }
    }
    m
}

/// MEASURED: the largest size whose textures have dropout control (32 has it, 39 not)
const DROPOUT_MAX_PPEM: i64 = 32;

/// whether the rasterizer keeps dropout control on (MEASURED: only up to a size)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dropout {
    On,
    Off,
}

impl Dropout {
    /// at `ppem` pixels an em
    pub fn at(ppem: i64) -> Dropout {
        if ppem <= DROPOUT_MAX_PPEM { Dropout::On } else { Dropout::Off }
    }
}

type Point = (i64, i64);

trait Samples {
    fn light(&mut self, p: Point);
    fn lit(&self, p: Point) -> bool;
}

impl Samples for std::collections::BTreeSet<Point> {
    fn light(&mut self, p: Point) { self.insert(p); }
    fn lit(&self, p: Point) -> bool { self.contains(&p) }
}

struct DenseSamples {
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
    height: usize,
    cells: Vec<bool>,
    spill: std::collections::BTreeSet<Point>,
}

impl DenseSamples {
    fn new(r: &[Bounds], x0: i64, y0: i64, x1: i64, y1: i64) -> Option<Self> {
        // Only use bounded, normalized geometry. Do not change public input
        // behavior for the original sparse path.
        if r.is_empty() || !bounds_supported(r) { return None; }
        let width = usize::try_from(x1.checked_sub(x0)?.checked_add(1)?).ok()?;
        let height = usize::try_from(y1.checked_sub(y0)?.checked_add(1)?).ok()?;
        let len = width.checked_mul(height)?;
        if len > 262_144 { return None; }
        // A single rectangle's center area is a lower bound on occupancy.
        let largest = r.iter().map(|&(a,b,c,d)| {
            // bounds_supported limits endpoints to ±2^40: the center
            // offsets and resulting sample differences fit in i64.
            let w = c.wrapping_sub(32).div_euclid(64).wrapping_sub(a.wrapping_add(31).div_euclid(64)).wrapping_add(1).max(0);
            let h = d.wrapping_sub(32).div_euclid(64).wrapping_sub(b.wrapping_add(31).div_euclid(64)).wrapping_add(1).max(0);
            w.saturating_mul(h)
        }).max()?;
        if largest < 256 || largest.saturating_mul(4) < i64::try_from(len).ok()? { return None; }
        let mut cells = Vec::new();
        cells.try_reserve_exact(len).ok()?;
        cells.resize(len, false);
        Some(Self { x0, y0, x1, y1, height, cells, spill: Default::default() })
    }

    fn index(&self, (x, y): Point) -> Option<usize> {
        if x < self.x0 || x > self.x1 || y < self.y0 || y > self.y1 { return None; }
        let x = usize::try_from(x.checked_sub(self.x0)?).ok()?;
        let y = usize::try_from(y.checked_sub(self.y0)?).ok()?;
        x.checked_mul(self.height)?.checked_add(y)
    }

    fn finish(self) -> std::collections::BTreeSet<Point> {
        // BTreeSet tuple order is x then y. Enumerate the dense cells in
        // exactly that order, irrespective of the raster's scan direction.
        let positions = (self.x0..=self.x1).flat_map(|x| (self.y0..=self.y1).map(move |y| (x, y)));
        let mut lit: std::collections::BTreeSet<_> = positions.zip(self.cells).filter_map(|(p, l)| l.then_some(p)).collect();
        lit.extend(self.spill);
        lit
    }
}

impl Samples for DenseSamples {
    fn light(&mut self, p: Point) {
        if let Some(cell) = self.index(p).and_then(|i| self.cells.get_mut(i)) {
            *cell = true;
        } else {
            // Defensive: preserve even a point outside the dense rectangle.
            self.spill.insert(p);
        }
    }
    fn lit(&self, p: Point) -> bool {
        self.index(p).and_then(|i| self.cells.get(i)).copied().unwrap_or_else(|| self.spill.contains(&p))
    }
}

fn sample_bounds(r: &[Bounds]) -> Bounds {
    let (mut y0, mut y1, mut x0, mut x1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for q in r {
        x0 = x0.min(q.0.div_euclid(64) - 1);
        x1 = x1.max(q.2.div_euclid(64) + 1);
        y0 = y0.min(q.1.div_euclid(64) - 1);
        y1 = y1.max(q.3.div_euclid(64) + 1);
    }
    (x0, y0, x1, y1)
}

/// the pixels the aliased rasterizer sets: those whose centers are inside, and (MEASURED:
/// dropout control) one pixel beside each scan line span between two crossings that holds no
/// center, chosen by the glyph's box
pub fn aliased(r: &[(i64, i64, i64, i64)], dropout: Dropout) -> Res<std::collections::BTreeSet<(i64, i64)>> {
    let (x0, y0, x1, y1) = sample_bounds(r);
    if let Some(mut dense) = DenseSamples::new(r, x0, y0, x1, y1) {
        scan(r, dropout, (x0, y0, x1, y1), &mut dense);
        return Ok(dense.finish());
    }
    let mut lit = std::collections::BTreeSet::new();
    scan(r, dropout, (x0, y0, x1, y1), &mut lit);
    Ok(lit)
}

fn scan(r: &[Bounds], dropout: Dropout, (x0, y0, x1, y1): Bounds, lit: &mut impl Samples) {
    let bx0 = r.iter().map(|q| q.0).min().unwrap_or(0);
    let by1 = r.iter().map(|q| q.3).max().unwrap_or(0);
    // (the pixels whose centers are inside, on every row, before any dropout)
    {
        for a in y0..=y1 {
            for (lo, hi) in spans(r, a * 64 + 32, true) {
                let (first, last) = ((lo - 32 + 63).div_euclid(64), (hi - 32).div_euclid(64));
                (first..=last).for_each(|b| {
                    lit.light((b, a));
                });
            }
        }
    }
    for (horizontal, a0, a1) in [(true, y0, y1), (false, x0, x1)] {
        for a in a0..=a1 {
            for (lo, hi) in spans(r, a * 64 + 32, horizontal) {
                // (the pixels whose centers are in [lo, hi]: a contour on a center sets it)
                let (first, last) = ((lo - 32 + 63).div_euclid(64), (hi - 32).div_euclid(64));
                let px = |b: i64| if horizontal { (b, a) } else { (a, b) };
                if first > last {
                    // MEASURED (dropout control): a span between two centers lights the pixel
                    // before it on a row (left) when that pixel's center is inside the glyph's box,
                    // else the one after; on a column the one after it (below) when its center is
                    // inside the box, else the one before (above)
                    hit(clause::DW_RUN_DROPOUT);
                    if dropout == Dropout::Off {
                        hit(clause::DW_RUN_DROPOUT_SIZE);
                    }
                    // MEASURED: none when either pixel beside the span is lit (by a center, or an earlier
                    // dropout)
                    if dropout == Dropout::Off || lit.lit(px(first - 1)) || lit.lit(px(first)) {
                        continue;
                    }
                    let b = if horizontal {
                        if (first - 1) * 64 + 32 >= bx0 { first - 1 } else { first }
                    } else if first * 64 + 32 <= by1 {
                        first
                    } else {
                        first - 1
                    };
                    lit.light(px(b));
                }
            }
        }
    }
}

/// how CreateGlyphRunAnalysis renders (the runner's dwrun modes)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// rendering aliased, measuring natural
    Aliased,
    /// natural symmetric, grayscale
    Gray,
    /// natural symmetric, ClearType 3x1
    ClearType,
    /// natural, grayscale
    Natural,
    /// GDI classic rendering and measuring
    Gdi,
    /// GDI natural rendering and measuring
    GdiNatural,
    /// rendering aliased, antialias ClearType
    CtAliased,
    /// natural, ClearType 3x1
    CtNatural,
    /// GDI classic, ClearType 3x1
    CtGdi,
    /// GDI natural, ClearType 3x1
    CtGdiNatural,
    /// natural symmetric grayscale, asked for the ClearType 3x1 texture
    Gray3x1,
    /// natural symmetric ClearType, asked for the aliased texture
    Ct1x1,
}

/// the grid fit mode asked for
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fit {
    Default,
    Enabled,
    Disabled,
}

impl Mode {
    /// a dwrun mode token: the mode, then .fit or .nofit for the grid fit mode
    pub fn parse(t: &str) -> Option<(Mode, Fit)> {
        let (m, f) = match t.split_once('.') {
            None => (t, Fit::Default),
            Some((m, "fit")) => (m, Fit::Enabled),
            Some((m, "nofit")) => (m, Fit::Disabled),
            Some(_) => return None,
        };
        let m = match m {
            "aliased" => Mode::Aliased,
            "gray" => Mode::Gray,
            "cleartype" => Mode::ClearType,
            "natural" => Mode::Natural,
            "gdi" => Mode::Gdi,
            "gdinatural" => Mode::GdiNatural,
            "ctaliased" => Mode::CtAliased,
            "ctnatural" => Mode::CtNatural,
            "ctgdi" => Mode::CtGdi,
            "ctgdinatural" => Mode::CtGdiNatural,
            "gray3x1" => Mode::Gray3x1,
            "ct1x1" => Mode::Ct1x1,
            _ => return None,
        };
        Some((m, f))
    }
}

pub fn run(p: &Parsed, mode: Mode, fit: Fit, em: i64, x4: i64, y4: i64, run: &[(u16, i64)]) -> Res<Vec<String>> {
    // MEASURED: the samples of each mode and where its glyphs' origins snap (aliased: one sample
    // a pixel, origin to the pixel; gray (natural symmetric): 4 x 4, unsnapped; natural: 8 x 1,
    // y to the pixel; GDI classic and natural: 8 x 1, origin to the pixel; ClearType: 6 x 5,
    // origin to the sample)
    // (the clean-room notes, kikizake-re/dwrite, Follow-up D: ClearType's natural and GDI modes draw on 6 x 1 samples, the
    // origin to the sample; GDI's to the pixel as its grayscale modes)
    let (g, clause) = match mode {
        Mode::Aliased | Mode::CtAliased => (Grid { nx: 1, ny: 1, qx: 1, qy: 1 }, clause::DW_RUN_ALIASED),
        Mode::CtNatural => (Grid { nx: 6, ny: 1, qx: 6, qy: 1 }, clause::DW_RUN_CLEARTYPE_6X1),
        Mode::CtGdi | Mode::CtGdiNatural => (Grid { nx: 6, ny: 1, qx: 1, qy: 1 }, clause::DW_RUN_CLEARTYPE_6X1),
        Mode::Gray3x1 | Mode::Ct1x1 => {
            // (the clean-room notes, kikizake-re/dwrite, Follow-up D: an analysis answers only the texture type of its
            // mode, an empty rect for the other)
            hit(clause::DW_RUN_TEXTURE);
            return Ok(vec!["bounds hr 00000000 0 0 0 0".into()]);
        }
        Mode::Gray => (Grid { nx: 4, ny: 4, qx: 0, qy: 0 }, clause::DW_RUN_GRAY),
        Mode::Natural => (Grid { nx: 8, ny: 1, qx: 0, qy: 1 }, clause::DW_RUN_NATURAL),
        Mode::Gdi | Mode::GdiNatural => (Grid { nx: 8, ny: 1, qx: 1, qy: 1 }, clause::DW_RUN_GDI),
        Mode::ClearType => (Grid { nx: 6, ny: 5, qx: 6, qy: 5 }, clause::DW_RUN_CLEARTYPE),
    };
    hit(clause);
    // MEASURED: the pen starts at the unsnapped origin and moves by each advance; each glyph
    // is drawn at the pen snapped as the mode snaps the origin
    if run.len() > 1 {
        hit(clause::DW_RUN_PEN);
    }
    // MEASURED: the texture's bounds hold the pixels dropout control lights, also at the sizes
    // where the texture itself has them off
    let (mut lit, mut on) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    let scale = match (mode, fit) {
        (Mode::ClearType, Fit::Default)
            if p.gasp.iter().find(|&&(max, _)| em <= i64::from(max))
                .is_some_and(|&(_, flags)| flags & 0x0c == 0x08) => Scale::Fixed16,
        (Mode::ClearType, Fit::Disabled) => {
            hit(clause::DW_RUN_FIT);
            Scale::Fixed16
        }
        (Mode::Gdi | Mode::GdiNatural | Mode::CtGdi | Mode::CtGdiNatural, Fit::Disabled) => {
            hit(clause::DW_RUN_FIT_GDI);
            Scale::Fixed16
        }
        // Without a symmetric gasp range the default uses direct scaling.
        (_, Fit::Default) => Scale::Direct,
        (Mode::Gdi | Mode::GdiNatural | Mode::CtGdi | Mode::CtGdiNatural, Fit::Enabled)
        | (Mode::ClearType, Fit::Enabled)
        | (Mode::Aliased | Mode::CtAliased | Mode::Gray | Mode::Natural | Mode::CtNatural | Mode::Gray3x1 | Mode::Ct1x1, Fit::Enabled | Fit::Disabled) => {
            hit(clause::DW_RUN_FIT);
            Scale::Direct
        }
    };
    let dropout = Dropout::at(em);
    let cleartype = matches!(mode, Mode::ClearType | Mode::CtNatural | Mode::CtGdi | Mode::CtGdiNatural);
    let glyphs = rects(p, em, g, scale, x4, y4, run);
    // A single dense glyph already has its unique sample membership. Count it
    // directly, instead of materializing every point in a second tree.
    if let [r] = glyphs.as_slice()
        && let Some(val) = dense_values(r, dropout, g, cleartype)
    {
        let on = if dropout == Dropout::Off {
            Some(match dense_values(r, Dropout::On, g, cleartype) {
                Some(values) => values,
                None => TextureValues::Sparse(values(&aliased(r, Dropout::On)?, g, cleartype)),
            })
        } else {
            None
        };
        return texture_rows(&val, on.as_ref(), cleartype, x4, y4);
    }
    for r in glyphs {
        // The first nonempty set already owns all its ordered samples.
        // Do not insert the same points into a second empty tree.
        let samples = aliased(&r, dropout)?;
        if lit.is_empty() {
            lit = samples;
        } else {
            lit.extend(samples);
        }
        if dropout == Dropout::Off {
            let samples = aliased(&r, Dropout::On)?;
            if on.is_empty() {
                on = samples;
            } else {
                on.extend(samples);
            }
        }
    }
    texture(&lit, (dropout == Dropout::Off).then_some(&on), g, cleartype, x4, y4)
}

/// A monotone strip crossing a single sample line through the join. Above
/// 32 ppem only the bounds include dropouts: the perpendicular scans
/// project the full strip onto that line, including both endpoint extrema.
pub fn cleartype_strip(a: (i64, i64), b: (i64, i64), edge: (i64, i64)) -> Res<Vec<String>> {
    let r = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
    let lit = aliased(&[r], Dropout::Off)?;
    let extent = if a.0 == b.0 {
        (r.0, r.1.min(edge.1), r.2, r.3.max(edge.1))
    } else {
        (r.0.min(edge.0), r.1, r.2.max(edge.0), r.3)
    };
    let on = aliased(&[extent], Dropout::On)?;
    texture(&lit, Some(&on), Grid { nx: 6, ny: 5, qx: 6, qy: 5 }, true, 0, 0)
}

fn texture(lit: &std::collections::BTreeSet<(i64, i64)>, on: Option<&std::collections::BTreeSet<(i64, i64)>>, g: Grid, cleartype: bool, x4: i64, y4: i64) -> Res<Vec<String>> {
    let val = TextureValues::Sparse(values(lit, g, cleartype));
    // At sizes with dropout enabled, the texture itself is the bounds
    // raster, and the same sample conversion applies to both.
    let bounds = on.map(|set| TextureValues::Sparse(values(set, g, cleartype)));
    texture_rows(&val, bounds.as_ref(), cleartype, x4, y4)
}

/// Successful bounded dense counts need no per-pixel tree nodes. Keep the
/// same nonzero extent in subpixel coordinates as the sparse representation.
struct DenseTexture {
    x0: i64,
    y0: i64,
    rows: usize,
    cols: usize,
    cells: Vec<u8>,
    extent: Option<Bounds>,
}

impl DenseTexture {
    fn value(&self, (x, y): Point) -> Option<u8> {
        let x = usize::try_from(x.checked_sub(self.x0)?).ok()?;
        let y = usize::try_from(y.checked_sub(self.y0)?).ok()?;
        if x >= self.cols || y >= self.rows { return None; }
        self.cells.get(x.checked_mul(self.rows)?.checked_add(y)?).copied()
    }
}

enum TextureValues {
    Dense(DenseTexture),
    Sparse(std::collections::BTreeMap<Point, i64>),
}

impl TextureValues {
    fn extent(&self, bpp: i64) -> Option<Bounds> {
        match self {
            Self::Dense(dense) => dense.extent.map(|(x0,y0,x1,y1)| (x0.div_euclid(bpp), y0, x1.div_euclid(bpp), y1)),
            Self::Sparse(values) => {
                let xs = values.keys().map(|k| k.0.div_euclid(bpp));
                let ys = values.keys().map(|k| k.1);
                Some((xs.clone().min()?, ys.clone().min()?, xs.max()?, ys.max()?))
            }
        }
    }

    fn value(&self, p: Point) -> i64 {
        match self {
            Self::Dense(dense) => dense.value(p).map_or(0, i64::from),
            Self::Sparse(values) => values.get(&p).copied().unwrap_or(0),
        }
    }
}

fn texture_rows(val: &TextureValues, on: Option<&TextureValues>, cleartype: bool, x4: i64, y4: i64) -> Res<Vec<String>> {
    let bound = on.unwrap_or(val);
    let bpp = if cleartype { 3 } else { 1 };
    let mut out = Vec::new();
    match bound.extent(bpp) {
        Some((x0, y0, x1, y1)) => {
            out.push(format!("bounds hr 00000000 {x0} {y0} {} {}", x1 + 1, y1 + 1));
            for y in y0..=y1 {
                out.push((x0 * bpp..(x1 + 1) * bpp).map(|x| format!("{:02x}", val.value((x, y)))).collect());
            }
        }
        _ => {
            // MEASURED: nothing lit: empty bounds at the origin rounded to the pixel
            hit(clause::DW_RUN_EMPTY);
            let snap = |v: i64| (v + 2).div_euclid(4);
            let (x, y) = (snap(x4), snap(y4));
            out.push(format!("bounds hr 00000000 {x} {y} {x} {y}"));
        }
    }
    Ok(out)
}

/// Count a bounded dense single glyph without first building an ordered set
/// of every lit sample. A spilled point or a failed counter allocation uses
/// the old materialized path, preserving all already drawn dropout points.
fn dense_values(r: &[Bounds], dropout: Dropout, g: Grid, cleartype: bool) -> Option<TextureValues> {
    let bounds = sample_bounds(r);
    let mut dense = DenseSamples::new(r, bounds.0, bounds.1, bounds.2, bounds.3)?;
    scan(r, dropout, bounds, &mut dense);
    let counts = if cleartype { ct_counts(&dense, g) } else { gray_counts(&dense, g) };
    Some(match counts {
        Some(texture) => TextureValues::Dense(texture),
        None => TextureValues::Sparse(values(&dense.finish(), g, cleartype)),
    })
}

/// Grayscale has one counter per pixel. Every lit sample contributes once
/// to its Euclidean pixel; the largest grid has just 16 samples per pixel.
fn gray_counts(dense: &DenseSamples, g: Grid) -> Option<DenseTexture> {
    if !dense.spill.is_empty() || !matches!((g.nx, g.ny), (1, 1) | (4, 4) | (8, 1)) { return None; }
    let px0 = dense.x0.div_euclid(g.nx);
    let px1 = dense.x1.div_euclid(g.nx);
    let py0 = dense.y0.div_euclid(g.ny);
    let py1 = dense.y1.div_euclid(g.ny);
    let cols = usize::try_from(px1.checked_sub(px0)?.checked_add(1)?).ok()?;
    let rows = usize::try_from(py1.checked_sub(py0)?.checked_add(1)?).ok()?;
    let len = cols.checked_mul(rows)?;
    if len > 262_144 { return None; }
    let mut cells = Vec::<u8>::new();
    cells.try_reserve_exact(len).ok()?;
    cells.resize(len, 0);
    for (x, column) in (dense.x0..=dense.x1).zip(dense.cells.chunks_exact(dense.height)) {
        let px = usize::try_from(x.div_euclid(g.nx).checked_sub(px0)?).ok()?;
        let at = px.checked_mul(rows)?;
        for (y, &lit) in (dense.y0..=dense.y1).zip(column) {
            if lit {
                let py = usize::try_from(y.div_euclid(g.ny).checked_sub(py0)?).ok()?;
                let slot = cells.get_mut(at.checked_add(py)?)?;
                *slot = slot.checked_add(1)?;
            }
        }
    }
    let n = u16::try_from(g.nx.checked_mul(g.ny)?).ok()?;
    let mut extent = None;
    for (i, cell) in cells.iter_mut().enumerate() {
        if *cell == 0 { continue; }
        // Same half-up division as values(), in the existing one-byte array.
        let value = u16::from(*cell).checked_mul(510)?.checked_add(n)?.checked_div(n.checked_mul(2)?)?;
        *cell = u8::try_from(value).ok()?;
        if *cell != 0 {
            let x = px0.checked_add(i64::try_from(i.checked_div(rows)?).ok()?)?;
            let y = py0.checked_add(i64::try_from(i.checked_rem(rows)?).ok()?)?;
            cover(&mut extent, (x, y, x, y));
        }
    }
    Some(DenseTexture { x0: px0, y0: py0, rows, cols, cells, extent })
}

fn ct_counts(dense: &DenseSamples, g: Grid) -> Option<DenseTexture> {
    if !dense.spill.is_empty() { return None; }
    let weights: &[i64] = match g.ny {
        1 => &[36],
        5 => &[4, 9, 10, 9, 4],
        _ => return None,
    };
    // Two horizontal samples per subpixel, plus one subpixel for the filter
    // on each side. All divisions are Euclidean, including negative origins.
    let sx0 = dense.x0.div_euclid(2).checked_sub(1)?;
    let sx1 = dense.x1.div_euclid(2).checked_add(1)?;
    let py0 = dense.y0.div_euclid(g.ny);
    let py1 = dense.y1.div_euclid(g.ny);
    let cols = usize::try_from(sx1.checked_sub(sx0)?.checked_add(1)?).ok()?;
    let rows = usize::try_from(py1.checked_sub(py0)?.checked_add(1)?).ok()?;
    let len = cols.checked_mul(rows)?;
    if len > 262_144 { return None; }
    let mut counts = Vec::new();
    counts.try_reserve_exact(len).ok()?;
    counts.resize(len, 0i64);
    // First sum the unique lit samples belonging to each subpixel. The
    // original scatter adds each such weight to this and its two neighbors;
    // summing the three completed counters is the same integer expression.
    for (x, column) in (dense.x0..=dense.x1).zip(dense.cells.chunks_exact(dense.height)) {
        let s = usize::try_from(x.div_euclid(2).checked_sub(sx0)?).ok()?;
        let at = s.checked_mul(rows)?;
        for (y, &lit) in (dense.y0..=dense.y1).zip(column) {
            if lit {
                let py = usize::try_from(y.div_euclid(g.ny).checked_sub(py0)?).ok()?;
                let w = *weights.get(usize::try_from(y.rem_euclid(g.ny)).ok()?)?;
                // Each central counter has at most 2*36 weight.
                let slot = counts.get_mut(at.checked_add(py)?)?;
                *slot = slot.checked_add(w)?;
            }
        }
    }
    let mut cells = Vec::new();
    cells.try_reserve_exact(len).ok()?;
    let mut extent = None;
    for (i, &v) in counts.iter().enumerate() {
        let left = i.checked_sub(rows).and_then(|j| counts.get(j)).copied().unwrap_or(0);
        let right = i.checked_add(rows).and_then(|j| counts.get(j)).copied().unwrap_or(0);
        let total = left.checked_add(v)?.checked_add(right)?;
        let value = total.checked_mul(510)?.checked_add(216)?.div_euclid(432);
        let value = u8::try_from(value).ok()?;
        cells.push(value);
        if value != 0 {
            let x = sx0.checked_add(i64::try_from(i.checked_div(rows)?).ok()?)?;
            let y = py0.checked_add(i64::try_from(i.checked_rem(rows)?).ok()?)?;
            cover(&mut extent, (x, y, x, y));
        }
    }
    Some(DenseTexture { x0: sx0, y0: py0, rows, cols, cells, extent })
}

/// each pixel's (or ClearType subpixel's) nonzero value, of the samples lit
fn values(lit: &std::collections::BTreeSet<(i64, i64)>, g: Grid, cleartype: bool) -> std::collections::BTreeMap<(i64, i64), i64> {
    let mut val: std::collections::BTreeMap<(i64, i64), i64> = Default::default();
    if cleartype {
        // MEASURED: a subpixel is 2 x 5 samples, the 5 rows weighted 4 9 10 9 4 (/36); each
        // subpixel's value is the sum of it and its two neighbours, of 255 for 6 x 36
        // (the clean-room notes, kikizake-re/dwrite, Follow-up D: on 6 x 1 samples the one row weighs all 36: (255 n + 3) / 6)
        let w: &[i64] = if g.ny == 1 { &[36] } else { &[4, 9, 10, 9, 4] };
        let mut acc: std::collections::BTreeMap<(i64, i64), i64> = Default::default();
        for &(x, y) in lit {
            let s = x.div_euclid(2);
            for d in -1..=1 {
                *acc.entry((s + d, y.div_euclid(g.ny))).or_default() += w[y.rem_euclid(g.ny) as usize];
            }
        }
        for (k, v) in acc {
            val.insert(k, (2 * 255 * v + 216).div_euclid(432));
        }
    } else {
        let n = g.nx * g.ny;
        let mut acc: std::collections::BTreeMap<(i64, i64), i64> = Default::default();
        for &(x, y) in lit {
            *acc.entry((x.div_euclid(g.nx), y.div_euclid(g.ny))).or_default() += 1;
        }
        for (k, v) in acc {
            val.insert(k, (2 * 255 * v + n).div_euclid(2 * n));
        }
    }
    val.retain(|_, v| *v != 0);
    val
}

// Black-box scans need only bounds and membership during dropout control. Keep
// the materialized texture rasterizer as the reference and for other callers.
type Bounds = (i64, i64, i64, i64);

fn bounds_supported(r: &[Bounds]) -> bool {
    // In this range every sample center, adjacent pixel, and exclusive bound
    // used by the scan is representable. Leave other public inputs to aliased.
    const LIMIT: i64 = 1 << 40;
    r.iter().all(|&(x0,y0,x1,y1)| x0 <= x1 && y0 <= y1
        && [x0, y0, x1, y1].into_iter().all(|v| (-LIMIT..=LIMIT).contains(&v)))
}

fn cover(bounds: &mut Option<Bounds>, r: Bounds) {
    *bounds = Some(match *bounds {
        Some(b) => (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
        None => r,
    });
}

fn aliased_bounds(r: &[Bounds]) -> Option<Bounds> {
    // bounds_supported limits rect coordinates to ±2^40; scan indices and
    // their neighbors are at most 2^34 + 2 in magnitude. All sample-center
    // and endpoint arithmetic fits i64, so these operations cannot wrap.
    let (mut y0, mut y1, mut x0, mut x1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for q in r {
        x0 = x0.min(q.0.div_euclid(64).wrapping_sub(1));
        x1 = x1.max(q.2.div_euclid(64).wrapping_add(1));
        y0 = y0.min(q.1.div_euclid(64).wrapping_sub(1));
        y1 = y1.max(q.3.div_euclid(64).wrapping_add(1));
    }
    let bx0 = r.iter().map(|q| q.0).min().unwrap_or(0);
    let by1 = r.iter().map(|q| q.3).max().unwrap_or(0);
    let mut bounds = None;
    // Every interior span is contiguous: its endpoints determine its bounds.
    // The original scan tests closed rectangles at the sample centers.
    for a in y0..=y1 {
        for (lo, hi) in spans(r, a.wrapping_mul(64).wrapping_add(32), true) {
            let (first, last) = (lo.wrapping_sub(32).wrapping_add(63).div_euclid(64), hi.wrapping_sub(32).div_euclid(64));
            if first <= last {
                cover(&mut bounds, (first, a, last.wrapping_add(1), a.wrapping_add(1)));
            }
        }
    }
    let inside = |(x, y): (i64, i64)| {
        let (x, y) = (x.wrapping_mul(64).wrapping_add(32), y.wrapping_mul(64).wrapping_add(32));
        r.iter().any(|q| q.0 <= x && x <= q.2 && q.1 <= y && y <= q.3)
    };
    // Preserve both dropout passes, including membership of earlier dropouts.
    // Interior membership is the union of the original closed rectangles.
    let mut drops = std::collections::BTreeSet::new();
    for (horizontal, a0, a1) in [(true, y0, y1), (false, x0, x1)] {
        for a in a0..=a1 {
            for (lo, hi) in spans(r, a.wrapping_mul(64).wrapping_add(32), horizontal) {
                let (first, last) = (lo.wrapping_sub(32).wrapping_add(63).div_euclid(64), hi.wrapping_sub(32).div_euclid(64));
                if first > last {
                    hit(clause::DW_RUN_DROPOUT);
                    let px = |b: i64| if horizontal { (b, a) } else { (a, b) };
                    let lit = |p| inside(p) || drops.contains(&p);
                    if lit(px(first.wrapping_sub(1))) || lit(px(first)) {
                        continue;
                    }
                    let b = if horizontal {
                        if first.wrapping_sub(1).wrapping_mul(64).wrapping_add(32) >= bx0 { first.wrapping_sub(1) } else { first }
                    } else if first.wrapping_mul(64).wrapping_add(32) <= by1 {
                        first
                    } else {
                        first.wrapping_sub(1)
                    };
                    let (x, y) = px(b);
                    drops.insert((x, y));
                    cover(&mut bounds, (x, y, x.wrapping_add(1), y.wrapping_add(1)));
                }
            }
        }
    }
    bounds
}

/// the black box of glyph `gid` at `ppem` with its origin at (0, 0), in samples of an nx by ny
/// grid (x0, y0, x1, y1: the lit samples' columns x0..x1 and rows y0..y1, y down); None when
/// nothing is lit
pub fn black_box(p: &Parsed, ppem: i64, gid: u16, nx: i64, ny: i64) -> Res<Option<(i64, i64, i64, i64)>> {
    let g = Grid { nx, ny, qx: 0, qy: 0 };
    let glyphs = rects(p, ppem, g, Scale::Direct, 0, 0, &[(gid, 0)]);
    if glyphs.iter().all(|r| bounds_supported(r)) {
        let mut bounds = None;
        for r in &glyphs {
            if let Some(b) = aliased_bounds(r) {
                cover(&mut bounds, b);
            }
        }
        return Ok(bounds);
    }
    let mut lit = std::collections::BTreeSet::new();
    for r in glyphs {
        lit.extend(aliased(&r, Dropout::On)?);
    }
    let xs = lit.iter().map(|q| q.0);
    let ys = lit.iter().map(|q| q.1);
    Ok(match (xs.clone().min(), ys.clone().min(), xs.max(), ys.max()) {
        (Some(x0), Some(y0), Some(x1), Some(y1)) => Some((x0, y0, x1 + 1, y1 + 1)),
        _ => None,
    })
}

#[cfg(test)]
mod black_box_tests {
    use super::*;

    #[test]
    fn dense_gray_counts_match_materialized_sample_map() {
        let check = |dense: DenseSamples, grid: Grid| {
            let actual = gray_counts(&dense, grid).unwrap();
            let expected = values(&dense.finish(), grid, false);
            let mut map = std::collections::BTreeMap::new();
            for (i, &cell) in actual.cells.iter().enumerate() {
                let x = actual.x0 + i64::try_from(i / actual.rows).unwrap();
                let y = actual.y0 + i64::try_from(i % actual.rows).unwrap();
                assert_eq!(actual.value((x, y)), Some(cell));
                if cell != 0 { map.insert((x, y), i64::from(cell)); }
            }
            assert_eq!(map, expected);
            assert_eq!(TextureValues::Dense(actual).extent(1), TextureValues::Sparse(expected).extent(1));
        };
        for (nx, ny, width, height) in [(1, 1, 2usize, 2usize), (4, 4, 4, 4), (8, 1, 8, 1)] {
            let grid = Grid { nx, ny, qx: 0, qy: 0 };
            // All masks, both pixel-aligned and spanning negative pixel boundaries.
            for (x0, y0) in [(0, 0), (-3, -2)] {
                for mask in 0..(1usize << (width * height)) {
                    check(DenseSamples {
                        x0, y0,
                        x1: x0 + i64::try_from(width).unwrap() - 1,
                        y1: y0 + i64::try_from(height).unwrap() - 1,
                        height,
                        cells: (0..width * height).map(|i| mask & (1 << i) != 0).collect(),
                        spill: Default::default(),
                    }, grid);
                }
            }
        }
        let spilled = DenseSamples {
            x0: -1, y0: -1, x1: 0, y1: 0, height: 2,
            cells: vec![true; 4], spill: std::collections::BTreeSet::from([(100, 100)]),
        };
        assert!(gray_counts(&spilled, Grid { nx: 4, ny: 4, qx: 0, qy: 0 }).is_none());
        let unsupported = DenseSamples {
            x0: 0, y0: 0, x1: 1, y1: 1, height: 2,
            cells: vec![true; 4], spill: Default::default(),
        };
        assert!(gray_counts(&unsupported, Grid { nx: 2, ny: 2, qx: 0, qy: 0 }).is_none());
    }

    #[test]
    fn dense_cleartype_counts_match_materialized_sample_scatter() {
        // Every mask of a 2x5 subpixel, or of the six 1-row filter samples,
        // at both positive and negative offsets; exercise rounding and edges.
        let check = |dense: DenseSamples, grid: Grid| {
            let actual = ct_counts(&dense, grid).unwrap();
            let expected = values(&dense.finish(), grid, true);
            let mut map = std::collections::BTreeMap::new();
            for (i, &cell) in actual.cells.iter().enumerate() {
                let x = actual.x0 + i64::try_from(i / actual.rows).unwrap();
                let y = actual.y0 + i64::try_from(i % actual.rows).unwrap();
                assert_eq!(actual.value((x, y)), Some(cell));
                if cell != 0 { map.insert((x, y), i64::from(cell)); }
            }
            assert_eq!(map, expected);
            let want_extent = TextureValues::Sparse(expected).extent(3);
            let got_extent = TextureValues::Dense(actual).extent(3);
            assert_eq!(got_extent, want_extent);
        };
        for (ny, width, height) in [(1, 6usize, 1usize), (5, 2, 5)] {
            let grid = Grid { nx: 6, ny, qx: 6, qy: ny };
            for x0 in -5i64..=5 {
                for y0 in -2i64..=2 {
                    for mask in 0..(1usize << (width * height)) {
                        check(DenseSamples {
                            x0, y0,
                            x1: x0 + i64::try_from(width).unwrap() - 1,
                            y1: y0 + i64::try_from(height).unwrap() - 1,
                            height,
                            cells: (0..width * height).map(|i| mask & (1 << i) != 0).collect(),
                            spill: Default::default(),
                        }, grid);
                    }
                }
            }
        }
        let grid = Grid { nx: 6, ny: 5, qx: 6, qy: 5 };
        check(DenseSamples {
            x0: -3, y0: -3, x1: 2, y1: 1, height: 5,
            cells: vec![true; 30], spill: Default::default(),
        }, grid);
        let spilled = DenseSamples {
            x0: -3, y0: -3, x1: 2, y1: 1, height: 5,
            cells: vec![true; 30], spill: std::collections::BTreeSet::from([(100, 100)]),
        };
        assert!(ct_counts(&spilled, grid).is_none());
        let oversized = DenseSamples {
            x0: 0, y0: 0, x1: 0, y1: 262_143, height: 262_144,
            cells: vec![false; 262_144], spill: Default::default(),
        };
        assert!(ct_counts(&oversized, Grid { nx: 6, ny: 1, qx: 6, qy: 1 }).is_none());
    }

    fn check(r: &[Bounds]) {
        assert!(bounds_supported(r));
        let _ = crate::spec::take();
        let lit = aliased(r, Dropout::On).unwrap();
        let want_hits = crate::spec::take();
        let want = match (lit.iter().map(|p| p.0).min(), lit.iter().map(|p| p.1).min(),
                          lit.iter().map(|p| p.0).max(), lit.iter().map(|p| p.1).max()) {
            (Some(x0), Some(y0), Some(x1), Some(y1)) => Some((x0, y0, x1.saturating_add(1), y1.saturating_add(1))),
            _ => None,
        };
        assert_eq!(aliased_bounds(r), want, "{r:?}");
        assert_eq!(crate::spec::take(), want_hits, "{r:?}");
    }

    #[test]
    fn sparse_black_box_matches_materialized_samples_and_hits() {
        check(&[]);
        let coords = [-129, -96, -64, -33, -32, -31, 0, 31, 32, 33, 64, 96, 129];
        for &x0 in &coords { for &x1 in coords.iter().filter(|&&x| x >= x0) {
            for &y0 in &coords { for &y1 in coords.iter().filter(|&&y| y >= y0) {
                check(&[(x0,y0,x1,y1)]);
            }}
        }}
        let coords = [-33, -32, 0, 32, 33];
        let mut rects = Vec::new();
        for &x0 in &coords { for &x1 in coords.iter().filter(|&&x| x >= x0) {
            for &y0 in &coords { for &y1 in coords.iter().filter(|&&y| y >= y0) {
                rects.push((x0,y0,x1,y1));
            }}
        }}
        // Ordered pairs include overlaps, duplicates, separate contours, touching
        // centers and suppression by earlier horizontal/vertical dropout pixels.
        for &a in &rects { for &b in &rects { check(&[a,b]); }}
        let mut rng = crate::rng::XorShift32::new(0x4457_4242);
        for _ in 0..4096 {
            let mut r = Vec::new();
            for _ in 0..3 {
                let (x0,x1,y0,y1) = (rng.range(-192,192),rng.range(-192,192),rng.range(-192,192),rng.range(-192,192));
                r.push((x0.min(x1),y0.min(y1),x0.max(x1),y0.max(y1)));
            }
            check(&r);
        }
        assert!(!bounds_supported(&[(1,0,0,1)]));
        assert!(!bounds_supported(&[(0,1,1,0)]));
        assert!(!bounds_supported(&[(0,0,i64::MAX,1)]));
        assert!(!bounds_supported(&[(i64::MIN,0,1,1)]));
    }
}
