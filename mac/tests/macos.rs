//! The case files are the generators', and the specification answers every case as macOS did.
use kikizake_mac::{generate, run};

fn read(rel: &str) -> String {
    let path = format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn case_files_are_current() {
    for (name, make) in generate::SUITES {
        assert!(make() == read(&format!("cases/{name}.txt")), "cases/{name}.txt: write it again with `kikizake-mac gen {name}`");
    }
}

#[test]
fn the_specification_answers_as_macos_did() {
    for (name, _) in generate::SUITES {
        let answers = read(&format!("golden/{name}/stdout.txt"));
        let model = run::suite(&read(&format!("cases/{name}.txt"))).unwrap();
        let mut case = "";
        for (n, (mac, ours)) in answers.lines().zip(model.lines()).enumerate() {
            if mac.starts_with("case ") {
                case = mac;
            }
            assert_eq!(mac, ours, "{name} line {}, {case}", n + 1);
        }
        assert_eq!(answers.lines().count(), model.lines().count(), "{name}");
    }
}

#[test]
fn a_line_that_is_no_call_is_refused() {
    for bad in ["opne a 0 0", "open a 0", "close", "close x", "close 0x", "close --1", "read 3 -1", "read 3 4097", "open a 08 0"] {
        assert_eq!(run::suite(&format!("case x\n{bad}\nend\n")), Err(run::BadLine(2)), "{bad}");
    }
}

/// Cases whose answer is a matter of luck, or that never end (both were sent to a Mac once).
#[test]
fn a_case_macos_cannot_answer_is_refused() {
    let read = "case x\nopen a 0x202 0644\nwrite 3 hello\npread 3 5 0\n";
    assert_eq!(run::suite(&format!("{read}tick\nend\n")), Err(run::BadLine(5)));
    assert!(run::suite(&format!("{read}ftimes 3\ntick\nend\n")).is_ok());
    let mapped = "case x\nopen a 0x202 0644\nwrite 3 hello\nopen b 0x202 0644\nmmap 0 4096 3 0x11 3 0\n";
    assert_eq!(run::suite(&format!("{mapped}fill 3 0 5 0\nend\n")), Err(run::BadLine(6)));
    assert!(run::suite(&format!("{mapped}fill 4 0 5 0\nend\n")).is_ok());
}
