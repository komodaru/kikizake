//! HALFTONE with a small black-and-white DIB (#655, x86).
use super::{Surf, halftone_axis, halftone_despeckle, halftone_enlarge_axis};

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
    Byte,
    TwelveBits,
}

type Weights = Vec<Vec<(i32, i64)>>;

#[derive(Clone, Copy)]
enum Scale {
    SameDirection,
    MixedPoint,
    MixedFilter,
}

enum Axis {
    Copy(Weights),
    Reduce(Weights),
    Enlarge { last: i32, weights: Weights },
}

impl Axis {
    fn new(src: i32, dst: i32, scale: Scale) -> Self {
        if matches!(scale, Scale::MixedPoint) && dst < src {
            // The last source center up to the end of each footprint.
            return Self::Copy((1..=dst).map(|i| {
                let end = i.wrapping_mul(2).wrapping_mul(src).wrapping_sub(dst);
                let pos = end.checked_div(dst.wrapping_mul(2)).unwrap_or_default();
                vec![(pos, super::HALFTONE_Q)]
            }).collect());
        }
        if dst < src {
            Self::Reduce(halftone_axis(src, dst))
        } else if matches!(scale, Scale::MixedFilter) {
            Self::Enlarge { last: src.wrapping_sub(1), weights: halftone_enlarge_axis(src, dst) }
        } else {
            Self::Copy(halftone_axis(src, dst))
        }
    }
}

impl Pass {
    /// Filter in Q13. The two neighbor corrections share one shift.
    /// Only the final pass to a monochrome DIB uses twelve bits.
    fn line(self, axis: &Axis, sample: impl Fn(i32) -> i64) -> Vec<i64> {
        let taps = match axis {
            Axis::Copy(taps) | Axis::Reduce(taps) => taps,
            Axis::Enlarge { last, weights } => {
                // Sharpen before resampling, even when growth is the first pass.
                let sharp = |i: i32| {
                    let prev = sample(i.saturating_sub(1).max(0));
                    let next = sample(i.saturating_add(1).min(*last));
                    (sample(i).wrapping_mul(6).wrapping_sub(prev).wrapping_sub(next) >> 2).clamp(0, 255)
                };
                return weights.iter().map(|row| {
                    let v: i64 = row.iter().map(|&(i, weight)| sharp(i).wrapping_mul(weight)).sum();
                    match self {
                        Self::Byte => v.wrapping_add(4096) >> 13,
                        Self::TwelveBits => v.wrapping_add(256) >> 9,
                    }
                }).collect();
            }
        };
        let boxes: Vec<i64> = taps.iter().map(|row| {
            row.iter().map(|&(i, weight)| sample(i).wrapping_mul(weight)).sum()
        }).collect();
        boxes.iter().enumerate().map(|(i, &v)| {
            if matches!(axis, Axis::Copy(_)) {
                let byte = v >> 13;
                return match self {
                    Self::Byte => byte,
                    Self::TwelveBits => (byte << 4) | (byte >> 4),
                };
            }
            let prev = boxes.get(i.wrapping_sub(1)).copied().unwrap_or(v);
            let next = boxes.get(i.wrapping_add(1)).copied().unwrap_or(v);
            let sharp = v.wrapping_mul(6).wrapping_sub(prev).wrapping_sub(next);
            match self {
                Self::Byte => (sharp >> 15).clamp(0, 255),
                Self::TwelveBits => (sharp >> 11).clamp(0, 4095),
            }
        }).collect()
    }
}

pub(super) fn transfer(src: &Surf, dest: &Surf, (x, y, w, h): (i32, i32, i32, i32)) -> Option<Surf> {
    // A solid 7 and a solid 14 light 180 positions each. A checker
    // with black distinguishes their gray bytes before filtering.
    const VGA_GRAY: [u8; 16] = [0, 29, 58, 87, 11, 40, 69, 178, 99, 76, 150, 226, 29, 105, 179, 255];
    let (sw, sh) = (src.w, src.h);
    let mono = |s: &Surf| !s.ddb && s.bpp == 1 && s.pal == [0, 0xffffff];
    let indexed = dest.bpp == 8 && dest.pal == super::default_palette(8);
    let rgb = !dest.ddb && (indexed || dest.bpp == 16 || (dest.bpp == 32 && !dest.f565))
        && (sw < w || sh < h);
    let vga = !src.ddb && src.bpp == 4 && src.pal == super::default_palette(4)
        && mono(dest) && sw <= w && sh <= h && (sw, sh) != (w, h);
    if !(vga || (mono(src) && (mono(dest) || rgb))) || ![sw, sh, w, h].iter().all(|v| (1..=12).contains(v))
        || !(0..16).contains(&x) || !(0..16).contains(&y)
        || x.saturating_add(w) > dest.w || y.saturating_add(h) > dest.h
    {
        return None;
    }
    let gray: &[u8] = if vga { &VGA_GRAY } else { &[0, 255] };
    let mut pixels = Vec::new();
    for j in 0..sh {
        for i in 0..sw {
            let index = usize::try_from(src.get(i, j)).ok()?;
            pixels.push([*gray.get(index)?; 3]);
        }
    }
    let mild = sw.saturating_mul(2) <= w.saturating_mul(3).saturating_add(1)
        && sh.saturating_mul(2) <= h.saturating_mul(3).saturating_add(1);
    if mild {
        halftone_despeckle(&mut pixels, usize::try_from(sw).ok()?, usize::try_from(sh).ok()?);
    }
    let mixed = (sw < w && sh > h) || (sw > w && sh < h);
    let scale = if !mixed {
        Scale::SameDirection
    } else if mild && w.wrapping_mul(h) >= sw.wrapping_mul(sh) {
        Scale::MixedPoint
    } else {
        Scale::MixedFilter
    };
    // An RGB target always reduces first in a filtered mixed stretch.
    // Change traversal only after the checker pass in source order.
    let transpose = rgb && matches!(scale, Scale::MixedFilter) && sh > h;
    let orient = |u, v| if transpose { (v, u) } else { (u, v) };
    let (su, sv) = orient(sw, sh);
    let (du, dv) = orient(w, h);
    let us = Axis::new(su, du, scale);
    let vs = Axis::new(sv, dv, scale);
    let mut rows = Vec::new();
    for v in 0..sv {
        rows.push(Pass::Byte.line(&us, |u| {
            let (i, j) = orient(u, v);
            let pos = usize::try_from(j.wrapping_mul(sw).wrapping_add(i)).unwrap_or_default();
            pixels.get(pos).map_or(0, |p| i64::from(p[0]))
        }));
    }
    let last = if rgb { Pass::Byte } else { Pass::TwelveBits };
    let mut out = Surf::new(w, h, dest.bpp, dest.f565, true, dest.pal.clone());
    for u in 0..du {
        let col = usize::try_from(u).ok()?;
        let values = last.line(&vs, |v| {
            let pos = usize::try_from(v).unwrap_or_default();
            rows.get(pos).and_then(|r| r.get(col)).copied().unwrap_or(0)
        });
        for (v, value) in (0..dv).zip(values) {
            let (i, j) = orient(u, v);
            let pixel = if rgb {
                super::halftone_destbytes(dest, [u8::try_from(value).ok()?; 3], x.wrapping_add(i), y.wrapping_add(j))
            } else {
                u32::from(value >= threshold(x.wrapping_add(i), y.wrapping_add(j)))
            };
            out.set(i, j, pixel);
        }
    }
    if vga {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_VGAMONO);
    } else if indexed {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_MONO8);
    } else if dest.bpp == 16 {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_MONO16);
    } else if rgb {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_MONORGB);
    } else {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_MONO);
        if mixed {
            super::hit(super::clause::GDI_STRETCH_HALFTONE_MONOMIX);
        }
    }
    Some(out)
}
