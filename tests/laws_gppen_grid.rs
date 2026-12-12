//! Finite geometric laws for GDI+ pens. Inputs are dyadic so that the
//! reference lines, offsets, joins and intersections are exact.
use kikizake::model::{
    Fail,
    gdiplus::{FillMode, Round},
    gppath::{CustomCap, Path, Pen, Stroke, axes, stroke},
    gpregion,
    gpwiden::{dashed, widen},
};
use kikizake::spec::{self, open};

const MODES: [Round; 2] = [Round::Down, Round::Nearest];
const ID: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
type P = (f32, f32);

/// Each signed scaled permutation stretches the two coordinate axes
/// independently. Test every sixteenth of a world unit in [-1,4],
/// including the equality at 1.5 device pixels, with all combinations
/// of alpha class, smoothing, dashing and presence of either anchor.
#[test]
fn stroke_choice_by_principal_axis() {
    let factors = [-4.0_f32, -2.0, -1.0, -0.5, 0.5, 1.0, 2.0, 4.0];
    for r in MODES {
        for x in factors {
            for y in factors {
                let major = x.abs().max(y.abs());
                for m in [[x, 0., 0., y, -2., 3.], [0., x, y, 0., 3., -2.]] {
                    assert_eq!(axes(r, &m), (major, x.abs().min(y.abs())));
                    spec::take();
                    for k in -16..=64 {
                        for bits in 0..32 {
                            let mut p = Pen::new(if bits & 1 == 0 { 0xffffffff } else { 0x7fffffff }, k as f32 / 16.);
                            p.dash = (bits >> 1) & 1;
                            if bits & 8 != 0 {
                                p.start_cap = 0x11;
                            }
                            if bits & 16 != 0 {
                                p.end_cap = 0x13;
                            }
                            let expected = if k as f32 * major > 24. || bits >= 8 {
                                Stroke::Wide
                            } else {
                                match bits {
                                    0 | 4 => Stroke::OnePixel,
                                    1 | 5 => Stroke::Diamond,
                                    6 => Stroke::DashedPixel,
                                    _ => Stroke::Wide,
                                }
                            };
                            assert_eq!(
                                stroke(r, &p, Some(&m), bits & 4 != 0, p.dash != 0),
                                expected,
                                "{m:?} k={k} flags={bits}"
                            );
                        }
                    }
                    let hits = spec::take();
                    assert!(hits.contains("GP.PEN.ONEPIXEL"));
                    assert_eq!(hits.contains("GP.PEN.WORLD"), m[..4] != ID[..4]);
                }
            }
        }
    }
}

fn lines(r: Round, pts: &[P]) -> Path {
    let mut p = Path::new(0);
    p.add_lines(r, pts).unwrap();
    p
}

fn contours(out: &Path) -> Vec<Vec<P>> {
    out.figures()
        .iter()
        .map(|fig| {
            fig.iter()
                .enumerate()
                .map(|(i, p)| {
                    assert_eq!(
                        p.type_byte(),
                        if i == 0 {
                            0
                        } else if i + 1 == fig.len() {
                            0x81
                        } else {
                            1
                        }
                    );
                    (p.x, p.y)
                })
                .collect()
        })
        .collect()
}

/// For either right-angle turn, a sharp outer corner is the intersection
/// of the offset lines. Bevels retain the two projections onto the offset
/// lines, as does the inner side. A square cap extends by half the width.
#[test]
fn perpendicular_join_and_cap_geometry() {
    for r in MODES {
        for x in 4..=16 {
            let x = x as f32;
            for y in (-16..=-4).chain(4..=16) {
                let y = y as f32;
                let s = y.signum();
                let p = lines(r, &[(0., 0.), (x, 0.), (x, y)]);
                for w in 2..=6 {
                    let h = w as f32 / 2.;
                    for join in [0, 1, 3] {
                        for (start, end) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                            let mut pen = Pen::new(u32::MAX, 2. * h);
                            pen.join = join;
                            pen.start_cap = start;
                            pen.end_cap = end;
                            let side = |d: f32| {
                                let mut v = vec![(-h * start as f32, -d)];
                                if join != 1 && d * s > 0. {
                                    v.push((x + d * s, -d));
                                } else {
                                    v.extend([(x, -d), (x + d * s, 0.)]);
                                }
                                v.push((x + d * s, y + end as f32 * s * h));
                                v
                            };
                            let mut want = side(h);
                            want.extend(side(-h).into_iter().rev());
                            spec::take();
                            let result = widen(r, &p, &pen, &ID, 0.25).unwrap().unwrap();
                            assert_eq!(contours(&result), [want], "{r:?} {x} {y} {pen:?}");
                            let hits = spec::take();
                            for clause in
                                ["GP.PEN.WIDE", "GP.PEN.WIDE.CENTERED", "GP.PEN.WIDE.BAND", "GP.PEN.WIDE.JOIN"]
                            {
                                assert!(hits.contains(clause));
                            }
                        }
                    }
                }
            }
        }
    }
}

// Binary occupancy per pen-width cell, including the separating gaps.
const MOTIFS: [&[u8]; 5] = [b"1", b"1110", b"10", b"111010", b"11101010"];

// A single interpolation from the last cell boundary, rounded to
// binary32 at each operation. Offsets, distances and the total are
// integers, so the ratio denominator is at most 24 after cancellation.
fn interpolate(r: Round, start: f32, stop: f32, t: f64) -> f32 {
    let q = |x: f64| {
        let nearest = x as f32;
        if r == Round::Down && f64::from(nearest) > x { nearest.next_down() } else { nearest }
    };
    let delta = q(f64::from(stop) - f64::from(start));
    q(f64::from(start) + f64::from(q(f64::from(delta) * f64::from(q(t)))))
}

/// Group adjacent active cells independently of the model's dash walk.
/// Exercise all built-in patterns, positive and negative offsets covering
/// two full periods, and line lengths up to 24 cells in both modes.
#[test]
fn periodic_dash_cells_and_bands() {
    for r in MODES {
        for (style, motif) in MOTIFS.iter().enumerate().skip(1) {
            let period = motif.len() as i32;
            for width in 2..=6 {
                let w = width as f32;
                let mut pen = Pen::new(u32::MAX, w);
                pen.dash = style as i64;
                for n in 1..=24 {
                    let p = lines(r, &[(0., 0.), (n as f32 * w, 0.)]);
                    for offset in -period..=period {
                        pen.dash_offset = offset as f32;
                        let on = |i: i32| motif[(i + offset).rem_euclid(period) as usize] == b'1';
                        let mut spans = Vec::new();
                        let mut bands = Vec::new();
                        let (mut i, mut x) = (0, 0.);
                        while i < n {
                            let j = (i + 1..=n).find(|&j| on(j) != on(i));
                            let stop = n as f32 * w;
                            let end = j.map_or(stop, |j| interpolate(r, x, stop, f64::from(j - i) / f64::from(n - i)));
                            if on(i) {
                                spans.extend([(x, 0., 0), (end, 0., 1)]);
                                bands.push([(x, -w / 2.), (end, -w / 2.), (end, w / 2.), (x, w / 2.)]);
                            }
                            x = end;
                            i = j.unwrap_or(n);
                        }
                        spec::take();
                        let cut = dashed(r, &p, &pen).unwrap().unwrap();
                        let actual: Vec<_> = cut.pts.iter().map(|q| (q.x, q.y, q.type_byte())).collect();
                        assert_eq!(actual, spans, "{r:?} n={n} {pen:?}");
                        let result = widen(r, &p, &pen, &ID, 0.25).unwrap().unwrap();
                        let got = contours(&result);
                        assert_eq!(got.len(), bands.len());
                        for (quad, expected) in got.iter().zip(bands) {
                            assert_eq!(quad.len(), 4);
                            for (&(x, y), (a, b)) in quad.iter().zip(expected) {
                                assert_eq!(x, a, "{r:?} n={n} {pen:?}");
                                // Unit normal from the rounded cut length, its square
                                // and root. Allow 8 binary32 epsilons in half-width.
                                assert!((y - b).abs() <= 8. * f32::EPSILON * b.abs(), "{r:?} n={n} {pen:?} {y} vs {b}");
                            }
                        }
                        let hits = spec::take();
                        assert!(hits.contains("GP.PEN.DASH") && hits.contains("GP.PEN.WIDE.DASHED"));
                    }
                }
            }
        }
    }
}

/// Each rectangle side spans whole periods, leaving a gap before each
/// corner in a dashed stroke. The inset is the union of four inward
/// strips restricted to active cells. Check every pixel and a margin.
#[test]
fn clipped_inset_strips() {
    for r in MODES {
        for (style, motif) in MOTIFS.iter().enumerate() {
            for width in 2..=4 {
                let period = width * motif.len() as i64;
                let active = |i: i64| motif[((i / width) % motif.len() as i64) as usize] == b'1';
                for a in 1..=5 {
                    for b in 1..=5 {
                        let (w, h) = (period * a, period * b);
                        let mut p = Path::new(0);
                        p.add_rectangle(r, (0., 0., w as f32, h as f32)).unwrap();
                        let mut pen = Pen::new(u32::MAX, width as f32);
                        pen.align = 1;
                        pen.dash = style as i64;
                        spec::take();
                        let out = widen(r, &p, &pen, &ID, 0.25).unwrap().unwrap();
                        let hits = spec::take();
                        assert!(hits.contains("GP.PEN.INSET"));
                        assert_eq!(hits.contains("GP.PEN.INSET.PATH"), style == 0);
                        assert_eq!(hits.contains("GP.PEN.INSET.DASHED"), style != 0);
                        let mask = gpregion::pixels(r, &out, &ID, FillMode::Winding).unwrap();
                        for y in -1..=h {
                            for x in -1..=w {
                                let (right, bottom) = (w - 1 - x, h - 1 - y);
                                let inside = (0..w).contains(&x) && (0..h).contains(&y);
                                let expected = inside
                                    && (y < width && active(x)
                                        || right < width && active(y)
                                        || bottom < width && active(right)
                                        || x < width && active(bottom));
                                assert_eq!(mask.has(x, y), expected, "{r:?} {w}x{h} {pen:?} ({x},{y})");
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The anchor walk on unit-spaced vertices erases all stations within
/// one width except the original endpoint, since the diamond has zero
/// base inset. Verify every station, then both axes of each diamond in
/// endpoint order. Rotate the construction by all quarter turns.
#[test]
fn diamond_walk_and_placement() {
    for r in MODES {
        for (u, v) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
            for n in 18..=32 {
                let point = |i: f32, j: f32| (3. + u * i - v * j, -2. + v * i + u * j);
                let pts: Vec<_> = (0..=n).map(|i| point(i as f32, 0.)).collect();
                let p = lines(r, &pts);
                for w in 2..=8 {
                    for (start, end) in [(true, false), (false, true), (true, true)] {
                        let mut pen = Pen::new(u32::MAX, w as f32);
                        if start {
                            pen.start_cap = 0x13;
                        }
                        if end {
                            pen.end_cap = 0x13;
                        }
                        let h = pen.width / 2.;
                        let kept = (0..=n).filter(|&i| i == 0 || i == n || (!start || i > w) && (!end || i < n - w));
                        let side: Vec<_> = kept
                            .clone()
                            .map(|i| point(i as f32, -h))
                            .chain(kept.rev().map(|i| point(i as f32, h)))
                            .collect();
                        let mut expected = vec![side];
                        for (draw, i, d) in [(start, 0., -pen.width), (end, n as f32, pen.width)] {
                            if draw {
                                expected.push(vec![point(i + d, 0.), point(i, d), point(i - d, 0.), point(i, -d)]);
                            }
                        }
                        spec::take();
                        let out = widen(r, &p, &pen, &ID, 0.25).unwrap().unwrap();
                        assert_eq!(contours(&out), expected, "{r:?} n={n} {pen:?}");
                        let hits = spec::take();
                        for clause in
                            ["GP.PEN.WIDE.ANCHOR.OUTLINE", "GP.PEN.WIDE.ANCHOR.PLACE", "GP.PEN.WIDE.ANCHOR.WALK"]
                        {
                            assert!(hits.contains(clause));
                        }
                    }
                }
            }
        }
    }
}

/// Native stroke caps with nonpositive effective width read unwritten
/// points. Refuse precisely that case without changing the caller's path.
/// Positive controls must still produce a body and a separate cap.
#[test]
fn undefined_stroke_cap_stays_open() {
    for r in MODES {
        let p = lines(r, &[(0., 0.), (64., 0.)]);
        for end in 0..2 {
            for width in 1..=8 {
                for scale in -16..=16 {
                    let mut pen = Pen::new(u32::MAX, width as f32);
                    if end == 1 {
                        pen.end_cap = 0xff;
                    } else {
                        pen.start_cap = 0xff;
                    }
                    pen.custom[end] = Some(CustomCap::Path {
                        stroke: true,
                        pts: vec![(-1., -1.), (0., 0.), (1., -1.)],
                        base_inset: 0.,
                        width_scale: scale as f32 / 8.,
                        join: 0,
                        caps: (0, 0),
                    });
                    let got = widen(r, &p, &pen, &ID, 0.25);
                    if scale <= 0 {
                        assert!(matches!(got,Err(Fail::Unmodeled(reason)) if reason==open::GP_PEN));
                    } else {
                        assert_eq!(got.unwrap().unwrap().figures().len(), 2);
                    }
                }
            }
        }
    }
}
