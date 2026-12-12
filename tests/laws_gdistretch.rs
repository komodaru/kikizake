//! A row of one-hot words makes the chosen source pixels visible in each
//! destination word. Derive sample positions by crossing source edges.
use kikizake::model::gdi::{Gdi, Slot, Surf};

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
