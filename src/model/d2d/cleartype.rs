//! Direct2D software target, opaque RGB. Ink uses gamma 1.8 and contrast 0.5.
//! Coverage is the RGB triplet from DirectWrite NATURAL_SYMMETRIC.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    color: [f32; 3],
    opacity: f32,
    contrast: f64,
}

impl Ink {
    pub fn new([r, g, b, a]: [f32; 4], opacity: f32) -> Option<Self> {
        if ![r, g, b, a, opacity].iter().all(|v| (0.0..=1.0).contains(v)) {
            return None;
        }
        let luma = 0.30 * f64::from(r) + 0.59 * f64::from(g) + 0.11 * f64::from(b);
        let contrast = 0.5 * (3.0 - 4.0 * luma).clamp(0.0, 1.0);
        Some(Self { color: [r, g, b], opacity: a * opacity, contrast })
    }

    pub fn over(self, under: [u8; 3], coverage: [u8; 3]) -> [u8; 3] {
        let [red, green, blue] = self.color;
        let [r, g, b] = under;
        let [ar, ag, ab] = coverage;
        let channel = |ink: f32, background: u8, mask: u8| {
            let a = f64::from(mask) / 255.0;
            let x = (255.0 * (1.0 + self.contrast) * a / (1.0 + self.contrast * a)).round() / 255.0;
            let w = x * (1.0 - x);
            let p = (255.0 * x - 256.0 * w * (0.8911 * x + 0.3234)).round();
            let q = (65536.0 / 255.0 * w * (0.1469 * x + 1.4644)).round();
            // The correction and the final interpolation use different midpoint rules.
            let f = ink * 255.0;
            let v = p + (q * f64::from(f.round()) / 256.0).floor();
            let n = f64::from((super::single(v) * self.opacity).round());
            let b = f64::from(background);
            super::rnd_up(super::single(b + (f64::from(f.round_ties_even()) - b) * n / 255.0))
        };
        [channel(red, r, ar), channel(green, g, ag), channel(blue, b, ab)]
    }
}

/// Five scanlines with counts for three six-sample windows per line.
/// The level is the single-precision value passed to DirectWrite.
pub fn level_mask(rows: [[u8; 3]; 5], level: f32) -> Option<[u8; 3]> {
    if !(0.0..=1.0).contains(&level) || rows.iter().flatten().any(|&count| count > 6) {
        return None;
    }
    let other = 1.0 - level;
    let mut sums = [0_u32; 3];
    for (row, weight) in rows.into_iter().zip([4, 9, 10, 9, 4]) {
        let green = f32::from(row[1]);
        for (channel, (sum, count)) in sums.iter_mut().zip(row).enumerate() {
            // The middle window bypasses interpolation. Evaluating even
            // identical operands at level 0.007 can lose a half-byte tie.
            let mixed = if channel == 1 {
                green
            } else {
                f32::from(count) * level + green * other
            };
            let byte = u32::from(super::rnd_up(mixed * 42.5));
            *sum = sum.checked_add(byte.checked_mul(weight)?)?;
        }
    }
    // Truncate to a count out of 216 before rounding to a byte.
    let mut result = [0; 3];
    for (out, sum) in result.iter_mut().zip(sums) {
        let count = sum.checked_mul(6)? / 255;
        *out = u8::try_from(count.checked_mul(255)?.checked_add(108)? / 216).ok()?;
    }
    Some(result)
}
