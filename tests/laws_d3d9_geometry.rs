//! Direct3D 8/9 clipping and screen coverage with rational oracles.

use kikizake::case::checked_cases;
use kikizake::model::d3d9draw::{clip_bounds, line_cut};
use kikizake::{model::run_case, spec};

type Point = (i128, i128);

/// Clip a segment by collecting its interior endpoints and intersections
/// with the four sides. All values are in quarter pixels. With denominators
/// at most 24, no crossing can be halfway between adjacent 1/256 units.
fn segment(mut a: Point, mut b: Point, v8: bool) -> Option<(Point, Point)> {
    let inside = |(x, y)| (-2..=14).contains(&x) && (-2..=14).contains(&y);
    if !inside(a) && !inside(b) {
        for p in [&mut a, &mut b] {
            if (-2..=16).contains(&p.0) && (-2..=16).contains(&p.1) {
                *p = (p.0.min(14), p.1.min(14));
            }
        }
    }
    let high = |p, q| if v8 && (p == 16 || q == 16) { 16 } else { 14 };
    let (right, bottom) = (high(a.0, b.0), high(a.1, b.1));
    let mut points = Vec::new();
    let mut add = |n: i128, d: i128| {
        let n = n * d.signum();
        let d = d.abs();
        if d == 0 || n < 0 || n > d {
            return;
        }
        let x = a.0 * (d - n) + b.0 * n;
        let y = a.1 * (d - n) + b.1 * n;
        if (-2 * d..=right * d).contains(&x) && (-2 * d..=bottom * d).contains(&y) {
            let round = |v: i128| (64 * v + d / 2).div_euclid(d);
            points.push((round(x), round(y)));
        }
    };
    add(0, 1);
    add(1, 1);
    for x in [-2, right] { add(x - a.0, b.0 - a.0); }
    for y in [-2, bottom] { add(y - a.1, b.1 - a.1); }
    points.sort_by_key(|&(x, y)| x * (b.0 - a.0) + y * (b.1 - a.1));
    let (p, q) = (*points.first()?, *points.last()?);
    (p != q).then_some((p, q))
}

/// All ordered pairs in a quarter-pixel lattice extending a pixel past
/// a 4x4 target on every side. Also check that the original endpoints
/// survive for shading, separately from the segment used for coverage.
#[test]
fn clipped_lines_are_the_extreme_rectangle_intersections() {
    let grid: Vec<Point> = (-4..=20).flat_map(|x| (-4..=20).map(move |y| (x, y))).collect();
    let xy = |(x, y): Point| (x as f32 / 4.0, y as f32 / 4.0);
    let snap = |(x, y): Point| (64 * x, 64 * y);
    spec::take();
    for v8 in [false, true] {
        for &a in &grid {
            for &b in &grid {
                let expected = segment(a, b, v8).map(|(p, q)| (snap(a), snap(b), p, q));
                assert_eq!(line_cut(xy(a), xy(b), 4, 4, v8), expected, "{a:?} {b:?} v8={v8}");
            }
        }
    }
    let hits = spec::take();
    for id in ["D3D9.DRAW.LINECLIP", "D3D9.DRAW.LINECLIP_NEAR", "D3D9.RASTER.CLIP8SIDE"] {
        assert!(hits.contains(id), "{id}");
    }
}

/// Every triple of points with each coordinate below, on either edge,
/// between, or beyond the bounds of a 3x3 target.
#[test]
fn cut_planes_follow_strict_bounds_and_edge_ownership() {
    let coords = [-1, 0, 3, 6, 7]; // half pixels
    let points: Vec<_> = coords.into_iter().flat_map(|x| coords.map(|y| (x, y))).collect();
    spec::take();
    for &a in &points {
        for &b in &points {
            for &c in &points {
                let t = [a, b, c];
                let vertices = t.map(|(x, y)| (x as f32 / 2.0, y as f32 / 2.0));
                let xs = t.map(|p| p.0);
                let ys = t.map(|p| p.1);
                let planes = [xs.contains(&-1), xs.contains(&7), ys.contains(&-1), ys.contains(&7)];
                for v8 in [false, true] {
                    for perspective in [false, true] {
                        let bound = |axis: [i32; 3]| if perspective || v8 && axis.contains(&6) { 3.0 } else { 2.5 };
                        assert_eq!(clip_bounds(vertices, 3, 3, v8, perspective), (bound(xs), bound(ys), planes));
                    }
                }
            }
        }
    }
    let hits = spec::take();
    assert!(hits.contains("D3D9.RASTER.CLIP8") && hits.contains("D3D9.RASTER.CLIP8SIDE"));
}

fn draw(size: i32, primitive: u32, points: &[(f32, f32)]) -> Vec<String> {
    let words: String = points.iter().map(|(x, y)| format!(" {:#x} {:#x} 0 0x3f800000 0xffffffff", x.to_bits(), y.to_bits())).collect();
    let text = format!("case draw\ndevice swvp\nd9target {size} {size} 21\nd9clear 1 0 0 0\nrs set 22 1\ntss set 0 1 1\nd9fvf 0x44\nd9draw {primitive} {}{words}\nd9rt\nend\n", points.len());
    let out = run_case(&checked_cases(&text).unwrap()[0]).unwrap();
    assert_eq!(out.len(), size as usize + 2, "{text}{out:?}");
    assert_eq!(out[1], format!("px rt {size} {size} 32"));
    out[2..].to_vec()
}

/// A horizontal scan takes intersections on the half-open Y ranges
/// of the three edges. The left intersection belongs, the right does
/// not. Check both windings and all degeneracies on a 4x4 grid.
#[test]
fn triangle_dumps_match_half_open_scanlines() {
    spec::take();
    for code in 0..16usize.pow(3) {
        let t = [1, 16, 256].map(|d| ((code / d % 4) as i32, (code / d / 4 % 4) as i32));
        let rows = draw(4, 4, &t.map(|(x, y)| (x as f32, y as f32)));
        for y in 0..4 {
            let mut cuts = Vec::new();
            for i in 0..3 {
                let ((x0, y0), (x1, y1)) = (t[i], t[(i + 1) % 3]);
                if (y0.min(y1)..y0.max(y1)).contains(&y) {
                    // All possible denominators divide six.
                    cuts.push(6 * x0 + 6 * (y - y0) * (x1 - x0) / (y1 - y0));
                }
            }
            cuts.sort();
            let expected: String = (0..4).map(|x| {
                let lit = matches!(cuts.as_slice(), &[l, r] if (l..r).contains(&(6 * x)));
                if lit { "ffffffff" } else { "00000000" }
            }).collect();
            assert_eq!(rows[y as usize], expected, "{t:?} row {y}");
        }
    }
    assert!(spec::take().contains("D3D9.RASTER.TOPLEFT"));
}

/// Along both axes half-pixel ties belong to the lower numbered row
/// or column. Integer endpoints include just the start. An end a quarter
/// pixel past its center row lights its pixel iff the crossing of that
/// row is less than half a pixel back, i.e. 2 * length < 4 * rise + 1.
#[test]
fn line_ties_and_end_pixels_follow_center_crossings() {
    spec::take();
    for vertical in [false, true] {
        let point = |u, v| if vertical { (v, u) } else { (u, v) };
        for a in 0..6 {
            for b in 0..6 {
                for half in 0..=10 {
                    let v = half as f32 / 2.0;
                    let rows = draw(6, 2, &[point(a as f32, v), point(b as f32, v)]);
                    for u in 0..6 {
                        for minor in 0..6 {
                            let (x, y) = if vertical { (minor, u) } else { (u, minor) };
                            let lit = minor == half / 2 && ((a..b).contains(&u) || (b < u && u <= a));
                            assert_eq!(&rows[y][8*x..8*x+8], if lit { "ffffffff" } else { "00000000" }, "{a} {b} {half} {vertical}");
                        }
                    }
                }
            }
        }
        for length in 2..8 {
            for rise in 1..length {
                let end = point(length as f32, rise as f32 + 0.25);
                let rows = draw(8, 2, &[point(0.0, 0.0), end]);
                let (x, y) = if vertical { (rise, length) } else { (length, rise) };
                assert_eq!(&rows[y][8*x..8*x+8] == "ffffffff", 2 * length < 4 * rise + 1, "{length} {rise} {vertical}");
            }
        }
    }
    let hits = spec::take();
    for id in ["D3D9.DRAW.LINES", "D3D9.DRAW.LINEEND", "D3D9.DRAW.POINTSLINES"] {
        assert!(hits.contains(id), "{id}");
    }
}
