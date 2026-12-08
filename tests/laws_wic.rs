//! Exhaustive laws of the WIC pixel-format converter (src/model/wic.rs), independent of Windows'
//! recordings where the conversion domain is small enough to enumerate.
use kikizake::model::wic::{self, FORMATS};

fn fmt(name: &str) -> usize {
    wic::format(name).unwrap()
}

fn convert(from: &str, to: &str, w: u32, h: u32, data: &[u8]) -> Vec<u8> {
    wic::convert(fmt(from), fmt(to), w, h, data).unwrap()
}

/// every conversion pair of the format table is accepted
#[test]
fn every_format_pair_converts() {
    for (from, _) in FORMATS {
        for (to, _) in FORMATS {
            let data = wic::source(fmt(from), 3, 2, Some(17));
            assert!(wic::convert(fmt(from), fmt(to), 3, 2, &data).is_ok(), "{from} to {to}");
        }
    }
}

/// a same-format conversion copies the rows and clears only the bits past the last pixel;
/// widths through 17 cover every sub-byte phase, and every final byte value is enumerated
#[test]
fn same_format_copies_and_clears_row_tails() {
    for (fi, &(name, bits)) in FORMATS.iter().enumerate() {
        for w in 1..=17u32 {
            let stride = wic::stride(fi, w);
            for last in 0..=255u8 {
                let mut data = vec![0xa5; stride];
                *data.last_mut().unwrap() = last;
                let mut want = data.clone();
                let tail = (w * bits) % 8;
                if tail != 0 {
                    *want.last_mut().unwrap() &= (0xff00u32 >> tail) as u8;
                }
                assert_eq!(convert(name, name, w, 1, &data), want, "{name} width {w} byte {last}");
            }
        }
    }
}

/// low-bit gray and color channels widen by repeating their high bits; the packed color input
/// domains are enumerated completely
#[test]
fn low_bit_channels_expand_by_repetition() {
    for (name, bits) in [("bw", 1u32), ("gray2", 2), ("gray4", 4)] {
        for v in 0..1u32 << bits {
            let out = convert(name, "gray8", 1, 1, &[(v << (8 - bits)) as u8]);
            assert_eq!(out, [(v * 255 / ((1 << bits) - 1)) as u8], "{name} {v}");
        }
    }
    for (name, green_bits) in [("bgr555", 5u32), ("bgr565", 6)] {
        let w = 256;
        let h = 256;
        let mut data = Vec::with_capacity(2 * w as usize * h as usize);
        for v in 0..=u16::MAX {
            data.extend(v.to_le_bytes());
        }
        let out = convert(name, "bgra", w, h, &data);
        for v in 0..=u32::from(u16::MAX) {
            let x5 = |x: u32| ((x << 3) | (x >> 2)) as u8;
            let x6 = |x: u32| ((x << 2) | (x >> 4)) as u8;
            let want = if green_bits == 5 {
                [x5(v & 31), x5((v >> 5) & 31), x5((v >> 10) & 31), 255]
            } else {
                [x5(v & 31), x6((v >> 5) & 63), x5(v >> 11), 255]
            };
            assert_eq!(&out[4 * v as usize..4 * v as usize + 4], want, "{name} {v:04x}");
        }
    }
}

/// 16-bit channels in RGB48/RGBA64 are little-endian and convert to eight bits by the high byte
#[test]
fn wide_channels_are_little_endian_high_bytes() {
    let n = 65536usize;
    let mut data = Vec::with_capacity(6 * n);
    for v in 0..=u16::MAX {
        for _ in 0..3 {
            data.extend(v.to_le_bytes());
        }
    }
    let out = convert("rgb48", "bgra", 256, 256, &data);
    for v in 0..n {
        let want = (v >> 8) as u8;
        assert_eq!(&out[4 * v..4 * v + 4], [want, want, want, 255], "rgb48 {v:04x}");
    }

    let mut data = Vec::with_capacity(8 * n);
    for v in 0..=u16::MAX {
        data.extend([0; 6]);
        data.extend(v.to_le_bytes());
    }
    let out = convert("rgba64", "bgra", 256, 256, &data);
    for v in 0..n {
        assert_eq!(out[4 * v + 3], (v >> 8) as u8, "rgba64 alpha {v:04x}");
    }
}

/// premultiplied alpha is undone by the measured 16.16 reciprocal over every channel/alpha pair,
/// and straight-to-premultiplied uses the complementary rounded product
#[test]
fn alpha_multiplication_is_the_integer_arithmetic() {
    let n = 65536usize;
    let mut input = Vec::with_capacity(4 * n);
    for a in 0..=255u8 {
        for c in 0..=255u8 {
            input.extend([c, c, c, a]);
        }
    }
    let straight = convert("pbgra", "bgra", 256, 256, &input);
    let premul = convert("bgra", "pbgra", 256, 256, &input);
    for a in 0..=255u32 {
        for c in 0..=255u32 {
            let i = 4 * (a as usize * 256 + c as usize);
            let un = if a == 0 { 0 } else { ((c * ((255 << 16) / a)) >> 16).min(255) as u8 };
            assert_eq!(&straight[i..i + 4], [un, un, un, a as u8], "unpremultiply c{c} a{a}");
            let pre = ((c * a + 127) / 255) as u8;
            assert_eq!(&premul[i..i + 4], [pre, pre, pre, a as u8], "premultiply c{c} a{a}");
        }
    }
}

/// alpha-only pixels become white with their alpha; indexed pixels are palette colors, and every
/// out-of-palette index is opaque black
#[test]
fn alpha_and_indexed_pixels_follow_the_format_tables() {
    let input: Vec<u8> = (0..=255u8).collect();
    let out = convert("alpha8", "bgra", 256, 1, &input);
    for a in 0..=255usize {
        assert_eq!(&out[4 * a..4 * a + 4], [255, 255, 255, a as u8]);
    }

    let out = convert("idx8", "bgra", 256, 1, &input);
    let pal = wic::palette();
    for v in 0..=255usize {
        let want = pal.get(v).copied().unwrap_or(0xff00_0000).to_le_bytes();
        assert_eq!(&out[4 * v..4 * v + 4], want, "index {v}");
    }
}

/// indexed conversion uses the nearest palette entry of the 16^3 top-bit color table, with ties
/// in palette order and the pixel alpha ignored
#[test]
fn indexed_conversion_is_the_nearest_palette_table() {
    let pal = wic::palette();
    let mut input = Vec::with_capacity(4 * 4096);
    for cell in 0..4096u32 {
        let b = (cell & 15) * 17;
        let g = ((cell >> 4) & 15) * 17;
        let r = ((cell >> 8) & 15) * 17;
        input.extend([b as u8, g as u8, r as u8, 0]);
    }
    let out = convert("bgra", "idx8", 4096, 1, &input);
    for cell in 0..4096u32 {
        let b = (cell & 15) * 17;
        let g = ((cell >> 4) & 15) * 17;
        let r = ((cell >> 8) & 15) * 17;
        let dist = |e: u32| {
            let k = |s: u32| ((e >> s) & 0xff) as i32;
            (b as i32 - k(0)).pow(2) + (g as i32 - k(8)).pow(2) + (r as i32 - k(16)).pow(2) + (255 - k(24)).pow(2)
        };
        let mut best = (i32::MAX, 0usize);
        for (i, &e) in pal.iter().enumerate() {
            if dist(e) < best.0 {
                best = (dist(e), i);
            }
        }
        assert_eq!(out[cell as usize], best.1 as u8, "cell {cell:03x}");
    }
}

/// eight-bit channels truncate into BGR555/BGR565, widen into 16-bit channels by repeating them,
/// and the otherwise unused alpha byte follows the exact 32-bit layout rule
#[test]
fn channel_width_changes_follow_the_layout_rules() {
    let mut input = Vec::new();
    for c in 0..=255u8 {
        input.extend([c, c, c, c]);
    }
    for (name, green_shift) in [("bgr555", 3u32), ("bgr565", 2)] {
        let out = convert("bgra", name, 256, 1, &input);
        for c in 0..=255u32 {
            let v = u16::from_le_bytes([out[2 * c as usize], out[2 * c as usize + 1]]) as u32;
            let want = if green_shift == 3 {
                ((c >> 3) << 10) | ((c >> 3) << 5) | (c >> 3)
            } else {
                ((c >> 3) << 11) | ((c >> 2) << 5) | (c >> 3)
            };
            assert_eq!(v, want, "{name} {c}");
        }
    }

    let rgb48 = convert("bgra", "rgb48", 256, 1, &input);
    let rgba64 = convert("bgra", "rgba64", 256, 1, &input);
    for c in 0..=255u16 {
        let wide = c * 257;
        for k in 0..3 {
            assert_eq!(&rgb48[6 * c as usize + 2 * k..6 * c as usize + 2 * k + 2], wide.to_le_bytes(), "rgb48 c{c} ch{k}");
            assert_eq!(&rgba64[8 * c as usize + 2 * k..8 * c as usize + 2 * k + 2], wide.to_le_bytes(), "rgba64 c{c} ch{k}");
        }
        assert_eq!(&rgba64[8 * c as usize + 6..8 * c as usize + 8], wide.to_le_bytes(), "rgba64 alpha {c}");
    }

    let bgr32 = convert("bgra", "bgr32", 256, 1, &input);
    let rgb32 = convert("bgra", "rgb32", 256, 1, &input);
    for c in 0..=255usize {
        assert_eq!(&bgr32[4 * c..4 * c + 4], [c as u8, c as u8, c as u8, c as u8], "bgr32 {c}");
        assert_eq!(&rgb32[4 * c..4 * c + 4], [c as u8, c as u8, c as u8, 255], "rgb32 {c}");
    }
}
