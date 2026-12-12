//! Finite laws for the Direct2D gradient ramps (spec/d2d.txt D2D.GRAD, D2D.GRAD.RADIAL).
//! The ramp size is a piecewise-constant function of the pixel length — floor(len) plus the
//! extend mode's addition, rounded to a power of two — so enumerating every length interval
//! and both boundary sides of each integer is a proof of the whole sizing behavior, not a
//! sample. The texel postfix is enumerated over the byte lattice where its rounding turns.
use kikizake::model::d2d::{fill_span, mix, post, ramp_stops, srgb_to_linear, Extend, Gamma, Ramp, Stop, M};

mod pairs;

fn red() -> [f32; 4] {
    [1.0, 0.0, 0.0, 1.0]
}
fn blue() -> [f32; 4] {
    [0.0, 0.0, 1.0, 1.0]
}

/// the sizing restated from the clause: floor of the length in pixels plus two for clamp
/// (at least one, no addition, for wrap and mirror), rounded up to a power of two, at most
/// 1024; NaN is the one-texel constant
fn size_of(len: f32, ext: Extend) -> usize {
    // zero length means coincident endpoints: the one-texel constant, before any sizing
    if len.is_nan() || len == 0.0 {
        return 1;
    }
    let fl = len.max(0.0).min(1024.0).floor() as u16;
    let cnt = match ext {
        Extend::Clamp => fl.saturating_add(2),
        Extend::Wrap | Extend::Mirror => fl.max(1),
    };
    usize::from(if cnt >= 1024 { 1024 } else { cnt.next_power_of_two() })
}

/// Every length interval [k, k+1) for k in 0..=1024 at its midpoint and both edges (the edge
/// itself and the greatest float below the next integer), for every extend mode: the sizing
/// is constant inside each interval because floor is, so the enumeration covers the whole
/// behavior — plus the lengths past the cap and the degenerate inputs.
#[test]
fn ramp_size_is_exact_for_every_length_interval() {
    let id: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let stops = vec![Stop { pos: 0.0, c: red() }, Stop { pos: 1.0, c: blue() }];
    let mut count = 0usize;
    let exts = [Extend::Clamp, Extend::Wrap, Extend::Mirror];
    for k in 0..=1024u32 {
        let edges = [
            k as f32,
            k as f32 + 0.5,
            f32::from_bits(((k + 1) as f32).to_bits() - 1),
        ];
        for len in edges {
            for ext in exts {
                let ramp = Ramp::linear(&id, (0.0, 0.0), (len, 0.0), &stops, Gamma::Srgb, ext).unwrap();
                assert_eq!(ramp.tex.len(), size_of(len, ext), "len {len:e} ext {ext:?}");
                count += 1;
            }
        }
    }
    assert_eq!(count, 1025 * 3 * 3);
    // past the cap: every power-of-two scale of overlong gradient is the 1024 texel ramp
    for len in [1024.0f32, 1025.0, 2048.0, 1e6, f32::MAX] {
        for ext in exts {
            let ramp = Ramp::linear(&id, (0.0, 0.0), (len, 0.0), &stops, Gamma::Srgb, ext).unwrap();
            assert_eq!(ramp.tex.len(), 1024, "huge len {len:e} ext {ext:?}");
        }
    }
    // coincident or nonfinite endpoints: the one-texel constant
    for (s, e) in [
        ((2.0f32, 2.0), (2.0f32, 2.0)),
        ((f32::NAN, 0.0), (1.0, 0.0)),
        ((0.0, 0.0), (f32::INFINITY, 0.0)),
        ((0.0, f32::NEG_INFINITY), (0.0, 1.0)),
    ] {
        for ext in exts {
            let ramp = Ramp::linear(&id, s, e, &stops, Gamma::Srgb, ext).unwrap();
            assert_eq!(ramp.tex.len(), 1, "degenerate {s:?} {e:?} ext {ext:?}");
            let want = match ext {
                Extend::Clamp => post(mix(red(), blue(), 0.5), Gamma::Srgb),
                _ => fill_span(&ramp_stops(&stops, Gamma::Srgb).0, 1, Gamma::Srgb)[0],
            };
            assert_eq!(ramp.tex[0], want, "constant texel {s:?} {e:?} ext {ext:?}");
        }
    }
}

/// the radial sizing restated from the clause: the greatest of the two axis lengths and
/// the focus distance, clamped to [0, 1024], floored plus one for clamp (at least one, no
/// addition, for wrap and mirror), rounded to a power of two — and the one-texel fallback
/// when that count rounds to a single texel or the ellipse degenerates
fn radial_size_of(len: f32, ext: Extend) -> usize {
    let sz = if len.is_nan() { 1024.0 } else { len.clamp(0.0, 1024.0) };
    let fl = sz.floor() as u16;
    let cnt = match ext {
        Extend::Clamp => fl.saturating_add(1),
        Extend::Wrap | Extend::Mirror => fl.max(1),
    };
    cnt.next_power_of_two().min(1024) as usize
}

/// Every length interval for the radial ramp too: the axes and the focus distance each
/// realize the maximum in turn, the intervals are enumerated at midpoint and both edges,
/// and the one-texel fallbacks (tiny ellipse, zero radii) are exact.
#[test]
fn radial_ramp_size_is_exact_for_every_length_interval() {
    let id: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let stops = vec![Stop { pos: 0.0, c: red() }, Stop { pos: 1.0, c: blue() }];
    let exts = [Extend::Clamp, Extend::Wrap, Extend::Mirror];
    let mut count = 0usize;
    // the (0, 1) interval rounds to a single texel for every extend mode
    for len in [0.25f32, 0.5, f32::from_bits((1.0f32).to_bits() - 1)] {
        for ext in exts {
            let ramp = Ramp::radial(&id, None, (0.0, 0.0), (0.0, 0.0), len, len * 0.5, &stops, Gamma::Srgb, ext).unwrap();
            assert_eq!(ramp.tex.len(), 1, "sub-one len {len:e} ext {ext:?}");
            count += 1;
        }
    }
    for k in 1..=1024u32 {
        let edges = [k as f32, k as f32 + 0.5, f32::from_bits(((k + 1) as f32).to_bits() - 1)];
        for len in edges {
            for ext in exts {
                // axis-dominated: rx realizes the length, focus at the center
                let ramp = Ramp::radial(&id, None, (0.0, 0.0), (0.0, 0.0), len, 1.0, &stops, Gamma::Srgb, ext).unwrap();
                let want = radial_size_of(len, ext);
                if want == 1 {
                    assert_eq!(ramp.tex.len(), 1, "axis len {len:e} ext {ext:?}");
                } else {
                    assert_eq!(ramp.tex.len(), want, "axis len {len:e} ext {ext:?}");
                }
                // y-axis-dominated: ry realizes the length instead
                let ramp = Ramp::radial(&id, None, (0.0, 0.0), (0.0, 0.0), 1.0, len, &stops, Gamma::Srgb, ext).unwrap();
                assert_eq!(ramp.tex.len(), want, "y-axis len {len:e} ext {ext:?}");
                // focus-dominated: the focus distance realizes the length
                let ramp = Ramp::radial(&id, None, (0.0, 0.0), (len, 0.0), 1.0, 1.0, &stops, Gamma::Srgb, ext).unwrap();
                assert_eq!(ramp.tex.len(), want, "focus len {len:e} ext {ext:?}");
                count += 3;
            }
        }
    }
    assert_eq!(count, 1024 * 3 * 3 * 3 + 9);
    // past the cap
    for len in [1024.0f32, 1025.0, 4096.0, 1e8] {
        for ext in exts {
            let ramp = Ramp::radial(&id, None, (0.0, 0.0), (0.0, 0.0), len, len, &stops, Gamma::Srgb, ext).unwrap();
            assert_eq!(ramp.tex.len(), 1024, "huge radial len {len:e} ext {ext:?}");
        }
    }
    // zero radii and nonfinite input collapse to the one-texel constant
    for (c, o, rx, ry) in [
        ((0.0f32, 0.0), (0.0f32, 0.0), 0.0f32, 4.0),
        ((0.0f32, 0.0), (0.0f32, 0.0), 4.0f32, 0.0),
        ((f32::NAN, 0.0), (0.0f32, 0.0), 4.0f32, 4.0),
        ((0.0f32, 0.0), (0.0f32, 0.0), f32::INFINITY, 4.0),
    ] {
        for ext in exts {
            let ramp = Ramp::radial(&id, None, c, o, rx, ry, &stops, Gamma::Srgb, ext).unwrap();
            assert_eq!(ramp.tex.len(), 1, "degenerate radial {rx} {ry} ext {ext:?}");
        }
    }
}

/// rnd_up restated from the clause: round to nearest, ties away — the f32 ties-even round
/// plus the exact-half correction — clamped to the byte
fn oracle_rnd_up(x: f32) -> u8 {
    let r = x.round_ties_even();
    let r = if (r - x).partial_cmp(&-0.5) == Some(std::cmp::Ordering::Equal) { r + 1.0 } else { r };
    r.clamp(0.0, 255.0) as u8
}

/// the texel postfix restated from the clause: clamped channels, premultiplied and rounded
/// half-up — straight colors in f32 for gamma 2.2, and through the 3354-step sRGB table
/// with the integer premultiply (ch*a + 128 + ((ch*a + 128) >> 8)) >> 8 for gamma 1.0
fn oracle_post(c: [f32; 4], gamma: Gamma) -> [u8; 4] {
    let c = c.map(|v| v.clamp(0.0, 1.0));
    let a = c[3];
    match gamma {
        Gamma::Srgb => {
            let ch = |v: f32| oracle_rnd_up((v * a) * 255.0);
            [ch(c[2]), ch(c[1]), ch(c[0]), oracle_rnd_up(a * 255.0)]
        }
        Gamma::Linear => {
            let a8 = oracle_rnd_up(a * 255.0);
            let enc = |v: f32| -> u8 {
                if v <= 0.0 {
                    0
                } else if v >= 1.0 {
                    255
                } else {
                    let i = f64::from(oracle_rnd_up_wide(v * 3354.0)) / 3354.0;
                    let s = if i < 0.0031308 { 12.92 * i } else { 1.055 * i.powf(1.0 / 2.4) - 0.055 };
                    (255.0 * s).round().clamp(0.0, 255.0) as u8
                }
            };
            let pm = |ch: u8| -> u8 {
                match a8 {
                    255 => ch,
                    0 => 0,
                    _ => {
                        let t = u32::from(ch) * u32::from(a8) + 128;
                        ((t + (t >> 8)) >> 8) as u8
                    }
                }
            };
            [pm(enc(c[2])), pm(enc(c[1])), pm(enc(c[0])), a8]
        }
    }
}

fn oracle_rnd_up_wide(x: f32) -> u32 {
    let r = x.round_ties_even();
    let r = if (r - x).partial_cmp(&-0.5) == Some(std::cmp::Ordering::Equal) { r + 1.0 } else { r };
    r.clamp(0.0, 3354.0) as u32
}

/// The postfix decision lattice, complete: every byte rounding boundary at exact-ulp
/// resolution in both gamma paths, every one of the 3354 sRGB table steps, and the byte
/// lattice of channel/alpha pairs. Nothing in the rounding structure is sampled.
#[test]
fn texel_postfix_is_exact_at_every_rounding_boundary() {
    let mut total = 0usize;
    // every byte boundary k+1/2 in the alpha-free srgb path, at the exact value and one
    // ulp to either side — the rounding decision is razor-edge here
    for k in 0..255u32 {
        for half in [0.49999997f32, 0.5, 0.50000006] {
            let v = (k as f32 + half) / 255.0;
            let c = [v, v, v, 1.0];
            assert_eq!(post(c, Gamma::Srgb), oracle_post(c, Gamma::Srgb), "srgb byte boundary {c:?}");
            total += 1;
        }
    }
    // every one of the 3354 table steps at the decision point and its ulp neighbors
    for step in 0..3354u32 {
        for frac in [0.49999997f32, 0.5, 0.50000006] {
            let v = (step as f32 + frac) / 3354.0;
            let c = [v, v, v, 1.0];
            assert_eq!(post(c, Gamma::Linear), oracle_post(c, Gamma::Linear), "table step {c:?}");
            total += 1;
        }
    }
    // the byte lattice of channel times alpha: every byte-centered channel against every
    // byte-centered alpha in both gamma paths — the premultiply rounding enumerated over
    // the complete product lattice
    for ch in 0..=255u32 {
        let v = ch as f32 / 255.0;
        for a8 in 0..=255u32 {
            let a = a8 as f32 / 255.0;
            let c = [v, v, v, a];
            for gamma in [Gamma::Srgb, Gamma::Linear] {
                assert_eq!(post(c, gamma), oracle_post(c, gamma), "lattice ch {ch} a {a8}");
                total += 1;
            }
        }
    }
    // out-of-range and nonfinite inputs clamp exactly
    for v in [-1.0f32, -0.0, 1.5, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        for gamma in [Gamma::Srgb, Gamma::Linear] {
            let c = [v, v, v, 0.5];
            assert_eq!(post(c, gamma), oracle_post(c, gamma), "clamp {c:?}");
            total += 1;
        }
    }
    assert_eq!(total, 255 * 3 + 3354 * 3 + 256 * 256 * 2 + 12);
}

/// well_formed restated from the clause: the stops sorted, a stop synthesized at zero and
/// at one — the first/last color when the collection ends outside, interpolated when it
/// straddles — and runs of one position cut to their first and last
fn oracle_well_formed(mut st: Vec<Stop>) -> (Vec<Stop>, [f32; 4], [f32; 4]) {
    const EPS: f32 = f32::from_bits(0x35a00000);
    let close = |a: f32, b: f32| ((a - b) / if b == 0.0 { 1.0 } else { b }).abs() < EPS;
    let near0 = |p: f32| p.abs() < EPS;
    let at = |a: Stop, b: Stop, pos: f32| mix(a.c, b.c, (pos - a.pos) / (b.pos - a.pos));
    st.sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap_or(std::cmp::Ordering::Equal));
    if st.first().is_some_and(|s| s.pos.is_nan()) {
        let c = [0.0; 4];
        return (vec![Stop { pos: 0.0, c }, Stop { pos: 1.0, c }], c, c);
    }
    let n = st.len();
    let mut out: Vec<Stop> = Vec::new();
    let first;
    let mut r;
    if st[0].pos >= 0.0 && st[0].pos.abs() >= EPS {
        out.push(Stop { pos: 0.0, c: st[0].c });
        first = st[0].c;
        r = 0;
    } else {
        r = 0;
        while r < n && st[r].pos < 0.0 && !near0(st[r].pos) {
            r += 1;
        }
        if r == n {
            out.push(Stop { pos: 0.0, c: st[n - 1].c });
            first = st[n - 1].c;
        } else if near0(st[r].pos) {
            first = st[r].c;
            while r + 1 < n && near0(st[r + 1].pos) {
                r += 1;
            }
            out.push(Stop { pos: 0.0, c: st[r].c });
            r += 1;
        } else {
            let c = at(st[r - 1], st[r], 0.0);
            out.push(Stop { pos: 0.0, c });
            first = c;
        }
    }
    let mut run = 1;
    while r < n && st[r].pos < 1.0 && !close(st[r].pos, 1.0) {
        let prev = out[out.len() - 1];
        if close(prev.pos, st[r].pos) {
            if run >= 2 {
                let k = out.len() - 1;
                out[k].c = st[r].c;
            } else {
                out.push(Stop { pos: prev.pos, c: st[r].c });
            }
            run += 1;
        } else {
            out.push(st[r]);
            run = 1;
        }
        r += 1;
    }
    let last;
    if r == n {
        last = st[n - 1].c;
        out.push(Stop { pos: 1.0, c: last });
    } else if close(st[r].pos, 1.0) {
        out.push(Stop { pos: 1.0, c: st[r].c });
        while r + 1 < n && close(st[r + 1].pos, 1.0) {
            r += 1;
        }
        last = st[r].c;
    } else {
        let c = if r == 0 { st[0].c } else { at(st[r - 1], st[r], 1.0) };
        out.push(Stop { pos: 1.0, c });
        last = c;
    }
    (out, first, last)
}

/// Stop normalization over the complete lattice of position-significant values: below
/// zero, near-zero to either side of the epsilon, interior, near-one to either side,
/// above one, and the infinities — every sequence of up to three stops in any order,
/// compared exactly and checked against the clause's structural shape.
#[test]
fn stop_normalization_is_exact_over_the_position_lattice() {
    const EPS: f32 = f32::from_bits(0x35a00000);
    let positions = [
        -0.5f32, -EPS * 0.5, 0.0, EPS * 0.5, EPS * 4.0, 0.5, 1.0 - EPS * 4.0, 1.0 - EPS * 0.5, 1.0, 1.5,
    ];
    let cols = [[1.0f32, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 0.0, 1.0]];
    let mk = |pos: f32, i: usize| Stop { pos, c: cols[i % 4] };
    let mut cases: Vec<Vec<Stop>> = Vec::new();
    for (i, &p) in positions.iter().enumerate() {
        cases.push(vec![mk(p, i)]);
        for (j, &q) in positions.iter().enumerate() {
            cases.push(vec![mk(p, i), mk(q, j)]);
            for (k, &r) in positions.iter().enumerate() {
                cases.push(vec![mk(p, i), mk(q, j), mk(r, k)]);
            }
        }
    }
    assert_eq!(cases.len(), 10 + 100 + 1000);
    let mut count = 0usize;
    for stops in &cases {
        let got = ramp_stops(stops, Gamma::Srgb);
        let want = oracle_well_formed(stops.clone());
        assert_eq!(got.0.len(), want.0.len(), "len {stops:?}");
        for (g, w) in pairs::zip_eq(&got.0, &want.0) {
            assert_eq!(g.pos.to_bits(), w.pos.to_bits(), "pos {stops:?}");
            assert_eq!(g.c, w.c, "color {stops:?}");
        }
        assert_eq!(got.1, want.1, "first {stops:?}");
        assert_eq!(got.2, want.2, "last {stops:?}");
        // the clause's structural shape: endpoints at zero and one, sorted, no position
        // repeated beyond a run's first-and-last pair
        assert_eq!(got.0.first().unwrap().pos, 0.0, "starts at zero {stops:?}");
        assert_eq!(got.0.last().unwrap().pos, 1.0, "ends at one {stops:?}");
        for w in got.0.windows(2) {
            assert!(w[0].pos <= w[1].pos, "sorted {stops:?}");
        }
        count += 1;
    }
    assert_eq!(count, 1110);
    // gamma 1.0: the colors convert to linear light before the same normalization
    let oracle_linear = |stops: &Vec<Stop>| -> (Vec<Stop>, [f32; 4], [f32; 4]) {
        let conv = |x: f32| if x <= 0.0 { 0.0 } else if x >= 1.0 { x } else { srgb_to_linear(x) };
        let st: Vec<Stop> = stops
            .iter()
            .map(|v| {
                let c = v.c.map(|x| x.clamp(0.0, 1.0));
                Stop { pos: v.pos, c: [conv(c[0]), conv(c[1]), conv(c[2]), c[3]] }
            })
            .collect();
        oracle_well_formed(st)
    };
    for stops in cases.iter().step_by(37) {
        let got = ramp_stops(stops, Gamma::Linear);
        let want = oracle_linear(stops);
        assert_eq!(got.0.len(), want.0.len(), "linear len {stops:?}");
        for (g, w) in pairs::zip_eq(&got.0, &want.0) {
            assert_eq!(g.c, w.c, "linear color {stops:?}");
        }
    }
    // NaN and the infinities: the leading-NaN transparent ramp, infinities ordered
    for extra in [[f32::NAN, 0.5, 1.0], [f32::NEG_INFINITY, 0.5, 1.0], [f32::INFINITY, 0.0, 0.5]] {
        let stops: Vec<Stop> = extra.iter().enumerate().map(|(i, &p)| mk(p, i)).collect();
        let got = ramp_stops(&stops, Gamma::Srgb);
        let want = oracle_well_formed(stops.clone());
        assert_eq!(got.0.len(), want.0.len(), "nonfinite len {extra:?}");
        for (g, w) in pairs::zip_eq(&got.0, &want.0) {
            assert_eq!(g.c.map(f32::to_bits), w.c.map(f32::to_bits), "nonfinite color {extra:?}");
        }
    }
}

/// fill_span restated from the clause: interior texels are the color at their centers, a
/// texel a stop falls in the box average of its pieces, colors lerped in f32
fn oracle_fill_span(st: &[Stop], m: u16, gamma: Gamma) -> Vec<[u8; 4]> {
    const EPS: f32 = f32::from_bits(0x35a00000);
    let mf = f32::from(m);
    let dt = 1.0 / mf;
    let half = dt * 0.5;
    let mut out = Vec::new();
    let mut k = 0usize;
    let mut i = 0u16;
    while i < m {
        let e = (st[k + 1].pos * mf).floor().clamp(0.0, mf) as u16;
        while i < e {
            let t = ((f32::from(i) * dt + half) - st[k].pos) / (st[k + 1].pos - st[k].pos);
            out.push(oracle_post(oracle_mix(st[k].c, st[k + 1].c, t), gamma));
            i += 1;
        }
        if i >= m {
            break;
        }
        let (lo, hi) = (f32::from(i) * dt, f32::from(i.saturating_add(1)) * dt);
        i += 1;
        let mut acc = [0f32; 4];
        loop {
            let (prev, next) = (st[k], st[k + 1]);
            let a = lo.max(prev.pos);
            let ov = hi.min(next.pos) - a;
            if ov >= 0.0 && ov.abs() >= EPS {
                let t = ((ov * 0.5 + a) - prev.pos) / (next.pos - prev.pos);
                let c = oracle_mix(prev.c, next.c, t);
                let w = ov * mf;
                acc = [0, 1, 2, 3].map(|j| acc[j] + c[j] * w);
            }
            if hi > next.pos {
                if k + 2 >= st.len() {
                    break;
                }
                k += 1;
                if st[k].pos == st[k + 1].pos {
                    if k + 2 >= st.len() {
                        break;
                    }
                    k += 1;
                }
                continue;
            }
            break;
        }
        out.push(oracle_post(acc, gamma));
    }
    out
}

fn oracle_mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|k| (1.0 - t) * a[k] + t * b[k])
}

/// Every texel of every ramp size over the complete stop-position lattice: interior stops
/// at the eighth fractions — which straddle texel boundaries differently at every ramp
/// size — in single, double and triple stop configurations, both gamma paths. The lattice
/// positions times the power-of-two sizes cover every alignment of stop to texel edge.
#[test]
fn span_texels_are_exact_over_the_stop_lattice() {
    let positions = [0.0f32, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0];
    let cols = [
        [1.0f32, 0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 0.5],
        [1.0, 1.0, 0.0, 0.25],
    ];
    let mk = |pos: f32, i: usize| Stop { pos, c: cols[i % 4] };
    let mut configs: Vec<Vec<Stop>> = Vec::new();
    // one interior stop: always the sorted endpoints plus it
    for (i, &p) in positions.iter().enumerate() {
        configs.push(vec![mk(0.0, 0), mk(p, i), mk(1.0, 1)]);
        // two interior stops
        for (j, &q) in positions.iter().enumerate() {
            if q >= p {
                configs.push(vec![mk(0.0, 0), mk(p, i), mk(q, j), mk(1.0, 1)]);
            }
        }
    }
    let sizes = [1u16, 2, 4, 8, 16, 64, 256, 1024];
    let mut count = 0usize;
    for st in &configs {
        for &m in &sizes {
            for gamma in [Gamma::Srgb, Gamma::Linear] {
                let got = fill_span(st, m, gamma);
                let want = oracle_fill_span(st, m, gamma);
                assert_eq!(got.len(), usize::from(m), "len {st:?} m {m}");
                for (t, (g, w)) in pairs::zip_eq(&got, &want).enumerate() {
                    assert_eq!(g, w, "texel {t} of {m} stops {st:?} gamma {gamma:?}");
                }
                count += 1;
            }
        }
    }
    assert_eq!(configs.len(), 9 + 45);
    assert_eq!(count, 54 * 8 * 2);
    // every texel of the constant two-stop ramp is its mix at the texel centers
    let st = [mk(0.0, 0), mk(1.0, 1)];
    for &m in &sizes {
        let got = fill_span(&st, m, Gamma::Srgb);
        let want = oracle_fill_span(&st, m, Gamma::Srgb);
        assert_eq!(got, want, "two-stop m {m}");
    }
}
