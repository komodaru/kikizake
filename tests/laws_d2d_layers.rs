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

/// the WARP byte product and source-over of the clause text, restated as integer arithmetic
fn byte_product(x: u8, k: u32) -> u8 {
    let p = u64::from(x) * u64::from(k);
    ((p + (p >> 8) + 128) >> 8) as u8
}

fn pop_pixel(source: [u8; 4], k: u32, coverage: u32, below: [u8; 4]) -> [u8; 4] {
    let scaled = source.map(|c| byte_product(byte_product(c, k), coverage));
    let inv = 255u32 - u32::from(scaled[3]);
    [0, 1, 2, 3].map(|i| {
        let back = (u32::from(below[i]) * inv + 127) / 255;
        (u32::from(scaled[i]) + back).min(255) as u8
    })
}

/// the solid fill's premultiplication: channels times the normalized alpha, rounded
fn premultiplied(red: u8, green: u8, blue: u8, alpha: u8) -> [u8; 4] {
    let af = alpha as f32 / 255.0;
    let ch = |v: u8| ((v as f32 / 255.0) * af * 255.0).round_ties_even() as u8;
    [ch(blue), ch(green), ch(red), (af * 255.0).round_ties_even() as u8]
}

fn frame(out: &[String], size: i32) -> Vec<Vec<[u8; 4]>> {
    let start = out.iter().position(|row| row.starts_with("px ")).unwrap() + 1;
    out[start..start + size as usize].iter().map(|row| {
        (0..size as usize).map(|x| {
            [0, 1, 2, 3].map(|c| u8::from_str_radix(&row[x * 8 + c * 2..x * 8 + c * 2 + 2], 16).unwrap()).try_into().unwrap()
        }).collect()
    }).collect()
}

/// Every opacity byte 0..=255 through n/255, which rounds back to itself, plus the
/// clamping and NaN cases. Four background and fill byte configurations cycle through
/// the sweep. Integer geometry keeps the coverage at 255, so each pixel of the pop is
/// exactly the byte-scaled source over the saved background.
#[test]
fn every_opacity_byte_scales_the_pop() {
    let colors: [([u8; 4], [u8; 4]); 4] = [
        ([255, 0, 0, 255], [60, 120, 180, 255]),
        ([200, 40, 90, 160], [1, 127, 254, 255]),
        ([17, 250, 3, 96], [255, 255, 255, 128]),
        ([0, 0, 0, 0], [70, 70, 70, 70]),
    ];
    let mut count = 0;
    for n in 0..=255u32 {
        let o = n as f32 / 255.0;
        for (ci, &(fill, below)) in colors.iter().enumerate() {
            if ci != (n as usize) % 4 {
                continue;
            }
            let text = format!("case opacity
d2target 2 2
d2aa aliased
d2clear {} {} {} {}
d2layer 0 0 2 2 {o}
d2fill 0 0 2 2 {} {} {} {}
d2poplayer
d2read
end
", below[0], below[1], below[2], below[3], fill[0], fill[1], fill[2], fill[3]);
            let cases = checked_cases(&text).unwrap();
            spec::take();
            let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
            assert!(spec::take().contains("D2D.LAYER"), "{text}");
            let source = premultiplied(fill[0], fill[1], fill[2], fill[3]);
            let below_px = premultiplied(below[0], below[1], below[2], below[3]);
            let want = pop_pixel(source, n, 255, below_px);
            for (y, row) in frame(&out, 2).iter().enumerate() {
                for (x, &px) in row.iter().enumerate() {
                    assert_eq!(px, want, "pixel {x},{y} byte {n} fill {fill:?} below {below:?}
{text}");
                }
            }
            count += 1;
        }
    }
    assert_eq!(count, 256);
    // clamping: out-of-range opacity saturates, NaN produces the zero byte
    for (o, k) in [(-0.5f32, 0u32), (1.5, 255), (2.0, 255), (f32::NAN, 0)] {
        let text = format!("case clamp
d2target 2 2
d2aa aliased
d2clear 60 120 180 255
d2layer 0 0 2 2 {o}
d2fill 0 0 2 2 200 40 90 160
d2poplayer
d2read
end
");
        let cases = checked_cases(&text).unwrap();
        let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
        let source = premultiplied(200, 40, 90, 160);
        let want = pop_pixel(source, k, 255, [180, 120, 60, 255]);
        for (y, row) in frame(&out, 2).iter().enumerate() {
            for (x, &px) in row.iter().enumerate() {
                assert_eq!(px, want, "pixel {x},{y} opacity {o}
{text}");
            }
        }
    }
}

/// coverage of the content rectangle as the fill law's integer edge walk: vertices snapped
/// as ceil(16 v - 8) + 7, the walk in eighths of a pixel, each pixel counting its 64 grid
/// positions of the 8x8 sample grid
fn rect_coverage(l: f32, t: f32, r: f32, b: f32, x: i32, y: i32) -> u32 {
    let snap = |v: f32| ((16.0 * v - 8.0).ceil() as i64) + 7;
    let ceil_div = |aa: i128, bb: i128| -(-aa).div_euclid(bb);
    let edges = [(snap(l), snap(t), snap(l), snap(b), -1i32), (snap(r), snap(t), snap(r), snap(b), 1i32)];
    let mut count = 0u32;
    for row in (y as i128) * 8..(y as i128) * 8 + 8 {
        let mut active = Vec::new();
        for &(ex0, ey0, ex1, ey1, d) in &edges {
            let (x0, y0, x1, y1) = (i128::from(ex0) * 8, i128::from(ey0) * 8, i128::from(ex1) * 8, i128::from(ey1) * 8);
            let (ys, ye) = (ceil_div(y0, 16), ceil_div(y1, 16));
            if ys <= row && row < ye {
                let dy = y1 - y0;
                let num = x0 * dy + (16 * row - y0) * (x1 - x0);
                active.push((ceil_div(num, 16 * dy), d));
            }
        }
        active.sort();
        let mut w = 0i32;
        for k in 0..active.len().saturating_sub(1) {
            w += active[k].1;
            if w != 0 {
                for xx in active[k].0..active[k + 1].0 {
                    if xx >> 3 == x as i128 {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

/// Every pair of sixteenth-precision content edges in [-8/16, 40/16] on a 2x2 target —
/// first sweeping X with Y covering fully, then transposed — including equal and reversed
/// edges, and both negative and beyond-target bounds. The backing bounds are the outward
/// rounding of the rectangle; inside them the coverage byte (n * 1020 + 127) >> 8 scales
/// the opacity-scaled source again. Zero and negative extents cover nothing.
#[test]
fn sixteenth_content_bounds_cover_their_pixels() {
    let positions: Vec<f32> = (-8..=40).map(|v| v as f32 / 16.0).collect();
    let source = premultiplied(200, 40, 90, 160);
    let below_px = premultiplied(60, 120, 180, 255);
    let mut count = 0usize;
    let mut counts_seen = [false; 65];
    for sweep in 0..2 {
        for &e0 in &positions {
            for &e1 in &positions {
                let (l, t, r, b) = if sweep == 0 { (e0, -0.5f32, e1, 2.5f32) } else { (-0.5f32, e0, 2.5f32, e1) };
                let text = format!("case bounds
d2target 2 2
d2aa aliased
d2clear 60 120 180 255
d2layer {l} {t} {r} {b} 1
d2fill 0 0 2 2 200 40 90 160
d2poplayer
d2read
end
");
                let cases = checked_cases(&text).unwrap();
                spec::take();
                let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
                assert!(spec::take().contains("D2D.LAYER"), "{text}");
                let (sl, sr) = if l < r { (l, r) } else { (r, l) };
                let (st, sb) = if t < b { (t, b) } else { (b, t) };
                for (y, row) in frame(&out, 2).iter().enumerate() {
                    for (x, &px) in row.iter().enumerate() {
                        let n = rect_coverage(sl, st, sr, sb, x as i32, y as i32);
                        counts_seen[n as usize] = true;
                        let coverage = ((n * 4 * 255 + 0x7f) >> 8) as u32;
                        let want = if coverage != 0 {
                            pop_pixel(source, 255, coverage, below_px)
                        } else {
                            below_px
                        };
                        assert_eq!(px, want, "pixel {x},{y} rect {l},{t},{r},{b}
{text}");
                    }
                }
                count += 1;
            }
        }
    }
    assert_eq!(count, 2 * 49 * 49);
    // the enumeration is only meaningful if the coverage byte actually varies
    assert!(counts_seen[0] && counts_seen[64], "extremes {counts_seen:?}");
    assert!(counts_seen.iter().filter(|&&s| s).count() > 8, "spread {counts_seen:?}");
}

/// Every brush alpha byte 0..=255 with every brush opacity and layer opacity in
/// sixteenths of [0, 1] — 74k compositions. The brush alpha over 255 is multiplied by
/// the clamped brush opacity and then by the clamped layer opacity in f32, and the
/// result is converted to the opacity byte once: the same pop as every other layer.
/// The lattice is dense enough that the orderings differ on it: multiplying the two
/// opacities first, or skipping the layer opacity, changes some byte of the grid.
#[test]
fn every_solid_opacity_brush_combination() {
    let below_px = premultiplied(60, 120, 180, 255);
    let source = premultiplied(255, 0, 0, 255);
    let mut count = 0usize;
    let mut reordered_differ = 0usize;
    let mut plain_differs = 0usize;
    for alpha in 0..=255u32 {
        for nb in 0..=16u32 {
            for nl in 0..=16u32 {
                let bo = nb as f32 / 16.0;
                let lo = nl as f32 / 16.0;
                let text = format!("case brush
d2target 1 1
d2aa aliased
d2clear 60 120 180 255
d2layer 0 0 1 1 {lo} solid 10 20 30 {alpha} {bo}
d2fill 0 0 1 1 255 0 0 255
d2poplayer
d2read
end
");
                let cases = checked_cases(&text).unwrap();
                spec::take();
                let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
                assert!(spec::take().contains("D2D.LAYER"), "{text}");
                let af = alpha as f32 / 255.0;
                let o = (af * bo) * lo;
                let k = (o * 255.0).round_ties_even().clamp(0.0, 255.0) as u32;
                let want = pop_pixel(source, k, 255, below_px);
                let px = frame(&out, 1)[0][0];
                assert_eq!(px, want, "alpha {alpha} bo {bo} lo {lo}
{text}");
                // decisiveness instrumentation: the implementation order (alpha*bo)*lo
                // against the reassociation alpha*(bo*lo), and against ignoring the brush
                let other = (af * (bo * lo) * 255.0).round_ties_even().clamp(0.0, 255.0) as u32;
                reordered_differ += usize::from(other != k);
                let plain = (lo * 255.0).round_ties_even().clamp(0.0, 255.0) as u32;
                plain_differs += usize::from(plain != k);
                count += 1;
            }
        }
    }
    assert_eq!(count, 256 * 17 * 17);
    assert!(reordered_differ > 0, "reordering invisible on the grid");
    assert!(plain_differs > 1000, "brush rarely decisive: {plain_differs}");
    // clamping representatives: negative and above-one opacities clamp individually
    for (bo, lo) in [(-0.5f32, 0.5f32), (1.5, 0.5), (0.5, -0.5), (0.5, 1.5)] {
        let text = format!("case brushclamp
d2target 1 1
d2aa aliased
d2clear 60 120 180 255
d2layer 0 0 1 1 {lo} solid 10 20 30 200 {bo}
d2fill 0 0 1 1 255 0 0 255
d2poplayer
d2read
end
");
        let cases = checked_cases(&text).unwrap();
        let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
        let af = 200.0f32 / 255.0;
        let o = (af * bo.clamp(0.0, 1.0)) * lo.clamp(0.0, 1.0);
        let k = (o * 255.0).round_ties_even().clamp(0.0, 255.0) as u32;
        let want = pop_pixel(source, k, 255, below_px);
        assert_eq!(frame(&out, 1)[0][0], want, "bo {bo} lo {lo}
{text}");
    }
}

