//! Direct3D 9 vertex input and clipping, with discrete oracles independent
//! of the model's field decoding, stride division and polygon clipper.

use kikizake::case::checked_cases;
use kikizake::model::d3d9draw::{ATTRS, clip_depth, clip_xyz, decl_ok, rhw_attrs, rhw_value, vertex_words, xyz_vertex};
use kikizake::{model::run_case, spec};

/// All types 0..17, usages 0..13 and indices 0..16, including the
/// first invalid value in each field. Check the declaration observed by
/// GetVertexDeclaration after every attempt, including failed replacements.
#[test]
fn vertex_declarations_reject_invalid_elements_without_replacing_state() {
    let mut text = String::from("case declarations\ndevice swvp\n");
    let mut expected = vec![String::from("device ok")];
    let mut active = 0;
    for ty in 0..=17 {
        for usage in 0..=13 {
            for index in 0..=16 {
                let desc = u32::from_le_bytes([ty, 0, usage, index]);
                text.push_str(&format!("d9decl 0 {desc:#x}\nd9getdecl\n"));
                let valid = match usage {
                    8 => (ty, index) == (0, 0), // TESSFACTOR is a scalar
                    13 => false,
                    _ => ty != 17 && index != 16,
                };
                if valid {
                    active = desc;
                } else {
                    expected.push(String::from("decl hr 80004005"));
                }
                expected.push(format!("getdecl 1 00000000 {active:08x}"));
            }
        }
    }
    text.push_str("end\n");
    let cases = checked_cases(&text).unwrap();
    spec::take();
    let out = run_case(&cases[0]).unwrap();
    assert!(spec::take().contains("D3D9.DECL.CREATE"));
    assert_eq!(out.len(), expected.len());
    for (i, actual) in out.iter().enumerate() {
        assert_eq!(actual, &expected[i], "reply {i}");
    }

    // Cover every remaining single-byte invalid field and every byte
    // offset in the 16-bit field on an otherwise valid declaration.
    for byte in 0..=255u32 {
        assert_eq!(decl_ok(&[(0, byte)]).unwrap(), byte < 17);
        assert_eq!(decl_ok(&[(0, byte << 8)]).unwrap(), byte == 0);
        assert_eq!(decl_ok(&[(0, byte << 16)]).unwrap(), byte < 13);
        assert_eq!(decl_ok(&[(0, byte << 24)]).unwrap(), byte < 16);
    }
    for offset in 0..=65535u32 {
        assert_eq!(decl_ok(&[(offset << 16, 2)]).unwrap(), offset & 3 == 0);
    }

    // Every three-element sequence over four stream numbers and indices
    // 0 and 1 of POSITION, POSITIONT and TEXCOORD.
    let semantics = [0, 9, 5, 256, 265, 261];
    for code in 0..24usize.pow(3) {
        let digits = [1, 24, 576].map(|place| code / place % 24);
        let streams = digits.map(|d| (d / 6) as u32);
        let ids = digits.map(|d| semantics[d % 6]);
        let [a, b, c] = ids;
        let [x, y, z] = streams;
        let unique = a != b && a != c && b != c;
        let contiguous = x != z || x == y;
        let position = !ids.contains(&9) || (!ids.contains(&0) && x == y && y == z);
        let elements = [0, 1, 2].map(|i| (streams[i] + ((i as u32 * 12) << 16), ids[i] << 16 | 2));
        assert_eq!(decl_ok(&elements).unwrap(), unique && contiguous && position, "{elements:?}");
    }
}

/// The runner accepts 80 tokens including d9draw, primitive and count.
/// Exhaust every payload length and vertex count 0..77 and every supported
/// FVF size from XYZ alone (3) to XYZRHW, normal, PSIZE, both colors and
/// eight four-word sets (42). Include malformed and undersized requests.
#[test]
fn vertex_payloads_ignore_every_padding_word() {
    let payload: Vec<u32> = (0..77).collect();
    spec::take();
    for count in 0..=77 {
        for len in 0..=77 {
            for size in 3..=42 {
                let stride = (size..=len).find(|s| count != 0 && count * s == len);
                let actual = vertex_words(&payload[..len], count, size);
                let Some(stride) = stride else {
                    assert!(actual.is_none(), "{len} words for {count} vertices of size {size}");
                    continue;
                };
                let rows = actual.unwrap();
                assert_eq!(rows.len(), count);
                for (i, row) in rows.iter().enumerate() {
                    assert_eq!(row.len(), size);
                    for (lane, &word) in row.iter().enumerate() {
                        assert_eq!(word as usize, i * stride + lane);
                    }
                }
            }
        }
    }
    assert!(spec::take().contains("D3D9.DRAW.STRIDE"));
}

/// For every triple of RHW in {1/4, 1/2, 1, 2, 4}, all 15 quarter-grid
/// barycentric weights and 16 attribute patterns, the
/// quotient is an exact integer ratio before its final f32 rounding.
/// Check all 19 slots, including affine depth and reciprocal W itself.
#[test]
fn perspective_interpolation_matches_integer_barycentric_ratios() {
    spec::take();
    for code in 0..125usize {
        let w = [1, 5, 25].map(|place| 1 << (code / place % 5));
        for seed in 0..16 {
            // Integer sixteenths, with a distinct pattern on each vertex.
            let raw = [0, 1, 2].map(|v| {
                std::array::from_fn::<_, ATTRS, _>(|k| match k {
                    0 => (seed + 3 * v) % 16,
                    11 => w[v] * 4,
                    _ => (seed + k * (v + 1) + 5 * v) % 32,
                })
            });
            let weighted = raw.map(|values| rhw_attrs(values.map(|x| x as f32 / 16.0)));
            for a in 0..=4 {
                for b in 0..=4 - a {
                    let coeff = [a, b, 4 - a - b];
                    let sums = std::array::from_fn(|k| (0..3).map(|v| weighted[v][k] * coeff[v] as f32 / 4.0).sum());
                    let got = rhw_value(sums);
                    for k in 0..ATTRS {
                        let masses = [0, 1, 2].map(|v| coeff[v] * if k == 0 || k == 11 { 1 } else { w[v] });
                        let numerator = (0..3).map(|v| masses[v] * raw[v][k]).sum::<usize>();
                        let denominator = 16 * masses.iter().sum::<usize>();
                        let expected = (numerator as f64 / denominator as f64) as f32;
                        assert_eq!(got[k], f64::from(expected), "{w:?} {coeff:?} {seed} slot {k}");
                    }
                }
            }
        }
    }
    assert!(spec::take().contains("D3D9.DRAW.RHW"));
}

type Point = (i32, i32);

fn turn((x, y): Point, (u, v): Point, (s, t): Point) -> i32 {
    (u - x) * (t - y) - (v - y) * (s - x)
}

/// In half-NDC units the clip square is [-2,2]^2. Triangle coordinates
/// are -4, 0 or 4, so every side intersection is integral in these units.
/// Enumerate the vertices of the intersection by testing all 25 lattice
/// points for containment and two supporting edges. No clipping steps.
fn intersection(triangle: [Point; 3], winding: i32) -> Vec<Point> {
    let mut result = Vec::new();
    for x in -2_i32..=2 {
        for y in -2_i32..=2 {
            let sides = [0, 1, 2].map(|i| winding * turn(triangle[i], triangle[(i + 1) % 3], (x, y)));
            let edges = sides.iter().filter(|&&v| v == 0).count() + usize::from(x.abs() == 2) + usize::from(y.abs() == 2);
            if edges >= 2 && sides.iter().all(|&v| v >= 0) {
                result.push((x, y));
            }
        }
    }
    result
}

/// Every nondegenerate ordered triangle on the 3x3 grid, with W=1,2,4
/// and all pairs of viewport dimensions 2,4,8. The input transform undoes
/// the half-pixel viewport shift. Affine attributes must stay on their
/// planes through successive cuts, including cuts that add new corners.
#[test]
fn xyz_clip_vertices_are_exactly_the_supported_corners() {
    let point = |d: i32| (4 * (d % 3 - 1), 4 * (d / 3 - 1));
    let attrs = |(x, y): Point| {
        std::array::from_fn::<_, ATTRS, _>(|k| {
            let i = k as i32;
            (i * x + (i + 1) * y + 5 * i) as f32
        })
    };
    spec::take();
    for code in 0..729 {
        let t = [1, 9, 81].map(|p| point(code / p % 9));
        let winding = turn(t[0], t[1], t[2]).signum();
        if winding == 0 {
            continue;
        }
        let expected = intersection(t, winding);
        for w in [1.0, 2.0, 4.0] {
            for width in [2, 4, 8] {
                for height in [2, 4, 8] {
                    let (vw, vh) = (width as f32, height as f32);
                    let clip =
                        |(x, y): Point| [w * (x as f32 / 2.0 - 1.0 / vw), w * (y as f32 / 2.0 + 1.0 / vh), w / 4.0, w];
                    let input = t.map(|p| (clip(p), attrs(p)));
                    let polygon = clip_xyz(&input, width, height).unwrap();
                    let mut actual = Vec::new();
                    for (q, values) in polygon {
                        let (x, y, rhw, pos) = xyz_vertex(q, (3, 1, width, height));
                        let u = (2.0 * q[0] / w).round() as i32;
                        let v = (2.0 * q[1] / w).round() as i32;
                        let p = (u, v);
                        let expected_x = 2.5 + (2 + u) as f32 * vw / 4.0;
                        let expected_y = 0.5 + (2 - v) as f32 * vh / 4.0;
                        assert_eq!((x, y, rhw, pos), (expected_x, expected_y, 1.0 / w, clip(p)), "triangle {t:?}");
                        assert_eq!(values, attrs(p), "triangle {t:?} vertex {p:?}");
                        actual.push(p);
                    }
                    // Several planes can emit the same point at a corner.
                    actual.dedup();
                    if actual.len() > 1 && actual.first() == actual.last() {
                        actual.pop();
                    }
                    for i in 0..actual.len() {
                        let next = |k| actual[(i + k) % actual.len()];
                        assert_eq!(
                            turn(next(0), next(1), next(2)).signum(),
                            if actual.len() < 3 { 0 } else { winding }
                        );
                    }
                    actual.sort();
                    assert_eq!(actual, expected, "triangle {t:?} W={w} viewport {width}x{height}");
                }
            }
        }
    }
    assert!(spec::take().contains("D3D9.DRAW.XYZ.CLIP"));
}

/// Every triangle whose vertices take any of the depths behind the near plane, on it and past
/// the far plane, with W=1,2,4. The oracle walks the edges of the given triangle and keeps the
/// part of each between the planes; every place it meets is a halving, exact in f32.
#[test]
fn depth_clip_keeps_the_part_of_every_edge_between_the_planes() {
    let at = |k: usize, depth: i32| [[0, 16, 0][k], [0, 0, 16][k], depth];
    // bytes a color may hold where the attributes are read back, integers elsewhere
    let attrs = |[x, y, z]: [i32; 3]| {
        std::array::from_fn::<_, ATTRS, _>(|k| {
            let i = k as i32;
            let whole = 128 + (i % 3) * x + (i % 5) * y + 2 * z;
            if (1..9).contains(&k) { whole as f32 / 255.0 } else { whole as f32 }
        })
    };
    let mut cases = 0;
    spec::take();
    for code in 0..27 {
        let depths = [1, 3, 9].map(|p| [-8, 0, 8][code / p % 3]);
        let corners: [[i32; 3]; 3] = std::array::from_fn(|k| at(k, depths[k]));
        let mut expected: Vec<[i32; 3]> = Vec::new();
        for k in 0..3 {
            let (a, b) = (corners[k], corners[(k + 1) % 3]);
            // sixteenths of the edge that lie between depth 0 and 4, both ends of the run
            let inside: Vec<[i32; 3]> = (0..=16)
                .map(|t| std::array::from_fn(|n| a[n] * 16 + (b[n] - a[n]) * t))
                .filter(|p: &[i32; 3]| (0..=64).contains(&p[2]))
                .map(|p| p.map(|x| x / 16))
                .collect();
            for p in inside.first().into_iter().chain(inside.last()) {
                if expected.last() != Some(p) {
                    expected.push(*p);
                }
            }
        }
        if expected.len() > 1 && expected.first() == expected.last() {
            expected.pop();
        }
        for w in [1.0f32, 2.0, 4.0] {
            let place = |[x, y, z]: [i32; 3]| [x as f32 * w, y as f32 * w, z as f32 * w / 4.0, w];
            let input = corners.map(|p| (place(p), attrs(p)));
            let Some(polygon) = clip_depth(&input) else {
                assert!(depths.iter().all(|z| *z == 0), "depths {depths:?}: not clipped");
                continue;
            };
            assert!(depths.iter().any(|z| *z != 0), "depths {depths:?}: clipped");
            let mut actual: Vec<[i32; 3]> = Vec::new();
            for (q, values) in polygon {
                let p = [q[0] / w, q[1] / w, q[2] / w * 4.0].map(|x| x as i32);
                assert_eq!((q, values), (place(p), attrs(p)), "depths {depths:?} vertex {p:?}");
                if actual.last() != Some(&p) {
                    actual.push(p);
                }
            }
            if actual.len() > 1 && actual.first() == actual.last() {
                actual.pop();
            }
            let turned = |k: usize| actual.iter().cycle().skip(k).take(actual.len()).eq(expected.iter());
            assert!(actual.len() == expected.len() && (actual.is_empty() || (0..actual.len()).any(turned)), "depths {depths:?} W={w}: {actual:?} {expected:?}");
            cases += 1;
        }
    }
    assert_eq!(cases, 26 * 3);
    assert!(spec::take().contains("D3D9.DRAW.XYZ.DEPTH"));
}
