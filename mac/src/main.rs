//! `kikizake-mac gen <suite>`: the cases of a suite. `kikizake-mac model <case file>`: what macOS
//! prints for them.
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["gen", name] => match kikizake_mac::generate::suite(name) {
            Some(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            None => fail("no such suite"),
        },
        ["model", file] => match std::fs::read_to_string(file).map_err(|e| e.to_string())
            .and_then(|cases| kikizake_mac::run::suite(&cases).map_err(|bad| format!("bad line {}", bad.0)))
        {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(why) => fail(&why),
        },
        _ => fail("usage: kikizake-mac gen <suite> | model <case file>"),
    }
}

fn fail(why: &str) -> ExitCode {
    eprintln!("{why}");
    ExitCode::FAILURE
}
