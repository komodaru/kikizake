//! Structural and output laws of the DirectComposition canonical-invocation suite.

use kikizake::case::{checked_cases, parse_cases};
use kikizake::generators::GENERATORS;
use kikizake::model::{run, ModelContext};
use kikizake::model::dcomp::METHODS;
use std::collections::{BTreeMap, BTreeSet};
mod pairs;
use pairs::zip_eq;

fn generated() -> String {
    GENERATORS.iter().find(|(name, _)| *name == "dcomp").map(|(_, generate)| generate()).expect("dcomp generator")
}

fn runner_rows() -> Vec<(String, u8, u8, String, bool)> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/runner/dcompmeta.h")).expect("runner/dcompmeta.h");
    let mut rows = Vec::new();
    for line in text.lines().map(str::trim) {
        let Some(rest) = line.strip_prefix("{ \"IDComposition") else { continue };
        let api = format!("IDComposition{}", rest.split_once('"').map(|(api, _)| api).expect("api quote"));
        let rest = rest.split_once('"').map(|(_, rest)| rest).expect("api tail");
        let fields: Vec<_> = rest.split(|c: char| c == ',' || c == ' ' || c == '}').filter(|f| !f.is_empty()).collect();
        if fields.len() < 4 || !fields[0].chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        rows.push((
            api,
            fields[0].parse().expect("variant"),
            fields[1].parse().expect("slot"),
            fields[2].strip_prefix("SIG_").expect("signature").to_string(),
            fields[3] == "1",
        ));
    }
    rows
}

#[test]
fn runner_metadata_table_is_the_inventory_source() {
    let rows = runner_rows();
    let rust: Vec<_> = METHODS.iter().map(|m| (m.api.to_string(), m.variant, m.slot, m.sig.to_string(), m.anim)).collect();
    assert_eq!(rows, rust);
    assert_eq!(rows.len(), 314);
    assert_eq!(rows.iter().map(|r| &r.0).collect::<BTreeSet<_>>().len(), 231);
    assert_eq!(rows.iter().map(|r| r.0.split_once('_').map(|(interface, _)| interface)).collect::<BTreeSet<_>>().len(), 45);

    let mut groups: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for row in &rows {
        groups.entry(row.0.as_str()).or_default().push(row);
    }
    let duplicated: Vec<_> = groups.values().filter(|group| group.len() == 2).collect();
    assert_eq!(duplicated.len(), 83);
    let mut patterns = BTreeMap::new();
    for group in duplicated {
        let key = (group[0].3.as_str(), group[1].3.as_str(), group[0].4, group[1].4);
        *patterns.entry(key).or_insert(0) += 1;
        assert_eq!(group[0].1, 0);
        assert_eq!(group[1].1, 1);
        assert_eq!(group[0].2 + 1, group[1].2, "{} is not a reversed adjacent overload pair", group[0].0);
    }
    assert_eq!(patterns.len(), 5);
    assert_eq!(patterns[&("P", "F", true, false)], 71);
    assert_eq!(patterns[&("XXP", "XXF", true, false)], 4);
    assert_eq!(patterns[&("XP", "XF", true, false)], 4);
    assert_eq!(patterns[&("P", "P", false, false)], 3);
    assert_eq!(patterns[&("PPZ", "P", false, false)], 1);
}

#[test]
fn generated_cases_invoke_every_metadata_method_once() {
    let input = generated();
    assert_eq!(input, include_str!("../cases/dcomp.txt"));
    let cases = checked_cases(&input).expect("valid generated cases");
    assert_eq!(cases.len(), 47);
    assert_eq!(cases[0].name, "create");
    assert_eq!(cases[1].name, "functions");
    assert_eq!(cases[0].ops.len(), 6);
    assert_eq!(cases[1].ops.len(), 8);
    let calls: Vec<_> = cases.iter().flat_map(|case| &case.ops).filter(|op| op.tok[0] == "dcall").collect();
    assert_eq!(calls.len(), 314);
    for (op, method) in zip_eq(calls.iter(), METHODS) {
        assert_eq!(op.tok[0], "dcall");
        assert_eq!(op.tok[1], method.api);
        assert_eq!(op.tok[2], method.variant.to_string());
    }
}

fn model_output(arch: u32) -> String {
    let input = generated();
    let cases = parse_cases(&input);
    ModelContext::recorded(arch, "").evaluate(|| run("dcomp", &cases))
}

#[test]
fn canonical_calls_succeed_on_both_architectures() {
    for arch in [32, 64] {
        let output = model_output(arch);
        let calls: Vec<_> = output.lines().filter(|line| line.starts_with("dcall ")).collect();
        assert_eq!(calls.len(), 314);
        for method in METHODS {
            let expected = format!("dcall {} {} call hr 00000000", method.api, method.variant);
            assert!(calls.contains(&expected.as_str()), "missing or differing {expected} on arch{arch}");
        }
        assert!(output.ends_with("done\n"));
    }
    assert_eq!(model_output(32), model_output(64));
}

#[test]
fn device_and_utility_answers_are_exact() {
    let output = model_output(32);
    let lines: Vec<_> = output.lines().collect();
    let expected = [
        "kikizake dcomp",
        "case create",
        "dcdev 1 null hr 00000000 qi 41",
        "dcdev 1 d3d hr 00000000 qi 41",
        "dcdev 2 null hr 00000000 qi c7",
        "dcdev 2 d3d hr 00000000 qi c7",
        "dcdev 3 null hr 00000000 qi ff",
        "dcdev 3 d3d hr 00000000 qi ff",
        "case functions",
        "dcfn DCompositionAttachMouseDragToHwnd hr 00000000",
        "dcfn DCompositionAttachMouseWheelToHwnd hr 00000000",
        "dcfn DCompositionBoostCompositorClock hr 00000000",
        "dcfn DCompositionCreateSurfaceHandle hr 00000000",
        "dcfn DCompositionGetFrameId hr 00000000",
        "dcfn DCompositionGetStatistics hr 00000000",
        "dcfn DCompositionGetTargetStatistics hr d0000225",
        "dcfn DCompositionWaitForCompositorClock ret 00000102",
    ];
    assert_eq!(lines[..expected.len()], expected);
}
