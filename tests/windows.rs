//! The models against Windows' recorded answers, and the case files against their generators.
//!
//! Windows' answers: golden/<suite>-<arch>/stdout.txt, recorded by the windows workflow
//! (KIKIZAKE_GOLDEN=<dir> reads them from elsewhere), and golden/probes/: answers of masu's winref
//! probes (github.com/a-kaibu/masu, tests/winref) that check the models independently. The architecture declarations in each case file select the required recordings.
mod pairs;
mod case_reach;
use std::path::PathBuf;
use kikizake::{case, compare, generators, model};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn d3d8_target_report_preserves_hex_bytes_and_rows() {
    // A8R8G8B8 stores B, G, R, A in byte order. Distinct rectangles
    // identify both the row ordering and each byte's two lowercase hex digits.
    let input = "case hex-row\n\
        device8 swvp\n\
        d9target 2 2 21\n\
        d9clear 1 0xff800a00 0 0\n\
        d9clear 1 0x0080ff0a 0 0 1 0 2 1\n\
        d9clear 1 0x7f10ab01 0 0 0 1 1 2\n\
        d9clear 1 0x12345678 0 0 1 1 2 2\n\
        d9rt\n\
        end\n";
    let cases = case::checked_cases(input).unwrap();
    let report = model::ModelContext::recorded(32, "").evaluate(|| model::run("hex-row", &cases));
    assert_eq!(report, "kikizake hex-row\ncase hex-row\ndevice8 ok\npx rt 2 2 32\n000a80ff0aff8000\n01ab107f78563412\ndone\n");
}

#[test]
fn d3d8_textured_blend_uses_each_surfaces_pixel_width() {
    // A two-byte L8 texture has one-byte texels, while the A8R8G8B8 target
    // has four-byte pixels. Sample texel 1 (luminance 1), add to pixel 0
    // with ONE/ONE blending, and leave pixel 1 at the clear color.
    let input = "case texture-blend\n\
        device8 swvp\n\
        d9target 2 1 21\n\
        d9clear 1 0x10203040 0 0\n\
        d9tex 0 2 1 50\n\
        d9texfill 0 ramp\n\
        d9settex 0 0\n\
        tss set 0 1 2\n\
        tss set 0 2 2\n\
        tss set 0 4 2\n\
        tss set 0 5 2\n\
        tss set 0 13 1\n\
        tss set 0 14 1\n\
        tss set 0 16 1\n\
        tss set 0 17 1\n\
        tss set 1 1 1\n\
        rs set 7 0\n\
        rs set 27 1\n\
        rs set 19 2\n\
        rs set 20 2\n\
        rs set 171 1\n\
        d9fvf 0x144\n\
        d9draw 1 1 0x0 0x0 0x0 0x3f800000 0xffffffff 0x3f400000 0x3f000000\n\
        d9rt\n\
        end\n";
    let cases = case::checked_cases(input).unwrap();
    let report = model::ModelContext::recorded(32, "").evaluate(|| model::run("texture-blend", &cases));
    assert_eq!(report, "kikizake texture-blend\ncase texture-blend\ndevice8 ok\npx rt 2 1 32\n413121ff40302010\ndone\n");
}

#[test]
fn d3d89_byte_blend_preserves_raw_target_and_mask() {
    // A8R8G8B8 stores the destination as BGRA (80,20,50,40).
    // Source ARGB is (80,a0,c0,10); SRCALPHA=128, DESTALPHA=64.
    // ADD with fixed-point factors gives RGBA (100,104,40,80).
    // Mask 5 writes R/B only; a third pixel remains untouched.
    // X8 has an implicit alpha of 255 and exact blend rounding:
    // RGBA=(160,128,136,255), with the unused X bits zero on draws.
    for (device, arch, status) in [
        ("device8 swvp", 32, "device8 ok"),
        ("device swvp", 32, "device ok"),
        ("device swvp", 64, "device ok"),
    ] {
        for (fmt, expected) in [
            (21, "286864502820644080205040"),
            (22, "8880a0008820a00080205040"),
        ] {
            let input = |src, dst| format!("case byte-blend\n{device}\n\
                d9target 3 1 {fmt}\n\
                d9clear 1 0x40502080 0 0\n\
                tss set 0 1 1\nrs set 7 0\nrs set 27 1\n\
                rs set 19 {src}\nrs set 20 {dst}\nrs set 171 1\n\
                d9fvf 0x44\nrs set 168 15\n\
                d9draw 1 1 0 0 0 0x3f800000 0x80a0c010\n\
                rs set 168 5\n\
                d9draw 1 1 0x3f800000 0 0 0x3f800000 0x80a0c010\n\
                d9rt\nend\n");
            let cases = case::checked_cases(&input(5, 7)).unwrap();
            let report = model::ModelContext::recorded(arch, "").evaluate(|| model::run("byte-blend", &cases));
            assert_eq!(report, format!("kikizake byte-blend\ncase byte-blend\n{status}\npx rt 3 1 32\n{expected}\ndone\n"),
                "{device} x{arch} format {fmt}");
            // Enum value 16 is outside D3DBLEND's valid factor range.
            // Both source and destination cases assert Fail::Bad, including X8.
            for (src, dst) in [(16, 7), (5, 16)] {
                let cases = case::checked_cases(&input(src, dst)).unwrap();
                model::ModelContext::recorded(arch, "").evaluate(|| {
                    assert!(matches!(model::run_case(cases.first().unwrap()), Err(model::Fail::Bad)),
                        "{device} x{arch} format {fmt} factors {src}/{dst}");
                    assert_eq!(model::run("byte-blend", &cases), "kikizake byte-blend\ncase byte-blend\ninvalid case\ndone\n");
                });
            }
        }
    }
}

#[test]
fn d3d9_byte_blend_keeps_separate_alpha_factors() {
    // Color uses the source and destination alpha independently; the
    // separate alpha channel uses ONE/ZERO, so its exact byte is 128.
    let input = "case separate-alpha\n\
        device swvp\nd9target 1 1 21\nd9clear 1 0x40502080 0 0\n\
        tss set 0 1 1\nrs set 7 0\nrs set 27 1\n\
        rs set 19 5\nrs set 20 7\nrs set 171 1\nrs set 168 15\n\
        rs set 206 1\nrs set 207 2\nrs set 208 1\nrs set 209 1\n\
        d9fvf 0x44\nd9draw 1 1 0 0 0 0x3f800000 0x80a0c010\n\
        d9rt\nend\n";
    let cases = case::checked_cases(input).unwrap();
    for arch in [32, 64] {
        let report = model::ModelContext::recorded(arch, "").evaluate(|| model::run("separate-alpha", &cases));
        assert_eq!(report, "kikizake separate-alpha\ncase separate-alpha\ndevice ok\npx rt 1 1 32\n28686480\ndone\n");
    }
}

#[test]
fn d3d9_linear_texture_pixel_preserves_depth_stencil_alpha_and_x_bits() {
    // L8 ramp texels (0,1,2,3), four equal bilinear weights at
    // (u,v)=(.5,.5): the byte-filter average truncates to 1. At
    // (.75,.75) the sample is the last texel, 3. The X8 target draws
    // zero X bits, while Clear uses the supplied alpha. A stencil
    // increment blocks a second write to pixel 0; depth and alpha
    // separately reject pixels 1 and 2.
    let input = "case streaming-pixel\n\
        device swvp\n\
        d9target 4 1 22\n\
        d9clear 7 0x10203040 0x3f000000 5\n\
        d9tex 0 2 2 50\n\
        d9texfill 0 ramp\n\
        d9settex 0 0\n\
        tss set 0 1 2\n\
        tss set 0 2 2\n\
        tss set 0 4 2\n\
        tss set 0 5 2\n\
        tss set 1 1 1\n\
        ss set 0 1 1\n\
        ss set 0 2 1\n\
        ss set 0 5 2\n\
        ss set 0 6 2\n\
        rs set 7 1\n\
        rs set 14 1\n\
        rs set 23 4\n\
        rs set 15 1\n\
        rs set 24 128\n\
        rs set 25 5\n\
        rs set 52 1\n\
        rs set 55 4\n\
        rs set 56 3\n\
        rs set 57 5\n\
        d9fvf 0x144\n\
        d9draw 1 1 0x0 0x0 0x3e800000 0x3f800000 0xffffffff 0x3f000000 0x3f000000\n\
        d9draw 1 1 0x0 0x0 0x3e800000 0x3f800000 0xffffffff 0x3f400000 0x3f400000\n\
        d9draw 1 1 0x3f800000 0x0 0x3f400000 0x3f800000 0xffffffff 0x3f400000 0x3f400000\n\
        rs set 24 255\n\
        d9draw 1 1 0x40000000 0x0 0x3e800000 0x3f800000 0xffffffff 0x3f400000 0x3f400000\n\
        rs set 24 128\n\
        d9draw 1 1 0x40400000 0x0 0x3e800000 0x3f800000 0xffffffff 0x3f400000 0x3f400000\n\
        d9rt\n\
        end\n";
    let cases = case::checked_cases(input).unwrap();
    for arch in [32, 64] {
        let report = model::ModelContext::recorded(arch, "").evaluate(|| model::run("streaming-pixel", &cases));
        assert_eq!(report, "kikizake streaming-pixel\ncase streaming-pixel\ndevice ok\npx rt 4 1 32\n01010100403020104030201003030300\ndone\n");
    }
}

#[test]
fn d3d9_format_layouts_keep_their_channel_order() {
    use kikizake::model::d3d9draw::{format, Kind};
    // Independent explicit channel offsets and byte counts from the previous
    // model's layout grammar, not computed by the new compile-time builder.
    type Expected = (u32, Kind, usize, &'static [(u8, u32, u32)]);
    let expected: &[Expected] = &[
        (20, Kind::Int, 3, &[(b'b', 0, 8), (b'g', 8, 8), (b'r', 16, 8)]),
        (21, Kind::Int, 4, &[(b'b', 0, 8), (b'g', 8, 8), (b'r', 16, 8), (b'a', 24, 8)]),
        (22, Kind::Int, 4, &[(b'b', 0, 8), (b'g', 8, 8), (b'r', 16, 8), (b'x', 24, 8)]),
        (23, Kind::Int, 2, &[(b'b', 0, 5), (b'g', 5, 6), (b'r', 11, 5)]),
        (24, Kind::Int, 2, &[(b'b', 0, 5), (b'g', 5, 5), (b'r', 10, 5), (b'x', 15, 1)]),
        (25, Kind::Int, 2, &[(b'b', 0, 5), (b'g', 5, 5), (b'r', 10, 5), (b'a', 15, 1)]),
        (26, Kind::Int, 2, &[(b'b', 0, 4), (b'g', 4, 4), (b'r', 8, 4), (b'a', 12, 4)]),
        (27, Kind::Int, 1, &[(b'b', 0, 2), (b'g', 2, 3), (b'r', 5, 3)]),
        (28, Kind::Int, 1, &[(b'a', 0, 8)]),
        (29, Kind::Int, 2, &[(b'b', 0, 2), (b'g', 2, 3), (b'r', 5, 3), (b'a', 8, 8)]),
        (30, Kind::Int, 2, &[(b'b', 0, 4), (b'g', 4, 4), (b'r', 8, 4), (b'x', 12, 4)]),
        (31, Kind::Int, 4, &[(b'r', 0, 10), (b'g', 10, 10), (b'b', 20, 10), (b'a', 30, 2)]),
        (32, Kind::Int, 4, &[(b'r', 0, 8), (b'g', 8, 8), (b'b', 16, 8), (b'a', 24, 8)]),
        (33, Kind::Int, 4, &[(b'r', 0, 8), (b'g', 8, 8), (b'b', 16, 8), (b'x', 24, 8)]),
        (34, Kind::Int, 4, &[(b'r', 0, 16), (b'g', 16, 16)]),
        (35, Kind::Int, 4, &[(b'b', 0, 10), (b'g', 10, 10), (b'r', 20, 10), (b'a', 30, 2)]),
        (36, Kind::Int, 8, &[(b'r', 0, 16), (b'g', 16, 16), (b'b', 32, 16), (b'a', 48, 16)]),
        (40, Kind::Int, 2, &[(b'p', 0, 8), (b'a', 8, 8)]),
        (41, Kind::Int, 1, &[(b'p', 0, 8)]),
        (50, Kind::Int, 1, &[(b'l', 0, 8)]),
        (51, Kind::Int, 2, &[(b'l', 0, 8), (b'a', 8, 8)]),
        (52, Kind::Int, 1, &[(b'l', 0, 4), (b'a', 4, 4)]),
        (60, Kind::Int, 2, &[(b'u', 0, 8), (b'v', 8, 8)]),
        (117, Kind::Int, 2, &[(b'u', 0, 8), (b'v', 8, 8)]),
        (61, Kind::Int, 2, &[(b'u', 0, 5), (b'v', 5, 5), (b'l', 10, 6)]),
        (62, Kind::Int, 4, &[(b'u', 0, 8), (b'v', 8, 8), (b'l', 16, 8), (b'x', 24, 8)]),
        (63, Kind::Int, 4, &[(b'u', 0, 8), (b'v', 8, 8), (b'w', 16, 8), (b'q', 24, 8)]),
        (64, Kind::Int, 4, &[(b'u', 0, 16), (b'v', 16, 16)]),
        (67, Kind::Int, 4, &[(b'u', 0, 10), (b'v', 10, 10), (b'w', 20, 10), (b'a', 30, 2)]),
        (81, Kind::Int, 2, &[(b'l', 0, 16)]),
        (110, Kind::Int, 8, &[(b'u', 0, 16), (b'v', 16, 16), (b'w', 32, 16), (b'q', 48, 16)]),
        (111, Kind::F16, 2, &[(b'r', 0, 16)]),
        (112, Kind::F16, 4, &[(b'r', 0, 16), (b'g', 16, 16)]),
        (113, Kind::F16, 8, &[(b'r', 0, 16), (b'g', 16, 16), (b'b', 32, 16), (b'a', 48, 16)]),
        (114, Kind::F32, 4, &[(b'r', 0, 32)]),
        (115, Kind::F32, 8, &[(b'r', 0, 32), (b'g', 32, 32)]),
        (116, Kind::F32, 16, &[(b'r', 0, 32), (b'g', 32, 32), (b'b', 64, 32), (b'a', 96, 32)]),
        (0x31545844, Kind::Dxt(1), 8, &[]),
        (0x32545844, Kind::Dxt(2), 16, &[]),
        (0x33545844, Kind::Dxt(3), 16, &[]),
        (0x34545844, Kind::Dxt(4), 16, &[]),
        (0x35545844, Kind::Dxt(5), 16, &[]),
        (0x59565955, Kind::Yuv, 2, &[]),
        (0x32595559, Kind::Yuv, 2, &[]),
    ];
    for &(id, kind, bytes, channels) in expected {
        let actual = format(id).unwrap_or_else(|| panic!("unknown format {id:#x}"));
        assert_eq!((actual.kind, actual.bytes), (kind, bytes), "format {id:#x}");
        assert!(
            actual.ch.iter().map(|c| (c.c, c.shift, c.bits)).eq(channels.iter().copied()),
            "format {id:#x}: {:?}, expected {channels:?}", actual.ch
        );
    }
    // All numeric IDs, including their holes, and all final bytes for each
    // supported FourCC prefix (including the unused DXT variants).
    let fourcc_variants = (0..=255u32).flat_map(|last| {
        [0x00545844, 0x00565955, 0x00595559].map(|prefix| prefix | last << 24)
    });
    for id in (0..=255u32).chain(fourcc_variants).chain([u32::MAX, 0x80000000, 0x32545845, 0x59565956, 0x32595558]) {
        assert_eq!(format(id).is_some(), expected.iter().any(|e| e.0 == id), "format {id:#x}");
    }
}

#[test]
fn d3d7_render_state_defaults_follow_measured_table() {
    use kikizake::model::d3d7::{rs_default, Ver};
    const TABLE: &str = include_str!("../src/model/d3d7.txt");
    for ver in Ver::ALL {
        for state in (-2..=258).chain([i64::MIN, i64::MAX]) {
            let key = format!("rs {} {state} ", ver.number());
            let expected = TABLE.lines().find_map(|line| line.strip_prefix(&key))
                .and_then(|value| value.strip_prefix("= "))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok());
            assert_eq!(rs_default(ver, state), expected, "{ver:?} {state}");
        }
    }
    assert_eq!([Ver::V2, Ver::V3, Ver::V7].into_iter()
        .flat_map(|ver| (0..=255).map(move |state| rs_default(ver, state)))
        .flatten().count(), 715);

    // Resetting or re-creating the device must not retain an overridden state,
    // and a depth buffer supplies its own ZENABLE independently of the table.
    let input = "case rs-lookup\n\
        d3d 7\n\
        d3ddev rgb 565 2 1\n\
        d3drs get 7\n\
        d3drs get 22\n\
        d3drs get 1\n\
        d3drs set 22 1\n\
        d3drs get 22\n\
        d3drs set 1 7\n\
        d3ddev rgb 565 2 1 z16\n\
        d3drs get 7\n\
        d3drs get 22\n\
        end\n";
    let cases = case::checked_cases(input).unwrap();
    let report = model::ModelContext::recorded(32, "").evaluate(|| model::run("rs-lookup", &cases));
    assert_eq!(report, "kikizake rs-lookup\ncase rs-lookup\nd3d ok\nd3ddev ok\nrs 7 = 00000000\nrs 22 = 00000003\nrs 1 hr 80070057\nrs 22 = 00000001\nrs set 1 hr 80070057\nd3ddev ok\nrs 7 = 00000001\nrs 22 = 00000003\ndone\n");
}

#[test]
fn case_files_are_what_the_generators_make() {
    for s in generators::SUITES {
        let f = std::fs::read_to_string(root().join(format!("cases/{s}.txt"))).unwrap();
        assert!(f == generators::suite(s).unwrap(), "cases/{s}.txt is stale: cargo run -- gen {s} > cases/{s}.txt");
    }
}

/// These x86 spill cases have the same complete case with either native exit
/// outcome (golden revisions 851a5b61 and 4b55dbc9, and Windows runs
/// 46270426399, 46285977582, 46287673418 and 46350621046).
fn alternate_spill_exit(suite: &str, arch: u32, status: i64, modeled: &case::Output, recorded: &case::Output) -> bool {
    arch == 32
        && matches!(suite, "d3d7spill0" | "d3d7spill1" | "d3d7spill2" | "d3d7spill3" | "d3d7spill4")
        && matches!(status, 0 | 139)
        && recorded.done == (status == 0)
        && modeled.cases.len() == 1
        && modeled.cases == recorded.cases
        && modeled.head == recorded.head
}

#[test]
fn alternate_d3d7_spill_exit_requires_the_complete_dump() {
    for (suite, native) in [
        ("d3d7spill1", include_str!("../golden/d3d7spill1-32/stdout.txt")),
        ("d3d7spill2", include_str!("../golden/d3d7spill2-32/stdout.txt")),
    ] {
        let mut modeled = case::parse_output(native);
        modeled.done = true;
        let mut recorded = case::parse_output(native);
        recorded.done = false;
        assert!(alternate_spill_exit(suite, 32, 139, &modeled, &recorded));
        assert!(!alternate_spill_exit(suite, 64, 139, &modeled, &recorded));
        assert!(!alternate_spill_exit(suite, 32, 0, &modeled, &recorded));
        let (_, dump) = recorded.cases.first_mut().expect("one recorded spill case");
        dump.pop().expect("the recorded dump has output");
        assert!(!alternate_spill_exit(suite, 32, 139, &modeled, &recorded));
    }
}

fn check_tess_workspace(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let check = |name: &str, triangles| {
        let reference = recorded.cases.iter().find(|(n, _)| n == name).expect("missing Tessellate recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference), "{name} on Windows x{arch}");
        let sink = reference.1.iter().find(|line| line.starts_with("tess ")).unwrap();
        assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "{name} on Windows x{arch}");
        let curve = reference.1.iter().find(|line| line.starts_with("simp ")).unwrap();
        assert_eq!(curve.split_whitespace().filter(|&token| token == "C").count(), 4, "{name} on Windows x{arch}");
        reference.1.iter().find(|line| line.starts_with("bounds ")).unwrap()
    };
    for (axis, negative_index, positive_index) in [("x", 2, 4), ("y", 3, 5)] {
        for (side, index, [fixed_extreme, centered_extreme]) in [
            ("negative", negative_index, ["d42aaaaa", "d42aaaab"]),
            ("positive", positive_index, ["542aaaaa", "542aaaab"]),
        ] {
            for (name, [fixed_count, centered_count]) in [
                ("minor-coarse", [14, 10]),
                ("minor-fine", [26, 18]),
                ("major-coarse", [14, 6]),
                ("major-fine", [50, 30]),
                ("same-count", [14, 14]),
            ] {
                for (phase, triangles, extreme) in [
                    ("fixed", fixed_count, fixed_extreme),
                    ("centered", centered_count, centered_extreme),
                ] {
                    let name = format!("tess-workspace-boundary-{name}-{axis}-{side}-{phase}");
                    let bounds = check(&name, triangles);
                    assert_eq!(bounds.split_whitespace().nth(index), Some(extreme), "{name} on Windows x{arch}");
                }
            }
            for (name, triangles) in [("coarse", 14), ("fine", 30)] {
                check(&format!("tess-workspace-short-axis-{name}-{axis}-{side}"), triangles);
            }
        }
    }
    let minimum_extent = recorded.cases.iter().filter(|(name, _)| name.starts_with("tess-workspace-minimum-extent-"));
    assert_eq!(minimum_extent.clone().count(), 8, "Windows x{arch}: minimum tessellation extent recordings");
    for reference in minimum_extent {
        let name = &reference.0;
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference), "{name} on Windows x{arch}");
    }
}

fn check_tess_centered_vertices(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let vertex_cases = [
        ("short-y", 34), ("short-x", 34), ("filled-cubic", 23),
        ("rounded-control", 14), ("sweep-control", 62), ("step-control", 62),
    ];
    let grid_cases = [
        ("straight-grid-y", 4), ("straight-grid-x", 4), ("cancellation", 29),
        ("ellipse", 46), ("ellipse-offset", 38), ("triangle", 1),
        ("triangle-rotated", 1), ("pentagon", 8), ("subdivision", 12),
    ];
    for (name, triangles) in vertex_cases.map(|(suffix, n)| (format!("tess-centered-curve-vertices-{suffix}"), n))
        .into_iter().chain(grid_cases.map(|(suffix, n)| (format!("tess-centered-grid-bounds-{suffix}"), n)))
    {
        let reference = recorded.cases.iter().find(|(n, _)| n == &name)
            .expect("missing centered curve vertex recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "Windows x{arch} {name}");
        let sink = reference.1.iter().find(|line| line.starts_with("tess ")).expect("missing Tessellate output");
        assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "Windows x{arch} {name}");
    }
}

fn check_tess_joined_peak_returns(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let reference = |name: &str| {
        &recorded.cases.iter().find(|(n, _)| n == name).expect("missing joined peak return recording").1
    };
    for (suffix, triangles) in [
        ("both-leftward", 8), ("rotated", 8), ("reversed", 8), ("wide-x", 8),
        ("level-peaks", 8), ("offset-shape", 5),
    ] {
        let name = format!("tess-joined-peak-return-{suffix}");
        let recorded = reference(&name);
        let actual = modeled.cases.iter().find(|(n, _)| n == &name).map(|(_, rows)| rows);
        assert_eq!(actual, Some(recorded), "Windows x{arch} {name}");
        let sink = recorded.iter().find(|line| line.starts_with("tess ")).expect("missing Tessellate output");
        assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "Windows x{arch} {name}");
    }
    let original = reference("tess-joined-peak-return-both-leftward");
    assert_eq!(reference("tess-joined-peak-return-rotated"), original, "Windows x{arch}");
    assert_eq!(reference("tess-joined-peak-return-reversed"), original, "Windows x{arch}");
}

fn check_tess_exact_band_splits(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let reference = |name: &str| {
        &recorded.cases.iter().find(|(n, _)| n == name).expect("missing band split recording").1
    };
    for (suffix, triangles) in [
        ("centered", 8), ("rotated", 8), ("reversed", 8), ("fixed", 8),
        ("authored-on-row", 6), ("distinct-rows", 5), ("multi-contour", 25),
        ("horizontal-integer-centered", 8), ("horizontal-integer-negative-row", 8),
        ("horizontal-integer-recut", 8), ("horizontal-integer-fixed-origin", 8),
    ] {
        let name = format!("tess-exact-band-split-{suffix}");
        let recorded = reference(&name);
        let actual = modeled.cases.iter().find(|(n, _)| n == &name).map(|(_, rows)| rows);
        assert_eq!(actual, Some(recorded), "Windows x{arch} {name}");
        let sink = recorded.iter().find(|line| line.starts_with("tess ")).expect("missing Tessellate output");
        assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "Windows x{arch} {name}");
    }
    let original = reference("tess-exact-band-split-centered");
    assert_eq!(reference("tess-exact-band-split-rotated"), original, "Windows x{arch}");
    assert_eq!(reference("tess-exact-band-split-reversed"), original, "Windows x{arch}");
}

fn check_tess_tied_band_splits(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let reference = |name: &str| {
        &recorded.cases.iter().find(|(n, _)| n == name).expect("missing tied band height recording").1
    };
    for suffix in ["fixed", "reversed", "lower-tip", "centered", "recut-control"] {
        let name = format!("tess-band-split-tied-height-{suffix}");
        let actual = modeled.cases.iter().find(|(n, _)| n == &name).map(|(_, rows)| rows);
        assert_eq!(actual, Some(reference(&name)), "Windows x{arch} {name}");
    }
    assert_eq!(reference("tess-band-split-tied-height-fixed"), reference("tess-band-split-tied-height-reversed"), "Windows x{arch}");
}

fn check_tess_boundary_exchanges(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let reference = |name: &str| {
        &recorded.cases.iter().find(|(n, _)| n == name).expect("missing tessellation boundary exchange recording").1
    };
    for name in [
        "tess-outer-boundary-exchange-fixed", "tess-outer-boundary-exchange-reversed",
        "tess-outer-boundary-exchange-centered", "tess-outer-boundary-exchange-winding-control",
        "tess-left-boundary-exchange-same-row-fixed", "tess-left-boundary-exchange-same-row-centered-zero",
        "tess-left-boundary-exchange-same-row-centered-nonzero",
        "tess-left-boundary-exchange-same-row-centered-near-row",
        "tess-left-boundary-exchange-same-row-centered-near-row-scaled",
        "tess-recut-exchange-left-peak-origin-vertical-return",
        "tess-recut-right-boundary-alternate",
        "tess-recut-right-boundary-reordered",
        "tess-recut-right-boundary-reversed",
        "tess-recut-right-boundary-winding",
        "tess-recut-right-boundary-fixed-grid",
        "tess-recut-right-boundary-near-parallel-alternate",
        "tess-recut-right-boundary-near-parallel-winding",
        "tess-recut-right-boundary-near-parallel-anisotropic-grid",
        "tess-recut-right-boundary-near-parallel-shallow-control",
        "tess-leftward-overlap-alternate",
        "tess-leftward-overlap-anisotropic-grid",
        "tess-leftward-overlap-winding-reversed",
        "tess-leftward-overlap-other-predecessor-control",
        "tess-thin-tip-ear-alternate",
        "tess-thin-tip-ear-reordered",
        "tess-thin-tip-ear-equal-binary64-height-alternate",
        "tess-thin-tip-ear-equal-binary64-height-winding",
        "tess-leftward-closure-wide-x-winding",
        "tess-leftward-closure-wide-x-alternate",
        "tess-leftward-closure-negative-y-winding",
        "tess-leftward-closure-negative-y-alternate",
        "tess-leftward-first-crossing-shared-tip-winding",
        "tess-leftward-first-crossing-shared-tip-alternate",
        "tess-leftward-first-crossing-anisotropic-alternate",
        "tess-leftward-first-crossing-negative-y-winding",
        "tess-shared-row-crossing-winding",
        "tess-shared-row-crossing-reordered-winding",
        "tess-shared-row-crossing-left-edge-below",
        "tess-shared-row-crossing-left-edge-above",
        "tess-shared-row-crossing-level-projection-winding",
        "tess-shared-row-crossing-level-projection-alternate",
        "tess-shared-row-crossing-level-below-start-tall-alternate",
        "tess-shared-row-crossing-level-below-start-tall-winding",
        "tess-shared-row-crossing-level-below-start-wide-winding",
        "tess-shared-row-crossing-level-below-start-shifted-winding",
        "tess-shared-row-crossing-rounded-zero-winding",
        "tess-shared-row-crossing-rounded-zero-reordered-winding",
        "tess-shared-row-crossing-rounded-zero-alternate",
        "tess-shared-row-crossing-rounded-zero-collinear-ear-control",
    ] {
        let actual = modeled.cases.iter().find(|(n, _)| n == name).map(|(_, rows)| rows);
        assert_eq!(actual, Some(reference(name)), "Windows x{arch} {name}");
    }
    assert_eq!(reference("tess-outer-boundary-exchange-fixed"), reference("tess-outer-boundary-exchange-reversed"), "Windows x{arch}");
}

fn check_tess_centered_vertex_bits(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let cancellation_cases = [
        ("positive", 21, ["00000000", "3c3ffffe"]),
        ("negative", 21, ["00000000", "bc3ffffe"]),
        ("transposed", 21, ["3c3ffffe", "00000000"]),
        ("zero", 21, ["00000000", "00000000"]),
        ("wide", 9, ["00000000", "3c3ffffe"]),
        ("coarse-minor", 25, ["00000000", "3c400000"]),
    ];
    let hollow_cases = [
        ("minor-y", 111, ["d95c227c", "cd81581a"]),
        ("minor-x", 111, ["cd81581a", "d95c227c"]),
        ("negative-major", 116, ["5a17e54a", "e62ae344"]),
    ];
    let cancellation = cancellation_cases.into_iter().map(|(suffix, n, point)| {
        (format!("tess-centered-cancellation-{suffix}"), n, point)
    });
    let hollow = hollow_cases.into_iter().map(|(suffix, n, point)| {
        (format!("tess-centered-hollow-cubic-vertices-{suffix}"), n, point)
    });
    for (name, triangles, vertex) in cancellation.chain(hollow) {
        let reference = recorded.cases.iter().find(|(n, _)| n == &name)
            .expect("missing centered vertex recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "Windows x{arch} {name}");
        let sink = reference.1.iter().find(|line| line.starts_with("tess ")).expect("missing Tessellate output");
        let points: Vec<_> = sink.split_whitespace().skip(1).take_while(|&token| token != "hr").collect();
        assert_eq!(points.len(), 7 * triangles, "Windows x{arch} {name}");
        assert!(
            points.chunks_exact(7).flat_map(|triangle| triangle[1..].chunks_exact(2)).any(|p| p == vertex),
            "Windows x{arch} {name} is missing the measured vertex {vertex:?}",
        );
    }
}

fn check_tess_centered_curvature_bounds(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    for (suffix, triangles) in [
        ("origin", 38),
        ("positive-short-axis", 50),
        ("negative-short-axis", 50),
        ("exchanged-axes", 42),
        ("off-origin-ellipse", 2),
        ("off-origin-rounded-rectangle", 6),
        ("off-origin-cubic", 7),
        ("off-origin-hollow-cubic", 2),
    ] {
        let name = format!("tess-centered-curvature-bounds-{suffix}");
        let reference = recorded.cases.iter().find(|(n, _)| n == &name)
            .expect("missing centered curvature bounds recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "Windows x{arch} {name}");
        let sink = reference.1.iter().find(|line| line.starts_with("tess ")).expect("missing Tessellate output");
        assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "Windows x{arch} {name}");
    }
}

fn check_tess_centered_tolerance_floor(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let check = |suffix, triangles| {
        let name = format!("tess-centered-tolerance-floor-{suffix}");
        let reference = recorded.cases.iter().find(|(n, _)| n == &name)
            .expect("missing centered tolerance floor recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "Windows x{arch} {name}");
        let sink = reference.1.iter().find(|line| line.starts_with("tess ")).expect("missing Tessellate output");
        assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "Windows x{arch} {name}");
        &reference.1
    };
    assert_eq!(check("ellipse-zero", 14), check("ellipse-below", 14), "Windows x{arch} minimum tolerance");
    check("ellipse-above", 6);
    check("ellipse-offset", 30);
    check("rounded-rectangle", 6);
    check("cubic-zero", 1);
    check("cubic-below", 2);
    for axis in ["minimum-short-y", "minimum-short-x", "minimum-offset", "minimum-edge"] {
        check(axis, 14);
    }
    check("minimum-above", 30);
    check("minimum-rounded", 22);
}

fn check_tess_centered_pentagons(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    for axis in ["wide-x", "wide-y", "wide-xy"] {
        for (fill, triangles) in [("alt", 5), ("wind", 8)] {
            let recording = |order| {
                let name = format!("tess-centered-pentagon-{axis}-{fill}-{order}");
                let reference = recorded.cases.iter().find(|(n, _)| n == &name)
                    .expect("missing centered pentagon recording");
                assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "Windows x{arch} {name}");
                &reference.1
            };
            let forward = recording("forward");
            let sink = forward.iter().find(|line| line.starts_with("tess ")).expect("missing output from Tessellate");
            assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "Windows x{arch} {axis} {fill}");
            assert_eq!(recording("rotated"), forward, "Windows x{arch} {axis} {fill} rotated start");
            assert_eq!(recording("reversed"), forward, "Windows x{arch} {axis} {fill} reversed contour");
        }
    }
}

fn check_tess_hollow_workspace(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    for (family, [fine, coarse]) in [
        ("fixed", [[9, 9], [5, 5]]),
        ("distant", [[9, 2], [5, 2]]),
        ("large-negative", [[11, 17], [7, 9]]),
        ("large-positive", [[11, 17], [7, 9]]),
    ] {
        for axis in ["x", "y"] {
            for (precision, [plain, hollow]) in [("fine", fine), ("coarse", coarse)] {
                let check = |phase, triangles| {
                    let name = format!("tess-hollow-workspace-{family}-{axis}-{precision}-{phase}");
                    let reference = recorded.cases.iter().find(|(n, _)| n == &name).expect("missing Tessellate recording");
                    assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "{name} on Windows x{arch}");
                    let sink = reference.1.iter().find(|line| line.starts_with("tess ")).unwrap();
                    assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "{name} on Windows x{arch}");
                    reference.1.iter().find(|line| line.starts_with("bounds ")).unwrap()
                };
                assert_eq!(check("plain", plain), check("hollow", hollow), "{family} {axis} {precision} on Windows x{arch}");
            }
        }
    }
}

fn check_tess_hollow_lines(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let check = |name: &str, triangles| {
        let reference = recorded.cases.iter().find(|(n, _)| n == name).expect("missing straight Tessellate recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference), "{name} on Windows x{arch}");
        let bounds = reference.1.iter().find(|line| line.starts_with("bounds ")).unwrap();
        let sink = reference.1.iter().find(|line| line.starts_with("tess ")).unwrap();
        assert_eq!(sink.split_whitespace().filter(|&token| token == "T").count(), triangles, "{name} on Windows x{arch}");
        (bounds, sink)
    };
    for axis in ["x", "y"] {
        let (plain_bounds, plain_sink) = check(&format!("tess-hollow-lines-{axis}-plain"), 2);
        for side in ["negative", "positive"] {
            for (phase, triangles) in [("fixed", 2), ("centered", 2), ("reduced", 1), ("collapsed", 0)] {
                let name = format!("tess-hollow-lines-{axis}-{side}-{phase}");
                let (bounds, sink) = check(&name, triangles);
                assert_eq!(bounds, plain_bounds, "{name} on Windows x{arch}");
                assert_eq!(sink == plain_sink, phase == "fixed", "{name} on Windows x{arch}");
            }
        }
    }
    let (plain_bounds, _) = check("tess-hollow-lines-x-plain", 2);
    for side in ["negative-x", "negative-y"] {
        for (phase, triangles) in [("centered", 2), ("reduced", 1)] {
            let name = format!("tess-hollow-lines-xy-{side}-{phase}");
            let (bounds, _) = check(&name, triangles);
            assert_eq!(bounds, plain_bounds, "{name} on Windows x{arch}");
        }
    }
}

fn check_bitmap_affine_opacity(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    for mapping in ["translation", "quarter-turn", "mixed"] {
        for sampling in ["nearest-cut", "linear-full", "linear-cut"] {
            let check = |opacity| {
                let name = format!("bitmap-affine-opacity-{mapping}-{sampling}-{opacity}");
                let reference = recorded.cases.iter().find(|(n, _)| n == &name).expect("missing DrawBitmap recording");
                assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "{name} on Windows x{arch}");
                &reference.1
            };
            assert_eq!(check("zero"), check("nan"), "{mapping} {sampling} on Windows x{arch}");
            assert_ne!(check("below-half"), check("half"), "{mapping} {sampling} on Windows x{arch}");
            assert_eq!(check("half") == check("above-half"), mapping != "mixed", "{mapping} {sampling} on Windows x{arch}");
            check("below-one");
            check("opaque");
        }
    }
}

fn check_bitmap_weight_rounding(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let check = |suffix: &str| {
        let name = format!("bitmap-weight-rounding-{suffix}");
        let reference = recorded.cases.iter().find(|(n, _)| n == &name).expect("missing bitmap sampling recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == &name), Some(reference), "{name} on Windows x{arch}");
        let first = reference.1.iter().position(|line| line.starts_with("px ")).expect("missing bitmap pixels");
        &reference.1[first..]
    };
    for mapping in ["shear", "reflected"] {
        for dims in ["2x2", "2x3", "3x2", "3x3", "4x4", "4x5", "5x4", "8x8"] {
            assert_eq!(check(&format!("{dims}-{mapping}-draw")), check(&format!("{dims}-{mapping}-brush")),
                "{dims} {mapping} on Windows x{arch}");
        }
    }
    for suffix in ["1x4-inverse-cut", "4x4-inverse-cut", "4x2-wrap-repeat", "4x2-mirror-repeat"] {
        check(suffix);
    }
}

fn check_bitmap_default_destination(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let check = |name: &str| {
        let reference = recorded.cases.iter().find(|(n, _)| n == name).expect("missing DrawBitmap recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference), "{name} on Windows x{arch}");
        &reference.1
    };
    let blank = check("bitmap-default-destination-zero-identity-nearest-null");
    for source in ["full", "subrect", "clip-left", "clip-both", "outside", "zero", "infinite", "nan"] {
        for mapping in ["identity", "translated", "quarter-turn"] {
            for mode in ["nearest", "linear"] {
                let prefix = format!("bitmap-default-destination-{source}-{mapping}-{mode}");
                let default = check(&format!("{prefix}-null"));
                assert_eq!(default, check(&format!("{prefix}-explicit")), "{prefix} on Windows x{arch}");
                assert_eq!(default == blank, matches!(source, "outside" | "zero" | "nan"), "{prefix} on Windows x{arch}");
            }
        }
    }
    for mapping in ["identity", "translated", "quarter-turn"] {
        for mode in ["nearest", "linear"] {
            let ordered = check(&format!("bitmap-default-destination-full-{mapping}-{mode}-explicit"));
            for (dest, expected) in [("inverted-x", ordered), ("inverted-y", ordered), ("flat", blank)] {
                let name = format!("bitmap-ill-ordered-destination-{dest}-{mapping}-{mode}");
                assert_eq!(check(&name), expected, "{name} on Windows x{arch}");
            }
        }
    }
}

// Decode the eight-bit weight using complementary black and opaque stripes.
fn stripe_alpha(position: i32, size: i32, parity: i32) -> u8 {
    let texel = position.div_euclid(256);
    let weight = position.rem_euclid(256);
    let value = |i: i32| (i.clamp(0, size - 1) + parity) % 2;
    let alpha = (value(texel) * (256 - weight) + value(texel + 1) * weight) * 255 / 2;
    (f64::from(alpha) / 128.0).round_ties_even() as u8
}

fn opacity_mask_phase_matches(observed: [u8; 2], numerator: i32, denominator: i32, size: i32, round: bool) -> bool {
    let floor = (256 * numerator).div_euclid(denominator);
    let remainder = (256 * numerator).rem_euclid(denominator);
    // An exact weight boundary can land on either side after coordinate rounding.
    let (first, last) = match (round, 2 * remainder) {
        (false, 0) => (floor - 1, floor),
        (true, midpoint) if midpoint == denominator => (floor, floor + 1),
        (true, midpoint) if midpoint > denominator => (floor + 1, floor + 1),
        _ => (floor, floor),
    };
    (first..=last).any(|phase| observed == [stripe_alpha(phase, size, 0), stripe_alpha(phase, size, 1)])
}

fn stripe_pixels(lines: &[String], width: usize, height: usize) -> Vec<u8> {
    let frame = lines.iter().position(|line| line == &format!("px 0 {width} {height} 32")).expect("missing stripe frame");
    assert_eq!(lines.len() - frame - 1, height);
    lines[frame + 1..].iter().flat_map(|row| {
        assert_eq!(row.len(), width * 8);
        (0..width).map(move |x| {
            let start = 8 * x;
            let alpha = &row[start + 6..start + 8];
            for channel in 0..3 {
                assert_eq!(&row[start + 2 * channel..start + 2 * channel + 2], alpha);
            }
            u8::from_str_radix(alpha, 16).unwrap()
        })
    }).collect()
}

// Require exact output in both modes before the rational phase check.
// At a weight boundary the latter alone accepts two distinct samples.
fn checked_stripe(
    cases: &[case::Case], recorded: &case::Output, strict: &case::Output,
    context: &model::ModelContext, name: &str, (width, height): (usize, usize),
) -> Vec<u8> {
    let reference = recorded.cases.iter().find(|(n, _)| n == name).expect("missing stripe recording");
    assert_eq!(strict.cases.iter().find(|(n, _)| n == name), Some(reference), "{name} x{}", context.arch);
    let probe = cases.iter().find(|case| case.name == name).expect("missing stripe case");
    let fitted = context.evaluate(|| model::run_case(probe)).unwrap();
    assert_eq!(fitted, reference.1, "{name} fitted x{}", context.arch);
    stripe_pixels(&reference.1, width, height)
}

fn check_opacity_mask_dpi_crop(cases: &[case::Case], recorded: &case::Output, strict: &case::Output, context: &model::ModelContext) {
    for (w, h) in [(2_i32, 5_i32), (2, 8), (3, 5), (8, 11)] {
        for dpi in [96, 144] {
            for axis in ["x", "y"] {
                let sample = |parity| {
                    let name = format!("opacity-mask-filtered-dpi-crop-{w}x{h}-{dpi}-{axis}-{parity}");
                    checked_stripe(cases, recorded, strict, context, &name, (12, 6))
                };
                let native_0 = sample(0);
                let native_1 = sample(1);
                for y in 0..6 {
                    for x in 0..12 {
                        let pixel = (y * 12 + x) as usize;
                        let native = [native_0[pixel], native_1[pixel]];
                        let center_y = (2 * y + 1) * 48;
                        let diagnostic = format!("{w}x{h} at 192x{dpi} DPI, {axis} phase at ({x},{y}), x{}", context.arch);
                        if !(dpi..4 * dpi).contains(&center_y) {
                            assert_eq!(native, [0; 2], "{diagnostic}");
                            continue;
                        }

                        // Express the cropped source sample at the device pixel center exactly.
                        // Source edges are in sixteenths, with half a texel subtracted here.
                        let (numerator, denominator, size, round) = if axis == "x" {
                            (-2 * 24 + (2 * x + 1) * ((16 * w).min(50) - 6), 16 * 24, w, w.count_ones() != 1)
                        } else {
                            (-6 * 3 * dpi + (center_y - dpi) * 31, 16 * 3 * dpi, h, w.count_ones() != 1 || h.count_ones() != 1)
                        };
                        assert!(opacity_mask_phase_matches(native, numerator, denominator, size, round),
                            "Windows phase {native:?}, {diagnostic}");
                    }
                }
            }
        }
    }
}

fn check_opacity_mask_quarter_stripes(cases: &[case::Case], recorded: &case::Output, strict: &case::Output, context: &model::ModelContext) {
    let mut changed_pairs = 0;
    for (w, h) in [(2_i32, 2_i32), (2, 5), (3, 5)] {
        for (crop, width, source_span) in [("binary", 2, 24), ("fractional", 3, 22)] {
            for turn in ["identity", "clockwise", "counterclockwise", "swap"] {
                for axis in ["x", "y"] {
                    let sample = |parity, suffix, target| {
                        let name = format!("opacity-mask-filtered-quarter-stripe-{w}x{h}-{crop}-{turn}-{axis}-{parity}{suffix}");
                        checked_stripe(cases, recorded, strict, context, &name, (target, target))
                    };
                    let origin_native_even = sample(0, "", 6);
                    let origin_native_odd = sample(1, "", 6);
                    let shifted_native_even = sample(0, "-translated", 10);
                    let shifted_native_odd = sample(1, "-translated", 10);
                    let mut changed = false;
                    for (shift, target, native_even, native_odd) in [
                        (0, 6, &origin_native_even, &origin_native_odd),
                        (4, 10, &shifted_native_even, &shifted_native_odd),
                    ] {
                        for y in 0..target {
                            for x in 0..target {
                                let (local_x, local_y) = (x - shift, y - shift);
                                let (u, v) = match turn {
                                    "identity" => (local_x, local_y),
                                    "clockwise" => (local_y, 4 - local_x),
                                    "counterclockwise" => (4 - local_y, local_x),
                                    "swap" => (local_y, local_x),
                                    _ => unreachable!(),
                                };
                                let index = (y * target + x) as usize;
                                let native = [native_even[index], native_odd[index]];
                                let diagnostic = format!("{w}x{h} {crop} {turn} {axis} shifted {shift} at ({x},{y}), x{}", context.arch);
                                if !(0..width).contains(&u) || !(0..2).contains(&v) {
                                    assert_eq!(native, [0; 2], "{diagnostic}");
                                    continue;
                                }

                                // The source starts at 4/16. Subtract half a texel before quantizing.
                                let (at, extent, span, size, round) = if axis == "x" {
                                    (u, width, source_span, w, w.count_ones() != 1)
                                } else {
                                    (v, 2, 24, h, w.count_ones() != 1 || h.count_ones() != 1)
                                };
                                let numerator = -8 * extent + (2 * at + 1) * span;
                                let denominator = 32 * extent;
                                assert!(opacity_mask_phase_matches(native, numerator, denominator, size, round),
                                    "Windows phase {native:?}, {diagnostic}");
                                if shift != 0 {
                                    let at_origin = (local_y * 6 + local_x) as usize;
                                    changed |= native != [origin_native_even[at_origin], origin_native_odd[at_origin]];
                                }
                            }
                        }
                    }
                    changed_pairs += usize::from(changed);
                }
            }
        }
    }
    assert_eq!(changed_pairs, 13, "integer translation changes native phases on x{}", context.arch);
}

fn check_target_dpi_drawing(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    let check = |name: &str| {
        let reference = recorded.cases.iter().find(|(n, _)| n == name).expect("missing render target DPI recording");
        assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference), "{name} on Windows x{arch}");
        &reference.1
    };
    for sample in ["double", "anisotropic", "quarter-turn", "shear"] {
        for api in [
            "rect", "ellipse", "curve", "line", "stroke", "rounded", "gradient", "radial",
            "bitmap-null", "bitmap-linear", "bitmap-nearest", "brush", "clip", "clip-state",
            "layer", "layer-mask", "layer-state",
        ] {
            let name = format!("target-dpi-draw-{sample}-{api}");
            assert_eq!(check(&format!("{name}-dpi")), check(&format!("{name}-matrix")), "{name} on Windows x{arch}");
        }
    }
    for label in [
        "reset", "one-zero-x", "one-zero-y", "negative-x", "negative-y", "nan",
        "infinite-x", "infinite-y", "denormal", "fraction", "changed",
    ] {
        let name = format!("target-dpi-state-{label}");
        assert_eq!(check(&format!("{name}-direct")), check(&format!("{name}-restore")), "{name} on Windows x{arch}");
    }
}

fn check_draw_line_boundaries(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    for (prefix, count) in [("draw-line-number-", 80), ("draw-line-grid-", 144)] {
        let cases = recorded.cases.iter().filter(|(name, _)| name.starts_with(prefix));
        assert_eq!(cases.clone().count(), count, "d2dlimits-{arch}: {prefix} recordings");
        for reference in cases {
            let name = &reference.0;
            assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference),
                "d2dlimits-{arch} {name}");
        }
    }
    for aa in ["aliased", "per"] {
        let control = format!("draw-line-number-control-{aa}");
        let output = &recorded.cases.iter().find(|(name, _)| name == &control).unwrap().1;
        for (name, lines) in recorded.cases.iter().filter(|(name, _)| {
            name.starts_with("draw-line-number-") && name.ends_with(aa)
        }) {
            assert_eq!(lines, output, "d2dlimits-{arch} {name}: draw session after ignored line");
        }
    }
}

fn check_target_rectangle_boundaries(arch: u32, recorded: &case::Output, modeled: &case::Output) {
    for (prefix, count) in [("target-rect-number-", 68), ("target-rect-grid-", 120), ("target-rect-aa-", 140), ("target-rect-oblique-", 360), ("target-rect-axis-wide-", 96)] {
        let cases = recorded.cases.iter().filter(|(name, _)| name.starts_with(prefix));
        assert_eq!(cases.clone().count(), count, "d2dlimits-{arch}: {prefix} recordings");
        for reference in cases {
            let name = &reference.0;
            assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference),
                "d2dlimits-{arch} {name}");
        }
    }
    for aa in ["aliased", "per"] {
        let control = format!("target-rect-number-control-{aa}");
        let output = &recorded.cases.iter().find(|(name, _)| name == &control).unwrap().1;
        for (name, lines) in recorded.cases.iter().filter(|(name, _)| {
            name.starts_with("target-rect-number-") && name.ends_with(aa)
        }) {
            assert_eq!(lines, output, "d2dlimits-{arch} {name}: draw session after ignored stroke");
        }
    }
}

// Wall-clock attribution only. Each timer spans a whole suite/architecture phase;
// no per-case timing, test selection, or assertion changes.
#[derive(Default)]
struct PhaseTime {
    total: std::time::Duration,
    slowest: Option<(&'static str, u32, std::time::Duration)>,
}

impl PhaseTime {
    fn record(&mut self, suite: &'static str, arch: u32, start: std::time::Instant) {
        let elapsed = start.elapsed();
        self.total += elapsed;
        if self.slowest.is_none_or(|(_, _, previous)| elapsed > previous) {
            self.slowest = Some((suite, arch, elapsed));
        }
    }
}

struct WindowsTestTime {
    name: &'static str,
    start: std::time::Instant,
    evaluation: PhaseTime,
    output_parse: PhaseTime,
    extra_checks: PhaseTime,
    gaps_compare: PhaseTime,
    attempted: usize,
    completed: usize,
    passed: bool,
}

impl WindowsTestTime {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            start: std::time::Instant::now(),
            evaluation: PhaseTime::default(),
            output_parse: PhaseTime::default(),
            extra_checks: PhaseTime::default(),
            gaps_compare: PhaseTime::default(),
            attempted: 0,
            completed: 0,
            passed: false,
        }
    }
}

impl Drop for WindowsTestTime {
    fn drop(&mut self) {
        use std::io::Write;
        let total = self.start.elapsed();
        let phases = [
            ("evaluation", &self.evaluation),
            ("output_parse", &self.output_parse),
            ("extra_checks", &self.extra_checks),
            ("gaps_compare", &self.gaps_compare),
        ];
        let accounted = phases.iter().map(|(_, phase)| phase.total).sum::<std::time::Duration>();
        // Remaining wall time includes generation/input parsing, I/O, logging,
        // allocations/drops outside the measured phases, and partial phases on panic.
        let other = total.saturating_sub(accounted);
        let mut stderr = std::io::stderr().lock();
        // Evidence only, including while unwinding: never fail a test because logging failed.
        let _ = writeln!(stderr,
            "windows_timing test={} total_us={} evaluation_us={} output_parse_us={} extra_checks_us={} gaps_compare_us={} other_us={} attempted={} completed={} passed={}",
            self.name, total.as_micros(), self.evaluation.total.as_micros(),
            self.output_parse.total.as_micros(), self.extra_checks.total.as_micros(),
            self.gaps_compare.total.as_micros(), other.as_micros(),
            self.attempted, self.completed, u8::from(self.passed));
        for (name, phase) in phases {
            if let Some((suite, arch, elapsed)) = phase.slowest {
                let _ = writeln!(stderr, "windows_timing_peak test={} phase={name} suite={suite} arch={arch} us={}",
                    self.name, elapsed.as_micros());
            }
        }
    }
}

#[test]
fn models_match_windows() {
    let mut timing = WindowsTestTime::new("models_match_windows");
    let mut bad = Vec::new();
    let mut gaps = case_reach::Gaps::default();
    // (KIKIZAKE_SUITES=a,b: only those, as cargo mutants of one model wants)
    let only = std::env::var("KIKIZAKE_SUITES").ok();
    let dir = std::env::var_os("KIKIZAKE_GOLDEN").map(PathBuf::from).unwrap_or_else(|| root().join("golden"));
    if let Some(filter) = &only {
        assert!(filter.split(',').all(|s| generators::SUITES.contains(&s)), "unknown suite in {filter}");
    }
    let selected: Vec<_> = only.as_deref().map_or_else(|| generators::SUITES.to_vec(), |s| s.split(',').collect());
    if let Err(e) = kikizake::trace::verify_sources(&dir, &selected) {
        bad.push(e.to_string());
    }
    for s in generators::SUITES {
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == *s)) {
            continue;
        }
        let input = generators::suite(s).unwrap();
        let cases = case::parse_cases(&input);
        for arch in generators::architectures(&input) {
            timing.attempted += 1;
            let reference = dir.join(format!("{s}-{arch}"));
            let (g, status) = match (std::fs::read_to_string(reference.join("stdout.txt")), std::fs::read_to_string(reference.join("exit"))) {
                (Ok(g), Ok(e)) => match e.trim().parse::<i64>() {
                    Ok(status) => (g, status),
                    Err(e) => {
                        bad.push(format!("{s}-{arch}: exit status: {e}"));
                        continue;
                    }
                },
                (Err(e), _) | (_, Err(e)) => {
                    bad.push(format!("{s}-{arch}: {e}"));
                    continue;
                }
            };
            let phase = std::time::Instant::now();
            let want = model::ModelContext::recorded(arch, &g).evaluate(|| model::run(s, &cases));
            timing.evaluation.record(s, arch, phase);
            // (every suite is compared to the end: a stop here would hide the differences after it)
            let phase = std::time::Instant::now();
            let mut modeled = case::parse_output(&want);
            let recorded = case::parse_output(&g);
            timing.output_parse.record(s, arch, phase);
            let phase = std::time::Instant::now();
            if alternate_spill_exit(s, arch, status, &modeled, &recorded) {
                modeled.done = recorded.done;
            }
            if modeled.done != (status == 0) {
                bad.push(format!("{s}-{arch}: the model's end (done or not) is not Windows' exit {status}"));
            }
            // These suites have deterministic, fully modeled output on their recorded architectures.
            // A wildcard, missing result or newly unmodeled case must fail this comparison.
            if matches!(*s, "ntstr" | "ntcase" | "glstipple" | "d2d" | "d2dmatrix" | "d2dhugecurve" | "d2dgradientmap" | "d2droundturn" | "d2doutlinehollow" | "d2dwidenworld" | "d2dwidenstyle" | "d2dwidendash" | "d2dwidendashcurve" | "d3d7" | "d3d7dev" | "d3d7wide" | "d3d7rowspill" | "d3d7rampclip" | "d3d7shade" | "dsound" | "dcomp" | "xaudio2" | "wicapi")
                && (status != 0 || !want.lines().eq(g.lines()))
            {
                bad.push(format!("{s}-{arch}: expected a successful recording and exact output for every operation"));
            }
            if *s == "d2dgradientmap" {
                let pixels = |name: &str, size: usize| {
                    let (_, lines) = recorded.cases.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("missing {name} on {arch}"));
                    let header = format!("px 0 {size} {size} 32");
                    let first_row = lines.iter().position(|line| *line == header)
                        .unwrap_or_else(|| panic!("missing {size}x{size} gradient pixels for {name} on {arch}")) + 1;
                    &lines[first_row..first_row + size]
                };
                assert_eq!(recorded.cases.iter().filter(|(name, _)| name.starts_with("linear-brush-")).count(), 279,
                    "{s}-{arch} linear brush recordings");
                for (floor, samples) in [(0, [0, 0, 1]), (42, [42, 42, 43]), (127, [127, 128, 128]),
                    (128, [128, 128, 129]), (254, [254, 254, 254])] {
                    for (phase, alpha) in pairs::zip_eq(["before", "at", "after"], samples) {
                        let name = format!("linear-brush-opacity-step-{floor}-{phase}");
                        let row = format!("{alpha:02x}").repeat(8);
                        assert_eq!(pixels(&name, 2), [row.as_str(), row.as_str()], "{s}-{arch} {name}");
                    }
                }
                for extend in ["clamp", "wrap", "mirror"] {
                    for (name, changes) in [
                        ("inside", [false, false]),
                        ("rim", [false, true]),
                        ("outside-left", [true, false]),
                        ("outside-up", [true, true]),
                        ("outside-diagonal", [false, true]),
                        ("outside-diagonal-reverse", [true, false]),
                    ] {
                        let focus = |phase| {
                            let rows = pixels(&format!("radial-focus-pixel-{extend}-{name}-{phase}"), 5);
                            &rows[2].as_bytes()[16..24]
                        };
                        assert_eq!([focus("plus") != focus("center"), focus("minus") != focus("center")],
                            changes, "{s}-{arch} {extend} {name}");
                        if name == "outside-up" {
                            assert_eq!(focus("plus"), focus("minus"), "{s}-{arch} {extend} {name}");
                        }
                    }
                }
                for (family, mirror_changes) in [("positive-axis", false), ("negative-axis", true)] {
                    for (extend, changes) in [("clamp", false), ("wrap", true), ("mirror", mirror_changes)] {
                        let name = format!("radial-tangent-{family}-{extend}");
                        assert_eq!(pixels(&format!("{name}-inside-1"), 8) != pixels(&format!("{name}-edge"), 8),
                            changes, "{s}-{arch} {name}");
                    }
                }
                // Compare each pair after reversing the four pixels in each row.
                for (extend, inside_differences) in [("wrap", 12), ("mirror", 6)] {
                    for (side, differences) in [("inside-1", inside_differences), ("edge", 0), ("outside-1", 0)] {
                        let mut count = 0;
                        for x in 0..4 {
                            for y in 0..4 {
                                let base = format!("radial-focal-reflection-{extend}-{side}");
                                let left = pixels(&format!("{base}-left-{x}-{y}"), 4);
                                let right = pixels(&format!("{base}-right-{x}-{y}"), 4);
                                let same = pairs::zip_eq(left, right).all(|(l, r)| {
                                    l.as_bytes().chunks_exact(8).eq(r.as_bytes().chunks_exact(8).rev())
                                });
                                count += usize::from(!same);
                            }
                        }
                        assert_eq!(count, differences, "{s}-{arch} {extend} {side}");
                    }
                }
                for shape in ["rect", "ellipse"] {
                    for aa in ["aliased", "per"] {
                        for phase in ["quarter", "three-quarters"] {
                            for background in ["clear", "color"] {
                                let name = format!("gradient-constant-opacity-{shape}-{aa}-{phase}-{background}");
                                let read = |kind, count| pixels(&format!("{name}-{kind}-{count}"), 6);
                                let linear = read("lin", "one");
                                let radial = read("rad", "one");
                                assert_eq!(linear, read("lin", "two"), "{s}-{arch} {name} linear");
                                assert_eq!(radial, read("rad", "two"), "{s}-{arch} {name} radial");
                                assert_eq!(linear == radial, shape == "ellipse", "{s}-{arch} {name}");
                            }
                        }
                    }
                }
                for ext in ["clamp", "wrap", "mirror"] {
                    for alpha in ["full", "partial"] {
                        let mapped = |name| pixels(&format!("radial-infinite-map-{name}-{ext}-{alpha}"), 5);
                        let first = mapped("first");
                        for name in ["horizontal-overflow", "vertical-overflow", "translation-overflow", "shear-overflow"] {
                            assert_eq!(mapped(name), first, "{s}-{arch} {name} {ext} {alpha}");
                        }
                        for name in ["horizontal-finite", "vertical-finite"] {
                            assert_eq!(mapped(name) == first, ext != "clamp", "{s}-{arch} {name} {ext} {alpha}");
                        }
                        assert_ne!(mapped("translation-finite"), first, "{s}-{arch} {ext} {alpha}");
                        assert_ne!(mapped("shear-finite"), first, "{s}-{arch} {ext} {alpha}");
                        for axis in ["x", "y"] {
                            let read = |phase| pixels(&format!("radial-invalid-focus-add-{axis}-{phase}-{ext}-{alpha}"), 5);
                            let zero = read("zero");
                            assert_eq!(read("tie"), zero, "{s}-{arch} {axis} {ext} {alpha}");
                            assert_eq!(read("overflow"), zero, "{s}-{arch} {axis} {ext} {alpha}");
                            assert_eq!(read("finite") == zero, ext == "clamp", "{s}-{arch} {axis} {ext} {alpha}");
                        }
                        let read = |phase| pixels(&format!("radial-invalid-focus-products-{phase}-{ext}-{alpha}"), 5);
                        assert_eq!(read("opposite"), read("zero"), "{s}-{arch} {ext} {alpha}");
                        assert_ne!(read("infinity"), read("zero"), "{s}-{arch} {ext} {alpha}");
                    }
                }
                for texels in [4, 32, 1024] {
                    for ext in ["clamp", "wrap", "mirror"] {
                        for axis in ["x-radius", "y-brush"] {
                            let name = format!("radial-inverse-reciprocal-{texels}-{ext}-{axis}");
                            let read = |phase| pixels(&format!("{name}-{phase}"), 5);
                            let collapsed = read("zero");
                            assert_eq!(read("below"), collapsed, "{s}-{arch} {name}");
                            assert_eq!(read("edge"), collapsed, "{s}-{arch} {name}");
                            assert_eq!(read("above") == collapsed, ext == "clamp", "{s}-{arch} {name}");
                        }
                    }
                }
                for texels in [4, 16, 256, 1024] {
                    for ext in ["clamp", "wrap", "mirror"] {
                        let name = format!("radial-sample-range-{texels}-{ext}");
                        let first = (ext != "clamp").then(|| &pixels(&format!("{name}-first"), 5)[2][16..24]);
                        for axis in ["x", "y"] {
                            for (direction, beyond, within) in [("negative", 4, 1), ("positive", 0, 3)] {
                                let name = format!("{name}-{axis}-{direction}");
                                let rows = pixels(&name, 5);
                                let at = |i: usize| {
                                    if axis == "x" { &rows[2][i * 8..(i + 1) * 8] } else { &rows[i][16..24] }
                                };
                                if let Some(first) = first {
                                    assert_eq!(at(beyond), first, "{s}-{arch} {name}");
                                    assert_ne!(at(within), first, "{s}-{arch} {name}");
                                } else {
                                    assert!(rows.iter().all(|row| row.as_bytes().chunks_exact(8).all(|pixel| pixel == b"e911d3ff")), "{s}-{arch} {name}");
                                }
                            }
                        }
                    }
                }
                for radii in ["wide", "tall"] {
                    for (axis, first, second) in [("x", (1, 4), (4, 1)), ("y", (4, 1), (1, 4))] {
                        for (phase, low, high) in [("before", "ced429ff", "cfd529ff"), ("after", "cfd529ff", "ced429ff")] {
                            let name = format!("radial-center-step-{radii}-{axis}-{phase}");
                            let center = pixels(&format!("{name}-center"), 6);
                            assert_eq!(pixels(&format!("{name}-brush"), 6), center, "{s}-{arch} {name}");
                            let at = |x: usize, y: usize| &center[y][x * 8..(x + 1) * 8];
                            assert_eq!([at(1, 1), at(first.0, first.1), at(second.0, second.1), at(4, 4)],
                                [low, low, high, high], "{s}-{arch} {name}");
                        }
                    }
                }
                for extend in ["clamp", "wrap", "mirror"] {
                    for alpha in ["full", "partial"] {
                        let read = |name| pixels(&format!("radial-inverse-overflow-{name}-{extend}-{alpha}"), 4);
                        let constant = read("zero-radius");
                        for name in ["shear", "focus", "thin", "center-at"] {
                            assert_eq!(read(name), constant, "{s}-{arch} {name} {extend} {alpha}");
                        }
                        assert_ne!(read("infinite-determinant"), constant, "{s}-{arch} {extend} {alpha}");
                        assert_eq!(read("center-below") == constant, extend != "clamp",
                            "{s}-{arch} center-below {extend} {alpha}");
                    }
                }
            }
            if *s == "opengl" {
                let font_cases = recorded.cases.iter().filter(|(name, _)| name.starts_with("wgl-dib-font-"));
                assert_eq!(font_cases.clone().count(), 66, "{s}-{arch}: DIB font recordings");
                for (name, lines) in font_cases {
                    assert_eq!(modeled.cases.iter().find(|(n, _)| n == name).map(|(_, out)| out), Some(lines),
                        "{s}-{arch} {name}");
                }
                for name in [
                    "gap-light-0", "gap-eval-0",
                    "gap-select-0", "gap-select-1", "gap-select-2",
                    "gap-select-3", "gap-select-4", "gap-select-5",
                    "selection-depth-near", "selection-depth-interior", "selection-depth-far",
                    "selection-depth-partial-header", "selection-depth-partial-second", "selection-depth-exact",
                    "feedback-topology-triangles", "feedback-topology-triangle-strip",
                    "feedback-topology-triangle-fan", "feedback-topology-quads",
                    "feedback-topology-quad-strip", "feedback-topology-polygon",
                ] {
                    let expected = recorded.cases.iter().find(|(n, _)| n == name)
                        .unwrap_or_else(|| panic!("missing {name} Windows recording on {arch}"));
                    let actual = modeled.cases.iter().find(|(n, _)| n == name);
                    if name.starts_with("feedback-topology-") {
                        let (_, lines) = actual.expect("missing modeled polygon feedback");
                        let (ctx, feedback) = lines.split_first().expect("missing modeled context");
                        let (reference_ctx, reference_feedback) = expected.1.split_first().expect("missing reference context");
                        // Pixel format numbers depend on the installed display driver.
                        assert!(ctx.starts_with("glctx ok ") && reference_ctx.starts_with("glctx ok "));
                        assert_eq!(feedback, reference_feedback, "{name} on {arch}-bit Windows");
                    } else {
                        assert_eq!(actual, Some(expected), "{name} on {arch}-bit Windows");
                    }
                }
            }
            if *s == "d2dlimits" {
                let exact = |(name, _): &&(String, Vec<String>)| !name.starts_with("opacity-mask-filtered-")
                    && !matches!(name.as_str(), "fill-gradient-overflow-fitted-linear" | "fill-gradient-overflow-fitted-radial");
                if !modeled.cases.iter().filter(exact).eq(recorded.cases.iter().filter(exact)) {
                    bad.push(format!("{s}-{arch}: expected exact output outside filtered opacity-mask cases"));
                }
                let cases = recorded.cases.iter().filter(|(name, _)| name.starts_with("shared-vertex-sinks-"));
                assert_eq!(cases.clone().count(), 6, "{s}-{arch} shared vertex recordings");
                for reference in cases {
                    let name = &reference.0;
                    assert_eq!(modeled.cases.iter().find(|(n, _)| n == name), Some(reference), "{s}-{arch} {name}");
                }
            }
            if *s == "d2dlimits" {
                let (expected, actual) = (&recorded, &modeled);
                check_tess_workspace(arch, expected, actual);
                check_tess_centered_pentagons(arch, expected, actual);
                check_tess_centered_tolerance_floor(arch, expected, actual);
                check_tess_centered_curvature_bounds(arch, expected, actual);
                check_tess_centered_vertices(arch, expected, actual);
                check_tess_joined_peak_returns(arch, expected, actual);
                check_tess_exact_band_splits(arch, expected, actual);
                check_tess_tied_band_splits(arch, expected, actual);
                check_tess_boundary_exchanges(arch, expected, actual);
                check_tess_centered_vertex_bits(arch, expected, actual);
                check_tess_hollow_workspace(arch, expected, actual);
                check_tess_hollow_lines(arch, expected, actual);
                check_bitmap_affine_opacity(arch, expected, actual);
                check_bitmap_weight_rounding(arch, expected, actual);
                check_bitmap_default_destination(arch, expected, actual);
                let opacity_masks = expected.cases.iter().filter(|(name, _)| {
                    (name.starts_with("opacity-mask-") && !name.starts_with("opacity-mask-filtered-")) || name.starts_with("a8-mask-")
                });
                assert_eq!(opacity_masks.clone().count(), 137, "d2dlimits-{arch}: opacity mask recordings");
                for reference in opacity_masks {
                    let name = &reference.0;
                    assert_eq!(actual.cases.iter().find(|(n, _)| n == name), Some(reference), "{s}-{arch} {name}");
                }
                for name in [
                    "opacity-mask-filtered-other-extent-x-3",
                    "opacity-mask-filtered-other-extent-y-3",
                    "opacity-mask-filtered-a8-row-width-9",
                    "opacity-mask-filtered-a8-row-width-12",
                    "opacity-mask-filtered-a8-row-width-13",
                    "opacity-mask-filtered-finer-axis-clipped",
                    "opacity-mask-filtered-finer-axis-a8-exchanged",
                    "opacity-mask-filtered-finer-axis-bgra-reflected",
                    "opacity-mask-filtered-finer-axis-bgra-scaled",
                    "opacity-mask-filtered-constant-axis-constant-y",
                    "opacity-mask-filtered-constant-axis-alpha-only",
                    "opacity-mask-filtered-constant-axis-a8-exchanged",
                    "opacity-mask-filtered-constant-axis-affine-a8",
                    "opacity-mask-filtered-constant-axis-affine-bgra",
                    "opacity-mask-filtered-constant-axis-affine-two-axis",
                    "opacity-mask-filtered-visible-affine-bgra-mixed",
                    "opacity-mask-filtered-visible-affine-bgra-reflected",
                    "opacity-mask-filtered-visible-affine-a8-mixed",
                    "opacity-mask-filtered-visible-affine-a8-shear",
                    "opacity-mask-filtered-affine-mixed-dpi-a8-reflected-crop",
                    "opacity-mask-filtered-affine-mixed-dpi-bgra-mixed-target-bitmap",
                    "opacity-mask-filtered-affine-mixed-dpi-a8-custom-bitmap",
                    "opacity-mask-filtered-affine-mixed-dpi-a8-clipped-shear",
                    "opacity-mask-filtered-affine-fractional-scale-a8-cropped-shear",
                    "opacity-mask-filtered-affine-fractional-scale-a8-full-mixed",
                    "opacity-mask-filtered-affine-fractional-scale-bgra-cropped-mixed",
                    "opacity-mask-filtered-affine-fractional-scale-bgra-full-reflected",
                    "opacity-mask-filtered-non-power-of-two",
                    "opacity-mask-filtered-visible-ratio-a8-reflected-anisotropic-dpi",
                    "opacity-mask-filtered-visible-ratio-bgra-scaled-axes",
                    "opacity-mask-filtered-visible-ratio-a8-quarter-turn-anisotropic-dpi",
                    "opacity-mask-filtered-visible-ratio-bgra-quarter-turn-scaled",
                    "opacity-mask-filtered-visible-affine-ratio-a8-shear",
                    "opacity-mask-filtered-visible-affine-ratio-bgra-reflected-shear",
                    "opacity-mask-filtered-visible-affine-ratio-bgra-target-dpi",
                    "opacity-mask-filtered-visible-affine-ratio-a8-bitmap-dpi-reflected",
                    "opacity-mask-filtered-clamped-phase-reflected-a8-first-column",
                    "opacity-mask-filtered-clamped-phase-reflected-bgra-first-row",
                    "opacity-mask-filtered-clamped-phase-scaled-bgra-last-column",
                    "opacity-mask-filtered-clamped-phase-quantized-bgra-first-row",
                    "opacity-mask-filtered-clipped-phase-stripe-aliased",
                    "opacity-mask-filtered-clipped-phase-affine-aliased",
                    "opacity-mask-filtered-clipped-phase-affine-antialiased",
                    "opacity-mask-filtered-clipped-phase-affine-nested",
                    "opacity-mask-filtered-equal-taps-affine-a8",
                    "opacity-mask-filtered-equal-taps-axis-a8",
                    "opacity-mask-filtered-equal-taps-affine-bgra",
                    "opacity-mask-filtered-equal-taps-axis-bgra",
                    "opacity-mask-filtered-color-bounds-rotated-bgra",
                    "opacity-mask-filtered-color-bounds-exchanged-a8",
                    "opacity-mask-filtered-color-bounds-affine-mixed-dpi",
                    "opacity-mask-filtered-color-bounds-affine-opaque-brush",
                    "opacity-mask-filtered-color-bounds-affine-colored-brush",
                    "opacity-mask-filtered-a8-bounds-reflected-crop",
                    "opacity-mask-filtered-a8-bounds-rotated-bgra-source",
                    "opacity-mask-filtered-a8-bounds-exchanged-a8-source",
                    "opacity-mask-filtered-a8-bounds-affine-mixed-dpi",
                    "opacity-mask-filtered-a8-precision-reflected-crop",
                    "opacity-mask-filtered-a8-precision-scaled-stripes",
                    "opacity-mask-filtered-a8-precision-affine-mixed-dpi",
                    "opacity-mask-filtered-transparent-brush-bgra",
                    "opacity-mask-filtered-transparent-brush-a8",
                    "opacity-mask-filtered-transparent-brush-bgra-per-primitive",
                    "opacity-mask-filtered-transparent-brush-a8-per-primitive",
                    "opacity-mask-filtered-axis-nearest-boundary-control",
                    "opacity-mask-filtered-fine-scale-near-boundary-8",
                    "opacity-mask-filtered-fine-scale-near-boundary-16",
                    "opacity-mask-filtered-custom-dpi-near-boundary-control",
                    "opacity-mask-filtered-equal-taps-different-tap-control",
                    "opacity-mask-filtered-a8-bounds-cutoff-control",
                    "opacity-mask-filtered-a8-precision-cutoff-control",
                    "opacity-mask-filtered-visible-axis-boundary-control",
                    "opacity-mask-filtered-finer-axis-boundary-control",
                    "opacity-mask-filtered-constant-axis-both-vary-control",
                    "opacity-mask-filtered-constant-axis-sample-boundary-control",
                    "opacity-mask-filtered-quarter-tie",
                    "opacity-mask-filtered-dpi-phase-quarter-turn-horizontal",
                    "opacity-mask-filtered-dpi-phase-reflection-horizontal",
                    "opacity-mask-filtered-dpi-phase-reflection-vertical",
                    "opacity-mask-filtered-dpi-phase-default-destination",
                    "opacity-mask-filtered-dpi-phase-anisotropic-target",
                    "opacity-mask-filtered-dpi-phase-bgra-default-rectangles",
                    "opacity-mask-filtered-dpi-phase-bgra-quarter-turn",
                    "opacity-mask-filtered-dpi-phase-reflected-crop",
                ] {
                    let reference = expected.cases.iter().find(|(n, _)| n == name)
                        .expect("missing Windows recording of a fine opacity-mask scale");
                    assert_eq!(actual.cases.iter().find(|(n, _)| n == name), Some(reference), "{s}-{arch} {name}");
                }
                for boundary in [
                    "opacity-mask-filtered-affine-boundary-control",
                    "opacity-mask-filtered-affine-nearest-boundary-control",
                    "opacity-mask-filtered-color-bounds-cutoff-control",
                ] {
                    let reference = expected.cases.iter().find(|(name, _)| name == boundary)
                        .expect("missing Windows recording at the opacity-mask weight boundary");
                    let model = actual.cases.iter().find(|(name, _)| name == boundary)
                        .expect("missing model output at the opacity-mask weight boundary");
                    assert_eq!(model, reference, "{s}-{arch} {boundary}");
                }
                for boundary in [
                    "opacity-mask-filtered-visible-affine-bgra-wider-control",
                    "opacity-mask-filtered-affine-mixed-dpi-outside-dpi-grid-control",
                    "opacity-mask-filtered-affine-fractional-scale-off-grid-control",
                ] {
                    assert!(expected.cases.iter().any(|(name, _)| name == boundary), "{s}-{arch} {boundary}");
                    let reference = expected.cases.iter().find(|(name, _)| name == boundary).unwrap();
                    let model = actual.cases.iter().find(|(name, _)| name == boundary)
                        .expect("missing model output for the expanded opacity-mask target");
                    assert_eq!(model, reference, "{s}-{arch} {boundary}");
                }
                check_target_dpi_drawing(arch, expected, actual);
                check_draw_line_boundaries(arch, expected, actual);
                check_target_rectangle_boundaries(arch, expected, actual);
                for (prefix, count) in [
                    ("bitmap-memory-", 9),
                    ("bitmap-target-", 14),
                    ("bitmap-dpi-", 13),
                    ("bitmap-alpha-", 21),
                    ("bitmap-wic-", 20),
                    ("compatible-target-", 26),
                    ("compatible-session-", 22),
                ] {
                    let bitmap_updates = expected.cases.iter().filter(|(name, _)| name.starts_with(prefix));
                    assert_eq!(bitmap_updates.clone().count(), count, "d2dlimits-{arch}: {prefix} recordings");
                    for reference in bitmap_updates {
                        let name = &reference.0;
                        assert_eq!(actual.cases.iter().find(|(n, _)| n == name), Some(reference), "{s}-{arch} {name}");
                    }
                }
                let mut context = model::ModelContext::recorded(arch, &g);
                context.fitted = model::Fitted::Answered;
                for name in ["fill-gradient-overflow-fitted-linear", "fill-gradient-overflow-fitted-radial"] {
                    let probe = cases.iter().find(|c| c.name == name).unwrap();
                    let reference = expected.cases.iter().find(|(n, _)| n == name).unwrap();
                    let strict = actual.cases.iter().find(|(n, _)| n == name).unwrap();
                    assert_eq!(strict, reference, "{s}-{arch} {name}");
                    let fitted = context.evaluate(|| model::run_case(probe)).unwrap();
                    assert_eq!(fitted, reference.1, "{s}-{arch} {name}");
                }
                check_opacity_mask_dpi_crop(&cases, expected, actual, &context);
                check_opacity_mask_quarter_stripes(&cases, expected, actual, &context);
                let fitted_masks = cases.iter().filter(|c| {
                    c.name.starts_with("opacity-mask-filtered-other-extent-")
                        || c.name.starts_with("opacity-mask-filtered-a8-row-width-")
                        || c.name.starts_with("opacity-mask-filtered-fraction-")
                        || c.name.starts_with("opacity-mask-filtered-dpi-phase-")
                });
                assert_eq!(fitted_masks.clone().count(), 23, "d2dlimits-{arch}: opacity sampling recordings");
                for probe in fitted_masks {
                    let reference = expected.cases.iter().find(|(name, _)| *name == probe.name).unwrap();
                    let actual = context.evaluate(|| model::run_case(probe)).unwrap();
                    assert_eq!(actual, reference.1, "{s}-{arch} {}", probe.name);
                }
                let cubic_paths = expected.cases.iter().filter(|(name, _)| name.starts_with("cubic-path-"));
                assert_eq!(cubic_paths.clone().count(), 43, "{s}-{arch}: cubic path recordings");
                for reference in cubic_paths {
                    let name = &reference.0;
                    assert_eq!(actual.cases.iter().find(|(n, _)| n == name), Some(reference), "{s}-{arch} {name}");
                }
                let mixed_combine = |name: &str| {
                    expected.cases.iter().find(|(n, _)| n == name).expect("missing mixed-axis Combine recording")
                };
                let pairs = expected.cases.iter().filter(|(name, _)| {
                    name.starts_with("combine-centered-mixed-") && name.ends_with("-union")
                });
                assert_eq!(pairs.clone().count(), 12, "{s}-{arch}: same-ellipse Combine pairs");
                for (union, output) in pairs {
                    let base = union.strip_suffix("-union").unwrap();
                    assert_eq!(output, &mixed_combine(&format!("{base}-intersect")).1, "{s}-{arch} {base}");
                }
                assert_eq!(mixed_combine("combine-centered-split-exchanged-axis").1,
                    mixed_combine("combine-centered-split-exchanged-axis-intersect").1, "{s}-{arch}");
                // Reversing the steep projection changes how many cubic spans survive.
                for (direction, cubics) in [("rising", 10), ("falling", 9)] {
                    let name = format!("combine-centered-mixed-split-steep-{direction}-union");
                    let sink = mixed_combine(&name).1.iter().find(|line| line.starts_with("combine ")).unwrap();
                    assert_eq!(sink.split_whitespace().filter(|&token| token == "C").count(), cubics, "{s}-{arch} {name}");
                }
                let layer_case = |name: &str| name.starts_with("layer-content-") || name.starts_with("layer-frame-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| layer_case(name)).count(),
                    16, "{s}-{arch}: layer bounds and frame recordings");
                let large_layer = |name: &str| name.starts_with("layer-span-") || name.starts_with("layer-scan-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| large_layer(name)).count(),
                    30, "{s}-{arch}: unbounded bounds and wide straight mask recordings");
                let infinite_layer = |name: &str| name.starts_with("layer-infinite-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| infinite_layer(name)).count(),
                    30, "{s}-{arch}: bounded infinite layers and their replacement pixels");
                let copy_layer = |name: &str| name.starts_with("layer-finite-copy-");
                let finite_layer = |name: &str| name.starts_with("layer-finite-") && !copy_layer(name);
                assert_eq!(expected.cases.iter().filter(|(name, _)| finite_layer(name)).count(),
                    34, "{s}-{arch}: finite rectangular layers and fixed rasterizer bounds");
                let cut_layer = |name: &str| name.starts_with("layer-cut-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| cut_layer(name)).count(),
                    20, "{s}-{arch}: polygon and rectangle mask strip cuts");
                let incomplete_layer = |name: &str| name.starts_with("layer-incomplete-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| incomplete_layer(name)).count(),
                    12, "{s}-{arch}: layer bounds after incomplete mask cuts");
                assert_eq!(expected.cases.iter().filter(|(name, _)| copy_layer(name)).count(),
                    61, "{s}-{arch}: layer copies after finite mask scan overflow");
                let layer_rounding = |name: &str| name.starts_with("layer-rounding-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| layer_rounding(name)).count(),
                    5, "{s}-{arch}: layer opacity, coverage and background rounding");
                let solid_layer_brush = |name: &str| name.starts_with("layer-solid-opacity-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| solid_layer_brush(name)).count(),
                    25, "{s}-{arch}: solid layer opacity brush recordings");
                let view_case = |name: &str| name.starts_with("layer-view-") || name.starts_with("clip-view-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| view_case(name)).count(),
                    20, "{s}-{arch}: raw layer and clip recordings");
                let strip_case = |name: &str| name.starts_with("clip-strip-");
                assert_eq!(expected.cases.iter().filter(|(name, _)| strip_case(name)).count(),
                    29, "{s}-{arch}: fractional and collapsed clip strip recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("curve-diagonal-replay-")).count(),
                    6, "{s}-{arch}: clipped diagonal replay recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("tess-number-")).count(),
                    102, "{s}-{arch}: Tessellate number validation recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("simp-number-")).count(),
                    116, "{s}-{arch}: Simplify nonfinite geometry and transform recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("outline-number-")).count(),
                    102, "{s}-{arch}: Outline and CombineWithGeometry number validation recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("widen-number-")).count(),
                    113, "{s}-{arch}: Widen number validation and rectangle ordering recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-number-")).count(),
                    204, "{s}-{arch}: DrawGeometry number validation and recovery recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-target-")).count(),
                    72, "{s}-{arch}: DrawGeometry nonfinite target transform recordings");
                let primitive_strokes = expected.cases.iter().filter(|(name, _)| name.starts_with("draw-primitive-"));
                let styled_count = primitive_strokes.clone().filter(|(name, _)| name.starts_with("draw-primitive-style-")).count();
                assert_eq!(styled_count, 26, "{s}-{arch}: styled DrawEllipse and DrawRoundedRectangle recordings");
                assert_eq!(primitive_strokes.count() - styled_count, 16,
                    "{s}-{arch}: default DrawEllipse and DrawRoundedRectangle recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-rect-style-")).count(),
                    29, "{s}-{arch}: styled DrawRectangle recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("short-rectangle-dash-")).count(),
                    22, "{s}-{arch}: short rectangle dash recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("point-rectangle-dash-")).count(),
                    31, "{s}-{arch}: point rectangle dash recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("transformed-point-dash-")).count(),
                    24, "{s}-{arch}: transformed point rectangle dash recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("line-rectangle-dash-")).count(),
                    34, "{s}-{arch}: collapsed rectangle dash recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("implicit-rectangle-widen-")).count(),
                    34, "{s}-{arch}: collapsed rectangle widening recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("reflected-rectangle-dash-")).count(),
                    20, "{s}-{arch}: reflected collapsed rectangle dash recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("line-dash-seam-")).count(),
                    39, "{s}-{arch}: linear contour dash seam recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("curve-dash-seam-")).count(),
                    24, "{s}-{arch}: curve dash seam recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("fill-wide-triangle-")).count(),
                    18, "{s}-{arch}: wide triangle strip recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-wide-stroke-guard-")).count(),
                    19, "{s}-{arch}: finite strip recordings for wide strokes");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-wide-stroke-overflow-")).count(),
                    24, "{s}-{arch}: wide stroke overflow and contracted transform recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("widen-short-cubic-")).count(),
                    21, "{s}-{arch}: short cubic sink recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-short-cubic-")).count(),
                    10, "{s}-{arch}: short cubic stroke recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("widen-returning-dash-")).count(),
                    15, "{s}-{arch}: returning cubic dash outlines");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-returning-dash-")).count(),
                    8, "{s}-{arch}: returning cubic dash pixels");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("widen-stationary-seam-")).count(),
                    12, "{s}-{arch}: stationary seam dash outlines");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-stationary-seam-")).count(),
                    4, "{s}-{arch}: stationary seam dash pixels");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("widen-stationary-tail-")).count(),
                    5, "{s}-{arch}: stationary seam joins after skipped segments");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("widen-returning-terminal-")).count(),
                    18, "{s}-{arch}: returning cubic terminal dash outlines");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-returning-terminal-")).count(),
                    7, "{s}-{arch}: returning cubic terminal dash pixels");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("widen-leading-dash-boundary-")).count(),
                    18, "{s}-{arch}: leading stationary dash outlines");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("draw-leading-dash-boundary-")).count(),
                    4, "{s}-{arch}: leading stationary dash pixels");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("fill-mesh-")).count(),
                    58, "{s}-{arch}: mesh recordings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("fill-primitive-")).count(),
                    29, "{s}-{arch}: primitive fill recordings");
                let pixels = |name: &str| {
                    let (_, lines) = expected.cases.iter().find(|(n, _)| n == name).expect("missing diagonal recording");
                    let i = lines.iter().position(|line| line == "px 0 8 8 32").expect("missing diagonal pixels");
                    assert_eq!(lines.get(i.wrapping_sub(1)).map(String::as_str), Some("end 00000000"));
                    &lines[i + 1..]
                };
                let nan_guard_cases = expected.cases.iter().filter(|(name, _)| name.starts_with("fill-triangle-nan-guard-"));
                assert_eq!(nan_guard_cases.clone().count(), 16, "{s}-{arch}: triangle NaN guard recordings");
                for (name, _) in nan_guard_cases {
                    let rows = pixels(name);
                    assert!(rows[0].starts_with("c58117ff"), "{s}-{arch} {name}: later draw survives");
                    let empty = rows[0][8..].bytes().chain(rows[1..].iter().flat_map(|row| row.bytes())).all(|byte| byte == b'0');
                    assert_eq!(empty, !name.starts_with("fill-triangle-nan-guard-control-"), "{s}-{arch} {name}: fill coverage");
                }
                let falling_sample = |name, aa| pixels(&format!("fill-wide-diagonal-band-falling-sample-{name}-{aa}"));
                for aa in ["aliased", "per"] {
                    let lower = falling_sample("lower-edge", aa);
                    assert_eq!(lower, falling_sample("reversed-winding", aa), "{s}-{arch} {aa}");
                    assert_eq!(lower, falling_sample("rounded", aa), "{s}-{arch} {aa}");
                }
                for aa in ["aliased", "per"] {
                    for order in ["first", "last", "hollow"] {
                        let read = |range| pixels(&format!("fill-wide-diagonal-product-compound-{range}-{order}-{aa}"));
                        let product = read("product");
                        assert_eq!(product, read("span"), "{s}-{arch} {order} {aa}");
                        assert_eq!(product == read("finite"), order == "hollow", "{s}-{arch} {order} {aa}");
                    }
                }
                assert_ne!(falling_sample("lower-edge", "per"), falling_sample("one-eighth-shift", "per"), "{s}-{arch}");
                for (name, lit) in [("lower-edge", 5), ("upper-edge", 0)] {
                    let white = falling_sample(name, "aliased").iter().flat_map(|row| row.as_bytes().chunks_exact(8))
                        .filter(|&pixel| pixel == b"ffffffff").count();
                    assert_eq!(white, lit, "{s}-{arch} {name}");
                }
                let anchor_pixels = |band, position, winding| {
                    pixels(&format!("curve-diagonal-anchor-{band}-{position}-{winding}"))
                };
                for (band, row_changes) in [
                    ("aliased-tie", [[0, 0], [1, 1], [0, 2], [0, 0]]),
                    ("aliased-clear", [[0, 0]; 4]),
                    ("per-tie", [[0, 0], [1, 1], [3, 0], [0, 0]]),
                ] {
                    for (position, masks) in pairs::zip_eq(["above", "entering", "inside", "below"], row_changes) {
                        for (winding, mask) in pairs::zip_eq(["forward", "reverse"], masks) {
                            let rows = anchor_pixels(band, position, winding);
                            assert_eq!(rows.len(), 8);
                            // Compare consecutive rows one column apart on the same diagonal.
                            let changes = rows.windows(2).enumerate().fold(0_u8, |mask, (i, pair)| {
                                mask | (u8::from(pair[0].as_bytes()[..56] != pair[1].as_bytes()[8..]) << i)
                            });
                            assert_eq!(changes, mask, "{s}-{arch} {band} {position} {winding}");
                        }
                    }
                }
                for (band, winding) in [("aliased-tie", "reverse"), ("per-tie", "forward")] {
                    assert_eq!(anchor_pixels(band, "inside", winding), anchor_pixels(band, "inside", "rounded"),
                        "{s}-{arch} {band}");
                }
                let replay_pixels = |name| pixels(&format!("curve-diagonal-line-replay-{name}"));
                for (replay, source) in [
                    ("above-forward", "anchor-per-tie-above-forward"),
                    ("above-reverse", "anchor-per-tie-above-reverse"),
                    ("inside-reverse", "anchor-per-tie-inside-reverse"),
                    ("entering", "line-replay-entering-ellipse"),
                    ("entering", "line-replay-entering-rounded"),
                    ("below", "line-replay-below-ellipse"),
                ] {
                    assert_eq!(replay_pixels(replay), pixels(&format!("curve-diagonal-{source}")), "{s}-{arch} {source}");
                }
                assert_eq!(replay_pixels("below"), replay_pixels("below-proportional"), "{s}-{arch}");
                assert_ne!(replay_pixels("below"), replay_pixels("below-equal-short"), "{s}-{arch}");
                for (step, equal) in [(0, false), (2, true), (6, false), (10, true), (13, false), (16, false)] {
                    let name = format!("curve-diagonal-crossing-{step}");
                    let curve = pixels(&format!("{name}-curve"));
                    let chords = pixels(&format!("{name}-chords"));
                    assert_eq!(curve.len(), 8);
                    assert_eq!(chords.len(), 8);
                    assert_eq!(curve == chords, equal, "{s}-{arch} {name}");
                }
                let cubic_contour = |name: &str| {
                    let (_, lines) = expected.cases.iter().find(|(n, _)| n == name).expect("missing cubic sink");
                    let sink = lines.iter().find(|line| line.starts_with("simp ")).expect("missing Simplify result");
                    let mut tokens = sink.split_whitespace();
                    assert_eq!(tokens.find(|&t| t == "B"), Some("B"));
                    fn point<'a>(tokens: &mut std::str::SplitWhitespace<'a>) -> [&'a str; 2] {
                        [tokens.next().unwrap(), tokens.next().unwrap()]
                    }
                    let start = point(&mut tokens);
                    let mut current = start;
                    tokens.next().expect("missing figure begin flag");
                    let mut cubics = Vec::new();
                    loop {
                        match tokens.next() {
                            Some("C") => {
                                let first = point(&mut tokens);
                                let second = point(&mut tokens);
                                let end = point(&mut tokens);
                                cubics.push([current, first, second, end]);
                                current = end;
                            }
                            Some("L") => assert_eq!(point(&mut tokens), current),
                            Some("S") => { tokens.next().expect("missing segment flag"); }
                            Some("E") => break,
                            other => panic!("unexpected sink token {other:?} for {name}"),
                        }
                    }
                    assert_eq!(current, start);
                    assert_eq!(cubics.len(), 4);
                    cubics
                };
                for (name, per_equal, lines_winding) in [
                    ("rise-zero", false, Some("reverse")),
                    ("rise-half", true, None),
                    ("rise-seven-eighths", false, Some("reverse")),
                    ("rise-one", false, Some("reverse")),
                    ("fall-wide", false, Some("forward")),
                ] {
                    let name = format!("curve-diagonal-winding-{name}");
                    let forward = cubic_contour(&format!("{name}-forward-sink"));
                    let mut reversed = cubic_contour(&format!("{name}-reverse-sink"));
                    reversed.reverse();
                    for segment in &mut reversed {
                        segment.reverse();
                    }
                    let offset = reversed.iter().position(|segment| *segment == forward[0])
                        .expect("missing first cubic in reverse contour");
                    reversed.rotate_left(offset);
                    assert_eq!(forward, reversed, "{s}-{arch} {name}-sink");
                    for (aa, equal) in [("aliased", true), ("per", per_equal)] {
                        let a = pixels(&format!("{name}-forward-{aa}"));
                        let b = pixels(&format!("{name}-reverse-{aa}"));
                        assert_eq!(a.len(), 8);
                        assert_eq!(b.len(), 8);
                        assert_eq!(a == b, equal, "{s}-{arch} {name}-{aa}");
                    }
                    if let Some(winding) = lines_winding {
                        assert_eq!(pixels(&format!("{name}-{winding}-lines")),
                            pixels(&format!("{name}-{winding}-per")), "{s}-{arch} {name}-lines");
                    }
                }
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("fill-wide-rect-projected-edges-")).count(),
                    88, "{s}-{arch}: projected rectangle edges and guard clips");
                let projected_cap = |suffix: &str| {
                    let name = format!("fill-wide-rect-projected-edges-right-cap-{suffix}");
                    &expected.cases.iter().find(|(n, _)| n == &name).expect("missing projected cap recording").1
                };
                for aa in ["aliased", "per"] {
                    for rule in ["alt", "wind"] {
                        assert_eq!(projected_cap(&format!("{rule}-{aa}")), projected_cap(&format!("clipped-{rule}-{aa}")),
                            "{s}-{arch}: right cap after bottom guard clipping");
                    }
                }
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("fill-wide-trapezoid-projected-")).count(),
                    50, "{s}-{arch}: projected trapezoid and right guard crossings");
                assert_eq!(expected.cases.iter().filter(|(name, _)| name.starts_with("fill-wide-quadrilateral-projected-")).count(),
                    54, "{s}-{arch}: projected quadrilaterals with sloping ends or far edges");
                for (projection, exponents) in [("shallow", &[38, 42, 46][..]), ("steep", &[38, 46][..])] {
                    for exponent in exponents {
                        let stream = |operation, marker| {
                            let name = format!("centered-ellipse-scale-{projection}-{exponent}-{operation}");
                            let (_, lines) = expected.cases.iter().find(|(n, _)| n == &name).expect("missing scale recording");
                            lines.iter().find_map(|line| line.strip_prefix(marker)).expect("missing sink stream")
                        };
                        let outline = stream("outline", "outline ");
                        assert_eq!(outline, stream("union", "combine "), "{s}-{arch}: {projection}-{exponent} union");
                        assert_eq!(outline, stream("intersect", "combine "), "{s}-{arch}: {projection}-{exponent} intersection");
                    }
                }
                let y_guard_cases = expected.cases.iter().filter(|(name, _)| name.starts_with("fill-wide-contour-y-guard-"));
                assert_eq!(y_guard_cases.clone().count(), 91, "{s}-{arch}: Y guard contour recordings");
                for (name, lines) in y_guard_cases {
                    if let Some(base) = name.strip_suffix("-original") {
                        let clipped = format!("{base}-clipped");
                        let replay = expected.cases.iter().find(|(n, _)| n == &clipped).expect("missing Y guard replay");
                        assert_eq!(lines, &replay.1, "{s}-{arch} {clipped}");
                    }
                }
                for (name, lines) in expected.cases.iter().filter(|(name, _)| {
                    layer_case(name) || large_layer(name) || infinite_layer(name) || finite_layer(name) || cut_layer(name) || incomplete_layer(name) || copy_layer(name) || layer_rounding(name) || solid_layer_brush(name) || view_case(name) || strip_case(name) || name.starts_with("bitmap-src-") || name.starts_with("gradient-") || name.starts_with("workspace-")
                        || name.starts_with("curve-diagonal-")
                        || name.starts_with("fill-wide-diagonal-band-")
                        || name.starts_with("fill-wide-diagonal-product-")
                        || name.starts_with("fill-wide-triangle-")
                        || name.starts_with("fill-triangle-nan-guard-")
                        || name.starts_with("draw-wide-stroke-guard-")
                        || name.starts_with("draw-wide-stroke-overflow-")
                        || name.starts_with("widen-leading-dash-boundary-")
                        || name.starts_with("draw-leading-dash-boundary-")
                        || name.starts_with("fill-mesh-")
                        || name.starts_with("fill-primitive-")
                        || name.starts_with("widen-returning-terminal-")
                        || name.starts_with("draw-returning-terminal-")
                        || name.starts_with("widen-stationary-tail-")
                        || name.starts_with("widen-stationary-seam-")
                        || name.starts_with("draw-stationary-seam-")
                        || name.starts_with("widen-returning-dash-")
                        || name.starts_with("draw-returning-dash-")
                        || name.starts_with("widen-short-cubic-")
                        || name.starts_with("draw-short-cubic-")
                        || name.starts_with("layer-wide-curve-mask-") || name.starts_with("layer-wide-curve-crossing-")
                        || name.starts_with("layer-wide-curve-bounded-")
                        || name.starts_with("layer-wide-curve-content-")
                        || name.starts_with("layer-wide-curve-transform-overflow-") || name.starts_with("layer-wide-curve-device-swapped-")
                        || name.starts_with("layer-wide-curve-device-shear-full-")
                        || name.starts_with("layer-wide-curve-device-shear-x-full-")
                        || name.starts_with("layer-wide-curve-device-shear-x-touching-")
                        || name.starts_with("layer-wide-curve-device-shear-y-touching-")
                        || name.starts_with("bounds-curve-transform-limit-")
                        || name.starts_with("bounds-curve-uniform-infinity-")
                        || name.starts_with("bounds-axis-rectangle-")
                        || name.starts_with("bounds-affine-")
                        || name.starts_with("bounds-ellipse-axis-")
                        || name.starts_with("bounds-attached-nonfinite-")
                        || name.starts_with("bounds-path-transform-")
                        || name.starts_with("bounds-path-extrema-")
                        || name.starts_with("layer-wide-curve-device-shear-bounded-")
                        || name.starts_with("layer-wide-curve-device-shear-x-cut-")
                        || name.starts_with("layer-wide-curve-device-shear-y-no-near-vertex-")
                        || name.starts_with("layer-wide-curve-device-shear-biaxial-overflow-")
                        || name.starts_with("layer-wide-curve-device-shear-biaxial-finite-local-")
                        || name.starts_with("layer-wide-curve-device-shear-device-overflow-")
                        || name.starts_with("layer-wide-curve-device-shear-device-opposed-overflow-")
                        || name.starts_with("layer-wide-curve-device-nonfinite-world-")
                        || name.starts_with("layer-unmasked-nonfinite-world-")
                        || name.starts_with("layer-wide-curve-device-nonfinite-local-ellipse-")
                        || name.starts_with("layer-local-curve-ellipse-")
                        || name.starts_with("layer-local-curve-rounded-")
                        || name.starts_with("layer-path-nan-x-")
                        || name.starts_with("layer-path-staged-x-")
                        || name.starts_with("layer-path-inverse-")
                        || name.starts_with("layer-local-curve-attached-x-")
                        || name == "layer-local-curve-attached-rotated-backing"
                        || name == "layer-local-curve-attached-rotated-composite"
                        || name.starts_with("layer-rounded-exchanged-x-")
                        || name.starts_with("layer-rounded-mixed-inset-")
                        || (name.starts_with("layer-swapped-cubic-") && !name.ends_with("-open"))
                        || name == "layer-local-curve-attached-path-backing"
                        || name == "layer-local-curve-attached-path-composite"
                        || matches!(name.strip_prefix("layer-swapped-cubic-finite-right-raster-mixed-forward-wide-mask-infinite-end-tail-"),
                            Some("y-wide" | "y-at-guard" | "y-past-guard" | "y-cut-clipped" | "y-cut-clipped-backing" | "indeterminate-y-crossing" | "offscreen-empty" | "offscreen-partial" | "offscreen-left-bridge-clipped" | "offscreen-left-bridge-opacity" | "x-guard-interior-positive-overflow-clipped" | "x-guard-interior-positive-overflow-partial" | "x-guard-interior-right-continuation-clipped" | "x-guard-interior-right-continuation-partial" | "x-guard-interior-opposite-overflow" | "x-guard-interior-opposite-overflow-clipped" | "x-guard-interior-one-right-cut" | "x-guard-interior-one-right-cut-clipped" | "x-guard-interior-two-upper-overflows-clipped" | "x-guard-interior-four-overflowed-cuts-inner-join"))
                        || name.starts_with("aliased-grid-tie-")
                        || name.starts_with("tess-number-")
                        || name.starts_with("simp-number-")
                        || name.starts_with("outline-number-") || name.starts_with("outline-shared-trim-")
                        || name == "outline-ellipse-oblique-midpoint"
                        || name == "outline-ellipse-oblique-reversed-tie"
                        || name.starts_with("outline-tied-projection-")
                        || name.starts_with("outline-centered-whole-")
                        || name.starts_with("outline-centered-nested-")
                        || name.starts_with("combine-centered-nested-")
                        || name.starts_with("combine-collinear-segmented-")
                        || name.starts_with("combine-collinear-cubic-sequence-")
                        || name.starts_with("combine-collinear-cubic-leading-")
                        || name.starts_with("combine-collinear-straight-overlap-marker-")
                        || name.starts_with("combine-collinear-straight-overlap-cubic-entry-repeat-")
                        || name.starts_with("combine-collinear-cubic-asymmetric-marker-multiple-reverse-overlaps-")
                        || name.starts_with("combine-collinear-cubic-asymmetric-marker-order-")
                        || name.starts_with("combine-centered-terminal-")
                        || name.starts_with("centered-ellipse-scale-")
                        || name.starts_with("outline-centered-cut-")
                        || name.starts_with("combine-centered-whole-")
                        || name.starts_with("combine-centered-cut-")
                        || name.starts_with("outline-centered-split-")
                        || name.starts_with("combine-centered-split-")
                        || name.starts_with("combine-centered-mixed-split-steep-")
                        || name.starts_with("combine-centered-mixed-modeled-")
                        || name == "outline-open-reversed-y"
                        || name == "outline-open-reversed-x"
                        || name == "outline-open-reversed-x-translated"
                        || matches!(name.as_str(), "outline-open-reversed-x-six-steps" | "outline-open-reversed-x-six-trim"
                            | "outline-open-reversed-x-six-first-control" | "outline-open-reversed-x-six-later-control"
                            | "outline-open-reversed-x-six-terminal-first-x" | "outline-open-reversed-x-six-terminal-second-x")
                        || name.starts_with("nonfinite-rect-dest-")
                        || name.starts_with("fill-wide-rect-edge-")
                        || name.starts_with("fill-wide-compound-edge-")
                        || name.starts_with("fill-wide-positive-edge-")
                        || name.starts_with("fill-wide-rect-guard-")
                        || name.starts_with("fill-wide-rect-left-")
                        || name.starts_with("fill-wide-rect-height-")
                        || name.starts_with("fill-wide-rect-tall-")
                        || name.starts_with("fill-wide-rect-projected-")
                        || name.starts_with("fill-wide-trapezoid-projected-")
                        || name.starts_with("fill-wide-quadrilateral-projected-")
                        || name.starts_with("fill-wide-contour-y-guard-")
                        || name.starts_with("fill-wide-compound-guard-")
                        || name.starts_with("widen-number-")
                        || name.starts_with("draw-number-") || name.starts_with("draw-target-")
                        || name.starts_with("draw-primitive-")
                        || name.starts_with("draw-rect-style-")
                        || name.starts_with("short-rectangle-dash-")
                        || name.starts_with("point-rectangle-dash-")
                        || name.starts_with("transformed-point-dash-")
                        || name.starts_with("line-rectangle-dash-")
                        || name.starts_with("implicit-rectangle-widen-")
                        || name.starts_with("reflected-rectangle-dash-")
                        || name.starts_with("line-dash-seam-")
                        || name.starts_with("curve-dash-seam-")
                        || name.starts_with("shared-vertex-")
                        || name.starts_with("tess-peak-merge-")
                        || name.starts_with("tess-recut-merge-")
                        || name.starts_with("tess-recut-pair-")
                        || name.starts_with("tess-recut-right-")
                        || name.starts_with("tess-recut-exchange-")
                        || matches!(name.as_str(), "outline-coincident-inputs" | "outline-joined-hollow-inputs"
                            | "outline-collapsed-ellipse" | "outline-collapsed-shared-adaptive" | "outline-collapsed-shared-vertical"
                            | "outline-collapsed-shared-midpoint" | "outline-rrect-shared-midpoint")
                }) {
                    assert_eq!(actual.cases.iter().find(|(n, _)| n == name).map(|(_, out)| out), Some(lines),
                        "{s}-{arch} {name}");
                }
            }
            if *s == "d3d7rast" {
                let (expected, actual) = (&recorded, &modeled);
                let cull_cases = expected.cases.iter().filter(|(name, _)| name.starts_with("long-cull-"));
                assert_eq!(cull_cases.clone().count(), 4, "{s}-{arch} wide cull recordings");
                for reference in cull_cases {
                    let name = &reference.0;
                    let modeled = actual.cases.iter().find(|(n, _)| n == name);
                    assert_eq!(modeled, Some(reference), "{s}-{arch} {name}");
                }
            }
            if *s == "d3d7wide" {
                let (expected, actual) = (&recorded, &modeled);
                let edge_cases = expected.cases.iter().filter(|(name, _)| {
                    name.starts_with("long-") || name.starts_with("steep-")
                        || name.starts_with("line-guard-corner-color-")
                        || name.starts_with("line-walk-negative-error-")
                        || name.starts_with("line-outside-target-")
                        || name.starts_with("wire-guard-inset-")
                        || name.starts_with("line-guard-rational-phase-")
                        || name.starts_with("wire-guard-rational-phase-")
                        || name.starts_with("line-guard-integral-crossings-")
                        || name.starts_with("wire-guard-integral-crossings-")
                });
                assert_eq!(edge_cases.clone().count(), 185, "{s}-{arch} edge recordings");
                for reference in edge_cases {
                    let name = &reference.0;
                    let modeled = actual.cases.iter().find(|(n, _)| n == name);
                    assert_eq!(modeled, Some(reference), "{s}-{arch} {name}");
                }
            }
            if matches!(*s, "d3d10draw" | "d3d11draw") {
                let (expected, actual) = (&recorded, &modeled);
                for name in [
                    "probe-depth-alone", "probe-rt-1d", "probe-rt-1darray", "probe-rt-3d",
                    "probe-rt-3d-slice1", "probe-rt-buffer", "probe-rt-buffer-off",
                    "shader-bad", "probe-layout-refused", "probe-layout-otherkind",
                    "ld-89", "ld-26", "ld-table-29", "probe-ld-out", "hazard-load-mip1",
                    "probe-filter-view-mips", "probe-filter-view-mips-mag", "probe-filter-1d-mips",
                    "probe-filter-1darray-mips", "probe-filter-array-mips", "probe-filter-array1-mips",
                    "probe-filter-cube-mips", "probe-filter-cubearray-mips", "probe-filter-3d-mips",
                    "probe-rt-ms4-depth", "probe-rt-ms4-zplane", "probe-rt-ms4-depth1",
                    "probe-rt-ms4-depth1-prev", "probe-linesms-z",
                    "ids-4-6-0", "ids-5-6-0", "ids-4-3-3", "ids-5-4-2",
                    "probe-top1-psprim", "probe-top2-psprim",
                    "pos-3", "pos-4", "probe-zplane-1", "probe-zplane-3", "probe-zplane-5",
                    "probe-line-w-pos", "probe-top1-pspos", "probe-top2-pspos",
                    "probe-top1-psflat", "probe-top2-psflat",
                ] {
                    let reference = expected.cases.iter().find(|(n, _)| n == name)
                        .unwrap_or_else(|| panic!("missing Windows recording for {s}-{arch} {name}"));
                    let modeled = actual.cases.iter().find(|(n, _)| n == name);
                    assert_eq!(modeled, Some(reference), "{s}-{arch} {name}");
                }
            }
            if matches!(*s, "d3d10res" | "d3d11res") {
                let (expected, actual) = (&recorded, &modeled);
                for index in 0..=20 {
                    let name = format!("probe-box-{index}");
                    let reference = expected.cases.iter().find(|(n, _)| *n == name)
                        .unwrap_or_else(|| panic!("missing Windows recording for {s}-{arch} {name}"));
                    let modeled = actual.cases.iter().find(|(n, _)| *n == name);
                    assert_eq!(modeled, Some(reference), "{s}-{arch} {name}");
                }
            }
            timing.extra_checks.record(s, arch, phase);
            let phase = std::time::Instant::now();
            gaps.record(s, arch, &modeled);
            let r = compare::compare(&modeled, &recorded);
            timing.gaps_compare.record(s, arch, phase);
            eprintln!("kikizake_{s}-{arch}: {} cases, {} as Windows, {} unmodeled, {} differ", r.cases, r.same, r.unmodeled, r.differ.len());
            bad.extend(r.differ.iter().map(|d| format!("{s}-{arch} {d}")));
            timing.completed += 1;
        }
    }
    model::set_arch(32);
    bad.extend(gaps.check(&selected, only.is_none()));
    assert!(bad.is_empty(), "the model differs from Windows:\n{}", bad.join("\n"));
    timing.passed = true;
}

/// the D3D9 defaults table (from the documentation) against an independent Windows run, masu's
/// Windows WARP writes -0 on all 48 shaded pixels of the odd strip triangle.
#[test]
fn clipped_flat_strip_preserves_the_leading_signed_zero() {
    use kikizake::dxbc::hex;
    use kikizake::shaders::{shaders, Prog};

    let programs = shaders();
    let vs = hex(programs.get(Prog::Vs));
    let ps = hex(programs.get(Prog::Psflat));
    let positions = [
        ("0xbf000000 0x3f000000 0x3f000000 0x3f800000", "0"),
        ("0x3f000000 0x3e800000 0x3f000000 0x3f800000", "0x80000000"),
        ("0xbf000000 0x3f000000 0x3f000000 0x3f800000", "0"),
        ("0xbe000000 0x3ec00000 0xbe800000 0xbf000000", "0"),
    ];
    for device in ["device10", "device11"] {
        let mut input = format!("case flat-clip-strip-signed-zero\n{device}\n\
            tex 0 2 16 16 1 1 2 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nclear 0 0 0 0 0\ntarget 0\n\
            shader 0 vs {vs}\nshader 1 ps {ps}\nlayout 0 2 2\n\
            viewport 0 0 0x41800000 0x41800000 0 0x3f800000\nrast 3 1 0 0 0 0 1 0 0 0\n");
        for (position, red) in positions {
            use std::fmt::Write;
            writeln!(&mut input, "vtx {position} {red} 0x3e800000 0x3f000000 0x3f800000").unwrap();
        }
        input.push_str("draw 5 4 32\nread 0 0 256 16 1\nend\n");
        let cases = case::parse_cases(&input);
        let lines = model::run_case(cases.first().unwrap()).unwrap();
        let rows: Vec<_> = lines.iter().filter(|s| s.len() == 512).collect();
        assert_eq!(rows.len(), 16, "{device}");
        let painted: Vec<_> = rows.iter().flat_map(|row| row.as_bytes().chunks_exact(32))
            .filter(|&pixel| pixel != b"00000000000000000000000000000000").collect();
        assert_eq!(painted.len(), 48, "{device}");
        assert!(painted.iter().all(|&pixel| pixel == b"000000800000803e0000003f0000803f"), "{device}");
    }
}

/// Highest numbered sampler, zero and missing states, and recorded changes
/// must remain distinct through apply/capture and a device reset.
#[test]
fn d3d9_dense_state_record_capture_and_reset() {
    let input = "case dense\ndevice swvp\n\
        ss get 260 13\nss set 260 13 0xffffffff\n\
        tss set 7 32 0\nrs set 42 0x89abcdef\nrs get 42\n\
        sb begin\nss set 260 13 0x12345678\ntss set 7 32 0xaabbccdd\nrs set 7 0\nsb end 0\n\
        ss get 260 13\ntss get 7 32\nrs get 7\nsb apply 0\n\
        ss get 260 13\ntss get 7 32\nrs get 7\n\
        ss set 260 13 0\ntss set 7 32 0xffffffff\nrs set 7 1\nsb capture 0\n\
        ss set 260 13 0x45670123\ntss set 7 32 0\nrs set 7 0\nsb apply 0\n\
        ss get 260 13\ntss get 7 32\nrs get 7\n\
        device swvp\nss get 260 13\ntss get 7 32\nrs get 42\nrs get 7\n\
        device8 hwvp\nrs get 153\ntss get 7 25\nrs get 42\n\
        tss set 7 12 0x654321ff\ntss get 7 12\n\
        device swvp\nrs get 153\ntss get 7 12\nss get 260 13\nend\n";
    let cases = case::parse_cases(input);
    let lines = model::run_case(cases.first().unwrap()).unwrap();
    assert_eq!(lines, [
        "device ok", "ss 260 13 = 00000000", "rs 42 = 89abcdef",
        "ss 260 13 = ffffffff", "tss 7 32 = 00000000", "rs 7 = 00000001",
        "ss 260 13 = 12345678", "tss 7 32 = aabbccdd", "rs 7 = 00000000",
        "ss 260 13 = 00000000", "tss 7 32 = ffffffff", "rs 7 = 00000001",
        "device ok", "ss 260 13 = 00000000", "tss 7 32 = 00000000",
        "rs 42 = baadcafe", "rs 7 = 00000001",
        "device8 ok", "rs 153 = 00000000", "tss 7 25 = 00000001", "rs 42 = baadcafe",
        "tss 7 12 = 654321ff", "device ok", "rs 153 hr 8876086c", "tss 7 12 = baadcafe",
        "ss 260 13 = 00000000",
    ]);
}

/// d3d9state probe, when it is there
#[test]
fn d3d9_defaults_match_the_d3d9state_probe() {
    let p = root().join("golden/probes/d3d9state-32/stdout.txt");
    let Ok(g) = std::fs::read_to_string(p) else { return };
    use kikizake::model::d3d9::{all_states, Key};
    let mut n = 0;
    for (k, d, _) in all_states() {
        let want = match k {
            Key::Rs(i) => format!("rs {i} = {d:#x}"),
            Key::Tss(s, t) if [0, 1, 7].contains(&s) => format!("tss {s} {t}: 0 = {d:#x}"),
            Key::Ss(s, t) if [0, 15, 256, 257, 260].contains(&s) => format!("ss {s} {t}: 0 = {d:#x}"),
            _ => continue,
        };
        // (printf's %#x prints 0 as "0")
        let want = want.replace("= 0x0", "= 0");
        assert!(g.lines().any(|l| l == want), "Windows does not say {want:?}");
        n += 1;
    }
    assert!(n > 200);
}

/// the state block groups against masu's d3d9sb probe (which block types bring each state back)
#[test]
fn d3d9_groups_match_the_d3d9sb_probe() {
    let p = root().join("golden/probes/d3d9sb-32/stdout.txt");
    let Ok(g) = std::fs::read_to_string(p) else { return };
    use kikizake::model::d3d9::{all_states, Group, Key};
    let mut n = 0;
    for (k, _, grp) in all_states() {
        // (the probe's names: rs i, tss t (stage 0) / 700+t (stage 7), ss t (sampler 0) / 1500+t ...)
        let name = match k {
            Key::Rs(i) => format!("rs {i}"),
            Key::Tss(0, t) => format!("tss {t}"),
            Key::Tss(7, t) => format!("tss {}", 700 + t),
            Key::Ss(0, t) => format!("ss {t}"),
            Key::Ss(15, t) => format!("ss {}", 1500 + t),
            _ => continue,
        };
        let (a, p, v) = match grp {
            Group::Pixel => (1, 1, 0),
            Group::Vertex => (1, 0, 1),
            Group::Both => (1, 1, 1),
            Group::All => (1, 0, 0),
            Group::Nowhere => (0, 0, 0),
        };
        let want = format!("{name} all {a} pixel {p} vertex {v}");
        assert!(g.lines().any(|l| l == want), "Windows does not say {want:?}");
        n += 1;
    }
    assert!(n > 150);
}

/// the Direct3D 11 model against masu's d3d11desc probe: its tables of descriptions (read from
/// the probe's source) through the model, each line as Windows printed it
#[test]
fn d3d11_matches_the_d3d11desc_probe() {
    let Ok(src) = std::fs::read_to_string(root().join("golden/probes/d3d11desc.c")) else { return };
    let Ok(g) = std::fs::read_to_string(root().join("golden/probes/d3d11desc-32/stdout.txt")) else { return };
    use kikizake::model::d3d11::{normalize, Kind};
    let num = |t: &str| -> u32 {
        let t = t.trim();
        if let Some(v) = t.strip_prefix("(DWORD)-") {
            return (v.parse::<i64>().unwrap() as u32).wrapping_neg();
        }
        if let Some(h) = t.strip_prefix("0x") {
            return u32::from_str_radix(h, 16).unwrap();
        }
        t.parse().unwrap()
    };
    let at = |t: &str| -> usize {
        let t = t.trim();
        if let Some(a) = t.strip_prefix("RT(") {
            let (i, f) = a.trim_end_matches(')').split_once(',').unwrap();
            return 2 + 8 * i.trim().parse::<usize>().unwrap() + f.trim().parse::<usize>().unwrap();
        }
        t.parse().unwrap()
    };
    let mut n = 0;
    for (k, table) in [(Kind::Blend, "blends[]"), (Kind::Depth, "depths[]"), (Kind::Raster, "rasters[]"), (Kind::Sampler, "samplers[]")] {
        let body = &src[src.find(table).unwrap()..];
        let body = &body[..body.find("};").unwrap()];
        let mut made: Vec<(String, Vec<u32>)> = Vec::new();
        for l in body.lines().filter(|l| l.trim_start().starts_with("{ \"")) {
            let name = l.split('"').nth(1).unwrap().to_string();
            let mut d = kikizake::generators::d3d11_base(k);
            // { "name", { { at, v }, ... END } }, at maybe RT(i, f)
            for c in l.split("{ ").skip(3) {
                let c = c.split(" }").next().unwrap();
                if let Some((a, v)) = c.rsplit_once(", ") {
                    d[at(a)] = num(v);
                }
            }
            let want = match normalize(k, &d) {
                None => format!("{} {name} 0x80070057 same -", k.name()),
                Some(nd) => {
                    let same = made.iter().find(|(_, o)| *o == nd).map_or("-".to_string(), |(n, _)| n.clone());
                    let words: Vec<String> = nd.iter().map(|w| format!("{w:x}")).collect();
                    made.push((name.clone(), nd));
                    format!("{} {name} 0 {} same {same}", k.name(), words.join(" "))
                }
            };
            assert!(g.lines().any(|l| l == want), "Windows does not say {want:?}");
            n += 1;
        }
    }
    assert!(n > 100, "{n}");
}

/// the Direct3D 8 defaults against masu's d3d8state probe (device 0 software, 1 hardware
/// vertex processing)
#[test]
fn d3d8_defaults_match_the_d3d8state_probe() {
    let Ok(g) = std::fs::read_to_string(root().join("golden/probes/d3d8state-32/stdout.txt")) else { return };
    let text = format!("case a\ndevice8 swvp\n{0}end\ncase b\ndevice8 hwvp\n{0}end\n", {
        let mut s = String::new();
        for i in 0..256 {
            s += &format!("rs get {i}\n");
        }
        for st in [0, 7] {
            for t in 0..30 {
                s += &format!("tss get {st} {t}\n");
            }
        }
        s
    });
    let mut n = 0;
    for (dev, c) in kikizake::case::parse_cases(&text).iter().enumerate() {
        let out = kikizake::model::run_case(c).unwrap();
        for l in &out[1..] {
            // the probe: "0 rs 7 = 0x1", "0 rs 1: Get 0x8876086c", "0 tss 0 1: 0 = 0x4"
            let t: Vec<&str> = l.split(' ').collect();
            let v = |h: &str| match u32::from_str_radix(h, 16).unwrap() {
                0 => "0".to_string(),
                v => format!("{v:#x}"),
            };
            let want = match (t[0], t.len()) {
                ("rs", 4) if t[2] == "=" => format!("{dev} rs {} = {}", t[1], v(t[3])),
                ("rs", 4) => format!("{dev} rs {}: Get {}", t[1], v(t[3])),
                ("tss", 5) if t[3] == "=" => format!("{dev} tss {} {}: 0 = {}", t[1], t[2], v(t[4])),
                _ => panic!("{l}"),
            };
            assert!(g.lines().any(|l| l == want), "Windows does not say {want:?}");
            n += 1;
        }
    }
    assert_eq!(n, 2 * (256 + 60));
}

/// the WIC model against masu's wicconv probe: its conversions of 8x4 bitmaps (bytes from its
/// own formula), each one as Windows printed it; the pairs the model leaves open are skipped
#[test]
fn wic_matches_the_wicconv_probe() {
    let Ok(g) = std::fs::read_to_string(root().join("golden/probes/wicconv-32/stdout.txt")) else { return };
    use kikizake::model::wic::{convert, format, stride, FORMATS};
    const LONG: [&str; 23] = ["BlackWhite", "2bppGray", "4bppGray", "8bppGray", "16bppGray", "16bppBGR555", "16bppBGR565", "24bppBGR", "24bppRGB", "32bppBGR", "32bppBGRA", "32bppPBGRA", "32bppRGB", "32bppRGBA", "32bppPRGBA", "48bppRGB", "64bppRGBA", "32bppCMYK", "8bppAlpha", "1bppIndexed", "2bppIndexed", "4bppIndexed", "8bppIndexed"];
    assert_eq!(LONG.len(), FORMATS.len());
    let bytes = |f: usize, seed: u32| -> Vec<u8> { (0..stride(f, 8) * 4).map(|i| ((i as u32 * 73 + seed * 29 + 41) ^ (i as u32 >> 3) * 151) as u8).collect() };
    let mut jobs: Vec<(usize, usize, u32)> = (0..23).map(|f| (f, 10, f as u32)).collect();
    for seed in 0..2 {
        jobs.extend((0..23).map(|f| (10, f, 100 + seed)));
    }
    for (i, (a, b)) in [(7, 11), (3, 11), (11, 10), (14, 11), (16, 11), (15, 7), (4, 3), (6, 7), (13, 7), (22, 11)].into_iter().enumerate() {
        jobs.push((a, b, 200 + i as u32));
    }
    let (mut n, mut open, mut bad) = (0, 0, Vec::new());
    let mut seen = std::collections::HashMap::new();
    for (from, to, seed) in jobs {
        let label = format!("{}>{}: can 1 ", LONG[from], LONG[to]);
        // (the probe prints the same label for both 32bppBGRA seeds: take them in order)
        let k = seen.entry(label.clone()).or_insert(0);
        let Some(line) = g.lines().filter(|l| l.starts_with(&label)).nth(*k) else { panic!("no {label}") };
        *k += 1;
        let want = &line[label.len()..];
        match convert(from, to, 8, 4, &bytes(from, seed)) {
            Ok(o) => {
                let got: String = o.iter().map(|b| format!("{b:02x}")).collect();
                if got != want {
                    bad.push(format!("{label}\n  want {want}\n  got  {got}"));
                }
                n += 1;
            }
            Err(_) => open += 1,
        }
    }
    let _ = format;
    assert!(bad.is_empty(), "{} of {n} differ:\n{}", bad.len(), bad.join("\n"));
    assert!(n > 50, "{n} {open}");
}

/// the generators write no line a model refuses ("invalid case" would pass over a case
/// unchecked: a model broken on its own cases must not look unmodeled), nor one longer than
/// the executor reads
#[test]
fn no_generated_line_is_bad() {
    let mut timing = WindowsTestTime::new("no_generated_line_is_bad");
    let only = std::env::var("KIKIZAKE_SUITES").ok();
    let mut bad = Vec::new();
    for s in generators::SUITES {
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == *s)) {
            continue;
        }
        let text = generators::suite(s).unwrap();
        let cases = case::checked_cases(&text).unwrap_or_else(|e| panic!("{s}: {e}"));
        for arch in generators::architectures(&text) {
            timing.attempted += 1;
            let phase = std::time::Instant::now();
            let invalid = model::ModelContext::recorded(arch, "").evaluate(|| model::invalid_report_cases(&cases));
            timing.evaluation.record(s, arch, phase);
            bad.extend(invalid.into_iter().map(|name| format!("{s}-{arch} {name}")));
            timing.completed += 1;
        }
    }
    assert!(bad.is_empty(), "cases a model calls bad lines:\n{}", bad.join("\n"));
    timing.passed = true;
}

/// a cell GDI's inverse color table never fills answers whatever that memory held, once the
/// environment of the program before: a case that reads one records a stranger's data, not a rule
/// (GDI.GRAD.HOLE), so those that did already are listed and no other may
#[test]
fn only_listed_cases_read_unwritten_memory() {
    const HOLE: &str = "unmodeled GDI.GRAD.HOLE";
    let listed = std::fs::read_to_string(root().join("spec/unstable.txt")).unwrap();
    let listed: std::collections::HashSet<&str> = listed.lines().filter_map(|l| l.split_whitespace().next()).collect();
    let reads = |suite: &str, text: &str| -> Vec<String> {
        let cases = case::checked_cases(text).unwrap_or_else(|e| panic!("{suite}: {e}"));
        let (report, _) = model::ModelContext::recorded(64, "").evaluate(|| model::run_report(suite, &cases));
        case::parse_output(&report).cases.into_iter().filter(|(_, lines)| lines.iter().any(|l| l == HOLE)).map(|(name, _)| name).collect()
    };
    // (the check finds such a case: the color of the cell 15 28 31)
    assert_eq!(reads("gdi", "case hole\ndib 0 1 1 32\ndib 1 1 1 8\npoke 0 0 0 fae27e00\nbitblt 1 0 0 1 1 0 0 0 0xcc0020\ndump 1\nend\n"), ["hole"]);
    let mut unlisted = Vec::new();
    for suite in ["gdi", "blend", "stretch", "pixel", "plgformat"] {
        let text = generators::suite(suite).unwrap();
        unlisted.extend(reads(suite, &text).into_iter().filter(|name| !listed.contains(name.as_str())).map(|name| format!("{suite} {name}")));
    }
    assert!(unlisted.is_empty(), "cases that would record leftover memory:\n{}", unlisted.join("\n"));
}

/// the model's token limit is the executor's (a longer line is cut there, as region
/// loose-many was)
#[test]
fn token_limit_is_the_executors() {
    let h = include_str!("../runner/core.h");
    assert!(h.contains(&format!("#define MAXTOK {}\n", kikizake::case::MAX_TOKENS)), "runner/core.h MAXTOK is not case::MAX_TOKENS");
}
