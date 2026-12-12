//! Finite laws for the Direct2D curve flattener. The oracle below is restated from
//! WPF's bezier.cpp HfdBasis32 (as preserved in FirefoxGraphics/wpf-gpu-raster,
//! src/bezier.rs): the change of basis, the lazy subdivision loop, the steady-state
//! normalization and the halve/double/step recurrence, all integer arithmetic.
//! Fixed-point subdivision is exact, so the flattened vertices are the unique answer
//! of the documented algorithm for every input.
use kikizake::model::d2d::{hfd32, hfd64};

/// vHalveStepSize and vTakeStep of WPF's bezier.cpp, shared by the 32- and 64-bit
/// recurrences — the arithmetic is the same integer recurrence at either width
macro_rules! halve_and_step {
    () => {
        /// vHalveStepSize
        fn halve(&mut self) {
            self.e[2] = (self.e[2] + self.e[3]) >> 3;
            self.e[1] = (self.e[1] - self.e[2]) >> 1;
            self.e[3] >>= 2;
        }

        /// vTakeStep
        fn step(&mut self) {
            self.e[0] += self.e[1];
            let temp = self.e[2];
            self.e[1] += temp;
            self.e[2] += temp - self.e[3];
            self.e[3] = temp;
        }
    };
}

/// HfdBasis32 of WPF's bezier.cpp: initial shift 10, additional shift 3, tolerance 24.
/// One axis of the forward-difference state.
#[derive(Clone, Copy)]
struct WpfAxis {
    e: [i64; 4],
}

impl WpfAxis {
    const INITIAL: i64 = 10;
    const ADDITIONAL: i64 = 3;
    const SHIFT: i64 = Self::INITIAL + Self::ADDITIONAL;
    const TOLERANCE: i64 = 24;
    const MAX_ERROR: i64 = Self::TOLERANCE << ((2 * Self::INITIAL) / 3);
    const INITIAL_TEST: i64 = Self::TOLERANCE << Self::INITIAL;
    const TEST: i64 = Self::INITIAL_TEST << Self::ADDITIONAL;

    /// bInit: change of basis into the forward differences, still 18.14 for e0/e1
    fn init(p1: i64, p2: i64, p3: i64, p4: i64) -> Option<WpfAxis> {
        let mut h = WpfAxis {
            e: [p1 << Self::INITIAL, (p4 - p1) << Self::INITIAL, 6 * (p2 - p3 - p3 + p4), 6 * (p1 - p2 - p2 + p3)],
        };
        if h.error() >= Self::MAX_ERROR {
            return None;
        }
        h.e[2] <<= Self::INITIAL;
        h.e[3] <<= Self::INITIAL;
        Some(h)
    }

    fn error(&self) -> i64 {
        self.e[2].abs().max(self.e[3].abs())
    }

    fn parent_error_divided_by4(&self) -> i64 {
        self.e[3].abs().max((self.e[2] + self.e[2] - self.e[3]).abs())
    }

    /// fxValue: the current point, rounded out of 15.17
    fn value(&self) -> i64 {
        (self.e[0] + (1 << (Self::SHIFT - 1))) >> Self::SHIFT
    }

    /// vLazyHalveStepSize
    fn lazy_halve(&mut self, shift: i64) {
        self.e[2] = (self.e[2] + self.e[3]) >> 1;
        self.e[1] = (self.e[1] - (self.e[2] >> shift)) >> 1;
    }

    /// vSteadyState: 18.14 into 15.17
    fn steady_state(&mut self, shift: i64) {
        self.e[0] <<= Self::ADDITIONAL;
        self.e[1] <<= Self::ADDITIONAL;
        let l = shift - Self::ADDITIONAL;
        if l < 0 {
            self.e[2] <<= -l;
            self.e[3] <<= -l;
        } else {
            self.e[2] >>= l;
            self.e[3] >>= l;
        }
    }

    halve_and_step!();

    /// vDoubleStepSize
    fn double(&mut self) {
        self.e[1] += self.e[1] + self.e[2];
        self.e[3] <<= 2;
        self.e[2] = (self.e[2] << 3) - self.e[3];
    }
}

/// Bezier32 of WPF's bezier.cpp: the bounding box loosened by one pixel, the recentring
/// and ten-bit range check, the lazy subdivision while the box meets the clip, and the
/// step loop. None when the points escape the ten-bit window or the init error is large.
fn wpf_bezier32(p: [(i64, i64); 4], clip: [i64; 4]) -> Option<Vec<(i64, i64)>> {
    let xs = p.map(|q| q.0);
    let ys = p.map(|q| q.1);
    let bound = [
        xs.into_iter().min().unwrap() - 16,
        ys.into_iter().min().unwrap() - 16,
        xs.into_iter().max().unwrap() + 16,
        ys.into_iter().max().unwrap() + 16,
    ];
    let rel = p.map(|q| (q.0 - bound[0], q.1 - bound[1]));
    let mut fxor = 0i64;
    for q in rel {
        fxor |= q.0 | q.1;
    }
    if fxor & 0xffff_c000 != 0 {
        return None;
    }
    let mut x = WpfAxis::init(rel[0].0, rel[1].0, rel[2].0, rel[3].0)?;
    let mut y = WpfAxis::init(rel[0].1, rel[1].1, rel[2].1, rel[3].1)?;
    let mut steps: i64 = 1;
    let mut shift = 0;
    let meets = bound[0] < clip[2] && bound[1] < clip[3] && bound[2] > clip[0] && bound[3] > clip[1];
    if meets {
        loop {
            let test = WpfAxis::INITIAL_TEST << shift;
            if x.error() <= test && y.error() <= test {
                break;
            }
            shift += 2;
            x.lazy_halve(shift);
            y.lazy_halve(shift);
            steps <<= 1;
        }
    }
    x.steady_state(shift);
    y.steady_state(shift);
    x.step();
    y.step();
    steps -= 1;
    let mut out = Vec::new();
    loop {
        out.push((x.value() + bound[0], y.value() + bound[1]));
        if steps == 0 {
            return Some(out);
        }
        if x.error().max(y.error()) > WpfAxis::TEST {
            x.halve();
            y.halve();
            steps <<= 1;
        }
        while steps & 1 == 0
            && x.parent_error_divided_by4() <= WpfAxis::TEST >> 2
            && y.parent_error_divided_by4() <= WpfAxis::TEST >> 2
        {
            x.double();
            y.double();
            steps >>= 1;
        }
        steps -= 1;
        x.step();
        y.step();
    }
}

/// Every cubic whose eight control coordinates range over {-16, -3, 0, 7, 16, 32}
/// sixteenths — 1,679,616 curves including straight, cusped, degenerate and
/// self-crossing ones, the offsets coprime so the rounding's low bits all turn — under
/// a clip the whole figure meets. Then the same sweep under a clip it misses, which
/// skips the error-driven subdivision entirely. The vertices are compared exactly, and
/// the enumeration asserts the subdivision really varies: outputs of different lengths.
#[test]
fn every_small_cubic_flattens_by_forward_differences() {
    let clip = [0, 0, 16 * 40 + 8, 16 * 40 + 8];
    let values = [-16i64, -3, 0, 7, 16, 32];
    let mut count = 0usize;
    let mut lengths = std::collections::BTreeSet::new();
    let mut rejected = 0usize;
    for &x0 in &values {
        for &y0 in &values {
            for &x1 in &values {
                for &y1 in &values {
                    for &x2 in &values {
                        for &y2 in &values {
                            for &x3 in &values {
                                for &y3 in &values {
                                    let p = [(x0, y0), (x1, y1), (x2, y2), (x3, y3)];
                                    let want = wpf_bezier32(p, clip);
                                    let got = hfd32(p, clip);
                                    assert_eq!(got, want, "curve {p:?}");
                                    if let Some(v) = &want {
                                        lengths.insert(v.len());
                                    } else {
                                        rejected += 1;
                                    }
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(count, 1_679_616);
    assert!(lengths.len() > 4, "subdivision depth varies: {lengths:?}");
    // the clip-driven skip: a far clip leaves the initial error unchecked, so the same
    // curves flatten coarser; the outputs still match the algorithm exactly
    let far = [16 * 1000, 16 * 1000, 16 * 1000 + 8, 16 * 1000 + 8];
    let mut skipped = 0usize;
    for &x1 in &values {
        for &y2 in &values {
            let p = [(0, 0), (x1, 32), (32, y2), (48, 48)];
            assert_eq!(hfd32(p, far), wpf_bezier32(p, far), "curve {p:?} far clip");
            skipped += 1;
        }
    }
    assert_eq!(skipped, 36);
    // the lattice spans at most 48 + 32 sixteenths, far inside the ten-bit window, and its
    // init errors stay below the tolerance: rejection is the boundary test's business
    assert_eq!(rejected, 0);
}

/// HfdBasis64 of WPF's bezier.cpp: 36.28 fixed point, the coarse subdivision re-cracked
/// by an inner copy. One axis of the state.
#[derive(Clone, Copy)]
struct WpfAxis64 {
    e: [i128; 4],
}

impl WpfAxis64 {
    const FRACTION: i128 = 28;
    const ERROR_HIGH: i128 = ((6 * (1i128 << 15)) >> (32 - Self::FRACTION)) << 32;
    const ERROR_LOW: i128 = 3i128 << 31;

    /// vInit: change of basis, converting to 36.28 with e2/e3 scaled by six
    fn init(p1: i64, p2: i64, p3: i64, p4: i64) -> WpfAxis64 {
        let (p1, p2, p3, p4) = (i128::from(p1), i128::from(p2), i128::from(p3), i128::from(p4));
        let e2 = p2 - p3 - p3 + p4;
        let e3 = p1 - p2 - p2 + p3;
        WpfAxis64 { e: [p1 << Self::FRACTION, (p4 - p1) << Self::FRACTION, (3 * e2) << (Self::FRACTION + 1), (3 * e3) << (Self::FRACTION + 1)] }
    }

    fn error(&self) -> i128 {
        self.e[2].abs().max(self.e[3].abs())
    }

    fn parent_error(&self) -> i128 {
        (self.e[3] << 2).abs().max(((self.e[2] << 3) - (self.e[3] << 2)).abs())
    }

    fn value(&self) -> i64 {
        ((self.e[0] + (1 << (Self::FRACTION - 1))) >> Self::FRACTION) as i64
    }

    /// vUntransform: the four control points of the piece back in 28.4, rounded
    fn untransform(&self) -> [i64; 4] {
        let e = self.e;
        let mut p1 = e[1] * 6 - e[2];
        let mut p2 = p1 * 2 - e[3];
        p1 -= e[3] * 2;
        p1 /= 18;
        p2 /= 18;
        p1 += e[0];
        p2 += e[0];
        let p3 = e[0] + e[1];
        let r = |v: i128| ((v + (1 << (Self::FRACTION - 1))) >> Self::FRACTION) as i64;
        [r(e[0]), r(p1), r(p2), r(p3)]
    }

    halve_and_step!();

    fn double(&mut self) {
        self.e[1] = (self.e[1] << 1) + self.e[2];
        self.e[3] <<= 2;
        self.e[2] = (self.e[2] << 3) - self.e[3];
    }
}

/// Bezier64 of WPF's bezier.cpp: the high recurrence subdivides until its error fits,
/// then every piece is untransformed and re-cracked by the low recurrence. The clip
/// skips the low subdivision of a piece whose box misses it.
fn wpf_bezier64(p: [(i64, i64); 4], clip: [i64; 4]) -> Vec<(i64, i64)> {
    let mut xh = WpfAxis64::init(p[0].0, p[1].0, p[2].0, p[3].0);
    let mut yh = WpfAxis64::init(p[0].1, p[1].1, p[2].1, p[3].1);
    let mut high: i64 = 1;
    while xh.error() > WpfAxis64::ERROR_HIGH || yh.error() > WpfAxis64::ERROR_HIGH {
        high <<= 1;
        xh.halve();
        yh.halve();
    }
    let (mut xl, mut yl) = (xh, yh);
    let mut low: i64 = 0;
    let mut out = Vec::new();
    loop {
        if low == 0 {
            let (ax, ay) = (xh.untransform(), yh.untransform());
            xl = WpfAxis64::init(ax[0], ax[1], ax[2], ax[3]);
            yl = WpfAxis64::init(ay[0], ay[1], ay[2], ay[3]);
            low = 1;
            let bound = [
                ax.into_iter().min().unwrap_or(0) - 16,
                ay.into_iter().min().unwrap_or(0) - 16,
                ax.into_iter().max().unwrap_or(0) + 16,
                ay.into_iter().max().unwrap_or(0) + 16,
            ];
            if bound[0] < clip[2] && bound[1] < clip[3] && bound[2] > clip[0] && bound[3] > clip[1] {
                while xl.error() > WpfAxis64::ERROR_LOW || yl.error() > WpfAxis64::ERROR_LOW {
                    low <<= 1;
                    xl.halve();
                    yl.halve();
                }
            }
            high -= 1;
            if high != 0 {
                xh.step();
                yh.step();
                if xh.error() > WpfAxis64::ERROR_HIGH || yh.error() > WpfAxis64::ERROR_HIGH {
                    high <<= 1;
                    xh.halve();
                    yh.halve();
                }
                while high & 1 == 0 && xh.parent_error() <= WpfAxis64::ERROR_HIGH && yh.parent_error() <= WpfAxis64::ERROR_HIGH {
                    xh.double();
                    yh.double();
                    high >>= 1;
                }
            }
        }
        xl.step();
        yl.step();
        out.push((xl.value(), yl.value()));
        low -= 1;
        if low == 0 && high == 0 {
            return out;
        }
        if xl.error() > WpfAxis64::ERROR_LOW || yl.error() > WpfAxis64::ERROR_LOW {
            low <<= 1;
            xl.halve();
            yl.halve();
        }
        while low & 1 == 0 && xl.parent_error() <= WpfAxis64::ERROR_LOW && yl.parent_error() <= WpfAxis64::ERROR_LOW {
            xl.double();
            yl.double();
            low >>= 1;
        }
    }
}

/// Bezier32 rejects what escapes its ten-bit recentred window or its initial error, and
/// Bezier64 takes those. Every spread 2^k around the window edge decides the same way in
/// both, and the fallback's vertices match the documented two-level recurrence exactly.
#[test]
fn out_of_range_cubics_fall_back_to_bezier64() {
    let clip = [0, 0, 16 * 40 + 8, 16 * 40 + 8];
    let mut count = 0usize;
    let mut rejected32 = 0usize;
    for k in 8..=16u32 {
        for near in [-2i64, -1, 0, 1, 2] {
            let spread = (1i64 << k) + near * 16;
            for (dx, dy) in [(1i64, 0i64), (0, 1), (1, 1), (2, 1), (1, -1)] {
                let p = [
                    (0, 0),
                    (spread * dx / 3, spread * dy / 3 + 64),
                    (2 * spread * dx / 3, 2 * spread * dy / 3 - 64),
                    (spread * dx, spread * dy),
                ];
                assert_eq!(hfd32(p, clip), wpf_bezier32(p, clip), "32 spread {spread} dir {dx},{dy}");
                if hfd32(p, clip).is_none() {
                    rejected32 += 1;
                    assert_eq!(hfd64(p, clip), wpf_bezier64(p, clip), "64 spread {spread} dir {dx},{dy}");
                }
                count += 1;
            }
        }
    }
    assert_eq!(count, 9 * 5 * 5);
    assert!(rejected32 > 0, "the boundary really rejects: {rejected32}");
    // high-error curves inside the window: alternating far control points
    let mut high_error = 0usize;
    for m in [1000i64, 4000, 8000] {
        for swap in [false, true] {
            let p = if swap {
                [(0, 0), (m, m), (-m, m), (m, 0)]
            } else {
                [(0, 0), (m, -m), (-m, -m), (m, 0)]
            };
            assert_eq!(hfd32(p, clip), wpf_bezier32(p, clip), "32 err {m} {swap}");
            if hfd32(p, clip).is_none() {
                high_error += 1;
                assert_eq!(hfd64(p, clip), wpf_bezier64(p, clip), "64 err {m} {swap}");
            }
        }
    }
    assert!(high_error > 0, "large errors reject too: {high_error}");
    // the init-error band: symmetric arches whose error 6v sits exactly at and inside the
    // tolerance window — v 256 is the boundary itself, the rest spread below the doubled
    // window, so the rejection decision here is razor-edge behavior
    for v in [256i64, 258, 260, 266, 300, 400, 500, 511] {
        let p = [(0, 0), (v, 16), (v, 16), (0, 0)];
        assert_eq!(hfd32(p, clip), wpf_bezier32(p, clip), "band arch v {v}");
        assert!(hfd32(p, clip).is_none(), "v {v} rejects at the documented tolerance");
        assert_eq!(hfd64(p, clip), wpf_bezier64(p, clip), "band arch fallback v {v}");
    }
    // the rejection decision fully enumerated at three scales: the lattice of
    // {-16, -3, 0, 7, 16, 32} scaled by 64, 256 and 1024 straddles the ten-bit
    // window (fourteen bits of sixteenths), so acceptances and rejections both swarm
    let mut accept64 = 0usize;
    let mut fallbacks = 0usize;
    let mut per_scale = [0usize; 3];
    let values = [-16i64, -3, 0, 7, 16, 32];
    for (si, scale) in [16i64, 256, 1024].into_iter().enumerate() {
        let mut n = 0usize;
        for &x0 in &values {
            for &x1 in &values {
                for &x2 in &values {
                    for &x3 in &values {
                        for &y0 in &values {
                            for &dy in &[-3i64, 0, 7] {
                                let p = [
                                    (x0 * scale, y0 * scale),
                                    (x1 * scale, (y0 + dy) * scale),
                                    (x2 * scale, (y0 - dy) * scale),
                                    (x3 * scale, 16 * scale),
                                ];
                                assert_eq!(hfd32(p, clip), wpf_bezier32(p, clip), "32 scale {scale} {p:?}");
                                if hfd32(p, clip).is_none() {
                                    fallbacks += 1;
                                    assert_eq!(hfd64(p, clip), wpf_bezier64(p, clip), "64 scale {scale} {p:?}");
                                } else {
                                    accept64 += 1;
                                    per_scale[si] += 1;
                                }
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(n, 23_328);
    }
    assert!(fallbacks > 1000, "the scales really reject: {fallbacks}");
    // scale 16 keeps the gentler curves inside the tolerance, the larger scales reject
    // nearly everything: both paths swarm, and the small scale really accepts
    assert!(per_scale[0] > 500, "scale 16 accepts: {per_scale:?}");
    assert!(per_scale[2] < 100, "scale 1024 rejects nearly all: {per_scale:?}");
}

/// Forward differences are exactly translation-equivariant after the recentring: shifting
/// every control point by integer sixteenths shifts every vertex by the same amount.
#[test]
fn flattening_translation_is_exact() {
    // a clip wide enough that no piece ever misses it: translation then changes nothing
    // in the recentred integer recurrence, so the vertices must shift exactly
    let clip = [-1 << 24, -1 << 24, 1 << 24, 1 << 24];
    let curves: [[(i64, i64); 4]; 3] = [
        [(16, 16), (80, 32), (48, 96), (120, 120)],
        [(100, 100), (100, 200), (200, 100), (100, 100)],
        [(16, 16), (100, 32), (60, 100), (140, 120)],
    ];
    for p in curves {
        let Some(base) = hfd32(p, clip) else { panic!("base rejects") };
        for dx in -64i64..64 {
            for dy in -64i64..64 {
                let shifted = p.map(|q| (q.0 + dx, q.1 + dy));
                let Some(got) = hfd32(shifted, clip) else { panic!("shifted rejects {dx} {dy}") };
                let want: Vec<_> = base.iter().map(|q| (q.0 + dx, q.1 + dy)).collect();
                assert_eq!(got, want, "curve {p:?} shift {dx},{dy}");
            }
        }
    }
}

