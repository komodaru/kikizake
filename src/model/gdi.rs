//! GDI into DIB sections: an executable specification of PatBlt / BitBlt with the 256 ternary
//! raster operations, brushes, brush origin, clipping and pixel format conversion.
//!
//! Sources (Microsoft Learn): "Ternary Raster Operations" (the operation index is bits 16..23 of
//! the code; result bit = index bit number (P<<2 | S<<1 | D)), "BitBlt function" (format
//! conversion, monochrome rules), "PatBlt function", "Brush Origin", "IntersectClipRect".
//! Where the documentation says nothing, the rule chosen is marked `MEASURED` once Windows'
//! answers confirmed it, or the case is left `unmodeled` (only checked against Windows).

mod large_double;
mod mono24;
mod mono_stretch;
mod partial_enlarge;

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

/// HALFTONE's quantum per axis: the weights of one output pixel are integer shares of 8192
pub const HALFTONE_Q: i64 = 8192;

/// HALFTONE's source taps along one axis (MEASURED, issue #655): per output pixel the
/// contributing source offsets with weights in units of 1/HALFTONE_Q. Reducing, the weights
/// are a Bresenham split of exactly HALFTONE_Q over the output pixel's window by cumulative
/// coverage, so they sum to the quantum and uniform input reproduces exactly. Expanding or
/// unscaled, the single center sample ((2o + 1) sn - 1) / (2dn) at the quantum.
pub fn halftone_axis(sn: i32, dn: i32) -> Vec<Vec<(i32, i64)>> {
    const Q: i64 = HALFTONE_Q;
    if sn <= dn {
        return (0..dn).map(|o| vec![(o.wrapping_mul(2).wrapping_add(1).wrapping_mul(sn).wrapping_sub(1).checked_div(dn.wrapping_mul(2)).unwrap_or_default(), Q)]).collect();
    }
    (0..dn).map(|o| {
        let ce = |i: i32| -> i64 {
            let e = o.wrapping_add(1).wrapping_mul(sn).min(i.wrapping_add(1).wrapping_mul(dn)).wrapping_sub(o.wrapping_mul(sn));
            i64::from(e.clamp(0, sn))
        };
        let mut ws = Vec::new();
        let last = o.wrapping_add(1).wrapping_mul(sn).wrapping_add(dn).wrapping_sub(1).checked_div(dn).unwrap_or_default();
        let first = o.wrapping_mul(sn).checked_div(dn).unwrap_or_default();
        for i in first..last {
            let here = ce(i).wrapping_mul(Q).checked_div(i64::from(sn)).unwrap_or_default();
            let prev = if i == 0 { 0 } else { ce(i.wrapping_sub(1)).wrapping_mul(Q).checked_div(i64::from(sn)).unwrap_or_default() };
            let w = here.wrapping_sub(prev);
            if w != 0 {
                ws.push((i, w));
            }
        }
        ws
    }).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MixedSampling {
    Point,
    FilterAfterDespeckle,
    Filter,
}

fn large_mixed_sampling(source: large_double::Source<'_>, w: i32, h: i32) -> MixedSampling {
    let (sw, sh) = (source.width, source.height);
    let source_area = i64::from(sw).wrapping_mul(i64::from(sh));
    // #655: the first mild length rounds 0.668 * n down on ties.
    let (n, m) = if w < sw { (sw, w) } else { (sh, h) };
    if i64::from(m).wrapping_mul(1000).wrapping_add(500) < i64::from(n).wrapping_mul(668) {
        MixedSampling::Filter
    } else {
        let reducing = i64::from(w).wrapping_mul(i64::from(h)) < source_area;
        if source_area > 16384 || matches!(source.image.bpp, 1 | 4) {
            match source.sampled_colors() {
                0..=19 if !reducing => MixedSampling::Point,
                0..=20 => MixedSampling::FilterAfterDespeckle,
                _ => MixedSampling::Filter,
            }
        } else if reducing || source.productive_rows(20) {
            MixedSampling::Filter
        } else {
            MixedSampling::Point
        }
    }
}

fn mixed_sampling(sw: i32, sh: i32, w: i32, h: i32) -> MixedSampling {
    // MEASURED (mixed-axis impulse sweep 14/14): exact-halving equality does not filter —
    // a 2-row source reduced to one row point-samples instead, strict inequality only
    let halved = (w > sw && h.wrapping_mul(2) < sh) || (h > sh && w.wrapping_mul(2) < sw);
    let cap = (h < sh && h.wrapping_mul(3).wrapping_add(2) <= sh.wrapping_mul(2)) || (w < sw && w.wrapping_mul(3).wrapping_add(2) <= sw.wrapping_mul(2));
    if halved || cap {
        MixedSampling::Filter
    } else if w.wrapping_mul(h) < sw.wrapping_mul(sh) {
        MixedSampling::FilterAfterDespeckle
    } else {
        MixedSampling::Point
    }
}

/// the enlargement kernel of the mixed-axis engine (MEASURED, issue #655; the shape the
/// native impulse responses solve to): at u source pixels from the centre, x = 1 - u taken
/// to the power 1/sqrt 2 before half a pixel, x at exactly half, x to the power sqrt 2 from
/// there to one pixel, zero beyond
/// floor of the non-negative float `v`, by integer comparison only (the lint counts
/// float-to-int `as`): the unique m with m <= v < m + 1, or 0 past the bound
fn floor_f64(v: f64, bound: i32) -> i32 {
    let (mut lo, mut hi) = (0i32, bound.max(1));
    while lo.wrapping_add(1) < hi {
        let mid = lo.wrapping_add(hi).checked_div(2).unwrap_or_default();
        if f64::from(mid) <= v { lo = mid } else { hi = mid }
    }
    if f64::from(lo) <= v { lo } else { 0 }
}

/// ceil of the float `v` clamped into 0..=bound, by integer comparison only
fn ceil_f64(v: f64, bound: i32) -> i32 {
    let (mut lo, mut hi) = (0i32, bound.max(1));
    while lo < hi {
        let mid = lo.wrapping_add(hi).checked_div(2).unwrap_or_default();
        if f64::from(mid) < v { lo = mid.wrapping_add(1) } else { hi = mid }
    }
    lo
}

fn enlarge_kernel(u: f64) -> f64 {
    if u >= 1.0 {
        return 0.0;
    }
    let x = 1.0 - u;
    if (u - 0.5).abs() < 1e-9 {
        return x;
    }
    x.powf(if u < 0.5 { std::f64::consts::FRAC_1_SQRT_2 } else { std::f64::consts::SQRT_2 })
}

/// HALFTONE's enlargement taps along one axis of a mixed-axis stretch (MEASURED, issue #655):
/// the samples are first resampled to destination resolution by covered area, then smoothed
/// with a symmetric destination-space FIR of `enlarge_kernel` at k/ratio, normalized; the
/// row is quantized to integer shares of 8192 by rounding the cumulative weights up (the last
/// is 8192), so each row sums to exactly the quantum. An exact 2x is plain linear interpolation
/// instead. Weights in units of 1/HALFTONE_Q.
pub fn halftone_enlarge_axis(sn: i32, dn: i32) -> Vec<Vec<(i32, i64)>> {
    if dn == sn {
        return (0..dn).map(|i| vec![(i, HALFTONE_Q)]).collect();
    }
    // exact halves in integer rational arithmetic: pos = num / den over the centre sampling,
    // the linear weights rounding half up like the reference's floats (exact at these sizes)
    if dn == sn.wrapping_mul(2) {
        return (0..dn).map(|i| {
            let den = i64::from(dn).wrapping_mul(2);
            let num = i64::from(i.wrapping_mul(2).wrapping_add(1)).wrapping_mul(i64::from(sn)).wrapping_sub(i64::from(dn));
            let clamped = num.clamp(0, i64::from(sn.wrapping_sub(1)).wrapping_mul(den));
            let i0 = clamped.div_euclid(den);
            let rem = clamped.rem_euclid(den);
            // round(Q * (1 - rem / den)) = floor((2 Q (den - rem) + den) / 2 den)
            let w0 = HALFTONE_Q.wrapping_mul(2).wrapping_mul(den.wrapping_sub(rem)).wrapping_add(den).checked_div(den.wrapping_mul(2)).unwrap_or_default();
            let lo = i32::try_from(i0).unwrap_or_default();
            vec![(lo, w0), ((lo.wrapping_add(1)).min(sn.wrapping_sub(1)), HALFTONE_Q.wrapping_sub(w0))]
        }).collect();
    }
    let (snf, dnf) = (f64::from(sn), f64::from(dn));
    let ratio = dnf / snf;
    let reach = dn.wrapping_add(sn).wrapping_sub(1).checked_div(sn).unwrap_or_default().wrapping_sub(1).max(0);
    let mut fir = Vec::new();
    let mut total = 0.0;
    for k in 0..=reach {
        let w = enlarge_kernel(f64::from(k) / ratio);
        fir.push(w);
        total += if k == 0 { w } else { 2.0 * w };
    }
    // the source pixels (and their share) under every destination pixel, by covered area
    let cover: Vec<Vec<(i32, f64)>> = (0..dn).map(|x| {
        let lo = f64::from(x) / ratio;
        let hi = f64::from(x.wrapping_add(1)) / ratio;
        let mut run = Vec::new();
        let mut jj = floor_f64(lo, sn);
        while f64::from(jj) < snf.min(hi) {
            let ov = hi.min(f64::from(jj.wrapping_add(1))) - lo.max(f64::from(jj));
            if ov > 0.0 {
                run.push((jj, ov * ratio));
            }
            jj = jj.wrapping_add(1);
        }
        run
    }).collect();
    (0..dn).map(|x| {
        let mut weights: std::collections::BTreeMap<i32, f64> = std::collections::BTreeMap::new();
        for k in reach.wrapping_neg()..=reach {
            let w = fir.get(usize::try_from(k.abs()).unwrap_or_default()).copied().unwrap_or(0.0) / total;
            if w == 0.0 {
                continue;
            }
            let xx = x.wrapping_add(k).clamp(0, dn.wrapping_sub(1));
            if let Some(run) = cover.get(usize::try_from(xx).unwrap_or_default()) {
                for &(j, v) in run {
                    *weights.entry(j).or_insert(0.0) += w * v;
                }
            }
        }
        let mut cum = 0.0;
        let mut prev = 0i64;
        let n = weights.len();
        weights.into_iter().enumerate().map(|(idx, (j, v))| {
            cum += v * 8192.0;
            // ceil(cum - epsilon): the count of share integers strictly below it
            let c = if idx.wrapping_add(1) == n { HALFTONE_Q } else {
                i64::from(ceil_f64(cum - 1e-7, i32::try_from(HALFTONE_Q).unwrap_or_default()))
            };
            let share = c.wrapping_sub(prev);
            prev = c;
            (j, share)
        }).collect()
    }).collect()
}

/// HALFTONE's despeckle before enlarging (or squeezing) a source with exact two-by-two
/// checkers (the reverse engineering of ChristopherVR/emf-converter's halftoneDespeckle,
/// validated there against native captures of every 4x4 black/white pattern, reproduced
/// here in integer arithmetic, issue #655): a block whose diagonal pixels are equal while the
/// diagonals differ is flattened to the rounded mean of its colours when it has a checker
/// block on both sides along a row or a column; any other checker block pulls the pixels of
/// its brighter diagonal pair toward their surroundings, (12p + t1 + t2 + t3 + t4 + 8) >> 4
/// per channel — the image mirrored across its edges, the reads of other pixels from the
/// unmodified image while the pixel itself carries earlier updates. `px` is sw x sh channel
/// triples in memory order, changed in place.
pub fn halftone_despeckle(px: &mut [[u8; 3]], sw: usize, sh: usize) {
    despeckle_channels(px, sw, sh, [4, 8, 1]);
}

fn despeckle_channels(px: &mut [[u8; 3]], sw: usize, sh: usize, weights: [i32; 3]) {
    if sw < 2 || sh < 2 {
        return;
    }
    let src = px.to_vec();
    let index = |x: i64, y: i64| -> usize {
        let mirror = |v: i64, n: usize| -> usize {
            let ni = i64::try_from(n).unwrap_or_default();
            let m = if v < 0 { v.wrapping_neg() } else if v >= ni { ni.wrapping_sub(1).wrapping_mul(2).wrapping_sub(v) } else { v };
            usize::try_from(m.clamp(0, ni.wrapping_sub(1))).unwrap_or_default()
        };
        mirror(y, sh).wrapping_mul(sw).wrapping_add(mirror(x, sw))
    };
    let same = |a: usize, b: usize| src.get(a) == src.get(b);
    let stride = sw.wrapping_add(1);
    let mut flags = vec![false; stride.wrapping_mul(sh.wrapping_add(1))];
    let at = |xx: i64, yy: i64, c: usize| i32::from(src.get(index(xx, yy)).and_then(|t| t.get(c)).copied().unwrap_or(0));
    for y in -1i64..i64::try_from(sh).unwrap_or_default() {
        for x in -1i64..i64::try_from(sw).unwrap_or_default() {
            let (a, b, c, d) = (index(x, y), index(x.wrapping_add(1), y), index(x, y.wrapping_add(1)), index(x.wrapping_add(1), y.wrapping_add(1)));
            let on = same(a, d) && same(b, c) && !same(a, b);
            let slot = usize::try_from(y.wrapping_add(1)).unwrap_or_default().wrapping_mul(stride).wrapping_add(usize::try_from(x.wrapping_add(1)).unwrap_or_default());
            if let Some(f) = flags.get_mut(slot) {
                *f = on;
            }
        }
    }
    let checker = |x: i64, y: i64| -> bool {
        x >= -1 && y >= -1 && flags.get(usize::try_from(y.wrapping_add(1)).unwrap_or_default().wrapping_mul(stride).wrapping_add(usize::try_from(x.wrapping_add(1)).unwrap_or_default())).copied().unwrap_or(false)
    };
    for y in 0i64..i64::try_from(sh).unwrap_or_default().wrapping_sub(1) {
        for x in 0i64..i64::try_from(sw).unwrap_or_default().wrapping_sub(1) {
            if !checker(x, y) {
                continue;
            }
            let (ia, ib) = (index(x, y), index(x.wrapping_add(1), y));
            let members: [(i64, i64, i64, i64, bool); 4] = [
                (x, y, 1, 1, true),
                (x.wrapping_add(1), y.wrapping_add(1), -1, -1, true),
                (x.wrapping_add(1), y, -1, 1, false),
                (x, y.wrapping_add(1), 1, -1, false),
            ];
            if (checker(x.wrapping_sub(1), y) && checker(x.wrapping_add(1), y)) || (checker(x, y.wrapping_sub(1)) && checker(x, y.wrapping_add(1))) {
                for &(mx, my, ..) in &members {
                    let pos = usize::try_from(my).unwrap_or_default().wrapping_mul(sw).wrapping_add(usize::try_from(mx).unwrap_or_default());
                    if let Some(p) = px.get_mut(pos) {
                        for (c, pc) in p.iter_mut().enumerate() {
                            let a = u16::from(src.get(ia).and_then(|t| t.get(c)).copied().unwrap_or(0));
                            let b = u16::from(src.get(ib).and_then(|t| t.get(c)).copied().unwrap_or(0));
                            *pc = u8::try_from((a.wrapping_add(b).wrapping_add(1)) >> 1).unwrap_or_default();
                        }
                    }
                }
                continue;
            }
            let mut br = 0i32;
            for (c, wmul) in weights.into_iter().enumerate() {
                let a = i32::from(src.get(ia).and_then(|t| t.get(c)).copied().unwrap_or(0));
                let b = i32::from(src.get(ib).and_then(|t| t.get(c)).copied().unwrap_or(0));
                br = br.wrapping_add(wmul.wrapping_mul(a.wrapping_sub(b)));
            }
            for &(mx, my, sxv, syv, is_a) in &members {
                if if is_a { br < 0 } else { br >= 0 } {
                    continue;
                }
                let pos = usize::try_from(my).unwrap_or_default().wrapping_mul(sw).wrapping_add(usize::try_from(mx).unwrap_or_default());
                if let Some(p) = px.get_mut(pos) {
                    for (c, pc) in p.iter_mut().enumerate() {
                        let cur = i32::from(*pc);
                        let sum = cur.wrapping_mul(12)
                            .wrapping_add(at(mx.wrapping_add(sxv), my, c))
                            .wrapping_add(at(mx, my.wrapping_add(syv), c))
                            .wrapping_add(at(mx.wrapping_add(sxv.wrapping_mul(2)), my, c))
                            .wrapping_add(at(mx, my.wrapping_add(syv.wrapping_mul(2)), c))
                            .wrapping_add(8);
                        *pc = u8::try_from((sum >> 4).clamp(0, 255)).unwrap_or_default();
                    }
                }
            }
        }
    }
}

/// MEASURED (ht16j probe, 32 bpp source swept over every byte at all 32 positions of
/// its period, every one of the 8192 answers per channel exact): HALFTONE's output
/// quantization of a byte channel to 5 bits at bitmap position (x, y) is
/// `(W * 31 + B[y % 4][x % 8]) / 255` truncated, capped at 31. Each channel has its
/// own bias matrix over a drifting rotated lattice, here measured on the 16x16 window.
pub const HALFTONE5_RED: [[i64; 32]; 16] = [[249,57,201,9,246,54,198,7,250,58,202,11,245,53,197,5,249,57,201,9,246,54,198,7,250,58,202,11,245,53,197,5], [121,185,73,137,118,182,70,134,122,186,74,138,117,181,69,133,121,185,73,137,118,182,70,134,122,186,74,138,117,181,69,133], [217,26,233,41,214,22,230,38,218,26,234,43,213,21,229,38,217,26,233,41,214,22,230,38,218,26,234,43,213,21,229,38], [89,153,105,169,86,150,102,166,90,154,106,170,85,149,101,165,89,153,105,169,86,150,102,166,90,154,106,170,85,149,101,165], [243,52,195,4,252,60,204,12,240,49,192,1,254,63,207,15,243,52,195,4,252,60,204,12,240,49,192,1,254,63,207,15], [115,179,67,131,124,188,77,140,112,176,64,128,128,191,80,143,115,179,67,131,124,188,77,140,112,176,64,128,128,191,80,143], [211,19,227,35,220,29,236,45,208,16,224,32,223,32,239,47,211,19,227,35,220,29,236,45,208,16,224,32,223,32,239,47], [83,147,100,163,92,156,108,172,80,145,97,160,95,159,111,175,83,147,100,163,92,156,108,172,80,145,97,160,95,159,111,175], [251,60,203,12,244,52,196,4,248,56,200,9,247,55,199,7,251,60,203,12,244,52,196,4,248,56,200,9,247,55,199,7], [123,187,75,139,116,180,69,132,120,184,72,136,119,183,71,135,123,187,75,139,116,180,69,132,120,184,72,136,119,183,71,135], [219,28,235,43,212,21,228,36,216,24,232,40,215,23,231,39,219,28,235,43,212,21,228,36,216,24,232,40,215,23,231,39], [91,155,107,171,84,148,100,164,88,152,104,168,87,151,103,167,91,155,107,171,84,148,100,164,88,152,104,168,87,151,103,167], [241,49,193,1,254,63,206,15,242,50,194,2,253,61,205,14,241,49,193,1,254,63,206,15,242,50,194,2,253,61,205,14], [114,177,66,129,126,190,78,142,114,178,66,131,125,189,77,141,114,177,66,129,126,190,78,142,114,178,66,131,125,189,77,141], [209,18,225,33,222,30,238,46,210,18,226,35,221,29,237,46,209,18,225,33,222,30,238,46,210,18,226,35,221,29,237,46], [81,145,97,162,94,158,111,174,83,146,98,162,94,157,109,173,81,145,97,162,94,158,111,174,83,146,98,162,94,157,109,173]];
pub const HALFTONE5_GREEN: [[i64; 32]; 16] = [[1,128,32,160,9,136,40,168,2,131,35,162,11,138,43,170,1,128,32,160,9,136,40,168,2,131,35,162,11,138,43,170], [192,64,224,97,200,72,232,104,194,66,226,98,202,74,234,106,192,64,224,97,200,72,232,104,194,66,226,98,202,74,234,106], [49,176,16,145,56,184,24,152,50,178,18,146,58,186,26,154,49,176,16,145,56,184,24,152,50,178,18,146,58,186,26,154], [240,112,208,80,248,120,216,88,242,114,210,83,250,122,218,90,240,112,208,80,248,120,216,88,242,114,210,83,250,122,218,90], [12,140,45,172,4,132,36,164,15,142,46,174,7,134,38,166,12,140,45,172,4,132,36,164,15,142,46,174,7,134,38,166], [204,77,236,108,196,69,228,100,206,78,238,111,198,70,230,102,204,77,236,108,196,69,228,100,206,78,238,111,198,70,230,102], [60,188,29,156,52,180,21,148,63,190,30,158,54,182,22,150,60,188,29,156,52,180,21,148,63,190,30,158,54,182,22,150], [252,124,220,92,244,116,212,84,254,126,222,94,246,118,214,86,252,124,220,92,244,116,212,84,254,126,222,94,246,118,214,86], [4,131,35,163,12,139,43,171,1,129,33,162,9,137,41,169,4,131,35,163,12,139,43,171,1,129,33,162,9,137,41,169], [195,67,227,100,203,75,235,107,193,66,225,97,201,73,233,105,195,67,227,100,203,75,235,107,193,66,225,97,201,73,233,105], [52,179,19,147,60,187,28,155,49,177,18,145,57,185,26,153,52,179,19,147,60,187,28,155,49,177,18,145,57,185,26,153], [243,115,211,83,251,123,219,91,241,114,209,81,249,121,217,89,243,115,211,83,251,123,219,91,241,114,209,81,249,121,217,89], [15,143,47,175,7,135,39,167,14,141,46,173,5,133,38,165,15,143,47,175,7,135,39,167,14,141,46,173,5,133,38,165], [207,80,239,111,199,71,231,103,205,77,237,109,197,69,229,101,207,80,239,111,199,71,231,103,205,77,237,109,197,69,229,101], [63,191,32,159,55,183,23,151,61,189,29,157,53,181,21,149,63,191,32,159,55,183,23,151,61,189,29,157,53,181,21,149], [254,128,223,95,247,119,215,87,253,125,221,94,245,117,213,85,254,128,223,95,247,119,215,87,253,125,221,94,245,117,213,85]];
pub const HALFTONE5_BLUE: [[i64; 32]; 16] = [[121,133,69,181,117,138,74,186,122,134,70,182,118,137,73,185,121,133,69,181,117,138,74,186,122,134,70,182,118,137,73,185], [249,5,197,53,245,11,202,58,250,7,198,54,246,9,201,57,249,5,197,53,245,11,202,58,250,7,198,54,246,9,201,57], [81,173,109,157,94,162,98,146,83,174,111,158,94,162,97,145,81,173,109,157,94,162,98,146,83,174,111,158,94,162,97,145], [209,46,237,29,221,35,226,18,210,46,238,30,222,33,225,18,209,46,237,29,221,35,226,18,210,46,238,30,222,33,225,18], [114,141,77,189,125,131,66,178,114,142,78,190,126,129,66,177,114,141,77,189,125,131,66,178,114,142,78,190,126,129,66,177], [241,14,205,61,253,2,194,50,242,15,206,63,254,1,193,49,241,14,205,61,253,2,194,50,242,15,206,63,254,1,193,49], [91,167,103,151,87,168,104,152,88,164,100,148,84,171,107,155,91,167,103,151,87,168,104,152,88,164,100,148,84,171,107,155], [219,39,231,23,215,40,232,24,216,36,228,21,212,43,235,28,219,39,231,23,215,40,232,24,216,36,228,21,212,43,235,28], [123,135,71,183,119,136,72,184,120,132,69,180,116,139,75,187,123,135,71,183,119,136,72,184,120,132,69,180,116,139,75,187], [251,7,199,55,247,9,200,56,248,4,196,52,244,12,203,60,251,7,199,55,247,9,200,56,248,4,196,52,244,12,203,60], [83,175,111,159,95,160,97,145,80,172,108,156,92,163,100,147,83,175,111,159,95,160,97,145,80,172,108,156,92,163,100,147], [211,47,239,32,223,32,224,16,208,45,236,29,220,35,227,19,211,47,239,32,223,32,224,16,208,45,236,29,220,35,227,19], [115,143,80,191,128,128,64,176,112,140,77,188,124,131,67,179,115,143,80,191,128,128,64,176,112,140,77,188,124,131,67,179], [243,15,207,63,254,1,192,49,240,12,204,60,252,4,195,52,243,15,207,63,254,1,192,49,240,12,204,60,252,4,195,52], [89,165,101,149,85,170,106,154,90,166,102,150,86,169,105,153,89,165,101,149,85,170,106,154,90,166,102,150,86,169,105,153], [217,38,229,21,213,43,234,26,218,38,230,22,214,41,233,26,217,38,229,21,213,43,234,26,218,38,230,22,214,41,233,26]];

/// a byte channel quantized to 5 bits at bitmap position (x, y) by HALFTONE's matrix
fn halftone5(w: i64, m: &[[i64; 32]; 16], x: i32, y: i32) -> i64 {
    let b = m.get(lattice(y, 16)).and_then(|row| row.get(lattice(x, 32))).copied().unwrap_or(0);
    (w.wrapping_mul(31).wrapping_add(b) / 255).min(31)
}

/// where `v` falls in a period of `n` (n > 0): the row or column of a positional matrix
fn lattice(v: i32, n: i32) -> usize {
    usize::try_from(v.rem_euclid(n)).unwrap_or_default()
}

/// MEASURED (htidx4big probe, outidx4big.txt): per-position byte at which each channel of a
/// HALFTONE output to 4 bpp lights its bright bit — the same rotated-screen family as the
/// 16 bpp matrices. The output dithers each channel to 0 or 255 and writes the nearest
/// palette entry of that bright-cube color (exact on all gray and single-channel sweeps)
pub const HALFTONE4_RED: [[u8; 16]; 16] = [[27, 207, 86, 241, 32, 209, 89, 243, 25, 206, 85, 240, 33, 210, 90, 244], [157, 102, 195, 144, 160, 104, 197, 147, 157, 101, 194, 143, 161, 105, 198, 147], [69, 230, 50, 218, 72, 232, 54, 220, 68, 229, 49, 217, 73, 233, 55, 221], [183, 131, 170, 116, 185, 133, 172, 119, 182, 130, 169, 115, 186, 134, 173, 120], [36, 211, 92, 245, 21, 204, 83, 239, 41, 213, 95, 247, 15, 202, 80, 237], [162, 107, 199, 149, 155, 99, 192, 142, 165, 110, 201, 152, 152, 96, 190, 139], [75, 234, 57, 223, 66, 228, 46, 216, 79, 236, 61, 225, 62, 225, 42, 214], [187, 136, 175, 122, 180, 128, 168, 114, 189, 138, 177, 124, 178, 125, 165, 111], [23, 205, 84, 240, 35, 210, 91, 244, 28, 207, 87, 242, 30, 208, 88, 242], [156, 100, 193, 142, 161, 106, 198, 148, 158, 102, 195, 145, 159, 103, 196, 146], [67, 228, 47, 217, 74, 233, 56, 222, 70, 230, 51, 219, 71, 231, 53, 220], [181, 129, 169, 115, 186, 135, 174, 121, 183, 131, 171, 117, 184, 132, 172, 118], [39, 212, 94, 246, 15, 203, 81, 237, 38, 212, 93, 246, 18, 204, 82, 238], [164, 109, 201, 151, 153, 97, 191, 140, 163, 108, 200, 150, 154, 98, 192, 141], [78, 235, 60, 224, 63, 226, 43, 215, 77, 235, 59, 223, 64, 227, 45, 215], [189, 137, 176, 124, 179, 126, 166, 112, 188, 137, 176, 123, 179, 127, 167, 113]];
pub const HALFTONE4_GREEN: [[u8; 16]; 16] = [[247, 152, 225, 124, 242, 145, 219, 117, 246, 150, 223, 123, 240, 143, 217, 115], [95, 201, 61, 177, 87, 195, 51, 171, 93, 200, 59, 176, 85, 194, 49, 169], [213, 110, 236, 138, 207, 102, 230, 131, 212, 108, 235, 137, 206, 101, 229, 130], [41, 165, 79, 189, 28, 158, 70, 183, 38, 163, 77, 188, 25, 157, 68, 182], [239, 142, 216, 114, 244, 148, 222, 121, 237, 140, 215, 112, 243, 147, 220, 119], [83, 192, 46, 168, 91, 198, 56, 174, 81, 191, 43, 166, 89, 197, 54, 172], [204, 99, 228, 128, 210, 106, 233, 135, 203, 97, 226, 126, 209, 104, 232, 133], [21, 155, 66, 180, 35, 161, 74, 186, 15, 153, 63, 179, 32, 160, 72, 185], [245, 149, 223, 122, 240, 142, 217, 115, 246, 151, 224, 124, 241, 144, 218, 116], [92, 199, 57, 175, 84, 193, 47, 169, 94, 201, 60, 176, 86, 195, 50, 170], [211, 107, 234, 136, 205, 100, 228, 129, 212, 109, 235, 137, 207, 102, 230, 131], [36, 162, 75, 187, 23, 156, 67, 181, 39, 164, 78, 189, 27, 157, 69, 183], [237, 139, 214, 111, 242, 146, 220, 118, 238, 141, 215, 113, 244, 147, 221, 120], [80, 190, 42, 165, 88, 196, 53, 172, 82, 192, 45, 167, 90, 198, 55, 173], [202, 96, 225, 125, 208, 103, 231, 132, 204, 98, 227, 127, 210, 105, 233, 134], [15, 152, 62, 178, 30, 159, 71, 184, 18, 154, 64, 179, 33, 161, 73, 186]];
pub const HALFTONE4_BLUE: [[u8; 16]; 16] = [[157, 147, 198, 105, 161, 143, 194, 101, 157, 147, 197, 104, 160, 144, 195, 102], [27, 244, 90, 210, 33, 240, 85, 206, 25, 243, 89, 209, 32, 241, 86, 207], [189, 113, 167, 127, 179, 123, 176, 137, 188, 112, 166, 126, 179, 124, 176, 137], [78, 215, 45, 227, 64, 223, 59, 235, 77, 215, 43, 226, 63, 224, 60, 235], [164, 141, 192, 98, 154, 150, 200, 108, 163, 140, 191, 97, 153, 151, 201, 109], [39, 238, 82, 204, 18, 246, 93, 212, 38, 237, 81, 203, 15, 246, 94, 212], [181, 118, 172, 132, 184, 117, 171, 131, 183, 121, 174, 135, 186, 115, 169, 129], [67, 220, 53, 231, 71, 219, 51, 230, 70, 222, 56, 233, 74, 217, 47, 228], [156, 146, 196, 103, 159, 145, 195, 102, 158, 148, 198, 106, 161, 142, 193, 100], [23, 242, 88, 208, 30, 242, 87, 207, 28, 244, 91, 210, 35, 240, 84, 205], [187, 111, 165, 125, 178, 124, 177, 138, 189, 114, 168, 128, 180, 122, 175, 136], [75, 214, 42, 225, 62, 225, 61, 236, 79, 216, 46, 228, 66, 223, 57, 234], [162, 139, 190, 96, 152, 152, 201, 110, 165, 142, 192, 99, 155, 149, 199, 107], [36, 237, 80, 202, 15, 247, 95, 213, 41, 239, 83, 204, 21, 245, 92, 211], [183, 120, 173, 134, 186, 115, 169, 130, 182, 119, 172, 133, 185, 116, 170, 131], [69, 221, 55, 233, 73, 217, 49, 229, 68, 220, 54, 232, 72, 218, 50, 230]];

/// MEASURED (htmono probe, outmono.txt): the per-position luminance byte at which a uniform
/// gray input lights the pixel in HALFTONE output to 1 bpp — a drifted rotated screen
pub const HALFTONE_MONO_THR: [[u8; 16]; 16] = [[247, 152, 225, 125, 241, 145, 219, 118, 246, 150, 223, 123, 240, 144, 217, 116], [96, 202, 62, 177, 88, 196, 52, 171, 94, 200, 60, 176, 86, 194, 50, 170], [213, 111, 236, 139, 207, 103, 230, 132, 212, 109, 235, 137, 206, 101, 228, 130], [42, 165, 79, 190, 30, 158, 71, 184, 39, 163, 77, 188, 26, 157, 69, 182], [238, 142, 215, 114, 244, 149, 222, 121, 237, 140, 214, 112, 243, 147, 220, 120], [84, 192, 47, 168, 92, 199, 57, 174, 82, 190, 45, 166, 90, 197, 55, 173], [204, 99, 227, 128, 210, 107, 233, 135, 202, 97, 225, 127, 209, 105, 232, 134], [23, 155, 66, 180, 36, 162, 75, 187, 18, 154, 64, 178, 33, 160, 73, 185], [245, 150, 223, 122, 239, 143, 216, 115, 246, 151, 224, 124, 240, 145, 218, 117], [93, 199, 58, 175, 85, 193, 49, 169, 95, 201, 61, 177, 87, 195, 51, 170], [211, 108, 234, 136, 205, 100, 228, 129, 213, 110, 235, 138, 207, 102, 229, 131], [38, 162, 76, 187, 25, 156, 68, 181, 41, 164, 78, 189, 28, 158, 70, 183], [237, 140, 214, 112, 242, 146, 220, 119, 237, 141, 215, 113, 244, 148, 221, 121], [80, 190, 43, 166, 89, 196, 54, 172, 83, 191, 46, 167, 91, 198, 56, 174], [202, 96, 225, 126, 208, 104, 231, 133, 203, 98, 226, 128, 210, 106, 233, 134], [18, 153, 63, 178, 32, 159, 72, 184, 21, 154, 65, 179, 35, 161, 74, 186]];

/// Windows x86, 256 grays across the 16 by 16 lattice with an explicit
/// 6 by 6 by 6 destination cube. Each channel has five transitions. The
/// default palette hides the second and fourth blue transitions.
pub const HALFTONE8_RED: [[[u8; 5]; 16]; 16] = [[[2, 55, 106, 156, 207], [42, 93, 144, 194, 244], [12, 64, 115, 166, 216], [52, 103, 153, 204, 254], [2, 55, 106, 157, 207], [42, 94, 145, 195, 245], [13, 65, 116, 166, 217], [52, 103, 154, 204, 254], [1, 54, 106, 156, 206], [42, 93, 144, 194, 244], [12, 64, 115, 166, 216], [51, 103, 153, 203, 253], [3, 55, 107, 157, 207], [43, 94, 145, 195, 245], [13, 65, 116, 167, 217], [52, 104, 154, 204, 254]], [[29, 80, 131, 182, 232], [15, 68, 119, 169, 219], [38, 90, 141, 191, 241], [25, 77, 128, 179, 229], [29, 81, 132, 182, 232], [16, 68, 119, 170, 220], [39, 91, 141, 192, 242], [26, 78, 129, 179, 229], [28, 80, 131, 181, 231], [15, 67, 118, 169, 219], [38, 90, 141, 191, 241], [25, 77, 128, 178, 228], [29, 81, 132, 182, 232], [16, 68, 119, 170, 220], [39, 91, 142, 192, 242], [26, 78, 129, 179, 229]], [[9, 61, 112, 163, 213], [48, 100, 150, 201, 250], [5, 58, 109, 160, 210], [45, 96, 147, 197, 247], [9, 62, 113, 163, 213], [49, 100, 151, 201, 251], [6, 58, 110, 160, 210], [46, 97, 148, 198, 248], [8, 61, 112, 163, 213], [48, 99, 150, 200, 250], [5, 58, 109, 159, 210], [45, 96, 147, 197, 247], [9, 62, 113, 164, 214], [49, 100, 151, 201, 251], [6, 59, 110, 160, 211], [46, 97, 148, 198, 248]], [[35, 87, 138, 188, 238], [22, 74, 125, 175, 225], [32, 84, 134, 185, 235], [19, 71, 122, 172, 222], [36, 87, 138, 189, 239], [23, 75, 126, 176, 226], [33, 84, 135, 185, 235], [19, 71, 122, 173, 223], [35, 87, 137, 188, 238], [22, 74, 125, 175, 225], [32, 83, 134, 185, 235], [18, 71, 122, 172, 222], [36, 88, 138, 189, 239], [23, 75, 126, 176, 226], [33, 84, 135, 186, 236], [19, 72, 123, 173, 223]], [[3, 56, 107, 158, 208], [43, 94, 145, 195, 245], [13, 65, 117, 167, 217], [53, 104, 155, 205, 255], [1, 54, 105, 156, 206], [41, 93, 143, 194, 244], [11, 64, 115, 165, 215], [51, 102, 153, 203, 253], [4, 56, 108, 158, 208], [44, 95, 146, 196, 246], [14, 66, 117, 168, 218], [53, 105, 155, 205, 255], [1, 54, 105, 155, 206], [41, 92, 143, 193, 243], [11, 63, 114, 165, 215], [50, 102, 152, 202, 252]], [[30, 82, 132, 183, 233], [17, 69, 120, 170, 220], [40, 91, 142, 192, 242], [27, 78, 129, 180, 230], [28, 80, 131, 181, 231], [15, 67, 118, 168, 219], [38, 89, 140, 190, 240], [25, 77, 128, 178, 228], [30, 82, 133, 183, 233], [17, 69, 120, 171, 221], [40, 92, 143, 193, 243], [27, 79, 130, 180, 230], [27, 79, 130, 180, 230], [14, 66, 117, 168, 218], [37, 89, 140, 190, 240], [24, 76, 127, 177, 227]], [[10, 62, 113, 164, 214], [49, 101, 151, 202, 252], [6, 59, 110, 161, 211], [46, 98, 148, 199, 248], [8, 60, 112, 162, 212], [48, 99, 150, 200, 250], [4, 57, 108, 159, 209], [44, 96, 147, 197, 247], [10, 63, 114, 165, 215], [50, 101, 152, 202, 252], [7, 60, 111, 161, 212], [47, 98, 149, 199, 249], [7, 60, 111, 162, 212], [47, 98, 149, 199, 249], [4, 57, 108, 158, 209], [44, 95, 146, 196, 246]], [[36, 88, 139, 189, 239], [23, 75, 126, 177, 227], [33, 85, 136, 186, 236], [20, 72, 123, 173, 223], [35, 86, 137, 187, 237], [21, 73, 124, 175, 225], [31, 83, 134, 184, 234], [18, 70, 121, 172, 222], [37, 89, 139, 190, 240], [24, 76, 127, 177, 227], [34, 85, 136, 187, 237], [21, 73, 124, 174, 224], [34, 86, 136, 187, 237], [21, 73, 124, 174, 224], [31, 82, 133, 184, 234], [17, 70, 121, 171, 221]], [[1, 54, 105, 156, 206], [41, 93, 144, 194, 244], [12, 64, 115, 165, 216], [51, 102, 153, 203, 253], [3, 56, 107, 157, 208], [43, 94, 145, 195, 245], [13, 65, 116, 167, 217], [53, 104, 154, 205, 255], [2, 55, 106, 157, 207], [42, 93, 144, 194, 244], [12, 64, 116, 166, 216], [52, 103, 154, 204, 254], [2, 55, 106, 157, 207], [42, 94, 144, 195, 245], [12, 65, 116, 166, 216], [52, 103, 154, 204, 254]], [[28, 80, 131, 181, 231], [15, 67, 118, 169, 219], [38, 90, 140, 191, 241], [25, 77, 128, 178, 228], [30, 81, 132, 183, 233], [16, 69, 120, 170, 220], [39, 91, 142, 192, 242], [26, 78, 129, 179, 230], [29, 81, 131, 182, 232], [16, 68, 119, 169, 219], [39, 90, 141, 191, 241], [26, 77, 128, 179, 229], [29, 81, 132, 182, 232], [16, 68, 119, 169, 220], [39, 90, 141, 191, 241], [26, 78, 128, 179, 229]], [[8, 61, 112, 162, 212], [48, 99, 150, 200, 250], [5, 57, 109, 159, 209], [45, 96, 147, 197, 247], [10, 62, 113, 164, 214], [49, 101, 151, 201, 251], [6, 59, 110, 161, 211], [46, 97, 148, 198, 248], [9, 61, 112, 163, 213], [48, 100, 150, 201, 251], [5, 58, 109, 160, 210], [45, 97, 147, 198, 248], [9, 61, 113, 163, 213], [49, 100, 151, 201, 251], [6, 58, 109, 160, 210], [45, 97, 148, 198, 248]], [[35, 86, 137, 188, 238], [22, 74, 125, 175, 225], [31, 83, 134, 184, 234], [18, 70, 121, 172, 222], [36, 88, 139, 189, 239], [23, 75, 126, 176, 226], [33, 85, 135, 186, 236], [20, 72, 123, 173, 223], [35, 87, 138, 188, 238], [22, 74, 125, 176, 226], [32, 84, 135, 185, 235], [19, 71, 122, 172, 222], [36, 87, 138, 188, 238], [22, 74, 125, 176, 226], [32, 84, 135, 185, 235], [19, 71, 122, 173, 223]], [[3, 56, 107, 158, 208], [43, 95, 146, 196, 246], [14, 66, 117, 167, 218], [53, 104, 155, 205, 255], [1, 54, 105, 155, 206], [41, 92, 143, 193, 243], [11, 63, 114, 165, 215], [50, 102, 152, 203, 253], [3, 56, 107, 158, 208], [43, 95, 145, 196, 246], [13, 66, 117, 167, 217], [53, 104, 155, 205, 255], [1, 54, 105, 156, 206], [41, 92, 143, 193, 243], [11, 63, 115, 165, 215], [51, 102, 153, 203, 253]], [[30, 82, 133, 183, 233], [17, 69, 120, 171, 221], [40, 92, 142, 193, 243], [27, 79, 130, 180, 230], [28, 79, 130, 181, 231], [14, 67, 118, 168, 218], [37, 89, 140, 190, 240], [24, 76, 127, 178, 228], [30, 82, 133, 183, 233], [17, 69, 120, 170, 221], [40, 91, 142, 192, 242], [27, 79, 129, 180, 230], [28, 80, 130, 181, 231], [14, 67, 118, 168, 218], [38, 89, 140, 190, 240], [24, 76, 127, 178, 228]], [[10, 63, 114, 164, 214], [50, 101, 152, 202, 252], [7, 59, 111, 161, 211], [47, 98, 149, 199, 249], [8, 60, 111, 162, 212], [47, 99, 149, 200, 249], [4, 57, 108, 159, 209], [44, 95, 146, 196, 246], [10, 62, 114, 164, 214], [50, 101, 152, 202, 252], [7, 59, 110, 161, 211], [46, 98, 149, 199, 249], [8, 60, 111, 162, 212], [47, 99, 149, 200, 250], [4, 57, 108, 159, 209], [44, 96, 146, 197, 247]], [[37, 88, 139, 190, 239], [24, 76, 127, 177, 227], [34, 85, 136, 186, 236], [20, 72, 123, 174, 224], [34, 86, 137, 187, 237], [21, 73, 124, 174, 224], [31, 83, 133, 184, 234], [18, 70, 121, 171, 221], [37, 88, 139, 189, 239], [23, 75, 126, 177, 227], [33, 85, 136, 186, 236], [20, 72, 123, 174, 224], [34, 86, 137, 187, 237], [21, 73, 124, 175, 225], [31, 83, 134, 184, 234], [18, 70, 121, 171, 222]]];
pub const HALFTONE8_GREEN: [[[u8; 5]; 16]; 16] = [[[53, 105, 155, 205, 255], [27, 79, 130, 180, 230], [47, 98, 149, 199, 249], [21, 73, 124, 174, 224], [52, 103, 154, 204, 254], [26, 77, 128, 179, 229], [45, 97, 147, 198, 248], [19, 71, 122, 172, 222], [53, 104, 155, 205, 255], [27, 79, 129, 180, 230], [46, 98, 149, 199, 249], [20, 72, 123, 174, 224], [51, 103, 153, 203, 253], [25, 77, 128, 178, 228], [45, 96, 147, 197, 247], [18, 71, 122, 172, 222]], [[14, 66, 117, 168, 218], [40, 92, 143, 193, 243], [7, 60, 111, 161, 212], [34, 85, 136, 187, 237], [12, 64, 116, 166, 216], [39, 90, 141, 191, 241], [5, 58, 109, 160, 210], [32, 84, 135, 185, 235], [13, 66, 117, 167, 217], [40, 91, 142, 192, 242], [7, 59, 110, 161, 211], [33, 85, 136, 186, 236], [12, 64, 115, 166, 216], [38, 90, 141, 191, 241], [5, 58, 109, 159, 210], [32, 83, 134, 185, 235]], [[44, 95, 146, 196, 246], [17, 69, 120, 171, 221], [50, 101, 152, 202, 252], [24, 76, 127, 177, 227], [42, 93, 144, 194, 244], [16, 68, 119, 169, 219], [48, 100, 150, 201, 251], [22, 74, 125, 176, 226], [43, 95, 145, 196, 246], [17, 69, 120, 170, 221], [50, 101, 152, 202, 252], [23, 75, 126, 177, 227], [42, 93, 144, 194, 244], [15, 67, 118, 169, 219], [48, 99, 150, 200, 250], [22, 74, 125, 175, 225]], [[4, 56, 108, 158, 208], [30, 82, 133, 183, 233], [10, 63, 114, 165, 215], [37, 89, 139, 190, 240], [2, 55, 106, 157, 207], [29, 81, 131, 182, 232], [9, 61, 112, 163, 213], [35, 87, 138, 188, 238], [3, 56, 107, 158, 208], [30, 82, 133, 183, 233], [10, 62, 114, 164, 214], [37, 88, 139, 189, 239], [1, 54, 106, 156, 206], [28, 80, 131, 181, 231], [8, 61, 112, 163, 213], [35, 87, 137, 188, 238]], [[51, 102, 153, 203, 253], [25, 77, 128, 178, 228], [44, 96, 147, 197, 247], [18, 70, 121, 172, 222], [53, 104, 154, 205, 255], [26, 78, 129, 179, 230], [46, 97, 148, 198, 248], [20, 72, 123, 173, 223], [50, 102, 152, 203, 253], [24, 76, 127, 178, 228], [44, 95, 146, 196, 246], [18, 70, 121, 171, 221], [52, 103, 154, 204, 254], [26, 78, 129, 179, 229], [46, 97, 148, 198, 248], [19, 71, 122, 173, 223]], [[11, 64, 115, 165, 215], [38, 89, 140, 190, 240], [4, 57, 108, 159, 209], [31, 83, 134, 184, 234], [13, 65, 116, 167, 217], [39, 91, 142, 192, 242], [6, 59, 110, 161, 211], [33, 85, 135, 186, 236], [11, 63, 114, 165, 215], [37, 89, 140, 190, 240], [4, 57, 108, 159, 209], [31, 83, 133, 184, 234], [13, 65, 116, 166, 217], [39, 91, 141, 192, 242], [6, 58, 110, 160, 210], [33, 84, 135, 185, 235]], [[41, 93, 143, 194, 244], [15, 67, 118, 168, 219], [48, 99, 150, 200, 250], [21, 73, 124, 175, 225], [43, 94, 145, 195, 245], [16, 69, 120, 170, 220], [49, 101, 151, 201, 251], [23, 75, 126, 176, 226], [41, 92, 143, 193, 243], [14, 67, 118, 168, 218], [47, 99, 149, 200, 249], [21, 73, 124, 174, 224], [42, 94, 145, 195, 245], [16, 68, 119, 170, 220], [49, 100, 151, 201, 251], [23, 75, 126, 176, 226]], [[1, 54, 105, 156, 206], [28, 80, 131, 181, 231], [8, 60, 112, 162, 212], [35, 86, 137, 187, 237], [3, 56, 107, 157, 208], [30, 81, 132, 183, 233], [10, 62, 113, 164, 214], [36, 88, 139, 189, 239], [1, 54, 105, 155, 206], [28, 79, 130, 181, 231], [8, 60, 111, 162, 212], [34, 86, 137, 187, 237], [2, 55, 106, 157, 207], [29, 81, 132, 182, 232], [9, 62, 113, 163, 213], [36, 87, 138, 189, 239]], [[53, 104, 155, 205, 255], [27, 78, 129, 180, 230], [46, 98, 148, 199, 248], [20, 72, 123, 173, 223], [51, 102, 153, 203, 253], [25, 77, 128, 178, 228], [45, 96, 147, 197, 247], [18, 70, 121, 172, 222], [53, 104, 155, 205, 255], [27, 79, 130, 180, 230], [47, 98, 149, 199, 249], [20, 72, 123, 174, 224], [52, 103, 153, 204, 254], [25, 77, 128, 179, 229], [45, 96, 147, 197, 247], [19, 71, 122, 172, 222]], [[13, 65, 117, 167, 217], [40, 91, 142, 192, 242], [6, 59, 110, 161, 211], [33, 85, 136, 186, 236], [12, 64, 115, 165, 216], [38, 90, 140, 191, 241], [5, 57, 109, 159, 209], [31, 83, 134, 184, 234], [14, 66, 117, 167, 218], [40, 92, 142, 193, 243], [7, 59, 111, 161, 211], [34, 85, 136, 186, 236], [12, 64, 115, 166, 216], [38, 90, 141, 191, 241], [5, 58, 109, 160, 210], [32, 84, 134, 185, 235]], [[43, 94, 145, 195, 245], [17, 69, 120, 170, 220], [49, 101, 151, 202, 252], [23, 75, 126, 177, 227], [41, 93, 144, 194, 244], [15, 67, 118, 169, 219], [48, 99, 150, 200, 250], [22, 74, 125, 175, 225], [43, 95, 146, 196, 246], [17, 69, 120, 171, 221], [50, 101, 152, 202, 252], [24, 76, 127, 177, 227], [42, 93, 144, 194, 244], [15, 68, 119, 169, 219], [48, 100, 150, 201, 250], [22, 74, 125, 175, 225]], [[3, 56, 107, 158, 208], [30, 82, 132, 183, 233], [10, 62, 113, 164, 214], [36, 88, 139, 189, 239], [1, 54, 105, 156, 206], [28, 80, 131, 181, 231], [8, 61, 112, 162, 212], [35, 86, 137, 188, 238], [3, 56, 107, 158, 208], [30, 82, 133, 183, 233], [10, 63, 114, 164, 214], [37, 88, 139, 190, 239], [2, 55, 106, 156, 207], [29, 80, 131, 182, 232], [9, 61, 112, 163, 213], [35, 87, 138, 188, 238]], [[50, 102, 152, 202, 252], [24, 76, 127, 177, 227], [44, 95, 146, 196, 246], [17, 70, 121, 171, 221], [52, 103, 154, 204, 254], [26, 78, 128, 179, 229], [45, 97, 148, 198, 248], [19, 71, 122, 173, 223], [51, 102, 153, 203, 253], [24, 76, 127, 178, 228], [44, 96, 146, 197, 247], [18, 70, 121, 171, 222], [52, 104, 154, 204, 254], [26, 78, 129, 179, 229], [46, 97, 148, 198, 248], [19, 72, 123, 173, 223]], [[11, 63, 114, 165, 215], [37, 89, 140, 190, 240], [4, 57, 108, 158, 209], [31, 82, 133, 184, 234], [12, 65, 116, 166, 216], [39, 90, 141, 191, 241], [6, 58, 109, 160, 210], [32, 84, 135, 185, 235], [11, 63, 115, 165, 215], [38, 89, 140, 190, 240], [4, 57, 108, 159, 209], [31, 83, 134, 184, 234], [13, 65, 116, 167, 217], [39, 91, 142, 192, 242], [6, 59, 110, 160, 211], [33, 84, 135, 186, 236]], [[41, 92, 143, 193, 243], [14, 66, 117, 168, 218], [47, 98, 149, 199, 249], [21, 73, 124, 174, 224], [42, 94, 144, 195, 245], [16, 68, 119, 169, 220], [49, 100, 151, 201, 251], [22, 74, 125, 176, 226], [41, 92, 143, 193, 243], [14, 67, 118, 168, 218], [47, 99, 149, 200, 250], [21, 73, 124, 175, 225], [43, 94, 145, 195, 245], [16, 68, 119, 170, 220], [49, 100, 151, 201, 251], [23, 75, 126, 176, 226]], [[1, 54, 105, 155, 206], [27, 79, 130, 180, 230], [7, 60, 111, 162, 212], [34, 86, 136, 187, 237], [2, 55, 106, 157, 207], [29, 81, 132, 182, 232], [9, 61, 113, 163, 213], [36, 87, 138, 188, 238], [1, 54, 105, 156, 206], [28, 80, 130, 181, 231], [8, 60, 111, 162, 212], [34, 86, 137, 187, 237], [3, 55, 107, 157, 207], [29, 81, 132, 182, 232], [9, 62, 113, 164, 214], [36, 88, 138, 189, 239]]];
pub const HALFTONE8_BLUE: [[[u8; 5]; 16]; 16] = [
    [[29, 80, 131, 182, 232], [26, 78, 129, 179, 229], [39, 91, 142, 192, 242], [16, 68, 119, 170, 220], [29, 81, 132, 182, 232], [25, 77, 128, 178, 228], [38, 90, 141, 191, 241], [15, 67, 118, 169, 219], [28, 80, 131, 181, 231], [26, 78, 129, 179, 229], [39, 91, 141, 192, 242], [16, 68, 119, 170, 220], [29, 81, 132, 182, 232], [25, 77, 128, 179, 229], [38, 90, 141, 191, 241], [15, 68, 119, 169, 219]],
    [[2, 55, 106, 156, 207], [52, 104, 154, 204, 254], [13, 65, 116, 167, 217], [43, 94, 145, 195, 245], [3, 55, 107, 157, 207], [51, 103, 153, 203, 253], [12, 64, 115, 166, 216], [42, 93, 144, 194, 244], [1, 54, 106, 156, 206], [52, 103, 154, 204, 254], [13, 65, 116, 166, 217], [42, 94, 145, 195, 245], [2, 55, 106, 157, 207], [52, 103, 153, 204, 254], [12, 64, 115, 166, 216], [42, 93, 144, 194, 244]],
    [[37, 88, 139, 190, 239], [18, 70, 121, 171, 222], [31, 83, 134, 184, 234], [21, 73, 124, 175, 225], [34, 86, 137, 187, 237], [20, 72, 123, 174, 224], [33, 85, 136, 186, 236], [23, 75, 126, 177, 227], [37, 88, 139, 189, 239], [18, 70, 121, 171, 221], [31, 83, 133, 184, 234], [21, 73, 124, 174, 224], [34, 86, 137, 187, 237], [20, 72, 123, 174, 224], [34, 85, 136, 186, 236], [24, 76, 127, 177, 227]],
    [[10, 63, 114, 164, 214], [44, 96, 146, 197, 247], [4, 57, 108, 159, 209], [47, 99, 149, 200, 250], [8, 60, 111, 162, 212], [46, 98, 149, 199, 249], [7, 59, 110, 161, 211], [50, 101, 152, 202, 252], [10, 62, 114, 164, 214], [44, 95, 146, 196, 246], [4, 57, 108, 159, 209], [47, 99, 149, 200, 249], [8, 60, 111, 162, 212], [47, 98, 149, 199, 249], [7, 59, 111, 161, 211], [50, 101, 152, 202, 252]],
    [[30, 82, 133, 183, 233], [24, 76, 127, 178, 228], [38, 89, 140, 190, 240], [14, 67, 118, 168, 218], [28, 80, 130, 181, 231], [27, 79, 129, 180, 230], [40, 91, 142, 192, 242], [17, 69, 120, 170, 221], [30, 82, 133, 183, 233], [24, 76, 127, 178, 228], [37, 89, 140, 190, 240], [14, 67, 118, 168, 218], [28, 79, 130, 181, 231], [27, 79, 130, 180, 230], [40, 92, 142, 193, 243], [17, 69, 120, 171, 221]],
    [[3, 56, 107, 158, 208], [51, 102, 153, 203, 253], [11, 63, 115, 165, 215], [41, 92, 143, 193, 243], [1, 54, 105, 156, 206], [53, 104, 155, 205, 255], [13, 66, 117, 167, 217], [43, 95, 145, 196, 246], [3, 56, 107, 158, 208], [50, 102, 152, 203, 253], [11, 63, 114, 165, 215], [41, 92, 143, 193, 243], [1, 54, 105, 155, 206], [53, 104, 155, 205, 255], [14, 66, 117, 167, 218], [43, 95, 146, 196, 246]],
    [[35, 86, 137, 188, 238], [19, 71, 122, 173, 223], [32, 84, 135, 185, 235], [22, 74, 125, 176, 226], [36, 87, 138, 188, 238], [19, 71, 122, 172, 222], [32, 84, 135, 185, 235], [22, 74, 125, 176, 226], [35, 87, 138, 188, 238], [20, 72, 123, 173, 223], [33, 85, 135, 186, 236], [23, 75, 126, 176, 226], [36, 88, 139, 189, 239], [18, 70, 121, 172, 222], [31, 83, 134, 184, 234], [22, 74, 125, 175, 225]],
    [[8, 61, 112, 162, 212], [45, 97, 148, 198, 248], [6, 58, 109, 160, 210], [49, 100, 151, 201, 251], [9, 61, 113, 163, 213], [45, 97, 147, 198, 248], [5, 58, 109, 160, 210], [48, 100, 150, 201, 251], [9, 61, 112, 163, 213], [46, 97, 148, 198, 248], [6, 59, 110, 161, 211], [49, 101, 151, 201, 251], [10, 62, 113, 164, 214], [45, 96, 147, 197, 247], [5, 57, 109, 159, 209], [48, 99, 150, 200, 250]],
    [[28, 80, 131, 181, 231], [26, 78, 128, 179, 229], [39, 90, 141, 191, 241], [16, 68, 119, 169, 220], [29, 81, 132, 182, 232], [26, 77, 128, 179, 229], [39, 90, 141, 191, 241], [16, 68, 119, 169, 219], [29, 81, 131, 182, 232], [26, 78, 129, 179, 230], [39, 91, 142, 192, 242], [16, 69, 120, 170, 220], [30, 81, 132, 183, 233], [25, 77, 128, 178, 228], [38, 90, 140, 191, 241], [15, 67, 118, 169, 219]],
    [[1, 54, 105, 156, 206], [52, 103, 154, 204, 254], [12, 65, 116, 166, 216], [42, 94, 144, 195, 245], [2, 55, 106, 157, 207], [52, 103, 154, 204, 254], [12, 64, 116, 166, 216], [42, 93, 144, 194, 244], [2, 55, 106, 157, 207], [53, 104, 154, 205, 255], [13, 65, 116, 167, 217], [43, 94, 145, 195, 245], [3, 56, 107, 157, 208], [51, 102, 153, 203, 253], [12, 64, 115, 165, 216], [41, 93, 144, 194, 244]],
    [[36, 88, 139, 189, 239], [17, 70, 121, 171, 221], [31, 82, 133, 184, 234], [21, 73, 124, 174, 224], [34, 86, 136, 187, 237], [21, 73, 124, 174, 224], [34, 85, 136, 187, 237], [24, 76, 127, 177, 227], [37, 89, 139, 190, 240], [18, 70, 121, 172, 222], [31, 83, 134, 184, 234], [21, 73, 124, 175, 225], [35, 86, 137, 187, 237], [20, 72, 123, 173, 223], [33, 85, 136, 186, 236], [23, 75, 126, 177, 227]],
    [[10, 62, 113, 164, 214], [44, 95, 146, 196, 246], [4, 57, 108, 158, 209], [47, 98, 149, 199, 249], [7, 60, 111, 162, 212], [47, 98, 149, 199, 249], [7, 60, 111, 161, 212], [50, 101, 152, 202, 252], [10, 63, 114, 165, 215], [44, 96, 147, 197, 247], [4, 57, 108, 159, 209], [48, 99, 150, 200, 250], [8, 60, 112, 162, 212], [46, 98, 148, 199, 248], [6, 59, 110, 161, 211], [49, 101, 151, 202, 252]],
    [[30, 82, 132, 183, 233], [24, 76, 127, 177, 227], [37, 89, 140, 190, 240], [14, 66, 117, 168, 218], [27, 79, 130, 180, 230], [27, 79, 130, 180, 230], [40, 92, 143, 193, 243], [17, 69, 120, 171, 221], [30, 82, 133, 183, 233], [25, 77, 128, 178, 228], [38, 89, 140, 190, 240], [15, 67, 118, 168, 219], [28, 80, 131, 181, 231], [27, 78, 129, 180, 230], [40, 91, 142, 192, 242], [17, 69, 120, 170, 220]],
    [[3, 56, 107, 158, 208], [50, 102, 152, 202, 252], [11, 63, 114, 165, 215], [41, 92, 143, 193, 243], [1, 54, 105, 155, 206], [53, 105, 155, 205, 255], [14, 66, 117, 168, 218], [44, 95, 146, 196, 246], [4, 56, 108, 158, 208], [51, 102, 153, 203, 253], [11, 64, 115, 165, 215], [41, 93, 143, 194, 244], [1, 54, 105, 156, 206], [53, 104, 155, 205, 255], [13, 65, 117, 167, 217], [43, 94, 145, 195, 245]],
    [[35, 87, 138, 188, 238], [19, 72, 123, 173, 223], [33, 84, 135, 186, 236], [23, 75, 126, 176, 226], [36, 88, 138, 189, 239], [18, 71, 122, 172, 222], [32, 83, 134, 185, 235], [22, 74, 125, 175, 225], [35, 87, 137, 188, 238], [19, 71, 122, 173, 223], [33, 84, 135, 185, 235], [23, 75, 126, 176, 226], [36, 87, 138, 189, 239], [19, 71, 122, 172, 222], [32, 84, 134, 185, 235], [22, 74, 125, 175, 225]],
    [[9, 61, 112, 163, 213], [46, 97, 148, 198, 248], [6, 59, 110, 160, 211], [49, 100, 151, 201, 251], [9, 62, 113, 164, 214], [45, 96, 147, 197, 247], [5, 58, 109, 159, 210], [48, 99, 150, 200, 250], [8, 61, 112, 163, 213], [46, 97, 148, 198, 248], [6, 58, 110, 160, 210], [49, 100, 151, 201, 251], [9, 62, 113, 163, 213], [45, 96, 147, 197, 247], [5, 58, 109, 160, 210], [48, 100, 150, 201, 250]],
];

/// MEASURED (ht16j): green comes out of a 5 bit quantization of the same shape, expanded
/// to 6 bits by replicating the top bit into the least — even values to 30, odd from 33.
fn halftone565_byte(b: u8, g: u8, r: u8, x: i32, y: i32) -> u32 {
    let q5r = halftone5(i64::from(r), &HALFTONE5_RED, x, y);
    let q5g = halftone5(i64::from(g), &HALFTONE5_GREEN, x, y);
    let q5b = halftone5(i64::from(b), &HALFTONE5_BLUE, x, y);
    let g6 = q5g.wrapping_mul(2).wrapping_add(i64::from(q5g >= 16));
    let bits = |q: i64| u32::try_from(q).unwrap_or_default();
    (bits(q5r) << 11) | (bits(g6) << 5) | bits(q5b)
}

/// the source pixel at (x, y) as HALFTONE's byte triplet [B, G, R]: true-color formats read
/// their bytes directly, 16 bpp expands by plain shifts (MEASURED ht16i: red and blue v << 3
/// topping at 248, green v << 2 topping at 252 — not bit replication), indexed formats look
/// the palette's color up.
fn halftone_srcbytes(src: &Surf, x: i32, y: i32) -> [u8; 3] {
    halftone_srcbytes_clamp(src, x, y, 0)
}

fn halftone_srcbytes_clamp(src: &Surf, x: i32, y: i32, clampbelow: i32) -> [u8; 3] {
    // (the low byte: the callers' values fit it)
    let byte = |v: u32| v.to_le_bytes()[0];
    // MEASURED (oobmatrix probes): in a halftone reduction rows just beyond the bottom
    // replicate the bottom row — one box group of `ratio` rows, while height >= ratio —
    // deeper rows stay zero (clampbelow is src.h + ratio, or 0 to disable)
    let y = if clampbelow > 0 && y >= src.h && y < clampbelow && x >= 0 && x < src.w { src.h.saturating_sub(1) } else { y };
    // EXPERIMENT (HALFOOBX): horizontal overrun walks contiguous memory — the byte
    // stream continues into the next memory row (the picture row above, bottom-up)
    if x >= src.w && y >= 0 && y < src.h && std::env::var("HALFOOBX").unwrap_or_default() == "edge" {
        return halftone_srcbytes_clamp(src, src.w.wrapping_sub(1), y, clampbelow);
    }
    if x >= src.w && y >= 0 && y < src.h && std::env::var("HALFOOBX").is_ok() {
        let w = i64::from(src.w);
        let h = i64::from(src.h);
        let memrow = h.wrapping_sub(1).wrapping_sub(i64::from(y));
        let lin = memrow.wrapping_mul(w).wrapping_add(i64::from(x));
        let (mr, mc) = (lin.div_euclid(w), lin.rem_euclid(w));
        let pic = h.wrapping_sub(1).wrapping_sub(mr);
        if pic >= 0 && pic < h {
            let v = src.get(i32::try_from(mc).unwrap_or(0), i32::try_from(pic).unwrap_or(0));
            let b = v.to_le_bytes();
            return if src.bpp == 32 || src.bpp == 24 { [b[0], b[1], b[2]] } else { [0, 0, 0] };
        }
        return [0, 0, 0];
    }
    if x < 0 || y < 0 || x >= src.w || y >= src.h {
        return [0, 0, 0];
    }
    let v = src.get(x, y);
    match src.bpp {
        1 | 4 | 8 => {
            let rgb = usize::try_from(v).ok().and_then(|i| src.pal.get(i)).copied().unwrap_or(0);
            let [b, g, r, _] = rgb.to_le_bytes();
            [b, g, r]
        }
        16 if src.f565 => {
            let (r5, g6, b5) = (v >> 11 & 31, v >> 5 & 63, v & 31);
            [byte(b5 << 3), byte(g6 << 2), byte(r5 << 3)]
        }
        16 => {
            let (r5, g5, b5) = (v >> 10 & 31, v >> 5 & 31, v & 31);
            [byte(b5 << 3), byte(g5 << 3), byte(r5 << 3)]
        }
        _ => {
            let b = v.to_le_bytes();
            [b[0], b[1], b[2]]
        }
    }
}

/// MEASURED (vprobe/hoprobe corpora): the margin a despeckle-changed grayscale byte
/// needs below its position threshold to ink in the mono output conversion — ink iff
/// threshold - byte >= this offset. Piecewise-linear interpolation of the measured
/// brackets (byte 96 -> 43, 128 -> 27, 191 -> 13, 207 -> 8, 223 -> 4)
fn mono_gap_offset(byte: u8) -> i32 {
    const PTS: [(i32, i32); 9] = [(0, 45), (96, 43), (112, 30), (128, 27), (160, 23), (191, 13), (207, 8), (223, 4), (255, 0)];
    let w = i32::from(byte);
    for pair in PTS.windows(2) {
        let &[(x0, g0), (x1, g1)] = pair else { continue };
        if w >= x0 && w <= x1 {
            if x1 == x0 {
                return g0;
            }
            return g0.wrapping_add((g1.wrapping_sub(g0)).wrapping_mul(w.wrapping_sub(x0)).checked_div(x1.wrapping_sub(x0)).unwrap_or(0));
        }
    }
    0
}

/// whether a despeckled halftone byte triplet [B, G, R] (orig: before the despeckle) lights
/// the mono bit under threshold t: positions the despeckle left alone compare the plain
/// luminance sums, a gray byte it changed inks only past the gap law's margin
fn mono_lit(pb: [u8; 3], orig: [u8; 3], t: u8) -> bool {
    let [b, g, r] = pb;
    if pb != orig && r == g && g == b {
        return i32::from(t).wrapping_sub(i32::from(r)) < mono_gap_offset(r);
    }
    let at = |table: &[u32; 256], i: u8| u64::from(table.get(usize::from(i)).copied().unwrap_or(0));
    let lum = |r: u8, g: u8, b: u8| at(&MONO_T_R, r).wrapping_add(at(&MONO_T_G, g)).wrapping_add(at(&MONO_T_B, b));
    lum(r, g, b) >= lum(t, t, t)
}

/// HALFTONE_MONO_THR at a position, the matrix tiling every 16 pixels
fn mono_threshold(x: i64, y: i64) -> u8 {
    let (Ok(x), Ok(y)) = (usize::try_from(x.rem_euclid(16)), usize::try_from(y.rem_euclid(16))) else { return 0 };
    HALFTONE_MONO_THR.get(y).and_then(|row| row.get(x)).copied().unwrap_or(0)
}

/// HALFTONE's filtered byte triplet [B, G, R] as the destination format's pixel at bitmap
/// position (x, y). Mono uses the htmono thresholds, 4 and 8 bpp dither
/// before palette selection (htidx4big, htidx), 16 bpp uses the ht16j
/// matrices, and 24 and 32 bpp pack the three bytes directly.
fn halftone_destbytes(dest: &Surf, bytes: [u8; 3], x: i32, y: i32) -> u32 {
    halftone_destbytes_ms(dest, bytes, x, y, false)
}

fn halftone_destbytes_ms(dest: &Surf, bytes: [u8; 3], x: i32, y: i32, mono_src: bool) -> u32 {
    let (b, g, r) = (bytes[0], bytes[1], bytes[2]);
    match dest.bpp {
        16 if dest.f565 => halftone565_byte(b, g, r, x, y),
        16 => {
            let q5 = |w: u8, m: &[[i64; 32]; 16]| u32::try_from(halftone5(i64::from(w), m, x, y)).unwrap_or_default();
            q5(r, &HALFTONE5_RED) << 10 | q5(g, &HALFTONE5_GREEN) << 5 | q5(b, &HALFTONE5_BLUE)
        }
1 => {
            // MEASURED (htmono): the luminance sum of the brush's tables compared against
            // the position's threshold mapped through the same curve — 261475/262144 exact
            // on the exhaustive probe (gray essentially perfect, residues are lattice drift)
            let lum = |r: u8, g: u8, b: u8| {
                let at = |t: &[u32; 256], c: u8| u64::from(t.get(usize::from(c)).copied().unwrap_or(0));
                at(&MONO_T_R, r).wrapping_add(at(&MONO_T_G, g)).wrapping_add(at(&MONO_T_B, b))
            };
            let s = lum(r, g, b);
            let t = HALFTONE_MONO_THR.get(lattice(y, 16)).and_then(|row| row.get(lattice(x, 16))).copied().unwrap_or(0);
            let lim = lum(t, t, t);
            // MEASURED: mono-source intermediate grays obey the gap law — pipeline
            // midpoints are effectively lighter than their byte
            if mono_src && r == g && g == b && r != 0 && r != 255 {
                return u32::from(i32::from(t).wrapping_sub(i32::from(r)) < mono_gap_offset(r));
            }
            u32::from(s >= lim)
        }
        4 => {
            // MEASURED (htidx4big): each channel dithers to 0 or 255 by its positional
            // threshold — the output is the nearest palette entry of that bright-cube color;
            // dark palette entries never occur
            let (xi, yi) = (lattice(x, 16), lattice(y, 16));
            let thr = |m: &[[u8; 16]; 16]| m.get(yi).and_then(|row| row.get(xi)).copied().unwrap_or(0);
            let bit = |w: u8, t: u8| if w >= t { 255u32 } else { 0 };
            let (cr, cg, cb) = (bit(r, thr(&HALFTONE4_RED)), bit(g, thr(&HALFTONE4_GREEN)), bit(b, thr(&HALFTONE4_BLUE)));
            let mut best = 0u32;
            let mut bestd = u32::MAX;
            for (i, &p) in dest.pal.iter().enumerate() {
                let (pr, pg, pb) = (p >> 16 & 255, p >> 8 & 255, p & 255);
                let d = pr.abs_diff(cr).pow(2).wrapping_add(pg.abs_diff(cg).pow(2)).wrapping_add(pb.abs_diff(cb).pow(2));
                if d < bestd {
                    bestd = d;
                    best = u32::try_from(i).unwrap_or(u32::MAX);
                }
            }
            best
        }
        8 => {
            // MEASURED (htidx): each channel quantizes independently through the positional
            // threshold tables into the halftone cube's bytes, which the nearest palette
            // entry then takes
            let lvl = |w: u8, t: &[u8]| t.iter().filter(|&&th| w >= th).count();
            let (xi, yi) = (lattice(x, 16), lattice(y, 16));
            let qr = lvl(r, HALFTONE8_RED.get(yi).and_then(|row| row.get(xi)).map_or_default(|t| t.as_slice()));
            let qg = lvl(g, HALFTONE8_GREEN.get(yi).and_then(|row| row.get(xi)).map_or_default(|t| t.as_slice()));
            let qb = lvl(b, HALFTONE8_BLUE.get(yi).and_then(|row| row.get(xi)).map_or_default(|t| t.as_slice()));
            let level = |q: usize, step: usize| u32::try_from(q.wrapping_mul(step)).unwrap_or_default();
            let (cr, cg, cb) = (level(qr, 51), level(qg, 51), level(qb, 51));
            let mut best = 0u32;
            let mut bestd = u32::MAX;
            for (i, &p) in dest.pal.iter().enumerate() {
                let (pr, pg, pb) = (p >> 16 & 255, p >> 8 & 255, p & 255);
                let d = pr.abs_diff(cr).pow(2).wrapping_add(pg.abs_diff(cg).pow(2)).wrapping_add(pb.abs_diff(cb).pow(2));
                if d < bestd {
                    bestd = d;
                    best = u32::try_from(i).unwrap_or(u32::MAX);
                }
            }
            best
        }
        _ => u32::from_le_bytes([b, g, r, 0]),
    }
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

/// The realized bits of a 1 bpp DIB pattern brush on a 1 bpp target, as rows of bits
/// (one byte per pixel column, 0 or 1). A brush whose color table is reversed (index 0
/// lighter than index 1) does not tile its memory bits raw: in a two-row tile a bit whose
/// column-neighbor pixel in the other row is set moves into that row — even columns pull a
/// bottom-only bit up when an adjacent column is exactly top-only, odd columns push a
/// top-only bit down when an adjacent column is exactly bottom-only. (MEASURED exhaustively
/// on two-row tiles of widths 5 and 8: every one of the 1024/65536 contents follows the rule;
/// other heights unmeasured and returned raw.) A normal-order table tiles raw bits.
fn mono_brush_realize(p: &Surf) -> Vec<Vec<u8>> {
    let (w, h) = (usize::try_from(p.w).unwrap_or_default(), usize::try_from(p.h).unwrap_or_default());
    let at = |i: usize| i32::try_from(i).unwrap_or_default();
    // MEASURED (nrprobe: both table orders corrupt identically — the pipeline sees
    // bytes, not indices) — normal-order tiles realize through the same machinery
    let light_idx = {
        let lum = |c: u32| {
            let [b, g, r, _] = c.to_le_bytes();
            u32::from(r).wrapping_mul(77).wrapping_add(u32::from(g).wrapping_mul(150)).wrapping_add(u32::from(b).wrapping_mul(29))
        };
        match p.pal.as_slice() {
            [first, second, ..] if lum(*first) > lum(*second) => 0u8,
            _ => 1u8,
        }
    };
    // MEASURED (mp1 oracle loop + the vprobe/hoprobe corpora): the reversed-table brush
    // realizes through the HALFTONE stretch machinery — the tile's bits expand to bytes
    // through the color table, exact two-by-two checkers are despeckled, and the bytes
    // quantize into bits against the positional threshold; positions the despeckle
    // changed ink only past the byte-dependent margin of the gap law
    let mut rect = vec![[0u8; 3]; w.wrapping_mul(h)];
    for y in 0..h {
        for x in 0..w {
            let v = p.get(at(x), at(y));
            let rgb = usize::try_from(v).ok().and_then(|i| p.pal.get(i)).copied().unwrap_or(0);
            if let Some(px) = rect.get_mut(y.wrapping_mul(w).wrapping_add(x)) {
                let [b0, b1, b2, _] = rgb.to_le_bytes();
                *px = [b0, b1, b2];
            }
        }
    }
    let pre = rect.clone();
    halftone_despeckle(&mut rect, w, h);
    let mut rows: Vec<Vec<u8>> = vec![vec![0u8; w]; h];
    for y in 0..h {
        for x in 0..w {
            let pos = y.wrapping_mul(w).wrapping_add(x);
            let pb = rect.get(pos).copied().unwrap_or([0; 3]);
            let orig = pre.get(pos).copied().unwrap_or([0; 3]);
            let t = mono_threshold(i64::try_from(x).unwrap_or_default(), i64::try_from(y).unwrap_or_default());
            // the realized bitmap is mono with the brush's own table: lit is the light index
            if let Some(cell) = rows.get_mut(y).and_then(|row| row.get_mut(x)) {
                *cell = if mono_lit(pb, orig, t) { light_idx } else { 1u8.wrapping_sub(light_idx) };
            }
        }
    }
    rows
}

// MEASURED (npat extraction, 0/4453 count-exact on the full measurement corpus):
// per-channel luminance tables of the mono ordered-dither conversion. the bit at
// tile position lights iff MONO_T_R[r]+MONO_T_G[g]+MONO_T_B[b] >= MONO_THR[MONO_RANK].
pub const MONO_T_R: [u32; 256] = [

    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 68,
    171, 298, 435, 586, 742, 913, 1094, 1274,
    1470, 1665, 1870, 2080, 2295, 2515, 2739, 2969,
    3203, 3442, 3687, 3931, 4180, 4434, 4692, 4956,
    5220, 5488, 5757, 6030, 6309, 6592, 6875, 7158,
    7446, 7734, 8032, 8330, 8633, 8936, 9238, 9546,
    9858, 10171, 10483, 10801, 11118, 11440, 11768, 12090,
    12422, 12749, 13081, 13418, 13755, 14092, 14434, 14775,
    15122, 15469, 15811, 16167, 16519, 16870, 17227, 17588,
    17944, 18306, 18667, 19033, 19399, 19771, 20137, 20513,
    20884, 21260, 21636, 22012, 22393, 22773, 23159, 23540,
    23926, 24316, 24702, 25093, 25488, 25879, 26274, 26670,
    27070, 27471, 27871, 28271, 28677, 29082, 29487, 29893,
    30303, 30713, 31128, 31538, 31953, 32368, 32788, 33203,
    33623, 34048, 34468, 34893, 35317, 35742, 36172, 36597,
    37031, 37461, 37891, 38325, 38765, 39194, 39634, 40073,
    40513, 40952, 41392, 41836, 42280, 42725, 43174, 43618,
    44067, 44517, 44971, 45420, 45874, 46328, 46782, 47241,
    47700, 48154, 48618, 49077, 49541, 50000, 50464, 50933,
    51396, 51865, 52334, 52803, 53271, 53740, 54214, 54688,
    55161, 55635, 56113, 56592, 57070, 57549, 58027, 58511,
    58989, 59473, 59956, 60444, 60928, 61416, 61904, 62393,
    62881, 63374, 63862, 64355, 64849, 65347, 65840, 66338,
    66831, 67329, 67832, 68330, 68833, 69331, 69834, 70332,
    70845, 71343, 71855, 72358, 72866, 73379, 73887, 74399,
    74907, 75420, 75933, 76440, 76963, 77471, 77993, 78511,
    79028, 79546, 80068, 80586, 81108, 81631, 82153, 82681,
    83203, 83730, 84253, 84780, 85308, 85840, 86367, 86899,
    87427, 87959, 88491, 89028, 89561, 90098, 90625, 91167,
    91704, 92246, 92783, 93320, 93862, 94404, 94946, 95488,
    95679, 95679, 95679, 95679, 95679, 95679, 95679, 95679,

];
pub const MONO_T_G: [u32; 256] = [

    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 132,
    337, 581, 850, 1147, 1455, 1792, 2144, 2505,
    2881, 3271, 3672, 4077, 4507, 4937, 5381, 5830,
    6289, 6758, 7236, 7720, 8208, 8706, 9214, 9727,
    10244, 10771, 11304, 11841, 12388, 12935, 13491, 14053,
    14624, 15195, 15771, 16357, 16948, 17539, 18140, 18740,
    19351, 19966, 20581, 21206, 21831, 22461, 23096, 23740,
    24385, 25029, 25684, 26343, 26997, 27666, 28335, 29009,
    29683, 30366, 31050, 31738, 32427, 33120, 33823, 34521,
    35229, 35937, 36650, 37368, 38086, 38809, 39536, 40264,
    41001, 41733, 42476, 43218, 43960, 44712, 45464, 46216,
    46973, 47734, 48501, 49268, 50034, 50806, 51582, 52363,
    53145, 53926, 54712, 55503, 56294, 57090, 57891, 58691,
    59492, 60298, 61108, 61919, 62729, 63550, 64360, 65190,
    66011, 66841, 67666, 68501, 69336, 70171, 71011, 71851,
    72695, 73540, 74390, 75239, 76094, 76943, 77808, 78662,
    79526, 80396, 81260, 82134, 83008, 83882, 84756, 85635,
    86514, 87397, 88286, 89170, 90063, 90952, 91846, 92739,
    93643, 94541, 95444, 96348, 97256, 98164, 99077, 99985,
    100903, 101821, 102739, 103657, 104580, 105508, 106436, 107363,
    108296, 109229, 110161, 111099, 112036, 112979, 113921, 114863,
    115811, 116758, 117710, 118662, 119614, 120571, 121528, 122490,
    123452, 124414, 125376, 126348, 127314, 128286, 129258, 130229,
    131206, 132183, 133164, 134146, 135127, 136113, 137095, 138091,
    139077, 140068, 141064, 142061, 143057, 144053, 145054, 146055,
    147061, 148066, 149072, 150083, 151094, 152104, 153120, 154131,
    155151, 156167, 157187, 158213, 159233, 160259, 161284, 162314,
    163345, 164375, 165410, 166445, 167480, 168516, 169556, 170601,
    171641, 172686, 173730, 174785, 175825, 176875, 177930, 178984,
    180039, 181094, 182153, 183213, 184272, 185332, 186396, 187466,
    187837, 187837, 187837, 187837, 187837, 187837, 187837, 187837,

];
pub const MONO_T_B: [u32; 256] = [

    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 20,
    63, 112, 166, 225, 283, 347, 410, 488,
    562, 635, 713, 791, 874, 957, 1045, 1133,
    1221, 1313, 1401, 1499, 1592, 1689, 1787, 1890,
    1987, 2090, 2197, 2300, 2407, 2515, 2622, 2729,
    2842, 2944, 3062, 3179, 3291, 3408, 3521, 3638,
    3760, 3877, 3999, 4116, 4238, 4360, 4487, 4609,
    4736, 4858, 4990, 5117, 5244, 5371, 5503, 5635,
    5767, 5898, 6030, 6162, 6299, 6431, 6567, 6704,
    6841, 6978, 7119, 7256, 7397, 7539, 7681, 7822,
    7964, 8105, 8247, 8394, 8540, 8682, 8828, 8975,
    9121, 9272, 9419, 9565, 9717, 9868, 10020, 10171,
    10322, 10474, 10625, 10781, 10933, 11089, 11240, 11396,
    11553, 11709, 11865, 12026, 12183, 12344, 12500, 12661,
    12822, 12979, 13140, 13306, 13467, 13628, 13789, 13955,
    14116, 14282, 14448, 14614, 14780, 14946, 15112, 15278,
    15444, 15615, 15781, 15952, 16118, 16289, 16460, 16631,
    16802, 16973, 17144, 17319, 17485, 17666, 17837, 18013,
    18184, 18359, 18535, 18711, 18887, 19063, 19243, 19419,
    19595, 19775, 19951, 20132, 20313, 20488, 20669, 20850,
    21030, 21211, 21396, 21577, 21758, 21943, 22124, 22310,
    22490, 22676, 22861, 23047, 23232, 23418, 23604, 23789,
    23975, 24160, 24351, 24536, 24727, 24912, 25103, 25293,
    25483, 25669, 25859, 26055, 26245, 26436, 26626, 26816,
    27012, 27202, 27397, 27588, 27783, 27979, 28169, 28364,
    28560, 28755, 28950, 29146, 29346, 29536, 29736, 29932,
    30132, 30327, 30527, 30728, 30923, 31123, 31323, 31523,
    31724, 31924, 32124, 32324, 32524, 32729, 32930, 33130,
    33335, 33535, 33740, 33945, 34146, 34351, 34556, 34761,
    34966, 35171, 35376, 35581, 35786, 35991, 36201, 36406,
    36479, 36479, 36479, 36479, 36479, 36479, 36479, 36479,

];
/// thresholds indexed by lighting rank 1..=64 (MONO_THR[0] unused)
pub const MONO_THR: [u32; 65] = [

    0, 1248, 6248, 11248, 16248, 21248, 26248, 31248,
    36248, 41248, 46248, 51248, 56248, 61248, 66248, 71248,
    76248, 81248, 86248, 91248, 96248, 101248, 106248, 111248,
    116248, 121248, 126248, 131248, 136248, 141248, 146248, 151248,
    156248, 161248, 166248, 171248, 176248, 179998, 186248, 191248,
    196248, 199998, 206248, 211248, 216248, 219998, 226248, 231248,
    236248, 239998, 246248, 251248, 256248, 259998, 264998, 271248,
    276248, 279998, 284998, 291248, 296248, 299998, 304998, 311238,
    316248,

];
/// MEASURED (nmscan corpus, 0/235450 count-exact): the mixing-rop variant of the mono
/// ordered-dither conversion. Blts whose truth-table byte is not exactly 0xf0 convert
/// color pattern pixels with these tables instead of MONO_T_*/MONO_THR. The channel
/// tables are the same shape as the copy conversion; the thresholds sit half a step
/// higher (the quantization rounds rather than truncates).
pub const MONO_MIX_T_R: [u32; 256] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 2, 2, 2, 58,
    177, 298, 433, 604, 749, 904, 1098, 1256,
    1477, 1667, 1869, 2081, 2295, 2494, 2748, 2964,
    3200, 3465, 3700, 3910, 4171, 4445, 4708, 4958,
    5218, 5472, 5768, 6020, 6318, 6586, 6865, 7089,
    7447, 7747, 8033, 8287, 8638, 8947, 9230, 9558,
    9861, 10170, 10491, 10780, 11118, 11443, 11785, 12088,
    12413, 12745, 13083, 13405, 13755, 14078, 14451, 14718,
    15122, 15453, 15822, 16148, 16529, 16835, 17234, 17590,
    17938, 18323, 18660, 19043, 19409, 19777, 20140, 20513,
    20887, 21259, 21642, 22006, 22396, 22757, 23155, 23549,
    23924, 24322, 24720, 25099, 25479, 25908, 26290, 26685,
    27077, 27478, 27870, 28262, 28661, 29069, 29496, 29875,
    30311, 30728, 31136, 31478, 31957, 32367, 32803, 33203,
    33630, 34042, 34476, 34911, 35314, 35741, 36175, 36605,
    37035, 37459, 37905, 38332, 38766, 39182, 39648, 40068,
    40510, 40931, 41388, 41849, 42284, 42733, 43187, 43626,
    44084, 44526, 44991, 45404, 45888, 46322, 46796, 47254,
    47707, 48118, 48614, 49089, 49561, 49999, 50479, 50949,
    51395, 51867, 52340, 52814, 53282, 53746, 54226, 54702,
    55172, 55638, 56122, 56566, 57064, 57564, 58031, 58524,
    58996, 59485, 59966, 60458, 60950, 61374, 61919, 62396,
    62888, 63379, 63877, 64379, 64853, 65361, 65842, 66343,
    66853, 67308, 67839, 68342, 68832, 69317, 69842, 70338,
    70843, 71353, 71852, 72350, 72871, 73393, 73890, 74405,
    74914, 75429, 75950, 76394, 76972, 77468, 78007, 78501,
    79039, 79562, 80065, 80598, 81131, 81645, 82160, 82679,
    83215, 83742, 84263, 84789, 85315, 85844, 86377, 86902,
    87432, 87957, 88488, 89055, 89580, 90119, 90649, 91146,
    91725, 92261, 92797, 93330, 93875, 94409, 94955, 95484,
    95689, 95689, 95689, 95689, 95689, 95689, 95689, 95689,
];
pub const MONO_MIX_T_G: [u32; 256] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 153,
    325, 589, 846, 1138, 1468, 1804, 2146, 2534,
    2878, 3245, 3667, 4056, 4507, 4918, 5390, 5836,
    6296, 6746, 7236, 7733, 8226, 8702, 9213, 9712,
    10247, 10740, 11317, 11845, 12388, 12926, 13503, 14044,
    14623, 15143, 15775, 16363, 16956, 17533, 18129, 18751,
    19353, 19960, 20597, 21205, 21834, 22456, 23104, 23746,
    24371, 25023, 25683, 26323, 27022, 27682, 28345, 29024,
    29690, 30377, 31058, 31761, 32431, 33083, 33821, 34502,
    35233, 35921, 36649, 37367, 38093, 38817, 39547, 40268,
    41004, 41752, 42485, 43216, 43976, 44712, 45472, 46206,
    46977, 47710, 48504, 49269, 50027, 50786, 51574, 52368,
    53152, 53916, 54722, 55459, 56297, 57086, 57900, 58694,
    59493, 60319, 61109, 61941, 62741, 63562, 64361, 65190,
    66029, 66845, 67676, 68517, 69344, 70180, 71026, 71845,
    72702, 73564, 74399, 75239, 76100, 76964, 77815, 78681,
    79535, 80410, 81274, 82147, 83022, 83867, 84760, 85641,
    86521, 87413, 88298, 89170, 90072, 90956, 91854, 92746,
    93653, 94550, 95459, 96355, 97256, 98130, 99089, 99988,
    100906, 101824, 102741, 103679, 104598, 105512, 106450, 107401,
    108309, 109268, 110171, 111113, 112044, 112997, 113934, 114879,
    115836, 116766, 117724, 118644, 119633, 120581, 121544, 122506,
    123467, 124451, 125357, 126358, 127324, 128287, 129265, 130239,
    131230, 132210, 133183, 134137, 135150, 136142, 137109, 138083,
    139093, 140062, 141080, 142077, 143074, 144076, 145061, 146078,
    147071, 148068, 149094, 150066, 151108, 152133, 153132, 154133,
    155171, 156107, 157215, 158232, 159246, 160254, 161298, 162303,
    163364, 164396, 165427, 166440, 167507, 168526, 169590, 170624,
    171660, 172695, 173756, 174791, 175848, 176894, 177951, 178997,
    180033, 181067, 182175, 183234, 184283, 185313, 186429, 187477,
    187853, 187853, 187853, 187853, 187853, 187853, 187853, 187853,
];
pub const MONO_MIX_T_B: [u32; 256] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 52,
    72, 108, 164, 229, 283, 359, 420, 443,
    566, 635, 714, 780, 882, 961, 1048, 1130,
    1223, 1303, 1407, 1485, 1590, 1688, 1793, 1888,
    2003, 2098, 2210, 2249, 2410, 2529, 2625, 2709,
    2850, 2957, 3064, 3164, 3295, 3405, 3530, 3642,
    3767, 3864, 4010, 4114, 4239, 4367, 4495, 4618,
    4742, 4858, 4998, 5101, 5249, 5353, 5498, 5647,
    5774, 5886, 6034, 6187, 6284, 6411, 6577, 6709,
    6844, 6981, 7123, 7266, 7405, 7510, 7678, 7825,
    7975, 8100, 8256, 8418, 8553, 8698, 8841, 8958,
    9130, 9271, 9429, 9554, 9716, 9873, 10030, 10162,
    10321, 10455, 10640, 10789, 10941, 11099, 11253, 11400,
    11554, 11701, 11874, 12025, 12189, 12372, 12514, 12664,
    12823, 12979, 13133, 13314, 13480, 13621, 13796, 13955,
    14121, 14267, 14456, 14618, 14784, 14959, 15115, 15254,
    15450, 15623, 15795, 15961, 16119, 16295, 16469, 16618,
    16810, 16975, 17148, 17292, 17503, 17664, 17846, 18022,
    18198, 18363, 18547, 18707, 18884, 19071, 19259, 19415,
    19596, 19763, 19960, 20137, 20321, 20456, 20681, 20845,
    21030, 21111, 21414, 21575, 21758, 21928, 22132, 22263,
    22505, 22630, 22865, 23061, 23241, 23418, 23612, 23784,
    23979, 24141, 24355, 24557, 24735, 24885, 25107, 25286,
    25492, 25644, 25871, 26039, 26250, 26431, 26631, 26840,
    27015, 27199, 27414, 27605, 27789, 27979, 28169, 28353,
    28565, 28765, 28954, 29077, 29345, 29542, 29740, 29960,
    30150, 30339, 30518, 30714, 30929, 31128, 31339, 31535,
    31740, 31932, 32126, 32335, 32527, 32743, 32933, 33127,
    33340, 33544, 33747, 33956, 34147, 34335, 34551, 34777,
    34969, 35174, 35394, 35573, 35802, 35979, 36208, 36381,
    36489, 36489, 36489, 36489, 36489, 36489, 36489, 36489,
];
/// mixing-variant thresholds indexed by lighting rank 1..=64 (MONO_MIX_THR[0] unused)
pub const MONO_MIX_THR: [u32; 65] = [
    0, 3757, 8754, 13749, 18758, 23760, 28759, 33755,
    38757, 43758, 48760, 53760, 58768, 63757, 68769, 73768,
    78759, 83765, 88764, 93767, 98759, 103768, 108763, 113767,
    118765, 123765, 128770, 133766, 138771, 143762, 148774, 153767,
    158775, 163777, 168774, 173769, 178776, 183771, 188772, 193779,
    198777, 203779, 208775, 213773, 218777, 222525, 228776, 233779,
    238787, 242536, 248788, 253792, 258774, 262529, 268775, 273774,
    278781, 282546, 288772, 293774, 298784, 302534, 307528, 313743,
    318757,
];
/// lighting rank of each tile position mod 8 (row-major [y][x])
pub const MONO_RANK: [[u8; 8]; 8] = [
    [64, 32, 56, 24, 62, 30, 54, 22],
    [16, 48, 8, 40, 14, 46, 6, 38],
    [52, 20, 60, 28, 50, 18, 58, 26],
    [4, 36, 12, 44, 2, 34, 10, 42],
    [61, 29, 53, 21, 63, 31, 55, 23],
    [13, 45, 5, 37, 15, 47, 7, 39],
    [49, 17, 57, 25, 51, 19, 59, 27],
    [1, 33, 9, 41, 3, 35, 11, 43],
];

/// The mono ordered-dither test: the pixel lights tile position (tx, ty) when the sum of
/// the per-channel table entries reaches the position threshold. MEASURED extraction
/// (npatbits: exact on the measurement corpus); the luminance is NOT a simple formula —
/// the conversion is table-driven per channel (win32k halftone machinery).
fn mono_dither_lit(c: u32, tx: i32, ty: i32) -> bool {
    mono_dither_lit_conv(c, tx, ty, true)
}

/// MEASURED (ropscan 256/256 classified): the copy conversion (MONO_T_*) applies only
/// when the truth-table byte is exactly 0xf0 — the pattern-copy fast path that blits the
/// realized mono bitmap. Every other rop converts pattern colors through the mixing
/// conversion (MONO_MIX_T_*) — same lattice, thresholds half a step higher.
fn mono_dither_lit_conv(c: u32, tx: i32, ty: i32, copy: bool) -> bool {
    let [b, g, r, _] = c.to_le_bytes();
    let at = |t: &[u32; 256], c: u8| t.get(usize::from(c)).copied().unwrap_or(0);
    let (tr, tg, tb, thr) = if copy {
        (&MONO_T_R, &MONO_T_G, &MONO_T_B, &MONO_THR)
    } else {
        (&MONO_MIX_T_R, &MONO_MIX_T_G, &MONO_MIX_T_B, &MONO_MIX_THR)
    };
    let sum = at(tr, r).wrapping_add(at(tg, g)).wrapping_add(at(tb, b));
    let rank = MONO_RANK.get(lattice(ty, 8)).and_then(|row| row.get(lattice(tx, 8))).copied().unwrap_or(0);
    thr.get(usize::from(rank)).is_some_and(|&t| sum >= t)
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

pub fn hatch_foreground(style: i64, x: i32, y: i32, (ox, oy): (i32, i32)) -> bool {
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

/// a channel's level v of `top` as 0 to 255
fn level(v: u32, top: u32) -> u32 {
    v.wrapping_mul(255).div_euclid(top)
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
        8 => (0..256u32).map(|i| level(i >> 5 & 7, 7) << 16 | level(i >> 2 & 7, 7) << 8 | level(i & 3, 3)).collect(),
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
            8 => u32::from(r[x]),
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

    pub(super) fn color(&self, dest: &Surf, rgb: u32) -> Res<u32> {
        if let Some(table) = &self.0 {
            hit(clause::GDI_FMT_INVERSE);
            let [b, g, r, _] = rgb.to_le_bytes();
            let cell = super::gdiinvcmap::Cell::of(r >> 3, g >> 3, b >> 3);
            // (a cell the inverse table's builder never writes: Windows reads what that memory
            // held. FITTED: zero, as in the gradients — every hole read in the gdi goldens is
            // zero; the nonzero reads elsewhere are recycled pool memory)
            return match table.get(cell) {
                Some(v) => Ok(u32::from(v)),
                None => {
                    super::approx(open::GDI_GRAD_HOLE)?;
                    Ok(0)
                }
            };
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
                if t0 == "patblt" && sl.ext.map.world != super::gdixform::IDENTITY {
                    let (x, y, w, h) = (n(op, 2)? as i32, n(op, 3)? as i32, n(op, 4)? as i32, n(op, 5)? as i32);
                    // GDI.MAP.DRAW selects the measured branch by ROP and surface.
                    hit(clause::GDI_MAP_DRAW);
                    let Ok(rop) = u32::try_from(n(op, 6)?) else { return Err(Fail::Unmodeled(open::GDI_MAP_DRAW)) };
                    let invert = match rop {
                        0xf0_0021 => {
                            hit(clause::GDI_MAP_DRAWPTS);
                            None
                        }
                        rop @ (0x5a_0049 | 0x55_0009) if w > 0 && h > 0 && sl.s.bpp == 8 && matches!(sl.brush, Brush::Solid(_)) => {
                            hit(clause::GDI_MAP_PATINVERT);
                            Some(rop)
                        }
                        _ => return Err(Fail::Unmodeled(open::GDI_MAP_DRAW)),
                    };
                    // MEASURED (draw-4/37/40 and patrop-0..3): the 28.4 corners give the
                    // same path fill spans for PATCOPY, PATINVERT and DSTINVERT.
                    let m = &sl.ext.map;
                    let mut q = Vec::new();
                    let (right, bottom) = (x.wrapping_add(w), y.wrapping_add(h));
                    for c in [(x, y), (right, y), (right, bottom), (x, bottom)] {
                        let f = m.world_to_fix(c)?;
                        q.push((f.0 as i32, f.1 as i32));
                    }
                    let r = super::rgn::fix_polygon_pixels(&[q], false);
                    for (l, t, r, b) in r.rects() {
                        if let Some(rop) = invert {
                            // Each covered pixel sees the PatBlt ROP3 exactly once.
                            Self::paint(sl, (l, t, r.saturating_sub(l), b.saturating_sub(t)), None, rop, true)?;
                        } else {
                            sl.fill_shape(l, t, r, b)?;
                        }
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
                    i = i.wrapping_add(1);
                }
                let f565 = op.tok.get(i).is_some_and(|t| t == "565");
                if f565 {
                    i = i.wrapping_add(1);
                }
                // MEASURED (probe over bit counts 0..=33, widths -4..=16384, heights -4..=1024
                // and the 565 mask on every depth): the depth is exactly one of 1, 4, 8, 16, 24,
                // 32 — every other value 0..=33 fails with the last error untouched — the width
                // positive (0 and the negatives fail) and the height nonzero, the sign reaching
                // only the memory layout (negative heights create top-down, the validation
                // itself sign-independent). The 565 masks are accepted on 16 and 32 bpp — on 32
                // the pixels are 565 values in the low bytes of each four-byte cell (probe
                // m32-solid) — and fail on 24; on a paletted depth the executor's color-table
                // branch makes the token inert. MEASURED (probes dibedge/dibwrap/diberr): the
                // byte size stride x |height| — stride ceil(w x bpp / 32) x 4 — must stay below
                // 2^31, computed without overflow (products past 2^32 fail whatever they wrap
                // to); at exactly 2^31 the creation already fails. Below the bound the
                // allocation itself is the only limit, memory-bound and so environment-dependent
                // (16384 x 16384 creates fine). The failure in [2^31, 2^32) sets the last error
                // machine-dependent (8 on x86, 87 on x64 of windows-2025, 57 on some versions), past 2^32 it leaves the error untouched.
                hit(clause::GDI_DIB_PARAMS);
                if bpp == 2 {
                    hit(clause::GDI_DIB_TWOBIT);
                }
                if w < 1 || h == 0 || !matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32) || (f565 && bpp == 24) {
                    *slot = None;
                    out.push("dib failed 0".into());
                    return Ok(true);
                }
                let (Ok(width), Ok(depth)) = (u64::try_from(w), u64::try_from(bpp)) else { return Err(Fail::Bad) };
                // Saturation only affects sizes above both failure thresholds.
                let stride = width.saturating_mul(depth).div_ceil(32).saturating_mul(4);
                let size = stride.saturating_mul(h.unsigned_abs());
                if size >= 1 << 31 {
                    *slot = None;
                    let err = if size >= 1 << 32 { 0 } else if crate::model::arch() == 32 { 8 } else { 87 };
                    out.push(format!("dib failed {err}"));
                    return Ok(true);
                }
                let hmag = h.unsigned_abs() as i32;
                let topdown = if topdown { h > 0 } else { h < 0 };
                let f565 = f565 && bpp > 8;
                let mut pal = default_palette(bpp as u32);
                for (j, t) in op.tok[i..].iter().enumerate().take(pal.len()) {
                    pal[j] = color(t).ok_or(Fail::Bad)?;
                }
                // (a memory DC's defaults: black text, white background, opaque, the white stock brush)
                *slot = Some(Slot::new(Surf::new(w as i32, hmag, bpp as u32, f565, topdown, pal)));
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
    /// Except for the large true-color filters, expansion and same size replicate the center sample ((2i + 1) * sn - 1) / (2dn).
    #[allow(clippy::too_many_arguments)]
    fn stretch_halftone(&mut self, k: usize, x: i32, y: i32, w: i32, h: i32, ks: usize, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> Res<bool> {
        let dest = filled(&self.slots, k)?;
        let src = &filled(&self.slots, ks)?.s;
        // the measured pipeline: nonzero extents, the source rectangle anywhere.
        // any format pair filters in byte space: sources expand to bytes by the format's
        // rule (16 bpp by plain shifts, MEASURED ht16i), the output quantizes through the
        // biased 5 bit matrices of `halftone_destbytes` (MEASURED ht16j)
        if w == 0 || h == 0 || sw == 0 || sh == 0 {
            return Err(Fail::Unmodeled(open::GDI_STRETCH_HALFTONE_MISC));
        }
        if super::arch() == 32 && k != ks && rop == 0xcc0020 && dest.clip.is_none()
            && let Some(result) = partial_enlarge::transfer(src, (sx, sy, sw, sh), &dest.s, (x, y, w, h))
        {
            hit(clause::GDI_STRETCH_HALFTONE_PARTIAL);
            return match result {
                partial_enlarge::Result::Unchanged(success) => Ok(success),
                partial_enlarge::Result::Image(left, top, image) => {
                    let area = (left, top, image.w, image.h);
                    let temp = Slot::new(image);
                    Self::paint(filled_mut(&mut self.slots, k)?, area, Some((&temp, 0, 0)), rop, false)
                }
            };
        }
        // negprobe/gridprobe observed failure at sx + sw <= -3 for sx >= 0.
        // Test partial enlargement first: sx = 0, sw = -3, w = 4 can still
        // write the visible source pixel on a one-pixel target (#655).
        if sw < 0 && sx >= 0 && sx.wrapping_add(sw) <= -3 {
            return Ok(false);
        }
        if super::arch() == 32 && k != ks && rop == 0xcc0020
            && let Some((left, top, image)) = mono_stretch::transfer(src, (sx, sy, sw, sh), dest, (x, y, w, h))
        {
            let area = (left, top, image.w, image.h);
            let temp = Slot::new(image);
            return Self::paint(filled_mut(&mut self.slots, k)?, area, Some((&temp, 0, 0)), rop, false);
        }
        let small_reduction = super::arch() == 32
            && match (src.bpp, dest.s.bpp) {
                (16, 16 | 32) => true,
                (8, 8) => src.pal.len() == 256 && dest.s.pal.len() == 256,
                _ => false,
            }
            && rop.to_le_bytes()[2] == 0xcc
            && 0 < w && w < sw && sw <= 12 && 0 < h && h < sh && sh <= 12;
        // MEASURED (htneg probe): a negative extent mirrors its axis — the transfer is the
        // positive one of the normalized rectangles when the source and destination signs
        // agree, mirrored when they differ; negative rectangles shift by their size + 1
        let small_pair = match (src.bpp, dest.s.bpp) {
            (16, 16) => true,
            (8, 8) => src.pal.len() == 256 && dest.s.pal.len() == 256,
            (8, 16) => src.pal.len() == 256,
            _ => false,
        };
        let mixed_format = |s: &Surf| s.bpp == 32 || (s.bpp == 4 && s.pal.len() == 16);
        let reversed_row = super::arch() == 32 && k != ks && rop == 0xcc0020
            && src.bpp == 16 && dest.s.bpp == 16 && sh == 1 && (-12..=-2).contains(&sw)
            && w > 0 && w < sw.wrapping_neg() && (2..=12).contains(&h)
            && x >= 0 && y >= 0 && x < dest.s.w && y < dest.s.h;
        let word_rop = super::arch() == 32 && k != ks && matches!(rop, 0x42 | 0x660046)
            && src.bpp == 16 && dest.s.bpp == 16 && src.f565 == dest.s.f565
            && [w, h, sw, sh].iter().all(|n| (1..=12).contains(n));
        let indexed_pair = match (src.bpp, dest.s.bpp) {
            (8, 8) => src.pal.len() == 256 && dest.s.pal.len() == 256,
            (8, 16) => src.pal.len() == 256,
            (16, 8) => dest.s.pal.len() == 256,
            _ => false,
        };
        let small_mixed = super::arch() == 32
            && (indexed_pair || (mixed_format(src) && mixed_format(&dest.s)) || (src.bpp == 16 && matches!(dest.s.bpp, 16 | 24 | 32)))
            && rop.to_le_bytes()[2] == 0xcc && [sw, sh, w, h].iter().all(|n| (1..=12).contains(n))
            && ((w > sw && sh > h) || (h > sh && sw > w));
        let enlarge = w >= sw && h >= sh && (w > sw || h > sh);
        let small_packed = super::arch() == 32
            && rop.to_le_bytes()[2] == 0xcc && [sw, sh, w, h].iter().all(|n| (1..=12).contains(n))
            && match (src.bpp, dest.s.bpp) {
                (8, 4) => src.pal.len() == 256 && dest.s.pal.len() == 16 && enlarge,
                (4, _) if src.pal.len() != 16 => false,
                (4, 4) => dest.s.pal.len() == 16 && (enlarge || (w < sw && h < sh)),
                (4, 8) => dest.s.pal.len() == 256 && w <= sw && h <= sh && (w < sw || h < sh),
                (4, 16) => w <= sw && h <= sh && (w < sw || h < sh),
                (4, 24) => enlarge,
                _ => false,
            };
        let small = super::arch() == 32 && small_pair
            && rop.to_le_bytes()[2] == 0xcc && sw > 0 && sh > 0
            && w >= sw && h >= sh && (w > sw || h > sh) && w <= 12 && h <= 12;
        let (flipx, flipy) = ((w < 0) != (sw < 0), (h < 0) != (sh < 0));
        let (x, w) = if w < 0 { (x.wrapping_add(w).wrapping_add(1), w.wrapping_neg()) } else { (x, w) };
        let (y, h) = if h < 0 { (y.wrapping_add(h).wrapping_add(1), h.wrapping_neg()) } else { (y, h) };
        let (sx, sw) = if sw < 0 { (sx.wrapping_add(sw).wrapping_add(1), sw.wrapping_neg()) } else { (sx, sw) };
        let (sy, sh) = if sh < 0 { (sy.wrapping_add(sh).wrapping_add(1), sh.wrapping_neg()) } else { (sy, sh) };
        // MEASURED (flip vertical mapping probes): a mirrored transfer is the unflipped
        // pipeline's output sequence reversed — source reads are never index-reversed;
        // the flip reverses the weight arrays below instead (exact for replication, and
        // difference-symmetric for the unsharp neighborhoods)
        let sxq = |i: i32| sx.wrapping_add(i);
        let syq = |i: i32| sy.wrapping_add(i);
        let outside = sx < 0 || sy < 0 || sx.saturating_add(sw) > src.w || sy.saturating_add(sh) > src.h;
        let scales = large_double::Filter::new(sw, sh, w, h);
        let large = rop.to_le_bytes()[2] == 0xcc && sw > 0 && sh > 0
            && scales.is_some()
            && ((src.bpp == 32 && dest.s.bpp == 32)
                || (w <= sw.saturating_mul(8) && h <= sh.saturating_mul(8))
                || (super::arch() == 32 && matches!((src.bpp, dest.s.bpp), (16, 24 | 32) | (24 | 32, 16))
                    && (w == sw || h == sh) && w <= sw.saturating_mul(16) && h <= sh.saturating_mul(16)))
            && i64::from(sw).wrapping_mul(i64::from(sh)) > 2304
            && match src.bpp {
                1 => src.pal.len() == 2,
                4 => src.pal.len() == 16,
                8 => src.pal.len() == 256,
                16 => true,
                24 | 32 => !src.f565,
                _ => false,
            }
            && match dest.s.bpp {
                8 => dest.s.pal.len() == 256,
                16 => true,
                24 | 32 => !dest.s.f565,
                _ => false,
            }
            && !outside;
        let small_mixed = (small_mixed || reversed_row) && !outside;
        let indexed_mixed = dest.s.bpp == 32 && match src.bpp {
            1 => src.pal.len() == 2,
            4 => src.pal.len() == 16,
            8 => src.pal.len() == 256,
            _ => false,
        };
        let large_mixed = super::arch() == 32 && k != ks && !outside && !flipx && !flipy
            && (indexed_mixed || (src.bpp == 32 && matches!((dest.s.bpp, dest.s.pal.len()), (4, 16) | (8, 256)))
                || (matches!(src.bpp, 16 | 24 | 32) && matches!(dest.s.bpp, 16 | 24 | 32)))
            && rop == 0xcc0020
            && i64::from(sw).wrapping_mul(i64::from(sh)) > 2304
            && ((w > sw && sh > h) || (h > sh && sw > w));
        if outside || (!large && !large_mixed && !word_rop && !small && !small_reduction && !small_mixed && !small_packed && !matches!(src.bpp, 24 | 32)) {
            super::approx(open::GDI_STRETCH_HALFTONE_MISC)?;
        }
        hit(clause::GDI_STRETCH_HALFTONE);
        if large || rop.to_le_bytes()[2] != 0xcc {
            // MEASURED (ropmatrix probes): truth tables other than SRCCOPY's 0xcc bypass the
            // halftone filter entirely — each output pixel point-samples the source at the
            // output center floor((2i + 1) * sn / (2dn)) per axis, memory inside the bitmap
            // and zero outside it; a mirrored transfer reverses the output sequence
            let sample = |i: i32, sn: i32, dn: i32| -> i32 {
                // Large SRCCOPY replicates a left-hand sample on a tie.
                let center = i64::from(i).wrapping_mul(2).wrapping_add(1).wrapping_mul(i64::from(sn));
                i32::try_from(center.wrapping_sub(i64::from(large)).checked_div(i64::from(dn).wrapping_mul(2)).unwrap_or_default()).unwrap_or(0)
            };
            let packed = large && matches!(src.bpp, 1 | 4);
            let screen = (0, 0, dest.s.w, dest.s.h);
            let (left, top, right, bottom) = if packed {
                dest.clip.as_ref().map_or(screen, Rgn::bounds)
            } else {
                screen
            };
            let (vis_x, vis_y) = (x.max(0).max(left), y.max(0).max(top));
            let x1 = x.saturating_add(w).min(dest.s.w).min(right);
            let y1 = y.saturating_add(h).min(dest.s.h).min(bottom);
            if vis_x >= x1 || vis_y >= y1 {
                return Ok(true);
            }
            let (vw, vh) = (x1.wrapping_sub(vis_x), y1.wrapping_sub(vis_y));
            let checks = packed.then(|| {
                // Reflect at the sampled bounds of the visible output, even after clipping.
                let span = |lo: i32, count: i32, flip: bool, sn: i32, dn: i32| {
                    let first = if flip { dn.wrapping_sub(lo).wrapping_sub(count) } else { lo };
                    let last = first.wrapping_add(count).wrapping_sub(1);
                    let start = sample(first, sn, dn);
                    let end = sample(last, sn, dn).saturating_add(1);
                    (start, end)
                };
                let (l, r) = span(vis_x.wrapping_sub(x), vw, flipx, sw, w);
                let (t, b) = span(vis_y.wrapping_sub(y), vh, flipy, sh, h);
                large_double::Checkers::new(src, sx.wrapping_add(l)..sx.wrapping_add(r), sy.wrapping_add(t)..sy.wrapping_add(b))
            });
            let filter = (large && !packed).then_some(large_double::Source { image: src, x: sx, y: sy, width: sw, height: sh })
                .filter(large_double::Source::interpolates).zip(scales);
            // Quantize once, after filtering, at the absolute destination coordinate.
            let mut tmp = if large {
                Surf::new(vw, vh, dest.s.bpp, dest.s.f565, true, dest.s.pal.clone())
            } else {
                Surf::new(vw, vh, src.bpp, src.f565, true, src.pal.clone())
            };
            for py in vis_y..y1 {
                for px in vis_x..x1 {
                    let mut ti = px.wrapping_sub(x);
                    let mut tj = py.wrapping_sub(y);
                    if flipx {
                        ti = w.wrapping_sub(1).wrapping_sub(ti);
                    }
                    if flipy {
                        tj = h.wrapping_sub(1).wrapping_sub(tj);
                    }
                    let qx = sx.wrapping_add(sample(ti, sw, w));
                    let qy = sy.wrapping_add(sample(tj, sh, h));
                    let v = if let Some((source, axes)) = &filter {
                        source.pixel(ti, tj, axes)
                    } else if let Some(rect) = &checks {
                        rect.pixel(qx, qy).ok_or(Fail::Bad)?
                    } else if large {
                        large_double::color(src, qx, qy)
                    } else if qx >= 0 && qy >= 0 && qx < src.w && qy < src.h {
                        src.get(qx, qy)
                    } else {
                        0
                    };
                    let out = if large && matches!(dest.s.bpp, 8 | 16) {
                        let [b, g, r, _] = v.to_le_bytes();
                        halftone_destbytes(&dest.s, [b, g, r], px, py)
                    } else {
                        v
                    };
                    tmp.set(px.wrapping_sub(vis_x), py.wrapping_sub(vis_y), out);
                }
            }
            let temp = Slot::new(tmp);
            return Self::paint(filled_mut(&mut self.slots, k)?, (vis_x, vis_y, vw, vh), Some((&temp, 0, 0)), rop, false);
        }
        let mixed = (w > sw && sh > h) || (h > sh && sw > w);
        if mixed {
            let source_area = i64::from(sw).wrapping_mul(i64::from(sh));
            let sampling = if source_area > 2304 {
                if !large_mixed {
                    return Err(Fail::Unmodeled(open::GDI_STRETCH_HALFTONE_MISC));
                }
                large_mixed_sampling(large_double::Source { image: src, x: sx, y: sy, width: sw, height: sh }, w, h)
            } else {
                mixed_sampling(sw, sh, w, h)
            };
            let correct_source = small_mixed || source_area > 16384 || (large_mixed && matches!(src.bpp, 1 | 4));
            return self.stretch_halftone_mixed(k, x, y, w, h, ks, sx, sy, sw, sh, rop, flipx, flipy, correct_source, sampling);
        }
        let mut xw = halftone_axis(sw, w);
        let mut yw = halftone_axis(sh, h);
        if flipx {
            xw.reverse();
        }
        if flipy {
            yw.reverse();
        }
        // MEASURED (vertical row-tagged probes, oracle random-121 byte-exact): vertical
        // phantom rows drop out of the box weights and
        // the surviving entries renormalize proportionally — row-tagged probes show the
        // straddling output keeps the valid rows' undiluted values (y3 = 255 undiluted),
        // unlike the horizontal stream which dilutes (uniform probes: out1 = 16 there)
        if std::env::var("HALFVRENORM").unwrap_or_default() != "off" && sh > h {
            for ws in yw.iter_mut() {
                let total: i64 = ws.iter().map(|&(_, wv)| wv).sum();
                let valid: i64 = ws.iter().filter(|&&(ry, wv)| {
                    if wv <= 0 { return false; }
                    let yy = syq(ry);
                    yy >= 0 && yy < src.h
                }).map(|&(_, wv)| wv).sum();
                if valid > 0 && valid < total {
                    let mut acc = 0i64;
                    let nvalid = ws.iter().filter(|&&(ry, wv)| {
                        if wv <= 0 { return false; }
                        let yy = syq(ry);
                        yy >= 0 && yy < src.h
                    }).count();
                    let mut seen = 0usize;
                    for e in ws.iter_mut() {
                        let yy = syq(e.0);
                        if e.1 > 0 && yy >= 0 && yy < src.h {
                            seen = seen.wrapping_add(1);
                            let scaled = if seen == nvalid {
                                total.wrapping_sub(acc)
                            } else {
                                e.1.wrapping_mul(total).checked_div(valid).unwrap_or_default()
                            };
                            acc = acc.wrapping_add(scaled);
                            e.1 = scaled;
                        } else {
                            e.1 = 0;
                        }
                    }
                }
            }
        }
        // MEASURED (htexp probe): exact two-by-two checkers of the source are despeckled to
        // their means before any scaling — a 2x2 checker expanded 6x comes out a uniform
        // mean, not replicated samples
        let (swu, shu) = (usize::try_from(sw).unwrap_or_default(), usize::try_from(sh).unwrap_or_default());
        // EXPERIMENT (HALFOOB): the phantom-row replication rule of the vertical reducer
        let oobclamp = if sh > h && h > 0 {
            let mode = std::env::var("HALFOOBV").unwrap_or_default();
            let ratio = sh.wrapping_add(h).wrapping_sub(1).wrapping_div(h);
            let fratio = if h > 0 { sh.wrapping_div(h) } else { 0 };
            // MEASURED: replication fires only for ratios of at least two rows per pixel
            // (random-219 at ratio 1.2 shows none); one full box group must fit the bitmap
            let r = match mode.as_str() {
                "floor" => fratio.max(1),
                _ => ratio,
            };
            let gate = match mode.as_str() {
                "floor" => sh > h,
                _ => sh >= h.wrapping_mul(2),
            };
            if mode == "fullz" {
                if src.h > sy && src.h.wrapping_sub(sy) < sh && sh.wrapping_mul(4) >= h.wrapping_mul(5) {
                    sy.wrapping_add(sh)
                } else { 0 }
            } else if mode == "group" {
                // EXPERIMENT: replication covers exactly the phantom rows of the first
                // box-filter group containing any phantom row (matrix probes: deeper
                // groups read zero); group edges in read coordinates
                let pos = src.h.wrapping_sub(sy);
                if pos > 0 && pos < sh && sh.wrapping_mul(4) >= h.wrapping_mul(5) {
                    let j = i64::from(pos).wrapping_mul(i64::from(h)).wrapping_div(i64::from(sh));
                    let endread = (j.wrapping_add(1)).wrapping_mul(i64::from(sh)).wrapping_add(i64::from(h).wrapping_sub(1)).wrapping_div(i64::from(h));
                    sy.wrapping_add(i32::try_from(endread).unwrap_or(0))
                } else { 0 }
            } else if mode.is_empty() || mode == "fullz" {
                if src.h > sy && src.h.wrapping_sub(sy) < sh && sh.wrapping_mul(4) >= h.wrapping_mul(5) {
                    sy.wrapping_add(sh)
                } else { 0 }
            } else if src.h >= r && gate { src.h.wrapping_add(r) } else { 0 }
        } else {
            0
        };
        let mut rect = vec![[0u8; 3]; swu.wrapping_mul(shu)];
        for ry in 0..shu {
            for rx in 0..swu {
                if let Some(p) = rect.get_mut(ry.wrapping_mul(swu).wrapping_add(rx)) {
                    *p = halftone_srcbytes_clamp(src, sxq(i32::try_from(rx).unwrap_or_default()), syq(i32::try_from(ry).unwrap_or_default()), oobclamp);
                }
            }
        }
        let pre_despeckle = rect.clone();
        if small_reduction || small_packed {
            let mild = |s: i32, d: i32| s.wrapping_mul(2) < d.wrapping_mul(3).wrapping_add(2);
            if mild(sw, w) && mild(sh, h) {
                // This buffer is BGR. Select the diagonal by 4R + 8G + B.
                despeckle_channels(&mut rect, swu, shu, [1, 8, 4]);
            }
        } else if small {
            despeckle_channels(&mut rect, swu, shu, [1, 8, 4]);
        } else {
            halftone_despeckle(&mut rect, swu, shu);
        }
        // MEASURED (vprobe/hoprobe corpora — 159/160 train, 99/100 holdout exact): a
        // mono-to-mono 1:1 transfer quantizes the despeckled bytes straight into bits.
        // Positions the despeckle left alone compare the plain luminance sum; positions
        // it changed ink only against thresholds a byte-dependent margin above the byte
        // (the gap law — despeckle midpoints are effectively lighter than their byte)
        if src.bpp == 1 && dest.s.bpp == 1 && sw == w && sh == h {
            let dpal = dest.s.pal.clone();
            let mut tmp = Surf::new(w, h, 1, false, true, dpal);
            for ry in 0..shu {
                for rx in 0..swu {
                    let pos = ry.wrapping_mul(swu).wrapping_add(rx);
                    let pb = rect.get(pos).copied().unwrap_or([0; 3]);
                    let orig = pre_despeckle.get(pos).copied().unwrap_or([0; 3]);
                    let (dx, dy) = (x.wrapping_add(i32::try_from(rx).unwrap_or_default()), y.wrapping_add(i32::try_from(ry).unwrap_or_default()));
                    let lit = mono_lit(pb, orig, mono_threshold(i64::from(dx), i64::from(dy)));
                    tmp.set(dx.wrapping_sub(x), dy.wrapping_sub(y), u32::from(lit));
                }
            }
            let temp = Slot::new(tmp);
            return Self::paint(filled_mut(&mut self.slots, k)?, (x, y, w, h), Some((&temp, 0, 0)), rop, false);
        }
        let read = |rx: i32, ry: i32| -> [u8; 3] {
            if rx >= 0 && ry >= 0 && usize::try_from(rx).map(|u| u < swu).unwrap_or(false) && usize::try_from(ry).map(|u| u < shu).unwrap_or(false) {
                rect.get(usize::try_from(ry).unwrap_or_default().wrapping_mul(swu).wrapping_add(usize::try_from(rx).unwrap_or_default())).copied().unwrap_or([0; 3])
            } else {
                [0; 3]
            }
        };
        let (sx_shrinks, sy_shrinks) = (sw > w, sh > h);
        // MEASURED (straddle impulse decomposition): when the horizontal pixel stream
        // terminates at the bitmap edge the straddled output is flushed without a right
        // neighbor — outputs whose footprint holds no in-bounds coverage are zero-written
        // and drop out of the unsharp neighborhood entirely (oracle 95 = 0.5 - (0.5-1)/4)
        let xvalid: Vec<bool> = if sx_shrinks {
            (0..usize::try_from(w).unwrap_or_default()).map(|ox| xw.get(ox).map(|ws| ws.iter().any(|&(rx, wv)| {
                if wv <= 0 { return false; }
                let xx = sxq(rx);
                xx >= 0 && xx < src.w
            })).unwrap_or(false)).collect()
        } else {
            vec![true; usize::try_from(w).unwrap_or_default()]
        };
        // the vertical stream terminates at the bitmap edge the same way (uniform-response
        // probes: the last partially-valid row flushes (5A - L)/4 exactly)
        let yvalid: Vec<bool> = if sy_shrinks {
            (0..usize::try_from(h).unwrap_or_default()).map(|oy| yw.get(oy).map(|ws| ws.iter().any(|&(ry, wv)| {
                if wv <= 0 { return false; }
                let yy = syq(ry);
                yy >= 0 && yy < src.h
            })).unwrap_or(false)).collect()
        } else {
            vec![true; usize::try_from(h).unwrap_or_default()]
        };
        // MEASURED (stretch golden ht-random-*): byte 3 of 32 bpp comes out zero, not filtered
        let bytes = 3usize;
        let wi = usize::try_from(w).unwrap_or_default();
        let hi = usize::try_from(h).unwrap_or_default();
        let (dbpp, df565, dpal) = (dest.s.bpp, dest.s.f565, dest.s.pal.clone());
        let mut tmp = Surf::new(w, h, dbpp, df565, true, dpal);
        let px = |v: [u8; 3], c: usize| i64::from(v.get(c).copied().unwrap_or(0));
        if sx_shrinks && sy_shrinks {
            // MEASURED (2D random-content oracle probes 100/100 + 81/81 + 98/100 byte-exact,
            // ShrinkDIB_CY_SrkCX's streaming structure): when both axes shrink the x pass is a
            // pure box filter along each source row, rounded to bytes NEAREST with no sharpening
            // inline; the y pass accumulates those bytes at Q scale; the unsharp correction
            // rides once on the accumulated values as a symmetric 2d four-neighbor kernel at an
            // eighth of the quantum per neighbor (shift 3), floored at the final shift
            let shi = usize::try_from(sh).unwrap_or_default();
            let mut inter = vec![vec![[0u8; 4]; wi]; shi];
            for (j, irow) in inter.iter_mut().enumerate() {
                for (ox, out) in irow.iter_mut().enumerate() {
                    let mut acc = [0i64; 4];
                    if let Some(ws) = xw.get(ox) {
                        for &(rx, wxv) in ws {
                            let v = read(rx, i32::try_from(j).unwrap_or_default());
                            for (c, a) in acc.iter_mut().enumerate().take(bytes) {
                                *a = a.wrapping_add(px(v, c).wrapping_mul(wxv));
                            }
                        }
                    }
                    for (c, ob) in out.iter_mut().enumerate().take(bytes) {
                        *ob = u8::try_from((acc.get(c).copied().unwrap_or(0).wrapping_add(1 << 12) >> 13).clamp(0, 255)).unwrap_or_default();
                    }
                }
            }
            let mut acc2 = vec![vec![[0i64; 4]; wi]; hi];
            for (oy, arow) in acc2.iter_mut().enumerate() {
                for (ox, ab) in arow.iter_mut().enumerate() {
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
                    *ab = acc;
                }
            }
            let cell = |xx: usize, yy: usize, c: usize| acc2.get(yy).and_then(|r| r.get(xx)).and_then(|p| p.get(c)).copied().unwrap_or(0);
            let fullz = !matches!(std::env::var("HALFOOBV").unwrap_or_default().as_str(), "off" | "floor" | "group");
            for oy in 0..hi {
                // EXPERIMENT (fullz): output rows whose vertical footprint lies entirely
                // beyond the source bitmap write black — oracle random-101's deep row is
                // zero despite replication feeding its in-bounds neighbor
                let alloob = fullz && yw.get(oy).map(|ws| !ws.is_empty() && ws.iter().all(|&(ry, wv)| wv == 0 || syq(ry) >= src.h)).unwrap_or(false);
                for ox in 0..wi {
                    let mut outb = [0u8; 4];
                    for c in 0..bytes {
                        // Keep all eighths until the neighbors have been summed.
                        let center = cell(ox, oy, c);
                        let mut v = center << 3;
                        for nb in [ox.wrapping_sub(1), ox.saturating_add(1)] {
                            if (nb != ox.wrapping_sub(1) || ox > 0) && nb < wi && xvalid.get(nb).copied().unwrap_or(false) {
                                v = v.wrapping_add(center.wrapping_sub(cell(nb, oy, c)));
                            }
                        }
                        for nb in [oy.wrapping_sub(1), oy.saturating_add(1)] {
                            if (nb != oy.wrapping_sub(1) || oy > 0) && nb < hi && yvalid.get(nb).copied().unwrap_or(false) {
                                v = v.wrapping_add(center.wrapping_sub(cell(ox, nb, c)));
                            }
                        }
                        if alloob {
                            v = 0;
                        }
                        if let Some(ob) = outb.get_mut(c) {
                            *ob = u8::try_from((v >> 16).clamp(0, 255)).unwrap_or_default();
                        }
                    }
                    tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), halftone_destbytes_ms(&tmp, [outb[0], outb[1], outb[2]], x.wrapping_add(i32::try_from(ox).unwrap_or_default()), y.wrapping_add(i32::try_from(oy).unwrap_or_default()), src.bpp == 1));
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
                                let v = read(rx, ry);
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
                                if (nb != ox.wrapping_sub(1) || ox > 0) && nb < wi && xvalid.get(nb).copied().unwrap_or(false) {
                                    v = v.wrapping_add(cell(ox, oy, c).wrapping_sub(cell(nb, oy, c)) >> shift);
                                }
                            }
                        }
                        if sx_shrinks && !xvalid.get(ox).copied().unwrap_or(false) {
                            v = 0;
                        }
                        if sy_shrinks {
                            for nb in [oy.wrapping_sub(1), oy.saturating_add(1)] {
                                if (nb != oy.wrapping_sub(1) || oy > 0) && nb < hi && yvalid.get(nb).copied().unwrap_or(false) {
                                    v = v.wrapping_add(cell(ox, oy, c).wrapping_sub(cell(ox, nb, c)) >> shift);
                                }
                            }
                        }
                        if sy_shrinks && !yvalid.get(oy).copied().unwrap_or(false) {
                            v = 0;
                        }
                        if let Some(ob) = outb.get_mut(c) {
                            *ob = u8::try_from((v >> 26).clamp(0, 255)).unwrap_or_default();
                        }
                    }
                    tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), halftone_destbytes_ms(&tmp, [outb[0], outb[1], outb[2]], x.wrapping_add(i32::try_from(ox).unwrap_or_default()), y.wrapping_add(i32::try_from(oy).unwrap_or_default()), src.bpp == 1));
                }
            }
        }
        // MEASURED (4bpp phantom bright-lane probes): on a 4bpp destination the first
        // out-of-bitmap column right of a single in-bounds window column inverse-quantizes
        // as white — stable, content-independent, truecolor formats write the zero lane
        if dest.s.bpp == 4 && w == sw && !flipx {
            let nvalid = (0..sw).filter(|&rx| {
                let xx = sxq(rx);
                xx >= 0 && xx < src.w
            }).count();
            let edgevalid = sxq(sw.wrapping_sub(1)).wrapping_add(1) == src.w || (0..sw).any(|rx| sxq(rx) == src.w.wrapping_sub(1));
            if nvalid == 1 && edgevalid {
                for ox in 0..wi {
                    let o32 = i32::try_from(ox).unwrap_or_default();
                    if sxq(o32) == src.w {
                        for oy in 0..hi {
                            let y32 = i32::try_from(oy).unwrap_or_default();
                            let white = halftone_destbytes_ms(&tmp, [255, 255, 255], x.wrapping_add(o32), y.wrapping_add(y32), false);
                            tmp.set(o32, y32, white);
                        }
                    }
                }
            }
        }
        let temp = Slot::new(tmp);
        // MEASURED (dest-prefill probes, random-54's oracle byte-exact): on an axis the
        // transfer does not scale, output positions whose source column or row falls
        // outside the bitmap are never written at all — the write rectangle clips to
        // the in-bounds portion (a scaled axis instead filters the overrun as zeros)
        let (mut px, mut py, mut pw, mut ph) = (x, y, w, h);
        let (mut ox0, mut oy0) = (0i32, 0i32);
        // MEASURED (prefill probes): the clip fires on 16bpp and 8bpp destinations —
        // 32bpp and 4bpp write the overrun positions as zeros instead, and the vertical
        // axis never clips (random-190's oracle zeros are written, not preserved noise)
        let clips = match std::env::var("HALFCLIP").as_deref() {
            Ok("4") => matches!(dest.s.bpp, 16 | 8 | 4),
            Ok("all") => dest.s.bpp != 32,
            _ => matches!(dest.s.bpp, 16 | 8),
        };
        if clips && w == sw {
            let lo = sx.wrapping_neg().max(0);
            let hi = src.w.wrapping_sub(sx).min(w);
            if hi > lo {
                px = x.wrapping_add(lo);
                pw = hi.wrapping_sub(lo);
                ox0 = lo;
            } else {
                pw = 0;
            }
        }
        if pw <= 0 || ph <= 0 {
            hit(clause::GDI_STRETCH_HALFTONE);
            return Ok(true);
        }
        Self::paint(filled_mut(&mut self.slots, k)?, (px, py, pw, ph), Some((&temp, ox0, oy0)), rop, false)
    }

    /// HALFTONE's mixed enlarge-and-reduce stretch (MEASURED on the impulse probes of issue
    /// #655, the engine selection after ChristopherVR/emf-converter's native sweeps): steep reductions
    /// reduce the shrinking axis with the quantum shares first, keeping the fractions, sharpen
    /// each axis at the sampled resolution (the reduced one first, each pass clamping to bytes)
    /// and only then enlarge — an exact 2x by linear interpolation, any other ratio by the
    /// kernel FIR of `halftone_enlarge_axis`. A mild reduction (no axis halved or capped while
    /// the area shrinks) despeckles exact checkerboards of the source first; milder still, the
    /// engine picks single source pixels (the one at the footprint's right edge on the
    /// shrinking axis).
    #[allow(clippy::too_many_arguments)]
    fn stretch_halftone_mixed(&mut self, k: usize, x: i32, y: i32, w: i32, h: i32, ks: usize, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32, flipx: bool, flipy: bool, correct_source: bool, sampling: MixedSampling) -> Res<bool> {
        let dest = filled(&self.slots, k)?;
        let src = &filled(&self.slots, ks)?.s;
        // MEASURED (mixed flip probes): mirrored mixed transfers are the unflipped output
        // sequence reversed, byte-exact — reads stay unflipped, the output-side indices flip
        let sxq = |i: i32| sx.wrapping_add(i);
        let syq = |i: i32| sy.wrapping_add(i);
        let bytes = 3usize;
        let (dest_bpp, dest_f565, dest_pal) = (dest.s.bpp, dest.s.f565, dest.s.pal.clone());
        let mut tmp = Surf::new(w, h, dest_bpp, dest_f565, true, dest_pal);
        let wi = usize::try_from(w).unwrap_or_default();
        let hi = usize::try_from(h).unwrap_or_default();
        if sampling == MixedSampling::Point {
            let mut corrected = Vec::new();
            if correct_source {
                for row in 0..sh {
                    for col in 0..sw {
                        corrected.push(halftone_srcbytes(src, sxq(col), syq(row)));
                    }
                }
                // The BGR buffer has to select the brighter diagonal by 4R + 8G + B.
                despeckle_channels(&mut corrected, usize::try_from(sw).unwrap_or_default(), usize::try_from(sh).unwrap_or_default(), [1, 8, 4]);
            }
            // the mild case: single source pixels — the shrinking axis takes the last source
            // centre before the footprint's right edge, the growing one the centre sample.
            // MEASURED (mixed prefill probes): on 1/8/16 bpp destinations an output whose
            // shrinking-axis point sample lands outside the bitmap is never written — the
            // touched rows or columns keep the destination's original bytes; 4/24/32 bpp
            // write them with the phantom read as zero instead
            let suppress = matches!(dest.s.bpp, 1 | 8 | 16);
            let (mut vox0, mut vox1, mut voy0, mut voy1) = (0i32, w, 0i32, h);
            for oy in 0..hi {
                for ox in 0..wi {
                    let o32 = |v: usize| i32::try_from(v).unwrap_or_default();
                    let cx = if flipx { wi.wrapping_sub(1).wrapping_sub(ox) } else { ox };
                    let cy = if flipy { hi.wrapping_sub(1).wrapping_sub(oy) } else { oy };
                    let xi = if w > sw {
                        o32(cx).wrapping_mul(2).wrapping_add(1).wrapping_mul(sw).wrapping_sub(1).checked_div(w.wrapping_mul(2)).unwrap_or_default()
                    } else {
                        (o32(cx).wrapping_add(1).wrapping_mul(2).wrapping_mul(sw).wrapping_sub(w)).checked_div(w.wrapping_mul(2)).unwrap_or_default()
                    };
                    let yi = if h > sh {
                        o32(cy).wrapping_mul(2).wrapping_add(1).wrapping_mul(sh).wrapping_sub(1).checked_div(h.wrapping_mul(2)).unwrap_or_default()
                    } else {
                        (o32(cy).wrapping_add(1).wrapping_mul(2).wrapping_mul(sh).wrapping_sub(h)).checked_div(h.wrapping_mul(2)).unwrap_or_default()
                    };
                    if suppress {
                        let xok = if w < sw { sxq(xi) >= 0 && sxq(xi) < src.w } else { true };
                        let yok = if h < sh { syq(yi) >= 0 && syq(yi) < src.h } else { true };
                        if !xok || !yok {
                            continue;
                        }
                    }
                    let rx = xi.clamp(0, sw.wrapping_sub(1));
                    let ry = yi.clamp(0, sh.wrapping_sub(1));
                    let pos = usize::try_from(ry.wrapping_mul(sw).wrapping_add(rx)).unwrap_or_default();
                    let sb = corrected.get(pos).copied().unwrap_or_else(|| halftone_srcbytes(src, sxq(rx), syq(ry)));
                    tmp.set(o32(ox), o32(oy), halftone_destbytes_ms(&tmp, sb, x.wrapping_add(o32(ox)), y.wrapping_add(o32(oy)), src.bpp == 1));
                }
            }
            if suppress {
                // the suppressed positions form contiguous runs at the transfer's edges —
                // narrowing the write rectangle reproduces them exactly
                let xvalid: Vec<bool> = (0..wi).map(|ox| {
                    let o32 = |v: usize| i32::try_from(v).unwrap_or_default();
                    let cx = if flipx { wi.wrapping_sub(1).wrapping_sub(ox) } else { ox };
                    let xi = if w > sw {
                        o32(cx).wrapping_mul(2).wrapping_add(1).wrapping_mul(sw).wrapping_sub(1).checked_div(w.wrapping_mul(2)).unwrap_or_default()
                    } else {
                        (o32(cx).wrapping_add(1).wrapping_mul(2).wrapping_mul(sw).wrapping_sub(w)).checked_div(w.wrapping_mul(2)).unwrap_or_default()
                    };
                    if w < sw { sxq(xi) >= 0 && sxq(xi) < src.w } else { true }
                }).collect();
                let yvalid: Vec<bool> = (0..hi).map(|oy| {
                    let o32 = |v: usize| i32::try_from(v).unwrap_or_default();
                    let cy = if flipy { hi.wrapping_sub(1).wrapping_sub(oy) } else { oy };
                    let yi = if h > sh {
                        o32(cy).wrapping_mul(2).wrapping_add(1).wrapping_mul(sh).wrapping_sub(1).checked_div(h.wrapping_mul(2)).unwrap_or_default()
                    } else {
                        (o32(cy).wrapping_add(1).wrapping_mul(2).wrapping_mul(sh).wrapping_sub(h)).checked_div(h.wrapping_mul(2)).unwrap_or_default()
                    };
                    if h < sh { syq(yi) >= 0 && syq(yi) < src.h } else { true }
                }).collect();
                let span = |v: &[bool], n: i32| -> (i32, i32) {
                    let f = v.iter().position(|&b| b).map(|i| i32::try_from(i).unwrap_or_default());
                    let l = v.iter().rposition(|&b| b).map(|i| i32::try_from(i).unwrap_or_default().wrapping_add(1));
                    (f.unwrap_or(0), l.unwrap_or(0).min(n))
                };
                let (x0, x1) = span(&xvalid, w);
                let (y0, y1) = span(&yvalid, h);
                if w < sw {
                    vox0 = x0;
                    vox1 = x1;
                }
                if h < sh {
                    voy0 = y0;
                    voy1 = y1;
                }
            }
            let temp = Slot::new(tmp);
            let (pw, ph) = (vox1.wrapping_sub(vox0), voy1.wrapping_sub(voy0));
            if pw <= 0 || ph <= 0 {
                hit(clause::GDI_STRETCH_HALFTONE);
                return Ok(true);
            }
            return Self::paint(filled_mut(&mut self.slots, k)?, (x.wrapping_add(vox0), y.wrapping_add(voy0), pw, ph), Some((&temp, vox0, voy0)), rop, false);
        }
        let (sample_w, sample_h) = (sw.min(w), sh.min(h));
        let xw = halftone_axis(sw, sample_w);
        let yw = halftone_axis(sh, sample_h);
        let swi = usize::try_from(sample_w).unwrap_or_default();
        let shi = usize::try_from(sample_h).unwrap_or_default();
        // MEASURED (mixed prefill probes): on 1/8/16 bpp destinations an output of the
        // shrinking axis whose box footprint reaches outside the bitmap is never written —
        // the run of touched rows or columns simply stays the destination's original bytes;
        // 4/24/32 bpp write those positions with the phantom read as zero instead
        let suppress = matches!(dest.s.bpp, 1 | 8 | 16);
        let footprint_valid = |ws: &Vec<(i32, i64)>, sq: &dyn Fn(i32) -> i32, dim: i32| {
            ws.iter().all(|&(r, wv)| {
                if wv <= 0 {
                    return true;
                }
                let q = sq(r);
                q >= 0 && q < dim
            })
        };
        let xwrite: Vec<bool> = if suppress && sw > sample_w {
            (0..swi).map(|i| xw.get(i).map(|ws| footprint_valid(ws, &sxq, src.w)).unwrap_or(false)).collect()
        } else {
            vec![true; swi]
        };
        let ywrite: Vec<bool> = if suppress && sh > sample_h {
            (0..shi).map(|i| yw.get(i).map(|ws| footprint_valid(ws, &syq, src.h)).unwrap_or(false)).collect()
        } else {
            vec![true; shi]
        };
        // the source rectangle copied to memory-order channel triples: the mild native case
        // (no axis halved or capped while the area shrinks) despeckles exact checkers first
        let (swu, shu) = (usize::try_from(sw).unwrap_or_default(), usize::try_from(sh).unwrap_or_default());
        let oobclamp = if (sh > h && h > 0) || (sw > w && src.h > sy && src.h.wrapping_sub(sy) < sh) {
            let mode = std::env::var("HALFOOBV").unwrap_or_default();
            let ratio = sh.wrapping_add(h).wrapping_sub(1).wrapping_div(h);
            let fratio = if h > 0 { sh.wrapping_div(h) } else { 0 };
            // MEASURED: replication fires only for ratios of at least two rows per pixel
            // (random-219 at ratio 1.2 shows none); one full box group must fit the bitmap
            let r = match mode.as_str() {
                "floor" => fratio.max(1),
                _ => ratio,
            };
            let gate = match mode.as_str() {
                "floor" => sh > h,
                _ => sh >= h.wrapping_mul(2),
            };
            if mode == "fullz" {
                if src.h > sy && src.h.wrapping_sub(sy) < sh && sh.wrapping_mul(4) >= h.wrapping_mul(5) {
                    sy.wrapping_add(sh)
                } else { 0 }
            } else if mode == "group" {
                // EXPERIMENT: replication covers exactly the phantom rows of the first
                // box-filter group containing any phantom row (matrix probes: deeper
                // groups read zero); group edges in read coordinates
                let pos = src.h.wrapping_sub(sy);
                if pos > 0 && pos < sh && sh.wrapping_mul(4) >= h.wrapping_mul(5) {
                    let j = i64::from(pos).wrapping_mul(i64::from(h)).wrapping_div(i64::from(sh));
                    let endread = (j.wrapping_add(1)).wrapping_mul(i64::from(sh)).wrapping_add(i64::from(h).wrapping_sub(1)).wrapping_div(i64::from(h));
                    sy.wrapping_add(i32::try_from(endread).unwrap_or(0))
                } else { 0 }
            } else if mode.is_empty() || mode == "fullz" {
                let vreduce = sh.wrapping_mul(4) >= h.wrapping_mul(5);
                if src.h > sy && src.h.wrapping_sub(sy) < sh && (vreduce || sw > w) {
                    sy.wrapping_add(sh)
                } else { 0 }
            } else if src.h >= r && gate { src.h.wrapping_add(r) } else { 0 }
        } else {
            0
        };
        let mut rect = vec![[0u8; 3]; swu.wrapping_mul(shu)];
        let hxedge = std::env::var("HALFMIXX").unwrap_or_default() == "edge";
        for ry in 0..shu {
            for rx in 0..swu {
                let mut xq = sxq(i32::try_from(rx).unwrap_or_default());
                if hxedge && w > sw && xq >= src.w && xq.wrapping_sub(src.w) < 16 {
                    xq = src.w.wrapping_sub(1);

                }
                let v = halftone_srcbytes_clamp(src, xq, syq(i32::try_from(ry).unwrap_or_default()), oobclamp);
                if let Some(p) = rect.get_mut(ry.wrapping_mul(swu).wrapping_add(rx)) {
                    *p = [v.first().copied().unwrap_or(0), v.get(1).copied().unwrap_or(0), v.get(2).copied().unwrap_or(0)];
                }
            }
        }
        if sampling == MixedSampling::FilterAfterDespeckle {
            if correct_source {
                despeckle_channels(&mut rect, swu, shu, [1, 8, 4]);
            } else {
                halftone_despeckle(&mut rect, swu, shu);
            }
        }
        // the reduction at Q^2 = 2^26 scale: each axis's shares sum to exactly 8192
        let mut frac = vec![vec![[0i64; 4]; swi]; shi];
        for (oy, row) in frac.iter_mut().enumerate() {
            for (ox, bx) in row.iter_mut().enumerate() {
                let mut acc = [0i64; 4];
                if let (Some(ys), Some(xs)) = (yw.get(oy), xw.get(ox)) {
                    for &(ry, wyv) in ys {
                        for &(rx, wxv) in xs {
                            let empty = [0u8; 3];
                            let v = rect.get(usize::try_from(ry).unwrap_or_default().wrapping_mul(swu).wrapping_add(usize::try_from(rx).unwrap_or_default())).unwrap_or(&empty);
                            for (c, a) in acc.iter_mut().enumerate().take(bytes) {
                                *a = a.wrapping_add(i64::from(v.get(c).copied().unwrap_or(0)).wrapping_mul(wxv).wrapping_mul(wyv));
                            }
                        }
                    }
                }
                *bx = acc;
            }
        }
        // sharpen the reduced axis first, then the other, each pass clamping to bytes — the
        // first pass reads the fractions: floor((6V - L - R) / 4Q^2) is a shift at 2^28
        let reduce_horizontal = w < sw;
        let mut img = frac;
        for horizontal in [reduce_horizontal, !reduce_horizontal] {
            let mut out = vec![vec![[0u8; 4]; swi]; shi];
            let cell = |xx: usize, yy: usize, c: usize| img.get(yy).and_then(|r| r.get(xx)).and_then(|p| p.get(c)).copied().unwrap_or(0);
            for (oy, row) in out.iter_mut().enumerate() {
                for (ox, ob) in row.iter_mut().enumerate() {
                    for (c, byte) in ob.iter_mut().enumerate().take(bytes) {
                        let (xxm, xxm2) = (ox.saturating_sub(1), ox.wrapping_add(1).min(swi.saturating_sub(1)));
                        let (yym, yym2) = (oy.saturating_sub(1), oy.wrapping_add(1).min(shi.saturating_sub(1)));
                        let (xl, xr) = if horizontal { (xxm, xxm2) } else { (ox, ox) };
                        let (yt, yb) = if horizontal { (oy, oy) } else { (yym, yym2) };
                        let (v, l, r) = (cell(ox, oy, c), cell(xl, yt, c), cell(xr, yb, c));
                        *byte = u8::try_from((v.wrapping_mul(6).wrapping_sub(l).wrapping_sub(r) >> 28).clamp(0, 255)).unwrap_or_default();
                    }
                }
            }
            // the next pass reads those bytes: scaling them back to Q^2 keeps the one shift
            // formula exact, since floor((6v - l - r) / 4) = v + floor((2v - l - r) / 4) for
            // a whole-byte v
            img = out.iter().map(|r| r.iter().map(|p| p.map(|b| i64::from(b).wrapping_mul(HALFTONE_Q.wrapping_mul(HALFTONE_Q)))).collect()).collect();
        }
        // The fitted x86 4 bpp path keeps the edge for sharpening the
        // last partial box. Entire boxes below it produce black before
        // horizontal expansion (stretch-32 random-70, issue #655).
        if super::arch() == 32 && src.bpp == 4 && dest.s.bpp == 4
            && sh > h && (0..src.h).contains(&sy) && sy.saturating_add(sh) > src.h
        {
            for (row, taps) in img.iter_mut().zip(&yw) {
                if taps.iter().all(|&(ry, weight)| weight == 0 || syq(ry) >= src.h) {
                    row.fill([0; 4]);
                }
            }
        }
        // enlarge: a single 2D sum over both axes' taps at Q^2 scale, rounded half up at the end
        // (a mirrored transfer reverses the output sequence — the taps, not the reads)
        let taps = |n, m| {
            if swu.wrapping_mul(shu) > 2304 && n != m {
                large_double::mixed_taps(n, m).ok_or(Fail::Unmodeled(open::GDI_STRETCH_HALFTONE_MISC))
            } else {
                Ok(halftone_enlarge_axis(n, m))
            }
        };
        let mut xt = taps(sample_w, w)?;
        let mut yt = taps(sample_h, h)?;
        if flipx {
            xt.reverse();
        }
        if flipy {
            yt.reverse();
        }
        // the sharpened bytes, back at byte scale from the Q^2 the passes carry
        let q2 = HALFTONE_Q.wrapping_mul(HALFTONE_Q);
        let img: Vec<Vec<[i64; 4]>> = img.iter().map(|r| r.iter().map(|p| p.map(|b| b.checked_div(q2).unwrap_or_default())).collect()).collect();
        for (oy, ys) in yt.iter().enumerate() {
            for (ox, xs) in xt.iter().enumerate() {
                let mut acc = [0i64; 4];
                for &(ry, wyv) in ys {
                    for &(rx, wxv) in xs {
                        if let Some(p) = img.get(usize::try_from(ry).unwrap_or_default()).and_then(|r| r.get(usize::try_from(rx).unwrap_or_default())) {
                            for (c, a) in acc.iter_mut().enumerate().take(bytes) {
                                *a = a.wrapping_add(p.get(c).copied().unwrap_or(0).wrapping_mul(wxv).wrapping_mul(wyv));
                            }
                        }
                    }
                }
                let mut outb = [0u8; 4];
                for (c, ob) in outb.iter_mut().enumerate().take(bytes) {
                    if let Some(a) = acc.get(c) {
                        *ob = u8::try_from((a.wrapping_add(1 << 25) >> 26).clamp(0, 255)).unwrap_or_default();
                    }
                }
                tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), halftone_destbytes_ms(&tmp, [outb[0], outb[1], outb[2]], x.wrapping_add(i32::try_from(ox).unwrap_or_default()), y.wrapping_add(i32::try_from(oy).unwrap_or_default()), src.bpp == 1));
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
                Brush::Pattern(p) if p.bpp == 1 && d.s.bpp == 1 && p.h != 2 => {
                    // MEASURED (mp1 oracle + the mono corpora): the realization is the
                    // halftone pipeline of mono_brush_realize — no longer unmodeled
                    hit(clause::GDI_BRUSH_MONOPATTERN_TILE);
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
        // On a 1 bpp target a 1 bpp pattern tiles its realized bits, not its memory bits.
        let realized = match &d.brush {
            Brush::Pattern(p) if pattern_used && p.bpp == 1 && d.s.bpp == 1 => {
                let bits = mono_brush_realize(p);
                let mut rows = vec![vec![0u8; p.stride]; usize::try_from(p.h).unwrap_or_default()];
                for (y, row) in bits.iter().enumerate() {
                    for (x, &b) in row.iter().enumerate() {
                        if b != 0 {
                            if let Some(t) = rows.get_mut(y).and_then(|r| r.get_mut(x / 8)) {
                                *t |= 0x80 >> (x % 8);
                            }
                        }
                    }
                }
                Some(Surf { rows, ..p.clone() })
            }
            Brush::Solid(_) | Brush::Hatch(..) | Brush::Pattern(_) | Brush::Null => None,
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
                            mono_pattern_pixel(realized.as_ref().unwrap_or(p), &d.s, general_pattern || realized.is_some(), d.org, (px, py), span_left(px, py))
                        } else {
                            0
                        }
                    }
                    Brush::Pattern(p) if pattern_used => {
                        let tx = px.wrapping_sub(d.org.0).rem_euclid(p.w);
                        let ty = py.wrapping_sub(d.org.1).rem_euclid(p.h);
                        let v = p.get(tx, ty);
                        if d.s.bpp == 1 && !d.s.pal.contains(&p.to_rgb(v)) {
                            let rgb = p.to_rgb(v);
                            let sample = match (p.bpp, p.f565, d.s.pal.as_slice()) {
                                // The brush converter leaves the low bits zero. Keep
                                // the replicated bits of ordinary transfers separate.
                                (16, false, [0, 0xffffff]) => Some(rgb & 0xf8f8f8),
                                (16, true, [0, 0xffffff]) => Some(rgb & 0xf8fcf8),
                                (24, _, [0, 0xffffff] | [0xffffff, 0])
                                | (32, false, [0, 0xffffff] | [0xffffff, 0]) => Some(rgb),
                                _ => None,
                            };
                            let lit = if let Some(color) = sample.filter(|_| pat && matches!(idx, 0xf0 | 0x5a)) {
                                hit(clause::GDI_FMT_MONO24);
                                let phase = match (idx, p.w, p.h) {
                                    (0xf0, 8, 8) => mono24::Phase::Copy8,
                                    _ => mono24::Phase::Normal,
                                };
                                phase.lit(color, tx, ty)
                            } else {
                                mono_dither_lit_conv(rgb, tx, ty, idx == 0xf0)
                            };
                            if lit { d.s.from_rgb(0xffffff) } else { d.s.from_rgb(0) }
                        } else {
                            pattern.pixel(p, &d.s, v)?
                        }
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
