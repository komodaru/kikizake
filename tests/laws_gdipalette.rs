//! Indexed DIBs distinguish drawing colors, bitmap transfers, and palette readback.
use kikizake::case::{Op, tokens};
use kikizake::model::gdi::{Brush, Gdi, Slot, Surf, default_palette};
use kikizake::model::gdiinvcmap::{Cell, table};

fn dib(w: i32, h: i32, depth: u32) -> Surf {
    Surf::new(w, h, depth, false, true, default_palette(depth))
}

fn apply(g: &mut Gdi, line: &str) -> Vec<String> {
    let mut out = Vec::new();
    assert!(g.op(&Op { line: 1, tok: tokens(line) }, &mut out).unwrap());
    out
}

/// All 12-bit colors on the expanded nibble grid, both monochrome
/// orderings, and all possible positions of a duplicate palette entry.
#[test]
fn realize_drawing_colors() {
    for depth in [1, 4, 8] {
        let mut dest = dib(1, 1, depth);
        for i in 0..dest.pal.len() {
            assert_eq!(dest.from_rgb(dest.pal[i]), i as u32);
            let old = dest.pal[i];
            dest.pal[i] = dest.pal[0];
            assert_eq!(dest.from_rgb(dest.pal[0]), 0);
            dest.pal[i] = old;
        }
        for reverse in [false, true] {
            if reverse {
                dest.pal.reverse();
            }
            let mut g = Gdi::new();
            g.slots[0] = Some(Slot::new(dest.clone()));
            for n in 0..4096u32 {
                let rgb = ((n >> 8) << 16 | (n >> 4 & 15) << 8 | n & 15) * 17;
                let index = (0..dest.pal.len()).min_by_key(|&i| {
                    let error: i32 = [0, 8, 16].into_iter().map(|shift| {
                        let a = (rgb >> shift & 255u32) as i32;
                        let b = (dest.pal[i] >> shift & 255u32) as i32;
                        (a - b) * (a - b)
                    }).sum();
                    (error, i)
                }).unwrap();
                assert_eq!(apply(&mut g, &format!("setpixel 0 0 0 #{rgb:06x}")), [format!("pixel {:06x}", dest.pal[index])]);
                assert_eq!(g.slots[0].as_ref().unwrap().s.get(0, 0), index as u32);
                for bg in [0, 0xffffff] {
                    let d = g.slots[0].as_mut().unwrap();
                    d.bk = bg;
                    d.brush = Brush::Solid(rgb);
                    assert!(g.blt(0, 0, 0, 1, 1, None, 0xf00021, true).unwrap());
                    let expected = if depth == 1 && !matches!(rgb, 0 | 0xffffff) {
                        u32::from(dest.pal[0] == bg)
                    } else {
                        index as u32
                    };
                    assert_eq!(g.slots[0].as_ref().unwrap().s.get(0, 0), expected);
                }
            }
        }
    }
}

/// Every monochrome byte through each ordered pair of 3-bit RGB endpoints.
/// A DIB carries its colors even if the DC has unrelated text and background.
#[test]
fn mono_dib_uses_its_own_table() {
    let color = |n: u32| ((n & 1) | ((n >> 1 & 1) << 8) | ((n >> 2) << 16)) * 255;
    for a in 0..8 {
        for b in 0..8 {
            let mut g = Gdi::new();
            g.slots[0] = Some(Slot::new(dib(8, 1, 32)));
            g.slots[1] = Some(Slot::new(Surf::new(8, 1, 1, false, true, vec![color(a), color(b)])));
            for bits in 0..=255u8 {
                g.slots[1].as_mut().unwrap().s.rows[0][0] = bits;
                assert!(g.blt(0, 0, 0, 8, 1, Some((1, 0, 0)), 0xcc0020, false).unwrap());
                let d = &g.slots[0].as_ref().unwrap().s;
                for i in 0..8 {
                    assert_eq!(d.get(i, 0), color(if bits & (128 >> i) == 0 { a } else { b }));
                }
            }
        }
    }
}

/// Every populated 5:5:5 cell at both corners, including all carried
/// channel boundaries. A transfer must use the shared inverse map.
#[test]
fn truecolor_copy_selects_inverse_cells() {
    let palette = default_palette(8);
    let inv = table(&palette);
    let mut src = dib(256, 256, 32);
    let mut expected = Vec::new();
    for address in 0..32768u16 {
        if let Some(index) = inv.get(Cell(address)) {
            let i = u32::from(address);
            let rgb = (i / 1024) * 65536 + (i / 32 % 32) * 256 + i % 32;
            for extra in [0, 0x070707] {
                let pos = expected.len() as i32;
                src.set(pos % 256, pos / 256, rgb * 8 + extra);
                expected.push(index);
            }
        }
    }
    assert!(expected.len() > 60000);
    let mut g = Gdi::new();
    g.slots[0] = Some(Slot::new(dib(256, 256, 8)));
    g.slots[1] = Some(Slot::new(src));
    assert!(g.blt(0, 0, 0, 256, 256, Some((1, 0, 0)), 0xcc0020, false).unwrap());
    let actual = g.slots[0].as_ref().unwrap().s.rows.concat();
    assert_eq!(&actual[..expected.len()], expected);
}

/// Every entry of all source/destination indexed depth pairs. The system
/// cube runs fastest in red and replaces the first and last ten entries.
#[test]
fn palette_readback_by_depth() {
    for from in [1, 4, 8, 16, 24, 32] {
        for to in [1, 4, 8] {
            let mut g = Gdi::new();
            let mut s = dib(1, 1, from);
            s.pal.reverse();
            let mut expected = default_palette(to);
            if from == to {
                expected = s.pal.clone();
            } else if to == 4 {
                expected[7] = 0x808080;
                expected[8] = 0xc0c0c0;
            } else if to == 8 {
                let vga = default_palette(4);
                expected[..8].copy_from_slice(&vga[..8]);
                expected[8..10].copy_from_slice(&[0xc0dcc0, 0xa6caf0]);
                expected[246..248].copy_from_slice(&[0xfffbf0, 0xa0a0a4]);
                expected[248..].copy_from_slice(&vga[8..]);
                for i in 10..246u32 {
                    expected[i as usize] = (i % 8) * 32 * 65536 + (i / 8 % 8) * 32 * 256 + (i / 64) * 64;
                }
            }
            g.slots[0] = Some(Slot::new(s));
            let out = apply(&mut g, &format!("getdibits 0 {to}"));
            let palette: Vec<_> = out[1].split_whitespace().skip(1).map(|s| u32::from_str_radix(s, 16).unwrap()).collect();
            assert_eq!(palette, expected);
        }
    }
}

/// A scaled transfer can use any of the eight DCs, including a self-copy.
#[test]
fn stretch_uses_no_scratch_slot() {
    for k in 0..8 {
        for source in 0..8 {
            let mut g = Gdi::new();
            for (i, slot) in g.slots.iter_mut().enumerate() {
                let mut s = dib(4, 1, 32);
                for x in 0..4 {
                    s.set(x, 0, i as u32 * 10 + x as u32);
                }
                *slot = Some(Slot::new(s));
            }
            assert!(g.stretch(k, 0, 0, 4, 1, source, 0, 0, 2, 1, 0xcc0020).unwrap());
            for (i, slot) in g.slots.iter().enumerate() {
                for x in 0..4 {
                    let (base, pos) = if i == k { (source, x / 2) } else { (i, x) };
                    assert_eq!(slot.as_ref().unwrap().s.get(x, 0), base as u32 * 10 + pos as u32);
                }
            }
        }
    }
}

/// All byte-sized depths, including the 2 bpp rejection, over small sizes and
/// the old 256 boundary. The signed height changes row order, not validity.
#[test]
fn dib_depths_and_signed_dimensions() {
    use kikizake::spec;
    for bpp in 0..=255 {
        for (w, h) in [(-1, 1), (0, 1), (1, 0), (1, -1), (1, 1), (1, 256), (256, 1), (257, 1), (1, 257), (1, -257)] {
            let mut g = Gdi::new();
            let line = format!("dib 0 {w} {h} {bpp}");
            spec::take();
            let out = apply(&mut g, &line);
            let hit = spec::take();
            assert!(hit.contains("GDI.DIB.PARAMS"), "{line}");
            assert_eq!(hit.contains("GDI.DIB.TWOBIT"), bpp == 2, "{line}");
            if matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32) && w > 0 && h != 0 {
                assert!(out.is_empty(), "{line}: {out:?}");
                let s = &g.slots[0].as_ref().unwrap().s;
                assert_eq!((s.w, s.h, s.topdown), (w, i32::abs(h), h > 0), "{line}");
            } else {
                assert!(g.slots[0].is_none(), "{line}");
                assert_eq!(out, ["dib failed 0"], "{line}");
            }
        }
    }
}

/// runner/gdi.c passes -h by default and for td, h for bu. Fill walks memory
/// in order but dump walks the picture top to bottom. Seed 1 gives the two
/// rows below by SPEC.md's xorshift32, independent of the model's bookkeeping.
#[test]
fn dib_signed_height_composes_with_row_order() {
    let (first, second) = ("2101c54f", "d1d01ab2");
    for (height, order, top, bottom) in [
        (2, "", first, second), (2, "td", first, second), (2, "bu", second, first),
        (-2, "", second, first), (-2, "td", second, first), (-2, "bu", first, second),
    ] {
        let mut g = Gdi::new();
        let line = format!("dib 0 1 {height} 32 {order}");
        assert!(apply(&mut g, &line).is_empty(), "{line}");
        assert!(apply(&mut g, "fill 0 1").is_empty());
        assert_eq!(apply(&mut g, "dump 0"), ["px 0 1 2 32", top, bottom], "{line}");
    }
}

/// Each u64 holds the eight observed bytes on black, top row first.
/// The other origins permute these bits before the ternary operation.
#[test]
fn mono24_origin_and_bit_boundaries() {
    let cases: [(u32, u64, u64); 14] = [
        (0xb5a6dc, 0x55bb55ee55bb55ee, 0x55bb55ee55bb55ee),
        (0xb5a6db, 0x55bb55ee55bb55ee, 0x55ab55ee55bb55ee),
        (0xb5a6dd, 0x55bb55ee55bb55ee, 0x55bb55ee55bb55ee),
        (0xb5a5dc, 0x55bb55ee55bb55ee, 0x55ab55ee55bb55ee),
        (0xb5a7dc, 0x55bb55ee55bb55ee, 0x55bb55ee55bb55ee),
        (0xb4a6dc, 0x55bb55ee55bb55ee, 0x55ab55ee55bb55ee),
        (0xb6a6dc, 0x55bb55ee55bb55ee, 0x55bb55ee55bb55ee),
        (0xfc524d, 0x11aa55aa11aa55aa, 0x11aa55aa11aa55aa),
        (0xfc524c, 0x11aa55aa11aa55aa, 0x11aa45aa11aa55aa),
        (0xfc524e, 0x11aa55aa11aa55aa, 0x11aa55aa11aa55aa),
        (0xfc514d, 0x11aa55aa11aa55aa, 0x11aa45aa11aa55aa),
        (0xfc534d, 0x11aa55aa11aa55aa, 0x11aa55aa11aa55aa),
        (0xfb524d, 0x11aa55aa11aa55aa, 0x11aa55aa11aa55aa),
        (0xfd524d, 0x11aa55aa11aa55aa, 0x11aa55aa11aa55aa),
    ];
    for (color, copy, invert) in cases {
        let mut tile = dib(8, 8, 24);
        for y in 0..8 {
            for x in 0..8 {
                tile.set(x, y, color);
            }
        }
        let mut g = Gdi::new();
        let mut slot = Slot::new(dib(8, 8, 1));
        slot.brush = Brush::Pattern(tile);
        g.slots[0] = Some(slot);
        for ox in -3..=4i32 {
            for oy in -3..=4i32 {
                for (rop, bytes, bg) in [(0xf00021, copy, 0), (0x5a0049, invert, 0), (0x5a0049, invert, 0xff), (0x5a0049, invert, 0xa5)] {
                    let dst = g.slots[0].as_mut().unwrap();
                    dst.org = (ox, oy);
                    for row in &mut dst.s.rows {
                        row[0] = bg;
                    }
                    assert!(g.blt(0, 0, 0, 8, 8, None, rop, true).unwrap());
                    let mut expected = bytes.to_be_bytes();
                    expected.rotate_right(usize::try_from(oy.rem_euclid(8)).unwrap());
                    for (row, mask) in pairs::zip_eq(&g.slots[0].as_ref().unwrap().s.rows, expected) {
                        assert_eq!(row[0], mask.rotate_right(ox.rem_euclid(8).unsigned_abs()) ^ bg, "{color:x} {ox} {oy} {rop:x}");
                    }
                }
            }
        }
    }
}

/// The independently recorded gray thresholds of a 16 by 16 halftone
/// predict the phase of a color pattern, without using its RGB contributions.
#[test]
fn mono24_gray_phase() {
    use kikizake::model::gdi::HALFTONE_MONO_THR;
    for value in 0..=255u32 {
        for (width, height) in [(7, 8), (8, 7), (8, 8), (8, 9), (9, 8), (16, 16)] {
            let mut tile = dib(width, height, 24);
            for y in 0..height {
                for x in 0..width {
                    tile.set(x, y, value * 0x010101);
                }
            }
            let mut g = Gdi::new();
            let mut dst = Slot::new(dib(16, 16, 1));
            dst.brush = Brush::Pattern(tile);
            g.slots[0] = Some(dst);
            for rop in [0xf00021, 0x5a0049] {
                let dst = g.slots[0].as_mut().unwrap();
                for row in &mut dst.s.rows {
                    row.fill(0);
                }
                assert!(g.blt(0, 0, 0, 16, 16, None, rop, true).unwrap());
                let s = &g.slots[0].as_ref().unwrap().s;
                let phase = if width == 8 && height == 8 && rop == 0xf00021 { 8 } else { 0 };
                for y in 0..16 {
                    for x in 0..16 {
                        let threshold = HALFTONE_MONO_THR[usize::try_from(y % height).unwrap()][usize::try_from(x % width + phase).unwrap()];
                        assert_eq!(s.get(x, y), u32::from(value >= u32::from(threshold)),
                            "gray {value} {width}x{height} {rop:x} ({x}, {y})");
                    }
                }
            }
        }
    }
}

fn measured_brush(case: u32, depth: u32, vary_x: bool) -> Surf {
    let mut tile = dib(8, 8, depth);
    let mut state = 0xf00d1234u32.wrapping_add(case);
    for y in 0..8 {
        for x in 0..8 {
            let mut bytes = [0u8; 4];
            for component in &mut bytes[..3] {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                *component = state.to_be_bytes()[0];
            }
            if vary_x {
                bytes[3] = state.to_be_bytes()[1];
            }
            tile.set(x, y, u32::from_le_bytes(bytes));
        }
    }
    tile
}

/// Two multicolor brushes that differed by a bit before the RGB boundary
/// sweep. Each byte is one row copied from the x86 DIB at origin (0, 0).
#[test]
fn mono24_multicolor() {
    for (case, copy, invert) in [
        (421, 0x41ba14a810ee15aau64, 0xe41fb10db54bb00fu64),
        (481, 0x55af10aa55aa44ea, 0xf00ab50ff00fe14f),
    ] {
        let tile = measured_brush(case, 24, false);
        let mut g = Gdi::new();
        let mut dst = Slot::new(dib(8, 8, 1));
        dst.brush = Brush::Pattern(tile);
        g.slots[0] = Some(dst);
        for (rop, bg, result) in [(0xf00021, 0, copy), (0x5a0049, 0xa5, invert)] {
            for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                row[0] = bg;
            }
            assert!(g.blt(0, 0, 0, 8, 8, None, rop, true).unwrap());
            for (row, byte) in pairs::zip_eq(&g.slots[0].as_ref().unwrap().s.rows, result.to_be_bytes()) {
                assert_eq!(row[0], byte, "case {case} {rop:x}");
            }
        }
    }
}

/// The same measured brush has complementary packed bits if only the
/// destination palette is reversed. The fourth byte is not a transparency.
#[test]
fn mono24_bgrx_palette_order() {
    for (depth, vary_x) in [(24, false), (32, false), (32, true)] {
        let tile = measured_brush(421, depth, vary_x);
        for reverse in [false, true] {
            let mut g = Gdi::new();
            let mut dst = Slot::new(dib(8, 8, 1));
            if reverse {
                dst.s.pal.reverse();
            }
            dst.brush = Brush::Pattern(tile.clone());
            g.slots[0] = Some(dst);
            for (rop, bg, raw) in [(0xf00021, 0, 0x41ba14a810ee15aau64), (0x5a0049, 0xa5, 0xe41fb10db54bb00f)] {
                for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                    row[0] = bg;
                }
                assert!(g.blt(0, 0, 0, 8, 8, None, rop, true).unwrap());
                let expected = if reverse { !raw } else { raw };
                for (row, byte) in pairs::zip_eq(&g.slots[0].as_ref().unwrap().s.rows, expected.to_be_bytes()) {
                    assert_eq!(row[0], byte, "{depth} {vary_x} {reverse} {rop:x}");
                }
            }
        }
    }
}

/// Raw x86 rows from two tiles where replicating high bits changes both ROPs.
#[test]
fn mono24_low_bits() {
    for (is565, base, copy, invert) in [
        (false, 0u32, 0x15aa05ea00aa01bfu64, 0xb00fa04fa58fa41au64),
        (true, 256, 0x446a119b40a254aa, 0xe1cfb43ee507f10f),
    ] {
        let mut tile = Surf::new(8, 8, 16, is565, true, default_palette(16));
        for n in 0..64i32 {
            let word = (base + n.unsigned_abs()).wrapping_mul(0x9e37);
            tile.set(n % 8, n / 8, word & if is565 { 0xffff } else { 0x7fff });
        }
        let mut g = Gdi::new();
        let mut dst = Slot::new(dib(8, 8, 1));
        dst.brush = Brush::Pattern(tile);
        g.slots[0] = Some(dst);
        for (rop, bg, raw) in [(0xf00021, 0, copy), (0x5a0049, 0xa5, invert)] {
            for row in &mut g.slots[0].as_mut().unwrap().s.rows {
                row[0] = bg;
            }
            assert!(g.blt(0, 0, 0, 8, 8, None, rop, true).unwrap());
            for (row, byte) in pairs::zip_eq(&g.slots[0].as_ref().unwrap().s.rows, raw.to_be_bytes()) {
                assert_eq!(row[0], byte, "565={is565} {rop:x}");
            }
        }
    }
}

mod pairs;
