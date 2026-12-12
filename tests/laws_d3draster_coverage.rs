//! Direct3D 10/11 coverage, checked with scan crossings and integer geometry.
use kikizake::model::{
    d3draster as r,
    d3drules::{self as rules, Sub},
};

/// Count crossings of the ray to the right, comparing rational x
/// intersections without division. The ray lies just inside a top edge.
fn ray(t: [Sub; 3], (x, y): Sub) -> bool {
    let mut inside = false;
    for i in 0..3 {
        let (mut a, mut b) = (t[i], t[(i + 1) % 3]);
        if a.1 > b.1 {
            std::mem::swap(&mut a, &mut b);
        }
        if (a.1..b.1).contains(&y) {
            let crossing = a.0 * (b.1 - y) + b.0 * (y - a.1);
            inside ^= crossing > x * (b.1 - a.1);
        }
    }
    inside
}

#[test]
fn triangle_scan_crossings() {
    let point = |i: i64| (i % 5 - 2, i / 5 - 2);
    for a in 0..25 {
        for b in 0..25 {
            for c in 0..25 {
                let t = [a, b, c].map(point);
                for p in 0..25 {
                    assert_eq!(rules::covers(t, point(p)), ray(t, point(p)));
                }
            }
        }
    }
}

#[test]
fn scissor_rectangles() {
    for l in -3..=3 {
        for t in -3..=3 {
            for r in -3..=3 {
                for b in -3..=3 {
                    for x in -4..=4 {
                        for y in -4..=4 {
                            let rect = [l, t, r, b];
                            assert!(rules::scissor_holds(false, rect, (x, y)));
                            assert_eq!(
                                rules::scissor_holds(true, rect, (x, y)),
                                (l..r).contains(&x) && (t..b).contains(&y)
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn point_samples() {
    for x in -256i64..=256 {
        for y in -256i64..=256 {
            let center = (17, -31);
            let inside = |n: i64| (n + 128).div_euclid(256) == 0;
            assert_eq!(rules::point_covers(center, (x + center.0, y + center.1)), inside(x) && inside(y));
        }
    }
}

/// Pixel center to pixel center, with representatives of every slope
/// whose major component is 1,2,4 or 8. A half-step belongs to the
/// lower numbered minor coordinate. The last diamond is never exited.
#[test]
fn major_axis_diamond_exits() {
    for major in [1i64, 2, 4, 8] {
        for minor in -major..=major {
            for sign in [-1, 1] {
                for swap in [false, true] {
                    let pair = |a, b| if swap { (b, a) } else { (a, b) };
                    let a = (128, 128);
                    let b = pair(128 + 256 * major * sign, 128 + 256 * minor);
                    for i in -1..=major + 1 {
                        let j = (2 * i * minor + major - 1).div_euclid(2 * major);
                        for y in -9..=9 {
                            let p = pair(i * sign, y);
                            assert_eq!(r::line_covers(a, b, p), (0..major).contains(&i) && y == j, "{a:?} {b:?} {p:?}");
                        }
                    }
                }
            }
        }
    }
    // Every possible axial offset strictly inside the final diamond.
    for x in -127i64..=127 {
        for y in -127i64..=127 {
            if x.abs() + y.abs() < 128 {
                let a = (128, 128);
                let b = (128 + x, 128 + y);
                assert!(!r::line_covers(a, b, (0, 0)));
                assert!(!r::line_covers((-896, 128), b, (0, 0)));
            }
        }
    }
}

/// Reference rectangles from a double precision unit normal, with the
/// sample distance given by twice the triangle area divided by its base.
#[test]
fn stroke_rectangles_and_alpha() {
    for dx in -8i64..=8 {
        for dy in -8i64..=8 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let a = (128, -128);
            let b = (128 + 256 * dx, -128 + 256 * dy);
            let len = ((dx * dx + dy * dy) as f64).sqrt();
            let corners = |radius: f64| {
                let offset = |n: i64| (n as f64 * 256.0 * radius / len).round_ties_even() as i64;
                let (x, y) = (offset(-dy), offset(dx));
                [(a.0 + x, a.1 + y), (b.0 + x, b.1 + y), (b.0 - x, b.1 - y), (a.0 - x, a.1 - y)]
            };
            assert_eq!(r::quad_corners(a, b), corners(0.7));
            let [p, q, s, t] = corners(2.0);
            assert_eq!(r::alpha_corners(a, b), [p, t, s, q]);
            for x in -9..=9 {
                for y in -9..=9 {
                    let area = (x * dy - (y + 1) * dx).abs();
                    let expected = ((1.5 - area as f64 / len) * 0.45).clamp(0.0, 1.0);
                    assert!((f64::from(r::alpha_coverage(a, b, (x, y))) - expected).abs() < 2e-6);
                }
            }
        }
    }
}

#[test]
fn wireframe_order() {
    for a in -16..=16 {
        for b in -16..=16 {
            for c in -16..=16 {
                let xs = [a, b, c];
                let first = xs.iter().position(|v| *v == a.min(b).min(c)).unwrap();
                let expected = [0, 1, 2].map(|k| [(first + k) % 3, (first + k + 1) % 3]);
                assert_eq!(r::wire_edges(xs.map(|v| v as f32)), expected);
            }
        }
    }
    for n in 3..=9 {
        for flags in 0..(1 << n) {
            for visible in [true, false] {
                let along = (0..n).map(|i| flags & (1 << i) != 0);
                let expected: Vec<_> =
                    (0..n).filter(|i| visible && flags & (1 << i) == 0).map(|i| [i, (i + 1) % n]).collect();
                assert_eq!(r::clipped_wire_edges(visible, along).collect::<Vec<_>>(), expected);
            }
        }
    }
}
/// Parameterize a line by t in [0,1]. Intersect its independently
/// linear distance functions with that interval in double precision.
/// Test side and depth intervals separately, including coincident
/// boundary endpoints and both directions of crossing.
#[test]
fn clipped_line_intervals() {
    for axis in 0..3 {
        for a in -16..=16 {
            for b in -16..=16 {
                for wa in [0.5, 1.0, 2.0, 4.0] {
                    for wb in [0.5, 1.0, 2.0, 4.0] {
                        let endpoint = |value: i32, w: f32, t: f32| {
                            let mut pos = [0.0, 0.0, 0.5 * w, w];
                            pos[axis] = value as f32 / 8.0 * w;
                            (pos, [t, 1.0 - t, t * 0.5, 1.0])
                        };
                        let p = endpoint(a, wa, 0.0);
                        let q = endpoint(b, wb, 1.0);
                        let got = r::clip_line_values(p, q, axis == 2);
                        let low = if axis == 2 { 0 } else { -8 };
                        if a.max(b) < low || a.min(b) > 8 {
                            assert!(got.is_none());
                            continue;
                        }
                        let at = |v: i32| {
                            let da = f64::from(a - v) * f64::from(wa);
                            let db = f64::from(b - v) * f64::from(wb);
                            if a == b { 0.0 } else { da / (da - db) }
                        };
                        let start = if (low..=8).contains(&a) { 0.0 } else { at(a.clamp(low, 8)) };
                        let end = if (low..=8).contains(&b) { 1.0 } else { at(b.clamp(low, 8)) };
                        let ends = got.unwrap();
                        for (i, t) in [start, end].into_iter().enumerate() {
                            let (pos, col) = ends[i];
                            let check = |v: f32, x: f32, y: f32| {
                                let expected = (1.0 - t) * f64::from(x) + t * f64::from(y);
                                assert!((f64::from(v) - expected).abs() < 2e-6, "{p:?} {q:?} {v} {expected}");
                            };
                            for k in 0..4 {
                                check(pos[k], p.0[k], q.0[k]);
                                check(col[k], p.1[k], q.1[k]);
                            }
                        }
                    }
                }
            }
        }
    }
}
