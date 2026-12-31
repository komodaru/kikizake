//! Laws of the GDI drawing models beyond BitBlt (lines, regions, paths, transforms, blends,
//! DDBs): what the documentation states as properties, proptest and exhaustive over small
//! domains.
mod pairs;
use pairs::zip_eq;
use proptest::prelude::*;
use kikizake::case::parse_cases;
use kikizake::model::gdiblend::{alpha, mix};
use kikizake::model::gdiline::{giq_pixels, line_pixels, rop2, Fix28};
use kikizake::model::gdixform::{multiply, page, IDENTITY};
use kikizake::model::rgn::{Rgn, SetOp, COMPLEXREGION, NULLREGION, SIMPLEREGION};
use kikizake::model::{self, run_case};

/// A right-angle line with one-pixel pen: cap extensions and the outer
/// bead of a bevel/round join keep their exact vertices in 28.4 units.
#[test]
fn cap_and_join_terms_keep_the_literal_right_angle_contours() {
    use kikizake::model::gdiwide::{widen_open_fixed, Cap, Join};
    let path = [(0, 0), (64, 0), (64, 64)];
    for (cap, join, expected) in [
        (Cap::Flat, Join::Bevel, vec![(0, -8), (0, 8), (64, 8), (64, 0), (56, 0), (56, 64), (72, 64), (72, 0), (64, -8)]),
        (Cap::Square, Join::Bevel, vec![(-8, -8), (-8, 8), (64, 8), (64, 0), (56, 0), (56, 72), (72, 72), (72, 0), (64, -8)]),
        (Cap::Round, Join::Round, vec![(0, -8), (-7, 0), (0, 8), (64, 8), (64, 0), (56, 0), (56, 64), (64, 71), (72, 64), (72, 0), (64, -8)]),
    ] {
        assert_eq!(widen_open_fixed(&path, 16, cap, join).unwrap(), vec![expected], "{cap:?} {join:?}");
    }
}

/// All boxes at the origin with sides 2..12, both directions and all
/// eleven measured pens. The digests include every x, y and point type.
#[test]
fn ellipse_widening_box_sweep() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        for (style, width, expected) in [
            (0, 1, 0xddcf4a2cu32), (0, 3, 0xdf5f7cfb),
            (0x10000, 3, 0xdf5f7cfb), (0x10100, 4, 0x382d2db9),
            (0x10200, 3, 0xae62396d), (0x11000, 5, 0xa32d2f08),
            (0x12000, 5, 0xa32d2f08), (0x11000, 3, 0xae62396d),
            (0x12000, 3, 0xae62396d), (0x10000, 5, 0x78bd19fb),
            (0x10200, 5, 0xa32d2f08),
        ] {
            let op = if style == 0 { "pen" } else { "extpen" };
            let mut hash = 0u32;
            let mut count = 0;
            for dir in 1..=2 {
                for w in 2..=12 {
                    for h in 2..=12 {
                        let input = format!("case e\ndib 0 16 16 8\n{op} 0 {style:#x} {width} #ffffff\narcdir 0 {dir}\nbeginpath 0\nellipse 0 0 0 {w} {h}\nendpath 0\nwiden 0\ngetpath 0\nend\n");
                        let result = run_case(&parse_cases(&input)[0]);
                        if w <= 4 && h <= 2 + dir {
                            assert!(matches!(result, Err(model::Fail::Unmodeled(_))), "{input}");
                            continue;
                        }
                        count += 1;
                        for line in result.unwrap_or_else(|e| panic!("{input} {e:?}")) {
                            if let Some(point) = line.strip_prefix("pt ") {
                                for field in point.split_whitespace() {
                                    let v = field.parse::<i32>().unwrap();
                                    hash = hash.wrapping_mul(31).wrapping_add(u32::from_le_bytes(v.to_le_bytes()));
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(count, 227);
            assert_eq!(hash, expected, "{op} {style:#x} {width}");
        }
    });
}

#[test]
fn direct_ellipse_widening() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        let cases = parse_cases(include_str!("../cases/path.txt"));
        let expected = kikizake::case::parse_output(include_str!("../golden/path-32/stdout.txt"));
        let mut checked = 0;
        for (name, lines) in expected.cases {
            if name.starts_with("widen-") && name.ends_with("-4") {
                let case = cases.iter().find(|c| c.name == name).unwrap();
                assert_eq!(run_case(case).unwrap(), lines, "{name}");
                checked += 1;
            }
        }
        assert_eq!(checked, 7);
        for (w, h, before) in [(2, 2, ""), (2, 13, ""), (2, 21, ""), (2, 4, "flatten 0\n")] {
            let text = format!("case e\ndib 0 16 16 8\npen 0 0 3 #ffffff\nbeginpath 0\nellipse 0 0 0 {w} {h}\nendpath 0\n{before}widen 0\ngetpath 0\nend\n");
            assert!(matches!(run_case(&parse_cases(&text)[0]), Err(model::Fail::Unmodeled(_))));
        }
    });
}

#[test]
fn widened_paths_match_recorded_x86_vertices() {
    let cases = parse_cases(include_str!("../cases/path.txt"));
    let expected = kikizake::case::parse_output(include_str!("../golden/path-32/stdout.txt"));
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Answered };
    ctx.evaluate(|| {
        let mut checked = 0;
        for (name, lines) in expected.cases {
            if name.starts_with("widen-") {
                let case = cases.iter().find(|c| c.name == name).unwrap();
                assert_eq!(run_case(case).unwrap(), lines, "{name}");
                checked += 1;
            }
        }
        assert_eq!(checked, 21);
    });
}

#[test]
fn widening_retains_ellipse_tangents_only_for_two_edges_per_quarter() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Answered };
    ctx.evaluate(|| {
        for (w, h, count) in [(2, 2, 5), (2, 4, 9), (3, 4, 9), (2, 13, 13), (2, 21, 17)] {
            let run = |ops: &str| {
                let text = format!("case e\ndib 0 16 16 8\npen 0 0 3 #ffffff\nbeginpath 0\nellipse 0 0 0 {w} {h}\nendpath 0\n{ops}\ngetpath 0\nend\n");
                let lines = run_case(&parse_cases(&text)[0]).unwrap();
                lines.into_iter().filter(|s| s.starts_with("pt ")).collect::<Vec<_>>()
            };
            assert_eq!(run("flatten 0").len(), count);
            let direct = run("widen 0");
            let lines = run("flatten 0\nwiden 0");
            if count == 9 {
                assert_ne!(direct, lines);
            } else {
                assert_eq!(direct, lines);
            }
        }
    });
}

/// GetRegionData on every 4x3 bitmap. Derive the bound from occupied cells and the
/// rectangles from runs of equal four-bit rows, independently of region operations.
#[test]
fn region_data_matches_row_masks() {
    use std::fmt::Write;

    for mask in 0u16..4096 {
        let mut case = String::from("case grid\nrgn 0 rect 0 0 0 0\n");
        let (mut l, mut t, mut r, mut b) = (2, 2, -2, -1);
        for i in (0i32..12).rev() {
            if mask & (1 << i) == 0 {
                continue;
            }
            let (x, y) = (i % 4 - 2, i / 4 - 1);
            writeln!(case, "rgn 1 rect {x} {y} {} {}\ncombine 0 0 1 2", x + 1, y + 1).unwrap();
            (l, t, r, b) = (l.min(x), t.min(y), r.max(x + 1), b.max(y + 1));
        }
        if mask == 0 {
            (l, t, r, b) = (0, 0, 0, 0);
        }
        case.push_str("rgndata 0\nend\n");
        let out = run_case(&parse_cases(&case)[0]).expect("region grid");

        let mut rects = String::from("rects");
        let mut count = 0;
        let row = |y: i32| (mask >> (4 * y)) & 15;
        let mut y = 0;
        while y < 3 {
            let top = y;
            let bits = row(y);
            y += 1;
            while y < 3 && row(y) == bits {
                y += 1;
            }
            let mut x = 0;
            while x < 4 {
                if bits & (1 << x) == 0 {
                    x += 1;
                    continue;
                }
                let left = x;
                while x < 4 && bits & (1 << x) != 0 {
                    x += 1;
                }
                write!(rects, " {} {} {} {}", left - 2, top - 1, x - 2, y - 1).unwrap();
                count += 1;
            }
        }
        let header = format!("rgndata {count} {l} {t} {r} {b}");
        assert_eq!(&out[mask.count_ones() as usize..], [header, rects], "mask {mask:03x}");
    }
}

// The i686 probe in #656 checked GetClipRgn and EqualRgn: the visible box alone
// cannot distinguish a missing clip from a rectangle covering the whole bitmap.
#[test]
fn invalid_select_mode_preserves_clip() {
    use kikizake::model::gdi::{Slot, Surf};
    use kikizake::model::gdirgn::select_clip;

    let hole = Rgn::rect(-1, 0, 7, 4).combine(&Rgn::rect(2, 1, 4, 3), SetOp::Diff);
    let clips = [
        None, Some(Rgn::default()), Some(Rgn::rect(1, 1, 4, 3)),
        Some(Rgn::rect(-2, -1, 8, 5)), Some(Rgn::rect(7, 5, 9, 7)), Some(hole.clone()),
    ];
    let args = [Rgn::rect(0, 0, 2, 2), Rgn::default(), hole];
    let modes = [
        i32::MIN, i32::MIN + 1, -65535, -2, -1, 0, 6, 7, 8, 255, 256, 257,
        65535, 65536, 65537, 65541, i32::MAX,
    ];
    let mut slot = Slot::new(Surf::new(6, 4, 32, false, true, Vec::new()));
    for clip in clips {
        for arg in &args {
            for mode in modes {
                slot.clip = clip.clone();
                let result = select_clip(&mut slot, Some(arg.clone()), i64::from(mode));
                assert_eq!(result, None, "mode {mode}, clip {clip:?}, argument {arg:?}");
                assert_eq!(slot.clip, clip, "mode {mode}, argument {arg:?}");
            }
        }
    }
}

#[test]
fn frame_checks_the_whole_neighbourhood() {
    use kikizake::case::{Op, tokens};
    use kikizake::model::gdi::{Gdi, Slot, Surf};

    let sizes = [-16i32, -6, -3, -2, -1, 0, 1, 2, 3, 6, 16];
    for (l, t, r, b) in [
        (0, 0, 0, 0), (12, 12, 20, 20), (15, 15, 16, 16), (15, 10, 16, 21),
        (9, 15, 23, 16), (9, 8, 13, 14), (15, 0, 17, 17), (0, 0, 32, 32),
    ] {
        let region = Rgn::rect(4, 4, 28, 28).combine(&Rgn::rect(l, t, r, b), SetOp::Diff);
        let inside = |x, y| (4..28).contains(&x) && (4..28).contains(&y)
            && !((l..r).contains(&x) && (t..b).contains(&y));
        for w in sizes {
            for h in sizes {
                let mut g = Gdi::new();
                g.rgns[0] = Some(region.clone());
                g.slots[0] = Some(Slot::new(Surf::new(32, 32, 32, false, true, Vec::new())));
                let op = Op { line: 1, tok: tokens(&format!("framergn 0 0 {w} {h}")) };
                let mut out = Vec::new();
                assert!(model::gdirgn::op(&mut g, &op, &mut out).expect("FrameRgn"));
                let ok = w != 0 && h != 0;
                assert_eq!(out, [if ok { "ret 1" } else { "ret 0" }]);
                let surface = &g.slots[0].as_ref().expect("DIB").s;
                for y in 0..32 {
                    for x in 0..32 {
                        let paint = ok && inside(x, y) && (-h.abs()..=h.abs()).any(|dy| {
                            (-w.abs()..=w.abs()).any(|dx| !inside(x + dx, y + dy))
                        });
                        assert_eq!(surface.get(x, y), if paint { 0xffffff } else { 0 },
                            "cut {l},{t},{r},{b}, size {w},{h}, pixel {x},{y}");
                    }
                }
            }
        }
    }
}

/// CreateDIBSection's validation, measured on every bit count 0..=33 and the dimension and
/// mask edges (probe, both executors through the dibparam-* cases): exactly the depths
/// 1/4/8/16/24/32 create, positive dimensions of any size create, the 565 masks create on
/// 16 and 32 bpp — as 565 values in four-byte cells there — and fail on 24.
#[test]
fn dib_creation_validation_follows_the_measured_table() {
    for bpp in 0..=33 {
        let out = run_case(&parse_cases(&format!("case c
dib 0 4 2 {bpp}
end
"))[0]).expect("dib");
        let failed = out.iter().any(|l| l == "dib failed 0");
        assert_eq!(failed, !matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32), "bpp {bpp}: {out:?}");
    }
    for (w, h, ok) in [(4, 2, true), (0, 2, false), (-1, 2, false), (2, 0, false), (257, 2, true), (2, 1024, true), (16384, 2, true)] {
        let out = run_case(&parse_cases(&format!("case c
dib 0 {w} {h} 8
end
"))[0]).expect("dib");
        assert_eq!(out.iter().any(|l| l == "dib failed 0"), !ok, "{w}x{h}: {out:?}");
    }
    for (bpp, ok) in [(1, true), (8, true), (16, true), (24, false), (32, true)] {
        let out = run_case(&parse_cases(&format!("case c
dib 0 4 2 {bpp} 565
end
"))[0]).expect("dib");
        assert_eq!(out.iter().any(|l| l == "dib failed 0"), !ok, "565 bpp {bpp}: {out:?}");
    }
    // the byte-size bound stride x |height| < 2^31, no overflow in the product: at exactly
    // 2^31 the creation fails setting the last error machine-dependently (8 on x86, 87 on
    // x64 of windows-2025), past 2^32 the error stays zero —
    // and the validation is sign-independent in the height
    let mid = if kikizake::model::arch() == 32 { 8 } else { 87 };
    for (w, h, bpp, err) in [
        (1024, 524288, 32, mid),   // stride 4096 x h = exactly 2^31
        (1024, 600000, 32, mid),   // inside [2^31, 2^32)
        (1024, 1048576, 32, 0),    // exactly 2^32
        (1024, 2000000, 32, 0),    // past 2^32
        (4, 178956971, 24, mid),   // odd stride 12 reaching the bound
        (536870912, 1, 32, mid),   // the stride itself exactly 2^31
        (4, -178956971, 24, mid),  // the negative magnitude fails the same
    ] {
        let out = run_case(&parse_cases(&format!("case c
dib 0 {w} {h} {bpp}
end
"))[0]).expect("dib");
        assert!(out.iter().any(|l| l == &format!("dib failed {err}")), "{w}x{h} bpp{bpp}: {out:?}");
    }
    // a negative height creates fine — top-down, the validation sign-independent
    let out = run_case(&parse_cases("case c
dib 0 4 -2 8 bu
getpixel 0 0 0
end
")[0]).expect("dib");
    assert!(out.iter().any(|l| l == "pixel 000000"), "{out:?}");
    // the 565 masks on 32 bpp: a red brush writes the 565 value 0xf800 in the low bytes
    let out = run_case(&parse_cases("case c
dib 0 2 1 32 565
brush 0 solid #ff0000
patblt 0 0 0 2 1 0xf00021
dump 0
end
")[0]).expect("draw");
    assert!(out.iter().any(|l| l == "00f8000000f80000"), "{out:?}");
}

/// MaskBlt with a source of another format converts like BitBlt, measured across the
/// lattice (golden blend maskfmt-*): every ordered pair of distinct formats converts
/// without a failure, the 32 bpp to 8 bpp direction resolves through the inverse colormap
/// (cb7425 -> 209, 1ad0d1 -> 58), whose never-written cells (7ee2fa) are uninitialised memory
/// the model refuses to guess.
#[test]
fn maskblt_converts_between_every_pair_of_formats() {
    for df in [1, 4, 8, 16, 24, 32] {
        for sf in [1, 4, 8, 16, 24, 32] {
            if df == sf {
                continue;
            }
            let case = format!("case c
dib 0 4 1 {df}
fill 0 0
dib 1 4 1 {sf}
fill 1 1
dib 2 4 1 1
brush 2 solid #ffffff
patblt 2 0 0 4 1 0xf00021
brush 0 solid #123456
maskblt 0 0 0 4 1 1 0 0 2 0 0 0xaacc0020
dump 0
end
");
            let out = run_case(&parse_cases(&case)[0]).unwrap_or_else(|e| panic!("{df}<-{sf}: {e:?}"));
            assert!(out.iter().any(|l| l == "ret 1"), "{df}<-{sf}: {out:?}");
        }
    }
    // the inverse colormap, one controlled pixel at a time: two written cells, and two never
    // written, whose memory the model does not guess (GDI.GRAD.HOLE)
    for (rgb, index) in [("2574cb00", Some(0xd1)), ("d1d01a00", Some(0x3a)), ("fae27e00", None), ("ff94ba00", None)] {
        let case = format!("case c
dib 0 1 1 8
fill 0 0
dib 1 1 1 32
fill 1 0
poke 1 0 0 {rgb}
dib 2 1 1 1
brush 2 solid #ffffff
patblt 2 0 0 1 1 0xf00021
brush 0 solid #123456
maskblt 0 0 0 1 1 1 0 0 2 0 0 0xaacc0020
dump 0
end
");
        match (run_case(&parse_cases(&case)[0]), index) {
            (Ok(out), Some(index)) => assert!(out.contains(&format!("{index:02x}")), "{rgb} -> {index:02x}: {out:?}"),
            (Err(kikizake::model::Fail::Unmodeled(id)), None) => assert_eq!(id.as_str(), "GDI.GRAD.HOLE", "{rgb}"),
            (got, want) => panic!("{rgb}: {got:?}, not {want:?}"),
        }
    }
}

/// A pen of width 1 under a transform (GDI.MAP.DRAWADV) is a polygon about its centre: over
/// every linear part of quarter steps up to 7/2 with an inverse, its ring is symmetric about the
/// centre and turns one way at every corner. Where the circle becomes over half a pixel thick
/// across its longer diameter, the ring reaches as far as the ellipse in 16 directions, to
/// 3/4 of a pixel; a thinner one is that diameter and a pixel along an axis.
#[test]
fn stretched_pen_is_the_transformed_circle() {
    use kikizake::model::gdipenxf::pen;
    let steps = || (-14i16..=14).map(|v| f32::from(v) / 4.0);
    let directions: Vec<(f64, f64)> = (0..16).map(|k| (f64::from(k) * std::f64::consts::PI / 8.0).sin_cos()).collect();
    for (a, b) in steps().flat_map(|a| steps().map(move |b| (a, b))) {
        for (c, d) in steps().flat_map(|c| steps().map(move |d| (c, d))) {
            if a * d == b * c {
                continue;
            }
            let ring = pen([a, b, c, d]);
            let case = format!("[{a} {b} {c} {d}]: {ring:?}");
            let n = ring.len();
            assert!(n >= 4 && n % 2 == 0, "{case}");
            for i in 0..n {
                let (p, q, r) = (ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
                assert_eq!((-p.0, -p.1), ring[(i + n / 2) % n], "{case}");
                assert!((q.0 - p.0) * (r.1 - q.1) - (q.1 - p.1) * (r.0 - q.0) < 0, "{case}");
            }
            let (long, across) = (a.hypot(b).max(c.hypot(d)), (a * d - b * c).abs());
            if across * 2.0 <= long {
                let on_axis = |&(u, v): &(i32, i32)| matches!((u.abs(), v.abs()), (0, 8) | (8, 0));
                assert!(n == 4 && ring.iter().filter(|p| on_axis(p)).count() >= 2, "{case}");
                let reach = ring.iter().map(|&(u, v)| f64::from(u).hypot(f64::from(v))).fold(0.0, f64::max);
                assert!((reach - (f64::from(long) * 8.0).max(8.0)).abs() <= 1.0, "{case}");
                continue;
            }
            for &(x, y) in &directions {
                let along = |u: f32, v: f32| f64::from(u) * x + f64::from(v) * y;
                let ellipse = along(a, b).hypot(along(c, d)) * 8.0;
                let polygon = ring.iter().map(|&(u, v)| f64::from(u) * x + f64::from(v) * y).fold(0.0, f64::max);
                // (2/3 of a pixel where the curve is cut, and the vertices' rounding)
                assert!((polygon - ellipse).abs() <= 12.0, "{case} toward ({x}, {y}): {polygon}, the ellipse {ellipse}");
            }
        }
    }
}

/// TransparentBlt's key compares the source pixel's color exactly, before any conversion:
/// every color of the one-step cube around the key is copied, the key alone left out
/// (golden blend transkey-true on both executors).
#[test]
fn transparency_key_is_the_exact_preconversion_color() {
    let mut pokes = String::new();
    let mut at = 0;
    // the 27 colors of the cube key +/- one step a channel, the key itself in the middle
    for db in [-1i32, 0, 1] {
        for dg in [-1i32, 0, 1] {
            for dr in [-1i32, 0, 1] {
                let (b, g, r) = (0x80 + db, 0x80 + dg, 0x80 + dr);
                let key = db == 0 && dg == 0 && dr == 0;
                pokes.push_str(&format!("poke 1 {at} 0 {b:02x}{g:02x}{r:02x}00
"));
                at += 1;
                let _ = key;
            }
        }
    }
    let case = format!("case c
dib 0 27 1 32
brush 0 solid #ffffff
patblt 0 0 0 27 1 0xf00021
dib 1 27 1 32
fill 1 0
{pokes}transparent 0 0 0 27 1 1 0 0 27 1 #808080
dump 0
end
");
    let out = run_case(&parse_cases(&case)[0]).expect("transparent");
    let row = out.iter().find(|l| l.len() == 27 * 8 && l.chars().all(|c| c.is_ascii_hexdigit())).expect("pixel row");
    let mut at = 0;
    for db in [-1i32, 0, 1] {
        for dg in [-1i32, 0, 1] {
            for dr in [-1i32, 0, 1] {
                let px = &row[at * 8..at * 8 + 8];
                let key = db == 0 && dg == 0 && dr == 0;
                if key {
                    assert_eq!(px, "ffffff00", "key omitted, keeps the destination: ({db},{dg},{dr})");
                } else {
                    let (b, g, r) = (0x80 + db, 0x80 + dg, 0x80 + dr);
                    assert_eq!(px, format!("{b:02x}{g:02x}{r:02x}00"), "neighbour ({db},{dg},{dr}) copied");
                }
                at += 1;
            }
        }
    }
}

/// First selection in a fresh memory DC. The expected object rows come from
/// ddb-32 kind-1..8, kind-12 and edge-3..7. A failed selection still created a DDB.
#[test]
fn ddb_first_selection() {
    for (w, h, planes, bits, object) in [
        (9, 5, 1, 1, Some("bm bitmap 9 5 2 1 1 0")),
        (9, 5, 1, 4, None),
        (9, 5, 1, 8, None),
        (9, 5, 1, 16, None),
        (9, 5, 1, 24, None),
        (9, 5, 1, 32, Some("bm bitmap 9 5 36 1 32 0")),
        (9, 5, 4, 1, None),
        (9, 5, 1, 2, None),
        (9, 5, 3, 8, None),
        (2, 2, 0, 1, Some("bm bitmap 2 2 2 1 1 0")),
        (2, 2, 1, 0, Some("bm bitmap 2 2 2 1 1 0")),
        (3, 2, 2, 16, Some("bm bitmap 3 2 12 1 32 0")),
        (3, 2, 32, 1, Some("bm bitmap 3 2 12 1 32 0")),
        (3, 2, 1, 32, Some("bm bitmap 3 2 12 1 32 0")),
    ] {
        let make = format!("ddb 0 bitmap {w} {h} {planes} {bits}");
        let query = if object.is_some() { "bmobject 0\n" } else { "" };
        let cases = parse_cases(&format!("case c\n{make}\n{query}end\n"));
        let out = run_case(&cases[0]).expect("ddb");
        match object {
            Some(row) => assert_eq!(out, [row, "bmsize bitmap"], "{make}"),
            None => assert_eq!(out, ["select failed"], "{make}"),
        }
    }
}

/// GetDeviceCaps answers every documented public index with the values measured on Windows'
/// runner (ddb caps-all, both executors): the fixed ones the same on a hardware-GPU machine
/// measured locally, the display's own its environment. Inside one device the desktop
/// resolution is the display's own and ASPECTXY the diagonal of ASPECTX/Y; the undocumented
/// indexes stay out of the model.
#[test]
fn devcaps_cover_every_documented_index_with_the_measured_values() {
    let documented = [
        (0, 16384), (2, 1), (4, 271), (6, 203), (8, 1024), (10, 768), (12, 32), (14, 1),
        (16, -1), (18, -1), (20, 0), (22, 0), (24, -1), (26, 0), (28, 511), (30, 254),
        (32, 255), (34, 30727), (36, 1), (38, 32409), (40, 36), (42, 36), (44, 51), (88, 96),
        (90, 96), (104, 0), (106, 20), (108, 24), (110, 0), (111, 0), (112, 0), (113, 0),
        (114, 0), (115, 0), (116, 64), (117, 768), (118, 1024), (119, 1), (120, 0), (121, 0),
        (122, 0),
    ];
    let query = documented.iter().map(|(i, _)| i.to_string()).collect::<Vec<_>>().join(" ");
    let out = run_case(&parse_cases(&format!("case c\nddb 0 mono 9 5\ndevcaps 0 {query}\nend\n"))[0]).expect("caps");
    let caps = out.iter().find(|l| l.starts_with("caps ")).expect("caps line");
    let got: Vec<i64> = caps.split(' ').skip(1).map(|v| v.parse().unwrap()).collect();
    assert_eq!(got.len(), documented.len(), "{caps}");
    for ((i, want), g) in zip_eq(documented.iter(), got.iter()) {
        assert_eq!(g, want, "index {i}");
    }
    // the consistency inside one device: the desktop resolution the display's own,
    // ASPECTXY the rounded diagonal of ASPECTX/Y
    let at = |i: i64| got[documented.iter().position(|(d, _)| *d == i).unwrap()];
    assert_eq!(at(117), at(10));
    assert_eq!(at(118), at(8));
    assert_eq!(at(44), ((at(40) * at(40) + at(42) * at(42)) as f64).sqrt().round() as i64);
    // the undocumented indexes are not the model's business
    for odd in [1i64, 3, 5, 89, 123] {
        let out = run_case(&parse_cases(&format!("case c\nddb 0 mono 9 5\ndevcaps 0 {odd}\nend\n"))[0]);
        match &out {
            Err(_) => {}
            Ok(lines) => assert!(lines.iter().any(|l| l.contains("unmodeled")), "index {odd}: {lines:?}"),
        }
    }
}

/// SetROP2's codes: R2_BLACK 0, R2_NOTMERGEPEN, ..., R2_COPYPEN = P, R2_NOT = !D, R2_NOP = D,
/// R2_WHITE all ones, and each one a bitwise function of (P, D)
#[test]
fn rop2_is_the_truth_table() {
    let (p, d) = (0xF0F0_F0F0u32, 0xCCCC_CCCCu32);
    assert_eq!(rop2(1, p, d), 0);
    assert_eq!(rop2(16, p, d), !0);
    assert_eq!(rop2(13, p, d), p);
    assert_eq!(rop2(6, p, d), !d);
    assert_eq!(rop2(11, p, d), d);
    assert_eq!(rop2(7, p, d), p ^ d); // R2_XORPEN
    assert_eq!(rop2(9, p, d), p & d); // R2_MASKPEN
    assert_eq!(rop2(15, p, d), p | d); // R2_MERGEPEN
    assert_eq!(rop2(4, p, d), !p); // R2_NOTCOPYPEN
    for code in 1..=16i64 {
        for bit in 0..4u32 {
            let (pb, db) = (bit >> 1 & 1, bit & 1);
            let r = rop2(code, if pb == 1 { !0 } else { 0 }, if db == 1 { !0 } else { 0 });
            assert_eq!(r & 1, (code as u32 - 1) >> bit & 1, "code {code} P {pb} D {db}");
        }
    }
}

/// A signed distance check independent of the incremental error. Long
/// diagonals straddle the i32 limit of twice the product of two distances.
#[test]
fn cosmetic_line_uses_nearest_minor_coordinate() {
    let check = |a: (i32, i32), b: (i32, i32)| {
        let dx = i64::from(b.0) - i64::from(a.0);
        let dy = i64::from(b.1) - i64::from(a.1);
        let length = dx.abs().max(dy.abs());
        let pixels = line_pixels(a, b);
        assert_eq!(pixels.len() as i64, length);
        for (i, (x, y)) in pixels.into_iter().enumerate() {
            let (u, v) = (i64::from(x) - i64::from(a.0), i64::from(y) - i64::from(a.1));
            let (p, q, major, minor) = if dx.abs() >= dy.abs() { (u, v, dx, dy) } else { (v, u, dy, dx) };
            assert_eq!(p, i as i64 * major.signum());
            let twice = 2 * (i as i64 * minor - length * q);
            assert!(-length < twice && twice <= length, "{a:?} to {b:?}, step {i}: {x},{y}");
        }
    };
    for ax in -6..=6 {
        for ay in -6..=6 {
            for bx in -6..=6 {
                for by in -6..=6 {
                    check((ax, ay), (bx, by));
                }
            }
        }
    }
    for h in 32767..=32770 {
        for d in -2..=2 {
            for sign in [-1, 1] {
                let a = (4 - h, 4 + sign * (h + d));
                check(a, (4, 4));
                check((4, 4), a);
            }
        }
    }
}

/// a line lights one pixel per step of its major axis, 8-connected, starting at its start,
/// ending next to its end; drawn the other way it lights the same pixels but for the two ends
/// (the halfway ties go to the same side whichever way a line runs)
#[test]
fn lines_are_connected_and_reversible() {
    for ax in -6..=6 {
        for ay in -6..=6 {
            for bx in -6..=6 {
                for by in -6..=6 {
                    let (a, b) = ((ax, ay), (bx, by));
                    let p = line_pixels(a, b);
                    assert_eq!(p.len() as i32, (bx - ax).abs().max((by - ay).abs()));
                    if p.is_empty() {
                        continue;
                    }
                    assert_eq!(p[0], a);
                    let last = *p.last().unwrap();
                    assert!((last.0 - b.0).abs() <= 1 && (last.1 - b.1).abs() <= 1 && last != b);
                    for w in p.windows(2) {
                        assert!((w[0].0 - w[1].0).abs() <= 1 && (w[0].1 - w[1].1).abs() <= 1);
                    }
                    let mut f: Vec<_> = p.clone();
                    f.push(b);
                    let mut r = line_pixels(b, a);
                    r.push(a);
                    f.sort();
                    r.sort();
                    assert_eq!(f, r, "{a:?} {b:?}");
                }
            }
        }
    }
}

fn arb_rect() -> impl Strategy<Value = (i32, i32, i32, i32)> {
    (-6i32..10, -6i32..10, -6i32..10, -6i32..10)
}

fn rgn_of(rs: &[(i32, i32, i32, i32)]) -> Rgn {
    rs.iter().fold(Rgn::empty(), |g, r| g.combine(&Rgn::rect(r.0, r.1, r.2, r.3), SetOp::Or))
}

/// a region's bands are its canonical form: bands apart or of different spans, spans apart
fn canonical(g: &Rgn) -> bool {
    g.bands.windows(2).all(|w| w[0].1 <= w[1].0 && !(w[0].1 == w[1].0 && w[0].2 == w[1].2))
        && g.bands.iter().all(|(t, b, s)| t < b && !s.is_empty() && s.iter().all(|x| x.0 < x.1) && s.windows(2).all(|w| w[0].1 < w[1].0))
}

/// the review of 8480456 (5.2): 178 at 49.25 degrees, a whole turn about 0, 0: the end comes
/// out 1/16 pixel right of the start (in 28.4), the end's sine and cosine taken of 409.25
/// degrees (the clean-room notes: GrepAngleArc's end point from the end angle). Windows answers
/// path anglearc-turn-*, where that 1/16 rounds to another pixel
#[test]
fn angle_arc_turn_ends_off_its_start() {
    use kikizake::model::gdiarc::angle_arc;
    let a = angle_arc(0, 0, 178, 49.25, 360.0).unwrap();
    assert_eq!(a.start, (1858, -2157));
    assert_eq!(a.beziers.last().unwrap()[2], (1859, -2157));
}

proptest! {
    /// CombineRgn is the set operation on the pixels, and its result is canonical
    #[test]
    fn combine_is_the_set_operation(a in prop::collection::vec(arb_rect(), 0..4), b in prop::collection::vec(arb_rect(), 0..4), m in 1i64..5) {
        let (ra, rb) = (rgn_of(&a), rgn_of(&b));
        let op = SetOp::from_mode(m).unwrap();
        let r = ra.combine(&rb, op);
        prop_assert!(canonical(&ra) && canonical(&rb) && canonical(&r));
        for y in -7..11 {
            for x in -7..11 {
                let (pa, pb) = (ra.contains(x, y), rb.contains(x, y));
                let want = match m { 1 => pa && pb, 2 => pa || pb, 3 => pa != pb, _ => pa && !pb };
                prop_assert_eq!(r.contains(x, y), want);
            }
        }
        let n = r.rects().len();
        prop_assert_eq!(r.kind(), match n { 0 => NULLREGION, 1 => SIMPLEREGION, _ => COMPLEXREGION });
        // the same set has the same bands (EqualRgn on the data)
        let again = rb.combine(&ra, SetOp::Or).combine(&rb, SetOp::Diff);
        prop_assert_eq!(again, ra.combine(&rb, SetOp::Diff));
    }

    /// OffsetRgn moves every pixel; GetRgnBox bounds them all and touches each side
    #[test]
    fn offset_and_box(a in prop::collection::vec(arb_rect(), 1..4), dx in -9i32..9, dy in -9i32..9) {
        let g = rgn_of(&a);
        let o = g.offset_by(dx, dy);
        for y in -7..11 {
            for x in -7..11 {
                prop_assert_eq!(g.contains(x, y), o.contains(x + dx, y + dy));
            }
        }
        if g.kind() != NULLREGION {
            let b = g.bounds();
            for (l, t, r, bt) in g.rects() {
                prop_assert!(l >= b.0 && t >= b.1 && r <= b.2 && bt <= b.3);
            }
            prop_assert!(g.rects().iter().any(|r| r.0 == b.0) && g.rects().iter().any(|r| r.2 == b.2));
        } else {
            prop_assert_eq!(g.bounds(), (0, 0, 0, 0));
        }
    }

    /// AlphaBlend's constant alpha: 255 is the source, 0 the destination, and the result lies
    /// between them; per pixel alpha with an opaque source is the source
    #[test]
    fn alpha_bounds(s: u32, d: u32, a in 0u32..256) {
        for i in 0..4 {
            let (sc, dc) = (s >> (8 * i) & 255, d >> (8 * i) & 255);
            let m = mix(sc, dc, a);
            prop_assert!(m >= sc.min(dc) && m <= sc.max(dc));
        }
        prop_assert_eq!(alpha(s, d, 255, false), s);
        prop_assert_eq!(alpha(s, d, 0, false), d);
        prop_assert_eq!(alpha(s | 0xff00_0000, d, 255, true), s | 0xff00_0000);
    }

    /// CombineTransform with the identity on either side is the transform
    #[test]
    fn identity_combines(x in prop::array::uniform6(-64i32..64)) {
        let x = x.map(|v| v as f32 / 8.0);
        prop_assert_eq!(multiply(&IDENTITY, &x), x);
        prop_assert_eq!(multiply(&x, &IDENTITY), x);
    }

    /// LPtoDP's page transform: equal extents are a translation; otherwise each coordinate is
    /// within half a pixel and a sixteenth of the exact value, and monotone in the point
    #[test]
    fn page_rounding(a in -2000i32..2000, w in -300i32..300, v in -300i32..300, wo in -50i32..50, vo in -50i32..50) {
        prop_assume!(w != 0 && v != 0);
        prop_assert_eq!(page(a, w, w, wo, vo), a - wo + vo);
        let exact = (a - wo) as f64 * v as f64 / w as f64 + vo as f64;
        prop_assert!((page(a, w, v, wo, vo) as f64 - exact).abs() <= 0.5 + 1.0 / 16.0);
        let (p0, p1) = (page(a, w, v, wo, vo), page(a + 1, w, v, wo, vo));
        let up = (v > 0) == (w > 0);
        prop_assert!(if up { p1 >= p0 } else { p1 <= p0 }, "monotone");
    }

    /// GIQ with whole ends is the integer line rule (both measured: the corners of the diamond
    /// it includes are the halfway ties' side); a 28.4 line never lights the pixel it ends in
    #[test]
    fn giq_of_whole_ends_is_the_integer_line(a in (-40i32..40, -40i32..40), b in (-40i32..40, -40i32..40), f in (-64i64..64, -64i64..64, -64i64..64, -64i64..64)) {
        let mut g = giq_pixels(Fix28(i64::from(a.0) * 16, i64::from(a.1) * 16), Fix28(i64::from(b.0) * 16, i64::from(b.1) * 16)).unwrap();
        let mut l = line_pixels(a, b);
        g.sort();
        l.sort();
        prop_assert_eq!(g, l);
        let (p, q) = (Fix28(i64::from(a.0) * 16 + f.0, i64::from(a.1) * 16 + f.1), Fix28(i64::from(b.0) * 16 + f.2, i64::from(b.1) * 16 + f.3));
        for t in giq_pixels(p, q).unwrap_or_default() {
            let (cx, cy) = (i64::from(t.0) * 16, i64::from(t.1) * 16);
            let ends_in = (q.0 - cx).abs() + (q.1 - cy).abs() < 8 || (q.0, q.1) == (cx + 8, cy) || (q.0, q.1) == (cx, cy + 8);
            prop_assert!(!ends_in, "the end's own pixel is left out");
        }
    }

    /// GIQ moves with whole pixels, diagonals along diamond edges included (their closed lower
    /// edges), and such a diagonal lights one pixel per pixel it advances, its end's left out
    #[test]
    fn giq_shifts_with_whole_pixels(a in (-64i64..64, -64i64..64), b in (-64i64..64, -64i64..64), s in (-5i64..6, -5i64..6), k in 1i64..60, dir in 0u8..4, f in 0i64..16) {
        let shift = |v: Vec<(i32, i32)>| { let mut v: Vec<(i32, i32)> = v.iter().map(|p| (p.0 + s.0 as i32, p.1 + s.1 as i32)).collect(); v.sort(); v };
        let moved = |p: Fix28| Fix28(p.0 + s.0 * 16, p.1 + s.1 * 16);
        // a diagonal along diamond edges: x - y or x + y is 8 modulo 16
        let (sx, sy) = [(1, 1), (-1, -1), (1, -1), (-1, 1)][dir as usize];
        let st = Fix28(a.0, if sx == sy { a.0 - 8 - 16 * f } else { 8 + 16 * f - a.0 });
        let en = Fix28(st.0 + sx * k, st.1 + sy * k);
        for (p, q) in [(Fix28(a.0, a.1), Fix28(b.0, b.1)), (st, en)] {
            let mut g = giq_pixels(moved(p), moved(q)).unwrap();
            g.sort();
            prop_assert_eq!(g, shift(giq_pixels(p, q).unwrap()));
        }
        let n = giq_pixels(st, en).unwrap().len() as i64;
        // (the pixels whose lower edge spans the run, less one if the end is on one)
        prop_assert!((n - (k / 16)).abs() <= 1, "{} pixels for a run of {}", n, k);
    }

    /// a whole turn of Arc from the right end of the middle row is Ellipse's figure: its points
    /// within a 1/16 pixel of Ellipse's (the first quarter is a part one, in float32; the middle
    /// two are Ellipse's own), then one Bézier of no length at the end, either way round
    #[test]
    fn arc_whole_turn_is_the_ellipse(l in -20i32..20, t in -20i32..20, w in 3i32..300, h in 2i32..150, cw in proptest::bool::ANY) {
        use kikizake::model::gdipath::ellipse_points;
        let (r, b) = (l + w, t + 2 * h);
        let at = (r + 5, t + h);
        let v = kikizake::model::gdiarc::arc((l, t, r, b), at, at, cw).unwrap();
        let c = ellipse_points(l, t, r, b, cw).expect("a box this small has its figure");
        prop_assert_eq!(v.beziers.len(), 5);
        prop_assert_eq!(v.start, c[0]);
        for (q, g) in v.beziers.iter().take(4).enumerate() {
            for (i, p) in g.iter().enumerate() {
                let e = c[3 * q + 1 + i];
                if q == 1 || q == 2 {
                    prop_assert_eq!(*p, e);
                } else {
                    prop_assert!((p.0 - e.0).abs() <= 1 && (p.1 - e.1).abs() <= 1, "quarter {}: {:?} vs {:?}", q, p, e);
                }
            }
        }
        prop_assert!(v.beziers[4].iter().all(|p| *p == c[12]), "the last Bézier has no length");
    }

    /// RoundRect with corners as large as the box (or larger) is Ellipse, its sides of no length
    #[test]
    fn round_rect_of_the_whole_box_is_the_ellipse(l in -20i32..20, t in -20i32..20, w in 3i32..30, h in 3i32..30, more in (0i32..40, 0i32..40), cw in proptest::bool::ANY) {
        use kikizake::model::gdipath::{ellipse_points, round_rect_points};
        let (r, b) = (l + w, t + h);
        let q = round_rect_points((l, t, r, b), (2 * w + more.0, 2 * h + more.1), cw);
        let e = ellipse_points(l, t, r, b, cw).expect("a box this small has its figure");
        for i in [4, 8, 12] {
            prop_assert_eq!(q[i], q[i - 1], "a side of no length");
        }
        let without: Vec<(i32, i32)> = q.iter().enumerate().filter(|(i, _)| ![4, 8, 12].contains(i)).map(|(_, p)| *p).collect();
        prop_assert_eq!(without, e.to_vec());
    }

    /// drawing through a viewport origin is drawing shifted by it (PatBlt, Rectangle, LineTo)
    #[test]
    fn viewport_origin_shifts_drawing(o in (-6i32..7, -6i32..7), a in (-4i32..14, -4i32..14), d in (-6i32..9, -6i32..9), kind in 0u8..3) {
        let draw = |dx: i32, dy: i32| match kind {
            0 => format!("patblt 0 {} {} {} {} 0xf00021", a.0 + dx, a.1 + dy, d.0, d.1),
            1 => format!("rectangle 0 {} {} {} {}", a.0 + dx, a.1 + dy, a.0 + d.0 + dx, a.1 + d.1 + dy),
            _ => format!("moveto 0 {} {}\nlineto 0 {} {}", a.0 + dx, a.1 + dy, a.0 + d.0 + dx, a.1 + d.1 + dy),
        };
        let head = "dib 0 16 16 8\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000";
        let mapped = parse_cases(&format!("case m\n{head}\nvporg 0 {} {}\n{}\ndump 0\nend\n", o.0, o.1, draw(0, 0)));
        let plain = parse_cases(&format!("case m\n{head}\n{}\ndump 0\nend\n", draw(o.0, o.1)));
        let (m, p) = (run_case(&mapped[0]), run_case(&plain[0]));
        let (Ok(m), Ok(p)) = (m, p) else { panic!("{:?}", (run_case(&mapped[0]).err(), run_case(&plain[0]).err())) };
        // (the dump is the last lines; the mapped case answers one line more, for SetViewportOrgEx)
        prop_assert_eq!(&m[m.len() - 17..], &p[p.len() - 17..]);
    }

    /// whatever text comes in, the drawing models never panic
    #[test]
    fn never_panics(text in "(case [a-z]{1,3}\n|end\n|(dib|ddb|fill|dump|pen|extpen|moveto|lineto|polyline|polylineto|polygon|rectangle|ellipse|fillrect|framerect|invertrect|rop2|rgn|combine|rgndata|selclip|clipbox|exclude|offsetclip|mapmode|winext|vpext|winorg|lptodp|dptolp|gmode|setxform|modxform|getxform|beginpath|endpath|getpath|closefig|strokepath|alphablend|transparent|maskblt|align|extra|exttext|bmobject|bmbits|devcaps)( (-?[0-9]{1,3}|0x[0-9a-f]{1,8}|#[0-9a-f]{6}|solid|null|rect|mono|screen|compat|none|1.5)){0,13}\n){0,30}") {
        let cases = parse_cases(&text);
        for c in &cases {
            let _ = run_case(c);
        }
        let _ = model::run("x", &cases);
    }
}

/// what the models answer as Windows does: each suite at least this many cases, so a model that
/// stops answering (a case turned unmodeled) fails as surely as one that answers wrong
#[test]
fn models_keep_answering() {
    use kikizake::{case, compare, generators};
    let floor = [("lines", 443), ("region", 645), ("xform", 670), ("path", 714), ("text", 171), ("blend", 972), ("ddb", 59)];
    for (s, n) in floor {
        let cases = case::parse_cases(&generators::suite(s).unwrap());
        for arch in [32, 64] {
            model::set_arch(arch);
            let p = format!("{}/golden/{s}-{arch}/stdout.txt", env!("CARGO_MANIFEST_DIR"));
            let Ok(g) = std::fs::read_to_string(&p) else { continue };
            let r = compare::compare_text(&model::run(s, &cases), &g);
            // (differences are tests/windows.rs's: cases changed since Windows answered differ
            // until it answers again)
            assert!(r.same >= n, "{s}-{arch}: {} as Windows (at least {n})", r.same);
        }
    }
    model::set_arch(32);
}

proptest! {
    /// GDI's flattener (HFD) ends exactly at the Bézier's end point for curves within 256
    /// pixels, within 6/16 pixel beyond (its 18.14 steps lose bits there), and stays
    /// inside its control points' box (a Bézier lies in its control points' convex hull)
    #[test]
    fn flatten_ends_at_the_end(o in (-40000i32..40000, -40000i32..40000), p in prop::array::uniform4((0i32..0x4000, 0i32..0x4000))) {
        let p = p.map(|q| (q.0 + o.0, q.1 + o.1));
        let v = kikizake::model::bezier::flatten(p).expect("in the flattener's space");
        let e = v.last().copied().unwrap();
        let far = p.iter().flat_map(|q| [q.0 - o.0, q.1 - o.1]).any(|v| v >= 0x1000);
        let off = if far { 6 } else { 0 };
        prop_assert!((e.0 - p[3].0).abs() <= off && (e.1 - p[3].1).abs() <= off, "ends at {:?}, not {:?}", e, p[3]);
        let (l, r) = (p.iter().map(|q| q.0).min().unwrap(), p.iter().map(|q| q.0).max().unwrap());
        let (t, b) = (p.iter().map(|q| q.1).min().unwrap(), p.iter().map(|q| q.1).max().unwrap());
        for q in &v {
            let k = off.max(1);
            prop_assert!(l - k <= q.0 && q.0 <= r + k && t - k <= q.1 && q.1 <= b + k, "{q:?} outside {p:?}");
        }
    }

    /// a fixed point polygon fill: an axis-aligned rectangle of whole pixels is that rectangle,
    /// in either fill mode, and moving a polygon by whole pixels moves its pixels
    #[test]
    fn fix_fill_rectangles_and_moves(l in -20i32..20, t in -20i32..20, w in 1i32..20, h in 1i32..20, dx in -5i32..5, dy in -5i32..5, pts in prop::collection::vec((-400i32..400, -400i32..400), 3..7), winding: bool) {
        let s = 16;
        let rect = vec![(l * s, t * s), ((l + w) * s, t * s), ((l + w) * s, (t + h) * s), (l * s, (t + h) * s)];
        prop_assert_eq!(kikizake::model::rgn::fix_polygon_pixels(&[rect], winding), Rgn::rect(l, t, l + w, t + h));
        let moved: Vec<(i32, i32)> = pts.iter().map(|q| (q.0 + dx * s, q.1 + dy * s)).collect();
        let mut a = kikizake::model::rgn::fix_polygon_pixels(&[pts], winding);
        a.offset(dx, dy);
        prop_assert_eq!(a, kikizake::model::rgn::fix_polygon_pixels(&[moved], winding));
    }
}

proptest! {
    /// LPtoDP / DPtoLP through a whole world transform (integer scales or a swap, whole
    /// offsets) under MM_TEXT are exact, cold or warm
    #[test]
    fn world_whole_maps_are_exact_both_ways(k in (-4i32..5, -4i32..5), sw in any::<bool>(), d in (-50i32..50, -50i32..50), p in (-500i32..500, -500i32..500), warm in any::<bool>()) {
        // an integer world (scale or swap, whole offsets) under MM_TEXT: LPtoDP and DPtoLP exact
        prop_assume!(k.0 != 0 && k.1 != 0);
        let (a, b) = (k.0 as f32, k.1 as f32);
        let world = if sw { [0.0, b, a, 0.0, d.0 as f32, d.1 as f32] } else { [a, 0.0, 0.0, b, d.0 as f32, d.1 as f32] };
        let m = kikizake::model::gdixform::Map { mode: 1, gmode: 2, world, warm, ..Default::default() };
        let q = m.lp_to_dp(p).unwrap();
        let want = if sw { (p.1 * k.0 + d.0, p.0 * k.1 + d.1) } else { (p.0 * k.0 + d.0, p.1 * k.1 + d.1) };
        prop_assert_eq!(q, want);
        if k.0.abs() == 1 && k.1.abs() == 1 {
            prop_assert_eq!(m.dp_to_lp(q).unwrap(), p);
        }
    }
    /// MM_ISOTROPIC shrinks one axis to within half a unit of the other's ratio, and the stored
    /// extents read back unchanged
    #[test]
    fn isotropic_shrinks_one_axis_to_the_others_ratio(w in (1i32..3000, 1i32..3000), v in (-3000i32..3000, -3000i32..3000), sw in (any::<bool>(), any::<bool>())) {
        prop_assume!(v.0 != 0 && v.1 != 0);
        let w = (if sw.0 { -w.0 } else { w.0 }, if sw.1 { -w.1 } else { w.1 });
        let m = kikizake::model::gdixform::Map { mode: 7, wext: w, vext: v, unsettled: true, ..Default::default() };
        let e = m.ve();
        let (rx, ry) = ((f64::from(v.0) / f64::from(w.0)).abs(), (f64::from(v.1) / f64::from(w.1)).abs());
        if rx > ry {
            prop_assert_eq!(e.1, v.1);
            prop_assert!((f64::from(e.0.abs()) - ry * f64::from(w.0.abs())).abs() <= 0.5 + 1e-9);
        } else {
            prop_assert_eq!(e.0, v.0);
            prop_assert!((f64::from(e.1.abs()) - rx * f64::from(w.1.abs())).abs() <= 0.5 + 1e-9);
        }
        // once stored, read again unchanged (no drift: iso-0)
        let s = kikizake::model::gdixform::Map { vext: e, unsettled: false, ..m };
        prop_assert_eq!(s.ve(), e);
    }
    /// DPtoLP: with each window extent a whole multiple k of the viewport's, the inverse is
    /// exact, Lx = (Dx - xVO) k + xWO (the f32 inverse of a ratio 1/k is exact for small k)
    #[test]
    fn dptolp_whole_ratios_are_exact(kx in -64i32..64, ky in -64i32..64, vx in 1i32..64, vy in 1i32..64, wo in (-500i32..500, -500i32..500), vo in (-500i32..500, -500i32..500), d in (-2000i32..2000, -2000i32..2000)) {
        prop_assume!(kx != 0 && ky != 0);
        let m = kikizake::model::gdixform::Map { mode: 8, wext: (kx * vx, ky * vy), vext: (vx, vy), worg: wo, vorg: vo, ..Default::default() };
        let l = m.dp_to_lp(d).unwrap();
        prop_assert_eq!(l, ((d.0 - vo.0) * kx + wo.0, (d.1 - vo.1) * ky + wo.1));
    }
    /// a font the suite writes measures consistently: tmHeight is ascent + descent, A + B + C
    /// is the advance width, the extent is the widths' sum, GetTextExtentExPoint's running
    /// widths are the extent's prefix sums cut at the maximum, and bold adds its pixel to every
    /// advance that does not round to 0
    #[test]
    fn font_measures_add_up(seed in 0u32..4096, h in -40i64..40, bold in any::<bool>(), max in 0i64..200) {
        use kikizake::model::gdifont::{abc, extent, extent_ex, metrics, width, Slant, TextFont, Weight};
        let fnt = kikizake::generators::dwrite::font(0x5eed_0000 + seed);
        let p = kikizake::ttf::parse(&fnt.bytes()).unwrap();
        let f = TextFont { file: 0, height: h, weight: if bold { Weight::Bold } else { Weight::Normal }, slant: Slant::Upright };
        let Some(t) = metrics(&p, f) else { return Ok(()) };
        prop_assert_eq!(t.height, t.ascent + t.descent);
        prop_assert!(t.descent >= 0);
        let s: Vec<u32> = (0x20..0x7f).collect();
        let mut sum = 0;
        for &c in &s {
            let w = width(&p, f, c).unwrap();
            sum += w;
            if let Some(x) = abc(&p, f, c) {
                prop_assert_eq!(x.a + x.b + x.c, w);
                prop_assert!(x.b >= 1);
            }
            let n = width(&p, TextFont { weight: Weight::Normal, ..f }, c).unwrap();
            prop_assert_eq!(w - n, if bold && n > 0 { 1 } else { 0 });
        }
        prop_assert_eq!(extent(&p, f, &s, 0).unwrap(), (sum, t.height));
        let (fit, dx, e) = extent_ex(&p, f, &s, max, 0).unwrap();
        prop_assert_eq!(e, (sum, t.height));
        prop_assert_eq!(dx.len(), fit);
        let mut run = 0;
        for (i, &c) in s.iter().enumerate() {
            run += width(&p, f, c).unwrap();
            if i < fit {
                prop_assert_eq!(dx[i], run);
                prop_assert!(run <= max);
            } else {
                prop_assert!(i > fit || run > max);
            }
        }
    }
    /// a glyph's bitmaps agree with its measures: GGO_METRICS' box is GGO_BITMAP's, every
    /// pixel lit lies within GetCharABCWidths' black box columns, a GGO_GRAY8 value is at
    /// most 64, the buffer is its rows of whole DWORDs, and TextOut of the one character lights
    /// the bitmap's pixels within the box's rows
    #[test]
    fn glyph_bitmaps_agree(seed in 0u32..4096, h in -40i64..-1, bold in any::<bool>(), c in 0x20u32..0x7f) {
        use kikizake::model::gdifont::{abc, glyph, metrics, text_pixels, Format, Slant, TextFont, Weight};
        let fnt = kikizake::generators::dwrite::font(0x5eed_0000 + seed);
        let p = kikizake::ttf::parse(&fnt.bytes()).unwrap();
        let f = TextFont { file: 0, height: h, weight: if bold { Weight::Bold } else { Weight::Normal }, slant: Slant::Upright };
        let (Some(m), Some(b), Some(g)) = (glyph(&p, f, c, Format::Metrics), glyph(&p, f, c, Format::Mono), glyph(&p, f, c, Format::Gray8)) else { return Ok(()) };
        prop_assert_eq!((m.black, m.origin, m.inc), (b.black, b.origin, b.inc));
        prop_assert!(m.bytes.is_empty() && m.size == 1);
        prop_assert_eq!(b.size, b.bytes.len());
        prop_assert_eq!(g.size, g.bytes.len());
        prop_assert!(g.bytes.iter().all(|&v| v <= 64));
        if b.size == 0 {
            return Ok(());
        }
        let stride = (b.black.0 as usize + 31) / 32 * 4;
        prop_assert_eq!(b.size % stride, 0);
        prop_assert_eq!(g.size % ((g.black.0 as usize + 3) / 4 * 4), 0);
        let rows = b.size / stride;
        let mut lit = Vec::new();
        for r in 0..rows {
            for x in 0..b.black.0 as usize {
                if b.bytes[r * stride + x / 8] & (0x80 >> (x % 8)) != 0 {
                    lit.push((b.origin.0 + x as i64, r));
                }
            }
        }
        if let Some(w) = abc(&p, f, c) {
            for &(x, _) in &lit {
                prop_assert!(w.a <= x && x < w.a + w.b, "pixel {} outside the black box {:?}", x, w);
            }
        }
        // TextOut at (0, 0): its pixels, by row, the bitmap's rows within the box
        let t = text_pixels(&p, f, &[c], 0, 0).unwrap();
        let asc = metrics(&p, f).unwrap().ascent;
        for &(x, y) in &t {
            let j = asc - y - 1;
            prop_assert!(j >= b.origin.1 - b.black.1 && j < b.origin.1);
            prop_assert!(lit.iter().any(|&(lx, _)| lx == x));
        }
        prop_assert!(!t.is_empty());
    }
    /// a larger em (lfHeight below 0) never measures narrower or shorter
    #[test]
    fn font_measures_grow_with_the_em(seed in 0u32..4096, h in 1i64..60, c in 0x20u32..0x7f) {
        use kikizake::model::gdifont::{metrics, width, Slant, TextFont, Weight};
        let fnt = kikizake::generators::dwrite::font(0x5eed_0000 + seed);
        let p = kikizake::ttf::parse(&fnt.bytes()).unwrap();
        let f = |h: i64| TextFont { file: 0, height: -h, weight: Weight::Normal, slant: Slant::Upright };
        let (Some(a), Some(b)) = (metrics(&p, f(h)), metrics(&p, f(h + 1))) else { return Ok(()) };
        prop_assert!(b.height >= a.height && b.ave >= a.ave && b.max >= a.max);
        prop_assert!(width(&p, f(h + 1), c).unwrap() >= width(&p, f(h), c).unwrap());
    }
}

proptest! {
    /// an elliptic region lies in the box moved up and left by a pixel, its bound tight (no
    /// rows of cancelled edges), the same for the box's corners in any order, and left to
    /// right as well as top to bottom it is one run a row
    #[test]
    fn elliptic_region_is_one_run_a_row_in_its_box(l in -50i32..50, t in -50i32..50, w in 0i32..120, h in 0i32..120, swap in (proptest::bool::ANY, proptest::bool::ANY)) {
        use kikizake::model::gdirgn::elliptic;
        let (r, b) = (l + w, t + h);
        let g = elliptic((l, t, r, b)).unwrap();
        let (a, c) = (if swap.0 { (r, l) } else { (l, r) }, if swap.1 { (b, t) } else { (t, b) });
        prop_assert_eq!(&elliptic((a.0, c.0, a.1, c.1)).unwrap(), &g);
        prop_assert_eq!(g.loose, None);
        for (top, bottom, s) in &g.bands {
            prop_assert_eq!(s.len(), 1);
            prop_assert!(l - 1 <= s[0].0 && s[0].1 <= r && t - 1 <= *top && *bottom <= b, "{:?} outside {:?}", (top, bottom, s), (l, t, r, b));
        }
    }

    /// a region's loose bottom (GDI.RGN.LOOSE) moves with OffsetRgn and goes in CombineRgn
    #[test]
    fn loose_bound_moves_and_combines_away(x in 1i32..20, y in 1i32..20, dx in -9i32..9, dy in -9i32..9) {
        use kikizake::model::rgn::{polygon, SetOp};
        // (a triangle with a zigzag sliver of no width hanging below it, not y-monotone: the
        // general converter's bound reaches the sliver's end)
        let g = polygon(&[vec![(0, 0), (2 * x, 0), (x, y), (x, y + 5), (x, y + 2), (x, y + 6), (x, y)]], false).unwrap();
        let low = g.bounds().3;
        prop_assert_eq!(low, y + 6);
        prop_assert!(g.bands.last().unwrap().1 <= y);
        let mut o = g.clone();
        o.offset(dx, dy);
        prop_assert_eq!(o.bounds().3, low + dy);
        let c = g.combine(&g, SetOp::Or);
        prop_assert_eq!(c.loose, None);
        prop_assert_eq!(c.bands, g.bands);
    }
}

proptest! {
    /// the synthesized italic leaves the advances and the font's metrics but tmItalic as they
    /// are, its black boxes moved right for a glyph above the baseline and left for one below
    /// it, and its glyph bitmaps' widths what GetCharABCWidths says
    #[test]
    fn italic_shears_but_keeps_the_advances(seed in 0u32..4096, h in -40i64..40, bold in any::<bool>()) {
        use kikizake::model::gdifont::{abc, glyph, metrics, width, Format, Slant, TextFont, Weight};
        let fnt = kikizake::generators::dwrite::font(0x5eed_0000 + seed);
        let p = kikizake::ttf::parse(&fnt.bytes()).unwrap();
        let u = TextFont { file: 0, height: h, weight: if bold { Weight::Bold } else { Weight::Normal }, slant: Slant::Upright };
        let i = TextFont { slant: Slant::Italic, ..u };
        let (Some(tu), Some(ti)) = (metrics(&p, u), metrics(&p, i)) else { return Ok(()) };
        prop_assert_eq!(ti.italic, 255);
        prop_assert_eq!(kikizake::model::gdifont::Tm { italic: 0, ..ti }, tu);
        for c in 0x20..0x7fu32 {
            prop_assert_eq!(width(&p, i, c), width(&p, u, c));
            let (Some(a), Some(b)) = (abc(&p, u, c), abc(&p, i, c)) else { continue };
            if a.black != kikizake::model::gdifont::Black::Box {
                continue;
            }
            let (bx, contours) = p.glyphs[kikizake::ttf::glyph_of(&p, c) as usize].as_ref().unwrap();
            // (a glyph whose header box is not its points' (the writer's lenient fonts): the
            // upright box is the header's, the italic one the points')
            let pts: Vec<(i16, i16)> = contours.iter().flatten().copied().collect();
            if pts.iter().map(|q| q.0).min() != Some(bx.0) || pts.iter().map(|q| q.0).max() != Some(bx.2) {
                continue;
            }
            // (above the baseline the shear moves every point right, below it left)
            if pts.iter().all(|q| q.1 >= 0) {
                prop_assert!(b.a >= a.a && b.a + b.b >= a.a + a.b, "{:?} left of {:?}", b, a);
            }
            if pts.iter().all(|q| q.1 <= 0) {
                prop_assert!(b.a <= a.a && b.a + b.b <= a.a + a.b, "{:?} right of {:?}", b, a);
            }
            if let Some(g) = glyph(&p, i, c, Format::Mono) && g.size > 0 && !bold {
                prop_assert!(g.black.0 <= b.b + 1, "{:?} vs {:?}", g, b);
            }
        }
    }
}

proptest! {
    /// GDI's inverse color table holds only the color table's indices, and each entry's own
    /// cell holds an entry at most as far from the cell's centre as it (GDI.GRAD.INDEXED)
    #[test]
    fn inverse_table_holds_near_entries(pal in prop::collection::vec(0u32..0x100_0000, 1..40)) {
        use kikizake::model::gdiinvcmap::{table, Cell};
        let t = table(&pal);
        let d = |e: u32, c: [i64; 3]| -> i64 {
            let ch = [i64::from(e >> 16 & 0xff), i64::from(e >> 8 & 0xff), i64::from(e & 0xff)];
            (0..3).map(|i| (ch[i] - 8 * c[i] - 4).pow(2)).sum()
        };
        for r in 0..32u8 {
            for g in 0..32u8 {
                for b in 0..32u8 {
                    if let Some(i) = t.get(Cell::of(r, g, b)) {
                        prop_assert!(usize::from(i) < pal.len());
                    }
                }
            }
        }
        for &e in &pal {
            let c = [(e >> 19 & 31) as u8, (e >> 11 & 31) as u8, (e >> 3 & 31) as u8];
            let i = t.get(Cell::of(c[0], c[1], c[2]));
            prop_assert!(i.is_some(), "{:06x}'s own cell is not written", e);
            let cc = c.map(i64::from);
            prop_assert!(d(pal[usize::from(i.unwrap())], cc) <= d(e, cc));
        }
    }
}

proptest! {
    /// CreateRoundRectRgn with corners as large as the box (or larger) is CreateEllipticRgn,
    /// and with a corner 0 the box's rectangle a pixel in on the right and bottom
    #[test]
    fn round_rect_region_between_rect_and_ellipse(l in -40i32..40, t in -40i32..40, w in prop_oneof![2i32..120, 2048i32..4200], h in 2i32..120, more in (0i32..50, 0i32..50), c in 0i32..60) {
        use kikizake::model::gdirgn::{elliptic, round_rect};
        use kikizake::model::rgn::Rgn;
        let b = (l, t, l + w, t + h);
        prop_assert_eq!(round_rect(b, w + more.0, h + more.1).unwrap().bands, elliptic(b).unwrap().bands);
        prop_assert_eq!(round_rect(b, 0, c).unwrap().bands, Rgn::rect(l, t, l + w - 1, t + h - 1).bands);
        prop_assert_eq!(round_rect(b, c, 0).unwrap().bands, Rgn::rect(l, t, l + w - 1, t + h - 1).bands);
    }

    /// CreateRoundRectRgn takes any corner sizes, i32::MIN too (whose |.| stays negative and
    /// overflows the corners: GDI wraps, golden region rround-14), and stays inside its box (a
    /// pixel around it for a box 0 across, whose 28.4 box is upside down: golden rround-8)
    #[test]
    fn round_rect_region_takes_any_corner(l in -40i32..40, t in -40i32..40, w in 0i32..120, h in 0i32..120, cw in any::<i32>(), ch in prop_oneof![Just(i32::MIN), Just(i32::MAX), any::<i32>()]) {
        use kikizake::model::gdirgn::round_rect;
        for (a, b) in [(cw, ch), (ch, cw), (i32::MIN, ch), (ch, i32::MIN)] {
            let g = round_rect((l, t, l + w, t + h), a, b).unwrap();
            for q in g.rects() {
                prop_assert!(q.0 >= l - 1 && q.1 >= t - 1 && q.2 <= l + w + 1 && q.3 <= t + h + 1, "{:?}", q);
            }
        }
    }

    /// AngleArc's whole turn ends where it starts, and a negative sweep is the positive one
    /// mirrored about the centre's row (within a 1/16 pixel: whole quarters' control points
    /// are rounded down either way)
    #[test]
    fn angle_arc_turns_and_mirrors(x in -100i32..100, y in -100i32..100, r in 0u32..200, st in -720i32..720, sw in 0i32..1000) {
        use kikizake::model::gdiarc::angle_arc;
        let (st, sw) = (st as f32 / 4.0, sw as f32 / 4.0);
        // (a whole turn ends where it starts, up to the 1/16 pixel the sine and cosine of the
        // end angle may round apart: angle_arc_turn_ends_off_its_start)
        let full = angle_arc(x, y, r, st, 360.0).unwrap();
        let (e, s0) = (full.beziers.last().unwrap()[2], full.start);
        prop_assert!((e.0 - s0.0).abs() <= 1 && (e.1 - s0.1).abs() <= 1, "{:?} {:?}", e, s0);
        let a = angle_arc(x, y, r, st, sw).unwrap();
        let b = angle_arc(x, y, r, -st, -sw).unwrap();
        let m = |p: (i32, i32)| (p.0, 32 * y - p.1);
        prop_assert_eq!(m(a.start), b.start);
        prop_assert_eq!(a.beziers.len(), b.beziers.len());
        for (g, h) in zip_eq(a.beziers.iter(), &b.beziers) {
            for (p, q) in zip_eq(g.iter(), h) {
                let p = m(*p);
                prop_assert!((p.0 - q.0).abs() <= 1 && (p.1 - q.1).abs() <= 1, "{:?} vs {:?}", p, q);
            }
        }
    }
}

/// a styled cosmetic pen's dash cycle is in the pixels, not the calls (GDI.PEN.STYLE): a
/// collinear line drawn in two LineTo steps lights the same pixels as the whole line at once -
/// the phase just keeps counting - while a MoveTo in between restarts the cycle, so the
/// second part's first pixel is lit again whatever the phase reached before it.
#[test]
fn dash_phase_counts_pixels_not_calls() {
    for style in 1..=4 {
        for (dx, dy) in [(1, 0), (0, 1), (1, 1), (2, 1), (1, -2)] {
            for cut in 1..12 {
                let end = (12 * dx, 12 * dy);
                let mid = (cut * dx, cut * dy);
                let (sx, sy) = (4, if dy < 0 { 34 } else { 4 });
                let pre = format!("case c
dib 0 40 40 24
pen 0 {style} 1 #ffffff
bkmode 0 1
moveto 0 {sx} {sy}
");
                let whole = run_case(&parse_cases(&format!("{pre}lineto 0 {} {}
dump 0
end
", sx + end.0, sy + end.1))[0]).expect("whole");
                let split = run_case(&parse_cases(&format!("{pre}lineto 0 {} {}
lineto 0 {} {}
dump 0
end
", sx + mid.0, sy + mid.1, sx + end.0, sy + end.1))[0]).expect("split");
                let pix = |out: &[String]| -> Vec<String> {
                    let i = out.iter().position(|l| l.starts_with("px ")).unwrap();
                    out[i..].to_vec()
                };
                assert_eq!(pix(&whole), pix(&split), "style {style} dir ({dx}, {dy}) cut {cut}: the continued phase differs");
                let restarted = run_case(&parse_cases(&format!("{pre}lineto 0 {} {}
moveto 0 {} {}
lineto 0 {} {}
dump 0
end
", sx + mid.0, sy + mid.1, sx + mid.0, sy + mid.1, sx + end.0, sy + end.1))[0]).expect("restarted");
                // the restarted cycle begins on: the pixel at the MoveTo point is lit
                let i = restarted.iter().position(|l| l.starts_with("px ")).unwrap();
                let row = &restarted[i + 1 + (sy + mid.1) as usize];
                assert!(row[(sx + mid.0) as usize * 6..(sx + mid.0) as usize * 6 + 6] != *"000000",
                    "style {style} dir ({dx}, {dy}) cut {cut}: the restarted cycle does not begin on");
            }
        }
    }
}

/// GDI.PLG.FORWARD, checked against the clause's own wording with independent exact arithmetic:
/// for every general parallelogram (not a rectangle, not a quarter turn, not degenerate) whose
/// corners lie in 0..=6 on an 8 x 8 32 bpp destination (so the bounding box inflated by one fits
/// and neither the clip nor the memory bound takes part), from a 2 x 2, 3 x 2 and 2 x 3 source,
/// every destination pixel is the last texel, in row-major source order, whose footprint's span
/// on that scanline holds it. A texel's corners are scaled by w h to integers; the scanline's
/// two active edges are the lines through the ordered corners (ordered on the unscaled
/// parallelogram, y then x), each evaluated directly at a row rather than walked: the edge that
/// enters at a band boundary at its own vertex's row, plus the scanlines since the scan reached
/// that band (the two differ when the scaled texel's vertex rows are out of the unscaled order).
#[test]
fn plgblt_is_the_forward_texel_scan() {
    // (num, den) with den > 0
    fn ceil(n: i128, d: i128) -> i128 {
        -((-n).div_euclid(d))
    }
    const N: i64 = 8;
    let mut checked = 0u32;
    for (w, h) in [(2i64, 2i64), (3, 2), (2, 3)] {
        let color = |i: i64, j: i64| format!("{:02x}{:02x}8000", i + 1, j + 1);
        let mut pokes = String::new();
        for j in 0..h {
            for i in 0..w {
                pokes.push_str(&format!("poke 1 {i} {j} {}\n", color(i, j)));
            }
        }
        for c in 0..7i64.pow(6) {
            let mut k = c;
            let mut next = || {
                let v = k % 7;
                k /= 7;
                v
            };
            let (x0, y0, x1, y1, x2, y2) = (next(), next(), next(), next(), next(), next());
            let (ux, uy, vx, vy) = (x1 - x0, y1 - y0, x2 - x0, y2 - y0);
            let (fx, fy) = (x1 + vx, y1 + vy);
            if !(0..=6).contains(&fx) || !(0..=6).contains(&fy) || ux * vy == uy * vx {
                continue;
            }
            if (uy == 0 && vx == 0) || (ux == 0 && vy == 0 && uy.abs() == w && vx.abs() == h) {
                continue; // GDI.PLG.RECT and GDI.PLG.TURN
            }
            // the reference: one scan-converted footprint per texel, later texels on top
            let full = [(x0, y0), (x1, y1), (fx, fy), (x2, y2)];
            let mut order = [0usize, 1, 2, 3];
            order.sort_by_key(|&q| (full[q].1, full[q].0));
            let d = i128::from(w * h);
            let mut want = vec![vec![String::from("00000000"); N as usize]; N as usize];
            for j in 0..h {
                for i in 0..w {
                    let corner = |q: usize| -> (i128, i128) {
                        let (di, dj) = [(0, 0), (1, 0), (1, 1), (0, 1)][q];
                        let (ii, jj) = (i128::from(i + di), i128::from(j + dj));
                        (
                            i128::from(x0) * d + i128::from(ux) * ii * i128::from(h) + i128::from(vx) * jj * i128::from(w),
                            i128::from(y0) * d + i128::from(uy) * ii * i128::from(h) + i128::from(vy) * jj * i128::from(w),
                        )
                    };
                    // the x of the edge line through corner a toward corner b, at integer row y
                    let line = |a: usize, b: usize, y: i128| -> (i128, i128) {
                        let u = matches!((a.min(b), a.max(b)), (0, 1) | (2, 3));
                        let (dx, dy) = if u { (ux, uy) } else { (vx, vy) };
                        let (ax, ay) = corner(a);
                        if dy == 0 {
                            (ax, d)
                        } else {
                            let (dx, dy) = (i128::from(dx), i128::from(dy));
                            let (n, den) = (ax * dy + (y * d - ay) * dx, d * dy);
                            if den < 0 { (-n, -den) } else { (n, den) }
                        }
                    };
                    let [s0, s1, s2, s3] = order;
                    let yb = order.map(|q| ceil(corner(q).1, d));
                    // an entering edge starts at its own vertex's row, precomputed, and then
                    // steps once a scanline from where the scan actually is
                    let start2 = yb[0].max(yb[1]);
                    let start3 = start2.max(yb[2]);
                    for y in yb[0]..yb[3] {
                        let (a, b) = if y < yb[1] {
                            (line(s0, s1, y), line(s0, s2, y))
                        } else if y < yb[2] {
                            (line(s1, s3, yb[1] + (y - start2)), line(s0, s2, y))
                        } else {
                            (line(s1, s3, yb[1] + (y - start2)), line(s2, s3, yb[2] + (y - start3)))
                        };
                        let (lo, hi) = if a.0 * b.1 < b.0 * a.1 { (a, b) } else { (b, a) };
                        for x in ceil(lo.0, lo.1)..ceil(hi.0, hi.1) {
                            want[y as usize][x as usize] = color(i, j);
                        }
                    }
                }
            }
            let case = format!("case c\ndib 0 {N} {N} 32\ndib 1 {w} {h} 32\n{pokes}plgblt 0 {x0} {y0} {x1} {y1} {x2} {y2} 1 0 0 {w} {h}\ndump 0\nend\n");
            let out = run_case(&parse_cases(&case)[0]).unwrap_or_else(|e| panic!("{case}: {e:?}"));
            let rows: Vec<String> = want.iter().map(|r| r.concat()).collect();
            let at = out.iter().position(|l| l.starts_with("px 0 ")).expect("dump");
            assert_eq!(out[at + 1..at + 1 + N as usize], rows[..], "{case}");
            checked += 1;
        }
    }
    assert!(checked > 10_000, "{checked} parallelograms");
}

/// Each mask in the native fixture has bit k set if style k creates a pen.
/// All invalid type/cap/join combinations accept just PS_NULL.
#[test]
fn extpen_creation_grid() {
    use kikizake::case::{Op, tokens};
    use kikizake::model::{gdi::Gdi, gdiline::{self, Pen}};

    let mut g = Gdi::default();
    let mut out = Vec::new();
    let op = |text: &str| Op { line: 1, tok: tokens(text) };
    assert!(g.op(&op("dib 0 2 1 32"), &mut out).unwrap());
    let old = Pen::Plain { style: 0, width: 1, color: 0xffffff };
    let mut widths = std::collections::BTreeSet::new();
    for row in include_str!("fixtures/extpen.txt").lines() {
        let fields: Vec<_> = row.split_whitespace().map(|s| u32::from_str_radix(s, 16).unwrap()).collect();
        let [width, cosmetic, round_square, flat] = fields[..] else { panic!("{row}") };
        assert!(widths.insert(width));
        for flags in 0i64..48 {
            let (ty, cap, join) = (flags >> 4, flags & 3, (flags >> 2) & 3);
            let mask = match (ty, cap, join) {
                (2, _, _) | (_, 3, _) | (_, _, 3) => 0x20,
                (0, _, _) => cosmetic,
                (_, 2, _) => flat,
                _ => round_square,
            };
            for kind in 0..16 {
                let style = (ty << 16) | (join << 12) | (cap << 8) | kind;
                let text = format!("extpen 0 {style} 0x{width:x} #123456");
                g.slots[0].as_mut().unwrap().ext.pen = old.clone();
                out.clear();
                assert!(gdiline::op(&mut g, &op(&text), &mut out).unwrap());
                let accepted = mask & (1u32 << kind) != 0;
                let expected = if !accepted {
                    assert_eq!(out, ["pen failed 87"], "{text}");
                    old.clone()
                } else {
                    assert!(out.is_empty(), "{text}: {out:?}");
                    if kind == 5 {
                        Pen::Null
                    } else {
                        Pen::Ext { style, width: i64::from(width.cast_signed()).abs(), color: 0x123456 }
                    }
                };
                assert_eq!(g.slots[0].as_ref().unwrap().ext.pen, expected, "{text}");
            }
        }
    }
    assert_eq!(widths.len(), 33);
}

fn rectangle_commands(poly: usize, dir: i32, w: i32, h: i32) -> String {
    if poly == 0 {
        format!("rectangle 0 2 3 {} {}\n", w + 2, h + 3)
    } else {
        let corners = [(w + 1, 3), (2, 3), (2, h + 2), (w + 1, h + 2)];
        let step = if dir == 1 { 1 } else { 3 };
        let mut shape = String::new();
        for i in 0..4 {
            let (x, y) = corners[(poly - 1 + step * i) % 4];
            let op = if i == 0 { "moveto" } else { "lineto" };
            shape.push_str(&format!("{op} 0 {x} {y}\n"));
        }
        shape.push_str("closefig 0\n");
        shape
    }
}

/// Windows x86 #656. Fold each GetPath count followed by all (x, y, type)
/// triples, in direction, width and height order, separately for each start.
#[test]
fn rectangle_widening_box_sweep() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        for (poly, expected) in [0xb82cc522u32, 0x645a2246, 0x5988ee34, 0xb49539f4, 0xcabe9fe2].into_iter().enumerate() {
            let mut hash = 0u32;
            for dir in 1..=2 {
                for w in 2..=12 {
                    for h in 2..=12 {
                        let shape = rectangle_commands(poly, dir, w, h);
                        let input = format!("case r\ndib 0 16 16 8\nextpen 0 0x10200 3 #ffffff\narcdir 0 {dir}\nbeginpath 0\n{shape}endpath 0\nwiden 0\ngetpath 0\nend\n");
                        let result = run_case(&parse_cases(&input)[0]).unwrap_or_else(|e| panic!("{input} {e:?}"));
                        let points: Vec<_> = result.iter().filter_map(|line| line.strip_prefix("pt ")).collect();
                        hash = hash.wrapping_mul(31).wrapping_add(u32::try_from(points.len()).unwrap());
                        for field in points.iter().flat_map(|point| point.split_whitespace()) {
                            let v = field.parse::<i32>().unwrap();
                            hash = hash.wrapping_mul(31).wrapping_add(u32::from_le_bytes(v.to_le_bytes()));
                        }
                    }
                }
            }
            assert_eq!(hash, expected, "poly {poly}");
        }
    });
}

/// At 1/16 pixel resolution, compare every coordinate and PT_* byte,
/// including the extra support vertex of a clockwise round join.
fn widened_path_hash(mut hash: u32, pen: &str, dir: i32, shape: &str) -> u32 {
    let input = format!("case r\ndib 0 16 16 8\n{pen}\narcdir 0 {dir}\nbeginpath 0\n{shape}endpath 0\nwiden 0\nmapmode 0 8\nwinext 0 16 16\nvpext 0 1 1\ngetpath 0\nend\n");
    let lines = run_case(&parse_cases(&input)[0]).unwrap_or_else(|e| panic!("{input} {e:?}"));
    assert!(lines.iter().any(|s| s == "widen 1"));
    for line in lines {
        if let Some(fields) = line.strip_prefix("path ").or_else(|| line.strip_prefix("pt ")) {
            for n in fields.split_whitespace() {
                let bits = n.parse::<i32>().unwrap().to_le_bytes();
                hash = hash.wrapping_mul(31).wrapping_add(u32::from_le_bytes(bits));
            }
        }
    }
    hash
}

#[test]
fn rectangle_widening_join_grid() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        for (pen, expected) in [
            ("pen 0 0 1 #ffffff", 0xdeab2c70u32), ("pen 0 0 3 #ffffff", 0x1bfb8625),
            ("extpen 0 0x10000 3 #ffffff", 0x1bfb8625), ("extpen 0 0x10100 4 #ffffff", 0x84d419f5),
            ("extpen 0 0x11000 5 #ffffff", 0x4f25d340), ("extpen 0 0x12000 5 #ffffff", 0xb7dae340),
        ] {
            let mut hash = 0;
            for dir in 1..=2 {
                for poly in 0..=4 {
                    for w in 2..=12 {
                        for h in 2..=12 {
                            hash = widened_path_hash(hash, pen, dir, &rectangle_commands(poly, dir, w, h));
                        }
                    }
                }
            }
            assert_eq!(hash, expected, "{pen}");
        }
    });
}

#[test]
fn rectangle_widening_miter_limits() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        let shape = "rectangle 0 2 3 12 9\n";
        for (dir, stages) in [
            (1, [0x7ba2060e, 0xbf83e24f, 0x5a1bfb4d, 0x7b431392]),
            (2, [0xb2ab698e, 0x774226d5, 0xdba59e13, 0xab1c2b92]),
        ] {
            // Adjacent FLOAT limits leave 0, 1, 3 and 4 tips respectively.
            for (i, at) in [0x3f90d0c3, 0x3fb89aae, 0x3fd93925].into_iter().enumerate() {
                for (bits, expected) in [(at - 1, stages[i]), (at, stages[i + 1])] {
                    let pen = |style| format!("extpen 0 {style:#x} 5 #ffffff\nmiter 0 {}", f32::from_bits(bits));
                    assert_eq!(widened_path_hash(0, &pen(0x11000), dir, shape), stages[0]);
                    assert_eq!(widened_path_hash(0, &pen(0x12000), dir, shape), expected);
                }
            }
        }
    });
}

#[test]
fn open_miter_grid() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        // x86 GetPath in sixteenths, folding every count, coordinate and type.
        for (width, expected) in zip_eq(1..=6, [0x4f9677bc, 0xe36f2188, 0x58a9c1dc, 0x4e6e8cf0, 0x2a8e7478, 0x6ed746b0]) {
            let mut hash = 0;
            for style in [0x12000, 0x12200] {
                for limit in [2, 10] {
                    let pen = format!("extpen 0 {style:#x} {width} #ffffff\nmiter 0 {limit}");
                    for u in [-1, 1] {
                        for v in [-1, 1] {
                            for f in [-1, 1] {
                                for i in 2..=13 {
                                    let (x, y) = (8*u*f, v*f);
                                    let (a, b) = (x - 9*u, y + i*v);
                                    let shape = format!("polyline 0 0 0 {x} {y} {a} {b} {x} {}\n", b + 3*v);
                                    hash = widened_path_hash(hash, &pen, 1, &shape);
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(hash, expected, "width {width}");
        }
        // At scale 23 the second tip is (-63,21) relative to the bend,
        // while the neighboring scale 22 gives (-64,22).
        let mut hash = 0;
        for scale in 1..=512 {
            let (a, b) = (8 - 9*scale, 1 + 13*scale);
            let shape = format!("polyline 0 0 0 8 1 {a} {b} {} {}\n", a + 9, b + 3);
            hash = widened_path_hash(hash, "extpen 0 0x12200 5 #ffffff", 1, &shape);
        }
        assert_eq!(hash, 0xb61dd8f1);
    });
}

#[test]
fn open_miter_scope() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        for (width, limit, points) in [
            (5, 3, "0 0 8 1 -1 14 8 17"),
            (5, 10, "0 0 1 1 2 2 3 2"),
            (5, 10, "0 0 1 1 2 1 0 0"),
            (4, 10, "0 0 8 1 -13 14 -4 17"),
        ] {
            let input = format!("case p\ndib 0 16 16 8\nextpen 0 0x12000 {width} #ffffff\nmiter 0 {limit}\nbeginpath 0\npolyline 0 {points}\nendpath 0\nwiden 0\nend\n");
            assert!(matches!(run_case(&parse_cases(&input)[0]), Err(model::Fail::Unmodeled(_))));
        }
    });
}

#[test]
fn open_join_grid() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        for (pen, grid, random) in [
            ("pen 0 0 1 #ffffff", 0x2d541f40, 0x648c79bc),
            ("pen 0 0 3 #ffffff", 0x57a443c0, 0x0c84274e),
            ("extpen 0 0x10000 3 #ffffff", 0x57a443c0, 0x0c84274e),
            ("extpen 0 0x10100 4 #ffffff", 0xa8e04ad0, 0x384da6f9),
            ("extpen 0 0x10200 3 #ffffff", 0x0ddae680, 0x75ee3f31),
            ("extpen 0 0x11000 5 #ffffff", 0x1c2fde80, 0x1aac4304),
        ] {
            let check = |hash, [x, y, a, b, c, d]: [i32; 6]| {
                let (u, v) = (x + a, y + b);
                let shape = format!("polyline 0 0 0 {x} {y} {u} {v} {} {}\n", u + c, v + d);
                widened_path_hash(hash, pen, 1, &shape)
            };
            let mut hash = 0;
            for x in 4..=10 {
                for a in 2..=8 {
                    for c in 5..=12 {
                        for b in 5..=9 {
                            hash = check(hash, [x, 1, -a, b, c, 3]);
                        }
                    }
                }
            }
            assert_eq!(hash, grid, "{pen} near widen-*-11");
            let mut seed = 883747u32;
            let mut hash = 0;
            let mut count = 0;
            for _ in 0..10_000 {
                let edges @ [x, y, a, b, c, d] = std::array::from_fn(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    i32::try_from((seed >> 12) % 41).unwrap() - 20
                });
                if x*b == y*a || a*d == b*c || (x+a+c == 0 && y+b+d == 0) {
                    continue;
                }
                hash = check(hash, edges);
                count += 1;
            }
            assert_eq!(count, 9894);
            assert_eq!(hash, random, "{pen} all directions");
        }
    });
}

#[test]
fn open_join_scope() {
    let ctx = model::ModelContext { arch: 32, cpu: None, fitted: model::Fitted::Withheld };
    ctx.evaluate(|| {
        for (width, points) in [
            (3, "0 0 1 1 2 2 3 2"),
            (3, "0 0 1 1 2 1 0 0"),
            (3, "0 0 8 1 -13 14 -4 17"),
            (4, "0 0 8 1 -1 14 8 17"),
        ] {
            let input = format!("case p\ndib 0 16 16 8\nextpen 0 0x10200 {width} #ffffff\nbeginpath 0\npolyline 0 {points}\nendpath 0\nwiden 0\nend\n");
            assert!(matches!(run_case(&parse_cases(&input)[0]), Err(model::Fail::Unmodeled(_))));
        }
    });
}

/// Invert both patrop transforms analytically in half units. At a boundary,
/// the device scan includes its left crossing and excludes its right one.
/// A step right increases u and decreases v for both transforms. Thus the
/// logical left and bottom edges are included, the right and top excluded.
#[test]
fn transformed_patblt_inverts_each_covered_pixel_once() {
    for (world, shear) in [("1 0.5 0 1 6 4", true), ("1 1 -1 1 12 2", false)] {
        for (rop, xor) in [("0x5a0049", 0xe0u8), ("0x550009", 0xff)] {
            for x in 0..=2 {
                for y in 0..=2 {
                    let sizes = (1..=3).flat_map(|w| (1..=3).map(move |h| (w, h))).chain([(7, 6)]);
                    for (w, h) in sizes {
                        let case = format!("case c\ndib 0 24 24 8\nfill 0 7\nbrush 0 solid #ff0000\ndump 0\ngmode 0 2\nsetxform 0 {world}\npatblt 0 {x} {y} {w} {h} {rop}\ndump 0\nend\n");
                        let out = run_case(&parse_cases(&case)[0]).expect("transformed PatBlt");
                        let first = out.iter().position(|l| l == "px 0 24 24 8").unwrap();
                        let last = out.iter().rposition(|l| l == "px 0 24 24 8").unwrap();
                        assert_eq!(out[first + 25..last], ["gmode 1", "setxform 1", "ret 1"]);
                        for j in 0..24 {
                            let row = &out[first + 1 + j as usize];
                            let mut want = String::new();
                            for i in 0..24 {
                                let (u, v) = if shear {
                                    (2 * (i - 6), 2 * (j - 4) - (i - 6))
                                } else {
                                    ((j - 2) + (i - 12), (j - 2) - (i - 12))
                                };
                                let inside = (2 * x..2 * (x + w)).contains(&u) && 2 * y < v && v <= 2 * (y + h);
                                let at = 2 * i as usize;
                                let old = u8::from_str_radix(&row[at..at + 2], 16).unwrap();
                                let new = if inside { old ^ xor } else { old };
                                want.push_str(&format!("{new:02x}"));
                            }
                            assert_eq!(out[last + 1 + j as usize], want, "row {j}: {case}");
                        }
                    }
                }
            }
        }
    }
}
