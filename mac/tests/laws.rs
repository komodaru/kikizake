//! What the manual pages promise of every program, checked on random ones: these laws are
//! written from the documentation, not from the recorded answers.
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
