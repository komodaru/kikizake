//! Direct3D 10/11 primitive assembly, system values and target addressing.
use kikizake::model::{
    d3draster::{LayoutVerdict, layout_verdict},
    d3drules::{self as rules, Prim, TargetRows, Topo, Verdict},
};

mod pairs;
mod d3draster_grid;
use d3draster_grid::operation;

const TOPOLOGIES: [(u32, Topo, usize, usize); 9] = [
    (1, Topo::Points, 1, 1),
    (2, Topo::Lines, 2, 2),
    (3, Topo::LineStrip, 2, 1),
    (4, Topo::Tris, 3, 3),
    (5, Topo::TriStrip, 3, 1),
    (10, Topo::LinesAdj, 4, 4),
    (11, Topo::LineStripAdj, 4, 1),
    (12, Topo::TrisAdj, 6, 6),
    (13, Topo::TriStripAdj, 6, 2),
];

/// Every low byte of topology and every combination of prerequisites.
/// Classify otherwise invalid draws by which prerequisite is absent.
#[test]
fn topology_and_draw_prerequisites() {
    for code in (0..256).chain([u32::MAX]) {
        let ready = match code {
            6 => Verdict::Nothing,
            33..=64 => Verdict::Crash,
            _ => TOPOLOGIES.iter().find(|t| t.0 == code).map_or(Verdict::Removed, |t| Verdict::Draw(t.1)),
        };
        for bits in 0..8 {
            let want = match bits {
                7 => ready,
                3 => Verdict::NoViewport,
                _ => Verdict::Incomplete,
            };
            assert_eq!(rules::draw_verdict(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, code), want);
        }
    }
}

/// Every usable-element mask up to eight input elements. The model
/// assumes exactly the programs emitted by the generator. This tests
/// that binding rule without assuming other bytecode is understood.
#[test]
fn generated_vertex_layouts() {
    for len in 0..=8 {
        for mask in 0..1 << len {
            let flags: Vec<_> = (0..len).map(|i| mask & (1 << i) != 0).collect();
            for (program, min) in [("vs", 2), ("vsid", 1)] {
                let accepted = len >= min && mask + 1 == 1 << len;
                assert_eq!(
                    layout_verdict(program, &flags),
                    Some(if accepted { LayoutVerdict::Made } else { LayoutVerdict::Unfed })
                );
            }
        }
    }
}

/// Enumerate contiguous windows instead of computing the vertex
/// indices algebraically. The first vertex leads even after winding
/// alternates on an odd strip triangle.
#[test]
fn primitive_windows_and_leading_colors() {
    let flat = operation("d3d11.flatcolor");
    let leading = operation("d3d11.leadingvertex");
    let indices: Vec<u32> = (0..128).collect();
    for (code, top, width, step) in TOPOLOGIES {
        for n in 0..=indices.len() {
            let mut count = 0;
            for (i, window) in indices[..n].windows(width).step_by(step).enumerate() {
                let want = match top {
                    Topo::Points => Prim::Point(window[0]),
                    Topo::Lines | Topo::LineStrip => Prim::Line(window[0], window[1]),
                    Topo::LinesAdj | Topo::LineStripAdj => Prim::Line(window[1], window[2]),
                    Topo::Tris | Topo::TriStrip | Topo::TrisAdj | Topo::TriStripAdj => {
                        let stride = width / 3;
                        let mut v = [window[0], window[stride], window[2 * stride]];
                        if width > step && i % 2 == 1 {
                            v.swap(0, 1);
                        }
                        Prim::Tri(v, window[0])
                    }
                };
                assert_eq!(rules::primitive(top, i as u32), Some(want));
                let lead = match want {
                    Prim::Point(p) | Prim::Line(p, _) | Prim::Tri(_, p) => i64::from(p),
                };
                assert_eq!(leading(&[i64::from(code), i as i64]), Some(vec![lead]));
                let color = [lead, 0x80000000, 0x7fc00000 + lead, 0x3f800000];
                assert_eq!(flat(&color), Some(color.to_vec()));
                count += 1;
            }
            assert_eq!(rules::prim_count(top, n as u32, n as u64), count);
        }
    }
}

/// Test all lengths through 32 words, every aligned stride up to 48
/// bytes, eight words per vertex, and indices through the first absent
/// vertex. A short final record still returns each word it contains.
#[test]
fn vertex_words_past_the_end() {
    for length in 0..=32 {
        let v: Vec<u32> = (1..=length).collect();
        for stride in 0..=12 {
            for i in 0..=33 {
                for k in 0..8 {
                    let index = i * stride + k;
                    let expected = if index < length { index + 1 } else { 0 };
                    assert_eq!(rules::vertex_word(&v, i, 4 * stride, k), expected);
                }
            }
        }
    }
}

fn bits(n: i64) -> i64 {
    i64::from((n as f32).to_bits())
}

/// All instance/primitive indices in 0..32, including empty draws.
/// Instance count zero encodes Draw instead of DrawInstanced in this command.
/// Compare emitted system colors of every 16-bit vertex or primitive
/// number, plus the integer-to-binary32 precision boundary.
#[test]
fn instances_and_system_colors() {
    let ids = operation("d3d11.drawids");
    for instances in 0..=32 {
        for prims in 0..=32 {
            for i in 0..=instances.max(1) {
                for p in 0..=prims {
                    let want = if i == instances.max(1) || p == prims { vec![-1] } else { vec![i, p] };
                    assert_eq!(ids(&[instances, prims, i, p]), Some(want));
                }
            }
        }
    }
    let vs = operation("d3d11.vertexid");
    let ps = operation("d3d11.primitiveid");
    for index in (0..=65535).chain(16777210..=16777222).chain([4294967295]) {
        for instance in [0, 1, 255, 65535, 16777217] {
            assert_eq!(vs(&[index, instance]), Some(vec![bits(index), bits(instance), 0, bits(1)]));
        }
        for front in 0..=1 {
            assert_eq!(ps(&[index, front]), Some(vec![bits(index), bits(front), 0, bits(1)]));
        }
    }
}

/// All widths and heights 1..16, depths 1..8 and first element/slice
/// selections through eight. Buffer views address a row at an offset,
/// while a 3D view selects just its first depth plane.
#[test]
fn target_row_and_slice_selection() {
    for width in 1..=16 {
        for height in 1..=16 {
            for depth in 1..=8 {
                for i in 0..=8 {
                    let query = |dim, view| rules::target_rows(dim, view, (width, height, depth), (i, i));
                    let row = TargetRows { width, height: 1, first: 0, slice: 0 };
                    for view in [2, 3] {
                        assert_eq!(query(1, view), Some(row));
                    }
                    assert_eq!(query(4, 1), Some(TargetRows { first: i, ..row }));
                    assert_eq!(query(3, 8), (i < depth).then_some(TargetRows { height, slice: i, ..row }));
                    assert_eq!(query(2, 4), Some(TargetRows { height, ..row }));
                }
            }
        }
    }
}

/// All channel masks, all old and new nibbles per channel and three
/// channel layouts, including fields that straddle a byte boundary.
#[test]
fn packed_color_write_masks() {
    for layout in
        [[(8, 0), (8, 1), (8, 2), (8, 3)], [(8, 2), (8, 1), (8, 0), (8, 3)], [(10, 0), (10, 1), (10, 2), (2, 3)]]
    {
        for mask in 0..=255 {
            for old in 0..=15_u32 {
                for new in 0..=15_u32 {
                    let expand = |value: u32| value * 0x11111111;
                    let (a, b) = (expand(old), expand(new));
                    let mut expected = 0_u32;
                    for i in 0..32 {
                        let channel = if layout[0].0 == 10 {
                            i / 10
                        } else if layout[0].1 == 2 {
                            [2, 1, 0, 3][i / 8]
                        } else {
                            i / 8
                        };
                        let source = if mask & (1 << channel) == 0 { a } else { b };
                        expected |= source & (1 << i);
                    }
                    assert_eq!(rules::merge(&layout, &a.to_le_bytes(), &b.to_le_bytes(), mask), expected.to_le_bytes());
                }
            }
        }
    }
}

/// WARP x86/x64, using all four SRC1 factors on the same full-target draw.
/// The shader only emits source zero. Both inverse factors keep its RGB.
#[test]
fn secondary_factors_on_a_single_output_shader() {
    for suite in ["d3d10draw", "d3d11draw"] {
        let text = kikizake::generators::suite(suite).unwrap();
        let mut case = kikizake::case::parse_cases(&text).into_iter()
            .find(|c| c.name == "probe-blend-src1").unwrap();
        for (code, rgba) in [(16, "000000ff"), (17, "0b05c8ff"), (18, "000000ff"), (19, "0b05c8ff")] {
            let blend = case.ops.iter_mut().find(|op| op.tok[0] == "blend1").unwrap();
            blend.tok[2] = code.to_string();
            let actual = kikizake::model::run_case(&case).unwrap();
            let rows = actual.last_chunk::<16>().expect("16 rows of RGBA");
            assert_eq!(rows, &std::array::from_fn::<_, 16, _>(|_| rgba.repeat(16)), "{suite}, factor {code}");
        }
    }
}

/// Local x86 WARP 10.0.26100.10068, Windows build 26300 (CP932), #660.
/// Both APIs gave these masks in 30 runs. Rows 5..=11, bit x in each row.
/// A moves by quarters of a 1/256 pixel. At the tie it joins the upper
/// neighbour for k = -1 and the lower for k = 0. All vertices are inside.
#[test]
fn warp_snap_ties_on_both_axes() {
    let samples: [(bool, f32, [u16; 7], [u16; 7]); 4] = [
        (false, -1.0, [0x100, 0x300, 0x700, 0xf00, 0xe00, 0x600, 0x200], [0, 0x200, 0x600, 0xe00, 0xe00, 0x600, 0x200]),
        (false,  0.0, [0x100, 0x300, 0x700, 0xf00, 0x700, 0x300, 0x100], [0x200, 0x600, 0xe00, 0xe00, 0x600, 0x200, 0]),
        (true, -1.0, [0, 0, 0, 0x0e0, 0xfc0, 0x780, 0x300], [0, 0, 0, 0, 0xfe0, 0x7c0, 0x380]),
        (true,  0.0, [0, 0, 0, 0xff0, 0x7e0, 0x3c0, 0x180], [0, 0, 0, 0, 0x7e0, 0x3c0, 0x180]),
    ];
    for suite in ["d3d10draw", "d3d11draw"] {
        let text = kikizake::generators::suite(suite).unwrap();
        let mut case = kikizake::case::parse_cases(&text).into_iter()
            .find(|c| c.name.starts_with("tri-") && c.ops.iter().filter(|op| op.tok[0] == "vtx").count() == 3)
            .expect("one triangle on a 16x16 RGBA8 target");
        for (swap, k, lower, upper) in samples {
            for (q, mask) in [(1.0, lower), (2.0, if k < 0.0 { upper } else { lower }), (3.0, upper)] {
                let a = 8.5 + (4.0 * k + q) / 1024.0;
                let b = 8.5 - k / 256.0;
                let points = [(a, 4.5), (b, 12.5), (12.5, 8.5)];
                for (op, (x, y)) in pairs::zip_eq(case.ops.iter_mut().filter(|op| op.tok[0] == "vtx"), points) {
                    let (x, y) = if swap { (y, x) } else { (x, y) };
                    op.tok[1] = format!("{:#x}", (x / 8.0 - 1.0).to_bits());
                    op.tok[2] = format!("{:#x}", (1.0 - y / 8.0).to_bits());
                    op.tok[5..9].fill("0x3f800000".to_owned());
                }
                let actual = kikizake::model::run_case(&case).unwrap();
                let mut rows = [0u16; 16];
                rows[5..12].copy_from_slice(&mask);
                for (y, (line, bits)) in pairs::zip_eq(actual.last_chunk::<16>().unwrap(), rows).enumerate() {
                    let expected: String = (0..16).map(|x| if bits & (1 << x) == 0 { "00000000" } else { "ffffffff" }).collect();
                    assert_eq!(line, &expected, "{suite} swap={swap} k={k} q={q} row={y}");
                }
            }
        }
    }
}
