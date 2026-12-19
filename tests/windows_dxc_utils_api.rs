#![cfg(windows)]

#[path = "support/dxc_probe.rs"]
mod dxc_probe;

#[test]
fn dxc_utils_create_and_convert_encoded_blobs() {
    assert_eq!(dxc_probe::run("utf16"), ["blob utf16 1 3042"]);
}
