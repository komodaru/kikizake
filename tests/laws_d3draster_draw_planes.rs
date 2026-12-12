//! Full draws into a float render target, checked against barycentric
//! coordinates at every pixel. No model rasterizer helper is the oracle.
use kikizake::{
    case::checked_cases,
    dxbc::hex,
    model::run_case,
    shaders::{Prog, shaders},
    spec,
};

fn vertex(x: f32, y: f32, z: f32, w: f32, color: [f32; 4]) -> String {
    let [r, g, b, a] = color.map(f32::to_bits);
    let [x, y, z] = [x, y, z].map(|v| (v * w).to_bits());
    let w = w.to_bits();
    format!("vtx {x:#x} {y:#x} {z:#x} {w:#x} {r:#x} {g:#x} {b:#x} {a:#x}\n")
}

struct Draw {
    setup: String,
}
impl Draw {
    fn new(device: &str, shader: Prog) -> Self {
        let programs = shaders();
        let vs = hex(programs.get(Prog::Vs));
        let ps = hex(programs.get(shader));
        let setup = format!(
            "case planes
{device}
tex 0 2 8 8 1 1 2 0 0x20 0 0 1 0
rtv 0 0 nodesc
clear 0 0 0 0 0
target 0
shader 0 vs {vs}
shader 1 ps {ps}
layout 0 2 2
rast 3 1 0 0 0 0 1 0 0 0
"
        );
        Self { setup }
    }
    fn check<const N: usize>(&self, v: [String; N], vp: [f32; 4], pixel: impl Fn(i32, i32) -> [f32; 4]) {
        let [x, y, w, h] = vp.map(f32::to_bits);
        let topology = if N == 2 { 2 } else { 4 };
        let input = format!(
            "{}viewport {x:#x} {y:#x} {w:#x} {h:#x} 0 0x3f800000\n{}draw {topology} {N} 32\nread 0 0 128 8 1\nend\n",
            self.setup,
            v.concat()
        );
        let cases = checked_cases(&input).unwrap();
        let out = run_case(&cases[0]).unwrap();
        let first = out.iter().position(|s| s == "read 8 1").unwrap() + 1;
        assert_eq!(out.len(), first + 8);
        for y in 0..8 {
            let expected: String =
                (0..8).flat_map(|x| pixel(x, y)).flat_map(f32::to_le_bytes).map(|b| format!("{b:02x}")).collect();
            assert_eq!(out[first + y as usize], expected, "row {y}, {v:?}, {vp:?}");
        }
    }
}

const FULL: [f32; 4] = [0.0, 0.0, 8.0, 8.0];
const WS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];

/// Both major axes, all eight rows or columns and either direction.
/// The line crosses the whole target with an affine depth ramp and
/// perspective-correct red/green ramps.
#[test]
fn line_positions_and_colors() {
    for device in ["device10", "device11"] {
        spec::take();
        for pos in [false, true] {
            let draw = Draw::new(device, if pos { Prog::Pspos } else { Prog::Ps });
            for vertical in [false, true] {
                for reverse in [false, true] {
                    for row in 0..8 {
                        let v = |t: f32, w| {
                            let (u, v) = (t * 2.0 - 1.0, (row as f32 + 0.5) / 4.0 - 1.0);
                            let (x, y) = if vertical { (v, -u) } else { (u, -v) };
                            vertex(x, y, t, w, [t, 1.0 - t, 0.5, 1.0])
                        };
                        for a in WS {
                            for b in WS {
                                let mut vertices = [v(0.0, a), v(1.0, b)];
                                if reverse {
                                    vertices.reverse();
                                }
                                draw.check(vertices, FULL, |x, y| {
                                    let (along, across) = if vertical { (y, x) } else { (x, y) };
                                    // The bottom tip belongs to the last diamond, so a downward line ends inside it.
                                    if across != row || (vertical && !reverse && along == 7) {
                                        return [0.0; 4];
                                    }
                                    let t = (along as f32 + 0.5) / 8.0;
                                    let (p, q) = ((1.0 - t) / a, t / b);
                                    let w = 1.0 / (p + q);
                                    if pos {
                                        [x as f32 + 0.5, y as f32 + 0.5, t, w]
                                    } else {
                                        [q, p, (p + q) / 2.0, p + q].map(|v| v * w)
                                    }
                                });
                            }
                        }
                    }
                }
            }
        }
        let hits = spec::take();
        for id in
            ["D3DRASTER.LINE.COLOR", "D3DRASTER.LINE.DEPTH", "D3DRASTER.POS", "D3DRASTER.POSW", "D3DRASTER.POSW.PLANE"]
        {
            assert!(hits.contains(id), "{id}");
        }
    }
}

#[test]
fn triangle_positions_and_colors() {
    for device in ["device10", "device11"] {
        spec::take();
        for pos in [false, true] {
            let draw = Draw::new(device, if pos { Prog::Pspos } else { Prog::Ps });
            for a in WS {
                for b in WS {
                    for c in WS {
                        let vertices = [
                            vertex(-1.0, 1.0, 0.0, a, [1.0, 0.0, 0.0, 1.0]),
                            vertex(1.0, 1.0, 0.5, b, [0.0, 1.0, 0.0, 1.0]),
                            vertex(-1.0, -1.0, 1.0, c, [0.0, 0.0, 1.0, 1.0]),
                        ];
                        for order in [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [1, 0, 2], [2, 1, 0]] {
                            draw.check(order.map(|i| vertices[i].clone()), FULL, |x, y| {
                                if x + y >= 7 {
                                    return [0.0; 4];
                                }
                                let (u, v) = ((x as f32 + 0.5) / 8.0, (y as f32 + 0.5) / 8.0);
                                let (p, q, r) = ((1.0 - u - v) / a, u / b, v / c);
                                let w = 1.0 / (p + q + r);
                                if pos {
                                    [8.0 * u, 8.0 * v, u / 2.0 + v, w]
                                } else {
                                    [p, q, r, p + q + r].map(|s| s * w)
                                }
                            });
                        }
                    }
                }
            }
        }
        let hits = spec::take();
        for id in ["D3DRASTER.INTERP", "D3DRASTER.INTERP.PLANE", "D3DRASTER.INTERP.DEPTH"] {
            assert!(hits.contains(id), "{id}");
        }
    }
}
/// Compute each depth boundary directly on the three original sides.
/// Snap its two intersections before testing a center against it.
/// Denominators up to six cannot tie at half a 1/256-pixel step.
fn inside_cut([a, b, c]: [i32; 3], x: i32, y: i32) -> bool {
    if a.min(b).min(c) >= 0 {
        return true;
    }
    if a.max(b).max(c) <= 0 {
        return false;
    }
    let mut cuts = [(0, 0); 2];
    let vertices = [(0, 0, a), (2048, 0, b), (0, 2048, c)];
    for i in 0..3 {
        let (x0, y0, d0) = vertices[i];
        let (x1, y1, d1) = vertices[(i + 1) % 3];
        if (d0 < 0) != (d1 < 0) {
            let n = d0.abs() + d1.abs();
            let at = |p, q| (p * d1.abs() + q * d0.abs() + n / 2) / n;
            cuts[usize::from(d0 < 0)] = (at(x0, x1), at(y0, y1));
        }
    }
    let [(u, v), (s, t)] = cuts;
    let cross = (s - u) * (y * 256 + 128 - v) - (t - v) * (x * 256 + 128 - u);
    cross > 0 || (cross == 0 && (t < v || t == v && s > u))
}

/// The right triangle at (0,0), (8,0), (0,8) intersects both depth planes.
/// Depth still comes from the original plane, including thirds introduced
/// by clipping. Only the coverage uses the snapped cut edges.
#[test]
fn clipped_depth_from_whole_triangle() {
    for device in ["device10", "device11"] {
        spec::take();
        let draw = Draw::new(device, Prog::Pspos);
        for a in -2..=4 {
            for b in -2..=4 {
                for c in -2..=4 {
                    let vertices = [(-1.0, 1.0, a), (1.0, 1.0, b), (-1.0, -1.0, c)]
                        .map(|(x, y, z)| vertex(x, y, z as f32 / 2.0, 1.0, [1.0; 4]));
                    draw.check(vertices, FULL, |x, y| {
                        let dx = b - a;
                        let dy = c - a;
                        let z = 16 * a + dx * (2 * x + 1) + dy * (2 * y + 1);
                        if x + y >= 7 || !inside_cut([a, b, c], x, y) || !inside_cut([2 - a, 2 - b, 2 - c], x, y) {
                            [0.0; 4]
                        } else {
                            [x as f32 + 0.5, y as f32 + 0.5, z as f32 / 32.0, 1.0]
                        }
                    });
                }
            }
        }
        assert!(spec::take().contains("D3DRASTER.CLIPZ.DEPTH"));
    }
}

#[test]
fn fractional_viewport_bounds() {
    let draw = Draw::new("device11", Prog::Ps);
    spec::take();
    for l in 0..=8 {
        for t in 0..=8 {
            for n in 1..=24 {
                let vertices = [(-1.0, 1.0), (3.0, 1.0), (-1.0, -3.0)].map(|(x, y)| vertex(x, y, 0.5, 1.0, [1.0; 4]));
                let vp = [l, t, n, 25 - n].map(|v| v as f32 / 4.0);
                draw.check(vertices, vp, |x, y| {
                    if (l..l + n).contains(&(4 * x + 2)) && (t..t + 25 - n).contains(&(4 * y + 2)) {
                        [1.0; 4]
                    } else {
                        [0.0; 4]
                    }
                });
            }
        }
    }
    assert!(spec::take().contains("D3DRASTER.VPCLIP"));
}
/// The negative-w tip projects each ray from the origin outward, so
/// the original segment at major coordinate m becomes a trapezoid
/// extending to the viewport edge. Even m and odd h keep samples off
/// the sloped edges. A collapsed segment has no area.
#[test]
fn behind_eye_trapezoids() {
    for device in ["device10", "device11"] {
        spec::take();
        let draw = Draw::new(device, Prog::Psflat);
        for axis in 0..2 {
            for sign in [-1, 1] {
                for m in [2, 4, 6, 8] {
                    for h in std::iter::once(0).chain((1..m).step_by(2)) {
                        let point = |s: i32| {
                            let mut xy = [(sign * m) as f32 / 8.0, (s * h) as f32 / 8.0];
                            xy.swap(0, axis);
                            vertex(xy[0], xy[1], 0.5, 1.0, [1.0; 4])
                        };
                        let vertices = [vertex(0.0, 0.0, 0.5, -1.0, [1.0; 4]), point(-1), point(1)];
                        for order in [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [1, 0, 2], [2, 1, 0]] {
                            draw.check(order.map(|i| vertices[i].clone()), FULL, |x, y| {
                                let mut xy = [2 * x - 7, 7 - 2 * y];
                                xy.swap(0, axis);
                                let major = xy[0] * sign;
                                if major >= m && xy[1].abs() * m < major * h { [1.0; 4] } else { [0.0; 4] }
                            });
                        }
                    }
                }
            }
        }
        let hits = spec::take();
        for id in ["D3DRASTER.CLIPW.AREA", "D3DRASTER.CLIPW.AWAY"] {
            assert!(hits.contains(id), "{id}");
        }
    }
}

#[test]
fn nonfinite_vertex_coordinates() {
    for device in ["device10", "device11"] {
        spec::take();
        let draw = Draw::new(device, Prog::Ps);
        for slot in 0..12 {
            for sign in [0u32, 1 << 31] {
                for payload in [0, 1, 0x3f_ffff, 0x40_0000, 0x7f_ffff] {
                    let mut positions = [[-1.0, 1.0, 0.5, 1.0], [1.0, 1.0, 0.5, 1.0], [-1.0, -1.0, 0.5, 1.0]];
                    positions[slot / 4][slot % 4] = f32::from_bits(sign | 0x7f80_0000 | payload);
                    let vertices = positions.map(|p| {
                        let [x, y, z, w] = p.map(f32::to_bits);
                        format!("vtx {x:#x} {y:#x} {z:#x} {w:#x} 0x3f800000 0x3f800000 0x3f800000 0x3f800000\n")
                    });
                    draw.check(vertices, FULL, |_, _| [0.0; 4]);
                }
            }
        }
        assert!(spec::take().contains("D3DRASTER.CLIPW.NAN"));
    }
}
