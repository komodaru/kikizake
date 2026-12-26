//! HALFTONE between small black-and-white DIBs (#655, x86).
use super::{Surf, halftone_axis, halftone_despeckle};

/// Each input bit of the coordinates contributes a base-four digit,
/// starting with the low bits. The two lowest ranks share a threshold.
fn threshold(x: i32, y: i32) -> i64 {
    let mut bayer = 0i64;
    for shift in 0..4 {
        let (u, v) = ((x >> shift) & 1, (y >> shift) & 1);
        let digit = ((u ^ v) << 1) | v;
        bayer = (bayer << 2) | i64::from(digit);
    }
    let r = 254i64.saturating_sub(bayer).max(0);
    1i64.wrapping_add(r << 4).wrapping_add(r.wrapping_add(8) / 17)
}

#[derive(Clone, Copy)]
enum Pass {
    Horizontal,
    Vertical,
}

impl Pass {
    /// Filter in Q13. The two neighbor corrections share one shift.
    /// Horizontal results are bytes, vertical results are twelve bits.
    fn line(self, taps: &[Vec<(i32, i64)>], shrink: bool, sample: impl Fn(i32) -> i64) -> Vec<i64> {
        let boxes: Vec<i64> = taps.iter().map(|row| {
            row.iter().map(|&(i, weight)| sample(i).wrapping_mul(weight)).sum()
        }).collect();
        boxes.iter().enumerate().map(|(i, &v)| {
            if !shrink {
                let byte = v >> 13;
                return match self {
                    Self::Horizontal => byte,
                    Self::Vertical => (byte << 4) | (byte >> 4),
                };
            }
            let prev = boxes.get(i.wrapping_sub(1)).copied().unwrap_or(v);
            let next = boxes.get(i.wrapping_add(1)).copied().unwrap_or(v);
            let sharp = v.wrapping_mul(6).wrapping_sub(prev).wrapping_sub(next);
            match self {
                Self::Horizontal => (sharp >> 15).clamp(0, 255),
                Self::Vertical => (sharp >> 11).clamp(0, 4095),
            }
        }).collect()
    }
}

pub(super) fn transfer(src: &Surf, dest: &Surf, (x, y, w, h): (i32, i32, i32, i32)) -> Option<Surf> {
    let (sw, sh) = (src.w, src.h);
    let mono = |s: &Surf| !s.ddb && s.bpp == 1 && s.pal == [0, 0xffffff];
    if !mono(src) || !mono(dest) || ![sw, sh, w, h].iter().all(|v| (1..=12).contains(v))
        || (sw < w && sh > h) || (sw > w && sh < h)
        || !(0..16).contains(&x) || !(0..16).contains(&y)
        || x.saturating_add(w) > dest.w || y.saturating_add(h) > dest.h
    {
        return None;
    }
    let mut pixels: Vec<_> = (0..sh).flat_map(|j| {
        (0..sw).map(move |i| [if src.get(i, j) == 0 { 0u8 } else { 255 }; 3])
    }).collect();
    if sw.saturating_mul(2) <= w.saturating_mul(3).saturating_add(1)
        && sh.saturating_mul(2) <= h.saturating_mul(3).saturating_add(1)
    {
        halftone_despeckle(&mut pixels, usize::try_from(sw).ok()?, usize::try_from(sh).ok()?);
    }
    let xs = halftone_axis(sw, w);
    let ys = halftone_axis(sh, h);
    let mut rows = Vec::new();
    for row in pixels.chunks_exact(usize::try_from(sw).ok()?) {
        rows.push(Pass::Horizontal.line(&xs, sw > w, |i| {
            let pos = usize::try_from(i).unwrap_or_default();
            row.get(pos).map_or(0, |p| i64::from(p[0]))
        }));
    }
    let mut out = Surf::new(w, h, 1, false, true, dest.pal.clone());
    for i in 0..w {
        let col = usize::try_from(i).ok()?;
        let values = Pass::Vertical.line(&ys, sh > h, |j| {
            let pos = usize::try_from(j).unwrap_or_default();
            rows.get(pos).and_then(|r| r.get(col)).copied().unwrap_or(0)
        });
        for (j, value) in (0..h).zip(values) {
            out.set(i, j, u32::from(value >= threshold(x.wrapping_add(i), y.wrapping_add(j))));
        }
    }
    Some(out)
}
