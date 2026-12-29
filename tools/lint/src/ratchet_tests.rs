//! Every counted lint against tools/lint-fixtures/ratchet: a small workspace whose lines each
//! carry the regression one lint is there for, marked `//~ lint...` (`lint@group` for a lint
//! counted through its clippy group). Each mark must be found on its line and nothing unmarked
//! may be: a lint renamed or dropped by a clippy upgrade, a clippy.toml path that stops
//! resolving, a regex that stops matching, all fail here instead of silently counting 0. And
//! every lint in the lists has a mark.
use super::*;

fn fixture() -> Repo {
    let root = crate::root();
    Repo { root: root.join("tools/lint-fixtures/ratchet"), dirs: vec!["src"], conf: root.clone(), target: Some(root.join("target/lint-fixtures")) }
}

#[test]
fn every_counted_lint_fires_on_its_fixture_line() {
    let repo = fixture();
    let mut want = BTreeSet::new();
    let mut groups = BTreeSet::new();
    let srcs = sources(&repo).unwrap();
    for (rel, text) in &srcs {
        for (k, line) in text.split('\n').enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            let Some((_, marks)) = line.split_once("//~") else { continue };
            for m in marks.split_whitespace() {
                let (l, g) = m.split_once('@').map_or((m, None), |(l, g)| (l, Some(g)));
                want.insert((rel.clone(), k.saturating_add(1), l.to_owned()));
                groups.extend(g.map(str::to_owned));
            }
        }
    }
    let disallowed = crate::disallowed(&crate::tree::read(&repo.conf.join("clippy.toml")).unwrap());
    let hits = clippy(&repo, &disallowed).unwrap_or_else(|e| panic!("clippy on the fixture: {e}"));
    let got: BTreeSet<(Rel, usize, String)> = hits.into_iter().chain(allow_attrs(&srcs)).chain(custom(&srcs)).map(|h| (h.file, h.line, h.lint)).collect();
    let missed: Vec<_> = want.difference(&got).collect();
    let extra: Vec<_> = got.difference(&want).collect();
    assert!(missed.is_empty(), "marked but did not fire: {missed:#?}");
    assert!(extra.is_empty(), "fired where no mark says it should: {extra:#?}");
    let names: BTreeSet<&str> = want.iter().map(|(_, _, l)| l.as_str()).collect();
    let every: BTreeSet<String> = LINTS
        .iter()
        .chain(ROBUST.iter())
        .map(|s| (*s).to_owned())
        .chain([UNSAFE_OP.1.to_owned(), "allow-attr".to_owned()])
        .chain(CUSTOM.iter().chain(RAW.iter()).map(|(n, _)| (*n).to_owned()))
        .chain(disallowed.values().flatten().cloned())
        .collect();
    let unmarked: Vec<_> = every.iter().filter(|l| !names.contains(l.as_str())).collect();
    assert!(unmarked.is_empty(), "lints without a fixture line in tools/lint-fixtures/ratchet: {unmarked:?}");
    let ungrouped: Vec<_> = GROUPS.iter().filter(|g| !groups.contains(**g)).collect();
    assert!(ungrouped.is_empty(), "clippy groups without a fixture line (mark it `<lint>@<group>`): {ungrouped:?}");
}

#[test]
fn a_site_traded_for_another_is_new() {
    let k = |t: &str| (Rel::new("f.rs"), "masu-transmute".to_owned(), t.to_owned());
    let known: BTreeMap<_, _> = [(k("x"), 1)].into_iter().collect();
    let now: BTreeMap<_, _> = [(k("y"), 1)].into_iter().collect();
    assert_eq!(fresh_sites(&now, &known, &BTreeSet::new()), vec![&k("y")]);
    assert!(fresh_sites(&known, &known, &BTreeSet::new()).is_empty());
    assert!(fresh_sites(&now, &known, &[Rel::new("f.rs")].into_iter().collect()).is_empty());
}

#[test]
fn test_package_messages_are_not_counted() {
    let line = |package: &str| serde_json::json!({
        "reason": "compiler-message",
        "package_id": package,
        "message": {
            "level": "warning",
            "message": "unsafe block",
            "code": { "code": "clippy::undocumented_unsafe_blocks" },
            "spans": [{ "file_name": "/r/target/out/bindings.rs", "is_primary": true, "line_start": 1, "column_start": 1 }]
        }
    }).to_string();
    let none = BTreeMap::new();
    assert!(message(&line("path+file:///r/tests/helper#helper@0.0.0"), &none).unwrap().is_none());
    assert!(message(&line("path+file:///r#kikizake@0.1.0"), &none).unwrap().is_some());
}

#[test]
fn paths_of_path_includes_are_one_file() {
    assert_eq!(normalize("crates/masu/src/../../kura/src/vnv.rs"), "crates/kura/src/vnv.rs");
    assert_eq!(normalize("./a/b.rs"), "a/b.rs");
    assert_eq!(normalize(r".\src\sub/..\lib.rs"), "src/lib.rs");
    assert_eq!(normalize("/r/x/../y.rs"), "/r/y.rs");
}

#[test]
fn the_lists_read_back_as_written() {
    let c: BTreeMap<_, _> = [((Rel::new("a.rs"), "unwrap_used".to_owned()), 3)].into_iter().collect();
    assert_eq!(load_counts(&save_counts(&c)), c);
    let s: BTreeMap<_, _> = [((Rel::new("a.rs"), "masu-transmute".to_owned(), "let f = x;".to_owned()), 2)].into_iter().collect();
    assert_eq!(load_sites(&save_sites(&s)), s);
}

#[test]
fn every_regex_compiles() {
    for r in [&TRACKED, &ALLOW, &BACKTICK] {
        assert!(r.is_some());
    }
    assert!(CUSTOM.iter().chain(RAW.iter()).all(|(_, r)| Regex::new(r).is_ok()));
}

#[test]
fn missing_sources_and_baselines_are_errors() {
    let mut repo = fixture();
    repo.dirs = vec!["missing-sources"];
    assert!(sources(&repo).unwrap_err().contains("missing-sources"));
    let paths = Paths { counts: repo.conf.join("tools/lint-ratchet.tsv"), sites: repo.root.join("missing-sites") };
    assert!(run(&repo, &paths, false, &BTreeSet::new()).unwrap_err().contains("missing-sites"));
}
