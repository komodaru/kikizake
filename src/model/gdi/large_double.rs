//! GDI.STRETCH.HALFTONE — large bitmap enlargements (issue #655).
use super::Surf;
use std::collections::BTreeSet;
mod axis;
use axis::Axis;
pub(super) use axis::mixed_taps;

pub(super) struct Source<'a> {
    pub(super) image: &'a Surf,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: i32,
    pub(super) height: i32,
}

pub(super) enum Filter {
    VerticalFirst(Scale, Scale),
    HorizontalFirst(Axis, Axis),
}

impl Filter {
    pub(super) fn new(sw: i32, sh: i32, w: i32, h: i32) -> Option<Self> {
        if let (Some(x), Some(y)) = (Scale::new(sw, w), Scale::new(sh, h)) {
            return Some(Self::VerticalFirst(x, y));
        }
        if sw == w && sh == h {
            return None;
        }
        Some(Self::HorizontalFirst(Axis::new(sw, w)?, Axis::new(sh, h)?))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Scale {
    src: i64,
    dst: i64,
}

impl Scale {
    fn new(src: i32, dst: i32) -> Option<Self> {
        let (src, dst) = (i64::from(src), i64::from(dst));
        (src > 0 && dst > src && dst <= src.wrapping_mul(5)).then_some(Self { src, dst })
    }

    fn boundary(self, i: i64) -> i64 {
        i.wrapping_mul(self.dst).wrapping_add(self.src / 2).checked_div(self.src).unwrap_or_default()
    }

    fn sample(self, pos: i32, read: impl Fn(i32) -> i32) -> i32 {
        // Invert the half-up boundaries without allocating a destination-sized
        // map. A sample exactly on a source boundary belongs to the left run.
        let pos = i64::from(pos);
        let center = pos.wrapping_mul(2).wrapping_add(1).wrapping_mul(self.src).wrapping_sub(1);
        let index = center.checked_div(self.dst.wrapping_mul(2)).unwrap_or_default();
        let start = self.boundary(index);
        let length = self.boundary(index.wrapping_add(1)).wrapping_sub(start);
        let phase = pos.wrapping_sub(start);
        let i = i32::try_from(index).unwrap_or_default();
        // Mirror the first half of each run. Only the completed weighted
        // sum is rounded, once per axis.
        let other = length.wrapping_sub(1).wrapping_sub(phase);
        let (a, middle, b) = match (length, phase.min(other)) {
            (1, _) => (5, 22, 5),
            (2, _) => (8, 24, 0),
            (3 | 4, 0) => (12, 20, 0),
            (3, _) => (2, 28, 2),
            (4, _) => (6, 24, 2),
            (5, 0) => (13, 19, 0),
            (5, 1) => (6, 25, 1),
            _ => (3, 26, 3),
        };
        let (left, right) = if phase > other { (b, a) } else { (a, b) };
        let mut sum = read(i).wrapping_mul(middle).wrapping_add(16);
        if left != 0 {
            sum = sum.wrapping_add(read(i.wrapping_sub(1)).wrapping_mul(left));
        }
        if right != 0 {
            sum = sum.wrapping_add(read(i.wrapping_add(1)).wrapping_mul(right));
        }
        sum >> 5
    }
}

pub(super) fn color(image: &Surf, x: i32, y: i32) -> u32 {
    let [b, g, r] = super::halftone_srcbytes(image, x, y);
    u32::from_le_bytes([b, g, r, 0])
}

impl Source<'_> {
    fn rgb(&self, x: i32, y: i32) -> u32 {
        color(self.image, self.x.wrapping_add(x), self.y.wrapping_add(y))
    }

    fn key(&self, x: i32, y: i32) -> u32 {
        let c = self.rgb(x, y);
        if c >> 16 == c & 255 { c & 0xfcfcfc } else { c }
    }

    // The two decisions for large mixed transfers differ at exactly 20 keys.
    pub(super) fn sampled_colors(&self) -> usize {
        let mut colors = BTreeSet::new();
        for y in (0..self.height).step_by(6) {
            for x in 0..self.width {
                if colors.insert(self.key(x, y)) && colors.len() == 21 {
                    return 21;
                }
            }
        }
        colors.len()
    }

    pub(super) fn interpolates(&self) -> bool {
        if i64::from(self.width).wrapping_mul(i64::from(self.height)) > 16384 {
            return self.sampled_colors() >= 20;
        }
        self.productive_rows(0)
    }

    pub(super) fn productive_rows(&self, minimum_colors: usize) -> bool {
        let rows = 2304i32.checked_div(self.width).unwrap_or_default().wrapping_add(1);
        let mut spare = self.height.wrapping_sub(rows);
        let area = self.width.unsigned_abs().wrapping_mul(rows.unsigned_abs());
        let limit = if spare == 0 { area / 8 } else { area / 16 };
        let limit = usize::try_from(limit).unwrap_or_default();
        let mut colors = BTreeSet::new();
        for y in 0..self.height {
            let before = colors.len();
            for x in 0..self.width {
                if colors.insert(self.key(x, y)) && colors.len() > limit {
                    // The overflowing color does not count as an addition to this row.
                    return spare > 0 || before < limit;
                }
            }
            if colors.len() == before {
                if spare == 0 {
                    return false;
                }
                spare = spare.wrapping_sub(1);
            }
        }
        colors.len() >= minimum_colors
    }

    pub(super) fn pixel(&self, x: i32, y: i32, filter: &Filter) -> u32 {
        let right = self.width.wrapping_sub(1);
        let bottom = self.height.wrapping_sub(1);
        let channel = |shift: u32| {
            let read = |u: i32, v: i32| {
                i32::try_from((self.rgb(u.clamp(0, right), v.clamp(0, bottom)) >> shift) & 255).unwrap_or_default()
            };
            let sharpen = |u: i32, v: i32| {
                let center = read(u, v);
                let delta = center.wrapping_mul(4)
                    .wrapping_sub(read(u.wrapping_sub(1), v))
                    .wrapping_sub(read(u.wrapping_add(1), v))
                    .wrapping_sub(read(u, v.wrapping_sub(1)))
                    .wrapping_sub(read(u, v.wrapping_add(1)));
                center.wrapping_add(delta >> 3).clamp(0, 255)
            };
            let value = match filter {
                // Vertical edges extend before sharpening, horizontal edges afterwards.
                Filter::VerticalFirst(horizontal, vertical) =>
                    horizontal.sample(x, |u| vertical.sample(y, |v| sharpen(u.clamp(0, right), v))),
                // One unchanged axis or a ratio above five: extend the
                // sharpened edges. An unchanged axis adds no sharpness.
                Filter::HorizontalFirst(horizontal, vertical) => {
                    let sample = |u: i32, v: i32| {
                        let center = read(u, v);
                        let pair = if horizontal.identity() {
                            read(u, v.wrapping_sub(1)).wrapping_add(read(u, v.wrapping_add(1)))
                        } else if vertical.identity() {
                            read(u.wrapping_sub(1), v).wrapping_add(read(u.wrapping_add(1), v))
                        } else {
                            return sharpen(u, v);
                        };
                        (center.wrapping_mul(6).wrapping_sub(pair) >> 2).clamp(0, 255)
                    };
                    vertical.sample(y, |v| horizontal.sample(x, |u| sample(u, v)))
                }
            };
            value.unsigned_abs().wrapping_shl(shift)
        };
        channel(0) | channel(8) | channel(16)
    }
}

/// The packed 1- and 4-bit sources compare palette colors in RGB order.
/// This keeps the 4:8:1 diagonal selection independent of DIB byte order.
pub(super) struct Checkers {
    pixels: Vec<[u8; 3]>,
    origin: (i32, i32),
    width: usize,
}

impl Checkers {
    pub(super) fn new(image: &Surf, xs: std::ops::Range<i32>, ys: std::ops::Range<i32>) -> Self {
        let origin = (xs.start, ys.start);
        let (width, height) = (xs.len(), ys.len());
        let mut pixels = Vec::new();
        for y in ys {
            for x in xs.clone() {
                let [b, g, r] = super::halftone_srcbytes(image, x, y);
                pixels.push([r, g, b]);
            }
        }
        super::halftone_despeckle(&mut pixels, width, height);
        Self { pixels, origin, width }
    }

    pub(super) fn pixel(&self, x: i32, y: i32) -> Option<u32> {
        let i = usize::try_from(x.checked_sub(self.origin.0)?).ok()?;
        let j = usize::try_from(y.checked_sub(self.origin.1)?).ok()?;
        if i >= self.width {
            return None;
        }
        let &[r, g, b] = self.pixels.get(j.checked_mul(self.width)?.checked_add(i)?)?;
        Some(u32::from_le_bytes([b, g, r, 0]))
    }
}
