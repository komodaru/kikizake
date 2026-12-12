//! Independent geometric and binary arithmetic laws for GDI+ affine maps.
use kikizake::model::gdiplus::{Round, inverse, mul_in, transform_in};
use kikizake::model::gplinear::{self, Refused, Repeat};

const MODES: [Round; 2] = [Round::Nearest, Round::Down];

/// Every ordered pair of points on the 17x17 integer grid about zero,
/// all five wrap modes, both arithmetic modes. Project the box onto the
/// line and its perpendicular. These two extents and its fixed center
/// determine the transformed corners without evaluating any angles.
#[test]
fn linear_brush_projected_corners() {
    let points: Vec<_> = (-8..=8).flat_map(|x| (-8..=8).map(move |y| (x, y))).collect();
    for &p in &points {
        for &q in &points {
            let (dx, dy) = (f64::from(q.0 - p.0), f64::from(q.1 - p.1));
            let (cx, cy) = (f64::from(p.0 + q.0) / 2.0, f64::from(p.1 + q.1) / 2.0);
            let w = if dx == 0.0 { dy.abs() } else { dx.abs() };
            let h = if dy == 0.0 { dx.abs() } else { dy.abs() };
            for mode in MODES {
                for wrap in 0..=4 {
                    let brush = gplinear::new(mode, p, q, (0x12345678, 0xffffffff), wrap);
                    if wrap == 4 {
                        assert_eq!(brush, Err(Refused::InvalidParameter));
                        continue;
                    }
                    if p == q {
                        assert_eq!(brush, Err(Refused::OutOfMemory));
                        continue;
                    }
                    let brush = brush.unwrap();
                    assert_eq!(brush.repeat, if wrap % 2 == 1 { Repeat::Mirror } else { Repeat::Tile });
                    assert_eq!(brush.rect, ((cx - w / 2.0) as f32, (cy - h / 2.0) as f32, w as f32, h as f32));
                    let [a, b, c, d, e, f] = brush.matrix.map(f64::from);
                    let twice_norm = 2.0 * (dx * dx + dy * dy);
                    let u = (dx.abs() * w + dy.abs() * h) / twice_norm;
                    let v = (dy.abs() * w + dx.abs() * h) / twice_norm;
                    for i in [-1.0, 1.0] {
                        for j in [-1.0, 1.0] {
                            let (x, y) = (cx + i * w / 2.0, cy + j * h / 2.0);
                            let ex = a * x + c * y + e - (cx + i * dx * u - j * dy * v);
                            let ey = b * x + d * y + f - (cy + i * dy * u + j * dx * v);
                            assert!(
                                ex.abs() <= 1.0 / 4096.0 && ey.abs() <= 1.0 / 4096.0,
                                "{p:?} {q:?} {mode:?}: {ex} {ey}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Round a finite, normal binary64 to 24 bits by dropping 29 fractional
/// bits. Here products and sums of input floats are exact in binary64,
/// and the inverse denominators are nonzero integers of magnitude <= 32,
/// too small to place a quotient just either side of a binary32 tie.
fn quantize(v: f64, mode: Round) -> f64 {
    if v == 0.0 {
        return v;
    }
    let unit = 1 << 29;
    let bits = v.to_bits();
    let low = bits % unit;
    let upper = bits - low;
    let up = match mode {
        Round::Nearest => low * 2 > unit || low * 2 == unit && upper & unit != 0,
        Round::Down => v < 0.0 && low != 0,
    };
    f64::from_bits(upper + u64::from(up) * unit)
}

/// Every integer linear part in [-4,4]^4, three translations and both
/// rounding modes. A reciprocal followed by six products gives exact
/// expected binary32 entries, including non-dyadic determinants. Also
/// compose each inverse and evaluate it on a lattice of signed points.
/// Signed zeros are interchangeable in these geometric comparisons.
#[test]
fn affine_inverse_and_composition() {
    for mode in MODES {
        let q = |v| quantize(v, mode);
        for bits in 0..9_i32.pow(4) {
            let [a, b, c, d] = [1, 9, 81, 729].map(|place| f64::from(bits / place % 9 - 4));
            let det = a * d - b * c;
            for (x, y) in [(0.0, 0.0), (1.0, -2.0), (-17.0, 13.0)] {
                let m = [a, b, c, d, x, y].map(|v| v as f32);
                let got = inverse(mode, &m);
                if det == 0.0 {
                    assert_eq!(got, None);
                    continue;
                }
                let inv = got.unwrap();
                let [u, v, w, z, s, t] = [d, -b, -c, a, c * y - d * x, b * x - a * y].map(|v| q(v * q(1.0 / det)));
                assert_eq!(inv.map(f64::from), [u, v, w, z, s, t], "{m:?} {mode:?}");
                let dot = |i, j, f, g| q(q(i * f) + q(j * g));
                let at = |i, j| [q(dot(i, j, u, w) + s), q(dot(i, j, v, z) + t)];
                let [tx, ty] = at(x, y);
                assert_eq!(
                    mul_in(mode, &m, &inv).map(f64::from),
                    [dot(a, b, u, w), dot(a, b, v, z), dot(c, d, u, w), dot(c, d, v, z), tx, ty]
                );
                for i in -2..=2 {
                    for j in -2..=2 {
                        let (px, py) = transform_in(mode, &inv, i as f32, j as f32);
                        assert_eq!([f64::from(px), f64::from(py)], at(f64::from(i), f64::from(j)));
                    }
                }
            }
        }
    }
}
