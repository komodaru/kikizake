//! The dcomp suite: DirectComposition device creation, compositor utility functions and one
//! canonical invocation of every method and overload in the pinned Win32 metadata.

use super::*;
use crate::model::dcomp::METHODS;

fn slug(interface: &str) -> String {
    let s = interface.trim_prefix("IDComposition");
    let chars: Vec<char> = s.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let boundary = if i == 0 {
            false
        } else {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|c| c.is_ascii_lowercase());
            (c.is_ascii_uppercase() && (!prev.is_ascii_uppercase() || next_lower))
                || (c.is_ascii_digit() && !prev.is_ascii_digit())
                || (c.is_ascii_alphabetic() && prev.is_ascii_digit())
        };
        if boundary {
            words.push(std::mem::take(&mut word));
        }
        word.push(c.to_ascii_lowercase());
    }
    words.push(word);
    words.join("-")
}

pub fn dcomp() -> String {
    let mut s = String::from("# kikizake suite dcomp: DirectComposition devices, objects and canonical method calls (SPEC.md). Made by `kikizake gen dcomp`.\n");
    writeln!(s, "case create");
    for version in 1..=3 {
        for rendering in ["null", "d3d"] {
            writeln!(s, "dcdev {version} {rendering}");
        }
    }
    writeln!(s, "end\ncase functions");
    for function in [
        "DCompositionAttachMouseDragToHwnd",
        "DCompositionAttachMouseWheelToHwnd",
        "DCompositionBoostCompositorClock",
        "DCompositionCreateSurfaceHandle",
        "DCompositionGetFrameId",
        "DCompositionGetStatistics",
        "DCompositionGetTargetStatistics",
        "DCompositionWaitForCompositorClock",
    ] {
        writeln!(s, "dcfn {function}");
    }
    writeln!(s, "end");

    let mut open = false;
    let mut current = String::new();
    for method in METHODS {
        let interface = method.api.split_once('_').map(|(interface, _)| interface).unwrap_or(method.api);
        let case = slug(interface);
        if case != current {
            if open {
                writeln!(s, "end");
            }
            writeln!(s, "case {case}");
            current = case;
            open = true;
        }
        writeln!(s, "dcall {} {}", method.api, method.variant);
    }
    if open {
        writeln!(s, "end");
    }
    s
}
