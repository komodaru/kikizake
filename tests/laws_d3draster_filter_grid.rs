//! Texture coordinates, weighted sums, LOD and view-relative addressing.
mod d3draster_grid;
use d3draster_grid::operation;
use kikizake::model::d3draster::{self as r, FilterPick, Level};

fn bits(v: f32) -> i64 {
    i64::from(v.to_bits())
}

/// Negative coordinates use a mathematical floor even just below a texel boundary.
#[test]
fn signed_texel_coordinates() {
    for n in 1..=64 {
        for k in -2048i64..=2048 {
            let c = k as f32 / 1024.0;
            let s = k * i64::from(n);
            assert_eq!(r::point_texel(c, n), s.div_euclid(1024));
            let fixed = (s - 512).div_euclid(4);
            assert_eq!(r::split(c, n), (fixed >> 8, fixed & 255));
        }
    }
}

/// Every 8-bit weight pair and all 16 corners of the four-dimensional
/// texel cube. These dyadic sums require no intermediate rounding.
#[test]
fn bilinear_tensor_weights() {
    let wide = operation("d3d11.widebilinear");
    for mask in 0..16 {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| if mask & (1 << i) == 0 { -1i64 } else { 1 });
        let [aa, bb, cc, dd] = [a, b, c, d].map(|v| bits(v as f32));
        for u in 0..256 {
            for v in 0..256 {
                let exact = a * (256 - u) * (256 - v) + b * u * (256 - v) + c * (256 - u) * v + d * u * v;
                assert_eq!(wide(&[aa, bb, cc, dd, u, v]).unwrap(), [bits(exact as f32 / 65536.0)]);
            }
        }
    }
    // Distinct signs and payloads expose NaN operand priority and quieting.
    for a in [0x3f80_0000u32, 0x7f80_0001, 0xffc0_0002] {
        for b in [0x3e80_0000u32, 0xff80_0003, 0x7fc0_0004] {
            for k in 0..256 {
                let t = k as f32 / 256.0;
                let expected = if a != 0x3f80_0000 {
                    a | 0x0040_0000
                } else if b != 0x3e80_0000 {
                    b | 0x0040_0000
                } else {
                    (1.0 - 0.75 * t).to_bits()
                };
                assert_eq!(r::lerp_sse(f32::from_bits(a), f32::from_bits(b), t).to_bits(), expected);
            }
        }
    }
}

/// Every red/blue pair combined with two different green channels that
/// themselves run over all pairs, in both storage layouts.
#[test]
fn sibling_texels_share_red_and_blue() {
    let pair = operation("d3d11.packedpair");
    for red in 0..=255 {
        for blue in 0..=255 {
            let left = 255 - blue;
            let right = red ^ 0x55;
            for (layout, [a, b, c, d]) in [(0, [red, left, blue, right]), (1, [left, red, right, blue])] {
                for (side, green) in [(0, left), (1, right)] {
                    let expected = [red, green, blue, 255].map(|v| bits((v as f64 / 255.0) as f32));
                    assert_eq!(pair(&[a, b, c, d, layout, side]).unwrap(), expected);
                }
            }
        }
    }
}

#[test]
fn footprint_and_mipmap_selection() {
    for du in -8..=8i32 {
        for dv in -8..=8i32 {
            for eu in -8..=8i32 {
                for ev in -8..=8i32 {
                    let vertex = |u: i32, v: i32| [(u - 3) as f32 / 32.0, (v + 7) as f32 / 32.0];
                    let rho = r::quad_span([vertex(0, 0), vertex(du, dv), vertex(eu, ev)], 4, 8);
                    let squared = |u: i32, v: i32| u * u + 4 * v * v;
                    let n = squared(du, dv).max(squared(eu, ev));
                    assert_eq!(rho, f64::from(n).sqrt() / 8.0);
                    assert_eq!(
                        r::filter_pick(1, false, rho, rho.log2()),
                        if n <= 64 { FilterPick::Mag } else { FilterPick::Min }
                    );
                }
            }
        }
    }
    // Half weight steps include both integer levels and all rounding ties.
    for count in 1..=16 {
        for k in 1..=16 * 512 {
            let lod = f64::from(k) / 512.0;
            for point in [false, true] {
                let want = if count == 1 {
                    FilterPick::Min
                } else if point {
                    FilterPick::Mip(Level::One(((k + 256) / 512).min(count - 1)))
                } else if k % 512 == 0 || k / 512 >= count - 1 {
                    FilterPick::Mip(Level::One((k / 512).min(count - 1)))
                } else {
                    FilterPick::Mip(Level::Two(k / 512, i64::from((k % 512).div_ceil(2))))
                };
                assert_eq!(r::filter_pick(count, point, lod.exp2(), lod), want);
            }
        }
    }
}

/// Enumerate every nonempty mip interval and relative level through
/// one past the last. Cube array indices are in faces.
#[test]
fn view_relative_subresources() {
    let reach = operation("d3d11.sampleReach");
    for (dim, view, slices, stride) in
        [(1, 2, 1, 1), (1, 3, 8, 1), (2, 4, 1, 1), (2, 5, 8, 1), (3, 8, 8, 8), (2, 9, 6, 6), (2, 10, 48, 6)]
    {
        for slice in (0..slices).step_by(stride) {
            for total in 1..=15 {
                for base in 0..total {
                    for count in 1..=total - base {
                        for i in 0..=count {
                            let want = if i == count {
                                [base, count, -1, -1]
                            } else {
                                [base, count, base + i, slice * total + base + i]
                            };
                            let check = |n| {
                                let args = [dim, view, total, slices, base, n, slice, i];
                                assert_eq!(reach(&args).unwrap(), want, "{args:?}");
                            };
                            check(count);
                            if count == total - base {
                                check(i64::from(u32::MAX));
                            }
                        }
                    }
                }
            }
        }
    }
}
