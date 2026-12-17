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
            for (c, wmul) in [(0usize, 4i32), (1, 8), (2, 1)] {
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
pub const HALFTONE5_RED: [[i64; 16]; 16] = [[249,57,201,9,246,54,198,7,250,58,202,11,245,53,197,5], [121,185,73,137,118,182,70,134,122,186,74,138,117,181,69,133], [217,26,233,41,214,22,230,38,218,26,234,43,213,21,229,38], [89,153,105,169,86,150,102,166,90,154,106,170,85,149,101,165], [243,52,195,4,252,60,204,12,240,49,192,1,254,63,207,15], [115,179,67,131,124,188,77,140,112,176,64,128,128,191,80,143], [211,19,227,35,220,29,236,45,208,16,224,32,223,32,239,47], [83,147,100,163,92,156,108,172,80,145,97,160,95,159,111,175], [251,60,203,12,244,52,196,4,248,56,200,9,247,55,199,7], [123,187,75,139,116,180,69,132,120,184,72,136,119,183,71,135], [219,28,235,43,212,21,228,36,216,24,232,40,215,23,231,39], [91,155,107,171,84,148,100,164,88,152,104,168,87,151,103,167], [241,49,193,1,254,63,206,15,242,50,194,2,253,61,205,14], [114,177,66,129,126,190,78,142,114,178,66,131,125,189,77,141], [209,18,225,33,222,30,238,46,210,18,226,35,221,29,237,46], [81,145,97,162,94,158,111,174,83,146,98,162,94,157,109,173]];
pub const HALFTONE5_GREEN: [[i64; 16]; 16] = [[1,128,32,160,9,136,40,168,2,131,35,162,11,138,43,170], [192,64,224,97,200,72,232,104,194,66,226,98,202,74,234,106], [49,176,16,145,56,184,24,152,50,178,18,146,58,186,26,154], [240,112,208,80,248,120,216,88,242,114,210,83,250,122,218,90], [12,140,45,172,4,132,36,164,15,142,46,174,7,134,38,166], [204,77,236,108,196,69,228,100,206,78,238,111,198,70,230,102], [60,188,29,156,52,180,21,148,63,190,30,158,54,182,22,150], [252,124,220,92,244,116,212,84,254,126,222,94,246,118,214,86], [4,131,35,163,12,139,43,171,1,129,33,162,9,137,41,169], [195,67,227,100,203,75,235,107,193,66,225,97,201,73,233,105], [52,179,19,147,60,187,28,155,49,177,18,145,57,185,26,153], [243,115,211,83,251,123,219,91,241,114,209,81,249,121,217,89], [15,143,47,175,7,135,39,167,14,141,46,173,5,133,38,165], [207,80,239,111,199,71,231,103,205,77,237,109,197,69,229,101], [63,191,32,159,55,183,23,151,61,189,29,157,53,181,21,149], [254,128,223,95,247,119,215,87,253,125,221,94,245,117,213,85]];
pub const HALFTONE5_BLUE: [[i64; 16]; 16] = [[121,133,69,181,117,138,74,186,122,134,70,182,118,137,73,185], [249,5,197,53,245,11,202,58,250,7,198,54,246,9,201,57], [81,173,109,157,94,162,98,146,83,174,111,158,94,162,97,145], [209,46,237,29,221,35,226,18,210,46,238,30,222,33,225,18], [114,141,77,189,125,131,66,178,114,142,78,190,126,129,66,177], [241,14,205,61,253,2,194,50,242,15,206,63,254,1,193,49], [91,167,103,151,87,168,104,152,88,164,100,148,84,171,107,155], [219,39,231,23,215,40,232,24,216,36,228,21,212,43,235,28], [123,135,71,183,119,136,72,184,120,132,69,180,116,139,75,187], [251,7,199,55,247,9,200,56,248,4,196,52,244,12,203,60], [83,175,111,159,95,160,97,145,80,172,108,156,92,163,100,147], [211,47,239,32,223,32,224,16,208,45,236,29,220,35,227,19], [115,143,80,191,128,128,64,176,112,140,77,188,124,131,67,179], [243,15,207,63,254,1,192,49,240,12,204,60,252,4,195,52], [89,165,101,149,85,170,106,154,90,166,102,150,86,169,105,153], [217,38,229,21,213,43,234,26,218,38,230,22,214,41,233,26]];

/// a byte channel quantized to 5 bits at bitmap position (x, y) by HALFTONE's matrix
fn halftone5(w: i64, m: &[[i64; 16]; 16], x: i32, y: i32) -> i64 {
    let b = m[y.rem_euclid(16) as usize][x.rem_euclid(16) as usize];
    ((w * 31 + b) / 255).min(31)
}

/// MEASURED (htidx probe, 32 bpp source swept over every byte at all 32 positions of the
/// lattice, each channel alone): HALFTONE's output to an indexed surface quantizes every
/// channel independently — the byte at bitmap position (x, y) crosses into level k at the
/// tabulated threshold (y % 4, x % 8). Red and green quantize into the six halftone-cube
/// levels 0, 51, .., 255 (never the palette levels 2 and 5 of the default table, which no
/// cube color is nearest to), blue into the palette's own four.
pub const HALFTONE8_RED: [[[u8; 5]; 16]; 16] = [[[2, 55, 106, 156, 207], [42, 93, 144, 194, 244], [12, 64, 115, 166, 216], [52, 103, 153, 204, 254], [2, 55, 106, 157, 207], [42, 94, 145, 195, 245], [13, 65, 116, 166, 217], [52, 103, 154, 204, 254], [1, 54, 106, 156, 206], [42, 93, 144, 194, 244], [12, 64, 115, 166, 216], [51, 103, 153, 203, 253], [3, 55, 107, 157, 207], [43, 94, 145, 195, 245], [13, 65, 116, 167, 217], [52, 104, 154, 204, 254]], [[29, 80, 131, 182, 232], [15, 68, 119, 169, 219], [38, 90, 141, 191, 241], [25, 77, 128, 179, 229], [29, 81, 132, 182, 232], [16, 68, 119, 170, 220], [39, 91, 141, 192, 242], [26, 78, 129, 179, 229], [28, 80, 131, 181, 231], [15, 67, 118, 169, 219], [38, 90, 141, 191, 241], [25, 77, 128, 178, 228], [29, 81, 132, 182, 232], [16, 68, 119, 170, 220], [39, 91, 142, 192, 242], [26, 78, 129, 179, 229]], [[9, 61, 112, 163, 213], [48, 100, 150, 201, 250], [5, 58, 109, 160, 210], [45, 96, 147, 197, 247], [9, 62, 113, 163, 213], [49, 100, 151, 201, 251], [6, 58, 110, 160, 210], [46, 97, 148, 198, 248], [8, 61, 112, 163, 213], [48, 99, 150, 200, 250], [5, 58, 109, 159, 210], [45, 96, 147, 197, 247], [9, 62, 113, 164, 214], [49, 100, 151, 201, 251], [6, 59, 110, 160, 211], [46, 97, 148, 198, 248]], [[35, 87, 138, 188, 238], [22, 74, 125, 175, 225], [32, 84, 134, 185, 235], [19, 71, 122, 172, 222], [36, 87, 138, 189, 239], [23, 75, 126, 176, 226], [33, 84, 135, 185, 235], [19, 71, 122, 173, 223], [35, 87, 137, 188, 238], [22, 74, 125, 175, 225], [32, 83, 134, 185, 235], [18, 71, 122, 172, 222], [36, 88, 138, 189, 239], [23, 75, 126, 176, 226], [33, 84, 135, 186, 236], [19, 72, 123, 173, 223]], [[3, 56, 107, 158, 208], [43, 94, 145, 195, 245], [13, 65, 117, 167, 217], [53, 104, 155, 205, 255], [1, 54, 105, 156, 206], [41, 93, 143, 194, 244], [11, 64, 115, 165, 215], [51, 102, 153, 203, 253], [4, 56, 108, 158, 208], [44, 95, 146, 196, 246], [14, 66, 117, 168, 218], [53, 105, 155, 205, 255], [1, 54, 105, 155, 206], [41, 92, 143, 193, 243], [11, 63, 114, 165, 215], [50, 102, 152, 202, 252]], [[30, 82, 132, 183, 233], [17, 69, 120, 170, 220], [40, 91, 142, 192, 242], [27, 78, 129, 180, 230], [28, 80, 131, 181, 231], [15, 67, 118, 168, 219], [38, 89, 140, 190, 240], [25, 77, 128, 178, 228], [30, 82, 133, 183, 233], [17, 69, 120, 171, 221], [40, 92, 143, 193, 243], [27, 79, 130, 180, 230], [27, 79, 130, 180, 230], [14, 66, 117, 168, 218], [37, 89, 140, 190, 240], [24, 76, 127, 177, 227]], [[10, 62, 113, 164, 214], [49, 101, 151, 202, 252], [6, 59, 110, 161, 211], [46, 98, 148, 199, 248], [8, 60, 112, 162, 212], [48, 99, 150, 200, 250], [4, 57, 108, 159, 209], [44, 96, 147, 197, 247], [10, 63, 114, 165, 215], [50, 101, 152, 202, 252], [7, 60, 111, 161, 212], [47, 98, 149, 199, 249], [7, 60, 111, 162, 212], [47, 98, 149, 199, 249], [4, 57, 108, 158, 209], [44, 95, 146, 196, 246]], [[36, 88, 139, 189, 239], [23, 75, 126, 177, 227], [33, 85, 136, 186, 236], [20, 72, 123, 173, 223], [35, 86, 137, 187, 237], [21, 73, 124, 175, 225], [31, 83, 134, 184, 234], [18, 70, 121, 172, 222], [37, 89, 139, 190, 240], [24, 76, 127, 177, 227], [34, 85, 136, 187, 237], [21, 73, 124, 174, 224], [34, 86, 136, 187, 237], [21, 73, 124, 174, 224], [31, 82, 133, 184, 234], [17, 70, 121, 171, 221]], [[1, 54, 105, 156, 206], [41, 93, 144, 194, 244], [12, 64, 115, 165, 216], [51, 102, 153, 203, 253], [3, 56, 107, 157, 208], [43, 94, 145, 195, 245], [13, 65, 116, 167, 217], [53, 104, 154, 205, 255], [2, 55, 106, 157, 207], [42, 93, 144, 194, 244], [12, 64, 116, 166, 216], [52, 103, 154, 204, 254], [2, 55, 106, 157, 207], [42, 94, 144, 195, 245], [12, 65, 116, 166, 216], [52, 103, 154, 204, 254]], [[28, 80, 131, 181, 231], [15, 67, 118, 169, 219], [38, 90, 140, 191, 241], [25, 77, 128, 178, 228], [30, 81, 132, 183, 233], [16, 69, 120, 170, 220], [39, 91, 142, 192, 242], [26, 78, 129, 179, 230], [29, 81, 131, 182, 232], [16, 68, 119, 169, 219], [39, 90, 141, 191, 241], [26, 77, 128, 179, 229], [29, 81, 132, 182, 232], [16, 68, 119, 169, 220], [39, 90, 141, 191, 241], [26, 78, 128, 179, 229]], [[8, 61, 112, 162, 212], [48, 99, 150, 200, 250], [5, 57, 109, 159, 209], [45, 96, 147, 197, 247], [10, 62, 113, 164, 214], [49, 101, 151, 201, 251], [6, 59, 110, 161, 211], [46, 97, 148, 198, 248], [9, 61, 112, 163, 213], [48, 100, 150, 201, 251], [5, 58, 109, 160, 210], [45, 97, 147, 198, 248], [9, 61, 113, 163, 213], [49, 100, 151, 201, 251], [6, 58, 109, 160, 210], [45, 97, 148, 198, 248]], [[35, 86, 137, 188, 238], [22, 74, 125, 175, 225], [31, 83, 134, 184, 234], [18, 70, 121, 172, 222], [36, 88, 139, 189, 239], [23, 75, 126, 176, 226], [33, 85, 135, 186, 236], [20, 72, 123, 173, 223], [35, 87, 138, 188, 238], [22, 74, 125, 176, 226], [32, 84, 135, 185, 235], [19, 71, 122, 172, 222], [36, 87, 138, 188, 238], [22, 74, 125, 176, 226], [32, 84, 135, 185, 235], [19, 71, 122, 173, 223]], [[3, 56, 107, 158, 208], [43, 95, 146, 196, 246], [14, 66, 117, 167, 218], [53, 104, 155, 205, 255], [1, 54, 105, 155, 206], [41, 92, 143, 193, 243], [11, 63, 114, 165, 215], [50, 102, 152, 203, 253], [3, 56, 107, 158, 208], [43, 95, 145, 196, 246], [13, 66, 117, 167, 217], [53, 104, 155, 205, 255], [1, 54, 105, 156, 206], [41, 92, 143, 193, 243], [11, 63, 115, 165, 215], [51, 102, 153, 203, 253]], [[30, 82, 133, 183, 233], [17, 69, 120, 171, 221], [40, 92, 142, 193, 243], [27, 79, 130, 180, 230], [28, 79, 130, 181, 231], [14, 67, 118, 168, 218], [37, 89, 140, 190, 240], [24, 76, 127, 178, 228], [30, 82, 133, 183, 233], [17, 69, 120, 170, 221], [40, 91, 142, 192, 242], [27, 79, 129, 180, 230], [28, 80, 130, 181, 231], [14, 67, 118, 168, 218], [38, 89, 140, 190, 240], [24, 76, 127, 178, 228]], [[10, 63, 114, 164, 214], [50, 101, 152, 202, 252], [7, 59, 111, 161, 211], [47, 98, 149, 199, 249], [8, 60, 111, 162, 212], [47, 99, 149, 200, 249], [4, 57, 108, 159, 209], [44, 95, 146, 196, 246], [10, 62, 114, 164, 214], [50, 101, 152, 202, 252], [7, 59, 110, 161, 211], [46, 98, 149, 199, 249], [8, 60, 111, 162, 212], [47, 99, 149, 200, 250], [4, 57, 108, 159, 209], [44, 96, 146, 197, 247]], [[37, 88, 139, 190, 239], [24, 76, 127, 177, 227], [34, 85, 136, 186, 236], [20, 72, 123, 174, 224], [34, 86, 137, 187, 237], [21, 73, 124, 174, 224], [31, 83, 133, 184, 234], [18, 70, 121, 171, 221], [37, 88, 139, 189, 239], [23, 75, 126, 177, 227], [33, 85, 136, 186, 236], [20, 72, 123, 174, 224], [34, 86, 137, 187, 237], [21, 73, 124, 175, 225], [31, 83, 134, 184, 234], [18, 70, 121, 171, 222]]];
pub const HALFTONE8_GREEN: [[[u8; 5]; 16]; 16] = [[[53, 105, 155, 205, 255], [27, 79, 130, 180, 230], [47, 98, 149, 199, 249], [21, 73, 124, 174, 224], [52, 103, 154, 204, 254], [26, 77, 128, 179, 229], [45, 97, 147, 198, 248], [19, 71, 122, 172, 222], [53, 104, 155, 205, 255], [27, 79, 129, 180, 230], [46, 98, 149, 199, 249], [20, 72, 123, 174, 224], [51, 103, 153, 203, 253], [25, 77, 128, 178, 228], [45, 96, 147, 197, 247], [18, 71, 122, 172, 222]], [[14, 66, 117, 168, 218], [40, 92, 143, 193, 243], [7, 60, 111, 161, 212], [34, 85, 136, 187, 237], [12, 64, 116, 166, 216], [39, 90, 141, 191, 241], [5, 58, 109, 160, 210], [32, 84, 135, 185, 235], [13, 66, 117, 167, 217], [40, 91, 142, 192, 242], [7, 59, 110, 161, 211], [33, 85, 136, 186, 236], [12, 64, 115, 166, 216], [38, 90, 141, 191, 241], [5, 58, 109, 159, 210], [32, 83, 134, 185, 235]], [[44, 95, 146, 196, 246], [17, 69, 120, 171, 221], [50, 101, 152, 202, 252], [24, 76, 127, 177, 227], [42, 93, 144, 194, 244], [16, 68, 119, 169, 219], [48, 100, 150, 201, 251], [22, 74, 125, 176, 226], [43, 95, 145, 196, 246], [17, 69, 120, 170, 221], [50, 101, 152, 202, 252], [23, 75, 126, 177, 227], [42, 93, 144, 194, 244], [15, 67, 118, 169, 219], [48, 99, 150, 200, 250], [22, 74, 125, 175, 225]], [[4, 56, 108, 158, 208], [30, 82, 133, 183, 233], [10, 63, 114, 165, 215], [37, 89, 139, 190, 240], [2, 55, 106, 157, 207], [29, 81, 131, 182, 232], [9, 61, 112, 163, 213], [35, 87, 138, 188, 238], [3, 56, 107, 158, 208], [30, 82, 133, 183, 233], [10, 62, 114, 164, 214], [37, 88, 139, 189, 239], [1, 54, 106, 156, 206], [28, 80, 131, 181, 231], [8, 61, 112, 163, 213], [35, 87, 137, 188, 238]], [[51, 102, 153, 203, 253], [25, 77, 128, 178, 228], [44, 96, 147, 197, 247], [18, 70, 121, 172, 222], [53, 104, 154, 205, 255], [26, 78, 129, 179, 230], [46, 97, 148, 198, 248], [20, 72, 123, 173, 223], [50, 102, 152, 203, 253], [24, 76, 127, 178, 228], [44, 95, 146, 196, 246], [18, 70, 121, 171, 221], [52, 103, 154, 204, 254], [26, 78, 129, 179, 229], [46, 97, 148, 198, 248], [19, 71, 122, 173, 223]], [[11, 64, 115, 165, 215], [38, 89, 140, 190, 240], [4, 57, 108, 159, 209], [31, 83, 134, 184, 234], [13, 65, 116, 167, 217], [39, 91, 142, 192, 242], [6, 59, 110, 161, 211], [33, 85, 135, 186, 236], [11, 63, 114, 165, 215], [37, 89, 140, 190, 240], [4, 57, 108, 159, 209], [31, 83, 133, 184, 234], [13, 65, 116, 166, 217], [39, 91, 141, 192, 242], [6, 58, 110, 160, 210], [33, 84, 135, 185, 235]], [[41, 93, 143, 194, 244], [15, 67, 118, 168, 219], [48, 99, 150, 200, 250], [21, 73, 124, 175, 225], [43, 94, 145, 195, 245], [16, 69, 120, 170, 220], [49, 101, 151, 201, 251], [23, 75, 126, 176, 226], [41, 92, 143, 193, 243], [14, 67, 118, 168, 218], [47, 99, 149, 200, 249], [21, 73, 124, 174, 224], [42, 94, 145, 195, 245], [16, 68, 119, 170, 220], [49, 100, 151, 201, 251], [23, 75, 126, 176, 226]], [[1, 54, 105, 156, 206], [28, 80, 131, 181, 231], [8, 60, 112, 162, 212], [35, 86, 137, 187, 237], [3, 56, 107, 157, 208], [30, 81, 132, 183, 233], [10, 62, 113, 164, 214], [36, 88, 139, 189, 239], [1, 54, 105, 155, 206], [28, 79, 130, 181, 231], [8, 60, 111, 162, 212], [34, 86, 137, 187, 237], [2, 55, 106, 157, 207], [29, 81, 132, 182, 232], [9, 62, 113, 163, 213], [36, 87, 138, 189, 239]], [[53, 104, 155, 205, 255], [27, 78, 129, 180, 230], [46, 98, 148, 199, 248], [20, 72, 123, 173, 223], [51, 102, 153, 203, 253], [25, 77, 128, 178, 228], [45, 96, 147, 197, 247], [18, 70, 121, 172, 222], [53, 104, 155, 205, 255], [27, 79, 130, 180, 230], [47, 98, 149, 199, 249], [20, 72, 123, 174, 224], [52, 103, 153, 204, 254], [25, 77, 128, 179, 229], [45, 96, 147, 197, 247], [19, 71, 122, 172, 222]], [[13, 65, 117, 167, 217], [40, 91, 142, 192, 242], [6, 59, 110, 161, 211], [33, 85, 136, 186, 236], [12, 64, 115, 165, 216], [38, 90, 140, 191, 241], [5, 57, 109, 159, 209], [31, 83, 134, 184, 234], [14, 66, 117, 167, 218], [40, 92, 142, 193, 243], [7, 59, 111, 161, 211], [34, 85, 136, 186, 236], [12, 64, 115, 166, 216], [38, 90, 141, 191, 241], [5, 58, 109, 160, 210], [32, 84, 134, 185, 235]], [[43, 94, 145, 195, 245], [17, 69, 120, 170, 220], [49, 101, 151, 202, 252], [23, 75, 126, 177, 227], [41, 93, 144, 194, 244], [15, 67, 118, 169, 219], [48, 99, 150, 200, 250], [22, 74, 125, 175, 225], [43, 95, 146, 196, 246], [17, 69, 120, 171, 221], [50, 101, 152, 202, 252], [24, 76, 127, 177, 227], [42, 93, 144, 194, 244], [15, 68, 119, 169, 219], [48, 100, 150, 201, 250], [22, 74, 125, 175, 225]], [[3, 56, 107, 158, 208], [30, 82, 132, 183, 233], [10, 62, 113, 164, 214], [36, 88, 139, 189, 239], [1, 54, 105, 156, 206], [28, 80, 131, 181, 231], [8, 61, 112, 162, 212], [35, 86, 137, 188, 238], [3, 56, 107, 158, 208], [30, 82, 133, 183, 233], [10, 63, 114, 164, 214], [37, 88, 139, 190, 239], [2, 55, 106, 156, 207], [29, 80, 131, 182, 232], [9, 61, 112, 163, 213], [35, 87, 138, 188, 238]], [[50, 102, 152, 202, 252], [24, 76, 127, 177, 227], [44, 95, 146, 196, 246], [17, 70, 121, 171, 221], [52, 103, 154, 204, 254], [26, 78, 128, 179, 229], [45, 97, 148, 198, 248], [19, 71, 122, 173, 223], [51, 102, 153, 203, 253], [24, 76, 127, 178, 228], [44, 96, 146, 197, 247], [18, 70, 121, 171, 222], [52, 104, 154, 204, 254], [26, 78, 129, 179, 229], [46, 97, 148, 198, 248], [19, 72, 123, 173, 223]], [[11, 63, 114, 165, 215], [37, 89, 140, 190, 240], [4, 57, 108, 158, 209], [31, 82, 133, 184, 234], [12, 65, 116, 166, 216], [39, 90, 141, 191, 241], [6, 58, 109, 160, 210], [32, 84, 135, 185, 235], [11, 63, 115, 165, 215], [38, 89, 140, 190, 240], [4, 57, 108, 159, 209], [31, 83, 134, 184, 234], [13, 65, 116, 167, 217], [39, 91, 142, 192, 242], [6, 59, 110, 160, 211], [33, 84, 135, 186, 236]], [[41, 92, 143, 193, 243], [14, 66, 117, 168, 218], [47, 98, 149, 199, 249], [21, 73, 124, 174, 224], [42, 94, 144, 195, 245], [16, 68, 119, 169, 220], [49, 100, 151, 201, 251], [22, 74, 125, 176, 226], [41, 92, 143, 193, 243], [14, 67, 118, 168, 218], [47, 99, 149, 200, 250], [21, 73, 124, 175, 225], [43, 94, 145, 195, 245], [16, 68, 119, 170, 220], [49, 100, 151, 201, 251], [23, 75, 126, 176, 226]], [[1, 54, 105, 155, 206], [27, 79, 130, 180, 230], [7, 60, 111, 162, 212], [34, 86, 136, 187, 237], [2, 55, 106, 157, 207], [29, 81, 132, 182, 232], [9, 61, 113, 163, 213], [36, 87, 138, 188, 238], [1, 54, 105, 156, 206], [28, 80, 130, 181, 231], [8, 60, 111, 162, 212], [34, 86, 137, 187, 237], [3, 55, 107, 157, 207], [29, 81, 132, 182, 232], [9, 62, 113, 164, 214], [36, 88, 138, 189, 239]]];
pub const HALFTONE8_BLUE: [[[u8; 3]; 16]; 16] = [[[29, 131, 232], [26, 129, 229], [39, 142, 242], [16, 119, 220], [29, 132, 232], [25, 128, 228], [38, 141, 241], [15, 118, 219], [28, 131, 231], [26, 129, 229], [39, 141, 242], [16, 119, 220], [29, 132, 232], [25, 128, 229], [38, 141, 241], [15, 119, 219]], [[2, 106, 207], [52, 154, 254], [13, 116, 217], [43, 145, 245], [3, 107, 207], [51, 153, 253], [12, 115, 216], [42, 144, 244], [1, 106, 206], [52, 154, 254], [13, 116, 217], [42, 145, 245], [2, 106, 207], [52, 153, 254], [12, 115, 216], [42, 144, 244]], [[37, 139, 239], [18, 121, 222], [31, 134, 234], [21, 124, 225], [34, 137, 237], [20, 123, 224], [33, 136, 236], [23, 126, 227], [37, 139, 239], [18, 121, 221], [31, 133, 234], [21, 124, 224], [34, 137, 237], [20, 123, 224], [34, 136, 236], [24, 127, 227]], [[10, 114, 214], [44, 146, 247], [4, 108, 209], [47, 149, 250], [8, 111, 212], [46, 149, 249], [7, 110, 211], [50, 152, 252], [10, 114, 214], [44, 146, 246], [4, 108, 209], [47, 149, 249], [8, 111, 212], [47, 149, 249], [7, 111, 211], [50, 152, 252]], [[30, 133, 233], [24, 127, 228], [38, 140, 240], [14, 118, 218], [28, 130, 231], [27, 129, 230], [40, 142, 242], [17, 120, 221], [30, 133, 233], [24, 127, 228], [37, 140, 240], [14, 118, 218], [28, 130, 231], [27, 130, 230], [40, 142, 243], [17, 120, 221]], [[3, 107, 208], [51, 153, 253], [11, 115, 215], [41, 143, 243], [1, 105, 206], [53, 155, 255], [13, 117, 217], [43, 145, 246], [3, 107, 208], [50, 152, 253], [11, 114, 215], [41, 143, 243], [1, 105, 206], [53, 155, 255], [14, 117, 218], [43, 146, 246]], [[35, 137, 238], [19, 122, 223], [32, 135, 235], [22, 125, 226], [36, 138, 238], [19, 122, 222], [32, 135, 235], [22, 125, 226], [35, 138, 238], [20, 123, 223], [33, 135, 236], [23, 126, 226], [36, 139, 239], [18, 121, 222], [31, 134, 234], [22, 125, 225]], [[8, 112, 212], [45, 148, 248], [6, 109, 210], [49, 151, 251], [9, 113, 213], [45, 147, 248], [5, 109, 210], [48, 150, 251], [9, 112, 213], [46, 148, 248], [6, 110, 211], [49, 151, 251], [10, 113, 214], [45, 147, 247], [5, 109, 209], [48, 150, 250]], [[28, 131, 231], [26, 128, 229], [39, 141, 241], [16, 119, 220], [29, 132, 232], [26, 128, 229], [39, 141, 241], [16, 119, 219], [29, 131, 232], [26, 129, 230], [39, 142, 242], [16, 120, 220], [30, 132, 233], [25, 128, 228], [38, 140, 241], [15, 118, 219]], [[1, 105, 206], [52, 154, 254], [12, 116, 216], [42, 144, 245], [2, 106, 207], [52, 154, 254], [12, 116, 216], [42, 144, 244], [2, 106, 207], [53, 154, 255], [13, 116, 217], [43, 145, 245], [3, 107, 208], [51, 153, 253], [12, 115, 216], [41, 144, 244]], [[36, 139, 239], [17, 121, 221], [31, 133, 234], [21, 124, 224], [34, 136, 237], [21, 124, 224], [34, 136, 237], [24, 127, 227], [37, 139, 240], [18, 121, 222], [31, 134, 234], [21, 124, 225], [35, 137, 237], [20, 123, 223], [33, 136, 236], [23, 126, 227]], [[10, 113, 214], [44, 146, 246], [4, 108, 209], [47, 149, 249], [7, 111, 212], [47, 149, 249], [7, 111, 212], [50, 152, 252], [10, 114, 215], [44, 147, 247], [4, 108, 209], [48, 150, 250], [8, 112, 212], [46, 148, 248], [6, 110, 211], [49, 151, 252]], [[30, 132, 233], [24, 127, 227], [37, 140, 240], [14, 117, 218], [27, 130, 230], [27, 130, 230], [40, 143, 243], [17, 120, 221], [30, 133, 233], [25, 128, 228], [38, 140, 240], [15, 118, 219], [28, 131, 231], [27, 129, 230], [40, 142, 242], [17, 120, 220]], [[3, 107, 208], [50, 152, 252], [11, 114, 215], [41, 143, 243], [1, 105, 206], [53, 155, 255], [14, 117, 218], [44, 146, 246], [4, 108, 208], [51, 153, 253], [11, 115, 215], [41, 143, 244], [1, 105, 206], [53, 155, 255], [13, 117, 217], [43, 145, 245]], [[35, 138, 238], [19, 123, 223], [33, 135, 236], [23, 126, 226], [36, 138, 239], [18, 122, 222], [32, 134, 235], [22, 125, 225], [35, 137, 238], [19, 122, 223], [33, 135, 235], [23, 126, 226], [36, 138, 239], [19, 122, 222], [32, 134, 235], [22, 125, 225]], [[9, 112, 213], [46, 148, 248], [6, 110, 211], [49, 151, 251], [9, 113, 214], [45, 147, 247], [5, 109, 210], [48, 150, 250], [8, 112, 213], [46, 148, 248], [6, 110, 210], [49, 151, 251], [9, 113, 213], [45, 147, 247], [5, 109, 210], [48, 150, 250]]];

/// MEASURED (ht16j): green comes out of a 5 bit quantization of the same shape, expanded
/// to 6 bits by replicating the top bit into the least — even values to 30, odd from 33.
fn halftone565_byte(b: u8, g: u8, r: u8, x: i32, y: i32) -> u32 {
    let q5r = halftone5(i64::from(r), &HALFTONE5_RED, x, y);
    let q5g = halftone5(i64::from(g), &HALFTONE5_GREEN, x, y);
    let q5b = halftone5(i64::from(b), &HALFTONE5_BLUE, x, y);
    let g6 = 2 * q5g + i64::from(q5g >= 16);
    ((q5r as u32) << 11) | ((g6 as u32) << 5) | q5b as u32
}

/// the source pixel at (x, y) as HALFTONE's byte triplet [B, G, R]: true-color formats read
/// their bytes directly, 16 bpp expands by plain shifts (MEASURED ht16i: red and blue v << 3
/// topping at 248, green v << 2 topping at 252 — not bit replication), indexed formats look
/// the palette's color up.
fn halftone_srcbytes(src: &Surf, x: i32, y: i32) -> [u8; 3] {
    if x < 0 || y < 0 || x >= src.w || y >= src.h {
        return [0, 0, 0];
    }
    let v = src.get(x, y);
    match src.bpp {
        1 | 4 | 8 => {
            let rgb = src.pal.get(v as usize).copied().unwrap_or(0);
            [(rgb & 255) as u8, (rgb >> 8 & 255) as u8, (rgb >> 16 & 255) as u8]
        }
        16 if src.f565 => {
            let (r5, g6, b5) = (v >> 11 & 31, v >> 5 & 63, v & 31);
            [(b5 << 3) as u8, (g6 << 2) as u8, (r5 << 3) as u8]
        }
        16 => {
            let (r5, g5, b5) = (v >> 10 & 31, v >> 5 & 31, v & 31);
            [(b5 << 3) as u8, (g5 << 3) as u8, (r5 << 3) as u8]
        }
        _ => {
            let b = v.to_le_bytes();
            [b[0], b[1], b[2]]
        }
    }
}

/// HALFTONE's filtered byte triplet [B, G, R] as the destination format's pixel at bitmap
/// position (x, y): 16 bpp quantizes through the biased matrices (MEASURED ht16j), other
/// true-color formats take the bytes raw, indexed formats the nearest palette entry for now
/// (the inverse-table conversion of the true-color path unmeasured here).
fn halftone_destbytes(dest: &Surf, bytes: [u8; 3], x: i32, y: i32) -> u32 {
    let (b, g, r) = (bytes[0], bytes[1], bytes[2]);
    match dest.bpp {
        16 if dest.f565 => halftone565_byte(b, g, r, x, y),
        16 => {
            let q5 = |w: u8, m: &[[i64; 16]; 16]| halftone5(i64::from(w), m, x, y) as u32;
            q5(r, &HALFTONE5_RED) << 10 | q5(g, &HALFTONE5_GREEN) << 5 | q5(b, &HALFTONE5_BLUE)
        }
1 => {
            // (hypothesis: the same measured ordered dither as the brush conversion)
            u32::from(mono_dither_lit(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b), x, y))
        }
        4 | 8 => {
            // MEASURED (htidx): each channel quantizes independently through the positional
            // threshold tables into the halftone cube's bytes, which the nearest palette
            // entry then takes
            let lvl = |w: u8, t: &[u8]| t.iter().filter(|&&th| w >= th).count();
            let (xi, yi) = (x.rem_euclid(16) as usize, y.rem_euclid(16) as usize);
            let qr = lvl(r, &HALFTONE8_RED[yi][xi]);
            let qg = lvl(g, &HALFTONE8_GREEN[yi][xi]);
            let qb = lvl(b, &HALFTONE8_BLUE[yi][xi]);
            let (cr, cg, cb) = ((qr * 51) as u32, (qg * 51) as u32, (qb * 85) as u32);
            let mut best = 0u32;
            let mut bestd = u32::MAX;
            for (i, &p) in dest.pal.iter().enumerate() {
                let (pr, pg, pb) = (p >> 16 & 255, p >> 8 & 255, p & 255);
                let d = (pr.max(cr) - pr.min(cr)).pow(2) + (pg.max(cg) - pg.min(cg)).pow(2) + (pb.max(cb) - pb.min(cb)).pow(2);
                if d < bestd {
                    bestd = d;
                    best = i as u32;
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
    let (w, h) = (p.w as usize, p.h as usize);
    let mut rows: Vec<Vec<u8>> = (0..h).map(|y| (0..w).map(|x| p.get(x as i32, y as i32) as u8).collect()).collect();
    let reversed = p.pal.len() >= 2 && p.pal[0] > p.pal[1];
    if reversed && h == 2 {
        let (r0, r1) = (rows[0].clone(), rows[1].clone());
        for c in 0..w {
            let (a0, a1) = (r0[c], r1[c]);
            if a0 == a1 {
                continue;
            }
            let pure = |cc: isize, want: (u8, u8)| -> bool {
                if cc < 0 || cc >= w as isize {
                    return false;
                }
                (r0[cc as usize], r1[cc as usize]) == want
            };
            let c = c as isize;
            if c % 2 == 0 && (a0, a1) == (0, 1) && (pure(c - 1, (1, 0)) || pure(c + 1, (1, 0))) {
                rows[0][c as usize] = 1;
                rows[1][c as usize] = 0;
            }
            if c % 2 == 1 && (a0, a1) == (1, 0) && (pure(c - 1, (0, 1)) || pure(c + 1, (0, 1))) {
                rows[0][c as usize] = 0;
                rows[1][c as usize] = 1;
            }
        }
    }
    rows
}

// MEASURED (npat extraction, 0/4453 count-exact on the full measurement corpus):
// per-channel luminance tables of the mono ordered-dither conversion. the bit at
// tile position lights iff MONO_T_R[r]+MONO_T_G[g]+MONO_T_B[b] >= MONO_THR[MONO_RANK].
pub const MONO_T_R: [u32; 256] = [
    0, 1373, 1373, 1373, 2196, 2196, 2196, 2196,
    2196, 2492, 2492, 2522, 2522, 2523, 2523, 2942,
    2942, 2942, 3086, 4394, 4996, 4996, 4996, 6417,
    6820, 6949, 9381, 9381, 9381, 10369, 11198, 12323,
    12908, 13687, 15090, 15090, 15219, 16307, 16307, 17342,
    19568, 19656, 21163, 21163, 23236, 23889, 26023, 26640,
    28502, 29219, 29842, 30872, 31641, 31836, 32630, 32630,
    32630, 37199, 37199, 38457, 38960, 40027, 40027, 42693,
    43401, 45337, 45337, 45945, 47950, 48279, 48298, 51913,
    52424, 54795, 54795, 54795, 57643, 59726, 59726, 60496,
    62019, 64471, 65285, 65963, 66209, 68385, 68804, 70291,
    72508, 72927, 75037, 75456, 78392, 78451, 81125, 81341,
    81786, 84378, 84378, 85443, 86146, 89141, 90804, 90808,
    92187, 93778, 94354, 96125, 97784, 100087, 100087, 101216,
    103028, 103593, 104774, 107230, 107940, 110294, 111476, 111495,
    114762, 116698, 116698, 117821, 119264, 120961, 121898, 122614,
    124513, 128248, 128444, 128444, 131249, 132420, 134019, 136818,
    138085, 139387, 140333, 141377, 142506, 145191, 145653, 147263,
    147810, 148751, 151187, 153788, 153788, 157433, 157433, 159101,
    161339, 161339, 164311, 165495, 166032, 169372, 169621, 171369,
    173082, 175453, 177909, 178409, 179727, 180146, 181697, 182980,
    184884, 185159, 189086, 190893, 191454, 192753, 195652, 195754,
    198066, 198381, 200962, 202747, 202747, 206631, 207625, 208627,
    211482, 212863, 215115, 216552, 216760, 218816, 220328, 223703,
    223703, 226793, 227082, 228206, 231105, 231609, 231609, 234853,
    236124, 241096, 241097, 242363, 243878, 245049, 247464, 248683,
    250306, 252273, 253585, 256545, 260306, 260498, 262177, 262522,
    263935, 265580, 268361, 269454, 271559, 273761, 276617, 277077,
    278573, 280657, 280662, 283566, 284970, 286420, 289930, 291032,
    292345, 293781, 295903, 298707, 300164, 300858, 300858, 305532,
    306690, 308017, 310691, 312468, 314588, 315540, 316414, 319001,
    320033, 320033, 320033, 320033, 320033, 320033, 320033, 320033,
];
pub const MONO_T_G: [u32; 256] = [
    0, 0, 0, 0, 0, 148, 352, 352,
    352, 352, 352, 352, 352, 372, 1250, 1250,
    1314, 1322, 1970, 2080, 5439, 7827, 7827, 8243,
    11215, 11394, 11394, 13148, 16243, 19227, 19227, 21564,
    22165, 23983, 25208, 26651, 28865, 29060, 31800, 32851,
    36542, 37905, 40219, 40219, 41321, 43901, 44146, 47603,
    50179, 50179, 53470, 55464, 56795, 57481, 62130, 62296,
    64992, 70669, 70669, 70702, 73461, 75852, 78099, 78437,
    81856, 85255, 85767, 90260, 90540, 90674, 96397, 97110,
    100274, 102446, 103658, 106494, 108269, 110152, 112815, 117125,
    117125, 117786, 122552, 124040, 128224, 128224, 132891, 134627,
    137222, 140256, 142982, 145034, 147103, 148798, 149817, 153865,
    157445, 160406, 162462, 164824, 167198, 169746, 173772, 176086,
    176245, 181348, 183159, 184421, 189505, 190627, 193310, 193889,
    199223, 200771, 201983, 207073, 209208, 212220, 214978, 216301,
    216534, 223886, 226955, 228243, 231772, 232495, 235608, 240260,
    241706, 245018, 248019, 249102, 251417, 257236, 258858, 260009,
    265259, 266633, 273424, 274721, 275513, 280076, 281834, 283648,
    290385, 290385, 291407, 296089, 300045, 302334, 307468, 308760,
    308932, 315059, 317208, 323477, 324541, 324610, 328963, 331790,
    336125, 339536, 342146, 344131, 348292, 348727, 356111, 357500,
    360246, 364450, 366500, 367112, 372731, 375381, 378726, 380934,
    383711, 389421, 391263, 392762, 397810, 399232, 406283, 407047,
    408792, 413808, 416745, 421947, 423096, 425076, 430357, 430776,
    436630, 440200, 442837, 445562, 447112, 450511, 456250, 456864,
    462033, 465678, 469125, 472862, 476848, 478027, 480871, 482567,
    489104, 490466, 494864, 499080, 502055, 505434, 506344, 512197,
    513790, 516489, 521587, 523998, 529967, 531861, 538265, 538265,
    542688, 546263, 549747, 554935, 555386, 557959, 563282, 563795,
    571625, 572285, 576719, 580061, 581535, 588592, 589849, 594887,
    601360, 601361, 603081, 609592, 611078, 616211, 621514, 622360,
    623799, 623819, 623819, 623819, 623819, 623841, 623841, 623841,
];
pub const MONO_T_B: [u32; 256] = [
    0, 0, 0, 0, 231, 231, 270, 270,
    270, 270, 270, 270, 270, 270, 270, 270,
    270, 270, 359, 498, 498, 613, 613, 625,
    1391, 1391, 1391, 1391, 3478, 3887, 3887, 3887,
    3887, 5415, 5415, 5435, 6145, 6145, 6145, 6448,
    6868, 7585, 7585, 7585, 7585, 7585, 9743, 9743,
    9743, 9743, 10497, 10497, 10967, 10967, 10977, 12461,
    12461, 12461, 12557, 12557, 14520, 14525, 16004, 16004,
    16004, 16923, 16923, 17519, 18403, 19089, 19793, 19815,
    19966, 19985, 19985, 21611, 22331, 22331, 23420, 23420,
    23693, 23693, 23709, 24422, 25609, 26106, 26106, 26106,
    26106, 26106, 27225, 28491, 28876, 28876, 31085, 31614,
    31614, 31635, 31635, 32992, 32992, 32992, 32992, 34798,
    34798, 34798, 35620, 35765, 35769, 36810, 37738, 39379,
    39799, 39807, 39917, 40835, 42144, 42144, 42144, 42859,
    43654, 43804, 43821, 45063, 45958, 46064, 46064, 46064,
    47407, 47407, 48095, 48095, 49421, 49497, 50128, 50154,
    51136, 52070, 53422, 53422, 54795, 55214, 55214, 56212,
    56215, 56863, 57308, 58070, 58373, 58373, 58373, 60345,
    60349, 61300, 61999, 61999, 62236, 63826, 63826, 63826,
    66207, 67472, 67472, 67472, 67472, 69486, 69486, 69566,
    71473, 71473, 72933, 73353, 73353, 73353, 73773, 73773,
    75888, 75888, 75888, 76932, 78965, 78965, 78965, 80036,
    80036, 80665, 80665, 82362, 82766, 83418, 84166, 84739,
    85728, 85728, 85732, 88031, 88585, 89560, 89980, 89980,
    90631, 90810, 93069, 93069, 93482, 93482, 93484, 95251,
    95540, 96837, 96837, 97508, 97604, 99115, 100186, 101187,
    101341, 102666, 102666, 102666, 102768, 102768, 106167, 106586,
    106987, 107152, 107949, 109957, 109957, 109957, 110583, 110584,
    111350, 112310, 112310, 112310, 112310, 114032, 117601, 117601,
    117627, 117627, 117627, 117627, 119144, 119144, 121898, 122317,
    122317, 122317, 122317, 122317, 122317, 122317, 122317, 122324,
];
/// thresholds indexed by lighting rank 1..=64 (MONO_THR[0] unused)
pub const MONO_THR: [u32; 65] = [
    0, 5205, 21955, 39170, 55005, 72717, 89351, 105957,
    122107, 140047, 157103, 172874, 189296, 206159, 223443, 239499,
    256335, 273100, 288904, 306435, 323268, 339281, 355902, 372155,
    388760, 405808, 421643, 439362, 455989, 472596, 488753, 505225,
    521218, 538055, 554660, 571416, 588363, 601151, 621304, 638078,
    654270, 666991, 687309, 704364, 721071, 733896, 754408, 771397,
    786776, 800212, 819396, 836678, 854371, 866987, 883354, 902509,
    921351, 932655, 950102, 971353, 988601, 999859, 1018230, 1038545,
    1054124,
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
    let (r, g, b) = ((c >> 16 & 255) as usize, (c >> 8 & 255) as usize, (c & 255) as usize);
    let sum = MONO_T_R[r] + MONO_T_G[g] + MONO_T_B[b];
    sum >= MONO_THR[MONO_RANK[ty.rem_euclid(8) as usize][tx.rem_euclid(8) as usize] as usize]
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
                            o.set(x, y, translate.pixel_hole_zero(&sl.s, &o, v)?);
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
                            let d = translate.pixel_hole_zero(&o, &sl.s, v)?;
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
        // the measured pipeline: nonzero extents, the source rectangle anywhere.
        // any format pair filters in byte space: sources expand to bytes by the format's
        // rule (16 bpp by plain shifts, MEASURED ht16i), the output quantizes through the
        // biased 5 bit matrices of `halftone_destbytes` (MEASURED ht16j)
        if w == 0 || h == 0 || sw == 0 || sh == 0 {
            return Err(Fail::Unmodeled(open::GDI_STRETCH_HALFTONE_MISC));
        }
        // MEASURED (htneg probe): a negative extent mirrors its axis — the transfer is the
        // positive one of the normalized rectangles when the source and destination signs
        // agree, mirrored when they differ; negative rectangles shift by their size + 1
        let (flipx, flipy) = ((w < 0) != (sw < 0), (h < 0) != (sh < 0));
        let (x, w) = if w < 0 { (x.wrapping_add(w).wrapping_add(1), w.wrapping_neg()) } else { (x, w) };
        let (y, h) = if h < 0 { (y.wrapping_add(h).wrapping_add(1), h.wrapping_neg()) } else { (y, h) };
        let (sx, sw) = if sw < 0 { (sx.wrapping_add(sw).wrapping_add(1), sw.wrapping_neg()) } else { (sx, sw) };
        let (sy, sh) = if sh < 0 { (sy.wrapping_add(sh).wrapping_add(1), sh.wrapping_neg()) } else { (sy, sh) };
        let sxq = |i: i32| sx.wrapping_add(if flipx { sw.wrapping_sub(1).wrapping_sub(i) } else { i });
        let syq = |i: i32| sy.wrapping_add(if flipy { sh.wrapping_sub(1).wrapping_sub(i) } else { i });
        hit(clause::GDI_STRETCH_HALFTONE);
        let mixed = (w > sw && sh > h) || (h > sh && sw > w);
        if mixed {
            // MEASURED (issue #655's impulse and kernel probes): a mixed enlarge-and-reduce
            // stretch reduces the shrinking axis first, sharpens each axis at the sampled
            // resolution and only then enlarges — but only when the reduction is steep enough
            // (1.5 source pixels per pixel, or the other axis doubling against a halving one);
            // a milder one picks single source pixels. The colour-count scan that decides
            // the filtered branch of sources over 2304 pixels is unmeasured here.
            if i64::from(sw).wrapping_mul(i64::from(sh)) > 2304 {
                return Err(Fail::Unmodeled(open::GDI_STRETCH_HALFTONE_MISC));
            }
            return self.stretch_halftone_mixed(k, x, y, w, h, ks, sx, sy, sw, sh, rop);
        }
        let xw = halftone_axis(sw, w);
        let yw = halftone_axis(sh, h);
        let (sx_shrinks, sy_shrinks) = (sw > w, sh > h);
        // MEASURED (stretch golden ht-random-*): byte 3 of 32 bpp comes out zero, not filtered
        let bytes = 3usize;
        let wi = usize::try_from(w).unwrap_or_default();
        let hi = usize::try_from(h).unwrap_or_default();
        let (dbpp, df565, dpal) = (dest.s.bpp, dest.s.f565, dest.s.pal.clone());
        let mut tmp = Surf::new(w, h, dbpp, df565, true, dpal);
        let px = |v: [u8; 3], c: usize| i64::from(v.get(c).copied().unwrap_or(0));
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
                            let v = halftone_srcbytes(src, sxq(rx), syq(i32::try_from(j).unwrap_or_default()));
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
                    tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), halftone_destbytes(&tmp, [outb[0], outb[1], outb[2]], x.wrapping_add(i32::try_from(ox).unwrap_or_default()), y.wrapping_add(i32::try_from(oy).unwrap_or_default())));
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
                                let v = halftone_srcbytes(src, sxq(rx), syq(ry));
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
                    tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), halftone_destbytes(&tmp, [outb[0], outb[1], outb[2]], x.wrapping_add(i32::try_from(ox).unwrap_or_default()), y.wrapping_add(i32::try_from(oy).unwrap_or_default())));
                }
            }
        }
        let temp = Slot::new(tmp);
        Self::paint(filled_mut(&mut self.slots, k)?, (x, y, w, h), Some((&temp, 0, 0)), rop, false)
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
    fn stretch_halftone_mixed(&mut self, k: usize, x: i32, y: i32, w: i32, h: i32, ks: usize, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> Res<bool> {
        let dest = filled(&self.slots, k)?;
        let src = &filled(&self.slots, ks)?.s;
        let bytes = 3usize;
        let (dest_bpp, dest_f565, dest_pal) = (dest.s.bpp, dest.s.f565, dest.s.pal.clone());
        let mut tmp = Surf::new(w, h, dest_bpp, dest_f565, true, dest_pal);
        let wi = usize::try_from(w).unwrap_or_default();
        let hi = usize::try_from(h).unwrap_or_default();
        let halved = (w > sw && h.wrapping_mul(2) <= sh) || (h > sh && w.wrapping_mul(2) <= sw);
        let cap = (h < sh && h.wrapping_mul(3).wrapping_add(2) <= sh.wrapping_mul(2)) || (w < sw && w.wrapping_mul(3).wrapping_add(2) <= sw.wrapping_mul(2));
        let native = halved || cap || w.wrapping_mul(h) < sw.wrapping_mul(sh);
        if !native {
            // the mild case: single source pixels — the shrinking axis takes the last source
            // centre before the footprint's right edge, the growing one the centre sample
            for oy in 0..hi {
                for ox in 0..wi {
                    let o32 = |v: usize| i32::try_from(v).unwrap_or_default();
                    let xi = if w > sw {
                        o32(ox).wrapping_mul(2).wrapping_add(1).wrapping_mul(sw).wrapping_sub(1).checked_div(w.wrapping_mul(2)).unwrap_or_default()
                    } else {
                        (o32(ox).wrapping_add(1).wrapping_mul(2).wrapping_mul(sw).wrapping_sub(w)).checked_div(w.wrapping_mul(2)).unwrap_or_default()
                    };
                    let yi = if h > sh {
                        o32(oy).wrapping_mul(2).wrapping_add(1).wrapping_mul(sh).wrapping_sub(1).checked_div(h.wrapping_mul(2)).unwrap_or_default()
                    } else {
                        (o32(oy).wrapping_add(1).wrapping_mul(2).wrapping_mul(sh).wrapping_sub(h)).checked_div(h.wrapping_mul(2)).unwrap_or_default()
                    };
                    let sb = halftone_srcbytes(src, sx.wrapping_add(xi.clamp(0, sw.wrapping_sub(1))), sy.wrapping_add(yi.clamp(0, sh.wrapping_sub(1))));
                    tmp.set(o32(ox), o32(oy), halftone_destbytes(&tmp, sb, x.wrapping_add(o32(ox)), y.wrapping_add(o32(oy))));
                }
            }
            let temp = Slot::new(tmp);
            return Self::paint(filled_mut(&mut self.slots, k)?, (x, y, w, h), Some((&temp, 0, 0)), rop, false);
        }
        let (sample_w, sample_h) = (sw.min(w), sh.min(h));
        let xw = halftone_axis(sw, sample_w);
        let yw = halftone_axis(sh, sample_h);
        let swi = usize::try_from(sample_w).unwrap_or_default();
        let shi = usize::try_from(sample_h).unwrap_or_default();
        // the source rectangle copied to memory-order channel triples: the mild native case
        // (no axis halved or capped while the area shrinks) despeckles exact checkers first
        let (swu, shu) = (usize::try_from(sw).unwrap_or_default(), usize::try_from(sh).unwrap_or_default());
        let mut rect = vec![[0u8; 3]; swu.wrapping_mul(shu)];
        for ry in 0..shu {
            for rx in 0..swu {
                let v = halftone_srcbytes(src, sx.wrapping_add(i32::try_from(rx).unwrap_or_default()), sy.wrapping_add(i32::try_from(ry).unwrap_or_default()));
                if let Some(p) = rect.get_mut(ry.wrapping_mul(swu).wrapping_add(rx)) {
                    *p = [v.first().copied().unwrap_or(0), v.get(1).copied().unwrap_or(0), v.get(2).copied().unwrap_or(0)];
                }
            }
        }
        // the despeckle is the small sources' first step: above 2,304 pixels the mild case
        // is the plain reduced engine instead (MEASURED, issue #655)
        if !halved && !cap && swu.wrapping_mul(shu) <= 2304 {
            halftone_despeckle(&mut rect, swu, shu);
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
        // enlarge: a single 2D sum over both axes' taps at Q^2 scale, rounded half up at the end
        let xt = halftone_enlarge_axis(sample_w, w);
        let yt = halftone_enlarge_axis(sample_h, h);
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
                tmp.set(i32::try_from(ox).unwrap_or_default(), i32::try_from(oy).unwrap_or_default(), halftone_destbytes(&tmp, [outb[0], outb[1], outb[2]], x.wrapping_add(i32::try_from(ox).unwrap_or_default()), y.wrapping_add(i32::try_from(oy).unwrap_or_default())));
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
                    // (two-row tiles are the measured mono_brush_realize rule below)
                    super::approx(open::GDI_BRUSH_MONOPATTERN)?;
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
                let mut rows = vec![vec![0u8; p.stride]; p.h as usize];
                for (y, row) in bits.iter().enumerate() {
                    for (x, &b) in row.iter().enumerate() {
                        if b != 0 {
                            rows[y][x / 8] |= 0x80 >> (x % 8);
                        }
                    }
                }
                Some(Surf { rows, ..p.clone() })
            }
            _ => None,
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
                            translate.pixel_hole_zero(&s.s, &d.s, v)?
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
                            mono_pattern_pixel(realized.as_ref().unwrap_or(p), &d.s, general_pattern, d.org, (px, py), span_left(px, py))
                        } else {
                            0
                        }
                    }
                    Brush::Pattern(p) if pattern_used => {
                        let tx = px.wrapping_sub(d.org.0).rem_euclid(p.w);
                        let ty = py.wrapping_sub(d.org.1).rem_euclid(p.h);
                        let v = p.get(tx, ty);
                        if d.s.bpp == 1 && !d.s.pal.contains(&p.to_rgb(v)) {
                            // MEASURED (npat-*): not the nearest color — the pixel is dithered
                            // against MONO_DITHER_THR at the tile position. FITTED luminance.
                            let lit = mono_dither_lit(p.to_rgb(v), tx, ty);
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
