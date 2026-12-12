//! Integer geometry references for GDI+ paths and one-pixel pens.
use kikizake::model::gdiplus::{FillMode, Round};
use kikizake::model::gppath::{Fig, Path, nominal, rasterize};
use kikizake::{
    case::checked_cases,
    model::{ModelContext, run_case},
    spec,
};

type P = (i32, i32);
const MODES: [Round; 2] = [Round::Down, Round::Nearest];

/// Quadratics written as cubics (0,0), (w,h), (2w,h), (3w,0). The
/// second derivative has constant magnitude 6|h|, so all steps have
/// the same length. Choose widths on both sides of the 14-bit guard.
/// The largest heights require subdivision in the outer 64-bit pass,
/// with integral subcurve controls. Compare each vertex and point type.
#[test]
fn parabolic_flattening_across_fixed_ranges() {
    for mode in MODES {
        for unit in [0.03125, 0.0625, 0.125, 0.25] {
            for w in [4_i64, 64, 5452, 5456, 16384] {
                for h in (-256_i64..=256).chain([-131072, -65536, -32768, 32768, 65536, 131072]) {
                    let big = (3 * w).max(h.abs()) >= 16368;
                    let tolerance = if big { 64 } else { 24 };
                    let mut n = 1;
                    while 6 * h.abs() > tolerance * n * n {
                        n *= 2;
                    }
                    for closed in [false, true] {
                        let mut path = Path::new(0);
                        let cv = |x| x as f32 * unit;
                        let controls = [(0.0, 0.0), (cv(w), cv(h)), (cv(2 * w), cv(h)), (cv(3 * w), 0.0)];
                        path.add_beziers(mode, &controls).unwrap();
                        if closed {
                            path.close_figure();
                        }
                        spec::take();
                        path.flatten(mode, None, 4.0 * unit).unwrap();
                        let hits = spec::take();
                        assert!(hits.contains("GP.PATH.FLATTEN"));
                        assert_eq!(hits.contains("GP.PATH.FLATTEN.BIG"), big);
                        assert_eq!(path.pts.len() as i64, n + 1, "w={w} h={h}");
                        for (i, p) in path.pts.iter().enumerate() {
                            let i = i as i64;
                            let x = (6 * w * i + n) / (2 * n);
                            let y = (6 * h * i * (n - i) + n * n).div_euclid(2 * n * n);
                            let kind = if i == 0 {
                                0
                            } else if i == n && closed {
                                0x81
                            } else {
                                1
                            };
                            assert_eq!((p.x, p.y, p.type_byte()), (cv(x), cv(y), kind), "w={w} h={h} i={i}");
                        }
                    }
                }
            }
        }
    }
}

fn count(x: u32, y: u32, rows: Option<u32>, inside: impl Fn(P) -> bool) -> u32 {
    let (x, y) = (16 * x as i32, 16 * y as i32);
    let Some(n) = rows else { return u32::from(inside((x, y))) };
    let mut total = 0;
    for b in 0..n as i32 {
        for a in 0..8 {
            total += u32::from(inside((x - 8 + 2 * a, y - 8 + b * 16 / n as i32)));
        }
    }
    total
}

/// Every ordered triangle on a 4x4 grid and the same contour twice.
/// Count crossings of a ray with integer determinants. Duplicating a
/// contour cancels Alternate but leaves Winding unchanged.
#[test]
fn triangle_winding_sample_grid() {
    let points: Vec<_> = (-1..=2).flat_map(|x| (-1..=2).map(move |y| (x * 16, y * 16))).collect();
    for &a in &points {
        for &b in &points {
            for &c in &points {
                let inside = |(x, y)| {
                    let mut odd = false;
                    for ((l, t), (r, b)) in [(a, b), (b, c), (c, a)] {
                        if (t > y) != (b > y) {
                            let det = (r - l) * (y - t) - (x - l) * (b - t);
                            if (b > t && det > 0) || (b < t && det < 0) {
                                odd = !odd;
                            }
                        }
                    }
                    odd
                };
                let fig = Fig { pts: vec![a, b, c], closed: true };
                let figs = [fig.clone(), fig];
                for rows in [None, Some(4), Some(8)] {
                    for fm in [FillMode::Alternate, FillMode::Winding] {
                        for n in 1..=2 {
                            let actual = rasterize(&figs[..n], fm, rows, 3, 3);
                            for x in 0..3 {
                                for y in 0..3 {
                                    let expected =
                                        if n == 2 && fm == FillMode::Alternate { 0 } else { count(x, y, rows, inside) };
                                    assert_eq!(actual.count(x, y), expected, "{a:?} {b:?} {c:?} {rows:?} ({x},{y})");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A swept half-pixel diamond has exactly three separating axes:
/// the two diagonals and the segment normal. Test a point displaced
/// by (+epsilon, +epsilon²) to implement top-left boundary ownership.
fn in_sweep((a, b): P, (c, d): P, (x, y): P) -> bool {
    [(1, 1), (1, -1), (b - d, c - a)].into_iter().all(|(u, v)| {
        if (u, v) == (0, 0) {
            return true;
        }
        let p = a * u + b * v;
        let q = c * u + d * v;
        let radius = 8 * u.abs().max(v.abs());
        let delta = u * x + v * y;
        let (lo, hi) = (p.min(q) - radius, p.max(q) + radius);
        if (u, v) > (0, 0) { lo <= delta && delta < hi } else { lo < delta && delta <= hi }
    })
}

/// Every directed segment on a 7x7 half-pixel grid, including zero
/// length. Compare aliased, 8x4 and 8x8 coverage independently.
#[test]
fn nominal_diamond_separating_axes() {
    let points: Vec<_> = (-1..=5).flat_map(|x| (-1..=5).map(move |y| (x * 8, y * 8))).collect();
    for &a in &points {
        for &b in &points {
            for rows in [None, Some(4), Some(8)] {
                let got = nominal(&[Fig { pts: vec![a, b], closed: false }], rows, 3, 3);
                for x in 0..3 {
                    for y in 0..3 {
                        assert_eq!(
                            got.count(x, y),
                            count(x, y, rows, |p| in_sweep(a, b, p)),
                            "{a:?} {b:?} {rows:?} ({x},{y})"
                        );
                    }
                }
            }
        }
    }
}

/// All ordered integer endpoints on an 8x8 bitmap, as both a single
/// line and a two-point path, through both architectures. Round the
/// exact minor coordinate to nearest, ties toward the initial minor
/// after sorting by major coordinate. Equal endpoints paint nothing.
#[test]
fn aliased_lines_and_outlines_at_pixel_centers() {
    let points: Vec<P> = (0..8).flat_map(|x| (0..8).map(move |y| (x, y))).collect();
    for arch in [32, 64] {
        ModelContext::recorded(arch,"").evaluate(|| {
            for &(a,b) in &points {
                for &(c,d) in &points {
                    let vertical = (d-b).abs() >= (c-a).abs();
                    let swap = |x,y| if vertical {(y,x)} else {(x,y)};
                    let (p,q) = (swap(a,b),swap(c,d));
                    let ((x,y),(u,v)) = (p.min(q),p.max(q));
                    let mut expected = [[false;8];8];
                    if x != u {
                        for i in x..=u {
                            let delta = (2*(i-x)*(v-y).abs()+u-x-1)/(2*(u-x));
                            let (col,row) = swap(i,y+(v-y).signum()*delta);
                            expected[row as usize][col as usize] = true;
                        }
                    }
                    for shape in ["line","lines 2"] {
                        let input = format!("case p\ngpbitmap 0 8 8 32bppARGB\ngppen 0 0xffffffff 1\ngpshape 0 pen 0 - copy 0 0 0 {shape} {a} {b} {c} {d}\ngpread 0 32bppARGB\nend\n");
                        spec::take();
                        let out = run_case(&checked_cases(&input).unwrap()[0]).unwrap();
                        let hits = spec::take();
                        assert_eq!(hits.contains("GP.PEN.EMPTY"),p==q);
                        assert_eq!(hits.contains("GP.PEN.ALIASED"),p!=q);
                        assert_eq!(hits.contains("GP.PEN.OUTLINE"),shape!="line" && p!=q);
                        assert_eq!(out[2],"shape 0 0");
                        assert_eq!(out[4],"px 8 8 32");
                        for (i,row) in expected.iter().enumerate() {
                            let want: String = row.iter().map(|&set| if set {"ffffffff"} else {"00000000"}).collect();
                            assert_eq!(out[i+5],want,"{input}row {i}");
                        }
                    }
                }
            }
        });
    }
}
