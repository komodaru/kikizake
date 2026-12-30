#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Data.HtmlHelp (2).

use windows_sys::Win32::Data::HtmlHelp::*;

#[test]
fn htmlhelp_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "HtmlHelpA",
        "HtmlHelpW",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["htmlhelp_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 2, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn htmlhelp_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "HtmlHelpA" => {
                let _ = HtmlHelpA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HtmlHelpW" => {
                let _ = HtmlHelpW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
