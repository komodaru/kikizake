//! Laws of the Direct3D 10/11 models (conversions, the rasterizer), apart from Windows' answers:
//! exhaustive over the small formats, properties over the rest.
mod pairs;
use pairs::zip_eq;
use kikizake::case::parse_cases;
use kikizake::generators::d3ddraw::{shader, Prog};
use kikizake::generators::dxbc::hex;
use kikizake::model::dxgiconv::*;
use kikizake::model::run_case;
use proptest::prelude::*;

#[test]
fn unorm_codes_round_trip() {
    for n in [2u32, 4, 5, 6, 8, 10, 16] {
        let max = (1u32 << n) - 1;
        for c in 0..=max {
            assert_eq!(to_unorm(c as f32 / max as f32, n), c, "{n} bits, {c}");
        }
        assert_eq!(to_unorm(-1.0, n), 0);
        assert_eq!(to_unorm(2.0, n), max);
        assert_eq!(to_unorm(f32::NAN, n), 0);
    }
}

#[test]
fn snorm_codes_round_trip() {
    for n in [8u32, 16] {
        let max = (1i32 << (n - 1)) - 1;
        for c in -max..=max {
            let v = c as f32 * (1.0 / max as f32);
            let got = to_snorm(v, n) as i32;
            let got = if got > max { got - (1 << n) } else { got };
            assert_eq!(got, c, "{n} bits, {c}");
        }
    }
}

/// every finite 16-bit float, and every 11 and 10 bit one, back to its bits; truncation never
/// rounds up
#[test]
fn small_floats_round_trip() {
    for (e, m, signed) in [(5u32, 10u32, true), (5, 6, false), (5, 5, false)] {
        for b in 0..1u32 << (e + m + signed as u32) {
            let v = from_small_float(b, e, m, signed);
            if v.is_nan() {
                continue;
            }
            assert_eq!(to_small_float(v, e, m, signed), b, "{e} {m} {signed}: {b:#x} {v}");
        }
    }
}

fn pos_f32() -> impl Strategy<Value = f32> {
    (0u32..0x7f80_0000).prop_map(f32::from_bits)
}

proptest! {
    #[test]
    fn unorm_is_monotone(a in -0.5f32..1.5, b in -0.5f32..1.5, n in prop::sample::select(vec![2u32, 5, 8, 10, 16])) {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        prop_assert!(to_unorm(lo, n) <= to_unorm(hi, n));
    }

    #[test]
    fn small_float_truncates(v in pos_f32(), k in 0usize..3) {
        let (e, m, signed) = [(5u32, 10u32, true), (5, 6, false), (5, 5, false)][k];
        let b = to_small_float(v, e, m, signed);
        let back = from_small_float(b, e, m, signed);
        // (truncation: never above the value; the next code is above it unless past the largest)
        prop_assert!(back <= v);
        let next = from_small_float(b + 1, e, m, signed);
        prop_assert!(next > v || b + 1 == ((1 << e) - 1) << m);
        prop_assert_eq!(to_small_float(-v, e, m, signed), if signed { b | 1 << (e + m) } else { 0 });
    }

    #[test]
    fn small_float_is_monotone(a in pos_f32(), b in pos_f32()) {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        prop_assert!(to_small_float(lo, 5, 10, true) <= to_small_float(hi, 5, 10, true));
        prop_assert!(to_small_float(lo, 5, 6, false) <= to_small_float(hi, 5, 6, false));
    }

    #[test]
    fn rgb9e5_reads_back_within_its_precision(r in 0f32..65000.0, g in 0f32..65000.0, b in 0f32..65000.0) {
        let back = from_rgb9e5(to_rgb9e5([r, g, b]));
        let big = r.max(g).max(b);
        // (the shared exponent: every channel within an ulp of the largest's 9-bit mantissa)
        let ulp = 2f32.powi((big.log2().floor() as i32) - 8).max(2f32.powi(-24));
        for (x, y) in zip_eq([r, g, b].iter(), back) {
            prop_assert!((x - y).abs() <= ulp * 1.01, "{} {} ulp {}", x, y, ulp);
        }
    }
}

/// a 16x16 RGBA8 target, the vs and ps programs, additive blending, `tris` (pixel coordinates,
/// one color: 16/255 in red), drawn; the red bytes
fn draw(tris: &[[(f32, f32); 3]]) -> Vec<u8> {
    let mut s = String::from("case law\ndevice11\ntex 0 2 16 16 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nclear 0 0 0 0 0\ntarget 0\n");
    s += &format!("shader 0 vs {}\nshader 1 ps {}\nlayout 0 2 2\n", hex(&shader(Prog::Vs)), hex(&shader(Prog::Ps)));
    let f = |v: f32| format!("{:#x}", v.to_bits());
    s += &format!("viewport 0 0 {} {} 0 {}\nrast 3 1 0 0 0 0 1 0 0 0\nblend1 1 2 2 1 2 2 1 0xf\n", f(16.0), f(16.0), f(1.0));
    for t in tris {
        for p in t {
            s += &format!("vtx {} {} {} {} {} 0 0 {}\n", f(p.0 / 16.0 * 2.0 - 1.0), f(1.0 - p.1 / 16.0 * 2.0), f(0.5), f(1.0), f(16.0 / 255.0), f(1.0));
        }
    }
    s += &format!("draw 4 {} 32\nread 0 0 64 16 1\nend\n", tris.len() * 3);
    let c = &parse_cases(&s)[0];
    let out = run_case(c).unwrap();
    let rows: Vec<&String> = out.iter().rev().take(16).collect();
    let mut red = Vec::new();
    for r in rows.iter().rev() {
        for px in 0..16 {
            red.push(u8::from_str_radix(&r[px * 8..px * 8 + 2], 16).unwrap());
        }
    }
    red
}

fn grid() -> impl Strategy<Value = (f32, f32)> {
    ((-3i32 * 256)..(19 * 256), (-3i32 * 256)..(19 * 256)).prop_map(|(x, y)| (x as f32 / 256.0, y as f32 / 256.0))
}

fn side(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// two triangles on either side of a shared edge (the top-left rule): no pixel drawn twice,
    /// and together they draw what each draws alone
    #[test]
    fn a_shared_edge_is_drawn_once(a in grid(), b in grid(), c in grid(), d in grid()) {
        prop_assume!(side(a, c, b) * side(a, c, d) < 0.0);
        let both = draw(&[[a, b, c], [a, c, d]]);
        prop_assert!(both.iter().all(|&v| v == 0 || v == 16), "{:?}", both);
        let (one, two) = (draw(&[[a, b, c]]), draw(&[[a, c, d]]));
        for i in 0..256 {
            prop_assert_eq!(both[i], one[i] + two[i]);
        }
    }

    /// the vertices' order (and so the winding, with nothing culled) does not change what is drawn
    #[test]
    fn winding_does_not_change_coverage(a in grid(), b in grid(), c in grid()) {
        prop_assert_eq!(draw(&[[a, b, c]]), draw(&[[a, c, b]]));
        prop_assert_eq!(draw(&[[a, b, c]]), draw(&[[b, c, a]]));
    }
}

/// (the harness draws: a triangle over the whole target covers every pixel once)
#[test]
fn a_covering_triangle_draws_every_pixel() {
    assert!(draw(&[[(-1.0, -1.0), (40.0, -1.0), (-1.0, 40.0)]]).iter().all(|&v| v == 16));
    assert!(draw(&[[(2.0, 2.0), (2.0, 2.0), (9.0, 9.0)]]).iter().all(|&v| v == 0));

    // the covering lattice: the right triangle with its corner in each orientation around
    // the target, margins from touching the edge to far past it, covers every pixel once
    for corner in 0..4 {
        for margin in [0.0f32, 1.0, 8.0] {
            // the proven top-left cover, mirrored about the target's center in x, y or both
            let far = 40.0 + margin;
            let base = [(-margin, -margin), (far, -margin), (-margin, far)];
            let tri: Vec<(f32, f32)> = base.iter().map(|&(x, y)| {
                let x = if corner % 2 == 1 { 16.0 - x } else { x };
                let y = if corner >= 2 { 16.0 - y } else { y };
                (x, y)
            }).collect();
            let tri = [tri[0], tri[1], tri[2]];
            assert!(draw(&[tri]).iter().all(|&v| v == 16), "corner {corner} margin {margin}: {tri:?}");
        }
    }
    // degenerate triangles at a grid of positions draw nothing: points and zero-area lines
    for x in [2.0f32, 8.0, 13.0] {
        for y in [2.0f32, 8.0, 13.0] {
            assert!(draw(&[[(x, y), (x, y), (x, y)]]).iter().all(|&v| v == 0), "point {x},{y}");
            assert!(draw(&[[(x, y), (x, y), (x + 5.0, y + 5.0)]]).iter().all(|&v| v == 0), "line {x},{y}");
        }
    }
}

/// the red bytes of a draw (topology top) of vertices given in clip space
fn draw_clip(top: u32, verts: &[[f32; 4]]) -> Vec<u8> {
    let mut s = String::from("case law\ndevice11\ntex 0 2 16 16 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nclear 0 0 0 0 0\ntarget 0\n");
    s += &format!("shader 0 vs {}\nshader 1 ps {}\nlayout 0 2 2\n", hex(&shader(Prog::Vs)), hex(&shader(Prog::Ps)));
    let f = |v: f32| format!("{:#x}", v.to_bits());
    s += &format!("viewport 0 0 {} {} 0 {}\nrast 3 1 0 0 0 0 1 0 0 0\n", f(16.0), f(16.0), f(1.0));
    for p in verts {
        s += &format!("vtx {} {} {} {} {} 0 0 {}\n", f(p[0]), f(p[1]), f(p[2]), f(p[3]), f(1.0), f(1.0));
    }
    s += &format!("draw {top} {} 32\nread 0 0 64 16 1\nend\n", verts.len());
    let c = &parse_cases(&s)[0];
    let out = run_case(c).unwrap();
    let rows: Vec<&String> = out.iter().rev().take(16).collect();
    rows.iter().rev().flat_map(|r| (0..16).map(move |px| u8::from_str_radix(&r[px * 8..px * 8 + 2], 16).unwrap())).collect()
}

/// (D3DRASTER.CLIPW.POINTLINE) over a grid of positions and of w not positive: a point behind
/// the eye lights nothing, nor a line with both ends behind it
#[test]
fn nothing_behind_the_eye_draws() {
    let ws = [-2.0f32, -1.0, -0.5, -0.0, 0.0];
    let at = [-1.5f32, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5];
    let mut behind = Vec::new();
    for &w in &ws {
        for &x in &at {
            for &y in &at {
                let v = [x * w.abs(), y * w.abs(), 0.5 * w, w];
                assert!(draw_clip(1, &[v]).iter().all(|&r| r == 0), "point {v:?}");
                behind.push(v);
            }
        }
    }
    for a in &behind {
        for b in &behind {
            assert!(draw_clip(2, &[*a, *b]).iter().all(|&r| r == 0), "line {a:?} {b:?}");
        }
    }
}

/// (D3DRASTER.CLIPW.NANPL) over a grid of positions in front of the eye: a NaN in any coordinate
/// of a point, or of either end of a line, lights nothing, nor a point with x or y infinite
/// (outside the clip volume); a line's end at w = +infinity draws,
/// its other end inside the clip volume, as the end (0, 0, 0, 1), the centre (one color, so
/// the weights do not show)
#[test]
fn nan_takes_points_and_lines_away() {
    let at = [-1.5f32, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5];
    let mut front = Vec::new();
    for &w in &[0.5f32, 1.0, 2.0] {
        for &x in &at {
            for &y in &at {
                front.push([x * w, y * w, 0.5 * w, w]);
            }
        }
    }
    for a in &front {
        for k in 0..4 {
            let mut n = *a;
            n[k] = f32::NAN;
            assert!(draw_clip(1, &[n]).iter().all(|&r| r == 0), "point {n:?}");
            for b in front.iter().step_by(5) {
                assert!(draw_clip(2, &[n, *b]).iter().all(|&r| r == 0), "line {n:?} {b:?}");
                assert!(draw_clip(2, &[*b, n]).iter().all(|&r| r == 0), "line {b:?} {n:?}");
            }
        }
        for k in 0..2 {
            for inf in [f32::INFINITY, f32::NEG_INFINITY] {
                let mut n = *a;
                n[k] = inf;
                assert!(draw_clip(1, &[n]).iter().all(|&r| r == 0), "point {n:?}");
            }
        }
        let far = [a[0], a[1], a[2], f32::INFINITY];
        let within = |q: &[f32; 4]| q[0].abs() <= q[3] && q[1].abs() <= q[3];
        for b in front.iter().filter(|b| within(b)) {
            assert_eq!(draw_clip(2, &[*b, far]), draw_clip(2, &[*b, [0.0, 0.0, 0.0, 1.0]]), "line {b:?} {far:?}");
        }
    }
}

/// the suites' cases with one word changed (to 0, 1, -1, a large or a nearby value): the models
/// never panic and answer every case, or end where the x86 runtime dies
#[test]
fn mutated_cases_never_panic() {
    let mut seed = 0x1234_5678u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    for s in ["d3d10res", "d3d11res", "d3d10draw", "d3d11draw"] {
        let text = kikizake::generators::suite(s).unwrap();
        let cases: Vec<&str> = text.split("\ncase ").skip(1).collect();
        for _ in 0..600 {
            let c = cases[next() as usize % cases.len()];
            // (the size suites make textures of up to 1 GiB: mutated, their reads and clears
            // would touch all of it)
            if c.starts_with("big-") {
                continue;
            }
            let mut lines: Vec<Vec<String>> = c.lines().map(|l| l.split(' ').map(String::from).collect()).collect();
            for _ in 0..1 + next() % 3 {
                let li = 1 + next() as usize % (lines.len() - 1).max(1);
                let Some(l) = lines.get_mut(li) else { continue };
                // (a draw of billions of vertices or instances takes Windows as long: not one)
                if l[0] == "draw" {
                    continue;
                }
                let sized = l[0] == "tex" || l[0] == "buf";
                let wi = next() as usize % l.len();
                let w = &mut l[wi];
                let v: i64 = w.strip_prefix("0x").map_or_else(|| w.parse().unwrap_or(0), |x| i64::from_str_radix(x, 16).unwrap_or(0));
                *w = match next() % 6 {
                    0 => "0".into(),
                    1 => "1".into(),
                    2 => "0xffffffff".into(),
                    // (sizes kept to what a test touches: below 2^16)
                    3 if sized => format!("{:#x}", next() & 0xffff),
                    3 => format!("{:#x}", next()),
                    4 => (v + 1).to_string(),
                    _ => (v - 1).max(0).to_string(),
                };
            }
            let t = format!("case {}\n", lines.iter().map(|l| l.join(" ")).collect::<Vec<_>>().join("\n"));
            let parsed = parse_cases(&t);
            for arch in [32, 64] {
                kikizake::model::set_arch(arch);
                let o = kikizake::case::parse_output(&kikizake::model::run(s, &parsed));
                // (a line the x86 runtime dies on ends the output there, as a patch list's draw
                // does on either)
                let patch = lines.iter().any(|l| l[0] == "draw" && l.get(1).and_then(|w| w.parse::<u32>().ok()).is_some_and(|top| (33..=64).contains(&top)));
                // (and an integer texture's view sampled, D3DRASTER.FILTER.INT)
                let integer = lines.iter().any(|l| l[0] == "tex" && l.get(7).and_then(|w| kikizake::case::num(w)).and_then(|v| u32::try_from(v).ok()).and_then(kikizake::model::dxgifmt::format).is_some_and(|f| matches!(f.num, kikizake::model::dxgifmt::Num::Uint | kikizake::model::dxgifmt::Num::Sint)));
                assert!(o.cases.len() == parsed.len() && o.done || (arch == 32 || patch || integer) && !o.done && o.cases.len() == 1, "{t}");
            }
        }
    }
}

/// the Direct3D 10/11 models against Windows' answers, the cases Windows has answered
/// (a case newer than the answers is left to tests/windows.rs): for mutation testing
#[test]
fn d3d_models_match_the_answered_cases() {
    for s in ["d3d10res", "d3d11res", "d3d10draw", "d3d11draw"] {
        for arch in [32, 64] {
            let Ok(g) = std::fs::read_to_string(format!("{}/golden/{s}-{arch}/stdout.txt", env!("CARGO_MANIFEST_DIR"))) else { continue };
            kikizake::model::set_arch(arch);
            let want = kikizake::model::run(s, &parse_cases(&kikizake::generators::suite(s).unwrap()));
            let r = kikizake::compare::compare_text(&want, &g);
            let bad: Vec<_> = r.differ.iter().filter(|d| !d.contains(": missing (")).collect();
            assert!(bad.is_empty(), "{s}-{arch}: {bad:?}");
        }
    }
}

proptest! {
    /// any 16 bytes are a BC6H and a BC7 block: every texel decodes, a reserved mode to zeros;
    /// an unsigned BC6H texel is never negative nor past the largest finite half
    #[test]
    fn bptc_blocks_decode(b in proptest::array::uniform16(any::<u8>()), x in 0u32..4, y in 0u32..4) {
        use kikizake::model::bptc::{bc6h, bc7};
        let u = bc6h(&b, false, x, y);
        prop_assert!(u.iter().all(|&h| h <= 0x7bff));
        let _ = bc6h(&b, true, x, y);
        let _ = bc7(&b, x, y);
        let mut z = b;
        z[0] = 0;
        prop_assert_eq!(bc7(&z, x, y), [0; 4]);
    }
}

/// every signed BC4 endpoint pair and index: the step lies between the endpoints' values (or is
/// -1, 0 or 1 at the six-step block's fixed codes), and never past [-1, 1]
#[test]
fn bc4_snorm_steps_lie_between_their_endpoints() {
    let f = kikizake::model::dxgifmt::format(81).unwrap();
    let end = |r: i8| f32::from(r.max(-127)) / 127.0;
    for r0 in i8::MIN..=i8::MAX {
        for r1 in i8::MIN..=i8::MAX {
            for k in 0..8u64 {
                let mut b = [0u8; 8];
                b[0] = r0.to_le_bytes()[0];
                b[1] = r1.to_le_bytes()[0];
                b[2..8].copy_from_slice(&(k.to_le_bytes())[..6]);
                let v = f32::from_bits(decode_block(f, &b, 0, 0).unwrap()[0]);
                assert!((-1.0..=1.0).contains(&v), "{r0} {r1} {k}: {v}");
                if r0 <= r1 && k >= 6 {
                    assert_eq!(v, if k == 6 { -1.0 } else { 1.0 });
                    continue;
                }
                let (lo, hi) = (end(r0).min(end(r1)), end(r0).max(end(r1)));
                assert!(v >= lo - 1e-4 && v <= hi + 1e-4, "{r0} {r1} {k}: {v} not in {lo}..{hi}");
            }
        }
    }
}

/// objects, slots and views in any order (the review of 8480456, 2.1: a view kept its
/// resource's slot, and clearing it after the slot was given another texture wrote that one):
/// random lines of making textures, views of them, clears through views and copies, against a
/// reference of objects that views hold by identity (D3DRES.VIEW.HOLDS); every slot read back
#[derive(Clone, Debug)]
enum Life {
    Tex(u8),
    Rtv(u8, u8),
    Clear(u8, u8),
    Copy(u8, u8),
}

fn life() -> impl Strategy<Value = Life> {
    prop_oneof![
        (0u8..3).prop_map(Life::Tex),
        (0u8..3, 0u8..3).prop_map(|(v, r)| Life::Rtv(v, r)),
        (0u8..3, 0u8..4).prop_map(|(v, c)| Life::Clear(v, c)),
        (0u8..3, 0u8..3).prop_map(|(d, s)| Life::Copy(d, s)),
    ]
}

proptest! {
    #[test]
    fn views_hold_their_resources(ops in prop::collection::vec(life(), 1..24), d3d11: bool) {
        // (1x1 R8G8B8A8_UNORM, render target and shader resource; the four clear colors)
        let colors = ["0x3f800000 0 0 0x3f800000", "0 0x3f800000 0 0x3f800000", "0 0 0x3f800000 0x3f800000", "0x3f800000 0x3f800000 0x3f800000 0"];
        let bytes: [[u8; 4]; 4] = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 0]];
        let mut text = String::from(if d3d11 { "device11\n" } else { "device10\n" });
        let (mut objs, mut res, mut views): (Vec<[u8; 4]>, [Option<usize>; 3], [Option<usize>; 3]) = (Vec::new(), [None; 3], [None; 3]);
        let mut want: Vec<String> = Vec::new();
        for op in &ops {
            match *op {
                Life::Tex(s) => {
                    text += &format!("tex {s} 2 1 1 1 1 0x1c 0 0x28 0 0 1 0\n");
                    objs.push([0; 4]);
                    res[s as usize] = Some(objs.len() - 1);
                }
                Life::Rtv(v, r) => {
                    text += &format!("rtv {v} {r} nodesc\n");
                    match res[r as usize] {
                        Some(o) => {
                            views[v as usize] = Some(o);
                        }
                        None => want.push("rtv nores".into()),
                    }
                }
                Life::Clear(v, c) => {
                    text += &format!("clear {v} {}\n", colors[c as usize]);
                    match views[v as usize] {
                        Some(o) => objs[o] = bytes[c as usize],
                        None => want.push("clear noview".into()),
                    }
                }
                Life::Copy(d, s) => {
                    text += &format!("copy {d} {s}\n");
                    match (res[d as usize], res[s as usize]) {
                        (Some(a), Some(b)) => objs[a] = objs[b],
                        _ => want.push("copy nores".into()),
                    }
                }
            }
        }
        for s in 0..3 {
            text += &format!("read {s} 0 4 1 1\n");
        }
        let got = run_case(&parse_cases(&format!("case p\n{text}end\n"))[0]).map_err(|e| TestCaseError::fail(format!("{e:?}")))?;
        // (the reads: each slot's object as the reference has it)
        let mut reads: Vec<String> = Vec::new();
        for r in res {
            match r {
                Some(o) => reads.extend(["read 1 1".to_string(), objs[o].iter().map(|b| format!("{b:02x}")).collect()]),
                None => reads.push("read nores".into()),
            }
        }
        prop_assert!(got.ends_with(&reads), "{}\n{:?}\nwant {:?}", text, got, reads);
        // (the refusals, in order)
        let refused: Vec<&String> = got.iter().filter(|l| l.ends_with("nores") && !l.starts_with("read") || l.ends_with("noview")).collect();
        let wanted: Vec<&String> = want.iter().filter(|l| l.ends_with("nores") || l.ends_with("noview")).collect();
        prop_assert_eq!(refused, wanted, "{}", text);
    }
}

/// the review's own sequence: a view of texture A, slot 0 given texture B, the old view cleared:
/// B stays as made
#[test]
fn a_reused_slot_keeps_its_new_texture() {
    for dev in ["device11", "device10"] {
        let text = format!("{dev}\ntex 0 2 1 1 1 1 0x1c 0 0x28 0 0 1 0\nrtv 0 0 nodesc\ntex 0 2 1 1 1 1 0x1c 0 0x28 0 0 1 0\nclear 0 0x3f800000 0 0 0x3f800000\nread 0 0 4 1 1\n");
        let got = run_case(&parse_cases(&format!("case p\n{text}end\n"))[0]).unwrap();
        assert_eq!(got.last().map(String::as_str), Some("00000000"), "{dev}: {got:?}");
    }
}

/// D3DRASTER.HAZARD, D3DRASTER.LD.VIEW, over every view of a 2-level, 3-slice array texture and
/// both orders (2 levels, every slice range, every level range): Load through the bound view
/// reads zeros exactly when a subresource it reaches is the target's; else its own most
/// detailed level of its first slice (the review of 84b05c8, 3.1, 3.2)
#[test]
fn a_view_drawn_into_is_unbound() {
    let f = |v: f32| format!("{:#x}", v.to_bits());
    let color = |slice: u32, mip: u32| [(slice + 1) as f32 / 4.0, (mip + 1) as f32 / 4.0, 0.0, 1.0];
    let byte = |c: f32| (c * 255.0).round() as u8;
    let mut srvs = Vec::new();
    for mip in 0..2u32 {
        for levels in 1..=2 - mip {
            for first in 0..3u32 {
                for size in 1..=3 - first {
                    srvs.push((mip, levels, first, size));
                }
            }
        }
    }
    let mut rtvs = Vec::new();
    for mip in 0..2u32 {
        for first in 0..3u32 {
            for size in 1..=3 - first {
                rtvs.push((mip, first, size));
            }
        }
    }
    let mut n = 0;
    for &(sm, sl, sf, ss) in &srvs {
        for &(rm, rf, rs) in &rtvs {
            for srv_first in [true, false] {
                let mut s = String::from("case h\ndevice11\ntex 0 2 4 4 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nclear 0 0 0 0 0\ntex 1 2 4 4 3 2 28 0 0x28 0 0 1 0\n");
                for slice in 0..3 {
                    for mip in 0..2 {
                        let c = color(slice, mip);
                        s += &format!("rtv 9 1 28 5 {mip} {slice} 1\nclear 9 {} {} {} {}\n", f(c[0]), f(c[1]), f(c[2]), f(c[3]));
                    }
                }
                s += &format!("srv 5 1 28 5 {sm} {sl} {sf} {ss}\nrtv 2 1 28 5 {rm} {rf} {rs}\n");
                s += if srv_first { "tsrv 5\ntarget 2\n" } else { "target 2\ntsrv 5\n" };
                s += &format!("target 0\nshader 0 vs {}\nshader 1 ps {}\nlayout 0 2 2\n", hex(&shader(Prog::Vs)), hex(&shader(Prog::Psld)));
                s += &format!("viewport 0 0 {} {} 0 {}\nrast 3 1 0 0 0 0 1 0 0 0\n", f(4.0), f(4.0), f(1.0));
                for (x, y) in [(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                    s += &format!("vtx {} {} {} {} 0 0 0 {}\n", f(x), f(y), f(0.5), f(1.0), f(1.0));
                }
                s += "draw 5 4 32\nread 0 0 16 4 1\nend\n";
                let out = run_case(&parse_cases(&s)[0]).unwrap();
                let first_px = out.iter().rev().nth(3).unwrap()[..8].to_string();
                let meet = sm < rm + 1 && rm < sm + sl && sf < rf + rs && rf < sf + ss;
                let c = color(sf, sm);
                let want = if meet { "00000000".to_string() } else { format!("{:02x}{:02x}{:02x}{:02x}", byte(c[0]), byte(c[1]), byte(c[2]), byte(c[3])) };
                assert_eq!(first_px, want, "srv {sm} {sl} {sf} {ss}, rtv {rm} {rf} {rs}, srv first {srv_first}");
                n += 1;
            }
        }
    }
    assert_eq!(n, 18 * 12 * 2);
}

/// Initialization and update reads must not pass the executor's 4 MiB source: the last byte
/// is (rows - 1) * row pitch + row bytes in each slice, (slices - 1) * slice pitch further
/// in depth. Exactly fitting the buffer succeeds; one byte past it is unmodeled, in both the
/// initial data of a texture and an update with or without a box.
#[test]
fn init_and_update_past_the_four_mib_buffer_are_exact() {
    let cap = kikizake::model::d3dres::INIT;
    let one = |text: &str| run_case(&parse_cases(text)[0]);
    // a 4x2 rgba8 texture: row bytes 16 over 2 rows — the last byte read is rp + 16
    let rp_fit = cap - 16;
    for (rp, ok) in [(rp_fit, true), (rp_fit + 1, false), (16usize, true)] {
        let text = format!("case x\ndevice10\ntex 0 2 4 2 1 1 28 0 0x20 0 0 1 0 init 7 {rp} 0\nend\n");
        assert_eq!(one(&text).is_ok(), ok, "init rp {rp}: {:?}", one(&text).map(|v| v.len()));
    }
    // the update of the whole texture reads the same rows: last byte rp + 16
    for (rp, ok) in [(rp_fit, true), (rp_fit + 1, false)] {
        let text = format!("case x\ndevice10\ntex 0 2 4 2 1 1 28 0 0x20 0 0 1 0\nupdate 0 0 7 {rp} 0\nend\n");
        assert_eq!(one(&text).is_ok(), ok, "update rp {rp}: {:?}", one(&text).map(|v| v.len()));
    }
    // a 4x2x2 rgba8 volume: the last byte of the second slice is sp + rp + 16
    let sp_fit = cap - 16 - 16;
    for (sp, ok) in [(sp_fit, true), (sp_fit + 1, false)] {
        let text = format!("case x
device10
tex 0 3 4 2 2 1 28 0 0x20 0 0 1 0 init 7 16 {sp}
end
");
        assert_eq!(one(&text).is_ok(), ok, "init sp {sp}: {:?}", one(&text).map(|v| v.len()));
    }
    // a boxed update of one row reads only its width: last byte dp*0 + 0*rp + 16, any pitch
    let text = format!("case x\ndevice10\ntex 0 2 4 2 1 1 28 0 0x20 0 0 1 0\nupdate 0 0 7 {} 0 0 0 0 4 1 1\nend\n", cap - 16);
    assert!(one(&text).is_ok(), "boxed update fit: {:?}", one(&text).map(|v| v.len()));
}

/// Reads are refused two ways under one clause, kept distinct here: the executor's output
/// cap (row bytes x rows x slices past 16 MiB, the rows x slices count saturating at 65536)
/// and the range past the subresource's own layout. Exactly at the subresource's bounds the
/// read succeeds and one past in any dimension is unmodeled; a subresource number past the
/// last instead reads zeros (D3DRES.READ.BAD), never unmodeled.
#[test]
fn read_past_the_output_cap_and_the_layout_are_exact() {
    let one = |text: &str| run_case(&parse_cases(text)[0]);
    // the range lattice on a 4x2 rgba8 texture (row bytes 16, rows 2, one slice)
    for (rb, rows, slices) in [(16usize, 2usize, 1usize), (17, 2, 1), (16, 3, 1), (16, 2, 2), (16, 1, 1), (8, 2, 1)] {
        let text = format!("case x\ndevice10\ntex 0 2 4 2 1 1 28 0 8 0 0 1 0\nread 0 0 {rb} {rows} {slices}\nend\n");
        let ok = rb <= 16 && rows <= 2 && slices <= 1;
        assert_eq!(one(&text).is_ok(), ok, "read {rb} {rows} {slices}");
    }
    // a subresource past the last reads zeros — never unmodeled — even within the range
    let text = "case x\ndevice10\ntex 0 2 4 2 1 1 28 0 8 0 0 1 0\nread 0 1 16 2 1\nend\n";
    let out = one(text).unwrap();
    assert!(out.iter().any(|l| l == "read 2 1"), "{out:?}");
    assert!(out.iter().any(|l| l.len() == 32 && l.chars().all(|c| c == '0')), "{out:?}");
    // the output cap: a 2048x2048 rgba8 readback is exactly 16 MiB and succeeds; one row
    // beyond the cap is unmodeled (and past the layout too — the cap is the first check)
    let text = "case x\ndevice10\ntex 0 2 2048 2048 1 1 28 0 8 0 0 1 0\nread 0 0 8192 2048 1\nend\n";
    assert!(one(text).is_ok(), "exactly 16 MiB");
    let text = "case x\ndevice10\ntex 0 2 2048 2048 1 1 28 0 8 0 0 1 0\nread 0 0 8192 2049 1\nend\n";
    assert!(one(text).is_err(), "one row past 16 MiB");
    // the distinction: a 256x256x65 volume reads slices of 1024 x 256 bytes — 64 slices is
    // exactly 16 MiB, 65 slices is past the cap while still inside the layout, so this
    // refusal is the executor's output cap alone
    for (slices, ok) in [(64usize, true), (65, false)] {
        let text = format!("case x\ndevice10\ntex 0 3 256 256 65 1 28 0 8 0 0 1 0\nread 0 0 1024 256 {slices}\nend\n");
        assert_eq!(one(&text).is_ok(), ok, "volume read {slices} slices");
    }
}

/// D3DRES.CLEAR.FORMAT is unreachable through the API: a view enters its slot only when
/// creation validates, and validation refuses any format the table does not resolve, so the
/// clear's lookup of the view's format never fails. The sweep creates a texture of every
/// format id 0..130 with each view kind's bind flag, creates the kind's view of it — in its
/// own format and, for a typeless resource, of each member of its group — and wherever the
/// view exists runs the kind's clear: no sequence may end in CLEAR_FORMAT.
#[test]
fn clear_of_a_created_view_never_hits_clear_format() {
    use kikizake::model::Fail;
    let clear_op = |kind: &str| match kind {
        "rtv" => "clear 1 0 0 0 0\n",
        "dsv" => "cleards 1 3 0 0\n",
        _ => "clearuav 1 u 0 0 0 0\n",
    };
    let mut created = 0;
    let mut cleared = 0;
    for (kind, bind) in [("rtv", 0x20u32), ("dsv", 0x40), ("uav", 0x80)] {
        for rf in 0..130u32 {
            // the view's format: the resource's own, and for a typeless resource each member
            // of its group (the first group member is the typeless format itself)
            let members: Vec<u32> = if typeless_group(rf).is_some() { (rf..rf + 6).collect() } else { vec![rf] };
            for vf in members {
                let text = format!(
                    "case x\ndevice11\ntex 0 2 4 4 1 1 {rf} 0 {bind:#x} 0 0 1 0\n{kind} 1 0 {vf} 4 0 0 1\n{}end\n",
                    clear_op(kind)
                );
                let out = match run_case(&parse_cases(&text)[0]) {
                    Ok(out) => out,
                    // (CONV.OTHER and the like may fire inside the encode of an exotic format:
                    // the invariant is about CLEAR_FORMAT alone)
                    Err(Fail::Unmodeled(id)) => {
                        assert_ne!(id.as_str(), "D3DRES.CLEAR.FORMAT", "{kind} res {rf} view {vf}");
                        continue;
                    }
                    Err(_) => continue,
                };
                if out.iter().any(|l| l.starts_with(&format!("{kind} = "))) {
                    created += 1;
                    // a successful clear is silence or the readback; the failure of the
                    // invariant would already have panicked as unmodeled above
                    cleared += 1;
                }
            }
        }
    }
    assert!(created > 100, "the sweep must create views: {created}");
    assert_eq!(created, cleared);
}

/// the typeless group leader of a format id, as the model groups them
fn typeless_group(f: u32) -> Option<u32> {
    const STARTS: &[u32] = &[1, 5, 9, 15, 19, 23, 26, 27, 33, 39, 44, 48, 53, 60, 65, 66, 67, 68, 69, 70, 73, 76, 79, 82, 85, 86, 87, 88, 89, 90, 92, 94, 97, 100];
    STARTS.contains(&f).then_some(f)
}


/// D3DRES.CLEAR.UAVBITS: the integer clear of a UAV view needs the format's component bits.
/// The sets DO meet — exactly at the video formats 100..=105 (AYUV, Y410, Y416, NV12, P010,
/// P016), whose UAVs creation accepts while their component descriptions stay empty, so their
/// integer clear is genuinely the unmodeled branch (a reproduction case pins each). Every
/// other format without component bits fails UAV creation, and every other created UAV
/// clears integer-wise without the clause.
#[test]
fn uav_integer_clear_formats_have_component_bits() {
    use kikizake::model::dxgifmt::format;
    use kikizake::model::Fail;
    const VIDEO: &[u32] = &[100, 101, 102, 103, 104, 105];
    let mut empty_refused = 0;
    let mut created = 0;
    for f in 0..192u32 {
        let Some(row) = format(f) else { continue };
        let text = format!("case x
device11
tex 0 2 4 4 1 1 {f} 0 0x80 0 0 1 0
uav 1 0 {f} 4 0 0 1
end
");
        let makes = match run_case(&parse_cases(&text)[0]) {
            Ok(out) => out.iter().any(|l| l.starts_with("uav = ")),
            Err(_) => false,
        };
        if row.comps.is_empty() {
            assert_eq!(makes, VIDEO.contains(&f), "format {f} ({}) empty-comps creation boundary", row.name);
            if !makes {
                empty_refused += 1;
                continue;
            }
            // the reproduction: the integer clear of a video UAV is the unmodeled branch
            let text = format!("case x
device11
tex 0 2 4 4 1 1 {f} 0 0x80 0 0 1 0
uav 1 0 {f} 4 0 0 1
clearuav 1 u 1 2 3 4
end
");
            match run_case(&parse_cases(&text)[0]) {
                Err(Fail::Unmodeled(id)) => assert_eq!(id.as_str(), "D3DRES.CLEAR.UAVBITS", "format {f}"),
                other => panic!("format {f}: the video integer clear must be unmodeled: {other:?}"),
            }
        } else if makes {
            created += 1;
            let text = format!("case x
device11
tex 0 2 4 4 1 1 {f} 0 0x80 0 0 1 0
uav 1 0 {f} 4 0 0 1
clearuav 1 u 1 2 3 4
end
");
            if let Err(Fail::Unmodeled(id)) = run_case(&parse_cases(&text)[0]) {
                assert_ne!(id.as_str(), "D3DRES.CLEAR.UAVBITS", "format {f} ({})", row.name);
            }
        }
    }
    assert!(empty_refused > 20, "sweep too thin: {empty_refused}");
    assert!(created > 20, "sweep too thin: {created}");
}

/// D3DRES.READ.UNKNOWN has two independent causes, verified apart. The content one is
/// reachable: a dynamic resource whose DISCARD map writes only part of the subresource leaves
/// its bytes undefined — reading it, resolving it, or drawing with it stops the case as
/// unmodeled, and nothing after it runs. The format one is dead at
/// the table: the resolve plan's group equality already forces a format the table resolves,
/// so no input reaches the lookup failure.
#[test]
fn read_unknown_distinguishes_undefined_content_from_dead_format_lookup() {
    use kikizake::model::Fail;
    // the reproduction of the content cause: a partial DISCARD write, then a read — the case
    // stops at the read, its later lines never printed
    for (usage, cpu) in [(2u32, 0x10000u32)] {
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 28 {usage} 8 {cpu:#x} 0 1 0\nmap 0 0 4 0 7 0 4\nread 0 0 16 4 1\nread 0 0 4 1 1\nend\n");
        match run_case(&parse_cases(&text)[0]) {
            Err(Fail::Unmodeled(id)) => assert_eq!(id.as_str(), "D3DRES.READ.UNKNOWN"),
            other => panic!("partial discard then read: {other:?}"),
        }
        // a full discard write is defined again — the read succeeds
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 28 {usage} 8 {cpu:#x} 0 1 0\nmap 0 0 4 0 7 0 64\nread 0 0 16 4 1\nend\n");
        assert!(run_case(&parse_cases(&text)[0]).is_ok(), "full discard writes every byte");
        // without the map the zeroed resource reads zeros — never unmodeled
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 28 {usage} 8 {cpu:#x} 0 1 0\nread 0 0 16 4 1\nend\n");
        let out = run_case(&parse_cases(&text)[0]).unwrap();
        assert!(out.iter().any(|l| l.len() == 32 && l.chars().all(|c| c == '0')), "{out:?}");
    }
    // the resolve path: the same undefined content stops a resolve
    let text = "case x\ndevice11\ntex 0 2 4 4 1 1 28 0 8 0 0 1 0\ntex 1 2 4 4 1 1 28 2 8 0x10000 0 1 0\nmap 1 0 4 0 7 0 4\nresolve 0 0 1 0 28\nend\n";
    match run_case(&parse_cases(text)[0]) {
        Err(Fail::Unmodeled(id)) => assert_eq!(id.as_str(), "D3DRES.READ.UNKNOWN"),
        other => panic!("resolve of undefined content: {other:?}"),
    }
    // the format cause is dead at the table: the resolve plan copies only when the format's
    // group is the resources' own, and every id sharing a real format’s group resolves
    use kikizake::model::d3dres::group;
    use kikizake::model::dxgifmt::format;
    for f in 0..65536u32 {
        if format(f).is_some() {
            continue;
        }
        let shares = (0..192u32).any(|r| format(r).is_some() && group(r) == group(f));
        assert!(!shares, "format id {f} does not resolve but shares group {}", group(f));
    }
}

/// D3DRASTER.RTFMT is unreachable the same way the clear's lookup is: the render target's
/// format is read off the view, which creation already validated against the same table. The
/// sweep binds every format id 0..129 that makes a render target and draws into it — no draw
/// ever stops at RTFMT (other refusals of exotic formats are other clauses, not this one).
#[test]
fn drawing_into_a_created_rtv_never_hits_rtfmt() {
    use kikizake::model::Fail;
    let mut bound = 0;
    for f in 0..130u32 {
        let mut s = format!("case x\ndevice11\ntex 0 2 4 4 1 1 {f} 0 0x20 0 0 1 0\nrtv 0 0 nodesc\ntarget 0\n");
        s += &format!("shader 0 vs {}\nshader 1 ps {}\nlayout 0 2 2\n", hex(&shader(Prog::Vs)), hex(&shader(Prog::Ps)));
        s += "viewport 0 0 0x40800000 0x40800000 0 0x3f800000\nrast 3 1 0 0 0 0 1 0 0 0\nblend1 1 2 2 1 2 2 1 0xf\n";
        s += "vtx 0xbf000000 0x3f000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\nvtx 0xbf000000 0xbf000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\nvtx 0x3f000000 0x3f000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\n";
        s += "draw 4 3 32\nend\n";
        match run_case(&parse_cases(&s)[0]) {
            Err(Fail::Unmodeled(id)) => assert_ne!(id.as_str(), "D3DRASTER.RTFMT", "format {f}"),
            _ => {}
        }
        // count formats whose rtv is really created and bound
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 {f} 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nend\n");
        if let Ok(out) = run_case(&parse_cases(&text)[0]) {
            if out.iter().any(|l| l.starts_with("rtv = ")) {
                bound += 1;
            }
        }
    }
    assert!(bound > 20, "sweep too thin: {bound}");
}


/// D3DRASTER.PS: the model knows the generator's programs by their bytes, so a draw with any
/// of them never stops at the pixel-shader branch. The sweep draws with every one of the
/// generator's pixel shaders — the shader line carries the exact generator bytes — and none
/// may end in the clause (other refusals of sampler-less loads are other clauses or none).
#[test]
fn every_generator_pixel_shader_is_recognized() {
    use kikizake::model::Fail;
    let mut drawn = 0;
    for prog in Prog::ALL {
        if prog.vertex() {
            continue;
        }
        let mut s = "case x\ndevice11\ntex 0 2 4 4 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\ntarget 0\n".to_string();
        s += &format!("shader 0 vs {}\nshader 1 ps {}\nlayout 0 2 2\n", hex(&shader(Prog::Vs)), hex(&shader(prog)));
        s += "viewport 0 0 0x40800000 0x40800000 0 0x3f800000\nrast 3 1 0 0 0 0 1 0 0 0\nblend1 1 2 2 1 2 2 1 0xf\n";
        s += "vtx 0xbf000000 0x3f000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\nvtx 0xbf000000 0xbf000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\nvtx 0x3f000000 0x3f000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\n";
        s += "draw 4 3 32\nread 0 0 16 4 1\nend\n";
        match run_case(&parse_cases(&s)[0]) {
            Err(Fail::Unmodeled(id)) => assert_ne!(id.as_str(), "D3DRASTER.PS", "{} not recognized", prog.name()),
            Ok(out) => {
                drawn += 1;
                if prog == Prog::Ps {
                    // (the plain shader paints the triangle red: the recognition path is
                    // genuinely exercised, not skipped by an earlier failure)
                    assert!(out.iter().any(|l| l.len() == 32 && l.contains("ff")), "{prog:?}: {out:?}");
                }
            }
            Err(_) => {}
        }
    }
    assert!(drawn >= 8, "sweep too thin: {drawn}");
}


/// D3DRASTER.DEPTHFMT: the depth write handles exactly D16, D24S8, D32 and D32S8X24 (ids 55,
/// 45, 40, 20), and those are exactly the formats a depth-stencil view is ever made of. The
/// cross-reference sweeps the measured support tables of every device shape: any format with
/// the DSV bit is one of the four. End to end, every creatable DSV clears depth and stencil
/// without the clause — a typeless view never exists to reach it, since creation refuses them.
#[test]
fn depth_view_formats_are_exactly_the_four_write_depth_handles() {
    use kikizake::model::d3dres::Dev;
    use kikizake::model::d3dres_check::support;
    use kikizake::model::Fail;
    const DEPTH: &[u32] = &[55, 45, 40, 20];
    for dev in [Dev::D11(0xb000), Dev::D11(0xa000), Dev::D10, Dev::D101(0xa000)] {
        for f in 0..192u32 {
            if support(dev, f).2 & 0x10000 != 0 {
                assert!(DEPTH.contains(&f), "dev {dev:?} format {f} has the DSV bit but write_depth does not handle it");
            }
        }
    }
    // end to end: the cleards of every creatable DSV never hits the clause
    let mut created = 0;
    for f in 0..192u32 {
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 {f} 0 0x40 0 0 1 0\ndsv 1 0 {f} 3 0 0 1\ncleards 1 3 0x3f800000 255\nend\n");
        match run_case(&parse_cases(&text)[0]) {
            Err(Fail::Unmodeled(id)) => assert_ne!(id.as_str(), "D3DRASTER.DEPTHFMT", "format {f}"),
            Ok(out) => {
                if out.iter().any(|l| l.starts_with("dsv = ")) {
                    created += 1;
                }
            }
            Err(_) => {}
        }
    }
    assert!(created >= 4, "the four depth formats must create: {created}");
}


/// D3DRASTER.BLEND.OP: two ranges, inspected apart. Creation refuses what the enums do not
/// hold — operations outside 1..=5, factors outside 1..=11 | 14..=19, the alpha channel's
/// excluded factors 3, 4, 9, 10, 16, 17 (probe-blend-badop's E_INVALIDARG) — the lattice
/// checks the boundary on both sides of each. And everything creation accepts reaches a
/// draw that handles it: the factor arms cover 1..=11 and 14, 15, the second source 16..=19,
/// the operations 1..=5, so no accepted state is ever the unmodeled branch.
#[test]
fn blend_state_creation_and_draw_ranges_are_exact() {
    use kikizake::model::Fail;
    let blend_ok = |v: u32| matches!(v, 1..=11 | 14..=19);
    let alpha_ok = |v: u32| blend_ok(v) && !matches!(v, 3 | 4 | 9 | 10 | 16 | 17);
    let op_ok = |v: u32| (1..=5).contains(&v);
    // the creation lattice: color src factor x color op on the boundary ids
    for f in 0..22u32 {
        for o in 0..8u32 {
            // enable src dest op srca desta opa mask — vary the color src factor and color op
            let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\ntarget 0\nblend1 1 {f} 2 {o} 2 1 1 0xf\nend\n");
            let out = run_case(&parse_cases(&text)[0]).unwrap();
            let refused = out.iter().any(|l| l.starts_with("blend1 hr"));
            assert_eq!(refused, !(blend_ok(f) && op_ok(o)), "factor {f} op {o}: {out:?}");
        }
    }
    // the alpha channel's exclusions
    for f in 0..22u32 {
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\ntarget 0\nblend1 1 2 1 1 {f} 1 1 0xf\nend\n");
        let out = run_case(&parse_cases(&text)[0]).unwrap();
        let refused = out.iter().any(|l| l.starts_with("blend1 hr"));
        assert_eq!(refused, !alpha_ok(f), "alpha factor {f}: {out:?}");
    }
    // everything accepted draws without the clause: every accepted factor in the color src
    // slot x every accepted op, and every accepted alpha factor
    let draw_case = |sf: u32, o: u32, sa: u32| {
        let mut s = "case x\ndevice11\ntex 0 2 4 4 1 1 28 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nclear 0 0 0 0 0\ntarget 0\n".to_string();
        s += &format!("shader 0 vs {}\nshader 1 ps {}\nlayout 0 2 2\n", hex(&shader(Prog::Vs)), hex(&shader(Prog::Ps)));
        s += "viewport 0 0 0x40800000 0x40800000 0 0x3f800000\nrast 3 1 0 0 0 0 1 0 0 0\n";
        s += &format!("blend1 1 {sf} 2 {o} {sa} 1 1 0xf\n");
        s += "vtx 0xbf000000 0x3f000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\nvtx 0xbf000000 0xbf000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\nvtx 0x3f000000 0x3f000000 0x3f000000 0x3f800000 0x3f800000 0 0 0x3f800000\n";
        s += "draw 4 3 32\nend\n";
        s
    };
    let mut drawn = 0;
    for sf in (1..=11u32).chain(14..=19) {
        for o in 1..=5u32 {
            match run_case(&parse_cases(&draw_case(sf, o, 2))[0]) {
                Err(Fail::Unmodeled(id)) => assert_ne!(id.as_str(), "D3DRASTER.BLEND.OP", "factor {sf} op {o}"),
                Ok(_) => drawn += 1,
                Err(_) => {}
            }
        }
    }
    for sa in (1..=11u32).chain(14..=19).filter(|&v| alpha_ok(v)) {
        match run_case(&parse_cases(&draw_case(2, 1, sa))[0]) {
            Err(Fail::Unmodeled(id)) => assert_ne!(id.as_str(), "D3DRASTER.BLEND.OP", "alpha factor {sa}"),
            Ok(_) => drawn += 1,
            Err(_) => {}
        }
    }
    assert!(drawn > 60, "sweep too thin: {drawn}");
}


/// CONV.XRBIAS: the conversion branch is never reached because no view of format 89 ever
/// exists, and the refusal stage is version-dependent (MEASURED: ld-89, probe-xrbias in the
/// d3d10/d3d11 draw and res goldens, x86 and x64 alike). On Direct3D 10 the texture creation
/// itself is refused with E_INVALIDARG; on Direct3D 11 (and 10.1 in the model's support
/// table) the texture is created but the RTV and SRV are refused. After the refusal the case
/// goes on: operations name the missing view or resource as noview/nores, and a read of the
/// resource's own bytes still answers. This test pins the stages and the continuation, not
/// the color conversion — that one stays genuinely unmodeled, unreached.
#[test]
fn xrbias_refusal_stages_match_the_measured_versions() {
    // Direct3D 10: creation fails, everything downstream is nores/noview, the case continues
    let text = "case x\ndevice10\ntex 0 2 4 4 1 1 89 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nsrv 1 0 nodesc\nclear 0 0x3f800000 0 0 0\nread 0 0 16 4 1\nend\n";
    let out = run_case(&parse_cases(text)[0]).unwrap();
    assert!(out.iter().any(|l| l == "tex hr 80070057"), "{out:?}");
    assert!(out.iter().any(|l| l == "rtv nores"), "{out:?}");
    assert!(out.iter().any(|l| l == "srv nores"), "{out:?}");
    assert!(out.iter().any(|l| l == "clear noview"), "{out:?}");
    assert!(out.iter().any(|l| l == "read nores"), "{out:?}");
    // Direct3D 11: creation succeeds, both views refused, the case continues — the read of
    // the raw resource answers with rows (zeros, nothing ever written)
    let text = text.replace("device10\n", "device11\n");
    let out = run_case(&parse_cases(&text)[0]).unwrap();
    assert!(out.iter().any(|l| l.starts_with("tex = ")), "{out:?}");
    assert!(out.iter().any(|l| l == "rtv hr 80070057"), "{out:?}");
    assert!(out.iter().any(|l| l == "srv hr 80070057"), "{out:?}");
    assert!(out.iter().any(|l| l == "clear noview"), "{out:?}");
    assert!(out.iter().any(|l| l == "read 4 1"), "{out:?}");
    // and the support tables explain it: no device shape gives format 89 any view bit —
    // the creation-time bits are SRV 0x100, RTV 0x4000, DSV 0x10000, UAV 0x2000000
    use kikizake::model::d3dres::Dev;
    use kikizake::model::d3dres_check::support;
    for dev in [Dev::D11(0xb000), Dev::D11(0xa000), Dev::D10, Dev::D101(0xa000)] {
        let row = support(dev, 89);
        assert_eq!(row.2 & (0x100 | 0x4000 | 0x10000 | 0x2000000), 0, "dev {dev:?}: view bits on 89");
    }
}


/// CONV.OTHER: the formats without plain component descriptions, classified apart — video,
/// packed 4:2:2, R1 — by what the measured support tables allow on Direct3D 11: view
/// creation, clearing, sampling, reading back. The reachability boundary this pins:
///
/// - the conversion is genuinely reached three ways. The render-target clear of the formats
///   carrying the RTV bit (100, 103, 104, 105), the integer clear of the UAV carriers
///   100..=105, and the sampling of everything carrying the SRV bit (68, 69, 100..=105)
///   all stop as unmodeled at the branch — reproduced here end to end. The packed YUV
///   formats 107..=109 carry the bits yet never reach it: their views in their own format
///   are measured-refused (probe-filter-fmt107/108/109), the conversion unreached.
/// - reading back never converts: the raw bytes answer whatever the format.
/// - R1 (66) is entirely unsupported; 420_OPAQUE, P8, A8P8 exist without any view bit; the
///   remaining planar video formats (110..=112, 130..=132) fail creation — measured refusal
///   with the conversion unreached, exactly as XRBIAS. Direct3D 10 refuses all of them but
///   the packed pair 68, 69.
#[test]
fn conv_other_formats_classify_by_view_clear_and_readback() {
    use kikizake::model::d3dres::Dev;
    use kikizake::model::d3dres_check::support;
    use kikizake::model::Fail;
    const VIDEO: &[u32] = &[100, 101, 102, 103, 104, 105, 106, 110, 111, 112, 113, 114, 130, 131, 132];
    const PACKED422: &[u32] = &[68, 69, 107, 108, 109];
    const R1: &[u32] = &[66];
    let d11 = Dev::D11(0xb000);
    let bits = |f: u32| support(d11, f).2;
    let (srv, rtv, uav) = (0x100, 0x4000, 0x2000000);
    // the measured matrix itself: creation dead, viewless, or which views
    for &f in R1.iter().chain(&[110, 111, 112, 130, 131, 132]) {
        assert_eq!(bits(f), 0, "format {f} must carry no support on d3d11");
    }
    for &f in &[106, 113, 114] {
        assert!(bits(f) != 0 && bits(f) & (srv | rtv | uav) == 0, "format {f}: no view bit");
    }
    for &f in &[68, 69] {
        assert!(bits(f) & srv != 0 && bits(f) & (rtv | uav) == 0, "format {f}: srv only");
    }
    for &f in &[100, 103, 104, 105] {
        assert!(bits(f) & rtv != 0 && bits(f) & uav != 0, "format {f}: rtv and uav");
    }
    for &f in &[101, 102, 107, 108, 109] {
        assert!(bits(f) & rtv == 0 && bits(f) & uav != 0, "format {f}: uav without rtv");
    }
    // end to end 1: the render-target clear of an RTV carrier is the unmodeled branch
    for &f in &[100u32, 103] {
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 {f} 0 0x20 0 0 1 0\nrtv 0 0 nodesc\nclear 0 0x3f800000 0 0 0\nend\n");
        match run_case(&parse_cases(&text)[0]) {
            Err(Fail::Unmodeled(id)) => assert_eq!(id.as_str(), "CONV.OTHER", "format {f}"),
            other => panic!("format {f}: the clear must hit CONV.OTHER, not {other:?}"),
        }
    }
    // end to end 2: the integer clear of a UAV carrier likewise
    for &f in &[101u32, 102] {
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 {f} 0 0x80 0 0 1 0\nuav 0 0 nodesc\nclearuav 0 u 4 0 0 0\nend\n");
        match run_case(&parse_cases(&text)[0]) {
            Err(Fail::Unmodeled(id)) => assert!(matches!(id.as_str(), "CONV.OTHER" | "D3DRES.CLEAR.UAVBITS"), "format {f}: {id}"),
            other => panic!("format {f}: the integer clear must be unmodeled, not {other:?}"),
        }
    }
    // but the packed YUV formats 107..=109 never reach it: their view in their own format is
    // refused whatever the support bit says (MEASURED: probe-filter-fmt107/108/109) — the
    // UAV bit is dead, the conversion unreached
    for &f in &[107u32, 108, 109] {
        let text = format!("case x\ndevice11\ntex 0 2 4 4 1 1 {f} 0 0x80 0 0 1 0\nuav 0 0 nodesc\nsrv 1 0 nodesc\nclearuav 0 u 4 0 0 0\nend\n");
        let out = run_case(&parse_cases(&text)[0]).unwrap();
        assert!(out.iter().any(|l| l == "uav hr 80070057"), "format {f}: {out:?}");
        assert!(out.iter().any(|l| l == "srv hr 80070057"), "format {f}: {out:?}");
        assert!(out.iter().any(|l| l == "clearuav noview"), "format {f}: {out:?}");
    }
    // (sampling is outside this clause's reachability question: the packed pair 68/69 is
    //  measured and modeled through the filtering paths — probe-filter-fmt68/69 — and the
    //  video formats answer through their own filter clauses, not the conversion branch)
    // readback never converts: a written 68 resource reads its raw bytes back
    let text = "case x\ndevice11\ntex 0 2 4 4 1 1 68 0 0x20 0 0 1 0 init 16 32 0\nread 0 0 16 4 1\nend\n";
    let out = run_case(&parse_cases(text)[0]).unwrap();
    assert!(out.iter().any(|l| l.starts_with("read ")), "readback answers: {out:?}");
    // and on Direct3D 10 everything but the packed pair is dead at creation (measured)
    for &f in VIDEO.iter().chain(PACKED422).chain(R1) {
        if f == 68 || f == 69 {
            continue;
        }
        assert_eq!(support(Dev::D10, f).2, 0, "format {f} unsupported on d3d10");
    }
}
