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

fn check_mask(text: &str, expected: &[String]) {
    let case = checked_cases(text).unwrap();
    spec::take();
    let got = run_case(&case[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
    assert!(spec::take().contains(clause::D2D_OPACITY.as_str()));
    let start = got.iter().position(|line| line.starts_with("px ")).unwrap() + 1;
    assert_eq!(&got[start..], expected, "{text}");
}

fn check_translation(bitmap: &str, [dx, dy]: [i32; 2], x: i32, y: i32) {
    let width = 192.0 / dx as f32;
    let height = 192.0 / dy as f32;
    let u = width * x as f32 / 512.0;
    let v = height * y as f32 / 512.0;
    let expected = format!("{:02x}", filtered_byte([255, 0, 165, 96], x, y)).repeat(4);
    let text = format!("case translated
d2target 1 1
d2dpi {dx} {dy}
d2aa aliased
d2bmp 0 2 2 {bitmap}
d2opacitymask 0 graphics 255 255 255 255 {} {} {} {} null
d2read
end
", -u, -v, width - u, height - v);
    check_mask(&text, &[expected]);
}

/// All 256 x 256 pairs of filter weights, each for BGRA and A8.
/// Unequal, nonmonotone alpha taps expose vertical truncation and the
/// order of the two interpolation passes. The target uses a unit transform
/// and the whole 2 x 2 source, translated by (-x/256, -y/256).
#[test]
fn every_unit_translation_mask_weight() {
    let mut checked = 0;
    for x in 0..256 {
        for y in 0..256 {
            for bitmap in ["000000ff00000000000000a500000060", "a8 ff00a560"] {
                check_translation(bitmap, [96, 96], x, y);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 2 * 256 * 256);
}

/// Device-space translation is invariant under independent dyadic changes
/// to the logical bitmap and target extents. Use both anisotropic target
/// orientations and the 16 weights 0, 17, ..., 255 on each source axis.
#[test]
fn every_anisotropic_mask_translation() {
    let mut checked = 0;
    for bx in [48, 96, 192, 384] {
        for by in [48, 96, 192, 384] {
            let bitmap = format!("a8 dpi {bx} {by} ff00a560");
            for target in [[48, 192], [192, 48]] {
                for x in (0..256).step_by(17) {
                    for y in (0..256).step_by(17) {
                        check_translation(&bitmap, target, x, y);
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 4 * 4 * 2 * 16 * 16);
}

fn extents() -> impl Iterator<Item = (usize, usize)> {
    [2, 4, 8].into_iter().flat_map(|w| [2, 4, 8].map(|h| (w, h)))
}

/// Each stripe changes once, between columns zero and one. Source widths
/// 13/8 and heights 3/2 with these power-of-two extents make the normalized
/// inverse X slope exactly one binary32 ulp below the rational value.
/// Adding an origin of 1/8 texel before differencing crosses a binade and
/// rounds the slope back up. At origin zero every interior tap falls just
/// below a weight boundary. Compute those weights directly in 1/256 texels.
fn check_stripe(bitmap: &str, inverted: bool, width: usize, height: usize, left: usize, swap: bool) {
    let (w, h, axes) = if swap { (height, width, "0 1 1 0") } else { (width, height, "1 0 0 1") };
    let source = if left == 0 { "0 0 1.625 1.5" } else { "0.125 0 1.75 1.5" };
    let text = format!("case stripe
d2target {w} {h}
d2aa aliased
d2bmp 0 {bitmap}
d2xform {axes} 0 0
d2opacitymask 0 graphics 255 255 255 255 0 0 {width} {height} {source}
d2read
end
");
    let expected: Vec<String> = (0..h).map(|y| {
        (0..w).map(|x| {
            let i = if swap { y } else { x };
            let center = left + 13 * 16 * (2 * i + 1) / width;
            let weight = center.saturating_sub(128 + usize::from(left == 0)).min(256);
            let bright = if inverted { 256 - weight } else { weight };
            let byte = filtered_byte([0, 255, 0, 255], bright as i32, 0);
            format!("{byte:02x}").repeat(4)
        }).collect()
    }).collect();
    check_mask(&text, &expected);
}

/// All 9 source sizes × 9 destination sizes × 2 formats × 2 stripe
/// polarities × 2 source origins × 2 axis orders.
#[test]
fn every_dyadic_stripe_basis() {
    let mut checked = 0;
    for (w, h) in extents() {
        for (prefix, black, white) in [("a8 ", "00", "ff"), ("", "00000000", "000000ff")] {
            for inverted in [false, true] {
                let (a, b) = if inverted { (white, black) } else { (black, white) };
                let row = format!("{a}{}", b.repeat(w - 1));
                let bitmap = format!("{w} {h} {prefix}{}", row.repeat(h));
                for (width, height) in extents() {
                    for left in [0, 32] {
                        for swap in [false, true] {
                            check_stripe(&bitmap, inverted, width * 2, height, left, swap);
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 9 * 9 * 16);
}
