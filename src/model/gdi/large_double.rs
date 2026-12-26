//! GDI.STRETCH.HALFTONE — the large 2x BGRX transfer (issue #655).
use super::Surf;
use std::collections::BTreeSet;

pub(super) struct Source<'a> {
    pub(super) image: &'a Surf,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: i32,
    pub(super) height: i32,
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

    pub(super) fn pixel(&self, x: i32, y: i32) -> u32 {
        let right = self.width.wrapping_sub(1);
        let bottom = self.height.wrapping_sub(1);
        let i = x / 2;
        let j = y / 2;
        let adjacent = |pos: i32| (pos / 2).wrapping_add(if pos & 1 == 0 { -1 } else { 1 });
        let mix = |a: i32, b: i32| a.wrapping_mul(3).wrapping_add(b).wrapping_add(2) >> 2;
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
            // Vertical edge rows are extended before sharpening. Horizontally
            // the already sharpened column is repeated at each edge.
            let vertical = |u| mix(sharpen(u, j), sharpen(u, adjacent(y)));
            mix(vertical(i), vertical(adjacent(x).clamp(0, right))).unsigned_abs().wrapping_shl(shift)
        };
        channel(0) | channel(8) | channel(16)
    }
}
