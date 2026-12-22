//! What the manual pages promise of every program, checked on random ones: these laws are
//! written from the documentation, not from the recorded answers.
use std::sync::LazyLock;

use kikizake_mac::load::{load, run};
use kikizake_mac::macho;
use kikizake_mac::model::System;
use kikizake_mac::run::call;
use proptest::prelude::*;

fn path() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["a", "b", "c", "a/a", "a/b", "b/a", "a/b/c", "A", "B/a", "a/", "a/..", "b/.", ".", "", "a/../b"])
}
fn mode() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["0755", "0644", "0500", "0300", "0"])
}
fn flags() -> impl Strategy<Value = u32> {
    let bits = [4_u32, 8, 0x100, 0x200, 0x200, 0x200, 0x400, 0x800, 0x10_0000, 0x20_0000, 0x100_0000];
    (0_u32..3, prop::sample::subsequence(bits.to_vec(), 0..4)).prop_map(|(access, set)| set.iter().fold(access, |f, b| f | b))
}

/// One call, as a line of a case. (The empty name is written ''.)
fn line() -> impl Strategy<Value = String> {
    let name = || path().prop_map(|p| if p.is_empty() { "''" } else { p });
    let fd = || 3_i64..8;
    prop_oneof![
        4 => (name(), flags(), mode()).prop_map(|(p, f, m)| format!("open {p} {f:#x} {m}")),
        2 => (name(), mode()).prop_map(|(p, m)| format!("mkdir {p} {m}")),
        3 => (prop::sample::select(vec!["rename", "link", "symlink"]), name(), name()).prop_map(|(c, p, q)| format!("{c} {p} {q}")),
        3 => (prop::sample::select(vec!["unlink", "rmdir", "stat", "lstat", "chdir"]), name()).prop_map(|(c, p)| format!("{c} {p}")),
        1 => (name(), mode()).prop_map(|(p, m)| format!("chmod {p} {m}")),
        1 => (name(), -1_i64..12).prop_map(|(p, n)| format!("truncate {p} {n}")),
        2 => (prop::sample::select(vec!["close", "dup", "fstat"]), fd()).prop_map(|(c, n)| format!("{c} {n}")),
        1 => (fd(), fd()).prop_map(|(a, b)| format!("dup2 {a} {b}")),
        1 => Just("pipe".to_owned()),
        2 => (fd(), prop::sample::select(vec!["x", "hello"])).prop_map(|(n, b)| format!("write {n} {b}")),
        1 => (fd(), 0_u32..9).prop_map(|(n, c)| format!("read {n} {c}")),
        1 => (fd(), -4_i64..12, 0_u32..5).prop_map(|(n, o, w)| format!("lseek {n} {o} {w}")),
        1 => (fd(), -1_i64..12).prop_map(|(n, o)| format!("pwrite {n} xyz {o}")),
        1 => (fd(), prop::sample::select(vec!["0 5", "1 0", "2 1", "3 0", "4 8", "4 4", "67 3"])).prop_map(|(n, c)| format!("fcntl {n} {c}")),
    ]
}
fn program() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(line(), 0..40)
}

/// Run a line; None when it failed.
fn ask(system: &mut System, line: &str) -> Option<String> {
    call(system, &line.split(' ').collect::<Vec<_>>()).unwrap_or_else(|| panic!("not a call: {line}")).ok()
}
fn after(lines: &[String]) -> System {
    let mut system = System::new();
    for l in lines {
        ask(&mut system, l);
    }
    system
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn a_failed_call_changes_nothing_and_the_counts_hold(lines in program()) {
        let mut system = System::new();
        for l in &lines {
            let before = system.clone();
            let answer = ask(&mut system, l);
            prop_assert!(answer.is_some() || before == system, "{l} failed and changed something");
            prop_assert_eq!(system.audit(), Ok(()), "after {}", l);
        }
    }

    // open(2), dup(2): "the lowest numbered file descriptor available"
    #[test]
    fn a_new_descriptor_is_the_lowest_free(lines in program(), fd in 3_i64..8) {
        let mut system = after(&lines);
        let free = (3..).find(|n| ask(&mut system.clone(), &format!("fcntl {n} 1 0")).is_none()).unwrap_or(0);
        for l in ["open . 0 0".to_owned(), format!("dup {fd}")] {
            if let Some(got) = ask(&mut system.clone(), &l) {
                prop_assert_eq!(got, free.to_string());
            }
        }
        if ask(&mut system, "pipe").is_some() {
            prop_assert_ne!(ask(&mut system, &format!("fcntl {free} 1 0")), None);
        }
    }

    // rename(2): "causes the link named old to be renamed as new"
    #[test]
    fn a_rename_moves_what_the_name_was(lines in program(), old in path(), new in path()) {
        prop_assume!(!old.is_empty() && !new.is_empty());
        // (the new name must not lead through the old one, by ".." or a symbolic link: it would
        // lead nowhere afterwards)
        prop_assume!(!new.contains(".."));
        let lines: Vec<String> = lines.into_iter().filter(|l| !l.starts_with("symlink")).collect();
        let mut system = after(&lines);
        let was = ask(&mut system, &format!("lstat {old}"));
        let other = ask(&mut system, &format!("lstat {new}"));
        if ask(&mut system, &format!("rename {old} {new}")).is_some() {
            prop_assert!(was.is_some());
            let now = ask(&mut system, &format!("lstat {new}"));
            // (its link count and size stay: one name went, one came. When the two were already
            // names of one file nothing is done, and the answers are equal all the same.)
            prop_assert!(now == was, "{old} {new}: {was:?}, {other:?}, {now:?}");
        }
    }

    // link(2), unlink(2)
    #[test]
    fn a_link_and_its_removal_undo_each_other(lines in program(), old in path(), new in path()) {
        prop_assume!(!old.is_empty() && !new.is_empty());
        let mut system = after(&lines);
        let before = system.clone();
        if ask(&mut system, &format!("link {old} {new}")).is_some() {
            prop_assert_eq!(ask(&mut system, &format!("stat {old}")), ask(&mut system, &format!("stat {new}")));
            prop_assert_ne!(ask(&mut system, &format!("unlink {new}")), None);
            prop_assert!(system == before);
        }
    }

    // pwrite(2), pread(2): what is written is read back, and neither moves the offset
    #[test]
    fn written_bytes_are_read_back(lines in program(), offset in 0_i64..20) {
        let mut system = after(&lines);
        let Some(fd) = ask(&mut system, "open . 0 0") else { return Ok(()) };
        ask(&mut system, &format!("close {fd}"));
        if ask(&mut system, "open new 0xa02 0600").is_some() {
            ask(&mut system, &format!("lseek {fd} 2 0"));
            prop_assert_eq!(ask(&mut system, &format!("pwrite {fd} hey {offset}")), Some("3".to_owned()));
            prop_assert_eq!(ask(&mut system, &format!("pread {fd} 9 {offset}")), Some("3 686579".to_owned()));
            prop_assert_eq!(ask(&mut system, &format!("lseek {fd} 0 1")), Some("2".to_owned()));
        }
    }

    // a volume that compares names without case: the case a program writes them in changes no
    // answer (the texts of links apart, which are kept as written)
    #[test]
    fn the_case_of_names_changes_no_answer(lines in program(), upper in prop::collection::vec(any::<bool>(), 40)) {
        let (mut plain, mut other) = (System::new(), System::new());
        for (l, up) in lines.iter().zip(&upper) {
            let mut words: Vec<String> = l.split(' ').map(str::to_owned).collect();
            let names = match words[0].as_str() {
                "rename" | "link" | "symlink" => 1..3,
                "open" | "mkdir" | "unlink" | "rmdir" | "stat" | "lstat" | "chdir" | "chmod" | "truncate" => 1..2,
                _ => 0..0,
            };
            for w in &mut words[names] {
                *w = if *up { w.to_uppercase() } else { w.to_lowercase() };
            }
            prop_assert_eq!(ask(&mut plain, l), ask(&mut other, &words.join(" ")), "{}", l);
        }
    }
}

/// The files of the suite `loads`.
static FILES: LazyLock<Vec<(String, Vec<u8>)>> = LazyLock::new(macho::files);

/// A file of the suite with a few of its header's bytes and commands' changed.
fn file() -> impl Strategy<Value = Vec<u8>> {
    let byte = prop_oneof![Just(0_u8), Just(1), Just(5), Just(7), Just(0xFF), any::<u8>()];
    (0..FILES.len(), prop::collection::vec((0_usize..0x200, byte), 0..4)).prop_map(|(n, changes)| {
        let mut bytes = FILES[n].1.clone();
        for (at, byte) in changes {
            if let Some(b) = bytes.get_mut(at) {
                *b = byte;
            }
        }
        bytes
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20000))]

    /// Whatever the file: whole pages, each address in one range, none below the lowest one, and
    /// a start that is mapped.
    #[test]
    fn a_program_starts_in_memory_of_its_own(file in file()) {
        if let Ok(image) = load(&file, 0) {
            prop_assert!(image.lowest >= 0x1000);
            for (n, r) in image.ranges.iter().enumerate() {
                prop_assert!(r.start < r.end && r.start % 0x1000 == 0 && r.end % 0x1000 == 0);
                prop_assert!(r.start >= image.lowest);
                prop_assert!(image.ranges[n + 1..].iter().all(|o| o.end <= r.start || r.end <= o.start));
            }
            prop_assert!(image.ranges.iter().any(|r| (r.start..r.end).contains(&image.entry)));
        }
    }

    /// A file that can be anywhere is the same program further on.
    #[test]
    fn a_slide_moves_everything(file in file(), pages in 1_u64..0x1_0000) {
        let slide = pages * 0x1000;
        if let (Ok(here), Ok(there)) = (load(&file, 0), load(&file, slide)) {
            let by = there.entry - here.entry;
            prop_assert!(by == 0 || by == slide);
            prop_assert_eq!(there.lowest, here.lowest + by);
            for (a, b) in here.ranges.iter().zip(&there.ranges) {
                prop_assert_eq!((a.start + by, a.end + by, a.rights, a.file), (b.start, b.end, b.rights, b.file));
            }
        }
    }

    /// A program of the suite in a fat file runs as it does alone.
    #[test]
    fn a_slice_is_the_file_itself(n in 0..FILES.len(), before in 1_usize..8) {
        let thin = &FILES[n].1;
        if let Ok(alone) = load(thin, 0) {
            if thin.starts_with(&[0xCF, 0xFA]) {
                let at = before * 0x1000;
                let mut fat: Vec<u8> = [0xCAFE_BABE, 1, 0x0100_0007, u32::from_le_bytes(thin[8..12].try_into().unwrap()), at as u32, thin.len() as u32, 12].iter().flat_map(|w: &u32| w.to_be_bytes()).collect();
                fat.resize(at, 0);
                fat.extend(thin);
                let inside = load(&fat, 0).unwrap();
                prop_assert_eq!(run(thin, &alone), run(&fat, &inside));
            }
        }
    }
}
