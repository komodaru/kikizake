//! Depth clipping before the viewport planes in the Direct3D 10/11 rasterizer.
use kikizake::case::checked_cases;
use kikizake::dxbc::hex;
use kikizake::model::{d3draster::clip_tri_values, run_case};
use kikizake::shaders::{shaders, Prog};
use kikizake::spec;

const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]];

/// An edge AB from z = -1 to z = 2 crosses near, a side, then far, at
/// parameters 1/3, 1/2 and 2/3. Its red interpolant runs from zero to one.
/// Cutting near first gives a rounded third. Far then bisects the remaining
/// segment, with the difference rounded to f32 before the midpoint is taken.
/// Cutting far first, or cutting the side before far, would give 2/3 rounded
/// directly, one ULP higher. Green distinguishes AB from the other edges.
#[test]
fn depth_planes_precede_every_side() {
    let near = 1.0f32 / 3.0;
    let far = near + (1.0 - near) / 2.0;
    assert_eq!(far.to_bits() + 1, (2.0f32 / 3.0).to_bits());
    for axis in 0..2 {
        for sign in [-1.0, 1.0] {
            let mut vertices = [
                ([2.0 * sign, 0.0, -1.0, 1.0], [0.0, 0.0, 0.0, 1.0]),
                ([0.0, -0.5, 2.0, 1.0], [1.0, 0.0, 0.0, 1.0]),
                ([0.0, 0.5, 0.5, 1.0], [0.0, 1.0, 0.0, 1.0]),
            ];
            for (position, _) in &mut vertices {
                position.swap(0, axis);
            }
            for order in ORDERS {
                let clipped = clip_tri_values(order.map(|i| vertices[i]), true).unwrap();
                let edge: Vec<_> = clipped.iter().filter(|(_, c, _, _)| c[1] == 0.0).collect();
                assert_eq!(edge.len(), 2);
                // Without the side cut AB would still have two endpoints,
                // but its near endpoint would survive instead of the midpoint.
                let mut side = [sign, -0.25, 0.5, 1.0];
                side.swap(0, axis);
                assert!(edge.iter().any(|v| v.2 && v.0 == side && v.1 == [0.5, 0.0, 0.0, 1.0]),
                    "missing side intersection {side:?}, order {order:?}, edge {edge:?}");
                let (_, color, made, _) = edge.iter().find(|v| v.0[2] == 1.0).unwrap();
                assert!(*made);
                assert_eq!(color[0].to_bits(), far.to_bits(), "axis {axis}, sign {sign}, order {order:?}");
            }
        }
    }
}

/// A right triangle covering a 12x12 viewport has screen vertices
/// (0,0), (24,0), (0,24). For depths in half-steps from -1/2 through 3/2,
/// all crossings with the sides or the original edges occur at integer
/// pixel coordinates (the denominators 1..4 divide both 12 and 24).
/// Evaluate twice the depth in units of 1/48 at each pixel center without
/// constructing a polygon. At exact depth ties, the inward gradient
/// points right at a left edge, or down at a horizontal top edge.
fn covered([a, b, c]: [i32; 3], x: i32, y: i32) -> bool {
    let (dx, dy) = (b - a, c - a);
    let z = a * 48 + dx * (2 * x + 1) + dy * (2 * y + 1);
    match z {
        0 => (dx, dy) >= (0, 0),
        96 => (dx, dy) <= (0, 0),
        _ => (1..96).contains(&z),
    }
}

/// Every depth triple, vertex ordering, depth clip enable and device.
/// The model runs the complete draw, including fan assembly and coverage.
#[test]
fn clipped_pieces_cover_exactly_the_depth_strip() {
    let programs = shaders();
    let vs = hex(programs.get(Prog::Vs));
    let ps = hex(programs.get(Prog::Ps));
    for device in ["device10", "device11"] {
        for clip in [0, 1] {
            let setup = format!("case depth
{device}
tex 0 2 12 12 1 1 28 0 0x20 0 0 1 0
rtv 0 0 nodesc
clear 0 0 0 0 0
target 0
shader 0 vs {vs}
shader 1 ps {ps}
layout 0 2 2
viewport 0 0 0x41400000 0x41400000 0 0x3f800000
rast 3 1 0 0 0 0 {clip} 0 0 0
");
            spec::take();
            for a in -1..=3 {
                for b in -1..=3 {
                    for c in -1..=3 {
                        let depths = [a, b, c];
                        let vertex = |x: f32, y: f32, z: i32| {
                            format!("vtx {:#x} {:#x} {:#x} 0x3f800000 0x3f800000 0x3f800000 0x3f800000 0x3f800000\n",
                                    x.to_bits(), y.to_bits(), (z as f32 / 2.0).to_bits())
                        };
                        let vertices = [vertex(-1.0, 1.0, a), vertex(3.0, 1.0, b), vertex(-1.0, -3.0, c)];
                        let expected: Vec<String> = (0..12).map(|y| {
                            (0..12).map(|x| if clip == 0 || covered(depths, x, y) { "ffffffff" } else { "00000000" }).collect()
                        }).collect();
                        for [i, j, k] in ORDERS {
                            let input = format!("{setup}{}{}{}draw 4 3 32\nread 0 0 48 12 1\nend\n", vertices[i], vertices[j], vertices[k]);
                            let cases = checked_cases(&input).unwrap();
                            let out = run_case(&cases[0]).unwrap();
                            let first = out.iter().position(|line| line == "read 12 1").unwrap() + 1;
                            assert_eq!(&out[first..], expected, "{device} clip {clip} z {depths:?} order {i} {j} {k}");
                        }
                    }
                }
            }
            assert_eq!(spec::take().contains("D3DRASTER.CLIPZ.PIECES"), clip == 1);
        }
    }
}
