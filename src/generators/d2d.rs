//! The d2d suite's case generator: Direct2D's helpers, stroke styles, geometries and drawing
//! into a WIC bitmap. The inputs are mostly values whose arithmetic is exact in f32 (small
//! integers, quarters, powers of two), so that what a case asks is the API's rule, not
//! rounding; the rest (angles, odd fractions, NaN, infinities) is where the rounding is measured.
use super::*;

const NAN: &str = "0x7fc00000";
const INF: &str = "0x7f800000";
const NINF: &str = "0xff800000";

/// a quarter-step value in -range..=range
fn q(r: &mut XorShift32, range: i64) -> String {
    let v = r.range(-range * 4, range * 4) as f64 / 4.0;
    fmt(v)
}
fn fmt(v: f64) -> String {
    let s = format!("{v}");
    if s == "-0" { "0x80000000".into() } else { s }
}
fn int(r: &mut XorShift32, lo: i64, hi: i64) -> String {
    r.range(lo, hi).to_string()
}

pub fn d2d() -> String {
    let mut s = String::from("# kikizake suite d2d: Direct2D helpers, stroke styles, geometries, drawing into a WIC bitmap (SPEC.md). Made by `kikizake gen d2d`.\n");
    let mut r = XorShift32::new(0xd2d0_0001);
    math(&mut s, &mut r);
    stroke(&mut s, &mut r);
    geometry(&mut s, &mut r);
    sink(&mut s);
    draw(&mut s, &mut r);
    curves(&mut s, &mut r);
    arith(&mut s, &mut r);
    target(&mut s, &mut r);
    target_more(&mut s, &mut r);
    gradfit(&mut s);
    bitmaps_more(&mut s, &mut r);
    layerfit(&mut s);
    bitmapfit(&mut s, &mut r);
    clipfit(&mut s);
    huge(&mut s);
    brushworld(&mut s, &mut r);
    strokefit(&mut s, &mut r);
    xfbounds(&mut s, &mut r);
    bmpsrcfit(&mut s, &mut r);
    xfbounds_more(&mut s);
    strokemore(&mut s, &mut r);
    bmpsrcmore(&mut s, &mut r);
    strokewide(&mut s, &mut r);
    gradscan(&mut s);
    strokelobe(&mut s, &mut r);
    xfell(&mut s, &mut r);
    probes(&mut s, &mut r);
    s
}

fn math(s: &mut String, r: &mut XorShift32) {
    // rotations: the right angles and their multiples, common angles, quarter degrees
    let mut angles: Vec<String> = ["0", "90", "180", "270", "360", "-90", "-180", "450", "720", "-720", "30", "45", "60", "120", "135", "1", "0.25", "-0.5", "1000", "3600"].iter().map(|v| v.to_string()).collect();
    for _ in 0..40 {
        angles.push(q(r, 400));
    }
    for (i, a) in angles.iter().enumerate() {
        let (cx, cy) = if i % 3 == 0 { ("0".into(), "0".into()) } else { (int(r, -8, 8), int(r, -8, 8)) };
        writeln!(s, "case rot-{i}\nd2rot {a} {cx} {cy}\nend");
    }
    for a in [NAN, INF] {
        writeln!(s, "case rot-{a}\nd2rot {a} 0 0\nend");
    }
    let skews = ["0 0", "45 0", "0 45", "45 45", "-45 0", "90 0", "30 60", "180 0", "135 -45"];
    for (i, k) in skews.iter().enumerate() {
        writeln!(s, "case skew-{i}\nd2skew {k} 0 0\nd2skew {k} 2 -3\nend");
    }
    for i in 0..20 {
        writeln!(s, "case skew-r{i}\nd2skew {} {} {} {}\nend", q(r, 80), q(r, 80), int(r, -5, 5), int(r, -5, 5));
    }
    // inversion: exact (powers of two, unimodular integer matrices), singular, NaN, random
    let fixed = [
        "1 0 0 1 0 0", "2 0 0 4 1 -8", "0.5 0 0 0.25 3 5", "1 1 0 1 2 3", "2 1 1 1 -1 4", "0 1 -1 0 5 6", "1 2 2 4 0 0",
        "0 0 0 0 1 1", "1 0 0 0 0 0", "3 6 1 2 7 7", "1 0 0 1 0x7fc00000 0", "0x7f800000 0 0 1 0 0", "1e-20 0 0 1e-20 0 0",
        "1e20 0 0 1e20 0 0", "0x00000001 0 0 1 0 0",
    ];
    for (i, m) in fixed.iter().enumerate() {
        writeln!(s, "case inv-{i}\nd2inv {m}\nend");
    }
    for i in 0..40 {
        let m: Vec<String> = (0..6).map(|k| if k < 4 { int(r, -3, 3) } else { q(r, 16) }).collect();
        writeln!(s, "case inv-r{i}\nd2inv {}\nend", m.join(" "));
    }
    // the trigonometry helpers (radians), vector length, color spaces
    let rad = ["0", "0.5", "1", "1.5707964", "3.1415927", "-1", "6.2831855", "100", "0.001", "-0.25", "10000", NAN, INF];
    for (i, a) in rad.iter().enumerate() {
        writeln!(s, "case trig-{i}\nd2sincos {a}\nd2tan {a}\nend");
    }
    for i in 0..30 {
        let a = fmt(r.range(-4000, 4000) as f64 / 512.0);
        writeln!(s, "case trig-r{i}\nd2sincos {a}\nd2tan {a}\nend");
    }
    let vecs = ["0 0 0", "3 4 0", "1 2 2", "2 3 6", "-1 -2 2", "1 1 1", "1e20 1e20 0", "0x7fc00000 0 0", "0x7f800000 1 1", "1e-30 0 0"];
    for (i, v) in vecs.iter().enumerate() {
        writeln!(s, "case vec3-{i}\nd2vec3 {v}\nend");
    }
    for i in 0..20 {
        writeln!(s, "case vec3-r{i}\nd2vec3 {} {} {}\nend", q(r, 20), q(r, 20), q(r, 20));
    }
    // color spaces: every pair (and one past the enumeration), channel values over 0..1 by 1/16
    // and past it
    for from in 0..4 {
        for to in 0..4 {
            // (the curve between 0 and 1 apart from the ends, the clamping and the alpha)
            write!(s, "case cs-{from}-{to}\n");
            for k in 1..16 {
                let v = fmt(k as f64 / 16.0);
                writeln!(s, "d2cs {from} {to} {v} {v} {v} 0.5");
            }
            writeln!(s, "end\ncase cs-ends-{from}-{to}\nd2cs {from} {to} 0 0 0 0.5\nd2cs {from} {to} 1 1 1 0.5\nd2cs {from} {to} 0 1 0 1");
            writeln!(s, "d2cs {from} {to} -0.5 1.5 2 1\nd2cs {from} {to} {NAN} {INF} {NINF} 0\nd2cs {from} {to} 0 1 0 1.5\nd2cs {from} {to} 1 0 1 -1\nd2cs {from} {to} 0 0 1 {NAN}\nd2cs {from} {to} 0x80000000 1 0 {INF}\nend");
        }
    }
    for i in 0..10 {
        let c: Vec<String> = (0..4).map(|_| fmt(r.range(0, 255) as f64 / 256.0)).collect();
        writeln!(s, "case cs-r{i}\nd2cs 1 2 {}\nd2cs 2 1 {}\nend", c.join(" "), c.join(" "));
    }
}

fn stroke(s: &mut String, r: &mut XorShift32) {
    // each field over its range and one past it, the rest valid
    let base = ["0", "0", "0", "0", "10", "0", "0"];
    let edge: &[(usize, &[&str])] = &[
        (0, &["1", "2", "3", "4", "-1"]),
        (1, &["1", "2", "3", "4"]),
        (2, &["1", "2", "3", "4"]),
        (3, &["1", "2", "3", "4"]),
        (4, &["0", "1", "0.5", "-1", "1000", NAN, INF]),
        (5, &["1", "2", "3", "4", "6", "-1"]),
        (6, &["1.5", "-2", NAN, INF]),
    ];
    for (f, vals) in edge {
        for v in *vals {
            let mut p = base.map(String::from);
            p[*f] = v.to_string();
            writeln!(s, "case stroke-{f}-{v}\nd2stroke {}\nend", p.join(" "));
        }
    }
    // dashes with each style: none, one, several, zero, negative, NaN
    let dashes = ["", "1", "1 2", "2 1 0.5 3", "0", "0 0", "-1 2", "1 0x7fc00000", "1 2 3"];
    for style in 0..6 {
        for (i, d) in dashes.iter().enumerate() {
            writeln!(s, "case dash-{style}-{i}\nd2stroke 0 0 0 0 10 {style} 0 {d}\nend");
        }
    }
    for i in 0..30 {
        let n = r.range(0, 6);
        let d: Vec<String> = (0..n).map(|_| q(r, 4).replace('-', "")).collect();
        writeln!(s, "case stroke-r{i}\nd2stroke {} {} {} {} {} {} {} {}\nend", int(r, 0, 3), int(r, 0, 3), int(r, 0, 3), int(r, 0, 3), q(r, 8).replace('-', ""), int(r, 0, 5), q(r, 4), d.join(" "));
    }
}

/// an integer polygon: n points in 0..=size
fn polygon(r: &mut XorShift32, n: i64, size: i64) -> Vec<(i64, i64)> {
    (0..n).map(|_| (r.range(0, size), r.range(0, size))).collect()
}
fn figure(p: &[(i64, i64)], close: &str) -> String {
    let mut f = format!("m {} {}", p[0].0, p[0].1);
    for (x, y) in &p[1..] {
        write!(f, " {x} {y}");
    }
    f + " " + close
}

fn geometry(s: &mut String, r: &mut XorShift32) {
    // shapes as given: ordinary, inverted, empty, NaN, negative radii, radii past half the size
    let rects = ["0 0 4 3", "1.5 -2 8 6.25", "4 3 0 0", "2 2 2 2", "0 0 0x7fc00000 4", "0 0 0x7f800000 4", "-8 -8 -2 -4"];
    for (i, g) in rects.iter().enumerate() {
        writeln!(s, "case rect-{i}\nd2rect 0 {g}\nd2bounds 0\nd2bounds 0 2 0 0 2 1 1\nd2bounds 0 0 1 -1 0 0 0\nd2area 0\nd2len 0\nend");
    }
    let ells = ["0 0 2 1", "3 -1 0.5 4", "1 1 0 0", "1 1 -2 1", "0 0 0x7fc00000 1"];
    for (i, g) in ells.iter().enumerate() {
        writeln!(s, "case ell-{i}\nd2ell 0 {g}\nd2bounds 0\nd2bounds 0 2 0 0 2 1 1\nend");
        // (the flattened curve's area and length, each by itself)
        writeln!(s, "case ell-area-{i}\nd2ell 0 {g}\nd2area 0\nend\ncase ell-len-{i}\nd2ell 0 {g}\nd2len 0\nend");
    }
    let rrects = ["0 0 8 4 1 1", "0 0 8 4 4 2", "0 0 8 4 10 10", "0 0 8 4 0 0", "0 0 8 4 -1 2", "8 4 0 0 1 1"];
    for (i, g) in rrects.iter().enumerate() {
        writeln!(s, "case rrect-{i}\nd2rrect 0 {g}\nd2bounds 0\nend");
        writeln!(s, "case rrect-area-{i}\nd2rrect 0 {g}\nd2area 0\nend\ncase rrect-len-{i}\nd2rrect 0 {g}\nd2len 0\nend");
        writeln!(s, "case rrect-in-{i}\nd2rrect 0 {g}\nd2in 0 4 2\nd2in 0 0.25 0.25\nd2in 0 7.5 3.75\nend");
    }
    // transformed bounds of random rectangles under exact transforms
    for i in 0..40 {
        let (l, t) = (r.range(-8, 8), r.range(-8, 8));
        let (w, h) = (r.range(0, 8), r.range(0, 8));
        let m: Vec<String> = (0..6).map(|k| if k < 4 { q(r, 2) } else { q(r, 8) }).collect();
        writeln!(s, "case xbounds-{i}\nd2rect 0 {l} {t} {} {}\nd2bounds 0 {}\nd2xf 1 0 {}\nd2bounds 1\nd2area 1\nend", l + w, t + h, m.join(" "), m.join(" "));
    }
    // paths: figure and segment counts, bounds, area, length of integer polygons
    for i in 0..60 {
        let figs = r.range(1, 3);
        let mut line = format!("d2path 0 {}", if r.chance(2) { "wind" } else { "alt" });
        for _ in 0..figs {
            let n = r.range(1, 7);
            let p = polygon(r, n, 12);
            line += " ";
            line += &figure(&p, if r.chance(4) { "o" } else { "z" });
        }
        writeln!(s, "case path-{i}\n{line}\nd2count 0\nd2bounds 0\nd2bounds 0 1 0 0 -1 4 4\nd2area 0\nd2len 0\nend");
    }
    // lengths that are exact: Pythagorean sides
    for (i, p) in ["m 0 0 3 4 z", "m 0 0 3 4 o", "m 1 1 4 5 4 1 z", "m 0 0 5 12 z", "m 0 0 8 6 8 0 o", "m 0 0 0 0 z"].iter().enumerate() {
        writeln!(s, "case plen-{i}\nd2path 0 alt {p}\nd2len 0\nd2area 0\nend");
    }
    // hit tests: polygons, both fill modes, points at every half and quarter step around them
    let shapes = [
        ("square", "m 2 2 10 2 10 10 2 10 z"),
        ("tri", "m 1 1 11 3 4 11 z"),
        ("star", "m 6 0 9 12 0 4 12 4 3 12 z"),
        ("two", "m 0 0 6 0 6 6 0 6 z m 3 3 9 3 9 9 3 9 z"),
        ("ring", "m 0 0 12 0 12 12 0 12 z m 3 3 3 9 9 9 9 3 z"),
        ("ringsame", "m 0 0 12 0 12 12 0 12 z m 3 3 9 3 9 9 3 9 z"),
        ("open", "m 2 2 10 2 10 10 o"),
    ];
    for (name, f) in shapes {
        for mode in ["alt", "wind"] {
            write!(s, "case in-{name}-{mode}\nd2path 0 {mode} {f}\n");
            for y in 0..=26 {
                for x in 0..=26 {
                    if (x + y * 3) % 4 == 0 {
                        writeln!(s, "d2in 0 {} {}", fmt(x as f64 / 2.0 - 0.5), fmt(y as f64 / 2.0 - 0.5));
                    }
                }
            }
            for _ in 0..30 {
                writeln!(s, "d2in 0 {} {}", fmt(r.range(-8, 104) as f64 / 8.0), fmt(r.range(-8, 104) as f64 / 8.0));
            }
            writeln!(s, "end");
        }
    }
    // the tolerance: points just outside a square's edge at 1/16 steps, tolerances 0.25 and others
    for tol in ["0.25", "0.5", "1", "0.01", "0"] {
        write!(s, "case intol-{tol}\nd2rect 0 0 0 8 8\n");
        for k in 0..12 {
            let d = fmt(8.0 + k as f64 / 16.0);
            writeln!(s, "d2in 0 {d} 4 {tol}\nd2in 0 4 {} {tol}", fmt(-(k as f64) / 16.0));
        }
        writeln!(s, "end");
    }
    // ellipses: points well inside or outside, and (by themselves) points near the curve
    for (k, (cx, cy, rx, ry)) in [(6.0, 6.0, 5.0, 3.0), (4.0, 5.0, 2.0, 4.5), (8.0, 8.0, 6.0, 6.0)].into_iter().enumerate() {
        let (mut far, mut near) = (String::new(), String::new());
        for _ in 0..120 {
            let (x, y) = (r.range(0, 128) as f64 / 8.0, r.range(0, 128) as f64 / 8.0);
            let v: f64 = ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2);
            let l = format!("d2in 0 {} {}\n", fmt(x), fmt(y));
            if (v.sqrt() - 1.0).abs() * rx.min(ry) < 0.75 { near += &l } else { far += &l }
        }
        writeln!(s, "case in-ell-{k}\nd2ell 0 {cx} {cy} {rx} {ry}\n{far}end\ncase in-ellnear-{k}\nd2ell 0 {cx} {cy} {rx} {ry}\n{near}end");
    }
    // relations: rectangles apart, overlapping, inside one another, the same, touching
    for i in 0..60 {
        let a = (r.range(0, 8), r.range(0, 8), r.range(1, 8), r.range(1, 8));
        let b = (r.range(0, 8), r.range(0, 8), r.range(1, 8), r.range(1, 8));
        writeln!(s, "case cmp-{i}\nd2rect 0 {} {} {} {}\nd2rect 1 {} {} {} {}\nd2cmp 0 1\nd2cmp 1 0\nend", a.0, a.1, a.0 + a.2, a.1 + a.3, b.0, b.1, b.0 + b.2, b.1 + b.3);
    }
    for (i, (a, b)) in [("0 0 8 8", "2 2 4 4"), ("0 0 8 8", "0 0 8 8"), ("0 0 4 4", "4 0 8 4"), ("0 0 4 4", "5 0 8 4"), ("0 0 4 4", "4.125 0 8 4"), ("0 0 8 8", "0 0 4 4")].iter().enumerate() {
        writeln!(s, "case cmpf-{i}\nd2rect 0 {a}\nd2rect 1 {b}\nd2cmp 0 1\nd2cmp 1 0\nend");
    }
    // (compared with Windows only for now: transformed curves, NaN in a path, just past the tolerance)
    writeln!(s, "case rrect-xf\nd2rrect 0 0 0 8 4 1 1\nd2bounds 0 0 1 -1 0 0 0\nend\ncase ell-xf\nd2ell 0 0 0 2 1\nd2bounds 0 0 1 -1 0 0 0\nend");
    for (i, m) in ["1 1 -1 1 0 0", "1 0 1 1 0 0", "2 1 0.5 -1 3 4", "0.75 -0.5 0.25 1.5 -2 1"].iter().enumerate() {
        writeln!(s, "case rrect-xf{i}\nd2rrect 0 0 0 8 4 1 1\nd2bounds 0 {m}\nd2rrect 1 1 1 7 9 3 2\nd2bounds 1 {m}\nend\ncase ell-xf{i}\nd2ell 0 0 0 2 1\nd2bounds 0 {m}\nd2ell 1 3 -2 4 0.5\nd2bounds 1 {m}\nend");
    }
    writeln!(s, "case path-nan2\nd2path 0 alt m 0 0 4 {NAN} 4 4 z\nd2bounds 0\nd2bounds 0 2 0 0 2 1 1\nd2path 1 alt m 0 0 4 0 4 4 z m {NAN} {NAN} 1 1 o\nd2bounds 1\nend");
    writeln!(s, "case path-nan\nd2path 0 alt m 0 0 {NAN} 4 4 4 z\nd2bounds 0\nend\ncase in-edge\nd2rect 0 0 0 8 8\nd2in 0 8.2505 4\nend");
    writeln!(s, "case cmp-same\nd2rect 0 1 1 3 3\nd2cmp 0 0\nend");
    writeln!(s, "case cmp-path\nd2path 0 alt m 0 0 8 0 8 8 0 8 z\nd2rect 1 2 2 4 4\nd2ell 2 20 20 1 1\nd2cmp 0 1\nd2cmp 1 0\nd2cmp 0 2\nd2cmp 2 0\nd2cmp 0 0\nend");
    writeln!(s, "case count-rect\nd2rect 0 0 0 1 1\nd2count 0\nend");
}

fn sink(s: &mut String) {
    // the path geometry's states (each case one geometry, opened, filled, closed, asked)
    let seqs = [
        "count",
        "open count",
        "open close count",
        "open close open",
        "open open",
        "open close close",
        "open begin 0 0 line 1 0 line 1 1 end close count",
        "open begin 0 0 line 1 0 close count",
        "open line 1 0 close count",
        "open end close count",
        "open begin 0 0 begin 1 1 end close count",
        "open begin 0 0 end begin 2 2 line 3 3 end close count",
        "open begin 0 0 line 1 0 end close begin 5 5 end close count",
        "open fill wind begin 0 0 line 1 0 line 0 1 end fill alt close count",
        "open begin 0 0 line 1 0 line 0 1 end fill wind close count",
        "open begin 0x7fc00000 0 line 1 0 end close count",
    ];
    for (i, q) in seqs.iter().enumerate() {
        writeln!(s, "case sink-{i}\nd2sink {q}\nend");
    }
}

fn color(r: &mut XorShift32, opaque: bool) -> String {
    let a = if opaque { 255 } else { *r.pick(&[0, 1, 64, 127, 128, 200, 254, 255]) };
    // (premultiplied targets: the color channels at most the alpha, and sometimes past it)
    let c = |r: &mut XorShift32| r.range(0, 255);
    format!("{} {} {} {a}", c(r), c(r), c(r))
}

fn draw(s: &mut String, r: &mut XorShift32) {
    writeln!(s, "case target\nd2target 4 2\nd2read\nend");
    // brushes keep their color as given
    writeln!(s, "case brush\nd2target 1 1\nd2brush 0.5 1 0 1\nd2brush -1 2 0x7fc00000 0.5\nd2brush 0 0 0 0x7f800000\nend");
    // Clear: every channel value (premultiplied by the alpha), opaque and not
    for a in [255, 254, 200, 128, 127, 64, 1, 0] {
        write!(s, "case clear-{a}\nd2target 16 1\n");
        for v in (0..256).step_by(16) {
            writeln!(s, "d2clear {v} {} {} {a}\nd2read", 255 - v, (v * 7) & 255);
        }
        writeln!(s, "end");
    }
    write!(s, "case clear-all\nd2target 1 1\n");
    for v in 0..256 {
        writeln!(s, "d2clear {v} {v} {v} 255\nd2read");
    }
    writeln!(s, "end");
    // aliased rectangles: integer, half and quarter edges, inverted, outside
    for i in 0..40 {
        let e = |r: &mut XorShift32| fmt(r.range(-8, 72) as f64 / 4.0);
        let aa = if i % 2 == 0 { "aliased" } else { "per" };
        let (a, b, c, d) = if i % 2 == 1 {
            // (antialiased: integer edges only, where coverage is all or nothing)
            (int(r, -2, 16), int(r, -2, 16), int(r, -2, 16), int(r, -2, 16))
        } else {
            (e(r), e(r), e(r), e(r))
        };
        writeln!(s, "case fill-{i}\nd2target 16 16\nd2aa {aa}\nd2clear 0 0 0 0\nd2fill {a} {b} {c} {d} {}\nd2read\nend", color(r, true));
    }
    // source-over: a translucent rectangle over a cleared target, many colors
    for i in 0..30 {
        writeln!(s, "case over-{i}\nd2target 8 4\nd2aa aliased\nd2clear {}\nd2fill 2 0 8 4 {}\nd2fill 0 2 6 4 {}\nd2read\nend", color(r, i % 3 != 0), color(r, false), color(r, false));
    }
    // antialiased edges: half and quarter pixel coverage
    for i in 0..12 {
        let e = |r: &mut XorShift32| fmt(r.range(0, 64) as f64 / 4.0);
        writeln!(s, "case aa-{i}\nd2target 16 4\nd2clear 0 0 0 0\nd2fill {} 0 {} 4 255 255 255 255\nd2read\nend", e(r), e(r));
    }
    // transforms: translate by quarters, scale by two
    for (i, m) in ["1 0 0 1 2 3", "2 0 0 2 0 0", "1 0 0 1 0.5 0.5", "-1 0 0 1 16 0", "0 1 1 0 0 0"].iter().enumerate() {
        writeln!(s, "case xform-{i}\nd2target 16 16\nd2aa aliased\nd2xform {m}\nd2fill 1 1 5 3 255 0 0 255\nd2read\nend");
    }
    // polygons, aliased, both fill modes
    for i in 0..30 {
        let n = r.range(3, 6);
        let p = polygon(r, n, 16);
        let mode = if i % 2 == 0 { "alt" } else { "wind" };
        writeln!(s, "case fillg-{i}\nd2target 16 16\nd2aa aliased\nd2path 0 {mode} {}\nd2fillg 0 {}\nd2read\nend", figure(&p, "z"), color(r, true));
    }
    writeln!(s, "case fillg-star\nd2target 16 16\nd2aa aliased\nd2path 0 alt m 8 0 12 16 0 5 16 5 4 16 z\nd2fillg 0 255 255 255 255\nd2read\nd2path 1 wind m 8 0 12 16 0 5 16 5 4 16 z\nd2clear 0 0 0 0\nd2fillg 1 255 255 255 255\nd2read\nend");
    // curves and antialiased colors over a background (compared with Windows only for now)
    writeln!(s, "case fill-ell\nd2target 16 16\nd2aa aliased\nd2ell 0 8 8 5 3\nd2fillg 0 255 255 255 255\nd2read\nend");
    writeln!(s, "case fill-ell-aa\nd2target 16 16\nd2ell 0 8 8 5 3\nd2fillg 0 255 255 255 255\nd2read\nend");
    for i in 0..12 {
        let e = |r: &mut XorShift32| fmt(r.range(0, 64) as f64 / 4.0);
        writeln!(s, "case aa-c{i}\nd2target 16 2\nd2clear {}\nd2fill {} 0 {} 2 {}\nd2read\nend", color(r, i % 2 == 0), e(r), e(r), color(r, i % 3 == 0));
    }
    writeln!(s, "case nort\nd2fill 0 0 1 1 0 0 0 255\nd2read\nend");
}

/// what the geometries give a sink (Simplify, Outline, Widen, CombineWithGeometry, Tessellate),
/// dense color space curves, antialiased coverage, relations between any shapes
fn curves(s: &mut String, r: &mut XorShift32) {
    // ellipses and rounded rectangles as cubics, and flattened at several tolerances
    let ells = ["0 0 1 1", "0 0 2 1", "3 -1 0.5 4", "8 8 6 6", "0 0 20 10", "0 0 100 100", "1 1 0 0", "1 1 -2 1", "0 0 0.125 0.125", "5 5 3 0"];
    for (i, e) in ells.iter().enumerate() {
        writeln!(s, "case simp-ell-{i}\nd2ell 0 {e}\nd2simp 0 cubics\nend");
        for tol in ["0.25", "1", "0.05", "0", "4"] {
            writeln!(s, "case flat-ell-{i}-{tol}\nd2ell 0 {e}\nd2simp 0 lines {tol}\nend");
        }
    }
    let rrs = ["0 0 8 4 1 1", "0 0 8 4 4 2", "0 0 8 4 10 10", "0 0 8 4 0 0", "0 0 8 4 -1 2", "8 4 0 0 1 1", "0 0 40 30 7 3", "0 0 8 4 0 2"];
    for (i, g) in rrs.iter().enumerate() {
        writeln!(s, "case simp-rrect-{i}\nd2rrect 0 {g}\nd2simp 0 cubics\nend");
        for tol in ["0.25", "1", "0.05"] {
            writeln!(s, "case flat-rrect-{i}-{tol}\nd2rrect 0 {g}\nd2simp 0 lines {tol}\nend");
        }
    }
    // paths and rectangles through a sink as they are
    for i in 0..10 {
        let n = r.range(2, 6);
        let p = polygon(r, n, 12);
        let mode = if i % 2 == 0 { "alt" } else { "wind" };
        writeln!(s, "case simp-path-{i}\nd2path 0 {mode} {} {}\nd2simp 0 cubics\nd2simp 0 lines\nend", figure(&p, "z"), figure(&polygon(r, 3, 12), "o"));
    }
    writeln!(s, "case simp-rect\nd2rect 0 1 2 5 7\nd2simp 0 cubics\nd2rect 1 5 7 1 2\nd2simp 1 lines\nend");
    // outlines, widenings, combinations, tessellations
    let shapes = ["d2rect 0 1 1 7 5", "d2path 0 alt m 6 0 9 12 0 4 12 4 3 12 z", "d2path 0 wind m 6 0 9 12 0 4 12 4 3 12 z", "d2path 0 alt m 0 0 6 0 6 6 0 6 z m 3 3 9 3 9 9 3 9 z", "d2ell 0 4 4 3 2", "d2path 0 alt m 1 1 5 1 5 5 o"];
    for (i, g) in shapes.iter().enumerate() {
        writeln!(s, "case outline-{i}\n{g}\nd2outline 0\nend\ncase tess-{i}\n{g}\nd2tess 0\nend");
        for w in ["1", "2.5", "0"] {
            writeln!(s, "case widen-{i}-{w}\n{g}\nd2widen 0 {w}\nend");
        }
    }
    let pairs = [("d2rect 0 0 0 4 4", "d2rect 1 2 2 6 6"), ("d2rect 0 0 0 4 4", "d2rect 1 5 5 6 6"), ("d2rect 0 0 0 8 8", "d2rect 1 2 2 4 4"), ("d2rect 0 0 0 4 4", "d2path 1 alt m 2 -2 6 2 2 6 -2 2 z"), ("d2ell 0 4 4 3 3", "d2rect 1 4 4 8 8"), ("d2path 0 alt m 0 0 6 0 6 6 0 6 z", "d2path 1 wind m 3 3 9 3 9 9 3 9 z")];
    for (i, (a, b)) in pairs.iter().enumerate() {
        for mode in ["union", "intersect", "xor", "exclude"] {
            writeln!(s, "case combine-{i}-{mode}\n{a}\n{b}\nd2combine 0 1 {mode}\nend");
        }
    }
    // relations between any two shapes: paths, ellipses, rounded rectangles
    for i in 0..40 {
        let mk = |r: &mut XorShift32, slot: u32| -> String {
            match r.range(0, 3) {
                0 => format!("d2ell {slot} {} {} {} {}", r.range(2, 10), r.range(2, 10), r.range(1, 5), r.range(1, 5)),
                1 => format!("d2rrect {slot} {} {} {} {} 1 1", r.range(0, 5), r.range(0, 5), r.range(6, 12), r.range(6, 12)),
                _ => {
                    let n = r.range(3, 6);
                    let p = polygon(r, n, 12);
                    format!("d2path {slot} {} {}", if r.chance(2) { "alt" } else { "wind" }, figure(&p, "z"))
                }
            }
        };
        let (a, b) = (mk(r, 0), mk(r, 1));
        writeln!(s, "case cmpg-{i}\n{a}\n{b}\nd2cmp 0 1\nd2cmp 1 0\nend");
    }
    // the color space curve: every 1/256, and random floats in 0..1
    for (from, to) in [(1, 2), (2, 1)] {
        write!(s, "case csd-{from}-{to}\n");
        for k in 1..256 {
            let v = fmt(k as f64 / 256.0);
            writeln!(s, "d2cs {from} {to} {v} {v} {v} 1");
        }
        writeln!(s, "end");
        write!(s, "case csr-{from}-{to}\n");
        for _ in 0..200 {
            let b: Vec<String> = (0..3).map(|_| format!("0x{:08x}", 0x3000_0000 + r.next() % 0x0f80_0000)).collect();
            writeln!(s, "d2cs {from} {to} {} 1", b.join(" "));
        }
        writeln!(s, "end");
    }
    // antialiased coverage: edges at sixteenths, white on an empty target, colors over colors
    for i in 0..24 {
        let e = |r: &mut XorShift32| fmt(r.range(0, 256) as f64 / 16.0);
        writeln!(s, "case aa16-{i}\nd2target 16 2\nd2fill {} 0 {} 1 255 255 255 255\nd2fill 0 {} 16 {} 255 255 255 255\nd2read\nend", e(r), e(r), fmt(1.0 + r.range(0, 16) as f64 / 16.0), fmt(2.0));
    }
    for i in 0..30 {
        let e = |r: &mut XorShift32| fmt(r.range(0, 64) as f64 / 4.0);
        writeln!(s, "case aac-{i}\nd2target 16 2\nd2clear {}\nd2fill {} 0 {} 2 {}\nd2read\nend", color(r, i % 2 == 0), e(r), e(r), color(r, i % 3 == 0));
    }
    for i in 0..12 {
        let p = polygon(r, 3, 16);
        writeln!(s, "case aapoly-{i}\nd2target 16 16\nd2path 0 alt {}\nd2fillg 0 255 255 255 255\nd2read\nend", figure(&p, "z"));
    }
    for (i, e) in ["8 8 5 3", "8 8 7.5 7.5", "4.5 4.5 2 2"].iter().enumerate() {
        writeln!(s, "case fillell-{i}\nd2target 16 16\nd2aa aliased\nd2ell 0 {e}\nd2fillg 0 255 255 255 255\nd2read\nend\ncase fillell-aa-{i}\nd2target 16 16\nd2ell 0 {e}\nd2fillg 0 255 255 255 255\nd2read\nend");
    }
    writeln!(s, "case fillrrect\nd2target 16 16\nd2aa aliased\nd2rrect 0 1 1 15 11 4 3\nd2fillg 0 255 255 255 255\nd2read\nend");
}

/// a float with a fractional part: a quarter step plus random low bits
fn frac(r: &mut XorShift32, lo: i64, hi: i64) -> String {
    fmt(r.range(lo * 64, hi * 64) as f64 / 64.0 + (r.next() % 1000) as f64 / 64000.0)
}

fn arith(s: &mut String, r: &mut XorShift32) {
    // the arithmetic of areas: polygons with fractional corners, one figure, either fill mode
    for i in 0..40 {
        let n = r.range(3, 7);
        let pts: Vec<String> = (0..n).map(|_| format!("{} {}", frac(r, -8, 8), frac(r, -8, 8))).collect();
        let mode = if i % 2 == 0 { "alt" } else { "wind" };
        writeln!(s, "case parea-{i}\nd2path 0 {mode} m {} z\nd2area 0\nd2tess 0\nend", pts.join(" "));
    }
    // curved areas at several tolerances, and their tessellation; lengths at other tolerances
    for i in 0..30 {
        let g = if i % 2 == 0 {
            format!("d2ell 0 {} {} {} {}", frac(r, -10, 10), frac(r, -10, 10), frac(r, 0, 8), frac(r, 0, 8))
        } else {
            format!("d2rrect 0 {} {} {} {} {} {}", frac(r, -10, 0), frac(r, -10, 0), frac(r, 1, 10), frac(r, 1, 10), frac(r, 0, 4), frac(r, 0, 4))
        };
        writeln!(s, "case carea-{i}\n{g}\nd2area 0\nd2area 0 1\nd2area 0 0.05\nd2tess 0\nd2len 0 1\nd2len 0 0\nend");
    }
    // bounds of curves through a transform
    for i in 0..30 {
        let g = if i % 2 == 0 {
            format!("d2ell 0 {} {} {} {}", frac(r, -10, 10), frac(r, -10, 10), frac(r, 0, 8), frac(r, 0, 8))
        } else {
            format!("d2rrect 0 {} {} {} {} {} {}", frac(r, -10, 0), frac(r, -10, 0), frac(r, 1, 10), frac(r, 1, 10), frac(r, 0, 4), frac(r, 0, 4))
        };
        let m: Vec<String> = (0..6).map(|_| frac(r, -3, 3)).collect();
        writeln!(s, "case cbounds-{i}\n{g}\nd2bounds 0 {}\nd2bounds 0 1 0 0 1 {} {}\nd2bounds 0 {} 0 0 {} 0 0\nend", m.join(" "), m[4], m[5], m[0], m[3]);
    }
    // curves filled through a transform (aliased)
    for (i, m) in ["0.7071 0.7071 -0.7071 0.7071 8 0", "1.5 0 0 0.5 1 2", "1 0.5 0 1 0 -2"].iter().enumerate() {
        writeln!(s, "case fillell-xf-{i}\nd2target 16 16\nd2aa aliased\nd2xform {m}\nd2ell 0 6 6 5 3\nd2fillg 0 255 255 255 255\nd2rrect 1 1 1 12 9 3 2\nd2fillg 1 0 0 255 128\nd2read\nend");
    }
}

/// a premultiplied B G R A bitmap of w x h as hex
fn bitmap(r: &mut XorShift32, w: i64, h: i64) -> String {
    let mut o = String::new();
    for _ in 0..w * h {
        let any = r.range(1, 255);
        let a = *r.pick(&[0, 255, 255, 128, any]);
        for _ in 0..3 {
            write!(o, "{:02x}", r.range(0, a + 1).min(255));
        }
        write!(o, "{a:02x}");
    }
    o
}

fn target(s: &mut String, r: &mut XorShift32) {
    // the target's state: size, dpi, format, mode, transform, tags; a state block; flush
    writeln!(s, "case info-0\nd2target 8 4\nd2info\nd2dpi 192 48\nd2info\nd2dpi 0 0\nd2info\nend");
    writeln!(s, "case info-1\nd2target 8 4\nd2aa aliased\nd2xform 1 2 3 4 5 6\nd2tags 5 6\nd2info\nd2flush\nd2info\nend");
    writeln!(s, "case state-0\nd2target 8 4\nd2xform 2 0 0 2 1 1\nd2aa aliased\nd2tags 3 4\nd2state save\nd2xform 1 0 0 1 0 0\nd2aa per\nd2tags 0 0\nd2info\nd2state restore\nd2info\nend");
    writeln!(s, "case state-1\nd2target 8 4\nd2state restore\nd2info\nend");
    // axis-aligned clips on fractions, both modes
    for i in 0..12 {
        let e = |r: &mut XorShift32, lo: i64, hi: i64| fmt(r.range(lo * 8, hi * 8) as f64 / 8.0);
        let mode = if i % 2 == 0 { "aliased" } else { "per" };
        writeln!(s, "case clip-{i}\nd2target 16 4\nd2clear {}\nd2clip {} {} {} {} {mode}\nd2fill 0 0 16 4 {}\nd2unclip\nd2read\nend", color(r, true), e(r, 0, 8), e(r, 0, 2), e(r, 8, 16), e(r, 2, 4), color(r, i % 3 == 0));
    }
    writeln!(s, "case clip-xf\nd2target 16 8\nd2xform 0.7071 0.7071 -0.7071 0.7071 8 0\nd2clip 1 1 6 6 aliased\nd2fill 0 0 16 16 255 255 255 255\nd2unclip\nd2read\nend");
    // brush opacity
    for i in 0..12 {
        let o = *r.pick(&["0.5", "0.25", "0.7", "0.3333", "0", "1", "0.01", "0.99"]);
        let aa = if i % 2 == 0 { "d2aa aliased\n" } else { "" };
        writeln!(s, "case fillo-{i}\nd2target 16 2\n{aa}d2clear {}\nd2fillo {} 0 {} 2 {} {o}\nd2read\nend", color(r, i % 4 != 3), fmt(r.range(0, 32) as f64 / 4.0), fmt(8.0 + r.range(0, 32) as f64 / 4.0), color(r, i % 3 == 0));
    }
    // gradients: linear and radial, either gamma, every extend mode, 1 to 4 stops in any order
    for i in 0..24 {
        let lin = i < 14;
        let gamma = if i % 2 == 0 { "22" } else { "10" };
        let ext = ["clamp", "wrap", "mirror"][i % 3];
        let n = r.range(1, 5);
        let stops: Vec<String> = (0..n).map(|_| format!("{} {}", fmt(r.range(-2, 10) as f64 / 8.0), { let o = r.chance(2); color(r, o) })).collect();
        let g = if lin {
            format!("lin {gamma} {ext} {} {} {} {}", q(r, 16), q(r, 4), q(r, 16), q(r, 4))
        } else {
            format!("rad {gamma} {ext} {} {} {} {} {} {}", q(r, 16), q(r, 4), fmt(r.range(-8, 8) as f64 / 4.0), fmt(r.range(-4, 4) as f64 / 4.0), fmt(r.range(1, 40) as f64 / 4.0), fmt(r.range(1, 16) as f64 / 4.0))
        };
        writeln!(s, "case grad-{i}\nd2target 16 4\nd2aa aliased\nd2grad 0 0 16 4 {g} {n} {}\nd2read\nend", stops.join(" "));
    }
    // bitmaps drawn and as brushes
    for i in 0..12 {
        let (w, h) = (r.range(1, 5), r.range(1, 5));
        let mode = if i % 2 == 0 { "nearest" } else { "linear" };
        let o = *r.pick(&["1", "0.5", "0.25"]);
        let src = if i % 3 == 0 { format!(" 0.5 0 {} {}", w, fmt(h as f64 - 0.5)) } else { String::new() };
        writeln!(s, "case bmp-{i}\nd2target 16 8\nd2clear {}\nd2bmp 0 {w} {h} {}\nd2drawbmp 0 {} {} {} {} {o} {mode}{src}\nd2read\nend", color(r, true), bitmap(r, w, h), q(r, 4), q(r, 2), fmt(4.0 + r.range(0, 48) as f64 / 4.0), fmt(2.0 + r.range(0, 24) as f64 / 4.0));
    }
    for i in 0..9 {
        let (w, h) = (r.range(1, 4), r.range(1, 4));
        let ex = ["clamp", "wrap", "mirror"];
        let m = if i % 2 == 1 { " 1.5 0 0 1.5 0.5 0" } else { "" };
        writeln!(s, "case bbrush-{i}\nd2target 16 8\nd2aa aliased\nd2bmp 0 {w} {h} {}\nd2bbrush 0 0 0 16 8 {} {} {}{m}\nd2read\nend", bitmap(r, w, h), ex[i % 3], ex[(i / 3) % 3], if i % 4 < 2 { "nearest" } else { "linear" });
    }
    // strokes: lines, rectangles and geometries, aliased and antialiased
    for i in 0..16 {
        let aa = if i % 2 == 0 { "d2aa aliased\n" } else { "" };
        let w = *r.pick(&["1", "2", "0.5", "3", "1.5"]);
        let op = match i % 4 {
            0 | 1 => format!("d2line {} {} {} {} {w} 255 255 255 255", q(r, 16), q(r, 12), q(r, 16), q(r, 12)),
            2 => format!("d2drawrect {} {} {} {} {w} 255 255 255 255", q(r, 6), q(r, 4), fmt(8.0 + r.range(0, 32) as f64 / 4.0), fmt(6.0 + r.range(0, 20) as f64 / 4.0)),
            _ => format!("d2ell 0 8 6 {} {}\nd2drawg 0 {w} 255 255 255 255", fmt(2.0 + r.range(0, 20) as f64 / 4.0), fmt(2.0 + r.range(0, 12) as f64 / 4.0)),
        };
        writeln!(s, "case stroke-{i}\nd2target 16 12\n{aa}{op}\nd2read\nend");
    }
    // layers: opacity, content bounds, geometric masks
    for i in 0..6 {
        let mask = if i % 2 == 1 { " 0" } else { "" };
        writeln!(s, "case layer-{i}\nd2target 16 4\nd2aa aliased\nd2path 0 alt m 0 0 12 0 4 4 z\nd2clear {}\nd2layer {} 0 {} 4 {}{mask}\nd2fill 0 0 16 4 {}\nd2poplayer\nd2read\nend", color(r, true), r.range(0, 6), r.range(8, 17), *r.pick(&["1", "0.5", "0.25"]), color(r, i % 3 == 0));
    }
}

/// more of the target's state, clips and opacity: odd dpi, state blocks used twice, clips that
/// Clear goes through, two clips at once, a turned antialiased clip, opacities past 0..1
fn target_more(s: &mut String, r: &mut XorShift32) {
    for (i, d) in ["72 100", "0 96", "96 0", "-96 96", "1 1", "300 7", "96 -1", "-1 -1"].iter().enumerate() {
        writeln!(s, "case dpi-{i}\nd2target 8 4\nd2dpi 120 144\nd2dpi {d}\nd2info\nend");
    }
    writeln!(s, "case state-2\nd2target 8 4\nd2tags 1 2\nd2state save\nd2tags 3 4\nd2xform 1 0 0 1 2 3\nd2state save\nd2tags 5 6\nd2aa aliased\nd2state restore\nd2info\nd2state restore\nd2info\nend");
    let e = |r: &mut XorShift32, lo: i64, hi: i64| fmt(r.range(lo * 8, hi * 8) as f64 / 8.0);
    for i in 0..4 {
        let mode = if i % 2 == 0 { "aliased" } else { "per" };
        writeln!(s, "case clipclear-{i}\nd2target 16 4\nd2clear {}\nd2clip {} {} {} {} {mode}\nd2clear {}\nd2unclip\nd2read\nend", color(r, true), e(r, 0, 8), e(r, 0, 2), e(r, 8, 16), e(r, 2, 4), color(r, i < 2));
    }
    for i in 0..8 {
        let m1 = if i % 2 == 0 { "aliased" } else { "per" };
        let m2 = if i % 4 < 2 { "per" } else { "aliased" };
        writeln!(s, "case clipnest-{i}\nd2target 16 4\nd2clear {}\nd2clip {} {} {} {} {m1}\nd2clip {} {} {} {} {m2}\nd2fill 0 0 16 4 {}\nd2unclip\nd2unclip\nd2read\nend", color(r, true), e(r, 0, 8), e(r, 0, 2), e(r, 8, 16), e(r, 2, 4), e(r, 0, 8), e(r, 0, 2), e(r, 8, 16), e(r, 2, 4), color(r, i % 3 == 0));
    }
    for i in 0..6 {
        writeln!(s, "case clipaa-{i}\nd2target 16 4\nd2clear {}\nd2clip {} {} {} {} per\nd2fill {} {} {} {} {}\nd2unclip\nd2read\nend", color(r, true), e(r, 0, 8), e(r, 0, 2), e(r, 8, 16), e(r, 2, 4), e(r, 0, 8), e(r, 0, 2), e(r, 8, 16), e(r, 2, 4), color(r, i % 2 == 0));
    }
    writeln!(s, "case clip-unbal\nd2target 8 2\nd2clip 0 0 4 2 aliased\nd2fill 0 0 8 2 255 0 0 255\nd2read\nd2fill 0 0 8 2 0 255 0 255\nd2read\nend");
    writeln!(s, "case clip-pop0\nd2target 8 2\nd2fill 0 0 8 2 255 0 0 255\nd2unclip\nd2fill 0 0 8 2 0 255 0 255\nd2read\nd2fill 0 0 4 2 0 0 255 255\nd2read\nend");
    writeln!(s, "case clip-xfper\nd2target 16 8\nd2xform 0.7071 0.7071 -0.7071 0.7071 8 0\nd2clip 1.3 1 6 6 per\nd2fill 0 0 16 16 255 255 255 255\nd2unclip\nd2read\nend");
    writeln!(s, "case clip-xfscale\nd2target 16 8\nd2xform 1.5 0 0 0.75 0.25 0.5\nd2clip 1 1 6 6 per\nd2fill 0 0 16 16 200 100 50 255\nd2unclip\nd2read\nend");
    for (i, o) in ["1.5", "-0.5", "2", "0.5", "0.7", "0.25"].iter().enumerate() {
        writeln!(s, "case fillo-x{i}\nd2target 16 2\nd2clear {}\nd2fillo {} 0.25 {} 1.625 {} {o}\nd2read\nend", color(r, true), frac(r, 0, 4), frac(r, 8, 16), color(r, i % 2 == 0));
    }
    // layers: fractional content bounds, masks with any coverage, nested, under a clip, through
    // a transform, opacities past 0..1, left pushed, popped on the wrong kind
    for i in 0..10 {
        let mask = if i % 2 == 0 { format!("d2path 0 alt m {} {} {} {} {} {} z\n", frac(r, 0, 6), frac(r, 0, 2), frac(r, 10, 16), frac(r, 0, 2), frac(r, 4, 12), frac(r, 2, 4)) } else { "d2rect 0 2.5 0.5 12.5 3.5\n".into() };
        let o = *r.pick(&["1", "0.5", "0.3", "0.75", "1.5", "-0.5", "0.01"]);
        writeln!(s, "case layerx-{i}\nd2target 16 4\n{mask}d2clear {}\nd2layer {} {} {} {} {o} 0\nd2fill {} 0 {} 4 {}\nd2poplayer\nd2read\nend", color(r, true), frac(r, 0, 6), frac(r, 0, 2), frac(r, 8, 16), frac(r, 2, 4), frac(r, 0, 4), frac(r, 10, 16), color(r, i % 3 == 0));
    }
    writeln!(s, "case layer-nest\nd2target 16 4\nd2clear 10 200 30 255\nd2layer 0 0 12 4 0.5\nd2fill 0 0 16 4 200 10 30 255\nd2layer 4 0 16 4 0.5\nd2fill 0 0 16 4 30 10 200 200\nd2poplayer\nd2poplayer\nd2read\nend");
    writeln!(s, "case layer-clip\nd2target 16 4\nd2clear 10 200 30 255\nd2clip 2.5 0.25 13.375 3.5 per\nd2layer 0 0 12 4 0.75\nd2fill 0 0 16 4 200 10 30 255\nd2poplayer\nd2unclip\nd2read\nend");
    writeln!(s, "case layer-inclip\nd2target 16 4\nd2clear 10 200 30 255\nd2layer 0 0 12 4 0.75\nd2clip 2.5 0.25 13.375 3.5 per\nd2fill 0 0 16 4 200 10 30 255\nd2unclip\nd2poplayer\nd2read\nend");
    writeln!(s, "case layer-xf\nd2target 16 8\nd2path 0 alt m 0 0 6 0 2 3 z\nd2xform 2 0 0 2 0.5 0.25\nd2clear 10 200 30 255\nd2layer 0.5 0 6.25 3 0.5 0\nd2fill 0 0 8 4 200 10 30 255\nd2poplayer\nd2read\nend");
    writeln!(s, "case layer-unbal\nd2target 8 2\nd2clear 10 200 30 255\nd2layer 0 0 4 2 1\nd2fill 0 0 8 2 255 0 0 255\nd2read\nd2fill 0 0 8 2 0 0 255 255\nd2read\nend");
    writeln!(s, "case layer-pop0\nd2target 8 2\nd2poplayer\nd2fill 0 0 8 2 255 0 0 255\nd2read\nend");
    writeln!(s, "case layer-pop1\nd2target 8 2\nd2clip 0 0 4 2 aliased\nd2poplayer\nd2fill 0 0 8 2 255 0 0 255\nd2read\nend");
    writeln!(s, "case layer-pop2\nd2target 8 2\nd2layer 0 0 4 2 1\nd2unclip\nd2fill 0 0 8 2 255 0 0 255\nd2read\nend");
    writeln!(s, "case layer-pop3\nd2target 8 2\nd2fill 0 0 8 2 0 255 0 255\nd2clip 0 0 4 2 aliased\nd2poplayer\nd2fill 0 0 8 2 255 0 0 255\nd2read\nd2fill 0 0 2 2 0 0 255 255\nd2read\nend");
    writeln!(s, "case layer-pop4\nd2target 8 2\nd2fill 0 0 8 2 0 255 0 255\nd2poplayer\nd2fill 0 0 8 2 255 0 0 255\nd2read\nend");
    writeln!(s, "case layer-pop5\nd2target 8 2\nd2fill 0 0 8 2 0 255 0 255\nd2layer 0 0 4 2 1\nd2unclip\nd2read\nd2fill 0 0 2 2 0 0 255 255\nd2read\nend");
    writeln!(s, "case layer-nest2\nd2target 8 2\nd2fill 0 0 8 2 0 255 0 255\nd2layer 0 0 4 2 1\nd2fill 0 0 8 2 255 0 0 255\nd2poplayer\nd2layer 4 0 8 2 0.5\nd2fill 0 0 8 2 0 0 255 255\nd2poplayer\nd2read\nend");
}

/// gradients made to read the interpolation off: one row of 64 pixels, two stops at 0 and 1,
/// spans from 16 to 16384 pixels and starts far before the row, both gammas, a radial one
fn gradfit(s: &mut String) {
    let pairs = ["0 0 0 0 255 1 255 255 255 255", "0 255 0 0 255 1 0 0 255 255", "0 0 0 0 0 1 255 255 255 255", "0 10 200 90 255 1 240 30 160 128"];
    let spans = [(0.0, 64.0), (0.0, 16.0), (0.0, 256.0), (0.0, 1024.0), (0.0, 16384.0), (-192.0, 64.0), (32.0, 0.0), (0.25, 63.5)];
    let mut i = 0;
    for gamma in ["22", "10"] {
        for (pi, pair) in pairs.iter().enumerate() {
            for (si, &(a, b)) in spans.iter().enumerate() {
                if pi > 1 && si > 2 {
                    continue;
                }
                writeln!(s, "case gradfit-{i}\nd2target 64 1\nd2aa aliased\nd2grad 0 0 64 1 lin {gamma} clamp {} 0 {} 0 2 {pair}\nd2read\nend", fmt(a), fmt(b));
                i += 1;
            }
        }
        for ext in ["clamp", "wrap", "mirror"] {
            writeln!(s, "case gradfit-{i}\nd2target 64 1\nd2aa aliased\nd2grad 0 0 64 1 lin {gamma} {ext} 8 0 24 0 2 {}\nd2read\nend", pairs[0]);
            i += 1;
            writeln!(s, "case gradfit-{i}\nd2target 64 1\nd2aa aliased\nd2grad 0 0 64 1 rad {gamma} {ext} 0 0 0 0 48 0.5 2 {}\nd2read\nend", pairs[1]);
            i += 1;
        }
    }
}

/// DrawBitmap aliased, through world transforms, past the source's edges; bitmap brushes
/// through world transforms and with odd brush transforms
fn bitmaps_more(s: &mut String, r: &mut XorShift32) {
    for i in 0..12 {
        let (w, h) = (r.range(1, 5), r.range(1, 5));
        let mode = if i % 2 == 0 { "nearest" } else { "linear" };
        let aa = if i % 4 < 2 { "d2aa aliased\n" } else { "" };
        let xf = ["", "d2xform 1.5 0 0 0.75 1.25 0.5\n", "d2xform 0.8 0.6 -0.6 0.8 6 0\n", "d2xform -1 0 0 1 16 0\n"][i % 4];
        let src = if i % 3 == 0 { format!(" -0.5 0.25 {} {}", fmt(w as f64 + 0.75), fmt(h as f64 - 0.25)) } else { String::new() };
        writeln!(s, "case bmpx-{i}\nd2target 16 8\n{aa}{xf}d2clear {}\nd2bmp 0 {w} {h} {}\nd2drawbmp 0 {} {} {} {} 1 {mode}{src}\nd2read\nend", color(r, true), bitmap(r, w, h), frac(r, 0, 4), frac(r, 0, 2), frac(r, 6, 14), frac(r, 4, 8));
    }
    for i in 0..8 {
        let (w, h) = (r.range(1, 5), r.range(1, 5));
        let mode = if i % 2 == 0 { "nearest" } else { "linear" };
        let ex = ["clamp", "wrap", "mirror"][i % 3];
        let xf = ["", "d2xform 1 0 0 1 0.5 0.25\n", "d2xform 0.8 0.6 -0.6 0.8 6 0\n", "d2xform 2 0 0 2 0 0\n"][i % 4];
        let m = ["0.7 0.2 -0.3 1.1 0.25 0.5", "-1 0 0 1 3 0", "2.5 0 0 0.5 0 0", "1 0.5 0 1 -2 1"][(i / 2) % 4];
        writeln!(s, "case bbrushx-{i}\nd2target 16 8\nd2aa aliased\n{xf}d2bmp 0 {w} {h} {}\nd2bbrush 0 0 0 16 8 {ex} {ex} {mode} {m}\nd2read\nend", bitmap(r, w, h));
    }
}

/// layers made to read the composition off: one row of 64 pixels, a mask whose coverage runs
/// 0 to 64 samples along the row, opaque and translucent content, opacities across 0..1
fn layerfit(s: &mut String) {
    let mut i = 0;
    for o in ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1", "0.3333", "0.05"] {
        for c in ["200 10 30 255", "60 220 140 128", "255 255 255 64"] {
            writeln!(s, "case layerfit-{i}\nd2target 64 2\nd2path 0 alt m 0 0 64 0 64 2 0 2 z\nd2path 1 alt m 0 0 64 2 0 2 z\nd2clear 30 120 200 255\nd2layer 0 0 64 2 {o} 1\nd2fill 0 0 64 2 {c}\nd2poplayer\nd2read\nend");
            i += 1;
        }
    }
    for o in ["0.3", "0.7"] {
        writeln!(s, "case layerfit-{i}\nd2target 64 2\nd2clear 30 120 200 255\nd2layer 0.25 0.125 63.875 1.875 {o}\nd2fill 0 0 64 2 60 220 140 128\nd2poplayer\nd2read\nend");
        i += 1;
    }
}

/// DrawBitmap source rectangles past or outside the bitmap, and bitmap brush mappings that
/// tell which axis a linear sample lerps along first
fn bitmapfit(s: &mut String, r: &mut XorShift32) {
    let srcs = ["-1.5 0.5 2.5 2.5", "0.5 -1.25 2.5 2.75", "0.25 0.5 4.5 2.5", "0.5 0.25 2.5 5.25", "-1 -1 4 4", "-0.75 0.5 2.25 2.5", "5 5 7 7", "2.5 0.5 1 2.5", "0 0 3 -1"];
    for (i, src) in srcs.iter().enumerate() {
        let mode = if i % 2 == 0 { "nearest" } else { "linear" };
        writeln!(s, "case bmpsrc-{i}\nd2target 16 8\nd2aa aliased\nd2clear {}\nd2bmp 0 3 3 {}\nd2drawbmp 0 0.5 0.75 13.25 7.5 1 {mode} {src}\nd2read\nend", color(r, true), bitmap(r, 3, 3));
    }
    let ms = ["0 1 -1 0 8 0", "0 -1 1 0 0 8", "1 0.3 0 1 0 0", "1 0 0.3 1 0 0", "1.3 0 0 0.7 0.1 0.2", "-1.3 0 0 0.7 9 0.2", "1.3 0.001 0 0.7 0.1 0.2", "0.6 0.8 -0.8 0.6 4 1", "1.25 0 0 -1.5 0 7", "0 1.3 0.7 0 0.25 0.5"];
    for (i, m) in ms.iter().enumerate() {
        let ex = ["wrap", "mirror", "clamp"][i % 3];
        writeln!(s, "case bbrushfit-{i}\nd2target 16 8\nd2aa aliased\nd2bmp 0 3 3 {}\nd2bbrush 0 0 0 16 8 {ex} {ex} linear {m}\nd2read\nend", bitmap(r, 3, 3));
    }
    for (i, xf) in ["0 1 -1 0 16 0", "1 0.25 0 1 0 0", "1.5 0 0 1.25 0 0"].iter().enumerate() {
        writeln!(s, "case bbrushfit-xf{i}\nd2target 16 8\nd2aa aliased\nd2xform {xf}\nd2bmp 0 3 3 {}\nd2bbrush 0 -8 -8 24 24 wrap wrap linear 1.3 0 0 0.7 0.1 0.2\nd2read\nend", bitmap(r, 3, 3));
    }
}

/// antialiased clips made to read the blend off: pixel (2a + 1, 2b + 1) under a clip whose
/// right and bottom edges cut a/8 and b/8 into it (a b of 64 samples), translucent and opaque
/// fills; rotated clips (their bounding box) with the box's edges sweeping across a pixel
fn clipfit(s: &mut String) {
    for (i, c) in ["44 107 187 64", "200 30 90 128", "20 240 120 200", "250 250 250 255", "90 60 30 10"].iter().enumerate() {
        writeln!(s, "case clipfit-{i}\nd2target 18 18\nd2clear 37 125 30 255");
        for a in 0..9 {
            for b in 0..9 {
                let (x, y) = (2 * a, 2 * b);
                writeln!(s, "d2clip {x}.5 {y}.5 {} {} per\nd2fill 0 0 18 18 {c}\nd2unclip", fmt(x as f64 + 1.0 + a as f64 / 8.0), fmt(y as f64 + 1.0 + b as f64 / 8.0));
            }
        }
        writeln!(s, "d2read\nend");
    }
    for i in 0..32 {
        let tx = fmt(8.0 + i as f64 / 32.0);
        let (m, name) = if i % 2 == 0 { ("0.7071 0.7071 -0.7071 0.7071", "45") } else { ("0.866 0.5 -0.5 0.866", "30") };
        writeln!(s, "case clipxf-{i}\nd2target 16 8\nd2xform {m} {tx} 0\nd2clip 1.3 1 6 6 per\nd2xform 1 0 0 1 0 0\nd2fill 0 0 16 8 255 255 255 255\nd2unclip\nd2read\nend");
        let _ = name;
    }
}

/// fills with a vertex past 2^23 pixels, where the 28.4 rasterizer has no room (D2D.FILL.HUGE)
fn huge(s: &mut String) {
    for (i, v) in ["9000000", "-9000000", "16777216", "1e9"].iter().enumerate() {
        let aa = if i % 2 == 0 { "" } else { "d2aa aliased\n" };
        writeln!(s, "case fillhuge-{i}\nd2target 8 4\n{aa}d2clear 10 20 30 255\nd2path 0 alt m 1 1 {v} 2 1 3 z\nd2fillg 0 200 100 50 255\nd2fill 0 0 {v} 2 50 60 70 255\nd2read\nend");
    }
}

/// linear bitmap brushes under world transforms that shear, turn or swap the axes, with brush
/// matrices that keep or mix them: which way the four texels are weighed
fn brushworld(s: &mut String, r: &mut XorShift32) {
    let worlds = ["1 0.25 0 1 0 0", "1 0 0.25 1 0 0", "0.866 0.5 -0.5 0.866 4 -2", "0 1.5 -1 0 16 0", "1.2 0.3 0.1 0.9 0 0", "-1 0 0 1 16 0", "1 0.001 0 1 0 0"];
    let brushes = ["1.3 0 0 0.7 0.1 0.2", "0.9 0.4 -0.2 1.1 0.3 0"];
    let mut i = 0;
    for w in worlds {
        for b in brushes {
            writeln!(s, "case bbrushwx-{i}\nd2target 16 8\nd2aa aliased\nd2xform {w}\nd2bmp 0 3 3 {}\nd2bbrush 0 -16 -16 32 32 wrap wrap linear {b}\nd2read\nend", bitmap(r, 3, 3));
            i += 1;
        }
    }
}

/// DrawGeometry on straight closed figures (miter joins, sharp corners past the miter limit),
/// open figures, aliased and antialiased, through transforms
fn strokefit(s: &mut String, r: &mut XorShift32) {
    let paths = ["m 2.3 1.7 13.6 2.2 7.9 10.4 z", "m 1.5 1.5 14.5 1.5 14.5 10.5 1.5 10.5 z", "m 2 6 14 5 2 7 z", "m 3.25 2.5 12.75 9.5 12.75 2.5 3.25 9.5 z", "m 2.1 2.2 13.7 3.1 9.2 9.8 5.4 6.1 z m 6 4 9 4 8 7 z", "m 2.5 9 8 2 13.5 9 o", "m 2 2 14 2 2 10 14 10 o"];
    let mut i = 0;
    for p in paths {
        for (w, aa, xf) in [("1", "", ""), ("2.5", "d2aa aliased\n", ""), ("0.75", "", "d2xform 0.9 0.3 -0.3 0.9 2 -1\n"), ("4", "", "")] {
            writeln!(s, "case strokefit-{i}\nd2target 16 12\n{aa}{xf}d2clear {}\nd2path 0 alt {p}\nd2drawg 0 {w} {}\nd2read\nend", color(r, true), color(r, false));
            i += 1;
        }
    }
}

/// bounds of curves through a transform, pulled apart: ellipses at the origin turned only,
/// moved off it, the transform moving them, and general ones with several transforms each
fn xfbounds(s: &mut String, r: &mut XorShift32) {
    let rot = |r: &mut XorShift32| {
        let a = r.range(0, 6283) as f64 / 1000.0;
        let k = r.range(32, 160) as f64 / 64.0;
        // The native matrix stores FLOATs. Drop host libm's low f64 bits before
        // printing, so Windows and Linux generate the same case file.
        let coeff = |v| f64::from(crate::model::gppath::to32(crate::model::gdiplus::Round::Nearest, v));
        let c = coeff(a.cos() * k);
        let s = coeff(a.sin() * k);
        [c, s, -s, c]
    };
    let dy = |r: &mut XorShift32, lo: i64, hi: i64| fmt(r.range(lo * 16, hi * 16) as f64 / 16.0);
    for i in 0..24 {
        let g = if i % 2 == 0 { format!("d2ell 0 0 0 {} {}", dy(r, 1, 6), dy(r, 1, 6)) } else { format!("d2rrect 0 {} {} {} {} {} {}", dy(r, -6, -1), dy(r, -6, -1), dy(r, 1, 6), dy(r, 1, 6), dy(r, 0, 3), dy(r, 0, 3)) };
        let mut o = format!("case xfb-rot-{i}\n{g}\n");
        for _ in 0..4 {
            let m = rot(r);
            o += &format!("d2bounds 0 {} {} {} {} 0 0\n", fmt(m[0]), fmt(m[1]), fmt(m[2]), fmt(m[3]));
        }
        for _ in 0..4 {
            let m = rot(r);
            o += &format!("d2bounds 0 {} {} {} {} {} {}\n", fmt(m[0]), fmt(m[1]), fmt(m[2]), fmt(m[3]), frac(r, -6, 6), frac(r, -6, 6));
        }
        writeln!(s, "{o}end");
    }
    for i in 0..24 {
        let g = if i % 2 == 0 { format!("d2ell 0 {} {} {} {}", frac(r, -10, 10), frac(r, -10, 10), frac(r, 0, 8), frac(r, 0, 8)) } else { format!("d2rrect 0 {} {} {} {} {} {}", frac(r, -10, 0), frac(r, -10, 0), frac(r, 1, 10), frac(r, 1, 10), frac(r, 0, 4), frac(r, 0, 4)) };
        let mut o = format!("case xfb-ctr-{i}\n{g}\n");
        for _ in 0..4 {
            let m = rot(r);
            o += &format!("d2bounds 0 {} {} {} {} 0 0\n", fmt(m[0]), fmt(m[1]), fmt(m[2]), fmt(m[3]));
        }
        for _ in 0..4 {
            let m: Vec<String> = (0..6).map(|_| frac(r, -3, 3)).collect();
            o += &format!("d2bounds 0 {}\n", m.join(" "));
        }
        writeln!(s, "{o}end");
    }
}

/// DrawBitmap source rectangles that are empty, turned round, or outside the bitmap, one way
/// at a time, with both interpolations; a 4 x 3 bitmap of opaque texels
fn bmpsrcfit(s: &mut String, r: &mut XorShift32) {
    let srcs = [
        "5 5 7 7", "-3 -3 -1 -1", "5 1 7 2", "-3 1 -1 2", "1 5 2 7", "1 -3 2 -1", "3 1 1 2", "1 2 3 1", "3 2 1 1", "1 1 1 2", "1 1 3 1", "2 2 2 2",
        "4 1 6 2", "1 3 2 5", "0 0 4 0", "0 3 4 3", "4 0 4 3", "0 0 0 3", "4.5 0 5 3", "0 -2 4 -0.5", "-1 0.5 0.25 2.5", "3.75 0.5 6 2.5", "0 0 4 -1", "0 0 -1 3",
    ];
    let mut i = 0;
    for mode in ["nearest", "linear"] {
        for src in srcs {
            let px: String = (0..12).map(|_| format!("{:02x}{:02x}{:02x}ff", r.byte(), r.byte(), r.byte())).collect();
            writeln!(s, "case bmpsrcfit-{i}\nd2target 16 8\nd2aa aliased\nd2clear {}\nd2bmp 0 4 3 {px}\nd2drawbmp 0 0.5 0.75 13.25 7.5 1 {mode} {src}\nd2read\nend", color(r, true));
            i += 1;
        }
    }
}

/// the geometries xfb-ctr-* miss, through transforms of few rounding steps: shears and
/// turns by dyadic factors, the same with a translation
fn xfbounds_more(s: &mut String) {
    let geoms = [
        "d2ell 0 0.4874375 -3.896546875 7.037171875 4.902140625",
        "d2ell 0 4.292125 -5.831296875 5.793234375 7.86309375",
        "d2ell 0 -3.222703125 4.936015625 5.97175 5.959046875",
        "d2ell 0 -0.48653125 -5.624578125 6.990609375 6.106734375",
        "d2ell 0 8.78415625 -1.774265625 4.11884375 7.5035",
        "d2ell 0 0.5 -3.75 7 5",
    ];
    let ms = ["1 1 -1 1 0 0", "1 0.5 -0.5 1 0 0", "0.5 -1 1 0.5 0 0", "1 0 0.5 1 0 0", "1 0.25 0 1 0 0", "1 1 -1 1 3 -2", "2 1 -1 2 0.5 0.25", "0.75 -0.5 0.25 1.5 0 0"];
    for (i, g) in geoms.iter().enumerate() {
        let mut o = format!("case xfbm-{i}\n{g}\n");
        for m in ms {
            o += &format!("d2bounds 0 {m}\n");
        }
        writeln!(s, "{o}end");
    }
}

/// DrawGeometry of random straight paths: three to five corners, closed or open, sharp turns
/// and thin figures among them, widths from a quarter pixel to five, either antialiasing,
/// sometimes through a world transform
fn strokemore(s: &mut String, r: &mut XorShift32) {
    for i in 0..48 {
        let n = r.range(3, 6);
        let pts: Vec<String> = (0..n).map(|_| format!("{} {}", frac(r, 1, 15), frac(r, 1, 11))).collect();
        let end = if i % 3 == 2 { "o" } else { "z" };
        let w = fmt(r.range(1, 21) as f64 / 4.0);
        let aa = if i % 2 == 1 { "d2aa aliased\n" } else { "" };
        let xf = if i % 5 == 4 { "d2xform 0.8 0.6 -0.6 0.8 4 -2\n" } else { "" };
        writeln!(s, "case strokemore-{i}\nd2target 16 12\n{aa}{xf}d2clear {}\nd2path 0 alt m {} {end}\nd2drawg 0 {w} {}\nd2read\nend", color(r, true), pts.join(" "), color(r, false));
    }
}

/// more source rectangles turned round by the cut, on each side, both interpolations, to pull
/// apart which ones linear interpolation drops
fn bmpsrcmore(s: &mut String, r: &mut XorShift32) {
    let srcs = ["-3 1 -0.5 2", "-0.5 1 -0.25 2", "-3 -3 -0.5 2", "4.25 1 5 2", "4.5 4 6 5", "1 -3 2 -0.25", "1 -0.5 2 -0.25", "1 3.25 2 4", "-2 -2 -1 5", "-1 -1 6 -0.5", "6 -1 7 4", "0.5 4 3.5 5"];
    let mut i = 0;
    for mode in ["linear", "nearest"] {
        for src in srcs {
            let px: String = (0..12).map(|_| format!("{:02x}{:02x}{:02x}ff", r.byte(), r.byte(), r.byte())).collect();
            writeln!(s, "case bmpsrcmore-{i}\nd2target 16 8\nd2aa aliased\nd2clear {}\nd2bmp 0 4 3 {px}\nd2drawbmp 0 0.5 0.75 13.25 7.5 1 {mode} {src}\nd2read\nend", color(r, true));
            i += 1;
        }
    }
}

/// strokes wider than twice a side: small rectangles both ways round, thin triangles and open
/// figures with short segments, to show what the widener does where a join's inner side
/// passes the segment before it
fn strokewide(s: &mut String, r: &mut XorShift32) {
    for i in 0..36 {
        let (x, y) = (r.range(32, 72) as f64 / 8.0 + 1.0 / 64.0, r.range(24, 56) as f64 / 8.0 + 3.0 / 128.0);
        let pts = match i % 4 {
            0 | 1 => {
                let (w, h) = (r.range(1, 12) as f64 / 8.0, r.range(1, 12) as f64 / 8.0);
                let c = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
                let c: Vec<_> = if i % 4 == 0 { c.to_vec() } else { c.iter().rev().copied().collect() };
                c.iter().map(|p| format!("{} {}", fmt(p.0), fmt(p.1))).collect::<Vec<_>>().join(" ")
            }
            _ => (0..r.range(3, 4)).map(|_| format!("{} {}", frac(r, 3, 11), frac(r, 2, 8))).collect::<Vec<_>>().join(" "),
        };
        let end = if i % 4 == 3 { "o" } else { "z" };
        let w = fmt(r.range(4, 24) as f64 / 4.0);
        let aa = if i % 2 == 1 { "d2aa aliased\n" } else { "" };
        writeln!(s, "case strokewide-{i}\nd2target 16 12\n{aa}d2clear {}\nd2path 0 alt m {pts} {end}\nd2drawg 0 {w} {}\nd2read\nend", color(r, true), color(r, false));
    }
}

/// linear gradients moved by 1/32 of a pixel at a time: over 256 pixels every texel's
/// fraction in steps of 1/32, over 64 pixels the ties at texel halves one by one; red to blue
/// and black to white, both gammas, to map the sampled value against the position exactly
fn gradscan(s: &mut String) {
    let pairs = ["0 255 0 0 255 1 0 0 255 255", "0 0 0 0 255 1 255 255 255 255"];
    let mut i = 0;
    for gamma in ["22", "10"] {
        for pair in pairs {
            for span in [256.0, 64.0] {
                for m in 0..32 {
                    let d = f64::from(m) / 32.0;
                    writeln!(s, "case gradscan-{i}\nd2target 64 1\nd2aa aliased\nd2grad 0 0 64 1 lin {gamma} clamp {} 0 {} 0 2 {pair}\nd2read\nend", fmt(-d), fmt(span - d));
                    i += 1;
                }
            }
        }
    }
}

/// a figure with one side short against the width, turning through angles from sharp to
/// shallow at its ends: whether a join's inner lobe takes away where it passes the quads
fn strokelobe(s: &mut String, r: &mut XorShift32) {
    for i in 0..48 {
        let (x, y) = (7.0 + (r.range(0, 15) as f64) / 16.0, 5.0 + (r.range(0, 15) as f64) / 16.0);
        let short = (r.range(2, 8) as f64) / 8.0;
        let ang = |r: &mut XorShift32| (r.range(10, 170) as f64).to_radians();
        let (a1, a2) = (ang(r), ang(r));
        let (l1, l2) = ((r.range(20, 40) as f64) / 8.0, (r.range(20, 40) as f64) / 8.0);
        let p0 = (x - l1 * a1.cos(), y - l1 * a1.sin());
        let p1 = (x, y);
        let p2 = (x + short, y);
        let p3 = (x + short + l2 * a2.cos(), y - l2 * a2.sin());
        let pts = [p0, p1, p2, p3].iter().map(|p| format!("{} {}", fmt((p.0 * 64.0).round() / 64.0), fmt((p.1 * 64.0).round() / 64.0))).collect::<Vec<_>>().join(" ");
        let end = if i % 3 == 2 { "z" } else { "o" };
        let w = fmt((r.range(8, 24) as f64) / 4.0);
        let aa = if i % 2 == 1 { "d2aa aliased\n" } else { "" };
        writeln!(s, "case strokelobe-{i}\nd2target 16 12\n{aa}d2clear {}\nd2path 0 alt m {pts} {end}\nd2drawg 0 {w} {}\nd2read\nend", color(r, true), color(r, false));
    }
}

/// ellipses and rounded rectangles through CreateTransformedGeometry, bounds with and without a
/// world transform: the inner geometry's bounds through both transforms (D2D.XF, D2D.BOUNDS.ELLXF)
fn xfell(s: &mut String, r: &mut XorShift32) {
    for i in 0..16 {
        let q = |r: &mut XorShift32, a: i64, b: i64| fmt(r.range(a, b) as f64 / 8.0);
        let g = if i % 2 == 0 {
            format!("d2ell 0 {} {} {} {}", q(r, -64, 64), q(r, -64, 64), q(r, 4, 64), q(r, 4, 64))
        } else {
            format!("d2rrect 0 {} {} {} {} {} {}", q(r, -64, 0), q(r, -64, 0), q(r, 8, 64), q(r, 8, 64), q(r, 0, 24), q(r, 0, 24))
        };
        let m = |r: &mut XorShift32| Vec::<_>::from_fn(6, |_| q(r, -16, 16)).join(" ");
        let (m1, m2) = (m(r), m(r));
        writeln!(s, "case xfell-{i}\n{g}\nd2xf 1 0 {m1}\nd2bounds 1\nd2bounds 1 {m2}\nend");
    }
}

/// what the clean-room notes leave open, asked: crossing polygons past 16 DIP (ComputeArea's
/// 2^20 workspace no longer exact; Tessellate's 1/64 one still is), a stroke turning back on
/// itself (180 degrees), tight curves under a wide pen (the widener's refinement arcs, as lines and as cubics), and the special case of equal radii
fn probes(s: &mut String, r: &mut XorShift32) {
    for i in 0..8 {
        let n = r.range(4, 8);
        let pts: Vec<String> = (0..n).map(|_| format!("{} {}", frac(r, -400, 400), frac(r, -400, 400))).collect();
        let mode = if i % 2 == 0 { "alt" } else { "wind" };
        writeln!(s, "case pareabig-{i}\nd2path 0 {mode} m {} z\nd2area 0\nd2tess 0\nend", pts.join(" "));
    }
    for (i, w) in ["1", "2.5"].iter().enumerate() {
        let g = "d2path 0 alt m 2 6 12 6 5 6 o";
        writeln!(s, "case widenturn-{i}\n{g}\nd2widen 0 {w}\nend\ncase strketurn-{i}\nd2target 16 12\n{g}\nd2drawg 0 {w} 255 255 255 255\nd2read\nend");
    }
    for (i, (e, w)) in [("8 6 1.5 1", "4"), ("8 6 3 0.5", "3"), ("8 6 0.75 0.75", "2.5")].iter().enumerate() {
        writeln!(s, "case widentight-{i}\nd2ell 0 {e}\nd2widen 0 {w}\nend\ncase strketight-{i}\nd2target 16 12\nd2ell 0 {e}\nd2drawg 0 {w} 255 255 255 255\nd2read\nend");
    }
    // the refinement arcs as cubics (turns past the refinement, past 90 degrees too), asked
    for (i, (e, w)) in [("8 6 4 0.25", "6"), ("8 6 5 0.5", "8"), ("8 6 3 1", "5"), ("6 6 4 0.1", "1")].iter().enumerate() {
        writeln!(s, "case widenarc-{i}\nd2ell 0 {e}\nd2widen 0 {w}\nend\ncase strkarc-{i}\nd2target 16 12\nd2ell 0 {e}\nd2drawg 0 {w} 255 255 255 255\nd2read\nend");
    }
    // CCompactShape's special case of equal radii: an inner circle, a sharp inner rectangle
    for (i, (g, w)) in [("d2ell 0 8 6 3 3", "2"), ("d2ell 0 8 6 1 1", "1.5"), ("d2rrect 0 2 2 14 10 1 1", "3"), ("d2rrect 0 2 2 14 10 2 2", "1"), ("d2rrect 0 2 2 14 10 9 9", "2")].iter().enumerate() {
        writeln!(s, "case widenround-{i}\n{g}\nd2widen 0 {w}\nend");
    }
    // what is still open, asked: crossing figures past 2^31 area workspace units (D2D.AREA.CURVE),
    // an Outline past 16 DIP (D2D.SIMP), a stroke under a skew (an elliptic pen) and a rounded
    // rectangle's own stroke (D2D.RT)
    for (i, k) in ["3000", "5000"].iter().enumerate() {
        writeln!(s, "case pareahuge-{i}\nd2path 0 alt m -{k} -{k} {k} {k} {k} -{k} -{k} {k} z\nd2area 0\nend");
    }
    writeln!(s, "case outlinebig-0\nd2path 0 alt m -40 -40 40 40 40 -40 -40 40 z\nd2outline 0\nend");
    writeln!(s, "case strkskew-0\nd2target 16 12\nd2xform 1 0 0.5 1 0 0\nd2path 0 alt m 2 2 10 8 3 9 z\nd2drawg 0 1.5 255 255 255 255\nd2read\nend");
    writeln!(s, "case strkrrect-0\nd2target 16 12\nd2rrect 0 2 2 14 10 2 1\nd2drawg 0 1.5 255 255 255 255\nd2read\nend");
    for (i, (e, w)) in [("8 6 3 3", "2"), ("8 6 1 1", "1.5")].iter().enumerate() {
        writeln!(s, "case strkround-{i}\nd2target 16 12\nd2ell 0 {e}\nd2drawg 0 {w} 255 255 255 255\nd2read\nend");
    }
    // the elliptic pen (a skew, a non-uniform scale, a reflection; curves and sharp corners
    // under it), DrawGeometry of rectangles (antialiased, under a skew), and a layer's mask with
    // curves (D2D.RT, still open)
    for (i, (x, g, w)) in [
        ("1 0 0.5 1 0 0", "d2ell 0 7 6 4 3", "2"),
        ("2 0 0 0.75 0 0", "d2path 0 wind m 1 2 7 3 2 12 z", "1.5"),
        ("-1 0 0 1 16 0", "d2path 0 alt m 2 2 12 4 4 10 o", "2.5"),
        ("1 0.25 -0.5 1 3 0", "d2path 0 alt m 1 1 12 2 3 3 o", "1"),
        ("0.75 0 0.25 1.5 0 0", "d2rrect 0 2 2 14 6 2 1", "1.25"),
    ].iter().enumerate() {
        writeln!(s, "case strkpen-{i}\nd2target 16 12\nd2xform {x}\n{g}\nd2drawg 0 {w} 255 255 255 255\nd2read\nend");
    }
    for (i, (x, aa, w)) in [("1 0 0 1 0 0", "per", "1.5"), ("1 0 0.5 1 0 0", "per", "1"), ("1 0 0.5 1 0 0", "aliased", "2"), ("1 0 0 1 0.25 0.5", "per", "9")].iter().enumerate() {
        writeln!(s, "case strkrect-{i}\nd2target 16 12\nd2aa {aa}\nd2xform {x}\nd2rect 0 2.5 2 12 9.5\nd2drawg 0 {w} 255 255 255 255\nd2read\nend");
    }
    writeln!(s, "case layercurve-0\nd2target 16 12\nd2ell 0 8 6 5 4\nd2layer 0 0 16 12 1 0\nd2fill 0 0 16 12 238 191 70 255\nd2poplayer\nd2read\nend");
    writeln!(s, "case pareahuge-2\nd2path 0 alt m -3000 -3000 3000 3000 3000 -3000 0.0001 3000 z\nd2area 0\nend");
    writeln!(s, "case outlinehuge-0\nd2path 0 alt m -3000 -3000 3000 3000 3000 -3000 -3000 3000 z\nd2outline 0\nend");
    writeln!(s, "case layercurve-1\nd2target 16 12\nd2ell 0 8 6 7 5\nd2layer 2 1 13 10 1 0\nd2fill 0 0 16 12 238 191 70 255\nd2poplayer\nd2read\nend");
    writeln!(s, "case pareahuge-3\nd2path 0 alt m -200000000 -200000000 200000000 200000000 200000000 -200000000 -200000000 200000000 z\nd2area 0\nend");
    writeln!(s, "case tess-centered-cubic-crossing-vertex-and-ear
d2path 0 alt m -3e+13 -2e+13 c -1e+13 6e+13 1e+13 -6e+13 3e+13 2e+13 3e+13 -2e+13 -3e+13 2e+13 z
d2tess 0 19531250000
end
case tess-centered-cubic-crossing-vertex
d2path 0 alt m -3.3e+13 -2.2e+13 c -1.1e+13 6.6e+13 1.1e+13 -6.6e+13 3.3e+13 2.2e+13 3.3e+13 -2.2e+13 -3.3e+13 2.2e+13 z
d2tess 0 10742187500
end
case tess-centered-cubic-crossing-translated-ear
d2path 0 alt m -1.3194135339e+13 -8.79609511936e+12 c -4.3980423168e+12 2.63882769695e+13 4.39805070541e+12 -2.63882811638e+13 1.31941437276e+13 8.79609092506e+12 1.31941437276e+13 -8.79609511936e+12 -1.3194135339e+13 8.79609092506e+12 z
d2tess 0 34359738368
end
case tess-centered-cubic-crossing-sheared-contour
d2path 0 alt m -2.41892558111e+13 -1.75921860444e+13 c -1.53931627889e+13 5.27765581332e+13 1.53931627889e+13 -5.27765581332e+13 2.41892558111e+13 1.75921860444e+13 2.85873023222e+13 -1.75921860444e+13 -2.85873023222e+13 1.75921860444e+13 z
d2tess 0 17179869184
end
case tess-centered-cubic-crossing-axis-exchanged-contour
d2path 0 alt m 2.75e+25 2e+25 c 1.75e+25 -6e+25 -1.75e+25 6e+25 -2.75e+25 -2e+25 -3.25e+25 2e+25 3.25e+25 -2e+25 z
d2tess 0 9.765625e+21
end");
    writeln!(s, "case tess-cubic-center-row-rightward-coarse
d2path 0 alt m -1.31855495987e+13 -8.8003879895e+12 c -4.38945657651e+12 2.63839840993e+13 4.4066364457e+12 -2.63925740339e+13 1.32027294679e+13 8.79179805491e+12 1.32027294679e+13 -8.8003879895e+12 -1.31855495987e+13 8.79179805491e+12 z
d2tess 0 34359738368
end
case tess-cubic-center-row-rightward-fine
d2path 0 alt m -5.27421983949e+13 -3.5201551958e+13 c -1.7557826306e+13 1.05535936397e+14 1.76265457828e+13 -1.05570296136e+14 5.28109178716e+13 3.51671922196e+13 5.28109178716e+13 -3.5201551958e+13 -5.27421983949e+13 3.51671922196e+13 z
d2tess 0 17179869184
end
case tess-cubic-center-row-rightward-sheared
d2path 0 alt m -2.86044821914e+13 -1.75835961098e+13 c -2.21620312474e+12 5.27851480678e+13 2.18184338637e+12 -5.27679681987e+13 2.8570122453e+13 1.7600775979e+13 2.41720759419e+13 -1.75835961098e+13 -2.42064356803e+13 1.7600775979e+13 z
d2tess 0 34359738368
end
case tess-cubic-center-row-leftward-coordinate-control
d2path 0 alt m 7.03687441777e+13 -1.14349209289e+14 c -2.11106232533e+14 -8.79609302221e+12 2.11106232533e+14 8.79609302221e+12 -7.03687441777e+13 1.14349209289e+14 7.03687441777e+13 9.67570232443e+13 -7.03687441777e+13 -9.67570232443e+13 z
d2tess 0 34359738368
end
case tess-cubic-center-row-leftward-ear-control
d2path 0 alt m 4.39804860826e+12 -6.59707081523e+12 c -1.31941374362e+13 -2.19902430413e+12 1.31941416305e+13 2.19902220698e+12 -4.39804441395e+12 6.59706871808e+12 4.39804860826e+12 6.59706871808e+12 -4.39804441395e+12 -6.59707081523e+12 z
d2tess 0 2147483648
end");
    writeln!(s, "case tess-centered-cubic-recut-right-rightward-recut
d2path 0 alt m -4.3980465111e+12 -6.04731395277e+12 c 1.31941395333e+13 -3.84829069722e+12 -1.31941395333e+13 3.84829069722e+12 4.3980465111e+12 6.04731395277e+12 -4.3980465111e+12 7.14682558054e+12 4.3980465111e+12 -7.14682558054e+12 z
d2tess 0 8589934592
end
case tess-centered-cubic-recut-right-leftward-first-half
d2path 0 alt m 2.875e+15 -2e+15 c 1.375e+15 6e+15 -1.375e+15 -6e+15 -2.875e+15 2e+15 -3.125e+15 -2e+15 3.125e+15 2e+15 z
d2tess 0 976562500000
end
case tess-centered-cubic-recut-right-ends-above-center
d2path 0 alt m 2.498046875e+18 -1.9990234375e+18 c 2.498046875e+18 6.0009765625e+18 -2.501953125e+18 -5.9990234375e+18 -2.501953125e+18 2.0009765625e+18 -3.501953125e+18 -1.9990234375e+18 3.498046875e+18 2.0009765625e+18 z m 5.998046875e+18 9.765625e+14 4.998046875e+18 9.765625e+14 3.498046875e+18 2.0009765625e+18 6.498046875e+18 2.0009765625e+18 z
d2tess 0 4.8828125e+14
end
case tess-centered-cubic-recut-right-transformed-contour
d2path 0 alt m 8.79824050586e+12 1.29181878845e+13 c -2.6386131583e+13 5.22160649011e+12 2.63904265503e+13 -5.22375397376e+12 -8.79394553856e+12 -1.29203353682e+13 8.79824050586e+12 -1.34700911821e+13 -8.79394553856e+12 1.34679436984e+13 z
d2tess 0 34359738368
end
case tess-centered-cubic-recut-right-leftward-second-half-control
d2path 0 alt m -3.21875e+13 1.9921875e+13 c -2.1875e+12 -6.0078125e+13 2.8125e+12 5.9921875e+13 3.28125e+13 -2.0078125e+13 2.78125e+13 1.9921875e+13 -2.71875e+13 -2.0078125e+13 z
d2tess 0 156250000000
end
case tess-centered-cubic-recut-right-leftward-below-center-control
d2path 0 alt m -2.31069240525e+13 1.7600775979e+13 c -1.87088775414e+13 -5.27679681987e+13 1.8674517803e+13 5.27851480678e+13 2.30725643141e+13 -1.75835961098e+13 2.96696340808e+13 1.7600775979e+13 -2.97039938191e+13 -1.75835961098e+13 z
d2tess 0 34359738368
end");
    writeln!(s, "case tess-centered-ear-diagonal
d2path 0 alt m 5.27765749105e+13 -2.85873107108e+13 c -1.05553099489e+14 -4.83785200108e+13 1.05553133044e+14 4.83785032335e+13 -5.2776541356e+13 2.85872939336e+13 3.5184388866e+13 3.95824102113e+13 -3.51843553116e+13 -3.95824269885e+13 z
d2tess 0 34359738368
end
case tess-centered-ear-degenerate
d2path 0 alt m 3.30068236698e+12 -2.40625542758e+12 c -6.59492228301e+12 -1.78778013696e+12 6.5992172503e+12 1.78563265331e+12 -3.29638739968e+12 2.40410794394e+12 2.2011707392e+12 2.06051056026e+12 -2.1968757719e+12 -2.0626580439e+12 z
d2tess 0 4294967296
end
case tess-centered-ear-independent-contour
d2path 0 alt m 3.00048828125e+15 -2.00024414062e+15 c -5.99951171875e+15 -2.00024414062e+15 6.00048828125e+15 1.99975585938e+15 -2.99951171875e+15 1.99975585938e+15 2.00048828125e+15 1.99975585938e+15 -1.99951171875e+15 -2.00024414062e+15 z
d2tess 0 7.8125e+12
end
case tess-centered-ear-negative-side-control
d2path 0 alt m 5.27851480678e+13 -4.50842717061e+13 c -1.05544526332e+14 -1.53974577562e+13 1.05561706201e+14 1.53888678216e+13 -5.27679681987e+13 4.50756817715e+13 3.51929620234e+13 2.85830073549e+13 -3.51757821542e+13 -2.85915972895e+13 z
d2tess 0 68719476736
end");
    writeln!(s, "case tess-centered-uncut-right-span-west
d2path 0 alt m -3e+13 2e+13 c 6e+13 2e+13 -6e+13 -2e+13 3e+13 -2e+13 -2e+13 -2e+13 2e+13 2e+13 z
d2tess 0 19531250000
end
case tess-centered-uncut-right-span-east-below-center
d2path 0 alt m 2.375e+13 3e+13 c 1.25e+13 -6e+13 -1.25e+13 6e+13 -2.375e+13 -3e+13 -1.75e+13 2e+13 1.75e+13 -2e+13 z
d2tess 0 19531250000
end
case tess-centered-uncut-left-span-west-above-center
d2path 0 alt m -7.03687106232e+13 1.05553099489e+14 c -7.03687106232e+13 -2.1110624931e+14 7.03687777321e+13 2.11106215756e+14 7.03687777321e+13 -1.05553133044e+14 7.03687777321e+13 7.03687274004e+13 -7.03687106232e+13 -7.03687609549e+13 z
d2tess 0 137438953472
end
case tess-centered-uncut-right-span-east-above-center-control
d2path 0 alt m -7.04374636544e+13 -1.05518756528e+14 c -7.04374636544e+13 2.11140592271e+14 7.03000247009e+13 -2.11071872795e+14 7.03000247009e+13 1.05587476005e+14 7.03000247009e+13 -7.03343844393e+13 -7.04374636544e+13 7.0403103916e+13 z
d2tess 0 549755813888
end
case tess-centered-uncut-left-span-west-below-center-control
d2path 0 alt m -9.01599534776e+13 1.05553116266e+14 c -3.07863255777e+13 -2.11106232533e+14 3.07863255777e+13 2.11106232533e+14 9.01599534776e+13 -1.05553116266e+14 5.71746046444e+13 7.03687441777e+13 -5.71746046444e+13 -7.03687441777e+13 z
d2tess 0 137438953472
end");
    writeln!(s, "case tess-centered-recut-left-previous-cut-west
d2path 0 alt m 3.375e+13 -2e+13 c -1.25e+12 6e+13 1.25e+12 -6e+13 -3.375e+13 2e+13 -2.625e+13 -2e+13 2.625e+13 2e+13 z m 6e+13 0 5e+13 0 2.625e+13 2e+13 5.625e+13 2e+13 z
d2tess 0 4882812500
end
case tess-centered-recut-left-translated-cubic
d2path 0 alt m 3.07863255777e+13 -1.75921860444e+13 c -4.3980465111e+12 5.27765581332e+13 4.3980465111e+12 -5.27765581332e+13 -3.07863255777e+13 1.75921860444e+13 -2.19902325555e+13 -1.75921860444e+13 2.19902325555e+13 1.75921860444e+13 z m 5.27765581332e+13 0 4.3980465111e+13 0 2.19902325555e+13 1.75921860444e+13 4.83785116221e+13 1.75921860444e+13 z
d2tess 0 8589934592
end
case tess-centered-recut-left-independent-cubic
d2path 0 alt m 3.00390625e+13 -1.998046875e+13 c 1.00390625e+13 6.001953125e+13 -9.9609375e+12 -5.998046875e+13 -2.99609375e+13 2.001953125e+13 -2.99609375e+13 -1.998046875e+13 3.00390625e+13 2.001953125e+13 z m 6.00390625e+13 19531250000 5.00390625e+13 19531250000 3.00390625e+13 2.001953125e+13 6.00390625e+13 2.001953125e+13 z
d2tess 0 39062500000
end
case tess-centered-recut-left-previous-cut-east-control
d2path 0 alt m 3.575e+13 -2.2e+13 c 2.75e+12 6.6e+13 -2.75e+12 -6.6e+13 -3.575e+13 2.2e+13 -3.025e+13 -2.2e+13 3.025e+13 2.2e+13 z
d2tess 0 10742187500
end");
    writeln!(s, "case tess-centered-left-predecessor-positive-endpoint
d2path 0 alt m -3e+13 -2e+13 c -1e+13 6e+13 1e+13 -6e+13 3e+13 2e+13 3e+13 -2e+13 -3e+13 2e+13 z m -6e+13 0 -5e+13 0 -3e+13 2e+13 -6e+13 2e+13 z
d2tess 0 19531250000
end
case tess-centered-left-predecessor-leftward-spans
d2path 0 alt m 7.04374636544e+13 -1.05587476005e+14 c -2.11037513056e+14 -3.52187318272e+13 2.1117495201e+14 3.51500123505e+13 -7.03000247009e+13 1.05518756528e+14 7.04374636544e+13 1.05518756528e+14 -7.03000247009e+13 -1.05587476005e+14 z
d2tess 0 34359738368
end
case tess-centered-left-predecessor-independent-cubic
d2path 0 alt m -5.27765497446e+13 -3.5184388866e+13 c -1.75921776558e+13 1.05553099489e+14 1.7592194433e+13 -1.05553133044e+14 5.27765665219e+13 3.51843553116e+13 5.27765665219e+13 -3.5184388866e+13 -5.27765497446e+13 3.51843553116e+13 z m -1.05553107878e+14 -16777216 -8.79609218335e+13 -16777216 -5.27765497446e+13 3.51843553116e+13 -1.05553107878e+14 3.51843553116e+13 z
d2tess 0 137438953472
end
case tess-centered-left-predecessor-negative-endpoint-control
d2path 0 alt m -7.14682558054e+12 -4.3980465111e+12 c -549755813888 1.31941395333e+13 549755813888 -1.31941395333e+13 7.14682558054e+12 4.3980465111e+12 6.04731395277e+12 -4.3980465111e+12 -6.04731395277e+12 4.3980465111e+12 z
d2tess 0 4294967296
end");
    writeln!(s, "case tess-crossing-ear-left-ear-rightward
d2path 0 alt m 2.09375047684e+25 -3.00000095367e+25 c 1.81250047684e+25 5.99999904633e+25 -1.81249952316e+25 -6.00000095367e+25 -2.09374952316e+25 2.99999904633e+25 -1.93749952316e+25 -2.00000095367e+25 1.93750047684e+25 1.99999904633e+25 z
d2tess 0 4.8828125e+21
end
case tess-crossing-ear-left-ear-leftward
d2path 0 alt m -2.69380306862e+13 -1.7592194433e+13 c -7.14682138624e+12 5.27765497446e+13 7.14682977485e+12 -5.27765665219e+13 2.69380390748e+13 1.75921776558e+13 2.5838527447e+13 -1.7592194433e+13 -2.58385190584e+13 1.75921776558e+13 z
d2tess 0 34359738368
end
case tess-crossing-ear-left-ear-positive-center
d2path 0 alt m -4.40148248494e+13 -3.5201551958e+13 c -4.40148248494e+13 1.05535936397e+14 4.39461053727e+13 -1.05570296136e+14 4.39461053727e+13 3.51671922196e+13 6.15382914171e+13 -3.5201551958e+13 -6.16070108938e+13 3.51671922196e+13 z m -1.05587476005e+14 -17179869184 -8.79952899604e+13 -17179869184 -6.16070108938e+13 3.51671922196e+13 -1.14383569027e+14 3.51671922196e+13 z
d2tess 0 17179869184
end
case tess-crossing-ear-right-ear-exact-crossing
d2path 0 alt m -1.47746874982e+13 8.77891315302e+12 c 618475290624 -2.64054589358e+13 -481036337152 2.63710991974e+13 1.49121264517e+13 -8.81327289139e+12 1.16135915684e+13 8.77891315302e+12 -1.14761526149e+13 -8.81327289139e+12 z
d2tess 0 17179869184
end
case tess-crossing-ear-right-ear-consecutive-vertices
d2path 0 alt m -3.001953125e+15 2.5615234375e+15 c 5.998046875e+15 8.740234375e+14 -6.001953125e+15 -8.759765625e+14 2.998046875e+15 -2.5634765625e+15 -2.001953125e+15 -1.6259765625e+15 1.998046875e+15 1.6240234375e+15 z
d2tess 0 1.5625e+13
end
case tess-crossing-ear-right-ear-positive-center
d2path 0 alt m -5.94079876383e+13 3.51671922196e+13 c 2.16466351718e+12 -1.05570296136e+14 -2.23338299392e+12 1.05535936397e+14 5.93392681615e+13 -3.5201551958e+13 4.61451286282e+13 3.51671922196e+13 -4.6213848105e+13 -3.5201551958e+13 z m -1.05587476005e+14 -17179869184 -8.79952899604e+13 -17179869184 -4.6213848105e+13 -3.5201551958e+13 -9.89904062382e+13 -3.5201551958e+13 z
d2tess 0 137438953472
end
case tess-crossing-ear-left-ear-positive-control
d2path 0 alt m -5.27765497446e+13 -3.5184388866e+13 c -1.75921776558e+13 1.05553099489e+14 1.7592194433e+13 -1.05553133044e+14 5.27765665219e+13 3.51843553116e+13 5.27765665219e+13 -3.5184388866e+13 -5.27765497446e+13 3.51843553116e+13 z m -1.05553107878e+14 -16777216 -8.79609218335e+13 -16777216 -5.27765497446e+13 3.51843553116e+13 -1.05553107878e+14 3.51843553116e+13 z
d2tess 0 137438953472
end");
    writeln!(s, "case tess-delayed-ear-right-origin-reflected
d2path 0 alt m 26938030686200 -17592194433000 c 7146821386240 52776549744600 -7146829774850 -52776566521900 -26938039074800 17592177655800 -25838527447000 -17592194433000 25838519058400 17592177655800 z
d2tess 0 34359738368
end
case tess-delayed-ear-right-origin-tolerance
d2path 0 alt m -14774687498200 8778913153020 c 618475290624 -26405458935800 -481036337152 26371099197400 14912126451700 -8813272891390 11613591568400 8778913153020 -11476152614900 -8813272891390 z
d2tess 0 12884901888
end
case tess-delayed-ear-left-zero-row
d2path 0 alt m -4.39117456343e+13 -3.51500123505e+13 c -4.39117456343e+13 1.05587476005e+14 4.40491845878e+13 -1.05518756528e+14 4.40491845878e+13 3.52187318272e+13 6.16413706322e+13 -3.51500123505e+13 -6.15039316787e+13 3.52187318272e+13 z m -1.0548439679e+14 34359738368 -8.78922107453e+13 34359738368 -6.15039316787e+13 3.52187318272e+13 -1.14280489812e+14 3.52187318272e+13 z
d2tess 0 8589934592
end
case tess-delayed-ear-right-delayed-exact
d2path 0 alt m 2.88407053926e+12 -2.20009699738e+12 c 2.33431472538e+12 6.59599602483e+12 -2.33860969267e+12 -6.59814350848e+12 -2.88836550656e+12 2.19794951373e+12 -3.71299922739e+12 -2.20009699738e+12 3.7087042601e+12 2.19794951373e+12 z m 6.59492228301e+12 -1073741824 5.49541065523e+12 -1073741824 3.7087042601e+12 2.19794951373e+12 7.00723914342e+12 2.19794951373e+12 z
d2tess 0 536870912
end
case tess-delayed-ear-right-short-delay-control
d2path 0 alt m 4.61794967552e+13 -3.5184388866e+13 c 3.7383403733e+13 1.05553099489e+14 -3.73833869558e+13 -1.05553133044e+14 -4.6179479978e+13 3.51843553116e+13 -5.93736195113e+13 -3.5184388866e+13 5.93736362885e+13 3.51843553116e+13 z m 1.05553124655e+14 -16777216 8.79609386107e+13 -16777216 5.93736362885e+13 3.51843553116e+13 1.12150194422e+14 3.51843553116e+13 z
d2tess 0 68719476736
end
case tess-delayed-ear-right-span-control
d2path 0 alt m 3.07863255777e+13 -1.75921860444e+13 c -4.3980465111e+12 5.27765581332e+13 4.3980465111e+12 -5.27765581332e+13 -3.07863255777e+13 1.75921860444e+13 -2.19902325555e+13 -1.75921860444e+13 2.19902325555e+13 1.75921860444e+13 z m 5.27765581332e+13 0 4.3980465111e+13 0 2.19902325555e+13 1.75921860444e+13 4.83785116221e+13 1.75921860444e+13 z
d2tess 0 8589934592
end");
    writeln!(s, "case tesshuge-0\nd2path 0 alt m -300000 -300000 300000 -300000 0 300000 z\nd2tess 0\nend");
    writeln!(s, "case strkinf-0\nd2target 16 12\nd2path 0 alt m 2 2 12 4 4 10 z\nd2drawg 0 inf 255 255 255 255\nd2read\nend");
    writeln!(s, "case pareahuge-4\nd2ell 0 200000000 100000000 300000000 150000000\nd2area 0\nend");
    writeln!(s, "case workspace-cubic-self-crossing-outline-curve-anchor
d2path 0 alt m -3e+13 -2e+13 c -1e+13 6e+13 1e+13 -6e+13 3e+13 2e+13 3e+13 -2e+13 -3e+13 2e+13 z
d2outline 0 19531250000
end
case workspace-cubic-self-crossing-outline-straight-on-center-row
d2path 0 alt m 2e+13 2.75e+13 c -6e+13 1.75e+13 6e+13 -1.75e+13 -2e+13 -2.75e+13 2e+13 -3.25e+13 -2e+13 3.25e+13 z
d2outline 0 9765625000
end
case workspace-cubic-self-crossing-outline-shifted-straight-anchor
d2path 0 alt m -2.99999904633e+13 -2.00000047684e+13 c -9.99999046326e+12 5.99999952316e+13 1.00000095367e+13 -6.00000047684e+13 3.00000095367e+13 1.99999952316e+13 3.00000095367e+13 -2.00000047684e+13 -2.99999904633e+13 1.99999952316e+13 z
d2outline 0 19531250000
end
case workspace-cubic-self-crossing-intersect-straight-anchor
d2path 0 alt m -3e+13 -2e+13 c -1e+13 6e+13 1e+13 -6e+13 3e+13 2e+13 3e+13 -2e+13 -3e+13 2e+13 z
d2path 1 wind m -2e+13 -1e+13 2e+13 -1e+13 2e+13 1e+13 -2e+13 1e+13 z
d2combine 0 1 intersect 19531250000
end
case workspace-cubic-self-crossing-intersect-mirrored-contour
d2path 0 alt m -1.05553082712e+14 -8.35629004882e+13 c 2.11106266087e+14 -4.39804818883e+13 -2.11106198979e+14 4.39804483338e+13 1.05553149821e+14 8.35628669338e+13 -7.03687106232e+13 6.15726343782e+13 7.03687777321e+13 -6.15726679327e+13 z
d2path 1 wind m -3.51843385344e+13 -7.4766807466e+13 -3.51843385344e+13 6.59706808893e+13 3.51844056433e+13 7.47667739116e+13 3.51844056433e+13 -6.59707144438e+13 z
d2combine 0 1 intersect 137438953472
end
case workspace-cubic-self-crossing-xor-straight-anchor
d2path 0 alt m -2.41892558111e+13 -1.75921860444e+13 c -1.53931627889e+13 5.27765581332e+13 1.53931627889e+13 -5.27765581332e+13 2.41892558111e+13 1.75921860444e+13 2.85873023222e+13 -1.75921860444e+13 -2.85873023222e+13 1.75921860444e+13 z
d2path 1 wind m -1.64926744166e+13 -8.79609302221e+12 1.86916976722e+13 -8.79609302221e+12 1.64926744166e+13 8.79609302221e+12 -1.86916976722e+13 8.79609302221e+12 z
d2combine 0 1 xor 17179869184
end");
    writeln!(s, "case tesshuge-1\nd2path 0 alt m -1e13 -1e13 1e13 -1e13 0 1e13 z\nd2tess 0\nend");
    writeln!(s, "case workspace-huge-linear-tess-translated-triangle
d2path 0 alt m 1.2e+14 -3.2e+14 1.4e+14 -3.2e+14 1.3e+14 -3e+14 z
d2tess 0
end
case workspace-huge-linear-tess-distant-crossing
d2path 0 alt m 9.9981e+30 -2.0001e+31 1.00018e+31 -1.99991e+31 1.00013e+31 -2.00015e+31 9.9979e+30 -1.99983e+31 z
d2tess 0
end
case workspace-huge-linear-tess-translated-concave
d2path 0 alt m 9e+35 -3.4e+36 2e+36 -3.4e+36 2e+36 -2.6e+36 1.3e+36 -2.6e+36 1.3e+36 -3.2e+36 9e+35 -2.6e+36 z
d2tess 0
end
case workspace-huge-linear-outline-distant-crossing
d2path 0 alt m 9.9997e+17 -2.00002e+18 1.00003e+18 -1.99998e+18 1.00003e+18 -2.00002e+18 9.9997e+17 -1.99998e+18 z
d2outline 0
end
case workspace-huge-linear-outline-origin-crossing
d2path 0 alt m -1.9e+27 -1e+27 1.8e+27 9e+26 1.3e+27 -1.5e+27 -2.1e+27 1.7e+27 z
d2outline 0
end
case workspace-huge-linear-outline-translated-concave
d2path 0 alt m 9e+35 -3.4e+36 2e+36 -3.4e+36 2e+36 -2.6e+36 1.3e+36 -2.6e+36 1.3e+36 -3.2e+36 9e+35 -2.6e+36 z
d2outline 0
end
case workspace-huge-linear-combine-origin-concave
d2path 0 alt m -4e+13 -3e+13 7e+13 -3e+13 7e+13 5e+13 0 5e+13 0 -1e+13 -4e+13 5e+13 z
d2path 1 wind m -2e+13 -7.5e+12 2e+13 -7.5e+12 2e+13 7.5e+12 -2e+13 7.5e+12 z
d2combine 0 1 intersect
end
case workspace-huge-linear-combine-distant-crossing
d2path 0 alt m 9.9997e+30 -2.00002e+31 1.00003e+31 -1.99998e+31 1.00003e+31 -2.00002e+31 9.9997e+30 -1.99998e+31 z
d2path 1 wind m 9.9998e+30 -2.0000075e+31 1.00002e+31 -2.0000075e+31 1.00002e+31 -1.9999925e+31 9.9998e+30 -1.9999925e+31 z
d2combine 0 1 intersect
end
case workspace-huge-linear-combine-translated-crossing
d2path 0 alt m -6e+35 -4.1e+36 3.1e+36 -2.2e+36 2.6e+36 -4.6e+36 -8e+35 -1.4e+36 z
d2path 1 wind m 1.1e+36 -3.175e+36 1.5e+36 -3.175e+36 1.5e+36 -3.025e+36 1.1e+36 -3.025e+36 z
d2combine 0 1 intersect
end");
    writeln!(s, "case strknan-0\nd2target 16 12\nd2path 0 alt m 2 2 12 4 4 10 z\nd2drawg 0 NaN 255 255 255 255\nd2read\nend");
}

fn binary_magnitude(exponent: i8) -> f32 {
    let biased = i16::from(exponent).saturating_add(127);
    f32::from_bits(u32::try_from(biased).unwrap_or_default() << 23)
}

fn bitmap_weight_rounding(s: &mut String) {
    let mut samples = |w, h, mapping, transform, operations: &[(&str, String)]| {
        let mut pixels = String::new();
        for y in 0..h {
            for x in 0..w {
                let blue = if x & 1 == 0 { "00" } else { "ff" };
                let green = if y & 1 == 0 { "00" } else { "ff" };
                let red = if x & y & 1 == 0 { "00" } else { "ff" };
                write!(pixels, "{blue}{green}{red}ff");
            }
        }
        for (name, op) in operations {
            writeln!(s, "case bitmap-weight-rounding-{w}x{h}-{mapping}-{name}
d2target 8 7
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 {w} {h} {pixels}
d2xform {transform}
{op}
d2read
end");
        }
    };
    for (mapping, transform) in [
        ("shear", "0.625 0.125 0 0.75 2 0"),
        ("reflected", "-0.9 0.15 -0.15 -0.9 8 8"),
    ] {
        for (w, h) in [(2, 2), (2, 3), (3, 2), (3, 3), (4, 4), (4, 5), (5, 4), (8, 8)] {
            let sx = fmt(6.0 / f64::from(w));
            let sy = fmt(5.25 / f64::from(h));
            samples(w, h, mapping, transform, &[
                ("draw", "d2drawbmp 0 0.25 0.375 6.25 5.625 1 linear".into()),
                ("brush", format!("d2bbrush 0 0.25 0.375 6.25 5.625 clamp clamp linear {sx} 0 0 {sy} 0.25 0.375")),
            ]);
        }
    }
    for (w, h, transform, right, bottom) in [
        (1, 4, "0.75 0.25 -0.25 1.25 1 -1", "0.875", "3.875"),
        (4, 4, "0.625 0.125 0 0.75 2 0", "3.875", "3.875"),
    ] {
        samples(w, h, "inverse", transform, &[
            ("cut", format!("d2drawbmp 0 0.25 0.375 6.25 5.625 1 linear 0.125 0.125 {right} {bottom}")),
        ]);
    }
    for (x, y) in [("wrap", "mirror"), ("mirror", "wrap")] {
        samples(4, 2, x, "0.625 0.125 0 0.75 2 0", &[
            ("repeat", format!("d2bbrush 0 0.25 0.375 6.25 5.625 {x} {y} linear 0.5 0 0 0.5 0.25 0.375")),
        ]);
    }
}

fn bitmap_default_destination(s: &mut String) {
    let bitmap = "102030ff384858ff667686fffe0f01ffabcdefff020af0ff";
    for (name, source, explicit) in [
        ("full", "", "0 0 3 2"),
        ("subrect", " 1 0.25 2.75 1.75", "0 0 1.75 1.5"),
        ("clip-left", " -1 0.25 2.75 1.75", "0 0 2.75 1.5"),
        ("clip-both", " 4 1.75 -1 0.25", "0 0 3 1.5"),
        ("outside", " 4 0 6 1", "0 0 0 0"),
        ("zero", " 1 0 1 2", "0 0 0 0"),
        ("infinite", " -inf 0 inf 2", "0 0 3 2"),
        ("nan", " 0 NaN 3 2", "0 0 0 0"),
    ] {
        for (mapping, transform) in [
            ("identity", "1 0 0 1 0 0"),
            ("translated", "1 0 0 1 1.25 2.125"),
            ("quarter-turn", "0 1 -1 0 7 0"),
        ] {
            for mode in ["nearest", "linear"] {
                for (phase, dest) in [("null", "null"), ("explicit", explicit)] {
                    writeln!(s, "case bitmap-default-destination-{name}-{mapping}-{mode}-{phase}
d2target 10 9
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 3 2 {bitmap}
d2xform {transform}
d2drawbmp 0 {dest} 0.75 {mode}{source}
d2read
end");
                }
            }
        }
    }
    for (name, dest) in [("inverted-x", "3 0 0 2"), ("inverted-y", "0 2 3 0"), ("flat", "0 0 0 2")] {
        for (mapping, transform) in [
            ("identity", "1 0 0 1 0 0"),
            ("translated", "1 0 0 1 1.25 2.125"),
            ("quarter-turn", "0 1 -1 0 7 0"),
        ] {
            for mode in ["nearest", "linear"] {
                writeln!(s, "case bitmap-ill-ordered-destination-{name}-{mapping}-{mode}
d2target 10 9
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 3 2 {bitmap}
d2xform {transform}
d2drawbmp 0 {dest} 0.75 {mode}
d2read
end");
            }
        }
    }
}

fn target_dpi_drawing(s: &mut String) {
    let operations = [
        ("rect", "d2fill 0.25 0.5 5.5 4.75 255 100 0 150"),
        ("ellipse", "d2ell 0 3 2.5 2.25 1.75\nd2fillg 0 255 100 0 150"),
        ("curve", "d2path 0 alt m 1 1 c 1.25 4 5.25 4.5 4.5 1.75 4 1 z\nd2fillg 0 255 100 0 150"),
        ("line", "d2line 0.25 0.75 5.25 4.5 1 255 100 0 150"),
        ("stroke", "d2ell 0 3 2.5 2.25 1.75\nd2drawg 0 1 255 100 0 150"),
        ("rounded", "d2rrect 0 0.75 0.5 5.25 4.5 0.75 1.375\nd2drawg 0 0.875 255 100 0 150"),
        ("gradient", "d2grad 0.25 0.5 5.5 4.75 lin 10 clamp 0.25 0.5 6.75 5.25 2 0 255 0 60 150 1 100 100 220 220"),
        ("radial", "d2grad 0.25 0.5 5.5 4.75 rad 10 clamp 3 2.5 0.125 0.25 2.5 1.5 2 0 255 0 60 150 1 100 100 220 220"),
        ("bitmap-null", "d2bmp 0 3 2 102030ff384858ff667686fffe0f01ffabcdefff020af0ff\nd2drawbmp 0 null 0.75 linear 0.125 0 3 2"),
        ("bitmap-linear", "d2bmp 0 3 2 102030ff384858ff667686fffe0f01ffabcdefff020af0ff\nd2drawbmp 0 0.25 0.5 5.5 4.75 0.75 linear"),
        ("bitmap-nearest", "d2bmp 0 3 2 102030ff384858ff667686fffe0f01ffabcdefff020af0ff\nd2drawbmp 0 0.25 0.5 5.5 4.75 0.75 nearest"),
        ("brush", "d2bmp 0 3 2 102030ff384858ff667686fffe0f01ffabcdefff020af0ff\nd2bbrush 0 0.25 0.5 5.5 4.75 wrap mirror linear 0.5 0 -0.25 0.75 0.5 0.125"),
        ("clip", "d2clip 0.25 0.75 4.5 5 {aa}\nd2fill 0 -1 8 6 255 100 0 150\nd2unclip"),
        ("clip-state", "d2clip 0.25 0.75 4.5 5 {aa}\nd2dpi 96 96\nd2xform 1 0 0 1 0 0\nd2fill 0 -1 8 6 255 100 0 150\nd2unclip"),
        ("layer", "d2layer 0.25 0.75 4.5 5 0.625\nd2fill 0 -1 8 6 255 100 0 150\nd2poplayer"),
        ("layer-mask", "d2ell 0 3 2.5 2.25 1.75\nd2layer 0.25 0.75 4.5 5 0.625 0\nd2fill 0 -1 8 6 255 100 0 150\nd2poplayer"),
        ("layer-state", "d2layer 0.25 0.75 4.5 5 0.625\nd2dpi 96 96\nd2xform 1 0 0 1 0 0\nd2fill 0 -1 8 6 255 100 0 150\nd2poplayer"),
    ];
    for (sample, dpi, aa, world, scaled) in [
        ("double", "192 192", "per", "1 0 0 1 0 0", "2 0 0 2 0 0"),
        ("anisotropic", "120 72", "aliased", "1 0 0 1 0.875 1.25", "1.25 0 0 0.75 1.09375 0.9375"),
        ("quarter-turn", "72 48", "per", "0 1 -1 0 7 0", "0 0.5 -0.75 0 5.25 0"),
        ("shear", "144 120", "aliased", "0.75 0.25 -0.25 1.25 1 0", "1.125 0.3125 -0.375 1.5625 1.5 0"),
    ] {
        for (api, commands) in operations {
            let commands = commands.replace("{aa}", aa);
            for (phase, dpi, transform) in [("dpi", dpi, world), ("matrix", "96 96", scaled)] {
                writeln!(s, "case target-dpi-draw-{sample}-{api}-{phase}
d2target 10 9
d2aa {aa}
d2clear 17 38 52 255
d2dpi {dpi}
d2xform {transform}
{commands}
d2read
end");
            }
        }
    }
    for (label, dpi) in [
        ("reset", "0 0"), ("one-zero-x", "0 144"), ("one-zero-y", "120 0"),
        ("negative-x", "-1 120"), ("negative-y", "120 -1"), ("nan", "NaN 96"),
        ("infinite-x", "inf 96"), ("infinite-y", "96 inf"), ("denormal", "0x00000001 96"),
        ("fraction", "0.5 0.75"), ("changed", "120 144"),
    ] {
        for (phase, before, after) in [
            ("direct", "", ""),
            ("restore", "d2state save\nd2xform 0 1 -1 0 7 0\n", "d2state restore\n"),
        ] {
            writeln!(s, "case target-dpi-state-{label}-{phase}
d2target 10 9
d2aa aliased
d2dpi 192 144
d2xform 1 0 0 1 1.125 0.75
{before}d2dpi {dpi}
{after}d2info
d2clear 23 42 90 255
d2fill 0.25 0.5 5.5 4.75 110 70 90 255
d2read
end");
        }
    }
}

fn draw_line_boundaries(s: &mut String) {
    let draw = |s: &mut String, name: &str, aa: &str, state: &str, line: Option<&str>| {
        writeln!(s, "case draw-line-{name}
d2target 10 9
d2aa {aa}
d2clear 17 38 52 255
d2tags 137 243");
        if let Some(line) = line {
            writeln!(s, "{state}d2line {line} 255 100 0 150");
        }
        writeln!(s, "d2flush
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 0 255 0 255
d2read
end");
    };
    for aa in ["aliased", "per"] {
        draw(s, &format!("number-control-{aa}"), aa, "", None);
        for (name, value) in [("nan", NAN), ("infinity", INF), ("negative-infinity", NINF)] {
            let parameters = ["0.25", "1.25", "6.25", "4.25", "1.25"];
            for field in 0..parameters.len() {
                let line = parameters.iter().enumerate().map(|(index, &part)| {
                    if index == field { value } else { part }
                }).collect::<Vec<_>>().join(" ");
                draw(s, &format!("number-parameter-{field}-{name}-{aa}"), aa, "", Some(&line));
            }
            let identity = ["1", "0", "0", "1", "0", "0"];
            for field in 0..identity.len() {
                let matrix = identity.iter().enumerate().map(|(index, &part)| {
                    if index == field { value } else { part }
                }).collect::<Vec<_>>().join(" ");
                let state = format!("d2xform {matrix}\n");
                draw(s, &format!("number-transform-{field}-{name}-{aa}"), aa, &state, Some("0.25 1.25 6.25 4.25 1.25"));
            }
        }
        for (name, dx, dy) in [("dpi-x", INF, "96"), ("dpi-y", "96", INF)] {
            let state = format!("d2dpi {dx} {dy}\n");
            draw(s, &format!("number-{name}-{aa}"), aa, &state, Some("0.25 1.25 6.25 4.25 1.25"));
        }
        for (name, state, line) in [
            ("zero-length", "", "3.5 3.5 3.5 3.5 1.5"),
            ("squared-length-underflow", "d2xform 1.2089258e24 0 0 1.2089258e24 0 0\n", "0 1e-24 5e-24 1e-24 1e-24"),
            ("squared-length-overflow", "d2xform 1.0842022e-19 0 0 1.0842022e-19 0 0\n", "0 1.5e19 5e19 1.5e19 1e19"),
            ("coordinate-difference-overflow", "", "-3.4e38 2 3.4e38 4 1.5"),
        ] {
            draw(s, &format!("number-{name}-{aa}"), aa, state, Some(line));
        }
    }

    for (state_name, state, cap_x, cap_y) in [
        ("identity", "", 3.5, 3.5),
        ("reflection", "d2xform -1 0 0 1 8 0\n", 4.5, 3.5),
        ("quarter-turn", "d2xform 0 1 -1 0 8 0\n", 3.5, 4.5),
        ("dpi", "d2dpi 192 144\nd2xform 0.5 0 0 0.6666667 0.125 0\n", 3.25, 3.5),
    ] {
        for (boundary, delta) in [
            ("below", -3.0 / 1024.0), ("tie-below", -2.0 / 1024.0),
            ("center", 0.0), ("above", 1.0 / 1024.0),
            ("tie-above", 2.0 / 1024.0), ("outside", 3.0 / 1024.0),
        ] {
            for (orientation, x1, y1, x2, y2) in [
                ("short-horizontal", cap_x, 2.1875, cap_x + delta, 2.1875),
                ("long-horizontal", 1.0, 2.1875, cap_x + delta, 2.1875),
                ("short-vertical", 2.1875, cap_y, 2.1875, cap_y + delta),
                ("long-vertical", 2.1875, 1.0, 2.1875, cap_y + delta),
            ] {
                let line = format!("{x1} {y1} {x2} {y2} 1.5");
                draw(s, &format!("grid-{state_name}-{boundary}-{orientation}"), "aliased", state, Some(&line));
            }
            let y = cap_y + 0.5 + delta;
            let x = cap_x + 0.5 + delta;
            for (orientation, line) in [
                ("side-horizontal", format!("1 {y} 6 {y} 1")),
                ("side-vertical", format!("{x} 6 {x} 1 -1")),
            ] {
                draw(s, &format!("grid-{state_name}-{boundary}-{orientation}"), "aliased", state, Some(&line));
            }
        }
    }
}

fn target_rectangle_boundaries(s: &mut String) {
    let emit = |s: &mut String, name: &str, aa: &str, commands: &str| {
        writeln!(s, "case target-rect-{name}
d2target 10 9
d2aa {aa}
d2clear 17 38 52 255
d2tags 137 243
{commands}d2flush
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 0 255 0 255
d2read
end");
    };
    let stroke = ["1.5", "2.5", "6.5", "5.5", "1"];
    let identity = ["1", "0", "0", "1", "0", "0"];
    let color = "255 100 0 150";
    for aa in ["aliased", "per"] {
        emit(s, &format!("number-control-{aa}"), aa, "");
        for (name, value) in [("nan", NAN), ("infinity", INF), ("negative-infinity", NINF)] {
            for (input, fields) in [("parameter", stroke.as_slice()), ("transform", identity.as_slice())] {
                for field in 0..fields.len() {
                    let args = fields.iter().enumerate().map(|(index, &part)| {
                        if index == field { value } else { part }
                    }).collect::<Vec<_>>().join(" ");
                    let commands = if input == "parameter" {
                        format!("d2drawrect {args} {color}\n")
                    } else {
                        format!("d2xform {args}\nd2drawrect {} {color}\n", stroke.join(" "))
                    };
                    emit(s, &format!("number-{input}-{name}-{field}-{aa}"), aa, &commands);
                }
            }
        }
    }
    for (mapping, state, x, y) in [
        ("identity", "", 2.5, 2.5),
        ("turn", "d2xform 0 1 -1 0 8 0\n", 2.5, 2.5),
        ("reflect", "d2xform -1 0 0 -1 8 8\n", 2.5, 2.5),
        ("shift", "d2xform 1 0 0 1 2.25 1.125\n", 1.25, 2.375),
        ("dpi", "d2dpi 192 48\nd2xform 0.25 0 0 4 1 1\n", 3.0, 1.5),
    ] {
        for (edge, delta) in [
            ("below", -3.0 / 1024.0), ("tie-below", -2.0 / 1024.0), ("center", 0.0),
            ("above", 1.0 / 1024.0), ("tie-above", 2.0 / 1024.0), ("outside", 3.0 / 1024.0),
        ] {
            let (l, t) = (x + delta, y - delta);
            let (r, b) = (l + 3.25, t + 2.125);
            let inside = format!("{l} {t} {r} {b}");
            let frame = format!("{} {} {} {}", l + 0.5, t + 0.5, r - 0.5, b - 0.5);
            for (api, cmd) in [
                ("fill", format!("d2fill {inside} {color}")),
                ("fill-geometry", format!("d2rect 0 {inside}\nd2fillg 0 {color}")),
                ("stroke", format!("d2drawrect {frame} -1 {color}")),
                ("stroke-geometry", format!("d2rect 0 {frame}\nd2drawg 0 -1 {color}")),
            ] {
                emit(s, &format!("grid-{mapping}-{edge}-{api}"), "aliased", &format!("{state}{cmd}\n"));
            }
        }
    }
    for (mapping, state, x, y, dx, dy) in [
        ("identity", "", 3.5625, 3.5625, 1.0, 1.0),
        ("turn", "d2xform 0 1 -1 0 8 0\n", 3.5625, 4.4375, 1.0, -1.0),
        ("reflect", "d2xform -1 0 0 -1 8 8\n", 4.4375, 4.4375, -1.0, -1.0),
        ("shift", "d2xform 1 0 0 1 2.25 1.125\n", 1.3125, 2.4375, 1.0, 1.0),
        ("dpi", "d2dpi 192 48\nd2xform 0.25 0 0 4 1 1\n", 3.125, 1.53125, 2.0, 0.5),
    ] {
        for step in -3..=3 {
            let delta = f64::from(step) / 1024.0;
            let (l, t) = (x + delta * dx, y - delta * dy);
            let inside = format!("{l} {t} {} {}", l + 2.25, t + 1.125);
            // The stroke is wider than the source rectangle is high.
            let thin = format!("{} {} {} {}", l + 0.25, t + 0.25, l + 2.0, t + 0.5);
            for (api, cmd) in [
                ("fill", format!("d2fill {inside} {color}")),
                ("fill-geometry", format!("d2rect 0 {inside}\nd2fillg 0 {color}")),
                ("wide-stroke", format!("d2drawrect {thin} 0.5 {color}")),
                ("wide-stroke-geometry", format!("d2rect 0 {thin}\nd2drawg 0 0.5 {color}")),
            ] {
                emit(s, &format!("aa-{mapping}-{step}-{api}"), "per", &format!("{state}{cmd}\n"));
            }
        }
    }
    for (name, aa, matrix, bounds, width) in [
        ("fill-at-limit", "aliased", [1.0, 0.0, 0.0, 1.0, 0.0, 2.0], "0 0.5009765625 524287 2.7509765625", None),
        ("fill-past-limit", "aliased", [1.0, 0.0, 0.0, 1.0, 0.0, 2.0], "0 0.5009765625 524287.0625 2.7509765625", None),
        ("fill-reflected-span", "aliased", [-1.5, 0.0, 0.0, 1.0, 0.0, 2.0], "-349524.7083333333 0.5 349524.7083333333 2.75", None),
        ("fill-aa-at-limit", "per", [1.0, 0.0, 0.0, 1.0, 0.0, 2.0], "0 0.5634765625 524287 2.8134765625", None),
        ("fill-aa-past-limit", "per", [1.0, 0.0, 0.0, 1.0, 0.0, 2.0], "0 0.5634765625 524287.0625 2.8134765625", None),
        ("fill-aa-turned-span", "per", [0.0, 1.0, -1.0, 0.0, 2.0, 0.0], "-524287.0625 0.5625 524287.0625 2.8125", None),
        ("stroke-cap", "aliased", [1.0, 0.0, 0.0, 1.0, 0.0, 2.0], "0 0.5 1048576 2.75", Some("0.5")),
        ("stroke-thick-reflected", "aliased", [-0.25, 0.0, 0.0, 1.0, 6.5029296875, 5.5009765625], "0 0 1.5 1048576", Some("4")),
        ("stroke-turned-span", "aliased", [0.0, 1.5, -0.25, 0.0, 7.5029296875, 2.501953125], "0 -16777216 3.5 16777216", Some("1")),
        ("stroke-aa-cap", "per", [1.0, 0.0, 0.0, 1.0, 0.0, 2.0], "0 0.5625 1048576 2.8125", Some("0.5")),
        ("stroke-aa-span", "per", [1.0, 0.0, 0.0, 1.0, 2.0, 0.0], "0.5625 -524288 2.8125 524288", Some("0.5")),
        ("stroke-aa-thick", "per", [0.25, 0.0, 0.0, -0.75, 4.501953125, 2.4990234375], "0 -8388608 0.25 8388608", Some("1")),
    ] {
        let [a, b, c, d, x, y] = matrix;
        let world = format!("d2xform {a} {b} {c} {d} {x} {y}\n");
        let dpi = format!("d2dpi 192 48\nd2xform {} {} {} {} {} {}\n", a * 0.5, b * 2.0, c * 0.5, d * 2.0, x * 0.5, y * 2.0);
        let clip = format!("d2clip 1 1 9 8 aliased\n{world}");
        let layer = format!("d2layer 1 1 9 8 0.625\n{world}");
        for (state_name, state, restore) in [
            ("direct", &world, ""), ("dpi", &dpi, ""),
            ("clip", &clip, "d2unclip\n"), ("layer", &layer, "d2poplayer\n"),
        ] {
            let commands = match width {
                Some(width) => [format!("d2drawrect {bounds} {width} {color}"), format!("d2rect 0 {bounds}\nd2drawg 0 {width} {color}")],
                None => [format!("d2fill {bounds} {color}"), format!("d2rect 0 {bounds}\nd2fillg 0 {color}")],
            };
            for (api, draw) in ["rectangle", "geometry"].into_iter().zip(commands) {
                emit(s, &format!("axis-wide-{name}-{state_name}-{api}"), aa, &format!("{state}{draw}\n{restore}"));
            }
        }
    }
}

fn oblique_rectangle_strokes(s: &mut String) {
    for (name, size, matrix, rect) in [
        ("projection-tie", (10, 9), [0.75, -0.75, 0.25, -1.25, 5.376953125, 7.376953125], "0 1.5 1.625 3 -0.5"),
        ("projection-negative", (10, 9), [1.25, 0.75, -0.25, 0.75, -1.310546875, -1.248046875], "0.75 0.125 3.875 2.5 1"),
        ("touching-inner-edges", (10, 9), [1.0, -0.625, -0.75, 1.25, 3.5009765625, 2.5166015625], "0.125 0.5 1.125 2 1"),
        ("viewport-right-bottom", (9, 3), [0.75, -0.75, 1.5, 1.25, -8.951171875, -9.4365234375], "-1 3.25 4.125 9.125 3.125"),
        ("viewport-left", (8, 12), [-1.125, -1.5, -1.75, -1.625, 8.9072265625, 20.82421875], "3.875 1.625 7.125 2.75 0.75"),
        ("viewport-corner", (10, 7), [-1.5, 0.5, -0.875, 1.625, 12.140625, -4.546875], "1.125 -1.375 5.25 3.125 1.5"),
        ("viewport-tall", (5, 13), [0.0, 1.75, 1.5, 1.0, -2.05859375, 7.3154296875], "3.25 2.875 -1.75 5.875 1"),
        ("thin-diagonal", (16, 7), [0.375, -0.375, -1.75, 0.375, 8.403076171875, 1.01806640625], "-0.75 -1.875 -0.49609375 -0.74609375 0.00390625"),
        ("thin-reversed", (23, 32), [-0.5, 1.125, 0.25, -1.375, 4.15966796875, 18.01123046875], "2.75390625 3.375 1 4.25390625 0.00390625"),
        ("thin-clipped", (32, 23), [-0.875, 0.5, 0.375, -0.25, 21.79296875, 0.34716796875], "0.5 4.00390625 1.75390625 0.375 0.00390625"),
        ("thin-reflected", (9, 8), [0.75, -1.375, 0.25, -1.25, 6.2158203125, 9.949951171875], "-1.75 -1.125 1.25390625 1.37890625 -0.00390625"),
        ("singular", (23, 17), [0.5, 1.0, -0.625, -1.25, 1.9085, 9.314070237874985], "2.75 1.25 5.129 4.754 -0.004"),
        ("determinant-rounds-to-zero", (23, 5), [-1.4753535655515634, 1.949826711534656, 0.7607711712886243, -1.0054348312443873, 11.733707282927567, 0.2208222925886858], "3 3.625 6 7.75 0.25"),
        ("overlap-clipped-singular", (17, 10), [-1.0, -0.375, -1.375, -0.515625, 19.724365234375, 1.707305908203125], "4.25390625 0.87890625 2.625 -0.75 0.00390625"),
        ("overlap-clipped-near-singular", (3, 10), [-1.0, 1.0, -0.25, 0.2499999850988388, 4.9072265625, 5.095703104510903], "4.125 -1.75 2.75 -0.5 0.75"),
        ("overlap-dpi", (31, 17), [2.0, 0.625, -1.375, -0.4296875, 23.214023437499996, 6.223437499999999], "-2.0 7.254 0.629 3.5 0.004"),
        ("overlap-thin", (32, 23), [2.0, 0.625, 0.375, 0.1171875, 15.536865234375, 5.5727996826171875], "0.875 3.25390625 3.12890625 2.125 0.00390625"),
        ("overlap-wide", (10, 10), [-1.0, -0.875, 0.375, 0.3281249701976776, 7.146484375, 9.066406382247806], "0.75 -1.125 7.375 6.0 -3.125"),
        ("wide-last-x", (9, 13), [-1.0, 0.625, 0.875, 0.5, 1.498046875, 0.4990234375], "0 0 524288.0625 2 0.5"),
        ("wide-past-last-x", (9, 13), [-1.0, 0.625, 0.875, 0.5, 1.498046875, 0.4990234375], "0 0 524288.125 2 0.5"),
        ("wide-last-y", (9, 13), [0.25, -1.0, -0.375, -0.375, 7.5, 5.501953125], "0 0 524290.8125 2.75 1"),
        ("wide-past-last-y", (9, 13), [0.25, -1.0, -0.375, -0.375, 7.5, 5.501953125], "0 0 524290.875 2.75 1"),
        ("wide-half-shift-near", (10, 9), [0.25, 0.5, -1.75, 0.25, 6.4970703125, 5.498046875], "-1572864.0 0 1572864.0 2 0.25"),
        ("wide-half-shift-far", (10, 9), [0.25, 0.5, -1.75, 0.25, 6.4970703125, 5.498046875], "-2097152.0 0 2097152.0 2 0.25"),
        ("wide-two-strips", (10, 9), [-0.125, -0.75, -1.5, -0.5, 6.0007900340176645, 5.251616065456143], "0 -8388608.0 1 8388608.0 0.25"),
        ("wide-lit-band", (10, 9), [1.0, 1.5, -0.875, 1.0, 6.624172096683868, 6.373060761179355], "-16777216.0 0 16777216.0 1 0.5"),
        ("wide-collapsed-y", (10, 9), [1.5, 0.0, 0.75, 0.125, 6.876513612220213, 7.498243387327796], "0 -1.8446744073709552e+19 1.5 1.8446744073709552e+19 0.5"),
        ("wide-collapsed-x", (10, 9), [-1.5, -0.875, -0.125, -1.5, 4.125538075952095, 0.9982477880867751], "-1.8446744073709552e+19 0 1.8446744073709552e+19 0.625 0.5"),
        ("wide-surviving-cap-x", (10, 9), [-2.0, 1.0, -0.125, -0.125, 4.500396330729469, 7.876494280217348], "0 0 7.922816251426434e+28 5 0.125"),
        ("wide-surviving-cap-y", (10, 9), [-0.125, -0.875, -2.0, 1.0, 2.7516451420021446, 6.7505199910286455], "0 0 5 7.922816251426434e+28 0.5"),
        ("coverage-alt-before-cut", (10, 9), [-0.875, 1.5, -0.5, 0.875, 4.498046875, 5.498046875], "0 0 21845.333333333332 4 0.25"),
        ("coverage-alt-after-cut", (23, 17), [-0.875, 1.5, -0.5, 0.875, 4.498046875, 5.498046875], "0 0 1398101.3333333333 4 0.25"),
        ("coverage-alt-crossed-tiles", (10, 9), [-1.75, -1.5, -0.5, -0.5, 1.4990234375, 6.5009765625], "-1198372.5714285714 0 1198372.5714285714 2 0.75"),
    ] {
        let (w, h): (u32, u32) = size;
        let (right, bottom) = (w.saturating_sub(1), h.saturating_sub(1));
        let Some((bounds, width)) = rect.rsplit_once(' ') else { continue };
        let [a, b, c, d, x, y] = matrix;
        let color = "255 100 0 150";
        let full = format!("d2xform {a} {b} {c} {d} {x} {y}\n");
        let dpi = format!("d2dpi 192 48\nd2xform {} {} {} {} {} {}\n", a * 0.5, b * 2.0, c * 0.5, d * 2.0, x * 0.5, y * 2.0);
        let clip = format!("d2clip 1 1 {right} {bottom} aliased\n{full}");
        let layer = format!("d2layer 1 1 {right} {bottom} 0.625\n{full}");
        let modes: &[(&str, &str)] = if name.starts_with("coverage-") {
            &[("per", "aa-")]
        } else if name.starts_with("wide-") {
            &[("aliased", ""), ("per", "aa-")]
        } else {
            &[("aliased", "")]
        };
        for &(aa, prefix) in modes {
            for (phase, state, restore) in [
                ("direct", &full, ""), ("dpi", &dpi, "d2dpi 96 96\n"),
                ("clip", &clip, "d2unclip\n"), ("layer", &layer, "d2poplayer\n"),
            ] {
                for (api, draw) in [
                    ("rectangle", format!("d2drawrect {bounds} {width} {color}")),
                    ("geometry", format!("d2rect 0 {bounds}\nd2drawg 0 {width} {color}")),
                ] {
                    writeln!(s, "case target-rect-oblique-{prefix}{name}-{phase}-{api}
d2target {w} {h}
d2aa {aa}
d2clear 17 38 52 255
{state}{draw}
{restore}d2read
end");
                }
            }
        }
    }
}

/// Focused native measurements for render-target and geometry boundary contracts.
pub fn d2dlimits() -> String {
    let mut s = String::from("# kikizake suite d2dlimits: Direct2D render-target boundary cases.\n");
    for (name, scale, offset, width) in [
        ("fixed", 1_i64, -(1_i64 << 20), 2_i64),
        ("distant", 1, -(1 << 48), 1 << 29),
        ("large-negative", 1 << 40, -(1 << 42), 1 << 40),
        ("large-positive", 1 << 40, 1 << 42, 1 << 40),
    ] {
        for axis in ["x", "y"] {
            let contour = |start, x: i64, y: i64, unit: i64| {
                let point = |dx: i64, dy: i64| {
                    let x = x.saturating_add(dx.saturating_mul(unit));
                    let y = y.saturating_add(dy.saturating_mul(unit));
                    if axis == "x" { format!("{x} {y}") } else { format!("{y} {x}") }
                };
                format!("{start} {} c {} {} {} {} {} z", point(0, 0), point(0, -8), point(8, -8),
                    point(8, 0), point(8, 6), point(0, 6))
            };
            let (x, y) = if scale == 1 { (32, 64) } else { (scale.saturating_mul(3), 0) };
            let filled = contour("m", x, y, scale);
            let hollow = contour("h", offset, 0, width);
            for (precision, [small_tol, large_tol]) in [
                ("fine", ["0.125", "137438953472"]),
                ("coarse", ["0.5", "549755813888"]),
            ] {
                let tolerance = if scale == 1 { small_tol } else { large_tol };
                for (phase, extra) in [("plain", String::new()), ("hollow", format!(" {hollow}"))] {
                    writeln!(s, "case tess-hollow-workspace-{name}-{axis}-{precision}-{phase}
d2path 0 alt {filled}{extra}
d2bounds 0
d2tess 0 {tolerance}
end");
                }
            }
        }
    }
    for (axis, fill) in [("x", "1 3 2 3 3 5 1 5"), ("y", "3 1 3 2 5 3 5 1")] {
        writeln!(s, "case tess-hollow-lines-{axis}-plain
d2path 0 alt m {fill} z
d2bounds 0
d2tess 0 0.25
end");
        for (side, sign) in [("negative", -1_i64), ("positive", 1)] {
            for (phase, shift) in [("fixed", 40_u32), ("centered", 46), ("reduced", 48), ("collapsed", 51)] {
                let near = sign.saturating_mul(1_i64 << shift);
                let far = near.saturating_add(1 << shift.saturating_sub(20));
                let hollow = if axis == "x" { format!("{near} -2 {far} -2 {far} 0 {near} 0") }
                    else { format!("-2 {near} -2 {far} 0 {far} 0 {near}") };
                writeln!(s, "case tess-hollow-lines-{axis}-{side}-{phase}
d2path 0 alt m {fill} z h {hollow} z
d2bounds 0
d2tess 0 0.25
end");
            }
        }
    }
    for (side, sx, sy) in [("negative-x", -1_i64, 1_i64), ("negative-y", 1, -1)] {
        for (phase, shift) in [("centered", 46_u32), ("reduced", 48)] {
            let x = sx.saturating_mul(1 << shift);
            let y = sy.saturating_mul(1 << shift);
            let size = 1 << shift.saturating_sub(20);
            let r = x.saturating_add(size);
            let b = y.saturating_add(size);
            writeln!(s, "case tess-hollow-lines-xy-{side}-{phase}
d2path 0 alt m 1 3 2 3 3 5 1 5 z h {x} {y} {r} {y} {r} {b} {x} {b} z
d2bounds 0
d2tess 0 0.25
end");
        }
    }
    for (mapping, transform) in [
        ("translation", "1 0 0 1 1 -1"),
        ("quarter-turn", "0 1 -1 0 7 -1"),
        ("mixed", "0.75 0.25 -0.25 1.25 1 -1"),
    ] {
        for (sampling, mode, source) in [
            ("nearest-cut", "nearest", " -1 -1 2.5 1.25"),
            ("linear-full", "linear", ""),
            ("linear-cut", "linear", " -1 -1 2.5 1.25"),
        ] {
            for (name, opacity) in [
                ("zero", "0"), ("nan", "NaN"), ("below-half", "0.49999997"), ("half", "0.5"),
                ("above-half", "0.50000006"), ("below-one", "0.99999994"), ("opaque", "1"),
            ] {
                writeln!(s, "case bitmap-affine-opacity-{mapping}-{sampling}-{name}
d2target 8 7
d2aa aliased
d2clear 39 70 111 255
d2bmp 0 3 2 000000001020304020b08cff65a72cba392e038088bb11ff
d2xform {transform}
d2drawbmp 0 0.25 0.375 6.25 5.625 {opacity} {mode}{source}
d2read
end");
            }
        }
    }
    bitmap_weight_rounding(&mut s);
    bitmap_default_destination(&mut s);
    target_dpi_drawing(&mut s);
    draw_line_boundaries(&mut s);
    target_rectangle_boundaries(&mut s);
    oblique_rectangle_strokes(&mut s);
    let arch = "m 1 6 c 2 0 6 0 7 6 7 7 1 7 z";
    let hollow_arch = "h 1 6 c 2 0 6 0 7 6 7 7 1 7 z";
    let mixed = "m 1 6 c 2 0 6 0 7 6 7 7 1 7 z h 0 1 c 2 2 4 3 8 1 8 7 0 7 z m 2 6 6 6 6 7 z";
    let hollow_nan = "h 1 6 c nan 0 6 0 7 6 7 7 1 7 z m 1 1 4 1 4 4 1 4 z";
    let shear = "d2xf 1 0 0.75 0.25 -0.5 1.25 2 -1\n";
    for (name, rule, path) in [
        ("arch", "alt", arch),
        ("open", "wind", "m 1 6 c 2 0 6 0 7 6 7 7 1 7 o"),
        ("hollow", "wind", hollow_arch),
        ("mixed", "alt", mixed),
        ("collinear", "alt", "m 0 1 c 1 1 3 1 4 1 4 0 0 0 z"),
        ("two-cubics", "wind", "m 1 5 c 1 2 2 1 4 1 c 6 1 7 2 7 5 7 7 1 7 z"),
        ("point", "alt", "m 1 1 c 1 1 1 1 1 1 4 1 4 4 z"),
        ("ending", "alt", "m 0 1 c 0 0 1 0 2 1 c 3 2 3 2 4 1 o m 2 2 c 2 1 3 1 4 2 z"),
        ("signed-zero", "alt", "m -0 0 c -0 -0 1 -0 1 0 1 2 0 2 z"),
        ("nan-control", "alt", "m 1 6 c nan 0 6 0 7 6 7 7 1 7 z"),
        ("infinite-control", "alt", "m 1 6 c inf 0 6 0 7 6 7 7 1 7 z"),
        ("infinite-line", "alt", "m 0 1 c 0 0 1 0 2 1 inf 3 o"),
        ("hollow-nan", "wind", hollow_nan),
    ] {
        for (phase, geometry, transform) in [("local", 0, ""), ("sheared", 1, shear)] {
            let outline = if matches!(name, "arch" | "open" | "hollow" | "mixed" | "two-cubics") {
                format!("d2outline {geometry} 0.5\nd2combine {geometry} {geometry} intersect 0.5\n")
            } else {
                String::new()
            };
            writeln!(s, "case cubic-path-{name}-{phase}
d2path 0 {rule} {path}
d2count 0
{transform}d2bounds {geometry}
d2simp {geometry} cubics
d2simp {geometry} lines 0.5
d2tess {geometry} 0.5
d2area {geometry} 0.5
d2len {geometry} 0.5
{outline}end");
        }
    }
    writeln!(s, "case cubic-path-centered-workspace
d2path 0 alt m -2199023255552 -16 c -1649267441664 -17 549755813888 -16.5 2199023255552 -16 c 1374389534720 -15 -1374389534720 -15 -2199023255552 -16 z
d2count 0
d2bounds 0
d2simp 0 cubics
d2simp 0 lines 8589934592
d2tess 0 8589934592
end");
    for (name, path) in [("arch", arch), ("hollow", hollow_arch), ("mixed", mixed), ("hollow-nan", hollow_nan)] {
        for (phase, geometry, transform) in [("local", 0, ""), ("sheared", 1, shear)] {
            for aa in ["aliased", "per"] {
                writeln!(s, "case cubic-path-fill-{name}-{phase}-{aa}
d2path 0 alt {path}
{transform}d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2fillg {geometry} 191 71 39 255
d2read
end");
            }
        }
    }
    let bitmap = "d2bmp 0 2 2 0000ffff00ff00ffff0000ffffffffff";
    for (name, op) in [
        ("bitmap-src-nan", format!("{bitmap}\nd2drawbmp 0 0 0 4 4 1 nearest NaN 0 2 2")),
        ("bitmap-src-infinity", format!("{bitmap}\nd2drawbmp 0 0 0 4 4 1 linear 0 0 inf 2")),
        ("gradient-empty", "d2grad 0 0 4 4 lin 22 clamp 0 0 4 4 0".into()),
        ("gradient-singular", "d2xform 1 1 1 1 0 0\nd2grad 0 0 4 4 lin 22 clamp 0 0 4 4 2 0 255 0 0 255 1 0 0 255 255".into()),
        ("gradient-coincident", "d2grad 0 0 4 4 lin 22 clamp 2 2 2 2 2 0 255 0 0 255 1 0 0 255 255".into()),
        ("curve-outside-fixed-range", "d2ell 0 8388608 2 8388608 2\nd2fillg 0 255 255 255 255".into()),
        ("curve-flattener-range", "d2ell 0 9e36 2 9e36 2\nd2fillg 0 255 255 255 255".into()),
        ("stroke-nan", "d2ell 0 2 2 1 1\nd2drawg 0 NaN 255 255 255 255".into()),
    ] {
        writeln!(s, "case {name}\nd2target 4 4\nd2clear 39 70 111 255\n{op}\nd2read\nend");
    }
    for (end, limit) in [("positive", "inf"), ("negative", "-inf")] {
        for mode in ["nearest", "linear"] {
            for (axis, src) in [
                ("x", format!("{limit} 0 {limit} 2")),
                ("y", format!("0 {limit} 2 {limit}")),
                ("turned", format!("{limit} 0 {limit} 2")),
            ] {
                let xf = if axis == "turned" { "d2xform 0 1 -1 0 4 0\n" } else { "" };
                writeln!(s, "case bitmap-src-infinity-{end}-{mode}-{axis}\nd2target 4 4\nd2aa aliased\nd2clear 39 70 111 255\n{bitmap}\n{xf}d2drawbmp 0 0 0 4 4 1 {mode} {src}\nd2read\nend");
            }
        }
    }
    let colors = "3 0 255 0 0 255 0.5 0 255 0 255 1 0 0 255 255";
    for ext in ["clamp", "wrap", "mirror"] {
        for (name, transform, kind, args) in [
            ("point-linear", "1 0 0 1 0 0", "lin", "2 2 2 2"),
            ("flat-radial-x", "1 0 0 1 0 0", "rad", "2 2 0 0 0 2"),
            ("flat-radial-y", "1 0 0 1 0 0", "rad", "2 2 0 0 2 0"),
            ("flat-radial-skew", "1 1 0 1 0 0", "rad", "2 2 0 0 0 0"),
            ("zero-linear", "0 0 0 0 2 2", "lin", "0 0 4 4"),
            ("line-radial", "1 0 0 0 0 2", "rad", "2 2 0 0 2 2"),
        ] {
            writeln!(s, "case gradient-{name}-{ext}\nd2target 4 4\nd2clear 39 70 111 255\nd2xform {transform}\nd2grad 0 0 4 4 {kind} 22 {ext} {args} {colors}\nd2read\nend");
        }
    }
    for (i, k) in [3e8f64, 1e12, 4e12, 5e12, 1e13, 1e16, 1e20].into_iter().enumerate() {
        for (name, vertices) in [
            ("tri", format!("{a} {a} {k} {a} 0 {k}", a = -k)),
            ("cross", format!("{a} {a} {k} {k} {k} {a} {a} {k}", a = -k)),
            ("translated", format!("{k} {k} {b} {k} {a} {b}", a = k * 1.01, b = k * 1.02)),
        ] {
            writeln!(s, "case workspace-{i}-{name}\nd2path 0 alt m {vertices} z\nd2tess 0\nd2outline 0\nend");
        }
    }
    for exponent in [27u64, 29, 42, 43, 52, 66, 114, 125] {
        let scale = f64::from_bits(1023u64.saturating_add(exponent) << 52);
        let point = |n| f64::from(n) * scale;
        let [a, b, c, d, e, f, g, h, i] = [-7, -5, -4, -3, -2, 2, 3, 4, 5].map(point);
        writeln!(s, "case workspace-crossings-{exponent}\nd2path 0 alt m {b} {d} {h} {i} {g} {e} {a} {f} z\nd2rect 1 {c} {b} {f} {g}\nd2tess 0\nd2outline 0\nd2combine 0 1 union\nd2combine 0 1 intersect\nd2combine 0 1 xor\nd2combine 0 1 exclude\nend");
    }
    for (name, left, right, top, bottom, x) in [
        ("outline-fixed", -178956960.0, 178956960.0, -178956960.0, 178956960.0, 0.03125),
        ("outline-centered", -178956976.0, 178956976.0, -178956976.0, 178956976.0, 0.03125),
        ("tess-fixed", -2199023255552.0, 2199023255552.0, -2199023255552.0, 2199023255552.0, 0.03125),
        ("tess-centered", -4398046511104.0, 4398046511104.0, -4398046511104.0, 4398046511104.0, 0.03125),
        ("asymmetric", -325000000.0, 162500000.0, -325000000.0, 325000000.0, -1.0),
        ("thin", -536870912.0, 536870912.0, -16.0, 20.0, 0.03125),
        ("collapse-coordinate", -1125899906842624.0, 1125899906842624.0, -1125899906842624.0, 1125899906842624.0, 0.03125),
    ] {
        writeln!(s, "case workspace-{name}\nd2path 0 alt m {left} {top} {right} {top} {x} {bottom} z\nd2tess 0\nd2outline 0\nend");
    }
    writeln!(s, "case workspace-thin-transposed\nd2path 0 alt m -274877906944 -17592186044416 -274877906944 17592186044416 274877906944 0.125 z\nd2outline 0\nd2tess 0\nend");
    writeln!(s, "case workspace-mixed-outline\nd2path 0 alt m -536870912 -536870912 536870912 536870912 0 0.03125 -1 536870912 z\nd2tess 0\nd2outline 0\nend");
    writeln!(s, "case workspace-centered-ellipse\nd2ell 0 4398046511104 0 549755813888 274877906944\nd2outline 0 43980465111.04\nd2tess 0 43980465111.04\nend");
    writeln!(s, "case workspace-perpendicular-crossing-translated
d2path 0 alt m 8589934592 -4.6566128730773926e-10 8590983168 -524288 8590458880 1310720 8589148160 -4.6566128730773926e-10 z
d2rect 1 8589672448 -262144 8590721024 786432
d2combine 0 1 union
d2combine 0 1 intersect
d2combine 0 1 xor
d2combine 0 1 exclude
end
case workspace-perpendicular-crossing-near-origin
d2path 0 alt m 0.03125 -0.03125 70368744177664 -35184372088832 35184372088832 87960930222080 -52776558133248 -0.03125 z
d2rect 1 -17592186044416 -17592186044416 52776558133248 52776558133248
d2combine 0 1 union
end
case workspace-perpendicular-crossing-coincident-horizontal
d2path 0 alt m -13194139533312 -8796093022208 17592186044416 -0.0078125 0.0078125 -0.0078125 z m 0.0078125 -0.0078125 17592186044416 -0.0078125 8796093022208 21990232555520 z
d2rect 1 -4398046511104 -4398046511104 13194139533312 13194139533312
d2combine 0 1 intersect
end
case workspace-perpendicular-crossing-mixed-extent
d2path 0 alt m 0 0 17592186044416 -1.770887431076117e+21 -10995116277760 0 z m -10995116277760 0 0 0 15393162788864 4.7223664828696452e+21 z
d2rect 1 -2199023255552 -1.1805916207174113e+21 13194139533312 4.1320706725109396e+21
d2combine 0 1 intersect
end
case workspace-perpendicular-crossing-reversed-exclude
d2path 0 alt m -1511828488192 9.2233720368547758e+18 0 -2.1787744691422693e+29 -137438953472 7.9228162514264338e+28 -2336462209024 9.2233720368547758e+18 z
d2rect 1 -1786706395136 -1.9807040628566084e+29 -412316860416 5.9421121885698253e+28
d2combine 1 0 exclude
end
case workspace-perpendicular-crossing-transposed
d2path 0 alt m -3.2451855365842212e+32 0 -3.2440961493496961e+32 6.0446290980731459e+23 -3.2459778182094099e+32 6.4224184167027175e+23 -3.2451855365842212e+32 3.4001038676661446e+23 z
d2rect 1 -3.2458787830062671e+32 3.0223145490365729e+23 -3.244195184552839e+32 5.2890504608140026e+23
d2combine 1 0 union
end");
    writeln!(s, "case workspace-sloped-crossing-mixed-extents
d2path 0 alt m 2097152 -4.76837158203125e-07 4.7223664828696452e+21 -536870912 2.3611832414348226e+21 1342177280 -3.5417748621522339e+21 -4.76837158203125e-07 z
d2rect 1 -1.1805916207174113e+21 -268435456 3.5417748621522339e+21 805306368
d2combine 0 1 union
d2combine 0 1 intersect
d2combine 0 1 xor
d2combine 0 1 exclude
end
case workspace-sloped-crossing-reversed-figure
d2path 0 alt m -3.5417748621522339e+21 -4.76837158203125e-07 2.3611832414348226e+21 1342177280 4.7223664828696452e+21 -536870912 2097152 -4.76837158203125e-07 z
d2rect 1 -1.1805916207174113e+21 -268435456 3.5417748621522339e+21 805306368
d2combine 0 1 xor
end
case workspace-sloped-crossing-translated
d2path 0 alt m 0.0078125 1.4411518807585587e+17 17592186044416 1.4410639198283366e+17 8796093022208 1.4413717830841139e+17 -13194139533312 1.4411518807585587e+17 z
d2rect 1 -4398046511104 1.4411079002934477e+17 13194139533312 1.4412838221538918e+17
d2combine 0 1 xor
end
case workspace-sloped-crossing-reversed-inputs
d2path 0 alt m -316659348799488 8.8544371553805848e+20 175921860444160 4.4272185776902924e+20 316659348799488 2.6563311466141754e+21 z
d2rect 1 -246290604621824 8.8544371553802492e+20 281474976710656 1.7708874310760834e+21
d2combine 1 0 intersect
end
case workspace-sloped-crossing-triangle
d2path 0 alt m -5629499534213120 -1.080863910568919e+17 1337006139375616 -1.9815838360430182e+17 5629499534213120 1.2610078956637389e+17 z
d2rect 1 -4222124650659840 -1.080863910568919e+17 4925812092436480 0
d2combine 0 1 xor
end");
    writeln!(s, "case workspace-sloped-first-crossing-reflected-first
d2path 0 alt m -2097152 -4.76837158203125e-07 -4.7223664828696452e+21 -536870912 -2.3611832414348226e+21 1342177280 3.5417748621522339e+21 -4.76837158203125e-07 z
d2rect 1 -3.5417748621522339e+21 -268435456 1.1805916207174113e+21 805306368
d2combine 0 1 union
end
case workspace-sloped-first-crossing-vertical-return
d2path 0 alt m -2097152 -4.76837158203125e-07 -4.7223664828696452e+21 -536870912 -4.7223664828696452e+21 1879048192 3.5417748621522339e+21 -4.76837158203125e-07 z
d2rect 1 -3.5417748621522339e+21 -268435456 1.1805916207174113e+21 805306368
d2combine 0 1 xor
end
case workspace-sloped-first-crossing-first-reversed-inputs
d2path 0 alt m -2.4758800785707605e+29 -246290604621824 5.9421121885698253e+28 -492581209243648 2.4758800785707605e+29 175921860444160 z
d2rect 1 -9.9035203142830422e+28 -246290604621832 1.4855280471424563e+29 -35184372088840
d2combine 1 0 intersect
end
case workspace-sloped-first-crossing-first-exclude
d2path 0 alt m 4.1044005564003752e+20 -7881299347898368 -6.4563604257983431e+19 -15762598695796736 -4.0121668360318275e+20 9007199254740992 z
d2rect 1 -2.9975959119778021e+20 -7881299347898368 2.5825441703193372e+20 0
d2combine 0 1 exclude
end");
    writeln!(s, "case workspace-sloped-whole-crossing-mixed-extents
d2path 0 alt m 2097152 2684354559.999999 4.7223664828696452e+21 1610612736 4.7223664828696452e+21 6442450944 -3.5417748621522339e+21 2684354559.999999 z
d2rect 1 -1.1805916207174113e+21 2147483648 3.5417748621522339e+21 4294967296
d2combine 0 1 union
d2combine 0 1 xor
end
case workspace-sloped-whole-crossing-reflected-reversed
d2path 0 alt m 3.5417748621522339e+21 2684354559.999999 -4.7223664828696452e+21 6442450944 -4.7223664828696452e+21 1610612736 -2097152 2684354559.999999 z
d2rect 1 -3.5417748621522339e+21 2147483648 1.1805916207174113e+21 4294967296
d2combine 0 1 xor
end
case workspace-sloped-whole-crossing-winding-reversed-inputs
d2path 0 wind m 0.0625 -140600049401856 -175921860444160 -140737488355328 -140737488355328 -139225659867136 211106232532992 -140600049401856 z
d2rect 1 -105553116266496 -140737488355328 35184372088832 -139775415681024
d2combine 1 0 union
end
case workspace-sloped-whole-crossing-vertical-return
d2path 0 alt m 140737488355328 -2.4178516392292583e+24 140728898420736 -4.2312403686512021e+24 140728898420736 1.2089258196146292e+24 140754668224512 -2.4178516392292583e+24 z
d2rect 1 140733193388032 -3.0223145490365729e+24 140746078289920 0
d2combine 0 1 exclude
end");
    writeln!(s, "case workspace-sloped-vertical-crossing-mixed-extents
d2path 0 alt m -142592 -8.1129638414606682e+31 -128384 -8.1129638414606682e+32 -119552 1.3792038530483136e+33 z
d2rect 1 -141312 -8.1129638339048818e+31 -119552 6.4903710739241132e+32
d2combine 0 1 union
end
case workspace-sloped-vertical-crossing-exclude
d2path 0 alt m -1.4167099448608936e+22 -45035996273704960 1.1805916207174113e+22 54043195528445952 1.8889465931478581e+22 -54043195528445952 4.722366482869641e+21 -45035996273704960 z
d2rect 1 -2.3611832414348226e+21 -54043195528445952 9.4447329657392904e+21 27021597764222976
d2combine 0 1 exclude
end
case workspace-sloped-vertical-crossing-winding
d2path 0 wind m 2.3980767295822417e+20 1.8442240474082181e+19 -2.3980767295822417e+20 1.8449558823476658e+19 -1.8446744073709552e+20 1.8436610974547968e+19 1.6602069666338596e+20 1.8456877172871135e+19 z
d2rect 1 0 1.8442240474082181e+19 1.6602069666338596e+20 1.8449558823476658e+19
d2combine 1 0 intersect
end
case workspace-sloped-vertical-crossing-reversed-inputs
d2path 0 alt m -98304 -1073741824 294912 -1140850688 229376 1610612736 z
d2rect 1 32768 -67108864 229376 134217728
d2combine 1 0 xor
end
case workspace-sloped-vertical-crossing-different-row-control
d2path 0 wind m -281474976710656 -9.0669436471097188e+23 703687441776640 -1.0578100921628005e+24 562949953421312 1.8133887316737436e+24 z
d2rect 1 0 -2.2667359117774297e+23 492581209243648 1.7378308656960294e+24
d2combine 0 1 union
end");
    writeln!(s, "case workspace-recut-vertical-crossing-winding-mixed-extents
d2path 0 wind m 1.2089258196146292e+24 1.5845632502852868e+29 1.2091840740316611e+24 4.7536897508558603e+29 1.2091102870553663e+24 -9.5073795017117205e+29 1.2088520326383343e+24 1.5845632502852868e+29 z
d2rect 1 1.2088889261264818e+24 -1.5845632502852868e+29 1.2090733935672189e+24 3.1691265005705735e+29
d2combine 0 1 intersect
end
case workspace-recut-vertical-crossing-reversed-inputs
d2path 0 alt m 9.4447329657392904e+22 206158430208 -2.8334198897217871e+22 206158430208 7.5557863725914323e+22 -549755813888 -9.4447329657392904e+22 -549755813888 z
d2rect 1 -3.7778931862957162e+22 -893353197568 0 481036337152
d2combine 1 0 exclude
end
case workspace-recut-vertical-crossing-split-horizontal
d2path 0 alt m 2.2136092888451462e+20 10240 -1.1068046444225731e+20 10240 -2.9514790517935283e+20 10240 2.2136092888451462e+20 -18432 -4.7961534591644834e+20 -16384 z
d2rect 1 -3.3204139332677193e+20 -22528.0625 -1.1068046444225731e+20 20479.9375
d2combine 0 1 intersect
end
case workspace-recut-vertical-crossing-axis-head
d2path 0 alt m 13312 422212465065984 0 422212465065984 -6144 422212465065984 8192 -562949953421312 -11264 -562949953421312 z
d2rect 1 -10240 -615726444445696 0 474989090308096
d2combine 0 1 intersect
end
case workspace-recut-vertical-crossing-leftward-control
d2path 0 alt m 8942121910272 -1946157056 8710193676288 -2013265920 8839042695168 1006632960 8718783610880 1006632960 z
d2rect 1 8796093022208 -2214592512 8899172237312 1275068416
d2combine 0 1 union
end");
    // The centered grid merges the two points at the diagonal and leaves a hollow run.
    writeln!(s, "case outline-hollow-overlap\nd2path 0 alt m -1125899906842624 -1125899906842624 1125899906842624 1125899906842624 0 0.03125 -1 1125899906842624 z\nd2outline 0\nend");
    writeln!(s, "case outline-coincident-inputs
d2path 0 alt m -1125899906842624 -1125899906842624 1125899906842624 -1125899906842624 1125899906842624 1125899906842624 -1125899906842624 1125899906842624 z
d2path 1 alt m -1125899906842624 -1125899906842624 1125899906842624 -1125899906842624 1125899906842624 0 -1125899906842624 0 z
d2combine 0 1 xor
end");
    writeln!(s, "case outline-joined-hollow-inputs
d2path 0 alt m -1125899906842624 -1125899906842624 1125899906842624 1125899906842624 0 0.03125 -1 1125899906842624 z
d2path 1 alt m 1125899906842624 0 0 -0.03125 1125899906842624 1125899906842624 0 0 z
d2combine 0 1 union
end");
    writeln!(s, "case outline-collapsed-ellipse
d2ell 0 0 0 8 8
d2xf 1 0 1 0 0 0 0 0
d2outline 1
end");
    writeln!(s, "case outline-collapsed-shared-adaptive
d2ell 0 0 0 8 8
d2xf 1 0 1 0 0 0 0 0
d2combine 1 1 union 0.125
end");
    writeln!(s, "case outline-collapsed-shared-vertical
d2ell 0 0 0 8 16
d2xf 1 0 0 0 0 1 0 0
d2combine 1 1 union
end");
    writeln!(s, "case outline-collapsed-shared-midpoint
d2ell 0 23 -22 2.5 47
d2xf 1 0 1 1 0 0 -22 23
d2combine 1 1 union 0.00390625
end");
    writeln!(s, "case outline-rrect-shared-midpoint
d2rrect 0 0 0 14.5 27 7 1.5
d2xf 1 0 0 0 0 0.25 13 0
d2combine 1 1 union 0.0009765625
end");
    writeln!(s, "case outline-ellipse-oblique-midpoint
d2ell 0 13 13 24 7
d2xf 1 0 1 1.01 0 0 13 2.25
d2combine 1 1 union 0.015625
end");
    for (name, center_y, matrix, tolerance) in [
        ("wider-fragment", 13, "1 1.005 0 0 12.75 2", 0.03125),
        ("fine", -13, "1 1.025 0 0 14 2.5", 0.0078125),
        ("coarse", -13, "1 1.025 0 0 14 2.5", 0.015625),
        ("intermediate", -13, "1 1.025 0 0 14 2.5", 0.0234375),
        ("reflected", 13, "-1 0.85 0 0 13 2.25", 0.015625),
        ("translated", 13, "1 0.97 0 0 12.75 2", 0.0625),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case outline-shared-trim-midpoint-{name}-{op}
d2ell 0 13 {center_y} 24 7
d2xf 1 0 {matrix}
d2combine 1 1 {op} {tolerance}
end");
        }
    }
    for (name, shape, matrix, tolerance) in [
        ("early", "0 14.5 27 7 1.5", "0 0 0 0.25 13 -0.01953125", 0.00048828125),
        ("late", "0 14.5 27 7 1.5", "0 0 0 0.25 13 -0.02734375", 0.00048828125),
        ("coarse", "0 14.5 27 7 1.5", "0 0 0 0.25 13 -0.03955078125", 0.0009765625),
        ("fine", "0 14.5 27 7 1.5", "0 0 0 0.25 13 -0.0234375", 0.000244140625),
        ("wider-radius", "0 14.5 16 7 5.5", "0 0 0 0.125 0 -0.0830078125", 0.001953125),
        ("oblique", "-1 14.5 36 7 5.5", "0 0 0.625 1.025 -2.5 -0.06640625", 0.001953125),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case outline-shared-trim-rounded-midpoint-{name}-{op}
d2rrect 0 0 {shape}
d2xf 1 0 {matrix}
d2combine 1 1 {op} {tolerance}
end");
        }
    }
    writeln!(s, "case outline-ellipse-oblique-reversed-tie
d2ell 0 0 -3 1.5 3
d2xf 1 0 0.5 -5e-07 0 0 2.25 2.25
d2combine 1 1 intersect 0.075
end");
    for (name, slope, shift, combine) in [
        ("two-joined", "-2.5e-07", "2.24999976158142", "intersect 0.1"),
        ("two-mixed", "-3.5e-07", "0", "intersect 0.1"),
        ("two-split", "-3.5e-07", "0.25", "intersect 0.1"),
        ("two-descending", "-1e-06", "2.25", "intersect 0.1"),
        ("three-joined", "-2.5e-07", "2.24999976158142", "intersect 0.075"),
        ("three-mixed", "-7.5e-07", "2.25000023841858", "intersect 0.075"),
        ("three-late-rise", "-1e-06", "2.25", "intersect 0.075"),
        ("four-mixed", "-3.5e-07", "0.25", "union 0.05"),
        ("four-joined", "-1e-06", "2.25", "union 0.05"),
    ] {
        writeln!(s, "case outline-tied-projection-groups-{name}
d2ell 0 0 -3 1.5 3
d2xf 1 0 0.5 {slope} 0 0 2.25 {shift}
d2combine 1 1 {combine}
end");
    }
    writeln!(s, "case outline-tied-projection-groups-midpoint
d2ell 0 0 4 1.25 6
d2xf 1 0 3.5 -2.86102294921875e-07 0 0 3.25 -5.5
d2combine 1 1 intersect 0.32265625
end");
    for (name, ellipse, matrix, combine) in [
        ("reverse-negative-control", "-5.375 4 4 6", "0 0 0.25 -4.967053731282552e-08 -2.6875 -2.25", "intersect 0.08625000000000001"),
        ("forward-rising-control", "32 12 2.125 2", "0 0 1.375 -4.76837158203125e-07 -1.75 0.5", "intersect 0.1340625"),
        ("reverse-positive-control", "-1.75 4 2.125 6", "0 0 0.125 -6.953875223795573e-08 -0.40625 0.5", "intersect 0.0365625"),
        ("forward-start-row", "-1.75 4 2.125 3.5", "0 0 0.375 -2.524432014016544e-07 2.25 1", "intersect 0.04265625"),
        ("forward-translated-start-row", "1.5 12 12 2", "0 0 0.875 -4.172325134277344e-07 4.625 1", "intersect 0.100625"),
        ("coarse-intersect", "32 4 0.5 2", "0 0 0.25 -3.2782554626464844e-07 0.34375 8.625", "intersect 0.0625"),
        ("near-zero-union", "0 0 25 3.5", "0 0 0.25 -1.0217939104352678e-07 0.5 -4.76837158203125e-07", "union 0.04265625"),
        ("fine-intersect", "1.5 12 0.5 2", "0 0 0.25 -4.76837158203125e-07 1.625 -0.5", "intersect 0.02875"),
        ("forward-negative-start-row", "3 0 25 3.5", "0 0 0.125 -1.362391880580357e-07 -0.5625 0", "union 0.021328125"),
    ] {
        writeln!(s, "case outline-tied-projection-y-groups-{name}
d2ell 0 {ellipse}
d2xf 1 0 {matrix}
d2combine 1 1 {combine}
end");
    }
    for (name, x_ellipse, matrix, combine) in [
        ("successive-rises", "4.5 13 3 7", "0.25 -9e-07 0 0 0.9375 2", "union 0.049995"),
        ("isolated-late-rise", "2 -3 4 7", "0.25 -6.75e-07 0 0 -1.0625 1", "union 0.06666"),
        ("early-tie", "-3 4 6.125 3", "0.375 -3.7551020408163265e-07 0 0 0.125 0.25", "intersect 0.15310968749999998"),
        ("alternating-rows", "2 -3 6.125 7", "0.5 -1.836734693877551e-07 0 0 -1.5625 0", "union 0.20414625"),
        ("late-ties", "2 13 1.5 7", "0.5 -7.5e-07 0 0 -0.9375 0", "union 0.037500000000000006"),
        ("late-rise", "4.5 -3 3 0.75", "0.75 -2.5e-07 0 0 2.625 0", "union 0.14998499999999998"),
        ("positive-midpoint", "2 -4 0.75 3", "0.25 -6e-07 0 0 2.75 -1", "union 0.009375000000000001"),
        ("negative-midpoint", "-3 3 2.5 0.75", "1.125 -2.4e-07 0 0 0.375 -4", "union 0.18748125"),
        ("zero-end-midpoint", "-3 -4 4 0.75", "0.5 -1.875e-07 0 0 -0.5 0.25", "union 0.13332"),
    ] {
        writeln!(s, "case outline-tied-projection-x-groups-{name}
d2ell 0 {x_ellipse}
d2xf 1 0 {matrix}
d2combine 1 1 {combine}
end");
    }
    for (name, row_ellipse, matrix, combine) in [
        ("two-descending", "0.125 -4 1.125 7", "0.375 -6.222222222222221e-07 0 0 2.9375 -1", "intersect 0.052734375"),
        ("two-rising", "4.5 0 0.75 3", "0.375 -1.3333333333333334e-06 0 0 0.0 -31.625", "union 0.03515625"),
        ("three-stationary", "-3 3 0.75 3", "0.25 -1e-06 0 0 -1.0 -7.5", "intersect 0.018750000000000003"),
        ("three-descending", "-3 11 4 7", "0.25 -5.625e-07 0 0 -1.0 64.125", "union 0.0875"),
        ("four-single-rise", "0 11 1.125 0.75", "1.125 -2.962962962962963e-07 0 0 0.3125 -7.5", "intersect 0.08436656249999999"),
        ("four-separated-rises", "2 3 1.5 7", "0.375 -4.666666666666666e-07 0 0 -0.3125 -1", "union 0.028125"),
        ("four-final-rise", "4.5 11 1.5 3", "0.375 -3.3333333333333335e-07 0 0 2.875 -7.5", "union 0.028125"),
        ("four-paired-rises", "4.5 -12 0.75 7", "0.25 -6e-07 0 0 0.75 -31.625", "union 0.01249875"),
        ("stationary-midpoint", "0 -12 6.125 3", "1.125 -8.16326530612245e-08 0 0 3.0 -1", "union 0.34453125"),
        ("stationary-first-half", "0 4 1.25 6", "3.5 -2.86102294921875e-07 0 0 3.25 -5.5", "intersect 0.32265625"),
    ] {
        writeln!(s, "case outline-tied-projection-x-rows-{name}
d2ell 0 {row_ellipse}
d2xf 1 0 {matrix}
d2combine 1 1 {combine}
end");
    }
    for (name, six_step_ellipse, matrix, combine) in [
        ("central-join", "0 -12 4 0.75", "0.25 -1.21875e-06 0 0 4.1875 8", "intersect 0.0175"),
        ("upper-quarter", "-3 3 4 0.75", "0.75 -1.875e-07 0 0 -0.125 -1", "intersect 0.052500000000000005"),
        ("middle-tie-positive-row", "4.5 0 8.25 0.75", "0.5 -1.0454545454545455e-07 0 0 0.25 0.25", "intersect 0.0721875"),
        ("middle-tie-negative-row", "-3 -12 4 7", "1.125 -1.5e-07 0 0 5.1875 -0.25", "union 0.07875000000000001"),
        ("y-midpoint", "4.5 11 2.5 3", "0.25 -1.6799999999999998e-06 0 0 0.875 0.9999997615814209", "union 0.010937500000000001"),
        ("three-step-join", "4.5 -4 2.5 3", "0.5 -2.0999999999999997e-07 0 0 -2.75 0.9999997615814209", "union 0.025"),
        ("stationary-first-control", "-3 -12 1.5 0.75", "0.75 -3.3333333333333335e-07 0 0 1.875 -0.25", "intersect 0.020249999999999997"),
        ("central-one-row", "2 -4 3 7", "0.375 -1.0833333333333333e-06 0 0 -0.375 -1", "intersect 0.020249999999999997"),
        ("three-step-initial-row", "-3 -12 2.5 3", "0.5 -3.45e-07 0 0 1.0 2", "union 0.025"),
        ("upper-first-y-control", "2 11 1.5 0.75", "0.75 -5e-07 0 0 -1.4375 0.125", "union 0.020249999999999997"),
        ("upper-quarter-same-row", "0.125 0 2.5 3", "1.125 -1.3333333333333334e-07 0 0 -2.4375 -4", "intersect 0.050624999999999996"),
        ("second-control-origin", "-3 0 3 0.75", "0.75 -1.1666666666666665e-07 0 0 4.4375 0", "union 0.040499999999999994"),
        ("second-control-positive-row", "1.5 0.0 4.0 3.0", "1.125 -2.914004855685764e-07 0 0 2.0625 1.0000002980232239", "intersect 0.09899999999999999"),
        ("second-control-negative-row", "2.0 -4.0 4.0 3.0", "1.125 -2.7815500895182293e-07 0 0 1.4375 -4.0000001192092896", "intersect 0.08099999999999999"),
        ("first-y-cancellation", "-1.0 0.0 1.5 1.0", "0.75 -1.9603305392795137e-06 0 0 -0.4375 -1.7881393432617188e-07", "intersect 0.0225"),
        ("first-y-translated-union", "-1.0 11.0 2.5 3.0", "0.75 -1.1285146077473958e-06 0 0 -0.375 3.5762786865234375e-07", "union 0.033749999999999995"),
        ("first-y-shifted-control", "-1.4375 -4.0 2.5 5.25", "0.5 -1.1184428036073606e-06 0 0 -1.71875 3.5762786865234375e-07", "intersect 0.022159427225830065"),
        ("first-x-stationary-backward", "-3 0 8.25 0.75", "0.25 -3.409090909090909e-08 0 0 2.1875 -0.5000003406913064", "intersect 0.037125"),
        ("first-x-stationary-forward", "-3 0 8.25 0.75", "0.25 -3.409090909090909e-08 0 0 2.1875 0.4999996593086936", "intersect 0.037125"),
        ("first-x-moving-backward", "0 -4 6.125 7", "1.125 -1.1054421768707483e-07 0 0 -3.1875 -4.000000238418579", "union 0.12403125"),
        ("first-x-moving-forward", "0 -4 6.125 7", "1.125 -1.4149659863945578e-07 0 0 -3.1875 -3.999999761581421", "union 0.12403125"),
        ("terminal-shared-backward", "0 11 3 7", "0.75 -1.9166666666666668e-07 0 0 2.0625 1", "intersect 0.045"),
        ("terminal-level-backward", "0 11 3 7", "0.75 -1.1979166666666668e-07 0 0 2.0625 -0.5000003576278687", "intersect 0.045"),
        ("terminal-level-forward", "0 11 3 7", "0.75 -1.1979166666666668e-07 0 0 2.0625 -4.000000238418579", "intersect 0.045"),
        ("terminal-two-controls", "1.8125 11.0 6.25 3.0", "0.5 -3.814697265625e-07 0 0 2.1875 -0.4999993085861206", "union 0.056249999999999994"),
    ] {
        writeln!(s, "case outline-tied-projection-x-six-{name}
d2ell 0 {six_step_ellipse}
d2xf 1 0 {matrix}
d2combine 1 1 {combine}
end");
    }
    for (projection, exponent, x, y, tolerance) in [
        ("shallow", 38, 1_i64 << 38, 1_i64 << 37, 1_i64 << 34),
        ("shallow", 42, 1_i64 << 42, 1_i64 << 41, 1_i64 << 38),
        ("shallow", 46, 1_i64 << 46, 1_i64 << 45, 1_i64 << 42),
        ("steep", 38, 1_i64 << 38, -(1_i64 << 39), 1_i64 << 35),
        ("steep", 46, 1_i64 << 46, -(1_i64 << 47), 1_i64 << 43),
    ] {
        let (half_x, half_y) = (x / 2, y / 2);
        for (op, command) in [
            ("outline", "d2outline 1"),
            ("union", "d2combine 1 1 union"),
            ("intersect", "d2combine 1 1 intersect"),
        ] {
            writeln!(s, "case centered-ellipse-scale-{projection}-{exponent}-{op}
d2ell 0 0 0 3 5
d2xf 1 0 {x} {y} {half_x} {half_y} 0 0
{command} {tolerance}
end");
        }
    }
    writeln!(s, "case outline-centered-whole-diagonal
d2ell 0 0 0 4 4
d2xf 1 0 4398046511104 4398046511104 -4398046511104 -4398046511104 0 0
d2outline 1 549755813888.0
end");
    writeln!(s, "case outline-centered-whole-reflected
d2ell 0 0.5 -2 2 1
d2xf 1 0 4398046511104 4398046511104 -8796093022208 -8796093022208 0 0
d2outline 1 412316860416.0
end");
    writeln!(s, "case outline-centered-whole-negative-slope
d2ell 0 2 -0.5 2 4
d2xf 1 0 137438953472 -137438953472 68719476736.0 -68719476736.0 68719476736.0 -68719476736.0
d2outline 1 8589934592.0
end");
    writeln!(s, "case outline-centered-whole-translated
d2ell 0 -1.25 1.75 7 7
d2xf 1 0 33554432 33554432 -33554432 -33554432 -100663296 -100663296
d2outline 1 2097152.0
end");
    writeln!(s, "case combine-centered-whole-single
d2ell 0 0 0 2 8
d2xf 1 0 -8796093022208 -4398046511104 2199023255552.0 1099511627776.0 -13194139533312 35184372088832
d2combine 1 1 union 8796093022208.0
end");
    writeln!(s, "case combine-centered-whole-negative-slope
d2ell 0 0.5 -0.5 5 5
d2xf 1 0 137438953472 -137438953472 137438953472 -137438953472 -412316860416 412316860416
d2combine 1 1 union 34359738368.0
end");
    writeln!(s, "case combine-centered-whole-reflected-intersect
d2ell 0 -1.25 1.75 7 7
d2xf 1 0 4398046511104 -4398046511104 -4398046511104 4398046511104 -13194139533312 13194139533312
d2combine 1 1 intersect 412316860416.0
end");
    writeln!(s, "case combine-centered-whole-asymmetric-arcs
d2ell 0 0 -0.5 2 4
d2xf 1 0 4398046511104 -4398046511104 2199023255552.0 -2199023255552.0 -13194139533312 13194139533312
d2combine 1 1 union 137438953472.0
end");
    writeln!(s, "case combine-centered-whole-fine-middle
d2ell 0 0 -2 5 5
d2xf 1 0 1073741824 1073741824 -1073741824 -1073741824 8589934592 8589934592
d2combine 1 1 union 33554432.0
end");
    writeln!(s, "case combine-centered-whole-diagonal
d2ell 0 0 0 4 4
d2xf 1 0 4398046511104 4398046511104 -4398046511104 -4398046511104 0 0
d2combine 1 1 union 549755813888.0
end");
    writeln!(s, "case outline-centered-cut-reflection
d2ell 0 0 0 3 5
d2xf 1 0 268435456 268435456 -268435456 -268435456 0 0
d2outline 1 16777216.0
end");
    writeln!(s, "case outline-centered-cut-translation
d2ell 0 0 0 0.75 1
d2xf 1 0 268435456 268435456 -268435456 -268435456 2147483648 2147483648
d2outline 1 16777216.0
end");
    writeln!(s, "case outline-centered-cut-restart
d2ell 0 0.5 -4 5 8
d2xf 1 0 281474976710656 -281474976710656 -175921860444160.0 175921860444160.0 0 0
d2outline 1 21990232555520.0
end");
    writeln!(s, "case outline-centered-cut-horizontal
d2ell 0 0.5 1.75 5 4
d2xf 1 0 -8589934592.0 -0.0 -4294967296.0 -0.0 -51539607552 -0.0
d2outline 1 4026531840.0
end");
    writeln!(s, "case outline-centered-cut-backward-join
d2ell 0 -0.25 -4 8 2.5
d2xf 1 0 -70368744177664.0 -281474976710656 -225179981368524.8 -900719925474099.2 0 0
d2outline 1 35184372088832.0
end");
    writeln!(s, "case outline-centered-cut-leading
d2ell 0 0 0 3 5
d2xf 1 0 268435456 268435456 268435456 268435456 0 0
d2outline 1 16777216.0
end");
    writeln!(s, "case combine-centered-cut-single-lines
d2ell 0 -0.25 -4 5 2
d2xf 1 0 0 1073741824 -0.0 -805306368.0 0 -2147483648
d2combine 1 1 union 1744830464.0
end");
    writeln!(s, "case combine-centered-cut-single-terminal
d2ell 0 2 0 5 0.5
d2xf 1 0 0 -1073741824 0.0 -536870912.0 0 0
d2ell 2 2 0 5 0.5
d2xf 3 2 0 -1073741824 0.0 -536870912.0 0 0
d2combine 1 3 intersect 1409286144.0
end");
    writeln!(s, "case combine-centered-cut-single-both
d2ell 0 0 1.75 8 8
d2xf 1 0 -67108864.0 0 268435456.0 0 -33554432.0 0
d2combine 1 1 union 21474836480.0
end");
    writeln!(s, "case combine-centered-cut-single-initial
d2ell 0 -1.5 -4 8 5
d2xf 1 0 2199023255552.0 -2199023255552.0 -3298534883328.0 3298534883328.0 0 -0.0
d2combine 1 1 union 17592186044416.0
end");
    writeln!(s, "case combine-centered-cut-double-both
d2ell 0 -1.5 -4 2.5 0.5
d2xf 1 0 -70368744177664.0 70368744177664.0 -87960930222080.0 87960930222080.0 0 -0.0
d2combine 1 1 intersect 21990232555520.0
end");
    writeln!(s, "case combine-centered-cut-double-initial
d2ell 0 -0.25 -0.5 1.5 3
d2xf 1 0 4398046511104 -4398046511104 -13194139533312 13194139533312 3298534883328.0 -3298534883328.0
d2combine 1 1 union 6597069766656.0
end");
    writeln!(s, "case combine-centered-cut-double-same-arc
d2ell 0 0.5 1.75 2 0.5
d2xf 1 0 4398046511104 4398046511104 8796093022208 8796093022208 -13194139533312 -13194139533312.0
d2combine 1 1 union 3298534883328.0
end");
    writeln!(s, "case combine-centered-cut-odd-three
d2ell 0 -1.5 -4.0 1.3125 4.0
d2xf 1 0 8589934592.0 -8589934592.0 25769803776.0 -25769803776.0 -51539607552 51539607552.0
d2combine 1 1 union 9663676416.0
end");
    writeln!(s, "case combine-centered-cut-even-four
d2ell 0 -1.5 1.75 2.625 0.5
d2xf 1 0 134217728.0 134217728.0 67108864.0 67108864.0 0 0.0
d2combine 1 1 union 12582912.0
end");
    writeln!(s, "case combine-centered-cut-odd-thirteen
d2ell 0 2.0 -4.0 0.4375 5.0
d2xf 1 0 536870912 -536870912 -1610612736 1610612736 1073741824 -1073741824.0
d2combine 1 1 union 33554432.0
end");
    writeln!(s, "case combine-centered-cut-same-arc-left-forward
d2ell 0 -1.5 -4.0 2.625 1.0
d2xf 1 0 -2147483648 2147483648 -1610612736.0 1610612736.0 0 -0.0
d2combine 1 1 union 201326592.0
end");
    writeln!(s, "case combine-centered-cut-same-arc-top-reverse
d2ell 0 -1.5 -4.0 7.75 2.5
d2xf 1 0 140737488355328 -140737488355328 -422212465065984 422212465065984 0 -0.0
d2ell 2 -1.5 -4.0 7.75 2.5
d2xf 3 2 140737488355328 -140737488355328 -422212465065984 422212465065984 0 -0.0
d2combine 1 3 intersect 74766790688768.0
end");
    writeln!(s, "case combine-centered-cut-same-arc-right-forward
d2ell 0 0.5 0.0 6.25 3.0
d2xf 1 0 4398046511104 -4398046511104 8796093022208 -8796093022208 0 -0.0
d2combine 1 1 union 1374389534720.0
end");
    writeln!(s, "case combine-centered-cut-same-arc-bottom-reverse
d2ell 0 0.0 0.0 3.75 7.0
d2xf 1 0 33554432 33554432 -16777216.0 -16777216.0 268435456 268435456
d2combine 1 1 union 8126464.0
end");
    writeln!(s, "case combine-centered-cut-same-arc-left-line
d2ell 0 0.5 -0.5 4.375 7.0
d2xf 1 0 33554432 33554432 16777216.0 16777216.0 -100663296 -100663296
d2combine 1 1 union 8388608.0
end");
    writeln!(s, "case combine-centered-cut-alternating-left
d2ell 0 -1.5 1.75 3.5 1.0
d2xf 1 0 8589934592.0 8589934592.0 25769803776.0 25769803776.0 0 0.0
d2combine 1 1 union 12884901888.0
end");
    writeln!(s, "case combine-centered-cut-alternating-top
d2ell 0 2.0 0.0 3.0 2.5
d2xf 1 0 8796093022208 -8796093022208 -10995116277760.0 10995116277760.0 3298534883328.0 -3298534883328.0
d2combine 1 1 intersect 13194139533312.0
end");
    writeln!(s, "case combine-centered-cut-alternating-right-line
d2ell 0 -0.25 -4.0 4.6875 2.0
d2xf 1 0 -536870912.0 -536870912.0 -1073741824.0 -1073741824.0 4294967296 4294967296.0
d2combine 1 1 union 1300234240.0
end");
    writeln!(s, "case combine-centered-cut-three-four-top
d2ell 0 0.0 -0.5 1.5 0.5
d2xf 1 0 -17179869184 -17179869184 21474836480.0 21474836480.0 -51539607552 -51539607552.0
d2combine 1 1 union 2147483648.0
end");
    writeln!(s, "case combine-centered-cut-four-three-left
d2ell 0 -1.5 0.0 5.625 1.5
d2xf 1 0 70368744177664.0 70368744177664.0 105553116266496.0 105553116266496.0 -422212465065984 -422212465065984.0
d2combine 1 1 union 21990232555520.0
end");
    writeln!(s, "case combine-centered-cut-eight-seven-left-first-half
d2ell 0 0.0 -2.0 6.25 2.0
d2xf 1 0 4398046511104 4398046511104 8796093022208 8796093022208 -13194139533312 -13194139533312
d2ell 2 0.0 -2.0 6.25 2.0
d2xf 3 2 4398046511104 4398046511104 8796093022208 8796093022208 -13194139533312 -13194139533312
d2combine 1 3 intersect 257698037760.0
end");
    writeln!(s, "case combine-centered-cut-eight-seven-left-second-half
d2ell 0 0.0 1.75 6.78125 8.0
d2xf 1 0 -2147483648 2147483648 -2684354560.0 2684354560.0 0 -0.0
d2combine 1 1 union 251658240.0
end");
    writeln!(s, "case combine-centered-cut-seven-eight-top
d2ell 0 0.0 -0.5 5.15625 4.0
d2xf 1 0 137438953472 -137438953472 -137438953472 137438953472 68719476736.0 -68719476736.0
d2combine 1 1 union 8053063680.0
end");
    writeln!(s, "case combine-centered-cut-sixteen-fifteen-line
d2ell 0 0.5 0.0 0.7265625 7.0
d2xf 1 0 1073741824 1073741824 2147483648 2147483648 536870912.0 536870912.0
d2combine 1 1 union 35651584.0
end");
    writeln!(s, "case outline-centered-split-eleven-figures
d2ell 0 0 0 3 4.75
d2xf 1 0 8796093022208 -4398046511104.0 4398046511104.0 -2199023255552.0 0 -0.0
d2outline 1 137438953472.0
end");
    writeln!(s, "case combine-centered-split-eleven-figures-union
d2ell 0 0 0 3 4.75
d2xf 1 0 8796093022208 -4398046511104.0 4398046511104.0 -2199023255552.0 0 -0.0
d2combine 1 1 union 137438953472.0
end");
    writeln!(s, "case combine-centered-split-eleven-figures-intersect
d2ell 0 0 0 3 4.75
d2xf 1 0 8796093022208 -4398046511104.0 4398046511104.0 -2199023255552.0 0 -0.0
d2ell 2 0 0 3 4.75
d2xf 3 2 8796093022208 -4398046511104.0 4398046511104.0 -2199023255552.0 0 -0.0
d2combine 1 3 intersect 137438953472.0
end");
    writeln!(s, "case outline-centered-split-two-line-runs
d2ell 0 0 0 3 5
d2xf 1 0 8796093022208 -2199023255552.0 4398046511104.0 -1099511627776.0 0 -0.0
d2outline 1 137438953472.0
end");
    writeln!(s, "case combine-centered-split-two-line-runs-union
d2ell 0 0 0 3 5
d2xf 1 0 8796093022208 -2199023255552.0 4398046511104.0 -1099511627776.0 0 -0.0
d2combine 1 1 union 137438953472.0
end");
    writeln!(s, "case combine-centered-split-two-line-runs-intersect
d2ell 0 0 0 3 5
d2xf 1 0 8796093022208 -2199023255552.0 4398046511104.0 -1099511627776.0 0 -0.0
d2ell 2 0 0 3 5
d2xf 3 2 8796093022208 -2199023255552.0 4398046511104.0 -1099511627776.0 0 -0.0
d2combine 1 3 intersect 137438953472.0
end");
    writeln!(s, "case outline-centered-split-five-line-run
d2ell 0 0 0 3 5
d2xf 1 0 70368744177664 -17592186044416.0 35184372088832.0 -8796093022208.0 0 -0.0
d2outline 1 2199023255552.0
end");
    writeln!(s, "case combine-centered-split-five-line-run-union
d2ell 0 0 0 3 5
d2xf 1 0 70368744177664 -17592186044416.0 35184372088832.0 -8796093022208.0 0 -0.0
d2combine 1 1 union 2199023255552.0
end");
    writeln!(s, "case combine-centered-split-five-line-run-intersect
d2ell 0 0 0 3 5
d2xf 1 0 70368744177664 -17592186044416.0 35184372088832.0 -8796093022208.0 0 -0.0
d2ell 2 0 0 3 5
d2xf 3 2 70368744177664 -17592186044416.0 35184372088832.0 -8796093022208.0 0 -0.0
d2combine 1 3 intersect 2199023255552.0
end");
    writeln!(s, "case outline-centered-split-translated
d2ell 0 0 -0.5 4 2.5
d2xf 1 0 -70368744177664.0 -281474976710656 52776558133248.0 211106232532992.0 -35184372088832.0 -140737488355328.0
d2outline 1 41341637204377.6
end");
    writeln!(s, "case combine-centered-split-translated-union
d2ell 0 0 -0.5 4 2.5
d2xf 1 0 -70368744177664.0 -281474976710656 52776558133248.0 211106232532992.0 -35184372088832.0 -140737488355328.0
d2combine 1 1 union 41341637204377.6
end");
    writeln!(s, "case combine-centered-split-translated-intersect
d2ell 0 0 -0.5 4 2.5
d2xf 1 0 -70368744177664.0 -281474976710656 52776558133248.0 211106232532992.0 -35184372088832.0 -140737488355328.0
d2ell 2 0 -0.5 4 2.5
d2xf 3 2 -70368744177664.0 -281474976710656 52776558133248.0 211106232532992.0 -35184372088832.0 -140737488355328.0
d2combine 1 3 intersect 41341637204377.6
end");
    for (name, far, top, near, bottom, width, height) in [
        ("fractional-corner", "-6.490484808909644e32", "0", "524286.84375", "524286.8125", 8, 8),
        ("sample-row", "6.490866249184249e32", "-0.125", "524260", "524256", 8, 8),
        ("below-half-guard", "-1.038590098175114e34", "0", "32765.71875", "32767.96875", 15, 11),
        ("negative-top", "-1.2993356755337387e33", "-131072.3125", "262150.625", "262144.625", 13, 23),
        ("negative-top-overflow", "-7.952719931015411e33", "-43770.16015625", "43865.9375", "43857.875", 15, 11),
        ("upper-left", "-3.3876998876643257e38", "0.140625", "1.15625", "1.125", 13, 5),
        ("upper-right", "3.024735012481697e38", "1.0125000476837158", "1.15625", "1.125", 23, 11),
        ("upper-overflow", "2.0940452100832545e38", "1.828125", "1.96875", "2.03125", 13, 5),
    ] {
        for aa in ["aliased", "per"] {
            writeln!(s, "case fill-wide-rect-projected-edges-{name}-{aa}
d2target {width} {height}
d2clear 19 55 87 201
d2aa {aa}
d2fill {far} {top} {near} {bottom} 191 71 39 255
d2read
end");
        }
    }
    for (name, far, top, near, bottom) in [
        ("winding", "-6.490494867172463e32", "0", "524286.03125", "524286"),
        ("negative-top-at-guard", "1.2993356755337387e33", "-524287", "262146.3125", "262144.25"),
        ("negative-top-past-guard", "1.2993356755337387e33", "-524287.0625", "262146.3125", "262144.25"),
        ("negative-top-past-both", "6.491324e32", "-524287.0625", "524287.0625", "524286.875"),
        ("negative-top-past-left", "-6.491324e32", "-524287.0625", "524287.0625", "524286.875"),
        ("bottom-finite-numerator", "6.490381905143878e32", "41.9429817199707", "524278.21875", "524287.25"),
        ("bottom-infinite-numerator", "6.490381905143878e32", "0", "524278.21875", "524287.25"),
        ("bottom-resnapped", "6.490470108371677e32", "24", "524286", "524288"),
        ("bottom-projects-near", "6.490384226281452e32", "3.5625", "2.25", "524287.03125"),
        ("bottom-clips-near", "6.490381905143878e32", "3.5625", "2.25", "524287.25"),
        ("bottom-projects-left", "6.490384226281452e32", "3.5625", "-4", "524287.03125"),
        ("both-products-overflow", "-6.490392737119222e32", "524286.9375", "524286", "524287.25"),
        ("upper-at-guard", "-6.490392737119222e32", "524287", "524286", "524287.25"),
        ("upper-beyond-guard", "-6.490392737119222e32", "524287.0625", "524286", "524287.25"),
        ("right-cap", "6.490383452568927e32", "524286.5", "2.25", "524287.03125"),
        ("right-cap-clipped", "6.490383452568927e32", "524286.5", "2.25", "524287"),
        ("right-cap-sample-tie", "6.490383452568927e32", "524286.96875", "524286", "524287.25"),
        ("left-cap", "-6.490383452568927e32", "524286.9375", "524287.0625", "524288"),
    ] {
        for aa in ["aliased", "per"] {
            for (rule, rect) in [
                ("alt", format!("{far} {top} {near} {top} {near} {bottom} {far} {bottom}")),
                ("wind", format!("{far} {bottom} {near} {bottom} {near} {top} {far} {top}")),
            ] {
                writeln!(s, "case fill-wide-rect-projected-edges-{name}-{rule}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 {rule} m {rect} z m 1 1 5 1 5 4 1 4 z
d2fillg 0 191 71 39 255
d2read
end");
            }
        }
    }
    for (name, far, top, upper_x, lower_x, bottom) in [
        ("lower-edge", "-6.490383452568927e32", "0.53125", "13", "-3", "524287.125"),
        ("lower-edge-outside", "-6.490383452568927e32", "0.53125", "-13.75", "2.25", "524287.125"),
        ("upper-edge-outside", "6.490384999993976e32", "524286.5", "524302", "524286", "524287"),
        ("upper-overflow", "-6.490384999993976e32", "524286.9375", "524302", "524286", "524287"),
        ("guard-crossing", "-6.490384999993976e32", "524286.5", "524271.0625", "524287.0625", "524287"),
        ("clip-y-first", "6.490383452568927e32", "524286.5", "524271.0625", "524287.0625", "524287.125"),
        ("projected-winding", "-7.301682157852568e32", "524286.875", "524273.875", "524296.125", "524286.9375"),
        ("clipped-winding", "-6.49039583196932e32", "12.375", "524264.8125", "524287.0625", "524287.03125"),
        ("right-cut-rounding", "-7.301682157852568e32", "524286.875", "524264.96875", "524287.21875", "524286.9375"),
        ("far-top-overflow", "-9.735574405140867e32", "393215.28125", "524291.25", "524283.9375", "524287.03125"),
        ("replay", "6.490383452568927e32", "524286.875", "524286", "524286.03125", "524287"),
        ("replay-outside", "-6.490383452568927e32", "524286.9375", "524287.0625", "524287.09375", "524287"),
    ] {
        for aa in ["aliased", "per"] {
            for (rule, quad, marker) in [
                ("alt", format!("{far} {top} {upper_x} {top} {lower_x} {bottom} {far} {bottom}"), ""),
                ("wind", format!("{far} {bottom} {lower_x} {bottom} {upper_x} {top} {far} {top}"), " m 1 1 5 1 5 5 1 5 z"),
            ] {
                writeln!(s, "case fill-wide-trapezoid-projected-{name}-{rule}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 {rule} m {quad} z{marker}
d2fillg 0 191 71 39 255
d2read
end");
            }
        }
    }
    for aa in ["aliased", "per"] {
        writeln!(s, "case fill-wide-trapezoid-projected-transposed-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 alt m 524286.875 6.490383452568927e32 524286.875 524286 524287 524286.03125 524287 6.490383452568927e32 z
d2xform 0 1 1 0 0 0
d2fillg 0 191 71 39 255
d2read
end");
    }
    for (name, ft, ty, u, t, x, b, fb, by) in [
        ("parallel-ends", "-8.333445296237884e37", "-0.125", "10.34375", "-0.1875", "9.40625", "6.0625", "-8.333445296237884e37", "6.125"),
        ("top-end", "-7.301682157852568e32", "0", "524279.9375", "-0.25", "524279.96875", "524286.9375", "-7.301682157852568e32", "524286.9375"),
        ("bottom-end", "-1.219428270794169e33", "0", "279070.6875", "0", "279048.15625", "279051.21875", "-1.219428270794169e33", "279051.28125"),
        ("both-ends", "-1.8291387310567618e33", "261610.578125", "279049.375", "261610.703125", "279049.40625", "279051.3125", "-1.8291387310567618e33", "279051.28125"),
        ("far-upper-overflow", "5.694522279236849e37", "6.0625", "2.25", "6.0625", "2.28125", "6.125", "5.555631380632483e37", "6.125"),
        ("far-x-tilt", "5.542645694648805e36", "-9.029999732971191", "4.25", "-8.904999732971191", "0", "32.25", "1.0867932411478876e37", "32.25"),
        ("far-finite-top", "-2.6994561219932535e37", "12.0625", "20.625", "12", "20.59375", "12.15625", "-2.841532880086113e37", "12.125"),
        ("rounded-top-cut", "2.999395944633735e37", "0.3125", "-0.75", "0.4375", "-0.875", "12.625", "3.157259009181357e37", "12.125"),
        ("mixed-y-cut", "6.522836050698794e32", "0", "5.1875", "0.125", "5.25", "524287.0625", "6.522836050698794e32", "524286.9375"),
        ("mixed-y-cut-left", "-6.490396605681845e32", "0", "524287.09375", "0.125", "524286.96875", "524287.0625", "-6.490396605681845e32", "524286.9375"),
        ("clipped-far-product", "-6.165722845290993e32", "0", "524284.84375", "0", "524283.90625", "524299.125", "-6.490234512907951e32", "524299.125"),
        ("finite-bottom-product", "-5.555641014777045e37", "0.765625", "524286.5625", "0.765625", "524286.4375", "6.0625", "-5.555641014777045e37", "6.125"),
        ("sloped-both-sides", "1.0693210386229844e36", "0", "262.75", "29.053749084472656", "262.8125", "270.99224853515625", "1.2883385787957916e36", "264.125"),
    ] {
        for aa in ["aliased", "per"] {
            for (rule, quad, marker) in [
                ("alt", format!("{ft} {ty} {u} {t} {x} {b} {fb} {by}"), ""),
                ("wind", format!("{fb} {by} {x} {b} {u} {t} {ft} {ty}"), " m 1 1 5 1 5 5 1 5 z"),
            ] {
                writeln!(s, "case fill-wide-quadrilateral-projected-{name}-{rule}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 {rule} m {quad} z{marker}
d2fillg 0 191 71 39 255
d2read
end");
            }
        }
    }
    for aa in ["aliased", "per"] {
        writeln!(s, "case fill-wide-quadrilateral-projected-transposed-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 alt m 0.3125 2.999395944633735e37 0.4375 -0.75 12.625 -0.875 12.125 3.157259009181357e37 z
d2xform 0 1 1 0 0 0
d2fillg 0 191 71 39 255
d2read
end");
    }
    for (name, original, clipped) in [
        ("far-bottom",
            "7.301680610427519e32 524287.03125 7.301680610427519e32 393215.28125 524281.21875 393215.28125 524281.25 524286.28125",
            "7.301680610427519e32 524287 7.301680610427519e32 393215.28125 524281.21875 393215.28125 524281.25 524286.28125 6.997443692660219e32 524287"),
        ("near-bottom-right",
            "9.735575952565916e32 524286.9375 -1.90625 583531.375 -1.96875 246414.859375 8.080528265006342e32 230686.25",
            "9.735565894303096e32 524287 -1.9172337055206299 524287 -1.96875 246414.859375 8.080528265006342e32 230686.25 9.735575952565916e32 524286.9375"),
        ("near-edge-visible",
            "-1.90625 537918.375 6.490545932199084e32 524286.9375 3.3101785492155366e32 0.3125 -1.96875 0.4375",
            "6.49051653112315e32 524287 6.490545932199084e32 524286.9375 3.3101785492155366e32 0.3125 -1.96875 0.4375 -1.9078338146209717 524287"),
        ("near-bottom-left",
            "-7.788460297825218e32 524286.9375 524285.625 583531.375 524285.65625 2 -1.105961394787107e33 1.875",
            "-7.788452560699972e32 524287 524285.65625 524287 524285.65625 2 -1.105961394787107e33 1.875 -7.788460297825218e32 524286.9375"),
        ("crosses-right",
            "524289.9375 230686.1875 524285.6875 583531.375 -6.490545932199084e32 524286.9375 -3.3101785492155366e32 230686.25",
            "524286.40625 524287 -6.490538968786363e32 524287 -6.490545932199084e32 524286.9375 -3.3101785492155366e32 230686.25 524289.9375 230686.1875"),
        ("outside-right",
            "524293 246414.859375 524293 537918.375 -6.685095172785502e32 524286.9375 -9.492835253675166e32 230686.25",
            "524293 524287 -6.685064997997045e32 524287 -6.685095172785502e32 524286.9375 -9.492835253675166e32 230686.25 524293 246414.859375"),
        ("overflow-far-right",
            "4.1875 2.875 1.42230644934e33 2.875 1.33864135498e33 524287.03125 4.125 493510",
            "1.42230644934e33 2.875 1.33864135498e33 524287 1.3386399623e33 524287 4.125 493510 4.1875 2.875"),
        ("overflow-far-right-high-near",
            "1.33864135498e33 524287.03125 524287 524286.9375 524278.96875 -500019.875 1.33862804712e33 -500020",
            "8.92427569986e32 524287 524287 524286.9375 524278.96875 -500019.875 1.33862804712e33 -500020 1.33864135498e33 524287"),
        ("overflow-far-left",
            "524290.125 493510 524282.09375 -500020.03125 -8.92425790447e32 -500020 -8.92425790447e32 524288.125",
            "524282.09375 -500020.03125 -8.92425790447e32 -500020 -8.92425867818e32 524287 -8.92393139778e32 524287 524290.125 493510"),
        ("overflow-top-left",
            "-6.49146974495e32 -524287.125 5.125 -524286.125 -4.125 524259.5 -6.49153473681e32 459184",
            "-5.68003602683e32 -524287 5.125 -524286.125 -4.125 524259.5 -6.49153473681e32 459184 -6.49146974495e32 -524287"),
        ("overflow-both-left",
            "524282.09375 -524283.25 -6.49112621659e32 -524287.25 -6.49119120844e32 524287 524290.125 524287.03125",
            "-6.08543082806e32 -524287 -6.49112621659e32 -524287 -6.49119120844e32 524287 524290.125 524287 524282.09375 -524283.25"),
    ] {
        for aa in ["aliased", "per"] {
            for rule in ["alt", "wind"] {
                for (phase, points) in [("original", original), ("clipped", clipped)] {
                    writeln!(s, "case fill-wide-contour-y-guard-{name}-{rule}-{aa}-{phase}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 {rule} m {points} z m 1 1 5 1 5 5 1 5 z
d2fillg 0 191 71 39 255
d2read
end");
                }
            }
        }
    }
    for (name, aa, rule, points) in [
        ("projection-overflow", "per", "wind",
            "-3.29523999684e32 76141.5246069 -1.60546365835e34 524286.96875 103157.485413 524287.03125 103155.983582 524287 z m 1 1 5 1 5 5 1 5"),
        ("recovery-outside-measured-range", "aliased", "alt",
            "197532.865866 78156.1571751 197533.139727 521021.793594 7.47087320548e37 524287.03125 1.1361860905e33 -524287"),
        ("near-edge-below-top-cut", "aliased", "alt",
            "524281.148931 7456.71435565 524279.625 480294.338031 -1.00781025065e33 524286.96875 -8.10317035812e32 -534131.346561"),
    ] {
        writeln!(s, "case fill-wide-contour-y-guard-{name}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 {rule} m {points} z
d2fillg 0 191 71 39 255
d2read
end");
    }
    writeln!(s, "case fill-wide-rect-projected-half-guard-positive-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill 1.0384594955009695e+34 -0.25 32761.5 32768 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-half-guard-positive-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill 1.0384594955009695e+34 -0.25 32761.5 32768 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-past-guard-negative-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill -5.1922575539385803e+33 -0.25 65538.4375 65536.5 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-past-guard-negative-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill -5.1922575539385803e+33 -0.25 65538.4375 65536.5 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-two-guards-positive-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill 2.5961487387524236e+33 -0.25 131076.0 131072 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-two-guards-positive-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill 2.5961487387524236e+33 -0.25 131076.0 131072 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-past-four-guards-negative-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill -1.2980718161248808e+33 -0.25 262142.4375 262144.5 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-past-four-guards-negative-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill -1.2980718161248808e+33 -0.25 262142.4375 262144.5 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-six-guards-positive-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill 8.653829129174745e+32 -0.25 393217.9375 393216 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-six-guards-positive-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill 8.653829129174745e+32 -0.25 393217.9375 393216 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-rotated-path-negative-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m 331386.875 331389.25 -1.0268359039248508e+33 331389.25 -1.0268359039248508e+33 -1130 331386.875 -1130 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-rotated-path-negative-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2path 0 alt m -1.0268359039248508e+33 -1130 331386.875 -1130 331386.875 331389.25 -1.0268359039248508e+33 331389.25 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-last-pixel-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill -6.49048248777207e+32 0 524287.0 524287.0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-last-pixel-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill -6.49048248777207e+32 0 524287.0 524287.0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-x-past-last-pixel-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill -6.49048248777207e+32 0 524287.03125 524287.0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-x-past-last-pixel-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill -6.49048248777207e+32 0 524287.03125 524287.0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-y-past-last-pixel-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m 6.49048248777207e+32 0 524286.03125 0 524286.03125 524287.03125 6.49048248777207e+32 524287.03125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-y-past-last-pixel-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2path 0 alt m 6.49048248777207e+32 0 524286.03125 0 524286.03125 524287.03125 6.49048248777207e+32 524287.03125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-compound-positive-cancel-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m 6.49048248777207e+32 0 524285.03125 0 524285.03125 524287.03125 6.49048248777207e+32 524287.03125 z m 1 1 6 1 6 6 1 6 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-compound-positive-cancel-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2path 0 alt m 6.49048248777207e+32 0 524285.03125 0 524285.03125 524287.03125 6.49048248777207e+32 524287.03125 z m 1 1 6 1 6 6 1 6 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-compound-positive-keep-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m 6.49048248777207e+32 0 524287.03125 0 524287.03125 524287.03125 6.49048248777207e+32 524287.03125 z m 1 1 6 1 6 6 1 6 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-compound-positive-keep-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2path 0 alt m 6.49048248777207e+32 0 524287.03125 0 524287.03125 524287.03125 6.49048248777207e+32 524287.03125 z m 1 1 6 1 6 6 1 6 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-scaled-finite-positive-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 2 -0.25 0.125
d2fill 1.4000868183135236e+33 1.4375 245762.4375 122879.9375 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-scaled-finite-positive-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 2 -0.25 0.125
d2fill 1.4000868183135236e+33 1.4375 245762.4375 122879.9375 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-rotated-finite-negative-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 alt m -3.461533353837452e+32 983040.0625 -3.461533353837452e+32 13.9375 245767.0625 13.9375 245767.0625 983040.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-rotated-finite-negative-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 alt m 245767.0625 13.9375 245767.0625 983040.0625 -3.461533353837452e+32 983040.0625 -3.461533353837452e+32 13.9375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-overflow-negative-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m -85070591730234615865843651857942052864 8 -85070591730234615865843651857942052864 65536.5 65538.5 65536.5 65538.5 8 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-overflow-negative-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2path 0 alt m 65538.5 8 -85070591730234615865843651857942052864 8 -85070591730234615865843651857942052864 65536.5 65538.5 65536.5 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-scaled-overflow-positive-aliased
d2target 16 16
d2clear 19 55 87 201
d2aa aliased
d2xform 2 0 0 0.5 0.25 -0.03125
d2fill 4.253529586511731e+37 17.6875 163846.03125 655360.0625 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-scaled-overflow-positive-per
d2target 16 16
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2fill 4.253529586511731e+37 17.6875 163846.03125 655360.0625 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-top-below-target-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 alt m 491516.0 491520.0 491516.0 16.5625 -6.935739345114564e+32 16.5625 -6.935739345114564e+32 491520.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-top-below-target-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 1 0 0
d2path 0 alt m 491516.0 16.5625 -6.935739345114564e+32 16.5625 -6.935739345114564e+32 491520.0 491516.0 491520.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-x-outside-keeps-companion-aliased
d2target 16 16
d2clear 19 55 87 201
d2aa aliased
d2path 0 wind m 1 1 11 1 11 11 1 11 z m -170141183460469231731687303715884105728 6.125 524287.03125 6.125 524287.03125 524287 -170141183460469231731687303715884105728 524287 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-x-outside-keeps-companion-per
d2target 16 16
d2clear 19 55 87 201
d2aa per
d2path 0 wind m 1 1 11 1 11 11 1 11 z m -170141183460469231731687303715884105728 6.125 524287.03125 6.125 524287.03125 524287 -170141183460469231731687303715884105728 524287 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-bottom-outside-cancels-fill-aliased
d2target 16 16
d2clear 19 55 87 201
d2aa aliased
d2path 0 wind m 1 1 11 1 11 11 1 11 z m 6.49048248777207e+32 6.125 524285.03125 6.125 524285.03125 524287.03125 6.49048248777207e+32 524287.03125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-upper-bottom-outside-cancels-fill-per
d2target 16 16
d2clear 19 55 87 201
d2aa per
d2path 0 wind m 1 1 11 1 11 11 1 11 z m 6.49048248777207e+32 6.125 524285.03125 6.125 524285.03125 524287.03125 6.49048248777207e+32 524287.03125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-small-bottom-far-x-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill -2.268575141898581e+38 0.53125 1152921504606846976 1.5 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-small-bottom-far-x-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill -2.268575141898581e+38 0.53125 1152921504606846976 1.5 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-past-fixed-range-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2fill -3.323120695486299e+35 1.125 8388609 1024 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-past-fixed-range-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2fill -3.323120695486299e+35 1.125 8388609 1024 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-winding-opposite-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 wind m 0.375 2.0625 3.375 2.0625 3.375 14.0625 0.375 14.0625 z m -3.245241243886035e+32 6.1875 262149.875 6.1875 262149.875 1048574.0625 -3.245241243886035e+32 1048574.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-winding-opposite-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 wind m 0.375 2.0625 3.375 2.0625 3.375 14.0625 0.375 14.0625 z m -3.245241243886035e+32 6.1875 262149.875 6.1875 262149.875 1048574.0625 -3.245241243886035e+32 1048574.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-winding-matching-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 wind m 0.375 2.0625 3.375 2.0625 3.375 14.0625 0.375 14.0625 z m -3.245241243886035e+32 1048574.0625 262149.875 1048574.0625 262149.875 6.1875 -3.245241243886035e+32 6.1875 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-winding-matching-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 wind m 0.375 2.0625 3.375 2.0625 3.375 14.0625 0.375 14.0625 z m -3.245241243886035e+32 1048574.0625 262149.875 1048574.0625 262149.875 6.1875 -3.245241243886035e+32 6.1875 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-top-past-target-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 alt m -3.245439314292321e+32 24.0625 262149.875 24.0625 262149.875 1048510.0625 -3.245439314292321e+32 1048510.0625 z m 0.375 2.0625 3.375 2.0625 3.375 14.0625 0.375 14.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-band-top-past-target-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 alt m -3.245439314292321e+32 24.0625 262149.875 24.0625 262149.875 1048510.0625 -3.245439314292321e+32 1048510.0625 z m 0.375 2.0625 3.375 2.0625 3.375 14.0625 0.375 14.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-both-out-overflow-cancels-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 2 -0.25 0.125
d2path 0 alt m -5.1923464535076515e+32 2.1875 8388608.25 2.1875 8388608.25 327679.9375 -5.1923464535076515e+32 327679.9375 z m 1.25 0.4375 7.25 0.4375 7.25 3.4375 1.25 3.4375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-both-out-overflow-cancels-per
d2target 8 12
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 wind m -3.257812524984978e+32 1048584.0625 4194304.375 1048584.0625 4194304.375 2.1875 -3.257812524984978e+32 2.1875 z m 0.375 2.0625 3.375 2.0625 3.375 22.0625 0.375 22.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-both-out-lower-band-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 wind m -6.081558396870078e+32 2.125 8388609.0 2.125 8388609.0 559532.125 -6.081558396870078e+32 559532.125 z m 1.0 1.0 7.0 1.0 7.0 7.0 1.0 7.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-both-out-lower-band-per
d2target 8 16
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 wind m -3.245185343156136e+32 4.3125 262143.875 4.3125 262143.875 1048576.5625 -3.245185343156136e+32 1048576.5625 z m 0.375 2.0625 3.375 2.0625 3.375 30.0625 0.375 30.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-both-out-upper-band-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 2 -0.25 0.125
d2path 0 wind m -6.490388868556599e+32 262143.453125 524319.25 262143.453125 524319.25 2.1875 -6.490388868556599e+32 2.1875 z m 1.25 0.4375 7.25 0.4375 7.25 3.4375 1.25 3.4375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-both-out-upper-band-per
d2target 8 16
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 1 0 0
d2path 0 alt m -6.490384226281452e+32 2.125 524320.0 2.125 524320.0 524288.0 -6.490384226281452e+32 524288.0 z m 1.0 1.0 7.0 1.0 7.0 15.0 1.0 15.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-bottom-only-height-overflow-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 2 -0.25 0.125
d2path 0 wind m -5.2049734419083624e+32 327679.9375 65536.25 327679.9375 65536.25 1.0 -5.2049734419083624e+32 1.0 z m 1.25 0.4375 7.25 0.4375 7.25 3.4375 1.25 3.4375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-bottom-only-height-overflow-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 1 0 0
d2path 0 wind m -3.270538548588832e+32 1048576.0 2.0 1048576.0 2.0 0.5 -3.270538548588832e+32 0.5 z m 1.0 1.0 7.0 1.0 7.0 7.0 1.0 7.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-bottom-only-finite-x-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 alt m -3.245161164639744e+32 1048584.0625 0.875 1048584.0625 0.875 4.3125 -3.245161164639744e+32 4.3125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-bottom-only-finite-x-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 2 0 0 0.5 0.25 -0.03125
d2path 0 alt m -3.24502460437916e+32 9.0625 0.875 9.0625 0.875 1048632.0625 -3.24502460437916e+32 1048632.0625 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-bottom-only-guard-diagonal-aliased
d2target 8 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 wind m -6.490409758794762e+32 5.0 524287.0 5.0 524287.0 524287.125 -6.490409758794762e+32 524287.125 z m 1.0 1.0 7.0 1.0 7.0 7.0 1.0 7.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-bottom-only-guard-diagonal-per
d2target 8 8
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 2 -0.25 0.125
d2path 0 wind m -6.490385773706501e+32 262143.5 524279.25 262143.5 524279.25 1.96875 -6.490385773706501e+32 1.96875 z m 1.25 0.4375 7.25 0.4375 7.25 3.4375 1.25 3.4375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-aliased-left-intercept
d2target 20 24
d2clear 19 55 87 201
d2aa aliased
d2fill 2.59868373046787e+33 2.03125 131060.734375 131072.0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-aliased-zero-intercept-upper-left
d2target 20 24
d2clear 19 55 87 201
d2aa aliased
d2fill -2.59868373046787e+33 2.03125 131071.984375 131072.0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-aliased-right-intercept
d2target 20 24
d2clear 19 55 87 201
d2aa aliased
d2fill 2.5986831114978506e+33 2.03125 131075.734375 131072.015625 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-aliased-reflected-compound-winding
d2target 32 29
d2clear 19 55 87 201
d2aa aliased
d2xform -2 0 0 0.25 0.5 0.625
d2path 0 wind m -1.357244498918945e+33 501815.96875 -62731.39453125 501815.96875 -62731.39453125 3.5 -1.357244498918945e+33 3.5 z m 2.25 1.125 7.75 1.125 7.75 10.125 2.25 10.125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-aliased-scaled-compound-upper-left
d2target 32 29
d2clear 19 55 87 201
d2aa aliased
d2xform 0.125 0 0 2 0.5 0.625
d2path 0 wind m -5.396446169383399e+33 252393.25 4038214.5 252393.25 4038214.5 -0.25 -5.396446169383399e+33 -0.25 z m 2.25 1.125 7.75 1.125 7.75 10.125 2.25 10.125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-aliased-first-row-right
d2target 20 12
d2clear 19 55 87 201
d2aa aliased
d2fill 1.2993372229587878e+33 2.03125 262153.46875 262144.46875 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-aliased-first-row-upper-left
d2target 16 16
d2clear 19 55 87 201
d2aa aliased
d2fill -1.299336913473778e+33 0.53125 262153.46875 262144.5 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-horizontal-top-rectangle
d2target 32 29
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2fill -8.776476491141895e+32 1.5 387743.15625 387757.1875 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-horizontal-top-alternate
d2target 32 29
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 alt m -8.776476491141895e+32 387757.1875 387743.15625 387757.1875 387743.15625 1.5 -8.776476491141895e+32 1.5 z m 2.25 1.125 7.75 1.125 7.75 10.125 2.25 10.125 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-horizontal-top-reflected-winding
d2target 28 21
d2clear 19 55 87 201
d2aa aliased
d2xform -2 0 0 2 -0.625 0.125
d2path 0 wind m 1.1541485203013002e+33 73731.4609375 -73747.15625 73731.4609375 -73747.15625 1.1875 1.1541485203013002e+33 1.1875 z m 2 1 10 1 10 9 2 9 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-near-intersection-aliased
d2target 7 4
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m -6.490391963406697e+32 0.734375 524287.03125 0.734375 524287.03125 524287.03125 -6.490391963406697e+32 524287.03125 z m 4 1 6 1 6 3 4 3 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-near-intersection-per
d2target 7 4
d2clear 19 55 87 201
d2aa per
d2path 0 alt m -6.490412079932336e+32 2.359375 524287.03125 2.359375 524287.03125 524287.03125 -6.490412079932336e+32 524287.03125 z m 4 1 6 1 6 3 4 3 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-numerator-rounding-aliased
d2target 7 4
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m -5.191161512776298e+32 1.828125 2.125 1.828125 2.125 655505.125 -5.191161512776298e+32 655505.125 z m 4 1 6 1 6 3 4 3 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-numerator-rounding-per
d2target 7 4
d2clear 19 55 87 201
d2aa per
d2path 0 alt m -5.191196716696165e+32 6.2343597412109375 2.125 6.2343597412109375 2.125 655505.125 -5.191196716696165e+32 655505.125 z m 4 1 6 1 6 3 4 3 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-top-past-guard-aliased
d2target 7 4
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m -5.708145389707511e+32 524287.28125 2.125 524287.28125 2.125 1120422.125 -5.708145389707511e+32 1120422.125 z m 4 1 6 1 6 3 4 3 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-top-past-guard-per
d2target 7 4
d2clear 19 55 87 201
d2aa per
d2path 0 alt m -4.170397550001637e+30 23329536.0 524287.03125 23329536.0 524287.03125 104924272.0 -4.170397550001637e+30 104924272.0 z m 4 1 6 1 6 3 4 3 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-scaled-cancels-fill
d2target 9 8
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 4 0.5 0.5
d2path 0 wind m -6.490419817057581e+32 2.937499761581421 524286.875 2.937499761581421 524286.875 131073.953125 -6.490419817057581e+32 131073.953125 z m 3.5 0.125 5.5 0.125 5.5 1.375 3.5 1.375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-height-clip-scaled-top-on-sample
d2target 9 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 4 0.5 0.5
d2path 0 alt m -2.670490829302881e+32 0.25 524286.0 0.25 524286.0 318557.96875 -2.670490829302881e+32 318557.96875 z m 3.5 0.125 5.5 0.125 5.5 1.375 3.5 1.375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-left-guard-reflected-cancels-fill
d2target 9 8
d2clear 19 55 87 201
d2aa aliased
d2xform -2 0 0 0.5 0.25 0.5
d2path 0 wind m 3.245487284468843e+32 1048573.0625 1.125 1048573.0625 1.125 93.24998474121094 3.245487284468843e+32 93.24998474121094 z m -1.875 1.0 -2.875 1.0 -2.875 11.0 -1.875 11.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-left-guard-per-primitive-cancels-fill
d2target 9 8
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 1 0 0
d2path 0 wind m -6.490536647648789e+32 12.250000953674316 -524286.6875 12.250000953674316 -524286.6875 524287.03125 -6.490536647648789e+32 524287.03125 z m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-left-guard-intersection-outside-keeps-companion
d2target 9 8
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 1 0 0
d2path 0 wind m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z m -2.0282424110761506e+31 16777216.0 -524287.0 16777216.0 -524287.0 0.5000000596046448 -2.0282424110761506e+31 0.5000000596046448 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-projected-left-guard-original-edge-outside-keeps-companion
d2target 9 8
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 alt m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z m -6.490341285236339e+32 1.5000001192092896 -524287.03125 1.5000001192092896 -524287.03125 524292.0 -6.490341285236339e+32 524292.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-horizontal-clip-right-bottom
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 alt m 2.0816831767101057e+20 1.4999998807907104 -524287.0 1.4999998807907104 -524287.0 7.5 2.0816831767101057e+20 7.5 z m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-horizontal-clip-both-top
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 alt m -4.944672086811997e+23 5.500000476837158 524287.03125 5.500000476837158 524287.03125 6.5 -4.944672086811997e+23 6.5 z m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-horizontal-clip-scaled-right-top
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 0.25 0 0 2 -0.125 0.25
d2path 0 wind m 7770923990437.994 562245.8125 20.75 562245.8125 20.75 2.625 7770923990437.994 2.625 z m 16.5 0.375 24.5 0.375 24.5 2.875 16.5 2.875 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-horizontal-clip-scaled-both-bottom
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 4 0.5 0.5
d2path 0 wind m -832638877696.5 0.6406249403953552 524286.53125 0.6406249403953552 524286.53125 1.5 -832638877696.5 1.5 z m 3.5 0.125 5.5 0.125 5.5 1.375 3.5 1.375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-horizontal-clip-scaled-left-bottom
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 4 0.5 0.5
d2path 0 wind m -189677010944.5 -0.2500000149011612 4.5625 -0.2500000149011612 4.5625 1.75 -189677010944.5 1.75 z m 3.5 0.125 5.5 0.125 5.5 1.375 3.5 1.375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-horizontal-clip-left-top
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 alt m -29252362.45835208 8.500000953674316 524286.96875 8.500000953674316 524286.96875 2.5 -29252362.45835208 2.5 z m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-horizontal-clip-lower-band-both
d2target 9 8
d2clear 19 55 87 201
d2aa aliased
d2path 0 alt m -5.191168089332757e+32 6.500000476837158 524287.03125 6.500000476837158 524287.03125 655505.125 -5.191168089332757e+32 655505.125 z m 4 1 6 1 6 3 4 3 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-finite-strip-bottom-left-aliased
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 1 0 0
d2path 0 wind m 250298415329.72028 524288.5625 1.5 524288.5625 1.5 1.5 250298415329.72028 1.5 z m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-finite-strip-bottom-right-aliased
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 4 0.5 0.5
d2path 0 alt m -993924490843943.6 131072.015625 1.0 131072.015625 1.0 0.25 -993924490843943.6 0.25 z m 3.5 0.125 5.5 0.125 5.5 1.375 3.5 1.375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-finite-strip-both-x-per
d2target 12 11
d2clear 19 55 87 201
d2aa per
d2xform 0.25 0 0 2 -0.125 0.25
d2path 0 alt m 8.975447956843951e+35 1.40625 -3390480625767.201 1.40625 -3390480625767.201 3.625 8.975447956843951e+35 3.625 z m 16.5 0.375 24.5 0.375 24.5 2.875 16.5 2.875 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-finite-strip-bottom-per
d2target 12 11
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 1 0 0
d2path 0 wind m 26654697.694438994 4.5 6.5625 4.5 6.5625 524287.25 26654697.694438994 524287.25 z m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-finite-strip-both-y-aliased
d2target 12 11
d2clear 19 55 87 201
d2aa aliased
d2xform 1 0 0 4 0.5 0.5
d2path 0 wind m -7.768581377863696e+30 316620.71875 4.0 316620.71875 4.0 -316620.9375 -7.768581377863696e+30 -316620.9375 z m 3.5 0.125 5.5 0.125 5.5 1.375 3.5 1.375 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case fill-wide-rect-finite-strip-both-y-per
d2target 12 11
d2clear 19 55 87 201
d2aa per
d2xform 1 0 0 1 0 0
d2path 0 alt m -2.947586299460025e+18 -524287.03125 6.5625 -524287.03125 6.5625 524294.75 -2.947586299460025e+18 524294.75 z m 4.0 1.0 6.0 1.0 6.0 6.0 4.0 6.0 z
d2fillg 0 191 71 39 255
d2read
end");
    writeln!(s, "case tess-centered-tolerance-vertical-ellipse
d2ell 0 8796093022208 0 33554432 2199023255552
d2tess 0 8589934592.0
end");
    writeln!(s, "case tess-centered-tolerance-larger-ellipse
d2ell 0 8796093022208 0 33554432 17592186044416
d2tess 0 68719476736.0
end");
    writeln!(s, "case tess-centered-tolerance-sheared-round-rectangle
d2rrect 0 -1.25 -1 1.25 1 .4 .75
d2xf 1 0 274877906944 1374389534720.0 -68719476736.0 2199023255552 8796093022208 0
d2tess 1 68719476736.0
end");
    writeln!(s, "case tess-centered-tolerance-negative-short-axis-offset
d2ell 0 0 -17592186044416 1099511627776 2147483648
d2tess 0 34359738368.0
end");
    writeln!(s, "case tess-centered-tolerance-long-axis-offset
d2ell 0 4398046511104 0 1099511627776 137438953472
d2tess 0 2147483648.0
end");
    writeln!(s, "case tess-centered-tolerance-sheared-two-axis-offset
d2rrect 0 -1.25 -1 1.25 1 .4 .75
d2xf 1 0 2799966955831.324 -206396741708.98053 -1395460334665.15 387243212338.72046 1795521121945.4216 1612816180304.8594
d2tess 1 19761084689.527668
end");
    writeln!(s, "case tess-centered-tolerance-before-subdivision-threshold
d2ell 0 0 8796093022208 2199023255552 2147483648
d2tess 0 246134061653.8194
end");
    writeln!(s, "case tess-centered-tolerance-after-subdivision-threshold
d2ell 0 0 8796093022208 2199023255552 2147483648
d2tess 0 246467504363.2672
end");
    // Adjacent f32 bounds bracketing the fixed scanner's padded 2^48 limit at scale 64.
    let fixed_limit = [2_932_030_832_640_i64, 2_932_031_094_784];
    for (name, radius, other, tolerance) in [
        ("minor-coarse", 1 << 30, 1_i64 << 41, 1_i64 << 37),
        ("minor-fine", 1 << 30, 1 << 41, 1 << 35),
        ("major-coarse", 1 << 39, 1 << 38, 1 << 35),
        ("major-fine", 1 << 39, 1 << 38, 1 << 31),
        ("same-count", 1 << 32, 1 << 40, 1 << 36),
    ] {
        for (side, sign) in [("negative", -1), ("positive", 1)] {
            for (phase, bound) in ["fixed", "centered"].into_iter().zip(fixed_limit) {
                let center = bound.saturating_sub(radius).saturating_mul(sign);
                for (axis, ellipse) in [
                    ("x", format!("{center} 0 {radius} {other}")),
                    ("y", format!("0 {center} {other} {radius}")),
                ] {
                    writeln!(s, "case tess-workspace-boundary-{name}-{axis}-{side}-{phase}
d2ell 0 {ellipse}
d2bounds 0
d2simp 0 cubics
d2tess 0 {tolerance}
end");
                }
            }
        }
    }
    // At this offset the projected short axis contains few f32 values.
    for (name, tolerance) in [("coarse", 1_i64 << 42), ("fine", 1_i64 << 40)] {
        let (radius, other) = (1_i64 << 31, 1_i64 << 47);
        for (side, center) in [("negative", -(1_i64 << 51)), ("positive", 1_i64 << 51)] {
            for (axis, ellipse) in [
                ("x", format!("{center} 0 {radius} {other}")),
                ("y", format!("0 {center} {other} {radius}")),
            ] {
                writeln!(s, "case tess-workspace-short-axis-{name}-{axis}-{side}
d2ell 0 {ellipse}
d2bounds 0
d2simp 0 cubics
d2tess 0 {tolerance}
end");
            }
        }
    }
    for (name, path, ops) in [
        ("fixed-control", "d2path 0 alt m -1099511627776 -0.0068359375 2199023255552 0.0126953125 1099511627776 0.0029296875 z", "d2tess 0 .25"),
        ("centered-x", "d2path 0 alt m -2199023255552 -2.6702880859375e-05 4398046511104 4.9591064453125e-05 2199023255552 1.1444091796875e-05 z", "d2tess 0 .25\nd2outline 0 .25\nd2area 0 .25"),
        ("centered-y", "d2path 0 alt m -2.6702880859375e-05 -2199023255552 4.9591064453125e-05 4398046511104 1.1444091796875e-05 2199023255552 z", "d2tess 0 .25"),
        ("shifted-negative-short-axis", "d2path 0 alt m -72057594037927936 -0.00189208984375 1.4411518807585587e+17 -0.00067138671875 72057594037927936 -0.00128173828125 z", "d2tess 0 .25"),
        ("shifted-positive-short-axis", "d2path 0 alt m 0.0166015625 -4.9517601571415211e+27 0.0361328125 9.9035203142830422e+27 0.0263671875 4.9517601571415211e+27 z", "d2tess 0 .25"),
        ("crossing", "d2path 0 alt m 9.007199254740992e+17 -0.25 1.080863910568919e+18 -0.125 2.1617278211378381e+17 -0.203125 8.2866233143617126e+17 -0.2109375 5.4043195528445952e+17 -0.0234375 z", "d2tess 0 0.25"),
        ("cubic", "d2path 0 wind m 9.5073795017117205e+29 -0.00341796875 c 1.1884224377139651e+29 -0.001220703125 1.1488083564568329e+30 0.000244140625 7.1305346262837904e+29 0.00341796875 7.9228162514264338e+28 -0.002685546875 z", "d2tess 0 9.9035203142830422e+27"),
        ("hollow", "d2path 0 alt m -281474976710656 -0.00042724609375 562949953421312 0.00079345703125 281474976710656 0.00018310546875 z h -281474976710656 .0078125 562949953421312 .0078125 562949953421312 .01171875 z", "d2tess 0 .25"),
    ] {
        writeln!(s, "case tess-workspace-minimum-extent-{name}
{path}
{ops}
end");
    }
    // Pair union and intersection of the same centered ellipse under rank-one transforms.
    let mixed_combine: [(&str, [u32; 2], [i64; 4], i64); 12] = [
        ("modeled-fine-falling", [3, 5], [4_398_046_511_104, -2_199_023_255_552, 2_199_023_255_552, -1_099_511_627_776], 34_359_738_368),
        ("modeled-coarse-rising", [3, 5], [4_398_046_511_104, 2_199_023_255_552, 2_199_023_255_552, 1_099_511_627_776], 549_755_813_888),
        ("modeled-steep-rising", [3, 5], [4_398_046_511_104, 8_796_093_022_208, 2_199_023_255_552, 4_398_046_511_104], 549_755_813_888),
        ("modeled-steep-falling", [3, 5], [4_398_046_511_104, -8_796_093_022_208, 2_199_023_255_552, -4_398_046_511_104], 549_755_813_888),
        ("modeled-tall-radii-swapped", [5, 3], [4_398_046_511_104, 8_796_093_022_208, 2_199_023_255_552, 4_398_046_511_104], 137_438_953_472),
        ("modeled-circle", [4, 4], [4_398_046_511_104, 8_796_093_022_208, 2_199_023_255_552, 4_398_046_511_104], 274_877_906_944),
        ("modeled-axis-weights-swapped", [4, 4], [2_199_023_255_552, 4_398_046_511_104, 4_398_046_511_104, 8_796_093_022_208], 274_877_906_944),
        ("modeled-negative-axis-weight", [5, 3], [17_592_186_044_416, 35_184_372_088_832, -8_796_093_022_208, -17_592_186_044_416], 274_877_906_944),
        ("split-steep-rising", [3, 5], [4_398_046_511_104, 8_796_093_022_208, 2_199_023_255_552, 4_398_046_511_104], 274_877_906_944),
        ("split-steep-falling", [3, 5], [4_398_046_511_104, -8_796_093_022_208, 2_199_023_255_552, -4_398_046_511_104], 274_877_906_944),
        ("open-shallow-fine", [5, 3], [4_398_046_511_104, -2_199_023_255_552, 2_199_023_255_552, -1_099_511_627_776], 34_359_738_368),
        ("open-opposite-axis-weights", [4, 4], [17_592_186_044_416, -35_184_372_088_832, -8_796_093_022_208, 17_592_186_044_416], 2_199_023_255_552),
    ];
    for (name, [rx, ry], [x, y, z, w], tol) in mixed_combine {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-centered-mixed-{name}-{op}
d2ell 0 0 0 {rx} {ry}
d2xf 1 0 {x} {y} {z} {w} 0 0
d2combine 1 1 {op} {tol}
end");
        }
    }
    for (name, [rx, ry], [sx, sy], [a, b, c, d, x, y], tol, equivalent) in [
        ("nonuniform", [1.125, 2.0], [0.25, 4.0], [2_164_663_517_184i64, 2_164_663_517_184, -75_161_927_680, -75_161_927_680, 240_518_168_576, 240_518_168_576], 34_359_738_368i64, false),
        ("balanced", [4.25, 4.25], [0.5, 0.5], [-309_237_645_312, -309_237_645_312, 309_237_645_312, 309_237_645_312, 962_072_674_304, 687_194_767_360], 446_676_598_784, false),
        ("equivalent", [1.75, 4.125], [8.0, 2.0], [77_309_411_328, -42_949_672_960, 2_164_663_517_184, -1_202_590_842_880, 2_748_779_069_440, -549_755_813_888], 240_518_168_576, true),
        ("reflected-equivalent", [2.0, 1.375], [4.0, 8.0], [1_202_590_842_880, -721_554_505_728, 944_892_805_120, -566_935_683_072, -1_099_511_627_776, 7_696_581_394_432], 2_370_821_947_392, true),
    ] {
        let input = format!("d2ell 0 0 0 {rx} {ry}
d2xf 2 0 {sx} 0 0 {sy} 0 0
d2xf 1 2 {a} {b} {c} {d} {x} {y}");
        writeln!(s, "case outline-centered-nested-{name}
{input}
d2outline 1 {tol}
end");
        for op in ["union", "intersect", "xor", "exclude"] {
            writeln!(s, "case combine-centered-nested-{name}-{op}\n{input}");
            if equivalent {
                writeln!(s, "d2ell 2 0 0 {} {}\nd2xf 3 2 {a} {b} {c} {d} {x} {y}", rx * sx, ry * sy);
            }
            writeln!(s, "d2combine 1 {} {op} {tol}\nend", if equivalent { 3 } else { 1 });
        }
    }
    // Preserve both terminal outcomes for a complete span doubled by a clipped span.
    for (name, geometry, other, tol) in [
        ("nested-scaled-line", "d2ell 0 0 0 4.25 2.625
d2xf 2 0 0.25 0 0 4 0 0
d2xf 1 2 -8658654068736.0 -8658654068736.0 -661424963584.0 -661424963584.0 -274877906944.0 -1924145348608.0", 1, "412316860416.0"),
        ("nested-reflected-cubic", "d2ell 0 0 0 5.209476615023374 6.098956984981552
d2xf 2 0 0 1 -1 0 0 0
d2xf 1 2 -1683627180032.0 -3367254360064.0 -4329327034368.0 -8658654068736.0 -274877906944.0 4879082848256.0", 1, "913307012374.9248"),
        ("equivalent-line", "d2ell 0 0 0 3.3019695293696922 3.146476939798428
d2xf 1 0 -3298534883328.0 -3298534883328.0 1649267441664.0 1649267441664.0 1471996037971.626 3049194913870.8755
d2ell 2 0 0 6.6039390587393845 6.292953879596856
d2xf 3 2 -1649267441664.0 -1649267441664.0 824633720832.0 824633720832.0 1471996037971.626 3049194913870.8755", 3, "521026518191.4323"),
        ("equivalent-translated-cubic", "d2ell 0 0 0 1.9722878011522436 4.2519104299840835
d2xf 2 0 4 0 0 2 0 0
d2xf 1 2 -330712481792.0 -330712481792.0 841813590016.0 841813590016.0 -962072674304.0 -558345748480.0
d2ell 2 0 0 7.889151204608974 8.503820859968167
d2xf 3 2 -330712481792.0 -330712481792.0 841813590016.0 841813590016.0 -962072674304.0 -558345748480.0", 3, "408863888265.65717"),
        ("isolated-line", "d2ell 0 0 0 4.790196465843332 2.890484754073961
d2xf 2 0 8 0 0 0.25 0 0
d2xf 1 2 35433480192.0 -35433480192.0 -927712935936.0 927712935936.0 396237845613.94617 6374920451.118307
d2ell 2 0 0 38.321571726746654 0.7226211885184902
d2xf 3 2 35433480192.0 -35433480192.0 -927712935936.0 927712935936.0 396237845613.94617 6374920451.118307", 3, "18575901555.425194"),
        ("isolated-cubic", "d2ell 0 0 0 4.032849872131039 3.8659618232569994
d2xf 2 0 1.5520401268025013 0 0 0.5 0 0
d2xf 1 2 -1549690400540.8245 -1549690400540.8245 12369505812480.0 12369505812480.0 1195898789708.8235 3907971808274.838", 1, "1137329905450.988"),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-centered-terminal-{name}-{op}
{geometry}
d2combine 1 {other} {op} {tol}
end");
        }
    }
    for (name, paths, tol) in [
        ("simple", "d2path 0 alt m -4096 -14336 -4096 -16384 c -4096 16384 -4096 18432 -4096 4096 -4096 3072 z
d2path 1 alt m -4096 -14336 -4096 -16384 c -4096 16384 -4096 18432 -4096 4096 -4096 3072 z", "8192"),
        ("winding-duplicate", "d2path 0 wind m -112 -112 -112 -240 c -112 320 -112 464 -112 112 -112 -96 z
d2path 1 wind m -112 -112 -112 -240 c -112 320 -112 464 -112 112 -112 112 -112 112 -112 -96 z", "128"),
        ("alternate-duplicate", "d2path 0 alt m -528 -544 -512 -528 c -160 -176 -64 -80 -288 -304 -512 -528 z
d2path 1 alt m -528 -544 -512 -528 c -160 -176 -64 -80 -288 -304 -288 -304 -288 -304 -512 -528 z", "128"),
        ("oblique-wide", "d2path 0 alt m -90194313216 8589934592 -34359738368 64424509440 c 124554051584 223338299392 77309411328 176093659136 -146028888064 -47244640256 -103079215104 -4294967296 z
d2path 1 alt m -90194313216 8589934592 -34359738368 64424509440 c 124554051584 223338299392 77309411328 176093659136 -146028888064 -47244640256 -103079215104 -4294967296 z", "8589934592"),
        ("wide-repeated", "d2path 0 wind m 4503599627370496 -11821949021847552 7881299347898368 -15199648742375424 c -3940649673949184 -3377699720527872 -7881299347898368 562949953421312 -1688849860263936 -5629499534213120 3940649673949184 -11258999068426240 z
d2path 1 wind m 4503599627370496 -11821949021847552 7881299347898368 -15199648742375424 c -3940649673949184 -3377699720527872 -7881299347898368 562949953421312 -1688849860263936 -5629499534213120 3940649673949184 -11258999068426240 3940649673949184 -11258999068426240 z", "2881270793408835.5"),
        ("reflected", "d2path 0 alt m -0.0322265625 -0.0087890625 -0.0322265625 -0.0087890625 c -0.0107421875 -0.0087890625 -0.005859375 -0.0087890625 -0.0185546875 -0.0087890625 -0.0400390625 -0.0087890625 z
d2path 1 alt m -0.0322265625 -0.0087890625 -0.0322265625 -0.0087890625 c -0.0107421875 -0.0087890625 -0.005859375 -0.0087890625 -0.0185546875 -0.0087890625 -0.0400390625 -0.0087890625 -0.0400390625 -0.0087890625 -0.0322265625 -0.0087890625 z", "0.005155975866775824"),
    ] {
        for (op, left, right) in [("union", 0, 1), ("intersect", 1, 0)] {
            writeln!(s, "case combine-collinear-cubic-leading-{name}-{op}
{paths}
d2combine {left} {right} {op} {tol}
end");
        }
    }
    for (name, paths, tol, left, right) in [
        ("entry", "d2path 0 alt m -528 -544 -520 -536 -512 -528 c -160 -176 -64 -80 -288 -304 -512 -528 z
d2path 1 alt m -528 -544 -512 -528 c -160 -176 -64 -80 -288 -304 -288 -304 -288 -304 -512 -528 z", "128", 0, 1),
        ("exit", "d2path 0 wind m -112 -112 -112 -240 c -112 320 -112 464 -112 112 -112 -96 z
d2path 1 wind m -112 -112 -112 -240 c -112 320 -112 464 -112 112 -112 112 -112 112 -112 8 -112 -96 z", "128", 0, 1),
        ("closure", "d2path 0 wind m -11 5 -10 5 c 20 5 26 5 8 5 2 5 -4.5 5 z
d2path 1 wind m -11 5 -10 5 c 20 5 26 5 8 5 8 5 8 5 8 5 2 5 z", "6", 1, 0),
        ("oblique-wide", "d2path 0 alt m -90194313216 8589934592 -34359738368 64424509440 c 124554051584 223338299392 77309411328 176093659136 -146028888064 -47244640256 -103079215104 -4294967296 z
d2path 1 alt m -90194313216 8589934592 -62277025792 36507222016 -34359738368 64424509440 c 124554051584 223338299392 77309411328 176093659136 -146028888064 -47244640256 -103079215104 -4294967296 z", "8589934592", 0, 1),
        ("winding-wide", "d2path 0 wind m -1099511627776 -3848290697216 -1099511627776 -3848290697216 c 6322191859712 3573412790272 9895604649984 7146825580544 1924145348608 -824633720832 -549755813888 -3298534883328 z
d2path 1 wind m -1099511627776 -3848290697216 -1099511627776 -3848290697216 c 6322191859712 3573412790272 9895604649984 7146825580544 1924145348608 -824633720832 1924145348608 -824633720832 1924145348608 -824633720832 1924145348608 -824633720832 -549755813888 -3298534883328 -824633720832 -3573412790272 z", "1649267441664", 0, 1),
    ] {
        for (op, a, b) in [("union", left, right), ("intersect", right, left)] {
            writeln!(s, "case combine-collinear-segmented-{name}-{op}
{paths}
d2combine {a} {b} {op} {tol}
end");
        }
    }
    for (name, paths, tol) in [
        ("lines-wide", "d2path 0 alt m 0 1677721600 0 1811939328 c 0 3892314112 0 3690987520 0 603979776 0 536870912 c 0 251658240 0 1392508928 0 1677721600 z
d2path 1 alt m 0 1677721600 0 1811939328 c 0 3892314112 0 3690987520 0 603979776 0 603979776 0 603979776 0 536870912 c 0 251658240 0 1392508928 0 1677721600 z", "201326592"),
        ("lines-winding", "d2path 0 wind m -603979776 -402653184 -536870912 -402653184 c 1409286144 -402653184 536870912 -402653184 -1207959552 -402653184 -1811939328 -402653184 c -1509949440 -402653184 -905969664 -402653184 -603979776 -402653184 z
d2path 1 wind m -603979776 -402653184 -536870912 -402653184 c 1409286144 -402653184 536870912 -402653184 -1207959552 -402653184 -1207959552 -402653184 -1207959552 -402653184 -1207959552 -402653184 -1811939328 -402653184 c -1509949440 -402653184 -905969664 -402653184 -603979776 -402653184 z", "134217728"),
        ("leading", "d2path 0 alt m -469762048 67108864 -469762048 67108864 c -469762048 -1946157056 -469762048 -1006632960 -469762048 1879048192 c -469762048 1627389952 -469762048 1124073472 -469762048 872415232 z
d2path 1 alt m -469762048 67108864 -469762048 67108864 c -469762048 -1946157056 -469762048 -1006632960 -469762048 1879048192 c -469762048 1627389952 -469762048 1124073472 -469762048 872415232 z", "33554432.0"),
        ("leading-repeated", "d2path 0 wind m 1006632960 -1006632960 1006632960 -1006632960 c 1006632960 738197504 1006632960 134217728 1006632960 -2751463424 1006632960 -2147483648 c 1006632960 -1862270976 1006632960 -1291845632 1006632960 -1006632960 z
d2path 1 wind m 1006632960 -1006632960 1006632960 -1006632960 c 1006632960 738197504 1006632960 134217728 1006632960 -2751463424 1006632960 -2751463424 1006632960 -2751463424 1006632960 -2147483648 c 1006632960 -1862270976 1006632960 -1291845632 1006632960 -1006632960 z", "268435456"),
        ("three-cubics", "d2path 0 alt m -133143986176 -38654705664 -47244640256 -38654705664 c 17179869184 -38654705664 -98784247808 -38654705664 124554051584 -38654705664 c 109521666048 -38654705664 79456894976 -38654705664 64424509440 -38654705664 c 34359738368 -38654705664 -25769803776 -38654705664 -55834574848 -38654705664 -55834574848 -38654705664 -94489280512 -38654705664 z
d2path 1 alt m -133143986176 -38654705664 -47244640256 -38654705664 c 17179869184 -38654705664 -98784247808 -38654705664 124554051584 -38654705664 c 109521666048 -38654705664 79456894976 -38654705664 64424509440 -38654705664 c 34359738368 -38654705664 -25769803776 -38654705664 -55834574848 -38654705664 -55834574848 -38654705664 -94489280512 -38654705664 z", "1073741824"),
        ("three-with-segmentation", "d2path 0 wind m 188978561024 107374182400 197568495616 107374182400 c 223338299392 107374182400 124554051584 107374182400 253403070464 107374182400 c 201863462912 107374182400 38654705664 107374182400 201863462912 107374182400 c 85899345920 107374182400 30064771072 107374182400 188978561024 107374182400 98784247808 107374182400 z
d2path 1 wind m 188978561024 107374182400 197568495616 107374182400 c 223338299392 107374182400 124554051584 107374182400 253403070464 107374182400 c 201863462912 107374182400 38654705664 107374182400 201863462912 107374182400 c 85899345920 107374182400 30064771072 107374182400 188978561024 107374182400 188978561024 107374182400 98784247808 107374182400 143881404416 107374182400 z", "103079215104"),
    ] {
        for (op, left, right) in [("union", 0, 1), ("intersect", 1, 0)] {
            writeln!(s, "case combine-collinear-cubic-sequence-{name}-{op}
{paths}
d2combine {left} {right} {op} {tol}
end");
        }
    }
    let straight_overlap_path = "1.5 1.5 -8 -8 c -9.5 -9.5 -7.5 -7.5 -3.5 -3.5 6 6";
    let centered_overlap_path = "-39845888 -375390208 -2214592512 -2550136832 c -2852126720 -3187671040 -1862270976 -2197815296 -805306368 -1140850688 1644167168 1308622848";
    let close = " 1.5 1.5";
    let centered_close = " -39845888 -375390208";
    for (name, path, left_close, right_close, tol) in [
        ("line-tail", straight_overlap_path, close, close, "0.0625"),
        ("cubic-tail", straight_overlap_path, close, close, "0.25"),
        ("centered", centered_overlap_path, centered_close, centered_close, "268435456"),
        ("implicit-close", straight_overlap_path, "", "", "0.0625"),
        ("mixed-close", centered_overlap_path, "", centered_close, "268435456"),
    ] {
        writeln!(s, "case combine-collinear-straight-overlap-{name}
d2path 0 alt m {path}{left_close} z
d2path 1 alt m {path}{right_close} z
d2combine 0 1 union {tol}
d2combine 1 0 union {tol}
d2combine 0 1 intersect {tol}
d2combine 1 0 intersect {tol}
end");
    }
    writeln!(s, "case combine-collinear-straight-overlap-marker-mixed-close
d2path 0 alt m -0.03118896484375 -0.0579833984375 -0.04931640625 -0.09423828125 c -0.0625 -0.12060546875 -0.044921875 -0.08544921875 -0.03759765625 -0.07080078125 -0.03759765625 -0.07080078125 -0.03759765625 -0.07080078125 -0.0205078125 -0.03662109375 z
d2path 1 alt m -0.03118896484375 -0.0579833984375 -0.04931640625 -0.09423828125 c -0.0625 -0.12060546875 -0.044921875 -0.08544921875 -0.03759765625 -0.07080078125 -0.03759765625 -0.07080078125 -0.03759765625 -0.07080078125 -0.03759765625 -0.07080078125 -0.0205078125 -0.03662109375 -0.03118896484375 -0.0579833984375 z
d2combine 0 1 union 0.0029296875
d2combine 1 0 intersect 0.0029296875
end");
    writeln!(s, "case combine-collinear-straight-overlap-marker-snapped
d2path 0 alt m -0.482421875 -1.01171875 -0.703125 -1.453125 c -0.8828125 -1.8125 -0.6064453125 -1.259765625 -0.53125 -1.109375 -0.5312500596046448 -1.109375 -0.3359375 -0.71875 -0.482421875 -1.01171875 z
d2path 1 alt m -0.482421875 -1.01171875 -0.703125 -1.453125 c -0.8828125 -1.8125 -0.6064453125 -1.259765625 -0.53125 -1.109375 -0.53125 -1.1093751192092896 -0.3359375 -0.71875 -0.482421875 -1.01171875 z
d2combine 0 1 union 0.046875
d2combine 1 0 intersect 0.046875
end");
    writeln!(s, "case combine-collinear-straight-overlap-marker-return-vertex
d2path 0 alt m 6.5 3.0 -29.5 -15.0 c -34.0 -17.25 -27.0 -13.75 -10.0 -5.25 27.0 13.25 27.0 13.25 6.5 3.0 z
d2path 1 alt m 6.5 3.0 -29.5 -15.0 c -34.0 -17.25 -27.0 -13.75 -10.0 -5.25 27.0 13.25 6.5 3.0 z
d2combine 0 1 union 2.0
d2combine 1 0 union 2.0
d2combine 0 1 intersect 2.0
d2combine 1 0 intersect 2.0
end");
    writeln!(s, "case combine-collinear-straight-overlap-marker-repeated-start
d2path 0 alt m -0.21875 -0.0703125 -0.21875 -0.0703125 -0.4296875 -0.17578125 c -0.4921875 -0.20703125 -0.3984375 -0.16015625 -0.296875 -0.109375 -0.296875 -0.109375 -0.296875 -0.109375 -0.1171875 -0.01953125 -0.21875 -0.0703125 z
d2path 1 alt m -0.21875 -0.0703125 -0.21875 -0.0703125 -0.21875 -0.0703125 -0.21875 -0.0703125 -0.4296875 -0.17578125 c -0.4921875 -0.20703125 -0.3984375 -0.16015625 -0.296875 -0.109375 -0.296875 -0.109375 -0.296875 -0.109375 -0.296875 -0.109375 -0.296875 -0.109375 -0.1171875 -0.01953125 -0.21875 -0.0703125 z
d2combine 0 1 union 0.00390625
d2combine 1 0 union 0.00390625
d2combine 0 1 intersect 0.00390625
d2combine 1 0 intersect 0.00390625
end");
    writeln!(s, "case combine-collinear-straight-overlap-cubic-entry-repeat-line-tail
d2path 0 alt m 1.5 1.5 -8 -8 c -9.5 -9.5 -7.5 -7.5 -3.5 -3.5 6 6 1.5 1.5 z
d2path 1 alt m 1.5 1.5 -8 -8 -8 -8 c -9.5 -9.5 -7.5 -7.5 -3.5 -3.5 6 6 1.5 1.5 z
d2combine 0 1 union 0.0625
d2combine 1 0 union 0.0625
d2combine 0 1 intersect 0.0625
d2combine 1 0 intersect 0.0625
end");
    writeln!(s, "case combine-collinear-straight-overlap-cubic-entry-repeat-matched-end-markers
d2path 0 alt m 0.04296875 0.03125 -0.25390625 -0.265625 -0.25390625 -0.265625 -0.25390625 -0.265625 -0.25390625 -0.265625 c -0.2890625 -0.30078125 -0.2578125 -0.26953125 -0.12109375 -0.1328125 -0.12109375 -0.1328125 0.18359375 0.171875 0.04296875 0.03125 z
d2path 1 alt m 0.04296875 0.03125 -0.25390625 -0.265625 -0.25390625 -0.265625 -0.25390625 -0.265625 -0.25390625 -0.265625 c -0.2890625 -0.30078125 -0.2578125 -0.26953125 -0.12109375 -0.1328125 -0.12109375 -0.1328125 0.18359375 0.171875 0.04296875 0.03125 z
d2combine 0 1 union 0.0078125
d2combine 1 0 union 0.0078125
d2combine 0 1 intersect 0.0078125
d2combine 1 0 intersect 0.0078125
end");
    // The two paths differ by a zero-length line just after the cubic.
    let folded_paths = "d2path 0 alt m 1.5 1.5 -8 -8 c -9.5 -9.5 -7.5 -7.5 -3.5 -3.5 6 6 1.5 1.5 z
d2path 1 alt m 1.5 1.5 -8 -8 c -9.5 -9.5 -7.5 -7.5 -3.5 -3.5 -3.5 -3.5 6 6 1.5 1.5 z";
    for (i, tol) in ["0.0625", "0.25"].into_iter().enumerate() {
        writeln!(s, "case combine-collinear-cubic-asymmetric-marker-order-{i}
{folded_paths}
d2bounds 0
d2bounds 1
d2outline 0 {tol}
d2outline 1 {tol}
d2combine 0 1 union {tol}
d2combine 1 0 union {tol}
d2combine 0 1 intersect {tol}
d2combine 1 0 intersect {tol}
end");
    }
    writeln!(s, "case combine-collinear-cubic-asymmetric-marker-order-multiple-parts
d2path 0 alt m 304 208 -912 -400 c -1120 -504 -880 -384 -400 -144 880 496 304 208 z
d2path 1 alt m 304 208 -912 -400 c -1120 -504 -880 -384 -400 -144 -400 -144 880 496 304 208 z
d2outline 0 8.0
d2outline 1 8.0
d2combine 0 1 union 8.0
d2combine 1 0 union 8.0
d2combine 0 1 intersect 8.0
d2combine 1 0 intersect 8.0
end");
    writeln!(s, "case combine-collinear-cubic-asymmetric-marker-multiple-reverse-overlaps-even
d2path 0 alt m 512 1120 -1920 -3744 c -2176 -4256 -1696 -3296 -928 -1760 1664 3424 512 1120 z
d2path 1 alt m 512 1120 -1920 -3744 c -2176 -4256 -1696 -3296 -928 -1760 -928 -1760 1664 3424 512 1120 z
d2outline 0 64.0
d2outline 1 64.0
d2combine 0 1 union 64.0
d2combine 1 0 union 64.0
d2combine 0 1 intersect 64.0
d2combine 1 0 intersect 64.0
end");
    writeln!(s, "case combine-collinear-cubic-asymmetric-marker-multiple-reverse-overlaps-odd
d2path 0 alt m 480 1056 -1920 -3744 c -2176 -4256 -1696 -3296 -928 -1760 1664 3424 480 1056 z
d2path 1 alt m 480 1056 -1920 -3744 c -2176 -4256 -1696 -3296 -928 -1760 -928 -1760 1664 3424 480 1056 z
d2outline 0 63
d2outline 1 63
d2combine 0 1 union 63
d2combine 1 0 union 63
d2combine 0 1 intersect 63
d2combine 1 0 intersect 63
end");
    writeln!(s, "case combine-collinear-cubic-asymmetric-marker-multiple-reverse-overlaps-even-holdout
d2path 0 alt m 488 413 -752 -1912 c -880 -2152 -640 -1702 -257.5 -984.8125 1085.5 1533.3125 488 413 z
d2path 1 alt m 488 413 -752 -1912 c -880 -2152 -640 -1702 -257.5 -984.8125 -257.5 -984.8125 1085.5 1533.3125 488 413 z
d2outline 0 32.5
d2outline 1 32.5
d2combine 0 1 union 32.5
d2combine 1 0 union 32.5
d2combine 0 1 intersect 32.5
d2combine 1 0 intersect 32.5
end");
    writeln!(s, "case combine-collinear-cubic-asymmetric-marker-multiple-reverse-overlaps-odd-swapped-holdout
d2path 0 alt m 1152 3520 -8576 -15936 c -9600 -17984 -7708 -14200 -4608 -8000 -4608 -8000 5760 12736 1152 3520 z
d2path 1 alt m 1152 3520 -8576 -15936 c -9600 -17984 -7708 -14200 -4608 -8000 5760 12736 1152 3520 z
d2outline 0 248
d2outline 1 248
d2combine 0 1 union 248
d2combine 1 0 union 248
d2combine 0 1 intersect 248
d2combine 1 0 intersect 248
end");
    writeln!(s, "case combine-centered-split-two-short-runs-holdout
d2ell 0 0 0 3.125 5.25
d2xf 1 0 17592186044416.0 8796093022208.0 8796093022208.0 4398046511104.0 0.0 0.0
d2combine 1 1 intersect 549755813888.0
end");
    writeln!(s, "case combine-centered-split-exchanged-axis
d2ell 0 0 0 3 5
d2xf 1 0 8796093022208 -4398046511104 4398046511104 -2199023255552.0 0 0
d2combine 1 1 union 274877906944.0
end");
    writeln!(s, "case combine-centered-split-exchanged-axis-intersect
d2ell 0 0 0 3 5
d2xf 1 0 8796093022208 -4398046511104 4398046511104 -2199023255552.0 0 0
d2combine 1 1 intersect 274877906944.0
end");
    for (name, ellipse, transform, second, tol) in [
        (
            "wide-one-ulp",
            "0 0 8 1",
            "549755813888.0 -274877906944.0 137438953472.0 0xd17fffff 824633720832.0 -137438953472.0",
            1,
            "34359738368.0",
        ),
        (
            "tall-one-ulp",
            "0 0 1 8",
            "4398046511104.0 8796093022208.0 1099511627776.0 0x53ffffff 6597069766656.0 -1099511627776.0",
            1,
            "68719476736.0",
        ),
        (
            "circle-two-ulps",
            "0 0 4 4",
            "211106232532992.0 105553116266496.0 -52776558133248.0 0xd5c00002 -316659348799488.0 211106232532992.0",
            1,
            "2199023255552.0",
        ),
        (
            "wide-two-ulps",
            "0 0 8 1",
            "549755813888.0 -274877906944.0 137438953472.0 0xd17ffffe -824633720832.0 549755813888.0",
            1,
            "8589934592.0",
        ),
        (
            "reflected-two-ulps",
            "0 0 8 1",
            "3298534883328.0 1649267441664.0 -824633720832.0 0xd2bffffe -4947802324992.0 3298534883328.0",
            1,
            "274877906944.0",
        ),
        (
            "distinct-slots",
            "0.0 0.0 8 1",
            "1843779469312.0 2580227031040.0 -3888174333952.0 0xd49e5c1a -499255632549.6378 0.0",
            2,
            "230472440621.30637",
        ),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-centered-ellipse-near-crossing-{name}-{op}
d2ell 0 {ellipse}
d2xf 1 0 {transform}");
            if second == 2 {
                writeln!(s, "d2xf 2 0 {transform}");
            }
            writeln!(s, "d2bounds 1
d2combine 1 {second} {op} {tol}
end");
        }
    }
    for (name, ellipse, transform, tol) in [
        (
            "wide-one-ulp",
            "0 0 8 1",
            "549755813888.0 -274877906944.0 137438953472.0 0xd17fffff 824633720832.0 -137438953472.0",
            "34359738368.0",
        ),
        (
            "tall-one-ulp",
            "0 0 1 8",
            "4398046511104.0 8796093022208.0 1099511627776.0 0x53ffffff 6597069766656.0 -1099511627776.0",
            "68719476736.0",
        ),
        (
            "circle-two-ulps",
            "0 0 4 4",
            "211106232532992.0 105553116266496.0 -52776558133248.0 0xd5c00002 -316659348799488.0 211106232532992.0",
            "2199023255552.0",
        ),
        (
            "translated-three-ulps",
            "0.0 0.0 9.919402457109825 0.49066703906952047",
            "426844848128.0 -916419510272.0 180028702720.0 0xd2b3fc22 0.0 -1135506726865.9094",
            "213422420177.4892",
        ),
        (
            "tall-negative-three-ulps",
            "0.0 0.0 1 8",
            "-30810431488.0 58152988672.0 -84248788992.0 0x5214181b -23440641552.999805 -0.0",
            "30810430815.109127",
        ),
        (
            "oblique-four-ulps",
            "0.666344084023111 0.5428240345506297 4.3980203996068035 1.2669278541611722",
            "60527910912.0 11866563584.0 65252167680.0 0x503ea085 228249463628.5779 -21440267318.948093",
            "60527911660.125275",
        ),
    ] {
        writeln!(s, "case outline-centered-ellipse-near-crossing-{name}
d2ell 0 {ellipse}
d2xf 1 0 {transform}
d2bounds 1
d2outline 1 {tol}
end");
    }
    writeln!(s, "case outline-open-reversed-x-six-terminal-first-x
d2ell 0 4.5 -4 8.25 3
d2xf 1 0 0.75 -1.0909090909090909e-07 0 0 2.3125 3.375
d2combine 1 1 union 0.11137499999999999
end");
    writeln!(s, "case outline-open-reversed-x-six-terminal-second-x
d2ell 0 0.125 0 6.125 3
d2xf 1 0 0.5 -1.2244897959183673e-07 0 0 2.4375 0.25
d2combine 1 1 intersect 0.05359375
end");
    writeln!(s, "case outline-open-reversed-x-six-first-control
d2ell 0 4.5 -4 2.5 3
d2xf 1 0 1.125 -2.4e-07 0 0 -2.4375 2
d2combine 1 1 union 0.050624999999999996
end");
    writeln!(s, "case outline-open-reversed-x-six-later-control
d2ell 0 -3 3 8.25 7
d2xf 1 0 0.5 -2.9545454545454545e-07 0 0 -2.125 -4
d2combine 1 1 intersect 0.0825
end");
    writeln!(s, "case outline-open-reversed-x-six-trim
d2ell 0 2 0 4 3
d2xf 1 0 1.125 -9.583333333333334e-08 0 0 1.5 0
d2combine 1 1 union 0.09
end");
    writeln!(s, "case outline-open-reversed-x-six-steps
d2ell 0 4.5 11 2.5 7
d2xf 1 0 0.25 -9.000000000000001e-07 0 0 -2.3125 4
d2combine 1 1 intersect 0.010937500000000001
end");
    writeln!(s, "case outline-open-reversed-x-translated
d2ell 0 2 -4 3 3
d2xf 1 0 0.375 -6e-07 0 0 -1.5625 -7.5
d2combine 1 1 intersect 0.07499249999999999
end");
    writeln!(s, "case outline-open-reversed-x
d2ell 0 -1.75 12 0.5 2
d2xf 1 0 2 -9.5367431640625e-07 0 0 2.3125 0
d2combine 1 1 intersect 0.0325
end");
    writeln!(s, "case outline-open-reversed-y
d2ell 0 1.5 4 0.5 6
d2xf 1 0 0 0 0.25 -1.5894571940104166e-07 -0.4375 4.125
d2combine 1 1 union 0.08625
end");
    for (name, shape, matrix, tol) in [
        ("diagonal-shifted", "d2ell 0 23 -22 2.5 47", "1 1 0 0 -22.03125 23", "0.00390625"),
        ("diagonal-fine", "d2ell 0 23 -22 2.5 47", "1 1 0 0 -21.9765625 23", "0.001953125"),
        ("rounded", "d2rrect 0 0 0 14.5 27 7 1.5", "0 0 0 0.25 13 0", "0.001953125"),
        ("rounded-shifted", "d2rrect 0 0 0 14.5 27 7 1.5", "0 0 0 0.25 13.0078125 0", "0.0009765625"),
        ("oblique", "d2ell 0 13 13 24 7", "1 1.01 0 0 13 2.25", "0.03125"),
        ("oblique-shifted", "d2ell 0 13 13 24 7", "1 1.01 0 0 13.0078125 2.25", "0.03125"),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case outline-shared-trim-{name}-{op}
{shape}
d2xf 1 0 {matrix}
d2combine 1 1 {op} {tol}
end");
        }
    }
    for (name, shape, along_x, positive_tilt, negative_tol, positive_tol) in [
        ("ellipse-x", "d2ell 0 0.25 -0.5 2.75 3", true, "-1.5e-7", "1", "8"),
        ("ellipse-y", "d2ell 0 -0.5 0.25 3 2.75", false, "-1.5e-7", "1", "8"),
        ("rounded-x", "d2rrect 0 -2 -3 2.75 5 1 1.75", true, "-6e-7", "0.25", "8"),
        ("rounded-y", "d2rrect 0 -3 -2 5 2.75 1.75 1", false, "-6e-7", "0.25", "8"),
        ("small-radius-x", "d2rrect 0 -2 -3 2.75 5 0.125 1.75", true, "-5e-6", "0.25", "8"),
        ("small-radius-y", "d2rrect 0 -3 -2 5 2.75 1.75 0.125", false, "-5e-6", "0.25", "8"),
    ] {
        for (direction, scale, tilt, tol) in [
            ("negative", "-0.5", "1.5e-7", negative_tol),
            ("positive", "0.5", positive_tilt, positive_tol),
        ] {
            let (x, y) = if along_x {
                (format!("{scale} {tilt}"), "0 0".into())
            } else {
                ("0 0".into(), format!("{scale} {tilt}"))
            };
            for op in ["union", "intersect"] {
                writeln!(s, "case outline-tied-projection-{name}-{direction}-{op}
{shape}
d2xf 1 0 {x} {y} 2.5 2.25
d2combine 1 1 {op} {tol}
end");
            }
        }
    }
    let dest_bitmap = "d2bmp 0 2 2 ff0000ff00ff00ff0000ffffffffffff";
    for (name, value) in [("nan", "NaN"), ("positive-inf", "inf"), ("negative-inf", "-inf")] {
        for (side, index) in [("left", 0), ("top", 1), ("right", 2), ("bottom", 3)] {
            let mut rect = ["-1", "-1", "4", "4"];
            let Some(side_value) = rect.get_mut(index) else { continue };
            *side_value = value;
            let rect = rect.join(" ");
            for (paint, draw) in [
                ("solid", format!("d2fill {rect} 191 71 39 255")),
                ("opacity", format!("d2fillo {rect} 191 71 39 255 0.5")),
                ("bitmap", format!("{dest_bitmap}\nd2bbrush 0 {rect} wrap mirror linear")),
                ("nearest", format!("{dest_bitmap}\nd2drawbmp 0 {rect} 0.75 nearest -1 0 3 2")),
                ("linear", format!("{dest_bitmap}\nd2drawbmp 0 {rect} 0.75 linear -1 0 3 2")),
            ] {
                for (aa, matrix) in [("aliased", "1 0 0 1 0 0"), ("per", "1 0.25 -0.375 1 0.25 0.5")] {
                    writeln!(s, "case nonfinite-rect-dest-{name}-{side}-{paint}-{aa}
d2target 4 4
d2clear 19 55 87 201
d2aa {aa}
d2xform {matrix}
{draw}
d2read
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 255 64 32 255
d2read
end");
                }
            }
        }
    }
    for (family, exponent, top, near, bottom, matrix) in [
        ("finite-product", 125, -1.0, 4.0, 4.0, "1 0 0 1 0 0"),
        ("equal", 126, -1.0, 4.0, 4.0, "1 0 0 1 0 0"),
        ("below", 126, -1.0, 2.0, 4.0, "1 0 0 1 0 0"),
        ("fractional", 126, -0.5, 6.375, 5.125, "1 0 0 1 0 0"),
        ("scaled", 126, -1.0, 3.125, 4.0, "1 0 0 2 0.25 -0.25"),
        ("translated", 126, -1.0, 3.125, 5.125, "1 0 0 1 0.25 -0.25"),
        ("wide", 118, 0.0, 1023.625, 1024.0, "1 0 0 1 0 0"),
    ] {
        let magnitude = binary_magnitude(exponent);
        for (direction, far) in [("positive", magnitude), ("negative", -magnitude)] {
            for (shape, draw) in [
                ("rect", format!("d2fill {far} {top} {near} {bottom} 191 71 39 255")),
                ("path", format!("d2path 0 alt m {far} {top} {near} {top} {near} {bottom} {far} {bottom} z\nd2fillg 0 191 71 39 255")),
            ] {
                for aa in ["aliased", "per"] {
                    writeln!(s, "case fill-wide-rect-edge-{family}-{direction}-{shape}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2xform {matrix}
{draw}
d2read
end");
                }
            }
        }
    }
    let companion = "m 0 1 4 1 4 5 0 5 z";
    for (layout, near, bottom) in [("below", 2.0, 4.0), ("across", 5.5, 4.5)] {
        let magnitude = f32::from_bits((127 + 126) << 23);
        for (direction, far) in [("positive", magnitude), ("negative", -magnitude)] {
            for (edge, wide) in [
                ("down", format!("m {far} -1 {near} -1 {near} {bottom} {far} {bottom} z")),
                ("up", format!("m {far} {bottom} {near} {bottom} {near} -1 {far} -1 z")),
            ] {
                for (order, path) in [
                    ("wide-first", format!("{wide} {companion}")),
                    ("wide-last", format!("{companion} {wide}")),
                ] {
                    for mode in ["alt", "wind"] {
                        for aa in ["aliased", "per"] {
                            writeln!(s, "case fill-wide-compound-edge-{layout}-{direction}-{edge}-{order}-{mode}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2path 0 {mode} {path}
d2fillg 0 191 71 39 255
d2read
end");
                        }
                    }
                }
            }
        }
    }
    for (layout, exponent, top, near, bottom) in [
        ("bottom-only", 126, 1.0, 6.0, 4.0),
        ("bottom-left", 126, 1.0, 2.0, 4.0),
        ("both", 127, 2.0, 4.0, 7.0),
        ("both-fractional", 127, 3.125, 2.125, 6.0),
    ] {
        let magnitude = binary_magnitude(exponent);
        for (direction, far) in [("positive", magnitude), ("negative", -magnitude)] {
            let companion = "m 0 0 8 0 8 7 0 7 z";
            for (shape, draw) in [
                ("rect", format!("d2fill {far} {top} {near} {bottom} 191 71 39 255")),
                ("down", format!("d2path 0 wind m {far} {top} {near} {top} {near} {bottom} {far} {bottom} z {companion}\nd2fillg 0 191 71 39 255")),
                ("up", format!("d2path 0 wind m {far} {bottom} {near} {bottom} {near} {top} {far} {top} z {companion}\nd2fillg 0 191 71 39 255")),
            ] {
                for aa in ["aliased", "per"] {
                    writeln!(s, "case fill-wide-positive-edge-{layout}-{direction}-{shape}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
{draw}
d2read
end");
                }
            }
        }
    }
    let mut wide_rectangle_case = |layout: &str, direction: &str, far: f32, top: f32, near: f32, bottom: f32, matrix: &str| {
        for (shape, draw) in [
            ("rect", format!("d2fill {far} {top} {near} {bottom} 191 71 39 255")),
            ("path", format!("d2path 0 alt m {far} {top} {near} {top} {near} {bottom} {far} {bottom} z\nd2fillg 0 191 71 39 255")),
        ] {
            for aa in ["aliased", "per"] {
                writeln!(s, "case fill-wide-rect-{layout}-{direction}-{shape}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2aa {aa}
d2xform {matrix}
{draw}
d2read
end");
            }
        }
    };
    for (layout, magnitude, top, near, bottom, matrix) in [
        ("guard-sample-row", binary_magnitude(124), 2.0625, 2.625, 3.0, "1 0 0 1 0 0"),
        ("guard-pixel-center", binary_magnitude(124), 0.5, 5.625, 5.6875, "1 0 0 1 0 0"),
        ("guard-translated", binary_magnitude(125), 2.3125, 2.625, 3.75, "1 0 0 1 0.25 0"),
        ("guard-scaled", binary_magnitude(123), 2.9375, 4.4375, 6.625, "1 0 0 0.5 0 0"),
        ("guard-outside", binary_magnitude(124), 6.9375, 11.625, 11.3125, "1 0 0 1 0 0"),
        ("left-zero", binary_magnitude(126), -1.0, 0.0, 4.0, "1 0 0 1 0 0"),
        ("left-bottom", binary_magnitude(126), 1.25, -2.0, 7.75, "1 0 0 1 0 0"),
        ("left-scaled", binary_magnitude(124), 2.5, -0.875, 8.375, "1 0 0 2 -0.25 0"),
        ("left-both", binary_magnitude(127), 3.125, 0.0, 6.0, "1 0 0 1 0 0"),
        ("height-over-half", f32::from_bits(0x77ff_ff81), 2.0, 32767.875, 32768.25, "1 0 0 1 0 0"),
        ("height-deep-top", f32::from_bits(0x77ae_c33f), -65536.0, 47999.0, 48000.0, "1 0 0 1 0 0"),
        ("height-far-edge", binary_magnitude(112), -65536.0, 65536.5, 65536.0, "1 0 0 1 0 0"),
        ("height-full-guard", f32::from_bits(0x7780_0080), -0.25, 65535.625, 65536.0, "1 0 0 1 0 0"),
        ("tall-just-outside", f32::from_bits(0x777f_ff81), 0.0, 65527.5, 65536.5, "1 0 0 1 0 0"),
        ("tall-deep-top", f32::from_bits(0x772a_ab2b), -65539.375, 7.5, 98304.0, "1 0 0 1 0 0"),
        ("tall-positive-top", binary_magnitude(111), 0.3125, 131096.6875, 131072.0, "1 0 0 1 0 0"),
        ("tall-four-guard", f32::from_bits(0x7680_0080), -1.0, 0.0, 262144.0, "1 0 0 1 0 0"),
    ] {
        for (direction, far) in [("positive", magnitude), ("negative", -magnitude)] {
            wide_rectangle_case(layout, direction, far, top, near, bottom, matrix);
        }
    }
    wide_rectangle_case("tall-negative-overflow", "positive", f32::from_bits(0x777f_fff4),
        -524288.0, 65538.0625, 65536.0625, "1 0 0 1 0 0");
    let companion = "m 1 1 15 1 15 11 1 11 z";
    for (layout, exponent, top, near, bottom, matrix) in [
        ("fractional", 124, 2.25, 9.125, 3.75, "1 0 0 1 0 0"),
        ("narrow", 124, 3.5, 13.125, 3.75, "1 0 0 1 0 0"),
        ("sample-row", 125, 0.4375, 2.625, 3.0625, "1 0 0 1 0 0"),
        ("translated", 124, 2.75, 15.0, 3.25, "1 0 0 1 0.25 -0.5"),
    ] {
        let magnitude = binary_magnitude(exponent);
        for (direction, far) in [("positive", magnitude), ("negative", -magnitude)] {
            for (edge, wide) in [
                ("down", format!("m {far} {top} {near} {top} {near} {bottom} {far} {bottom} z")),
                ("up", format!("m {far} {bottom} {near} {bottom} {near} {top} {far} {top} z")),
            ] {
                for mode in ["alt", "wind"] {
                    for aa in ["aliased", "per"] {
                        writeln!(s, "case fill-wide-compound-guard-{layout}-{direction}-{edge}-{mode}-{aa}
d2target 16 16
d2clear 19 55 87 201
d2aa {aa}
d2xform {matrix}
d2path 0 {mode} {wide} {companion}
d2fillg 0 191 71 39 255
d2read
end");
                    }
                }
            }
        }
    }
    let mut fill = |name: &str, setup: &str| {
        for aa in ["aliased", "per"] {
            writeln!(s, "case nonfinite-fill-{name}-{aa}
d2target 6 6
d2aa {aa}
d2clear 19 55 87 201
{setup}
d2fillg 0 255 255 255 255
d2xform 1 0 0 1 0 0
d2fill 0 5 1 6 255 0 0 255
d2read
end");
        }
    };
    let nonfinite = [("nan", "0x7fc00000"), ("inf", "0x7f800000"), ("neg-inf", "0xff800000")];
    for (shape, values) in [
        ("rect", &["1", "1", "5", "5"][..]),
        ("ell", &["3", "3", "2", "2"][..]),
        ("rrect", &["1", "1", "5", "5", "2", "2"][..]),
    ] {
        for i in 0..values.len() {
            for (name, bits) in nonfinite {
                let mut values = values.to_vec();
                if let Some(v) = values.get_mut(i) { *v = bits; }
                fill(&format!("{shape}-{i}-{name}"), &format!("d2{shape} 0 {}", values.join(" ")));
            }
        }
    }
    let good = "m 0 0 2 0 2 2 0 2 z";
    for (name, bits) in nonfinite {
        let bad = format!("m 5 4 4 {bits} 4 1 5 1 z");
        fill(&format!("path-{name}-first"), &format!("d2path 0 alt {bad} {good}"));
        fill(&format!("path-{name}-last"), &format!("d2path 0 wind {good} {bad}"));
        for i in 0..6 {
            let mut m = ["1", "0", "0", "1", "0", "0"];
            if let Some(v) = m.get_mut(i) { *v = bits; }
            let m = m.join(" ");
            fill(&format!("geometry-xf-{i}-{name}"), &format!("d2path 0 alt {good}\nd2xf 0 0 {m}"));
            fill(&format!("target-xf-{i}-{name}"), &format!("d2ell 0 3 3 2 2\nd2xform {m}"));
        }
    }
    let mut geometry_number = |name: &str, geometry: &str| {
        for aa in ["per", "aliased"] {
            writeln!(s, "case draw-number-{name}-{aa}\n{geometry}\nd2target 8 8\nd2clear 0 0 0 0\nd2aa {aa}\nd2drawg 0 1 255 0 0 255\nd2fill 7 7 8 8 127 31 221 255\nd2read\nend");
        }
        writeln!(s, "case tess-number-{name}\n{geometry}\nd2tess 0\nend");
        writeln!(s, "case simp-number-{name}\n{geometry}\nd2simp 0 cubics\nd2simp 0 lines\nend");
        writeln!(s, "case widen-number-{name}\n{geometry}\nd2widen 0 1\nd2widen 0 0\nd2widen 0 -1\nend");
        writeln!(s, "case outline-number-{name}\n{geometry}\nd2outline 0\nd2rect 1 1 1 5 5");
        for op in ["union", "intersect", "xor", "exclude"] {
            writeln!(s, "d2combine 0 1 {op}\nd2combine 1 0 {op}");
        }
        writeln!(s, "d2outline 1\nend");
    };
    for (name, bad) in nonfinite {
        for (shape, fields) in [
            ("rect", &["0", "0", "4", "4"][..]),
            ("ell", &["0", "0", "3", "5"][..]),
            ("rrect", &["0", "0", "4", "4", "1", "1"][..]),
        ] {
            for i in 0..fields.len() {
                let mut values = fields.to_vec();
                let Some(field) = values.get_mut(i) else { continue };
                *field = bad;
                geometry_number(&format!("{shape}-{name}-{i}"), &format!("d2{shape} 0 {}", values.join(" ")));
            }
        }
        let good = "m 4 4 6 4 5 6 z";
        let bad_path = format!("m 1 1 2 1 {bad} 2 1 2 z");
        for (order, figures) in [
            ("only", bad_path.clone()),
            ("first", format!("{bad_path} {good}")),
            ("last", format!("{good} {bad_path}")),
            ("hollow", format!("h 1 1 2 1 {bad} 2 1 2 z {good}")),
        ] {
            geometry_number(&format!("path-{name}-{order}"), &format!("d2path 0 alt {figures}"));
        }
        for i in 0..6 {
            let mut matrix = ["1", "0", "0", "1", "0", "0"];
            let Some(term) = matrix.get_mut(i) else { continue };
            *term = bad;
            let xf = format!("d2xf 0 0 {}", matrix.join(" "));
            geometry_number(&format!("xf-path-{name}-{i}"), &format!("d2path 0 alt {good}\n{xf}"));
            geometry_number(&format!("xf-ell-{name}-{i}"), &format!("d2ell 0 3 3 2 1\n{xf}"));
        }
    }
    for (name, geometry) in [
        ("ellipse-overflow", "d2ell 0 2e38 0 2e38 1"),
        ("ellipse-scale-overflow", "d2ell 0 2 3 1 1\nd2xf 0 0 2e38 0 0 1 0 0"),
        ("path-scale-overflow", "d2path 0 alt m 0 0 1 0 2 2 0 1 z\nd2xf 0 0 2e38 0 0 1 0 0"),
        ("ellipse-shear-overflow", "d2ell 0 2e38 2e38 1e38 1e38\nd2xf 0 0 1 2 0 1 0 0"),
        ("ellipse-zero-times-infinity", "d2ell 0 0 0 0 0\nd2xf 0 0 0x7f800000 0 0 1 0 0"),
        ("ellipse-crosses-zero-under-infinite-scale", "d2ell 0 0 0 2 2\nd2xf 0 0 0x7f800000 0 0 1 0 0"),
        ("ellipse-touches-zero-under-infinite-scale", "d2ell 0 1 0 1 2\nd2xf 0 0 0x7f800000 0 0 1 0 0"),
        ("rrect-crosses-zero-under-infinite-scale", "d2rrect 0 -2 -1 2 3 1 1\nd2xf 0 0 0xff800000 0 0 1 0 0"),
        ("rrect-touches-zero-under-infinite-scale", "d2rrect 0 -2 -1 0 3 1 1\nd2xf 0 0 0xff800000 0 0 1 0 0"),
        ("path-identity-with-infinity", "d2path 0 alt m 0 0 2 0 0x7f800000 5 z\nd2xf 0 0 1 0 0 1 0 0"),
        ("path-shear-with-infinity", "d2path 0 alt m 0 0 2 0 0x7f800000 5 z\nd2xf 0 0 1 1 0 1 0 0"),
        ("path-nan-with-infinity", "d2path 0 alt m 4 4 0x7fc00000 2 0x7f800000 0 z"),
    ] {
        geometry_number(name, geometry);
    }
    for (name, coords) in [("right-left", "4 0 0 4"), ("bottom-top", "0 4 4 0"), ("both", "4 4 0 0")] {
        writeln!(s, "case widen-number-rect-order-{name}\nd2rect 0 {coords}\nd2widen 0 1\nd2widen 0 0\nd2widen 0 -1\nend");
    }
    for (name, xy) in [
        ("infinite-center", "0x7f800000 0 2 2"),
        ("nan-center", "0 0x7fc00000 2 2"),
        ("infinite-radii", "0 0 0x7f800000 0x7f800000"),
        ("overflow", "2e38 0 2e38 2e38"),
        ("signed-zero", "-0 -0 0 0"),
    ] {
        writeln!(s, "case widen-number-compact-{name}\nd2ell 0 {xy}\nd2widen 0 1\nd2widen 0 0\nd2widen 0 -1\nend");
    }
    writeln!(s, "case widen-number-path-pen-scale
d2path 0 alt m 0 0 4 2 0x7fc00000 0 z
d2widen 0 1 0.25 2 0 0 0.5 1 -2
d2widen 0 1 0.25 0 0 0 1 0 0
d2widen 0 0.001
d2widen 0 0.004
end");
    writeln!(s, "case widen-number-compact-identity
d2ell 0 0x7f800000 0 2 2
d2widen 0 1 0.25 1 0 0 1 0 0
d2widen 0 0 0.25 1 0 0 1 0 0
end");
    writeln!(s, "case widen-number-rect-identity
d2rect 0 0x7f800000 0 4 4
d2widen 0 1 0.25 1 0 0 1 0 0
d2widen 0 0 0.25 1 0 0 1 0 0
end");
    for (name, end_x) in [("finite", "4"), ("infinite", "0x7f800000")] {
        for (transform, matrices) in [
            ("identity", "d2xf 0 0 1 0 0 1 0 0"),
            ("signed-zero", "d2xf 0 0 1 -0 -0 1 -0 -0"),
            ("translation-pair", "d2xf 0 0 1 0 0 1 2 -1\nd2xf 0 0 1 0 0 1 -2 1"),
        ] {
            writeln!(s, "case simp-number-path-{name}-{transform}
d2path 0 alt m -0 -0 2 -0 {end_x} 5 z
{matrices}
d2simp 0 cubics
d2simp 0 lines
end");
        }
    }
    for (name, path, transform) in [
        ("scale-x", "m -0 -0 2 -0 -0 4 z", "d2xf 0 0 2 0 0 1 0 0\n"),
        ("translate-x", "m -0 -0 2 -0 -0 4 z", "d2xf 0 0 1 0 0 1 2 0\n"),
        ("signaling-nan", "m 0x7f800001 5 2 0x7f800001 0x7f800001 4 z", ""),
        ("signaling-nan-identity", "m 0x7f800001 5 2 0x7f800001 0x7f800001 4 z", "d2xf 0 0 1 0 0 1 0 0\n"),
    ] {
        writeln!(s, "case simp-number-path-{name}\nd2path 0 alt {path}\n{transform}d2simp 0 cubics\nd2simp 0 lines\nend");
    }
    for (name, geometry) in [
        ("overflow", "d2ell 0 2e38 0 2e38 1"),
        ("scale-overflow", "d2ell 0 2 3 1 1\nd2xf 0 0 2e38 0 0 1 0 0"),
    ] {
        for tol in ["0.00390625", "16"] {
            writeln!(s, "case simp-number-{name}-{tol}\n{geometry}\nd2simp 0 lines {tol}\nend");
        }
    }
    for (name, bad) in nonfinite {
        for i in 0..6 {
            let mut matrix = ["1", "0", "0", "1", "0", "0"];
            let Some(term) = matrix.get_mut(i) else { continue };
            *term = bad;
            let matrix = matrix.join(" ");
            for (shape, geometry) in [
                ("ellipse", "d2ell 0 3 3 2 2"),
                ("hollow", "d2path 0 alt h 1 1 5 1 5 5 o"),
            ] {
                for aa in ["per", "aliased"] {
                    writeln!(s, "case draw-target-{shape}-{i}-{name}-{aa}\n{geometry}\nd2target 8 8\nd2clear 0 0 0 0\nd2aa {aa}\nd2xform {matrix}\nd2drawg 0 1 255 0 0 255\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 127 31 221 255\nd2read\nend");
                }
            }
        }
    }
    for (suffix, dy) in [("", "0.5"), ("quarter-", "0.25"), ("three-quarters-", "0.75")] {
        for aa in ["aliased", "per"] {
            writeln!(s, "case curve-diagonal-precision-{suffix}{aa}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2ell 0 -0.2 -1.5 4e18 0.23
d2xform 1 1 0 1 0.25 {dy}
d2fillg 0 255 255 255 255
d2read
end");
        }
    }
    // Replay the vertices produced by the f32 strip clipper at these three translations.
    // The half-pixel pair separates the remaining curve clipping error from scan conversion.
    for (name, points) in [
        ("quarter", "-8388606.5 -8388608 -8388607 -8388608 0.25 -1.48 8388608 8388606.5 0.25 -1.02"),
        ("half", "-8388607 -8388608 -8388606.5 -8388608 0.25 -1.23 8388608 8388606.5 8388608 8388607.5 0.25 -0.77"),
        ("three-quarters", "-8388607 -8388608 0.25 -0.98 8388608 8388606.5 8388608 8388607.5 0.25 -0.52"),
    ] {
        for aa in ["aliased", "per"] {
            writeln!(s, "case curve-diagonal-replay-{name}-{aa}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2path 0 alt m {points} z
d2fillg 0 255 255 255 255
d2read
end");
        }
    }
    // Compare the curve with the figure joining its four transformed endpoints
    // before either figure enters the clipper.
    for step in [0_i16, 2, 6, 10, 13, 16] {
        let dy = f32::from(step) / 16.0;
        let top = (-1.5f32 - 0.23) + dy;
        let bottom = (-1.5f32 + 0.23) + dy;
        let curve = format!("d2ell 0 -0.2 -1.5 4e18 0.23\nd2xform 1 1 0 1 0.25 {dy}");
        let chords = format!("d2path 0 alt m -4e18 -4e18 0.25 {top} 4e18 4e18 0.25 {bottom} z");
        for (kind, geometry) in [("curve", curve), ("chords", chords)] {
            writeln!(s, "case curve-diagonal-crossing-{step}-{kind}
d2target 8 8
d2aa per
d2clear 19 55 87 201
{geometry}
d2fillg 0 255 255 255 255
d2read
end");
        }
    }
    // Reflect the source ellipse across its center to reverse the cubic winding
    // while retaining the same transformed contour.
    for (name, radius, x_scale, x_shift, step) in [
        ("rise-zero", "4e18", 1, "0.25", 0_i16),
        ("rise-half", "4e18", 1, "0.25", 8),
        ("rise-seven-eighths", "4e18", 1, "0.25", 14),
        ("rise-one", "4e18", 1, "0.25", 16),
        ("fall-wide", "1e19", -1, "7.75", 0),
    ] {
        for (winding, y_scale, y_shift) in [("forward", 1, 0_i16), ("reverse", -1, -3)] {
            let dy = f32::from(step) / 16.0 + f32::from(y_shift);
            let geometry = format!("d2ell 0 -0.2 -1.5 {radius} 0.23\nd2xf 1 0 {x_scale} 1 0 {y_scale} {x_shift} {dy}");
            writeln!(s, "case curve-diagonal-winding-{name}-{winding}-sink
{geometry}
d2simp 1 cubics
end");
            for aa in ["aliased", "per"] {
                writeln!(s, "case curve-diagonal-winding-{name}-{winding}-{aa}
{geometry}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2fillg 1 255 255 255 255
d2read
end");
            }
        }
    }
    // Keep the two near vertices and their immediate neighbors from Simplify.
    for (name, points) in [
        ("rise-zero-reverse", "0xd9b4ae95 0xd9b4ae95 0x3e800000 0xbfa28f5c 0x59b7e9e9 0x59b7e9e9 0x59b4ae95 0x59b4ae95 0x3e800000 0xbfdd70a4 0xd9b7e9e9 0xd9b7e9e9"),
        ("rise-seven-eighths-reverse", "0xd9b4ae95 0xd9b4ae95 0x3e800000 0xbeca3d70 0x59b7e9e9 0x59b7e9e9 0x59b4ae95 0x59b4ae95 0x3e800000 0xbf5ae148 0xd9b7e9e9 0xd9b7e9e9"),
        ("rise-one-reverse", "0xd9b4ae95 0xd9b4ae95 0x3e800000 0xbe8a3d70 0x59b7e9e9 0x59b7e9e9 0x59b4ae95 0x59b4ae95 0x3e800000 0xbf3ae148 0xd9b7e9e9 0xd9b7e9e9"),
        ("fall-wide-forward", "0x5a649f4e 0xda649f4e 0x40f80000 0xbfdd70a4 0xda65e465 0x5a65e465 0xda649f4e 0x5a649f4e 0x40f80000 0xbfa28f5c 0x5a65e465 0xda65e465"),
    ] {
        writeln!(s, "case curve-diagonal-winding-{name}-lines
d2target 8 8
d2aa per
d2clear 19 55 87 201
d2path 0 alt m {points} z
d2fillg 0 255 255 255 255
d2read
end");
    }
    // Move both near vertices along the same diagonal while preserving the band.
    for (band, aa, radius_y) in [("aliased-tie", "aliased", 0.23), ("aliased-clear", "aliased", 0.375),
        ("per-tie", "per", 0.375)] {
        for (position, shift) in [("above", -2), ("entering", 2), ("inside", 3), ("below", 11)] {
            for (winding, y_scale, center_offset) in [("forward", 1, 0), ("reverse", -1, -3)] {
                let x = f64::from(shift) + 0.25;
                let y = f64::from(shift) + f64::from(center_offset) + if aa == "aliased" { 0.5 } else { 0.0 };
                writeln!(s, "case curve-diagonal-anchor-{band}-{position}-{winding}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2ell 0 0 -1.5 4e18 {radius_y}
d2xf 1 0 1 1 0 {y_scale} {x} {y}
d2fillg 1 255 255 255 255
d2read
end");
            }
        }
    }
    for (band, aa, radius_y, top, bottom, y_scale, y) in [
        ("aliased-tie", "aliased", 0.23, -1.73, -1.27, -1, 0.5),
        ("per-tie", "per", 0.375, -1.875, -1.125, 1, 3.0),
    ] {
        writeln!(s, "case curve-diagonal-anchor-{band}-inside-rounded
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2rrect 0 -4e18 {top} 4e18 {bottom} 4e18 {radius_y}
d2xf 1 0 1 1 0 {y_scale} 3.25 {y}
d2fillg 1 255 255 255 255
d2read
end");
    }
    // Keep each near vertex and its neighbors from Windows Simplify(lines).
    // The below-target replays also scale or replace the four distant points.
    for (name, points) in [
        ("above-forward", "0xd9b4ae95 0xd9b4ae95 0xbfe00000 0xc0780000 0x59b7e9e9 0x59b7e9e9 0x59b4ae95 0x59b4ae95 0xbfe00000 0xc0480000 0xd9b7e9e9 0xd9b7e9e9"),
        ("above-reverse", "0xd9b4ae95 0xd9b4ae95 0xbfe00000 0xc0480000 0x59b7e9e9 0x59b7e9e9 0x59b4ae95 0x59b4ae95 0xbfe00000 0xc0780000 0xd9b7e9e9 0xd9b7e9e9"),
        ("inside-reverse", "0xd9b4ae95 0xd9b4ae95 0x40500000 0x3ff00000 0x59b7e9e9 0x59b7e9e9 0x59b4ae95 0x59b4ae95 0x40500000 0x3f900000 0xd9b7e9e9 0xd9b7e9e9"),
        ("entering", "0xd74bfe1e 0xd74bfe1e 0x40100000 0x3e8a3d70 0x574dfbbd 0x574dfbbd 0x574bfe1e 0x574bfe1e 0x40100000 0x3f3ae148 0xd74dfbbd 0xd74dfbbd"),
        ("below", "0xd9b4ae95 0xd9b4ae95 0x41340000 0x411451ec 0x59b7e9e9 0x59b7e9e9 0x59b4ae95 0x59b4ae95 0x41340000 0x411bae14 0xd9b7e9e9 0xd9b7e9e9"),
        ("below-proportional", "0xd2b4ae95 0xd2b4ae95 0x41340000 0x411451ec 0x52b7e9e9 0x52b7e9e9 0x52b4ae95 0x52b4ae95 0x41340000 0x411bae14 0xd2b7e9e9 0xd2b7e9e9"),
        ("below-equal-short", "0xc5800000 0xc5800000 0x41340000 0x411451ec 0x45800000 0x45800000 0x45800000 0x45800000 0x41340000 0x411bae14 0xc5800000 0xc5800000"),
    ] {
        writeln!(s, "case curve-diagonal-line-replay-{name}
d2target 8 8
d2aa per
d2clear 19 55 87 201
d2path 0 alt m {points} z
d2fillg 0 255 255 255 255
d2read
end");
    }
    for (name, shape, matrix) in [
        ("line-replay-entering-ellipse", "d2ell 0 0 -1.5 1.4e17 0.23", "1 1 0 1 2.25 2"),
        ("line-replay-entering-rounded", "d2rrect 0 -1.4e17 -1.73 1.4e17 -1.27 1.4e17 0.23", "1 1 0 1 2.25 2"),
        ("line-replay-below-ellipse", "d2ell 0 0 -1.5 4e18 0.23", "1 1 0 1 11.25 11"),
    ] {
        writeln!(s, "case curve-diagonal-{name}
d2target 8 8
d2aa per
d2clear 19 55 87 201
{shape}
d2xf 1 0 {matrix}
d2fillg 1 255 255 255 255
d2read
end");
    }
    // Cover both diagonal slopes, geometry and target transforms, and a narrow
    // viewport using shapes whose coverage depends on the wide strip cut.
    for (name, target, shape, transform, id) in [
        ("rising-target-ellipse", "31 31", "d2ell 0 4.359375 -3.890625 1.046514892578125e19 1.546875", "d2xform -2 -2 0 0.5 16.015625 0.203125", 0),
        ("falling-attached-ellipse", "16 16", "d2ell 0 1.8125 -0.625 1.156982421875e20 2.015625", "d2xf 1 0 -2 2 0 -1.25 10.015625 -10.171875", 1),
        ("falling-narrow-rounded", "2 3", "d2rrect 0 -1.511376953125e19 -1.640625 1.511376953125e19 2.265625 1.511376953125e19 1.953125", "d2xf 1 0 1 -1 0 -2 7.421875 -9.578125", 1),
        ("falling-y-major-ellipse", "9 7", "d2ell 0 -1.65625 0.96875 1.375 1048576000", "d2xf 1 0 -2 0 1 -1 -5.625 1.3125", 1),
    ] {
        for aa in ["aliased", "per"] {
            writeln!(s, "case curve-diagonal-strip-{name}-{aa}
d2target {target}
d2aa {aa}
d2clear 51 125 199 145
{shape}
{transform}
d2fillg {id} 231 107 19 177
d2read
end");
        }
    }
    // A crossing from one far endpoint to the other can overflow the strip
    // determinant even when the endpoints themselves are finite.
    for (range, far) in [("finite", "1e19"), ("overflow", "1e20")] {
        for aa in ["aliased", "per"] {
            writeln!(s, "case fill-wide-diagonal-product-{range}-{aa}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2path 0 alt m -{far} -{far} {far} {far} c 2 4 4 2 5 1 2 0 z
d2xf 1 0 1 0 0 1 0 0
d2fillg 1 255 255 255 255
d2fill 1 1 3 3 255 1 15 255
d2read
end");
        }
    }
    for (range, start, end) in [
        ("finite", "0xdf7fffff", "0x5f7fffff"),
        ("product", "0xdf800000", "0x5f800000"),
        ("span", "-2e38", "2e38"),
    ] {
        let wide = format!("{start} {start} {end} {end} c 2 4 4 2 5 1 2 0 z");
        let local = "m 1 1 3 1 3 3 1 3 z";
        for (order, rule, path) in [
            ("first", "alt", format!("m {wide} {local}")),
            ("last", "wind", format!("{local} m {wide}")),
            ("hollow", "alt", format!("{local} h {wide}")),
        ] {
            for aa in ["aliased", "per"] {
                writeln!(s, "case fill-wide-diagonal-product-compound-{range}-{order}-{aa}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2path 0 {rule} {path}
d2fillg 0 255 255 255 255
d2fill 6 1 8 3 255 1 15 255
d2read
end");
            }
        }
    }
    // The same large ellipse can leave different backing and composited pixels
    // when it is used as the geometric mask of an unconstrained layer.
    for (axis, slope) in [("horizontal", 0), ("diagonal", 1)] {
        for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
            writeln!(s, "case layer-wide-curve-mask-{axis}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2ell 0 0 3.5 8e36 1.25
d2xf 1 0 1 {slope} 0 1 0 0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        }
    }
    // Adjacent radii can change the flattened neighbor enough to overflow,
    // then return to a finite cut at a larger radius.
    writeln!(s, "case layer-wide-cubic-guard-retry-scaled-finite-control
d2target 5 5
d2clear 19 55 87 201
d2path 0 alt m 0x7c508a50 -25.73775863647461 c 0xfb5c296e 34.73951721191406 0xfcc14335 -4.557525634765625 0xfd3772b3 -5.2857513427734375 0x7d07e3f2 11.95089340209961 z
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.25 0
d2fill 0 0 5 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-wide-cubic-guard-retry-line-overflow
d2target 5 5
d2clear 19 55 87 201
d2path 0 alt m 0x7cd08a50 -25.73775863647461 c 0xfbdc296e 34.73951721191406 0xfd414335 -4.557525634765625 0xfdb772b3 -5.2857513427734375 0x7d87e3f2 11.95089340209961 z
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.25 0
d2fill 0 0 5 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-wide-cubic-guard-retry-wide-line-overflow
d2target 5 5
d2clear 19 55 87 201
d2path 0 alt m 0x7d508a50 -25.73775863647461 c 0xfc5c296e 34.73951721191406 0xfdc14335 -4.557525634765625 0xfe3772b3 -5.2857513427734375 0x7e07e3f2 11.95089340209961 z
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.25 0
d2fill 0 0 5 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-wide-cubic-guard-retry-backing-top
d2target 8 8
d2clear 19 55 87 201
d2path 0 alt m 0x7da00000 8.5 0xfda00000 6.25 c 0xfda00000 4.0 0x7da00000 8.5 0x7da00000 7.375 z
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 0
d2fill 0 0 8 8 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-wide-cubic-guard-retry-nan-line-copy
d2target 8 7
d2clear 19 55 87 201
d2path 0 alt m 0xfccba8de 0x42a6f169 c 0xfc77c9c8 0xbf69bc8d 0xfd64a0a5 0xc1a8a61b 0xfd839428 0xc207d883 c 0x7c65f1b5 0x423597d7 0x7ba7cf2d 0xc1481b2b 0x7cb37ab9 0xc29e95fe 0xfd77b738 0x42bc8404 z
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 0
d2fill 0 0 8 7 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-wide-cubic-guard-retry-nonfinite-flattened-curve
d2target 8 9
d2clear 19 55 87 201
d2path 0 alt m 0x7df2797d -64.56581115722656 c 0x7d4c1e99 39.21678924560547 0xfd479f30 43.076805114746094 0xfbb4d01b 34.637481689453125 c 0x7d24a141 -45.45276641845703 0xfd866a4f 59.423614501953125 0xfc9dbca8 -27.572586059570312 0x7dee89ae 30.456573486328125 z
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 0
d2fill 0 0 8 9 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-wide-cubic-guard-retry-winding
d2target 9 10
d2clear 19 55 87 201
d2path 0 wind m 0x7cc37835 0x41d6bca7 0xfcd56888 0xc254cad4 c 0x7c280b78 0xc15f040d 0x7d183d16 0x4262349a 0x7d1a4ead 0xc1abc527 0xfaf8f480 0x409e01e4 z
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.75 0
d2fill 0 0 9 10 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-wide-cubic-guard-retry-world-reflected
d2target 9 9
d2clear 19 55 87 201
d2path 0 alt m 0x7d415f4b 0x41109f8e c 0x7d4c8b62 0xc18fe65b 0x7d64989f 0x40d2f872 0x7d6054f0 0x41ce3f5d c 0xfbc097c9 0xc1a8ba4b 0xfd8bcc44 0xc12dbeff 0xfd201ae5 0x4208132b 0x7d6d6c43 0xc1222017 z
d2xform 1.5 0 0 -1.0 -1.73659 1.39053
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.75 0
d2xform 1 0 0 1 0 0
d2fill 0 0 9 9 255 192 33 255
d2poplayer
d2read
end");
    for (name, radius) in [("finite", "0x7a99e8f4"), ("overflow", "0x7a99e8f5"), ("finite-again", "0x7a99e8f7")] {
        writeln!(s, "case layer-wide-curve-crossing-{name}
d2target 8 8
d2clear 19 55 87 201
d2ell 0 0 3.5 {radius} 1.25
d2xf 1 0 1 1 0 1 0 0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2fill 0 0 8 8 255 192 33 255
d2poplayer
d2read
end");
    }
    for (axis, slope, bounds) in [("horizontal", 0, "-1e37 1 7 7"), ("diagonal", 1, "1 1 1e37 1e37")] {
        for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
            writeln!(s, "case layer-wide-curve-bounded-{axis}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2ell 0 0 3.5 8e36 1.25
d2xf 1 0 1 {slope} 0 1 0 0
d2layer {bounds} 1 1
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        }
    }
    for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
        writeln!(s, "case layer-wide-curve-bounded-disjoint-{stage}
d2target 17 17
d2clear 19 55 87 201
d2rrect 0 -1.125 0 4.5 562949953421312 2.8125 281474976710656
d2xf 1 0 -1 0.25 0.5 -1 -1.3125 1.625
d2xform 1 0 0 1 1.8125 3
d2layer -4.6875 5.4375 1.625 140737488355328 1 1
d2xform 1 0 0 1 0 0
d2fill 0 0 17 17 255 192 33 255
{pop}d2read
end");
        writeln!(s, "case layer-wide-curve-content-overflow-{stage}
d2target 8 8
d2clear 19 55 87 201
d2ell 0 0 3.5 1e38 1.25
d2xf 1 0 1 1 0 1 0 0
d2layer -1e37 -1e37 7 7 1 1
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
    }
    for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
        writeln!(s, "case layer-wide-curve-content-recovered-{stage}
d2target 8 8
d2clear 19 55 87 201
d2ell 0 0 3.5 1e38 1.25
d2xf 1 0 1 -1 0 1 0 0
d2layer -1e37 -1e37 7 7 1 1
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        writeln!(s, "case layer-wide-curve-content-flatten-overflow-{stage}
d2target 8 8
d2clear 19 55 87 201
d2path 0 alt m 3 -8e37 3 8e37 c 5 2 7 4 6 5 4 2 z m 1 1 6 1 6 6 1 6 z
d2layer 1 1 7 7 1 0
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        for (axis, xx, yy) in [("horizontal", "1e38", "1"), ("vertical", "1", "1e38")] {
            writeln!(s, "case layer-wide-curve-transform-overflow-{axis}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2ell 0 0 3.5 1e19 1.25
d2xform {xx} 0 0 {yy} 0 0
d2layer -2 1 7 7 1 0
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        }
    }
    for (name, matrix, content) in [
        ("swapped-long", "0 1e38 1 0 0 0", "-2 1 7 7"),
        ("swapped-short", "0 1 1e38 0 0 0", "-2 1 7 7"),
        ("shear-bounded", "1 1e38 0 1 0 0", "-2 1 7 7"),
        ("shear-full", "1 1e38 0 1 0 0", "0xff800000 0xff800000 0x7f800000 0x7f800000"),
    ] {
        for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
            writeln!(s, "case layer-wide-curve-device-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2ell 0 0 3.5 1e19 1.25
d2xform {matrix}
d2layer {content} 0.625 0
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        }
    }
    for (name, mask, matrix, content) in [
        ("shear-x-cut", "d2rrect 0 -1e36 -0.25 1e36 9.25 1e36 4.75", "1 0 8e37 1 0 0", "0.75 -2.125 3.875 12.375"),
        ("shear-y-no-near-vertex", "d2ell 0 0 -2.5 1e28 3.625", "1 -1.25e38 0 1 0 0", "-5.375 -4.5 7.125 -1.625"),
        ("shear-x-full", "d2ell 0 0 3.5 1e19 1.25", "1 0 1e38 1 0 0", "0xff800000 0xff800000 0x7f800000 0x7f800000"),
        ("shear-x-touching", "d2rrect 0 -1e19 -1 1e19 1.75 1e19 1.375", "1 0 1.25e38 1 0 0", "-2.25 1.75 0.625 12.75"),
        ("shear-y-touching", "d2ell 0 0 7.5 1e19 0.375", "1 -2.75e37 0 1 0 0", "-1.125 0 2.625 7.125"),
        ("shear-y-touching-inside", "d2ell 0 0 7.5 1e19 0.375", "1 -2.75e37 0 1 0 0", "-1.125 0 2.625 0x40e40001"),
        ("shear-y-touching-outside", "d2ell 0 0 7.5 1e19 0.375", "1 -2.75e37 0 1 0 0", "-1.125 0 2.625 0x40e3ffff"),
        ("shear-x-touching-coverage", "d2rrect 0 -1e33 2.6875 1e33 2.8125 5e32 0.03125", "1 0 -0.375 1 4 -0.25", "-2 2.8125 8 6.4375"),
        ("shear-biaxial-overflow", "d2ell 0 0 3.5 1e19 1.25", "1 8e37 8e37 1 0 0", "-2 1 7 7"),
        ("shear-biaxial-overflow-transposed", "d2ell 0 3.5 0 1.25 1e19", "1 8e37 8e37 1 0 0", "-2 1 7 7"),
        ("shear-biaxial-overflow-rounded", "d2rrect 0 -1e19 2.25 1e19 4.75 0.5 1", "1 8e37 8e37 1 0 0", "-2 1 7 7"),
        ("shear-biaxial-overflow-path", "d2path 0 alt m -1e19 3 c -1e19 2 1e19 2 1e19 3 c 1e19 5 -1e19 5 -1e19 3 z", "1 8e37 -8e37 1 0 0", "-2 1 7 7"),
        ("shear-biaxial-overflow-enclosing", "d2ell 0 0 0 1e19 1e19", "1 8e37 8e37 1 0 0", "-7 -7 7 7"),
        ("shear-biaxial-overflow-partial", "d2ell 0 0 0 1e19 1e19", "1 -8e37 8e37 1 3.125 0", "-7 -7 0 0"),
        ("shear-biaxial-overflow-reflected", "d2ell 0 0 0 1e19 1e19", "1 -8e37 -8e37 1 0 0", "-7 -7 0 0"),
        ("shear-biaxial-finite-local", "d2ell 0 0 3.5 2 1.25", "1 8e37 8e37 1 0 0", "-2 1 7 7"),
        ("shear-device-overflow-y-strip", "d2ell 0 0 3.5 2 1.25", "1 8e37 0 1 0 0", "-0.5 -0.5 0.5 7"),
        ("shear-device-overflow-x-contained", "d2ell 0 0 3.5 1.25 7.5", "1 0 8e37 1 0 0", "-7 -7 7 7"),
        ("shear-device-overflow-rounded", "d2rrect 0 -1.25 -4 1.25 11 0.625 5.625", "1 8e37 8e37 1 3.125 -1.5", "-8 0 0 8"),
        ("shear-device-overflow-path", "d2path 0 alt m -7.5 3.5 c -7.5 -4 7.5 -4 7.5 3.5 c 7.5 11 -7.5 11 -7.5 3.5 z", "1 8e37 -8e37 1 0 0", "-7 -7 7 7"),
        ("shear-device-overflow-reflected", "d2ell 0 0 3.5 7.5 7.5", "1 8e37 -8e37 1 0 0", "-7 -7 7 7"),
        ("shear-device-opposed-overflow", "d2ell 0 0 0 7.5 7.5", "8e37 8e37 -8e37 -8e37 0 0", "-2 1 7 7"),
        ("shear-device-opposed-overflow-rounded", "d2rrect 0 -735 -51 726 37 475 37.5", "-9e37 -1e38 7.5e37 5.5e37 4.75 -0.5", "5.5 3 15.5 9.5"),
        ("shear-device-opposed-overflow-path", "d2path 0 alt m 4 -0.75 c 4 -5 7.5 -5 7.5 -0.75 c 7.5 3.75 4 3.75 4 -0.75 z", "1.2e38 1.25e38 -1.5e38 -1e38 -0.625 7.25", "2.75 -4 16.75 5.125"),
        ("shear-device-opposed-overflow-compound", "d2path 0 wind m 0 0 c 0 1e-38 1e-38 1e-38 1e-38 0 0 0 z m 4 4 c 4 2 8 2 8 4 c 8 8 4 8 4 4 z", "1.2e38 1.25e38 -1.5e38 -1e38 4 4", "-9 -9 9 9"),
        ("nonfinite-world-x", "d2ell 0 0 3.5 2 1.25", "0x7f800000 0 0 1 0 0", "-2 1 7 7"),
        ("nonfinite-world-x-cut", "d2ell 0 0 3.5 1 1.25", "0x7f800000 0 0 1 0 0", "-0.5 1 0.5 7"),
        ("nonfinite-world-reflected-x-cut", "d2ell 0 0 3.5 1 1.25", "0xff800000 0 0 1 0 0", "-7 3.125 7 4.125"),
        ("nonfinite-world-swapped", "d2ell 0 0 3.5 2 1.25", "0 0x7f800000 1 0 0 0", "-7 3.125 7 4.125"),
        ("nonfinite-world-shear", "d2ell 0 0 3.5 1 1.25", "1 0x7f800000 0 1 0 0", "-7 3.125 7 4.125"),
        ("nonfinite-world-offset", "d2ell 0 0 3.5 1 1.25", "1 0 0 1 0x7fc00000 0", "-0.5 1 0.5 7"),
        ("nonfinite-local-ellipse", "d2ell 0 1e38 3.5 3e38 1.25", "0x7f800000 0 0 1 0 0", "-2 1 7 7"),
    ] {
        for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
            writeln!(s, "case layer-wide-curve-device-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201
{mask}
d2xform {matrix}
d2layer {content} 0.625 0
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        }
    }
    for (name, matrix, content) in [
        ("x", "0x7f800000 0 0 1 0 0", "-2 1 7 7"),
        ("y", "0 0x7f800000 1 0 0 0", "-2 1 7 7"),
        ("indeterminate", "0x7f800000 0 0 1 0 0", "0 1 7 7"),
        ("flat", "1 0 0x7f800000 1 0 0", "4 -3 4 5"),
        ("y-span-overflow", "0 2 0x7f800000 0 0 0", "-1e38 -4 1e38 4"),
        ("guard-edge", "0x7f800000 1 1 0 0 0", "-524287 -7 524287 7"),
        ("guard-outside", "0x7f800000 1 1 0 0 0", "-524287.03125 -7 524287 7"),
        ("guard-reflected", "0x7f800000 -1 1 0 0 0", "-524287.03125 -7 524287 7"),
    ] {
        for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
            writeln!(s, "case layer-unmasked-nonfinite-world-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2xform {matrix}
d2layer {content} 0.625
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        }
    }
    for (name, mask, matrix, content, id) in [
        ("ellipse-y", "d2ell 0 3.5 -1e38 1.25 3e38", "0 -1 1 0 0 5.25", "-2 1 7 7", 0),
        ("ellipse-attached", "d2ell 0 1e38 3.5 3e38 1.25\nd2xf 1 0 0.5 0 0 1 0 0", "1 0 0 1 0 0", "-2 1 7 7", 1),
        ("ellipse-radius", "d2ell 0 3.5 3.5 0xff800000 1.25", "1 0 0 1 0 0", "-2 1 7 7", 0),
        ("rounded-nan-radius", "d2rrect 0 0.25 0.25 6.25 5.25 0x7fc00000 1.25", "1 0 0 1 0 0", "-2 1 7 7", 0),
        ("rounded-infinite-radius", "d2rrect 0 0.25 0.25 6.25 5.25 0x7f800000 1.25", "1 0 0 1 0 0", "-2 1 7 7", 0),
        ("attached-x-overflow", "d2ell 0 0.5 3.5 2.5 2.75\nd2xf 1 0 2e38 0 0 1 0 0", "1 0 0 1 0 0", "0xff800000 0xff800000 0x7f800000 0x7f800000", 1),
        ("attached-x-reflected", "d2ell 0 0.5 3.5 2.5 2.75\nd2xf 1 0 2e38 0 0 1 0 0", "-1 0 0 -1 3 7", "0xff800000 0xff800000 0x7f800000 0x7f800000", 1),
        ("attached-rotated", "d2rrect 0 -5.5 0.25 5.5 2.5 2.5 0.75\nd2xf 1 0 0 2.5e38 1.75 0 0 0.875", "0 -1 1 0 -1.625 0.75", "0xff800000 1 0x7f800000 7", 1),
        ("attached-path", "d2path 0 alt m -0.125 5.25 c -0.125 2 13.5 2 13.5 5.25 c 13.5 8.625 -0.125 8.625 -0.125 5.25 z\nd2xf 1 0 2.375e38 0 0 2.25 0 -0.375", "2 0 0 0.75 2.5 -1.5", "0xff800000 0xff800000 0x7f800000 0x7f800000", 1),
    ] {
        for (stage, pop) in [("backing", ""), ("composite", "d2poplayer\n")] {
            writeln!(s, "case layer-local-curve-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201
{mask}
d2xform {matrix}
d2layer {content} 0.625 {id}
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
{pop}d2read
end");
        }
    }
    for (name, figure, matrix) in [
        ("ellipse-x-shear", "d2ell 0 5.375 -4.375 3.35 1.1", "1 0 1e38 1 0.125 -0.25"),
        ("rounded-y-shear", "d2rrect 0 2.025 -5.475 8.725 -3.275 3.35 1.1", "1 1e38 0 1 0.125 -0.25"),
        ("rounded-rotation", "d2rrect 0 2.025 -5.475 8.725 -3.275 3.35 1.1", "1e38 -1e38 1e38 1e38 0.125 -0.25"),
        ("ellipse-axis-scale", "d2ell 0 5.375 -4.375 3.35 1.1", "1e38 0 0 1e38 0.125 -0.25"),
        ("ellipse-rotation-finite-controls", "d2ell 0 -8 3 7.225 5.725", "1e37 -1e37 1e37 1e37 0.125 -0.25"),
    ] {
        writeln!(s, "case bounds-curve-transform-limit-{name}
{figure}
d2bounds 0 {matrix}
end");
    }
    for (name, rect, matrix) in [
        ("right", "5.9 -5.725 7.1 2.225 0.6 3.975", "1e38 0 0 1 0 0"),
        ("left", "-7.1 -5.725 -5.9 2.225 0.6 3.975", "1e38 0 0 1 0 0"),
        ("swap-reflect", "5.9 -5.725 7.1 2.225 0.6 3.975", "0 -1e38 1e38 0 0 0"),
        ("zero-radius", "5.9 -5.725 7.1 2.225 0 0", "1e38 0 0 0 0 0"),
        ("infinite-scale", "0.125 -1.25 3.125 1.25 1.5 1.25", "0x7f800000 0 0 1 0 0"),
        ("opposite-infinities", "-7.1 -7.1 7.1 7.1 7 7", "1e38 0 0 1e38 0 0"),
    ] {
        writeln!(s, "case bounds-curve-uniform-infinity-{name}
d2rrect 0 {rect}
d2bounds 0 {matrix}
end");
    }
    for (name, rect, matrix) in [
        ("infinite-x", "-1 -1 1 1", "0x7f800000 0 0 1 0 0.625"),
        ("infinite-x-zero-edge", "-2 -1 0 1", "0xff800000 0 0 1 0 0.625"),
        ("swapped-nan", "1 -1 2 1", "0 0xffffffff 1 0 0 0.625"),
        ("swapped-infinite", "1 -1 2 1", "0 0xff800000 1 0 0.125 0.625"),
        ("infinite-coordinate", "0x7f800000 -1 3 1", "0x7f800000 0 0 1 0 0.625"),
        ("nan-translation", "-2 -1 1 1", "1 0 0 -1 0 0xffffffff"),
    ] {
        for (shape, figure) in [("rect", format!("d2rect 0 {rect}")), ("rounded", format!("d2rrect 0 {rect} 1.375 0.625"))] {
            writeln!(s, "case bounds-axis-rectangle-{name}-{shape}
{figure}
d2bounds 0 {matrix}
end");
        }
    }
    for (name, shape, matrix) in [
        ("first-corner-nan", "d2rect 0 -4 -5 -1 -2", "1e38 -1e38 1e38 1e38 0 0"),
        ("later-corner-nan", "d2rect 0 4 -3.5 5 -3.5", "0 1.25e38 -1.25e38 1e38 1.25e38 1e38"),
        ("infinite-scale", "d2rect 0 1 2 4 5", "0x7f800000 0.5 1 1 0.375 -1.625"),
        ("opposite-infinite-shears", "d2rect 0 1 2 4 5", "1 0xff800000 0x7f800000 1 0 0"),
        ("zero-tie", "d2rect 0 1e-40 0 -2 1e-40", "1 0x80000000 2 -2 0x80000000 0x80000000"),
        ("negative-zero-axis", "d2rect 0 -2 2 2 -1e-40", "1 0 1 0 -1e-40 0x80000000"),
        ("rounded-infinite-scale", "d2rrect 0 -1 -2 2 4 1.25 0.75", "0x7f800000 0.5 1 1 0.375 -1.625"),
        ("rounded-infinite-edge", "d2rrect 0 0xff800000 2 4 5 1.25 0.75", "1 -1 1 1 0 0"),
        ("ellipse-infinite-offset", "d2ell 0 0 0 1 2", "1 0 2 1 0xff800000 0.75"),
        ("ellipse-infinite-center", "d2ell 0 0x7f800000 2 3 4", "1 -1 1 1 0 0"),
    ] {
        writeln!(s, "case bounds-affine-{name}
{shape}
d2bounds 0 {matrix}
end");
    }
    for (name, ellipse, transform) in [
        ("local-infinite-center", "0x7f800000 2 3 4", ""),
        ("infinite-center-with-identity", "0x7f800000 2 3 4", " 1 0 0 1 0 0"),
        ("swapped-nan", "1 2 1.25 0.875", " 0 1 1 0 0 0xffffffff"),
        ("opposite-infinite-scales", "2 2 1 1", " 0x7f800000 0 0 0xff800000 0 0"),
        ("local-infinite-radius", "0 0 0x7f800000 1", ""),
        ("local-signed-zeros", "0x80000000 0x80000000 0 0", ""),
    ] {
        writeln!(s, "case bounds-ellipse-axis-{name}
d2ell 0 {ellipse}
d2bounds 0{transform}
end");
    }
    for (name, world) in [("missing", ""), ("identity", " 1 0 0 1 0 0")] {
        writeln!(s, "case bounds-attached-nonfinite-{name}
d2rect 0 -2 -4 0 -1e-40
d2xf 1 0 1 0 0 1 0 0xffffffff
d2bounds 1{world}
end");
    }
    for (name, path, transform) in [
        ("line-infinite-scale", "m 1 2 2 3 5 4 z", " 0x7f800000 0 0 1 0 0"),
        ("line-infinite-swap", "m 1 2 2 3 5 4 z", " 0 0xff800000 1 0 0 0"),
        ("line-affine-overflow", "m 1 2 2 3 5 4 z", " 1e38 -1e38 1e38 1e38 0 0"),
        ("line-infinite-vertex", "m 1 2 3 0xff800000 4 5 z", ""),
        ("line-infinite-vertex-identity", "m 1 2 3 0xff800000 4 5 z", " 1 0 0 1 0 0"),
        ("two-filled", "m 1 2 6 3 4 5 z m 1 2 6 3 4 5 z", " 0x7f800000 0 0 1 0 0"),
        ("filled-and-hollow", "m 1 2 6 3 4 5 z h 2 2.5 3 3 4 3.5 z", " 0x7f800000 0 0 1 0 0"),
        ("only-hollow", "h 1 2 6 3 4 5 z", " 0 0xff800000 1 0 0 0"),
        ("hollow-with-identity", "m 0x7f800000 1 0x7f800000 2 0x7f800000 4 z h 1 1 2 1 2 2 z", " 1 0 0 1 0 0"),
        ("cubic-infinite-scale", "m 1 2 c 6 3 4 5 4 5 z", " 0x7f800000 0 0 1 0 0"),
        ("cubic-infinite-shear", "m 1 2 c 6 3 4 5 4 5 z", " 1 0 0x7f800000 1 0 0"),
    ] {
        writeln!(s, "case bounds-path-transform-{name}
d2path 0 alt {path}
d2bounds 0{transform}
end");
    }
    for (name, path, transform) in [
        ("negative-infinite-start", "m 0xff800000 3 c 3 4 5 6 6 7 z", ""),
        ("positive-infinite-end", "m 2 3 c 3 4 5 6 0x7f800000 7 z", ""),
        ("zero-slope-at-infinite-end", "m 2 3 c 2 3 5 6 0x7f800000 6 z", ""),
        ("infinite-control", "m 2 3 c 0x7f800000 4 5 6 6 7 z", ""),
        ("diagonal-infinite-end", "m 1 2 c 2 -1 -1 4 0x7f800000 2 z h 1 1 4 1 4 4 z", " 2 0 0 1 0 0"),
        ("discriminant-overflow", "m 2e38 -1 c -2e38 1 2e38 2e38 0xff800000 3 z", ""),
        ("opposite-axis-overflow", "m 1e-40 2 c 2e38 -1e-40 -3e38 3 3e38 0xff800000 o", ""),
        ("diagonal-infinite-line", "m 1e-40 1 1e38 -2 0x7f800000 0x7f800000 7 0 z h 1 2.5 -9 -2 0 2.5 7 -1e-40 z", " 0x7f800000 0 0 1 0 0"),
    ] {
        writeln!(s, "case bounds-path-extrema-{name}
d2path 0 alt {path}
d2bounds 0{transform}
end");
    }
    for (position, bound) in [("below", "0x5a7fffff"), ("on", "0x5a800000"), ("above", "0x5a800001")] {
        writeln!(s, "case layer-wide-curve-bounded-cap-{position}
d2target 8 8
d2clear 19 55 87 201
d2rrect 0 3.25 0 14.875 72057594037927936 5.8125 36028797018963968
d2xf 1 0 1 0 0.5 0.5 -2.625 1.375
d2xform 1 0 0 1 0.25 1.9375
d2layer 5 -2.125 16.75 {bound} 0.625 1
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
d2poplayer
d2read
end");
    }
    // The distant diagonal edges have intercepts between sample boundaries.
    for (name, aa, target, clear, figure, transform, fill) in [
        ("falling-ellipse", "aliased", "17 11", "19 55 87 201", "d2ell 0 -0.2 -1.5 5e18 0.3125", "d2xform -1 1 0 1 8.5 -2.0", "0 255 255 255 255"),
        ("falling-ellipse", "per", "17 11", "19 55 87 201", "d2ell 0 -0.2 -1.5 5e18 0.3125", "d2xform -1 1 0 1 8.5 -2.0", "0 255 255 255 255"),
        ("rising-reflected-ellipse", "aliased", "1 8", "19 55 87 201", "d2ell 0 -3.125 -3.5 1e19 0.75", "d2xform -1 -1 0 -1 0 0.8125", "0 255 255 255 255"),
        ("rising-reflected-ellipse", "per", "1 8", "19 55 87 201", "d2ell 0 -3.125 -3.5 1e19 0.75", "d2xform -1 -1 0 -1 0 0.8125", "0 255 255 255 255"),
        ("translucent-rounded", "aliased", "64 11", "51 125 199 145", "d2rrect 0 -89970703125000.0 -1.5625 89970703125000.0 -0.4375 89970703125000.0 0.5625", "d2xf 1 0 2 -2 0 2 10.484375 -0.59375", "1 231 107 19 177"),
        ("translucent-rounded", "per", "64 11", "51 125 199 145", "d2rrect 0 -89970703125000.0 -1.5625 89970703125000.0 -0.4375 89970703125000.0 0.5625", "d2xf 1 0 2 -2 0 2 10.484375 -0.59375", "1 231 107 19 177"),
        ("anchor-in-target", "per", "9 29", "51 125 199 145", "d2ell 0 0.03125 -2.125 9.49261474609375e+18 0.8125", "d2xform 1 -1 0 -1.25 12.59375 -0.25", "0 231 107 19 177"),
        ("anchor-below-target", "per", "64 11", "51 125 199 145", "d2rrect 0 -1507720947265625.0 -3.0 1507720947265625.0 -2.25 1507720947265625.0 0.375", "d2xf 1 0 1 1 0 0.5 61.625 12.15625", "1 231 107 19 177"),
        ("sample-tie-offscreen-rising", "per", "8 1", "19 55 87 201", "d2ell 0 1.5 -3.5 3.33e17 0.23", "d2xform 1 1 0 -1 0.0625 -2.4375", "0 255 255 255 255"),
        ("sample-tie-offscreen-aliased", "aliased", "3 3", "19 55 87 201", "d2ell 0 0 0.5 1e16 0.5625", "d2xform 1 1 0 1 0.5 -2.4375", "0 255 255 255 255"),
        ("sample-tie-offscreen-falling", "per", "17 11", "19 55 87 201", "d2ell 0 -0.2 -1.25 3.5e15 0.23", "d2xform 1 -1 0 -1 0 -1.1875", "0 255 255 255 255"),
        ("falling-sample-lower-edge", "aliased", "8 8", "19 55 87 201", "d2ell 0 0 0 4e18 0.25", "d2xf 1 0 -1 1 0 1 3.25 1.953125", "1 255 255 255 255"),
        ("falling-sample-upper-edge", "aliased", "8 8", "19 55 87 201", "d2ell 0 0 0 4e18 0.25", "d2xform -1 1 0 1 3.25 1.453125", "0 255 255 255 255"),
        ("falling-sample-reversed-winding", "aliased", "8 8", "19 55 87 201", "d2ell 0 0 0 4e18 0.25", "d2xf 1 0 -1 1 0 -1 3.25 1.953125", "1 255 255 255 255"),
        ("falling-sample-rounded", "aliased", "8 8", "19 55 87 201", "d2rrect 0 -4e18 -0.25 4e18 0.25 4e18 0.25", "d2xform -1 1 0 1 3.25 1.953125", "0 255 255 255 255"),
        ("falling-sample-translated-ellipse", "aliased", "9 13", "19 55 87 201", "d2ell 0 -1.7934348 3.6611466 4503599627370496 1.0230217", "d2xf 1 0 -1 1 0 -1 10.125 -4.483601", "1 255 255 255 255"),
        ("falling-sample-rounded-narrow-target", "aliased", "1 5", "19 55 87 201", "d2rrect 0 -4503599627370496 0.8458766 4503599627370496 3.8022418 4503599627370496 1.4781827", "d2xf 1 0 -1 1 0 -1 -0.875 5.617389", "1 255 255 255 255"),
        ("falling-sample-lower-edge", "per", "8 8", "19 55 87 201", "d2ell 0 0 0 4e18 0.25", "d2xf 1 0 -1 1 0 1 3.25 1.953125", "1 255 255 255 255"),
        ("falling-sample-upper-edge", "per", "8 8", "19 55 87 201", "d2ell 0 0 0 4e18 0.25", "d2xform -1 1 0 1 3.25 1.453125", "0 255 255 255 255"),
        ("falling-sample-one-eighth-shift", "per", "8 8", "19 55 87 201", "d2ell 0 0 0 4e18 0.25", "d2xf 1 0 -1 1 0 1 3.25 2.078125", "1 255 255 255 255"),
        ("falling-sample-reversed-winding", "per", "8 8", "19 55 87 201", "d2ell 0 0 0 4e18 0.25", "d2xf 1 0 -1 1 0 -1 3.25 1.953125", "1 255 255 255 255"),
        ("falling-sample-rounded", "per", "8 8", "19 55 87 201", "d2rrect 0 -4e18 -0.25 4e18 0.25 4e18 0.25", "d2xform -1 1 0 1 3.25 1.953125", "0 255 255 255 255"),
        ("falling-sample-translucent-narrow", "per", "2 11", "19 55 87 201", "d2ell 0 1.5195336 -1.5520183 4503599627370496 0.47500965", "d2xf 1 0 -1 1 0 1 0.4375 1.676329", "1 249 211 85 177"),
    ] {
        writeln!(s, "case fill-wide-diagonal-band-{name}-{aa}
d2target {target}
d2aa {aa}
d2clear {clear}
{figure}
{transform}
d2fillg {fill}
d2read
end");
    }
    let infinite = "0xff800000 0xff800000 0x7f800000 0x7f800000";
    let maximum = "-3.4028235e38 -3.4028235e38 3.4028235e38 3.4028235e38";
    let identity = "1 0 0 1 0 0";
    let shear = "1 0.25 -0.375 1 0.125 -0.75";
    let polygon = "d2path 0 wind m 0.25 0.25 7.75 1 4.5 7.75 1.5 5 z\n";
    let ellipse = "d2ell 0 4 4 3.75 3\n";
    for (name, bounds, matrix, geometry) in [
        ("maximum", maximum, identity, ""),
        ("maximum-shear", maximum, shear, ""),
        ("infinite-rotated", infinite, "0 1 -1 0 8 0", ""),
        ("infinite-collapsed", infinite, "0 0 0 0 4 4", ""),
        ("infinite-nan-transform", infinite, "0x7fc00000 0 0 1 0 0", ""),
        ("mixed-reversed", "3.4028235e38 0x7f800000 0xff800000 -3.4028235e38", shear, ""),
        ("maximum-polygon", maximum, shear, polygon),
        ("infinite-curve", infinite, shear, ellipse),
        ("nan-left", "0x7fc00000 1 6 6", identity, ""),
        ("nan-top", "1 0x7fc12345 6 6", shear, ""),
        ("nan-right-polygon", "1 1 0x7fc00000 6", shear, polygon),
        ("nan-bottom-curve", "1 1 6 0x7fc00000", shear, ellipse),
    ] {
        let mask = if geometry.is_empty() { "" } else { " 0" };
        writeln!(s, "case layer-content-{name}
d2target 8 8
d2clear 19 55 87 201
{geometry}d2xform {matrix}
d2layer {bounds} 0.625{mask}
d2xform {identity}
d2fill 0 0 8 8 251 129 73 217
d2poplayer
d2fill 6 6 8 8 21 173 81 255
d2read
end");
    }
    for (name, bounds, matrix, geometry, parent) in [
        ("horizontal", "0xff7fffff 2.375 0x7f7fffff 6.125", shear, "", ""),
        ("vertical-reversed", "6.125 0x7f800000 2.375 0xff7fffff", "0 1 -1 0 8 0", "", ""),
        ("thin", "0xff800000 2.375 0x7f800000 2.477", "0.25 0 0 0.5 0.125 0.75", "", ""),
        ("empty", "2.375 0xff7fffff 2.375 0x7f7fffff", shear, "", ""),
        ("masked-outside", "0xff800000 -2.25 0x7f800000 -0.125", shear, polygon, ""),
        ("masked-left-infinity", "0xff800000 1.375 6.25 6.625", identity, polygon, ""),
        ("masked-upper-infinity", "1.125 0xff800000 6.25 6.625", shear, ellipse, ""),
        ("coincident-infinities", "0x7f800000 2.375 0x7f800000 6.125", shear, polygon, ""),
        ("masked-clipped", "2.375 0xff7fffff 2.477 0x7f800000", "0 1 -1 0 8 0", ellipse, "d2clip 1.375 1.125 5.875 5.25 per\n"),
    ] {
        let mask = if geometry.is_empty() { "" } else { " 0" };
        for (phase, close) in [
            ("open", ""),
            ("popped", if parent.is_empty() { "d2poplayer\n" } else { "d2poplayer\nd2unclip\n" }),
        ] {
            writeln!(s, "case layer-span-{name}-{phase}
d2target 8 8
d2clear 19 55 87 201
{parent}{geometry}d2xform {matrix}
d2layer {bounds} 0.625{mask}
d2xform {identity}
d2fill 0 0 8 8 251 129 73 217
{close}d2read
end");
        }
    }
    let partial_fill = "d2fill 2.25 0.5 4.625 5.75 39 251 19 241\n";
    let full_fill = "d2fill 0 0 8 8 251 129 73 217\n";
    let dense = "0.625 0.125 0.125 0.625 0 2";
    let top_infinite = "1.375 0xff800000 6.625 5.75";
    let bottom_infinite = "1.375 1.125 6.625 0x7f800000";
    let outer = "d2clip 1.375 0.625 6.625 5.125 per\n";
    let inner = "d2clip 0.125 2.375 5.125 6.625 aliased\n";
    for (name, limits, matrix, opacity, parent, child, paint) in [
        ("identity", top_infinite, identity, "0.625", "", "", full_fill),
        ("right-angle", bottom_infinite, "0 1 -1 0 8 0", "0.625", "", "", full_fill),
        ("top-shear", top_infinite, shear, "0.625", "", "", full_fill),
        ("bottom-partial", bottom_infinite, dense, "0.625", "", "", partial_fill),
        ("left-negative-zero", "0xff800000 1.125 6.625 5.75", "1 -0 -0.375 1 0.125 -0.75", "0.625", "", "", full_fill),
        ("right-overflowing-transform", "0x7f800000 1.125 1.375 5.75", "1.5 -0.5 0.25 1.25 -1 2", "1", "", "", full_fill),
        ("two-aligned", "1.375 1.125 0x7f800000 0x7f800000", dense, "0.5", "", "", partial_fill),
        ("two-cancel", "1.375 0xff800000 0x7f800000 5.75", dense, "0.5", "", "", full_fill),
        ("zero-opacity", bottom_infinite, dense, "0", "", "", full_fill),
        ("empty-surface", top_infinite, shear, "1", "", "", ""),
        ("nested-clips", bottom_infinite, dense, "0.5", outer, inner, partial_fill),
        ("transform-infinity", bottom_infinite, "0.625 0.125 0.125 0x7f800000 0 2", "0.625", outer, "", full_fill),
        ("transform-y-infinity", "0xff800000 1.2109375 3.291015625 -1.3701171875", "2 0xff800000 -0.5 0.625 1.369140625 0.8740234375", "0.625", "", "", partial_fill),
        ("transform-right-infinity", "0x7f800000 2.625 -7.9423828125 -2.3896484375", "0x7f800000 0.5 -0.5 -2 1.9306640625 2.05078125", "0.625", "", "", partial_fill),
        ("transform-left-infinity", "0x7f800000 -5.46484375 -7.5703125 -4.3662109375", "0xff800000 1 -1 -2 -3.546875 2.8828125", "0.625", "", "", full_fill),
    ] {
        for phase in ["open", "popped"] {
            let pop_layer = if phase == "popped" { "d2poplayer\n" } else { "" };
            let pop_parent = if phase == "popped" && !parent.is_empty() { "d2unclip\n" } else { "" };
            let pop_child = if phase == "popped" && !child.is_empty() { "d2unclip\n" } else { "" };
            writeln!(s, "case layer-infinite-{name}-{phase}
d2target 8 8
d2clear 19 55 87 201
{parent}d2xform {matrix}
d2layer {limits} {opacity}
d2xform {identity}
{child}{paint}{pop_child}{pop_layer}{pop_parent}d2read
end");
        }
    }
    let below_overflow = "0xdf800000 0xdeffffff 5.25 0x5effffff";
    let at_overflow = "0xdf800000 0xdf000000 5.25 0x5f000000";
    let above_overflow = "0xdf800000 0xdf000001 5.25 0x5f000001";
    let axis_rect = "d2rect 0 0xdf800000 0xdf000000 5.25 0x5f000000\n";
    let narrow_rect = "d2rect 0 0xdf7fffff 0xdf000000 4.75 0x5f000000\n";
    let four_edges = "d2path 0 alt m 0xdf800000 0xdf000000 5.25 0xdf000000 5.25 0x5f000000 0xdf800000 0x5f000000 0xdf800000 0xdf000000 z\n";
    let empty_clip = "d2clip 6.125 1.375 7.125 6.875 aliased\n";
    for (name, limits, matrix, opacity, geometry, parent, paint) in [
        ("below-overflow", below_overflow, identity, "1", "", "", partial_fill),
        ("at-overflow", at_overflow, identity, "1", "", "", partial_fill),
        ("above-overflow", above_overflow, identity, "0.625", "", outer, partial_fill),
        ("above-opacity-zero", above_overflow, identity, "0", "", "", full_fill),
        ("above-empty-paint", above_overflow, identity, "0.625", "", "", ""),
        ("above-disjoint-clip", above_overflow, identity, "0.625", "", empty_clip, full_fill),
        ("reflected", "1.625 0xdf000000 0x5f800000 0x5f000000", "-1 0 0 1 8 0", "0.5", "", outer, partial_fill),
        ("rotated", "0xdf000000 0xdf800000 0x5f000000 5.25", "0 1 -1 0 8 0", "0.625", "", "", partial_fill),
        ("scaled-below", above_overflow, "0.25 0 0 0.625 1.125 0.25", "1", "", "", full_fill),
        ("rect-mask", at_overflow, identity, "0.625", axis_rect, outer, partial_fill),
        ("rect-mask-narrow", at_overflow, identity, "1", narrow_rect, "", partial_fill),
        ("path-mask", at_overflow, identity, "0.625", four_edges, "", ""),
        ("scan-guard-rasterizer", "-1.9e19 -1e20 1e30 1e30", shear, "0", "", "", ""),
        ("scan-guard-painted", "-1.9e19 -1e20 1e30 1e30", shear, "0.625", "", "", partial_fill),
        ("scan-guard-copy", "-1.8223335715612724e30 -6.951011656636723e33 2.4982054627973114e30 6.198205211103514e19", "0.5 -0.5 0.5 0.5 0.125 0", "0.625", "", "", partial_fill),
    ] {
        let mask = if geometry.is_empty() { "" } else { " 0" };
        for phase in ["open", "popped"] {
            let pop_layer = if phase == "popped" { "d2poplayer\n" } else { "" };
            let pop_parent = if phase == "popped" && !parent.is_empty() { "d2unclip\n" } else { "" };
            writeln!(s, "case layer-finite-{name}-{phase}
d2target 8 8
d2clear 19 55 87 201
{parent}{geometry}d2xform {matrix}
d2layer {limits} {opacity}{mask}
d2xform {identity}
{paint}{pop_layer}{pop_parent}d2read
end");
        }
    }
    for (name, rect, matrix) in [
        ("preserve-contour", ["-3.0964661298028205e30", "-3.9651301060803554e30", "9.18635766443676e32", "1.8144642483884173e27"], "1 0.25 0 1 0.125 -0.75"),
        ("drop-contours", ["-1.8223335715612724e30", "-6.951011656636723e33", "2.4982054627973114e30", "6.198205211103514e19"], "0.5 -0.5 0.5 0.5 0.125 0"),
    ] {
        let [left, top, right, bottom] = rect;
        for aa in ["aliased", "per"] {
            writeln!(s, "case layer-finite-fill-{name}-{aa}
d2target 8 8
d2clear 19 55 87 201
d2path 0 alt m {left} {top} {right} {top} {right} {bottom} {left} {bottom} z m 1 1 5 1 5 5 1 5 z
d2xform {matrix}
d2aa {aa}
d2fillg 0 251 129 73 217
d2read
end");
        }
    }
    let cut_polygon = "d2path 0 alt m 0.25 0.25 7.75 1 4.5 7.75 1.5 5 z\n";
    let cut_attached = "d2path 0 wind m 1.203125 9.357421875 0.8291015625 5.181640625 8.6044921875 -1.6630859375 5.0205078125 7.3095703125 3.4755859375 0.2431640625 z\nd2xf 1 0 1 0.125 -0.25 0.875 -0.09375 0.15625\n";
    let cut_reflected = "d2path 0 alt m -1.9443359375 3.1435546875 5.37890625 -0.2744140625 0.0966796875 5.8310546875 6.9501953125 -0.8857421875 z\nd2xf 1 0 -1 0.125 0 1 8.375 -0.3125\n";
    for (name, geometry, world, bounds, mask, opacity, clip, paint) in [
        ("sheared", cut_polygon, shear, "1 1 6 6", 0, "0.625", "", full_fill),
        ("reversed-x", cut_polygon, shear, "6 1 1 6", 0, "0.625", "", full_fill),
        ("reversed-y", cut_polygon, shear, "1 6 6 1", 0, "0.625", "", full_fill),
        ("left-infinite", cut_polygon, shear, "0xff800000 1 6 6", 0, "0.625", "", full_fill),
        ("right-infinite", cut_polygon, shear, "1 1 0x7f800000 6", 0, "0.625", "", full_fill),
        ("attached", cut_attached, "0.625 0 0 1.5 -1 1.5", "0.5361328125 0xff800000 4.70849609375 4.7978515625", 1, "0.625", outer, full_fill),
        ("reflected", cut_reflected, "0.5 -0.5 0.5 0.5 -0.3125 1.28125", "-1.60986328125 0xff800000 0.32275390625 1.826171875", 1, "0.5", outer, full_fill),
        ("right-angle", "d2rect 0 -9.223372036854776e18 -9.223372036854776e18 4.75 9.223372036854776e18\n", "0 1 -1 0 8 0", "-9.223372036854776e18 -1.8446744073709552e19 9.223372036854776e18 5.25", 0, "0.625", outer, partial_fill),
        ("invalid-surface", "d2path 0 alt m -1e30 -5.125 3.875 -5.125 5.125 1e18 -1e30 1e18 z\n", shear, "-1e20 -1.9e19 8e18 1.9e19", 0, "0", "", ""),
        ("invalid-rotated", "d2path 0 alt m -8e18 -1.2e19 4e19 3.25 -8e18 1e18 z\n", "0 1 -1 0 8 0", "-4e19 -1e30 1.2e19 8e18", 0, "0", "", ""),
    ] {
        for phase in ["open", "popped"] {
            let mut finish = "";
            if phase == "popped" {
                finish = if clip.is_empty() { "d2poplayer\n" } else { "d2poplayer\nd2unclip\n" };
            }
            writeln!(s, "case layer-cut-{name}-{phase}
d2target 8 8
d2clear 19 55 87 201
{geometry}{clip}d2xform {world}
d2layer {bounds} {opacity} {mask}
d2xform {identity}
{paint}{finish}d2read
end");
        }
    }
    let interrupted_triangle = "d2path 0 alt m -1.2e19 -1.2e19 1e18 3.25 -1.2e19 1e30 z\n";
    let single_axis_cut = "d2path 0 alt m -5.125 -8e18 1e20 3.25 -5.125 1.2e19 z\n";
    for (name, geometry, transform, bounds, clip, opacity) in [
        ("broken-triangle", interrupted_triangle, identity, "-1.9e19 -4e18 1.2e19 4e19", "", "0.625"),
        ("broken-triangle-scaled", interrupted_triangle, "1e-18 0 0 1e-18 4.125 3.375", "-1.9e19 -4e18 1.2e19 4e19", outer, "0.625"),
        ("axis-intercepts", single_axis_cut, identity, "-1e30 -1.9e19 5.125 1e20", "", "0.625"),
        ("mixed-intercepts", "d2path 0 alt m -1e26 -6e23 8e18 -3e23 6e18 1e21 -1e26 1e21 z\n", shear, "-1e18 -6e23 1e19 2e21", "", "0"),
        ("finite-triangle", "d2path 0 alt m -8e18 -1.2e19 4e19 3.25 -8e18 1e18 z\n", "1e-18 0 0 1e-18 4.125 3.375", "-4e19 -1e30 1.2e19 8e18", "", "0.625"),
        ("mixed-x-cut", "d2path 0 wind m -6e28 -2e20 4e28 7.25 -3e28 3e22 z\n", "1 0.25 -0.375 1 3.125 4.375", "-8e28 -4e20 2.5e28 4e22", "", "0.625"),
    ] {
        for phase in ["open", "popped"] {
            let finish = match (phase, clip.is_empty()) {
                ("open", _) => "",
                (_, true) => "d2poplayer\n",
                (_, false) => "d2poplayer\nd2unclip\n",
            };
            writeln!(s, "case layer-incomplete-{name}-{phase}
d2target 8 8
d2clear 19 55 87 201
{geometry}{clip}d2xform {transform}
d2layer {bounds} {opacity} 0
d2xform {identity}
{full_fill}{finish}d2read
end");
        }
    }
    let wide_mask = "d2path 0 alt m -1e21 -1e21 1e21 -1e21 1e21 1e21 -1e21 1e21 z";
    let holed_mask = "d2path 0 alt m -1e21 -1e21 1e21 1e21 1e21 2e21 -1e21 1e21 z m 2.125 2.125 5.25 2.125 5.25 5.25 2.125 5.25 z";
    let oversized = "-3e21 -3e21 3e21 3e21";
    let left_with_hole = "d2path 0 alt m -1e21 -1e21 5.25 -1e21 5.25 1e21 -1e21 1e21 z m 2.125 2.125 5.25 2.125 5.25 5.25 2.125 5.25 z";
    let upper_with_disjoint = "d2path 0 alt m -1e21 -1e21 1e21 -1e21 1e21 2.25 -1e21 2.25 z m 10 2 15 2 15 6 10 6 z";
    let offscreen_above = "d2path 0 alt m -1e21 -1e21 1e21 1e21 1e21 2e21 -1e21 1e21 z";
    let offscreen_below = "d2path 0 alt m -2.05e19 1.55e19 2.05e19 -1.55e19 2.05e19 -4.5e19 -2.05e19 -1.75e19 z";
    for (name, mask, transform, bounds) in [
        ("both-signs", wide_mask, shear, oversized),
        ("scaled", wide_mask, "0.01 0 0 0.01 0 0", oversized),
        ("nan-with-hole", holed_mask, identity, oversized),
        ("left-only", "d2path 0 alt m -1e21 -1e21 5.25 -1e21 5.25 1e21 -1e21 1e21 z", identity, oversized),
        ("partial-height", "d2path 0 alt m -1e21 -1e21 1e21 -1e21 1e21 2.25 -1e21 2.25 z", "1 0 -0.125 1 0.125 -0.75", oversized),
        ("split-intervals", "d2path 0 alt m -1e21 -1e21 1e21 -1e21 1e21 2.25 -1e21 2.25 z m -1e21 4.75 1e21 4.75 1e21 1e21 -1e21 1e21 z", "1 0 -0.125 1 0.125 -0.75", oversized),
        ("infinite-span", wide_mask, shear, "0xff800000 -3e21 0x7f800000 3e21"),
        ("max-span", holed_mask, identity, "-3e21 0xff7fffff 3e21 0x7f7fffff"),
        ("rectangle-with-hole", left_with_hole, identity, oversized),
        ("rectangle-reflected", left_with_hole, "-1 0 0 1 8 0", oversized),
        ("rectangle-turned", upper_with_disjoint, "0 1 -1 0 8 0", oversized),
        ("rectangle-with-hole-infinite", left_with_hole, identity, "0xff800000 -3e21 0x7f800000 3e21"),
        ("rectangle-turned-max", upper_with_disjoint, "0 1 -1 0 8 0", "-3e21 0xff7fffff 3e21 0x7f7fffff"),
        ("rectangle-with-hole-small", left_with_hole, "1e-18 0 0 1e-18 0 0", oversized),
        ("rectangle-segmented", "d2path 0 alt m -1e21 -1e21 0 -1e21 5.25 -1e21 5.25 0 5.25 1e21 0 1e21 -1e21 1e21 -1e21 0 z m 2.125 2.125 5.25 2.125 5.25 5.25 2.125 5.25 z", identity, oversized),
        ("rectangle-retraced-turned", "d2path 0 alt m -1e21 -1e21 5.25 -1e21 5.25 1e21 5.25 -1e21 -1e21 -1e21 -1e21 1e21 -1e21 -1e21 z m 2.125 2.125 5.25 2.125 5.25 5.25 2.125 5.25 z", "0 1 -1 0 8 0", oversized),
        ("outside-above", offscreen_above, "0.015 0 0 0.015 0 0.25", oversized),
        ("outside-above-span", offscreen_above, "0.018 0 0 0.018 0 0.5", "0xff800000 -3e21 0x7f800000 3e21"),
        ("outside-below", offscreen_below, "1 0 0 1 0.125 2.5", oversized),
        ("outside-below-max", offscreen_below, "1 0 0 1 0.125 2.5", "-3e21 0xff7fffff 3e21 0x7f7fffff"),
    ] {
        for (phase, opacity, paint, finish) in [
            ("open", "0.625", full_fill, ""),
            ("zero", "0", "", "d2poplayer\n"),
            ("popped", "0.625", full_fill, "d2poplayer\n"),
        ] {
            writeln!(s, "case layer-finite-copy-{name}-{phase}
d2target 8 8
d2clear 19 55 87 201
{mask}
d2xform {transform}
d2layer {bounds} {opacity} 0
d2xform {identity}
{paint}{finish}d2read
end");
        }
    }
    writeln!(s, "case layer-finite-copy-outside-no-right
d2target 8 8
d2clear 19 55 87 201
d2path 0 wind m -3.0179130686885453e28 5.625 -3.0179130686885453e28 -2.1515860273450207e29 3.75 -2.1515860273450207e29 z
d2clip 1.25 0.5 7.125 6.75 per
d2xform 0.5 -0.5 0.5 0.5 0.125 -0.75
d2layer -3.3951522022746134e28 -2.4205342807631482e29 5.21875 7.328125 0.625 0
d2xform {identity}
{full_fill}d2poplayer
d2unclip
d2read
end");
    for (name, background, opacity, mask, fill) in [
        ("opacity", "0 0 0 0", "0.8980392156862745", "", "152 152 152 255"),
        ("background", "152 152 152 255", "1", "", "0 0 0 26"),
        ("masked-opacity", "0 0 0 0", "0.8980392156862745", "d2rect 0 0 0 2 2\n", "152 152 152 255"),
        ("coverage-48", "0 0 0 0", "1", "d2rect 0 0 0 0.75 2\n", "253 253 253 255"),
        ("coverage-56", "0 0 0 0", "1", "d2rect 0 0 0 0.875 2\n", "251 251 251 255"),
    ] {
        let geometry = if mask.is_empty() { "" } else { " 0" };
        writeln!(s, "case layer-rounding-{name}
d2target 2 2
d2clear {background}
{mask}d2layer 0 0 2 2 {opacity}{geometry}
d2fill 0 0 2 2 {fill}
d2poplayer
d2read
end");
    }
    for (name, layer, brush, background) in [
        ("ordinary", "1", "42 83 197 230 0.61", "0 0 0 0"),
        ("combined-rounding", "0.625", "42 83 197 230 0.61", "29 37 83 121"),
        ("low-opacity", "0.23", "42 83 197 189 0.3", "0 0 0 0"),
        ("same-alpha-other-color", "0.625", "231 20 9 230 0.61", "29 37 83 121"),
        ("zero-layer", "0", "42 83 197 255 1", "29 37 83 121"),
        ("zero-alpha", "0.625", "42 83 197 0 1", "29 37 83 121"),
        ("negative-brush", "0.625", "42 83 197 230 -1", "29 37 83 121"),
        ("nan-brush", "0.625", "42 83 197 230 nan", "29 37 83 121"),
        ("nan-layer", "nan", "42 83 197 230 0.61", "29 37 83 121"),
        ("clamped-layer", "2", "42 83 197 60 0.61", "0 0 0 0"),
        ("clamped-brush", "0.625", "42 83 197 60 2", "0 0 0 0"),
        ("clamped-alpha", "0.625", "42 83 197 280 0.61", "29 37 83 121"),
    ] {
        for (bounds, geometry) in [("rect", ""), ("geometry", " 0")] {
            writeln!(s, "case layer-solid-opacity-{name}-{bounds}
d2target 5 3
d2path 0 alt m 0 0 5 1.5 4 3 0 3 z
d2clear {background}
d2layer 0.25 0.125 4.625 2.875 {layer}{geometry} solid {brush}
d2fill 0 0 4 3 189 38 93 241
d2poplayer
d2read
end");
        }
    }
    writeln!(s, "case layer-solid-opacity-rotated-clip
d2target 5 3
d2path 0 alt m 0 0 5 1.5 4 3 0 3 z
d2clear 29 37 83 121
d2clip 0.25 0.5 4.875 2.75 per
d2xform 0 1 -1 0 4.5 0.125
d2layer 0.25 0.125 4.625 2.875 0.625 0 solid 42 83 197 230 0.61
d2xform {identity}
d2fill 0 0 4 3 189 38 93 241
d2poplayer
d2unclip
d2read
end");
    for (name, extent, points, matrix) in [
        ("scan-half", "8388608", "-8388608 -8388608 4.25 -8388608 4.25 8388608 -8388608 8388608", identity),
        ("scan-slope", "8388608", "-1 0.25 8388608 8388608 8388608 -8388608 -1 -8388608", identity),
        ("sheared-fill", "8388607", "-8388607 -8388607 8388607 -8388607 8388607 8388607 -8388607 8388607", shear),
        ("far-outside", "1e9", "1e9 1e9 1e9 1 20 1 20 1e9", shear),
        ("large-half", "1e16", "-1e16 -1e16 4.25 -1e16 4.25 1e16 -1e16 1e16", identity),
        ("large-fill", "1e16", "-1e16 -1e16 1e16 -1e16 1e16 1e16 -1e16 1e16", shear),
    ] {
        for (phase, close) in [("open", ""), ("popped", "d2poplayer\n")] {
            writeln!(s, "case layer-scan-{name}-{phase}
d2target 8 8
d2clear 19 55 87 201
d2path 0 alt m {points} z
d2xform {matrix}
d2layer -{extent} -{extent} {extent} {extent} 0.5 0
d2xform {identity}
d2fill 0 0 8 8 251 129 73 217
{close}d2read
end");
        }
    }
    for (name, setup, clip) in [
        ("positive", "d2path 0 alt m -2 2 c -2 0 2 0 2 2 c 2 4 -2 4 -2 2 z
d2xf 1 0 0x7e800000 0 0 1 0x7e800000 0
d2bounds 1 4 0 0 1 0 0
d2xform 4 0 0 1 0 0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1", false),
        ("negative", "d2path 0 alt m -2 2 c -2 0 2 0 2 2 c 2 4 -2 4 -2 2 z
d2xf 1 0 0x7e800000 0 0 1 0xfe800000 0
d2bounds 1 4 0 0 1 1 0
d2xform 4 0 0 1 1 0
d2layer 0xff800000 0 0x7f800000 3.5 0.625 1", false),
        ("reflected", "d2path 0 alt m -2 2 c -2 0 2 0 2 2 c 2 4 -2 4 -2 2 z
d2xf 1 0 0xfe800000 0 0 1 0x7e800000 0
d2bounds 1 -4 0 0 -1 0 4
d2xform -4 0 0 -1 0 4
d2layer -1 0xff800000 4.5 0x7f800000 0.625 1", true),
        ("nested", "d2path 0 alt m -2 2 c -2 0 2 0 2 2 c 2 4 -2 4 -2 2 z
d2xf 1 0 0x7e800000 0 0 1 0x7e800000 0
d2xf 2 1 2 0 0 1 0 0
d2bounds 2 2 0 0 1 0 0
d2xform 2 0 0 1 0 0
d2layer 0xff800000 0 0x7f800000 3.5 0.625 2", true),
        ("hollow", "d2path 0 alt m -2 2 c -2 0 2 0 2 2 c 2 4 -2 4 -2 2 z h -5 -5 c 9 -8 6 -8 -1 -3 z
d2xf 1 0 0x7e800000 0 0 1 0x7e800000 0
d2bounds 1 -4 0 0 1 0 1
d2xform -4 0 0 1 0 1
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1", true),
        ("split-figures", "d2path 0 alt m -2 2 c -2 0 2 0 2 2 c 2 4 -2 4 -2 2 z m -1 1 c -1 0 2 0 2 1 -1 1 z
d2xf 1 0 0x7e800000 0 0 1 0xfe800000 0
d2bounds 1 -4 0 0 1 3 0
d2xform -4 0 0 1 3 0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1", false),
        ("finite-translate-control", "d2path 0 alt m -2 2 c -2 0 2 0 2 2 c 2 4 -2 4 -2 2 z
d2xf 1 0 0x7e800000 0 0 1 7 0
d2bounds 1 4 0 0 1 0 0
d2xform 4 0 0 1 0 0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1", false),
    ] {
        for (stage, pop) in [("back", false), ("pop", true)] {
            writeln!(s, "case layer-path-nan-x-{name}-{stage}
d2target 6 5
d2clear 19 55 87 201");
            if clip {
                writeln!(s, "d2clip 0.25 0.5 4.5 3.75 per");
            }
            writeln!(s, "{setup}
d2xform 1 0 0 1 0 0
d2fill 0 0 6 5 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
                if clip {
                    writeln!(s, "d2unclip");
                }
                writeln!(s, "d2fill 0 0 1 1 233 101 59 255");
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, left, right, scale, offset, world_x, world_y, clip) in [
        ("positive", "-0.125", "4", "0x7d000000", "0x7c000000", "32", "0", false),
        ("negative", "-4", "0.125", "0x7d000000", "0xfc000000", "32", "0", false),
        ("reflected-clipped", "-0.125", "4", "0x7d000000", "0x7c000000", "-32", "-2", true),
        ("reflected-source", "-4", "0.125", "0xfd000000", "0x7c000000", "32", "-4", false),
        ("spans-control", "-0.125", "4", "0x7d000000", "0", "32", "0", false),
        ("finite-scale-control", "-0.125", "4", "0x7d000000", "0x7c000000", "16", "0", false),
    ] {
        for (stage, pop) in [("back", false), ("pop", true)] {
            writeln!(s, "case layer-path-staged-x-{name}-{stage}
d2target 5 7
d2clear 19 55 87 201");
            if clip {
                writeln!(s, "d2clip 1.25 1.5 4.5 5.25 per");
            }
            writeln!(s, "d2path 0 alt m {left} 3 c {left} -3 {right} -3 {right} 3 c {right} 9 {left} 9 {left} 3 z
d2xf 1 0 {scale} 0 0 1 {offset} 0
d2bounds 1
d2bounds 1 {world_x} 0 0 1 0 {world_y}
d2xform {world_x} 0 0 1 0 {world_y}
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2xform 1 0 0 1 0 0
d2fill 0 0 5 7 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
                if clip {
                    writeln!(s, "d2unclip");
                }
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, path, attached, world, opacity, clip) in [
        ("y-limit", "m -2 -2 c -2 -4 4 -4 4 -2 c 4 0 -2 0 -2 -2 z",
            "0x7f000000 0 0 -1 0 2", "-2 0 0 0.75 -0.75 0.8125", ".625", false),
        ("y-negative", "m -2 -2 c -2 -4 4 -4 4 -2 c 4 0 -2 0 -2 -2 z",
            "0x7f000000 0 0 -1 0 -2", "-2 0 0 -0.75 0.5 5.5", ".625", false),
        ("x", "m -8 -2 c -8 -4 16 -4 16 -2 c 16 0 -8 0 -8 -2 z",
            "0x7d800000 0 0 4 0x7e800000 0", "2 0 0 0.25 0 6", ".625", false),
        ("both-reflected", "m -8 -2 c -8 -4 16 -4 16 -2 c 16 0 -8 0 -8 -2 z",
            "0xfe800000 0 0 -2 0x7f000000 -4", "1 0 0 0.5 0 2", ".625", true),
        ("y-zero-opacity", "m -2 -2 c -2 -4 4 -4 4 -2 c 4 0 -2 0 -2 -2 z",
            "0x7f000000 0 0 -1 0 2", "-2 0 0 0.75 -0.75 0.8125", "0", true),
        ("y-single-cubic", "m -16 -2 c -16 -4 4 -4 4 -2 -16 0 z",
            "0xfe800000 0 0 1 0 4", "4 0 0 -1 0 5", "1", false),
    ] {
        for (stage, pop) in [("back", false), ("pop", true)] {
            writeln!(s, "case layer-path-inverse-{name}-{stage}
d2target 6 7
d2clear 19 55 87 201");
            if clip {
                writeln!(s, "d2clip 0.5 1.25 4.25 5.5 per");
            }
            writeln!(s, "d2path 0 alt {path}
d2xf 1 0 {attached}
d2inv {attached}
d2bounds 1 {world}
d2xform {world}
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 {opacity} 1
d2xform 1 0 0 1 0 0
d2fill 0 0 6 7 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
                if clip {
                    writeln!(s, "d2unclip");
                }
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, path, attached, world, clip) in [
        ("above", "m -2 -2 c -2 -4 4 -4 4 -2 c 4 -1 -2 -1 -2 -2 z",
            "0x7f000000 0 0 -2 0 0", "-2 0 0 0.375 -0.75 3.5", false),
        ("below", "m -3 2 c -3 0.125 4 0.125 4 2 c 4 4 -3 4 -3 2 z",
            "0xff000000 0 0 -2 0 0", "-2 0 0 -0.375 0.5 1", true),
        ("right", "m 0.125 2 c 0.125 -1 8 -1 8 2 c 8 5 0.125 5 0.125 2 z",
            "0x7e800000 0 0 4 0xfe000000 0", "1.5 0 0 0.25 0 1", false),
        ("left-reflected", "m -8 2 c -8 -1 -0.125 -1 -0.125 2 c -0.125 5 -8 5 -8 2 z",
            "0xfe800000 0 0 -4 0xfe000000 0", "-1.5 0 0 -0.25 0 1", true),
    ] {
        for (stage, pop) in [("back", false), ("pop", true)] {
            writeln!(s, "case layer-path-inverse-zero-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201");
            if clip {
                writeln!(s, "d2clip 0.5 1.25 6.25 5.5 per");
            }
            writeln!(s, "d2path 0 alt {path}
d2bounds 0
d2xf 1 0 {attached}
d2inv {attached}
d2bounds 1 {world}
d2xform {world}
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
                if clip {
                    writeln!(s, "d2unclip");
                }
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, radius, scale, world_x) in [
        ("below", "0x405fffff", "0x7f000000", "1"),
        ("limit", "3.5", "0x7f000000", "1"),
        ("above", "0x40600001", "0x7f000000", "1"),
        ("above-reflected", "0x40600001", "0xff000000", "-1"),
        ("small-reflected", "2.5", "0xff000000", "-1"),
        ("clamped-reflected", "20", "0xff000000", "-1"),
    ] {
        for (stage, pop) in [("back", false), ("pop", true)] {
            writeln!(s, "case layer-rounded-exchanged-x-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2rrect 0 -5.5 0.25 5.5 2.5 {radius} 0.75
d2xf 1 0 0 {scale} 1.75 0 0 0.875
d2bounds 1
d2bounds 1 0 -1 {world_x} 0 -1.625 3.5
d2xform 0 -1 {world_x} 0 -1.625 3.5
d2layer 0xff800000 1 0x7f800000 7 0.625 1
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, l, r, scale, offset, world_x, dx) in [
        ("below", "-7.5", "3.5", "0x7f000000", "524286.96875", "1", "0"),
        ("limit", "-7.5", "3.5", "0x7f000000", "524287", "1", "0"),
        ("above", "-7.5", "3.5", "0x7f000000", "524287.03125", "1", "0"),
        ("above-reflected", "-7.5", "3.5", "0xff000000", "-524287.03125", "-1", "0"),
        ("translated-above", "-7.5", "3.5", "0x7f000000", "524286.28125", "1", "0.75"),
        ("right-infinity", "-3.5", "7.5", "0x7f000000", "-524287.03125", "1", "0"),
    ] {
        for (stage, pop) in [("back", false), ("pop", true)] {
            writeln!(s, "case layer-rounded-mixed-inset-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2rrect 0 {l} 0.25 {r} 2.5 3.5 0.75
d2xf 1 0 0 {scale} 1.75 0 0 {offset}
d2bounds 1
d2bounds 1 0 -1 {world_x} 0 {dx} 5.25
d2xform 0 -1 {world_x} 0 {dx} 5.25
d2layer 0xff800000 1 0x7f800000 7 0.625 1
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, after, width, height, setup) in [
        ("layer-rounded-mixed-inset-near", "composite", 8, 8,
            "d2rrect 0 -7.5 0.25 3.5 2.5 3.5 0.75
d2xf 1 0 0 0x7f000000 1.75 0 0 0.875
d2bounds 1
d2bounds 1 0 -1 1 0 -1.625 3.5
d2xform 0 -1 1 0 -1.625 3.5
d2layer 0xff800000 1 0x7f800000 7 0.625 1"),
        ("layer-swapped-cubic-inverse-overflow", "composite", 6, 7,
            "d2path 0 alt m -2 -2 c -2 -4 4 -4 4 -2 c 4 0 -2 0 -2 -2 z
d2xf 1 0 0 0x7f000000 -1 0 2 0
d2inv 0 0x7f000000 -1 0 2 0
d2bounds 1 0 0.75 -2 0 -0.75 0.8125
d2xform 0 0.75 -2 0 -0.75 0.8125
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1"),
    ] {
        for (stage, pop) in [("backing", false), (after, true)] {
            writeln!(s, "case {name}-{stage}
d2target {width} {height}
d2clear 19 55 87 201
{setup}
d2xform 1 0 0 1 0 0
d2fill 0 0 {width} {height} 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, after, shape, attached, world) in [
        ("positive-overflow", "composite", "alt m -0.5 2 c -0.5 0 0.5 0 0.5 2 8 2 8 3 -0.5 3 z",
            "0 0x7f000000 1 0 2 0", "0 0.75 2 0 -0.75 2.5"),
        ("reflected-overflow", "composite", "alt m -0.5 2 c -0.5 0 0.5 0 0.5 2 0.5 3 -8 3 -8 2 z",
            "0 0xff000000 1 0 2 0", "0 0.75 -2 0 -0.75 2.5"),
        ("both-infinite", "composite", "alt m -0.5 2 c -0.5 0 0.5 0 0.5 2 8 2 8 3 -8 3 -8 2 z",
            "0 0x7f000000 1 0 2 0", "0 0.75 2 0 -0.75 2.5"),
        ("finite-inverse", "composite", "alt m -2 -2 c -2 -4 4 -4 4 -2 c 4 0 -2 0 -2 -2 z",
            "0 0x7f000000 1 0 0 0", "0 0.75 2 0 -0.75 2.5"),
        ("hollow", "composite", "alt m -2 -2 c -2 -4 4 -4 4 -2 c 4 0 -2 0 -2 -2 z h 0 2 c 0 1 1 2 1 3 z",
            "0 0x7f000000 -1 0 2 0", "0 0.75 -2 0 -0.75 0.8125"),
        ("nan-inverse", "composite", "alt m -0.5 2 c -0.5 0 0.5 0 0.5 2 8 2 8 3 -0.5 3 z",
            "0 0x7f000000 -2 0 2 0", "0 0.375 2 0 -0.75 3.25"),
        ("nan-infinite-ends", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 1 2.5"),
        ("nan-infinite-ends-open-figure", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 o",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 1 2.5"),
        ("nan-infinite-ends-explicit-close", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 -2.5 1 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 1 2.5"),
        ("nan-infinite-ends-finite-junction", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 0.5 1.5 -2.5 1 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 1 2.5"),
        ("nan-infinite-ends-shifted-lines", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 4 2.5 -5 3 z",
            "0 0x7f000000 -2 0 2 0x7e000000", "0 0.5 2 0 -0.75 3"),
        ("nan-infinite-ends-one-device-bound", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 z",
            "0 0xff000000 -2 0 2 0xfe000000", "0 -0.375 0.625 0 -0.75 4"),
        // Adjacent f32 source coordinates project to adjacent device coordinates
        // around 524287 when the exchanged X scale is -2 and X is untranslated.
        ("junction-below-guard", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 0x88ffffdf 1.4166666 -2.5 1 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 0 2.5"),
        ("junction-at-guard", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 0x88ffffe0 1.4166666 -2.5 1 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 0 2.5"),
        ("junction-above-guard", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 0x88ffffe1 1.4166666 -2.5 1 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 0 2.5"),
        ("junction-translated", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 0x88ffffe0 1.4166666 -2.5 1 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 1 2.5"),
        ("junction-reflected", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 0x08ffffe0 1.4166666 o",
            "0 0x7f000000 -2 0 2 0", "0 0.5 2 0 0 2.5"),
        ("junction-negative-guard", "composite", "alt m -2.5 1 c -0.25 -1 0.25 3 3.5 2 0x09000000 1.4166666 -2.5 1 z",
            "0 0x7f000000 -2 0 2 0", "0 0.5 -2 0 0 2.5"),
        // The endpoints touching infinity straddle the guard by one f32 step.
        ("runs-partial", "composite", "alt m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x09ccccb4 2.5 0x00e66666 2.5 0x00e66666 -2.5 0x09ccccb4 -2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 .5 0.625 0 0 2.5"),
        ("runs-touching", "composite", "alt m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x09ccccb3 2.5 0x00e66666 2.5 0x00e66666 -2.5 0x09ccccb4 -2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 .5 0.625 0 0 2.5"),
        ("runs-copy-right", "composite", "alt m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x09ccccb4 2.5 0x00e66666 2.5 0x00e66666 -2.5 0x09ccccb3 -2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 .5 0.625 0 0 2.5"),
        ("runs-blank", "composite", "alt m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x09ccccb4 2.5 0x09cccce6 0.5 0x09ccccb4 -2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 .5 0.625 0 0 2.5"),
        ("runs-partial-open", "composite", "wind m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x89ccccb4 2.5 0x80733333 2.5 0x80733333 -2.5 0x89ccccb4 -2.5 o",
            "0 0x7f000000 -2 0 2 0", "0 .5 -0.625 0 0 2.5"),
        ("runs-partial-translate", "composite", "alt m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x89ccccb3 2.5 0x01933333 2.5 0x01933333 -2.5 0x89ccccb3 -2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 .5 -0.625 0 8 2.5"),
        ("runs-split", "composite", "alt m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x09cccd80 2.5 0x00e66666 2.5 0x00e66666 -2.5 0x09cccd80 -2.5 -5 0 0x09cccd80 2.5 0x00e66666 2.5 0x00e66666 -2.5 0x09cccd80 -2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 .5 0.625 0 0 2.5"),
        ("runs-split-wind", "composite", "wind m -3.5 3 c -.25 4 .25 -4 3.5 -3 0x09cccd80 2.5 0x00e66666 2.5 0x00e66666 -2.5 0x09cccd80 -2.5 -5 0 0x09cccd80 2.5 0x00e66666 2.5 0x00e66666 -2.5 0x09cccd80 -2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 .5 0.625 0 0 2.5"),
        // A finite cubic can reach the guard at either junction with a line at infinity.
        ("finite-guard-below", "composite", "alt m 0x09ccccb4 1 c 0x00e66666 0 0x00e66666 1.25 0x00e66666 2 c 0x00e66666 2.75 0x09cccd9a 3.75 0x09ccccb2 3.5 6 2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-guard-at", "composite", "alt m 0x09ccccb4 1 c 0x00e66666 0 0x00e66666 1.25 0x00e66666 2 c 0x00e66666 2.75 0x09cccd9a 3.75 0x09ccccb3 3.5 6 2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-guard-above", "preserve", "alt m 0x09ccccb4 1 c 0x00e66666 0 0x00e66666 1.25 0x00e66666 2 c 0x00e66666 2.75 0x09cccd9a 3.75 0x09ccccb4 3.5 6 2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-guard-close-at", "composite", "alt m 0x09ccccb3 1 c 0x00e66666 0 0x00e66666 1.25 0x00e66666 2 c 0x00e66666 2.75 0x09cccd9a 3.75 0x09ccccb4 3.5 6 2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-guard-open-at", "composite", "alt m 0x89ccccb4 1 c 0x80e66666 0 0x80e66666 1.25 0x89ccccb3 3.5 6 2.5 o",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 -0.625 0 0 4"),
        ("finite-guard-negative", "composite", "alt m 0x89ccccb4 1 c 0x80e66666 0 0x80e66666 1.25 0x09cccccd 3.5 6 2.5 o",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 -0.625 0 0 4"),
        ("finite-axis-rectangle", "composite", "alt m 0x09cccd9a 0 c 0x09800000 0 0x07000000 0 0x00e66666 0 c 0x00e66666 1 0x00e66666 2 0x00e66666 3 c 0x07000000 3 0x09800000 3 0x09cccd9a 3 6 2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-axis-reflected", "composite", "wind m 0x89cccd9a 0 c 0x89800000 0 0x87000000 0 0x80e66666 0 c 0x80e66666 1 0x80e66666 2 0x80e66666 3 c 0x87000000 3 0x89800000 3 0x89cccd9a 3 6 2.5 o",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 -0.625 0 -.25 4"),
        ("finite-axis-offscreen", "preserve", "alt m 0x09cccd9a 0 c 0x09800000 0 0x07000000 0 0x03000000 0 c 0x03000000 1 0x03000000 2 0x03000000 3 c 0x07000000 3 0x09800000 3 0x09cccd9a 3 -6 2.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-axis-disjoint", "composite", "wind m 0x09cccd9a 0 c 0x09800000 0 0x07000000 0 0x00e66666 0 c 0x00e66666 .25 0x00e66666 .75 0x00e66666 1 c 0x07000000 1 0x09800000 1 0x09cccd9a 1 -6 1 0x09cccd9a 2 0x80e66666 3 0x09cccd9a 4 6 4 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-backing-curve-above", "composite", "alt m 0x09cd7800 -8 c 0x09cd7800 -9 0x00400000 -12 0x00400000 -8 0x00400000 2 0x09cd7800 2 6 2 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-backing-curve-left", "composite", "wind m 0x8119999a 0 c 0x81800000 1 0x8199999a 2 0x8119999a 4 0x09cd7800 4 6 2 0x09cd7800 0 o",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-backing-curve-right", "composite", "alt m 0x09cd7800 0 c 0x09e1c800 1 0x09e67800 2 0x09cd7800 4 0x00400000 4 0x00400000 0 0x09cd7800 0 -6 2 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 0 4"),
        ("finite-right-raster", "composite", "alt m -0.25 1 c -0.25 -1 0.25 3 0.25 2 6 2.5 0.25 3 z",
            "0 0x7f000000 -2 0 2 0", "0 -0.375 0.625 0 -0.75 4"),
        ("finite-right-raster-shallow", "composite", "alt m -2.6469779601696886e-23 -2.5859375 c -2.6469779601696886e-23 -1.765625 2.6469779601696886e-23 -1.84375 2.6469779601696886e-23 4.8046875 6 2.5 2.6469779601696886e-23 -1.0234375 o",
            "0 0x7f000000 3 0 2 0", "0 -.625 .625 0 -.75 2.8125"),
        ("finite-right-raster-shifted", "composite", "alt m -3.552713678800501e-15 -2.4609375 c -3.552713678800501e-15 -2.6484375 3.552713678800501e-15 5.3515625 3.552713678800501e-15 .4921875 6 2.5 3.552713678800501e-15 .6328125 z",
            "0 0x7f000000 3 0 -2.5 0", "0 -.625 .625 0 -.75 .5"),
        ("finite-right-raster-reflected", "composite", "wind m -.03125 1.46875 c -.03125 1.375 .03125 -3.578125 .03125 2.40625 6 2.5 .03125 1.046875 z",
            "0 0x7f000000 3 0 2 0", "0 .625 .625 0 -.75 -.4375"),
        ("finite-right-raster-sample-boundary", "composite", "alt m -.25 -2.375 c -.25 1.0625 .25 2.5 .25 -2.3125 6 2.5 .25 -2.875 z",
            "0 0x7f000000 -2 0 2 0", "0 -.375 .625 0 -.75 5.125"),
        ("finite-right-raster-asymmetric", "composite", "alt m 0x9a000000 0.203125 c 0x99c00000 -0.0625 0x1a400000 -3.21875 0x1a980000 1.8046875 6 2.5 0x1ab80000 10.798828125 z",
            "0 0x7f000000 -2 0 2 0", "0 -.5 .625 0 -.75 1"),
        ("finite-right-raster-two-curves", "composite", "alt m 0xa8800000 -2.25 c 0xa8800000 -4.0 0x28e00000 2.0 0x28e00000 -2.25 c 0xa9400000 3.4375 0xa9000000 -0.875 0x28e00000 1.3125 6 2.5 0x28e00000 -0.0625 z",
            "0 0x7f000000 -2 0 2 0", "0 -.5 .625 0 -.75 1"),
        ("finite-right-raster-separated-runs", "composite", "alt m 0xa1a00000 -0.875 c 0xa1a00000 0.5625 0x21600000 5.875 0x21600000 -3.0 6 2.5 0x21600000 -2.6875 0xa1a00000 5.625 0xa1a00000 3.0625 0x21600000 0.75 -6 3.5 0x21600000 3.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -.5 .625 0 -.75 1"),
        ("finite-right-raster-guard-overflow", "composite", "alt m -.25 4.125 c -.25 -2.75 .25 -1.375 .25 -2.0625 6 2.5 .25 2.4375 z",
            "0 0x7f000000 -2 0 2 0", "0 -.375 .625 0 -.75 7.75"),
        ("finite-right-raster-guard-negative", "composite", "alt m .21875 2.88 c .21875 -.26 -.21875 -.9 -.21875 1.38 -6 2.5 -.19140625 4.76 o",
            "0 0x7f000000 5 0 -2.5 0", "0 -.625 -.625 0 -.75 1.8125"),
        ("finite-right-raster-guard-finite", "composite", "alt m -.25 -2.6875 c -.25 -1.5625 .25 5.6875 .25 .3125 6 2.5 .25 4.5625 z",
            "0 0x7f000000 -2 0 2 0", "0 -.375 .625 0 -.75 4"),
        ("finite-right-raster-forward-overflow", "composite", "alt m -.3125 0 c -.3125 1.6953125 .3125 1.9453125 .3125 .078125 6 2.5 .3125 4.375 z",
            "0 0x7f000000 -2 0 2 0", "0 -.5 .625 0 -.75 1"),
        ("finite-right-raster-forward-reflected", "composite", "alt m .296875 1.4666666666666668 c .23828125 .08333333333333333 -.42431640625 .48333333333333334 -.5 3.2 -6 2.5 -.4609375 .35 z",
            "0 0x7f000000 3 0 -2 0", "0 .625 -.625 0 -.75 -.375"),
        ("finite-right-raster-forward-trailing-lines", "composite", "alt m -.3125 0 c -.3125 1.6953125 .3125 1.9453125 .3125 .078125 .28125 .375 .34375 1.625 6 2.5 .3125 4.375 z",
            "0 0x7f000000 -2 0 2 0", "0 -.5 .625 0 -.75 1"),
        ("finite-right-raster-forward-trailing-duplicate", "composite", "alt m .296875 1.4666666666666668 c .23828125 .08333333333333333 -.42431640625 .48333333333333334 -.5 3.2 -.5 3.2 -6 2.5 -.4609375 .35 z",
            "0 0x7f000000 3 0 -2 0", "0 .625 -.625 0 -.75 -.375"),
        // The finite cubic controls and endpoints are all strictly beyond the guard.
        ("finite-right-closed", "composite", "alt m 0x09ccccb4 1 c 0x09ccccb4 1 0x09cccd80 4 0x09ccccb4 4 -6 2.75 0x09cccd80 3.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -.375 0.625 0 0 4"),
        ("finite-right-open-figure", "composite", "alt m 0x09ccccb4 1 c 0x09ccccb4 1 0x09cccd80 4 0x09ccccb4 4 -6 2.75 0x09cccd80 3.5 o",
            "0 0x7f000000 -2 0 2 0", "0 -.375 0.625 0 0 4"),
        ("finite-right-reflected", "composite", "alt m 0x89ccccb4 1 c 0x89ccccb4 1 0x89cccd80 4 0x89ccccb4 4 6 2.75 0x89cccd80 3.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -.375 -0.625 0 0 4"),
        ("finite-right-translated", "composite", "alt m 0x09ccccb4 1 c 0x09ccccb3 1 0x09cccd80 4 0x09ccccb4 4 -6 2.75 0x09cccd80 3.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -.375 0.625 0 1 4"),
        ("finite-right-two-cubics", "composite", "wind m 0x09ccccb4 1 c 0x09ccccb4 1 0x09cccd80 4 0x09ccccb4 4 c 0x09cccd80 3 0x09cccd80 2 0x09ccccb4 2 -6 2.75 0x09cccd80 3.5 z",
            "0 0x7f000000 -2 0 2 0", "0 -.375 0.625 0 0 4"),
        ("finite-right-reflected-two-cubics", "composite", "wind m 0x89ccccb4 1 c 0x89ccccb2 1 0x89cccd80 4 0x89ccccb4 4 c 0x89cccd80 3 0x89cccd80 2 0x89ccccb4 2 6 2.75 0x89cccd80 3.5 o",
            "0 0x7f000000 -2 0 2 0", "0 -.375 -0.625 0 1 4"),
    ] {
        for (stage, pop) in [("backing", false), (after, true)] {
            writeln!(s, "case layer-swapped-cubic-{name}-{stage}
d2target 8 8
d2clear 19 55 87 201
d2path 0 {shape}
d2xf 1 0 {attached}
d2inv {attached}
d2bounds 1
d2bounds 1 {world}
d2xform {world}
d2layer 0xff800000 1 0x7f800000 7 0.625 1
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255");
            if pop {
                writeln!(s, "d2poplayer");
            }
            writeln!(s, "d2read\nend");
        }
    }
    for (name, start, first, second, controls, last, tail, scale, shift) in [
        ("chord", ".3125", ".25", ".125", ".625 .75 -.625 3.25", "-.125", "-6 2.5 -.25 5.375", "0x7f000000", "-131072"),
        ("join-at-guard", ".3125", ".25", ".125", ".625 .75 -.625 3.25", "-.125", "-6 2.5 -.25 5.375", "0x7f000000", "-131073"),
        ("reflected-control-overflow", "-.3125", "-.25", "-.125", "-.6875 .75 .6875 3.25", ".125", "6 2.5 .25 5.375", "0xff000000", "-131072"),
        ("both-overflow", ".3125", ".5625", ".125", ".625 .75 -.625 3.25", "-.125", "-6 2.5 -.25 5.375", "0x7f000000", "-131072"),
        ("both-overflow-reflected", "-.3125", "-.5625", "-.125", "-.625 .75 .625 3.25", ".125", "6 2.5 .25 5.375", "0xff000000", "-131073"),
        ("first-only-reflected", "-.3125", "-.5625", "-.125", "-.078125 .75 .125 3.25", ".125", "6 2.5 .25 5.375", "0xff000000", "-131072"),
    ] {
        let attached = format!("0 {scale} -2 0 2 -1048576");
        let world = format!("0 -.5 -.625 0 {shift} 1");
        writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-{name}
d2target 8 8
d2clear 19 55 87 201
d2path 0 alt m {start} 0 c {first} .125 {second} 2.875 0 .25 c {controls} {last} 4.25 {tail} o
d2xf 1 0 {attached}
d2inv {attached}
d2bounds 1
d2bounds 1 {world}
d2xform {world}
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
d2poplayer
d2read
end");
    }
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-overflow-dpi
d2target 7 8
d2clear 19 55 87 201
d2path 0 wind m 0.3348590135574341 -1.4340053796768188 c 0.32034316658973694 -2.1078033447265625 0.08883459866046906 -1.3968234062194824 -2.4873625767292688e-33 -1.2910321950912476 c 0.2885603904724121 -0.7219677567481995 -0.11759606003761292 -3.594209671020508 -0.06352635473012924 0.35298240184783936 -3.3858914375305176 -2.177710771560669 -0.10948352515697479 -1.7726564407348633 o
d2xf 1 0 0.0 2.5293619024522215e+38 -3.734426498413086 0.0 5.82357120513916 -1048576.0
d2inv 0.0 2.5293619024522215e+38 -3.734426498413086 0.0 5.82357120513916 -1048576.0
d2bounds 1
d2bounds 1 0.0 1.4424811601638794 -0.625 0.0 -524287.0 -11.427151679992676
d2dpi 192 48
d2xform 0.0 2.884962320327759 -0.3125 0.0 -262143.5 -22.85430335998535
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 8 255 192 33 255
d2poplayer
d2read
end");
    for (name, bound_x, world_x) in [("dpi", "917503.0625", "1835006.125"), ("join-at-guard", "917503", "1835006")] {
        writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-end-difference-{name}
d2target 11 11
d2clear 19 55 87 201
d2path 0 wind m -0.2500166277344682 -11.152609825134277 c -0.3655156673807895 4.086416721343994 -0.153759902427655 -11.701589584350586 0 2.420444965362549 c -0.1657734687012185 0.8635190725326538 0.3750554675594702 -2.2794559001922607 0.18546765368870943 -5.862262725830078 -6.0 -11.996649742126465 0.03891269137240812 3.8437917232513428 z
d2xf 1 0 0 2.0986929242439313e+38 2.0 0 3.0 -1048576.0
d2inv 0 2.0986929242439313e+38 2.0 0 3.0 -1048576.0
d2bounds 1
d2bounds 1 0 -0.625 0.375 0 {bound_x} -2.0
d2dpi 48 192
d2xform 0 -0.3125 0.75 0 {world_x} -1.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 11 255 192 33 255
d2poplayer
d2read
end");
    }
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-first-only-dpi
d2target 9 10
d2clear 19 55 87 201
d2path 0 wind m 0.2570980988062357 0.6825210452079773 c 0.5406375020869442 12.151785850524902 -0.15048531532678894 9.076227188110352 0 0.07709673047065735 c 0.21794804847152627 18.679052352905273 -0.13678960974750293 15.335600852966309 -0.46709650172027384 10.565656661987305 6.0 12.297736167907715 -0.1726329183460903 13.734128952026367 o
d2xf 1 0 0 1.844565284411362e+38 3.0 0 -3.0 -1048576.0
d2inv 0 1.844565284411362e+38 3.0 0 -3.0 -1048576.0
d2bounds 1
d2bounds 1 0 0.375 -0.375 0 131071.0 -7.0
d2dpi 48 48
d2xform 0 0.75 -0.75 0 262142.0 -14.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 9 10 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-first-dpi
d2target 4 6
d2clear 19 55 87 201
d2path 0 wind m -0.39422671755362615 3.9727683067321777 c -0.1955601924203688 4.295501708984375 -0.02631139041184575 0.9625873565673828 0 -7.029729843139648 c -0.4866228713059274 4.741108417510986 0.3799935089629223 -3.580015182495117 0.2833572370214341 0.5404326915740967 6.0 -4.907792568206787 0.11816314674462099 -2.229653835296631 z
d2xf 1 0 0 2.4750368880975127e+38 3.0 0 2.0 2097152.0
d2inv 0 2.4750368880975127e+38 3.0 0 2.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.5 1.25 0 -2097152.0 0.0
d2dpi 96 192
d2xform 0 -0.25 1.25 0 -2097152.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 6 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-infinite-control-dpi
d2target 8 10
d2clear 19 55 87 201
d2path 0 wind m 0.16800340056527485 -4.715813159942627 c 0.3455957358968178 4.962229251861572 0.12924313860221157 -0.6916604042053223 0 2.4301867485046387 c 0.5304608897097993 4.128560543060303 -0.3738466827695959 2.9336884021759033 -0.16391556955548844 4.765288829803467 -6.0 -4.348577976226807 -0.25316261874955504 5.031062126159668 z
d2xf 1 0 0 2.62658745830419e+38 -3.0 0 -2.0 2097152.0
d2inv 0 2.62658745830419e+38 -3.0 0 -2.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.625 -2.75 0 6291455.0 0.0
d2dpi 96 192
d2xform 0 -0.3125 -2.75 0 6291455.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 10 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-infinite-control-positive
d2target 6 8
d2clear 19 55 87 201
d2path 0 wind m -0.3967428637406727 -0.1745607852935791 c -0.22102914846714647 -6.712174892425537 -0.0868815351937332 -0.1052975058555603 0 -7.113016128540039 c -0.27689203263462103 -4.536611557006836 0.613221502373126 -5.078072547912598 0.35591330616672745 -5.7159647941589355 -6.0 -7.568631649017334 0.2359684997312831 -1.4858461618423462 z
d2xf 1 0 0 -2.0472407103854838e+38 -3.0 0 2.0 2097152.0
d2inv 0 -2.0472407103854838e+38 -3.0 0 2.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.5 -2.75 0 5767168.0 5.0
d2dpi 192 48
d2xform 0 -1.0 -1.375 0 2883584.0 10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 6 8 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-infinite-control-chord
d2target 6 5
d2clear 19 55 87 201
d2path 0 wind m -0.20056934842410984 3.385317087173462 c -0.16998302614067654 3.678598403930664 -0.07623433909191875 3.777895212173462 0 2.747206926345825 c -0.47525973148488876 3.584355592727661 0.3092362119131711 1.2619550228118896 0.2094726513603237 -0.36243709921836853 6.0 0.37700897455215454 0.19153065336611533 2.0084450244903564 z
d2xf 1 0 0 2.6779993101675263e+38 -5.0 0 -2.0 -2097152.0
d2inv 0 2.6779993101675263e+38 -5.0 0 -2.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.875 2.75 0 6291456.0 -7.0
d2dpi 192 192
d2xform 0 -0.4375 1.375 0 3145728.0 -3.5
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 6 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-infinite-endpoint-dpi
d2target 4 4
d2clear 19 55 87 201
d2path 0 alt m -0.23977842088477153 -13.108306884765625 c -0.24950484224334038 -11.962252616882324 -0.03331275311461278 7.297240257263184 0 -13.35253620147705 c -0.16609553544169803 -1.66240394115448 0.3607396817921991 -2.522979974746704 0.5205812184454557 -6.731432914733887 6.0 1.4886369705200195 0.04468336783873266 -3.928727149963379 o
d2xf 1 0 0 2.389663561121534e+38 2.0 0 -2.0 2097152.0
d2inv 0 2.389663561121534e+38 2.0 0 -2.0 2097152.0
d2bounds 1
d2bounds 1 0 0.375 2.75 0 -5242881.0 2.0
d2dpi 96 48
d2xform 0 0.75 2.75 0 -5242881.0 4.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 4 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-infinite-endpoint-clipped
d2target 9 4
d2clear 19 55 87 201
d2clip .25 .5 7.75 6.25 per
d2path 0 wind m 0.21903789930856454 2.2145912647247314 c 0.17973390582363905 -3.5210072994232178 0.09876485399214006 -3.806201934814453 0 1.154075026512146 c 0.5395762226495193 -3.563849449157715 -0.4438577814741774 -1.673744559288025 -0.5341339584828552 -5.039793014526367 6.0 2.8942031860351562 -0.2827372523263172 2.861536741256714 z
d2xf 1 0 0 2.3199147883837284e+38 -5.0 0 2.0 1048576.0
d2inv 0 2.3199147883837284e+38 -5.0 0 2.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.5 -2.75 0 2883584.0 5.0
d2dpi 192 48
d2xform 0 -1.0 -1.375 0 1441792.0 10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 9 4 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-indeterminate-guard
d2target 8 9
d2clear 19 55 87 201
d2path 0 wind m -0.38830678656656703 4.38701057434082 c -0.2035013196969045 -3.700504779815674 -0.12324681835570081 -2.3627610206604004 0 0.7653849124908447 c -0.34382182548548024 3.454099655151367 0.26035033786985434 -2.0115740299224854 0.3966155844551851 -5.4635090827941895 6.0 -5.256414890289307 0.22965778844794088 -5.335480213165283 z
d2xf 1 0 0 -2.1121561849147392e+38 -3.0 0 -2.0 1048576.0
d2inv 0 -2.1121561849147392e+38 -3.0 0 -2.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 -0.875 0 1441792.0 0.0
d2dpi 192 48
d2xform 0 -1.25 -0.4375 0 720896.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 9 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-indeterminate-guard-clip
d2target 7 10
d2clear 19 55 87 201
d2clip .25 .5 7.75 6.25 per
d2path 0 wind m -0.32002645774216754 -12.821709632873535 c -0.1802817232560354 5.660069942474365 -0.16966691459568714 5.593867778778076 0 4.241876602172852 c -0.47794443899345984 -9.50212287902832 0.3381751538656372 -2.219860076904297 0.1125125884358507 -0.6531927585601807 -6.0 2.1671957969665527 0.2960893665477794 1.2266818284988403 z
d2xf 1 0 0 1.8942419761331057e+38 -5.0 0 -2.0 2097152.0
d2inv 0 1.8942419761331057e+38 -5.0 0 -2.0 2097152.0
d2bounds 1
d2bounds 1 0 0.5 1.75 0 4729984.0 -7.0
d2dpi 96 48
d2xform 0 1.0 1.75 0 4729984.0 -14.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 10 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-span-overflow
d2target 5 8
d2clear 19 55 87 201
d2path 0 wind m 0.350627553224513 0.5081912279129028 c 0.24846705285745044 -0.5743700861930847 0.10770082365950953 -1.7287015914916992 0 0.21103507280349731 c 0.30962640132525976 0.046811792999506 -0.2558024581422028 1.9921637773513794 -0.3672736922278842 -0.22992469370365143 -6.0 -2.269774913787842 -0.24971147433215274 0.8278899788856506 z
d2xf 1 0 0 2.3732423138341295e+38 5.0 0 3.0 2097152.0
d2inv 0 2.3732423138341295e+38 5.0 0 3.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.875 -2.75 0 14167168.0 5.0
d2dpi 96 96
d2xform 0 -0.875 -2.75 0 14167168.0 5.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 8 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-span-overflow-shifted
d2target 7 10
d2clear 19 55 87 201
d2path 0 alt m -0.46501827239990234 -0.9945218563079834 c -0.31084513664245605 0.3243461847305298 -0.14192591607570648 0.35544803738594055 0 -0.34112539887428284 c -0.27073490619659424 -2.490567207336426 0.32014918327331543 1.2055542469024658 0.30868086218833923 -0.3446543514728546 6 1.5437016487121582 0.3859465718269348 -0.9518681168556213 z
d2xf 1 0 0 2.2013876318455246e+38 -5.0 0 -2.0 -2097152.0
d2inv 0 2.2013876318455246e+38 -5.0 0 -2.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.875 2.25 0 13118592.0 2.0
d2dpi 192 192
d2xform 0 -0.4375 1.125 0 6559296.0 1.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 10 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-guard
d2target 10 6
d2clear 19 55 87 201
d2path 0 wind m 0.16908208402714753 -8.033622741699219 c 0.13473749646235061 12.018542289733887 0.09865297087733493 -6.000823497772217 0 12.184186935424805 c 0.2536408361797129 14.206770896911621 -0.40351982195956876 9.44990062713623 -0.469233988971564 2.6227598190307617 6.0 12.065978050231934 -0.06016320060461609 0.22053778171539307 z
d2xf 1 0 0 -2.717193444133815e+38 3.0 0 2.0 -2097152.0
d2inv 0 -2.717193444133815e+38 3.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.5 2.75 0 6291456.0 2.0
d2dpi 96 96
d2xform 0 0.5 2.75 0 6291456.0 2.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 6 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-guard-shifted
d2target 4 8
d2clear 19 55 87 201
d2path 0 alt m -0.5701143145561218 -7.909653186798096 c -0.37818819284439087 1.5915131568908691 -0.1793898344039917 15.627528190612793 0 17.361244201660156 c -0.3982928395271301 7.825677394866943 0.4081040024757385 14.2476806640625 1.0618653297424316 -9.750765800476074 6 12.689788818359375 0.1262892335653305 15.959951400756836 z
d2xf 1 0 0 2.224218526215875e+38 2.0 0 -3.0 1048576.0
d2inv 0 2.224218526215875e+38 2.0 0 -3.0 1048576.0
d2bounds 1
d2bounds 1 0 0.375 1.75 0 -1310720.0 0.0
d2dpi 96 96
d2xform 0 0.375 1.75 0 -1310720.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 8 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-line
d2target 10 6
d2clear 19 55 87 201
d2path 0 wind m 0.16908208402714753 -8.033622741699219 c 0.13473749646235061 12.018542289733887 0.09865297087733493 -6.000823497772217 0 12.184186935424805 c 0.2536408361797129 14.206770896911621 -0.40351982195956876 9.44990062713623 -0.469233988971564 2.6227598190307617 -0.25 7.0 6.0 12.065978050231934 -0.06016320060461609 0.22053778171539307 z
d2xf 1 0 0 -2.717193444133815e+38 3.0 0 2.0 -2097152.0
d2inv 0 -2.717193444133815e+38 3.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.5 2.75 0 6291456.0 -2.0
d2dpi 96 96
d2xform 0 0.5 2.75 0 6291456.0 -2.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 6 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-indeterminate-guard
d2target 10 6
d2clear 19 55 87 201
d2path 0 wind m 0.16908208402714753 -8.033622741699219 c 0.13473749646235061 12.018542289733887 0.09865297087733493 -6.000823497772217 0 12.184186935424805 c 0.2536408361797129 14.206770896911621 -0.40351982195956876 9.44990062713623 -0.469233988971564 2.6227598190307617 -0.3875 -5.0 6.0 12.065978050231934 -0.06016320060461609 0.22053778171539307 z
d2xf 1 0 0 -2.717193444133815e+38 3.0 0 2.0 -2097152.0
d2inv 0 -2.717193444133815e+38 3.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.5 2.75 0 6291456.0 2.0
d2dpi 96 96
d2xform 0 0.5 2.75 0 6291456.0 2.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 6 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-shifted
d2target 5 4
d2clear 19 55 87 201
d2path 0 alt m -0.52531498670578 2.8760271072387695 c -0.341545432806015 -4.230417728424072 -0.1874011754989624 -2.5181591510772705 0 -4.156034469604492 c -0.3219892680644989 -1.8031028509140015 0.3528710603713989 -1.1026349067687988 1.0139460563659668 2.113464593887329 0.5531112286833112 -12.656237713875116 6 -3.5863170623779297 0.07320787012577057 -7.750708103179932 z
d2xf 1 0 0 -2.431853609810378e+38 -3.0 0 -3.0 1048576.0
d2inv 0 -2.431853609810378e+38 -3.0 0 -3.0 1048576.0
d2bounds 1
d2bounds 1 0 0.625 -1.75 0 10235008.0 0.0
d2dpi 48 48
d2xform 0 1.25 -3.5 0 20470016.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 4 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-join-at-guard
d2target 4 9
d2clear 19 55 87 201
d2path 0 wind m -0.36846646666526794 2.9115190505981445 c -0.23467741906642914 -3.0433013439178467 -0.12263187021017075 -3.2682695388793945 0 -4.232663631439209 c -0.29015353322029114 2.463344097137451 0.32296743988990784 3.8218894004821777 0.7741511464118958 0.2328260838985443 0.2879014910070236 -3.2084336305791936 6 -3.771650791168213 0.09506767988204956 -3.8952901363372803 z
d2xf 1 0 0 -1.9452451374429284e+38 5.0 0 2.0 -2097152.0
d2inv 0 -1.9452451374429284e+38 5.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.5 -2.75 0 -5242881.0 2.0
d2dpi 96 48
d2xform 0 -1.0 -2.75 0 -5242881.0 4.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 9 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-y-wide
d2target 9 5
d2clear 19 55 87 201
d2path 0 alt m 0.3228897750377655 -0.42693519592285156 c 0.20522040128707886 -2.893162965774536 0.10935696959495544 -3.4134936332702637 0 -4.474742412567139 c 0.26142337918281555 -3.2773396968841553 -0.2674976885318756 -0.11748307943344116 -0.5271191000938416 -0.18060193955898285 -0.2844865860663956 14.967915431778799 6 -3.16605544090271 -0.04843972250819206 -4.6956400871276855 z
d2xf 1 0 0 -2.5754133162814086e+38 5.0 0 3.0 1048576.0
d2inv 0 -2.5754133162814086e+38 5.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.875 2.75 0 -2359296.0 -5.0
d2dpi 48 192
d2xform 0 -0.4375 5.5 0 -4718592.0 -2.5
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 9 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-y-at-guard
d2target 6 5
d2clear 19 55 87 201
d2path 0 alt m -0.5854409337043762 2.7144787311553955 c -0.40250691771507263 0.4964420199394226 -0.2138342261314392 3.273921012878418 0 2.252559185028076 c -0.5405548810958862 1.5108838081359863 0.49833163619041443 3.4434330463409424 1.2887941598892212 0.5399613380432129 0.26764476416474103 119838.77142857143 0.34261171443137844 119838.77142857143 0.45988843889109643 119838.77142857143 6 0.19451270997524261 0.15719106793403625 -0.6419975161552429 z
d2xf 1 0 0 -1.9741550756196854e+38 5.0 0 -3.0 -2097152.0
d2inv 0 -1.9741550756196854e+38 5.0 0 -3.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.875 -1.75 0 -2621440.0 5.0
d2dpi 192 96
d2xform 0 -0.875 -0.875 0 -1310720.0 5.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 6 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-y-past-guard
d2target 6 5
d2clear 19 55 87 201
d2path 0 alt m -0.5854409337043762 2.7144787311553955 c -0.40250691771507263 0.4964420199394226 -0.2138342261314392 3.273921012878418 0 2.252559185028076 c -0.5405548810958862 1.5108838081359863 0.49833163619041443 3.4434330463409424 1.2887941598892212 0.5399613380432129 0.26764476416474103 119838.8857142857 0.34261171443137844 119838.8857142857 0.45988843889109643 119838.8857142857 6 0.19451270997524261 0.15719106793403625 -0.6419975161552429 z
d2xf 1 0 0 -1.9741550756196854e+38 5.0 0 -3.0 -2097152.0
d2inv 0 -1.9741550756196854e+38 5.0 0 -3.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.875 -1.75 0 -2621440.0 5.0
d2dpi 192 96
d2xform 0 -0.875 -0.875 0 -1310720.0 5.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 6 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-y-cut-clipped
d2target 8 9
d2clear 19 55 87 201
d2clip 1.25 -0.5 8.5 6.25 per
d2path 0 alt m -0.46098533272743225 -6.457152843475342 c -0.3194626569747925 -1.9267785549163818 -0.1387808471918106 -1.7540842294692993 0 -0.8378171920776367 c -0.27179569005966187 0.3924707770347595 0.4056031405925751 2.2185299396514893 0.99177086353302 3.064171075820923 0.21838905820808935 7.089215977519551e+35 0.25002379073893327 -7.089215977519551e+35 6 -0.844062089920044 0.07410954684019089 4.205724716186523 z
d2xf 1 0 0 -2.1283204540724655e+38 -3.0 0 3.0 2097152.0
d2inv 0 -2.1283204540724655e+38 -3.0 0 3.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.625 -2.25 0 5242879.0 5.0
d2dpi 48 192
d2xform 0 -0.3125 -4.5 0 10485758.0 2.5
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 9 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-y-cut-clipped-backing
d2target 6 8
d2clear 19 55 87 201
d2clip 1.25 1.5 8.5 9.5 per
d2path 0 wind m 0.426487535238266 0.3616674542427063 c 0.27126023173332214 -5.2044291496276855 0.13605007529258728 -8.820847511291504 0 -3.941288948059082 c 0.23003171384334564 -2.2918412685394287 -0.31213799118995667 -7.532615661621094 -0.7581427693367004 -14.797722816467285 0.38436899789548434 -1.0633823966279328e+36 -0.1445072815293148 -1.0633823966279328e+36 0.024497890797488254 1.0633823966279328e+36 -0.02467143287015305 1.0633823966279328e+36 6 -6.687545299530029 -0.06209820508956909 -13.76396656036377 z
d2xf 1 0 0 -2.521154625406104e+38 -2.0 0 -3.0 1048576.0
d2inv 0 -2.521154625406104e+38 -2.0 0 -3.0 1048576.0
d2bounds 1
d2bounds 1 0 0.625 2.25 0 -1835009.0 -5.0
d2dpi 192 48
d2xform 0 1.25 1.125 0 -917504.5 -10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 6 8 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-indeterminate-y-crossing
d2target 8 6
d2clear 19 55 87 201
d2path 0 alt m 0.490098237991333 -1.5076631307601929 c 0.34217652678489685 4.462636947631836 0.1595417857170105 3.5760016441345215 0 -1.3331527709960938 c 0.41385746002197266 4.984497547149658 -0.3482963740825653 5.877123832702637 -1.02778959274292 3.639650344848633 0.0837316953740419 -36650387591.53333 -0.10356436167554019 36650387593.53333 6 -3.1621110439300537 -0.07101394236087799 5.7541937828063965 z
d2xf 1 0 0 -1.916617327583758e+38 3.0 0 -3.0 -2097152.0
d2inv 0 -1.916617327583758e+38 3.0 0 -3.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.625 2.25 0 4718592.0 0.0
d2dpi 48 192
d2xform 0 0.3125 4.5 0 9437184.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 6 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-offscreen-empty
d2target 4 8
d2clear 19 55 87 201
d2path 0 alt m -0.46719127893447876 -2.6027169227600098 c -0.3257850408554077 7.52182674407959 -0.1687413454055786 1.8741607666015625 0 -1.9876048564910889 c -0.26476627588272095 -0.3265313506126404 0.37353765964508057 6.050020694732666 0.8830066323280334 3.8616793155670166 -0.24686123294913878 -628292358728.1428 0.2368610334737039 628292358730.1428 6 0.15202686190605164 0.0868881568312645 8.220787048339844 z
d2xf 1 0 0 2.105939423547124e+38 2.0 0 -2.0 -2097152.0
d2inv 0 2.105939423547124e+38 2.0 0 -2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.875 2.25 0 5242880.0 0.0
d2dpi 48 48
d2xform 0 1.75 4.5 0 10485760.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 8 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-offscreen-partial
d2target 8 8
d2clear 19 55 87 201
d2path 0 alt m 0.566088855266571 -0.101493239402771 c 0.3796888291835785 -4.687992572784424 0.1799141764640808 -8.816976547241211 0 -7.609421730041504 c 0.3228646516799927 -10.256878852844238 -0.3557150661945343 0.782988429069519 -1.0502790212631226 1.2236015796661377 0.22888251283145616 1.5191177094684752e+36 -0.24111940879910898 -1.5191177094684752e+36 6 0.40508830547332764 -0.06688274443149567 -8.541054725646973 z
d2xf 1 0 0 -2.31270337764915e+38 2.0 0 2.0 -2097152.0
d2inv 0 -2.31270337764915e+38 2.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.875 1.75 0 12170016.0 -5.0
d2dpi 48 48
d2xform 0 -1.75 3.5 0 24340032.0 -10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-offscreen-left-bridge-clipped
d2target 6 4
d2clear 19 55 87 201
d2clip -0.5 -0.5 8.5 3.75 per
d2path 0 alt m 0.42962878942489624 -3.689310073852539 c 0.2768677771091461 0.0010723669547587633 0.13426582515239716 -3.131800651550293 0 -0.638188362121582 c 0.4300496578216553 -0.07713852822780609 -0.4953702688217163 -2.331148147583008 -1.1725397109985352 2.2500174045562744 0.520386693456666 -210125.2 0.23691302788437854 210124.4 -0.18073621071529433 -210125.2 6 -0.4602726697921753 -0.06610818207263947 4.435966491699219 z
d2xf 1 0 0 1.7778063416732305e+38 5.0 0 2.0 1048576.0
d2inv 0 1.7778063416732305e+38 5.0 0 2.0 1048576.0
d2bounds 1
d2bounds 1 0 0.5 -2.25 0 2883584.0 0.0
d2dpi 192 192
d2xform 0 0.25 -1.125 0 1441792.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 6 4 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-offscreen-left-bridge-opacity
d2target 8 5
d2clear 19 55 87 201
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0.11111326125609138 2.1634570243895115e+31 0.25470650043384174 -2.1634570243895115e+31 -0.22701772448142551 2.1634570243895115e+31 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 5616416.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 2808208.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 5 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-positive-overflow-clipped
d2target 9 7
d2clear 19 55 87 201
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m 0.39645901322364807 3.3419747352600098 c 0.2559422552585602 -0.3292982578277588 0.1435142159461975 -0.32661867141723633 0 -1.144655466079712 c 0.22109763324260712 2.5527091026306152 -0.3111524283885956 1.9632668495178223 -0.6988630294799805 2.3469083309173584 9.028503257207424e-34 1715657000903046.2 -0.18195484636068873 -1715657000903046.0 6 -2.856987714767456 -0.06070815026760101 -4.258014678955078 z
d2xf 1 0 0 -2.580902750440637e+38 -3.0 0 -2.0 1048576.0
d2inv 0 -2.580902750440637e+38 -3.0 0 -2.0 1048576.0
d2bounds 1
d2bounds 1 0 0.875 2.25 0 -1835008.0 2.0
d2dpi 96 192
d2xform 0 0.4375 2.25 0 -1835008.0 1.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 9 7 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-positive-overflow-partial
d2target 8 8
d2clear 19 55 87 201
d2path 0 alt m 0.566088855266571 -0.101493239402771 c 0.3796888291835785 -4.687992572784424 0.1799141764640808 -8.816976547241211 0 -7.609421730041504 c 0.3228646516799927 -10.256878852844238 -0.3557150661945343 0.782988429069519 -1.0502790212631226 1.2236015796661377 2.5908430309217225e-33 4793486.428571428 -0.2966377642465901 -4793494.142857143 6 0.40508830547332764 -0.06688274443149567 -8.541054725646973 z
d2xf 1 0 0 -2.31270337764915e+38 2.0 0 2.0 -2097152.0
d2inv 0 -2.31270337764915e+38 2.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.875 1.75 0 4194304.0 -5.0
d2dpi 48 48
d2xform 0 -1.75 3.5 0 8388608.0 -10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 8 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-right-continuation-clipped
d2target 8 7
d2clear 19 55 87 201
d2clip .25 1.5 7.75 9.25 per
d2path 0 wind m -0.665391743183136 2.264645576477051 c -0.4260074198246002 0.5337045192718506 -0.2280498892068863 -1.6520026922225952 0 -0.9231482148170471 c -0.45978933572769165 -1.6083794832229614 0.48546302318573 -1.147186040878296 1.4711098670959473 0.8518882393836975 -3.1900909192072786e-30 1.5474250491067254e+24 0.21736701158669638 -1.4757395258967642e+18 0.4120943083726173 1.0141204801825835e+29 0.23991224329885846 -351843720887.72003 6 -0.5790097713470459 0.08800096809864044 -1.704298734664917 z
d2xf 1 0 0 -1.791261083732005e+38 5.0 0 -3.0 2097152.0
d2inv 0 -1.791261083732005e+38 5.0 0 -3.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.625 -1.75 0 1003670016.0 0.0
d2dpi 192 96
d2xform 0 -0.625 -0.875 0 501835008.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 7 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-right-continuation-partial
d2target 4 9
d2clear 19 55 87 201
d2path 0 alt m -0.32571226358413696 1.362646222114563 c -0.20648203790187836 -0.1787375956773758 -0.107456736266613 8.823029518127441 0 10.877335548400879 c -0.24010074138641357 -0.529360830783844 0.25195664167404175 9.62185287475586 0.5440793633460999 10.2969331741333 -1.3781233355055075e-30 -1.0141204801825836e+30 0.06409924592627633 3.8685626227668136e+24 0.024012848698417397 419435.9 0.1187169958343344 419434.3 0.2101920952337384 1.9342813113834068e+24 0.19299628870010835 419434.3 6 12.110404014587402 0.04971257224678993 13.40715217590332 z
d2xf 1 0 0 2.638634398312375e+38 -2.0 0 3.0 -2097152.0
d2inv 0 2.638634398312375e+38 -2.0 0 3.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 1005767168.0 -5.0
d2dpi 192 48
d2xform 0 -1.25 1.375 0 502883584.0 -10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.125 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 9 255 192 33 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-opposite-overflow
d2target 4 9
d2clear 19 55 87 201
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m -0.759301483631134 -0.720818281173706 c -0.5093223452568054 1.9436677694320679 -0.2312256544828415 1.6542093753814697 0 -0.792975664138794 c -0.43663325905799866 1.196152925491333 0.44431084394454956 0.6426529288291931 1.1393879652023315 0.5432734489440918 -0.2175167653878159 -1.898897136835594e+34 -3.0781878323797986e-30 1.898897136835594e+34 0.3826733575762561 -1.898897136835594e+34 6 -0.2976316511631012 0.15732987225055695 2.703827381134033 z
d2xf 1 0 0 1.856379788005489e+38 5.0 0 -3.0 2097152.0
d2inv 0 1.856379788005489e+38 5.0 0 -3.0 2097152.0
d2bounds 1
d2bounds 1 0 0.875 1.75 0 996329984.0 0.0
d2dpi 96 192
d2xform 0 0.4375 1.75 0 996329984.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 9 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-opposite-overflow-clipped
d2target 5 4
d2clear 19 55 87 201
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m 0.6419844627380371 2.262498617172241 c 0.43883946537971497 2.4166204929351807 0.2038198709487915 2.4956023693084717 0 -1.732631802558899 c 0.5282699465751648 0.021747572347521782 -0.5610026121139526 1.3694008588790894 -1.0557303428649902 -0.42496633529663086 0.21389809058291873 2.263730180585197e+26 2.9809710686472324e-33 -3.1442670962702196e+25 -0.3272590702949361 378656115.0474217 6 0.09916536509990692 -0.1080504059791565 -1.8040525913238525 z
d2xf 1 0 0 -2.0100362808013134e+38 -5.0 0 2.0 -2097152.0
d2inv 0 -2.0100362808013134e+38 -5.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.875 1.75 0 4718592.0 2.0
d2dpi 192 48
d2xform 0 1.75 0.875 0 2359296.0 4.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 4 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-one-right-cut
d2target 4 10
d2clear 19 55 87 201
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m -0.3480061888694763 -3.443819522857666 c -0.24210502207279205 3.593348503112793 -0.12708313763141632 0.8724620342254639 0 5.7141265869140625 c -0.2958522140979767 -2.9248647689819336 0.2700677216053009 1.1464015245437622 0.6996502876281738 -0.4293208122253418 -0.14970652350999408 -299593.0 -9.02594421792619e-34 599186.4285714285 0.09269222894428836 -299591.85714285716 6 0.9427044987678528 0.0870554968714714 6.537649631500244 z
d2xf 1 0 0 2.1122403569145944e+38 -2.0 0 -2.0 2097152.0
d2inv 0 2.1122403569145944e+38 -2.0 0 -2.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.875 2.75 0 -5242881.0 -2.0
d2dpi 48 48
d2xform 0 -1.75 5.5 0 -10485762.0 -4.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.125 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 10 255 192 33 255
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-one-right-cut-clipped
d2target 10 5
d2clear 139 231 120 120
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m 0.42730751633644104 -3.220010757446289 c 0.27861660718917847 2.361384868621826 0.14441269636154175 2.1217784881591797 0 -1.0609722137451172 c 0.3457423150539398 -1.4935965538024902 -0.3768784701824188 -1.7261420488357544 -0.7871739268302917 2.2247276306152344 0.22625355554288012 -2.596148429267414e+32 -2.0520591594325507e-39 419430.2 -0.23740719942816932 -209715.0 6 -3.331146240234375 -0.08777153491973877 4.733180522918701 z
d2xf 1 0 0 -2.1658461570247577e+38 -5.0 0 3.0 -2097152.0
d2inv 0 -2.1658461570247577e+38 -5.0 0 3.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.5 2.25 0 5242878.0 2.0
d2dpi 96 192
d2xform 0 -0.25 2.25 0 5242878.0 1.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 5 11 123 22 227
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-two-upper-overflows-clipped
d2target 4 10
d2clear 159 248 146 138
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m -0.3480061888694763 -3.443819522857666 c -0.24210502207279205 3.593348503112793 -0.12708313763141632 0.8724620342254639 0 5.7141265869140625 c -0.2958522140979767 -2.9248647689819336 0.2700677216053009 1.1464015245437622 0.6996502876281738 -0.4293208122253418 -0.09259222725125231 -299591.85714285716 -1.8051871220180763e-33 1.4835133881528078e+33 0.13597366698943272 -299592.4285714286 6 0.9427044987678528 0.0870554968714714 6.537649631500244 z
d2xf 1 0 0 2.1122403569145944e+38 -2.0 0 -2.0 2097152.0
d2inv 0 2.1122403569145944e+38 -2.0 0 -2.0 2097152.0
d2bounds 1
d2bounds 1 0 -0.875 2.75 0 -5242882.0 -2.0
d2dpi 48 48
d2xform 0 -1.75 5.5 0 -10485764.0 -4.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 10 79 152 47 205
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-four-overflowed-cuts-inner-join
d2target 4 9
d2clear 207 100 107 252
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m -0.32571226358413696 1.362646222114563 c -0.20648203790187836 -0.1787375956773758 -0.107456736266613 8.823029518127441 0 10.877335548400879 c -0.24010074138641357 -0.529360830783844 0.25195664167404175 9.62185287475586 0.5440793633460999 10.2969331741333 -0.19109168018545894 -2.1842247437184194e+31 -1.3781233348164458e-39 6.490371073168535e+31 0.08768172167838156 -1.1404102672009973e+32 6 12.110404014587402 0.04971257224678993 13.40715217590332 z
d2xf 1 0 0 2.638634398312375e+38 -2.0 0 3.0 -2097152.0
d2inv 0 2.638634398312375e+38 -2.0 0 3.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 5767168.0 -5.0
d2dpi 192 48
d2xform 0 -1.25 1.375 0 2883584.0 -10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 9 54 180 130 47
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-lower-y-nan-cut-bounded-backing
d2target 9 10
d2clear 213 79 199 200
d2path 0 wind m 0.5389600992202759 11.549917221069336 c 0.37659725546836853 -2.1747076511383057 0.1827254593372345 8.950493812561035 0 6.809558868408203 c 0.44935187697410583 7.903462886810303 -0.46816378831863403 12.063787460327148 -1.125634789466858 -1.1665900945663452 0.2074492395725093 9.521705265746958e+22 3.304976422190265e-33 13.5 -0.2884777486226693 5.731593190713942e+34 6 4.903464317321777 -0.12201761454343796 -0.30924561619758606 z
d2xf 1 0 0 -1.8129802992319792e+38 2.0 0 -3.0 1048576.0
d2inv 0 -1.8129802992319792e+38 2.0 0 -3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 1.75 0 -1310720.0 5.0
d2dpi 96 48
d2xform 0 -1.25 1.75 0 -1310720.0 10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 9 10 222 197 28 215
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-lower-y-nan-cut-full-backing
d2target 7 5
d2clear 106 214 246 52
d2path 0 wind m -0.35201072692871094 3.076392889022827 c -0.24119825661182404 -2.4610118865966797 -0.12624414265155792 -0.4831600487232208 0 -0.910407543182373 c -0.24182136356830597 1.9988017082214355 0.291436105966568 1.729845643043518 0.6546461582183838 -1.831802487373352 -0.1638887720807581 99030298.91400737 -1.520751375171979e-32 0.6 0.20772247829750443 6.389675173904574e+32 6 -0.8174676299095154 0.05966733768582344 -3.7061879634857178 z
d2xf 1 0 0 -2.6373766860928526e+38 -5.0 0 3.0 -2097152.0
d2inv 0 -2.6373766860928526e+38 -5.0 0 3.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.5 -2.25 0 3781408.0 0.0
d2dpi 48 192
d2xform 0 0.25 -4.5 0 7562816.0 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 5 84 212 219 61
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-center-inside-y-single-left-overflow
d2target 5 4
d2clear 25 19 119 108
d2clip .25 1.5 7.75 9.25 per
d2path 0 alt m 0.6419844627380371 2.262498617172241 c 0.43883946537971497 2.4166204929351807 0.2038198709487915 2.4956023693084717 0 -1.732631802558899 c 0.5282699465751648 0.021747572347521782 -0.5610026121139526 1.3694008588790894 -1.0557303428649902 -0.42496633529663086 0.11522670888033931 391902432766.88873 -1.7910124480762295e-37 -119835.94285714286 -0.1492095072914603 119837.8857142857 6 0.09916536509990692 -0.1080504059791565 -1.8040525913238525 z
d2xf 1 0 0 -2.0100362808013134e+38 -5.0 0 2.0 -2097152.0
d2inv 0 -2.0100362808013134e+38 -5.0 0 2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.875 1.75 0 3670017.0 2.0
d2dpi 192 48
d2xform 0 1.75 0.875 0 1835008.5 4.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 4 36 37 136 156
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-center-inside-y-single-left-overflow-holdout
d2target 4 5
d2clear 193 36 14 149
d2path 0 wind m 0.3596057891845703 -0.4209810495376587 c 0.24499008059501648 9.182002067565918 0.1295497566461563 -1.8539832830429077 0 1.452736735343933 c 0.2779199182987213 -1.644829273223877 -0.29082268476486206 4.862305641174316 -0.7770189046859741 4.746074199676514 0.19827984461295195 -3.4190662168507436e+27 1.836737803873215e-33 2.7857142857142856 -0.04252639794566816 5.5 6 8.528687477111816 -0.08588682115077972 10.295122146606445 z
d2xf 1 0 0 2.5372931359036334e+38 -2.0 0 3.0 -2097152.0
d2inv 0 2.5372931359036334e+38 -2.0 0 3.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.875 -2.25 0 -3670016.0 -2.0
d2dpi 48 48
d2xform 0 -1.75 -4.5 0 -7340032.0 -4.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 5 183 1 151 49
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-center-inside-y-finite-left-cut
d2target 6 9
d2clear 48 176 83 153
d2path 0 alt m -0.4000382125377655 -9.243244171142578 c -0.2628999352455139 -2.4274275302886963 -0.1477687656879425 3.128547430038452 0 -7.165225028991699 c -0.33977067470550537 -4.604950904846191 0.3094099462032318 -2.89669132232666 0.8821287751197815 -9.390992164611816 -0.31852485303738653 -50070340177.63237 -1.089355585736503e-33 -524287.9375 0.14597952502182626 4.0 6 -8.335770606994629 0.0667421743273735 8.507006645202637 z
d2xf 1 0 0 1.750115579137749e+38 2.0 0 -2.0 2097152.0
d2inv 0 1.750115579137749e+38 2.0 0 -2.0 2097152.0
d2bounds 1
d2bounds 1 0 0.5 2.75 0 -5767168.0 2.0
d2dpi 192 192
d2xform 0 0.25 1.375 0 -2883584.0 1.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 6 9 117 219 231 111
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-center-inside-y-finite-left-cut-clipped
d2target 4 9
d2clear 239 105 191 68
d2clip -1.25 .125 8.25 6.625 per
d2path 0 alt m -0.32571226358413696 1.362646222114563 c -0.20648203790187836 -0.1787375956773758 -0.107456736266613 8.823029518127441 0 10.877335548400879 c -0.24010074138641357 -0.529360830783844 0.25195664167404175 9.62185287475586 0.5440793633460999 10.2969331741333 -0.16962680116545634 -8.623807653462503e+25 6.890616674082229e-40 -419424.05 0.09147647883077095 -419424.1 6 12.110404014587402 0.04971257224678993 13.40715217590332 z
d2xf 1 0 0 2.638634398312375e+38 -2.0 0 3.0 -2097152.0
d2inv 0 2.638634398312375e+38 -2.0 0 3.0 -2097152.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 5767168.0 -5.0
d2dpi 192 48
d2xform 0 -1.25 1.375 0 2883584.0 -10.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 9 197 139 79 165
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-two-finite-right-y-cuts
d2target 8 10
d2clear 65 250 229 254
d2clip .25 1.5 7.75 9.25 per
d2path 0 wind m 0.49603545665740967 1.649590015411377 c 0.31835466623306274 11.594635963439941 0.16699247062206268 17.836767196655273 0 -3.9375877380371094 c 0.3411112129688263 7.680553913116455 -0.37968164682388306 21.218381881713867 -0.8504699468612671 7.821948051452637 1.9570185254568744e-32 -87047231132752.45 1.8363073346332752e-32 -699041.5 1.8363077951081682e-32 699059.6666666666 6 13.43912124633789 -0.06757424026727676 18.873031616210938 z
d2xf 1 0 0 -2.481909785415806e+38 2.0 0 -2.0 -2097152.0
d2inv 0 -2.481909785415806e+38 2.0 0 -2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.375 1.75 0 12170016.0 -5.0
d2dpi 48 192
d2xform 0 0.1875 3.5 0 24340032.0 -2.5
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.125 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 10 168 210 240 226
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-x-guard-interior-two-finite-right-y-cuts-clipped
d2target 8 10
d2clear 175 61 125 238
d2clip .25 1.5 7.75 9.25 per
d2path 0 wind m 0.49603545665740967 1.649590015411377 c 0.31835466623306274 11.594635963439941 0.16699247062206268 17.836767196655273 0 -3.9375877380371094 c 0.3411112129688263 7.680553913116455 -0.37968164682388306 21.218381881713867 -0.8504699468612671 7.821948051452637 4.604748929928066e-39 -7.080517825874351e+21 -1.2071073034870629e-33 -699041.5833333334 -1.8363075648707216e-32 7.686143364045646e+17 6 13.43912124633789 -0.06757424026727676 18.873031616210938 z
d2xf 1 0 0 -2.481909785415806e+38 2.0 0 -2.0 -2097152.0
d2inv 0 -2.481909785415806e+38 2.0 0 -2.0 -2097152.0
d2bounds 1
d2bounds 1 0 0.375 1.75 0 4194304.0 -5.0
d2dpi 48 192
d2xform 0 0.1875 3.5 0 8388608.0 -2.5
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 10 29 108 249 187
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-join-copy
d2target 8 5
d2clear 119 255 10 244
d2clip .5 .5 13. 10.25 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.927250855198561e-39 4.589165223346475e+17 -0.0 -279620.7 -3.514398618303258e-39 -279621.8 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 5 198 174 189 107
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-join-copy-translucent
d2target 10 8
d2clear 237 88 163 206
d2clip 0.5 0.5 9.75 7.5 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 6.688694645496789e-39 2305843009213694000 -2.267356967216127e-40 -279586.59375 -8.615945265033568e-39 -279621 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.5 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 8 72 232 207 212
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-join-copy-separated-cuts
d2target 8 9
d2clear 194 135 228 223
d2clip 0.25 0.5 7.75 8.5 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 7.822371727806388e-39 1.888946593147858e+22 -1.3604127790312119e-39 -279620.46875 -5.2149140181047705e-39 -279637.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.125 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 9 206 249 103 177
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-join-left-cut-copy
d2target 11 7
d2clear 175 129 134 196
d2clip 0.5 0.5 10.75 6.5 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 2.7208241567639594e-39 576460752303423500 2.2673541646191984e-39 -279603.65625 -5.441649714826383e-39 -279622.875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 7 24 168 191 76
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-copy-interior-middle
d2target 13 13
d2clear 184 63 19 233
d2clip 0.25 0.25 12.75 12.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 7.255532486002356e-39 2.5185955888854666e+21 9.509953172953777e-34 -1 -1.813882771175973e-39 -1186208.5 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 13 13 196 234 53 74
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-copy-outer-join
d2target 10 10
d2clear 156 136 75 210
d2clip 0.25 0.25 9.75 9.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -9.509953172953777e-34 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.160885197760377e-37 1145324672 7.255532486002356e-39 -279617 -1.0211254187604606e-24 -1254797.25 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.125 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 10 163 251 211 185
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-copy-interior-y-crossings
d2target 4 5
d2clear 137 109 96 170
d2clip 0.5 0.25 3.75 4.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.813882771175973e-39 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.160885197760377e-37 586406232064 9.509953172953777e-34 83937.6640625 -2.8529932987258256e-33 -502518.34375 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 5 179 58 67 91
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-first-edge-y-cuts-copy
d2target 8 5
d2clear 119 255 10 244
d2clip .5 .5 13. 10.25 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 7.255532486002356e-39 4.589165223346475e+17 3.62776694365041e-39 -279621 -1.813882771175973e-39 -279621.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1.0 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 5 198 174 189 107
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-first-edge-y-cuts-raster
d2target 10 11
d2clear 222 204 94 239
d2clip 0.5 0.25 9.75 10.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.813882771175973e-39 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.509953172953777e-34 9607679706136576 -9.163211726819972e-34 -36071016 -2.9022129944009425e-38 -1393744.5 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 11 125 128 117 89
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-first-edge-y-cuts-interior-join
d2target 12 4
d2clear 80 47 63 149
d2clip 0.5 0.25 11.75 3.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 1.813882771175973e-39 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.069413855879865e-40 1.6119011768866986e+23 5.527337445572076e-34 -279620.8125 -3.267601340033474e-23 -1357278.375 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 12 4 190 226 23 229
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-finite-y-second-edge-copy
d2target 10 10
d2clear 222 104 189 142
d2clip 0.25 0.25 9.75 9.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 5.650282216053587e-34 279642.1875 7.255532486002356e-39 1284786.75 -3.62776694365041e-39 -279651.65625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 10 28 200 149 246
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-finite-y-second-edge-raster
d2target 8 5
d2clear 205 180 253 109
d2clip 0.25 0.25 7.75 4.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.813882771175973e-39 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 7.255532486002356e-39 1363931.25 -8.575077923970004e-34 157412224305341660000 -2.539436440165748e-38 -150119995408384 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 5 70 100 79 196
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-finite-y-descending-copy
d2target 10 5
d2clear 65 114 107 99
d2clip 0.25 0.25 9.75 4.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 1.160885197760377e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.160885197760377e-37 -1336119.375 1.5249152812274935e-33 279618.1875 -2.9022129944009425e-38 279635.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.125 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 5 104 218 171 46
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-finite-y-descending-raster
d2target 7 13
d2clear 148 18 218 86
d2clip 0.5 0.25 6.75 12.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.9022129944009425e-38 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 7.255532486002356e-39 -386657.53125 -1.4253856235303934e-34 -279640.46875 -5.441649714826383e-39 1197613.875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 13 181 85 225 69
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-inside-start-copy-below
d2target 5 10
d2clear 103 48 200 196
d2clip 0.25 0.25 4.75 9.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.321770395520754e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.069413855879865e-40 -1.5333333015441895 1.697381149150751e-33 7 -3.62776694365041e-39 279633.125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 10 133 99 98 75
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-inside-start-copy-upper-boundary
d2target 7 9
d2clear 39 97 239 195
d2clip 0.25 0.25 6.75 8.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 9.509953172953777e-34 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.509953172953777e-34 -1.5333333015441895 9.509953172953777e-34 -279620.71875 -3.62776694365041e-39 16.066667556762695 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 9 40 193 202 64
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-inside-start-copy-above
d2target 9 6
d2clear 201 196 25 55
d2clip 0.5 0.25 8.75 5.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -9.509953172953777e-34 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.509953172953777e-34 279618.71875 1.813882771175973e-39 -279620.71875 -4.182529715242847e-21 -821773.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 9 6 233 198 76 75
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-above-copy
d2target 8 13
d2clear 98 133 210 156
d2clip 0.75 0.25 7.75 12.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 1.9019906345907553e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.509953172953777e-34 -279644.71875 5.804425988801885e-38 -4919132009541927000 -1.2464814804187275e-28 -818850.0625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 13 8 201 253 69
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-below-raster
d2target 8 12
d2clear 62 178 106 183
d2clip 0.5 0.25 7.75 11.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -3.1161323814535656e-29 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.1122387039171363e-33 279647.53125 5.804425988801885e-38 561751 -2.1928501393452416e-15 1277891.75 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 12 103 193 35 161
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-positive-y
d2target 10 6
d2clear 35 148 4 120
d2clip .5 .25 9.75 5.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.160885197760377e-37 -279621.8125 0 -279621.8125 0 -279621.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 6 146 150 171 210
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-negative-y
d2target 11 9
d2clear 78 221 98 219
d2clip .5 .25 10.75 8.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.813882771175973e-39 279652.875 1.9019906345907553e-33 316931.8125 0 279619.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 9 233 223 152 145
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-held
d2target 11 10
d2clear 240 105 50 122
d2clip .5 .25 10.75 9.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 3.62776694365041e-39 838859.25 9.509953172953777e-34 280685.40625 0 2516580.75 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 10 147 115 112 148
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-enters-y-strip-copy
d2target 8 5
d2clear 167 219 197 208
d2clip .5 .25 7.75 4.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.321770395520754e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.9019761245823624e-33 -572941952 -3.62776694365041e-39 -279621.8125 0 -2.066666603088379 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 5 96 158 223 161
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-terminal-inside-x
d2target 11 9
d2clear 70 182 190 213
d2clip .5 .25 10.75 8.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.321770395520754e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.813882771175973e-39 279619.8125 -1.9019943080106017e-33 279619.28125 2.8413753278601224e-34 2516580.75 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 9 179 188 28 147
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-terminal-left-of-x-strip
d2target 8 10
d2clear 247 22 64 210
d2clip .5 .25 7.75 9.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.509953172953777e-34 280685.40625 -1.9019943080106017e-33 280685.40625 2.4456277518292774e-33 279619.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.125 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 8 10 33 154 78 108
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-starts-far-left-terminal-at-right-guard
d2target 10 4
d2clear 161 150 111 184
d2clip .5 .25 9.75 3.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.321770395520754e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 8.56582085681735e-18 -279621.28125 -3.62776694365041e-39 -279621.28125 0 -279621.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 4 105 161 3 214
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-y-terminal-before-infinity-starts-left-terminal-beyond-right-guard
d2target 5 10
d2clear 87 82 223 81
d2clip .5 .25 4.75 9.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 3.0710438273835137e-33 -280687.40625 -1.813882771175973e-39 -279621.28125 -2.321770395520754e-37 -280687.40625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 10 135 40 15 155
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-discarded-outside-y-middle-left-negative-y
d2target 7 9
d2clear 158 35 49 83
d2clip .5 .25 6.75 8.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.0964250696726208e-15 286610784 2.2962508888435736e-33 143445200 0 279619.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 9 26 23 88 243
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-discarded-outside-y-middle-left-positive-y
d2target 4 6
d2clear 189 74 115 240
d2clip .5 .25 3.75 5.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.321770395520754e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.9020486746243272e-33 -279654.875 1.9019924713006785e-33 -286610784 -2.321770395520754e-37 -9227469 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 6 99 112 168 91
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-discarded-mixed-y-cuts-right-first
d2target 7 6
d2clear 226 77 21 143
d2clip .5 .25 6.75 5.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.813882771175973e-39 279652.875 -3.62776694365041e-39 279619.28125 0 -376331.65625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.9166666865348816 0 -786432.3125 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 6 11 50 169 121
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-discarded-mixed-y-cuts-right-held
d2target 9 6
d2clear 0 91 150 68
d2clip .5 .25 8.75 5.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.7434948741785477e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.0641448206656175e-37 311864.59375 -2.007908220167924e-35 279618.71875 0 279619.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 144 96
d2xform 0 -0.625 2 0 -1747627.375 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 9 6 102 79 8 112
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-left-clip-outside-y-left-start-copy
d2target 5 9
d2clear 130 114 98 112
d2clip .5 .25 4.75 8.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 1.813882771175973e-39 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.9020051445991483e-33 -279621.8125 1.813882771175973e-39 -417983.40625 -9.069413855879865e-40 -280687.40625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 9 46 223 207 86
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-left-clip-mixed-y-join-on-x-guard-copy
d2target 5 6
d2clear 231 42 97 238
d2clip .5 .25 4.75 5.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 2.092445147665944e-33 279619.8125 -1.9952710482935703e-39 -279621.8125 -9.976362247960173e-40 -279620.71875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.25 0 -1048576.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 6 251 189 160 139
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-left-clip-retained-last-vertex-right
d2target 4 8
d2clear 202 130 67 129
d2clip .5 .25 3.75 7.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -4.657405478692411e-31 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.819517583595079e-33 279619.28125 1.819517583595079e-33 279652.875 -5.961479012726286e-29 -1 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.9583333134651184 0 -830123 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 4 8 212 87 73 109
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-left-clip-discarded-left-middle-vertex
d2target 5 7
d2clear 251 195 137 237
d2clip .5 .25 4.75 6.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.7434948741785477e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.8125 1.7434981802564094e-33 2516580.75 -1.1343052124404669e-33 -279621.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 144 96
d2xform 0 -0.625 2 0 -1747627.375 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 7 84 185 249 183
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-left-clip-y-cuts-positive-overflow-raster
d2target 11 4
d2clear 85 242 8 97
d2clip 0.75 0.25 10.75 3.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.9022129944009425e-38 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 7.255532486002356e-39 2345625190400 7.299591707398453e-34 157412224305341660000 -6.692047544388555e-20 -78706112152670830000 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 4 39 214 56 182
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-left-clip-y-cuts-finite-and-positive-overflow-copy
d2target 13 4
d2clear 51 200 158 215
d2clip 0.75 0.25 12.75 3.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -9.509953172953777e-34 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 9.509953172953777e-34 279637.9375 9.509953172953777e-34 -153722875298185200 -5.482125348363104e-16 279618.1875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 13 4 230 186 52 41
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-guard-strip-composite-negative-y
d2target 10 4
d2clear 15 81 50 112
d2clip .5 .25 9.75 3.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -5.100967927624914e-31 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.28125 3.8005176170339094e-39 -279620.1875 -9.501294042584773e-40 279619.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 144 96
d2xform 0 -0.625 1.75 0 -1485483.375 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 4 75 212 15 221
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-guard-strip-positive-y-partial-row
d2target 11 11
d2clear 19 41 86 103
d2clip .5 .25 10.75 10.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.4323310506939477e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 -279621.28125 1.9002588085169547e-39 279584.59375 -4.750640014800065e-40 -279620.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.875 0 -742741.6875 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 11 172 69 160 149
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-guard-strip-held-partial-row
d2target 7 9
d2clear 116 50 106 219
d2clip .5 .25 6.75 8.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9952710482935703e-39 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 -279621.28125 4.988174117487765e-40 279618.1875 -2.5539473902312785e-37 -279621.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.8333333134651184 0 -699051 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.375 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 7 9 155 83 246 176
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-guard-strip-short-strip-quarter-pixel
d2target 5 8
d2clear 183 133 231 172
d2clip .5 .25 4.75 7.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.9019943080106017e-33 -1.600000023841858 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 -279621.28125 1.813882771175973e-39 279584.59375 -4.754985770026504e-34 -279620.875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.75 0 -2359297 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 8 79 155 248 142
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-guard-strip-join-above-target
d2target 10 4
d2clear 15 81 50 112
d2clip .5 .25 9.75 3.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -5.100967927624914e-31 0.06666667014360428 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.28125 3.8005176170339094e-39 -279620.1875 -9.501294042584773e-40 279619.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 144 96
d2xform 0 -0.625 1.75 0 -1485483.375 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 10 4 75 212 15 221
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-diagonal-middle-on-guard
d2target 11 9
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 1.1876565004538555e-40 -279620.59375 -1.2453534979553012e-34 279618.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 9 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-diagonal-edge-samples-included
d2target 11 9
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 4.750640014800065e-40 -279620.59375 -1.2453534979553012e-34 279618.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 9 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-diagonal-join-above-target
d2target 29 6
d2clear 187 59 207 131
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 0.06666667014360428 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 1.1876565004538555e-40 -279620.59375 -1.2453534979553012e-34 279618.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 29 6 23 149 211 159
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-diagonal-crossing-inside-target
d2target 17 23
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 1.1876565004538555e-40 -279620.59375 -4.981413991821205e-34 559239 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 17 23 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-diagonal-premultiplied-composite
d2target 11 10
d2clear 130 157 79 70
d2clip .5 .25 10.75 9.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.2208239930593542e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.28125 3.470036788506009e-39 -279620.59375 -4.5482475377855575e-34 279619.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.9583333134651184 0 -830123 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.875 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 10 185 49 25 145
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-terminal-cut-vertical-edge
d2target 29 6
d2clear 187 59 207 131
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -1.600000023841858 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 1.1876565004538555e-40 -279620.59375 0 279619.3125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 29 6 23 149 211 159
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-terminal-cut-partial-horizontal-strip
d2target 17 23
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 4.750640014800065e-40 -279620.59375 0 279619.3125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 17 23 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-terminal-cut-rounded-terminal
d2target 11 10
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.2208239930593542e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.28125 3.470036788506009e-39 -279620.59375 -2.168775620250876e-40 279619.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.9583333134651184 0 -830123 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 10 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-cut-cut-enters-guard
d2target 5 7
d2clear 213 229 11 138
d2clip .5 .25 4.75 6.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 18175316 9.501294042584773e-40 -279620.46875 -1.9002588085169547e-39 279618.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 7 212 67 224 151
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-cut-join-on-guard
d2target 23 26
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -9.501294042584773e-40 -279621.8125 -1.1876565004538555e-40 279617.65625 -1.4251934057384839e-39 -279621.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.875 0 -742741.6875 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 26 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-cut-positive-cut-strip
d2target 23 26
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -4.657405478692411e-31 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.3012639708520614e-39 -279621.8125 1.7350190949022366e-39 279617.65625 -1.3012639708520614e-39 -279620.875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.9583333134651184 0 -830123 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 26 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-cut-negative-cut-diagonal
d2target 5 5
d2clear 205 254 51 185
d2clip .5 .25 4.75 4.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.4323310506939477e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 279652.875 0 -279620.59375 -1.4251934057384839e-39 279619.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.3125 0 -1114112.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 5 31 52 105 69
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-outside-cut-diagonal-intersection-rounding
d2target 11 9
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -4.750640014800065e-40 279618.84375 5.7007750242524e-39 -279620.6875 -4.981413991821205e-34 298051.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 9 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-interior-cut-positive-y-diagonal-with-clip
d2target 5 7
d2clear 129 108 121 95
d2clip .5 .25 4.75 6.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.321770395520754e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 -279621.8125 0 -279620.71875 -7.524713110082825e-34 279618.1875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 7 86 33 36 243
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-interior-cut-intersection-rounding
d2target 5 7
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -4.86910542850714e-31 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 5.441649714826383e-39 -279620.59375 -3.08360127151854e-38 -279618.0625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 5 7 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-interior-cut-diagonal-crosses-join
d2target 29 6
d2clear 187 59 207 131
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -4.86910542850714e-31 -1.600000023841858 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 279619.3125 5.441649714826383e-39 -279620.59375 -3.08360127151854e-38 -279618.0625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 29 6 23 149 211 159
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-interior-cut-partial-horizontal-strip
d2target 23 26
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 -279621.8125 1.9002588085169547e-39 279584.59375 -2.4323310506939477e-37 -279620.1875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 0.875 0 -742741.6875 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 26 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-interior-cut-join-on-guard-copy
d2target 23 26
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.2470449306704055e-39 -280687.40625 3.3254522142554385e-39 279618.1875 -1.6627261071277193e-39 -279620.71875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 288 96
d2xform 0 -0.625 1 0 -873813.6875 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 26 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-crossed-y-strict-corner-composite
d2target 29 6
d2clear 187 59 207 131
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -1.600000023841858 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 279619.3125 0 -279620.8125 -4.981413991821205e-34 279617.5625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 29 6 23 149 211 159
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-crossed-y-recut-terminal-diagonal
d2target 17 23
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 279619.3125 4.750640014800065e-40 -279620.8125 -6.104200392772945e-35 279923.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 17 23 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-crossed-y-one-step-corner
d2target 11 9
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 279619.3125 3.8005176170339094e-39 -279620.8125 -9.501292641286309e-39 -279620.46875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 11 9 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-crossed-y-positive-y-strip
d2target 23 26
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.813882771175973e-39 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -4.534713934432254e-40 -279621.8125 1.813882771175973e-39 279652.875 -2.321770395520754e-37 -279654.875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 26 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-crossed-y-join-inside-copy
d2target 23 26
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 8.313637542130918e-40 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -8.313637542130918e-40 -279654.875 3.3254522142554385e-39 279652.875 -4.156811764573137e-40 -279620.875 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 144 96
d2xform 0 -0.625 2 0 -1747627.375 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 26 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-ties-middle-on-right-guard
d2target 29 6
d2clear 187 59 207 131
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -1.600000023841858 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 -279620.84375 0 279618.59375 -4.981413991821205e-34 -279620.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 29 6 23 149 211 159
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-ties-first-outside-terminal-on-guard
d2target 17 23
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 -279626.59375 0 279618.59375 0 -298053.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 17 23 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-ties-vertical-positive-y-cuts
d2target 29 6
d2clear 187 59 207 131
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -1.600000023841858 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 0 -279621.3125 0 279618.59375 0 -279621.3125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 29 6 23 149 211 159
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-right-guard-ties-diagonal-past-target
d2target 17 23
d2clear 0 0 0 0
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.992565596728482e-33 -3.4666666984558105 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4251934057384839e-39 279624.59375 0 -279592.46875 0 298051.28125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 17 23 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-middle-left-copy-first-negative-cut-clip
d2target 23 19
d2clear 173 63 187 132
d2clip 0.5 0.25 22.5 18.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.8242482319685222e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -4.750640014800065e-40 279619.3125 1.9925619233086356e-33 -279620.65625 -4.750640014800065e-40 279618.8125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 19 81 33 206 172
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-middle-left-copy-terminal-positive-cut-clip
d2target 23 19
d2clear 173 63 187 132
d2clip 0.5 0.25 22.5 18.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -1.8242482319685222e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4944241516286134e-33 -279620.8125 1.9925619233086356e-33 279618.65625 -4.750640014800065e-40 -279621.3125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 19 81 33 206 172
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-middle-left-copy-interior-terminal-join-on-guard
d2target 23 19
d2clear 173 63 187 132
d2clip 0.5 0.25 22.5 18.75 per
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 0 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4944241516286134e-33 279618.8125 2.850387742028831e-33 -279620.65625 -4.750640014800065e-40 -279602.0625 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 0.625 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 19 81 33 206 172
d2poplayer
d2unclip
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-middle-left-copy-both-cuts-right-join-inside
d2target 23 19
d2clear 0 0 0 0
d2path 0 wind m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 9.501294042584773e-40 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 -1.4944241516286134e-33 -279620.8125 6.08082757482629e-32 279618.40625 -4.981413991821205e-34 -279621.3125 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 96 96
d2xform 0 -0.625 2.625 0 -2228225 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 23 19 255 255 255 255
d2poplayer
d2read
end");
    writeln!(s, "case layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-inside-start-copy-compact-y
d2target 13 11
d2clear 200 51 42 57
d2clip 0.25 0.25 12.75 10.75 per
d2path 0 alt m 0.34009382128715515 2.1998910903930664 c 0.2205870896577835 -7.129286766052246 0.11297139525413513 -2.8215463161468506 -2.321770395520754e-37 -5.3941802978515625 c 0.26592621207237244 0.017582615837454796 -0.35212624073028564 -7.069133758544922 -0.7541401386260986 3.4112143516540527 1.160885197760377e-37 0.06666667014360428 7.255532486002356e-39 -9.533333778381348 -3.62776694365041e-39 -1 6 -5.162477970123291 -0.07534654438495636 -6.755828380584717 z
d2xf 1 0 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2inv 0 -2.004739732357416e+38 3.0 0 3.0 1048576.0
d2bounds 1
d2bounds 1 0 -0.625 2.75 0 -2359297.0 0.0
d2dpi 192 96
d2xform 0 -0.625 1.375 0 -1179648.5 0.0
d2layer 0xff800000 0xff800000 0x7f800000 0x7f800000 1 1
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 13 11 238 203 212 189
d2poplayer
d2unclip
d2read
end");
    for (name, push) in [("clip", "d2clip 1 1 7 7 per"), ("layer", "d2layer 1 1 7 7 0.625")] {
        for (pop_name, pop) in [("clip", "d2unclip"), ("layer", "d2poplayer")] {
            writeln!(s, "case layer-frame-{name}-pop-{pop_name}
d2target 8 8
d2clear 19 55 87 201
{push}
d2fill 0 0 8 8 251 129 73 217
d2read
{pop}
d2fill 6 6 8 8 21 173 81 255
d2read
d2fill 2 2 7 7 118 33 175 255
d2read
end");
        }
    }
    for (name, geometry, bounds, matrix) in [
        ("sheared-rectangle", "", "1.25 1.125 6.5 6.625", shear),
        ("hollow-mask", "d2path 0 alt m 1.125 2.125 6.875 2.125 6.875 6.875 1.125 6.875 z m 1.625 2.625 6.375 2.625 6.375 6.375 1.625 6.375 z\n", maximum, identity),
        ("clipped-diagonal", "d2path 0 alt m -1 1 6 6 6.125 6.25 -0.875 1.25 z\n", "1.25 1.125 6.5 6.625", identity),
        ("clipped-two-point-mask", "d2path 0 alt m 2.5 2.5 5.5 5.5 o\n", "3.125 0 8 8", identity),
        ("clipped-ellipse", "d2ell 0 4 4 3 3\n", "6.5 0 8 8", identity),
        ("clipped-round-rect", "d2rrect 0 1 1 7 7 2.75 2.75\n", "6.875 0 8 8", shear),
        ("collapsed-mask-shear", "d2rect 0 2.5 2.5 2.5 5.5\n", infinite, shear),
        ("collapsed-mask-disjoint", "d2rect 0 2.5 2.5 5.5 2.5\n", "6.125 6.125 7.5 7.5", shear),
        ("collapsed-ellipse-nan", "d2ell 0 3.5 4 0 1.375\n", "0x7fc00000 0 8 8", shear),
        ("unbounded-polygon", polygon, infinite, shear),
    ] {
        let mask = if geometry.is_empty() { "" } else { " 0" };
        writeln!(s, "case layer-view-{name}
d2target 8 8
d2clear 19 55 87 201
{geometry}d2xform {matrix}
d2layer {bounds} 0.625{mask}
d2xform {identity}
d2fill 0 0 8 8 251 129 73 217
d2read
end");
    }
    for aa in ["per", "aliased"] {
        for (name, layer) in [("target", ""), ("layer", "d2layer 0 0 8 8 1\n")] {
            for (state, pop) in [("open", ""), ("popped", "d2unclip\n")] {
                writeln!(s, "case clip-view-{aa}-{name}-{state}
d2target 8 8
d2clear 19 55 87 201
{layer}d2clip 2.375 2.125 5.375 5.875 {aa}
d2fill 0 0 8 8 251 129 73 217
d2fill 4 4 8 8 77 143 193 123
{pop}d2read
end");
            }
        }
    }
    let clip = "d2clip 2.375 2.125 5.375 5.875 per";
    let layer = format!("d2layer {infinite} 0.625");
    for (name, first, second) in [("clip-first", clip, layer.as_str()), ("layer-first", layer.as_str(), clip)] {
        writeln!(s, "case clip-view-unbounded-{name}
d2target 8 8
d2clear 19 55 87 201
{first}
{second}
d2fill 0 0 8 8 251 129 73 217
d2read
end");
    }
    for (name, rect, matrix) in [
        ("area", "1.2890625 1.6396484375 5.7587890625 6.478515625", identity),
        ("scale", "1.2890625 1.6396484375 5.7587890625 6.478515625", "1.125 0 0 0.875 -0.125 0.25"),
        ("rotate", "1.2890625 1.6396484375 5.7587890625 6.478515625", "0 1 -1 0 8 0"),
        ("overlap-x", "2.375 1.125 2.477 5.875", identity),
        ("overlap-y", "2.375 1.125 7 1.231", identity),
        ("overlap-xy", "2.375 1.125 2.477 1.231", identity),
        ("overlap-integer-start", "2 1.125 2.477 1.231", identity),
        ("overlap-cross-integer", "1.837890625 1.3916015625 2.212890625 6.140625", identity),
        ("overlap-shear", "2.375 1.125 2.477 1.231", "1 0.125 -0.25 1 0.125 -0.375"),
        ("overlap-target-left", "-1.25 1.265625 0.3125 6.734375", identity),
        ("overlap-target-right", "7.7109375 1.46875 8.3125 7.1484375", identity),
    ] {
        writeln!(s, "case clip-strip-{name}
d2target 8 8
d2clear 19 55 87 201
d2xform {matrix}
d2clip {rect} per
d2xform {identity}
d2fill 0 0 8 8 251 129 73 217
d2unclip
d2read
end");
    }
    for (name, rect, matrix, parent) in [
        ("width", "2.375 1.125 2.375 7", identity, ""),
        ("height", "2.375 1.125 7 1.125", identity, ""),
        ("point", "2.375 1.125 2.375 1.125", identity, ""),
        ("integral-x", "2 1.125 2 7", identity, ""),
        ("integral-y", "2.375 1 2.375 7", identity, ""),
        ("offscreen", "-0.375 1.125 -0.375 7", identity, ""),
        ("transformed-point", "2.375 1.125 2.375 1.125", "1 0.25 -0.125 1 0.125 0.125", ""),
        ("shared-corner", "2.375 1.125 2.477 1.231", identity, "d2clip 2.375 1.125 7 7 per
"),
        ("inside-collapsed", "2.375 1.125 2.477 1.231", identity, "d2clip 2.375 1.125 2.375 7 per
"),
    ] {
        for (state, pop) in [
            ("open", ""),
            ("popped", if parent.is_empty() { "d2unclip
" } else { "d2unclip
d2unclip
" }),
        ] {
            writeln!(s, "case clip-strip-{name}-{state}
d2target 8 8
d2clear 19 55 87 201
{parent}d2xform {matrix}
d2clip {rect} per
d2xform {identity}
d2fill 0 0 8 8 251 129 73 217
{pop}d2read
end");
        }
    }
    // Record the geometry sink before the render target clips to its scan frame.
    for rx in ["1e13", "1e14", "4e18"] {
        for ry in ["0.09375", "0.23", "0.625"] {
            for (slope, shear, dy) in [("positive", "1", "-0.4125"), ("negative", "-1", "-0.9125")] {
                writeln!(s, "case curve-diagonal-sink-{slope}-{rx}-{ry}
d2ell 0 0.137 -0.4 {rx} {ry}
d2xf 1 0 1 {shear} 0 1 0.25 {dy}
d2simp 1 cubics
end");
            }
        }
    }
    writeln!(s, "case curve-diagonal-sink-precision-repro
d2ell 0 -0.2 -1.5 4e18 0.23
d2xf 1 0 1 1 0 1 0.25 0.5
d2simp 1 cubics
end");
    for (name, points, transform) in [
        ("triangle", "0.625 7.375 7.0625 -0.4375 5.375 -1", identity),
        ("quadrilateral", "4.5625 5.5625 -1.1875 5 -1.125 3.6875 7.3125 4.375", identity),
        ("pentagon", "-0.125 -0.5 0.3125 7.1875 3.625 5.25 4.75 7.5625 7.4375 5.0625", identity),
        ("offscreen", "-2.75 17.0625 -3.125 2.0625 22.6875 13.125", identity),
        ("fractional", "1.39208984375 5.6083984375 5.39794921875 5.98876953125 3.75 8.6875", identity),
        ("large", "5.9375 -0.42041015625 -0.58935546875 -1.578125 -126195.125 398954.4375", identity),
        ("diagonal", "-256 256 0.25 8.9375 256 -256 0.25 8.4775", identity),
        ("shear-y", "-1.3125 6.75 6.0625 1.5 7.8125 0.0625", "1 1e-9 0 1 0 0"),
        ("shear-x", "-0.625 0.375 10.4375 23.1875 16.875 9.3125", "1 0 1e-7 1 0 0"),
        ("translate-y", "-2.75 17.0625 -3.125 2.0625 22.6875 13.125", "1 0 0 1 0 1e-7"),
        ("translate-x", "23 9.875 23.1875 4.0625 7.3125 10.1875 2.4375 -0.875 7.5625 13.9375", "1 0 0 1 1e-7 0"),
    ] {
        writeln!(s, "case aliased-grid-tie-{name}
d2target 8 8
d2aa aliased
d2clear 19 55 87 201
d2path 0 alt m {points} z
d2xform {transform}
d2fillg 0 255 255 255 255
d2read
end");
    }
    for (name, points, world) in [
        ("geometry-translation", "23 9.875 23.1875 4.0625 7.3125 10.1875 2.4375 -0.875 7.5625 13.9375", identity),
        ("geometry-and-target", "2 -3.8125 -2.1875 5.875 3.8125 12.25", "0 1 -1 0 8 0"),
    ] {
        writeln!(s, "case aliased-grid-tie-{name}
d2target 8 8
d2aa aliased
d2clear 19 55 87 201
d2path 0 alt m {points} z
d2xf 1 0 1 0 0 1 1e-7 0
d2xform {world}
d2fillg 1 255 255 255 255
d2read
end");
    }
    for (name, shear, dy) in [
        ("positive-top", "1", "-0.4125"), ("positive-bottom", "1", "7.4625"),
        ("negative-middle", "-1", "6.9625"), ("negative-bottom", "-1", "9.525"),
    ] {
        for aa in ["aliased", "per"] {
            writeln!(s, "case curve-diagonal-fill-{name}-{aa}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
d2ell 0 0.137 -0.4 1e13 0.625
d2xform 1 {shear} 0 1 0.25 {dy}
d2fillg 0 255 255 255 255
d2read
end");
        }
    }
    for (name, fill, figures) in [
        ("point-contact", "wind", "m 0 0 1 4 4 1 z m 0 0 -1 -4 -4 -1 z m 0 0 -1 4 -4 1 z m 0 0 1 -4 4 -1 z"),
        ("point-contact-reordered", "wind", "m 0 0 1 -4 4 -1 z m 0 0 1 4 4 1 z m 0 0 -1 -4 -4 -1 z m 0 0 -1 4 -4 1 z"),
        ("edge-contact", "wind", "m 0 0 0 4 4 0 z m 0 0 0 -4 -4 0 z m 0 0 0 4 -4 0 z m 0 0 0 -4 4 0 z"),
        ("overlap-alternate", "alt", "m 0 0 4 0 -1 4 z m 0 0 1 4 -4 0 z m 0 0 -4 0 1 -4 z m 0 0 -1 -4 4 0 z"),
    ] {
        writeln!(s, "case shared-vertex-{name}
d2path 0 {fill} {figures}
d2outline 0
d2tess 0
end");
    }
    for (name, op, a, b) in [
        ("edge-intersection", "intersect", "m 0 0 0 4 4 0 z m 0 0 0 -4 -4 0 z", "m 0 0 0 4 -4 0 z m 0 0 0 -4 4 0 z"),
        ("overlap-xor", "xor", "m 0 0 -1 4 4 0 z m 0 0 1 -4 -4 0 z", "m 0 0 1 4 -4 0 z m 0 0 -1 -4 4 0 z"),
    ] {
        writeln!(s, "case shared-vertex-{name}
d2path 0 wind {a}
d2path 1 wind {b}
d2combine 0 1 {op}
end");
    }
    for (name, figures) in [
        ("vertical", "m 0 0 8 0 -2 8 z m 0 0 0 8 -8 -2 z m 0 0 -8 0 2 -8 z m 0 0 0 -8 8 2 z"),
        ("horizontal", "m 0 0 0 8 8 -2 z m 0 0 8 0 -2 -8 z m 0 0 0 -8 -8 2 z m 0 0 -8 0 2 8 z"),
        ("translated", "m 1 -2 9 -2 -1 6 z m 1 -2 1 6 -7 -4 z m 1 -2 -7 -2 3 -10 z m 1 -2 1 -10 9 0 z"),
    ] {
        for fill in ["alt", "wind"] {
            writeln!(s, "case shared-vertex-axis-crossing-{name}-{fill}
d2path 0 {fill} {figures}
d2outline 0
d2combine 0 0 union
d2tess 0
end");
        }
    }
    for (name, path) in [
        ("pair", "d2path 0 wind m -57 -42 33 36 33 -42 z m 33 -42 -19 10 37 -38 z"),
        ("origin", "d2path 0 wind m 18 54 0 0 6 -2 z m 40 40 -10 30 0 0 z"),
        ("vertical", "d2path 0 wind m 69 -30 33 42 33 -42 z m 57 30 -27 18 33 -42 z"),
        ("axis-zero", "d2path 0 wind m -60 -10 0 0 112 42 z m 0 30 0 0 60 18 z"),
        ("slanted", "d2path 0 wind m 0 0 -540 60 -6 0 z m -256 32 -200 20 0 0 z"),
        ("rightward", "d2path 0 wind m 14 42 0 0 -72 24 z m -24 -8 -34 102 0 0 z"),
        ("translated", "d2path 0 wind m 21 -44 33 -42 113 -2 z m 33 -14 33 -42 141 -6 z"),
        ("fractional", "d2path 0 wind m -541.625 -10.8125 -121.625 9.1875 -649.625 153.1875 z m -788.625 78.1875 -121.625 9.1875 -345.625 89.1875 z"),
        ("third-contour", "d2path 0 wind m -3.6875 5.125 0 0 1.125 5.875 z m 0 0 -4.4375 0.5625 -1.1875 1.6875 z m -2.1875 9.875 0 0 -7.1875 4.25 z m 5 7.25 -0.1875 0.9375 0 0 z"),
        ("coincident", "d2path 0 wind m -1.125 1.375 -6.0625 0.375 0 0 z m -5.4375 2.8125 0 0 -3.5 -1.25 z m -4.8125 -4.5 0 0 -6.1875 0.4375 z m -6 -2.125 -4.25 -9.8125 0 0 z"),
        ("second-cut", "d2path 0 wind m 139.125 74.625 12.125 -5.375 -104.875 40.625 z m 77.125 128.625 12.125 -5.375 -115.875 -27.375 z m -35.875 58.625 114.125 -3.375 12.125 -5.375 z m 5.125 64.625 12.125 -5.375 6.125 -10.375 z"),
        ("third-contour-shared-start", "d2path 0 wind m -121.625 9.1875 -569.625 121.1875 -913.625 -674.8125 z m -1507.625 -158.8125 -373.625 -956.8125 -121.625 9.1875 z m -13.625 -290.8125 -121.625 9.1875 -569.625 121.1875 z m -7.625 845.1875 -889.625 -302.8125 -121.625 9.1875 z"),
    ] {
        writeln!(s, "case shared-vertex-left-exchange-{name}
{path}
d2tess 0
end");
    }
    for (name, path) in [
        ("axis", "d2path 0 alt m 96 -4 75 17 -114 6 z m 138 -144 -72 76 54 -77 z m 96 -4 -93 5 96 29 z"),
        ("steep", "d2path 0 alt m 17 20 -18 8 42 -16 z m 17 -42 42 -16 -38 16 z m -13 19 32 -44 -3 -21 z"),
        ("reversed", "d2path 0 alt m 56 156 4 20 -48 -132 z m -100 24 56 -12 -22 -36 z m -22 -19 56 -12 -74 18 z"),
        ("crossing-rational", "d2path 0 alt m 208 -79 -44 52 -44 17 z m 61 -206 -23 78 40 -168 z m -170 65 -44 44 208 -79 z"),
        ("fractional", "d2path 0 alt m -41.75 2.5 30.5 -1.75 26.25 8.75 z m 13.5 -11.5 30.5 -1.75 -33.25 2.0 z m 0.75 6.5 -24.75 -23.25 30.5 28.75 z"),
        ("sheared", "d2path 0 alt m -7.0 -19.0 1.5 -13.75 9.0 23.0 z m 3.0 2.0 -82.5 -34.75 80.0 33.5 z m 11.0 28.25 22.5 28.25 -7.0 -19.0 z"),
        ("scaled", "d2path 0 alt m 1904 4736 -2848 -7056 608 1744 z m -3712 1936 3200 -1648 3200 -1200 z m 3200 -1648 -4576 2384 3200 -1072 z"),
        ("small", "d2path 0 alt m 1.6875 1.4375 -0.9375 -0.75 0.9375 2.4375 z m 1.3125 -0.1875 -2.4375 0.4375 -1.6875 -0.6875 z m 1.3125 -0.1875 -1.6875 -1.4375 -2.8125 0.5 z"),
        ("distinct-ends", "d2path 0 alt m -44 9 21 -15 41 -8 z m -34 23 -39 8 11 -2 z m 36 101 -34 -95 6 -13 z"),
        ("earlier-boundary-cut", "d2path 0 alt m -74 58 62 -43 -74 53 z m -91 65 62 -43 -57 17 z m 79 182 28 85 -74 -169 z"),
        ("additional-contour", "d2path 0 alt m 4.8125 -2.1875 -1.6875 0.8125 1.5625 1.25 z m -5.75 2.6875 4.8125 -2.1875 -4.125 3.3125 z m -1.6875 -2.5625 6.4375 9.9375 -0.0625 2.5 z m 0.6875 4.25 -2.5 -1.25 4.0625 0.6875 z"),
        ("shared-peak", "d2path 0 alt m -576 1960 160 -912 1264 -4280 z m 1448 -800 -944 376 1632 -632 z m -208 88 528 -160 1632 -632 z"),
    ] {
        writeln!(s, "case shared-vertex-coincident-crossing-{name}
{path}
d2tess 0
end");
    }
    for (name, figures) in [
        ("overlap", "m 0 0 4 0 -1 4 z m 0 0 1 4 -4 0 z"),
        ("translated", "m 0 1024 4 1024 -1 1028 z m 0 1024 1 1028 -4 1024 z"),
        ("distinct-starts", "m 1 0 4 0 -1 3 z m -1 0 1 3 -4 0 z"),
        ("distinct-starts-reflected", "m -1 0 -4 0 1 3 z m 1 0 -1 3 4 0 z"),
        ("merge", concat!("m 235 210 217 200 222 224 z m 222 202 227 195 231 215 z ",
            "m 241 201 225 224 223 193 214 191 z m 217 219 235 218 220 196 244 220 231 204 z")),
    ] {
        writeln!(s, "case tess-boundary-exchange-{name}
d2path 0 wind {figures}
d2tess 0
d2area 0
end");
    }
    for (name, points) in [
        ("ordinary", "5 -6 0 4 3 1 -7 -7 2 7"),
        ("reversed", "2 7 -7 -7 3 1 0 4 5 -6"),
        ("translated", "3 -5 -2 5 1 2 -9 -6 0 8"),
    ] {
        writeln!(s, "case tess-nested-merge-{name}
d2path 0 wind m {points} z
d2tess 0
d2area 0
end");
    }
    for (name, points) in [
        ("integer", "8 -9 -7 -3 5 4 3 6 -8 -9 -5 0"),
        ("eighth-grid", "5.375 1.25 0.5 0.625 4.875 -2.5 0.75 -1.125 1.625 2.125 2.375 2.125 0.875 -1.625 2 2.625"),
        ("multiple-crossings", "-7 -8 15 30 41 -16 43 46 3 -16 -9 18 -19 -4 37 -8 -3 22"),
    ] {
        writeln!(s, "case tess-recut-exchange-{name}
d2path 0 wind m {points} z
d2tess 0
end");
    }
    for (name, contours) in [
        ("level-ends", "m -17 17 -10 24 -22 19 z m -17 17 -13 19 -25 24 z"),
        ("lower-prior-end", "m 2 -3 -4 2 3 5 z m 2 -3 0 -6 -4 5 z"),
        ("higher-prior-end", "m 64 -64 59 -55 68 -56 z m 64 -64 60 -57 69 -55 z"),
        ("centered-y", "m 55 95 135 5.03317e+07 -89 1.17441e+08 z m 55 95 231 1.17441e+08 -41 5.03317e+07 z"),
        ("centered-x", "m -88 25 3.35543e+07 73 -1.17441e+08 137 z m -88 25 1.50995e+08 137 -1.17441e+08 73 z"),
        ("centered-two-axes", "m 201326537 218103662 -134217783 150994798 -55 -146 z m -134217783 218103662 -55 -146 100663241 50331502 z"),
    ] {
        for fill in ["wind", "alt"] {
            writeln!(s, "case tess-same-row-left-anchor-{name}-{fill}
d2path 0 {fill} {contours}
d2tess 0
d2area 0
end");
        }
    }
    for (name, contours) in [
        ("level-peaks", "m 64 -64 59 -55 68 -55 z m 64 -64 60 -57 69 -55 z m 64 -64 59 -72 71 -71 z"),
        ("higher-previous-peak", "m 64 -64 59 -55 68 -54 z m 64 -64 60 -57 69 -55 z m 64 -64 59 -72 71 -71 z"),
        ("lower-previous-peak", "m 64 -64 59 -55 68 -56 z m 64 -64 60 -57 69 -55 z"),
        ("two-contours", "m -92 39 -102 89 -66 104 z m -92 39 -104 104 -84 104 z"),
        ("centered-reversed", "m 69 150994880 60 117440448 64 -64 z m 68 150994880 59 150994880 64 -64 z"),
    ] {
        for fill in ["wind", "alt"] {
            writeln!(s, "case tess-shared-end-left-anchor-{name}-{fill}
d2path 0 {fill} {contours}
d2tess 0
d2area 0
end");
        }
    }
    for (name, contours) in [
        ("shared-end-left-first", "m 2 -3 9 0 -3 -5 z m 2 -3 5 0 5 2 z"),
        ("prior-ended-right-first", "m 2 -3 9 3 -3 -5 z m 2 -3 5 0 5 2 z"),
        ("prior-active", "m -25 20 199 24596 -121 -4076 z m -25 20 55 8212 55 12308 z"),
        ("fractional", "m 0 43 1 49 1.5 57 z m 0 43 2.75 59 -2 33 z"),
        ("centered", "m 75 -7 218103883 32761 -134217653 -16391 z m 75 -7 50331723 8185 50331723 20473 z"),
    ] {
        for fill in ["wind", "alt"] {
            writeln!(s, "case tess-different-row-anchor-{name}-{fill}
d2path 0 {fill} {contours}
d2tess 0
d2area 0
end");
        }
    }
    for (name, contours) in [
        ("level-ends", "m 0 0 -2 5 -9 -4 z m 2 4 2 0 6 9 z m 3 0 -7 1 -2 -5 z"),
        ("level-ends-other-order", "m 0 0 -4 -1 -5 -6 z m 0 0 -8 -4 5 1 z m 0 0 0 -4 -3 7 z m 0 0 -3 6 -2 5 z"),
        ("both-recut", "m 0 0 4 6 0 4 z m 0 0 -6 -4 4 -6 z m 0 0 -4 -8 2 7 z m 0 0 -3 -6 -6 5 z"),
        ("shared-preceding-peak", "m -29 -68 4067 -180 36835 -164 z m -4125 60 -12317 -180 16355 140 z m 36835 -164 -16413 -148 -20509 -20 z m 28643 -180 -36893 60 -29 -68 z"),
        ("level-ends-centered", "m 13 -23 11 83886057 4 -67108887 z m 15 67108841 15 -23 19 150994921 z m 16 -23 6 16777193 11 -83886103 z"),
        ("level-ends-fractional", "m -10 -20 -10.25 140 -11.125 -148 z m -9.75 108 -9.75 -20 -9.25 268 z m -9.625 -20 -10.875 12 -10.25 -180 z"),
    ] {
        for fill in ["wind", "alt"] {
            writeln!(s, "case tess-recut-merge-right-anchor-{name}-{fill}
d2path 0 {fill} {contours}
d2tess 0
d2area 0
end");
        }
    }
    writeln!(s, "case tess-recut-exchange-single-contour-shared-predecessor
d2path 0 wind m 6 -22 15 -19 6 -6 12 -21 19 -9 21 -11 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-uncut-band-merge
d2path 0 wind m 51 -16 12 -11 47 14 14 3 21 -23 27 -23 15 7 24 -27 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-recut-band-merge
d2path 0 wind m 0 -4.5 -23 8.5 -4 19.5 -19 17.5 -4 -2.5 -6 25.5 -17 20.5 0 14.5 -31 -5.5 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-held-band-merge
d2path 0 wind m 99 212 -509 -140 227 -556 -765 -588 227 52 -317 244 35 404 99 -492 -381 148 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-two-boundary-right-first
d2path 0 wind m -323 138 -116 -232 59 72 27 -166 -292 75 156 40 77 -133 -20 139 -340 -357 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-two-boundary-held
d2path 0 wind m 104 52.75 111.5 51.75 104 41.75 105 55.75 110.5 53.25 102 50.25 117.5 40.25 102 40.75 113.5 47.25 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-sole-left-ear-order
d2path 0 wind m -5.25 6.890625 -1 8.40625 -8.78125 13.375 -1 13.15625 -6.734375 9.890625 -2.03125 7.140625 -5.734375 7.609375 -2.015625 12.59375 -2.53125 5.59375 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-sole-left-ear-order-held
d2path 0 wind m 4.5 -92.25 13 -89.25 -2.5 -79.25 13 -79.75 1.5 -86.25 11 -91.75 3.5 -90.75 11 -80.75 10 -94.75 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-sole-left-five-vertices
d2path 0 wind m 352 128 240 -408 -400 -216 208 -184 -360 -312 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-sole-left-zero-height
d2path 0 wind m 38.625 -15.515625 -12.875 0.578125 1.609375 42.421875 6.4375 40.8125 -11.265625 -1.03125 0 47.25 43.453125 32.765625 -17.703125 26.328125 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-split-band-zero-height
d2path 0 wind m 10.546875 -4.359375 -2.34375 0.328125 0 9.3125 2.34375 10.09375 -2.34375 -2.40625 0 11.265625 11.71875 7.75 -3.90625 4.625 z
d2tess 0
end");
    writeln!(s, "case tess-recut-left-exchange-shared-end-recut-matrix
d2path 0 wind m -18.625 4.875 -17.5 8.5 -16.375 3.5 -13.625 7.75 -14.75 3.75 -17.875 4.5 -17.875 5.375 -14.5 4 z
d2tess 0
end");
    writeln!(s, "case tess-recut-left-exchange-shared-end-seeded-contour-area
d2path 0 wind m 51 -77 67 -17 75 -91 129 -19 101 -89 47 -73 55 -67 117 -89 z
d2tess 0
d2area 0 0.25
end");
    writeln!(s, "case tess-recut-left-exchange-shared-end-independent-contour-area
d2path 0 wind m 48 148 -32 98 -58 -80 12 38 46 -134 -90 174 -132 -88 108 60 -132 -176 z
d2tess 0
d2area 0 0.25
end");
    writeln!(s, "case tess-recut-left-exchange-shared-end-multiple-figures
d2path 0 wind m -12 -4.5 -15.25 -13.75 -4.75 13.5 5 12.25 15 -15.5 -2.75 -16.5 -13.75 -10.25 z m -8.75 5.5 -4.75 -0.5 -13.75 5 -12.75 9.5 -14.25 -12.25 -7.5 -2.5 12.25 6.25 -8 -11.25 -3.5 2.25 10 16.25 -17 0.5 -9.25 9.75 z m 8 5.5 -0.75 10.25 10.5 6.25 7 -12.25 9.25 -5.75 6.75 10 10.75 -17.75 5.5 4 -1 10.75 z
d2tess 0
end");
    writeln!(s, "case tess-recut-converging-band-merge-predecessor-matrix
d2path 0 wind m 155 36 75 -142 -22 129 -342 -366 -325 129 -116 -237 57 66 29 -171 -292 69 z
d2tess 0
end");
    writeln!(s, "case tess-recut-converging-band-merge-predecessor-seeded-contour
d2path 0 wind m -53.5 -173.5 -155 8 -163.5 -239 -3.5 8.5 44.5 -128.5 85.5 -38 -139 -23 20 -144.5 35 -23.5 z
d2tess 0
end");
    writeln!(s, "case tess-recut-converging-band-merge-predecessor-triangles-and-area
d2path 0 wind m 75 156 -277 -446 -683 292 -725 -696 -81 286 113 -258 267 96 -619 158 19 -322 z
d2tess 0
d2area 0 0.25
end");
    writeln!(s, "case tess-recut-converging-band-merge-predecessor-independent-triangles-and-area
d2path 0 wind m -158.25 -152 -155.25 -27.75 -103.5 -119.25 -58.25 -44.5 -67.5 -104 -146.5 -43.75 -35.25 -52 -55.25 -95.75 -78.5 -28 z
d2tess 0
d2area 0 0.25
end");
    writeln!(s, "case tess-recut-converging-band-merge-recut-matrix
d2path 0 wind m -37 13 19.25 8.75 9.25 -13.125 -3 21 -43.25 -40.875 -41.25 21 -14.875 -25.125 7.125 13.25 2.75 -17 z
d2tess 0
end");
    writeln!(s, "case tess-recut-converging-band-merge-recut-held
d2path 0 wind m -85.5 7 -105.5 -24 -104.5 7 -91.5 -16 -80.5 3 -82.5 -12 -102.5 3 -74.5 1 -79.5 -10 z
d2tess 0
end");
    writeln!(s, "case tess-recut-converging-band-merge-random-contour
d2path 0 wind m -416 144 432 32 336 -392 -432 -448 288 -280 -520 392 304 -72 -176 -304 -376 -608 488 368 416 -160 -320 -608 z
d2tess 0
end");
    writeln!(s, "case tess-recut-converging-band-merge-same-contour-in-multiple-figures
d2path 0 wind m 56 184 16 56 -280 408 -208 632 -104 -72 -80 24 104 -264 -64 248 416 600 576 192 496 608 496 176 z m -176 200 -96 -80 -376 -136 152 -128 432 208 256 584 -448 -128 -264 -304 392 48 224 304 -224 584 z m -248 16 -72 -560 -440 176 496 -16 -112 -376 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-split-band-recut-heads-zero-x
d2path 0 wind m -3.5 667.3125 -2005.4375 5838.984375 2721.359375 5227.28125 7114.5 -1612.671875 -1894.21875 1279.015625 4055.984375 500.484375 274.546875 -2168.765625 5335 6283.859375 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-split-band-recut-heads-zero-y
d2path 0 wind m 120.234375 -70.53125 19.296875 -73.5 50.46875 25.953125 -46.015625 91.265625 44.53125 -57.171875 10.390625 28.921875 z m 66.796875 2.203125 69.765625 162.515625 93.515625 -86.859375 -7.421875 128.375 -86.09375 -43.8125 59.375 31.890625 -81.640625 -66.078125 z
d2tess 0
end");
    writeln!(s, "case tess-recut-exchange-single-contour-split-band-recut-heads-multiple-figures
d2path 0 wind m -66 -64 -72 44 6 -2 38 30 -94 -50 -102 26 10 6 -56 -54 74 96 68 100 z m 48 -114 108 60 62 76 -46 38 88 84 -20 48 108 0 126 -48 -52 74 z
d2tess 0
end");
    let retraced = "m 8 144 -24 -336 -232 64 400 -64 -24 -336 z";
    for (name, fill, figure) in [
        ("winding", "wind", retraced),
        ("alternate", "alt", retraced),
        ("split-figure", "wind", "m -24 -336 -232 64 400 -64 z m 8 144 -24 -336 z"),
        ("late-span", "alt", "m -276 96 424 -29 -78 -373 49 88 -78 -373 z"),
        ("other-direction", "alt", "m 63 4 -127 53 -12 -133 123 174 -12 -133 z"),
        ("separate-retrace", "wind", "m 227 -814 1035 -150 -1285 50 z m 115 554 227 -814 z"),
    ] {
        writeln!(s, "case tess-recut-exchange-retraced-crossing-{name}
d2path 0 {fill} {figure}
d2tess 0
d2area 0 0.5
end");
    }
    for (name, path) in [
        ("split-outward", "wind m 34 44 25.5 -4 0 -148 -63 -27 162 -65 0 -148 z"),
        ("split-return", "wind m 34 44 0 -148 -63 -27 162 -65 0 -148 25.5 -4 z"),
        ("split-both", "wind m 34 44 25.5 -4 0 -148 -63 -27 162 -65 0 -148 8.5 -100 z"),
        ("split-both-swapped", "wind m 34 44 8.5 -100 0 -148 -63 -27 162 -65 0 -148 25.5 -4 z"),
        ("origin", "wind m -6.25 5.5 11 -125 112 -93 -71 1 11 -125 5.25 -81.5 -12 49 z"),
        ("origin-rotated", "wind m 11 -125 112 -93 -71 1 11 -125 5.25 -81.5 -12 49 -6.25 5.5 z"),
        ("translated", "wind m 121.75 5.5 139 -125 240 -93 57 1 139 -125 133.25 -81.5 116 49 z"),
        ("alternate-shorter-end", "alt m 8 144 -24 -336 -232 64 400 -64 -24 -336 4 84 z"),
        ("winding-shorter-end", "wind m 8 144 -24 -336 -232 64 400 -64 -24 -336 4 84 z"),
        ("large-coordinates", "alt m -1.261646643e+10 1.58376919e+10 -2.899102925e+10 -4.724464026e+10 -1610612736 -1.181116006e+10 -6.093484851e+10 -268435456 -2.899102925e+10 -4.724464026e+10 -1.671010714e+10 67108864 z"),
        ("separate-sweep-rows", "alt m 236 -1017 351 -1517 374 -1617 -482 -1137 1062 -1345 374 -1617 305 -1317 144 -617 98 -417 6 -17 29 -117 z m -487 -4 -477 -4 -485 0 z"),
        ("affine-stem", "alt m 1156 -2693 -1131.5 -870.5 -1284 -749 88.5 -1842.5 1156 -2693 -1388 -1069 1516 -2325 z"),
        ("separate-contour-same-rows", "alt m -1311 -45 305 -509 201 -933 -383 211 -273.5 -3.5 201 -933 z m 307 -361 312 -360 310 -355 z"),
        ("second-lobe-control", "wind m 136.5 28 128 -20 65 101 44 100 43 106 48 105 42 99 44 100 65 101 290 63 128 -20 153.5 124 162 172 z"),
] {
        writeln!(s, "case tess-recut-exchange-retraced-partial-{name}
d2path 0 {path}
d2tess 0
end");
    }
    for (name, path) in [
        ("one", "wind m 0 -148 162 -65 -63 -27 -31.5 -87.5 0 -148 25.5 -4 34 44 z"),
        ("two", "wind m 34 44 25.5 -4 0 -148 -63 -27 49.5 -46 162 -65 0 -148 z"),
        ("three", "wind m 0 -148 34 44 25.5 -4 0 -148 -63 -27 162 -65 81 -106.5 z"),
        ("pair", "wind m 0 -148 25.5 -4 34 44 0 -148 81 -106.5 162 -65 -63 -27 -31.5 -87.5 z"),
        ("all", "wind m 162 -65 81 -106.5 0 -148 34 44 25.5 -4 0 -148 -31.5 -87.5 -63 -27 49.5 -46 z"),
        ("held-1", "wind m 111 1125 271.5 786 432 447 485.5 334 539 221 616 338 693 455 847 689 574 720.5 119 773 276.5 566 329 497 434 359 539 221 485.5 334 432 447 325 673 z"),
        ("held-2", "alt m -341 624 256 375 1251 -40 691 -595 579 -706 467 -817 355 -928 445 -708 535 -488 715 -48 1075 832 985 612 535 -488 445 -708 355 -928 268 -734 7 -152 z"),
    ] {
        writeln!(s, "case tess-recut-exchange-retraced-partial-side-{name}
d2path 0 {path}
d2tess 0
end");
    }
    let rotated = "m -53 53 17 47 -28 -11 6 61 34 30 z";
    for (name, fill, figure) in [
        ("rotated", "wind", rotated),
        ("alternate", "alt", rotated),
        ("vertical-return", "wind", "m 34 12 -9 51 26 21 26 3 24 44 z"),
        ("short-right-span", "wind", "m -54 -52 22 -43 -28 10 11 -61 38 -38 z"),
        ("active-predecessor", "wind", "m 49 -57 -25 -39 22 12 -8 -65 -30 -28 z"),
        ("longer-contour", "wind", "m 8 -46 58 -44 -46 154 40 58 -88 -72 118 146 z"),
    ] {
        writeln!(s, "case tess-recut-exchange-left-peak-origin-{name}
d2path 0 {fill} {figure}
d2tess 0
d2area 0 0.5
end");
    }
    let shared_return = "m 53 -53 -17 -47 28 11 -6 -61 -34 -30 z";
    for (name, fill, figure) in [
        ("shared-return", "wind", shared_return),
        ("shared-return-alternate", "alt", shared_return),
        ("level-return-left", "wind", "m 53 -53 -17 -47 28 11 -11 -57 -25 -57 -34 -30 z"),
        ("level-return-right", "wind", "m 53 -53 -17 -47 28 11 19 -72 5 -72 -34 -30 z"),
        ("staggered-return", "wind", "m 53 -53 -17 -47 28 11 3 -33 -6 -61 -34 -30 z"),
        ("tilted-return-left", "wind", "m 53 -53 -17 -47 28 11 -11 -69 -25 -73 -34 -30 z"),
        ("tilted-return-right", "wind", "m 53 -53 -17 -47 28 11 -11 -69 -25 -65 -34 -30 z"),
        ("tilted-return-own-end", "wind", "m 56 -54 -14 -44 31 13 -9 -49 11 -60 -37 -29 z"),
        ("tilted-return-reversed", "wind", "m -33 -33 -6 -72 -4 -54 30 10 -20 -45 51 -56 z"),
        ("tilted-return-early-end", "wind", "m -17.875 14.75 -21.875 -15.125 -0.25 22.875 26 -23.25 28.25 39.25 -12 -22.75 -24 10.75 -33.875 -11.125 22.25 -14.75 z"),
        ("longer-contour", "wind", "m 94 -56 -152 86 -100 -42 -16 110 -158 16 28 72 32 -112 -76 70 z"),
    ] {
        writeln!(s, "case tess-peak-merge-{name}
d2path 0 {fill} {figure}
d2tess 0
d2area 0 0.5
end");
    }
    for (name, figures) in [
        ("three-contours", "m 0 0 8 2 -8 4 z m 0 0 0 -8 -8 8 z m 0 0 -2 -8 8 4 z"),
        ("reversed-translated", "m -3 4 -11 8 5 6 z m -3 4 -11 12 -3 -4 z m -3 4 5 8 -5 -4 z"),
        ("four-contours", "m 2 -3 -5 -5 0 -3 z m 2 -3 10 -11 10 0 z m 2 -3 10 2 7 5 z m 2 -3 6 -11 2 0 z"),
    ] {
        for fill in ["alt", "wind"] {
            writeln!(s, "case tess-recut-merge-{name}-{fill}
d2path 0 {fill} {figures}
d2tess 0
end");
        }
    }
    for (name, figures) in [
        ("level-wide", "m 0 0 7 7 -7 2 z m 0 0 4 2 -8 7 z"),
        ("level-steep", "m 2 -3 -3 2 3 5 z m 2 -3 0 -6 -4 5 z"),
        ("lower-left-start", "m 2 -3 9 2 -3 -5 z m 2 -3 5 0 5 2 z"),
        ("lower-left-start-translated", "m -6 2 1 7 -11 0 z m -6 2 -3 5 -3 7 z"),
        ("cut-right-of-left-start", "m 2 -3 9 2 -3 -5 z m 2 -3 6 0 5 2 z"),
    ] {
        for fill in ["alt", "wind"] {
            writeln!(s, "case tess-recut-pair-{name}-{fill}
d2path 0 {fill} {figures}
d2tess 0
end");
        }
    }
    for (name, figures) in [
        ("rightward", concat!("m 0 0 1 -16 -4 -4 z m 1 1 -6 -4 -11 15 z ",
            "m 2 3 -13 11 18 -10 z m -4 4 6 8 3 -12 z")),
        ("leftward", concat!("m 2 -2 12 10 -6 -8 z m 4 2 -9 -6 3 -11 z m -4 -1 -10 7 7 1 z ",
            "m -3 1 0 2 5 11 z m -4 -1 7 -16 -9 -5 z m -4 -4 -7 -6 -13 -20 z")),
        ("common-vertex", "m 0 0 -4 13 15 -3 z m 0 0 13 -12 -2 9 z m 0 0 5 -1 10 3 z m 0 0 8 -1 0 2 z"),
        ("converging", concat!("m 5 -5 -10 -4 12 -9 z m -2 0 1 -4 -12 -6 z m 2 2 18 6 -6 -4 z ",
            "m 1 2 3 5 0 3 z m 4 -2 8 14 7 -14 z m 2 0 16 16 15 -3 z")),
    ] {
        for fill in ["alt", "wind"] {
            writeln!(s, "case tess-recut-right-{name}-{fill}
d2path 0 {fill} {figures}
d2tess 0
end");
        }
    }
    for (name, figures) in [
        ("shared-peak", concat!("m 2 -3 10 3 9 -7 z m 2 -3 3 -3 -1 5 z ",
            "m 2 -3 8 -8 5 3 z m 2 -3 -1 5 1 -11 z")),
        ("vertical-predecessor", concat!("m 2 -3 -2 -9 -1 0 z m 2 -3 10 2 -3 -7 z ",
            "m 2 -3 6 -10 2 -4 z m 2 -3 -4 -2 8 -5 z")),
        ("shared-endpoint", concat!("m 2 -3 2 -6 -6 -11 z m 2 -3 6 5 -2 -8 z ",
            "m 2 -3 0 2 -4 -7 z m 2 -3 -2 -8 7 5 z")),
        ("separate-starts", concat!("m 5 -2 -2 0 22 5 z m -2 4 -5 -6 4 -6 z m 1 -6 -10 1 17 -1 z ",
            "m -1 -6 -5 1 5 0 z m 4 0 -11 -8 8 -5 z m 0 -4 -14 3 16 -6 z")),
        ("same-predecessor-edge", concat!("m 3 -3 12 -10 3 5 z m 1 -4 14 12 0 -2 z ",
            "m 3 -4 -8 3 16 -3 z m -4 -3 -5 9 7 3 z")),
    ] {
        for fill in ["alt", "wind"] {
            writeln!(s, "case tess-recut-right-peak-{name}-{fill}
d2path 0 {fill} {figures}
d2tess 0
end");
        }
    }
    for (name, figures) in [
        ("three-contours", "m 2 -3 2 4 8 1 z m 2 -3 6 -2 9 5 z m 2 -3 9 -2 -6 0 z"),
        ("four-contours", "m 0 5 -9 9 12 7 z m -2 1 -8 8 15 10 z m -4 4 -19 7 -5 13 z m 1 5 -3 -2 9 14 z"),
        ("six-contours", concat!("m -1 6 -18 4 6 5 z m 4 -6 0 -7 4 -13 z m 1 4 -7 -4 11 7 z ",
            "m 5 3 6 13 10 10 z m 3 -3 1 -5 5 -11 z m 3 7 -12 12 15 2 z")),
    ] {
        for fill in ["alt", "wind"] {
            writeln!(s, "case tess-recut-right-edge-{name}-{fill}
d2path 0 {fill} {figures}
d2tess 0
end");
        }
    }
    for (name, figures) in [
        ("unequal-tips", "m 0 0 4 0 -1 3 z m 0 0 1 5 -4 0 z"),
        ("unequal-tips-reflected", "m 0 0 -4 0 1 5 z m 0 0 -1 3 4 0 z"),
        ("unequal-widths", "m 1 0 3 0 -1 2 z m 0 0 1 4 -4 0 z"),
    ] {
        writeln!(s, "case tess-first-piece-{name}
d2path 0 wind {figures}
d2tess 0
d2area 0
end");
    }
    for (name, op, a, b) in [
        ("union-residual", "union", "m -356 -613 359 652 -4176 652 -4176 -613 z",
            "m -168 -405 300 791 -4120 791 -4120 -405 -1910 0 z"),
        ("union-zero", "union", "m -619 86 746 86 746 23 -619 -82 z",
            "m -321 -605 563 -605 563 442 -321 -306 z"),
        ("intersection-negative", "intersect", "m -1119 -231 376 29 376 -4217 -1119 -4217 0 -2037 z",
            "m -352 -67 545 11 545 -4161 -352 -4161 z"),
        ("intersection-positive", "intersect", "m -668 -4074 1217 -4074 1217 298 -668 -27 z",
            "m 0 -1812 -756 -4070 926 -4070 926 631 -756 -355 z"),
        ("intersection-zero", "intersect", "m -48 82 212 322 212 -4059 -48 -4059 0 -1874 z",
            "m -326 26 428 258 428 -4047 -326 -4047 z"),
    ] {
        writeln!(s, "case outline-axis-{name}
d2path 0 wind {a}
d2path 1 wind {b}
d2combine 0 1 {op}
end");
    }
    for (name, mode, figures) in [
        ("winding-residual", "wind", "m -800 -1302 88 215 -913 215 -913 -1302 z m 1078 -1830 -897 1409 -1019 1409 -1019 -1830 z"),
        ("alternate-zero", "alt", "m -103 -30 119 118 119 -149 -103 -371 z m -2 36 31 80 31 -281 -2 -314 z"),
    ] {
        writeln!(s, "case outline-axis-{name}
d2path 0 {mode} {figures}
d2outline 0
end");
    }
    for (name, commands) in [
        ("outline", "d2path 0 wind m 1 0 7 0 -1 3 z m -1 0 1 3 -7 0 z
d2outline 0"),
        ("oblique-union", "d2path 0 wind m 446 -904 -204 -904 -204 39 446 -361 z
d2path 1 wind m 230 -592 -95 -592 -95 -50 230 -175 z m 453 -75 -211 -71 -211 -73 453 -77 z
d2combine 0 1 union"),
        ("oblique-exclude", "d2path 0 wind m -263 -22 122 88 122 -446 -263 -446 z m -270 66 263 62 263 64 -270 68 z
d2path 1 wind m -38 26 256 236 256 -194 -38 -194 z
d2combine 0 1 exclude"),
        ("oblique-resume", "d2path 0 wind m 116 21 -365 354 -365 -430 116 -430 z
d2path 1 wind m 300 9 -376 217 -376 -261 300 -261 z m 307 137 -383 141 -383 143 307 139 z
d2combine 0 1 union"),
        ("winding-residual", "d2path 0 wind m 884 -391 -1025 439 -1025 -1551 884 -1551 z m 302 -243 -411 315 -411 -1022 302 -1022 z m 890 101 -1031 101 -1031 102 890 102 z m 890 104 -1031 104 -1031 105 890 105 z
d2outline 0"),
        ("xor-residual", "d2path 0 wind m 105 -67 -225 233 -225 -811 105 -811 z m 395 48 -231 48 -231 49 395 49 z
d2path 1 wind m 389 -113 -205 103 -205 -734 389 -734 z
d2combine 0 1 xor"),
    ] {
        writeln!(s, "case outline-recut-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("shared-tip-cascade-wind-hollow-tess", "d2path 0 wind m 0 0 1 6 7 0 z h 0 0 2 8 6 1 z m 0 0 3 7 8 2 z h 0 0 4 8 7 3 z\nd2tess 0"),
        ("shared-tip-through-wind-solid-tess", "d2path 0 wind m 0 0 -4 7 3 6 z m 0 0 -3 5 4 7 z m 0 0 -2 -7 5 -4 z m 0 0 -8 -1 8 0 z\nd2tess 0"),
        ("shared-tip-cascade-alt-solid-tess", "d2path 0 alt m 0 0 1 6 7 0 z m 0 0 2 8 6 1 z m 0 0 3 7 8 2 z m 0 0 4 8 7 3 z\nd2tess 0"),
        ("shared-tip-through-alt-solid-tess", "d2path 0 alt m 0 0 -4 7 3 6 z m 0 0 -3 5 4 7 z m 0 0 -2 -7 5 -4 z m 0 0 -8 -1 8 0 z\nd2tess 0"),
        ("shared-tip-same-ray-wind-hollow-outline", "d2path 0 wind m 0 0 0 4 5 0 z h 0 0 0 7 6 3 z m 0 0 0 9 6 -2 z h 0 0 0 5 -4 2 z\nd2outline 0"),
        ("shared-tip-fork-alt-flip-outline", "d2path 0 alt m 0 0 -3 7 2 7 z m 0 0 5 3 -1 8 z m 0 0 0 -6 -6 3 z m 0 0 6 3 6 -3 z\nd2outline 0"),
        ("shared-tip-fork-wind-solid-union", "d2path 0 wind m 0 0 -3 7 2 7 z m 0 0 -1 8 5 3 z\nd2path 1 wind m 0 0 0 -6 -6 3 z m 0 0 6 -3 6 3 z\nd2combine 0 1 union"),
        ("shared-tip-cascade-alt-hollow-union", "d2path 0 alt m 0 0 1 6 7 0 z h 0 0 2 8 6 1 z\nd2path 1 alt m 0 0 3 7 8 2 z h 0 0 4 8 7 3 z\nd2combine 0 1 union"),
        ("shared-tip-same-ray-alt-hollow-intersect", "d2path 0 alt m 0 0 0 4 5 0 z h 0 0 0 7 6 3 z\nd2path 1 alt m 0 0 0 9 6 -2 z h 0 0 0 5 -4 2 z\nd2combine 0 1 intersect"),
        ("shared-tip-through-wind-flip-intersect", "d2path 0 wind m 0 0 -4 7 3 6 z m 0 0 4 7 -3 5 z\nd2path 1 wind m 0 0 -2 -7 5 -4 z m 0 0 8 0 -8 -1 z\nd2combine 0 1 intersect"),
        ("shared-tip-through-alt-solid-xor", "d2path 0 alt m 0 0 -4 7 3 6 z m 0 0 -3 5 4 7 z\nd2path 1 alt m 0 0 -2 -7 5 -4 z m 0 0 -8 -1 8 0 z\nd2combine 0 1 xor"),
        ("shared-tip-cascade-wind-hollow-xor", "d2path 0 wind m 0 0 1 6 7 0 z h 0 0 2 8 6 1 z\nd2path 1 wind m 0 0 3 7 8 2 z h 0 0 4 8 7 3 z\nd2combine 0 1 xor"),
        ("shared-tip-fork-wind-hollow-exclude", "d2path 0 wind m 0 0 -3 7 2 7 z h 0 0 -1 8 5 3 z\nd2path 1 wind m 0 0 0 -6 -6 3 z h 0 0 6 -3 6 3 z\nd2combine 0 1 exclude"),
        ("shared-tip-same-ray-alt-solid-exclude", "d2path 0 alt m 0 0 0 4 5 0 z m 0 0 0 7 6 3 z\nd2path 1 alt m 0 0 0 9 6 -2 z m 0 0 0 5 -4 2 z\nd2combine 0 1 exclude"),
        ("shared-tip-merge-005", "d2path 0 wind m 0 -3 1 2 6 -3 z m 0 -3 3 5 10 -1 z\nd2tess 0"),
        ("shared-tip-merge-007", "d2path 0 wind m 0 -3 3 5 10 -1 z m 0 -3 1 2 6 -3 z\nd2tess 0"),
        ("shared-tip-merge-017", "d2path 0 wind m 0 -3 1 2 6 -3 z m 0 -3 3 8 13 -1 z\nd2tess 0"),
        ("shared-tip-merge-019", "d2path 0 wind m 0 -3 3 8 13 -1 z m 0 -3 1 2 6 -3 z\nd2tess 0"),
        ("shared-tip-merge-037", "d2path 0 wind m -13 -3 -12 4 -5 -3 z m -13 -3 -10 8 0 -1 z\nd2tess 0"),
        ("shared-tip-merge-039", "d2path 0 wind m -13 -3 -10 8 0 -1 z m -13 -3 -12 4 -5 -3 z\nd2tess 0"),
        ("shared-tip-merge-085", "d2path 0 wind m 23 4 18 10 27 9 z m 23 4 19 8 28 10 z m 23 4 18 -1 30 0 z\nd2tess 0"),
        ("shared-tip-merge-101", "d2path 0 wind m 23 4 18 13 27 12 z m 23 4 19 11 28 13 z m 23 4 18 -4 30 -3 z\nd2tess 0"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("merge-reflected-negative", "d2path 0 wind m -23 -64 -18 -58 -27 -59 z m -23 -64 -19 -60 -28 -58 z m -23 -64 -18 -69 -30 -68 z\nd2tess 0"),
        ("merge-reflected-positive", "d2path 0 wind m 23 -64 28 -58 19 -59 z m 23 -64 27 -60 18 -58 z m 23 -64 28 -69 16 -68 z\nd2tess 0"),
        ("merge-reflected-tall", "d2path 0 wind m -23 -64 -18 -55 -27 -56 z m -23 -64 -19 -57 -28 -55 z m -23 -64 -18 -72 -30 -71 z\nd2tess 0"),
        ("merge-reflected-short", "d2path 0 wind m 23 4 28 10 19 9 z m 23 4 27 8 18 10 z m 23 4 28 -1 16 0 z\nd2tess 0"),
        ("merge-reflected-medium", "d2path 0 wind m 23 4 28 13 19 12 z m 23 4 27 11 18 13 z m 23 4 28 -4 16 -3 z\nd2tess 0"),
        ("exchange-translated-low", "d2path 0 wind m 64 -64 59 -55 68 -56 z m 64 -64 60 -57 69 -55 z m 64 -64 59 -72 71 -71 z\nd2tess 0"),
        ("exchange-translated-high", "d2path 0 wind m 64 23 59 32 68 31 z m 64 23 60 30 69 32 z m 64 23 59 15 71 16 z\nd2tess 0"),
        ("exchange-translated-middle", "d2path 0 wind m 64 -23 59 -14 68 -15 z m 64 -23 60 -16 69 -14 z m 64 -23 59 -31 71 -30 z\nd2tess 0"),
        ("exchange-rotated-negative", "d2path 0 wind m 37 -21 32 -14 41 -15 z m 37 -21 33 -16 42 -14 z m 37 -21 36 -26 43 -22 z\nd2tess 0"),
        ("exchange-rotated-negative-reordered", "d2path 0 wind m 37 -21 36 -26 43 -22 z m 37 -21 33 -16 42 -14 z m 37 -21 32 -14 41 -15 z\nd2tess 0"),
        ("exchange-rotated-positive", "d2path 0 wind m 65 45 60 52 69 51 z m 65 45 61 50 70 52 z m 65 45 64 40 71 44 z\nd2tess 0"),
        ("exchange-rotated-positive-reordered", "d2path 0 wind m 65 45 64 40 71 44 z m 65 45 61 50 70 52 z m 65 45 60 52 69 51 z\nd2tess 0"),
    ] {
        writeln!(s, "case tess-span-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("combine-split-fold-shallow-100-union", "d2ell 0 0 0 5 3\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2combine 1 1 union 3.43597e+10"),
        ("combine-split-fold-shallow-101-intersect", "d2ell 0 0 0 5 3\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2combine 1 1 intersect 3.43597e+10"),
        ("combine-split-fold-shallow-208-union", "d2ell 0 0 0 4 4\nd2xf 1 0 4398046511104 -2199023255552 -2199023255552 1099511627776 0 0\nd2combine 1 1 union 2.74878e+11"),
        ("combine-split-fold-shallow-209-intersect", "d2ell 0 0 0 4 4\nd2xf 1 0 4398046511104 -2199023255552 -2199023255552 1099511627776 0 0\nd2combine 1 1 intersect 2.74878e+11"),
        ("combine-split-fold-shallow-000-union", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2combine 1 1 union 2.74878e+11"),
        ("combine-split-fold-shallow-001-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2combine 1 1 intersect 2.74878e+11"),
        ("combine-split-fold-rescaled-092-union", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 1 union 446676598784"),
        ("combine-split-fold-rescaled-093-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 1 intersect 446676598784"),
        ("combine-split-fold-rescaled-098-union", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 1 union 549755813888"),
        ("combine-split-fold-rescaled-099-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 1 intersect 549755813888"),
        ("combine-split-fold-rescaled-104-union", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 1 union 652835028992"),
        ("combine-split-fold-rescaled-105-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 1 intersect 652835028992"),
        ("combine-split-fold-rescaled-074-union", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 4398046511104 1099511627776 2199023255552 0 0\nd2combine 1 1 union 111669149696"),
        ("combine-split-fold-rescaled-075-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 4398046511104 1099511627776 2199023255552 0 0\nd2combine 1 1 intersect 111669149696"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("combine-centered-crossing-holdout-008-union", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2combine 1 1 union 2.74878e+11"),
        ("combine-centered-crossing-holdout-008-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2combine 1 1 intersect 2.74878e+11"),
        ("combine-centered-crossing-holdout-218-union", "d2ell 0 0 0 4 4\nd2xf 1 0 4398046511104 -2199023255552 -2199023255552 1099511627776 0 274877906944\nd2combine 1 1 union 1.37439e+11"),
        ("combine-centered-crossing-holdout-218-intersect", "d2ell 0 0 0 4 4\nd2xf 1 0 4398046511104 -2199023255552 -2199023255552 1099511627776 0 274877906944\nd2combine 1 1 intersect 1.37439e+11"),
        ("combine-centered-crossing-neighbors-000-union", "d2ell 0 0 0 5 3\nd2xf 1 0 2199023255552 -1099511627776 1099511627776 -549755813888 0 -274877906944\nd2combine 1 1 union 13958643712"),
        ("combine-centered-crossing-neighbors-000-intersect", "d2ell 0 0 0 5 3\nd2xf 1 0 2199023255552 -1099511627776 1099511627776 -549755813888 0 -274877906944\nd2combine 1 1 intersect 13958643712"),
        ("combine-centered-crossing-neighbors-106-union", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 274877906944\nd2combine 1 1 union 652835028992"),
        ("combine-centered-crossing-neighbors-106-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 274877906944\nd2combine 1 1 intersect 652835028992"),
        ("combine-centered-crossing-held-000-union", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -8796093022208 824633720832 -3298534883328 137438953472 -274877906944\nd2combine 1 1 union 137438953472"),
        ("combine-centered-crossing-held-000-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -8796093022208 824633720832 -3298534883328 137438953472 -274877906944\nd2combine 1 1 intersect 137438953472"),
        ("combine-centered-crossing-held-224-union", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 4398046511104 3298534883328 1649267441664 137438953472 -274877906944\nd2combine 1 1 union 549755813888"),
        ("combine-centered-crossing-held-224-intersect", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 4398046511104 3298534883328 1649267441664 137438953472 -274877906944\nd2combine 1 1 intersect 549755813888"),
        ("combine-centered-crossing-holdout-008-self", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2combine 1 1 union 2.74878e+11"),
        ("combine-centered-crossing-holdout-008-distinct", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2ell 2 0 0 3 5\nd2xf 3 2 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2combine 1 3 union 2.74878e+11"),
        ("combine-centered-crossing-holdout-008-swapped", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2ell 2 0 0 3 5\nd2xf 3 2 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2combine 3 1 union 2.74878e+11"),
        ("combine-centered-crossing-neighbors-006-self", "d2ell 0 0 0 5 3\nd2xf 1 0 2199023255552 -1099511627776 1099511627776 -549755813888 0 -274877906944\nd2combine 1 1 union 17179869184"),
        ("combine-centered-crossing-neighbors-006-distinct", "d2ell 0 0 0 5 3\nd2xf 1 0 2199023255552 -1099511627776 1099511627776 -549755813888 0 -274877906944\nd2ell 2 0 0 5 3\nd2xf 3 2 2199023255552 -1099511627776 1099511627776 -549755813888 0 -274877906944\nd2combine 1 3 union 17179869184"),
        ("combine-centered-crossing-neighbors-006-swapped", "d2ell 0 0 0 5 3\nd2xf 1 0 2199023255552 -1099511627776 1099511627776 -549755813888 0 -274877906944\nd2ell 2 0 0 5 3\nd2xf 3 2 2199023255552 -1099511627776 1099511627776 -549755813888 0 -274877906944\nd2combine 3 1 union 17179869184"),
        ("combine-centered-crossing-holdout-000-self", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2combine 1 1 union 2.74878e+11"),
        ("combine-centered-crossing-holdout-000-distinct", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2ell 2 0 0 3 5\nd2xf 3 2 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2combine 1 3 union 2.74878e+11"),
        ("combine-centered-crossing-holdout-000-swapped", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2ell 2 0 0 3 5\nd2xf 3 2 4398046511104 -2199023255552 2199023255552 -1099511627776 0 0\nd2combine 3 1 union 2.74878e+11"),
        ("combine-centered-crossing-neighbors-104-self", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 1 union 652835028992"),
        ("combine-centered-crossing-neighbors-104-distinct", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2ell 2 0 0 3 5\nd2xf 3 2 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 1 3 union 652835028992"),
        ("combine-centered-crossing-neighbors-104-swapped", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2ell 2 0 0 3 5\nd2xf 3 2 8796093022208 17592186044416 4398046511104 8796093022208 0 0\nd2combine 3 1 union 652835028992"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("combine-split-clipped-holdout-022-union", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 -2199023255552 1099511627776 0 0\nd2combine 1 1 union 1.71799e+10"),
        ("combine-split-clipped-holdout-022-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 -2199023255552 1099511627776 0 0\nd2combine 1 1 intersect 1.71799e+10"),
        ("combine-split-clipped-neighbors-038-union", "d2ell 0 0 0 4 4\nd2xf 1 0 2199023255552 -1099511627776 -1099511627776 549755813888 0 0\nd2combine 1 1 union 111669149696"),
        ("combine-split-clipped-neighbors-038-intersect", "d2ell 0 0 0 4 4\nd2xf 1 0 2199023255552 -1099511627776 -1099511627776 549755813888 0 0\nd2combine 1 1 intersect 111669149696"),
        ("combine-split-clipped-held-002-union", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -8796093022208 824633720832 -3298534883328 137438953472 -274877906944\nd2combine 1 1 union 22906492245.333332"),
        ("combine-split-clipped-held-002-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -8796093022208 824633720832 -3298534883328 137438953472 -274877906944\nd2combine 1 1 intersect 22906492245.333332"),
        ("combine-split-clipped-held-050-union", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 4398046511104 824633720832 1649267441664 137438953472 -274877906944\nd2combine 1 1 union 22906492245.333332"),
        ("combine-split-clipped-held-050-intersect", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 4398046511104 824633720832 1649267441664 137438953472 -274877906944\nd2combine 1 1 intersect 22906492245.333332"),
        ("combine-split-clipped-held-242-union", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 17592186044416 3298534883328 6597069766656 137438953472 -274877906944\nd2combine 1 1 union 91625968981.333328"),
        ("combine-split-clipped-held-242-intersect", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 17592186044416 3298534883328 6597069766656 137438953472 -274877906944\nd2combine 1 1 intersect 91625968981.333328"),
        ("combine-split-clipped-independent-028-union", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 4398046511104 -4398046511104 -1099511627776 0 0\nd2combine 1 1 union 122167958641.77777"),
        ("combine-split-clipped-independent-028-intersect", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 4398046511104 -4398046511104 -1099511627776 0 0\nd2combine 1 1 intersect 122167958641.77777"),
        ("combine-split-clipped-independent-085-union", "d2ell 0 0 0 4 4\nd2xf 1 0 17592186044416 -52776558133248 -13194139533312 39582418599936 137438953472 -549755813888\nd2combine 1 1 union 925904528653.47363"),
        ("combine-split-clipped-independent-085-intersect", "d2ell 0 0 0 4 4\nd2xf 1 0 17592186044416 -52776558133248 -13194139533312 39582418599936 137438953472 -549755813888\nd2combine 1 1 intersect 925904528653.47363"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("combine-split-alternating-fold-two-cubic-union", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -1099511627776\nd2combine 1 1 union 549755813888"),
        ("combine-split-alternating-fold-two-cubic-union-distinct", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -1099511627776\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -1099511627776\nd2combine 1 2 union 549755813888"),
        ("combine-split-alternating-fold-two-cubic-union-swapped", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -1099511627776\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -1099511627776\nd2combine 2 1 union 549755813888"),
        ("combine-split-alternating-fold-two-cubic-intersect", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -1099511627776\nd2combine 1 1 intersect 549755813888"),
        ("combine-split-alternating-fold-three-cubic-union", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -137438953472\nd2combine 1 1 union 549755813888"),
        ("combine-split-alternating-fold-three-cubic-union-distinct", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -137438953472\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -137438953472\nd2combine 1 2 union 549755813888"),
        ("combine-split-alternating-fold-three-cubic-union-swapped", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -137438953472\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -137438953472\nd2combine 2 1 union 549755813888"),
        ("combine-split-alternating-fold-three-cubic-intersect", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -137438953472\nd2combine 1 1 intersect 549755813888"),
        ("combine-split-alternating-fold-two-line-union", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -137438953472\nd2combine 1 1 union 549755813888"),
        ("combine-split-alternating-fold-two-line-union-distinct", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -137438953472\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -137438953472\nd2combine 1 2 union 549755813888"),
        ("combine-split-alternating-fold-two-line-union-swapped", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -137438953472\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -137438953472\nd2combine 2 1 union 549755813888"),
        ("combine-split-alternating-fold-two-line-intersect", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -137438953472\nd2combine 1 1 intersect 549755813888"),
        ("combine-split-alternating-fold-three-line-union", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 0\nd2combine 1 1 union 549755813888"),
        ("combine-split-alternating-fold-three-line-union-distinct", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 0\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 0\nd2combine 1 2 union 549755813888"),
        ("combine-split-alternating-fold-three-line-union-swapped", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 0\nd2xf 2 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 0\nd2combine 2 1 union 549755813888"),
        ("combine-split-alternating-fold-three-line-intersect", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 0\nd2combine 1 1 intersect 549755813888"),
        ("combine-split-alternating-fold-translated-two-line", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 1073741824 -95563022336\nd2combine 1 1 union 244335917283.55554"),
        ("combine-split-alternating-fold-translated-three-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 929860419584 -384399572992\nd2combine 1 1 union 586406201480.53333"),
        ("combine-split-alternating-fold-translated-three-line", "d2ell 0 0 0 15 12\nd2xf 1 0 8796093022208 -549755813888 -6597069766656 412316860416 253403070464 427349245952\nd2combine 1 1 union 549755813888"),
        ("combine-split-alternating-fold-translated-two-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 639950127104 311385128960\nd2combine 1 1 union 586406201480.53333"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("outline-split-fold-translation-1-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -274877906944 -1099511627776\nd2outline 1 549755813888"),
        ("outline-split-fold-translation-1-line", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -1099511627776\nd2outline 1 549755813888"),
        ("outline-split-fold-translation-2-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -137438953472\nd2outline 1 549755813888"),
        ("outline-split-fold-translation-2-line", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -1099511627776\nd2outline 1 549755813888"),
        ("outline-split-fold-translation-3-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -1099511627776 -137438953472\nd2outline 1 549755813888"),
        ("outline-split-fold-translation-3-line", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -274877906944 0\nd2outline 1 549755813888"),
        ("outline-split-fold-independent-1-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -365072220160 79456894976\nd2outline 1 586406201480.53333"),
        ("outline-split-fold-independent-1-line", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 -56908316672 -356482285568\nd2outline 1 258708618300.23529"),
        ("outline-split-fold-independent-2-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 -230854492160 -317827579904\nd2outline 1 244335917283.55554"),
        ("outline-split-fold-independent-2-line", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 1073741824 -95563022336\nd2outline 1 244335917283.55554"),
        ("outline-split-fold-independent-3-cubic", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -4398046511104 -13194139533312 3298534883328 1898375544832 -846108557312\nd2outline 1 1099511627776"),
        ("outline-split-fold-independent-3-line", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 929860419584 -384399572992\nd2outline 1 586406201480.53333"),
        ("outline-split-fold-independent-4-line", "d2ell 0 0 0 10 8\nd2xf 1 0 1099511627776 -549755813888 -824633720832 412316860416 128312147968 106568876032\nd2outline 1 91625968981.333328"),
        ("outline-split-fold-independent-5-line", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -4398046511104 -15393162788864 3848290697216 -652835028992 2091649073152\nd2outline 1 1466015503701.3333"),
        ("outline-split-fold-independent-6-line", "d2ell 0 0 0 10 8\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 242665652224 49392123904\nd2outline 1 293203100740.26666"),
        ("outline-split-fold-independent-7-line", "d2ell 0 0 0 15 12\nd2xf 1 0 1099511627776 -274877906944 -824633720832 206158430208 -118111600640 87241523200\nd2outline 1 73300775185.066666"),
        ("outline-split-fold-independent-8-line", "d2ell 0 0 0 15 12\nd2xf 1 0 1099511627776 -549755813888 -687194767360 343597383680 -130191196160 -50465865728\nd2outline 1 64677154575.058823"),
        ("outline-split-fold-independent-12-line", "d2ell 0 0 0 10 8\nd2xf 1 0 8796093022208 -8796093022208 -6597069766656 6597069766656 -652835028992 -858993459200\nd2outline 1 549755813888"),
        ("outline-centered-crossing-grid-281", "d2ell 0 0 0 15 12\nd2xf 1 0 17592186044416 -1099511627776 -13194139533312 824633720832 777389080576 622770257920\nd2outline 1 1034834473200.9412"),
        ("outline-centered-crossing-grid-513", "d2ell 0 0 0 15 12\nd2xf 1 0 1099511627776 -274877906944 -687194767360 171798691840 -122943438848 -79456894976\nd2outline 1 68719476736"),
        ("outline-centered-crossing-grid-519", "d2ell 0 0 0 15 12\nd2xf 1 0 1099511627776 -274877906944 -962072674304 240518168576 -84288733184 96905199616\nd2outline 1 68719476736"),
        ("outline-centered-crossing-held-000", "d2ell 0 0 0 9 11\nd2xf 1 0 67108864 8388608 -58720256 -7340032 -26214400 -20971520\nd2outline 1 1198372.5714285714"),
        ("outline-centered-crossing-held-123", "d2ell 0 0.25 0.25 2 6\nd2xf 1 0 67108864 536870912 41943040 335544320 -28311552 15728640\nd2outline 1 3195660.1904761903"),
        ("outline-centered-crossing-held-270", "d2ell 0 0.5 -1.25 3 5\nd2xf 1 0 549755813888 -4398046511104 -274877906944 2199023255552 17179869184 -257698037760\nd2outline 1 13408678387.512196"),
        ("outline-centered-crossing-held-389", "d2ell 0 0 0 8 7\nd2xf 1 0 17592186044416 140737488355328 3298534883328 26388279066624 1924145348608 5772436045824\nd2outline 1 314146179364.57141"),
        ("outline-centered-crossing-held-541", "d2ell 0 -2 1.125 8 7\nd2xf 1 0 35184372088832 -70368744177664 -10995116277760 21990232555520 -3298534883328 -9895604649984\nd2outline 1 2345624805922.1333"),
        ("outline-centered-crossing-held-668", "d2ell 0 0 0 9 11\nd2xf 1 0 34359738368 4294967296 12884901888 1610612736 -15569256448 -16642998272\nd2outline 1 613566756.57142854"),
        ("outline-split-fold-held-170", "d2ell 0 0 0 8 7\nd2xf 1 0 2199023255552 -1099511627776 -1099511627776 549755813888 -893353197568 -1065151889408\nd2outline 1 53634713550.048782"),
        ("outline-split-fold-held-589", "d2ell 0 -2 1.125 9 11\nd2xf 1 0 2199023255552 -17592186044416 1649267441664 -13194139533312 343597383680 0\nd2outline 1 146601550370.13333"),
        ("outline-split-fold-held-671", "d2ell 0 0.5 -1.25 8 7\nd2xf 1 0 549755813888 -1099511627776 206158430208 -412316860416 -68719476736 34359738368\nd2outline 1 26178848280.380951"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("gradient-geometry-aa-one-color-radial", "d2target 6 6\nd2clear 21 61 93 201\nd2aa per\nd2rect 0 1.25 0.75 5.5 5.25\nd2gradg 0 rad 22 mirror 3 2.5 0.5 -0.25 2 2.75 2 0 0 253 0 255 1 0 253 0 255\nd2read"),
        ("gradient-geometry-aa-one-color-solid", "d2target 6 6\nd2clear 21 61 93 201\nd2aa per\nd2rect 0 1.25 0.75 5.5 5.25\nd2fillg 0 0 253 0 255\nd2read"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("combine-centered-original-crossing-mixed205-holdout-012", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2combine 1 1 union 3.43597e+10"),
        ("combine-centered-original-crossing-mixed205-holdout-013", "d2ell 0 0 0 3 5\nd2xf 1 0 4398046511104 -2199023255552 2199023255552 -1099511627776 0 274877906944\nd2combine 1 1 intersect 3.43597e+10"),
        ("combine-centered-original-crossing-split-fold-hollow-054", "d2ell 0 0 0 4 4\nd2xf 1 0 8796093022208 -4398046511104 -4398046511104 2199023255552 0 -274877906944\nd2combine 1 1 union 446676598784"),
        ("combine-centered-original-crossing-split-fold-hollow-055", "d2ell 0 0 0 4 4\nd2xf 1 0 8796093022208 -4398046511104 -4398046511104 2199023255552 0 -274877906944\nd2combine 1 1 intersect 446676598784"),
        ("combine-centered-original-crossing-centered206-held-006", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -8796093022208 824633720832 -3298534883328 -549755813888 137438953472\nd2combine 1 1 union 22906492245.333332"),
        ("combine-centered-original-crossing-centered206-held-007", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -8796093022208 824633720832 -3298534883328 -549755813888 137438953472\nd2combine 1 1 intersect 22906492245.333332"),
        ("combine-centered-original-crossing-d2d-split207-003-union", "d2ell 0 0 0 4 4\nd2xf 1 0 1099511627776 824633720832 -549755813888 -412316860416 0 0\nd2combine 1 1 union 22906492245.333332"),
        ("combine-centered-original-crossing-d2d-split207-003-intersect", "d2ell 0 0 0 4 4\nd2xf 1 0 1099511627776 824633720832 -549755813888 -412316860416 0 0\nd2combine 1 1 intersect 22906492245.333332"),
        ("combine-centered-original-crossing-independent-001", "d2ell 0 0 0 7 3\nd2xf 1 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2combine 1 1 union 181362742725.93814"),
        ("combine-centered-original-crossing-independent-124", "d2ell 0 0.5 -1.25 4 4\nd2xf 1 0 137438953472 1099511627776 85899345920 687194767360 -6442450944 -64424509440\nd2combine 1 1 union 8589934592"),
        ("combine-centered-original-crossing-independent-260", "d2ell 0 0 0 3 5\nd2xf 1 0 137438953472 -1099511627776 -120259084288 962072674304 51539607552 -53687091200\nd2combine 1 1 union 1416896427.5463917"),
        ("combine-centered-original-crossing-independent-369", "d2ell 0 0.5 -1.25 9 11\nd2xf 1 0 67108864 536870912 25165824 201326592 -15728640 10485760\nd2combine 1 1 union 3195660.1904761903"),
        ("combine-centered-original-crossing-independent-460", "d2ell 0 0.5 -1.25 9 11\nd2xf 1 0 2199023255552 274877906944 -1924145348608 -240518168576 412316860416 824633720832\nd2combine 1 1 union 137438953472"),
        ("combine-centered-original-crossing-independent-563", "d2ell 0 0.25 0.25 5 4\nd2xf 1 0 34359738368 274877906944 25769803776 206158430208 12884901888 2684354560\nd2combine 1 1 union 5726623061.333333"),
        ("combine-centered-original-crossing-peer-001-union-distinct", "d2ell 0 0 0 7 3\nd2xf 1 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2xf 2 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2combine 1 2 union 181362742725.93814"),
        ("combine-centered-original-crossing-peer-001-union-swapped", "d2ell 0 0 0 7 3\nd2xf 1 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2xf 2 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2combine 2 1 union 181362742725.93814"),
        ("combine-centered-original-crossing-peer-001-intersect-distinct", "d2ell 0 0 0 7 3\nd2xf 1 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2xf 2 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2combine 1 2 intersect 181362742725.93814"),
        ("combine-centered-original-crossing-peer-001-intersect-swapped", "d2ell 0 0 0 7 3\nd2xf 1 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2xf 2 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2combine 2 1 intersect 181362742725.93814"),
        ("combine-centered-original-crossing-peer-001-xor", "d2ell 0 0 0 7 3\nd2xf 1 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2xf 2 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2combine 1 2 xor 181362742725.93814"),
        ("combine-centered-original-crossing-peer-001-exclude", "d2ell 0 0 0 7 3\nd2xf 1 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2xf 2 0 17592186044416 6597069766656 -10995116277760 -4123168604160 -3573412790272 1649267441664\nd2combine 1 2 exclude 181362742725.93814"),
        ("combine-centered-original-crossing-grid-centered206-held-030", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -549755813888 -1649267441664 412316860416 -549755813888 137438953472\nd2combine 1 1 union 22906492245.333332"),
        ("combine-centered-original-crossing-grid-centered206-held-031", "d2ell 0 0 0 3 5\nd2xf 1 0 2199023255552 -549755813888 -1649267441664 412316860416 -549755813888 137438953472\nd2combine 1 1 intersect 22906492245.333332"),
        ("combine-centered-original-crossing-grid-centered206-held-092", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 137438953472\nd2combine 1 1 union 549755813888"),
        ("combine-centered-original-crossing-grid-centered206-held-093", "d2ell 0 0 0 3 5\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 137438953472\nd2combine 1 1 intersect 549755813888"),
        ("combine-centered-original-crossing-grid-fold208-holdout-281", "d2ell 0 0 0 15 12\nd2xf 1 0 17592186044416 -1099511627776 -13194139533312 824633720832 777389080576 622770257920\nd2combine 1 1 union 1034834473200.9412"),
        ("combine-centered-original-crossing-grid-fold208-holdout-513", "d2ell 0 0 0 15 12\nd2xf 1 0 1099511627776 -274877906944 -687194767360 171798691840 -122943438848 -79456894976\nd2combine 1 1 union 68719476736"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("combine-split-paired-fold-translated-0-06", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 -142807662592 -169651208192\nd2combine 1 1 union 258708618300.23529"),
        ("combine-split-paired-fold-translated-0-13", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 205084688384 -152471339008\nd2combine 1 1 union 258708618300.23529"),
        ("combine-split-paired-fold-translated-1-19", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -1099511627776 -6597069766656 824633720832 -216895848448 906238099456\nd2combine 1 1 union 517417236600.47058"),
        ("combine-split-paired-fold-translated-1-21", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -1099511627776 -6597069766656 824633720832 -79456894976 648540061696\nd2combine 1 1 union 517417236600.47058"),
        ("combine-split-paired-fold-translated-3-07", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 -605590388736 683973541888\nd2combine 1 1 union 258708618300.23529"),
        ("combine-split-paired-fold-translated-3-10", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 -433791696896 344671125504\nd2combine 1 1 union 258708618300.23529"),
        ("combine-split-paired-fold-translated-4-04", "d2ell 0 0 0 5 4\nd2xf 1 0 4398046511104 -1099511627776 -3298534883328 824633720832 388694540288 -42949672960\nd2combine 1 1 union 274877906944"),
        ("combine-split-paired-fold-translated-5-07", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -2199023255552 -13194139533312 1649267441664 -1052266987520 -2869038153728\nd2combine 1 1 union 879609302220.80005"),
        ("combine-split-paired-fold-translated-5-08", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -2199023255552 -13194139533312 1649267441664 -1215475744768 -2697239461888\nd2combine 1 1 union 879609302220.80005"),
        ("combine-split-paired-fold-translated-6-13", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -8796093022208 -10995116277760 5497558138880 -1232655613952 317827579904\nd2combine 1 1 union 1466015503701.3333"),
        ("combine-split-paired-fold-translated-6-17", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -8796093022208 -10995116277760 5497558138880 -1146756268032 1975684956160\nd2combine 1 1 union 1466015503701.3333"),
        ("combine-split-paired-fold-split208-validation-088", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -4398046511104 -10995116277760 2748779069440 197568495616 816043786240\nd2combine 1 1 union 1172812402961.0667"),
        ("combine-split-paired-fold-split208-fold-grid-069", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -4398046511104 -10995116277760 2748779069440 1786706395136 -1511828488192\nd2combine 1 1 union 977343669134.22217"),
        ("combine-split-paired-fold-split211-fold-validation-0875", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -4398046511104 -12094627905536 3023656976384 -42949672960 -1168231104512\nd2combine 1 1 union 977343669134.22217"),
        ("combine-split-paired-fold-multiple-filled-300", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -4398046511104 -10995116277760 2748779069440 -1967095021568 -266287972352\nd2combine 1 1 union 1172812402961.0667"),
        ("combine-split-paired-fold-multiple-filled-101", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -4398046511104 -10995116277760 2748779069440 -1855425871872 927712935936\nd2combine 1 1 union 1466015503701.3333"),
        ("combine-split-paired-fold-uniform-retains-cubic-01", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -8796093022208 -10995116277760 5497558138880 -2658584756224 1511828488192\nd2combine 1 1 union 1466015503701.3333"),
        ("combine-split-paired-fold-uniform-retains-cubic-29", "d2ell 0 0 0 5 4\nd2xf 1 0 17592186044416 -8796093022208 -10995116277760 5497558138880 3917010173952 -343597383680\nd2combine 1 1 union 1466015503701.3333"),
        ("combine-split-paired-fold-single-continuation-forward", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 -549755813888 -1099511627776\nd2combine 1 1 union 549755813888"),
        ("combine-split-paired-fold-single-continuation-reverse", "d2ell 0 0 0 5 4\nd2xf 1 0 8796093022208 -2199023255552 -6597069766656 1649267441664 412316860416 -1099511627776\nd2combine 1 1 union 549755813888"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, path) in [
        ("x-zero", "m 1.11758708954e-08 3.5625 2.4375 10.125 -2.25 -2.5 z"),
        ("x-above-tie", "m 2.23517417908e-08 3.5625 2.4375 10.125 -2.25 -2.5 z"),
        ("y-zero", "m 2.8125 2.32830643654e-09 5.5625 7 9.75 14.125 z"),
        ("x-eighth", "m 0.125000014901 7.375 1.3125 0.375 11.125 6.4375 z"),
        ("y-eighth", "m 2.0625 0.125000018626 8.3125 -4 0.25 14 z"),
    ] {
        writeln!(s, "case aa28-vertex-{name}
d2target 16 16
d2clear 29 149 73 155
d2path 0 alt {path}
d2fillg 0 251 96 31 173
d2read
end");
    }
    for x in ["0.5", "2.5"] {
        writeln!(s, "case aa28-vertex-stroke-{x}
d2target 16 12
d2clear 29 149 73 155
d2path 0 alt m 0 2.5 c -1 5 -3.5 3.5 10.5 11 0 7.5 z
d2xform 1 0 0 1 {x} 0.25
d2drawg 0 1 251 96 31 173
d2read
end");
    }
    for (name, commands) in [
        ("round-reversal-aa", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 5.25 11 5.25 5 5.25 o\nd2xform 1 0 0 1 0 0\nd2drawgstyle 0 2.5 227 31 67 211 2 2 2 2 10 0 0\nd2read"),
        ("round-reversal-aliased", "d2target 16 12\nd2aa aliased\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 5.25 11 5.25 5 5.25 o\nd2xform 0 1 -1 0 14 0\nd2drawgstyle 0 2.5 227 31 67 211 2 2 2 2 10 0 0\nd2read"),
        ("mixed-caps", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 3.25 11 8.25 o\nd2xform 1 .25 -.25 1 1 -1\nd2drawgstyle 0 2.5 227 31 67 211 1 3 0 1 10 0 0\nd2read"),
        ("miter-limit", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 9.25 8.5 2.25 7.25 10.25 o\nd2xform 1 0 0 1 0 0\nd2drawgstyle 0 2.5 227 31 67 211 0 0 0 0 1.125 0 0\nd2read"),
        ("miter-bevel", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 9.25 8.5 2.25 7.25 10.25 o\nd2xform 1 0 0 1 0 0\nd2drawgstyle 0 2.5 227 31 67 211 0 0 0 3 1.125 0 0\nd2read"),
        ("predefined-dash", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 9.25 6.5 2.25 12 8.25 o\nd2xform 1 .25 -.25 1 1 -1\nd2drawgstyle 0 2.5 227 31 67 211 1 2 2 2 10 1 0.5\nd2read"),
        ("dotted-curve", "d2target 16 12\nd2aa aliased\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 3.25 c 10.5 1.5 1.5 10.5 11 8.25 o\nd2xform 1 0 0 1 0 0\nd2drawgstyle 0 2.5 227 31 67 211 0 0 2 2 10 2 0.25\nd2read"),
        ("custom-dash", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2rrect 0 2.5 3.25 11 8.25 2.25 1.25\nd2xform 1 .25 -.25 1 1 -1\nd2drawgstyle 0 2.5 227 31 67 211 2 1 1 3 1.5 5 -0.75 dashes 1 2 0.5 1.5\nd2read"),
        ("round-rectangle", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2rect 0 2.5 3.25 11 8.25\nd2xform 1 .25 -.25 1 1 -1\nd2drawgstyle 0 0.75 227 31 67 211 2 2 2 2 10 0 0\nd2read"),
        ("beveled-rectangle", "d2target 16 12\nd2aa aliased\nd2clear 21 61 93 201\nd2rect 0 2.5 3.25 11 8.25\nd2xform 1 .25 -.25 1 1 -1\nd2drawgstyle 0 0.75 227 31 67 211 1 3 0 1 10 0 0\nd2read"),
        ("wide-round-circle", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2ell 0 7 6 3.125 3.125\nd2xform 1.25 0 0 .75 0 1\nd2drawgstyle 0 2.5 227 31 67 211 2 2 2 2 10 0 0\nd2read"),
        ("dashed-circle", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2ell 0 7 6 3.125 3.125\nd2xform 1.25 0 0 .75 0 1\nd2drawgstyle 0 2.5 227 31 67 211 1 2 2 2 10 1 0.5\nd2read"),
        ("hollow-figure", "d2target 16 12\nd2aa per\nd2clear 21 61 93 201\nd2path 0 wind h 2.5 3.25 11 3.25 10 10.25 z\nd2xform 1 0 0 1 0 0\nd2drawgstyle 0 2.5 227 31 67 211 2 2 2 2 10 0 0\nd2read"),
        ("invalid-style", "d2target 16 12\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 9.25 6.5 2.25 12 8.25 o\nd2drawgstyle 0 2 227 31 67 211 4 0 0 0 10 0 0\nd2read"),
        ("missing-dashes", "d2target 16 12\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 9.25 6.5 2.25 12 8.25 o\nd2drawgstyle 0 2 227 31 67 211 0 0 0 0 10 5 0\nd2read"),
        ("zero-dashes", "d2target 16 12\nd2clear 21 61 93 201\nd2path 0 alt m 2.5 9.25 6.5 2.25 12 8.25 o\nd2drawgstyle 0 2 227 31 67 211 1 2 1 2 10 5 0 dashes 0 0\nd2read"),
        ("no-draw-target", "d2drawgstyle 0 2 227 31 67 211 2 2 2 2 10 0 0\nd2path 0 alt m 2.5 3.25 11 8.25 o\nd2drawgstyle 0 2 227 31 67 211 2 2 2 2 10 0 0"),
        ("invalid-after-fault", "d2target 5 5\nd2path 0 alt m 1 1 4 4 o\nd2unclip\nd2drawgstyle 0 2 227 31 67 211 4 0 0 0 10 0 0\nd2read"),
    ] {
        writeln!(s, "case drawgstyle-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("triangle-cap", "d2path 0 alt m -4.75 -5.75 -7.375 0.875 4.5 -0.375 o\nd2widenstyle 0 3.75 0.125 3 3 0 2 2.25 0 0 1.000001 1 1 .999998 0 0"),
        ("round-cap", "d2path 0 alt m 2.375 -3.625 3.625 -5.125 1.875 -3.5 o\nd2widenstyle 0 2.25 0.125 2 2 0 0 2.25 0 0 1.000001 1 1 .999998 0 0"),
        ("square-cap", "d2path 0 alt m 4.5 -0.5 8 2.75 11.47460938 6.02734375 o\nd2widenstyle 0 0.125 0.03125 3 1 2 2 2.25 0 0 -.3 .3 .8 -.803 2 1"),
        ("curve-to-line-cap", "d2path 0 alt m 1.5 4.25 c -0.25 -0.75 3 7.25 3 7.25 7.5 16.25 o\nd2widenstyle 0 2.625 0.25 0 2 2 1 2.25 0 0 -.3 .3 .8 -.8001 2 1"),
        ("reflected-miter", "d2path 0 alt m -1 -0.75 1.25 -0.5 -5.500000477 -1.249995708 o\nd2widenstyle 0 1.75 0.625 2 0 2 3 2.25 1 0.25 0 1 -1 0 0 0"),
        ("bevel", "d2path 0 alt m 7.5 -1.25 4.0 0.25 3.375 5.125 o\nd2widenstyle 0 2.25 0.125 3 3 0 1 2.25 0 0 1.000001 1 1 .999998 0 0"),
        ("closed-bevel", "d2path 0 alt m -3.75 3.25 -0.75 5.25 8.249999523 11.25000072 z\nd2widenstyle 0 2.625 0.25 2 1 2 1 2.25 0 0 1 1 -.75 -.745 0 0"),
        ("miter-or-bevel", "d2path 0 alt m 6.625 -2.5 -5.75 7.0 4.0 -4.375 o\nd2widenstyle 0 1.125 0.25 2 2 0 3 2.25 0 0 .00097656 0 0 1024 0 0"),
        ("draw", "d2target 16 12\nd2clear 21 61 93 201\nd2aa per\nd2path 0 alt m -1 2.25 c 0.75 2 2.25 3 2.25 5.5 11.99960327 15.25039673 z\nd2xform 1 1 -.75 -.75001 8.0 6.0\nd2drawgstyle 0 2.625 227 31 67 211 2 1 2 0 2.25 0 0\nd2read"),
    ] {
        writeln!(s, "case widen-retained-pen-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("closed-triangle", "d2path 0 alt m -2.25 -3.75 -2 -1 -1.750000656 1.75000006 z\nd2widen 0 0.125 0.25 1e-3 0 0 8 0 0"),
        ("nonsingular-shear", "d2path 0 alt m -3.75 4.5 -2.75 5.25 0.2499985695 7.500001907 z\nd2widen 0 2.625 0.625 1.5 .0625 .3125 .75 2 -1"),
        ("reflected-matrix", "d2path 0 alt m 1 -1 2.75 -3.25 4.75 -0.5 3.812496185 -0.6249713898 -0.8749961853 -1.25002861 z\nd2widenstyle 0 3.5 0.03125 1 1 2 0 1 0 0 -1 0 .2 1 2 -1"),
        ("clamped-limit", "d2path 0 alt m -2.75 2 -1.75 3.5 -2.000091553 3.125061035 -1.687591553 3.593811035 -1.249908447 4.249938965 z\nd2widenstyle 0 6.5 0.125 3 3 2 0 0.5 0 0 .5 0 0 2 0 0"),
        ("open-reversals", "d2path 0 alt m 3 0.5 5 2.25 4.499999583 1.812500477 1.999999583 -0.3749995232 4.249999583 1.593750477 o\nd2widen 0 0.125 0.625 1.5 .0625 .3125 .75 2 -1"),
        ("cubic-and-lines", "d2path 0 alt m -1 -0.75 c 3.5 -2 -0.75 2.25 0 1.25 0.2499389648 1.750030518 z\nd2widen 0 2.625 0.25 0 1 1e-5 0 -2 1"),
        ("dashed-closure", "d2path 0 alt m -2.25 2.75 -2 4.25 -1.750045776 5.750007629 z\nd2widenstyle 0 2.625 0.25 2 2 2 0 2.25 1 0.25 1.5 .0625 .3125 .75 2 -1"),
    ] {
        writeln!(s, "case widen-miter-retained-direction-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("successive-cubics", "d2path 0 alt m 2.5 -6 c 5.75 -2 2.75 5.75 0.75 5.5 c 5.953094482 -1.749975204 4.531219482 -3.499975204 1.75 3.75 o\nd2widenstyle 0 3.5 0.125 0 1 2 1 3.5 0 0 1e-6 0 0 1 0 0"),
        ("line-to-curve", "d2path 0 alt m -1.5 4.5 -1 5 -1.250003815 4.750003815 c 5.5 0 1 1 -1.312503815 4.687503815 -1.312496185 4.687496185 z\nd2widenstyle 0 3.5 0.625 1 3 2 3 10 0 0 1e-5 0 0 8 0 0"),
        ("curve-line-curve", "d2path 0 alt m 1.75 0 c 1.5 4.75 2.75 0.5 2.75 0.5 2.49987793 0.3752441406 c 2.37487793 0.3127441406 0.75 -2.25 2.81262207 0.5310058594 z\nd2widen 0 0.625 0.03125 1e-6 0 0 1 0 0"),
    ] {
        writeln!(s, "case widen-curve-retained-direction-{name}
{commands}
end");
    }
    for (name, path, stroke) in [
        ("compressed-closed", "d2path 0 alt m -5.5 0.25 -3 1.75 -1.124908447 2.874847412 c 0.75 4.75 5.5 6 -7.999908447 -1.250152588 -1.750091553 2.500152588 z", "d2widenstyle 0 6.5 0.03125 3 1 2 2 3.5 3 1.125 1e-3 0 0 8 0 0"),
        ("skewed-closed", "d2path 0 alt m 1 -5 1.5 -1.5 1.375 -2.375 c 2.75 -2.5 4.75 -5.25 1.1875 -3.6875 1.1875 -3.6875 z", "d2widenstyle 0 1.75 0.625 0 0 2 2 0.5 1 -0.75 1 1 -.75 -.75001 0 0"),
        ("two-open-cubics", "d2path 0 alt m 3.5 0.75 c 4.5 1 1.5 -3.25 0.25 -1.25 c 3.875 0.84375 3.625 0.78125 1.5 2 o", "d2widenstyle 0 3.5 0.25 0 0 0 0 10 1 0 1e-6 0 0 1 0 0"),
        ("custom-dashes", "d2path 0 alt m 2.5 -6 c 5.75 -2 2.75 5.75 0.75 5.5 c 5.953094482 -1.749975204 4.531219482 -3.499975204 1.75 3.75 o", "d2widenstyle 0 3.5 0.125 0 1 2 1 3.5 5 -0.75 1e-6 0 0 1 0 0 dashes 0 1.5 2 1.25"),
    ] {
        writeln!(s, "case widen-dash-curve-entry-{name}
{path}
{stroke}
end");
    }
    for (name, commands) in [
        ("repeat-start", "d2path 0 alt m -4.5 -2 -4.5 -2 -3.5 -1 -2.250244141 0.2502441406 -3.437255859 -0.9377441406 z\nd2widenstyle 0 0.625 0.125 3 0 2 0 10 0 0 1e-5 0 0 8 0 0"),
        ("short-start", "d2path 0 alt m 3.375 1.25 3.376 1.25 5.775 2.85 7.125 3.75 8.625 4.75 z\nd2widenstyle 0 2.5 0.625 0 0 0 1 2.25 0 0 0 1 1e-05 0 -2 1"),
        ("source-point-curve", "d2path 0 alt m 3.625 2.75 c 3.625 2.75 3.625 2.75 3.625 2.75 6.1250171661 4.5499761581 7.5312671661 5.5624761581 9.0937671661 6.6874761581 z\nd2widenstyle 0 2.5 0.125 0 0 0 1 1 0 0 1 0 0 1 0 0"),
        ("closed-point-curve", "d2path 0 alt m 1.25 4.0 c 1.25 4.0 1.25 4.0 1.25 4.0 z\nd2widen 0 0.25 0.25 1e-5 0 0 8 0 0"),
        ("end-point-curve", "d2path 0 alt m -3.0 0.25 3.75 -3.0 -4.25 4.25 c -4.25 4.25 -4.25 4.25 -4.25 4.25 z\nd2widen 0 1.75 0.625 0 1 1e-5 0 -2 1"),
        ("large-retained-curve", "d2path 0 alt m -131232 130592 c -131232 130592 -131232 130592 -131232 130592 -131488 130912 -130944 131296 o\nd2widenstyle 0 1.75 0.625 3 1 2 0 2.25 0 0 1 -.0625 2.25 1 .1 -.05"),
        ("large-closed-point-curve", "d2path 0 alt m -263331.0 -363331.375 c -263331.0 -363331.375 -263331.0 -363331.375 -263331.0 -363331.375 z\nd2widenstyle 0 3.5 1.32479035854 2 2 2 0 2.25 0 0 1 1 -.75 -.75001 0 0"),
        ("transformed-curve-within-tolerance", "d2path 0 alt m -63917.0 352642.375 c -63917.0 352642.375 -63917.0 352642.375 -63917.0 352642.375 z\nd2widenstyle 0 3.5 1.44670534134 2 2 2 0 2.25 0 0 1.125 .135 .266 .94375 .125 .0625"),
        ("draw-closed-stroke", "d2target 16 12\nd2aa aliased\nd2clear 19 55 87 201\nd2path 0 alt m 3.125 -2 3.125 -2 3.35625 -0.40390625 3.46875 0.49609375 3.53125 0.99609375 z\nd2xform 1 -0.0625 2.25 1 8.1 5.95\nd2drawgstyle 0 2.5 227 31 67 211 0 0 0 1 3.5 0 0\nd2read"),
        ("dash-point-figure", "d2path 0 alt m 2.625 3.125 2.625 3.125 c 2.625 3.125 2.625 3.125 2.625 3.125 2.625 3.125 z\nd2widenstyle 0 1.75 0.625 2 2 2 3 2.25 1 1.125 1 -.0625 2.25 1 .1 -.05"),
        ("dash-point-internal", "d2path 0 alt m -1.625 2.75 0.5 -4.875 c 0.5 -4.875 0.5 -4.875 0.5 -4.875 2.75 -1.375 z\nd2widenstyle 0 0.125 0.25 1 1 2 0 2.25 2 0 1 -.0625 2.25 1 .1 -.05"),
    ] {
        writeln!(s, "case widen-closed-seam-{name}
{commands}
end");
    }
    opacity_mask_cases(&mut s);
    alpha_bitmap_cases(&mut s);
    bitmap_copy_cases(&mut s);
    bitmap_memory_cases(&mut s);
    bitmap_render_target_cases(&mut s);
    bitmap_dpi_cases(&mut s);
    bitmap_alpha_mode_cases(&mut s);
    compatible_target_cases(&mut s);
    compatible_session_cases(&mut s);
    wic_bitmap_cases(&mut s);
    aligned_opacity_mask_cases(&mut s);
    opacity_mask_fraction_cases(&mut s);
    opacity_mask_dpi_phase_cases(&mut s);
    opacity_mask_dpi_crop_cases(&mut s);
    for (name, command, aa, dpi, transform) in [
        ("ellipse-aliased", "d2drawell 5.25 4.75 3.5 2.75 1.25 255 245 105 255", "aliased", "96 96", "1 0 0 1 0 0"),
        ("ellipse-antialias", "d2drawell 4.75 3.625 3.25 2.125 .5 77 157 223 192", "per", "96 96", "1 0 0 1 0 0"),
        ("ellipse-sheared", "d2drawell 4.75 3.625 3.25 2.125 1.75 77 157 223 192", "per", "96 96", "1.125 .25 -.125 .875 .75 -.5"),
        ("ellipse-quarter-turn", "d2drawell 4.75 3.625 3.25 2.125 1.25 77 157 223 192", "aliased", "144 120", "0 1 -1 0 10 0"),
        ("ellipse-reflected", "d2drawell 5.25 4.75 -3.5 2.75 1.25 77 157 223 192", "per", "96 96", "-1 0 0 1 11 0"),
        ("ellipse-degenerate", "d2drawell 5.25 4.75 0 2.75 1.25 77 157 223 192", "per", "144 96", "1 0 0 1 0 0"),
        ("ellipse-nonfinite", "d2drawell 5.25 4.75 0x7fc00000 2.75 1.25 77 157 223 192", "per", "96 96", "1 0 0 1 0 0"),
        ("ellipse-infinite-width", "d2drawell 5.25 4.75 3.5 2.75 0x7f800000 77 157 223 192", "aliased", "96 96", "1 0 0 1 0 0"),
        ("rounded-aliased", "d2drawrrect .75 1.25 10.25 8.75 3.25 2.5 1 225 75 126 220", "aliased", "96 96", "1 0 0 1 0 0"),
        ("rounded-antialias", "d2drawrrect 1.375 .625 9.6875 7.875 2.1875 4.25 1.25 77 157 223 192", "per", "96 96", "1 0 0 1 0 0"),
        ("rounded-sheared", "d2drawrrect 1.375 .625 9.6875 7.875 2.1875 4.25 .875 77 157 223 192", "per", "96 96", "1 0 .8 1 -1.5 0"),
        ("rounded-scaled", "d2drawrrect 1.375 .625 9.6875 7.875 2.1875 4.25 1.625 77 157 223 192", "aliased", "192 96", ".75 0 0 1.25 1.125 -.875"),
        ("rounded-reversed", "d2drawrrect 10.25 8.75 .75 1.25 3.25 2.5 1 255 245 105 255", "per", "96 96", "1 0 0 1 0 0"),
        ("rounded-zero-radius", "d2drawrrect .75 1.25 10.25 8.75 0 2.5 1.25 77 157 223 192", "per", "96 96", "1 0 0 1 0 0"),
        ("rounded-infinite-radius", "d2drawrrect .75 1.25 10.25 8.75 0x7f800000 2.5 1.25 77 157 223 192", "per", "96 96", "1 0 0 1 0 0"),
        ("rounded-negative-width", "d2drawrrect .75 1.25 10.25 8.75 3.25 2.5 -1 77 157 223 192", "aliased", "96 96", "1 0 0 1 0 0"),
    ] {
        writeln!(s, "case draw-primitive-{name}
d2target 12 11
d2clear 31 73 111 209
d2aa {aa}
d2dpi {dpi}
d2xform {transform}
{command}
d2read
end");
    }
    // Preserve the native inputs that distinguish the strip order and the unaffected cases.
    for (name, size, aa, dpi, transform, path) in [
        ("aliased-alternate-compound", "10 9", "aliased", "96 96",
         "1 0 0 1 0 0", "alt m 1.00826821241e+20 1.60397019346e+30 -8.9701554337e+19 1.51365274698e+30 5.75 3 z m 1.5 1.5 8.25 1.5 8.25 6.25 1.5 6.25 z"),
        ("aliased-winding", "10 9", "aliased", "96 96",
         "1 0 0 1 0 0", "wind m 6.5 6 12.5 4 1.9460976324e+19 -1.34381424655e+36 z"),
        ("per-alternate", "10 9", "per", "96 96",
         "1 0 0 1 0 0", "alt m 2.16764648427e+30 3.32677481116e+18 4.25 -0.25 -1.75 3.31165434055e+18 z"),
        ("aliased-alternate", "10 9", "aliased", "96 96",
         "1 0 0 1 0 0", "alt m -1.37454930188e+30 1.8657171199e+19 1.71024864684e+30 2.77176757885e+19 -1.5 5.5 z"),
        ("per-alternate-compound", "10 9", "per", "96 96",
         "1 0 0 1 0 0", "alt m 1.25 6.75 8.5 6.75 7.125 1.25 z m 6 -2 12 -4 -2.91324633792e+18 1.87708166749e+36 z"),
        ("per-winding", "10 9", "per", "96 96",
         "1 0 0 1 0 0", "wind m 7.75 3.75 1.8582310643e+19 9.65905035381e+19 1.75 5.75 z"),
        ("per-winding-compound", "10 9", "per", "96 96",
         "1 0 0 1 0 0", "wind m 6 3 3.28099878283e+18 3 3.96340470698e+18 -9.46174318527e+19 z m 1.5 1.5 8.25 1.5 8.25 6.25 1.5 6.25 z"),
        ("aliased-three-contours", "10 9", "aliased", "96 96",
         "1 0 0 1 0 0", "wind m 1.25 6.75 8.5 6.75 7.125 1.25 z m 2.65754600551e+18 -3.29227493928e+25 12 6 6 8 z m 1.5 1.5 8.25 1.5 8.25 6.25 1.5 6.25 z"),
        ("per-three-contours", "10 9", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1.25 6.75 8.5 6.75 7.125 1.25 z m -2.19609930419e+30 1.83270278533e+36 1.5 5.75 -4.5 7.75 z m 1.5 1.5 8.25 1.5 8.25 6.25 1.5 6.25 z"),
        ("dpi-y", "12 13", "per", "96 192",
         "1 0 0 1 0 0", "wind m 4 -2.90595528896e+27 -1.56879357169e+19 -2.66267426694e+27 10 1 z"),
        ("shear-dpi", "8 8", "per", "144 120",
         "1 0 .25 1 1.25 .5", "alt m 0.5 1.75 731627.023219 1.75 0.5 8.37924001407e+22 z"),
        ("quarter-turn", "8 8", "per", "96 96",
         "0 1 -1 0 7 5", "alt m 5.25 -0.75 -2.66759577085e+33 -2.54219185142e+16 -4.48093327798e+33 2.22074755692e+16 z"),
        ("quarter-turn-compound", "8 8", "per", "96 96",
         "-1 0 0 -1 4 6", "alt m -3.75 5.5 2.81730515454e+27 -4.40366997986e+33 2.25 3.5 z m 1.5 1.5 8.25 1.5 8.25 6.25 1.5 6.25 z"),
        ("reflected", "8 8", "aliased", "96 192",
         "-1 0 0 -1 4 6", "alt m 1.16701287801e+23 1.27738912713e+23 -1.21807833517e+23 9.03595304568e+22 4.25 -5 z"),
        ("aliased-quarter-turn", "12 13", "aliased", "96 96",
         "0 1 -1 0 7 5", "alt m -3 5 -6.66857176824e+37 2.84469051702e+27 3 3 z m 1.5 1.5 8.25 1.5 8.25 6.25 1.5 6.25 z"),
        ("ordinary", "8 8", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1.25 2.5 7.5 5.25 2.75 7.125 z"),
        ("finite-product", "8 8", "aliased", "96 96",
         "1 0 0 1 0 0", "alt m -1e12 4.25 8 4.25 8 -1e12 z"),
        ("outside-guard", "8 8", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1e33 1e16 2e33 1e16 2e33 2e16 z"),
    ] {
        writeln!(s, "case fill-wide-triangle-{name}
d2target {size}
d2aa {aa}
d2clear 0 0 0 0
d2dpi {dpi}
d2xform {transform}
d2path 0 {path}
d2fillg 0 255 255 255 255
d2read
end");
    }
    // A failed fill must preserve subsequent draws on the same target.
    for (name, aa, dpi, transform, path) in [
        ("per-single", "per", "96 96",
         "1 0 0 1 0 0", "wind m -1e23 -1e19 1e24 1e21 2.25 5.5 z"),
        ("per-first", "per", "96 96",
         "1 0 0 1 0 0", "wind m -1e23 -1e19 1e24 1e21 2.25 5.5 z m 1 1 7 1 7 7 1 7 z"),
        ("per-last", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1 1 7 1 7 7 1 7 z m -1e23 -1e19 1e24 1e21 2.25 5.5 z"),
        ("per-middle", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1 1 7 1 7 7 1 7 z m -1e23 -1e19 1e24 1e21 2.25 5.5 z m 0 3 5 3 2 8 z"),
        ("aliased-alternate", "aliased", "96 96",
         "1 0 0 1 0 0", "alt m 2.25 5.5 -1e24 1e21 1e23 -1e19 z"),
        ("aliased-middle", "aliased", "96 96",
         "1 0 0 1 0 0", "alt m 1 1 7 1 7 7 1 7 z m -1e23 -1e19 1e24 1e21 2.25 5.5 z m 0 3 5 3 2 8 z"),
        ("aliased-anisotropic-dpi", "aliased", "144 120",
         "1 0 0 1 0 0", "alt m -1e23 -1e19 1e24 1e21 2.25 5.5 z"),
        ("per-shear", "per", "96 96",
         "1 0 .25 1 1.25 -.5", "wind m -1e23 -1e19 1e24 1e21 2.25 5.5 z"),
        ("aliased-half-turn", "aliased", "96 96",
         "-1 0 0 -1 7 8", "alt m 1 1 7 1 7 7 1 7 z m 2.25 5.5 -1e24 1e21 1e23 -1e19 z"),
        ("steep-edge", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1 1 7 1 7 7 1 7 z m -1e33 -1e9 1e32 1e7 2.25 5.5 z m 0 3 5 3 2 8 z"),
        ("symmetric-edge", "per", "96 96",
         "1 0 0 1 0 0", "wind m -1e14 -1e26 1e14 1e26 100 3.25 z m 1 1 7 1 7 7 1 7 z"),
        ("different-guard-crossings", "per", "96 96",
         "1 0 0 1 0 0", "wind m 100 3.25 -1e20 1e20 1e20 -1e20 z m 1 1 7 1 7 7 1 7 z"),
        ("control-outside-x", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1 1 7 1 7 7 1 7 z m -1e22 -1e25 1e21 1e18 600000 1.5 z"),
        ("control-ordinary", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1.25 2.5 7.5 5.25 2.75 7.125 z"),
        ("control-finite-products", "aliased", "96 96",
         "1 0 0 1 0 0", "alt m -1e12 -1e12 2e12 1e12 4.5 1.5 z m 1 1 7 1 7 7 1 7 z"),
        ("control-outside-y", "per", "96 96",
         "1 0 0 1 0 0", "wind m 1e33 1e16 2e33 1e16 2e33 2e16 z m 1 1 7 1 7 7 1 7 z"),
    ] {
        writeln!(s, "case fill-triangle-nan-guard-{name}
d2target 8 8
d2aa {aa}
d2clear 0 0 0 0
d2dpi {dpi}
d2xform {transform}
d2path 0 {path}
d2fillg 0 255 255 255 255
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2rect 1 0 0 1 1
d2fillg 1 23 129 197 255
d2read
end");
    }
    // A device-space wide stroke is clipped after widening.
    for (name, size, aa, clear, dpi, transform, geometry, draw, follow) in [
        ("ellipse-per", "10 9", "per", "0 0 0 0", "96 96", "1 0 0 1 0 0",
         "", "d2drawell 5.25 4.75 3.5 2.75 0x57800000 255 255 255 255", false),
        ("ellipse-aliased", "10 9", "aliased", "0 0 0 0", "96 96", "1 0 0 1 0 0",
         "", "d2drawell 5.25 4.75 3.5 2.75 0x57800000 255 255 255 255", false),
        ("rounded-per", "10 9", "per", "0 0 0 0", "96 96", "1 0 0 1 0 0",
         "", "d2drawrrect .75 1.25 10.25 8.75 3.25 2.5 0x57800000 255 255 255 255", false),
        ("rounded-aliased", "10 9", "aliased", "0 0 0 0", "96 96", "1 0 0 1 0 0",
         "", "d2drawrrect .75 1.25 10.25 8.75 3.25 2.5 0x57800000 255 255 255 255", false),
        ("control-ordinary", "10 9", "per", "0 0 0 0", "96 96", "1 0 0 1 0 0",
         "", "d2drawell 5.25 4.75 3.5 2.75 0x43800000 255 255 255 255", false),
        ("geometry-negative-width", "4 17", "aliased", "19 43 97 167", "96 96", "1 0 0 1 0 0",
         "d2ell 0 5.25 4.75 3.5 2.75", "d2drawg 0 0xde6cfd70 215 67 121 231", false),
        ("rounded-reversed-bounds", "4 17", "per", "19 43 97 167", "120 144", "1 0 0 1 0 0",
         "d2rrect 0 12.5 9.125 -1.25 .625 1.75 3.25", "d2drawg 0 0xddfee2f3 215 67 121 231", false),
        ("path-reflected", "8 8", "per", "19 43 97 167", "120 144", "0 -1 -1 0 10 8",
         "d2path 0 wind m .75 3.25 4 6.75 12 1.75 o", "d2drawg 0 0x5c29a397 215 67 121 231", false),
        ("scaled-down", "10 9", "per", "19 43 97 167", "192 192", "0.00390625 0 0 0.00390625 4 3",
         "", "d2drawell -2.5 5.25 2.75 8.5 0x5d5272e4 215 67 121 231", false),
        ("rounded-quarter-turn", "8 8", "aliased", "19 43 97 167", "96 144", "0 -1 -1 0 10 8",
         "", "d2drawrrect .75 1.25 10.25 8.75 3.25 2.5 0x5f82636a 215 67 121 231", false),
        ("ellipse-shear-dpi", "10 9", "per", "19 43 97 167", "120 144", "0.125 -0.03125 0.0625 32 4 3",
         "d2ell 0 5.25 4.75 3.5 2.75", "d2drawg 0 0xde329d27 215 67 121 231", false),
        ("control-three-points", "8 8", "per", "19 43 97 167", "144 96", "1e-15 0 0 1e-15 4 3",
         "", "d2drawell -2.5 5.25 2.75 8.5 0x78af735d 215 67 121 231", false),
        ("open-cubic", "7 7", "per", "43 97 19 173", "120 120", "0.0 0.25 -2.9103830456733704e-11 0.0 0.625 0.5",
         "d2path 0 alt m 2.75 1.5 c 2.5 5.125 2.875 0.875 0.75 0.875 o", "d2drawg 0 0x5e39d82e 211 67 133 191", true),
        ("styled-cubic", "7 7", "per", "43 97 19 173", "96 96", "0.5 0.125 0.5 0.5 3.75 1.375",
         "d2path 0 wind m 2.25 3.5 c 2.625 3.625 0.25 1.625 4.25 4.0 c 1.375 5.75 3.0 2.75 1.625 1.0 z", "d2drawgstyle 0 0x5ea7f02f 211 67 133 191 2 2 0 1 4 0 0", true),
        ("styled-triangle", "4 7", "aliased", "43 97 19 173", "72 144", "-0.5 0.0 0.03125 0.5 3.875 3.375",
         "d2path 0 wind m 1.5 0.75 1.875 4.0 5.5 0.625 z", "d2drawgstyle 0 0x5ff18a0d 211 67 133 191 3 1 0 3 4 0 0", true),
        ("styled-ellipse", "7 7", "per", "43 97 19 173", "120 120", "-1.0 0.0 -0.125 -1.0 5.75 5.875",
         "d2ell 0 4.5 4.875 5.375 1.375", "d2drawgstyle 0 0x5ed32821 211 67 133 191 3 1 0 3 4 0 0", true),
        ("compound-path", "7 7", "per", "43 97 19 173", "144 96", "-2.9103830456733704e-11 0.0 0.5 -2.0 0.875 2.875",
         "d2path 0 wind m 3.25 5.375 4.5 1.75 1.5 1.875 z m 0.75 3.5 5.375 3.75 o", "d2drawg 0 0x5e80c4b6 211 67 133 191", true),
        ("control-one-wide-axis", "7 7", "per", "43 97 19 173", "120 120", "-1.0 0.0 0.5 8.881784197001252e-16 4.75 3.75",
         "d2path 0 wind m 0.375 3.25 c 1.5 1.5 0.25 1.0 1.375 0.375 c 1.0 4.125 1.75 2.0 2.75 2.875 z", "d2drawg 0 0x4a275282 211 67 133 191", true),
        ("control-failed-crossing", "4 7", "per", "43 97 19 173", "144 96", "-16.0 0.75 0.0 -8.881784197001252e-16 3.875 2.25",
         "d2path 0 wind m 4.125 0.125 2.625 0.375 3.875 2.75 z m 2.625 3.75 5.875 5.875 o", "d2drawg 0 0x639e0550 211 67 133 191", true),
    ] {
        writeln!(s, "case draw-wide-stroke-guard-{name}
d2target {size}
d2aa {aa}
d2clear {clear}
d2dpi {dpi}
d2xform {transform}");
        if !geometry.is_empty() {
            writeln!(s, "{geometry}");
        }
        writeln!(s, "{draw}");
        if follow {
            writeln!(s, "d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 197 31 173 255");
        }
        writeln!(s, "d2read\nend");
    }
    // A cancelled stroke leaves later draws on its target visible.
    for (name, size, aa, clear, dpi, transform, geometry, draw, follow) in [
        ("circle-aliased", "4 17", "aliased", "19 43 97 167", "96 96", "2 0 0 2 0 0",
         "", "d2drawell 3.5 4.25 3.125 3.125 0x78e02fef 215 67 121 231", false),
        ("rounded-per", "4 17", "per", "19 43 97 167", "120 144", "2 0 0 2 0 0",
         "", "d2drawrrect -2.5 2.125 14.75 8.25 3 3 0x78e22c73 215 67 121 231", false),
        ("circle-per", "10 9", "per", "19 43 97 167", "96 96", "-1 0 0 -1 8 9",
         "", "d2drawell 3.5 4.25 3.125 3.125 0x6483d66c 215 67 121 231", false),
        ("closed-path-aliased", "4 17", "aliased", "19 43 97 167", "144 96", "16 0 0 0.001953125 4 3",
         "d2path 0 wind m 8.25 9.5 4.5 4.5 -1 3.25 8.25 9.5 z", "d2drawg 0 0x6ca50157 215 67 121 231", false),
        ("styled-ellipse-per", "7 7", "per", "43 97 19 173", "96 96", "2.0 0.75 0.0 2.0 1.875 5.375",
         "d2ell 0 4.75 1.5 1.625 1.625", "d2drawgstyle 0 0x624b3d92 211 67 133 191 1 2 0 2 4 0 0", true),
        ("styled-ellipse-aliased", "4 7", "aliased", "43 97 19 173", "120 120", "-2.9103830456733704e-11 0.125 -0.125 -2.9103830456733704e-11 2.125 5.75",
         "d2ell 0 2.5 4.75 1.875 1.875", "d2drawgstyle 0 0x64ae3bba 211 67 133 191 1 2 0 2 4 0 0", true),
        ("styled-rounded-per", "7 7", "per", "43 97 19 173", "72 144", "2.0 0.75 0.03125 -2.0 2.625 1.75",
         "d2rrect 0 -2 -1 3.25 5.625 2.0 2.0", "d2drawgstyle 0 0x644f40de 211 67 133 191 3 1 0 3 4 0 0", true),
        ("styled-rounded-aliased", "7 7", "aliased", "43 97 19 173", "120 120", "-0.25 -0.25 -0.125 1.4210854715202004e-14 0.125 5.125",
         "d2rrect 0 -2 -1 3.5 3.375 2.125 2.125", "d2drawgstyle 0 0xf7b9eec8 211 67 133 191 1 2 0 2 4 0 0", true),
        ("control-compound", "4 7", "per", "43 97 19 173", "144 96", "-16.0 0.75 0.0 -8.881784197001252e-16 3.875 2.25",
         "d2path 0 wind m 4.125 0.125 2.625 0.375 3.875 2.75 z m 2.625 3.75 5.875 5.875 o", "d2drawg 0 0x639e0550 211 67 133 191", true),
        ("open-path", "16 7", "per", "27 53 113 184", "96 96", "0.0 1.4551915228366852e-11 -0.75 0.0 2.5 1.875",
         "d2path 0 alt m 0.75 2.75 2.125 3.375 5.5 1.5 3.25 6.125 o", "d2drawg 0 0x69829119 153 217 173 203", true),
        ("rounded-geometry-per", "16 7", "per", "27 53 113 184", "96 96", "0.5 7.275957614183426e-12 -0.5 -1.8189894035458565e-12 1.5 -1.25",
         "d2rrect 0 -2.125 -1.5 6.125 2.75 0.875 0.875", "d2drawg 0 0x6c5d8035 153 217 173 203", true),
        ("closed-path-later-draw", "3 2", "aliased", "27 53 113 184", "192 96", "1.4551915228366852e-11 0.125 4.547473508864641e-13 2 3.0 -0.75",
         "d2path 0 wind m -2.125 -0.875 4.625 5.75 3.125 3.125 4.75 3.375 z", "d2drawg 0 0x7685ea38 153 217 173 203", true),
        ("cubic", "16 7", "aliased", "27 53 113 184", "192 96", "0.0 -8 -2 0.0 0.625 1.25",
         "d2path 0 alt m -2.0 4.125 c 5.375 6.25 3.625 2.5 2.5 1.25 c -2.0 2.0 3.875 2.0 3.0 3.5 o", "d2drawg 0 0x7ddab101 153 217 173 203", true),
        ("control-finite-intercepts", "5 15", "per", "27 53 113 184", "120 144", "2 0 3.0 -7.152557373046875e-07 2.625 -2.25",
         "d2rrect 0 -2.625 -3.375 4.0 -0.125 0.375 1.75", "d2drawg 0 0x69df627f 153 217 173 203", true),
        ("control-finite-styled", "3 2", "aliased", "27 53 113 184", "72 120", "2 7.275957614183426e-12 3.0 -7.152448233682662e-07 4.75 1.5",
         "d2rrect 0 -2.5 -1.75 4.125 0.625 2.25 0.75", "d2drawgstyle 0 0x67cc6048 153 217 173 203 2 2 0 3 7 0 0", true),
        ("control-finite-path", "5 15", "per", "27 53 113 184", "144 88", "-2 0.125 0.25 0.25 2.25 -1.75",
         "d2path 0 wind m 5.875 2.75 2.5 5.625 6.0 5.0 2.5 1.375 z", "d2drawg 0 0x5f296fea 153 217 173 203", true),
    ] {
        writeln!(s, "case draw-wide-stroke-overflow-{name}
d2target {size}
d2aa {aa}
d2clear {clear}
d2dpi {dpi}
d2xform {transform}");
        if !geometry.is_empty() {
            writeln!(s, "{geometry}");
        }
        writeln!(s, "{draw}");
        if follow {
            writeln!(s, "d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 197 31 173 255");
        }
        writeln!(s, "d2read\nend");
    }
    // The finite strip route can change coverage under strongly contracted transforms.
    for (name, size, aa, dpi, matrix, geometry, draw) in [
        ("aliased-cubic", "16 7", "aliased", "96 96",
         "1.4551915228366852e-11 0 2.1827872842550278e-11 -1.9073486328125e-06 4.875 -1.375", "d2path 0 alt m 1.375 1.5 c 5.75 -1.25 4.875 3.125 3.125 -0.875 c -1.0 5.25 -2.25 5.125 -1.375 -1.375 z", "d2drawg 0 0x6188d2a3 153 217 173 203"),
        ("per-cubic", "7 8", "per", "72 120",
         "1.4551915228366852e-11 0 2.1827872842550278e-11 -7.152557373046875e-07 5.125 -0.125", "d2path 0 alt m -0.625 3.5 c 4.0 5.625 0.25 0.875 -1.25 -1.0 c 2.875 2.875 3.5 -0.75 4.0 -1.625 z", "d2drawg 0 0x613e97b7 153 217 173 203"),
        ("one-column", "1 6", "aliased", "192 96",
         "1.4551915228366852e-11 7.275957614183426e-12 2.1827872842550278e-11 -7.629383617313579e-06 5.125 -1.125", "d2path 0 alt m -2.25 -1.5 c 5.625 0.0 1.5 -1.25 -0.25 3.5 c 5.875 5.625 5.875 -2.25 1.375 6.0 z", "d2drawg 0 0x6cb260b8 153 217 173 203"),
        ("rounded", "3 2", "per", "72 120",
         "1.4551915228366852e-11 0 2.1827872842550278e-11 1.9073486328125e-06 5.5 -0.125", "d2rrect 0 1.0 1.375 5.625 5.375 4.375 2.25", "d2drawg 0 0x5f8a3669 153 217 173 203"),
        ("styled-rounded", "16 7", "aliased", "72 120",
         "1.4551915228366852e-11 0 2.1827872842550278e-11 -7.62939453125e-06 6.125 1.25", "d2rrect 0 -3.5 1.5 -0.75 2.625 2.25 0.875", "d2drawgstyle 0 0x5df48774 153 217 173 203 1 1 0 1 7 0 0"),
        ("aliased-reflected", "7 8", "aliased", "192 96",
         "1.4551915228366852e-11 7.275957614183426e-12 2.1827872842550278e-11 7.629405445186421e-06 1.5 5.875", "d2path 0 alt m 5.75 -0.625 c 0.125 -0.875 3.625 6.125 3.75 0.25 c 2.375 3.375 5.375 0.25 -1.5 3.0 z", "d2drawg 0 0x61517b16 153 217 173 203"),
        ("exchanged-axes", "7 8", "aliased", "144 88",
         "0.0 -2.9802322387695312e-08 0.000244140625 0.0 3.75 -1.5", "d2path 0 wind m 2.375 2.0 c -0.25 0.5 -2.25 1.625 3.375 5.5 -1.5 1.875 5.0 3.25 z", "d2drawg 0 0xdf3206a9 153 217 173 203"),
        ("empty-circle", "3 2", "aliased", "192 96",
         "0.0 2.384185791015625e-07 0.000244140625 0.0 -0.5 5.375", "d2rrect 0 2.0 -2.125 4.75 6.0 2.5 2.5", "d2drawg 0 0xdf2a640f 153 217 173 203"),
    ] {
        writeln!(s, "case draw-wide-stroke-overflow-control-contracted-{name}
d2target {size}
d2aa {aa}
d2clear 27 53 113 184
d2dpi {dpi}
d2xform {matrix}
{geometry}
{draw}
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 19 215 127 255
d2read
end");
    }
    // Short cubics are tested against the previous accepted device point.
    for (name, geometry, widen) in [
        ("dash-station-leading",
         "d2path 0 alt m 0 0 c .0003 0 .0007 0 .001 0 3 0 o",
         "d2widenstyle 0 1 .25 0 0 0 0 4 5 0 1 0 0 1 0 0 dashes .5 .5"),
        ("dash-station-leading-turned",
         "d2path 0 alt m 0 0 c .0003 0 .0007 0 .001 0 3 0 o",
         "d2widenstyle 0 1 .25 0 0 0 0 4 5 0 0 1 -1 0 3 4 dashes .5 .5"),
        ("dash-station-between",
         "d2path 0 alt m 0 0 1.5 0 c 1.5003 0 1.5007 0 1.501 0 3 0 o",
         "d2widenstyle 0 1 .25 0 0 0 0 4 5 0 1 0 0 1 0 0 dashes .5 .5"),
        ("dash-station-between-scaled",
         "d2path 0 alt m 0 0 1.5 0 c 1.5003 0 1.5007 0 1.501 0 3 0 o",
         "d2widenstyle 0 1 .25 0 0 0 0 4 5 0 2 0 0 .5 1 -.5 dashes .5 .5"),
        ("below-threshold",
         "d2path 0 alt m 0 0 c 0.00249 0 0.00249 0 0.00249 0 o",
         "d2widenstyle 0 1 0.25 1 3 1 0 10 0 0"),
        ("at-threshold",
         "d2path 0 alt m 0 0 c 0.0025 0 0.0025 0 0.0025 0 o",
         "d2widenstyle 0 1 0.25 1 3 1 0 10 0 0"),
        ("closed-pen-impression",
         "d2path 0 alt m 0 0 c 0.0025 0 0.0025 0 0.0025 0 z",
         "d2widenstyle 0 1 0.25 1 3 1 0 10 0 0"),
        ("control-above-threshold",
         "d2path 0 alt m 0 0 c 0.00251 0 0.00251 0 0.00251 0 o",
         "d2widenstyle 0 1 0.25 1 3 1 0 10 0 0"),
        ("control-distant-control-point",
         "d2path 0 alt m 0 0 c 0.002 0.002 0 0 0.00025 0 o",
         "d2widenstyle 0 1 0.25 1 3 1 0 10 0 0"),
        ("diagonal",
         "d2path 0 alt m 0 0 c 0.00125 0.00125 0.00125 0.00125 0.00125 0.00125 o",
         "d2widenstyle 0 1 0.25 1 3 1 0 10 0 0"),
        ("ellipse-device-transform",
         "d2ell 0 3.25 2.75 2.5 1.75",
         "d2widen 0 1e22 .25 0.000244140625 0 0 0.000244140625 4 3"),
        ("rounded-axis-exchange",
         "d2rrect 0 -1.5 .75 7.75 6.25 2.5 1.75",
         "d2widen 0 1e22 .25 0 0.000244140625 5.960464477539062e-08 0 4 3"),
        ("open-flat-caps",
         "d2path 0 alt m 1.25 2.75 c 5.125 2.375 5.75 4.375 1.25 6.25 o",
         "d2widen 0 1e22 .25 0.000244140625 0 0 0.000244140625 4 3"),
        ("closed-tiny-curve",
         "d2path 0 alt m 1.25 2.75 c 5.125 2.375 5.75 4.375 1.25 6.25 z",
         "d2widen 0 1e22 .25 9.5367431640625e-07 0 0 9.5367431640625e-07 4 3"),
        ("open-mixed-caps",
         "d2path 0 alt m 0 0 c 4.55924162922e-05 -0.000139675781915 -4.58056828585e-05 1.02610248598e-06 -5.40511082846e-05 6.4403629748e-07 c -6.01933965268e-05 0.000152697437445 4.42911060874e-05 -0.000141532342533 -0.000118770081272 -2.61307757052e-05 o",
         "d2widenstyle 0 16 0.015625 1 3 1 0 4 0 0 1.0 0.25 -0.125 1.0 0.0 0.0"),
        ("closed-retained-vertex",
         "d2path 0 alt m 0 0 c 0.0291975065533 0.00151451022915 -0.0270606193868 -0.00381745969137 0.017415081511 0.000772924867732 c 0.0292097760615 0.00588433671207 0.0764087602579 0.0124607207336 0.0836537703929 -0.0117054331721 c 0.0932368124253 -0.0101895307813 0.0950436783037 -0.0140582246123 0.083951556879 -0.00973001214521 .75 -2 z",
         "d2widenstyle 0 1 2.0 0 0 0 0 4 0 0 0.0 0.5 -2.0 0.0 3.25 -2.625"),
        ("closed-dashes",
         "d2path 0 alt m 0 0 c 0.0770035401939 0.0195733057996 0.0674998496027 -0.0467317673885 -0.0407037447776 -0.0343282400595 z",
         "d2widenstyle 0 1 2.0 1 3 1 0 4 1 0 0.125 0.03125 -0.015625 0.125 0.0 0.0"),
        ("open-retained-vertex",
         "d2path 0 alt m 0 0 2 .75 c 1.99920763962 0.742372753092 1.99540244144 0.742290806833 2.00957670413 0.734104014693 c 2.00317200614 0.745015383735 2.00469365225 0.727822615811 2.02051409395 0.720069107647 c 2.02656927929 0.717763533448 2.01198340298 0.722702289176 2.02955165389 0.713415441493 o",
         "d2widen 0 4 0.25 0.125 0.03125 -0.015625 0.125 1024.0 2048.0"),
        ("custom-dashes-following-line",
         "d2path 0 alt m 0 0 c 0.000177695947381 0.00037065701604 0.000290835164093 0.000408224041734 -0.000377212494791 0.000486643271496 .75 -2 z",
         "d2widenstyle 0 4 0.07 0 0 0 0 4 5 .15 1.0 0.0 0.0 1.0 0.0 0.0 dashes .5 1 .125 .25"),
        ("control-rounded-anchor",
         "d2path 0 alt m 0 0 c -1.00563146486e-05 -4.37966976863e-05 1.57253857738e-05 -9.99820023331e-05 2.7376714855e-05 -0.000116704515059 c 6.02330641815e-05 -0.000213862853245 4.80670167217e-05 -6.83871848645e-05 3.88778939289e-05 -0.000199662775335 z",
         "d2widenstyle 0 4 0.015625 3 2 0 3 4 0 0 2.0 0.0 0.0 0.5 1024.0 2048.0"),
        ("control-accepted-vertex",
         "d2path 0 alt m 0 0 2 .75 c 2.00064486469 0.749864693056 2.00083300725 0.750272118112 1.99946071223 0.749648082562 c 1.99845714505 0.749724763697 1.99810969048 0.749763968473 1.99915773713 0.74972499072 o",
         "d2widenstyle 0 16 0.07 2 2 2 2 4 0 0 0.5 0.125 -0.25 2.0 1024.0 2048.0"),
    ] {
        writeln!(s, "case widen-short-cubic-{name}
{geometry}
{widen}
end");
    }
    for (name, size, aa, clear, dpi, matrix, geometry, draw, follow) in [
        ("control-triangle-cap-cover", "7 3", "aliased", "19 87 127 183", "96 96", "7.62939453125e-06 0.000244140625 1.9073486328125e-06 0.0009765625 0.0 0.0",
         "d2path 0 alt m 3.125 4.5 c 3.68268163415 4.68400382751 3.18482343582 3.72437593065 3.53498147552 5.06253375534 o", "d2drawgstyle 0 5.862494300792e+19 173 79 139 217 0 3 1 1 5 0 0", "d2fill 0 0 1 1 29 151 191 255"),
        ("control-mixed-cap-overflow", "8 7", "per", "19 87 127 183", "96 96", "-1.9073486328125e-06 4.76837158203125e-07 -2.384185791015625e-07 0.000244140625 1024.0 -2048.0",
         "d2path 0 alt m 4.625 2.625 c 4.62452017907 2.62352539668 4.62431083526 2.62677215017 4.62495247965 2.62550428978 o", "d2drawgstyle 0 1.9341101812138e+27 173 79 139 217 2 0 1 0 5 0 0", "d2fill 0 0 1 1 29 151 191 255"),
        ("control-compound-cap-overflow", "8 7", "aliased", "19 87 127 183", "96 96", "0.0009765625 0 0 0.0009765625 1024.0 -2048.0",
         "d2path 0 alt m 3.125 2.625 c 3.1264057866 2.62308112269 3.12654975398 2.623798323 3.12685025378 2.623103037 o m 2.5 3.75 1.875 6.25 z", "d2drawg 0 3.8673235573585e+37 173 79 139 217", "d2fill 0 0 1 1 29 151 191 255"),
        ("ellipse", "10 9", "per", "0 0 0 0", "96 96", "1e-15 0 0 1e-15 4 3",
         "", "d2drawell 5.25 4.75 3.5 2.75 0x57800000 255 255 255 255", ""),
        ("rounded-aliased", "10 9", "aliased", "0 0 0 0", "96 96", "1e-15 0 0 1e-15 4 3",
         "", "d2drawrrect .75 1.25 10.25 8.75 3.25 2.5 0x59800000 255 255 255 255", ""),
        ("styled-contracting-transform", "3 2", "aliased", "27 53 113 184", "96 96", "5.684341886080802e-14 0.0 0.0 -3.725290298461914e-09 3.625 5.5",
         "d2rrect 0 -3.0 0.25 0.375 -0.75 2.375 3.125", "d2drawgstyle 0 0x5ef71f59 153 217 173 203 2 2 0 3 7 0 0", "d2fill 0 0 1 1 19 215 127 255"),
        ("control-retraced-flat-caps", "3 2", "aliased", "27 53 113 184", "72 120", "0.0 -9.094947017729282e-13 -3.725290298461914e-09 -1.3642420526593924e-12 0.0 0.75",
         "d2path 0 alt m 4.0 1.5 c 0.5 5.875 -0.75 1.875 0.875 -2.125 c 2.0 -1.125 -1.5 3.5 2.75 2.75 o", "d2drawg 0 0xe8ae5a3d 153 217 173 203", "d2fill 0 0 1 1 19 215 127 255"),
        ("control-square-cap-overflow", "5 15", "aliased", "27 53 113 184", "192 96", "5.820766091346741e-11 -7.275957614183426e-12 -8.731149137020111e-11 -3.814697265625e-06 -1.0 3.375",
         "d2path 0 wind m 0.75 0.375 c 6.0 5.375 0.625 3.5 -0.5 1.25 -0.125 -1.25 -0.375 0.5 o", "d2drawgstyle 0 0x7da21193 153 217 173 203 1 1 0 1 7 0 0", "d2fill 0 0 1 1 19 215 127 255"),
        ("control-round-cap-overflow", "3 2", "per", "27 53 113 184", "144 88", "1.4551915228366852e-11 -0.25 0 1.8189894035458565e-12 0.25 -2.125",
         "d2rrect 0 1.0 1.0 1.0 -0.125 0.625 0.625", "d2drawg 0 0x7db50ae6 153 217 173 203", "d2fill 0 0 1 1 19 215 127 255"),
        ("control-compound-with-retraced-line", "7 8", "aliased", "27 53 113 184", "72 120", "8 0.125 12.0 0.1874992847442627 3.375 1.125",
         "d2path 0 wind m -0.375 2.25 0.375 3.625 0.875 -0.125 z m 3.5 2.875 -0.625 5.625 o", "d2drawg 0 0x611cbf20 153 217 173 203", "d2fill 0 0 1 1 19 215 127 255"),
    ] {
        writeln!(s, "case draw-short-cubic-{name}
d2target {size}
d2aa {aa}
d2clear {clear}
d2dpi {dpi}
d2xform {matrix}");
        if !geometry.is_empty() {
            writeln!(s, "{geometry}");
        }
        writeln!(s, "{draw}");
        if !follow.is_empty() {
            writeln!(s, "d2dpi 96 96
d2xform 1 0 0 1 0 0
{follow}");
        }
        writeln!(s, "d2read\nend");
    }
    // Returning curves can turn the pen without advancing the dash phase.
    for (name, geometry, widen) in [
        ("trailing",
         "d2path 0 wind m 0 0 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 o",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("closing-seam",
         "d2path 0 wind m 0 0 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("leading",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 4.25 -1.25 o",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 0 1 0 0 1 0 0 dashes .75 .5"),
        ("closed-leading",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 4.25 -1.25 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 0 1 0 0 1 0 0 dashes .75 .5"),
        ("between-lines",
         "d2path 0 wind m 0 0 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 4.25 -1.25 o",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("repeated-trailing",
         "d2path 0 wind m 0 0 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 c 2.02 0.78 1.984 0.762 2.0 0.75 o",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("closed-repeated",
         "d2path 0 wind m 0 0 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 c 2.02 0.78 1.984 0.762 2.0 0.75 4.25 -1.25 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("standalone",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 o",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 0 1 0 0 1 0 0 dashes .75 .5"),
        ("standalone-round",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 o",
         "d2widenstyle 0 2 .25 2 2 2 2 4 5 0 1 0 0 1 0 0 dashes .75 .5"),
        ("between-cubics",
         "d2path 0 wind m 0 0 c .75 .25 1.25 .5 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 c 2.75 1.25 3.5 -1 4.5 0 o",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("closing-after-cubic",
         "d2path 0 wind m 0 0 c .5 .125 1.5 .5 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("control-short-curve",
         "d2path 0 wind m 0 0 2 .75 c 2.001 0.751 1.999 0.751 2.0 0.75 o",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 0 1 0 0 1 0 0 dashes .75 .5"),
        ("contracted",
         "d2path 0 wind m 0 0 0.5 0 c 0.45 0.075 0.55 0.05 0.5 0 1.5 1 o",
         "d2widenstyle 0 2 .25 0 3 1 0 4 5 0 0.5 0 0 0.5 3 1 dashes .5 .5"),
        ("contracted-trailing",
         "d2path 0 wind m 0 0 c -0.0289805384172 -0.0312131887393 0.0312964693672 0.0202506032455 0.0 0 0.5 0 c 0.492247223076 0.0381822878581 0.467268715405 -0.0387337011177 0.5 0 z",
         "d2widenstyle 0 4 .5 3 1 0 1 4 5 0 2 0 0 2 3 1 dashes .5 .5"),
        ("closing-phase",
         "d2path 0 wind m 0 0 0.25 0 .25 1 0 0 c 0.015 0 0.02 0 0.0 0 z",
         "d2widenstyle 0 1 .25 3 1 0 1 4 5 -.25 2 0 0 2 3 1 dashes .5 0"),
    ] {
        writeln!(s, "case widen-returning-dash-{name}
{geometry}
{widen}
end");
    }
    for (name, size, aa, clear, matrix, geometry, draw) in [
        ("trailing", "9 5", "per", "31 79 113 177", "1 0 0 1 0 0",
         "d2path 0 wind m 0 0 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 o", "d2drawgstyle 0 2 182 79 143 211 0 0 0 0 4 5 .375 dashes .5 0"),
        ("interior", "14 7", "aliased", "31 79 113 177", "1 0 0 1 0 0",
         "d2path 0 wind m 0 0 2 .75 c 2.02 0.78 1.984 0.762 2.0 0.75 4.25 -1.25 o", "d2drawgstyle 0 2 182 79 143 211 0 0 0 0 4 5 .375 dashes .5 0"),
        ("contracted", "9 5", "aliased", "31 79 113 177", "-1 0 0 1 0 0",
         "d2path 0 wind m 0 0 0.25 0 c 0.2 0.075 0.3 0.05 0.25 0 o", "d2drawgstyle 0 4 182 79 143 211 3 1 0 1 4 5 0 dashes .25 0 .5 .25"),
        ("repeated", "14 7", "aliased", "31 79 113 177", "-1 0 0 1 0 0",
         "d2path 0 wind m 0 0 c -0.0406146559954 -0.0119350743569 0.0366027725332 0.0595972882137 0.0 0 2.0 0 z", "d2drawgstyle 0 4 182 79 143 211 0 3 1 0 4 5 0 dashes .5 .5"),
        ("control-terminal-dot", "14 7", "aliased", "31 79 113 177", "1 0 0 1 0 0",
         "d2path 0 wind m 0 0 0.5 0 c 0.519960250796 0.0406316037906 0.466864734543 -0.0159316185092 0.5 0 o", "d2drawgstyle 0 2 182 79 143 211 3 1 0 1 4 5 -.25 dashes .25 .75"),
        ("control-terminal-dash", "7 7", "per", "31 79 113 177", "0.5 0 0 0.5 3 1",
         "d2path 0 wind m 0 0 1.0 0 c 0.95 0.075 1.05 0.05 1.0 0 o", "d2drawgstyle 0 2 182 79 143 211 2 2 2 2 4 5 0 dashes .5 0"),
        ("control-rotated-boundary", "7 7", "per", "31 79 113 177", "0 1 -1 0 1 3",
         "d2path 0 wind m 0 0 1.0 0 c 0.943237524053 0.0316309058894 0.949827428159 -0.00582587390225 1.0 0 o", "d2drawgstyle 0 1 182 79 143 211 1 2 3 2 4 5 0 dashes 1 1"),
        ("control-shifted-boundary", "9 5", "per", "31 79 113 177", "1 0 0 1 0 0",
         "d2path 0 wind m 0 0 1.0 0 c 1.0035 0.0045 0.9995 0.006 1.0 0 o", "d2drawgstyle 0 1 182 79 143 211 2 2 2 2 4 5 -.25 dashes .25 0 .5 .25"),
    ] {
        writeln!(s, "case draw-returning-dash-{name}
d2target {size}
d2aa {aa}
d2clear {clear}
d2dpi 96 96
d2xform {matrix}
{geometry}
{draw}
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 23 191 97 255
d2read
end");
    }
    // Closed stationary figures still join their tangents when a dash paints the seam.
    for (name, geometry, widen) in [
        ("flat",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 0 1 0 0 1 0 0 dashes .75 .5"),
        ("control-gap",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 -.25 1 0 0 1 0 0 dashes .4 .7"),
        ("zero-gap",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("round-caps",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z",
         "d2widenstyle 0 2 .25 2 2 2 2 4 5 0 1 0 0 1 0 0 dashes .75 .5"),
        ("rotation",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 0 0 1 -1 0 3 1 dashes .75 .5"),
        ("collinear",
         "d2path 0 wind m 0 0 c 0 0.03 0 -0.02 0.0 0.0 z",
         "d2widenstyle 0 2 .25 0 0 0 0 4 5 .375 1 0 0 1 0 0 dashes .5 0"),
        ("small-controls",
         "d2path 0 wind m 0 0 c 0.0035 0.0045 -0.0005 0.006 0.0 0 z",
         "d2widenstyle 0 4 .5 0 3 1 0 4 5 .25 0 1 -1 0 1 3 dashes .125 .125"),
        ("two-cubics",
         "d2path 0 wind m 0 0 c -0.0721051995 0.0474306986 0.0362769991 -0.00170285667 0 0 c 0.0561571935 -0.0618705578 -0.0798436663 -0.0811819912 0 0 z",
         "d2widenstyle 0 1 1 1 0 0 3 4 5 1 1 .25 -.5 1 0 0 dashes .18 .01 .04"),
        ("three-with-line",
         "d2path 0 wind m -6 2 c -5.98370692 1.9967946 -6.00998044 2.00536765 -6 2 c -6.00720378 2.01541267 -6.00303888 2.00254512 -6 2 c -5.99813127 2.01660492 -5.9970912 1.99467655 -6 2 -6 2 z",
         "d2widenstyle 0 2 0.125 1 2 2 2 4 5 0 0 1 -1 0 2 3 dashes .18 .01 .04"),
        ("contracted-four-cubics",
         "d2path 0 wind m -6 2 c -6.25366042 2.16350783 -5.7705621 1.84021685 -6 2 c -5.88797726 1.91491918 -5.94057572 1.96466694 -6 2 c -6.12795522 1.92820986 -5.91185177 1.93206286 -6 2 -6 2 c -5.79151381 1.76827503 -6.15830929 2.27161499 -6 2 -6 2 z",
         "d2widenstyle 0 1 1 3 1 1 2 4 5 -0.25 0.5 0 0 0.25 .5 .25 dashes .5 .25 .125 .25"),
        ("control-gap-end",
         "d2path 0 wind m 0 0 c -0.05333123 0.0665997314 -0.0361531313 -0.0203576674 0 0 c 0.0398178091 0.0380851248 0.0110405647 0.0513569688 0 0 c 0.0259719775 -0.00752265202 -0.0181495722 0.00273613631 0 0 z",
         "d2widenstyle 0 3.5 0.5 3 1 1 3 4 5 0.75 0 1 -1 0 2 3 dashes .5 .25 .125 .25"),
        ("control-reflected-gap-end",
         "d2path 0 wind m 3 1 c 3.02366069 1.03532214 3.03634405 0.986808482 3 1 3 1 z",
         "d2widenstyle 0 9 0.5 2 2 3 2 4 5 0.75 -1 0 0 1 7 0 dashes .5 .25 .125 .25"),
    ] {
        writeln!(s, "case widen-stationary-seam-{name}
{geometry}
{widen}
end");
    }
    for (name, size, aa, clear, matrix, geometry, draw) in [
        ("aliased", "14 7", "aliased", "31 79 113 177", "0 1 -1 0 3 1",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z", "d2drawgstyle 0 2 182 79 143 211 0 0 0 0 4 5 0 dashes .75 .5"),
        ("antialiased", "14 7", "per", "31 79 113 177", "0 1 -1 0 3 1",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z", "d2drawgstyle 0 2 182 79 143 211 2 2 2 2 4 5 0 dashes .75 .5"),
        ("control-gap", "14 7", "per", "31 79 113 177", "0 1 -1 0 3 1",
         "d2path 0 wind m 0 0 c 0.02 0.03 -0.016 0.012 0.0 0.0 z", "d2drawgstyle 0 2 182 79 143 211 0 0 0 0 4 5 -.25 dashes .4 .7"),
        ("rotated-small-controls", "14 7", "per", "31 79 113 177", "0 1 -1 0 1 3",
         "d2path 0 wind m 0 0 c 0.0035 0.0045 -0.0005 0.006 0.0 0 z", "d2drawgstyle 0 4 182 79 143 211 0 3 1 0 4 5 .25 dashes .125 .125"),
    ] {
        writeln!(s, "case draw-stationary-seam-{name}
d2target {size}
d2aa {aa}
d2clear {clear}
d2dpi 96 96
d2xform {matrix}
{geometry}
{draw}
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 23 191 97 255
d2read
end");
    }
    // Short authored segments affect the join at a stationary seam.
    for (name, geometry, widen) in [
        ("rotated-repeated-lines",
         "d2path 0 wind m 0 0 c 0.00862389351 -0.0059388076 0.000995798902 -0.00953338406 0 0 c 0.0102972167 0.0046262217 -0.000993298007 -0.000747790343 0 0 0 0 c 0.0179323615 0.0110303178 0.0180665696 0.0027093238 0 0 c 0.0301113344 0.0112019128 0.0141850207 -0.0224602172 0 0 0 0 z",
         "d2widenstyle 0 9 0.125 1 0 2 3 4 5 0.5 0 1 -1 0 2 3 dashes 1 1"),
        ("sheared-final-line",
         "d2path 0 wind m 0.25 0.5 c 0.242580415 0.45791333 0.2441129 0.505660061 0.25 0.5 c 0.178273578 0.562310523 0.319718148 0.496437625 0.25 0.5 c 0.209511629 0.536489258 0.295901177 0.511139321 0.25 0.5 c 0.275779024 0.498669409 0.309412313 0.53782046 0.25 0.5 0.25 0.5 z",
         "d2widenstyle 0 0.25 0.5 2 2 1 1 4 5 1 1 .25 -.5 1 0 0 dashes 0 .25"),
        ("miter-limit",
         "d2path 0 wind m 0 0 c -0.0142063142 0.0181322162 0.0108394008 -0.00929578191 0 0 c 0.0332502293 -0.0279810934 -0.0148786846 -0.013234613 0 0 c 0.0124375891 0.00339871758 -0.00555708212 -0.0116943211 0 0 c 0.0171891182 -0.0257636801 -0.0223083016 0.00506189511 0 0 0 0 z",
         "d2widenstyle 0 2 0.125 1 1 2 0 4 5 0.18 1 .25 -.5 1 0 0 dashes .5 .25 .125 .25"),
        ("reflected-final-line",
         "d2path 0 wind m -6 2 c -6.11523833 1.97724252 -5.88260844 1.94947874 -6 2 -6 2 z",
         "d2widenstyle 0 0.25 0.5 0 3 0 1 4 5 0.375 -1 0 0 1 7 0 dashes .5 .25 .125 .25"),
        ("contracted-short-cubic",
         "d2path 0 wind m 3 1 c 3.02638231 0.987849905 3.00125251 1.00515057 3 1 c 2.99560593 0.993519573 2.99405476 0.998358057 3 1 c 2.9976663 1.00024762 2.99820851 1.00201812 3 1 z",
         "d2widenstyle 0 1 0.125 3 1 1 1 4 5 1 0.5 0 0 0.25 .5 .25 dashes 0 .25"),
    ] {
        writeln!(s, "case widen-stationary-tail-{name}
{geometry}
{widen}
end");
    }
    // A dash can terminate before a returning cubic at the same station.
    for (name, geometry, widen) in [
        ("gap",
         "d2path 0 wind m 0 0 2 0 c 2.02 .03 1.984 .012 2 0 o",
         "d2widenstyle 0 1 .25 0 2 1 1 4 5 0 1 0 0 1 3 1 dashes 1 1"),
        ("repeated-tail-gap",
         "d2path 0 wind m 0 0 2 0 c 2.02 .03 1.984 .012 2 0 c 2.02 -.03 1.984 -.012 2 0 o",
         "d2widenstyle 0 1 .25 0 2 1 1 4 5 0 1 0 0 1 3 1 dashes 1 1"),
        ("control-line-gap",
         "d2path 0 wind m 0 0 2 0 o",
         "d2widenstyle 0 1 .25 0 2 1 1 4 5 0 1 0 0 1 3 1 dashes 1 1"),
        ("control-skipped-tail-gap",
         "d2path 0 wind m 0 0 2 0 c 2.0002 .0003 1.99984 .00012 2 0 o",
         "d2widenstyle 0 1 .25 0 2 1 1 4 5 0 1 0 0 1 3 1 dashes 1 1"),
        ("dash-cap",
         "d2path 0 wind m 0 0 1 0 c 1.02 .03 0.984 .012 1 0 o",
         "d2widenstyle 0 1 .25 0 2 1 1 4 5 0 1 0 0 1 3 1 dashes 1 1"),
        ("offset-dash-cap",
         "d2path 0 wind m 0 0 2 0 c 2.02 .03 1.984 .012 2 0 o",
         "d2widenstyle 0 1 .25 0 2 1 1 4 5 -1 1 0 0 1 3 1 dashes 1 1"),
        ("control-outside-boundary",
         "d2path 0 wind m 0 0 2.000008 0 c 2.020008 .03 1.9840079999999998 .012 2.000008 0 o",
         "d2widenstyle 0 1 .25 0 2 1 1 4 5 0 1 0 0 1 3 1 dashes 1 1"),
        ("sheared-head-and-tail",
         "d2path 0 wind m 0 0 c 0.0373568325005 0.055676721605 -0.00457126070376 0.0441654942558 0.0 0 1.0 0 c 0.941902601055 -0.0384547687734 0.949251810926 0.0466078055324 1.0 0 o",
         "d2widenstyle 0 0.5 .125 3 1 0 1 4 5 0 1 .25 .125 .875 4 -1 dashes 1 1"),
        ("rotated-gap",
         "d2path 0 wind m 0 0 2.0 0 c 2.015 0 2.02 0 2.0 0 o",
         "d2widenstyle 0 1 .125 0 0 0 0 4 5 0 0 1 -1 0 1 3 dashes .125 .125"),
        ("reflected-gap",
         "d2path 0 wind m 0 0 0.25 0 c 0.21890146512 0.0159426656654 0.248287078958 0.0417448597093 0.25 0 o",
         "d2widenstyle 0 1 .5 0 3 1 0 4 5 -.25 -1 0 0 1 0 0 dashes .125 .125"),
        ("sheared-zero-gap",
         "d2path 0 wind m 0 0 c 0.015 0 0.02 0 0.0 0 4.0 0 c 4.015 0 4.02 0 4.0 0 o",
         "d2widenstyle 0 0.5 .5 3 1 0 1 4 5 0 1 .25 .125 .875 4 -1 dashes .5 0"),
        ("contracted-gap",
         "d2path 0 wind m 0 0 c 0.0160419474336 0.00663993027172 -0.00533060396809 0.0562806414254 0.0 0 1.0 0 c 0.972747965092 0.0106431623543 1.00025051876 -0.00469805634331 1.0 0 o",
         "d2widenstyle 0 2 .125 0 3 1 0 4 5 .5 0.5 0 0 0.5 3 1 dashes .125 .125"),
        ("initial-gap",
         "d2path 0 wind m 0 0 0.5 0 c 0.519960250796 0.0406316037906 0.466864734543 -0.0159316185092 0.5 0 o",
         "d2widenstyle 0 2 .5 3 1 0 1 4 5 -.25 1 0 0 1 0 0 dashes .25 .75"),
        ("shifted-initial-gap",
         "d2path 0 wind m 0 0 c -0.0487408204711 -0.0125670969687 -0.0222371681146 0.00768516740039 0.0 0 0.5 0 c 0.551936370171 0.0514713849816 0.448812253811 0.0141147569328 0.5 0 o",
         "d2widenstyle 0 2 .25 3 1 0 1 4 5 -.25 0.5 0 0 0.5 3 1 dashes .5 .5"),
        ("contracted-repeated-tail",
         "d2path 0 wind m 0 0 0.5 0 c 0.485945366979 0.0251829264577 0.465581416946 0.0267014359155 0.5 0 c 0.525248349979 0.0681096083823 0.467641518188 0.0383562107323 0.5 0 o",
         "d2widenstyle 0 4 0.5 2 3 0 1 4 5 -0.25 .5 0 0 .5 1 1 dashes 0.03125 0.03125"),
        ("near-boundary-dash-cap",
         "d2path 0 wind m 0 0 0.250000238419 0 c 0.22339437925 0.0137737575048 0.226660470207 0.0183428192848 0.250000238419 0 o",
         "d2widenstyle 0 0.5 0.125 1 1 1 2 4 5 1 2 0 0 2 0 0 dashes 0.5 0"),
        ("dot-pattern",
         "d2path 0 wind m 0 0 0.375 0 c 0.37686750988 0.0138308518535 0.392761264992 0.0117193614548 0.375 0 c 0.367805898329 0.0112280459751 0.401274224069 0.0130123272597 0.375 0 c 0.411253758016 0.0088125848607 0.366687100187 0.0182259696262 0.375 0 o",
         "d2widenstyle 0 0.5 0.125 3 0 3 0 4 5 0.25 1 0 0 1 0 0 dashes 0 0.25"),
        ("initial-gap-four-intervals",
         "d2path 0 wind m 0 0 0.0625 0 c 0.0661883439385 0.00319423173981 0.0573139548601 0.00475633446439 0.0625 0 o",
         "d2widenstyle 0 0.5 0.125 1 1 0 1 4 5 1 2 0 0 2 0 0 dashes 0.5 0.25 0.125 0.25"),
    ] {
        writeln!(s, "case widen-returning-terminal-{name}
{geometry}
{widen}
end");
    }
    for (name, size, aa, clear, matrix, geometry, draw) in [
        ("dash-cap", "14 7", "per", "31 79 113 177", "1 .25 .125 .875 4 -1",
         "d2path 0 wind m 0 0 c 0.015 0 0.02 0 0.0 0 4.0 0 c 4.015 0 4.02 0 4.0 0 o", "d2drawgstyle 0 0.5 182 79 143 211 3 1 0 1 4 5 0 dashes .5 0"),
        ("gap", "14 7", "per", "31 79 113 177", "0 1 -1 0 1 3",
         "d2path 0 wind m 0 0 4.0 0 c 3.99433206714 0.0462111965804 4.05276178371 -0.00915461063226 4.0 0 o", "d2drawgstyle 0 2 182 79 143 211 1 2 3 2 4 5 0 dashes .5 .5"),
        ("offset-gap", "9 5", "per", "31 79 113 177", "0 1 -1 0 1 3",
         "d2path 0 wind m 0 0 1.0 0 c 1.0035 0.0045 0.9995 0.006 1.0 0 o", "d2drawgstyle 0 4 182 79 143 211 2 2 2 2 4 5 -.25 dashes .25 0 .5 .25"),
        ("shifted-dash-cap", "14 7", "per", "31 79 113 177", "1 0 0 1 0 0",
         "d2path 0 wind m 0 0 4.0 0 c 4.015 0 4.02 0 4.0 0 o", "d2drawgstyle 0 0.5 182 79 143 211 0 3 1 0 4 5 .5 dashes .5 0"),
        ("control-initial-gap-pixels", "14 7", "aliased", "31 79 113 177", "1 0 0 1 0 0",
         "d2path 0 wind m 0 0 0.5 0 c 0.519960250796 0.0406316037906 0.466864734543 -0.0159316185092 0.5 0 o", "d2drawgstyle 0 2 182 79 143 211 3 1 0 1 4 5 -.25 dashes .25 .75"),
        ("initial-gap", "9 5", "per", "31 79 113 177", "2 0 0 2 3 1",
         "d2path 0 wind m 0 0 0.5 0 c 0.5035 0.0045 0.4995 0.006 0.5 0 o", "d2drawgstyle 0 1 182 79 143 211 2 2 2 2 4 5 .5 dashes .25 .75"),
        ("initial-gap-offset", "9 5", "per", "31 79 113 177", "0 1 -1 0 1 3",
         "d2path 0 wind m 0 0 0.5 0 c 0.45 0.075 0.55 0.05 0.5 0 o", "d2drawgstyle 0 2 182 79 143 211 3 1 0 1 4 5 -.25 dashes .25 .75"),
    ] {
        writeln!(s, "case draw-returning-terminal-{name}
d2target {size}
d2aa {aa}
d2clear {clear}
d2dpi 96 96
d2xform {matrix}
{geometry}
{draw}
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 23 191 97 255
d2read
end");
    }
    // A start dot can turn through several cubics before the first advancing chord.
    for (name, geometry, widen) in [
        ("sheared-line",
         "d2path 0 wind m 0 0 c 0.0302798258147 -0.0453297735516 -0.0432213545598 0.0582376444938 0.0 0 1.0 0 o",
         "d2widenstyle 0 1 .5 1 2 3 2 4 5 .25 1 .25 .125 .875 4 -1 dashes .25 .75"),
        ("expanded-line",
         "d2path 0 wind m 0 0 c 0.0035 0.0045 -0.0005 0.006 0.0 0 0.25 0 o",
         "d2widenstyle 0 2 .125 3 1 0 1 4 5 .5 2 0 0 2 3 1 dashes .5 .5"),
        ("closed-seam",
         "d2path 0 wind m 0 0 c -0.05 0.075 0.05 0.05 0.0 0 0.5 0 c 0.45 0.075 0.55 0.05 0.5 0 z",
         "d2widenstyle 0 0.5 .5 3 1 0 1 4 5 -.25 2 0 0 2 3 1 dashes .25 0 .5 .25"),
        ("contracted-seam",
         "d2path 0 wind m 0 0 c 0.015 0 0.02 0 0.0 0 4.0 0 z",
         "d2widenstyle 0 4 .125 0 3 1 0 4 5 .25 0.5 0 0 0.5 3 1 dashes .25 .75"),
        ("closed-round",
         "d2path 0 wind m 0 0 c -0.000143163363375 0.0225889038722 -0.0511229173122 0.0263817453414 0.0 0 0.125 0 c 0.163181741456 -0.00763532027861 0.116557940274 0.0534602632067 0.125 0 z",
         "d2widenstyle 0 2 .25 2 2 2 2 4 5 .5 2 0 0 2 3 1 dashes .5 .5"),
        ("contracted-dot",
         "d2path 0 wind m 0 0 c 0.00335264208766 0.0173453560556 0.00459030226313 0.0182303469324 0 0 0.5 0.25 o",
         "d2widenstyle 0 1 0.25 3 2 3 0 4 5 0 .25 0 0 .25 1 1 dashes 0 0.25"),
        ("rotated-dot",
         "d2path 0 wind m 0 0 c -0.0139235271307 -0.00939566765658 0.00527699926564 0.00877101740882 0 0 0.25 0 o",
         "d2widenstyle 0 0.25 0.25 2 2 0 1 4 5 0 0 1 -1 0 3 1 dashes 0 0.25"),
        ("closed-cubic",
         "d2path 0 wind m 0 0 c -0.00145102791322 0.00890905174823 -0.00498181412154 0.00975988285222 0 0 c 0.25 0.5 0.5 -0.5 1 0 z",
         "d2widenstyle 0 1 0.25 3 1 0 0 4 5 0.25 0 1 -1 0 3 1 dashes 0 0.25"),
        ("two-before-line",
         "d2path 0 wind m 0 0 c 0.00717512016275 -0.00282251497264 -0.0076732485357 0.000356860895978 0 0 c -0.00754208062838 -0.019410654567 -0.0142026500792 0.00751066149668 0 0 0.5 0 o",
         "d2widenstyle 0 1 0.125 2 0 1 1 4 5 0.25 1 0 0 1 0 0 dashes 0.25 0.75"),
        ("three-before-diagonal",
         "d2path 0 wind m 0 0 c -0.019173929792 0.0105528356295 0.014362393489 -0.00513534742094 0 0 c -0.00423845102234 -0.00755600491542 0.00155487779391 0.00783073823989 0 0 c -0.0111213642481 0.00416692900446 -0.0085290782861 -0.0202675697318 0 0 0.1875 0.09375 z",
         "d2widenstyle 0 1 0.125 0 2 2 1 4 5 0.25 1 .25 .125 .875 4 -1 dashes 0.25 0.75"),
        ("control-no-leading-curve",
         "d2path 0 wind m 0 0 0.1875 0.09375 z",
         "d2widenstyle 0 0.25 0.25 2 0 2 3 4 5 0.03125 2 0 0 2 0 0 dashes 0.03125 0.03125"),
        ("control-gap-after-start",
         "d2path 0 wind m 0 0 c 0.00281299965311 0.013474058389 -0.0220169747664 0.0165157614649 0 0 1.5 0 o",
         "d2widenstyle 0 1 0.125 0 3 1 0 4 5 0.5000004768371582 0 1 -1 0 3 1 dashes 0.5 0"),
        ("control-painted-start",
         "d2path 0 wind m 0 0 c -0.056275320197 -0.0551424004777 0.049908283675 -0.0234714781586 0 0 0.5 0 o",
         "d2widenstyle 0 1 0.5 0 3 1 3 4 5 0 -1 0 0 1 3 0 dashes 0.5 0.25 0.125 0.25"),
        ("scaled-negative-phase",
         "d2path 0 wind m 0 0 c 0.0314915427522 -0.0165214689801 -0.0126328724706 -0.0253501904322 0 0 0.5 0 o",
         "d2widenstyle 0 0.25 0.5 1 1 2 2 4 5 -4.76837158203125e-07 0 1 -1 0 3 1 dashes 0 0.25"),
        ("scaled-closed-diagonal",
         "d2path 0 wind m 0 0 c -0.0202636571429 0.0444211503911 0.0389831146045 -0.0246179232833 0 0 c -0.0186949177866 -0.00537747955534 0.0134416295509 -0.00263342242545 0 0 1 0.5 z",
         "d2widenstyle 0 2 0.25 2 3 1 1 4 5 0.0312504768371582 .25 0 0 .25 1 1 dashes 0.03125 0.03125"),
        ("scaled-positive-phase",
         "d2path 0 wind m 0 0 c 0.0406149363559 0.00926479670354 -0.0200958302821 0.00814890455537 0 0 c 0.0625 0.125 0.125 -0.125 0.25 0 o",
         "d2widenstyle 0 0.25 0.25 2 1 1 2 4 5 0.0312504768371582 0 1 -1 0 3 1 dashes 0.03125 0.03125"),
        ("scaled-zero-dash",
         "d2path 0 wind m 0 0 c -0.0352980955181 -0.00861802563441 -0.0113676626668 -0.0376087391031 0 0 c -0.0164233740877 -0.0446097254339 0.00295545300684 0.037512820702 0 0 0.1875 0 o",
         "d2widenstyle 0 0.25 0.25 2 2 0 2 4 5 4.76837158203125e-07 .25 0 0 .25 1 1 dashes 0 0.25"),
        ("scaled-closed-cubic",
         "d2path 0 wind m 0 0 c -0.00368626952501 -0.00791450058563 0.00134556725025 0.00495826659094 0 0 c 0.0255760033034 0.000583160051519 0.035448278111 0.0433969432983 0 0 c 0.0110196026404 0.0198846032464 -0.0230970792866 -0.0272051767421 0 0 c 0.0625 0.125 0.125 -0.125 0.25 0 z",
         "d2widenstyle 0 0.25 0.25 0 1 1 3 4 5 -4.76837158203125e-07 .25 0 0 .25 1 1 dashes 0 0.25"),
    ] {
        writeln!(s, "case widen-leading-dash-boundary-{name}
{geometry}
{widen}
end");
    }
    for (name, size, aa, clear, matrix, geometry, draw) in [
        ("first-dot", "14 7", "per", "31 79 113 177", "0.5 0 0 0.5 3 1",
         "d2path 0 wind m 0 0 c 0.0035 0.0045 -0.0005 0.006 0.0 0 0.125 0 z", "d2drawgstyle 0 2 182 79 143 211 0 0 0 0 4 5 .25 dashes .25 .75"),
        ("phase-boundary", "14 7", "per", "31 79 113 177", "0 1 -1 0 1 3",
         "d2path 0 wind m 0 0 c -0.0191918479069 -0.0385865757457 0.0211729766209 -0.000196038471302 0.0 0 0.25 0 c 0.281489713264 -0.0465407455253 0.207815539917 -0.0529259860326 0.25 0 z", "d2drawgstyle 0 1 182 79 143 211 2 2 2 2 4 5 .5 dashes .5 .5"),
        ("closed", "14 7", "per", "31 79 113 177", "0 1 -1 0 1 3",
         "d2path 0 wind m 0 0 c -0.0428410848451 0.00385249383207 -0.000745358697985 -0.0149665594624 0.0 0 2.0 0 c 1.95345134723 -0.0325220937476 1.97533579606 0.0163874162173 2.0 0 o", "d2drawgstyle 0 2 182 79 143 211 1 2 3 2 4 5 .25 dashes .25 0 .5 .25"),
        ("transformed", "7 7", "per", "31 79 113 177", "0.5 0 0 0.5 3 1",
         "d2path 0 wind m 0 0 c 0.0035 0.0045 -0.0005 0.006 0.0 0 1.0 0 o", "d2drawgstyle 0 1 182 79 143 211 3 1 0 1 4 5 .25 dashes .25 0 .5 .25"),
    ] {
        writeln!(s, "case draw-leading-dash-boundary-{name}
d2target {size}
d2aa {aa}
d2clear {clear}
d2dpi 96 96
d2xform {matrix}
{geometry}
{draw}
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 23 191 97 255
d2read
end");
    }
    opacity_mask_quarter_stripes(&mut s, 0);
    fill_mesh_cases(&mut s);
    fill_primitive_cases(&mut s);
    styled_primitive_cases(&mut s);
    opacity_mask_quarter_stripes(&mut s, 4);
    styled_rectangle_cases(&mut s);
    short_rectangle_dash_cases(&mut s);
    point_rectangle_dash_cases(&mut s);
    transformed_point_rectangle_dash_cases(&mut s);
    line_rectangle_dash_cases(&mut s);
    sheared_line_rectangle_dash_cases(&mut s);
    implicit_rectangle_widen_cases(&mut s);
    reflected_rectangle_dash_cases(&mut s);
    line_dash_seam_cases(&mut s);
    curve_dash_seam_cases(&mut s);
    opacity_mask_dyadic_cases(&mut s);
    opacity_mask_dyadic_dpi_cases(&mut s);
    opacity_mask_dyadic_clipped_cases(&mut s);
    opacity_mask_integer_filter_cases(&mut s);
    opacity_mask_fractional_filter_cases(&mut s);
    opacity_mask_world_scale_cases(&mut s);
    opacity_mask_affine_dyadic_cases(&mut s);
    opacity_mask_affine_phase_cases(&mut s);
    opacity_mask_axis_weight_phase_cases(&mut s);
    opacity_mask_affine_weight_phase_cases(&mut s);
    opacity_mask_fine_axis_scale_cases(&mut s);
    opacity_mask_bounded_axis_cases(&mut s);
    tess_centered_pentagon_cases(&mut s);
    tess_centered_tolerance_floor_cases(&mut s);
    tess_centered_curvature_bounds_cases(&mut s);
    tess_centered_curve_vertex_cases(&mut s);
    tess_centered_cancellation_cases(&mut s);
    tess_centered_grid_bounds_cases(&mut s);
    tess_centered_hollow_cubic_vertex_cases(&mut s);
    tess_joined_peak_return_cases(&mut s);
    combine_fixed_rank_one_ellipse_cases(&mut s);
    outline_fixed_rank_one_ellipse_cases(&mut s);
    outline_fixed_rank_one_ellipse_cubic_cases(&mut s);
    outline_fixed_rank_one_ellipse_multiple_cubics_cases(&mut s);
    tess_exact_band_split_cases(&mut s);
    tess_recut_vertical_predecessor_cases(&mut s);
    combine_authored_cubic_split_cases(&mut s);
    tess_tied_band_split_cases(&mut s);
    tess_boundary_exchange_cases(&mut s);
    opacity_mask_finer_axis_cases(&mut s);
    opacity_mask_constant_axis_cases(&mut s);
    opacity_mask_visible_affine_cases(&mut s);
    shared_vertex_geometry_cases(&mut s);
    opacity_mask_affine_mixed_dpi_cases(&mut s);
    tess_recut_right_boundary_cases(&mut s);
    tess_leftward_overlap_cases(&mut s);
    for (name, commands) in [
        ("target-x", "d2target 6 6\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 0 0 3 0 3 2 0 2 z\nd2xform 2e38 0 0 1 0 0\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 0 5 1 6 255 0 0 255\nd2read"),
        ("geometry-y-radial", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m 0 0 3 0 3 2 0 2 z\nd2xf 0 0 1 0 0 2e38 0 0\nd2gradg 0 rad 22 mirror 1 1 0 0 2 1 2 0 255 0 0 255 1 0 255 0 255\nd2xform 1 0 0 1 0 0\nd2fill 0 5 1 6 255 0 0 255\nd2read"),
        ("nested-cancels-companions", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m -9.999999999999999e-26 0 1.9999999999999998e-25 0 1.9999999999999998e-25 3 -9.999999999999999e-26 3 z m 2.7623867863632e+14 1 -1e-25 1 2e-25 3 z m 0.0 1 3e-25 1 3e-25 4 0.0 4 z\nd2xf 0 0 1e+25 0 0 1 1.5 0.25\nd2xf 0 0 0 1 1 0 0 0\nd2gradg 0 rad 22 clamp 1 1 0 0 2 2 2 0 255 0 0 255 1 0 255 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("outside-keeps-companion", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 4.9999999999999996e-26 -1 1.9999999999999998e-25 -1 1.9999999999999998e-25 1 4.9999999999999996e-26 1 z m 1.4728254537045e+14 -4 73641272685226 -1 36820636342613 1 z\nd2xform 1e+25 0 0 1 0.25 0\nd2gradg 0 rad 22 clamp 1 1 0 0 2 2 2 0 255 0 0 255 1 0 255 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("negative-outside-keeps-companion", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m -1.821394182028e+21 -4 -9.1069709101398e+20 -1 -4.5534854550699e+20 1 z m 5e-19 -1 2e-18 -1 2e-18 1 5e-19 1 z\nd2xform 1e+18 0 0 1 0.25 0.25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("inside-guard", "d2target 6 6\nd2aa per\nd2clear 19 55 87 201\nd2path 0 alt m 5.24286e-15 0 4e+19 1 5.24287e-15 3 z m 1e-20 1 3e-20 1 3e-20 3 1e-20 3 z\nd2xform 1e20 0 0 1 0 0\nd2fillg 0 255 255 255 255\nd2read"),
        ("outside-guard", "d2target 6 6\nd2aa per\nd2clear 19 55 87 201\nd2path 0 alt m 5.24288e-15 0 4e+19 1 5.24289e-15 3 z m 1e-20 1 3e-20 1 3e-20 3 1e-20 3 z\nd2xform 1e20 0 0 1 0 0\nd2fillg 0 255 255 255 255\nd2read"),
    ] {
        writeln!(s, "case fill-device-overflow-{name}
{commands}
end");
    }
    opacity_mask_affine_fractional_scale_cases(&mut s);
    opacity_mask_visible_ratio_cases(&mut s);
    opacity_mask_visible_affine_ratio_cases(&mut s);
    opacity_mask_clamped_phase_cases(&mut s);
    opacity_mask_clipped_phase_cases(&mut s);
    opacity_mask_equal_taps_cases(&mut s);
    opacity_mask_color_bounds_cases(&mut s);
    opacity_mask_a8_bounds_cases(&mut s);
    opacity_mask_transparent_brush_cases(&mut s);
    opacity_mask_a8_precision_cases(&mut s);
    for (name, commands) in [
        ("horizontal-cancels", "d2target 6 6\nd2aa aliased\nd2clear 19 55 87 201\nd2path 0 alt m -5.24287999999999971e-15 0 4e+19 1.5 -5.24290000000000006e-15 4 z m 9.99999999999999945e-21 1 3.00000000000000029e-20 1 3.00000000000000029e-20 3 9.99999999999999945e-21 3 z\nd2xform 1e20 0 0 1 0 0\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("vertical-keeps-companion", "d2target 6 6\nd2aa aliased\nd2clear 19 55 87 201\nd2path 0 alt m -5.24287999999999971e-15 0 4e+19 1.5 -5.24290000000000006e-15 4 z m 9.99999999999999945e-21 1 3.00000000000000029e-20 1 3.00000000000000029e-20 3 9.99999999999999945e-21 3 z\nd2xform 0 1e20 1 0 0 0\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("vertical-nested", "d2target 6 6\nd2aa aliased\nd2clear 19 55 87 201\nd2path 0 wind m -262143 5.2430000000000004e-10 -262139 5.24309000000000014e-10 -262141 -4.48090943318532016e+23 z m 2 1.00000000000000008e-15 6 1.00000000000000008e-15 6 2.99999999999999984e-15 2 2.99999999999999984e-15 z\nd2xf 0 0 0.5 0 0 1000000000000000.0 0 0\nd2xf 0 0 1 0 0 1 .25 -.25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("vertical-sheared", "d2target 7 5\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 8440817928492.98242 0.617611798083266272 -5.24323999999999977e-21 1.69877142197782138 10109767966103.2207 1.15685999239021253 -5.24320000000000007e-21 -0.386260972155631599 z m 9.99999999999999895e-27 -1 3.99999999999999958e-26 -1 3.99999999999999958e-26 -4 9.99999999999999895e-27 -4 z m 2.49999999999999974e-27 -0.25 3.24999999999999998e-26 -0.25 3.24999999999999998e-26 -2.75 2.49999999999999974e-27 -2.75 z\nd2xf 0 0 -1e-20 1e+26 -1.0 -1e-12 0 0.25\nd2gradg 0 lin 22 mirror 0 0 1 1 2 0 0 255 0 255 1 255 0 0 255\nd2xform 1 0 0 1 0 0\nd2fill 6 4 7 5 255 0 0 255\nd2read"),
        ("horizontal-sheared", "d2target 7 5\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 1.00580647407399567e+19 1.07752558266092269 -2.09716099999999984e-14 1.42467712704147642 9.68666514357969715e+18 2.80735105867173429 -2.09715199999999988e-14 0.395751428732415533 z m 2.49999999999999986e-21 0.25 3.25000000000000016e-20 0.25 3.25000000000000016e-20 2.75 2.49999999999999986e-21 2.75 z\nd2xf 0 0 1e+20 -1e-20 -1e-12 1.0 0.25 0\nd2gradg 0 lin 22 mirror 0 0 1 1 2 0 0 255 0 255 1 255 0 0 255\nd2xform 1 0 0 1 0 0\nd2fill 6 4 7 5 255 0 0 255\nd2read"),
        ("horizontal-nested", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 2.50000000000000019e-16 0.25 2.5e-15 0.25 2.5e-15 3.25 2.50000000000000019e-16 3.25 z m 1.60424333537555721e+24 -65531.2063043650269 1.60424333537555721e+24 -65519.6268387494274 -4.19430400000000033e-09 -65535 -4.19431700000000033e-09 -65519.2241265561024 1.60424333537555721e+24 -65540.8124845487619 z\nd2xf 0 0 1000000000000000.0 0 0 1 0 0\nd2xf 0 0 1 0 0 1 .375 -.625\nd2gradg 0 lin 22 clamp 0 0 1 2 2 0 255 0 0 255 1 0 255 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
    ] {
        writeln!(s, "case fill-device-straddle-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("target", "d2target 6 6\nd2aa aliased\nd2clear 0 0 0 0\nd2path 0 alt m 1.04857799999999988e-19 208 1.04857599999999992e-19 202 -58972599351374.3906 196 z m 9.99999999999999924e-26 1 2.99999999999999977e-25 1 2.99999999999999977e-25 3 9.99999999999999924e-26 3 z\nd2xform 1e+25 0 0 1 0 0\nd2fillg 0 255 255 255 255\nd2read"),
        ("attached", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m -48742944121581.344 -6.004960344331387 5.2428899999999996e-21 8.1410324481583043 5.2431099999999998e-21 2.274798336846604 -48742944121581.344 5.325302783510903 z m 3.7500000000000001e-27 1 3.1249999999999998e-26 1 3.1249999999999998e-26 3 3.7500000000000001e-27 3 z\nd2xf 0 0 1e+26 0 0 1 0 0\nd2gradg 0 lin 22 clamp 0 0 1 2 2 0 255 0 0 255 1 0 255 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("identity-first", "d2target 6 6\nd2aa aliased\nd2clear 0 0 0 0\nd2path 0 alt m 1.04857799999999988e-19 208 1.04857599999999992e-19 202 -58972599351374.3906 196 z m 9.99999999999999924e-26 1 2.99999999999999977e-25 1 2.99999999999999977e-25 3 9.99999999999999924e-26 3 z\nd2xf 0 0 1.0 0.0 0.0 1.0 0 0\nd2xform 1e+25 0 0 1 0 0\nd2fillg 0 255 255 255 255\nd2read"),
        ("split-target", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 3.7500000000000004e-21 1 3.1250000000000002e-20 1 3.1250000000000002e-20 3 3.7500000000000004e-21 3 z m 4.1943039999999998e-14 -1.1711008100417735 -6.293781924279081e+18 -9.7798631659988349 4.1943069999999999e-14 5.336688584402582 z m 3.0000000000000003e-20 1 4.5000000000000001e-20 1 4.5000000000000001e-20 2 3.0000000000000003e-20 2 z\nd2xf 0 0 1.25e+19 0 0 2 0 0\nd2xform 8.0 0 0 0.5 -.25 .125\nd2gradg 0 rad 22 clamp 1 1 0 0 2 2 2 0 0 255 0 255 1 255 0 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("split-geometry", "d2target 6 6\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 4.1943249999999999e-20 65540.330053740487 4.1943039999999996e-20 65535.353882064293 -5583744947266.2939 65532.363656518792 -5583744947266.2939 65543.352240848209 z m 3.7500000000000001e-27 1 3.1249999999999998e-26 1 3.1249999999999998e-26 3 3.7500000000000001e-27 3 z\nd2xf 0 0 5e+25 0 0 1 0 0\nd2xf 0 0 2.0 0 0 1.0 .375 -.625\nd2gradg 0 lin 22 clamp 0 0 1 2 2 0 255 0 0 255 1 0 255 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("swap-axes", "d2target 6 6\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m 2.0971699999999999e-24 4.0360869366888092 2.0971519999999998e-24 -0.0086372042657393289 -1801023863.9903114 5.2368706500589868 z m 3.7499999999999999e-31 1 3.1249999999999999e-30 1 3.1249999999999999e-30 3 3.7499999999999999e-31 3 z\nd2xf 0 0 0 1.25e+29 1 0 0 0\nd2xf 0 0 0 1.0 8.0 0 .375 -.375\nd2gradg 0 lin 22 clamp 0 0 1 2 2 0 255 0 0 255 1 0 255 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("sheared", "d2target 6 6\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 3.0000000000000003e-20 1 4.5000000000000001e-20 1 4.5000000000000001e-20 2 3.0000000000000003e-20 2 z m -5.589772810215337e+18 -7.7154440103795476 5.24294e-15 0.59013778255982463 5.2428900000000003e-15 4.5636504169762446 z m 3.7500000000000004e-21 1 3.1250000000000002e-20 1 3.1250000000000002e-20 3 3.7500000000000004e-21 3 z\nd2xf 0 0 5e+19 0 .5 1 0 0\nd2xform 2.0 0 -1.0 1.0 .375 .125\nd2gradg 0 rad 22 clamp 1 1 0 0 2 2 2 0 0 255 0 255 1 255 0 0 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
    ] {
        writeln!(s, "case fill-last-stage-overflow-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("target-swap", "d2target 6 6\nd2clear 0 0 0 0\nd2aa aliased\nd2path 0 wind m 4.19430399999999961e-24 -65538.5560139296722 -1902662288.52288032 -65535.7674842585184 -1902662288.52288032 -65535.4309888873031 4.19430600000000008e-24 -65539.8042540050519 z m 9.99999999999999908e-31 1 2.9999999999999999e-30 1 2.9999999999999999e-30 3 9.99999999999999908e-31 3 z\nd2xf 0 0 0 5e+29 2 0 0 0\nd2xform 0 0.5 2.0 0 0 0\nd2fillg 0 255 255 255 255\nd2read"),
        ("positive-y", "d2target 6 6\nd2clear 0 0 0 0\nd2aa per\nd2path 0 alt m 5.24315000000000001e-15 19.0913496478721108 -2.28216225937735639e+19 21.4164357662199265 5.2430000000000002e-15 19.923529555869024 z m 9.99999999999999945e-21 1 3.00000000000000029e-20 1 3.00000000000000029e-20 3 9.99999999999999945e-21 3 z\nd2xf 0 0 0 -2e+20 2 0 0 0\nd2xform 0 0.5 -0.5 0 0 0\nd2fillg 0 255 255 255 255\nd2read"),
        ("nested-flip", "d2target 6 6\nd2aa aliased\nd2clear 19 55 87 201\nd2path 0 alt m 2.49999999999999977e-31 0.375 3.25000000000000027e-30 0.375 3.25000000000000027e-30 3.25 2.49999999999999977e-31 3.25 z m -4395277401.65163136 -65527.9033987336952 5.24321999999999954e-25 -65529.6577866483349 5.24287999999999952e-25 -65534.3145768348259 z\nd2xf 0 0 0 -1e+30 1 0 0 0\nd2xf 0 0 1 0 0 -1 0 0\nd2xform 0 1.0 1.0 0 .375 -.25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("nested-swaps", "d2target 6 6\nd2aa per\nd2clear 19 55 87 201\nd2path 0 wind m 1.99999999999999985e-25 1 3.99999999999999969e-25 1 3.99999999999999969e-25 4 1.99999999999999985e-25 4 z m 5.24317999999999939e-20 -65540.4678803669958 -194348367841112.938 -65535.7303873578712 5.24288999999999941e-20 -65530.1504206935788 z m 2.49999999999999981e-26 0.375 3.24999999999999952e-25 0.375 3.24999999999999952e-25 3.25 2.49999999999999981e-26 3.25 z\nd2xf 0 0 0 2.5e+24 4 0 0 0\nd2xf 0 0 0 1 1 0 0 0\nd2xform 4.0 0 0 0.25 .375 -.25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("identity", "d2target 6 6\nd2aa aliased\nd2clear 19 55 87 201\nd2path 0 wind m -8.91292475003610829e+18 262157.962700381351 5.24287999999999971e-15 262144.957413166587 -8.91292475003610829e+18 262156.699550708581 5.24322999999999981e-15 262150.390136578353 z m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z\nd2xf 0 0 0 1e+20 1 0 0 0\nd2xf 0 0 1 0 0 1 0 0\nd2xform 0 1.0 1.0 0 .375 -.25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
        ("compound", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m -3.57754659351286538e+19 65539.1774524553766 4.19432399999999996e-14 65538.329920741875 4.19431200000000022e-14 65539.5348673384433 z m 3.00000000000000029e-20 1 3.99999999999999978e-20 1 3.99999999999999978e-20 4 3.00000000000000029e-20 4 z\nd2xf 0 0 0 -1e+20 0.5 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0 2.0 -1.0 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
    ] {
        writeln!(s, "case fill-intermediate-y-overflow-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("positive-x-point", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m 5.2428471874999997e-15 1.625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("negative-x-point", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m -5.24287906250000028e-15 1.625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("positive-y-point", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m -2.62142015625000008e-15 524286.65625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("negative-y-point", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m 2.6214501562500002e-15 -524287.40625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("offscreen-area", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m -5.24288500000000039e-15 1.625 -5.24287499999999982e-15 1.625 -5.24287499999999982e-15 3.625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("flat-contour", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m -5.24288500000000039e-15 1.625 -5.24287499999999982e-15 1.625 -5.24286500000000005e-15 1.625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("inside-bound", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m 5.24284687500000015e-15 1.625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("hollow-control", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z h -5.24288500000000039e-15 1.625 -5.24287499999999982e-15 1.625 -5.24287499999999982e-15 3.625 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
    ] {
        writeln!(s, "case fill-aliased-bounds-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("negative-y", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m -1.68749993e-05 1.125 -3.93750015e-05 1.125 -3.93750015e-05 3.375 -1.68749993e-05 3.375 z m 25000 -1e+10 z\nd2xf 0 0 0 -100000 1 0 0.125 0.125\nd2xform -0.25 1 1 0 0 0.25\nd2fillg 0 255 255 255 255\nd2read"),
        ("wide-x-translation", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 8.12500015e-21 0.625 2.31249989e-20 0.625 2.31249989e-20 3.375 8.12500015e-21 3.375 z m 1.00000036e-10 16384.125 z\nd2xf 0 0 0 1.00000002e+20 2 0 0.25 0.5\nd2xform -0.125 0.5 1 0 -0.125 -0.25\nd2fillg 0 255 255 255 255\nd2read"),
        ("wide-x-opposite", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m -1.87500009e-05 1 -4.87500001e-05 1 -4.87500001e-05 3.75 -1.87500009e-05 3.75 z m -9.99999998e+18 16384 z\nd2xf 0 0 0 -100000 2 0 0.5 0.125\nd2xform -0.5 0.5 1 0 0.25 -0.25\nd2fillg 0 255 255 255 255\nd2read"),
        ("positive-y", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 6.56250059e-26 2.75 2.15625021e-25 2.75 2.15625021e-25 4.25 6.56250059e-26 4.25 z m -1.25e-16 1e+10 z\nd2xf 0 0 0 9.99999956e+24 0.25 0 -0.25 -0.25\nd2xform 0.5 4 1 0 -0.125 -0.25\nd2fillg 0 255 255 255 255\nd2read"),
        ("positive-shear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 8.2812503e-06 1.375 2.32812508e-05 1.375 2.32812508e-05 4.125 8.2812503e-06 4.125 z m 9.9999998e+10 16384.875 z\nd2xf 0 0 0 100000 0.25 0 -0.25 -0.25\nd2xform 0.5 4 1 0 -0.125 0.125\nd2fillg 0 255 255 255 255\nd2read"),
        ("offset-shear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m -1.37500004e-20 1.25 -2.87499999e-20 1.25 -2.87499999e-20 4.25 -1.37500004e-20 4.25 z m -4.99999972e-11 -1e+10 z\nd2xf 0 0 0 -1.00000002e+20 1 0 0 -0.25\nd2xform 0.5 1 1 0 0 -0.25\nd2fillg 0 255 255 255 255\nd2read"),
    ] {
        writeln!(s, "case fill-aliased-clipped-companion-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("nested-rounding", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 1.0546875e-17 0.875 8.5546875e-17 0.875 8.5546875e-17 3.875 1.0546875e-17 3.875 z m 2.9999625923802368e-11 120.95438324360447 1.3132429638089557e-11 119.76581134136092 -1.3611293865541154e+23 120.03319370830916 z m 3.0000069803095227e-11 -21.086990471452182 -6.8056469327705769e+22 -20.389707414567479 1.3107463652441199e-11 -19.118781184025309 z\nd2xf 0 0 0 -1e+16 0.5 0 0.125 0.375\nd2xf 0 0 1 0 0 1 -0.25 -0.25\nd2xform 0.25 2.0 -4 0 0.375 0.125\nd2fillg 0 125 85 37 255\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("snap-after-shear", "d2target 7 7\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 1.048609e-14 6.21471269229436896 1.04863899999999996e-14 6.38630863653547731 -7.25583034306736456e+19 5.55534447780970453 z m 1.04861400000000004e-14 -65535.2713077789595 -3.60779320857551299e+19 -65535.7953876161555 1.04860499999999993e-14 -65533.9374069899714 z m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z\nd2xf 0 0 0 -2e+20 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 -0.5 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("positive-scale-compound", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 alt m 1.640625e-30 0.125 3.1640625e-29 0.125 3.1640625e-29 3.125 1.640625e-30 3.125 z m 1.1999929534568741e-23 -99.244690015570427 1.1999929056128842e-23 -100.01019385629353 -5104235199.5779333 -100.51790156361436 z m -3403163748.7319274 65523.477205247538 5.2839452571004166e-24 65525.911360665836 1.2040945689595706e-23 65526.603353126455 z\nd2xf 0 0 0 1e+29 0.5 0 0.125 0.125\nd2xf 0 0 1 0 0 1 0.125 0.375\nd2xform -0.125 2.0 1 0 0.375 -0.25\nd2fillg 0 224 7 46 255\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("negative-scale-compound", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m -6.8056469327705774e+18 -100.97105473897656 1.2002007820273147e-14 -100.23476365727156 5.2450363836873311e-15 -101.66293436656085 z m -5.1042351995779328e+18 118.97298375378577 1.199756437808625e-14 121.93734568748108 5.2406374601448952e-15 118.28324275523495 z m -4.9999999999999997e-21 0.59375 1.9999999999999999e-20 0.59375 1.9999999999999999e-20 3.34375 -4.9999999999999997e-21 3.34375 z\nd2xf 0 0 0 -1e+20 4 0 -0.25 0\nd2xf 0 0 1 0 0 1 0.375 0.125\nd2xform 0.5 0.25 -1 0 -0.25 -0.25\nd2fillg 0 186 239 200 153\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("negative-shear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 7.1874999999999992e-26 0.6875 2.0937499999999998e-25 0.6875 2.0937499999999998e-25 3.4375 7.1874999999999992e-26 3.4375 z m 5.8361928482562214e-20 -65524.048197510994 -51042351995779.328 -65525.987540211041 5.8361913706917561e-20 -65524.639223297316 z m 2.626514476671618e-20 -19.396831352718589 2.6214298271914501e-20 -21.2566234197906 -34031637487319.27 -20.046127740993313 z\nd2xf 0 0 0 -1e+25 2 0 0.375 0.125\nd2xform -0.25 0.5 -2 0 -0.25 0.125\nd2fillg 0 0 79 160 201\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("target-shear", "d2target 6 6\nd2aa aliased\nd2clear 19 55 87 201\nd2path 0 alt m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m -4.72613350002544476e+19 262140.965404033952 5.24290999999999983e-15 262156.367606856045 5.24289000000000028e-15 262142.931913636159 z\nd2xf 0 0 0 1e+20 1 0 0 0\nd2xform .25 1.0 1.0 0 .375 -.25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 5 5 6 6 255 0 0 255\nd2read"),
    ] {
        writeln!(s, "case fill-early-sheared-overflow-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("attached-shear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 1.7187499999999999e-21 1.375 9.8437500000000003e-21 1.375 9.8437500000000003e-21 4.375 1.7187499999999999e-21 4.375 z m 2.9999990731574607e-15 2.1420519371858462 1.3132791531431947e-15 2.2700291114844662 -6.8056469327705774e+18 2.0195581747533651 z\nd2xf 0 0 0 1e+20 2 0 -0.25 0.125\nd2xf 0 0 -0.125 0.5 4 0 0.375 -0.25\nd2fillg 0 227 52 181 153\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("target-snap", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m 1.3749999999999999e-20 -0.125 7.8750000000000002e-20 -0.125 7.8750000000000002e-20 2.625 1.3749999999999999e-20 2.625 z m 2.399980179083265e-14 -19.820916735233588 -6.8056469327705774e+18 -22.098131049886852 1.0485809660667394e-14 -19.033933260688102 z\nd2xf 0 0 0 -1e+20 1 0 0.375 0.375\nd2xform -0.5 1.0 -0.5 0 0.375 0.125\nd2fillg 0 170 214 91 153\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("alternate-shear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m 3.0468750000000002e-17 0.75 1.0546874999999999e-16 0.75 1.0546874999999999e-16 3.5 3.0468750000000002e-17 3.5 z m -5.1042351995779327e+22 41.314772997581606 2.9999773092626151e-11 37.930179815303894 1.310724954900663e-11 41.697158939076552 z\nd2xf 0 0 0 1e+16 1 0 -0.25 -0.25\nd2xf 0 0 1 0 0 1 0.125 0.125\nd2xform 0.25 1.0 4 0 0.125 0.375\nd2fillg 0 128 163 98 201\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("compound", "d2target 7 7\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m 5.24315000000000001e-15 65537.7653494502738 -4.00564671987861832e+19 65535.7678811582955 5.24318999999999991e-15 65539.8710055141128 z m -3.41156117509503345e+19 -15.3762285268434162 5.24307999999999999e-15 -15.4447824974226116 5.24332000000000017e-15 -15.2816742542823718 z\nd2xf 0 0 0 1.25e+19 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform 0.25 0.5 8.0 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("nested-compound", "d2target 7 7\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m -5.81968749919477842e+19 4.80233208396142341 5.24311000000000011e-15 4.52584761893039911 5.24315000000000001e-15 6.49003799194351139 z m 2.49999999999999986e-21 0.375 3.25000000000000016e-20 0.375 3.25000000000000016e-20 3.25 2.49999999999999986e-21 3.25 z m -3.37024008072364155e+19 3.48322881629213121 5.24301999999999975e-15 1.69865757103810999 5.24319999999999969e-15 1.0608458157047318 z\nd2xf 0 0 0 -5e+19 2 0 .125 -.25\nd2xf 0 0 1 0 0 1 .125 -.25\nd2xform -0.25 0.5 -2.0 0 .375 .25\nd2fillg 0 255 255 255 255\nd2xform 1 0 0 1 0 0\nd2fill 6 6 7 7 255 0 0 255\nd2read"),
        ("attached-identity", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m 8.0468749999999993e-21 0.5 1.5546874999999999e-20 0.5 1.5546874999999999e-20 3.5 8.0468749999999993e-21 3.5 z m -1.3611293865541155e+19 -101.57152092466364 1.3108186097512326e-15 -99.400601972489966 1.3108194134827252e-15 -100.68657236029382 z\nd2xf 0 0 0 -1e+20 1 0 0.375 0.375\nd2xf 0 0 1 0 0 1 -0.25 0.375\nd2xf 0 0 0.25 1.0 -4 0 0.375 0.375\nd2xf 0 0 1 0 0 1 0 0\nd2fillg 0 90 144 23 153\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
    ] {
        writeln!(s, "case fill-aa-early-sheared-overflow-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("constant-linear-per", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 1.5000000000000001e-29 1.0625 7.0000000000000006e-29 1.0625 7.0000000000000006e-29 3.5625 1.5000000000000001e-29 3.5625 z m 1.0485724101135614e-23 40.242272877548345 -13611293865.541155 39.737912348642979 2.3999810316021306e-23 38.999295739485426 z\nd2xf 0 0 0 -1e+29 2 0 0.375 0.125\nd2xform 0.125 0.5 -0.5 0 -0.25 -0.25\nd2gradg 0 lin 10 wrap -1 1 5 3 1 0 156 23 165 255 0.75 1 0 0 1 .25 -.25\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("constant-radial-per", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m 6.0819062423683199e-15 65526.368894656043 6.0819022961420703e-15 65523.211913656683 -6.8056469327705774e+18 65525.534227107979 z m 5.1562499999999996e-21 0.5 1.7656249999999999e-20 0.5 1.7656249999999999e-20 3.25 5.1562499999999996e-21 3.25 z\nd2xf 0 0 0 1e+20 1 0 0.125 0.125\nd2xform -0.25 1.0 2 0 0.125 0.125\nd2gradg 0 rad 10 clamp 1 1 0 0 3 2 1 0 32 33 145 153\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("constant-two-stops-linear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 5.2531337534673462e-15 -4.2513869384541927 5.2430062764272488e-15 -1.2605708995801659 -6.8056469327705774e+18 -3.6576122410193506 z m -5.1042351995779328e+18 118.84192840915684 5.2528235514665573e-15 119.82941337736555 5.2426628307864771e-15 120.11768540932798 z m 1.46875e-20 0.375 4.2187499999999998e-20 0.375 4.2187499999999998e-20 2.875 1.46875e-20 2.875 z\nd2xf 0 0 0 1e+20 2 0 0.375 -0.25\nd2xf 0 0 1 0 0 1 0.125 0.125\nd2xform 0.125 0.5 1 0 -0.25 0.125\nd2gradg 0 lin 22 wrap -1 1 5 3 2 0 158 44 225 201 1 158 44 225 201\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("constant-two-stops-radial", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 5.2429669853108831e-11 0.1305155441737309 5.2429826259636404e-11 0.91254818202985044 -5.1042351995779327e+22 2.1438870752411487 z m 3.6250000000000002e-16 0.96875 6.6250000000000002e-16 0.96875 6.6250000000000002e-16 3.46875 3.6250000000000002e-16 3.46875 z\nd2xf 0 0 0 -1e+16 4 0 0 0.125\nd2xf 0 0 1 0 0 1 0.125 0\nd2xform -0.5 0.25 -1 0 -0.25 0\nd2gradg 0 rad 10 wrap 1 1 0 0 3 2 2 0 255 146 45 201 1 255 146 45 201\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("constant-attached-shear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 5.2424520833500258e-24 -100.33332999497541 -13611293865.541155 -99.585846534778256 1.199949579660905e-23 -99.590678190114346 z m 3.1250000000000003e-30 0.875 3.0625000000000002e-29 0.875 3.0625000000000002e-29 3.875 3.1250000000000003e-30 3.875 z\nd2xf 0 0 0 1e+29 1 0 -0.25 0.125\nd2xf 0 0 -0.5 1.0 1 0 0.375 0.375\nd2gradg 0 rad 10 mirror 1 1 0 0 3 2 2 0 49 58 69 255 1 49 58 69 255 0.625 1 0 0 1 .25 -.25\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("constant-brush-rotation", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 alt m -2.7734375000000001e-17 -0.125 4.1015624999999998e-17 -0.125 4.1015624999999998e-17 2.875 -2.7734375000000001e-17 2.875 z m -5.1042351995779327e+22 -65526.665220573326 2.9795192520728458e-11 -65525.643366893288 1.290259273423211e-11 -65525.575045724931 z\nd2xf 0 0 0 1e+16 0.5 0 0 0.375\nd2xf 0 0 1 0 0 1 0.125 0\nd2xf 0 0 -0.25 2.0 4 0 0.125 0.375\nd2gradg 0 rad 10 wrap 1 1 0 0 3 2 1 0 47 74 190 201 1 0 1 -1 0 3 .25\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("fitted-linear", "d2target 8 8\nd2clear 19 55 87 201\nd2aa aliased\nd2path 0 wind m 2.1012511236565077e-10 3.9986565076828278 2.097204176707948e-10 5.0517079478813258 -1.3611293865541154e+23 5.2792417559902702 z m 1.125e-16 0 1.4125e-15 0 1.4125e-15 2.75 1.125e-16 2.75 z\nd2xf 0 0 0 1e+16 1 0 0.375 -0.25\nd2xform -0.25 1.0 0.25 0 0.375 0\nd2gradg 0 lin 10 mirror 0 0 3 0 3 0 126 42 234 255 .375 85 120 220 255 1 240 61 175 255 0.5 1 0 0 1 .25 -.25\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
        ("fitted-radial", "d2target 8 8\nd2clear 19 55 87 201\nd2aa per\nd2path 0 wind m 3.7500000000000004e-21 0.625 3.3750000000000001e-20 0.625 3.3750000000000001e-20 3.125 3.7500000000000004e-21 3.125 z m -3.403163748731927e+18 1.6487848149945132 1.200000490270161e-14 -0.057635080587750132 1.1999973040906699e-14 1.5354546651341474 z m 5.2523532389811755e-15 38.525550941230229 -3.403163748731927e+18 40.584561327411514 5.2523335664272537e-15 39.509178637307848 z\nd2xf 0 0 0 -1e+20 4 0 0 0.375\nd2xf 0 0 0.5 0.25 -1 0 0 0.125\nd2gradg 0 rad 22 clamp 1 0.5 .25 -.375 2.5 3 3 0 167 184 136 153 .375 85 120 220 255 1 240 61 175 255\nd2xform 1 0 0 1 0 0\nd2fill 7 7 8 8 255 0 0 255\nd2read"),
    ] {
        writeln!(s, "case fill-gradient-overflow-{name}
{commands}
end");
    }
    tess_thin_tip_ear_cases(&mut s);
    tess_leftward_closure_cases(&mut s);
    tess_leftward_first_crossing_cases(&mut s);
    tess_shared_row_crossing_cases(&mut s);
    s
}

fn curve_dash_seam_cases(s: &mut String) {
    for (name, commands) in [
        ("collinear-head-cut-before", "d2path 0 alt m 0 2 c 0.0625 2 0.1875 2 0.25 2 0.25 3.0000002 0 3.0000002 z
d2widenstyle 0 1 .25 0 0 0 1 10 5 0.125 0.25 0 0 0.5 5 5 dashes 0.625 0.25"),
        ("collinear-head-cut-after", "d2path 0 alt m 0 2 c 0.0625 2 0.1875 2 0.25 2 0.25 2.999999475 0 2.999999475 z
d2widenstyle 0 1 .25 0 0 0 1 10 5 0.5 0.25 0 0 0.5 5 5 dashes 0.25 1.125"),
        ("collinear-head-exact", "d2path 0 alt m 2 0 c 2.25 0 2.75 0 3 0 3 0.25 2 0.25 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("collinear-head-outside", "d2path 0 alt m 2 0 c 2.2500005 0 2.7500015 0 3.000002 0 3.000002 0.25 2 0.25 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("collinear-tail-cut-before", "d2path 0 alt m 0 2 0.25 2 0.25 3.000000525 0 3.000000525 c 0 2.75000039375 0 2.25000013125 0 2 z
d2widenstyle 0 1 .25 0 0 2 1 10 5 0.5 1 .375 -.25 .75 2 1 dashes 0.25 1.125"),
        ("collinear-tail-cut-after", "d2path 0 alt m 0 2 0.25 2 0.25 3.000000525 0 3.000000525 c 0 2.75000039375 0 2.25000013125 0 2 z
d2widenstyle 0 1 .25 0 0 2 1 10 5 0.5 1 .375 -.25 .75 2 1 dashes 0.25 1.125"),
        ("collinear-tail-exact", "d2path 0 alt m 2 0 3 0 3 0.25 2 0.25 c 2 0.1875 2 0.0625 2 0 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("collinear-tail-outside", "d2path 0 alt m 2 0 3.000002 0 3.000002 0.25 2 0.25 c 2 0.1875 2 0.0625 2 0 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("cubic-tail-dash-near-seam", "d2path 0 alt m 0 0 4 0 4 3 0 3 c -2 2 -2 1 0 0 z
d2widenstyle 0 1 0.25 0 0 2 1 10 5 0.618785560277166 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("cubic-tail-gap-near-seam", "d2path 0 alt m 0 0 4 0 4 3 0 3 c -2 2 -2 1 0 0 z
d2widenstyle 0 1 0.25 0 0 2 1 10 5 0.368786410277165 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("cubic-tail-before-range", "d2path 0 alt m 0 0 4 0 4 3 0 3 c -2 2 -2 1 0 0 z
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.368783560277166 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("cubic-tail-after-range", "d2path 0 alt m 0 0 4 0 4 3 0 3 c -2 2 -2 1 0 0 z
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.368787560277166 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("circle-dash-near-seam", "d2ell 0 1 2 3 3
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.269017883743633 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("circle-gap-near-seam", "d2ell 0 1 2 3 3
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.0190180087436325 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("circle-before-range", "d2ell 0 1 2 3 3
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.0190158837436343 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("circle-after-range", "d2ell 0 1 2 3 3
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.0190198837436313 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("ellipse-dash-near-seam", "d2ell 0 3 1 3 2
d2widenstyle 0 1 0.25 0 0 2 1 10 5 0.326901201723304 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("ellipse-gap-near-seam", "d2ell 0 3 1 3 2
d2widenstyle 0 1 0.25 0 0 2 1 10 5 0.0769010767233045 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("ellipse-before-range", "d2ell 0 3 1 3 2
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.0768990767233042 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("ellipse-after-range", "d2ell 0 3 1 3 2
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.0769030767233048 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("rounded-rectangle-dash-near-seam", "d2rrect 0 -3 -2 4 3 .75 1.5
d2widenstyle 0 1 0.25 0 0 2 1 10 5 0.662635191083414 1 0 0 1 0 0 dashes 0.25 0.5"),
        ("rounded-rectangle-gap-near-seam", "d2rrect 0 -3 -2 4 3 .75 1.5
d2widenstyle 0 1 0.25 0 0 3 1 10 5 0.0376355660834129 1 0 0 1 0 0 dashes 0.125 0.25"),
        ("rounded-rectangle-before-range", "d2rrect 0 -3 -2 4 3 .75 1.5
d2widenstyle 0 1 0.25 0 0 3 1 10 5 0.162633191083415 1 0 0 1 0 0 dashes 0.125 0.25"),
        ("rounded-rectangle-after-range", "d2rrect 0 -3 -2 4 3 .75 1.5
d2widenstyle 0 1 0.25 0 0 0 1 10 5 0.412637191083412 1 0 0 1 0 0 dashes 0.25 0.5"),
    ] {
        writeln!(s, "case curve-dash-seam-{name}\n{commands}\nend");
    }
}

fn line_dash_seam_cases(s: &mut String) {
    for (name, commands) in [
        ("rect-short-gap-at-seam", "d2rect 0 6.0 4.5 14.0 4.5
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform -1 0 0 1 10 2
d2drawrect 6.0 4.5 14.0 4.5 2 227 31 67 211 style 1 0 0 1 2.5 5 -0.5 dashes 0.125 .025
d2flush
d2read"),
        ("aliased-ink-boundary", "d2rect 0 2.6875 -1.375 3.0 -1.375
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 72 144
d2xform -1 0 0 1 10 2
d2drawgstyle 0 1 227 31 67 211 3 1 0 3 0.75 5 4 dashes 0.125 .025
d2flush
d2read"),
        ("aliased-capped-gap", "d2rect 0 5.0 3.625 5.75 3.625
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform -1 .25 .125 1 10 2
d2drawgstyle 0 1.5 227 31 67 211 0 3 3 3 2.5 5 2 dashes 0.125 .025
d2flush
d2read"),
        ("antialiased-oblique-gap", "d2rect 0 1.625 4.0 1.71875 4.0
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .375 -.25 .75 2 1
d2drawgstyle 0 -0.75 227 31 67 211 0 0 1 1 2.5 5 0.5 dashes 0.125 .025
d2flush
d2read"),
        ("flat-ink-reflection", "d2rect 0 2.6875 -1.375 3.0 -1.375
d2widenstyle 0 1 .25 3 1 0 3 0.75 5 4 -0.75 0.0 0.0 1.5 7.5 3.0 dashes 0.125 .025"),
        ("capped-gap-reflection", "d2rect 0 5.0 3.625 5.75 3.625
d2widenstyle 0 1.5 .25 0 3 3 3 2.5 5 2 -1.25 0.0 0.0 1.5 12.5 3.0 dashes 0.125 .025"),
        ("capped-gap-oblique", "d2rect 0 1.625 4.0 1.71875 4.0
d2widenstyle 0 -0.75 .25 0 0 1 1 2.5 5 0.5 1.0 0.375 -0.25 0.75 2.0 1.0 dashes 0.125 .025"),
        ("horizontal-gap-before", "d2rect 0 2 0 3.2499998 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("horizontal-gap-exact", "d2rect 0 2 0 3.25 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("horizontal-gap-after", "d2rect 0 2 0 3.250000475 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("horizontal-gap-outside", "d2rect 0 2 0 3.250002 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("horizontal-ink-before", "d2rect 0 2 0 3.2499998 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("horizontal-ink-exact", "d2rect 0 2 0 3.25 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("horizontal-ink-after", "d2rect 0 2 0 3.250000475 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("horizontal-ink-outside", "d2rect 0 2 0 3.250002 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("horizontal-ink-starts-in-gap", "d2rect 0 2 0 3.250000475 0
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.5 1 0 0 1 0 0 dashes 0.25 1.125"),
        ("vertical-gap-after", "d2rect 0 0 2 0 3.250000475
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("vertical-ink-before", "d2rect 0 0 2 0 3.2499998
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 .375 -.25 .75 2 1 dashes 0.25 1"),
        ("vertical-ink-after", "d2rect 0 0 2 0 3.250000475
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.5 1 .375 -.25 .75 2 1 dashes 0.25 1.125"),
        ("implicit-h-gap-success", "d2rect 0 0 0 0.00625 0
d2widenstyle 0 1 .25 3 3 3 1 2.5 5 0.1375 dashes 0.125 0.025"),
        ("implicit-h-ink-success", "d2rect 0 0 0 0.137499625 0
d2widenstyle 0 1 .25 3 3 3 1 2.5 5 0.0 dashes 0.125 0.025"),
        ("implicit-v-gap-success", "d2rect 0 0 0 0 0.00625
d2widenstyle 0 1 .25 3 3 3 1 2.5 5 0.1375 dashes 0.125 0.025"),
        ("implicit-v-ink-success", "d2rect 0 0 0 0 0.293749625
d2widenstyle 0 1 .25 3 3 3 1 2.5 5 0.1375 dashes 0.125 0.025"),
        ("rectangle-gap-near-end", "d2rect 0 2 0 3.000000475 0.25
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("rectangle-dash-near-end", "d2rect 0 0 2 0.25 3.000000475
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 .375 -.25 .75 2 1 dashes 0.25 1"),
        ("rectangle-dash-near-end-starting-in-gap", "d2rect 0 0 2 0.25 3.000000475
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.5 1 .375 -.25 .75 2 1 dashes 0.25 1.125"),
        ("rectangle-dash-exactly-at-end", "d2rect 0 2 0 3 0.25
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("rectangle-dash-outside-tolerance", "d2rect 0 0 2 0.25 3.000002
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("path-gap-near-end", "d2path 0 alt m 2 0 3.000000475 0 3.000000475 0.25 2 0.25 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("path-dash-near-end", "d2path 0 alt m 0 2 0.25 2 0.25 3.000000475 0 3.000000475 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 .375 -.25 .75 2 1 dashes 0.25 1"),
        ("path-dash-near-end-starting-in-gap", "d2path 0 alt m 0 2 0.25 2 0.25 3.000000475 0 3.000000475 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.5 1 .375 -.25 .75 2 1 dashes 0.25 1.125"),
        ("path-dash-exactly-at-end", "d2path 0 alt m 2 0 3 0 3 0.25 2 0.25 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("path-dash-outside-tolerance", "d2path 0 alt m 0 2 0.25 2 0.25 3.000002 0 3.000002 z
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 0 0 1 0 0 dashes 0.25 1"),
        ("open-path-dash-near-end", "d2path 0 alt m 0 2 0.25 2 0.25 3.000000475 0 3.000000475 0 2 o
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.25 1 .375 -.25 .75 2 1 dashes 0.25 1"),
        ("open-path-gap-near-end", "d2path 0 alt m 2 0 3.000000475 0 3.000000475 0.25 2 0.25 2 0 o
d2widenstyle 0 1 .25 0 0 3 1 10 5 0.125 1 0 0 1 0 0 dashes 0.625 0.25"),
        ("triangle", "d2path 0 alt m 0 0 3 0 0 4 z
d2widenstyle 0 1 .25 1 0 2 0 2.5 5 0.1249985 1 0 0 1 0 0 dashes 0.125 0.25"),
        ("oblique-quadrilateral", "d2path 0 alt m 2 1 5 5 1 8 -2 4 z
d2widenstyle 0 0.75 .25 1 0 0 1 2.5 5 0.333334333333336 1.5 0 0 1.25 1 -1 dashes 0.125 0.25"),
        ("concave-polygon", "d2path 0 alt m 1 1 3 1 3 3 4 3 4 4 1 4 z
d2widenstyle 0 0.75 .25 1 0 1 2 2.5 5 1.250001 1 0 0 1 0 0 dashes 0.75 0.75"),
        ("retraced-polygon", "d2path 0 alt m 2 2 3 2 2 2 2 -1 0 -1 0 2 z
d2widenstyle 0 0.75 .25 1 0 2 3 2.5 5 1.249999 1 0 0 1 0 0 dashes 0.75 0.75"),
    ] {
        writeln!(s, "case line-dash-seam-{name}\n{commands}\nend");
    }
}

fn reflected_rectangle_dash_cases(s: &mut String) {
    for (name, commands) in [
        ("widen-reflect-x-horizontal", "d2rect 0 1.9375 1.0625 0.9375 1.0625
d2widenstyle 0 0.25 0.125 0 3 0 0 1.375 1 1.5 -1 0 0 1 10 2"),
        ("widen-reflect-x-vertical", "d2rect 0 -0.0625 4.4375 -0.0625 14.4375
d2widenstyle 0 1 0.25 0 0 2 2 1.375 3 0 -1 0 0 1 10 2"),
        ("widen-reflect-y-horizontal", "d2rect 0 1.9375 1.0625 0.9375 1.0625
d2widenstyle 0 0.25 0.125 0 3 0 0 1.375 1 1.5 1 0 0 -1 10 2"),
        ("widen-reflect-y-vertical", "d2rect 0 -0.0625 4.4375 -0.0625 14.4375
d2widenstyle 0 1 0.25 0 0 2 2 1.375 3 0 1 0 0 -1 10 2"),
        ("widen-oblique-reflect-horizontal", "d2rect 0 1.9375 1.0625 0.9375 1.0625
d2widenstyle 0 0.25 0.125 0 3 0 0 1.375 1 1.5 -1 .25 .125 1 10 2"),
        ("widen-oblique-reflect-vertical", "d2rect 0 -0.0625 4.4375 -0.0625 14.4375
d2widenstyle 0 1 0.25 0 0 2 2 1.375 3 0 -1 .25 .125 1 10 2"),
        ("widen-swap-axes-horizontal", "d2rect 0 2.875 -0.3125 3.0 -0.3125
d2widenstyle 0 0.25 0.5 1 3 3 0 1 1 0.125 0 .75 1 0 10 2"),
        ("widen-swap-axes-vertical", "d2rect 0 -0.0625 4.4375 -0.0625 14.4375
d2widenstyle 0 1 0.25 0 0 2 2 1.375 3 0 0 .75 1 0 10 2"),
        ("widen-positive-shear-horizontal", "d2rect 0 5.6875 0.0 5.71875 0.0
d2widenstyle 0 0.125 0.25 3 0 0 2 2.5 5 2 1 .375 -.25 .75 2 1 dashes 0 1 .5 .5"),
        ("widen-positive-shear-vertical", "d2rect 0 2.5 5.875 2.5 6.875
d2widenstyle 0 6.25 0.5 3 0 0 2 1 4 4 1 .375 -.25 .75 2 1"),
        ("draw-reflect-x-horizontal", "d2rect 0 1.8125 -0.1875 2.125 -0.1875
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 72 144
d2xform -1 0 0 1 10 2
d2drawgstyle 0 2 227 31 67 211 2 0 1 1 10 4 -0.5
d2flush
d2read"),
        ("draw-reflect-x-vertical", "d2rect 0 4.9375 -1.4375 4.9375 -1.34375
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform -1 0 0 1 10 2
d2drawgstyle 0 0.125 227 31 67 211 1 0 0 3 1.375 4 -0.5
d2flush
d2read"),
        ("draw-reflect-y-horizontal", "d2rect 0 3.4375 4.5625 3.46875 4.5625
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 0 0 -1 1 10
d2drawgstyle 0 0.25 227 31 67 211 3 1 0 0 2.5 2 -0.5
d2flush
d2read"),
        ("draw-reflect-y-vertical", "d2rect 0 4.1875 6.5625 4.1875 3.1875
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1 0 0 -1 1 10
d2drawgstyle 0 0.25 227 31 67 211 1 2 1 1 1 3 0.125
d2flush
d2read"),
        ("draw-oblique-reflect-horizontal", "d2rect 0 1.8125 -0.1875 2.125 -0.1875
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 72 144
d2xform -1 .25 .125 1 10 2
d2drawgstyle 0 2 227 31 67 211 2 0 1 1 10 4 -0.5
d2flush
d2read"),
        ("draw-oblique-reflect-vertical", "d2rect 0 5.375 1.4375 5.375 3.4375
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform -1 .25 .125 1 10 2
d2drawgstyle 0 0.25 227 31 67 211 1 3 0 3 2.5 2 8
d2flush
d2read"),
        ("draw-swap-axes-horizontal", "d2rect 0 3.4375 4.5625 3.46875 4.5625
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 0 .75 1 0 1 2
d2drawgstyle 0 0.25 227 31 67 211 3 1 0 0 2.5 2 -0.5
d2flush
d2read"),
        ("draw-swap-axes-vertical", "d2rect 0 1.875 5.21875 1.875 5.125
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 0 .75 1 0 1 2
d2drawgstyle 0 3.375 227 31 67 211 2 0 1 1 2.5 3 2
d2flush
d2read"),
        ("draw-positive-shear-horizontal", "d2rect 0 1.8125 -0.1875 2.125 -0.1875
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1 .375 -.25 .75 2 1
d2drawgstyle 0 2 227 31 67 211 2 0 1 1 10 4 -0.5
d2flush
d2read"),
        ("draw-positive-shear-vertical", "d2rect 0 0.375 -0.5625 0.375 -0.25
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .375 -.25 .75 2 1
d2drawrect 0.375 -0.5625 0.375 -0.25 6.25 227 31 67 211 style 2 2 2 3 0.75 1 -0.5
d2flush
d2read"),
    ] {
        writeln!(s, "case reflected-rectangle-dash-{name}\n{commands}\nend");
    }
}

fn implicit_rectangle_widen_cases(s: &mut String) {
    for (name, commands) in [
        ("vertical-crosses-corner", "d2rect 0 -0.625 0.625 -0.625 1.625
d2widenstyle 0 1 0.125 3 1 3 0 1.375 4 8"),
        ("vertical-crosses-corner-identity", "d2rect 0 -0.625 0.625 -0.625 1.625
d2widenstyle 0 1 0.125 3 1 3 0 1.375 4 8 1 0 0 1 0 0"),
        ("horizontal-crosses-corner", "d2rect 0 0.5 0.4375 0.8125 0.4375
d2widenstyle 0 0.75 0.5 3 0 0 3 1 4 1.5"),
        ("horizontal-crosses-corner-identity", "d2rect 0 0.5 0.4375 0.8125 0.4375
d2widenstyle 0 0.75 0.5 3 0 0 3 1 4 1.5 1 0 0 1 0 0"),
        ("vertical-negative-phase", "d2rect 0 3.6875 -1.0 3.6875 7.0
d2widenstyle 0 0.125 0.5 0 0 0 3 1 2 -12"),
        ("vertical-leading-zero-dash", "d2rect 0 1.625 4.25 1.625 4.125
d2widenstyle 0 -0.75 0.125 2 1 2 0 1.375 5 0 dashes 0 1 .5 .5"),
        ("horizontal-short-period", "d2rect 0 -0.875 2.875 7.125 2.875
d2widenstyle 0 0.25 0.25 2 2 1 3 0.75 5 1 dashes 0.125 .025"),
        ("horizontal-gap-at-corner", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2widenstyle 0 2 0.25 1 0 3 2 0.75 2 2"),
        ("horizontal-gap-at-corner-identity", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2widenstyle 0 2 0.25 1 0 3 2 0.75 2 2 1 0 0 1 0 0"),
        ("vertical-gap-at-corner", "d2rect 0 5.9375 5.625 5.9375 7.625
d2widenstyle 0 0.125 0.5 0 2 0 1 0.75 2 1"),
        ("horizontal-custom-gap", "d2rect 0 3.375 0.625 5.375 0.625
d2widenstyle 0 6.25 0.5 1 0 3 2 0.75 5 4 dashes 0 1 .5 .5"),
        ("dash-ends-at-corner", "d2rect 0 1 3 4 3
d2widenstyle 0 1 .25 0 0 0 0 10 1 0"),
        ("dash-crosses-corner", "d2rect 0 1 3 3.875 3
d2widenstyle 0 1 .25 0 0 0 0 10 1 0"),
        ("dash-starts-at-corner", "d2rect 0 1 3 3 3
d2widenstyle 0 1 .25 0 0 0 0 10 1 3"),
        ("seam-crosses-zero-side", "d2rect 0 1 3 3 3
d2widenstyle 0 1 .25 0 0 0 0 10 1 1"),
        ("zero-pattern-horizontal", "d2rect 0 1 4 6 4
d2widenstyle 0 2 .25 0 0 2 0 10 5 -3 dashes 0 -0 0"),
        ("zero-pattern-horizontal-identity", "d2rect 0 1 4 6 4
d2widenstyle 0 2 .25 0 0 2 0 10 5 -3 1 0 0 1 0 0 dashes 0 -0 0"),
        ("zero-pattern-vertical", "d2rect 0 4 1 4 7
d2widenstyle 0 3 .25 0 0 2 2 10 5 -3 dashes 0 -0 0"),
        ("zero-pattern-vertical-identity", "d2rect 0 4 1 4 7
d2widenstyle 0 3 .25 0 0 2 2 10 5 -3 1 0 0 1 0 0 dashes 0 -0 0"),
        ("zero-pattern-oblique", "d2rect 0 4 1 4 7
d2widenstyle 0 1.5 .25 0 0 2 1 10 5 -3 1 .375 -.25 .75 2 1 dashes 0 -0 0"),
        ("zero-pattern-width-zero", "d2rect 0 4 1 4 7
d2widenstyle 0 0 .25 0 0 2 2 10 5 -3 dashes 0 -0 0"),
        ("zero-pattern-small-pen", "d2rect 0 4 1 4 7
d2widenstyle 0 0.001 .25 0 0 2 2 10 5 -3 1 0 0 1 0 0 dashes 0 -0 0"),
        ("attached-translation", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2xf 1 0 1 0 0 1 .25 .75
d2widenstyle 1 2 0.25 1 0 3 2 0.75 2 2"),
        ("attached-scale", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2xf 1 0 2 0 0 .5 .75 1
d2widenstyle 1 2 0.25 1 0 3 2 0.75 2 2"),
        ("attached-rotation-crosses-corner", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2xf 1 0 0 1 -1 0 11 2
d2widenstyle 1 2 0.25 1 0 3 2 0.75 2 2"),
        ("attached-shear", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2xf 1 0 1 .25 -.125 1 .25 .75
d2widenstyle 1 2 0.25 1 0 3 2 0.75 2 2"),
        ("attached-rotation-gap-at-corner", "d2rect 0 0.8125 0.125 1.8125 0.125
d2xf 1 0 0 1 -1 0 11 2
d2widenstyle 1 0.125 0.25 2 0 2 2 0.75 4 -0.5"),
        ("attached-rotation-explicit-world", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2xf 1 0 0 1 -1 0 11 2
d2widenstyle 1 2 0.25 1 0 3 2 0.75 2 2 1 .375 -.25 .75 2 1"),
        ("attached-reflection", "d2rect 0 1.4375 4.0625 3.4375 4.0625
d2xf 1 0 -1 0 0 1 11 2
d2widenstyle 1 2 0.25 1 0 3 2 0.75 2 2"),
        ("zero-pattern-draw-h", "d2rect 0 2.8125 1.25 3.0625 1.25
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1.25 0 0 .75 1 2
d2drawgstyle 0 0.375 227 31 67 211 2 0 2 2 1.5 5 -1.25 dashes 0 -0
d2flush
d2read"),
        ("zero-pattern-draw-attached-rotation", "d2rect 0 2.8125 1.25 3.0625 1.25
d2xf 1 0 0 1 -1 0 11 2
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1.25 0 0 .75 1 2
d2drawgstyle 1 0.375 227 31 67 211 2 0 2 2 1.5 5 -1.25 dashes 0 -0
d2flush
d2read"),
        ("zero-pattern-draw-v", "d2rect 0 0.84375 0.75 0.84375 3.875
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 0 1 -1 0 12 1
d2drawgstyle 0 2.625 227 31 67 211 2 2 2 1 10 5 0.75 dashes 0 0 0
d2flush
d2read"),
        ("zero-pattern-reflected-world-horizontal", "d2rect 0 1.90625 1.25 9.15625 1.25
d2widenstyle 0 0.375 0.5 3 1 3 1 10 5 2.0 -1 0 0 1 10 2 dashes 0"),
        ("zero-pattern-reflected-world-vertical", "d2rect 0 2.84375 -0.25 2.84375 0.5
d2widenstyle 0 0.125 0.25 2 2 1 2 1.25 5 -1.875 -1 0 0 1 10 2 dashes 0"),
    ] {
        writeln!(s, "case implicit-rectangle-widen-{name}\n{commands}\nend");
    }
}

fn sheared_line_rectangle_dash_cases(s: &mut String) {
    for (name, commands) in [
        ("shear-contour-1", "d2target 18 16
d2aa per
d2xform 1 .125 -.25 1 4 4
d2rect 0 0 0 0.125 0
d2widenstyle 0 0.25 .25 1 2 2 0 10 1 -0.5 1 .125 -.25 1 4 4
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 1 -0.5
d2read"),
        ("shear-contour-121", "d2target 18 16
d2aa per
d2xform 1 .125 -.25 1 4 4
d2rect 0 0 0 0.125 0
d2widenstyle 0 0.25 .25 1 2 2 0 10 3 -0.5 1 .125 -.25 1 4 4
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 3 -0.5
d2read"),
        ("shear-contour-181", "d2target 18 16
d2aa per
d2xform 1 .125 -.25 1 4 4
d2rect 0 0 0 0.125 0
d2widenstyle 0 0.25 .25 1 2 2 0 10 4 -0.5 1 .125 -.25 1 4 4
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 4 -0.5
d2read"),
        ("shear-contour-3601", "d2target 18 16
d2aa per
d2xform 1 .125 -.25 1 4 4
d2rect 0 0 0 0 0.125
d2widenstyle 0 0.25 .25 1 2 2 0 10 1 -0.5 1 .125 -.25 1 4 4
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 1 -0.5
d2read"),
        ("shear-contour-3673", "d2target 18 16
d2aa per
d2xform 1 .125 -.25 1 4 4
d2rect 0 0 0 0 0.125
d2widenstyle 0 0.25 .25 1 2 2 0 10 2 0 1 .125 -.25 1 4 4
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 2 0
d2read"),
        ("shear-contour-3721", "d2target 18 16
d2aa per
d2xform 1 .125 -.25 1 4 4
d2rect 0 0 0 0 0.125
d2widenstyle 0 0.25 .25 1 2 2 0 10 3 -0.5 1 .125 -.25 1 4 4
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 3 -0.5
d2read"),
        ("shear-horizontal-draw-1", "d2rect 0 5.9375 0.375 13.9375 0.375
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .375 -.25 .75 2 1
d2drawrect 5.9375 0.375 13.9375 0.375 3.375 227 31 67 211 style 1 2 3 3 2.5 3 8
d2flush
d2read"),
        ("shear-horizontal-draw-2", "d2rect 0 1.25 -1.0625 9.25 -1.0625
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .375 -.25 .75 2 1
d2drawgstyle 0 6.25 227 31 67 211 1 2 1 0 1 4 8
d2flush
d2read"),
        ("shear-horizontal-widen-1", "d2rect 0 1.875 0.0 1.96875 0.0
d2widenstyle 0 6.25 0.25 3 1 3 3 1.375 4 1.5 1 .375 -.25 .75 2 1"),
        ("shear-vertical-draw-1", "d2rect 0 5.9375 -1.375 5.9375 -1.0625
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1 .375 -.25 .75 2 1
d2drawgstyle 0 2 227 31 67 211 3 1 3 1 1.375 3 1
d2flush
d2read"),
        ("shear-vertical-draw-2", "d2rect 0 1.875 4.53125 1.875 4.5
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform .75 -.125 .5 .625 1 4
d2drawgstyle 0 6.25 227 31 67 211 3 1 2 1 1 5 8 dashes 0 2
d2flush
d2read"),
        ("shear-vertical-widen-1", "d2rect 0 -0.625 0.625 -0.625 1.625
d2widenstyle 0 1 0.125 3 1 3 0 1.375 4 8 .75 -.125 .5 .625 1 4"),
    ] {
        writeln!(s, "case line-rectangle-dash-{name}
{commands}
end");
    }
}

fn line_rectangle_dash_cases(s: &mut String) {
    for (name, commands) in [
        ("horizontal-widen-1", "d2rect 0 0.5 0.4375 0.8125 0.4375
d2widenstyle 0 0.75 0.5 3 0 0 3 1 4 1.5 .25 0 0 2 4 3"),
        ("horizontal-widen-2", "d2rect 0 2.1875 5.9375 2.3125 5.9375
d2xf 1 0 2 0 0 .5 .75 1
d2widenstyle 1 -0.75 0.5 0 3 0 0 0.75 1 4 0 1 -1 0 12 1"),
        ("horizontal-widen-3", "d2rect 0 1.125 2.6875 1.21875 2.6875
d2widenstyle 0 3.375 0.5 1 3 0 1 0.75 4 8 1 0 0 1 1 1"),
        ("horizontal-draw-per-1", "d2rect 0 5.125 -0.1875 1.75 -0.1875
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .375 -.25 .75 2 1
d2drawgstyle 0 0.125 227 31 67 211 2 2 3 0 10 5 -0.5 dashes 0.125 .025
d2flush
d2read"),
        ("horizontal-draw-per-2", "d2rect 0 6.125 0.5 4.125 0.5
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1.25 0 0 .75 1 2
d2drawrect 6.125 0.5 4.125 0.5 3.375 227 31 67 211 style 1 2 1 0 0.75 1 0.125
d2flush
d2read"),
        ("horizontal-draw-aliased-1", "d2rect 0 0.875 1.25 -0.5 1.25
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform -1 0 0 1.25 13 1
d2drawgstyle 0 2 227 31 67 211 2 2 1 0 1.375 1 8
d2flush
d2read"),
        ("horizontal-draw-aliased-2", "d2rect 0 2.75 3.5 3.75 3.5
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .375 -.25 .75 2 1
d2drawgstyle 0 2 227 31 67 211 1 1 1 3 1 1 0.125
d2flush
d2read"),
        ("vertical-widen-1", "d2rect 0 3.6875 -1.0 3.6875 7.0
d2widenstyle 0 0.125 0.5 0 0 0 3 1 2 -12 1 0 0 1 1 1"),
        ("vertical-widen-2", "d2rect 0 1.625 4.25 1.625 4.125
d2widenstyle 0 -0.75 0.125 2 1 2 0 1.375 5 0 1.25 0 0 .75 1 2 dashes 0 1 .5 .5"),
        ("vertical-widen-3", "d2rect 0 2.375 2.75 2.375 4.125
d2widenstyle 0 6.25 0.5 3 1 1 2 0.75 1 4 0 -1 1 0 1 12"),
        ("vertical-draw-per-1", "d2rect 0 1.3125 5.25 1.3125 5.5625
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 0 -1 1 0 1 12
d2drawgstyle 0 3.375 227 31 67 211 2 1 3 2 1 5 -12 dashes 0 1 .5 .5
d2flush
d2read"),
        ("vertical-draw-per-2", "d2rect 0 1.5625 -0.46875 1.5625 -0.5
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform .25 0 0 2 4 3
d2drawgstyle 0 6.25 227 31 67 211 2 1 3 2 0.75 3 2
d2flush
d2read"),
        ("vertical-draw-aliased-1", "d2rect 0 2.8125 3.875 2.8125 3.90625
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1.25 0 0 .75 1 2
d2drawgstyle 0 6.25 227 31 67 211 0 3 3 3 1 3 1
d2flush
d2read"),
        ("vertical-draw-aliased-2", "d2rect 0 1.125 2.3125 1.125 2.0
d2target 18 16
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 0 -1 1 0 1 12
d2drawrect 1.125 2.3125 1.125 2.0 3.375 227 31 67 211 style 3 1 2 3 0.75 1 0.125
d2flush
d2read"),
        ("direct-rectangle", "d2rect 0 1.375 4.1875 1.375 4.28125
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1 0 0 1 1 1
d2drawrect 1.375 4.1875 1.375 4.28125 1 227 31 67 211 style 1 1 1 2 1.375 3 2
d2flush
d2read"),
        ("attached-scale", "d2rect 0 1.9375 3.875 1.9375 3.96875
d2xf 1 0 2 0 0 .5 .75 1
d2widenstyle 1 6.25 0.25 3 2 0 2 1.375 4 1.5 1 0 0 1 1 1"),
        ("negative-width", "d2rect 0 -0.1875 6.625 -0.1875 5.875
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1.25 0 0 .75 1 2
d2drawgstyle 0 -0.75 227 31 67 211 2 3 0 2 2.5 4 2
d2flush
d2read"),
        ("custom-dash", "d2rect 0 3.4375 3.375 3.4375 4.75
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 0 1 -1 0 12 1
d2drawgstyle 0 -0.75 227 31 67 211 2 3 1 1 10 5 4 dashes 1 2 .5
d2flush
d2read"),
        ("rotated-target", "d2rect 0 0.75 2.875 0.75 15.875
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 0 -1 1 0 1 12
d2drawgstyle 0 1.5 227 31 67 211 3 0 2 1 2.5 5 -0.5 dashes 0 1 .5 .5
d2flush
d2read"),
        ("inner-clip", "d2rect 0 4.5625 3.375 4.59375 3.375
d2target 18 16
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .375 -.25 .75 2 1
d2clip 0 .5 11 11 per
d2drawrect 4.5625 3.375 4.59375 3.375 0.25 227 31 67 211 style 3 3 2 1 1 4 8
d2unclip
d2flush
d2read"),
        ("terminal-gap-252", "d2target 18 16
d2aa per
d2xform 1 0 0 1 4 4
d2rect 0 0 0 0.125 0
d2widenstyle 0 0.25 .25 1 2 2 0 10 5 0 1 0 0 1 4 4 dashes 0 0.75 .25 1.5
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 5 0 dashes 0 0.75 .25 1.5
d2read"),
        ("terminal-gap-253", "d2target 18 16
d2aa per
d2xform 1 .125 -.25 1 4 4
d2rect 0 0 0 0.125 0
d2widenstyle 0 0.25 .25 1 2 2 0 10 5 0 1 .125 -.25 1 4 4 dashes 0 0.75 .25 1.5
d2drawgstyle 0 0.25 255 255 255 255 1 2 2 0 10 5 0 dashes 0 0.75 .25 1.5
d2read"),
    ] {
        writeln!(s, "case line-rectangle-dash-{name}
{commands}
end");
    }
}

fn transformed_point_rectangle_dash_cases(s: &mut String) {
    for (name, commands) in [
        ("quarter-turn-draw", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2xform 1 0 0 1 .125 .25
d2rect 0 4.48 -3.72 4.48 -3.72
d2xf 1 0 0 1 -1 0 12 0
d2drawgstyle 1 1.5 227 31 67 211 2 0 2 2 1.25 1 4
d2flush
d2read"),
        ("quarter-turn-widen", "d2rect 0 -4.2 -3.8 -4.2 -3.8
d2xf 1 0 0 1 -1 0 12 0
d2widenstyle 1 2.625 0.5 0 0 0 3 1.25 4 2"),
        ("swap-axes-draw", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2xform 1 0 0 1 0 0
d2rect 0 -0.64 -0.44 -0.64 -0.44
d2xf 1 0 0 1 1 0 1 1
d2drawgstyle 1 -3 227 31 67 211 2 1 0 0 1.5 2 2
d2flush
d2read"),
        ("swap-axes-widen", "d2rect 0 1.92 2.96 1.92 2.96
d2xf 1 0 0 1 1 0 1 1
d2widenstyle 1 1.5 0.125 3 0 2 2 1.25 5 0 dashes 0 0"),
        ("reflect-x-draw", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2xform 1 0 0 1 0 0
d2rect 0 2.72 4.72 2.72 4.72
d2xf 1 0 -1 0 0 1 12 0
d2drawgstyle 1 1.5 227 31 67 211 1 0 3 3 1.25 5 3.875 dashes 0 0
d2flush
d2read"),
        ("reflect-x-widen", "d2rect 0 0.52 7.12 0.52 7.12
d2xf 1 0 -1 0 0 1 12 0
d2widenstyle 1 -3 0.25 0 0 2 1 0.75 5 4 1 .25 -.125 .75 1 1 dashes 1 2"),
        ("reflect-both-draw", "d2target 16 13
d2aa aliased
d2clear 21 61 93 201
d2xform 0 1 -1 0 12 0
d2rect 0 5.56 7.04 5.56 7.04
d2xf 1 0 -1.25 0 0 -.75 12 8
d2xf 2 1 1 0 0 1 .125 .25
d2drawgstyle 2 -3 227 31 67 211 3 3 1 0 10 4 1
d2flush
d2read"),
        ("reflect-both-widen", "d2rect 0 1.48 -4.8 1.48 -4.8
d2xf 1 0 -1.25 0 0 -.75 12 8
d2widenstyle 1 -3 0.125 2 3 2 3 1.5 4 2"),
        ("zero-axis-draw", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2xform 1 0 0 1 .125 .25
d2rect 0 4.88 5.44 4.88 5.44
d2xf 1 0 0 0 0 .75 6 0
d2drawgstyle 1 2.625 227 31 67 211 0 2 1 3 1.25 3 2
d2flush
d2read"),
        ("zero-axis-widen", "d2rect 0 5.92 4.76 5.92 4.76
d2xf 1 0 0 0 0 .75 6 0
d2widenstyle 1 0.125 0.5 2 1 1 3 1.25 1 1"),
        ("shear-control-draw", "d2target 16 13
d2aa aliased
d2clear 21 61 93 201
d2xform 1 0 0 1 0 0
d2rect 0 -4.88 -1.44 -4.88 -1.44
d2xf 1 0 1 .125 -.25 1 .625 1.25
d2drawgstyle 1 0.875 227 31 67 211 3 2 0 3 10 2 1
d2flush
d2read"),
        ("shear-control-widen", "d2rect 0 -4.12 6.6 -4.12 6.6
d2xf 1 0 1 .125 -.25 1 .625 1.25
d2widenstyle 1 0.875 0.125 2 2 0 2 0.75 3 1 1 0 0 1 0 0"),
        ("zero-linear-draw", "d2target 16 13
d2aa per
d2xform 1 0 0 1 0 0
d2rect 0 2.25 4.125 2.25 4.125
d2xf 1 0 0 0 0 0 6 7
d2drawgstyle 1 1.5 255 255 255 255 0 0 2 0 10 5 0 dashes 1 2
d2read"),
        ("zero-linear-widen", "d2rect 0 2.25 4.125 2.25 4.125
d2xf 1 0 0 0 0 0 6 7
d2widenstyle 1 1.5 .25 0 0 2 0 10 5 0 1 0 0 1 0 0 dashes 1 2"),
        ("zero-swapped-axis-draw", "d2target 16 13
d2aa per
d2xform 1 0 0 1 0 0
d2rect 0 2.25 4.125 2.25 4.125
d2xf 1 0 0 .75 0 0 6 7
d2drawgstyle 1 1.5 255 255 255 255 0 0 2 0 10 5 0 dashes 1 2
d2read"),
        ("zero-swapped-axis-widen", "d2rect 0 2.25 4.125 2.25 4.125
d2xf 1 0 0 .75 0 0 6 7
d2widenstyle 1 1.5 .25 0 0 2 0 10 5 0 1 0 0 1 0 0 dashes 1 2"),
        ("normal-round-nan", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 0.25 0x7fc00000 0 0 2 2 10 5 0 1 0 0 1 0 0 dashes 1 2"),
        ("normal-round-minimum", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 0.25 0x358637bd 0 0 2 2 10 5 0 1 0 0 1 0 0 dashes 1 2"),
        ("small-pen-round-nan", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 7.9e-09 0x7fc00000 0 0 2 2 10 5 0 2 0 0 .75 0 0 dashes 1 2"),
        ("small-pen-round-minimum", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 7.9e-09 0x358637bd 0 0 2 2 10 5 0 2 0 0 .75 0 0 dashes 1 2"),
        ("small-pen-bevel-nan", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 7.9e-09 0x7fc00000 0 0 2 1 10 5 0 2 0 0 .75 0 0 dashes 1 2"),
        ("small-pen-bevel-minimum", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 7.9e-09 0x358637bd 0 0 2 1 10 5 0 2 0 0 .75 0 0 dashes 1 2"),
        ("zero-pattern-round-nan", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 0.25 0x7fc00000 0 0 2 2 10 5 0 1 0 0 1 0 0 dashes 0 0"),
        ("zero-pattern-round-minimum", "d2rect 0 4.0 4 4.0 4
d2widenstyle 0 0.25 0x358637bd 0 0 2 2 10 5 0 1 0 0 1 0 0 dashes 0 0"),
    ] {
        writeln!(s, "case transformed-point-dash-{name}
{commands}
end");
    }
}

fn point_rectangle_dash_cases(s: &mut String) {
    for (name, commands) in [
        ("null-active-1", "d2rect 0 5.75 1.375 5.75 1.375
d2widenstyle 0 1.25 1 0 2 2 2 1.375 5 4 dashes 0 2"),
        ("null-active-2", "d2rect 0 0.5 5.25 0.5 5.25
d2widenstyle 0 2 0.25 3 0 2 1 1.375 5 -3.25 dashes 0.03125 .046875"),
        ("null-gap-1", "d2rect 0 5.875 1.125 5.875 1.125
d2xf 1 0 1 0 0 1 .375 .625
d2widenstyle 1 2 0.0625 2 3 0 0 10 5 1 dashes 0 2"),
        ("null-gap-2", "d2rect 0 -1.0 5.125 -1.0 5.125
d2widenstyle 0 1.25 0.5 0 0 0 2 1.375 3 4.5"),
        ("world-miter", "d2rect 0 3.875 5.875 3.875 5.875
d2widenstyle 0 0.75 0.125 3 3 3 0 10 3 -1024 1 .015625 -.25 .75 .625 1.625"),
        ("world-bevel", "d2rect 0 1.75 5.375 1.75 5.375
d2widenstyle 0 -1.625 0.125 2 2 0 1 1 1 0 1 .015625 -.25 .75 .625 1.625"),
        ("world-round", "d2rect 0 -0.875 4.75 -0.875 4.75
d2widenstyle 0 0.75 0.5 2 1 0 2 1 1 1 -1 0 0 .75 12 1"),
        ("world-miter-or-bevel", "d2rect 0 3.125 0.25 3.125 0.25
d2widenstyle 0 -1.625 0.0625 1 1 2 3 0.75 2 1024 1 .015625 -.25 .75 .625 1.625"),
        ("world-singular", "d2rect 0 3.25 3.125 3.25 3.125
d2widenstyle 0 -0.375 0.5 1 3 3 2 1 1 4.5 .5 .5 .5 .5 1 1"),
        ("direct-per-1", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1 .375 -.125 .75 2 0
d2drawrect 2.75 -0.25 2.75 -0.25 3.625 227 31 67 211 style 0 1 3 2 0.75 3 1
d2flush
d2read"),
        ("direct-per-2", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1 .125 -.125 1 0 0
d2drawrect 4.5 1.75 4.5 1.75 2 227 31 67 211 style 0 2 2 0 1.375 4 1024
d2flush
d2read"),
        ("geometry-per-1", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .015625 -.25 .75 .625 1.625
d2rect 0 4.75 1.0 4.75 1.0
d2drawgstyle 0 -0.375 227 31 67 211 3 3 3 3 0.75 5 1024 dashes 1 -1
d2flush
d2read"),
        ("geometry-per-2", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .015625 -.25 .75 .625 1.625
d2rect 0 5.75 0.625 5.75 0.625
d2drawgstyle 0 2 227 31 67 211 3 3 1 1 1 2 -1024
d2flush
d2read"),
        ("direct-aliased-1", "d2target 16 13
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .125 -.125 1 0 0
d2drawrect 2.25 5.0 2.25 5.0 3.625 227 31 67 211 style 3 3 3 0 1.375 2 0
d2flush
d2read"),
        ("direct-aliased-2", "d2target 16 13
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .015625 -.25 .75 .625 1.625
d2drawrect 3.875 1.125 3.875 1.125 3.625 227 31 67 211 style 1 2 3 0 10 4 1.5
d2flush
d2read"),
        ("geometry-aliased-1", "d2target 16 13
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .375 -.125 .75 2 0
d2rect 0 3.5 0.875 3.5 0.875
d2drawgstyle 0 3.625 227 31 67 211 0 3 0 0 1.375 5 4.5 dashes 1 -1
d2flush
d2read"),
        ("geometry-aliased-2", "d2target 16 13
d2aa aliased
d2clear 21 61 93 201
d2dpi 72 144
d2xform 1 .125 -.125 1 0 0
d2rect 0 4.0 6.0 4.0 6.0
d2drawgstyle 0 3.625 227 31 67 211 1 3 0 1 2.5 3 2
d2flush
d2read"),
        ("attached-geometry-1", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 2 0 0 .5 .25 .25
d2rect 0 5.25 1.125 5.25 1.125
d2xf 1 0 1 0 0 1 .375 .625
d2drawgstyle 1 -1.625 227 31 67 211 0 2 0 0 0.75 5 -1024 dashes 0 2
d2flush
d2read"),
        ("attached-geometry-2", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .125 -.125 1 0 0
d2rect 0 1.0 3.0 1.0 3.0
d2xf 1 0 .5 0 0 2 .75 .25
d2drawgstyle 1 0.75 227 31 67 211 3 0 3 0 0.75 2 -1024
d2flush
d2read"),
        ("zero-pattern-widen-null-1", "d2rect 0 5.125 3.75 5.125 3.75
d2widenstyle 0 1.25 0.5 0 2 1 1 1 5 1.5 dashes 0 0"),
        ("zero-pattern-widen-null-2", "d2rect 0 5.5 5.625 5.5 5.625
d2widenstyle 0 0.125 1 2 2 3 3 1.375 5 4.5 dashes 0 0"),
        ("zero-pattern-widen-world-1", "d2rect 0 5.5 4.625 5.5 4.625
d2widenstyle 0 -1.625 1 3 1 0 3 1 5 4.5 1 .125 -.125 1 0 0 dashes 0 0"),
        ("zero-pattern-widen-world-2", "d2rect 0 -1.0 5.75 -1.0 5.75
d2widenstyle 0 1.25 0.125 1 2 2 0 1 5 4.5 0 1 -1 0 11 0 dashes 0 0"),
        ("zero-pattern-draw-world-1", "d2target 16 13
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .375 -.125 .75 2 0
d2drawrect -0.625 5.0 -0.625 5.0 2 227 31 67 211 style 0 0 0 3 1 5 1 dashes 0 0
d2flush
d2read"),
        ("zero-pattern-draw-world-2", "d2target 16 13
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .015625 -.25 .75 .625 1.625
d2rect 0 2.875 -0.125 2.875 -0.125
d2drawgstyle 0 0.75 227 31 67 211 2 2 2 1 2.5 5 4 dashes 0 0
d2flush
d2read"),
        ("phase-dash-2_0", "d2rect 0 6 6 6 6
d2widenstyle 0 2 .25 0 0 0 0 10 1 2.0 1 0 0 1 0 0"),
        ("phase-dash-2_015625", "d2rect 0 6 6 6 6
d2widenstyle 0 2 .25 0 0 0 0 10 1 2.015625 1 0 0 1 0 0"),
        ("phase-dot-2_0", "d2rect 0 6 6 6 6
d2widenstyle 0 2 .25 0 0 0 0 10 2 2.0 1 0 0 1 0 0"),
        ("phase-dot-2_015625", "d2rect 0 6 6 6 6
d2widenstyle 0 2 .25 0 0 0 0 10 2 2.015625 1 0 0 1 0 0"),
        ("phase-custom-odd-3_0", "d2rect 0 6 6 6 6
d2widenstyle 0 2 .25 0 0 0 0 10 5 3.0 1 0 0 1 0 0 dashes 1 2 0.5"),
        ("phase-custom-odd-3_015625", "d2rect 0 6 6 6 6
d2widenstyle 0 2 .25 0 0 0 0 10 5 3.015625 1 0 0 1 0 0 dashes 1 2 0.5"),
    ] {
        writeln!(s, "case point-rectangle-dash-{name}
{commands}
end");
    }
}

fn short_rectangle_dash_cases(s: &mut String) {
    for (name, commands) in [
        ("widenstyle-horizontal-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0 1 -1 0 8 3
d2rect 0 0 1.625 0.015625 1.62890625
d2widenstyle 0 6 0.25 1 2 3 1 2 4 .25 0 1 -1 0 8 3"),
        ("widenstyle-horizontal-2", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0 1 -1 0 8 3
d2rect 0 4.125 1.625 6.5 1.626953125
d2widenstyle 0 0.25 0.25 1 2 2 2 10 1 .5 0 1 -1 0 8 3"),
        ("drawgstyle-horizontal-1", "d2target 20 18
d2aa aliased
d2clear 21 61 93 201
d2xform -1 .125 .5 1.25 9 4
d2rect 0 0 4.875 6.5 4.8750152587890625
d2drawgstyle 0 0.5 227 31 67 211 2 1 1 3 1.5 5 -.75 dashes 0 2
d2flush
d2read"),
        ("drawgstyle-horizontal-2", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0 1 -1 0 8 3
d2rect 0 0 4.875 0.375 4.87890625
d2drawgstyle 0 1 227 31 67 211 1 2 3 1 2 4 .25
d2flush
d2read"),
        ("widenstyle-vertical-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0.9375 .4375 -.078125 -.5 4 6
d2rect 0 0 1.625 0.001953125 2.625
d2widenstyle 0 0.0625 0.125 0 1 2 0 10 3 .5 0.9375 .4375 -.078125 -.5 4 6"),
        ("widenstyle-vertical-2", "d2target 20 18
d2aa aliased
d2clear 21 61 93 201
d2xform 1 .25 -.25 1 4 3
d2rect 0 0 0.375 0.001953125 2.75
d2widenstyle 0 0.25 0.125 2 1 1 3 1.5 5 -.75 1 .25 -.25 1 4 3 dashes 1 2 .5 1.5"),
        ("drawgstyle-vertical-1", "d2target 20 18
d2aa aliased
d2clear 21 61 93 201
d2xform -1 .125 .5 1.25 9 4
d2rect 0 0 1.625 0.00390625 1.640625
d2drawgstyle 0 1 227 31 67 211 2 1 1 3 1.5 5 -.75 dashes .015625 .02
d2flush
d2read"),
        ("drawgstyle-vertical-2", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 1 .25 -.25 1 4 3
d2rect 0 2.625 4.875 2.62890625 4.890625
d2drawgstyle 0 6 227 31 67 211 2 2 2 2 10 5 1 dashes 1 2 .5 1.5
d2flush
d2read"),
        ("direct-1", "d2target 26 20
d2aa per
d2clear 21 61 93 201
d2dpi 120 96
d2xform 1.25 -0.4375 -0.4375 0.625 5.2 4.3125
d2drawrect 12.0 4.8125 4.25 4.812500953674316 1.5 102 147 46 115 style 3 2 1 1 1.25 3 3.0
d2flush
d2read"),
        ("direct-2", "d2target 26 20
d2aa per
d2clear 21 61 93 201
d2dpi 120 96
d2xform 1.25 -0.4375 -0.4375 0.625 5.2 4.3125
d2drawrect 12.0 4.8125 4.25 4.8125152587890625 1.5 102 147 46 115 style 3 2 1 1 1.25 3 3.0
d2flush
d2read"),
        ("widenstyle-move-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0.9375 .4375 -.078125 -.5 4 6
d2rect 0 0 1.625 0.001953125 2.625
d2xf 1 0 1 0 0 1 .25 .125
d2widenstyle 1 0.0625 0.125 0 1 2 0 10 3 .5 0.9375 .4375 -.078125 -.5 4 6"),
        ("widenstyle-move-2", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0 1 -1 0 8 3
d2rect 0 0 1.625 0.015625 1.62890625
d2xf 1 0 1 0 0 1 .25 .125
d2widenstyle 1 6 0.25 1 2 3 1 2 4 .25 0 1 -1 0 8 3"),
        ("drawgstyle-move-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 1 .25 -.25 1 4 3
d2rect 0 2.625 4.875 2.62890625 4.890625
d2xf 1 0 1 0 0 1 .25 .125
d2drawgstyle 1 6 227 31 67 211 2 2 2 2 10 5 1 dashes 1 2 .5 1.5
d2flush
d2read"),
        ("drawgstyle-move-2", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform -1 .125 .5 1.25 9 4
d2rect 0 2.625 4.875 2.626953125 11.375
d2xf 1 0 1 0 0 1 .25 .125
d2drawgstyle 1 0.125 227 31 67 211 1 2 3 1 2 4 .25
d2flush
d2read"),
        ("widenstyle-scale-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0 1 -1 0 8 3
d2rect 0 0 1.625 0.015625 1.62890625
d2xf 1 0 2 0 0 .5 0 0
d2widenstyle 1 6 0.25 1 2 3 1 2 4 .25 0 1 -1 0 8 3"),
        ("widenstyle-scale-2", "d2target 20 18
d2aa aliased
d2clear 21 61 93 201
d2xform 0.9375 .4375 -.078125 -.5 4 6
d2rect 0 2.625 0.375 2.6875 0.390625
d2xf 1 0 2 0 0 .5 0 0
d2widenstyle 1 0.25 0.25 1 2 3 1 2 4 .25 0.9375 .4375 -.078125 -.5 4 6"),
        ("drawgstyle-scale-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform -1 .125 .5 1.25 9 4
d2rect 0 2.625 4.875 2.626953125 11.375
d2xf 1 0 2 0 0 .5 0 0
d2drawgstyle 1 0.125 227 31 67 211 1 2 3 1 2 4 .25
d2flush
d2read"),
        ("drawgstyle-scale-2", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 1 0 0 1 4 3
d2rect 0 1.5 1.625 1.501953125 2.0
d2xf 1 0 2 0 0 .5 0 0
d2drawgstyle 1 0.125 227 31 67 211 2 1 1 3 1.5 5 -.75 dashes .015625 .02
d2flush
d2read"),
        ("path-threshold-1", "d2target 20 18
d2aa aliased
d2clear 21 61 93 201
d2xform .25 0 0 4 4 2
d2path 0 alt m 0 4.875 0.000244140625 4.875 0.000244140625 11.375 0 11.375 z
d2widenstyle 0 3.375 0.125 0 1 2 0 10 3 .5 .25 0 0 4 4 2"),
        ("rrect-threshold-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 1 0 0 1 4 3
d2rrect 0 4.125 4.875 4.12890625 5.875 0 0
d2widenstyle 0 1.5 0.25 2 2 2 2 10 5 1 1 0 0 1 4 3 dashes 1 2 .5 1.5"),
        ("widenstyle-skew-threshold-1", "d2target 20 18
d2aa per
d2clear 21 61 93 201
d2xform 0.9375 .4375 -.078125 -.5 4 6
d2rect 0 0 1.625 0.001953125 2.625
d2xf 1 0 1 .125 -.25 1 0 0
d2widenstyle 1 0.0625 0.125 0 1 2 0 10 3 .5 0.9375 .4375 -.078125 -.5 4 6"),
        ("drawgstyle-skew-threshold-1", "d2target 20 18
d2aa aliased
d2clear 21 61 93 201
d2xform -1 .125 .5 1.25 9 4
d2rect 0 0 1.625 0.00390625 1.640625
d2xf 1 0 1 .125 -.25 1 0 0
d2drawgstyle 1 1 227 31 67 211 2 1 1 3 1.5 5 -.75 dashes .015625 .02
d2flush
d2read"),
    ] {
        writeln!(s, "case short-rectangle-dash-{name}
{commands}
end");
    }
}

fn styled_rectangle_cases(s: &mut String) {
    for (name, commands) in [
        ("explicit-default-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1 .25 -.25 1 1 -1
d2clip .25 .5 9.75 8.5 per
d2drawrect 6.0 6.125 7.375 7.0 5 255 255 255 255 style 0 0 0 0 10 0 0
d2unclip
d2flush
d2read"),
        ("explicit-default-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .25 -.25 1 1 -1
d2drawrect 5.25 -0.5 -1.0 0.375 5 54 96 246 255 style 0 0 0 0 10 0 0
d2flush
d2read"),
        ("round-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2drawrect 0 0 8 8 2.5 54 96 246 255 style 2 2 2 2 10 0 0
d2flush
d2read"),
        ("round-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform -1 .125 .5 1.25 10 0
d2clip .25 .5 9.75 8.5 per
d2drawrect 2.5 6.875 7.75 2.375 2.5 255 255 255 255 style 2 2 2 2 10 0 0
d2unclip
d2flush
d2read"),
        ("bevel-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .25 -.25 1 1 -1
d2drawrect 2.5 3.25 11 8.25 2.5 227 31 67 211 style 1 1 1 1 10 0 0
d2flush
d2read"),
        ("bevel-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform -1 .125 .5 1.25 10 0
d2drawrect 11 8 1 2 .125 227 31 67 211 style 1 1 1 1 10 0 0
d2flush
d2read"),
        ("low-miter-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2clip .25 .5 9.75 8.5 per
d2drawrect 2.5 3.25 11 8.25 .75 54 96 246 255 style 0 0 0 0 1 0 0
d2unclip
d2flush
d2read"),
        ("low-miter-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1 .25 -.25 1 1 -1
d2drawrect 11 8 1 2 -.75 54 96 246 255 style 0 0 0 0 1 0 0
d2flush
d2read"),
        ("miter-or-bevel-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1.25 0 0 .75 0 1
d2drawrect 2.5 3.25 11 8.25 12 227 31 67 211 style 3 1 0 3 1.5 0 0
d2flush
d2read"),
        ("miter-or-bevel-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 0 1 -1 0 12 0
d2drawrect 11 8 1 2 .125 255 255 255 255 style 3 1 0 3 1.5 0 0
d2flush
d2read"),
        ("dash-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .25 -.25 1 1 -1
d2drawrect 1.375 7.0 5.25 9.0 .125 255 255 255 255 style 1 2 2 2 10 1 .5
d2flush
d2read"),
        ("dash-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 0 1 -1 0 12 0
d2drawrect 11 8 1 2 12 227 31 67 211 style 1 2 2 2 10 1 .5
d2flush
d2read"),
        ("dot-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1.25 0 0 .75 0 1
d2clip .25 .5 9.75 8.5 per
d2drawrect 2.5 3.25 11 8.25 12 54 96 246 255 style 3 1 1 3 1.5 2 -1.25
d2unclip
d2flush
d2read"),
        ("dot-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform -1 .125 .5 1.25 10 0
d2drawrect 11 8 1 2 12 255 255 255 255 style 3 1 1 3 1.5 2 -1.25
d2flush
d2read"),
        ("custom-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1.25 0 0 .75 0 1
d2drawrect 0 0 8 8 .125 255 255 255 255 style 2 1 1 3 1.5 5 -.75 dashes 1 2 .5 1.5
d2flush
d2read"),
        ("custom-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2clip .25 .5 9.75 8.5 per
d2drawrect 11 8 1 2 -.75 54 96 246 255 style 2 1 1 3 1.5 5 -.75 dashes 1 2 .5 1.5
d2unclip
d2flush
d2read"),
        ("dash-dot-dot-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 0 0 1 0 0
d2drawrect 0 0 8 8 2.5 54 96 246 255 style 1 2 3 1 2 4 .25
d2flush
d2read"),
        ("dash-dot-dot-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 0 0 1 0 0
d2drawrect 11 8 1 2 2.5 227 31 67 211 style 1 2 3 1 2 4 .25
d2flush
d2read"),
        ("zero-pattern-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 144 72
d2xform 0 1 -1 0 12 0
d2drawrect 2.5 3.25 11 8.25 5 255 255 255 255 style 2 2 2 2 10 5 1 dashes 0 0
d2flush
d2read"),
        ("zero-pattern-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1.25 0 0 .75 0 1
d2drawrect 11 8 1 2 5 255 255 255 255 style 2 2 2 2 10 5 1 dashes 0 0
d2flush
d2read"),
        ("dash-dot-aliased", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .25 -.25 1 1 -1
d2drawrect 0 0 8 8 5 227 31 67 211 style 0 1 2 0 10 3 .5
d2flush
d2read"),
        ("dash-dot-reversed", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform -1 .125 .5 1.25 10 0
d2clip .25 .5 9.75 8.5 per
d2drawrect 6.75 6.75 7.375 0.25 12 255 255 255 255 style 0 1 2 0 10 3 .5
d2unclip
d2flush
d2read"),
        ("collapsed-point", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .25 -.25 1 1 -1
d2drawrect 2 3 2 3 5 227 31 67 211 style 2 2 2 2 10 0 0
d2flush
d2read"),
        ("collapsed-width", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 0 1 -1 0 12 0
d2drawrect 3 3 3 7 5 54 96 246 255 style 1 1 1 1 10 0 0
d2flush
d2read"),
        ("collapsed-height", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1 .25 -.25 1 1 -1
d2drawrect 4 5 9 5 .75 54 96 246 255 style 0 0 0 0 10 0 0
d2flush
d2read"),
        ("bad-cap", "d2target 14 12
d2clear 21 61 93 201
d2drawrect 2.5 3.25 11 8.25 1 99 83 65 199 style 4 0 0 0 10 0 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("bad-join", "d2target 14 12
d2clear 21 61 93 201
d2drawrect 2.5 3.25 11 8.25 1 99 83 65 199 style 0 0 0 4 10 0 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("missing-dashes", "d2target 14 12
d2clear 21 61 93 201
d2drawrect 2.5 3.25 11 8.25 1 99 83 65 199 style 0 0 0 0 10 5 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("negative-dash", "d2target 14 12
d2clear 21 61 93 201
d2drawrect 2.5 3.25 11 8.25 1 99 83 65 199 style 0 0 0 0 10 5 0 dashes -1 2
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
    ] {
        writeln!(s, "case draw-rect-style-{name}
{commands}
end");
    }
}

fn styled_primitive_cases(s: &mut String) {
    for (name, commands) in [
        ("ellipse-explicit-default", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1 0 0 1 0 0
d2drawell 6 5 3.125 3.125 .25 255 255 255 255 style 0 0 0 0 10 0 0
d2flush
d2read"),
        ("ellipse-solid-round", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .25 -.25 1 1 -1
d2drawell 6 5 3.125 3.125 .75 255 255 255 255 style 2 2 2 2 10 0 0
d2flush
d2read"),
        ("ellipse-dash-round-cap", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 0 1 -1 0 11 .25
d2drawell 5 5 0 0 3 54 96 246 255 style 1 2 2 2 10 1 .5
d2flush
d2read"),
        ("ellipse-dot-flat-cap", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 0 0 1 0 0
d2drawell 5 5 0 0 .25 54 96 246 255 style 3 1 0 3 1.5 2 -1.25
d2flush
d2read"),
        ("ellipse-custom-dashes", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 .25 -.25 1 1 -1
d2clip .25 .5 10.75 10.5 per
d2drawell 4 4 -2 2 3 255 255 255 255 style 2 1 1 3 1.5 5 -.75 dashes 1 2 .5 1.5
d2unclip
d2flush
d2read"),
        ("ellipse-dash-dot-dot-triangle-cap", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform -1 .125 .5 1.25 10 0
d2clip .25 .5 10.75 10.5 per
d2drawell -1.5 4 6 2 3 227 31 67 211 style 1 2 3 1 2 4 .25
d2unclip
d2flush
d2read"),
        ("ellipse-all-zero-dashes", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1.25 0 0 .75 0 1
d2clip .25 .5 10.75 10.5 per
d2drawell 4 4 -2 2 .75 255 255 255 255 style 2 2 2 2 10 5 1 dashes 0 0
d2unclip
d2flush
d2read"),
        ("ellipse-dash-dot", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1.25 0 0 .75 0 1
d2clip .25 .5 10.75 10.5 per
d2drawell 6 5 3.125 3.125 3 227 31 67 211 style 0 1 2 0 10 3 .5
d2unclip
d2flush
d2read"),
        ("ellipse-zero-radius", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2drawell 6 5 0 3 3 54 96 246 255 style 1 2 2 2 10 1 .5
d2flush
d2read"),
        ("ellipse-bad-cap", "d2target 12 10
d2clear 21 61 93 201
d2drawell 6 5 3.125 3.125 2 255 0 0 255 style 4 0 0 0 10 0 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("ellipse-bad-join", "d2target 12 10
d2clear 21 61 93 201
d2drawell 6 5 3.125 3.125 2 255 0 0 255 style 0 0 0 4 10 0 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("ellipse-missing-dashes", "d2target 12 10
d2clear 21 61 93 201
d2drawell 6 5 3.125 3.125 2 255 0 0 255 style 0 0 0 0 10 5 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("ellipse-negative-dash", "d2target 12 10
d2clear 21 61 93 201
d2drawell 6 5 3.125 3.125 2 255 0 0 255 style 0 0 0 0 10 5 0 dashes -1 2
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("rounded-explicit-default", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1 0 0 1 0 0
d2clip .25 .5 10.75 10.5 per
d2drawrrect 3 3 3 3 3 3 4.625 227 31 67 211 style 0 0 0 0 10 0 0
d2unclip
d2flush
d2read"),
        ("rounded-solid-round", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .25 -.25 1 1 -1
d2drawrrect 2 3 10 9 3 0 1 54 96 246 255 style 2 2 2 2 10 0 0
d2flush
d2read"),
        ("rounded-dash-round-cap", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 0 1 -1 0 11 .25
d2drawrrect 2 3 10 9 0 2 4.625 54 96 246 255 style 1 2 2 2 10 1 .5
d2flush
d2read"),
        ("rounded-dot-flat-cap", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 120 144
d2xform 1 0 0 1 0 0
d2drawrrect 2 3 10 9 0 2 2.5 255 255 255 255 style 3 1 0 3 1.5 2 -1.25
d2flush
d2read"),
        ("rounded-custom-dashes", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 120 144
d2xform 0 1 -1 0 11 .25
d2clip .25 .5 10.75 10.5 per
d2drawrrect 1 2 9 6 -3 1 2.5 54 96 246 255 style 2 1 1 3 1.5 5 -.75 dashes 1 2 .5 1.5
d2unclip
d2flush
d2read"),
        ("rounded-dash-dot-dot-triangle-cap", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform -1 .125 .5 1.25 10 0
d2drawrrect 2.5 3.25 11 8.25 2.25 1.25 1 255 255 255 255 style 1 2 3 1 2 4 .25
d2flush
d2read"),
        ("rounded-all-zero-dashes", "d2target 14 12
d2aa per
d2clear 21 61 93 201
d2dpi 144 72
d2xform 1 0 0 1 0 0
d2drawrrect 1 2 9 6 -3 1 1 227 31 67 211 style 2 2 2 2 10 5 1 dashes 0 0
d2flush
d2read"),
        ("rounded-dash-dot", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2drawrrect 2 3 10 9 3 0 2.5 255 255 255 255 style 0 1 2 0 10 3 .5
d2flush
d2read"),
        ("rounded-reversed-bounds", "d2target 14 12
d2aa aliased
d2clear 21 61 93 201
d2dpi 96 96
d2xform 1 .25 -.25 1 1 -1
d2drawrrect 11 8 1 2 2 3 3 255 255 255 255 style 2 1 1 3 1.5 5 -.75 dashes 1 2 .5 1.5
d2flush
d2read"),
        ("rounded-bad-cap", "d2target 12 10
d2clear 21 61 93 201
d2drawrrect 2.5 3.25 11 8.25 2.25 1.25 2 255 0 0 255 style 4 0 0 0 10 0 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("rounded-bad-join", "d2target 12 10
d2clear 21 61 93 201
d2drawrrect 2.5 3.25 11 8.25 2.25 1.25 2 255 0 0 255 style 0 0 0 4 10 0 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("rounded-missing-dashes", "d2target 12 10
d2clear 21 61 93 201
d2drawrrect 2.5 3.25 11 8.25 2.25 1.25 2 255 0 0 255 style 0 0 0 0 10 5 0
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
        ("rounded-negative-dash", "d2target 12 10
d2clear 21 61 93 201
d2drawrrect 2.5 3.25 11 8.25 2.25 1.25 2 255 0 0 255 style 0 0 0 0 10 5 0 dashes -1 2
d2fill 2 2 3 3 255 255 255 255
d2flush
d2read"),
    ] {
        writeln!(s, "case draw-primitive-style-{name}
{commands}
end");
    }
}

fn fill_primitive_cases(s: &mut String) {
    for (name, commands) in [
        ("ellipse-aliased", "d2target 11 7
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2fillell -0.875 0.375 7.00000190735 7 51 26 113 192
d2flush
d2read"),
        ("ellipse-per", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2dpi 96 96
d2xform -1 0 0 1 3 0
d2fillell 5.375 7.5 1.125 1.125 255 31 77 128
d2flush
d2read"),
        ("ellipse-zero-radius", "d2target 11 7
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 144
d2xform -1 0 0 1 3 0
d2clip .25 .5 5 6 aliased
d2fillell 0.875 1.125 0 3.125 251 51 183 251
d2unclip
d2flush
d2read"),
        ("ellipse-negative-radius", "d2target 13 11
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 96
d2xform 1 0 0 1 0 0
d2clip .5 -.5 4.25 5.5 per
d2fillell 0.625 -2.875 7 -1.5 51 26 113 192
d2unclip
d2flush
d2read"),
        ("ellipse-per-negative", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2dpi 96 96
d2xform .25 0 0 .5 1 .5
d2clip .5 -.5 4.25 5.5 per
d2fillell 7.875 5.125 -1.5 -1.5 255 31 77 128
d2unclip
d2flush
d2read"),
        ("rounded-aliased", "d2target 13 11
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 96
d2xform 1 .25 -.5 1 2 -.5
d2fillrrect 5.875 0.375 6.875 9.75 9 7 251 51 183 251
d2flush
d2read"),
        ("rounded-per", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2dpi 96 96
d2xform 1 .25 -.5 1 2 -.5
d2clip .25 .5 5 6 aliased
d2fillrrect 3 -1 6.25 6.625 2.25 3.75 251 51 183 251
d2unclip
d2flush
d2read"),
        ("rounded-zero-negative", "d2target 11 7
d2aa aliased
d2clear 32 41 77 151
d2dpi 192 96
d2xform .8 .8 .8 .800012 1 1
d2fillrrect 0.625 6.25 2.125 8 0 -1.5 255 31 77 128
d2flush
d2read"),
        ("rounded-negative-radius", "d2target 13 11
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 144
d2xform 2 0 0 2 -1 -3
d2fillrrect 2.125 4 7.25 7.875 0.5 -1.5 51 26 113 192
d2flush
d2read"),
        ("ellipse-quarter-turn", "d2target 6 9
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 96
d2xform 0 1 -1 0 7 .5
d2fillell 0.75 -0.375 2.25 1.125 255 31 77 128
d2flush
d2read"),
        ("ellipse-reflected-dpi", "d2target 11 7
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 144
d2xform -1 0 0 1 3 0
d2clip .25 .5 5 6 aliased
d2fillell 0.875 1.125 0 3.125 251 51 183 251
d2unclip
d2flush
d2read"),
        ("ellipse-sheared-per-clip", "d2target 13 11
d2aa per
d2clear 32 41 77 151
d2dpi 96 96
d2xform 1 .25 -.5 1 2 -.5
d2clip .5 -.5 4.25 5.5 per
d2fillell -2.625 0.5 1.125 0.5 255 31 77 128
d2unclip
d2flush
d2read"),
        ("rounded-reversed-bounds", "d2target 11 7
d2aa aliased
d2clear 32 41 77 151
d2dpi 96 144
d2xform .25 0 0 .5 1 .5
d2fillrrect 2 4.375 -0.375 3.25 0.0625 1 255 31 77 128
d2flush
d2read"),
        ("rounded-anisotropic-dpi", "d2target 13 11
d2aa per
d2clear 32 41 77 151
d2dpi 120 72
d2xform -1 0 0 1 3 0
d2fillrrect 0.5 0.625 4.125 9.25 2.625 1.125 35 119 242 255
d2flush
d2read"),
        ("rounded-oversize-corners", "d2target 6 9
d2aa per
d2clear 32 41 77 151
d2dpi 96 96
d2xform .25 0 0 .5 1 .5
d2clip .25 .5 5 6 aliased
d2fillrrect 2.75 -2.875 9.375 -2.25 9 9 251 51 183 251
d2unclip
d2flush
d2read"),
        ("ellipse-nan-center", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2fillell nan 3 2 2 255 31 77 128
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("ellipse-infinite-radius", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2fillell 3 3 inf 2 255 31 77 128
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("ellipse-finite-large-radius", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2fillell 3 3 1e35 2 255 31 77 128
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("rounded-negative-infinite-radius", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2fillrrect 1 1 5 5 -inf 1 255 31 77 128
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("rounded-nan-bound", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2fillrrect nan 1 5 5 1 1 255 31 77 128
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("rounded-finite-large-radius", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2fillrrect 1 1 5 5 1 1e35 255 31 77 128
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("ellipse-nan-transform", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform nan 0 0 1 0 0
d2fillell 3 3 2 2 255 31 77 128
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("rounded-singular-transform", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 0 0 0
d2fillrrect 1 1 5 5 1 1 255 31 77 128
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 51 173 119 255
d2flush
d2read"),
        ("ellipse-no-target", "d2fillell 2 2 2 1 251 23 53 199
d2read"),
        ("rounded-no-target", "d2fillrrect 0 1 4 4 1 2 251 23 53 199
d2read"),
        ("ellipse-layer", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2layer .25 .125 5.75 5.25 .5
d2fillell 2 2 2 1 251 23 53 199
d2poplayer
d2flush
d2read"),
        ("rounded-layer", "d2target 7 7
d2aa per
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2layer .25 .125 5.75 5.25 .5
d2fillrrect 0 1 4 4 1 2 251 23 53 199
d2poplayer
d2flush
d2read"),
        ("ellipse-compatible-a8", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2compatbegin null 4 4 a8 premul none
d2aa aliased
d2fillell 2 2 2 1 251 23 53 199
d2compatend 1
d2drawbmp 1 0 0 4 4 1 nearest
d2flush
d2read"),
        ("rounded-compatible-a8", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 1 0 0
d2compatbegin null 4 4 a8 premul none
d2aa aliased
d2fillrrect 0 1 4 4 1 2 251 23 53 199
d2compatend 1
d2drawbmp 1 0 0 4 4 1 nearest
d2flush
d2read"),
    ] {
        writeln!(s, "case fill-primitive-{name}\n{commands}\nend");
    }
}

fn fill_mesh_cases(s: &mut String) {
    for (name, commands) in [
        ("empty", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128
d2flush
d2read"),
        ("single", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2flush
d2read"),
        ("reverse", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 1 5 5 1
d2flush
d2read"),
        ("tile", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5 5 1 5 5 1 5
d2flush
d2read"),
        ("repeat", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5 1 1 5 1 1 5
d2flush
d2read"),
        ("repeat-reversed", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5 1 1 1 5 5 1
d2flush
d2read"),
        ("overlap", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5 2 1 5 1 5 4
d2flush
d2read"),
        ("per", "d2target 7 7
d2aa per
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2flush
d2read"),
        ("per-empty", "d2target 7 7
d2aa per
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128
d2flush
d2read"),
        ("fractional", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 .5 .5
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2flush
d2read"),
        ("sheared", "d2target 7 7
d2aa aliased
d2xform 1 .25 -.25 1 2 0
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2flush
d2read"),
        ("degenerate", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2tags 19 37
d2fillmesh 255 31 77 128 0 0 1 1 2 2
d2flush
d2read"),
        ("state-no-target", "d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2read"),
        ("state-layer", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2layer .25 .5 6 6 .5
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2poplayer
d2read"),
        ("state-per-clip", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2clip 2.125 1.75 5.125 5.25 per
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2unclip
d2read"),
        ("state-layer-clip", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2layer 0 0 7 7 .875
d2clip .5 .75 5 6 per
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2unclip
d2poplayer
d2read"),
        ("state-keep-earlier-draw", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2aa per
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2flush
d2read"),
        ("state-recover-after-error", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2aa per
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2flush
d2aa aliased
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2read"),
        ("state-pending-error", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2aa per
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2tags 77 91
d2aa aliased
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2flush
d2read"),
        ("state-a8-target", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2compatbegin null 4 4 a8 premul none
d2aa aliased
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2compatend 1
d2drawbmp 1 0 0 4 4 1 nearest
d2read"),
        ("state-ignore-target", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2compatbegin null 4 4 bgra ignore none
d2aa aliased
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2compatend 1
d2drawbmp 1 0 0 4 4 1 nearest
d2read"),
        ("state-huge-finite", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2fillmesh 255 31 77 128 -1e36 0 1e36 2 3 5
d2read"),
        ("state-huge-finite-diamond", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2fillmesh 255 31 77 128 -1e38 0 0 1e38 1e38 0
d2read"),
        ("state-nan-triangle", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2fillmesh 255 31 77 128 nan 1 5 1 1 5
d2read"),
        ("state-infinite-triangle", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 inf 1 1 5
d2read"),
        ("state-nan-then-finite", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2fillmesh 255 31 77 128 nan 1 5 1 1 5 1 1 5 1 1 5
d2read"),
        ("state-finite-then-nan", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2fillmesh 255 31 77 128 1 1 5 1 1 5 nan 1 5 1 1 5
d2read"),
        ("state-nonfinite-transform", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform nan 0 0 1 0 0
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2read"),
        ("state-singular-transform", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2tags 19 37
d2xform 1 0 0 0 0 0
d2fillmesh 255 31 77 128 1 1 5 1 1 5
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 4 1 6 3 2 6
d2read"),
        ("wide-before-viewport-rounding", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 -33554432 0 33554432 2 3 5
d2read"),
        ("wide-opposed-x", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 -134217728 0 134217728 2 3 5
d2read"),
        ("wide-scaled", "d2target 7 7
d2aa aliased
d2xform .25 0 0 .25 0 0
d2fillmesh 255 31 77 128 -268435456 0 268435456 2 3 5
d2read"),
        ("wide-collapsed", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 -134217728 0 0 134217728 134217728 0
d2read"),
        ("wide-bottom-vertex", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 -1.84467440737e+19 -1.84467440737e+19 1.84467440737e+19 -1.84467440737e+19 4 5
d2read"),
        ("wide-one-left", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 -1.7014118346e+38 1 4 1 4 5
d2read"),
        ("wide-one-right", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 1 1 1.7014118346e+38 2 1 5
d2read"),
        ("wide-and-small", "d2target 7 7
d2aa aliased
d2xform 1 0 0 1 0 0
d2fillmesh 255 31 77 128 -1.7014118346e+38 1 1.7014118346e+38 2 3 5 1 1 4 1 1 4
d2read"),
        ("grid-top-left", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .5 0 0 .75 .5 .5
d2fillmesh 19 49 255 22 1.3359375 4.75390625 8.515625 2.84765625 7.16015625 8.27734375
d2read"),
        ("transformed-clip", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .5 0 0 .75 .5 .5
d2fillmesh 131 183 208 193 -1.625 4.4375 1.3125 4.4375 4.5 3.625 -1.375 1.4375 3.875 -1.375 4.875 -1.875
d2read"),
        ("viewport-edge", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform 1 0 0 1 0 0
d2clip .25 .75 5 5.25 aliased
d2fillmesh 131 183 208 193 3.7734375 5.93359375 -1.78515625 5.0439453125 6.2158203125 1.0166015625 5.294921875 5.125 -1.97265625 0.09765625 7.462890625 3.4931640625
d2unclip
d2read"),
        ("subpixel", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform 0 1 -1 0 6 0
d2fillmesh 255 31 77 128 6.3740234375 1.46484375 7.1982421875 -1.158203125 -0.7294921875 4.8369140625 6.7490234375 8.3134765625 3.34375 -1.02734375 7.728515625 0.98828125 8.6337890625 2.8837890625 7.828125 6.142578125 1.87890625 4.173828125
d2read"),
        ("crossing", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .5 0 0 .75 .5 .5
d2fillmesh 29 203 111 255 -1.0625 -1.875 2.0 7.375 7.5625 3.625 5.0625 7.1875 5.3125 6.0625 -0.125 -0.75
d2read"),
        ("translucent-overlap", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .5 0 0 .75 .5 .5
d2fillmesh 29 203 111 255 0.2001953125 1.4287109375 4.6806640625 8.9345703125 8.732421875 2.0546875 4.8115234375 1.6865234375 2.5693359375 -1.1708984375 8.0869140625 5.3037109375 1.9091796875 -0.9453125 0.044921875 -0.8212890625 6.51171875 4.189453125 1.013671875 5.294921875 8.9111328125 0.9892578125 7.6630859375 7.5439453125 7.72265625 -0.2666015625 1.939453125 7.533203125 5.7685546875 1.439453125
d2read"),
        ("non-dyadic-world", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .3 .13 .21 -.98 .25 6.25
d2fillmesh 29 203 111 255 1.73046875 -1.279296875 1.15625 6.275390625 1.171875 5.33984375 -1.646484375 8.2578125 1.451171875 2.333984375 6.12890625 4.236328125
d2read"),
        ("non-dyadic-per-clip", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .3 .13 .21 -.98 .25 6.25
d2clip .5 .5 4.5 6.5 per
d2fillmesh 131 183 208 193 8.3125 6.203125 8.140625 7.546875 5.53125 8.484375
d2unclip
d2read"),
        ("singular-world", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform 1 0 0 0 0 0
d2clip .5 .5 4.5 6.5 per
d2fillmesh 131 183 208 193 -0.484375 4.515625 8.40625 0.4375 1.03125 7.65625 3.46875 7.125 7.921875 8.53125 4.28125 0.0
d2unclip
d2read"),
        ("refined-fan-and-overlap", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .625 -.375 .875 1.125 -2.75 .875
d2clip .5 .5 4.5 6.5 per
d2fillmesh 29 203 111 255 3.5625 1.515625 5.890625 2.15625 -1.609375 6.09375 2.515625 1.296875 2.9375 -0.25 7.8125 5.421875 2.796875 2.453125 5.859375 -0.84375 6.765625 2.71875 8.359375 1.5 8.0 7.125 1.84375 1.203125 7.703125 -1.421875 0.484375 7.203125 -0.75 4.546875
d2unclip
d2read"),
        ("fine-fractional-clip", "d2target 7 7
d2aa aliased
d2clear 32 41 77 151
d2xform .5 0 0 .75 .5 .5
d2clip .5 .5 4.5 6.5 per
d2fillmesh 29 203 111 255 1.67919921875 5.94775390625 2.15673828125 0.8349609375 -0.98388671875 7.0380859375 4.25537109375 4.3056640625 8.775390625 4.48291015625 8.375 0.4013671875
d2unclip
d2read"),
        ("fan-winding-negative-shear", "d2target 8 5
d2aa aliased
d2clear 221 96 80 34
d2dpi 96 96
d2xform 0.4499998 -0.2249999 0.4499998 -0.224998946326 0 4.25
d2fillmesh 149 9 126 70 2 8.25 1.75 -0.25 -0.5 7.75 5.5 5.25 8 6.75 5 7.5 0.75 4.75 6.5 2.25 0.5 0.5 10.5 -3.25 5.75 -1.75 4.5 4.5
d2read"),
        ("fan-winding-reflected", "d2target 7 8
d2aa aliased
d2clear 36 125 244 254
d2dpi 180 72
d2xform -1.1875 1.1875 -1.1875 1.18750762939 1.75 4.25
d2fillmesh 173 9 247 13 5.1453125 14.4322916667 0.09453125 7.17122395833 0.704427083333 -4.69205729167 2.20338541667 5.67838541667 3.05859375 -0.576822916667 0.859895833333 7.25520833333 4.74791666667 -3.39713541667 0.435416666667 8.625 5.31380208333 13.373046875 1.428125 14.2923177083 1.92916666667 -3.19596354167 1.95677083333 9.48893229167 -0.756770833333 4.89713541667 5.34114583333 -0.115234375 -0.870052083333 7.6640625 -1.77838541667 -5.14127604167 5.66197916667 10.1165364583 2.671875 -2.62565104167
d2read"),
        ("fan-winding-wide-clip", "d2target 43 12
d2aa aliased
d2clear 205 115 123 75
d2dpi 192 120
d2xform 0.375 0.1875 0.375 0.187622070312 0.25 0
d2clip .25 .125 42.875 11.75 per
d2fillmesh 221 196 190 39 21.8820800781 9.590625 8.900390625 10.9734375 12.1389160156 4.016796875 20.0207519531 4.23828125 7.40600585938 10.324609375 9.0673828125 3.566796875 7.01708984375 -1.616796875 23.3386230469 3.46640625 0.892333984375 9.184765625 22.0639648438 0.93125 11.3039550781 -2.526171875 11.3249511719 -1.33359375 20.9426269531 11.919921875 5.68798828125 10.06328125 22.0244140625 8.59296875 6.41064453125 4.75625 20.0141601562 8.658203125 15.5114746094 9.475
d2unclip
d2read"),
        ("fan-winding-tall-target", "d2target 6 31
d2aa aliased
d2clear 127 232 89 201
d2dpi 192 120
d2xform 0.375 0.375 0.375 0.374996185303 0 4.25
d2fillmesh 69 74 77 243 4.4140625 20.603125 3.193359375 21.909375 2.6640625 5.36875 2.640625 10.746875 3.181640625 6.646875 4.46484375 8.1375 4.4140625 8.071875 3.69140625 -0.125 -0.5546875 0.059375
d2read"),
        ("fan-winding-anisotropic-clip", "d2target 7 8
d2aa aliased
d2clear 179 1 67 194
d2dpi 180 72
d2xform 0.8125 0.40625 0.8125 0.406280517578 0 0
d2clip .5 .75 6.75 7.875 aliased
d2fillmesh 54 205 155 51 -1.46666666667 8.41666666667 5.3 -1.41666666667 -1.76666666667 -4.25
d2unclip
d2read"),
        ("fan-winding-anisotropic-reflection", "d2target 13 17
d2aa aliased
d2clear 217 11 72 215
d2dpi 192 120
d2xform 0.8 0.4 0.8 0.399999523163 0.25 0.5
d2clip .25 .125 12.875 16.75 per
d2fillmesh 88 195 94 24 6.42114257812 3.015625 -1.80249023438 13.09140625 1.79028320312 9.48203125 -1.50732421875 12.867578125 1.53100585938 -0.668359375 2.30419921875 10.474609375 4.1005859375 0.917578125 5.08618164062 8.385546875 -1.78979492188 -2.36328125 2.35327148438 10.3203125 5.65209960938 11.535546875 6.49389648438 6.03828125
d2unclip
d2read"),
        ("fan-winding-viewport-and-clip", "d2target 13 17
d2aa aliased
d2clear 218 210 105 185
d2dpi 96 96
d2xform 0.375 0.375 0.375 0.374938964844 0 0
d2clip .5 .75 12.75 16.875 aliased
d2fillmesh 128 80 163 141 -3.58349609375 0.576171875 15.2719726562 10.203125 14.0888671875 18.294921875 -0.8134765625 4.11767578125 -3.4951171875 14.2114257812 14.3676757812 10.0932617188 -2.4228515625 11.8276367188 11.6918945312 5.1923828125 -2.21630859375 12.2919921875
d2unclip
d2read"),
        ("fan-winding-anisotropic-target", "d2target 31 16
d2aa aliased
d2clear 114 71 119 15
d2dpi 192 96
d2xform 0.5 0.5 0.5 0.499938964844 0.25 0
d2fillmesh 249 229 224 159 7.62109375 7.294921875 13.140625 19.361328125 2.73828125 10.0703125 10.4760742188 5.1318359375 14.3037109375 -1.4775390625 3.17529296875 -3.5751953125 11.4873046875 9.265625 4.42333984375 -0.8759765625 -1.77001953125 18.8798828125
d2read"),
        ("fan-winding-reflected-clip", "d2target 8 11
d2aa aliased
d2clear 119 59 213 84
d2dpi 72 192
d2xform 0.5 -0.5 0.5 -0.500003814697 0 4.25
d2clip .5 .75 7.75 10.875 aliased
d2fillmesh 104 18 115 129 10.078125 -0.04296875 11.78125 1.16796875 3.16666666667 4.15234375 -2.421875 -0.681640625 13.6197916667 3.283203125 3.69791666667 1.205078125 3.83854166667 3.59765625 13.8489583333 -0.17578125 1.26041666667 -0.09375
d2unclip
d2read"),
        ("fan-winding-control-preserved-fragment", "d2target 5 6
d2aa aliased
d2clear 158 73 220 70
d2dpi 192 96
d2xform 0.7 -0.7 0.7 -0.699999046326 0 4.25
d2clip .5 .75 4.75 5.875 aliased
d2fillmesh 197 146 73 62 3.75 4.5 0.125 -3.75 1.375 0
d2unclip
d2read"),
    ] {
        writeln!(s, "case fill-mesh-{name}\n{commands}\nend");
    }
}

fn opacity_mask_cases(s: &mut String) {
    let target = "d2target 6 6\nd2aa aliased\nd2clear 29 103 51 191";
    let mask = "d2bmp 0 2 2 0000000010203040203050804070c0ff";
    for content in ["graphics", "natural", "gdi"] {
        for (name, setup, rects) in [
            ("defaults", mask, "null null"),
            ("crop", mask, "1 0 2 2 1 0 2 2"),
            ("clip", &format!("{mask}\nd2clip 0.75 0 2 2 aliased"), "null null"),
            ("quarter-turn", &format!("{mask}\nd2xform 0 1 -1 0 5 0"), "null null"),
            ("constant-dpi", "d2bmp 0 1 1 10203080\nd2dpi 192 144", "0.25 0 2.75 4 null"),
        ] {
            let pop = if name == "clip" { "d2unclip\n" } else { "" };
            writeln!(s, "case opacity-mask-{content}-{name}
{target}
{setup}
d2opacitymask 0 {content} 231 47 157 173 {rects}
{pop}d2read
end");
        }
    }
    let fault = "d2target 3 2\nd2clear 10 60 81 215\nd2bmp 0 1 1 08102080\nd2tags 11 17";
    writeln!(s, "case opacity-mask-end-error
{fault}
d2opacitymask 0 graphics 231 71 5 161 null null
d2read
d2aa aliased
d2opacitymask 0 graphics 231 71 5 161 null null
d2read
end
case opacity-mask-flush-error
{fault}
d2opacitymask 0 natural 231 71 5 161 null null
d2tags 13 29
d2opacitymask 0 gdi 255 255 255 255 null null
d2aa aliased
d2fill 0 0 3 2 255 0 0 255
d2flush
d2flush
d2opacitymask 0 graphics 231 71 5 161 null null
d2read
end");
    for (name, setup, rects) in [
        ("stretched", mask, "0 0 4 4 null"),
        ("quarter-tie", &format!("{mask}\nd2xform 0 1 -1 0 5 0"), "0.125 0.375 4.625 3.875 null"),
        ("non-power-of-two", "d2bmp 0 3 2 0000000010203040203050804070c0ff0f10185401020313", "0.125 -0.25 5.625 4.5 null"),
    ] {
        writeln!(s, "case opacity-mask-filtered-{name}
{target}
{setup}
d2opacitymask 0 graphics 231 47 157 173 {rects}
d2read
end");
    }
    for (axis, bounds, texels) in [
        ("x", "0.0625 0 3.1875 1 0 0 2 1", ["00000000000000ff00000000000000ff", "00000000000000ff00000000000000ff00000000000000ff"]),
        ("y", "0 0.0625 1 3.1875 0 0 1 2", ["0000000000000000000000ff000000ff", "000000000000000000000000000000ff000000ff000000ff"]),
    ] {
        for (other_extent, texels) in (2..=3).zip(texels) {
            let (w, h) = if axis == "x" { (2, other_extent) } else { (other_extent, 2) };
            writeln!(s, "case opacity-mask-filtered-other-extent-{axis}-{other_extent}
d2target 8 8
d2aa aliased
d2bmp 0 {w} {h} {texels}
d2opacitymask 0 graphics 255 255 255 255 {bounds}
d2read
end");
        }
    }
}

fn alpha_bitmap_cases(s: &mut String) {
    let setup = "d2target 4 3\nd2aa aliased\nd2clear 0 18 43 215\nd2bmp 0 2 2 a8 007fc0ff";
    for content in ["graphics", "natural", "gdi"] {
        writeln!(s, "case a8-mask-{content}
{setup}
d2opacitymask 0 {content} 231 71 5 161 null null
d2read
end");
    }
    for (name, draw) in [
        ("draw-bitmap", "d2drawbmp 0 null 1 nearest"),
        ("bitmap-brush", "d2bbrush 0 0 0 2 2 clamp clamp linear"),
        ("empty-destination", "d2drawbmp 0 0 0 0 0 1 nearest"),
    ] {
        writeln!(s, "case a8-mask-{name}
{setup}
d2tags 11 17
{draw}
d2tags 13 29
d2opacitymask 0 graphics 0 0 255 255 null null
d2flush
d2flush
d2opacitymask 0 graphics 255 0 0 255 null null
d2read
end");
    }
    writeln!(s, "case a8-mask-error-end
{setup}
d2drawbmp 0 null 1 nearest
d2read
d2opacitymask 0 graphics 255 0 0 255 null null
d2read
end
case a8-mask-slot-replaced
{setup}
d2bmp 0 2 2 000000000000007f000000c0000000ff
d2drawbmp 0 null 1 nearest
d2flush
d2read
end");
    for width in [8, 9, 12, 13] {
        let texels = "00".repeat(width) + &"ff".repeat(width);
        writeln!(s, "case opacity-mask-filtered-a8-row-width-{width}
d2target 8 8
d2aa aliased
d2bmp 0 {width} 2 a8 {texels}
d2opacitymask 0 graphics 255 255 255 255 0 0.0625 1 3.1875 0 0 1 2
d2read
end");
    }
}

fn bitmap_copy_cases(s: &mut String) {
    for (format, destination, source, draw) in [
        ("bgra", "102030ff203040ff304050ff405060ff506070ff607080ff708090ff8090a0ff90a0b0ff",
            "07af31ff21a2a9ffcf7821ff08b7dfff", "d2drawbmp 0 null 1 nearest"),
        ("a8", "a8 1030507090b0d0f0ff", "a8 01ff4080", "d2opacitymask 0 graphics 255 255 255 255 null null"),
    ] {
        for (name, args) in [
            ("full", "0 1 null null"),
            ("region", "0 1 2 1 1 0 2 2"),
            ("clip-destination", "0 1 2 2 null"),
            ("clip-source", "0 1 1 1 1 1 3 3"),
            ("reversed", "0 1 null 2 1 0 0"),
            ("outside", "0 1 3 2 null"),
            ("self", "0 0 1 1 0 0 2 2"),
        ] {
            writeln!(s, "case bitmap-copy-{format}-{name}
d2target 4 4
d2aa aliased
d2bmp 0 3 3 {destination}
d2bmp 1 2 2 {source}
d2bmpcopy {args}
{draw}
d2read
end");
        }
    }
    writeln!(s, "case bitmap-copy-format
d2target 3 3
d2aa aliased
d2bmp 0 1 1 482429ff
d2bmp 1 1 1 a8 ff
d2bmpcopy 0 1 null null
d2bmpcopy 1 0 null null
d2drawbmp 0 null 1 nearest
d2opacitymask 1 graphics 255 255 255 255 1 0 2 1 null
d2read
end
case bitmap-copy-pending-draw
d2target 4 3
d2aa aliased
d2bmp 0 1 1 a8 21
d2bmp 1 1 1 a8 ee
d2opacitymask 0 graphics 255 255 255 255 0 0 1 1 null
d2bmpcopy 0 1 null null
d2opacitymask 0 graphics 255 255 255 255 1 0 2 1 null
d2read
end
case bitmap-copy-pending-error
d2target 4 3
d2aa aliased
d2bmp 0 1 1 102030ff
d2bmp 1 1 1 203040ff
d2bmp 2 1 1 a8 80
d2drawbmp 0 null 1 nearest
d2tags 19 31
d2drawbmp 2 null 1 nearest
d2bmpcopy 0 1 null null
d2flush
d2drawbmp 0 1 0 2 1 1 nearest
d2read
end
case bitmap-copy-missing
d2bmpcopy 0 1 null null
d2target 3 3
d2bmp 0 1 1 102030ff
d2bmpcopy 0 1 null null
d2bmpcopy 1 0 null null
d2read
end");
}

fn bitmap_memory_cases(s: &mut String) {
    for (name, bitmap, update, draw) in [
        ("bgra-padded", "0 2 2 000000ff000000ff000000ff000000ff", "null 9 173951ff825331ffc773ca04ffb6111bff", "d2drawbmp 0 null 1 nearest"),
        ("a8-padded", "0 2 2 a8 00000000", "null 5 1122ffccdd7fee", "d2opacitymask 0 graphics 255 255 255 255 null null"),
        ("bgra-region", "0 3 3 102030ff203040ff304050ff405060ff506070ff607080ff708090ff8090a0ff90a0b0ff",
            "1 1 3 3 11 173951ff825331ff11223373ca04ffb6111bff", "d2drawbmp 0 null 1 nearest"),
        ("a8-region", "0 3 3 a8 1030507090b0d0f0ff", "1 1 3 3 5 1122ffccdd7fee", "d2opacitymask 0 graphics 255 255 255 255 null null"),
        ("bgra-overlapping-rows", "0 2 3 000000ff000000ff000000ff000000ff000000ff000000ff",
            "null 4 173951ff825331ff73ca04ffb6111bff", "d2drawbmp 0 null 1 nearest"),
        ("a8-zero-pitch", "0 2 3 a8 000000000000", "null 0 01fe", "d2opacitymask 0 graphics 255 255 255 255 null null"),
    ] {
        writeln!(s, "case bitmap-memory-{name}
d2target 4 4
d2aa aliased
d2bmp {bitmap}
d2bmpmem 0 {update}
{draw}
d2read
end");
    }
    writeln!(s, "case bitmap-memory-pending-draw
d2target 4 3
d2aa aliased
d2bmp 0 2 1 a8 2144
d2opacitymask 0 graphics 255 255 255 255 0 0 2 1 null
d2bmpmem 0 null 2 fed4
d2opacitymask 0 graphics 255 255 255 255 2 0 4 1 null
d2read
end
case bitmap-memory-pending-error
d2target 4 3
d2aa aliased
d2bmp 0 1 1 102030ff
d2bmp 1 1 1 a8 80
d2drawbmp 0 null 1 nearest
d2tags 19 37
d2drawbmp 1 null 1 nearest
d2bmpmem 0 null 4 7394a8ff
d2flush
d2drawbmp 0 1 0 2 1 1 nearest
d2read
end
case bitmap-memory-missing
d2bmpmem 0 null 1 ff
d2target 3 3
d2bmpmem 0 null 1 ff
d2read
end");
}

fn bitmap_render_target_cases(s: &mut String) {
    let initial = "746352ff".repeat(6);
    for (name, commands) in [
        ("whole-destination-clipped", "d2bmprt 0 null null"),
        ("partial-destination-offset", "d2bmprt 0 1 0 1 0 3 2"),
        ("source-clipped", "d2bmprt 0 null 2 1 7 5"),
        ("source-reversed", "d2bmprt 0 null 2 2 1 1"),
        ("destination-empty", "d2bmprt 0 3 2 null"),
        ("target-dpi-transform", "d2xform 2 0 0 0.5 1 2\nd2dpi 192 48\nd2bmprt 0 null 1 0 3 2\nd2xform 1 0 0 1 0 0\nd2dpi 96 96"),
        ("active-clip", "d2clip 0 0 2 2 aliased\nd2bmprt 0 null 1 0 3 2\nd2unclip\nd2flush"),
        ("active-layer", "d2layer 0 0 4 3 1\nd2bmprt 0 null 1 0 3 2\nd2poplayer\nd2flush"),
    ] {
        writeln!(s, "case bitmap-target-{name}
d2target 4 3
d2aa aliased
d2bmp 0 3 2 {initial}
d2clear 180 150 120 255
d2fill 1 0 2 1 110 90 40 127
d2fill 2 1 3 2 82 24 71 213
{commands}
d2clear 0 0 0 0
d2drawbmp 0 null 1 nearest
d2read
end");
    }
    writeln!(s, "case bitmap-target-pending-alpha
d2target 4 2
d2aa aliased
d2bmp 0 2 1 102030ff203040ff
d2fill 0 0 1 1 210 122 47 149
d2fill 1 0 2 1 15 132 180 61
d2bmprt 0 null 0 0 2 1
d2clear 0 0 0 0
d2drawbmp 0 2 0 4 1 1 nearest
d2read
end
case bitmap-target-format
d2target 3 2
d2aa aliased
d2clear 60 140 190 255
d2bmp 0 2 1 a8 50e0
d2bmprt 0 null 0 0 2 1
d2flush
d2clear 0 0 0 0
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case bitmap-target-fault-before-clip-and-format
d2target 4 3
d2aa aliased
d2clear 72 128 173 255
d2bmp 0 2 1 a8 4090
d2tags 19 37
d2drawbmp 0 null 1 nearest
d2clip 0 0 2 2 aliased
d2bmprt 0 null 0 0 2 1
d2unclip
d2flush
d2clear 0 0 0 0
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case bitmap-target-layer-reuse-flush
d2target 4 3
d2aa aliased
d2bmp 0 1 1 756443ff
d2clear 120 180 70 255
d2layer 0 0 4 3 1
d2layer 0 0 4 3 1
d2bmprt 0 null 0 0 1 1
d2poplayer
d2bmprt 0 null 0 0 1 1
d2poplayer
d2bmprt 0 null 0 0 1 1
d2flush
d2bmprt 0 null 0 0 1 1
d2read
d2drawbmp 0 null 1 nearest
d2read
end
case bitmap-target-inherited-layer
d2target 4 3
d2aa aliased
d2bmp 0 1 1 756443ff
d2clear 120 180 70 255
d2layer 0 0 2 2 1
d2fill 0 0 2 2 20 40 50 255
d2read
d2bmprt 0 null 2 0 3 1
d2drawbmp 0 1 0 2 1 1 nearest
d2read
end
case bitmap-target-missing
d2bmprt 0 null null
d2target 3 3
d2bmprt 0 null null
d2read
end");
}

fn bitmap_dpi_cases(s: &mut String) {
    let image = "102030ff416243ffb74178ffc89224ff67321fff6b728affb232d1ff1d2e8fff";
    let a8 = "4070a0ff204080c0";
    let clear = "000000000000000000000000000000000000000000000000";
    writeln!(s, "case bitmap-dpi-get-size
d2target 8 6
d2bmp 0 13 7 a8 dpi 137 211 {}
d2bmpinfo 0
end
case bitmap-dpi-inherit
d2bmpinfo 0
d2target 8 6
d2bmpinfo 0
d2dpi 150 210
d2bmp 0 4 2 dpi 0 0 {image}
d2bmpinfo 0
d2bmp 1 4 2 {image}
d2bmpinfo 1
d2dpi 192 48
d2bmpinfo 0
end
case bitmap-dpi-invalid
d2target 8 6
d2bmp 0 4 2 {image}
d2bmp 0 4 2 dpi 0 96 {image}
d2bmpinfo 0
d2bmp 1 4 2 a8 dpi -96 48 {a8}
d2bmpinfo 1
d2bmp 1 4 2 a8 dpi NaN 96 {a8}
d2bmpinfo 1
d2bmp 0 4 2 a8 dpi 96 48 {a8}
d2bmpinfo 0
end
case bitmap-dpi-infinite
d2target 8 6
d2aa aliased
d2bmp 0 4 2 dpi inf 96 {image}
d2bmpinfo 0
d2drawbmp 0 0 0 6 4 1 nearest
d2read
end", "00".repeat(91));
    for (name, commands) in [
        ("default-destination", "d2drawbmp 0 null 1 nearest"),
        ("target-dpi", "d2dpi 144 72\nd2drawbmp 0 null 1 nearest"),
        ("source-and-default-destination", "d2drawbmp 0 null 1 nearest 0.5 0 1.5 4"),
        ("source-with-stretch", "d2drawbmp 0 0 0 7 4 1 linear 0.125 0 1.75 3"),
        ("brush-transform", "d2bbrush 0 0 0 8 6 wrap mirror nearest 2 0 0 0.5 1 -1"),
    ] {
        writeln!(s, "case bitmap-dpi-{name}
d2target 8 6
d2aa aliased
d2bmp 0 4 2 dpi 192 48 {image}
{commands}
d2read
end");
    }
    writeln!(s, "case bitmap-dpi-aligned-mask
d2target 8 6
d2dpi 192 48
d2aa aliased
d2bmp 0 4 2 a8 dpi 192 48 {a8}
d2opacitymask 0 graphics 255 255 255 255 null 0.5 0 1.5 4
d2read
end
case bitmap-dpi-bitmap-copy
d2target 8 6
d2aa aliased
d2bmp 0 3 2 dpi 72 144 {clear}
d2bmp 1 4 2 dpi 192 48 {image}
d2bmpcopy 0 1 1 0 2 0 4 2
d2bmpinfo 0
d2drawbmp 0 0 0 3 2 1 nearest
d2read
end
case bitmap-dpi-memory-copy
d2target 8 6
d2aa aliased
d2bmp 0 3 2 dpi 192 48 {clear}
d2bmpmem 0 1 0 3 2 8 102030ff416243ffb74178ffc89224ff
d2bmpinfo 0
d2drawbmp 0 0 0 3 2 1 nearest
d2read
end
case bitmap-dpi-render-target-copy
d2target 8 6
d2aa aliased
d2dpi 192 48
d2fill 0 0 1 4 65 97 120 255
d2fill 1 0 2 4 180 80 40 255
d2bmp 0 3 2 dpi 72 144 {clear}
d2bmprt 0 1 0 1 0 3 2
d2bmpinfo 0
d2dpi 96 96
d2clear 0 0 0 0
d2drawbmp 0 0 0 3 2 1 nearest
d2read
end");
}

fn bitmap_alpha_mode_cases(s: &mut String) {
    let color = "0320470024517040";
    writeln!(s, "case bitmap-alpha-props-bgra-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore dpi 192 72 {color}
d2bmpinfo 0
end
case bitmap-alpha-props-a8-straight
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha straight dpi 192 72 0040
d2bmpinfo 0
end
case bitmap-alpha-props-bgra-unknown
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha unknown dpi 192 72 {color}
d2bmpinfo 0
end
case bitmap-alpha-props-a8-unknown
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha unknown dpi 192 72 0040
d2bmpinfo 0
end
case bitmap-alpha-props-a8-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha ignore dpi 192 72 0040
d2bmpinfo 0
end
case bitmap-alpha-precedence-bgra-straight
d2target 5 3
d2aa aliased
d2bmp 0 1 1 00000000
d2bmp 0 2 1 alpha straight dpi 0 96 {color}
d2bmpinfo 0
d2read
end
case bitmap-alpha-ignore-replacement
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore {color}
d2bmp 0 2 1 alpha straight {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-alpha-draw-bgra-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore {color}
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-alpha-draw-linear-bgra-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore {color}
d2drawbmp 0 0 0 4 2 0.5 linear
d2read
end
case bitmap-alpha-brush-bgra-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore {color}
d2bbrush 0 0 0 5 2 wrap mirror nearest
d2read
end
case bitmap-alpha-mask-filtered-bgra-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore {color}
d2opacitymask 0 graphics 255 255 255 255 0 0 4 2 null
d2read
end
case bitmap-alpha-draw-a8-straight
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha straight 0040
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-alpha-brush-a8-straight
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha straight 0040
d2bbrush 0 0 0 5 2 wrap mirror nearest
d2read
end
case bitmap-alpha-mask-a8-straight
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha straight 0040
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case bitmap-alpha-copy-bgra-premul-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha premul 0000000000000000
d2bmp 1 2 1 alpha ignore {color}
d2bmpcopy 0 1 null null
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-alpha-copy-bgra-ignore-premul
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore 0000000000000000
d2bmp 1 2 1 alpha premul {color}
d2bmpcopy 0 1 null null
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-alpha-copy-bgra-ignore-ignore
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore 0000000000000000
d2bmp 1 2 1 alpha ignore {color}
d2bmpcopy 0 1 null null
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-alpha-copy-a8-premul-straight
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha premul 0000
d2bmp 1 2 1 a8 alpha straight 0040
d2bmpcopy 0 1 null null
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case bitmap-alpha-copy-a8-straight-premul
d2target 5 3
d2aa aliased
d2bmp 0 2 1 a8 alpha straight 0000
d2bmp 1 2 1 a8 alpha premul 0040
d2bmpcopy 0 1 null null
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case bitmap-alpha-rt-ignore
d2target 5 3
d2aa aliased
d2fill 0 0 1 1 80 140 220 128
d2bmp 0 2 1 alpha ignore {color}
d2bmprt 0 null 0 0 2 1
d2drawbmp 0 0 1 2 2 1 nearest
d2read
end
case bitmap-alpha-memory-bgra
d2target 5 3
d2aa aliased
d2bmp 0 2 1 alpha ignore 0000000000000000
d2bmpmem 0 null 8 {color}
d2bmp 1 2 1 alpha premul 0000000000000000
d2bmpcopy 1 0 null null
d2drawbmp 0 0 0 2 1 1 nearest
d2drawbmp 1 0 1 2 2 1 nearest
d2read
end");
}

fn compatible_target_cases(s: &mut String) {
    let parent_state = "d2aa aliased
d2xform 2 0.25 -0.5 1 2 3
d2tags 15 31";
    for (name, dpi, request) in [
        ("inherit", "101 167", "null null null unknown none"),
        ("pixel-size", "72 120", "null 11 5 unknown unknown none"),
        ("dip-size", "72 120", "3.25 1.125 null null unknown none"),
        ("pixel-and-dip-size", "110 136", "3.75 2.5 7 9 null unknown none"),
        ("round-f32-product", "235.112442 224.835938", "3.67483759 5.97769213 null null unknown none"),
        ("round-before-ceil", "196.703064 229.341888", "1.46413589 4.60448027 null null unknown none"),
        ("zero-width", "72 120", "3.25 1.125 0 5 null unknown none"),
        ("zero-dips", "72 120", "0 0 null null unknown none"),
        ("zero-dips-positive-pixels", "72 120", "0 0 11 5 null unknown none"),
        ("negative-dip-ceils-to-zero", "72 120", "-1.25 2.5 null null unknown none"),
        ("negative-dip-ceils-negative", "96 120", "-1.25 2.5 null null unknown none"),
        ("negative-dip-explicit-pixels", "96 120", "-1.25 2.5 11 5 null unknown none"),
        ("max-width", "72 120", "null 8388608 0 null unknown none"),
        ("exceeds-max-width", "72 120", "null 8388609 0 null unknown none"),
        ("infinite-derived-pixels", "96 120", "inf 0 null null unknown none"),
        ("nan-dip-explicit-pixels", "72 120", "nan 2 0 4 null unknown none"),
        ("negative-zero-with-pixels", "72 120", "-0 2 3 4 null unknown none"),
        ("a8-default-alpha", "110 136", "3.75 2.5 7 9 a8 unknown none"),
        ("a8-straight", "110 136", "3.75 2.5 7 9 a8 straight none"),
        ("a8-gdi-rejected", "110 136", "3.75 2.5 7 9 a8 premul gdi"),
        ("bgra-ignore-gdi", "110 136", "3.75 2.5 7 9 bgra ignore gdi"),
        ("bgra-straight-rejected", "110 136", "3.75 2.5 7 9 bgra straight none"),
        ("format-before-size-error", "110 136", "null 8388609 0 a8 ignore none"),
    ] {
        writeln!(s, "case compatible-target-{name}
d2target 7 9
d2dpi {dpi}
{parent_state}
d2compatible {request}
end");
    }
    writeln!(s, "case compatible-target-parent-clip
d2target 7 9
d2aa aliased
d2clip 0 0 3 4 aliased
d2compatible 3 4 null bgra ignore none
d2fill 0 0 5 5 110 65 200 255
d2unclip
d2read
end
case compatible-target-parent-fault
d2target 7 9
d2tags 17 19
d2bmp 0 1 1 a8 ff
d2opacitymask 0 graphics 255 255 255 255 null null
d2compatible null 3 4 a8 straight none
d2flush
end
case compatible-target-parent-none
d2compatible 3 4 null null unknown none
end");
}

fn compatible_session_cases(s: &mut String) {
    writeln!(s, "case compatible-session-parent-slot
d2target 8 7
d2bmp 0 1 1 192042ff
d2tags 23 29
d2compatbegin 4 2 8 4 bgra premul none
d2bmpinfo 0
d2clear 30 140 220 101
d2aa aliased
d2fill 1 0 3 2 100 40 90 199
d2compatend 1
d2bmpinfo 0
d2bmpinfo 1
d2info
d2drawbmp 1 0 0 8 4 1 nearest
d2drawbmp 0 0 4 1 5 1 nearest
d2read
end
case compatible-session-failed-end-keeps-slot
d2target 8 7
d2bmp 1 1 1 192042ff
d2compatbegin null 4 4 bgra premul none
d2tags 7 11
d2clip 0 0 3 4 aliased
d2compatend 1
d2bmpinfo 1
d2info
d2read
end
case compatible-session-discard
d2target 8 7
d2bmp 0 1 1 192042ff
d2compatbegin null 4 4 bgra premul none
d2clear 200 33 71 255
d2compatend null
d2bmpinfo 0
d2drawbmp 0 null 1 nearest
d2read
end
case compatible-session-parent-pending-error
d2target 8 7
d2tags 102 103
d2bmp 0 1 1 a8 ff
d2aa per
d2opacitymask 0 graphics 255 255 255 255 null null
d2compatbegin null 2 2 bgra premul none
d2clear 168 52 34 222
d2compatend 1
d2bmpinfo 1
d2flush
end
case compatible-session-nested-a8
d2target 8 7
d2compatbegin 4 2 8 4 a8 straight none
d2info
d2clear 90 80 70 113
d2compatbegin 3 1 6 2 null unknown none
d2info
d2clear 11 22 44 50
d2compatend 2
d2bmpinfo 2
d2aa aliased
d2opacitymask 2 graphics 255 255 255 255 0 0 3 1 null
d2compatend 1
d2bmpinfo 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 8 4 null
d2read
end
case compatible-session-nested-create-error
d2target 8 7
d2compatbegin null 4 3 bgra ignore none
d2clear 12 24 48 128
d2compatbegin null 3 2 a8 ignore gdi
d2info
d2compatend 1
d2bmpinfo 1
d2drawbmp 1 null 1 nearest
d2read
end
case compatible-session-bitmap-retains-dpi
d2target 8 7
d2compatbegin 2 3 4 6 bgra premul none
d2dpi 0 0
d2info
d2clear 150 85 210 255
d2aa aliased
d2fill 0 0 2 3 0 160 128 150
d2compatend 1
d2bmpinfo 1
d2drawbmp 1 0 0 4 6 1 nearest
d2read
end
case compatible-session-missing-child
d2target 8 7
d2compatend 0
end
case compatible-session-bgra-opacity-mask
d2target 8 7
d2compatbegin null 3 3 bgra premul none
d2aa aliased
d2clear 90 120 200 60
d2bmp 0 2 1 a8 401e
d2opacitymask 0 graphics 100 200 55 210 0 0 2 1 null
d2compatend 3
d2aa aliased
d2drawbmp 3 0 0 3 3 1 nearest
d2read
end
case compatible-session-ignored-alpha-copy-rejected
d2target 8 7
d2compatbegin null 3 3 bgra ignore none
d2aa aliased
d2clear 90 120 200 60
d2bmp 0 2 1  102030ff807040b0
d2bmprt 0 null 0 0 2 2
d2compatend 3
d2aa aliased
d2drawbmp 3 0 0 3 3 1 nearest
d2read
end
case compatible-session-ignored-alpha-brush
d2target 8 7
d2compatbegin null 3 3 bgra ignore none
d2aa aliased
d2clear 90 120 200 60
d2bmp 0 2 1  102030ff807040b0
d2bbrush 0 0 0 3 3 wrap clamp nearest
d2compatend 3
d2aa aliased
d2drawbmp 3 0 0 3 3 1 nearest
d2read
end
case compatible-session-a8-premultiplied-mask
d2target 8 7
d2compatbegin null 3 3 a8 premul none
d2aa aliased
d2clear 90 120 200 60
d2bmp 0 2 1 a8 401e
d2opacitymask 0 graphics 100 200 55 210 0 0 2 1 null
d2compatend 3
d2aa aliased
d2opacitymask 3 graphics 255 255 255 255 0 0 3 3 null
d2read
end
case compatible-session-a8-straight-mask
d2target 8 7
d2compatbegin null 3 3 a8 straight none
d2aa aliased
d2clear 90 120 200 60
d2bmp 0 2 1 a8 401e
d2opacitymask 0 graphics 100 200 55 210 0 0 2 1 null
d2compatend 3
d2aa aliased
d2opacitymask 3 graphics 255 255 255 255 0 0 3 3 null
d2read
end
case compatible-session-a8-unrounded-over
d2target 1 1
d2aa aliased
d2compatbegin null 1 1 a8 premul none
d2aa aliased
d2clear 0 0 0 60
d2bmp 0 1 1 a8 40
d2opacitymask 0 graphics 255 255 255 210 null null
d2compatend 0
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case compatible-session-a8-second-rounding-example
d2target 1 1
d2aa aliased
d2compatbegin null 1 1 a8 premul none
d2aa aliased
d2clear 0 0 0 48
d2bmp 0 1 1 a8 0e
d2opacitymask 0 graphics 255 255 255 110 null null
d2compatend 0
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case compatible-session-nested-failed-inner
d2target 8 7
d2aa aliased
d2compatbegin null 6 3 a8 premul none
d2aa aliased
d2clear 212 177 193 74
d2compatbegin null 2 3 bgra premul none
d2dpi 96 144
d2aa aliased
d2clear 15 20 77 10
d2fill 0.125 0.25 2.75 2.25 227 183 119 220
d2tags 13 21
d2poplayer
d2compatend 0
d2bmpinfo 0
d2drawbmp 0 0 0 4 3 1 nearest
d2compatend 3
d2bmpinfo 3
d2opacitymask 3 graphics 165 223 84 211 0 0 6 3 null
d2read
end
case compatible-session-nested-a8-layer
d2target 8 7
d2aa aliased
d2compatbegin null 5 2 a8 premul none
d2aa aliased
d2clear 65 183 64 47
d2compatbegin null 1 1 a8 straight none
d2dpi 96 96
d2aa aliased
d2clear 22 105 215 240
d2layer 0 0 2.25 2.125 1
d2fill 0.125 0.25 2.75 2.25 4 77 205 171
d2poplayer
d2compatend 0
d2bmpinfo 0
d2opacitymask 0 graphics 165 223 84 211 0 0 4 3 null
d2compatend 3
d2bmpinfo 3
d2opacitymask 3 graphics 165 223 84 211 0 0 5 2 null
d2read
end
case compatible-session-nested-clipped-color
d2target 8 7
d2aa aliased
d2compatbegin null 5 4 bgra premul none
d2aa aliased
d2clear 139 149 127 19
d2compatbegin null 3 2 bgra premul none
d2dpi 192 72
d2aa aliased
d2clear 221 11 139 93
d2clip 0 0 1.875 2.25 aliased
d2fill 0.125 0.25 2.75 2.25 246 162 14 222
d2unclip
d2compatend 0
d2bmpinfo 0
d2drawbmp 0 0 0 4 3 1 nearest
d2compatend 3
d2bmpinfo 3
d2drawbmp 3 0 0 5 4 1 nearest
d2read
end
case compatible-session-copy-a8-across-alpha-modes
d2target 4 4
d2compatbegin null 2 2 a8 premul none
d2clear 15 25 100 140
d2bmp 0 2 2 a8 alpha straight 01020304
d2bmprt 0 null null
d2aa aliased
d2opacitymask 0 graphics 255 255 255 255 null null
d2compatend 1
d2bmpinfo 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 null null
d2read
end
case compatible-session-zero-width
d2target 4 4
d2compatbegin null 0 3 a8 straight none
d2clear 20 40 60 128
d2compatend 1
d2bmpinfo 1
d2read
end
case compatible-session-reset-open-children
d2target 6 4
d2compatbegin null 5 3 bgra ignore none
d2compatbegin null 4 2 a8 premul none
d2clear 20 40 60 128
end
case compatible-session-reset-fresh-root
d2target 6 4
d2compatend 0
d2bmpinfo 0
d2read
end");
}

fn wic_bitmap_cases(s: &mut String) {
    let color = "0040204009081c1e";
    writeln!(s, "case bitmap-wic-null-properties
d2target 6 4
d2aa aliased
d2dpi 120 150
d2bmpwic 0 2 1 nullprops wicdpi 200 300 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-zero-object-dpi
d2target 6 4
d2aa aliased
d2dpi 120 150
d2bmpwic 0 2 1 format unknown alpha unknown wicdpi 200 300 dpi 0 0 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-explicit-dpi
d2target 6 4
d2aa aliased
d2dpi 120 150
d2bmpwic 0 2 1 alpha premul wicdpi 200 300 dpi 144 192 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-a8-source
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 a8 nullprops wicdpi 200 300 401e
d2bmpinfo 0
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case bitmap-wic-a8-premultiplied
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 a8 alpha premul wicdpi 200 300 dpi 96 96 401e
d2bmpinfo 0
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case bitmap-wic-bgr-source
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 bgr nullprops wicdpi 200 300 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-bgr-reject-premultiplied
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 bgr alpha premul wicdpi 200 300 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-straight-bgra-default-error
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 straight-bgra nullprops wicdpi 200 300 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-straight-bgra-raw-premultiplied
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 straight-bgra format unknown alpha premul wicdpi 200 300 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-straight-bgra-force-opaque
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 straight-bgra alpha ignore wicdpi 200 300 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-explicit-pbgra-ignore
d2target 6 4
d2aa aliased
d2dpi 96 96
d2bmpwic 0 2 1 alpha ignore wicdpi 200 300 dpi 96 96 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-replace-then-reject
d2target 6 4
d2aa aliased
d2bmp 0 1 1 04080c10
d2bmpwic 0 2 1 straight-bgra alpha straight dpi 0 96 {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-copy-from-memory
d2target 6 4
d2aa aliased
d2bmpwic 0 2 1 bgr nullprops {color}
d2bmpmem 0 null 8 15191f018191a100
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-copy-from-import
d2target 6 4
d2aa aliased
d2bmpwic 0 2 1 straight-bgra alpha premul dpi 96 96 {color}
d2bmp 1 2 1 0000000000000000
d2bmpcopy 1 0 null null
d2drawbmp 1 0 1 2 2 1 nearest
d2read
end
case bitmap-wic-pbgra-format-mismatch
d2target 6 4
d2bmp 0 1 1 45231196
d2bmpwic 0 2 1 format a8 alpha premul {color}
d2bmpinfo 0
end
case bitmap-wic-a8-format-mismatch
d2target 6 4
d2bmpwic 0 2 1 a8 format bgra alpha straight 401e
d2bmpinfo 0
end
case bitmap-wic-alpha-before-format
d2target 6 4
d2bmpwic 0 2 1 a8 format bgra alpha ignore 401e
d2bmpinfo 0
end
case bitmap-wic-dpi-before-alpha
d2target 6 4
d2bmpwic 0 2 1 a8 format bgra alpha ignore dpi 96 0 401e
d2bmpinfo 0
end
case bitmap-wic-default-alpha
d2target 6 4
d2aa aliased
d2bmpwic 0 2 1 bgr format bgra {color}
d2bmpinfo 0
d2drawbmp 0 0 0 2 1 1 nearest
d2read
end
case bitmap-wic-explicit-a8-format
d2target 6 4
d2aa aliased
d2bmpwic 0 2 1 a8 format a8 401e
d2bmpinfo 0
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end");
}

fn opacity_mask_dpi_phase_cases(s: &mut String) {
    writeln!(s, "case opacity-mask-filtered-dpi-phase-quarter-turn-horizontal
d2target 9 7
d2aa aliased
d2xform 0 1 -1 0 7 1
d2bmp 0 4 2 a8 dpi 144 96 00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 255 0 0 6 4 -1.125 0.25 2.25 2.75
d2read
end
case opacity-mask-filtered-dpi-phase-reflection-horizontal
d2target 9 7
d2aa aliased
d2xform -1 0 0 1 6 0
d2bmp 0 4 2 a8 dpi 96 144 00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 255 0 0 6 4 -1.125 0.25 2.25 2.75
d2read
end
case opacity-mask-filtered-dpi-phase-reflection-vertical
d2target 9 7
d2aa aliased
d2xform -1 0 0 1 6 0
d2bmp 0 4 2 a8 dpi 96 144 00000000ffffffff
d2opacitymask 0 graphics 255 255 255 255 0 0 6 4 -1.125 0.25 2.25 2.75
d2read
end
case opacity-mask-filtered-dpi-phase-default-destination
d2target 9 7
d2aa aliased
d2xform 1 0 0 -1 0 7
d2bmp 0 5 2 a8 dpi 110 120 03fb03fb03fb03fb03fb
d2opacitymask 0 graphics 111 164 221 173 null 0.25 0.5 3.75 2
d2read
end
case opacity-mask-filtered-dpi-phase-anisotropic-target
d2target 9 7
d2aa aliased
d2dpi 72 192
d2xform -1 0 0 1 7 0
d2bmp 0 3 5 a8 dpi 165 240 03fb03fb03fb03fb03fb03fb03fb03
d2opacitymask 0 graphics 255 255 255 255 0.125 0 5.125 3.375 0.125 -0.5 1.625 1.25
d2read
end
case opacity-mask-filtered-dpi-phase-bgra-default-rectangles
d2target 9 7
d2aa aliased
d2dpi 72 192
d2bmp 0 8 3 dpi 240 144 000000ca0000005c00000079000000ea000000af000000640000005c000000ea000000b6000000a3000000e0000000d3000000cd000000230000006c000000c400000043000000bb0000005d0000004a0000001400000077000000f000000030
d2opacitymask 0 graphics 255 255 255 255 null null
d2read
end
case opacity-mask-filtered-dpi-phase-shear-default-destination
d2target 9 7
d2aa aliased
d2xform -0.875 0.25 0.375 1 6 0
d2bmp 0 8 9 a8 dpi 72 168 fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03fb03
d2opacitymask 0 graphics 111 164 221 173 null -0.875 2.25 6.75 5.375
d2read
end
case opacity-mask-filtered-dpi-phase-bgra-quarter-turn
d2target 9 7
d2aa aliased
d2dpi 72 192
d2xform 0 1 -1 0 7 0
d2bmp 0 2 5 dpi 64 184 00000051000000a30000006e00000083000000b10000002e000000bf000000b1000000d8000000de
d2opacitymask 0 graphics 90 60 20 255 -0.75 -0.25 6.25 3.75 -0.25 0 3.375 2.625
d2read
end
case opacity-mask-filtered-dpi-phase-reflected-crop
d2target 9 7
d2aa aliased
d2bmp 0 4 2 a8 dpi 144 96 82916e1c5e17a999
d2xform -1 0 0 1 6 0
d2opacitymask 0 graphics 255 255 255 255 0 0 6 4 -1.125 0.25 2.25 2.75
d2read
end");
}

fn opacity_mask_stripes(w: i32, h: i32, axis: &str, parity: i32) -> String {
    let mut texels = String::new();
    for y in 0..h {
        for x in 0..w {
            let sample = if axis == "x" { x } else { y };
            texels.push_str(if (sample & 1) == (parity & 1) { "00000000" } else { "000000ff" });
        }
    }
    texels
}

fn opacity_mask_dpi_crop_cases(s: &mut String) {
    for (w, h) in [(2, 5), (2, 8), (3, 5), (8, 11)] {
        for dpi in [96, 144] {
            for axis in ["x", "y"] {
                for parity in 0..2 {
                    let texels = opacity_mask_stripes(w, h, axis, parity);
                    writeln!(s, "case opacity-mask-filtered-dpi-crop-{w}x{h}-{dpi}-{axis}-{parity}
d2target 12 6
d2aa aliased
d2bmp 0 {w} {h} {texels}
d2dpi 192 {dpi}
d2opacitymask 0 graphics 255 255 255 255 0 1 6 4 .375 .125 3.125 2.0625
d2read
end");
                }
            }
        }
    }
}

fn opacity_mask_quarter_stripes(s: &mut String, shift: i32) {
    let target = shift.saturating_add(6);
    let far_edge = shift.saturating_add(5);
    let suffix = if shift == 0 { "" } else { "-translated" };
    for (w, h) in [(2, 2), (2, 5), (3, 5)] {
        for (crop, width, right) in [("binary", 2, "1.75"), ("fractional", 3, "1.625")] {
            for (turn, matrix, tx, ty) in [
                ("identity", "1 0 0 1", shift, shift),
                ("clockwise", "0 1 -1 0", far_edge, shift),
                ("counterclockwise", "0 -1 1 0", shift, far_edge),
                ("swap", "0 1 1 0", shift, shift),
            ] {
                for axis in ["x", "y"] {
                    for parity in 0..2 {
                        let texels = opacity_mask_stripes(w, h, axis, parity);
                        writeln!(s, "case opacity-mask-filtered-quarter-stripe-{w}x{h}-{crop}-{turn}-{axis}-{parity}{suffix}
d2target {target} {target}
d2aa aliased
d2bmp 0 {w} {h} {texels}
d2xform {matrix} {tx} {ty}
d2opacitymask 0 graphics 255 255 255 255 0 0 {width} 2 .25 .25 {right} 1.75
d2read
end");
                    }
                }
            }
        }
    }
}

fn aligned_opacity_mask_cases(s: &mut String) {
    for (name, w, h, a8) in [("bgra", 2, 7, false), ("a8", 7, 2, true)] {
        let mut texels = String::new();
        for j in 0..h {
            for i in 0..w {
                let alpha = if (i & 1) == (j & 1) { "00" } else { "ff" };
                if !a8 { texels.push_str("000000"); }
                texels.push_str(alpha);
            }
        }
        let format = if a8 { "a8 " } else { "" };
        for shift in [3i32, 4, 6] {
            let (x, y) = if a8 { (0, shift) } else { (shift, 0) };
            let (r, b) = (x.saturating_add(w), y.saturating_add(h));
            writeln!(s, "case opacity-mask-aligned-{name}-{shift}
d2target 8 8
d2aa aliased
d2bmp 0 {w} {h} {format}{texels}
d2opacitymask 0 graphics 255 255 255 255 {x} {y} {r} {b} null
d2read
end");
        }
    }
}

fn opacity_mask_fraction_cases(s: &mut String) {
    let rows = "000000af00000054".repeat(7);
    let columns = "cd".repeat(7) + &"2a".repeat(7);
    writeln!(s, "case opacity-mask-fraction-aligned-bgra
d2target 8 8
d2aa aliased
d2clear 195 237 78 146
d2bmp 0 2 7 {rows}
d2opacitymask 0 graphics 132 100 202 166 3 0 5 7 null
d2read
end
case opacity-mask-fraction-aligned-a8
d2target 8 8
d2aa aliased
d2clear 192 94 8 137
d2bmp 0 7 2 a8 {columns}
d2opacitymask 0 graphics 238 56 52 157 0 3 7 5 null
d2read
end");
    for (name, mask, args) in [
        ("linear-bgra", "2 1 000000930000009e", "graphics 161 229 0 232 -0.17578125 0 1.82421875 1"),
        ("linear-a8", "2 1 a8 1de8", "gdi 79 141 10 103 -0.36328125 0 1.63671875 1"),
        ("bilinear-bgra", "2 2 0000008f00000031000000c400000049", "graphics 96 73 95 45 -0.96875 -0.53125 1.03125 1.46875"),
        ("bilinear-a8", "2 2 a8 c951ae09", "gdi 1 142 49 110 -0.15625 -0.5234375 1.84375 1.4765625"),
        ("bilinear-alpha-half", "2 2 a8 c6ceaf26", "gdi 47 230 85 240 -0.171875 -0.40234375 1.828125 1.59765625"),
        ("bilinear-green-half", "2 2 a8 bbe2d87f", "graphics 114 130 72 245 -0.44140625 -0.55859375 1.55859375 1.44140625"),
    ] {
        writeln!(s, "case opacity-mask-filtered-fraction-{name}
d2target 1 1
d2aa aliased
d2bmp 0 {mask}
d2opacitymask 0 {args} null
d2read
end");
    }
}

fn opacity_mask_dyadic_cases(s: &mut String) {
    for (name, mask, transform, content, rectangles) in [
        ("bgra-double", "2 2 00000022000000b300000077000000ec", "1 0 0 1 0 0", "graphics", ".25 .125 4.25 4.125 null"),
        ("bgra-half-quarter-turn", "4 2 00000000000000f100000055000000d9000000fd00000033000000af00000074", "0 1 -1 0 7.0625 .1875", "natural", ".0625 .5 2.0625 8.5 null"),
        ("bgra-crop-reflected-x", "2 2 00000011000000aa000000ed00000040", "-1 0 0 1 7.125 .0625", "gdi", ".1875 .3125 5.1875 3.3125 .25 .125 1.5 1.625"),
        ("bgra-crop-reversed-axis-exchange", "2 2 000000a200000012000000eb0000007c", "0 -1 -1 0 7.1875 7.125", "graphics", ".09375 .25 .9375 6.25 .0625 .125 1.75 1.625"),
        ("bgra-one-by-four-sixteen", "1 4 000000ff0000001b000000e00000003d", "1 0 0 1 .0625 .125", "natural", "0 -10.0625 3 53.9375 0 0 .75 4"),
        ("a8-padded-row-fractional-shift", "2 4 a8 336612f5a18b97ff", "1 0 0 1 .0625 -.1875", "graphics", "null null"),
        ("a8-four-by-two-crop", "4 2 a8 ae66192cfba4da16", "1 0 0 -1 .3125 6.5", "gdi", ".25 .5 6.75 2 .125 .25 3.375 1.75"),
        ("a8-eight-by-two-sixteen", "8 2 a8 12f43ae76ad89cc4f218ae24529c0b7a", "0 -1 1 0 .5 7.5", "natural", "-9.75 .25 2.25 7.25 1 .125 1.75 1.875"),
        ("a8-one-by-two-translated", "1 2 a8 23dd", "0 1 1 0 .1875 1.125", "graphics", ".0625 .25 1.0625 4.25 null"),
        ("a8-sixteen-byte-row", "16 1 a8 10f12bd437c643b84faa5b9c678e7380", "1 0 0 1 4.0625 .25", "graphics", "-8.25 0 -.25 4 null"),
        ("bgra-mixed-scale-cancelled-translation", "2 2 0000000c000000ea0000007300000091", "1 0 0 1 511.9375 -511.9375", "gdi", "-511.875 512 -495.875 513 null"),
        ("bgra-cropped-default-destination", "2 4 00000042000000ab000000a0000000120000008d0000004b000000df00000077", "0 1 1 0 1.0625 .1875", "natural", "null .125 .25 1.75 3.75"),
    ] {
        writeln!(s, "case opacity-mask-dyadic-{name}
d2target 8 8
d2aa aliased
d2clear 22 111 73 126
d2bmp 0 {mask}
d2xform {transform}
d2opacitymask 0 {content} 147 59 206 197 {rectangles}
d2read
end");
    }
}

fn opacity_mask_dyadic_dpi_cases(s: &mut String) {
    for (name, mask, target_dpi, transform, content, rectangles) in [
        ("bgra-isotropic", "2 2 dpi 192 192 00000029000000ae00000077000000ed", "", "1 0 0 1 0 0", "graphics", ".25 .125 4.25 4.125 null"),
        ("a8-anisotropic-crop", "4 2 a8 dpi 384 48 ae66192cfba4da16", "", "1 0 0 -1 .3125 6.5", "gdi", ".25 .5 6.75 2 .03125 .5 .84375 3.5"),
        ("bgra-quarter-turn", "4 2 dpi 48 384 00000000000000f100000055000000d9000000fd00000033000000af00000074", "", "0 1 -1 0 7.0625 .1875", "natural", ".0625 .5 2.0625 8.5 null"),
        ("a8-default-rectangles", "4 4 a8 dpi 48 192 d82c4fa644e219770bca995a38b65ee7", "", "-1 0 0 1 7.1875 .3125", "graphics", "null null"),
        ("bgra-cropped-default-destination", "2 4 dpi 192 48 00000042000000ab000000a0000000120000008d0000004b000000df00000077", "", "0 1 1 0 1.0625 .1875", "natural", "null .0625 .5 .875 7.5"),
        ("a8-anisotropic-target", "2 4 a8 dpi 192 384 2cc9668f994ade12", "d2dpi 192 48\n", "0 2 -.5 0 3.53125 .375", "gdi", ".125 .1875 4.125 4.1875 null"),
    ] {
        writeln!(s, "case opacity-mask-dyadic-dpi-{name}
d2target 8 8
d2aa aliased
{target_dpi}d2clear 22 111 73 126
d2bmp 0 {mask}
d2xform {transform}
d2opacitymask 0 {content} 147 59 206 197 {rectangles}
d2read
end");
    }
}

fn opacity_mask_dyadic_clipped_cases(s: &mut String) {
    for (name, mask, target_dpi, transform, content, rectangles) in [
        ("bgra-top-left", "2 2 00000022000000b300000077000000ec", "", "1 0 0 1 0 0", "graphics", ".25 .125 4.25 4.125 -.75 -.25 2 2"),
        ("a8-bottom-right", "4 2 a8 dpi 384 48 ae66192cfba4da16", "", "1 0 0 -1 .3125 6.5", "gdi", ".25 .5 8 2.25 .03125 .5 1.25 4.25"),
        ("bgra-unbounded-source", "4 2 dpi 48 192 00000000000000f100000055000000d9000000fd00000033000000af00000074", "", "0 1 -1 0 7.75 .1875", "natural", "null -inf 0 inf inf"),
        ("a8-default-destination", "4 4 a8 dpi 48 192 d82c4fa644e219770bca995a38b65ee7", "", "-1 0 0 1 7.1875 .3125", "graphics", "null .5 .125 12 inf"),
        ("bgra-reversed-source", "2 4 dpi 192 48 00000042000000ab000000a0000000120000008d0000004b000000df00000077", "", "0 1 1 0 1.0625 .1875", "natural", ".125 .125 4.125 5.125 1.25 2.5 -.125 -.25"),
        ("a8-anisotropic-target", "2 4 a8 dpi 192 384 2cc9668f994ade12", "d2dpi 192 48\n", "0 2 -.5 0 3.53125 .375", "gdi", ".125 .1875 4.125 3.6875 -.25 -inf inf .875"),
    ] {
        writeln!(s, "case opacity-mask-dyadic-clipped-{name}
d2target 8 8
d2aa aliased
{target_dpi}d2clear 22 111 73 126
d2bmp 0 {mask}
d2xform {transform}
d2opacitymask 0 {content} 147 59 206 197 {rectangles}
d2read
end");
    }
}

fn opacity_mask_integer_filter_cases(s: &mut String) {
    for (name, side, dpi, clear, bitmap, matrix, args) in [
        ("bgra-red-half", 1, "96 96", "0 0 0 0", "2 1 0000004f00000050", "1 0 0 1 0 0", "graphics 136 119 120 123 -.6875 0 1.3125 1 null"),
        ("a8-red-half", 1, "96 96", "0 0 0 0", "2 1 a8 9fa0", "1 0 0 1 0 0", "graphics 204 51 180 121 -.375 0 1.625 1 null"),
        ("a8-other-half", 1, "96 96", "0 0 0 0", "2 1 a8 4f50", "1 0 0 1 0 0", "graphics 136 119 120 243 -.6875 0 1.3125 1 null"),
        ("bgra-blue-half", 1, "96 96", "0 0 0 0", "2 1 000000bf000000c0", "1 0 0 1 0 0", "graphics 85 170 75 130 -.25 0 1.75 1 null"),
        ("bgra-three-by-five", 8, "96 96", "22 111 73 126", "2 2 00000022000000b300000077000000ec", "1 0 0 1 0 0", "graphics 147 59 206 197 .0009765625 .0009765625 6.0009765625 10.0009765625 null"),
        ("a8-seven-by-half", 8, "96 96", "22 111 73 126", "4 4 a8 da65190be7f43f8173aa2d9af4e1c428", "1 0 0 1 .125 1.375", "gdi 147 59 206 197 .0009765625 -.0029296875 28.0009765625 1.9970703125 null"),
        ("bgra-quarter-turn-dpi", 8, "96 96", "22 111 73 126", "4 2 dpi 48 192 00000000000000f100000055000000d9000000fd00000033000000af00000074", "0 1 -1 0 7.125 .25", "natural 147 59 206 197 -.0029296875 .0009765625 51.9970703125 12.0009765625 null"),
        ("a8-reflected-crop", 8, "96 96", "22 111 73 126", "4 4 a8 d82c4fa644e219770bca995a38b65ee7", "-1 0 0 1 7.25 .125", "graphics 147 59 206 197 .6259765625 1.7529296875 18.7509765625 24.5029296875 .125 .25 3.75 3.5"),
        ("a8-outside-source", 8, "96 96", "22 111 73 126", "4 2 a8 dpi 192 48 ae66192cfba4da16", "1 0 0 1 0 0", "gdi 147 59 206 197 .0009765625 .1259765625 21.0009765625 1.0009765625 -.25 .5 1.75 5.25"),
        ("bgra-cancelled-origin", 8, "96 96", "22 111 73 126", "2 2 0000000c000000ea0000007300000091", "1 0 0 1 -480 479", "natural 147 59 206 197 480.0009765625 -479.0029296875 486.0009765625 -469.0029296875 null"),
        ("a8-unit-axis-quarter-phase", 8, "96 96", "22 111 73 126", "4 2 a8 ae66192cfba4da16", "0 1 1 0 .5 .25", "gdi 147 59 206 197 -.0009765625 1.0029296875 3.9990234375 15.0029296875 null"),
        ("a8-integer-scale-red-half", 10, "48 192", "136 12 182 160", "4 1 a8 dpi 48 192 a888f7ad", "0 -.5 2 0 2 3.5625", "natural 204 120 110 237 1.4560546875 .3623046875 34.7685546875 8.7998046875 .75 0 5.875 .46875"),
    ] {
        writeln!(s, "case opacity-mask-integer-filter-{name}
d2target {side} {side}
d2aa aliased
d2dpi {dpi}
d2clear {clear}
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {args}
d2read
end");
    }
}

fn opacity_mask_fractional_filter_cases(s: &mut String) {
    for (name, side, dpi, bitmap, matrix, content, rect) in [
        ("bgra-three-quarters", 8, "96 96", "2 2 00000022000000b300000077000000ec", "1 0 0 1 0 0", "graphics", ".00048828125 .00146484375 1.50048828125 2.50146484375 null"),
        ("a8-quarter-turn-dpi", 8, "96 96", "4 2 a8 dpi 192 48 ae66192cfba4da16", "0 1 -1 0 7.125 .25", "natural", ".00146484375 .0009765625 13.00146484375 11.0009765625 null"),
        ("a8-quarter-by-seven-halves", 8, "96 96", "4 4 a8 d82c4fa644e219770bca995a38b65ee7", "1 0 0 1 0 0", "gdi", ".00048828125 .0009765625 1.00048828125 14.0009765625 null"),
        ("bgra-half-weight-phase", 8, "96 96", "2 2 0000000c000000ea0000007300000091", "1 0 0 1 0 0", "graphics", ".001953125 .001953125 6.001953125 10.001953125 null"),
        ("a8-reflected-clipped", 8, "96 96", "4 4 a8 da65190be7f43f8173aa2d9af4e1c428", "-1 0 0 1 7.25 .125", "natural", ".00244140625 .28173828125 28.12744140625 9.00048828125 -.5 .125 3.75 inf"),
        ("bgra-fifteen-and-three-quarters", 8, "96 96", "2 4 00000042000000ab000000a0000000120000008d0000004b000000df00000077", "1 0 0 1 0 0", "graphics", ".00146484375 .00048828125 31.50146484375 2.00048828125 null"),
        ("a8-anisotropic-target", 8, "48 192", "2 2 a8 d82c4fa6", "0 -.5 2 0 2 3.625", "gdi", ".0029296875 .00146484375 5.0029296875 9.50146484375 null"),
        ("bgra-cancelled-origins", 8, "96 96", "2 2 00000011000000aa000000ed00000040", "1 0 0 1 -444 -413", "natural", "444.00048828125 413.00146484375 451.00048828125 431.50146484375 null"),
        ("npot-bgra-width", 8, "96 96", "3 2 0000004f00000050000000b30000008100000025000000fc", "1 0 0 1 0 0", "graphics", ".000244140625 .000732421875 9.750244140625 9.500732421875 null"),
        ("npot-a8-padded-width", 8, "96 96", "13 2 a8 dpi 192 48 10223446586a7c8e90a2b4c6d8f4e2d0beac9a88766452402e1c", "1 0 0 1 0 0", "gdi", ".000244140625 .000732421875 9.750244140625 7.000732421875 null"),
        ("npot-a8-width-and-height", 8, "96 96", "7 3 a8 10223446586a7cf4e2d0beac9a8813204f8564bfde", "0 -1 1 0 1 7.125", "natural", ".000244140625 .001220703125 17.500244140625 6.751220703125 null"),
        ("npot-bgra-height", 8, "96 96", "2 3 0000004f00000050000000b30000008100000025000000fc", "-1 0 0 1 6.125 .0625", "graphics", ".000732421875 .000244140625 3.000732421875 2.250244140625 null"),
        ("npot-a8-cancelled-origin", 8, "96 96", "15 1 a8 10f12bd437c643b84faa5b9c678e73", "1 0 0 1 -444 413", "gdi", "444.000244140625 -412.999267578125 451.500244140625 -411.999267578125 null"),
        ("npot-bgra-cropped-target-dpi", 8, "48 192", "3 2 dpi 192 96 0000004f00000050000000b30000008100000025000000fc", "0 -.5 2 0 2 3.5625", "natural", ".000244140625 .000732421875 15.000244140625 6.500732421875 -.25 0 1.5 inf"),
    ] {
        writeln!(s, "case opacity-mask-fractional-filter-{name}
d2target {side} {side}
d2aa aliased
d2dpi {dpi}
d2clear 22 111 73 126
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {content} 147 59 206 197 {rect}
d2read
end");
    }
}

fn opacity_mask_world_scale_cases(s: &mut String) {
    for (name, dpi, bitmap, matrix, content, rect) in [
        ("bgra-dyadic", "96 96", "2 2 00000022000000b300000077000000ec", "2 0 0 .5 .25 .125", "graphics", ".125 .25 2.125 8.25 null"),
        ("a8-quarter-turn", "96 96", "4 2 a8 dpi 192 48 ae66192cfba4da16", "0 2 -.5 0 7.125 .25", "natural", ".000244140625 .0009765625 2.500244140625 9.0009765625 null"),
        ("a8-quarter-scale", "96 96", "4 4 a8 d82c4fa644e219770bca995a38b65ee7", ".25 0 0 4 0 0", "gdi", ".001953125 .000244140625 4.001953125 3.500244140625 null"),
        ("bgra-target-dpi", "48 192", "2 2 0000000c000000ea0000007300000091", "1 0 0 1 1 .25", "graphics", ".0009765625 .00048828125 12.0009765625 3.00048828125 null"),
        ("a8-reflected-npot", "96 96", "7 3 a8 10223446586a7cf4e2d0beac9a8813204f8564bfde", "-.5 0 0 2 7.125 .25", "natural", ".00048828125 .0003662109375 10.50048828125 3.3753662109375 null"),
        ("a8-padded-cancelled", "96 96", "13 2 a8 dpi 192 48 10223446586a7c8e90a2b4c6d8f4e2d0beac9a88766452402e1c", "2 0 0 .25 -444 413", "gdi", "222.0001220703125 -1651.9970703125 226.8751220703125 -1623.9970703125 null"),
        ("bgra-clipped-exchanged", "48 192", "3 2 dpi 192 96 0000004f00000050000000b30000008100000025000000fc", "0 -.25 8 0 2 3.5625", "natural", ".00048828125 .00018310546875 30.00048828125 1.62518310546875 -.25 0 1.5 inf"),
        ("bgra-dyadic-exchanged", "96 96", "2 2 0000004f00000050000000b300000081", "0 -4 .25 0 1 7.125", "graphics", ".015625 .5 1.015625 16.5 null"),
        ("a8-dyadic-dpi", "48 192", "2 4 a8 dpi 384 48 ae66192cfba4da16", "1 0 0 1 6 .25", "gdi", ".5 .25 8.5 1.25 null"),
    ] {
        writeln!(s, "case opacity-mask-world-scale-{name}
d2target 8 8
d2aa aliased
d2dpi {dpi}
d2clear 22 111 73 126
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {content} 147 59 206 197 {rect}
d2read
end");
    }
}

fn opacity_mask_affine_dyadic_cases(s: &mut String) {
    for (name, dpi, bitmap, matrix, content, rect) in [
        ("bgra-horizontal-shear", "96 96", "2 2 00000022000000b300000077000000ec", "1 0 .5 1 .25 .125", "graphics", ".125 .25 4.125 4.25 null"),
        ("a8-reflected-vertical-shear", "96 96", "4 2 a8 dpi 192 48 ae66192cfba4da16", "-2 1.5 0 .25 7.125 .25", "natural", ".125 .25 2.125 4.25 null"),
        ("a8-clipped-shear", "48 192", "4 4 a8 dpi 192 48 d82c4fa644e219770bca995a38b65ee7", "2 0 2.25 .5 .5 .125", "gdi", ".125 .125 4.125 4.125 -.5 0 2 inf"),
        ("a8-shear-cancelled-origin", "96 96", "2 2 a8 a711f14c", "1 0 .375 1 -93.25 83.125", "natural", "124.375 -83.125 128.375 -79.125 null"),
        ("bgra-rotated", "96 96", "2 2 0000004f00000050000000b300000081", ".5 .5 -.5 .5 4.125 .125", "graphics", ".125 .25 4.125 8.25 null"),
        ("a8-diagonal-reflected", "96 96", "4 2 a8 dpi 192 48 ae66192cfba4da16", "-1 -1 -1 1 7.125 4.125", "gdi", ".125 .0625 4.125 4.0625 null"),
        ("a8-diagonal-target-dpi", "48 192", "4 2 a8 ae66192cfba4da16", "2 .5 -2 .5 8.25 .125", "natural", ".25 .125 4.25 2.125 null"),
    ] {
        writeln!(s, "case opacity-mask-affine-dyadic-{name}
d2target 8 8
d2aa aliased
d2dpi {dpi}
d2clear 22 111 73 126
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {content} 147 59 206 197 {rect}
d2read
end");
    }
}

fn opacity_mask_affine_phase_cases(s: &mut String) {
    for (name, side, dpi, clear, bitmap, matrix, brush_rect) in [
        ("opacity-mask-affine-phase-bgra-rotation", 8, "96 96", "22 111 73 126", "2 2 00000022000000b300000077000000ec", ".75 .5 -.5 .75 3 .5", "graphics 147 59 206 197 0.000244140625 0.000244140625 4.000244140625 4.000244140625 null"),
        ("opacity-mask-affine-phase-a8-padded-reflection", 8, "96 96", "22 111 73 126", "7 2 a8 10223446586a7cf4e2d0beac9a88", ".625 .375 .375 -.625 .25 4", "natural 147 59 206 197 0.001708984375 0.001708984375 14.001708984375 4.001708984375 null"),
        ("opacity-mask-affine-phase-bgra-cropped-dpi", 8, "48 192", "22 111 73 126", "3 2 dpi 192 48 0000004f00000050000000b30000008100000025000000fc", "1.5 .25 -.5 .375 5 .25", "gdi 147 59 206 197 0.000244140625 0.000244140625 6.000244140625 4.000244140625 -.5 -.125 1.5 inf"),
        ("opacity-mask-affine-phase-a8-dyadic-rotated-npot", 8, "96 96", "22 111 73 126", "3 3 a8 10223446586ac8f4e2", ".5 .5 -.5 .5 3 .25", "natural 147 59 206 197 0.000244140625 0.000244140625 6.000244140625 6.000244140625 null"),
        ("opacity-mask-affine-phase-bgra-mixed-affine", 10, "48 192", "0 235 138 65", "1 2 dpi 96 384 00000050000000ea", "-0.25 -0.09375 -3 0.75 14.125 3.5", "natural 165 29 71 223 -13.2451171875 -1.45245361328125 50.7548828125 0.54754638671875 0 0 1 0.5"),
        ("opacity-mask-affine-phase-a8-near-parallel", 10, "48 192", "30 251 133 132", "7 5 a8 dpi 48 48 8f40e06e58012ed597b4e75e091038f4b34c155bfca09a98e006e7ad8a80cca0fe0e9f", "-0.25 -0.15625 -3 0.125 14.75 3.65625", "natural 106 10 52 71 -0.498046875 1.750244140625 3.626953125 13.250244140625 5.875 1.75 10 7.5"),
        ("opacity-mask-affine-phase-a8-cancelled-origins", 10, "96 96", "191 81 231 68", "1 2 a8 dpi 48 48 acf5", "0.1875 0.0625 0.125 -0.375 -28.5625 -66.40625", "graphics 77 255 132 144 281.521484375 -147.8720703125 313.521484375 -139.8720703125 0.25 1.25 1.25 3.25"),
        ("opacity-mask-filtered-affine-boundary-control", 10, "48 192", "114 204 201 83", "1 4 dpi 48 48 0000003f0000005c0000004100000044", "0.375 0.03125 0.25 -0.1875 2.5 3.5", "natural 3 157 207 82 -13.5 -0.25 18.5 31.75 0 0 2 8"),
    ] {
        writeln!(s, "case {name}
d2target {side} {side}
d2aa aliased
d2dpi {dpi}
d2clear {clear}
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {brush_rect}
d2read
end");
    }
}

fn opacity_mask_axis_weight_phase_cases(s: &mut String) {
    for (name, size, dpi, clear, bitmap, matrix, brush_rect) in [
        ("opacity-mask-axis-weight-phase-bgra-nearest-width", "8 8", "96 96", "22 111 73 126", "3 2 0000004f00000050000000b30000008100000025000000fc", "1 0 0 1 0 0", "graphics 147 59 206 197 0.0 0.0 6.0 2.5 null"),
        ("opacity-mask-axis-weight-phase-bgra-nearest-height", "8 8", "96 96", "22 111 73 126", "2 3 0000004f00000050000000b30000008100000025000000fc", "-1 0 0 1 7 .125", "gdi 147 59 206 197 0.000244140625 0.0 3.500244140625 7.5 null"),
        ("opacity-mask-axis-weight-phase-a8-nearest-from-row-width", "8 8", "96 96", "22 111 73 126", "12 2 a8 10223446586a7c8e90a2b4c6f4e2d0beac9a88766452402e", "1 0 0 1 0 .125", "natural 147 59 206 197 0.0 0.0 39.0 3.0 null"),
        ("opacity-mask-axis-weight-phase-a8-quarter-turn-padded-width", "8 8", "96 96", "22 111 73 126", "7 2 a8 10223446586a7cf4e2d0beac9a88", "0 1 -1 0 7.125 .25", "graphics 147 59 206 197 0.0 0.000244140625 10.5 6.500244140625 null"),
        ("opacity-mask-axis-weight-phase-a8-target-and-bitmap-dpi", "8 8", "48 192", "22 111 73 126", "3 2 a8 dpi 192 48 8c61f73ad201", "0 -.25 4 0 1 3.5625", "gdi 147 59 206 197 0.0 0.000244140625 12.0 2.500244140625 -.25 -.125 1.5 inf"),
        ("opacity-mask-axis-weight-phase-bgra-floor-numerator-lattice", "8 8", "96 96", "22 111 73 126", "2 2 00000022000000b300000077000000ec", "1 0 0 1 .25 .125", "graphics 147 59 206 197 0.00390625 0.00048828125 12.00390625 6.50048828125 null"),
        ("opacity-mask-axis-weight-phase-a8-cancelled-origins", "8 8", "96 96", "22 111 73 126", "13 2 a8 10223446586a7c8e90a2b4c6d8f4e2d0beac9a88766452402e1c", "2 0 0 .5 -444 413", "natural 147 59 206 197 222.0 -825.99951171875 231.75 -820.99951171875 null"),
        ("opacity-mask-filtered-axis-nearest-boundary-control", "10 10", "192 96", "207 159 237 46", "3 4 a8 dpi 48 48 3a5d6951ad875f31583a1f51", "-1 0 0 0.25 3.71875 1.3125", "natural 70 126 40 181 -2.656005859375 10.0009765625 0.609619140625 42.3759765625 0.5 1.25 5.25 5.875"),
    ] {
        writeln!(s, "case {name}
d2target {size}
d2aa aliased
d2dpi {dpi}
d2clear {clear}
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {brush_rect}
d2read
end");
    }
}

fn opacity_mask_affine_weight_phase_cases(s: &mut String) {
    for (name, size, dpi, clear, bitmap, matrix, brush_rect) in [
        ("opacity-mask-affine-weight-phase-bgra-diagonal-nearest", "8 8", "96 96", "22 111 73 126", "3 3 0000004f00000050000000b30000008100000025000000fc00000007000000fc00000036", ".5 .5 -.5 .5 4 .25", "graphics 147 59 206 197 0.0 0.0 6.0 6.0 null"),
        ("opacity-mask-affine-weight-phase-a8-diagonal-mixed-rounding", "8 8", "96 96", "22 111 73 126", "7 2 a8 10223446586a7cf4e2d0beac9a88", ".5 .5 -.5 .5 3 .25", "gdi 147 59 206 197 0.0 0.000244140625 14.0 4.000244140625 null"),
        ("opacity-mask-affine-weight-phase-a8-reflected-row-words", "8 8", "96 96", "22 111 73 126", "12 2 a8 10223446586a7c8e90a2b4c6f4e2d0beac9a88766452402e", ".5 .5 .5 -.5 0 4", "natural 147 59 206 197 0.0 0.0 24.0 4.0 null"),
        ("opacity-mask-affine-weight-phase-bgra-clipped-dpi", "8 8", "48 192", "22 111 73 126", "3 2 dpi 192 48 0000004f00000050000000b30000008100000025000000fc", "1 .25 -1 .25 7 .125", "gdi 147 59 206 197 0.0 0.0 6.0 4.0 -.25 -.125 1.5 inf"),
        ("opacity-mask-affine-weight-phase-bgra-nondyadic-inverse", "8 8", "96 96", "22 111 73 126", "3 3 0000004f00000050000000b30000008100000025000000fc00000007000000fc00000036", ".75 .5 -.5 .75 4 .25", "graphics 147 59 206 197 0.0 0.0 6.0 6.0 null"),
        ("opacity-mask-affine-weight-phase-a8-cancelled-origins", "8 8", "96 96", "22 111 73 126", "6 2 a8 1022344658f435b4c60d94d4", ".5 .5 -.5 .5 -6.25 -2", "natural 147 59 206 197 12.0 -7.999755859375 24.0 -3.999755859375 null"),
        ("opacity-mask-filtered-affine-nearest-boundary-control", "10 10", "48 192", "203 108 248 173", "3 2 dpi 384 96 000000480000008c000000cc0000002f00000080000000af", "16 4 -16 4 14.75 0.59375", "natural 189 123 124 94 0.40625 0.03125 4.53125 0.5 0.21875 0.3125 0.734375 1.25"),
    ] {
        writeln!(s, "case {name}
d2target {size}
d2aa aliased
d2dpi {dpi}
d2clear {clear}
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {brush_rect}
d2read
end");
    }
}

fn opacity_mask_fine_axis_scale_cases(s: &mut String) {
    for (name, size, dpi, clear, bitmap, matrix, brush_rect) in [
        ("opacity-mask-fine-axis-scale-bgra-nearest-eighth", "8 8", "96 96", "22 111 73 126", "3 3 0000004f00000050000000b30000008100000025000000fc00000007000000fc00000036", "1 0 0 1 0 0", "graphics 147 59 206 197 0.0 0.0 1.125 3.375 null"),
        ("opacity-mask-fine-axis-scale-a8-sixteenth-nearest", "8 8", "96 96", "22 111 73 126", "3 5 a8 10223446586a7c8e90a2f4e2d0beac", "1 0 0 1 .125 0", "gdi 147 59 206 197 0.0 0.0 3.1875 10.9375 null"),
        ("opacity-mask-fine-axis-scale-a8-quarter-turn", "8 8", "96 96", "22 111 73 126", "7 2 a8 10223446586a7cf4e2d0beac9a88", "0 1 -1 0 5.125 .25", "natural 147 59 206 197 0.0 0.000244140625 7.4375 2.750244140625 null"),
        ("opacity-mask-fine-axis-scale-bgra-reflected-eighth", "8 8", "96 96", "22 111 73 126", "2 3 0000004f00000050000000b30000008100000025000000fc", "-1 0 0 1 3 .25", "gdi 147 59 206 197 0.000244140625 0.0 1.250244140625 4.875 null"),
        ("opacity-mask-fine-axis-scale-a8-clipped-dpi", "8 8", "48 192", "22 111 73 126", "3 2 a8 dpi 192 48 8c61f73ad201", "0 -.5 4 0 1 3.5625", "graphics 147 59 206 197 0.0 0.000244140625 3.9375 3.250244140625 -.25 -.125 1.5 inf"),
        ("opacity-mask-fine-axis-scale-bgra-sixteenth-scaled-device", "8 8", "96 96", "22 111 73 126", "3 3 0000004f00000050000000b30000008100000025000000fc00000007000000fc00000036", "2 0 0 .5 .25 .125", "graphics 147 59 206 197 0.0 0.0 1.59375 9.375 null"),
        ("opacity-mask-fine-axis-scale-a8-sixteenth-near-maximum", "8 8", "96 96", "22 111 73 126", "3 3 a8 10223446586ac8f4e2", "-1 0 0 1 12 .25", "natural 147 59 206 197 0.0 0.0 47.8125 23.8125 null"),
        ("opacity-mask-filtered-fine-scale-near-boundary-8", "24 1", "48 192", "0 0 0 0", "8 8 a8 dpi 48 192 0000000000000000ffffffffffffffff0000000000000000ffffffffffffffff0000000000000000ffffffffffffffff0000000000000000ffffffffffffffff", "0 0.125 8 0 0 0", "graphics 255 255 255 255 0.001953125 -10.6917724609375 64.001953125 17.0582275390625 0 0 16 4"),
        ("opacity-mask-filtered-fine-scale-near-boundary-16", "16 1", "384 48", "0 0 0 0", "8 8 dpi 48 192 00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff", "0.0625 0 0 -8 0 32", "graphics 255 255 255 255 -184.509765625 0.0001220703125 101.490234375 4.0001220703125 0 0 16 4"),
    ] {
        writeln!(s, "case {name}
d2target {size}
d2aa aliased
d2dpi {dpi}
d2clear {clear}
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {brush_rect}
d2read
end");
    }
}

fn tess_centered_curve_vertex_cases(s: &mut String) {
    for (name, geometry, tolerance) in [
        ("short-y", "d2ell 0 0 98304 562949953421312 262144", "0"),
        ("short-x", "d2ell 0 98304 0 262144 562949953421312", "0"),
        ("filled-cubic", "d2path 0 alt m 196608.0625 -562949953421312 c -49152.015625 -914793674309632 -49152.015625 -281474976710656 -688128.21875 -211106232532992 -294912.09375 -351843720888320 z", "3377.6997205278722"),
        ("rounded-control", "d2rrect 0 -4503599627370496 -786432 4503599627370496 0 3377699720527872 245760", "45035.996273704957"),
        ("sweep-control", "d2ell 0 35184372088832 65536 70368744177664 262144", "985.16241848729601"),
        ("step-control", "d2ell 0 131072 26388279066624 262144 70368744177664", "1407.3748835532799"),
    ] {
        writeln!(s, "case tess-centered-curve-vertices-{name}
{geometry}
d2tess 0 {tolerance}
end");
    }
}

fn tess_centered_cancellation_cases(s: &mut String) {
    for (name, geometry) in [
        ("positive", "d2path 0 wind m -562949953421312 0 c -562949953421312 32768 562949953421312 -32767.96875 562949953421312 0 562949953421312 -65536 -562949953421312 -65536 z"),
        ("negative", "d2path 0 wind m -562949953421312 0 c -562949953421312 -32768 562949953421312 32767.96875 562949953421312 0 562949953421312 65536 -562949953421312 65536 z"),
        ("transposed", "d2path 0 wind m 0 -562949953421312 c 32768 -562949953421312 -32767.96875 562949953421312 0 562949953421312 -65536 562949953421312 -65536 -562949953421312 z"),
        ("zero", "d2path 0 wind m -562949953421312 0 c -562949953421312 32768 562949953421312 -32768 562949953421312 0 562949953421312 -65536 -562949953421312 -65536 z"),
        ("wide", "d2path 0 wind m -4503599627370496 0 c -4503599627370496 262144 4503599627370496 -262143.96875 4503599627370496 0 4503599627370496 -327680 -4503599627370496 -327680 z"),
        ("coarse-minor", "d2path 0 wind m -562949953421312 0 c -562949953421312 524288 562949953421312 -524287.96875 562949953421312 0 562949953421312 -1048576 -562949953421312 -1048576 z"),
    ] {
        writeln!(s, "case tess-centered-cancellation-{name}
{geometry}
d2tess 0 0
end");
    }
}

fn tess_recut_right_boundary_cases(s: &mut String) {
    let left = [(1_i64, 3_i64), (-7, 3), (-1, 9)];
    let upright = [(1, 3), (1, 11), (7, -3)];
    let horizontal = [(1, 3), (9, 3), (1, -5)];
    let retraced = [(1, 3), (-1, 5), (3, 1)];
    let contours = [left, upright, horizontal, retraced];
    let mut reversed_left = left;
    reversed_left.reverse();
    for (name, fill, scale, ordered) in [
        ("alternate", "alt", 1_i64 << 42, contours),
        ("reordered", "alt", 1_i64 << 42, [retraced, left, upright, horizontal]),
        ("reversed", "alt", 1_i64 << 42, [reversed_left, upright, horizontal, retraced]),
        ("winding", "wind", 1_i64 << 42, contours),
        ("fixed-grid", "alt", 1_i64 << 20, contours),
        ("near-parallel-alternate", "alt", 1_i64 << 39, contours),
        ("near-parallel-winding", "wind", 1_i64 << 39, contours),
    ] {
        write!(s, "case tess-recut-right-boundary-{name}\nd2path 0 {fill}");
        for points in ordered {
            write!(s, " m");
            for (x, y) in points {
                write!(s, " {} {}", x.wrapping_mul(scale), y.wrapping_mul(scale));
            }
            write!(s, " z");
        }
        writeln!(s, "\nd2tess 0 273\nend");
    }
    for (name, geometry) in [
        ("near-parallel-anisotropic-grid", "d2path 0 alt m -39582418599936 20890720927744 -39582418599936 29686813949952 -52776558133248 23089744183296 z m -39582418599936 20890720927744 -57174604644352 20890720927744 -28587302322176 15393162788864 z m -39582418599936 20890720927744 -39582418599936 12094627905536 -21990232555520 20890720927744 z m -39582418599936 20890720927744 -41781441855488 21990232555520 -30786325577728 16492674416640 z"),
        ("near-parallel-shallow-control", "d2path 0 wind m -67553994410557440 -140737488355328 -81064793292668928 -140737488355328 -81064793292668928 -114349209288704 z m -67553994410557440 -140737488355328 -67553994410557440 -35184372088832 -40532396646334464 -193514046488576 z m -67553994410557440 -140737488355328 -45035996273704960 -140737488355328 -67553994410557440 -219902325555200 z m -67553994410557440 -140737488355328 -76561193665298432 -123145302310912 -58546795155816448 -158329674399744 z"),
    ] {
        writeln!(s, "case tess-recut-right-boundary-{name}
{geometry}
d2tess 0 273
end");
    }
}

fn tess_leftward_overlap_cases(s: &mut String) {
    for (name, geometry) in [
        ("alternate", "d2path 0 alt m 74766790688768 43980465111040 74766790688768 26388279066624 48378511622144 39582418599936 z m 74766790688768 43980465111040 39582418599936 43980465111040 101155069755392 57174604644352 z m 74766790688768 43980465111040 74766790688768 61572651155456 109951162777600 43980465111040 z m 74766790688768 43980465111040 65970697666560 39582418599936 79164837199872 46179488366592 z"),
        ("anisotropic-grid", "d2path 0 alt m -108086391056891904 -10995116277760 -108086391056891904 -15393162788864 -121597189939003392 -13194139533312 z m -108086391056891904 -10995116277760 -126100789566373888 -10995116277760 -63050394783186944 0 z m -108086391056891904 -10995116277760 -108086391056891904 -1099511627776 -49539595901075456 -10995116277760 z m -108086391056891904 -10995116277760 -117093590311632896 -13194139533312 -94575592174780416 -7696581394432 z"),
        ("winding-reversed", "d2path 0 wind m -1125899906842624 -201326592 -5629499534213120 -201326592 2251799813685248 -100663296 z m -4503599627370496 -234881024 -1125899906842624 -335544320 -1125899906842624 -201326592 z m 3377699720527872 -201326592 -1125899906842624 -67108864 -1125899906842624 -201326592 z m -562949953421312 -184549376 -1688849860263936 -218103808 -1125899906842624 -201326592 z"),
        ("other-predecessor-control", "d2path 0 alt m -5497558138880 -37383395344384 -5497558138880 -19791209299968 -12094627905536 -32985348833280 z m -5497558138880 -37383395344384 -14293651161088 -37383395344384 0 -48378511622144 z m -5497558138880 -37383395344384 -5497558138880 -54975581388800 3298534883328 -37383395344384 z m -5497558138880 -37383395344384 -7696581394432 -32985348833280 -2199023255552 -43980465111040 z"),
    ] {
        writeln!(s, "case tess-leftward-overlap-{name}
{geometry}
d2tess 0 273
end");
    }
}

fn tess_thin_tip_ear_cases(s: &mut String) {
    for (name, geometry) in [
        ("alternate", "d2path 0 alt m -45035996273704960 211106232532992 -45035996273704960 52776558133248 -58546795155816448 193514046488576 z m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m -9007199254740992 211106232532992 -45035996273704960 387028092977152 -45035996273704960 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106232532992 -45035996273704960 211106232532992 z"),
        ("reordered", "d2path 0 alt m -45035996273704960 211106232532992 -45035996273704960 52776558133248 -58546795155816448 193514046488576 z m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106232532992 -45035996273704960 211106232532992 z m -9007199254740992 211106232532992 -45035996273704960 387028092977152 -45035996273704960 211106232532992 z"),
        ("equal-binary64-height-alternate", "d2path 0 alt m 318767104 3518437208883200 318767104 2392537302040576 218103808 3236962232172544 z m 318767104 3518437208883200 184549376 3518437208883200 469762048 4785074604081152 z m 318767104 3518437208883200 318767104 4644337115725824 452984832 3518437208883200 z m 318767104 3518437208883200 251658240 2955487255461888 335544320 3659174697238528 z"),
        ("equal-binary64-height-winding", "d2path 0 wind m 2061584302080 12384898975268864 3161095929856 12384898975268864 2336462209024 15762598695796736 z m 2061584302080 12384898975268864 2061584302080 16888498602639360 687194767360 6755399441055744 z m 2061584302080 12384898975268864 962072674304 12384898975268864 2061584302080 7881299347898368 z m 2061584302080 12384898975268864 2336462209024 13510798882111488 1511828488192 10133099161583616 z"),
    ] {
        writeln!(s, "case tess-thin-tip-ear-{name}
{geometry}
d2tess 0 273
end");
    }
}

fn tess_leftward_closure_cases(s: &mut String) {
    for (name, geometry) in [
        ("wide-x", "m 40532396646334464 28587302322176 27021597764222976 21990232555520 54043195528445952 35184372088832 z m 76561193665298432 28587302322176 40532396646334464 46179488366592 40532396646334464 28587302322176 z m 40532396646334464 28587302322176 40532396646334464 10995116277760 13510798882111488 24189255811072 z m 40532396646334464 28587302322176 4503599627370496 28587302322176 67553994410557440 41781441855488 z"),
        ("negative-y", "m 13194139533312 -38482906972160 8796093022208 -40681930227712 15393162788864 -37383395344384 z m 13194139533312 -38482906972160 13194139533312 -49478023249920 0 -42880953483264 z m 41781441855488 -38482906972160 13194139533312 -34084860461056 13194139533312 -38482906972160 z m 13194139533312 -38482906972160 -10995116277760 -38482906972160 30786325577728 -29686813949952 z"),
    ] {
        for (fill, mode) in [("wind", "winding"), ("alt", "alternate")] {
            writeln!(s, "case tess-leftward-closure-{name}-{mode}
d2path 0 {fill} {geometry}
d2tess 0 273
end");
        }
    }
}

fn tess_leftward_first_crossing_cases(s: &mut String) {
    for (name, geometry) in [
        ("shared-tip-winding", "d2path 0 wind m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106232532992 -45035996273704960 211106232532992 z"),
        ("shared-tip-alternate", "d2path 0 alt m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106232532992 -45035996273704960 211106232532992 z"),
        ("anisotropic-alternate", "d2path 0 alt m 654311424 228698418577408 486539264 -1882363906752512 704643072 862017116176384 z m 788529152 1917548278841344 654311424 228698418577408 -150994944 211106232532992 z"),
        ("negative-y-winding", "d2path 0 wind m -6871947673600 -74766790688768 -22539988369408 -233096465088512 -10170482556928 -233096465088512 z m -7971459301376 -127543348822016 -20066087206912 -708085488287744 -10170482556928 -233096465088512 z"),
    ] {
        writeln!(s, "case tess-leftward-first-crossing-{name}
{geometry}
d2tess 0 273
end");
    }
}

fn tess_shared_row_crossing_cases(s: &mut String) {
    for (name, geometry) in [
        ("winding", "d2path 0 wind m -58546795155816448 193514046488576 -45035996273704960 52776558133248 -45035996273704960 211106232532992 z m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m -45035996273704960 211106232532992 -45035996273704960 387028092977152 -9007199254740992 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106232532992 -45035996273704960 211106232532992 z"),
        ("reordered-winding", "d2path 0 wind m -58546795155816448 193514046488576 -45035996273704960 52776558133248 -45035996273704960 211106232532992 z m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106232532992 -45035996273704960 211106232532992 z m -45035996273704960 211106232532992 -45035996273704960 387028092977152 -9007199254740992 211106232532992 z"),
        ("left-edge-below", "d2path 0 wind m -58546795155816448 193514046488576 -45035996273704960 52776558133248 -45035996273704960 211106232532992 z m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m -45035996273704960 211106232532992 -45035996273704960 387028092977152 -9007199254740992 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106215755776 -45035996273704960 211106232532992 z"),
        ("left-edge-above", "d2path 0 wind m -58546795155816448 193514046488576 -45035996273704960 52776558133248 -45035996273704960 211106232532992 z m -27021597764222976 281474976710656 -58546795155816448 158329674399744 -45035996273704960 211106232532992 z m -45035996273704960 211106232532992 -45035996273704960 387028092977152 -9007199254740992 211106232532992 z m 4503599627370496 404620279021568 -72057594037927936 211106249310208 -45035996273704960 211106232532992 z"),
        ("level-projection-winding", "d2path 0 wind m -153133382446874624 -74766790688768 -153133382446874624 -109951162777600 -207176577975320576 -83562883710976 z m -81075788408946688 -74766790688768 -153133382446874624 -39582418599936 -153133382446874624 -74766790688768 z m -153133382446874624 -74766790688768 -225190976484802560 -74766790688768 -108097386173169664 -52776558133248 z m -153133382446874624 -74766790688768 -180154980211097600 -87960930222080 -135118983937392640 -65970697666560 z"),
        ("level-projection-alternate", "d2path 0 alt m -6047313952768 12094627905536 -7284264534016 12094627905536 -4535485464576 36283883716608 z m -6047313952768 12094627905536 -6047313952768 3298534883328 -6322191859712 5497558138880 z m -4535485464576 12094627905536 -6047313952768 38482906972160 -6047313952768 12094627905536 z m -6047313952768 12094627905536 -6184752906240 9895604649984 -5497558138880 20890720927744 z"),
        ("level-below-start-tall-alternate", "d2path 0 alt m 9895604649984 380431023210496 3298534883328 274877906944000 14293651161088 450799767388160 z m 9895604649984 380431023210496 9895604649984 134140418588672 -7696581394432 204509162766336 z m 9895604649984 380431023210496 -16492674416640 380431023210496 23089744183296 591537255743488 z m 9895604649984 380431023210496 9895604649984 626721627832320 18691697672192 380431023210496 z"),
        ("level-below-start-tall-winding", "d2path 0 wind m 9895604649984 380431023210496 9895604649984 134140418588672 -7696581394432 204509162766336 z m 9895604649984 380431023210496 3298534883328 274877906944000 14293651161088 450799767388160 z m 9895604649984 380431023210496 9895604649984 626721627832320 18691697672192 380431023210496 z m 9895604649984 380431023210496 -16492674416640 380431023210496 23089744183296 591537255743488 z"),
        ("level-below-start-wide-winding", "d2path 0 wind m 4398046511104 100663296 -30786325577728 234881024 -30786325577728 100663296 z m -30786325577728 100663296 -35184372088832 83886080 -21990232555520 134217728 z m -30786325577728 100663296 -30786325577728 -33554432 -57174604644352 67108864 z m -30786325577728 100663296 -65970697666560 100663296 -4398046511104 201326592 z"),
        ("level-below-start-shifted-winding", "d2path 0 wind m 114349209288704 207807697649664 74766790688768 207807697649664 136339441844224 251788162760704 z m 114349209288704 207807697649664 105553116266496 190215511605248 131941395333120 242992069738496 z m 153931627888640 207807697649664 114349209288704 304564720893952 114349209288704 207807697649664 z m 114349209288704 207807697649664 114349209288704 181419418583040 92358976733184 181419418583040 z"),
        ("rounded-zero-winding", "d2path 0 wind m -6597069766656 201326592 -68169720922112 100663296 -32985348833280 100663296 z m -32985348833280 100663296 -32985348833280 234881024 2199023255552 100663296 z m -24189255811072 134217728 -37383395344384 83886080 -32985348833280 100663296 z m -59373627899904 67108864 -32985348833280 -33554432 -32985348833280 100663296 z"),
        ("rounded-zero-reordered-winding", "d2path 0 wind m 13194139533312 -83886080 -21990232555520 50331648 -21990232555520 -83886080 z m -21990232555520 -83886080 -26388279066624 -100663296 -13194139533312 -50331648 z m -21990232555520 -83886080 -21990232555520 -218103808 -48378511622144 -117440512 z m -21990232555520 -83886080 -57174604644352 -83886080 4398046511104 16777216 z"),
        ("rounded-zero-alternate", "d2path 0 alt m 32985348833280 16777216 -28587302322176 -83886080 6597069766656 -83886080 z m 6597069766656 -83886080 6597069766656 50331648 41781441855488 -83886080 z m 15393162788864 -50331648 2199023255552 -100663296 6597069766656 -83886080 z m -19791209299968 -117440512 6597069766656 -218103808 6597069766656 -83886080 z"),
        ("rounded-zero-collinear-ear-control", "d2path 0 alt m 23925373020405760 0 7036874417766400 -53687091200 -23362423066984448 -150323855360 z m 30680772461461504 21474836480 7036874417766400 -53687091200 -1688849860263936 -53687091200 z"),
    ] {
        writeln!(s, "case tess-shared-row-crossing-{name}
{geometry}
d2tess 0 273
end");
    }
}

fn tess_centered_grid_bounds_cases(s: &mut String) {
    for (name, geometry, tolerance) in [
        ("straight-grid-y", "d2path 0 alt m -562949953421312 -2097152 -281474976710656 -2097152 -281474976710656 75674.453125 -562949953421312 75674.453125 z m 281474976710656 -2.2351741790771484e-08 562949953421312 -2.2351741790771484e-08 562949953421312 9.9776482582092293e-06 281474976710656 9.9776482582092293e-06 z", "0"),
        ("straight-grid-x", "d2path 0 wind m -0.0078124888241291046 1.7293822569102705e+18 -0.0078124888241291046 2.8823037615171174e+18 -0.0078123696148395538 2.8823037615171174e+18 -0.0078123696148395538 1.7293822569102705e+18 z m -589824 -1.7293822569102705e+18 -589824 -5.7646075230342349e+17 0.000244140625 -5.7646075230342349e+17 0.000244140625 -1.7293822569102705e+18 z", "0"),
        ("cancellation", "d2path 0 wind m -562949953421312 0 c -562949953421312 1048576 562949953421312 -1048575.75 562949953421312 0 562949953421312 -2097152 -562949953421312 -2097152 z", "0"),
        ("ellipse", "d2ell 0 0 196608 562949953421312 524288", "0"),
        ("ellipse-offset", "d2ell 0 0 294912 562949953421312 262144", "0"),
        ("triangle", "d2path 0 alt m -1020346790576128 43980465111040 -738871813865472 -167125767421952 -633318697598976 -246290604621824 z", ".25"),
        ("triangle-rotated", "d2path 0 alt m -738871813865472 -167125767421952 -633318697598976 -246290604621824 -1020346790576128 43980465111040 z", ".25"),
        ("pentagon", "d2path 0 wind m 0.07421875 0 0.00390625 -4222124650659840 0.0859375 -2533274790395904 0.01171875 1407374883553280 0.0625 -4785074604081152 z", ".25"),
        ("subdivision", "d2path 0 alt m 1.5489362063812436e+24 3.7778931862957162e+22 c 1.5111572745182865e+24 4.1320706725109396e+22 1.624494070107158e+24 5.3126622932283509e+22 1.2089258196146292e+24 1.8889465931478581e+22 1.5489362063812436e+24 4.1320706725109396e+22 z h -6.0446290980731459e+23 3.7778931862957162e+22 3.0223145490365729e+24 5.6668397794435743e+22 -6.0446290980731459e+23 7.5557863725914323e+22 z", "2.9514790517935283e+20"),
    ] {
        writeln!(s, "case tess-centered-grid-bounds-{name}
{geometry}
d2tess 0 {tolerance}
end");
    }
}

fn tess_centered_hollow_cubic_vertex_cases(s: &mut String) {
    for (name, geometry, tolerance) in [
        ("minor-y", "d2path 0 alt m -4503599627370496 -301989888 c 1407374883553280 -16777216 -6473924464345088 -335544320 -4785074604081152 33554432 1125899906842624 50331648 z h 6755399441055744 -469762048 11258999068426240 67108864 6755399441055744 67108864 z", "22517.998136852479"),
        ("minor-x", "d2path 0 alt m -301989888 -4503599627370496 c -16777216 1407374883553280 -335544320 -6473924464345088 33554432 -4785074604081152 50331648 1125899906842624 z h -469762048 6755399441055744 67108864 11258999068426240 67108864 6755399441055744 z", "22517.998136852479"),
        ("negative-major", "d2path 0 alt m 5066549580791808 -1.983393922805251e+23 c 11258999068426240 -2.2667359117774297e+23 10133099161583616 -1.6056046041756794e+23 11821949021847552 -2.4556305710922155e+23 12947848928690176 -2.8334198897217871e+23 z h 29273397577908224 -3.4001038676661446e+23 38280596832649216 -3.7778931862957162e+22 29273397577908224 -3.7778931862957162e+22 z", "377789318629.57159"),
    ] {
        writeln!(s, "case tess-centered-hollow-cubic-vertices-{name}
{geometry}
d2tess 0 {tolerance}
end");
    }
}

fn tess_joined_peak_return_cases(s: &mut String) {
    for (name, geometry) in [
        ("both-leftward", "d2path 0 wind m 755914244096 -1.6212958658533786e+17 1030792151040 -1.9815838360430182e+17 1271310319616 -1.125899906842624e+17 755914244096 -2.0266198323167232e+17 1408749273088 -1.080863910568919e+17 z"),
        ("rotated", "d2path 0 wind m 1030792151040 -1.9815838360430182e+17 1271310319616 -1.125899906842624e+17 755914244096 -2.0266198323167232e+17 1408749273088 -1.080863910568919e+17 755914244096 -1.6212958658533786e+17 z"),
        ("reversed", "d2path 0 wind m 1408749273088 -1.080863910568919e+17 755914244096 -2.0266198323167232e+17 1271310319616 -1.125899906842624e+17 1030792151040 -1.9815838360430182e+17 755914244096 -1.6212958658533786e+17 z"),
        ("wide-x", "d2path 0 wind m 24769797950537728 -633318697598976 33776997205278720 -774056185954304 41658296553177088 -439804651110400 24769797950537728 -791648371998720 46161896180547584 -422212465065984 z"),
        ("level-peaks", "d2path 0 wind m 5.7646075230342349e+18 -7.8398662313265594e+19 2.7381885734412616e+18 -1.7985575471866813e+20 5.1881467707308114e+18 -7.8398662313265594e+19 4.0352252661239644e+18 -1.4757395258967641e+20 3.3146493257446851e+18 -1.152921504606847e+20 z"),
        ("offset-shape", "d2path 0 wind m 27380416512 -1.170935903116329e+17 18253611008 -2.206763817411543e+17 22548578304 -1.2159718993900339e+17 19864223744 -1.8915118434956083e+17 15032385536 -1.6663318621270835e+17 z"),
    ] {
        writeln!(s, "case tess-joined-peak-return-{name}
{geometry}
d2tess 0 .25
end");
    }
}

fn combine_fixed_rank_one_ellipse_cases(s: &mut String) {
    for (name, commands) in [
        ("hollow-union", "d2ell 0 0 0 4 1\nd2xf 1 0 -16777216 -16777216 50331648 50331648 0 0\nd2combine 1 1 union 16777216"),
        ("hollow-intersect", "d2ell 0 0 0 2 1\nd2xf 1 0 -65536 131072 -131072 262144 -131072 196608\nd2combine 1 1 intersect 32768"),
        ("shifted-union", "d2ell 0 -5.125 -5.125 0.125 0.125\nd2xf 1 0 -33554432 -33554432 33554432 33554432 8388608 0\nd2combine 1 1 union 6291456"),
        ("shifted-intersect", "d2ell 0 0 1.625 0.125 0.125\nd2xf 1 0 33554432 -16777216 33554432 -16777216 67108864 -83886080\nd2combine 1 1 intersect 20971520"),
    ] {
        writeln!(s, "case combine-fixed-rank-one-ellipse-{name}
{commands}
end");
    }
}

fn outline_fixed_rank_one_ellipse_cases(s: &mut String) {
    for (name, commands) in [
        ("negative", "d2ell 0 0 0 2 3\nd2xf 1 0 -33554432 -33554432 -16777216 -16777216 0 0\nd2outline 1 8388608"),
        ("shifted", "d2ell 0 1.625 -5.125 2.5 0.125\nd2xf 1 0 4096 8192 -8192 -16384 0 -4096\nd2outline 1 12288"),
        ("reflected", "d2ell 0 6.25 -5.5 0.5 0.375\nd2xf 1 0 -33554432 33554432 -33554432 33554432 -29360128 -10485760\nd2outline 1 1048576"),
    ] {
        writeln!(s, "case outline-fixed-rank-one-ellipse-{name}
{commands}
end");
    }
}

fn outline_fixed_rank_one_ellipse_cubic_cases(s: &mut String) {
    for (name, commands) in [
        ("run-head", "d2ell 0 0 0 4 1\nd2xf 1 0 -16777216 -16777216 50331648 50331648 0 0\nd2outline 1 16777216"),
        ("first-fold", "d2ell 0 -5.125 -1.5 0.5 0.5\nd2xf 1 0 8388608 8388608 8388608 8388608 4194304 0\nd2outline 1 196608"),
    ] {
        writeln!(s, "case outline-fixed-rank-one-ellipse-cubic-{name}
{commands}
end");
    }
}

fn outline_fixed_rank_one_ellipse_multiple_cubics_cases(s: &mut String) {
    for (name, commands) in [
        ("two-fragments", "d2ell 0 0 0 3 2\nd2xf 1 0 393216 -393216 589824 -589824 65536 -131072\nd2outline 1 131072"),
        ("interior-reverse", "d2ell 0 15.375 15.3125 1.5 1.5\nd2xf 1 0 4194304 8388608 -4194304 -8388608 -16777216 2621440\nd2outline 1 98304"),
    ] {
        writeln!(s, "case outline-fixed-rank-one-ellipse-multiple-cubics-{name}
{commands}
end");
    }
}

fn tess_exact_band_split_cases(s: &mut String) {
    for (name, geometry) in [
        ("centered", "d2path 0 wind m 422212465065984 0.03515625 35184372088832 -0.09375 1055531162664960 -0.015625 -211106232532992 -0.015625 809240558043136 -0.09375 z"),
        ("rotated", "d2path 0 wind m 1055531162664960 -0.015625 -211106232532992 -0.015625 809240558043136 -0.09375 422212465065984 0.03515625 35184372088832 -0.09375 z"),
        ("reversed", "d2path 0 wind m 809240558043136 -0.09375 -211106232532992 -0.015625 1055531162664960 -0.015625 35184372088832 -0.09375 422212465065984 0.03515625 z"),
        ("fixed", "d2path 0 wind m -864 1 -1536 -1.625 -1248 1.375 -960 -1.625 -1632 1 z"),
        ("authored-on-row", "d2path 0 wind m 18 -263882790666240 18 -1002754604531712 -30 -387028092977152 18 -633318697598976 -30 -879609302220800 z"),
        ("horizontal-integer-centered", "d2path 0 wind m 17732923532771328 -655360 13792273858822144 1310720 9851624184872960 -655360 18577348462903296 655360 9007199254740992 655360 z"),
        ("horizontal-integer-negative-row", "d2path 0 wind m -71468255805440 -0.00146484375 -27487790694400 -0.00146484375 -63771674411008 -0.0087890625 -49478023249920 0.00341796875 -35184372088832 -0.0087890625 z"),
        ("horizontal-integer-recut", "d2path 0 wind m -4222124650659840 2048 -6755399441055744 -4352 -844424930131968 -512 -7599824371187712 -512 -1688849860263936 -4352 z"),
        ("horizontal-integer-fixed-origin", "d2path 0 wind m 6.546875 0 -6.109375 -1.46875 0.078125 1.625 6.28125 -1.46875 -6.3125 0 z"),
        ("horizontal-shared-reduced", "d2path 0 wind m 2.7670116110564327e+19 -0.0006103515625 1.1068046444225731e+20 0.000244140625 0 0.0006103515625 z m 3.6893488147419103e+19 0.0010986328125 6.4563604257983431e+19 -0.0003662109375 9.2233720368547758e+19 0.000244140625 z m 3.6893488147419103e+19 -0.0003662109375 7.3786976294838206e+19 0.000732421875 1.1990383647911209e+20 -0.000244140625 2.7670116110564327e+19 -0.000244140625 z"),
        ("horizontal-shared-subpixel", "d2path 0 wind m 4222124650659840 0 5910974510923776 -0.0001068115234375 3096224743817216 -0.0001068115234375 3096224743817216 -0.0001373291015625 z m 1970324836974592 -1.52587890625e-05 2814749767106560 -0.00018310546875 5066549580791808 -6.103515625e-05 z m 3377699720527872 6.103515625e-05 4222124650659840 -0.0001373291015625 4785074604081152 -6.103515625e-05 z"),
        ("horizontal-shared-shifted", "d2path 0 wind m -844424930131968 5 844424930131968 14 281474976710656 1 z m 844424930131968 1 -562949953421312 11 -1688849860263936 2 1407374883553280 2 z m 1688849860263936 9 1407374883553280 -1 -1125899906842624 5 z"),
        ("vertical-peak-link-wide-winding", "d2path 0 wind m 469762048 -167772160 0 -167772160 0 100663296 -1006632960 100663296 z"),
        ("vertical-peak-link-wide-alternate", "d2path 0 alt m 2533274790395904 -196608 -1407374883553280 196608 0 196608 0 -262144 z"),
        ("vertical-peak-link-tall-winding", "d2path 0 wind m -0.03125 1.152921504606847e+18 0 1.2970366926827028e+18 0 -1.080863910568919e+18 0.0078125 -5.0440315826549555e+17 z"),
        ("vertical-peak-link-tall-alternate", "d2path 0 alt m 0 -1.4757395258967641e+20 0 1.2912720851596686e+20 -192 7.3786976294838206e+19 256 -2.7670116110564327e+19 z"),
        ("distinct-rows", "d2path 0 wind m 76965813944320 -46 -2199023255552 20 94557999988736 20 15393162788864 -46 46179488366592 18 z"),
        ("multi-contour", "d2path 0 wind m 1.0330176681277349e+21 56 5.9029581035870565e+20 -8 2.2136092888451462e+21 36 -1.4757395258967641e+20 28 1.4757395258967641e+21 -4 z m 2.9514790517935283e+20 64 -1.4757395258967641e+20 -8 1.4757395258967641e+21 36 -8.8544371553805848e+20 36 7.3786976294838206e+20 -8 z"),
    ] {
        writeln!(s, "case tess-exact-band-split-{name}
{geometry}
d2tess 0 .25
end");
    }
}

fn tess_recut_vertical_predecessor_cases(s: &mut String) {
    for (name, commands) in [
        ("curved-peak", "d2path 0 alt m 0 -562949953421312 c -192 -1688849860263936 384 -3940649673949184 -64 -1407374883553280 c -256 -2251799813685248 128 -844424930131968 0 -2251799813685248 z\nd2tess 0 12"),
        ("straight-replay", "d2path 0 alt m 0 -562949950000000 -39.5 -1026394100000000 -28 -1526122100000000 13.5 -1992864800000000 38.9375 -2192220000000000 64 -2357353000000000 86.0625 -2479605000000000 102.5 -2550317200000000 110.6875 -2560831300000000 108 -2502488500000000 91.8125 -2366630000000000 59.5 -2144597400000000 8.4375 -1827731900000000 -64 -1407374900000000 -93.515625 -1540553200000000 -111.125 -1628376700000000 -118.421875 -1678267000000000 -117 -1697646000000000 -94.375 -1674556200000000 -56 -1618481100000000 -14.625 -1588794300000000 3.203125 -1602400800000000 17 -1644869400000000 25.171875 -1723621900000000 26.125 -1846080000000000 18.265625 -2019665400000000 0 -2251799800000000 z h -118.83924 -2564550000000000 c -118.83924 -2564550000000000 111.14417 -562949950000000 111.14417 -562949950000000 z\nd2tess 0 12"),
        ("shared-predecessor", "d2path 0 alt m 0 -562949953421312 c -216 -2955487255461888 408 -7177611906121728 -64 -2392537302040576 c -200 -3799912185593856 104 -985162418487296 0 -4081387162304512  0 -562949953421312 z\nd2tess 0 28"),
        ("distinct-predecessor-control", "d2path 0 wind m 0 -1.5852670688344146e+18 c -45097156608 -4.467570830351532e+18 103079215104 -8.2145657203237847e+18 -10737418240 -3.6028797018963968e+18 c -62277025792 -5.1881467707308114e+18 34359738368 -2.7381885734412616e+18 0 -4.7558012065032438e+18  0 -1.5852670688344146e+18 z\nd2tess 0 1610612736"),
    ] {
        writeln!(s, "case tess-recut-vertical-predecessor-{name}
{commands}
end");
    }
}

fn combine_authored_cubic_split_cases(s: &mut String) {
    for (name, commands) in [
        ("midpoint-union", "d2path 0 alt m 0 0 c 64 192 192 192 256 0 256 -128 0 -128 z\nd2path 1 alt m 0 0 c 32 96 80 144 128 144 c 176 144 224 96 256 0 256 -128 0 -128 z\nd2combine 0 1 union 4"),
        ("midpoint-intersect", "d2path 0 alt m 0 0 c 64 192 192 192 256 0 256 -128 0 -128 z\nd2path 1 alt m 0 0 c 32 96 80 144 128 144 c 176 144 224 96 256 0 256 -128 0 -128 z\nd2combine 0 1 intersect 4"),
        ("midpoint-xor", "d2path 0 alt m 0 0 c 64 192 192 192 256 0 256 -128 0 -128 z\nd2path 1 alt m 0 0 c 32 96 80 144 128 144 c 176 144 224 96 256 0 256 -128 0 -128 z\nd2combine 0 1 xor 4"),
        ("quarter-xor", "d2path 0 alt m 0 0 c 64 192 192 192 256 0 256 -128 0 -128 z\nd2path 1 alt m 0 0 c 16 48 36 84 58 108 c 124 180 208 144 256 0 256 -128 0 -128 z\nd2combine 0 1 xor 4"),
        ("shifted-midpoint-xor", "d2path 0 alt m 0 0 c 64 192 192 192 256 0 256 -128 0 -128 z\nd2path 1 alt m 0 0 c 32 96 80 144 128 143.96875 c 176 144 224 96 256 0 256 -128 0 -128 z\nd2combine 0 1 xor 4"),
    ] {
        writeln!(s, "case combine-authored-cubic-split-{name}
{commands}
end");
    }
}

fn tess_tied_band_split_cases(s: &mut String) {
    for (name, points) in [
        ("fixed", "-360 -800 -232 128 -104 -800 -440 160 -24 160"),
        ("reversed", "-24 160 -440 160 -104 -800 -232 128 -360 -800"),
        ("lower-tip", "-360 -800 -232 124 -104 -800 -440 160 -24 160"),
        ("centered", "3.4587645138205409e+18 0.0010986328125 8.0704505322479288e+18 -0.0013427734375 -3.7469948899722527e+18 0.001220703125 1.0664523917613335e+19 0.001220703125 -1.152921504606847e+18 -0.0013427734375"),
        ("recut-control", "80 -35184372088832 32 -263882790666240 208 -193514046488576 -48 -140737488355328 128 -263882790666240 z m 128 -52776558133248 80 -334251534843904 256 -158329674399744 0 -158329674399744 176 -334251534843904"),
    ] {
        writeln!(s, "case tess-band-split-tied-height-{name}
d2path 0 wind m {points} z
d2tess 0 .25
end");
    }
}

fn tess_boundary_exchange_cases(s: &mut String) {
    for (name, fill, points) in [
        ("fixed", "alt", "-352 -6144 0 1280 352 -6144 -480 1536 480 1536"),
        ("reversed", "alt", "480 1536 -480 1536 352 -6144 0 1280 -352 -6144"),
        ("centered", "alt", "18014398509481984 -0.390625 -76561193665298432 0.10546875 76561193665298432 0.10546875 -18014398509481984 -0.390625 0 0.0625"),
        ("winding-control", "wind", "-352 -6144 0 1280 352 -6144 -480 1536 480 1536"),
    ] {
        writeln!(s, "case tess-outer-boundary-exchange-{name}
d2path 0 {fill} m {points} z
d2tess 0 .25
end");
    }
    for (name, points) in [
        ("fixed", "832 0 -592 -0.78125 544 0.90625 544 -0.90625 -592 0.78125"),
        ("centered-zero", "0.000396728515625 149533581377536 0.000396728515625 -149533581377536 -0.00067138671875 105553116266496 0.0006103515625 0 -0.00067138671875 -105553116266496"),
        ("centered-nonzero", "-336 3848290697216 320 0 -336 -3848290697216 112 6047313952768 112 -6047313952768"),
        ("centered-near-row", "1.5 8.0704505322479288e+18 1.5 3.4587645138205409e+18 -1.125 7.4939897799445053e+18 2.125 5.7646075230342349e+18 -1.125 4.0352252661239644e+18"),
        ("centered-near-row-scaled", "3 1.0088063165309911e+18 3 4.3234556422756762e+17 -2.25 9.3674872249306317e+17 4.25 7.2057594037927936e+17 -2.25 5.0440315826549555e+17"),
    ] {
        writeln!(s, "case tess-left-boundary-exchange-same-row-{name}
d2path 0 wind m {points} z
d2tess 0 .25
end");
    }
}

fn tess_centered_curvature_bounds_cases(s: &mut String) {
    for (name, geometry, tolerance) in [
        ("origin", "d2ell 0 0 0 562949953421312 524287", "0"),
        ("positive-short-axis", "d2ell 0 0 393215.25 562949953421312 524287", "0"),
        ("negative-short-axis", "d2ell 0 0 -393215.25 562949953421312 524287", "0"),
        ("exchanged-axes", "d2ell 0 393215.25 0 524287 562949953421312", "3940.649673949184"),
        ("off-origin-ellipse", "d2ell 0 36028797018963968 -61440 18014398509481984 98304", "0"),
        ("off-origin-rounded-rectangle", "d2rrect 0 131071.75 -76561193665298432 1179645.75 -40532396646334464 196607.625 11258999068426240", "54043.195528445955"),
        ("off-origin-cubic", "d2path 0 alt m -2040693581152256 -22937.46875 c -1829587348619264 -13107.125 -2251799813685248 -19660.6875 -2181431069507584 -9830.34375 -1266637395197952 -22937.46875 z", "4503.5996273704959"),
        ("off-origin-hollow-cubic", "d2path 0 alt m -29184 -11258999068426240 c -7680 -13510798882111488 -15360 -18014398509481984 -6144 -16325548649218048 -7680 -12947848928690176 z h -27648 -23643898043695104 -9216 -5629499534213120 -27648 -5629499534213120 z", "27021.597764222977"),
    ] {
        writeln!(s, "case tess-centered-curvature-bounds-{name}
{geometry}
d2tess 0 {tolerance}
end");
    }
}

fn tess_centered_tolerance_floor_cases(s: &mut String) {
    for (name, geometry, tolerance) in [
        ("ellipse-zero", "d2ell 0 0 0 1e20 1e10", "0"),
        ("ellipse-below", "d2ell 0 0 0 1e20 1e10", "1e8"),
        ("ellipse-above", "d2ell 0 0 0 1e20 1e10", "2e9"),
        ("ellipse-offset", "d2ell 0 -3.5417748621522339e+21 -549755813888 4.7223664828696452e+21 2199023255552", "4722366482.8696451"),
        ("rounded-rectangle", "d2rrect 0 -131072 36028797018963968 393216 3.2425917317067571e+17 65536 72057594037927936", "0"),
        ("cubic-zero", "d2path 0 alt m 3.5048813740048148e+20 1048576 c 0 0 3.6893488147419103e+19 1376256 7.3786976294838206e+19 1441792 4.9806208999015789e+20 458752 z", "0"),
        ("cubic-below", "d2path 0 alt m 1.4411518807585587e+18 2621440 c 1.9455550390240543e+18 2490368 2.8823037615171174e+17 1572864 2.5220157913274778e+18 4587520 1.080863910568919e+18 1310720 z", "1.1529215046068471"),
        ("minimum-short-y", "d2ell 0 0 0 4503599627370496 16384", "0"),
        ("minimum-short-x", "d2ell 0 0 0 16384 4503599627370496", "0"),
        ("minimum-offset", "d2ell 0 1688849860263936 0 4503599627370496 131072", "0"),
        ("minimum-edge", "d2ell 0 0 0 4503599627370496 524288", "0"),
        ("minimum-above", "d2ell 0 0 0 4503599627370496 2097152", "0"),
        ("minimum-rounded", "d2rrect 0 -492581209243648 -22528 633318697598976 10240 140737488355328 8192", "0"),
    ] {
        writeln!(s, "case tess-centered-tolerance-floor-{name}
{geometry}
d2tess 0 {tolerance}
end");
    }
}

fn tess_centered_pentagon_cases(s: &mut String) {
    let star = [(0, 18), (-11, -15), (18, 5), (-18, 5), (11, -15)];
    let asymmetric = [(7, 9), (-11, -6), (10, 0), (-9, 14), (4, -8)];
    for (name, vertices, scale_x, scale_y) in [
        ("wide-x", asymmetric, 2.0_f64.powi(45), 1.0 / 256.0),
        ("wide-y", star, 1.0 / 256.0, 2.0_f64.powi(48)),
        ("wide-xy", star, 2.0_f64.powi(48), 2.0_f64.powi(48)),
    ] {
        let points = vertices.map(|(x, y)| {
            ((f64::from(x) + 12.0) * scale_x, (f64::from(y) - 9.0) * scale_y)
        });
        let [a, b, c, d, e] = points;
        for fill in ["alt", "wind"] {
            for (order, pts) in [
                ("forward", [a, b, c, d, e]),
                ("rotated", [c, d, e, a, b]),
                ("reversed", [e, d, c, b, a]),
            ] {
                writeln!(s, "case tess-centered-pentagon-{name}-{fill}-{order}");
                write!(s, "d2path 0 {fill} m");
                for (x, y) in pts {
                    write!(s, " {x} {y}");
                }
                writeln!(s, " z\nd2tess 0 .25\nend");
            }
        }
    }
}

fn opacity_mask_finer_axis_cases(s: &mut String) {
    for (suffix, commands) in [
        ("clipped", "d2target 6 2
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 2 a8 00ff00ff00ff00ff00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 255 3.01953125 .03173828125 13.14453125 2.03173828125 0 0 8 2
d2read"),
        ("boundary-control", "d2target 7 2
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 2 a8 00ff00ff00ff00ff00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 255 3.01953125 .03173828125 13.14453125 2.03173828125 0 0 8 2
d2read"),
        ("a8-exchanged", "d2target 1 2
d2aa aliased
d2dpi 168 192
d2clear 166 32 179 174
d2bmp 0 5 3 a8 dpi 192 96 c62b419b2ac66a021b5b1517f63162
d2xform 0.0 0.5 1 0 0.0 0.0
d2opacitymask 0 graphics 190 254 163 145 0.9990234375 -2.85602678571429 19.0458984375 2.90290178571429 0 0 2.5 3
d2read"),
        ("bgra-reflected", "d2target 4 1
d2aa aliased
d2dpi 48 120
d2clear 50 37 16 110
d2bmp 0 3 5 dpi 144 120 0000005b000000170000008d000000b300000078000000a8000000e90000000a0000004d000000430000006a0000006500000098000000c5000000e6
d2xform -1 0 0 2 8.0 0.0
d2opacitymask 0 natural 2 99 110 228 -8.00390625 -0.399609375 1.65234375 20.131640625 0 0 2 4
d2read"),
        ("bgra-scaled", "d2target 3 1
d2aa aliased
d2dpi 48 120
d2clear 65 210 196 208
d2bmp 0 5 3 dpi 96 96 000000ed0000001c000000fb000000470000003f000000ae000000650000003f000000800000004c00000038000000c2000000cc00000096000000a7
d2xform 0.5 0.0 0 1 0.0 0.0
d2opacitymask 0 natural 144 101 153 153 -0.005859375 -0.001171875 51.556640625 19.386328125 0 0 5 3
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-finer-axis-{suffix}
{commands}
end");
    }
}

fn opacity_mask_constant_axis_cases(s: &mut String) {
    for (suffix, commands) in [
        ("constant-y", "d2target 6 2
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 2 a8 00ff00ff00ff00ff00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 255 3.01953125 0 13.14453125 2 0 0 8 2
d2read"),
        ("alpha-only", "d2target 6 2
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 2 00000000ff0000ff00000000ff0000ff00000000ff0000ff00000000ff0000ff0000000000ff00ff0000000000ff00ff0000000000ff00ff0000000000ff00ff
d2opacitymask 0 graphics 255 255 255 255 3.01953125 0 13.14453125 2 0 0 8 2
d2read"),
        ("both-vary-control", "d2target 6 2
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 2 a8 00ff00ff00ff00ff00ff00ff007f00ff
d2opacitymask 0 graphics 255 255 255 255 3.01953125 0 13.14453125 2 0 0 8 2
d2read"),
        ("sample-boundary-control", "d2target 7 2
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 2 a8 00ff00ff00ff00ff00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 255 3.01953125 0 13.14453125 2 0 0 8 2
d2read"),
        ("a8-exchanged", "d2target 3 3
d2aa aliased
d2clear 126 230 68 111
d2bmp 0 5 2 a8 dpi 192 48 f1f1f1f1f1cfcfcfcfcf
d2xform 0 1 -1 0 3 0
d2opacitymask 0 graphics 116 93 112 66 0.0322265625 2.02001953125 2.4384765625 14.28076171875 0.03125 0.375 2.4375 3.75
d2read"),
        ("affine-bgra", "d2target 3 4
d2aa aliased
d2clear 245 123 212 118
d2bmp 0 2 5 dpi 48 192 a5801fd01c6998a1736b10d0565424a1a0192ad005077aa1691193d03d1885a16e69c4d0829614a1
d2xform 1 0 1.25 -1 0 4
d2opacitymask 0 natural 108 86 171 52 0.64208984375 0.126953125 2.01708984375 4.751953125 0.5 0.0625 3.25 2.375
d2read"),
        ("affine-a8", "d2target 3 6
d2aa aliased
d2clear 222 80 41 7
d2bmp 0 2 2 a8 dpi 96 96 8e8e0707
d2xform -1 -0.75 0 -1 3 6
d2opacitymask 0 natural 155 152 67 39 0.5 -0.96728515625 3.875 2.40771484375 0.25 0.25 1.9375 1.9375
d2read"),
        ("affine-two-axis", "d2target 3 3
d2aa aliased
d2clear 200 107 140 129
d2bmp 0 6 2 dpi 192 384 2f2a0147430e3c47072c2c473b471947363d3c473a2e3a475911105e3101195e1343135e53020e5e1655115e3d5c375e
d2xform 1 1 -1 1 3 0
d2opacitymask 0 graphics 104 105 52 50 0.37890625 -2.01220703125 11.50390625 3.73779296875 0.09375 0.09375 2.875 0.453125
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-constant-axis-{suffix}
{commands}
end");
    }
}

fn shared_vertex_geometry_cases(s: &mut String) {
    let upper = "m 0 0 4 0 3 3 z m 0 0 3 3 0 4 z";
    let lower = "m 0 0 -4 0 -3 -3 z m 0 0 -3 -3 0 -4 z";
    for fill in ["alt", "wind"] {
        writeln!(s, "case shared-vertex-sinks-disjoint-{fill}
d2path 0 {fill} {upper} {lower}
d2outline 0
d2tess 0
end
case shared-vertex-sinks-overlap-{fill}
d2path 0 {fill} m 0 0 4 0 0 4 z m 0 0 1 -3 4 4 z m 0 0 -4 -2 -1 2 z
d2outline 0
d2tess 0
end
case shared-vertex-sinks-combine-{fill}
d2path 0 {fill} {upper} {lower}
d2path 1 {fill} m 0 0 3 1 0 4 z m 0 0 -4 0 -2 -3 z
d2combine 0 1 union
d2combine 0 1 intersect
d2combine 0 1 xor
d2combine 0 1 exclude
end");
    }
}

fn opacity_mask_visible_affine_cases(s: &mut String) {
    let mixed_bgra = "d2aa aliased
d2clear 144 174 27 73
d2bmp 0 2 6 dpi 96 192 00000013000000b60000002800000061000000550000001b000000b6000000e600000093000000c00000002f0000005b
d2xform 2 0.125 0.125 1 15.421875 -1.734375
d2opacitymask 0 graphics 177 42 122 222 -0.0625 0.3125 3.1875 4.9375 0.0 0.0625 1.625 2.375
d2read";
    for (suffix, target, commands) in [
        ("bgra-mixed", "19 9", mixed_bgra),
        ("bgra-wider-control", "27 9", mixed_bgra),
        ("bgra-reflected", "17 15", "d2aa aliased
d2clear 70 149 189 200
d2bmp 0 4 7 dpi 384 48 000000ec000000fb000000fa000000190000000f000000090000005f000000000000005c0000001300000080000000060000009e000000960000004f000000640000000f00000090000000a3000000520000008b000000e6000000c1000000d500000099000000120000005d00000021
d2xform -1 -0.5 -0.25 2 14.078125 13.90625
d2opacitymask 0 gdi 90 1 234 104 0.5 0.3125 3.4375 6.1875 0.25 4.5 0.984375 10.375
d2read"),
        ("a8-mixed", "13 11", "d2aa aliased
d2clear 41 253 85 152
d2bmp 0 3 2 a8 dpi 192 96 6790c41b1f17
d2xform 2 0.125 -0.25 1 12.890625 3.140625
d2opacitymask 0 gdi 113 139 2 147 -0.4375 0.1875 1.875 2.6875 0.03125 0.5625 1.1875 1.8125
d2read"),
        ("a8-shear", "15 17", "d2aa aliased
d2clear 219 164 181 224
d2bmp 0 4 5 a8 dpi 96 192 3fe71b4554d74364ebaa2c89901fe0ebd9045421
d2xform 0.75 0 -0.375 1 16.0625 -1.40625
d2opacitymask 0 natural 31 135 152 231 -0.4375 0.4375 -0.0625 4.0 1.6875 0.1875 3.1875 1.96875
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-visible-affine-{suffix}
d2target {target}
{commands}
end");
    }
}

fn opacity_mask_affine_mixed_dpi_cases(s: &mut String) {
    for (suffix, commands) in [
        ("a8-reflected-crop", "d2target 16 16
d2aa aliased
d2dpi 96 240
d2clear 22 111 73 126
d2bmp 0 4 5 a8 dpi 312 72 0be86c5904099aef922c98743bbd66e1569eb571
d2xform 0.5 0.5 0.5 -0.5 2.984375 0.95703125
d2opacitymask 0 graphics 147 59 206 197 -0.125 0.0 5.875 2.0 0.3076923076923077 1.3333333333333333 inf inf
d2read"),
        ("bgra-mixed-target-bitmap", "d2target 16 16
d2aa aliased
d2dpi 144 336
d2clear 22 111 73 126
d2bmp 0 2 2 dpi 168 48 000000c7000000a40000000a00000097
d2xform 0.5 0.5 0.5 -0.5 5.95703125 2.9609375
d2opacitymask 0 graphics 147 59 206 197 0.0 0.125 4.0 4.125 null
d2read"),
        ("a8-custom-bitmap", "d2target 12 12
d2aa aliased
d2dpi 96 96
d2clear 22 111 73 126
d2bmp 0 4 5 a8 dpi 48 72 322c3a0ff28da8af1209643dd9d5b6f8bb8f48ec
d2xform 1 0 0.25 1 -2.01953125 8.0390625
d2opacitymask 0 natural 147 59 206 197 0.375 -0.375 8.375 4.625 null
d2read"),
        ("a8-clipped-shear", "d2target 6 12
d2aa aliased
d2dpi 120 360
d2clear 22 111 73 126
d2bmp 0 4 5 a8 dpi 264 192 d36590fadad6f2cc3f2544478df05ffeeb74ed41
d2xform 1 0 0.25 1 -1.953125 -8.01953125
d2opacitymask 0 gdi 147 59 206 197 0.125 0.375 12.125 16.375 0.36363636363636365 0.5 inf inf
d2read"),
        ("outside-dpi-grid-control", "d2target 16 16
d2aa aliased
d2dpi 96 241
d2clear 22 111 73 126
d2bmp 0 4 5 a8 dpi 312 72 0be86c5904099aef922c98743bbd66e1569eb571
d2xform 0.5 0.5 0.5 -0.5 2.984375 0.95703125
d2opacitymask 0 graphics 147 59 206 197 -0.125 0.0 5.875 2.0 0.3076923076923077 1.3333333333333333 inf inf
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-affine-mixed-dpi-{suffix}
{commands}
end");
    }
}

fn opacity_mask_affine_fractional_scale_cases(s: &mut String) {
    for (suffix, commands) in [
        ("a8-cropped-shear", "d2target 6 6
d2aa aliased
d2dpi 168 312
d2clear 22 111 73 126
d2bmp 0 8 4 a8 dpi 192 72 fa7ff71c688347cea37d7305077a608207baed648c078eec7e95e85928a976d7
d2xform 1 0 0.25 1 -7.69140625 -1.703125
d2opacitymask 0 gdi 147 59 206 197 0.0 0.375 17.5 4.875 0.5 1.3333333333333333 inf inf
d2read"),
        ("a8-full-mixed", "d2target 6 6
d2aa aliased
d2dpi 312 144
d2clear 22 111 73 126
d2bmp 0 4 5 a8 dpi 336 384 26af9b6e24de60af1134db075cc9baf684954023
d2xform 0.375 -0.5 0.5 0.375 -1.0390625 4.00390625
d2opacitymask 0 natural 147 59 206 197 -0.25 0.25 4.75 20.25 null
d2read"),
        ("bgra-cropped-mixed", "d2target 6 6
d2aa aliased
d2dpi 360 360
d2clear 22 111 73 126
d2bmp 0 7 2 dpi 96 72 000000bf0000002f000000ca000000bd000000ea000000a5000000e10000002d000000040000002600000056000000a8000000f50000003c
d2xform 0.25 0.75 -2 0.5 1.046875 0.984375
d2opacitymask 0 graphics 147 59 206 197 -0.375 -0.25 1.875 0.875 1.0 1.3333333333333333 inf inf
d2read"),
        ("bgra-full-reflected", "d2target 12 6
d2aa aliased
d2dpi 384 192
d2clear 22 111 73 126
d2bmp 0 2 2 dpi 216 312 00000067000000f5000000780000004b
d2xform -0.75 -1 -1 1 1.96484375 1.984375
d2opacitymask 0 natural 147 59 206 197 -0.25 -0.375 1.0 13.625 null
d2read"),
        ("off-grid-control", "d2target 6 6
d2aa aliased
d2dpi 168 312
d2clear 22 111 73 126
d2bmp 0 8 4 a8 dpi 192 72 fa7ff71c688347cea37d7305077a608207baed648c078eec7e95e85928a976d7
d2xform 1 0 0.25 1 -7.69140625 -1.703125
d2opacitymask 0 gdi 147 59 206 197 0.0 0.375 17.45 4.875 0.5 1.3333333333333333 inf inf
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-affine-fractional-scale-{suffix}
{commands}
end");
    }
}

fn opacity_mask_visible_ratio_cases(s: &mut String) {
    for (name, commands) in [
        ("a8-reflected-anisotropic-dpi", "d2target 24 6
d2aa aliased
d2clear 22 111 73 126
d2bmp 0 3 8 a8 dpi 96 96 c7222a6f46d491bf7ce11c8ac7efa32a5728aa33a6f3ac42
d2dpi 288 240
d2xform -1 0 0 -1 2 7
d2opacitymask 0 gdi 255 255 255 255 -0.5 0.0625 0.75 8.0 0.0625 0.375 5.0625 3.9375
d2read"),
        ("bgra-scaled-axes", "d2target 16 8
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 2 8 dpi 96 96 00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff
d2dpi 96 96
d2xform 2 0 0 2 2 2.25
d2opacitymask 0 graphics 255 255 255 255 -0.375 -0.25 7.5625 5.75 0.0625 0.25 3.3125 1.625
d2read"),
        ("a8-quarter-turn-anisotropic-dpi", "d2target 8 12
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 16 8 a8 dpi 96 96 b20e7a8619313ac570468cf64af45c66862ef00d550ba5e1769aec5c9c820193cd4658feb9a2661ad72b051bc0bc8c390099532de6e9a8a3bcd9191108bf0c00a68e6de0b6381e8740a193b42ecce0e4f1740bfd153c87e7f8ac1828e2943aa7d8ec525fe51110a49849bfa2fd3bea34d0a200172d407cb912943936c4e2ebd7
d2dpi 288 240
d2xform 0 -1 1 0 2.25 4.5
d2opacitymask 0 natural 255 255 255 255 0.1875 0.0625 8.125 5.3125 0.375 -0.0625 1.6875 1.625
d2read"),
        ("bgra-quarter-turn-scaled", "d2target 6 24
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 3 9 dpi 96 96 00000039000000a2000000d9000000340000001a0000006b000000b60000007e000000a80000002e0000007b000000d20000000b00000075000000cc000000a8000000c10000004e000000410000007f000000e2000000b800000076000000a5000000260000000100000095
d2dpi 96 96
d2xform 0.0 1 -2 0.0 5 10
d2opacitymask 0 graphics 147 59 206 197 -0.5 -0.1875 0.75 1.5 null
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-visible-ratio-{name}
{commands}
end");
    }
}

fn opacity_mask_visible_affine_ratio_cases(s: &mut String) {
    for (name, commands) in [
        ("a8-shear", "d2target 12 12
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 7 3 a8 dpi 96 96 cbaed3cef425932785e6b39e8a99c756b5bc0103c9
d2dpi 96 96
d2xform 2 1.0 0 0.5 6.75 3
d2opacitymask 0 graphics 255 255 255 255 0.375 -0.0625 3.375 3.9375 0.0625 0.0625 1.0625 3.9375
d2read"),
        ("bgra-reflected-shear", "d2target 8 12
d2aa aliased
d2clear 22 111 73 126
d2bmp 0 2 9 dpi 96 96 00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff
d2dpi 96 96
d2xform -2 0.25 0.5 2 10.5 5.5
d2opacitymask 0 graphics 255 255 255 255 0.4375 0.375 5.6875 1.625 0.25 -0.0625 1.1875 2.1875
d2read"),
        ("bgra-target-dpi", "d2target 6 6
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 4 16 dpi 96 96 00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff
d2dpi 168 312
d2xform -2 -2 1.0 -0.25 7 4.25
d2opacitymask 0 graphics 255 255 255 255 1.0625 -1.25 5.0625 3.5625 -0.0625 0.125 4.0625 7.3125
d2read"),
        ("a8-bitmap-dpi-reflected", "d2target 12 8
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 3 8 a8 dpi 192 96 14ed945f92aca84126fcb920ee38976a4b1ab2fe2f858583
d2dpi 288 96
d2xform 1.25 -1.125 -0.4375 -0.5 4 5.75
d2opacitymask 0 natural 147 59 206 197 0.6875 -0.5 2.25 5.5 0.0 0.0625 1.3125 1.3125
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-visible-affine-ratio-{name}
{commands}
end");
    }
}

fn opacity_mask_clamped_phase_cases(s: &mut String) {
    for (name, commands) in [
        ("reflected-a8-first-column", "d2target 16 16
d2aa aliased
d2clear 22 111 73 126
d2bmp 0 2 8 a8 dpi 96 96 a8fed391307969007e2dcf2342492fdf
d2dpi 192 144
d2xform -1 -0.25 0.125 1 7.75 6.25
d2opacitymask 0 graphics 255 255 255 255 0.875 -0.375 1.4375 5.75 0 0.375 0.375 1.25
d2read"),
        ("reflected-bgra-first-row", "d2target 16 16
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 5 4 dpi 96 72 000000a5000000e800000045000000bd00000011000000cc000000d50000001a000000ac0000008a0000000a0000000f000000240000003e000000c0000000da0000000c00000003000000eb0000008c
d2dpi 120 144
d2xform -1 -0.25 0.125 1 8.75 3.75
d2opacitymask 0 graphics 255 255 255 255 0.5625 0.375 4.5 2.375 0.0 0 1.3125 0.5
d2read"),
        ("scaled-bgra-last-column", "d2target 16 16
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 9 dpi 96 96 000000de000000520000002d000000ea0000006d00000041000000dc000000b20000002200000003000000eb000000700000003a000000db0000001c000000ff00000042000000f9000000d90000000c00000020000000880000000c00000099000000460000002d0000006e0000008e00000075000000910000001800000021000000b7000000a20000007b0000000800000072000000620000006e0000001a00000080000000630000007900000054000000950000001b000000ed0000000d0000006e000000fe000000a400000036000000430000003e0000003900000056000000080000009e00000060000000c50000000e0000003b000000f3000000dc000000e000000025000000430000003d000000f0000000ca0000009400000091
d2dpi 120 192
d2xform 2 0 0 0.5 6.5 2
d2opacitymask 0 graphics 255 255 255 255 -0.3125 0.6875 -0.1875 8.375 7.9375 0.0 8.0 2.5625
d2read"),
        ("quantized-bgra-first-row", "d2target 16 16
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 11 dpi 96 192 000000d1000000dc000000ea00000055000000f40000008d000000430000005600000044000000750000006c000000a50000006d000000170000000d000000b80000006000000098000000ac000000ef00000086000000280000000e00000093000000140000004c000000c4000000bb000000700000000e000000170000008700000082000000dc000000250000008b0000006c0000009e00000034000000d60000004c0000000f000000570000008e000000010000008200000061000000dd0000006b000000a60000007f0000007600000012000000ef000000500000007e000000f4000000550000004a00000015000000370000003d000000b8000000a4000000140000009b00000031000000890000002c000000de0000009c0000005f000000dc000000fc000000f0000000c20000006d000000f8000000ed000000630000004f0000006000000013000000560000009d000000250000007500000097
d2dpi 96 72
d2xform 1 0 0 1 3.5 7
d2opacitymask 0 graphics 147 59 206 197 1.0625 0.875 12.3125 1.8125 0.4375 0 1.1875 0.0625
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-clamped-phase-{name}
{commands}
end");
    }
}

fn opacity_mask_clipped_phase_cases(s: &mut String) {
    for (name, commands) in [
        ("stripe-aliased", "d2target 10 10
d2clip -0.25 5.75 4.75 8.75 aliased
d2aa aliased
d2dpi 48 192
d2clear 114 204 201 83
d2bmp 0 1 4 dpi 48 48 0000003f0000005c0000004100000044
d2xform 0.375 0.03125 0.25 -0.1875 2.5 3.5
d2opacitymask 0 natural 3 157 207 82 -13.5 -0.25 18.5 31.75 0 0 2 8
d2unclip
d2read"),
        ("affine-aliased", "d2target 16 8
d2aa aliased
d2clear 0 0 0 0
d2clip 7.75 4.5 12.75 12.5 aliased
d2bmp 0 2 3 a8 dpi 96 96 9edadbb5c208
d2dpi 96 96
d2xform 2 0.5 0 2 11 4
d2opacitymask 0 graphics 147 59 206 197 0.3125 -0.5 1.875 1.1875 0.0625 -0.25 2.1875 1.4375
d2unclip
d2read"),
        ("affine-antialiased", "d2target 12 8
d2aa aliased
d2clear 0 0 0 0
d2clip 5.125 6.125 17.125 8.125 per
d2bmp 0 7 8 dpi 96 96 0000005a00000073000000c900000032000000e8000000c2000000ce0000005300000044000000fa000000bd0000004b00000057000000f2000000c70000008a000000fc000000e70000009000000036000000200000006e00000086000000390000007d0000007b00000075000000c4000000890000002000000029000000d90000006d000000b1000000d80000002b0000008f00000070000000f5000000d200000000000000bc000000f60000004c0000008e000000720000009c000000a2000000de0000005000000086000000810000004e000000b6000000a7000000ac
d2dpi 96 144
d2xform -1 -1 0.5 -0.5 7.5 10
d2opacitymask 0 natural 147 59 206 197 -0.3125 0.4375 4.9375 8.375 0.375 0.125 2.1875 2.9375
d2unclip
d2read"),
        ("affine-nested", "d2target 16 6
d2aa aliased
d2clear 0 0 0 0
d2clip 10.5 0.5 11.5 5.5 per
d2clip .25 .25 15.5 5.5 aliased
d2bmp 0 5 4 dpi 96 96 0000006d00000002000000050000000a0000009100000042000000180000008e000000270000004e00000034000000a9000000fe000000c700000083000000aa000000cf000000890000003d000000eb
d2dpi 288 120
d2xform 1 0.25 0.5 1 2 2.25
d2opacitymask 0 gdi 147 59 206 197 0.1875 -0.25 1.4375 1.0 -0.0625 0.25 1.0625 1.625
d2unclip
d2unclip
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-clipped-phase-{name}
{commands}
end");
    }
}

fn opacity_mask_equal_taps_cases(s: &mut String) {
    for (name, commands) in [
        ("affine-a8", "d2target 12 8
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 6 8 a8 dpi 96 96 838383343434838383343434636363d5d5d5636363d5d5d5090909cecece090909cecece1f1f1ff0f0f01f1f1ff0f0f0
d2dpi 144 240
d2xform -1 -1 0.5 -0.5 8.75 6
d2opacitymask 0 gdi 255 255 255 255 0.125 0.4375 3.125 5.25 0.375 -0.25 1.1875 3.3125
d2read"),
        ("axis-a8", "d2target 6 24
d2aa aliased
d2clear 22 111 73 126
d2bmp 0 9 8 a8 dpi 96 96 a8a8a8a84141414144a8a8a8a841414141448787878712121212c58787878712121212c58787878748484848a28787878748484848a271717171ffffffffdb71717171ffffffffdb
d2dpi 96 96
d2xform -1 0 0 2 8.5 5.25
d2opacitymask 0 graphics 255 255 255 255 -0.4375 -0.375 4.8125 1.3125 null
d2read"),
        ("affine-bgra", "d2target 16 6
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 4 5 dpi 240 96 000000fd000000fd000000fd000000e6000000fd000000fd000000fd000000e6000000930000009300000093000000c2000000930000009300000093000000c20000004c0000004c0000004c0000000f
d2dpi 288 240
d2xform 0.5 -0.75 1 0.5 3.25 2.75
d2opacitymask 0 gdi 255 255 255 255 0.1875 -0.4375 1.75 5.5625 -0.0625 0.375 6.3125 5.9375
d2read"),
        ("axis-bgra", "d2target 8 16
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 8 dpi 96 96 000000c2000000c2000000c20000001a0000001a0000001a000000f4000000f4000000c2000000c2000000c20000001a0000001a0000001a000000f4000000f4000000c2000000c2000000c20000001a0000001a0000001a000000f4000000f4000000c2000000c2000000c20000001a0000001a0000001a000000f4000000f40000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c0000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c0000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c0000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c
d2dpi 96 240
d2xform 0 1 -1 0 4 4.5
d2opacitymask 0 gdi 147 59 206 197 -0.1875 0.0625 2.375 6.0625 null
d2read"),
        ("different-tap-control", "d2target 8 16
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 8 8 dpi 96 96 000000c2000000c2000000c20000001a0000001a0000001a000000f4000000f4000000c2000000c2000000c20000001a0000001a0000001a000000f4000000f400000000000000c2000000c20000001a0000001a0000001a000000f4000000f4000000c2000000c2000000c20000001a0000001a0000001a000000f4000000f40000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c0000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c0000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c0000000f0000000f0000000f0000005e0000005e0000005e0000005c0000005c
d2dpi 96 240
d2xform 0 1 -1 0 4 4.5
d2opacitymask 0 gdi 147 59 206 197 -0.1875 0.0625 2.375 6.0625 null
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-equal-taps-{name}
{commands}
end");
    }
}

fn opacity_mask_color_bounds_cases(s: &mut String) {
    for (name, commands) in [
        ("rotated-bgra", "d2target 6 6
d2aa aliased
d2clear 29 103 51 191
d2bmp 0 2 2 0000000010203040203050804070c0ff
d2xform 0 1 -1 0 5 0
d2opacitymask 0 graphics 231 47 157 32 0.125 0.375 4.625 3.875 null
d2read"),
        ("exchanged-a8", "d2target 9 7
d2aa aliased
d2xform 0 1 -1 0 7 1
d2bmp 0 4 2 a8 dpi 144 96 00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 2 0 0 6 4 -1.125 0.25 2.25 2.75
d2read"),
        ("affine-mixed-dpi", "d2target 10 10
d2clear 88 135 130 35
d2aa aliased
d2dpi 48 192
d2bmp 0 1 4 dpi 48 48 0000003f0000005c0000004100000044
d2xform 0.375 0.03125 0.25 -0.1875 1.5 4.5
d2opacitymask 0 natural 120 199 59 127 -13.5 -0.25 18.5 31.75 0 0 2 8
d2read"),
        ("affine-opaque-brush", "d2target 6 24
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 5 5 a8 dpi 96 96 bababac4c4bababac4c4bababac4c4b1b1b15151b1b1b15151
d2dpi 96 96
d2xform 0.25 -0.75 1 0.25 2 6.75
d2opacitymask 0 graphics 255 255 255 255 0.1875 -0.125 3.1875 1.125 0.0625 0.375 2.1875 1.8125
d2read"),
        ("affine-colored-brush", "d2target 12 16
d2aa aliased
d2clear 0 0 0 0
d2bmp 0 5 5 a8 dpi 96 96 161616eaea161616eaea4747478d8d4747478d8dcdcdcd1515
d2dpi 96 96
d2xform 0.5 -0.375 1 0.5 11 5.25
d2opacitymask 0 graphics 147 59 206 197 -0.5 -0.3125 4.3125 5.6875 0.125 -0.0625 3.3125 3.9375
d2read"),
        ("cutoff-control", "d2target 10 10
d2clear 88 135 130 35
d2aa aliased
d2dpi 48 192
d2bmp 0 1 4 dpi 48 48 0000003f0000005c0000004100000044
d2xform 0.375 0.03125 0.25 -0.1875 1.5 4.5
d2opacitymask 0 natural 120 199 59 14 -13.5 -0.25 18.5 31.75 0 0 2 8
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-color-bounds-{name}
{commands}
end");
    }
}

fn opacity_mask_a8_bounds_cases(s: &mut String) {
    for (name, commands) in [
        ("reflected-crop", "d2target 9 7
d2compatbegin null 9 7 a8 premul none
d2clear 0 0 0 116
d2aa aliased
d2bmp 0 4 2 a8 dpi 144 96 82916e1c5e17a999
d2xform -1 0 0 1 6 0
d2opacitymask 0 graphics 255 255 255 29 0 0 6 4 -1.125 0.25 2.25 2.75
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 9 7 null
d2read"),
        ("rotated-bgra-source", "d2target 6 6
d2compatbegin null 6 6 a8 premul none
d2clear 0 0 0 55
d2aa aliased
d2bmp 0 2 2 0000000010203040203050804070c0ff
d2xform 0 1 -1 0 5 0
d2opacitymask 0 graphics 255 255 255 32 0.125 0.375 4.625 3.875 null
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 6 6 null
d2read"),
        ("exchanged-a8-source", "d2target 9 7
d2compatbegin null 9 7 a8 premul none
d2clear 0 0 0 216
d2aa aliased
d2xform 0 1 -1 0 7 1
d2bmp 0 4 2 a8 dpi 144 96 00ff00ff00ff00ff
d2opacitymask 0 graphics 255 255 255 14 0 0 6 4 -1.125 0.25 2.25 2.75
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 9 7 null
d2read"),
        ("affine-mixed-dpi", "d2target 10 10
d2compatbegin null 10 10 a8 premul none
d2clear 0 0 0 186
d2aa aliased
d2dpi 48 192
d2bmp 0 1 4 dpi 48 48 0000003f0000005c0000004100000044
d2xform 0.375 0.03125 0.25 -0.1875 2.5 3.5
d2opacitymask 0 natural 255 255 255 254 -13.5 -0.25 18.5 31.75 0 0 2 8
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 10 10 null
d2read"),
        ("cutoff-control", "d2target 9 7
d2compatbegin null 9 7 a8 premul none
d2clear 0 0 0 116
d2aa aliased
d2bmp 0 4 2 a8 dpi 144 96 82916e1c5e17a999
d2xform -1 0 0 1 6 0
d2opacitymask 0 graphics 255 255 255 254 0 0 6 4 -1.125 0.25 2.25 2.75
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 9 7 null
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-a8-bounds-{name}
{commands}
end");
    }
}

fn opacity_mask_transparent_brush_cases(s: &mut String) {
    for (name, commands) in [
        ("bgra", "d2target 9 7
d2clear 235 254 14 89
d2aa aliased
d2xform 1 0 0 -1 0 7
d2bmp 0 5 2 a8 dpi 110 120 03fb03fb03fb03fb03fb
d2opacitymask 0 graphics 111 164 221 0 null 0.25 0.5 3.75 2
d2flush
d2read"),
        ("a8", "d2target 9 7
d2compatbegin null 9 7 a8 premul none
d2clear 0 0 0 63
d2aa aliased
d2xform 1 0 0 -1 0 7
d2bmp 0 5 2 a8 dpi 110 120 03fb03fb03fb03fb03fb
d2opacitymask 0 graphics 111 164 221 0 null 0.25 0.5 3.75 2
d2flush
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 9 7 null
d2read"),
        ("bgra-per-primitive", "d2target 9 7
d2clear 235 254 14 89
d2aa per
d2xform 1 0 0 -1 0 7
d2bmp 0 5 2 a8 dpi 110 120 03fb03fb03fb03fb03fb
d2opacitymask 0 graphics 111 164 221 0 null 0.25 0.5 3.75 2
d2flush
d2read"),
        ("a8-per-primitive", "d2target 9 7
d2compatbegin null 9 7 a8 premul none
d2clear 0 0 0 63
d2aa per
d2xform 1 0 0 -1 0 7
d2bmp 0 5 2 a8 dpi 110 120 03fb03fb03fb03fb03fb
d2opacitymask 0 graphics 111 164 221 0 null 0.25 0.5 3.75 2
d2flush
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 9 7 null
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-transparent-brush-{name}
{commands}
end");
    }
}

fn opacity_mask_a8_precision_cases(s: &mut String) {
    for (name, commands) in [
        ("reflected-crop", "d2target 9 7
d2compatbegin null 9 7 a8 premul none
d2clear 0 0 0 116
d2aa aliased
d2bmp 0 4 2 a8 dpi 144 96 82916e1c5e17a999
d2xform -1 0 0 1 6 0
d2opacitymask 0 graphics 255 255 255 121 0 0 6 4 -1.125 0.25 2.25 2.75
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 9 7 null
d2read"),
        ("scaled-stripes", "d2target 12 6
d2compatbegin null 12 6 a8 premul none
d2clear 0 0 0 250
d2aa aliased
d2bmp 0 2 5 00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff
d2dpi 192 96
d2opacitymask 0 graphics 255 255 255 116 0 1 6 4 .375 .125 3.125 2.0625
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 12 6 null
d2read"),
        ("affine-mixed-dpi", "d2target 10 10
d2compatbegin null 10 10 a8 premul none
d2clear 0 0 0 128
d2aa aliased
d2dpi 48 192
d2bmp 0 1 4 dpi 48 48 0000003f0000005c0000004100000044
d2xform 0.375 0.03125 0.25 -0.1875 2.75 3.25
d2opacitymask 0 natural 255 255 255 44 -13.5 -0.25 18.5 31.75 0 0 2 8
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 10 10 null
d2read"),
        ("cutoff-control", "d2target 9 7
d2compatbegin null 9 7 a8 premul none
d2clear 0 0 0 116
d2aa aliased
d2bmp 0 4 2 a8 dpi 144 96 82916e1c5e17a999
d2xform -1 0 0 1 6 0
d2opacitymask 0 graphics 255 255 255 122 0 0 6 4 -1.125 0.25 2.25 2.75
d2compatend 1
d2aa aliased
d2opacitymask 1 graphics 255 255 255 255 0 0 9 7 null
d2read"),
    ] {
        writeln!(s, "case opacity-mask-filtered-a8-precision-{name}
{commands}
end");
    }
}

fn opacity_mask_bounded_axis_cases(s: &mut String) {
    let reflected_bitmap = "8 4 dpi 96 96 000000e20000004d0000003d0000009c0000004a000000030000002200000048000000cd000000c0000000c500000066000000ff000000d400000001000000b90000004a000000d6000000ca000000c30000002d000000b5000000ab000000230000009f00000048000000e8000000820000002c000000d60000003c00000085";
    let reflected_mask = "natural 136 204 198 239 -0.99853515625 -0.001953125 26.00146484375 17.498046875 0 0 8 4";
    for (name, size, dpi, clear, bitmap, matrix, brush_rect) in [
        ("opacity-mask-custom-axis-dpi-bgra-target-144", "8 8", "144 96", "22 111 73 126", "3 2 0000004f00000050000000b30000008100000025000000fc", "1 0 0 1 0 0", "graphics 147 59 206 197 0.0 0.0 4.5 5.0 null"),
        ("opacity-mask-custom-axis-dpi-a8-bitmap-144-72", "8 8", "96 96", "22 111 73 126", "7 2 a8 dpi 144 72 10223446586a7cf4e2d0beac9a88", "1 0 0 1 .125 .25", "gdi 147 59 206 197 0.0 0.00048828125 7.875 2.50048828125 null"),
        ("opacity-mask-custom-axis-dpi-a8-exchanged-120-240", "8 8", "120 240", "22 111 73 126", "12 2 a8 10223446586a7c8e90a2b4c6f4e2d0beac9a88766452402e", "0 1 -1 0 4 .25", "natural 147 59 206 197 0.0 0.0 6.0 1.5 null"),
        ("opacity-mask-custom-axis-dpi-bgra-clipped-source", "8 8", "168 216", "22 111 73 126", "3 3 dpi 144 72 0000004f00000050000000b30000008100000025000000fc00000007000000fc00000036", "1 0 0 1 .25 .25", "gdi 147 59 206 197 0.0 0.0 1.5 4.5 -.25 -.125 2.5 inf"),
        ("opacity-mask-custom-axis-dpi-a8-target-360", "8 8", "360 48", "22 111 73 126", "3 2 a8 dpi 120 192 8c61f73ad201", "1 0 0 1 0 0", "graphics 147 59 206 197 0.0 0.00048828125 1.5 6.50048828125 null"),
        ("opacity-mask-custom-axis-dpi-bgra-reflected-custom-target", "8 8", "144 96", "22 111 73 126", "3 3 dpi 144 120 0000004f00000050000000b30000008100000025000000fc00000007000000fc00000036", "-1 0 0 1 4 .25", "graphics 147 59 206 197 0.0 0.0 4.5 3.375 null"),
        ("opacity-mask-filtered-custom-dpi-near-boundary-control", "1 8", "264 264", "0 0 0 0", "8 8 dpi 312 144 00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff00000000000000ff", "0 1 1 0 0 0", "graphics 255 255 255 255 -10.791903409090908 0.00017755681818181819 28.662642045454547 5.818359375 0 0 2.4615384615384617 5.333333333333333"),
        ("opacity-mask-visible-axis-a8-reflected-custom-dpi", "5 4", "96 96", "131 79 29 170", "4 8 a8 dpi 72 240 58e70b1ce9b07bab470039ef5c9f1adf4af4859a1072888d847ddae8c94d17a2", "-1 0 0 1 5 0", "gdi 99 232 26 121 3.0009765625 2 44.5009765625 7 0 0 5.33333333333333 3.2"),
        ("opacity-mask-visible-axis-a8-exchanged-custom-dpi", "3 5", "96 96", "148 22 120 20", "4 8 a8 dpi 144 120 5a7c8307cc65ebd822f84b91e5b49aa7c7ab99cf8d5ede1900e706004cb8e7de", "0 1 1 0 0 0", "gdi 183 118 179 202 0.00146484375 0.998046875 36.50146484375 11.998046875 0 0 2.66666666666667 6.4"),
        ("opacity-mask-visible-axis-a8-quarter-turn", "4 4", "96 96", "85 77 11 4", "8 4 a8 dpi 192 96 adbe3e1e42a25a306b284ed9f18388445b88cb5f1d4a0676b837e1e6becaaa40", "0 1 -1 0 4 0", "graphics 32 22 176 81 2.00048828125 -5 55.00048828125 54.5 0 0 4 4"),
        ("opacity-mask-visible-axis-bgra-reflected", "7 7", "96 96", "118 183 60 53", reflected_bitmap, "1 0 0 -1 0 7", reflected_mask),
        ("opacity-mask-visible-axis-bgra-quarter-turn", "5 5", "96 96", "79 202 108 190", "4 8 dpi 192 96 00000096000000ec00000014000000bc000000ab00000087000000b6000000c5000000a5000000b7000000ab000000a9000000e60000004800000022000000d5000000f60000009d0000009c0000007b0000007d00000031000000780000008a000000cb00000079000000e00000008900000022000000c5000000eb00000080", "0 1 -1 0 5 0", "natural 137 168 6 35 -5.00146484375 -4.99951171875 2.49853515625 94.00048828125 0 0 2 8"),
        ("opacity-mask-filtered-visible-axis-boundary-control", "19 7", "96 96", "118 183 60 53", reflected_bitmap, "1 0 0 -1 0 7", reflected_mask),
    ] {
        writeln!(s, "case {name}
d2target {size}
d2aa aliased
d2dpi {dpi}
d2clear {clear}
d2bmp 0 {bitmap}
d2xform {matrix}
d2opacitymask 0 {brush_rect}
d2read
end");
    }
}

pub fn d2dhugecurve() -> String {
    let mut s = String::from("# kikizake suite d2dhugecurve: curve controls outside the fixed scan frame.
");
    for aa in ["aliased", "aa"] {
        for (i, (slot, geom)) in [
            (0, "d2ell 0 8388608 2 8388608 2"),
            (0, "d2ell 0 8388608 2 8388610 2"),
            (0, "d2ell 0 -8388608 2 8388612 2"),
            (0, "d2ell 0 2 8388608 2 8388610"),
            (0, "d2ell 0 2 -8388608 2 8388612"),
            (0, "d2ell 0 2 2 33554432 33554432"),
            (0, "d2ell 0 2 2 33554432 2"),
            (0, "d2ell 0 2 2 2 33554432"),
            (0, "d2ell 0 12000000 12000000 11999998 11999998"),
            (1, "d2ell 0 2 2 4 3
d2xf 1 0 4000000 4000000 -4000000 4000000 -2000000 -2000000"),
        ].iter().enumerate() {
            writeln!(s, "case huge-curve-{aa}-{i}
d2target 8 6");
            if aa == "aliased" {
                writeln!(s, "d2aa aliased");
            }
            writeln!(s, "d2clear 39 70 111 255
{geom}
d2fillg {slot} 255 255 255 255
d2read
end");
        }
    }
    for (i, v) in ["1e20", "1e22", "9e36", "3e37", "1e38", "3e38"].into_iter().enumerate() {
        for (name, setup) in [
            ("wide", format!("d2ell 0 3 3 {v} 2")),
            ("tall", format!("d2ell 0 3 3 2 {v}")),
            ("both", format!("d2ell 0 3 3 {v} {v}")),
            ("touching", format!("d2ell 0 {v} 3 {v} 2")),
            ("transformed", format!("d2ell 0 0 3 2 2\nd2xform {v} 0 0 1 3 0")),
            ("skewed", format!("d2ell 0 3 3 {v} 2\nd2xform 1 0.25 0 1 0 0")),
            ("rounded", format!("d2rrect 0 -{v} 1 {v} 5 2 1")),
            ("half-width-radius", format!("d2rrect 0 -{v} 1 {v} 5 {v} 2")),
        ] {
            for aa in ["aliased", "per"] {
                writeln!(s, "case extreme-curve-{i}-{name}-{aa}
d2target 8 8
d2aa {aa}
d2clear 19 55 87 201
{setup}
d2fillg 0 255 255 255 255
d2xform 1 0 0 1 0 0
d2fill 0 7 1 8 255 0 0 255
d2read
end");
            }
        }
    }
    writeln!(s, "case extreme-curve-outside-control-hull
d2target 8 8
d2clear 19 55 87 201
d2rrect 0 -3e38 0 3e38 0.23 1.5e38 0.115
d2fillg 0 255 255 255 255
d2read
end");
    s
}

pub fn d2doutlinehollow() -> String {
    let mut s = String::from("# kikizake suite d2doutlinehollow: hollow runs in the geometry sink.
");
    for (name, ellipse, transform, tolerance) in [
        ("vertical", "3.25 -0.75 0 1.875", "", "0.03515625"),
        ("horizontal", "-1.375 2.625 6.375 0", "", "0.17578125"),
        ("rounded-quarter-turn", "3.25 -0.75 0.0000000298023223876953125 6.375", "0 1 -1 0 0 0", "0.17578125"),
        ("reflected", "-1.375 2.625 13.5 0", "-1 0 0 -1 3 -2", "0.8125"),
        ("skew", "3.25 -0.75 0 6.375", "1 0.125 -0.375 1 -4.25 2.5", "0.17578125"),
        ("oblique", "-1.375 2.625 6.375 0", "1 -0.5 2 -1 -2.25 4.5", "0.17578125"),
        ("rounded-axis-swap", "-1.375 2.625 6.375 0.0000000298023223876953125", "0 -2 0.5 0 5.5 -4.75", "0.17578125"),
        ("signed-radius", "0 0 -3 0", "1 0.5 -0.5 1 0 0", "0.125"),
    ] {
        let (slot, transform) = if transform.is_empty() { (0, String::new()) } else { (1, format!("d2xf 1 0 {transform}\n")) };
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-local-ellipse-collapse-{name}-{op}
d2ell 0 {ellipse}
{transform}d2combine {slot} {slot} {op} {tolerance}
end");
        }
    }
    for op in ["xor", "exclude"] {
        writeln!(s, "case combine-local-ellipse-collapse-horizontal-{op}
d2ell 0 -1.375 2.625 6.375 0
d2combine 0 0 {op} 0.17578125
end");
    }
    for (name, collapsed, left, source, right, tolerance) in [
        ("x-unit", "3.25 -0.75 0 1.875", "", "3.25 -0.75 1.75 1.875", "0 0 0 1 3.25 0", "0.03515625"),
        ("y-unit", "-12.5 2.625 -13.5 0", "", "-12.5 2.625 -13.5 1.75", "1 0 0 0 0 2.625", "0.8125"),
        ("x-scaled", "2.25 -4.5 0 6.375", "", "2.25 -9 1.75 12.75", "0 0 0 0.5 2.25 0", "0.17578125"),
        ("y-scaled", "2.25 -4.5 6.375 0", "", "4.5 -4.5 12.75 1.75", "0.5 0 0 0 0 -4.5", "0.17578125"),
        ("x-oblique", "0 -4.5 0 6.375", "1 0.125 -0.375 1 -4.25 2.5", "0 -9 1.75 12.75", "0 0 -0.1875 0.5 -4.25 2.5", "0.17578125"),
        ("y-oblique", "0.75 0 -1.875 0", "1 -0.5 2 -1 -2.25 4.5", "1.5 0 -3.75 1.75", "0.5 -0.25 0 0 -2.25 4.5", "0.8125"),
    ] {
        let (local, left) = if left.is_empty() { (0, String::new()) } else { (3, format!("d2xf 3 0 {left}\n")) };
        for (order, first, second) in [("local-first", local, 2), ("projected-first", 2, local)] {
            for op in ["union", "intersect"] {
                writeln!(s, "case combine-equivalent-ellipse-collapse-{name}-{order}-{op}
d2ell 0 {collapsed}
d2ell 1 {source}
{left}d2xf 2 1 {right}
d2combine {first} {second} {op} {tolerance}
end");
            }
        }
    }
    for (transform, world) in [("identity", ""), ("quarter-turn", "0 1 -1 0 0 0")] {
        let (slot, world) = if world.is_empty() { (0, String::new()) } else { (1, format!("d2xf 1 0 {world}\n")) };
        for (phase, radius) in [("below", "0x34ffffff"), ("tie", "0x35000000"), ("above", "0x35000001")] {
            for (axis, radii) in [("x", format!("{radius} 6.375")), ("y", format!("6.375 {radius}"))] {
                writeln!(s, "case combine-grid-ellipse-collapse-{transform}-{axis}-{phase}
d2ell 0 0 0 {radii}
{world}d2combine {slot} {slot} union 0.8125
end");
            }
        }
    }
    for (name, ellipse, transform) in [
        ("scaled-y", "1.25 0x33800000 3.75 0x33800000", "0.25 0 0 2 0 0"),
        ("reflected-x", "0x33800000 1.25 0x33800000 3.75", "-1 0 0 -1 0 0"),
        ("oblique-y", "1.25 0x33800000 3.75 0x33800000", "1 1 0.5 -0.5 0 0"),
        ("shifted-turn-x", "0x33800000 1.25 0x33800000 3.75", "0 -1.5 0.5 0 0.0000002384185791015625 0"),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-grid-ellipse-collapse-{name}-{op}
d2ell 0 {ellipse}
d2xf 1 0 {transform}
d2combine 1 1 {op} 0.0234375
end");
        }
    }
    for (name, commands, nested, tolerance) in [
        ("oblique", "d2ell 0 3.25 -4.625 1.875 12.5\nd2xf 1 0 0 0 -0.5 0.625 4.125 -2.375\nd2xf 2 0 0 0 -0.25 1 1.25 -3.5\nd2xf 3 2 1 1.5 -0.25 1 2 -0.75", 3, "0.8125"),
        ("three-transforms", "d2ell 0 0 0 3 5\nd2xf 1 0 -2 0 0 0 2 -3\nd2xf 2 0 0 2 -1 0 0 0\nd2xf 3 2 0 0 -0.5 0.25 0 0\nd2xf 4 3 2 0.125 0 0.25 2 -3", 4, "0.17578125"),
        ("rounded", "d2rrect 0 -3 -1 11 14 2 3\nd2xf 1 0 0 0 0.25 0.5 -2.125 1\nd2xf 2 0 0 0 2 1 7 2\nd2xf 3 2 0.125 0 0 0.5 -3 0", 3, "0.17578125"),
        ("rounded-clamped", "d2rrect 0 -4 -5 4 5 4 5\nd2xf 1 0 1 0.5 0 0 -2 -2.5\nd2xf 2 0 0 2 -0.5 0 1 -4\nd2xf 3 2 0 0 0.5 0.25 0 -1.5", 3, "0.8125"),
    ] {
        for (order, first, second) in [("nested", nested, nested), ("flat-first", 1, nested), ("nested-first", nested, 1)] {
            for op in ["union", "intersect"] {
                writeln!(s, "case combine-nested-collapse-{name}-{order}-{op}
{commands}
d2combine {first} {second} {op} {tolerance}
end");
            }
        }
    }
    // Composing these matrices changes a rounded coordinate of the curve.
    let fractional = "d2xf 1 0 0 0 0.853972852230072 0.038782961666584015 1.5701498985290527 -4.5971293449401855\nd2xf 2 0 0.25 0 0 3.1415927 -3.1415927 1.234567\nd2xf 3 2 0 0 0.271828 0.012345 1.23456 -4.61237";
    for (shape, source) in [("ellipse", "d2ell 0 3.25 -4.625 1.875 12.5"), ("rounded", "d2rrect 0 -3 -1 11 14 2 3")] {
        for (mapping, slot) in [("flat", 1), ("nested", 3)] {
            writeln!(s, "case combine-nested-collapse-fractional-{shape}-{mapping}
{source}
{fractional}
d2combine {slot} {slot} union 0.8125
end");
        }
    }
    let fractional_ellipse = "d2ell 0 -2.3 4.8 4.1 8.3";
    let reversed_connector = "d2xf 1 0 1 0.5 0 0 -2 -2.5";
    let forward_connector = "d2xf 1 0 1 0.5 0 0 0 0";
    for (name, source, transform, tolerance) in [
        ("reverse-ten", fractional_ellipse, reversed_connector, "0.0234375"),
        ("reverse-eight", fractional_ellipse, reversed_connector, "0.03515625"),
        ("reverse-five", fractional_ellipse, reversed_connector, "0.09375"),
        ("reverse-four", fractional_ellipse, reversed_connector, "0.17578125"),
        ("forward-eight", "d2ell 0 -2.3 4.8 4.125 8.3", forward_connector, "0.03515625"),
        ("forward-four", "d2ell 0 -2.3 4.8 4.125 8.3", forward_connector, "0.13671875"),
        ("steep", "d2ell 0 2.6 -1.7 8.2 11.7", "d2xf 1 0 0.375 4 0 0 -3.1 2.35", "0.105"),
        ("no-connector", fractional_ellipse, forward_connector, "0.03515625"),
        ("coarse", fractional_ellipse, reversed_connector, "0.8125"),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-ellipse-connector-{name}-{op}
{source}
{transform}
d2combine 1 1 {op} {tolerance}
end");
        }
    }
    for op in ["union", "intersect"] {
        writeln!(s, "case combine-ellipse-connector-nested-{op}
{fractional_ellipse}
d2xf 1 0 0 2 -0.5 0 1 -4
d2xf 2 1 0 0 0.5 0.25 0 -1.5
d2combine 2 2 {op} 0.03515625
end");
    }
    let reflected_ellipse = "d2ell 0 -2.3 4.8 4.1 8.3";
    let reflected_transform = "d2xf 1 0 -1 0.5 0 0 -2 -2.5";
    for (name, source, transform, tolerance) in [
        ("reverse-side", reflected_ellipse, reflected_transform, "0.03515625"),
        ("equal-slope", "d2ell 0 5.7 0.73 2.4 19.3", "d2xf 1 0 -2 2 0 0 -0.25 -1.25", "0.041"),
        ("steep", "d2ell 0 2.6 -1.7 8.2 11.7", "d2xf 1 0 -0.375 4 0 0 3.1 2.35", "0.105"),
        ("horizontal-step", "d2ell 0 -5.6 4.8 11.7 8.3", reflected_transform, "0.03515625"),
        ("offset-horizontal", reflected_ellipse, "d2xf 1 0 -1 0.5 0 0 -4.05 -3.2", "0.13671875"),
        ("small-slope", "d2ell 0 -2.2 1.3 4.8 2.6", "d2xf 1 0 -0.875 0.25 0 0 -2.3125 -4.1", "0.081"),
        ("rounded-clamped", "d2rrect 0 -6.4 -3.5 10.1 8.75 12 9", "d2xf 1 0 -0.5 2.1 0 0 0 -4.25", "0.041"),
        ("coarse", reflected_ellipse, reflected_transform, "0.8125"),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-reflected-ellipse-side-{name}-{op}
{source}
{transform}
d2combine 1 1 {op} {tolerance}
end");
        }
    }
    for op in ["xor", "exclude"] {
        writeln!(s, "case combine-reflected-ellipse-side-cancel-{op}
{reflected_ellipse}
{reflected_transform}
d2combine 1 1 {op} 0.03515625
end");
    }
    for (order, a, b) in [("flat-first", 1, 3), ("nested-first", 3, 1)] {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-reflected-ellipse-side-{order}-{op}
{reflected_ellipse}
{reflected_transform}
d2xf 2 0 1 0.5 0 0 2 -2.5
d2xf 3 2 -1 0 0 1 0 0
d2combine {a} {b} {op} 0.03515625
end");
        }
    }
    let steep_pair = "d2ell 0 2.3 4.8 4.1 8.3";
    let tall_pair = "d2ell 0 2.6 -1.7 8.2 11.7";
    let steep_pair_transform = "d2xf 1 0 1 2 0 0 -2 -2.5";
    let tall_pair_transform = "d2xf 1 0 0.375 4 0 0 -3.1 2.35";
    for (name, source, transform, tolerance) in [
        ("steep-pair", steep_pair, steep_pair_transform, "0.0234375"),
        ("steep-single", steep_pair, steep_pair_transform, "0.09375"),
        ("tall-pair", tall_pair, tall_pair_transform, "0.41"),
        ("tall-single", tall_pair, tall_pair_transform, "1.315"),
        ("reflected", tall_pair, "d2xf 1 0 -0.375 4 0 0 3.1 2.35", "0.41"),
        ("forward-phase", tall_pair, "d2xf 1 0 1.3 1.125 0 0 4.1 -0.7", "0.024803141437003122"),
        ("oblique", "d2ell 0 4.857142857142857 -2 9.205882352941176 6.776315789473684", "d2xf 1 0 1.25 2.125 0 0 0 0.5384615384615384", "0.056"),
        ("rounded", "d2rrect 0 -4.508403361344539 -3.4700956937799043 17.07983193277311 6.924641148325359 21.58823529411765 10.394736842105264", "d2xf 1 0 -0.875 2.125 0 0 -2.272727272727273 -3.769230769230769", "0.056"),
        ("shallow", "d2ell 0 5.571428571428571 -1.6363636363636365 8.617647058823529 2.6710526315789473", "d2xf 1 0 0.875 0.75 0 0 1 1.3846153846153846", "0.2025"),
        ("first-arc", "d2ell 0 -5.6 4.8 11.7 8.3", "d2xf 1 0 1 0.5 0 0 -2 -2.5", "0.055"),
        ("first-arc-shifted", "d2ell 0 -5.6 4.8 11.7 8.3", "d2xf 1 0 1 0.5 0 0 2 -2.5", "0.055"),
        ("first-arc-reflected", "d2ell 0 -2.857142857142857 2.272727272727273 9.088235294117647 8.776315789473685", "d2xf 1 0 -1.3 1.125 0 0 0.09090909090909091 -3.1538461538461537", "0.056"),
    ] {
        for op in ["union", "intersect"] {
            writeln!(s, "case combine-ellipse-connector-pair-trim-{name}-{op}
{source}
{transform}
d2combine 1 1 {op} {tolerance}
end");
        }
    }
    const LIMIT: i64 = 1 << 50;
    const EXTENTS: (i64, i64, i64, i64) = (-LIMIT, LIMIT / 2, LIMIT / 4, -LIMIT / 2);
    let l = LIMIT;
    let (lo, mid, quarter, neg_mid) = EXTENTS;
    for (i, tail) in [
        String::new(),
        format!("{mid} {mid} "),
        format!("{mid} {mid} {quarter} {quarter} "),
        format!("1 0 {mid} {mid} "),
        String::new(),
    ].iter().enumerate() {
        let rest = if i == 4 { format!(" m {mid} {neg_mid} {l} 0 {mid} -0.03125 0 {neg_mid} z") } else { String::new() };
        let shape = format!("m {lo} {lo} {l} {l} {tail}0 0.03125 -1 {l} z{rest}");
        for fill in ["alt", "wind"] {
            writeln!(s, "case hollow-{i}-{fill}-outline
d2path 0 {fill} {shape}
d2outline 0
end");
            for op in ["union", "intersect", "exclude"] {
                if op == "exclude" && i == 4 {
                    continue;
                }
                writeln!(s, "case hollow-{i}-{fill}-{op}
d2path 0 {fill} {shape}
d2path 1 alt m {lo} {lo} {l} {lo} {l} 0 {lo} 0 z
d2combine 0 1 {op}
end");
            }
        }
    }
    writeln!(s, "case hollow-xor-tied\nd2path 0 alt m {lo} {lo} {l} {l} 0 0.03125 -1 {l} z\nd2path 1 alt m {lo} {lo} {l} {lo} {l} 0 {lo} 0 z\nd2combine 0 1 xor\nend");
    for (name, (x0, x1, near_x), (y0, y1, near_y)) in [
        ("flipped-x", (l, lo, 1), (lo, l, "0.03125")),
        ("flipped-y", (lo, l, -1), (l, lo, "-0.03125")),
        ("flipped-xy", (l, lo, 1), (l, lo, "-0.03125")),
    ] {
        writeln!(s, "case hollow-xor-tied-{name}
d2path 0 alt m {x0} {y0} {x1} {y1} 0 {near_y} {near_x} {y1} z
d2path 1 alt m {x0} {y0} {x1} {y0} {x1} 0 {x0} 0 z
d2combine 0 1 xor
end");
    }
    writeln!(s, "case tied-outline-four-contours
d2path 0 alt m 0 0 -24 32 -12 32 z m 0 0 -48 32 -36 32 z m 0 0 0 32 12 32 z m 0 0 24 32 36 32 z
d2outline 0
end");
    writeln!(s, "case tied-xor-four-contours
d2path 0 alt m 36 32 24 32 0 0 z m 0 0 -48 32 -36 32 z m 0 0 0 32 12 32 z
d2path 1 alt m -12 32 -24 32 0 0 z
d2combine 0 1 xor
end");
    let square = "m 0 0 4 0 4 4 0 4 z";
    for (name, second, op) in [
        ("edge-intersect", "m 0 0 2 0 2 -4 0 -4 z", "intersect"),
        ("edge-xor", "m 0 0 2 0 2 -4 0 -4 z", "xor"),
        ("corner-intersect", "m 4 4 8 4 8 8 4 8 z", "intersect"),
        ("point-on-edge", "m 2 4 2 4 z", "intersect"),
        ("point-outside", "m 6 6 z", "intersect"),
        ("identical-xor", square, "xor"),
    ] {
        writeln!(s, "case contact-{name}
d2path 0 alt {square}
d2path 1 wind {second}
d2combine 0 1 {op}
end");
    }
    for (name, fold, clip, op) in [
        ("interior", "m 1 5 1 1 o", "-2 -2 4 4", "intersect"),
        ("subdivided", "m 1 1 2 2 3 3 z", "-2 -2 4 4", "intersect"),
        ("reversed", "m 3 3 2 2 1 1 z", "-2 -2 4 4", "intersect"),
        ("boundary", "m 2 2 1 1 o", "-2 1 4 4", "intersect"),
        ("outside", "m 1 1 3 3 z", "2 2 4 4", "intersect"),
        ("explicit-hollow", "h 1 1 2 2 o", "-2 -2 4 4", "intersect"),
        ("union", "m 1 1 2 2 o", "-2 -2 4 4", "union"),
    ] {
        writeln!(s, "case folded-vertex-{name}
d2path 0 alt {square} {fold}
d2rect 1 {clip}
d2combine 0 1 {op}
end");
    }
    writeln!(s, "case folded-vertex-second-input
d2rect 0 -2 -2 4 4
d2path 1 alt m 2 2 1 1 o m 0 0 0 4 4 4 4 0 z
d2combine 0 1 intersect
end");
    writeln!(s, "case folded-vertex-repeated
d2path 0 alt m 0 0 4 0 4 2 0 2 z m 1 1 2 2 1 1 3 3 1 1 o
d2rect 1 -2 -2 4 4
d2combine 0 1 intersect
end");
    for (name, path) in [("point", "m 2 3 z"), ("spike", "m 0 0 4 4 2 2 0 4 z")] {
        writeln!(s, "case contact-outline-{name}
d2path 0 alt {path}
d2outline 0
end");
    }
    for (name, path) in [
        ("two-tails", "m 0 0 -30 20 z m 0 0 31 20 z"),
        ("two-heads", "m 0 0 -30 -20 z m 0 0 32 -23 z"),
        ("closed", "m 0 0 -22 24 z m 0 0 10 20 z m -22 24 10 20 z"),
        ("direction", "m 21 33 14 22 z m 21 33 14 33 z m 14 22 21 22 z"),
        ("six-edges", "m 0 0 -40 20 z m 0 0 -10 20 z m 0 0 22 24 z m 0 0 -40 -20 z m 0 0 -10 -20 z m 0 0 22 -24 z"),
    ] {
        writeln!(s, "case hollow-junction-{name}
d2path 0 alt {path}
d2outline 0
end");
    }
    for (name, matrix) in [
        ("vertical", "0 0 0 1 0 0"),
        ("reflected", "-1 0 0 0 17 3"),
        ("diagonal", "1 1 0 0 0 0"),
    ] {
        writeln!(s, "case hollow-ellipse-{name}
d2ell 0 0 0 8 8
d2xf 1 0 {matrix}
d2outline 1
end");
    }
    writeln!(s, "case hollow-ellipse-clipped
d2ell 0 0 0 8 8
d2xf 1 0 1 0 0 0 0 0
d2rect 2 -4 -2 4 2
d2combine 1 2 intersect
end");
    writeln!(s, "case hollow-ellipse-shared
d2ell 0 0 0 8 8
d2xf 1 0 1 0 0 0 0 0
d2combine 1 1 union
end");
    for (name, ellipse, matrix, op, tolerance) in [
        ("near-control", "13 2 65 65", "0.5 0.5 0 0 -19 -19", "union", "0.0009765625"),
        ("far-control", "-19 -3 24 0.5", "3 3 0 0 -19 2", "union", "0.075"),
        ("reverse-x-horizontal", "13 0 65 1.5", "-0.5 0 0 0 13 2", "union", "0.075"),
        ("reverse-x-vertical", "0 2 0.5 7", "0 -3 0 0 0 13", "intersect", "0.0009765625"),
        ("forward-y", "2 2 65 24", "0 0 0 3 13 0", "union", "0.0009765625"),
        ("reverse-y", "0 0 7 3", "0 0 0 -1 2 13", "union", "0.00390625"),
    ] {
        writeln!(s, "case hollow-ellipse-shared-{name}
d2ell 0 {ellipse}
d2xf 1 0 {matrix}
d2combine 1 1 {op} {tolerance}
end");
    }
    for (name, rect, matrix, op, tolerance) in [
        ("horizontal", "13 0 143.5 5 65 1.5", "0.5 0 0 0 13 2", "union", "0.075"),
        ("reflected", "-19 -3 -15.5 47 1.5 24", "-1 0 0 0 0 0", "intersect", "0.00390625"),
        ("positive-vertical", "-3 -3 0.5 11 1.5 3", "0 0 0 3 2 13", "union", "0.125"),
        ("negative-vertical", "-3 2 151 140 65 65", "0 0 0 -0.25 -3 0", "union", "0.125"),
        ("diagonal", "-19 -3 37 -1.5 24 0.5", "3 3 0 0 -19 2", "intersect", "0.075"),
        ("clamped", "13 0 45.5 0.75 65 1.5", "0.5 0 0 0 13 2", "union", "0.075"),
    ] {
        writeln!(s, "case hollow-rrect-shared-{name}
d2rrect 0 {rect}
d2xf 1 0 {matrix}
d2outline 1 {tolerance}
d2combine 1 1 {op} {tolerance}
end");
    }
    for (name, geometry, matrix, op, tolerance) in [
        ("ellipse-forward-x", "d2ell 0 0 -3 1.5 3", "-1.5 2.5 0 0 2.25 2.25", "intersect", "0.075"),
        ("ellipse-reverse-y", "d2ell 0 13 2.25 65 24", "0 0 -2.5 -1.5 0 13", "intersect", "0.9"),
        ("rrect-reverse-x", "d2rrect 0 13 2.25 167 40.25 65 7", "-1.25 -0.75 0 0 13 -3", "union", "0.9"),
        ("rrect-forward-y", "d2rrect 0 -3 -3 5 5 3 3", "0 0 2.5 1.5 13 -19.125", "union", "0.075"),
        ("ellipse-rounded-horizontal", "d2ell 0 0 -3 0.5 0.5", "2 -2e-09 0 0 -19.125 -3", "union", "0.3"),
    ] {
        writeln!(s, "case hollow-shared-oblique-{name}
{geometry}
d2xf 1 0 {matrix}
d2outline 1 {tolerance}
d2combine 1 1 {op} {tolerance}
end");
    }
    s.push_str("case input-hollow-only
d2path 0 alt h 1 1 7 1 7 7 1 7 z
d2rect 1 2 2 4 4
d2count 0
d2bounds 0
d2len 0
d2area 0
d2in 0 3 3
d2in 0 1 1
d2simp 0 cubics
d2simp 0 lines
d2outline 0
d2tess 0
d2widen 0 2
d2combine 0 1 union
d2combine 1 0 union
d2combine 0 1 intersect
d2combine 1 0 exclude
d2cmp 0 1
d2cmp 1 0
end
case input-hollow-nested
d2path 0 alt m 1 1 7 1 7 7 1 7 z h 2 2 6 2 6 6 2 6 z
d2count 0
d2bounds 0
d2len 0
d2area 0
d2in 0 3 3
d2simp 0 cubics
d2simp 0 lines
d2outline 0
d2tess 0
d2widen 0 2
end
case input-hollow-crossing
d2path 0 wind h 3 -1 5 -1 5 9 3 9 z m 1 1 7 1 7 7 1 7 z
d2rect 1 4 0 9 5
d2bounds 0
d2len 0
d2area 0
d2in 0 4 0
d2in 0 4 4
d2simp 0 lines
d2outline 0
d2tess 0
d2combine 0 1 union
d2combine 0 1 intersect
d2combine 0 1 exclude
d2combine 0 1 xor
end
case input-hollow-transformed
d2path 0 wind m 1 1 7 1 7 7 1 7 z h -2 -2 2 -2 2 2 -2 2 o
d2xf 1 0 1 0.5 -0.25 1 1 -1
d2bounds 1
d2len 1
d2area 1
d2simp 1 lines
d2outline 1
d2tess 1
d2widen 1 1
end
case input-hollow-outsets
d2path 0 alt m 1 1 7 1 7 7 1 7 z h -1000000000 -1000000000 1000000000 -1000000000 1000000000 1000000000 z
d2bounds 0
d2area 0
d2outline 0
d2tess 0
end
");
    for (name, path) in [
        ("only", "h 0 0 7 0 7 7 0 7 z"),
        ("mixed", "h 0 0 7 0 7 7 0 7 z m 1 1 5 1 5 4 1 4 z"),
    ] {
        writeln!(s, "case input-hollow-render-{name}
d2path 0 alt {path}
d2target 8 8
d2clear 11 29 47 255
d2fillg 0 70 130 210 255
d2read
d2layer 0 0 8 8 0.5 0
d2fill 0 0 8 8 210 90 140 255
d2poplayer
d2read
end");
    }
    for (name, path) in [
        ("open-forward", "h 1 1 7 1 7 7 1 7 o"),
        ("open-reverse", "h 1 7 7 7 7 1 1 1 o"),
        ("closed-reverse", "h 1 7 7 7 7 1 1 1 z"),
        ("open-repeat", "h 1 7 7 7 7 1 1 1 1 7 o"),
        ("point", "h 1 1 o"),
        ("two-open-cross", "h 1 1 7 7 o h 1 7 7 1 o"),
        ("two-open-tee", "h 1 1 7 1 o h 3 1 3 5 o"),
        ("two-open-coincident", "h 1 1 7 1 o h 3 1 9 1 o"),
        ("two-open-retrace", "h 1 1 7 1 3 1 o"),
        ("filled-touch", "m 1 1 7 1 7 7 1 7 z h 2 -1 2 1 5 1 5 -1 o"),
        ("filled-through", "m 1 1 7 1 7 7 1 7 z h -1 3 9 3 o"),
        ("filled-corner", "m 1 1 7 1 7 7 1 7 z h 0 0 1 1 0 2 o"),
    ] {
        for fill in ["alt", "wind"] {
            writeln!(s, "case input-hollow-{name}-{fill}
d2path 0 {fill} {path}
d2outline 0
d2tess 0
d2simp 0 lines
d2rect 1 2 0 6 8
d2combine 0 1 union
d2combine 0 1 xor
d2combine 0 1 intersect
d2combine 0 1 exclude
end");
        }
    }
    // The second path uses exact subdivisions of the first path's cubic.
    for (name, first, second, reversed, start, end) in [
        ("arch-half",
            "0 0 c 0 -8 12 -8 12 0 12 12 0 12 z",
            "0 0 c 0 -4 3 -6 6 -6 c 9 -6 12 -4 12 0",
            "12 0 c 12 -4 9 -6 6 -6 c 3 -6 0 -4 0 0",
            "0", "12"),
        ("arch-quarter",
            "0 0 c 0 -8 12 -8 12 0 12 12 0 12 z",
            "0 0 c 0 -2 0.75 -3.5 1.875 -4.5 c 3 -5.5 4.5 -6 6 -6 c 7.5 -6 9 -5.5 10.125 -4.5 c 11.25 -3.5 12 -2 12 0",
            "12 0 c 12 -2 11.25 -3.5 10.125 -4.5 c 9 -5.5 7.5 -6 6 -6 c 4.5 -6 3 -5.5 1.875 -4.5 c 0.75 -3.5 0 -2 0 0",
            "0", "12"),
        ("arch-middle",
            "0 0 c 0 -8 12 -8 12 0 12 12 0 12 z",
            "1.875 -4.5 c 3 -5.5 4.5 -6 6 -6 c 7.5 -6 9 -5.5 10.125 -4.5",
            "10.125 -4.5 c 9 -5.5 7.5 -6 6 -6 c 4.5 -6 3 -5.5 1.875 -4.5",
            "1.875", "10.125"),
        ("tilted-last-half",
            "0 0 c 2 -6 10 -2 12 4 12 12 0 12 z",
            "6 -2.5 c 8.5 -1.5 11 1 12 4",
            "12 4 c 11 1 8.5 -1.5 6 -2.5",
            "6", "12"),
        ("flat-head-quarter",
            "-3 1 c 1 1 6 -6 13 -4 13 12 -3 12 z",
            "-3 1 c -2 1 -0.9375 0.5625 0.203125 -0.0625 c 1.34375 -0.6875 2.5625 -1.5 3.875 -2.25 c 5.1875 -3 6.59375 -3.6875 8.109375 -4.0625 c 9.625 -4.4375 11.25 -4.5 13 -4",
            "13 -4 c 11.25 -4.5 9.625 -4.4375 8.109375 -4.0625 c 6.59375 -3.6875 5.1875 -3 3.875 -2.25 c 2.5625 -1.5 1.34375 -0.6875 0.203125 -0.0625 c -0.9375 0.5625 -2 1 -3 1",
            "-3", "13"),
        ("turn-half",
            "0 0 c -2 -11 13 -8 11 1 11 12 0 12 z",
            "0 0 c -1 -5.5 2.25 -7.5 5.5 -7 c 8.75 -6.5 12 -3.5 11 1",
            "11 1 c 12 -3.5 8.75 -6.5 5.5 -7 c 2.25 -7.5 -1 -5.5 0 0",
            "0", "11"),
        ("inflect-quarter",
            "0 0 c 1 -8 11 8 12 0 12 12 0 12 z",
            "0 0 c 0.25 -2 1.0625 -2.5 2.15625 -2.25 c 3.25 -2 4.625 -1 6 0 c 7.375 1 8.75 2 9.84375 2.25 c 10.9375 2.5 11.75 2 12 0",
            "12 0 c 11.75 2 10.9375 2.5 9.84375 2.25 c 8.75 2 7.375 1 6 0 c 4.625 -1 3.25 -2 2.15625 -2.25 c 1.0625 -2.5 0.25 -2 0 0",
            "0", "12"),
        ("inflect-middle",
            "0 0 c 1 -8 11 8 12 0 12 12 0 12 z",
            "2.15625 -2.25 c 3.25 -2 4.625 -1 6 0 c 7.375 1 8.75 2 9.84375 2.25",
            "9.84375 2.25 c 8.75 2 7.375 1 6 0 c 4.625 -1 3.25 -2 2.15625 -2.25",
            "2.15625", "9.84375"),
    ] {
        for (direction, curve, from, to) in [("forward", second, start, end), ("reverse", reversed, end, start)] {
            for (side, y) in [("touching", -14), ("overlapping", 12)] {
                for tol in ["0.03125", "0.5"] {
                    writeln!(s, "case shared-cubic-{name}-{side}-{direction}-{tol}
d2path 0 alt m {first}
d2path 1 alt m {curve} {to} {y} {from} {y} z");
                    for op in ["intersect", "union", "xor", "exclude"] {
                        writeln!(s, "d2combine 0 1 {op} {tol}\nd2combine 1 0 {op} {tol}");
                    }
                    writeln!(s, "end");
                }
            }
        }
    }
    for (name, first, second, tol) in [
        ("shallow-quarter", "alt m 8.5625 -6 c -7.4375 2 -27.4375 2 -39.4375 -6 -39.4375 -82 8.5625 -82 z",
            "alt m 8.5625 -6 c 4.5625 -4 0.3125 -2.5 -4 -1.5 c -8.3125 -0.5 -12.6875 0 -16.9375 0 c -21.1875 0 -25.3125 -0.5 -29.125 -1.5 c -32.9375 -2.5 -36.4375 -4 -39.4375 -6 -39.4375 62 8.5625 62 z", "0.125"),
        ("tilted-half", "wind m 20.5 4.0625 c 12.5 0.0625 4.5 -11.9375 -3.5 6.0625 -3.5 42.0625 20.5 42.0625 z",
            "wind m 8.5 -3.1875 c 4.5 -4.4375 0.5 -2.9375 -3.5 6.0625 -3.5 -29.9375 8.5 -29.9375 z", "0.125"),
        ("shallow-middle", "alt m 12.4375 -1.375 c 8.4375 0.625 3.4375 0.625 0.4375 -1.375 0.4375 -20.375 12.4375 -20.375 z",
            "alt m 3.015625 -0.25 c 3.96875 0 5 0.125 6.0625 0.125 c 7.125 0.125 8.21875 0 9.296875 -0.25 9.296875 15.625 3.015625 15.625 z", "0.125"),
        ("tilted-quarter", "alt m 9.125 -13 c 5.125 -5 -6.875 3 11.125 11 47.125 11 47.125 -13 z",
            "wind m 9.125 -13 c 8.125 -11 6.625 -9 5.21875 -7 c 3.8125 -5 2.5 -3 1.875 -1 c 1.25 1 1.3125 3 2.65625 5 c 4 7 6.625 9 11.125 11 -24.875 11 -24.875 -13 z", "1.25"),
        ("tilted-reversed-half", "alt m 16.75 -11.8125 c 8.75 -15.8125 0.75 -27.8125 -7.25 -9.8125 -7.25 26.1875 16.75 26.1875 z",
            "alt m -7.25 -9.8125 c -3.25 -18.8125 0.75 -20.3125 4.75 -19.0625 c 8.75 -17.8125 12.75 -13.8125 16.75 -11.8125 16.75 -45.8125 -7.25 -45.8125 z", "0.03125"),
    ] {
        writeln!(s, "case shared-cubic-coincident-trim-{name}
d2path 0 {first}
d2path 1 {second}");
        for op in ["intersect", "union", "xor", "exclude"] {
            writeln!(s, "d2combine 0 1 {op} {tol}\nd2combine 1 0 {op} {tol}");
        }
        writeln!(s, "end");
    }
    for (name, first, second) in [
        ("late-turn", "0 0 c -2 -11 13 -8 11 1 11 15 0 15 z",
            "0 0 c -1.5 -8.25 6.5625 -8.625 9.84375 -4.5 9.84375 -15"),
        ("short-turn", "5 2 c 6 -3 -0.5 -4 0 -2 0 15 5 15 z",
            "0 -2 c -0.375 -3.5 3.1875 -3.3125 4.5703125 -1.015625 4.5703125 -15"),
        ("wide-turn", "0 0 c -2 -10 10 -11 8 0 8 15 0 15 z",
            "0 0 c -1.5 -7.5 4.875 -9.9375 7.3125 -6.046875 7.3125 -15"),
        ("early-turn", "10 3 c 12 3 -4 -6 0 0 0 15 10 15 z",
            "0 0 c -3 -4.5 5.25 -0.5625 8.71875 1.6875 8.71875 -15"),
    ] {
        for (plane, matrix) in [
            ("vertical", "1 0 0 1 0 0"), ("horizontal", "0 -1 1 0 0 0"),
            ("translated", "1 0 0 1 .0625 3.125"),
        ] {
            for (side, edge) in [("aligned", "0"), ("skewed", ".015625")] {
                for tol in ["0.03125", "0.125"] {
                    writeln!(s, "case shared-cubic-axis-{name}-{plane}-{side}-{tol}
d2path 0 alt m {first}
d2path 1 alt m {second} {edge} -15 z
d2xf 2 0 {matrix}
d2xf 3 1 {matrix}");
                    for op in ["intersect", "union", "xor", "exclude"] {
                        writeln!(s, "d2combine 2 3 {op} {tol}\nd2combine 3 2 {op} {tol}");
                    }
                    writeln!(s, "end");
                }
            }
        }
    }
    for (name, plain, anchors, transform, scale) in [
        ("lens", "0 0 c 0 5 10 5 10 0 c 10 -6 0 -6 0 0",
            "0 0 c 0 5 10 5 10 0 10 0 c 10 -6 0 -6 0 0",
            "68719476736 34359738368.0 -34359738368.0 -17179869184.0 0 0", 68719476736_i64),
        ("three-arcs", "0 0 c 2 -8 12 -12 13 3 c 12 10 6 14 4 1 c 3 -4 -4 2 0 0",
            "0 0 c 2 -8 12 -12 13 3 13 3 c 12 10 6 14 4 1 4 1 c 3 -4 -4 2 0 0",
            "68719476736 137438953472 34359738368.0 68719476736 0 0", 68719476736_i64),
        ("quarter-arcs", "-3 0 c -3 -7 -1 -5 0 -5 c 2 -5 3 -2 3 0 c 3 2 0 5 0 5 c -4 6 -3 2 -3 0",
            "-3 0 c -3 -7 -1 -5 0 -5 0 -5 c 2 -5 3 -2 3 0 3 0 c 3 2 0 5 0 5 0 5 c -4 6 -3 2 -3 0",
            "68719476736 -137438953472 34359738368.0 -68719476736 0 0", 68719476736_i64),
        ("round-fold", "0 0 c 2 -3 5 -3 6 -1 c 9 1 8 3 2 4 c 1 2 -1 2 0 0",
            "0 0 c 2 -3 5 -3 6 -1 6 -1 c 9 1 8 3 2 4 2 4 c 1 2 -1 2 0 0",
            "68719476736 34359738368.0 -34359738368.0 -17179869184.0 0 0", 68719476736_i64),
        ("closing-edge", "0 0 c 2 -3 5 -3 6 -1 c 9 1 8 3 2 4",
            "0 0 c 2 -3 5 -3 6 -1 6 -1 c 9 1 8 3 2 4",
            "68719476736 -137438953472 34359738368.0 -68719476736 0 0", 68719476736_i64),
        ("collinear", "0 0 c 1 2 2 4 3 6 c 4 8 -3 -6 -2 -4 c -1 -2 0 0 0 0",
            "0 0 c 1 2 2 4 3 6 3 6 c 4 8 -3 -6 -2 -4 -2 -4 c -1 -2 0 0 0 0",
            "17592186044416 8796093022208.0 -8796093022208.0 -4398046511104.0 0 0", 17592186044416_i64),
    ] {
        for (joins, path) in [("plain", plain), ("anchors", anchors)] {
            for (figure, begin, end) in [("filled", "m", "z"), ("hollow", "h", "z")] {
                for (detail, tolerance) in [("fine", scale / 32), ("medium", scale / 8), ("coarse", scale / 2)] {
                    writeln!(s, "case centered-cubic-crossing-{name}-{joins}-{figure}-{detail}
d2path 0 alt {begin} {path} {end}
d2xf 1 0 {transform}
d2outline 1 {tolerance}
d2combine 1 1 union {tolerance}
d2combine 1 1 intersect {tolerance}
end");
                }
            }
        }
    }
    writeln!(s, "case centered-cubic-crossing-codirected-winding
d2path 0 wind m 0 0 c 2 -8 12 -12 13 3 c 12 10 6 14 4 1 c 3 -4 -4 2 0 0 z
d2xf 1 0 -274877906944 549755813888 -137438953472 274877906944 996432412672 515396075520
d2combine 1 1 intersect 137438953472
end");
    for (name, filled, hollow, transform, tolerance) in [
        ("36-cubic-quarter-arc-anchors-2-0.125",
            "alt m -3 0 c -3 -7 -1 -5 0 -5 0 -5 c 2 -5 3 -2 3 0 3 0 c 3 2 0 5 0 5 0 5 c -4 6 -3 2 -3 0 z",
            "alt h -3 0 c -3 -7 -1 -5 0 -5 0 -5 c 2 -5 3 -2 3 0 3 0 c 3 2 0 5 0 5 0 5 c -4 6 -3 2 -3 0 z",
            "68719476736 34359738368.0 -34359738368.0 -17179869184.0 0 0", "8589934592.0"),
        ("36-line-lens-anchors-1-0.03125",
            "alt m 0 0 c 0 5 10 5 10 0 10 0 c 10 -6 0 -6 0 0 z",
            "alt h 0 0 c 0 5 10 5 10 0 10 0 c 10 -6 0 -6 0 0 z",
            "68719476736 -137438953472 34359738368.0 -68719476736 0 0", "2147483648.0"),
        ("44-cubic-quarter-arc-anchors-1-0.5",
            "alt m -3 0 c -3 -7 -1 -5 0 -5 0 -5 c 2 -5 3 -2 3 0 3 0 c 3 2 0 5 0 5 0 5 c -4 6 -3 2 -3 0 z",
            "alt h -3 0 c -3 -7 -1 -5 0 -5 0 -5 c 2 -5 3 -2 3 0 3 0 c 3 2 0 5 0 5 0 5 c -4 6 -3 2 -3 0 z",
            "17592186044416 -35184372088832 8796093022208.0 -17592186044416 0 0", "8796093022208.0"),
        ("44-cubic-closing-edge-anchors-0-0.03125",
            "alt m 0 0 c 2 -3 5 -3 6 -1 6 -1 c 9 1 8 3 2 4 z",
            "alt h 0 0 c 2 -3 5 -3 6 -1 6 -1 c 9 1 8 3 2 4 z",
            "17592186044416 35184372088832 8796093022208.0 17592186044416 0 0", "549755813888.0"),
        ("44-line-three-arc-anchors-0-0.5",
            "alt m 0 0 c 2 -8 12 -12 13 3 13 3 c 12 10 6 14 4 1 4 1 c 3 -4 -4 2 0 0 z",
            "alt h 0 0 c 2 -8 12 -12 13 3 13 3 c 12 10 6 14 4 1 4 1 c 3 -4 -4 2 0 0 z",
            "17592186044416 35184372088832 8796093022208.0 17592186044416 0 0", "8796093022208.0"),
        ("44-line-quarter-arc-anchors-1-0.125",
            "alt m -3 0 c -3 -7 -1 -5 0 -5 0 -5 c 2 -5 3 -2 3 0 3 0 c 3 2 0 5 0 5 0 5 c -4 6 -3 2 -3 0 z",
            "alt h -3 0 c -3 -7 -1 -5 0 -5 0 -5 c 2 -5 3 -2 3 0 3 0 c 3 2 0 5 0 5 0 5 c -4 6 -3 2 -3 0 z",
            "17592186044416 -35184372088832 8796093022208.0 -17592186044416 0 0", "2199023255552.0"),
    ] {
        for (figure, path) in [("filled", filled), ("hollow", hollow)] {
            writeln!(s, "case centered-cubic-head-{name}-{figure}
d2path 0 {path}
d2xf 1 0 {transform}
d2outline 1 {tolerance}
d2combine 1 1 union {tolerance}
d2combine 1 1 intersect {tolerance}
end");
        }
    }
    for (axis, fold, reversal) in [
        ("horizontal", "3 1 c 12 1 16 1 7 1 c -5 1 -9 1 3 1", "5 1 c 18 1 -5 1 5 1"),
        ("vertical", "7 -3 c 7 -12 7 -16 7 -7 c 7 5 7 9 7 -3", "7 -5 c 7 -18 7 5 7 -5"),
        ("diagonal", "4 -7 c 13 11 17 19 8 1 c -4 -23 -8 -31 4 -7", "6 -3 c 19 23 -4 -23 6 -3"),
        ("reflected", "15 8 c -3 17 -11 21 7 12 c 31 0 39 -4 15 8", "11 10 c -15 23 31 0 11 10"),
    ] {
        for (shape, path) in [("fold", fold), ("reversal", reversal)] {
            for (figure, begin) in [("alternate", "alt m"), ("winding", "wind m"), ("hollow", "alt h")] {
                for tolerance in ["0.125", "0.5", "2"] {
                    writeln!(s, "case collinear-cubic-{axis}-{shape}-{figure}-{tolerance}
d2path 0 {begin} {path} z
d2outline 0 {tolerance}
end");
                }
            }
        }
    }
    for (axis, transform) in [
        ("diagonal", "1 2 0.5 1 0 0"),
        ("reflected", "1 -2 0.5 -1 0 0"),
        ("opposed", "1 0.5 -0.5 -0.25 0 0"),
    ] {
        for (figure, begin) in [("filled", "m"), ("hollow", "h")] {
            for tolerance in ["0.03125", "0.125", "0.5"] {
                writeln!(s, "case collinear-cubic-transform-{axis}-{figure}-{tolerance}
d2path 0 alt {begin} 0 0 c 0 5 10 5 10 0 c 10 -6 0 -6 0 0 z
d2xf 1 0 {transform}
d2outline 1 {tolerance}
end");
            }
        }
    }
    for (axis, ascending, descending) in [
        ("horizontal", "7 -11 6 -11 11 -11 c 6 -11 7 -11", "3 -11 4 -11 -1 -11 c 4 -11 3 -11"),
        ("vertical", "5 -9 5 -10 5 -5 c 5 -10 5 -9", "5 -13 5 -12 5 -17 c 5 -12 5 -13"),
        ("diagonal", "9 -9 7 -10 17 -5 c 7 -10 9 -9", "1 -13 3 -12 -7 -17 c 3 -12 1 -13"),
        ("reflected", "7 -15 6 -13 11 -23 c 6 -13 7 -15", "3 -7 4 -9 -1 1 c 4 -9 3 -7"),
    ] {
        for (direction, path) in [("ascending", ascending), ("descending", descending)] {
            for (figure, begin) in [("winding", "wind m"), ("hollow", "alt h")] {
                for tolerance in ["0.125", "2"] {
                    writeln!(s, "case collinear-cubic-retraced-{axis}-{direction}-{figure}-{tolerance}
d2path 0 {begin} 5 -11 c {path} 5 -11 z
d2outline 0 {tolerance}
end");
                    writeln!(s, "case collinear-cubic-retraced-combine-{axis}-{direction}-{figure}-{tolerance}
d2path 0 {begin} 5 -11 c {path} 5 -11 z
d2path 1 {begin} 5 -11 c {path} 5 -11 z
d2combine 0 0 union {tolerance}
d2combine 0 1 union {tolerance}
d2combine 1 0 intersect {tolerance}
end");
                }
            }
        }
    }
    for (axis, path) in [
        ("diagonal", "wind m 15 -6 c 31 2 23 -2 15 -6 c -11 -19 7 -10 -11 -19 c 7 -10 -11 -19 15 -6"),
        ("vertical", "alt h 5 -13 c 5 -6 5 1 5 -13 c 5 -24 5 -20 5 -24 c 5 -20 5 -24 5 -13"),
    ] {
        for tolerance in ["0.125", "0.5", "2"] {
            writeln!(s, "case collinear-cubic-retraced-after-fold-{axis}-{tolerance}
d2path 0 {path} z
d2outline 0 {tolerance}
end");
        }
    }
    for (name, forward, reverse) in [
        ("vertical-two-cubics",
            "wind m 5 -13 c 5 -1 5 -7 5 -13 c 5 -29 5 -45 5 -13",
            "wind m 5 -13 c 5 -45 5 -29 5 -13 c 5 -7 5 -1 5 -13"),
        ("reflected-single-hollow",
            "alt h 4 -9 c -7 13 15 -31 4 -9",
            "alt h 4 -9 c 15 -31 -7 13 4 -9"),
        ("reflected-pair-hollow",
            "alt h 0 -1 c 20 -41 10 -21 0 -1 c -13 25 -26 51 0 -1",
            "alt h 0 -1 c -26 51 -13 25 0 -1 c 10 -21 20 -41 0 -1"),
        ("diagonal-retraced-pair",
            "alt m 3 -13 c -9 -25 -3 -19 3 -13 c 19 3 9 -7 19 3 c 9 -7 19 3 3 -13",
            "alt m 3 -13 c 19 3 9 -7 19 3 c 9 -7 19 3 3 -13 c -3 -19 -9 -25 3 -13"),
        ("horizontal-single-winding",
            "wind m 11 -11 c 25 -11 -3 -11 11 -11",
            "wind m 11 -11 c -3 -11 25 -11 11 -11"),
        ("reflected-single-filled",
            "alt m 2 -5 c -8 15 12 -25 2 -5",
            "alt m 2 -5 c 12 -25 -8 15 2 -5"),
    ] {
        for (direction, path) in [("forward", forward), ("reverse", reverse)] {
            for tolerance in ["0.125", "0.5", "2"] {
                writeln!(s, "case collinear-cubic-join-{name}-{direction}-{tolerance}
d2path 0 {path} z
d2outline 0 {tolerance}
end");
            }
        }
    }
    for tolerance in ["0.03125", "0.125", "0.5"] {
        writeln!(s, "case collinear-cubic-join-transform-{tolerance}
d2path 0 alt m 0 0 c 2 -3 5 -3 6 -1 c 9 1 8 3 2 4 c 1 2 -1 2 0 0 z
d2xf 1 0 1 0.5 -0.5 -0.25 0 0
d2outline 1 {tolerance}
end");
    }
    for (axis, monotone, folded) in [
        ("horizontal", "5 -7 19 -7 20 -7 c 7 -7 17 -7", "-4 -7 28 -7 20 -7 c 8 -7 16 -7"),
        ("vertical", "4 -6 4 8 4 9 c 4 -4 4 6", "4 -15 4 17 4 9 c 4 -3 4 5"),
        ("diagonal", "5 -5 19 23 20 25 c 7 -1 17 19", "-4 -23 28 41 20 25 c 8 1 16 17"),
        ("reflected", "2 -6 -26 8 -28 9 c -2 -4 -22 6", "20 -15 -44 17 -28 9 c -4 -3 -20 5"),
    ] {
        for (shape, path) in [("monotone", monotone), ("folded", folded)] {
            for (figure, begin) in [("filled", "alt m"), ("hollow", "alt h")] {
                for tolerance in ["0.0625", "0.25", "1"] {
                    writeln!(s, "case collinear-cubic-predecessor-{axis}-{shape}-{figure}-{tolerance}
d2path 0 {begin} 4 -7 c {path} 4 -7 z
d2outline 0 {tolerance}
end");
                }
            }
        }
    }
    for (name, path) in [
        ("horizontal-cut-head", "alt m 9 7 c 8 7 -7 7 -8 7 c -23 7 -20 7 -25 7 c -10 7 -18 7 -8 7 c 9 7 -6 7 9 7"),
        ("reflected-cut-head", "alt m -12 11 c -10 7 -11 9 -7 1 c -7 1 -3 -7 -1 -11 c -3 -7 -6 -1 -7 1 c -9 5 -9 5 -12 11"),
        ("hollow-cut-head", "alt h 24 -4 c 19 -4 7 -4 0 -4 c -14 -4 -11 -4 -20 -4 c -4 -4 -7 -4 0 -4 c 21 -4 2 -4 24 -4"),
    ] {
        for tolerance in ["0.0625", "0.25", "1"] {
            writeln!(s, "case collinear-cubic-predecessor-{name}-{tolerance}
d2path 0 {path} z
d2outline 0 {tolerance}
end");
        }
    }
    for (name, forward, reverse) in [
        ("horizontal-filled", "alt m 1 -11 c -29 -11 -14 -11 1 -11 12 -11 1 -11",
            "alt m 1 -11 12 -11 1 -11 c -14 -11 -29 -11 1 -11"),
        ("diagonal-hollow", "alt h 0 -16 2 -14 0 -16 c -4 -20 -8 -24 0 -16",
            "alt h 0 -16 c -8 -24 -4 -20 0 -16 2 -14 0 -16"),
    ] {
        for (direction, path) in [("forward", forward), ("reverse", reverse)] {
            for tolerance in ["0.125", "0.5", "2"] {
                writeln!(s, "case collinear-cubic-straight-predecessor-{name}-{direction}-{tolerance}
d2path 0 {path} z
d2outline 0 {tolerance}
end");
            }
        }
    }
    writeln!(s, "case collinear-cubic-straight-predecessor-cut-head
d2path 0 alt m -16 -3 c -16 -3 -25 -3 -16 -3 -13 -3 c -1 -3 4 -3 1 -3 c -17 -3 -8 -3 -16 -3 z
d2outline 0 0.25
end
case collinear-cubic-straight-predecessor-intact-head
d2path 0 alt m 9 3 c -2 -8 9 3 9 3 14 8 9 3 z
d2outline 0 0.0625
end");
    for (axis, transform, tolerance) in [
        ("diagonal", "2 1 1 0.5 3 -2", "0.125"),
        ("diagonal", "2 1 1 0.5 3 -2", "1"),
        ("reflected", "-1 2 0.5 -1 -9 8", "1"),
    ] {
        for (figure, begin) in [("filled", "m"), ("hollow", "h")] {
            for (join, anchor) in [("plain", ""), ("anchor", "15 5 ")] {
                writeln!(s, "case collinear-cubic-retraced-combine-transform-{axis}-{figure}-{join}-{tolerance}
d2path 0 alt {begin} 0 0 c 4 7 12 -4 15 5 {anchor}c 12 -4 4 7 0 0 z
d2xf 1 0 {transform}
d2combine 1 1 union {tolerance}
d2combine 1 1 intersect {tolerance}
end");
            }
        }
    }
    for (name, points, tolerance) in [
        ("horizontal", ["-182.5 0", "-54.5 0", "73.5 0", "521.5 0"], "8"),
        ("vertical", ["0 -49", "0 -49", "0 399", "0 399"], "16"),
        ("diagonal", ["-182.5 -365", "-54.5 -109", "73.5 147", "521.5 1043"], "8"),
        ("stationary-midpoint", ["-224 0", "224 0", "-224 0", "224 0"], "16"),
    ] {
        let [p0, p1, p2, p3] = points;
        for (direction, [p0, p1, p2, p3]) in [("forward", points), ("reverse", [p3, p2, p1, p0])] {
            writeln!(s, "case collinear-cubic-retraced-combine-rounding-{name}-{direction}
d2path 0 alt m {p0} c {p1} {p2} {p3} c {p2} {p1} {p0} z
d2combine 0 0 union {tolerance}
d2combine 0 0 intersect {tolerance}
end");
            writeln!(s, "case retraced-outline-rounding-{name}-{direction}
d2path 0 alt m {p0} c {p1} {p2} {p3} c {p2} {p1} {p0} z
d2outline 0 {tolerance}
end");
        }
    }
    for (name, begin, points) in [
        ("alternate", "alt m", ["-3 -6", "7 3", "-19 4", "-4 6"]),
        ("winding", "wind m", ["-10 18", "-14 18", "17 6", "3 0"]),
        ("hollow", "alt h", ["-7 16", "-7 11", "14 14", "6 7"]),
        ("rounding", "wind m", ["-17 2", "3 8", "5 8", "-3 9"]),
        ("near-horizontal", "alt h", ["8 8.00183105469", "-1.5 8.00036621094", "0.5 8.00024414062", "3 8"]),
    ] {
        let [p0, p1, p2, p3] = points;
        for (direction, [p0, p1, p2, p3]) in [("forward", points), ("reverse", [p3, p2, p1, p0])] {
            for tolerance in ["0.0625", "0.25", "1"] {
                writeln!(s, "case retraced-curve-{name}-{direction}-{tolerance}
d2path 0 {begin} {p0} c {p1} {p2} {p3} c {p2} {p1} {p0} z
d2path 1 {begin} {p0} c {p1} {p2} {p3} c {p2} {p1} {p0} z
d2outline 0 {tolerance}
d2combine 0 0 union {tolerance}
d2combine 1 0 intersect {tolerance}
end");
            }
        }
    }
    for (name, path, transform, tolerances) in [
        ("shear", "alt m 0 0 c 8 8 12 25 12 25 c 12 25 8 8 0 0",
            "2 0 -1.5 1 12 -8", ["0.3125", "1.5", "4"]),
        ("shear-anchor", "alt m -1 7 c -1 7 15 3 0 0 0 0 c 15 3 -1 7 -1 7",
            "1 0.5 0.25 2 3 -2", ["0.3125", "1.5", "4"]),
        ("rotation", "alt h 0 0 c 3 19 -5 26 16 30 c -5 26 3 19 0 0",
            "1 1 -1 1 12 16", ["0.15625", "0.75", "2"]),
        ("large", "wind m 0 0 c -8 14 -17 18 -17 18 c -17 18 -8 14 0 0",
            "8796093022208 0 0 8796093022208 -128 256", ["1374389534720", "6597069766656", "17592186044416"]),
    ] {
        for tolerance in tolerances {
            writeln!(s, "case retraced-curve-transform-{name}-{tolerance}
d2path 0 {path} z
d2xf 1 0 {transform}
d2outline 1 {tolerance}
d2combine 1 1 union {tolerance}
d2combine 1 1 intersect {tolerance}
end");
        }
    }
    let mut add_retraced_outlines = |kind, endpoint, cases: &[(_, _, [&str; 4], _, _)]| {
        writeln!(s, "
# A retraced cubic whose two sweep chains {endpoint} at the same vertex.");
        for &(name, begin, [p0, p1, p2, p3], transform, tolerance) in cases {
            writeln!(s, "case retraced-outline-{kind}-{name}
d2path 0 {begin} {p0} c {p1} {p2} {p3} c {p2} {p1} {p0} z");
            if let Some(transform) = transform {
                writeln!(s, "d2xf 1 0 {transform}
d2outline 1 {tolerance}");
            } else {
                writeln!(s, "d2outline 0 {tolerance}");
            }
            writeln!(s, "end");
        }
    };
    add_retraced_outlines("peak", "start", &[
        ("uneven-arms-fine", "alt m", ["0 -8", "12 20", "7 20", "10 -2"],
            None, "0.125"),
        ("uneven-arms-coarse", "alt m", ["0 -8", "12 20", "7 20", "10 -2"],
            None, "4"),
        ("winding", "wind m", ["5 0", "5 20", "-2 19", "-2 -1"],
            None, "0.5"),
        ("alternate", "alt m", ["9 -6", "-10 13", "-7 9", "9 1"],
            None, "1"),
        ("separate-chains", "alt m", ["7 -3", "-7 20", "-4 11", "-10 -1"],
            None, "0.125"),
        ("rounding-entering-arm", "wind m", ["0.1298828125 0.0", "0.1298828125 20.0", "-6.8701171875 19.0", "-6.8701171875 -1.0"],
            None, "0.125"),
        ("rounding-before-peak", "wind m", ["3.0625 0.0", "3.0625 20.0", "-3.9375 19.0", "-3.9375 -1.0"],
            None, "0.125"),
        ("rounding-after-peak", "wind m", ["3.71875 0.0", "3.71875 20.0", "-3.28125 19.0", "-3.28125 -1.0"],
            None, "0.125"),
        ("rounding-leaving-arm", "wind m", ["5.0 -13.9853515625", "5.0 6.0146484375", "-2.0 5.0146484375", "-2.0 -14.9853515625"],
            None, "0.125"),
        ("rounding-odd-arm-length", "alt m", ["13.03125 -6.0", "-5.96875 13.0", "-2.96875 9.0", "13.03125 1.0"],
            None, "1.0"),
        ("rounding-odd-second-arm", "alt m", ["9.0 -13.53125", "-10.0 5.46875", "-7.0 1.46875", "9.0 -6.53125"],
            None, "1.0"),
        ("rounding-near-end", "wind m", ["5.0 -3.6279296875", "5.0 16.3720703125", "-2.0 15.3720703125", "-2.0 -4.6279296875"],
            None, "0.125"),
        ("transform-reflect-rounding", "alt h", ["7 3", "0 1", "-2 0", "0 0"],
            Some("0 -1 -1 0 0.5 0.5"), "0.75"),
        ("transform-rotate-fine", "wind m", ["0 0", "-4 19", "7 24", "-16 37"],
            Some("1 1 -1 1 12 16"), "0.15625"),
        ("transform-rotate-coarse", "wind m", ["0 0", "-4 19", "7 24", "-16 37"],
            Some("1 1 -1 1 12 16"), "0.75"),
        ("transform-reflect", "wind m", ["7 9", "12 9", "-10 0", "0 0"],
            Some("0 -1 -1 0 0.5 0.5"), "2.0"),
        ("transform-tilt", "wind m", ["16 10", "16 10", "19 6", "0 0"],
            Some("1099511627776 549755813888 0 -1099511627776 12 18"), "2199023255552.0"),
        ("reverse", "wind m", ["4.5 -4.0", "3.75 -4.5", "4.25 4.0", "1.75 -2.5"],
            None, "0.0625"),
        ("swap-axes", "wind m", ["-2.25 2.75", "557.75 354.75", "-482.25 450.75", "13.75 -93.25"],
            None, "48"),
    ]);
    add_retraced_outlines("tail", "end", &[
        ("even-earlier-head", "wind m", ["0 6", "0 -9", "-4 -10", "6 -0"],
            None, "4"),
        ("even-later-head", "alt m", ["4 -2", "4 -14", "2 -10", "8 6"],
            None, "4"),
        ("odd-earlier-head", "alt h", ["-4 8", "-4 -10", "-5 -17", "7 -4"],
            None, "4"),
        ("odd-later-head", "wind m", ["-5 -0", "-5 -10", "1 -16", "10 4"],
            None, "4"),
        ("even-many-spans", "alt m", ["0 8", "12 -20", "7 -20", "10 2"],
            None, "0.125"),
        ("odd-uneven-spans", "wind m", ["10 8", "-3 -10", "-15 -12", "-10 -0"],
            None, "1"),
        ("rounding-even-earlier-head", "alt m", ["-7.46875 8.0", "4.53125 -20.0", "-0.46875 -20.0", "2.53125 2.0"],
            None, "4.0"),
        ("rounding-even-later-head", "alt m", ["6.0 15.8125", "8.0 -9.1875", "11.0 -2.1875", "-5.0 10.8125"],
            None, "4.0"),
        ("rounding-joined-earlier-head-x", "alt m", ["7.875 -1.0", "7.875 -11.0", "-4.125 -14.0", "-4.125 2.0"],
            None, "1.0"),
        ("rounding-joined-earlier-head-y", "alt m", ["5.0 8.875", "5.0 -1.125", "-7.0 -4.125", "-7.0 11.875"],
            None, "1.0"),
        ("rounding-joined-later-head-x", "wind m", ["19.5625 8.0", "6.5625 -10.0", "-5.4375 -12.0", "-0.4375 0.0"],
            None, "1.0"),
        ("rounding-joined-later-head-y", "wind m", ["10.0 16.78125", "-3.0 -1.21875", "-15.0 -3.21875", "-10.0 8.78125"],
            None, "1.0"),
        ("rounding-joined-uneven", "alt m", ["-4.4375 -2.0", "-4.4375 -11.0", "9.5625 -25.0", "-13.4375 1.0"],
            None, "1.0"),
        ("rounding-joined-reversed", "alt m", ["14.25 3.0", "-11.75 -28.0", "6.25 -9.0", "8.25 2.0"],
            None, "1.0"),
        ("transform-translate", "alt m", ["8 0", "-7 -32", "5 -54", "-7 8"],
            Some("1 0 0 1 3.5 -4.25"), "7"),
        ("transform-reflect", "alt m", ["-6 14", "-6 -24", "-24 -36", "9 9"],
            Some("-1 0 0 1 -9 0.125"), "7"),
        ("transform-shear", "alt m", ["-5 14", "-5 -59", "5 -56", "5 -4"],
            Some("1 0.375 0.625 1 2 7"), "6.125"),
        ("transform-large", "wind m", ["15 9", "8 -33", "24 -47", "-4 0"],
            Some("17592186044416 0 0 17592186044416 -128 512"), "123145302310912"),
        ("transform-shallow-y", "alt h", ["9 6", "-4 -59", "-6 -50", "-6 -1"],
            Some("1 0 0 9.5367431640625e-07 0 0"), "0.4375"),
        ("transform-shallow-x", "alt h", ["7 -3", "7 -29", "9 -62", "-12 12"],
            Some("3.814697265625e-06 0 0 1 -0.0625 4"), "7"),
    ]);
    writeln!(s, "
# Union and intersection of two matching retraced cubic figures.");
    for (name, first, second, [p0, p1, p2, p3], reverse, transform, tolerance) in [
        ("reversed-alternate-to-winding", "alt m", "wind m", ["-3 0", "-19 11", "18 20", "-5 24"],
            true, None, "0.0625"),
        ("reversed-filled-to-hollow", "wind m", "alt h", ["-6 43", "3 27", "-5 23", "2 9"],
            true, None, "0.1875"),
        ("reversed-hollow-to-hollow", "alt h", "wind h", ["-2 3", "17 9", "16 11", "3 15"],
            true, None, "0.75"),
        ("reversed-hollow-to-filled", "wind h", "alt m", ["0 -8", "0 -8", "-24 -3", "16 6"],
            true, None, "2.5"),
        ("reversed-fractional", "wind h", "alt m", ["-0.5 11.5", "-0.5 11.5", "-0.125 10.625", "-2.0 8.0"],
            true, None, "0.3125"),
        ("reversed-winding-hollow", "alt m", "wind h", ["6 -4", "158 52", "198 76", "142 140"],
            true, None, "0.5"),
        ("reversed-centered-winding", "wind m", "alt m", ["7 8", "7 8", "14843406974983 7146825580552", "-8796093022201 9345848836104"],
            true, None, "103079215104.0"),
        ("reversed-centered-hollow", "alt h", "wind m", ["9895604649982 8246337208324", "-10445360463874 7696581394436", "-1099511627778 2748779069444", "-2 4"],
            true, None, "412316860416.0"),
        ("horizontal-controls", "alt m", "wind h", ["-130.0 0.0", "-2.0 0.0", "-66.0 0.0", "254.0 0.0"],
            true, None, "8.0"),
        ("vertical-controls", "alt m", "wind h", ["0.0 -130.0", "0.0 -2.0", "0.0 -66.0", "0.0 254.0"],
            true, None, "8.0"),
        ("diagonal-controls", "alt m", "wind h", ["-130.0 -260.0", "-2.0 -4.0", "-66.0 -132.0", "254.0 508.0"],
            true, None, "8.0"),
        ("reflected-controls", "alt m", "wind h", ["762.0 -254.0", "-198.0 66.0", "-6.0 2.0", "-390.0 130.0"],
            true, None, "8.0"),
        ("reversed-horizontal-controls", "alt m", "wind h", ["254.0 0.0", "-66.0 0.0", "-2.0 0.0", "-130.0 0.0"],
            true, None, "8.0"),
        ("reversed-diagonal-controls", "alt m", "wind h", ["254.0 508.0", "-66.0 -132.0", "-2.0 -4.0", "-130.0 -260.0"],
            true, None, "8.0"),
        ("half-identical", "alt m", "alt m", ["0.125 0.0", "-1.75 2.375", "-1.875 2.25", "1.0 0.125"],
            false, None, "1.0"),
        ("half-reversed", "alt m", "wind m", ["0.125 0.0", "-1.75 2.375", "-1.875 2.25", "1.0 0.125"],
            true, None, "1.0"),
        ("half-mixed-fill", "alt m", "alt h", ["32 64", "128 928", "320 800", "-288 64"],
            true, None, "256"),
        ("half-centered", "alt m", "alt h", ["-6597069766656 5497558138880", "-16492674416640 30786325577728", "-13194139533312 24189255811072", "-6597069766656 1099511627776"],
            true, None, "4398046511104"),
        ("three-hollow-to-filled", "wind h", "wind m", ["-0.5 -0.625", "1.25 4.375", "1.375 1.625", "-1.625 -0.375"],
            true, None, "1.0"),
        ("three-filled-to-hollow", "alt m", "wind h", ["-10 -5", "13 33", "1 25", "-1 1"],
            true, None, "8"),
        ("three-uneven", "alt h", "alt h", ["-96 -64", "352 896", "-96 1120", "416 96"],
            true, None, "256"),
        ("three-centered", "alt h", "wind h", ["0 4398046511104", "-10995116277760 17592186044416", "-1099511627776 23089744183296", "4398046511104 1099511627776"],
            true, None, "4398046511104"),
        ("three-reflection", "wind h", "wind h", ["-6 1", "7 15", "-3 29", "-11 -1"],
            true, Some("-1 0 0 1 2 4"), "8.0"),
        ("three-shear", "alt h", "wind m", ["3 -5", "-8 17", "-10 26", "-8 0"],
            true, Some("1 0.25 -0.125 1 3 -7"), "8.0"),
        ("three-shallow-y", "wind h", "wind h", ["-0.125 -0.25", "0.375 1.625", "0.125 3.0", "1.125 0.25"],
            true, Some("1 0 0 0.0001220703125 -5 0.125"), "0.25"),
        ("three-centered-transform", "wind m", "wind m", ["7 1", "-15 31", "2 29", "6 3"],
            false, Some("1099511627776 0 0 1099511627776 -128 256"), "4398046511104.0"),
        ("four-one-entering-kept", "wind m", "wind m", ["-35 23", "-60 34", "-46 29", "-18 -15"],
            true, None, "4"),
        ("four-one-entering-join-last", "wind h", "wind h", ["1 -37", "32 38", "-17 69", "42 14"],
            false, None, "8"),
        ("four-two-entering-backward", "wind h", "wind h", ["12 -33", "13 72", "-18 50", "22 30"],
            true, None, "8"),
        ("four-two-entering-join-last", "wind h", "wind h", ["21 36", "-43 43", "-34 78", "19 -18"],
            true, None, "16"),
        ("four-two-entering-later-midpoint", "wind h", "wind h", ["51 -27", "56 69", "65 84", "-37 17"],
            false, None, "8"),
        ("four-three-entering-join-first", "wind m", "wind m", ["44 22", "35 46", "27 88", "-29 40"],
            true, None, "8"),
        ("four-three-entering-backward", "alt h", "alt h", ["11 -8", "-72 37", "51 1", "22 -11"],
            false, None, "16"),
        ("four-rounding-one-entering-joined", "alt h", "alt h", ["-0.484375 -1.0", "0.390625 1.8125", "-0.609375 6.5625", "0.765625 0.4375"],
            true, None, "1.0"),
        ("four-rounding-one-entering-kept", "wind m", "wind m", ["-2.1875 -0.330078125", "-3.75 0.357421875", "-2.875 0.044921875", "-1.125 -2.705078125"],
            true, None, "0.25"),
        ("four-rounding-two-entering-backward", "alt h", "alt h", ["-1.25 -1.58984375", "2.8125 -1.15234375", "3.875 3.09765625", "-1.6875 -4.77734375"],
            true, None, "1.0"),
        ("four-rounding-two-entering-later-midpoint", "wind h", "wind h", ["3.1875 -4.416015625", "3.5 1.583984375", "4.0625 2.521484375", "-2.3125 -1.666015625"],
            true, None, "0.5"),
        ("four-rounding-two-entering-joined", "alt m", "alt m", ["0.1484375 1.4375", "2.5859375 4.125", "-5.6640625 3.4375", "-0.4765625 1.8125"],
            true, None, "1.0"),
        ("four-rounding-three-entering-backward", "alt h", "alt h", ["0.6875 -0.826171875", "-4.5 1.986328125", "3.1875 -0.263671875", "1.375 -1.013671875"],
            true, None, "1.0"),
        ("four-rounding-three-entering-joined", "wind h", "wind h", ["3.1875 -5.44921875", "1.5 0.36328125", "-5.0 1.17578125", "-0.4375 -1.63671875"],
            true, None, "1.0"),
        ("four-reflected", "alt h", "alt h", ["-27 34", "-39 42", "5 43", "-7 8"],
            true, Some("-1 0 0 1 3 -.25"), "4.0"),
        ("four-sheared", "alt h", "alt h", ["17 18", "70 83", "4 73", "-20 33"],
            true, Some("1 .25 -.125 1 -3 4"), "8.0"),
        ("four-shallow-y", "alt m", "alt m", ["32 -27", "-20 91", "-23 28", "8 -30"],
            true, Some("1 0 0 .00390625 0 1"), "8.0"),
        ("four-centered", "wind m", "wind m", ["34 31", "47 37", "-61 67", "-33 8"],
            true, Some("1099511627776 0 0 1099511627776 128 -256"), "8796093022208.0"),
    ] {
        let [q0, q1, q2, q3] = if reverse { [p3, p2, p1, p0] } else { [p0, p1, p2, p3] };
        writeln!(s, "case retraced-combine-match-{name}
d2path 0 {first} {p0} c {p1} {p2} {p3} c {p2} {p1} {p0} z
d2path 1 {second} {q0} c {q1} {q2} {q3} c {q2} {q1} {q0} z");
        let (a, b) = if let Some(transform) = transform {
            writeln!(s, "d2xf 2 0 {transform}
d2xf 3 1 {transform}");
            (2, 3)
        } else {
            (0, 1)
        };
        writeln!(s, "d2combine {a} {b} union {tolerance}
d2combine {a} {b} intersect {tolerance}
end");
    }
    writeln!(s, "case retraced-combine-recut-reversed
d2path 0 alt h 7 5 c -14 13 29 17 8 20 c 29 17 -14 13 7 5 z
d2path 1 alt h 8 20 c 29 17 -14 13 7 5 c -14 13 29 17 8 20 z
d2xf 2 0 1099511627776 0 0 1099511627776 -128 256
d2xf 3 1 1099511627776 0 0 1099511627776 -128 256
d2combine 2 3 union 824633720832.0
end
case retraced-combine-recut-mixed-fill
d2path 0 wind m 1 -4 c -14843406974975 4947802324988 13194139533313 10445360463868 549755813889 13194139533308 c 13194139533313 10445360463868 -14843406974975 4947802324988 1 -4 z
d2path 1 alt h 1 -4 c -14843406974975 4947802324988 13194139533313 10445360463868 549755813889 13194139533308 c 13194139533313 10445360463868 -14843406974975 4947802324988 1 -4 z
d2xf 2 0 1099511627776 0 0 1099511627776 -128 256
d2xf 3 1 1099511627776 0 0 1099511627776 -128 256
d2combine 2 3 union 1.1333679558887149e+23
end");
    writeln!(s, "case centered-horizontal-recut-alternate
d2path 0 alt m -805306368 0 3489660928 0 -805306368 4294967296 z m -805306368 0 268435456 -3221225472 3489660928 4294967296 z m -805306368 0 -5100273664 -2147483648 -1879048192 2147483648 z
d2outline 0 273
end");
    writeln!(s, "case centered-horizontal-recut-translated
d2path 0 alt m -8589934592 0 60129542144 0 -8589934592 68719476736 z m -8589934592 0 8589934592 -51539607552 60129542144 68719476736 z m -8589934592 0 -77309411328 -34359738368 -25769803776 34359738368 z
d2outline 0 273
end");
    writeln!(s, "case centered-horizontal-recut-winding
d2path 0 wind m -3298534883328 0 14293651161088 0 -3298534883328 17592186044416 z m -3298534883328 0 1099511627776 -13194139533312 14293651161088 17592186044416 z m -3298534883328 0 -20890720927744 -8796093022208 -7696581394432 8796093022208 z
d2outline 0 273
end");
    writeln!(s, "case centered-horizontal-recut-wide
d2path 0 alt m -35184372088832 0 246290604621824 0 -35184372088832 281474976710656 z m -35184372088832 0 35184372088832 -211106232532992 246290604621824 281474976710656 z m -35184372088832 0 -316659348799488 -140737488355328 -105553116266496 140737488355328 z
d2outline 0 273
end");
    writeln!(s, "case centered-horizontal-recut-closure
d2path 0 alt m -6597069766656 0 28587302322176 0 -6597069766656 35184372088832 z m -6597069766656 0 2199023255552 -26388279066624 28587302322176 35184372088832 z m -6597069766656 0 -41781441855488 -17592186044416 -15393162788864 17592186044416 z
d2outline 0 273
end");
    centered_outline_recut_column_cases(&mut s);
    writeln!(s, "case centered-original-spans-uncut-slopes
d2path 0 alt m -103079215104 0 -171798691840 68719476736 -34359738368 -68719476736 z m -103079215104 -274877906944 171798691840 0 -103079215104 0 z m -103079215104 0 -103079215104 274877906944 103079215104 -206158430208 z m -171798691840 206158430208 -377957122048 0 -103079215104 0 z
d2outline 0 273
end
case centered-original-spans-horizontal-span
d2path 0 alt m -6755399441055744 0 -11258999068426240 4503599627370496 -2251799813685248 -4503599627370496 z m -6755399441055744 -18014398509481984 11258999068426240 0 -6755399441055744 0 z m -6755399441055744 0 -6755399441055744 18014398509481984 6755399441055744 -13510798882111488 z m -11258999068426240 13510798882111488 -24769797950537728 0 -6755399441055744 0 z
d2outline 0 273
end
case centered-original-spans-recut-on-start-row
d2path 0 alt m -120259084288 17179869184 -188978561024 85899345920 34359738368 -137438953472 z m -120259084288 -257698037760 154618822656 17179869184 -120259084288 17179869184 z m -120259084288 17179869184 -120259084288 292057776128 85899345920 -188978561024 z m -188978561024 223338299392 -395136991232 17179869184 -120259084288 17179869184 z
d2outline 0 273
end
case centered-original-spans-translated-starts
d2path 0 alt m 0 0 -549755813888 549755813888 549755813888 -549755813888 z m 0 -2199023255552 2199023255552 0 0 0 z m 0 0 0 2199023255552 1649267441664 -1649267441664 z m -549755813888 1649267441664 -2199023255552 0 0 0 z
d2outline 0 273
end
case centered-original-spans-vertical-span
d2path 0 alt m 35184372088832 0 316659348799488 -140737488355328 -246290604621824 140737488355328 z m -1090715534753792 0 35184372088832 562949953421312 35184372088832 0 z m 35184372088832 0 1161084278931456 0 -809240558043136 422212465065984 z m 879609302220800 -140737488355328 35184372088832 -562949953421312 35184372088832 0 z
d2outline 0 273
end
case centered-vertical-step-alternate
d2path 0 alt m -824633720832 0 -1374389534720 549755813888 -274877906944 -549755813888 z m -824633720832 -2199023255552 1374389534720 0 -824633720832 0 z m -824633720832 0 -824633720832 2199023255552 824633720832 -1649267441664 z m -1374389534720 1649267441664 -3023656976384 0 -824633720832 0 z
d2outline 0 273
end
case centered-vertical-step-reversed
d2path 0 alt m -824633720832 0 -1374389534720 549755813888 -274877906944 -549755813888 z m -824633720832 0 1374389534720 0 -824633720832 -2199023255552 z m -824633720832 0 -824633720832 2199023255552 824633720832 -1649267441664 z m -1374389534720 1649267441664 -3023656976384 0 -824633720832 0 z
d2outline 0 273
end
case centered-vertical-step-winding
d2path 0 wind m -3298534883328 0 -5497558138880 2199023255552 -1099511627776 -2199023255552 z m -3298534883328 -8796093022208 5497558138880 0 -3298534883328 0 z m -3298534883328 0 -3298534883328 8796093022208 3298534883328 -6597069766656 z m -5497558138880 6597069766656 -12094627905536 0 -3298534883328 0 z
d2outline 0 273
end");
    writeln!(s, "case centered-vertical-boundaries-uncut
d2path 0 alt m 0 962072674304 549755813888 1511828488192 -549755813888 412316860416 z m -2199023255552 962072674304 0 -1236950581248 0 962072674304 z m 0 962072674304 2199023255552 962072674304 -1649267441664 -687194767360 z m 1649267441664 1511828488192 0 3161095929856 0 962072674304 z
d2outline 0 273
end
case centered-vertical-boundaries-scaled
d2path 0 alt m 0 246290604621824 140737488355328 387028092977152 -140737488355328 105553116266496 z m -562949953421312 246290604621824 0 -316659348799488 0 246290604621824 z m 0 246290604621824 562949953421312 246290604621824 -422212465065984 -175921860444160 z m 422212465065984 387028092977152 0 809240558043136 0 246290604621824 z
d2outline 0 273
end
case centered-vertical-boundaries-recut-near-end
d2path 0 alt m -962072674304 0 -2061584302080 549755813888 137438953472 -549755813888 z m -962072674304 -2199023255552 3435973836800 0 -962072674304 0 z m -962072674304 0 -962072674304 2199023255552 2336462209024 -1649267441664 z m -2061584302080 1649267441664 -5360119185408 0 -962072674304 0 z
d2outline 0 273
end
case centered-vertical-boundaries-reversed-winding
d2path 0 wind m 137438953472 -549755813888 -2061584302080 549755813888 -962072674304 0 z m -962072674304 0 3435973836800 0 -962072674304 -2199023255552 z m -962072674304 0 -962072674304 2199023255552 2336462209024 -1649267441664 z m -2061584302080 1649267441664 -5360119185408 0 -962072674304 0 z
d2outline 0 273
end
case centered-vertical-boundaries-two-contours
d2path 0 alt m 0 -8589934592 0 17179869184 34359738368 17179869184 34359738368 -8589934592 z m -12884901888 -21474836480 42949672960 4294967296 17179869184 17179869184 z
d2outline 0 273
end
case centered-vertical-boundaries-recut-near-start
d2path 0 alt m -4398046511104 -6597069766656 -4398046511104 0 10995116277760 0 10995116277760 -6597069766656 z m -10995116277760 -6597069766656 19791209299968 2199023255552 0 4398046511104 z
d2outline 0 273
end");
    for (name, commands) in [
        ("right-vertical-mirrored", "d2path 0 alt m 0 -246290604621824 140737488355328 -387028092977152 -140737488355328 -105553116266496 z m -562949953421312 -246290604621824 0 316659348799488 0 -246290604621824 z m 0 -246290604621824 562949953421312 -246290604621824 -422212465065984 175921860444160 z m 422212465065984 -387028092977152 0 -809240558043136 0 -246290604621824 z\nd2outline 0 273"),
        ("right-vertical-winding", "d2path 0 wind m 0 -246290604621824 140737488355328 -387028092977152 -140737488355328 -105553116266496 z m -562949953421312 -246290604621824 0 316659348799488 0 -246290604621824 z m 0 -246290604621824 562949953421312 -246290604621824 -422212465065984 175921860444160 z m 422212465065984 -387028092977152 0 -809240558043136 0 -246290604621824 z\nd2outline 0 273"),
        ("vertical-first-row-recut", "d2path 0 alt m 0 492581209243648 140737488355328 633318697598976 -140737488355328 351843720888320 z m -562949953421312 492581209243648 0 -70368744177664 0 492581209243648 z m 0 492581209243648 562949953421312 492581209243648 -422212465065984 70368744177664 z m 422212465065984 633318697598976 0 1055531162664960 0 492581209243648 z\nd2outline 0 273"),
        ("horizontal-double-recut", "d2path 0 alt m -246290604621824 0 -527765581332480 140737488355328 35184372088832 -140737488355328 z m -246290604621824 -562949953421312 879609302220800 0 -246290604621824 0 z m -246290604621824 0 -246290604621824 562949953421312 598134325510144 -422212465065984 z m -527765581332480 422212465065984 -1372190511464448 0 -246290604621824 0 z\nd2outline 0 273"),
        ("cross-axis-control", "d2path 0 alt m -8589934592 12884901888 0 12884901888 0 55834574848 -8589934592 55834574848 z m -12884901888 8589934592 -12884901888 60129542144 4294967296 0 z\nd2outline 0 273"),
        ("reversed-contours", "d2path 0 alt m 0 0 0 -137438953472 103079215104 -34359738368 z m 137438953472 0 -103079215104 103079215104 0 0 z m -137438953472 0 0 0 0 128849018880 z m -34359738368 34359738368 0 0 34359738368 -34359738368 z\nd2outline 0 273"),
        ("mixed-axis-contours", "d2path 0 wind m -377957122048 137438953472 -240518168576 0 -103079215104 -137438953472 z m 309237645312 0 -240518168576 -549755813888 -240518168576 0 z m -240518168576 549755813888 -240518168576 0 171798691840 -412316860416 z m -377957122048 412316860416 -240518168576 0 -790273982464 0 z\nd2outline 0 273"),
        ("shared-start-row-control", "d2path 0 alt m 0.0 33554432.0 536870912.0 33554432.0 134217728.0 436207616.0 z m 0.0 33554432.0 536870912.0 33554432.0 268435456.0 838860800.0 z m 0.0 33554432.0 536870912.0 33554432.0 -134217728.0 -369098752.0 z m 0.0 33554432.0 0.0 -503316480.0 536870912.0 33554432.0 z\nd2outline 0 273"),
    ] {
        writeln!(s, "case outline-axis-endpoint-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("left-boundary", "d2path 0 alt m 60129542144 17179869184 60129542144 60129542144 0 60129542144 0 17179869184 z m -42949672960 68719476736 77309411328 25769803776 -51539607552 0 z\nd2outline 0 273"),
        ("winding-fill", "d2path 0 wind m -8796093022208 15393162788864 13194139533312 -19791209299968 -24189255811072 4398046511104 z m 10995116277760 -13194139533312 10995116277760 6597069766656 0 6597069766656 0 -13194139533312 z\nd2outline 0 273"),
        ("right-boundary", "d2path 0 alt m 0 21990232555520 21990232555520 21990232555520 21990232555520 0 0 0 z m 17592186044416 -8796093022208 -10995116277760 35184372088832 19791209299968 35184372088832 z\nd2outline 0 273"),
        ("crossed-rectangle", "d2path 0 alt m 0 68719476736 0 481036337152 412316860416 481036337152 412316860416 68719476736 z m -343597383680 -206158430208 893353197568 -137438953472 -412316860416 618475290624 z\nd2outline 0 273"),
        ("fresh-alternate", "d2path 0 alt m 0 10995116277760 13194139533312 10995116277760 13194139533312 28587302322176 0 28587302322176 z m -6597069766656 -8796093022208 39582418599936 54975581388800 -28587302322176 43980465111040 30786325577728 -17592186044416 z\nd2outline 0 273"),
        ("fresh-winding", "d2path 0 wind m 0 -309237645312 343597383680 -309237645312 343597383680 -34359738368 0 -34359738368 z m -515396075520 515396075520 68719476736 -274877906944 -721554505728 -618475290624 z\nd2outline 0 273"),
        ("third-contour-keeps-axis", "d2path 0 alt m 0 57174604644352 13194139533312 57174604644352 13194139533312 17592186044416 0 17592186044416 z m -24189255811072 17592186044416 32985348833280 57174604644352 -41781441855488 37383395344384 z m -19791209299968 54975581388800 21990232555520 -24189255811072 -13194139533312 92358976733184 z\nd2outline 0 273"),
    ] {
        writeln!(s, "case outline-slope-endpoint-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("alternate-shared-vertex", "d2path 0 alt m -120259084288 -257698037760 -188978561024 -120259084288 -51539607552 -395136991232 z m -120259084288 -807453851648 154618822656 -257698037760 -120259084288 -257698037760 z m -120259084288 -257698037760 -120259084288 292057776128 85899345920 -670014898176 z m -188978561024 154618822656 -395136991232 -257698037760 -120259084288 -257698037760 z\nd2outline 0 273"),
        ("winding-shared-vertex", "d2path 0 wind m -120259084288 -257698037760 -188978561024 -120259084288 -51539607552 -395136991232 z m -120259084288 -807453851648 154618822656 -257698037760 -120259084288 -257698037760 z m -120259084288 -257698037760 -120259084288 292057776128 85899345920 -670014898176 z m -188978561024 154618822656 -395136991232 -257698037760 -120259084288 -257698037760 z\nd2outline 0 273"),
        ("three-contours", "d2path 0 alt m 206158430208 206158430208 -68719476736 481036337152 -343597383680 755914244096 z m -68719476736 481036337152 -893353197568 755914244096 -137438953472 1511828488192 z m 755914244096 -343597383680 -68719476736 481036337152 -1168231104512 481036337152 z\nd2outline 0 273"),
        ("transposed", "d2path 0 wind m 163208757248 -8589934592 -317827579904 94489280512 -111669149696 -8589934592 z m -111669149696 -146028888064 94489280512 -42949672960 -111669149696 -8589934592 z m -111669149696 128849018880 -111669149696 -8589934592 -386547056640 -8589934592 z m -42949672960 -42949672960 -111669149696 -8589934592 -180388626432 25769803776 z\nd2outline 0 273"),
        ("reflected", "d2path 0 alt m 25769803776 -180388626432 -8589934592 -111669149696 -42949672960 -42949672960 z m 94489280512 -317827579904 -8589934592 163208757248 -8589934592 -111669149696 z m -42949672960 94489280512 -146028888064 -111669149696 -8589934592 -111669149696 z m 128849018880 -111669149696 -8589934592 -386547056640 -8589934592 -111669149696 z\nd2outline 0 273"),
    ] {
        writeln!(s, "case outline-exact-turn-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("winding", "d2path 0 wind m 1055531162664960 703687441776640 70368744177664 1477743627730944 0 422212465065984 z m -844424930131968 -422212465065984 1125899906842624 422212465065984 0 422212465065984 z m 0 -703687441776640 -1125899906842624 422212465065984 0 422212465065984 z m 0 422212465065984 -281474976710656 140737488355328 492581209243648 774056185954304 z\nd2outline 0 273"),
        ("alternate", "d2path 0 alt m 0 206158430208 257698037760 274877906944 17179869184 463856467968 z m 0 206158430208 -206158430208 0 274877906944 206158430208 z m 0 -68719476736 -274877906944 206158430208 0 206158430208 z m 0 206158430208 -68719476736 137438953472 120259084288 292057776128 z\nd2outline 0 273"),
        ("three-contours", "d2path 0 alt m 0 3298534883328 -14293651161088 -8796093022208 18691697672192 3298534883328 z m 0 -13194139533312 -16492674416640 3298534883328 0 3298534883328 z m 7696581394432 8796093022208 0 3298534883328 -2199023255552 -1099511627776 z\nd2outline 0 273"),
        ("rotated-figures", "d2path 0 wind m -824633720832 -137438953472 1099511627776 687194767360 0 687194767360 z m -1099511627776 687194767360 0 687194767360 0 -412316860416 z m -274877906944 412316860416 481036337152 1030792151040 0 687194767360 z m 68719476736 1717986918400 0 687194767360 1030792151040 962072674304 z\nd2outline 0 273"),
        ("closes-on-axis", "d2path 0 alt m 0 962072674304 2061584302080 1511828488192 137438953472 3023656976384 z m 0 962072674304 -1649267441664 -687194767360 2199023255552 962072674304 z m 0 962072674304 0 -1236950581248 -2199023255552 962072674304 z m 962072674304 1649267441664 0 962072674304 -549755813888 412316860416 z\nd2outline 0 273"),
    ] {
        writeln!(s, "case outline-shared-start-closure-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("original-slope", "d2path 0 alt m -3377699720527872 6755399441055744 0 6755399441055744 0 4503599627370496 -3377699720527872 4503599627370496 z m -5066549580791808 4503599627370496 3377699720527872 6755399441055744 -6192449487634432 6192449487634432 z m -10133099161583616 3940649673949184 0 0 -3940649673949184 9007199254740992 z\nd2outline 0 273"),
        ("mirrored-slope", "d2path 0 alt m -7516192768 0 0 0 0 -7516192768 -7516192768 -7516192768 z m -37580963840 -4294967296 15032385536 0 -16106127360 -7516192768 z m -10737418240 -13958643712 7516192768 -21474836480 -15032385536 6442450944 z\nd2outline 0 273"),
        ("independent-pair", "d2path 0 alt m 481036337152 -274877906944 -343597383680 -1030792151040 -515396075520 -1030792151040 z m 0 -1030792151040 515396075520 -1030792151040 515396075520 -274877906944 0 -274877906944 z\nd2outline 0 273"),
        ("below-origin-control", "d2path 0 alt m -3940649673949184 7881299347898368 0 7881299347898368 0 1125899906842624 -3940649673949184 1125899906842624 z m -13510798882111488 1125899906842624 10696049115004928 7881299347898368 -19140298416324608 3940649673949184 z m -11821949021847552 2814749767106560 1125899906842624 -562949953421312 -3377699720527872 19703248369745920 z\nd2outline 0 273"),
        ("below-origin-four-figures", "d2path 0 alt m 0 274877906944 -755914244096 -687194767360 962072674304 274877906944 z m 0 -687194767360 -1099511627776 274877906944 0 274877906944 z m 0 274877906944 1030792151040 549755813888 0 1374389534720 z m -274877906944 137438953472 618475290624 549755813888 0 274877906944 z\nd2outline 0 273"),
    ] {
        writeln!(s, "case outline-paired-rows-closure-{name}
{commands}
end");
    }
    s
}

fn centered_outline_recut_column_cases(s: &mut String) {
    let contours = [
        [(-7_i64, 1_i64), (-11, 5), (-3, -3)],
        [(-7, -15), (9, 1), (-7, 1)],
        [(-7, 1), (-7, 17), (5, -11)],
        [(-11, 13), (-23, 1), (-7, 1)],
    ];
    for (name, fill, scale, (dx, dy), reverse_first) in [
        ("alternate", "alt", 1_i64 << 36, (0, 0), false),
        ("winding", "wind", 1_i64 << 36, (0, 0), false),
        ("reversed", "alt", 1_i64 << 36, (0, 0), true),
        ("translated", "alt", 1_i64 << 36, (-9, -9), false),
        ("horizontal-control", "alt", 1_i64 << 35, (0, 0), false),
    ] {
        write!(s, "case centered-recut-column-{name}\nd2path 0 {fill}");
        for (index, mut points) in contours.into_iter().enumerate() {
            if reverse_first && index == 0 {
                points.reverse();
            }
            write!(s, " m");
            for (x, y) in points {
                write!(s, " {} {}", x.wrapping_add(dx).wrapping_mul(scale), y.wrapping_add(dy).wrapping_mul(scale));
            }
            write!(s, " z");
        }
        writeln!(s, "\nd2outline 0 273\nend");
    }
}

pub fn d2dgradientmap() -> String {
    let mut s = String::from("# kikizake suite d2dgradientmap: small and nonfinite mappings and transformed radial foci.
");
    for (i, (mode, coords)) in [
        ("lin", "0 0 1e-30 0"), ("lin", "0 0 0 1e-30"), ("lin", "0 0 1e-21 1e-21"),
        ("lin", "0 0 0.001 0"), ("lin", "0 0 1 0"), ("lin", "0 0 0 0"),
        ("rad", "0 0 0 0 1e-30 1e-30"), ("rad", "2 2 0 0 1e-30 2"),
        ("rad", "2 2 0 0 2 1e-30"), ("rad", "2 2 0 0 2 0"),
        ("rad", "0 0 1e-21 0 1e-21 1e-21"), ("rad", "2 2 0 0 1e-6 0.2"),
    ].iter().enumerate() {
        for ext in ["clamp", "wrap", "mirror"] {
            for (name, transform) in [("identity", ""), ("translated", "d2xform 1 0 0 1 1 1
")] {
                writeln!(s, "case gradmap-{i}-{ext}-{name}
d2target 4 4
d2clear 39 70 111 255
{transform}d2grad 0 0 4 4 {mode} 22 {ext} {coords} 3 0 255 0 0 255 0.25 0 255 0 255 1 0 0 255 255
d2read
end");
            }
        }
    }
    for (i, (a, b)) in [
        ("-1", "-0.5"), ("0", "0.25"), ("0", "0.5"), ("0", "0.75"), ("0.25", "0.75"),
        ("0.50", "0.75"), ("0.50", "0.875"), ("0.5625", "0.8125"), ("0.75", "1.25"),
        ("0.75", "0.25"), ("0.75", "0.5"), ("0.625", "0.375"), ("0.4375", "0.9375"),
        ("0.125", "0.625"), ("0.125", "0.875"), ("0.49", "0.51"), ("0.4999", "0.5001"),
    ].iter().enumerate() {
        writeln!(s, "case slide-{i}
d2target 4 1
d2grad 0 0 4 1 lin 22 clamp {a} 0 {b} 0 2 0 255 0 0 255 1 0 0 255 255
d2read
end");
    }
    for (name, matrix) in [
        ("turn", "0 1 -1 0 7 0"),
        ("skew", "1 0.25 -0.4 1 1 1"),
        ("reflect", "-1 0 0 1 8 0"),
        ("scale", "1.25 0 0 0.75 -1 2"),
    ] {
        for ext in ["clamp", "wrap", "mirror"] {
            for (focus, offset) in [("inside", "0.5 -0.75"), ("outside", "5.125 1.25")] {
                writeln!(s, "case radial-focus-{name}-{ext}-{focus}
d2target 8 8
d2clear 19 55 87 201
d2xform {matrix}
d2grad -64 -64 64 64 rad 22 {ext} 3 3 {offset} 5 2 3 0 191 21 71 255 0.375 34 221 12 141 1 96 52 228 212
d2read
end");
            }
        }
    }
    for (brush, params) in [("lin", &["0", "1", "4", "1"][..]), ("rad", &["2", "2", "0.5", "0.25", "3", "1.5"][..])] {
        for i in 0..params.len() {
            for (nonfinite, bits) in [("nan", "0x7fc00000"), ("posinf", "0x7f800000"), ("neginf", "0xff800000")] {
                let mut coords = params.to_vec();
                if let Some(value) = coords.get_mut(i) {
                    *value = bits;
                }
                let coords = coords.join(" ");
                for ext in ["clamp", "wrap", "mirror"] {
                    writeln!(s, "case nonfinite-{brush}-{i}-{nonfinite}-{ext}
d2target 4 4
d2clear 19 55 87 201
d2grad 0 0 4 4 {brush} 22 {ext} {coords} 3 0 191 21 71 255 0.375 34 221 12 141 1 96 52 228 212
d2read
end");
                }
            }
        }
    }
    for (brush, coords) in [("lin", "0 1 4 0x7fc00000"), ("rad", "2 2 0.5 0.25 3 0xff800000")] {
        for ext in ["clamp", "wrap", "mirror"] {
            writeln!(s, "case nonfinite-{brush}-linear-gamma-{ext}
d2target 4 4
d2clear 60 80 100 120
d2xform 1 0.25 -0.25 1 1 0
d2grad -8 -8 8 8 {brush} 10 {ext} {coords} 2 0 17 181 225 200 1 255 43 121 100
d2read
end");
        }
    }
    for (brush, coords) in [("lin", "0 0 6 0"), ("rad", "2 2 0.5 0.25 3 1.5")] {
        for gamma in ["22", "10"] {
            for i in 0..3 {
                for (name, bits) in [("nan", "0x7fc00000"), ("neg-nan", "0xffc00000"), ("inf", "0x7f800000"), ("neg-inf", "0xff800000")] {
                    let pos = |index, value| if index == i { bits } else { value };
                    let (a, b, c) = (pos(0, "0"), pos(1, "0.375"), pos(2, "1"));
                    for ext in ["clamp", "wrap", "mirror"] {
                        writeln!(s, "case nonfinite-stop-{brush}-{gamma}-{i}-{name}-{ext}
d2target 8 4
d2clear 19 55 87 201
d2grad 0 0 8 4 {brush} {gamma} {ext} {coords} 3 {a} 191 21 71 255 {b} 34 221 12 141 {c} 96 52 228 212
d2read
end");
                    }
                }
            }
        }
    }
    for index in 0..6 {
        for (name, bits) in [("nan", "0x7fc00000"), ("inf", "0x7f800000"), ("neg-inf", "0xff800000")] {
            let mut m = ["1", "0", "0", "1", "0", "0"];
            if let Some(v) = m.get_mut(index) {
                *v = bits;
            }
            let m = m.join(" ");
            for (paint, draw) in [
                ("solid", "d2fill -2 -2 4 4 130 150 170 255"),
                ("lin", "d2grad -2 -2 4 4 lin 22 clamp 0 0 6 0 2 0 191 21 71 255 1 96 52 228 212"),
                ("rad", "d2grad -2 -2 4 4 rad 22 clamp 2 2 0.5 0.25 3 1.5 2 0 191 21 71 255 1 96 52 228 212"),
            ] {
                for aa in ["aliased", "per"] {
                    writeln!(s, "case nonfinite-target-{index}-{name}-{paint}-{aa}
d2target 4 4
d2clear 19 55 87 201
d2aa {aa}
d2xform {m}
{draw}
d2read
d2xform 1 0 0 1 0 0
d2fill 0 0 2 2 200 20 130 255
d2read
end");
                }
            }
        }
    }
    let identity = "1 0 0 1 0 0";
    for ext in ["clamp", "wrap", "mirror"] {
        for (name, opacity, brush, world) in [
            ("transparent", "0", identity, identity),
            ("eighth", "0.125", identity, identity),
            ("below-zero", "-0.25", identity, identity),
            ("above-one", "1.25", identity, identity),
            ("nan-opacity", "0x7fc00000", identity, identity),
            ("inf-opacity", "0x7f800000", identity, identity),
            ("neg-inf-opacity", "0xff800000", identity, identity),
            ("turn", "1", "0 1 -1 0 7 0", identity),
            ("skew", "0.5", "1 0.25 -0.4 1 1 1", "1.125 0.125 0.25 1 -1 0.5"),
            ("reflect", "0.7", "-1 0 0 1 7 0", "1.2 -0.125 0.1 1 0.25 0.5"),
            ("collapsed", "0.5", "1 0 0 0 0 1", identity),
            ("nan-matrix", "0.5", "0x7fc00000 0 0 1 0 0", identity),
            ("inf-translation", "1", "1 0 0 1 0x7f800000 0", identity),
        ] {
            writeln!(s, "case radial-brush-{ext}-{name}
d2target 8 8
d2clear 19 55 87 201
d2xform {world}
d2grad 1 1 7 7 rad 22 {ext} 3 3 0.5 -0.75 5 2 3 0 191 21 71 255 0.375 34 221 12 141 1 96 52 228 212 {opacity} {brush}
d2read
end");
        }
        writeln!(s, "case radial-brush-{ext}-zero-radius
d2target 8 8
d2grad 1 1 7 7 rad 10 {ext} 3 3 0 0 0 2 3 0 191 21 71 255 0.375 34 221 12 141 1 96 52 228 212 0.61 {identity}
d2read
end");
    }
    for (ext, gamma, coords, stops, opacity) in [
        ("clamp", 10, "4 2 2.125 2.875 4.25 1.125", "4 0 81 90 51 107 0.25 90 220 167 192 0.5 91 207 190 223 1 192 71 13 64", "0.61"),
        ("wrap", 10, "3.25 4.5 1.125 -0.375 3.25 2.75", "3 0 90 15 240 0 0.5 100 63 80 165 1 220 101 81 188", "0.61"),
        ("mirror", 10, "3.25 4.5 1.125 -0.375 3.25 2.75", "3 0 90 15 240 0 0.5 100 63 80 165 1 220 101 81 188", "0.33"),
    ] {
        let clear = if ext == "mirror" { "0 0 0 0" } else { "19 55 87 201" };
        writeln!(s, "case radial-brush-{ext}-opacity-rounding
d2target 8 8
d2clear {clear}
d2grad -64 -64 64 64 rad {gamma} {ext} {coords} {stops} {opacity} {identity}
d2read
end");
    }
    for (name, gamma, center, focus, radii, opacity, brush, world) in [
        ("zero-x", 22, "3 3", "1.125 -0.375", "0 -4", "0.61", "1 0.25 -0.4 1 1 1", identity),
        ("zero-y", 10, "3 3", "1.125 -0.375", "-4 -0", "0.61", "0 1 -1 0 7 0", identity),
        ("subpixel", 22, "3 3", "0 0", "-0.99999994 0.99999994", "1", identity, identity),
        ("unit", 22, "3 3", "0 0", "1 -1", "1", identity, identity),
        ("signed", 22, "3 3", "0.625 -0.375", "-3 2", "1", identity, "1 0.125 -0.25 1 0.5 -0.25"),
        ("collapsed-center", 10, "268435456 -268435456", "1.125 -0.375", "-3 4",
            "0.31", "1 0 0 1 -268435456 268435456", identity),
        ("collapsed-brush", 22, "3 3", "1.125 -0.375", "-8 4", "0.31", "1 0 1 0 1 1", identity),
        ("collapsed-world", 22, "3 3", "0.5 0.75", "-4 4", "1", "1 0.5 0 1 0 0", "1 2 2 4 1 1"),
        ("overflow-x", 22, "3 3", "1.125 -0.375", "-3e38 4", "1", "2 2 -1 1 0 0", identity),
        ("overflow-y", 10, "3 3", "0.5 0.75", "4 -3e38", "0.61", "2 2 -3 1 0 0", identity),
        ("overflow-center", 22, "3e38 -3e38", "0 0", "4 -3e38", "1", "4 0 0 3 0 0", identity),
        ("overflow-focus", 22, "3 3", "3e38 0", "3 2", "0.61", "2 0 0 1 0 0", identity),
    ] {
        for ext in ["clamp", "wrap", "mirror"] {
            writeln!(s, "case radial-radius-{name}-{ext}
d2target 8 8
d2clear 19 55 87 201
d2xform {world}
d2grad -64 -64 64 64 rad {gamma} {ext} {center} {focus} {radii} 3 0 219 10 71 150 0.43 24 191 121 186 1 88 83 252 239 {opacity} {brush}
d2xform {identity}
d2fill 6 6 8 8 23 177 81 255
d2read
end");
        }
    }
    writeln!(s, "case radial-brush-wrap-texel-boundary
d2target 8 8
d2xform 0 1 -1 0 7 0
d2grad -64 -64 64 64 rad 22 wrap 3 3 0 0 4 2 3 0 219 10 71 150 0.43 24 191 121 186 1 88 83 252 239 0.625 1 0.25 -0.4 1 1 1
d2read
end");
    let stops = "4 0 90 15 240 0 0.125 100 63 80 165 0.625 220 101 81 188 1 222 190 12 249";
    for (focus_name, focus) in [("center", "0 0"), ("inside", "0.3125 -0.34"), ("outside", "-3.515625 1.375")] {
        for ext in ["clamp", "wrap", "mirror"] {
            for (axis, x, y) in [
                ("identity", 0, 0),
                ("shift-x", 1024_i32, 0_i32),
                ("shift-y", 0, 1024),
                ("shift-xy", 65536, 65536),
                ("large-x", 16777216, 0),
                ("large-neg-y", 0, -16777216),
            ] {
                writeln!(s, "case radial-focus-factor-{focus_name}-{ext}-{axis}
d2target 8 8
d2clear 19 55 87 201
d2xform 1 0 0 1 {} {}
d2grad {} {} {} {} rad 10 {ext} 2.625 3.375 {focus} 3.25 1.625 {stops} 0.91 1 0 0 1 {x} {y}
d2read
end", x.saturating_neg(), y.saturating_neg(),
                    x.saturating_sub(64), y.saturating_sub(64), x.saturating_add(64), y.saturating_add(64));
            }
        }
    }
    for (name, gamma, coords, opacity, brush, world) in [
        ("shear", 22, "-9.5 0.5 -2.3125 6.84375 10.875 -5.625", "0.91", "0 1 -1 -0.5 7 3.5", "1 -0.5 0 1 0 0"),
        ("rotate", 10, "-1 -5.5 2.28125 0.28125 -10.625 -0.5625", "1", "0 1 -1 0 6.875 0.75", "1 0 0 1 0.125 -0.75"),
    ] {
        writeln!(s, "case radial-focus-factor-{name}
d2target 8 8
d2clear 19 55 87 201
d2xform {world}
d2grad -64 -64 64 64 rad {gamma} wrap {coords} {stops} {opacity} {brush}
d2read
end");
    }
    for (name, clear, opacity) in [
        ("opaque", "19 55 87 201", "1"),
        ("over", "19 55 87 201", "0.91"),
        ("clear", "0 0 0 0", "0.91"),
        ("half-byte", "0 0 0 0", "0.4033333361149"),
    ] {
        writeln!(s, "case radial-brush-normalized-opacity-{name}
d2target 8 8
d2clear {clear}
d2xform 1 0.25 -0.375 1 0.125 -0.75
d2grad -64 -64 64 64 rad 10 mirror 6.5 -9.5 0 0 2.625 4.4375 4 0 90 15 240 0 0.125 100 63 80 165 0.625 220 101 81 188 1 222 190 12 249 {opacity} {identity}
d2read
end");
    }
    writeln!(s, "case radial-brush-normalized-opacity-focal
d2target 8 8
d2clear 0 0 0 0
d2grad -64 -64 64 64 rad 22 wrap -9.5 0.5 -2.3125 6.84375 10.875 -5.625 4 0 90 15 240 0 0.125 100 63 80 165 0.625 220 101 81 188 1 222 190 12 249 0.4316037595272 0 1 -1 0 7 0
d2read
end");
    let skew = "1 0.1875 -0.3125 1 0 0";
    for (name, radius, sign, cy, brush) in [
        ("positive-axis", 2.0_f32, 1.0, 0.5, identity),
        ("negative-skew", 2.0, -1.0, 0.5, skew),
        ("negative-axis", 3.25, -1.0, 0.5, identity),
        ("positive-wide", 7.75, 1.0, 0.5, identity),
        ("positive-off-axis", 7.75, 1.0, 3.125, identity),
        ("negative-wide", 7.75, -1.0, 0.5, identity),
        ("negative-off-axis", 7.75, -1.0, 3.125, identity),
        ("negative-wide-skew", 16.125, -1.0, 0.5, skew),
    ] {
        let cx = 0.5 - sign * (radius + 0.8125);
        let ry = 1.625 + radius / 2.0;
        for (side, ulps) in [
            ("inside-16", -16), ("inside-2", -2), ("inside-1", -1), ("edge", 0),
            ("outside-1", 1), ("outside-2", 2), ("outside-16", 16),
        ] {
            let ox = sign * f32::from_bits(radius.to_bits().wrapping_add_signed(ulps));
            for ext in ["clamp", "wrap", "mirror"] {
                writeln!(s, "case radial-tangent-{name}-{ext}-{side}
d2target 8 8
d2clear 19 55 87 201
d2grad -64 -64 64 64 rad 10 {ext} {cx} {cy} {ox} 0 {radius} {ry} {stops} 1 {brush}
d2read
end");
            }
        }
    }
    let radius = 2.0_f32;
    for (side, ulps) in [("inside-1", -1), ("edge", 0), ("outside-1", 1)] {
        for (direction, sign, pixel_x) in [("right", 1.0, 3.5), ("left", -1.0, 0.5)] {
            let ox = sign * f32::from_bits(radius.to_bits().wrapping_add_signed(ulps));
            for (x, dx) in [0.25, 0.375, 0.5, 0.625].into_iter().enumerate() {
                let cx = pixel_x - sign * (radius + dx);
                for (y, dy) in [0.0, 0.25, 0.5, 0.75].into_iter().enumerate() {
                    let cy = 0.5 - dy;
                    for ext in ["wrap", "mirror"] {
                        writeln!(s, "case radial-focal-reflection-{ext}-{side}-{direction}-{x}-{y}
d2target 4 4
d2clear 17 55 97 255
d2grad -4 -4 5 5 rad 10 {ext} {cx} {cy} {ox} 0 {radius} {radius} 3 0 0 0 255 255 0.5 0 0 255 255 1 255 0 0 255
d2read
end");
                    }
                }
            }
        }
    }
    let (large, below, at, wide) = (binary_magnitude(110), binary_magnitude(118), binary_magnitude(119), binary_magnitude(120));
    let shear = "1 0.375 0.5 1 0 0";
    // Keep the focus at the center of pixel (2, 2), then move it horizontally.
    for ext in ["clamp", "wrap", "mirror"] {
        let (rim_x, rim_y, rim_ox, rim_oy) = if ext == "clamp" {
            (f32::from_bits(0x3fa6_6666), f32::from_bits(0x3f66_6666), 1.2, 1.6)
        } else {
            (0.5, 2.5, 2.0, 0.0)
        };
        for (name, cx, cy, ox, oy) in [
            ("inside", 1.0, 2.5, 1.5, 0.0),
            ("rim", rim_x, rim_y, rim_ox, rim_oy),
            ("outside-left", 5.0, 2.5, -2.5, 0.0),
            ("outside-up", 2.5, 5.0, 0.0, -2.5),
            ("outside-diagonal", 1.0, 0.5, 1.5, 2.0),
            ("outside-diagonal-reverse", 4.0, 4.5, -1.5, -2.0),
        ] {
            let (cy, ox, oy): (f32, f32, f32) = (cy, ox, oy);
            let step = f32::from_bits(0x3580_0000);
            for (phase, shift) in [("center", 0.0), ("plus", step), ("minus", -step)] {
                let cx = (cx + shift).to_bits();
                let (cy, ox, oy) = (cy.to_bits(), ox.to_bits(), oy.to_bits());
                writeln!(s, "case radial-focus-pixel-{ext}-{name}-{phase}
d2target 5 5
d2clear 0 0 0 0
d2grad -64 -64 64 64 rad 22 {ext} {cx:#010x} {cy:#010x} {ox:#010x} {oy:#010x} 2 2 2 0 7 49 231 255 1 251 83 29 255 1 1 0 0 1 0 0
d2read
end");
            }
        }
    }

    for (name, center, focus, radii, brush) in [
        ("zero-radius", [0.5, 0.5], [0.0, 0.0], [0.0, 1.0], identity),
        ("infinite-determinant", [0.5, 0.5], [0.0, 0.0], [large, large], identity),
        ("shear", [0.5, 0.5], [0.0, 0.0], [large, large], shear),
        ("focus", [0.5, 0.5], [large / 2.0, large / 4.0], [large, large], shear),
        ("thin", [0.5, 0.5], [0.0, 0.0], [wide, 0.5], shear),
        ("center-below", [below, below / 2.0], [0.0, 0.0], [below, below], identity),
        ("center-at", [at, at / 2.0], [0.0, 0.0], [at, at], identity),
    ] {
        let [cx, cy] = center;
        let [ox, oy] = focus;
        let [rx, ry] = radii;
        for ext in ["clamp", "wrap", "mirror"] {
            for (alpha, opacity) in [("full", 1.0), ("partial", 0.625)] {
                writeln!(s, "case radial-inverse-overflow-{name}-{ext}-{alpha}
d2target 4 4
d2clear 17 55 97 201
d2grad -4 -4 5 5 rad 22 {ext} {cx} {cy} {ox} {oy} {rx} {ry} 3 0 101 23 45 167 0.5 134 234 83 255 1 81 115 179 233 {opacity} {brush}
d2read
end");
            }
        }
    }
    let mut infinite_map = |name: &str, ext: &str, alpha: &str, opacity: f32, coordinates: &str, brush: &str| {
        writeln!(s, "case radial-infinite-map-{name}-{ext}-{alpha}
d2target 5 5
d2clear 3 7 23 47
d2aa aliased
d2grad -1 -1 6 6 rad 22 {ext} {coordinates} 3 0 15 155 237 255 0.375 205 45 9 159 1 253 123 21 245 {opacity} {brush}
d2read
end");
    };
    for ext in ["clamp", "wrap", "mirror"] {
        for (alpha, opacity) in [("full", 1.0), ("partial", 0.625)] {
            let wide = binary_magnitude(30);
            infinite_map("first", ext, alpha, opacity, &format!("2.5 2.5 0 0 {wide} {wide}"), identity);
            for (phase, exponent) in [("finite", -118), ("overflow", -119)] {
                let scale = binary_magnitude(exponent);
                infinite_map(&format!("horizontal-{phase}"), ext, alpha, opacity,
                    &format!("0 2.5 0 0 1 {wide}"), &format!("{scale} 0 0 1 0 0"));
                infinite_map(&format!("vertical-{phase}"), ext, alpha, opacity,
                    &format!("2.5 0 0 0 {wide} 1"), &format!("1 0 0 -{scale} 0 0"));
            }
            for (phase, exponent) in [("finite", 66), ("overflow", 67)] {
                let scale = binary_magnitude(exponent);
                let skew = 1.25 * scale;
                let center = "2.75 3.25 0 0 5.5 3.125";
                infinite_map(&format!("translation-{phase}"), ext, alpha, opacity, center,
                    &format!("{scale} 0 0 {scale} 0 0"));
                infinite_map(&format!("shear-{phase}"), ext, alpha, opacity, center,
                    &format!("{scale} {skew} -{skew} {scale} 0 0"));
            }
        }
    }
    let focus_stops = "3 0 15 155 237 255 0.375 205 45 9 159 1 253 123 21 245";
    let far = binary_magnitude(127).to_bits();
    let narrow = (-binary_magnitude(125)).to_bits();
    let downscale = binary_magnitude(-124).to_bits();
    for ext in ["clamp", "wrap", "mirror"] {
        for (alpha, opacity) in [("full", 1.0), ("partial", 0.625)] {
            for (phase, steps, radius) in [("zero", 0, 0), ("finite", 2, narrow), ("tie", 1, narrow), ("overflow", 0, narrow)] {
                let offset = far.saturating_sub(steps);
                let horizontal = format!("{far:#010x} 2.5 {offset:#010x} 0.625 {radius:#010x} 4");
                let vertical = format!("2.5 {far:#010x} 0.625 {offset:#010x} 4 {radius:#010x}");
                let x_brush = format!("{downscale:#010x} 0 0 1 0 0");
                let y_brush = format!("1 0 0 {downscale:#010x} 0 0");
                for (axis, coordinates, brush) in [("x", horizontal, x_brush), ("y", vertical, y_brush)] {
                    writeln!(s, "case radial-invalid-focus-add-{axis}-{phase}-{ext}-{alpha}
d2target 5 5
d2clear 3 7 23 47
d2aa aliased
d2grad -1 -1 6 6 rad 22 {ext} {coordinates} {focus_stops} {opacity} {brush}
d2read
end");
                }
            }
            let scale = binary_magnitude(67);
            let skew = 1.25 * scale;
            let focus = binary_magnitude(63);
            for (phase, ox, oy, rx) in [
                ("zero", focus, -focus, 0.0),
                ("opposite", focus, -focus, 5.5),
                ("infinity", binary_magnitude(64), 0.0, 5.5),
            ] {
                writeln!(s, "case radial-invalid-focus-products-{phase}-{ext}-{alpha}
d2target 5 5
d2clear 3 7 23 47
d2aa aliased
d2grad -1 -1 6 6 rad 22 {ext} 0 0 {ox} {oy} {rx} 3.125 {focus_stops} {opacity} {scale} {skew} -{skew} {scale} 0 0
d2read
end");
            }
        }
    }
    for texels in [4_u16, 32, 1024] {
        for ext in ["clamp", "wrap", "mirror"] {
            let span = texels.saturating_sub(u16::from(ext == "clamp"));
            let radius = f32::from(span) * f32::from_bits(0x0020_0000); // Span times 2^-128.
            let step = binary_magnitude(-16);
            for (phase, scale) in [("zero", 0.0), ("below", 1.0 - step), ("edge", 1.0), ("above", 1.0 + step)] {
                let narrow = radius * scale;
                let small = narrow.to_bits();
                let reflected = (-narrow).to_bits();
                let brush = format!("1 0 0 {reflected:#010x} 0 0");
                let wide = f32::from(span).to_bits();
                for (axis, rx, ry, transform) in [
                    ("x-radius", small, wide, identity),
                    ("y-brush", wide, 1.0_f32.to_bits(), &brush),
                ] {
                    writeln!(s, "case radial-inverse-reciprocal-{texels}-{ext}-{axis}-{phase}
d2target 5 5
d2clear 3 7 23 47
d2aa aliased
d2grad -1 -1 6 6 rad 22 {ext} 0 0 0 0 {rx:#010x} {ry:#010x} 3 0 15 155 237 255 0.375 205 45 9 159 1 253 123 21 245 1 {transform}
d2read
end");
                }
            }
        }
    }
    for (shape, geometry) in [("rect", "d2rect 0 0.1875 0.625 4.625 4.125"), ("ellipse", "d2ell 0 3 3 2.625 2.25")] {
        for aa in ["aliased", "per"] {
            for (phase, opacity) in [("quarter", 0.25), ("three-quarters", 0.75)] {
                for (background, clear) in [("clear", "0 0 0 0"), ("color", "19 55 87 201")] {
                    for (kind, coords) in [("lin", "0.5 0.5 4 3.5"), ("rad", "3 3 0 0 3 2.25")] {
                        for (count, stops) in [("one", "1 0 227 31 67 211"), ("two", "2 0 227 31 67 211 1 227 31 67 211")] {
                            writeln!(s, "case gradient-constant-opacity-{shape}-{aa}-{phase}-{background}-{kind}-{count}
d2target 6 6
d2clear {clear}
{geometry}
d2aa {aa}
d2gradg 0 {kind} 22 clamp {coords} {stops} {opacity} {identity}
d2read
end");
                        }
                    }
                }
            }
        }
    }
    let range_stops = "4 0 19 37 237 255 0.25 233 119 13 255 0.75 13 199 23 255 1 211 17 233 255";
    for texels in [4_u16, 16, 256, 1024] {
        for ext in ["clamp", "wrap", "mirror"] {
            let span = texels.saturating_sub(u16::from(ext == "clamp"));
            if ext != "clamp" {
                writeln!(s, "case radial-sample-range-{texels}-{ext}-first
d2target 5 5
d2clear 0 0 0 0
d2aa aliased
d2grad -1 -1 6 6 rad 22 {ext} 2.5 2.5 0 0 1 {span} {range_stops} 1 {identity}
d2read
end");
            }
            // Offset the wrap ramp by two texels so the first sample after
            // conversion overflows is distinguishable from ordinary wrapping.
            let offset = if ext == "wrap" { 2.0 } else { 0.0 };
            let distance = (binary_magnitude(23) + offset) / f32::from(span);
            for (direction, sign) in [("negative", -1.0), ("positive", 1.0)] {
                let far = 2.5 + sign * distance;
                for (axis, cx, cy, rx, ry) in [
                    ("x", far, 2.5, 1, span), ("y", 2.5, far, span, 1),
                ] {
                    writeln!(s, "case radial-sample-range-{texels}-{ext}-{axis}-{direction}
d2target 5 5
d2clear 0 0 0 0
d2aa aliased
d2grad -1 -1 6 6 rad 22 {ext} {cx} {cy} 0 0 {rx} {ry} {range_stops} 1 {identity}
d2read
end");
                }
            }
        }
    }
    for ext in ["clamp", "wrap", "mirror"] {
        for (alpha, opacity) in [("full", 1.0), ("partial", 0.625)] {
            writeln!(s, "case radial-sample-range-squared-overflow-{ext}-{alpha}
d2target 6 6
d2clear 3 7 23 47
d2aa aliased
d2grad -1 -1 7 7 rad 22 {ext} 2.75 3.25 0 0 5.5 3.125 3 0 15 155 237 255 0.375 205 45 9 159 1 253 123 21 245 {opacity} 1 0 0 1e-27 0 0
d2read
end");
        }
    }
    for texels in [512_u16, 1024] {
        for ext in ["clamp", "wrap", "mirror"] {
            let span = texels.saturating_sub(u16::from(ext == "clamp"));
            let distance = binary_magnitude(23) / f32::from(span);
            for (focus, cx, cy, ox, oy, rx, ry) in [
                ("inside", 2.5 - distance, 2.5, 0.25, 0.0, 1, span),
                ("outside", 2.5, 2.5 + 3.0 * distance, 0.0, 1.125, span, 1),
            ] {
                for (alpha, opacity) in [("full", 1.0), ("partial", 0.625)] {
                    writeln!(s, "case radial-sample-range-focal-{focus}-{texels}-{ext}-{alpha}
d2target 5 5
d2clear 0 0 0 0
d2aa aliased
d2grad -1 -1 6 6 rad 22 {ext} {cx} {cy} {ox} {oy} {rx} {ry} {range_stops} {opacity} {identity}
d2read
end");
                }
            }
        }
    }
    // The four samples 1.5 pixels away on each axis straddle a texel center
    // when either component of the brush center moves eight f32 steps.
    let center = 3.0_f32;
    for (radii, rx, ry) in [("wide", 3.0, 2.25), ("tall", 2.25, 3.0)] {
        for (phase, steps) in [("before", -8), ("after", 8)] {
            let shifted = f32::from_bits(center.to_bits().wrapping_add_signed(steps));
            let shift = shifted - center;
            for (axis, cx, cy, dx, dy) in [
                ("x", shifted, center, shift, 0.0),
                ("y", center, shifted, 0.0, shift),
            ] {
                let translated = format!("1 0 0 1 {dx} {dy}");
                for (source, cx, cy, brush) in [("center", cx, cy, identity), ("brush", center, center, &translated)] {
                    writeln!(s, "case radial-center-step-{radii}-{axis}-{phase}-{source}
d2target 6 6
d2clear 0 0 0 0
d2aa aliased
d2rect 0 -1 -1 7 7
d2gradg 0 rad 22 clamp {cx} {cy} 0 0 {rx} {ry} 2 0 249 0 87 255 1 0 255 231 255 1 {brush}
d2read
end");
                }
            }
        }
    }
    // A very short axis makes a one-bit difference in the inverse slope visible.
    let inverse_stops = "5 0 20 75 205 255 0.25 255 100 30 255 0.5 0 240 50 255 0.75 240 10 180 255 1 10 10 10 255";
    for (mapping, world, center, other_center, scale, other_radius) in [
        ("horizontal", identity, 7.5, 2.5, 1.0, 3.5),
        ("vertical", identity, 7.5, 2.5, 1.0, 3.5),
        ("scaled", "2 0 0 0.5 1 -0.5", 3.25, 6.0, 2.0, 7.0),
        ("reflected", "-1 0 0 1 24 0", 16.5, 2.5, -1.0, 3.5),
        ("turn-right", "0 1 -1 0 13 0", 7.5, 2.5, 1.0, 3.5),
        ("turn-left", "0 -1 1 0 0 13", 7.5, 2.5, 1.0, 3.5),
    ] {
        for (profile, exp, sign, steps, gamma, opacity) in [
            ("offset", -14, 1.0, -3.0, 22, 1.0),
            ("signed", -15, -1.0, 0.0, 10, 0.75),
            ("narrow", -18, 1.0, 4.0, 22, 0.75),
        ] {
            let c = center + steps * binary_magnitude(-20);
            let radius = sign * binary_magnitude(exp) / scale;
            let (cx, cy, rx, ry) = if mapping == "vertical" { (other_center, c, other_radius, radius) } else { (c, other_center, radius, other_radius) };
            writeln!(s, "case radial-diagonal-inverse-{mapping}-{profile}
d2target 12 12
d2aa aliased
d2xform {world}
d2grad -100 -100 100 100 rad {gamma} clamp {cx} {cy} 0 0 {rx} {ry} {inverse_stops} {opacity} {identity}
d2read
end");
        }
    }
    let rotation = "0.75 0.5 -0.5 0.75 0 0";
    let shear = "1 0.375 0.5 1 0 0";
    let double = "2 0 0 2 0 0";
    for (name, start_centered, exponents, transforms) in [
        ("long-horizontal", true, &[62, 63, 64, 110][..],
            &[("identity", identity), ("turn", "0 1 -1 0 4 0"), ("double", double)][..]),
        ("long-diagonal", false, &[64, 65, 110][..],
            &[("identity", identity), ("rotation", rotation), ("shear", shear), ("double", double)][..]),
        ("short-diagonal", false, &[-65, -70][..],
            &[("identity", identity), ("rotation", rotation), ("shear", shear), ("double", double)][..]),
    ] {
        for &exponent in exponents {
            let magnitude = binary_magnitude(exponent);
            let (sx, sy, ey) = if start_centered { (0.5, 0.5, 0.5) } else { (-magnitude, -magnitude, magnitude) };
            for (transform, matrix) in transforms {
                for ext in ["clamp", "wrap", "mirror"] {
                    writeln!(s, "case linear-projection-range-{name}-{exponent}-{transform}-{ext}
d2target 4 4
d2clear 17 55 97 201
d2xform {matrix}
d2grad -16 -16 16 16 lin 22 {ext} {sx} {sy} {magnitude} {ey} 3 0 101 23 45 167 0.5 134 234 83 255 1 81 115 179 233
d2read
end");
                }
            }
        }
    }
    for (length, magnitude) in [("normal", 1.0_f32), ("long", f32::from_bits((127 + 65) << 23))] {
        for (shape, sx, sy, ey) in [("ray", 0.5, 0.5, 0.5), ("through", -magnitude, -magnitude, magnitude)] {
            for (transform, matrix) in [
                ("identity", identity), ("turn", "0 1 -1 0 4 0"),
                ("rotation", rotation), ("shear", shear),
            ] {
                for ext in ["clamp", "wrap", "mirror"] {
                    for (name, clear, gamma, colors) in [
                        ("opaque", "0 0 0 0", 22, "3 0 101 23 45 255 0.5 134 234 83 255 1 81 115 179 255"),
                        ("alpha", "17 55 97 201", 10, "3 0 101 23 45 167 0.5 134 234 83 255 1 81 115 179 233"),
                    ] {
                        writeln!(s, "case linear-sampler-transform-{length}-{shape}-{transform}-{ext}-{name}
d2target 4 4
d2clear {clear}
d2xform {matrix}
d2grad -16 -16 16 16 lin {gamma} {ext} {sx} {sy} {magnitude} {ey} {colors}
d2read
end");
                    }
                }
            }
        }
    }
    for exponent in [-76, -75, -25] {
        let magnitude = binary_magnitude(exponent);
        for (transform, matrix) in [
            ("identity", identity), ("translate-x", "1 0 0 1 4 0"),
            ("flip-y-offset", "-1 0 0 1 0 4"), ("turn-x-offset", "0 1 -1 0 4 0"),
        ] {
            for (direction, end) in [("positive", magnitude), ("negative", -magnitude)] {
                let start = -end;
                for ext in ["clamp", "wrap", "mirror"] {
                    writeln!(s, "case linear-collapsed-axis-{exponent}-{transform}-{direction}-{ext}
d2target 4 4
d2clear 17 55 97 201
d2xform {matrix}
d2grad -16 -16 16 16 lin 22 {ext} {start} {start} {end} {end} 3 0 101 23 45 167 0.5 134 234 83 255 1 81 115 179 233
d2read
end");
                }
            }
        }
    }
    for exponent in [125, 126, 127] {
        let radius = binary_magnitude(exponent);
        for (transform, matrix) in [
            ("identity", identity), ("double", "2 0 0 2 0 0"), ("turn", "0 2 -4 0 0 0"),
        ] {
            for (shape, sx) in [("across", -radius), ("offset", radius)] {
                for ext in ["clamp", "wrap", "mirror"] {
                    writeln!(s, "case linear-mapping-length-{exponent}-{transform}-{shape}-{ext}
d2target 4 4
d2clear 17 55 97 201
d2xform {matrix}
d2grad -16 -16 16 16 lin 22 {ext} {sx} -{radius} {radius} {radius} 3 0 101 23 45 167 0.5 134 234 83 255 1 81 115 179 233
d2read
end");
                }
            }
        }
    }
    for (name, value) in [("nan", "NaN"), ("positive-inf", "inf"), ("negative-inf", "-inf")] {
        for (side, index) in [("left", 0), ("top", 1), ("right", 2), ("bottom", 3)] {
            let mut rect = ["-1", "-1", "4", "4"];
            let Some(side_value) = rect.get_mut(index) else { continue };
            *side_value = value;
            let rect = rect.join(" ");
            for (brush, points) in [("lin", "0 0 4 2"), ("rad", "2 2 0.5 0 3 2")] {
                for aa in ["aliased", "per"] {
                    for (transform, matrix) in [("identity", identity), ("turn", "0 1 -1 0 4 0")] {
                        writeln!(s, "case gradient-nonfinite-dest-{name}-{side}-{brush}-{aa}-{transform}
d2target 4 4
d2clear 19 55 87 201
d2aa {aa}
d2xform {matrix}
d2grad {rect} {brush} 22 wrap {points} 3 0 101 23 45 167 0.5 134 234 83 255 1 81 115 179 233
d2read
d2xform 1 0 0 1 0 0
d2fill 0 0 1 1 255 64 32 255
d2read
end");
                    }
                }
            }
        }
    }
    for (brush, points) in [("lin", "0 0 4 2"), ("rad", "2 2 0.5 0 3 2")] {
        writeln!(s, "case gradient-nonfinite-dest-empty-{brush}
d2target 4 4
d2grad NaN -1 4 4 {brush} 22 wrap {points} 0
d2read
end");
    }
    let opacity = 71.5f64 / 215.0;
    writeln!(s, "case radial-brush-solid-opacity-rounding
d2target 1 1
d2grad 0 0 1 1 rad 22 clamp 0 0 0 0 0 1 1 0 215 215 215 255 {opacity} {identity}
d2read
end");
    for (shape, setup, slot) in [
        ("rect", "d2rect 0 0.625 1.25 5.375 4.875", 0),
        ("ellipse", "d2ell 0 2.75 3.125 1.875 1.625", 0),
        ("rounded", "d2rrect 0 0.75 1 5.375 5.25 1.375 0.875", 0),
        ("path", "d2path 0 alt m 0.375 4.75 1 0.625 5.375 1.25 3.75 5.5 z", 0),
        ("hole", "d2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z", 0),
        ("winding", "d2path 0 wind m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 1.5 4.25 3.875 4.5 4.25 1.75 z", 0),
        ("transformed", "d2ell 0 2.75 3.125 1.875 1.625\nd2xf 1 0 0.875 0.25 -0.125 1 0.625 -0.125", 1),
    ] {
        for (brush, args) in [
            ("linear", "lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245"),
            ("linear-wrap", "lin 10 wrap 0.375 1.25 2.75 3.5 2 0 230 15 63 153 1 19 155 239 223"),
            ("radial", "rad 22 clamp 2.25 2.625 0 0 2.75 1.875 3 0 235 37 103 219 0.375 57 187 201 255 1 5 59 17 147"),
            ("radial-brush", "rad 10 mirror 3 2.125 0.875 -0.5 2.75 1.875 2 0 11 99 220 231 1 242 178 52 159 0.625 0.875 0.25 -0.25 0.875 0.625 0.375"),
        ] {
            for aa in ["aliased", "per"] {
                for (world, transform) in [("identity", "1 0 0 1 0 0"), ("shear", "1 0.25 -0.1875 0.875 0.625 -0.125")] {
                    if matches!(shape, "hole" | "winding") && brush == "linear" && world == "identity" {
                        continue;
                    }
                    writeln!(s, "case gradient-geometry-{shape}-{brush}-{aa}-{world}
d2target 6 6
d2clear 21 61 93 201
{setup}
d2aa {aa}
d2xform {transform}
d2gradg {slot} {args}
d2read
end");
                }
            }
        }
    }
    for (name, world) in [
        ("identity", "1 0 0 1 0 0"),
        ("scale", "0.875 0 0 1.125 0.125 -0.25"),
        ("rotate", "0 1 -1 0 6 0"),
    ] {
        for (brush, args) in [
            ("translucent", "lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245"),
            ("mirror", "lin 22 mirror 1.25 0.5 3.125 5.875 2 0 7 37 239 207 1 223 15 95 177"),
        ] {
            for aa in ["aliased", "per"] {
                writeln!(s, "case gradient-geometry-holdout-rect-xf-{name}-{brush}-{aa}-tinted
d2target 6 6
d2clear 21 61 93 201
d2rect 1 0.25 0.25 5.75 5.75
d2xf 0 1 1 0 0 1 0 0
d2xform {world}
d2aa {aa}
d2gradg 0 {args}
d2read
end");
            }
        }
    }
    for (where_, bounds, points, split) in [
        ("whole", "-1 -1 7 7", "-1 -1 7 -1 7 7 -1 7", ""),
        ("inside", "1.125 0.625 4.875 5.375", "1.125 0.625 4.875 0.625 4.875 5.375 1.125 5.375", "1.125 0.625 3 0.625 4.875 0.625 4.875 5.375 1.125 5.375"),
        ("part", "-2 1.25 6.75 4.5", "-2 1.25 6.75 1.25 6.75 4.5 -2 4.5", "-2 1.25 2.375 1.25 6.75 1.25 6.75 4.5 -2 4.5"),
    ] {
        for aa in ["aliased", "per"] {
            let rect = format!("d2rect 0 {bounds}");
            let path = format!("d2path 0 alt m {points} z");
            let split = format!("d2path 0 alt m {split} z");
            let hollow = format!("{path} h 2 2 3 2 3 3 2 3 z");
            for (form, setup) in [("rect", &rect), ("path", &path), ("split", &split), ("hollow", &hollow)] {
                if where_ == "whole" && matches!(form, "split" | "hollow") {
                    continue;
                }
                writeln!(s, "case rectpath-{where_}-alt-1-{aa}-{form}
d2target 6 6
d2clear 21 61 93 201
{setup}
d2aa {aa}
d2gradg 0 lin 22 clamp .75 .25 5 4.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245
d2read
end");
            }
        }
    }
    for (name, commands) in [
        ("missing-target", "d2rect 0 1 1 4 4\nd2gradg 0 lin 22 clamp 0 0 2 2 0"),
        ("missing-geometry", "d2target 5 5\nd2gradg 7 lin 22 clamp 0 0 2 2 0\nd2read"),
        ("empty-stops", "d2target 5 5\nd2rect 0 1 1 4 4\nd2gradg 0 rad 22 clamp 2 2 0 0 1 1 0\nd2fill 1 1 4 4 23 71 137 255\nd2read"),
        ("singular-target", "d2target 5 5\nd2ell 0 2 2 2 1\nd2xform 1 0 2 0 1 1\nd2gradg 0 lin 22 clamp 0 0 2 2 1 0 23 71 137 255\nd2read"),
        ("nonfinite-path", "d2target 5 5\nd2path 0 alt m 1 1 4 1 0x7fc00000 4 1 4 z\nd2gradg 0 lin 22 clamp 0 0 2 2 1 0 23 71 137 255\nd2read"),
        ("clip", "d2target 5 5\nd2ell 0 2 2 2 1.5\nd2clip 1 1 3 4 per\nd2gradg 0 rad 22 wrap 2 2 0.5 0.25 2 1.5 2 0 23 71 137 255 1 183 63 11 255\nd2unclip\nd2read"),
    ] {
        writeln!(s, "case gradient-geometry-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("aa-geometry-56-251-solid", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z\nd2aa per\nd2fillg 0 255 255 255 251\nd2read"),
        ("aa-geometry-56-251-linear-flat", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 1 0 255 255 255 251\nd2read"),
        ("aa-geometry-56-251-linear-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 2 0 239 39 173 251 1 11 223 75 251\nd2read"),
        ("aa-geometry-56-251-radial-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z\nd2aa per\nd2gradg 0 rad 22 clamp 0 0 0 0 4 4 2 0 239 39 173 251 1 11 223 75 251\nd2read"),
        ("aa-geometry-57-214-solid", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.125 0.875 0.125 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2fillg 0 255 255 255 214\nd2read"),
        ("aa-geometry-57-214-linear-flat", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.125 0.875 0.125 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 1 0 255 255 255 214\nd2read"),
        ("aa-geometry-57-214-linear-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.125 0.875 0.125 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 2 0 239 39 173 214 1 11 223 75 214\nd2read"),
        ("aa-geometry-57-214-radial-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.125 0.875 0.125 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 rad 22 clamp 0 0 0 0 4 4 2 0 239 39 173 214 1 11 223 75 214\nd2read"),
        ("aa-geometry-60-247-solid", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.5 0.875 0.5 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2fillg 0 255 255 255 247\nd2read"),
        ("aa-geometry-60-247-linear-flat", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.5 0.875 0.5 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 1 0 255 255 255 247\nd2read"),
        ("aa-geometry-60-247-linear-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.5 0.875 0.5 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 2 0 239 39 173 247 1 11 223 75 247\nd2read"),
        ("aa-geometry-60-247-radial-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.5 0.875 0.5 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 rad 22 clamp 0 0 0 0 4 4 2 0 239 39 173 247 1 11 223 75 247\nd2read"),
        ("aa-geometry-62-239-solid", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.75 0.875 0.75 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2fillg 0 255 255 255 239\nd2read"),
        ("aa-geometry-62-239-linear-flat", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.75 0.875 0.75 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 1 0 255 255 255 239\nd2read"),
        ("aa-geometry-62-239-linear-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.75 0.875 0.75 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 2 0 239 39 173 239 1 11 223 75 239\nd2read"),
        ("aa-geometry-62-239-radial-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.75 0.875 0.75 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 rad 22 clamp 0 0 0 0 4 4 2 0 239 39 173 239 1 11 223 75 239\nd2read"),
        ("aa-geometry-63-223-solid", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.875 0.875 0.875 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2fillg 0 255 255 255 223\nd2read"),
        ("aa-geometry-63-223-linear-flat", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.875 0.875 0.875 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 1 0 255 255 255 223\nd2read"),
        ("aa-geometry-63-223-linear-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.875 0.875 0.875 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 lin 22 clamp 0 0 4 0 2 0 239 39 173 223 1 11 223 75 223\nd2read"),
        ("aa-geometry-63-223-radial-color", "d2target 1 1\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 1 0 1 0.875 0 0.875 0 0.4375 z m 0 0.875 0.875 0.875 0.875 1.0 0 1.0 0 0.9375 z\nd2aa per\nd2gradg 0 rad 22 clamp 0 0 0 0 4 4 2 0 239 39 173 223 1 11 223 75 223\nd2read"),
        ("aa-holdout-0-0.875-251-solid-clear-identity", "d2target 3 3\nd2clear 0 0 0 0\nd2xform 1 0 0 1 0 0\nd2aa per\nd2rect 0 0 0 1 0.875\nd2fill 0 0 1 0.875 255 103 43 251\nd2read"),
        ("aa-holdout-0-0.875-251-solid-geometry-color-quarter", "d2target 3 3\nd2clear 69 109 181 211\nd2xform 0 1 -1 0 3 0\nd2aa per\nd2rect 0 0 0 1 0.875\nd2fillg 0 255 103 43 251\nd2read"),
        ("aa-holdout-0-0.875-251-linear-rect-clear-quarter", "d2target 3 3\nd2clear 0 0 0 0\nd2xform 0 1 -1 0 3 0\nd2aa per\nd2rect 0 0 0 1 0.875\nd2grad 0 0 1 0.875 lin 22 clamp 0 0 4 0 1 0 255 103 43 251\nd2read"),
        ("aa-holdout-1-0.875-251-linear-geometry-color-identity", "d2target 3 3\nd2clear 69 109 181 211\nd2xform 1 0 0 1 0 0\nd2aa per\nd2rect 0 1 1 2 1.875\nd2gradg 0 lin 22 clamp 0 0 4 0 1 0 255 103 43 251\nd2read"),
        ("aa-holdout-0-0.875-251-radial-geometry-clear-identity", "d2target 3 3\nd2clear 0 0 0 0\nd2xform 1 0 0 1 0 0\nd2aa per\nd2rect 0 0 0 1 0.875\nd2gradg 0 rad 22 mirror 1 1 .25 .5 2 2 1 0 255 103 43 251\nd2read"),
        ("aa-holdout-1-0.875-251-radial-geometry-color-quarter", "d2target 3 3\nd2clear 69 109 181 211\nd2xform 0 1 -1 0 3 0\nd2aa per\nd2rect 0 1 1 2 1.875\nd2gradg 0 rad 22 mirror 1 1 .25 .5 2 2 1 0 255 103 43 251\nd2read"),
        ("aa-extended-0-0.875-251-solid-slant", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 1 .125 0 1 0 0\nd2aa per\nd2rect 0 0 0 1 0.875\nd2fill 0 0 1 0.875 255 103 43 251\nd2read"),
        ("aa-extended-0-0.875-251-radial-zero-identity", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 1 0 0 1 0 0\nd2aa per\nd2rect 0 0 0 1 0.875\nd2grad 0 0 1 0.875 rad 22 clamp 1 1 0 0 0 2 1 0 255 103 43 251\nd2read"),
        ("aa-extended-0-0.875-251-radial-short-swap", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 0 1 1 0 0 0\nd2aa per\nd2rect 0 0 0 1 0.875\nd2grad 0 0 1 0.875 rad 22 clamp 1 1 0 0 .125 .125 1 0 255 103 43 251\nd2read"),
        ("aa-extended-1-0.875-251-solid-geom-shear", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 1 0 -.125 1 .125 0\nd2aa per\nd2rect 0 1 1 2 1.875\nd2fillg 0 255 103 43 251\nd2read"),
        ("aa-extended-1-0.875-251-linear-shear", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 1 0 -.125 1 .125 0\nd2aa per\nd2rect 0 1 1 2 1.875\nd2grad 1 1 2 1.875 lin 22 clamp 0 0 4 0 1 0 255 103 43 251\nd2read"),
        ("aa-extended-1-0.875-251-radial-swap", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 0 1 1 0 0 0\nd2aa per\nd2rect 0 1 1 2 1.875\nd2grad 1 1 2 1.875 rad 22 clamp 1 1 0 0 2 2 1 0 255 103 43 251\nd2read"),
        ("aa-extended-1-0.875-251-radial-short-identity", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 1 0 0 1 0 0\nd2aa per\nd2rect 0 1 1 2 1.875\nd2grad 1 1 2 1.875 rad 22 clamp 1 1 0 0 .125 .125 1 0 255 103 43 251\nd2read"),
        ("aa-extended-1-0.875-251-radial-zero-shear", "d2target 3 3\nd2clear 21 61 93 201\nd2xform 1 0 -.125 1 .125 0\nd2aa per\nd2rect 0 1 1 2 1.875\nd2grad 1 1 2 1.875 rad 22 clamp 1 1 0 0 0 2 1 0 255 103 43 251\nd2read"),
        ("aa-geometry-ring-rotated-transparent", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z\nd2xform 0 1 -1 0 6 0\nd2aa per\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("aa-geometry-ring-rotated-tinted", "d2target 6 6\nd2clear 21 61 93 201\nd2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z\nd2xform 0 1 -1 0 6 0\nd2aa per\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245\nd2read"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    for (name, commands) in [
        ("linear-geometry-sampling-overlap-quarter-0-small", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 4.125 0 5.125 6 0 5.75 z\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-overlap-quarter-0-large", "d2target 8 8\nd2clear 0 0 0 0\nd2ell 0 2.5 2.5 4 3.5\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-overlap-quarter-1-small", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 4.125 0 5.125 6 0 5.75 z\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0.5 0.5 4.75 4.75 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-overlap-quarter-1-large", "d2target 8 8\nd2clear 0 0 0 0\nd2ell 0 2.5 2.5 4 3.5\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0.5 0.5 4.75 4.75 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-overlap-quarter-2-small", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 4.125 0 5.125 6 0 5.75 z\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0 1 4.25 5.25 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-overlap-quarter-2-large", "d2target 8 8\nd2clear 0 0 0 0\nd2ell 0 2.5 2.5 4 3.5\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0 1 4.25 5.25 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-overlap-quarter-3-small", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0 0 4.125 0 5.125 6 0 5.75 z\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0.25 0.75 4.5 5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-overlap-quarter-3-large", "d2target 8 8\nd2clear 0 0 0 0\nd2ell 0 2.5 2.5 4 3.5\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 0.25 0.75 4.5 5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-phase-030-0-0", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -2 -3 9 -3 10 10 -2 9 z\nd2aa aliased\nd2gradg 0 lin 22 clamp 0.5 0.5 4.0 4.0 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-phase-152-2-0", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -2 -3 9 -3 10 10 -2 9 z\nd2aa aliased\nd2gradg 0 lin 22 clamp 2.5 0.5 14.0 -11.0 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-phase-380-0-0", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -2 -3 9 -3 10 10 -2 9 z\nd2aa aliased\nd2gradg 0 lin 22 clamp 0.5 0.5 8.0 15.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-phase-472-2-0", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -2 -3 9 -3 10 10 -2 9 z\nd2aa aliased\nd2gradg 0 lin 22 clamp 2.5 0.5 -9.0 23.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-phase-540-0-0", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -2 -3 9 -3 10 10 -2 9 z\nd2aa aliased\nd2gradg 0 lin 22 clamp 0.5 0.5 15.5 8.0 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-phase-590-0-0", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -2 -3 9 -3 10 10 -2 9 z\nd2aa aliased\nd2gradg 0 lin 22 clamp 0.5 0.5 4.0 0.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-phase-670-0-0", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -2 -3 9 -3 10 10 -2 9 z\nd2aa aliased\nd2gradg 0 lin 22 clamp 0.5 0.5 0.5 4.0 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-holdout-path-rotate-translucent-aliased-transparent", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -0.375 5 0.375 -0.375 5.625 0.25 4.75 5.875 z\nd2xform 0 1 -1 0 6 0\nd2aa aliased\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-holdout-path-rotate-translucent-per-transparent", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m -0.375 5 0.375 -0.375 5.625 0.25 4.75 5.875 z\nd2xform 0 1 -1 0 6 0\nd2aa per\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-holdout-ring-rotate-translucent-aliased-transparent", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z\nd2xform 0 1 -1 0 6 0\nd2aa aliased\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-holdout-ring-rotate-translucent-per-transparent", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z\nd2xform 0 1 -1 0 6 0\nd2aa per\nd2gradg 0 lin 22 clamp 0.75 0.25 5 4.5 3 0 227 31 67 211 0.375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-hole-identity-per", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z\nd2aa per\nd2xform 1 0 0 1 0 0\nd2gradg 0 lin 22 clamp 0.375 0.375 1.875 -1.125 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-polygon-identity-aliased", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.125 4.75 0.25 0.25 5.625 0.125 5.875 5.875 3.5 5.5 z\nd2aa aliased\nd2xform 1 0 0 1 0 0\nd2gradg 0 lin 22 clamp 0.375 0.25 -5.625 3.25 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-polygon-quarter-aliased", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.125 4.75 0.25 0.25 5.625 0.125 5.875 5.875 3.5 5.5 z\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 10 clamp 2.75 4.0 -3.25 7.0 2 0 231 0 47 255 1 17 255 250 255\nd2read"),
        ("linear-geometry-sampling-plane-hole-identity-aliased", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z\nd2aa aliased\nd2xform 1 0 0 1 0 0\nd2gradg 0 lin 10 clamp 2.75 1.75 4.25 0.25 2 0 231 0 47 255 1 17 255 250 255\nd2read"),
        ("linear-geometry-sampling-plane-ellipse-quarter-aliased", "d2target 6 6\nd2clear 0 0 0 0\nd2ell 0 3 3 3.375 2.875\nd2aa aliased\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 2.5 1.5 3.0 2.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-ellipse-identity-aliased", "d2target 6 6\nd2clear 0 0 0 0\nd2ell 0 3 3 3.375 2.875\nd2aa aliased\nd2xform 1 0 0 1 0 0\nd2gradg 0 lin 22 clamp 0.75 0.75 2.25 -0.75 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-polygon-quarter-per", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.125 4.75 0.25 0.25 5.625 0.125 5.875 5.875 3.5 5.5 z\nd2aa per\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 2.5 1.5 5.5 7.5 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-hole-quarter-per", "d2target 6 6\nd2clear 0 0 0 0\nd2path 0 alt m 0.25 0.25 5.75 0.25 5.75 5.75 0.25 5.75 z m 1.625 1.5 4.25 1.75 3.875 4.5 1.5 4.25 z\nd2aa per\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 2.75 1.375 -0.25 -4.625 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-ellipse-quarter-per", "d2target 6 6\nd2clear 0 0 0 0\nd2ell 0 3 3 3.375 2.875\nd2aa per\nd2xform 0 1 -1 0 6 0\nd2gradg 0 lin 22 clamp 4.5 0.5 5.0 0.0 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("linear-geometry-sampling-plane-ellipse-identity-per", "d2target 6 6\nd2clear 0 0 0 0\nd2ell 0 3 3 3.375 2.875\nd2aa per\nd2xform 1 0 0 1 0 0\nd2gradg 0 lin 10 clamp 2.5 3.5 4.0 2.0 2 0 231 0 47 255 1 17 255 250 255\nd2read"),
    ] {
        writeln!(s, "case {name}
{commands}
end");
    }
    // Compare corresponding interior pixels after moving the fill and brush together.
    for (motion, transform, endpoints) in [
        ("translated", "1 0 0 1 2 -1", "0.25 1.5 12.25 -7.5"),
        ("quarter-turn", "0 1 -1 0 12 0", "4.375 1.875 7.375 -1.125"),
        ("half-turn", "-1 0 0 -1 13 12", "4.125 0.375 19.125 9.375"),
        ("reflected", "-1 0 0 1 12 0", "3.5 3.125 9.125 6.5"),
    ] {
        for (placement, matrix) in [("identity", "1 0 0 1 0 0"), ("transformed", transform)] {
            writeln!(s, "case linear-geometry-sampling-device-{motion}-{placement}
d2target 16 16
d2clear 0 0 0 0
d2path 0 alt m -4 -3 12 -2 13 12 -4 11 z
d2aa aliased
d2xform {matrix}
d2gradg 0 lin 22 clamp {endpoints} 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245
d2read
end");
        }
    }
    // The first covered pixel and the horizontal step are rounded independently.
    for (name, commands) in [
        ("direct-clamp-aliased", "d2target 10 7\nd2aa aliased\nd2grad 0.625 -1 12 9 lin 22 clamp 5.7406005859375 3 6.8656005859375 3 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("clip-clamp-per", "d2target 10 7\nd2aa per\nd2clip 0.625 0 10 7 per\nd2grad -2 -1 12 9 lin 22 clamp 5.7406005859375 3 6.8656005859375 3 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("transform-clamp-per-negative", "d2target 10 7\nd2aa per\nd2xform 0 1 -1 0 10 0\nd2grad -1 -2 9 9.375 lin 22 clamp 3 4.7406091690063477 3 5.8656091690063477 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("path-mirror-aliased-negative", "d2target 10 7\nd2aa aliased\nd2path 0 alt m 0.625 -1 12 -1 12 9 0.625 9 z\nd2gradg 0 lin 10 mirror 6.4912607669830322 3 3.9600107669830322 3 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("path-wrap-per", "d2target 10 7\nd2aa per\nd2path 0 alt m 0.625 -1 12 -1 12 9 0.625 9 z\nd2gradg 0 lin 10 wrap 4.5087778568267822 3 7.0400278568267822 3 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("clip-wrap-aliased-negative", "d2target 10 7\nd2aa aliased\nd2clip 0.625 0 10 7 aliased\nd2grad -2 -1 12 9 lin 10 wrap 6.4912607669830322 3 3.9600107669830322 3 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("layer-clamp-aliased", "d2target 16 16\nd2aa aliased\nd2layer 3 -2 18 18 1\nd2grad -4 -2 18 18 lin 22 clamp 5.7406005859375 3 6.8656005859375 3 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2poplayer\nd2read"),
    ] {
        writeln!(s, "case linear-rectangle-span-{name}
{commands}
end");
    }
    // Vertical rounding ties and large periodic origins in the axis-aligned rectangle sampler.
    for (name, commands) in [
        ("vertical-first-row-negative", "d2target 3 56\nd2aa aliased\nd2grad 0 17 3 19 lin 22 clamp 1 17.8109130859375 1 16.6859130859375 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("vertical-later-row-positive", "d2target 3 56\nd2aa aliased\nd2grad 0 34 3 39 lin 22 clamp 1 36.800445556640625 1 39.331695556640625 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("vertical-later-row-negative", "d2target 3 56\nd2aa aliased\nd2grad 0 33 3 39 lin 22 clamp 1 38.6663818359375 1 37.0413818359375 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("periodic-large-wrap-clip", "d2target 32 3\nd2aa aliased\nd2clip 0.625 0 27 3 aliased\nd2grad 0 0 27 3 lin 22 wrap -32769 1 -32766.46875 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("periodic-large-mirror-clip", "d2target 32 3\nd2aa aliased\nd2clip 0.625 0 27 3 aliased\nd2grad 0 0 27 3 lin 22 mirror 32769 1 32766.46875 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("periodic-large-wrap-rectangle", "d2target 32 3\nd2aa aliased\nd2grad 11.625 0 32 3 lin 22 wrap -524288.3125 1 -524290.84375 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("periodic-large-mirror-rectangle", "d2target 32 3\nd2aa aliased\nd2grad 11.625 0 32 3 lin 22 mirror 524288.3125 1 524290.84375 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
    ] {
        writeln!(s, "case linear-rectangle-precision-{name}
{commands}
end");
    }
    // Periodic horizontal sampling outside the signed 16.16 interval.
    for (name, commands) in [
        ("mirror-short-tail", "d2target 19 3\nd2aa aliased\nd2grad 2 0 19 3 lin 22 mirror 65535.875 1 65550.1875 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("mirror-clipped-band", "d2target 34 3\nd2aa aliased\nd2clip 11 0 33 3 aliased\nd2grad 0 0 34 3 lin 22 mirror 65535.875 1 65540.8125 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("wrap-negative-clip", "d2target 28 3\nd2aa aliased\nd2clip 11 0 27 3 aliased\nd2grad 0 0 28 3 lin 22 wrap -4194304 1 -4194310.8125 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("mirror-quarter-turn", "d2target 19 6\nd2aa aliased\nd2xform 0 1 -1 0 19 0\nd2grad 0 9.875 6 17 lin 22 mirror 1 -223222.125 1 -223228.9375 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("wrap-path", "d2target 48 6\nd2aa aliased\nd2path 0 alt m 14 0 33 0 33 6 14 6 z\nd2gradg 0 lin 22 wrap 2850849 2 2850859.875 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("mirror-overflow-negative", "d2target 19 6\nd2aa aliased\nd2grad 7.625 0 13.625 6 lin 22 mirror -10616858.875 2 -10616861.40625 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("wrap-overflow-path", "d2target 63 6\nd2aa aliased\nd2path 0 alt m 0.3125 0 32 0 32 6 0.3125 6 z\nd2gradg 0 lin 22 wrap 10354688.3125 2 10354683.375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("wrap-overflow-quarter-turn", "d2target 63 6\nd2aa aliased\nd2xform 0 1 -1 0 63 0\nd2grad 0 19.875 6 44.6875 lin 22 wrap 1 7143443.875 1 7143450.6875 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("mirror-overflow-clipped", "d2target 48 6\nd2aa aliased\nd2clip 0.3125 0 43.625 6 aliased\nd2grad 0 0 48 6 lin 22 mirror -8847305.6171875 2 -8847297.1796875 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("per-aligned-rectangle", "d2target 48 6\nd2aa per\nd2grad 5 0 41 6 lin 22 mirror -3391483 2 -3391495.9375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-aligned-clip", "d2target 63 6\nd2aa per\nd2clip 21 0 56 6 per\nd2grad 0 0 63 6 lin 22 mirror 159253 2 159233.5625 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("per-aligned-quarter-turn", "d2target 19 6\nd2aa per\nd2xform 0 1 -1 0 19 0\nd2grad 0 6 6 12 lin 22 mirror 1 331782 1 331784.53125 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-aligned-dpi-path", "d2target 27 6\nd2aa per\nd2dpi 192 96\nd2path 0 alt m 4 0 16 0 16 6 4 6 z\nd2gradg 0 lin 10 mirror 8847376 2 8847384.4375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-fractional-layer-control", "d2target 32 6\nd2aa per\nd2layer 5.625 0 18 6 1\nd2grad 0 0 32 6 lin 22 wrap -159226.375 2 -159206.9375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2poplayer\nd2read"),
        ("per-fractional-right-rectangle", "d2target 63 6\nd2aa per\nd2grad 10 0 35.625 6 lin 22 wrap 323646 2 323650.9375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-fractional-right-path", "d2target 32 6\nd2aa per\nd2path 0 alt m 14 0 25.125 0 25.125 6 14 6 z\nd2gradg 0 lin 22 mirror -26482 2 -26469.0625 2 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("per-fractional-right-quarter-turn", "d2target 48 6\nd2aa per\nd2xform 0 1 -1 0 48 0\nd2grad 0 9.375 6 39 lin 22 mirror 1 -159193 1 -159173.5625 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("per-fractional-right-tail-control", "d2target 19 6\nd2aa per\nd2grad 1 0 12.125 6 lin 22 mirror -223231 2 -223237.8125 2 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("per-fractional-left-path-control", "d2target 19 6\nd2aa per\nd2path 0 alt m 1.125 0 17 0 17 6 1.125 6 z\nd2gradg 0 lin 22 mirror 26513 2 26500.0625 2 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("per-fractional-both-edges-control", "d2target 39 6\nd2aa per\nd2path 0 alt m 14.3125 0 19.375 0 19.375 6 14.3125 6 z\nd2gradg 0 lin 22 wrap -5308401.6875 2 -5308404.21875 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-sample-origin-path", "d2target 32 6\nd2aa per\nd2path 0 alt m 7.125 0 29.375 0 29.375 6 7.125 6 z\nd2gradg 0 lin 22 mirror -5308408.875 2 -5308411.40625 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-sample-grid-tie", "d2target 39 6\nd2aa per\nd2xform 0 1 -1 0 39 0\nd2grad 0 10.5625 6 37.9375 lin 10 mirror 1 -323573.4375 1 -323578.375 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-sample-grid-uncovered-left", "d2target 32 6\nd2aa per\nd2xform 0 1 -1 0 32 0\nd2grad 0 12.5625 6 24.03125 lin 10 mirror 1 -276455.96875 1 -276464.40625 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("per-sample-grid-dpi-rotation", "d2target 39 6\nd2aa per\nd2dpi 144 96\nd2xform 0 1 -1 0 39 0\nd2grad 0 9.375 6 21.6875 lin 10 mirror 1 27926.5390625 1 27919.7265625 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-sample-fixed-limit-control", "d2target 27 6\nd2aa per\nd2grad 3.3125 0 27 6 lin 22 wrap 26522.10107421875 2 26535.03857421875 2 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("per-partial-rows-one-column-overflow", "d2target 32 3\nd2aa per\nd2dpi 96 48.0\nd2grad 18.0 3.625 19.0 7.625 lin 22 wrap 45613078.3984375 1 45613089.2734375 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-partial-rows-clipped", "d2target 32 3\nd2aa per\nd2dpi 96 144.0\nd2clip 15.0 1.3333333333333333 32.0 2.0 per\nd2grad 14.0 1.375 16.0 2.1666666666666665 lin 22 mirror 40763423.075927734 1 40763403.638427734 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("per-partial-rows-path", "d2target 32 3\nd2aa per\nd2dpi 96 192\nd2path 0 alt m 4.0 -0.03125 7.0 -0.03125 7.0 1.25 4.0 1.25 z\nd2gradg 0 lin 22 mirror 11403295.6796875 1 11403284.8046875 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-partial-rows-quarter-turn", "d2target 32 3\nd2aa per\nd2dpi 96 144.0\nd2xform 0 1 -1 0 32.0 0\nd2grad 1.4166666666666667 8.0 2.6666666666666665 12.0 lin 22 wrap 1 331794.328125 1 331791.796875 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-partial-rows-four-columns", "d2target 32 3\nd2aa per\nd2dpi 192 48.0\nd2grad 2.5 1.875 4.5 4.5 lin 22 wrap 20251.2265625 1 20248.7578125 1 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-partial-rows-multiple-groups-control", "d2target 32 6\nd2aa per\nd2grad 0 1.5 16 5 lin 22 mirror 323590 2 323594.9375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("per-partial-rows-horizontal-fringe-control", "d2target 32 6\nd2aa per\nd2dpi 96 144\nd2grad 6 1.5 21.125 5.0 lin 22 mirror 323590 2 323594.9375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("wrap-texel-phase-aliased-rectangle", "d2target 16 4\nd2aa aliased\nd2dpi 192 192\nd2grad -0.25 0 9.25 2.0 lin 22 wrap 876551.0 1 876537.625 1 4 0 15 235 172 203 .25 223 2 14 211 .6875 87 192 225 244 1 248 137 2 255\nd2read"),
        ("wrap-texel-phase-per-path", "d2target 33 4\nd2aa per\nd2dpi 48.0 192\nd2path 0 alt m 31.75 0 48.0 0 48.0 2.0 31.75 2.0 z\nd2gradg 0 lin 22 wrap 219180.0 1 219233.5 1 4 0 15 235 172 203 .25 223 2 14 211 .6875 87 192 225 244 1 248 137 2 255\nd2read"),
        ("wrap-texel-phase-aliased-clip", "d2target 31 3\nd2aa aliased\nd2dpi 192 192\nd2clip 3.2353158959372426 0 15.5 1.5 aliased\nd2grad -1.0 0 16.375 1.5 lin 22 wrap 430093.5 1 430067.25 1 4 0 15 235 172 203 .25 223 2 14 211 .6875 87 192 225 244 1 248 137 2 255\nd2unclip\nd2read"),
        ("wrap-texel-phase-per-quarter-turn", "d2target 19 3\nd2aa per\nd2dpi 96 192\nd2xform 0 1 -1 0 19.0 0\nd2grad 0 4.0 1.5 21.9375 lin 22 wrap 1 50194.0 1 50200.125 4 0 15 235 172 203 .25 223 2 14 211 .6875 87 192 225 244 1 248 137 2 255\nd2read"),
        ("wrap-texel-phase-partial-band-control", "d2target 41 6\nd2aa aliased\nd2dpi 192 96\nd2clip 2.342940723774811 0 20.5 6.0 aliased\nd2grad 0.0 0 8.0 6.0 lin 22 wrap 68612.30859375 1 68608.12109375 1 4 0 250 3 150 254 .25 2 255 13 252 .8 97 11 221 234 1 207 74 231 249\nd2unclip\nd2read"),
        ("wrap-texel-phase-mirror-control", "d2target 63 4\nd2aa per\nd2grad 18 0 63 4 lin 22 mirror 55857.734375 2 55830.484375 2 3 0 250 3 150 254 .45 2 255 13 252 1 207 74 231 249\nd2read"),
        ("mirror-texel-phase-quarter-turn", "d2target 33 4\nd2aa per\nd2dpi 48.0 96\nd2xform 0 1 -1 0 66.0 0\nd2grad 0 0.0 4.0 46.25 lin 22 mirror 1 499740.78125 1 499725.53125 4 0 250 3 150 254 .25 2 255 13 252 .8 97 11 221 234 1 207 74 231 249\nd2read"),
        ("mirror-texel-phase-rectangular-path", "d2target 19 4\nd2aa per\nd2dpi 48.0 48.0\nd2path 0 alt m -1.875 0 23.5 0 23.5 8.0 -1.875 8.0 z\nd2gradg 0 lin 22 mirror -1441787.375 1 -1441781.875 1 4 0 250 3 150 254 .25 2 255 13 252 .8 97 11 221 234 1 207 74 231 249\nd2read"),
        ("mirror-texel-phase-decreasing-control", "d2target 31 3\nd2aa per\nd2dpi 96 192\nd2grad 16.0625 0 33.75 1.5 lin 22 mirror 3801106.78125 1 3801092.28125 1 4 0 250 3 150 254 .25 2 255 13 252 .8 97 11 221 234 1 207 74 231 249\nd2read"),
        ("mirror-texel-phase-low-phase-control", "d2target 19 3\nd2aa aliased\nd2dpi 96 48.0\nd2xform 0 1 -1 0 19.0 0\nd2grad 0 -1.5 6.0 21.375 lin 22 mirror 1 -70638.3046875 1 -70646.9296875 4 0 250 3 150 254 .25 2 255 13 252 .8 97 11 221 234 1 207 74 231 249\nd2read"),
        ("wrap-fixed-boundary-control", "d2target 19 6\nd2aa aliased\nd2clip 5.3125 0 12 6 aliased\nd2grad 0 0 19 6 lin 22 wrap -34548.1318359375 2 -34556.5693359375 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
    ] {
        writeln!(s, "case linear-rectangle-wide-{name}
{commands}
end");
    }
    // The vertical sampler anchors at the covered backing and advances in eight-row bands.
    for (name, commands) in [
        ("band-boundary", "d2target 3 56\nd2aa aliased\nd2grad 0 13 3 19 lin 22 clamp 1 18.3074951171875 1 17.1824951171875 4 0 255 0 0 255 .5 255 0 0 255 .5 0 255 0 255 1 0 255 0 255\nd2read"),
        ("clip-wrap-aliased", "d2target 6 29\nd2aa aliased\nd2clip 0 21.5625 6 29 aliased\nd2grad 0 0 6 29 lin 22 wrap 2 21.279190063476562 2 29.716690063476562 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2unclip\nd2read"),
        ("path-mirror-per", "d2target 3 45\nd2aa per\nd2path 0 alt m 0 39.5625 3 39.5625 3 45 0 45 z\nd2gradg 0 lin 22 mirror 2 42.97161865234375 2 40.03411865234375 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("layer-clamp-per", "d2target 3 28\nd2aa per\nd2layer 0 16 3 28 1\nd2grad 0 0 3 28 lin 22 clamp 2 25.6663818359375 2 24.0413818359375 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2poplayer\nd2read"),
        ("quarter-turn-wrap", "d2target 64 21\nd2aa aliased\nd2xform 0 1 -1 0 64 0\nd2grad 17 0 21 64 lin 22 wrap 22.009201049804688 2 13.571701049804688 2 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("reflected-mirror", "d2target 32 20\nd2aa aliased\nd2xform 1 0 0 -1 0 20\nd2grad 0 0 32 6.6875 lin 22 mirror 2 2.68817138671875 2 5.62567138671875 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
    ] {
        writeln!(s, "case linear-rectangle-vertical-{name}
{commands}
end");
    }
    linear_brush_properties(&mut s);
    for (name, commands) in [
        ("vertical-polygon", "d2target 12 12\nd2clear 0 0 0 0\nd2path 0 alt m -3 -3 13 -3 16 14 -3 16 z\nd2xform 1 0 0 1 0 0\nd2aa aliased\nd2gradg 0 lin 22 clamp 3.625 3.5078125 3.625 3.6171875 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("rotated-polygon", "d2target 12 12\nd2clear 21 61 93 201\nd2path 0 alt m -3 -3 13 -3 16 14 -3 16 z\nd2xform 0 1 -1 0 12 0\nd2aa per\nd2gradg 0 lin 10 clamp 6.44140625 -1.0 6.67578125 -1.0 2 0 0 255 0 255 1 255 0 255 255\nd2read"),
        ("reflected-hole", "d2target 12 12\nd2clear 0 0 0 0\nd2path 0 alt m -3 -3 13 -3 16 14 -3 16 z m 3.25 3.25 5.75 3.5 6 8 3 7.25 z\nd2xform -1 0 0 1 12 0\nd2aa per\nd2gradg 0 lin 10 clamp -0.75 1.9765625 -0.75 2.3828125 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("scaled-ellipse", "d2target 12 12\nd2clear 21 61 93 201\nd2ell 0 6 6 5.25 5.5\nd2xform 1.25 0 0 1.5 0.25 -0.125\nd2aa aliased\nd2gradg 0 lin 10 clamp 3.5625 0.0 3.9609375 0.0 2 0 0 255 0 255 1 255 0 255 255\nd2read"),
        ("scaled-rectangle", "d2target 12 12\nd2clear 0 0 0 0\nd2rect 0 -3 -3 16 16\nd2xform 1.25 0 0 1.5 0.25 -0.125\nd2aa aliased\nd2gradg 0 lin 10 clamp 2.0 1.18359375 2.0 1.3984375 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("translated-brush", "d2target 12 12\nd2clear 0 0 0 0\nd2rect 0 -3 -3 16 16\nd2xform 1 0 .25 1 0 0\nd2aa per\nd2grad -3 -3 16 16 lin 22 clamp 1.75 3.7109375 1.75 4.16796875 2 0 240 50 10 221 1 65 239 205 179 1 1 0 0 1 .125 .125\nd2read"),
    ] {
        writeln!(s, "case linear-two-texel-{name}
{commands}
end");
    }
    for (name, commands) in [
        ("horizontal-hole", "d2target 12 12\nd2clear 0 0 0 0\nd2path 0 alt m -9 -9 16 -7 18 16 -7 15 z m 1.25 2.25 5.75 3.5 6 8 3 7.25 z\nd2xform 1 0 0 1 0 0\nd2aa aliased\nd2gradg 0 lin 22 clamp 7.0 0.5 6.52734375 0.5 2 0 240 50 10 221 1 65 239 205 179\nd2read"),
        ("vertical-shear", "d2target 12 12\nd2clear 0 0 0 0\nd2path 0 alt m -9 -9 15 -7 19 16 -3 15 z\nd2xform 1 0 .25 1 0 0\nd2aa aliased\nd2gradg 0 lin 22 clamp 2.5 8.96484375 2.5 8.59765625 2 0 0 255 0 255 1 255 0 255 255\nd2read"),
        ("rounded-translated", "d2target 12 12\nd2clear 0 0 0 0\nd2rrect 0 .125 .75 11.625 11.875 2.375 3.25\nd2xform 1 0 0 1 2.384185791015625e-7 0\nd2aa per\nd2gradg 0 lin 22 clamp 6.5703125 3.0 5.65234375 3.0 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245\nd2read"),
        ("rectangle-shear", "d2target 12 12\nd2clear 0 0 0 0\nd2rect 0 -5 -5 19 19\nd2xform 1 -.25 0 1 0 0\nd2aa per\nd2grad -5 -5 19 19 lin 22 clamp 5.12109375 1.75 4.3046875 1.75 2 0 240 50 10 221 1 65 239 205 179\nd2read"),
        ("brush-opacity", "d2target 12 12\nd2clear 0 0 0 0\nd2path 0 alt m -9 -9 16 -7 18 16 -7 15 z m 1.25 2.25 5.75 3.5 6 8 3 7.25 z\nd2xform 1 0 0 1 0 0\nd2aa per\nd2gradg 0 lin 22 clamp 8.5546875 -0.125 7.703125 -0.125 3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245 0.25 1 0 0 1 .125 .125\nd2read"),
        ("axis-rectangle", "d2target 12 12\nd2clear 21 61 93 201\nd2rect 0 -5 -5 19 19\nd2xform 1.25 0 0 1.5 0.25 -0.125\nd2aa aliased\nd2grad -5 -5 19 19 lin 22 clamp 8.8359375 -0.125 8.578125 -0.125 2 0 0 255 0 255 1 255 0 255 255\nd2read"),
    ] {
        writeln!(s, "case linear-negative-two-texel-{name}
{commands}
end");
    }
    for (name, ops) in [
        ("identity", "d2target 6 6\nd2aa aliased\nd2clear 21 44 81 162\nd2xform 1 0 0 1 0 0\nd2grad 0 0 5 5 rad 10 clamp 2 2 1 -.75 3 2 3 0 209 28 15 207 .375 22 130 230 91 1 177 225 65 243 1 1 1 2 1.99999881 0 0\nd2read"),
        ("reflection", "d2target 6 6\nd2aa aliased\nd2clear 21 44 81 162\nd2xform -1 0 0 -1 6 6\nd2grad 0 0 5 5 rad 10 clamp 2 2 1 -.75 3 2 3 0 209 28 15 207 .375 22 130 230 91 1 177 225 65 243 1 1 1 2 1.99999881 0 0\nd2read"),
        ("wrap-translated", "d2target 8 8\nd2aa aliased\nd2clear 21 44 81 162\nd2xform 1 0 0 1 0 0\nd2grad 0 0 6 6 rad 10 wrap 2.0 -0.375 0.25 -0.125 2.875 3.25 3 0 209 28 15 207 .375 22 130 230 91 1 177 225 65 243 1 0.5 1.0 1.0 1.99998474 0.75 -0.375\nd2read"),
        ("positive-determinant", "d2target 6 6\nd2aa aliased\nd2clear 21 44 81 162\nd2xform 1 0 0 1 0 0\nd2grad 0 0 5 5 rad 10 clamp 2 2 1 -.75 3 2 3 0 209 28 15 207 .375 22 130 230 91 1 177 225 65 243 0.625 1 1 2 2.0000002 0 0\nd2flush\nd2read"),
        ("wrap-skew", "d2target 8 8\nd2aa aliased\nd2clear 21 44 81 162\nd2xform 1 .25 -.5 1 0 0\nd2grad 0 0 6 6 rad 10 wrap 1.125 1.875 -1.5 1.0 2.375 1.75 3 0 209 28 15 207 .375 22 130 230 91 1 177 225 65 243 0.625 1.0 0.5 1.0 0.499996185 -0.75 -0.625\nd2read"),
        ("mirror-opacity", "d2target 8 8\nd2aa aliased\nd2clear 21 44 81 162\nd2xform 1 0 0 1 0 0\nd2grad 0 0 6 6 rad 22 mirror 1.625 1.125 -1.5 1.0 3.125 0.875 3 0 209 28 15 207 .375 22 130 230 91 1 177 225 65 243 0.625 1.0 0.5 -1.0 -0.49999994 -0.75 0.375\nd2read"),
    ] {
        writeln!(s, "case radial-steep-focus-{name}
{ops}
end");
    }
    for (name, commands) in [
        ("clamp-x", "d2target 2 2\nd2grad 0 0 2 2 lin 22 clamp 1 2 4 3 2 0 255 0 0 255 1 0 0 255 255 1 1e-12 0 0 1e-35 0 0\nd2read"),
        ("clamp-y", "d2target 2 2\nd2grad 0 0 2 2 lin 22 clamp 1 2 4 3 2 0 255 0 0 255 1 0 0 255 255 1 1e-35 0 0 1e-12 0 0\nd2read"),
        ("clamp-reversed", "d2target 2 2\nd2grad 0 0 2 2 lin 22 clamp 0 0 -4 4 2 0 255 0 0 255 1 0 0 255 255 1 1e-12 0 0 1e-35 0 0\nd2read"),
        ("clamp-collapsed-endpoint", "d2target 2 2\nd2grad 0 0 2 2 lin 22 clamp 0 0 4 0 2 0 255 0 0 255 1 0 0 255 255 1 1e-35 0 0 1e-12 0 0\nd2read"),
        ("wrap-axis", "d2target 2 2\nd2grad 0 0 2 2 lin 22 wrap 1 2 4 3 2 0 255 0 0 255 1 0 0 255 255 1 1.0 0 0 1e-35 0 0\nd2read"),
        ("mirror-polygon", "d2target 4 4\nd2clear 12 40 90 200\nd2path 0 alt m -2 1 3 -1 7 3 4 7 1 5 z\nd2gradg 0 lin 10 mirror -2 1 -7 2 3 0 255 0 0 255 .375 0 220 100 140 1 0 0 255 255 .75 1.0 0 0 -2.407412430484045e-35 1e-21 -1e-27\nd2read"),
        ("wrap-turned-brush", "d2target 4 4\nd2clear 12 40 90 200\nd2path 0 alt m -2 1 3 -1 7 3 4 7 1 5 z\nd2grad -2 -2 6 6 lin 10 wrap -2 1 -3 -4 3 0 255 0 0 255 .375 0 220 100 140 1 0 0 255 255 .75 0 8.0 1.6543612251060553e-24 0 0 0\nd2read"),
        ("clamp-polygon", "d2target 6 6\nd2path 0 alt m -1 1 3 -1 7 3 4 7 1 5 z\nd2xform 1 0 0 1 0 0\nd2gradg 0 lin 22 clamp 0 0 4 4 2 0 255 0 0 255 1 0 0 255 255 1 8.271806125530277e-25 0 0 5.421010862427522e-20 0 0\nd2read"),
    ] {
        writeln!(s, "case linear-projection-underflow-{name}
{commands}
end");
    }
    // Axis reflections preserve the ellipse but can change rounded device endpoints.
    let stops = "4 0 90 15 240 0 .125 100 63 80 165 .625 220 101 81 188 1 222 190 12 249";
    for (name, extend, dy) in [
        ("ordinary", "clamp", "1.75"),
        ("clamp", "clamp", ".7500152587890625"),
        ("wrap", "wrap", ".7500001192092896"),
        ("mirror", "mirror", ".7500000596046448"),
    ] {
        for (axes, radii, basis) in [
            ("original", "3.625 5.125", format!("1 1 .75 {dy}")),
            ("reflect-x", "3.625 5.125", format!("-1 -1 .75 {dy}")),
            ("reflect-y", "3.625 5.125", format!("1 1 -.75 -{dy}")),
            ("reflect-both", "3.625 5.125", format!("-1 -1 -.75 -{dy}")),
            ("swap", "5.125 3.625", format!(".75 {dy} 1 1")),
        ] {
            writeln!(s, "case radial-brush-axis-reflection-{name}-{axes}
d2target 8 8
d2aa aliased
d2clear 19 55 87 201
d2grad 0 0 8 8 rad 10 {extend} 0 0 0 0 {radii} {stops} .875 {basis} 1.5 1.5
d2read
end");
        }
    }
    s
}

fn linear_brush_properties(s: &mut String) {
    let stops = "3 0 227 31 67 211 .375 19 157 237 171 1 43 223 29 245";
    for (brush, matrix) in [
        ("identity", "1 0 0 1 0 0"), ("shift", "1 0 0 1 0.5 -0.25"),
        ("turn", "0 1 -1 0 6.25 0"), ("reflect", "-1 0 0 2 8.5 -.25"),
        ("shear", "1 .125 .25 1 -.25 .5"), ("flat-x", "0 0 0 1 1 2"),
        ("flat-diagonal", "1 2 .5 1 1 .5"), ("zero", "0 0 0 0 -1 2"),
        ("nan-linear", "nan 0 0 1 0 0"), ("infinite-offset", "1 0 0 1 inf 0"),
    ] {
        for (shape, setup, fill) in [
            ("rectangle", "", "d2grad 0.25 0.375 5.875 5.25"),
            ("path", "d2path 0 alt m 0.25 .375 5.875 .5 5.75 5.25 .25 5.125 z\n", "d2gradg 0"),
        ] {
            for aa in ["aliased", "per"] {
                for extend in ["clamp", "wrap", "mirror"] {
                    for (label, opacity) in [("full", "1"), ("partial", ".37")] {
                        writeln!(s, "case linear-brush-{brush}-{shape}-{aa}-{extend}-{label}
d2target 8 7
d2aa {aa}
d2clear 0 0 0 0
{setup}{fill} lin 22 {extend} 0.625 0.5 5.625 0.5 {stops} {opacity} {matrix}
d2read
end");
                    }
                }
            }
        }
    }

    for (label, opacity) in [
        ("nan", "nan"), ("negative", "-.125"), ("zero", "0"), ("half", ".5"),
        ("partial", ".875"), ("full", "1"), ("above-one", "1.25"), ("infinite", "inf"),
    ] {
        for (extend, gamma) in [("clamp", "22"), ("wrap", "10"), ("mirror", "10")] {
            writeln!(s, "case linear-brush-opacity-{label}-{extend}
d2target 8 7
d2clear 17 61 93 201
d2clip 1 0 6 6 aliased
d2dpi 120 144
d2xform 0 1 -1 0 6.25 0
d2aa per
d2grad .125 .375 6.5 5.75 lin {gamma} {extend} 1.5 2.625 4.5 4.125 {stops} {opacity} 1 .125 .25 1 -.25 .5
d2unclip
d2read
end");
        }
    }

    for floor in [0_u8, 42, 127, 128, 254] {
        let opacity = (f32::from(floor) + 0.5) / 255.0;
        for (phase, opacity) in [("before", opacity.next_down()), ("at", opacity), ("after", opacity.next_up())] {
            writeln!(s, "case linear-brush-opacity-step-{floor}-{phase}
d2target 2 2
d2aa aliased
d2grad 0 0 2 2 lin 22 clamp 1 1 1 1 2 0 255 255 255 255 1 255 255 255 255 {opacity} 1 0 0 1 0 0
d2read
end");
        }
    }
}

pub fn d2dwidenworld() -> String {
    let mut s = String::from("# kikizake suite d2dwidenworld: Widen with a world transform.\n");
    let shapes = [
        ("rect", "d2rect 0 -1 -2 6 4"),
        ("circle", "d2ell 0 -2 2 5 5"),
        ("ellipse", "d2ell 0 1 -1 4 2"),
        ("round", "d2rrect 0 1 -2 9 8 2 2"),
        ("unequal", "d2rrect 0 -3 0 7 8 2 1"),
        ("segment", "d2path 0 alt m 0 0 3 0 o"),
        ("open", "d2path 0 alt m 0 0 3 0 4 2 0 3 o"),
        ("closed", "d2path 0 alt m 0 0 5 -3 8 4 z"),
    ];
    let transforms = [
        ("identity", "1 1 0 0 1 0 0"),
        ("translation", "2.25 1 0 0 1 7 -4"),
        ("scale", "1 0.03125 2 0 0 2 0 0"),
        ("anisotropic", "2.25 0.25 2 0 0 0.125 0 0"),
        ("rotation", "1 0 1 -1 0 2 -2"),
        ("reflection", "0.5 0.5 -1 0 0 2 0 0"),
        ("shear", "1 0.03125 1 2 0 1 1 0"),
        ("singular", "1 1 0 0 0 -2 3"),
    ];
    for (shape, setup) in shapes {
        for (name, input) in transforms {
            writeln!(s, "case widen-world-{shape}-{name}
{setup}
d2widen 0 {input}
end");
        }
    }
    writeln!(s, "case widen-world-transformed-path
d2path 0 alt m 1.125 -1.5 5.8 2.45 6.0625 3.5 -0.6 1.3 o
d2xf 1 0 0.75 0.35 -0.125 -0.65 1.375 -2.125
d2widen 1 1.125 0.0625 1 2 0 1 1 0
end");
    writeln!(s, "case widen-world-transformed-rectangle
d2rect 0 -1 -2 6 4
d2xf 1 0 0 1 -1 0 1.125 0
d2widen 1 1.125 0.0625 2 0 0 1 7 -4
end
case widen-world-fractional-ellipse
d2ell 0 1 -1 4 2
d2widen 0 1.125 0.0625 0.75 0.35 -0.125 -0.65 1.375 -2.125
end
case widen-world-nonfinite
d2path 0 alt m 1 2 4 3 o
d2widen 0 1 1 0 0 1 NaN 0
d2widen 0 0 1 0 0 1 NaN 0
d2widen 0 1 inf 0 0 1 0 0
d2rect 0 -1 -2 6 4
d2widen 0 1 1 0 0 1 NaN 0
end");
    s
}

pub fn d2dwidenstyle() -> String {
    let mut s = String::from("# kikizake suite d2dwidenstyle: solid stroke caps and joins in the Widen sink.\n");
    let path = "d2path 0 alt m 0 0 4 0 4 3 o";
    for start in 0..4 {
        for end in 0..4 {
            writeln!(s, "case widen-style-caps-{start}-{end}
{path}
d2widenstyle 0 2 0.25 {start} {end} 0 0 10 0 0
end
case widen-style-world-caps-{start}-{end}
{path}
d2widenstyle 0 2 0.25 {start} {end} 0 0 10 0 0 1 2 0 1 1 0
end");
        }
    }
    for (name, g) in [
        ("reversal", "d2path 0 alt m 0 0 4 0 0 0 o"),
        ("acute", "d2path 0 alt m 0 0 4 0 0 1 o"),
        ("rect", "d2rect 0 0 0 8 5"),
        ("circle", "d2ell 0 4 3 4 4"),
        ("rounded", "d2rrect 0 0 0 8 5 1 1"),
    ] {
        for (style, join, limit) in [("clipped", 0, "1"), ("bevel", 1, "10"), ("round", 2, "10"), ("miter-bevel", 3, "1")] {
            writeln!(s, "case widen-style-{name}-{style}
{g}
d2widenstyle 0 2 0.25 2 3 0 {join} {limit} 0 0
end");
        }
    }
    writeln!(s, "case widen-style-miter-rounding
d2rect 0 -1 -2 6 4
d2widenstyle 0 2 0.5 2 1 2 0 1.4142135 0 2.5 0.75 0.35 -0.125 -0.65 1.375 -2.125
end
case widen-style-miter-limits
{path}
d2widenstyle 0 2 0.25 0 0 0 0 NaN 0 0
d2widenstyle 0 2 0.25 0 0 0 0 inf 0 0
d2rect 0 0 0 8 5
d2widenstyle 0 2 0.25 0 0 0 0 0.25 0 0
d2widenstyle 0 2 0.25 0 0 0 3 NaN 0 0
end
case widen-style-invalid
{path}
d2widenstyle 0 2 0.25 7 0 0 0 10 0 0
d2widenstyle 0 2 0.25 0 0 0 12 10 0 0
d2widenstyle 0 2 0.25 0 0 0 0 10 5 0
d2widenstyle 0 2 0.25 0 0 0 0 10 0 0 dashes 2 2
end");
    for (axis, start, peg, exit) in [
        ("horizontal", "-4 0", "0 0", "-2"),
        ("reflected", "4 0", "0 0", "2"),
    ] {
        for (phase, y, next_y) in [
            ("exact", "0", "1"),
            ("within-positive", "0.00019", "1.00019"),
            ("within-negative", "-0.00019", "0.99981"),
            ("outside-positive", "0.00021", "1.00021"),
            ("outside-negative", "-0.00021", "0.99979"),
        ] {
            for (closure, last) in [("open", "o"), ("closed", "z")] {
                writeln!(s, "case widen-style-round-reversal-{axis}-{phase}-{closure}
d2path 0 alt m {start} {peg} {exit} {y} {exit} {next_y} {last}
d2widenstyle 0 2.5 0.25 0 0 0 2 10 0 0
end");
            }
        }
    }
    for (transform, matrix) in [
        ("sheared", "1.25 .375 -.5 .875 .3 -.45"),
        ("reflected", "-1 .125 .5 .75 -2 3"),
        ("anisotropic", "8 0 0 .015625 1.125 -2.75"),
        ("near-singular", "1 1 .75 .7505 12 -7"),
    ] {
        for (phase, y, next_y) in [
            ("exact", "0", "1"),
            ("positive-small", "0.00019", "1.00019"),
            ("negative-small", "-0.00019", "0.99981"),
            ("positive-large", "0.001", "1.001"),
            ("negative-large", "-0.001", "0.999"),
        ] {
            for (closure, last) in [("open", "o"), ("closed", "z")] {
                writeln!(s, "case widen-style-affine-round-reversal-{transform}-{phase}-{closure}
d2path 0 alt m -.5 0 3.5 0 1.5 {y} 1.5 {next_y} {last}
d2widenstyle 0 2.5 .25 0 0 0 2 10 0 0 {matrix}
end");
            }
        }
    }
    for (name, first, second, style) in [
        ("open", "0 0 4 0 5 3 o", "1 2 5 2 6 4 o", "2 .25 2 1 0 2 10 0 0"),
        ("closed", "0 0 6 1 3 5 z", "1 1 5 2 3 4 z", "1.375 .25 0 0 0 0 2 0 0"),
        ("dashed-curve", "0 0 c 1 -3 4 -1 5 1 6 4 o", "2 4 3 5 6 6 z",
         "1.125 .0625 1 3 2 2 10 3 -.5 1 .375 -.25 1 -.5 .125"),
    ] {
        for first_begin in ["m", "h"] {
            for second_begin in ["m", "h"] {
                writeln!(s, "case widen-hollow-{name}-{first_begin}{second_begin}
d2path 0 alt {first_begin} {first} {second_begin} {second}
d2widenstyle 0 {style}
end");
            }
        }
    }
    s
}

pub fn d2dwidendash() -> String {
    let mut s = String::from("# kikizake suite d2dwidendash: line dash boundaries, caps, joins and world transforms.\n");
    for (name, path) in [
        ("line", "d2path 0 alt m 0 0 6 0 o"),
        ("corner", "d2path 0 alt m 0 0 4 0 4 6 o"),
        ("closed", "d2path 0 alt m 0 0 4 0 4 6 0 6 z"),
        ("repeated", "d2path 0 alt m 0 3.5 0 3.5 1 1 z"),
    ] {
        for (pattern, style, offset) in [
            ("dash", 1, "-0.5"),
            ("dot", 2, "0"),
            ("dash-dot", 3, "4"),
            ("dash-dot-dot", 4, "6"),
        ] {
            writeln!(s, "case widen-dash-{name}-{pattern}
{path}
d2widenstyle 0 1 0.25 1 3 2 0 3 {style} {offset}
end");
        }
    }
    for (name, dashes, phase) in [
        ("odd", "1 1 2", "0"),
        ("zero-gap", "1 0", "0"),
        ("zero-dash", "0 2", "0"),
        ("at-gap-end", "1 0.5 2", "4.5"),
        ("wrapped", "1 0.5 2 4 4", "-8.25"),
    ] {
        writeln!(s, "case widen-dash-custom-{name}
d2path 0 alt m 0 0 4 0 4 6 0 6 z
d2widenstyle 0 1.5 0.25 1 3 2 2 10 5 {phase} 1 1 -0.25 1 2 3 dashes {dashes}
end");
    }
    writeln!(s, "case widen-dash-reflected
d2rect 0 0 0 4 6
d2widenstyle 0 1.5 0.25 1 3 2 2 10 5 0 -1 0 0 1 0 0 dashes 1 1 2
end
case widen-dash-shear-reversal
d2path 0 alt m -3.25 3.5 -3.25 -3.125 4 -3.125 -3.25 -3.125 -1.25 5 6.375 5 o
d2widenstyle 0 1 0.25 3 3 1 0 3 5 -0.5 1 1 -0.25 1 2 3 dashes 0.125 2.25 0 3
end
case widen-dash-fractional-offsets
d2path 0 alt m -5 0 50 0 o
d2widenstyle 0 2.3 0.25 0 0 0 0 3 3 4.5
d2widenstyle 0 2.3 0.25 0 0 0 0 3 5 -0.5 dashes 1 0.5 2 4 4
end
case widen-dash-cycle-crossing
d2path 0 alt m 0 0 4 0 4 6 0 6 z
d2widenstyle 0 1.5 0.25 1 3 2 2 10 5 4 1 1 -0.25 1 2 -4.25 dashes 1 2 1
end
case widen-dash-large-offset
d2path 0 alt m -3.125 -2.25 -0.5 2.5 -4.125 -2.125 2.375 1.5 3 -4.75 4.25 -4 1 3.25 1 3.25 z
d2widenstyle 0 2.3 0.5 2 0 3 1 1 5 17.125 1.9375 -0.25 0.125 1 -2 3 dashes 1.25 0 1
end
case widen-dash-point
d2path 0 alt m 2.875 4.375 2.875 4.375 o
d2widenstyle 0 1.125 0.25 2 3 1 2 3 1 0
d2widenstyle 0 1.125 0.25 2 3 1 2 3 1 2.25
d2path 0 alt m -2.375 -5 -2.375 -5 z
d2widenstyle 0 0.875 0.5 0 3 1 3 1 2 0 1 1 -0.25 1 2 3
d2widenstyle 0 0.875 0.5 0 3 1 3 1 2 1 1 1 -0.25 1 2 3
d2path 0 alt m -2.375 -5 z
d2widenstyle 0 0.875 0.5 0 3 1 3 1 2 0 1 1 -0.25 1 2 3
end");
    writeln!(s, "case widen-dash-normalization-fallback
d2rect 0 0 0 4 3
d2widenstyle 0 1.125 0.25 1 3 2 0 3 5 -1 dashes 0 0 0
d2widenstyle 0 1.125 0.25 1 3 2 0 3 5 0 1 1 -0.25 1 2 3 dashes 1 NaN
end
case widen-dash-normalization-lengths
d2path 0 alt m 0 0 3.5 0 o
d2widenstyle 0 1 0.25 1 3 1 0 3 5 0 dashes -1 -2
d2widenstyle 0 1 0.25 1 3 1 0 3 5 1.25 dashes 1 inf
d2widenstyle 0 1 0.25 1 3 1 0 3 5 -0.5 dashes inf 2
end
case widen-dash-normalization-offsets
d2ell 0 1 2 2 1
d2widenstyle 0 1.125 0.25 1 3 2 0 3 1 NaN
d2widenstyle 0 1.125 0.25 1 3 2 0 3 1 -inf
d2widenstyle 0 1.125 0.25 1 3 2 0 3 1 1e20
end
case widen-dash-minimum-period
d2path 0 alt m 0 0 0.35 0 o
d2widenstyle 0 1 0.25 1 3 1 0 3 5 -0.5 dashes 0.0005 0.0005
d2widenstyle 0 1 0.25 1 3 1 0 3 5 0 dashes 0.02 0.01 0.015 0.005
end
case widen-dash-end-rounding
d2path 0 alt m 0 0 2.999999 0 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 1 2
d2path 0 alt m 0 0 1.0000005 0 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 1 2
end");
    writeln!(s, "case widen-short-line-below-tolerance
d2path 0 alt m 0 0 0.001 0 o
d2widenstyle 0 1 0.25 0 3 1 0 3 1 0
d2widenstyle 0 1 0.25 0 3 1 0 3 0 0
end
case widen-short-line-above-tolerance
d2path 0 alt m 0 0 0.002 0 o
d2widenstyle 0 1 0.25 0 3 1 0 3 1 0
d2widenstyle 0 1 0.25 0 3 1 0 3 0 0
end
case widen-short-line-world-scale
d2path 0 alt m 0 0 0.001 0 o
d2widenstyle 0 1 0.25 0 3 1 0 3 1 0 2 0 0 0.5 0 0
d2widenstyle 0 1 0.25 0 3 1 0 3 0 0 2 0 0 0.5 0 0
end
case widen-short-line-solid-join
d2path 0 alt m 0 0 0.001 0 0.001 2 o
d2widenstyle 0 1 0.25 1 3 1 0 3 0 0
end
case widen-short-line-dash-join
d2path 0 alt m 0 0 0.001 0 0.001 2 o
d2widenstyle 0 1 0.25 1 3 1 0 3 1 0
end
case widen-short-line-between-joins
d2path 0 alt m 0 0 0 2 0.001 2 2 2 o
d2widenstyle 0 1 0.25 1 3 1 0 3 0 0
end
case widen-gap-end-at-join
d2path 0 alt m 0 0 2.9999995 0 2.9999995 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 1 2
end
case widen-dash-end-at-join
d2path 0 alt m 0 0 0.9999995 0 0.9999995 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 1 2
end
case widen-minimum-period-phase-at-join
d2path 0 alt m 0 0 0.19999999 0 0.19999999 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.0005 0.0005
end
case widen-minimum-period-phase-past-join
d2path 0 alt m 0 0 0.15 0 0.15 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.0005 0.0005
end
case widen-short-line-closed
d2path 0 alt m 0 0 0.001 0 0.001 0.001 z
d2widenstyle 0 1 0.25 1 3 1 0 3 0 0
d2widenstyle 0 1 0.25 1 3 1 0 3 1 0
end");
    writeln!(s, "case widen-minimum-period-square-cap-rounding
d2path 0 alt m 0 0 0.2001 0 0.2001 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.0005 0.0005
end
case widen-minimum-period-gap-rounding
d2path 0 alt m 0 0 0.299 0 0.299 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.0005 0.0005
end
case widen-minimum-period-dash-rounding
d2path 0 alt m 0 0 0.301 0 0.301 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.0005 0.0005
end
case widen-minimum-period-relative-phase
d2path 0 alt m 0 0 0.19999 0 0.19999 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.005 0.005
end
case widen-minimum-period-uneven-intervals
d2path 0 alt m 0 0 0.2001 0 0.2001 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.0125 0.003125 0.00625 0.0046875
end
case widen-minimum-period-multiple-corners
d2path 0 alt m 0 0 0.299 0 0.299 0.301 0.02 0.301 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0.0125 0.003125 0.00625 0.0046875
end
case widen-minimum-period-dot-rounding
d2path 0 alt m 0 0 0.2001 0 0.2001 0.8 o
d2widenstyle 0 1 0.25 0 3 1 0 3 5 0 dashes 0 0.005
end");
    writeln!(s, "case widen-dash-world-minimum-mixed
d2path 0 alt m 0 0 .6 0 .6 .6 o
d2widenstyle 0 1 .25 0 0 0 0 3 5 0 2 0 0 .5 0 0 dashes .03 .03
end
case widen-dash-world-minimum-inverse
d2path 0 alt m 0 0 .6 0 .6 .6 o
d2widenstyle 0 1 .25 0 0 0 0 3 5 0 .5 0 0 2 0 0 dashes .03 .03
end
case widen-dash-world-minimum-compressed
d2path 0 alt m 0 0 .6 0 .6 .6 o
d2widenstyle 0 1 .25 0 0 0 0 3 5 0 .25 0 0 .25 0 0 dashes .1 .1
end
case widen-dash-world-minimum-expanded
d2path 0 alt m 0 0 .6 0 .6 .6 o
d2widenstyle 0 1 .25 0 0 0 0 3 5 0 3 0 0 3 0 0 dashes .02 .02
end
case widen-dash-world-minimum-shear
d2path 0 alt m 0 0 .6 0 .6 .6 o
d2widenstyle 0 1 .25 0 0 0 0 3 5 0 1 .25 -.5 1 0 0 dashes .02 .02
end
case widen-dash-world-minimum-round-cap
d2path 0 alt m 0 0 0.299 0 0.299 0.301 0.02 0.301 o
d2widenstyle 0 1 0.25 0 3 2 0 3 5 0 2 0 0 0.5 -1 1 dashes 0.0078125 0.015625
end
case widen-dash-world-minimum-uneven
d2path 0 alt m 0 0 0.299 0 0.299 0.301 0.02 0.301 o
d2widenstyle 0 1 0.25 0 3 2 0 3 5 0 2 0 0 0.5 -1 1 dashes 0.0125 0.003125 0.00625 0.0046875
end
case widen-dash-world-minimum-round-dot
d2path 0 alt m 0 0 0.299 0 0.299 0.301 0.02 0.301 o
d2widenstyle 0 1 0.25 0 3 2 0 3 5 0 2 0 0 0.5 -1 1 dashes 0 0.005
end
case widen-dash-world-minimum-near-expanded-join
d2path 0 alt m 0 0 0.024999450000 0 0.024999450000 .33 o
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 2 0 0 0.5 0 0 dashes 0.0005 0.0005
end
case widen-dash-world-minimum-near-compressed-join
d2path 0 alt m 0 0 0.099998200000 0 0.099998200000 .33 o
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 0.5 0 0 2 0 0 dashes 0.0005 0.0005
end");
    writeln!(s, "case widen-dash-world-minimum-exact-vertex
d2path 0 alt m 0 0 0.199999700000 0 0.199999700000 .33 o
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 3 0 0 0.25 0 0 dashes 0.05 0.05
end");
    writeln!(s, "case widen-dash-world-close-after-gap
d2path 0 alt m 0 0 0.099999550000 0 0.099999550000 .33 0 .33 z
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 2 0 0 0.5 0 0 dashes 0.0005 0.0005
end
case widen-dash-world-close-before-gap
d2path 0 alt m 0 0 0.099999550000 0 0.099999550000 .33 0 .33 z
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 2 0 0 0.5 0 0 dashes 0.015625 0.015625
end
case widen-dash-world-close-narrow-gap
d2path 0 alt m 0 0 0.100000450000 0 0.100000450000 .33 0 .33 z
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 2 0 0 0.5 0 0 dashes 0.0375 0.0025
end
case widen-dash-world-close-reversed-scale
d2path 0 alt m 0 0 0.400000000000 0 0.400000000000 .33 0 .33 z
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 0.5 0 0 2 0 0 dashes 0.0375 0.0025
end
case widen-dash-world-close-at-corner
d2path 0 alt m 0 0 0.066666666667 0 0.066666666667 .33 0 .33 z
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 3 0 0 0.25 0 0 dashes 0.0005 0.0005
end
case widen-dash-world-close-mixed-periods
d2path 0 alt m 0 0 0.016666666667 0 0.016666666667 .33 0 .33 z
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 3 0 0 0.25 0 0 dashes 0.015625 0.015625
end
case widen-dash-terminal-metric-open-round-cap
d2path 0 alt m 19.5 9.75 3.5 -2.25 11.497 3.754 o
d2widenstyle 0 2.5 0.25 2 2 2 2 10 1 0 1 1 .75 .7505 0 0
end
case widen-dash-terminal-metric-short-stroke
d2path 0 alt m 19.5 9.75 3.5 -2.25 11.497 3.754 o
d2widenstyle 0 1 0.25 2 2 2 2 10 1 0 1 1 .75 .7501 0 0
end
case widen-dash-terminal-metric-translated-round-cap
d2path 0 alt m 19.5 9.75 3.5 -2.25 11.49724 3.75368 o
d2widenstyle 0 1 .25 2 2 2 2 10 1 0 1 1 .75 .7501 12 -7
end
case widen-dash-terminal-metric-closed-round-cap
d2path 0 alt m 19.5 9.75 3.5 -2.25 11.50264 3.74648 z
d2widenstyle 0 2.5 .25 2 2 2 2 10 1 0 1 1 .75 .7501 12 -7
end
case widen-dash-terminal-metric-reflected-round-cap
d2path 0 alt m 11.5 3.75 3.5 -2.25 7.501838520493171 0.7475486393424389 4.501838520493171 4.747548639342439 o
d2widenstyle 0 1.25 .25 2 2 2 2 10 1 0 -1 -1 .8125 .8127 5.25 -4.5
end
case widen-dash-terminal-metric-open-flat-cap
d2path 0 alt m 11.5 -8.25 3.5 -2.25 7.502082077868385 -5.247223896175487 o
d2widenstyle 0 1.25 .25 0 0 0 2 10 1 0 1 1 .625 .62513 3.125 -1.75
end
case widen-dash-terminal-metric-nominal-control
d2path 0 alt m 24 10 0 0 12.002387209164748 4.994270698004602 7.002387209164748 16.994270698004602 o
d2widenstyle 0 3.25 .25 2 2 2 2 10 1 0 -1 -1 .8125 .8127 5.25 -4.5
end
case widen-dash-snap-next-line-collinear-flat
d2path 0 alt m 3.5 -2.25 7.4985 0.752 11.497 3.754 o
d2widenstyle 0 0.5 .25 0 0 0 2 10 1 0 1 1 .75 .7501 12 -7
end
case widen-dash-snap-next-line-collinear-round
d2path 0 alt m 3.5 -2.25 7.4985 0.752 11.497 3.754 o
d2widenstyle 0 0.5 .25 2 2 2 2 10 1 0 1 1 .75 .7501 12 -7
end
case widen-dash-snap-next-line-closed-fold
d2path 0 alt m 19.5 9.75 3.5 -2.25 11.4976 3.7532 z
d2widenstyle 0 1 .25 2 2 2 2 10 1 0 1 1 .75 .7501 12 -7
end
case widen-dash-snap-next-line-closed-custom
d2path 0 alt m 3.5 -2.25 9.5 5.75 3.5 1.75 -0.5 4.75 z
d2widenstyle 0 5 .25 0 0 0 2 10 5 0 1 1 .625 .62513 3.125 -1.75 dashes 2 1 1.5 0.5
end
case widen-dash-snap-next-line-open-custom
d2path 0 alt m -0.25 1.5 5.747013201705474 9.502240098720895 11.747013201705474 1.502240098720895 o
d2widenstyle 0 5 .25 0 0 0 2 10 5 0 1 1 .625 .62513 3.125 -1.75 dashes 2 1 1.5 0.5
end
case widen-dash-snap-next-line-round-custom
d2path 0 alt m 0 0 6.003137955530879 7.997646533351841 12.003137955530878 3.9976465333518414 15.003137955530878 7.997646533351841 o
d2widenstyle 0 5 .25 2 2 2 2 10 5 0 1 1 .625 .62513 3.125 -1.75 dashes 2 1 1.5 0.5
end
case widen-dash-snap-next-line-later-chord-control
d2path 0 alt m -0.25 1.5 -0.2489371503418613 11.5 -0.2489371503418613 1.5 -5.248937150341861 1.5 o
d2widenstyle 0 5 .25 2 2 2 2 10 5 0 1 .125 .05 1.5 2.5 -.375 dashes 2 1 1.5 0.5
end
case widen-dash-closed-gap-custom-flat
d2path 0 alt m -2.5 -0.75 9.5 15.25 6.5 23.25 z
d2widenstyle 0 5 .25 0 0 0 2 10 5 0 1 1 .375 .37511 -.5 1.25 dashes 1 3 2 1
end
case widen-dash-closed-gap-builtin-round
d2path 0 alt m -1.75 3.125 10.25 19.125 7.25 27.125 z
d2widenstyle 0 5 .25 2 2 2 2 10 1 0 1 1 .375 .37511 -.5 1.25
end
case widen-dash-closed-gap-four-chord-custom
d2path 0 alt m 2.25 -1.5 14.25 14.5 20.25 22.5 16.25 25.5 z
d2widenstyle 0 5 .25 0 0 0 2 10 5 0 1 1 .375 .37511 -.5 1.25 dashes 1 3 2 1
end
case widen-dash-closed-gap-reflected-fold
d2path 0 alt m 16 12 0 0 8.0 6.0 11.0 2.0 z
d2widenstyle 0 1 0.25 2 2 2 2 10 1 0 1 1 .75 .7505 12 -7
end
case widen-dash-closed-gap-flat-fold
d2path 0 alt m 8 6 0 0 4 3 z
d2widenstyle 0 1.25 .25 0 0 0 2 10 1 0 1 1 .625 .62513 3.125 -1.75
end
case widen-dash-closed-gap-near-singular-custom
d2path 0 alt m 0 0 5.998861240372514 8.000854069720615 2.9988612403725137 12.000854069720615 z
d2widenstyle 0 5 .25 2 2 2 2 10 5 0 1 1 .625 .62513 3.125 -1.75 dashes 2 1 1.5 0.5
end
case widen-dash-closed-gap-open-control
d2path 0 alt m 19.5 9.75 3.5 -2.25 11.497 3.754 o
d2widenstyle 0 0.5 .25 0 0 0 2 10 1 0 1 1 .75 .7501 12 -7
end
case widen-dash-closed-gap-nearby-join-control
d2path 0 alt m 19.5 9.75 3.5 -2.25 11.49766 3.75312 z
d2widenstyle 0 1 .25 2 2 2 2 10 1 0 1 1 .75 .7501 12 -7
end");
    s
}


pub fn d2dwidendashcurve() -> String {
    let mut s = String::from("# kikizake suite d2dwidendashcurve: dash cuts and caps along flattened curves.\n");
    for (name, path) in [
        ("circle", "d2ell 0 2 1 4 4"),
        ("ellipse", "d2ell 0 -2 1 5 1.5"),
        ("flat", "d2ell 0 0 0 3 0"),
        ("rounded", "d2rrect 0 -4 -2 8 5 1.5 1"),
        ("pill", "d2rrect 0 -3 -2 3 2 3 2"),
    ] {
        for (transform, world) in [
            ("local", ""),
            ("sheared", " 1 1 -0.25 1 2 3"),
            ("reflected", " -1 0 0 0.5 1 0"),
        ] {
            for (pattern, tol, cap, style, dashes) in [
                ("dash", "0.25", 0, "1 0", ""),
                ("dot", "0.0625", 1, "2 0.5", ""),
                ("round-cap", "0.75", 2, "3 -1.25", ""),
                ("odd", "0.25", 3, "5 0", " dashes 1 0.5 2"),
            ] {
                writeln!(s, "case widen-curve-dash-{name}-{transform}-{pattern}
{path}
d2widenstyle 0 1.125 {tol} 1 3 {cap} 0 3 {style}{world}{dashes}
end");
            }
        }
    }
    writeln!(s, "case widen-curve-dot-wrap-rounded-shear
d2rrect 0 -4.125 1.0 2.875 3.75 0.125 2.75
d2widenstyle 0 2.3 0.375 1 3 0 0 1 2 6.25 1 1 -0.25 1 2 3
end
case widen-curve-dot-wrap-ellipse-turn
d2ell 0 -1.0 1.125 1.0 5.25
d2widenstyle 0 5.5 0.75 1 3 0 1 3 2 -1.25 0 1 -1 0 0 1
end
case widen-curve-dot-wrap-ellipse-flip
d2ell 0 5.0 -4.625 1.75 1.0
d2widenstyle 0 2.3 0.25 1 3 1 2 3 2 3.0 -1 0 0 0.5 1 0
end
case widen-curve-dot-wrap-rounded-flip
d2rrect 0 3.75 5.0 11.75 14.5 1.25 1.25
d2widenstyle 0 5.5 0.125 1 3 3 1 3 2 -0.5 -1 0 0 0.5 1 0
d2widenstyle 0 5.5 0.125 1 3 3 1 3 2 -0.5625 -1 0 0 0.5 1 0
end");
    writeln!(s, "case widen-curve-minimum-chord-transition
d2ell 0 .1 .2 .4 .25
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 2 0 0 .5 0 0 dashes .0005 .0005
end
case widen-curve-minimum-rounded-transition
d2rrect 0 0 0 .7 .5 .1 .16
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 2 0 0 .5 0 0 dashes .0005 .0005
end
case widen-curve-minimum-rounded-inverse
d2rrect 0 0 0 .7 .5 .16 .16
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 .5 0 0 2 0 0 dashes .0005 .0005
end
case widen-curve-minimum-transition-before-cut
d2ell 0 .1 .2 .4 .25
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 1.7 0 0 0.5 0 0 dashes .0005 .0005
end
case widen-curve-minimum-transition-after-cut
d2ell 0 .1 .2 .4 .25
d2widenstyle 0 1 .25 0 3 1 0 3 5 0 2.2 0 0 0.75 0 0 dashes .0005 .0005
end
case widen-curve-minimum-flat-cap-small-width
d2ell 0 .1 .2 .4 .25
d2widenstyle 0 0.05 .25 0 0 0 0 3 5 0 2 0 0 0.5 0 0 dashes 0.01 0.01
end
case widen-curve-minimum-ellipse-shear
d2ell 0 0 0 .42 .22
d2widenstyle 0 .75 .125 1 3 0 0 3 5 0 1 .25 -.5 1 0 0 dashes .0005 .0015
end
case widen-curve-minimum-dot-reflection
d2ell 0 0 0 .42 .22
d2widenstyle 0 .75 .125 1 3 0 0 3 5 .0025 -1 .125 .25 1.5 3 -1 dashes 0 .005 .0125 .01
end");
    writeln!(s, "case widen-curve-minimum-dot-clamped-local
d2ell 0 0 0 .42 .22
d2widenstyle 0 .75 .125 1 3 0 0 3 5 .0025 1 0 0 1 0 0 dashes 0 .005 .0125 .01
end
case widen-curve-minimum-dot-clamped-world
d2rrect 0 -.1 -.3 .5 .42 .29 .1
d2widenstyle 0 .75 .125 1 3 3 0 3 5 .0025 .5 0 0 2 0 0 dashes 0 .005 .0125 .01
end");
    s
}

pub fn d2droundturn() -> String {
    let mut s = String::from("# kikizake suite d2droundturn: round joins at a stroke reversal.
");
    for (i, (slot, geom)) in [
        (0, "d2ell 0 5 5 4 0"), (0, "d2ell 0 5 5 0 4"),
        (1, "d2ell 0 5 5 4 2
d2xf 1 0 1 0 0 0 0 5"),
        (1, "d2ell 0 5 5 4 2
d2xf 1 0 0 0 0 1 5 0"),
        (1, "d2ell 0 5 5 4 2
d2xf 1 0 1 1 0 0 0 0"),
        (1, "d2ell 0 5 5 4 2
d2xf 1 0 1 0 1 0 0 5"),
        (1, "d2ell 0 5 5 4 2
d2xf 1 0 1 0 1e-8 0 0 5"),
        (1, "d2ell 0 5 5 4 2
d2xf 1 0 1 0 1e-5 0 0 5"),
    ].iter().enumerate() {
        for width in [1, 2, 6] {
            writeln!(s, "case turn-{i}-{width}
{geom}
d2widen {slot} {width}
d2target 16 12
d2drawg {slot} {width} 70 145 220 255
d2read
end");
        }
    }
    // Exact retraces and shallow turns on both sides of the reversal threshold.
    for (name, path, matrix, width) in [
        ("exact-open", "m -4 0 0 0 -2 0 -2 1 o", "1 0 0 1 7.125 6.25", 0.75),
        ("exact-closed", "m -4 0 0 0 -2 0 -2 1 z", "1.25 .375 -.5 .875 7.375 6.25", 2.5),
        ("exact-retrace", "m -4 0 0 0 -4 0 o", "0 1 -1 0 7.125 6.25", 5.0),
        ("within-positive", "m -4 0 0 0 -2 .00019 -2 1.00019 o", "1 0 0 1 7.125 6.25", 2.5),
        ("within-negative", "m -4 0 0 0 -2 -.00019 -2 .99981 o", "1 0 0 1 7.125 6.25", 2.5),
        ("outside-positive", "m -4 0 0 0 -2 .00021 -2 1.00021 o", "1 0 0 1 7.125 6.25", 2.5),
        ("outside-negative", "m -4 0 0 0 -2 -.00021 -2 .99979 o", "1 0 0 1 7.125 6.25", 2.5),
        ("reflected-closed", "m 4 0 0 0 2 .00021 2 1.00021 z", "-1 .125 .5 .75 7.125 6.75", 5.0),
        ("compressed-retrace", "m 4 0 0 0 4 -.00021 o", "1.5 .1875 0 .125 7.125 6.25", 0.75),
    ] {
        for aa in ["aliased", "per"] {
            writeln!(s, "case draw-round-reversal-{name}-{aa}
d2path 0 alt {path}
d2target 16 14
d2aa {aa}
d2xform {matrix}
d2drawgstyle 0 {width} 70 145 220 233 0 0 0 2 10 0 0
d2read
end");
        }
    }
    s
}
