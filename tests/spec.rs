//! The clauses (spec/) against the models and the suites: every clause is reached by some case
//! (a documented rule no case exercises is a hole in the suite), the models name no clause the
//! files lack, statuses are known, ids are unique.
use std::collections::{BTreeMap, BTreeSet};
use kikizake::spec;

#[test]
fn every_clause_is_reached_and_known() {
    let cl = spec::clauses();
    let ids: BTreeSet<_> = cl.iter().map(|c| c.id.clone()).collect();
    assert_eq!(ids.len(), cl.len(), "duplicate clause ids");
    for c in &cl {
        assert!(spec::STATUSES.contains(&c.status.as_str()), "{}: status {:?}", c.id, c.status);
        assert!(!c.source.is_empty() && !c.text.is_empty(), "{}: source and text", c.id);
    }
    let cov = spec::coverage();
    let unknown: Vec<_> = cov.keys().filter(|k| !ids.contains(*k)).collect();
    assert!(unknown.is_empty(), "the models name clauses spec/ lacks: {unknown:?}");
    let unreached: Vec<_> = cl.iter().filter(|c| !cov.contains_key(&c.id) && c.status != "excluded").map(|c| &c.id).collect();
    assert!(unreached.is_empty(), "clauses no case reaches: {unreached:?}");
    for c in &cl {
        eprintln!("{:24} {:8} {:5} cases", c.id, c.status, cov.get(&c.id).map_or(0, |v| v.len()));
    }
    // The CI summary needs only the last row of the equivalent CLI scan.
    // Emit it after the coverage assertions, from this very same evidence.
    let last = cl.last().expect("the registered clause files are nonempty");
    eprintln!("spec-summary: {}", last.coverage_line(cov.get(&last.id).map_or(0, |v| v.len())));
}

/// Every declared suite has exactly one file, and every case file is exercised.
#[test]
fn suite_registry_matches_case_files() {
    let suites = kikizake::generators::SUITES;
    let registered: BTreeSet<_> = suites.iter().map(|s| format!("{s}.txt")).collect();
    assert_eq!(registered.len(), suites.len(), "duplicate suite registration");
    let files: BTreeSet<_> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/cases")).unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|file| file.ends_with(".txt")).collect();
    assert_eq!(registered, files);
}

/// A new specification must participate in the compiled clause and proof registries.
#[test]
fn all_clause_files_are_registered() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let registered: BTreeSet<_> = spec::FILES.iter().map(|(name, _)| *name).collect();
    assert_eq!(registered.len(), spec::FILES.len());
    for entry in std::fs::read_dir(root).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let Some(stem) = name.strip_suffix(".txt") else { continue };
        if matches!(stem, "arch" | "calls" | "calls-suites" | "laws" | "learn" | "sampled" | "unproven" | "unresolved" | "unstable") {
            continue;
        }
        assert!(registered.contains(stem), "spec/{name} missing from src/clause_files.rs");
    }
}

/// the constants build.rs makes (`clause::X`, `open::X`) are the clauses, so naming a clause in
/// a model is checked by the compiler; a clause that leaves open or excluded leaves `open::`
#[test]
fn clause_constants_are_the_clauses() {
    let made: Vec<String> = spec::clause::ALL.iter().map(|c| c.to_string()).collect();
    let ids: Vec<String> = spec::clauses().into_iter().map(|c| c.id).collect();
    assert_eq!(made, ids);
}

/// spec/laws.txt names tests that exist and clauses that exist, and lists every Kani harness and
/// every TLA+ spec
#[test]
fn laws_name_tests_and_clauses() {
    let ids: BTreeSet<_> = spec::clauses().into_iter().map(|c| c.id).collect();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = BTreeMap::new();
    let mut listed = BTreeSet::new();
    let mut harnesses = BTreeSet::new();
    for l in kikizake::trace::laws() {
        let key = format!("{}::{}", l.file, l.test);
        assert!(listed.insert(key.clone()), "spec/laws.txt: duplicate law {key}, combine its clauses");
        let t = sources.entry(l.file.clone()).or_insert_with(|| {
            std::fs::read_to_string(root.join(&l.file)).unwrap_or_else(|_| panic!("spec/laws.txt: no file {}", l.file))
        });
        // (a test or Kani harness is a fn; a TLA+ law is the spec's definition, checked by TLC
        // and replayed against the models: kikizake tla)
        let def = match l.kind.as_str() {
            "tla" => format!("\n{} ==", l.test),
            "lean" => format!("\ntheorem {} ", l.test),
            _ => format!("fn {}(", l.test),
        };
        let (before, _) = t.split_once(&def).unwrap_or_else(|| panic!("spec/laws.txt: {key} has no {} definition", l.kind));
        if l.kind == "kani" {
            harnesses.insert(key.clone());
        }
        if l.test.contains("native_case_matrix") {
            assert_eq!(l.kind, "native", "{key} only compares recordings");
        }
        if matches!(l.kind.as_str(), "exhaustive" | "bitexact" | "native" | "pbt") {
            let attrs: Vec<_> = before.trim_end().lines().rev().map(str::trim)
                .take_while(|line| line.starts_with("#[") || line.starts_with("//") || line.is_empty()).collect();
            assert!(attrs.contains(&"#[test]"), "{key} must name a Rust test");
            assert!(!attrs.iter().any(|a| a.starts_with("#[ignore")), "{key} is ignored");
        }
        assert!(kikizake::trace::LAW_KINDS.contains(&l.kind.as_str()), "spec/laws.txt: {}::{} kind {:?}", l.file, l.test, l.kind);
        assert!(!l.clauses.is_empty(), "spec/laws.txt: {}::{} checks no clause", l.file, l.test);
        for c in &l.clauses {
            assert!(ids.contains(c), "spec/laws.txt: {}::{} names {c}, no clause", l.file, l.test);
        }
        // the finite domain record is how far the enumeration reaches: only an exhaustive law
        // has one to state, and it must actually say something
        if l.kind == "exhaustive" {
            if let Some(d) = &l.domain {
                assert!(!d.is_empty(), "{key} records an empty domain");
            }
        } else {
            assert!(l.domain.is_none(), "{key}: only an exhaustive law records a finite domain");
        }
    }
    // Harnesses also live next to private model functions. The comparator
    // harnesses have no API clause and are checked separately in formal.yml.
    for f in source_files(&root.join("src"), "rs") {
        let rel = f.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
        if rel == "src/compare.rs" {
            continue;
        }
        let proofs = std::fs::read_to_string(f).unwrap();
        let mut lines = proofs.lines().map(str::trim);
        while let Some(line) = lines.next() {
            if line != "#[kani::proof]" {
                continue;
            }
            let declaration = lines.find(|l| !l.is_empty() && !l.starts_with("#[")).unwrap();
            let h = declaration.strip_prefix("fn ").and_then(|s| s.split_once('('))
                .unwrap_or_else(|| panic!("expected a proof function, found {declaration}")).0;
            assert!(harnesses.remove(&format!("{rel}::{h}")), "spec/laws.txt does not list the Kani harness {rel}::{h}");
        }
    }
    assert!(harnesses.is_empty(), "Kani entries without a proof harness: {harnesses:?}");
    for e in std::fs::read_dir(root.join("spec/tla")).unwrap() {
        let f = e.unwrap().file_name().into_string().unwrap();
        if let Some(m) = f.strip_suffix(".tla") {
            assert!(listed.iter().any(|l| l.starts_with(&format!("spec/tla/{f}::"))), "spec/laws.txt does not list spec/tla/{f}");
            assert!(root.join(format!("spec/tla/{m}.cfg")).exists(), "spec/tla/{f} has no {m}.cfg");
        }
    }
    for f in source_files(&root.join("spec/lean/Kikizake"), "lean") {
        let rel = f.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap();
        for t in lean_theorems(&text) {
            assert!(listed.contains(&format!("{rel}::{t}")), "spec/laws.txt does not list the Lean theorem {rel}::{t}");
        }
    }
}

fn source_files(dir: &std::path::Path, extension: &str) -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            v.extend(source_files(&p, extension));
        } else if p.extension().is_some_and(|x| x == extension) {
            v.push(p);
        }
    }
    v.sort();
    v
}

/// the names of a Lean file's public theorems (a `private theorem` is a step of another)
fn lean_theorems(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| l.strip_prefix("theorem ")).map(|l| l.split_whitespace().next().unwrap().to_string()).collect()
}

/// every Lean file with a theorem about definitions of its own has a mirror (src/lean/) that holds
/// them equal to the model's functions, each mirror is defined in the file it names and run by Main.lean, and
/// Kikizake.lean imports every file, so `lake build` checks every theorem
#[test]
fn lean_theorems_are_about_the_models() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let ms = kikizake::lean::mirrors();
    let names: BTreeSet<&str> = ms.iter().map(|m| m.name).collect();
    assert_eq!(names.len(), ms.len(), "two mirrors share a name");
    let lib = std::fs::read_to_string(root.join("spec/lean/Kikizake.lean")).unwrap();
    let main = std::fs::read_to_string(root.join("spec/lean/Main.lean")).unwrap();
    for f in source_files(&root.join("spec/lean/Kikizake"), "lean") {
        let rel = f.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
        let module = rel.strip_prefix("spec/lean/").unwrap().strip_suffix(".lean").unwrap().replace('/', ".");
        let text = std::fs::read_to_string(&f).unwrap();
        if module == "Kikizake.Mirror" {
            continue;
        }
        assert!(lib.lines().any(|l| l == format!("import {module}")), "spec/lean/Kikizake.lean does not import {module}");
        let mine: Vec<_> = ms.iter().filter(|m| m.lean == rel).collect();
        // (a file of theorems about another file's definitions defines none of its own)
        let defines = text.lines().any(|l| l.starts_with("def ") || l.starts_with("private def "));
        assert!(lean_theorems(&text).is_empty() || !mine.is_empty() || !defines, "{rel} has theorems about definitions of its own but no mirror (src/lean/) ties them to the model");
        let ns = text.lines().find_map(|l| l.strip_prefix("namespace ")).unwrap_or_else(|| panic!("{rel}: no namespace"));
        let short = ns.strip_prefix("Kikizake.").unwrap();
        assert!(mine.is_empty() || main.contains(&format!("{short}.mirrors")), "spec/lean/Main.lean does not run {short}.mirrors");
        for m in &mine {
            assert!(text.contains(&format!("⟨\"{}\",", m.name)), "{rel} does not define the mirror {}", m.name);
        }
        // (and the other way: a Lean mirror no Rust mirror of this file runs ties nothing to the
        // model, and lean::ledger would read the theorems about it as of the specification alone)
        for name in kikizake::lean::ledger::file_mirrors(&text).keys() {
            assert!(mine.iter().any(|m| m.name == name), "{rel} lists the mirror {name} but no Rust mirror (src/lean/) of that file runs it");
        }
    }
    for m in &ms {
        assert!(root.join(m.lean).exists(), "mirror {}: no file {}", m.name, m.lean);
    }
}

/// All settled clauses, including those of new APIs, need formal evidence.
/// The historical gap list stays empty even when running without a git base.
#[test]
fn unproven_only_shrinks() {
    let formal: BTreeSet<_> = kikizake::trace::laws().into_iter()
        .filter(|l| kikizake::trace::FORMAL_KINDS.contains(&l.kind.as_str()))
        .flat_map(|l| l.clauses)
        .collect();
    let missing: Vec<_> = spec::clauses().into_iter()
        .filter(|c| matches!(c.status.as_str(), "doc" | "measured") && !formal.contains(&c.id))
        .map(|c| c.id)
        .collect();
    assert!(missing.is_empty(), "settled clauses with no formal law: {}", missing.join(" "));
    assert!(kikizake::trace::unproven().is_empty(), "spec/unproven.txt must remain empty");
}

/// every API family named by the clauses has at least one formal law (exhaustive, Kani, TLA+,
/// or Lean), so a new API cannot come back with golden evidence alone
#[test]
fn every_api_has_a_formal_law() {
    let formal: BTreeSet<String> = kikizake::trace::laws().into_iter()
        .filter(|l| kikizake::trace::FORMAL_KINDS.contains(&l.kind.as_str()))
        .flat_map(|l| l.clauses)
        .map(|c| c.split('.').next().unwrap().to_string())
        .collect();
    let missing: BTreeSet<String> = spec::clauses().into_iter()
        .map(|c| c.id.split('.').next().unwrap().to_string())
        .filter(|api| !formal.contains(api))
        .collect();
    assert!(missing.is_empty(), "API families with no formal law: {}", missing.into_iter().collect::<Vec<_>>().join(" "));
}

/// Every settled clause needs a law that reaches the Rust implementation
/// throughout its stated domain. Rewriting the ledger cannot waive this.
#[test]
fn settled_laws_reach_the_implementation() {
    let now = kikizake::trace::sampled_now(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(now.is_empty(), "settled clauses with only sampled or specification evidence: {now:?}");
    assert!(kikizake::trace::sampled().is_empty(), "spec/sampled.txt must remain empty");
}

/// every clause has the evidence its status claims (kikizake trace: the table, per API):
/// reached by a case, no case differing from Windows, a doc clause citing pages spec/learn.txt
/// knows and checked by a law or a case Windows agrees with, a measured one by a case Windows
/// agrees with
#[test]
fn clauses_have_their_evidence() {
    let dir = std::env::var_os("KIKIZAKE_GOLDEN").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden"));
    let scan = kikizake::trace::scan(&dir).unwrap();
    let learn = kikizake::trace::learn();
    let none = kikizake::trace::Evidence::default();
    let mut bad = Vec::new();
    for c in spec::clauses() {
        let g = kikizake::trace::gaps(&c, scan.clauses.get(&c.id).unwrap_or(&none), &learn);
        if !g.is_empty() {
            bad.push(format!("{} ({}, spec/{}.txt): {}", c.id, c.status, c.file, g.join("; ")));
        }
    }
    assert!(bad.is_empty(), "{} clauses lack evidence:\n{}", bad.len(), bad.join("\n"));
    // CI can reuse this very scan for the report, but only after all evidence checks passed.
    if let Some(path) = std::env::var_os("KIKIZAKE_COVERAGE_OUTPUT").filter(|p| !p.is_empty()) {
        let path = std::path::PathBuf::from(path);
        let md = kikizake::trace::coverage_from_scan(&scan);
        if let Err(e) = publish_coverage_report(&path, &md) {
            eprintln!("coverage report not reused: {e}");
        }
    }
}

/// Write a complete report before making it available to the CI summary.
fn publish_coverage_report(path: &std::path::Path, report: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut name = path.as_os_str().to_os_string();
    name.push(".tmp");
    let temp = std::path::PathBuf::from(name);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
    let result = file.write_all(report.as_bytes());
    drop(file);
    let result = result.and_then(|()| std::fs::rename(&temp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

#[test]
fn coverage_render_preserves_scan_rows_and_publishes_exact_bytes() {
    use kikizake::trace::{coverage_from_scan, Scan, SuiteReport};
    let scan = Scan {
        suites: vec![
            SuiteReport { suite: "first".into(), arch: 32, cases: 2, same: 2, ..Default::default() },
            SuiteReport { suite: "second".into(), arch: 64, cases: 5, same: 2, differ: 1, unmodeled: 1, unanswered: 1 },
            SuiteReport { suite: "third".into(), arch: 32, cases: 1, unanswered: 1, ..Default::default() },
        ],
        ..Default::default()
    };
    let md = coverage_from_scan(&scan);
    assert!(md.starts_with("# Coverage\n\n## Models against Windows\n\n**4 of 6 cases (66.6%) as Windows answered** across 2 suite recordings, 1 of them without a single difference."));
    assert!(md.contains("| first | 32 | 2 | 2 | 0 | 0 | 0 |\n| second | 64 | 5 | 2 | 1 | 1 | 1 |\n| third | 32 | 1 | 0 | 0 | 0 | 1 |\n"));
    let dir = std::env::temp_dir().join(format!("kikizake-coverage-report-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("coverage.md");
    publish_coverage_report(&path, &md).unwrap();
    assert_eq!(std::fs::read(&path).unwrap().as_slice(), md.as_bytes());
    assert!(!dir.join("coverage.md.tmp").exists());
    let blocked = dir.join("blocked.md");
    let temp = dir.join("blocked.md.tmp");
    std::fs::write(&temp, b"keep").unwrap();
    assert!(publish_coverage_report(&blocked, &md).is_err());
    assert!(!blocked.exists());
    assert_eq!(std::fs::read(&temp).unwrap().as_slice(), b"keep");
    std::fs::remove_dir_all(dir).unwrap();
}

/// nothing is left unresolved: every clause open (not modelled), assumed (not settled) or
/// excluded (not asked) is listed in spec/unresolved.txt, which only shrinks. A new clause comes
/// settled (doc or measured), and one settled leaves the list (the goal is an empty list).
#[test]
fn unresolved_only_shrinks() {
    let listed: BTreeSet<String> = include_str!("../spec/unresolved.txt").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| l.trim().to_string()).collect();
    let now: BTreeSet<String> = spec::clauses().into_iter().filter(|c| ["open", "assumed", "excluded"].contains(&c.status.as_str())).map(|c| format!("{} {}", c.id, c.status)).collect();
    let new: Vec<_> = now.difference(&listed).collect();
    let gone: Vec<_> = listed.difference(&now).collect();
    assert!(new.is_empty(), "clauses left unresolved (settle them: doc or measured, by Windows' answers):\n{}", new.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    assert!(gone.is_empty(), "settled clauses still listed in spec/unresolved.txt (take them out):\n{}", gone.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
}

/// the ledger's three kinds of evidence apart (the review of 84b05c8, 6): the proofs column
/// names only the formal kinds (a pbt law proves nothing), each one a clause's laws have; the
/// windows column is what the answered cases say, a differing case outweighing agreeing ones
#[test]
fn ledger_keeps_proof_reach_and_windows_apart() {
    use kikizake::trace::{proofs, Evidence, Windows, FORMAL_KINDS};
    let laws = kikizake::trace::laws();
    let mut by: BTreeMap<&str, Vec<kikizake::trace::Law>> = BTreeMap::new();
    for l in &laws {
        for c in &l.clauses {
            by.entry(c.as_str()).or_default().push(l.clone());
        }
    }
    for (c, ls) in &by {
        let p = proofs(ls);
        let want: Vec<&str> = FORMAL_KINDS.iter().copied().filter(|k| ls.iter().any(|l| l.kind == *k)).collect();
        assert_eq!(p.split('+').filter(|k| *k != "-").collect::<Vec<_>>(), want, "{c}");
        assert!(!p.contains("pbt"), "{c}: {p}");
    }
    for same in 0..3 {
        for differ in 0..3 {
            let e = Evidence { same, differ, ..Evidence::default() };
            let w = Windows::of(&e);
            assert_eq!(w == Windows::Differs, differ > 0);
            assert_eq!(w == Windows::Agrees, differ == 0 && same > 0);
            assert_eq!(w == Windows::Unanswered, differ == 0 && same == 0);
        }
    }
}

/// What a manifest or source of the crate CI runs only when it changed reaches outside it: a
/// dependency, or a path out of its folder.
fn reaches_outside(name: &str, text: &str) -> bool {
    if name.ends_with("Cargo.toml") {
        let mut section = "";
        return text.lines().map(str::trim).any(|l| {
            if l.starts_with('[') {
                section = l;
                return l.contains("dependencies.");
            }
            section.ends_with("dependencies]") && !l.is_empty() && !l.starts_with('#')
        });
    }
    ["include!", "include_str!", "include_bytes!", "../", "std::fs", "std::env"].iter().any(|w| text.contains(w))
}

/// .github/workflows/test.yml skips the laws of crates/convert on a pull request that leaves it
/// alone: nothing outside it may be able to change their answers.
#[test]
fn the_gated_crate_depends_on_nothing() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut dirs = vec![root.join("crates/convert")];
    let mut seen = 0;
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let name = path.to_string_lossy().into_owned();
            assert!(!reaches_outside(&name, &std::fs::read_to_string(&path).unwrap()), "{name} reaches outside crates/convert");
            seen += 1;
        }
    }
    assert!(seen >= 4);
    assert!(reaches_outside("Cargo.toml", "[dependencies]\nkikizake = { path = \"x\" }\n"));
    assert!(reaches_outside("Cargo.toml", "[dev-dependencies.proptest]\nversion = \"1\"\n"));
    assert!(!reaches_outside("Cargo.toml", "[package]\nname = \"a\"\n\n[dependencies]\n"));
    assert!(reaches_outside("a.rs", "const T: &str = include_str!(\"t\");"));
    assert!(reaches_outside("a.rs", "#[path = \"../../x.rs\"]"));
}
