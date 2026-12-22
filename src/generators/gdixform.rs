//! The xform suite: mapping modes, window / viewport extents and origins, the world transform,
//! LPtoDP / DPtoLP, and drawing through them.
use super::*;

/// a float with few bits (exact in decimal and in f32)
fn fl(r: &mut XorShift32, lo: i64, hi: i64) -> String {
    let v = r.range(lo * 8, hi * 8) as f64 / 8.0;
    format!("{v}")
}

/// 64 points as two calls of 32 (a case line holds at most 80 tokens, the runner 32 points)
fn grid(op: &str) -> String {
    let mut p = Vec::new();
    for y in [-7, -1, 0, 1, 2, 3, 5, 13] {
        for x in [-9, -2, -1, 0, 1, 4, 7, 100] {
            p.push(format!("{x} {y}"));
        }
    }
    format!("{op} 0 {}\n{op} 0 {}", p[..32].join(" "), p[32..].join(" "))
}

pub fn xform() -> String {
    let mut s = String::from("# kikizake suite xform: GDI mapping modes and world transforms (SPEC.md). Made by `kikizake gen xform`.\n");
    let mut r = XorShift32::new(0x7f0e_0000);
    // the defaults, and each mapping mode's extents
    writeln!(s, "case defaults\ndib 0 8 8 32\ngetmap 0\ngetxform 0\n{}\nend", grid("lptodp"));
    for m in 0..=9 {
        writeln!(s, "case mapmode-{m}\ndib 0 8 8 32\nmapmode 0 {m}\ngetmap 0\nwinext 0 10 20\nvpext 0 30 -40\ngetmap 0\nmapmode 0 1\ngetmap 0\nend");
    }
    // MM_ANISOTROPIC: the rounding of LPtoDP and DPtoLP over extents and origins
    for i in 0..120 {
        writeln!(s, "case aniso-{i}\ndib 0 8 8 32\nmapmode 0 8");
        let ext = |r: &mut XorShift32| if r.chance(6) { r.range(-20, 20) } else { *r.pick(&[1, 2, 3, 5, 7, -1, -3, 10, 100, 1000, 65536]) };
        writeln!(s, "winext 0 {} {}\nvpext 0 {} {}", ext(&mut r), ext(&mut r), ext(&mut r), ext(&mut r));
        if r.chance(2) {
            writeln!(s, "winorg 0 {} {}\nvporg 0 {} {}", r.range(-9, 9), r.range(-9, 9), r.range(-9, 9), r.range(-9, 9));
        }
        writeln!(s, "getmap 0\n{}\n{}\nend", grid("lptodp"), grid("dptolp"));
    }
    // MM_ISOTROPIC: the viewport adjusted to keep the aspect
    for i in 0..60 {
        writeln!(s, "case iso-{i}\ndib 0 8 8 32\nmapmode 0 7");
        let mut ext = || { let v = r.range(1, 300); if r.chance(4) { -v } else { v } };
        let (a, b, c, d) = (ext(), ext(), ext(), ext());
        if i % 2 == 0 {
            writeln!(s, "winext 0 {a} {b}\nvpext 0 {c} {d}");
        } else {
            writeln!(s, "vpext 0 {c} {d}\nwinext 0 {a} {b}");
        }
        writeln!(s, "getmap 0\n{}\nend", grid("lptodp"));
    }
    // offsets and scales
    for i in 0..40 {
        writeln!(s, "case scale-{i}\ndib 0 8 8 32\nmapmode 0 8\nwinext 0 {} {}\nvpext 0 {} {}", r.range(1, 50), r.range(1, 50), r.range(1, 50), r.range(1, 50));
        writeln!(s, "scalewin 0 {} {} {} {}\nscalevp 0 {} {} {} {}", r.range(-3, 5), r.range(-1, 5), r.range(-3, 5), r.range(-1, 5), r.range(-3, 5), r.range(-1, 5), r.range(-3, 5), r.range(-1, 5));
        writeln!(s, "offsetwin 0 {} {}\noffsetvp 0 {} {}\ngetmap 0\n{}\nend", r.range(-5, 5), r.range(-5, 5), r.range(-5, 5), r.range(-5, 5), grid("lptodp"));
    }
    // world transforms: GM_ADVANCED, set / modify / get, CombineTransform
    for i in 0..80 {
        writeln!(s, "case world-{i}\ndib 0 8 8 32");
        if i % 8 != 0 {
            writeln!(s, "gmode 0 2");
        }
        let x = |r: &mut XorShift32| format!("{} {} {} {} {} {}", fl(r, -3, 3), fl(r, -3, 3), fl(r, -3, 3), fl(r, -3, 3), fl(r, -20, 20), fl(r, -20, 20));
        writeln!(s, "setxform 0 {}\ngetxform 0", x(&mut r));
        if r.chance(2) {
            writeln!(s, "modxform 0 {} {}\ngetxform 0", r.range(1, 3), x(&mut r));
        }
        if r.chance(3) {
            writeln!(s, "mapmode 0 8\nwinext 0 {} {}\nvpext 0 {} {}", r.range(1, 9), r.range(1, 9), r.range(1, 9), r.range(1, 9));
        }
        writeln!(s, "{}\n{}\ngmode 0 1\ngetxform 0\nend", grid("lptodp"), grid("dptolp"));
    }
    for i in 0..60 {
        let x = |r: &mut XorShift32| format!("{} {} {} {} {} {}", fl(r, -4, 4), fl(r, -4, 4), fl(r, -4, 4), fl(r, -4, 4), fl(r, -99, 99), fl(r, -99, 99));
        writeln!(s, "case combinexform-{i}\ncombinexform {} {}\nend", x(&mut r), x(&mut r));
    }
    // drawing through a mapping: PatBlt, Rectangle and lines, scaled, mirrored, rotated
    for i in 0..60 {
        writeln!(s, "case draw-{i}\ndib 0 24 24 8\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000");
        match i % 3 {
            0 => writeln!(s, "mapmode 0 8\nwinext 0 {} {}\nvpext 0 {} {}\nvporg 0 {} {}", r.range(1, 4), r.range(1, 4), *r.pick(&[1, 2, 3, -1, -2]), *r.pick(&[1, 2, 3, -1, -2]), r.range(0, 24), r.range(0, 24)),
            1 => writeln!(s, "gmode 0 2\nsetxform 0 {} {} {} {} {} {}", *r.pick(&["1", "2", "0", "-1", "0.5", "1.5"]), *r.pick(&["0", "1", "-1", "0.5"]), *r.pick(&["0", "1", "-1", "0.5"]), *r.pick(&["1", "2", "0", "-1", "0.5", "1.5"]), r.range(0, 24), r.range(0, 24)),
            _ => writeln!(s, "winorg 0 {} {}\nvporg 0 {} {}", r.range(-5, 5), r.range(-5, 5), r.range(-5, 5), r.range(-5, 5)),
        }
        let (a, b) = (r.range(-6, 10), r.range(-6, 10));
        match r.range(0, 2) {
            0 => writeln!(s, "patblt 0 {a} {b} {} {} 0xf00021", r.range(-3, 8), r.range(-3, 8)),
            1 => writeln!(s, "rectangle 0 {a} {b} {} {}", a + r.range(-3, 8), b + r.range(-3, 8)),
            _ => writeln!(s, "moveto 0 {a} {b}\nlineto 0 {} {}", r.range(-6, 12), r.range(-6, 12)),
        }
        writeln!(s, "dump 0\nend");
    }
    // more MM_ISOTROPIC mappings, origins too (their own stream)
    let mut r = XorShift32::new(0x150_7e0d);
    for i in 0..40 {
        writeln!(s, "case isomore-{i}\ndib 0 8 8 32\nmapmode 0 7\nvpext 0 {} {}\nwinext 0 {} {}\nwinorg 0 {} {}\nvporg 0 {} {}\ngetmap 0\n{}\n{}\nend", r.range(-300, 300), r.range(-300, 300), r.range(-300, 300), r.range(-300, 300), r.range(-9, 9), r.range(-9, 9), r.range(-9, 9), r.range(-9, 9), grid("lptodp"), grid("dptolp"));
    }
    // ScaleWindowExtEx / ScaleViewportExtEx in MM_TEXT, a metric mode and MM_ISOTROPIC (their
    // own stream)
    let mut r = XorShift32::new(0x5ca1_e0de);
    for i in 0..24 {
        let mode = [1, 2, 7][i % 3];
        writeln!(s, "case scalemode-{i}\ndib 0 8 8 32\nmapmode 0 {mode}\nwinext 0 {} {}\nvpext 0 {} {}\ngetmap 0", r.range(1, 50), r.range(1, 50), r.range(1, 50), r.range(1, 50));
        writeln!(s, "scalewin 0 {} {} {} {}\ngetmap 0\nscalevp 0 {} {} {} {}\ngetmap 0\n{}\nend", r.range(-3, 5), r.range(-1, 5), r.range(-3, 5), r.range(-1, 5), r.range(-3, 5), r.range(-1, 5), r.range(-3, 5), r.range(-1, 5), grid("lptodp"));
    }
    // world transforms with window / viewport origins, a mapping too (their own stream)
    let mut r = XorShift32::new(0x0e1d_0c1a);
    for i in 0..40 {
        writeln!(s, "case worldorg-{i}\ndib 0 8 8 32\ngmode 0 2");
        writeln!(s, "setxform 0 {} {} {} {} {} {}", fl(&mut r, -3, 3), fl(&mut r, -3, 3), fl(&mut r, -3, 3), fl(&mut r, -3, 3), fl(&mut r, -20, 20), fl(&mut r, -20, 20));
        if i % 2 == 1 {
            writeln!(s, "mapmode 0 8\nwinext 0 {} {}\nvpext 0 {} {}", r.range(1, 9), r.range(1, 9), *r.pick(&[1, 2, 3, 5, 7, -1, -3]), *r.pick(&[1, 2, 3, 5, 7, -1, -3]));
        }
        writeln!(s, "winorg 0 {} {}\nvporg 0 {} {}\ngetmap 0\n{}\n{}\nend", r.range(-9, 9), r.range(-9, 9), r.range(-9, 9), r.range(-9, 9), grid("lptodp"), grid("dptolp"));
    }
    // GM_COMPATIBLE asked over a world transform: is the mode still GM_ADVANCED afterwards
    for i in 0..4 {
        let w = ["2 0 0 1 3 -2", "1 0.5 0 1 0 0", "1 0 0 1 0.5 0.25", "-1 0 0 1 0 0"][i];
        writeln!(s, "case gmodeback-{i}\ndib 0 8 8 32\ngmode 0 2\nsetxform 0 {w}\ngmode 0 1\ngmode 0 2\ngmode 0 1\ngetxform 0\n{}\nmodxform 0 1 1 0 0 1 0 0\ngmode 0 1\ngmode 0 1\nend", grid("lptodp"));
    }
    // lines whose ends fall between pixels: a 1/16 window over whole viewport units, so each
    // logical unit is 1/16 pixel (28.4 exactly), and a few coarser fractions (their own stream)
    let mut r = XorShift32::new(0x0f7a_c11e);
    for i in 0..48 {
        writeln!(s, "case fracline-{i}\ndib 0 24 24 8\npen 0 0 1 #ffffff\nmapmode 0 8");
        let (we, ve) = [((16, 16), (1, 1)), ((16, 16), (-1, 1)), ((16, 16), (1, -1)), ((8, 4), (1, 1)), ((4, 2), (1, 1)), ((3, 5), (1, 1))][i % 6];
        writeln!(s, "winext 0 {} {}\nvpext 0 {} {}\nvporg 0 12 12", we.0, we.1, ve.0, ve.1);
        let mut p = || (r.range(-10 * we.0 as i64, 10 * we.0 as i64), r.range(-10 * we.1 as i64, 10 * we.1 as i64));
        let (a, b, c) = (p(), p(), p());
        writeln!(s, "moveto 0 {} {}\nlineto 0 {} {}\nlineto 0 {} {}\ndump 0\nend", a.0, a.1, b.0, b.1, c.0, c.1);
    }
    // lines through a GM_ADVANCED world transform: 1/16 scales (ends in 28.4) with a cosmetic
    // pen, and whole scales with a pen of width 1 (does its width scale?); lines that leave the
    // surface with their ends between pixels (their own stream)
    let mut r = XorShift32::new(0x0adf_11e5);
    for i in 0..48 {
        writeln!(s, "case fraclineadv-{i}\ndib 0 24 24 8\npen 0 0 {} #ffffff\ngmode 0 2", if i < 32 { 0 } else { 1 });
        if i < 32 {
            let (sx, sy) = [(1, 1), (-1, 1), (1, -1), (-1, -1)][i % 4];
            let sh = if i % 8 < 4 { "0 0" } else { "0.03125 -0.015625" };
            writeln!(s, "setxform 0 {} {sh} {} 12 12", f64::from(sx) / 16.0, f64::from(sy) / 16.0);
            let mut p = || (r.range(-160, 160), r.range(-160, 160));
            let (a, b, c) = (p(), p(), p());
            writeln!(s, "moveto 0 {} {}\nlineto 0 {} {}\nlineto 0 {} {}\ndump 0\nend", a.0, a.1, b.0, b.1, c.0, c.1);
        } else {
            let w = ["2 0 0 2 3 3", "1.5 0 0 1.5 2 2", "3 0 0 1 1 1", "1 0 0 3 1 1", "2 1 0 1 0 0", "1 0 0 0.5 4 4", "0.5 0 0 0.5 9 9", "1 1 -1 1 12 0"][i % 8];
            writeln!(s, "setxform 0 {w}");
            let mut p = || (r.range(0, 9), r.range(0, 9));
            let (a, b) = (p(), p());
            writeln!(s, "moveto 0 {} {}\nlineto 0 {} {}\ndump 0\nend", a.0, a.1, b.0, b.1);
        }
    }
    for i in 0..24 {
        writeln!(s, "case fracclip-{i}\ndib 0 24 24 8\npen 0 0 1 #ffffff\nmapmode 0 8\nwinext 0 {} {}\nvpext 0 {} 1\nvporg 0 12 12", [16, 4, 1][i % 3], [16, 4, 4][i % 3], [1, 1, -2][i % 3]);
        let k = [16, 4, 1][i % 3];
        let (a, b) = ((r.range(-30 * k, 30 * k), r.range(-10 * k, 10 * k)), (r.range(-10 * k, 10 * k), r.range(-10 * k, 10 * k)));
        writeln!(s, "moveto 0 {} {}\nlineto 0 {} {}\ndump 0\nend", a.0, a.1, b.0, b.1);
    }
    // 28.4 diagonals along diamond edges (x - y or x + y half a pixel off), through a 1/16
    // GM_ADVANCED world, cosmetic pen (their own stream)
    let mut r = XorShift32::new(0x0d1a_9011);
    for i in 0..24 {
        let (sx, sy) = [(1, 1), (-1, -1), (1, -1), (-1, 1)][i % 4];
        let a = (r.range(-120, 120), r.range(-120, 120));
        // (the start's x - y, or x + y for the other diagonal, is 8 mod 16)
        let a = if sx == sy { (a.0, a.0 - 8 - 16 * r.range(-7, 7)) } else { (a.0, -a.0 + 8 + 16 * r.range(-7, 7)) };
        let k = r.range(4, 60);
        writeln!(s, "case diagline-{i}\ndib 0 24 24 8\npen 0 0 0 #ffffff\ngmode 0 2\nsetxform 0 0.0625 0 0 0.0625 12 12\nmoveto 0 {} {}\nlineto 0 {} {}\nlineto 0 {} {}\ndump 0\nend", a.0, a.1, a.0 + sx * k, a.1 + sy * k, a.0 + sx * k + 20, a.1 + sy * k - 9);
    }
    // GM_COMPATIBLE lines with ends between pixels through a mapping that mirrors and
    // magnifies an axis, both ends on the surface, both ways (their own stream)
    let mut r = XorShift32::new(0x0f1a_e3a2);
    for i in 0..48 {
        // (the mirrored magnifying axis, the other one shrinking to fractions; the last pair
        // mirrors and magnifies both by 3/2)
        let ((wx, vx), (wy, vy)): ((i64, i64), (i64, i64)) = [((1, -2), (4, 1)), ((1, -3), (3, 2)), ((2, -3), (4, 1)), ((4, -5), (5, 2)), ((4, 1), (1, -2)), ((3, 2), (1, -3)), ((4, 1), (2, -3)), ((2, -3), (2, -3))][i % 8];
        writeln!(s, "case fracmirror-{i}\ndib 0 24 24 8\npen 0 0 1 #ffffff\nmapmode 0 8\nwinext 0 {wx} {wy}\nvpext 0 {vx} {vy}\nvporg 0 12 12");
        // (logical ranges keeping the device point within 10 pixels of the origin)
        let (kx, ky) = (10 * wx / vx.abs(), 10 * wy / vy.abs());
        let mut p = || (r.range(-kx, kx), r.range(-ky, ky));
        let (a, b) = (p(), p());
        writeln!(s, "moveto 0 {} {}\nlineto 0 {} {}\ndump 0\nend", a.0, a.1, b.0, b.1);
    }
    // PatBlt with a ROP that reads the destination, through a shearing and a rotating world
    // (GDI.MAP.DRAW)
    for (i, (w, rop)) in [("1 0.5 0 1 6 4", "0x5a0049"), ("1 0.5 0 1 6 4", "0x550009"), ("1 1 -1 1 12 2", "0x5a0049"), ("1 1 -1 1 12 2", "0x550009")].iter().enumerate() {
        writeln!(s, "case patrop-{i}\ndib 0 24 24 8\nfill 0 7\nbrush 0 solid #ff0000\ngmode 0 2\nsetxform 0 {w}\npatblt 0 1 1 7 6 {rop}\ndump 0\nend");
    }
    s
}

/// the penline suite: lines and points under a pen of width 1 its transform stretches (apart from
/// xform, whose API recording a longer output overruns)
pub fn penline() -> String {
    let mut s = String::from("# kikizake suite penline: lines a transform's stretched GDI pen draws (SPEC.md). Made by `kikizake gen penline`.\n");
    stretched_pens(&mut s, &mut String::new());
    s
}

/// the penrect suite: rectangles that pen outlines
pub fn penrect() -> String {
    let mut s = String::from("# kikizake suite penrect: rectangles a transform's stretched GDI pen outlines (SPEC.md). Made by `kikizake gen penrect`.\n");
    stretched_pens(&mut String::new(), &mut s);
    // rectangles whose sharp corners' miters end near ten half widths of the pen
    for (i, world) in MITER_LIMIT.into_iter().enumerate() {
        writeln!(s, "case miterlimit-{i}\n{}", corner_rectangle(world));
    }
    // sides that leave the pen exactly halfway between two sixteenths of a pixel
    for (i, world) in SIDE_HALVES.into_iter().enumerate() {
        writeln!(s, "case sidehalf-{i}\n{}", corner_rectangle(world));
    }
    s
}

/// the lines and the rectangles of three streams: the pen's rule was found on the first and tested
/// on the others
fn stretched_pens(lines: &mut String, rectangles: &mut String) {
    stretched_stream(lines, rectangles, 0x57e7_c4ed, 0..120, 0..60);
    stretched_stream(lines, rectangles, 0x3c6e_f372, 120..240, 60..240);
    stretched_stream(lines, rectangles, 0x1b87_3593, 240..360, 240..480);
}

/// worlds in quarter steps that put a rectangle's sharp corners 4.4 to 5.3 units from its own
const MITER_LIMIT: [[i64; 4]; 105] = [
    [-8, -4, -5, -2], [-4, -8, -3, -5], [-4, -8, 3, 5], [-3, -5, 4, 8], [-7, 14, 5, -9], [7, 14, -5, -9],
    [9, 5, 14, 7], [14, 7, -9, -4], [-14, -11, -2, -2], [-3, -14, 0, -2], [-2, 0, -14, 3], [0, -2, -3, 14],
    [2, 0, 14, 3], [14, 11, 2, 2], [-6, -6, 13, 12], [3, -3, -14, 12], [6, 0, 13, -1], [-14, -6, -13, -5],
    [13, 5, 14, 6], [13, 8, -14, -8], [-9, 11, -10, 13], [10, 13, -9, -11], [-4, -9, -3, -8], [5, 9, 5, 8],
    [3, -1, -11, 2], [4, 5, -10, -14], [10, -14, -4, 5], [-10, 5, -7, 3], [-5, -10, 4, 7], [3, 7, 5, 10],
    [7, -4, -10, 5], [7, -3, -10, 5], [10, 5, -7, -3], [10, 5, 7, 4], [-13, -3, 11, 2], [-4, -13, -2, -5],
    [-4, -13, 2, 5], [-8, 9, 4, -4], [-4, 0, 9, -1], [1, 9, 0, 4], [1, 6, 1, 11], [-14, 2, 4, -1],
    [-4, 1, 14, -2], [-1, -4, -2, -14], [14, 2, -4, -1], [-10, 4, -11, 5], [-6, 11, -6, 10],
    [6, -10, 6, -11], [-9, -8, -12, -10], [-8, -9, -10, -12], [-6, -1, -8, -2], [-5, -6, 6, 8],
    [-2, 6, 2, -8], [-1, -9, -2, -12], [2, -8, 1, -6], [5, 6, 6, 8], [6, 12, 5, 9], [8, -2, 6, -2],
    [8, 2, 6, 2], [9, 4, -12, -6], [1, 2, -10, -14], [1, 1, 10, 6], [6, -10, -1, 1], [1, -13, -1, 7],
    [13, 1, 7, 1], [13, 12, 7, 6], [-2, -4, -5, -13], [-5, -13, -4, -12], [1, 11, 2, 14], [-12, 11, -6, 6],
    [-10, 3, -5, 1], [-7, 14, 4, -7], [-5, 2, -10, 5], [-4, 7, -7, 14], [-3, 7, 5, -14], [-1, -6, -1, -3],
    [0, 5, -1, -10], [2, -7, -5, 14], [3, 6, 5, 12], [5, -8, 3, -4], [6, 4, 12, 7], [7, 10, -4, -5],
    [14, 13, 7, 7], [3, 9, 4, 10], [9, 2, -7, -1], [5, 13, -4, -9], [-6, 4, -7, 4], [4, -14, 4, -12],
    [-7, -4, -12, -6], [10, 9, 13, 11], [-4, -3, -14, -9], [4, 14, -1, -2], [5, 4, -14, -10],
    [-6, 3, 14, -8], [-1, 7, 0, 3], [7, 6, -3, -3], [11, 6, -14, -7], [-5, -1, 9, 1], [6, 8, -9, -13],
    [12, 1, -5, 0], [-3, 5, -3, 6], [10, 3, 12, 3], [1, -2, -3, 10], [1, -14, -1, 8], [-4, -3, -7, -6],
];

/// worlds in quarter steps where which way a half rounds shows on a rectangle's sides
const SIDE_HALVES: [[i64; 4]; 45] = [
    [-10, 2, 13, 4], [10, 11, 6, 6], [6, -1, 0, 13], [14, 1, 5, 10], [6, -1, 0, -13], [-6, 8, -12, 13],
    [4, -12, 6, -6], [14, 5, 5, 5], [9, -7, 7, -7], [-3, 4, -12, 13], [3, 2, -14, 13], [9, -9, 7, -10],
    [6, -6, 0, -12], [-2, 3, 6, -6], [10, 5, 14, 5], [3, 3, -3, 14], [2, -1, 6, 14], [-1, -14, 0, -6],
    [12, -2, 14, 14], [4, -1, 1, -14], [6, 6, -14, 10], [4, 3, -5, -14], [-6, -12, -7, -6], [6, 3, -14, 14],
    [-5, 5, -7, 5], [-5, -7, 3, 7], [-10, -10, 9, 0], [6, 3, -14, 14], [14, 14, -13, 2], [4, -1, 13, -14],
    [13, 13, -3, -10], [14, -2, 9, 3], [-9, -9, -13, -2], [-8, 14, -3, 6], [5, -1, -2, -14],
    [12, -14, -4, -12], [12, -14, 4, 12], [-8, -8, -12, -6], [12, 14, 13, 14], [13, 13, 9, 14],
    [-14, -6, -13, -13], [-2, 1, 10, -2], [-4, -8, 12, 6], [6, 4, 12, 1], [-5, 14, -6, 14],
];

/// a rectangle of two units a side in the middle of a surface, through a world of quarter steps
fn corner_rectangle([a, b, c, d]: [i64; 4]) -> String {
    let q = quarters;
    // (whole pixels: the world's own steps say where between pixels the corners fall)
    let at = |x: i64, y: i64| 24i64.saturating_sub(x.saturating_add(y).div_euclid(4));
    format!("dib 0 48 48 4\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000\ngmode 0 2\nsetxform 0 {} {} {} {} {} {}\nrectangle 0 0 0 2 2\ndump 0\nend", q(a), q(b), q(c), q(d), at(a, c), at(b, d))
}

/// a world of quarter steps that has an inverse and takes a unit along an axis past √2 pixels
fn stretches([a, b, c, d]: [i64; 4]) -> bool {
    let length2 = |x: i64, y: i64| x.saturating_mul(x).saturating_add(y.saturating_mul(y));
    a.saturating_mul(d) != b.saturating_mul(c) && length2(a, b).max(length2(c, d)) > 32
}

fn quarters(v: i64) -> f64 {
    i32::try_from(v).map_or(f64::NAN, f64::from) / 4.0
}

/// a pen of width 1 stretched past a cosmetic line (GDI.MAP.DRAWADV), its two segments drawn one
/// after the other: worlds of quarter steps, and mappings, whose x grows past √2
fn stretched_stream(lines: &mut String, rectangles: &mut String, seed: u32, line_cases: std::ops::Range<i32>, rectangle_cases: std::ops::Range<i32>) {
    let mut r = XorShift32::new(seed);
    for i in line_cases {
        writeln!(lines, "case stretch-{i}\ndib 0 24 24 4\npen 0 0 1 #ffffff");
        // (the logical range that keeps most of the line on the surface)
        let (kx, ky) = if i % 2 == 0 {
            let w = loop {
                let w = [r.range(-14, 14), r.range(-14, 14), r.range(-14, 14), r.range(-14, 14)];
                // (invertible, and past √2 quarters on an axis)
                if stretches(w) {
                    break w;
                }
            };
            let q = quarters;
            writeln!(lines, "gmode 0 2\nsetxform 0 {} {} {} {} {} {}", q(w[0]), q(w[1]), q(w[2]), q(w[3]), q(r.range(40, 56)), q(r.range(40, 56)));
            let reach = |a: i64, b: i64| 24i64.div_euclid(a.saturating_abs().max(b.saturating_abs()).max(3));
            (reach(w[0], w[1]), reach(w[2], w[3]))
        } else {
            let (wx, vx): (i64, i64) = *r.pick(&[(2, 3), (1, 2), (3, 5), (2, 5), (1, 3), (2, 7), (1, 4)]);
            let (wy, vy): (i64, i64) = *r.pick(&[(8, 1), (4, 1), (3, 1), (2, 1), (3, 2), (1, 1), (4, 5), (2, 3), (1, 2), (1, 3)]);
            // (the logical units in 11 pixels)
            let reach = |w: i64, v: i64| w.saturating_mul(11).checked_div(v).unwrap_or(0);
            let (kx, ky) = (reach(wx, vx), reach(wy, vy));
            let (vx, vy) = (if r.chance(2) { vx } else { vx.saturating_neg() }, if r.chance(2) { vy } else { vy.saturating_neg() });
            writeln!(lines, "mapmode 0 8\nwinext 0 {wx} {wy}\nvpext 0 {vx} {vy}\nvporg 0 12 12");
            (kx, ky)
        };
        let mut p = || (r.range(kx.saturating_neg(), kx), r.range(ky.saturating_neg(), ky));
        let (a, b, c) = (p(), p(), p());
        writeln!(lines, "moveto 0 {} {}\nlineto 0 {} {}\ndump 0\nlineto 0 {} {}\ndump 0\nend", a.0, a.1, b.0, b.1, c.0, c.1);
    }
    // a rectangle outlined with such a pen through a rotating or shearing world
    for i in rectangle_cases {
        let w = loop {
            let w = [r.range(-10, 10), r.range(-10, 10), r.range(-10, 10), r.range(-10, 10)];
            if stretches(w) && (w[1], w[2]) != (0, 0) {
                break w;
            }
        };
        let q = quarters;
        writeln!(rectangles, "case stretchrect-{i}\ndib 0 24 24 4\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000\ngmode 0 2\nsetxform 0 {} {} {} {} {} {}", q(w[0]), q(w[1]), q(w[2]), q(w[3]), q(r.range(40, 56)), q(r.range(40, 56)));
        let (a, b) = ((r.range(-4, 0), r.range(-4, 0)), (r.range(1, 5), r.range(1, 5)));
        writeln!(rectangles, "rectangle 0 {} {} {} {}\ndump 0\nend", a.0, a.1, b.0, b.1);
    }
}
