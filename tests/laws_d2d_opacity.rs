//! Direct2D opacity-mask filtering on a one-pixel transparent target.
use kikizake::{case::checked_cases, model::run_case, spec::{self, clause}};

/// The vertical pass keeps seven fractional bits, then the horizontal
/// pass truncates back to the same grid. The opaque white brush exposes
/// this result directly, rounded to the nearest byte with ties to even.
fn filtered_byte(alpha: [i32; 4], x: i32, y: i32) -> i32 {
    let column = |top: i32, bottom: i32| (256 * top + y * (bottom - top)) / 2;
    let left = column(alpha[0], alpha[2]);
    let right = column(alpha[1], alpha[3]);
    let scaled = (256 * left + x * (right - left)) / 256;
    let byte = scaled / 128;
    let fraction = scaled % 128;
    byte + i32::from(fraction > 64 || fraction == 64 && byte % 2 == 1)
}

/// All 256 x 256 pairs of filter weights, each for BGRA and A8.
/// Unequal, nonmonotone alpha taps expose vertical truncation and the
/// order of the two interpolation passes. The target uses a unit transform
/// and the whole 2 x 2 source, translated by (-x/256, -y/256).
#[test]
fn every_unit_translation_mask_weight() {
    let alpha = [255, 0, 165, 96];
    let mut checked = 0;
    for x in 0..256 {
        for y in 0..256 {
            let u = x as f32 / 256.0;
            let v = y as f32 / 256.0;
            let expected = format!("{:02x}", filtered_byte(alpha, x, y)).repeat(4);
            for bitmap in ["000000ff00000000000000a500000060", "a8 ff00a560"] {
                let text = format!("case translated
d2target 1 1
d2aa aliased
d2bmp 0 2 2 {bitmap}
d2opacitymask 0 graphics 255 255 255 255 {} {} {} {} null
d2read
end
", -u, -v, 2.0 - u, 2.0 - v);
                let case = checked_cases(&text).unwrap();
                spec::take();
                let got = run_case(&case[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
                assert!(spec::take().contains(clause::D2D_OPACITY.as_str()));
                assert_eq!(got.last(), Some(&expected), "{text}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 2 * 256 * 256);
}
