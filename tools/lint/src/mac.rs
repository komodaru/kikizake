//! Checks on the macOS part (mac/), absolute:
//!
//! * `mac-answers` (2026-12-22: the workflow's header promised a comparison no step made): every
//!   case file has macOS' recorded answers and they are whole (exit 0, a line for each line of
//!   the cases, `done` at the end), and no recording is left without its cases.
//! * `mac-checked`: the commands that hold the parts together stay in the workflows
//!   (`COMMANDS`): fresh answers against the recorded ones, the specification against them, its
//!   proofs.
use std::collections::BTreeSet;
use std::path::Path;

/// (workflow, the command a `run` of it holds)
pub const COMMANDS: &[(&str, &str)] = &[
    (".github/workflows/macos.yml", "diff -ru mac/golden ref"),
    (".github/workflows/test.yml", "cargo test --locked --release -p kikizake-mac"),
    (".github/workflows/formal.yml", "cargo kani -p kikizake-mac"),
];

/// what is wrong with a recording: the exit code's file and the output, for the cases given
pub fn recording(suite: &str, cases: &str, exit: &str, answers: &str) -> Vec<String> {
    let mut bad = Vec::new();
    if exit.trim() != "0" {
        bad.push(format!("mac/golden/{suite}/exit: mac-answers: the executor stopped with {}", exit.trim()));
    }
    // (the lines that describe a file of the suite loads answer nothing)
    let told = cases.lines().filter(|l| !l.is_empty() && !["#", "file ", "at "].iter().any(|s| l.starts_with(s))).count().saturating_add(1);
    let lines = answers.lines().count();
    if lines != told || answers.lines().last() != Some("done") {
        bad.push(format!("mac/golden/{suite}/stdout.txt: mac-answers: {lines} lines where mac/cases/{suite}.txt asks for {told} with `done` last: record it again (mac/README.md)"));
    }
    bad
}

/// the suites that have cases or a recording, not both
pub fn unpaired(cases: &BTreeSet<String>, golden: &BTreeSet<String>) -> Vec<String> {
    cases.symmetric_difference(golden).map(|s| format!("mac: mac-answers: {s} has {} only", if cases.contains(s) { "cases" } else { "answers" })).collect()
}

/// whether a line of the workflow that is not a comment holds the command
pub fn runs(workflow: &str, command: &str) -> bool {
    workflow.lines().any(|l| !l.trim_start().starts_with('#') && l.split(" #").next().is_some_and(|code| code.contains(command)))
}

fn names(dir: &Path) -> Result<BTreeSet<String>, String> {
    let problem = |e: std::io::Error| format!("{}: {e}", dir.display());
    std::fs::read_dir(dir).map_err(problem)?
        .map(|e| e.map_err(problem).map(|e| e.file_name().to_string_lossy().trim_end_matches(".txt").to_owned()))
        .collect()
}

pub fn check(root: &Path) -> Result<(), String> {
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"));
    let (cases, golden) = (names(&root.join("mac/cases"))?, names(&root.join("mac/golden"))?);
    let mut bad = unpaired(&cases, &golden);
    for suite in cases.intersection(&golden) {
        let answers = read(&format!("mac/golden/{suite}/stdout.txt"))?;
        bad.extend(recording(suite, &read(&format!("mac/cases/{suite}.txt"))?, &read(&format!("mac/golden/{suite}/exit"))?, &answers));
    }
    for (workflow, command) in COMMANDS {
        if !runs(&read(workflow)?, command) {
            bad.push(format!("{workflow}: mac-checked: no step runs `{command}`"));
        }
    }
    bad.is_empty().ok_or_else(|| bad.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recording_that_is_not_whole_is_found() {
        let cases = "# made by\ncase a\nclose 3\nend\n";
        let whole = "case a\nclose errno 9\nend\ndone\n";
        assert!(recording("x", cases, "0\n", whole).is_empty());
        assert!(recording("loads", "case a\nfile 9\nat 0 cffa\nrun\nend\n", "0\n", "case a\nrun exit 0\nend\ndone\n").is_empty());
        for (exit, answers) in [
            ("125\n", whole),
            ("0\n", "case a\nclose errno 9\nend\n"),
            ("0\n", "case a\nend\ndone\n"),
            ("0\n", "case a\nclose errno 9\nend\nagain\n"),
            ("0\n", ""),
        ] {
            assert_eq!(recording("x", cases, exit, answers).len(), 1, "{exit} {answers}");
        }
    }

    #[test]
    fn cases_without_answers_and_answers_without_cases_are_found() {
        let set = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<BTreeSet<_>>();
        assert!(unpaired(&set(&["a", "b"]), &set(&["a", "b"])).is_empty());
        assert_eq!(unpaired(&set(&["a"]), &set(&[])), ["mac: mac-answers: a has cases only"]);
        assert_eq!(unpaired(&set(&[]), &set(&["a"])), ["mac: mac-answers: a has answers only"]);
    }

    #[test]
    fn a_command_no_step_runs_is_found() {
        assert!(runs("      - run: diff -ru mac/golden ref", "diff -ru mac/golden ref"));
        assert!(!runs("# compared with diff -ru mac/golden ref\n      - run: ls", "diff -ru mac/golden ref"));
        assert!(!runs("      - run: ls # diff -ru mac/golden ref", "diff -ru mac/golden ref"));
    }
}
