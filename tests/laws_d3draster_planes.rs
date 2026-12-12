//! Independent integer and barycentric oracles for rasterizer planes.
mod d3draster_grid;
use d3draster_grid::operation;
use kikizake::model::d3draster as r;

fn bits(v: f32) -> i64 {
    i64::from(v.to_bits())
}

/// For k/1024 in NDC, width in whole pixels and origin in half pixels,
/// the transformed coordinate is a multiple of 1/8 of a snapped unit.
fn snapped(k: i64, width: i64, origin: i64) -> i64 {
    let n = origin * 1024 + (k + 1024) * width;
    let floor = n.div_euclid(8);
    let rem = n.rem_euclid(8);
    floor + i64::from(rem > 4 || (rem == 4 && floor % 2 != 0))
}

#[test]
fn clip_and_viewport_quantization() {
    for k in -2048i64..=2048 {
        assert_eq!(r::vp10(k as f32 / 128.0), (k / 128) as f32);
        let t = k as f32 / 1024.0;
        for width in 1..=16 {
            let height = 17 - width;
            for origin in -3..=3 {
                let vp = [origin as f32 / 2.0, -(origin as f32) / 2.0, width as f32, height as f32, 0.25, 0.75];
                let xy = |p| (snapped(p, width, origin), snapped(p, height, -origin));
                for w in [0.5, 1.0, 2.0, 4.0] {
                    let vertex = [t * w, -t * w, t * w, w];
                    assert_eq!(r::viewport_xy(vp, &vertex), xy(k));
                    for clip in [false, true] {
                        let z = if clip { t.clamp(0.0, 1.0) } else { t };
                        assert_eq!(
                            r::made_screen(vp, &vertex, clip),
                            (xy(k.clamp(-1024, 1024)), 0.25 + z / 2.0, 1.0 / w)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn viewport_depth_bounds() {
    for a in 0..=16 {
        for b in 0..=16 {
            let (lo, hi) = (a as f32 / 16.0, b as f32 / 16.0);
            for k in -64..=128 {
                let depth = |s| ((64 - s) * a + s * b) as f32 / 1024.0;
                for w in [0.25, 0.5, 1.0, 2.0, 4.0] {
                    let raw = r::vertex_depth(lo, hi, k as f32 * w / 64.0, w);
                    assert_eq!(raw, depth(k));
                    assert_eq!(r::clamp_range(lo, hi, raw), depth(k.clamp(0, 64)));
                }
            }
        }
    }
    for a in -16..=32 {
        for b in -16..=32 {
            for c in -16..=32 {
                let z = [a, b, c].map(|k| k as f32 / 16.0);
                assert_eq!(r::depth_away(&z), a.min(b).min(c) > 16 || a.max(b).max(c) < 0);
            }
        }
    }
}

/// Right triangle at (0,0),(4,0),(0,4). Each U/V coordinate is
/// a distinct barycentric basis vector divided by that vertex's w.
#[test]
fn perspective_texture_coordinates() {
    let uv = operation("d3d11.sampleuv");
    for a in 1..=16 {
        for b in 1..=16 {
            for c in 1..=16 {
                for x in 0..4 {
                    for y in 0..4 - x {
                        let i = 2 * x + 1;
                        let j = 2 * y + 1;
                        let inv = [a, b, c].map(|v| v as f32 / 8.0);
                        let [p, q, r] = inv;
                        let args = [
                            0.0,
                            4.0,
                            0.0,
                            0.0,
                            0.0,
                            4.0,
                            p,
                            q,
                            r,
                            0.0,
                            q,
                            0.0,
                            0.0,
                            0.0,
                            r,
                            i as f32 / 2.0,
                            j as f32 / 2.0,
                        ]
                        .map(bits);
                        let scale = 1.0 / (((8 - i - j) * a + i * b + j * c) as f32 / 64.0);
                        assert_eq!(uv(&args).unwrap(), [i * b, j * c].map(|v| bits(v as f32 / 64.0 * scale)));
                    }
                }
            }
        }
    }
}

/// All possible 1/16-pixel offsets, including every standard MSAA pattern.
#[test]
fn subpixel_depth_plane() {
    let sample = operation("d3d11.sampledepthplane");
    for a in -1..=3 {
        for b in -1..=3 {
            for c in -1..=3 {
                for x in 0..4 {
                    for y in 0..4 {
                        for dx in -8i64..8 {
                            for dy in -8i64..8 {
                                let (i, j) = (x * 16 + 8 + dx, y * 16 + 8 + dy);
                                let z = ((64 - i - j) * a + i * b + j * c) as f32 / 128.0;
                                let mut args = [
                                    0.0,
                                    4.0,
                                    0.0,
                                    0.0,
                                    0.0,
                                    4.0,
                                    a as f32 / 2.0,
                                    b as f32 / 2.0,
                                    c as f32 / 2.0,
                                    0.25,
                                    0.75,
                                    x as f32 + 0.5,
                                    y as f32 + 0.5,
                                    0.0,
                                    0.0,
                                ]
                                .map(bits);
                                args[13] = dx;
                                args[14] = dy;
                                assert_eq!(sample(&args).unwrap(), [bits(z.clamp(0.25, 0.75))]);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// For every mask, verify exactly which sample and depth reach the
/// depth test, including fallback to a single constant center depth.
#[test]
fn covered_sample_and_depth_pairs() {
    let jobs = operation("d3d11.sampledepthjobs");
    for n in [2, 4, 8, 16] {
        for varying in [false, true] {
            let mut args = vec![0, n, bits(1.0)];
            let depth = |i| if varying { bits(i as f32 / 16.0) } else { bits(1.0) };
            if varying {
                args.extend((0..n).map(depth));
            }
            for mask in 0..(1 << n) {
                args[0] = mask;
                let expected: Vec<_> = (0..n).filter(|i| mask & (1 << i) != 0).flat_map(|i| [i, depth(i)]).collect();
                assert_eq!(jobs(&args).unwrap(), expected);
            }
        }
    }
}
