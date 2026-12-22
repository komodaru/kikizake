//! `kikizake-mac gen <suite>`: the cases of a suite.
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
        _ => fail("usage: kikizake-mac gen <suite>"),
    }
}

fn fail(why: &str) -> ExitCode {
    eprintln!("{why}");
    ExitCode::FAILURE
}
