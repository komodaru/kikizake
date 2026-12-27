//! Synthetic NATURAL_SYMMETRIC outlines. KZ_DW_RUNNER names the x86 executor.
mod pairs;
use kikizake::generators::dwrite::font;
use kikizake::model::dwrite::raster::{self, Fit, Mode};
use kikizake::ttf::{assemble, parse, tables_of, Glyph};
use std::fmt::Write;
use std::process::Command;

type Point = (i16, i16);

// A single simple contour, no instructions. Keep the writer's metrics and
// directory but give glyph 1 two consecutive quadratic controls.
fn fixture(upm: u16, points: &[Point], curve: bool) -> Vec<u8> {
    let mut f = font(17);
    f.upm = upm;
    f.vertical = false;
    f.cmap = vec![(65, 1)];
    let xs = points.iter().map(|p| p.0);
    let ys = points.iter().map(|p| p.1);
    let bbox = (xs.clone().min().unwrap(), ys.clone().min().unwrap(), xs.max().unwrap(), ys.max().unwrap());
    f.glyphs = vec![Glyph::default(), Glyph { adv: upm, rects: vec![bbox], ..Default::default() }];
    let mut tables = tables_of(&f.bytes());
    // Inclusive ranges. Only the middle one disables symmetric fitting.
    tables.push((*b"gasp", vec![0, 1, 0, 3, 0, 63, 0, 15, 0, 64, 0, 11, 255, 255, 0, 15]));
    for (tag, data) in &mut tables {
        match &*tag {
            b"head" => data[8..12].fill(0),
            b"maxp" if curve => data[6..8].copy_from_slice(&6u16.to_be_bytes()),
            b"loca" if curve => data[8..12].copy_from_slice(&44u32.to_be_bytes()),
            b"glyf" if curve => {
                assert_eq!(points.len(), 6);
                data.truncate(10);
                data.extend([0, 5, 0, 0, 1, 0, 0, 1, 1, 1]);
                for axis in [0, 1] {
                    let mut prev = 0;
                    for &(x, y) in points {
                        let v = [x, y][axis];
                        data.extend((v - prev).to_be_bytes());
                        prev = v;
                    }
                }
                assert_eq!(data.len(), 44);
            }
            _ => {}
        }
    }
    assemble(tables)
}

fn probe(input: &mut String, expected: &mut Vec<String>, name: &str, bytes: &[u8]) {
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    writeln!(input, "case {name}\ndwfont {hex}").unwrap();
    expected.push(format!("case {name}"));
    expected.push("dwfont analyze hr 00000000 supported 1 file 2 face 1 faces 1".into());
    expected.push("dwfont face hr 00000000".into());
}

#[test]
fn symmetric_outline_rounding() {
    let mut input = String::new();
    let mut expected = Vec::new();
    // 8192 isolates exact halves. At 1000 the 16.16 ratio differs
    // from direct scaling enough to cross a sample centre on each axis.
    for (upm, x, y, right, top) in [
        (8192, -11, 0, 256, 256), (8192, 0, -13, 256, 256),
        (8192, 11, 0, 256, 256), (8192, 0, 13, 256, 256),
        (1000, -444, 0, -400, 40), (1000, 0, -214, 40, -180),
    ] {
        let bytes = fixture(upm, &[(x, y), (right, top)], false);
        let p = parse(&bytes).unwrap();
        probe(&mut input, &mut expected, &format!("tie-{x}-{y}"), &bytes);
        for em in [63, 64, 65] {
            for (suffix, fit) in [("", Fit::Default), (".fit", Fit::Enabled), (".nofit", Fit::Disabled)] {
                writeln!(input, "dwrun cleartype{suffix} {em} 0 0 1 0").unwrap();
                expected.push("dwrun hr 00000000".into());
                expected.extend(raster::run(&p, Mode::ClearType, fit, em, 0, 0, &[(1, 0)]).unwrap());
            }
        }
        input.push_str("end\n");
    }
    // At 64 ppem a design unit is half a 26.6 unit. The strip crosses
    // exactly one sample centre line. Its intersection with the curved
    // edge is the implicit join shared by the two quadratics.
    for (vertical, lo, far) in [(true, -6, 128), (true, 5, 128), (true, 16, 128), (true, -16, 128), (false, 6, 128), (false, -7, -128)] {
        let mid = if vertical { 32 } else { 16 };
        let pt = |u: i16, v: i16| if vertical { (2 * u, 2 * v) } else { (2 * v, 2 * u) };
        let points = [pt(lo, mid - 4), pt(lo, mid - 2), pt(lo + 1, mid + 2), pt(lo + 1, mid + 4), pt(far, mid + 4), pt(far, mid - 4)];
        let bytes = fixture(8192, &points, true);
        probe(&mut input, &mut expected, &format!("join-{vertical}-{lo}"), &bytes);
        input.push_str("dwrun cleartype 64 0 0 1 0\nend\n");
        let scaled = |(x, y): Point| (i32::from(x) / 2, i32::from(y) / 2);
        let join = raster::cleartype_join(scaled(points[1]), scaled(points[2]));
        let (x, y) = scaled(pt(far, mid));
        expected.push("dwrun hr 00000000".into());
        let (ex, ey) = scaled(if far > lo { points[0] } else { points[3] });
        expected.extend(raster::cleartype_strip(join, (6 * i64::from(x), -5 * i64::from(y)), (6 * i64::from(ex), -5 * i64::from(ey))).unwrap());
    }
    // The face-1 font has no gasp table. At these six boundaries
    // explicit nofit changes the texture even though fit equals default.
    let bytes = font(0x0f00_0001).bytes();
    let p = parse(&bytes).unwrap();
    assert!(p.gasp.is_empty());
    probe(&mut input, &mut expected, "without-gasp", &bytes);
    for (gid, em) in [(5, 9), (9, 27), (10, 23), (10, 27), (11, 8), (14, 18)] {
        let default = raster::run(&p, Mode::ClearType, Fit::Default, em, 0, 1, &[(gid, 40)]).unwrap();
        for (suffix, fit) in [("", Fit::Default), (".fit", Fit::Enabled), (".nofit", Fit::Disabled)] {
            writeln!(input, "dwrun cleartype{suffix} {em} 0 1 {gid} 40").unwrap();
            let result = raster::run(&p, Mode::ClearType, fit, em, 0, 1, &[(gid, 40)]).unwrap();
            assert_eq!(result != default, fit == Fit::Disabled);
            expected.push("dwrun hr 00000000".into());
            expected.extend(result);
        }
    }
    input.push_str("end\n");
    expected.push("done".into());
    assert_eq!(expected.iter().filter(|line| line.starts_with("bounds hr 00000000")).count(), 78);
    if let Some(exe) = std::env::var_os("KZ_DW_RUNNER") {
        let file = std::path::Path::new("target/dw-round.txt");
        std::fs::write(file, input).unwrap();
        for _ in 0..30 {
            let out = Command::new(&exe).arg(file).output().unwrap();
            assert!(out.status.success());
            let text = String::from_utf8(out.stdout).unwrap();
            let actual = text.lines().skip(1).collect::<Vec<_>>();
            for (i, (a, b)) in pairs::zip_eq(&actual, &expected).enumerate() {
                assert_eq!(*a, b, "line {i}");
            }
        }
    }
}

/// Exhaust every ordered pair in two pixels about the origin. The
/// defining inequalities distinguish floor from truncation for y < 0.
#[test]
fn joins_on_the_sample_grid() {
    for a in -64..=64 {
        for b in -64..=64 {
            let (x, y) = raster::cleartype_join((a, b), (b, a));
            let sum = i64::from(a + b);
            assert_eq!(2 * x, 6 * sum);
            assert!(2 * y <= -5 * sum && -5 * sum < 2 * (y + 1));
        }
    }
}
