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

#[test]
fn measured_color_midpoints_and_alpha() {
    use kikizake::rng::XorShift32;
    let mut rng = XorShift32::new(0x1256);
    let mut rows = include_str!("fixtures/d2d-colors-x86-cp932.txt").lines();
    for i in 0..638_u16 {
        let (color, opacity) = if i < 510 {
            let n = f32::from(i % 255);
            ([(n + 0.5) / 255.0, (254.5 - n) / 255.0, 0.3, 1.0], if i < 255 { 1.0 } else { 0.5 })
        } else {
            if i == 510 {
                rng = XorShift32::new(0x1256);
            }
            let mut unit = || f32::from(u16::try_from(rng.next() % 257).unwrap()) / 256.0;
            ([unit(), unit(), unit(), unit()], unit())
        };
        let [_, red, green, blue] = rng.next().to_be_bytes();
        let ink = Ink::new(color, opacity).unwrap();
        let mut line = format!("{i} {red:02x}{green:02x}{blue:02x}");
        for mask in [[92; 3], [213, 128, 43], [227; 3], [255; 3]] {
            let [r, g, b] = ink.over([red, green, blue], mask);
            line.push_str(&format!(" {r:02x}{g:02x}{b:02x}"));
        }
        assert_eq!(rows.next(), Some(line.as_str()), "input {i}");
    }
    assert_eq!(rows.next(), None);
}

#[test]
fn intermediate_levels_on_a_sloping_edge() {
    use kikizake::model::d2d::cleartype::level_mask;
    let mut lines = include_str!("fixtures/d2d-levels-x86-cp932.txt").lines();
    for (denominator, c) in [256_u16, 1000].into_iter().flat_map(|d| (0..=d).map(move |c| (d, c))) {
        let mut fields = lines.next().unwrap().split_ascii_whitespace();
        assert_eq!(fields.next().unwrap().parse::<u16>().unwrap(), denominator);
        assert_eq!(fields.next().unwrap().parse::<u16>().unwrap(), c);
        let level = f32::from(c) / f32::from(denominator);
        for y in 20..26 {
            let edge = 6 + (31 - y) * 5 / 6;
            for x in edge - 1..=edge + 1 {
                // The diagonal advances one horizontal sample per scanline.
                let rows = std::array::from_fn(|i| {
                    let left = (32 - y) * 5 - 1 - i as i32;
                    [-2, 0, 2].map(|shift| ((x - 6) * 6 + shift + 6 - left).clamp(0, 6) as u8)
                });
                let [r, g, b] = level_mask(rows, level).unwrap();
                assert_eq!(fields.next().unwrap(), format!("{r:02x}{g:02x}{b:02x}"), "level {level} at {x},{y}");
            }
        }
        assert!(fields.next().is_none());
    }
    assert!(lines.next().is_none());
    assert!(level_mask([[0; 3]; 5], f32::NAN).is_none());
    assert!(level_mask([[0; 3]; 5], 1.01).is_none());
    assert!(level_mask([[7; 3]; 5], 0.0).is_none());
}
