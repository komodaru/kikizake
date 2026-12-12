//! Pixel laws for the Direct2D scan guard and the nonzero-winding stroke pass.
//! Coordinates in the predicates are integer sixteenths. No path conversion,
//! widening, clipping or scan code is shared with the model.
use kikizake::{case::checked_cases, model, spec};

fn pixels(op: &str, clause: &str, inside: impl Fn(i64, i64) -> bool) {
    for (mode, offsets) in [("aliased", &[8][..]), ("per", &[1, 3, 5, 7, 9, 11, 13, 15][..])] {
        let input = format!("case p\nd2target 5 5\nd2aa {mode}\nd2clear 0 0 0 0\n{op}\nd2read\nend\n");
        let cases = checked_cases(&input).unwrap();
        spec::take();
        let got = model::run_case(&cases[0]).unwrap();
        assert!(spec::take().contains(clause), "{input}");
        let start = got.iter().position(|l| l.starts_with("px ")).unwrap() + 1;
        assert_eq!(got.len() - start, 5);
        for (row, line) in got[start..].iter().enumerate() {
            let mut want = String::new();
            for col in 0..5 {
                let mut count = 0;
                for &dy in offsets {
                    for &dx in offsets {
                        count += usize::from(inside(16 * col + dx, 16 * row as i64 + dy));
                    }
                }
                let n = offsets.len().pow(2);
                let value = (255 * count + n / 2) / n;
                want.push_str(&format!("{value:02x}").repeat(4));
            }
            assert_eq!(line, &want, "row {row}\n{input}");
        }
    }
}

fn px(v: i64) -> f32 {
    v as f32 / 16.0
}

/// A strip cut can move the far end of a horizontal edge by a single
/// sixteenth, changing coverage on sample ties. A second contour
/// either cancels the overlap or adds to its winding. Include both directions
/// and every 1/16 shift of the visible vertical edge, including pixel centers.
#[test]
fn huge_bands_keep_their_winding() {
    for far in [-2.0f32.powi(60), -2.0f32.powi(24), 2.0f32.powi(24), 2.0f32.powi(60)] {
        for edge in 32..48 {
            let x0 = px(edge);
            for (top, bottom) in [(0, 80), (8, 72), (17, 63)] {
                let (t, b) = (px(top), px(bottom));
                // Evaluate the specified single-precision intersection for
                // horizontal edges only, then use exact half-plane inequalities.
                let guard = 524287.0f32.copysign(far);
                let slope = |height| {
                    let h = px(height);
                    let at_guard = (h * (guard - far) - h * (guard - x0)) / (x0 - far);
                    ((at_guard * 16.0).ceil() as i64 - height) * far.signum() as i64
                };
                let width = ((guard * 16.0) as i64 - edge).abs();
                let (dt, db) = (slope(top), slope(bottom));
                for (inner, clockwise) in [("m 1 1 4 1 4 4 1 4 z", true), ("m 1 1 1 4 4 4 4 1 z", false)] {
                    for rule in ["alt", "wind"] {
                        let op = format!("d2path 0 {rule} m {x0} {t} {far} {t} {far} {b} {x0} {b} z {inner}\nd2fillg 0 255 255 255 255");
                        pixels(&op, "D2D.FILL.HUGE", |x, y| {
                            let below = |h: i64, dy: i64| {
                                let side = width * (y - h) - dy * (x - edge);
                                side > 0 || side == 0 && dy <= 0
                            };
                            let band = (x >= edge) == (far > 0.0) && below(top, dt) && !below(bottom, db);
                            let square = (16..64).contains(&x) && (16..64).contains(&y);
                            if rule == "wind" && clockwise == (far > 0.0) { band || square } else { band ^ square }
                        });
                    }
                }
            }
        }
    }
}

/// With top zero, an overflowing far product projects the lower edge from
/// (-524287.5, -524287.5) to the finite bottom corner. Use integer half-plane
/// tests to avoid rounding the slope, including samples exactly on the edge.
#[test]
fn overflowing_rectangles_follow_the_projected_diagonal() {
    const GUARD: i64 = -8_388_600;
    for far in [-f32::MAX, f32::MAX] {
        for right in (0..=96).step_by(4) {
            for bottom in (20..=96).step_by(4) {
                let (r, b) = (px(right), px(bottom));
                let op = format!("d2path 0 wind m {r} 0 {far:e} 0 {far:e} {b} {r} {b} z\nd2fillg 0 255 255 255 255");
                pixels(&op, "D2D.FILL.HUGE", |x, y| {
                    x < right && y < bottom && (x - GUARD) * (bottom - GUARD) >= (y - GUARD) * (right - GUARD)
                });
            }
        }
    }
}

/// A right-angle miter covers the two orthogonal strips plus the outer
/// corner square. Reflection changes which endpoint owns a boundary sample.
/// Two coincident strokes, even with reversed spines, must fill once under
/// nonzero winding. The source fill mode must have no effect on the stroke.
#[test]
fn path_strokes_fill_the_union_of_mitered_rails() {
    for cx in 32..48 {
        for cy in [32, 39, 40, 47] {
            for sx in [-1, 1] {
                for sy in [-1, 1] {
                    let (a, b) = (cx - 32 * sx, cy + 32 * sy);
                    let (u, v) = (px(cx), px(cy));
                    let path = format!("m {} {v} {u} {v} {u} {} o", px(a), px(b));
                    let reverse = format!("m {u} {} {u} {v} {} {v} o", px(b), px(a));
                    for radius in [1, 4, 8, 13, 16] {
                        for (rule, second) in [("alt", ""), ("alt", reverse.as_str()), ("wind", path.as_str())] {
                            let op = format!("d2path 0 {rule} {path} {second}\nd2drawg 0 {} 255 255 255 255", px(radius * 2));
                            pixels(&op, "D2D.STROKE.POLY", |x, y| {
                                let between = |p: i64, q: i64, s| (p.min(q)..p.max(q)).contains(&s);
                                let horizontal = between(a, cx + sx * radius, x) && between(cy - radius, cy + radius, y);
                                let vertical = between(cy - sy * radius, b, y) && between(cx - radius, cx + radius, x);
                                horizontal || vertical
                            });
                        }
                    }
                }
            }
        }
    }
}
