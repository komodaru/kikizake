//! Finite implementation checks for GdiPlus.Linear.sin_up and Conv.level_clamps.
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
    assert!(spec::take().contains("GP.CONV.NARROW.PREMULTIPLIED"));
}
