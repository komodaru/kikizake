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


/// 16bppGray converts to eight bits at the measured thresholds, over the whole 16-bit domain.
#[test]
fn gray16_levels_convert_by_their_measured_table() {
    let mut data = Vec::with_capacity(2 * 65536);
    for v in 0..=u16::MAX {
        data.extend(v.to_le_bytes());
    }
    let out = convert("gray16", "gray8", 256, 256, &data);
    for v in 0..=u32::from(u16::MAX) {
        let want = wic::GRAY16_TO_8.partition_point(|&t| u32::from(t) <= v) as u8;
        assert_eq!(out[v as usize], want, "gray16 level {v}");
    }
}

/// BGRA to 16bppGray is the measured linear-light luma in f32, then the sRGB float conversion,
/// over every one of the 2^24 colors. Alpha varies over the domain and is not looked at.
#[test]
fn every_bgra_color_converts_to_gray16_by_linear_luma() {
    use kikizake::model::wicimage::{float_srgb, gray_luma, linear16, FloatBack};
    let n = 1usize << 24;
    let mut data = Vec::with_capacity(4 * n);
    for v in 0..n as u32 {
        let [b, g, r] = [(v & 255) as u8, ((v >> 8) & 255) as u8, ((v >> 16) & 255) as u8];
        data.extend([b, g, r, 255 - b]);
    }
    let out = convert("bgra", "gray16", 4096, 4096, &data);
    for v in 0..n as u32 {
        let [b, g, r] = [(v & 255) as u8, ((v >> 8) & 255) as u8, ((v >> 16) & 255) as u8];
        let l = |c: u8| linear16(u16::from(c) * 257);
        let want = float_srgb(gray_luma(l(r), l(g), l(b)), FloatBack::Bits16).to_le_bytes();
        assert_eq!(&out[2 * v as usize..2 * v as usize + 2], want, "bgr {b:02x} {g:02x} {r:02x}");
    }
}

/// The byte-weighted route must keep the same float operands as the
/// generic linear interpolation, including the exceptional fifteenth knot.
/// The same BGR color's opacity does not affect either gray format.
#[test]
fn byte_luma_ignores_alpha_and_keeps_linear_interpolation() {
    use kikizake::model::wicimage::{float_byte, float_srgb, gray_luma, linear16, FloatBack};
    let colors = [[0u8, 0, 0], [255, 255, 255], [15, 15, 15], [0, 15, 255],
        [255, 15, 0], [128, 127, 129], [1, 254, 31], [17, 63, 192]];
    let mut data = Vec::new();
    let alphas = [0, 127, 255];
    for [b, g, r] in colors {
        for a in alphas {
            data.extend([b, g, r, a]);
        }
    }
    let width = u32::try_from(colors.len() * alphas.len()).unwrap();
    let gray8 = convert("bgra", "gray8", width, 1, &data);
    let gray16 = convert("bgra", "gray16", width, 1, &data);
    for (i, [b, g, r]) in colors.into_iter().enumerate() {
        let l = |c: u8| linear16(u16::from(c) * 257);
        let expected = gray_luma(l(r), l(g), l(b));
        for j in 0..alphas.len() {
            let k = i * alphas.len() + j;
            assert_eq!(gray8[k], float_byte(expected), "{b} {g} {r} {j}");
            assert_eq!(&gray16[k * 2..k * 2 + 2], float_srgb(expected, FloatBack::Bits16).to_le_bytes(), "{b} {g} {r} {j}");
        }
    }
}

/// Every ordered pair routes as the converter specification says: non-BGRA pairs through
/// 32bppBGRA, except direct MIL conversion between the three wide formats. The pair domain is
/// enumerated completely; the ramp pixels exercise every channel position.
#[test]
fn conversion_pairs_route_through_bgra_or_wide_ops() {
    let wide = ["gray16", "rgb48", "rgba64"];
    for &(from, _) in FORMATS {
        for &(to, _) in FORMATS {
            let data = wic::source(fmt(from), 5, 2, None);
            let direct = convert(from, to, 5, 2, &data);
            if from == to || from == "bgra" || to == "bgra" {
                continue;
            }
            if wide.contains(&from) && wide.contains(&to) {
                let mut img = kikizake::model::wicimage::Img::new(5, 2, from);
                img.px = data;
                let want = kikizake::model::wicimage::wic_convert(&img, to).unwrap().px;
                assert_eq!(direct, want, "wide {from} to {to}");
            } else {
                let mid = convert(from, "bgra", 5, 2, &data);
                let want = convert("bgra", to, 5, 2, &mid);
                assert_eq!(direct, want, "{from} to {to}");
            }
        }
    }
}

/// Every one of the 2^24 BGR colors converts to Windows' own 8bppGray level; alpha varies and is
/// not looked at. Windows' levels are kept as the FNV-1a hash of all of them in color order (blue
/// fastest), taken on windows-2025: the levels of a formula in f64 (Rec. 709 luminance, rounded to
/// 16 bits, then 16bppGray's levels) are off on 25,952 colors, and 378 single colors do not show it.
#[test]
fn gray8_of_every_color_is_windows_own() {
    let n = 1usize << 24;
    let mut data = Vec::with_capacity(4 * n);
    for v in 0..n as u32 {
        let [b, g, r, _] = v.to_le_bytes();
        data.extend([b, g, r, 255 - g]);
    }
    let out = convert("bgra", "gray8", 4096, 4096, &data);
    assert_eq!(out.len(), n);
    let hash = out.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &v| (h ^ u64::from(v)).wrapping_mul(0x100_0000_01b3));
    assert_eq!(hash, 0xd239_e34e_bb1e_0e4f);
}

/// The low-bit gray quantizers are the measured integer rules at every 8-bit gray level, both
/// from a gray source and through the color conversion path whose 2-bit rule rounds the 4-bit level.
#[test]
fn low_bit_gray_quantizers_follow_their_integer_rules() {
    let mut color = Vec::with_capacity(4 * 256);
    let gray: Vec<u8> = (0..=255u8).collect();
    for g in 0..=255u8 {
        color.extend([g, g, g, 255 - g]);
    }
    let gray8 = convert("bgra", "gray8", 256, 1, &color);
    for g in 0..=255usize {
        assert_eq!(gray8[g], g as u8, "gray axis {g}");
    }
    for (to, f) in [
        ("bw", (|g: u32| u32::from(g >= 128)) as fn(u32) -> u32),
        ("gray4", (|g: u32| g >> 4) as fn(u32) -> u32),
        ("gray2", (|g: u32| ((g >> 4) * 3 + 7) / 15) as fn(u32) -> u32),
    ] {
        let packed = convert("bgra", to, 256, 1, &color);
        for g in 0..=255u32 {
            let bits = match to { "bw" => 1, "gray2" => 2, _ => 4 };
            let bit = g * bits;
            let got = (u32::from(packed[(bit / 8) as usize]) >> (8 - bits - bit % 8)) & ((1 << bits) - 1);
            assert_eq!(got, f(g), "color to {to} gray {g}");
        }
    }
    let packed = convert("gray8", "gray2", 256, 1, &gray);
    for g in 0..=255u32 {
        let bit = g * 2;
        let got = (u32::from(packed[(bit / 8) as usize]) >> (8 - 2 - bit % 8)) & 3;
        assert_eq!(got, (g * 3 + 127) / 255, "gray8 to gray2 gray {g}");
    }
}

/// CMYK conversion wiring on the complete six-point-per-channel lattice: the converter uses
/// RSWOP's measured color transform for every lattice color, with opaque BGRA output in the
/// CMYK-to-RGB direction.
#[test]
fn cmyk_transforms_are_exhaustive_on_the_channel_lattice() {
    use kikizake::model::cmyk::{from_rgb, to_rgb};
    let vals = [0u8, 1, 127, 128, 254, 255];
    let mut cmyk = Vec::new();
    let mut rgb = Vec::new();
    for &c in &vals { for &m in &vals { for &y in &vals { for &k in &vals {
        cmyk.extend([c, m, y, k]);
        rgb.extend([c, m, y, 255 - k]);
    }}}}
    let n = vals.len().pow(4);
    let out = convert("cmyk", "bgra", n as u32, 1, &cmyk);
    let tr = to_rgb().unwrap();
    for (i, px) in cmyk.chunks(4).enumerate() {
        let want = tr.bgr8([px[0], px[1], px[2], px[3]]);
        assert_eq!(&out[4 * i..4 * i + 4], [want[0], want[1], want[2], 255], "cmyk {px:?}");
    }
    let out = convert("bgra", "cmyk", n as u32, 1, &rgb);
    let tc = from_rgb().unwrap();
    for (i, px) in rgb.chunks(4).enumerate() {
        assert_eq!(&out[4 * i..4 * i + 4], tc.cmyk8([px[0], px[1], px[2]]), "bgr {:?}", &px[..3]);
    }
}

/// RGBA64 routing into the wide formats outside the narrow WIC list: channel order, 10-bit
/// truncation and premultiplication are checked over the complete four-point channel lattice.
#[test]
fn rgba64_wide_routes_are_exhaustive_on_the_channel_lattice() {
    use kikizake::model::wicimage::{wic_convert, Img};
    let vals = [0u16, 1, 32768, 65535];
    let mut data = Vec::new();
    for &r in &vals { for &g in &vals { for &b in &vals { for &a in &vals {
        for v in [r, g, b, a] { data.extend(v.to_le_bytes()) }
    }}}}
    let n = vals.len().pow(4) as u32;
    let mut img = Img::new(n, 1, "rgba64");
    img.px = data;
    let u16at = |px: &[u8], i: usize| u16::from_le_bytes([px[2 * i], px[2 * i + 1]]);
    for to in ["bgr48", "bgra64", "prgba64", "pbgra64", "bgr101010"] {
        let out = wic_convert(&img, to).unwrap().px;
        for k in 0..n as usize {
            let c = [u16at(&img.px, 4 * k), u16at(&img.px, 4 * k + 1), u16at(&img.px, 4 * k + 2), u16at(&img.px, 4 * k + 3)];
            let pm = |w: u16| ((u32::from(w) * u32::from(c[3])) >> 16) as u16;
            match to {
                "bgr48" => for (j, &w) in [c[2], c[1], c[0]].iter().enumerate() {
                    assert_eq!(u16at(&out, 3 * k + j), w, "{to} {c:?}");
                },
                "bgra64" => for (j, &w) in [c[2], c[1], c[0], c[3]].iter().enumerate() {
                    assert_eq!(u16at(&out, 4 * k + j), w, "{to} {c:?}");
                },
                "prgba64" => for (j, w) in [pm(c[0]), pm(c[1]), pm(c[2]), c[3]].iter().enumerate() {
                    assert_eq!(u16at(&out, 4 * k + j), *w, "{to} {c:?}");
                },
                "pbgra64" => for (j, w) in [pm(c[2]), pm(c[1]), pm(c[0]), c[3]].iter().enumerate() {
                    assert_eq!(u16at(&out, 4 * k + j), *w, "{to} {c:?}");
                },
                _ => {
                    let t = |w: u16| u32::from(w) >> 6;
                    let want = (t(c[2]) | (t(c[1]) << 10) | (t(c[0]) << 20)).to_le_bytes();
                    assert_eq!(&out[4 * k..4 * k + 4], want, "{to} {c:?}");
                }
            }
        }
    }
}
