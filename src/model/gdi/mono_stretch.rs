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

// x86 #655. A solid and the checkers against black and white resolve
// one gray byte for each of the 98,304 RGB colors. These integer weights
// reproduce those bytes; the decomposition into channels is not unique.
fn gray16(pixel: u32, green6: bool) -> Option<u8> {
    const RED: [u32; 32] = [
        0, 0, 171, 1470, 3204, 5221, 7448, 9859,
        12423, 15123, 17945, 20885, 23927, 27071, 30304, 33624,
        37032, 40514, 44068, 47701, 51398, 55162, 58991, 62881,
        66832, 70846, 74909, 79030, 83204, 87428, 91705, 95680,
    ];
    const GREEN: [u32; 64] = [
        0, 0, 0, 0, 337, 1459, 2881, 4507,
        6289, 8209, 10244, 12388, 14624, 16949, 19351, 21832,
        24385, 27001, 29684, 32427, 35229, 38086, 41001, 43960,
        46973, 50035, 53145, 56294, 59492, 62729, 66011, 69336,
        72696, 76094, 79530, 83008, 86514, 90064, 93643, 97256,
        100903, 104581, 108296, 112036, 115811, 119614, 123452, 127314,
        131206, 135128, 139077, 143058, 147061, 151094, 155151, 159234,
        163345, 167481, 171641, 175825, 180039, 184273, 187837, 187837,
    ];
    const BLUE: [u32; 32] = [
        0, 0, 64, 562, 1221, 1989, 2843, 3760,
        4737, 5768, 6842, 7965, 9122, 10324, 11554, 12824,
        14117, 15445, 16803, 18184, 19596, 21031, 22491, 23976,
        25484, 27013, 28560, 30133, 31725, 33336, 34967, 36481,
    ];
    let at = |table: &[u32], index| table.get(usize::try_from(index).ok()?).copied();
    let r = at(&RED, (pixel >> if green6 { 11 } else { 10 }) & 31)?;
    let g = at(&GREEN, (pixel >> if green6 { 5 } else { 4 }) & if green6 { 63 } else { 62 })?;
    let b = at(&BLUE, pixel & 31)?;
    u8::try_from(r.wrapping_add(g).wrapping_add(b) / 1250).ok()
}

/// A point sample from a partially visible RGB565 enlargement.
pub(super) fn screen565(pixel: u32, x: i32, y: i32) -> Option<u32> {
    let v = i64::from(gray16(pixel, true)?);
    Some(u32::from(((v << 4) | (v >> 4)) >= threshold(x, y)))
}

// The 256 default 3:3:2 entries reproduce the solid, black-checker
// and white-checker screens with the existing brush weights (#655).
fn gray332(rgb: u32) -> Option<u8> {
    let [b, g, r, _] = rgb.to_le_bytes();
    let red = *super::MONO_T_R.get(usize::from(r))?;
    let green = *super::MONO_T_G.get(usize::from(g))?;
    let blue = *super::MONO_T_B.get(usize::from(b))?;
    u8::try_from(red.wrapping_add(green).wrapping_add(blue) / 1250).ok()
}

// RGB24 and BGRX32 resolve the same gray byte. The brush weights lie
// near a Q8 lattice. Solid and two checker probes on both sides of
// the byte boundary distinguish these one-unit changes (#655).
fn to_q8(weight: u32) -> u32 {
    weight.wrapping_mul(256).wrapping_add(625) / 1250
}

fn gray_rgb(rgb: u32) -> Option<u8> {
    let [b, g, r, _] = rgb.to_le_bytes();
    let red = to_q8(*super::MONO_T_R.get(usize::from(r))?);
    let green = to_q8(*super::MONO_T_G.get(usize::from(g))?);
    let blue = to_q8(*super::MONO_T_B.get(usize::from(b))?);
    let red = match r {
        49 | 74 | 199 | 201 | 211 | 213 | 238 => red.wrapping_add(1),
        132 => red.wrapping_sub(1),
        _ => red,
    };
    let green = match g {
        20 | 27 | 68 | 77 | 118 | 133 | 135 | 136 | 138 | 151 | 186 | 198 => green.wrapping_add(1),
        235 => green.wrapping_sub(1),
        _ => green,
    };
    let blue = match b {
        15 | 22 | 34 | 49 | 65 | 148 | 213 => blue.wrapping_add(1),
        _ => blue,
    };
    u8::try_from(red.wrapping_add(green).wrapping_add(blue) >> 8).ok()
}

pub(super) fn transfer(src: &Surf, (sx, sy, sw, sh): (i32, i32, i32, i32), target: &super::Slot, (x, y, w, h): (i32, i32, i32, i32)) -> Option<(i32, i32, Surf)> {
    let dest = &target.s;
    // A solid 7 and a solid 14 light 180 positions each. A checker
    // with black distinguishes their gray bytes before filtering.
    const VGA_GRAY: [u8; 16] = [0, 29, 58, 87, 11, 40, 69, 178, 99, 76, 150, 226, 29, 105, 179, 255];
    if sx < 0 || sy < 0 || sx.checked_add(sw)? > src.w || sy.checked_add(sh)? > src.h {
        return None;
    }
    let mono = |s: &Surf| !s.ddb && s.bpp == 1 && s.pal == [0, 0xffffff];
    let (flip_x, flip_y) = (w < 0, h < 0);
    if (flip_x || flip_y) && (!mono(src) || dest.bpp != 16) {
        return None;
    }
    let positive = |start: i32, extent: i32| {
        if extent < 0 {
            Some((start.checked_add(extent)?.checked_add(1)?, extent.checked_neg()?))
        } else {
            Some((start, extent))
        }
    };
    let (x, w) = positive(x, w)?;
    let (y, h) = positive(y, h)?;
    let indexed = dest.bpp == 8 && dest.pal == super::default_palette(8);
    let rgb = !dest.ddb && (indexed || dest.bpp == 16 || (dest.bpp == 32 && !dest.f565))
        && (sw < w || sh < h);
    let paletted = !src.ddb && matches!(src.bpp, 4 | 8) && mono(dest)
        && (sw, sh) != (w, h) && src.pal == super::default_palette(src.bpp);
    let color16 = !src.ddb && src.bpp == 16 && mono(dest) && (sw, sh) != (w, h);
    let reversed = !dest.ddb && dest.bpp == 1 && dest.pal == [0xffffff, 0];
    let truecolor = !src.ddb && matches!(src.bpp, 24 | 32) && !src.f565
        && (mono(dest) || reversed) && (sw, sh) != (w, h);
    let large_mixed = truecolor && sw.saturating_mul(sh) > 2304
        && [sw, sh, w, h].iter().all(|v| (1..=1024).contains(v))
        && ((sw > w && h > sh) || (sh > h && w > sw));
    let small = [sw, sh, w, h].iter().all(|v| (1..=12).contains(v));
    if !(large_mixed || (small && !reversed && (truecolor || color16 || paletted || (mono(src) && (mono(dest) || rgb)))))
        || (!large_mixed && (x >= 16 || y >= 16)) || x.saturating_add(w) <= 0 || y.saturating_add(h) <= 0
        || x >= dest.w || y >= dest.h
    {
        return None;
    }
    let mild = sw.saturating_mul(2) <= w.saturating_mul(3).saturating_add(1)
        && sh.saturating_mul(2) <= h.saturating_mul(3).saturating_add(1);
    let region = mono(src) && mono(dest) && w < sw && h < sh;
    if !region && (x < 0 || y < 0 || (sx, sy, sw, sh) != (0, 0, src.w, src.h)
        || x.saturating_add(w) > dest.w || y.saturating_add(h) > dest.h)
    {
        return None;
    }
    let gray: &[u8] = if src.bpp == 4 { &VGA_GRAY } else { &[0, 255] };
    let mut pixels = Vec::new();
    for j in 0..sh {
        for i in 0..sw {
            let pixel = src.get(sx.wrapping_add(i), sy.wrapping_add(j));
            let value = if truecolor {
                gray_rgb(pixel)?
            } else if color16 {
                gray16(pixel, src.f565)?
            } else if src.bpp == 8 {
                gray332(*src.pal.get(usize::try_from(pixel).ok()?)?)?
            } else {
                *gray.get(usize::try_from(pixel).ok()?)?
            };
            pixels.push([value; 3]);
        }
    }
    let sampling = large_mixed.then(|| super::large_mixed_sampling(
        super::large_double::Source { image: src, x: sx, y: sy, width: sw, height: sh }, w, h,
    ));
    let correct = match sampling {
        Some(super::MixedSampling::Filter) => false,
        Some(_) => sw.saturating_mul(sh) > 16384,
        None => mild,
    };
    if correct {
        // The first and last visible boxes each need their outer neighbor
        // for sharpening. Reflect the checker pass at that footprint's edges.
        let extent = |s: i32, d: i32, origin: i32, limit: i32| {
            let first = origin.saturating_neg().saturating_sub(1).max(0);
            let last = limit.saturating_sub(origin).saturating_add(1).min(d);
            let start = first.wrapping_mul(s).checked_div(d)?;
            let end = last.wrapping_mul(s).wrapping_add(d).wrapping_sub(1).checked_div(d)?;
            Some((usize::try_from(start).ok()?, usize::try_from(end.checked_sub(start)?).ok()?))
        };
        let stride = usize::try_from(sw).ok()?;
        let (left, cw) = extent(sw, w, x, dest.w)?;
        let (top, ch) = extent(sh, h, y, dest.h)?;
        if cw == stride && ch == usize::try_from(sh).ok()? {
            halftone_despeckle(&mut pixels, cw, ch);
        } else {
            let mut window: Vec<_> = pixels.chunks_exact(stride).skip(top).take(ch)
                .flat_map(|row| row.iter().skip(left).take(cw)).copied().collect();
            halftone_despeckle(&mut window, cw, ch);
            let mut filtered = window.into_iter();
            for pixel in pixels.chunks_exact_mut(stride).skip(top).take(ch)
                .flat_map(|row| row.iter_mut().skip(left).take(cw)) {
                *pixel = filtered.next()?;
            }
        }
    }
    let mixed = (sw < w && sh > h) || (sw > w && sh < h);
    let scale = if let Some(method) = sampling {
        if method == super::MixedSampling::Point { Scale::MixedPoint } else { Scale::MixedFilter }
    } else if !mixed {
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
    let (tx, ty) = if large_mixed { (x.wrapping_sub(target.org.0), y.wrapping_sub(target.org.1)) } else { (x, y) };
    let last = if rgb { Pass::Byte } else { Pass::TwelveBits };
    let mut out = Surf::new(w, h, dest.bpp, dest.f565, true, dest.pal.clone());
    for u in 0..du {
        let col = usize::try_from(u).ok()?;
        let values = last.line(&vs, |v| {
            let pos = usize::try_from(v).unwrap_or_default();
            rows.get(pos).and_then(|r| r.get(col)).copied().unwrap_or(0)
        });
        for (v, value) in (0..dv).zip(values) {
            // Reverse the filtered samples before applying the screen
            // in destination coordinates, including after transposition.
            let (i, j) = orient(u, v);
            let i = if flip_x { w.wrapping_sub(1).wrapping_sub(i) } else { i };
            let j = if flip_y { h.wrapping_sub(1).wrapping_sub(j) } else { j };
            let pixel = if rgb {
                super::halftone_destbytes(dest, [u8::try_from(value).ok()?; 3], x.wrapping_add(i), y.wrapping_add(j))
            } else {
                u32::from((value >= threshold(tx.wrapping_add(i), ty.wrapping_add(j))) ^ reversed)
            };
            out.set(i, j, pixel);
        }
    }
    if flip_x || flip_y {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_MONO16FLIP);
    } else if truecolor {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_RGBMONO);
    } else if color16 {
        super::hit(super::clause::GDI_STRETCH_HALFTONE_RGB16MONO);
    } else if paletted {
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
    Some((x, y, out))
}

#[cfg(test)]
mod tests {
    use super::{gray16, threshold};

    /// DIB-order bytes for every position of the 16x16 screen in the x86
    /// solid, black-checker and white-checker probes.
    #[test]
    fn mono_input_colors() {
        let tiles: Vec<_> = (0..=255i64).map(|v| {
            let mut bytes = [0u8; 32];
            for y in 0..16 {
                for x in 0..16 {
                    if (v << 4) + (v >> 4) >= threshold(x, y) {
                        bytes[usize::try_from(2 * y + x / 8).unwrap()] |= 0x80 >> (x % 8);
                    }
                }
            }
            bytes
        }).collect();
        // Top-down and bottom-up GetDIBColorTable readbacks agree.
        let palette = super::super::default_palette(8);
        assert_eq!(palette.len(), 256);
        let mut table = 0u32;
        let mut screen = 0u32;
        for rgb in palette {
            table = table.wrapping_mul(31).wrapping_add(rgb);
            let level = usize::from(super::gray332(rgb).unwrap());
            for mean in [level, level.div_ceil(2), (level + 256) / 2] {
                for b in tiles[mean] {
                    screen = screen.wrapping_mul(31).wrapping_add(u32::from(b));
                }
            }
        }
        assert_eq!(table, 0x268bca80);
        assert_eq!(screen, 0x2123a5f6);
        // For each fixed byte, find a color immediately before and
        // one exactly on an uncorrected Q8 boundary. Both formats
        // gave the same 1,536 triples of observed 16x16 tiles.
        let mut edge = 0u32;
        for channel in 0..3 {
            for fixed in 0..=255u32 {
                for residue in [255, 0] {
                    let rgb = (0..=65535u32).map(|i| {
                        let pair = i.wrapping_mul(0x9e37) & 65535;
                        match channel {
                            0 => (pair << 8) | fixed,
                            1 => ((pair & 0xff00) << 8) | (fixed << 8) | (pair & 255),
                            _ => (fixed << 16) | pair,
                        }
                    }).find(|rgb| {
                        let [b, g, r, _] = rgb.to_le_bytes();
                        let red = super::to_q8(super::super::MONO_T_R[usize::from(r)]);
                        let green = super::to_q8(super::super::MONO_T_G[usize::from(g)]);
                        let blue = super::to_q8(super::super::MONO_T_B[usize::from(b)]);
                        (red + green + blue) & 255 == residue
                    }).unwrap();
                    let level = usize::from(super::gray_rgb(rgb).unwrap());
                    for mean in [level, level.div_ceil(2), (level + 256) / 2] {
                        for b in tiles[mean] {
                            edge = edge.wrapping_mul(31).wrapping_add(u32::from(b));
                        }
                    }
                }
            }
        }
        assert_eq!(edge, 0xba2fe6b3);
        let mut solid = 0u32;
        let mut checker = 0u32;
        for green6 in [false, true] {
            for pixel in 0..=65535 {
                let level = usize::from(gray16(pixel, green6).unwrap());
                for b in tiles[level] {
                    solid = solid.wrapping_mul(31).wrapping_add(u32::from(b));
                }
                if green6 || pixel < 32768 {
                    for mean in [level.div_ceil(2), (level + 256) / 2] {
                        for b in tiles[mean] {
                            checker = checker.wrapping_mul(31).wrapping_add(u32::from(b));
                        }
                    }
                }
            }
        }
        assert_eq!(solid, 0x819e99b4);
        assert_eq!(checker, 0xa6293a19);
    }
}
