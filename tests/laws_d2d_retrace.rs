//! The hollow sink of a repeatedly retraced monotone cubic.
use kikizake::{case::checked_cases, model::run_case, spec::{self, clause}};
use std::fmt::Write;

/// For the explicit cubic (3ht(1-t), 3at), compute the controls of
/// each subinterval from the endpoint derivatives. The second derivative
/// is constant, so all subdivisions use the same dyadic parameter step.
/// The sink starts at the larger Y and emits each span in reverse Y order.
fn expected(a: i32, h: i32, tolerance: f32) -> String {
    let mut n = 1;
    while h.abs() as f32 > tolerance * (n * n) as f32 {
        n *= 2;
    }
    let point = |i: i32, step: i32| {
        // P(t) + P'(t) * step/(3n), including the unshifted endpoints.
        let x = h * (3 * i * (n - i) + step * (n - 2 * i));
        let y = a * (3 * i + step);
        let x = x as f32 / (n * n) as f32;
        let y = y as f32 / n as f32;
        format!("{:08x} {:08x}", x.to_bits(), y.to_bits())
    };
    let mut i = if a > 0 { n } else { 0 };
    let step = -a.signum();
    let mut out = format!("outline F 0 B {} 1", point(i, 0));
    for _ in 0..n {
        let j = i + step;
        write!(out, " C {} {} {}", point(i, step), point(j, -step), point(j, 0)).unwrap();
        i = j;
    }
    out.push_str(" E 0 hr 00000000");
    out
}

/// All one to five round trips allowed by the command length, two fill
/// modes, both Y directions at two scales, 17 signed bows and four tolerances.
#[test]
fn monotone_cubic_retraces_keep_every_subdivision() {
    let mut checked = 0;
    for a in [-2, -1, 1, 2] {
        for h in -8..=8 {
            let pair = format!(" c {h} {a} {h} {} 0 {} c {h} {} {h} {a} 0 0", 2 * a, 3 * a, 2 * a);
            for tol in [0.0625, 0.25, 1.0, 4.0] {
                let want = expected(a, h, tol);
                for rule in ["alt", "wind"] {
                    for count in 1..=5 {
                        let input = format!("case retrace\nd2path 0 {rule} m 0 0{} z\nd2outline 0 {tol}\nend\n", pair.repeat(count));
                        let case = checked_cases(&input).unwrap();
                        spec::take();
                        let got = run_case(&case[0]).unwrap_or_else(|e| panic!("{e:?}\n{input}"));
                        assert!(spec::take().contains(clause::D2D_OUTLINE.as_str()));
                        assert_eq!(got.last(), Some(&want), "{input}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 4 * 17 * 4 * 2 * 5);
}

/// Integer rectangles give an independent cell-count area oracle. Their
/// edges include disjoint rows, horizontal touching, shared spans and
/// complete overlap, in both fill modes and both contour directions.
#[test]
fn line_cuts_keep_rectangular_fill_and_area() {
    use kikizake::model::d2dtess::scan;
    let first = [0i128, 0, 4, 4];
    let rect = |[l, t, r, b]: [i128; 4]| vec![(l, t), (r, t), (r, b), (l, b)];
    let contains = |[l, t, r, b]: [i128; 4], x, y| l <= x && x < r && t <= y && y < b;
    for second in [[1, 5, 3, 7], [1, 4, 3, 6], [2, 0, 6, 4], first] {
        for reversed in [false, true] {
            let mut other = rect(second);
            if reversed {
                other.reverse();
            }
            let figs = [rect(first), other];
            for wind in [false, true] {
                let mut cells = 0;
                for y in 0..7 {
                    for x in 0..7 {
                        let a = i32::from(contains(first, x, y));
                        let b = i32::from(contains(second, x, y));
                        let winding = a + if reversed { -b } else { b };
                        cells += i32::from(if wind { winding != 0 } else { (a + b) % 2 != 0 });
                    }
                }
                let got = scan(wind, &figs).unwrap();
                assert_eq!(got.acc, f64::from(cells * 2), "{second:?} {reversed} {wind}");
                let twice_area: f64 = got.tris.iter().map(|&[(ax, ay), (bx, by), (cx, cy)]| {
                    ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)).abs()
                }).sum();
                assert_eq!(twice_area, f64::from(cells * 2), "{second:?} {reversed} {wind}");
            }
        }
    }
}
