//! Independent byte arithmetic and scan conversion on finite pixel grids.
use kikizake::model::{
    gdi::{Slot, Surf},
    gdiblend::{Grad, Vert, alpha, gradient},
};

fn rounded(x: u32) -> u32 {
    x / 255 + u32::from(x % 255 >= 128)
}

/// Every pair of byte alphas, every source intensity including non-premultiplied
/// colors, and complementary destination intensities. Carry crosses byte lanes.
#[test]
fn packed_alpha_carries() {
    for sa in 0..=255u32 {
        for a in 0..=255u32 {
            let opacity = rounded(sa * a);
            for v in 0..=255u8 {
                let src = [v, !v, v, sa as u8];
                let dst = [!v, v, 255, 127];
                let mut expected = [0u8; 4];
                let mut carry = 0;
                for i in 0..4 {
                    let s = u32::from(src[i]) * a;
                    let d = u32::from(dst[i]) * (255 - opacity);
                    let sum = if sa == 255 { rounded(s + d) } else { rounded(s) + rounded(d) } + carry;
                    carry = sum / 256;
                    expected[i] = sum.to_le_bytes()[0];
                }
                let actual = alpha(u32::from_le_bytes(src), u32::from_le_bytes(dst), a, true);
                assert_eq!(actual.to_le_bytes(), expected, "sa={sa}, a={a}, v={v}");
            }
        }
    }
}

fn canvas() -> Slot {
    Slot::new(Surf::new(8, 8, 32, false, true, Vec::new()))
}

/// Every positive extent through 8, both axes, both vertex orders, every
/// starting high byte. Increment a fixed-point accumulator at each step.
#[test]
fn rectangle_ramps() {
    for n in 1..=8 {
        for high in 0..=255i64 {
            let start = high * 256 + 255;
            let end = 65535 - start;
            let a = Vert { x: 0, y: 0, c: [start; 4] };
            let b = Vert { x: n, y: n, c: [end; 4] };
            for mode in [Grad::H, Grad::V] {
                for pair in [[a, b], [b, a]] {
                    let mut d = canvas();
                    assert!(gradient(&mut d, mode, [pair[0], pair[1], Vert::default()]).unwrap());
                    let mut acc = start * i64::from(n);
                    for i in 0..n {
                        let byte = u8::try_from(acc / (256 * i64::from(n))).unwrap();
                        for j in 0..n {
                            let (x, y) = if mode == Grad::H { (i, j) } else { (j, i) };
                            assert_eq!(d.s.get(x, y), u32::from_le_bytes([byte; 4]));
                        }
                        acc += end - start;
                    }
                }
            }
        }
    }
}

/// For every byte boundary on right triangles of side 1..8, interpolate
/// between the two adjacent 16-bit values. Ties round up before truncation.
#[test]
fn triangle_half_steps() {
    for n in 1..=8 {
        for high in 1..=255i64 {
            let edge = [high * 256; 4];
            let a = Vert { x: 0, y: 0, c: [high * 256 - 1; 4] };
            let b = Vert { x: n, y: 0, c: edge };
            let c = Vert { x: 0, y: n, c: edge };
            for vertices in [[a, b, c], [b, a, c]] {
                let mut d = canvas();
                assert!(gradient(&mut d, Grad::Triangle, vertices).unwrap());
                for y in 0..n {
                    for x in 0..n {
                        let byte = if x + y >= n { 0 } else { high - i64::from(2 * (x + y) < n) };
                        assert_eq!(d.s.get(x, y), u32::from_le_bytes([byte as u8; 4]), "n={n} at {x},{y}");
                    }
                }
            }
        }
    }
}

/// Native x86 PlgBlt. Each letter is a source texel in row order from A.
/// The 2x2 subrectangle at (1,1) is GH/LM. Dots and padding retain 0xbd.
#[test]
fn plg_bgr() {
    use kikizake::case::{Op, tokens};
    use kikizake::model::{gdi::Gdi, gdiblend};

    for (points, pixels) in [
        ("2 2 5 2 1 5", "....... ....... ..GGH.. ..GGH.. ..LMM.. ......."),
        ("4 2 4 4 2 2", "....... ....... ..LG... ..MH... ....... ......."),
        ("1 1 5 1 1 5", "....... .GGHH.. .GGHH.. .LLMM.. .LLMM.. ......."),
        ("0 1 4 0 2 5", "....... GGGHH.. .GGHH.. .LLLMM. ..LLMM. ......."),
    ] {
        for (sb, db) in [(24, 32), (32, 24)] {
            for (st, dt) in [(false, false), (false, true), (true, false), (true, true)] {
                let mut src = Surf::new(5, 4, sb, false, st, Vec::new());
                for y in 0..4 {
                    for x in 0..5 {
                        src.set(x, y, 0x80000000 | (1 + x + 5 * y).unsigned_abs() * 0x080503);
                    }
                }
                let mut dst = Surf::new(7, 6, db, false, dt, Vec::new());
                for row in &mut dst.rows {
                    row.fill(0xbd);
                }
                let mut g = Gdi::default();
                g.slots[0] = Some(Slot::new(dst));
                g.slots[1] = Some(Slot::new(src));
                let op = Op { line: 1, tok: tokens(&format!("plgblt 0 {points} 1 1 1 2 2")) };
                let mut out = Vec::new();
                assert!(gdiblend::op(&mut g, &op, &mut out).unwrap());
                assert_eq!(out, ["ret 1"]);
                let expected: Vec<Vec<u8>> = pixels.split_whitespace().map(|line| {
                    let mut row = Vec::new();
                    for c in line.bytes() {
                        let color = if c == b'.' { 0xbdbdbdbd } else { u32::from(c - b'A' + 1) * 0x080503 };
                        row.extend(color.to_le_bytes().into_iter().take(if db == 24 { 3 } else { 4 }));
                    }
                    if db == 24 {
                        row.extend([0xbd; 3]);
                    }
                    row
                }).collect();
                assert_eq!(g.slots[0].as_ref().unwrap().s.rows, expected, "{points} {sb} {st} {dt}");
            }
        }
    }
}

/// Turn a 2x1 strip clockwise onto column 0. Vary one byte at a time,
/// keeping three unequal color components and a nonzero high byte.
#[test]
fn plg_bgr_byte_lanes() {
    use kikizake::case::{Op, tokens};
    use kikizake::model::{gdi::Gdi, gdiblend};

    let op = Op { line: 1, tok: tokens("plgblt 0 1 0 1 2 0 0 1 0 0 2 1") };
    for (sb, db) in [(24, 32), (32, 24)] {
        for lane in 0..sb / 8 {
            for value in 0..=255u32 {
                let shift = 8 * lane;
                let color = (0xab563412 & !(255 << shift)) | (value << shift);
                let mut src = Surf::new(2, 1, sb, false, true, Vec::new());
                src.set(0, 0, color);
                src.set(1, 0, !color);
                let mut dst = Surf::new(2, 2, db, false, true, Vec::new());
                for row in &mut dst.rows {
                    row.fill(0xff);
                }
                let mut g = Gdi::default();
                g.slots[0] = Some(Slot::new(dst));
                g.slots[1] = Some(Slot::new(src));
                let mut out = Vec::new();
                assert!(gdiblend::op(&mut g, &op, &mut out).unwrap());
                assert_eq!(out, ["ret 1"]);
                let dst = &g.slots[0].as_ref().unwrap().s;
                assert_eq!(dst.get(0, 0), color & 0xffffff);
                assert_eq!(dst.get(0, 1), !color & 0xffffff);
                for y in 0..2 {
                    assert_eq!(dst.get(1, y), if db == 24 { 0xffffff } else { 0xffffffff });
                }
            }
        }
    }
}

/// x86. The mask starts at bit 31, with the palette reversed. H, J, O
/// and Q identify the four set bits by source position in the 6x4 DIB.
#[test]
fn plg_mask_grid() {
    use kikizake::case::{Op, tokens};
    use kikizake::model::{gdi::Gdi, gdiblend};

    for (points, top, pixels) in [
        ("1 1 4 1 1 3", true, "....... .HJ.... ...Q... ....... ....... ......."),
        ("5 4 0 4 5 1", true, "....... ....... .Q.OO.. ..J..H. ..J..H. ......."),
        ("4 1 4 5 2 1", true, "....... ...H... ..O.... ...J... ..Q.... ......."),
        ("4 1 4 5 6 1", true, "....... ....H.. .....O. ....J.. .....Q. ......."),
        ("0 1 5 0 2 5", true, "....... HH.JJ.. .H..J.. ...O..Q ...OO.Q ......."),
        ("3 1 -5 -7 -6 3", false, "HH..... HHH.... ....... ....... ....... ......."),
        ("3 1 -5 -7 -6 3", true, "....... HHH.... ....... ....... ....... ......."),
        ("3 4 -5 12 -6 2", false, "....... ....... ....... ....... HHH.... ......."),
        ("3 4 -5 12 -6 2", true, "....... ....... ....... ....... HHH.... HH....."),
    ] {
        for (sb, db) in [(24, 24), (24, 32), (32, 24), (32, 32)] {
            let mut src = Surf::new(6, 4, sb, false, true, Vec::new());
            for y in 0..4 {
                for x in 0..6 {
                    src.set(x, y, 0x80000000 | (1 + x + 6 * y).unsigned_abs() * 0x080503);
                }
            }
            let mut dst = Surf::new(7, 6, db, false, top, Vec::new());
            for row in &mut dst.rows {
                row.fill(0xbd);
            }
            let mut mask = Surf::new(41, 4, 1, false, false, vec![0xffffff, 0]);
            for (x, y) in [(31, 1), (33, 1), (32, 2), (34, 2)] {
                mask.set(x, y, 1);
            }
            let mut g = Gdi::default();
            g.slots[0] = Some(Slot::new(dst));
            g.slots[1] = Some(Slot::new(src));
            g.slots[2] = Some(Slot::new(mask));
            let op = Op { line: 1, tok: tokens(&format!("plgblt 0 {points} 1 1 1 4 2 2 31 1")) };
            let mut out = Vec::new();
            assert!(gdiblend::op(&mut g, &op, &mut out).unwrap());
            assert_eq!(out, ["ret 1"]);
            let dst = &g.slots[0].as_ref().unwrap().s;
            for (y, line) in pixels.split_whitespace().enumerate() {
                for (x, c) in line.bytes().enumerate() {
                    let value = match c {
                        b'.' => if db == 24 { 0xbdbdbd } else { 0xbdbdbdbd },
                        _ => u32::from(c - b'A' + 1) * 0x080503 | if sb == 32 && db == 32 { 0x80000000 } else { 0 },
                    };
                    assert_eq!(dst.get(i32::try_from(x).unwrap(), i32::try_from(y).unwrap()), value, "{points} {top} {sb} {db} {x} {y}");
                }
            }
        }
    }
}

/// Place each source texel forward. Reflected unit cells end at the
/// anchor instead of starting there. Compare every destination byte.
#[test]
fn plg_quarter_turn_grid() {
    use kikizake::case::{Op, tokens};
    use kikizake::model::{gdi::Gdi, gdiblend};

    let color = |x: i32, y: i32| {
        let i = (1 + x + y * 11).unsigned_abs();
        (i * 0x345671 & 0xffffff) | ((0x80 + i) << 24)
    };
    for (sb, db, rgb565) in [(24, 24, false), (24, 32, false), (32, 24, false), (32, 32, false),
        (16, 24, false), (16, 32, false), (16, 24, true), (16, 32, true)] {
        for (st, dt) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut src = Surf::new(11, 9, sb, rgb565, st, Vec::new());
            for y in 0..9 {
                for x in 0..11 {
                    src.set(x, y, color(x, y));
                }
            }
            let mut blank = Surf::new(19, 21, db, false, dt, Vec::new());
            for row in &mut blank.rows {
                row.fill(0xbd);
            }
            let mut g = Gdi::default();
            g.slots[1] = Some(Slot::new(src));
            for w in 1..=9 {
                for h in 1..=7 {
                    for (x, y) in [(9, 10), (1, 1), (18, 20), (-1, -1), (20, 22)] {
                        for (ay, bx) in [(w, h), (-w, h), (w, -h), (-w, -h)] {
                            let mut expected = blank.clone();
                            for v in 0..h {
                                for u in 0..w {
                                    let dx = if bx < 0 { x - v - 1 } else { x + v };
                                    let dy = if ay < 0 { y - u - 1 } else { y + u };
                                    if (0..19).contains(&dx) && (0..21).contains(&dy) {
                                        let pixel = color(u + 1, v + 1);
                                        let out = match sb {
                                            16 => expand_word(pixel, rgb565),
                                            24 => pixel & 0xffffff,
                                            _ => pixel,
                                        };
                                        expected.set(dx, dy, out);
                                    }
                                }
                            }
                            g.slots[0] = Some(Slot::new(blank.clone()));
                            let text = format!("plgblt 0 {x} {y} {x} {} {} {y} 1 1 1 {w} {h}", y + ay, x + bx);
                            let op = Op { line: 1, tok: tokens(&text) };
                            let mut out = Vec::new();
                            assert!(gdiblend::op(&mut g, &op, &mut out).unwrap());
                            assert_eq!(out, ["ret 1"]);
                            assert_eq!(g.slots[0].as_ref().unwrap().s.rows, expected.rows, "{text} {sb} {db} {st} {dt}");
                        }
                    }
                }
            }
        }
    }
}


fn expand_word(word: u32, rgb565: bool) -> u32 {
    let r = (word >> (10 + u32::from(rgb565))) & 31;
    let g = (word >> 5) & if rgb565 { 63 } else { 31 };
    let b = word & 31;
    let five = |v: u32| 8 * v + v / 4;
    let green = if rgb565 { 4 * g + g / 16 } else { five(g) };
    (five(r) << 16) | (green << 8) | five(b)
}

#[test]
fn plg_turn_expand() {
    use kikizake::case::{Op, tokens};
    use kikizake::model::{gdi::Gdi, gdiblend};

    for rgb565 in [false, true] {
        for st in [false, true] {
            let mut src = Surf::new(258, 258, 16, rgb565, st, Vec::new());
            for word in 0..=u16::MAX {
                let [x, y] = word.to_le_bytes();
                src.set(i32::from(x) + 1, i32::from(y) + 1, u32::from(word));
            }
            let mut g = Gdi::default();
            g.slots[1] = Some(Slot::new(src));
            for (db, dt) in [(24, false), (24, true), (32, false), (32, true)] {
                for (x, y) in [(0, 0), (256, 0), (0, 256), (256, 256)] {
                    let mut dst = Surf::new(256, 256, db, false, dt, Vec::new());
                    for row in &mut dst.rows {
                        row.fill(0xbd);
                    }
                    g.slots[0] = Some(Slot::new(dst));
                    let text = format!("plgblt 0 {x} {y} {x} {} {} {y} 1 1 1 256 256", 256 - y, 256 - x);
                    let op = Op { line: 1, tok: tokens(&text) };
                    let mut out = Vec::new();
                    assert!(gdiblend::op(&mut g, &op, &mut out).unwrap());
                    assert_eq!(out, ["ret 1"]);
                    let result = &g.slots[0].as_ref().unwrap().s;
                    for word in 0..=u16::MAX {
                        let [u, v] = word.to_le_bytes();
                        let dx = if x == 0 { v } else { !v };
                        let dy = if y == 0 { u } else { !u };
                        assert_eq!(result.get(i32::from(dx), i32::from(dy)), expand_word(u32::from(word), rgb565),
                            "{text} {db} {st} {dt} {rgb565} {word:04x}");
                    }
                }
            }
        }
    }
}
