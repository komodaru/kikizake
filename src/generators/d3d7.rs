//! The d3d7 suite's case generator: Direct3D 1, 2, 3 and 7 through DirectDraw.
use super::*;

pub const DEVS: &[&str] = &["rgb", "hal", "tnl", "ref", "mmx", "ramp", "null"];
pub const VERSIONS: &[u32] = &[1, 2, 3, 7];

/// a triangle line: color(s) and three vertices in 16ths of a pixel
fn tri(r: &mut XorShift32, w: i64, h: i64, gouraud: bool) -> String {
    let mut c = format!("{:#x}", 0xff00_0000 | (r.next() & 0xffffff));
    if gouraud {
        for _ in 0..2 {
            write!(c, "/{:#x}", 0xff00_0000 | (r.next() & 0xffffff));
        }
    }
    let mut l = format!("d3dtri {c}");
    for _ in 0..3 {
        // (mostly on a quarter-pixel grid, some anywhere in 16ths, some past the target)
        let (x, y) = if r.chance(4) { (r.range(-40, w * 16 + 40), r.range(-40, h * 16 + 40)) } else { (r.range(-1, w * 4 + 1) * 4, r.range(-1, h * 4 + 1) * 4) };
        write!(l, " {x} {y}");
    }
    l
}

pub fn d3d7() -> String {
    let mut s = String::from("# kikizake suite d3d7: Direct3D 1, 2, 3 and 7 (immediate mode through DirectDraw; SPEC.md). Made by `kikizake gen d3d7`.\n");
    let mut r = XorShift32::new(0x00d3_d007);
    for v in VERSIONS {
        writeln!(s, "case enum-{v}\nd3d {v}\nd3denum caps\nend");
    }
    // which devices each version makes, on which targets
    for v in VERSIONS {
        for d in DEVS {
            for (f, z) in [("565", ""), ("32", ""), ("565", " z16"), ("32", " z16"), ("32", " z24"), ("32", " z32")] {
                writeln!(s, "case dev-{v}-{d}-{f}{}\nd3d {v}\nd3ddev {d} {f} 8 4{z}\nend", z.replace(' ', "-"));
            }
        }
        for f in ["555", "24", "8"] {
            writeln!(s, "case dev-{v}-rgb-{f}\nd3d {v}\nd3ddev rgb {f} 8 4\nend");
        }
    }
    // render states: the defaults, without and with a z-buffer, then what a set leaves
    for v in [2, 3, 7] {
        for z in ["", " z16"] {
            writeln!(s, "case rs-{v}{}\nd3d {v}\nd3ddev rgb 565 8 4{z}", z.replace(' ', "-"));
            for st in 0..=160 {
                writeln!(s, "d3drs get {st}");
            }
            writeln!(s, "end");
        }
        writeln!(s, "case rsset-{v}\nd3d {v}\nd3ddev rgb 565 8 4");
        for st in [7, 8, 9, 14, 15, 16, 19, 20, 22, 23, 24, 25, 26, 27, 28, 29, 34, 36, 37, 38, 48, 52, 53, 56, 128, 136, 137, 139, 140, 141, 145, 146] {
            let val = *r.pick(&[0u32, 1, 2, 3, 4, 0x80, 0xffff_ffff]);
            writeln!(s, "d3drs set {st} {val:#x}\nd3drs get {st}");
        }
        writeln!(s, "end");
    }
    // Clear: every value of each channel into 1-pixel rectangles of each target format
    for v in [2, 3, 7] {
        for f in ["565", "555", "32", "24"] {
            writeln!(s, "case clear-{v}-{f}\nd3d {v}\nd3ddev rgb {f} 64 12");
            for ch in 0..3u32 {
                for val in 0..256u32 {
                    let (x, y) = (val % 64, ch * 4 + val / 64);
                    writeln!(s, "d3dclear {:#x} {x} {y} {} {}", 0xff00_0000 | val << (8 * (2 - ch)), x + 1, y + 1);
                }
            }
            writeln!(s, "d3ddump\nend");
        }
        writeln!(s, "case clearalpha-{v}\nd3d {v}\nd3ddev rgb 32 16 1\nd3dfill 3");
        for x in 0..16u32 {
            writeln!(s, "d3dclear {:#x} {x} 0 {} 1", (x * 17) << 24 | 0x123456, x + 1);
        }
        writeln!(s, "d3ddump\nend");
        writeln!(s, "case clearrects-{v}\nd3d {v}\nd3ddev rgb 32 16 8\nd3dfill 1\nd3dclear 0xff102030 2 2 6 5\nd3dclear 0xff405060 -2 -2 3 3\nd3dclear 0xff708090 14 6 20 12\nd3dclear 0xffa0b0c0 5 5 5 7\nd3dclear 0xffd0e0f0 7 3 4 6\nd3ddump\nend");
    }
    // the z-buffer's values for z = 0, 1/1000, ..., 1 (version 7)
    for z in ["z16", "z24", "z32"] {
        writeln!(s, "case clearz-{z}\nd3d 7\nd3ddev rgb 32 64 16 {z}");
        for m in 0..=1000u32 {
            let (x, y) = (m % 64, m / 64);
            writeln!(s, "d3dclear 0xff000000 z {m} {x} {y} {} {}", x + 1, y + 1);
        }
        writeln!(s, "d3dzdump\nend");
    }
    // triangles: which pixels each covers (flat color, culling off)
    for i in 0..160 {
        let v = *r.pick(&[7, 7, 7, 3, 2]);
        let f = *r.pick(&["32", "32", "565", "555", "24"]);
        let (w, h) = (r.range(4, 24), r.range(3, 16));
        writeln!(s, "case tri-{i}\nd3d {v}\nd3ddev rgb {f} {w} {h}\nd3drs set 22 1\nd3dclear 0xff000000");
        for _ in 0..r.range(1, 3) {
            writeln!(s, "{}", tri(&mut r, w, h, false));
        }
        writeln!(s, "d3ddump\nend");
    }
    // Gouraud shading, flat shading (the first vertex's color), dithering
    for i in 0..24 {
        let v = *r.pick(&[7, 3, 2]);
        let f = *r.pick(&["32", "565"]);
        let extra = match i % 4 {
            0 => "\nd3drs set 9 1",
            1 => "\nd3drs set 26 1",
            _ => "",
        };
        writeln!(s, "case shade-{i}\nd3d {v}\nd3ddev rgb {f} 16 12\nd3drs set 22 1{extra}\nd3dclear 0xff000000\n{}\nd3ddump\nend", tri(&mut r, 16, 12, true));
    }
    // culling: each mode and winding
    for v in [2, 3, 7] {
        for (m, cull) in ["", "\nd3drs set 22 1", "\nd3drs set 22 2", "\nd3drs set 22 3"].iter().enumerate() {
            writeln!(s, "case cull-{v}-{}\nd3d {v}\nd3ddev rgb 32 8 8{cull}\nd3dclear 0xff000000\nd3dtri 0xffff0000 0 0 128 0 0 128\nd3dtri 0xff00ff00 128 128 128 0 0 128\nd3ddump\nend", m);
        }
    }
    // alpha blending (SRCALPHA, INVSRCALPHA) of a flat color over known pixels, each alpha
    for a in (0..=255u32).step_by(5) {
        let v = *r.pick(&[7, 3]);
        writeln!(s, "case blend-{a}\nd3d {v}\nd3ddev rgb 32 16 8\nd3drs set 22 1\nd3dfill {}\nd3drs set 27 1\nd3drs set 19 5\nd3drs set 20 6\nd3dtri {:#x} -16 -16 600 -16 -16 600\nd3ddump\nend", a + 1, a << 24 | (r.next() & 0xffffff));
    }
    // the z test: a nearer triangle over a farther one and the other way round
    for v in [3, 7] {
        for z in ["z16", "z32"] {
            writeln!(s, "case ztest-{v}-{z}\nd3d {v}\nd3ddev rgb 32 16 8 {z}\nd3drs set 22 1\nd3drs set 7 1\nd3dclear 0xff000000 z 1000\nd3dtri 0xffff0000 0 0 256 0 0 128 z 600\nd3dtri 0xff00ff00 0 0 256 128 0 128 z 300\nd3dtri 0xff0000ff 0 0 256 0 256 128 z 450\nd3ddump\nd3dzdump\nend");
        }
    }
    // the same windings with no pixel center near an edge (1/4 px off the grid)
    for v in [2, 3, 7] {
        for (m, cull) in ["", "\nd3drs set 22 1", "\nd3drs set 22 2", "\nd3drs set 22 3"].iter().enumerate() {
            writeln!(s, "case cullin-{v}-{}\nd3d {v}\nd3ddev rgb 32 8 8{cull}\nd3dclear 0xff000000\nd3dtri 0xffff0000 4 4 116 4 4 116\nd3dtri 0xff00ff00 116 116 116 4 4 116\nd3ddump\nend", m);
        }
    }
    // the z test with triangles covering the whole target, each order of z
    for v in [3, 7] {
        for z in ["z16", "z32"] {
            for (i, (a, b)) in [(600, 300), (300, 600), (500, 500)].iter().enumerate() {
                writeln!(s, "case zcover-{v}-{z}-{i}\nd3d {v}\nd3ddev rgb 32 8 4 {z}\nd3drs set 22 1\nd3drs set 7 1\nd3dclear 0xff000000 z 1000\nd3dtri 0xffff0000 -16 -16 600 -16 -16 600 z {a}\nd3dtri 0xff00ff00 -16 -16 600 -16 -16 600 z {b}\nd3ddump\nd3dzdump\nend");
            }
        }
    }
    // the z a triangle writes: every 7/1000 from 0 to 1 (and 1)
    for z in ["z16", "z32"] {
        writeln!(s, "case zsweep-{z}\nd3d 7\nd3ddev rgb 32 2 1 {z}\nd3drs set 22 1\nd3drs set 7 1");
        for m in (0..=1000).step_by(7).chain([1000]) {
            writeln!(s, "d3dclear 0xff000000 z 1000\nd3dtri 0xffff0000 -16 -16 600 -16 -16 600 z {m}\nd3dzdump");
        }
        writeln!(s, "end");
    }
    // a z test other than LESSEQUAL, other blend factors, blending and dithering on 16 bits
    writeln!(s, "case zfunc\nd3d 7\nd3ddev rgb 32 8 4 z16\nd3drs set 22 1\nd3drs set 7 1\nd3drs set 23 2\nd3dclear 0xff000000 z 500\nd3dtri 0xffff0000 -16 -16 600 -16 -16 600 z 500\nd3ddump\nend");
    writeln!(s, "case blendone\nd3d 7\nd3ddev rgb 32 8 4\nd3drs set 22 1\nd3dfill 7\nd3drs set 27 1\nd3drs set 19 2\nd3drs set 20 2\nd3dtri 0x80402010 -16 -16 600 -16 -16 600\nd3ddump\nend");
    writeln!(s, "case blend565\nd3d 7\nd3ddev rgb 565 8 4\nd3drs set 22 1\nd3dfill 9\nd3drs set 27 1\nd3drs set 19 5\nd3drs set 20 6\nd3dtri 0x80c08040 -16 -16 600 -16 -16 600\nd3ddump\nend");
    writeln!(s, "case dither565\nd3d 7\nd3ddev rgb 565 8 4\nd3drs set 22 1\nd3drs set 9 1\nd3drs set 26 1\nd3dtri 0xff837261 -16 -16 600 -16 -16 600\nd3ddump\nend");
    // Clear of the z-buffer without one
    writeln!(s, "case clearnoz\nd3d 7\nd3ddev rgb 32 8 4\nd3dclear 0xff102030 z 500\nd3ddump\nend");
    // drawing on the HAL
    writeln!(s, "case haldraw\nd3d 7\nd3ddev hal 32 8 4\nd3dclear 0xff102030\nd3dtri 0xffff0000 4 4 132 4 4 132\nd3ddump\nend");
    // without a device
    writeln!(s, "case nodev\nd3denum\nd3ddev rgb 32 8 4\nd3drs get 7\nd3dclear 0\nd3dtri 0 0 0 1 1 2 2\nd3ddump\nend");
    writeln!(s, "case nodevice\nd3d 7\nd3drs get 7\nd3dclear 0\nd3dtri 0 0 0 1 1 2 2\nd3ddump\nend");
    // version 1 has no render states, Clear or DrawPrimitive here
    writeln!(s, "case v1\nd3d 1\nd3ddev rgb 32 8 4\nd3drs get 7\nd3dclear 0\nd3ddump\nend");
    viewport_cases(&mut s);
    line_alpha_cases(&mut s);
    // states past the documented ones last (Windows may not check them)
    for v in [2, 3, 7] {
        writeln!(s, "case rs-high-{v}\nd3d {v}\nd3ddev rgb 565 8 4");
        for st in 161..=255 {
            writeln!(s, "d3drs get {st}");
        }
        writeln!(s, "end");
    }
    s
}

fn line_alpha_cases(s: &mut String) {
    for (name, commands) in [
        ("rgb-blend", "d3d 7\nd3ddev rgb 32 17 17\nd3drs set 22 1\nd3drs set 9 2\nd3drs set 16 1\nd3drs set 27 1\nd3drs set 19 5\nd3drs set 20 6\nd3dclear 0xff000000\nd3dline 0x00ff0000/0xffff0000 16 64 240 64\nd3ddump"),
        ("mmx-alpha-test", "d3d 7\nd3ddev mmx 32 17 17\nd3drs set 22 1\nd3drs set 9 2\nd3drs set 16 1\nd3drs set 15 1\nd3drs set 24 18\nd3drs set 25 5\nd3dclear 0xff000000\nd3dline 0x00ff0000/0xffff0000 16 64 240 64\nd3ddump"),
        ("rgb-v3-diagonal", "d3d 3\nd3ddev rgb 32 17 17\nd3drs set 22 1\nd3drs set 9 2\nd3drs set 16 1\nd3drs set 27 1\nd3drs set 19 5\nd3drs set 20 6\nd3dclear 0xff000000\nd3dline 0x00ff0000/0xffff0000 16 16 240 240\nd3ddump"),
        ("rgb-guard-blend-and-test", "d3d 7\nd3ddev rgb 32 19 8\nd3drs set 22 1\nd3drs set 9 2\nd3drs set 27 1\nd3drs set 19 5\nd3drs set 20 6\nd3drs set 15 1\nd3drs set 24 252\nd3drs set 25 5\nd3dclear 0xff000000\nd3dviewport 0 1 16 6\nd3dline 0x00ff0000/0xffff0000 16777207 68 -65537 68\nd3ddump"),
    ] {
        writeln!(s, "case line-interpolated-alpha-{name}
{commands}
end");
    }
}

fn viewport_cases(s: &mut String) {
    for dev in ["rgb", "mmx", "hal", "tnl"] {
        writeln!(s, "case viewport-{dev}\nd3d 7\nd3dviewport 0 0 1 1\nd3ddev {dev} 32 8 6 z16\nd3drs set 22 1\nd3drs set 9 1\nd3dclear 0x00020509 z 1000\nd3dviewport 2 1 4 3\nd3dclear 0x0072c53b z 501 0 2 4 6\nd3ddump\nd3dzdump\nd3dtri 0x0074d116 10 32 114 25 40 87 z 250\nd3ddump\nd3dzdump\nd3dviewport 3 2 4 3\nd3dclear 0x002060a0 4 0 8 3\nd3ddump\nd3dviewport 0 0 8 6\nd3dclear 0x00102030\nd3ddump\nd3dviewport 2 1 4 3\nd3ddev {dev} 32 8 6 z16\nd3dclear 0x00405060 z 750\nd3ddump\nd3dzdump\nend");
    }
    writeln!(s, "case viewport-version-two\nd3d 2\nd3ddev rgb 32 8 6\nd3dviewport 2 1 4 3\nd3dclear 0x00405060\nd3ddump\nend");
    writeln!(s, "case viewport-rgb-strokes\nd3d 7\nd3ddev rgb 32 11 9\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0x00020509\nd3dviewport 2 2 6 4\nd3dline 0x0074d116/0x001020b0 12 38 145 87\nd3ddump\nd3drs set 8 1\nd3dtri 0x0074d116/0x001020b0/0x00cb6213 41 42 164 17 142 127\nd3ddump\nd3drs set 8 2\nd3dtri 0x0074d116/0x001020b0/0x00cb6213 10 32 155 61 77 129\nd3ddump\nend");
    for (name, commands) in [
        ("rgb-line-before-snap", "d3d 7\nd3ddev rgb 32 11 9\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0x00020509\nd3dviewport 2 2 6 4\nd3dline 0x0074d116 16 31 147 31\nd3ddump\nd3dline 0x0074d116 31 17 31 127\nd3ddump\nd3dline 0x0074d116/0x001020b0 -70001 26 145 31\nd3ddump\nd3dline 0x0074d116 16 32 147 32\nd3ddump"),
        ("mmx-line-before-snap", "d3d 7\nd3ddev mmx 32 11 9\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0x00020509\nd3dviewport 2 2 6 4\nd3dline 0x0074d116 16 31 147 31\nd3ddump\nd3dline 0x0074d116 31 17 31 127\nd3ddump\nd3dline 0x0074d116/0x001020b0 -70001 26 145 31\nd3ddump\nd3dline 0x0074d116 16 32 147 32\nd3ddump"),
        ("rgb-axial-guard", "d3d 7\nd3ddev rgb 32 11 9\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0x00020509\nd3dviewport 2 2 6 4\nd3drs set 16 0\nd3dline 0x0074d116 -70001 45 70123 45\nd3ddump\nd3drs set 9 1\nd3dline 0x00cb6213/0x001020b0 72 70139 72 -70027\nd3ddump"),
        ("mmx-axial-guard", "d3d 7\nd3ddev mmx 32 11 9\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0x00020509\nd3dviewport 2 2 6 4\nd3drs set 16 0\nd3dline 0x0074d116 -70001 45 70123 45\nd3ddump\nd3drs set 9 1\nd3dline 0x00cb6213/0x001020b0 72 70139 72 -70027\nd3ddump"),
        ("rgb-guard-diagonal-positive", "d3d 7\nd3ddev rgb 32 11 9\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0xff01070d\nd3dviewport 2 2 6 4\nd3dline 0xff74d116 4194256 4194296 -4194200 -4194160\nd3ddump"),
        ("mmx-guard-diagonal-negative", "d3d 7\nd3ddev mmx 32 11 9\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0xff01070d\nd3dviewport 2 2 6 4\nd3dline 0xff74d116 -4194000 4194144 4194000 -4193856\nd3ddump"),
        ("rgb-guard-exit-color", "d3d 7\nd3ddev rgb 32 19 8\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0xff01070d\nd3dviewport 0 1 16 6\nd3dline 0xff03090b/0xfff29172 16777207 68 -65537 68\nd3ddump"),
        ("mmx-guard-exit-color", "d3d 7\nd3ddev mmx 32 9 35\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0xff01070d\nd3dviewport 1 3 6 32\nd3dline 0xff03090b/0xfff29172 68 16777207 68 -65537\nd3ddump"),
        ("rgb-guard-exit-color-default", "d3d 7\nd3ddev rgb 32 16 8\nd3drs set 22 1\nd3drs set 9 2\nd3dclear 0xff01070d\nd3dline 0xff03090b/0xfff29172 16777207 68 -65537 68\nd3ddump"),
    ] {
        writeln!(s, "case viewport-{name}
{commands}
end");
    }
    for dev in ["rgb", "mmx"] {
        writeln!(s, "case viewport-{dev}-one-end-gouraud
d3d 7
d3ddev {dev} 32 11 9
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dviewport 2 2 4 4
d3dclear 0xff01070d
d3dline 0xff03090b/0xfff29172 16777207 70 48 70
d3ddump
d3dclear 0xff01070d
d3dline 0xfff29172/0xff03090b 64 -65537 64 77
d3ddump
end");
    }
}

/// the devices that draw: (version, device) pairs, the RGB device first
const DRAWERS: &[(u32, &str)] = &[(7, "rgb"), (7, "hal"), (7, "tnl"), (7, "mmx"), (3, "rgb"), (2, "rgb"), (2, "ramp"), (3, "mmx")];

/// which pixels triangles cover: each of a few triangles in every vertex order and moved by every
/// 16th of a pixel, inside the target and across its edges
pub fn d3d7rast() -> String {
    let mut s = String::from("# kikizake suite d3d7rast: Direct3D 2, 3 and 7 triangle coverage (SPEC.md). Made by `kikizake gen d3d7rast`.\n# x86 only\n");
    let mut r = XorShift32::new(0x00d3_d7a5);
    // (inside a 12 x 12 target, room for a pixel's shift)
    let inside: &[[(i64, i64); 3]] = &[
        [(24, 20), (150, 52), (60, 160)],
        [(20, 20), (160, 20), (20, 160)],
        [(90, 16), (170, 170), (16, 120)],
        [(40, 30), (44, 170), (170, 100)],
        [(16, 80), (170, 72), (88, 84)],
        [(100, 17), (101, 171), (17, 93)],
    ];
    let perms: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]];
    let line = |v: &[(i64, i64); 3], p: [usize; 3], dx: i64, dy: i64, c: u32| format!("d3dclear 0xff000000\nd3dtri {c:#x} {} {} {} {} {} {}\nd3ddump", v[p[0]].0 + dx, v[p[0]].1 + dy, v[p[1]].0 + dx, v[p[1]].1 + dy, v[p[2]].0 + dx, v[p[2]].1 + dy);
    for (t, v) in inside.iter().enumerate() {
        // every shift in one vertex order; every order at 16 shifts
        writeln!(s, "case in-{t}\nd3d 7\nd3ddev rgb 565 12 12\nd3drs set 22 1");
        for dy in 0..16 {
            for dx in 0..16 {
                writeln!(s, "{}", line(v, perms[0], dx, dy, 0xffffffff));
            }
        }
        writeln!(s, "end");
        writeln!(s, "case in-{t}-orders\nd3d 7\nd3ddev rgb 565 12 12\nd3drs set 22 1");
        for p in &perms[1..] {
            for k in 0..16 {
                writeln!(s, "{}", line(v, *p, k, (k * 7) % 16, 0xffffffff));
            }
        }
        writeln!(s, "end");
    }
    // across the target's edges by a pixel, ten and a hundred pixels, and far past it
    let mut across = vec![];
    for far in [16i64, 160, 1600, 16000] {
        across.push([(-far, 20), (100, 40), (40, 120)]);
        across.push([(30, -far), (120, 60), (20, 110)]);
        across.push([(20, 30), (128 + far, 60), (60, 110)]);
        across.push([(30, 20), (110, 50), (50, 128 + far)]);
        across.push([(-far, -far), (100, 30), (30, 110)]);
        across.push([(-far, 60), (128 + far, 20), (60, 128 + far)]);
    }
    for (t, v) in across.iter().enumerate() {
        writeln!(s, "case across-{t}\nd3d 7\nd3ddev rgb 565 8 8\nd3drs set 22 1");
        for k in 0..32 {
            writeln!(s, "{}", line(v, perms[k % 6], k as i64 % 16, (k as i64 * 5) % 16, 0xffffffff));
        }
        writeln!(s, "end");
    }
    // random triangles, some across the edges, one a line
    for i in 0..64 {
        writeln!(s, "case rand-{i}\nd3d 7\nd3ddev rgb 565 12 10\nd3drs set 22 1");
        for _ in 0..8 {
            writeln!(s, "d3dclear 0xff000000\n{}\nd3ddump", tri(&mut r, 12, 10, false));
        }
        writeln!(s, "end");
    }
    // the other devices: a few shifts of each triangle
    for &(v, d) in &DRAWERS[1..] {
        writeln!(s, "case dev-{v}-{d}\nd3d {v}\nd3ddev {d} 565 12 12\nd3drs set 22 1");
        for (t, tv) in inside.iter().enumerate().take(4) {
            for k in 0..8 {
                writeln!(s, "{}", line(tv, perms[(t + k as usize) % 6], k * 2, (k * 5) % 16, 0xffffffff));
            }
        }
        for tv in across.iter().take(12) {
            writeln!(s, "{}", line(tv, perms[0], 3, 7, 0xffffffff));
        }
        writeln!(s, "end");
    }
    // triangles crossing the target on the ramp device and the RGB one (dev-2-ramp drew a pixel
    // by a clipped edge that the RGB walk cut at the sides does not): the one, shifted, and
    // random ones, a dump each
    let mut rc = XorShift32::new(0x00d3_d7c1);
    let mut ramp = Vec::new();
    for d in ["ramp", "rgb"] {
        writeln!(s, "case clip-2-{d}\nd3d 2\nd3ddev {d} 565 12 12\nd3drs set 22 1");
        let mut tris = Vec::new();
        for k in 0..8 {
            tris.push([((-13i64).wrapping_sub(k), 27i64.wrapping_add(k)), (103i64.wrapping_add(k), 47), (43, 127i64.wrapping_sub(k))]);
        }
        for _ in 0..40 {
            let v: Vec<i64> = (0..6).map(|_| rc.range(0, 260).wrapping_sub(40)).collect();
            tris.push([(v[0], v[1]), (v[2], v[3]), (v[4], v[5])]);
        }
        for tv in &tris {
            writeln!(s, "{}", line(tv, perms[0], 0, 0, 0xffffffff));
        }
        writeln!(s, "end");
        if d == "ramp" {
            ramp = tris;
        }
    }
    // the ramp device's clipped triangles with D3DRENDERSTATE_ZWRITEENABLE (14) set to 0 and to
    // 1 (no z-buffer): whether the color of a clipped triangle follows the span function the z
    // states choose (D3D7.TRI.CLIP)
    for zw in [0, 1] {
        writeln!(s, "case clip-2-ramp-zw{zw}\nd3d 2\nd3ddev ramp 565 12 12\nd3drs set 22 1\nd3drs set 14 {zw}");
        for tv in &ramp {
            writeln!(s, "{}", line(tv, perms[0], 0, 0, 0xffffffff));
        }
        writeln!(s, "end");
    }
    // the ramp device's near-flat slivers whose alpha changes by 2^30 or more of J (alpha · 2^16)
    // a pixel across (D3D7.TRI.CLIP: TriSetup_DIdx's integer steps then set aside)
    writeln!(s, "case steep-2-ramp\nd3d 2\nd3ddev ramp 565 12 12\nd3drs set 22 1");
    for (k, zw) in [(1i64, 1), (2, 1), (3, 0), (5, 0)] {
        writeln!(s, "d3drs set 14 {zw}\nd3dclear 0\nd3dtri 0x00ffffff/0xffffffff/0x00ffffff 8 0 {} 80 {} {}\nd3ddump", 8i64.wrapping_add(k), 8i64.wrapping_add(k.wrapping_mul(2)), 160i64.wrapping_add(1));
    }
    writeln!(s, "end");
    // the same steep alpha steps over pixels that are drawn: a narrow upright triangle around
    // column 1 (its centre x = 16 sixteenths) from a flat top at y = 1/2 to an apex at y = 10,
    // alphas 0x00 / 0xff / 0x00, then 0x00 / 0x00 / 0xff, z writes off and on, half widths 1 to 8
    writeln!(s, "case steepvis-2-ramp\nd3d 2\nd3ddev ramp 565 12 12\nd3drs set 22 1");
    for zw in [0, 1] {
        for cols in ["0x00ffffff/0xffffffff/0x00ffffff", "0x00ffffff/0x00ffffff/0xffffffff"] {
            for hw in [1i64, 2, 4, 8] {
                writeln!(s, "d3drs set 14 {zw}\nd3dclear 0\nd3dtri {cols} {} 8 {} 8 16 160\nd3ddump", 16i64.wrapping_sub(hw), 16i64.wrapping_add(hw));
            }
        }
    }
    writeln!(s, "end");
    for device in ["rgb", "mmx"] {
        for (name, [a, b, c]) in [
            ("wide-base", ["-2147483648 -2147483648", "2147483647 -2147483648", "80 2147483647"]),
            ("wide-side", ["-2147483648 -2147483648", "2147483647 96", "-2147483648 2147483647"]),
        ] {
            writeln!(s, "case long-cull-{device}-{name}
d3d 7
d3ddev {device} 32 8 7
d3drs set 9 1");
            for (b, c) in [(b, c), (c, b)] {
                for mode in [1, 2, 3] {
                    writeln!(s, "d3dclear 0
d3drs set 22 {mode}
d3dtri 0xff74d116 {a} {b} {c}
d3ddump");
                }
            }
            writeln!(s, "end");
        }
    }
    s
}

/// states set past their enumeration (and SHADE_PHONG), then a triangle of three colours drawn
/// twice (D3D7.STATES.OTHER, d3d7dev badstate-*)
const BADSTATE: [(&str, &str); 12] = [
    ("cull0", "22 0"),
    ("cull4", "22 4"),
    ("fill0", "8 0"),
    ("fill4", "8 4"),
    ("shade0", "9 0"),
    ("shade3", "9 3"),
    ("shade4", "9 4"),
    ("afunc0", "15 1\nd3drs set 24 0x80\nd3drs set 25 0"),
    ("afunc9", "15 1\nd3drs set 24 0x80\nd3drs set 25 9"),
    ("src0", "27 1\nd3drs set 19 0"),
    ("src14", "27 1\nd3drs set 19 14"),
    ("dst14", "27 1\nd3drs set 20 14"),
];

/// the bad states that may kill the HAL's executor (the first five asked first; then more values
/// of the alpha function and the blend factors, and the z function)
const RISKY: [&str; 5] = ["afunc0", "afunc9", "src0", "src14", "dst14"];
const RISKY2: [(&str, &str); 15] = [
    ("afunc10", "15 1\nd3drs set 24 0x80\nd3drs set 25 10"),
    ("afuncff", "15 1\nd3drs set 24 0x80\nd3drs set 25 0xffffffff"),
    ("src15", "27 1\nd3drs set 19 15"),
    ("src16", "27 1\nd3drs set 19 16"),
    ("src17", "27 1\nd3drs set 19 17"),
    ("src18", "27 1\nd3drs set 19 18"),
    ("srcff", "27 1\nd3drs set 19 0xffffffff"),
    ("dst0", "27 1\nd3drs set 20 0"),
    ("dst15", "27 1\nd3drs set 20 15"),
    ("dst16", "27 1\nd3drs set 20 16"),
    ("dst17", "27 1\nd3drs set 20 17"),
    ("dst18", "27 1\nd3drs set 20 18"),
    ("dstff", "27 1\nd3drs set 20 0xffffffff"),
    ("zfunc0", "0"),
    ("zfunc9", "9"),
];

/// the case of one bad state on one drawer
fn badstate_case(v: u32, d: &str, name: &str, set: &str) -> String {
    if let Some(n) = name.strip_prefix("zfunc") {
        // over z 500: a far, a near and an equal triangle
        return format!("case badstate-{v}-{d}-{name}\nd3d {v}\nd3ddev {d} 565 12 12 z16\nd3drs set 22 1\nd3drs set 7 1\nd3dclear 0x00404040 z 500\nd3drs set 23 {n}\nd3dtri 0xff00ff00 -16 -16 600 -16 -16 600 z 700\nd3dtri 0xff0000ff 20 30 170 60 60 165 z 300\nd3dtri 0xffff0000 40 40 150 80 80 150 z 500\nd3ddump\nd3dzdump\nend\n");
    }
    format!("case badstate-{v}-{d}-{name}\nd3d {v}\nd3ddev {d} 565 12 12\nd3drs set 22 1\nd3drs set {set}\nd3dclear 0x00404040\nd3dtri 0xffff0000/0xff00ff00/0x800000ff 20 30 170 60 60 165\nd3ddump\nd3dclear 0x00404040\nd3dtri 0xffff0000/0xff00ff00/0x800000ff 20 30 60 165 170 60\nd3ddump\nend\n")
}

/// a HAL state past its enumeration that may kill the executor, alone in its suite so that a
/// death ends nothing else: RISKY[K % 5] on the HAL (K < 5) or the T&L HAL (K < 10), then
/// RISKY2[(K − 10) % 15] on the HAL (K < 25) or the T&L HAL (K < 40), then z functions 10, 13
/// and 2^32 − 1 on the HAL (K < 43) or the T&L HAL
pub fn d3d7bad<const K: usize>() -> String {
    let (name, set, d) = if K < 10 {
        let name = RISKY.get(K % 5).copied().unwrap_or("afunc0");
        (name, BADSTATE.iter().find(|b| b.0 == name).map_or("", |b| b.1), if K < 5 { "hal" } else { "tnl" })
    } else if K < 40 {
        let (name, set) = RISKY2.get(K.wrapping_sub(10) % 15).copied().unwrap_or(("afunc10", ""));
        (name, set, if K < 25 { "hal" } else { "tnl" })
    } else {
        // (the HAL's z functions past 9: whether they wrap modulo 8 as 0 and 9 do)
        let name = ["zfunc10", "zfunc13", "zfunc4294967295"].get(K.wrapping_sub(40) % 3).copied().unwrap_or("zfunc10");
        (name, "", if K < 43 { "hal" } else { "tnl" })
    };
    format!("# kikizake suite d3d7bad{K}: one Direct3D 7 HAL state past its enumeration (SPEC.md). Made by `kikizake gen d3d7bad{K}`.\n# x86 only\n{}", badstate_case(7, d, name, set))
}

/// triangles inside the target whose walk (crate::model::d3dim, the model's) runs on past the
/// right side of the last row, so past the surface's end (the rows unpadded): each in a suite
/// of its own, as the memory after the surface may be written (D3D7.TRI.CLIP)
const SPILL: [(u32, &str, &str); 5] = [
    (7, "rgb 565 20 63", "0x50cb407a 317 993 76 255 223 523"),
    (7, "mmx 24 16 246", "0x146ba3fb 224 0 241 3923 232 3922"),
    (7, "rgb 24 32 187", "0x529d5d90 352 1669 504 2987 176 16"),
    (2, "ramp 565 24 30", "0x3c49d269 318 100 379 466 372 478"),
    (2, "ramp 565 36 12", "0xdebcafd7 528 0 421 75 562 182"),
];

/// one SPILL triangle on a fresh device
pub fn d3d7spill<const K: usize>() -> String {
    let (v, dev, tri) = SPILL.get(K).copied().unwrap_or(SPILL[0]);
    let mut s = format!("# kikizake suite d3d7spill{K}: one Direct3D triangle whose walk runs past the surface's end (SPEC.md). Made by `kikizake gen d3d7spill{K}`.\n# x86 only\n");
    writeln!(s, "case spill-{v}-{}\nd3d {v}\nd3ddev {dev}\nd3drs set 22 1\nd3dclear 0xff000000\nd3dtri {tri}\nd3ddump\nend", dev.replace(' ', "-"));
    s
}

/// vertex fog by FOGVERTEXMODE on D3DFVF_XYZ vertices: white fogged to black shows each factor
fn vertex_fog_cases(s: &mut String) {
    // (mode, FOGSTART, FOGEND, FOGDENSITY)
    let fogs: [(u32, f32, f32, f32); 7] = [(3, 0.0, 1.0, 1.0), (3, 0.25, 0.75, 1.0), (3, 0.75, 0.25, 1.0), (1, 0.0, 1.0, 1.0), (1, 0.0, 1.0, 3.0), (2, 0.0, 1.0, 1.0), (2, 0.0, 1.0, 3.0)];
    for d in ["rgb", "mmx"] {
        for (i, (mode, start, end, density)) in fogs.iter().enumerate() {
            let (start, end, density) = (start.to_bits(), end.to_bits(), density.to_bits());
            *s += &format!("case vfog-{d}-{i}\nd3d 7\nd3ddev {d} 32 8 8\nd3drs set 22 1\nd3drs set 9 2\nd3drs set 137 0\nd3drs set 28 1\nd3drs set 34 0\nd3drs set 140 {mode}\nd3drs set 36 {start}\nd3drs set 37 {end}\nd3drs set 38 {density}\n");
            for z in [0, 125, 250, 333, 500, 666, 750, 900, 1000] {
                *s += &format!("d3dclear 0\nd3dxyz 0xffffffff -64 64 {z} 192 64 {z} -64 -192 {z}\nd3ddump\n");
            }
            *s += "d3dclear 0\nd3dxyz 0xffffffff -64 64 0 64 64 1000 -64 -64 500\nd3ddump\nend\n";
        }
    }
}

/// colors: Gouraud shading, dithering, blending (every factor), the z functions, the alpha
/// test, fog, fill modes, on every device that draws
pub fn d3d7shade() -> String {
    let mut s = String::from("# kikizake suite d3d7shade: Direct3D 2, 3 and 7 shading, dithering, blending and per-pixel tests (SPEC.md). Made by `kikizake gen d3d7shade`.\n# x86 only\n");
    let mut r = XorShift32::new(0x00d3_d75e);
    let cover = "-16 -16 600 -16 -16 600";
    for &(v, d) in DRAWERS {
        let dv = format!("d3d {v}\nd3ddev {d}");
        // Gouraud: one channel 0 to 255 along x, along y, and random colors, inside the target
        writeln!(s, "case gouraud-{v}-{d}\n{dv} 32 16 16\nd3drs set 22 1");
        for (c0, c1, c2) in [(0xff000000u32, 0xffff0000u32, 0xff000000u32), (0xff000000, 0xff000000, 0xff00ff00), (0xff0000ff, 0xff000000, 0xff000000), (0xff102030, 0xffe0c0a0, 0xff7f8081)] {
            writeln!(s, "d3dclear 0\nd3dtri {c0:#x}/{c1:#x}/{c2:#x} 0 0 256 0 0 256\nd3ddump");
            writeln!(s, "d3dclear 0\nd3dtri {c0:#x}/{c1:#x}/{c2:#x} 8 8 248 8 8 248\nd3ddump");
        }
        for _ in 0..if d == "rgb" && v == 7 { 24 } else { 4 } {
            let c: Vec<u32> = (0..3).map(|_| r.next()).collect();
            let p: Vec<i64> = (0..6).map(|_| r.range(0, 255)).collect();
            writeln!(s, "d3dclear 0\nd3dtri {:#x}/{:#x}/{:#x} {} {} {} {} {} {}\nd3ddump", c[0], c[1], c[2], p[0], p[1], p[2], p[3], p[4], p[5]);
        }
        writeln!(s, "end");
        // the same on 16 bits, dithered and not
        for f in ["565", "555"] {
            for dither in [0, 1] {
                writeln!(s, "case gouraud16-{v}-{d}-{f}-{dither}\n{dv} {f} 16 16\nd3drs set 22 1\nd3drs set 26 {dither}");
                for _ in 0..4 {
                    let c: Vec<u32> = (0..3).map(|_| r.next()).collect();
                    writeln!(s, "d3dclear 0\nd3dtri {:#x}/{:#x}/{:#x} 0 0 256 0 0 256\nd3ddump", c[0], c[1], c[2]);
                }
                writeln!(s, "end");
            }
        }
        // dithering flat colors: gray 0..255, then random
        for f in ["565", "555"] {
            writeln!(s, "case dither-{v}-{d}-{f}\n{dv} {f} 8 8\nd3drs set 22 1\nd3drs set 9 1\nd3drs set 26 1");
            let n = if d == "rgb" && v == 7 { 256 } else { 32 };
            for k in 0..n {
                let g = if n == 256 { k } else { k * 8 + 3 };
                let c = if k % 2 == 0 && n == 256 { g * 0x10101 } else { r.next() & 0xffffff };
                writeln!(s, "d3dtri {:#x} {cover}\nd3ddump", 0xff00_0000 | c);
            }
            writeln!(s, "end");
        }
        // blending, every source and destination factor, on 32 and 16 bits
        for f in ["32", "565", "555"] {
            writeln!(s, "case blend-{v}-{d}-{f}\n{dv} {f} 4 2\nd3drs set 22 1\nd3drs set 27 1");
            let all = d == "rgb" && v == 7 || f == "32";
            for sf in 1..=13 {
                for df in 1..=13 {
                    if !all && (sf + df) % 5 != 0 {
                        continue;
                    }
                    writeln!(s, "d3dfill {}\nd3drs set 19 {sf}\nd3drs set 20 {df}\nd3dtri {:#x} {cover}\nd3ddump", r.range(1, 99999), r.next());
                }
            }
            writeln!(s, "end");
            // SRCALPHA, INVSRCALPHA: each alpha
            writeln!(s, "case blendalpha-{v}-{d}-{f}\n{dv} {f} 8 2\nd3drs set 22 1\nd3drs set 27 1\nd3drs set 19 5\nd3drs set 20 6");
            for a in (0..=255u32).step_by(if all { 3 } else { 17 }) {
                writeln!(s, "d3dfill {}\nd3dtri {:#x} {cover}\nd3ddump", a + 1, a << 24 | (r.next() & 0xffffff));
            }
            writeln!(s, "end");
        }
        // the z functions: nearer, equal, farther, with z writes on and off
        for z in ["z16", "z32"] {
            writeln!(s, "case zfunc-{v}-{d}-{z}\n{dv} 32 2 1 {z}\nd3drs set 22 1\nd3drs set 7 1");
            for func in 1..=8 {
                for write in [1, 0] {
                    for (a, b) in [(500, 300), (500, 500), (500, 700), (0, 0), (1000, 1000)] {
                        writeln!(s, "d3drs set 23 4\nd3drs set 14 1\nd3dclear 0xff000000 z 1000\nd3dtri 0xff0000ff {cover} z {a}\nd3drs set 23 {func}\nd3drs set 14 {write}\nd3dtri 0xff00ff00 {cover} z {b}\nd3ddump\nd3dzdump");
                    }
                }
            }
            writeln!(s, "end");
        }
        // the alpha test: each function and reference against each alpha step
        writeln!(s, "case alphatest-{v}-{d}\n{dv} 32 2 1\nd3drs set 22 1\nd3drs set 15 1");
        for func in 1..=8 {
            for aref in [0, 1, 127, 128, 255] {
                writeln!(s, "d3drs set 25 {func}\nd3drs set 24 {aref}");
                for a in [0u32, 1, 126, 127, 128, 129, 254, 255] {
                    writeln!(s, "d3dclear 0xff000000\nd3dtri {:#x} {cover}\nd3ddump", a << 24 | 0xffffff);
                }
            }
        }
        writeln!(s, "end");
        // fog: vertex fog from the specular alpha, with the fog color, and table fog off
        writeln!(s, "case fog-{v}-{d}\n{dv} 32 4 1\nd3drs set 22 1\nd3drs set 28 1\nd3drs set 34 0xff4080c0");
        for f in (0..=255u32).step_by(5) {
            writeln!(s, "d3dclear 0\nd3dtri 0xff102030 {cover} spec {:#x}\nd3ddump", f << 24);
        }
        writeln!(s, "end");
        // specular added, and the fill modes (points, wireframe) of a triangle inside
        writeln!(s, "case specular-{v}-{d}\n{dv} 32 4 1\nd3drs set 22 1\nd3drs set 29 1");
        for _ in 0..16 {
            writeln!(s, "d3dclear 0\nd3dtri {:#x} {cover} spec {:#x}\nd3ddump", r.next(), r.next());
        }
        writeln!(s, "end");
        writeln!(s, "case fill-{v}-{d}\n{dv} 565 12 12\nd3drs set 22 1");
        for mode in [1, 2, 3] {
            for lp in [1, 0] {
                writeln!(s, "d3drs set 8 {mode}\nd3drs set 16 {lp}\nd3dclear 0\nd3dtri 0xffffffff 24 20 150 52 60 160\nd3ddump\nd3dclear 0\nd3dtri 0xffffffff 20 20 160 20 20 160\nd3ddump");
            }
        }
        writeln!(s, "end");
    }
    // the Gouraud fixed point (D3D7.GOURAUD): random triangles with long spans in a 64 x 16
    // target, and ones whose colors change along x only (two vertices one color, on a column)
    // (its own generator, so that the cases before keep theirs)
    let mut rg = XorShift32::new(0x00d3_d7a5);
    for d in ["rgb", "mmx"] {
        writeln!(s, "case gstep-{d}\nd3d 7\nd3ddev {d} 32 64 16\nd3drs set 22 1");
        for _ in 0..48 {
            let c: Vec<u32> = (0..3).map(|_| rg.next()).collect();
            let p: Vec<i64> = (0..3).flat_map(|_| [rg.range(0, 1023), rg.range(0, 255)]).collect();
            writeln!(s, "d3dclear 0\nd3dtri {:#x}/{:#x}/{:#x} {} {} {} {} {} {}\nd3ddump", c[0], c[1], c[2], p[0], p[1], p[2], p[3], p[4], p[5]);
        }
        writeln!(s, "end");
        writeln!(s, "case gstepx-{d}\nd3d 7\nd3ddev {d} 32 64 16\nd3drs set 22 1");
        for _ in 0..48 {
            let (a, b) = (rg.next(), rg.next());
            let (x0, x1) = (rg.range(0, 200), rg.range(600, 1023));
            let (y0, y1, y2) = (rg.range(0, 40), rg.range(216, 255), rg.range(0, 255));
            writeln!(s, "d3dclear 0\nd3dtri {a:#x}/{b:#x}/{a:#x} {x0} {y0} {x1} {y2} {x0} {y1}\nd3ddump");
        }
        writeln!(s, "end");
    }
    // Gouraud colors dithered to 565 and 555 (which fraction the dither sees; D3D7.GOURAUD):
    // wide random triangles, the dither on (its own generator)
    let mut rd = XorShift32::new(0x00d3_d7a6);
    for d in ["rgb", "mmx"] {
        for f in ["565", "555"] {
            writeln!(s, "case gdither-{d}-{f}\nd3d 7\nd3ddev {d} {f} 64 16\nd3drs set 22 1\nd3drs set 26 1");
            for _ in 0..24 {
                let c: Vec<u32> = (0..3).map(|_| rd.next()).collect();
                let p: Vec<i64> = (0..3).flat_map(|_| [rd.range(0, 1023), rd.range(0, 255)]).collect();
                writeln!(s, "d3dclear 0\nd3dtri {:#x}/{:#x}/{:#x} {} {} {} {} {} {}\nd3ddump", c[0], c[1], c[2], p[0], p[1], p[2], p[3], p[4], p[5]);
            }
            writeln!(s, "end");
        }
    }
    // Vary the vertex colors and fog factors on both hardware device types.
    for (name, device, format, shade, fog, specular, fog_color, blend, clear, draw) in [
        ("hal-32-gouraud-specular", "hal", "32", "2", "0", "1", "0xff4080c0", "", "0", "d3dtri 0xff83c7df/0xff58d0ed/0xff902cb0 32 24 136 48 93 142 spec 0xff108040/0x80407f11/0x0101052f"),
        ("hal-32-gouraud-fog", "hal", "32", "2", "1", "0", "0xff4080c0", "", "0", "d3dtri 0xffa3c2dd/0xffd2e5af/0xff298e7d 17 21 145 26 39 149 spec 0xff108040/0x80407f11/0x0101052f"),
        ("hal-32-gouraud-both", "hal", "32", "2", "1", "1", "0xff4080c0", "", "0", "d3dtri 0xffdb615b/0xffb1c0e3/0xffb66cb0 16 16 160 16 16 160 spec 0xff108040/0x80407f11/0x0101052f"),
        ("tnl-565-gouraud-specular", "tnl", "565", "2", "0", "1", "0xff4080c0", "", "0", "d3dtri 0xff3fdda5/0xff3d3a08/0xffadd46e 17 21 145 26 39 149 spec 0xff108040/0x80407f11/0x0101052f"),
        ("tnl-565-gouraud-fog", "tnl", "565", "2", "1", "0", "0xff4080c0", "", "0", "d3dtri 0xffd52126/0xffc38b37/0xff8f3018 17 21 145 26 39 149 spec 0xff108040/0x80407f11/0x0101052f"),
        ("tnl-565-gouraud-both", "tnl", "565", "2", "1", "1", "0xff4080c0", "", "0", "d3dtri 0xff51606b/0xffbacaba/0xffa43d67 16 16 160 16 16 160 spec 0xff108040/0x80407f11/0x0101052f"),
        ("hal-565-flat-specular", "hal", "565", "1", "0", "1", "0xff4080c0", "", "0", "d3dtri 0xffb8bf9d/0xff9c9e77/0xffac09c6 16 16 160 16 16 160 spec 0xff108040/0x80407f11/0x0101052f"),
        ("hal-565-flat-fog", "hal", "565", "1", "1", "0", "0xff4080c0", "", "0", "d3dtri 0xffdaa4ea/0xff84f8f5/0xff77e56f 17 21 145 26 39 149 spec 0xff108040/0x80407f11/0x0101052f"),
        ("hal-565-flat-both", "hal", "565", "1", "1", "1", "0xff4080c0", "", "0", "d3dtri 0xff4d25a4/0xffbaf3a0/0xff3c1a34 32 24 136 48 93 142 spec 0xff108040/0x80407f11/0x0101052f"),
        ("tnl-32-flat-specular", "tnl", "32", "1", "0", "1", "0xff4080c0", "", "0", "d3dtri 0xff799004/0xffcdfbd4/0xffa19797 32 24 136 48 93 142 spec 0xff108040/0x80407f11/0x0101052f"),
        ("tnl-32-flat-fog", "tnl", "32", "1", "1", "0", "0xff4080c0", "", "0", "d3dtri 0xffa71745/0xff578335/0xff7796c6 32 24 136 48 93 142 spec 0xff108040/0x80407f11/0x0101052f"),
        ("tnl-32-flat-both", "tnl", "32", "1", "1", "1", "0xff4080c0", "", "0", "d3dtri 0xff805371/0xffa422da/0xff2fbbaa 32 24 136 48 93 142 spec 0xff108040/0x80407f11/0x0101052f"),
        ("hal-32-left-specular-blend", "hal", "32", "2", "0", "1", "0xffa06183", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa3362827/0xa3b9d70b/0xa34fe93c -19 28 153 57 -24 183 spec 0x826baeb2/0xe5f8d796/0xaeec1349"),
        ("hal-32-corner-fog-blend", "hal", "32", "2", "1", "0", "0xff173f76", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa37df178/0xa3dc4eaa/0xa387d00f -20 -18 220 104 73 215 spec 0xa891cf57/0xdaca8a8c/0xcf3771d"),
        ("hal-565-top-both-blend", "hal", "565", "2", "1", "1", "0xffa06183", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa3607283/0xa334b35f/0xa372a805 32 -41 158 50 45 154 spec 0xcbe2ae/0xeed90402/0x2928ccad"),
        ("hal-565-corner-specular-blend", "hal", "565", "2", "0", "1", "0xff4080c0", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa34d1ddd/0xa3c64e02/0xa33f56b2 -20 -18 220 104 73 215 spec 0x9f9635bb/0x3658d7e3/0x71507432"),
        ("hal-555-top-both-blend", "hal", "555", "2", "1", "1", "0xff4080c0", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa3465bce/0xa397bdbe/0xa344efb0 32 -41 158 50 45 154 spec 0x637802e8/0xa65516b2/0x9628a150"),
        ("tnl-32-left-specular-blend", "tnl", "32", "2", "0", "1", "0xff4080c0", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa3dfb275/0xa359a72d/0xa3dcd446 -19 28 153 57 -24 183 spec 0x5a84cd48/0x177df6aa/0xc00652a0"),
        ("tnl-565-left-both-blend", "tnl", "565", "2", "1", "1", "0xffa06183", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa37ae4d7/0xa33a7561/0xa324ed22 -19 28 153 57 -24 183 spec 0x23332f88/0x10e6c3eb/0xc548f87e"),
        ("tnl-555-corner-both-blend", "tnl", "555", "2", "1", "1", "0xff4080c0", "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1\n", "0xff70402a", "d3dtri 0xa36adbe3/0xa354ebf7/0xa3c1d5c4 -20 -18 220 104 73 215 spec 0xccb71e6f/0xb483fd2e/0x916d20c"),
    ] {
        writeln!(s, "case gouraud-effects-{name}
d3d 7
d3ddev {device} {format} 12 12
d3drs set 22 1
d3drs set 9 {shade}
d3drs set 28 {fog}
d3drs set 29 {specular}
d3drs set 34 {fog_color}
{blend}d3dclear {clear}
{draw}
d3ddump
end");
    }
    for device in ["hal", "tnl"] {
        for (shade, shape, effect, mode) in [
            ("gouraud", "inside", "diffuse", "blend"),
            ("gouraud", "inside", "diffuse", "less"),
            ("gouraud", "inside", "diffuse", "equal"),
            ("gouraud", "inside", "diffuse", "greater"),
            ("gouraud", "side", "diffuse", "blend"),
            ("gouraud", "side", "diffuse", "equal"),
            ("gouraud", "inside", "fog", "blend"),
            ("gouraud", "inside", "fog", "greater"),
            ("gouraud", "corner", "fog", "blend"),
            ("gouraud", "corner", "fog", "less"),
            ("gouraud", "corner", "fog", "equal"),
            ("gouraud", "corner", "diffuse", "greater"),
            ("flat", "corner", "fog", "blend"),
            ("flat", "inside", "diffuse", "less"),
        ] {
            let (format, vertices) = match shape {
                "side" => (if mode == "blend" { "565" } else { "32" }, "-24 16 128 44 -24 164"),
                "corner" => ("32", "-20 -18 220 104 73 215"),
                _ => ("32", "16 16 160 16 16 160"),
            };
            let state = match mode {
                "blend" => "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1",
                "less" => "d3drs set 15 1\nd3drs set 24 128\nd3drs set 25 2",
                "equal" => "d3drs set 15 1\nd3drs set 24 128\nd3drs set 25 3",
                _ => "d3drs set 15 1\nd3drs set 24 128\nd3drs set 25 5",
            };
            let fog = if effect == "fog" { "d3drs set 28 1\nd3drs set 34 0xff527416\n" } else { "" };
            let shade_state = if shade == "flat" { 1 } else { 2 };
            writeln!(s, "case interpolated-alpha-{device}-{shade}-{shape}-{effect}-{mode}
d3d 7
d3ddev {device} {format} 12 12
d3drs set 22 1
d3drs set 9 {shade_state}
{state}
{fog}d3dclear 0xff260e4d
d3dtri 0x007d9fe1/0xff896ac1/0x807fa0dc {vertices} spec 0xff000000/0x80000000/0x00000000
d3ddump
end");
        }
    }
    for device in ["hal", "tnl"] {
        for (primitive, fill, command, inside, clip) in [
            ("line", "", "d3dline 0x0080c040/0xff2080e0", "16 20 155 124", "-19 20 155 124"),
            ("point", "d3drs set 8 1\n", "d3dtri 0x0080c040/0xff2080e0/0x807f625a", "16 16 152 60 64 144", "-24 16 152 60 64 144"),
            ("wire", "d3drs set 8 2\n", "d3dtri 0x0080c040/0xff2080e0/0x807f625a", "16 16 152 60 64 144", "-24 16 152 60 64 144"),
        ] {
            for (shade, mode, position) in [
                ("gouraud", "blend", "inside"),
                ("gouraud", "blend", "clip"),
                ("gouraud", "less", "inside"),
                ("gouraud", "equal", "clip"),
                ("gouraud", "greater", "clip"),
                ("flat", "less", "inside"),
            ] {
                let coords = if position == "clip" { clip } else { inside };
                let shade_state = if shade == "flat" { 1 } else { 2 };
                let state = match mode {
                    "blend" => "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1",
                    "less" => "d3drs set 15 1\nd3drs set 24 128\nd3drs set 25 2",
                    "equal" => "d3drs set 15 1\nd3drs set 24 128\nd3drs set 25 3",
                    _ => "d3drs set 15 1\nd3drs set 24 128\nd3drs set 25 5",
                };
                writeln!(s, "case interpolated-edge-alpha-{device}-{primitive}-{shade}-{mode}-{position}
d3d 7
d3ddev {device} 32 12 12
d3drs set 22 1
d3drs set 9 {shade_state}
{fill}{state}
d3dclear 0xff260e4d
{command} {coords}
d3ddump
end");
            }
        }
    }
    // Rebase the same triangle to vary which viewport sides clip it.
    let axis = |low, high| match (low, high) {
        (true, true) => (12, 0),
        (true, false) => (24, 0),
        (false, true) => (16, 64),
        (false, false) => (24, 64),
    };
    for (name, vertices) in [
        ("right-slope", [(190, -14), (119, 186), (-35, 186)]),
        ("rising-diagonal", [(48, 178), (-19, 90), (190, -10)]),
        ("wide-corner", [(229, 140), (197, -9), (-15, 186)]),
        ("descending-diagonal", [(192, 228), (150, -29), (-45, 9)]),
    ] {
        for (view, sides) in [
            ("interior", 0x00), ("left", 0x01), ("right", 0x02), ("top", 0x04), ("bottom", 0x08),
            ("left-right", 0x03), ("left-top", 0x05), ("right-bottom", 0x0a),
            ("right-top", 0x06), ("nominal", 0x0f),
        ] {
            let (w, dx) = axis(sides & 1 != 0, sides & 2 != 0);
            let (h, dy) = axis(sides & 4 != 0, sides & 8 != 0);
            let [(x0, y0), (x1, y1), (x2, y2)] = vertices.map(|(x, y): (i32, i32)| {
                (x.wrapping_add(dx), y.wrapping_add(dy))
            });
            writeln!(s, "case viewport-clip-{name}-{view}
d3d 7
d3ddev hal 32 {w} {h}
d3drs set 22 1
d3dclear 0
d3dtri 0xffffffff {x0} {y0} {x1} {y1} {x2} {y2}
d3ddump
end");
        }
    }
    // Each replay uses intersections exactly representable in the runner's sixteenths.
    for (name, [p, q, s0, corner, side, other]) in [
        ("empty-4-11", [(-12, 190), (16, 15), (78, 130), (-8, 184), (-8, 165), (-3, 184)]),
        ("short-0-00", [(192, -13), (136, 106), (16, 42), (184, -8), (184, 4), (176, -8)]),
        ("short-1-01", [(190, 196), (154, 46), (37, 160), (184, 184), (184, 171), (139, 184)]),
        ("tall-4-00", [(189, -18), (154, 171), (153, 12), (184, -8), (184, 9), (177, -8)]),
        ("tiny-0-00", [(197, -11), (41, 73), (65, -5), (184, -8), (184, -4), (131, -8)]),
        ("tiny-5-00", [(192, -10), (64, 102), (112, -2), (184, -8), (184, -3), (172, -8)]),
    ] {
        writeln!(s, "case clip-corner-fan-{name}\nd3d 7\nd3ddev hal 32 12 12\nd3drs set 22 1");
        let original = [[p, q, s0]];
        let wedge = [corner, side, q];
        let complete = [wedge, [corner, q, s0], [corner, s0, other]];
        let reduced = [[corner, q, s0], [corner, s0, other]];
        let alternate = [[other, corner, side], [other, side, q], [other, q, s0]];
        for triangles in [original.as_slice(), &complete, &[wedge], &reduced, &alternate] {
            writeln!(s, "d3dclear 0");
            for &[(x0, y0), (x1, y1), (x2, y2)] in triangles {
                writeln!(s, "d3dtri 0xffffffff {x0} {y0} {x1} {y1} {x2} {y2}");
            }
            writeln!(s, "d3ddump");
        }
        writeln!(s, "end");
    }
    for (name, [p, q, r], vertex) in [
        ("slope", [(190, -14), (119, 186), (-35, 186)], 0),
        ("diagonal", [(48, 178), (-19, 90), (190, -10)], 2),
    ] {
        for (w, h, dx) in [(12, 12, 0), (16, 40, 64), (40, 16, 448)] {
            for (offset, outside_y) in [("small", None), ("above-half", Some(-18))] {
                writeln!(s, "case clip-scaled-viewport-{name}-{w}-{h}-{offset}\nd3d 7\nd3ddev hal 32 {w} {h}\nd3drs set 22 1");
                for replay in [false, true] {
                    let mut vertices = [p, q, r];
                    if let Some((x, y)) = vertices.get_mut(vertex) {
                        if replay {
                            (*x, *y) = (184, -8);
                        } else if let Some(y0) = outside_y {
                            *y = y0;
                        }
                    }
                    let [(x0, y0), (x1, y1), (x2, y2)] = vertices.map(|(x, y): (i32, i32)| (x.wrapping_add(dx), y));
                    writeln!(s, "d3dclear 0\nd3dtri 0xffffffff {x0} {y0} {x1} {y1} {x2} {y2}\nd3ddump");
                }
                writeln!(s, "end");
            }
        }
    }
    // Include shapes whose clamp affects the fan's anchor and shapes with a clamped side vertex.
    for (name, triangle) in [
        ("top-left-control", "0xffff0000/0xff00ff00/0xff0000ff -16 -13 40 106 160 42"),
        ("top-right-basis", "0xffff0000/0xff00ff00/0xff0000ff 192 -13 136 106 16 42"),
        ("top-right-mixed", "0xffbe7538/0xff6e729f/0xfffa18bc 192 -13 136 106 16 42"),
        ("bottom-right-basis", "0xffff0000/0xff00ff00/0xff0000ff 190 196 154 46 37 160"),
        ("bottom-right-mixed", "0xff959714/0xffa8a4b3/0xff804458 190 196 154 46 37 160"),
        ("top-right-anchor-basis", "0xffff0000/0xff00ff00/0xff0000ff 192 -10 64 102 112 -2"),
        ("top-right-anchor-mixed", "0xff1ba47d/0xffcd3392/0xff9e7f7e 192 -10 64 102 112 -2"),
        ("bottom-left-anchor-basis", "0xffff0000/0xff00ff00/0xff0000ff -17 192 118 42 47 160"),
        ("bottom-left-anchor-mixed", "0xff120437/0xff8716bf/0xff470a4e -17 192 118 42 47 160"),
        ("bottom-left-second-anchor", "0xff05a15e/0xffe56ce6/0xffea1b3b -9 187 5 103 116 172"),
    ] {
        writeln!(s, "case clip-diffuse-{name}
d3d 7
d3ddev hal 32 12 12
d3drs set 22 1
d3dclear 0
d3dtri {triangle}
d3ddump
end");
    }
    for (corner, coords) in [
        ("top-right", "192 -13 136 106 16 42"),
        ("bottom-right", "190 196 154 46 37 160"),
    ] {
        for device in ["hal", "tnl"] {
            for format in ["32", "565", "555"] {
                for (mode, shade, blend) in [("opaque", 2, false), ("blend", 2, true), ("flat-blend", 1, true)] {
                    writeln!(s, "case clip-diffuse-format-{corner}-{device}-{format}-{mode}
d3d 7
d3ddev {device} {format} 12 12
d3drs set 22 1
d3drs set 9 {shade}");
                    if blend {
                        writeln!(s, "d3drs set 19 5\nd3drs set 20 6\nd3drs set 27 1");
                    }
                    writeln!(s, "d3dclear 0xff6d341c
d3dtri 0xa2bd413d/0xa211d783/0xa23347d9 {coords}
d3ddump
end");
                }
            }
        }
    }
    for (name, device, triangle) in [
        ("top-right-1-00-basis", "hal 32 12 12", "0xffff0000/0xff00ff00/0xff0000ff 191 -14 28 145 95 153"),
        ("top-right-1-01-basis", "tnl 32 12 12", "0xffff0000/0xff00ff00/0xff0000ff 104 154 136 141 191 -15"),
        ("top-right-1-00-mixed", "hal 32 12 12", "0xffb57488/0xfff6a81c/0xff1ec6d9 191 -14 28 145 95 153"),
        ("top-right-1-01-mixed", "tnl 565 12 12", "0xff475521/0xff0e1046/0xff794e3a 104 154 136 141 191 -15"),
        ("bottom-right-1-00-basis", "hal 32 17 10", "0xffff0000/0xff00ff00/0xff0000ff 68 127 70 139 280 160"),
        ("bottom-right-1-01-basis", "tnl 32 12 12", "0xffff0000/0xff00ff00/0xff0000ff 66 166 176 75 201 187"),
        ("bottom-right-1-00-mixed", "hal 32 17 10", "0xff0a31a0/0xfff37cd4/0xff7b32d3 68 127 70 139 280 160"),
        ("bottom-right-1-01-mixed", "tnl 565 12 12", "0xff08a7ec/0xff331fad/0xff15e9e1 66 166 176 75 201 187"),
        ("bottom-left-1-00-basis", "hal 32 17 10", "0xffff0000/0xff00ff00/0xff0000ff 202 100 -11 158 236 24"),
        ("bottom-left-1-01-basis", "tnl 32 17 10", "0xffff0000/0xff00ff00/0xff0000ff -17 159 240 118 137 92"),
        ("bottom-left-1-00-mixed", "hal 32 17 10", "0xffedc7a9/0xff0be9cd/0xff3a8a39 202 100 -11 158 236 24"),
        ("bottom-left-1-01-mixed", "tnl 565 17 10", "0xff30aa5c/0xff1bcde5/0xff9a61ba -17 159 240 118 137 92"),
        ("top-right-0-00-mixed", "hal 32 20 16", "0xff96193e/0xffa06e8c/0xff88351b 320 -26 252 189 49 22"),
        ("bottom-right-0-03-mixed", "tnl 32 20 16", "0xff2358bf/0xff62c252/0xff8fa513 237 63 192 68 317 258"),
    ] {
        writeln!(s, "case clip-diffuse-next-anchor-{name}
d3d 7
d3ddev {device}
d3drs set 22 1
d3dclear 0xff361c5b
d3dtri {triangle}
d3ddump
end");
    }
    // Cover the lower-left clamp alone and with additional viewport cuts.
    for (name, device, triangle) in [
        ("left-01-basis", "tnl 32 18 11", "0xffff0000/0xff00ff00/0xff0000ff 153 34 -16 174 177 137"),
        ("left-01-mixed", "tnl 565 18 11", "0xff99f451/0xff54612e/0xffee7111 153 34 -16 174 177 137"),
        ("left-04-basis", "hal 32 12 16", "0xffff0000/0xff00ff00/0xff0000ff -12 250 135 184 8 156"),
        ("left-04-mixed", "hal 565 12 16", "0xff65c84e/0xff6fca67/0xff5f5401 -12 250 135 184 8 156"),
        ("left-08-basis", "hal 32 18 11", "0xffff0000/0xff00ff00/0xff0000ff -30 175 43 156 7 72"),
        ("left-09-basis", "tnl 32 18 11", "0xffff0000/0xff00ff00/0xff0000ff -18 175 262 167 45 116"),
        ("left-09-mixed", "tnl 32 18 11", "0xff495df4/0xff8250bd/0xff84ba9a -18 175 262 167 45 116"),
        ("left-00-basis", "hal 32 13 15", "0xffff0000/0xff00ff00/0xff0000ff 188 141 150 216 -29 237"),
        ("left-00-mixed", "hal 32 13 15", "0xffe694e5/0xff9f7a25/0xffde07b9 188 141 150 216 -29 237"),
        ("left-02-basis", "hal 32 12 16", "0xffff0000/0xff00ff00/0xff0000ff -14 255 78 147 123 160"),
        ("left-02-mixed", "hal 555 12 16", "0xff1cd06c/0xffd1fdf1/0xffb2693e -14 255 78 147 123 160"),
        ("left-03-basis", "tnl 32 18 11", "0xffff0000/0xff00ff00/0xff0000ff 238 162 -10 175 104 45"),
        ("left-right-00-basis", "hal 32 12 16", "0xffff0000/0xff00ff00/0xff0000ff 46 246 -27 249 218 30"),
        ("left-right-00-mixed", "hal 32 12 16", "0xffe43824/0xff5c4a52/0xff1921be 46 246 -27 249 218 30"),
        ("left-top-00-basis", "hal 32 18 11", "0xffff0000/0xff00ff00/0xff0000ff -15 176 38 -18 221 36"),
        ("left-top-00-mixed", "hal 32 18 11", "0xff770f9e/0xff2663e8/0xffb6417e -15 176 38 -18 221 36"),
        ("left-right-top-08-basis", "hal 32 13 15", "0xffff0000/0xff00ff00/0xff0000ff -25 239 20 -53 245 182"),
        ("left-right-top-01-mixed", "tnl 565 13 15", "0xff467ad3/0xff381eef/0xff930d88 51 -36 -29 240 217 154"),
    ] {
        writeln!(s, "case clip-diffuse-lower-left-{name}
d3d 7
d3ddev {device}
d3drs set 22 1
d3dclear 0xff482241
d3dtri {triangle}
d3ddump
end");
    }
    // Keep color attached to position through all cyclic orders and both windings.
    let mut draw = |name: &str, triangle: &str| {
        writeln!(s, "case {name}\nd3d 7\nd3ddev hal 32 12 12\nd3drs set 22 1\nd3dclear 0\nd3dtri {triangle}\nd3ddump\nend");
    };
    for (name, rgb) in [
        ("white", ["ffffff"; 3]),
        ("mixed", ["816bdd", "0a7309", "cb4a12"]),
        ("basis", ["ff0000", "00ff00", "0000ff"]),
    ] {
        let [first, second, third] = rgb;
        let (a, b, c) = ((first, "133 111"), (second, "151 32"), (third, "68 -9"));
        for (tag, order) in [
            ("012", [a, b, c]), ("021", [a, c, b]), ("102", [b, a, c]),
            ("120", [b, c, a]), ("201", [c, a, b]), ("210", [c, b, a]),
        ] {
            let colors = order.map(|(color, _)| format!("0xff{color}")).join("/");
            let xy = order.map(|(_, point)| point).join(" ");
            draw(&format!("clip-order-{name}-{tag}"), &format!("{colors} {xy}"));
        }
    }
    // Multiple planes and a right-edge control from Windows run 49210404894.
    draw("clip-order-fz21", "0xffcc2020/0xffa2e939/0xff806ef0 307 241 99 166 136 96");
    draw("clip-order-fz27", "0xff7e8120/0xffe4dc80/0xffe0e805 157 211 16 -40 301 277");
    draw("clip-order-fz75", "0xff8c8a7e/0xffd24b42/0xff8363d0 212 256 161 89 -13 53");
    draw("clip-order-fz153", "0xff8b5c0e/0xff1f2175/0xffe4a3e2 186 135 84 114 24 242");
    draw("clip-order-fz196", "0xff8fb484/0xffc5ceee/0xff8e2d5c 200 212 69 35 139 -60");
    // Move one coordinate at a time by 1/16 pixel in both windings.
    type Vertex = (&'static str, i32, i32);
    let mut sweep = |id: i32, vertices: fn(i32) -> [Vertex; 3]| {
        for offset in 181..=195 {
            let [a, b, c] = vertices(offset);
            for (reverse, order) in [(0, [a, b, c]), (1, [a, c, b])] {
                let colors = order.map(|(color, _, _)| color).join("/");
                let xy = order.map(|(_, x, y)| format!("{x} {y}")).join(" ");
                draw(&format!("fringe-{id}-{offset}-{reverse}"), &format!("{colors} {xy}"));
            }
        }
    };
    sweep(49, |offset| [("0xff567678", 140, 55), ("0xff91ecc7", offset, 166), ("0xff6ce784", 129, 320)]);
    sweep(50, |offset| [("0xff170702", 105, offset), ("0xfff5a3c4", 239, -8), ("0xff9364cc", 45, -24)]);
    sweep(64, |offset| [("0xffe7bb60", 48, 38), ("0xfff62583", 242, offset), ("0xffd06704", 56, 153)]);
    sweep(78, |offset| [("0xff478373", 254, offset), ("0xff2d1958", 181, 104), ("0xff3b7366", -4, 1)]);
    sweep(116, |offset| [("0xff548114", 48, 261), ("0xff04752b", -60, -57), ("0xff581166", offset, -48)]);
    sweep(133, |offset| [("0xff7a25df", offset, 111), ("0xff8d9bab", 27, 245), ("0xffbdd1e9", 268, -6)]);
    sweep(153, |offset| [("0xff8b5c0e", offset, 135), ("0xff1f2175", 84, 114), ("0xffe4a3e2", 24, 242)]);
    vertex_fog_cases(&mut s);
    s
}

/// a vertex on the 16th grid: x, y in 16ths of a pixel
#[derive(Clone, Copy)]
struct V16 {
    x: i64,
    y: i64,
}

/// the edge from `t` (above) to `b`: its x at the first row at or below t, in 16ths, when that
/// is a whole pixel
fn x_at_first_row(t: V16, b: V16) -> Option<i64> {
    let row = (t.y + 15).div_euclid(16) * 16;
    let num = (t.x * (b.y - t.y) + (b.x - t.x) * (row - t.y)) * 16;
    let den = (b.y - t.y) * 16;
    (num % (den * 16) == 0).then(|| num / den)
}

/// the edges the d3d7rast scans found shifted: vertices on pixel centers at each row, edges whose
/// x is a whole pixel on their first row (short and long), on the RGB and MMX devices
/// no row of the triangle spills past the 12 x 12 target's last pixel (memory after it would be
/// written: d3d7edge-32 died after whole-rgb-short): a triangle reaching the last row stays
/// left of x 10
fn stays_in(v: &[V16]) -> bool {
    v.iter().all(|p| p.y < 176) || v.iter().all(|p| p.x <= 160)
}

/// The pixel slopes a/b (minor over major) of the long-edge and long-line sequences: odd and
/// even denominators up to 13, both signs
const LONG_SLOPES: [(i64, i64); 24] = [(1, 3), (-1, 3), (1, 5), (-1, 5), (2, 5), (-2, 5), (1, 7), (-1, 7), (2, 7), (-3, 7), (3, 7), (1, 9), (-2, 9), (4, 9), (-4, 9), (1, 11), (-3, 11), (4, 11), (-1, 13), (4, 13), (-5, 13), (3, 8), (-3, 8), (-1, 4)];

pub fn d3d7edge() -> String {
    let mut s = String::from("# kikizake suite d3d7edge: Direct3D 7 software rasterizer edges (SPEC.md). Made by `kikizake gen d3d7edge`.\n# x86 only\n");
    let mut r = XorShift32::new(0x00d3_d7ed);
    let tri = |a: V16, b: V16, c: V16| format!("d3dclear 0xff000000\nd3dtri 0xffffffff {} {} {} {} {} {}\nd3ddump", a.x, a.y, b.x, b.y, c.x, c.y);
    for dev in ["rgb", "mmx"] {
        // a vertex on a pixel center at each row as the top, middle and bottom vertex
        for role in ["top", "mid", "bot"] {
            writeln!(s, "case center-{dev}-{role}\nd3d 7\nd3ddev {dev} 565 12 12\nd3drs set 22 1");
            for row in 0..10 {
                for _ in 0..6 {
                    let c = V16 { x: r.range(2, 9) * 16, y: row * 16 };
                    let (a, b) = match role {
                        "top" => (V16 { x: r.range(0, 191), y: r.range(row * 16 + 8, 191) }, V16 { x: r.range(0, 191), y: r.range(row * 16 + 8, 191) }),
                        "mid" => (V16 { x: r.range(0, 191), y: r.range(0, (row * 16 - 4).max(0)) }, V16 { x: r.range(0, 191), y: r.range(row * 16 + 8, 191) }),
                        _ => (V16 { x: r.range(0, 191), y: r.range(0, (row * 16 - 8).max(0)) }, V16 { x: r.range(0, 191), y: r.range(0, (row * 16 - 8).max(0)) }),
                    };
                    if stays_in(&[c, a, b]) {
                        writeln!(s, "{}", tri(c, a, b));
                    }
                }
            }
            writeln!(s, "end");
        }
        // an edge whose x is a whole pixel on its first row, its top off the rows: as the
        // short edge (third vertex below its top, above its bottom) and as the long edge
        for kind in ["short", "long"] {
            if kind == "long" {
                // (the Windows executor crashed in whole-rgb-long: the long edges come last, in
                // cases of 12, so that the crash leaves the rest and names its triangles)
                continue;
            }
            writeln!(s, "case whole-{dev}-{kind}\nd3d 7\nd3ddev {dev} 565 12 12\nd3drs set 22 1");
            let mut n = 0;
            while n < 96 {
                let t = V16 { x: r.range(0, 191), y: r.range(0, 120) };
                let b = V16 { x: r.range(0, 191), y: r.range(t.y + 24, 191) };
                if t.y % 16 == 0 || x_at_first_row(t, b).is_none() {
                    continue;
                }
                let third = if kind == "short" { V16 { x: r.range(0, 191), y: r.range(b.y + 1, 192) } } else { V16 { x: r.range(0, 191), y: r.range(t.y + 1, b.y - 1) } };
                if third.y > 191 || third.y == b.y || !stays_in(&[t, b, third]) {
                    continue;
                }
                writeln!(s, "{}", tri(t, b, third));
                n += 1;
            }
            writeln!(s, "end");
        }
    }
    for dev in ["rgb", "mmx"] {
        for chunk in 0..8 {
            writeln!(s, "case whole-{dev}-long-{chunk}\nd3d 7\nd3ddev {dev} 565 12 12\nd3drs set 22 1");
            let mut n = 0;
            while n < 12 {
                let t = V16 { x: r.range(0, 191), y: r.range(0, 120) };
                let b = V16 { x: r.range(0, 191), y: r.range(t.y + 24, 191) };
                if t.y % 16 == 0 || x_at_first_row(t, b).is_none() {
                    continue;
                }
                let third = V16 { x: r.range(0, 191), y: r.range(t.y + 1, b.y - 1) };
                if !stays_in(&[t, b, third]) {
                    continue;
                }
                writeln!(s, "{}", tri(t, b, third));
                n += 1;
            }
            writeln!(s, "end");
        }
    }
    // the long edge on the left with an exact tie on a later row (D3D7.TRI.EDGE): a third
    // vertex right of it, between its ends; cases of 12 (its own generator)
    let mut rl = XorShift32::new(0x00d3_d7e1);
    for dev in ["rgb", "mmx"] {
        for chunk in 0..8 {
            writeln!(s, "case longleft-{dev}-{chunk}\nd3d 7\nd3ddev {dev} 565 12 12\nd3drs set 22 1");
            let mut n = 0;
            while n < 12 {
                let t = V16 { x: rl.range(0, 191), y: rl.range(0, 100) };
                let b = V16 { x: rl.range(0, 191), y: rl.range(t.y + 40, 191) };
                let (dx, dy) = (b.x - t.x, b.y - t.y);
                let first = (t.y + 15) / 16 + 1;
                let tie = (first..=b.y / 16).any(|y| (t.x * dy + (16 * y - t.y) * dx).rem_euclid(16 * dy) == 0);
                let third = V16 { x: rl.range(0, 191), y: rl.range(t.y + 1, b.y - 1) };
                // (left: the third vertex right of the long edge)
                let right = dx * (third.y - t.y) - dy * (third.x - t.x) < 0;
                if !tie || !right || !stays_in(&[t, b, third]) {
                    continue;
                }
                writeln!(s, "{}", tri(t, b, third));
                n += 1;
            }
            writeln!(s, "end");
        }
    }
    // the same long-left ties on both drawers: each triangle as drawn, its vertices rotated,
    // moved a whole pixel across and down (which of those keep a tie's side)
    let mut rm = XorShift32::new(0x00d3_d7e2);
    let mut base = Vec::new();
    while base.len() < 24 {
        let t = V16 { x: rm.range(0, 170), y: rm.range(0, 80) };
        let b = V16 { x: rm.range(0, 170), y: rm.range(t.y + 40, 170) };
        let (dx, dy) = (b.x - t.x, b.y - t.y);
        let first = (t.y + 15) / 16 + 1;
        let tie = (first..=b.y / 16).any(|y| (t.x * dy + (16 * y - t.y) * dx).rem_euclid(16 * dy) == 0);
        let third = V16 { x: rm.range(0, 170), y: rm.range(t.y + 1, b.y - 1) };
        let right = dx * (third.y - t.y) - dy * (third.x - t.x) < 0;
        let moved = |v: V16| V16 { x: v.x + 16, y: v.y + 16 };
        if tie && right && stays_in(&[t, b, third]) && stays_in(&[moved(t), moved(b), moved(third)]) {
            base.push((t, b, third));
        }
    }
    for dev in ["rgb", "mmx"] {
        writeln!(s, "case longmoves-{dev}\nd3d 7\nd3ddev {dev} 565 12 12\nd3drs set 22 1");
        for &(t, b, c) in &base {
            let (x, y) = (|v: V16| V16 { x: v.x + 16, y: v.y }, |v: V16| V16 { x: v.x, y: v.y + 16 });
            for (p, q, r) in [(t, b, c), (b, c, t), (x(t), x(b), x(c)), (y(t), y(b), y(c))] {
                writeln!(s, "{}", tri(p, q, r));
            }
        }
        writeln!(s, "end");
    }
    // a top exactly on row 0, off a pixel, its long edge on a pixel 1 or 2 rows down (D3D7.TRI.EDGE:
    // 2 of 2 such went a pixel right): the long edge on either side, its bottom m whole steps on
    let mut rt = XorShift32::new(0x00d3_d7e4);
    for side in ["left", "right"] {
        writeln!(s, "case toprow-rgb-{side}\nd3d 7\nd3ddev rgb 565 12 12\nd3drs set 22 1");
        let mut n = 0;
        while n < 32 {
            let tx = rt.range(1, 150);
            let px = rt.range(0, 10);
            let k = rt.range(1, 2);
            let m = rt.range(1, 5);
            if tx % 16 == 0 {
                continue;
            }
            let t = V16 { x: tx, y: 0 };
            let b = V16 { x: tx + m * (16 * px - tx), y: m * 16 * k };
            let mid = b.y / 2;
            let along = t.x + (b.x - t.x) * mid / b.y;
            let c = V16 { x: if side == "left" { along + rt.range(24, 80) } else { along - rt.range(24, 80) }, y: mid };
            if !(0..=176).contains(&b.x) || b.y > 176 || !(0..=176).contains(&c.x) || !stays_in(&[t, b, c]) {
                continue;
            }
            writeln!(s, "{}", tri(t, b, c));
            n += 1;
        }
        writeln!(s, "end");
    }
    // a long edge one row tall, from exactly row 0 off a pixel to a bottom vertex on a pixel of row
    // 1 (D3D7.TRI.EDGE: 7 of 7 went a pixel right there), on either side, both soft drawers; and
    // its controls, a top above row 0 (-1/2) and one just under it (1/16), which go by the walk
    let mut ro = XorShift32::new(0x00d3_d7e5);
    for dev in ["rgb", "mmx"] {
        for side in ["left", "right"] {
            writeln!(s, "case onerow-{dev}-{side}\nd3d 7\nd3ddev {dev} 565 12 4\nd3drs set 22 1");
            let mut n = 0;
            while n < 36 {
                let ty = [0, 0, 0, 0, -8, 1][usize::try_from(n % 6).unwrap_or(0)];
                let tx = ro.range(1, 175);
                let bx = 16 * ro.range(0, 10);
                let my = ro.range(2, 14);
                let along = tx + (bx - tx) * (my - ty) / (16 - ty);
                let mx = if side == "left" { along + ro.range(24, 80) } else { along - ro.range(24, 80) };
                if tx % 16 == 0 || !(0..=176).contains(&mx) {
                    continue;
                }
                let (t, b, c) = (V16 { x: tx, y: ty }, V16 { x: bx, y: 16 }, V16 { x: mx, y: my });
                writeln!(s, "{}", tri(t, b, c));
                n += 1;
            }
            writeln!(s, "end");
        }
    }
    // the same one row tall triangles a few rows lower, the bottom vertex on a pixel of row 2 to 4
    // (D3D7.TRI.EDGE: row 1 only is measured empty, toprow-* on row 2 two rows tall went by the walk)
    let mut rl = XorShift32::new(0x00d3_d7e6);
    for side in ["left", "right"] {
        writeln!(s, "case lowrow-rgb-{side}\nd3d 7\nd3ddev rgb 565 12 6\nd3drs set 22 1");
        let mut n = 0;
        while n < 36 {
            let row = 2 + n % 3;
            let ty = 16 * (row - 1) + [0, -8, 1][usize::try_from(n / 3 % 3).unwrap_or(0)];
            let tx = rl.range(1, 175);
            let bx = 16 * rl.range(0, 10);
            let my = ty + rl.range(2, 14);
            let along = tx + (bx - tx) * (my - ty) / (16 * row - ty);
            let mx = if side == "left" { along + rl.range(24, 80) } else { along - rl.range(24, 80) };
            if tx % 16 == 0 || !(0..=176).contains(&mx) || my >= 16 * row {
                continue;
            }
            let (t, b, c) = (V16 { x: tx, y: ty }, V16 { x: bx, y: 16 * row }, V16 { x: mx, y: my });
            writeln!(s, "{}", tri(t, b, c));
            n += 1;
        }
        writeln!(s, "end");
    }
    // long-left edges through a whole pixel every few rows down a tall target (D3D7.TRI.EDGE):
    // a pixel slope a/b, the edge through pixel P and its vertices whole steps of (a, b)
    // sixteenths from P, so its x is a whole pixel on every b-th row; how each such row settles
    let mut rq = XorShift32::new(0x00d3_d7e3);
    for part in 0..2 {
        writeln!(s, "case longseq-rgb-{part}\nd3d 7\nd3ddev rgb 565 64 128\nd3drs set 22 1");
        for &(a, b) in &LONG_SLOPES {
            loop {
                let p = V16 { x: rq.range(4, 59) * 16, y: rq.range(40, 80) * 16 };
                let m = p.y / b - rq.range(0, 15);
                let n = (16 * 126 - p.y) / b - rq.range(0, 15);
                let t = V16 { x: p.x - m * a, y: p.y - m * b };
                let bot = V16 { x: p.x + n * a, y: p.y + n * b };
                let c = V16 { x: 16 * 62, y: (t.y + bot.y) / 2 };
                let inside = |v: V16| (0..=16 * 60).contains(&v.x) && (0..=16 * 126).contains(&v.y);
                if inside(t) && inside(bot) && t.x.max(bot.x) < 16 * 56 {
                    writeln!(s, "{}", tri(t, bot, c));
                    break;
                }
            }
        }
        writeln!(s, "end");
    }
    s
}

/// each drawing device's Clear and flat colors (every value of each channel), z near and past
/// the ends of 0..1, and wireframe and point triangles (where lines and points fall)
pub fn d3d7dev() -> String {
    let mut s = String::from("# kikizake suite d3d7dev: Direct3D 2, 3 and 7 colors, z range, points and wireframe on every device (SPEC.md). Made by `kikizake gen d3d7dev`.\n# x86 only\n");
    let mut r = XorShift32::new(0x00d3_d7de);
    let cover = "-16 -16 600 -16 -16 600";
    for &(v, d) in DRAWERS {
        let dv = format!("d3d {v}\nd3ddev {d}");
        for f in ["565", "555", "24", "32"] {
            // Clear and a flat triangle of each value of each channel (alpha 0x80)
            writeln!(s, "case color-{v}-{d}-{f}\n{dv} {f} 2 1\nd3drs set 22 1");
            for sh in [16, 8, 0] {
                for val in 0..256u32 {
                    writeln!(s, "d3dclear {:#x}\nd3ddump\nd3dtri {:#x} {cover}\nd3ddump", 0x8000_0000 | val << sh, 0x8000_0000 | (val ^ 0x5a) << sh);
                }
            }
            writeln!(s, "end");
        }
        // z near and past 0 and 1: which triangles are drawn and the z they write
        for z in ["z16", "z32"] {
            writeln!(s, "case zrange-{v}-{d}-{z}\n{dv} 32 2 1 {z}\nd3drs set 22 1\nd3drs set 7 1\nd3drs set 23 8");
            for m in [-1000, -10, -1, 0, 1, 500, 990, 998, 999, 1000, 1001, 1010, 2000] {
                writeln!(s, "d3dclear 0xff000000 z 500\nd3dtri 0xff00ff00 {cover} z {m}\nd3ddump\nd3dzdump");
            }
            writeln!(s, "end");
        }
        // 8 bpp targets (the HAL's are not measured yet)
        writeln!(s, "case dev8-{v}-{d}\n{dv} 8 4 2\nd3dclear 0xff102030\nd3ddump\nend");
        // D3DCLEAR_ZBUFFER without a z-buffer, whole and in a rectangle
        writeln!(s, "case clearnoz-{v}-{d}\n{dv} 32 4 2\nd3dclear 0xff102030\nd3dclear 0xff405060 z 500\nd3ddump\nd3dclear 0xff708090 z 0 1 0 3 2\nd3ddump\nend");
        // the z a triangle writes after each z function was set first (zrange's ALWAYS from the
        // start wrote other 32-bit z than zfunc's ALWAYS after LESSEQUAL)
        for z in ["z16", "z32"] {
            for first in 1..=8 {
                writeln!(s, "case zhist-{v}-{d}-{z}-{first}\n{dv} 32 2 1 {z}\nd3drs set 22 1\nd3drs set 7 1\nd3drs set 23 {first}");
                for (func, m) in [(first, 500), (first, 1), (8, 500), (8, 999), (4, 300), (8, 700), (first, 250)] {
                    writeln!(s, "d3dclear 0xff000000 z 1000\nd3drs set 23 {func}\nd3dtri 0xff00ff00 {cover} z {m}\nd3ddump\nd3dzdump");
                }
                writeln!(s, "end");
            }
        }
        // points and wireframe of random triangles inside the target, with LASTPIXEL on and off
        for mode in [1, 2] {
            for lp in [1, 0] {
                writeln!(s, "case fillmode-{v}-{d}-{mode}-{lp}\n{dv} 565 12 12\nd3drs set 22 1\nd3drs set 8 {mode}\nd3drs set 16 {lp}");
                for _ in 0..if d == "rgb" && v == 7 { 96 } else { 24 } {
                    let p: Vec<i64> = (0..6).map(|_| r.range(0, 191)).collect();
                    writeln!(s, "d3dclear 0\nd3dtri 0xffffffff {} {} {} {} {} {}\nd3ddump", p[0], p[1], p[2], p[3], p[4], p[5]);
                }
                writeln!(s, "end");
            }
        }
    }
    // lines (D3D7.STATES.OTHER: wireframe triangles draw their edges as lines): one line list of
    // one line at a time, every drawer, LASTPIXEL on and off, random ends inside the target
    // (its own generator, so that the cases before keep theirs)
    let mut rl = XorShift32::new(0x00d3_d711);
    for &(v, d) in DRAWERS {
        for lp in [1, 0] {
            writeln!(s, "case lines-{v}-{d}-{lp}\nd3d {v}\nd3ddev {d} 565 16 16\nd3drs set 22 1\nd3drs set 16 {lp}");
            for _ in 0..64 {
                let p: Vec<i64> = (0..4).map(|_| rl.range(0, 255)).collect();
                writeln!(s, "d3dclear 0\nd3dline 0xffffffff {} {} {} {}\nd3ddump", p[0], p[1], p[2], p[3]);
            }
            writeln!(s, "end");
        }
    }
    // lines whose exact minor coordinate lands on a whole pixel boundary at some column (an
    // exact tie of floor(v + 7/16)), lines of |dx| = |dy|, and lines ending on a corner of their
    // end pixel's diamond (x.5 with a whole y, or a whole x with y.5): the cases D3D7.LINE leaves
    // to D3D7.STATES.OTHER
    let mut rt = XorShift32::new(0x00d3_d712);
    let tie = |p: &[i64]| -> bool {
        let (dx, dy) = (p[2] - p[0], p[3] - p[1]);
        if dx.abs() == dy.abs() {
            return false;
        }
        let (a0, b0, a1, b1) = if dx.abs() > dy.abs() { (p[0], p[1], p[2], p[3]) } else { (p[1], p[0], p[3], p[2]) };
        let (da, db) = (a1 - a0, b1 - b0);
        (0..16).any(|m: i64| a0.min(a1) < m * 16 && m * 16 < a0.max(a1) && ((b0 + 7) * da + (m * 16 - a0) * db).rem_euclid(16 * da.abs()) == 0)
    };
    for &(v, d) in DRAWERS {
        for lp in [1, 0] {
            writeln!(s, "case lineties-{v}-{d}-{lp}\nd3d {v}\nd3ddev {d} 565 16 16\nd3drs set 22 1\nd3drs set 16 {lp}");
            let mut k = 0;
            while k < 48 {
                let p: Vec<i64> = (0..4).map(|_| rt.range(0, 255)).collect();
                if tie(&p) {
                    writeln!(s, "d3dclear 0\nd3dline 0xffffffff {} {} {} {}\nd3ddump", p[0], p[1], p[2], p[3]);
                    k += 1;
                }
            }
            writeln!(s, "end");
            writeln!(s, "case linediag-{v}-{d}-{lp}\nd3d {v}\nd3ddev {d} 565 16 16\nd3drs set 22 1\nd3drs set 16 {lp}");
            for _ in 0..32 {
                let (x, y) = (rt.range(0, 255), rt.range(0, 255));
                let n = rt.range(1, 255);
                let (sx, sy) = (if rt.next() & 1 == 0 { 1 } else { -1 }, if rt.next() & 1 == 0 { 1 } else { -1 });
                let (x1, y1) = (x + sx * n, y + sy * n);
                if (0..256).contains(&x1) && (0..256).contains(&y1) {
                    writeln!(s, "d3dclear 0\nd3dline 0xffffffff {x} {y} {x1} {y1}\nd3ddump");
                }
            }
            writeln!(s, "end");
            writeln!(s, "case linecorner-{v}-{d}-{lp}\nd3d {v}\nd3ddev {d} 565 16 16\nd3drs set 22 1\nd3drs set 16 {lp}");
            for _ in 0..32 {
                let (x0, y0) = (rt.range(0, 255), rt.range(0, 255));
                // the last end on a corner: x.5 and a whole y, or a whole x and y.5
                let (cx, cy) = (rt.range(0, 15) * 16, rt.range(0, 15) * 16);
                let (x1, y1) = if rt.next() & 1 == 0 { (cx + 8, cy) } else { (cx, cy + 8) };
                writeln!(s, "d3dclear 0\nd3dline 0xffffffff {x0} {y0} {x1} {y1}\nd3ddump");
            }
            writeln!(s, "end");
        }
    }
    // the same tie lines on every drawer: each as drawn, reversed, moved a whole pixel across
    // and down, and moved 1/16 along its major axis (which of those keep a tie's side)
    let mut rp = XorShift32::new(0x00d3_d713);
    let mut base = Vec::new();
    while base.len() < 24 {
        let p: Vec<i64> = (0..4).map(|_| rp.range(16, 223)).collect();
        if tie(&p) {
            base.push(p);
        }
    }
    for &(v, d) in DRAWERS {
        writeln!(s, "case linemoves-{v}-{d}\nd3d {v}\nd3ddev {d} 565 16 16\nd3drs set 22 1");
        for p in &base {
            let major_x = (p[2] - p[0]).abs() > (p[3] - p[1]).abs();
            let nudge = if major_x { [1, 0, 1, 0] } else { [0, 1, 0, 1] };
            let moved: [[i64; 4]; 5] = [
                [p[0], p[1], p[2], p[3]],
                [p[2], p[3], p[0], p[1]],
                [p[0] + 16, p[1], p[2] + 16, p[3]],
                [p[0], p[1] + 16, p[2], p[3] + 16],
                [p[0] + nudge[0], p[1] + nudge[1], p[2] + nudge[2], p[3] + nudge[3]],
            ];
            for q in moved {
                writeln!(s, "d3dclear 0\nd3dline 0xffffffff {} {} {} {}\nd3ddump", q[0], q[1], q[2], q[3]);
            }
        }
        writeln!(s, "end");
    }
    // long lines of minor/major slopes a/b through a tie (minor 9/16 past a whole pixel at a
    // whole major column) every b-th column, each drawn both ways, x-major on a 64 x 40 target
    // and y-major on a 40 x 64 one: how each of a line's ties settles in turn
    let mut rq = XorShift32::new(0x00d3_d714);
    for major_x in [true, false] {
        let (w, h, axis) = if major_x { (64, 40, "x") } else { (40, 64, "y") };
        writeln!(s, "case lineseq-rgb-{axis}\nd3d 7\nd3ddev rgb 565 {w} {h}\nd3drs set 22 1");
        for &(a, b) in &LONG_SLOPES {
            // (major, minor) in 16ths
            let (p, m0, m1) = loop {
                let p = (rq.range(20, 44) * 16, rq.range(4, 35) * 16 + 9);
                let (m0, m1) = (p.0 / b - rq.range(1, 15), (16 * 63 - p.0) / b - rq.range(1, 15));
                let inside = |q: i64| (0..16 * 40).contains(&q);
                if m0 > 0 && m1 > 0 && inside(p.1 - m0 * a) && inside(p.1 + m1 * a) {
                    break (p, m0, m1);
                }
            };
            let ends = [(p.0 - m0 * b, p.1 - m0 * a), (p.0 + m1 * b, p.1 + m1 * a)];
            for (e0, e1) in [(ends[0], ends[1]), (ends[1], ends[0])] {
                let ((x0, y0), (x1, y1)) = if major_x { (e0, e1) } else { ((e0.1, e0.0), (e1.1, e1.0)) };
                writeln!(s, "d3dclear 0\nd3dline 0xffffffff {x0} {y0} {x1} {y1}\nd3ddump");
            }
        }
        writeln!(s, "end");
    }
    // the HAL's last pixel: a line from far off to each 16th inside and on pixel (6, 6)'s diamond,
    // in eight directions (diamond exit leaves out a last pixel the HAL drew in about 3 of 10)
    for (k, (dx, dy)) in [(160, 37), (160, -37), (-160, 37), (-160, -37), (37, 160), (-37, 160), (37, -160), (-37, -160)].into_iter().enumerate() {
        writeln!(s, "case halend-{k}\nd3d 7\nd3ddev hal 565 12 12\nd3drs set 22 1");
        for ex in -8i64..=8 {
            for ey in -8i64..=8 {
                if ex.abs() + ey.abs() <= 8 {
                    let (x1, y1) = (96 + ex, 96 + ey);
                    writeln!(s, "d3dclear 0\nd3dline 0xffffffff {} {} {x1} {y1}\nd3ddump", x1 - dx / 2, y1 - dy / 2);
                }
            }
        }
        writeln!(s, "end");
    }
    // the HAL's first pixel: a line from each 16th inside and on pixel (6, 6)'s diamond out far,
    // in the same eight directions (which starts the diamond exit rule draws)
    for (k, (dx, dy)) in [(160, 37), (160, -37), (-160, 37), (-160, -37), (37, 160), (-37, 160), (37, -160), (-37, -160)].into_iter().enumerate() {
        writeln!(s, "case halstart-{k}\nd3d 7\nd3ddev hal 565 12 12\nd3drs set 22 1");
        for ex in -8i64..=8 {
            for ey in -8i64..=8 {
                if ex.abs() + ey.abs() <= 8 {
                    let (x0, y0) = (96 + ex, 96 + ey);
                    writeln!(s, "d3dclear 0\nd3dline 0xffffffff {x0} {y0} {} {}\nd3ddump", x0 + dx / 2, y0 + dy / 2);
                }
            }
        }
        writeln!(s, "end");
    }
    // D3D7.STATES.OTHER: lines with ends outside the target (inside the guard band), points and
    // wireframe of culled triangles and of several colors, ZENABLE without a z-buffer
    let mut ro = XorShift32::new(0x00d3_d70e);
    for &(v, d) in DRAWERS {
        let dv = format!("d3d {v}\nd3ddev {d} 565 12 12");
        writeln!(s, "case outlines-{v}-{d}\n{dv}\nd3drs set 22 1");
        for _ in 0..24 {
            let p: [i64; 4] = std::array::from_fn(|_| ro.range(0, 480).wrapping_sub(144));
            writeln!(s, "d3dclear 0\nd3dline 0xffffffff {} {} {} {}\nd3ddump", p[0], p[1], p[2], p[3]);
        }
        writeln!(s, "end");
        for mode in [1, 2] {
            writeln!(s, "case fillcull-{v}-{d}-{mode}\n{dv}\nd3drs set 8 {mode}");
            for _ in 0..8 {
                let p: [i64; 6] = std::array::from_fn(|_| ro.range(0, 191));
                writeln!(s, "d3dclear 0\nd3dtri 0xffffffff {} {} {} {} {} {}\nd3ddump", p[0], p[1], p[2], p[3], p[4], p[5]);
            }
            writeln!(s, "end");
            writeln!(s, "case fillgouraud-{v}-{d}-{mode}\n{dv}\nd3drs set 22 1\nd3drs set 8 {mode}");
            for _ in 0..8 {
                let p: [i64; 6] = std::array::from_fn(|_| ro.range(0, 191));
                writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {} {} {} {} {} {}\nd3ddump", p[0], p[1], p[2], p[3], p[4], p[5]);
            }
            writeln!(s, "end");
        }
        writeln!(s, "case znoz-{v}-{d}\n{dv}\nd3drs set 22 1\nd3drs set 7 1\nd3dclear 0\nd3dtri 0xffffffff 8 8 160 24 40 170\nd3ddump\nend");
    }
    // D3D7.STATES.OTHER, D3D7.TRI.CLIP still asked: points and wireframe of triangles of no
    // area (a point, a line), the ramp device's points and wireframe of a triangle it clips, the
    // HAL's wireframe whose least x two vertices share and its points and edges of several
    // colours under specular and fog, the ramp device's fog stepping along a crossing span
    for &(v, d) in DRAWERS {
        let dv = format!("d3d {v}\nd3ddev {d} 565 12 12");
        for mode in [1, 2] {
            writeln!(s, "case zeroarea-{v}-{d}-{mode}\n{dv}\nd3drs set 22 1\nd3drs set 8 {mode}");
            for p in ["24 24 96 96 168 168", "40 100 40 100 40 100", "16 72 176 72 96 72", "96 8 96 8 96 170"] {
                writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {p}\nd3ddump");
            }
            writeln!(s, "end");
        }
    }
    for mode in [1, 2] {
        writeln!(s, "case rampclip-2-ramp-{mode}\nd3d 2\nd3ddev ramp 565 12 12\nd3drs set 22 1\nd3drs set 8 {mode}");
        for p in ["-40 16 100 50 30 170", "20 -30 230 90 60 150", "8 8 170 40 -60 260", "-50 -50 250 -40 90 300"] {
            writeln!(s, "d3dclear 0\nd3dtri 0xffffffff {p}\nd3ddump");
        }
        writeln!(s, "end");
    }
    for d in ["hal", "tnl"] {
        writeln!(s, "case haltie-7-{d}\nd3d 7\nd3ddev {d} 565 12 12\nd3drs set 22 1\nd3drs set 8 2");
        for p in ["16 16 16 160 150 90", "16 160 150 90 16 16", "150 90 16 16 16 160", "40 20 170 60 40 150"] {
            writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {p}\nd3ddump");
        }
        writeln!(s, "end");
        for mode in [1, 2] {
            writeln!(s, "case halspec-7-{d}-{mode}\nd3d 7\nd3ddev {d} 565 12 12\nd3drs set 22 1\nd3drs set 8 {mode}\nd3drs set 29 1");
            writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff 20 30 170 60 60 165 spec 0x00102030/0x00302010/0x00000040\nd3ddump");
            writeln!(s, "d3drs set 29 0\nd3drs set 28 1\nd3drs set 34 0xff4080c0\nd3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff 20 30 170 60 60 165 spec 0x00000000/0xff000000/0x80000000\nd3ddump\nend");
        }
    }
    writeln!(s, "case rampfog-2-ramp\nd3d 2\nd3ddev ramp 565 12 12\nd3drs set 22 1\nd3drs set 28 1\nd3drs set 34 0xff4080c0");
    for p in ["-40 16 220 50 30 170", "8 8 170 40 90 180"] {
        writeln!(s, "d3dclear 0\nd3dtri 0xffffffff {p} spec 0x00000000/0xff000000/0x80000000\nd3ddump");
    }
    writeln!(s, "end");
    // a vertex inside the guard band but past 2048 pixels (beyond 16-bit sixteenths)
    for (v, d) in [(7, "rgb"), (7, "mmx"), (3, "rgb")] {
        writeln!(s, "case bigtri-{v}-{d}\nd3d {v}\nd3ddev {d} 565 12 12\nd3drs set 22 1");
        for p in ["8 8 48000 40 40 170", "8 8 40 170 -40000 90", "16 16 170 30 90 50000"] {
            writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {p}\nd3ddump");
        }
        writeln!(s, "end");
    }
    // D3D7.STATES.OTHER: states set past their enumeration (and SHADE_PHONG), then a triangle of
    // three colours; D3D7.TRI.CLIP: a vertex past the software guard band
    let bad = BADSTATE;
    let risky = |d: &str, name: &str| matches!(d, "hal" | "tnl") && RISKY.contains(&name);
    for &(v, d) in DRAWERS {
        for (name, set) in bad {
            // (the HAL's alpha functions and blend factors past their enumeration may kill the
            // executor, MEASURED for ALPHAFUNC 0: each in a suite of its own, d3d7bad)
            if risky(d, name) {
                continue;
            }
            s.push_str(&badstate_case(v, d, name, set));
        }
    }
    for (v, d) in [(7, "rgb"), (7, "mmx"), (3, "rgb"), (2, "rgb"), (3, "mmx")] {
        writeln!(s, "case farvert-{v}-{d}\nd3d {v}\nd3ddev {d} 565 12 12\nd3drs set 22 1");
        for p in ["8 8 70000 40 40 170", "8 8 40 170 -70000 90", "16 16 170 30 90 66000", "-66000 -66000 170 30 90 170"] {
            writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {p}\nd3ddump");
        }
        writeln!(s, "end");
    }
    // the further bad values on the drawers that do not die of them (the HAL's: d3d7bad10..39)
    for &(v, d) in DRAWERS.iter().filter(|(_, d)| !matches!(*d, "hal" | "tnl")) {
        for (name, set) in RISKY2 {
            s.push_str(&badstate_case(v, d, name, set));
        }
    }
    // a software line with an end past the guard band (the front end clips it, D3D7.TRI.CLIP)
    for (v, d) in [(7, "rgb"), (7, "mmx"), (3, "rgb"), (2, "rgb"), (3, "mmx")] {
        writeln!(s, "case farline-{v}-{d}\nd3d {v}\nd3ddev {d} 565 12 12");
        for p in ["8 8 70000 40", "-70000 90 170 30", "16 16 90 66000", "-66000 -66000 170 170", "90 -80000 100 90000"] {
            writeln!(s, "d3dclear 0\nd3dline 0xffffffff {p}\nd3ddump");
        }
        writeln!(s, "end");
    }
    // lines of two colours (D3D7.GOURAUD: a soft line's colours stepped from its start, the
    // HAL's planes) on every drawer, and on the software ones with an end past the guard band,
    // where the front end's clip (clean-room notes D.1) would start the walk at a cut end of its
    // own colour (D3D7.TRI.CLIP)
    let mut r = XorShift32::new(0x00d3_d71c);
    let colour = |r: &mut XorShift32| 0xff00_0000 | (r.next() & 0xff_ffff);
    let far = |r: &mut XorShift32| {
        let (far, along) = (r.range(66_000, 400_000), r.range(-400_000, 400_000));
        match r.range(0, 3) {
            0 => (far.wrapping_neg(), along),
            1 => (far, along),
            2 => (along, far.wrapping_neg()),
            _ => (along, far),
        }
    };
    for &(v, d) in DRAWERS {
        let fmt = if d == "ramp" { "565" } else { "32" };
        writeln!(s, "case linecolour-{v}-{d}\nd3d {v}\nd3ddev {d} {fmt} 12 12");
        for _ in 0..8 {
            let (c0, c1) = (colour(&mut r), colour(&mut r));
            let (x0, y0, x1, y1) = (r.range(-40, 231), r.range(-40, 231), r.range(-40, 231), r.range(-40, 231));
            writeln!(s, "d3dclear 0\nd3dline 0x{c0:08x}/0x{c1:08x} {x0} {y0} {x1} {y1}\nd3ddump");
        }
        writeln!(s, "end");
    }
    for &(v, d) in DRAWERS.iter().filter(|(_, d)| matches!(*d, "rgb" | "mmx")) {
        writeln!(s, "case farcolour-{v}-{d}\nd3d {v}\nd3ddev {d} 32 12 12");
        for _ in 0..12 {
            let (c0, c1) = (colour(&mut r), colour(&mut r));
            let (x1, y1) = (r.range(0, 191), r.range(0, 191));
            let (x0, y0) = far(&mut r);
            let ((xa, ya, ca), (xb, yb, cb)) = if r.chance(2) { ((x0, y0, c0), (x1, y1, c1)) } else { ((x1, y1, c1), (x0, y0, c0)) };
            writeln!(s, "d3dclear 0\nd3dline 0x{ca:08x}/0x{cb:08x} {xa} {ya} {xb} {yb}\nd3ddump");
        }
        writeln!(s, "end");
    }
    // D3D7.TRI.CLIP still asked: the wireframe of a triangle with a vertex past the guard band
    // (the front end cuts the triangle first), and a vertex past 2^20 pixels
    for (v, d) in [(7, "rgb"), (7, "mmx"), (3, "rgb"), (2, "rgb"), (3, "mmx")] {
        writeln!(s, "case farwire-{v}-{d}\nd3d {v}\nd3ddev {d} 32 12 12\nd3drs set 22 1\nd3drs set 8 2");
        for p in ["8 8 70000 40 40 170", "8 8 40 170 -70000 90", "16 16 170 30 90 66000", "-66000 -66000 170 30 90 170"] {
            writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {p}\nd3ddump");
        }
        writeln!(s, "end");
    }
    for &(v, d) in DRAWERS {
        writeln!(s, "case hugevert-{v}-{d}\nd3d {v}\nd3ddev {d} 565 12 12\nd3drs set 22 1");
        for p in ["8 8 20000000 40 40 170", "8 8 40 170 -20000000 90", "16 16 170 30 90 20000000"] {
            writeln!(s, "d3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {p}\nd3ddump");
        }
        writeln!(s, "end");
    }
    s
}

/// Extreme LONG coordinates in sixteenths, measured on the x86 software devices.
pub fn d3d7wide() -> String {
    let mut s = String::from("# kikizake suite d3d7wide: wide software triangle and line coordinates.\n# x86 only\n");
    for (version, device) in [(7, "rgb"), (7, "mmx"), (3, "rgb"), (3, "mmx"),
                              (2, "rgb"), (2, "mmx"), (2, "ramp")] {
        writeln!(s, "case triangle-{version}-{device}\nd3d {version}\nd3ddev {device} 565 12 12\nd3drs set 22 1\nd3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff 8 8 2147483647 40 40 170\nd3ddump\nend");
    }
    for (name, left, right) in [("rising", i32::MIN, i32::MAX), ("falling", i32::MAX, i32::MIN)] {
        writeln!(s, "case steep-{name}\nd3d 7\nd3ddev rgb 565 12 12\nd3drs set 22 1\nd3dclear 0\nd3dtri 0xffff0000/0xff00ff00/0xff0000ff {left} 0 {right} 1 40 170\nd3ddump\nend");
    }
    let (lo, hi) = (i32::MIN, i32::MAX);
    for (name, points) in [
        ("top-base", [lo, 0, hi, 0, hi, 1]),
        ("bottom-base", [lo, 0, lo, 1, hi, 1]),
        ("inside", [lo, 0, 0, 1, hi, 2]),
        ("reversed", [hi, 0, 0, 1, lo, 1]),
        ("multirow-control", [lo, 0, 0, 31, hi, 32]),
    ] {
        let [x0, y0, x1, y1, x2, y2] = points;
        for (version, device) in [(2, "rgb"), (3, "rgb"), (7, "rgb"), (7, "mmx")] {
            for (shade, mode) in [("gouraud", 2), ("flat", 1)] {
                writeln!(s, "case long-{name}-{version}-{device}-{shade}\nd3d {version}\nd3ddev {device} 565 8 4\nd3drs set 22 1\nd3drs set 9 {mode}\nd3dclear 0\nd3dtri 0xff0000ff/0xff00ff00/0xffff0000 {x0} {y0} {x1} {y1} {x2} {y2}\nd3ddump\nend");
            }
        }
    }
    for device in ["rgb", "mmx"] {
        writeln!(s, "case line-{device}\nd3d 7\nd3ddev {device} 565 12 12\nd3drs set 22 1");
        for end in ["2147483647", "-2147483648", "0x80000000", "4294967296", "-2147483649"] {
            writeln!(s, "d3dclear 0\nd3dline 0xffff0000/0xff0000ff 8 8 {end} 170\nd3ddump");
        }
        writeln!(s, "end");
    }
    for device in ["rgb", "mmx"] {
        for format in ["565", "555", "24", "32"] {
            writeln!(s, "case line-guard-{device}-{format}\nd3d 7\nd3ddev {device} {format} 10 8\nd3drs set 22 1");
            for [x0, y0, x1, y1] in [
                [49, 61, -65536, 45],
                [49, 61, -65537, 45],
                [50, 61, 65520, 125],
                [50, 61, 65521, 125],
                [33, 25, 111, -65537],
                [109, 75, 38, 65521],
                [111, 68, i32::MIN, 18],
                [30, 34, 92, i32::MAX],
            ] {
                for [a, b, c, d] in [[x0, y0, x1, y1], [x1, y1, x0, y0]] {
                    writeln!(s, "d3dclear 0xff0b331b\nd3dline 0xff20a5cc/0xffec4219 {a} {b} {c} {d}\nd3ddump");
                }
            }
            writeln!(s, "end");
        }
    }
    for (ends, device, fmt, line) in [
        ("two", "rgb", "565", "0xff2ed25c/0xffc33a2c 67974 -67898 -67482 67558"),
        ("two", "rgb", "555", "0xff54a472/0xffa047e8 65904 -65772 -69184 69316"),
        ("two", "rgb", "24", "0xff5532c0/0xff995548 -66222 -66304 68738 68656"),
        ("two", "rgb", "32", "0xff49fcb0/0xff3473e9 -65816 -65810 66360 66366"),
        ("two", "mmx", "565", "0xff50a082/0xffc01afe -66646 66716 65722 -65652"),
        ("two", "mmx", "555", "0xffc9785a/0xff3049d9 -68056 -68057 67400 67399"),
        ("two", "mmx", "24", "0xff089c2f/0xffcef114 -66296 -66291 68712 68717"),
        ("two", "mmx", "32", "0xff38ac62/0xff0ea001 69586 69638 -68878 -68826"),
        ("one", "rgb", "24", "0xff3c0544/0xff24842c 68954 68968 10 24"),
        ("one", "mmx", "32", "0xffbed56f/0xff551a81 -67699 67771 61 11"),
    ] {
        writeln!(s, "case line-guard-corner-color-{ends}-{device}-{fmt}
d3d 7
d3ddev {device} {fmt} 9 7
d3drs set 22 1
d3drs set 9 2
d3dclear 0xff020509
d3dline {line}
d3ddump
end");
    }
    for (name, version, device, fmt, w, h, shade, line) in [
        ("contained-rising", 7, "rgb", "32", 8, 8, 1, "0xffda7ba1 -64 -71 144 137"),
        ("reverse-control", 7, "rgb", "32", 8, 8, 1, "0xffda7ba1 144 137 -64 -71"),
        ("contained-falling", 7, "rgb", "32", 8, 8, 1, "0xffda7ba1 144 -120 -64 88"),
        ("rounded-slope-control", 7, "rgb", "32", 8, 8, 1, "0xffda7ba1 -1616 -1623 1696 1689"),
        ("guard-rising", 7, "rgb", "555", 9, 7, 1, "0xfffff58e/0xff75bc7d -66771 -66714 68829 68886"),
        ("guard-falling", 7, "rgb", "565", 9, 7, 2, "0xffad8a62/0xff40b4ba 66648 -66512 -66968 67104"),
        ("rgb3-24", 3, "rgb", "24", 11, 9, 2, "0xff8de266/0xff914b6b -483 -490 277 270"),
        ("mmx3-565", 3, "mmx", "565", 11, 9, 2, "0xff2bdec7/0xff0bfdb4 -224 -231 401 394"),
        ("rgb2-555", 2, "rgb", "555", 11, 9, 2, "0xff6b53b1/0xff35de0a -436 -347 517 606"),
        ("mmx2-32", 2, "mmx", "32", 11, 9, 2, "0xff0b1760/0xff892893 568 -384 -272 456"),
        ("mmx7-24", 7, "mmx", "24", 11, 9, 2, "0xffe60439/0xff2bfaeb 504 -496 -475 483"),
        ("rgb7-32", 7, "rgb", "32", 11, 9, 2, "0xff5694bf/0xff9e455c 129 -137 -194 186"),
    ] {
        writeln!(s, "case line-walk-negative-error-{name}
d3d {version}
d3ddev {device} {fmt} {w} {h}
d3drs set 22 1
d3drs set 9 {shade}
d3dclear 0xff020509
d3dline {line}
d3ddump
end");
    }
    for (name, version, device, fmt, wire, command) in [
        ("left-rgb7", 7, "rgb", "32", false, "d3dline 0xffd835a2/0xff398d23 -18 32 -1 96"),
        ("top-mmx7", 7, "mmx", "565", false, "d3dline 0xffd835a2 82 -1 67 -16"),
        ("left-guard-mmx7", 7, "mmx", "24", false, "d3dline 0xffd835a2/0xff398d23 -1 87 -1 65600"),
        ("top-rgb3", 3, "rgb", "555", false, "d3dline 0xffd835a2/0xff398d23 95 -6 16 -1"),
        ("left-mmx2", 2, "mmx", "32", false, "d3dline 0xffd835a2/0xff398d23 -4 95 -1 16"),
        ("left-zero-control", 7, "rgb", "32", false, "d3dline 0xffd835a2/0xff398d23 -18 32 0 96"),
        ("top-zero-control", 3, "rgb", "555", false, "d3dline 0xffd835a2 95 -6 16 0"),
        ("right-boundary", 7, "mmx", "24", false, "d3dline 0xffd835a2 144 16 146 96"),
        ("bottom-boundary", 2, "rgb", "565", false, "d3dline 0xffd835a2 16 112 112 114"),
        ("wire-top", 7, "rgb", "565", true, "d3dtri 0xffd835a2 59 -8 16 -6 34 78"),
        ("wire-left", 7, "rgb", "565", true, "d3dtri 0xffd835a2 -1 88 -6 25 119 53"),
    ] {
        let fill = if wire { "d3drs set 8 2\n" } else { "" };
        writeln!(s, "case line-outside-target-{name}
d3d {version}
d3ddev {device} {fmt} 9 7
d3drs set 22 1
{fill}d3dclear 0xff020509
{command}
d3ddump
end");
    }
    for (family, bits) in [("rgb", "24"), ("mmx", "32"), ("rgb", "555"), ("mmx", "565")] {
        for (shape, vertices) in [
            ("orthogonal", "51 83 -70001 83 51 70135"),
            ("diagonal", "69 71 81 83 2026410 2026412"),
            ("mixed", "79 88 -131000 -130991 -131000 131167"),
        ] {
            writeln!(s, "case wire-guard-inset-{family}-{bits}-{shape}
d3d 7
d3ddev {family} {bits} 10 9
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3dclear 0xff01070d
d3dviewport 2 3 5 4
d3dtri 0xff74d116 {vertices}
d3ddump
end");
        }
    }
    for (name, device, viewport, coords) in [
        ("1-2-y-rise", "rgb", "0 3 10 7", "-260256 -520562 110533 221016"),
        ("1-2-x-rise", "rgb", "1 2 9 5", "-208412 -104130 177884 89018"),
        ("1-3-x-fall", "mmx", "2 4 5 8", "469827 -156501 -339531 113285"),
        ("2-3-x-rise", "rgb", "1 1 9 8", "-330105 -220023 925254 616883"),
        ("1-2-y-rise", "mmx", "0 3 4 8", "-145097 -290192 188355 376712"),
        ("1-3-y-rise", "rgb", "2 1 10 7", "119319 357928 -162524 -487601"),
        ("1-3-x-fall", "rgb", "0 3 8 8", "-541908 180764 646368 -215328"),
        ("1-2-y-fall", "mmx", "1 2 9 8", "207923 -415666 -223255 446690"),
        ("2-3-y-rise", "mmx", "0 1 10 4", "-146298 -219574 137942 206786"),
        ("2-3-x-fall", "mmx", "2 0 4 6", "499456 -332925 -769997 513377"),
        ("1-3-y-rise", "mmx", "4 4 6 7", "89350 267659 -249146 -747829"),
        ("2-3-x-fall", "rgb", "1 0 9 6", "148066 -98614 -319448 213062"),
        ("2-3-y-fall", "mmx", "4 4 10 7", "118349 -177337 -318463 477881"),
        ("2-3-x-rise", "mmx", "3 0 8 6", "250877 167220 -179581 -119752"),
        ("2-3-y-rise", "rgb", "2 3 7 5", "-344465 -516674 398337 597529"),
        ("1-3-y-fall", "rgb", "4 4 4 5", "113611 -340459 -79159 237851"),
        ("1-3-y-fall", "mmx", "4 1 7 4", "-184378 553552 248858 -746156"),
        ("1-2-y-fall", "rgb", "2 3 10 4", "215203 -430234 -127072 254316"),
        ("1-3-x-rise", "rgb", "0 1 9 6", "-137876 -45935 557491 185854"),
        ("2-3-y-fall", "rgb", "3 0 6 5", "268552 -402751 -351048 526649"),
        ("1-2-x-fall", "mmx", "4 0 5 6", "-302910 151570 565524 -282647"),
        ("1-2-x-fall", "rgb", "3 1 9 8", "-105740 52940 404222 -202041"),
        ("1-3-x-rise", "mmx", "1 2 5 8", "775904 258658 -175651 -58527"),
        ("1-2-x-rise", "mmx", "0 1 7 4", "-332360 -166148 390362 195213"),
        ("1-4-x-rise", "rgb", "1 0 6 5", "-151933 -37994 389999 97489"),
        ("1-4-y-fall", "mmx", "3 0 9 7", "71190 -284263 -79646 319081"),
        ("3-4-x-rise", "rgb", "3 0 8 5", "-189497 -142182 242111 181524"),
        ("3-4-y-fall", "mmx", "3 0 11 7", "295023 -393295 -133920 178629"),
        ("1-5-x-fall", "rgb", "2 1 5 7", "-402637 80591 408888 -81714"),
        ("1-5-y-rise", "mmx", "2 1 7 5", "39245 195815 -94903 -474925"),
        ("2-5-y-rise", "rgb", "1 2 11 7", "-81614 -204055 124736 311820"),
        ("2-5-x-fall", "mmx", "0 1 10 8", "-402510 161095 483680 -193381"),
        ("3-5-x-fall", "rgb", "1 1 7 7", "-372040 223331 390105 -233956"),
        ("3-5-y-rise", "mmx", "1 3 7 9", "214438 357339 -248288 -413871"),
        ("4-5-y-rise", "rgb", "1 0 9 6", "-172745 -215965 162639 203265"),
        ("4-5-x-fall", "mmx", "3 3 11 6", "-428818 343158 447892 -358210"),
    ] {
        writeln!(s, "case line-guard-rational-phase-{name}-{device}
d3d 7
d3ddev {device} 32 15 13
d3drs set 22 1
d3dclear 0
d3dviewport {viewport}
d3dline 0xffafe04b {coords}
d3ddump
end");
    }
    for (name, device, bits, coords) in [
        ("1-2-x-rise", "rgb", "32", "-208412 -104130 177884 89018 177884 -104130"),
        ("2-3-x-rise", "rgb", "32", "-330105 -220023 925254 616883 925254 -220023"),
        ("1-2-y-fall", "mmx", "555", "207923 446690 -223255 446690 207923 -415666"),
        ("2-3-y-fall", "mmx", "555", "118349 477881 -318463 477881 118349 -177337"),
        ("2-3-x-rise", "mmx", "32", "-179581 167220 -179581 -119752 250877 167220"),
        ("1-3-y-fall", "rgb", "555", "113611 -340459 -79159 237851 113611 237851"),
        ("1-3-y-fall", "mmx", "555", "-184378 -746156 248858 -746156 -184378 553552"),
        ("1-2-y-fall", "rgb", "555", "215203 -430234 -127072 254316 215203 254316"),
        ("1-3-x-rise", "rgb", "32", "-137876 -45935 557491 185854 557491 -45935"),
        ("2-3-y-fall", "rgb", "555", "268552 -402751 -351048 526649 268552 526649"),
        ("1-3-x-rise", "mmx", "32", "-175651 258658 -175651 -58527 775904 258658"),
        ("1-2-x-rise", "mmx", "32", "390362 -166148 390362 195213 -332360 -166148"),
        ("1-4-x-rise", "rgb", "32", "-151933 -37994 389999 97489 -151933 97489"),
        ("1-4-y-fall", "mmx", "555", "-79646 -284263 -79646 319081 71190 -284263"),
        ("3-4-x-rise", "rgb", "32", "-189497 -142182 242111 181524 -189497 181524"),
        ("3-4-y-fall", "mmx", "555", "-133920 -393295 -133920 178629 295023 -393295"),
        ("1-5-x-fall", "rgb", "32", "-402637 -81714 408888 -81714 -402637 80591"),
        ("1-5-y-rise", "mmx", "555", "39245 195815 -94903 -474925 -94903 195815"),
        ("2-5-y-rise", "rgb", "555", "-81614 -204055 124736 311820 -81614 311820"),
        ("2-5-x-fall", "mmx", "32", "483680 161095 483680 -193381 -402510 161095"),
        ("3-5-x-fall", "rgb", "32", "-372040 -233956 390105 -233956 -372040 223331"),
        ("3-5-y-rise", "mmx", "555", "214438 357339 -248288 -413871 -248288 357339"),
        ("4-5-y-rise", "rgb", "555", "-172745 -215965 162639 203265 -172745 203265"),
        ("4-5-x-fall", "mmx", "32", "447892 343158 447892 -358210 -428818 343158"),
    ] {
        writeln!(s, "case wire-guard-rational-phase-{name}-{device}
d3d 7
d3ddev {device} {bits} 15 13
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3dclear 0
d3dviewport 1 2 8 7
d3dtri 0xffafe04b {coords}
d3ddump
end");
    }

    for (primitive, device, bits, viewport, coords) in [
        ("d3dline", "mmx", "24", "2 0 11 8", "481526 80306 -354886 -59096"),
        ("d3dtri", "mmx", "24", "3 2 8 9", "379583 -426808 -141129 158993 379583 158993"),
        ("d3dline", "mmx", "32", "1 2 10 8", "-801649 -1048370 800172 1046319"),
        ("d3dtri", "mmx", "32", "1 2 8 7", "79773 -170557 -211609 453833 -211609 -170557"),
        ("d3dline", "mmx", "555", "3 2 8 7", "-508892 392696 504904 -389278"),
        ("d3dtri", "mmx", "555", "1 2 12 7", "-346177 -452653 369694 483486 -346177 483486"),
        ("d3dline", "mmx", "565", "2 1 11 6", "349358 271780 -488731 -380067"),
        ("d3dtri", "mmx", "565", "0 2 8 8", "377668 480705 -199073 -253329 -199073 480705"),
        ("d3dline", "rgb", "24", "3 2 7 7", "-211320 176303 288240 -239997"),
        ("d3dtri", "rgb", "24", "1 0 12 7", "-434752 -521834 277763 333184 277763 -521834"),
        ("d3dline", "rgb", "32", "3 1 11 10", "-996938 1042905 997334 -1043123"),
        ("d3dtri", "rgb", "32", "2 0 7 8", "1045605 -990333 -1045475 990337 -1045475 -990333"),
        ("d3dline", "rgb", "555", "3 2 8 8", "172342 254524 -454624 -672039"),
        ("d3dtri", "rgb", "555", "2 1 10 11", "-1041016 744275 1047609 -748623 1047609 744275"),
        ("d3dline", "rgb", "565", "0 2 10 10", "4765 215765 -7955 -370415"),
        ("d3dtri", "rgb", "565", "1 0 11 8", "-106042 29014 115520 -31412 115520 29014"),
    ] {
        let shape = if primitive == "d3dtri" { "wire" } else { "line" };
        writeln!(s, "case {shape}-guard-rational-phase-margin-{device}-{bits}
d3d 7
d3ddev {device} {bits} 15 13
d3drs set 22 1");
        if primitive == "d3dtri" {
            writeln!(s, "d3drs set 8 2
d3drs set 9 2");
        }
        writeln!(s, "d3dclear 0
d3dviewport {viewport}
{primitive} 0xffafe04b {coords}
d3ddump
end");
    }

    for (primitive, device, bits, viewport, coords) in [
        ("d3dline", "mmx", "32", "1 1 13 11", "-4194304 -2097045 4010000 2005107"),
        ("d3dtri", "rgb", "565", "2 1 12 11", "-4000000 -999904 4100000 1025096 -4000000 1025096"),
        ("d3dline", "rgb", "24", "2 0 12 13", "-4194301 -1397993 200 174"),
        ("d3dtri", "mmx", "555", "1 2 13 10", "107 -5 -1599895 4000000 107 4000000"),
    ] {
        let shape = if primitive == "d3dtri" { "wire" } else { "line" };
        writeln!(s, "case {shape}-guard-integral-crossings-{device}-{bits}
d3d 7
d3ddev {device} {bits} 15 13
d3drs set 22 1");
        if primitive == "d3dtri" {
            writeln!(s, "d3drs set 8 2
d3drs set 9 2");
        }
        writeln!(s, "d3dclear 0
d3dviewport {viewport}
{primitive} 0xffafe04b {coords}
d3ddump
end");
    }

    for (shape, device, bits, viewport, coords) in [
        ("line", "mmx", "24", "2 2 7 7", "24413 -25438 -384534 404753"),
        ("line", "mmx", "32", "2 1 11 11", "19502 20267 -459746 -476229"),
        ("line", "mmx", "555", "4 0 7 7", "252 -90 -322442 211356"),
        ("line", "mmx", "565", "1 2 11 10", "1172 3948 -97146 -378969"),
        ("line", "rgb", "24", "3 1 11 10", "-1528 -12698 36688 293030"),
        ("line", "rgb", "32", "4 3 9 9", "-29 -105 52940 149303"),
        ("line", "rgb", "555", "0 1 10 6", "43753 144074 46 98"),
        ("line", "rgb", "565", "2 3 8 7", "326438 -220800 -57488 38966"),
        ("wire", "mmx", "24", "2 2 7 9", "210993 -337334 -112 434 -112 -337334"),
        ("wire", "mmx", "32", "2 1 7 6", "249078 -155498 30 157 30 -155498"),
        ("wire", "mmx", "555", "4 2 9 6", "202105 -230794 -195 406 -195 -230794"),
        ("wire", "mmx", "565", "1 0 9 6", "-78932 87738 26248 -28962 -78932 -28962"),
        ("wire", "rgb", "24", "3 1 9 7", "-240496 -818497 3836 12509 -240496 12509"),
        ("wire", "rgb", "32", "1 2 12 9", "-1310 -356 394818 148192 394818 -356"),
        ("wire", "rgb", "555", "0 2 7 8", "-830306 -577543 293 286 -830306 286"),
        ("wire", "rgb", "565", "4 2 9 10", "-234488 100815 292 -27 -234488 -27"),
        ("wire-outside", "rgb", "565", "2 0 12 7", "-624745 -657866 29 202 29 -657866"),
        ("wire-edge-outside", "mmx", "32", "2 1 7 6", "249078 -155498 30 157 30 -155498"),
    ] {
        let wire = shape.starts_with("wire");
        let (kind, primitive) = if wire { ("wire", "d3dtri") } else { ("line", "d3dline") };
        writeln!(s, "case {kind}-guard-rational-phase-one-end-{shape}-{device}-{bits}
d3d 7
d3ddev {device} {bits} 15 13
d3drs set 22 1");
        if wire {
            writeln!(s, "d3drs set 8 2
d3drs set 9 2");
        }
        writeln!(s, "d3dclear 0
d3dviewport {viewport}
{primitive} 0xffafe04b {coords}
d3ddump
end");
    }

    for (plane, device, bits, size, viewport, coords, colors) in [
        ("x-lower", "rgb", "24", "17 15", "0 0 8 10", "-607690 -511510 72 179", "0x6e7ec3c4/0x9c44e25c"),
        ("y-lower", "rgb", "32", "17 15", "0 0 9 12", "102317 -306844 -12 143", "0xf587bbc7/0x01505d66"),
        ("x-upper", "rgb", "555", "17 15", "4 2 10 11", "243030 -48435 175 136", "0xdcf11003/0x7b4d984b"),
        ("y-upper", "rgb", "565", "17 15", "2 4 14 7", "35030 71331 -496 -1147", "0x8c9b1981/0x4687c9f2"),
        ("x-lower", "mmx", "24", "17 15", "1 2 15 10", "-167356 -71340 224 88", "0x14d9209f/0xf8b36935"),
        ("y-lower", "mmx", "32", "17 15", "2 3 14 11", "-296508 -348828 27969 32937", "0x68f2d4a1/0x051d0f1a"),
        ("x-upper", "mmx", "555", "65 63", "9 17 55 40", "745135 -676204 270 946", "0xdd2ba1b8/0x587070a8"),
        ("y-upper", "mmx", "565", "65 63", "4 13 52 43", "-20210 -61475 90049 269302", "0x2356870c/0xbf082488"),
    ] {
        writeln!(s, "case line-guard-gouraud-one-end-{plane}-{device}-{bits}
d3d 7
d3ddev {device} {bits} {size}
d3drs set 22 1
d3drs set 9 2
d3dclear 0
d3dviewport {viewport}
d3dline {colors} {coords}
d3ddump
end");
    }

    for (direction, device, bits, size, viewport, coords, colors) in [
        ("x-increasing", "rgb", "24", "41 39", "0 5 4 19", "-136924 34336 441756 -110334", "0x11adb8f8/0x608782d7"),
        ("y-increasing", "rgb", "32", "29 27", "3 0 24 26", "-40599 -162920 221475 885376", "0xc35cf8c1/0x1569cdf6"),
        ("y-increasing", "mmx", "565", "41 39", "3 0 17 25", "-106617 -331992 161163 499663", "0x2d4e7dc6/0xd4ab3750"),
        ("x-decreasing", "mmx", "24", "29 27", "3 5 24 21", "68818 654 -70414 -106", "0x5ebd4012/0x8894e4b1"),
    ] {
        writeln!(s, "case line-guard-gouraud-opposite-{direction}-{device}-{bits}
d3d 7
d3ddev {device} {bits} {size}
d3drs set 22 1
d3drs set 9 2
d3dclear 0
d3dviewport {viewport}
d3dline {colors} {coords}
d3ddump
end");
    }
    // Lines that cross a guard plane on their minor axis near a corner.
    for (direction, device, bits, viewport, coords, colors) in [
        ("x-decreasing-two-ends", "rgb", "24", "0 1 13 11", "390401 -390615 -323634 324225", "0xff0b5b4d/0xff63931d"),
        ("y-decreasing-two-ends", "mmx", "32", "2 2 15 13", "-130779 130929 483857 -482853", "0xfff6bb86/0xffbea4d2"),
        ("y-decreasing-one-end", "rgb", "555", "3 1 12 14", "64340 64238 -573098 -573200", "0xff0479f7/0xfffda41b"),
        ("y-increasing-one-end", "mmx", "565", "3 1 10 13", "41236 -40924 -81920 82160", "0xfff279df/0xff2d8c6a"),
        ("x-increasing-flat-two-ends", "mmx", "32", "2 1 12 7", "-552799 -552912 734669 734712", "0xffe6bddd"),
        ("y-increasing-flat-one-end", "mmx", "565", "0 1 13 13", "8191 -7812 -561442 559691", "0xffe73122"),
    ] {
        writeln!(s, "case line-guard-corner-{direction}-{device}-{bits}
d3d 7
d3ddev {device} {bits} 17 15
d3drs set 22 1
d3drs set 9 2
d3dclear 0
d3dviewport {viewport}
d3dline {colors} {coords}
d3ddump
end");
    }

    // The sloped edge cuts a minor-axis guard plane. The other two are axial.
    for (crossing, device, bits, viewport, coords, color) in [
        ("x-two-ends", "rgb", "24", "1 0 16 15", "-171393 172166 141717 -141910 -171393 -141910", "0xff0ad34d"),
        ("y-one-end", "mmx", "32", "1 1 14 14", "227 792088 227 24 -792357 792088", "0xffbb54e9"),
        ("x-one-end", "rgb", "555", "2 1 15 14", "732194 732465 -26998 -27063 -26998 732465", "0xff87f641"),
        ("y-two-ends", "mmx", "565", "1 1 13 14", "654298 -653672 -946790 946486 -946790 -653672", "0xffb19a85"),
    ] {
        writeln!(s, "case wire-guard-corner-{crossing}-{device}-{bits}
d3d 7
d3ddev {device} {bits} 17 15
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3dclear 0
d3dviewport {viewport}
d3dtri {color} {coords}
d3ddump
end");
    }

    // Each candidate guard cut draws the same pixels in the inset viewport.
    for (crossing, device, bits, size, viewport, coords, colors, shade) in [
        ("same-two-ends", "rgb", "24", "17 15", "3 1 12 14", "-990411 993279 823149 -825041", "0xff861a12/0xff861a12", 2),
        ("same-one-end", "mmx", "565", "17 15", "3 0 13 15", "-808855 805880 24689 -24264", "0xff295d7b/0xff295d7b", 2),
        ("flat-one-end", "rgb", "555", "37 35", "5 3 30 22", "-1860 -4373 366289 834743", "0xff1989a3/0xff120809", 1),
        ("flat-two-ends", "mmx", "32", "37 35", "1 1 36 22", "825275 414324 -652483 -327652", "0xff9d905d/0xffea6d33", 1),
    ] {
        writeln!(s, "case line-guard-stable-flat-{crossing}-{device}-{bits}
d3d 7
d3ddev {device} {bits} {size}
d3drs set 22 1
d3drs set 9 {shade}
d3dclear 0
d3dviewport {viewport}
d3dline {colors} {coords}
d3ddump
end");
    }

    for (crossing, device, bits, size, viewport, coords, colors, shade) in [
        ("same-one-outside", "rgb", "24", "17 15", "3 3 14 10", "-638348 -638365 23493 23476 -752 -723", "0xffbad9fa", 2),
        ("same-two-outside", "mmx", "565", "17 15", "2 1 13 11", "1239 1113 529461 529638 -962811 -963322", "0xff8a5376", 2),
        ("flat-two-outside", "rgb", "555", "37 35", "0 0 30 19", "-526621 329853 484 -15 636179 -397747", "0xff3fe9b5/0xff0428e2/0xffcf3cab", 1),
        ("flat-one-outside", "mmx", "32", "37 35", "5 4 31 25", "-54718 -4277 197681 16630 28 382", "0xff4edef2/0xff13d97f/0xff255de6", 1),
    ] {
        writeln!(s, "case wire-guard-stable-flat-{crossing}-{device}-{bits}
d3d 7
d3ddev {device} {bits} {size}
d3drs set 22 1
d3drs set 8 2
d3drs set 9 {shade}
d3dclear 0
d3dviewport {viewport}
d3dtri {colors} {coords}
d3ddump
end");
    }
    writeln!(s, "case line-guard-stable-lastpixel-rgb-24-two-ends
d3d 7
d3ddev rgb 24 33 25
d3dclear 0
d3dviewport 4 2 18 22
d3drs set 22 1
d3drs set 16 0
d3dline 0xff04d4ea -113952 -228119 238728 477241
d3ddump
end
case line-guard-stable-lastpixel-rgb-32-one-end
d3d 7
d3ddev rgb 32 23 20
d3dclear 0
d3dviewport 0 2 14 11
d3drs set 22 1
d3drs set 16 0
d3dline 0xffbdc8f4 -22558 -37667 377366 628873
d3ddump
end
case line-guard-stable-lastpixel-mmx-32-negative-slope
d3d 7
d3ddev mmx 32 26 15
d3dclear 0
d3dviewport 4 1 14 14
d3drs set 22 1
d3drs set 16 0
d3dline 0xff1f3d90 -470786 235614 432172 -215865
d3ddump
end
case line-guard-stable-lastpixel-rgb-565-two-ends
d3d 7
d3ddev rgb 565 16 28
d3dclear 0
d3dviewport 2 4 8 22
d3drs set 22 1
d3drs set 16 0
d3dline 0xff80aff8 -220310 -660982 190850 572498
d3ddump
end
case line-guard-stable-lastpixel-enabled-control
d3d 7
d3ddev rgb 32 23 29
d3dclear 0
d3dviewport 3 1 16 21
d3drs set 22 1
d3drs set 16 1
d3dline 0xff942348 745976 319814 -35910 -15280
d3ddump
end");
    writeln!(s, "case wire-guard-stable-lastpixel-mmx-555-two-outside
d3d 7
d3ddev mmx 555 20 20
d3dclear 0
d3dviewport 2 2 16 13
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 0
d3dtri 0xff5506a2 -375681 188054 180 218 330303 -164938
d3ddump
end
case wire-guard-stable-lastpixel-rgb-555-one-outside
d3d 7
d3ddev rgb 555 27 26
d3dclear 0
d3dviewport 3 0 22 19
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 0
d3dtri 0xff3c44b1 -14525 -24309 -22252 -16714 342420 256790
d3ddump
end
case wire-guard-stable-lastpixel-rgb-32-two-outside
d3d 7
d3ddev rgb 32 23 20
d3dclear 0
d3dviewport 0 1 20 10
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 0
d3dtri 0xff02e25f -50018 -52873 610330 644161 94 183
d3ddump
end
case wire-guard-stable-lastpixel-mmx-32-flat
d3d 7
d3ddev mmx 32 17 17
d3dclear 0
d3dviewport 4 4 13 11
d3drs set 22 1
d3drs set 8 2
d3drs set 9 1
d3drs set 16 0
d3dtri 0xff8ee06d/0xff5a9418/0xffc11492 156 131 -17368 19728 401665 -448603
d3ddump
end
case wire-guard-stable-lastpixel-enabled-control
d3d 7
d3ddev rgb 32 19 23
d3dclear 0
d3dviewport 3 2 9 11
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 1
d3dtri 0xff5926d5 312574 273517 -13386 -11698 -18145 8540
d3ddump
end");
    writeln!(s, "case line-guard-stable-alpha-rgb-32-two-ends
d3d 7
d3ddev rgb 32 19 22
d3dclear 0
d3dviewport 2 3 10 18
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x55041bb0/0xd5041bb0 -370835 -247111 420859 280685
d3ddump
end
case line-guard-stable-alpha-mmx-24-lastpixel
d3d 7
d3ddev mmx 24 34 28
d3dclear 0
d3dviewport 4 3 29 25
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0xc6a437e/0xac6a437e 224423 -784246 -6069 22476
d3ddump
end
case line-guard-stable-alpha-rgb-565-one-end
d3d 7
d3ddev rgb 565 29 32
d3dclear 0
d3dviewport 3 2 23 21
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x47272134/0xf4272134 642716 467461 -1290 -907
d3ddump
end
case line-guard-stable-alpha-mmx-555-two-ends
d3d 7
d3ddev mmx 555 36 23
d3dclear 0
d3dviewport 4 4 18 16
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x3fd82dfe/0x9cd82dfe -339712 113504 639371 -212857
d3ddump
end");
    writeln!(s, "case wire-guard-stable-alpha-mmx-24-two-outside
d3d 7
d3ddev mmx 24 21 32
d3dclear 0
d3dviewport 3 2 12 16
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 0
d3dtri 0x3c9b8f71/0x8c9b8f71/0xc19b8f71 -156660 313761 -12129 -19408 130403 -260365
d3ddump
end
case wire-guard-stable-alpha-rgb-32-one-outside
d3d 7
d3ddev rgb 32 16 29
d3dclear 0
d3dviewport 2 1 8 15
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 1
d3dtri 0x120bd7f/0x5b20bd7f/0xcf20bd7f -15833 -54023 100722 342264 -15004 20669
d3ddump
end
case wire-guard-stable-alpha-rgb-555-two-outside
d3d 7
d3ddev rgb 555 32 22
d3dclear 0
d3dviewport 4 3 22 16
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 0
d3dtri 0x176cdf6d/0x496cdf6d/0xed6cdf6d 130731 87165 -254943 -169951 15988 -5595
d3ddump
end
case wire-guard-stable-alpha-mmx-565-one-outside
d3d 7
d3ddev mmx 565 15 21
d3dclear 0
d3dviewport 0 3 14 10
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 1
d3dtri 0x778e094/0x8a78e094/0xf378e094 -18591 16488 271169 -237052 238 63
d3ddump
end");
    writeln!(s, "case wire-guard-offscreen-mmx-24-bottom-right
d3d 7
d3ddev mmx 24 32 16
d3dclear 0
d3dviewport 0 2 23 12
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 0
d3dtri 0x3294fb71/0x7a94fb71/0xe694fb71 -187323 375122 266277 -532078 266277 375122
d3ddump
end
case wire-guard-offscreen-rgb-565-flat-top
d3d 7
d3ddev rgb 565 18 23
d3dclear 0
d3dviewport 4 3 11 16
d3drs set 22 1
d3drs set 8 2
d3drs set 9 1
d3drs set 16 0
d3dtri 0x3b2c73db/0x8b9d362c/0xeed8d55e -296917 -159777 142899 -159777 255 88
d3ddump
end
case wire-guard-offscreen-rgb-555-top-right
d3d 7
d3ddev rgb 555 24 25
d3dclear 0
d3dviewport 1 3 21 17
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 0
d3dtri 0x359898ba/0x529898ba/0xd29898ba 380968 -225204 -337880 -225204 380968 254028
d3ddump
end
case wire-guard-offscreen-mmx-32-lastpixel
d3d 7
d3ddev mmx 32 24 29
d3dclear 0
d3dviewport 4 0 17 29
d3drs set 22 1
d3drs set 8 2
d3drs set 9 2
d3drs set 16 1
d3dtri 0x2d771064/0xbc771064/0xe6771064 11919 16363 -883677 1767958 1359803 -2719002
d3ddump
end");
    writeln!(s, "case line-guard-wide-alpha-horizontal-long
d3d 7
d3ddev rgb 565 16 24
d3dclear 0
d3dviewport 1 1 12 20
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x5fe0b020/0xd7e0b020 328831249 171 -957269478 171
d3ddump
end
case line-guard-wide-alpha-vertical-lastpixel-off
d3d 7
d3ddev rgb 24 17 19
d3dclear 0
d3dviewport 1 2 13 14
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x31b05b0/0xed1b05b0 107 -9985558 107 12672947
d3ddump
end
case line-guard-wide-alpha-diagonal-increasing
d3d 7
d3ddev mmx 32 16 19
d3dclear 0
d3dviewport 1 1 12 15
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x3dfc40ca/0xdafc40ca 3589375 3589387 -182720 -182708
d3ddump
end
case line-guard-wide-alpha-diagonal-decreasing-one-end
d3d 7
d3ddev rgb 555 18 22
d3dclear 0
d3dviewport 1 1 14 18
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x36e03f4b/0x9de03f4b -39438 39735 2651622 -2651325
d3ddump
end
case line-guard-wide-alpha-rational-two-ends
d3d 7
d3ddev mmx 24 22 17
d3dclear 0
d3dviewport 3 1 16 13
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x216a7033/0xdc6a7033 -3352888 -838145 104832 26285
d3ddump
end
case line-guard-wide-alpha-rational-one-end
d3d 7
d3ddev rgb 555 22 20
d3dclear 0
d3dviewport 2 2 17 15
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x11c28b09/0x9dc28b09 2220864 -555031 -11068 2952
d3ddump
end");
    writeln!(s, "case guard-wide-integral-line-two-ends-period-8
d3d 7
d3ddev mmx 555 22 17
d3dclear 0
d3dviewport 4 0 16 14
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x2b4c88a4/0x8e4c88a4 614388 -1637752 -506205 1350496
d3ddump
end
case guard-wide-integral-line-one-end-period-65001
d3d 7
d3ddev mmx 24 20 23
d3dclear 0
d3dviewport 3 1 15 19
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x4e8ec783/0xcd8ec783 3770577 1550012 -64482 -26409
d3ddump
end
case guard-wide-integral-line-one-end-period-8191
d3d 7
d3ddev rgb 32 21 19
d3dclear 0
d3dviewport 0 0 19 16
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x1602e604/0x1602e604 -2016785 3120763 37287 -57345
d3ddump
end
case guard-wide-integral-wire-two-ends-period-131056
d3d 7
d3ddev mmx 565 18 20
d3dclear 0
d3dviewport 0 0 16 17
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3drs set 8 2
d3dtri 0x40346bb6/0xc2346bb6/0x76346bb6 -1245040 418787 3341920 -1123488 -1245040 -1123488
d3ddump
end
case guard-wide-integral-wire-one-end-period-18301
d3d 7
d3ddev rgb 565 19 22
d3dclear 0
d3dviewport 1 0 16 19
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3drs set 8 2
d3dtri 0x2ecd497b/0xa5cd497b/0x71cd497b 1364891 658320 -25985 -12456 -25985 658320
d3ddump
end
case guard-wide-integral-wire-near-corners-period-65528
d3d 7
d3ddev rgb 24 36 29
d3dclear 0
d3dviewport 4 0 30 26
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3drs set 8 2
d3dtri 0x1ed0a4f7/0xbad0a4f7/0x75d0a4f7 -2162432 -2162399 3472976 3472923 3472976 -2162399
d3ddump
end");
    writeln!(s, "case guard-integral-lastpixel-off-line-two-ends
d3d 7
d3ddev mmx 24 19 27
d3dclear 0
d3dviewport 1 1 16 23
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x3761d2f4/0xa861d2f4 3972627 -1305374 -1318759 433658
d3ddump
end
case guard-integral-lastpixel-off-line-visible-last-x
d3d 7
d3ddev rgb 32 24 20
d3dclear 0
d3dviewport 2 0 19 17
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x14af6f1c/0xc0af6f1c -1873384 -1271215 236 170
d3ddump
end
case guard-integral-lastpixel-off-line-visible-first-y
d3d 7
d3ddev rgb 565 39 33
d3dclear 0
d3dviewport 4 1 32 29
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x149799d4/0xc09799d4 240 170 -803904 3350770
d3ddump
end
case guard-integral-lastpixel-off-wire-near-corners
d3d 7
d3ddev mmx 555 37 34
d3dclear 0
d3dviewport 2 1 33 30
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x62ba2ed1/0xa3ba2ed1/0x6bba2ed1 2153957 2154225 -3882073 -3882542 2153957 -3882542
d3ddump
end
case guard-integral-lastpixel-off-wire-two-ends
d3d 7
d3ddev mmx 565 37 25
d3dclear 0
d3dviewport 3 1 32 21
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x2c1cf066/0xfb1cf066/0x731cf066 1561000 195262 -3590472 -448672 1561000 -448672
d3ddump
end
case guard-integral-lastpixel-off-wire-visible-end
d3d 7
d3ddev mmx 32 23 39
d3dclear 0
d3dviewport 0 4 20 32
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x148d5701/0xc08d5701/0x648d5701 -686608 -614359 147 106 -686608 106
d3ddump
end");
    writeln!(s, "case guard-integral-minor-axis-line-narrow-no-lastpixel
d3d 7
d3ddev mmx 565 39 35
d3dclear 0
d3dviewport 4 4 32 28
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x286e2a98/0x966e2a98 789428 789320 -292 -280
d3ddump
end
case guard-integral-minor-axis-line-y-major-no-lastpixel
d3d 7
d3ddev mmx 32 25 37
d3dclear 0
d3dviewport 4 1 18 33
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x28259334/0x96259334 1247166 1247226 -127 -143
d3ddump
end
case guard-integral-minor-axis-line-two-cuts-lastpixel
d3d 7
d3ddev rgb 32 31 33
d3dclear 0
d3dviewport 2 1 26 29
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x2888c113/0x9688c113 2293421 2290934 -1376063 -1374686
d3ddump
end
case guard-integral-minor-axis-wire-narrow-no-lastpixel
d3d 7
d3ddev mmx 24 38 39
d3dclear 0
d3dviewport 4 2 31 34
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x28d9bdec/0x96d9bdec/0x69d9bdec 328648 -329706 -262 509 -262 -329706
d3ddump
end
case guard-integral-minor-axis-wire-two-cuts-no-lastpixel
d3d 7
d3ddev rgb 555 23 29
d3dclear 0
d3dviewport 1 2 19 24
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x2859bc1f/0x9659bc1f/0x6959bc1f -589720 589084 3210672 -3206755 -589720 -3206755
d3ddump
end
case guard-integral-minor-axis-wire-two-cuts-lastpixel
d3d 7
d3ddev mmx 555 39 31
d3dclear 0
d3dviewport 4 3 32 25
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3drs set 8 2
d3dtri 0x2843f4d1/0x9643f4d1/0x6943f4d1 3206976 3210264 -981632 -982760 -981632 3210264
d3ddump
end");
    writeln!(s, "case guard-exact-corner-line-low-low
d3d 7
d3ddev mmx 24 36 25
d3dclear 0
d3dviewport 3 3 31 20
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x20c3fe54/0xc1c3fe54 68 98 -2788102 -2789347
d3ddump
end
case guard-exact-corner-line-low-high
d3d 7
d3ddev rgb 24 38 24
d3dclear 0
d3dviewport 4 4 32 18
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x20b4383e/0xc1b4383e 505 309 -3565709 3521703
d3ddump
end
case guard-exact-corner-line-high-low-two-cuts
d3d 7
d3ddev mmx 565 37 40
d3dclear 0
d3dviewport 3 4 32 34
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x20fa41db/0xc1fa41db 3989070 -3997216 -3465675 3472976
d3ddump
end
case guard-exact-corner-wire-high-low
d3d 7
d3ddev mmx 555 40 40
d3dclear 0
d3dviewport 3 2 35 36
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x200fab72/0xc10fab72/0x7c0fab72 179 516 2875183 -2905772 2875183 516
d3ddump
end
case guard-exact-corner-wire-high-high-two-cuts
d3d 7
d3ddev rgb 555 36 26
d3dclear 0
d3dviewport 1 4 33 20
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x20b5aff2/0xc1b5aff2/0x7cb5aff2 2553817 2555584 -2029888 -2031376 -2029888 2555584
d3ddump
end
case guard-exact-corner-wire-low-low-two-cuts
d3d 7
d3ddev mmx 565 23 27
d3dclear 0
d3dviewport 3 3 18 22
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3drs set 8 2
d3dtri 0x2047f86b/0xc147f86b/0x7c47f86b -2158352 -2162432 3466091 3472976 3466091 -2162432
d3ddump
end");
    writeln!(s, "case guard-near-corner-integral-line-low-low
d3d 7
d3ddev mmx 555 31 38
d3dclear 0
d3dviewport 3 4 26 32
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3dline 0x20e2c167/0xc1e2c167 -2959988 -2968875 247 450
d3ddump
end
case guard-near-corner-integral-line-low-high
d3d 7
d3ddev rgb 24 28 37
d3dclear 0
d3dviewport 3 5 23 30
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x20956319/0xc1956319 -2996573 2970548 388 182
d3ddump
end
case guard-near-corner-integral-line-high-low
d3d 7
d3ddev rgb 565 25 40
d3dclear 0
d3dviewport 1 3 22 35
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3dline 0x20d55900/0xc1d55900 302 221 913354 -920363
d3ddump
end
case guard-near-corner-integral-wire-low-low
d3d 7
d3ddev mmx 32 34 38
d3dclear 0
d3dviewport 1 2 31 34
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x20f9c284/0xc1f9c284/0x7cf9c284 280 169 -2434875 -2430916 280 -2430916
d3ddump
end
case guard-near-corner-integral-wire-high-high-two-cuts
d3d 7
d3ddev mmx 24 21 30
d3dclear 0
d3dviewport 4 2 15 26
d3drs set 22 1
d3drs set 9 2
d3drs set 16 0
d3drs set 8 2
d3dtri 0x20ab3a53/0xc1ab3a53/0x7cab3a53 2974940 2969169 -2581792 -2576539 2974993 -2576578
d3ddump
end
case guard-near-corner-integral-wire-high-high-lastpixel
d3d 7
d3ddev rgb 32 24 41
d3dclear 0
d3dviewport 3 4 19 35
d3drs set 22 1
d3drs set 9 2
d3drs set 16 1
d3drs set 8 2
d3dtri 0x20912328/0xc1912328/0x7c912328 -3691391 -3682102 4084539 4074604 4084539 -3682102
d3ddump
end");
    s
}

pub fn d3d7rowspill() -> String {
    let mut s = String::from("# kikizake suite d3d7rowspill: 24-bit spans reaching the next row.
# x86 only
");
    for device in ["rgb", "mmx"] {
        for (width, tri) in [(5, "51 17 79 17 64 0"), (7, "104 19 80 0 70 21"),
                             (8, "109 5 114 18 112 0"), (10, "159 18 117 3 112 0")] {
            writeln!(s, "case spill-{device}-{width}
d3d 7
d3ddev {device} 24 {width} 3
d3drs set 22 1
d3dclear 0xff010203
d3dtri 0xff6ba3fb {tri} z 500
d3ddump");
            writeln!(s, "d3drs set 27 1
d3drs set 19 2
d3drs set 20 2
d3dtri 0xff1a2b3c {tri}
d3ddump
end");
            if width != 7 {
                writeln!(s, "case depth-{device}-{width}
d3d 7
d3ddev {device} 24 {width} 3 z16
d3drs set 22 1
d3dclear 0xff010203 z 1000
d3dtri 0xff6ba3fb {tri} z 500
d3ddump
d3dzdump
end");
            }
        }
    }
    s
}

pub fn d3d7rampclip() -> String {
    let mut s = String::from("# kikizake suite d3d7rampclip: clipping a ramp triangle with a far vertex.
# x86 only
");
    let [a, b, c] = ["-937880254 -1131076774", "165 -28", "18 96"];
    let mut tris: Vec<String> = [[a, b, c], [a, c, b], [b, a, c], [b, c, a], [c, a, b], [c, b, a]]
        .iter().map(|p| p.join(" ")).collect();
    tris.extend([
        "-449486022 494317535 30 40 57 157",
        "-1009777481 709330657 165 -28 1 56",
        "115 156 70757820 -125010146 -12 102",
        "106926096 -93575778 90 106 -12 102",
        "96 96 11 77 1330 -1761",
        "557569080 697475131 45 19 30 40",
    ].map(str::to_owned));
    for (i, coords) in tris.iter().enumerate() {
        writeln!(s, "case ramp-guard-{i}
d3d 2
d3ddev ramp 565 6 6
d3drs set 22 1
d3dclear 0
d3dtri 0xffffffff {coords}
d3ddump");
        writeln!(s, "d3drs set 14 0
d3dclear 0
d3dtri 0x10ff0022/0x90aabbcc/0xff001122 {coords}
d3ddump
end");
    }
    for (i, (w, h, coords)) in [
        (1, 7, "554277618 137 0 81 1 -1937463075"),
        (1, 9, "11 -1683705410 0 112 650554527 52"),
        (1, 6, "2 -1069310508 0 18 410173298 38"),
        (5, 7, "16 81 0 81 1 -1937463075"),
        (10, 7, "16 81 0 81 1 -1937463075"),
        (4, 7, "16 81 0 81 1 -1937463075"),
    ].iter().enumerate() {
        writeln!(s, "case ramp-left-{i}
d3d 2
d3ddev ramp 24 {w} {h}
d3drs set 22 1
d3dclear 0xff010203
d3dtri 0xffffffff {coords}
d3ddump
end");
    }
    // These inputs produce a clipped Y of 2^-24 on a one-row target.
    // Each triangle draws inside the viewport, across all four color formats.
    for (w, coords) in [
        (1, "-1 0 16777216 1 0 15"),
        (2, "-17 0 33554432 1 0 15"),
        (3, "1 0 -33554432 17 0 15"),
    ] {
        for fmt in ["565", "555", "24", "32"] {
            for (mode, (depth, colors)) in [
                (1, "0xffffffff"),
                (0, "0xffffffff"),
                (0, "0x10ff0022/0x90aabbcc/0xff001122"),
            ].into_iter().enumerate() {
                writeln!(s, "case ramp-projected-row-{w}-{fmt}-{mode}
d3d 2
d3ddev ramp {fmt} {w} 1
d3drs set 22 1
d3drs set 14 {depth}
d3dclear 0
d3dtri {colors} {coords}
d3ddump
end");
            }
        }
    }
    s
}
