//! Finite laws for the Direct2D widening sink. Derive the whole ordered outline
//! from source-space geometry, including any cubic controls and the return rail.
use kikizake::model::d2d::{Fig, IDENTITY, M, P, Seg};
use kikizake::model::d2dwiden::widen;
use kikizake::spec::{self, ClauseId, clause};

fn open(start: P, segs: Vec<Seg>) -> Fig {
    Fig { start, segs, closed: false }
}

fn check(input: &Fig, round: bool, matrix: &M, width: f32, tol: f32, expected: &[Fig], required: ClauseId) {
    spec::take();
    let got = widen(std::slice::from_ref(input), round, matrix, width, tol).unwrap();
    let hit = spec::take();
    assert!(hit.contains(clause::D2D_WIDEN.as_str()));
    assert!(hit.contains(required.as_str()), "did not exercise {required}");
    assert_eq!(got, expected, "input {input:?}, round {round}, matrix {matrix:?}, width {width}, tol {tol}");
}

/// Every linear map with integer entries in [-2, 2], every nonzero integer
/// direction in the same square, and eight signed widths. Transform the four
/// source rectangle corners directly. A reflection exchanges the two rails.
#[test]
fn affine_line_rails_are_exact() {
    let square: Vec<_> = (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x as f64, y as f64))).collect();
    let mut count = 0;
    for &(a, b) in &square {
        for &(c, d) in &square {
            let matrix = [a, b, c, d, 23.0, 37.0].map(|v| v as f32);
            let det = a * d - b * c;
            for &(x, y) in &square {
                if x == 0.0 && y == 0.0 {
                    continue;
                }
                let line = open((0.0, 0.0), vec![Seg::L((x as f32, y as f32))]);
                for w in [-2.0f32, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0, 4.0] {
                    count += 1;
                    if det == 0.0 || w == 0.0 {
                        assert!(widen(std::slice::from_ref(&line), false, &matrix, w, 0.25).unwrap().is_empty());
                        continue;
                    }
                    let pen = if a != d || b != -c { clause::D2D_WIDEN_PEN } else { clause::D2D_WIDEN };
                    let k = det.signum() * f64::from(w.abs()) / (2.0 * (x * x + y * y).sqrt());
                    let corner = |along: f64, side: f64| {
                        let u = along * x - side * k * y;
                        let v = along * y + side * k * x;
                        ((a * u + c * v + 23.0) as f32, (b * u + d * v + 37.0) as f32)
                    };
                    let start = corner(0.0, 1.0);
                    let corners = [corner(0.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), start];
                    check(&line, false, &matrix, w, 0.25, &[open(start, corners.map(Seg::L).to_vec())], pen);
                }
            }
        }
    }
    assert_eq!(count, 625 * 24 * 8);
}

const AXES: [P; 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];

/// The origin is the corner. Local X follows the incoming segment.
fn frame((x, y): P) -> impl Fn(f32, f32) -> P {
    move |u, v| (u * x - v * y, u * y + v * x)
}

/// All four incoming axes, both with and without a repeated corner, lengths
/// 1 through 8 on both sides and radii 1/8 through 2 in increments of 1/8.
/// A repeated vertex lowers the miter limit from ten radii to one.
#[test]
fn reversal_miters_exchange_the_rails() {
    for axis in AXES {
        let p = frame(axis);
        for skipped in [false, true] {
            for incoming in 1..=8 {
                for outgoing in 1..=8 {
                    let a = -(incoming as f32);
                    let b = -(outgoing as f32);
                    let mut segs = vec![Seg::L(p(0.0, 0.0)); if skipped { 2 } else { 1 }];
                    segs.push(Seg::L(p(b, 0.0)));
                    let line = open(p(a, 0.0), segs);
                    for n in 1..=16 {
                        let r = n as f32 / 8.0;
                        let extension = if skipped { r } else { 10.0 * r };
                        let points = [
                            p(a, -r), p(0.0, -r), p(extension, -r), p(extension, r), p(0.0, r),
                            p(b, r), p(b, -r), p(0.0, -r), p(extension, -r), p(extension, r),
                            p(0.0, r), p(a, r),
                        ];
                        let expected = open(p(a, r), points.map(Seg::L).to_vec());
                        check(&line, false, &IDENTITY, 2.0 * r, 0.25, &[expected], clause::D2D_WIDEN_TURN);
                    }
                }
            }
        }
    }
}

/// Both right-angle turns and a half-turn, four rotations, radii 1/8..4
/// by eighths and three tolerances. A quarter-circle cubic passes through
/// its circular midpoint at t = 1/2 when each tangent handle has length
/// 4(sqrt(2) - 1)R/3. Compare the sagitta to the selected tolerance.
#[test]
fn round_joins_follow_quarter_circles() {
    use Seg::{C, L};
    for axis in AXES {
        let p = frame(axis);
        for (x, y) in [(0.0, 8.0), (0.0, -8.0), (-8.0, 0.0)] {
            let path = open(p(-8.0, 0.0), vec![L(p(0.0, 0.0)), L(p(x, y))]);
            for n in 1..=32 {
                let r = n as f32 / 8.0;
                let k = (4.0 * (2.0f64.sqrt() - 1.0) * f64::from(r) / 3.0) as f32;
                let first = C(p(k, -r), p(r, -k), p(r, 0.0));
                let second = C(p(r, k), p(k, r), p(0.0, r));
                for tol in [0.125, 0.25, 0.5] {
                    let mut out = vec![L(p(-8.0, -r)), L(p(0.0, -r))];
                    let rounded = f64::from(tol) < f64::from(r) * (1.0 - 1.0 / 2.0f64.sqrt());
                    if y > 0.0 {
                        out.push(if rounded { first } else { L(p(r, 0.0)) });
                        out.extend([L(p(r, y)), L(p(-r, y)), L(p(-r, 0.0)), L(p(0.0, 0.0)), L(p(0.0, r))]);
                    } else if y < 0.0 {
                        let back = if rounded { second } else { L(p(0.0, r)) };
                        out.extend([L(p(0.0, 0.0)), L(p(-r, 0.0)), L(p(-r, y)), L(p(r, y)), L(p(r, 0.0)), back]);
                    } else {
                        out.extend([L(p(0.0, 0.0)), L(p(0.0, r)), L(p(x, r)), L(p(x, -r)), L(p(0.0, -r))]);
                        if tol <= r {
                            out.extend([first, second]);
                        } else {
                            out.push(L(p(0.0, r)));
                        }
                    }
                    out.push(L(p(-8.0, r)));
                    check(&path, true, &IDENTITY, 2.0 * r, tol, &[open(p(-8.0, r), out)], clause::D2D_WIDEN_ARC);
                }
            }
        }
    }
}

/// Cubics representing the parabolas (3at, 3ht(1-t)). With constant second
/// derivative the coarsest dyadic subdivision has |h|/n^2 <= tolerance. The
/// analytic normals determine both rails at every station. The small radii
/// keep the rails advancing along the spine without any arc refinement.
#[test]
fn quadratic_rails_follow_analytic_normals() {
    for a in [-16.0, -8.0, 8.0, 16.0] {
        for height in -64..=64 {
            let h = f64::from(height) / 8.0;
            let point = |x: f64, y: f64| ((x + 64.0) as f32, (y + 32.0) as f32);
            let curve = open(point(0.0, 0.0), vec![Seg::C(point(a, h), point(2.0 * a, h), point(3.0 * a, 0.0))]);
            for tol in [0.125, 0.25, 0.5, 1.0] {
                let mut n = 1;
                while h.abs() > tol * f64::from(n * n) {
                    n *= 2;
                }
                for radius in [0.03125, 0.0625, 0.125] {
                    let rail = |i: i32, side: f64| {
                        let t = f64::from(i) / f64::from(n);
                        let slope = h * (1.0 - 2.0 * t);
                        let k = side * radius / (a * a + slope * slope).sqrt();
                        point(3.0 * a * t - slope * k, 3.0 * h * t * (1.0 - t) + a * k)
                    };
                    let points = (0..=n).map(|i| rail(i, -1.0)).chain((0..=n).rev().map(|i| rail(i, 1.0)));
                    let expected = open(rail(0, 1.0), points.map(Seg::L).collect());
                    check(&curve, false, &IDENTITY, (2.0 * radius) as f32, tol as f32, &[expected], clause::D2D_WIDEN_CURVE);
                }
            }
        }
    }
}
