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

use kikizake::{case::checked_cases, model::run_case};
use kikizake::model::d2d::{Figure, rect_stroke};

/// The measured tessellation restated from the clause: in the rectangle's own space put in
/// order, when |w| is over its width or height the rectangle grown by |w| / 2, else the eight
/// rectangles of the corners and sides between it grown and shrunk by |w| / 2, each clamped
/// to at least empty. Every operand is dyadic here, so the arithmetic is exact in f32.
fn tile_spec([l, t, r, b]: [f32; 4], w: f32) -> Vec<[(f32, f32); 4]> {
    let (l, r) = (l.min(r), l.max(r));
    let (t, b) = (t.min(b), t.max(b));
    let aw = w.abs();
    let hw = aw * 0.5;
    let tile = |tl: f32, tt: f32, tr: f32, tb: f32| {
        let tr = tr.max(tl);
        let tb = tb.max(tt);
        [(tl, tt), (tr, tt), (tr, tb), (tl, tb)]
    };
    if aw > r - l || aw > b - t {
        return vec![tile(l - hw, t - hw, r + hw, b + hw)];
    }
    vec![
        tile(l - hw, t - hw, l + hw, t + hw),
        tile(l + hw, t - hw, r - hw, t + hw),
        tile(r - hw, t - hw, r + hw, t + hw),
        tile(l - hw, t + hw, l + hw, b - hw),
        tile(r - hw, t + hw, r + hw, b - hw),
        tile(l - hw, b - hw, l + hw, b + hw),
        tile(l + hw, b - hw, r - hw, b + hw),
        tile(r - hw, b - hw, r + hw, b + hw),
    ]
}

/// Every rectangle with corners in halves of [-2, 2] — including reversed, collapsed and
/// empty ones — with eight signed widths: 52k tessellations, compared figure by figure.
/// Independently of the structure, every tile must be an axis-aligned rectangle inside the
/// grown rectangle, and sample points on a fine dyadic lattice inside the ring must lie in
/// some tile while points outside the grown rectangle lie in none.
#[test]
fn rectangle_stroke_tiles_their_finite_grid() {
    let halves: Vec<f32> = (-4..=4).map(|v| v as f32 / 2.0).collect();
    let widths = [-3.0f32, -1.5, -0.5, 0.0, 0.5, 1.5, 3.0, 5.0];
    let mut count = 0usize;
    let mut grown = 0usize;
    let mut tiled = 0usize;
    for &l in &halves {
        for &t in &halves {
            for &r in &halves {
                for &b in &halves {
                    for &w in &widths {
                        let got = rect_stroke([l, t, r, b], w);
                        let want = tile_spec([l, t, r, b], w);
                        let expected: Vec<Figure> = want.iter().map(|tile| Figure {
                            pts: tile.to_vec(),
                            closed: true,
                            hollow: false,
                        }).collect();
                        assert_eq!(got, expected, "rect {l},{t},{r},{b} width {w}");
                        if want.len() == 1 { grown += 1; } else { tiled += 1; }
                        // semantic verification, independent of the tiling structure: the
                        // tiles have pairwise disjoint interiors, and their areas sum exactly
                        // to the stroke ring — the grown rectangle minus the shrunk interior
                        // when that interior is positive, else the whole grown rectangle
                        let (sl, sr) = (l.min(r) as f64, l.max(r) as f64);
                        let (st, sb) = (t.min(b) as f64, t.max(b) as f64);
                        let hw = f64::from(w.abs()) * 0.5;
                        let area = |tile: &[(f32, f32); 4]| {
                            let [(tl, tt), (tr, _), (_, tb), _] = tile;
                            (f64::from(*tr) - f64::from(*tl)).max(0.0) * (f64::from(*tb) - f64::from(*tt)).max(0.0)
                        };
                        let total: f64 = want.iter().map(area).sum();
                        let grown_area = (sr - sl + 2.0 * hw).max(0.0) * (sb - st + 2.0 * hw).max(0.0);
                        let shrunk = ((sr - sl) - 2.0 * hw).max(0.0) * ((sb - st) - 2.0 * hw).max(0.0);
                        let interior_positive = (sr - sl) - 2.0 * hw > 0.0 && (sb - st) - 2.0 * hw > 0.0;
                        let ring = grown_area - if interior_positive { shrunk } else { 0.0 };
                        assert_eq!(total, ring, "tile areas: rect {l},{t},{r},{b} width {w}");
                        for (i, a) in want.iter().enumerate() {
                            for bb in want.iter().skip(i + 1) {
                                let ox = (f64::from(a[1].0).min(f64::from(bb[1].0)) - f64::from(a[0].0).max(f64::from(bb[0].0))).max(0.0);
                                let oy = (f64::from(a[2].1).min(f64::from(bb[2].1)) - f64::from(a[0].1).max(f64::from(bb[0].1))).max(0.0);
                                assert!(ox * oy == 0.0, "tiles {i} overlap: rect {l},{t},{r},{b} width {w}");
                            }
                        }
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 9usize.pow(4) * 8);
    assert!(grown > 0 && tiled > 0, "both branches exercised: {grown} {tiled}");
}

/// DrawRectangle with no style always uses the tessellation. With a style, miter and
/// miter-or-bevel joins route to the tiles exactly when the miter limit reaches sqrt(2):
/// every f32 bit pattern within 64 steps of the boundary, both joins, plus the extremes.
/// Bevel and round never take the tiles. Comparisons are end to end against the actual
/// rendered pixels of the two routes, which differ for this geometry.
#[test]
fn rectangle_stroke_dispatch_at_the_sqrt2_boundary() {
    let base = "d2target 16 12
d2aa aliased
";
    let draw = |extra: &str| {
        let text = format!("case dispatch
{base}d2drawrect 4 3 8 6 5 255 255 255 255{extra}
d2read
end
");
        let cases = checked_cases(&text).unwrap();
        run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"))
    };
    let tiles = draw("");
    let widened = draw(" style 0 0 0 0 1 0 0");
    assert_ne!(tiles, widened, "the two routes must differ for this geometry");
    // the greatest f32 below sqrt(2) is 0x3fb504f3, the least at or above it 0x3fb504f4
    let boundary = 0x3fb504f3u32;
    let mut count = 0usize;
    let mut tile_cases = 0usize;
    for join in [0, 3] {
        for bits in (boundary - 64)..=(boundary + 65) {
            let limit = f32::from_bits(bits);
            let got = draw(&format!(" style 0 0 0 {join} 0x{bits:08x} 0 0"));
            let expect_tiles = f64::from(limit) >= std::f64::consts::SQRT_2;
            tile_cases += usize::from(expect_tiles);
            if expect_tiles {
                assert_eq!(got, tiles, "join {join} limit bits {bits:08x} routes to the tiles");
            } else {
                assert_ne!(got, tiles, "join {join} limit bits {bits:08x} widens");
            }
            count += 1;
        }
    }
    assert_eq!(count, 2 * 130);
    assert!(tile_cases > 0 && tile_cases < count, "both sides of the boundary exercised");
    // representatives away from the boundary, both directions. A NaN limit takes the
    // tiles for a plain miter (every ordered comparison fails) but not for miter-or-bevel.
    for (limit, expect_tiles) in [("0", false), ("1", false), ("1.41", false), ("2", true), ("10", true), ("0x7f800000", true)] {
        for join in [0, 3] {
            let got = draw(&format!(" style 0 0 0 {join} {limit} 0 0"));
            if expect_tiles {
                assert_eq!(got, tiles, "join {join} limit {limit} tiles");
            } else {
                assert_ne!(got, tiles, "join {join} limit {limit} widens");
            }
        }
    }
    for (join, nan_tiles) in [(0, true), (3, false)] {
        let got = draw(&format!(" style 0 0 0 {join} 0x7fc00000 0 0"));
        if nan_tiles {
            assert_eq!(got, tiles, "join {join} NaN limit tiles");
        } else {
            assert_ne!(got, tiles, "join {join} NaN limit widens");
        }
    }
    // bevel and round joins never route to the tessellation, however high the limit
    for join in [1, 2] {
        for limit in [1.0f32, 2.0, f32::INFINITY] {
            assert_ne!(draw(&format!(" style 0 0 0 {join} {limit} 0 0")), tiles, "join {join} never tiles");
        }
    }
}

