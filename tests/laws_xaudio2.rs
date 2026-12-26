//! Structural and validation laws of the XAudio2 suite. The asynchronous cases deliberately test
//! only the stable operation-set boundary: one `xasleep` is a processing-pass barrier, never a
//! timing measurement.

use kikizake::case::{checked_cases, parse_cases};
use kikizake::generators::GENERATORS;
use kikizake::model::{run, run_case, Fail, ModelContext};

fn generated() -> String {
    GENERATORS.iter().find(|(name, _)| *name == "xaudio2").map(|(_, generate)| generate()).expect("xaudio2 generator")
}
fn try_lines(text: &str) -> Result<Vec<String>, Fail> {
    run_case(&parse_cases(&format!("case p\n{text}end\n"))[0])
}
fn lines(text: &str) -> Vec<String> {
    try_lines(text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}
fn strings(lines: &[&str]) -> Vec<String> { lines.iter().map(|s| s.to_string()).collect() }

#[test]
fn generated_cases_are_checked_in_and_structured() {
    let input = generated();
    assert_eq!(input, include_str!("../cases/xaudio2.txt"));
    let cases = checked_cases(&input).expect("valid generated cases");
    assert_eq!(cases.len(), 38);
    assert_eq!(cases[0].name, "engine-create");
    assert_eq!(cases.last().unwrap().name, "hrtf-init-variants");
    assert!(cases.iter().all(|case| !case.ops.is_empty()));
    assert_eq!(cases.iter().find(|c| c.name == "submit-queue-cap").unwrap().ops.iter().filter(|op| op.tok[0] == "xassubmit").count(), 66);
    assert!(input.ends_with("end\n"));
    assert!(!input.contains('\r'));
}

fn model_output(arch: u32) -> String {
    let input = generated();
    let cases = parse_cases(&input);
    ModelContext::recorded(arch, "").evaluate(|| run("xaudio2", &cases))
}

#[test]
fn generated_model_output_is_architecture_independent_and_complete() {
    let x86 = model_output(32);
    let x64 = model_output(64);
    assert_eq!(x86, x64);
    assert!(x86.starts_with("kikizake xaudio2\ncase engine-create\n"));
    assert!(x86.ends_with("done\n"));
    assert!(!x86.contains("invalid case"));
    assert!(!x86.contains("unmodeled"));
    assert_eq!(x86.lines().filter(|line| line.starts_with("case ")).count(), 38);
}

#[test]
fn voice_rate_and_flag_lattice_is_exact() {
    let mut input = String::from("xa 0 0xffffffff 0\n");
    let mut expected = vec!["xa 00000000 1"];
    for rate in [999, 1000, 192000, 192001, 200000, 200001] {
        input.push_str(&format!("xamaster 2 {rate} 0 0\nxadestroy m\n"));
        expected.push(if (1000..=200000).contains(&rate) { "xamaster 00000000 1" } else { "xamaster 88960001 0" });
        expected.push("xadestroy ok");
    }
    input.push_str("xamaster 2 48000 0 0\n");
    expected.push("xamaster 00000000 1");
    for rate in [999, 1000, 200000, 200001] {
        input.push_str(&format!("xasub 0 2 {rate} 0 0 m null\n"));
        expected.push(if (1000..=200000).contains(&rate) { "xasub 0 00000000 1" } else { "xasub 0 88960001 0" });
    }
    for flags in [1, 2, 4, 8, 15, 16] {
        input.push_str(&format!("xasrc 1 pcm16s48 {flags} 0x3f800000 nocb null null\n"));
        expected.push(if matches!(flags, 2 | 4 | 8) { "xasrc 1 00000000 1" } else { "xasrc 1 88960001 0" });
    }
    assert_eq!(lines(&input), strings(&expected));
}

#[test]
fn filter_type_and_range_lattice_is_exact() {
    let mut input = String::from("xa 0 0xffffffff 0\nxamaster 2 48000 0 0\nxasrc 0 pcm16s48 8 0x3f800000 nocb null null\n");
    let mut expected = strings(&["xa 00000000 1", "xamaster 00000000 1", "xasrc 0 00000000 1"]);
    for ty in 0..=6 {
        input.push_str(&format!("xafilter 0 {ty} 0x3f000000 0x3f800000 0\n"));
        expected.push(if ty <= 5 { "xafilter 00000000".into() } else { "xafilter 88960001".into() });
    }
    for (freq, q, ok) in [
        ("0x00000000", "0x3f800000", true), ("0x3f800000", "0x3f800000", true), ("0x3f800001", "0x3f800000", false),
        ("0xbf800000", "0x3f800000", false), ("0x7fc00000", "0x3f800000", false),
        ("0x3f000000", "0x00000000", false), ("0x3f000000", "0x3a000000", true),
        ("0x3f000000", "0x3fc00000", true), ("0x3f000000", "0x3fc00001", false),
    ] {
        input.push_str(&format!("xafilter 0 0 {freq} {q} 0\n"));
        expected.push(if ok { "xafilter 00000000".into() } else { "xafilter 88960001".into() });
    }
    assert_eq!(lines(&input), expected);
}

#[test]
fn operation_sets_defer_frequency_until_commit_and_a_pass() {
    assert_eq!(
        lines("xa 0 0xffffffff 0\nxamaster 2 48000 0 0\nxasrc 0 pcm16s48 0 0x40000000 nocb null null\nxasfreq 0 0x3f000000 1\nxasleep 60\nxasfreqget 0\nxacommit 1\nxasleep 60\nxasfreqget 0\n"),
        strings(&[
            "xa 00000000 1", "xamaster 00000000 1", "xasrc 0 00000000 1", "xasfreq 00000000",
            "xasleep ok", "xasfreqget 3f800000", "xacommit 00000000", "xasleep ok", "xasfreqget 3f000000",
        ]),
    );
}

#[test]
fn buffer_loop_boundaries_follow_the_play_range_rules() {
    let cases = [
        (20, 20, true), (10, 50, true), (10, 51, false), (59, 1, true), (60, 1, false),
        (0, 10, false), (0, 11, true), (0, 60, true), (0, 0, true),
    ];
    let mut input = String::from("xa 0 0xffffffff 0\nxamaster 2 48000 0 0\nxasrc 0 pcm16s48 0 0x3f800000 nocb null null\n");
    let mut expected = strings(&["xa 00000000 1", "xamaster 00000000 1", "xasrc 0 00000000 1"]);
    for (begin, len, ok) in cases {
        input.push_str(&format!("xassubmit 0 0 400 10 50 {begin} {len} 1 0\nxasflush 0\n"));
        expected.push(if ok { "xassubmit 00000000".into() } else { "xassubmit 88960001".into() });
        expected.push("xasflush 00000000".into());
    }
    assert_eq!(lines(&input), expected);
}

#[test]
fn xapo_fixed_tables_and_meter_arithmetic_are_exact() {
    assert_eq!(
        lines("xafxmake 0 meter\nxafxqi 0\nxafxreg 0\nxafxlock 0 float32s44 float32s44 16\nxafxproc 0 4 pattern 1\nxafxmeterlevels 0 2\n"),
        strings(&[
            "xafxmake 0 00000000 1",
            "xafxqi 00000000 1 00000000 1 80004002 0",
            "xafxreg 00000000 1 0 0000003f 1 1 1 1 VolumeMeter",
            "xafxlock 00000000",
            "xafxproc 1 bf000000 be800000 00000000 3e800000 3f000000 bf000000 be800000 00000000",
            "xafxmeterlevels 3f000000 3f000000 3e400000 3e1cc471",
        ]),
    );
}
