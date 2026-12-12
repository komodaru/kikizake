//! Independent finite-domain laws for geometric masks at PopLayer.
//! Coordinates in the reference are sixteenths of a pixel. The 64 sample
//! centers have odd coordinates in both axes.
use kikizake::{case::checked_cases, model::run_case, spec};

fn px(v: i32) -> f32 {
    v as f32 / 16.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    Lines,
    Curve,
    Cut,
}

/// Opaque red on an opaque blue background exposes both the mask byte and
/// its complement. A missing layer or a full backing copy changes the result.
fn check(size: i32, path: &str, bounds: [i32; 4], shear: i32, route: Route, inside: impl Fn(i32, i32) -> bool) {
    let [l, t, r, b] = bounds.map(px);
    let text = format!("case mask
d2target {size} {size}
d2clear 0 0 255 255
d2path 0 wind m {path} z
d2xform 1 0 {shear} 1 0 0
d2layer {l} {t} {r} {b} 1 0
d2clear 255 0 0 255
d2poplayer
d2read
end
");
    let cases = checked_cases(&text).unwrap();
    spec::take();
    let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
    let hits = spec::take();
    assert!(hits.contains("D2D.LAYER.MASK"), "{text}");
    assert_eq!(hits.contains("D2D.LAYER.CURVE"), route != Route::Lines, "{text}");
    assert_eq!(hits.contains("D2D.LAYER.CUT"), route == Route::Cut, "{text}");
    let start = out.iter().position(|row| row.starts_with("px ")).unwrap() + 1;
    let rows = &out[start..];
    assert_eq!(rows.len(), size as usize);
    for y in 0..size {
        let mut expected = String::new();
        for x in 0..size {
            let mut samples = 0;
            for dy in (1..16).step_by(2) {
                for dx in (1..16).step_by(2) {
                    samples += i32::from(inside(16 * x + dx, 16 * y + dy));
                }
            }
            // Nearest integer to 255 n / 64, rounding a half down.
            let red = (255 * samples + 31) / 64;
            expected.push_str(&format!("{:02x}00{red:02x}ff", 255 - red));
        }
        assert_eq!(rows[y as usize], expected, "row {y}\n{text}");
    }
}

/// Every possible coverage count from 0 to 64, then every positive eighth-pixel
/// content width and height on one pixel, 16 diagonal positions and three
/// horizontal shears. Inverse mapping the samples tests the local-space cut.
#[test]
fn straight_mask_clipping_and_coverage() {
    for n in 0..=64 {
        let h = px(2 * (n / 8));
        let next = px(2 * (n / 8 + 1));
        let w = px(2 * (n % 8));
        let path = format!("0 0 1 0 1 {h} {w} {h} {w} {next} 0 {next}");
        check(1, &path, [0, 0, 16, 16], 0, Route::Lines, |x, y| (y / 2) * 8 + x / 2 < n);
    }
    for i in 1..=16 {
        let c = px(2 * i);
        let path = format!("0 0 {c} 0 0 {c}");
        for w in 1..=8 {
            for h in 1..=8 {
                for shear in -1..=1 {
                    check(1, &path, [0, 0, 2 * w, 2 * h], shear, Route::Lines, |x, y| {
                        let u = x - shear * y;
                        (0..2 * w).contains(&u) && y < 2 * h && u + y < 2 * i
                    });
                }
            }
        }
    }
}

/// The cubic with controls (32,h), (64,h) between (0,0) and (96,0)
/// is exactly (96t, 3h t(1-t)). Its constant second difference on each
/// of n equal intervals has magnitude h/n² in control-point units. The
/// quarter-pixel threshold is four sixteenths. All cuts are dyadic within
/// a chord, so its intersections before the final snap are exact in f32.
fn parabola(h: i32, left: i32, right: i32, flatten_first: bool) -> Vec<(i32, i32)> {
    let n = [1, 2, 4, 8].into_iter().find(|n| h <= 4 * n * n).unwrap();
    let width = 96 / n;
    let ordinate = |i| 3 * h * i * (n - i);
    // Evaluate the two clipped endpoints and every interior subdivision.
    (left..=right).filter(|x| *x == left || *x == right || x % width == 0).map(|x| {
        let i = (x / width).min(n - 1);
        let offset = x - i * width;
        let numerator = (width - offset) * ordinate(i) + offset * ordinate(i + 1);
        let denom = width * n * n;
        // Bezier32 rounds the fixed point subdivision to nearest. After a
        // strip cut the line vertices are snapped with the fill's ceiling.
        let bias = if flatten_first { denom - 1 } else { denom / 2 };
        (x, (numerator + bias) / denom)
    }).collect()
}

/// Every combination of nine heights around the subdivision thresholds,
/// four translations, four cuts per end and two bottom bounds. The upper
/// boundary consists of the chords of the parabola. A bottom-only cut
/// retains a cubic if both controls stay inside the strip. Other cuts
/// flatten it even when only the controls exceed the bound. For the four
/// heights divisible by 16 with at least four chords, a third bound cuts
/// the parabola itself at t = 1/4 and 3/4, both exact subdivision points.
#[test]
fn parabolic_layer_mask_clipping() {
    for h in [4, 5, 16, 17, 32, 64, 65, 80, 96] {
        for (x0, y0) in [(16, 16), (17, 16), (16, 17), (17, 17)] {
            let x1 = x0 + 96;
            let path = format!("{} {} c {} {} {} {} {} {} {} 7 {} 7",
                px(x0), px(y0), px(x0 + 32), px(y0 + h), px(x0 + 64), px(y0 + h),
                px(x1), px(y0), px(x1), px(x0));
            for left in [0, 3, 15, 24] {
                for right in [96, 93, 81, 72] {
                    let side = left != 0 || right != 96;
                    let crossing = matches!(h, 32 | 64 | 80 | 96).then_some(y0 + 9 * h / 16);
                    for bottom in [104, 128].into_iter().chain(crossing) {
                        let chords = parabola(h, left, right, side || y0 + h > bottom);
                        let route = if side || bottom < 112 { Route::Cut } else { Route::Curve };
                        check(8, &path, [x0 + left, 0, x0 + right, bottom], 0, route, |x, y| {
                            if y >= bottom.min(112) {
                                return false;
                            }
                            let (u, v) = (x - x0, y - y0);
                            chords.windows(2).any(|pair| {
                                let [(a, p), (b, q)] = [pair[0], pair[1]];
                                // On a tie the right edge is excluded. A chord
                                // descending to the right is the right edge here.
                                let cross = (v - p) * (b - a) - (q - p) * (u - a);
                                (a..b).contains(&u) && (cross > 0 || cross == 0 && p >= q)
                            })
                        });
                    }
                }
            }
        }
    }
}
