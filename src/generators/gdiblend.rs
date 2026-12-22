//! The blend suite: AlphaBlend, TransparentBlt, GradientFill, MaskBlt, PlgBlt.
use super::*;

pub fn blend() -> String {
    let mut s = String::from("# kikizake suite blend: AlphaBlend, TransparentBlt, GradientFill, MaskBlt, PlgBlt (SPEC.md). Made by `kikizake gen blend`.\n");
    let mut r = XorShift32::new(0xb1e0_0000);
    // AlphaBlend with every constant alpha, 32 bpp onto 32 bpp, 64 random pixel pairs each
    for a in 0..256 {
        writeln!(s, "case constant-{a}\ndib 0 8 8 32\nfill 0 {}\ndib 1 8 8 32\nfill 1 {}\nalphablend 0 0 0 8 8 1 0 0 8 8 {a} 0\ndump 0\nend", r.next(), r.next());
    }
    // per pixel alpha (AC_SRC_ALPHA) with constant alphas
    for (i, a) in [255, 254, 128, 127, 64, 1, 0, 200].iter().enumerate() {
        for k in 0..4 {
            writeln!(s, "case perpixel-{i}-{k}\ndib 0 8 8 32\nfill 0 {}\ndib 1 8 8 32\nfill 1 {}\nalphablend 0 0 0 8 8 1 0 0 8 8 {a} 1\ndump 0\nend", r.next(), r.next());
        }
    }
    // premultiplied sources (color <= alpha), the documented case
    for k in 0..8 {
        writeln!(s, "case premul-{k}\ndib 0 8 8 32\nfill 0 {}\ndib 1 8 8 32", r.next());
        for y in 0..8 {
            for x in 0..8 {
                let a = r.range(0, 255) as u32;
                let c = |r: &mut XorShift32| r.range(0, a as i64) as u32;
                writeln!(s, "poke 1 {x} {y} {:02x}{:02x}{:02x}{a:02x}", c(&mut r), c(&mut r), c(&mut r));
            }
        }
        writeln!(s, "alphablend 0 0 0 8 8 1 0 0 8 8 {} 1\ndump 0\nend", *r.pick(&[255, 128, 77]));
    }
    // between formats, stretched, clipped, out of bounds
    for i in 0..120 {
        writeln!(s, "case alpha-{i}");
        let df = *r.pick(FORMATS);
        let sf = *r.pick(&[(32, ""), (32, ""), (24, ""), (16, ""), (8, "")]);
        let (w, h, sw, sh) = (r.range(1, 10), r.range(1, 8), r.range(1, 10), r.range(1, 8));
        let (l, _) = dib_line(&mut r, 0, w, h, &df, false);
        writeln!(s, "{l}\nfill 0 {}", r.next());
        let (l, _) = dib_line(&mut r, 1, sw, sh, &sf, false);
        writeln!(s, "{l}\nfill 1 {}", r.next());
        if r.chance(4) {
            writeln!(s, "clip 0 1 1 {} {}", w, h);
        }
        let flat = r.chance(2);
        let (dw, dh) = if flat { (r.range(0, sw), r.range(0, sh)) } else { (r.range(-1, w + 2), r.range(-1, h + 2)) };
        let (qw, qh) = if flat { (dw, dh) } else { (r.range(-1, sw + 1), r.range(-1, sh + 1)) };
        writeln!(s, "alphablend 0 {} {} {dw} {dh} 1 {} {} {qw} {qh} {} {}\ndump 0\nend", r.range(-2, w), r.range(-2, h), r.range(-1, sw - 1), r.range(-1, sh - 1), *r.pick(&[255, 128, 30, 0, 254]), r.range(0, 1));
    }
    // TransparentBlt: the key color, between formats, stretched
    for i in 0..80 {
        writeln!(s, "case transparent-{i}");
        let df = *r.pick(FORMATS);
        let sf = *r.pick(FORMATS);
        let (w, h, sw, sh) = (r.range(1, 10), r.range(1, 8), r.range(1, 10), r.range(1, 8));
        let (l, _) = dib_line(&mut r, 0, w, h, &df, false);
        writeln!(s, "{l}\nfill 0 {}", r.next());
        let (l, spal) = dib_line(&mut r, 1, sw, sh, &sf, false);
        writeln!(s, "{l}\nfill 1 {}", r.next());
        // (a key that some source pixels have)
        let key = if spal.is_empty() { r.next() & 0xffffff } else { *r.pick(&spal) };
        let key = if sf.0 == 32 && !r.chance(3) { 0 } else { key };
        if sf.0 >= 24 && key == 0 {
            writeln!(s, "poke 1 0 0 {}", "00".repeat(sf.0 as usize / 8));
        }
        let flat = r.chance(2);
        let (dw, dh) = if flat { (sw, sh) } else { (r.range(1, w + 2), r.range(1, h + 2)) };
        writeln!(s, "transparent 0 {} {} {dw} {dh} 1 0 0 {sw} {sh} #{key:06x}\ndump 0\nend", r.range(-2, w), r.range(-2, h));
    }
    // GradientFill: rectangles (both directions) of every width and height up to 12, triangles
    // (the color-table rectangles in cases of their own, after: gradrect8-*)
    let mut s8 = String::new();
    for mode in 0..2 {
        for n in 1..=12 {
            writeln!(s, "case gradrect-{mode}-{n}");
            writeln!(s8, "case gradrect8-{mode}-{n}");
            for f in [(32, ""), (24, ""), (16, ""), (16, " 565"), (8, "")] {
                let o = if f.0 == 8 { &mut s8 } else { &mut s };
                let (w, h) = if mode == 0 { (n, 2) } else { (2, n) };
                writeln!(o, "dib 0 {w} {h} {}{}", f.0, f.1);
                let c = |r: &mut XorShift32| format!("{} {} {} {}", r.next() & 0xffff, r.next() & 0xffff, r.next() & 0xffff, r.next() & 0xffff);
                writeln!(o, "gradrect 0 {mode} 0 0 {} {w} {h} {}\ndump 0", c(&mut r), c(&mut r));
            }
            writeln!(s, "end");
            writeln!(s8, "end");
        }
    }
    s.push_str(&s8);
    // (a random stream of their own: the cases after keep theirs)
    let mut q = XorShift32::new(0x6ead_0001);
    let c16 = |q: &mut XorShift32, lo: u32| format!("{} {} {} {}", lo + q.next() % (0x1_0000 - lo), lo + q.next() % (0x1_0000 - lo), lo + q.next() % (0x1_0000 - lo), lo + q.next() % (0x1_0000 - lo));
    // triangles in every format
    for i in 0..36 {
        let f = [(16, ""), (16, " 565"), (24, ""), (8, ""), (4, ""), (1, "")][i % 6];
        writeln!(s, "case gradtri-fmt-{i}\ndib 0 16 16 {}{}", f.0, f.1);
        let v = |q: &mut XorShift32| format!("{} {} {}", q.range(-4, 20), q.range(-4, 20), c16(q, 0));
        writeln!(s, "gradtri 0 {} {} {}\ndump 0\nend", v(&mut q), v(&mut q), v(&mut q));
    }
    // channels near the top (0xff00 and above): triangles and rectangles
    for i in 0..24 {
        let v = |q: &mut XorShift32| format!("{} {} {}", q.range(-4, 20), q.range(-4, 20), c16(q, 0xfe00));
        writeln!(s, "case gradtri-hi-{i}\ndib 0 16 16 32\ngradtri 0 {} {} {}\ndump 0\nend", v(&mut q), v(&mut q), v(&mut q));
        writeln!(s, "case gradrect-hi-{i}\ndib 0 16 4 32\ngradrect 0 {} 0 0 {} 16 4 {}\ndump 0\nend", i % 2, c16(&mut q, 0xfe00), c16(&mut q, 0xfe00));
    }
    // the color tables' dither: 16 by 16 ramps of one channel at a time, and random ones
    for (i, f) in [8, 4, 1].iter().enumerate() {
        for ch in 0..3 {
            let mut c0 = [0u32; 4];
            let mut c1 = [0u32; 4];
            c1[ch] = 0xffff;
            let cs = |c: [u32; 4]| format!("{} {} {} {}", c[0], c[1], c[2], c[3]);
            writeln!(s, "case gradrect-dither-{f}-{ch}\ndib 0 16 16 {f}\ngradrect 0 0 0 0 {} 16 16 {}\ndump 0\ngradrect 0 1 0 0 {} 16 16 {}\ndump 0\nend", cs(c0), cs(c1), cs(c0), cs(c1));
            c0[ch] = 0x8000;
            writeln!(s, "case gradrect-flat-{f}-{ch}\ndib 0 16 16 {f}\ngradrect 0 0 0 0 {} 16 16 {}\ndump 0\nend", cs(c0), cs(c0));
        }
        for j in 0..4 {
            writeln!(s, "case gradrect-dither-{f}-r{j}\ndib 0 16 16 {f}\ngradrect 0 {} 0 0 {} 16 16 {}\ndump 0\nend", i.wrapping_add(j) % 2, c16(&mut q, 0), c16(&mut q, 0));
        }
    }
    for i in 0..60 {
        writeln!(s, "case gradtri-{i}\ndib 0 16 16 32");
        let v = |r: &mut XorShift32| format!("{} {} {} {} {} {}", r.range(-4, 20), r.range(-4, 20), r.next() & 0xffff, r.next() & 0xffff, r.next() & 0xffff, r.next() & 0xffff);
        writeln!(s, "gradtri 0 {} {} {}\ndump 0\nend", v(&mut r), v(&mut r), v(&mut r));
    }
    writeln!(s, "case gradrect-edges\ndib 0 6 4 32\ngradrect 0 0 4 0 65535 0 0 0 1 4 0 65535 0 0\ndump 0\ngradrect 0 1 -2 -2 0 0 65535 0 9 9 65535 65535 0 0\ndump 0\ngradrect 0 0 2 1 0 0 0 0 2 3 65535 65535 65535 0\ndump 0\nend");
    // the edges: palette sources, a source rectangle outside the source, formats apart
    writeln!(s, "case alpha-palette\ndib 0 4 2 32\nfill 0 1\ndib 1 4 2 8\nfill 1 2\nalphablend 0 0 0 4 2 1 0 0 4 2 128 0\ndump 0\nend");
    // palette sources of each depth onto 32 bpp, at several constant alphas (their alpha;
    // fixed fills: the random stream of the cases after stays as it was)
    for bpp in [1, 4, 8] {
        for sca in [0, 1, 127, 254, 255] {
            writeln!(s, "case alpha-palette-{bpp}-{sca}\ndib 0 4 2 32\nfill 0 {}\ndib 1 4 2 {bpp}\nfill 1 {}\nalphablend 0 0 0 4 2 1 0 0 4 2 {sca} 0\ndump 0\nend", 0x8040_2010u32.wrapping_add(sca), 0x0123_4567u32.wrapping_mul(bpp));
        }
    }
    // AlphaBlend stretched onto 32 bpp (a random stream of its own)
    let mut q = XorShift32::new(0xa1fa_0001);
    for i in 0..24 {
        let sf = [32, 24, 16, 8][i % 4];
        let (sw, sh) = (q.range(1, 7), q.range(1, 6));
        writeln!(s, "case alpha-stretch-{i}\ndib 0 10 8 32\nfill 0 {}\ndib 1 6 5 {sf}\nfill 1 {}", q.next(), q.next());
        writeln!(s, "alphablend 0 {} {} {} {} 1 {} {} {sw} {sh} {} {}\ndump 0\nend", q.range(-1, 4), q.range(-1, 4), q.range(1, 11), q.range(1, 9), q.range(0, 6 - sw + 1), q.range(0, 5 - sh + 1), q.range(0, 256), (sf == 32 && q.chance(2)) as u8);
    }
    writeln!(s, "case transparent-outside\ndib 0 4 2 32\nfill 0 1\ndib 1 4 2 32\nfill 1 2\ntransparent 0 0 0 4 2 1 1 0 4 2 #000000\ndump 0\nend");
    // the key comparison measured exactly (#654): the key itself against the colors one off
    // in each channel direction, onto a lossy 1 bpp target (white-filled, so a keyed pixel
    // and a black-mapped pixel differ) and a 32 bpp one — exact in the source's own colors,
    // or anything converting equal would drop the neighbors too
    for (n, dest) in [("mono", "1"), ("true", "32")] {
        let mut px = String::new();
        // (the pokes in memory order: blue, green, red, zero)
        for (i, c) in ["80808000", "81808000", "80818000", "80808100", "80807f00", "807f8000", "7f808000", "00000000"].iter().enumerate() {
            writeln!(px, "poke 1 {i} 0 {c}");
        }
        writeln!(s, "case transkey-{n}\ndib 0 8 1 {dest}\nbrush 0 solid #ffffff\npatblt 0 0 0 8 1 0xf00021\ndib 1 8 1 32\nfill 1 0\n{px}transparent 0 0 0 8 1 1 0 0 8 1 #808080\ndump 0\nend");
    }
    writeln!(s, "case maskblt-formats\ndib 0 4 2 32\nfill 0 1\ndib 1 4 2 24\nfill 1 2\ndib 2 4 2 1\nfill 2 3\nmaskblt 0 0 0 4 2 1 0 0 2 0 0 0xaacc0020\ndump 0\nend");
    // MaskBlt between formats: the conversion lattice, two seeds each
    for (df, sf) in [(1, 32), (32, 1), (8, 32), (32, 8), (24, 32), (32, 24), (16, 32), (32, 16), (8, 1), (1, 8), (4, 32), (24, 8)] {
        for (seed, brush) in [(1, 0x2b1c), (7, 0x12c8d4)] {
            writeln!(s, "case maskfmt-{df}-{sf}-{seed}
dib 0 6 3 {df}
fill 0 {seed}
dib 1 6 3 {sf}
fill 1 {seed}
dib 2 6 3 1
fill 2 3
brush 0 solid #{brush:06x}
maskblt 0 0 0 6 3 1 0 0 2 0 0 0xaacc0020
dump 0
end");
        }
    }
    // MaskBlt: random quaternary operations, monochrome masks
    for i in 0..80 {
        writeln!(s, "case maskblt-{i}");
        let df = *r.pick(&[(32, ""), (24, ""), (8, ""), (16, "")]);
        let (w, h) = (r.range(1, 10), r.range(1, 8));
        let (l, _) = dib_line(&mut r, 0, w, h, &df, false);
        writeln!(s, "{l}\nfill 0 {}", r.next());
        let (l, _) = dib_line(&mut r, 1, w, h, &df, false);
        writeln!(s, "{l}\nfill 1 {}", r.next());
        writeln!(s, "brush 0 solid #{:06x}", r.next() & 0xffffff);
        let mask = if r.chance(5) { "none".to_string() } else if r.chance(2) { "2".into() } else { "3".into() };
        if mask == "2" {
            writeln!(s, "ddb 2 mono {} {}\nfill 2 {}", w.wrapping_add(2), h.wrapping_add(2), r.next());
        } else if mask == "3" {
            writeln!(s, "dib 3 {} {} 1\nfill 3 {}", w.wrapping_add(2), h.wrapping_add(2), r.next());
        }
        let rop4 = (r.next() & 0xff) << 24 | (r.next() & 0xff) << 16 | (r.next() & 0xffff);
        let rop4 = if r.chance(3) { 0xAACC0020 } else { rop4 };
        writeln!(s, "maskblt 0 {} {} {} {} 1 {} {} {mask} {} {} {rop4:#x}\ndump 0\nend", r.range(-1, 2), r.range(-1, 2), r.range(0, w + 1), r.range(0, h + 1), r.range(0, 2), r.range(0, 2), r.range(0, 2), r.range(0, 2));
    }
    // PlgBlt: rotations, mirrors, shears, scales
    for i in 0..60 {
        writeln!(s, "case plgblt-{i}\ndib 0 16 16 32\nfill 0 {}\ndib 1 6 5 32\nfill 1 {}", r.next(), r.next());
        let (x0, y0) = (r.range(0, 15), r.range(0, 15));
        let (ax, ay, bx, by) = match i % 4 {
            0 => (6, 0, 0, 5),
            1 => (0, 6, -5, 0),
            2 => (-6, 0, 0, -5),
            _ => (r.range(-8, 8), r.range(-8, 8), r.range(-8, 8), r.range(-8, 8)),
        };
        writeln!(s, "plgblt 0 {x0} {y0} {} {} {} {} 1 0 0 6 5", x0 + ax, y0 + ay, x0 + bx, y0 + by);
        writeln!(s, "dump 0\nend");
    }
    // PlgBlt: more shears and turns, scaled (a random stream of their own); a source of 8 by 8
    // distinct pixels
    let mut q = XorShift32::new(0x9161_0001);
    for i in 0..80 {
        writeln!(s, "case plgblt-more-{i}\ndib 0 24 24 32\nfill 0 {}\ndib 1 8 8 32\nfill 1 {}", q.next(), q.next());
        let (x0, y0) = (q.range(2, 22), q.range(2, 22));
        let (sw, sh) = (q.range(1, 9), q.range(1, 9));
        let (ax, ay, bx, by) = match i % 4 {
            0 => (0, q.range(-12, 13), q.range(-12, 13), 0),
            1 => (q.range(-12, 13), 0, 0, q.range(-12, 13)),
            _ => (q.range(-12, 13), q.range(-12, 13), q.range(-12, 13), q.range(-12, 13)),
        };
        writeln!(s, "plgblt 0 {x0} {y0} {} {} {} {} 1 {} {} {sw} {sh}\ndump 0\nend", x0 + ax, y0 + ay, x0 + bx, y0 + by, q.range(0, 9 - sw), q.range(0, 9 - sh));
    }
    // MaskBlt's rectangles: negative and 0 extents, the destination's edges, the mask's and the
    // source's bounds
    for i in 0..80 {
        writeln!(s, "case maskblt-bounds-{i}\ndib 0 6 5 32\nfill 0 {}\ndib 1 6 5 32\nfill 1 {}\nbrush 0 solid #{:06x}", r.next(), r.next(), r.next() & 0xffffff);
        if r.chance(2) {
            writeln!(s, "ddb 2 mono 6 5\nfill 2 {}", r.next());
        } else {
            writeln!(s, "dib 2 6 5 1\nfill 2 {}", r.next());
        }
        let (x, y, w, h) = (r.range(-3, 6), r.range(-3, 5), r.range(-2, 8), r.range(-2, 7));
        writeln!(s, "maskblt 0 {x} {y} {w} {h} 1 {} {} 2 {} {} 0xaacc0020\ndump 0\nend", r.range(-2, 3), r.range(-2, 3), r.range(-2, 3), r.range(-2, 3));
    }
    // TransparentBlt's extents and source rectangle: 0, negative, partly outside the source
    for i in 0..60 {
        writeln!(s, "case transparent-ext-{i}\ndib 0 6 5 32\nfill 0 {}\ndib 1 5 4 32\nfill 1 {}", r.next(), r.next());
        let e = |r: &mut XorShift32, n: i64| if r.chance(3) { r.range(-1, 0) } else { r.range(1, n) };
        let (w, h) = (e(&mut r, 6), e(&mut r, 5));
        let (sw, sh) = if r.chance(2) { (w, h) } else { (e(&mut r, 5), e(&mut r, 4)) };
        writeln!(s, "transparent 0 {} {} {w} {h} 1 {} {} {sw} {sh} #000000\ndump 0\nend", r.range(-1, 3), r.range(-1, 3), r.range(-1, 2), r.range(-1, 2));
    }
    // gradients with CreateHalftonePalette's palette selected: 8 bpp (6 levels), 4 and 1 bpp
    let mut h = XorShift32::new(0x4a1f_0000);
    for i in 0..24 {
        let bpp = [8, 8, 8, 8, 4, 1][i % 6];
        let c = |r: &mut XorShift32| format!("{} {} {} {}", r.next() & 0xffff, r.next() & 0xffff, r.next() & 0xffff, r.next() & 0xffff);
        writeln!(s, "case gradht-{i}\ndib 0 16 16 {bpp}\nhalftone 0");
        if i % 3 == 2 {
            let v = |q: &mut XorShift32| format!("{} {} {} {} {} {}", q.range(-4, 20), q.range(-4, 20), q.next() & 0xffff, q.next() & 0xffff, q.next() & 0xffff, q.next() & 0xffff);
            writeln!(s, "gradtri 0 {} {} {}\ndump 0\nend", v(&mut h), v(&mut h), v(&mut h));
        } else {
            writeln!(s, "gradrect 0 {} 0 0 {} 16 16 {}\ndump 0\nend", i % 2, c(&mut h), c(&mut h));
        }
    }
    // PlgBlt's scanline structure (#655): the source's every pixel encodes its coordinates
    // (byte 0 = x*36+17, byte 1 = y*36+19, no ambiguity) and the destination stays zeroed
    // black, so a written pixel is exactly visible and its color names the source pixel.
    // Replicas of the golden geometries the pointwise inverse affine gets wrong, then shears
    // and exact-integer lattices isolating the scanline stepping
    let mut scan = String::new();
    for sx in 0..8 {
        for sy in 0..8 {
            scan += &format!("poke 1 {sx} {sy} {:02x}{:02x}2000\n", sx * 32 + 16, sy * 32 + 16);
        }
    }
    let scan = scan;
    let probe = |s: &mut String, n: String, x0: i64, y0: i64, ax: i64, ay: i64, bx: i64, by: i64, sx: i64, sy: i64, sw: i64, sh: i64| {
        writeln!(s, "case plgscan-{n}\ndib 0 24 24 32\ndib 1 8 8 32\n{scan}plgblt 0 {x0} {y0} {} {} {} {} 1 {sx} {sy} {sw} {sh}\ndump 0\nend", x0 + ax, y0 + ay, x0 + bx, y0 + by);
    };
    // replicas of the geometries the pointwise rule fails on (plgblt-3, plgblt-more-*
    // parameters), the source coordinates encoded unambiguously this time
    probe(&mut s, "rep-3".into(), 3, 1, 5, 8, -5, -7, 0, 0, 6, 5);
    probe(&mut s, "rep-10".into(), 12, 7, 9, 9, -1, 12, 0, 0, 4, 8);
    probe(&mut s, "rep-19".into(), 10, 2, 0, -6, -11, -2, 4, 4, 2, 4);
    probe(&mut s, "rep-39".into(), 9, 18, 5, 6, 8, -11, 1, 3, 1, 5);
    probe(&mut s, "rep-47".into(), 16, 10, -5, 13, 12, -12, 0, 3, 7, 1);
    probe(&mut s, "rep-50".into(), 20, 10, -10, 4, -8, 3, 0, 3, 8, 1);
    probe(&mut s, "rep-67".into(), 5, 6, 5, 10, 12, -7, 2, 6, 4, 2);
    probe(&mut s, "rep-74".into(), 8, 4, 7, -5, 7, 6, 5, 2, 2, 6);
    // control: a geometry the pointwise rule reproduces (plgblt-more-2)
    probe(&mut s, "ctl-2".into(), 3, 13, 4, 6, -2, 4, 0, 2, 8, 6);
    // pure x shears: horizontal scanlines, the left edge tilting both ways; the stepping along
    // a scanline and the scanline starts isolated
    for (k, t) in [-6, -3, 3, 6, 5, -5].iter().enumerate() {
        probe(&mut s, format!("xshear-{k}"), 4, 3, 16, 0, *t, 16, 0, 0, 8, 8);
    }
    // y shears: the other axis pairing
    for (k, t) in [-4, 4, -7, 7].iter().enumerate() {
        probe(&mut s, format!("yshear-{k}"), 3, 4, 0, 16, 16, *t, 0, 0, 8, 8);
    }
    // exact-integer lattices: small integral ratios hit exact coordinates often
    probe(&mut s, "lat-0".into(), 4, 4, 8, 4, -4, 8, 0, 0, 8, 8);
    probe(&mut s, "lat-1".into(), 4, 4, 8, -4, 4, 8, 0, 0, 8, 8);
    probe(&mut s, "lat-2".into(), 2, 2, 6, 6, -6, 6, 0, 0, 8, 8);
    probe(&mut s, "lat-3".into(), 6, 2, -8, 8, 8, 8, 0, 0, 8, 8);
    // degenerate rectangles of one row or column, controlled (the failing shapes)
    probe(&mut s, "deg-0".into(), 4, 4, 6, 3, -3, 6, 2, 0, 1, 8);
    probe(&mut s, "deg-1".into(), 4, 4, 6, 3, -3, 6, 0, 2, 8, 1);
    probe(&mut s, "deg-2".into(), 12, 12, -7, 5, 5, 7, 3, 1, 1, 6);
    probe(&mut s, "deg-3".into(), 12, 12, -7, 5, 5, 7, 1, 3, 6, 1);
    // wave 2: perturbations of the failing geometries, isolating the walker's parameters.
    // rep-47 with other source widths: does the plateau track sw and the tail the geometry?
    probe(&mut s, "p47s5".into(), 16, 10, -5, 13, 12, -12, 0, 3, 5, 1);
    probe(&mut s, "p47s8".into(), 16, 10, -5, 13, 12, -12, 0, 3, 8, 1);
    // rep-47 with a two-row source: where exactly does the v-crossing tail start now?
    probe(&mut s, "p47h2".into(), 16, 10, -5, 13, 12, -12, 0, 3, 7, 2);
    // rep-47 mirrored vertically: v increasing the other way along the scanlines
    probe(&mut s, "p47b".into(), 16, 10, -5, 13, 12, 12, 0, 3, 7, 1);
    // rep-50 with a less degenerate determinant: how does the constant-u read vary?
    probe(&mut s, "p50a".into(), 20, 10, -10, 4, -8, 2, 0, 3, 8, 1);
    probe(&mut s, "p50b".into(), 20, 10, -10, 5, -8, 3, 0, 3, 8, 1);
    // one-row sources on near-horizontal strips: the forward-vs-scanline discriminator
    probe(&mut s, "thin-0".into(), 2, 8, 14, 1, 0, 3, 0, 3, 7, 1);
    probe(&mut s, "thin-1".into(), 2, 8, 14, 3, 0, 3, 0, 3, 7, 1);
    probe(&mut s, "thin-2".into(), 2, 8, 7, 1, 0, 3, 0, 3, 7, 1);
    // one-column sources on near-vertical strips
    probe(&mut s, "thin-3".into(), 8, 2, 1, 14, 3, 0, 3, 0, 1, 7);
    probe(&mut s, "thin-4".into(), 8, 2, 3, 14, 3, 0, 3, 0, 1, 7);
    // non-dyadic stepping in well-conditioned geometry: 8 texels over 7/9/11 dest pixels
    probe(&mut s, "step-0".into(), 2, 2, 7, 1, -1, 7, 0, 0, 8, 8);
    probe(&mut s, "step-1".into(), 2, 2, 9, 1, -1, 9, 0, 0, 8, 8);
    probe(&mut s, "step-2".into(), 2, 2, 11, 2, -2, 11, 0, 0, 8, 8);
    // the cells GDI's inverse table builder never writes, through MaskBlt into 8 bpp twice
    // (GDI.GRAD.HOLE)
    let (w, h, source) = super::gdi::inverse_table_holes(1);
    writeln!(s, "case maskholes\n{source}dib 2 {w} {h} 1\nbrush 2 solid #ffffff\npatblt 2 0 0 {w} {h} 0xf00021");
    for k in [0, 3] {
        writeln!(s, "dib {k} {w} {h} 8\nmaskblt {k} 0 0 {w} {h} 1 0 0 2 0 0 0xaacc0020\ndump {k}");
    }
    writeln!(s, "end");
    s
}

/// Isolate pixel-format conversion from the historical gradient recordings.
pub fn plgformat() -> String {
    r"# One in-bounds 24-bit to 32-bit PlgBlt.
case plgblt-cross-bpp24
dib 0 8 8 32 td
dib 1 2 2 24 td
poke 1 0 0 0000ff
poke 1 1 0 00ff00
poke 1 0 1 ff0000
poke 1 1 1 204060
plgblt 0 2 2 5 2 1 5 1 0 0 2 2
dump 0
end
".into()
}
