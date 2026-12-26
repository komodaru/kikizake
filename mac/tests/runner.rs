//! What the runner does when a program never ends: the case is reported, not waited for.
#![cfg(target_os = "linux")]

use std::process::Command;

const CHECK: &str = r#"
import importlib.util, os, sys, time
spec = importlib.util.spec_from_file_location("loads", sys.argv[1])
loads = importlib.util.module_from_spec(spec)
spec.loader.exec_module(loads)

def run(wait):
    reads, writes = os.pipe()
    child = os.fork()
    if child == 0:
        os.close(reads)
        os.write(writes, b"abc")
        time.sleep(wait)
        os._exit(0)
    os.close(writes)
    return loads.drained(reads, child, 1)

assert run(0) == b"abc"
assert run(30) is None
"#;

#[test]
fn a_program_that_never_ends_is_not_waited_for() {
    let runner = concat!(env!("CARGO_MANIFEST_DIR"), "/runner/loads.py");
    let status = Command::new("python3").args(["-I", "-c", CHECK, runner]).status().unwrap();
    assert!(status.success());
}
