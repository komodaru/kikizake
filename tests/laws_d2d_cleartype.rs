//! Direct2D ClearType on an opaque RGB software target (#758).
use kikizake::model::d2d::cleartype::Ink;

const COLORS: [[f32; 4]; 5] = [
    [0.0, 0.0, 0.0, 1.0],
    [1.0, 1.0, 1.0, 1.0],
    [0.9, 0.3, 0.1, 1.0],
    [0.1, 0.6, 0.8, 0.7],
    [0.5, 0.5, 0.5, 0.25],
];
const OPACITY: [f32; 4] = [1.0, 0.5, 0.375, 0.8];
const UNDER: [u8; 3] = [51, 102, 26];

// Rational arithmetic for the two contrast endpoints. Of these inks only white
// has zero contrast. The others have luminance at or below one half.
fn expected(a: u8, ink: usize, channel: usize, opacity: f32) -> u8 {
    let nearest = |n: i64, d: i64| (2 * n + d) / (2 * d);
    let a = i64::from(a);
    let c = if ink == 1 { a } else { nearest(765 * a, 510 + a) };
    let w = c * (255 - c);
    let d = 10_000 * 255_i64.pow(3);
    let p = nearest(c * d - 256 * w * (8911 * c + 3234 * 255), d);
    let q = nearest(65536 * w * (1469 * c + 14644 * 255), 255 * d);
    let correction = [[0; 3], [255; 3], [230, 77, 26], [26, 153, 204], [128; 3]];
    let source = [[0; 3], [255; 3], [230, 76, 26], [26, 153, 204], [128; 3]];
    let v = u16::try_from(p + q * correction[ink][channel] / 256).unwrap();
    let weight = (f32::from(v) * (COLORS[ink][3] * opacity)).round();
    let n = (0..=255_u16).find(|&i| f32::from(i).to_bits() == weight.to_bits()).unwrap();
    let n = i64::from(n);
    let sum = (255 - n) * i64::from(UNDER[channel]) + n * source[ink][channel];
    u8::try_from(nearest(sum, 255)).unwrap()
}

#[test]
fn all_coverage_bytes_for_five_inks() {
    for (i, color) in COLORS.into_iter().enumerate() {
        for opacity in OPACITY {
            let ink = Ink::new(color, opacity).unwrap();
            for a in 0..=255_u8 {
                let mask = [a, a.rotate_left(3), 255 - a];
                let want = std::array::from_fn(|j| expected(mask[j], i, j, opacity));
                assert_eq!(ink.over(UNDER, mask), want, "{color:?} {opacity} {mask:?}");
            }
        }
    }
}

#[test]
fn measured_rgb_triplets() {
    let rows = include_str!("fixtures/d2d-cleartype-x86-cp932.txt");
    let mut seen = std::collections::BTreeSet::new();
    for row in rows.lines() {
        let (input, rgb) = row.rsplit_once(' ').unwrap();
        let fields: Vec<_> = input.split_whitespace().map(|v| v.parse::<u8>().unwrap()).collect();
        let [o, c, r, g, b]: [u8; 5] = fields.try_into().unwrap();
        assert!(seen.insert((o, c, r, g, b)), "{row}");
        let ink = Ink::new(COLORS[usize::from(c)], OPACITY[usize::from(o)]).unwrap();
        let [red, green, blue] = ink.over(UNDER, [r, g, b]);
        assert_eq!(format!("{red:02x}{green:02x}{blue:02x}"), rgb, "{row}");
    }
    assert_eq!(seen.len(), 2160);
}
