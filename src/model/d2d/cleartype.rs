//! Direct2D software target, opaque RGB. Ink::over uses gamma 1.8 and contrast 0.5.
//! Coverage uses three six-sample windows in DirectWrite RGB order.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    color: [f32; 3],
    opacity: f32,
    contrast: f64,
}

/// Only the four measured settings for ClearType level zero.
/// Explicit GRAYSCALE text antialiasing is outside this model.
#[derive(Clone, Copy, Debug)]
pub enum ZeroParams {
    Linear,
    LinearContrastHalf,
    Gamma18,
    Gamma18ContrastHalf,
}

/// The rendering parameter selects the branch, even on achromatic pixels.
#[derive(Clone, Copy, Debug)]
pub enum Coverage {
    Zero { mask: u8, params: ZeroParams },
    /// RGB order, gamma 1.8 and contrast 0.5.
    Positive([u8; 3]),
}

impl Coverage {
    /// Use the same gamma 1.8 and contrast 0.5 as Ink::over.
    pub fn from_rows(rows: [[u8; 3]; 5], level: f32) -> Option<Self> {
        let rgb = level_mask(rows, level)?;
        Some(if level == 0.0 {
            Self::Zero { mask: rgb[1], params: ZeroParams::Gamma18ContrastHalf }
        } else {
            Self::Positive(rgb)
        })
    }

    /// Swap the outer coverages before compositing, leaving the ink in RGB order.
    pub fn bgr(self) -> Self {
        match self {
            Self::Positive([r, g, b]) => Self::Positive([b, g, r]),
            Self::Zero { .. } => self,
        }
    }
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

    /// Existing per-channel path. Equal bytes alone do not imply level zero.
    pub fn over(self, under: [u8; 3], coverage: [u8; 3]) -> [u8; 3] {
        let [red, green, blue] = self.color;
        let [r, g, b] = under;
        let [ar, ag, ab] = coverage;
        let channel = |ink: f32, background, mask| {
            let source = ink * 255.0;
            let n = self.weight(mask, f64::from(source.round()), ZeroParams::Gamma18ContrastHalf);
            Self::blend(background, source, n)
        };
        [channel(red, r, ar), channel(green, g, ag), channel(blue, b, ab)]
    }

    pub fn over_coverage(self, under: [u8; 3], coverage: Coverage) -> [u8; 3] {
        match coverage {
            Coverage::Positive(rgb) => self.over(under, rgb),
            Coverage::Zero { mask, params } => {
                let source = self.color.map(|c| c * 255.0);
                let [r, g, b] = source.map(f64::from);
                // One correction for all channels. Round only after the 1:2:1 mix.
                let correction = ((r + 2.0 * g + b) / 4.0).round();
                let n = self.weight(mask, correction, params);
                let [red, green, blue] = source;
                let [br, bg, bb] = under;
                [Self::blend(br, red, n), Self::blend(bg, green, n), Self::blend(bb, blue, n)]
            }
        }
    }

    fn weight(self, mask: u8, correction: f64, params: ZeroParams) -> f64 {
        use ZeroParams::*;
        let k = match params {
            Linear | Gamma18 => 0.0,
            LinearContrastHalf | Gamma18ContrastHalf => self.contrast,
        };
        let a = f64::from(mask) / 255.0;
        let z = (255.0 * (1.0 + k) * a / (1.0 + k * a)).round();
        let v = match params {
            Linear | LinearContrastHalf => z,
            Gamma18 | Gamma18ContrastHalf => {
                let x = z / 255.0;
                let w = x * (1.0 - x);
                let p = (255.0 * x - 256.0 * w * (0.8911 * x + 0.3234)).round();
                let q = (65536.0 / 255.0 * w * (0.1469 * x + 1.4644)).round();
                p + (q * correction / 256.0).floor()
            }
        };
        f64::from((super::single(v) * self.opacity).round())
    }

    fn blend(background: u8, source: f32, n: f64) -> u8 {
        let b = f64::from(background);
        let f = f64::from(source.round_ties_even());
        super::rnd_up(super::single(b + (f - b) * n / 255.0))
    }
}

/// NATURAL (mode 4) uses one scanline. Multiplication by 255 and division
/// by six round separately in binary32, unlike NATURAL_SYMMETRIC (#758).
pub fn natural_mask(row: [u8; 3], level: f32) -> Option<[u8; 3]> {
    if !(0.0..=1.0).contains(&level) || row.iter().any(|&count| count > 6) {
        return None;
    }
    let [red, green, blue] = row;
    let center = f32::from(green);
    let mix = |count| f32::from(count) * level + center * (1.0 - level);
    Some([mix(red), center, mix(blue)].map(|value| super::rnd_up(value * 255.0 / 6.0)))
}

/// NATURAL_SYMMETRIC (mode 5).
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

/// Legacy DWRITE_RENDERING_MODE values accepted by CreateCustomRenderingParams.
#[derive(Clone, Copy, Debug)]
pub enum Rendering {
    Default,
    Aliased,
    GdiClassic,
    GdiNatural,
    Natural,
    NaturalSymmetric,
    Outline,
}

/// Requested text antialiasing for an opaque software DC.
#[derive(Clone, Copy, Debug)]
pub enum TextAa {
    Default,
    ClearType,
    Grayscale,
    Aliased,
}

/// Explicit setting with the same pixels, or the deferred EndDraw error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextOutcome {
    ClearType,
    Grayscale,
    Aliased,
    InvalidArgument,
}

impl Rendering {
    /// DrawGlyphRun, natural measuring mode, opaque BGRA software DC (#758).
    pub fn text_outcome(self, aa: TextAa) -> TextOutcome {
        use TextOutcome as Out;
        match (self, aa) {
            (Self::Aliased, TextAa::Default | TextAa::Aliased) => Out::Aliased,
            (Self::Aliased, _) | (Self::Outline, TextAa::ClearType) => Out::InvalidArgument,
            (Self::Outline, TextAa::Default) | (_, TextAa::Grayscale) => Out::Grayscale,
            (Self::Default | Self::Outline, TextAa::Aliased) => Out::Aliased,
            (_, TextAa::Aliased) => Out::InvalidArgument,
            (_, TextAa::Default | TextAa::ClearType) => Out::ClearType,
        }
    }
}

/// Coverage source for OUTLINE with grayscale text on the opaque software DC.
/// The opaque text mask is distinct from the coverage of a filled path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlineCoverage {
    FilledPath,
    OpaqueText,
}

/// A uniform gradient or bitmap still uses the path coverage (#758).
#[derive(Clone, Copy, Debug)]
pub enum OutlineBrush {
    Solid(Ink),
    LinearGradient,
    RadialGradient,
    Bitmap,
}

impl OutlineBrush {
    /// The decision precedes conversion to an eight-bit alpha.
    pub fn grayscale_outline(self) -> OutlineCoverage {
        match self {
            Self::Solid(ink) if ink.opacity >= 1.0 => OutlineCoverage::OpaqueText,
            Self::Solid(_) | Self::LinearGradient | Self::RadialGradient | Self::Bitmap => OutlineCoverage::FilledPath,
        }
    }
}

/// First lit 1/1024-pixel phase at the vertical edge of fixture glyph 1.
/// Only for the opaque white ALIASED outline at baseline y=32, sampled at y=30.
pub fn triangle_aliased_edge(ppem: u8) -> Option<u16> {
    const FIRST: [u16; 32] = [
        497, 496, 494, 492, 491, 489, 487, 485,
        484, 482, 480, 479, 477, 475, 474, 472,
        470, 468, 467, 465, 463, 462, 460, 458,
        456, 455, 453, 451, 515, 515, 514, 515,
    ];
    FIRST.get(usize::from(ppem.checked_sub(10)?)).copied()
}

/// White at the half-pixel right edge of fixture glyph 1, two rows above the baseline.
/// The transformed em vectors are (u, step/2) and (0, v), in pixels.
pub fn triangle_shear_lit(u: u8, v: u8, step: i8) -> Option<bool> {
    let measured = |x| matches!(x, 24 | 28 | 32 | 36 | 37);
    if !measured(u) || !measured(v) || !(-48..=48).contains(&step) {
        return None;
    }
    // Largest singular value <= 37.5. Double both em vectors for an integer test.
    let margin = |x| 75_i32.pow(2).checked_sub(i32::from(x).checked_mul(2)?.checked_pow(2)?);
    let shear = i32::from(step).checked_mul(75)?.checked_pow(2)?;
    Some(shear <= margin(u)?.checked_mul(margin(v)?)?)
}
