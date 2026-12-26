//! Direct2D software target, opaque RGB, gamma 1.8, contrast 0.5, ClearType level 1.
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
        std::array::from_fn(|i| {
            let a = f64::from(coverage[i]) / 255.0;
            let x = (255.0 * (1.0 + self.contrast) * a / (1.0 + self.contrast * a)).round() / 255.0;
            let w = x * (1.0 - x);
            let p = (255.0 * x - 256.0 * w * (0.8911 * x + 0.3234)).round();
            let q = (65536.0 / 255.0 * w * (0.1469 * x + 1.4644)).round();
            // The correction and the final interpolation use different midpoint rules.
            let f = self.color[i] * 255.0;
            let v = p + (q * f64::from(f.round()) / 256.0).floor();
            let n = f64::from((super::single(v) * self.opacity).round());
            let b = f64::from(under[i]);
            super::rnd_up(super::single(b + (f64::from(f.round_ties_even()) - b) * n / 255.0))
        })
    }
}
