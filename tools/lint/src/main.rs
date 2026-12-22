//! kikizake-lint: the type-safety lint ratchet (src/ratchet.rs, a copy of masu's).
//!
//!   cargo run -q --release -p kikizake-lint [-- --update [--raise FILE...]]
//!   cargo run -q --release -p kikizake-lint -- --dup-list | --dup-update
//!
//! It also finds copied functions and tables (src/dup.rs, the same file as masu-lint's): the
//! copies kept on purpose are tools/lint/dup-known.tsv lines.
//!
//! `cargo test -p kikizake-lint` proves each counted lint fires on its regression.
// (Rust 1.97: a pub item nothing in the binary uses is dead; tests use more of it, so not under test)
#![cfg_attr(not(test), warn(dead_code_pub_in_binary))]
mod cases;
mod ci;
mod code;
mod dup;
mod escape;
mod formal;
mod guards;
mod mac;
mod modern;
mod ratchet;
mod tree;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::LazyLock;

use regex::Regex;
use tree::Rel;

/// the copies kept on purpose: kind, each copy as file#name, why
pub const DUP_KNOWN: &str = "tools/lint/dup-known.tsv";

/// the Rust files dup reads (the lint's fixtures are made to be copies)
fn dup_files(root: &Path, paths: &[String]) -> Result<Vec<(String, String)>, String> {
    paths.iter()
        .filter(|p| p.ends_with(".rs") && !p.starts_with("tools/lint-fixtures/") && !p.starts_with("vendor/"))
        .map(|p| Ok((p.clone(), tree::read(&root.join(p))?)))
        .collect()
}

/// `--dup-list` prints every group, `--dup-update` drops the gone lines of the known list;
/// otherwise a group not known is an error
fn dup_check(root: &Path, paths: &[String], args: &[String]) -> Result<Option<String>, String> {
    let found = dup::find(&dup_files(root, paths)?);
    let path = root.join(DUP_KNOWN);
    if args.iter().any(|a| a == "--dup-list") {
        print!("{}", dup::list(&found));
        return Ok(Some(format!("kikizake-lint dup: {} groups", found.len())));
    }
    let text = tree::read(&path)?;
    if args.iter().any(|a| a == "--dup-update") {
        std::fs::write(&path, dup::updated(&text, &found)).map_err(|e| e.to_string())?;
        return Ok(Some(format!("kikizake-lint dup: wrote {DUP_KNOWN}")));
    }
    let new = dup::fresh(&found, &dup::load_known(&text));
    if !new.is_empty() {
        return Err(format!("{}kikizake-lint dup: {} groups of copied code (tools/lint/src/dup.rs)", dup::report(&new, DUP_KNOWN), new.len()));
    }
    Ok(None)
}

/// the repository this binary lints (it lives in it)
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rx(s: &str) -> Option<Regex> {
    Regex::new(s).ok()
}

static DISALLOWED: LazyLock<Option<Regex>> = LazyLock::new(|| rx(r#"\{\s*path\s*=\s*"([^"]+)"\s*,\s*reason\s*=\s*"([^"]*)""#));

/// clippy.toml's disallowed-methods: path -> its masu-* name (None: the reason names none)
pub fn disallowed(clippy_toml: &str) -> BTreeMap<String, Option<String>> {
    let Some(r) = DISALLOWED.as_ref() else { return BTreeMap::new() };
    r.captures_iter(clippy_toml)
        .filter_map(|c| {
            let path = c.get(1)?.as_str().to_owned();
            let reason = c.get(2)?.as_str();
            let name = reason.split(':').next().filter(|n| n.starts_with("masu-") && !n.contains(' ')).map(str::to_owned);
            Some((path, name))
        })
        .collect()
}

fn options(args: &[String]) -> Result<(bool, BTreeSet<Rel>), String> {
    match args {
        [] => Ok((false, BTreeSet::new())),
        [flag] if matches!(flag.as_str(), "--cases" | "--dup-list" | "--dup-update" | "--update") =>
            Ok((flag == "--update", BTreeSet::new())),
        [update, raise, files @ ..] if update == "--update" && raise == "--raise"
            && !files.is_empty() && files.iter().all(|f| !f.starts_with('-')) =>
            Ok((true, files.iter().map(|f| Rel::new(f)).collect())),
        _ => Err("usage: kikizake-lint [--cases | --dup-list | --dup-update | --update [--raise FILE...]]".into()),
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let (update, raise) = options(args)?;
    let root = root();
    cases::check(&root)?;
    guards::check(&root)?;
    modern::check(&root)?;
    formal::check(&root)?;
    mac::check(&root)?;
    let paths = tree::files(&root)?;
    escape::check(&root, &paths)?;
    ci::check(&root)?;
    if let Some(message) = dup_check(&root, &paths, args)? {
        return Ok(message);
    }
    if args == ["--cases"] {
        return Ok("kikizake-lint: cases and review guards passed".into());
    }
    let repo = ratchet::Repo { root: root.clone(), dirs: vec!["src"], conf: root.clone(), target: None };
    ratchet::run(&repo, &ratchet::repo_paths(&root), update, &raise)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[test]
fn raising_a_count_requires_an_explicit_update_and_file() {
    for bad in ["--raise src/x.rs", "--update --raise", "--update --raise --cases", "--cases --update", "--udpate"] {
        assert!(options(&bad.split_whitespace().map(str::to_owned).collect::<Vec<_>>()).is_err(), "{bad}");
    }
    let (update, files) = options(&["--update".into(), "--raise".into(), "src/x.rs".into()]).unwrap();
    assert!(update && files.contains(&Rel::new("src/x.rs")));
}
