//! Independent finite checks of Direct3D 9 texture stages.

use kikizake::case::checked_cases;
use kikizake::model::d3d9draw::{AlphaRule, SetKey, StageDesc, Step, Stray, stage_plan, stray, tci_slots};
use kikizake::{model::run_case, spec};

fn dump(commands: &str) -> Vec<String> {
    let input = format!("case draw\ndevice swvp\nd9target 4 4 21\nd9clear 1 0 0 0\nrs set 7 0\n{commands}\nd9rt\nend\n");
    let case = checked_cases(&input).unwrap();
    let out = run_case(&case[0]).unwrap_or_else(|e| panic!("{input}{e:?}"));
    assert_eq!(out.len(), 6, "{input}{out:?}");
    assert_eq!(out[1], "px rt 4 4 32");
    out[2..].to_vec()
}

/// All 256 stage masks with every assignment of four distinct coordinate
/// keys in the first four slots. The disabled stage and anything after it
/// cannot consume an interpolator. Slot zero remains as the fallback.
#[test]
fn disabled_stages_consume_no_extra_texture_coordinates() {
    for code in 0..256usize {
        let keys: [SetKey; 8] = std::array::from_fn(|i| {
            let id = (code >> (2 * (i % 4))) & 3;
            SetKey { tci: (id % 3) as u32, xform: (id == 3).then_some((2, i as u32)) }
        });
        for mask in 0..=255u8 {
            let ops = std::array::from_fn(|i| if mask & (1 << i) == 0 { 1 } else { 2 });
            let mut unique = Vec::new();
            for key in &keys[..mask.trailing_ones().max(1) as usize] {
                if !unique.contains(key) { unique.push(*key); }
            }
            let want = (unique.len() <= 3).then_some(unique);
            assert_eq!(tci_slots(keys, ops), want, "{code} {mask}");
        }
    }
    // In particular, seven otherwise enabled stages after stage zero
    // cannot invalidate a diffuse-only draw with the default distinct TCIs.
    let mut commands = String::from("tss set 0 1 1\n");
    for i in 1..8 { commands.push_str(&format!("tss set {i} 1 2\n")); }
    commands.push_str("d9fvf 0x44\nd9draw 1 1 0 0 0 0x3f800000 0x12345678");
    spec::take();
    assert_eq!(&dump(&commands)[0][..8], "78563412");
    assert!(spec::take().contains("D3D9.STAGE.DISABLE"));
}

/// Five states per stage: off, bound texture, missing texture,
/// BUMPENVMAP, BUMPENVMAPLUMINANCE. Determine the result from positions
/// of the first disabled, missing and subsequent nonterminal bump stage.
#[test]
fn bump_chains_stop_at_the_first_unbound_dependency() {
    spec::take();
    for code in 0..5usize.pow(8) {
        let classes: [usize; 8] = std::array::from_fn(|i| code / 5usize.pow(i as u32) % 5);
        let stages = classes.map(|kind| StageDesc {
            cop: [1, 2, 2, 22, 23][kind], aop: 2, has_tex: kind != 2, reads_tex: true, reads_cur: false,
        });
        let n = classes.iter().position(|&x| x == 0).unwrap_or(8);
        let missing = classes[..n].iter().position(|&x| x == 2);
        let rollback = missing.and_then(|start| (start+1..n.saturating_sub(1)).find(|&i| classes[i] >= 3));
        let steps = stage_plan(&stages);
        assert_eq!(steps.len(), rollback.map_or(n, |i| i+1));
        for (i, actual) in steps.into_iter().enumerate() {
            let moved = i > 0 && classes[i-1] >= 3;
            let st = i as u32;
            let expected = if Some(i) == rollback {
                Step::Off { st, moved, s: missing.unwrap() as u32 }
            } else if classes[i] < 3 {
                Step::Run { st, moved, alpha: AlphaRule::Op(2), premod: false }
            } else if i+1 == n {
                Step::BumpLast { st, moved, from: st.checked_sub(1) }
            } else {
                Step::Defer { st, moved }
            };
            assert_eq!(actual, expected, "{classes:?}");
        }
    }
    assert!(spec::take().contains("D3D9.STAGE.BUMPCHAIN"));
}

fn words(values: &[f32]) -> String {
    values.iter().map(|x| format!(" {:#x}", x.to_bits())).collect()
}

// An 8x8 A8R8G8B8 byte ramp contains all 256 bytes exactly once.
fn texel(x: i32, y: i32) -> String {
    let value = 4 * (8 * y.rem_euclid(8) + x.rem_euclid(8));
    (value..value+4).map(|v| format!("{v:02x}")).collect()
}

const RAMP: &str = "d9tex 0 8 8 21\nd9texfill 0 ramp\nd9settex 0 0\ntss set 0 1 2\ntss set 0 4 2";

/// In pretransformed vertices the low word selects a UV pair, even
/// under a generation mode and a projected transform. Past it use (0,0).
#[test]
fn pretransformed_coordinates_ignore_generation_and_projection() {
    spec::take();
    for mode in 0..=4 {
        for set in 0..=8 {
            for ttf in [0, 1, 2, 3, 4, 258, 259, 260] {
                let uvs = words(&[0.125, 0.75, 0.25, 0.5, 0.875, 0.375]);
                let tci = (mode << 16) + set;
                let commands = format!("{RAMP}\ntss set 0 11 {tci}\ntss set 0 24 {ttf}\nd9fvf 0x344\nd9draw 1 1 0 0 0 0x3f800000 0xffffffff{uvs}");
                let expected = [(1, 6), (2, 4), (7, 3)].get(set).copied().unwrap_or((0, 0));
                assert_eq!(&dump(&commands)[0][..8], texel(expected.0, expected.1));
            }
        }
    }
    assert!(spec::take().contains("D3D9.STAGE.TCI"));
}

/// Translation, scale and perspective divide place a point at each
/// integer sample of a 4x4 target. Camera coordinates are (x-2, 2-y)
/// and the inverse-transformed normal is (1/4, 1/8, 1/4). Use the
/// reflection of -Z with LOCALVIEWER off, plus its sphere projection.
#[test]
fn generated_coordinates_follow_world_view_and_projected_texture_matrices() {
    let world = words(&[1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,1.,0., 0.5,-0.5,0.,1.]);
    let view = words(&[2.,0.,0.,0., 0.,2.,0.,0., 0.,0.,1.,0., 0.,0.,0.,1.]);
    let proj = words(&[1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,1.,0., 0.,0.,0.,2.]);
    let matrix = words(&[0.25,0.,0.,0., 0.,0.125,0.,0., 0.,0.,0.,0., 0.125,1.5,2.,4.]);
    let m = 2.0 * (0.125_f64.powi(2) + 0.0625_f64.powi(2) + 0.125_f64.powi(2)).sqrt();
    spec::take();
    for mode in 1..=4 {
        for ttf in [0, 1, 2, 3, 4, 257, 258, 259, 260] {
            let mut vertices = String::new();
            let mut expected = vec![String::new(); 4];
            for y in 0..4 {
                vertices.push_str("\nd9draw 1 4");
                for x in 0..4 {
                    vertices += &words(&[(x as f32-3.0)/2.0, (3.0-y as f32)/2.0, 0.25, 0.5, 0.25, 0.25]);
                    let (mut u, mut v) = match mode {
                        1 => (0.25, 0.125),
                        2 => (f64::from(x)-2.0, 2.0-f64::from(y)),
                        3 => (-0.125, -0.0625),
                        _ => (0.5-0.125/m, 0.5-0.0625/m),
                    };
                    if ttf & 0xff >= 2 {
                        u = u / 4.0 + 0.125;
                        v = v / 8.0 + 1.5;
                        let q = match ttf { 258 => v, 259 => 2.0, 260 => 4.0, _ => 1.0 };
                        u /= q;
                        v /= q;
                    }
                    let point = |s: f64| (s * 512.0).round().div_euclid(64.0) as i32;
                    expected[y as usize] += &texel(point(u), point(v));
                }
            }
            let commands = format!("{RAMP}\nrs set 142 0\nrs set 137 0\nd9xform 256{world}\nd9xform 2{view}\nd9xform 3{proj}\nd9xform 16{matrix}\ntss set 0 11 {}\ntss set 0 24 {ttf}\nd9fvf 0x12{vertices}", mode << 16);
            assert_eq!(dump(&commands), expected, "mode {mode}, transform {ttf}");
        }
    }
    let hits = spec::take();
    for id in ["D3D9.DRAW.XYZ", "D3D9.STAGE.TCIGEN", "D3D9.STAGE.TEXXFORM"] {
        assert!(hits.contains(id), "{id}");
    }
}

/// RGB operation matrix on the 18 x 18 byte grid with spacing 15.
/// All unsigned formulas have denominator 255 before nearest rounding.
/// This avoids binary32 ties without invoking the model's arithmetic.
#[test]
fn texture_stage_operations_use_the_selected_channels() {
    spec::take();
    for op in [2, 3, 4, 5, 6, 7, 10, 11, 12, 14, 16, 17, 18, 19, 20, 21, 25, 26] {
        for x in (0..=255).step_by(15) {
            for y in (0..=255).step_by(15) {
                let src = 0x6100_0000_u32 | (x as u32 * 0x010101);
                let factor = 0xa300_0000_u32 | (y as u32 * 0x010101);
                let commands = format!("rs set 60 {factor:#x}\ntss set 0 1 {op}\ntss set 0 2 0\ntss set 0 3 3\ntss set 0 26 6\ntss set 0 32 0xff555555\ntss set 0 4 2\ntss set 0 5 0\nd9fvf 0x44\nd9draw 1 1 0 0 0 0x3f800000 {src:#x}");
                let n: i32 = match op {
                    2 | 17 => x * 255,
                    3 => y * 255,
                    4 => x * y,
                    5 => 2 * x * y,
                    6 => 4 * x * y,
                    7 => (x + y) * 255,
                    10 => (x - y) * 255,
                    11 => 255 * 255 - (255 - x) * (255 - y),
                    12 | 16 => y * 255 + 97 * (x - y),
                    14 => y * 255 + 163 * (x - y),
                    18 => x * 255 + 97 * y,
                    19 => x * y + 97 * 255,
                    20 => 158 * y + x * 255,
                    21 => (255 - x) * y + 97 * 255,
                    25 => 85 * 255 + x * y,
                    26 => 85 * (x + 2 * y),
                    _ => unreachable!(),
                };
                let c = ((n + 127) / 255).clamp(0, 255);
                assert_eq!(&dump(&commands)[0][..8], format!("{c:02x}{c:02x}{c:02x}61"), "op {op} x {x} y {y}");
            }
        }
    }
    assert!(spec::take().contains("D3D9.STAGE.OP"));
}

/// A V8U8 ramp's second bump texel (2,3)/127 displaces the next stage. Check the
/// entire signed ternary matrix and both bump modes against exact texels.
#[test]
fn bump_displacement_and_luminance_apply_to_the_next_stage() {
    spec::take();
    for code in 0..81 {
        let [a, b, c, d] = [1, 3, 9, 27].map(|i| code / i % 3 - 1);
        let shifted = texel(2*a+3*c, 2*b+3*d);
        for (op, scale) in [(22, -1.0_f32), (23, -1.0), (23, 0.5), (23, 2.0)] {
            let mut states = format!("d9tex 0 8 8 60\nd9texfill 0 ramp\nd9settex 0 0\nd9tex 1 8 8 21\nd9texfill 1 ramp\nd9settex 1 1\ntss set 0 1 {op}\ntss set 0 22 {:#x}", scale.to_bits());
            for (i, coefficient) in [a, b, c, d].into_iter().enumerate() {
                states += &format!("\ntss set 0 {} {:#x}", 7+i, (coefficient as f32 * 127.0/8.0).to_bits());
            }
            states += "\ntss set 1 1 2\ntss set 1 2 2\ntss set 1 4 2\ntss set 1 5 2\nd9fvf 0x144\nd9draw 1 1 0 0 0 0x3f800000 0xffffffff 0x3e000000 0";
            let mut expected = u32::from_str_radix(&shifted, 16).unwrap().to_be_bytes();
            if op == 23 {
                for lane in &mut expected[..3] {
                    *lane = (f32::from(*lane) * scale.clamp(0.0, 1.0)).round_ties_even() as u8;
                }
            }
            assert_eq!(&dump(&states)[0][..8], format!("{:08x}", u32::from_be_bytes(expected)), "{states}");
        }
    }
    assert!(spec::take().contains("D3D9.STAGE.BUMP"));
}

/// Every chain of three stages, each off or on with any generation mode, any of three sets and a
/// texture matrix or none, against vertices of 0 to 2 sets. The oracle looks at the chain as a
/// word of letters, one a stage: what Direct3D 8 leaves where a stage reads a set that is not there.
#[test]
fn lacking_sets_read_what_the_first_working_stage_leaves() {
    let on: Vec<SetKey> = (0..5u32)
        .flat_map(|mode| (0..3).flat_map(move |set| [None, Some((2, 0))].map(|xform| SetKey { tci: mode << 16 | set, xform })))
        .collect();
    let choices: Vec<Option<SetKey>> = std::iter::once(None).chain(on.into_iter().map(Some)).collect();
    for count in 0..3 {
        // g: generates (sphere maps are not of Direct3D 8), m: a set the vertex has, through a matrix, p: anything else, x: off
        let letter = |c: &Option<SetKey>| match c {
            None => 'x',
            Some(k) if (0x10000..0x40000).contains(&k.tci) => 'g',
            Some(k) if k.xform.is_some() && k.tci & 0xffff < count => 'm',
            Some(_) => 'p',
        };
        for a in &choices {
            for b in &choices {
                for c in &choices {
                    let chain = [a, b, c];
                    let word: String = chain.map(letter).iter().take_while(|l| **l != 'x').collect();
                    let expected = match word.trim_start_matches('p').chars().next() {
                        None => Stray::Zero,
                        Some('g') if !word.starts_with('g') => {
                            let at = word.len() - word.trim_start_matches('p').len();
                            Stray::Made(at, chain[at].unwrap())
                        }
                        Some(_) => Stray::First,
                    };
                    let mut keys = [SetKey::default(); 8];
                    let mut cops = [1; 8];
                    for (at, key) in chain.iter().enumerate() {
                        if let Some(key) = key {
                            (keys[at], cops[at]) = (*key, 4);
                        }
                    }
                    assert_eq!(stray(keys, cops, count), expected, "{chain:?} on {count} sets");
                }
            }
        }
    }
}
