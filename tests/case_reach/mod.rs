//! compare() accepts an explicitly unmodeled case. Keep that permission
//! confined to each recorded suite, architecture and case name.
use kikizake::case::Output;
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Gaps(BTreeSet<String>);

impl Gaps {
    pub fn record(&mut self, suite: &str, arch: u32, output: &Output) {
        for (name, lines) in &output.cases {
            if lines.first().is_some_and(|line| line.starts_with("unmodeled ")) {
                self.0.insert(format!("{suite}\t{arch}\t{name}"));
            }
        }
    }

    fn diff(&self, selected: &[&str], ledger: &str) -> Vec<String> {
        let expected: BTreeSet<_> = ledger.lines()
            .filter(|line| line.split_once('\t').is_some_and(|(suite, _)| selected.contains(&suite)))
            .map(String::from).collect();
        let mut errors: Vec<_> = self.0.difference(&expected).map(|row| format!("newly unmodeled: {row}")).collect();
        errors.extend(expected.difference(&self.0).map(|row| format!("remove resolved entry from tests/fixtures/unmodeled.tsv: {row}")));
        errors
    }

    pub fn check(&self, selected: &[&str], full: bool) -> Vec<String> {
        let ledger = include_str!("../fixtures/unmodeled.tsv");
        let mut errors = self.diff(selected, ledger);
        if full {
            let current: String = self.0.iter().map(|row| format!("{row}\n")).collect();
            if current != ledger.replace("\r\n", "\n") {
                let target = super::root().join("target");
                std::fs::create_dir_all(&target).unwrap();
                std::fs::write(target.join("unmodeled.tsv"), current).unwrap();
                errors.push("The complete case list is in target/unmodeled.tsv. Review the differences before updating tests/fixtures/unmodeled.tsv.".into());
            }
        }
        errors
    }
}

#[test]
fn one_improvement_cannot_hide_a_regression() {
    let mut gaps = Gaps::default();
    let output = kikizake::case::parse_output("case old\nret 1\ncase new\nunmodeled GDI.FMT.NEAREST\ndone\n");
    gaps.record("gdi", 32, &output);
    let ledger = "gdi\t32\told\ngdi\t64\tnew\npixel\t32\tother\n";
    let bad = gaps.diff(&["gdi"], ledger);
    assert_eq!(bad.len(), 3);
    assert_eq!(bad[0], "newly unmodeled: gdi\t32\tnew");
    assert!(gaps.diff(&["gdi"], "gdi\t32\tnew\npixel\t32\tother\n").is_empty());
}
