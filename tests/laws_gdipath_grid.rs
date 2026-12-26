//! Independent geometry and Bernstein-polynomial oracles for GDI paths.
use kikizake::model::{bezier, gdiarc};
use std::f64::consts::{FRAC_PI_4, SQRT_2};

type Point = (i32, i32);

/// The six point lists per prefix cover both sides of the minimum count
/// and both endpoint relations. Compare every type byte and both positions.
#[test]
fn short_poly_paths() {
    use kikizake::{case::parse_cases, model::run_case};
    for (prefix, pos) in [("", "1 1"), ("moveto 0 2 4", "2 4"), ("lineto 0 3 6", "3 6")] {
        let prior_line = prefix.starts_with("lineto");
        for api in ["polyline", "polygon"] {
            for points in [vec![], vec!["7 2"], vec!["7 2", "10 5"], vec!["7 2", pos],
                           vec!["7 2", "10 5", "7 8"], vec!["7 2", "10 5", pos]] {
                for tail in ["", "lineto 0 12 12"] {
                    let input = format!("case short\ndib 0 16 16 32\nmoveto 0 1 1\nbeginpath 0\n{prefix}\n{api} 0 {}\ngetpos 0\n{tail}\nendpath 0\ngetpath 0\ngetpos 0\nend\n", points.join(" "));
                    let out = run_case(&parse_cases(&input)[0]).unwrap();
                    let ok = points.len() >= 2;
                    let mut path = Vec::new();
                    if prior_line {
                        path.extend(["pt 1 1 6".to_owned(), "pt 3 6 2".to_owned()]);
                    }
                    if ok {
                        path.push("pt 7 2 6".to_owned());
                        if points.len() == 3 {
                            path.push("pt 10 5 2".to_owned());
                        }
                        let ty = if api == "polygon" { 3 } else { 2 };
                        path.push(format!("pt {} {ty}", points.last().unwrap()));
                    }
                    let mut expected = vec!["pos 0 0".to_owned(), "beginpath 1".to_owned()];
                    if !prefix.is_empty() {
                        expected.push(if prior_line { "ret 1" } else { "pos 1 1" }.to_owned());
                    }
                    expected.push(format!("ret {}", u8::from(ok)));
                    expected.push(format!("pos {pos}"));
                    if !tail.is_empty() {
                        expected.push("ret 1".into());
                        let continues = if ok { api == "polyline" && points.last() == Some(&pos) } else { prior_line };
                        if !continues {
                            path.push(format!("pt {pos} 6"));
                        }
                        path.push("pt 12 12 2".into());
                    }
                    expected.push("endpath 1".into());
                    expected.push(format!("path {}", path.len()));
                    expected.extend(path);
                    expected.push(format!("pos {}", if tail.is_empty() { pos } else { "12 12" }));
                    assert_eq!(out, expected, "{input}");
                }
            }
        }
    }
}

/// Angles in eighths of a turn. At these angles and half-spans all
/// lookup values fall on table nodes. Partial arcs use the endpoint
/// tangents and the circular handle length 4/3 tan(span/4).
/// Interior whole quarters use GDI's directed integer inset instead.
fn controls(start: usize, end: usize, whole: bool, center: Point, radii: Point) -> [Point; 3] {
    let at = |i: usize| {
        let (s, c) = (i as f64 * FRAC_PI_4).sin_cos();
        (c, s)
    };
    let (x, y) = at(start);
    let (u, v) = at(end);
    let (rx, ry) = (f64::from(radii.0), f64::from(radii.1));
    let length = |r: f64| {
        if whole {
            // ceil(r*k) = r - floor(r*(1-k)), also for a negative y radius.
            (r * (4.0 / 3.0) * (SQRT_2 - 1.0)).ceil()
        } else {
            r * (4.0 / 3.0) * ((end - start) as f64 * FRAC_PI_4 / 4.0).tan()
        }
    };
    let (hx, hy) = (length(rx), length(ry));
    [(rx * x - hx * y, ry * y + hy * x), (rx * u + hx * v, ry * v - hy * u), (rx * u, ry * v)]
        .map(|(x, y)| (center.0 + x.round() as i32, center.1 + y.round() as i32))
}

/// Every nonempty even width and height through 64, both directions,
/// every ordered pair of cardinal or diagonal parametric rays. The
/// radial center is the logical center. The actual 28.4 ellipse is
/// inset only on the right and bottom. Compare every control exactly.
#[test]
fn arc_octant_controls() {
    const RAYS: [Point; 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    // Quadrant ownership on the axes follows strict sign tests.
    const QUAD: [usize; 8] = [0, 0, 0, 1, 1, 2, 3, 3];
    let (x, y) = (-7, 11);
    for a in 0..=32 {
        for b in 0..=32 {
            let rect = (x - a, y - b, x + a, y + b);
            for direction in [-1, 1] {
                let center = (16 * x - 8, 16 * y - 8);
                let radii = (16 * a - 8, direction * (16 * b - 8));
                let ray = |i: usize| (x + a * RAYS[i].0, y + direction * b * RAYS[i].1);
                for i in 0..8 {
                    for j in 0..8 {
                        let arc = gdiarc::arc(rect, ray(i), ray(j), direction > 0);
                        if a == 0 || b == 0 {
                            assert!(arc.is_none());
                            continue;
                        }
                        let arc = arc.unwrap();
                        let part = |p, q, whole| controls(p, q, whole, center, radii);
                        assert_eq!(arc.middle, center);
                        assert_eq!(arc.start, part(i, i, false)[2]);
                        let (first, last) = (QUAD[i], QUAD[j]);
                        let expected = if first == last && i < j {
                            vec![part(i, j, false)]
                        } else {
                            let quarters = (last + 3 - first) % 4;
                            let mut pieces = vec![part(i, 2 * first + 2, false)];
                            for k in 0..quarters {
                                let start = 2 * ((first + 1 + k) % 4);
                                pieces.push(part(start, start + 2, true));
                            }
                            pieces.push(part(2 * last, j, false));
                            pieces
                        };
                        assert_eq!(arc.beziers, expected, "{rect:?} {direction} {i} -> {j}");
                    }
                }
            }
        }
    }
}

/// Directly evaluate B(i/n) + tangent * B'(i/n)/(3n). The three
/// choices of tangent give an endpoint and the two neighboring
/// controls of a subcurve. Round ties towards positive infinity.
fn bernstein(p: [Point; 4], i: i64, n: i64, tangent: i64) -> Point {
    let coord = |[a, b, c, d]: [i64; 4]| {
        let j = n - i;
        let value = a * j * j * j + 3 * b * i * j * j + 3 * c * i * i * j + d * i * i * i;
        let slope = (b - a) * j * j + 2 * (c - b) * i * j + (d - c) * i * i;
        let den = n * n * n;
        (value + tangent * slope + den / 2).div_euclid(den) as i32
    };
    (coord(p.map(|v| i64::from(v.0))), coord(p.map(|v| i64::from(v.1))))
}

/// On interval [i/n,(i+1)/n], B'' is linear so its largest magnitude
/// is attained at an endpoint. Check it in rational arithmetic instead
/// of maintaining the flattener's incremental difference registers.
fn intervals(p: [Point; 4], limit: (i64, i64), mut emit: impl FnMut(i64, i64)) {
    let curvature = |[a, b, c, d]: [i64; 4], k: i64, n: i64| {
        let second = (a - 2 * b + c) * (n - k) + (b - 2 * c + d) * k;
        second.abs() * limit.1 <= limit.0 * n * n * n
    };
    let xs = p.map(|v| i64::from(v.0));
    let ys = p.map(|v| i64::from(v.1));
    let mut pending = vec![(0, 1)];
    while let Some((i, n)) = pending.pop() {
        if [i, i + 1].into_iter().all(|k| curvature(xs, k, n) && curvature(ys, k, n)) {
            emit(i, n);
        } else {
            pending.push((2 * i + 1, 2 * n));
            pending.push((2 * i, 2 * n));
        }
    }
}

/// All four control points independently on a 5 x 5 lattice. In units
/// of 1/16 pixel, GDI's single-pass error threshold is 341/32. The
/// maximum step denominator is 4, so every register update is exact.
#[test]
fn flatten_cubic_lattice() {
    let point = |i: i32| ((i % 5 - 2) * 16, (i / 5 - 2) * 16);
    for a in 0..25 {
        for b in 0..25 {
            for c in 0..25 {
                for d in 0..25 {
                    let p = [a, b, c, d].map(point);
                    let mut expected = Vec::new();
                    intervals(p, (341, 32), |i, n| {
                        assert!(n <= 4);
                        expected.push(bernstein(p, i + 1, n, 0));
                    });
                    assert_eq!(bezier::flatten(p).unwrap(), expected, "{p:?}");
                }
            }
        }
    }
}

/// Span at least 1024 pixels, requiring the two-pass flattener.
/// 3*b straddles the coarse threshold of 32768. Every residue
/// modulo eight is included, so intermediate controls exercise
/// rounding in both directions as well as exact half ties.
#[test]
fn flatten_large_subcurve_controls() {
    for a in 16384..=16415 {
        for b in 10900..=10947 {
            for sign in [-1, 1] {
                let p = [(0, 0), (a, sign * b), (a, -sign * b), (0, 0)];
                let mut expected = Vec::new();
                intervals(p, (32768, 1), |i, n| {
                    let segment = [
                        bernstein(p, i, n, 0),
                        bernstein(p, i, n, 1),
                        bernstein(p, i + 1, n, -1),
                        bernstein(p, i + 1, n, 0),
                    ];
                    // In the fine pass 6 * the second difference is
                    // bounded by four pixels, or 64 sixteenths.
                    intervals(segment, (64, 6), |k, m| {
                        expected.push(bernstein(segment, k + 1, m, 0));
                    });
                });
                assert_eq!(bezier::flatten(p).unwrap(), expected, "{p:?}");
            }
        }
    }
}
