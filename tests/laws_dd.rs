//! Properties of the DirectDraw and Direct3D 1/2/3/7 models (src/model/ddraw.rs, d3d7.rs) that
//! hold whatever the measured details: exhaustive over small domains, property-based elsewhere.
//! With Windows' answers they are what cargo-mutants counts on to catch mutants of the models.
mod pairs;
use pairs::zip_eq;
use proptest::prelude::*;
use kikizake::case::{parse_cases, parse_output, tokens};
use kikizake::model::d3d7::{clear_pixel_hw, clear_z, f32_past, SlopeRound, gouraud_channel, line, pixel, rs_default, tri_z, tri_z_write, Depth, Family, Fmt, Ver};
use kikizake::model::ddraw::{pal_entries, pitch};
use kikizake::model::{self, run_case, Fail};

fn try_run(text: &str) -> Result<Vec<String>, Fail> {
    run_case(&parse_cases(&format!("case p\n{text}end\n"))[0])
}

fn run(text: &str) -> Vec<String> {
    try_run(text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

/// the rows a dump printed (after its header line)
fn rows(out: &[String], header: &str) -> Vec<String> {
    let i = out.iter().position(|l| l.starts_with(header)).expect(header);
    let h: usize = out[i].split(' ').nth(3).unwrap().parse().unwrap();
    out[i + 1..i + 1 + h].to_vec()
}

/// The last submitted position and a crossing on the same edge can land on
/// opposite sides of the viewport boundary (d3d7shade fringe-49-192-1).
#[test]
fn far_plane_clamps_only_intersections() {
    use kikizake::model::warp::{TriCut, cut_tri};
    for transpose in [false, true] {
        let point = |x, y| if transpose { (y, x) } else { (x, y) };
        let position = |x, y| if transpose { (y, x) } else { (x, y) };
        for x in 184..=193 {
            let triangle = [point(32, 32), point(x, 160), point(x, 224)];
            let TriCut::Fan { vertices } = cut_tri(triangle, [[]; 3], 12, 12).unwrap() else {
                panic!("expected a cut at {x}");
            };
            let positions: Vec<_> = vertices.iter().map(|v| v.pos).collect();
            assert!(positions.contains(&position(3072, 3072)), "{positions:?}");
            if x <= 192 {
                assert!(positions.contains(&position(i128::from(x + 8) * 16, 2688)));
            } else {
                assert!(positions.iter().all(|&(u, v)| u <= 3072 && v <= 3072));
            }
        }
    }
}

/// All six submissions of the top cut in d3d7shade clip-order-basis-*.
/// The blue vertex is 1/16 px outside. The crossings are 1/120 of the
/// way to red and 1/41 to green. Quantize their positions to 24.8 and
/// inspect their colors independently of the rasterized pixel planes.
#[test]
fn top_cut_preserves_the_outgoing_edge_in_every_order() {
    use kikizake::model::warp::{TriCut, cut_tri, unorm};

    let points = [(133, 111), (151, 32), (68, -9)];
    let basis = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    let mut expected = [
        ((1225, 0), [2, 0, 253]),
        ((2256, 1904), [255, 0, 0]),
        ((2544, 640), [0, 255, 0]),
        ((1248, 0), [0, 6, 249]),
    ];
    for mut order in [[0, 1, 2], [1, 0, 2]] {
        for _ in 0..3 {
            let cut = cut_tri(order.map(|i| points[i]), order.map(|i| basis[i]), 12, 12).unwrap();
            let TriCut::Fan { vertices } = cut else {
                panic!("expected a clipped fan for {order:?}");
            };
            let got: Vec<_> = vertices.iter().map(|v| {
                (v.pos, v.attrs.map(|a| unorm(a, 8).unwrap()))
            }).collect();
            assert_eq!(got, expected, "{order:?}");
            order.rotate_left(1);
        }
        expected.reverse();
    }
}

#[test]
fn final_scan_row_does_not_advance_a_long_slope() {
    for device in ["rgb", "mmx"] {
        let out = run(&format!(concat!(
            "d3d 7\nd3ddev {} 565 4 4\nd3drs set 22 1\nd3dclear 0\n",
            "d3dtri 0xffff0000 0 0 64 0 -2147483648 1\nd3ddump\n",
        ), device));
        assert_eq!(rows(&out, "dd rt "), ["00f800f800f800f8", "0000000000000000", "0000000000000000", "0000000000000000"]);
    }
}

#[test]
fn ramp_clips_to_the_first_positive_projection_phase() {
    use kikizake::model::ramp::{clip, Tl};

    // Public vertex coordinates are in sixteenths of a pixel.
    let vertices = [(-1.0, 0.0), (16_777_216.0, 1.0), (0.0, 15.0)]
        .map(|(x, y)| Tl { sx: x / 16.0, sy: y / 16.0, sz: 0.5, rhw: 1.0, c: 0xff00_0000 });
    let fan = clip(vertices, 1.0, 1.0);
    assert!(fan.iter().flatten().any(|vertex| (vertex.sx, vertex.sy) == (1.0, 1.0 / 16_777_216.0)));
}

#[test]
fn ramp_row_zero_can_extrapolate_past_the_left_edge() {
    use kikizake::model::d3dim::{raster_as, Attrs, Clip, Vert};

    let step = 1.0 / 16_777_216.0;
    let clipped = [(1.0, step), (1.0, 2.0 * step), (0.0, step)]
        .map(|(x, y)| Vert { x, y, c: [0; 4] });
    let viewport = Clip { l: 0, t: 0, r: 1, b: 1 };
    let raster = raster_as(clipped, viewport, false, Attrs::Ramp).unwrap().unwrap();
    let positions: Vec<_> = raster.px.iter().map(|p| (p.x, p.y)).collect();
    assert_eq!(positions, [(0, 0), (-1, 0)]);
}

const FMTS: [&str; 4] = ["565", "555", "24", "32"];

/// every z in millis into 16 and 32 bits: 0 at 0, never decreasing; a triangle's z below
/// z * 2^16 (2^32) by less than one step (a float's step, 32 bits), the 16-bit value the top of
/// the 32-bit one; a write over an old z keeps the old low byte's set bits and nothing else
#[test]
fn z_values_are_monotone() {
    for (bits, dp) in [(16, Depth::Z16), (32, Depth::Z32)] {
        let max = dp.max();
        let (mut pc, mut pt) = (0, 0);
        for m in 0..=1000 {
            let z = m as f32 / 1000.0;
            let (c, t) = (clear_z(dp, z), tri_z(dp, z));
            assert!(c >= pc && t >= pt, "{bits} {m}");
            assert!(c <= max && t <= max);
            let x = z as f64 * if bits == 32 { 4294967296.0 } else { 65536.0 };
            let step = if bits == 32 { (x / 8388608.0).max(1.0) + 1.0 } else { 1.0 };
            assert!(m == 0 || (f64::from(t) < x && x <= f64::from(t) + step), "{bits} {m}");
            assert_eq!(tri_z(Depth::Z16, z), tri_z(Depth::Z32, z) >> 16, "{m}");
            for old in [0, 0x80, 0xff, 0x1234_5678, u32::MAX] {
                let w = tri_z_write(dp, z, old);
                assert_eq!(w & !0xff, t & !0xff);
                assert_eq!(w & 0xff, if bits == 32 { (t | old) & 0xff } else { t & 0xff });
            }
            (pc, pt) = (c, t);
        }
        assert_eq!(clear_z(dp, 0.0), 0);
        assert_eq!(tri_z(dp, 0.0), 0);
        assert_eq!(clear_z(dp, 1.0), max);
    }
    // (z 1 is not drawn by the software rasterizers, D3D7.ZRANGE)
    assert_eq!(tri_z(Depth::Z16, 1.0), 65535);
    assert_eq!(tri_z(Depth::Z32, 1.0), 0xffff_ff00);
    // (z · 2^32 less 1 a float exactly: kept, not chopped further)
    assert_eq!(tri_z(Depth::Z32, 1.0 / 256.0), 0x00ff_ffff);
    // d3d7dev zrange (over 0x80000000) and zhist (over 0xffffffff)
    for (m, a, b) in [(1, 0x0041_8936, 0x0041_89ff), (500, 0x7fff_ff80, 0x7fff_ffff), (990, 0xfd70_a300, 0xfd70_a3ff), (999, 0xffbe_7600, 0xffbe_76ff)] {
        let z = m as f32 / 1000.0;
        assert_eq!((tri_z_write(Depth::Z32, z, 0x8000_0000), tri_z_write(Depth::Z32, z, u32::MAX)), (a, b), "{m}");
    }
}

/// every value of each channel: the target pixel keeps the channel's top bits, monotone, alpha gone
#[test]
fn pixels_keep_the_top_bits() {
    for f in FMTS {
        for sh in [0, 8, 16, 24] {
            let mut prev = 0;
            for v in 0..=255u32 {
                let fm = Fmt::parse(f).unwrap();
                let p = pixel(fm, v << sh);
                if sh == 24 {
                    assert_eq!(p, 0, "{f} alpha");
                    continue;
                }
                assert!(p >= prev, "{f} {sh} {v}");
                prev = p;
                assert_eq!(pixel(fm, v << sh | 0xff00_0000), p);
            }
        }
    }
    assert_eq!(pixel(Fmt::R565, 0xffffff), 0xffff);
    assert_eq!(pixel(Fmt::R555, 0xffffff), 0x7fff);
}

/// a new RGB device answers every state 0..160 with the table's default

/// Direct3D interface creation, device enumeration and device creation over the whole finite
/// matrix of versions, devices, target formats and z-buffer depths. The expected creation table
/// is written out independently here rather than read back from the model.
#[test]
fn interfaces_devices_and_enums_follow_the_measured_tables() {
    const TABLES: &str = include_str!("../src/model/d3d7.txt");
    let devs = ["rgb", "hal", "tnl", "ref", "mmx", "ramp", "null"];
    let fmts = ["8", "565", "555", "24", "32"];
    let depths = ["", " z16", " z24", " z32"];
    let expected_device = |dev: &str, ver: u32, fmt: &str, depth: &str| {
        let hw = matches!(dev, "hal" | "tnl");
        if hw && matches!(fmt, "8" | "24") {
            return format!("d3ddev surface hr {:08x}", kikizake::model::d3d7::DDERR_UNSUPPORTED);
        }
        match (depth.trim_start_matches(' '), hw) {
            ("z24", false) => return format!("d3ddev z hr {:08x}", kikizake::model::d3d7::DDERR_INVALIDPIXELFORMAT),
            ("z24" | "z32", true) => return format!("d3ddev z hr {:08x}", kikizake::model::d3d7::DDERR_UNSUPPORTED),
            _ => {}
        }
        if matches!(dev, "ref" | "null") || (dev == "ramp" && ver == 7) {
            format!("d3ddev hr {:08x}", kikizake::model::d3d7::E_NOINTERFACE)
        } else if (dev == "ramp" && ver == 3) || (dev == "tnl" && ver != 7) {
            format!("d3ddev hr {:08x}", kikizake::model::d3d7::E_INVALIDARG)
        } else if fmt == "8" {
            format!("d3ddev hr {:08x}", kikizake::model::d3d7::DDERR_NOPALETTEATTACHED)
        } else {
            "d3ddev ok".into()
        }
    };
    model::set_arch(32);
    for ver in Ver::ALL {
        let v = ver.number();
        assert_eq!(run(&format!("d3d {v}\n")), ["d3d ok"]);
        for caps in [false, true] {
            let arg = if caps { " caps" } else { "" };
            let out = run(&format!("d3d {v}\nd3denum{arg}\n"));
            let key = format!("enum {v} ");
            let want: Vec<String> = TABLES.lines().filter_map(|l| l.strip_prefix(&key))
                .filter(|l| caps || l.starts_with("dev "))
                .map(str::to_string)
                .collect();
            assert_eq!(out[1..], want, "enum {v} caps {caps}");
        }
        for dev in devs {
            for fmt in fmts {
                for depth in depths {
                    let out = run(&format!("d3d {v}\nd3ddev {dev} {fmt} 8 4{depth}\n"));
                    assert_eq!(out[0], "d3d ok");
                    assert_eq!(out[1], expected_device(dev, v, fmt, depth), "{v} {dev} {fmt}{depth}");
                }
            }
        }
    }
    model::set_arch(64);
    for ver in Ver::ALL {
        let v = ver.number();
        assert_eq!(run(&format!("d3d {v}\n")), [format!("d3d qi {:08x}", kikizake::model::d3d7::E_NOINTERFACE)]);
    }
    model::set_arch(32);
}

#[test]
fn render_state_defaults_read_back() {
    for v in [2, 3, 7] {
        let mut text = format!("d3d {v}\nd3ddev rgb 32 4 4\n");
        let mut want = vec![];
        for st in 0..=160 {
            text += &format!("d3drs get {st}\n");
            if let Some(d) = rs_default(Ver::parse(v).unwrap(), st) {
                want.push((st, d));
            }
        }
        let out = run(&text);
        assert!(!want.is_empty());
        for (st, d) in want {
            assert!(out.contains(&format!("rs {st} = {d:08x}")), "{v} {st}");
        }
    }
}
















/// the software triangle walker over the complete small vertex lattice: rows are contiguous,
/// the clipping walker stays inside the target, and coverage follows the exact edge distances up
/// to the walk's measured quantization band. Guard-band crossing cases are part of the lattice.
#[test]
fn software_triangle_walk_is_exhaustive_on_the_vertex_lattice() {
    use kikizake::model::d3dim::{raster, Clip, Vert, Walker};
    use std::collections::BTreeMap;
    let choices = [-16, 0, 8, 16, 48, 96];
    let clip = Clip { l: 0, t: 0, r: 6, b: 5 };
    let (mut clipped, mut unclipped) = (0, 0);
    for &x0 in &choices { for &y0 in &choices { for &x1 in &choices { for &y1 in &choices { for &x2 in &choices { for &y2 in &choices {
        let raw = [(x0, y0), (x1, y1), (x2, y2)];
        let vs = raw.map(|(x, y)| Vert { x: x as f32 / 16.0, y: y as f32 / 16.0, c: [255; 4] });
        let Some(r) = raster(vs, clip, false).unwrap() else { continue };
        let mut rowsmap: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
        for p in &r.px {
            rowsmap.entry(p.y).or_default().push(p.x);
            if r.walker == Walker::Clip {
                assert!((clip.l..clip.r).contains(&p.x) && (clip.t..clip.b).contains(&p.y), "{raw:?}: {p:?}");
            }
        }
        for (&y, xs) in &rowsmap {
            let mut sorted = xs.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), xs.len(), "{raw:?} row {y}: duplicate pixels");
            if let (Some(&lo), Some(&hi)) = (sorted.first(), sorted.last()) {
                assert_eq!(hi - lo + 1, sorted.len() as i64, "{raw:?} row {y}: broken span {sorted:?}");
            }
        }
        match r.walker { Walker::Clip => clipped += 1, Walker::NoClip => unclipped += 1 }
        let area: i64 = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
        if area == 0 { continue }
        let sign = area.signum();
        for py in 0..5i64 { for px in 0..6i64 {
            let on = r.px.iter().any(|p| p.x == px && p.y == py);
            let d = (0..3).map(|i| {
                let (ax, ay) = raw[i];
                let (bx, by) = raw[(i + 1) % 3];
                let e = (bx - ax) * (py * 16 - ay) - (by - ay) * (px * 16 - ax);
                (sign * e) as f64 / (((bx - ax).pow(2) + (by - ay).pow(2)) as f64).sqrt() / 16.0
            }).fold(f64::INFINITY, f64::min);
            assert!(!(d > 1.5 && !on) && !(d < -1.5 && on), "{raw:?} ({px},{py}) d {d} on {on}");
        }}
    }}}}}}
    assert!(clipped > 0 && unclipped > 0, "clipped {clipped} unclipped {unclipped}");
}

/// MEASURED: full masks from the Windows x86 D3D7 HAL runner (backend not independently identified):
/// https://github.com/komodaru/kikizake/actions/runs/50555013784/job/155992367959
#[test]
fn warp_line_masks_from_d3d7_hal_x86() {
    // Each record gives endpoints in sixteenths, first row and row masks (bit x at x).
    let cases = include_str!("fixtures/d3d7_hal_lines.txt");
    assert_eq!(cases.lines().count(), 7);
    for case in cases.lines() {
        let mut fields = case.split_whitespace();
        let name = fields.next().unwrap();
        let mut point = || {
            let mut coordinate = || fields.next().unwrap().parse::<i64>().unwrap();
            (coordinate(), coordinate())
        };
        let endpoints = [point(), point()];
        let start_row = fields.next().unwrap().parse::<usize>().unwrap();
        let the_rows: Vec<_> = fields.map(|s| u64::from_str_radix(s, 16).unwrap()).collect();
        assert!(!the_rows.is_empty() && start_row + the_rows.len() <= 36);
        let cover = kikizake::model::warp::line(endpoints, 40, 36).unwrap();
        assert_eq!(cover.len(), 40 * 36, "{name}");
        for (y, row) in cover.chunks_exact(40).enumerate() {
            let actual = row.iter().enumerate().fold(0_u64, |mask, (x, &lit)| {
                mask | (u64::from(lit) << x)
            });
            let expected = y.checked_sub(start_row).and_then(|i| the_rows.get(i)).copied().unwrap_or(0);
            assert_eq!(actual, expected, "{name} row {y}");
        }
    }
}

/// WARP/HAL line geometry over the complete small endpoint lattice: lit pixels lie beside the
/// segment, zero-length lines draw nothing, and LASTPIXEL never changes the rendered target.
#[test]
fn warp_line_geometry_is_exhaustive_on_the_endpoint_lattice() {
    let choices = [-16, 0, 8, 16, 32, 64, 96];
    let (w, h) = (6i64, 6i64);
    for &ax in &choices { for &ay in &choices { for &bx in &choices { for &by in &choices {
        let (a, b) = ((ax, ay), (bx, by));
        let cover = kikizake::model::warp::line([a, b], w, h).unwrap();
        if a == b {
            assert!(cover.iter().all(|&c| !c), "{a:?}");
            continue;
        }
        let (axf, ayf, bxf, byf) = (ax as f64 / 16.0, ay as f64 / 16.0, bx as f64 / 16.0, by as f64 / 16.0);
        let (dx, dy) = (bxf - axf, byf - ayf);
        let len2 = dx * dx + dy * dy;
        let mut lit = 0;
        for (k, &on) in cover.iter().enumerate() {
            if !on { continue }
            lit += 1;
            let (px, py) = ((k as i64 % w) as f64, (k as i64 / w) as f64);
            let t = (((px - axf) * dx + (py - ayf) * dy) / len2).clamp(0.0, 1.0);
            assert!((axf + t * dx - px).abs() <= 1.0 && (ayf + t * dy - py).abs() <= 1.0, "{a:?} {b:?}: pixel ({px}, {py})");
        }
        assert!(lit as f64 <= dx.abs().max(dy.abs()).ceil() + 2.0, "{a:?} {b:?}: {lit} pixels");
    }}}}
    let inside = [0, 16, 48, 80];
    for dev in ["hal", "tnl"] {
        for &ax in &inside { for &ay in &inside { for &bx in &inside { for &by in &inside {
            let line = format!("d3dline 0xff102030/0xffe0d0c0 {ax} {ay} {bx} {by}\nd3ddump\n");
            let off = run(&format!("d3d 7\nd3ddev {dev} 32 6 6\nd3drs set 22 1\n{line}"));
            let on = run(&format!("d3d 7\nd3ddev {dev} 32 6 6\nd3drs set 22 1\nd3drs set 16 1\n{line}"));
            assert_eq!(rows(&off, "dd rt"), rows(&on, "dd rt"), "{dev} ({ax},{ay})-({bx},{by})");
        }}}}
    }
}


/// the ramp device's span-buffer color behavior over an exhaustive small lattice: a fresh
/// device's pixels are clear black or the measured index-0 value, and stale specular in a later
/// clipped triangle is confined to red.
#[test]
fn ramp_span_colors_are_exhaustive_on_the_vertex_lattice() {
    let inside = [0, 16, 80];
    for zw in [0, 1] {
        for &x0 in &inside { for &y0 in &inside { for &x1 in &inside { for &y1 in &inside { for &x2 in &inside { for &y2 in &inside {
            let base = format!("d3d 2\nd3ddev ramp 565 6 6\nd3drs set 22 1\nd3drs set 14 {zw}\nd3dclear 0\n");
            let out = run(&format!("{base}d3dtri 0xffffffff {x0} {y0} {x1} {y1} {x2} {y2} z 500\nd3ddump\nd3dclear 0\nd3dtri 0xffffffff -16 -16 128 0 0 128 z 500\nd3ddump\n"));
            let dumps: Vec<usize> = out.iter().enumerate().filter(|(_, l)| l.starts_with("dd rt")).map(|(i, _)| i).collect();
            let want = if zw == 1 { "1080" } else { "1000" };
            for l in &out[dumps[0] + 1..dumps[1]] {
                for p in l.as_bytes().chunks(4) {
                    let p = std::str::from_utf8(p).unwrap();
                    assert!(p == "0000" || p == want, "({x0},{y0},{x1},{y1},{x2},{y2}) zw {zw}: {p}");
                }
            }
            for l in &out[dumps[1] + 1..] {
                for p in l.as_bytes().chunks(4) {
                    let p = std::str::from_utf8(p).unwrap();
                    let hi = u8::from_str_radix(&p[2..4], 16).unwrap();
                    assert!(p == "0000" || (&p[0..2] == "10" && hi % 8 == 0), "stale pixel {p}");
                }
            }
        }}}}}}
    }
}

/// software wireframes are exactly the three edge lines in cycle order: exhaustive over a small
/// coordinate lattice, both software rasterizers and both LASTPIXEL settings, including
/// degenerate triangles.
#[test]
fn software_wireframes_are_the_edge_cycle() {
    let colors = "0xffff0000/0xff00ff00/0xff0000ff";
    let cs = [0xffff0000u32, 0xff00ff00, 0xff0000ff];
    for dev in ["rgb", "mmx"] {
        for last in [0, 1] {
            for x0 in [8, 40, 72] {
                for y0 in [8, 40, 72] {
                    for x1 in [8, 40, 72] {
                        for y1 in [8, 40, 72] {
                            for x2 in [8, 40, 72] {
                                for y2 in [8, 40, 72] {
                                    let v = [(x0, y0), (x1, y1), (x2, y2)];
                                    let base = format!("d3d 7\nd3ddev {dev} 32 6 6\nd3drs set 22 1\nd3drs set 9 2\nd3drs set 8 2\nd3drs set 28 {last}\n");
                                    let coords = v.map(|(x, y)| format!("{x} {y}")).join(" ");
                                    let wire = run(&format!("{base}d3dtri {colors} {coords}\nd3ddump\n"));
                                    let mut lines = base.clone();
                                    for e in 0..3 {
                                        let (pa, pb) = (v[e], v[(e + 1) % 3]);
                                        lines += &format!("d3dline {:#x}/{:#x} {} {} {} {}\n", cs[e], cs[(e + 1) % 3], pa.0, pa.1, pb.0, pb.1);
                                    }
                                    lines += "d3ddump\n";
                                    assert_eq!(rows(&wire, "dd rt"), rows(&run(&lines), "dd rt"), "{dev} last {last} {v:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// the HAL top-left rule over an exhaustive small-coordinate lattice, and a triangle large
/// enough to cross the target covers every pixel on every non-ramp device family.
#[test]
fn hw_triangles_follow_top_left_and_coverall() {
    use kikizake::model::d3d7::coverage;
    let independent = |v: [(i64, i64); 3], w: i64, h: i64| {
        let area = (v[1].0 - v[0].0) * (v[2].1 - v[0].1) - (v[2].0 - v[0].0) * (v[1].1 - v[0].1);
        let (a, b, c) = if area > 0 { (v[0], v[1], v[2]) } else { (v[0], v[2], v[1]) };
        let mut out = Vec::new();
        for py in 0..h {
            for px in 0..w {
                let (sx, sy) = (px * 16, py * 16);
                out.push([(a, b), (b, c), (c, a)].into_iter().all(|((ax, ay), (bx, by))| {
                    let (dx, dy) = (bx - ax, by - ay);
                    let e = dx * (sy - ay) - dy * (sx - ax);
                    let topleft = dy < 0 || (dy == 0 && dx > 0);
                    e > 0 || (e == 0 && topleft)
                }));
            }
        }
        out
    };
    let choices = [-16, 0, 8, 16, 24, 32];
    for &x0 in &choices {
        for &y0 in &choices {
            for &x1 in &choices {
                for &y1 in &choices {
                    for &x2 in &choices {
                        for &y2 in &choices {
                            let v = [(x0, y0), (x1, y1), (x2, y2)];
                            assert_eq!(coverage(Family::Hw { tnl: false }, v, 3, 3).unwrap(), independent(v, 3, 3), "{v:?}");
                        }
                    }
                }
            }
        }
    }
    let tri = "-1024 -1024 4096 -1024 -1024 4096";
    for dev in ["rgb", "mmx", "hal", "tnl"] {
        let out = run(&format!("d3d 7\nd3ddev {dev} 32 8 4\nd3drs set 22 1\nd3dtri 0xffffffff {tri}\nd3ddump\n"));
        assert_eq!(rows(&out, "dd rt"), vec!["ffffff00".repeat(8); 4], "{dev}");
    }
}

/// render-state values past their enumerations take the measured effective values: software
/// defaults, the HAL's Direct3D 9 wrapping/factor range, and its crash cases.
#[test]
fn states_past_their_enumerations_follow_the_drawer_rules() {
    use kikizake::model::d3d7::{alpha_state, blend_factor_state, cull_state, fill_state, shade_state_flat, zfunc_state, Cmp, Cull, Factor, Fill};
    for hal in [false, true] {
        for v in [0, 1, 2, 3, 4, 8, 9, 10, 13, 14, 15, 16, 17, 18, 255, u32::MAX] {
            let cw = match v { 1 => Cull::None, 2 => Cull::Cw, 3 => Cull::Ccw, _ if hal => Cull::Ccw, _ => Cull::None };
            assert_eq!(cull_state(v, hal), cw);
            let fw = if v == 1 { Fill::Point } else if v == 2 { Fill::Wireframe } else { Fill::Solid };
            assert_eq!(fill_state(v), fw);
            assert_eq!(shade_state_flat(v), v == 1);
            let zw = Cmp::parse(v).unwrap_or(if hal { Cmp::parse((v.wrapping_sub(1) & 7) + 1).unwrap() } else { Cmp::LessEqual });
            assert_eq!(zfunc_state(v, hal), Some(zw));
            match (Cmp::parse(v), hal) {
                (Some(f), _) => assert_eq!(alpha_state(true, v, 0x1ff, hal).unwrap(), Some((f, 255))),
                (None, false) => assert_eq!(alpha_state(true, v, 0x1ff, hal).unwrap(), None),
                (None, true) => assert!(alpha_state(true, v, 0x1ff, hal).is_err()),
            }
            for default in [Factor::One, Factor::Zero] {
                match (Factor::parse(v), hal, v) {
                    (Some(f), _, _) => assert_eq!(blend_factor_state(v, hal, default).unwrap(), f),
                    (None, false, _) => assert_eq!(blend_factor_state(v, hal, default).unwrap(), default),
                    (None, true, 14 | 17) => assert_eq!(blend_factor_state(v, hal, default).unwrap(), Factor::One),
                    (None, true, 15 | 16) => assert_eq!(blend_factor_state(v, hal, default).unwrap(), Factor::Zero),
                    (None, true, _) => assert!(blend_factor_state(v, hal, default).is_err()),
                }
            }
        }
        assert_eq!(alpha_state(false, 0, 0, hal).unwrap(), None);
    }
}

/// point fill rasterizes one pixel per vertex at the measured rounding, and Gouraud uses each
/// vertex's own color on version 7 while the version 2/3 rasterizers use the first vertex's.
#[test]
fn points_round_and_shade_by_vertex() {
    use kikizake::model::d3d7::point_round;
    for c in -4096i64..=4096 {
        assert_eq!(point_round(c, false), c.wrapping_add(8).div_euclid(16));
        assert_eq!(point_round(c, true), c.wrapping_add(7).div_euclid(16));
    }
    for c in [i32::MIN as i64, -4097, -4096, -9, -8, -7, -1, 0, 7, 8, 9, 15, 16, 17, 4095, 4096, i32::MAX as i64] {
        assert_eq!(point_round(c * 16 + 8, false), c + 1);
        assert_eq!(point_round(c * 16 + 8, true), c);
    }
    let tri = "16 16 96 16 16 96";
    let list = "0xffff0000/0xff00ff00/0xff0000ff";
    for (ver, first_only) in [(2, true), (3, true), (7, false)] {
        let out = run(&format!("d3d {ver}\nd3ddev rgb 32 8 8\nd3drs set 22 1\nd3drs set 8 1\nd3drs set 9 2\nd3dtri {list} {tri}\nd3ddump\n"));
        let rows = rows(&out, "dd rt").join("");
        let at = |x: usize, y: usize| rows[y * 64 + x * 8..y * 64 + x * 8 + 8].to_string();
        let want = if first_only {
            ["0000ff00", "0000ff00", "0000ff00"]
        } else {
            ["0000ff00", "00ff0000", "ff000000"]
        };
        assert_eq!([at(1, 1), at(6, 1), at(1, 6)], want, "version {ver}");
    }
}

/// the complete 13×13 blend-factor matrix and the channel arithmetic. Every factor is also
/// swept over all 256 values of each input it can depend on; the arithmetic is swept over every
/// source/destination byte pair and every factor pair at representative endpoints.
#[test]
fn blend_factors_and_channels_follow_the_measured_tables() {
    use kikizake::model::d3d7::{blend_channel_hw, blend_channel_soft, factors_hw, factors_soft, Factor};
    let one_soft = |f: Factor, s: u32, d: u32, a: u32| match f {
        Factor::Zero => 0,
        Factor::One => 256,
        Factor::SrcColor => s,
        Factor::InvSrcColor => 255 - s,
        Factor::SrcAlpha => a,
        Factor::InvSrcAlpha => 255 - a,
        Factor::DestAlpha => 255,
        Factor::InvDestAlpha => 0,
        Factor::DestColor => d,
        Factor::InvDestColor => 255 - d,
        Factor::SrcAlphaSat | Factor::BothSrcAlpha | Factor::BothInvSrcAlpha => 0,
    };
    let expect_soft = |f: (Factor, Factor), s, d, a| match f.0 {
        Factor::BothSrcAlpha => (a, 255 - a),
        Factor::BothInvSrcAlpha => (255 - a, a),
        _ => (one_soft(f.0, s, d, a), one_soft(f.1, s, d, a)),
    };
    for f in Factor::ALL {
        for x in 0..=255u32 {
            assert_eq!(factors_soft((f, Factor::One), x, 0, 0), expect_soft((f, Factor::One), x, 0, 0));
            assert_eq!(factors_soft((f, Factor::One), 0, x, 0), expect_soft((f, Factor::One), 0, x, 0));
            assert_eq!(factors_soft((f, Factor::One), 0, 0, x), expect_soft((f, Factor::One), 0, 0, x));
        }
    }
    let vals = [0, 1, 127, 128, 254, 255];
    for sf in Factor::ALL {
        for df in Factor::ALL {
            for &s in &vals {
                for &d in &vals {
                    for &a in &vals {
                        assert_eq!(factors_soft((sf, df), s, d, a), expect_soft((sf, df), s, d, a));
                    }
                }
            }
        }
    }
    for bits in [5, 6, 8] {
        for (fs, fd) in [(256, 0), (0, 256), (128, 128), (255, 255)] {
            for s in 0..=255u32 {
                for d in 0..=255u32 {
                    let want = ((s * fs + d * fd) >> 8).min(255) >> (8 - bits);
                    assert_eq!(blend_channel_soft(s, d, fs, fd, bits), want);
                }
            }
        }
        for (s, d) in [(0, 0), (1, 255), (128, 128), (255, 0)] {
            for fs in 0..=256u32 {
                for fd in 0..=256u32 {
                    let want = ((s * fs + d * fd) >> 8).min(255) >> (8 - bits);
                    assert_eq!(blend_channel_soft(s, d, fs, fd, bits), want);
                }
            }
        }
    }
    let one_hw = |f: Factor, s: f32, d: f32, a: f32| match f {
        Factor::Zero => 0.0,
        Factor::One => 1.0,
        Factor::SrcColor => s,
        Factor::InvSrcColor => 1.0 - s,
        Factor::SrcAlpha => a,
        Factor::InvSrcAlpha => 1.0 - a,
        Factor::DestAlpha => 1.0,
        Factor::InvDestAlpha => 0.0,
        Factor::DestColor => d,
        Factor::InvDestColor => 1.0 - d,
        Factor::SrcAlphaSat => 0.0,
        Factor::BothSrcAlpha => a,
        Factor::BothInvSrcAlpha => 1.0 - a,
    };
    for sf in Factor::ALL {
        for df in Factor::ALL {
            for v in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let got = factors_hw((sf, df), v, 1.0 - v, v / 2.0);
                let want = if sf == Factor::BothSrcAlpha || df == Factor::BothSrcAlpha {
                    (v / 2.0, 1.0 - v / 2.0)
                } else if sf == Factor::BothInvSrcAlpha || df == Factor::BothInvSrcAlpha {
                    (1.0 - v / 2.0, v / 2.0)
                } else {
                    (one_hw(sf, v, 1.0 - v, v / 2.0), one_hw(df, v, 1.0 - v, v / 2.0))
                };
                assert_eq!(got, want);
            }
        }
    }
    for bits in [5, 6, 8] {
        for v in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert_eq!(blend_channel_hw(v, 0.0, 1.0, 0.0, bits).unwrap(), crate::model::warp::unorm(v, bits).unwrap());
        }
    }
}

/// the target and z-buffer bytes read back through Lock are the bytes Clear wrote, over every
/// non-palettized target format and both software z depths.
#[test]
fn lock_reads_back_the_cleared_target_and_z_bytes() {
    for (fmt, bytes, bits, shifts) in [("565", 2, [5, 6, 5], [11, 5, 0]), ("555", 2, [5, 5, 5], [10, 5, 0]), ("24", 3, [8, 8, 8], [16, 8, 0]), ("32", 4, [8, 8, 8], [16, 8, 0])] {
        for depth in ["z16", "z32"] {
            let c = 0xffab_cdefu32;
            let mut px = 0;
            for ch in 0..3 {
                let v = (c >> [16, 8, 0][ch] & 255) >> (8 - bits[ch]);
                px |= v << shifts[ch];
            }
            let pixel_hex: String = px.to_le_bytes()[..bytes].iter().map(|b| format!("{b:02x}")).collect();
            let zhex = if depth == "z16" { "ffff" } else { "ffffffff" };
            let out = run(&format!("d3d 7\nd3ddev rgb {fmt} 2 2 {depth}\nd3dclear {c:#x} z 1000\nd3ddump\nd3dzdump\n"));
            assert_eq!(rows(&out, "dd rt"), vec![pixel_hex.repeat(2); 2], "{fmt} {depth}");
            assert_eq!(rows(&out, "dd z"), vec![zhex.repeat(2); 2], "{fmt} {depth}");
        }
    }
}

/// flat shading is exactly the first vertex color: for every permutation of three distinct
/// colors the flat draw equals a draw whose every vertex has that first color.
#[test]
fn flat_shading_is_the_first_vertex_color() {
    let tri = "-16 -16 600 -16 -16 600";
    let colors = [0xffff0000u32, 0xff00ff00, 0xff0000ff];
    for p in 0..6 {
        let mut q = [0usize, 1, 2];
        for _ in 0..p {
            q.rotate_left(1);
            if p >= 3 {
                q.swap(1, 2);
            }
        }
        let [a, b, c] = q.map(|i| colors[i]);
        let list = format!("{a:#x}/{b:#x}/{c:#x}");
        let base = format!("d3d 7\nd3ddev rgb 32 8 4\nd3drs set 22 1\nd3drs set 9 1\n");
        let flat = run(&format!("{base}d3dtri {list} {tri}\nd3ddump\n"));
        let uniform = run(&format!("{base}d3dtri {a:#x}/{a:#x}/{a:#x} {tri}\nd3ddump\n"));
        assert_eq!(rows(&flat, "dd rt"), rows(&uniform, "dd rt"), "{list}");
        let other = run(&format!("{base}d3dtri {b:#x}/{b:#x}/{b:#x} {tri}\nd3ddump\n"));
        assert_ne!(rows(&flat, "dd rt"), rows(&other, "dd rt"), "{list}");
    }
}

/// z testing over every compare function, write flag and ordered byte pair: drawing is exactly
/// the compare, and the buffer becomes the new value only when the test passed and writes are on.
#[test]
fn ztest_is_the_compare_then_the_conditional_write() {
    use kikizake::model::d3d7::{ztest_depth, ztest_drawn, Cmp};
    for f in Cmp::ALL {
        for zv in 0..=255u32 {
            for old in 0..=255u32 {
                assert_eq!(ztest_drawn(f, zv, old), f.passes(zv, old));
                for write in [false, true] {
                    let want = if f.passes(zv, old) && write { zv } else { old };
                    assert_eq!(ztest_depth(f, zv, old, write), want);
                }
            }
        }
    }
}

/// version 2 clears z to the depth's largest value, and z-clearing without a z-buffer fails
/// without touching the target in versions 3 and 7 but clears the target alone in version 2.
#[test]
fn clear_z2_and_clearnoz_follow_the_version_rules() {
    for depth in ["z16", "z32"] {
        let bytes = if depth == "z16" { "ffff" } else { "ffffffff" };
        let out = run(&format!("d3d 2\nd3ddev rgb 32 2 1 {depth}\nd3dclear 0 z 123\nd3dzdump\n"));
        assert_eq!(rows(&out, "dd z"), [bytes.repeat(2)]);
    }
    for v in [2, 3, 7] {
        let out = run(&format!("d3d {v}\nd3ddev rgb 32 2 1\nd3dclear 0xff112233 z 500\nd3ddump\n"));
        if v == 2 {
            assert!(!out.iter().any(|l| l.starts_with("clear hr")));
            assert_eq!(rows(&out, "dd rt"), ["3322110033221100"]);
        } else {
            assert!(out.iter().any(|l| l == "clear hr 88760816"));
            assert_eq!(rows(&out, "dd rt"), ["0000000000000000"]);
        }
    }
}

/// culling is exactly the sign of the screen-space area for each mode, and the z range is the
/// measured half-open boundary rule, including NaN, infinities and the exact endpoints.
#[test]
fn cull_and_zrange_follow_the_sign_and_boundaries() {
    use kikizake::model::d3d7::{culled, z_range_drawn, Cull};
    for area in [i128::MIN, -2, -1, 0, 1, 2, i128::MAX] {
        assert!(!culled(Cull::None, area));
        assert_eq!(culled(Cull::Cw, area), area > 0);
        assert_eq!(culled(Cull::Ccw, area), area < 0);
    }
    for z in [f32::NAN, f32::NEG_INFINITY, -1.0, -f32::MIN_POSITIVE, -0.0, 0.0, f32::MIN_POSITIVE, 0.5, 1.0 - f32::EPSILON, 1.0, 1.0 + f32::EPSILON, 2.0, f32::INFINITY] {
        for tnl in [false, true] {
            assert_eq!(z_range_drawn(z, tnl), (0.0..=1.0).contains(&z) && (z != 1.0 || tnl), "{z:?} {tnl}");
        }
    }
}

/// specular addition and vertex fog over the complete byte cube: all 65,536 specular pairs and
/// all 16,777,216 color/factor/fog-color triples for each drawer family.
#[test]
fn specular_and_fog_are_the_byte_arithmetic() {
    use kikizake::model::d3d7::{add_specular, fog_channel_hw, fog_channel_soft};
    for c in 0..=255u32 {
        for s in 0..=255u32 {
            assert_eq!(add_specular(c, s), (c + s).min(255));
        }
    }
    for c in 0..=255u32 {
        for f in 0..=255u32 {
            for fv in 0..=255u32 {
                assert_eq!(fog_channel_soft(c, f, fv), (c * f + fv * (255 - f)) >> 8);
                let hw = ((f64::from(c) * f64::from(f) + f64::from(fv) * f64::from(255 - f)) / 255.0).round() as u32;
                assert_eq!(fog_channel_hw(c, f, fv), hw);
            }
        }
    }
}

/// vertex fog over every depth of the d3dxyz command (z in thousandths) and every quarter-step
/// start, end and density: linear is 1 before the start, else 0 past the end, else the share of
/// the range left; the exponential modes start at 1; no mode ever grows with depth when the start
/// is not past the end
#[test]
fn vertex_fog_follows_the_depth() {
    use kikizake::model::d3d7::vertex_fog;
    let quarters = [0.0f32, 0.25, 0.5, 0.75, 1.0];
    for start in quarters {
        for end in quarters {
            for density in [0.0f32, 1.0, 2.0, 3.0] {
                let mut before = [255u8; 3];
                for millis in 0..=1000u16 {
                    let z = f32::from(millis) / 1000.0;
                    let got = [1, 2, 3].map(|mode| vertex_fog(mode, [start, end, density], z).unwrap());
                    let near = |want: f64, got: u8| (f64::from(got) - want * 255.0).abs() <= 0.501;
                    let exp = f64::from(-density * z);
                    assert!(near(exp.exp(), got[0]), "exp {density} {z}: {}", got[0]);
                    assert!(near((-(exp * exp)).exp(), got[1]), "exp2 {density} {z}: {}", got[1]);
                    if z < start {
                        assert_eq!(got[2], 255, "{start} {end} {z}");
                    } else if z > end {
                        assert_eq!(got[2], 0, "{start} {end} {z}");
                    } else if start < end {
                        let share = (f64::from(end) - f64::from(z)) / (f64::from(end) - f64::from(start));
                        assert!(near(share, got[2]), "{start} {end} {z}: {}", got[2]);
                    }
                    let kept = if start < end { 3 } else { 2 };
                    for mode in 0..kept {
                        assert!(got[mode] <= before[mode], "mode {} {start} {end} {density} {z}", mode + 1);
                    }
                    before = got;
                }
            }
        }
    }
    assert!(vertex_fog(0, [0.0, 1.0, 1.0], 0.5).is_err());
}

/// the HAL's channel quantization and Clear's alpha bits: every value of every channel on every
/// target format, with triangle pixels dropping alpha because the rounded color helper has none.
#[test]
fn hw_pixels_round_channels_and_keep_clears_alpha() {
    use kikizake::model::d3d7::pixel_hw;
    for fmt in Fmt::ALL {
        let (bits, shifts) = match fmt {
            Fmt::R565 => ([5, 6, 5], [11, 5, 0]),
            Fmt::R555 => ([5, 5, 5], [10, 5, 0]),
            Fmt::P8 | Fmt::R24 | Fmt::X32 => ([8, 8, 8], [16, 8, 0]),
        };
        for channel in 0..3 {
            for v in 0..=255u32 {
                let c = v << [16, 8, 0][channel];
                let max = (1 << bits[channel]) - 1;
                let q = (v * max + 127) / 255;
                let want = q << shifts[channel];
                assert_eq!(pixel_hw(fmt, c), want, "{fmt:?} channel {channel} value {v}");
                assert_eq!(clear_pixel_hw(fmt, c) & !want, 0, "{fmt:?} channel {channel} value {v}");
            }
        }
        for a in 0..=255u32 {
            let c = a << 24;
            let alpha = match fmt {
                Fmt::X32 => c,
                Fmt::R555 => u32::from(a >= 128) << 15,
                Fmt::P8 | Fmt::R565 | Fmt::R24 => 0,
            };
            assert_eq!(clear_pixel_hw(fmt, c), alpha, "{fmt:?} alpha {a}");
            assert_eq!(pixel_hw(fmt, c), 0, "triangle alpha {a}");
        }
    }
}

/// every render state in the measured default table reads back exactly the word written to it,
/// over both Boolean words and the high-bit boundary of the 32-bit value domain.
#[test]
fn render_states_read_back_as_set() {
    for v in [2, 3, 7] {
        let ver = Ver::parse(v).unwrap();
        let mut text = format!("d3d {v}\nd3ddev rgb 32 4 4\n");
        let mut want = Vec::new();
        for st in 0..=160 {
            if rs_default(ver, st).is_some() {
                for value in [0, 1, 2, u32::MAX] {
                    text += &format!("d3drs set {st} {value:#x}\nd3drs get {st}\n");
                    want.push(format!("rs {st} = {value:08x}"));
                }
            }
        }
        let out = run(&text);
        assert_eq!(out.len(), want.len() + 2, "version {v}");
        assert_eq!(out[2..], want, "version {v}");
    }
}

/// surface pitches: at least the row's bytes, aligned, and growing with the width
#[test]
fn pitches_hold_a_row() {
    for arch in [32, 64] {
        model::set_arch(arch);
        for bpp in [8, 16, 24, 32] {
            let mut prev = 0;
            for w in 1..300 {
                let p = pitch(w, bpp);
                assert!(p >= w * bpp as i64 / 8 && p % 4 == 0 && p >= prev, "{arch} {bpp} {w}");
                prev = p;
            }
        }
    }
    model::set_arch(32);
}

fn ramp_clip_triangles() -> impl Strategy<Value = (i64, i64, [i32; 6])> {
    let side = prop_oneof![2 => Just(1i64), 2 => Just(2), 4 => 3i64..=20, 1 => 21i64..=256];
    (side.clone(), side).prop_flat_map(|(w, h)| {
        let anywhere = prop::array::uniform6(prop_oneof![
            12 => -4096i32..=8192,
            4 => -32i32..=48,
            3 => any::<i32>(),
            1 => Just(i32::MIN),
            1 => Just(i32::MAX),
        ]);
        let near_sides = (any::<[bool; 6]>(), prop::array::uniform6(-16i32..=16))
            .prop_map(move |(far_side, delta)| {
                let sides = [(w * 16) as i32, (h * 16) as i32];
                std::array::from_fn(|i| if far_side[i] { sides[i % 2] + delta[i] } else { delta[i] })
            });
        (Just(w), Just(h), prop_oneof![anywhere, near_sides])
    })
}

/// Windows x86 RGB: the flat-top triangle clipped at the right edge has one pixel
/// in three of six call orders, and none in the other three (native run 51279408855).
#[test]
fn equal_top_vertex_order_matches_native_edge_rounding() {
    let x = [74, 171, 0];
    let y = [50, 50, 64];
    let base = "d3d 7\nd3ddev rgb 32 10 8\nd3drs set 22 1\nd3dclear 0xff000000\n";
    for (o, draws) in [
        ([0, 1, 2], false), ([0, 2, 1], false), ([1, 0, 2], true),
        ([1, 2, 0], true), ([2, 0, 1], true), ([2, 1, 0], false),
    ] {
        let tri = format!("d3dtri 0xff000001 {} {} {} {} {} {}\n", x[o[0]], y[o[0]], x[o[1]], y[o[1]], x[o[2]], y[o[2]]);
        let out = run(&format!("{base}{tri}d3ddump\n"));
        let image: Vec<u32> = rows(&out, "dd rt").iter().flat_map(|row| {
            (0..row.len()).step_by(8).map(move |at| u32::from_str_radix(&row[at..at+8], 16).unwrap())
        }).collect();
        let mut expected = vec![0u32; 80];
        if draws { expected[40] = 0x0100_0000; }
        assert_eq!(image, expected, "{o:?}");
    }
}

/// Keep screen geometry separate from the physical address of a span. A 32-bit
/// 12-wide surface has no row padding, so a neighboring column may land in
/// another row. The geometric bound applies before that address translation.
fn check_walk_geometry_and_pitch(x: [i64; 3], y: [i64; 3], dev: &str) -> Result<bool, String> {
    use kikizake::model::d3dim::{raster, raster_as, Attrs, Clip, Vert};
    use kikizake::model::ramp::{clip, Tl};
    const W: i64 = 12;
    const H: i64 = 11;
    let base = format!("d3d 2\nd3ddev {dev} 32 12 11\nd3drs set 22 1\nd3dclear 0xff000000\n");
    let out = try_run(&format!("{base}d3dtri 0xffffffff {} {} {} {} {} {}\nd3ddump\n", x[0], y[0], x[1], y[1], x[2], y[2]));
    let area = (x[1] - x[0]) * (y[2] - y[0]) - (x[2] - x[0]) * (y[1] - y[0]);
    let (Ok(out), true) = (out, area != 0) else { return Ok(false) };
    let distance = |px: i64, py: i64| {
        (0..3).map(|i| {
            let (ax, ay, bx, by) = (x[i], y[i], x[(i + 1) % 3], y[(i + 1) % 3]);
            let e = (bx - ax) * (py * 16 - ay) - (by - ay) * (px * 16 - ax);
            (area.signum() * e) as f64 / (((bx - ax).pow(2) + (by - ay).pow(2)) as f64).sqrt() / 16.0
        }).fold(f64::INFINITY, f64::min)
    };
    let viewport = Clip { l: 0, t: 0, r: W, b: H };
    let vert = |i: usize| Vert { x: x[i] as f32 / 16.0, y: y[i] as f32 / 16.0, c: [255; 4] };
    let mut raw = Vec::new();
    if dev == "ramp" {
        let tl = |i| Tl { sx: vert(i).x, sy: vert(i).y, sz: 0.5, rhw: 1.0, c: 0xff00_0000 };
        for triangle in clip([0, 1, 2].map(tl), W as f32, H as f32) {
            let raster = raster_as(triangle.map(|v| Vert { x: v.sx, y: v.sy, c: v.c.to_le_bytes() }), viewport, true, Attrs::Ramp)
                .map_err(|e| format!("ramp walker: {x:?} {y:?}: {e:?}"))?;
            if let Some(r) = raster {
                raw.extend(r.px.into_iter().map(|p| (p.x, p.y)));
            }
        }
    } else if let Some(r) = raster([0, 1, 2].map(vert), viewport, true).map_err(|e| format!("{dev} walker: {x:?} {y:?}: {e:?}"))? {
        raw.extend(r.px.into_iter().map(|p| (p.x, p.y)));
    }
    let pitch = W * 4;
    let mut raw_visible = [false; 132];
    let mut mapped = [false; 132];
    for (px, py) in raw {
        let left = if py == 0 { 0 } else { -1 };
        if !(left..=W).contains(&px) || !(0..H).contains(&py) || distance(px, py) < -1.5 {
            return Err(format!("{dev} illegal raw span ({px},{py}), d={}: {x:?} {y:?}", distance(px, py)));
        }
        // Linear byte address independently, not the model's walked() function.
        let at = py * pitch + px * 4;
        if at < 0 || at % 4 != 0 {
            return Err(format!("{dev} invalid byte address {at}: ({px},{py})"));
        }
        if at < H * pitch {
            mapped[usize::try_from(at / 4).unwrap()] = true;
        }
        if (0..W).contains(&px) {
            raw_visible[usize::try_from(py * W + px).unwrap()] = true;
        }
    }
    let r = rows(&out, "dd rt");
    if r.len() != H as usize || r.iter().any(|row| row.len() != (W * 8) as usize) {
        return Err(format!("{dev} unexpected dump dimensions: {x:?} {y:?}"));
    }
    for (py, row) in r.iter().enumerate() {
        for px in 0..W as usize {
            let k = py * W as usize + px;
            let on = &row[8 * px..8 * px + 8] != "00000000";
            let d = distance(px as i64, py as i64);
            if d > 1.5 && (!raw_visible[k] || !on) {
                return Err(format!("{dev} missing interior ({px},{py}), d={d}: {x:?} {y:?}"));
            }
            if on != mapped[k] {
                return Err(format!("{dev} mismatched pitched ({px},{py}): drawn={on}, expected={}: {x:?} {y:?}", mapped[k]));
            }
        }
    }
    Ok(true)
}

#[test]
fn ramp_right_span_lands_in_the_following_row() {
    assert!(check_walk_geometry_and_pitch([189, -40, 175], [26, 4, -2], "ramp").unwrap());
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, ..ProptestConfig::default() })]

    /// Clear of the whole target: every pixel the color as the target holds it
    #[test]
    fn clear_fills_the_target(v in prop::sample::select(vec![2u32, 3, 7]), f in prop::sample::select(FMTS.to_vec()), w in 1u32..12, h in 1u32..9, c: u32) {
        let out = run(&format!("d3d {v}\nd3ddev rgb {f} {w} {h}\nd3dclear {c:#x}\nd3ddump\n"));
        let b = if f == "24" { 3 } else if f == "32" { 4 } else { 2 };
        let px: String = pixel(Fmt::parse(f).unwrap(), c).to_le_bytes()[..b].iter().map(|x| format!("{x:02x}")).collect();
        for r in rows(&out, "dd rt") {
            prop_assert_eq!(r, px.repeat(w as usize));
        }
    }

    /// With culling off, orders that give the same Y-sorted vertices have the same coverage.
    /// Tied tops can swap the long and short edges and round differently, as measured on Windows.
    /// Drawing the same flat-colored triangle twice is idempotent for every order, including ties.
    #[test]
    fn vertex_order_and_redraw(x: [i64; 3], y: [i64; 3], c in 0u32..0x100_0000) {
        let x = x.map(|v| v.rem_euclid(200) - 20);
        let y = y.map(|v| v.rem_euclid(150) - 20);
        let t = |i: [usize; 3]| format!("d3dtri {:#x} {} {} {} {} {} {}\n", c | 0xff00_0000, x[i[0]], y[i[0]], x[i[1]], y[i[1]], x[i[2]], y[i[2]]);
        let base = "d3d 7\nd3ddev rgb 32 10 8\nd3drs set 22 1\nd3dclear 0xff000000\n";
        let a = try_run(&format!("{base}{}d3ddump\n", t([0, 1, 2])));
        if let Ok(a) = a {
            let mut groups = std::collections::BTreeMap::new();
            for o in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                // Y ties keep call order except when the two later vertices are
                // both higher than the first, in which case the last comes first.
                let mut key = o;
                key.sort_by_key(|i| y[*i]);
                if y[o[1]] == y[o[2]] && y[o[1]] < y[o[0]] {
                    key.swap(0, 1);
                }
                let actual = if o == [0, 1, 2] { a.clone() } else { run(&format!("{base}{}d3ddump\n", t(o))) };
                if let Some(expected) = groups.get(&key) {
                    prop_assert_eq!(&actual, expected);
                } else {
                    groups.insert(key, actual.clone());
                }
                prop_assert_eq!(&actual, &run(&format!("{base}{}{}d3ddump\n", t(o), t(o))));
            }
        }
    }

    /// the software walk of a triangle inside the target (d3dim700's NoClip walker, spans
    /// unclamped): no pixel left of the target's left side, above or below it, nor more than one
    /// column past its right side (D3D7.TRI.CLIP). The pixel at column w can span row padding
    /// and the next row on a 24-bit target (d3d7rowspill).
    #[test]
    fn soft_walk_overruns_by_one_column_at_most(v in prop::array::uniform6(0i64..=320), w in 1i64..=20, h in 1i64..=20) {
        use kikizake::model::d3dim::{raster, Clip, Vert};
        let (wx, hy) = (w * 16, h * 16);
        let vert = |i: usize| Vert { x: (v[2 * i] % (wx + 1)) as f32 / 16.0, y: (v[2 * i + 1] % (hy + 1)) as f32 / 16.0, c: [0x80; 4] };
        let clip = Clip { l: 0, t: 0, r: w, b: h };
        let Some(r) = raster([vert(0), vert(1), vert(2)], clip, false).unwrap() else { return Ok(()) };
        for q in &r.px {
            prop_assert!((0..=w).contains(&q.x) && (0..h).contains(&q.y), "{v:?} {w}x{h}: ({}, {})", q.x, q.y);
        }
    }

    /// Exercise horizontally unclipped RGB spans with vertical clipping, signed
    /// subpixel coordinates, and both orders of the vertices.
    #[test]
    fn unclipped_rgb_walk_stays_in_the_pitched_address_domain(
        x in prop::array::uniform3(prop_oneof![8 => any::<u16>(), 1 => Just(0), 1 => Just(u16::MAX)]),
        y in prop::array::uniform3(prop_oneof![
            12 => -32i32..=4128,
            3 => any::<i32>(),
            1 => Just(i32::MIN),
            1 => Just(i32::MAX),
        ]),
        w in prop_oneof![2 => Just(1i64), 4 => 2i64..=20, 1 => 21i64..=256],
        h in prop_oneof![2 => Just(1i64), 4 => 2i64..=20, 1 => 21i64..=256],
    ) {
        use kikizake::model::d3dim::{raster, Clip, Vert, Walker};
        let right = if w == 1 { 16 } else { w * 16 - 1 };
        let x = x.map(|v| -15 + i64::from(v) * (right + 15) / i64::from(u16::MAX));
        let clip = Clip { l: 0, t: 0, r: w, b: h };
        let vert = |i: usize| Vert { x: x[i] as f32 / 16.0, y: y[i] as f32 / 16.0, c: [0x80; 4] };
        for order in [[0, 1, 2], [0, 2, 1]] {
            let r = raster(order.map(vert), clip, false)
                .map_err(|err| TestCaseError::fail(format!("{x:?} {y:?} {w}x{h} {order:?}: {err:?}")))?;
            let Some(r) = r else { continue };
            prop_assert_eq!(r.walker, Walker::NoClip);
            for q in &r.px {
                let left = if q.y == 0 { 0 } else { -1 };
                prop_assert!((left..=w).contains(&q.x) && (0..h).contains(&q.y),
                    "{x:?} {y:?} {w}x{h} {order:?}: ({}, {})", q.x, q.y);
            }
        }
    }

    /// The clipped RGB walk stays inside the target for both vertex orders. Sample
    /// the full Windows LONG coordinate domain and supported target dimensions.
    #[test]
    fn clipped_rgb_walk_stays_in_target(
        v in prop::array::uniform6(prop_oneof![
            12 => -640i32..=960,
            3 => any::<i32>(),
            1 => Just(i32::MIN),
            1 => Just(i32::MAX),
        ]),
        c in prop::array::uniform3(any::<u32>()),
        gouraud in any::<bool>(),
        w in prop_oneof![4 => 1i64..=20, 1 => 21i64..=256],
        h in prop_oneof![4 => 1i64..=20, 1 => 21i64..=256],
    ) {
        use kikizake::model::d3dim::{raster, Clip, Vert, Walker};
        let vert = |i: usize| Vert {
            x: v[2 * i] as f32 / 16.0,
            y: v[2 * i + 1] as f32 / 16.0,
            c: c[i].to_le_bytes(),
        };
        let clip = Clip { l: 0, t: 0, r: w, b: h };
        for order in [[0, 1, 2], [0, 2, 1]] {
            let r = raster(order.map(vert), clip, gouraud)
                .map_err(|err| TestCaseError::fail(format!("{v:?} {w}x{h} {order:?}: {err:?}")))?;
            if let Some(r) = r {
                let right = if r.walker == Walker::Clip { w - 1 } else { w };
                for q in &r.px {
                    prop_assert!((0..=right).contains(&q.x) && (0..h).contains(&q.y),
                        "{v:?} {w}x{h} {order:?}: ({}, {})", q.x, q.y);
                }
            }
        }
    }

    /// the software rasterizers' Gouraud spans (crate::model::d3dim, D3D7.GOURAUD): each pixel's
    /// 8.8 colour, inside or across the target, lies within the f32 error and the truncated
    /// per-pixel step of the exact colour plane at that pixel (a level and an eighth, plus the
    /// span's length times 1/256), and the pixels are those of the walk alone
    #[test]
    fn gouraud_spans_follow_the_plane(v in prop::array::uniform6(-640i64..1280), c in prop::array::uniform3(any::<u32>())) {
        use kikizake::model::d3dim::{raster, Clip, Vert};
        let p = |i: usize| (v[2 * i], v[2 * i + 1]);
        let vert = |i: usize| Vert { x: v[2 * i] as f32 / 16.0, y: v[2 * i + 1] as f32 / 16.0, c: c[i].to_le_bytes() };
        let clip = Clip { l: 0, t: 0, r: 48, b: 40 };
        let den = ((p(1).0 - p(0).0) * (p(2).1 - p(0).1) - (p(2).0 - p(0).0) * (p(1).1 - p(0).1)) as f64;
        prop_assume!(den.abs() > 256.0 * 4.0);
        let Some(r) = raster([vert(0), vert(1), vert(2)], clip, true).unwrap() else { return Ok(()) };
        let g = raster([vert(0), vert(1), vert(2)], clip, false).unwrap().unwrap();
        prop_assert_eq!(r.px.iter().map(|q| (q.x, q.y)).collect::<Vec<_>>(), g.px.iter().map(|q| (q.x, q.y)).collect::<Vec<_>>());
        let width = r.px.iter().map(|q| q.x).max().unwrap_or(0) - r.px.iter().map(|q| q.x).min().unwrap_or(0) + 1;
        for q in &r.px {
            for k in 0..4 {
                let ch = |i: usize| f64::from(c[i].to_le_bytes()[k]);
                let (x, y) = (q.x as f64 * 16.0, q.y as f64 * 16.0);
                let l1 = ((x - p(0).0 as f64) * (p(2).1 - p(0).1) as f64 - (p(2).0 - p(0).0) as f64 * (y - p(0).1 as f64)) / den;
                let l2 = ((p(1).0 - p(0).0) as f64 * (y - p(0).1 as f64) - (x - p(0).0 as f64) * (p(1).1 - p(0).1) as f64) / den;
                let exact = 256.0 * (ch(0) + l1 * (ch(1) - ch(0)) + l2 * (ch(2) - ch(0)));
                // (a colour plane leaving 0..255 between the pixel centres wraps: left out)
                prop_assume!((0.0..=65280.0).contains(&exact));
                let got = f64::from(q.c[k]);
                prop_assert!((got - exact).abs() <= 288.0 + width as f64 + exact.abs() * 1e-5, "{:?} channel {k}: {got} against {exact}", (q.x, q.y));
            }
        }
    }

    /// the ramp device's span buffer (d3dim.dll): the first triangle a fresh device draws inside
    /// the target reads no stale specular (its spans' words alias no z), so every pixel is index
    /// 0, 0x8010 on 565 with z on and 0x0010 with it off; and a second, clipped one changes
    /// nothing but red; the first one's vertices up to 11 pixels, so no span runs past the right
    /// side of the last row into the memory after the surface (D3D7.TRI.CLIP, not measured)
    #[test]
    fn ramp_fresh_spans_are_index_zero(v in prop::array::uniform6(0i64..176), z in 0i64..=1000, zw in 0u32..2, c in prop::array::uniform6(-100i64..300)) {
        let base = format!("d3d 2\nd3ddev ramp 565 12 12\nd3drs set 22 1\nd3drs set 14 {zw}\nd3dclear 0\n");
        let out = run(&format!("{base}d3dtri 0xffffffff {} {} {} {} {} {} z {z}\nd3ddump\nd3dclear 0\nd3dtri 0xffffffff {} {} {} {} {} {} z 500\nd3ddump\n", v[0], v[1], v[2], v[3], v[4], v[5], c[0], c[1], c[2], c[3], c[4], c[5]));
        let want = if zw == 1 { "1080" } else { "1000" };
        let dumps: Vec<usize> = out.iter().enumerate().filter(|(_, l)| l.starts_with("dd rt")).map(|(i, _)| i).collect();
        for l in &out[dumps[0] + 1..dumps[1]] {
            for p in l.as_bytes().chunks(4) {
                let p = std::str::from_utf8(p).unwrap();
                prop_assert!(p == "0000" || p == want, "{v:?} z {z} zw {zw}: {p}");
            }
        }
        for l in &out[dumps[1] + 1..] {
            for p in l.as_bytes().chunks(4) {
                let p = std::str::from_utf8(p).unwrap();
                // (B5 = 16 and no green: only red's word takes the stale specular)
                let hi = u8::from_str_radix(&p[2..4], 16).unwrap();
                prop_assert!(p == "0000" || (&p[0..2] == "10" && hi % 8 == 0), "{c:?}: {p}");
            }
        }
    }

    /// the software rasterizers' lines (d3dim700's walk): one pixel per major column, each next to
    /// the one before (one column on, the row at most one off), every pixel within a pixel of the
    /// segment, and LASTPIXEL changing the last pixel only
    #[test]
    fn soft_lines_walk_one_column_at_a_time(v in prop::array::uniform4(-400i64..400)) {
        let (a, b) = ((v[0], v[1]), (v[2], v[3]));
        let on = kikizake::model::d3dim::line([a, b], true).unwrap();
        let off = kikizake::model::d3dim::line([a, b], false).unwrap();
        prop_assert!(on.starts_with(&off) && on.len() - off.len() <= 1, "{a:?} {b:?}");
        let xmajor = (b.0 - a.0).abs() >= (b.1 - a.1).abs();
        for w in on.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let (dmaj, dmin) = if xmajor { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
            prop_assert!(dmaj.abs() == 1 && dmin.abs() <= 1, "{a:?} {b:?}: {:?}", w);
        }
        let (ax, ay, bx, by) = (a.0 as f64 / 16.0, a.1 as f64 / 16.0, b.0 as f64 / 16.0, b.1 as f64 / 16.0);
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = dx * dx + dy * dy;
        for &(x, y) in &on {
            let t = if len2 > 0.0 { (((x as f64 - ax) * dx + (y as f64 - ay) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
            prop_assert!((ax + t * dx - x as f64).abs() <= 1.0 && (ay + t * dy - y as f64).abs() <= 1.0, "{a:?} {b:?}: ({x}, {y})");
        }
    }

    /// The Ramp triangle fan fits the viewport. Its spans keep the neighboring
    /// columns, with room for row-zero extrapolation on a one-row target.
    #[test]
    fn ramp_triangle_clip_bounds_the_raster(
        (w, h, v) in ramp_clip_triangles(),
        alpha in any::<[u8; 3]>(),
        gouraud in any::<bool>(),
    ) {
        use kikizake::model::d3dim::{raster_as, Attrs, Clip, Vert};
        use kikizake::model::ramp::{clip, Batch, Fill, Shading, Spans, Tl};
        let tl = |i: usize| Tl {
            sx: v[2 * i] as f32 / 16.0,
            sy: v[2 * i + 1] as f32 / 16.0,
            sz: 0.5,
            rhw: 1.0,
            c: u32::from(alpha[i]) << 24,
        };
        let vert = |t: Tl| Vert { x: t.sx, y: t.sy, c: t.c.to_le_bytes() };
        let viewport = Clip { l: 0, t: 0, r: w, b: h };
        for order in [[0, 1, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0], [1, 0, 2], [0, 2, 1]] {
            let mut spans = Spans::default();
            let sh = Shading { fill: Fill::Either { z_stage: false }, j: u32::from(alpha[order[0]]) << 16, gouraud, specular: false, fog: None };
            let mut batch = Batch::begin(&mut spans, sh);
            let mut positions = Vec::new();
            for triangle in clip(order.map(tl), w as f32, h as f32) {
                for t in triangle {
                    prop_assert!((0.0..=w as f32).contains(&t.sx) && (0.0..=h as f32).contains(&t.sy),
                        "{v:?} {w}x{h} {order:?}: {t:?}");
                    let grid = f64::from(t.sy) * 16_777_216.0;
                    prop_assert!(grid.fract() == 0.0,
                        "{v:?} {w}x{h} {order:?}: projected y {} lies off the grid", t.sy);
                    prop_assert!(h == 1 || grid == 0.0 || grid >= 2.0,
                        "{v:?} {w}x{h} {order:?}: projected y {} can extrapolate from row zero", t.sy);
                }
                let fail = |err| TestCaseError::fail(format!("{v:?} {w}x{h} {order:?}: {triangle:?}: {err:?}"));
                let raster = raster_as(triangle.map(vert), viewport, gouraud, Attrs::Ramp).map_err(fail)?;
                batch.tri(raster.as_ref()).map_err(fail)?;
                if let Some(raster) = raster {
                    for pixel in raster.px {
                        let columns = if h == 1 {
                            // The unbiased edge is in [-w, 2w + 1]. Reverse walks subtract one.
                            (-w - 1)..=(2 * w + 1)
                        } else if pixel.y == 0 {
                            0..=w
                        } else {
                            -1..=w
                        };
                        prop_assert!(columns.contains(&pixel.x) && (0..h).contains(&pixel.y),
                            "{v:?} {w}x{h} {order:?}: ({}, {})", pixel.x, pixel.y);
                        positions.push((pixel.x, pixel.y));
                    }
                }
            }
            batch.end().map_err(|err| TestCaseError::fail(format!("{v:?} {w}x{h} {order:?}: {err:?}")))?;
            prop_assert!(batch.out.iter().map(|p| (p.x, p.y)).eq(positions), "{v:?} {w}x{h} {order:?}: span positions changed");
        }
    }

    /// the ramp device's line clip (ClipSingleLine, no guard band): ends inside stay as they
    /// are, clipped ends lie in the viewport (on its closed sides) and near the segment, and a
    /// line wholly off one side is dropped
    #[test]
    fn ramp_line_clip_stays_on_the_segment(v in prop::array::uniform4(-300i64..500)) {
        use kikizake::model::ramp::{clip_line, Tl};
        let tl = |x: i64, y: i64| Tl { sx: x as f32 / 16.0, sy: y as f32 / 16.0, sz: 0.5, rhw: 1.0, c: 0 };
        let (a, b) = (tl(v[0], v[1]), tl(v[2], v[3]));
        let (w, h) = (12.0f32, 12.0f32);
        let inside = |t: &Tl| (0.0..w).contains(&t.sx) && (0.0..h).contains(&t.sy);
        let out = clip_line([a, b], w, h);
        // (both ends on the right or bottom side itself, outside by the outcodes but on the
        // plane: kept, with no pixel in the target either way)
        if (a.sx < 0.0 && b.sx < 0.0) || (a.sx > w && b.sx > w) || (a.sy < 0.0 && b.sy < 0.0) || (a.sy > h && b.sy > h) {
            prop_assert!(out.is_none(), "{v:?}");
        }
        let Some([p, q]) = out else { return Ok(()) };
        for (orig, got) in [(a, p), (b, q)] {
            if inside(&orig) {
                prop_assert!(orig.sx == got.sx && orig.sy == got.sy, "{v:?}");
            }
            prop_assert!((0.0..=w).contains(&got.sx) && (0.0..=h).contains(&got.sy), "{v:?}: {got:?}");
            let (dx, dy) = (b.sx - a.sx, b.sy - a.sy);
            let cross = ((got.sx - a.sx) * dy - (got.sy - a.sy) * dx).abs() / (dx * dx + dy * dy).sqrt().max(1e-3);
            prop_assert!(cross < 1e-2, "{v:?}: {got:?} off the segment by {cross}");
        }
    }

    /// a software line with an end past the guard band (d3d7dev farline-*: its walk whole): in a
    /// 12 × 12 target at most one pixel per column of its major axis, each within a pixel of the
    /// exact segment, and one in every major column the segment crosses well inside the target
    #[test]
    fn far_soft_lines_stay_on_the_segment(far in -400_000i64..400_000, side in 0usize..4, inner in prop::array::uniform2(0i64..192), mmx in any::<bool>()) {
        use kikizake::model::d3d7::{line, Family};
        let (fx, fy) = [(-66_000 - far.abs(), far), (66_000 + far.abs(), far), (far, -66_000 - far.abs()), (far, 66_000 + far.abs())][side];
        let (a, b) = ((fx, fy), (inner[0], inner[1]));
        let cover = line(Family::Soft { mmx }, [a, b], true, 12, 12).unwrap();
        let px: Vec<(i64, i64)> = cover.iter().enumerate().filter(|&(_, &c)| c).map(|(k, _)| (k as i64 % 12, k as i64 / 12)).collect();
        let xmajor = (b.0 - a.0).abs() >= (b.1 - a.1).abs();
        let (ax, ay, bx, by) = (a.0 as f64 / 16.0, a.1 as f64 / 16.0, b.0 as f64 / 16.0, b.1 as f64 / 16.0);
        let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
        let mut seen = std::collections::BTreeSet::new();
        for &(x, y) in &px {
            prop_assert!(seen.insert(if xmajor { x } else { y }), "{a:?} {b:?}: two pixels in one major column");
            // (a software line's pixel centres on the whole coordinates: d3dim700's (v + 7) >> 4)
            let (cx, cy) = (x as f64, y as f64);
            let d = ((cx - ax) * (by - ay) - (cy - ay) * (bx - ax)).abs() / len;
            prop_assert!(d < 1.0, "{a:?} {b:?}: ({x}, {y}) {d} off the segment");
        }
        // (a major column whose centre the segment crosses at least a pixel inside the target
        // on both axes, short of the inner end)
        for m in 1..11i64 {
            let c = m as f64;
            let (s0, s1, e) = if xmajor { (ax, bx, (ay, by)) } else { (ay, by, (ax, bx)) };
            let t = (c - s0) / (s1 - s0);
            let o = e.0 + t * (e.1 - e.0);
            let short = if xmajor { (c - bx).abs() > 1.0 } else { (c - by).abs() > 1.0 };
            if (0.0..1.0).contains(&t) && (0.5..10.5).contains(&o) && short {
                prop_assert!(seen.contains(&m), "{a:?} {b:?}: column {m} missed");
            }
        }
    }

    /// d3dim700's cut of a line at the guard band (d3d7dev farcolour-7-*): the ends it keeps lie
    /// in the band (in 28.4, after the snap), on the segment within a 16th, an end inside kept
    /// as it is, and each cut colour between the ends' bytes
    #[test]
    fn guard_cut_stays_on_the_segment(a in prop::array::uniform2(-400_000i64..400_000), b in prop::array::uniform2(-2000i64..2000), ca in any::<[u8; 4]>(), cb in any::<[u8; 4]>()) {
        use kikizake::model::d3d7::guard_clip;
        let (pa, pb) = ((a[0], a[1]), (b[0], b[1]));
        let Some((e, cs)) = guard_clip([(pa, ca), (pb, cb)]).unwrap() else {
            prop_assert!(false, "{pa:?} {pb:?}: a line with an end inside dropped");
            return Ok(());
        };
        // (trunc(16·x + 1/2) toward zero: an end left of or above 0 a 16th nearer it)
        let snap = |v: i64| if v < 0 { v + 1 } else { v };
        prop_assert!(e[1] == (snap(pb.0), snap(pb.1)), "{pa:?} {pb:?}: the inside end moved to {:?}", e[1]);
        prop_assert!(cs[1] == cb);
        let band = -4096 * 16..=4095 * 16;
        prop_assert!(band.contains(&e[0].0) && band.contains(&e[0].1), "{pa:?} {pb:?}: {:?}", e[0]);
        let (dx, dy) = ((pb.0 - pa.0) as f64, (pb.1 - pa.1) as f64);
        let cross = (((e[0].0 - pa.0) as f64) * dy - ((e[0].1 - pa.1) as f64) * dx).abs() / (dx * dx + dy * dy).sqrt().max(1.0);
        prop_assert!(cross <= 1.0 + 1e-3 * (dx.abs() + dy.abs()) / 16.0, "{pa:?} {pb:?}: {:?} off by {cross} 16ths", e[0]);
        for k in 0..4 {
            prop_assert!(cs[0][k] >= ca[k].min(cb[k]) && cs[0][k] <= ca[k].max(cb[k]), "{pa:?} {pb:?} channel {k}");
        }
    }

    /// The version 7 line clip accepts a LONG endpoint on either end of a segment
    /// with an endpoint inside the guard band, and retains that endpoint's color.
    #[test]
    fn guard_cut_accepts_long_endpoints(
        a in prop::array::uniform2(prop_oneof![4 => any::<i32>(), 1 => Just(i32::MIN), 1 => Just(i32::MAX)]),
        b in prop::array::uniform2(-65_536i64..=65_520),
        ca in any::<[u8; 4]>(),
        cb in any::<[u8; 4]>(),
    ) {
        use kikizake::model::d3d7::guard_clip;
        let a = ((i64::from(a[0]), i64::from(a[1])), ca);
        let snap = |v: i64| if v < 0 { v + 1 } else { v };
        let snapped = (snap(b[0]), snap(b[1]));
        let b = ((b[0], b[1]), cb);
        let band = -65_536..=65_520;
        for (ends, inside) in [([a, b], 1), ([b, a], 0)] {
            let (positions, colors) = guard_clip(ends)
                .map_err(|err| TestCaseError::fail(format!("{ends:?}: {err:?}")))?
                .ok_or_else(|| TestCaseError::fail(format!("{ends:?}: inside endpoint discarded")))?;
            prop_assert_eq!(positions[inside], snapped);
            prop_assert_eq!(colors[inside], cb);
            for (x, y) in positions {
                prop_assert!(band.contains(&x) && band.contains(&y), "{ends:?}: ({x}, {y})");
            }
        }
    }

    /// WARP's line clip (clean-room notes F): ends inside the viewport (x + 1/2 in 0..w) kept
    /// exactly, cut ends on the viewport's closed sides and within a 256th or so of the segment,
    /// and an attribute cut between its ends' values
    #[test]
    fn warp_line_cut_stays_on_the_segment(v in prop::array::uniform4(-2000i64..2000), a in prop::array::uniform2(0.0f32..1.0)) {
        use kikizake::model::warp::cut_line;
        let (p, q) = ((v[0], v[1]), (v[2], v[3]));
        let Some(c) = cut_line([p, q], [[a[0]], [a[1]]], 12, 12).unwrap() else { return Ok(()) };
        let fx = |n: i64| i128::from(n) * 16 + 128;
        for (k, orig) in [p, q].into_iter().enumerate() {
            let inside = (0..=12 * 256).contains(&fx(orig.0)) && (0..=12 * 256).contains(&fx(orig.1));
            let got = c.v[k];
            if inside {
                prop_assert!(got == (fx(orig.0), fx(orig.1)) || got.0.abs_diff(fx(orig.0)) <= 1 && got.1.abs_diff(fx(orig.1)) <= 1, "{v:?}: {got:?}");
            }
            prop_assert!((-1..=12 * 256 + 1).contains(&got.0) && (-1..=12 * 256 + 1).contains(&got.1), "{v:?}: {got:?} off the viewport");
            let (dx, dy) = ((fx(q.0) - fx(p.0)) as f64, (fx(q.1) - fx(p.1)) as f64);
            let cross = (((got.0 - fx(p.0)) as f64) * dy - ((got.1 - fx(p.1)) as f64) * dx).abs() / (dx * dx + dy * dy).sqrt().max(1.0);
            prop_assert!(cross <= 2.0, "{v:?}: {got:?} off the segment by {cross} 256ths");
            let [x] = c.a[k];
            prop_assert!(x >= a[0].min(a[1]) - 1e-6 && x <= a[0].max(a[1]) + 1e-6, "{v:?}: {x}");
        }
    }

    /// the software line's colour words (clean-room notes D.3): one word per walked pixel, the
    /// first within a step of the start's bytes << 8, each step the same f32 gradient, never
    /// below 0 nor past the larger end's word by more than one gradient, and flat (equal ends)
    /// exactly the start's word everywhere
    #[test]
    fn soft_line_colours_step_from_end_to_end(v in prop::array::uniform4(-400i64..400), c0 in prop::array::uniform4(any::<u8>()), c1 in prop::array::uniform4(any::<u8>())) {
        let walk = kikizake::model::d3dim::walk_line([(v[0], v[1]), (v[2], v[3])], true).unwrap();
        let cs = walk.colours(c0, c1).unwrap();
        prop_assert_eq!(cs.len(), walk.px.len());
        let flat = walk.colours(c0, c0).unwrap();
        prop_assert!(flat.iter().all(|w| *w == c0.map(|b| u16::from(b) << 8)), "{v:?}");
        let Some(&(first_x, first_y)) = walk.px.first() else { return Ok(()) };
        let (dx, dy) = (v[2] - v[0], v[3] - v[1]);
        let (start, first, delta) = if dx.abs() >= dy.abs() {
            (v[0], first_x, dx)
        } else {
            (v[1], first_y, dy)
        };
        let major = delta.abs();
        let initial = ((first * 16 - start) * delta.signum()).max(0);
        for (k, words) in cs.iter().enumerate() {
            let offset = initial + i64::try_from(k).unwrap() * 16;
            for (ch, word) in words.iter().enumerate() {
                let (a, b) = (i64::from(c0[ch]) << 8, i64::from(c1[ch]) << 8);
                let exact = ((a * major + (b - a) * offset) / major).max(0);
                let expected = exact.rem_euclid(1 << 16);
                let error = (i64::from(*word) - expected).abs();
                // Compare on the 16-bit ring so a rounding difference at a wrap stays local.
                prop_assert!(error.min((1 << 16) - error) <= 2,
                    "{v:?} {c0:?} {c1:?} ch {ch} k {k}: {word} vs {expected}");
            }
        }
    }

    /// a WARP line's own plane (clean-room notes D.4): the start's value at the start's own
    /// position and the end's at the end's, along the major axis only (the minor coordinate
    /// changes nothing)
    #[test]
    fn warp_line_planes_run_end_to_end(v in prop::array::uniform4(-640i64..1280), a in prop::array::uniform2(any::<u8>()), minor in -40i64..40) {
        use kikizake::model::warp::LinePlane;
        let (s, e) = ((v[0], v[1]), (v[2], v[3]));
        let xmajor = (e.0 - s.0).abs() >= (e.1 - s.1).abs();
        prop_assume!((e.0 - s.0).abs().max((e.1 - s.1).abs()) >= 16);
        let pl = LinePlane::new([s, e], a).unwrap();
        // pixel (i, j)'s centre is D3D7's (i, j): a 16th-grid end lies on one when a multiple of 16
        let at = |p: (i64, i64)| -> f64 {
            let (i, j) = (p.0.div_euclid(16), p.1.div_euclid(16));
            let (i2, j2) = if xmajor { (i, j + minor) } else { (i + minor, j) };
            let x = f64::from(pl.at(i, j).unwrap());
            prop_assert_eq_f(x, f64::from(pl.at(i2, j2).unwrap()));
            x
        };
        let (fa, fb) = (f64::from(a[0]) / 255.0, f64::from(a[1]) / 255.0);
        let slope = (fb - fa) / (if xmajor { e.0 - s.0 } else { e.1 - s.1 } as f64 / 16.0);
        for p in [s, e] {
            let off = (if xmajor { p.0.div_euclid(16) * 16 - s.0 } else { p.1.div_euclid(16) * 16 - s.1 }) as f64 / 16.0;
            let want = fa + slope * off;
            prop_assert!((at(p) - want).abs() < 1e-4 * (1.0 + slope.abs() * 100.0), "{v:?} {a:?}: {} vs {want}", at(p));
        }
    }

    /// WARP's Gouraud planes (the HAL devices): at every pixel centre inside the triangle's
    /// bounds the single precision value written to 8 bits is within one of the exact
    /// interpolation rounded, and a channel equal at the three vertices is that value everywhere
    #[test]
    fn warp_planes_follow_the_exact_plane(v in prop::array::uniform6(-640i64..1280), c in prop::array::uniform3(any::<u8>()), x in 0i64..80, y in 0i64..80) {
        use kikizake::model::warp::{unorm, Plane};
        let p = |i: usize| (v[2 * i], v[2 * i + 1]);
        let den = ((p(1).0 - p(0).0) * (p(2).1 - p(0).1) - (p(2).0 - p(0).0) * (p(1).1 - p(0).1)) as f64;
        prop_assume!(den.abs() > 256.0 * 16.0);
        let Some(pl) = Plane::new([p(0), p(1), p(2)], c).unwrap() else { return Ok(()) };
        let (fx, fy) = (x as f64 * 16.0, y as f64 * 16.0);
        let l1 = ((fx - p(0).0 as f64) * (p(2).1 - p(0).1) as f64 - (p(2).0 - p(0).0) as f64 * (fy - p(0).1 as f64)) / den;
        let l2 = ((p(1).0 - p(0).0) as f64 * (fy - p(0).1 as f64) - (fx - p(0).0 as f64) * (p(1).1 - p(0).1) as f64) / den;
        prop_assume!(l1.abs() <= 2.0 && l2.abs() <= 2.0);
        let ch = |i: usize| f64::from(c[i]);
        let exact = (ch(0) + l1 * (ch(1) - ch(0)) + l2 * (ch(2) - ch(0))).clamp(0.0, 255.0).round();
        let got = f64::from(unorm(pl.at(x, y).unwrap(), 8).unwrap());
        prop_assert!((got - exact).abs() <= 1.0, "{:?} at ({x}, {y}): {got} against {exact}", v);
        let flat = Plane::new([p(0), p(1), p(2)], [c[0]; 3]).unwrap().unwrap();
        prop_assert_eq!(unorm(flat.at(x, y).unwrap(), 8).unwrap(), u32::from(c[0]));
    }

    /// WARP's aliased lines (the HAL devices): every lit pixel's centre lies within a pixel of the
    /// segment. Each major-axis slice has at most two adjacent pixels. Axis-aligned lines
    /// still obey the tighter total-count bound (major length plus two).
    #[test]
    fn warp_lines_stay_by_the_segment(v in prop::array::uniform4(-160i64..800)) {
        let (w, h) = (40i64, 36i64);
        let (a, b) = ((v[0], v[1]), (v[2], v[3]));
        let cover = kikizake::model::warp::line([a, b], w, h).unwrap();
        let (ax, ay, bx, by) = (a.0 as f64 / 16.0, a.1 as f64 / 16.0, b.0 as f64 / 16.0, b.1 as f64 / 16.0);
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = dx * dx + dy * dy;
        let xmajor = dx.abs() >= dy.abs();
        let mut slices = vec![(0, i64::MAX, i64::MIN); if xmajor { w as usize } else { h as usize }];
        let mut lit = 0;
        for k in 0..cover.len() {
            if !cover[k] { continue; }
            lit += 1;
            let (ix, iy) = (k as i64 % w, k as i64 / w);
            let (major, minor) = if xmajor { (ix, iy) } else { (iy, ix) };
            let (count, lo, hi) = &mut slices[major as usize];
            *count += 1;
            *lo = (*lo).min(minor);
            *hi = (*hi).max(minor);
            let (px, py) = (ix as f64, iy as f64);
            let t = if len2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let (qx, qy) = (ax + t * dx - px, ay + t * dy - py);
            prop_assert!(qx.abs() <= 1.0 && qy.abs() <= 1.0, "{a:?} {b:?}: pixel ({px}, {py})");
        }
        for (count, lo, hi) in slices {
            prop_assert!(count <= 2 && (count < 2 || hi - lo == 1),
                "{a:?} {b:?}: {count} pixels in major slice, {lo}..{hi}");
        }
        if dx == 0.0 || dy == 0.0 {
            prop_assert!(lit as f64 <= dx.abs().max(dy.abs()) + 2.0, "{a:?} {b:?}: {lit} pixels");
        }
    }

    /// The software rasterizers' triangle walk stays within 1.5 px of its edges.
    /// Compare raw coordinates and independently pitched visible storage separately.
    #[test]
    fn walk_stays_by_the_edges(x: [i64; 3], y: [i64; 3], dev in prop::sample::select(vec!["rgb", "mmx", "ramp"])) {
        let x = x.map(|v| v.rem_euclid(241) - 40);
        let y = y.map(|v| v.rem_euclid(241) - 40);
        let inside = x.iter().all(|&v| (0..=160).contains(&v)) && y.iter().all(|&v| (0..=176).contains(&v));
        prop_assume!(inside || x.iter().any(|&v| !(0..=192).contains(&v)) || y.iter().any(|&v| !(0..=176).contains(&v)));
        let checked = check_walk_geometry_and_pitch(x, y, dev);
        prop_assert!(checked.is_ok(), "{checked:?}");
    }

    /// blending: alpha 255 gives the source's colors, alpha 0 the destination's, each scaled by 255/256
    #[test]
    fn blend_ends(seed in 1u32..1000, c in 0u32..0x100_0000, f in prop::sample::select(vec!["32", "24"])) {
        let base = format!("d3d 7\nd3ddev rgb {f} 6 3\nd3drs set 22 1\nd3dfill {seed}\n");
        let before = run(&format!("{base}d3ddump\n"));
        let tri = "-16 -16 600 -16 -16 600";
        let st = "d3drs set 27 1\nd3drs set 19 5\nd3drs set 20 6\n";
        let full = run(&format!("{base}{st}d3dtri {:#x} {tri}\nd3ddump\n", 0xff00_0000 | c));
        let none = run(&format!("{base}{st}d3dtri {c:#x} {tri}\nd3ddump\n"));
        let plain = run(&format!("{base}d3dtri {:#x} {tri}\nd3ddump\n", 0xff00_0000 | c));
        // (each end scaled by 255/256: one less for every value but 0, as Windows measures)
        let b = if f == "32" { 4 } else { 3 };
        let strip = |r: &String| (0..r.len() / 2).map(|i| u32::from_str_radix(&r[2 * i..2 * i + 2], 16).unwrap()).enumerate().map(|(i, d)| format!("{:02x}", if i % b == 3 { 0 } else { d * 255 >> 8 })).collect::<String>();
        prop_assert_eq!(rows(&full, "dd rt"), rows(&plain, "dd rt").iter().map(strip).collect::<Vec<String>>());
        prop_assert_eq!(rows(&none, "dd rt"), rows(&before, "dd rt").iter().map(strip).collect::<Vec<String>>());
    }

    /// a byte poked through Lock is what a dump then prints, and nothing else changes
    #[test]
    fn poke_reads_back(f in prop::sample::select(vec!["8", "565", "24", "32"]), w in 1u32..9, h in 1u32..6, seed in 1u32..999, y in 0u32..6, x in 0u32..36, v: u8) {
        prop_assume!(y < h);
        let b = match f { "8" => 1, "565" => 2, "24" => 3, _ => 4 };
        prop_assume!(x < w * b);
        let base = format!("dd\nddsurf 0 {w} {h} {f}\nddfill 0 {seed}\n");
        let before = run(&format!("{base}dddump 0\n"));
        let after = run(&format!("{base}ddlock 0 all\nddpoke 0 {x} {y} {v:02x}\nddunlock 0 none\ndddump 0\n"));
        let mut want = rows(&before, "dd 0");
        let r = &mut want[y as usize];
        r.replace_range(2 * x as usize..2 * x as usize + 2, &format!("{v:02x}"));
        prop_assert_eq!(rows(&after, "dd 0"), want);
    }

    /// bytes poked into a row's padding are what the 8 bpp backward copy's extra pixels take
    /// from there (DDRAW.LOCK.PADDING, DDRAW.OVERLAP8): the first extra pixel of row y is the
    /// padding byte dx before the end of row y - 1
    #[test]
    fn padding_reads_back(w in 29i64..32, dx in 1i64..4, v in prop::collection::vec(any::<u8>(), 18)) {
        let pokes: String = (0..6).map(|y| format!("ddpoke 0 {w} {y} {}\n", (w..32).map(|c| format!("{:02x}", v[(y * 3 + c - w) as usize])).collect::<String>())).collect();
        let out = run(&format!("dd\nddsurf 0 {w} 6 8\nddfill 0 7\nddlock 0 all\n{pokes}ddunlock 0 none\nddblt 0 {dx} 2 {} 4 0 0 2 4 4\ndddump 0\n", dx + 4));
        let r = rows(&out, "dd 0");
        for y in 2..4usize {
            // (the byte at address y·32 − dx: row y − 1, column 32 − dx)
            let c = 32 - dx;
            let want = if c >= w { v[((y as i64 - 1) * 3 + c - w) as usize] } else { u8::from_str_radix(&rows(&run(&format!("dd\nddsurf 0 {w} 6 8\nddfill 0 7\ndddump 0\n")), "dd 0")[y - 1][2 * c as usize..2 * c as usize + 2], 16).unwrap() };
            prop_assert_eq!(&r[y][0..2], format!("{want:02x}"));
        }
    }

    /// flipping a chain of n buffers n times brings every buffer's contents back
    #[test]
    fn flips_rotate(n in 1usize..4, seed in 1u32..999) {
        let mut text = format!("dd\nddchain 0 {n} 4 2 offscreen 3ddevice sysmem\n");
        for i in 0..=n {
            text += &format!("ddfill {i} {}\n", seed + i as u32);
        }
        let dumps: String = (0..=n).map(|i| format!("dddump {i}\n")).collect();
        let before = run(&format!("{text}{dumps}"));
        let flips = "ddflip 0 - novsync\n".repeat(n + 1);
        let after = run(&format!("{text}{flips}{dumps}"));
        prop_assert_eq!(before.iter().filter(|l| !l.starts_with("flip")).collect::<Vec<_>>(), after.iter().filter(|l| !l.starts_with("flip")).collect::<Vec<_>>());
        let one = run(&format!("{text}ddflip 0 - novsync\n{dumps}"));
        prop_assert_ne!(&before, &one);
    }

    /// a clip list reads back as given, with its bounding box
    #[test]
    fn clip_lists_round_trip(r in prop::collection::vec((-9i32..20, -9i32..20, 1i32..9, 1i32..9), 1..6)) {
        let rects: Vec<[i32; 4]> = r.iter().map(|&(x, y, w, h)| [x, y, x + w, y + h]).collect();
        let flat = rects.iter().flatten().map(|v| v.to_string()).collect::<Vec<_>>().join(" ");
        let out = run(&format!("dd\nddsurf 0 8 8 32\nddclip 0 {flat}\nddcliplist 0\n"));
        let b = [rects.iter().map(|r| r[0]).min().unwrap(), rects.iter().map(|r| r[1]).min().unwrap(), rects.iter().map(|r| r[2]).max().unwrap(), rects.iter().map(|r| r[3]).max().unwrap()];
        let bound = b.map(|v| v.to_string()).join(" ");
        prop_assert!(out.contains(&format!("cliplist {} {bound} : {flat}", rects.len())), "{:?}", out);
    }

    /// palette entries set are read back (8 bits, ALLOW256: no reserved entries)
    #[test]
    fn palette_entries_round_trip(start in 0u32..256, n in 1u32..64, seed in 1u32..999) {
        let n = n.min(256 - start);
        let out = run(&format!("dd\nddpal 0 7 8bit allow256\nddpalset 0 {start} {n} {seed}\nddpalget 0 {start} {n}\n"));
        let e = pal_entries(seed);
        let want: String = e[..n as usize].iter().map(|p| p.iter().map(|x| format!("{x:02x}")).collect::<String>()).collect();
        prop_assert!(out.iter().any(|l| l.split(' ').next_back() == Some(want.as_str())), "{:?}", out);
    }

    /// whatever text comes in, parsing and the models never panic
    #[test]
    fn never_panics(text in "(case [a-z]{1,3}\n|end\n|(dd|ddsurf|ddfill|dddump|ddclip|ddcliplist|ddpal|ddpalget|ddpalset|ddpalcaps|ddsetpal|ddgetpal|ddgetdc|ddreldc|dcpix|dcget|dcrect|dcbpp|ddlock|ddpoke|ddunlock|dddesc|ddcoop|ddchain|ddflip|ddblt|ddcolor|ddfast|d3d|d3denum|d3ddev|d3drs|d3dclear|d3dtri|d3dfill|d3ddump|d3dzdump)( (-?[0-9]{1,4}|0x[0-9a-f]{1,8}|#[0-9a-f]{6}|all|none|empty|get|set|z|rgb|hal|ref|565|32|24|8|z16|z32|primary|offscreen|3ddevice|sysmem|vid|8bit|allow256|readonly|-)){0,9}\n){0,40}") {
        let cases = parse_cases(&text);
        for c in &cases {
            let _ = run_case(c);
        }
        let out = model::run("x", &cases);
        prop_assert_eq!(parse_output(&out).cases.len(), cases.len());
        for l in text.lines() {
            let _ = tokens(l);
        }
    }
}

/// the models answer every case of these suites but the few the open clauses leave (as the
/// Windows comparison skips unmodeled cases, a lost answer would hide there)
#[test]
fn suites_stay_modeled() {
    use kikizake::generators;
    for (s, n32, n64) in [("ddraw", 0, 0), ("ddclip", 0, 0), ("ddpal", 0, 0), ("dddc", 0, 0), ("dd8", 0, 0), ("ddlock", 0, 0), ("ddflip", 0, 0), ("d3d7", 0, 0), ("d3d7dev", 0, 0), ("d3d7shade", 0, 0), ("d3d7edge", 0, 0), ("d3d7rast", 0, 0)] {
        let cases = parse_cases(&generators::suite(s).unwrap());
        for (arch, n) in [(32, n32), (64, n64)] {
            model::set_arch(arch);
            let res: Vec<_> = cases.iter().map(run_case).collect();
            let un = res.iter().filter(|r| matches!(r, Err(Fail::Unmodeled(_)))).count();
            assert_eq!(un, n, "{s}-{arch}");
            // (a generated line the model calls bad would be skipped as well)
            assert!(res.iter().all(|r| !matches!(r, Err(Fail::Bad | Fail::Empty))), "{s}-{arch}: a bad line");
        }
    }
    model::set_arch(32);
}

proptest! {
    /// a stretch's source index stays in the source, never goes back, takes every source index
    /// when it grows, and is the identity at equal counts, on every format and mirroring
    #[test]
    fn stretch_indices_are_monotone_and_cover(bpp in prop::sample::select(vec![8u32, 16, 24, 32]), mirrored: bool, rows: bool, s in 1i64..40, d in 1i64..60) {
        use kikizake::model::ddraw::{Axis, Stretch};
        let rule = Stretch::of(bpp, mirrored);
        let axis = if rows { Axis::Y } else { Axis::X };
        let ix: Vec<i64> = (0..d).map(|x| rule.source(axis, x, s, d)).collect();
        prop_assert!(ix.iter().all(|&i| (0..s).contains(&i)));
        prop_assert!(ix.windows(2).all(|w| w[0] <= w[1] && w[1] - w[0] <= (s + d - 1) / d));
        if d >= s {
            prop_assert_eq!(ix.iter().copied().collect::<std::collections::BTreeSet<_>>().len() as i64, s);
        }
        if d == s {
            prop_assert!(ix.iter().enumerate().all(|(x, &i)| i == x as i64));
        }
    }
}

proptest! {
    /// the entry a color goes to on an 8 bpp DC is no farther than any other, a color the table
    /// holds goes to the first entry of it, and the system palette maps each of its own colors
    /// back to itself
    #[test]
    fn nearest_entry_is_nearest(seed: u32, c in 0u32..0x100_0000, i in 0usize..256) {
        use kikizake::model::ddraw::{nearest_entry, SYSTEM_PALETTE};
        let tab: Vec<u32> = pal_entries(seed).iter().map(|e| u32::from(e[0]) << 16 | u32::from(e[1]) << 8 | u32::from(e[2])).collect();
        let d = |e: u32| -> u32 { [16u32, 8, 0].iter().map(|&s| (e >> s & 255).abs_diff(c >> s & 255).pow(2)).sum() };
        let n = usize::from(nearest_entry(&tab, c));
        prop_assert!(tab.iter().all(|&e| d(tab[n]) <= d(e)));
        let first = tab.iter().position(|&e| e == tab[i]).unwrap();
        prop_assert_eq!(usize::from(nearest_entry(&tab, tab[i])), first);
        prop_assert_eq!(usize::from(nearest_entry(&SYSTEM_PALETTE, SYSTEM_PALETTE[i])), i);
    }
}

/// the eight compares: each the negation of its opposite, Never and Always constant, every pair
/// of 0..=40 values
#[test]
fn compares_are_consistent() {
    use kikizake::model::d3d7::Cmp;
    for a in 0..=40u32 {
        for b in 0..=40u32 {
            let p = |c: Cmp| c.passes(a, b);
            assert!(!p(Cmp::Never) && p(Cmp::Always));
            assert_eq!(p(Cmp::Less), !p(Cmp::GreaterEqual));
            assert_eq!(p(Cmp::Greater), !p(Cmp::LessEqual));
            assert_eq!(p(Cmp::Equal), !p(Cmp::NotEqual));
            assert_eq!(p(Cmp::LessEqual), p(Cmp::Less) || p(Cmp::Equal));
        }
    }
    for v in 0..=9u32 {
        assert_eq!(Cmp::parse(v).is_some(), (1..=8).contains(&v));
    }
}

/// dithering: never below the truncated value nor more than one step above it, never past the
/// largest value, monotone in the value at each position, and 0 and 255 kept, for every value,
/// position and width
#[test]
fn dither_stays_within_a_step() {
    use kikizake::model::d3d7::dither;
    for bits in [5u32, 6] {
        for y in 0..4 {
            for x in 0..4 {
                let mut prev = 0;
                for v in 0..=255u32 {
                    let q = dither(v, bits, x, y);
                    let t = v >> (8 - bits);
                    assert!(q >= t && q <= t + 1 && q < 1 << bits, "{bits} {x} {y} {v}");
                    assert!(q >= prev);
                    prev = q;
                }
                assert_eq!(dither(0, bits, x, y), 0);
                assert_eq!(dither(255, bits, x, y), (1 << bits) - 1);
            }
        }
    }
}

proptest! {
    /// blend factors: ZERO/ONE pick a side exactly (software ONE is 256ths, the HAL's 1), the BOTH
    /// factors as the source sum to one whole, and every software factor stays in 0..=256
    #[test]
    fn blend_factors_bound(sf in 1u32..=13, df in 1u32..=13, s in any::<u8>(), d in any::<u8>(), a in any::<u8>()) {
        use kikizake::model::d3d7::{factors_hw, factors_soft, Factor};
        let f = (Factor::parse(sf).unwrap(), Factor::parse(df).unwrap());
        let (fs, fd) = factors_soft(f, u32::from(s), u32::from(d), u32::from(a));
        prop_assert!(fs <= 256 && fd <= 256);
        if matches!(f.0, Factor::BothSrcAlpha | Factor::BothInvSrcAlpha) {
            prop_assert_eq!(fs + fd, 255);
        }
        prop_assert_eq!(factors_soft((Factor::One, Factor::Zero), u32::from(s), u32::from(d), u32::from(a)), (256, 0));
        let (hs, hd) = factors_hw(f, f32::from(s) / 255.0, f32::from(d) / 255.0, f32::from(a) / 255.0);
        prop_assert!((0.0..=1.0).contains(&hs) && (0.0..=1.0).contains(&hd));
    }
}

/// a short edge's tie (D3D7.TRI.TIE) by where its f32 walk lies: f32 rounds to nearest, so the
/// edge mirrored about x = 0 lies on the other side by as much, and the two never both move a
/// pixel; a slope and first-row x exact in f32 (a rise of a power of two pixels and a top on
/// whole sixteenths) leave the edge on the pixel; for every edge of a small domain, rows 1 to 3
/// after its first
#[test]
fn ties_round_symmetrically() {
    let mut moved = 0;
    for tx in (-24..=24).step_by(5) {
        for ty in 0..20 {
            let first = (ty + 15) / 16;
            for dy in 1..48 {
                for dx in -48..=48 {
                    let (t, b) = ((tx, ty), (tx + dx, ty + dy));
                    let (tm, bm) = ((-tx, ty), (-tx - dx, ty + dy));
                    for k in 1..4 {
                        let (Some(p), Some(q)) = (f32_past(t, b, first, k, SlopeRound::Nearest), f32_past(tm, bm, first, k, SlopeRound::Nearest)) else { continue };
                        assert!(!(p && q), "{t:?} {b:?} row {k}");
                        if [16, 32].contains(&dy) {
                            assert!(!p && !q, "{t:?} {b:?} row {k}: exact in f32");
                        }
                        moved += usize::from(p || q);
                    }
                }
            }
        }
    }
    // (most slopes are not exact in f32: some edges move)
    assert!(moved > 1000, "{moved}");
}

/// a triangle with its bottom vertex on a pixel of row 1 (D3D7.TRI.EDGE): its top on row 0 off a
/// pixel, its middle on either side; row 1, where both edges meet at the bottom vertex, is empty
/// on both soft drawers
#[test]
fn one_row_tops_leave_row_1_empty() {
    let mut n = 0;
    for dev in ["rgb", "mmx"] {
        for tx in (1..176).step_by(7).filter(|x| x % 16 != 0) {
            for px in 0..=10 {
                for my in [3, 8, 13] {
                    for off in [-40, 40] {
                        let bx = 16 * px;
                        let mx = tx + (bx - tx) * my / 16 + off;
                        if !(0..=176).contains(&mx) {
                            continue;
                        }
                        let out = try_run(&format!("d3d 7\nd3ddev {dev} 565 12 4\nd3drs set 22 1\nd3dclear 0xff000000\nd3dtri 0xffffffff {tx} 0 {bx} 16 {mx} {my}\nd3ddump\n")).unwrap();
                        let r = rows(&out, "dd rt");
                        assert!(r[1].chars().all(|c| c == '0'), "{dev} ({tx},0) ({bx},16) ({mx},{my}): {}", r[1]);
                        n += 1;
                    }
                }
            }
        }
    }
    assert!(n > 1000, "{n}");
}

/// the long edge's tie (D3D7.TRI.TIE, D3D7.TRI.EDGE): its f32 slope rounds toward zero, so an
/// edge whose first-row x is exact (a top on a row) and whose slope is positive never lies past
/// the pixel, the edge mirrored about x = 0 never past when the edge is, and a slope exact in f32
/// leaves both on it; for every edge of a small domain, rows 1 to 3 after its first
#[test]
fn long_ties_round_toward_zero() {
    let (mut moved, mut checked) = (0, 0);
    for tx in (-24..=24).step_by(5) {
        for ty in 0..20 {
            let first = (ty + 15) / 16;
            for dy in 1..48 {
                for dx in -48..=48 {
                    let (t, b) = ((tx, ty), (tx + dx, ty + dy));
                    let (tm, bm) = ((-tx, ty), (-tx - dx, ty + dy));
                    for k in 1..4 {
                        let (Some(p), Some(q)) = (f32_past(t, b, first, k, SlopeRound::TowardZero), f32_past(tm, bm, first, k, SlopeRound::TowardZero)) else { continue };
                        checked += 1;
                        assert!(!(p && q), "{t:?} {b:?} row {k}");
                        if ty == first * 16 && dx > 0 {
                            assert!(!p, "{t:?} {b:?} row {k}: a slope cut toward zero");
                        }
                        if [16, 32].contains(&dy) {
                            assert!(!p && !q, "{t:?} {b:?} row {k}: exact in f32");
                        }
                        moved += usize::from(p || q);
                    }
                }
            }
        }
    }
    // (a negative slope cut toward zero lies past: some edges move)
    assert!(moved > 1000 && checked > 100_000, "{moved} {checked}");
}

/// D3D7.LINE: a line (|dx| >= |dy|, or the other way) draws exactly one pixel in each whole
/// column of its major axis strictly between its ends, the same one walked either way but at an
/// exact tie, where the two ways' f32 walks may lie side by side; LASTPIXEL off draws the same
/// pixels but at most the last one's; for every line between two points of a grid of fifths of a
/// pixel up to (5, 5) on a 6 x 6 target, on the RGB and MMX rasterizers (the ramp device walks the
/// same d3dim::line after its own clip, crate::model::ramp)
#[test]
fn lines_cross_each_column_once() {
    let (w, h) = (6i64, 6i64);
    let pts: Vec<(i64, i64)> = (0..17).flat_map(|i| (0..17).map(move |j| (i * 5, j * 5))).collect();
    let (mut drawn, mut ties) = (0, 0);
    for family in [Family::Soft { mmx: false }, Family::Soft { mmx: true }] {
        for &a in &pts {
            for &b in &pts {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let (Ok(on), Ok(off), Ok(back)) = (line(family, [a, b], true, w, h), line(family, [a, b], false, w, h), line(family, [b, a], true, w, h)) else { continue };
                drawn += 1;
                // off draws a subset of on, missing at most one pixel
                assert!(zip_eq(on.iter(), &off).all(|(&n, &f)| n || !f), "{a:?} {b:?}");
                assert!(zip_eq(on.iter(), &off).filter(|(n, f)| n != f).count() <= 1, "{a:?} {b:?}");
                if dx == 0 && dy == 0 {
                    assert!(on.iter().all(|&c| !c));
                    continue;
                }
                let xmajor = dx.abs() >= dy.abs();
                let (lo, hi) = if xmajor { (a.0.min(b.0), a.0.max(b.0)) } else { (a.1.min(b.1), a.1.max(b.1)) };
                for m in 0..if xmajor { w } else { h } {
                    if !(lo < m * 16 && m * 16 < hi) {
                        continue;
                    }
                    let cells = |c: &[bool]| -> Vec<i64> {
                        (0..if xmajor { h } else { w })
                            .filter(|&n| {
                                let (x, y) = if xmajor { (m, n) } else { (n, m) };
                                c[(y * w + x) as usize]
                            })
                            .collect()
                    };
                    // (an end's pixel may share the column with the line's); the two ways meet
                    // but at an exact tie (v + 7/16 a whole pixel), where they lie side by side
                    let (one, two) = (cells(&on), cells(&back));
                    let mid: Vec<i64> = one.iter().copied().filter(|n| two.contains(n)).collect();
                    let ((a0, b0), (a1, b1)) = if xmajor { (a, b) } else { ((a.1, a.0), (b.1, b.0)) };
                    let tie = ((b0 + 7) * (a1 - a0) + (m * 16 - a0) * (b1 - b0)).rem_euclid(16 * (a1 - a0)) == 0;
                    let near = one.iter().any(|p| two.iter().any(|q| (p - q).abs() == 1));
                    assert!(one.len() <= 2 && (!mid.is_empty() || (tie && near)), "{a:?} {b:?} column {m}: {one:?} {two:?}");
                    ties += usize::from(tie && mid.is_empty());
                }
            }
        }
    }
    // (exact ties are walked too, and some go apart)
    assert!(drawn > 100_000 && ties > 100, "{drawn} {ties}");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2048, ..ProptestConfig::default() })]

    /// D3D7.GOURAUD (software): at the span's anchor the 8.8 color is the floor of 256 · the
    /// exact color; each step across strays from the exact color by at most 1/256 more (the
    /// step is the exact one cut toward zero); one color at every vertex is that color, whole,
    /// everywhere
    #[test]
    fn gouraud_steps_from_the_anchor(v in prop::array::uniform3((0i64..1024, 0i64..256)), col: [u8; 3], py in 0i64..16, a in 0i64..64, px in 0i64..64) {
        let den = (v[1].0 - v[0].0) * (v[2].1 - v[0].1) - (v[2].0 - v[0].0) * (v[1].1 - v[0].1);
        prop_assume!(den != 0);
        let exact = |x: i64| -> f64 {
            let (x, y) = (x as f64 * 16.0, py as f64 * 16.0);
            let p = |i: usize| (v[i].0 as f64, v[i].1 as f64);
            let ((x0, y0), (x1, y1), (x2, y2)) = (p(0), p(1), p(2));
            let d = den as f64;
            let l1 = ((x - x0) * (y2 - y0) - (x2 - x0) * (y - y0)) / d;
            let l2 = ((x1 - x0) * (y - y0) - (x - x0) * (y1 - y0)) / d;
            let c = |i: usize| f64::from(col[i]);
            c(0) + l1 * (c(1) - c(0)) + l2 * (c(2) - c(0))
        };
        let at = |x: i64| f64::from(gouraud_channel(v, col, x, py, a).raw());
        let e = 256.0 * exact(a);
        if (0.0..65535.0).contains(&e) {
            prop_assert!((at(a) - e.floor()).abs() <= 1.0, "{} {}", at(a), e);
        }
        let (ex, k) = (256.0 * exact(px), (px - a).abs() as f64);
        if (0.0..65535.0).contains(&ex) && (0.0..65535.0).contains(&e) {
            prop_assert!((at(px) - ex).abs() <= k + 2.0, "{} {} {}", at(px), ex, k);
        }
        let one = gouraud_channel(v, [col[0]; 3], px, py, a);
        prop_assert_eq!(one.raw(), u32::from(col[0]) << 8);
    }
}

/// two floats from the same expression evaluated equal
fn prop_assert_eq_f(a: f64, b: f64) {
    assert!(a.to_bits() == b.to_bits(), "{a} != {b}");
}

/// the bytes before a surface that an 8 bpp backward Blt copies in are the heap's: Windows'
/// recordings of one executor and source differ there (dd8-64 overlap8front: 90 a5 52 .. and
/// 10 a5 52 .. in its first row), so the model prints them unknown ("??") on both
/// architectures and its answer agrees with each recording (DDRAW.LOCK.PAD)
#[test]
fn bytes_before_a_surface_are_unknown() {
    let text = "dd\nddsurf 0 32 6 8\nddfill 0 3544\nddblt 0 1 0 5 2 0 0 0 4 2\ndddump 0\n";
    for arch in [32, 64] {
        model::set_arch(arch);
        let r = rows(&run(text), "dd 0 ");
        assert!(r[0].starts_with("??") && !r[0][2..].contains('?'), "{arch}: {}", r[0]);
        for (i, row) in r.iter().enumerate().skip(1) {
            assert!(!row.contains('?'), "{arch}: row {i} {row}");
        }
        for first in ["90", "10", "00", "b4", "52"] {
            let got = format!("{first}{}", &r[0][2..]);
            let want = format!("case p\n{}\n", r.join("\n"));
            let rep = kikizake::compare::compare_text(&want, &format!("case p\n{got}\n{}\n", r[1..].join("\n")));
            assert!(rep.differ.is_empty(), "{arch} {first}: {:?}", rep.differ);
        }
    }
    model::set_arch(32);
}

/// an unknown byte poisons what computes with it: a source key compared against it, or a
/// GetPixel of it, is unmodeled, and a byte poked over it at 8 bpp makes it known again
#[test]
fn unknown_bytes_are_never_computed_with() {
    let base = "dd\nddsurf 0 32 6 8\nddfill 0 3544\nddblt 0 1 0 5 2 0 0 0 4 2\n";
    model::set_arch(64);
    let unmodeled = |t: String| assert!(matches!(try_run(&t), Err(Fail::Unmodeled(_))), "{t}");
    unmodeled(format!("{base}ddsurf 1 32 6 8\nddkey 0 src 7\nddblt 1 0 0 32 6 0 all keysrc\ndddump 1\n"));
    unmodeled(format!("{base}ddgetdc 0\ndcget 0 0 0\n"));
    // (a plain copy carries the unknown byte along)
    let copied = run(&format!("{base}ddsurf 1 32 6 8\nddblt 1 0 0 32 6 0 all\ndddump 1\n"));
    assert!(rows(&copied, "dd 1 ")[0].starts_with("??"), "{copied:?}");
    let poked = run(&format!("{base}ddlock 0 all\nddpoke 0 0 0 5a\nddunlock 0 none\ndddump 0\n"));
    assert!(!poked.iter().any(|l| l.contains('?')), "{poked:?}");
    model::set_arch(32);
}

// x86 Windows build 26100, d3d7dev runner, RGB and MMX. Each image was read
// through Lock after clearing to zero. Values are little-endian RGB565 bytes.
#[test]
fn long_endpoints_match_the_windows_line_images() {
    let vertical = ["0000", "01f0", "04d8", "07c0", "0ba0", "0e88",
                    "1170", "1458", "1740", "1a28", "1d08", "0100"];
    for device in ["rgb", "mmx"] {
        for token in ["2147483647", "-2147483648", "0x80000000", "-2147483649",
                      "4294967296", "0x100000000"] {
            let out = run(&format!(
                "d3d 7\nd3ddev {device} 565 12 12\nd3drs set 22 1\nd3dclear 0\n\
                 d3dline 0xffff0000/0xff0000ff 8 8 {token} 170\nd3ddump\n"
            ));
            assert_eq!(&out[..3], ["d3d ok", "d3ddev ok", "dd rt 12 12 16"]);
            assert_eq!(out.len(), 15);
            for (y, row) in out[3..].iter().enumerate() {
                let expected = match token {
                    "4294967296" | "0x100000000" => format!("{}{}", vertical[y], "0000".repeat(11)),
                    "2147483647" if y == 0 => format!("0000{}", "00f8".repeat(11)),
                    _ if y == 0 => format!("00f8{}", "0000".repeat(11)),
                    _ => "0000".repeat(12),
                };
                assert_eq!(row, &expected, "{device} {token} row {y}");
            }
        }
    }
}

/// color fills write the pixel-format value to every pixel and drop bits above the surface mask;
/// rectangle and format boundaries are enumerated.
#[test]
fn color_fills_mask_to_the_surface_format() {
    for (fmt, bpp) in [("8", 1usize), ("565", 2), ("24", 3), ("32", 4)] {
        let bits = bpp * 8;
        for v in [0u32, 1, 0x7f, 0xff, 0x1234_5678, 0xffff_ffff] {
            let out = run(&format!("dd\nddsurf 0 3 2 {fmt}\nddcolor 0 all {v:#x}\ndddump 0\n"));
            let mask = if bits == 32 { u32::MAX } else { (1u32 << bits) - 1 };
            let px = (v & mask).to_le_bytes()[..bpp].iter().map(|b| format!("{b:02x}")).collect::<String>();
            assert_eq!(rows(&out, "dd 0"), vec![px.repeat(3); 2], "{fmt} {v:#x}");
        }
    }
    let out = run("dd\nddsurf 0 4 3 565\nddcolor 0 1 1 3 2 0xffffffff\ndddump 0\n");
    assert_eq!(rows(&out, "dd 0"), ["0000000000000000", "0000ffffffff0000", "0000000000000000"]);
}

/// MEASURED (DDRAW.FORMATS, golden ddraw): every ordered pair of surfaces with different
/// pixel formats rejects a blit as DDERR_UNSUPPORTED and leaves the destination untouched.
#[test]
fn blits_between_different_formats_are_unsupported() {
    for a in ["8", "565", "24", "32"] {
        for b in ["8", "565", "24", "32"] {
            if a == b { continue }
            let text = format!("dd\nddsurf 0 2 2 {a}\nddsurf 1 2 2 {b}\nddblt 0 0 0 2 2 1 0 0 2 2\ndddump 0\n");
            let out = run(&text);
            assert!(out.iter().any(|l| l == "ret 80004001"), "{a} <- {b}: {out:?}");
            let bytes = match a { "8" => 2, "565" => 4, "24" => 6, _ => 8 };
            assert_eq!(rows(&out, "dd 0"), vec!["00".repeat(bytes); 2], "{a} <- {b}");
        }
    }
}

/// 32-bit source keys compare all 32 bits: changing only the alpha byte makes a pixel visible,
/// while an exact key match is omitted.
#[test]
fn source_keys_compare_all_32_bits() {
    let base = "dd\nddsurf 0 1 1 32\nddsurf 1 1 1 32\n";
    let visible = run(&format!("{base}ddcolor 1 all 0x00223344\nddkey 1 src 0x11223344\nddblt 0 0 0 1 1 1 0 0 1 1 keysrc\ndddump 0\n"));
    assert_eq!(rows(&visible, "dd 0"), ["44332200"]);
    let exact = run(&format!("{base}ddcolor 1 all 0x11223344\nddkey 1 src 0x11223344\nddblt 0 0 0 1 1 1 0 0 1 1 keysrc\ndddump 0\n"));
    assert_eq!(rows(&exact, "dd 0"), ["00000000"]);
}

/// unsupported destination keys, unset key flags and a missing blit source take their measured
/// error paths without changing the destination.
#[test]
fn key_and_source_errors_are_the_measured_hresults() {
    let base = "dd\nddsurf 0 1 1 32\nddsurf 1 1 1 32\n";
    let dest = run(&format!("{base}ddkey 0 dest 0\n"));
    assert!(dest.iter().any(|l| l == "ddkey hr 887600dc"), "{dest:?}");
    let ov = run(&format!("{base}ddblt 0 0 0 1 1 1 0 0 1 1 keydestov 0\ndddump 0\n"));
    assert!(ov.iter().any(|l| l == "ret 887600dc"), "{ov:?}");
    let unset = run(&format!("{base}ddblt 0 0 0 1 1 1 0 0 1 1 keysrc\ndddump 0\n"));
    assert!(unset.iter().any(|l| l == "ret 80070057"), "{unset:?}");
    assert_eq!(rows(&unset, "dd 0"), ["00000000"]);
    let none = run(&format!("{base}ddblt 0 0 0 1 1 - 0 0 1 1\ndddump 0\n"));
    assert!(none.iter().any(|l| l == "ret 80070057"), "{none:?}");
    assert_eq!(rows(&none, "dd 0"), ["00000000"]);
}

/// equal-format blits copy exact rectangles, BltFast lands at its destination coordinate, and
/// the mirror flags reverse the source axes independently.
#[test]
fn blit_copy_fast_and_mirror_follow_the_rectangles() {
    let setup = "dd\nddsurf 0 3 3 32\nddsurf 1 2 2 32\nddcolor 1 0 0 1 1 1\nddcolor 1 1 0 2 1 2\nddcolor 1 0 1 1 2 3\nddcolor 1 1 1 2 2 4\n";
    let px = |v: u8| format!("{v:02x}000000");
    let plain = run(&format!("{setup}ddblt 0 0 0 2 2 1 0 0 2 2\ndddump 0\n"));
    assert_eq!(rows(&plain, "dd 0")[..2], [px(1)+&px(2)+&px(0), px(3)+&px(4)+&px(0)]);
    let fast = run(&format!("{setup}ddfast 0 1 1 1 0 0 2 2\ndddump 0\n"));
    assert_eq!(rows(&fast, "dd 0")[..2], [px(0).repeat(3), px(0)+&px(1)+&px(2)]);
    let lr = run(&format!("{setup}ddblt 0 0 0 2 2 1 0 0 2 2 mirrorlr\ndddump 0\n"));
    assert_eq!(rows(&lr, "dd 0")[..2], [px(2)+&px(1)+&px(0), px(4)+&px(3)+&px(0)]);
    let ud = run(&format!("{setup}ddblt 0 0 0 2 2 1 0 0 2 2 mirrorud\ndddump 0\n"));
    assert_eq!(rows(&ud, "dd 0")[..2], [px(3)+&px(4)+&px(0), px(1)+&px(2)+&px(0)]);
}

/// empty or out-of-surface rectangles fail before drawing and leave the destination unchanged.
#[test]
fn invalid_rectangles_change_nothing() {
    let base = "dd\nddsurf 0 2 2 32\nddsurf 1 2 2 32\n";
    for op in [
        "ddcolor 0 0 0 0 1 0xffffffff",
        "ddcolor 0 1 0 3 1 0xffffffff",
        "ddblt 0 0 0 0 1 1 0 0 1 1",
        "ddblt 0 1 0 3 1 1 0 0 1 1",
    ] {
        let out = run(&format!("{base}{op}\ndddump 0\n"));
        assert!(out.iter().any(|l| l == "ret 88760096"), "{op}: {out:?}");
        assert_eq!(rows(&out, "dd 0"), vec!["00000000".repeat(2); 2], "{op}");
    }
}

/// lock rectangles reject inverted/out-of-surface ranges but accept empty ones; overlapping
/// locks are busy, disjoint ones coexist, and Unlock(NULL) consumes the first lock.
#[test]
fn lock_rectangles_busy_and_unlock_follow_the_lock_table() {
    let base = "dd\nddsurf 0 2 2 32\n";
    for r in ["1 0 3 1", "1 1 0 1"] {
        let out = run(&format!("{base}ddlock 0 {r}\n"));
        assert!(out.iter().any(|l| l == "lock hr 80070057"), "{r}: {out:?}");
    }
    let out = run(&format!("{base}ddlock 0 1 1 1 1\n"));
    assert!(out.iter().any(|l| l.starts_with("lock 8 ")), "{out:?}");
    let out = run(&format!("{base}ddlock 0 0 0 1 1\nddlock 0 1 0 2 1\nddlock 0 0 0 1 1\nddunlock 0 0 0 1 1\nddunlock 0 none\nddunlock 0 none\n"));
    assert!(out.iter().any(|l| l == "lock 8 0"), "{out:?}");
    assert!(out.iter().any(|l| l == "lock 8 4"), "{out:?}");
    assert!(out.iter().any(|l| l == "lock hr 887601ae"), "{out:?}");
    assert_eq!(out.iter().filter(|l| l.starts_with("unlock ")).map(String::as_str).collect::<Vec<_>>(), ["unlock 00000000", "unlock 00000000", "unlock 88760248"]);
}

/// a locked source or destination makes both Blt and color fill report DDERR_SURFACEBUSY.
#[test]
fn locked_surfaces_make_blits_and_fills_busy() {
    let base = "dd\nddsurf 0 1 1 32\nddsurf 1 1 1 32\n";
    let dst = run(&format!("{base}ddlock 0 all\nddblt 0 0 0 1 1 1 0 0 1 1\nddcolor 0 all 1\n"));
    assert_eq!(dst.iter().filter(|l| *l == "ret 887601ae").count(), 2, "{dst:?}");
    let src = run(&format!("{base}ddlock 1 all\nddblt 0 0 0 1 1 1 0 0 1 1\n"));
    assert!(src.iter().any(|l| l == "ret 887601ae"), "{src:?}");
}

/// device creation, both cooperative levels and the surface descriptor table expose the measured
/// fixed fields.
#[test]
fn device_coop_and_surface_desc_are_the_measured_tables() {
    let out = run("dd\nddcoop normal\nddcoop exclusive\nddsurf 0 3 2 565\ndddesc 0\n");
    assert_eq!(out.iter().take(3).map(String::as_str).collect::<Vec<_>>(), ["dd ok", "coop 00000000", "coop 00000000"]);
    assert!(out.iter().any(|l| l == "desc 0000100f 3 2 8 00000840 00000040 16 0000f800 000007e0 0000001f 00000000"), "{out:?}");
}

/// SetColorKey installs and clears a source key, while a blit-time override supplies one for
/// that blit even when the surface has none.
#[test]
fn source_key_setting_and_overrides_control_keying() {
    let base = "dd\nddsurf 0 1 1 32\nddsurf 1 1 1 32\nddcolor 1 all 5\n";
    let set = run(&format!("{base}ddkey 1 src 5\nddblt 0 0 0 1 1 1 0 0 1 1 keysrc\ndddump 0\n"));
    assert_eq!(rows(&set, "dd 0"), ["00000000"]);
    let clear = run(&format!("{base}ddkey 1 src 5\nddkey 1 src none\nddblt 0 0 0 1 1 1 0 0 1 1 keysrc\ndddump 0\n"));
    assert!(clear.iter().any(|l| l == "ret 80070057"), "{clear:?}");
    let over = run(&format!("{base}ddblt 0 0 0 1 1 1 0 0 1 1 keysrcov 5\ndddump 0\n"));
    assert_eq!(rows(&over, "dd 0"), ["00000000"]);
}

/// GetDC/ReleaseDC follow the measured ownership rules, including a DC taking precedence over
/// a lock when Unlock is asked.
#[test]
fn dc_lifecycle_and_unlock_conflict_follow_the_error_table() {
    let out = run("dd\nddsurf 0 1 1 32\nddgetdc 0\nddgetdc 0\nddreldc 0\nddreldc 0\n");
    assert!(out.iter().any(|l| l == "getdc hr 8876026c"), "{out:?}");
    assert!(out.iter().any(|l| l == "reldc hr 8876024a"), "{out:?}");
    let locked = run("dd\nddsurf 0 1 1 32\nddlock 0 all\nddgetdc 0\nddunlock 0 none\n");
    assert!(locked.iter().any(|l| l == "unlock 88760096"), "{locked:?}");
}

/// Windows' basic display driver rejects 24 bpp video-memory surfaces, and every creatable
/// format's pitch is the row's bytes padded to 4 for pixels of one or two bytes, to 8 for
/// four (MEASURED, ddlock vidw-*: every width 1..=33 and past the power-of-two lines, both
/// executors — the driver of Windows' runner; another driver pads otherwise, the spec's
/// clause records both). Lock and GetSurfaceDesc report the same pitch. The lattice here is
/// every width 1..=129 of the three byte sizes, the rule evaluated independently.
#[test]
fn video_memory_formats_and_pitches_follow_the_driver_table() {
    let bad = run("dd\nddsurf 0 2 2 24 vid\n");
    assert!(bad.iter().any(|l| l == "ddsurf failed 80004001"), "{bad:?}");
    for (fmt, bytes) in [("8", 1i64), ("555", 2), ("565", 2), ("32", 4), ("a32", 4)] {
        for w in 1..=129i64 {
            let align = if bytes == 4 { 8 } else { 4 };
            let row = w * bytes;
            let want = (row + align - 1) / align * align;
            let out = run(&format!("dd\nddsurf 0 {w} 1 {fmt} vid\nddlock 0 all\nddunlock 0 all\ndddesc 0\n"));
            assert!(out.iter().any(|l| l.starts_with(&format!("lock {want} "))), "{fmt} {w}: lock {out:?}");
            // Lock and GetSurfaceDesc agree, the issue's consistency check inside the model
            let desc = out.iter().find(|l| l.starts_with("desc ")).expect("{fmt} {w}: desc");
            assert_eq!(desc.split(' ').nth(2).map(str::parse::<i64>), Some(Ok(w)), "{fmt} {w}: {desc}");
            assert_eq!(desc.split(' ').nth(4).map(str::parse::<i64>), Some(Ok(want)), "{fmt} {w}: {desc}");
        }
    }
}

/// palette creation validates exactly one size plus the ALLOW256/8BITENTRIES/PRIMARY rules,
/// GetCaps returns the same bits, entry ranges are checked, and reserved entries survive
/// creation and SetEntries while ordinary entries round-trip.
#[test]
fn palette_tables_ranges_and_reserved_entries_follow_the_rules() {
    for size in ["", "1bit", "2bit", "4bit", "8bit", "1bit 2bit"] {
        for allow in [false, true] { for entries8 in [false, true] { for primary in [false, true] {
            let flags = [size, if allow { "allow256" } else { "" }, if entries8 { "8bitentries" } else { "" }, if primary { "primary" } else { "" }, "alpha initialize"].join(" ");
            let out = run(&format!("dd\nddpal 0 7 {flags}\nddpalcaps 0\n"));
            let sizes: Vec<_> = size.split_whitespace().collect();
            let cnt = match sizes.first() { Some(&"1bit") => 2, Some(&"2bit") => 4, Some(&"4bit") => 16, Some(&"8bit") => 256, _ => 0 };
            let ok = sizes.len() == 1 && !primary && (!allow || cnt == 256) && (!entries8 || cnt < 256) && !(allow && entries8);
            if ok {
                let base = match cnt { 2 => 0x100, 4 => 0x200, 16 => 1, _ => 4 };
                let caps = base | if entries8 { 2 } else { 0 } | if allow { 0x40 } else { 0 };
                assert!(out.iter().any(|l| l == &format!("palcaps {caps:08x}")), "{flags}: {out:?}");
            } else {
                assert!(out.iter().any(|l| l == "ddpal hr 80070057"), "{flags}: {out:?}");
            }
        }}}
    }
    for range in ["0 0", "15 2", "-1 1"] {
        let out = run(&format!("dd\nddpal 0 7 4bit\nddpalget 0 {range}\n"));
        assert!(out.iter().any(|l| l == "palget hr 80070057"), "{range}: {out:?}");
    }
    let out = run("dd\nddpal 0 7 8bit\nddpalget 0 0 1\nddpalget 0 255 1\n");
    assert!(out.iter().any(|l| l == "pal 00000000"), "{out:?}");
    assert!(out.iter().any(|l| l == "pal ffffff00"), "{out:?}");
    let want: String = pal_entries(9).iter().take(2).flatten().map(|b| format!("{b:02x}")).collect();
    let out = run("dd\nddpal 0 7 4bit\nddpalset 0 1 2 9\nddpalget 0 1 2\n");
    assert!(out.iter().any(|l| l == &format!("pal {want}")), "{out:?}");
}

/// only a 256-entry palette attaches to an 8 bpp surface; attach, query and detach follow the
/// measured error table.
#[test]
fn palette_attachment_follows_surface_format_and_lifetime() {
    let out = run("dd\nddsurf 0 1 1 8\nddpal 0 7 8bit\nddsetpal 0 0\nddgetpal 0\nddsetpal 0 none\nddgetpal 0\nddsetpal 0 none\n");
    assert!(out.iter().any(|l| l == "getpal 0"), "{out:?}");
    assert!(out.iter().any(|l| l == "getpal hr 8876023c"), "{out:?}");
    assert!(out.iter().any(|l| l == "setpal hr 8876023c"), "{out:?}");
    let wrong = run("dd\nddsurf 0 1 1 32\nddpal 0 7 8bit\nddsetpal 0 0\nddsurf 1 1 1 8\nddpal 1 7 4bit\nddsetpal 1 1\n");
    assert_eq!(wrong.iter().filter(|l| *l == "setpal hr 88760091").count(), 2, "{wrong:?}");
}

/// a surface DC reports the display bit count with the surface bitmap dimensions, and points
/// outside the surface are CLR_INVALID for both read and write forms.
#[test]
fn dc_metadata_and_outside_pixels_follow_the_table() {
    let out = run("dd\nddsurf 0 3 2 565\nddgetdc 0\ndcbpp 0\ndcget 0 -1 0\ndcpix 0 3 0 #ffffff\n");
    assert!(out.iter().any(|l| l == "dcbpp 32 16 3 2"), "{out:?}");
    assert_eq!(out.iter().filter(|l| *l == "pixel invalid").count(), 2, "{out:?}");

    // the bounds lattice: every position of a ring around the 3x2 surface — inside valid,
    // outside invalid, the boundary exactly at the surface's edges
    let mut text = String::from("dd\nddsurf 0 3 2 32\nddgetdc 0\n");
    let mut positions = Vec::new();
    for y in -1..4i64 {
        for x in -1..5i64 {
            positions.push((x, y));
            text += &format!("dcget 0 {x} {y}\n");
        }
    }
    let out = run(&text);
    let gets: Vec<&str> = out.iter().filter(|l| l.starts_with("pixel ")).map(String::as_str).collect();
    assert_eq!(gets.len(), positions.len(), "{out:?}");
    for (&(x, y), got) in zip_eq(positions.iter(), &gets) {
        let inside = (0..3).contains(&x) && (0..2).contains(&y);
        assert_eq!(*got == "pixel invalid", !inside, "at {x},{y}");
    }
}

/// BltFast with both key flags copies without keying; GDI rectangle fills normalize
/// inverted corners, 32-bit DC pixels write a zero top byte, and an unpalettized 8-bit DC uses
/// the system palette's black/white entries as nearest colors.
#[test]
fn fast_bothkeys_and_basic_dc_drawing_follow_the_rules() {
    let both = run("dd\nddsurf 0 1 1 32\nddsurf 1 1 1 32\nddcolor 0 all 0\nddcolor 1 all 5\nddkey 1 src 5\nddfast 0 0 0 1 0 0 1 1 srckey destkey\ndddump 0\n");
    assert_eq!(both, ["dd ok", "ret 00000000", "ret 00000000", "ret 00000000", "dd 0 1 1 32", "05000000"]);
    let fill = run("dd\nddsurf 0 2 1 32\nddgetdc 0\ndcrect 0 1 1 0 0 #112233\nddreldc 0\ndddump 0\n");
    assert_eq!(rows(&fill, "dd 0"), ["3322110000000000"]);
    let pix = run("dd\nddsurf 0 1 1 32\nddgetdc 0\ndcpix 0 0 0 #112233\ndcget 0 0 0\nddreldc 0\ndddump 0\n");
    assert!(pix.iter().any(|l| l == "pixel 112233"), "{pix:?}");
    assert_eq!(rows(&pix, "dd 0"), ["33221100"]);
    let pal = run("dd\nddsurf 0 1 1 8\nddgetdc 0\ndcget 0 0 0\ndcpix 0 0 0 #ffffff\ndcget 0 0 0\nddreldc 0\ndddump 0\n");
    assert!(pal.iter().any(|l| l == "pixel 000000"), "{pal:?}");
    assert!(pal.iter().any(|l| l == "pixel ffffff"), "{pal:?}");
    assert_eq!(rows(&pal, "dd 0"), ["ff"]);
}

/// bytes written through Lock land in memory order and bytes addressed into row padding are
/// accepted without changing any pixel.
#[test]
fn lock_writes_pixels_and_padding_by_byte_address() {
    let out = run("dd\nddsurf 0 1 1 32\nddlock 0 all\nddpoke 0 0 0 78563412\nddunlock 0 none\ndddump 0\n");
    assert_eq!(rows(&out, "dd 0"), ["78563412"]);
    let out = run("dd\nddsurf 0 3 1 8\nddlock 0 all\nddpoke 0 3 0 aa\nddunlock 0 none\ndddump 0\n");
    assert_eq!(rows(&out, "dd 0"), ["000000"]);
}

/// clipper attachment, list round-trip, no-list/no-clipper errors, BltFast rejection, and a
/// clipped blit past the destination edge follow the measured rules.
#[test]
fn clipper_states_lists_and_blts_follow_the_rules() {
    let base = "dd\nddsurf 0 3 2 32\nddsurf 1 3 2 32\nddcolor 1 all 0xffffffff\n";
    let none = run(&format!("{base}ddcliplist 0\n"));
    assert!(none.iter().any(|l| l == "cliplist clipper hr 88760238"), "{none:?}");
    let empty = run(&format!("{base}ddclip 0 empty\nddcliplist 0\nddcolor 0 all 1\nddblt 0 0 0 1 1 1 0 0 1 1\nddfast 0 0 0 1 0 0 1 1\n"));
    assert!(empty.iter().any(|l| l == "cliplist hr 887600cd"), "{empty:?}");
    assert!(empty.iter().filter(|l| *l == "ret 887600cd").count() >= 1, "{empty:?}");
    assert!(empty.iter().any(|l| l == "ret 8876023e"), "{empty:?}");
    let list = run(&format!("{base}ddclip 0 1 1 2 2 0 0 1 1\nddcliplist 0\n"));
    assert!(list.iter().any(|l| l == "cliplist 2 0 0 2 2 : 1 1 2 2 0 0 1 1"), "{list:?}");
    let blt = run(&format!("{base}ddclip 0 0 0 1 1\nddblt 0 -1 -1 2 1 1 0 0 3 2\ndddump 0\n"));
    assert_eq!(rows(&blt, "dd 0"), ["ffffffff0000000000000000", "000000000000000000000000"]);
    let gone = run(&format!("{base}ddclip 0 0 0 1 1\nddclip 0 none\nddcliplist 0\n"));
    assert!(gone.iter().any(|l| l == "cliplist clipper hr 88760238"), "{gone:?}");
}

/// flipping chains validate their capability bits, primary chains require exclusive mode, flips
/// rotate the chain, targeted flips exchange two buffers, and non-front/self targets refuse.
#[test]
fn flip_chains_rotate_exchange_and_validate_caps() {
    let bad3d = run("dd\nddchain 0 1 4 2 3ddevice\n");
    assert!(bad3d.iter().any(|l| l == "chain hr 88760064"), "{bad3d:?}");
    let primary = run("dd\nddchain 0 1 4 2 primary\nddcoop exclusive\nddchain 0 1 4 2 primary\nddchain 2 0 4 2 primary\n");
    assert!(primary.iter().any(|l| l == "chain hr 887600e1"), "{primary:?}");
    assert!(primary.iter().any(|l| l == "chain 2"), "{primary:?}");
    assert!(primary.iter().any(|l| l == "chain hr 88760234"), "{primary:?}");
    let text = concat!(
        "dd\nddchain 0 2 1 1 offscreen sysmem\n",
        "ddcolor 0 all 1\nddcolor 1 all 2\nddcolor 2 all 3\n",
        "ddflip 0 -\ndddump 0\ndddump 1\ndddump 2\n",
        "ddflip 0 2\ndddump 0\ndddump 1\ndddump 2\n",
        "ddflip 1 -\nddflip 0 0\n"
    );
    let out = run(text);
    let rows0: Vec<Vec<String>> = out.iter().enumerate().filter(|(_, l)| l.starts_with("dd 0 ") || l.starts_with("dd 1 ") || l.starts_with("dd 2 ")).map(|(i, _)| out[i + 1..i + 2].to_vec()).collect();
    assert_eq!(rows0, vec![
        vec!["02000000".to_string()], vec!["03000000".to_string()], vec!["01000000".to_string()],
        vec!["01000000".to_string()], vec!["03000000".to_string()], vec!["02000000".to_string()],
    ], "{out:?}");
    assert_eq!(out.iter().filter(|l| *l == "flip 88760246").count(), 2, "{out:?}");
}

/// DDPCAPS_8BITENTRIES moves one byte per entry through the PALETTEENTRY array: creation and
/// Set/Get use the first bytes of the flattened RGBA entries, with the unread bytes left 0xcc.
#[test]
fn palette_entries8_move_one_byte_per_entry() {
    for (flag, n) in [("1bit", 2usize), ("2bit", 4), ("4bit", 16)] {
        let flat: Vec<u8> = pal_entries(7).iter().flatten().copied().collect();
        let hex = |b: &[u8]| b.iter().map(|v| format!("{v:02x}")).collect::<String>();
        let out = run(&format!("dd\nddpal 0 7 {flag} 8bitentries\nddpalget 0 0 {n}\n"));
        let want = format!("pal {}{}", hex(&flat[..n]), "cc".repeat(3 * n));
        assert!(out.iter().any(|l| l == &want), "{flag}: {out:?}");
        let new: Vec<u8> = pal_entries(9).iter().flatten().copied().collect();
        let mut after = flat.clone();
        after[..n].copy_from_slice(&new[..n]);
        let out = run(&format!("dd\nddpal 0 7 {flag} 8bitentries\nddpalset 0 0 {n} 9\nddpalget 0 0 {n}\n"));
        let want = format!("pal {}{}", hex(&after[..n]), "cc".repeat(3 * n));
        assert!(out.iter().any(|l| l == &want), "{flag} set: {out:?}");
    }
}

/// stretched blits select source indices by the measured DDA for 8/16/32 bpp, by floor for
/// 24 bpp and mirrors, with the column/row growth offsets distinguished.
#[test]
fn stretch_indices_match_the_measured_dda() {
    let src_index = |bpp: u32, axis_x: bool, mirror: bool, x: i64, s: i64, d: i64| {
        if s == d {
            return x;
        }
        let floor = bpp == 24 || mirror;
        let e = if floor {
            0
        } else if s < d {
            if axis_x { (s - 1) / 2 } else { s / 2 }
        } else {
            s / d / 2 * d + d / 2
        };
        ((e + x * s) / d).min(s - 1)
    };
    let byte_hex = |v: i64| format!("{v:02x}");
    for s in 1..=9i64 {
        for d in 1..=20i64 {
            let init: String = (0..s).map(byte_hex).collect();
            let text = format!("dd\nddsurf 0 {s} 1 8\nddsurf 1 {d} 1 8\nddlock 0 all\nddpoke 0 0 0 {init}\nddunlock 0 none\nddblt 1 0 0 {d} 1 0 0 0 {s} 1\ndddump 1\n");
            let out = run(&text);
            let row = rows(&out, "dd 1")[0].clone();
            let got: Vec<i64> = (0..d as usize).map(|i| i64::from_str_radix(&row[2 * i..2 * i + 2], 16).unwrap()).collect();
            let want: Vec<i64> = (0..d).map(|x| src_index(8, true, false, x, s, d)).collect();
            assert_eq!(got, want, "8bpp x {s}->{d}");
        }
    }
    for s in 1..=9i64 {
        for d in 1..=20i64 {
            let pokes: String = (0..s).map(|y| format!("ddpoke 0 0 {y} {}\n", byte_hex(y))).collect();
            let text = format!("dd\nddsurf 0 1 {s} 8\nddsurf 1 1 {d} 8\nddlock 0 all\n{pokes}ddunlock 0 none\nddblt 1 0 0 1 {d} 0 0 0 1 {s}\ndddump 1\n");
            let out = run(&text);
            let got: Vec<i64> = rows(&out, "dd 1").iter().map(|r| i64::from_str_radix(r, 16).unwrap()).collect();
            let want: Vec<i64> = (0..d).map(|y| src_index(8, false, false, y, s, d)).collect();
            assert_eq!(got, want, "8bpp y {s}->{d}");
        }
    }
    for (bpp, mirror) in [(24, false), (8, true)] {
        for s in 1..=5i64 {
            for d in 1..=8i64 {
                if bpp == 8 {
                    let init: String = (0..s).map(byte_hex).collect();
                    let flags = if mirror { " mirrorlr" } else { "" };
                    let text = format!("dd\nddsurf 0 {s} 1 8\nddsurf 1 {d} 1 8\nddlock 0 all\nddpoke 0 0 0 {init}\nddunlock 0 none\nddblt 1 0 0 {d} 1 0 0 0 {s} 1{flags}\ndddump 1\n");
                    let out = run(&text);
                    let row = rows(&out, "dd 1")[0].clone();
                    let got: Vec<i64> = (0..d as usize).map(|i| i64::from_str_radix(&row[2 * i..2 * i + 2], 16).unwrap()).collect();
                    let want: Vec<i64> = (0..d).map(|x| src_index(bpp, true, mirror, if mirror { d - 1 - x } else { x }, s, d)).collect();
                    assert_eq!(got, want, "mirror {s}->{d}");
                } else {
                    let init: String = (0..s).flat_map(|v| [v as u8, 0, 0]).map(|v| format!("{v:02x}")).collect();
                    let text = format!("dd\nddsurf 0 {s} 1 24\nddsurf 1 {d} 1 24\nddlock 0 all\nddpoke 0 0 0 {init}\nddunlock 0 none\nddblt 1 0 0 {d} 1 0 0 0 {s} 1\ndddump 1\n");
                    let out = run(&text);
                    let row = rows(&out, "dd 1")[0].clone();
                    let got: Vec<i64> = (0..d as usize).map(|i| i64::from_str_radix(&row[6 * i..6 * i + 2], 16).unwrap()).collect();
                    let want: Vec<i64> = (0..d).map(|x| src_index(bpp, true, mirror, x, s, d)).collect();
                    assert_eq!(got, want, "24bpp {s}->{d}");
                }
            }
        }
    }
}

/// overlapping blits copy from a snapshot of the source; at 8 bpp the aligned backward-copy
/// quirk also writes dx mod 4 pixels left of the destination from linear memory, unless keyed
/// or mirrored, while overlapping stretches use floor source indices.
#[test]
fn overlapping_blits_snapshot_and_exercise_the_8bit_backward_quirk() {
    // 32 bpp: even though the rectangles overlap, every copied pixel is the pre-blit source.
    let init: String = (0..8u8).flat_map(|v| [v, 0, 0, 0]).map(|v| format!("{v:02x}")).collect();
    let out = run(&format!("dd\nddsurf 0 8 1 32\nddlock 0 all\nddpoke 0 0 0 {init}\nddunlock 0 none\nddblt 0 2 0 6 1 0 0 0 4 1\ndddump 0\n"));
    let row = rows(&out, "dd 0")[0].clone();
    let got: Vec<i64> = (0..8).map(|i| i64::from_str_radix(&row[8 * i..8 * i + 2], 16).unwrap()).collect();
    assert_eq!(got, [0, 1, 0, 1, 2, 3, 6, 7], "32bpp snapshot: {out:?}");

    // 8 bpp, source right edge x=8 on a dword, width 4, dx=2, dy=1: two extra pixels at x=4,5.
    let make = |op: &str| {
        let pokes: String = (0..3).map(|y| {
            let hex: String = (0..12u8).map(|x| format!("{:02x}", y * 16 + x)).collect();
            format!("ddpoke 0 0 {y} {hex}\n")
        }).collect();
        run(&format!("dd\nddsurf 0 12 3 8\nddlock 0 all\n{pokes}ddunlock 0 none\n{op}\ndddump 0\n"))
    };
    let bytes = |out: &[String]| -> Vec<Vec<i64>> {
        rows(out, "dd 0").iter().map(|r| (0..12).map(|i| i64::from_str_radix(&r[2 * i..2 * i + 2], 16).unwrap()).collect()).collect()
    };
    let mut want: Vec<Vec<i64>> = (0..3).map(|y| (0..12).map(|x| y * 16 + x).collect()).collect();
    let before = want.clone();
    for y in 0..2usize {
        for x in 0..4usize {
            want[y][x + 6] = before[y + 1][x + 4];
        }
    }
    for y in 0..2usize {
        for x in 4..6usize {
            want[y][x] = (y as i64 + 1) * 16 + x as i64 - 2;
        }
    }
    let blt = bytes(&make("ddblt 0 6 0 10 2 0 4 1 8 3"));
    assert_eq!(blt, want, "aligned backward Blt");
    let fast = bytes(&make("ddfast 0 6 0 0 4 1 8 3"));
    assert_eq!(fast, want, "aligned backward BltFast");

    // The same aligned copy with a source-key override still copies the rectangle but writes no extras.
    let keyed = bytes(&make("ddblt 0 6 0 10 2 0 4 1 8 3 keysrcov 255"));
    let mut no_extra: Vec<Vec<i64>> = (0..3).map(|y| (0..12).map(|x| y * 16 + x).collect()).collect();
    let before_keyed = no_extra.clone();
    for y in 0..2usize {
        for x in 0..4usize {
            no_extra[y][x + 6] = before_keyed[y + 1][x + 4];
        }
    }
    assert_eq!(keyed, no_extra, "keyed copy suppresses extras");

    // An unaligned right edge likewise writes no extras.
    let unaligned = bytes(&make("ddblt 0 5 0 9 2 0 3 1 7 3"));
    let mut snap: Vec<Vec<i64>> = (0..3).map(|y| (0..12).map(|x| y * 16 + x).collect()).collect();
    let before = snap.clone();
    for y in 0..2usize {
        for x in 0..4usize {
            snap[y][x + 5] = before[y + 1][x + 3];
        }
    }
    assert_eq!(unaligned, snap, "unaligned copy is a pure snapshot");

    // An overlapping 32 bpp stretch uses floor(x*s/d), not the ordinary non-overlapping DDA.
    let init: String = (0..10u8).flat_map(|v| [v, 0, 0, 0]).map(|v| format!("{v:02x}")).collect();
    let out = run(&format!("dd\nddsurf 0 10 1 32\nddlock 0 all\nddpoke 0 0 0 {init}\nddunlock 0 none\nddblt 0 2 0 8 1 0 0 0 4 1\ndddump 0\n"));
    let row = rows(&out, "dd 0")[0].clone();
    let got: Vec<i64> = (0..10).map(|i| i64::from_str_radix(&row[8 * i..8 * i + 2], 16).unwrap()).collect();
    let mut want: Vec<i64> = (0..10).collect();
    for x in 0..6i64 {
        want[(2 + x) as usize] = x * 4 / 6;
    }
    assert_eq!(got, want, "overlapping stretch floor: {out:?}");
}

/// An 8 bpp backward Blt writes extra pixels left of its destination, each read from a byte
/// address in the source's memory: before the surface the bytes are the heap's — unknown to
/// the model, never a frozen value — in a row's padding they are the lock-written or fresh
/// zero bytes, and inside a row the pixel. The lattice shifts the blit over every extra count
/// 1..3: the unknown positions print ?? exactly where the address is negative, the padding
/// read is the poked byte, the copy carries the unknown bytes along unchanged, and a keyed
/// Blt reading one is unmodeled rather than a comparison against any value.
#[test]
fn backward_blit_unknown_positions_are_distinguished_from_known_bytes() {
    model::set_arch(32);
    for dx in 1i64..=3 {
        let n = dx % 4;
        let text = format!(
            "dd\nddsurf 0 15 3 8\nddcolor 0 all 0x22\nddcolor 0 0 0 15 1 0x11\nddlock 0 all\nddpoke 0 15 0 aa\nddunlock 0 none\nddblt 0 {dx} 0 {} 2 0 0 0 4 2\ndddump 0\n",
            dx + 4
        );
        let out = run(&text);
        let got = rows(&out, "dd 0");
        assert_eq!(got.len(), 3, "{got:?}");
        for (y, row) in got.iter().enumerate() {
            assert_eq!(row.len(), 30, "row {y}: {row}");
            for x in 0..15i64 {
                let at = (x * 2) as usize;
                let byte = &row[at..at + 2];
                let extra = (dx - n..dx).contains(&x) && y < 2;
                let want = if !extra {
                    if y == 0 { "11" } else { "22" }
                } else if y == 0 {
                    "??"
                } else {
                    match dx - x {
                        1 => "aa",
                        _ => "11",
                    }
                };
                assert_eq!(byte, want, "dx {dx} at ({x}, {y}): {got:?}");
            }
        }
        // a copy carries the unknown bytes along: surface 1 shows ?? at the same positions
        let text = format!(
            "dd\nddsurf 0 15 3 8\nddsurf 1 15 3 8\nddcolor 0 all 0x22\nddcolor 0 0 0 15 1 0x11\nddblt 0 {dx} 0 {} 2 0 0 0 4 2\nddblt 1 0 0 15 3 0 0 0 15 3\ndddump 1\n",
            dx + 4
        );
        let out = run(&text);
        let got1 = rows(&out, "dd 1");
        for x in dx - n..dx {
            let at = (x * 2) as usize;
            assert_eq!(&got1[0][at..at + 2], "??", "carried dx {dx} x {x}: {got1:?}");
            assert_ne!(&got1[1][at..at + 2], "??", "row 1 stays known: {got1:?}");
        }
        // a keyed Blt reading an unknown byte is unmodeled — never a comparison with a value
        let text = format!(
            "dd\nddsurf 0 15 3 8\nddsurf 1 15 3 8\nddkey 0 src 0x11\nddblt 0 {dx} 0 {} 2 0 0 0 4 2\nddblt 1 0 0 15 3 0 0 0 15 3 keysrc\n",
            dx + 4
        );
        assert!(try_run(&text).is_err(), "keyed read of the unknown byte, dx {dx}");
    }
    // a poke past the last row is memory outside the surface: unmodeled, not a written value
    assert!(try_run("dd\nddsurf 0 15 3 8\nddlock 0 all\nddpoke 0 0 3 aa\n").is_err(), "past the last row");
    // inside the pitch the same poke is the row's padding — the locked write reads back
    let out = run("dd\nddsurf 0 15 3 8\nddlock 0 all\nddpoke 0 15 2 aa\nddunlock 0 none\nddlock 0 all\nddpoke 0 15 2 00\nddunlock 0 none\ndddump 0\n");
    assert!(rows(&out, "dd 0").iter().all(|r| *r == "00".repeat(15)), "{out:?}");
    model::set_arch(32);
}

/// Native matched-pixel evidence, independently recorded by both Windows architectures.
/// The setup descriptors are diagnostic; this law checks the statuses and pixel bytes.
#[test]
fn fast_keys_and_clipper_check_result_and_pixels() {
    let input = include_str!("../golden/probes/ddfast-native/cases.txt");
    let cases = kikizake::case::checked_cases(input).unwrap();
    let previous_arch = model::arch();
    for (arch, output) in [
        (32, include_str!("../golden/probes/ddfast-native/x86.stdout.txt")),
        (64, include_str!("../golden/probes/ddfast-native/x64.stdout.txt")),
    ] {
        model::set_arch(arch);
        let windows = parse_output(output);
        let ours = parse_output(&model::run("ddfastprobe", &cases));
        assert!(windows.done && ours.done && !windows.after_done && !ours.after_done);
        assert_eq!(windows.head, ours.head);
        assert_eq!(windows.cases.len(), 162);
        let pixels_and_calls = |lines: &[String]| lines.iter()
            .filter(|s| !s.starts_with("desc ")).cloned().collect::<Vec<_>>();
        for ((name, native), (other, actual)) in zip_eq(&windows.cases, &ours.cases) {
            assert_eq!(name, other);
            if name.starts_with("setup-") {
                assert_eq!(native.iter().filter(|s| s.starts_with("desc ")).count(), 2, "{arch} {name}");
                assert_eq!(pixels_and_calls(native), pixels_and_calls(actual), "{arch} {name}");
            } else {
                assert_eq!(native, actual, "{arch} {name}");
            }
        }
    }
    model::set_arch(previous_arch);
}
