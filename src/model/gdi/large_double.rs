//! GDI.STRETCH.HALFTONE — the large 2x through 8x BGRX transfer (issue #655).
use super::{Surf, halftone_enlarge_axis};
use std::collections::BTreeSet;
use std::num::NonZeroI32;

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
        let factor = |src: i32, dst: i32| (2..=8).find(|&n| src.checked_mul(n) == Some(dst));
        let (x, y) = (factor(sw, w)?, factor(sh, h)?);
        if x.max(y) >= 6 {
            Some(Self::HorizontalFirst(Axis::new(NonZeroI32::new(x)?), Axis::new(NonZeroI32::new(y)?)))
        } else {
            Some(Self::VerticalFirst(Scale::new(x)?, Scale::new(y)?))
        }
    }
}

pub(super) struct Axis {
    scale: NonZeroI32,
    phases: Vec<Vec<(i32, i64)>>,
}

impl Axis {
    fn new(scale: NonZeroI32) -> Self {
        // Integer ratios repeat the middle source pixel's taps. Compute
        // at most 24 rows even for a transfer clipped to a tiny window.
        let rows = halftone_enlarge_axis(3, scale.get().wrapping_mul(3));
        let n = usize::try_from(scale.get()).unwrap_or_default();
        Self { scale, phases: rows.into_iter().skip(n).take(n).collect() }
    }

    fn sample(&self, pos: i32, read: impl Fn(i32) -> i32) -> i32 {
        let i = pos.checked_div(self.scale.get()).unwrap_or_default().wrapping_sub(1);
        let phase = usize::try_from(pos.checked_rem(self.scale.get()).unwrap_or_default()).unwrap_or_default();
        let mut sum = 4096i64;
        for &(offset, weight) in self.phases.get(phase).into_iter().flatten() {
            sum = sum.wrapping_add(i64::from(read(i.wrapping_add(offset))).wrapping_mul(weight));
        }
        i32::try_from(sum >> 13).unwrap_or_default()
    }
}

#[derive(Clone, Copy)]
pub(super) enum Scale {
    Twice,
    Three,
    Four,
    Five,
}

impl Scale {
    fn new(scale: i32) -> Option<Self> {
        match scale {
            2 => Some(Self::Twice),
            3 => Some(Self::Three),
            4 => Some(Self::Four),
            5 => Some(Self::Five),
            _ => None,
        }
    }

    fn sample(self, pos: i32, read: impl Fn(i32) -> i32) -> i32 {
        // The three taps sum to 32. Round only after all taps of this
        // axis: two rounded passes change the intermediate bytes.
        let (i, left, middle, right) = match self {
            Self::Twice if pos & 1 == 0 => (pos / 2, 8, 24, 0),
            Self::Twice => (pos / 2, 0, 24, 8),
            Self::Three => match pos % 3 {
                0 => (pos / 3, 12, 20, 0),
                1 => (pos / 3, 2, 28, 2),
                _ => (pos / 3, 0, 20, 12),
            },
            Self::Four => match pos & 3 {
                0 => (pos / 4, 12, 20, 0),
                1 => (pos / 4, 6, 24, 2),
                2 => (pos / 4, 2, 24, 6),
                _ => (pos / 4, 0, 20, 12),
            },
            Self::Five => match pos % 5 {
                0 => (pos / 5, 13, 19, 0),
                1 => (pos / 5, 6, 25, 1),
                2 => (pos / 5, 3, 26, 3),
                3 => (pos / 5, 1, 25, 6),
                _ => (pos / 5, 0, 19, 13),
            },
        };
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

impl Source<'_> {
    fn rgb(&self, x: i32, y: i32) -> u32 {
        self.image.get(self.x.wrapping_add(x), self.y.wrapping_add(y)) & 0xffffff
    }

    fn key(&self, x: i32, y: i32) -> u32 {
        let c = self.rgb(x, y);
        if c >> 16 == c & 255 { c & 0xfcfcfc } else { c }
    }

    pub(super) fn interpolates(&self) -> bool {
        if i64::from(self.width).wrapping_mul(i64::from(self.height)) > 16384 {
            let mut colors = BTreeSet::new();
            for y in (0..self.height).step_by(6) {
                for x in 0..self.width {
                    if colors.insert(self.key(x, y)) && colors.len() == 20 {
                        return true;
                    }
                }
            }
            return false;
        }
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
        true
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
                // At 6x or more on either axis both edges extend after sharpening.
                Filter::HorizontalFirst(horizontal, vertical) =>
                    vertical.sample(y, |v| horizontal.sample(x, |u| sharpen(u.clamp(0, right), v.clamp(0, bottom)))),
            };
            value.unsigned_abs().wrapping_shl(shift)
        };
        channel(0) | channel(8) | channel(16)
    }
}
