//! Finite checks of Direct3D 9 state blocks and texture stage selection.

use kikizake::model::d3d9draw::{AlphaRule, ArgRegs, StageDesc, Step, stage_arg, stage_plan};
use kikizake::{case::checked_cases, model::run_case, spec};

/// A render state, a texture-stage state and a sampler state can each be
/// omitted or written one to three times. Reads during and after recording
/// must agree. Apply replaces just the recorded values with the last writes.
#[test]
fn recording_only_changes_the_device_on_apply() {
    let keys = [("rs", "59"), ("tss", "6 10"), ("ss", "14 11")];
    for mask in 0..64usize {
        let mut text = String::from("case record\ndevice swvp\n");
        let mut expected = vec![String::from("device ok")];
        let writes = |i: usize| (mask >> (i * 2)) & 3;
        for (i, (group, key)) in keys.iter().enumerate() {
            text.push_str(&format!("{group} set {key} {}\n", 10 + i));
        }
        text.push_str("sb begin\n");
        for round in 1..=3 {
            for (i, (group, key)) in keys.iter().enumerate() {
                if round <= writes(i) {
                    text.push_str(&format!("{group} set {key} {}\n", 100 * round + i));
                }
            }
        }
        for step in ["", "sb end 0\n", "sb apply 0\n"] {
            if step.starts_with("sb apply") {
                for (i, (group, key)) in keys.iter().enumerate() {
                    text.push_str(&format!("{group} set {key} {}\n", 20 + i));
                }
            }
            text.push_str(step);
            for (i, (group, key)) in keys.iter().enumerate() {
                text.push_str(&format!("{group} get {key}\n"));
                let base = if !step.starts_with("sb apply") { 10 } else if writes(i) == 0 { 20 } else { 100 * writes(i) };
                expected.push(format!("{group} {key} = {:08x}", base + i));
            }
        }
        text.push_str("end\n");
        let cases = checked_cases(&text).unwrap();
        spec::take();
        assert_eq!(run_case(&cases[0]).unwrap(), expected, "{text}");
        assert!(spec::take().contains("D3D9.SB.RECORD"));
    }
}

/// Independently construct the prefix of enabled stages from the least
/// disabled bit. Try every color-enable and alpha-enable mask of the
/// eight stages, both with and without a CURRENT input to the first color.
#[test]
fn disabled_color_ends_the_chain_and_disabled_alpha_preserves_input() {
    spec::take();
    for enabled in 0..=255u8 {
        for alpha in 0..=255u8 {
            for reads_cur in [false, true] {
                let stages: [StageDesc; 8] = std::array::from_fn(|i| StageDesc {
                    cop: if enabled & (1 << i) == 0 { 1 } else { 2 },
                    aop: if alpha & (1 << i) == 0 { 1 } else { 3 },
                    reads_cur,
                    ..Default::default()
                });
                let plan = stage_plan(&stages);
                assert_eq!(plan.len(), enabled.trailing_ones() as usize);
                for (i, step) in plan.into_iter().enumerate() {
                    let rule = if alpha & (1 << i) != 0 {
                        AlphaRule::Op(3)
                    } else if i == 0 && !reads_cur {
                        AlphaRule::One
                    } else {
                        AlphaRule::Keep
                    };
                    assert_eq!(step, Step::Run { st: i as u32, alpha: rule, premod: false, moved: false });
                }
            }
        }
    }
    let hits = spec::take();
    for id in ["D3D9.STAGE.DISABLE", "D3D9.STAGE.MULTI", "D3D9.STAGE.ALPHADISABLE", "D3D9.STAGE.ALPHADISABLE.FIRST"] {
        assert!(hits.contains(id), "{id}");
    }
}

/// All seven argument sources with both modifiers, all channel bytes,
/// and both texture binding states. Use a distinct pattern for each
/// register and lane so a source or channel swap always changes the value.
#[test]
fn stage_arguments_select_and_modify_the_requested_register() {
    spec::take();
    for byte in 0..=255u8 {
        let bytes = |id: u8| [0, 0x40, 0x80, 0xc0].map(|lane| byte ^ lane ^ id);
        let source = |id| bytes(id).map(|x| f64::from(f32::from(x) / 255.0));
        let color = |id| {
            let [r, g, b, a] = bytes(id);
            u32::from_be_bytes([a, r, g, b])
        };
        for bound in [false, true] {
            let regs = ArgRegs {
                diffuse: source(0), current: source(1), tex: bound.then(|| source(2)),
                factor: color(3), specular: source(4), temp: source(5), constant: color(6),
            };
            for id in 0..=6u8 {
                let channels = if id == 2 && !bound { [1.0, 1.0, 1.0, source(1)[3]] } else { source(id) };
                for flags in [0, 16, 32, 48] {
                    let result = stage_arg(u32::from(id) | flags, &regs, false).unwrap();
                    for (i, value) in result.into_iter().enumerate() {
                        let input = channels[if flags >= 32 { 3 } else { i }];
                        let expected = if flags % 32 == 16 { 1.0 - input } else { input };
                        assert_eq!(value.to_bits(), expected.to_bits(), "{byte} {id} {flags} {i}");
                    }
                }
            }
        }
    }
    let hits = spec::take();
    assert!(hits.contains("D3D9.STAGE.ARG"));
    assert!(hits.contains("D3D9.STAGE.NOTEX"));
}

/// The model's index boundary lattice: texture stages below 8 and stage types below the
/// version's limit (30 on Direct3D 8, 34 on 9), samplers below 16 plus the 256..=260
/// exception with types below 14, and render-state numbers below 256. Outside each boundary
/// the command is unmodeled rather than reading past the implementation's arrays.
#[test]
fn stage_sampler_and_render_state_index_boundaries_are_exact() {
    let one = |device: &str, cmd: String| {
        let text = format!("case x\n{device} swvp\n{cmd}\nend\n");
        let cases = checked_cases(&text).unwrap();
        run_case(&cases[0])
    };
    for (device, types) in [("device8", 30u32), ("device", 34)] {
        for stage in 0..=8u32 {
            for ty in 0..=types {
                let got = one(device, format!("tss set {stage} {ty} 1"));
                assert_eq!(got.is_ok(), stage < 8 && ty < types, "{device} tss {stage} {ty}: {:?}", got.map(|v| v.len()));
            }
        }
        for sampler in [0u32, 1, 14, 15, 16, 17, 255, 256, 257, 260, 261, 300] {
            for ty in [0u32, 13, 14] {
                let got = one(device, format!("ss set {sampler} {ty} 1"));
                let ok = device == "device" && (sampler < 16 || (256..=260).contains(&sampler)) && ty < 14;
                assert_eq!(got.is_ok(), ok, "{device} ss {sampler} {ty}: {:?}", got.map(|v| v.len()));
            }
        }
        for rs in [0u32, 7, 255, 256, 300] {
            let got = one(device, format!("rs get {rs}"));
            assert_eq!(got.is_ok(), rs < 256, "{device} rs {rs}: {:?}", got.map(|v| v.len()));
        }
    }
}
