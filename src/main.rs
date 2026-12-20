//! kikizake command line (README.md):
//!   kikizake gen <suite>                  the suite's case file (cases/<suite>.txt)
//!   kikizake model <suite> [cases file]   what Windows prints for them, by the model
//!   kikizake compare <want> <got>         two outputs, case by case (exit 1 on a difference)
//!   kikizake spec                         each clause (spec/), its status and how many cases reach it
//!   kikizake learn pages|resolve|check    the documentation the clauses cite (src/learn.rs)
//!   kikizake tla <TLC dump>               a TLA+ spec's every state (spec/tla/) through the model
//!   kikizake lean <mirror> [name]         the Lean definitions the proofs are about (spec/lean/) against the models
//!   kikizake trace [golden dir]           each clause's evidence (cases against Windows, laws) and gaps, per API
//!   kikizake coverage [golden dir]        the coverage dashboard, markdown: models against Windows, clauses per API, the open wells
//!   kikizake ledger [--update]            the clauses proved of the specification whose proofs reach the models only on samples (spec/sampled.txt)
//!   kikizake calls import <suite>-<arch> <cases> <jsonl> <stdout> <src> <shirusu rev> [plain repeat ...]
//!                                         a shirusu recording of the executor as calls/<suite>-<arch>.txt (src/calls.rs)
//!   kikizake calls check [calls dir]      the recordings against the cases, x86 against x86-64
//!   kikizake calls usage <app.jsonl> [calls dir]  graphics calls and argument values an application (shirusu export) makes that no case does
// (Rust 1.97: a pub item nothing in the binary uses is dead; tests use more of it, so not under test)
#![cfg_attr(not(test), warn(dead_code_pub_in_binary))]
use std::process::exit;
use kikizake::{case, compare, generators, model};

/// a command that stopped, its message already printed: the process's exit code
struct Code(i32);

fn read(p: &str) -> Result<String, Code> {
    std::fs::read_to_string(p).map_err(|e| {
        eprintln!("{p}: {e}");
        Code(2)
    })
}

/// every recording (*.txt) in `dir`; none at all is an error too
fn recordings(dir: &std::path::Path) -> Result<Vec<kikizake::calls::Recording>, String> {
    let mut recs = Vec::new();
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.extension().is_some_and(|x| x == "txt") {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            recs.push(kikizake::calls::parse(&text).map_err(|e| format!("{}: {e}", p.display()))?);
        }
    }
    if recs.is_empty() {
        return Err("no call recordings".into());
    }
    Ok(recs)
}

fn main() {
    // (the models' recursion is bounded but deep — a display list calls itself the measured 64
    // levels of GL_MAX_LIST_NESTING — and an unoptimized frame is wide enough that 64 of them
    // overrun the megabyte the linker reserves for the main thread; the worker thread's size is
    // ours to choose)
    let run = std::thread::Builder::new().stack_size(64 << 20).spawn(cli).unwrap_or_else(|e| {
        eprintln!("spawn the command thread: {e}");
        exit(2)
    });
    match run.join() {
        Ok(Ok(0)) => {}
        Ok(Ok(code) | Err(Code(code))) => exit(code),
        // (the panic already printed itself on the thread)
        Err(_) => exit(101),
    }
}

/// the command; Ok is the exit code of a command that ran to its end
fn cli() -> Result<i32, Code> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["gen", suite] => {
            let Some(text) = generators::suite(suite) else {
                eprintln!("suites: {:?}", generators::SUITES);
                return Err(Code(2));
            };
            print!("{text}");
        }
        ["model", suite, rest @ ..] => {
            // (KIKIZAKE_ARCH=64: the answers of the x86-64 executor)
            if std::env::var("KIKIZAKE_ARCH").as_deref() == Ok("64") {
                model::set_arch(64);
            }
            // (KIKIZAKE_CPU="cpu ...": the processor line of the answer compared with)
            model::set_cpu(std::env::var("KIKIZAKE_CPU").ok());
            // (KIKIZAKE_FITTED=1: the fitted approximations of open clauses answer too)
            if std::env::var("KIKIZAKE_FITTED").as_deref() == Ok("1") {
                model::set_fitted(model::Fitted::Answered);
            }
            if !generators::SUITES.contains(suite) || rest.len() > 1 {
                eprintln!("expected a known suite and at most one case file: {suite}");
                return Err(Code(2));
            }
            let text = match rest {
                [f] => read(f)?,
                _ => generators::suite(suite).ok_or(Code(2))?,
            };
            let cases = case::checked_cases(&text).map_err(|e| {
                eprintln!("{suite}: {e}");
                Code(2)
            })?;
            if cases.is_empty() {
                eprintln!("no cases in {suite}");
                return Err(Code(2));
            }
            let (output, invalid) = model::run_report(suite, &cases);
            print!("{output}");
            if !invalid.is_empty() {
                eprintln!("invalid case input: {}", invalid.join(", "));
                return Err(Code(2));
            }
        }
        ["spec"] => {
            let cov = kikizake::spec::coverage();
            for c in kikizake::spec::clauses() {
                println!("{:24} {:9} {:5}  {}", c.id, c.status, cov.get(&c.id).map_or(0, |v| v.len()), c.text);
            }
        }
        ["learn", rest @ ..] => return Ok(kikizake::learn::main(rest)),
        ["tla", rest @ ..] => return Ok(kikizake::tla::main(rest)),
        ["lean", rest @ ..] => return Ok(kikizake::lean::main(rest)),
        ["ledger", rest @ ..] => {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let now = kikizake::trace::sampled_now(root).map_err(|e| {
                eprintln!("{e}");
                Code(1)
            })?;
            let text = kikizake::trace::sampled_text(&now);
            if rest == ["--update"] {
                if let Err(e) = std::fs::write(root.join("spec/sampled.txt"), text) {
                    eprintln!("spec/sampled.txt: {e}");
                    return Err(Code(1));
                }
            } else {
                print!("{text}");
            }
        }
        ["trace", rest @ ..] => match kikizake::trace::table(std::path::Path::new(rest.first().copied().unwrap_or("golden"))) {
            Ok(table) => print!("{table}"),
            Err(e) => { eprintln!("{e}"); return Err(Code(2)); }
        }
        ["coverage", rest @ ..] => match kikizake::trace::coverage(std::path::Path::new(rest.first().copied().unwrap_or("golden"))) {
            Ok(md) => print!("{md}"),
            Err(e) => { eprintln!("{e}"); return Err(Code(2)); }
        },
        ["calls", "import", name, cases, jsonl, stdout, src, rev, repeats @ ..] => {
            let repeats = repeats.iter().map(|f| read(f)).collect::<Result<Vec<_>, _>>()?;
            let mut r = kikizake::calls::from_jsonl_with_repeats(&read(jsonl)?, Some(&read(stdout)?), &repeats).map_err(|e| {
                eprintln!("{jsonl}: {e}");
                Code(2)
            })?;
            r.header.name = name.to_string();
            r.header.cases = kikizake::calls::CasesHash::of(&read(cases)?);
            r.header.src = src.to_string();
            r.header.shirusu = rev.to_string();
            print!("{}", kikizake::calls::format(&r));
        }
        ["calls", "usage", app, rest @ ..] => {
            let dir = std::path::Path::new(rest.first().copied().unwrap_or("calls"));
            // (a directory or recording that cannot be read is an error, not "nothing recorded")
            let recs = recordings(dir).map_err(|e| {
                eprintln!("{}: {e}", dir.display());
                Code(2)
            })?;
            match kikizake::calls::usage(&read(app)?, &recs) {
                Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
                Err(e) => {
                    eprintln!("{app}: {e}");
                    return Err(Code(2));
                }
            }
        }
        ["calls", "check", rest @ ..] => {
            let r = kikizake::calls::check_dir(std::path::Path::new(rest.first().copied().unwrap_or("calls")), std::path::Path::new("."));
            print!("{}", r.report());
            return Ok(if r.problems() == 0 { 0 } else { 1 });
        }
        ["compare", want, got] => {
            let r = compare::compare_text(&read(want)?, &read(got)?);
            for d in &r.differ {
                println!("{d}");
            }
            println!("{} cases: {} same, {} differ, {} unmodeled", r.cases, r.same, r.differ.len(), r.unmodeled);
            return Ok(if r.differ.is_empty() { 0 } else { 1 });
        }
        _ => {
            eprintln!("usage: kikizake gen <suite> | model <suite> [cases] | compare <want> <got> | spec | trace [golden] | coverage [golden] | calls import|check|usage | learn pages|resolve|check | tla <dump>");
            return Err(Code(2));
        }
    }
    Ok(0)
}
