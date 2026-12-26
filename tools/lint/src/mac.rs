//! Checks on the macOS part (mac/), absolute:
//!
//! * `mac-answers` (2026-12-22: the workflow's header promised a comparison no step made): every
//!   case file has macOS' recorded answers and they are whole (exit 0, a line for each line of
//!   the cases, `done` at the end), to the very cases there are (`cases.sha256`), and no
//!   recording is left without its cases.
//! * `mac-checked`: the commands that hold the parts together stay in the workflows
//!   (`COMMANDS`): fresh answers against the recorded ones, the specification against them, its
//!   proofs.
//! * `mac-by-hand` (2026-12-22: each push waited for a Mac, which are few): a workflow with a job on a
//!   Mac is started by hand alone.
use std::collections::BTreeSet;
use std::path::Path;

use sha2::{Digest, Sha256};

/// (workflow, the command a `run` of it holds)
pub const COMMANDS: &[(&str, &str)] = &[
    (".github/workflows/macos.yml", "diff -ru mac/golden ref"),
    // (2026-12-22: a second pass without the first one's watch stood still, and named no case)
    (".github/workflows/macos.yml", "mac/runner/pass.sh ref"),
    (".github/workflows/macos.yml", "mac/runner/pass.sh again"),
    (".github/workflows/macos.yml", "diff -r ref again"),
    // (and the answers were lost with it)
    (".github/workflows/macos.yml", "if: ${{ always() }}"),
    (".github/workflows/test.yml", "cargo test --locked --release -p kikizake-mac"),
    (".github/workflows/formal.yml", "cargo kani -p kikizake-mac"),
    // (2026-12-22: the proofs were counted in mac/src/*.rs alone, not in the modules' directories)
    (".github/workflows/formal.yml", "$(grep -r 'kani::proof' mac/src | wc -l) successfully verified harnesses, 0 failures"),
];

/// what is wrong with a recording: the exit code's file and the output, for the cases given
pub fn recording(suite: &str, cases: &str, exit: &str, answers: &str) -> Vec<String> {
    let mut bad = Vec::new();
    if exit.trim() != "0" {
        bad.push(format!("mac/golden/{suite}/exit: mac-answers: the executor stopped with {}", exit.trim()));
    }
    // (the lines that describe a file of the suite loads, what is sent to standard input or given
    // as it, or that standard output is a pipe, answer nothing)
    let told = cases.lines().filter(|l| !l.is_empty() && !["#", "file ", "at ", "feed ", "input ", "piped"].iter().any(|s| l.starts_with(s))).count().saturating_add(1);
    let lines = answers.lines().count();
    if lines != told || answers.lines().last() != Some("done") {
        bad.push(format!("mac/golden/{suite}/stdout.txt: mac-answers: {lines} lines where mac/cases/{suite}.txt asks for {told} with `done` last: record it again (mac/README.md)"));
    }
    bad
}

/// a recording that answers other cases than those there are
pub fn stale(suite: &str, cases: &str, digest: &str) -> Option<String> {
    let now: String = Sha256::digest(cases).iter().map(|b| format!("{b:02x}")).collect();
    (digest.trim() != now).then(|| format!("mac/golden/{suite}/cases.sha256: mac-answers: mac/cases/{suite}.txt has changed since macOS answered it: record it again (mac/README.md)"))
}

/// whether a workflow has a job on a Mac and starts by anything but a hand
pub fn unasked(workflow: &str) -> bool {
    let code = || workflow.lines().map(|l| l.split(" #").next().unwrap_or(l).trim_end()).filter(|l| !l.is_empty() && !l.starts_with('#'));
    let on_mac = code().any(|l| l.contains("macos-"));
    let events: Vec<&str> = code().skip_while(|l| !l.starts_with("on:")).skip(1).take_while(|l| l.starts_with(' ')).filter(|l| !l.starts_with("   ")).collect();
    let by_hand = events == ["  workflow_dispatch:"] || code().any(|l| l == "on: workflow_dispatch");
    on_mac && !by_hand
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

fn workflows(dir: &Path) -> Result<Vec<String>, String> {
    let problem = |e: std::io::Error| format!("{}: {e}", dir.display());
    std::fs::read_dir(dir).map_err(problem)?.map(|e| e.map_err(problem).map(|e| e.file_name().to_string_lossy().into_owned())).collect()
}

pub fn check(root: &Path) -> Result<(), String> {
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"));
    let (cases, golden) = (names(&root.join("mac/cases"))?, names(&root.join("mac/golden"))?);
    let mut bad = unpaired(&cases, &golden);
    for suite in cases.intersection(&golden) {
        let answers = read(&format!("mac/golden/{suite}/stdout.txt"))?;
        let asked = read(&format!("mac/cases/{suite}.txt"))?;
        bad.extend(stale(suite, &asked, &read(&format!("mac/golden/{suite}/cases.sha256"))?));
        bad.extend(recording(suite, &asked, &read(&format!("mac/golden/{suite}/exit"))?, &answers));
    }
    for (workflow, command) in COMMANDS {
        if !runs(&read(workflow)?, command) {
            bad.push(format!("{workflow}: mac-checked: no step runs `{command}`"));
        }
    }
    for name in workflows(&root.join(".github/workflows"))? {
        if unasked(&read(&format!(".github/workflows/{name}"))?) {
            bad.push(format!(".github/workflows/{name}: mac-by-hand: a job on a Mac starts by itself: leave workflow_dispatch alone in `on:`"));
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
        assert!(recording("stdin", "case a\nfeed abc\nclose 3\nend\n", "0\n", "case a\nclose errno 9\nend\ndone\n").is_empty());
        assert!(recording("output", "case a\npiped\nclose 3\nend\n", "0\n", "case a\nclose errno 9\nend\ndone\n").is_empty());
        assert!(recording("dynamic", "case a\nfile 9\ninput 1 61\nrun\nend\n", "0\n", "case a\nrun exit 0\nend\ndone\n").is_empty());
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
    fn answers_to_other_cases_are_found() {
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\n"; // (of abc, FIPS 180-2)
        assert_eq!(stale("x", "abc", digest), None);
        assert!(stale("x", "abd", digest).is_some());
        assert!(stale("x", "abc", "").is_some());
    }

    #[test]
    fn a_mac_that_starts_by_itself_is_found() {
        let job = "jobs:\n  a:\n    runs-on: macos-26-intel\n";
        assert!(!unasked(&format!("on:\n  workflow_dispatch:\n\n{job}")));
        assert!(!unasked(&format!("on: workflow_dispatch\n{job}")));
        assert!(unasked(&format!("on:\n  push:\n    branches: [main]\n  workflow_dispatch:\n\n{job}")));
        assert!(unasked(&format!("on:\n  schedule:\n    - cron: '0 0 * * 0'\n{job}")));
        assert!(unasked(&format!("on: [push]\n{job}")));
        assert!(!unasked("on:\n  push:\njobs:\n  a:\n    runs-on: ubuntu-24.04 # not macos-26\n"));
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
        for (workflow, command) in COMMANDS.iter().filter(|(_, command)| command.contains("kani::proof")) {
            assert!(!runs("grep -E \"^Complete - $(cat mac/src/*.rs | grep -c 'kani::proof') successfully verified harnesses, 0 failures\" mac.log", command), "{workflow}");
        }
    }
}
