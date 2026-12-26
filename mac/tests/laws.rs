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
        2 => (name(), prop::sample::select(vec!["1 0 2 0", "2 0 1 0", "-3 0 5 7", "5 0 -3 -1"])).prop_map(|(p, t)| format!("utimes {p} {t}")),
        1 => name().prop_map(|p| format!("touch {p}")),
        2 => (fd(), prop::sample::select(vec![16, 64, 100, 1024])).prop_map(|(n, size)| format!("list {n} {size}")),
        2 => (0_i64..6, 1_i64..4, 0_i64..8, prop::sample::select(vec!["0x1012 -1", "0x1002 -1", "0x11 3", "0x12 3", "0x12 4"])).prop_map(|(at, n, p, how)| format!("mmap {} {} {p} {how} 0", at * 4096, n * 4096)),
        1 => (0_i64..6, 0_i64..4).prop_map(|(at, n)| format!("munmap {} {}", at * 4096, n * 4096)),
        1 => (0_i64..6, 0_i64..4, 0_i64..8).prop_map(|(at, n, p)| format!("mprotect {} {} {p}", at * 4096, n * 4096)),
        1 => (prop::sample::select(vec!["fill", "spill"]), 0_i64..30_000, 0_u32..4096).prop_map(|(c, at, n)| format!("{c} 5 {at} {n} 0")),
    ]
}
fn program() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(line(), 0..40)
}

/// Run a line; None when it failed. (A copy that macOS never returns from is not made.)
fn ask(system: &mut System, line: &str) -> Option<String> {
    let answer = call(system, &line.split(' ').collect::<Vec<_>>());
    if answer.is_none() && (line.starts_with("fill") || line.starts_with("spill")) {
        return None;
    }
    answer.unwrap_or_else(|| panic!("not a call: {line}")).ok()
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
            // (rmdir reads a directory to see that it is not empty, which its time of access
            // shows, as an empty pipe's shows a read; pread has read, and copied some of it, when
            // its buffer turns out to end, and pwrite has written what came before that)
            let same = match l.split(' ').next() {
                Some("rmdir" | "read") => before.without_times() == system.without_times(),
                Some("fill" | "spill") => true,
                _ => before == system,
            };
            prop_assert!(answer.is_some() || same, "{l} failed and changed something");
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
            prop_assert!(system.without_times() == before.without_times());
        }
    }

    // getdirentries64(2): a reader gets every name once, whatever its buffers
    #[test]
    fn a_directory_is_read_whole(lines in program(), sizes in prop::collection::vec(64_usize..200, 1..5)) {
        let mut system = after(&lines);
        if ask(&mut system, "chdir .").is_none() {
            return Ok(());
        }
        let Some(fd) = ask(&mut system, "open . 0 0") else { return Ok(()) };
        let fd: i64 = fd.parse().unwrap();
        let names = |list: kikizake_mac::model::List| list.entries.into_iter().map(|e| e.name).collect::<Vec<_>>();
        let whole = names(system.list(fd, 4096).unwrap());
        ask(&mut system, &format!("lseek {fd} 0 0"));
        let mut parts = Vec::new();
        for size in sizes.iter().cycle() {
            let part = names(system.list(fd, *size).unwrap());
            if part.is_empty() {
                break;
            }
            parts.extend(part);
        }
        prop_assert_eq!(parts, whole);
    }

    // munmap(2), mprotect(2), msync(2): what is unmapped is not there, and nothing beside it goes
    #[test]
    fn a_range_that_is_unmapped_is_gone(lines in program(), at in 0_i64..6, count in 1_i64..4) {
        let mut system = after(&lines);
        let before = system.pages(16);
        prop_assert!(system.munmap(at * 4096, count * 4096).is_ok());
        for (page, (was, is)) in (0..).zip(before.iter().zip(system.pages(16))) {
            if (at..at + count).contains(&page) {
                prop_assert_eq!(is, kikizake_mac::model::Seen::Nothing);
                prop_assert!(system.msync(page * 4096, 1, 0).is_err() && system.mprotect(page * 4096, 1, 1).is_err());
            } else {
                prop_assert_eq!(*was, is);
            }
        }
    }

    // mmap(2), MAP_PRIVATE: what the program saw there stays, whatever becomes of the file
    #[test]
    fn a_private_page_does_not_follow_the_file(before in program(), size in 0_u32..9000, writes in prop::collection::vec((0_u32..9000, any::<bool>()), 1..6)) {
        let mut system = after(&before);
        let Some(fd) = ask(&mut system, "open new 0xa02 0600") else { return Ok(()) };
        ask(&mut system, &format!("ftruncate {fd} {size}"));
        ask(&mut system, "munmap 0 65536");
        let mapped = ask(&mut system, &format!("mmap 0 12288 1 0x12 {fd} 0"));
        prop_assert!(mapped.is_some());
        let mut seen = system.pages(3);
        for (at, cut) in writes {
            ask(&mut system, &if cut { format!("ftruncate {fd} {at}") } else { format!("pwrite {fd} Q {at}") });
            let now = system.pages(3);
            for (was, is) in seen.iter().zip(&now) {
                prop_assert!(*was == kikizake_mac::model::Seen::Nothing || was == is);
            }
            seen = now;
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
                "open" | "mkdir" | "unlink" | "rmdir" | "stat" | "lstat" | "chdir" | "chmod" | "truncate" | "utimes" | "touch" => 1..2,
                _ => 0..0,
            };
            for w in &mut words[names] {
                *w = if *up { w.to_uppercase() } else { w.to_lowercase() };
            }
            let (a, b) = (ask(&mut plain, l), ask(&mut other, &words.join(" ")));
            prop_assert_eq!(a.map(|a| a.to_lowercase()), b.map(|b| b.to_lowercase()), "{}", l);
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

/// A non-zero segment can round to an empty page range. Such a raw address
/// interval must not by itself establish that the entry is mapped.
#[test]
fn a_rounded_away_segment_cannot_supply_an_entry() {
    let mut file = FILES.iter().find(|(name, _)| name == "segments-text-size-huge").unwrap().1.clone();
    // Reproduce the failing generated file: set the __TEXT vmaddr to zero.
    let vmaddr = file.get_mut(128..136).unwrap();
    assert_eq!(vmaddr, &0x1_0000_0000u64.to_le_bytes());
    vmaddr.copy_from_slice(&0u64.to_le_bytes());
    assert_eq!(load(&file, 0), Err(kikizake_mac::load::Refusal::Killed));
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
