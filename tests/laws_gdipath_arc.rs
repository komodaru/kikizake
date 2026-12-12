//! Finite laws for GraphicsPath ellipses, arcs and pies on both rounding modes.
mod pairs;
use kikizake::model::gdiplus::Round;
use kikizake::model::gppath::{Path, Refused};
use kikizake::spec::{self, clause};
use std::f64::consts::{FRAC_PI_2, TAU};

const MODES: [Round; 2] = [Round::Nearest, Round::Down];

fn check_reach() {
    assert!(spec::take().contains(clause::GP_PATH_ARC.as_str()));
}

/// Quantize an integer in units of 2^-27 to a 24-bit significand. This
/// domain never reaches the subnormal range. Use floor and ties-to-even.
fn quantize(x: i64, mode: Round) -> i64 {
    let step = 1 << x.unsigned_abs().max(1).ilog2().saturating_sub(23);
    let floor = x.div_euclid(step);
    let twice = 2 * x.rem_euclid(step);
    if mode == Round::Nearest && (twice > step || twice == step && floor % 2 != 0) {
        (floor + 1) * step
    } else {
        floor * step
    }
}

/// All origins in [-2,2]^2 by halves and both extents in [-2,2] by
/// eighths. Rotate the first quarter's endpoint and tangent controls by
/// right angles. Compare all 13 coordinates and type bytes (±0 equal).
#[test]
fn ellipse_controls_on_dyadic_rectangles() {
    const ONE: i64 = 1 << 23;
    // sqrt(2) in units of 2^-23 falls between q and q + 1/2, so both
    // modes select q. The resulting handle length is exact on this grid.
    let q = (2 * ONE * ONE).isqrt();
    assert!(8 * ONE * ONE < (2 * q + 1).pow(2));
    assert_eq!((q - ONE) % 3, 0);
    let k = 4 * (q - ONE) / 3;
    let mut checked = 0;
    for mode in MODES {
        for x in -4..=4 {
            for y in -4..=4 {
                for w in -16..=16 {
                    for h in -16..=16 {
                        let rect = (x as f32 / 2.0, y as f32 / 2.0, w as f32 / 8.0, h as f32 / 8.0);
                        let mut path = Path::new(0);
                        spec::take();
                        path.add_ellipse(mode, rect).unwrap();
                        check_reach();
                        assert_eq!(path.pts.len(), 13);
                        let coord = |origin: i64, size: i64, unit: i64| {
                            let center = (8 * origin + size) * ONE;
                            quantize(center + quantize(size * unit, mode), mode) as f32 / (16 * ONE) as f32
                        };
                        for (i, point) in path.pts.iter().enumerate() {
                            let (mut u, mut v) = [(ONE, 0), (ONE, k), (k, ONE)][i % 3];
                            for _ in 0..i / 3 {
                                (u, v) = (-v, u);
                            }
                            let kind = match i { 0 => 0, 12 => 0x83, _ => 3 };
                            assert_eq!((point.x, point.y, point.type_byte()),
                                (coord(x, w, u), coord(y, h, v), kind), "{mode:?} {rect:?} point {i}");
                        }
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 2 * 81 * 33 * 33);
}

/// Nonpositive dimensions take precedence over a zero sweep. A pie inserts
/// its center before checking dimensions, closing only on success.
#[test]
fn empty_arc_and_pie_preserve_the_status_and_center() {
    for mode in MODES {
        for w in -4..=4 {
            for h in -4..=4 {
                let invalid = w <= 0 || h <= 0;
                let rect = (0.0, 0.0, w as f32, h as f32);
                for sweep in [-720.0, -360.0, -90.0, -0.0, 0.0, 90.0, 360.0, 720.0] {
                    if !invalid && sweep != 0.0 {
                        continue;
                    }
                    let status = if invalid { Err(Refused::InvalidParameter) } else { Ok(()) };
                    let mut arc = Path::new(0);
                    let mut pie = Path::new(0);
                    spec::take();
                    assert_eq!(arc.add_arc(mode, rect, 0.0, sweep), status);
                    check_reach();
                    assert!(arc.pts.is_empty());
                    assert_eq!(pie.add_pie(mode, rect, 0.0, sweep), status);
                    check_reach();
                    assert_eq!(pie.pts.len(), 1);
                    let c = pie.pts[0];
                    assert_eq!((c.x, c.y, c.type_byte()), (rect.2 / 2.0, rect.3 / 2.0, if invalid { 0 } else { 0x80 }));
                }
            }
        }
    }
}

/// Intersect the endpoint rays with the unit circle after removing the
/// ellipse scale. Each cubic leaves and enters along the endpoint tangents
/// with handle length 4/3 tan(delta/4), signed by traversal direction.
fn controls(rx: f64, ry: f64, start: f64, sweep: f64) -> Vec<(f64, f64)> {
    let angle = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        (sin / ry).atan2(cos / rx)
    };
    let a = angle(start);
    let dir = sweep.signum();
    let extent = if sweep.abs() >= 360.0 { TAU } else { ((angle(start + sweep) - a) * dir).rem_euclid(TAU) };
    let pieces = (extent / FRAC_PI_2).ceil() as usize;
    let mut out = vec![(a.cos(), a.sin())];
    for i in 0..pieces {
        let from = a + dir * (i as f64 * FRAC_PI_2);
        let to = a + dir * ((i + 1) as f64 * FRAC_PI_2).min(extent);
        let k = 4.0 / 3.0 * ((to - from) / 4.0).tan();
        let (s, c) = from.sin_cos();
        let (t, d) = to.sin_cos();
        out.extend([(c - k * s, s + k * c), (d + k * t, t - k * d), (d, t)]);
    }
    out
}

/// All pairs of four radii, starts from -360 to 360 by 30 degrees and
/// 22 signed sweeps. Partial sweeps avoid exact quarter-piece thresholds
/// where binary32 angle rounding can create an extra zero-length cubic.
/// Check exact point types and closure, and a 2^-16 coordinate error bound
/// in unit-circle space for every control and endpoint.
#[test]
fn arc_and_pie_follow_ellipse_tangents() {
    const RADII: [f64; 4] = [0.5, 1.0, 2.0, 4.0];
    let mut checked = 0;
    for rx in RADII {
        for ry in RADII {
            let rect = (-rx as f32, -ry as f32, 2.0 * rx as f32, 2.0 * ry as f32);
            for start in (-360..=360).step_by(30) {
                for magnitude in [13, 57, 103, 157, 193, 247, 283, 337, 360, 361, 720] {
                    for sweep in [-magnitude, magnitude] {
                        let expected = controls(rx, ry, f64::from(start), f64::from(sweep));
                        for mode in MODES {
                            for pie in [false, true] {
                                let mut path = Path::new(0);
                                spec::take();
                                if pie {
                                    path.add_pie(mode, rect, start as f32, sweep as f32).unwrap();
                                    let c = path.pts[0];
                                    assert_eq!((c.x, c.y, c.type_byte()), (0.0, 0.0, 0));
                                } else {
                                    path.add_arc(mode, rect, start as f32, sweep as f32).unwrap();
                                }
                                check_reach();
                                let arc = &path.pts[usize::from(pie)..];
                                assert_eq!(arc.len(), expected.len(), "{mode:?} {rect:?} {start} {sweep}");
                                for (i, (p, &(u, v))) in pairs::zip_eq(arc, &expected).enumerate() {
                                    let close = i + 1 == arc.len() && (pie || magnitude >= 360);
                                    let kind = if i == 0 { u8::from(pie) } else { 3 };
                                    assert_eq!(p.type_byte(), kind | if close { 0x80 } else { 0 });
                                    let dx = f64::from(p.x) / rx - u;
                                    let dy = f64::from(p.y) / ry - v;
                                    assert!(dx.abs() <= 1.0 / 65536.0 && dy.abs() <= 1.0 / 65536.0,
                                        "{mode:?} {rect:?} start {start} sweep {sweep} point {i} error {dx},{dy}");
                                }
                                checked += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 16 * 25 * 22 * 2 * 2);
}
