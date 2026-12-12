//! Finite implementation checks of GDI+ brushes, colors and blending.
use kikizake::model::gdiplus::{Pf, Round, convert, level, to_argb};
use kikizake::{model::gplinear, spec};

/// Binary64 steps are 2^-53 below one and 2^-52 above. Count steps with
/// integer arithmetic to cover every value in the 10^-11 window and three
/// more on each side. Check both rounding modes, including the brush path.
#[test]
fn vertical_brush_sine_window_is_exact() {
    let one = 1.0_f64.to_bits();
    let below = (1_u64 << 53) / 100_000_000_000;
    let above = (1_u64 << 52) / 100_000_000_000;
    let window = one - below..=one + above;
    let extra = [0.0, -0.0, 0.5, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN];
    for mode in [Round::Nearest, Round::Down] {
        for bits in (one - below - 3..=one + above + 3).chain(extra.map(f64::to_bits)) {
            let expected = if mode == Round::Down && window.contains(&bits) { one + 1 } else { bits };
            let got = gplinear::sin_quirk(mode, f64::from_bits(bits));
            assert_eq!(got.to_bits(), expected, "{mode:?}, input {bits:016x}");
        }
        for length in 1..=64 {
            for (dx, dy) in [(0, length), (0, -length), (length, 0), (-length, 0)] {
                spec::take();
                let brush = gplinear::new(mode, (0, 0), (dx, dy), (0xff000000, 0xffffffff), 0).unwrap();
                assert_eq!(spec::take().contains("GP.BRUSH.LINEAR.SIN"), mode == Round::Down && dx == 0);
                assert_eq!(brush.rect.2, length as f32);
                assert_eq!(brush.rect.3, length as f32);
            }
        }
    }
}

/// Derive the first level of each output byte from the forward sRGB
/// transfer function at half-byte boundaries. Each threshold lies safely
/// between integers, so ceiling it decides the entire linear-light domain.
fn srgb_bytes() -> [u8; 8193] {
    let mut bytes = [0; 8193];
    for next in 1..=255_u8 {
        let s = (f64::from(next) - 0.5) / 255.0;
        let linear = if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) };
        let threshold = 8192.0 * linear;
        assert!((threshold.round() - threshold).abs() > 1e-8);
        bytes[threshold.ceil() as usize..].fill(next);
    }
    bytes
}

fn pack([a, r, g, b]: [u16; 4]) -> u64 {
    [a, r, g, b].into_iter().fold(0, |v, c| v * 65536 + u64::from(c))
}

/// Every possible signed 16-bit word in each color lane against 16 alpha
/// boundaries, and every alpha against the same color boundaries. Rotating
/// and complementing the word gives each lane a full permutation. Check the
/// wide quotient before narrowing and the signed arithmetic shift in reverse.
#[test]
fn premultiplied_signed_words_are_exact() {
    let bytes = srgb_bytes();
    let signed = |v: u16| if v < 32768 { i64::from(v) } else { i64::from(v) - 65536 };
    let clamp = |v| signed(v).clamp(0, 8192);
    let boundaries = [0, 1, 2, 3, 25, 26, 255, 256, 4095, 4096, 8191, 8192, 8193, 32767, 32768, 65535];
    spec::take();
    for word in 0..=u16::MAX {
        assert_eq!(level(u64::from(word)), clamp(word) as u64);
        for edge in boundaries {
            for (alpha, seed) in [(edge, word), (word, edge)] {
                let a = clamp(alpha);
                let colors = [seed, seed.rotate_left(7), !seed];
                let [r, g, b] = colors;
                let pixel = pack([alpha, r, g, b]);
                let straight = colors.map(|v| {
                    let c = signed(v);
                    if a == 0 { v } else { (c.signum() * (c.abs() * 8192 / a)) as u16 }
                });
                let [r, g, b] = straight;
                assert_eq!(convert(Pf::Pargb64, Pf::Argb64, pixel, &[]).unwrap(), pack([alpha, r, g, b]),
                    "unpremultiply {pixel:016x}");
                let [r, g, b] = straight.map(|w| bytes[clamp(w) as usize]);
                let expected = u32::from_be_bytes([(a * 255 / 8192) as u8, r, g, b]);
                assert_eq!(to_argb(Pf::Pargb64, pixel, &[]).unwrap(), expected, "narrow {pixel:016x}");
                let [r, g, b] = colors.map(|v| (signed(v) * signed(alpha)).div_euclid(8192) as u16);
                assert_eq!(convert(Pf::Argb64, Pf::Pargb64, pixel, &[]).unwrap(), pack([alpha, r, g, b]),
                    "premultiply {pixel:016x}");
            }
        }
    }
    // All signed words in each lane with the 48-bit format's implicit
    // full alpha. RGB48 conversion only removes or inserts the high word.
    for word in 0..=u16::MAX {
        let full = pack([8192, word, word.rotate_left(7), !word]);
        let rgb = full & 0xffff_ffff_ffff;
        for f in [Pf::Argb64, Pf::Pargb64] {
            assert_eq!(convert(Pf::Rgb48, f, rgb, &[]).unwrap(), full);
            assert_eq!(convert(f, Pf::Rgb48, full, &[]).unwrap(), rgb);
        }
    }
    let hits = spec::take();
    assert!(hits.contains("GP.CONV.NARROW.PREMULTIPLIED"));
    assert!(hits.contains("GP.CONV.WIDE"));
}

/// For every pair of alpha and channel bytes, permute the color through
/// all three positions. The opaque destinations use a direct high-bit
/// projection, even when PARGB's color exceeds alpha.
#[test]
fn rgb_alpha_and_premultiplied_bytes() {
    spec::take();
    for a in 0..=255_u8 {
        for r in 0..=255_u8 {
            let [g, b] = [!r, r.rotate_left(3)];
            let p = u64::from(u32::from_be_bytes([a, r, g, b]));
            let rgb = p & 0xff_ffff;
            for f in [Pf::Rgb24, Pf::Rgb32] {
                let input = if f == Pf::Rgb24 { rgb } else { p };
                assert_eq!(convert(f, Pf::Argb32, input, &[]).unwrap(), 0xff00_0000 | rgb);
                for src in [Pf::Argb32, Pf::Pargb32] {
                    assert_eq!(convert(src, f, p, &[]).unwrap(), input);
                }
            }
            for (dest, green_bits) in [(Pf::Rgb555, 5), (Pf::Rgb565, 6)] {
                let high = (u64::from(r) / 8) << green_bits;
                let middle = u64::from(g) >> (8 - green_bits);
                let expected = 32 * (high + middle) + u64::from(b) / 8;
                assert_eq!(convert(Pf::Pargb32, dest, p, &[]).unwrap(), expected);
            }
        }
    }
    let hits = spec::take();
    for id in ["GP.CONV.OPAQUE", "GP.CONV.KEEP", "GP.CONV.PREMULTIPLIED.OPAQUE"] {
        assert!(hits.contains(id));
    }
}

/// Each of four outputs receives the sum of two independently chosen
/// channels (including the constant), each weighted by -1..1 in half
/// steps. Rotate through all four outputs for every byte and check the
/// clamped half-up result with integer arithmetic.
#[test]
fn color_matrix_channel_pairs() {
    use kikizake::model::gdiplus::{recolor, ColorMatrix, MatrixFlags};
    spec::take();
    for i in 0..5 {
        for j in 0..5 {
            for u in -2..=2 {
                for v in -2..=2 {
                    let mut m = ColorMatrix([0.0; 25]);
                    for k in 0..4 {
                        m.0[5 * ((i + k) % 5) + k] += u as f32 / 2.0;
                        m.0[5 * ((j + k) % 5) + k] += v as f32 / 2.0;
                    }
                    for r in 0..=255_u8 {
                        let [g, b, a] = [!r, r.rotate_left(1), r ^ 85];
                        let input = [r, g, b, a, 255].map(i32::from);
                        let [red, green, blue, alpha] = [0, 1, 2, 3].map(|k| {
                            let sum = u * input[(i + k) % 5] + v * input[(j + k) % 5];
                            ((sum.clamp(0, 510) + 1) / 2) as u8
                        });
                        let actual = recolor(u32::from_be_bytes([a, r, g, b]), &m, MatrixFlags::Default);
                        assert_eq!(actual.to_be_bytes(), [alpha, red, green, blue]);
                    }
                }
            }
        }
    }
    assert!(spec::take().contains("GP.DRAW.MATRIX"));
}

/// Every pair of linear alpha words. With directed rounding the float
/// product and sum stay on the same side of every half-integer boundary:
/// the normalization is a power of two and each such boundary is exactly
/// representable at every stage. Thus integer half-up division suffices.
#[test]
fn gamma_down_alpha_is_integer_source_over() {
    use kikizake::model::gdiplus::{gamma_rest, mix64};
    for sa in 0..=8192 {
        let rest = gamma_rest(Round::Down, sa);
        for d in 0..=8192 {
            let expected = sa + (d * (8192 - sa) + 4096) / 8192;
            assert_eq!(mix64(Round::Down, sa, d, rest), expected, "alpha {sa} destination {d}");
        }
    }
}
