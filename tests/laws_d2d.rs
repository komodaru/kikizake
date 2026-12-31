//! Properties of the Direct2D model (src/model/d2d.rs) that hold whatever the measured details:
//! exhaustive over small domains, property-based elsewhere. With Windows' answers they are what
//! cargo-mutants counts on to catch every mutant of the model.
mod casefile;
mod pairs;
use casefile::{golden_case, input_case};
use proptest::prelude::*;
use kikizake::case::parse_cases;
use kikizake::compare::line_matches;
use kikizake::model::d2d::*;
use kikizake::model::d2dmatrix::{rotate, skew};
use kikizake::model::{self, run_case};

/// the laws are of the fitted approximations too: they answer here
fn fitted() {
    model::set_fitted(model::Fitted::Answered);
}

fn run(text: &str) -> Vec<String> {
    fitted();
    run_case(&parse_cases(&format!("case p\n{text}end\n"))[0]).unwrap()
}

/// Per-primitive antialiased polygon fills use the 1/16-pixel vertex grid and an 8x8 sample
/// grid exactly. In-range device vertices are converted as ceil(f32(16 v - 8)) + 7, the same
/// integer edge walk as the aliased rasterizer is taken in eighths of a pixel, each pixel counts
/// its 64 samples, the coverage byte is (n * 4 * 255 + 0x80) >> 8, and a general solid geometry
/// first multiplies each premultiplied channel by that byte with WARP's rounding. This
/// independent integer reference checks a finite lattice of edge-tied triangles plus sloped,
/// self-crossing, open, and multi-contour figures under finite transforms.
#[test]
fn antialiased_polygon_coverage_and_blend_are_exact() {
    let ceil_div = |a: i128, b: i128| -(-a).div_euclid(b);
    let reference = |figures: &[Vec<(f32, f32)>], wind: bool, matrix: [f32; 6], dpi: (f32, f32), dest: [u8; 4]| {
        let mut m = matrix;
        if dpi != (96.0, 96.0) {
            let (sx, sy) = (dpi.0 / 96.0, dpi.1 / 96.0);
            m = [m[0] * sx, m[1] * sy, m[2] * sx, m[3] * sy, m[4] * sx, m[5] * sy];
        }
        let mut edges = Vec::new();
        for figure in figures {
            let snapped: Vec<(i64, i64)> = figure.iter().map(|&(x, y)| {
                let dx = x * m[0] + y * m[2] + m[4];
                let dy = x * m[1] + y * m[3] + m[5];
                let snap = |v: f32| ((16.0 * v - 8.0).ceil() as i64) + 7;
                (snap(dx), snap(dy))
            }).collect();
            for k in 0..snapped.len() {
                let a = snapped[k];
                let b = snapped[(k + 1) % snapped.len()];
                let ((x0, y0), (x1, y1), d) = if b.1 < a.1 { (b, a, -1) } else { (a, b, 1) };
                let (x0, y0, x1, y1) = (i128::from(x0) * 8, i128::from(y0) * 8, i128::from(x1) * 8, i128::from(y1) * 8);
                let (ys, ye) = (ceil_div(y0, 16), ceil_div(y1, 16));
                if ye > ys {
                    edges.push((x0, y0, x1, y1, ys, ye, d));
                }
            }
        }
        let mut rows = vec![format!("{:02x}{:02x}{:02x}{:02x}", dest[0], dest[1], dest[2], dest[3]).repeat(10); 7];
        let mut counts = vec![[0u32; 10]; 7];
        for row in 0..56i128 {
            let mut active = Vec::new();
            for &(x0, y0, x1, y1, ys, ye, d) in &edges {
                if ys <= row && row < ye {
                    let dy = y1 - y0;
                    let at_row = 16 * row - y0;
                    let num = x0 * dy + at_row * (x1 - x0);
                    active.push((ceil_div(num, 16 * dy), d));
                }
            }
            active.sort();
            let mut w = 0i32;
            for k in 0..active.len().saturating_sub(1) {
                w += active[k].1;
                let inside = if wind { w != 0 } else { w % 2 != 0 };
                if inside {
                    for x in active[k].0.max(0)..active[k + 1].0.min(80) {
                        counts[(row >> 3) as usize][(x >> 3) as usize] += 1;
                    }
                }
            }
        }
        for py in 0..7 {
            for px in 0..10 {
                let n = counts[py][px];
                let mut pixel = dest.map(u32::from);
                if n != 0 {
                    let k = (n * 4 * 255 + 0x80) >> 8;
                    // General geometry uses WARP's channel multiplication before source-over.
                    let source = [0, 0, 255, 255].map(|channel| {
                        let t = channel * k;
                        ((t + (t >> 8) + 128) >> 8).min(255)
                    });
                    let inv = 255 - source[3];
                    for ch in 0..4 {
                        pixel[ch] = (source[ch] + (u32::from(dest[ch]) * inv + 127) / 255).min(255);
                    }
                }
                let pxhex = format!("{:02x}{:02x}{:02x}{:02x}", pixel[0], pixel[1], pixel[2], pixel[3]);
                let mut row = rows[py].clone().into_bytes();
                row[px * 8..px * 8 + 8].copy_from_slice(pxhex.as_bytes());
                rows[py] = String::from_utf8(row).unwrap();
            }
        }
        rows
    };

    let mut cases: Vec<(bool, String, Vec<Vec<(f32, f32)>>)> = Vec::new();
    let values = [-0.25f32, 0.0, 0.5, 0.75, 1.25, 3.0, 5.5];
    for &x0 in &values {
        for &x1 in &values {
            for &y0 in &values {
                for &y1 in &values {
                    // The complete 7^4 lattice is large; keep every edge-tied case and a
                    // stride of the sloped interior while retaining all order/degenerate classes.
                    let index = (x0.to_bits() ^ x1.to_bits() ^ y0.to_bits() ^ y1.to_bits()) % 5;
                    if ![x0, x1, y0, y1].iter().any(|v| v.fract() == 0.5) && index != 0 {
                        continue;
                    }
                    let pts = vec![(x0, y0), (x1, y0), (x0, y1)];
                    let text = format!("m {x0} {y0} {x1} {y0} {x0} {y1} z");
                    cases.push((false, text, vec![pts]));
                }
            }
        }
    }
    let singles = [
        vec![(0.125f32, 0.5f32), (8.625, 1.25), (3.25, 5.5)],
        vec![(0.5f32, 0.5f32), (8.5, 0.5), (0.5, 5.5), (8.5, 5.5)],
        vec![(0.0625f32, 0.125f32), (8.75, 0.75), (4.125, 5.875)],
        vec![(1.5f32, 1.5f32), (1.5f32, 5.5), (5.5, 1.5)],
        vec![(0.5f32, 2.0), (8.5, 2.0), (4.5, 2.0)],
    ];
    for pts in singles {
        let mut text = format!("m {} {}", pts[0].0, pts[0].1);
        for &(x, y) in pts.iter().skip(1) {
            text.push_str(&format!(" {x} {y}"));
        }
        text.push_str(" z");
        cases.push((false, text.clone(), vec![pts.clone()]));
        cases.push((true, text, vec![pts]));
    }
    cases.push((false, "m 0.5 0.5 8.5 1.5 3.5 5.5 o".to_string(), vec![vec![(0.5f32, 0.5f32), (8.5, 1.5), (3.5, 5.5)]]));
    let outer = vec![(0.5f32, 0.5f32), (9.0, 0.5), (9.0, 6.0), (0.5, 6.0)];
    let mut outer_reverse = outer.clone();
    outer_reverse.reverse();
    let hole = vec![(2.5f32, 2.0f32), (7.0, 2.0), (7.0, 4.5), (2.5, 4.5)];
    let mut hole_reverse = hole.clone();
    hole_reverse.reverse();
    for wind in [false, true] {
        for or in [false, true] {
            for hr in [false, true] {
                let o = if or { outer_reverse.clone() } else { outer.clone() };
                let h = if hr { hole_reverse.clone() } else { hole.clone() };
                let mut text = "m".to_string();
                for &(x, y) in &o {
                    text.push_str(&format!(" {x} {y}"));
                }
                text.push_str(" z m");
                for &(x, y) in &h {
                    text.push_str(&format!(" {x} {y}"));
                }
                text.push_str(" z");
                cases.push((wind, text, vec![o, h]));
            }
        }
    }

    let contexts: [(&str, [f32; 6], (f32, f32)); 4] = [
        ("", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], (96.0, 96.0)),
        ("d2xform 2 0 0 1 1.25 -0.75\n", [2.0, 0.0, 0.0, 1.0, 1.25, -0.75], (96.0, 96.0)),
        ("d2xform -1 0 0 2 9.25 2.5\n", [-1.0, 0.0, 0.0, 2.0, 9.25, 2.5], (96.0, 96.0)),
        ("d2dpi 72 144\nd2xform 1 0.25 -0.5 1 1.5 0.25\n", [1.0, 0.25, -0.5, 1.0, 1.5, 0.25], (72.0, 144.0)),
    ];
    for (context, matrix, dpi) in contexts {
        let mut input = String::from("d2target 10 7\nd2aa per\n");
        input.push_str(context);
        for (wind, path, _) in &cases {
            let mode = if *wind { "wind" } else { "alt" };
            input.push_str(&format!("d2path 0 {mode} {path}\nd2clear 0 0 0 0\nd2fillg 0 255 0 0 255\nd2read\n"));
        }
        let out = run(&input);
        let mut at = 0;
        for (wind, path, figures) in &cases {
            while at < out.len() && !out[at].starts_with("px ") { at += 1; }
            assert!(at < out.len(), "no pixels for {path}");
            let got = &out[at + 1..at + 8];
            assert_eq!(got, reference(figures, *wind, matrix, dpi, [0, 0, 0, 0]).as_slice(), "path {path} matrix {matrix:?} dpi {dpi:?}");
            at += 8;
        }
    }

    // Coverage composition is source-over the existing premultiplied destination, not a
    // replacement. Clear color 10,200,30,255 is BGRA [30,200,10,255].
    let shape = vec![vec![(0.125f32, 0.5f32), (8.625, 1.25), (3.25, 5.5)]];
    let out = run(concat!(
        "d2target 10 7
d2aa per
d2path 0 alt m 0.125 0.5 8.625 1.25 3.25 5.5 z
",
        "d2clear 10 200 30 255
d2fillg 0 255 0 0 255
d2read
"
    ));
    let px = out.iter().position(|l| l.starts_with("px ")).unwrap();
    assert_eq!(
        &out[px + 1..px + 8],
        reference(&shape, false, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], (96.0, 96.0), [30, 200, 10, 255]).as_slice(),
    );

    // Constant linear and radial gradients on the same general geometry take the same
    // coverage-scaling path as the solid fill.
    let setup = "d2target 10 7
d2aa per
d2path 0 alt m 0.125 0.5 8.625 1.25 3.25 5.5 z
d2clear 0 0 0 0
";
    let solid = run(&format!("{setup}d2fillg 0 255 0 0 255
d2read
"));
    for brush in [
        "lin 22 clamp 0 0 8 6 2 0 255 0 0 255 1 255 0 0 255",
        "rad 22 clamp 4 3 0 0 6 5 2 0 255 0 0 255 1 255 0 0 255",
    ] {
        let gradient = run(&format!("{setup}d2gradg 0 {brush}
d2read
"));
        assert_eq!(gradient, solid, "{brush}");
    }
}

/// Aliased polygon fills are WPF's fixed-point scan converter exactly: device vertices shifted
/// by half a pixel in f32 are snapped by ceil(16 v), each scan row uses the edges whose
/// [y0, y1) contains it, edge intersections are ceiling-divided in integers, and spans are
/// selected by alternate parity or winding number. Pixel centers exactly on an edge therefore
/// belong to the left/top side and not to the right/bottom side. The independent integer
/// reference below checks a lattice of right triangles, sloped and self-crossing figures,
/// open figures, and multi-contour alternate/winding cases under finite device transforms.
/// DrawLine with flat caps fills the rectangle centered on the source line. Axis-aligned
/// aliased strokes under an axis-preserving device transform use the measured end-cap
/// reconstruction and nearest-1/256 edge rounding; other aliased strokes are the source-space
/// rectangle through the fixed-point polygon scan converter. The independent references below
/// reproduce both integer/f32 operation orders, including reversed lines, exact grid ties,
/// reflections, axis swaps, zero/overflowing lengths, and nonfinite input suppression.
#[test]
fn line_stroke_rectangle_construction_is_exact() {
    let ceil_div = |a: i64, b: i64| -(-a).div_euclid(b);
    let scan = |poly: Vec<(i64, i64)>| {
        let mut edges = Vec::new();
        for k in 0..poly.len() {
            let a = poly[k];
            let b = poly[(k + 1) % poly.len()];
            let ((x0, y0), (x1, y1), d) = if b.1 < a.1 { (b, a, -1) } else { (a, b, 1) };
            let (ys, ye) = (ceil_div(y0, 16), ceil_div(y1, 16));
            if ye > ys {
                edges.push((x0, y0, x1, y1, ys, ye, d));
            }
        }
        let mut rows = vec!["00000000".repeat(12); 9];
        for row in 0..9i64 {
            let mut active = Vec::new();
            for &(x0, y0, x1, y1, ys, ye, d) in &edges {
                if ys <= row && row < ye {
                    let dy = y1 - y0;
                    let at_row = 16 * row - y0;
                    let num = x0 * dy + at_row * (x1 - x0);
                    active.push((ceil_div(num, 16 * dy), d));
                }
            }
            active.sort();
            let mut w = 0i32;
            for k in 0..active.len().saturating_sub(1) {
                w += active[k].1;
                if w != 0 {
                    for x in active[k].0.max(0)..active[k + 1].0.min(12) {
                        let mut bytes = rows[row as usize].clone().into_bytes();
                        bytes[x as usize * 8..x as usize * 8 + 8].copy_from_slice(b"0000ffff");
                        rows[row as usize] = String::from_utf8(bytes).unwrap();
                    }
                }
            }
        }
        rows
    };
    let device_matrix = |matrix: [f32; 6], dpi: (f32, f32)| {
        let mut m = matrix;
        if dpi != (96.0, 96.0) {
            let (sx, sy) = (dpi.0 / 96.0, dpi.1 / 96.0);
            m = [m[0] * sx, m[1] * sy, m[2] * sx, m[3] * sy, m[4] * sx, m[5] * sy];
        }
        m
    };
    let axis_preserving = |m: [f32; 6]| (m[1] == 0.0 && m[2] == 0.0) || (m[0] == 0.0 && m[3] == 0.0);
    let apply = |m: [f32; 6], x: f32, y: f32| (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5]);
    let reference = |line: [f32; 4], width: f32, matrix: [f32; 6], dpi: (f32, f32)| {
        let world = device_matrix(matrix, dpi);
        let [x0, y0, x1, y1] = line;
        let h = width * 0.5;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 || !length.is_finite() || !width.is_finite() || line.iter().chain(world.iter()).any(|v| !v.is_finite()) {
            return vec!["00000000".repeat(12); 9];
        }
        if (dx == 0.0 || dy == 0.0) && axis_preserving(world) {
            let inverse = 1.0 / length;
            let (ux, uy) = (dx * inverse, dy * inverse);
            let (x0, y0) = apply(world, x0, y0);
            let x1 = x0 + (ux * world[0] + uy * world[2]) * length;
            let y1 = y0 + (ux * world[1] + uy * world[3]) * length;
            let (nx, ny) = (-uy * h, ux * h);
            let (sx, sy) = (nx * world[0] + ny * world[2], nx * world[1] + ny * world[3]);
            let device = [
                (x0 + sx, y0 + sy), (x1 + sx, y1 + sy),
                (x1 - sx, y1 - sy), (x0 - sx, y0 - sy),
            ];
            let snap_axis = |v: f32| {
                let rounded = (f64::from(v) * 256.0).round_ties_even() / 256.0;
                (16.0 * rounded - 8.0).ceil() as i64
            };
            return scan(device.into_iter().map(|(x, y)| (snap_axis(x), snap_axis(y))).collect());
        }
        let (nx, ny) = (-dy / length * h, dx / length * h);
        let corners = vec![
            (x0 + nx, y0 + ny), (x1 + nx, y1 + ny),
            (x1 - nx, y1 - ny), (x0 - nx, y0 - ny),
        ];
        let mut shifted = world;
        shifted[4] -= 0.5;
        shifted[5] -= 0.5;
        scan(corners.into_iter().map(|(x, y)| {
            let (x, y) = apply(shifted, x, y);
            ((16.0 * f64::from(x)).ceil() as i64, (16.0 * f64::from(y)).ceil() as i64)
        }).collect())
    };

    let lines = [
        [1.5f32, 2.5, 10.5, 2.5],
        [10.5f32, 2.5, 1.5, 2.5],
        [2.5f32, 0.5, 2.5, 8.0],
        [2.5f32, 8.0, 2.5, 0.5],
        [0.5f32, 0.75, 10.5, 6.75],
        [10.5f32, 6.75, 0.5, 0.75],
        [1.25f32, 8.25, 9.75, 0.5],
        [3.0f32, 1.5, 7.0, 1.5],
    ];
    let widths = [0.5f32, 1.0, 1.5, 2.25, 4.0];
    let contexts: [(&str, [f32; 6], (f32, f32)); 4] = [
        ("", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], (96.0, 96.0)),
        ("d2xform 2 0 0 1 0.75 -0.5\n", [2.0, 0.0, 0.0, 1.0, 0.75, -0.5], (96.0, 96.0)),
        ("d2xform -1 0 0 2 11.25 1.5\n", [-1.0, 0.0, 0.0, 2.0, 11.25, 1.5], (96.0, 96.0)),
        ("d2xform 0 1 -1 0 10.5 2.25\n", [0.0, 1.0, -1.0, 0.0, 10.5, 2.25], (96.0, 96.0)),
    ];
    for (context, matrix, dpi) in contexts {
        let mut input = String::from("d2target 12 9\nd2aa aliased\n");
        input.push_str(context);
        let mut cases = Vec::new();
        for line in lines {
            for width in widths {
                cases.push((line, width));
            }
        }
        for (line, width) in &cases {
            input.push_str(&format!("d2clear 0 0 0 0\nd2line {} {} {} {} {} 255 0 0 255\nd2read\n", line[0], line[1], line[2], line[3], width));
        }
        let out = run(&input);
        let mut at = 0;
        for &(line, width) in &cases {
            while at < out.len() && !out[at].starts_with("px ") { at += 1; }
            assert!(at < out.len(), "no pixels for {line:?}");
            let got = &out[at + 1..at + 10];
            assert_eq!(got, reference(line, width, matrix, dpi).as_slice(), "line {line:?} width {width} matrix {matrix:?}");
            at += 10;
        }
    }

    // Zero and overflowing lengths, nonfinite endpoints/widths, and nonfinite transforms draw
    // nothing; the draw session remains usable after a finite transform is restored.
    let unchanged: Vec<String> = (0..3).map(|_| "1ec80aff".repeat(3)).collect();
    for line in [
        "2 2 2 2 2",
        "0 0 3.4e38 3.4e38 2",
        "0x7f800000 0 2 2 2",
        "0 0 2 2 0x7fc00000",
    ] {
        let out = run(&format!("d2target 3 3\nd2aa aliased\nd2clear 10 200 30 255\nd2line {line} 255 0 0 255\nd2read\n"));
        let px = out.iter().position(|l| l.starts_with("px ")).unwrap();
        assert_eq!(&out[px + 1..px + 4], unchanged.as_slice(), "{line}");
    }
    let out = run(concat!(
        "d2target 3 3\nd2aa aliased\nd2clear 10 200 30 255\n",
        "d2xform 0x7f800000 0 0 1 0 0\nd2line 0 1 3 1 1 255 0 0 255\nd2read\n",
        "d2xform 1 0 0 1 0 0\nd2line 0 1 1 1 1 255 0 0 255\nd2read\n"
    ));
    let marks: Vec<usize> = out.iter().enumerate().filter_map(|(i, l)| l.starts_with("px ").then_some(i)).collect();
    assert_eq!(&out[marks[0] + 1..marks[0] + 4], unchanged.as_slice());
    assert!(out[marks[1] + 1].starts_with("0000ffff"), "finite drawing resumes: {out:?}");
}


#[test]
fn polygon_fill_fixed_point_scan_conversion_is_exact() {
    let ceil_div = |a: i64, b: i64| -(-a).div_euclid(b);
    let reference = |figures: &[Vec<(f32, f32)>], wind: bool, matrix: [f32; 6], dpi: (f32, f32)| {
        let mut m = matrix;
        if dpi != (96.0, 96.0) {
            let (sx, sy) = (dpi.0 / 96.0, dpi.1 / 96.0);
            m = [m[0] * sx, m[1] * sy, m[2] * sx, m[3] * sy, m[4] * sx, m[5] * sy];
        }
        m[4] -= 0.5;
        m[5] -= 0.5;
        let mut edges = Vec::new();
        for figure in figures {
            let snapped: Vec<(i64, i64)> = figure.iter().map(|&(x, y)| {
                let dx = x * m[0] + y * m[2] + m[4];
                let dy = x * m[1] + y * m[3] + m[5];
                ((16.0 * f64::from(dx)).ceil() as i64, (16.0 * f64::from(dy)).ceil() as i64)
            }).collect();
            for k in 0..snapped.len() {
                let a = snapped[k];
                let b = snapped[(k + 1) % snapped.len()];
                let ((x0, y0), (x1, y1), d) = if b.1 < a.1 { (b, a, -1) } else { (a, b, 1) };
                let (ys, ye) = (ceil_div(y0, 16), ceil_div(y1, 16));
                if ye > ys {
                    edges.push((x0, y0, x1, y1, ys, ye, d));
                }
            }
        }
        let mut rows = vec!["00000000".repeat(10); 7];
        for row in 0..7i64 {
            let mut active = Vec::new();
            for &(x0, y0, x1, y1, ys, ye, d) in &edges {
                if ys <= row && row < ye {
                    let dy = y1 - y0;
                    let at_row = 16 * row - y0;
                    let num = x0 * dy + at_row * (x1 - x0);
                    active.push((ceil_div(num, 16 * dy), d));
                }
            }
            active.sort();
            let mut w = 0i32;
            for k in 0..active.len().saturating_sub(1) {
                w += active[k].1;
                let inside = if wind { w != 0 } else { w % 2 != 0 };
                if inside {
                    let (xa, xb) = (active[k].0, active[k + 1].0);
                    for x in xa.max(0)..xb.min(10) {
                        let mut bytes = rows[row as usize].clone().into_bytes();
                        bytes[x as usize * 8..x as usize * 8 + 8].copy_from_slice(b"0000ffff");
                        rows[row as usize] = String::from_utf8(bytes).unwrap();
                    }
                }
            }
        }
        rows
    };

    let mut cases: Vec<(bool, String, Vec<Vec<(f32, f32)>>)> = Vec::new();
    let values = [-0.5f32, 0.0, 0.5, 1.25, 3.0, 5.5];
    for &x0 in &values {
        for &x1 in &values {
            for &y0 in &values {
                for &y1 in &values {
                    let pts = vec![(x0, y0), (x1, y0), (x0, y1)];
                    let text = format!("m {x0} {y0} {x1} {y0} {x0} {y1} z");
                    cases.push((false, text, vec![pts]));
                }
            }
        }
    }
    // Sloped, horizontal-edge, vertical-edge, exact-center, bowtie, open, and degenerate figures.
    let single = [
        vec![(0.5f32, 0.5f32), (8.5, 1.25), (3.25, 5.5)],
        vec![(0.5f32, 0.5f32), (8.5, 0.5), (8.5, 5.5), (0.5, 5.5)],
        vec![(0.5f32, 0.5f32), (4.5, 0.5), (8.5, 5.5), (0.5, 5.5)],
        vec![(0.5f32, 0.5f32), (8.5, 0.5), (0.5, 5.5), (8.5, 5.5)],
        vec![(1.5f32, 1.5f32), (1.5f32, 5.5), (5.5, 1.5)],
        vec![(0.0f32, 0.0), (9.0, 0.0), (4.5, 6.0)],
        vec![(2.0f32, 0.5), (2.0, 5.5), (2.0, 3.5)],
        vec![(0.5f32, 2.0), (8.5, 2.0), (4.5, 2.0)],
    ];
    for pts in single {
        let mut text = format!("m {} {}", pts[0].0, pts[0].1);
        for &(x, y) in pts.iter().skip(1) {
            text.push_str(&format!(" {x} {y}"));
        }
        text.push_str(" z");
        cases.push((false, text.clone(), vec![pts.clone()]));
        cases.push((true, text, vec![pts]));
    }
    // An open figure is filled as closed.
    let open = vec![(0.5f32, 0.5f32), (8.5, 1.5), (3.5, 5.5)];
    cases.push((false, "m 0.5 0.5 8.5 1.5 3.5 5.5 o".to_string(), vec![open]));
    // Nested contours in the same and opposite orientations distinguish alternate from winding.
    let outer_cw = vec![(0.5f32, 0.5f32), (9.0, 0.5), (9.0, 6.0), (0.5, 6.0)];
    let mut outer_ccw = outer_cw.clone();
    outer_ccw.reverse();
    let hole_cw = vec![(2.5f32, 2.0f32), (7.0, 2.0), (7.0, 4.5), (2.5, 4.5)];
    let mut hole_ccw = hole_cw.clone();
    hole_ccw.reverse();
    for wind in [false, true] {
        for outer_reverse in [false, true] {
            for hole_reverse in [false, true] {
                let o = if outer_reverse { outer_ccw.clone() } else { outer_cw.clone() };
                let h = if hole_reverse { hole_ccw.clone() } else { hole_cw.clone() };
                let mut text = "m".to_string();
                for &(x, y) in &o {
                    text.push_str(&format!(" {x} {y}"));
                }
                text.push_str(" z m");
                for &(x, y) in &h {
                    text.push_str(&format!(" {x} {y}"));
                }
                text.push_str(" z");
                cases.push((wind, text, vec![o, h]));
            }
        }
    }
    // Overlapping contours of both orientations exercise nonzero accumulation past ±1.
    let a = vec![(0.5f32, 0.5f32), (7.5, 0.5), (7.5, 5.5), (0.5, 5.5)];
    let b = vec![(3.0f32, 2.0f32), (9.0, 2.0), (9.0, 6.0), (3.0, 6.0)];
    for wind in [false, true] {
        let mut text = "m".to_string();
        for &(x, y) in &a {
            text.push_str(&format!(" {x} {y}"));
        }
        text.push_str(" z m");
        for &(x, y) in &b {
            text.push_str(&format!(" {x} {y}"));
        }
        text.push_str(" z");
        cases.push((wind, text, vec![a.clone(), b.clone()]));
    }

    let contexts: [(&str, [f32; 6], (f32, f32)); 4] = [
        ("", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], (96.0, 96.0)),
        ("d2xform 2 0 0 1 1.25 -0.75\n", [2.0, 0.0, 0.0, 1.0, 1.25, -0.75], (96.0, 96.0)),
        ("d2xform -1 0 0 2 9.25 2.5\n", [-1.0, 0.0, 0.0, 2.0, 9.25, 2.5], (96.0, 96.0)),
        ("d2dpi 72 144\nd2xform 1 0.25 -0.5 1 1.5 0.25\n", [1.0, 0.25, -0.5, 1.0, 1.5, 0.25], (72.0, 144.0)),
    ];
    for (context, matrix, dpi) in contexts {
        let mut input = String::from("d2target 10 7\nd2aa aliased\n");
        input.push_str(context);
        for (wind, path, _) in &cases {
            let mode = if *wind { "wind" } else { "alt" };
            input.push_str(&format!("d2path 0 {mode} {path}\nd2clear 0 0 0 0\nd2fillg 0 255 0 0 255\nd2read\n"));
        }
        let out = run(&input);
        let mut at = 0;
        for (wind, path, figures) in &cases {
            while at < out.len() && !out[at].starts_with("px ") { at += 1; }
            assert!(at < out.len(), "no pixels for {path}");
            let got = &out[at + 1..at + 8];
            assert_eq!(got, reference(figures, *wind, matrix, dpi).as_slice(), "path {path} matrix {matrix:?} dpi {dpi:?}");
            at += 8;
        }
    }
}

/// Rectangle fills use the measured fixed-point rules exactly: the rectangle is put in order,
/// transformed by the device matrix, rounded to the nearest 1/256 pixel with ties to even, and
/// either half-open sampled on the aliased 28.4 grid or coverage-counted on the antialiased
/// 8x8 sample grid. The independent reference checks every ordered, reversed, degenerate,
/// fractional, edge-tied, negative and off-screen pair in a finite lattice under identity,
/// scaled/translated, reflected, dpi-scaled, and axis-swapped device matrices, together with
/// the wide-clipping and nonfinite-input boundaries.
#[test]
fn rectangle_fill_fixed_point_grid_is_exact() {
    let ceil_div = |a: i64, b: i64| -(-a).div_euclid(b);
    let expected = |rect: [f32; 4], matrix: [f32; 6], dpi: (f32, f32)| {
        let mut m = matrix;
        if dpi != (96.0, 96.0) {
            let (sx, sy) = (dpi.0 / 96.0, dpi.1 / 96.0);
            m = [m[0] * sx, m[1] * sy, m[2] * sx, m[3] * sy, m[4] * sx, m[5] * sy];
        }
        let (l, r) = if rect[0] <= rect[2] { (rect[0], rect[2]) } else { (rect[2], rect[0]) };
        let (t, b) = if rect[1] <= rect[3] { (rect[1], rect[3]) } else { (rect[3], rect[1]) };
        let apply = |x: f32, y: f32| (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5]);
        let corners = [apply(l, t), apply(r, t), apply(r, b), apply(l, b)];
        let x0 = corners.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let x1 = corners.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let y0 = corners.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let y1 = corners.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        // The measured solid-rectangle path first rounds each device edge to the nearest
        // 1/256 pixel with ties to even, then places pixel centers on the 28.4 integers.
        let edge = |v: f32| {
            let rounded = (f64::from(v) * 256.0).round_ties_even() / 256.0;
            (16.0 * rounded - 8.0).ceil() as i64
        };
        let (xa, xb) = (ceil_div(edge(x0), 16), ceil_div(edge(x1), 16));
        let (ya, yb) = (ceil_div(edge(y0), 16), ceil_div(edge(y1), 16));
        let mut rows = vec!["00000000".repeat(12); 8];
        for y in ya.max(0)..yb.min(8) {
            for x in xa.max(0)..xb.min(12) {
                let mut row = rows[y as usize].clone().into_bytes();
                row[x as usize * 8..x as usize * 8 + 8].copy_from_slice(b"0000ffff");
                rows[y as usize] = String::from_utf8(row).unwrap();
            }
        }
        rows
    };
    let edges = [-0.5f32, 0.0, 0.5, 1.25, 3.0, 10.5];
    let mut rects = Vec::new();
    for &x0 in &edges {
        for &x1 in &edges {
            for &y0 in &edges {
                for &y1 in &edges {
                    rects.push([x0, y0, x1, y1]);
                }
            }
        }
    }
    // Half-open edge ties exactly halfway between two 1/256 grid points. Several pixel
    // positions are needed because round-ties-to-even alternates at adjacent grid points.
    for x in [0.5f32, 1.5, 2.5, 3.5] {
        for side in [-1.0f32, 1.0] {
            let tie = x + side / 512.0;
            rects.push([tie, 0.5, 8.5, 3.5]);
            rects.push([0.5, 0.5, tie, 3.5]);
            rects.push([0.5, tie, 8.5, 3.5]);
            rects.push([0.5, 0.5, 8.5, tie]);
        }
    }
    let contexts: [(&str, [f32; 6], (f32, f32)); 5] = [
        ("", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], (96.0, 96.0)),
        ("d2xform 2 0 0 1 1.25 -0.75\n", [2.0, 0.0, 0.0, 1.0, 1.25, -0.75], (96.0, 96.0)),
        ("d2xform -1 0 0 2 10.25 3.5\n", [-1.0, 0.0, 0.0, 2.0, 10.25, 3.5], (96.0, 96.0)),
        ("d2dpi 72 144\nd2xform 1.5 0 0 0.75 0.25 1.5\n", [1.5, 0.0, 0.0, 0.75, 0.25, 1.5], (72.0, 144.0)),
        ("d2xform 0 1 -1 0 10.25 1.5\n", [0.0, 1.0, -1.0, 0.0, 10.25, 1.5], (96.0, 96.0)),
    ];
    for (context, matrix, dpi) in contexts {
        let mut input = String::from("d2target 12 8\nd2aa aliased\n");
        input.push_str(context);
        for r in &rects {
            input.push_str(&format!("d2clear 0 0 0 0\nd2fill {} {} {} {} 255 0 0 255\nd2read\n", r[0], r[1], r[2], r[3]));
        }
        let out = run(&input);
        let mut at = 0;
        for r in &rects {
            while at < out.len() && !out[at].starts_with("px ") { at += 1; }
            assert!(at < out.len(), "no pixels for {r:?}");
            let got = &out[at + 1..at + 9];
            let want = expected(*r, matrix, dpi);
            assert_eq!(got, want.as_slice(), "rect {r:?} matrix {matrix:?} dpi {dpi:?}");
            at += 9;
        }
    }

    // Per-primitive antialiasing uses the same rounded device edges before coverage. In the
    // 8x8 sample grid an axis-aligned rectangle covers the product of its sample spans; the
    // opaque red channel and alpha are the fill coverage byte.
    let aa_expected = |rect: [f32; 4], matrix: [f32; 6], dpi: (f32, f32)| {
        let mut m = matrix;
        if dpi != (96.0, 96.0) {
            let (sx, sy) = (dpi.0 / 96.0, dpi.1 / 96.0);
            m = [m[0] * sx, m[1] * sy, m[2] * sx, m[3] * sy, m[4] * sx, m[5] * sy];
        }
        let (l, r) = if rect[0] <= rect[2] { (rect[0], rect[2]) } else { (rect[2], rect[0]) };
        let (t, b) = if rect[1] <= rect[3] { (rect[1], rect[3]) } else { (rect[3], rect[1]) };
        let apply = |x: f32, y: f32| (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5]);
        let corners = [apply(l, t), apply(r, t), apply(r, b), apply(l, b)];
        let x0 = corners.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let x1 = corners.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let y0 = corners.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let y1 = corners.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        let snap = |v: f32| {
            let rounded = (f64::from(v) * 256.0).round_ties_even() / 256.0;
            (16.0 * rounded).ceil() as i64 - 1
        };
        let (xa, xb) = (ceil_div(snap(x0), 2), ceil_div(snap(x1), 2));
        let (ya, yb) = (ceil_div(snap(y0), 2), ceil_div(snap(y1), 2));
        let mut rows = vec!["00000000".repeat(12); 8];
        for py in 0..8i64 {
            for px in 0..12i64 {
                let xn = (xb.min((px + 1) * 8) - xa.max(px * 8)).max(0) as u32;
                let yn = (yb.min((py + 1) * 8) - ya.max(py * 8)).max(0) as u32;
                let n = xn * yn;
                if n != 0 {
                    let k = (n * 4 * 255 + 0x80) >> 8;
                    let pxhex = format!("0000{k:02x}{k:02x}");
                    let mut row = rows[py as usize].clone().into_bytes();
                    row[px as usize * 8..px as usize * 8 + 8].copy_from_slice(pxhex.as_bytes());
                    rows[py as usize] = String::from_utf8(row).unwrap();
                }
            }
        }
        rows
    };
    for (context, matrix, dpi) in contexts {
        let mut input = String::from("d2target 12 8\nd2aa per\n");
        input.push_str(context);
        for r in &rects {
            input.push_str(&format!("d2clear 0 0 0 0\nd2fill {} {} {} {} 255 0 0 255\nd2read\n", r[0], r[1], r[2], r[3]));
        }
        let out = run(&input);
        let mut at = 0;
        for r in &rects {
            while at < out.len() && !out[at].starts_with("px ") { at += 1; }
            let got = &out[at + 1..at + 9];
            assert_eq!(got, aa_expected(*r, matrix, dpi).as_slice(), "aa rect {r:?} matrix {matrix:?}");
            at += 9;
        }
    }

    // Once any device vertex passes the rectangle guard, the contour is clipped to the
    // Y strip and then the X strip and rasterized without the nearest-1/256 step. For an
    // axis-aligned rectangle the visible small-target result is the clamped edge range.
    let wide_rows = |rect: [f32; 4]| {
        let edge = |v: f32| (f64::from(v) * 16.0 - 8.0).ceil() as i64;
        let guard = 524287.0f32;
        let x0 = rect[0].min(rect[2]).clamp(-guard, guard);
        let x1 = rect[0].max(rect[2]).clamp(-guard, guard);
        let y0 = rect[1].min(rect[3]).clamp(-guard, guard);
        let y1 = rect[1].max(rect[3]).clamp(-guard, guard);
        let (xa, xb) = (ceil_div(edge(x0), 16), ceil_div(edge(x1), 16));
        let (ya, yb) = (ceil_div(edge(y0), 16), ceil_div(edge(y1), 16));
        let mut rows = vec!["00000000".repeat(12); 8];
        for y in ya.max(0)..yb.min(8) {
            for x in xa.max(0)..xb.min(12) {
                let mut row = rows[y as usize].clone().into_bytes();
                row[x as usize * 8..x as usize * 8 + 8].copy_from_slice(b"0000ffff");
                rows[y as usize] = String::from_utf8(row).unwrap();
            }
        }
        rows
    };
    let wide = [
        [-1000000.0, -1000000.0, 1000000.0, 1000000.0],
        [-1000000.0, 0.5, 1000000.0, 3.5],
        [-1000000.0, 0.501, 1000000.0, 3.499],
        [0.501, -1000000.0, 3.499, 1000000.0],
    ];
    let mut input = String::from("d2target 12 8\nd2aa aliased\n");
    for r in &wide {
        input.push_str(&format!("d2clear 0 0 0 0\nd2fill {} {} {} {} 255 0 0 255\nd2read\n", r[0], r[1], r[2], r[3]));
    }
    let out = run(&input);
    let mut at = 0;
    for r in &wide {
        while at < out.len() && !out[at].starts_with("px ") { at += 1; }
        let got = &out[at + 1..at + 9];
        assert_eq!(got, wide_rows(*r).as_slice(), "wide rect {r:?}");
        at += 9;
    }

    // A nonfinite rectangle or target transform leaves the destination untouched in both
    // antialias modes; restoring a finite transform makes the session draw again.
    for aa in ["aliased", "per"] {
        for rect in ["0x7f800000 0 2 2", "0 0x7fc00000 2 2", "0 0 0xff800000 2"] {
            let out = run(&format!("d2target 2 2\nd2aa {aa}\nd2clear 10 200 30 255\nd2fill {rect} 255 0 0 255\nd2read\n"));
            let px = out.iter().position(|l| l.starts_with("px ")).unwrap();
            assert_eq!(&out[px + 1..px + 3], ["1ec80aff".repeat(2).as_str(), "1ec80aff".repeat(2).as_str()], "{aa} {rect}");
        }
        let out = run(&format!("d2target 2 2\nd2aa {aa}\nd2clear 10 200 30 255\nd2xform 0x7f800000 0 0 1 0 0\nd2fill 0 0 2 2 255 0 0 255\nd2read\nd2xform 1 0 0 1 0 0\nd2fill 0 0 1 1 255 0 0 255\nd2read\n"));
        let marks: Vec<usize> = out.iter().enumerate().filter_map(|(i, l)| l.starts_with("px ").then_some(i)).collect();
        assert_eq!(&out[marks[0] + 1..marks[0] + 3], ["1ec80aff".repeat(2).as_str(), "1ec80aff".repeat(2).as_str()], "{aa} nonfinite transform");
        assert_eq!(out[marks[1] + 1], format!("0000ffff{}", "1ec80aff"), "{aa} finite transform");
    }
}

/// Each primitive fill entry point has the geometry fill's output and session state in both AA modes.
#[test]
fn primitive_fill_entry_points_agree() {
    let primitives = [
        ("d2fillell", "d2ell", "4.25 3.75 3.25 2.5"),
        ("d2fillell", "d2ell", "4.25 3.75 0 2.5"),
        ("d2fillell", "d2ell", "4.25 3.75 -3.25 2.5"),
        ("d2fillrrect", "d2rrect", ".75 1.25 8 6.5 2.5 1.25"),
        ("d2fillrrect", "d2rrect", "8 6.5 .75 1.25 0 1.25"),
        ("d2fillrrect", "d2rrect", ".75 1.25 8 6.5 9 -7"),
    ];
    let contexts = [
        "d2dpi 96 96\nd2xform 1 0 0 1 0 0\n",
        "d2dpi 72 144\nd2xform -1 0 0 1 9 0\n",
        "d2dpi 120 96\nd2xform .75 .25 -.125 1 1 0\nd2clip 1 1 8 6 aliased\n",
    ];
    for aa in ["aliased", "per"] {
        for (primitive, geometry, args) in primitives {
            for context in contexts {
                let target = format!("d2target 11 8\nd2aa {aa}\nd2clear 32 41 77 151\n{context}");
                let suffix = "d2flush\nd2read\n";
                let direct = run(&format!("{target}{primitive} {args} 51 26 113 192\n{suffix}"));
                // Geometry creation reports an extra line before the target and drawing output.
                let via_geometry = run(&format!("{geometry} 0 {args}\n{target}d2fillg 0 51 26 113 192\n{suffix}"));
                let (_, drawing) = via_geometry.split_first().expect("geometry creation result");
                assert_eq!(direct.as_slice(), drawing, "{primitive} {args} {aa} {context}");
            }
        }
    }
}

/// Probing a compatible target and beginning a compatible session agree on creation and initial state.
#[test]
fn compatible_creation_and_begin_agree() {
    let parent = concat!(
        "d2target 7 9\nd2dpi 120 144\nd2aa aliased\n",
        "d2xform 2 .25 -.5 1 2 3\nd2tags 15 31\n",
    );
    for dimensions in ["null null", "null 5 4", "2.5 3.75 null", "2.5 3.75 5 4"] {
        for format in ["null", "unknown", "a8", "bgra"] {
            for alpha in ["unknown", "premul", "straight", "ignore"] {
                for options in ["none", "gdi"] {
                    let parameters = format!("{dimensions} {format} {alpha} {options}");
                    let query = run(&format!("{parent}d2compatible {parameters}\n"));
                    let session = run(&format!("{parent}d2compatbegin {parameters}\nd2info\n"));
                    assert_eq!(query[1], session[1], "{parameters}");
                    if query[1] == "compatible 00000000" {
                        assert_eq!(query[2], session[2], "{parameters}");
                    } else {
                        assert_eq!(run(&format!("{parent}d2info\n"))[1], session[2], "{parameters}");
                    }
                }
            }
        }
    }
}

/// The compatible child restores its parent's state and exports only a successful requested bitmap.
#[test]
fn compatible_child_restores_parent() {
    let parent = concat!(
        "d2target 7 9\nd2dpi 120 144\nd2aa aliased\nd2tags 15 31\n",
        "d2clear 32 41 77 151\nd2bmp 0 1 1 192042ff\nd2bmp 1 1 1 192042ff\n",
        "d2bmp 2 1 1 192042ff\nd2bmp 3 1 1 192042ff\n",
    );
    let queries = "d2info\nd2bmpinfo 0\nd2bmpinfo 1\nd2bmpinfo 2\nd2bmpinfo 3\nd2read\n";
    let root = run(&format!("{parent}{queries}"));
    let root_info = root.iter().position(|line| line.starts_with("info ")).unwrap();
    for slot in ["null", "0", "1", "2", "3"] {
        for child_context in ["", "d2clip 0 0 3 4 aliased\n"] {
            let child = concat!(
                "d2compatbegin null 4 4 bgra premul none\n",
                "d2clear 200 33 71 255\nd2tags 7 11\n",
            );
            let trial = run(&format!("{parent}{child}{child_context}d2compatend {slot}\n{queries}"));
            let info = trial.iter().position(|line| line.starts_with("info ")).unwrap();
            assert_eq!(root[root_info], trial[info]);
            assert_eq!(root[root_info + 5..], trial[info + 5..]);
            let end = trial.iter().find(|line| line.starts_with("compatend ")).unwrap();
            let successful = child_context.is_empty();
            assert_eq!(end == "compatend 00000000 0 0", successful);
            for (i, name) in ["0", "1", "2", "3"].iter().enumerate() {
                let (before, after) = (&root[root_info + 1 + i], &trial[info + 1 + i]);
                if successful && slot == *name {
                    assert!(after.contains(" px 4 4 dpi 42f00000 43100000 "), "{after}");
                    assert_ne!(before, after);
                } else {
                    assert_eq!(before, after);
                }
            }
        }
    }
}

/// Source WIC DPI does not enter bitmap creation, even when the target supplies the output DPI.
#[test]
fn wic_source_dpi_is_ignored_for_all_import_formats() {
    for (source, bytes) in [
        ("", "0040204009081c1e"),
        ("a8 ", "401e"),
        ("bgr ", "0040204009081c1e"),
        ("straight-bgra ", "0040204009081c1e"),
    ] {
        for (properties, output_dpi) in [("nullprops", ""), ("alpha premul", " dpi 0 0"), ("alpha ignore", " dpi 144 192")] {
            let import = |wicdpi| run(&format!(
                "d2target 6 4\nd2aa aliased\nd2dpi 120 150\nd2bmpwic 0 2 1 {source}{properties} wicdpi {wicdpi}{output_dpi} {bytes}\n\
                 d2bmpinfo 0\nd2drawbmp 0 0 0 2 1 1 nearest\nd2read\n",
            ));
            assert_eq!(import("96 96"), import("200 300"), "{source} {properties}");
        }
    }
}

/// Each ordering of one triangle yields the same mesh coverage and draw result.
#[test]
fn mesh_coverage_is_independent_of_vertex_order() {
    let permutations = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]];
    for aa in ["aliased", "per"] {
        for transform in ["1 0 0 1 0 0", "-1 0 0 1 7 0"] {
            for points in [
                ["1 1", "5 1", "1 5"],
                ["1.5 .5", "5.5 1.5", "2.5 5.5"],
                ["-2 1", "5 1", "1 5"],
                ["1 1", "3 3", "5 5"],
            ] {
                let draw = |[a, b, c]: [usize; 3]| run(&format!(
                    "d2target 7 7\nd2aa {aa}\nd2xform {transform}\nd2tags 19 37\n\
                     d2fillmesh 255 31 77 128 {} {} {}\nd2flush\nd2read\n",
                    points[a], points[b], points[c],
                ));
                let expected = draw([0, 1, 2]);
                for order in permutations.into_iter().skip(1) {
                    assert_eq!(expected, draw(order), "{aa} {transform} {points:?} {order:?}");
                }
            }
        }
    }
}

#[test]
fn oversized_curve_overflow_preserves_the_draw_session() {
    for aa in ["aliased", "per"] {
        for shape in [
            "d2ell 0 3 3 1.5e38 2",
            "d2ell 0 0 3 2 2\nd2xform 2e38 0 0 1 3 0",
        ] {
            let setup = format!("d2target 8 8\nd2aa {aa}\nd2clear 19 55 87 201\n{shape}\n");
            let marker = "d2xform 1 0 0 1 0 0\nd2fill 0 7 1 8 255 0 0 255\nd2read\n";
            assert_eq!(
                run(&format!("{setup}d2fillg 0 255 255 255 255\n{marker}")),
                run(&format!("{setup}{marker}")),
            );
        }
    }
}

/// the oracle's half-up rounding of a float to a byte (D2D.GRAD)
fn oracle_rnd_up(x: f32) -> u8 {
    let r = x.round_ties_even();
    let r = if (r - x).partial_cmp(&-0.5) == Some(std::cmp::Ordering::Equal) { r + 1.0 } else { r };
    r.clamp(0.0, 255.0) as u8
}

/// the oracle's texel conversion: clamped, premultiplied, rounded half up; gamma 1.0 through
/// the 3354-step sRGB table and an integer premultiply
fn oracle_post(c: [f32; 4], gamma: Gamma) -> [u8; 4] {
    let c = c.map(|v| v.clamp(0.0, 1.0));
    let a = c[3];
    match gamma {
        Gamma::Srgb => [oracle_rnd_up(c[2] * a * 255.0), oracle_rnd_up(c[1] * a * 255.0), oracle_rnd_up(c[0] * a * 255.0), oracle_rnd_up(a * 255.0)],
        Gamma::Linear => {
            let a8 = oracle_rnd_up(a * 255.0);
            let enc = |v: f32| -> u8 {
                if v <= 0.0 {
                    0
                } else if v >= 1.0 {
                    255
                } else {
                    let x = v * 3354.0;
                    let r = x.round_ties_even();
                    let r = if (r - x).partial_cmp(&-0.5) == Some(std::cmp::Ordering::Equal) { r + 1.0 } else { r };
                    let i = f64::from(r.max(0.0) as u32) / 3354.0;
                    let srgb = if i < 0.0031308 { 12.92 * i } else { 1.055 * i.powf(1.0 / 2.4) - 0.055 };
                    (255.0 * srgb).round().clamp(0.0, 255.0) as u8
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

/// the oracle's f32 color lerp
fn oracle_mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|k| (1.0 - t) * a[k] + t * b[k])
}

/// the oracle's FillGradientSpan: center colors where no stop falls inside the texel, else the
/// box average of the texel's pieces, each lerped at its midpoint and weighed by its width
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

/// the oracle's radial inverse mapping, replicating the measured parallelogram inversion's
/// exact f32 arithmetic: the rectangle (0, 0)-(S, S) onto the center and the radii's ends,
/// inverted, scaled over N; centered axis-aligned clamp mappings use separate reciprocals
fn oracle_radial_matrix(c0: P, px: P, py: P, s1: f32, tn: u16, centered_clamp: bool) -> [f32; 6] {
    let (l, t, r, b) = (0f32, 0f32, s1, s1);
    let ((x0, y0), (x1, y1), (x2, y2)) = (c0, px, py);
    let (bt, tb, rl, tt, lr, ll) = (b - t, t - b, r - l, t - t, l - r, l - l);
    let tl = t * l;
    let d = ((tb * l) - (rl * t)) + ((b * r) - tl);
    let inv = 1.0 / d;
    let m11 = (((bt * x1) + (tb * x0)) + (tt * x2)) * inv;
    let m12 = (((bt * y1) + (tb * y0)) + (tt * y2)) * inv;
    let m21 = (((ll * x1) + (lr * x0)) + (rl * x2)) * inv;
    let m22 = (((ll * y1) + (lr * y0)) + (rl * y2)) * inv;
    let (brtl, tlbl, tlrt) = ((b * r) - tl, tl - (b * l), tl - (r * t));
    let m31 = (((tlbl * x1) + (brtl * x0)) + (tlrt * x2)) * inv;
    let m32 = (((tlbl * y1) + (brtl * y0)) + (tlrt * y2)) * inv;
    let det = m11 * m22 - m12 * m21;
    let i = 1.0 / det;
    let k = 1.0 / f32::from(tn);
    let mut m: [f32; 6] = [i * m22, -m12 * i, -m21 * i, i * m11, (m21 * m32 - m22 * m31) * i, (m12 * m31 - m11 * m32) * i];
    if centered_clamp && det.is_finite() {
        if m12 == 0.0 && m21 == 0.0 {
            m[0] = 1.0 / m11;
            m[3] = 1.0 / m22;
        } else if m11 == 0.0 && m22 == 0.0 {
            m[1] = 1.0 / m21;
            m[2] = 1.0 / m12;
        }
    }
    m.map(|v| v * k)
}

/// the oracle's world mapping of the construction points, replicating the measured order
fn oracle_radial_map(w: &[f32; 6], x: f32, y: f32) -> P {
    ((y * w[2] + x * w[0]) + w[4], (y * w[3] + x * w[1]) + w[5])
}

/// the oracle's matrix product, replicating the measured order: a then b
fn oracle_mul(a: &[f32; 6], b: &[f32; 6]) -> [f32; 6] {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

/// the oracle's matrix application: (x m11 + y m21) + m31 ordering
fn oracle_apply(m: &[f32; 6], x: f32, y: f32) -> P {
    ((x * m[0] + y * m[2]) + m[4], (x * m[1] + y * m[3]) + m[5])
}

/// the oracle's radial pixel mapping, offset-first like the measured sampler: the non-focal
/// path contracts the translation into the y product
fn oracle_radial_point(m: &[f32; 6], offset_first: bool, x: usize, y: usize) -> P {
    let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
    let (a, b, c, d, tx, ty) = (m[0], m[1], m[2], m[3], m[4], m[5]);
    if offset_first {
        (a * cx + (c * cy + tx), b * cx + (d * cy + ty))
    } else {
        ((a * cx + c * cy) + tx, (b * cx + d * cy) + ty)
    }
}

/// the oracle's extend-mode texel addressing
fn oracle_extend_index(ext: Extend, i: i64, n: usize) -> usize {
    let n = i64::try_from(n).unwrap();
    let k = match ext {
        Extend::Clamp => i.clamp(0, n - 1),
        Extend::Wrap => i.rem_euclid(n),
        Extend::Mirror => {
            let p = i.rem_euclid(2 * n);
            if p < n { p } else { 2 * n - 1 - p }
        }
    };
    usize::try_from(k).unwrap_or(0)
}

fn ar(g: &Geom) -> f32 {
    fitted();
    match area(g, 0.25).unwrap() {
        Measure::Value(v) => v,
        Measure::BadNumber => f32::NAN,
    }
}

fn rect(l: f32, t: f32, r: f32, b: f32) -> Geom {
    Geom::Rect([l, t, r, b])
}

fn path(wind: bool, figs: &[&[(f32, f32)]]) -> Geom {
    Geom::Path { wind, figs: figs.iter().map(|p| Figure { pts: p.to_vec(), closed: true, hollow: false }).collect() }
}


/// All ordered triangles on the 5 x 5 lattice of multiples of 1/64 around
/// zero. Both fill modes, open and closed, including collinear and repeated
/// vertices. Integer determinants give exact areas on both scanner grids.
#[test]
fn lattice_triangle_area_and_tessellation() {
    let points: Vec<_> = (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x, y))).collect();
    let mut checked = 0;
    for &a in &points {
        for &b in &points {
            for &c in &points {
                let det: i32 = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
                let pts = [a, b, c].map(|(x, y)| (x as f32 / 64.0, y as f32 / 64.0));
                for wind in [false, true] {
                    for closed in [false, true] {
                        let fig = Figure { pts: pts.to_vec(), closed, hollow: false };
                        let g = Geom::Path { wind, figs: vec![fig] };
                        let expected = det.abs() as f32 / 8192.0;
                        assert_eq!(area(&g, 0.25).unwrap(), Measure::Value(expected), "{g:?}");
                        let tris = kikizake::model::d2dtess::tessellate(&g, 0.25).unwrap();
                        assert_eq!(tris.len(), usize::from(det != 0), "{g:?}: {tris:?}");
                        for [p, q, r] in tris {
                            assert!([p, q, r].iter().all(|v| pts.contains(v)), "{g:?}");
                            let twice = (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
                            assert_eq!(twice, 2.0 * expected, "{g:?}");
                        }
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 62500);
}

/// CompareWithGeometry's generic polygon relation follows exact closed-set area semantics:
/// separated figures are disjoint, touching boundaries without shared area are overlap,
/// containment is decided by equality of the intersection area with either figure's area, and
/// partial overlap is overlap. The cases use paths rather than the rectangle fast path.
#[test]
fn polygon_shape_relation_table_is_exact() {
    let square = |l: f32, t: f32, r: f32, b: f32| path(false, &[&[(l, t), (r, t), (r, b), (l, b)]]);
    let unit = square(0.0, 0.0, 1.0, 1.0);
    let cases = [
        (square(2.0, 0.0, 3.0, 1.0), 1),
        (square(1.0, 0.0, 2.0, 1.0), 4),
        (square(1.0, 1.0, 2.0, 2.0), 4),
        (square(0.25, 0.25, 0.75, 0.75), 3),
        (square(-1.0, -1.0, 2.0, 2.0), 2),
        (square(0.5, 0.5, 1.5, 1.5), 4),
        (square(0.0, 0.0, 1.0, 1.0), 2),
    ];
    for (other, want) in cases {
        assert_eq!(relation(&unit, &other).unwrap(), want, "unit vs {other:?}");
    }
    assert_eq!(relation(&square(0.25, 0.25, 0.75, 0.75), &unit).unwrap(), 2);
    assert_eq!(relation(&unit, &square(0.25, 0.25, 0.75, 0.75)).unwrap(), 3);
}

#[test]
fn hollow_recuts_keep_exact_axis_vertices() {
    let output = run(concat!(
        "d2path 0 alt h -4 4 6 6 3 -1 z m 8 -4 -6 -4 1 2 o\n",
        "d2rect 1 -2 -2 4 4\n",
        "d2combine 0 1 intersect\n",
    ));
    // The hollow run and the filled contour end at the same exact x = 0 crossing.
    let expected = concat!(
        "combine F 0 B c0000000 40249249 1 L 00000000 3f924925 E 0 ",
        "B 40800000 3faaaaab 1 L 4059ca82 bd74898d E 0 ",
        "B c0000000 c0000000 0 L 40800000 c0000000 L 40800000 bf124925 ",
        "L 4059ca82 bd74898d L 3f800000 40000000 L 00000000 3f924925 ",
        "L c0000000 bf124925 L c0000000 c0000000 E 1 hr 00000000",
    );
    assert_eq!(output.last().map(String::as_str), Some(expected));
}

#[test]
fn folded_contours_keep_interior_vertices() {
    let expected = concat!(
        "combine F 0 B 40000000 40000000 1 E 0 B 3f800000 3f800000 1 E 0 ",
        "B 00000000 00000000 0 L 40800000 00000000 L 40800000 40800000 ",
        "L 00000000 40800000 L 00000000 00000000 E 1 hr 00000000",
    );
    for fold in [
        "m 1 1 2 2 1 1 3 3 1 1 o",
        "m 1 1 3 3 z h 1 3 3 1 o",
    ] {
        let output = run(&format!(
            "d2path 0 alt m 0 0 4 0 4 4 0 4 z {fold}\nd2rect 1 -2 -2 4 4\nd2combine 0 1 intersect\n",
        ));
        assert_eq!(output.last().map(String::as_str), Some(expected), "{fold}");
    }
}

/// unimodular integer matrices and power-of-two scales: their inverses are exact, and inverting
/// twice gives the matrix back
#[test]
fn exact_inverses_are_involutions() {
    let mut n = 0;
    for a in -2i32..=2 {
        for b in -2i32..=2 {
            for c in -2i32..=2 {
                for d in -2i32..=2 {
                    if a * d - b * c != 1 && a * d - b * c != -1 {
                        continue;
                    }
                    let m = [a as f32, b as f32, c as f32, d as f32, 3.0, -5.0];
                    let (ok, i) = invert(&m);
                    assert!(ok);
                    let p = mul(&m, &i);
                    assert_eq!(p.map(|v| v + 0.0), IDENTITY, "{m:?} times its inverse");
                    assert_eq!(invert(&i).1.map(|v| v + 0.0), m, "{m:?}");
                    n += 1;
                }
            }
        }
    }
    assert!(n > 50);
    for k in -8..8 {
        let s = (k as f32).exp2();
        assert_eq!(invert(&[s, 0.0, 0.0, s, 1.0, 1.0]).1, [1.0 / s, -0.0, -0.0, 1.0 / s, -1.0 / s, -1.0 / s]);
    }
}

/// singular matrices are reported and left alone; the executor's answer prints the same matrix
#[test]
fn singular_matrices_are_left_alone() {
    for m in [[1.0, 2.0, 2.0, 4.0, 5.0, 6.0], [0.0; 6], [1e-30, 0.0, 0.0, 1e-30, 0.0, 0.0]] {
        assert_eq!(invert(&m), (false, m));
    }
    let out = run("d2inv 1 2 2 4 5 6\n");
    assert_eq!(out, vec![format!("inv 0 0 {}", [1.0f32, 2.0, 2.0, 4.0, 5.0, 6.0].map(hex).join(" "))]);
}

/// every right angle in -3600..=3600 is an exact permutation matrix, and the center stays put
#[test]
fn right_angles_are_exact() {
    for k in -40i32..=40 {
        let m = rotate(k as f32 * 90.0, 3.0, -2.0);
        let (c, s) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][k.rem_euclid(4) as usize];
        assert_eq!([m[0], m[1], m[2], m[3]].map(|v| v + 0.0), [c, s, -s + 0.0, c], "{k} right angles");
        assert_eq!(apply(&m, 3.0, -2.0), (3.0, -2.0));
    }
}


/// Bitmap creation's validation table is exact for the byte-sized format/alpha/dpi states. A
/// failing creation leaves the slot empty, and a successful one exposes the measured DIP/dpi
/// metadata through d2bmpinfo.
#[test]
fn bitmap_creation_validation_table_is_exact() {
    let cases = [
        ("d2bmp 0 1 1 010203ff", "bmp 00000000"),
        ("d2bmp 0 1 1 alpha premul 010203ff", "bmp 00000000"),
        ("d2bmp 0 1 1 alpha ignore 010203ff", "bmp 00000000"),
        ("d2bmp 0 1 1 alpha straight 010203ff", "bmp 88982f80"),
        ("d2bmp 0 1 1 a8 7f", "bmp 00000000"),
        ("d2bmp 0 1 1 a8 alpha straight 7f", "bmp 00000000"),
        ("d2bmp 0 1 1 a8 alpha premul 7f", "bmp 00000000"),
        ("d2bmp 0 1 1 a8 alpha ignore 7f", "bmp 88982f80"),
        ("d2bmp 0 1 1 dpi 0 96 010203ff", "bmp 80070057"),
        ("d2bmp 0 1 1 dpi 96 -1 010203ff", "bmp 80070057"),
        ("d2bmp 0 1 1 dpi 192 48 010203ff", "bmp 00000000"),
        ("d2bmpwic 0 1 1 010203ff", "bmp 00000000"),
        ("d2bmpwic 0 1 1 bgr 010203ff", "bmp 00000000"),
        ("d2bmpwic 0 1 1 straight-bgra 010203ff", "bmp 88982f80"),
        ("d2bmpwic 0 1 1 a8 7f", "bmp 00000000"),
        ("d2bmpwic 0 1 1 format a8 010203ff", "bmp 80070057"),
        ("d2bmpwic 0 1 1 format bgra 010203ff", "bmp 00000000"),
        ("d2bmpwic 0 1 1 a8 format a8 7f", "bmp 00000000"),
        ("d2bmpwic 0 1 1 a8 format bgra 7f", "bmp 80070057"),
        ("d2bmpwic 0 1 1 nullprops 010203ff", "bmp 00000000"),
    ];
    for (command, expected) in cases {
        let out = run(&format!("d2target 2 2\n{command}\nd2bmpinfo 0\n"));
        assert!(out.iter().any(|line| line == expected), "{command}: {out:?}");
        if expected == "bmp 00000000" {
            assert!(out.iter().any(|line| line.starts_with("bmpinfo ")), "{command}: {out:?}");
        } else {
            assert!(out.iter().any(|line| line == "nobmp"), "{command}: {out:?}");
        }
    }
}

fn pixels_hex(px: &[[u8; 4]]) -> String {
    px.iter().flatten().map(|byte| format!("{byte:02x}")).collect()
}

/// Bitmap-to-bitmap copying is the clipped half-open rectangle operation on the full boundary
/// lattice of a 3x2 source and 3x3 destination: source rectangle edges 0..=3, destination points
/// 0..=3 in both axes. Every resulting bitmap is made observable by an opaque 1:1 nearest draw.
#[test]
fn bitmap_copy_lattice_matches_independent_clipping_reference() {
    let (sw, sh, dw, dh) = (3usize, 2usize, 3usize, 3usize);
    let source: Vec<[u8; 4]> = (0..sw * sh).map(|i| {
        let v = (0x20 + i * 0x17) as u8;
        [v, v ^ 0x5a, v.rotate_left(3), 0xff]
    }).collect();
    let initial = vec![[1u8, 2, 3, 0xff]; dw * dh];
    let source_hex = pixels_hex(&source);
    let initial_hex = pixels_hex(&initial);
    let coords = [0usize, 1, 2, 3];
    let mut checked = 0usize;
    for &x in &coords {
        for &y in &coords {
            for &l in &coords {
                for &t in &coords {
                    for &r in &coords {
                        for &b in &coords {
                            let mut want = initial.clone();
                            let width = r.min(sw).saturating_sub(l).min(dw.saturating_sub(x));
                            let height = b.min(sh).saturating_sub(t).min(dh.saturating_sub(y));
                            for row in 0..height {
                                for col in 0..width {
                                    want[(y + row) * dw + x + col] = source[(t + row) * sw + l + col];
                                }
                            }
                            let text = format!(
                                "d2target 3 3\nd2bmp 0 3 2 {source_hex}\nd2bmp 1 3 3 {initial_hex}\nd2bmpcopy 1 0 {x} {y} {l} {t} {r} {b}\nd2drawbmp 1 0 0 3 3 1 nearest\nd2read\n"
                            );
                            let out = run(&text);
                            assert!(out.iter().any(|line| line == "bmpcopy 00000000"), "copy {x},{y} {l},{t},{r},{b}: {out:?}");
                            let rows: Vec<&str> = out.iter().filter(|line| line.chars().all(|c| c.is_ascii_hexdigit()) && line.len() == dw * 8).map(String::as_str).collect();
                            let want_rows: Vec<String> = want.chunks_exact(dw).map(pixels_hex).collect();
                            assert_eq!(rows, want_rows.iter().map(String::as_str).collect::<Vec<_>>(), "copy {x},{y} rect {l},{t},{r},{b}");
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 4096);
}


/// Flush reports and clears the first render-target fault with the tags captured when that fault
/// was raised; raising the same error again after changing the tags does not replace it. The empty target has the success record; after one flush the fault is gone, so the
/// next flush is successful again even if the current tags changed in between.
#[test]
fn flush_reports_first_fault_with_captured_tags_and_clears_it() {
    let out = run(concat!(
        "d2target 2 2\n",
        "d2flush\n",
        "d2tags 5 6\n",
        "d2aa per\n",
        "d2fillmesh 1 2 3 4 0 0 2 0 0 2\n",
        "d2tags 9 10\n",
        "d2unclip\n",
        "d2flush\n",
        "d2flush\n"
    ));
    let flushes: Vec<&str> = out.iter().filter(|line| line.starts_with("flush ")).map(String::as_str).collect();
    assert_eq!(flushes, [
        "flush 00000000 0 0",
        "flush 88990001 5 6",
        "flush 00000000 0 0",
    ], "{out:?}");
    assert!(out.iter().any(|line| line == "mesh 00000000"), "{out:?}");
}


/// The text antialias mode reads back as last set, a fresh target and a block that was never saved
/// hold the default (0), and a saved block brings back the mode it was saved with, for every pair of
/// modes; setting one leaves the geometry antialias mode alone.
#[test]
fn text_antialias_mode_reads_back_and_travels_with_the_state_block() {
    for saved in 0..4 {
        for current in 0..4 {
            let out = run(&format!(
                "d2target 2 2\nd2textaa get\nd2aa aliased\nd2textaa {saved}\nd2state save\nd2textaa {current}\nd2textaa get\nd2state restore\nd2textaa get\nd2info\n"
            ));
            let got: Vec<&str> = out.iter().filter(|line| line.starts_with("textaa ")).map(String::as_str).collect();
            let want = [0, saved, current, current, saved].map(|mode| format!("textaa {mode}"));
            assert_eq!(got, want, "saved {saved}, current {current}: {out:?}");
            assert!(out.iter().any(|line| line.starts_with("info ") && line.contains(" aa 1 ")), "{out:?}");
        }
        let out = run(&format!("d2target 2 2\nd2textaa {saved}\nd2state restore\nd2textaa get\n"));
        assert_eq!(out.last().map(String::as_str), Some("textaa 0"), "restore without a save, after {saved}: {out:?}");
    }
}

fn extend_index_reference(mode: &str, i: i64, n: i64) -> usize {
    let k = match mode {
        "clamp" => i.clamp(0, n - 1),
        "wrap" => i.rem_euclid(n),
        "mirror" => {
            let p = i.rem_euclid(2 * n);
            if p < n { p } else { 2 * n - 1 - p }
        }
        _ => unreachable!(),
    };
    k as usize
}

/// A bitmap brush samples the inverse brush transform at pixel centers, nearest-neighbor, and
/// resolves out-of-range texels independently in x and y. Every ordered pair of extend modes is
/// checked on a lattice that crosses several periods, together with scale/translation matrices.
#[test]
fn bitmap_brush_nearest_extend_matrix_is_exact() {
    let source = [[10u8, 20, 30, 255], [40, 50, 60, 255], [70, 80, 90, 255], [100, 110, 120, 255]];
    let hex = pixels_hex(&source);
    for ex in ["clamp", "wrap", "mirror"] {
        for ey in ["clamp", "wrap", "mirror"] {
            for matrix in [None, Some([2.0f32, 0.0, 0.0, 2.0, 1.0, 1.0]), Some([0.5, 0.0, 0.0, 1.5, -1.25, 0.75])] {
                let suffix = matrix.map(|m| format!(" {} {} {} {} {} {}", m[0], m[1], m[2], m[3], m[4], m[5])).unwrap_or_default();
                let out = run(&format!("d2target 6 5\nd2bmp 0 2 2 {hex}\nd2bbrush 0 0 0 6 5 {ex} {ey} nearest{suffix}\nd2read\n"));
                let rows: Vec<&str> = out.iter().filter(|line| line.len() == 48 && line.chars().all(|c| c.is_ascii_hexdigit())).map(String::as_str).collect();
                let m = matrix.unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
                let mut want = Vec::new();
                for y in 0..5i64 {
                    let mut row = String::new();
                    for x in 0..6i64 {
                        let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
                        let det = f64::from(m[0]) * f64::from(m[3]) - f64::from(m[1]) * f64::from(m[2]);
                        let (px, py) = (cx - f64::from(m[4]), cy - f64::from(m[5]));
                        let u = (f64::from(m[3]) * px - f64::from(m[2]) * py) / det;
                        let v = (-f64::from(m[1]) * px + f64::from(m[0]) * py) / det;
                        let ix = extend_index_reference(ex, u.floor() as i64, 2);
                        let iy = extend_index_reference(ey, v.floor() as i64, 2);
                        for byte in source[iy * 2 + ix] {
                            row += &format!("{byte:02x}");
                        }
                    }
                    want.push(row);
                }
                assert_eq!(rows, want.iter().map(String::as_str).collect::<Vec<_>>(), "{ex}/{ey} {matrix:?}");
            }
        }
    }
}



/// DrawBitmap nearest sampling evaluates the destination-to-source affine mapping at each pixel
/// center, floors the source coordinates, and clamps texel indices independently in x and y.
/// Aligned integer destinations make the filled device-pixel set exact; fractional source rectangles
/// exercise the scaling lattice in both directions.
#[test]
fn bitmap_draw_nearest_sampling_matches_independent_reference() {
    let (tw, th, sw, sh) = (8usize, 7usize, 4usize, 3usize);
    let clear = [3u8, 2, 1, 255];
    let source: Vec<[u8; 4]> = (0..sw * sh).map(|i| {
        let v = (11 + i * 19) as u8;
        [v, v ^ 0x55, v.rotate_left(2), 255]
    }).collect();
    let source_hex = pixels_hex(&source);
    let cases: [([f32; 4], [f32; 4]); 5] = [
        ([0.0, 0.0, 4.0, 3.0], [0.0, 0.0, 4.0, 3.0]),
        ([1.0, 1.0, 7.0, 6.0], [0.25, 0.5, 3.75, 2.5]),
        ([0.0, 0.0, 8.0, 7.0], [0.5, 0.25, 3.5, 2.75]),
        ([2.0, 0.0, 5.0, 4.0], [1.0, 0.0, 4.0, 3.0]),
        ([0.0, 2.0, 8.0, 5.0], [3.5, 2.5, 0.5, 0.25]),
    ];
    for (dst, src) in cases {
        let out = run(&format!(
            "d2target {tw} {th}\nd2aa aliased\nd2clear {} {} {} {}\nd2bmp 0 {sw} {sh} {source_hex}\nd2drawbmp 0 {} {} {} {} 1 nearest {} {} {} {}\nd2read\n",
            clear[2], clear[1], clear[0], clear[3],
            dst[0], dst[1], dst[2], dst[3], src[0], src[1], src[2], src[3]
        ));
        let rows: Vec<&str> = out.iter().filter(|line| line.len() == tw * 8 && line.chars().all(|c| c.is_ascii_hexdigit())).map(String::as_str).collect();
        let ordered_src = [src[0].min(src[2]), src[1].min(src[3]), src[0].max(src[2]), src[1].max(src[3])];
        let mut want = Vec::new();
        for y in 0..th {
            let mut row = String::new();
            for x in 0..tw {
                let inside = x as f32 >= dst[0] && (x as f32) < dst[2] && y as f32 >= dst[1] && (y as f32) < dst[3];
                let px = if inside {
                    let cx = x as f64 + 0.5;
                    let cy = y as f64 + 0.5;
                    let u = f64::from(ordered_src[0]) + (cx - f64::from(dst[0])) * f64::from(ordered_src[2] - ordered_src[0]) / f64::from(dst[2] - dst[0]);
                    let v = f64::from(ordered_src[1]) + (cy - f64::from(dst[1])) * f64::from(ordered_src[3] - ordered_src[1]) / f64::from(dst[3] - dst[1]);
                    let ix = (u.floor() as i64).clamp(0, sw as i64 - 1) as usize;
                    let iy = (v.floor() as i64).clamp(0, sh as i64 - 1) as usize;
                    source[iy * sw + ix]
                } else {
                    clear
                };
                for byte in px {
                    row += &format!("{byte:02x}");
                }
            }
            want.push(row);
        }
        assert_eq!(rows, want.iter().map(String::as_str).collect::<Vec<_>>(), "dst {dst:?} src {src:?}");
    }
}


/// DrawBitmap linear sampling subtracts the texel-center half, splits each coordinate into a
/// floored tap and a 1/256 fraction (normalizing a rounded-up fraction into the next tap), then
/// interpolates down columns before across rows with the integer rounding recurrence.
#[test]
fn bitmap_draw_linear_sampling_matches_independent_reference() {
    let (tw, th, sw, sh) = (8usize, 7usize, 4usize, 3usize);
    let clear = [3u8, 2, 1, 255];
    let source: Vec<[u8; 4]> = (0..sw * sh).map(|i| {
        let v = (11 + i * 19) as u8;
        [v, v ^ 0x55, v.rotate_left(2), 255]
    }).collect();
    let source_hex = pixels_hex(&source);
    let cases: [([f32; 4], [f32; 4]); 5] = [
        ([0.0, 0.0, 4.0, 3.0], [0.0, 0.0, 4.0, 3.0]),
        ([1.0, 1.0, 7.0, 6.0], [0.25, 0.5, 3.75, 2.5]),
        ([0.0, 0.0, 8.0, 7.0], [0.5, 0.25, 3.5, 2.75]),
        ([2.0, 0.0, 5.0, 4.0], [1.0, 0.0, 4.0, 3.0]),
        ([0.0, 2.0, 8.0, 5.0], [3.5, 2.5, 0.5, 0.25]),
    ];
    for (dst, src) in cases {
        let out = run(&format!(
            "d2target {tw} {th}\nd2aa aliased\nd2clear {} {} {} {}\nd2bmp 0 {sw} {sh} {source_hex}\nd2drawbmp 0 {} {} {} {} 1 linear {} {} {} {}\nd2read\n",
            clear[2], clear[1], clear[0], clear[3],
            dst[0], dst[1], dst[2], dst[3], src[0], src[1], src[2], src[3]
        ));
        let rows: Vec<&str> = out.iter().filter(|line| line.len() == tw * 8 && line.chars().all(|c| c.is_ascii_hexdigit())).map(String::as_str).collect();
        let ordered_src = [src[0].min(src[2]), src[1].min(src[3]), src[0].max(src[2]), src[1].max(src[3])];
        let texel = |i: i64, j: i64| {
            let ix = i.clamp(0, sw as i64 - 1) as usize;
            let iy = j.clamp(0, sh as i64 - 1) as usize;
            source[iy * sw + ix]
        };
        let lerp = |a: u32, b: u32, f: u32| (a * (256 - f) + b * f + 128) / 256;
        let mut want = Vec::new();
        for y in 0..th {
            let mut row = String::new();
            for x in 0..tw {
                let inside = x as f32 >= dst[0] && (x as f32) < dst[2] && y as f32 >= dst[1] && (y as f32) < dst[3];
                let px = if inside {
                    let cx = x as f64 + 0.5;
                    let cy = y as f64 + 0.5;
                    let mut u = f64::from(ordered_src[0]) + (cx - f64::from(dst[0])) * f64::from(ordered_src[2] - ordered_src[0]) / f64::from(dst[2] - dst[0]);
                    let mut v = f64::from(ordered_src[1]) + (cy - f64::from(dst[1])) * f64::from(ordered_src[3] - ordered_src[1]) / f64::from(dst[3] - dst[1]);
                    u -= 0.5;
                    v -= 0.5;
                    let (mut i, mut j) = (u.floor() as i64, v.floor() as i64);
                    let mut fu = ((u - u.floor()) * 256.0 + 0.5).floor() as u32;
                    let mut fv = ((v - v.floor()) * 256.0 + 0.5).floor() as u32;
                    if fu == 256 {
                        fu = 0;
                        i += 1;
                    }
                    if fv == 256 {
                        fv = 0;
                        j += 1;
                    }
                    let (a, b, c, d) = (texel(i, j), texel(i + 1, j), texel(i, j + 1), texel(i + 1, j + 1));
                    std::array::from_fn(|k| {
                        lerp(lerp(u32::from(a[k]), u32::from(c[k]), fv), lerp(u32::from(b[k]), u32::from(d[k]), fv), fu) as u8
                    })
                } else {
                    clear
                };
                for byte in px {
                    row += &format!("{byte:02x}");
                }
            }
            want.push(row);
        }
        assert_eq!(rows, want.iter().map(String::as_str).collect::<Vec<_>>(), "dst {dst:?} src {src:?}");
    }
}


fn bitmap_opacity_reference_sample(
    source: &[[u8; 4]], sw: usize, sh: usize, world: [f32; 6], dst: [f32; 4], src: [f32; 4],
    interp_linear: bool, opacity: f32, x: usize, y: usize,
) -> [u8; 4] {
    let sx = (dst[2] - dst[0]) / (src[2] - src[0]);
    let sy = (dst[3] - dst[1]) / (src[3] - src[1]);
    let bm = [sx, 0.0, 0.0, sy, dst[0] - src[0] * sx, dst[1] - src[1] * sy];
    let mul_ref = |a: [f32; 6], b: [f32; 6]| [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ];
    let m = mul_ref(bm, world);
    let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
    let (u, v) = if interp_linear {
        let [a, b, c, d, tx, ty] = m;
        let inv_det = 1.0 / (a * d - b * c);
        let inverse = [d * inv_det, -b * inv_det, -c * inv_det, a * inv_det, (c * ty - d * tx) * inv_det, (b * tx - a * ty) * inv_det];
        let x32 = x as f32 + 0.5;
        let y32 = y as f32 + 0.5;
        (f64::from(x32 * inverse[0] + y32 * inverse[2] + inverse[4]), f64::from(x32 * inverse[1] + y32 * inverse[3] + inverse[5]))
    } else {
        let m64 = m.map(f64::from);
        let det = m64[0] * m64[3] - m64[1] * m64[2];
        let (px, py) = (cx - m64[4], cy - m64[5]);
        ((m64[3] * px - m64[2] * py) / det, (-m64[1] * px + m64[0] * py) / det)
    };
    let texel = |i: i64, j: i64| {
        let ix = i.clamp(0, sw as i64 - 1) as usize;
        let iy = j.clamp(0, sh as i64 - 1) as usize;
        source[iy * sw + ix]
    };
    let apply_opacity = |sample: f32| ((sample * opacity) * 255.0).round_ties_even() as u8;
    if !interp_linear {
        return texel(u.floor() as i64, v.floor() as i64).map(|b| apply_opacity(f32::from(b) / 255.0));
    }
    let (u, v) = (u - 0.5, v - 0.5);
    let (i, j) = (u.floor() as i64, v.floor() as i64);
    let fraction = |v: f64, floor: bool| {
        let bias = if floor { 0.0 } else { 0.5 };
        ((v - v.floor()) * 256.0 + bias).floor() as u32
    };
    let (fu, fv) = (fraction(u, true), fraction(v, false));
    let (a, b, c, d) = (texel(i, j), texel(i + 1, j), texel(i, j + 1), texel(i + 1, j + 1));
    std::array::from_fn(|k| {
        let (a, b, c, d) = (u32::from(a[k]), u32::from(b[k]), u32::from(c[k]), u32::from(d[k]));
        let sample = ((a * (256 - fv) + c * fv) >> 1) * (256 - fu)
            + ((b * (256 - fv) + d * fv) >> 1) * fu;
        let sample = u16::try_from(sample >> 8).unwrap_or_default();
        apply_opacity(f32::from(sample) / (128.0 * 255.0))
    })
}

/// A mixed-axis world transform selects the weighted bitmap interpolation path. There an opacity
/// below one is applied to the normalized sample with seven fraction bits retained (nearest uses
/// the byte-normalized sample), rather than by the ordinary integer byte scaling. Interior pixels
/// are compared exactly for nearest and linear sampling over several opacity values.
#[test]
fn bitmap_mixed_axis_opacity_matches_independent_reference() {
    let (tw, th, sw, sh) = (12usize, 12usize, 4usize, 3usize);
    let source: Vec<[u8; 4]> = (0..sw * sh).map(|i| {
        let v = (17 + i * 23) as u8;
        [v, v ^ 0x5a, v.rotate_left(3), 255]
    }).collect();
    let source_hex = pixels_hex(&source);
    let world = [1.0f32, 0.25, -0.125, 1.0, 1.0, 1.0];
    let dst = [2.0f32, 2.0, 8.0, 8.0];
    let src = [0.0f32, 0.0, 4.0, 3.0];
    for opacity in [0.25f32, 0.5, 0.75] {
        for (linear, mode) in [(false, "nearest"), (true, "linear")] {
            let out = run(&format!(
                "d2target {tw} {th}\nd2aa aliased\nd2xform {} {} {} {} {} {}\nd2clear 0 0 0 0\nd2bmp 0 {sw} {sh} {source_hex}\nd2drawbmp 0 {} {} {} {} {opacity} {mode} {} {} {} {}\nd2read\n",
                world[0], world[1], world[2], world[3], world[4], world[5],
                dst[0], dst[1], dst[2], dst[3], src[0], src[1], src[2], src[3]
            ));
            let rows: Vec<&str> = out.iter().filter(|line| line.len() == tw * 8 && line.chars().all(|c| c.is_ascii_hexdigit())).map(String::as_str).collect();
            assert_eq!(rows.len(), th);
            let mut checked = 0usize;
            for y in 0..th {
                for x in 0..tw {
                    // Only pixels comfortably inside the transformed rectangle are sampling
                    // oracle inputs here; edge rasterization is proved separately.
                    let cx = x as f32 + 0.5;
                    let cy = y as f32 + 0.5;
                    let det = world[0] * world[3] - world[1] * world[2];
                    let (px, py) = (cx - world[4], cy - world[5]);
                    let ux = (world[3] * px - world[2] * py) / det;
                    let uy = (-world[1] * px + world[0] * py) / det;
                    if ux > dst[0] + 0.35 && ux < dst[2] - 0.35 && uy > dst[1] + 0.35 && uy < dst[3] - 0.35 {
                        let want = bitmap_opacity_reference_sample(&source, sw, sh, world, dst, src, linear, opacity, x, y);
                        let gothex = &rows[y][x * 8..x * 8 + 8];
                        let wanthex: String = want.iter().map(|b| format!("{b:02x}")).collect();
                        assert_eq!(gothex, wanthex, "opacity {opacity} {mode} pixel {x},{y}");
                        checked += 1;
                    }
                }
            }
            assert!(checked >= 8, "opacity {opacity} {mode} checked {checked}");
        }
    }
}

/// The first fault is sticky and suppresses later ordinary drawing until flush. A fill attempted
/// in the faulted state leaves the previously cleared pixels byte-for-byte unchanged.
#[test]
fn first_fault_is_sticky_and_suppresses_drawing_until_flush() {
    let out = run(concat!(
        "d2target 2 2
d2clear 9 8 7 255
",
        "d2aa per
d2tags 5 6
d2fillmesh 1 2 3 4 0 0 2 0 0 2
",
        "d2fill 0 0 2 2 200 100 50 255
d2read
",
        "d2flush
d2fill 0 0 2 2 200 100 50 255
d2read
"
    ));
    let rows: Vec<&str> = out.iter().filter(|line| line.len() == 16 && line.chars().all(|c| c.is_ascii_hexdigit())).map(String::as_str).collect();
    assert_eq!(rows[0..2], ["070809ff070809ff", "070809ff070809ff"], "faulted fill changed pixels: {out:?}");
    assert_eq!(rows[2..4], ["3264c8ff3264c8ff", "3264c8ff3264c8ff"], "post-flush fill did not draw: {out:?}");
    assert!(out.iter().any(|line| line == "end 88990001"), "{out:?}");
}


// Independent rational oracle for the small single-contour sweep property
// below. The common power of two is removed before any arithmetic. In this
// domain |coordinate| <=64, |direction| <=128, and every intersection
// denominator is <2^16. No fixed-width geometric arithmetic can overflow.
type SweepQ = [i128; 3];
type SweepExact = [kikizake::model::wide::W; 3];

#[derive(Clone, Copy)]
struct SweepLine {
    s: (i128, i128),
    e: (i128, i128),
    forward: bool,
}

#[derive(Clone, Copy, Debug)]
struct SweepBoundary {
    exact: [SweepExact; 2],
    points: [(f64, f64); 2],
    left: bool,
}

struct SweepReference {
    shift: u32,
    anchors: std::collections::HashMap<SweepExact, std::collections::HashSet<[u64; 2]>>,
    boundary: std::collections::HashMap<[SweepExact; 2], i32>,
}

fn sweep_bits(p: (f64, f64)) -> [u64; 2] {
    [p.0.to_bits(), p.1.to_bits()]
}

fn sweep_reference(wind: bool, pts: &[(i128, i128)]) -> SweepReference {
    use kikizake::model::wide::W;
    use std::collections::{HashMap, HashSet};
    let shift = pts.iter().flat_map(|p| [p.0, p.1]).filter(|x| *x != 0).map(i128::trailing_zeros).min().unwrap_or(0);
    let mut pts: Vec<_> = pts.iter().map(|p| (p.0 >> shift, p.1 >> shift)).collect();
    pts.dedup();
    while pts.len() > 1 && pts.first() == pts.last() { pts.pop(); }
    let mut anchors: HashMap<SweepExact, HashSet<[u64; 2]>> = HashMap::new();
    let mut boundary = HashMap::new();
    if pts.len() < 2 { return SweepReference { shift, anchors, boundary }; }
    let lines: Vec<_> = (0..pts.len()).map(|i| {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let forward = (a.1, a.0) > (b.1, b.0);
        let (s, e) = if forward { (a, b) } else { (b, a) };
        SweepLine { s, e, forward }
    }).collect();
    let integer = |p: (i128, i128)| [p.0, p.1, 1];
    let exact = |p: SweepQ| p.map(W::from);
    let delta = |l: SweepLine| (l.e.0 - l.s.0, l.e.1 - l.s.1);
    let cross = |a: (i128, i128), b: (i128, i128)| a.0 * b.1 - a.1 * b.0;
    let gcd = |mut a: i128, mut b: i128| {
        (a, b) = (a.abs(), b.abs());
        while b != 0 { (a, b) = (b, a % b); }
        a
    };
    let fractions = |x: i128, y: i128, d: i128| {
        let g = gcd(gcd(x, y), d);
        [x/g, y/g, d/g]
    };
    let mut cuts: Vec<_> = lines.iter().map(|l| vec![integer(l.s), integer(l.e)]).collect();
    for &p in &pts {
        anchors.entry(exact(integer(p))).or_default().insert(sweep_bits((p.0 as f64, p.1 as f64)));
    }
    let within = |p: (i128, i128), l: SweepLine| {
        (l.s.0.min(l.e.0)..=l.s.0.max(l.e.0)).contains(&p.0)
            && (l.s.1.min(l.e.1)..=l.s.1.max(l.e.1)).contains(&p.1)
    };
    for i in 0..lines.len() {
        for j in i+1..lines.len() {
            let (a, b) = (lines[i], lines[j]);
            let (r, s) = (delta(a), delta(b));
            let w = (b.s.0 - a.s.0, b.s.1 - a.s.1);
            let den = cross(r, s);
            if den == 0 {
                if cross(w, r) == 0 {
                    for p in [b.s, b.e] { if within(p, a) { cuts[i].push(integer(p)); } }
                    for p in [a.s, a.e] { if within(p, b) { cuts[j].push(integer(p)); } }
                }
                continue;
            }
            let (tn, un, den) = if den < 0 { (-cross(w,s), -cross(w,r), -den) }
                else { (cross(w,s), cross(w,r), den) };
            if !(0..=den).contains(&tn) || !(0..=den).contains(&un) { continue; }
            let point = fractions(a.s.0*den+r.0*tn, a.s.1*den+r.1*tn, den);
            cuts[i].push(point);
            cuts[j].push(point);
            // The original integer determinants are exact binary64 here.
            // Independently evaluate both legitimate original endpoint
            // interpolations via their exact rational parameters.
            let at = |l: SweepLine, n: i128| {
                let t = n as f64 / den as f64;
                let (dx, dy) = delta(l);
                (dx as f64 * t + l.s.0 as f64, dy as f64 * t + l.s.1 as f64)
            };
            let values = anchors.entry(exact(point)).or_default();
            values.insert(sweep_bits(at(a, tn)));
            values.insert(sweep_bits(at(b, un)));
            if point[2] == 1 {
                values.insert(sweep_bits((point[0] as f64, point[1] as f64)));
            }
        }
    }
    // Independent geometric boundary classification by winding at two
    // rational points infinitesimally to either side of each unique split
    // edge, not the scanner's active-chain classification. Midpoint d<2^33,
    // so a nonzero line determinant is >=2^-33; the perturbation's
    // determinant is <=2*128^2/2^50 = 2^-35, too small to cross another
    // line. Exact integer crossing comparisons stay below i128 range.
    let fill = |w: i32| if wind { w != 0 } else { w % 2 != 0 };
    let filled_at = |x: i128, y: i128, d: i128| {
        let mut winding = 0;
        for l in &lines {
            let (a, b) = if l.forward { (l.s,l.e) } else { (l.e,l.s) };
            let (ay, by) = (a.1*d, b.1*d);
            let det = (b.0-a.0)*(y-ay) - (b.1-a.1)*(x-a.0*d);
            if ay <= y && y < by && det > 0 { winding += 1; }
            if by <= y && y < ay && det < 0 { winding -= 1; }
        }
        fill(winding)
    };
    let mut seen = HashSet::new();
    for (l, points) in pairs::zip_eq(lines.iter(), cuts.iter_mut()) {
        points.sort_by(|a,b| (b[1]*a[2]).cmp(&(a[1]*b[2])).then_with(|| (b[0]*a[2]).cmp(&(a[0]*b[2]))));
        points.dedup();
        for &[a,b] in points.array_windows::<2>() {
            let key = [exact(a),exact(b)];
            if !seen.insert(key) { continue; }
            let (x,y,d) = (a[0]*b[2]+b[0]*a[2], a[1]*b[2]+b[1]*a[2], 2*a[2]*b[2]);
            let (dx,dy) = delta(*l);
            const E: i128 = 1 << 50;
            let (left,right) = (filled_at(x*E-dy*d, y*E+dx*d, d*E), filled_at(x*E+dy*d, y*E-dx*d, d*E));
            if left != right { boundary.insert(key, if left { 1 } else { -1 }); }
        }
    }
    SweepReference { shift, anchors, boundary }
}

fn observed_sweep(wind: bool, pts: &[(i128, i128)]) -> (model::Res<kikizake::model::d2dtess::Scan>, Vec<SweepBoundary>) {
    let mut edges = Vec::new();
    let result = kikizake::model::d2dtess::scan_observing_boundary(wind, &[pts.to_vec()], |exact, points, left| {
        edges.push(SweepBoundary { exact, points, left });
    });
    (result, edges)
}

fn check_sweep_reference(scan: &kikizake::model::d2dtess::Scan, edges: &[SweepBoundary], reference: &SweepReference) -> proptest::test_runner::TestCaseResult {
    let mut boundary = std::collections::HashMap::new();
    let mut acc = 0f64;
    for edge in edges {
        for (exact, rounded) in pairs::zip_eq(edge.exact.iter(), edge.points.iter()) {
            prop_assert!(reference.anchors.get(exact).is_some_and(|values| values.contains(&sweep_bits(*rounded))),
                "non-intersection anchor {exact:?} {rounded:?}");
        }
        let [a,b] = edge.points;
        let c = a.0*b.1 - b.0*a.1;
        if edge.left { acc += c; } else { acc -= c; }
        *boundary.entry(edge.exact).or_insert(0) += if edge.left {1} else {-1};
    }
    // Opposite coincident edges, if both retained by the scanner, cancel
    // exactly; compare the net signed rational boundary to the oracle.
    boundary.retain(|_, v| *v != 0);
    prop_assert_eq!(&boundary, &reference.boundary);
    let f = 2f64.powi(reference.shift as i32);
    prop_assert_eq!((acc*f*f).to_bits(), scan.acc.to_bits(), "ordered CArea accumulation");
    Ok(())
}

#[test]
fn sweep_reference_classifies_simple_and_coincident_boundaries() {
    use kikizake::model::wide::W;
    let square = [(0,0),(2,0),(2,2),(0,2)];
    let q = |x: i128,y: i128| [W::from(x),W::from(y),W::ONE];
    let expected: std::collections::HashMap<_,_> = [
        ([q(1,1),q(0,1)],1), ([q(1,1),q(1,0)],-1),
        ([q(1,0),q(0,0)],-1), ([q(0,1),q(0,0)],1),
    ].into_iter().collect();
    assert_eq!(sweep_reference(true,&square).boundary, expected);
    assert_eq!(sweep_reference(false,&square).boundary, expected);
    let twice: Vec<_> = square.into_iter().chain(square).collect();
    assert_eq!(sweep_reference(true,&twice).boundary, expected);
    assert!(sweep_reference(false,&twice).boundary.is_empty());
    for wind in [false,true] {
        assert!(sweep_reference(wind,&[(0,0),(2,0),(0,0)]).boundary.is_empty());
        let crossed = sweep_reference(wind,&[(0,0),(4,4),(0,4),(4,0)]);
        assert_eq!(crossed.boundary.len(),6);
        let q = [W::ONE,W::ONE,W::from(2i128)];
        assert!(crossed.anchors.get(&q).is_some_and(|values| values.len() == 1 && values.contains(&sweep_bits((0.5,0.5)))));
    }
}

#[test]
fn sweep_absolute_row_anchor_changes_the_binary64_sum() {
    use kikizake::model::wide::W;
    // Line 2 and line 0 cross at (539,1403)/151. A previous cut with
    // the other edge from line 2's peak ends at y=10. The absolute
    // row gap is 107/151 when unscaled and 214/151 after doubling.
    // The measured one-row rule selects the left span at scale 1,
    // the right span at scales 2 and 4, even though the exact edge
    // is unchanged. This includes the observed 1-ULP regression;
    // the translated variant is an independently derived fixture.
    let base = [(-51i128,-33i128),(29,29),(23,-49),(-14,62),(30,10)];
    for (tx,ty,x_bits,y_bits,acc_bits) in [
        (0i128,0i128,[0x400c8e691cd239a8u64,0x400c8e691cd239a0,0x400c8e691cd239a0],0x402295312a6254c4u64,
           [0x40ad2e7dbe7f20aeu64,0x40cd2e7dbe7f20af,0x40ed2e7dbe7f20af]),
        (-3,-2,[0x3fe239a47348e6a0,0x3fe239a47348e680,0x3fe239a47348e680],0x401d2a6254c4a988,
           [0x40ad2e7dbe7f20ae,0x40cd2e7dbe7f20b0,0x40ed2e7dbe7f20b0]),
    ] {
        let point = [W::from(539+151*tx),W::from(1403+151*ty),W::from(151i128)];
        let gap = (10+ty)*151-(1403+151*ty);
        assert_eq!(gap,107);
        for ((k,x),acc) in pairs::zip_eq(pairs::zip_eq([0u32,1,2],x_bits),acc_bits) {
            assert_eq!((gap << k) < 151,k == 0);
            let pts: Vec<_> = base.iter().map(|&(x,y)| ((x+tx)<<k,(y+ty)<<k)).collect();
            let (scan,edges) = observed_sweep(true,&pts);
            let scan = scan.unwrap();
            let plain = kikizake::model::d2dtess::scan(true, std::slice::from_ref(&pts)).unwrap();
            assert_eq!(plain.acc.to_bits(), acc);
            check_sweep_reference(&scan,&edges,&sweep_reference(true,&pts)).unwrap();
            let selected: Vec<_> = edges.iter().flat_map(|e| pairs::zip_eq(e.exact,e.points))
                .filter_map(|(q,p)| (q == point).then_some(sweep_bits(p))).collect();
            assert_eq!(selected,[[x,y_bits];2], "anchor at factor 2^{k}, translation {tx},{ty}");
            assert_eq!(scan.acc.to_bits(),acc, "CArea at factor 2^{k}, translation {tx},{ty}");
        }
    }
}

/// Deterministic exhaustive form of the power-of-two workspace law: for simple, concave,
/// self-crossing and multi-figure inputs, multiplying every scanner input point by 2^k
/// multiplies the filled-boundary cross sum by 4^k and every output triangle coordinate by 2^k,
/// exactly, in both fill modes and through shifts past the nominal 31-bit workspace.
#[test]
fn sweep_power_of_two_scaling_is_exact_on_deterministic_figures() {
    use kikizake::model::d2dtess::scan;
    let figures: Vec<Vec<Vec<(i128, i128)>>> = vec![
        vec![vec![(0, 0), (5, 1), (2, 7)]],
        vec![vec![(0, 0), (6, 0), (6, 4), (3, 2), (0, 4)]],
        vec![vec![(0, 0), (6, 0), (0, 5), (6, 5)]],
        vec![vec![(0, 0), (4, 0), (0, 4)], vec![(6, 1), (9, 2), (7, 6)]],
    ];
    for figs in &figures {
        for wind in [false, true] {
            let base = scan(wind, figs).unwrap();
            for k in [0u32, 1, 2, 7, 20, 39] {
                let big: Vec<Vec<(i128, i128)>> = figs.iter().map(|f| f.iter().map(|p| (p.0 << k, p.1 << k)).collect()).collect();
                let got = scan(wind, &big).unwrap();
                assert_eq!(got.acc, base.acc * 4f64.powi(k as i32), "acc {figs:?} wind {wind} k {k}");
                let scale = 2f64.powi(k as i32);
                assert_eq!(got.tris.len(), base.tris.len(), "len {figs:?} wind {wind} k {k}");
                for (gt, bt) in pairs::zip_eq(got.tris.iter(), &base.tris) {
                    for (gp, bp) in pairs::zip_eq(gt.iter(), bt) {
                        assert_eq!(*gp, (bp.0 * scale, bp.1 * scale), "tri {figs:?} wind {wind} k {k}");
                    }
                }
            }
        }
    }
}

/// The stroke-tile dispatch is exact: DrawRectangle without a style and a rectangle stroked
/// with a miter join whose limit reaches sqrt(2) both use the rectangle tiles, while a limit
/// below it widens. Wide strokes decide: the tiles fill the grown rectangle solidly, the
/// widened ring does not, so the outputs differ. The f32 neighbors of sqrt(2) straddle the
/// boundary bit-for-bit, and non-finite widths, rectangle coordinates, or transforms draw
/// nothing at all.
#[test]
fn rectangle_stroke_dispatch_is_exact() {
    let base = "d2target 16 12
d2aa aliased
";
    let draw = |extra: &str| run(&format!("{base}d2drawrect 4 3 8 6 5 255 255 255 255{extra}
d2read
"));
    let tiles = draw("");
    let widened = draw(" style 0 0 0 0 1 0 0");
    assert_ne!(tiles, widened, "wide stroke: tiles and widened ring must differ");
    // join 0 (miter) and join 3 (miter-or-bevel): at and above the f32 neighbor of sqrt(2)
    // the tiles, below the widened ring. 0x3fb504f3 is the greatest f32 below sqrt(2),
    // 0x3fb504f4 the least one at or above it.
    for join in [0, 3] {
        for (limit, expect_tiles) in [("0x3fb504f3", false), ("0x3fb504f4", true), ("1", false), ("1.41", false), ("2", true), ("0x7f800000", true)] {
            let got = draw(&format!(" style 0 0 0 {join} {limit} 0 0"));
            if expect_tiles {
                assert_eq!(&got, &tiles, "join {join} limit {limit} routes to the tiles");
            } else {
                assert_ne!(&got, &tiles, "join {join} limit {limit} widens instead");
            }
        }
    }
    // a mitered ring and a bevel-clipped one differ, so the widening really depends on the limit
    assert_ne!(widened, draw(" style 0 0 0 0 1.41 0 0"), "miter clipping changes the widened ring");
    // bevel and round joins never take the tiles, however high the miter limit
    for join in [1, 2] {
        assert_ne!(draw(&format!(" style 0 0 0 {join} 10 0 0")), tiles, "join {join} never tiles");
    }
    // a rectangle geometry drawn plain or with a high miter takes the tiles as well
    let via_geom = |cmd: &str| {
        let out = run(&format!("d2rect 0 4 3 8 6
{base}{cmd}
d2read
"));
        out[1..].to_vec()
    };
    assert_eq!(via_geom("d2drawg 0 5 255 255 255 255"), tiles, "plain d2drawg of a rectangle tiles");
    assert_eq!(via_geom("d2drawgstyle 0 5 255 255 255 255 0 0 0 0 2 0 0"), tiles, "styled high miter d2drawg tiles");
    assert_ne!(via_geom("d2drawgstyle 0 5 255 255 255 255 0 0 0 1 10 0 0"), tiles, "bevel d2drawg widens");
    // non-finite width, rectangle coordinate, or transform: nothing drawn
    let blank = run(&format!("{base}d2read
"));
    for bad in ["0x7fc00000", "0x7f800000", "0xff800000"] {
        assert_eq!(run(&format!("{base}d2drawrect 4 3 8 6 {bad} 255 255 255 255
d2read
")), blank, "width {bad}");
    }
    for (at, bad) in [(1, "0x7fc00000"), (2, "0x7f800000"), (3, "0x7fc00000"), (4, "0xff800000")] {
        let mut v = ["4", "3", "8", "6"];
        v[at - 1] = bad;
        assert_eq!(run(&format!("{base}d2drawrect {} {} {} {} 5 255 255 255 255
d2read
", v[0], v[1], v[2], v[3])), blank, "rect coord {at}");
    }
    for badxform in ["d2xform 0x7fc00000 0 0 1 0 0
", "d2xform 1 0 0 0x7f800000 0 0
"] {
        assert_eq!(run(&format!("d2target 16 12
d2aa aliased
{badxform}d2drawrect 4 3 8 6 5 255 255 255 255
d2read
")), blank, "xform {badxform}");
    }
    // sanity: the finite control does draw
    assert_ne!(tiles, blank, "the control draws");
}

/// A rectangle's stroke decomposition is exact: the rectangle put in order, aw = |w| and
/// hw = aw/2 in f32; when aw exceeds the width or the height the single rectangle grown by hw,
/// else the eight corner and side tiles between the grown and the shrunk rectangle, each tile
/// clamped at least empty. The oracle reconstructs the tiles independently from the clause text
/// and compares every vertex bit-for-bit over a lattice crossing every branch: ordered and
/// unordered rectangles, degenerate dimensions, negative widths, zero widths, and widths in a
/// strict lattice around both dimension boundaries (below / equal / above).
#[test]
fn rectangle_stroke_decomposition_is_exact() {
    let reference = |rect: [f32; 4], w: f32| -> Vec<[(f32, f32); 4]> {
        let [l, t, r, b] = rect;
        let (l, r) = (if r < l { r } else { l }, if l > r { l } else { r });
        let (t, b) = (if b < t { b } else { t }, if t > b { t } else { b });
        let aw = w.abs();
        let hw = aw * 0.5;
        let tile = |tl: f32, tt: f32, tr: f32, tb: f32| {
            let tr = if tr > tl { tr } else { tl };
            let tb = if tb > tt { tb } else { tt };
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
    };
    // the lattice: rectangles of varied sizes and orderings, widths straddling both dimensions
    let coords = [-4.0f32, -0.5, 0.0, 0.25, 1.5, 3.0, 7.25, 12.0];
    let mut rects = Vec::new();
    for &l in &coords[..5] {
        for &r in &coords[3..] {
            if r >= l {
                for &t in &[-2.0f32, 0.5, 5.0] {
                    for &b in &[1.0f32, 6.5, 9.0] {
                        if b >= t {
                            rects.push([l, t, r, b]);
                            rects.push([r, b, l, t]);
                            rects.push([l, t, l, b]);
                            rects.push([l, t, r, t]);
                        }
                    }
                }
            }
        }
    }
    let mut counted = [0usize; 2];
    for rect in &rects {
        let [l, t, r, b] = rect;
        let (rw, rh) = ((r - l).abs(), (b - t).abs());
        let mut widths = vec![-3.0f32, -0.5, 0.0, 0.5, 1.0, 2.5, 20.0];
        for dim in [rw, rh] {
            for k in -3i32..=3 {
                widths.push(dim + k as f32 * 0.25);
                widths.push(dim * 0.5 + k as f32 * 0.25);
            }
            widths.push(dim);
            widths.push(-dim);
        }
        for &w in &widths {
            let got = rect_stroke(*rect, w);
            let want = reference(*rect, w);
            let single = w.abs() > rw || w.abs() > rh;
            counted[usize::from(!single)] += 1;
            assert_eq!(got.len(), want.len(), "rect {rect:?} w {w} tile count");
            for (g, wt) in pairs::zip_eq(got.iter(), want.iter()) {
                assert!(g.closed && !g.hollow, "rect {rect:?} w {w} figure flags");
                let gp: Vec<(f32, f32)> = g.pts.iter().map(|&(x, y)| (f32::from_bits(x.to_bits()), f32::from_bits(y.to_bits()))).collect();
                let wp: Vec<(f32, f32)> = wt.iter().map(|&(x, y)| (x, y)).collect();
                assert_eq!(gp.len(), 4, "rect {rect:?} w {w} vertex count");
                for (gv, wv) in pairs::zip_eq(gp.iter(), wp.iter()) {
                    assert_eq!(gv.0.to_bits(), wv.0.to_bits(), "rect {rect:?} w {w} vertex x {gv:?} vs {wv:?}");
                    assert_eq!(gv.1.to_bits(), wv.1.to_bits(), "rect {rect:?} w {w} vertex y {gv:?} vs {wv:?}");
                }
            }
        }
    }
    assert!(counted[0] > 100 && counted[1] > 100, "branch coverage {counted:?}");
    // a pinpoint case where f32 rounding inverts a side tile without the clamp: with the width
    // exactly the rectangle's width, l + w/2 and r - w/2 round to different neighbors of the
    // mathematical midpoint, so the unclamped tile would be inside out by one ulp
    let rect = [0.2506004f32, 0.0, 2.7938383, 10.0];
    let w = rect[2] - rect[0];
    let got = rect_stroke(rect, w);
    let want = reference(rect, w);
    assert_eq!(got.len(), 8, "pinpoint tile count");
    for (g, wt) in pairs::zip_eq(got.iter(), want.iter()) {
        for (gv, wv) in pairs::zip_eq(g.pts.iter(), wt.iter()) {
            assert_eq!(gv.0.to_bits(), wv.0.to_bits(), "pinpoint vertex x {gv:?} vs {wv:?}");
            assert_eq!(gv.1.to_bits(), wv.1.to_bits(), "pinpoint vertex y {gv:?} vs {wv:?}");
        }
    }
    // the case genuinely inverts without the clamp: the midpoint limbs round apart
    let hw = w * 0.5;
    assert!(rect[0] + hw > rect[2] - hw, "pinpoint inversion premise");
}

/// Huge-area bounds select the centered 2^48 workspace exactly. The nearest f32 values on both
/// sides of each fixed-workspace inequality are checked; centered axes independently use
/// center = 0.5 hi + 0.5 lo, scale = 2^48 / ((hi - lo) * 1.5 + 2), a grid origin of
/// floor(scale center + 0.5), and half-away-from-zero point rounding. The scanner sweep itself is
/// the factored D2D.AREA.SHIFT dependency: this oracle independently reconstructs the workspace
/// and snapped integer input, then checks the final acc/2 inverse-scale product bit-for-bit over
/// boundary rectangles and a deterministic lattice of asymmetric triangles, rectangles, and
/// trapezoids in both fill modes and orientations.
#[test]
fn huge_area_workspace_scaling_is_exact() {
    use kikizake::model::d2dtess::{scan, snap_workspace, Workspace};
    const LIMIT: f64 = 281474976710656.0;
    const AREA_SCALE: f64 = 1048576.0;

    // Half-away-from-zero rounding, including exact positive and negative ties and large
    // workspace coordinates whose fractional halves are still exactly representable.
    for base in [0.0, 1048576.0, 1099511627776.0] {
        for n in 0..32 {
            let n = base + f64::from(n);
            assert_eq!(snap_workspace(n + 0.5), n + 1.0);
            assert_eq!(snap_workspace(-(n + 0.5)), -(n + 1.0));
            assert_eq!(snap_workspace(n + 0.25), n);
            assert_eq!(snap_workspace(-(n + 0.25)), -n);
            assert_eq!(snap_workspace(n + 0.75), n + 1.0);
            assert_eq!(snap_workspace(-(n + 0.75)), -(n + 1.0));
        }
    }

    let pts_bounds = |pts: &[(f32, f32)]| {
        let mut b = [f32::MAX, f32::MAX, -f32::MAX, -f32::MAX];
        for &(x, y) in pts {
            if x < b[0] { b[0] = x; }
            if y < b[1] { b[1] = y; }
            if x > b[2] { b[2] = x; }
            if y > b[3] { b[3] = y; }
        }
        b
    };
    let centered_axis = |lo: f64, hi: f64| {
        let center = 0.5 * hi + 0.5 * lo;
        let scale = LIMIT / ((hi - lo) * 1.5 + 2.0);
        let inverse = 1.0 / scale;
        let grid_origin = (scale * center + 0.5).floor();
        [grid_origin * inverse, scale, inverse]
    };
    let half_away = |v: f64| (if v >= 0.0 { v + 0.5 } else { v - 0.5 }).trunc();
    let reference = |pts: &[(f32, f32)], wind: bool| {
        let bounds = pts_bounds(pts);
        let bb = bounds.map(f64::from);
        let lower = |v: f64| (v - 1.0) * AREA_SCALE * 1.5 > -LIMIT;
        let upper = |v: f64| (v + 1.0) * AREA_SCALE * 1.5 < LIMIT;
        let centered = !(lower(bb[0]) && lower(bb[1]) && upper(bb[2]) && upper(bb[3]));
        let ws = Workspace::new(bounds, AREA_SCALE);
        assert_eq!(ws.centered, centered, "workspace mode {bounds:?}");
        let axes = if centered {
            [centered_axis(bb[0], bb[2]), centered_axis(bb[1], bb[3])]
        } else {
            [[0.0, AREA_SCALE, 1.0 / AREA_SCALE], [0.0, AREA_SCALE, 1.0 / AREA_SCALE]]
        };
        assert_eq!(ws.axes(), axes, "workspace axes {bounds:?}");

        let snapped: Vec<(f64, f64)> = pts.iter().map(|&(x, y)| {
            let want = (
                half_away((f64::from(x) - axes[0][0]) * axes[0][1]),
                half_away((f64::from(y) - axes[1][0]) * axes[1][1]),
            );
            assert_eq!(ws.snap((x, y)), want, "snap {x}/{y} bounds {bounds:?}");
            want
        }).collect();
        let a = if centered {
            let pts: Vec<(i128, i128)> = snapped.iter().map(|&(x, y)| (x as i128, y as i128)).collect();
            let scanned = scan(wind, &[pts]).unwrap();
            if scanned.acc < 0.0 { 0.0 } else { scanned.acc * 0.5 }
        } else {
            (0..snapped.len()).map(|i| {
                let a = snapped[i];
                let b = snapped[(i + 1) % snapped.len()];
                a.0 * b.1 - b.0 * a.1
            }).sum::<f64>().abs() * 0.5
        };
        (((axes[0][2] * axes[1][2]) * a) as f32, centered)
    };
    let check = |pts: &[(f32, f32)], wind: bool| {
        let g = Geom::Path { wind, figs: vec![Figure { pts: pts.to_vec(), closed: true, hollow: false }] };
        let got = match area(&g, 0.25).unwrap() { Measure::Value(v) => v, m => panic!("{m:?}") };
        let (want, centered) = reference(pts, wind);
        assert_eq!(got.to_bits(), want.to_bits(), "pts {pts:?} wind {wind}");
        centered
    };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let shaped = |x0: f32, y0: f32, x1: f32, y1: f32, kind: usize| match kind {
        0 => rect(x0, y0, x1, y1),
        1 => vec![(x0, y0), (x1, y0), (x0, y1)],
        _ => {
            let inset = (x1 - x0) / 64.0;
            vec![(x0, y0), (x1, y0), (x1 - inset, y1), (x0, y1)]
        }
    };

    let mut checked = 0;
    let mut centered_count = 0;
    // 178956960 is the greatest f32 below the fixed upper/lower limit and 178956976 the
    // least one above it; the limit itself falls between two representable values.
    for &(limit, expect_centered) in &[(178956960.0f32, false), (178956976.0, true)] {
        for axis in 0..2 {
            for side in 0..2 {
                let (x0, x1, y0, y1) = match (axis, side) {
                    (0, 0) => (0.0, limit, -8.0, 8.0),
                    (0, _) => (-limit, 0.0, -8.0, 8.0),
                    (1, 0) => (-8.0, 8.0, 0.0, limit),
                    (_, _) => (-8.0, 8.0, -limit, 0.0),
                };
                let centered = check(&rect(x0, y0, x1, y1), false);
                assert_eq!(centered, expect_centered, "limit {limit} axis {axis} side {side}");
                checked += 1;
            }
        }
    }

    for &m in &[200000000.0f32, 1.0e9, 1.0e12] {
        let xpairs = [
            (-m, m),
            (-m, m * 0.5),
            (-m * 0.5, m),
            (m * 0.25, m),
            (-m, -m * 0.25),
        ];
        let ypairs = [
            (-10.0, 10.0),
            (-3.0, 17.0),
            (-m, m),
            (-m * 0.5, m),
            (m * 0.125, m * 0.75),
        ];
        for &(x0, x1) in &xpairs {
            for &(y0, y1) in &ypairs {
                for kind in 0..3 {
                    let base = shaped(x0, y0, x1, y1, kind);
                    for reverse in [false, true] {
                        let mut pts = base.clone();
                        if reverse { pts.reverse(); }
                        for wind in [false, true] {
                            assert!(check(&pts, wind), "not centered m {m} x {x0}/{x1} y {y0}/{y1}");
                            centered_count += 1;
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 908);
    assert_eq!(centered_count, 900);
}

proptest! {
    #[test]
    fn hollow_figures_preserve_filled_queries(
        points in prop::collection::vec((-24i32..24, -24i32..24), 1..8),
        query in (-12i32..12, -12i32..12),
        wind in any::<bool>(),
        closed in any::<bool>(),
        transform in any::<bool>(),
    ) {
        fitted();
        use kikizake::model::d2dtess::tessellate;
        let filled = Figure { pts: vec![(1.0, 1.0), (7.0, 1.0), (7.0, 7.0), (1.0, 7.0)], closed: true, hollow: false };
        let hollow = Figure { pts: points.into_iter().map(|(x, y)| (x as f32, y as f32)).collect(), closed, hollow: true };
        let geom = |figs| {
            let g = Geom::Path { wind, figs };
            if transform { Geom::Xf(Box::new(g), [1.0, 0.5, -0.25, 1.0, 1.0, -1.0]) } else { g }
        };
        let reference = geom(vec![filled.clone()]);
        let mixed = geom(vec![hollow, filled]);
        prop_assert_eq!(bounds(&mixed, None).unwrap(), bounds(&reference, None).unwrap());
        prop_assert_eq!(tessellate(&mixed, 0.25).unwrap(), tessellate(&reference, 0.25).unwrap());
        let (x, y) = (query.0 as f32 / 2.0, query.1 as f32 / 2.0);
        prop_assert_eq!(contains(&mixed, x, y, 0.25).unwrap(), contains(&reference, x, y, 0.25).unwrap());
    }

    /// a rotation is a rotation: m11 = m22, m12 = -m21, and turning by a further 360 degrees (an
    /// exact f32 sum) changes nothing
    #[test]
    fn rotations_are_periodic(q in -4000i32..4000, cx in -16i32..16, cy in -16i32..16) {
        let a = q as f32 / 4.0;
        let m = rotate(a, cx as f32, cy as f32);
        prop_assert_eq!(m[0], m[3]);
        prop_assert_eq!(m[1], -m[2]);
        prop_assert_eq!(m, rotate(a + 360.0, cx as f32, cy as f32));
        prop_assert!((m[0] * m[0] + m[1] * m[1] - 1.0).abs() < 1e-6);
    }

    /// a skew keeps the diagonal and moves the center nowhere (up to rounding)
    #[test]
    fn skews_fix_the_center(ax in -80i32..80, ay in -80i32..80, cx in -8i32..8, cy in -8i32..8) {
        let m = skew(ax as f32, ay as f32, cx as f32, cy as f32);
        prop_assert_eq!((m[0], m[3]), (1.0, 1.0));
        let (x, y) = apply(&m, cx as f32, cy as f32);
        prop_assert!((x - cx as f32).abs() < 1e-4 && (y - cy as f32).abs() < 1e-4);
        prop_assert_eq!(m[1] >= 0.0, ay >= 0);
    }

    /// a rectangle's area does not depend on how it is given: as a rectangle, as either winding
    /// of a path, under either fill mode, moved by whole units
    #[test]
    fn rectangle_areas_agree(l in -8i32..8, t in -8i32..8, w in 0i32..9, h in 0i32..9, dx in -5i32..5) {
        let (l, t, r, b) = (l as f32, t as f32, (l + w) as f32, (t + h) as f32);
        let want = (w * h) as f32;
        prop_assert_eq!(ar(&rect(l, t, r, b)), want);
        prop_assert_eq!(ar(&rect(r, b, l, t)), want);
        for wind in [false, true] {
            let cw: &[(f32, f32)] = &[(l, t), (r, t), (r, b), (l, b)];
            let ccw: &[(f32, f32)] = &[(l, t), (l, b), (r, b), (r, t)];
            prop_assert_eq!(ar(&path(wind, &[cw])), want);
            prop_assert_eq!(ar(&path(wind, &[ccw])), want);
            let d = dx as f32;
            let moved: Vec<(f32, f32)> = cw.iter().map(|p| (p.0 + d, p.1)).collect();
            prop_assert_eq!(ar(&path(wind, &[&moved])), want);
        }
    }

    /// the winding fill holds everything the alternate fill holds: its area is at least as
    /// large, and equal for one convex figure; the area is never more than the bounds'
    #[test]
    fn winding_fills_at_least_alternate(pts in proptest::collection::vec((0i32..10, 0i32..10), 3..7), pts2 in proptest::collection::vec((0i32..10, 0i32..10), 3..6)) {
        let p: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (x as f32, y as f32)).collect();
        let q: Vec<(f32, f32)> = pts2.iter().map(|&(x, y)| (x as f32, y as f32)).collect();
        let alt = ar(&path(false, &[&p, &q]));
        let wind = ar(&path(true, &[&p, &q]));
        prop_assert!(wind >= alt - 1e-4, "winding {} alternate {}", wind, alt);
        let b = bounds(&path(true, &[&p, &q]), None).unwrap();
        prop_assert!(wind <= (b[2] - b[0]) * (b[3] - b[1]) + 1e-4);
        // (a figure that goes back over its own edges has no area: the f64 sum of its
        // trapezoids may leave a rounding residue either side of 0)
        prop_assert!(alt >= -1e-4, "alternate {}", alt);
    }

    /// FillContainsPoint: the winding fill holds every point the alternate one does; a point
    /// far from a rectangle is in exactly when it is inside
    #[test]
    fn containment(pts in proptest::collection::vec((0i32..10, 0i32..10), 3..7), x in -8i32..88, y in -8i32..88) {
        let p: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (x as f32, y as f32)).collect();
        let (px, py) = (x as f32 / 8.0, y as f32 / 8.0);
        if let (Ok(a), Ok(w)) = (contains(&path(false, &[&p]), px, py, 0.25), contains(&path(true, &[&p]), px, py, 0.25)) {
            prop_assert!(!a || w);
        }
        let r = rect(2.0, 2.0, 8.0, 6.0);
        let d = (2.0 - px).max(px - 8.0).max(2.0 - py).max(py - 6.0);
        if d.abs() > 0.3 {
            prop_assert_eq!(contains(&r, px, py, 0.25).unwrap(), d < 0.0);
        }
    }

    /// CompareWithGeometry both ways: disjoint and overlap are symmetric, contains is the other
    /// side of is contained, and a rectangle is contained in itself
    #[test]
    fn relations_are_converse(a in (0i32..8, 0i32..8, 1i32..8, 1i32..8), b in (0i32..8, 0i32..8, 1i32..8, 1i32..8)) {
        let g = |r: (i32, i32, i32, i32)| rect(r.0 as f32, r.1 as f32, (r.0 + r.2) as f32, (r.1 + r.3) as f32);
        let (ab, ba) = (relation(&g(a), &g(b)).unwrap(), relation(&g(b), &g(a)).unwrap());
        let conv = [0, 1, 3, 2, 4];
        if a == b {
            prop_assert_eq!((ab, ba), (2, 2));
        } else {
            prop_assert_eq!(ab, conv[ba as usize]);
        }
        prop_assert_eq!(relation(&g(a), &g(a)).unwrap(), 2);
    }

    /// aliased fills tile: two rectangles that share an edge cover each pixel once, as the one
    /// they make together (the top-left rule), whatever the quarter-pixel edges
    #[test]
    fn aliased_fills_tile(l in -8i32..72, m in -8i32..72, r in -8i32..72, t in -8i32..72, b in -8i32..72) {
        let e = |v: i32| format!("{}", v as f32 / 4.0);
        let base = "d2target 16 16\nd2aa aliased\nd2clear 0 0 0 0\n";
        let two = run(&format!("{base}d2fill {} {} {} {} 0 0 255 128\nd2fill {} {} {} {} 0 0 255 128\nd2read\n", e(l), e(t), e(m), e(b), e(m), e(t), e(r), e(b)));
        let one = run(&format!("{base}d2fill {} {} {} {} 0 0 255 128\nd2read\n", e(l), e(t), e(r), e(b)));
        if (l <= m) == (m <= r) {
            prop_assert_eq!(two, one);
        }
    }

    /// source over: an opaque source replaces, a transparent one leaves the target, and the
    /// result is a premultiplied color (no channel above its alpha)
    #[test]
    fn source_over(c in proptest::array::uniform4(0i64..256), d in proptest::array::uniform4(0i64..256)) {
        let (s, t) = (premultiply(c), premultiply(d));
        let o = over(s, t);
        prop_assert!(o[0] <= o[3] && o[1] <= o[3] && o[2] <= o[3], "{:?} over {:?} is {:?}", s, t, o);
        if c[3] == 255 {
            prop_assert_eq!(o, s);
        }
        if c[3] == 0 {
            prop_assert_eq!(o, t);
        }
    }

    /// any line of d2d ops and junk: the model answers or says why not, never panics
    #[test]
    fn never_panics(text in "(case [a-z]{1,3}\n|end\n|(d2rot|d2skew|d2inv|d2sincos|d2tan|d2vec3|d2cs|d2stroke|d2rect|d2ell|d2rrect|d2xf|d2path|d2sink|d2bounds|d2in|d2area|d2len|d2cmp|d2count|d2target|d2aa|d2xform|d2clear|d2fill|d2fillg|d2brush|d2read|d2info|d2dpi|d2tags|d2flush|d2state|d2clip|d2unclip|d2fillo)( (-?[0-9]{1,3}(\\.[0-9]{1,2})?|0x[0-9a-f]{1,8}|m|z|o|alt|wind|open|close|begin|line|end|count|fill|aliased|per|save|restore)){0,12}\n){0,30}") {
        let _ = model::run("p", &parse_cases(&text));
    }
}

/// premultiplying every (channel, alpha) pair: never past the alpha, exact at alpha 0 and 255,
/// and monotonic in both
#[test]
fn premultiply_exhaustive() {
    for a in 0..256i64 {
        let mut last = 0;
        for c in 0..256i64 {
            let p = premultiply([c, 0, 0, a]);
            assert_eq!(p[3] as i64, a);
            assert!(p[2] <= p[3], "{c} {a}");
            assert!(p[2] >= last);
            last = p[2];
            if a == 255 {
                assert_eq!(p[2] as i64, c);
            }
            if a == 0 {
                assert_eq!(p[2], 0);
            }
            if a > 0 {
                assert!(premultiply([c, 0, 0, a - 1])[2] <= p[2]);
            }
        }
    }
}

/// every valid stroke style is accepted and reads back; one past any enumeration is refused
#[test]
fn stroke_enums_exhaustive() {
    for start in 0..5 {
        for end in 0..5 {
            for dash in 0..5 {
                for join in 0..5 {
                    for style in 0..7 {
                        let dashes = if style == 5 { " 1 2" } else { "" };
                        let out = run(&format!("d2stroke {start} {end} {dash} {join} 10 {style} 0{dashes}\n"));
                        let ok = start < 4 && end < 4 && dash < 4 && join < 4 && style < 6;
                        assert_eq!(out[0].starts_with(&format!("stroke = {start} {end} {dash} {join} ")), ok, "{out:?}");
                        assert_eq!(out[0] == "stroke hr 80070057", !ok);
                    }
                }
            }
        }
    }
}

/// the sink: whatever the order of the calls, a geometry opens once, and counts are given
/// exactly when the sink closed without an error
#[test]
fn sink_states_exhaustive() {
    let steps = ["open", "close", "begin 0 0", "line 1 1", "end", "count"];
    let mut n = 0;
    for len in 1..=5u32 {
        for code in 0..6usize.pow(len) {
            let seq: Vec<&str> = (0..len).map(|i| steps[code / 6usize.pow(i) % 6]).collect();
            let out = run(&format!("d2sink {}\n", seq.join(" ")));
            let opens: Vec<&str> = out[0].match_indices(" open ").map(|(i, _)| &out[0][i + 6..i + 14]).collect();
            assert!(opens.iter().skip(1).all(|h| *h == "88990001") && opens.first().is_none_or(|h| *h == "00000000"), "{seq:?}: {}", out[0]);
            if !seq.contains(&"close") {
                assert!(!out[0].contains(" count 00000000"), "{seq:?}: {}", out[0]);
            }
            n += 1;
        }
    }
    assert!(n > 9000);
}

/// the generators write only lines the executor runs as written: the model answers no d2d case
/// with "bad line", and refuses lines the executor refuses
#[test]
fn no_bad_lines() {
    let out = model::run("d2d", &parse_cases(&kikizake::generators::suite("d2d").unwrap()));
    assert!(!out.contains("invalid case"), "{}", out.lines().collect::<Vec<_>>().windows(2).find(|l| l[1] == "invalid case").map_or("", |l| l[0]));
    let dashes = vec!["1"; 33].join(" ");
    for l in ["d2target 0 4", "d2target 4 65", "d2target 4 4 4", "d2target 4", "d2aa maybe", "d2aa per per", "d2xform 1 0 0 1 0", "d2bounds 0 1 0 0 1 0", "d2rect 8 0 0 1 1", "d2path 0 odd m 0 0 1 1 z", "d2path 0 alt m 0 0 1 1", "d2path 0 alt 1 1 z", &format!("d2stroke 0 0 0 0 10 5 0 {dashes}")] {
        let c = &parse_cases(&format!("case p\nd2target 2 2\n{l}\nend\n"))[0];
        assert_eq!(run_case(c), Err(model::Fail::Bad), "{l}");
    }
    let dashes = vec!["1"; 32].join(" ");
    assert!(run(&format!("d2stroke 0 0 0 0 10 5 0 {dashes}\n"))[0].starts_with("stroke = "));
    assert_eq!(run("d2target 64 1\nd2aa per\nd2aa aliased\nd2xform 1 0 0 1 0 0\n"), vec!["target 00000000"]);
}

proptest! {
    /// an ellipse's or rounded rectangle's area is worked out about its own center, rounding
    /// to nearest even: turning it half way round (every coordinate negated) does not change it;
    /// it lies between the inscribed rhombus and the ellipse, a rounded rectangle within its box
    #[test]
    fn curve_areas_mirror_and_bound(cx in -16i32..16, cy in -16i32..16, rx in 1i32..64, ry in 1i32..64, k in 0usize..3) {
        let (rx, ry) = (rx as f32 / 8.0, ry as f32 / 8.0);
        let tol = [0.25f32, 1.0, 0.05][k];
        let e = |x: i32, y: i32| Geom::Ell([x as f32, y as f32, rx, ry]);
        fitted();
        let a = |g: &Geom| match area(g, tol).unwrap() { Measure::Value(v) => v, Measure::BadNumber => f32::NAN };
        let here = a(&e(cx, cy));
        prop_assert_eq!(here, a(&e(-cx, -cy)));
        prop_assert!(here >= 2.0 * rx * ry * (1.0 - 1e-6) && here <= std::f32::consts::PI * rx * ry * (1.0 + 1e-6), "{} for {} x {}", here, rx, ry);
        let r = |x: f32, y: f32| Geom::RRect([x - rx, y - ry, x + rx, y + ry, rx / 2.0, ry / 2.0]);
        let ra = a(&r(cx as f32, cy as f32));
        prop_assert_eq!(ra, a(&r(-cx as f32, -cy as f32)));
        prop_assert!(ra <= 4.0 * rx * ry * (1.0 + 1e-6));
    }

    /// a geometry whose bounds are not finite has no area: D2DERR_BAD_NUMBER
    #[test]
    fn curve_area_of_nan_fails(k in 0usize..4) {
        let mut v = [0.0f32, 0.0, 2.0, 1.0];
        v[k] = f32::NAN;
        prop_assert_eq!(area(&Geom::Ell(v), 0.25).unwrap(), Measure::BadNumber);
    }
}

proptest! {
    /// a transformed rectangle's area is the rectangle's times |det|, and its length follows
    /// the sides (exact for these transforms)
    #[test]
    fn transformed_areas(l in -8i32..8, t in -8i32..8, w in 0i32..9, h in 0i32..9, k in 0usize..6) {
        let ms: [M; 6] = [[2.0, 0.0, 0.0, 2.0, 1.0, 1.0], [0.0, 1.0, -1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 1.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 1.0, 3.0, 0.0], [0.5, 0.0, 0.0, 4.0, 0.0, 0.0], [1.0, 1.0, -1.0, 1.0, 0.0, 0.0]];
        let m = ms[k];
        let r = rect(l as f32, t as f32, (l + w) as f32, (t + h) as f32);
        let x = Geom::Xf(Box::new(r.clone()), m);
        let det = (m[0] * m[3] - m[1] * m[2]).abs();
        prop_assert_eq!(ar(&x), (w * h) as f32 * det);
        if m[1] == 0.0 && m[2] == 0.0 {
            prop_assert_eq!(length(&x, 0.25).unwrap(), 2.0 * (w as f32 * m[0].abs() + h as f32 * m[3].abs()));
        }
        prop_assert_eq!(length(&r, 0.25).unwrap(), (2 * (w + h)) as f32);
    }
}

proptest! {
    /// DrawBitmap's source rectangle is put in order first: naming its sides the other way round
    /// draws the same; one with no width or height inside the bitmap draws nothing (a side past an edge is moved onto
    /// it, so one wholly past an edge is turned round and repeats the edge texels instead)
    #[test]
    fn bitmap_sources_are_ordered(l in -12i32..20, t in -12i32..20, r in -12i32..20, b in -12i32..20, lin in proptest::bool::ANY, px in proptest::array::uniform12(0u8..=255)) {
        let q = |v: i32| v as f32 / 4.0;
        let hex: String = px.iter().enumerate().map(|(i, v)| format!("{:02x}", if i % 4 == 3 { 255 } else { *v })).collect::<String>().repeat(3);
        let mode = if lin { "linear" } else { "nearest" };
        let pixels = |out: Vec<String>| out.into_iter().skip_while(|l| !l.starts_with("px ")).collect::<Vec<_>>();
        let draw = |s: [f32; 4]| pixels(run(&format!("d2target 8 8\nd2aa aliased\nd2clear 1 2 3 255\nd2bmp 0 3 3 {hex}\nd2drawbmp 0 0.5 0.75 7.25 7.5 1 {mode} {} {} {} {}\nd2read\n", s[0], s[1], s[2], s[3])));
        let (l, t, r, b) = (q(l), q(t), q(r), q(b));
        let one = draw([l, t, r, b]);
        prop_assert_eq!(&one, &draw([r, t, l, b]));
        prop_assert_eq!(&one, &draw([l, b, r, t]));
        let empty = pixels(run("d2target 8 8\nd2aa aliased\nd2clear 1 2 3 255\nd2read\n"));
        let inside = |v: f32| (0.0..=3.0).contains(&v);
        if (l == r && inside(l)) || (t == b && inside(t)) {
            prop_assert_eq!(&one, &empty);
        }
    }
}

proptest! {
    /// The null destination has the extent of the source intersected with the bitmap.
    #[test]
    fn bitmap_null_destination_matches_clipped_extent(
        l in -16i32..24, t in -16i32..24, r in -16i32..24, b in -16i32..24,
        lin in proptest::bool::ANY, aa in proptest::bool::ANY, xf in 0usize..3,
    ) {
        let q = |v: i32| v as f32 / 4.0;
        let mode = if lin { "linear" } else { "nearest" };
        let aa = if aa { "per" } else { "aliased" };
        let m = ["1 0 0 1 0 0", "1 0 0 1 1.25 0.75", "0 1 -1 0 7 0"][xf];
        let clip_extent = |start: i32, end: i32, extent: i32| {
            let low = start.min(end).max(0);
            let high = start.max(end).min(extent);
            q(high.saturating_sub(low).max(0))
        };
        let (w, h) = (clip_extent(l, r, 12), clip_extent(t, b, 8));
        let [l, t, r, b] = [l, t, r, b].map(q);
        let render = |dest| run(&format!(
            "d2target 8 8\nd2aa {aa}\nd2xform {m}\nd2bmp 0 3 2 102030ff384858ff667686fffe0f01ffabcdefff020af0ff\nd2drawbmp 0 {dest} 0.75 {mode} {l} {t} {r} {b}\nd2read\n"));
        prop_assert_eq!(render("null"), render(&format!("0 0 {w} {h}")));
    }
}

proptest! {
    /// DrawGeometry of a rectangle's figure (its four corners in either turn, from any corner)
    /// paints what DrawRectangle does, aliased or antialiased, under a transform too, whatever
    /// its sides against the width (strokewide-*)
    #[test]
    fn stroked_rectangles_are_drawrectangle(l in -8i32..40, t in -8i32..40, w in 1i32..40, h in 1i32..40, sw in 1i32..12, start in 0usize..4, back in proptest::bool::ANY, aa in proptest::bool::ANY, k in 0usize..3) {
        let q = |v: i32| v as f32 / 4.0;
        let (l, t, r, b, sw) = (q(l), q(t), q(l + w), q(t + h), q(sw));
        let mut c = vec![(l, t), (r, t), (r, b), (l, b)];
        if back {
            c.reverse();
        }
        c.rotate_left(start);
        let pts: Vec<String> = c.iter().map(|p| format!("{} {}", p.0, p.1)).collect();
        let xf = ["", "d2xform 2 0 0 2 1 0\n", "d2xform 0 1 -1 0 12 0\n"][k];
        let aa = if aa { "d2aa aliased\n" } else { "" };
        let head = format!("d2target 16 12\n{aa}{xf}d2clear 9 80 200 255\n");
        let mut a = run(&format!("{head}d2path 0 alt m {} z\nd2drawg 0 {sw} 250 120 30 255\nd2read\n", pts.join(" ")));
        let b = run(&format!("{head}d2drawrect {l} {t} {r} {b} {sw} 250 120 30 255\nd2read\n"));
        a.retain(|x| !x.starts_with("path"));
        prop_assert_eq!(a, b);
    }
}

proptest! {
    /// Tessellate of a convex polygon on the 1/64 grid (points on a circle in turn): every
    /// triangle turns the same way and none is empty, and they cover the polygon exactly once
    /// (their areas sum to its area) whichever corner it starts at and whichever way it turns
    #[test]
    fn convex_tessellations_tile(cx in -256i32..256, cy in -256i32..256, rad in 64i32..1024, n in 3usize..9, start in 0usize..9, back in proptest::bool::ANY, jit in proptest::collection::vec(0u32..1000, 9)) {
        let mut a: Vec<f64> = (0..n).map(|i| (i as f64 + f64::from(jit[i]) / 2000.0) / n as f64 * std::f64::consts::TAU).collect();
        a.sort_by(f64::total_cmp);
        let mut pts: Vec<(f32, f32)> = a.iter().map(|t| {
            let x = (f64::from(cx) + f64::from(rad) * t.cos()).round() / 64.0;
            let y = (f64::from(cy) + f64::from(rad) * t.sin()).round() / 64.0;
            (x as f32, y as f32)
        }).collect();
        pts.dedup();
        if back {
            pts.reverse();
        }
        let k = start % pts.len();
        pts.rotate_left(k);
        let n = pts.len();
        let cr = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| (f64::from(b.0) - f64::from(a.0)) * (f64::from(c.1) - f64::from(a.1)) - (f64::from(b.1) - f64::from(a.1)) * (f64::from(c.0) - f64::from(a.0));
        // only strictly convex rounded polygons
        prop_assume!(n >= 3);
        let turns: Vec<f64> = (0..n).map(|i| cr(pts[i], pts[(i + 1) % n], pts[(i + 2) % n])).collect();
        prop_assume!(turns.iter().all(|&t| t > 0.0) || turns.iter().all(|&t| t < 0.0));
        let g = path(true, &[&pts]);
        let ts = kikizake::model::d2dtess::tessellate(&g, 0.25);
        prop_assert!(ts.is_ok());
        let ts = ts.unwrap_or_default();
        let s: Vec<f64> = ts.iter().map(|t| cr(t[0], t[1], t[2])).collect();
        prop_assert!(s.iter().all(|&v| v > 0.0));
        let tri: f64 = s.iter().sum();
        let poly: f64 = (0..n).map(|i| f64::from(pts[i].0) * f64::from(pts[(i + 1) % n].1) - f64::from(pts[(i + 1) % n].0) * f64::from(pts[i].1)).sum::<f64>().abs();
        prop_assert_eq!(tri, poly);
        prop_assert_eq!(ts.len(), n - 2);
    }

    /// Moving a thin ellipse far along its short axis changes the subdivisions.
    /// Transposing the translated ellipse preserves them, up to the sweep order.
    #[test]
    fn centered_ellipse_tessellation_transposes(
        major_exponent in 42..=47,
        minor_exponent in 31..=37,
        offset_exponent in 2..=4,
        tolerance_units in 2..=128,
        negative_offset in proptest::bool::ANY,
    ) {
        use kikizake::model::d2dtess::tessellate;
        use std::collections::BTreeSet;

        let major = 2.0f32.powi(major_exponent);
        let minor = 2.0f32.powi(minor_exponent);
        let offset = major * 2.0f32.powi(offset_exponent) * if negative_offset { -1.0 } else { 1.0 };
        let tolerance = major * tolerance_units as f32 / 512.0;
        let origin = tessellate(&Geom::Ell([0.0, 0.0, major, minor]), tolerance).unwrap();
        let wide = tessellate(&Geom::Ell([0.0, offset, major, minor]), tolerance).unwrap();
        let tall = tessellate(&Geom::Ell([offset, 0.0, minor, major]), tolerance).unwrap();

        prop_assert!(wide.len() > origin.len());
        prop_assert_eq!(wide.len(), tall.len());
        let bits = |v: f32| if v == 0.0 { 0 } else { v.to_bits() };
        let wide_vertices: BTreeSet<_> = wide.into_iter().flatten().map(|(x, y)| (bits(x), bits(y))).collect();
        let transposed_vertices: BTreeSet<_> = tall.into_iter().flatten().map(|(x, y)| (bits(y), bits(x))).collect();
        prop_assert_eq!(wide_vertices, transposed_vertices);
    }

    /// Tessellate of any polygons on a small grid, crossing or touching themselves and each
    /// other, by either fill mode: every triangle turns the same way, and the triangles cover
    /// the filled region exactly once: a sample point off every line is in as many triangles
    /// as the fill mode says it is filled (0 or 1); and the scanner's CArea sum is twice the
    /// region's area
    #[test]
    fn tessellations_tile_the_fill(wind in proptest::bool::ANY, figs in proptest::collection::vec(proptest::collection::vec((0i32..9, 0i32..9), 3..7), 1..4)) {
        let fs: Vec<Vec<(f32, f32)>> = figs.iter().map(|f| f.iter().map(|&(x, y)| (x as f32, y as f32)).collect()).collect();
        let refs: Vec<&[(f32, f32)]> = fs.iter().map(Vec::as_slice).collect();
        let g = path(wind, &refs);
        let ts = kikizake::model::d2dtess::tessellate(&g, 0.25);
        prop_assert!(ts.is_ok(), "{:?}", ts.err());
        let ts = ts.unwrap_or_default();
        let cr = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| (f64::from(b.0) - f64::from(a.0)) * (f64::from(c.1) - f64::from(a.1)) - (f64::from(b.1) - f64::from(a.1)) * (f64::from(c.0) - f64::from(a.0));
        // (an empty triangle of crossing points on one line comes out too, D2D.TESS: its f32
        // corners may turn either way by an ulp)
        prop_assert!(ts.iter().all(|t| cr(t[0], t[1], t[2]) >= -1e-4));
        let polys: Vec<Vec<(f64, f64)>> = fs.iter().map(|f| f.iter().map(|&(x, y)| (f64::from(x), f64::from(y))).collect()).collect();
        let inside = |p: (f64, f64)| {
            let mut w = 0;
            for f in &polys {
                for i in 0..f.len() {
                    let (a, b) = (f[i], f[(i + 1) % f.len()]);
                    if (a.1 <= p.1) != (b.1 <= p.1) {
                        let x = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
                        if x > p.0 {
                            w += if b.1 > a.1 { 1 } else { -1 };
                        }
                    }
                }
            }
            if wind { w != 0 } else { w % 2 != 0 }
        };
        let tin = |t: &[(f32, f32); 3], p: (f64, f64)| {
            let c = |a: (f32, f32), b: (f32, f32)| (f64::from(b.0) - f64::from(a.0)) * (p.1 - f64::from(a.1)) - (f64::from(b.1) - f64::from(a.1)) * (p.0 - f64::from(a.0));
            c(t[0], t[1]) > 0.0 && c(t[1], t[2]) > 0.0 && c(t[2], t[0]) > 0.0
        };
        // (the f32 corners of the crossings round off: the sums agree to 1e-6)
        // (sample points off the grid's lines and diagonals: irrational-ish offsets)
        for i in 0..40 {
            for j in 0..40 {
                let p = (f64::from(i) * 0.2 + 0.0371, f64::from(j) * 0.2 + 0.0617);
                let n = ts.iter().filter(|t| tin(t, p)).count();
                prop_assert_eq!(n, usize::from(inside(p)), "at {:?}", p);
            }
        }
        let ints: Vec<Vec<(i128, i128)>> = figs.iter().map(|f| f.iter().map(|&(x, y)| (i128::from(x) * 64, i128::from(y) * 64)).collect()).collect();
        let sc = kikizake::model::d2dtess::scan(wind, &ints);
        prop_assert!(sc.is_ok());
        let acc = sc.map(|s| s.acc).unwrap_or_default() / 4096.0;
        let tri: f64 = ts.iter().map(|t| cr(t[0], t[1], t[2])).sum();
        prop_assert!((acc - tri).abs() <= 1e-6 * (1.0 + tri), "{} {}", acc, tri);
    }
}

/// Exhaust every width 1 through 7, up to nine complete periods, and every interior
/// quarter-width endpoint of the final dash. On a horizontal line the flat DASH pattern
/// draws two widths, skips two widths, and clips the last dash at the open endpoint.
#[test]
fn widened_flat_dashes_follow_stroke_width() {
    for width in 1u32..8 {
        for repeats in 0u32..10 {
            for tail in 1u32..8 {
                let w = width as f32;
                let stop = (4.0 * repeats as f32 + tail as f32 * 0.25) * w;
                let out = run(&format!(
                    "d2path 0 alt m 0 0 {stop} 0 o\nd2widenstyle 0 {w} 0.25 0 0 0 0 10 1 0\n"
                ));
                assert!(out[1].ends_with(" hr 00000000"));
                let contours: Vec<_> = out[1].split(" B ").skip(1).collect();
                assert_eq!(contours.len(), repeats as usize + 1);
                for (i, contour) in contours.iter().enumerate() {
                    let decode = |hex: &str| f32::from_bits(u32::from_str_radix(hex, 16).unwrap());
                    let start = decode(contour.split_whitespace().next().unwrap());
                    let left = 4.0 * i as f32 * w;
                    let right = stop.min(left + 2.0 * w);
                    let mut farthest = start;
                    for line in contour.split(" L ").skip(1) {
                        farthest = farthest.max(decode(line.split_whitespace().next().unwrap()));
                    }
                    assert!((start - left).abs() <= f32::EPSILON * left.max(1.0));
                    assert!((farthest - right).abs() <= f32::EPSILON * right.max(1.0));
                }
            }
        }
    }
}

/// the shoelace sum of figures, f64
fn shoelace(figs: &[Fig]) -> f64 {
    let mut a = 0.0;
    for f in figs {
        let mut pts = vec![f.start];
        pts.extend(f.segs.iter().map(|s| match *s {
            Seg::L(p) | Seg::C(_, _, p) => p,
        }));
        for w in pts.windows(2) {
            a += f64::from(w[0].0) * f64::from(w[1].1) - f64::from(w[1].0) * f64::from(w[0].1);
        }
    }
    a / 2.0
}

proptest! {
    /// Outline and CombineWithGeometry of grid polygons (crossing, touching, either fill mode):
    /// every figure comes back to its start, the fill is on the right (the figures' signed areas sum to the
    /// filled area, holes negative), and the four operations agree with each other: union +
    /// intersect = A + B, xor = union - intersect, exclude = A - intersect
    #[test]
    fn outlines_bound_the_fill(wa in proptest::bool::ANY, wb in proptest::bool::ANY, fa in proptest::collection::vec((0i32..9, 0i32..9), 3..7), fb in proptest::collection::vec((0i32..9, 0i32..9), 3..7)) {
        use kikizake::model::d2dbool::{outline, Op};
        let to = |f: &[(i32, i32)]| f.iter().map(|&(x, y)| (x as f32, y as f32)).collect::<Vec<_>>();
        let (pa, pb) = (to(&fa), to(&fb));
        let (a, b) = (path(wa, &[&pa]), path(wb, &[&pb]));
        let area = |g: &Geom| f64::from(ar(g));
        let o = outline(&[&a], Op::Outline, 0.25);
        prop_assert!(o.is_ok());
        let o = o.unwrap_or_default();
        // (each figure comes back to its start: exactly, or at a crossing to the other line's
        // f64 copy of it, then left OPEN though the f32 points may be equal)
        let end = |f: &Fig| f.segs.last().map(|s| match *s { Seg::L(p) | Seg::C(_, _, p) => p });
        prop_assert!(o.iter().all(|f| end(f).is_some_and(|e| (e.0 - f.start.0).abs() < 1e-5 && (e.1 - f.start.1).abs() < 1e-5)));
        prop_assert!((shoelace(&o) - area(&a)).abs() < 1e-4);
        let op = |m: Op| outline(&[&a, &b], m, 0.25).map(|f| shoelace(&f)).unwrap_or(f64::NAN);
        let (u, i, x, e) = (op(Op::Union), op(Op::Intersect), op(Op::Xor), op(Op::Exclude));
        prop_assert!((u + i - area(&a) - area(&b)).abs() < 1e-4, "{} {} {} {}", u, i, area(&a), area(&b));
        prop_assert!((x - (u - i)).abs() < 1e-4);
        prop_assert!((e - (area(&a) - i)).abs() < 1e-4);
    }

    /// Widen of one straight line: the rectangle of its length by the width (its rails' points
    /// at half the width either side, the figure turning one way)
    #[test]
    fn widened_lines_are_rectangles(x0 in -64i32..64, y0 in -64i32..64, x1 in -64i32..64, y1 in -64i32..64, w in 1i32..64) {
        prop_assume!((x0, y0) != (x1, y1));
        let pts = [(x0 as f32 / 4.0, y0 as f32 / 4.0), (x1 as f32 / 4.0, y1 as f32 / 4.0)];
        let f = Fig { start: pts[0], segs: vec![Seg::L(pts[1])], closed: false };
        let w = w as f32 / 8.0;
        let r = kikizake::model::d2dwiden::widen(&[f], false, &IDENTITY, w, 0.25);
        prop_assert!(r.is_ok());
        let r = r.unwrap_or_default();
        prop_assert_eq!(r.len(), 1);
        let poly = Fig { closed: true, ..r[0].clone() };
        let len = (f64::from(pts[1].0 - pts[0].0).powi(2) + f64::from(pts[1].1 - pts[0].1).powi(2)).sqrt();
        let a = shoelace(&[poly]);
        prop_assert!((a.abs() - len * f64::from(w)).abs() < 1e-3 * (1.0 + len * f64::from(w)), "{} {}", a, len * f64::from(w));
    }

    /// the 256-bit fractions' integer agrees with i128 wherever i128 holds the answer: sums,
    /// products, order, exact quotients, gcd, and the f64 it rounds to (also past 2^128, against
    /// the product of two roundings that are exact)
    #[test]
    fn wide_integers_agree_with_i128(a in -(1i128 << 62)..(1i128 << 62), b in -(1i128 << 62)..(1i128 << 62), k in 0u32..60) {
        use kikizake::model::wide::W;
        let w = W::from;
        prop_assert_eq!(w(a) + w(b), w(a + b));
        prop_assert_eq!(w(a) - w(b), w(a - b));
        prop_assert_eq!(w(a) * w(b), w(a * b));
        prop_assert_eq!(w(a).cmp(&w(b)), a.cmp(&b));
        prop_assert_eq!(w(a * b).to_f64(), (a * b) as f64);
        if b != 0 {
            prop_assert_eq!(W::div(w(a * b), w(b)), w(a));
            prop_assert_eq!(W::div(w(a), w(b)), w(a / b));
        }
        let (mut x, mut y) = (a.abs(), b.abs());
        while y != 0 {
            (x, y) = (y, x % y);
        }
        prop_assert_eq!(W::gcd(w(a), w(b)), w(x));
        // (2^k a times 2^60 b, past 2^128: a b to f64 is exact when |a b| < 2^53)
        let (s, t) = (a >> 40, b >> 40);
        prop_assert_eq!((w(s << k) * w(t << 60)).to_f64(), (s * t) as f64 * 2f64.powi(k as i32 + 60));
    }

    /// The rational filled boundary is invariant in the reduced workspace.
    /// CArea's measured binary64 anchor can change with the original grid
    /// scale, but every chosen point and ordered sum must still be exact.
    #[test]
    fn sweeps_scale_by_powers_of_two(pts in proptest::collection::vec((-64i128..64, -64i128..64), 3..8), k in 0u32..40, wind in proptest::bool::ANY) {
        let plain_a = kikizake::model::d2dtess::scan(wind, std::slice::from_ref(&pts));
        let (a, ae) = observed_sweep(wind, &pts);
        let big: Vec<(i128, i128)> = pts.iter().map(|p| (p.0 << k, p.1 << k)).collect();
        let plain_b = kikizake::model::d2dtess::scan(wind, std::slice::from_ref(&big));
        let (b, be) = observed_sweep(wind, &big);
        prop_assert_eq!(plain_a.is_ok(), plain_b.is_ok());
        prop_assert_eq!(plain_a.is_ok(), a.is_ok());
        prop_assert_eq!(plain_b.is_ok(), b.is_ok());
        if let (Ok(a), Ok(b), Ok(pa), Ok(pb)) = (a, b, plain_a, plain_b) {
            for (plain, observed) in [(&pa,&a),(&pb,&b)] {
                prop_assert_eq!(plain.acc.to_bits(), observed.acc.to_bits(), "observer changed CArea");
                prop_assert_eq!(plain.tris.len(), observed.tris.len());
                prop_assert!(plain.tris.iter().flatten().copied().map(sweep_bits)
                    .eq(observed.tris.iter().flatten().copied().map(sweep_bits)), "observer changed emitted triangles");
            }
            check_sweep_reference(&a, &ae, &sweep_reference(wind,&pts))?;
            check_sweep_reference(&b, &be, &sweep_reference(wind,&big))?;
            prop_assert!(ae.iter().map(|e| (e.exact,e.left)).eq(be.iter().map(|e| (e.exact,e.left))), "exact ordered rational boundary changed");
            if ae.iter().map(|e| e.points.map(sweep_bits)).eq(be.iter().map(|e| e.points.map(sweep_bits))) {
                prop_assert_eq!((pa.acc * 4f64.powi(k as i32)).to_bits(), pb.acc.to_bits());
            }
        }
    }

    /// Widen of one straight line through any transform that does not flatten it (an elliptic
    /// pen when it is not a similarity): the image of the local rectangle, of area |det| times
    /// the length times the width
    #[test]
    fn widened_lines_through_transforms_are_parallelograms(x1 in -32i32..32, y1 in -32i32..32, w in 1i32..32, m in proptest::collection::vec(-16i32..16, 4)) {
        prop_assume!((x1, y1) != (0, 0));
        let m: M = [m[0] as f32 / 8.0, m[1] as f32 / 8.0, m[2] as f32 / 8.0, m[3] as f32 / 8.0, 1.0, 2.0];
        let det = f64::from(m[0]) * f64::from(m[3]) - f64::from(m[1]) * f64::from(m[2]);
        prop_assume!(det.abs() > 0.05);
        let p1 = (x1 as f32 / 4.0, y1 as f32 / 4.0);
        let f = Fig { start: (0.0, 0.0), segs: vec![Seg::L(p1)], closed: false };
        let w = w as f32 / 8.0;
        let r = kikizake::model::d2dwiden::widen(&[f], false, &m, w, 0.25);
        prop_assert!(r.is_ok());
        let r = r.unwrap_or_default();
        prop_assert_eq!(r.len(), 1);
        let poly = Fig { closed: true, ..r[0].clone() };
        let len = (f64::from(p1.0).powi(2) + f64::from(p1.1).powi(2)).sqrt();
        let want = det.abs() * len * f64::from(w);
        let a = shoelace(&[poly]);
        prop_assert!((a.abs() - want).abs() < 1e-3 * (1.0 + want), "{} {}", a, want);
    }

    /// Each non-flat cap extends a straight stroke by one pen radius along the line.
    /// The world transform carries those extents to the sink, even when it reverses the line.
    #[test]
    fn widened_line_caps_follow_the_transformed_endpoints(
        x in -32i32..32, y in -32i32..32, length in 1i32..32, width in 1i32..32,
        start in 0i32..4, finish in 0i32..4, reflect in any::<bool>(),
    ) {
        let (x, y, length, width) = (x as f32 / 4.0, y as f32 / 4.0, length as f32 / 4.0, width as f32 / 4.0);
        let sx = if reflect { -2.0 } else { 2.0 };
        let out = run(&format!(
            "d2path 0 wind m {x} {y} {} {y} o\nd2widenstyle 0 {width} 0.25 {start} {finish} 0 0 10 0 0 {sx} 0 0 0.5 3 -1\n",
            x + length
        ));
        let mut tokens = out[1].split_whitespace();
        prop_assert_eq!(tokens.next(), Some("widenstyle"));
        prop_assert_eq!(tokens.next(), Some("F"));
        prop_assert_eq!(tokens.next(), Some("1"));
        let mut points = Vec::new();
        let mut figures = 0;
        while let Some(op) = tokens.next() {
            let pairs = match op {
                "B" => {
                    figures += 1;
                    1
                }
                "L" => 1,
                "C" => 3,
                "E" => {
                    prop_assert_eq!(tokens.next(), Some("0"));
                    continue;
                }
                "hr" => {
                    prop_assert_eq!(tokens.next(), Some("00000000"));
                    break;
                }
                _ => return Err(TestCaseError::fail(format!("unexpected Widen sink operation {op}"))),
            };
            for _ in 0..pairs {
                let mut coord = || f32::from_bits(u32::from_str_radix(tokens.next().unwrap(), 16).unwrap());
                points.push((coord(), coord()));
            }
            if op == "B" {
                prop_assert_eq!(tokens.next(), Some("0"));
            }
        }
        prop_assert_eq!(figures, 1 + usize::from(start != 0));
        let extent = |axis: fn(P) -> f32| points.iter().copied().map(axis)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), value| (lo.min(value), hi.max(value)));
        let radius = width * 0.5;
        let x0 = sx * (x - if start == 0 { 0.0 } else { radius }) + 3.0;
        let x1 = sx * (x + length + if finish == 0 { 0.0 } else { radius }) + 3.0;
        let (left, right) = extent(|p| p.0);
        let (top, bottom) = extent(|p| p.1);
        for (actual, expected) in [
            (left, x0.min(x1)),
            (right, x0.max(x1)),
            (top, 0.5 * (y - radius) - 1.0),
            (bottom, 0.5 * (y + radius) - 1.0),
        ] {
            // A transformed cap can land near zero by cancellation.
            prop_assert!((actual - expected).abs() <= f32::EPSILON * expected.abs().max(1.0),
                "stroke bound {actual} != {expected}");
        }
    }


    /// Widen of any ellipse, however tight its ends against the pen (refinement arcs, cubics
    /// among them): every point and control point of the rails lies within the ellipse's box
    /// grown by the pen radius (the arcs bulge by at most 4/3 tan(turn/4) of it)
    #[test]
    fn widened_ellipses_stay_in_the_grown_box(rx in 1i32..64, ry in 1i32..64, w in 1i32..64) {
        let (rx, ry, w) = (rx as f32 / 16.0, ry as f32 / 16.0, w as f32 / 8.0);
        let (_, round, figs) = shape(&Geom::Ell([8.0, 6.0, rx, ry]));
        let r = kikizake::model::d2dwiden::widen(&figs, round, &IDENTITY, w, 0.25);
        prop_assert!(r.is_ok());
        let hw = f64::from(w) * 0.5 * 1.25 + 1e-3;
        let inside = |p: P| (f64::from(p.0) - 8.0).abs() <= f64::from(rx) + hw && (f64::from(p.1) - 6.0).abs() <= f64::from(ry) + hw;
        for f in r.unwrap_or_default() {
            prop_assert!(inside(f.start));
            for s in &f.segs {
                match *s {
                    Seg::L(p) => prop_assert!(inside(p), "{:?}", p),
                    Seg::C(a, b, c) => prop_assert!(inside(a) && inside(b) && inside(c), "{:?} {:?} {:?}", a, b, c),
                }
            }
        }
    }

    #[test]
    fn one_color_geometry_gradients_are_solid(rad in proptest::bool::ANY, per in proptest::bool::ANY, shape in 0usize..3, red in any::<u8>(), green in any::<u8>(), blue in any::<u8>()) {
        let figure = [
            "d2rect 0 1.25 0.75 5.5 5.25",
            "d2ell 0 3.25 2.75 2.25 1.625",
            "d2path 0 wind m 0.5 0.75 5.75 1.25 4.625 5.5 1.25 4.75 z",
        ][shape];
        let aa = if per { "per" } else { "aliased" };
        let setup = format!("d2target 6 6\nd2clear 21 61 93 201\nd2aa {aa}\n{figure}\n");
        let brush = if rad { "rad 22 mirror 3 2.5 0.5 -0.25 2 2.75" }
            else { "lin 22 wrap 0.75 1 4.5 4.75" };
        let col = format!("{red} {green} {blue} 255");
        let gradient = run(&format!("{setup}d2gradg 0 {brush} 2 0 {col} 1 {col}\nd2read\n"));
        let solid = run(&format!("{setup}d2fillg 0 {col}\nd2read\n"));
        if !per {
            prop_assert_eq!(gradient, solid);
        } else {
            let header = solid.iter().position(|line| line.starts_with("px ")).unwrap() + 1;
            prop_assert_eq!(gradient.len(), solid.len());
            prop_assert_eq!(&gradient[..header], &solid[..header]);
            // The antialiased brush paths can round coverage composition
            // differently by one color level, with the same output alpha.
            for (gradient, solid) in pairs::zip_eq(&gradient[header..], &solid[header..]) {
                prop_assert_eq!(gradient.len(), 6 * 8);
                prop_assert_eq!(solid.len(), 6 * 8);
                for i in (0..gradient.len()).step_by(2) {
                    let a = u8::from_str_radix(&gradient[i..i + 2], 16).unwrap();
                    let b = u8::from_str_radix(&solid[i..i + 2], 16).unwrap();
                    let limit = u8::from(i % 8 != 6);
                    prop_assert!(a.abs_diff(b) <= limit, "byte {} differs: {} vs {}", i / 2, a, b);
                }
            }
        }
    }

    #[test]
    fn linear_clamp_sampler_is_independent_of_general_fill_bounds(
        endpoints in prop::array::uniform4(-16i32..80),
        red in any::<u8>(), green in any::<u8>(), blue in any::<u8>(),
        quarter_turn in proptest::bool::ANY,
    ) {
        let [sx, sy, ex, ey] = endpoints.map(|value| f64::from(value) / 16.0);
        let world = if quarter_turn { "0 1 -1 0 6 0" } else { "1 0 0 1 0 0" };
        let brush = format!("d2gradg 0 lin 22 clamp {sx} {sy} {ex} {ey} 2 0 {red} {green} {blue} 255 1 11 83 211 255");
        let render = |size, shape| run(&format!(
            "d2target {size} {size}\nd2clear 0 0 0 0\n{shape}\nd2aa aliased\nd2xform {world}\n{brush}\nd2read\n"
        ));
        let polygon = render(6, "d2path 0 alt m 0 0 4.125 0 5.125 6 0 5.75 z");
        let hole = render(8, "d2path 0 alt m -5 -7 12 -7 15 13 -5 12 z m 4 4 5 4 5 5 4 5 z");
        let rows = |image: Vec<String>| {
            image.into_iter().skip_while(|line| !line.starts_with("px ")).skip(1).collect::<Vec<_>>()
        };
        let (polygon, hole) = (rows(polygon), rows(hole));
        prop_assert_eq!(polygon.len(), 6);
        prop_assert_eq!(hole.len(), 8);
        let mut shared = 0;
        for (small, large) in pairs::zip_eq(&polygon, &hole[..6]) {
            prop_assert_eq!(small.len(), 6 * 8);
            prop_assert_eq!(large.len(), 8 * 8);
            for (a, b) in pairs::zip_eq(small.as_bytes().chunks_exact(8), large.as_bytes()[..6 * 8].chunks_exact(8)) {
                if a.ends_with(b"ff") && b.ends_with(b"ff") {
                    prop_assert_eq!(a, b);
                    shared += 1;
                }
            }
        }
        prop_assert!(shared > 0);
    }

    /// a gradient of one color, linear or radial, any extend mode and gamma, fills that color
    /// (its premultiplied bytes) wherever the mapping lands
    #[test]
    fn one_color_gradients_are_solid(rad in proptest::bool::ANY, g in 0usize..2, e in 0usize..3, c in proptest::collection::vec(0u8..=255, 3), k in 0i32..64, k2 in -16i32..16) {
        let (gm, ex) = (["22", "10"][g], ["clamp", "wrap", "mirror"][e]);
        let geo = if rad { format!("rad {gm} {ex} 8 2 {} 0 {} {}", f64::from(k2) / 8.0, 1.0 + f64::from(k) / 4.0, 1.0 + f64::from(k) / 8.0) } else { format!("lin {gm} {ex} 1 1 {} 3", 2.0 + f64::from(k) / 4.0) };
        let col = format!("{} {} {} 255", c[0], c[1], c[2]);
        let a = run(&format!("d2target 16 4\nd2aa aliased\nd2grad 0 0 16 4 {geo} 2 0 {col} 1 {col}\nd2read\n"));
        let b = run(&format!("d2target 16 4\nd2aa aliased\nd2fill 0 0 16 4 {col}\nd2read\n"));
        prop_assert_eq!(a, b);
    }
}

#[test]
fn nonfinite_path_vertex_suppresses_the_fill_without_faulting() {
    let good = "m 0 0 2 0 2 2 0 2 z";
    for aa in ["aliased", "per"] {
        for mode in ["alt", "wind"] {
            for bits in ["0x7fc00000", "0x7f800000", "0xff800000"] {
                let bad = format!("m 3 3 {bits} 1 3 1 z");
                for figures in [format!("{good} {bad}"), format!("{bad} {good}")] {
                    let setup = format!("d2target 4 4\nd2aa {aa}\nd2clear 20 40 60 200\nd2path 0 {mode} {figures}\n");
                    let rest = "d2fill 3 3 4 4 255 0 0 255\nd2read\n";
                    let skipped = run(&format!("{setup}{rest}"));
                    let rejected = run(&format!("{setup}d2fillg 0 255 255 255 255\n{rest}"));
                    assert_eq!(skipped, rejected);
                }
            }
        }
    }
}

/// Windows 26100 x86 and x64 gave identical f32 bits. The axis order,
/// aspect ratio, and coarse tolerances distinguish the two workspace scales.
#[test]
fn large_curve_areas_match_windows_at_seven_tolerances() {
    let cases = [
        (Geom::Ell([200000000.0, 100000000.0, 300000000.0, 150000000.0]), [0x5bfb325f, 0x5bfb325f, 0x5bfb30c7, 0x5bf9ea3d, 0x5bf4c769, 0x5be217e4, 0x5be217e4]),
        (Geom::Ell([200000000.0, 100000000.0, 150000000.0, 300000000.0]), [0x5bfb325e, 0x5bfb325e, 0x5bfb30c7, 0x5bf9ea3d, 0x5bf4c769, 0x5be217e4, 0x5be217e4]),
        (Geom::Ell([200000000.0, 100000000.0, 300000000.0, 300000000.0]), [0x5c7b325e, 0x5c7b325e, 0x5c7b30c7, 0x5c7acaff, 0x5c74c769, 0x5c74c769, 0x5c6217e4]),
        (Geom::Ell([200000000.0, 100000000.0, 300000000.0, 30000000.0]), [0x5ac8f519, 0x5ac8f509, 0x5ac8ea7e, 0x5ac3d2bb, 0x5ab4dfe9, 0x5a7fcb9e, 0x5a7fcb9e]),
        (Geom::Ell([200000000.0, 100000000.0, 300000000.0, 3000000.0]), [0x5920c415, 0x5920c310, 0x592081ed, 0x5910b322, 0x58cca2e5, 0x58cca2e5, 0x58cca2e5]),
        (Geom::RRect([-100000000.0, -50000000.0, 500000000.0, 250000000.0, 150000000.0, 15000000.0]), [0x5c1e288f, 0x5c1e288e, 0x5c1e285d, 0x5c1e161f, 0x5c1d87e5, 0x5c1d87e5, 0x5c1be014]),
        (Geom::RRect([-100000000.0, -50000000.0, 500000000.0, 250000000.0, 30000000.0, 1000000.0]), [0x5c1fd96a, 0x5c1fd969, 0x5c1fd966, 0x5c1fd8dd, 0x5c1fd19f, 0x5c1fd19f, 0x5c1fd19f]),
        (Geom::RRect([-100000000.0, -50000000.0, 500000000.0, 250000000.0, 123456.0, 987654.0]), [0x5c1fdf3d, 0x5c1fdf3d, 0x5c1fdf3d, 0x5c1fdf35, 0x5c1fdf35, 0x5c1fdf35, 0x5c1fdf35]),
        (Geom::RRect([-100000000.0, -50000000.0, 500000000.0, 250000000.0, 0.0, 1.0]), [0x5c1fdf43, 0x5c1fdf43, 0x5c1fdf43, 0x5c1fdf43, 0x5c1fdf43, 0x5c1fdf43, 0x5c1fdf43]),
    ];
    let tolerances = [0.25, 100.0, 10000.0, 1e6, 1e7, 2e7, 5e7];
    for (g, expected) in cases {
        for (i, tol) in tolerances.into_iter().enumerate() {
            let Measure::Value(v) = area(&g, tol).unwrap() else { panic!("{g:?} {tol}") };
            assert_eq!(v.to_bits(), expected[i], "{g:?} {tol}");
        }
    }
}

#[test]
fn transformed_curve_area_matches_windows_in_the_centered_workspace() {
    let g = Geom::Ell([2e8, 1e8, 3e8, 1.5e8]);
    for (m, fine, coarse) in [
        ([1., 0., 0., 1., 4., 9.], 0x5bfb325f, 0x5bf4c76a),
        ([2., 0., 0., 3., 0., 0.], 0x5d3c65c7, 0x5d3b3008),
        ([0., 1., -1., 0., 0., 0.], 0x5bfb325f, 0x5bf4c769),
        ([0.5, 0.25, -0.125, 1.5, 10., -100.], 0x5bc43f5a, 0x5bbf3bcb),
        ([1., 1., 1., 1., 0., 0.], 0, 0),
    ] {
        let transformed = Geom::Xf(Box::new(g.clone()), m);
        for (tol, expected) in [(0.25, fine), (1e7, coarse)] {
            let Measure::Value(v) = area(&transformed, tol).unwrap() else { panic!("{m:?} {tol}") };
            assert_eq!(v.to_bits(), expected, "{m:?} {tol}");
        }
    }
}

#[test]
fn gradient_brush_properties_leave_rectangle_coverage_unchanged() {
    let setup = "d2target 4 4\nd2aa aliased\n";
    let identity = "1 0 0 1 0 0";
    let cleared = run(&format!("{setup}d2read\n"));
    let rows = |out: &[String]| {
        out.iter().skip_while(|line| !line.starts_with("px ")).skip(1)
            .map(|line| line.as_bytes().chunks_exact(8).map(|p| [p[6], p[7]]).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    };
    let outside = vec![*b"00"; 4];
    let inside = vec![*b"00", *b"80", *b"80", *b"00"];
    let coverage = vec![outside.clone(), inside.clone(), inside, outside];
    for gamma in ["10", "22"] {
        for extend in ["clamp", "wrap", "mirror"] {
            for (brush, coordinates) in [("rad", "1 1 0 0 3 2"), ("lin", ".25 1 3.5 2.25")] {
                let draw = format!("d2grad 1 1 3 3 {brush} {gamma} {extend} {coordinates} 2 0 255 0 0 255 1 0 0 255 255");
                for matrix in [identity, "0 1 -1 0 4 0", "-1 0 0 -1 4 4", "0 -1 1 0 0 4"] {
                    for opacity in ["0", "-0.25", "0x7fc00000"] {
                        assert_eq!(run(&format!("{setup}{draw} {opacity} {matrix}\nd2read\n")), cleared);
                    }
                    let paint = run(&format!("{setup}{draw} 0.5 {matrix}\nd2read\n"));
                    assert_eq!(rows(&paint), coverage);
                }
            }
        }
    }
}

/// The scalar helper APIs use f32 arithmetic exactly: trig goes through f64 and back, Vec3Length
/// squares and sums in f32 (so overflow/underflow are observable).
#[test]
fn trig_and_vec3_use_the_measured_float_arithmetic() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let trig_args = [0.0f32, 0.5, 1.0, 1.5707964, 3.1415927, -1.0, 100.0, 0.001];
    let mut text = String::new();
    let mut want = Vec::new();
    for a in trig_args {
        text.push_str(&format!("d2sincos {a}\nd2tan {a}\n"));
        want.push(format!("sincos {} {}", bits((a as f64).sin() as f32), bits((a as f64).cos() as f32)));
        want.push(format!("tan {}", bits((a as f64).tan() as f32)));
    }
    for a in [f32::INFINITY, f32::NEG_INFINITY] {
        text.push_str(&format!("d2sincos {a}\nd2tan {a}\n"));
        want.push("sincos ffc00000 ffc00000".into());
        want.push("tan ffc00000".into());
    }
    let xs = [0.0f32, 1.0, -1.0, 1e20, 1e-30];
    for &x in &xs {
        for &y in &xs {
            for &z in &xs {
                text.push_str(&format!("d2vec3 {x} {y} {z}\n"));
                want.push(format!("vec3 {}", bits((x * x + y * y + z * z).sqrt())));
            }
        }
    }
    let out = run(&text);
    assert_eq!(out, want);
}

/// Simple geometry creation always succeeds, well-formed paths report Open/Close success, counts
/// include closing segments, and non-path geometries have no path interface.
#[test]
fn geometry_creation_paths_and_counts_follow_the_tables() {
    let out = run(concat!(
        "d2rect 0 0x7fc00000 -1 2 -3\n",
        "d2ell 1 0 0 0x7f800000 -2\n",
        "d2rrect 2 3 2 1 0 -4 5\n",
        "d2count 0\n",
        "d2path 3 wind m 0 0 2 0 2 2 z h 5 5 6 5 o\n",
        "d2count 3\n"
    ));
    assert_eq!(out.iter().take(3).map(String::as_str).collect::<Vec<_>>(), ["rect 00000000", "ell 00000000", "rrect 00000000"]);
    assert!(out.iter().any(|l| l == "count nopath"), "{out:?}");
    assert!(out.iter().any(|l| l == "path 00000000 00000000"), "{out:?}");
    assert!(out.iter().any(|l| l == "count 00000000 2 00000000 4"), "{out:?}");
}

/// A WIC render target starts transparent, brushes report their exact color with opacity 1, and
/// target info/DPI/tags/drawing-state save-restore follow the measured state machine.
#[test]
fn target_brush_info_dpi_tags_and_state_are_the_measured_tables() {
    let out = run(concat!(
        "d2target 2 2\nd2read\n",
        "d2brush 0.5 1 0 1\n",
        "d2brush -1 2 0x7fc00000 0.5\n",
        "d2info\n",
        "d2dpi 192 48\nd2info\n",
        "d2dpi -1 48\nd2info\n",
        "d2dpi 0 0\nd2info\n",
        "d2aa aliased\nd2xform 1 2 3 4 5 6\nd2tags 5 6\nd2info\n",
        "d2state save\nd2xform 2 0 0 2 1 1\nd2aa per\nd2tags 3 4\nd2state restore\nd2info\n",
        "d2flush\n"
    ));
    let zero = "00".repeat(8);
    assert!(out.windows(3).any(|w| w[0] == "px 0 2 2 32" && w[1] == zero && w[2] == zero), "initial zeros: {out:?}");
    assert!(out.iter().any(|l| l == "brush 3f000000 3f800000 00000000 3f800000 3f800000"), "{out:?}");
    assert!(out.iter().any(|l| l == "brush bf800000 40000000 7fc00000 3f000000 3f800000"), "{out:?}");
    let infos: Vec<&str> = out.iter().filter(|l| l.starts_with("info ")).map(String::as_str).collect();
    assert_eq!(infos[0], "info size 40000000 40000000 px 2 2 dpi 42c00000 42c00000 max 8388608 fmt 87 1 aa 0 xform 3f800000 00000000 00000000 3f800000 00000000 00000000 tags 0 0");
    assert_eq!(infos[1], "info size 3f800000 40800000 px 2 2 dpi 43400000 42400000 max 8388608 fmt 87 1 aa 0 xform 3f800000 00000000 00000000 3f800000 00000000 00000000 tags 0 0");
    assert_eq!(infos[2], infos[1], "negative dpi leaves dpi unchanged");
    assert!(infos[3].contains("dpi 42c00000 42c00000"), "0,0 resets to 96: {infos:?}");
    assert!(infos[4].ends_with("tags 5 6"), "{infos:?}");
    assert!(infos[5].contains("aa 1 xform 3f800000 40000000 40400000 40800000 40a00000 40c00000 tags 5 6"), "{infos:?}");
    assert!(out.iter().any(|l| l == "flush 00000000 0 0"), "{out:?}");
}

/// Rectangle comparison is the closed-set relation over normalized rectangles on a finite
/// coordinate lattice, including touching, equal, nested, and disjoint cases.
#[test]
fn rectangle_comparison_is_closed_set_order_on_the_lattice() {
    let intervals = [(0.0f32, 0.0f32), (0.0, 1.0), (1.0, 2.0), (0.0, 2.0)];
    let mut rects = Vec::new();
    for &(x0, x1) in &intervals {
        for &(y0, y1) in &intervals {
            rects.push([x0, y0, x1, y1]);
        }
    }
    let inside = |p: [f32; 4], q: [f32; 4]| p[0] >= q[0] && p[1] >= q[1] && p[2] <= q[2] && p[3] <= q[3];
    let oracle = |a: [f32; 4], b: [f32; 4]| {
        if a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1] { 1 } else if inside(a, b) { 2 } else if inside(b, a) { 3 } else { 4 }
    };
    let mut text = String::new();
    let mut want = Vec::new();
    for &a in &rects {
        for &b in &rects {
            text.push_str(&format!("d2rect 0 {} {} {} {}\nd2rect 1 {} {} {} {}\nd2cmp 0 1\nd2cmp 1 0\n", a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]));
            want.push(format!("cmp 00000000 {}", oracle(a, b)));
            want.push(format!("cmp 00000000 {}", oracle(b, a)));
        }
    }
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("cmp ")).collect();
    assert_eq!(got, want);
}

/// Rectangle and rounded-rectangle bounds are the normalized rectangle; inverted input is put in
/// order and corner radii do not affect the result.
#[test]
fn rectangle_bounds_normalize_on_the_finite_lattice() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let mut text = String::new();
    let mut want = Vec::new();
    for l in [0.0f32, 1.0, 3.0] {
        for t in [0.0f32, 2.0, 4.0] {
            for (r, b) in [(l, t), (l + 2.0, t + 1.0)] {
                text.push_str(&format!("d2rect 0 {l} {t} {r} {b}\nd2bounds 0\nd2rrect 1 {r} {b} {l} {t} 99 -2\nd2bounds 1\n"));
                let norm = [l.min(r), t.min(b), l.max(r), t.max(b)];
                let line = format!("bounds 00000000 {} {} {} {}", bits(norm[0]), bits(norm[1]), bits(norm[2]), bits(norm[3]));
                want.push(line.clone());
                want.push(line);
            }
        }
    }
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("bounds ")).collect();
    assert_eq!(got, want);
}

/// NaN/infinite rotate matrices and finite skew matrices follow the measured bit-level rules.
#[test]
fn rotate_nan_and_skew_matrices_match_bit_for_bit() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let mathex = |m: [f32; 6]| m.iter().map(|v| bits(*v)).collect::<Vec<_>>().join(" ");
    let mut text = String::new();
    let mut want = Vec::new();
    for token in ["0x7fc00000", "0x7f800000", "0xff800000"] {
        text.push_str(&format!("d2rot {token} 4 2\n"));
        let nanbits = if token == "0x7fc00000" { 0x7fc00000 } else { 0xffc00000 };
        let n = f32::from_bits(nanbits);
        let neg = f32::from_bits(nanbits ^ 0x8000_0000);
        want.push(format!("rot {}", mathex([n, n, neg, n, n, n])));
    }
    for (ax, ay, cx, cy) in [(0.0f32, 0.0, 0.0, 0.0), (30.0, -45.0, 4.0, 2.0), (89.0, 1.0, -3.0, 7.0), (-12.5, 17.25, 0.5, -2.0)] {
        text.push_str(&format!("d2skew {ax} {ay} {cx} {cy}\n"));
        let deg = std::f32::consts::PI / 180.0;
        let tx = ((ax * deg) as f64).tan() as f32;
        let ty = ((ay * deg) as f64).tan() as f32;
        let m = [1.0, ty, tx, 1.0, cx - (cx + cy * tx), cy - (cx * ty + cy)];
        want.push(format!("skew {}", mathex(m)));
    }
    assert_eq!(run(&text), want);
}

/// The edges of the matrix and trigonometry helpers on both architectures: a tiny negative
/// rotation rounds up to a turn that has no exact sine, the slope of a zero keeps its sign as the
/// architecture's fmodf does, a non-finite element reaches the others only through the product of
/// a center, and the two reductions agree on every angle of a few turns.
#[test]
fn matrix_edges_follow_the_architecture() {
    let at = |arch: u32, text: &str| kikizake::model::ModelContext::recorded(arch, "").evaluate(|| run(text));
    for arch in [32, 64] {
        assert_eq!(at(arch, "d2rot -1e-10 0 0\n"), ["rot 3f800000 343bbd2e b43bbd2e 3f800000 80000000 00000000"].map(|line| {
            // (dx = 0 x - 0 (-sin), dy = 0 y - 0 sin)
            line.replace("80000000 00000000", "00000000 00000000")
        }), "{arch}");
        let zero = if arch == 32 { "00000000" } else { "80000000" };
        assert_eq!(at(arch, "d2skew -0 0 0 0\nd2skew -360 0 -0 0\n"), [
            format!("skew 3f800000 00000000 {zero} 3f800000 00000000 00000000"),
            "skew 3f800000 00000000 80000000 3f800000 00000000 00000000".to_owned(),
        ], "{arch}");
        assert_eq!(at(arch, "d2skew 0x7fc01234 0 0 0\n"), ["skew 3f800000 00000000 7fc01234 3f800000 00000000 00000000"], "{arch}");
        for line in at(arch, "d2skew 0x7fc01234 0 1 0\nd2skew 0 0x7f800000 0 1\n") {
            assert!(line.contains(" 7fc01234") || line.contains(" ffc00000"), "{arch}: {line}");
            assert!(!line.ends_with("00000000 00000000"), "{arch}: the product carries it to the move: {line}");
        }
    }
    for step in -4000i16..=4000 {
        let angle = f32::from(step) / 256.0;
        let text = format!("d2sincos {angle}\nd2tan {angle}\n");
        assert_eq!(at(32, &text), at(64, &text), "{angle}");
    }
    // (past 2^40 the 66-bit pi shows; 2^63 is where the x87 stops and FPREM1 goes first)
    let far = "d2sincos 0x5f000000\n";
    assert_ne!(at(32, far), at(64, far));
}

/// D2D1ConvertColorSpace is exhaustive over endpoint pairs and a channel lattice: invalid spaces
/// zero the color, same spaces copy it, conversions clamp, preserve alpha, and use the measured
/// piecewise sRGB curve bit for bit.
#[test]
fn color_space_conversion_is_exhaustive_on_the_channel_lattice() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let vals = [-0.25f32, 0.0, 0.001, 0.0031308, 0.01, 0.04045, 0.5, 1.0, 2.0, f32::NAN];
    let srgb_to_linear = |v: f32| if v > 0.04045 { ((((v + 0.055) / 1.055) as f64).powf(2.4f32 as f64)) as f32 } else { v / 12.92 };
    let linear_to_srgb = |v: f32| if v <= 0.0031308 { v * 12.92 } else { 1.055 * ((v as f64).powf((1.0f32 / 2.4) as f64)) as f32 - 0.055 };
    let convert = |from: i32, to: i32, c: [f32; 4]| {
        if !(1..=2).contains(&from) || !(1..=2).contains(&to) {
            return [0.0; 4];
        }
        if from == to {
            return c;
        }
        let mut o = c;
        for v in o.iter_mut().take(3) {
            *v = if v.is_nan() || *v <= 0.0 { 0.0 } else if *v >= 1.0 { 1.0 } else if from == 1 { srgb_to_linear(*v) } else { linear_to_srgb(*v) };
        }
        o
    };
    let mut text = String::new();
    let mut want = Vec::new();
    for from in 0..=3 {
        for to in 0..=3 {
            let c = [0.25, 0.5, 0.75, 1.25];
            text.push_str(&format!("d2cs {from} {to} 0x{} 0x{} 0x{} 0x{}\n", bits(c[0]), bits(c[1]), bits(c[2]), bits(c[3])));
            want.push(format!("cs {}", convert(from, to, c).iter().map(|v| bits(*v)).collect::<Vec<_>>().join(" ")));
        }
    }
    for &r in &vals {
        for &g in &vals {
            for &b in &vals {
                for (from, to) in [(1, 2), (2, 1)] {
                    let c = [r, g, b, -0.5];
                    text.push_str(&format!("d2cs {from} {to} 0x{} 0x{} 0x{} 0x{}\n", bits(r), bits(g), bits(b), bits(c[3])));
                    want.push(format!("cs {}", convert(from, to, c).iter().map(|v| bits(*v)).collect::<Vec<_>>().join(" ")));
                }
            }
        }
    }
    assert_eq!(run(&text), want);
}

/// Rectangle areas and straight-path lengths are exhaustive over finite coordinate lattices,
/// using f32 arithmetic in the measured order.
#[test]
fn rectangle_area_and_path_length_follow_f32_arithmetic() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let mut text = String::new();
    let mut want = Vec::new();
    for l in [-2.0f32, 0.0, 1.5] {
        for t in [-1.0f32, 0.5, 3.0] {
            for r in [-1.0f32, 1.5, 4.0] {
                for b in [-2.0f32, 2.0, 5.0] {
                    text.push_str(&format!("d2rect 0 {l} {t} {r} {b}\nd2area 0\n"));
                    want.push(format!("area 00000000 {}", bits(((r - l) * (b - t)).abs())));
                }
            }
        }
    }
    let paths: &[(&str, Vec<Vec<(f32, f32, bool)>>)] = &[
        ("wind", vec![vec![(0.0, 0.0, false), (3.0, 0.0, false), (0.0, 4.0, true)]]),
        ("alt", vec![vec![(1.0, 1.0, false), (2.0, 1.0, false), (2.0, 2.0, false)]]),
        ("wind", vec![vec![(0.0, 0.0, false), (1.0, 0.0, true)], vec![(3.0, 4.0, false), (5.0, 4.0, false), (5.0, 6.0, true)]]),
    ];
    for (mode, figs) in paths {
        let mut parts = vec![format!("d2path 0 {mode}")];
        for fig in figs {
            let closed = fig[0].2;
            parts.push("m".into());
            parts.push(fig[0].0.to_string());
            parts.push(fig[0].1.to_string());
            for &(x, y, _) in &fig[1..] {
                parts.push(x.to_string());
                parts.push(y.to_string());
            }
            parts.push(if closed { "z" } else { "o" }.into());
        }
        text.push_str(&parts.join(" "));
        text.push_str("\nd2len 0\n");
        let mut sum = 0.0f32;
        for fig in figs {
            let pts: Vec<(f32, f32)> = fig.iter().map(|&(x, y, _)| (x, y)).collect();
            let closed = fig[0].2;
            for i in 0..if closed { pts.len() } else { pts.len() - 1 } {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                sum += (dx * dx + dy * dy).sqrt();
            }
        }
        want.push(format!("len 00000000 {}", bits(sum)));
    }
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("area ") || l.starts_with("len ")).collect();
    assert_eq!(got, want);
}

/// FillContainsPoint on rectangles and line paths uses strict distance < tolerance first, treats
/// tolerance 0 as 0.25, and then applies winding-vs-alternate membership.
#[test]
fn fill_contains_tolerance_and_fill_modes_on_finite_lattices() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let mut text = String::new();
    let mut want = Vec::new();
    let rect = [1.0f32, 1.0, 3.0, 3.0];
    let dist_rect = |x: f32, y: f32| {
        let cx = x.max(rect[0]).min(rect[2]);
        let cy = y.max(rect[1]).min(rect[3]);
        if (rect[0]..=rect[2]).contains(&x) && (rect[1]..=rect[3]).contains(&y) {
            (x - rect[0]).min(rect[2] - x).min((y - rect[1]).min(rect[3] - y)) as f64
        } else {
            let (dx, dy) = (x - cx, y - cy);
            ((dx * dx + dy * dy) as f64).sqrt()
        }
    };
    for (x, y, tol) in [
        (3.25f32, 2.0, 0.25), (3.2505, 2.0, 0.25), (3.249, 2.0, 0.25),
        (2.0, 2.0, 0.25), (0.0, 2.0, 0.25), (3.25, 2.0, 0.0),
        (3.125, 2.0, 0.125), (3.126, 2.0, 0.125),
    ] {
        text.push_str(&format!("d2rect 0 1 1 3 3\nd2in 0 0x{} 0x{} 0x{}\n", bits(x), bits(y), bits(tol)));
        let effective = if tol == 0.0 { 0.25 } else { tol } as f64;
        let inside_rect = (rect[0]..=rect[2]).contains(&x) && (rect[1]..=rect[3]).contains(&y);
        let yes = (dist_rect(x, y) as f64) < effective || inside_rect;
        want.push(format!("in 00000000 {}", u32::from(yes)));
    }
    // Two same-orientation closed squares overlap. Winding count is 2 in the overlap: winding
    // mode contains it, alternate mode does not. Far outside both is false in either mode.
    for mode in ["wind", "alt"] {
        for (x, y) in [(1.5f32, 1.5), (2.5, 2.5), (0.25, 0.25)] {
            text.push_str(&format!(
                "d2path 0 {mode} m 0 0 3 0 3 3 0 3 z m 1 1 4 1 4 4 1 4 z\nd2in 0 0x{} 0x{} 0.01\n",
                bits(x), bits(y)
            ));
            let inside_first = (0.0..=3.0).contains(&x) && (0.0..=3.0).contains(&y);
            let inside_second = (1.0..=4.0).contains(&x) && (1.0..=4.0).contains(&y);
            let winding = i32::from(inside_first) + i32::from(inside_second);
            let yes = if mode == "wind" { winding != 0 } else { winding % 2 != 0 };
            want.push(format!("in 00000000 {}", u32::from(yes)));
        }
    }
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("in ")).collect();
    assert_eq!(got, want);
}

/// Ellipse and rounded-rectangle local bounds use absolute radii/normalized rectangles, and a
/// rectangle through a finite affine transform is the min/max of its transformed corners. A
/// transformed geometry carries its transform.
#[test]
fn curved_and_transformed_bounds_follow_corner_extrema_on_finite_lattices() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let line = |b: [f32; 4]| format!("bounds 00000000 {} {} {} {}", bits(b[0]), bits(b[1]), bits(b[2]), bits(b[3]));
    let mut text = String::new();
    let mut want = Vec::new();
    for (cx, cy, rx, ry) in [(2.0f32, 3.0, 1.0, 0.5), (-1.0, 2.0, -2.0, 1.5), (0.0, 0.0, 0.0, -1.0)] {
        text.push_str(&format!("d2ell 0 {cx} {cy} {rx} {ry}\nd2bounds 0\n"));
        let (arx, ary) = (rx.abs(), ry.abs());
        want.push(line([cx - arx, cy - ary, cx + arx, cy + ary]));
    }
    for (l, t, r, b) in [(0.0f32, 1.0f32, 4.0f32, 3.0f32), (4.0f32, 3.0f32, 0.0f32, 1.0f32)] {
        text.push_str(&format!("d2rrect 0 {l} {t} {r} {b} 99 -2\nd2bounds 0\n"));
        want.push(line([l.min(r), t.min(b), l.max(r), t.max(b)]));
    }
    let apply = |m: [f32; 6], x: f32, y: f32| (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5]);
    for m in [[2.0f32, 0.0, 0.0, 3.0, 1.0, -1.0], [0.0, 1.0, -1.0, 0.0, 2.0, 3.0], [1.0, 0.5, -0.25, 1.0, 1.0, 2.0]] {
        let (l, t, r, b) = (1.0f32, 2.0, 4.0, 5.0);
        text.push_str(&format!("d2rect 0 {l} {t} {r} {b}\nd2bounds 0 {} {} {} {} {} {}\n", m[0], m[1], m[2], m[3], m[4], m[5]));
        let pts = [(l, t), (r, t), (l, b), (r, b)].map(|(x, y)| apply(m, x, y));
        let minx = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let miny = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let maxx = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let maxy = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        want.push(line([minx, miny, maxx, maxy]));
        text.push_str(&format!("d2xf 1 0 {} {} {} {} {} {}\nd2bounds 1\n", m[0], m[1], m[2], m[3], m[4], m[5]));
        want.push(line([minx, miny, maxx, maxy]));
    }
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("bounds ")).collect();
    assert_eq!(got, want);
}


/// Curved primitive bounds through axis-mixing transforms follow the measured CBounds
/// algorithm: transform every figure point in f32, then solve each cubic coordinate's
/// derivative zero in f64 and evaluate the extremum in f32. This reference is written
/// directly from the clause and checked bit-for-bit over ellipse/rounded-rectangle,
/// radius-clamping, attached-transform and nonfinite-transform cases.
#[test]
fn curved_transformed_bounds_follow_cubic_extrema_bit_exactly() {
    type P = (f32, f32);
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let apply = |m: [f32; 6], (x, y): P| (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5]);
    let mul = |a: [f32; 6], b: [f32; 6]| [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ];
    let rrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        const IN: f64 = 0.44771525016920655;
        let half_x = 0.5 * (r - l);
        let half_y = 0.5 * (b - t);
        let rx = if half_x < rx { half_x } else { rx };
        let ry = if half_y < ry { half_y } else { ry };
        let kx = (f64::from(rx) * IN) as f32;
        let ky = (f64::from(ry) * IN) as f32;
        [
            (l, t + ry), (l, t + ky), (l + kx, t), (l + rx, t),
            (r - rx, t), (r - kx, t), (r, t + ky), (r, t + ry),
            (r, b - ry), (r, b - ky), (r - kx, b), (r - rx, b),
            (l + rx, b), (l + kx, b), (l, b - ky), (l, b - ry),
        ]
    };
    let ellipse_points = |cx: f32, cy: f32, rx: f32, ry: f32| {
        let (rx, ry) = (rx.abs(), ry.abs());
        let (l, r, t, b) = (cx - rx, cx + rx, cy - ry, cy + ry);
        rrect_points(l, t, r, b, rx, ry)
    };
    let ordered_rrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        let (l, r) = if r < l { (r, l) } else { (l, r) };
        let (t, b) = if b < t { (b, t) } else { (t, b) };
        rrect_points(l, t, r, b, rx.abs(), ry.abs())
    };
    let zeros = |a: f32, b: f32, c: f32, d: f32| {
        if (b - a) * (d - b) >= 0.0 && (c - a) * (d - c) >= 0.0 {
            return Vec::new();
        }
        let (a, b, c) = (b - a, c - b, d - c);
        let fuzz = b.abs() * f32::from_bits(0x358637bd);
        if fuzz > a.abs() && fuzz > c.abs() {
            return Vec::new();
        }
        let roots = |a: f32, b: f32, c: f32| {
            let (a, b, c) = (f64::from(a), f64::from(b), f64::from(c));
            let d = b * b - a * c;
            if !(d > 0.0) {
                return Vec::new();
            }
            let d = d.sqrt();
            [(-b - d) / a, (-b + d) / a].into_iter().map(|v| v as f32).filter(|&r| r > 0.0).collect::<Vec<_>>()
        };
        if a.abs() > c.abs() {
            roots(a, b, c).into_iter().map(|r| 1.0 / (1.0 + r)).collect()
        } else {
            roots(c, b, a).into_iter().map(|r| r / (1.0 + r)).collect()
        }
    };
    let cubic_at = |a: f32, b: f32, c: f32, d: f32, t: f32| {
        let (t2, s) = (t * t, 1.0 - t);
        let s2 = s * s;
        a * s * s2 + 3.0 * b * t * s2 + 3.0 * c * t2 * s + d * t * t2
    };
    let curved_bounds = |p: [P; 16], m: [f32; 6]| {
        let tp = |p: P| apply(m, p);
        let all_points = p;
        if all_points.into_iter().map(tp).any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            return [f32::from_bits(!0); 4];
        }
        let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        let mut nan = false;
        let upd = |b: &mut [f32; 4], q: P| {
            if q.0 < b[0] { b[0] = q.0 }
            if q.0 > b[2] { b[2] = q.0 }
            if q.1 < b[1] { b[1] = q.1 }
            if q.1 > b[3] { b[3] = q.1 }
        };
        let mut cur = tp(p[0]);
        upd(&mut b, cur);
        for k in 0..4 {
            let (q1, q2, q3) = (tp(p[4 * k + 1]), tp(p[4 * k + 2]), tp(p[4 * k + 3]));
            nan |= q1.0.is_nan() || q1.1.is_nan() || q2.0.is_nan() || q2.1.is_nan();
            for t in zeros(cur.0, q1.0, q2.0, q3.0) {
                let x = cubic_at(cur.0, q1.0, q2.0, q3.0, t);
                if x < b[0] { b[0] = x } else if x > b[2] { b[2] = x }
                nan |= x.is_nan();
            }
            for t in zeros(cur.1, q1.1, q2.1, q3.1) {
                let y = cubic_at(cur.1, q1.1, q2.1, q3.1, t);
                if y < b[1] { b[1] = y } else if y > b[3] { b[3] = y }
                nan |= y.is_nan();
            }
            cur = q3;
            upd(&mut b, cur);
            if k < 3 {
                cur = tp(p[4 * k + 4]);
                upd(&mut b, cur);
            }
        }
        if nan { [f32::from_bits(!0); 4] } else { b }
    };
    let line = |b: [f32; 4]| format!("bounds 00000000 {} {} {} {}", bits(b[0]), bits(b[1]), bits(b[2]), bits(b[3]));
    let mats = [
        [1.0f32, 0.5, -0.25, 1.0, 1.0, 2.0],
        [0.6, 0.8, -0.8, 0.6, -2.0, 0.25],
        [1.5, -0.25, 0.75, 0.5, 0.0, -1.0],
    ];
    let ellipses = [(2.0f32, 3.0, 1.0, 0.5), (-1.0, 0.5, -2.0, 1.5), (0.0, 0.0, 0.25, 2.0)];
    let rrects = [(0.0f32, 1.0, 4.0, 5.0, 1.0, 0.5), (4.0, 5.0, 0.0, 1.0, -99.0, 2.0), (-1.0, -1.0, 2.0, 3.0, 0.0, 1.25)];
    let mut text = String::new();
    let mut want = Vec::new();
    for m in mats {
        for e in ellipses {
            text.push_str(&format!("d2ell 0 {} {} {} {}\nd2bounds 0 {} {} {} {} {} {}\n", e.0, e.1, e.2, e.3, m[0], m[1], m[2], m[3], m[4], m[5]));
            want.push(line(curved_bounds(ellipse_points(e.0, e.1, e.2, e.3), m)));
        }
        for r in rrects {
            text.push_str(&format!("d2rrect 0 {} {} {} {} {} {}\nd2bounds 0 {} {} {} {} {} {}\n", r.0, r.1, r.2, r.3, r.4, r.5, m[0], m[1], m[2], m[3], m[4], m[5]));
            want.push(line(curved_bounds(ordered_rrect_points(r.0, r.1, r.2, r.3, r.4, r.5), m)));
        }
    }
    let rectangle_xf_bounds = |r: (f32, f32, f32, f32), m: [f32; 6]| {
        let (l, t, rr, b) = r;
        let (l, rr) = if rr < l { (rr, l) } else { (l, rr) };
        let (t, b) = if b < t { (b, t) } else { (t, b) };
        let pts = [(l, t), (rr, t), (l, b), (rr, b)].map(|p| apply(m, p));
        let axis = |v: [f32; 4]| {
            let mut min = v[0];
            let mut max = v[0];
            for x in v[1..].iter().copied() {
                if x < min { min = x }
                if x > max { max = x }
            }
            [min, max]
        };
        let [l, rr] = axis(pts.map(|p| p.0));
        let [t, b] = axis(pts.map(|p| p.1));
        [l, t, rr, b]
    };
    for m in [[2.0f32, 0.0, 0.0, 3.0, 1.0, -1.0], [0.0, 1.0, -1.0, 0.0, 2.0, 3.0]] {
        for r in rrects {
            text.push_str(&format!("d2rrect 0 {} {} {} {} {} {}
d2bounds 0 {} {} {} {} {} {}
", r.0, r.1, r.2, r.3, r.4, r.5, m[0], m[1], m[2], m[3], m[4], m[5]));
            want.push(line(rectangle_xf_bounds((r.0, r.1, r.2, r.3), m)));
        }
    }
    let stored = [0.5f32, 0.25, -0.5, 1.0, 2.0, -1.0];
    let world = [1.0f32, -0.5, 0.75, 0.5, -1.0, 3.0];
    let e = ellipses[0];
    text.push_str(&format!("d2ell 0 {} {} {} {}\nd2xf 1 0 {} {} {} {} {} {}\nd2bounds 1\n", e.0, e.1, e.2, e.3, stored[0], stored[1], stored[2], stored[3], stored[4], stored[5]));
    want.push(line(curved_bounds(ellipse_points(e.0, e.1, e.2, e.3), stored)));
    text.push_str(&format!("d2bounds 1 {} {} {} {} {} {}\n", world[0], world[1], world[2], world[3], world[4], world[5]));
    want.push(line(curved_bounds(ellipse_points(e.0, e.1, e.2, e.3), mul(stored, world))));
    text.push_str(&format!("d2xf 2 0 1e999 0.5 -0.25 1 0 0\nd2bounds 2\n"));
    want.push(line([f32::from_bits(!0); 4]));
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("bounds ")).collect();
    assert_eq!(got, want);
}


/// FillContainsPoint of an ellipse or rounded rectangle is exactly FillContainsPoint of the
/// measured sixteen-point cubic figure, flattened as a path. Compare the primitive and an
/// independently written cubic path over dense inside/outside/tolerance lattices, including
/// points at the measured flattened outline's containment boundary across the tolerance lattice.
#[test]
fn curved_fill_contains_matches_the_cubic_figure_exactly() {
    type P = (f32, f32);
    let rrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        const IN: f64 = 0.44771525016920655;
        let half_x = 0.5 * (r - l);
        let half_y = 0.5 * (b - t);
        let rx = if half_x < rx { half_x } else { rx };
        let ry = if half_y < ry { half_y } else { ry };
        let kx = (f64::from(rx) * IN) as f32;
        let ky = (f64::from(ry) * IN) as f32;
        [
            (l, t + ry), (l, t + ky), (l + kx, t), (l + rx, t),
            (r - rx, t), (r - kx, t), (r, t + ky), (r, t + ry),
            (r, b - ry), (r, b - ky), (r - kx, b), (r - rx, b),
            (l + rx, b), (l + kx, b), (l, b - ky), (l, b - ry),
        ]
    };
    let ellipse_points = |cx: f32, cy: f32, rx: f32, ry: f32| {
        let (rx, ry) = (rx.abs(), ry.abs());
        rrect_points(cx - rx, cy - ry, cx + rx, cy + ry, rx, ry)
    };
    let ordered_rrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        let (l, r) = if r < l { (r, l) } else { (l, r) };
        let (t, b) = if b < t { (b, t) } else { (t, b) };
        rrect_points(l, t, r, b, rx.abs(), ry.abs())
    };
    let cubic_figure = |p: [P; 16]| {
        let mut out = format!(" m {} {}", p[0].0, p[0].1);
        for k in 0..4 {
            out.push_str(&format!(" c {} {} {} {} {} {}", p[4 * k + 1].0, p[4 * k + 1].1, p[4 * k + 2].0, p[4 * k + 2].1, p[4 * k + 3].0, p[4 * k + 3].1));
            if k < 3 {
                out.push_str(&format!(" {} {}", p[4 * k + 4].0, p[4 * k + 4].1));
            }
        }
        out.push_str(" z");
        out
    };
    let cases: Vec<(String, [P; 16], (f32, f32, f32, f32))> = vec![
        ("d2ell 0 2 3 1 0.5".into(), ellipse_points(2.0, 3.0, 1.0, 0.5), (1.0, 2.5, 3.0, 3.5)),
        ("d2ell 0 -1 0.5 -2 1.5".into(), ellipse_points(-1.0, 0.5, -2.0, 1.5), (-3.0, -1.0, 1.0, 2.0)),
        ("d2rrect 0 0 1 4 5 1 0.5".into(), ordered_rrect_points(0.0, 1.0, 4.0, 5.0, 1.0, 0.5), (0.0, 1.0, 4.0, 5.0)),
        ("d2rrect 0 4 5 0 1 -99 2".into(), ordered_rrect_points(4.0, 5.0, 0.0, 1.0, -99.0, 2.0), (0.0, 1.0, 4.0, 5.0)),
        ("d2rrect 0 -1 -1 2 3 0 1.25".into(), ordered_rrect_points(-1.0, -1.0, 2.0, 3.0, 0.0, 1.25), (-1.0, -1.0, 2.0, 3.0)),
    ];
    for (create, points, (l, t, r, b)) in cases {
        let figure = cubic_figure(points);
        let mut text = format!("{create}\nd2path 1 alt{figure}\n");
        let mut probes = Vec::new();
        for ix in 0..=10 {
            for iy in 0..=10 {
                let x = (l - 0.625) + ((r - l) + 1.25) * (ix as f32 / 10.0);
                let y = (t - 0.625) + ((b - t) + 1.25) * (iy as f32 / 10.0);
                probes.push((x, y));
            }
        }
        probes.extend([(l, t), (r, t), (l, b), (r, b), ((l + r) * 0.5, (t + b) * 0.5), (l - 0.25, (t + b) * 0.5), (r + 0.25, (t + b) * 0.5)]);
        for tol in [0.0f32, 0.125, 0.25, 0.5] {
            for &(x, y) in &probes {
                text.push_str(&format!("d2in 0 {x} {y} {tol}\nd2in 1 {x} {y} {tol}\n"));
            }
        }
        let got: Vec<u32> = run(&text).into_iter().filter_map(|line| line.strip_prefix("in 00000000 ").and_then(|v| v.parse().ok())).collect();
        assert_eq!(got.len() % 2, 0);
        let mut yes = 0;
        let mut no = 0;
        for pair in got.chunks_exact(2) {
            assert_eq!(pair[0], pair[1], "{create}");
            if pair[0] != 0 { yes += 1 } else { no += 1 }
        }
        assert!(yes > 100 && no > 100, "{create}: yes {yes} no {no}");
    }
}


/// ComputeLength of an ellipse or rounded rectangle is ComputeLength of the same independently
/// written sixteen-point cubic figure. Compare bit-exact lengths across shapes whose radii are
/// normal, negative, reversed, clamped and zero, at tolerances that change the flattening.
#[test]
fn curved_lengths_match_the_cubic_figure_bit_exactly() {
    type P = (f32, f32);
    let rrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        const IN: f64 = 0.44771525016920655;
        let half_x = 0.5 * (r - l);
        let half_y = 0.5 * (b - t);
        let rx = if half_x < rx { half_x } else { rx };
        let ry = if half_y < ry { half_y } else { ry };
        let kx = (f64::from(rx) * IN) as f32;
        let ky = (f64::from(ry) * IN) as f32;
        [
            (l, t + ry), (l, t + ky), (l + kx, t), (l + rx, t),
            (r - rx, t), (r - kx, t), (r, t + ky), (r, t + ry),
            (r, b - ry), (r, b - ky), (r - kx, b), (r - rx, b),
            (l + rx, b), (l + kx, b), (l, b - ky), (l, b - ry),
        ]
    };
    let ellipse_points = |cx: f32, cy: f32, rx: f32, ry: f32| {
        let (rx, ry) = (rx.abs(), ry.abs());
        rrect_points(cx - rx, cy - ry, cx + rx, cy + ry, rx, ry)
    };
    let ordered_rrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        let (l, r) = if r < l { (r, l) } else { (l, r) };
        let (t, b) = if b < t { (b, t) } else { (t, b) };
        rrect_points(l, t, r, b, rx.abs(), ry.abs())
    };
    let cubic_figure = |p: [P; 16]| {
        let mut out = format!(" m {} {}", p[0].0, p[0].1);
        for k in 0..4 {
            out.push_str(&format!(" c {} {} {} {} {} {}", p[4 * k + 1].0, p[4 * k + 1].1, p[4 * k + 2].0, p[4 * k + 2].1, p[4 * k + 3].0, p[4 * k + 3].1));
            if k < 3 {
                out.push_str(&format!(" {} {}", p[4 * k + 4].0, p[4 * k + 4].1));
            }
        }
        out.push_str(" z");
        out
    };
    let cases: Vec<(String, [P; 16])> = vec![
        ("d2ell 0 2 3 1 0.5".into(), ellipse_points(2.0, 3.0, 1.0, 0.5)),
        ("d2ell 0 -1 0.5 -2 1.5".into(), ellipse_points(-1.0, 0.5, -2.0, 1.5)),
        ("d2rrect 0 0 1 4 5 1 0.5".into(), ordered_rrect_points(0.0, 1.0, 4.0, 5.0, 1.0, 0.5)),
        ("d2rrect 0 4 5 0 1 -99 2".into(), ordered_rrect_points(4.0, 5.0, 0.0, 1.0, -99.0, 2.0)),
        ("d2rrect 0 -1 -1 2 3 0 1.25".into(), ordered_rrect_points(-1.0, -1.0, 2.0, 3.0, 0.0, 1.25)),
    ];
    for (create, points) in cases {
        let mut text = format!("{create}\nd2path 1 alt{}\n", cubic_figure(points));
        for tol in [0.0f32, 0.03125, 0.125, 0.25, 0.5, 2.0] {
            text.push_str(&format!("d2len 0 {tol}\nd2len 1 {tol}\n"));
        }
        let got: Vec<String> = run(&text).into_iter().filter(|line| line.starts_with("len ")).collect();
        assert_eq!(got.len(), 12);
        for pair in got.chunks_exact(2) {
            assert_eq!(pair[0], pair[1], "{create}");
        }
        assert!(got.iter().any(|line| line.starts_with("len 00000000 ")), "{create}: {got:?}");
    }
}



/// Round widening uses its compact-shape special case rather than the general widener. This
/// independently rebuilds the grown outer rounded rectangle, the optional shrunken rounded or
/// sharp inner rectangle, the one-time FORCE_ROUND_LINE_JOIN flag, f32 half-width arithmetic,
/// radius clamping, positive-zero degenerate tops, and point-by-point world transforms; every
/// emitted sink word is compared bit-exactly.
#[test]
fn round_widening_special_case_sink_is_bit_exact() {
    type P = (f32, f32);
    let hx = |v: f32| format!("{:08x}", v.to_bits());
    let rrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        const IN: f64 = 0.44771525016920655;
        let half_x = 0.5 * (r - l);
        let half_y = 0.5 * (b - t);
        let rx = if half_x < rx { half_x } else { rx };
        let ry = if half_y < ry { half_y } else { ry };
        let kx = (f64::from(rx) * IN) as f32;
        let ky = (f64::from(ry) * IN) as f32;
        [
            (l, t + ry), (l, t + ky), (l + kx, t), (l + rx, t),
            (r - rx, t), (r - kx, t), (r, t + ky), (r, t + ry),
            (r, b - ry), (r, b - ky), (r - kx, b), (r - rx, b),
            (l + rx, b), (l + kx, b), (l, b - ky), (l, b - ry),
        ]
    };
    let apply = |m: [f32; 6], (x, y): P| ((x * m[0] + y * m[2]) + m[4], (x * m[1] + y * m[3]) + m[5]);
    let rounded_text = |p: [P; 16], m: Option<[f32; 6]>| {
        let pt = |p: P| m.map_or(p, |m| apply(m, p));
        let c = |a: P, b: P, c: P| format!(" C {} {} {} {} {} {}", hx(pt(a).0), hx(pt(a).1), hx(pt(b).0), hx(pt(b).1), hx(pt(c).0), hx(pt(c).1));
        let l = |p: P| format!(" L {} {}", hx(pt(p).0), hx(pt(p).1));
        format!(" B {} {} 0{}{}{}{}{}{}{} E 1", hx(pt(p[0]).0), hx(pt(p[0]).1),
            c(p[1], p[2], p[3]), l(p[4]), c(p[5], p[6], p[7]), l(p[8]), c(p[9], p[10], p[11]), l(p[12]), c(p[13], p[14], p[15]))
    };
    let reference = |kind: &str, v: [f32; 6], width: f32, m: Option<[f32; 6]>| {
        let (l, t, r, b, rx, ry) = if kind == "ell" {
            let (rx, ry) = (v[2].abs(), v[3].abs());
            (v[0] - rx, v[1] - ry, v[0] + rx, v[1] + ry, rx, ry)
        } else {
            let (l, r) = if v[2] < v[0] { (v[2], v[0]) } else { (v[0], v[2]) };
            let (t, b) = if v[3] < v[1] { (v[3], v[1]) } else { (v[1], v[3]) };
            (l, t, r, b, (0.5 * (r - l)).min(v[4].abs()), (0.5 * (b - t)).min(v[5].abs()))
        };
        assert_eq!(rx, ry, "test case is outside the round special case");
        let aw = width.abs();
        let hw = aw * 0.5;
        let radius = hw + rx;
        let top = if radius == 0.0 { (t - hw) + 0.0 } else { t - hw };
        let mut text = String::from("widen F 0");
        let outer = rrect_points(l - hw, top, r + hw, b + hw, radius, radius);
        text += &rounded_text(outer, m);
        // The one round-join flag follows the first figure's BeginFigure.
        let at = text.find(" C").unwrap();
        text.insert_str(at, " S 2");
        if r - l > aw && b - t > aw {
            let (il, it, ir, ib) = (l + hw, t + hw, r - hw, b - hw);
            if rx > hw {
                text += &rounded_text(rrect_points(il, it, ir, ib, rx - hw, rx - hw), m);
            } else {
                let pt = |p: P| m.map_or(p, |m| apply(m, p));
                text += &format!(" B {} {} 0", hx(pt((il, it)).0), hx(pt((il, it)).1));
                for p in [(ir, it), (ir, ib), (il, ib)] {
                    let q = pt(p);
                    text += &format!(" L {} {}", hx(q.0), hx(q.1));
                }
                text += " E 1";
            }
        }
        text + " hr 00000000"
    };
    let cases = [
        ("ell", [4.0, 4.0, 2.0, 2.0, 0.0, 0.0], 1.0, None),
        ("ell", [4.0, 4.0, -2.0, 2.0, 0.0, 0.0], -1.0, None),
        ("rrect", [2.0, 2.0, 6.0, 6.0, 1.0, 1.0], 1.0, None),
        ("rrect", [2.0, 2.0, 6.0, 6.0, 1.0, 1.0], 2.5, None),
        ("rrect", [2.0, 2.0, 6.0, 6.0, 1.0, 1.0], 4.0, None),
        ("rrect", [2.0, 2.0, 6.0, 6.0, 1.0, 1.0], 0.0, None),
        ("rrect", [2.0, 2.0, 6.0, 6.0, 0.0, 0.0], 1.0, None),
        ("rrect", [6.0, 6.0, 2.0, 2.0, -99.0, 99.0], 1.0, None),
        ("rrect", [2.0, 2.0, 6.0, 6.0, 1.0, 1.0], 1.0, Some([1.5, 0.25, -0.5, 2.0, 1.0, -1.0])),
    ];
    for (kind, v, width, m) in cases {
        let create = if kind == "ell" { format!("d2ell 0 {} {} {} {}", v[0], v[1], v[2], v[3]) } else { format!("d2rrect 0 {} {} {} {} {} {}", v[0], v[1], v[2], v[3], v[4], v[5]) };
        let matrix = m.map_or(String::new(), |m| format!(" {}", m.map(|x| x.to_string()).join(" ")));
        let out = run(&format!("{create}\nd2widen 0 {width}{matrix}\n"));
        assert_eq!(out[1], reference(kind, v, width, m), "{create} width {width} matrix {m:?}");
    }
}

/// Cubic flattening follows the measured forward-differencing recurrence bit-for-bit: initial
/// halving to the tolerance, one emitted point per step, adaptive halving and doubling, the
/// 1/1024 minimum step, and the final endpoint itself. The reference below is written directly
/// in vector form from the clause and checked over curved, straight, cusped and forced-minimum
/// cases at several tolerances.
#[test]
fn cubic_flattening_forward_differences_are_bit_exact() {
    type V = [f32; 2];
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let pt = |p: V| format!("{} {}", bits(p[0]), bits(p[1]));
    let add = |a: V, b: V| [a[0] + b[0], a[1] + b[1]];
    let sub = |a: V, b: V| [a[0] - b[0], a[1] - b[1]];
    let sc = |a: V, k: f32| [a[0] * k, a[1] * k];
    let norm = |a: V| {
        let (x, y) = (a[0].abs(), a[1].abs());
        if x > y { x } else { y }
    };
    let flatten_ref = |b: [V; 4], tolerance: f32| {
        let tol = if tolerance >= 0.0 { tolerance } else { 0.0 } * 6.0;
        let quarter = tol * 0.25;
        let [b0, b1, b2, b3] = b;
        let mut e0 = b0;
        let mut e1 = sub(b3, b0);
        let mut e2 = sc(add(sub(b1, sc(b2, 2.0)), b3), 6.0);
        let mut e3 = sc(add(sub(b0, sc(b1, 2.0)), b2), 6.0);
        let mut steps = 1u32;
        let mut size = 1.0f64;
        const MIN: f64 = 1.0 / 1024.0;
        macro_rules! halve {
            () => {{
                e2 = sc(add(e2, e3), 0.125);
                e1 = sc(sub(e1, e2), 0.5);
                e3 = sc(e3, 0.25);
                steps *= 2;
                size *= 0.5;
            }};
        }
        while (norm(e2) > tol || norm(e3) > tol) && size > MIN {
            halve!();
        }
        let mut out = Vec::new();
        while steps > 1 {
            e0 = add(e0, e1);
            let ptv = e2;
            e1 = add(e1, ptv);
            e2 = sub(add(e2, ptv), e3);
            e3 = ptv;
            out.push(e0);
            steps -= 1;
            if norm(e2) > tol && size > MIN {
                halve!();
            } else {
                while steps % 2 == 0 {
                    let tmp = sub(sc(e2, 2.0), e3);
                    if ![e3[0].abs(), e3[1].abs(), tmp[0].abs(), tmp[1].abs()].into_iter().all(|v| v <= quarter) {
                        break;
                    }
                    e1 = add(sc(e1, 2.0), e2);
                    e3 = sc(e3, 4.0);
                    e2 = sc(tmp, 4.0);
                    steps /= 2;
                    size *= 2.0;
                }
            }
        }
        out.push([b3[0], b3[1]]);
        out
    };
    let mut cases = vec![
        [[0.0, 0.0], [0.0, 0.0], [1.0, 1.0], [1.0, 1.0]],
        [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
        [[-1.0, 0.0], [0.0, 2.0], [2.0, -2.0], [3.0, 0.0]],
        [[0.0, 0.0], [2.0, 0.0], [-1.0, 0.0], [1.0, 0.0]],
        [[0.5, -0.5], [0.5, 0.5], [-0.5, -0.5], [-0.5, 0.5]],
    ];
    for n in 0..16u32 {
        let v = |k: u32| (((n >> k) & 3) as f32 - 1.5) * 0.5;
        cases.push([[v(0), v(2)], [v(4), v(6)], [v(8), v(10)], [v(12), v(14)]]);
    }
    let mut text = String::new();
    let mut want = Vec::new();
    for b in cases {
        let mut command = format!("d2path 0 alt m {} {}", b[0][0], b[0][1]);
        command.push_str(&format!(" c {} {} {} {} {} {}", b[1][0], b[1][1], b[2][0], b[2][1], b[3][0], b[3][1]));
        command.push_str(" o\n");
        text.push_str(&command);
        for tol in [1.0f32, 0.25, 0.03125, 0.0, -1.0] {
            text.push_str(&format!("d2simp 0 lines {tol}\n"));
            let pts = flatten_ref(b, tol);
            let mut body = String::new();
            for (i, p) in pts.iter().enumerate() {
                if i == 1 { body.push_str(" S 2"); }
                body.push_str(&format!(" L {}", pt(*p)));
            }
            if pts.len() > 1 { body.push_str(" S 0"); }
            want.push(format!("simp F 0 B {} 0{body} E 0 hr 00000000", pt(b[0])));
        }
    }
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("simp ")).collect();
    assert_eq!(got, want);
}

/// Stroke-style creation preserves arbitrary numeric values bit for bit, validates custom dash
/// presence exactly, and expands every predefined dash style to its measured pattern.
#[test]
fn stroke_values_dash_validation_and_patterns_are_exhaustive() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let nums = [0.0f32, -1.0, 0.5, f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    let mut text = String::new();
    let mut want = Vec::new();
    for &miter in &nums {
        for &offset in &nums {
            text.push_str(&format!("d2stroke 0 0 0 0 0x{} 0 0x{}\n", bits(miter), bits(offset)));
            want.push(format!("stroke = 0 0 0 0 {} 0 {} 0", bits(miter), bits(offset)));
        }
    }
    for (style, pattern) in [
        (1, vec![2.0f32, 2.0]),
        (2, vec![0.0, 2.0]),
        (3, vec![2.0, 2.0, 0.0, 2.0]),
        (4, vec![2.0, 2.0, 0.0, 2.0, 0.0, 2.0]),
    ] {
        for cap in 0..4 {
            text.push_str(&format!("d2stroke {cap} {cap} {cap} 0 10 {style} 0\n"));
            let hexes: Vec<String> = pattern.iter().map(|v| bits(*v)).collect();
            want.push(format!("stroke = {cap} {cap} {cap} 0 {} {style} {} {} {}", bits(10.0), bits(0.0), pattern.len(), hexes.join(" ")));
        }
    }
    for (style, dashes, ok) in [(0, "", true), (0, " 1", false), (5, "", false), (5, " 1 2", true)] {
        text.push_str(&format!("d2stroke 0 0 0 0 10 {style} 0{dashes}\n"));
        if ok {
            let pattern: Vec<f32> = if style == 5 { vec![1.0, 2.0] } else { vec![] };
            let hexes: Vec<String> = pattern.iter().map(|v| bits(*v)).collect();
            want.push(format!("stroke = 0 0 0 0 {} {style} {} {}{}", bits(10.0), bits(0.0), pattern.len(), if pattern.is_empty() { "".into() } else { format!(" {}", hexes.join(" ")) }));
        } else {
            want.push("stroke hr 80070057".into());
        }
    }
    assert_eq!(run(&text), want);
}

/// The geometry sink reports wrong-state errors at Close, keeps a successfully closed geometry
/// usable after a second Close, and accepts SetFillMode after a figure without changing counts.
#[test]
fn sink_error_and_fill_mode_transitions_follow_the_state_machine() {
    let cases = [
        ("open close close", "sink open 00000000 close 00000000 close 88990001"),
        ("open close close count", "sink open 00000000 close 00000000 close 88990001 count 00000000 0 00000000 0"),
        ("open begin 0 0 begin 1 1 close", "sink open 00000000 close 88990001"),
        ("open line 0 0 close", "sink open 00000000 close 88990001"),
        ("open begin 0 0 close", "sink open 00000000 close 88990001"),
        ("open begin 0 0 line 1 1 end fill alt close count", "sink open 00000000 close 00000000 count 00000000 1 00000000 2"),
        ("open begin 0 0 line 1 1 end fill wind close count", "sink open 00000000 close 00000000 count 00000000 1 00000000 2"),
    ];
    for (seq, want) in cases {
        assert_eq!(run(&format!("d2sink {seq}\n")), [want], "{seq}");
    }
}

/// Solid-brush opacity is clamped and multiplied into alpha before premultiplication; a
/// successful EndDraw exposes exactly those bytes through the WIC bitmap.
#[test]
fn opacity_premultiplication_and_readback_are_exhaustive_on_byte_lattices() {
    let rounded = |v: f32| v.round_ties_even() as u8;
    let premul = |c: [i64; 4], o: f32| {
        let a = c[3] as f32 / 255.0 * o.clamp(0.0, 1.0);
        let ch = |v: i64| rounded((v as f32 / 255.0) * a * 255.0);
        [ch(c[2]), ch(c[1]), ch(c[0]), rounded(a * 255.0)]
    };
    for (c, o) in [
        ([255i64, 0, 0, 255], 0.5f32),
        ([200, 100, 50, 128], 0.5),
        ([1, 2, 3, 1], 1.0),
        ([255, 255, 255, 255], 1.5),
        ([255, 255, 255, 255], -0.5),
        ([217, 53, 119, 217], 0.25),
    ] {
        let out = run(&format!("d2target 1 1\nd2fillo 0 0 1 1 {} {} {} {} {o}\nd2read\n", c[0], c[1], c[2], c[3]));
        assert!(out.iter().any(|l| l == "end 00000000"), "{out:?}");
        let row = out.iter().skip_while(|l| !l.starts_with("px ")).nth(1).expect("pixel row");
        let want = premul(c, o).iter().map(|v| format!("{v:02x}")).collect::<String>();
        assert_eq!(row, &want, "{c:?} {o}: {out:?}");
    }
}

/// Antialiased axis-aligned clip compositing is exact. The unrounded product and the byte lerp
/// are checked over every byte triple and coverage byte; coverage quantization is checked on the
/// complete exact 1/1024 lattice, including both tie-up steps. An independent strip/corner
/// reference then reproduces full-frame clip/fill/pop results over a fractional rectangle
/// lattice, nested clips with shared edges, and collapsed clips.
#[test]
fn antialiased_clip_pop_blending_is_exact() {
    for x in 0u8..=255 {
        for f in 0u32..=255 {
            let t = u32::from(x) * f;
            assert_eq!(clip_mul8(x, f), t + (t >> 8), "clip product {x} {f}");
        }
    }
    let mut order_changes = 0usize;
    for before in 0u8..=255 {
        for drawn in 0u8..=255 {
            for o in 0u32..=255 {
                let raw = |x: u8, f: u32| {
                    let t = u32::from(x) * f;
                    t + (t >> 8)
                };
                let want = ((raw(before, o) + raw(drawn, 255 - o) + 128) >> 8).min(255) as u8;
                assert_eq!(clip_blend_channel(before, drawn, o), want, "clip channel {before} {drawn} {o}");
                if o < 255 {
                    let forward = clip_blend_channel(before, clip_blend_channel(before, drawn, o), o + 1);
                    let backward = clip_blend_channel(before, clip_blend_channel(before, drawn, o + 1), o);
                    order_changes += usize::from(forward != backward);
                }
            }
        }
    }
    assert!(order_changes > 1000, "ordered corner blends barely differ: {order_changes}");

    // The exact binary lattice n/1024 reaches every 1/256 step and every tie in both rounding
    // stages. Because o256 is integral there, the second rounding is integer arithmetic exactly.
    for n in 0..=1024u32 {
        let v = n as f32 / 1024.0;
        let o256 = (n + 2) / 4;
        let want = ((o256 * 255 + 128) / 256).min(255);
        assert_eq!(clip_coverage_byte(v), want, "coverage lattice {n}");
    }
    assert_eq!(clip_coverage_byte(0.0), 0);
    assert_eq!(clip_coverage_byte(1.0), 255);

    #[derive(Clone)]
    struct SavedClip {
        r: [f32; 4],
        per: bool,
        before: Vec<[u8; 4]>,
    }
    let collapsed = |r: [f32; 4]| r[0] >= r[2] || r[1] >= r[3];
    let surface = |r: [f32; 4], per: bool| {
        let b = r.map(f64::from);
        if !per {
            return b.map(|v| (v - 0.5).ceil() as i64);
        }
        let b = if collapsed(r) { [b[0], b[1], b[0], b[1]] } else { b };
        [b[0].floor() as i64, b[1].floor() as i64, b[2].ceil() as i64, b[3].ceil() as i64]
    };
    let intersect = |a: [i64; 4], b: [i64; 4]| [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    let strips = |pixel: i64, lo: f32, hi: f32, skip: [bool; 2]| {
        let pixel = pixel as f32;
        let lo_pixel = lo.floor();
        let hi_pixel = hi.ceil();
        let low = if pixel == lo_pixel { lo - lo_pixel } else { 0.0 };
        let high = if pixel == hi_pixel - 1.0 { hi_pixel - hi } else { 0.0 };
        let mut out = Vec::new();
        if low > 0.0 || high == 0.0 {
            out.push(if skip[0] { 0.0 } else { low });
        }
        if high > 0.0 {
            out.push(if skip[1] { 0.0 } else { high });
        }
        out
    };
    let reference = |w: usize, h: usize, bg: [u8; 4], drawn: [u8; 4], rects: &[([f32; 4], bool)], fills: &[bool]| {
        let mut px = vec![bg; w * h];
        let mut stack: Vec<SavedClip> = Vec::new();
        for (i, &(r, per)) in rects.iter().enumerate() {
            stack.push(SavedClip { r, per, before: px.clone() });
            let mut inside = [0, 0, w as i64, h as i64];
            for clip in &stack {
                inside = intersect(inside, surface(clip.r, clip.per));
            }
            if fills[i] {
                for y in inside[1].max(0)..inside[3].min(h as i64) {
                    for x in inside[0].max(0)..inside[2].min(w as i64) {
                        px[y as usize * w + x as usize] = drawn;
                    }
                }
            }
        }
        while let Some(clip) = stack.pop() {
            if !clip.per || collapsed(clip.r) {
                continue;
            }
            let skip: [bool; 4] = std::array::from_fn(|s| stack.last().is_some_and(|p| p.per && p.r[s] == clip.r[s]));
            let l = clip.r[0].max(0.0);
            let t = clip.r[1].max(0.0);
            let r = clip.r[2].min(w as f32);
            let b = clip.r[3].min(h as f32);
            let [x0, y0, x1, y1] = surface(clip.r, clip.per);
            for y in 0..h as i64 {
                for x in 0..w as i64 {
                    if x < x0 || x >= x1 || y < y0 || y >= y1 {
                        continue;
                    }
                    let horizontal = strips(x, l, r, [skip[0], skip[2]]);
                    let vertical = strips(y, t, b, [skip[1], skip[3]]);
                    let at = y as usize * w + x as usize;
                    for by in &vertical {
                        for bx in &horizontal {
                            let coverage = 1.0 - (1.0 - bx) * (1.0 - by);
                            let o = clip_coverage_byte(coverage);
                            let source = px[at];
                            let before = clip.before[at];
                            px[at] = std::array::from_fn(|c| clip_blend_channel(before[c], source[c], o));
                        }
                    }
                }
            }
        }
        px.chunks(w).map(|row| row.iter().flat_map(|p| p.map(|v| format!("{v:02x}"))).collect::<String>()).collect::<Vec<_>>()
    };

    let rows = |out: &[String], h: usize| out.iter().skip_while(|line| !line.starts_with("px ")).skip(1).take(h).cloned().collect::<Vec<_>>();
    let bg = [30u8, 125, 37, 255];
    let drawn = [200u8, 80, 240, 255];
    let all_fills = [true, true];
    let draw = |rects: &[([f32; 4], bool)], fills: &[bool]| {
        let mut text = String::from("d2target 8 6\nd2clear 37 125 30 255\n");
        for (i, &(r, per)) in rects.iter().enumerate() {
            let mode = if per { "per" } else { "aliased" };
            text.push_str(&format!("d2clip {} {} {} {} {mode}\n", r[0], r[1], r[2], r[3]));
            if fills[i] {
                text.push_str("d2fill 0 0 8 6 240 80 200 255\n");
            }
        }
        for _ in rects {
            text.push_str("d2unclip\n");
        }
        text.push_str("d2read\n");
        run(&text)
    };

    // Fractional and integral edges, edges outside the target, thin rectangles whose two edges
    // round into one pixel, and corners in every combination. Each rectangle is an independent
    // push/fill/pop sequence.
    let xs = [-0.5f32, 0.0, 0.25, 0.5, 0.75, 1.25, 3.5, 6.75, 8.5];
    let ys = [-0.25f32, 0.0, 0.5, 1.5, 3.25, 5.5, 6.5];
    let mut rectangles = 0usize;
    for &l in &xs {
        for &r in &xs {
            if l >= r {
                continue;
            }
            for &t in &ys {
                for &b in &ys {
                    if t >= b {
                        continue;
                    }
                    let rect = [([l, t, r, b], true)];
                    let got = rows(&draw(&rect, &all_fills[..rect.len()]), 6);
                    assert_eq!(got, reference(8, 6, bg, drawn, &rect, &all_fills[..rect.len()]), "clip rect {rect:?}");
                    rectangles += 1;
                }
            }
        }
    }
    assert!(rectangles > 500, "clip rectangle lattice too small: {rectangles}");

    // The rectangle is transformed before clipping. With the exact quarter turn
    // (x, y) -> (8 - y, x), [1.25, 0.5]-[6.25, 4.5] becomes the device rectangle below;
    // the later identity transform makes the fill independent of the clip transform.
    let transformed = run(concat!(
        "d2target 8 6\nd2clear 37 125 30 255\n",
        "d2xform 0 1 -1 0 8 0\nd2clip 1.25 0.5 6.25 4.5 per\n",
        "d2xform 1 0 0 1 0 0\nd2fill 0 0 8 6 240 80 200 255\nd2unclip\nd2read\n"
    ));
    let transformed_rect = [([3.5f32, 1.25, 7.5, 6.25], true)];
    assert_eq!(
        rows(&transformed, 6),
        reference(8, 6, bg, drawn, &transformed_rect, &all_fills[..transformed_rect.len()]),
        "transformed clip bounds"
    );

    // Nested per-primitive clips. Sharing an edge makes that side's coverage zero at the inner
    // pop, while its strip still participates in the corner product on the other axis.
    let nested_cases: &[(&str, [[f32; 4]; 2])] = &[
        ("distinct", [[1.25, 0.5, 7.25, 5.25], [2.5, 1.25, 6.5, 4.5]]),
        ("shared-left", [[2.25, 0.5, 7.25, 5.25], [2.25, 1.25, 6.5, 4.5]]),
        ("shared-corner", [[2.25, 1.25, 7.25, 5.25], [2.25, 1.25, 6.5, 4.5]]),
        ("shared-right-bottom", [[1.25, 0.5, 6.5, 4.5], [2.5, 1.25, 6.5, 4.5]]),
    ];
    for (label, rects) in nested_cases {
        let rects = rects.map(|r| (r, true));
        let got = rows(&draw(&rects, &all_fills[..rects.len()]), 6);
        assert_eq!(got, reference(8, 6, bg, drawn, &rects, &all_fills[..rects.len()]), "nested clip {label}");
    }

    // If the parent did not draw, the skipped inner edge is restored exactly once by the
    // parent's own pop. Treating it as an ordinary inner edge restores that strip twice.
    let selective = [([2.25f32, 0.5, 7.25, 5.25], true), ([2.25, 1.25, 6.5, 4.5], true)];
    let selective_fills = [false, true];
    let got = rows(&draw(&selective, &selective_fills), 6);
    assert_eq!(
        got,
        reference(8, 6, bg, drawn, &selective, &selective_fills),
        "shared edge restored by the parent pop"
    );

    // An aliased parent still clips the drawing, but it is not a previous antialiased clip for
    // the shared-edge rule: the inner pop restores its shared side as an ordinary strip.
    let mixed = [([2.25f32, 0.5, 7.25, 5.25], false), ([2.25, 1.25, 6.5, 4.5], true)];
    let got = rows(&draw(&mixed, &all_fills[..mixed.len()]), 6);
    assert_eq!(got, reference(8, 6, bg, drawn, &mixed, &all_fills[..mixed.len()]), "nested clip with an aliased parent");

    // Ordering is observable in integer rounding: at this corner the horizontal strips are
    // 1/8, 1/8 and the vertical strips 1/8, 1/4. Top-to-bottom then left-to-right gives byte 2
    // from black toward 6; the transposed order gives 1.
    let ordering_rect = [([0.125f32, 0.125, 0.875, 0.75], true)];
    let ordering = run(concat!(
        "d2target 8 6\nd2clear 0 0 0 255\n",
        "d2clip 0.125 0.125 0.875 0.75 per\n",
        "d2fill 0 0 8 6 6 6 6 255\nd2unclip\nd2read\n"
    ));
    let want = reference(8, 6, [0, 0, 0, 255], [6, 6, 6, 255], &ordering_rect, &all_fills[..ordering_rect.len()]);
    assert_eq!(rows(&ordering, 6), want, "clip corner ordering");
    assert_eq!(&want[0][..8], "020202ff", "corner order is not observable");

    // A collapsed per-primitive clip keeps one unblended pixel only when both collapsed
    // coordinates are fractional. Integral collapse is empty; after the pop there is no strip.
    for (label, rect, filled) in [
        ("point", [2.25f32, 1.5, 2.25, 1.5], Some((2usize, 1usize))),
        ("integral-x", [2.0, 1.5, 2.0, 1.5], None),
        ("integral-y", [2.25, 1.0, 2.25, 1.0], None),
        ("outside", [9.25, 1.5, 9.25, 1.5], None),
    ] {
        let rects = [(rect, true)];
        let got = rows(&draw(&rects, &all_fills[..rects.len()]), 6);
        let want = reference(8, 6, bg, drawn, &rects, &all_fills[..rects.len()]);
        assert_eq!(got, want, "collapsed clip {label}");
        if let Some((x, y)) = filled {
            assert_eq!(&want[y][x * 8..x * 8 + 8], "c850f0ff", "collapsed pixel {label}");
        }
    }

    // The surviving collapsed pixel must also be inside the parent clip. The inside case leaves
    // one unblended pixel; the outside case leaves only the parent's own drawn interior/strips.
    for (label, rects) in [
        ("inside-parent", [([2.0f32, 1.0, 6.0, 5.0], true), ([3.25, 2.5, 3.25, 2.5], true)]),
        ("outside-parent", [([2.0f32, 1.0, 6.0, 5.0], true), ([1.25, 2.5, 1.25, 2.5], true)]),
    ] {
        let got = rows(&draw(&rects, &all_fills[..rects.len()]), 6);
        assert_eq!(got, reference(8, 6, bg, drawn, &rects, &all_fills[..rects.len()]), "collapsed clip {label}");
    }
}

/// Aliased clips include pixel centers in their left/top edge and exclude the right/bottom edge;
/// a world transform first turns the clip rectangle into the bounds of its transformed corners.
#[test]
fn aliased_clip_pixel_centers_and_transformed_bounds_follow_the_fill_rule() {
    let pixel_rows = |out: &[String]| out.iter().skip_while(|l| !l.starts_with("px ")).skip(1).cloned().collect::<Vec<_>>();
    let red = "0000ffff";
    let zero = "00000000";
    let out = run("d2target 8 2\nd2aa aliased\nd2clip 2.5 0 6.5 2 aliased\nd2fill 0 0 8 2 255 0 0 255\nd2unclip\nd2read\n");
    let row: String = [zero, zero, red, red, red, red, zero, zero].concat();
    assert_eq!(pixel_rows(&out), vec![row.clone(), row], "{out:?}");

    let out = run(concat!(
        "d2target 8 2\nd2aa aliased\nd2xform 2 0 0 2 1 1\n",
        "d2clip 1 0 3 1 aliased\nd2fill -100 -100 100 100 255 0 0 255\nd2unclip\nd2read\n"
    ));
    let empty = zero.repeat(8);
    let row: String = [zero, zero, zero, red, red, red, red, zero].concat();
    assert_eq!(pixel_rows(&out), vec![empty, row], "{out:?}");

    // the fill-rule lattice: clip edges straddling the pixel centers by quarters — a pixel is
    // inside exactly when its center is in [x0, x1) x [y0, y1)
    for x0 in [1.0f32, 1.25, 1.5, 2.5] {
        for w in [1.5f32, 2.25, 3.0] {
            for y0 in [0.0f32, 0.5] {
                let x1 = x0 + w;
                let y1 = y0 + 1.75;
                let out = run(&format!(
                    "d2target 8 3\nd2aa aliased\nd2clip {x0} {y0} {x1} {y1} aliased\nd2fill 0 0 8 3 255 0 0 255\nd2unclip\nd2read\n"
                ));
                let mut want = Vec::new();
                for y in 0..3usize {
                    let mut row = String::new();
                    for x in 0..8usize {
                        let inside = x as f32 + 0.5 >= x0 && (x as f32 + 0.5) < x1
                            && y as f32 + 0.5 >= y0 && (y as f32 + 0.5) < y1;
                        row += if inside { red } else { zero };
                    }
                    want.push(row);
                }
                assert_eq!(pixel_rows(&out), want, "clip {x0} {y0} {x1} {y1}");
            }
        }
    }
}

/// An unbalanced clip constrains its frame, reports D2DERR_PUSH_POP_UNBALANCED at EndDraw, and a
/// pop in the next frame is itself unbalanced; pushing the same layer twice discards the frame
/// with D2DERR_LAYER_ALREADY_IN_USE.
#[test]
fn unbalanced_clips_and_layer_reuse_follow_the_error_state() {
    let pixel_rows = |out: &[String]| out.iter().skip_while(|l| !l.starts_with("px ")).skip(1).cloned().collect::<Vec<_>>();
    let out = run("d2target 8 2\nd2clip 0 0 4 2 aliased\nd2fill 0 0 8 2 255 0 0 255\nd2read\nd2fill 0 0 8 2 0 255 0 255\nd2read\n");
    let ends: Vec<&str> = out.iter().filter(|l| l.starts_with("end ")).map(String::as_str).collect();
    assert_eq!(ends, ["end 88990016", "end 00000000"], "{out:?}");
    let red: String = ["0000ffff".repeat(4), "00000000".repeat(4)].concat();
    let rows = pixel_rows(&out);
    assert_eq!(rows[0], red);
    assert_eq!(rows[1], red);

    let out = run("d2target 4 1\nd2clear 10 200 30 255\nd2layer 0 0 4 1 0.5\nd2layer 0 0 4 1 0.5\nd2read\n");
    assert!(out.iter().any(|l| l == "end 88990013"), "{out:?}");
    assert_eq!(pixel_rows(&out), ["00000000".repeat(4)], "{out:?}");
}

/// Straight-path bounds include every filled point, ignore hollow figures, use the measured
/// empty sentinel when every figure is hollow, and turn any filled NaN point into four all-ones
/// NaNs. Ellipse NaN or infinite radii do the same with or without a transform.
#[test]
fn path_and_nan_bounds_follow_the_sentinel_rules() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let line = |b: [f32; 4]| format!("bounds 00000000 {} {} {} {}", bits(b[0]), bits(b[1]), bits(b[2]), bits(b[3]));
    let mut text = String::new();
    let mut want = Vec::new();
    let pointsets = [
        vec![(0.0f32, 0.0), (2.0, -1.0), (-3.0, 4.0)],
        vec![(-2.0, 5.0), (-2.0, -1.0), (7.0, 0.0)],
    ];
    for pts in pointsets {
        let mut cmd = "d2path 0 wind".to_string();
        for (i, (x, y)) in pts.iter().enumerate() {
            if i == 0 {
                cmd.push_str(&format!(" m {x} {y}"));
            } else {
                cmd.push_str(&format!(" {x} {y}"));
            }
        }
        cmd.push_str(" z\nd2bounds 0\n");
        text.push_str(&cmd);
        let minx = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
        let miny = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let maxx = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
        let maxy = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        want.push(line([minx, miny, maxx, maxy]));
    }
    text.push_str("d2path 0 wind h 100 100 200 200 z\nd2bounds 0\n");
    want.push(line([f32::INFINITY, f32::INFINITY, f32::MAX, f32::MAX]));
    text.push_str("d2path 0 wind m 0 0 1 1 z h -50 -60 -40 -30 z\nd2bounds 0\n");
    want.push(line([0.0, 0.0, 1.0, 1.0]));
    text.push_str("d2path 0 wind m 0 0 0x7fc00000 1 z\nd2bounds 0\n");
    want.push(line([f32::from_bits(!0); 4]));
    for args in ["0 0 0x7fc00000 1", "0 0 1 0x7f800000"] {
        text.push_str(&format!("d2ell 0 {args}\nd2bounds 0\nd2bounds 0 1 0 0 1 0 0\n"));
        want.push(line([f32::from_bits(!0); 4]));
        want.push(line([f32::from_bits(!0); 4]));
    }
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("bounds ")).collect();
    assert_eq!(got, want);
}

/// Ellipse and rounded-rectangle arc construction follows the measured corner table bit for
/// bit, and Simplify serializes rectangles and paths with their fill mode, hollow flag, segment
/// order, and closed flag.
#[test]
fn arcs_and_simplification_tables_match_bit_for_bit() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    let pt = |p: (f32, f32)| format!("{} {}", bits(p.0), bits(p.1));
    let arc_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| {
        const IN: f64 = 0.44771525016920655;
        let half_x = 0.5 * (r - l);
        let half_y = 0.5 * (b - t);
        let rx = if half_x < rx { half_x } else { rx };
        let ry = if half_y < ry { half_y } else { ry };
        let kx = (rx as f64 * IN) as f32;
        let ky = (ry as f64 * IN) as f32;
        [
            (l, t + ry), (l, t + ky), (l + kx, t), (l + rx, t),
            (r - rx, t), (r - kx, t), (r, t + ky), (r, t + ry),
            (r, b - ry), (r, b - ky), (r - kx, b), (r - rx, b),
            (l + rx, b), (l + kx, b), (l, b - ky), (l, b - ry),
        ]
    };
    let arc_simp = |p: [(f32, f32); 16]| {
        let mut o = format!("simp F 0 S 2 B {} 0", pt(p[0]));
        for k in 0..4 {
            o.push_str(&format!(" C {} {} {}", pt(p[4 * k + 1]), pt(p[4 * k + 2]), pt(p[4 * k + 3])));
            if k < 3 {
                o.push_str(&format!(" L {}", pt(p[4 * k + 4])));
            }
        }
        o.push_str(" E 1 hr 00000000");
        o
    };
    let mut text = String::new();
    let mut want = Vec::new();
    for (cx, cy, rx, ry) in [(0.0f32, 0.0, 1.0, 1.0), (2.0, 3.0, -2.0, 0.5), (-1.0, 1.0, 0.25, -4.0)] {
        text.push_str(&format!("d2ell 0 {cx} {cy} {rx} {ry}\nd2simp 0 cubics\n"));
        let (arx, ary) = (rx.abs(), ry.abs());
        let (l, r, t, b) = (cx - arx, cx + arx, cy - ary, cy + ary);
        let half = |lo: f32, hi: f32| if lo > hi { 0.0 } else { (hi - lo) * 0.5 };
        let crx = if arx > half(l, r) { half(l, r) } else { arx };
        let cry = if ary > half(t, b) { half(t, b) } else { ary };
        want.push(arc_simp(arc_points(l, t, r, b, crx, cry)));
    }
    for (l, t, r, b, rx, ry) in [(0.0f32, 1.0f32, 4.0f32, 3.0f32, 0.5f32, 0.25f32), (4.0f32, 3.0f32, 0.0f32, 1.0f32, -99.0f32, 2.0f32)] {
        text.push_str(&format!("d2rrect 0 {l} {t} {r} {b} {rx} {ry}\nd2simp 0 cubics\n"));
        let (nl, nr, nt, nb) = (l.min(r), l.max(r), t.min(b), t.max(b));
        want.push(arc_simp(arc_points(nl, nt, nr, nb, rx.abs(), ry.abs())));
    }
    text.push_str("d2rect 0 4 3 0 1\nd2simp 0 cubics\n");
    want.push(format!("simp F 0 B {} 0 L {} L {} L {} E 1 hr 00000000", pt((0.0, 1.0)), pt((4.0, 1.0)), pt((4.0, 3.0)), pt((0.0, 3.0))));
    text.push_str("d2path 0 wind m 1 2 3 4 z h 5 6 7 8 o\nd2simp 0 cubics\n");
    want.push(format!("simp F 1 B {} 0 L {} E 1 B {} 1 L {} E 0 hr 00000000", pt((1.0, 2.0)), pt((3.0, 4.0)), pt((5.0, 6.0)), pt((7.0, 8.0))));
    let got: Vec<String> = run(&text).into_iter().filter(|l| l.starts_with("simp ")).collect();
    assert_eq!(got, want);
}

/// Nonfinite stroke input is rejected before widening or rasterization: a nonfinite stroke
/// width, filled or hollow path coordinate (including cubic controls), direct primitive bound,
/// ellipse box made nonfinite by finite-but-overflowing construction, attached geometry
/// transform, or render-target transform draws nothing and does not fault the target. Infinite
/// rounded-corner radii are the measured exception: they clamp to the rectangle bounds and draw
/// the same stroke as the finite clamped radii.
#[test]
fn nonfinite_strokes_are_suppressed_and_targets_recover() {
    let unchanged: Vec<String> = (0..4).map(|_| "1ec80aff".repeat(4)).collect();
    let pixels = |out: &[String]| {
        let at = out.iter().position(|l| l.starts_with("px ")).unwrap();
        out[at + 1..at + 5].to_vec()
    };
    let check_noop = |setup: &str, draw: &str| {
        let out = run(&format!(
            "d2target 4 4\nd2aa aliased\nd2clear 10 200 30 255\n{setup}{draw}\nd2read\n"
        ));
        assert_eq!(pixels(&out), unchanged, "{setup}{draw}");
    };

    // Width infinity and NaN suppress strokes of path and curved primitive geometry alike.
    for width in ["0x7f800000", "0xff800000", "0x7fc00000"] {
        check_noop(
            "d2path 0 alt m 0 0 4 0 4 4 z\n",
            &format!("d2drawg 0 {width} 255 0 0 255\n"),
        );
        check_noop("", &format!("d2drawell 2 2 1 1 {width} 255 0 0 255\n"));
    }

    // Nonfinite coordinates in the filled contour, a hollow contour, and a cubic control all
    // suppress the stroke. Hollow figures do not contribute to fills, but they are stroked.
    for path in [
        "d2path 0 alt m 0x7f800000 0 4 0 4 4 z\n",
        "d2path 0 alt m 0 0 4 0 4 4 z h 1 1 0x7fc00000 2 2 2 o\n",
        "d2path 0 alt m 0 0 c 1 0x7f800000 2 2 4 2 z\n",
    ] {
        check_noop(path, "d2drawg 0 1 255 0 0 255\n");
    }

    // Direct ellipse and rounded-rectangle bounds, and NaN rounded radii, are rejected. The
    // rectangle primitive's separate specialized clause is intentionally not exercised here.
    check_noop("", "d2drawell 0x7f800000 2 1 1 1 255 0 0 255\n");
    check_noop("", "d2drawell 2 2 1 0x7fc00000 1 255 0 0 255\n");
    check_noop("", "d2drawrrect 0 0 0x7f800000 3 1 1 1 255 0 0 255\n");
    check_noop("", "d2drawrrect 0 0 3 3 0x7fc00000 1 1 255 0 0 255\n");

    // An ellipse whose center/radius inputs are finite but whose box overflows to infinity is
    // nonfinite geometry for stroking.
    check_noop(
        "d2ell 0 -3.4e38 0 3.4e38 1\n",
        "d2drawg 0 1 255 0 0 255\n",
    );

    // A nonfinite attached geometry transform and a nonfinite render-target transform both
    // suppress the draw. Restoring the target transform leaves the session fully usable.
    check_noop(
        concat!(
            "d2rect 1 0 0 4 4\n",
            "d2xf 0 1 0x7f800000 0 0 1 0 0\n",
        ),
        "d2drawg 0 1 255 0 0 255\n",
    );
    let out = run(concat!(
        "d2target 4 4\nd2aa aliased\nd2clear 10 200 30 255\n",
        "d2path 0 alt m 0 0 4 0 4 4 z\n",
        "d2xform 0x7fc00000 0 0 1 0 0\nd2drawg 0 1 255 0 0 255\nd2read\n",
        "d2xform 1 0 0 1 0 0\nd2drawg 0 1 255 0 0 255\nd2read\n",
    ));
    let marks: Vec<usize> = out.iter().enumerate().filter_map(|(i, l)| l.starts_with("px ").then_some(i)).collect();
    assert_eq!(marks.len(), 2);
    assert_eq!(out[marks[0] + 1..marks[0] + 5].to_vec(), unchanged);
    assert_ne!(out[marks[1] + 1..marks[1] + 5].to_vec(), unchanged, "finite stroke resumes");

    // Positive and negative infinite corner radii clamp exactly like the finite half-size radii
    // of this 2x2 rectangle; NaN radii above remain suppressed.
    let infinite = run(concat!(
        "d2target 4 4\nd2aa aliased\nd2clear 10 200 30 255\n",
        "d2drawrrect 1 1 3 3 0x7f800000 0x7f800000 1 255 0 0 255\nd2read\n",
    ));
    let clamped = run(concat!(
        "d2target 4 4\nd2aa aliased\nd2clear 10 200 30 255\n",
        "d2drawrrect 1 1 3 3 1 1 1 255 0 0 255\nd2read\n",
    ));
    assert_eq!(pixels(&infinite), pixels(&clamped));
    assert_ne!(pixels(&infinite), unchanged, "infinite radii still stroke");
}
/// Widening and stroke widening are fixed by the complete native widening matrix. The matrix
/// covers the rectangle fast path, compact equal-radius figures, elliptic pens, cubic tangents,
/// arcs and joins, reversals, transforms, dashes and custom dash edges, caps and joins, hollow
/// figures, nonfinite inputs, skipped short segments, closed seams, world matrices, and stroke
/// rasterization through the widened figures. It runs every widening/stroke case from the main
/// and specialized suites and compares the whole recorded Windows output.
#[test]
fn widen_and_stroke_native_case_matrix_is_exact() {
    fitted();
    let suites = [
        ("d2d", include_str!("../cases/d2d.txt"), include_str!("../golden/d2d-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dlimits", include_str!("../cases/d2dlimits.txt"), include_str!("../golden/d2dlimits-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dwidendash", include_str!("../cases/d2dwidendash.txt"), include_str!("../golden/d2dwidendash-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dwidendashcurve", include_str!("../cases/d2dwidendashcurve.txt"), include_str!("../golden/d2dwidendashcurve-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dwidenstyle", include_str!("../cases/d2dwidenstyle.txt"), include_str!("../golden/d2dwidenstyle-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dwidenworld", include_str!("../cases/d2dwidenworld.txt"), include_str!("../golden/d2dwidenworld-32/stdout.txt").replace("\r\n", "\n")),
        ("d2droundturn", include_str!("../cases/d2droundturn.txt"), include_str!("../golden/d2droundturn-32/stdout.txt").replace("\r\n", "\n")),
    ];
    let mut total = 0usize;
    for (suite, cases, golden) in suites {
        let specialized = suite != "d2d" && suite != "d2dlimits";
        let names: Vec<String> = cases.lines().filter_map(|line| {
            let name = line.strip_prefix("case ")?;
            (specialized || name.starts_with("widen") || name.starts_with("strk") || name.starts_with("stroke")).then(|| name.to_string())
        }).collect();
        assert!(!names.is_empty(), "no widening cases in {suite}");
        total += names.len();
        for name in names {
            let parsed = parse_cases(input_case(cases, &name));
            assert_eq!(parsed.len(), 1, "{suite}/{name}");
            let got = run_case(&parsed[0]).unwrap();
            let want = golden_case(&golden, &name);
            assert!(pairs::zip_eq(got.iter(), &want).all(|(g, w)| line_matches(Some(g.as_str()), Some(w.as_str()))), "native widening case {suite}/{name}
got {got:?}
want {want:?}");
        }
    }
    assert!(total >= 900, "the widening matrix itself is incomplete: {total}");
}
/// #13: x86, ACP 932, geometry sink only. The middle 4-to-3 boundary
/// stays put even though translation changes the other three. Compare
/// every vertex bit and triangle order, including the reflected paths.
#[test]
fn asymmetric_arch_tessellation_boundaries_x86() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let input = include_str!("fixtures/d2d_asymmetric_arch.txt").replace("\r\n", "\n");
        let golden = include_str!("fixtures/d2d_asymmetric_arch.stdout.txt").replace("\r\n", "\n");
        let cases = parse_cases(&input);
        assert_eq!(cases.len(), 4);
        for case in cases {
            let expected = golden_case(&golden, &case.name);
            assert_eq!(expected.len(), 12);
            assert_eq!(run_case(&case).unwrap(), expected, "{}", case.name);
        }
    });
}

/// Geometry area and fill tessellation are fixed by the native path/area/tessellation matrix:
/// control-point scaling and flattening, crossing cuts, sweep-order boundary exchange, huge
/// coordinates, exact rectangle fast paths, hollow figures, workspace recuts and degenerate ears.
/// Every output line is compared with the recorded Windows implementation.
#[test]
fn area_and_tessellation_native_case_matrix_is_exact() {
    fitted();
    let arch = include_str!("fixtures/d2d_centered_arch.txt").replace("\r\n", "\n");
    let suites = [
        ("d2d", include_str!("../cases/d2d.txt"), include_str!("../golden/d2d-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dlimits", include_str!("../cases/d2dlimits.txt"), include_str!("../golden/d2dlimits-32/stdout.txt").replace("\r\n", "\n")),
        ("d2d-centered-arch", arch.as_str(), include_str!("fixtures/d2d_centered_arch.stdout.txt").replace("\r\n", "\n")),
    ];
    let mut total = 0usize;
    for (suite, cases, golden) in suites {
        let names: Vec<String> = cases.lines().filter_map(|line| {
            let name = line.strip_prefix("case ")?;
            let area = name.starts_with("path") || name.starts_with("parea") || name.starts_with("carea")
                || name.starts_with("ell-area") || name.starts_with("rrect-area")
                || name.starts_with("plen") || name.starts_with("xbounds");
            (area || name.starts_with("tess") || name.starts_with("workspace-huge-linear-tess")).then(|| name.to_string())
        }).collect();
        assert!(!names.is_empty(), "no area/tessellation cases in {suite}");
        total += names.len();
        for name in names {
            let parsed = parse_cases(input_case(cases, &name));
            assert_eq!(parsed.len(), 1, "{suite}/{name}");
            let got = run_case(&parsed[0]).unwrap();
            let want = golden_case(&golden, &name);
            assert!(got.len() == want.len() && pairs::zip_eq(got.iter(), &want).all(|(g, w)| line_matches(Some(g.as_str()), Some(w.as_str()))), "native area/tessellation case {suite}/{name}\ngot {got:?}\nwant {want:?}");
        }
    }
    assert!(total >= 700, "the area/tessellation matrix itself is incomplete: {total}");
}
/// Curved and huge-coordinate filling is fixed by the native fill matrix: fixed-point cubic
/// flattening in both antialias modes, strip clipping past 2^23 pixels, far-edge replacement
/// triangles, compound contours, positive-top and left-edge variants, scan guards, and the
/// recorded contour-overflow boundaries. Every output line is compared with Windows.
#[test]
fn curved_and_huge_fill_native_case_matrix_is_exact() {
    fitted();
    let suites = [
        ("d2d", include_str!("../cases/d2d.txt"), include_str!("../golden/d2d-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dlimits", include_str!("../cases/d2dlimits.txt"), include_str!("../golden/d2dlimits-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dhugecurve", include_str!("../cases/d2dhugecurve.txt"), include_str!("../golden/d2dhugecurve-32/stdout.txt").replace("\r\n", "\n")),
    ];
    let mut total = 0usize;
    for (suite, cases, golden) in suites {
        let names: Vec<String> = cases.lines().filter_map(|line| {
            let name = line.strip_prefix("case ")?;
            (suite == "d2dhugecurve" || name.starts_with("fill")).then(|| name.to_string())
        }).collect();
        assert!(!names.is_empty(), "no fill cases in {suite}");
        total += names.len();
        for name in names {
            let parsed = parse_cases(input_case(cases, &name));
            assert_eq!(parsed.len(), 1, "{suite}/{name}");
            let got = run_case(&parsed[0]).unwrap();
            let want = golden_case(&golden, &name);
            assert!(got.len() == want.len() && pairs::zip_eq(got.iter(), &want).all(|(g, w)| line_matches(Some(g.as_str()), Some(w.as_str()))), "native fill case {suite}/{name}\ngot {got:?}\nwant {want:?}");
        }
    }
    assert!(total >= 1000, "the fill matrix itself is incomplete: {total}");
}
/// Layer and axis-aligned clip compositing are fixed by the native layer/clip matrix: layer
/// masks and opacity, geometric masks, curved content and cut boundaries, nested pushes, target
/// clipping, fractional antialiased clip strips, corner coverage ordering, collapsed clips, and
/// wide-coordinate layer retry paths. Every output line is compared with Windows.
#[test]
fn layer_and_clip_native_case_matrix_is_exact() {
    fitted();
    let suites = [
        ("d2d", include_str!("../cases/d2d.txt"), include_str!("../golden/d2d-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dlimits", include_str!("../cases/d2dlimits.txt"), include_str!("../golden/d2dlimits-32/stdout.txt").replace("\r\n", "\n")),
    ];
    let mut total = 0usize;
    for (suite, cases, golden) in suites {
        let names: Vec<String> = cases.lines().filter_map(|line| {
            let name = line.strip_prefix("case ")?;
            (name.starts_with("layer") || name.starts_with("clip")).then(|| name.to_string())
        }).collect();
        assert!(!names.is_empty(), "no layer/clip cases in {suite}");
        total += names.len();
        for name in names {
            let parsed = parse_cases(input_case(cases, &name));
            assert_eq!(parsed.len(), 1, "{suite}/{name}");
            let got = run_case(&parsed[0]).unwrap();
            let want = golden_case(&golden, &name);
            assert!(got.len() == want.len() && pairs::zip_eq(got.iter(), &want).all(|(g, w)| line_matches(Some(g.as_str()), Some(w.as_str()))), "native layer/clip case {suite}/{name}\ngot {got:?}\nwant {want:?}");
        }
    }
    assert!(total >= 800, "the layer/clip matrix itself is incomplete: {total}");
}
/// Linear and radial gradient rendering are fixed by the complete native gradient matrix:
/// interpolation and premultiplied color arithmetic, clamp/wrap/mirror stops, brushes under
/// world and brush transforms, empty/singular/coincident stop edge cases, radial focus and
/// ellipse geometry, target dpi handling, and the exhaustive gradient-map stop/matrix lattice.
/// Every output line is compared with Windows.
/// Gradient stops are made well formed exactly as measured: sorted stably, a stop synthesized
/// at 0 and at 1 — interpolated between the straddling stops, or the nearest color when one side
/// is missing — and runs of one position (within the relative stop epsilon) cut to their first
/// and last, the last pushed at the first's position. A leading NaN after the sort produces a
/// transparent black ramp. The oracle restates the measured construction independently and the
/// lattice compares positions and colors bit for bit.
#[test]
fn gradient_stops_are_well_formed_exactly() {
    const EPS: f32 = f32::from_bits(0x35a00000);
    let close = |a: f32, b: f32| ((a - b) / if b == 0.0 { 1.0 } else { b }).abs() < EPS;
    let oracle = |input: &[Stop]| -> (Vec<Stop>, [f32; 4], [f32; 4]) {
        let mut st = input.to_vec();
        st.sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap_or(std::cmp::Ordering::Equal));
        let n = st.len();
        if n == 0 {
            return (vec![], [0.0; 4], [0.0; 4]);
        }
        if st[0].pos.is_nan() {
            let z = [0.0; 4];
            return (vec![Stop { pos: 0.0, c: z }, Stop { pos: 1.0, c: z }], z, z);
        }
        // the color at position p from the sorted stops, or None when every stop lies past p
        // (within its epsilon); positions within eps of 0 count as at 0
        let lerp = |a: Stop, b: Stop, pos: f32| -> [f32; 4] {
            let t = (pos - a.pos) / (b.pos - a.pos);
            [0, 1, 2, 3].map(|k| (1.0 - t) * a.c[k] + t * b.c[k])
        };
        let at_zero = st[0].pos >= 0.0 && st[0].pos.abs() >= EPS;
        let mut zero_at: Option<[f32; 4]> = None;
        let (zero_color, mut r): ([f32; 4], usize) = if at_zero {
            (st[0].c, 0)
        } else {
            let mut r = 0;
            while r < n && st[r].pos < 0.0 && st[r].pos.abs() >= EPS {
                r += 1;
            }
            if r == n {
                (st[n - 1].c, r)
            } else if st[r].pos.abs() < EPS {
                // the first near-zero stop's color is the ramp's first, but the stop placed
                // at zero takes the last consecutive near-zero stop's color
                let mut k = r;
                while k + 1 < n && st[k + 1].pos.abs() < EPS {
                    k += 1;
                }
                zero_at = Some(st[k].c);
                (st[r].c, k + 1)
            } else {
                (lerp(st[r - 1], st[r], 0.0), r)
            }
        };
        let first = zero_color;
        let mut out = vec![Stop { pos: 0.0, c: zero_at.unwrap_or(zero_color) }];
        // interior stops strictly below 1 (within epsilon), runs cut to first and last
        let mut run = 1usize;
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
            let c = if r == 0 { st[0].c } else { lerp(st[r - 1], st[r], 1.0) };
            out.push(Stop { pos: 1.0, c });
            last = c;
        }
        (out, first, last)
    };
    // the position lattice: the epsilon boundaries at zero, interior values and duplicates,
    // the epsilon boundary at one, beyond both ends, NaN and the infinities
    let positions = [
        f32::NAN, 0.0, -0.0, f32::INFINITY, f32::NEG_INFINITY, EPS * 0.5, -EPS * 0.5, EPS * 2.0, -EPS * 2.0,
        -2.0, -0.5, -0.25, 0.25, 0.5, 0.75, 1.0, 1.0 - 1e-7, 1.0 + 1e-7, 1.5, 2.0,
        0.5 * (1.0 + EPS * 0.5), 0.5 * (1.0 + EPS * 2.0), 0.5 * (1.0 - EPS * 0.5),
    ];
    let colors = [
        [1.0f32, 0.0, 0.0, 1.0],
        [0.0, 1.0, 0.5, 0.75],
        [0.25, 0.5, 1.0, 0.5],
    ];
    let stop = |i: usize, ci: usize| Stop { pos: positions[i], c: colors[ci] };
    let check = |input: &[Stop], counted: &mut usize| {
        let (got, gf, gl) = well_formed(input.to_vec());
        let (want, wf, wl) = oracle(input);
        assert_eq!(got.len(), want.len(), "len {input:?}");
        for (g, w) in pairs::zip_eq(got.iter(), want.iter()) {
            assert_eq!(g.pos.to_bits(), w.pos.to_bits(), "pos {input:?}");
            for k in 0..4 {
                assert_eq!(g.c[k].to_bits(), w.c[k].to_bits(), "color {input:?} stop {g:?}");
            }
        }
        for k in 0..4 {
            assert_eq!(gf[k].to_bits(), wf[k].to_bits(), "first {input:?}");
            assert_eq!(gl[k].to_bits(), wl[k].to_bits(), "last {input:?}");
        }
        *counted += 1;
    };
    // singles, pairs and triples over the palette cover every branch interaction
    let mut total = 0usize;
    for i in 0..positions.len() {
        check(&[stop(i, 0)], &mut total);
        for j in 0..positions.len() {
            check(&[stop(i, 0), stop(j, 1)], &mut total);
        }
    }
    // triples over a reduced palette with varied color assignments
    for i in [1usize, 5, 8, 11, 12, 13, 14, 15, 16, 20, 21, 22] {
        for j in [1usize, 5, 8, 12, 13, 14, 16, 21] {
            for k in [1usize, 5, 13, 14, 16, 22] {
                check(&[stop(i, 0), stop(j, 1), stop(k, 2)], &mut total);
                check(&[stop(k, 2), stop(i, 1), stop(j, 0)], &mut total);
            }
        }
    }
    // explicit duplicate runs of two and three at an interior position
    for pos in [0.5f32, 0.25, EPS * 0.5, 1.0] {
        for len in 2usize..=3 {
            let input: Vec<Stop> = (0..len).map(|k| Stop { pos, c: colors[k % 3] }).collect();
            check(&input, &mut total);
            let mut padded = vec![Stop { pos: 0.0, c: colors[0] }];
            padded.extend(input.iter().copied());
            padded.push(Stop { pos: 1.0, c: colors[1] });
            check(&padded, &mut total);
        }
    }
    assert!(total > 1500, "lattice coverage {total}");
}

/// FillGradientSpan builds the ramp texels exactly: texels before the next stop boundary take
/// the color at their centers lerped in f32, and a texel a stop falls inside is the box average
/// of its pieces, each piece's color lerped at its own midpoint and weighed by its width in
/// texels, pieces narrower than the stop epsilon dropped. The oracle restates the measured
/// construction independently; the lattice compares every texel byte for byte in both gammas.
#[test]
fn gradient_span_texels_are_exact() {
    let well = |positions: &[(f32, [f32; 4])]| -> Vec<Stop> {
        ramp_stops(&positions.iter().map(|&(pos, c)| Stop { pos, c }).collect::<Vec<_>>(), Gamma::Srgb).0
    };
    let red = [1.0f32, 0.0, 0.0, 1.0];
    let green = [0.0f32, 1.0, 0.25, 0.5];
    let blue = [0.25f32, 0.5, 1.0, 0.75];
    let configurations = [
        vec![(0.0f32, red), (1.0, blue)],
        vec![(0.25f32, red), (0.75, blue)],
        vec![(0.0f32, red), (0.5, green), (1.0, blue)],
        vec![(0.0f32, red), (0.5, green), (0.5, blue), (1.0, blue)],
        vec![(0.0f32, red), (1.0 / 3.0, green), (2.0 / 3.0, blue), (1.0, red)],
        vec![(0.1f32, red), (0.1000001, green), (0.9, blue)],
        vec![(0.0f32, red), (0.02, green), (0.05, blue), (1.0, red)],
        vec![(0.5f32, red)],
        vec![(0.0f32, red), (0.33333334, green), (0.33333334, blue), (0.6666667, red), (1.0, green)],
    ];
    let sizes = [1u16, 2, 3, 4, 5, 7, 8, 15, 16, 17, 100, 256, 1000];
    let mut total = 0usize;
    for stops in &configurations {
        let st = well(stops);
        for &m in &sizes {
            for gamma in [Gamma::Srgb, Gamma::Linear] {
                // the linear-light variant transforms the stops first; compare the same input
                let input = match gamma {
                    Gamma::Srgb => st.clone(),
                    Gamma::Linear => st.clone(),
                };
                let got = fill_span(&input, m, gamma);
                let want = oracle_fill_span(&input, m, gamma);
                assert_eq!(got.len(), usize::from(m), "len {st:?} m {m}");
                for (t, (g, w)) in pairs::zip_eq(got.iter(), want.iter()).enumerate() {
                    assert_eq!(g, w, "texel {t} of {m} stops {st:?} gamma {gamma:?}");
                }
                total += 1;
            }
        }
    }
    assert!(total >= 200, "coverage {total}");
}

/// a texel from an interpolated color is clamped, premultiplied and rounded half up; gamma 1.0
/// quantizes through the 3354-step sRGB table and premultiplies in integers. The oracle restates
/// both conversions independently over a dense color lattice.
#[test]
fn gradient_texel_postfix_is_exact() {
    let mut total = 0usize;
    let values = [-0.5f32, -0.0, 0.0, 1e-7, 0.0031308, 0.5, 0.9999999, 1.0, 1.5, f32::INFINITY];
    for &r in values.iter().step_by(2) {
        for &g in &[0.0f32, 0.25, 0.5, 1.0] {
            for &b in &[0.0f32, 0.5, 1.0] {
                for &a in &[0.0f32, 0.003, 0.5, 0.999, 1.0] {
                    for gamma in [Gamma::Srgb, Gamma::Linear] {
                        let c = [r, g, b, a];
                        assert_eq!(post(c, gamma), oracle_post(c, gamma), "color {c:?} gamma {gamma:?}");
                        total += 1;
                    }
                }
            }
        }
    }
    // the rounding boundary lattice: values near half-integers in byte space and near the
    // 3354-step table decisions
    for num in 0..64u32 {
        for half in [0.0f32, 0.49999997, 0.5, 0.50000006] {
            let v = (num as f32 + half) / 255.0;
            for &a in &[1.0f32, 0.5] {
                for gamma in [Gamma::Srgb, Gamma::Linear] {
                    let c = [v, v, v, a];
                    assert_eq!(post(c, gamma), oracle_post(c, gamma), "boundary {c:?}");
                    total += 1;
                }
            }
        }
    }
    for step in 0..64u32 {
        for frac in [0.4999999f32, 0.5, 0.5000001] {
            let v = (step as f32 + frac) / 3354.0;
            let c = [v, v, v, 1.0];
            assert_eq!(post(c, Gamma::Linear), oracle_post(c, Gamma::Linear), "table boundary {c:?}");
            total += 1;
        }
    }
    assert!(total > 1000, "coverage {total}");
}

/// A linear gradient's ramp is sized exactly: floor of the transformed length in pixels plus
/// two for clamp (at least one, no addition, for wrap and mirror), rounded up to a power of two
/// and capped at 1024; a clamp ramp's first and last texels are the end colors with the span
/// texels between, and wrap or mirror is the whole span. Degenerate inputs use the one-texel
/// constant: the endpoint colors' midpoint for clamp, the whole ramp's average for the others.
#[test]
fn gradient_ramp_sizing_is_exact() {
    let id: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let red = [1.0f32, 0.0, 0.0, 1.0];
    let blue = [0.0f32, 0.0, 1.0, 1.0];
    let stops = vec![Stop { pos: 0.0, c: red }, Stop { pos: 1.0, c: blue }];
    let sized = |len: f32, ext: Extend| -> usize {
        if len.is_nan() {
            return 1;
        }
        let fl = len.max(0.0).min(1024.0).floor() as u16;
        let cnt = match ext {
            Extend::Clamp => fl.saturating_add(2),
            Extend::Wrap | Extend::Mirror => fl.max(1),
        };
        usize::from(if cnt >= 1024 { 1024 } else { cnt.next_power_of_two() })
    };
    let lengths = [
        0.25f32, 0.9999999, 1.0, 1.5, 2.0, 5.9, 6.0, 6.0000005, 6.5, 7.0, 13.9, 14.0, 14.5, 30.0, 31.0, 62.0, 63.0,
        126.0, 254.0, 510.0, 511.0, 1021.0, 1022.0, 1023.0, 1024.0, 1025.0, 2048.0, 1e9,
    ];
    let mut total = 0usize;
    for &len in &lengths {
        for ext in [Extend::Clamp, Extend::Wrap, Extend::Mirror] {
            let ramp = Ramp::linear(&id, (0.0, 0.0), (len, 0.0), &stops, Gamma::Srgb, ext).unwrap();
            let want = sized(len, ext);
            assert_eq!(ramp.tex.len(), want, "len {len} ext {ext:?}");
            total += 1;
            if ext == Extend::Clamp && ramp.tex.len() >= 2 {
                // the end texels are the end colors premultiplied
                assert_eq!(ramp.tex[0], post(red, Gamma::Srgb), "first texel len {len}");
                assert_eq!(ramp.tex[ramp.tex.len() - 1], post(blue, Gamma::Srgb), "last texel len {len}");
            }
        }
    }
    // coincident endpoints and nonfinite endpoints use the one-texel constant
    for (s, e) in [((2.0f32, 2.0), (2.0f32, 2.0)), ((f32::NAN, 0.0), (1.0, 0.0)), ((0.0, 0.0), (f32::INFINITY, 0.0)), ((0.0, f32::NEG_INFINITY), (0.0, 1.0))] {
        for ext in [Extend::Clamp, Extend::Wrap, Extend::Mirror] {
            let ramp = Ramp::linear(&id, s, e, &stops, Gamma::Srgb, ext).unwrap();
            assert_eq!(ramp.tex.len(), 1, "degenerate {s:?} {e:?} ext {ext:?}");
            let want = match ext {
                Extend::Clamp => post(mix(red, blue, 0.5), Gamma::Srgb),
                _ => fill_span(&ramp_stops(&stops, Gamma::Srgb).0, 1, Gamma::Srgb)[0],
            };
            assert_eq!(ramp.tex[0], want, "constant texel {s:?} {e:?} ext {ext:?}");
            total += 1;
        }
    }
    // the two-texel clamp boundary: lengths below one pixel still produce both end colors
    let ramp = Ramp::linear(&id, (0.0, 0.0), (0.5, 0.0), &stops, Gamma::Srgb, Extend::Clamp).unwrap();
    assert_eq!(ramp.tex.len(), 2, "short clamp ramp");
    assert_eq!(ramp.tex[0], post(red, Gamma::Srgb));
    assert_eq!(ramp.tex[1], post(blue, Gamma::Srgb));
    assert!(total >= 80, "coverage {total}");
}

/// A linear gradient fill samples the ramp exactly: the pixel center's u along the transformed
/// start-end line (the end projected for skew), at texel u n - 1/2, the fraction quantized to
/// eight bits — rounded for axis-aligned rectangle fills, floored when the transform mixes the
/// source axes — the two texels addressed by the extend mode and interpolated. The oracle walks
/// the whole pipeline independently and compares every pixel byte for byte.
#[test]
fn linear_gradient_sampling_is_exact() {
    let texels_of = |stops: &[Stop], gamma: Gamma, ext: Extend, tn: u16| -> Vec<[u8; 4]> {
        let (st, first, last) = ramp_stops(stops, gamma);
        match ext {
            Extend::Clamp if tn == 1 => vec![oracle_post(oracle_mix(first, last, 0.5), gamma)],
            Extend::Clamp => {
                let mut t = vec![oracle_post(first, gamma)];
                t.extend(oracle_fill_span(&st, tn.saturating_sub(2), gamma));
                t.push(oracle_post(last, gamma));
                t
            }
            Extend::Wrap | Extend::Mirror => oracle_fill_span(&st, tn, gamma),
        }
    };
    // the construction: transformed endpoints, the end projected onto the normal of the
    // transformed perpendicular, sizing, the u coefficients over the texel count
    // per-pixel sampling given the coefficients, the texels and the rounding mode
    let sample_at = |tex: &[[u8; 4]], u: [f32; 3], ext: Extend, round: bool, x: usize, y: usize| -> [u8; 4] {
        let n = tex.len();
        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
        let uu = (u[0] * cx + u[1] * cy) + u[2];
        let pos = uu * n as f32 - 0.5;
        let whole = pos.floor();
        let w = ((pos - whole) * 256.0 + if round { 0.5 } else { 0.0 }).floor() as u32;
        let i = whole as i64;
        let c0 = tex[oracle_extend_index(ext, i, n)];
        let c1 = tex[oracle_extend_index(ext, i.saturating_add(1), n)];
        let bias = if round { 128 } else { 0 };
        [0, 1, 2, 3].map(|k| {
            let sample = u32::from(c0[k]) * (256 - w) + u32::from(c1[k]) * w;
            u8::try_from((sample + bias) >> 8).unwrap_or_default()
        })
    };
    let decode = |out: &[String]| -> Vec<Vec<[u8; 4]>> {
        let start = out.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
        out[start..].iter().map(|row| {
            (0..row.len() / 8).map(|k| {
                (0..4).map(|c| u8::from_str_radix(&row[k * 8 + c * 2..k * 8 + c * 2 + 2], 16).unwrap()).collect::<Vec<u8>>().try_into().unwrap()
            }).collect()
        }).collect()
    };
    let id: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let red = Stop { pos: 0.0, c: [1.0, 0.0, 0.0, 1.0] };
    let blue = Stop { pos: 1.0, c: [0.0, 0.0, 1.0, 1.0] };
    let stops = vec![red, blue];
    // horizontal axis-aligned gradients over varied lengths and extend modes
    let mut checked = 0usize;
    for &(sx, ex) in &[(0.0f32, 16.0f32), (2.0, 10.0), (0.0, 8.0), (4.0, 4.5), (0.0, 32.0), (15.0, 1.0)] {
        for ext in [Extend::Clamp, Extend::Wrap, Extend::Mirror] {
            let ename = match ext { Extend::Clamp => "clamp", Extend::Wrap => "wrap", Extend::Mirror => "mirror" };
            let out = run(&format!("d2target 16 4
d2aa aliased
d2grad 0 0 16 4 lin 22 {ename} {sx} 0 {ex} 0 2 0 255 0 0 255 1 0 0 255 255
d2read
"));
            let frame = decode(&out);
            // the construction oracle
            let (p0, p1) = ((sx, 0.0f32), (ex, 0.0f32));
            let q = (sx - (0.0 - 0.0), (ex - sx) + 0.0);
            let p2 = q;
            let dist = |a: P, b: P| ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
            let len = if dist(p0, p2) > 0.0 { dist(p0, p1) } else { f32::NAN };
            let cnt = if len.is_nan() { 1 } else {
                let fl = len.max(0.0).min(1024.0).floor() as u16;
                match ext { Extend::Clamp => fl.saturating_add(2), _ => fl.max(1) }
            };
            let tn = if cnt >= 1024 { 1024 } else { cnt.next_power_of_two() };
            let (s0, s1) = match ext {
                Extend::Clamp if tn != 1 => (1.0f32, f32::from(tn.saturating_sub(1))),
                _ => (0.0, f32::from(tn)),
            };
            let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
            let l2 = dy * dy + dx * dx;
            if l2 == 0.0 || l2.is_nan() { continue; }
            let k = if ext == Extend::Clamp && tn == 2 { 1.0 / l2.sqrt() } else { (s1 - s0) / l2 };
            let (m11, m21) = (dx * k, dy * k);
            let m31 = if ext == Extend::Clamp && tn == 2 && (dx == 0.0 || dy == 0.0) {
                s0 - (m21 * p0.1 + m11 * p0.0)
            } else {
                s0 - (dy * p0.1 + dx * p0.0) * k
            };
            let r = 1.0 / f32::from(tn);
            let u = [m11 * r, m21 * r, m31 * r];
            let tex = texels_of(&stops, Gamma::Srgb, ext, tn);
            assert_eq!(tex.len(), usize::from(tn), "texel count");
            for (y, row) in frame.iter().enumerate() {
                for (x, &px) in row.iter().enumerate() {
                    let want = sample_at(&tex, u, ext, true, x, y);
                    assert_eq!(px, want, "pixel {x},{y} gradient {sx}->{ex} {ename}");
                }
            }
            checked += 1;
        }
    }
    assert!(checked >= 15, "coverage {checked}");
    let _ = id;
    // non-vacuity: the frames genuinely carry pixels
    let probe = run("d2target 16 4
d2aa aliased
d2grad 0 0 16 4 lin 22 clamp 0 0 16 0 2 0 255 0 0 255 1 0 0 255 255
d2read
");
    let frame = decode(&probe);
    assert_eq!(frame.len(), 4);
    assert_eq!(frame[0].len(), 16);
    assert!(frame[0][0] != frame[0][15], "the gradient genuinely varies");
    // vertical and diagonal gradients exercise both axes of the coefficient computation,
    // and the skew projection for rotated gradients
    for &(sx, sy, ex, ey) in &[(0.0f32, 0.0f32, 0.0f32, 4.0f32), (8.0, 0.0, 8.0, 4.0), (0.0, 0.0, 16.0, 4.0), (2.0, 1.0, 10.0, 3.0), (16.0, 4.0, 0.0, 0.0)] {
        for ext in [Extend::Clamp, Extend::Wrap] {
            let ename = match ext { Extend::Clamp => "clamp", Extend::Wrap => "wrap", Extend::Mirror => "mirror" };
            let out = run(&format!("d2target 16 4
d2aa aliased
d2grad 0 0 16 4 lin 22 {ename} {sx} {sy} {ex} {ey} 2 0 255 0 0 255 1 0 0 255 255
d2read
"));
            let frame = decode(&out);
            // the full construction oracle with the skew projection
            let applym = |m: &M, x: f32, y: f32| (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5]);
            let w: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
            let p0 = applym(&w, sx, sy);
            let mut p1 = applym(&w, ex, ey);
            let q = (sx - (ey - sy), (ex - sx) + sy);
            let p2 = applym(&w, q.0, q.1);
            let nrm = (p2.0 - p0.0, -(p2.1 - p0.1));
            let ln = (nrm.0 * nrm.0 + nrm.1 * nrm.1).sqrt();
            if ln != 0.0 && ln.is_finite() {
                let kk = 1.0 / ln;
                let nn = (nrm.0 * kk, nrm.1 * kk);
                let d = (p1.1 - p0.1) * nn.0 + (p1.0 - p0.0) * nn.1;
                if d * d != 0.0 {
                    p1 = (d * nn.1 + p0.0, d * nn.0 + p0.1);
                }
            }
            let dist = |a: P, b: P| ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
            let len = if dist(p0, p2) > 0.0 { dist(p0, p1) } else { f32::NAN };
            let cnt = if len.is_nan() { 1 } else {
                let fl = len.max(0.0).min(1024.0).floor() as u16;
                match ext { Extend::Clamp => fl.saturating_add(2), _ => fl.max(1) }
            };
            let tn = if cnt >= 1024 { 1024 } else { cnt.next_power_of_two() };
            let (s0, s1) = match ext {
                Extend::Clamp if tn != 1 => (1.0f32, f32::from(tn.saturating_sub(1))),
                _ => (0.0, f32::from(tn)),
            };
            let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
            let l2 = dy * dy + dx * dx;
            assert!(l2 != 0.0 && !l2.is_nan(), "lattice cases are non-degenerate");
            let k = if ext == Extend::Clamp && tn == 2 { 1.0 / l2.sqrt() } else { (s1 - s0) / l2 };
            let (m11, m21) = (dx * k, dy * k);
            let m31 = if ext == Extend::Clamp && tn == 2 && (dx == 0.0 || dy == 0.0) {
                s0 - (m21 * p0.1 + m11 * p0.0)
            } else {
                s0 - (dy * p0.1 + dx * p0.0) * k
            };
            let r = 1.0 / f32::from(tn);
            let u = [m11 * r, m21 * r, m31 * r];
            let tex = texels_of(&stops, Gamma::Srgb, ext, tn);
            for (y, row) in frame.iter().enumerate() {
                for (x, &px) in row.iter().enumerate() {
                    let want = sample_at(&tex, u, ext, true, x, y);
                    assert_eq!(px, want, "pixel {x},{y} diagonal {sx},{sy}->{ex},{ey} {ename}");
                }
            }
            checked += 1;
        }
    }
    assert!(checked >= 25, "coverage {checked}");
    // a transform mixing the source axes along a device axis floors both the weight and the
    // interpolated byte; axis-aligned transforms still round
    let mut floor_checked = 0usize;
    for &(matrix, round) in &[
        ("0.7071 0.7071 -0.7071 0.7071 0 0", false),
        ("1 0.5 0 1 0 0", false),
        ("2 0 0 2 0 0", true),
        ("0 1 -1 0 0 0", true),
    ] {
        let out = run(&format!("d2target 16 4
d2aa aliased
d2xform {matrix}
d2grad -16 -8 32 12 lin 22 clamp 1 0 9 0 2 0 255 0 0 255 1 0 0 255 255
d2read
"));
        let frame = decode(&out);
        let mm: M = {
            let v: Vec<f32> = matrix.split(' ').map(|t| t.parse().unwrap()).collect();
            v.try_into().unwrap()
        };
        let applym = |m: &M, x: f32, y: f32| (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5]);
        let (sx, sy, ex, ey) = (1.0f32, 0.0f32, 9.0f32, 0.0f32);
        let p0 = applym(&mm, sx, sy);
        let mut p1 = applym(&mm, ex, ey);
        let q = (sx - (ey - sy), (ex - sx) + sy);
        let p2 = applym(&mm, q.0, q.1);
        let nrm = (p2.0 - p0.0, -(p2.1 - p0.1));
        let ln = (nrm.0 * nrm.0 + nrm.1 * nrm.1).sqrt();
        if ln != 0.0 && ln.is_finite() {
            let kk = 1.0 / ln;
            let nn = (nrm.0 * kk, nrm.1 * kk);
            let d = (p1.1 - p0.1) * nn.0 + (p1.0 - p0.0) * nn.1;
            if d * d != 0.0 {
                p1 = (d * nn.1 + p0.0, d * nn.0 + p0.1);
            }
        }
        let dist = |a: P, b: P| ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
        let len = if dist(p0, p2) > 0.0 { dist(p0, p1) } else { f32::NAN };
        let ext = Extend::Clamp;
        let cnt = if len.is_nan() { 1 } else { len.max(0.0).min(1024.0).floor() as u16 };
        let cnt = cnt.saturating_add(2);
        let tn = if cnt >= 1024 { 1024 } else { cnt.next_power_of_two() };
        let (s0, s1) = (1.0f32, f32::from(tn.saturating_sub(1)));
        let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
        let l2 = dy * dy + dx * dx;
        assert!(l2 != 0.0 && l2.is_finite());
        let k = if tn == 2 { 1.0 / l2.sqrt() } else { (s1 - s0) / l2 };
        let (m11, m21) = (dx * k, dy * k);
        let m31 = if tn == 2 && (dx == 0.0 || dy == 0.0) { s0 - (m21 * p0.1 + m11 * p0.0) } else { s0 - (dy * p0.1 + dx * p0.0) * k };
        let r = 1.0 / f32::from(tn);
        let u = [m11 * r, m21 * r, m31 * r];
        let tex = texels_of(&stops, Gamma::Srgb, ext, tn);
        let mut compared = 0usize;
        for (y, row) in frame.iter().enumerate() {
            for (x, &px) in row.iter().enumerate() {
                // only compare pixels the rotated rectangle genuinely covers fully
                if px[3] == 0 { continue; }
                let want = sample_at(&tex, u, ext, round, x, y);
                assert_eq!(px, want, "pixel {x},{y} transform {matrix} round {round}");
                compared += 1;
            }
        }
        assert!(compared > 10, "transform {matrix} compared {compared}");
        floor_checked += 1;
    }
    assert_eq!(floor_checked, 4);
}

/// Gradient edge cases: an empty stop collection reports E_INVALIDARG and draws nothing; a
/// rank-deficient finite world transform fills nothing; a nonfinite destination leaves the
/// target untouched and a later valid fill proceeds; a NaN at the first sorted stop produces
/// a transparent ramp.
#[test]
fn linear_gradient_edge_cases_are_exact() {
    let base = "d2target 8 4
d2aa aliased
";
    // empty stops: the error report and no drawing
    let out = run(&format!("{base}d2grad 0 0 8 4 lin 22 clamp 0 0 8 0 0
d2read
"));
    assert!(out.iter().any(|l| l.starts_with("grad 80070057")), "empty stops report: {out:?}");
    let start = out.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
    assert!(out[start..].iter().all(|row| row.chars().all(|c| c == '0')), "empty stops draw nothing");
    // rank-deficient transform: nothing drawn, no error
    let out = run(&format!("{base}d2xform 1 1 1 1 0 0
d2grad 0 0 8 4 lin 22 clamp 0 0 8 0 2 0 255 0 0 255 1 0 0 255 255
d2read
"));
    let start = out.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
    assert!(out[start..].iter().all(|row| row.chars().all(|c| c == '0')), "rank-deficient draws nothing");
    // nonfinite destination: untouched, then a valid fill proceeds
    let out = run(&format!("{base}d2grad 0 0 0x7f800000 4 lin 22 clamp 0 0 8 0 2 0 255 0 0 255 1 0 0 255 255
d2grad 0 0 8 4 lin 22 clamp 0 0 8 0 2 0 255 0 0 255 1 0 0 255 255
d2read
"));
    let valid = run(&format!("{base}d2grad 0 0 8 4 lin 22 clamp 0 0 8 0 2 0 255 0 0 255 1 0 0 255 255
d2read
"));
    let skip = |o: &[String]| o.iter().position(|l| l.starts_with("px ")).unwrap();
    assert_eq!(out[skip(&out)..], valid[skip(&valid)..], "the later valid fill proceeds normally");
    // a NaN at the first sorted stop: the whole ramp is transparent black
    let out = run(&format!("{base}d2grad 0 0 8 4 lin 22 clamp 0 0 8 0 2 0x7fc00000 255 0 0 255 1 0 0 255 255
d2read
"));
    let start = out.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
    assert!(out[start..].iter().all(|row| row.chars().all(|c| c == '0')), "NaN-first ramp is transparent");
    // infinity positions keep their ordering and still interpolate
    let inf = run(&format!("{base}d2grad 0 0 8 4 lin 22 clamp 0 0 8 0 2 0x7f800000 255 0 0 255 1 0 0 255 255
d2read
"));
    let ninf = run(&format!("{base}d2grad 0 0 8 4 lin 22 clamp 0 0 8 0 2 0xff800000 255 0 0 255 1 0 0 255 255
d2read
"));
    assert_ne!(inf[skip(&inf)..], ninf[skip(&ninf)..], "the two infinities order oppositely");
    assert!(inf.iter().chain(ninf.iter()).any(|l| l.starts_with("px ")), "both still draw");
}

/// A closed, filled four-vertex rectangle path uses the rectangle sampler — the rounded
/// weight — while a split side or an additional hollow figure selects the general floor path.
/// The dispatch is pinned exactly: the rectangle path's pixels equal the direct rectangle
/// fill's bit for bit, and both degenerate paths differ wherever the two quantizations differ.
#[test]
fn gradient_rectangle_path_dispatch_is_exact() {
    let base = "d2target 8 6
d2aa aliased
";
    let grad = "lin 22 clamp 0.75 0.25 7 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245";
    let direct = run(&format!("{base}d2grad 1 1 7 5 {grad}
d2read
"));
    let skip = |o: &[String]| o.iter().position(|l| l.starts_with("px ")).unwrap();
    let whole = run(&format!("{base}d2path 0 alt m 1 1 7 1 7 5 1 5 z
d2gradg 0 {grad}
d2read
"));
    assert_eq!(whole[skip(&whole)..], direct[skip(&direct)..], "four-vertex rectangle path uses the rectangle sampler");
    let split = run(&format!("{base}d2path 0 alt m 1 1 4 1 7 1 7 5 1 5 z
d2gradg 0 {grad}
d2read
"));
    let hollow = run(&format!("{base}d2path 0 alt m 1 1 7 1 7 5 1 5 z h 2 2 6 2 6 4 2 4 z
d2gradg 0 {grad}
d2read
"));
    // the split and hollow paths take the general floor path: wherever rounding and flooring
    // the weight disagree their pixels differ from the rounded direct fill — and they do
    assert_ne!(split[skip(&split)..], direct[skip(&direct)..], "split side selects the general path");
    assert_ne!(hollow[skip(&hollow)..], direct[skip(&direct)..], "hollow figure selects the general path");
    // non-vacuity: the gradient genuinely varies across the frame
    let row = &direct[skip(&direct) + 2];
    assert!(row[8..16] != row[40..48], "the fill genuinely varies");
}

/// A radial gradient's ramp is sized exactly: N the power of two at least floor of the largest
/// transformed radius or focal distance plus one for clamp (at least one, no addition, for wrap
/// and mirror), at most 1024; clamp fills the N - 1 centers of the span then the last stop,
/// wrap and mirror fill N centers. Zero radii, nonfinite inputs and collapsed mappings use the
/// constant texel: the last stop for clamp, the whole ramp's average for the others.
#[test]
fn radial_gradient_ramp_sizing_is_exact() {
    let id: M = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let red = [1.0f32, 0.0, 0.0, 1.0];
    let blue = [0.0f32, 0.0, 1.0, 1.0];
    let stops = vec![Stop { pos: 0.0, c: red }, Stop { pos: 1.0, c: blue }];
    // len is the largest distance: center-to-x-end, center-to-y-end, center-to-focus
    let sized = |len: f32, ext: Extend| -> usize {
        let sz = if len.is_nan() { 1024.0 } else { len.clamp(0.0, 1024.0) };
        let fl = sz.floor() as u16;
        let cnt = match ext {
            Extend::Clamp => fl.saturating_add(1),
            Extend::Wrap | Extend::Mirror => fl.max(1),
        };
        usize::from(cnt.next_power_of_two().min(1024))
    };
    let lengths = [
        0.5f32, 0.9999999, 1.0, 1.5, 2.0, 3.0, 3.5, 7.0, 7.5, 15.0, 16.0, 31.0, 32.0, 63.0, 127.0, 255.0, 511.0, 1023.0, 1024.0, 1025.0, 1e9,
    ];
    let mut total = 0usize;
    for &len in &lengths {
        for ext in [Extend::Clamp, Extend::Wrap, Extend::Mirror] {
            let ramp = Ramp::radial(&id, None, (0.0, 0.0), (0.0, 0.0), len, len, &stops, Gamma::Srgb, ext).unwrap();
            let want = sized(len, ext);
            assert_eq!(ramp.tex.len(), want, "len {len} ext {ext:?}");
            total += 1;
            if ext == Extend::Clamp && ramp.tex.len() >= 2 {
                assert_eq!(ramp.tex[ramp.tex.len() - 1], oracle_post(blue, Gamma::Srgb), "last texel len {len}");
            }
        }
    }
    // the focal distance participates in the largest length: a far origin enlarges the ramp
    for &(ox, oy, least) in &[(30.0f32, 0.0f32, 32usize), (0.0, 40.0, 64), (1.0, 1.0, 8)] {
        let ramp = Ramp::radial(&id, None, (0.0, 0.0), (ox, oy), 4.0, 4.0, &stops, Gamma::Srgb, Extend::Clamp).unwrap();
        assert!(ramp.tex.len() >= least, "focus {ox},{oy} ramp {} < {least}", ramp.tex.len());
        total += 1;
    }
    // degenerate inputs: zero radius, nonfinite center/radii — one constant texel
    for &(c, o, rx, ry) in &[
        ((0.0f32, 0.0f32), (0.0f32, 0.0f32), 0.0f32, 4.0f32),
        ((0.0, 0.0), (0.0, 0.0), 4.0, 0.0),
        ((f32::NAN, 0.0), (0.0, 0.0), 4.0, 4.0),
        ((0.0, 0.0), (0.0, 0.0), f32::INFINITY, 4.0),
        ((0.0, 0.0), (f32::NEG_INFINITY, 0.0), 4.0, 4.0),
    ] {
        for ext in [Extend::Clamp, Extend::Wrap, Extend::Mirror] {
            let ramp = Ramp::radial(&id, None, c, o, rx, ry, &stops, Gamma::Srgb, ext).unwrap();
            assert_eq!(ramp.tex.len(), 1, "degenerate {c:?} {o:?} {rx} {ry} ext {ext:?}");
            let want = match ext {
                Extend::Clamp => oracle_post(blue, Gamma::Srgb),
                _ => oracle_fill_span(&ramp_stops(&stops, Gamma::Srgb).0, 1, Gamma::Srgb)[0],
            };
            assert_eq!(ramp.tex[0], want, "constant texel {c:?} {o:?} {rx} {ry} ext {ext:?}");
            total += 1;
        }
    }
    assert!(total >= 75, "coverage {total}");
}

/// A radial gradient fill samples exactly: the pixel center mapped by the inverted
/// parallelogram matrix over N, u the length floored at the half texel — or the focal quadratic
/// with its guards — floored to the signed 24.8 texel and fraction, the extend-mode texels
/// lerped downward. The oracle replicates the measured arithmetic's exact f32 operation order
/// independently and compares every pixel.
#[test]
fn radial_gradient_sampling_is_exact() {
    let texels_of = |stops: &[Stop], gamma: Gamma, ext: Extend, tn: u16| -> Vec<[u8; 4]> {
        let (st, _, last) = ramp_stops(stops, gamma);
        match ext {
            Extend::Clamp if tn == 1 => vec![oracle_post(last, gamma)],
            Extend::Clamp => {
                let mut t = oracle_fill_span(&st, tn.saturating_sub(1), gamma);
                t.push(oracle_post(last, gamma));
                t
            }
            Extend::Wrap | Extend::Mirror => oracle_fill_span(&st, tn, gamma),
        }
    };
    let lerp_texels = |tex: &[[u8; 4]], u: f32, ext: Extend| -> [u8; 4] {
        let n = tex.len();
        let pos = u * n as f32 - 0.5;
        let fixed = (pos * 256.0).floor();
        let q = fixed as i64;
        let (whole, w) = {
            let [fraction, ..] = q.to_le_bytes();
            (q >> 8, u32::from(fraction))
        };
        let c0 = tex[oracle_extend_index(ext, whole, n)];
        let c1 = tex[oracle_extend_index(ext, whole + 1, n)];
        [0, 1, 2, 3].map(|k| {
            let sample = u32::from(c0[k]) * (256 - w) + u32::from(c1[k]) * w;
            u8::try_from(sample >> 8).unwrap_or_default()
        })
    };
    let decode = |out: &[String]| -> Vec<Vec<[u8; 4]>> {
        let start = out.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
        out[start..].iter().map(|row| {
            (0..row.len() / 8).map(|k| {
                (0..4).map(|cix| u8::from_str_radix(&row[k * 8 + cix * 2..k * 8 + cix * 2 + 2], 16).unwrap()).collect::<Vec<u8>>().try_into().unwrap()
            }).collect()
        }).collect()
    };
    let red = Stop { pos: 0.0, c: [1.0, 0.0, 0.0, 1.0] };
    let blue = Stop { pos: 1.0, c: [0.0, 0.0, 1.0, 1.0] };
    let stops = vec![red, blue];
    let sizing = |len: f32, ext: Extend| -> u16 {
        let sz = len.clamp(0.0, 1024.0);
        let fl = sz.floor() as u16;
        let cnt = match ext { Extend::Clamp => fl.saturating_add(1), _ => fl.max(1) };
        cnt.next_power_of_two().min(1024)
    };
    let mut checked = 0usize;
    // centered circular and elliptic gradients, including centers exactly on pixel centers
    for &(cx0, cy0, rx, ry) in &[(4.0f32, 4.0f32, 4.0f32, 4.0f32), (8.0, 4.0, 6.0, 3.0), (4.0, 4.0, 2.5, 5.5), (0.0, 0.0, 8.0, 8.0), (3.5, 3.5, 4.0, 4.0), (3.5, 3.5, 2.0, 2.0)] {
        for ext in [Extend::Clamp, Extend::Wrap, Extend::Mirror] {
            let ename = match ext { Extend::Clamp => "clamp", Extend::Wrap => "wrap", Extend::Mirror => "mirror" };
            let out = run(&format!("d2target 8 8
d2aa aliased
d2grad 0 0 8 8 rad 22 {ename} {cx0} {cy0} 0 0 {rx} {ry} 2 0 255 0 0 255 1 0 0 255 255
d2read
"));
            let frame = decode(&out);
            let dist = |a: P, b: P| ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
            let len = dist((cx0, cy0), (cx0 + rx, cy0)).max(dist((cx0, cy0), (cx0, cy0 + ry)));
            let tn = sizing(len, ext);
            if tn == 1 { continue; }
            let tex = texels_of(&stops, Gamma::Srgb, ext, tn);
            let s1 = match ext { Extend::Clamp => f32::from(tn.saturating_sub(1)), _ => f32::from(tn) };
            let m = oracle_radial_matrix((cx0, cy0), (cx0 + rx, cy0), (cx0, cy0 + ry), s1, tn, ext == Extend::Clamp);
            let h = 0.5 / f32::from(tn);
            let mut compared = 0usize;
            let mut varied = false;
            let mut first = None;
            for (y, row) in frame.iter().enumerate() {
                for (x, &px) in row.iter().enumerate() {
                    let (pxx, pyy) = oracle_radial_point(&m, true, x, y);
                    let u = (pxx * pxx + pyy * pyy).sqrt().max(h);
                    let want = lerp_texels(&tex, u, ext);
                    assert_eq!(px, want, "pixel {x},{y} radial {cx0},{cy0} r {rx},{ry} {ename}");
                    compared += 1;
                    if let Some(f) = first { varied |= px != f; } else { first = Some(px); }
                }
            }
            assert_eq!(compared, 64, "every pixel compared");
            assert!(varied, "the radial gradient genuinely varies");
            checked += 1;
        }
    }
    assert!(checked >= 15, "coverage {checked}");
    // focal offsets inside and outside the ellipse, in every extend mode
    let mut focal_checked = 0usize;
    let mut orderings_total = 0usize;
    let idm: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let rot90: [f32; 6] = [0.0, 1.0, -1.0, 0.0, 8.0, 0.0];
    let shear: [f32; 6] = [1.0, 0.5, -0.25, 1.0, 2.0, 1.0];
    for &(cx0, cy0, ox, oy, rx, ry, exix, brush, target) in &[
        (4.0f32, 4.0f32, 1.0f32, 0.5f32, 4.0f32, 4.0f32, 0usize, idm, idm),
        (4.0, 4.0, -1.5, 1.0, 4.0, 4.0, 1, idm, idm),
        (4.0, 4.0, 3.5, 0.0, 4.0, 4.0, 2, idm, idm),
        (4.0, 4.0, 5.0, 0.5, 4.0, 4.0, 0, idm, idm),
        (4.0, 4.0, 6.0, -3.0, 4.0, 4.0, 1, idm, idm),
        (4.0, 4.0, -0.5, 3.5, 4.0, 4.0, 2, idm, idm),
        (4.0, 4.0, -0.5, -0.5, 4.0, 4.0, 0, idm, idm),
        // guard-probing geometries found by exhaustive arithmetic scanning: a flat ellipse
        // whose tangent-direction samples overflow the focal limit, a small one whose
        // shrunk focus crosses pixel centers, a thin tall one with negative denominators
        (4.8538976, 6.2855372, -0.36747307, -0.9034693, 6.0708027, 0.905192, 1, idm, idm),
        (2.9320855, 7.6319914, -2.458057, -0.5666256, 1.3334291, 2.3119342, 1, idm, idm),
        (7.7904267, 0.67885154, -0.6287977, -1.8426464, 0.6445317, 8.353459, 0, idm, idm),
        // rotated and sheared brush transforms exercise the construction mapping and the
        // brush-then-target focus normalization
        (4.0, 4.0, 1.0, 0.5, 3.0, 2.0, 0, rot90, idm),
        (4.0, 4.0, -1.0, 1.0, 3.0, 2.0, 1, rot90, idm),
        (4.0, 4.0, 1.5, -0.5, 3.0, 2.0, 2, shear, idm),
        (4.0, 4.0, 0.5, 0.5, 2.5, 2.5, 0, shear, idm),
        // steep cancellation: tiny rotated radii give opposing inverse slopes beyond 2^15,
        // a distant focus keeps the ramp sized — the evaluation order becomes observable
        (4.0, 4.0, 2.0826554, 1.6593656, 3.5905833e-5, 4.4993724e-5, 1, [-0.6767806, -0.5213843, -0.8460627, -0.7808503, 0.0, 0.0], idm),
        // non-identity target transforms: the construction composes brush then target, the
        // focus normalizes through target followed by the device-to-ramp matrix — scaled
        // and translated so the fill rectangle still covers the target
        (3.0, 3.0, 1.0, 0.5, 2.5, 2.0, 0, idm, [1.5, 0.0, 0.0, 1.5, 2.0, 1.0]),
        (3.0, 3.0, -1.0, 1.0, 2.5, 2.0, 1, rot90, [1.5, 0.0, 0.0, 1.5, 2.0, 1.0]),
        (3.0, 3.0, 0.5, -0.5, 2.0, 2.0, 2, shear, [1.1, 0.3, -0.2, 1.4, 2.0, 1.0]),
    ] {
        let ext = [Extend::Clamp, Extend::Wrap, Extend::Mirror][exix];
        let ename = match ext { Extend::Clamp => "clamp", Extend::Wrap => "wrap", Extend::Mirror => "mirror" };
        let bm = brush.map(|v| format!("{v} ")).concat();
        let tm_str = target.map(|v| format!("{v} ")).concat();
        let xform = if target == idm { String::new() } else { format!("d2xform {tm_str}
") };
        let out = run(&format!("d2target 16 16
d2aa aliased
{xform}d2grad -8 -8 24 24 rad 22 {ename} {cx0} {cy0} {ox} {oy} {rx} {ry} 2 0 255 0 0 255 1 0 0 255 255 1 {bm}
d2read
"));
        let frame = decode(&out);
        // construction points mapped through w = mul(brush, target)
        let w = oracle_mul(&brush, &target);
        let c0m = oracle_radial_map(&w, cx0, cy0);
        let pxm = oracle_radial_map(&w, cx0 + rx, cy0);
        let pym = oracle_radial_map(&w, cx0, cy0 + ry);
        let pom = oracle_radial_map(&w, cx0 + ox, cy0 + oy);
        let dist = |a: P, b: P| ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
        let mx = |a: f32, b: f32| if a > b { a } else { b };
        let len = mx(mx(dist(c0m, pxm), dist(c0m, pym)), dist(c0m, pom));
        let tn = sizing(len, ext);
        if tn == 1 { continue; }
        let tex = texels_of(&stops, Gamma::Srgb, ext, tn);
        let s1 = match ext { Extend::Clamp => f32::from(tn.saturating_sub(1)), _ => f32::from(tn) };
        let m = oracle_radial_matrix(c0m, pxm, pym, s1, tn, false);
        let h = 0.5 / f32::from(tn);
        let rr = s1 / f32::from(tn);
        // the focus realized in normalized coordinates: brush-transformed, then mapped by the
        // target transform followed by the device-to-ramp matrix — identity target here
        let (fx, fy) = oracle_apply(&brush, cx0 + ox, cy0 + oy);
        let tm = oracle_mul(&target, &m);
        let ou = oracle_apply(&tm, fx, fy).0;
        let ov = oracle_apply(&tm, fx, fy).1;
        let kk = 1.0 - 0.5 / s1.ceil();
        let inside = f64::from(rr * rr) - 1e-6 > f64::from(ou * ou + ov * ov);
        let fok = (ou * kk, ov * kk);
        let [ma, mb, mc, md, _, _] = m;
        let steep = ma * mc < 0.0 && mb * md < 0.0
            && ma.abs().max(mc.abs()) >= 32768.0
            && mb.abs().max(md.abs()) >= 32768.0;
        let mut compared = 0usize;
        let mut orderings = 0usize;
        for (y, row) in frame.iter().enumerate() {
            for (x, &px) in row.iter().enumerate() {
                if steep {
                    let cx = x as f32 + 0.5;
                    let cy = y as f32 + 0.5;
                    let first = (ma * cx + (mc * cy + m[4]), mb * cx + (md * cy + m[5]));
                    let second = ((ma * cx + mc * cy) + m[4], (mb * cx + md * cy) + m[5]);
                    orderings += usize::from(first != second);
                }
                let (pxx, pyy) = oracle_radial_point(&m, steep, x, y);
                let (dx, dy) = (pxx - ou, pyy - ov);
                let t = dx * ov + dy * -ou;
                let cr = t * t;
                let dd = dx * dx + dy * dy;
                let disc = (rr * rr) * dd - cr;
                let num = rr * dd + rr * dd;
                let den = (4.0 * disc).sqrt() - ((ou * dx + ou * dx) + (ov * dy + ov * dy));
                let u = num / den;
                let (ex, ey) = (pxx - fok.0, pyy - fok.1);
                let near = ex * ex + ey * ey < h * h;
                let w = if u > 32768.0 { 1.0 } else { u };
                let alt = if u < 0.0 && !inside { 1.0 - h } else { h };
                let mut u = if u < h { alt } else { w };
                if disc < 0.0 {
                    u = 1.0 - h;
                }
                if near {
                    u = h;
                }
                let want = lerp_texels(&tex, u, ext);
                assert_eq!(px, want, "pixel {x},{y} focal {ox},{oy} {ename}");
                compared += 1;
            }
        }
        assert_eq!(compared, 256);
        focal_checked += 1;
        orderings_total += orderings;
    }
    assert!(focal_checked >= 6, "focal coverage {focal_checked}");
    assert!(orderings_total > 0, "the steep geometry distinguishes the evaluation order");
}


/// The layer's byte arithmetic is exact: the opacity scale is the WARP byte product
/// (t + (t >> 8) + 128) >> 8 with t = x k over every byte and every scale, and source-over
/// divides the inverse-alpha product by 255 with the (p + 127) rounding over every source
/// alpha, source byte and destination byte. The oracle reimplements both independently.
#[test]
fn layer_byte_arithmetic_is_exhaustive() {
    let oracle_mul = |x: u8, k: u32| -> u8 {
        let t = u64::from(x) * u64::from(k);
        ((t + (t >> 8) + 128) >> 8) as u8
    };
    for x in 0..=255u8 {
        for k in 0..=255u32 {
            let got = mul8([x, x, x, x], k);
            let want = oracle_mul(x, k);
            assert_eq!(got, [want; 4], "mul8 {x} {k}");
        }
    }
    let oracle_over = |s: [u8; 4], d: [u8; 4]| -> [u8; 4] {
        let inv = 255u32 - u32::from(s[3]);
        [0, 1, 2, 3].map(|i| {
            let back = (u32::from(d[i]) * inv + 127) / 255;
            (u32::from(s[i]) + back).min(255) as u8
        })
    };
    let mut checked = 0usize;
    for sa in 0..=255u8 {
        for sb in 0..=255u8 {
            for db in 0..=255u8 {
                let s = [sb, sb, sb, sa];
                let d = [db, db, db, db];
                assert_eq!(over(s, d), oracle_over(s, d), "over sa {sa} sb {sb} db {db}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 256 * 256 * 256, "every source alpha, byte and destination byte");
}


/// An unmasked layer composites exactly at pop: content drawn on the transparent surface,
/// each pixel inside the outward-rounded content bounds scaled by the opacity byte
/// (o . 255 rounded half to even, clamped) with the WARP byte product and put over the saved
/// background. The oracle composites independently per pixel and compares every pixel.
#[test]
fn layer_pop_compositing_is_exact() {
    let decode = |out: &[String]| -> Vec<Vec<[u8; 4]>> {
        let start = out.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
        out[start..].iter().map(|row| {
            (0..row.len() / 8).map(|k| {
                (0..4).map(|cix| u8::from_str_radix(&row[k * 8 + cix * 2..k * 8 + cix * 2 + 2], 16).unwrap()).collect::<Vec<u8>>().try_into().unwrap()
            }).collect()
        }).collect()
    };
    let opacity_byte = |o: f32| -> u32 { (o * 255.0).round_ties_even().clamp(0.0, 255.0) as u32 };
    let mut cases = 0usize;
    for &(l, t, r, b) in &[(0.0f32, 0.0f32, 8.0f32, 8.0f32), (2.0, 1.0, 6.0, 5.0), (1.5, 0.5, 7.5, 6.5), (-2.0, -2.0, 4.0, 4.0), (4.0, 4.0, 12.0, 12.0), (1.0, 1.0625, 5.0, 5.0625), (2.1875, 0.9375, 6.1875, 4.9375)] {
        for o in [0.0f32, 0.3, 0.5, 1.0, 0.7, 0.003921569, 0.5019608, 0.2509804, 0.7490196, 1.5, -0.5] {
            let out = run(&format!("d2target 8 8
d2aa aliased
d2clear 60 120 180 255
d2layer {l} {t} {r} {b} {o}
d2fill 1 1 7 7 200 40 90 160
d2poplayer
d2read
"));
            let frame = decode(&out);
            let k = opacity_byte(o);
            let (bl, bt) = ((l.floor() as isize).max(0), (t.floor() as isize).max(0));
            let (br, bb) = ((r.ceil() as isize).min(8), (b.ceil() as isize).min(8));
            let mut inside = 0usize;
            let mut outside = 0usize;
            for (y, row) in frame.iter().enumerate() {
                for (x, &px) in row.iter().enumerate() {
                    let below = [180, 120, 60, 255];
                    let in_rect = x >= 1 && x < 7 && y >= 1 && y < 7;
                    let in_surface = (x as isize) >= bl && (x as isize) < br && (y as isize) >= bt && (y as isize) < bb;
                    // coverage of the content rectangle, replicating the proven fill law's
                    // integer edge walk: vertices snapped as ceil(16 v - 8) + 7, the walk in
                    // eighths, each pixel counting its 64 grid positions
                    let snap = |v: f32| ((16.0 * v - 8.0).ceil() as i64) + 7;
                    let ceil_div = |aa: i128, bb: i128| -(-aa).div_euclid(bb);
                    let n = {
                        let edges = [(snap(l), snap(t), snap(l), snap(b), -1i32), (snap(r), snap(t), snap(r), snap(b), 1i32)];
                        let mut count = 0u32;
                        for row in (y as i128) * 8..(y as i128) * 8 + 8 {
                            let mut active = Vec::new();
                            for &(ex0, ey0, ex1, ey1, d) in &edges {
                                let (x0, y0, x1, y1) = (i128::from(ex0) * 8, i128::from(ey0) * 8, i128::from(ex1) * 8, i128::from(ey1) * 8);
                                let (ys, ye) = (ceil_div(y0, 16), ceil_div(y1, 16));
                                if ys <= row && row < ye {
                                    let dy = y1 - y0;
                                    let num = x0 * dy + (16 * row - y0) * (x1 - x0);
                                    active.push((ceil_div(num, 16 * dy), d));
                                }
                            }
                            active.sort();
                            let mut w = 0i32;
                            for k in 0..active.len().saturating_sub(1) {
                                w += active[k].1;
                                if w != 0 {
                                    for xx in active[k].0..active[k + 1].0 {
                                        if xx >> 3 == x as i128 {
                                            count += 1;
                                        }
                                    }
                                }
                            }
                        }
                        count
                    };
                    let coverage = ((n * 4 * 255 + 0x7f) >> 8) as u32;
                    let want = if in_surface {
                        let source = if in_rect {
                        // the solid fill premultiplies: channels times the normalized alpha, rounded
                        let af = 160.0f32 / 255.0;
                        let ch = |v: f32| ((v / 255.0) * af * 255.0).round_ties_even() as u8;
                        [ch(90.0), ch(40.0), ch(200.0), (af * 255.0).round_ties_even() as u8]
                    } else {
                        [0, 0, 0, 0]
                    };
                        over(mul8(mul8(source, k), coverage), below)
                    } else {
                        below
                    };
                    assert_eq!(px, want, "pixel {x},{y} rect {l},{t},{r},{b} opacity {o}");
                    if in_surface { inside += 1; } else { outside += 1; }
                }
            }
            assert!(inside > 0, "surface nonempty");
            cases += 1;
            let _ = outside;
        }
    }
    assert!(cases >= 20, "coverage {cases}");
}

/// A solid opacity brush combines exactly: the brush alpha byte over 255, the brush opacity
/// and the layer opacity clamped individually to [0, 1], multiplied in that order in f32,
/// converted to the opacity byte once. The oracle replicates the combination and compares
/// every pixel of the pop.
#[test]
fn layer_solid_opacity_brush_is_exact() {
    let decode = |out: &[String]| -> Vec<Vec<[u8; 4]>> {
        let start = out.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
        out[start..].iter().map(|row| {
            (0..row.len() / 8).map(|k| {
                (0..4).map(|cix| u8::from_str_radix(&row[k * 8 + cix * 2..k * 8 + cix * 2 + 2], 16).unwrap()).collect::<Vec<u8>>().try_into().unwrap()
            }).collect()
        }).collect()
    };
    let mut checked = 0usize;
    for &(alpha, bo, lo) in &[(255u32, 1.0f32, 1.0f32), (128, 1.0, 1.0), (255, 0.5, 1.0), (255, 1.0, 0.5), (200, 0.7, 0.9), (255, 1.5, 0.8), (255, 0.6, -0.5), (64, 0.5, 0.5), (17, 0.9209605, 0.7983992), (23, 0.7438719, 0.905953)] {
        // the solid brush frame composes with the combined byte
        let combined = run(&format!("d2target 4 4
d2aa aliased
d2clear 0 0 255 255
d2layer 0 0 4 4 {lo} solid 10 20 30 {alpha} {bo}
d2fill 0 0 4 4 255 0 0 255
d2poplayer
d2read
"));
        let plain = run(&format!("d2target 4 4
d2aa aliased
d2clear 0 0 255 255
d2layer 0 0 4 4 {lo}
d2fill 0 0 4 4 255 0 0 255
d2poplayer
d2read
"));
        let af = alpha as f32 / 255.0;
        let o = (af * bo.clamp(0.0, 1.0)) * lo.clamp(0.0, 1.0);
        let k = (o * 255.0).round_ties_even().clamp(0.0, 255.0) as u32;
        let frame = decode(&combined);
        let below = [255, 0, 0, 255];
        let af2 = 1.0f32;
        let ch = |v: f32| ((v / 255.0) * af2 * 255.0).round_ties_even() as u8;
        let source = [ch(0.0), ch(0.0), ch(255.0), (af2 * 255.0).round_ties_even() as u8];
        for (y, row) in frame.iter().enumerate() {
            for (x, &px) in row.iter().enumerate() {
                let coverage = 255u32;
                let want = over(mul8(mul8(source, k), coverage), below);
                assert_eq!(px, want, "pixel {x},{y} alpha {alpha} bo {bo} lo {lo}");
            }
        }
        // decisiveness: the plain layer without the brush differs whenever the combined byte does
        let plain_k = ((lo * 255.0).round_ties_even().clamp(0.0, 255.0)) as u32;
        if k != plain_k && alpha != 255 {
            assert_ne!(decode(&combined), decode(&plain), "brush decisive alpha {alpha} bo {bo} lo {lo}");
        }
        checked += 1;
    }
    assert!(checked >= 7, "coverage {checked}");
}

fn hfd_halve_oracle<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Shr<i32, Output = T>>(e: &mut [T; 4]) {
    let [a, b, c, d] = *e;
    let c = (c + d) >> 3;
    *e = [a, (b - c) >> 1, c, d >> 2];
}
fn hfd_step_oracle<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T>>(e: &mut [T; 4]) {
    let [a, b, c, d] = *e;
    *e = [a + b, b + c, c + (c - d), c];
}
fn hfd32_oracle(p: [(i64, i64); 4], clip: [i64; 4]) -> Option<Vec<(i64, i64)>> {
    const INITIAL: i64 = 10;
    const ADDITIONAL: i64 = 3;
    const SHIFT: i64 = INITIAL + ADDITIONAL;
    const MAX_ERROR: i64 = 24 << ((2 * INITIAL) / 3);
    const INITIAL_TEST: i64 = 24 << INITIAL;
    const TEST: i64 = INITIAL_TEST << ADDITIONAL;
    #[derive(Clone, Copy)]
    struct H {
        e: [i64; 4],
    }
    impl H {
        fn init(p1: i64, p2: i64, p3: i64, p4: i64) -> Option<H> {
            let mut h = H { e: [p1 << INITIAL, (p4 - p1) << INITIAL, 6 * (p2 - p3 - p3 + p4), 6 * (p1 - p2 - p2 + p3)] };
            if h.err() >= MAX_ERROR {
                return None;
            }
            h.e[2] <<= INITIAL;
            h.e[3] <<= INITIAL;
            Some(h)
        }
        fn err(&self) -> i64 {
            self.e[2].abs().max(self.e[3].abs())
        }
        fn parent4(&self) -> i64 {
            self.e[3].abs().max((self.e[2] + self.e[2] - self.e[3]).abs())
        }
        fn value(&self) -> i64 {
            (self.e[0] + (1 << (SHIFT - 1))) >> SHIFT
        }
        fn lazy(&mut self, shift: i64) {
            self.e[2] = (self.e[2] + self.e[3]) >> 1;
            self.e[1] = (self.e[1] - (self.e[2] >> shift)) >> 1;
        }
        fn steady(&mut self, shift: i64) {
            self.e[0] <<= ADDITIONAL;
            self.e[1] <<= ADDITIONAL;
            let l = shift - ADDITIONAL;
            if l < 0 {
                self.e[2] <<= -l;
                self.e[3] <<= -l;
            } else {
                self.e[2] >>= l;
                self.e[3] >>= l;
            }
        }
        fn halve(&mut self) {
            hfd_halve_oracle(&mut self.e);
        }
        fn double(&mut self) {
            self.e[1] += self.e[1] + self.e[2];
            self.e[3] <<= 2;
            self.e[2] = (self.e[2] << 3) - self.e[3];
        }
    }
    let xs = p.map(|q| q.0);
    let ys = p.map(|q| q.1);
    let bound = [xs.into_iter().min()? - 16, ys.into_iter().min()? - 16, xs.into_iter().max()? + 16, ys.into_iter().max()? + 16];
    let rel = p.map(|q| (q.0 - bound[0], q.1 - bound[1]));
    if rel.iter().any(|q| (q.0 | q.1) & 0xffff_c000 != 0) {
        return None;
    }
    let mut x = H::init(rel[0].0, rel[1].0, rel[2].0, rel[3].0)?;
    let mut y = H::init(rel[0].1, rel[1].1, rel[2].1, rel[3].1)?;
    let mut steps: i64 = 1;
    let mut shift = 0;
    if bound[0] < clip[2] && bound[1] < clip[3] && bound[2] > clip[0] && bound[3] > clip[1] {
        loop {
            let test = INITIAL_TEST << shift;
            if x.err() <= test && y.err() <= test {
                break;
            }
            shift += 2;
            x.lazy(shift);
            y.lazy(shift);
            steps <<= 1;
        }
    }
    x.steady(shift);
    y.steady(shift);
    hfd_step_oracle(&mut x.e);
    hfd_step_oracle(&mut y.e);
    steps -= 1;
    let mut out = Vec::new();
    loop {
        out.push((x.value() + bound[0], y.value() + bound[1]));
        if steps == 0 {
            return Some(out);
        }
        if x.err().max(y.err()) > TEST {
            x.halve();
            y.halve();
            steps <<= 1;
        }
        while steps & 1 == 0 && x.parent4() <= TEST >> 2 && y.parent4() <= TEST >> 2 {
            x.double();
            y.double();
            steps >>= 1;
        }
        steps -= 1;
        hfd_step_oracle(&mut x.e);
        hfd_step_oracle(&mut y.e);
    }
}
fn hfd64_oracle(p: [(i64, i64); 4], clip: [i64; 4]) -> Vec<(i64, i64)> {
    const FRACTION: i64 = 28;
    const ERROR_HIGH: i128 = ((6 * (1i128 << 15)) >> (32 - FRACTION)) << 32;
    const ERROR_LOW: i128 = 3i128 << 31;
    #[derive(Clone, Copy)]
    struct H {
        e: [i128; 4],
    }
    impl H {
        fn init(p1: i64, p2: i64, p3: i64, p4: i64) -> H {
            let (p1, p2, p3, p4) = (i128::from(p1), i128::from(p2), i128::from(p3), i128::from(p4));
            let e2 = p2 - p3 - p3 + p4;
            let e3 = p1 - p2 - p2 + p3;
            H { e: [p1 << FRACTION, (p4 - p1) << FRACTION, (3 * e2) << (FRACTION + 1), (3 * e3) << (FRACTION + 1)] }
        }
        fn err(&self) -> i128 {
            self.e[2].abs().max(self.e[3].abs())
        }
        fn parent(&self) -> i128 {
            (self.e[3] << 2).abs().max(((self.e[2] << 3) - (self.e[3] << 2)).abs())
        }
        fn value(&self) -> i64 {
            ((self.e[0] + (1 << (FRACTION - 1))) >> FRACTION) as i64
        }
        fn untransform(&self) -> [i64; 4] {
            let e = self.e;
            let p2 = e[1] * 3;
            let mut p1 = p2 * 2 - e[2];
            let mut p2 = p1 * 2 - e[3];
            p1 -= e[3] * 2;
            p1 /= 18;
            p2 /= 18;
            p1 += e[0];
            p2 += e[0];
            let p3 = e[0] + e[1];
            let r = |v: i128| ((v + (1 << (FRACTION - 1))) >> FRACTION) as i64;
            [r(e[0]), r(p1), r(p2), r(p3)]
        }
        fn halve(&mut self) {
            hfd_halve_oracle(&mut self.e);
        }
        fn double(&mut self) {
            self.e[1] = (self.e[1] << 1) + self.e[2];
            self.e[3] <<= 2;
            self.e[2] = (self.e[2] << 3) - self.e[3];
        }
    }
    let mut xh = H::init(p[0].0, p[1].0, p[2].0, p[3].0);
    let mut yh = H::init(p[0].1, p[1].1, p[2].1, p[3].1);
    let mut high: i64 = 1;
    while xh.err() > ERROR_HIGH || yh.err() > ERROR_HIGH {
        high <<= 1;
        xh.halve();
        yh.halve();
    }
    let (mut xl, mut yl) = (xh, yh);
    let mut low: i64 = 0;
    let mut out = Vec::new();
    loop {
        if low == 0 {
            let (ax, ay) = (xh.untransform(), yh.untransform());
            xl = H::init(ax[0], ax[1], ax[2], ax[3]);
            yl = H::init(ay[0], ay[1], ay[2], ay[3]);
            low = 1;
            let bound = [ax.into_iter().min().unwrap_or(0) - 16, ay.into_iter().min().unwrap_or(0) - 16, ax.into_iter().max().unwrap_or(0) + 16, ay.into_iter().max().unwrap_or(0) + 16];
            if bound[0] < clip[2] && bound[1] < clip[3] && bound[2] > clip[0] && bound[3] > clip[1] {
                while xl.err() > ERROR_LOW || yl.err() > ERROR_LOW {
                    low <<= 1;
                    xl.halve();
                    yl.halve();
                }
            }
            high -= 1;
            if high != 0 {
                hfd_step_oracle(&mut xh.e);
                hfd_step_oracle(&mut yh.e);
                if xh.err() > ERROR_HIGH || yh.err() > ERROR_HIGH {
                    high <<= 1;
                    xh.halve();
                    yh.halve();
                }
                while high & 1 == 0 && xh.parent() <= ERROR_HIGH && yh.parent() <= ERROR_HIGH {
                    xh.double();
                    yh.double();
                    high >>= 1;
                }
            }
        }
        hfd_step_oracle(&mut xl.e);
        hfd_step_oracle(&mut yl.e);
        out.push((xl.value(), yl.value()));
        low -= 1;
        if low == 0 && high == 0 {
            return out;
        }
        if xl.err() > ERROR_LOW || yl.err() > ERROR_LOW {
            low <<= 1;
            xl.halve();
            yl.halve();
        }
        while low & 1 == 0 && xl.parent() <= ERROR_LOW && yl.parent() <= ERROR_LOW {
            xl.double();
            yl.double();
            low >>= 1;
        }
    }
}
/// The fill's cubic flattening is WPF's Bezier32 forward differences in fixed point, falling
/// back to Bezier64 where the 32-bit recurrence cannot hold the curve. The oracle replicates
/// both recurrences independently from the clause: the initial halving to the tolerance, the
/// adaptive halving and doubling walk, and the coarse-then-fine two-level subdivision of the
/// 64-bit path, compared bit-for-bit over a lattice of curved, straight, cusped, degenerate
/// and out-of-range cubics.
#[test]
fn curve_fill_flattening_is_bit_exact() {
    let clip = [8, 8, 16 * 20 + 8, 16 * 20 + 8];
    let mut lattice: Vec<[(i64, i64); 4]> = Vec::new();
    // structured: straight, curved, cusped, degenerate
    for k in 0..6 {
        let v = (k * 40) as i64;
        lattice.push([(16, 16), (16 + v, 32), (48 + v, 96), (120, 120)]);
        lattice.push([(100, 100), (100, 100 + v), (100 + v, 100), (100, 100)]);
        lattice.push([(32, 32), (200, 32), (32, 200), (200, 200)]);
    }
    lattice.push([(16, 16), (16, 16), (16, 16), (16, 16)]);
    lattice.push([(1000, 16), (16, 1000), (1000, 1000), (16, 16)]);
    // entirely outside the clip on every side: the error-driven halving is skipped
    lattice.push([(2000, 16), (2100, 32), (2200, 96), (2300, 120)]);
    lattice.push([(16, 2000), (32, 2100), (96, 2200), (120, 2300)]);
    // out of the 14-bit range: Bezier32 cannot take them
    lattice.push([(20000, 16), (21000, 32), (22000, 96), (23000, 120)]);
    // exactly straight but spread into the 14-bit gap: zero curvature passes the init error,
    // so the range check is what rejects them
    lattice.push([(16, 16), (6016, 16), (12016, 16), (18016, 16)]);
    lattice.push([(16, 16), (16, 6016), (16, 12016), (16, 18016)]);
    lattice.push([(16, 16), (17000, 17000), (32, 32), (100, 100)]);
    // pseudo-random within the scan range
    let mut seed = 0x12345678u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as i64
    };
    for _ in 0..40 {
        let m = (next() % 3 + 1) as i64;
        lattice.push([
            (next() % (200 * m), next() % (200 * m)),
            (next() % (200 * m), next() % (200 * m)),
            (next() % (200 * m), next() % (200 * m)),
            (next() % (200 * m), next() % (200 * m)),
        ]);
    }
    let mut checked = 0usize;
    let mut fell_back = 0usize;
    for q in lattice {
        assert_eq!(hfd32(q, clip), hfd32_oracle(q, clip), "hfd32 {q:?}");
        checked += 1;
        if hfd32(q, clip).is_none() {
            fell_back += 1;
            assert_eq!(hfd64(q, clip), hfd64_oracle(q, clip), "hfd64 {q:?}");
        }
    }
    assert!(checked >= 50, "lattice {checked}");
    assert!(fell_back >= 1, "the lattice exercises the Bezier64 fallback");
}

/// A filled curve is the fill of its oracle-flattened polyline exactly: an antialiased ellipse
/// wide enough to force the Bezier64 fallback, flattened by the independent recurrence oracle
/// from the bit-proven cubic conversion, rebuilt as a line path at the inverse-snap
/// coordinates and filled identically pixel for pixel. The comparison end-to-end pins the
/// wiring of the flattening into the fill, including the fallback selection.
#[test]
fn curve_fill_integration_matches_oracle_flattening() {
    // a cubic blade sweeping 1200px out and back: its x spread of 19200+ sixteenths exceeds
    // the Bezier32 window, forcing the Bezier64 fallback, while the blade fills pixels in
    // the window. The oracle flattens it independently; a line path rebuilt at the
    // inverse-snap coordinates must fill pixel-for-pixel identically in both modes.
    let cubic = [(32.0f32, 32.0f32), (1200.0, -100.0), (-1000.0, 200.0), (32.0, 33.0)];
    let clip_aa = [8, 8, 16 * 64 + 8, 16 * 64 + 8];
    let clip_al = [0, 0, 16 * 64, 16 * 64];
    let build = |snap: fn(f32) -> i64, off: i64, clip: [i64; 4]| -> String {
        let snapped = [
            (snap(cubic[0].0), snap(cubic[0].1)),
            (snap(cubic[1].0), snap(cubic[1].1)),
            (snap(cubic[2].0), snap(cubic[2].1)),
            (snap(cubic[3].0), snap(cubic[3].1)),
        ];
        assert!(hfd32_oracle(snapped, clip).is_none(), "the blade must exceed the Bezier32 window");
        let flat = hfd64_oracle(snapped, clip);
        let inv = |v: i64| (v + off) as f32 / 16.0;
        let mut poly = vec![snapped[0]];
        poly.extend(flat.iter().copied());
        let mut path = format!("d2path 1 wind m {} {}", inv(poly[0].0), inv(poly[0].1));
        for &(x, y) in &poly[1..] {
            path.push_str(&format!(" {} {}", inv(x), inv(y)));
        }
        path.push_str(" z
");
        path
    };
    fn snap_aa(v: f32) -> i64 {
        ((16.0 * f64::from(v) - 8.0).ceil() as i64) + 7
    }
    fn snap_al(v: f32) -> i64 {
        (16.0 * f64::from(v) - 8.0).ceil() as i64
    }
    let cubic_text = format!("d2path 0 wind m {} {} c {} {} {} {} {} {} z
", cubic[0].0, cubic[0].1, cubic[1].0, cubic[1].1, cubic[2].0, cubic[2].1, cubic[3].0, cubic[3].1);
    let pixels = |out: &[String]| out.iter().skip_while(|l| !l.starts_with("px ")).cloned().collect::<Vec<_>>();
    let mut nonzero = 0usize;
    for (aa, snap, off, clip) in [("per", snap_aa as fn(f32) -> i64, 1, clip_aa), ("aliased", snap_al as fn(f32) -> i64, 8, clip_al)] {
        let path = build(snap, off, clip);
        let fill_curve = run(&format!("d2target 64 64
d2aa {aa}
{cubic_text}d2fillg 0 255 0 0 255
d2read
"));
        let fill_lines = run(&format!("d2target 64 64
d2aa {aa}
{path}d2fillg 1 255 0 0 255
d2read
"));
        assert_eq!(pixels(&fill_curve), pixels(&fill_lines), "aa {aa}");
        nonzero += pixels(&fill_curve).iter().skip(1).filter(|l| l.chars().any(|c| c != '0' && c != 'f')).count();
    }
    // the blade visibly fills pixels: the comparison is not vacuous
    let fill_curve = run(&format!("d2target 64 64
d2aa aliased
{cubic_text}d2fillg 0 255 0 0 255
d2read
"));
    let rows = pixels(&fill_curve);
    let filled = rows.iter().skip(1).flat_map(|r| r.bytes().collect::<Vec<_>>()).filter(|&b| b != b'0').count();
    assert!(filled >= 100, "blade coverage {filled}");
    let _ = nonzero;
}

/// The widener's pen arithmetic is exact: the half-width times the world 2x2 in f32, the
/// largest semi-axis Rmax by the singular-value formula in f32, circular when P00 == P11 and
/// P01 == -P10 else elliptic with row 0 negated when it turns over, rejection below the
/// (0.004 tol)^2 sum-of-squares or determinant, and the refinement R^2 (2 (1 - tol/Rmax)^2 - 1).
/// The independent oracle replicates the construction and the radius-vector transformations
/// bit-for-bit over a lattice of matrices, widths and tolerances.
#[test]
fn widen_pen_construction_is_exact() {
    use kikizake::model::d2dwiden::{make_pen, Shape};
    struct OraclePen {
        r: f64,
        refine: f64,
        circle: bool,
        m: [f64; 4],
        inv: [f64; 4],
    }
    let oracle = |m: [f32; 6], w: f32, tol: f64| -> Option<OraclePen> {
        let hw = w.abs() * 0.5;
        let pm = [hw * m[0], hw * m[1], hw * m[2], hw * m[3]];
        let rmax = if pm[1] == 0.0 && pm[2] == 0.0 {
            let (a, b) = (pm[0].abs(), pm[3].abs());
            if a.is_nan() || b.is_nan() { f32::NAN } else { a.max(b) }
        } else {
            let a = pm[0] * pm[0] + pm[1] * pm[1];
            let b = pm[0] * pm[2] + pm[3] * pm[1];
            let c = pm[3] * pm[3] + pm[2] * pm[2];
            let s = (((b * 4.0) * b) + (a - c) * (a - c)).sqrt();
            ((s + (c + a)) * 0.5).sqrt()
        };
        let rmax = f64::from(rmax);
        let p = pm.map(f64::from);
        let eps2 = (0.004 * tol) * (0.004 * tol);
        if p[0] == p[3] && p[1] == -p[2] {
            let n2 = p[1] * p[1] + p[0] * p[0];
            if !(n2 >= eps2) {
                return None;
            }
            let r = n2.sqrt();
            let rr = r * r;
            let refine = if tol > rmax { rr * -2.0 } else { let g = 1.0 - tol / rmax; rr * (((g + g) * g) - 1.0) };
            return Some(OraclePen { r, refine, circle: true, m: [0.0; 4], inv: [0.0; 4] });
        }
        let n2 = (p[1] * p[1] + p[0] * p[0]) + (p[3] * p[3] + p[2] * p[2]);
        let mut det = p[3] * p[0] - p[1] * p[2];
        if !(n2 >= eps2) || !(det.abs() >= eps2) {
            return None;
        }
        let mut mm = p;
        if det < 0.0 {
            mm[0] = -mm[0];
            mm[1] = -mm[1];
            det = -det;
        }
        let inv = 1.0 / det;
        let invm = [mm[3] * inv, (-mm[1]) * inv, (-mm[2]) * inv, inv * mm[0]];
        let r = 1.0;
        let rr = r * r;
        let refine = if tol > rmax { rr * -2.0 } else { let g = 1.0 - tol / rmax; rr * (((g + g) * g) - 1.0) };
        Some(OraclePen { r, refine, circle: false, m: mm, inv: invm })
    };
    let oracle_rad = |pen: &OraclePen, v: (f64, f64)| -> (f64, f64) {
        let u = if pen.circle { v } else { ((v.1 * pen.inv[2]) + (v.0 * pen.inv[0]), (v.1 * pen.inv[3]) + (v.0 * pen.inv[1])) };
        let f = pen.r / ((u.1 * u.1) + (u.0 * u.0)).sqrt();
        (u.0 * f, u.1 * f)
    };
    let oracle_off = |pen: &OraclePen, rad: (f64, f64)| -> (f64, f64) {
        let q = (-rad.1, rad.0);
        if pen.circle { q } else { ((q.0 * pen.m[0]) + (q.1 * pen.m[2]), (q.1 * pen.m[3]) + (q.0 * pen.m[1])) }
    };
    let matrices: Vec<[f32; 6]> = vec![
        [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        [2.0, 0.0, 0.0, 0.5, 0.0, 0.0],
        [0.0, 1.0, -1.0, 0.0, 0.0, 0.0],
        [1.0, 0.5, 0.25, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        [0.6, 0.8, -0.8, 0.6, 0.0, 0.0],
        [3.0, 1.0, 1.0, 3.0, 0.0, 0.0],
        [0.001, 0.0, 0.0, 0.001, 0.0, 0.0],
    ];
    let mut checked = 0usize;
    let mut elliptic = 0usize;
    let mut rejected = 0usize;
    for m in matrices {
        for w in [1.0f32, 2.5, -3.0, 0.01] {
            for tol in [0.25f64, 0.1, 1.0, 100.0] {
                let got = make_pen(&m, w, tol).unwrap();
                let want = oracle(m, w, tol);
                match (&got, &want) {
                    (None, None) => {
                        rejected += 1;
                    }
                    (Some(g), Some(o)) => {
                        assert_eq!(g.r.to_bits(), o.r.to_bits(), "r {m:?} {w} {tol}");
                        assert_eq!(g.refine.to_bits(), o.refine.to_bits(), "refine {m:?} {w} {tol}");
                        let gcircle = matches!(g.shape, Shape::Circle);
                        assert_eq!(gcircle, o.circle, "shape {m:?} {w} {tol}");
                        if !gcircle {
                            elliptic += 1;
                        }
                        for v in [(1.0f64, 0.0), (0.0, 1.0), (3.0, -2.0), (-0.5, 0.25)] {
                            let grad = g.rad(v);
                            let orad = oracle_rad(o, v);
                            assert_eq!(grad.0.to_bits(), orad.0.to_bits(), "rad x {m:?} {w} {tol} {v:?}");
                            assert_eq!(grad.1.to_bits(), orad.1.to_bits(), "rad y {m:?} {w} {tol} {v:?}");
                            let goff = g.off(grad);
                            let ooff = oracle_off(o, orad);
                            assert_eq!(goff.0.to_bits(), ooff.0.to_bits(), "off x {m:?} {w} {tol} {v:?}");
                            assert_eq!(goff.1.to_bits(), ooff.1.to_bits(), "off y {m:?} {w} {tol} {v:?}");
                        }
                        checked += 1;
                    }
                    _ => panic!("presence mismatch {m:?} {w} {tol}: impl {:?} oracle {:?}", got.is_some(), want.is_some()),
                }
            }
        }
    }
    assert!(checked >= 40, "lattice {checked}");
    assert!(elliptic >= 4, "elliptic pens {elliptic}");
    assert!(rejected >= 1, "rejected pens {rejected}");
}

/// The widener's line walk is exact: segments transformed point by point in f64, degenerate
/// sides dropped at dot <= tol 1e-4 with the join relaxed to a miter of one radius, corners
/// straight within |dot| 1e-4 of |cross| — a reversal extending both rails by the limit radii
/// of the retained pen direction or crossing them over, otherwise the outer rail the miter
/// point when (A - 2R^2) R^2 >= A dotR (A = R^2 limit^2) or the clip's two points at limit
/// radii, the inner rail the spine point, round joins the arc as one cubic up to a quarter
/// turn or two split at the bisector — and the polygon the left rail forward, the finish,
/// the right rail back with its cubics reversed. The independent oracle rebuilds the whole
/// walk bit-for-bit; the lattice walks every join and cap through corners of both hands,
/// reversals, near-parallel seams, degenerate sides, closed figures and elliptic pens.
#[test]
fn widened_lines_follow_pen_walk_bit_exact() {
    use kikizake::model::d2d::{Fig, Seg};
    use kikizake::model::d2dwiden::{widen_with_style, Cap, Join, Stroke};

    type V = (f64, f64);
    #[derive(Clone, Copy)]
    enum ODSeg {
        L(V),
        C(V, V, V),
    }
    impl ODSeg {
        fn end(&self) -> V {
            match *self { Self::L(p) | Self::C(_, _, p) => p }
        }
    }
    fn sub(a: V, b: V) -> V { (a.0 - b.0, a.1 - b.1) }
    fn add(a: V, b: V) -> V { (a.0 + b.0, a.1 + b.1) }
    fn scale(a: V, k: f64) -> V { (a.0 * k, a.1 * k) }
    fn dot(a: V, b: V) -> f64 { a.0 * b.0 + a.1 * b.1 }
    fn cross(a: V, b: V) -> f64 { a.0 * b.1 - a.1 * b.0 }

    #[derive(Clone, Copy, PartialEq)]
    enum OJoin {
        Miter(f64),
        Bevel,
        MiterOrBevel(f64),
        Round,
    }
    let convert_join = |j: Join| match j {
        Join::Miter(l) => OJoin::Miter(l),
        Join::Bevel => OJoin::Bevel,
        Join::MiterOrBevel(l) => OJoin::MiterOrBevel(l),
        Join::Round => OJoin::Round,
    };
    #[derive(Clone, Copy, PartialEq)]
    enum OCap {
        Flat,
        Square,
        Round,
        Triangle,
    }
    let convert_cap = |c: Cap| match c {
        Cap::Flat => OCap::Flat,
        Cap::Square => OCap::Square,
        Cap::Round => OCap::Round,
        Cap::Triangle => OCap::Triangle,
    };
    fn ocap_segments(cap: OCap, center: V, from: V, to: V, outward: V) -> Vec<ODSeg> {
        let tip = add(center, outward);
        match cap {
            OCap::Flat => vec![ODSeg::L(to)],
            OCap::Square => vec![ODSeg::L(add(from, outward)), ODSeg::L(add(to, outward)), ODSeg::L(to)],
            OCap::Triangle => vec![ODSeg::L(tip), ODSeg::L(to)],
            OCap::Round => {
                let kappa = 4.0 * (2.0f64.sqrt() - 1.0) / 3.0;
                let along = scale(outward, kappa);
                let from_mid = add(tip, scale(sub(from, center), kappa));
                let to_mid = add(tip, scale(sub(to, center), kappa));
                vec![ODSeg::C(add(from, along), from_mid, tip), ODSeg::C(to_mid, add(to, along), to)]
            }
        }
    }

    #[derive(Clone, Copy)]
    struct OPen {
        r: f64,
        refine: f64,
        circle: bool,
        m: [f64; 4],
        inv: [f64; 4],
    }
    fn open_rad(pen: &OPen, v: V) -> V {
        let u = if pen.circle { v } else { ((v.1 * pen.inv[2]) + (v.0 * pen.inv[0]), (v.1 * pen.inv[3]) + (v.0 * pen.inv[1])) };
        let f = pen.r / ((u.1 * u.1) + (u.0 * u.0)).sqrt();
        (u.0 * f, u.1 * f)
    }
    fn open_off(pen: &OPen, rad: V) -> V {
        let q = (-rad.1, rad.0);
        if pen.circle { q } else { ((q.0 * pen.m[0]) + (q.1 * pen.m[2]), (q.1 * pen.m[3]) + (q.0 * pen.m[1])) }
    }
    fn open_vec(pen: &OPen, rad: V) -> V {
        if pen.circle { rad } else { ((rad.0 * pen.m[0]) + (rad.1 * pen.m[2]), (rad.1 * pen.m[3]) + (rad.0 * pen.m[1])) }
    }
    fn open_pen(m: &[f32; 6], w: f32, tol: f64) -> Option<OPen> {
        let hw = w.abs() * 0.5;
        let pm = [hw * m[0], hw * m[1], hw * m[2], hw * m[3]];
        let rmax = if pm[1] == 0.0 && pm[2] == 0.0 {
            let (a, b) = (pm[0].abs(), pm[3].abs());
            if a.is_nan() || b.is_nan() { f32::NAN } else { a.max(b) }
        } else {
            let a = pm[0] * pm[0] + pm[1] * pm[1];
            let b = pm[0] * pm[2] + pm[3] * pm[1];
            let c = pm[3] * pm[3] + pm[2] * pm[2];
            let s = (((b * 4.0) * b) + (a - c) * (a - c)).sqrt();
            ((s + (c + a)) * 0.5).sqrt()
        };
        let rmax = f64::from(rmax);
        let p = pm.map(f64::from);
        let eps2 = (0.004 * tol) * (0.004 * tol);
        if p[0] == p[3] && p[1] == -p[2] {
            let n2 = p[1] * p[1] + p[0] * p[0];
            if !(n2 >= eps2) {
                return None;
            }
            let r = n2.sqrt();
            let rr = r * r;
            let refine = if tol > rmax { rr * -2.0 } else { let g = 1.0 - tol / rmax; rr * (((g + g) * g) - 1.0) };
            return Some(OPen { r, refine, circle: true, m: [0.0; 4], inv: [0.0; 4] });
        }
        let n2 = (p[1] * p[1] + p[0] * p[0]) + (p[3] * p[3] + p[2] * p[2]);
        let mut det = p[3] * p[0] - p[1] * p[2];
        if !(n2 >= eps2) || !(det.abs() >= eps2) {
            return None;
        }
        let mut mm = p;
        if det < 0.0 {
            mm[0] = -mm[0];
            mm[1] = -mm[1];
            det = -det;
        }
        let inv = 1.0 / det;
        let invm = [mm[3] * inv, (-mm[1]) * inv, (-mm[2]) * inv, inv * mm[0]];
        let r = 1.0;
        let rr = r * r;
        let refine = if tol > rmax { rr * -2.0 } else { let g = 1.0 - tol / rmax; rr * (((g + g) * g) - 1.0) };
        Some(OPen { r, refine, circle: false, m: mm, inv: invm })
    }

    fn obezier_distance(dt: f64, r: f64) -> f64 {
        let rr = r * r;
        let c2 = (rr + dt) * 0.5;
        if c2 < 0.0 {
            return 0.0;
        }
        let s2 = rr - c2;
        if s2 <= 0.0 {
            return 0.0;
        }
        let sn = s2.sqrt();
        let num = (r - c2.sqrt()) * (4.0 / 3.0);
        if sn * 1e-6 >= num { 0.0 } else { num / sn }
    }
    fn oround_corner(pen: &OPen, at: V, p0: V, p3: V, from: V, to: V, sweep: bool) -> Vec<ODSeg> {
        let dt = dot(from, to);
        if dt > pen.refine {
            return vec![ODSeg::L(p3)];
        }
        let rr = pen.r * pen.r;
        if dt >= 0.0 {
            let d = obezier_distance(dt, pen.r);
            return vec![ODSeg::C(add(p0, scale(open_vec(pen, from), d)), sub(p3, scale(open_vec(pen, to), d)), p3)];
        }
        let re = from.0 * to.0 - from.1 * to.1;
        let im = to.0 * from.1 + from.0 * to.1;
        let mut mx = ((rr + re) * 0.5).abs().sqrt();
        let mut my = ((rr - re) * 0.5).abs().sqrt() * if im > 0.0 { 1.0 } else { -1.0 };
        let c = if sweep { (-to.1) * mx + to.0 * my } else { to.1 * mx + (-to.0) * my };
        if c < 0.0 {
            mx = -mx;
            my = -my;
        }
        let c2 = ((mx * to.0 + my * to.1).abs() + rr) * 0.5;
        let mut d = 0.0;
        if !(c2 < 0.0) && rr - c2 > 0.0 {
            let sn = (rr - c2).sqrt();
            let num = (pen.r - c2.sqrt()) * (4.0 / 3.0);
            if !(sn * 1e-6 >= num) {
                d = num / sn;
            }
        }
        let q = if sweep { (-my, mx) } else { (my, -mx) };
        let pm = add(at, open_vec(pen, q));
        let mm = scale(open_vec(pen, (mx, my)), d);
        vec![
            ODSeg::C(add(p0, scale(open_vec(pen, from), d)), sub(pm, mm), pm),
            ODSeg::C(add(pm, mm), sub(p3, scale(open_vec(pen, to), d)), p3),
        ]
    }

    struct ORails {
        l: Vec<ODSeg>,
        r: Vec<ODSeg>,
        rad: V,
        at: V,
    }
    fn oend(rail: &[ODSeg]) -> V {
        match rail.last() {
            Some(ODSeg::L(p) | ODSeg::C(_, _, p)) => *p,
            None => panic!("oracle unmodeled"),
        }
    }
    fn oto(rs: &mut ORails, pen: &OPen, p: V, rad: V) {
        let o = open_off(pen, rad);
        rs.l.push(ODSeg::L(sub(p, o)));
        rs.r.push(ODSeg::L(add(p, o)));
        rs.rad = rad;
        rs.at = p;
    }
    fn ocorner(rs: &mut ORails, pen: &OPen, vin: V, vout: V, join: OJoin) {
        let rad_out = open_rad(pen, vout);
        let o = open_off(pen, rad_out);
        let c = rs.at;
        let (next_l, next_r) = (sub(c, o), add(c, o));
        let det = cross(vin, vout);
        let dt = dot(vin, vout);
        let parallel = dt.abs() * 1e-4 >= det.abs();
        if parallel {
            if dt > 0.0 {
                return;
            }
            if let OJoin::Miter(lim) = join {
                let (left, right) = (oend(&rs.l), oend(&rs.r));
                let extension = scale(open_vec(pen, rs.rad), lim.max(1.0));
                rs.l.extend([add(left, extension), add(right, extension), right].map(ODSeg::L));
                rs.r.extend([add(right, extension), add(left, extension), left].map(ODSeg::L));
                rs.rad = rad_out;
                return;
            }
            if matches!(join, OJoin::Bevel | OJoin::MiterOrBevel(_)) {
                let (left, right) = (oend(&rs.l), oend(&rs.r));
                rs.l.push(ODSeg::L(right));
                rs.r.push(ODSeg::L(left));
                rs.rad = rad_out;
                return;
            }
        }
        let outer_left = !parallel && det > 0.0;
        let lim = match join {
            OJoin::Miter(l) | OJoin::MiterOrBevel(l) => l.max(1.0),
            OJoin::Bevel => 0.0,
            OJoin::Round => {
                let (outer, inner, next, inext) = if outer_left { (&mut rs.l, &mut rs.r, next_l, next_r) } else { (&mut rs.r, &mut rs.l, next_r, next_l) };
                inner.extend([ODSeg::L(c), ODSeg::L(inext)]);
                let p0 = oend(outer);
                let arc = oround_corner(pen, c, p0, next, rs.rad, rad_out, !outer_left);
                outer.extend(arc);
                rs.rad = rad_out;
                return;
            }
        };
        let (cur, next) = if outer_left { (oend(&rs.l), next_l) } else { (oend(&rs.r), next_r) };
        let dot_r = -dot(rad_out, rs.rad);
        let rr = pen.r * pen.r;
        let ll = lim * pen.r;
        let d = sub(next, cur);
        let (n_in, n_out) = (cross(d, vout), cross(d, vin));
        let valid = if det < 0.0 { n_in < 0.0 && n_out > 0.0 && det < n_in * 1e-6 } else { n_in > 0.0 && n_out < 0.0 && det > n_in * 1e-6 };
        let mut pts = Vec::new();
        let miter = if join == OJoin::Bevel {
            None
        } else if !valid {
            (dot_r < 0.0).then_some(next)
        } else {
            let m = add(cur, scale(vin, n_in / det));
            let a = (rr * lim) * lim;
            (((a - (rr + rr)) * rr) >= a * dot_r).then_some(m)
        };
        match miter {
            Some(m) => pts.push(m),
            None if matches!(join, OJoin::Miter(_)) => {
                let den = (rr + dot_r) / 2.0;
                if den > 0.0 {
                    let den = den.sqrt();
                    let num = (rr - dot_r) / 2.0;
                    let num = if num < 0.0 { 0.0 } else { num.sqrt() };
                    let s = (ll - num).max(0.0);
                    if den > s * 1e-6 {
                        let s = s / den;
                        pts.push(add(cur, scale(open_vec(pen, rs.rad), s)));
                        pts.push(sub(next, scale(open_vec(pen, rad_out), s)));
                    }
                }
            }
            None => {}
        }
        if !matches!(join, OJoin::Miter(_)) || !lim.is_infinite() || miter.is_some() {
            pts.push(next);
        }
        let inner = if outer_left { next_r } else { next_l };
        let pts = pts.into_iter().map(ODSeg::L);
        if outer_left {
            rs.l.extend(pts);
            rs.r.extend([ODSeg::L(c), ODSeg::L(inner)]);
        } else {
            rs.r.extend(pts);
            rs.l.extend([ODSeg::L(c), ODSeg::L(inner)]);
        }
        rs.rad = rad_out;
    }


    // Curve widening oracle pieces: the refinement walk for flattened cubic stations.
    fn oround_to(rs: &mut ORails, pen: &OPen, rad_new: V, c: V, vin: V, vout: V) {
        let o = open_off(pen, rad_new);
        let (n0, n1) = (sub(c, o), add(c, o));
        let outer0 = cross(vin, vout) > 0.0;
        let old_in = if outer0 { oend(&rs.r) } else { oend(&rs.l) };
        if outer0 {
            let p0 = oend(&rs.l);
            let arc = oround_corner(pen, c, p0, n0, rs.rad, rad_new, false);
            rs.l.extend(arc);
            rs.r.extend([ODSeg::L(c), ODSeg::L(n1)]);
        } else {
            let p0 = oend(&rs.r);
            let arc = oround_corner(pen, c, p0, n1, rs.rad, rad_new, true);
            rs.r.extend(arc);
            rs.l.extend([ODSeg::L(c), ODSeg::L(n0)]);
        }
        let (a, b, from, to) = if outer0 { (old_in, n1, scale(rs.rad, -1.0), scale(rad_new, -1.0)) } else { (n0, old_in, rad_new, rs.rad) };
        let keep = oend(&rs.l);
        rs.l.push(ODSeg::L(a));
        let pie = oround_corner(pen, c, a, b, from, to, false);
        rs.l.extend(pie);
        rs.l.extend([b, c, a, keep].map(ODSeg::L));
        rs.rad = rad_new;
        rs.at = c;
    }
    fn ocurve_point(rs: &mut ORails, pen: &OPen, pt: V, tangent: V, last: bool, previous: V, incoming: V) -> V {
        let rad = if dot(tangent, tangent) >= 1e-12 { open_rad(pen, tangent) } else { rs.rad };
        if dot(rad, rs.rad) >= pen.refine {
            let o = open_off(pen, rad);
            let (nl, nr) = (sub(pt, o), add(pt, o));
            let (cl, cr) = (oend(&rs.l), oend(&rs.r));
            if (nr.1 - cr.1) * (nl.1 - cl.1) + (nr.0 - cr.0) * (nl.0 - cl.0) > 0.0 {
                oto(rs, pen, pt, rad);
                return tangent;
            }
        }
        let chord = sub(pt, previous);
        if !(dot(chord, chord) > 1e-12) {
            return incoming;
        }
        let chord_rad = open_rad(pen, chord);
        oround_to(rs, pen, chord_rad, previous, incoming, chord);
        oto(rs, pen, pt, chord_rad);
        if last {
            oround_to(rs, pen, rad, pt, chord, tangent);
            tangent
        } else {
            chord
        }
    }
    fn otangents(p0: V, c1: V, c2: V, c3: V, tol: f64) -> (V, V) {
        let fuzz = tol * tol * 1e-4;
        let pick = |vs: [V; 3], f: f64| vs.into_iter().find(|v| dot(*v, *v) > f).unwrap_or(vs[2]);
        (pick([sub(c1, p0), sub(c2, p0), sub(c3, p0)], fuzz), pick([sub(c3, c2), sub(c3, c1), sub(c3, p0)], fuzz / 8.0))
    }

    #[derive(Debug, PartialEq)]
    enum OSeg {
        L((f32, f32)),
        C((f32, f32), (f32, f32), (f32, f32)),
    }
    #[derive(Debug)]
    struct OFig {
        start: (f32, f32),
        segs: Vec<OSeg>,
    }
    fn osink((x, y): V) -> (f32, f32) {
        (x as f32, y as f32)
    }
    fn osink_seg(s: &ODSeg) -> OSeg {
        match *s {
            ODSeg::L(p) => OSeg::L(osink(p)),
            ODSeg::C(a, b, c) => OSeg::C(osink(a), osink(b), osink(c)),
        }
    }
    fn opolygon(rs: &ORails, start: Option<Vec<ODSeg>>, finish: &[ODSeg]) -> OFig {
        let right = rs.r.first().expect("right rail").end();
        let skip = usize::from(start.is_some());
        let mut segs: Vec<OSeg> = start.into_iter().flatten().map(|s| osink_seg(&s)).collect();
        segs.extend(rs.l.iter().skip(skip).map(osink_seg));
        segs.extend(finish.iter().map(osink_seg));
        for pair in rs.r.windows(2).rev() {
            let [last, next] = pair else { panic!("pair") };
            let p = osink(last.end());
            segs.push(match *next {
                ODSeg::L(_) => OSeg::L(p),
                ODSeg::C(a, b, _) => OSeg::C(osink(b), osink(a), p),
            });
        }
        OFig { start: osink(right), segs }
    }
    fn ocap_pair(pen: &OPen, p: V, t: V, caps: [OCap; 2]) -> OFig {
        let rad = open_rad(pen, t);
        let offset = open_off(pen, rad);
        let along = open_vec(pen, rad);
        let (r, l) = (add(p, offset), sub(p, offset));
        let mut segs = ocap_segments(caps[0], p, r, l, scale(along, -1.0));
        segs.extend(ocap_segments(caps[1], p, l, r, along));
        OFig { start: osink(r), segs: segs.iter().map(osink_seg).collect() }
    }

    // The full line-only walk, replicating widen_stroke's control flow for figures of lines.
    fn owiden(figs: &[Fig], round: bool, m: &[f32; 6], w: f32, tol: f32, join: OJoin, caps: [OCap; 2]) -> Vec<OFig> {
        let corner_of = |skipped: bool| if round || join == OJoin::Round { OJoin::Round } else if skipped { OJoin::Miter(1.0) } else { join };
        let tol32 = if tol > 0.0 { tol.max(f32::from_bits(0x358637bd)) } else { 0.25 };
        let tol = f64::from(tol32);
        let Some(pen) = open_pen(m, w, tol) else { return Vec::new() };
        let lf = |p: (f32, f32)| {
            let mm = m.map(f64::from);
            let (x, y) = (f64::from(p.0), f64::from(p.1));
            ((mm[0] * x + mm[2] * y) + mm[4], (mm[1] * x + mm[3] * y) + mm[5])
        };
        let mut out = Vec::new();
        for f in figs {
            let start = lf(f.start);
            let mut segs: Vec<V> = Vec::new();
            let mut source = f.start;
            for s in &f.segs {
                let Seg::L(p) = s else { panic!("line-only oracle") };
                if round && source == *p {
                    continue;
                }
                source = *p;
                segs.push(lf(*p));
            }
            if f.closed && (!round || source != f.start) {
                // widener appends the closing line unless the last segment already ends at start
                if let Some(&last) = segs.last() {
                    if last != start {
                        segs.push(start);
                    }
                }
            }
            let mut rails: Option<ORails> = None;
            let mut first = (0.0, 0.0);
            let mut last_t = (0.0, 0.0);
            let mut p = start;
            let mut skipped = false;
            let mut skipped_at_start = false;
            for q in segs {
                let t0 = sub(q, p);
                let degenerate = {
                    let d = sub(q, p);
                    dot(d, d) <= tol * 1e-4
                };
                if degenerate {
                    skipped = true;
                    skipped_at_start |= rails.is_none();
                    continue;
                }
                let join = corner_of(skipped);
                skipped = false;
                match &mut rails {
                    None => {
                        let mut rs = ORails { l: Vec::new(), r: Vec::new(), rad: (0.0, 0.0), at: p };
                        let rad0 = open_rad(&pen, t0);
                        oto(&mut rs, &pen, p, rad0);
                        rails = Some(rs);
                        first = t0;
                    }
                    Some(rs) => {
                        ocorner(rs, &pen, last_t, t0, join);
                    }
                }
                let rs = rails.as_mut().unwrap();
                let rad = rs.rad;
                oto(rs, &pen, q, rad);
                last_t = t0;
                p = q;
            }
            let Some(mut rs) = rails else {
                if !f.segs.is_empty() {
                    let use_caps = if f.closed { [OCap::Round; 2] } else { caps };
                    let tangent = (f64::from(m[0]), f64::from(m[1]));
                    out.push(ocap_pair(&pen, start, tangent, use_caps));
                }
                continue;
            };
            if f.closed {
                rs.at = start;
                ocorner(&mut rs, &pen, last_t, first, corner_of(skipped || skipped_at_start));
            }
            let opposite = oend(&rs.r);
            let finish = if f.closed || caps[1] == OCap::Flat {
                vec![ODSeg::L(opposite)]
            } else {
                let outward = open_vec(&pen, rs.rad);
                ocap_segments(caps[1], p, oend(&rs.l), opposite, outward)
            };
            out.push(opolygon(&rs, None, &finish));
            if !f.closed && caps[0] != OCap::Flat {
                let outward = scale(open_vec(&pen, open_rad(&pen, first)), -1.0);
                let start_right = rs.r.first().expect("first right").end();
                let start_left = rs.l.first().expect("first left").end();
                let body = ocap_segments(caps[0], start, start_right, start_left, outward);
                let segs = body.iter().map(osink_seg).chain(std::iter::once(OSeg::L(osink(start_right)))).collect();
                out.push(OFig { start: osink(start_right), segs });
            }
        }
        out
    }


    // Curve-capable widening oracle: the same walk with cubics flattened at the tolerance in
    // f64 (flatten_t is proven in cubic_flattening_forward_differences_are_bit_exact) and every
    // station offset along its own tangent, tight turns refined along their chords.
    #[allow(clippy::too_many_arguments)]
    fn owiden_curved(figs: &[Fig], round: bool, m: &[f32; 6], w: f32, tol: f32, join: OJoin, caps: [OCap; 2]) -> Vec<OFig> {
        use kikizake::model::d2d::flatten_t;
        let corner_of = |skipped: bool| if round || join == OJoin::Round { OJoin::Round } else if skipped { OJoin::Miter(1.0) } else { join };
        let tol32 = if tol > 0.0 { tol.max(f32::from_bits(0x358637bd)) } else { 0.25 };
        let tol = f64::from(tol32);
        let Some(pen) = open_pen(m, w, tol) else { return Vec::new() };
        let lf = |p: (f32, f32)| {
            let mm = m.map(f64::from);
            let (x, y) = (f64::from(p.0), f64::from(p.1));
            ((mm[0] * x + mm[2] * y) + mm[4], (mm[1] * x + mm[3] * y) + mm[5])
        };
        let cf = |p: (f32, f32)| {
            let q = ((m[0] * p.0 + m[2] * p.1) + m[4], (m[1] * p.0 + m[3] * p.1) + m[5]);
            (f64::from(q.0), f64::from(q.1))
        };
        let mut out = Vec::new();
        for f in figs {
            let start = lf(f.start);
            let mut source = f.start;
            let mut final_zero_cubic = false;
            enum DS {
                L(V),
                C(V, V, V),
            }
            let mut segs: Vec<(DS, bool)> = Vec::new();
            for s in &f.segs {
                match *s {
                    Seg::L(p) if round && source == p => {}
                    Seg::L(p) => {
                        source = p;
                        final_zero_cubic = false;
                        segs.push((DS::L(lf(p)), false));
                    }
                    Seg::C(a, b, c) => {
                        let end = cf(c);
                        final_zero_cubic = source == a && a == b && b == c;
                        let empty = final_zero_cubic && {
                            let fuzz = tol * tol * 1e-4;
                            [end; 3].into_iter().all(|point| {
                                let delta = sub(point, lf(source));
                                dot(delta, delta) <= fuzz
                            })
                        };
                        source = c;
                        segs.push((DS::C(cf(a), cf(b), end), empty));
                    }
                }
            }
            let last_pt = segs.iter().rfind(|(_, empty)| !empty).map(|(segment, _)| match segment {
                DS::L(q) | DS::C(_, _, q) => *q,
            });
            if f.closed && (!(round || final_zero_cubic) || source != f.start) && last_pt.is_some_and(|e| e != start) {
                segs.push((DS::L(start), false));
            }
            let mut rails: Option<ORails> = None;
            let mut first = (0.0, 0.0);
            let mut last_t = (0.0, 0.0);
            let mut p = start;
            let mut skipped = false;
            let mut skipped_at_start = false;
            for (sg, empty) in segs {
                let (t0, t1) = match sg {
                    DS::L(q) => (sub(q, p), sub(q, p)),
                    DS::C(a, b, c) => otangents(p, a, b, c, tol),
                };
                let q = match sg {
                    DS::L(q) | DS::C(_, _, q) => q,
                };
                let degenerate = empty || match sg {
                    DS::L(q) => {
                        let d = sub(q, p);
                        dot(d, d) <= tol * 1e-4
                    }
                    DS::C(a, b, c) => {
                        let fuzz = tol * tol * 1e-4;
                        [a, b, c].into_iter().all(|point| {
                            let delta = sub(point, p);
                            dot(delta, delta) <= fuzz
                        })
                    }
                };
                if degenerate {
                    skipped = true;
                    skipped_at_start |= rails.is_none();
                    continue;
                }
                let join = corner_of(skipped);
                skipped = false;
                match &mut rails {
                    None => {
                        let mut rs = ORails { l: Vec::new(), r: Vec::new(), rad: (0.0, 0.0), at: p };
                        let rad0 = open_rad(&pen, t0);
                        oto(&mut rs, &pen, p, rad0);
                        rails = Some(rs);
                        first = t0;
                    }
                    Some(rs) => {
                        ocorner(rs, &pen, last_t, t0, join);
                    }
                }
                match sg {
                    DS::L(q) => {
                        let rs = rails.as_mut().unwrap();
                        let rad = rs.rad;
                        oto(rs, &pen, q, rad);
                    }
                    DS::C(a, b, c) => {
                        let rs = rails.as_mut().unwrap();
                        let bz = [p, a, b, c].map(|v| [v.0, v.1]);
                        let mut pts: Vec<(V, V, bool)> = flatten_t(bz, tol).into_iter().map(|(v, _, t)| ((v[0], v[1]), (t[0], t[1]), false)).collect();
                        pts.push((c, t1, true));
                        let (mut prev_p, mut prev_t) = (p, open_vec(&pen, rs.rad));
                        for (pt, tg, last) in pts {
                            prev_t = ocurve_point(rs, &pen, pt, tg, last, prev_p, prev_t);
                            prev_p = pt;
                        }
                    }
                }
                last_t = t1;
                p = q;
            }
            let Some(mut rs) = rails else {
                if !f.segs.is_empty() {
                    let use_caps = if f.closed { [OCap::Round; 2] } else { caps };
                    let tangent = (f64::from(m[0]), f64::from(m[1]));
                    out.push(ocap_pair(&pen, start, tangent, use_caps));
                }
                continue;
            };
            if f.closed {
                rs.at = start;
                ocorner(&mut rs, &pen, last_t, first, corner_of(skipped || skipped_at_start));
            }
            let opposite = oend(&rs.r);
            let finish = if f.closed || caps[1] == OCap::Flat {
                vec![ODSeg::L(opposite)]
            } else {
                let outward = open_vec(&pen, rs.rad);
                ocap_segments(caps[1], p, oend(&rs.l), opposite, outward)
            };
            out.push(opolygon(&rs, None, &finish));
            if !f.closed && caps[0] != OCap::Flat {
                let outward = scale(open_vec(&pen, open_rad(&pen, first)), -1.0);
                let start_right = rs.r.first().expect("first right").end();
                let start_left = rs.l.first().expect("first left").end();
                let body = ocap_segments(caps[0], start, start_right, start_left, outward);
                let segs = body.iter().map(osink_seg).chain(std::iter::once(OSeg::L(osink(start_right)))).collect();
                out.push(OFig { start: osink(start_right), segs });
            }
        }
        out
    }

    let figs_of = |out: Vec<OFig>| -> Vec<String> {
        out.iter().map(|f| {
            let mut s = format!("{:08x} {:08x}", f.start.0.to_bits(), f.start.1.to_bits());
            for sg in &f.segs {
                match sg {
                    OSeg::L(p) => s += &format!(" L {:08x} {:08x}", p.0.to_bits(), p.1.to_bits()),
                    OSeg::C(a, b, c) => s += &format!(" C {:08x} {:08x} {:08x} {:08x} {:08x} {:08x}", a.0.to_bits(), a.1.to_bits(), b.0.to_bits(), b.1.to_bits(), c.0.to_bits(), c.1.to_bits()),
                }
            }
            s
        }).collect()
    };
    let impl_text = |out: &[Fig]| -> Vec<String> {
        out.iter().map(|f| {
            let mut s = format!("{:08x} {:08x}", f.start.0.to_bits(), f.start.1.to_bits());
            assert!(!f.closed, "widened figures are open");
            for sg in &f.segs {
                match sg {
                    Seg::L(p) => s += &format!(" L {:08x} {:08x}", p.0.to_bits(), p.1.to_bits()),
                    Seg::C(a, b, c) => s += &format!(" C {:08x} {:08x} {:08x} {:08x} {:08x} {:08x}", a.0.to_bits(), a.1.to_bits(), b.0.to_bits(), b.1.to_bits(), c.0.to_bits(), c.1.to_bits()),
                }
            }
            s
        }).collect()
    };
    let line = |pts: &[(f32, f32)], closed: bool| Fig {
        start: pts[0],
        segs: pts[1..].iter().map(|p| Seg::L(*p)).collect(),
        closed,
    };
    let id = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0];
    let cases: Vec<(Vec<Fig>, [f32; 6], f32, Join, [Cap; 2], &str)> = vec![
        // simple left and right turns under the default miter of ten radii
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "left turn"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, -4.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "right turn"),
        // a hairpin past the miter limit: the clipped miter's two points
        (vec![line(&[(2.0, 2.0), (12.0, 2.0), (2.2, 3.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "hairpin clip"),
        // an exact reversal extends both rails by the limit radii (D2D.WIDEN.TURN)
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "reversal miter"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], id, 1.0, Join::Bevel, [Cap::Flat; 2], "reversal bevel"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], id, 1.0, Join::Round, [Cap::Flat; 2], "reversal round"),
        // a nearly straight corner inside the parallel fuzz keeps walking
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (14.0, 2.0001)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "near parallel"),
        // a corner just outside the fuzz miters
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (14.0, 2.002)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "shallow miter"),
        // round joins: a shallow turn as one cubic, a sharp one split at the bisector
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, 2.0, Join::Round, [Cap::Flat; 2], "round quarter left"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, -4.0)], false)], id, 2.0, Join::Round, [Cap::Flat; 2], "round quarter right"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (3.0, 4.5)], false)], id, 2.0, Join::Round, [Cap::Flat; 2], "round obtuse"),
        // bevel and miter-or-bevel
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, 1.0, Join::Bevel, [Cap::Flat; 2], "bevel"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, 1.0, Join::MiterOrBevel(2.0), [Cap::Flat; 2], "miter-or-bevel wide"),
        (vec![line(&[(2.0, 2.0), (12.0, 2.0), (2.2, 3.0)], false)], id, 1.0, Join::MiterOrBevel(2.0), [Cap::Flat; 2], "miter-or-bevel hairpin"),
        // caps on open figures
        (vec![line(&[(2.0, 2.0), (8.0, 2.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Square, Cap::Square], "square caps"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Round, Cap::Round], "round caps"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Triangle, Cap::Triangle], "triangle caps"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat, Cap::Round], "flat start round end"),
        // a figure of degenerate segments only widens to its cap pair
        (vec![line(&[(4.0, 4.0), (4.0, 4.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Square; 2], "degenerate cap pair"),
        // closed figures: the seam corners like any other
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0), (2.0, 8.0)], true)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "closed square"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (5.0, 8.0)], true)], id, 2.5, Join::Round, [Cap::Flat; 2], "closed triangle round"),
        // a degenerate side mid-figure relaxes the next join to one radius
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "degenerate mid"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 2.0), (4.0, 2.5)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "degenerate sharp"),
        // multi-segment figures
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0), (2.0, 8.0), (2.0, 2.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "spiral"),
        // elliptic pens: anisotropic and negative-determinant matrices
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], [2.0, 0.0, 0.0, 0.5, 0.0, 0.0], 1.0, Join::Miter(10.0), [Cap::Flat; 2], "ellipse pen"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], [1.0, 0.5, 0.25, 1.0, 0.0, 0.0], 1.0, Join::Round, [Cap::Flat; 2], "shear pen round"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], [-1.0, 0.0, 0.0, 1.0, 0.0, 0.0], 1.0, Join::Miter(10.0), [Cap::Flat; 2], "flipped pen"),
        // negative width widens by its absolute value
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, -2.0, Join::Miter(10.0), [Cap::Flat; 2], "negative width"),
        // a thin miter limit of one
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, 1.0, Join::Miter(1.0), [Cap::Flat; 2], "miter one"),
        (vec![line(&[(2.0, 2.0), (12.0, 2.0), (2.2, 3.0)], false)], id, 1.0, Join::Miter(1.0), [Cap::Flat; 2], "miter one hairpin"),
        // round reversal on an ellipse pen
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], [2.0, 0.0, 0.0, 0.5, 0.0, 0.0], 1.0, Join::Round, [Cap::Flat; 2], "ellipse reversal round"),
        // caps on elliptic pens
        (vec![line(&[(2.0, 2.0), (8.0, 2.0)], false)], [1.0, 0.5, 0.25, 1.0, 0.0, 0.0], 1.0, Join::Miter(10.0), [Cap::Round, Cap::Square], "shear caps"),
          // a reversal at a miter limit of one radius extends the rails by one radius
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], id, 1.0, Join::Miter(1.0), [Cap::Flat; 2], "reversal miter one"),
        // a degenerate side relaxes the reversal's join to one radius
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "degenerate reversal"),
        // a shallow reversal within the fuzz of an elliptic pen
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], [2.0, 0.0, 0.0, 0.5, 0.0, 0.0], 1.0, Join::Miter(1.0), [Cap::Flat; 2], "elliptic reversal one"),
    ];
    let mut cubic_corners = 0usize;
    for (figs, m, w, join, caps, name) in &cases {
        let style = Stroke { caps: *caps, join: *join };
        let got = widen_with_style(figs, false, m, *w, 0.25, style).unwrap();
        let want = owiden(figs, false, m, *w, 0.25, convert_join(*join), caps.map(convert_cap));
        let got_text = impl_text(&got);
        let want_text = figs_of(want);
        assert_eq!(got_text, want_text, "widened lines: {name}");
        if got_text.iter().any(|t| t.contains(" C ")) {
            cubic_corners += 1;
        }
    }
    assert!(cubic_corners >= 6, "round corners produce cubics in {cubic_corners} cases");


    // FORCE_ROUND_LINE_JOIN figures corner with round joins throughout and drop zero-length
    // sides in source coordinates before the transform can round their endpoints apart.
    let round_cases: Vec<(Vec<Fig>, [f32; 6], f32, [Cap; 2], &str)> = vec![
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0), (2.0, 8.0)], false)], id, 1.0, [Cap::Flat; 2], "round polyline"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 2.0), (8.0, 8.0)], false)], id, 1.0, [Cap::Flat; 2], "round degenerate side"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (2.0, 2.0)], false)], id, 1.0, [Cap::Flat; 2], "round reversal"),
        (vec![line(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0)], true)], id, 2.0, [Cap::Flat; 2], "round closed"),
    ];
    for (figs, m, w, caps, name) in &round_cases {
        let style = Stroke { caps: *caps, join: Join::Miter(10.0) };
        let got = widen_with_style(figs, true, m, *w, 0.25, style).unwrap();
        let want = owiden(figs, true, m, *w, 0.25, OJoin::Miter(10.0), caps.map(convert_cap));
        assert_eq!(impl_text(&got), figs_of(want), "round widening: {name}");
    }

    // Curve witnesses: cubics flattened and offset along their own tangents, tight turns
    // refined along their chords, degenerate cubics skipped like degenerate lines.
    let cubic = |start: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32), closed: bool| Fig {
        start,
        segs: vec![Seg::C(a, b, c)],
        closed,
    };
    let curve_cases: Vec<(Vec<Fig>, [f32; 6], f32, Join, [Cap; 2], &str)> = vec![
        // an open arc of moderate curvature
        (vec![cubic((2.0, 4.0), (4.0, 0.5), (8.0, 0.5), (10.0, 4.0), false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "arc"),
        // a hook turning back on itself, gentler than the pen: plain offsets
        (vec![cubic((2.0, 2.0), (12.0, 2.0), (12.0, 6.0), (3.0, 6.0), false)], id, 2.0, Join::Miter(10.0), [Cap::Flat; 2], "hook"),
        // a turn tighter than the pen: the refinement goes along the chord with RoundTo
        (vec![cubic((4.0, 4.0), (6.0, 4.0), (6.0, 5.0), (4.0, 5.0), false)], id, 4.0, Join::Miter(10.0), [Cap::Flat; 2], "tight hook"),
        (vec![cubic((4.0, 4.0), (5.0, 4.0), (5.0, 4.5), (4.0, 4.5), false)], id, 4.0, Join::Miter(10.0), [Cap::Flat; 2], "tighter hook"),
        // the same turn under a round join and an elliptic pen
        (vec![cubic((4.0, 4.0), (6.0, 4.0), (6.0, 5.0), (4.0, 5.0), false)], id, 4.0, Join::Round, [Cap::Flat; 2], "tight hook round"),
        (vec![cubic((4.0, 4.0), (6.0, 4.0), (6.0, 5.0), (4.0, 5.0), false)], [2.0, 0.0, 0.0, 0.5, 0.0, 0.0], 4.0, Join::Miter(10.0), [Cap::Flat; 2], "tight hook elliptic"),
        // a cusp: the tangent reverses within the curve
        (vec![cubic((2.0, 6.0), (10.0, 6.0), (2.0, 2.0), (10.0, 2.0), false)], id, 1.5, Join::Miter(10.0), [Cap::Flat; 2], "cusp"),
        // a cubic with a zero end tangent falls back along its controls
        (vec![cubic((2.0, 2.0), (4.0, 0.5), (8.0, 8.0), (8.0, 8.0), false)], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "zero end tangent"),
        // a skipped cubic retains the vertex and relaxes the next join
        (vec![Fig {
            start: (2.0, 2.0),
            segs: vec![
                Seg::L((8.0, 2.0)),
                Seg::C((8.0, 2.0), (8.0, 2.0), (8.0, 2.0)),
                Seg::L((8.0, 8.0)),
            ],
            closed: false,
        }], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "skipped cubic"),
        // lines and curves mixed
        (vec![Fig {
            start: (2.0, 2.0),
            segs: vec![
                Seg::L((6.0, 2.0)),
                Seg::C((8.0, 2.0), (10.0, 4.0), (10.0, 6.0)),
                Seg::L((4.0, 8.0)),
            ],
            closed: false,
        }], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "mixed"),
        // a closed curve figure corners at its seam
        (vec![Fig {
            start: (2.0, 4.0),
            segs: vec![
                Seg::C((4.0, 1.0), (8.0, 1.0), (10.0, 4.0)),
                Seg::C((8.0, 7.0), (4.0, 7.0), (2.0, 4.0)),
            ],
            closed: true,
        }], id, 1.0, Join::Miter(10.0), [Cap::Flat; 2], "closed lens"),
        // curves under an elliptic pen
        (vec![cubic((2.0, 4.0), (4.0, 0.5), (8.0, 0.5), (10.0, 4.0), false)], [2.0, 0.0, 0.0, 0.5, 0.0, 0.0], 1.0, Join::Miter(10.0), [Cap::Flat; 2], "elliptic arc"),
        (vec![cubic((2.0, 2.0), (12.0, 2.0), (12.0, 6.0), (3.0, 6.0), false)], [1.0, 0.5, 0.25, 1.0, 0.0, 0.0], 1.0, Join::Round, [Cap::Flat; 2], "sheared hook round"),
        // round joins into and out of curves
        (vec![Fig {
            start: (2.0, 2.0),
            segs: vec![
                Seg::L((6.0, 2.0)),
                Seg::C((8.0, 2.0), (10.0, 4.0), (10.0, 6.0)),
                Seg::L((4.0, 8.0)),
            ],
            closed: false,
        }], id, 2.0, Join::Round, [Cap::Flat; 2], "round mixed"),
        // caps on curves
        (vec![cubic((2.0, 4.0), (4.0, 0.5), (8.0, 0.5), (10.0, 4.0), false)], id, 1.0, Join::Miter(10.0), [Cap::Round, Cap::Square], "capped arc"),
    ];
    let mut refined = 0usize;
    for (figs, m, w, join, caps, name) in &curve_cases {
        let style = Stroke { caps: *caps, join: *join };
        let got = widen_with_style(figs, false, m, *w, 0.25, style).unwrap();
        let want = owiden_curved(figs, false, m, *w, 0.25, convert_join(*join), caps.map(convert_cap));
        let got_text = impl_text(&got);
        let want_text = figs_of(want);
        assert_eq!(got_text, want_text, "widened curves: {name}");
        // count figures whose left rail carries the refinement's closed pie (dense cubics)
        if got_text.iter().any(|t| t.matches(" C ").count() >= 3) {
            refined += 1;
        }
    }
    assert!(refined >= 1, "tight turns refine in {refined} cases");
}

/// The rectangle fast path is exact: the box reordered, grown by f32(|w| 0.5), the corners
/// mitered as a plain grown rectangle at a limit of sqrt(2) radii or more, cut diagonally
/// below it by (f32(limit) sqrt(2) - 1)+ half-widths, beveled flat for bevel, miter-or-bevel
/// below the limit and NaN limits, rounded as the round-join cubics, and the box shrunk by
/// the half width when both axes stay positive. The independent oracle rebuilds every figure
/// bit-for-bit over a lattice of boxes, widths, and joins.
#[test]
fn widened_rectangles_follow_fast_path_bit_exact() {
    use kikizake::model::d2d::{widen_rect, Fig, Seg};
    use kikizake::model::d2dwiden::Join;

    fn olo(a: f32, b: f32) -> f32 {
        if b < a { b } else { a }
    }
    fn ohi(a: f32, b: f32) -> f32 {
        if a > b { a } else { b }
    }
    fn osingle(v: f64) -> f32 {
        v as f32
    }
    let orect = |l: f32, t: f32, r: f32, b: f32| Fig {
        start: (l, t),
        segs: vec![Seg::L((r, t)), Seg::L((r, b)), Seg::L((l, b))],
        closed: true,
    };
    let orrect_points = |l: f32, t: f32, r: f32, b: f32, rx: f32, ry: f32| -> [(f32, f32); 16] {
        const IN: f64 = 0.44771525016920655;
        let half_x = 0.5 * (r - l);
        let half_y = 0.5 * (b - t);
        let rx = if half_x < rx { half_x } else { rx };
        let ry = if half_y < ry { half_y } else { ry };
        let kx = osingle(f64::from(rx) * IN);
        let ky = osingle(f64::from(ry) * IN);
        [
            (l, t + ry), (l, t + ky), (l + kx, t), (l + rx, t),
            (r - rx, t), (r - kx, t), (r, t + ky), (r, t + ry),
            (r, b - ry), (r, b - ky), (r - kx, b), (r - rx, b),
            (l + rx, b), (l + kx, b), (l, b - ky), (l, b - ry),
        ]
    };
    let orrect_fig = |p: [(f32, f32); 16]| -> Fig {
        let mut segs = Vec::new();
        for k in 0..4 {
            segs.push(Seg::C(p[4 * k + 1], p[4 * k + 2], p[4 * k + 3]));
            if k < 3 {
                segs.push(Seg::L(p[4 * k + 4]));
            }
        }
        Fig { start: p[0], segs, closed: true }
    };
    let owiden_rect = |rect: [f32; 4], w: f32, join: Join| -> Vec<(bool, Fig)> {
        let [l, t, r, b] = rect;
        let (l, t, r, b) = (olo(l, r), olo(t, b), ohi(l, r), ohi(t, b));
        let hw = w.abs() * 0.5;
        let outer_at = |offset: f32| {
            let p = [
                (l - hw, t - offset), (l - offset, t - hw), (r + offset, t - hw), (r + hw, t - offset),
                (r + hw, b + offset), (r + offset, b + hw), (l - offset, b + hw), (l - hw, b + offset),
            ];
            let [start, rest @ ..] = p;
            Fig { start, segs: rest.into_iter().map(Seg::L).collect(), closed: true }
        };
        let corner_limit = std::f64::consts::SQRT_2;
        let outer = match join {
            Join::Round => orrect_fig(orrect_points(l - hw, t - hw, r + hw, b + hw, hw, hw)),
            Join::Bevel => outer_at(0.0),
            Join::MiterOrBevel(limit) if limit.is_nan() || limit < corner_limit => outer_at(0.0),
            Join::Miter(limit) if limit < corner_limit => {
                let cut = ((limit as f32) * std::f32::consts::SQRT_2 - 1.0).max(0.0) * hw;
                outer_at(cut)
            }
            Join::Miter(_) | Join::MiterOrBevel(_) => orect(l - hw, t - hw, r + hw, b + hw),
        };
        let mut figs = vec![(join == Join::Round, outer)];
        if r - l > w.abs() && b - t > w.abs() {
            figs.push((false, orect(l + hw, t + hw, r - hw, b - hw)));
        }
        figs
    };
    let hexfigs = |figs: &[(bool, Fig)]| -> Vec<String> {
        figs.iter().map(|(rounded, f)| {
            let mut s = format!("{} {:08x} {:08x}", u8::from(*rounded), f.start.0.to_bits(), f.start.1.to_bits());
            for sg in &f.segs {
                match sg {
                    Seg::L(p) => s += &format!(" L {:08x} {:08x}", p.0.to_bits(), p.1.to_bits()),
                    Seg::C(a, b, c) => s += &format!(" C {:08x} {:08x} {:08x} {:08x} {:08x} {:08x}", a.0.to_bits(), a.1.to_bits(), b.0.to_bits(), b.1.to_bits(), c.0.to_bits(), c.1.to_bits()),
                }
            }
            s += &format!(" closed {}", u8::from(f.closed));
            s
        }).collect()
    };
    let joins = [
        Join::Miter(10.0),
        Join::Miter(1.0),
        Join::Miter(1.4142135),
        Join::Miter(1.42),
        Join::Miter(1.45),
        Join::Bevel,
        Join::Round,
        Join::MiterOrBevel(10.0),
        Join::MiterOrBevel(1.0),
        Join::MiterOrBevel(1.42),
        Join::MiterOrBevel(f64::NAN),
    ];
    let rects = [
        [2.0f32, 2.0, 8.0, 8.0],
        [8.0, 8.0, 2.0, 2.0],
        [2.0, 2.0, 4.0, 3.0],
    ];
    let mut insets = 0usize;
    let mut count = 0usize;
    for rect in rects {
        for w in [1.0f32, 2.0, 3.0, 10.0, -2.0] {
            for join in joins {
                let got = widen_rect(rect, w, join);
                let want = owiden_rect(rect, w, join);
                assert_eq!(hexfigs(&got), hexfigs(&want), "rect {rect:?} w {w}");
                count += 1;
                if got.len() == 2 {
                    insets += 1;
                }
            }
        }
    }
    assert!(count >= 100, "lattice {count}");
    assert!(insets >= 10, "insets {insets}");
}


/// The widener flattens cubics with the same forward differences in f64: the oracle of
/// cubic_flattening_forward_differences_are_bit_exact instantiated at f64, lattice over
/// curved, straight, cusped and tight cubics, tolerances above and below the halving floor.
/// Widening rejects nonfinite transforms exactly as measured: a nonfinite linear part in any
/// of the four positions yields the empty winding sink with no error regardless of the pen; a
/// nonfinite translation is D2DERR_BAD_NUMBER when the pen is usable, but the empty winding
/// sink when the transform squashes the pen away.
#[test]
fn widen_rejects_nonfinite_transforms_bit_exact() {
    use kikizake::model::d2d::{Geom, widen_path_text};
    let g = Geom::Rect([1.0, 1.0, 5.0, 4.0]);
    let empty = " F 1";
    for pos in 0..4 {
        for bad in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            let mut m = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0];
            m[pos] = bad;
            let (text, code) = widen_path_text(&g, 2.0, 0.25, Some(&m), None).unwrap();
            assert_eq!((text.as_str(), code), (empty, 0), "linear position {pos} {bad}");
        }
    }
    for pos in 4..6 {
        let mut m = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0];
        m[pos] = f32::NAN;
        let (text, code) = widen_path_text(&g, 2.0, 0.25, Some(&m), None).unwrap();
        assert_eq!((text.as_str(), code), ("", 0x88990011), "translation {pos} usable pen");
    }
    let squashed = [0.0f32, 0.0, 0.0, 0.0, f32::NAN, 0.0];
    let (text, code) = widen_path_text(&g, 2.0, 0.25, Some(&squashed), None).unwrap();
    assert_eq!((text.as_str(), code), (empty, 0), "unusable pen");
    let id = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0];
    let (text, code) = widen_path_text(&g, 2.0, 0.25, Some(&id), None).unwrap();
    assert_eq!(code, 0);
    assert!(text.len() > empty.len(), "a finite widen produces geometry");
}

#[test]
fn cubic_flattening_f64_is_bit_exact() {
    use kikizake::model::d2d::flatten_t;
    type V = [f64; 2];
    let add = |a: V, b: V| [a[0] + b[0], a[1] + b[1]];
    let sub = |a: V, b: V| [a[0] - b[0], a[1] - b[1]];
    let sc = |a: V, k: f64| [a[0] * k, a[1] * k];
    let norm = |a: V| {
        let (x, y) = (a[0].abs(), a[1].abs());
        if x > y { x } else { y }
    };
    let flatten_ref = |b: [V; 4], tolerance: f64| -> Vec<(V, V)> {
        let tol = if tolerance >= 0.0 { tolerance } else { 0.0 } * 6.0;
        let quarter = tol * 0.25;
        let [b0, b1, b2, b3] = b;
        let mut e0 = b0;
        let mut e1 = sub(b3, b0);
        let mut e2 = sc(add(sub(b1, sc(b2, 2.0)), b3), 6.0);
        let mut e3 = sc(add(sub(b0, sc(b1, 2.0)), b2), 6.0);
        let mut steps = 1u32;
        let mut size = 1.0f64;
        const MIN: f64 = 1.0 / 1024.0;
        macro_rules! halve {
            () => {{
                e2 = sc(add(e2, e3), 0.125);
                e1 = sc(sub(e1, e2), 0.5);
                e3 = sc(e3, 0.25);
                steps *= 2;
                size *= 0.5;
            }};
        }
        while (norm(e2) > tol || norm(e3) > tol) && size > MIN {
            halve!();
        }
        let mut out = Vec::new();
        while steps > 1 {
            e0 = add(e0, e1);
            let ptv = e2;
            e1 = add(e1, ptv);
            e2 = sub(add(e2, ptv), e3);
            e3 = ptv;
            let tangent = sub(sub(sc(e1, 6.0), e2), sc(e3, 2.0));
            out.push((e0, tangent));
            steps -= 1;
            if norm(e2) > tol && size > MIN {
                halve!();
            } else {
                while steps % 2 == 0 {
                    let tmp = sub(sc(e2, 2.0), e3);
                    if ![e3[0].abs(), e3[1].abs(), tmp[0].abs(), tmp[1].abs()].into_iter().all(|v| v <= quarter) {
                        break;
                    }
                    e1 = add(sc(e1, 2.0), e2);
                    e3 = sc(e3, 4.0);
                    e2 = sc(tmp, 4.0);
                    steps /= 2;
                    size *= 2.0;
                }
            }
        }
        out
    };
    let mut cases = vec![
        [[0.0, 0.0], [0.0, 0.0], [1.0, 1.0], [1.0, 1.0]],
        [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
        [[-1.0, 0.0], [0.0, 2.0], [2.0, -2.0], [3.0, 0.0]],
        [[4.0, 4.0], [6.0, 4.0], [6.0, 5.0], [4.0, 5.0]],
        [[0.5, -0.5], [0.5, 0.5], [-0.5, -0.5], [-0.5, 0.5]],
        [[2.0, 6.0], [10.0, 6.0], [2.0, 2.0], [10.0, 2.0]],
    ];
    for n in 0..256u32 {
        let v = |k: u32| (((n >> k) & 3) as f64 - 1.5) * 0.5;
        cases.push([[v(0), v(1)], [v(2), v(3)], [v(4), v(5)], [v(6), v(7)]]);
    }
    let mut count = 0usize;
    for b in cases {
        for tol in [1.0f64, 0.25, 0.03125, 0.0, -1.0, 1e-9] {
            let got = flatten_t(b, tol);
            let want = flatten_ref(b, tol);
            assert_eq!(got.len(), want.len(), "len {b:?} {tol}");
            for ((gp, _, gt), (wp, wt)) in pairs::zip_eq(got.iter(), want.iter()) {
                assert_eq!((gp[0].to_bits(), gp[1].to_bits()), (wp[0].to_bits(), wp[1].to_bits()), "point {b:?} {tol}");
                assert_eq!((gt[0].to_bits(), gt[1].to_bits()), (wt[0].to_bits(), wt[1].to_bits()), "tangent {b:?} {tol}");
            }
            count += 1;
        }
    }
    assert!(count >= 60, "lattice {count}");
}


#[test]
fn gradient_native_case_matrix_is_exact() {
    fitted();
    let suites = [
        ("d2d", include_str!("../cases/d2d.txt"), include_str!("../golden/d2d-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dlimits", include_str!("../cases/d2dlimits.txt"), include_str!("../golden/d2dlimits-32/stdout.txt").replace("\r\n", "\n")),
        ("d2dgradientmap", include_str!("../cases/d2dgradientmap.txt"), include_str!("../golden/d2dgradientmap-32/stdout.txt").replace("\r\n", "\n")),
    ];
    let mut total = 0usize;
    for (suite, cases, golden) in suites {
        let names: Vec<String> = cases.lines().filter_map(|line| {
            let name = line.strip_prefix("case ")?;
            (suite == "d2dgradientmap" || name.contains("grad")).then(|| name.to_string())
        }).collect();
        assert!(!names.is_empty(), "no gradient cases in {suite}");
        total += names.len();
        for name in names {
            let parsed = parse_cases(input_case(cases, &name));
            assert_eq!(parsed.len(), 1, "{suite}/{name}");
            let got = run_case(&parsed[0]).unwrap();
            let want = golden_case(&golden, &name);
            assert!(got.len() == want.len() && pairs::zip_eq(got.iter(), &want).all(|(g, w)| line_matches(Some(g.as_str()), Some(w.as_str()))), "native gradient case {suite}/{name}\ngot {got:?}\nwant {want:?}");
        }
    }
    assert!(total >= 2800, "the gradient matrix itself is incomplete: {total}");
}






