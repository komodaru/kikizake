//! The path suite: paths of every shape, GetPath, FlattenPath, WidenPath, PathToRegion,
//! StrokePath / FillPath, SelectClipPath.
use super::*;

const SHAPES: &[&str] = &[
    "moveto 0 2 3\nlineto 0 9 4\nlineto 0 5 11",
    "moveto 0 2 3\nlineto 0 9 4\nlineto 0 5 11\nclosefig 0",
    "rectangle 0 2 3 12 9",
    "rectangle 0 12 9 2 3",
    "ellipse 0 2 3 12 9",
    "ellipse 0 1 1 4 4",
    "roundrect 0 2 3 14 11 5 4",
    "arc 0 2 3 14 11 14 3 2 11",
    "arcto 0 2 3 14 11 14 3 2 11",
    "pie 0 2 3 14 11 14 3 2 11",
    "chord 0 2 3 14 11 14 3 2 11",
    "polyline 0 1 1 8 2 3 9 12 12",
    "polygon 0 1 1 8 2 3 9 12 12",
    "moveto 0 1 1\npolybezier 0 1 1 9 0 13 12 2 12",
    "moveto 0 1 1\npolybezierto 0 9 0 13 12 2 12",
    "moveto 0 1 1\npolylineto 0 5 5 9 1",
    "moveto 0 1 1\nlineto 0 5 5\nmoveto 0 8 1\nlineto 0 12 7\nlineto 0 8 9\nclosefig 0",
];

pub fn path() -> String {
    let mut s = String::from("# kikizake suite path: GDI paths (SPEC.md). Made by `kikizake gen path`.\n");
    let mut r = XorShift32::new(0x9a7b_0000);
    for (i, sh) in SHAPES.iter().enumerate() {
        for dir in [2, 1] {
            writeln!(s, "case shape-{i}-{dir}\ndib 0 16 16 8\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000\narcdir 0 {dir}\nbeginpath 0\n{sh}\nendpath 0\ngetpath 0");
            writeln!(s, "flatten 0\ngetpath 0\npathrgn 0 0\nrgndata 0\nend");
        }
        for op in ["strokepath", "fillpath", "strokefill"] {
            writeln!(s, "case draw-{i}-{op}\ndib 0 16 16 8\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000\npolyfill 0 {}\nbeginpath 0\n{sh}\nendpath 0\n{op} 0\ngetpath 0\ndump 0\nend", 1 + i % 2);
        }
        writeln!(s, "case clip-{i}\ndib 0 16 16 8\nfill 0 {}\nbeginpath 0\n{sh}\nendpath 0\nselclippath 0 {}\nclipbox 0\nbrush 0 solid #ffffff\npatblt 0 0 0 16 16 0xf00021\ndump 0\nend", r.next(), r.range(1, 5));
    }
    // WidenPath with geometric pens
    for (i, (st, w)) in [(0u32, 1), (0, 3), (0x10000, 3), (0x10100, 4), (0x10200, 3), (0x11000, 5), (0x12000, 5)].iter().enumerate() {
        for k in [2, 11, 4] {
            writeln!(s, "case widen-{i}-{k}\ndib 0 16 16 8");
            if *st >= 0x10000 {
                writeln!(s, "extpen 0 {st:#x} {w} #ffffff");
            } else {
                writeln!(s, "pen 0 {st} {w} #ffffff");
            }
            writeln!(s, "beginpath 0\n{}\nendpath 0\nwiden 0\ngetpath 0\nend", SHAPES[k]);
        }
    }
    // the path's state machine: calls out of order
    for (i, c) in ["getpath 0\nendpath 0\nflatten 0\nstrokepath 0\nfillpath 0\npathrgn 0 1\nselclippath 0 5\nabortpath 0\nclosefig 0",
        "beginpath 0\ngetpath 0\nmoveto 0 1 1\nlineto 0 4 4\ngetpath 0\nfillpath 0\nabortpath 0\ngetpath 0\nendpath 0",
        "beginpath 0\nmoveto 0 1 1\nlineto 0 4 4\nbeginpath 0\nlineto 0 2 5\nendpath 0\ngetpath 0",
        "beginpath 0\nendpath 0\ngetpath 0\npathrgn 0 1\nfillpath 0\ngetpath 0",
        "beginpath 0\nclosefig 0\nmoveto 0 3 3\nclosefig 0\nlineto 0 5 3\nclosefig 0\nclosefig 0\nendpath 0\ngetpath 0",
        "beginpath 0\nmoveto 0 1 1\nmoveto 0 2 2\nlineto 0 5 2\nmoveto 0 6 6\nendpath 0\ngetpath 0\nstrokepath 0\ngetpath 0"].iter().enumerate() {
        writeln!(s, "case order-{i}\ndib 0 8 8 8\npen 0 0 1 #ffffff\n{c}\ndump 0\nend");
    }
    // Polyline and Polygon of one point in a path, then a line
    writeln!(s, "case polyshort\ndib 0 8 8 8\npen 0 0 1 #ffffff\nbeginpath 0\npolyline 0 2 2\npolygon 0 3 3\nmoveto 0 1 1\nlineto 0 5 2\nendpath 0\ngetpath 0\nend");
    writeln!(s, "case miter\ndib 0 8 8 8\nmiter 0 3\nmiter 0 0.5\nmiter 0 20\nend");
    // random polygons and polylines, through a region and drawn
    for i in 0..60 {
        writeln!(s, "case random-{i}\ndib 0 20 20 8\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000\npolyfill 0 {}\nbeginpath 0", 1 + i % 2);
        for _ in 0..r.range(1, 3) {
            let n = r.range(2, 6);
            let p: Vec<String> = (0..n).map(|_| format!("{} {}", r.range(-2, 22), r.range(-2, 22))).collect();
            writeln!(s, "{} 0 {}", if r.chance(2) { "polygon" } else { "polyline" }, p.join(" "));
        }
        writeln!(s, "endpath 0\ngetpath 0\n{} 0\ndump 0\nend", ["fillpath", "strokepath", "strokefill"][r.range(0, 2) as usize]);
    }
    // random curves (their own stream): the Bézier points GetPath returns, FlattenPath's lines,
    // PathToRegion's pixels, and the path filled and stroked
    let mut r = XorShift32::new(0x9a7b_c0de);
    for i in 0..160 {
        let c = |r: &mut XorShift32| r.range(-3, 26);
        let q = |r: &mut XorShift32, n: usize| Vec::<_>::from_fn(n, |_| c(r).to_string()).join(" ");
        let sh = match r.range(0, 6) {
            0 => format!("ellipse 0 {}", q(&mut r, 4)),
            1 => format!("roundrect 0 {} {} {}", q(&mut r, 4), r.range(0, 16), r.range(0, 16)),
            2 => format!("arc 0 {}", q(&mut r, 8)),
            3 => format!("arcto 0 {}", q(&mut r, 8)),
            4 => format!("pie 0 {}", q(&mut r, 8)),
            5 => format!("chord 0 {}", q(&mut r, 8)),
            _ => format!("moveto 0 {}\npolybezierto 0 {}", q(&mut r, 2), q(&mut r, 6)),
        };
        let dir = r.range(1, 2);
        let tail = if i % 2 == 0 { "getpath 0\nflatten 0\ngetpath 0\npathrgn 0 0\nrgndata 0".to_string() } else { format!("{} 0\ndump 0", ["fillpath", "strokepath", "strokefill"][r.range(0, 2) as usize]) };
        writeln!(s, "case curve-{i}\ndib 0 24 24 8\npen 0 0 1 #ffffff\nbrush 0 solid #ff0000\npolyfill 0 {}\narcdir 0 {dir}\nbeginpath 0\n{sh}\nendpath 0\n{tail}\nend", r.range(1, 2));
    }
    // round rectangles and arcs in a path, both directions, their Bézier points and FlattenPath's
    // lines only (their own stream): corner radii from 0 past the box, arcs of every span
    let mut r = XorShift32::new(0x0a2c_9a7e);
    for i in 0..96 {
        let c = |r: &mut XorShift32| r.range(-3, 26);
        let q = |r: &mut XorShift32, n: usize| Vec::<_>::from_fn(n, |_| c(r).to_string()).join(" ");
        let sh = match i % 6 {
            0 | 1 => format!("roundrect 0 {} {} {}", q(&mut r, 4), r.range(0, 24), r.range(0, 24)),
            2 => format!("arc 0 {}", q(&mut r, 8)),
            3 => format!("arcto 0 {}", q(&mut r, 8)),
            4 => format!("pie 0 {}", q(&mut r, 8)),
            _ => format!("chord 0 {}", q(&mut r, 8)),
        };
        writeln!(s, "case arcpath-{i}\ndib 0 8 8 8\narcdir 0 {}\nbeginpath 0\n{sh}\nendpath 0\ngetpath 0\nflatten 0\ngetpath 0\nend", 1 + i / 6 % 2);
    }
    // large arcs (their own stream): FlattenPath's many lines show a part-quarter Bézier's
    // control points to a fraction of a pixel
    let mut r = XorShift32::new(0x0a2c_f1a7);
    for i in 0..64 {
        let c = |r: &mut XorShift32| r.range(-300, 300);
        let q = |r: &mut XorShift32, n: usize| Vec::<_>::from_fn(n, |_| c(r).to_string()).join(" ");
        writeln!(s, "case arcflat-{i}\ndib 0 8 8 8\narcdir 0 {}\nbeginpath 0\narc 0 {}\nendpath 0\ngetpath 0\nflatten 0\ngetpath 0\nend", 1 + i % 2, q(&mut r, 8));
    }
    // arcs drawn through a 1/16 mapping (their own stream): logical units of a sixteenth of a
    // device pixel, so GetPath shows the 28.4 points themselves; a whole Ellipse first to show
    // the mapping keeps the device path as it is
    let mut r = XorShift32::new(0x0a2c_f1f6);
    for i in 0..96 {
        let n = [8, 32, 300][i % 3];
        let c = |r: &mut XorShift32| r.range(-n, n);
        let q = |r: &mut XorShift32, k: usize| Vec::<_>::from_fn(k, |_| (16 * c(r)).to_string()).join(" ");
        let sh = ["arc", "pie", "chord"][i / 3 % 3];
        let sh = if i < 3 { format!("ellipse 0 {}", q(&mut r, 4)) } else { format!("{sh} 0 {}", q(&mut r, 8)) };
        writeln!(s, "case arcfix-{i}\ndib 0 8 8 8\nmapmode 0 8\nwinext 0 16 16\nvpext 0 1 1\narcdir 0 {}\nbeginpath 0\n{sh}\nendpath 0\ngetpath 0\nend", 1 + i / 9 % 2);
    }
    // RoundRect's corners over a grid of corner sizes, a box wide enough for each, both
    // directions: GetPath before and after FlattenPath
    for i in 0..200 {
        let (w, h, dir) = (i % 10 + 1, i / 10 % 10 + 1, 1 + i / 100);
        writeln!(s, "case rrgrid-{i}\ndib 0 8 8 8\narcdir 0 {dir}\nbeginpath 0\nroundrect 0 3 2 40 33 {w} {h}\nendpath 0\ngetpath 0\nflatten 0\ngetpath 0\nend");
    }
    // a region's bound below its last row of pixels (GDI.RGN.LOOSE): a triangle with a sliver
    // of no width hanging from it, y-monotone, of 34 points (GDI's converter for one small
    // figure: a tight bound) and of 44 (the general one: down to the sliver's end)
    for n in [31, 41] {
        writeln!(s, "case loose-{n}\ndib 0 48 16 8\nbeginpath 0\nmoveto 0 0 0");
        for x in 1..n {
            writeln!(s, "lineto 0 {x} 0");
        }
        let m = (n - 1) / 2;
        writeln!(s, "lineto 0 {m} 4\nlineto 0 {m} 9\nlineto 0 {m} 4\nclosefig 0\nendpath 0\npathrgn 0 0\nrgndata 0\nend");
    }
    // AngleArc in a path: sweeps under 3 degrees, under 90, whole turns, negative, past 3600,
    // each arc direction; the path, the current position, its flattening and its pixels
    let angles: [(&str, &str); 16] = [("30", "100"), ("0", "45"), ("10", "2.5"), ("-20", "1"), ("45", "360"), ("90", "720"), ("15", "-100"), ("200", "-400"), ("0", "0"), ("3700", "50"), ("-3650", "120"), ("359.5", "1.25"), ("89.999", "0.002"), ("0", "4000"), ("12.75", "77.5"), ("270", "-270")];
    for (i, (a, b)) in angles.iter().enumerate() {
        for dir in [1, 2] {
            let (x, y, rad) = (r.range(4, 28), r.range(4, 28), r.range(0, 24));
            writeln!(s, "case anglearc-{i}-{dir}\ndib 0 32 32 8\narcdir 0 {dir}\nbeginpath 0\nmoveto 0 {} {}\nanglearc 0 {x} {y} {rad} {a} {b}\ngetpos 0\nendpath 0\ngetpath 0\nflatten 0\ngetpath 0\npathrgn 0 0\nrgndata 0\nend", r.range(0, 32), r.range(0, 32));
        }
    }
    // AngleArc twice in one figure, then closed and filled; and a radius past 2^31
    writeln!(s, "case anglearc-two\ndib 0 32 32 8\nbrush 0 solid #ff0000\nbeginpath 0\nanglearc 0 16 16 10 0 90\nanglearc 0 16 16 6 90 -180\nclosefig 0\nendpath 0\ngetpath 0\nfillpath 0\ndump 0\nend");
    writeln!(s, "case anglearc-neg\ndib 0 32 32 8\nbeginpath 0\nanglearc 0 16 16 -1 0 90\nendpath 0\ngetpath 0\nend");
    // (added after) whole turns whose end the model puts 1/16 pixel off the start, where that
    // rounds to another pixel (the review of 8480456, 5.2: 178 at 49.25 degrees about 0, 0, and
    // the model's own search about 16, 16): whether GDI's end is its start
    for (x, y, rad, a) in [(0, 0, 178, "49.25"), (16, 16, 62, "32.75"), (16, 16, 107, "41.25"), (16, 16, 108, "-144"), (16, 16, 112, "52.25"), (16, 16, 112, "127.75")] {
        writeln!(s, "case anglearc-turn-{rad}-{a}\ndib 0 32 32 8\nbeginpath 0\nanglearc 0 {x} {y} {rad} {a} 360\ngetpos 0\nendpath 0\ngetpath 0\nend");
    }
    // (added after, their own stream) Ellipse's boxes past 65536 pixels, to the 28.4 limit and
    // past it: the widths where 0.5522847498 and the irrational floor apart (82800, 160117, ..)
    // and their neighbours, both directions; through the 1/16 mapping (GetPath shows the 28.4
    // points, the logical coordinates 16 times the device's within 32 bits), then in pixels
    // (GetPath rounds them), on to 2^31
    // (the widths, 2^20, 2^24, 2^27 - 2, 2^27, 2^27 + 2, 2^28 - 64 among them; the heights
    // the same read backwards; a box about the origin, l = ox - w / 2)
    let big: [i64; 18] = [65537, 82799, 82800, 82801, 131072, 160117, 165599, 237434, 392068, 1048576, 16777216, 134217726, 134217728, 134217730, 268435392, 171081, 430442, 612486];
    let mut r = XorShift32::new(0x0e11_b16e);
    // (x / 2, x 16: shifts that cannot overflow these i64s)
    let half = |x: i64| x >> 1;
    let fix = |x: i64| x.saturating_mul(16);
    for (i, (&w, &h)) in big.iter().zip(big.iter().rev()).enumerate() {
        let (ox, oy) = (r.range(-3, 3), r.range(-3, 3));
        let (l, t) = (ox.saturating_sub(half(w)), oy.saturating_sub(half(h)));
        for dir in [1, 2] {
            writeln!(s, "case ellipsebig-{i}-{dir}\ndib 0 8 8 8\nmapmode 0 8\nwinext 0 16 16\nvpext 0 1 1\narcdir 0 {dir}\nbeginpath 0\nellipse 0 {} {} {} {}\nendpath 0\ngetpath 0\nend", fix(l), fix(t), fix(l.saturating_add(w)), fix(t.saturating_add(h)));
        }
    }
    // (the first widths where 0.5522847498's inset and the irrational's round to another
    // pixel: 171081, 430442, 612486, square; then past the 28.4 limit: 2^27, 2^28 - 2, 2^28,
    // 2^30, 2^31 - 2)
    let px: [(i64, i64); 9] = [(171081, 171081), (430442, 430442), (612486, 612486), (82800, 2147483646), (134217728, 268435456), (268435454, 134217728), (268435456, 82800), (1073741824, 1073741824), (2147483646, 65537)];
    for (i, &(w, h)) in px.iter().enumerate() {
        let (ox, oy) = (r.range(-3, 3), r.range(-3, 3));
        let (l, t) = (ox.saturating_sub(half(w)), oy.saturating_sub(half(h)));
        for dir in [1, 2] {
            writeln!(s, "case ellipsebigpx-{i}-{dir}\ndib 0 8 8 8\narcdir 0 {dir}\nbeginpath 0\nellipse 0 {l} {t} {} {}\nendpath 0\ngetpath 0\nend", l.saturating_add(w), t.saturating_add(h));
        }
    }
    // (added after) where a box past the 28.4 limit lands: small boxes with a corner or both
    // past 2^27 (16 x past 32 bits), across and down, each corner order, and the sides about
    // the largest box measured to record a figure (16 (w - 1) about 2^31 - 64): corners
    // 2^27 + 2, 2^27 - 5, -2^27 - 5, 2^28 + 3, 2^30 + 1, -2^30 - 9; sides 2^27 - 4 .. 2^27 - 1
    // from -2^27 + 3
    let wrap: [(i64, i64, i64, i64); 20] = [(134217730, 3, 134217740, 11), (3, 134217730, 11, 134217740), (134217723, 3, 134217733, 11), (3, 134217723, 11, 134217733), (-134217733, 3, -134217723, 11), (3, -134217733, 11, -134217723), (268435459, 3, 268435469, 11), (3, 268435459, 11, 268435469), (1073741825, 3, 1073741833, 11), (3, 1073741825, 11, 1073741833), (-1073741833, 3, -1073741825, 11), (134217740, 11, 134217730, 3), (-134217725, 3, 134217724, 11), (-134217725, 3, 134217725, 11), (-134217725, 3, 134217726, 11), (-134217725, 3, 134217727, 11), (3, -134217725, 11, 134217724), (3, -134217725, 11, 134217725), (3, -134217725, 11, 134217726), (-134217727, -134217727, 134217727, 134217727)];
    for (i, &(l, t, rr, b)) in wrap.iter().enumerate() {
        for dir in [1, 2] {
            writeln!(s, "case ellipsewrap-{i}-{dir}\ndib 0 8 8 8\narcdir 0 {dir}\nbeginpath 0\nellipse 0 {l} {t} {rr} {b}\nendpath 0\ngetpath 0\nend");
        }
    }
    // (added after) the sides whose 28.4 width 16 (r - l), taken to 32 bits, is about 2^31,
    // -2^31 and 0: k pixels wide for k = 2^27 - 3 .. 2^27 + 2 and 2^28 - 2 .. 2^28 + 2, across
    // from 3, down from 3, and across from -2^29 - 5
    let ks: [i64; 11] = [134217725, 134217726, 134217727, 134217728, 134217729, 134217730, 268435454, 268435455, 268435456, 268435457, 268435458];
    for (i, &k) in ks.iter().enumerate() {
        let boxes = [(3, 3, k.saturating_add(3), 11), (3, 3, 11, k.saturating_add(3)), (-536870917, 3, k.saturating_sub(536870917), 11)];
        for (j, &(l, t, rr, b)) in boxes.iter().enumerate() {
            for dir in [1, 2] {
                writeln!(s, "case ellipseedge-{i}-{j}-{dir}\ndib 0 8 8 8\narcdir 0 {dir}\nbeginpath 0\nellipse 0 {l} {t} {rr} {b}\nendpath 0\ngetpath 0\nend");
            }
        }
    }
    // Ellipse without a path: 28.4 translation by a whole period, wrapped widths,
    // half-period widths, LONG limits, and zero or reversed one-pixel axes.
    for (i, (l, t, r, b)) in [
        (2, 1, 7, 6), (268435458, 1, 268435463, 6), (2, -268435455, 7, -268435450),
        (-268435454, -268435455, -268435449, -268435450), (2, 1, 268435463, 6),
        (2, 1, 268435458, 6), (2, 1, 134217730, 6), (2, 1, 134217735, 6),
        (2, 1, 2, 6), (2, 6, 3, 1), (-2147483646, 1, 2147483646, 6),
    ].into_iter().enumerate() {
        for (brush, name) in [("null", "null"), ("solid #ff0000", "solid")] {
            writeln!(s, "case ellipse-outside-{i}-{name}\ndib 0 8 8 8\npen 0 0 1 #ffffff\nbrush 0 {brush}\nellipse 0 {l} {t} {r} {b}\ndump 0\nend");
        }
    }
    // RoundRect with a corner of negative size (GDI.PATH.CURVE)
    for (i, (w, h)) in [(-4, 6), (6, -4), (-4, -6), (-40, 6)].iter().enumerate() {
        writeln!(s, "case rrneg-{i}\ndib 0 8 8 8\nbeginpath 0\nroundrect 0 3 2 23 19 {w} {h}\nendpath 0\ngetpath 0\nend");
    }
    s
}
