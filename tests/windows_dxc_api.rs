#![cfg(windows)]

#[path = "support/dxc_probe.rs"]
mod dxc_probe;

#[test]
fn dxc_compiler3_compile_returns_a_successful_object_blob() {
    assert_eq!(dxc_probe::run("shader"), ["shader object 1"]);
}
