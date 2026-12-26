//! A row of one-hot words makes the chosen source pixels visible in each
//! destination word. Derive sample positions by crossing source edges.
use kikizake::model::gdi::{Gdi, Slot, Surf};
use pairs::zip_eq;

mod casefile;
mod pairs;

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
