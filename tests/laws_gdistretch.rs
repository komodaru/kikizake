//! A row of one-hot words makes the chosen source pixels visible in each
//! destination word. Derive sample positions by crossing source edges.
use kikizake::model::gdi::{Gdi, Slot, Surf};
use pairs::zip_eq;

mod casefile;
mod pairs;

/// Project the two source pixels' edges independently. The implementation
/// instead maps each destination center back to one source sample.
#[test]
fn partial_halftone_intervals() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut checked = 0;
        for vertical in [false, true] {
            let point = |p| if vertical { (0, p) } else { (p, 0) };
            let extent = |n| if vertical { (1, n) } else { (n, 1) };
            let (dw, dh) = extent(3);
            let (sw, sh) = extent(2);
            let old = 0xaabbccdd;
            for n in 2..=6 {
                for m in n + 1..=13 {
                    let edge = |k: i32| (2 * k * m + n) / (2 * n);
                    for s in -n..=2 {
                        if s == 0 && n == 2 { continue; }
                        for t in -m..=3 {
                            for ss in [-1, 1] {
                                for ts in [-1, 1] {
                                    let mut dst = Slot::new(Surf::new(dw, dh, 32, false, true, Vec::new()));
                                    dst.mode = 4;
                                    let mut src = Surf::new(sw, sh, 32, false, true, Vec::new());
                                    for p in 0..3 {
                                        let (x, y) = point(p);
                                        dst.s.set(x, y, old);
                                    }
                                    let mut expected = [old; 3];
                                    let empty = s + n <= 0 || s >= 2 || t + m <= 0 || t >= 3;
                                    let mut hit = false;
                                    for (p, color) in [(0, 0x302010), (1, 0x302011)] {
                                        let (x, y) = point(p);
                                        src.set(x, y, 0xee000000 | color);
                                        if !(s..s + n).contains(&p) { continue; }
                                        let lo = edge(p - s);
                                        let hi = edge(p - s + 1);
                                        for i in lo..hi {
                                            let q = t + if ss == ts { i } else { m - 1 - i };
                                            if (0..3).contains(&q) {
                                                expected[q as usize] = color;
                                                hit = true;
                                            }
                                        }
                                    }
                                    let mut g = Gdi::new();
                                    g.slots[0] = Some(dst);
                                    g.slots[1] = Some(Slot::new(src));
                                    let (x, y) = point(if ts > 0 { t } else { t + m - 1 });
                                    let (sx, sy) = point(if ss > 0 { s } else { s + n - 1 });
                                    let (w, h) = extent(ts * m);
                                    let (a, b) = extent(ss * n);
                                    let ok = g.stretch(0, x, y, w, h, 1, sx, sy, a, b, 0xcc0020).unwrap();
                                    assert_eq!(ok, empty || hit);
                                    for (i, value) in expected.into_iter().enumerate() {
                                        let (x, y) = point(i as i32);
                                        let cleared = hit && value == old && (t..t + m).contains(&(i as i32));
                                        let actual = g.slots[0].as_ref().unwrap().s.get(x, y);
                                        assert_eq!(actual, if cleared { 0 } else { value });
                                    }
                                    checked += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(checked, 30744);
    });
}

#[test]
fn partial_halftone_enlargement() {
    use kikizake::model::{Fitted, ModelContext, run_case};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    let generated = kikizake::generators::suite("stretch").unwrap();
    let recorded = include_str!("../golden/stretch-32/stdout.txt").replace("\r\n", "\n");
    ctx.evaluate(|| {
        for id in [15, 17, 21, 33, 52, 107, 149, 185, 214, 226] {
            let name = format!("random-{id}");
            let case = kikizake::case::parse_cases(casefile::input_case(&generated, &name));
            let result = run_case(case.first().unwrap()).unwrap();
            assert_eq!(result, casefile::golden_case(&recorded, &name), "{name}");
        }
        // A black/white checker becomes grey only when both rows and
        // columns are sampled by the visible destination (#655).
        for n in [4, 14, 32] {
            for (width, height, expected) in [(1, 1, 0), (n, 1, 0), (1, n, 0), (n, n, 0x808080)] {
                let mut g = Gdi::new();
                let mut dest = Slot::new(Surf::new(width, height, 32, false, true, Vec::new()));
                dest.mode = 4;
                dest.s.set(0, 0, 0xaabbccdd);
                let mut source = Surf::new(2, 2, 32, false, true, Vec::new());
                source.set(0, 1, 0xffffff);
                source.set(1, 0, 0xffffff);
                g.slots[0] = Some(dest);
                g.slots[1] = Some(Slot::new(source));
                assert!(g.stretch(0, 0, 0, n, n, 1, 0, 0, 3, 3, 0xcc0020).unwrap());
                assert_eq!(g.slots[0].as_ref().unwrap().s.get(0, 0), expected);
            }
        }
        // One visible destination pixel. The mirrored sample and the
        // unmirrored one lie on opposite sides of the source edge.
        let old = 0xaabbccdd;
        for (x, w, sx, sw, success, pixel) in [
            (0, 3, 0, -2, true, 0x302010),
            (0, 3, -1, 2, false, old),
            (2, -3, 0, -2, false, old),
            (2, -3, -1, 2, true, 0x302010),
            (0, 3, -1, -2, true, old),
            (1, 3, 0, -2, true, old),
            (0, 4, 0, -3, true, 0x302010),
        ] {
            let mut g = Gdi::new();
            let mut dest = Slot::new(Surf::new(1, 1, 32, false, true, Vec::new()));
            dest.mode = 4;
            dest.s.set(0, 0, old);
            let mut src = Surf::new(1, 1, 32, false, true, Vec::new());
            src.set(0, 0, 0xee302010);
            g.slots[0] = Some(dest);
            g.slots[1] = Some(Slot::new(src));
            assert_eq!(g.stretch(0, x, 0, w, 1, 1, sx, 0, sw, 1, 0xcc0020).unwrap(), success);
            assert_eq!(g.slots[0].as_ref().unwrap().s.get(0, 0), pixel);
        }
    });
}

/// #655. Compare the model with the existing x86 record. The in-bounds
/// control repeats the last visible row to complete the second box.
#[test]
fn fitted_mixed_packed_last_box() {
    use kikizake::model::{Fitted, ModelContext, gdi::default_palette, run_case};
    let generated = kikizake::generators::suite("stretch").unwrap();
    let case = kikizake::case::parse_cases(casefile::input_case(&generated, "random-70"));
    let recorded = include_str!("../golden/stretch-32/stdout.txt").replace("\r\n", "\n");
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Answered };
    ctx.evaluate(|| {
        let actual = run_case(case.first().unwrap()).unwrap();
        assert_eq!(actual, casefile::golden_case(&recorded, "random-70"));

        let mut g = Gdi::new();
        let mut src = Surf::new(2, 4, 4, false, false, default_palette(4));
        for (y, [a, b]) in zip_eq(0..4, [[1, 6], [5, 11], [12, 6], [12, 6]]) {
            src.set(0, y, a);
            src.set(1, y, b);
        }
        let mut dst = Slot::new(Surf::new(12, 5, 4, false, true, default_palette(4)));
        dst.mode = 4;
        g.slots[0] = Some(dst);
        g.slots[1] = Some(Slot::new(src));
        assert!(g.stretch(0, 5, 3, 7, 2, 1, 1, 0, -2, 4, 0xcc0020).unwrap());
        let out = &g.slots[0].as_ref().unwrap().s;
        assert_eq!((5..12).map(|x| out.get(x, 3)).collect::<Vec<_>>(), [11, 10, 11, 10, 9, 0, 9]);
        assert_eq!((5..12).map(|x| out.get(x, 4)).collect::<Vec<_>>(), [0, 0, 12, 12, 12, 12, 12]);
    });
}

fn row() -> Gdi {
    let mut g = Gdi::new();
    let mut s = Surf::new(6, 1, 32, false, true, Vec::new());
    g.slots[0] = Some(Slot::new(s.clone()));
    for i in 0..6 {
        s.set(i, 0, 1 << i);
    }
    g.slots[1] = Some(Slot::new(s));
    g
}

/// #655. Preserve the geometry and ROP of stretch random-142 with
/// colors whose subset ORs all land on populated inverse cells.
#[test]
fn combine_before_palette_lookup() {
    use kikizake::model::{Fitted, ModelContext, gdi::default_palette, gdiinvcmap::{Cell, table}};
    let colors = [0x088088u32, 0x000888, 0x080800, 0x088008, 0x880008];
    let palette = default_palette(8);
    let inverse = table(&palette);
    let index = |rgb: u32| {
        let [b, g, r, _] = rgb.to_le_bytes();
        inverse.get(Cell::of(r >> 3, g >> 3, b >> 3)).unwrap()
    };
    let subsets: Vec<_> = (0..32).map(|mask| {
        let rgb = colors.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0)
            .fold(0, |value, (_, color)| value | color);
        index(rgb)
    }).collect();
    assert_eq!(subsets[7], 0x12);
    assert_eq!(subsets[1] | subsets[2] | subsets[4], 0x16);
    assert_eq!(subsets[31], 0x92);

    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut g = Gdi::new();
        let mut check = |row: [u32; 5], mask, max_d| {
            let mut src = Surf::new(10, 3, 24, false, false, Vec::new());
            for (x, rgb) in zip_eq(5..10, row) {
                src.set(x, 0, rgb);
            }
            g.slots[1] = Some(Slot::new(src));
            for height in [-1, 1] {
                for d in 0..=max_d {
                    let mut dst = Slot::new(Surf::new(3, 4, 8, false, true, palette.clone()));
                    dst.mode = 2;
                    for y in 0..4 {
                        for x in 0..3 {
                            dst.s.set(x, y, d);
                        }
                    }
                    g.slots[0] = Some(dst);
                    assert!(g.stretch(0, 2, 2, 1, 6, 1, 5, 0, 5, height, 0xbbdad4).unwrap());
                    let out = &g.slots[0].as_ref().unwrap().s;
                    for y in 0..4 {
                        for x in 0..3 {
                            let expected = if x == 2 && y >= 2 { d | mask } else { d };
                            assert_eq!(out.get(x, y), expected, "{row:x?} {height} {d} {x} {y}");
                        }
                    }
                }
            }
        };
        check(colors, 0xed, 255);
        for position in 0..5 {
            let row = std::array::from_fn(|i| if i == position { 0x088888 } else { 0 });
            check(row, if position < 3 { 0xed } else { 0xff }, 0);
        }
    });
}

fn edge_count(i: i32, n: i32, m: i32, reflected: bool) -> i32 {
    if !reflected && (n - m).abs() == 1 {
        return i.min(m - 1);
    }
    (1..m).filter(|&edge| edge * 2 * n <= (2 * i + 1) * m).count() as i32
}

/// Every signed nonzero pair of extents through six, every source
/// anchor in [-1,6], both clipping edges, and all three integer modes.
#[test]
fn every_horizontal_span_and_shrink_mode() {
    for w in -6i32..=6 {
        for sw in -6i32..=6 {
            if w == 0 || sw == 0 || sw == w {
                continue;
            }
            for sx in -1..=6 {
                for mode in 1..=3 {
                    let mut g = row();
                    g.slots[0].as_mut().unwrap().mode = mode;
                    let x = if w > 0 { 0 } else { 5 };
                    assert!(g.stretch(0, x, 0, w, 1, 1, sx, 0, sw, 1, 0xcc0020).unwrap());
                    let (n, m) = (w.abs(), sw.abs());
                    let reverse = w * sw < 0;
                    let left = sx.min(sx + sw - sw.signum());
                    let valid: Vec<_> = (left..left + m).filter(|p| (0..6).contains(p)).collect();
                    let mut expected = [0; 6];
                    let mut previous = -1;
                    for i in 0..n {
                        let end = edge_count(i, n, m, reverse);
                        let start = if mode == 3 || n >= m { end } else { previous + 1 };
                        previous = end;
                        if !valid.contains(&(left + end)) {
                            continue;
                        }
                        let mut bits = 0;
                        for (j, &p) in valid.iter().enumerate() {
                            if (left + start..=left + end).contains(&p) {
                                let q = if reverse { valid[valid.len() - 1 - j] } else { p };
                                bits |= 1u32 << q;
                            }
                        }
                        let px = if w > 0 { i } else { 6 - n + i };
                        expected[px as usize] = if mode == 1 && bits.count_ones() > 1 { 0 } else { bits };
                    }
                    for (i, &value) in expected.iter().enumerate() {
                        assert_eq!(g.slots[0].as_ref().unwrap().s.get(i as i32, 0), value,
                            "w {w} sw {sw} sx {sx} mode {mode} at {i}");
                    }
                }
            }
        }
    }
}

#[test]
fn huge_stretch_is_limited_to_visible_pixels() {
    let mut g = row();
    g.slots[0].as_mut().unwrap().mode = 3;
    let anchor = -(i32::MAX / 2);
    assert!(g.stretch(0, anchor, 0, i32::MAX, 1, 1, 0, 0, 6, 1, 0xcc0020).unwrap());
    for x in 0..6 {
        assert_eq!(g.slots[0].as_ref().unwrap().s.get(x, 0), 8);
    }
}

/// HALFTONE's reduction weights (spec/gdi.txt GDI.STRETCH.HALFTONE) written from the clause:
/// output pixel o covers the window [o sn / dn, (o + 1) sn / dn) of the source; pixel i's
/// cumulative coverage inside it, quantized down in units of 1/8192 of a pixel and differenced
/// at the window's edge pixels, is the Bresenham split of exactly 8192 over the window.
fn reference_axis(sn: i32, dn: i32) -> Vec<Vec<(i32, i64)>> {
    use kikizake::model::gdi::HALFTONE_Q;
    if sn <= dn {
        return (0..dn).map(|o| vec![((2 * o + 1) * sn / (2 * dn) - i32::from((2 * o + 1) * sn % (2 * dn) == 0), HALFTONE_Q)]).collect();
    }
    (0..dn).map(|o| {
        // sub-pixels of 1/dn of a source pixel: output o's footprint is [o sn, (o + 1) sn)
        let (lo, hi) = (o * sn, (o + 1) * sn);
        let cover = |i: i32| (hi.min((i + 1) * dn) - lo.max(i * dn)).max(0);
        let cum = |i: i32| i64::from((0..=i).map(cover).sum::<i32>()) * HALFTONE_Q / i64::from(sn);
        let first = lo / dn;
        let last = (hi + dn - 1) / dn;
        let mut ws = Vec::new();
        for i in first..last {
            let w = cum(i) - if i == first { 0 } else { cum(i - 1) };
            if w != 0 {
                ws.push((i, w));
            }
        }
        ws
    }).collect()
}

/// every extent pair 1..=24 x 1..=24: the model's weights are the clause's, each output's
/// shares sum to exactly the quantum, no share is negative and the taps walk the source
/// in order inside it
#[test]
fn halftone_weights_are_the_bresenham_shares() {
    use kikizake::model::gdi::{halftone_axis, HALFTONE_Q};
    for sn in 1..=24i32 {
        for dn in 1..=24i32 {
            let model = halftone_axis(sn, dn);
            let reference = reference_axis(sn, dn);
            assert_eq!(model.len(), usize::try_from(dn).unwrap());
            for (o, (m, r)) in zip_eq(model.iter(), reference.iter()).enumerate() {
                if sn > dn {
                    assert_eq!(m, r, "sn {sn} dn {dn} output {o}");
                    assert_eq!(m.iter().map(|&(_, w)| w).sum::<i64>(), HALFTONE_Q, "sn {sn} dn {dn} output {o}");
                    assert!(m.iter().all(|&(i, w)| w > 0 && (0..sn).contains(&i)), "sn {sn} dn {dn} output {o}");
                    assert!(m.windows(2).all(|p| p[0].0 <= p[1].0), "sn {sn} dn {dn} output {o}");
                } else {
                    assert_eq!(m.len(), 1, "sn {sn} dn {dn} output {o}");
                    let (i, w) = m[0];
                    assert_eq!(w, HALFTONE_Q, "sn {sn} dn {dn} output {o}");
                    assert!((0..sn).contains(&i), "sn {sn} dn {dn} output {o}");
                    assert_eq!(m, r, "sn {sn} dn {dn} output {o}");
                }
            }
        }
    }
}

/// every reduction of a uniform row reproduces the value exactly: the shares' sum is the whole
/// quantum and the corrections cancel, so nothing is gained or lost
#[test]
fn halftone_uniform_input_is_exact() {
    for sn in 2..=12i32 {
        for dn in 1..sn {
            for v in [0u32, 1, 127, 128, 254, 255] {
                let mut g = Gdi::new();
                let mut s = Surf::new(sn, sn, 32, false, true, Vec::new());
                for y in 0..sn {
                    for x in 0..sn {
                        s.set(x, y, v * 0x010101);
                    }
                }
                g.slots[1] = Some(Slot::new(s));
                g.slots[0] = Some(Slot::new(Surf::new(dn, dn, 32, false, true, Vec::new())));
                g.slots[0].as_mut().unwrap().mode = 4;
                assert!(g.stretch(0, 0, 0, dn, dn, 1, 0, 0, sn, sn, 0xcc0020).unwrap(), "sn {sn} dn {dn}");
                for y in 0..dn {
                    for x in 0..dn {
                        assert_eq!(g.slots[0].as_ref().unwrap().s.get(x, y), v * 0x010101, "sn {sn} dn {dn} v {v} at {x},{y}");
                    }
                }
            }
        }
    }
}

/// every enlargement of the mixed engine: the kernel FIR's shares sum to exactly the quantum
/// in every destination row, the taps stay inside the source and never go negative
#[test]
fn halftone_enlarge_shares_sum_to_the_quantum() {
    use kikizake::model::gdi::{halftone_enlarge_axis, HALFTONE_Q};
    for sn in 1..=12i32 {
        for dn in (sn + 1)..=24i32 {
            let rows = halftone_enlarge_axis(sn, dn);
            assert_eq!(rows.len(), usize::try_from(dn).unwrap());
            for (o, row) in rows.iter().enumerate() {
                assert_eq!(row.iter().map(|&(_, w)| w).sum::<i64>(), HALFTONE_Q, "sn {sn} dn {dn} output {o}");
                assert!(row.iter().all(|&(i, w)| w >= 0 && (0..sn).contains(&i)), "sn {sn} dn {dn} output {o}");
                assert!(row.windows(2).all(|p| p[0].0 <= p[1].0), "sn {sn} dn {dn} output {o}");
            }
        }
    }
}

fn doubled(src: Surf, w: i32, h: i32) -> Surf {
    scaled(src, w, h, 2, 2)
}

fn scaled(src: Surf, w: i32, h: i32, ax: i32, ay: i32) -> Surf {
    let (dw, dh) = (ax * src.w, ay * src.h);
    stretch_to(src, w, h, dw, dh)
}

fn stretch_to(src: Surf, w: i32, h: i32, dw: i32, dh: i32) -> Surf {
    stretch_to_depth(src, w, h, dw, dh, 32)
}

fn stretch_to_depth(src: Surf, w: i32, h: i32, dw: i32, dh: i32, depth: u32) -> Surf {
    let mut g = Gdi::new();
    let mut dst = Slot::new(Surf::new(w, h, depth, false, true, Vec::new()));
    dst.mode = 4;
    let (sw, sh) = (src.w, src.h);
    g.slots[0] = Some(dst);
    g.slots[1] = Some(Slot::new(src));
    assert!(g.stretch(0, 0, 0, dw, dh, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
    g.slots[0].take().unwrap().s
}

/// Windows x86 (#655): the shrinking axis takes the last centre at or
/// before the far edge. Count those centres independently of the sampler.
#[test]
fn large_mixed_point_positions() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let color = |x: i32, y: i32| {
            let i = (x * 13 + y * 37 + x * y * 3).unsigned_abs() % 113;
            0x100000 | ((i * 73 % 256) << 8) | (i * 37 % 128 + 64)
        };
        for (n, m, u) in [(49, 36, 96), (52, 39, 85), (61, 48, 97), (70, 66, 121)] {
            let reduced: Vec<_> = (0..m).map(|i| {
                (0..n).rfind(|j| (2 * j + 1) * m <= 2 * (i + 1) * n).unwrap()
            }).collect();
            let expanded: Vec<_> = (0..u).map(|i| {
                (0..48).find(|j| 2 * (j + 1) * u >= (2 * i + 1) * 48).unwrap()
            }).collect();
            for vertical in [false, true] {
                let axes = |x, y| if vertical { (y, x) } else { (x, y) };
                let (sw, sh) = axes(n, 48);
                let (dw, dh) = axes(m, u);
                let mut src = Surf::new(sw, sh, 32, false, true, Vec::new());
                for y in 0..sh {
                    for x in 0..sw {
                        src.set(x, y, color(x, y));
                    }
                }
                let dst = stretch_to(src, dw, dh, dw, dh);
                for (j, &b) in expanded.iter().enumerate() {
                    for (i, &a) in reduced.iter().enumerate() {
                        let (x, y) = axes(i32::try_from(i).unwrap(), i32::try_from(j).unwrap());
                        let (sx, sy) = axes(a, b);
                        assert_eq!(dst.get(x, y), color(sx, sy), "{sw}x{sh} at {x},{y}");
                    }
                }
            }
        }
    });
}

#[test]
fn large_mixed_productive_rows() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (w, h) in [(49, 48), (48, 49)] {
            for count in 293..=298 {
                for shift in 0..=3 {
                    let mut g = Gdi::new();
                    let mut src = Surf::new(w, h, 32, false, true, Vec::new());
                    for y in 0..h {
                        for x in 0..w {
                            let i = (y * w + x - shift).max(0).unsigned_abs() % count;
                            src.set(x, y, ((16 + i / 256) << 16) | ((i * 73 % 256) << 8) | (i * 37 % 128 + 64));
                        }
                    }
                    g.slots[1] = Some(Slot::new(src));
                    for (dw, dh) in [(2 * w, 36), (36, 2 * h)] {
                        let mut dst = Slot::new(Surf::new(dw, dh, 32, false, true, Vec::new()));
                        dst.mode = 4;
                        g.slots[0] = Some(dst);
                        let result = g.stretch(0, 0, 0, dw, dh, 1, 0, 0, w, h, 0xcc0020);
                        assert!(result.unwrap());
                        let dst = &g.slots[0].as_ref().unwrap().s;
                        let mut new_color = false;
                        for y in 0..dh {
                            for x in 0..dw {
                                let c = dst.get(x, y);
                                let i = ((c >> 8) * 249 % 256) + ((c >> 16) & 1) * 256;
                                let rgb = ((16 + i / 256) << 16) | ((i * 73 % 256) << 8) | (i * 37 % 128 + 64);
                                new_color |= i >= count || rgb != c;
                            }
                        }
                        assert_eq!(new_color, count > 294 && (w == 48 || shift > 0));
                    }
                }
            }
        }
    });
}

#[test]
fn large_mixed_shrink_threshold() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        // First point result on alternating rows, including exact half ties.
        for (n, first) in [(125, 83), (128, 86), (375, 250), (577, 385), (1154, 771), (2305, 1540)] {
            let w = 2304 / n + 1;
            let mut src = Surf::new(w, n, 32, false, true, Vec::new());
            for y in 0..n {
                for x in 0..w {
                    src.set(x, y, if y % 2 == 0 { 0x100040 } else { 0x104965 });
                }
            }
            let mut g = Gdi::new();
            g.slots[1] = Some(Slot::new(src));
            for m in [first - 1, first] {
                let mut dst = Slot::new(Surf::new(2 * w, m, 32, false, true, Vec::new()));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                let result = g.stretch(0, 0, 0, 2 * w, m, 1, 0, 0, w, n, 0xcc0020);
                assert!(result.unwrap());
                let dst = &g.slots[0].as_ref().unwrap().s;
                let from_source = (0..m).all(|y| matches!(dst.get(0, y), 0x100040 | 0x104965));
                assert_eq!(from_source, m == first, "{n} to {m}");
            }
        }
    });
}

#[test]
fn large_mixed_checkerboard_limit() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let color = |x, y| if (x + y) % 2 == 0 { 0x204080 } else { 0xf0d010 };
        for (w, h, dw, dh) in [(128, 128, 127, 130), (145, 113, 144, 114)] {
            let mut src = Surf::new(w, h, 32, false, true, Vec::new());
            for y in 0..h {
                for x in 0..w {
                    src.set(x, y, color(x, y));
                }
            }
            let dst = stretch_to(src, dw, dh, dw, dh);
            for y in 0..dh {
                for x in 0..dw {
                    let expected = if w == 128 {
                        let sx = (0..w).rfind(|i| (2 * i + 1) * dw <= 2 * (x + 1) * w).unwrap();
                        let sy = (0..h).find(|i| 2 * (i + 1) * dh >= (2 * y + 1) * h).unwrap();
                        color(sx, sy)
                    } else {
                        0x888848
                    };
                    assert_eq!(dst.get(x, y), expected, "{w} at {x},{y}");
                }
            }
        }
    });
}

/// A single crossing on a uniform field changes only the brighter diagonal.
/// Windows x86, #655, pattern 18 of the 4x4 sweep.
#[test]
fn large_mixed_isolated_crossing() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut src = Surf::new(129, 129, 32, false, true, Vec::new());
        for y in 0..129 {
            for x in 0..129 {
                let bright = matches!((x, y), (19, 10) | (18, 11));
                src.set(x, y, if bright { 0xe53417 } else { 0x1934e7 });
            }
        }
        let dst = stretch_to(src, 128, 131, 128, 131);
        for y in 0..131 {
            for x in 0..128 {
                let bright = matches!((x, y), (19, 10) | (18, 11));
                assert_eq!(dst.get(x, y), if bright { 0xb2344b } else { 0x1934e7 });
            }
        }
    });
}

/// Windows x86, #655. Sum the RGB words, then weight each by its
/// one-based position to distinguish rearrangements of the same colors.
#[test]
fn large_mixed_filter_precision() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (w, h, dw, dh, checker, sum, weighted) in [
            (64, 48, 48, 64, false, 0x5f55e11ea_u64, 0x239516a47cff_u64),
            (48, 64, 33, 109, false, 0x6f8b36146, 0x30e8b7c8d57d),
            (128, 128, 64, 255, false, 0x1fb0b5a975, 0x3f266dab09514),
            (128, 128, 85, 193, true, 0x21ef331c14, 0x43f5baab4b4dc),
            (113, 145, 112, 146, true, 0x221100f700, 0x4401017510b80),
        ] {
            for (input_depth, output_depth) in [(24, 24), (24, 32), (32, 24), (32, 32)] {
                let mut src = Surf::new(w, h, input_depth, false, true, Vec::new());
                let mut seed = 17u32;
                for y in 0..h {
                    for x in 0..w {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let rgb = if checker {
                            if (x + y) % 2 == 0 { 0xf0d010 } else { 0x204080 }
                        } else {
                            seed >> 8
                        };
                        src.set(x, y, rgb);
                    }
                }
                let dst = stretch_to_depth(src, dw, dh, dw, dh, output_depth);
                let mut totals = (0u64, 0u64);
                for y in 0..dh {
                    for x in 0..dw {
                        let c = u64::from(dst.get(x, y));
                        totals.0 += c;
                        totals.1 += c * u64::try_from(y * dw + x + 1).unwrap();
                    }
                }
                assert_eq!(totals, (sum, weighted), "{w}x{h} to {dw}x{dh}");
            }
        }
    });
}

/// Alternating colors plus a one-row strip of distinct colors. At 20
/// sampled colors the transfer filters, at 21 it also loses the correction.
#[test]
fn large_mixed_twenty_colors() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (row, extra, sum, weighted) in [
            (0, 17, 0x26f78542ea_u64, 0x59225ee3bfa4b_u64),
            (0, 18, 0x26f9736ccd, 0x592275ce51d8b),
            (0, 19, 0x258eb660b3, 0x55f067858f89d),
            (1, 19, 0x26f6c24884, 0x5922302a332c3),
            (6, 19, 0x258f2151df, 0x55eed6c03e2b0),
        ] {
            for (input_depth, output_depth) in [(24, 24), (24, 32), (32, 24), (32, 32)] {
                let mut src = Surf::new(129, 128, input_depth, false, true, Vec::new());
                for y in 0..128 {
                    for x in 0i32..129 {
                        let rgb = if y == row && x < extra {
                            0x308001 + x.unsigned_abs()
                        } else if (x + y) % 2 == 0 { 0x204080 } else { 0xf0d010 };
                        src.set(x, y, rgb);
                    }
                }
                let dst = stretch_to_depth(src, 97, 193, 97, 193, output_depth);
                let mut totals = (0u64, 0u64);
                for y in 0..193 {
                    for x in 0..97 {
                        let c = u64::from(dst.get(x, y));
                        totals.0 += c;
                        totals.1 += c * u64::try_from(y * 97 + x + 1).unwrap();
                    }
                }
                assert_eq!(totals, (sum, weighted), "row {row}, extra {extra}");
            }
        }
    });
}

/// Nineteen productive rows suffice for the row budget at width 128,
/// but mixed transfers still require a twentieth distinct color.
#[test]
fn large_mixed_green_rows() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (period, expected) in [(19, 0x1ebe0200u64), (20, 0x1e7d2c00)] {
            for (input_depth, output_depth) in [(24, 24), (24, 32), (32, 24), (32, 32)] {
                let mut src = Surf::new(128, 128, input_depth, false, true, Vec::new());
                for y in 0i32..128 {
                    let green = 255 * (y % period) / (period - 1);
                    for x in 0..128 {
                        src.set(x, y, green.unsigned_abs() << 8);
                    }
                }
                let dst = stretch_to_depth(src, 86, 191, 86, 191, output_depth);
                let mut sum = 0u64;
                for y in 0..191 {
                    for x in 0..86 {
                        sum += u64::from(dst.get(x, y));
                    }
                }
                assert_eq!(sum, expected);
            }
        }
    });
}

/// Windows x86, 64x48 to 48x63. The input is quantized before stretching.
#[test]
fn large_mixed_word_formats() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let sums = [
            [0x10e8d0c22c_u64, 0x21d199e7ec, 0x21d4cd78b06b],
            [0x10ea39b5ec, 0x21d47c6a4c, 0x21d5218f9d6b],
            [0x113bd53863, 0x2277a8b3a3, 0x227ab8736958],
        ];
        let formats = [(16, false, 0), (16, true, 1), (24, false, 2), (32, false, 2)];
        for (sb, s565, row) in formats {
            for (db, d565, col) in formats {
                let mut src = Surf::new(64, 48, sb, s565, true, Vec::new());
                let mut seed = 17u32;
                for y in 0..48 {
                    for x in 0..64 {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let [_, b, g, r] = seed.to_le_bytes().map(u32::from);
                        let pixel = match (sb, s565) {
                            (16, true) => ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3),
                            (16, false) => ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3),
                            _ => seed >> 8,
                        };
                        src.set(x, y, pixel);
                    }
                }
                let mut dst = Slot::new(Surf::new(48, 63, db, d565, true, Vec::new()));
                dst.mode = 4;
                let mut g = Gdi::new();
                g.slots[0] = Some(dst);
                g.slots[1] = Some(Slot::new(src));
                assert!(g.stretch(0, 0, 0, 48, 63, 1, 0, 0, 64, 48, 0xcc0020).unwrap());
                let out = g.slots[0].take().unwrap().s;
                let mut weighted = 0u64;
                for y in 0..63 {
                    for x in 0..48 {
                        weighted += u64::from(out.get(x, y)) * u64::try_from(y * 48 + x + 1).unwrap();
                    }
                }
                assert_eq!(weighted, sums[row][col], "{sb}/{s565} to {db}/{d565}");
            }
        }
    });
}

/// Windows x86 (#655). Compare gray conversion before filtering and
/// distinguish point sampling from filtering on both sides of 16384.
#[test]
fn large_mixed_mono() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        enum Pattern { Gray, Color, Solid, Noise, Checker, Ramp }
        for (w, h, dw, dh, pattern, expected) in [
            (64, 37, 32, 74, Pattern::Gray, 1402448u64),
            (37, 64, 74, 32, Pattern::Gray, 1419808),
            (128, 48, 64, 96, Pattern::Color, 9016416),
            (48, 128, 96, 64, Pattern::Color, 9026400),
            (128, 128, 64, 256, Pattern::Solid, 13725568),
            (128, 128, 256, 64, Pattern::Solid, 14008192),
            (130, 128, 65, 256, Pattern::Noise, 60589173),
            (128, 130, 256, 65, Pattern::Noise, 59413742),
            (64, 257, 32, 514, Pattern::Checker, 67638288),
            (257, 64, 514, 32, Pattern::Checker, 68435568),
            (64, 37, 48, 74, Pattern::Checker, 3126672),
            (130, 128, 97, 256, Pattern::Checker, 155430624),
            (128, 128, 42, 256, Pattern::Noise, 24440073),
            (128, 48, 87, 96, Pattern::Noise, 15192252),
            (48, 128, 49, 127, Pattern::Noise, 8402997),
            (128, 128, 96, 256, Pattern::Ramp, 134713280),
            (128, 130, 256, 87, Pattern::Ramp, 112020160),
            (128, 130, 256, 88, Pattern::Ramp, 110289424),
        ] {
            for bits in [24, 32] {
                let mut src = Surf::new(w, h, bits, false, true, Vec::new());
                let mut seed = 81u32;
                for y in 0..h {
                    for x in 0..w {
                        let u = if dw > w { y } else { x };
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let c = match pattern {
                            Pattern::Gray => if u % 2 == 0 { 0xfcfcfc } else { 0 },
                            Pattern::Color => if u % 2 == 0 { 0xded8eb } else { 0x5b2031 },
                            Pattern::Solid => 0x5b2031,
                            Pattern::Noise => seed >> 8,
                            Pattern::Ramp => ((17 * u + 3).unsigned_abs() % 20) * 252 / 19 * 65793,
                            Pattern::Checker => (x + y).unsigned_abs() % 2 * 0xffffff,
                        };
                        src.set(x, y, c);
                    }
                }
                let mut g = Gdi::new();
                let mut dst = Slot::new(Surf::new(dw, dh, 1, false, true, vec![0, 0xffffff]));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                g.slots[1] = Some(Slot::new(src));
                assert!(g.stretch(0, 0, 0, dw, dh, 1, 0, 0, w, h, 0xcc0020).unwrap());
                let dst = g.slots[0].take().unwrap().s;
                let mut weighted = 0u64;
                for y in 0..dh {
                    for x in 0..dw {
                        weighted += u64::from(dst.get(x, y)) * u64::try_from(y * dw + x + 1).unwrap();
                    }
                }
                assert_eq!(weighted, expected, "{bits} bits, {w}x{h} to {dw}x{dh}");
            }
        }
    });
}

/// Windows x86 (#655). Moving the destination by one screen period
/// preserves every index. Swapping the two colors complements each bit.
#[test]
fn large_mixed_mono_origin() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut src = Surf::new(64, 37, 24, false, true, Vec::new());
        let mut seed = 81u32;
        for y in 0..37 {
            for x in 0..64 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                src.set(x, y, seed >> 8);
            }
        }
        let mut reference = Vec::new();
        for (ox, oy, brush, expected) in [
            (0, 0, (0, 0), 1204985u64),
            (7, 13, (0, 0), 1202920),
            (16, 16, (0, 0), 1204985),
            (19, 35, (0, 0), 1199419),
            (7, 13, (7, 13), 1204985),
            (7, 13, (-7, 13), 1230229),
            (7, 13, (17, -3), 1232591),
        ] {
            let mut normal = Vec::new();
            for reversed in [false, true] {
                let pal = if reversed { vec![0xffffff, 0] } else { vec![0, 0xffffff] };
                let mut dst = Slot::new(Surf::new(52, 110, 1, false, true, pal));
                dst.mode = 4;
                dst.org = brush;
                let mut g = Gdi::new();
                g.slots[0] = Some(dst);
                g.slots[1] = Some(Slot::new(src.clone()));
                assert!(g.stretch(0, ox, oy, 32, 74, 1, 0, 0, 64, 37, 0xcc0020).unwrap());
                let dst = g.slots[0].take().unwrap().s;
                let mut weighted = 0u64;
                for y in 0..74 {
                    for x in 0..32 {
                        let bit = dst.get(x + ox, y + oy);
                        if reversed {
                            assert_eq!(Some(&(bit ^ 1)), normal.get(usize::try_from(y * 32 + x).unwrap()));
                        } else {
                            normal.push(bit);
                            weighted += u64::from(bit) * u64::try_from(y * 32 + x + 1).unwrap();
                        }
                    }
                }
                if !reversed {
                    assert_eq!(weighted, expected);
                }
            }
            if ox == 0 {
                reference = normal;
            } else if ox == 16 || brush == (ox, oy) {
                assert_eq!(normal, reference);
            }
        }
    });
}

/// Windows x86 (#655). Compare palette indices, including reversed gray ramps.
#[test]
fn large_mixed_indexed_output() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let rgb = |i: u32| ((i * 73 + 11) % 256) << 16 | ((i * 29 + 62) % 256) << 8 | (i * 137 + 51) % 256;
        for (w, h, dw, dh, pattern, four, eight) in [
            (49, 48, 36, 96, 1, 28200930u64, 477113394u64),
            (48, 64, 96, 32, 0, 29382365, 590850674),
            (129, 128, 96, 256, 19, 2724623325, 41013302519),
            (129, 128, 96, 256, 20, 2444652654, 40250280221),
        ] {
            let mut src = Surf::new(w, h, 32, false, true, Vec::new());
            let mut seed = 17u32;
            for y in 0..h {
                for x in 0..w {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let index = match pattern {
                        0 => seed >> 24,
                        1 => (x + y).unsigned_abs() % 2,
                        period => (x + 3 * y).unsigned_abs() % period,
                    };
                    src.set(x, y, rgb(index));
                }
            }
            for (bits, expected) in [(4, four), (8, eight)] {
                let last = (1u32 << bits) - 1;
                let pal = (0..=last).map(|i| match pattern {
                    0 => i * (255 / last) * 65793,
                    19 => (last - i) * (255 / last) * 65793,
                    _ => rgb(i),
                }).collect();
                let mut g = Gdi::new();
                let mut dst = Slot::new(Surf::new(dw, dh, bits, false, true, pal));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                g.slots[1] = Some(Slot::new(src.clone()));
                assert!(g.stretch(0, 0, 0, dw, dh, 1, 0, 0, w, h, 0xcc0020).unwrap());
                let dst = g.slots[0].take().unwrap().s;
                let mut weighted = 0u64;
                for y in 0..dh {
                    for x in 0..dw {
                        weighted += u64::from(dst.get(x, y)) * u64::try_from(y * dw + x + 1).unwrap();
                    }
                }
                assert_eq!(weighted, expected, "{bits} bits, {w}x{h}, pattern {pattern}");
            }
        }
    });
}

/// Windows x86, #655. The 1- and 4-bit checker passes through correction
/// even below 16384 pixels. The 8-bit input follows the expanded RGB image.
#[test]
fn large_mixed_indexed_input() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (w, h, dw, dh, pattern, totals) in [
            (49, 48, 36, 96, 1, [0x1132d961ea00u64, 0x1132d961ea00, 0x1108f34fb020]),
            (64, 48, 32, 96, 0, [0xf650aaca107, 0x1fc4d305841a, 0x2412914d9923]),
            (128, 128, 96, 256, 0, [0x3234b8351cee6, 0x7cb11f84bf880, 0x8f443afd8c638]),
            (129, 128, 96, 256, 19, [0x3182ddaf19cc0, 0x7837872d3a6fc, 0x8293dec3d0dbc]),
            (129, 128, 96, 256, 20, [0x3657b7e868000, 0x7f306e2cea2c0, 0x844ea5e00e54a]),
        ] {
            let [mono, four, eight] = totals;
            for (bits, expected) in [(1, mono), (4, four), (8, eight)] {
                let mask = (1u32 << bits) - 1;
                let pal = (0..=mask).map(|i| {
                    ((i * 73 + 11) % 256) << 16 | ((i * 29 + 62) % 256) << 8 | (i * 137 + 51) % 256
                }).collect();
                let mut src = Surf::new(w, h, bits, false, true, pal);
                let mut seed = 17u32;
                for y in 0..h {
                    for x in 0..w {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let index = match pattern {
                            0 => seed >> 24,
                            1 => (x + y).unsigned_abs() % 2,
                            period => (x + 3 * y).unsigned_abs() % period,
                        };
                        src.set(x, y, index & mask);
                    }
                }
                let dst = stretch_to(src, dw, dh, dw, dh);
                let mut weighted = 0u64;
                for y in 0..dh {
                    for x in 0..dw {
                        weighted += u64::from(dst.get(x, y)) * u64::try_from(y * dw + x + 1).unwrap();
                    }
                }
                assert_eq!(weighted, expected, "{bits} bits, {w}x{h}, pattern {pattern}");
            }
        }
    });
}

/// Windows x86, halfrows and halfposition: number of productive rows,
/// order of the overflow, and the special RGB key for red equal to blue.
#[test]
fn large_double_branch() {
    for (rows, packed, y, extra, blue) in [
        (36, 0, 0, 0, 0), (37, 0, 0, 0, 64), (36, 0, 47, 1, 64), (36, 0, 35, 1, 0),
        (0, 144, 13, 1, 64), (0, 144, 14, 1, 0), (0, 143, 14, 2, 64), (0, 143, 15, 2, 0),
        (0, 144, 14, 2, 0), (0, 143, 14, 1, 0),
    ] {
        let mut s = Surf::new(64, 48, 32, false, true, Vec::new());
        s.set(1, 0, 255);
        s.set(0, 1, 0xff00);
        s.set(1, 1, 0xff0000);
        for j in 2i32..rows {
            s.set(2, j, 0x400001 + j.unsigned_abs() * 4);
        }
        for j in 0i32..packed {
            let i = j + if j >= 62 { 4 } else { 2 };
            s.set(i % 64, i / 64, 0x300001 + j.unsigned_abs() * 4);
        }
        for j in 0i32..extra {
            s.set(8 + j, y, 0x500001 + j.unsigned_abs() * 4);
        }
        assert_eq!(doubled(s, 3, 3).get(1, 0), blue, "{rows} {packed} {y} {extra}");
    }
    for (color, blue) in [(0x010000, 64), (0x010001, 0), (0x020002, 0), (0x030303, 0), (0x040404, 64)] {
        let mut s = Surf::new(64, 48, 32, false, true, Vec::new());
        for i in 2i32..148 {
            s.set(i % 64, i / 64, 0x10000 + i.unsigned_abs());
        }
        s.set(1, 0, 255);
        s.set(0, 1, 0xff00);
        s.set(1, 1, 0xff0000);
        s.set(20, 2, color);
        assert_eq!(doubled(s, 3, 3).get(1, 0), blue, "{color:x}");
    }
}

/// First random image of the x86 sweep. Include both outer rows and columns.
#[test]
fn large_double_pixels() {
    let mut state = 123u32;
    let mut s = Surf::new(64, 48, 32, false, true, Vec::new());
    for y in 0..48 {
        for x in 0..64 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.set(x, y, state >> 8);
        }
    }
    let dst = doubled(s, 128, 96);
    for (i, pixel) in [
        (0, 0x40b1ff), (1, 0x5198f1), (2, 0x7466d5), (3, 0x647a95),
        (126, 0x790218), (127, 0xa10205), (128, 0x4b95e1), (129, 0x5383cf),
        (5000, 0x93d4ae), (6144, 0x440eaa), (6879, 0xbe5c5a), (12033, 0x283b13),
        (12160, 0x111f0b), (12287, 0xc5fccb),
    ] {
        assert_eq!(dst.get(i % 128, i / 128), pixel, "index {i}");
    }
}

/// First height over 2304 pixels vs. one more row, same color sequence.
#[test]
fn large_double_minimum_height() {
    for (width, height, count, blue) in [
        (49, 48, 500, 0), (49, 49, 147, 0), (49, 49, 148, 64),
        (64, 37, 296, 0), (64, 37, 297, 64), (64, 38, 148, 0), (64, 38, 149, 64),
    ] {
        let mut s = Surf::new(width, height, 32, false, true, Vec::new());
        for i in 2i32..count {
            s.set(i % width, i / width, 0x304001 + 4 * i.unsigned_abs());
        }
        s.set(1, 0, 255);
        s.set(0, 1, 0xff00);
        s.set(1, 1, 0xff0000);
        assert_eq!(doubled(s, 3, 3).get(1, 0), blue, "{width} {height} {count}");
    }
}

/// The 20th key at each of the 451 row positions of the x86 sweep.
#[test]
fn large_double_sixth_row() {
    for (width, height) in [(64, 257), (128, 129), (256, 65)] {
        for row in 0..height {
            for count in [19i32, 20] {
                let mut s = Surf::new(width, height, 32, false, true, Vec::new());
                s.set(1, 0, 255);
                s.set(0, 1, 0xff00);
                s.set(1, 1, 0xff0000);
                for i in 2..count {
                    s.set(i, row, 0x304001 + 4 * i.unsigned_abs());
                }
                let blue = if count == 20 && row % 6 == 0 { 64 } else { 0 };
                assert_eq!(doubled(s, 3, 3).get(1, 0), blue, "{width} {row} {count}");
            }
        }
    }
}

/// Windows x86: the first few phases distinguish a single rounding per
/// axis from two consecutive rounded 2x passes. With a factor of 6..8,
/// the corner and diagonal pixels also check edge extension and pass order.
#[test]
fn large_integer_pixels() {
    for (ax, ay, pixels) in [
        (2, 4, [0x41b0ff, 0x5297f1, 0x7366d4, 0x637a94, 0x21d331, 0x43aaf8, 0x6861b6, 0x5e6267, 0x815c34, 0xc6facb]),
        (3, 5, [0x41b0ff, 0x45aafb, 0x5a8be9, 0x6b72da, 0x785ebb, 0x41aefb, 0x5985dd, 0x636bbf, 0x5c5679, 0xc6facb]),
        (4, 2, [0x40b1ff, 0x44abfc, 0x4d9ef5, 0x5a8cea, 0x6b73dc, 0x4b95e1, 0x5a5690, 0x54685b, 0x53c379, 0xc5fccb]),
        (4, 4, [0x41b0ff, 0x45aafb, 0x4e9df4, 0x5a8be9, 0x6b72db, 0x43aaf8, 0x508ddc, 0x5671b3, 0x4e5774, 0xc6facb]),
        (5, 3, [0x41b0ff, 0x43adfd, 0x47a7fa, 0x4e9df4, 0x5c88e7, 0x42acf8, 0x5181ca, 0x5862a2, 0x50505c, 0xc6facb]),
        (5, 5, [0x41b0ff, 0x43adfd, 0x47a7f9, 0x4e9df4, 0x5c88e7, 0x41aefb, 0x499fee, 0x508ddc, 0x566dac, 0xc6facb]),
        (2, 6, [0x3fb4ff, 0x519af2, 0x7467d9, 0x657a99, 0x22d333, 0x40b2fd, 0x7166d0, 0x627187, 0x4aa134, 0xc4ffc9]),
        (3, 7, [0x3fb4ff, 0x44adfb, 0x5692ee, 0x6f6fdd, 0x7761c1, 0x3fb3fe, 0x568fe9, 0x6b6ccf, 0x6b5da1, 0xc4ffc9]),
        (5, 8, [0x3fb4ff, 0x40b2fe, 0x45acfb, 0x4f9df4, 0x5b8beb, 0x3fb3fe, 0x46a9f8, 0x5098ec, 0x5982d8, 0xc4ffc9]),
        (6, 2, [0x3fb4ff, 0x40b3fe, 0x43affc, 0x49a6f8, 0x5299f2, 0x4b95e1, 0x6057a0, 0x63616b, 0x5fb25e, 0xc4ffc9]),
        (7, 4, [0x3fb4ff, 0x40b3ff, 0x41b0fd, 0x45acfb, 0x4ca2f6, 0x41b0fb, 0x489de9, 0x5282cc, 0x5862a2, 0xc4ffc9]),
        (8, 5, [0x3fb4ff, 0x3fb3ff, 0x41b1fe, 0x43aefc, 0x48a8f9, 0x40b1fc, 0x44a8f5, 0x4b94e1, 0x537dc5, 0xc4ffc9]),
        (8, 8, [0x3fb4ff, 0x3fb3ff, 0x41b1fe, 0x43aefc, 0x48a8f9, 0x3fb3fe, 0x42aefb, 0x45a7f5, 0x4b9be9, 0xc4ffc9]),
    ] {
        let mut state = 123u32;
        let mut src = Surf::new(64, 48, 32, false, true, Vec::new());
        for y in 0..48 {
            for x in 0..64 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                src.set(x, y, state >> 8);
            }
        }
        let (w, h) = (64 * ax, 48 * ay);
        let dst = scaled(src, w, h, ax, ay);
        for (index, pixel) in pixels.into_iter().enumerate() {
            let i = [0, 1, 2, 3, 4, w, w * 2 + 2, w * 3 + 3, w * 4 + 4, w * h - 1][index];
            assert_eq!(dst.get(i % w, i / w), pixel, "{ax}x{ay} index {i}");
        }
    }
}

/// Windows x86, 64x48 BGRX with a blue stripe on a two-channel ramp.
/// The 8x phases at offsets 5 and 18 distinguish cumulative rounding.
#[test]
fn large_integer_stripe() {
    for (n, response) in [
        (6, &[0, 3, 13, 35, 67, 106, 149, 184, 208, 208, 184, 149, 106, 67, 35, 13, 3, 0][..]),
        (7, &[0, 2, 9, 20, 45, 75, 109, 146, 178, 201, 215, 201, 178, 146, 109, 75, 45, 20, 9, 2, 0]),
        (8, &[0, 2, 6, 15, 31, 54, 81, 111, 144, 172, 194, 209, 209, 194, 172, 144, 111, 81, 55, 31, 15, 6, 2, 0]),
    ] {
        for horizontal in [true, false] {
            let mut src = Surf::new(64, 48, 32, false, true, Vec::new());
            for y in 0..48 {
                for x in 0..64 {
                    let index = if horizontal { x } else { y };
                    let blue = if index == 4 { 255 } else { 0 };
                    src.set(x, y, (x + 64 * y).unsigned_abs() << 8 | blue);
                }
            }
            let dst = if horizontal { scaled(src, 7 * n, 17, n, 2) } else { scaled(src, 17, 7 * n, 2, n) };
            for (i, &expected) in zip_eq(3 * n..6 * n, response) {
                let pixel = if horizontal { dst.get(i, 16) } else { dst.get(16, i) };
                assert_eq!(pixel & 255, expected, "{n} {horizontal} {i}");
            }
        }
    }
}

/// Windows x86, 64x48. Odd extents exercise exact half-way boundaries
/// both with the three-tap filter and with five-color replication.
#[test]
fn large_fractional_pixels() {
    for (pattern, w, h, pixels) in [
        (false, 65, 49, [0x4e92e2, 0x473e7d, 0xa21f6f, 0x30464d, 0x463a31, 0xcae2cb]),
        (false, 127, 95, [0x40b1ff, 0x3e4570, 0xbb0f74, 0x30464d, 0x463a31, 0xc5fccb]),
        (false, 129, 97, [0x40b1ff, 0x5d5d6b, 0x9d0f82, 0x3a523f, 0x4d3219, 0xc5fccb]),
        (false, 161, 143, [0x41b0ff, 0x5d5c6c, 0x9d0f82, 0x3a523f, 0x4d3219, 0xc6facb]),
        (false, 319, 239, [0x41b0ff, 0x64616b, 0x960f85, 0x3e553c, 0x4b4126, 0xc6facb]),
        (true, 65, 49, [0x000000, 0x300111, 0x600222, 0x900333, 0xc00444, 0x300111]),
        (true, 127, 95, [0x000000, 0x300111, 0x600222, 0x900333, 0xc00444, 0x300111]),
        (true, 129, 97, [0x000000, 0x300111, 0x600222, 0x900333, 0xc00444, 0x300111]),
        (true, 161, 143, [0x000000, 0x300111, 0x600222, 0x900333, 0xc00444, 0x300111]),
        (true, 319, 239, [0x000000, 0x300111, 0x600222, 0x900333, 0xc00444, 0x300111]),
        (false, 64, 49, [0x40b5fe, 0xf3ce4d, 0x7c0f95, 0x723006, 0x88b6ce, 0xbcfec1]),
        (false, 64, 96, [0x40b6ff, 0xf3cf4d, 0x3e0db7, 0xaa4703, 0x79bfe7, 0xbcffc1]),
        (false, 65, 48, [0x3eb1ff, 0x80726a, 0x1f11b2, 0x7c9a33, 0xb6707c, 0xccf8d2]),
        (false, 127, 241, [0x3fb4ff, 0x7e7766, 0x7f0f8f, 0x4e5b32, 0x704224, 0xc4ffc9]),
        (false, 128, 48, [0x3eb1ff, 0xbfab63, 0x1f11b2, 0xb96819, 0xd65440, 0xccf8d2]),
        (false, 321, 49, [0x3fb4ff, 0x7e7766, 0x800f8f, 0x4e5a32, 0x5d4822, 0xc4fec9]),
        (false, 355, 241, [0x3fb4ff, 0x7e7766, 0x7f0f8f, 0x4e5b32, 0x5d4822, 0xc4ffc9]),
        (true, 65, 48, [0x000000, 0x300111, 0x300111, 0x600222, 0x900333, 0x300111]),
        (true, 321, 49, [0x000000, 0x300111, 0x600222, 0x900333, 0xc00444, 0x300111]),
    ] {
        let mut state = 123u32;
        let mut src = Surf::new(64, 48, 32, false, true, Vec::new());
        for i in 0i32..64 * 48 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let color = if pattern { (i.unsigned_abs() % 5) * 0x300111 } else { state >> 8 };
            src.set(i % 64, i / 64, color);
        }
        let dst = stretch_to(src, w, h, w, h);
        let points = [(0, 0), (w / 2, 0), (0, h / 2), (w / 2, h / 2), (w / 2 + 1, h / 2), (w - 1, h - 1)];
        for (index, pixel) in pixels.into_iter().enumerate() {
            let (x, y) = points[index];
            assert_eq!(dst.get(x, y), pixel, "{pattern} {w}x{h} at {x},{y}");
        }
    }
}

/// Windows x86: a 65-pixel-wide RGB24 row has one byte of padding.
/// With one visible pixel the extent signs expose each original corner.
#[test]
fn large_mirrored_dibs() {
    for sb in [24, 32] {
        let mut src = Surf::new(65, 48, sb, false, true, Vec::new());
        let mut state = 123u32;
        for y in 0..48 {
            for x in 0..65 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                src.set(x, y, state.rotate_right(8));
            }
        }
        for db in [24, 32] {
            let mut g = Gdi::new();
            let mut dst = Slot::new(Surf::new(1, 1, db, false, true, Vec::new()));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            g.slots[1] = Some(Slot::new(src.clone()));
            for flags in 0..16 {
                let extent = |n: i32, mask: i32| if flags & mask == 0 { (0, n) } else { (n - 1, -n) };
                let (x, w) = extent(130, 1);
                let (y, h) = extent(96, 2);
                let (sx, sw) = extent(65, 4);
                let (sy, sh) = extent(48, 8);
                assert!(g.stretch(0, x, y, w, h, 1, sx, sy, sw, sh, 0xcc0020).unwrap());
                let expected = match ((w < 0) != (sw < 0), (h < 0) != (sh < 0)) {
                    (false, false) => 0x44b1ff,
                    (true, false) => 0x604b8b,
                    (false, true) => 0x5ddc01,
                    (true, true) => 0x710303,
                };
                assert_eq!(g.slots[0].as_ref().unwrap().s.get(0, 0), expected, "{sb} {db} flags={flags}");
            }
        }
    }
}

/// Windows x86, 65x48 to 130x96. The random input takes the filter and the
/// five-color input takes the center sample. Bit 15 varies even in RGB555.
#[test]
fn large_source_16() {
    for (green6, few, corners) in [
        (false, false, [0x890e04, 0xde5c91, 0xdc07be, 0xdcd2cb]),
        (true, false, [0x460004, 0x5aca91, 0x5e03be, 0x69fccb]),
        (false, true, [0, 0x800060, 0, 0x800060]),
        (true, true, [0, 0x400060, 0, 0x400060]),
    ] {
        let mut src = Surf::new(65, 48, 16, green6, true, Vec::new());
        let mut state = 123u32;
        for i in 0..3120 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut v = if few { u32::try_from(i % 5).unwrap() * 0x1003 } else { state >> 16 };
            if !green6 {
                v = (v & 0x7fff) | (state & 0x8000);
            }
            src.set(i % 65, i / 65, v);
        }
        for bpp in [24, 32] {
            let mut g = Gdi::new();
            let mut dst = Slot::new(Surf::new(1, 1, bpp, false, true, Vec::new()));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            g.slots[1] = Some(Slot::new(src.clone()));
            for ((x, y), expected) in zip_eq([(0, 0), (-129, 0), (0, -95), (-129, -95)], corners) {
                assert!(g.stretch(0, x, y, 130, 96, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
                assert_eq!(g.slots[0].as_ref().unwrap().s.get(0, 0), expected, "{green6} {few} {bpp} {x} {y}");
            }
        }
    }
}

/// Hash every output RGB in row order on both sides of the 146-color limit.
#[test]
fn source_16_color_limit() {
    for (green6, count, expected) in [
        (false, 146, 0x85f94800u32), (false, 147, 0xa822e69b),
        (true, 146, 0xe3694800), (true, 147, 0xb5b74f9b),
    ] {
        let mut src = Surf::new(65, 48, 16, green6, true, Vec::new());
        let mut state = 123u32;
        for i in 0..3120 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let v = u32::try_from(i % count).unwrap() * 113;
            src.set(i % 65, i / 65, if green6 { v } else { v | (state & 0x8000) });
        }
        let mut g = Gdi::new();
        let mut dst = Slot::new(Surf::new(130, 96, 32, false, true, Vec::new()));
        dst.mode = 4;
        g.slots[0] = Some(dst);
        g.slots[1] = Some(Slot::new(src));
        assert!(g.stretch(0, 0, 0, 130, 96, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
        let image = &g.slots[0].as_ref().unwrap().s;
        let mut hash = 0u32;
        for y in 0..96 {
            for x in 0..130 {
                hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
            }
        }
        assert_eq!(hash, expected, "{green6} {count}");
    }
}

/// Windows x86, top-down DIBs. Each pair is the rolling hash of all
/// 130x96 output words at (0,0) and (11,5) respectively.
#[test]
fn large_dest_16() {
    for (bits, green6, few, to565, expected) in [
        (32, false, false, false, [0x8771be52u32, 0x0080ce22]),
        (24, false, false, true, [0x6c9ed692, 0x4be42462]),
        (24, false, true, false, [0x728a07ca, 0x7dbbc2ea]),
        (32, false, true, true, [0x5adf28ca, 0x5389706a]),
        (16, false, false, true, [0x77e9bd10, 0x44c398da]),
        (16, true, false, false, [0x12b2aa70, 0x9215f11a]),
        (16, true, true, true, [0x306e67aa, 0x06005138]),
        (16, false, true, false, [0xae52866a, 0x348dbf78]),
    ] {
        let mut src = Surf::new(65, 48, bits, green6, true, Vec::new());
        let mut state = 123u32;
        for i in 0..3120 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let v = if few { u32::try_from(i % 5).unwrap() * 0x300111 } else { state >> 8 };
            src.set(i % 65, i / 65, v);
        }
        let mut g = Gdi::new();
        g.slots[1] = Some(Slot::new(src));
        for ((dx, dy), want) in zip_eq([(0, 0), (11, 5)], expected) {
            let mut dst = Slot::new(Surf::new(380, 320, 16, to565, true, Vec::new()));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            assert!(g.stretch(0, dx, dy, 130, 96, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
            let image = &g.slots[0].as_ref().unwrap().s;
            let mut hash = 0u32;
            for y in dy..dy + 96 {
                for x in dx..dx + 130 {
                    hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                }
            }
            assert_eq!(hash, want, "{bits} {green6} {few} {to565} {dx}");
        }
    }
}

/// Windows x86. Folding the full index range onto five colors changes
/// the selected filter. The palette entries are BGR quads with no flags.
#[test]
fn large_palette_input() {
    for (indices, colors, bits, green6, expected) in [
        (2, 256, 32, false, 0xbdb33b40u32),
        (146, 256, 32, false, 0xe610c140),
        (147, 256, 32, false, 0xcccd7ea6),
        (256, 256, 32, false, 0x1f76a7b3),
        (256, 5, 32, false, 0x80366980),
        (147, 5, 32, false, 0x2ea024c0),
        (200, 256, 24, false, 0xd8e0bf89),
        (256, 256, 16, false, 0x62401309),
        (256, 256, 16, true, 0x9071c9a9),
    ] {
        let palette = (0u32..256).map(|i| ((i % colors) * 0x1379b1) & 0xffffff).collect();
        let mut src = Surf::new(65, 48, 8, false, true, palette);
        let mut state = 123u32;
        for y in 0..48 {
            for x in 0..65 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                src.set(x, y, (state >> 8) % indices);
            }
        }
        let mut g = Gdi::new();
        let mut dst = Slot::new(Surf::new(130, 96, bits, green6, true, Vec::new()));
        dst.mode = 4;
        g.slots[0] = Some(dst);
        g.slots[1] = Some(Slot::new(src));
        assert!(g.stretch(0, 0, 0, 130, 96, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
        let image = &g.slots[0].as_ref().unwrap().s;
        let mut hash = 0u32;
        for y in 0..96 {
            for x in 0..130 {
                hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
            }
        }
        assert_eq!(hash, expected, "{indices} {colors} {bits} {green6}");
    }
}

/// 65x48 DIBs with identical RGB tables for the common indices.
/// A one-pixel destination leaves no complete checker to correct.
#[test]
fn large_packed_checks() {
    for (bits, indices, w, h, expected) in [
        (1, 2, 130, 96, 0xcef69300u32),
        (1, 2, 129, 97, 0xa96edc60),
        (1, 2, 355, 289, 0x716b5b9c),
        (4, 2, 130, 96, 0xcef69300),
        (4, 5, 130, 96, 0x69582080),
        (4, 7, 130, 96, 0x322c2000),
        (4, 16, 130, 96, 0xbfd2bf00),
    ] {
        let palette = (0u32..(1 << bits)).map(|i| (i * 0x1379b1) & 0xffffff).collect();
        let mut src = Surf::new(65, 48, bits, false, true, palette);
        let mut state = 123u32;
        for y in 0..48 {
            for x in 0..65 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                src.set(x, y, (state >> 8) % indices);
            }
        }
        let mut g = Gdi::new();
        g.slots[1] = Some(Slot::new(src));
        let mut render = |dx, dy, width, height| {
            let mut dst = Slot::new(Surf::new(width, height, 32, false, true, Vec::new()));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            assert!(g.stretch(0, dx, dy, w, h, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
            g.slots[0].take().unwrap().s
        };
        let image = render(0, 0, w, h);
        let mut hash = 0u32;
        for y in 0..h {
            for x in 0..w {
                hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
            }
        }
        assert_eq!(hash, expected, "{bits} {indices} {w}");
        if bits == 4 && indices == 2 {
            assert_eq!(image.get(0, 0), 0x0a3d59);
            assert_eq!(render(0, 0, 1, 1).get(0, 0), 0x1379b1);
            let clip = render(-15, -9, 4, 4);
            let mut clipped = 0u32;
            for y in 0..4 {
                for x in 0..4 {
                    clipped = clipped.wrapping_mul(31).wrapping_add(clip.get(x, y));
                }
            }
            assert_eq!(clipped, 0x21d05aee);
            let mut dst = Slot::new(Surf::new(w, h, 32, false, true, Vec::new()));
            dst.mode = 4;
            dst.clip = Some(kikizake::model::rgn::Rgn::rect(0, 0, 1, 1));
            g.slots[0] = Some(dst);
            assert!(g.stretch(0, 0, 0, w, h, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
            let target = &g.slots[0].as_ref().unwrap().s;
            assert_eq!(target.get(0, 0), 0x1379b1);
            assert_eq!(target.get(1, 0), 0);
        }
    }
}

/// Windows x86. The two indexed formats use the same palette entries.
/// Each digest covers five patterns at eight pairs of enlargement ratios.
#[test]
fn large_packed_destinations() {
    for (bits, out, green6, expected) in [
        (1, 16, false, 0x94164b66u32),
        (1, 16, true, 0xdd9bd606),
        (1, 24, false, 0x228de752),
        (1, 32, false, 0x228de752),
        (4, 16, false, 0xc8ca730c),
        (4, 16, true, 0x4a2c2d6c),
        (4, 24, false, 0xa457f690),
        (4, 32, false, 0xa457f690),
    ] {
        let mut digest = 0u32;
        for (pattern, count) in [2, 5, 7, 15, 16].into_iter().enumerate() {
            let palette = (0u32..(1 << bits)).map(|i| (i * 0x1379b1) & 0xffffff).collect();
            let mut src = Surf::new(65, 48, bits, false, true, palette);
            let mut state = 123u32;
            for i in 0..3120u32 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                let index = match (bits, pattern) {
                    (1, 1) => i & 1,
                    (1, 2) => (i / 65) & 1,
                    (1, 3) => (i % 65) & 1,
                    (1, 4) => 1,
                    _ => (state >> 8) % count,
                };
                src.set(i32::try_from(i % 65).unwrap(), i32::try_from(i / 65).unwrap(), index);
            }
            let mut g = Gdi::new();
            g.slots[1] = Some(Slot::new(src));
            for (w, h) in [(65, 49), (66, 48), (130, 96), (129, 97), (192, 163), (325, 240), (326, 241), (355, 289)] {
                let mut dst = Slot::new(Surf::new(357, 290, out, green6, true, Vec::new()));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                assert!(g.stretch(0, 0, 0, w, h, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
                let image = &g.slots[0].as_ref().unwrap().s;
                let mut hash = 0u32;
                for y in 0..h {
                    for x in 0..w {
                        hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                    }
                }
                digest = digest.wrapping_mul(31).wrapping_add(hash);
            }
        }
        assert_eq!(digest, expected, "{bits} {out} {green6}");
    }
}

/// Windows x86. Sample the two edges and the centre of each full expansion.
#[test]
fn large_beyond_eightfold() {
    let mut src = Surf::new(64, 48, 32, false, true, Vec::new());
    let mut state = 123u32;
    for y in 0..48 {
        for x in 0..64 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            src.set(x, y, state >> 8);
        }
    }
    let mut g = Gdi::new();
    g.slots[1] = Some(Slot::new(src));
    for (w, h, expected) in [
        (513i32, 48i32, 0xf504f66eu32),
        (64, 385, 0x3ca80513),
        (576, 432, 0x2b162411),
        (225, 501, 0xf91635d5),
        (897, 239, 0xd0b6265b),
        (2048, 1536, 0x1d6babae),
        (2047, 1535, 0x6de0a7c9),
        (1025, 768, 0xf9a86cb6),
        (2048, 48, 0xd15be34e),
        (64, 1536, 0xd8dad6e2),
    ] {
        let mut hash = 0u32;
        for (left, top) in [(0, 0), ((w - 19) / 2, (h - 17) / 2), (w - 19, h - 17)] {
            let mut dst = Slot::new(Surf::new(19, 17, 32, false, true, Vec::new()));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            assert!(g.stretch(0, -left, -top, w, h, 1, 0, 0, 64, 48, 0xcc0020).unwrap());
            let image = &g.slots[0].as_ref().unwrap().s;
            for y in 0..17 {
                for x in 0..19 {
                    hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                }
            }
        }
        assert_eq!(hash, expected, "{w}x{h}");
    }
}

/// Windows x86, 256 gray bytes at all 256 lattice positions.
#[test]
fn indexed_cube() {
    let mut src = Surf::new(4096, 16, 32, false, true, Vec::new());
    for y in 0..16 {
        for x in 0..4096 {
            src.set(x, y, u32::try_from(x / 16).unwrap() * 0x010101);
        }
    }
    let mut palette: Vec<u32> = (0..216).map(|i| ((i / 36 * 51) << 16) | ((i / 6 % 6 * 51) << 8) | (i % 6 * 51)).collect();
    palette.resize(256, 0);
    let mut dst = Slot::new(Surf::new(4096, 16, 8, false, true, palette));
    dst.mode = 4;
    let mut g = Gdi::new();
    g.slots[0] = Some(dst);
    g.slots[1] = Some(Slot::new(src));
    assert!(g.stretch(0, 0, 0, 4096, 16, 1, 0, 0, 4096, 16, 0xcc0020).unwrap());
    let image = &g.slots[0].as_ref().unwrap().s;
    let mut hash = 0u32;
    for y in 0..16 {
        for x in 0..4096 {
            hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
        }
    }
    assert_eq!(hash, 0xb990f6d0);

    // Red 101 and 103 are equidistant from cube level 102. Reverse
    // those entries while keeping their indices 7 and 43.
    for (gray, first, second, expected) in [
        (102, 0x676666, 0x656666, 490),
        (102, 0x656666, 0x676666, 512),
        (115, 0x676666, 0x656666, 512),
        (115, 0x656666, 0x676666, 402),
    ] {
        let mut palette = vec![0xffffff; 256];
        palette[7] = first;
        palette[43] = second;
        let mut dst = Slot::new(Surf::new(32, 16, 8, false, true, palette));
        dst.mode = 4;
        let mut src = Surf::new(32, 16, 32, false, true, Vec::new());
        for y in 0..16 {
            for x in 0..32 {
                src.set(x, y, gray * 0x010101);
            }
        }
        g.slots[0] = Some(dst);
        g.slots[1] = Some(Slot::new(src));
        assert!(g.stretch(0, 0, 0, 32, 16, 1, 0, 0, 32, 16, 0xcc0020).unwrap());
        let image = &g.slots[0].as_ref().unwrap().s;
        let mut count = 0;
        for y in 0..16 {
            for x in 0..32 {
                let index = image.get(x, y);
                assert!(matches!(index, 7 | 43));
                count += i32::from(index == 7);
            }
        }
        assert_eq!(count, expected);
    }
}

#[test]
fn large_indexed_dest() {
    for (bits, green6, custom, expected) in [
        (32, false, false, [0xf89a4d44u32, 0x2303c240]),
        (24, false, true, [0x50dadc10, 0xbb4eb3fc]),
        (16, false, false, [0xd8c9fb96, 0xe6ab0592]),
        (16, true, true, [0xa52133a1, 0xd3b18a9e]),
    ] {
        for ((dx, dy, few), want) in zip_eq([(0, 0, false), (11, 5, true)], expected) {
            let mut src = Surf::new(65, 48, bits, green6, true, Vec::new());
            let mut state = 123u32;
            for i in 0..3120 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                let v = if few { u32::try_from(i % 5).unwrap() * 0x300111 } else { state >> 8 };
                src.set(i % 65, i / 65, v);
            }
            let palette = if custom {
                (0..256).map(|i| (i * 0x1379b1) & 0xffffff).collect()
            } else {
                kikizake::model::gdi::default_palette(8)
            };
            let mut dst = Slot::new(Surf::new(380, 320, 8, false, true, palette));
            dst.mode = 4;
            let mut g = Gdi::new();
            g.slots[1] = Some(Slot::new(src));
            g.slots[0] = Some(dst);
            assert!(g.stretch(0, dx, dy, 130, 96, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
            let image = &g.slots[0].as_ref().unwrap().s;
            let mut hash = 0u32;
            for y in dy..dy + 96 {
                for x in dx..dx + 130 {
                    hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                }
            }
            assert_eq!(hash, want, "{bits} {green6} {few}");
        }
    }
}

#[test]
fn large_indexed_both() {
    let palette = |kind| if kind == 8 {
        kikizake::model::gdi::default_palette(8)
    } else {
        (0..256).map(|i| (i * 0x1379b1) & 0xffffff).collect()
    };
    // x86 #655. Fold the destination indices in device row order.
    for (source, dest, dx, dy, few, flip, w, h, expected) in [
        (8, 8, 0, 0, false, 0, 66, 48, 0x9b7edea1u32),
        (8, 8, 11, 5, true, 0, 66, 48, 0x1a4af8f0u32),
        (8, 9, 0, 0, false, 0, 129, 97, 0x29cda43bu32),
        (8, 9, 11, 5, true, 0, 129, 97, 0x5b00f5abu32),
        (9, 8, 0, 0, false, 0, 129, 97, 0x8057644fu32),
        (9, 8, 11, 5, true, 0, 129, 97, 0xd46879a8u32),
        (9, 9, 0, 0, false, 0, 66, 48, 0x966ccc42u32),
        (9, 9, 11, 5, true, 0, 66, 48, 0xe67713a2u32),
        (8, 9, 11, 5, false, 1, 130, 96, 0xe52d06c1u32),
        (9, 8, 11, 5, true, 2, 130, 96, 0x5c78ca38u32),
        (9, 9, 11, 5, false, 3, 130, 96, 0x57bb2b21u32),
    ] {
        let mut src = Surf::new(65, 48, 8, false, true, palette(source));
        let mut state = 123u32;
        for i in 0..3120 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let v = if few { u32::try_from(i % 5).unwrap() * 41 } else { state >> 24 };
            src.set(i % 65, i / 65, v);
        }
        let mut dst = Slot::new(Surf::new(144, 104, 8, false, true, palette(dest)));
        dst.mode = 4;
        let mut g = Gdi::new();
        g.slots[1] = Some(Slot::new(src));
        g.slots[0] = Some(dst);
        let (x, dw) = if flip & 1 == 0 { (dx, w) } else { (dx + w - 1, -w) };
        let (y, dh) = if flip & 2 == 0 { (dy, h) } else { (dy + h - 1, -h) };
        assert!(g.stretch(0, x, y, dw, dh, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
        let image = &g.slots[0].as_ref().unwrap().s;
        let mut hash = 0u32;
        for y in dy..dy + h {
            for x in dx..dx + w {
                hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
            }
        }
        assert_eq!(hash, expected, "{source} {dest} {dx} {few} {flip} {w} {h}");
    }
}

/// Windows x86 #655. Each output format has four row-major word hashes:
/// random and forced checker for RGB555 input, then the same for RGB565.
#[test]
fn small_reversed_row() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (case, want) in [0x6070ad90, 0x5a1cd510, 0x79703570, 0x52a45a30].into_iter().enumerate() {
            let mut g = Gdi::new();
            let mut dst = Slot::new(Surf::new(12, 12, 16, case % 2 != 0, true, Vec::new()));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            g.slots[1] = Some(Slot::new(Surf::new(16, 16, 16, case >= 2, true, Vec::new())));
            let mut hash = 0u32;
            let mut id = 0;
            for row in 0..8 {
                for sw in 2..=12 {
                    for w in 1..sw {
                        for h in 2..=12 {
                            id += 1;
                            let mut rng = kikizake::rng::XorShift32::new(id as u32);
                            for byte in g.slots[1].as_mut().unwrap().s.rows.iter_mut().flatten() {
                                *byte = rng.next().to_le_bytes()[0];
                            }
                            for bytes in &mut g.slots[0].as_mut().unwrap().s.rows {
                                bytes.fill(0x5a);
                            }
                            let sx = row % 4 + sw - 1;
                            assert!(g.stretch(0, id % 12, id / 12 % 12, w, h, 1, sx, row, -sw, 1, 0xcc0020).unwrap());
                            let image = &g.slots[0].as_ref().unwrap().s;
                            for y in 0..12 {
                                for x in 0..12 {
                                    hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(id, 5808);
            assert_eq!(hash, want, "{case}");
        }
    });
}

#[test]
fn small_word_rop() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for rgb565 in [false, true] {
            for (rop, want) in [(0x42, 0x3199887a), (0x660046, 0x48b498bf)] {
                let mut g = Gdi::new();
                let mut dst = Slot::new(Surf::new(12, 12, 16, rgb565, true, Vec::new()));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                g.slots[1] = Some(Slot::new(Surf::new(16, 16, 16, rgb565, true, Vec::new())));
                let mut hash = 0u32;
                for i in 0..20736 {
                    let (sw, sh, w, h) = (1 + i / 1728, 1 + i / 144 % 12, 1 + i / 12 % 12, 1 + i % 12);
                    let mut rng = kikizake::rng::XorShift32::new((i + 1) as u32);
                    for slot in [1, 0] {
                        let image = &mut g.slots[slot].as_mut().unwrap().s;
                        for row in &mut image.rows {
                            for word in row.chunks_exact_mut(2) {
                                word.copy_from_slice(&rng.next().to_le_bytes()[..2]);
                            }
                        }
                    }
                    let (dx, dy) = ((i + 1) % 7 - 3, (i + 1) % 9 - 4);
                    assert!(g.stretch(0, dx, dy, w, h, 1, 2, 1, sw, sh, rop).unwrap());
                    let image = &g.slots[0].as_ref().unwrap().s;
                    for y in 0..12 {
                        for x in 0..12 {
                            hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                        }
                    }
                }
                assert_eq!(hash, want, "{rgb565} {rop:x}");
            }
        }
    });
}

#[test]
fn small_mixed_16_to_16() {
    check_mixed_16(16, false, [0x367d60ed, 0x6f615f36, 0x5e70a20d, 0xb3d24736]);
    check_mixed_16(16, true, [0xce01228d, 0x52bbb476, 0x6414d74d, 0x53f4b176]);
}

#[test]
fn small_mixed_16_to_rgb() {
    // Independent x86 recordings for both formats yield identical pixel words.
    for bits in [24, 32] {
        check_mixed_16(bits, false, [0x753dc0bc, 0x42b3f88e, 0x4ad7bdbc, 0x1ebd3e8e]);
    }
}

fn check_mixed_16(bits: u32, dst565: bool, expected: [u32; 4]) {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (pattern, want) in expected.into_iter().enumerate() {
            let src565 = pattern >= 2;
            let checker = pattern % 2 == 1;
            let (dx, dy) = if checker { (3, 4) } else { (0, 0) };
            let mut seed = 0u32;
            let mut hash = 0u32;
            let mut g = Gdi::new();
            let mut dst = Slot::new(Surf::new(16, 16, bits, dst565, true, Vec::new()));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            g.slots[1] = Some(Slot::new(Surf::new(16, 16, 16, src565, true, Vec::new())));
            for sw in 1..=12 {
                for sh in 1..=12 {
                    for w in 1..=12 {
                        for h in 1..=12 {
                            if (w - sw) * (h - sh) >= 0 {
                                continue;
                            }
                            seed += 1;
                            let mut rng = kikizake::rng::XorShift32::new(seed);
                            let src = &mut g.slots[1].as_mut().unwrap().s;
                            for byte in src.rows.iter_mut().flatten() {
                                *byte = rng.next().to_le_bytes()[0];
                            }
                            if checker {
                                // A one-pixel source axis sees only one strip of this block.
                                let (x, y) = ((sw - 1) / 2, (sh - 1) / 2);
                                let (r, b) = if seed % 2 == 1 { (31, 31) } else { (5, 20) };
                                let red = r << if src565 { 11 } else { 10 };
                                src.set(x, y, red);
                                src.set(x + 1, y, b);
                                src.set(x, y + 1, b);
                                src.set(x + 1, y + 1, red);
                            }
                            assert!(g.stretch(0, dx, dy, w, h, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
                            let image = &g.slots[0].as_ref().unwrap().s;
                            for y in dy..dy + h {
                                for x in dx..dx + w {
                                    hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(seed, 8712);
            assert_eq!(hash, want, "{bits} {dst565} {pattern}");
        }
    });
}

/// x86 #655. Fold all 128 bytes of each 16x16 DIB, including the preserved
/// nibbles next to odd destination coordinates and odd widths.
#[test]
fn small_packed_enlarge() {
    check_packed(PackedCase::Enlarge, 5940, [0x9119f846, 0x2f6219d7, 0xbfcd1116, 0xee1f3200]);
}

#[test]
fn small_packed_reduce() {
    check_packed(PackedCase::Reduce, 4356, [0x11aeb4e4, 0x8c65c8b3, 0x45bca91c, 0x37824e9c]);
}

/// x86 #655. Each digest includes all 256 bytes of every 8 bpp DIB.
#[test]
fn small_packed_reduce_to_8() {
    check_packed(PackedCase::BothTo8, 4356, [0x2a66a72c, 0xdde5e5b0, 0x5fa9d7af, 0xed409096]);
    check_packed(PackedCase::HorizontalTo8, 792, [0xbeaf64a8, 0x7e95d32e, 0x0e3571ca, 0xc025c5e7]);
    check_packed(PackedCase::VerticalTo8, 792, [0x527d317b, 0xac5f0967, 0x22f4952e, 0xc8aeddab]);
}

/// Both axes or either axis alone shrink. Fold the complete 16 bpp output.
#[test]
fn small_packed_reduce_to_16() {
    check_packed(PackedCase::To555, 5940, [0x21da66c6, 0xb83e189d, 0xad787194, 0x59be26ba]);
    check_packed(PackedCase::To565, 5940, [0x10fc8f70, 0x85a5bd3f, 0x62a782ce, 0xff9e46ff]);
}

#[test]
fn small_packed_enlarge_to_24() {
    check_packed(PackedCase::To24, 5940, [0x7ed9d92a, 0x1e6a4941, 0x5f94f558, 0x5ff52c88]);
}

#[test]
fn small_packed_enlarge_8_to_4() {
    check_packed(PackedCase::From8, 5940, [0xe7ad472a, 0x55b9df26, 0x32ad0fa4, 0xa844f713]);
}

#[derive(Clone, Copy)]
enum PackedCase {
    Enlarge,
    Reduce,
    BothTo8,
    HorizontalTo8,
    VerticalTo8,
    To555,
    To565,
    To24,
    From8,
}

fn check_packed(case: PackedCase, count: u32, expected: [u32; 4]) {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (kind, want) in expected.into_iter().enumerate() {
            let mut pal = kikizake::model::gdi::default_palette(4);
            if kind >= 2 {
                pal = (0..16).map(|i| (i * 0x1379b1) & 0xffffff).collect();
                pal[1] = 0x320000;
                pal[4] = 0x0000c8;
            }
            let checker = kind % 2 == 1;
            let (sx, sy, dx, dy) = if checker { (1, 2, 3, 4) } else { (0, 0, 0, 0) };
            let mut seed = 0u32;
            let mut hash = 0u32;
            let mut g = Gdi::new();
            let (bits, colors) = match case {
                PackedCase::Enlarge | PackedCase::Reduce | PackedCase::From8 => (4, pal.clone()),
                PackedCase::To555 | PackedCase::To565 => (16, Vec::new()),
                PackedCase::To24 => (24, Vec::new()),
                _ if kind >= 2 => (8, (0..256).map(|i| (i * 0x1379b1) & 0xffffff).collect()),
                _ => (8, kikizake::model::gdi::default_palette(8)),
            };
            let mut dst = Slot::new(Surf::new(16, 16, bits, matches!(case, PackedCase::To565), true, colors));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            let (src_bits, src_pal, red, blue) = match case {
                PackedCase::From8 if kind < 2 => (8, kikizake::model::gdi::default_palette(8), 224, 3),
                PackedCase::From8 => {
                    pal.extend((16..256).map(|i| (i * 0x1379b1) & 0xffffff));
                    (8, pal, 1, 4)
                }
                _ => (4, pal, 1, 4),
            };
            g.slots[1] = Some(Slot::new(Surf::new(16, 16, src_bits, false, true, src_pal)));
            for sw in 1..=12 {
                for sh in 1..=12 {
                    for w in 1..=12 {
                        for h in 1..=12 {
                            let selected = match case {
                                PackedCase::Enlarge | PackedCase::To24 | PackedCase::From8 => w >= sw && h >= sh && (w, h) != (sw, sh),
                                PackedCase::Reduce | PackedCase::BothTo8 => w < sw && h < sh,
                                PackedCase::HorizontalTo8 => w < sw && h == sh,
                                PackedCase::VerticalTo8 => w == sw && h < sh,
                                PackedCase::To555 | PackedCase::To565 => w <= sw && h <= sh && (w, h) != (sw, sh),
                            };
                            if !selected {
                                continue;
                            }
                            seed += 1;
                            let mut rng = kikizake::rng::XorShift32::new(seed);
                            let src = &mut g.slots[1].as_mut().unwrap().s;
                            for byte in src.rows.iter_mut().flatten() {
                                *byte = rng.next().to_le_bytes()[0];
                            }
                            if checker {
                                let (x, y) = (sx + (sw - 1) / 2, sy + (sh - 1) / 2);
                                src.set(x, y, red);
                                src.set(x + 1, y, blue);
                                src.set(x, y + 1, blue);
                                src.set(x + 1, y + 1, red);
                            }
                            for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                                row.fill(0x56);
                            }
                            assert!(g.stretch(0, dx, dy, w, h, 1, sx, sy, sw, sh, 0xcc0020).unwrap());
                            for byte in g.slots[0].as_ref().unwrap().s.rows.iter().flatten() {
                                hash = hash.wrapping_mul(31).wrapping_add(u32::from(*byte));
                            }
                        }
                    }
                }
            }
            assert_eq!(seed, count);
            assert_eq!(hash, want, "{kind}");
        }
    });
}

/// x86 #655. Each input is measured as a packed DIB and as expanded RGB.
/// Fold row-major destination indices (4 bpp) or RGB words (32 bpp).
#[test]
fn small_mixed_checks() {
    check_mixed(MixedCase::Mild, 11176, [
        (0x2735f769, 0xe6ef2df0), (0x32f07a57, 0x7e4b0000),
        (0xc334329a, 0x715d63d3), (0x065dd581, 0xedb9edd4),
    ]);
}

#[test]
fn small_mixed_area() {
    check_mixed(MixedCase::AreaLoss, 16848, [
        (0xa10809b1, 0x45ca1fb0), (0x18ddeda2, 0xadb70000),
        (0xc4be7161, 0x9f10d8a0), (0x5b9def42, 0xc4fe909f),
    ]);
}

#[test]
fn small_mixed_strong() {
    check_mixed(MixedCase::Strong, 6824, [
        (0x8e7660f5, 0xec8e4efd), (0x97ee4822, 0xf7140000),
        (0x1639a72f, 0x8fe1c915), (0x63b31a27, 0x5ec72be1),
    ]);
}

#[derive(PartialEq, Eq)]
enum MixedCase {
    AreaLoss,
    Mild,
    Strong,
}

fn check_mixed(group: MixedCase, count: u32, hashes_by_pattern: [(u32, u32); 4]) {
    use kikizake::model::{Fitted, ModelContext};
    use kikizake::model::gdi::default_palette;
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut seed = 0u32;
        for (kind, (hash4, hash32)) in hashes_by_pattern.into_iter().enumerate() {
            let mut pal = default_palette(4);
            if kind == 2 {
                // Equal 4R+8G+B on opposite diagonals.
                pal[0] = 0x320000;
                pal[1] = 0x0000c8;
            } else if kind == 3 {
                pal = (0..16).map(|i| (i * 0x1379b1) & 0xffffff).collect();
            }
            let dst = if kind == 3 { pal.clone() } else { default_palette(4) };
            let mut hashes = [0u32; 4];
            let mut g = Gdi::new();
            g.slots[0] = Some(Slot::new(Surf::new(16, 16, 4, false, true, dst)));
            g.slots[1] = Some(Slot::new(Surf::new(16, 16, 32, false, true, Vec::new())));
            g.slots[0].as_mut().unwrap().mode = 4;
            g.slots[1].as_mut().unwrap().mode = 4;
            let mut packed = Surf::new(16, 16, 4, false, true, pal.clone());
            let mut rgb = Surf::new(16, 16, 32, false, true, Vec::new());
            for sw in 1..=12 {
                for sh in 1..=12 {
                    for w in 1..=12 {
                        for h in 1..=12 {
                            if (sw - w) * (sh - h) >= 0 {
                                continue;
                            }
                            let case = if sw * sh > w * h {
                                MixedCase::AreaLoss
                            } else if 2 * sw >= 3 * w + 2 || 2 * sh >= 3 * h + 2 {
                                MixedCase::Strong
                            } else {
                                MixedCase::Mild
                            };
                            if case != group {
                                continue;
                            }
                            seed += 1;
                            let mut rng = kikizake::rng::XorShift32::new(seed);
                            for byte in packed.rows.iter_mut().flatten() {
                                *byte = rng.next().to_le_bytes()[0] & if matches!(kind, 1 | 2) { 0x11 } else { 0xff };
                            }
                            for y in 0..sh {
                                for x in 0..sw {
                                    rgb.set(x, y, pal[usize::try_from(packed.get(x, y)).unwrap()]);
                                }
                            }
                            g.slots[2] = Some(Slot::new(packed.clone()));
                            g.slots[3] = Some(Slot::new(rgb.clone()));
                            for (i, hash) in hashes.iter_mut().enumerate() {
                                let d = i % 2;
                                assert!(g.stretch(d, 0, 0, w, h, 2 + i / 2, 0, 0, sw, sh, 0xcc0020).unwrap());
                                let image = &g.slots[d].as_ref().unwrap().s;
                                for y in 0..h {
                                    for x in 0..w {
                                        *hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(hashes, [hash4, hash32, hash4, hash32], "{kind}");
        }
        assert_eq!(seed, count);
    });
}

/// x86 #655. The two source tables use a spread of the RGB332 cube
/// and a custom table with 4R+8G+B equal for the first two colors.
#[test]
fn large_packed_to_indexed() {
    let cube = kikizake::model::gdi::default_palette(8);
    let custom = |i: u32| (i * 0x1379b1) & 0xffffff;
    // Per source table, destination table and pattern, fold the indices
    // of six visible rectangles in row order (two-color patterns first).
    for (bits, dst_custom, src_custom, expected) in [
        (1, false, false, &[0x536a7d0bu32, 0x47ae1503][..]),
        (1, false, true, &[0x2d0e5c80, 0x4451c74f]),
        (1, true, false, &[0x2a911cbc, 0x05c59582]),
        (1, true, true, &[0x956e4788, 0x2a572ecc]),
        (4, false, false, &[0xd2d1aba5, 0xefe0e877, 0x5c6dacad, 0x2ac2c3ec]),
        (4, false, true, &[0x2d0e5c80, 0x4451c74f, 0x9c856f50, 0x6d56d6ee]),
        (4, true, false, &[0xba5544b9, 0xcee4f995, 0x5d1f935a, 0x99717d26]),
        (4, true, true, &[0x956e4788, 0x2a572ecc, 0x1ed5695e, 0xf9a26982]),
    ] {
        let palette = (0u32..(1 << bits)).map(|i| {
            if src_custom {
                match i { 0 => 0x320000, 1 => 0x0000c8, _ => custom(i) }
            } else {
                cube[usize::try_from(i * if bits == 1 { 255 } else { 17 }).unwrap()]
            }
        }).collect::<Vec<_>>();
        for (pattern, &want) in expected.iter().enumerate() {
            let mut src = Surf::new(65, 48, bits, false, true, palette.clone());
            let mut state = 123u32;
            for y in 0..48 {
                for x in 0..65 {
                    state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                    let checker = u32::try_from((x + y) & 1).unwrap();
                    let index = match pattern {
                        0 => checker,
                        1 => (state >> 8) & 1,
                        2 => (state >> 8) & 15,
                        _ => checker + 2 * u32::try_from((x / 8 + y / 8) % 8).unwrap(),
                    };
                    src.set(x, y, index);
                }
            }
            let mut g = Gdi::new();
            g.slots[1] = Some(Slot::new(src));
            let mut hash = 0u32;
            for (w, h, flip, clip) in [
                (66, 48, 0, false), (129, 97, 0, false), (130, 96, 1, false),
                (129, 97, 2, true), (130, 96, 3, true), (66, 48, 0, true),
            ] {
                let pal = if dst_custom { (0..256).map(custom).collect() } else { cube.clone() };
                let mut dst = Slot::new(Surf::new(144, 112, 8, false, true, pal));
                dst.mode = 4;
                let (l, t, r, b) = if clip { (16, 15, 31, 28) } else { (5, 7, 5+w, 7+h) };
                if clip {
                    dst.clip = Some(kikizake::model::rgn::Rgn::rect(l, t, r, b));
                }
                g.slots[0] = Some(dst);
                let (x, dw) = if flip & 1 == 0 { (5, w) } else { (4+w, -w) };
                let (y, dh) = if flip & 2 == 0 { (7, h) } else { (6+h, -h) };
                assert!(g.stretch(0, x, y, dw, dh, 1, 0, 0, 65, 48, 0xcc0020).unwrap());
                let image = &g.slots[0].as_ref().unwrap().s;
                for y in t..b {
                    for x in l..r {
                        hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
                    }
                }
                assert_eq!(image.get(l-1, t), 0);
                assert_eq!(image.get(l, b), 0);
            }
            assert_eq!(hash, want, "{bits} {dst_custom} {src_custom} {pattern}");
        }
    }
}

fn mono_sequence() -> impl FnMut() -> u32 {
    let mut seed = 71112u32;
    move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 12
    }
}

fn mono_case((bpp, green6): (u32, bool), next: &mut impl FnMut() -> u32, [sw, sh, width, height]: [i32; 4], i: i32, hash: &mut u32, count: &mut usize) {
    let (w, h) = (width.abs(), height.abs());
    let dx = i32::try_from(next() % 16).unwrap();
    let dy = i32::try_from(next() % 16).unwrap();
    let mut src = Surf::new(sw, sh, 1, false, i & 1 == 0, vec![0, 0xffffff]);
    for y in 0..sh {
        for x in 0..sw {
            src.set(x, y, (next() >> 13) & 1);
        }
    }
    let mut g = Gdi::new();
    let pal = kikizake::model::gdi::default_palette(bpp);
    let mut dst = Slot::new(Surf::new(w + dx, h + dy, bpp, green6, i & 2 == 0, pal));
    dst.mode = 4;
    g.slots[0] = Some(dst);
    g.slots[1] = Some(Slot::new(src));
    let x0 = if width < 0 { dx + w - 1 } else { dx };
    let y0 = if height < 0 { dy + h - 1 } else { dy };
    assert!(g.stretch(0, x0, y0, width, height, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
    let out = &g.slots[0].as_ref().unwrap().s;
    for y in 0..h {
        for x in 0..w {
            *hash = hash.wrapping_mul(31).wrapping_add(out.get(dx + x, dy + y));
            *count += 1;
        }
    }
}

/// #655. One transfer per tuple with at least one growing axis.
fn mono_to_rgb_grid(format: (u32, bool), [sign_x, sign_y]: [i32; 2], expected: [u32; 3]) {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut next = mono_sequence();
        let mut hashes = [0u32; 3];
        let mut cases = 0;
        let mut count = 0;
        for sw in 1..=12 {
            for sh in 1..=12 {
                for w in 1..=12 {
                    for h in 1..=12 {
                        if sw >= w && sh >= h {
                            continue;
                        }
                        cases += 1;
                        let direction = if sw > w { 1 } else if sh > h { 2 } else { 0 };
                        let hash = &mut hashes[direction];
                        mono_case(format, &mut next, [sw, sh, sign_x * w, sign_y * h], cases, hash, &mut count);
                    }
                }
            }
        }
        assert_eq!(cases, 14652);
        assert_eq!(count, 743600);
        assert_eq!(hashes, expected);
    });
}

#[test]
fn rgb_mono_halftone() {
    mono_to_rgb_grid((32, false), [1, 1], [0x27833df0, 0xba58eb3c, 0xaf3a1410]);
}

#[test]
fn rgb16_mono_halftone() {
    mono_to_rgb_grid((16, false), [1, 1], [0x253ece2e, 0xd833f919, 0xde7d5b33]);
    mono_to_rgb_grid((16, true), [1, 1], [0x7b1e424e, 0x3eecd059, 0xeaa617b3]);
}

#[test]
fn reversed_rgb16_mono_halftone() {
    mono_to_rgb_grid((16, false), [-1, 1], [0xf621b664, 0x3960f9d0, 0x1049b451]);
    mono_to_rgb_grid((16, true), [-1, 1], [0x245f8724, 0xb2f0a9f0, 0xbc1c1771]);
    mono_to_rgb_grid((16, false), [1, -1], [0xdc052b7c, 0xd2cd51d0, 0x4ed27df0]);
    mono_to_rgb_grid((16, true), [1, -1], [0x6d89f63c, 0xe7656b30, 0xf09c3670]);
    mono_to_rgb_grid((16, false), [-1, -1], [0x18999ce2, 0x5939899b, 0x1529238f]);
    mono_to_rgb_grid((16, true), [-1, -1], [0x184bb942, 0x855df25b, 0xaf2feb2f]);
}

#[test]
fn indexed8_mono_halftone() {
    mono_to_rgb_grid((8, false), [1, 1], [0x5eabb8af, 0xc2df056b, 0x8fa52b1d]);
}

fn color_to_mono(bpp: u32, [sw, sh, w, h]: [i32; 4], [dx, dy]: [i32; 2], i: u32, mut color: impl FnMut(i32, i32) -> u32, hash: &mut u32) {
    use kikizake::model::gdi::default_palette;
    let mut g = Gdi::new();
    let mut src = Surf::new(sw, sh, bpp, false, i & 1 == 0, default_palette(bpp));
    for y in 0..sh {
        for x in 0..sw {
            src.set(x, y, color(x, y));
        }
    }
    g.slots[1] = Some(Slot::new(src));
    let mut dst = Slot::new(Surf::new(w + dx, h + dy, 1, false, i & 2 == 0, default_palette(1)));
    dst.mode = 4;
    g.slots[0] = Some(dst);
    assert!(g.stretch(0, dx, dy, w, h, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
    let out = &g.slots[0].as_ref().unwrap().s;
    for y in dy..dy + h {
        for x in dx..dx + w {
            *hash = hash.wrapping_mul(31).wrapping_add(out.get(x, y));
        }
    }
}

/// #655. Four 8x8 transfers cover the 16x16 screen for each color
/// and ordered checker pair. Keep the full 2x2 sweep independent.
#[test]
fn vga_mono_halftone() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (size, colors, expected) in [(1, 16, 0x6e71a0a8), (2, 256, 0x76546dc4)] {
            let mut hash = 0;
            for pair in 0..colors {
                for offset in [[0, 0], [8, 0], [0, 8], [8, 8]] {
                    color_to_mono(4, [size, size, 8, 8], offset, pair, |x, y| {
                        if x == y { pair & 15 } else { pair >> 4 }
                    }, &mut hash);
                }
            }
            assert_eq!(hash, expected);
        }
        let mut hash = 0;
        for pattern in 0..=65535u32 {
            color_to_mono(4, [2, 2, 4, 6], [0, 0], pattern, |x, y| {
                (pattern >> (12 - 4 * (2 * y + x))) & 15
            }, &mut hash);
        }
        assert_eq!(hash, 0x645124b1);
        let mut hash = 0;
        let mut next = mono_sequence();
        let mut cases = 0;
        for sw in 1..=12 {
            for sh in 1..=12 {
                for w in sw..=12 {
                    for h in sh..=12 {
                        if (sw, sh) == (w, h) {
                            continue;
                        }
                        cases += 1;
                        let offset = std::array::from_fn(|_| i32::try_from(next() % 16).unwrap());
                        color_to_mono(4, [sw, sh, w, h], offset, cases, |_, _| (next() >> 12) & 15, &mut hash);
                    }
                }
            }
        }
        assert_eq!(cases, 5940);
        assert_eq!(hash, 0xf1ea4375);
    });
}

#[test]
fn vga_reduced_mono_halftone() {
    color_mono_sweep(4, [
        (ColorScale::Mixed, 8712, [0x5b27a1f9, 0x2326747d]),
        (ColorScale::Both, 4356, [0x2ad8fc9d, 0xe18c47c5]),
        (ColorScale::One, 1584, [0x63a44e38, 0xeb45c204]),
    ]);
}

#[test]
fn palette8_to_mono_halftone() {
    color_mono_sweep(8, [
        (ColorScale::Mixed, 8712, [0xdb916672, 0xd68c54d0]),
        (ColorScale::Both, 4356, [0x195f2be5, 0xfcba733e]),
        (ColorScale::One, 1584, [0x385fcb03, 0x3ef93b01]),
        (ColorScale::Grow, 5940, [0x924eed8a, 0xdec97ac3]),
    ]);
}

#[test]
fn truecolor_to_mono_halftone() {
    for bpp in [24, 32] {
        color_mono_sweep(bpp, [
            (ColorScale::Mixed, 8712, [0x1a3b63b2, 0xdabc3c82]),
            (ColorScale::Both, 4356, [0xa43094ef, 0xc9aa3fbc]),
            (ColorScale::One, 1584, [0xf1774e1e, 0x1d81059f]),
            (ColorScale::Grow, 5940, [0x933c9362, 0x853d6f01]),
        ]);
    }
}

#[derive(Clone, Copy, Debug)]
enum ColorScale { Mixed, Both, One, Grow }

/// #655. Reset the same seed for each run so that only the center
/// changes between the two images. Cycle the ordered pair of colors.
fn color_mono_sweep<const N: usize>(bpp: u32, runs: [(ColorScale, u32, [u32; 2]); N]) {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        use ColorScale::*;
        let mask = if bpp <= 8 { (1 << bpp) - 1 } else { 0xffffff };
        for (scale, count, hashes) in runs {
            for (index, expected) in hashes.into_iter().enumerate() {
                let checker = index == 1;
                let mut indices = mono_sequence();
                let mut pixels = kikizake::rng::XorShift32::new(71112);
                let mut next = || if bpp <= 8 { indices() } else { pixels.next() };
                let mut cases = 0;
                let mut hash = 0;
                for sw in 1..=12 {
                    for sh in 1..=12 {
                        for w in 1..=12 {
                            for h in 1..=12 {
                                let selected = match scale {
                                    Grow => w >= sw && h >= sh && (w, h) != (sw, sh),
                                    Mixed => (w - sw) * (h - sh) < 0,
                                    Both => w < sw && h < sh,
                                    One => (w < sw && h == sh) || (w == sw && h < sh),
                                };
                                if !selected {
                                    continue;
                                }
                                cases += 1;
                                let offset = std::array::from_fn(|_| i32::try_from(next() % 16).unwrap());
                                color_to_mono(bpp, [sw, sh, w, h], offset, cases, |x, y| {
                                    let bits = next();
                                    let value = if bpp <= 8 { (bits >> 12) & mask } else { bits };
                                    if checker && (sw / 2 - 1..=sw / 2).contains(&x)
                                        && (sh / 2 - 1..=sh / 2).contains(&y)
                                    {
                                        let odd = (x ^ y) & 1 != 0;
                                        if bpp <= 8 {
                                            if odd { cases & mask } else { (cases >> bpp) & mask }
                                        } else {
                                            let factor = if odd { 0x2b0419 } else { 0x8c3c87 };
                                            (bits & !mask) | (cases.wrapping_mul(factor) & mask)
                                        }
                                    } else {
                                        value
                                    }
                                }, &mut hash);
                            }
                        }
                    }
                }
                assert_eq!(cases, count);
                assert_eq!(hash, expected, "{scale:?} {checker}");
            }
        }
    });
}

/// #655. All opposite changes of axis lengths, one measured transfer
/// per dimension tuple. Keep separate checks for each direction.
#[test]
fn mixed_mono_halftone() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut next = mono_sequence();
        let mut hashes = [0u32; 2];
        let mut cases = 0;
        let mut count = 0;
        for sw in 1..=12 {
            for sh in 1..=12 {
                for w in 1..=12 {
                    for h in 1..=12 {
                        if (sw - w) * (sh - h) >= 0 {
                            continue;
                        }
                        cases += 1;
                        let hash = &mut hashes[usize::from(sw > w)];
                        mono_case((1, false), &mut next, [sw, sh, w, h], cases, hash, &mut count);
                    }
                }
            }
        }
        assert_eq!(cases, 8712);
        assert_eq!(count, 327184);
        assert_eq!(hashes, [0x64ad8b1f, 0x790b8f97]);
    });
}

#[test]
fn mono_region_reduction() {
    let far = |id, _, _| (id % 12, id / 12 % 12);
    let near = |id: i32, w: i32, h: i32| (-(id % w), -(id / 12 % h));
    check_mono_region(12, far, false, 8, 29440, 0x99491905);
    check_mono_region(12, far, true, 64, 43264, 0x7770586c);
    check_mono_region(12, near, false, 8, 29440, 0x1f418518);
    check_mono_region(12, near, true, 64, 43264, 0x9487ad25);
    check_mono_region(5, |id, w, h| (4 - id % (w + 4), 4 - id / 12 % (h + 4)), true, 64, 43264, 0xae11ffe0);
}

fn check_mono_region(size: i32, origin: fn(i32, i32, i32) -> (i32, i32), mild: bool, rounds: usize, count: i32, expected: u32) {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut g = Gdi::new();
        let mut dst = Slot::new(Surf::new(size, size, 1, false, true, vec![0, 0xffffff]));
        dst.mode = 4;
        g.slots[0] = Some(dst);
        g.slots[1] = Some(Slot::new(Surf::new(16, 16, 1, false, true, vec![0, 0xffffff])));
        let mut hash = 0u32;
        let mut id = 0;
        for _ in 0..rounds {
            for sw in 2..=12 {
                for sh in 2..=12 {
                    for w in 1..sw {
                        for h in 1..sh {
                            if (2 * sw <= 3 * w + 1 && 2 * sh <= 3 * h + 1) != mild {
                                continue;
                            }
                            id += 1;
                            let mut rng = kikizake::rng::XorShift32::new(id as u32);
                            for b in g.slots[1].as_mut().unwrap().s.rows.iter_mut().flatten() {
                                *b = rng.next().to_le_bytes()[0];
                            }
                            for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                                row.fill(0x55);
                            }
                            let (x, y) = origin(id, w, h);
                            assert!(g.stretch(0, x, y, w, h, 1, id % 4, id % 5, sw, sh, 0xcc0020).unwrap());
                            let image = &g.slots[0].as_ref().unwrap().s;
                            for j in 0..size {
                                for i in 0..size {
                                    hash = hash.wrapping_mul(31).wrapping_add(image.get(i, j));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(id, count);
        assert_eq!(hash, expected);
    });
}

/// #655. All dimensions without opposite changes on the two axes, one transfer
/// per tuple, indexed in logical row order.
#[test]
fn nonmixed_mono_halftone() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut next = mono_sequence();
        let mut hash = 0u32;
        let mut cases = 0;
        let mut count = 0;
        for sw in 1..=12 {
            for sh in 1..=12 {
                for w in 1..=12 {
                    for h in 1..=12 {
                        if (sw - w) * (sh - h) < 0 {
                            continue;
                        }
                        cases += 1;
                        mono_case((1, false), &mut next, [sw, sh, w, h], cases, &mut hash, &mut count);
                    }
                }
            }
        }
        assert_eq!(cases, 12024);
        assert_eq!(count, 548912);
        assert_eq!(hash, 0x231e8f96);
    });
}

/// #655, Windows x86. The C probe alternates top-down and bottom-up
/// memory for each DIB. Fold every output bit in logical row order.
#[test]
fn small_mono_halftone() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut next = mono_sequence();
        let mut hash = 0u32;
        let mut count = 0;
        for i in 0..4096 {
            let [sw, sh, w, h] = loop {
                let dims @ [a, b, c, d] = std::array::from_fn(|_| 1 + i32::try_from(next() % 12).unwrap());
                if (a - c) * (b - d) >= 0 {
                    break dims;
                }
            };
            mono_case((1, false), &mut next, [sw, sh, w, h], i, &mut hash, &mut count);
        }
        assert_eq!(count, 186834);
        assert_eq!(hash, 0x7a2f47c4);
    });
}

#[test]
fn small_16_enlargements() {
    small_enlargements(16, 16, false, [0xfedbb7e8, 0xb311821d, 0xda2dc400, 0xe23582a5]);
}

#[test]
fn small_8_enlargements() {
    small_enlargements(8, 8, false, [0x519787cd, 0x96d3c540, 0x9a09fa5c, 0x3ced7aab]);
}

#[test]
fn small_8_to_16_enlargements() {
    small_enlargements(8, 16, false, [0x64ab2801, 0x119780b5, 0x13bf7595, 0xb0cc5f90]);
    small_enlargements(8, 16, true, [0x2f9b8184, 0x49ceecf7, 0xf35a11c2, 0xfed622f7]);
}

/// Windows x86 #655. Fold active bytes in DIB order, with a new seed
/// per size tuple. Source format varies more slowly than destination.
fn small_enlargements(input: u32, output: u32, checker: bool, hashes: [u32; 4]) {
    let bytes = usize::try_from(output / 8).unwrap();
    let palette = |bits, custom| match bits {
        16 => Vec::new(),
        8 if custom => (0..256).map(|i| (i * 0x1379b1) & 0xffffff).collect(),
        8 => kikizake::model::gdi::default_palette(8),
        _ => panic!("unexpected depth"),
    };
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut seed = 0u32;
        let formats = [(false, false), (false, true), (true, false), (true, true)];
        for ((source, dest), expected) in zip_eq(formats, hashes) {
            let mut hash = 0u32;
            let mut g = Gdi::new();
            let mut dst = Slot::new(Surf::new(32, 32, output, output == 16 && dest, true, palette(output, dest)));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            g.slots[1] = Some(Slot::new(Surf::new(32, 32, input, input == 16 && source, true, palette(input, source))));
            for sw in 1..=12 {
                for sh in 1..=12 {
                    for w in sw..=12 {
                        for h in sh..=12 {
                            if (w, h) == (sw, sh) {
                                continue;
                            }
                            seed += 1;
                            let mut rng = kikizake::rng::XorShift32::new(seed);
                            for row in &mut g.slots[1].as_mut().unwrap().s.rows {
                                for byte in row {
                                    *byte = rng.next().to_le_bytes()[0];
                                }
                            }
                            if checker && sw >= 2 && sh >= 2 {
                                let src = &mut g.slots[1].as_mut().unwrap().s;
                                let x = (sw - 2) / 2;
                                let y = (sh - 2) / 2;
                                src.set(x, y, 193);
                                src.set(x + 1, y + 1, 193);
                                src.set(x + 1, y, 225);
                                src.set(x, y + 1, 225);
                            }
                            for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                                row.fill(0);
                            }
                            assert!(g.stretch(0, 0, 0, w, h, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
                            let image = &g.slots[0].as_ref().unwrap().s;
                            for y in 0..h {
                                for x in 0..w {
                                    for byte in image.get(x, y).to_le_bytes().into_iter().take(bytes) {
                                        hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(hash, expected, "{input} {output} {source} {dest} {checker}");
        }
        assert_eq!(seed, 23760);
    });
}

#[test]
fn small_16_checker() {
    small_checker(16, 1025, 0x19e63551);
}

/// Windows x86 #655. Top-down DIBs, 32-byte stride, complete palettes.
/// Hash the active indices in row order over every mixed extent through 12.
#[test]
fn small_mixed_index8() {
    check_index_mixed(8, 8, [
        [0x505639fc, 0xb1667d99, 0x4cd15773, 0xbf278fbe],
        [0x0815a2b5, 0x9a992d5f, 0x932df195, 0x21ba8bbd],
    ]);
}

#[test]
fn small_mixed_8_to_16() {
    check_index_mixed(8, 16, [
        [0x4e8aca6b, 0xf1801273, 0xbb0c3a20, 0x71e27ebd],
        [0x8abe4886, 0x085cced2, 0x531e6d8a, 0xd775da68],
    ]);
}

#[test]
fn small_mixed_16_to_8() {
    check_index_mixed(16, 8, [
        [0xbf7bbe5b, 0x44475a6d, 0xccacb872, 0x9af2c794],
        [0x86de6997, 0x6db2329f, 0xed98a82d, 0x1a4131fe],
    ]);
}

fn check_index_mixed(input: u32, bits: u32, expected_by_input: [[u32; 4]; 2]) {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    let palette = |custom| if custom {
        (0..256).map(|i| (i * 0x1379b1) & 0xffffff).collect()
    } else {
        kikizake::model::gdi::default_palette(8)
    };
    ctx.evaluate(|| {
        for (checked, hashes) in zip_eq([false, true], expected_by_input) {
            let mut seed = 0u32;
            let pairs = [(false, false), (false, true), (true, false), (true, true)];
            for ((source, dest), expected) in zip_eq(pairs, hashes) {
                let mut hash = 0u32;
                let mut g = Gdi::new();
                let colors = if bits == 8 { palette(dest) } else { Vec::new() };
                let mut dst = Slot::new(Surf::new(32, 32, bits, bits == 16 && dest, true, colors));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                let colors = if input == 8 { palette(source) } else { Vec::new() };
                g.slots[1] = Some(Slot::new(Surf::new(32, 32, input, input == 16 && source, true, colors)));
                for sw in 1..=12 {
                    for sh in 1..=12 {
                        for w in 1..=12 {
                            for h in 1..=12 {
                                if (w - sw) * (h - sh) >= 0 {
                                    continue;
                                }
                                seed += 1;
                                let mut rng = kikizake::rng::XorShift32::new(seed);
                                let src = &mut g.slots[1].as_mut().unwrap().s;
                                for byte in src.rows.iter_mut().flatten() {
                                    *byte = rng.next().to_le_bytes()[0];
                                }
                                if checked && sw >= 2 && sh >= 2 {
                                    let x = (sw - 2) / 2;
                                    let y = (sh - 2) / 2;
                                    for j in y..y + 2 {
                                        for i in x..x + 2 {
                                            let value = match input {
                                                8 if i - x == j - y => 193,
                                                8 => 225,
                                                16 if (i + j) % 2 == 0 => (seed * 391) & 65535,
                                                16 => (seed * 113) & 65535,
                                                _ => panic!("unexpected depth"),
                                            };
                                            src.set(i, j, value);
                                        }
                                    }
                                }
                                for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                                    row.fill(0);
                                }
                                assert!(g.stretch(0, 0, 0, w, h, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
                                let image = &g.slots[0].as_ref().unwrap().s;
                                for y in 0..h {
                                    for x in 0..w {
                                        let bytes = image.get(x, y).to_le_bytes();
                                        for byte in bytes.into_iter().take(usize::try_from(bits / 8).unwrap()) {
                                            hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                assert_eq!(hash, expected, "{source} {dest} {checked}");
            }
            assert_eq!(seed, 34848);
        }
    });
}

#[test]
fn small_8_checker() {
    small_checker(8, 1, 0x8a945c39);
}

fn small_checker(bits: u32, first: u32, expected: u32) {
    let surface = || Surf::new(32, 32, bits, false, true, kikizake::model::gdi::default_palette(bits));
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut hash = 0u32;
        let mut g = Gdi::new();
        let mut dst = Slot::new(surface());
        dst.mode = 4;
        g.slots[0] = Some(dst);
        for seed in first..first + 1024 {
            let mut src = surface();
            let mut rng = kikizake::rng::XorShift32::new(seed);
            for row in &mut src.rows {
                for byte in row {
                    *byte = rng.next().to_le_bytes()[0];
                }
            }
            for y in 3..5 {
                for x in 3..5 {
                    src.set(x, y, seed * if (x + y) % 2 == 1 { 113 } else { 391 });
                }
            }
            g.slots[1] = Some(Slot::new(src));
            assert!(g.stretch(0, 0, 0, 12, 12, 1, 0, 0, 8, 8, 0xcc0020).unwrap());
            let image = &g.slots[0].as_ref().unwrap().s;
            for row in image.rows.iter().take(12) {
                for &value in row.iter().take(12 * usize::try_from(bits / 8).unwrap()) {
                    hash = hash.wrapping_mul(31).wrapping_add(u32::from(value));
                }
            }
        }
        assert_eq!(hash, expected);
    });
}

/// Windows x86 #655. For each format pair in order, all positive strict
/// two-axis reductions through 12. Fold the visible bytes in DIB order.
#[test]
fn small_16_reductions() {
    small_reductions(16, false, [0x8900b907, 0xf0ae9723, 0x5cc87cd5, 0xa6df9abe]);
}

#[test]
fn small_8_reductions() {
    small_reductions(8, false, [0xc678eec1, 0xe20cd956, 0x574ad50a, 0xbd3e4511]);
}

#[test]
fn small_8_reduction_checker() {
    small_reductions(8, true, [0x3a6798d8, 0xfa1c92f3, 0xbe85c9ac, 0xb8364162]);
}

#[test]
fn small_16_reduction_checker() {
    small_reductions(16, true, [0xe9e0d1f8, 0x4c11ca84, 0xc6bda86a, 0x9e2e29c4]);
}

fn small_reductions(bits: u32, checked: bool, hashes: [u32; 4]) {
    let bytes = usize::try_from(bits / 8).unwrap();
    let palette = |custom| match bits {
        16 => Vec::new(),
        8 if custom => (0..256).map(|i| (i * 0x1379b1) & 0xffffff).collect(),
        8 => kikizake::model::gdi::default_palette(8),
        _ => panic!("unexpected depth"),
    };
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        let mut seed = 0u32;
        let pairs = [(false, false), (false, true), (true, false), (true, true)];
        for ((source, dest), expected) in zip_eq(pairs, hashes) {
            let mut hash = 0u32;
            let mut g = Gdi::new();
            let mut dst = Slot::new(Surf::new(32, 32, bits, bits == 16 && dest, true, palette(dest)));
            dst.mode = 4;
            g.slots[0] = Some(dst);
            g.slots[1] = Some(Slot::new(Surf::new(32, 32, bits, bits == 16 && source, true, palette(source))));
            for sw in 2..=12 {
                for sh in 2..=12 {
                    for w in 1..sw {
                        for h in 1..sh {
                            seed += 1;
                            let mut rng = kikizake::rng::XorShift32::new(seed);
                            for byte in g.slots[1].as_mut().unwrap().s.rows.iter_mut().flatten() {
                                *byte = rng.next().to_le_bytes()[0];
                            }
                            if checked {
                                let src = &mut g.slots[1].as_mut().unwrap().s;
                                let x = (sw - 2) / 2;
                                let y = (sh - 2) / 2;
                                for j in y..y + 2 {
                                    for i in x..x + 2 {
                                        let value = match (bits, (i + j) % 2) {
                                            (8, _) if i - x == j - y => 193,
                                            (8, _) => 225,
                                            (16, 0) => (seed * 391) & 65535,
                                            (16, _) => (seed * 113) & 65535,
                                            _ => panic!("unexpected depth"),
                                        };
                                        src.set(i, j, value);
                                    }
                                }
                            }
                            for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                                row.fill(0);
                            }
                            assert!(g.stretch(0, 0, 0, w, h, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
                            let image = &g.slots[0].as_ref().unwrap().s;
                            for y in 0..h {
                                for x in 0..w {
                                    for byte in image.get(x, y).to_le_bytes().into_iter().take(bytes) {
                                        hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(hash, expected, "{source} {dest}");
        }
        assert_eq!(seed, 17424);
    });
}

/// Windows x86 #655. RGB555 and RGB565 to a 32 bpp DIB filled with 0xf7.
/// Include all four destination bytes, including the high byte, in the fold.
#[test]
fn small_16_to_32_reductions() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        for (checked, hashes) in [
            (false, [0x26491bc1u32, 0x80cc18cf]),
            (true, [0x0a6ad410, 0x262ae09e]),
        ] {
            let mut seed = 0u32;
            let pairs = [false, true];
            for (source, expected) in zip_eq(pairs, hashes) {
                let mut hash = 0u32;
                let mut g = Gdi::new();
                let mut dst = Slot::new(Surf::new(32, 32, 32, false, true, Vec::new()));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                g.slots[1] = Some(Slot::new(Surf::new(32, 32, 16, source, true, Vec::new())));
                for sw in 2..=12 {
                    for sh in 2..=12 {
                        for w in 1..sw {
                            for h in 1..sh {
                                seed += 1;
                                let mut rng = kikizake::rng::XorShift32::new(seed);
                                for byte in g.slots[1].as_mut().unwrap().s.rows.iter_mut().flatten() {
                                    *byte = rng.next().to_le_bytes()[0];
                                }
                                if checked {
                                    let src = &mut g.slots[1].as_mut().unwrap().s;
                                    let x = (sw - 2) / 2;
                                    let y = (sh - 2) / 2;
                                    for j in y..y + 2 {
                                        for i in x..x + 2 {
                                            let factor = if (i + j) % 2 == 0 { 391 } else { 113 };
                                            let value = (seed * factor) & 65535;
                                            src.set(i, j, value);
                                        }
                                    }
                                }
                                for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                                    row.fill(0xf7);
                                }
                                assert!(g.stretch(0, 0, 0, w, h, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
                                let image = &g.slots[0].as_ref().unwrap().s;
                                for y in 0..h {
                                    for x in 0..w {
                                        for byte in image.get(x, y).to_le_bytes() {
                                            hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                assert_eq!(hash, expected, "{source} {checked}");
            }
            assert_eq!(seed, 8712);
        }
    });
}

/// x86 #655. The three equal differences of 5958 in the second impulse
/// together reach a byte boundary that rounding each direction misses.
#[test]
fn two_axis_reduction_rounding() {
    let mut g = Gdi::new();
    for (sh, h, x, y, blue, expected) in [
        (7, 5, 1, 5, 5, &[0, 0, 0, 0, 0, 0, 1, 1, 0, 0][..]),
        (11, 4, 0, 3, 3, &[0, 0, 1, 0, 0, 0, 0, 0]),
    ] {
        let mut src = Surf::new(32, 32, 32, false, true, Vec::new());
        src.set(x, y, blue);
        g.slots[1] = Some(Slot::new(src));
        let mut dst = Slot::new(Surf::new(32, 32, 32, false, true, Vec::new()));
        dst.mode = 4;
        g.slots[0] = Some(dst);
        assert!(g.stretch(0, 0, 0, 2, h, 1, 0, 0, 3, sh, 0xcc0020).unwrap());
        let image = &g.slots[0].as_ref().unwrap().s;
        let pixels: Vec<_> = (0..2 * h).map(|i| image.get(i % 2, i / 2)).collect();
        assert_eq!(pixels, expected);
    }

    let mut packed = Surf::new(32, 32, 16, false, true, Vec::new());
    let mut state = 2778u32;
    for byte in packed.rows.iter_mut().flatten() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *byte = state.to_le_bytes()[0];
    }
    // Repeat the RGB555 probe with the channels expanded to a 32 bpp DIB.
    let mut src = Surf::new(32, 32, 32, false, true, Vec::new());
    for y in 0..32 {
        for x in 0..32 {
            let v = packed.get(x, y);
            src.set(x, y, ((v & 31) << 3) | ((v & 0x3e0) << 6) | ((v & 0x7c00) << 9));
        }
    }
    g.slots[1] = Some(Slot::new(src));
    for (bits, pixel, expected) in [(32, 0x9981ce, 0x8560c208u32), (16, 0x9c39, 0x2f029637)] {
        let mut dst = Slot::new(Surf::new(32, 32, bits, bits == 16, true, Vec::new()));
        dst.mode = 4;
        g.slots[0] = Some(dst);
        assert!(g.stretch(0, 0, 0, 13, 11, 1, 0, 0, 19, 15, 0xcc0020).unwrap());
        let image = &g.slots[0].as_ref().unwrap().s;
        assert_eq!(image.get(7, 1), pixel);
        let mut hash = 0u32;
        for y in 0..11 {
            for x in 0..13 {
                hash = hash.wrapping_mul(31).wrapping_add(image.get(x, y));
            }
        }
        assert_eq!(hash, expected);
    }
}

/// x86 #655. Fold all 32 rows in picture order. Each block of dimensions
/// starts with seed one. The second run forces a red/blue checker.
#[test]
fn color16_to_mono_halftone() {
    use kikizake::model::{Fitted, ModelContext};
    use kikizake::model::gdi::default_palette;
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        #[derive(Clone, Copy, Debug)]
        enum Scale { Grow, Mixed, ReduceBoth, ReduceOne }
        use Scale::*;
        for (scale, count, hashes) in [
            (Grow, 5940, [0xa48430f6u32, 0xe91ac3e2, 0xb3dd33e1, 0xbf149829]),
            (Mixed, 8712, [0x12f7f28f, 0x29b35fa8, 0xc46978a0, 0x6e8f3824]),
            (ReduceBoth, 4356, [0x4aec6610, 0x276ec5c9, 0x2f70c1c2, 0xec800e8d]),
            (ReduceOne, 1584, [0xe16ddc64, 0xbb344fec, 0x78e00296, 0xcec6de60]),
        ] {
            for (kind, want) in hashes.into_iter().enumerate() {
                let green6 = kind >= 2;
                let checker = kind % 2 == 1;
                let mut g = Gdi::new();
                let mut dst = Slot::new(Surf::new(32, 32, 1, false, !checker, default_palette(1)));
                dst.mode = 4;
                g.slots[0] = Some(dst);
                let mut seed = 0u32;
                let mut hash = 0u32;
                for sw in 1..=12 {
                    for sh in 1..=12 {
                        for w in 1..=12 {
                            for h in 1..=12 {
                                let selected = match scale {
                                    Grow => w >= sw && h >= sh && (w, h) != (sw, sh),
                                    Mixed => (w - sw) * (h - sh) < 0,
                                    ReduceBoth => w < sw && h < sh,
                                    ReduceOne => (w < sw && h == sh) || (w == sw && h < sh),
                                };
                                if !selected {
                                    continue;
                                }
                                seed += 1;
                                let mut rng = kikizake::rng::XorShift32::new(seed);
                                let mut src = Surf::new(sw, sh, 16, green6, !checker, Vec::new());
                                for y in 0..sh {
                                    for x in 0..sw {
                                        let mut v = rng.next() & 0xffff;
                                        if checker && (sw / 2 - 1..=sw / 2).contains(&x)
                                            && (sh / 2 - 1..=sh / 2).contains(&y)
                                        {
                                            v = if (x ^ y) & 1 != 0 { 31 } else if green6 { 0xf800 } else { 0x7c00 };
                                        }
                                        src.set(x, y, v);
                                    }
                                }
                                g.slots[1] = Some(Slot::new(src));
                                let dx = i32::try_from(rng.next() & 15).unwrap();
                                let dy = i32::try_from(rng.next() & 15).unwrap();
                                for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                                    row.fill(0xa5);
                                }
                                assert!(g.stretch(0, dx, dy, w, h, 1, 0, 0, sw, sh, 0xcc0020).unwrap());
                                for &byte in g.slots[0].as_ref().unwrap().s.rows.iter().flatten() {
                                    hash = hash.wrapping_mul(31).wrapping_add(u32::from(byte));
                                }
                            }
                        }
                    }
                }
                assert_eq!(seed, count);
                assert_eq!(hash, want, "{scale:?} {kind}");
            }
        }
    });
}

#[derive(Clone, Copy, Debug)]
enum StretchFormat { Rgb555, Rgb565, Rgb24, Rgb32, Cube, Custom, OneBit, FourBit }
fn stretch_surface(format: StretchFormat, w: i32, h: i32) -> Surf {
    use StretchFormat::*;
    let depth = match format {
        Rgb555 | Rgb565 => 16, Rgb24 => 24, Rgb32 => 32, Cube | Custom => 8, OneBit => 1, FourBit => 4,
    };
    let palette = match format {
        Cube => kikizake::model::gdi::default_palette(8),
        Custom | OneBit | FourBit => (0..(1u32 << depth)).map(|i| (i * 0x1379b1) & 0xffffff).collect(),
        Rgb555 | Rgb565 | Rgb24 | Rgb32 => Vec::new(),
    };
    Surf::new(w, h, depth, matches!(format, Rgb565), true, palette)
}

#[test]
fn large_halftone_extended_formats() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        // Windows x86 CP932, separate top-down DIBs, brush origin (0,0).
        // Hash visible bytes in row order, excluding DWORD padding.
        use StretchFormat::{Rgb555, Rgb565, Rgb24, Rgb32, Cube, Custom, OneBit, FourBit};
        for (input, output, expected, clipped, center, tiles) in [
            (Rgb555, Rgb555, Some(0x0d415182), 0x994bb8db, 0xe06947f6, 0x7fe51ad7),
            (Rgb555, Rgb565, Some(0x5f9f83e4), 0x5e2449f4, 0x94054264, 0x724ac729),
            (Rgb565, Rgb555, Some(0xaa8777e2), 0x1dcbb40b, 0x71a3a0de, 0x3ef466d6),
            (Rgb565, Rgb565, Some(0x97fcb4b8), 0x79a0d740, 0x20321311, 0x0856c785),
            (Rgb555, Rgb24, Some(0xbad9d560), 0x63deb480, 0xef9c4990, 0x858decc7),
            (Rgb565, Rgb24, Some(0xb1f70dc8), 0xd3b27904, 0x99375564, 0xd297f458),
            (Rgb555, Rgb32, Some(0x4d5083e6), 0x39f76510, 0x605b1aa0, 0x726989ed),
            (Rgb565, Rgb32, Some(0x46b1ff68), 0x3822f2c4, 0xcfe9f6b4, 0xcbe6d460),
            (Rgb24, Rgb555, Some(0x79819f17), 0x2e8b65ba, 0x7955d138, 0xa665f596),
            (Rgb24, Rgb565, Some(0x414c78f4), 0xb5b3123f, 0x6d3481ad, 0xf3247b65),
            (Rgb24, Rgb24, Some(0x7d396434), 0x32b547b5, 0xf15106eb, 0x94641401),
            (Rgb24, Rgb32, Some(0xa91997d6), 0xa7a9c08d, 0x2074a4eb, 0x0fac66bb),
            (Rgb32, Rgb555, Some(0x79819f17), 0x2e8b65ba, 0x7955d138, 0xa665f596),
            (Rgb32, Rgb565, Some(0x414c78f4), 0xb5b3123f, 0x6d3481ad, 0xf3247b65),
            (Rgb32, Rgb24, Some(0x7d396434), 0x32b547b5, 0xf15106eb, 0x94641401),
            (Rgb32, Rgb32, Some(0xa91997d6), 0xa7a9c08d, 0x2074a4eb, 0x0fac66bb),
            (Cube, Rgb555, None, 0x33cd165c, 0xb53a498a, 0x7db3988c),
            (Cube, Rgb565, None, 0x4571ae3d, 0xabfaa2fd, 0x1b50d95e),
            (Cube, Rgb24, None, 0x2c93b3ff, 0xde5ce3ff, 0xa5f0b6ab),
            (Cube, Rgb32, None, 0x1cb96d81, 0x52a5d2bb, 0xa9dabd7d),
            (Custom, Rgb555, None, 0x83ed79d0, 0x20b793e9, 0xcd480978),
            (Custom, Rgb565, None, 0xb1335415, 0x73189af1, 0xb41e6ba0),
            (Custom, Rgb24, None, 0x4a1064eb, 0x14290499, 0x3907b74d),
            (Custom, Rgb32, None, 0x21296b3d, 0x613d5d99, 0xe5186e51),
            (Rgb555, Cube, None, 0xbbd3c1b6, 0x228c970b, 0x8834713c),
            (Rgb565, Cube, None, 0xa2d952fe, 0xfd66059d, 0x943b22c3),
            (Rgb24, Cube, None, 0xbea8bf25, 0x4431797b, 0xf969a58d),
            (Rgb32, Cube, None, 0xbea8bf25, 0x4431797b, 0xf969a58d),
            (Rgb555, Custom, None, 0x87ea5a55, 0x40c24e9f, 0x2d0af7c4),
            (Rgb565, Custom, None, 0x8652edf3, 0x9360649b, 0xa5809b53),
            (Rgb24, Custom, None, 0x89dbb739, 0x1b1beab4, 0xc2eb8c32),
            (Rgb32, Custom, None, 0x89dbb739, 0x1b1beab4, 0xc2eb8c32),
            (Cube, Cube, None, 0x29722ca0, 0x14e2efa5, 0x2d7deff1),
            (Cube, Custom, None, 0x60f13473, 0xeaa72108, 0x310109fb),
            (Custom, Cube, None, 0x76913cff, 0x9d0409f5, 0xf40abbe2),
            (Custom, Custom, None, 0x2e6b0392, 0x35ebf0f7, 0x494dadbd),
            (OneBit, Rgb555, None, 0x74332b0c, 0x816e240a, 0x49793078),
            (OneBit, Rgb565, None, 0x03d51ba5, 0xda40cf1c, 0xc8b90167),
            (OneBit, Rgb24, None, 0xab885d30, 0x5a490bb9, 0x0b3a1161),
            (OneBit, Rgb32, None, 0x768b767c, 0x726cb25f, 0x83af6ebb),
            (OneBit, Cube, None, 0x6d875c96, 0xb03655d6, 0x3c385735),
            (FourBit, Rgb555, None, 0x899c9888, 0xc1a414ef, 0xffd607dd),
            (FourBit, Rgb565, None, 0x18ed7c8f, 0x0a463fb6, 0x0261c240),
            (FourBit, Rgb24, None, 0xe4b69bef, 0x1102f861, 0x26e94ff1),
            (FourBit, Rgb32, None, 0xad902ebd, 0x22b21ab5, 0xc4779095),
            (FourBit, Cube, None, 0xc07bfce8, 0xd4386ab4, 0x37e2a965),
        ] {
            let mut hash = 0_u32;
            let mut both = 0_u32;
            let mut middle = 0_u32;
            let mut corners = 0_u32;
            for stripes in [false, true] {
                let mut src = stretch_surface(input, 49, 48);
                let mut seed = 123_u32;
                for y in 0..48 {
                    for x in 0..49 {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let pixel = if stripes { if x % 7 < 3 { 0 } else { 0x7fffff } } else { seed >> 8 };
                        let mask = match input {
                            OneBit => 1, FourBit => 15, Rgb555 => 32767,
                            Cube | Custom => 255, Rgb565 => 65535, Rgb24 | Rgb32 => 0xffffff,
                        };
                        src.set(x, y, pixel & mask);
                    }
                }
                let apply = |w: i32, h: i32, fx, fy, (width, height, pos): (i32, i32, i32), digest: &mut u32| {
                    let mut g = Gdi::new();
                    let mut dst = Slot::new(stretch_surface(output, width, height));
                    dst.mode = 4;
                    g.slots[0] = Some(dst);
                    g.slots[1] = Some(Slot::new(src.clone()));
                    let (sx, sw) = if fx { (48, -49) } else { (0, 49) };
                    let (sy, sh) = if fy { (47, -48) } else { (0, 48) };
                    let dx = (width - w) * pos / 2;
                    let dy = (height - h) * pos / 2;
                    assert!(g.stretch(0, dx, dy, w, h, 1, sx, sy, sw, sh, 0xcc0020).unwrap());
                    let image = g.slots[0].take().unwrap().s;
                    for y in 0..height {
                        for x in 0..width {
                            for byte in image.get(x, y).to_le_bytes().into_iter().take(usize::try_from(image.bpp / 8).unwrap()) {
                                *digest = digest.wrapping_mul(31).wrapping_add(u32::from(byte));
                            }
                        }
                    }
                };
                if expected.is_some() {
                    for vertical in [false, true] {
                        for (ratio, extra) in [(8, 0), (8, 1), (12, 0), (16, 0)] {
                            let (w, h) = if vertical { (49, 48 * ratio + extra) } else { (49 * ratio + extra, 48) };
                            for flip in [false, true] {
                                apply(w, h, flip, false, (w, h, 0), &mut hash);
                            }
                        }
                    }
                }
                for vertical in [false, true] {
                    for (ratio, extra) in [(16, 0), (16, 1), (24, 0), (32, 0)] {
                        let (w, h) = if vertical { (49, 48 * ratio + extra) } else { (49 * ratio + extra, 48) };
                        for flip in [false, true] {
                            apply(w, h, flip, false, (48, 48, 1), &mut middle);
                        }
                    }
                }
                for (w, h, fx, fy) in [(785, 769, false, false), (833, 1488, true, false),
                    (1519, 816, false, true), (1568, 1536, true, true)] {
                    for pos in 0..=2 {
                        apply(w, h, fx, fy, (48, 48, pos), &mut corners);
                    }
                }
                // Clip a two-axis stretch to the top left of a 48 x 48 DIB.
                apply(393, 385, false, false, (48, 48, 0), &mut both);
                apply(441, 528, true, false, (48, 48, 0), &mut both);
                apply(539, 432, false, true, (48, 48, 0), &mut both);
                apply(784, 768, true, true, (48, 48, 0), &mut both);
            }
            assert_eq!(middle, center, "center {input:?} to {output:?}");
            assert_eq!(corners, tiles, "tiles {input:?} to {output:?}");
            assert_eq!(both, clipped, "both axes {input:?} to {output:?}");
            if let Some(want) = expected {
                assert_eq!(hash, want, "{input:?} to {output:?}");
            }
        }
    });
}

/// Windows x86, CP932, #655. Hash each visible row without stride padding.
/// Quantizing an already mirrored RGB row differs from reversing 16-bit words.
#[test]
fn mixed_color_reflections() {
    use kikizake::model::{Fitted, ModelContext};
    let ctx = ModelContext { arch: 32, cpu: None, fitted: Fitted::Withheld };
    ctx.evaluate(|| {
        use StretchFormat::{Rgb555, Rgb565, Rgb24, Rgb32, Cube, Custom, OneBit, FourBit};
        let axis = |n: i32, reverse| if reverse { (n - 1, -n) } else { (0, n) };
        for (input, output, want) in [
            (Rgb555, Rgb555, 0x31f1b16f), (Rgb565, Rgb555, 0xe3d44d19),
            (Rgb24, Rgb555, 0x22ca1c27), (Rgb32, Rgb555, 0x22ca1c27),
            (Rgb555, Rgb565, 0x2459f4af), (Rgb565, Rgb565, 0x830c5eb9),
            (Rgb24, Rgb565, 0x80c603e7), (Rgb32, Rgb565, 0x80c603e7),
            (Rgb555, Rgb24, 0x009f4200), (Rgb565, Rgb24, 0x0349e5c0),
            (Rgb24, Rgb24, 0x9ccb5200), (Rgb32, Rgb24, 0x9ccb5200),
            (Rgb555, Rgb32, 0x009f4200), (Rgb565, Rgb32, 0x0349e5c0),
            (Rgb24, Rgb32, 0x9ccb5200), (Rgb32, Rgb32, 0x9ccb5200),
            (OneBit, Rgb32, 0x664c8f80), (FourBit, Rgb32, 0x1f33f580),
            (Cube, Rgb32, 0xf12ad4c0), (Custom, Rgb32, 0x86828c80),
            (Rgb32, FourBit, 0x5c1a8ef2), (Rgb32, Cube, 0x6acd2a88),
            (Rgb32, Custom, 0x03fa77b4),
        ] {
            let mut hash = 0u32;
            for stripes in [false, true] {
                let mut src = stretch_surface(input, 49, 48);
                let mut seed = 123u32;
                for y in 0..48 {
                    for x in 0..49 {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let v = if stripes { if x % 7 < 3 { 0 } else { 0x7fffff } } else { seed >> 8 };
                        src.set(x, y, if matches!(input, Rgb555) { v & 32767 } else { v });
                    }
                }
                for (w, h) in [(98, 24), (98, 32), (98, 36), (24, 96), (32, 96), (37, 96)] {
                    let draw = |source: u8, target: u8| {
                        let mut g = Gdi::new();
                        let mut dst = Slot::new(stretch_surface(output, w, h));
                        dst.mode = 4;
                        g.slots[0] = Some(dst);
                        g.slots[1] = Some(Slot::new(src.clone()));
                        let (sx, sw) = axis(49, source & 1 != 0);
                        let (sy, sh) = axis(48, source & 2 != 0);
                        let (dx, dw) = axis(w, target & 1 != 0);
                        let (dy, dh) = axis(h, target & 2 != 0);
                        assert!(g.stretch(0, dx, dy, dw, dh, 1, sx, sy, sw, sh, 0xcc0020).unwrap());
                        g.slots[0].take().unwrap().s
                    };
                    let base = draw(0, 0);
                    for flip in 0..4 {
                        let image = draw(flip, 0);
                        let dest = draw(0, flip);
                        let cancel = draw(flip, flip);
                        for y in 0..h {
                            for x in 0..w {
                                let pixel = image.get(x, y);
                                assert_eq!(dest.get(x, y), pixel);
                                assert_eq!(cancel.get(x, y), base.get(x, y));
                                hash = hash.wrapping_mul(31).wrapping_add(pixel);
                            }
                        }
                    }
                }
            }
            assert_eq!(hash, want, "{input:?} to {output:?}");
        }
    });
}
