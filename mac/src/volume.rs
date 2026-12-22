//! The suites about what a volume keeps beside names and bytes, and about memory: `times` (which
//! call changes which time), `space` (the blocks a file takes), `lists` (what a directory gives
//! its reader) and `memory` (mmap, munmap, mprotect, on files and on nothing).
use kikizake::rng::XorShift32;

use crate::generate::{Out, TARGETS};

// A read marks what it read, and the time of access is written at the next look at it, or by the
// system at a moment of its own: so every case looks right after what may have marked something.

/// What shows every time that a call on the names of a case can have changed.
const TIMES: &[&str] = &["times a", "times b", "times a/b", "times c", "times d", "times ."];

fn owned(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|&l| l.to_owned()).collect()
}
fn put(o: &mut Out, name: &str, lines: &[String]) {
    o.case(name, lines.iter().map(String::as_str));
}

pub(crate) fn times() -> String {
    let mut o = Out::new("times");
    // one call on every kind of name; the look at the end is a moment later
    let single = [
        "stat @", "unlink @", "rmdir @", "mkdir @ 0750", "readlink @ 8", "chdir @", "access @ 4", "chmod @ 0600", "chmod @ 0755",
        "truncate @ 0", "truncate @ 3", "truncate @ 5", "truncate @ 9", "symlink c @", "link @ c", "rename @ c", "rename @ @", "touch @",
        "utimes @ 1000 5 2000 6", "open @ 0 0", "open @ 1 0", "open @ 2 0", "open @ 0x200 0644", "open @ 0x400 0", "open @ 0x401 0",
        "open @ 0xa01 0644", "open @ 0x200000 0",
    ];
    for (what, make, name) in TARGETS {
        for (n, call) in single.iter().enumerate() {
            let mut lines = owned(make);
            lines.extend(["tick".to_owned(), call.replace('@', name)]);
            // (from another directory the name is another one's)
            if !call.starts_with("chdir") {
                lines.push(format!("times {name}"));
            }
            lines.push("tick".to_owned());
            lines.extend(owned(TIMES));
            put(&mut o, &format!("{what}-{n}"), &lines);
        }
    }
    // calls on a descriptor, looked at at once, a moment later, and after close
    let own: [(&str, &[&str]); 7] = [
        ("empty", &["open a 0x202 0644"]),
        ("full", &["open a 0x202 0644", "write 3 hello", "close 3", "tick", "open a 2 0"]),
        ("append", &["open a 0x202 0644", "write 3 hello", "close 3", "tick", "open a 0xa 0"]),
        ("read-only", &["open a 0x202 0644", "write 3 hello", "close 3", "tick", "open a 0 0"]),
        ("directory", &["mkdir a 0755", "mkdir a/b 0755", "tick", "open a 0 0"]),
        ("directory-empty", &["mkdir a 0755", "tick", "open a 0 0"]),
        ("pipe", &["pipe", "fcntl 3 4 4"]),
    ];
    let calls: [&[&str]; 28] = [
        &["read 3 0"], &["read 3 5"], &["read 3 5", "ftimes 3", "tick", "times a", "read 3 5"], &["lseek 3 0 2", "read 3 5"], &["pread 3 5 0"],
        &["pread 3 5 0", "ftimes 3", "tick", "times a", "tick", "pread 3 5 0"], &["write 3 ''"], &["write 3 x"], &["write 3 x", "tick", "times a", "write 3 y"],
        &["pwrite 3 x 0"], &["pwrite 3 '' 0"], &["write 3 x", "tick", "times a", "pread 3 5 0"], &["ftruncate 3 0"], &["ftruncate 3 5"], &["ftruncate 3 9"],
        &["ftruncate 3 2"], &["fsync 3"], &["write 3 x", "tick", "fsync 3"], &["fstat 3"], &["dup 3"], &["fcntl 3 4 4"], &["futimes 3 1000 5 2000 6"],
        &["list 3 1024"], &["list 3 1024", "ftimes 3", "tick", "times a", "tick", "lseek 3 0 0", "list 3 1024"], &["list 3 16"], &["lseek 3 0 0"],
        &["list 3 1024", "futimes 3 1000 0 2000 0", "tick", "list 3 1024"], &["futimes 3 1000 0 2000 0", "tick", "read 3 0"],
    ];
    for (what, make) in own {
        for (n, call) in calls.iter().enumerate() {
            let mut lines = owned(make);
            lines.push("tick".to_owned());
            lines.extend(owned(call));
            lines.extend(owned(&["ftimes 3", "tick", "ftimes 3", "times a", "close 3", "times a", "tick", "times a", "times ."]));
            put(&mut o, &format!("{what}-{n}"), &lines);
        }
    }
    // the two ends of a pipe
    let ends = ["ftimes 3", "ftimes 4"];
    for (n, calls) in [&["write 4 hello", "read 3 2"][..], &["write 4 ''", "read 3 0"], &["read 3 5", "write 4 x"], &["write 4 hello", "close 4", "read 3 9"], &["write 4 hello", "close 3", "ftimes 4"], &["futimes 4 1 0 2 0", "fsync 4"], &["read 4 1", "write 3 x"]].iter().enumerate() {
        let mut lines = owned(&["pipe", "fcntl 3 4 4", "fcntl 4 4 4"]);
        for call in *calls {
            lines.extend(owned(&["tick", call, ends[0], ends[1]]));
        }
        put(&mut o, &format!("ends-{n}"), &lines);
    }
    // when a read renews the time of access: after times set to be older and younger than each other
    for (a, m) in [("1000 0", "2000 0"), ("2000 0", "1000 0"), ("1000 0", "1000 0"), ("0 0", "0 0"), ("-5 0", "-9 0"), ("1000 999999", "3000 1"), ("4000000000 0", "4000000001 0"),
        ("1000 0", "-9 0"), ("-9 0", "1000 0"), ("9223372036 0", "9223372037 0"), ("-9223372036 0", "-9223372037 0"), ("18446744073 0", "18446744074 0"), ("20000000000 0", "-20000000000 0"), ("1000 -1", "1000 1000000")] {
        for (n, read) in [&["read 3 5"][..], &["read 3 5", "times a", "tick", "times a", "read 3 5"], &["write 3 x", "tick", "read 3 5"], &["chmod a 0600", "tick", "read 3 5"], &["link a b", "tick", "read 3 5"], &["fstat 3"]].iter().enumerate() {
            let mut lines = owned(&["open a 0x202 0644", "write 3 hellohello", "lseek 3 0 0", "tick"]);
            lines.push(format!("utimes a {a} {m}"));
            lines.extend(owned(&["times a", "tick"]));
            lines.extend(owned(read));
            lines.extend(owned(&["times a", "tick", "times a", "close 3", "times a"]));
            put(&mut o, &format!("set-{a}-{m}-{n}").replace(' ', "."), &lines);
        }
    }
    for (n, bad) in ["1000 -1 2000 0", "1000 1000000 2000 0", "1000 0 2000 1000000", "1000 0 2000 -1", "-1 0 -1 0"].iter().enumerate() {
        put(&mut o, &format!("set-bad-{n}"), &[owned(&["open a 0x202 0644", "tick"]), vec![format!("utimes a {bad}"), "times a".into(), format!("futimes 3 {bad}"), "times a".into()]].concat());
    }
    // who may set them: the owner any, another who can write only now (all files are the user's)
    for mode in ["0444", "0", "0200"] {
        put(&mut o, &format!("set-mode-{mode}"), &[owned(&["open a 0x201 0644", "tick"]), vec![format!("chmod a {mode}")], owned(&["tick", "touch a", "times a", "utimes a 1000 0 2000 0", "times a"])].concat());
    }
    // what a change of names does to both directories, the node and what it replaces
    let made = ["mkdir a 0755", "mkdir b 0755", "open a/a 0x201 0644", "close 3", "link a/a a/c", "open b/a 0x201 0644", "close 3", "link b/a b/c", "mkdir a/d 0755", "mkdir b/d 0755"];
    for (n, call) in [
        "rename a/a b/b", "rename a/a b/a", "rename a/a a/b", "rename a/a a/c", "rename a/d b/d", "rename a/d b/b", "rename a/d a/b", "rename a/d a/d",
        "link a/a b/b", "link a/a a/b", "unlink a/a", "unlink b/c", "rmdir a/d", "symlink x a/b", "mkdir a/b 0700", "open a/b 0x201 0600", "open a/a 0x201 0600", "open a/a 0xa01 0600",
        "rename a/a b/d", "rmdir a", "unlink a/b", "rename a/a a/A", "rename a/d b", "rename a b", "rename a/a A/A",
    ].iter().enumerate() {
        let mut lines = owned(&made);
        lines.extend(["tick".to_owned(), (*call).to_owned(), "times a".to_owned(), "times b".to_owned(), "tick".to_owned()]);
        lines.extend(owned(&["times a", "times b", "times a/a", "times a/b", "times a/c", "times a/d", "times b/a", "times b/b", "times b/c", "times b/d", "times ."]));
        put(&mut o, &format!("names-{n}"), &lines);
    }
    random(&mut o);
    o.0
}

/// Random calls, each in a moment of its own.
fn random(o: &mut Out) {
    let mut r = XorShift32::new(0x6d61_6332);
    let paths = ["a", "b", "a/b", "b/a", "c"];
    for n in 0..600 {
        let mut lines = owned(&["mkdir a 0755", "open b 0x202 0644", "write 3 hello"]);
        for _ in 0..12 {
            let (p, q) = (*r.pick(&paths), *r.pick(&paths));
            let fd = r.range(3, 5);
            lines.push("tick".to_owned());
            lines.push(match r.range(0, 17) {
                0 | 1 => format!("open {p} {} 0644", r.pick(&["0x202", "0x202", "0", "0x602", "0xa"])),
                2 => format!("mkdir {p} 0755"),
                3 | 4 => format!("rename {p} {q}"),
                5 => format!("link {p} {q}"),
                6 => format!("symlink {p} {q}"),
                7 => format!("unlink {p}"),
                8 => format!("rmdir {p}"),
                9 | 10 => format!("write {fd} {}", r.pick(&["x", "hello", "''"])),
                11 | 12 => format!("pread {fd} 8 {}", r.range(0, 6)),
                13 => format!("ftruncate {fd} {}", r.range(0, 9)),
                14 => format!("chmod {p} 0755"),
                15 => format!("utimes {p} {} 0 {} 0", r.range(1, 9), r.range(1, 9)),
                16 => format!("list {fd} 1024"),
                _ => format!("close {fd}"),
            });
            lines.push(format!("times {p}"));
            lines.push(format!("times {q}"));
            lines.push(format!("ftimes {fd}"));
        }
        lines.extend(owned(TIMES));
        put(o, &format!("program-{n:03}"), &lines);
    }
}

pub(crate) fn space() -> String {
    let mut o = Out::new("space");
    let looks = ["space a", "tick", "fsync 3", "space a", "close 3", "space a"];
    for at in [0_u32, 1, 4095, 4096, 4097, 8191, 8192, 12_288, 65_535, 65_536, 131_072, 1_048_576, 16_777_216] {
        put(&mut o, &format!("write-at-{at}"), &[owned(&["open a 0x202 0644"]), vec![format!("pwrite 3 x {at}")], owned(&looks)].concat());
        put(&mut o, &format!("size-{at}"), &[owned(&["open a 0x202 0644"]), vec![format!("ftruncate 3 {at}")], owned(&looks)].concat());
        put(&mut o, &format!("cut-{at}"), &[owned(&["open a 0x202 0644", "pwrite 3 x 200000", "pwrite 3 x 0", "space a"]), vec![format!("ftruncate 3 {at}")], owned(&looks)].concat());
        put(&mut o, &format!("filled-{at}"), &[owned(&["open a 0x202 0644"]), vec![format!("ftruncate 3 {at}")], owned(&["pwrite 3 x 0", "pwrite 3 y 4096"]), owned(&looks)].concat());
    }
    for (what, make, name) in TARGETS {
        put(&mut o, &format!("kind-{what}"), &[owned(make), vec![format!("space {name}")], owned(&["space ."])].concat());
    }
    for length in [1_usize, 63, 64, 127, 128, 200, 250] {
        put(&mut o, &format!("link-{length}"), &[vec![format!("symlink {} a", "x".repeat(length))], owned(&["space a"])].concat());
    }
    o.0
}

pub(crate) fn lists() -> String {
    let mut o = Out::new("lists");
    let whole = ["list 3 4096", "list 3 4096"];
    // names of one directory: they come in the volume's order, whatever order they were made in
    let sets: [(&str, &[&str]); 13] = [
        ("none", &[]),
        ("one", &["a"]),
        ("five", &["a", "b", "c", "d", "A2"]),
        ("made-backwards", &["d", "c", "b", "a"]),
        ("cases", &["Readme", "README2", "readme3", "ReadMe4"]),
        ("lengths", &["x", "xx", "xxx", "xxxx", "xxxxx", "xxxxxx", "xxxxxxx", "xxxxxxxx", "xxxxxxxxx"]),
        ("dots", &[".a", "..b", "a.b", "a.", "..."]),
        ("digits", &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"]),
        ("latin", &["\u{e9}", "e\u{301}2", "\u{df}", "\u{c5}", "\u{130}", "\u{fb01}"]),
        ("kana", &["\u{304c}", "\u{304b}\u{3099}2", "\u{ff76}", "\u{30ab}", "\u{6f22}\u{5b57}", "\u{ac00}"]),
        ("greek", &["\u{3a3}", "\u{3c2}2", "\u{3c3}3", "\u{1f600}", "\u{10400}"]),
        ("marks", &["a-b", "a_b", "a+b", "a,b", "a=b", "a~b", "a@b", "a#b", "a%b"]),
        ("folded", &["\u{131}", "ss", "fi2", "\u{212a}", "\u{1e9e}3", "\u{1c4}", "\u{390}", "\u{13a0}", "\u{1100}\u{1161}"]),
    ];
    let with = |names: &[&str]| -> (Vec<String>, Vec<String>) {
        (names.iter().flat_map(|n| [format!("open {n} 0x201 0644"), "close 3".to_owned()]).collect(), names.iter().map(|n| format!("unlink {n}")).collect())
    };
    for (what, names) in sets {
        let (make, unmake) = with(names);
        put(&mut o, &format!("names-{what}"), &[make, owned(&["open . 0 0"]), owned(&whole), unmake].concat());
    }
    // many names of random letters
    let mut r = XorShift32::new(0x6d61_6333);
    for n in 0..24 {
        let names: Vec<String> = (0..r.range(8, 40)).map(|k| {
            let letters: String = (0..r.range(1, 20)).map(|_| *r.pick(&['a', 'b', 'E', 'q', 'Z', '0', '7', '.', '-', '_', '\u{e4}', '\u{3042}'])).collect();
            format!("{k}{letters}")
        }).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (make, unmake) = with(&names);
        put(&mut o, &format!("many-{n}"), &[make, owned(&["open . 0 0"]), owned(&[whole[0], whole[0], whole[0], whole[0]]), unmake].concat());
    }
    // two spellings: whether they name one file, and which one the directory keeps
    let spellings = [
        ("a", "A"), ("\u{df}", "ss"), ("\u{fb01}", "fi"), ("\u{131}", "i"), ("\u{130}", "i\u{307}"), ("\u{e9}", "\u{c9}"), ("\u{e9}", "e\u{301}"), ("\u{3a3}", "\u{3c2}"),
        ("\u{212a}", "k"), ("\u{212b}", "\u{e5}"), ("\u{ff76}", "\u{30ab}"), ("\u{ac00}", "\u{1100}\u{1161}"), ("\u{304c}", "\u{304b}"), ("\u{1c4}", "\u{1c6}"), ("\u{13a0}", "\u{ab70}"),
        ("a\u{323}\u{307}", "a\u{307}\u{323}"), ("\u{200d}a", "a"),
    ];
    for (n, (one, other)) in spellings.iter().enumerate() {
        put(&mut o, &format!("spelled-{n}"), &[vec![format!("open {one} 0x201 0644"), format!("lstat {other}"), format!("open {other} 0x201 0644")], owned(&["open . 0 0", "list 5 1024"]), vec![format!("rename {one} {other}")], owned(&["lseek 5 0 0", "list 5 1024"]), vec![format!("unlink {one}"), format!("unlink {other}")]].concat());
    }
    // many short names: where a buffer ends, and what its flags take of it
    let forty: Vec<String> = (0..40).map(|n| format!("n{n}")).collect();
    let (make, unmake) = with(&forty.iter().map(String::as_str).collect::<Vec<_>>());
    for size in [992, 1020, 1023, 1024, 1027, 1028, 1055, 1056, 1059, 1060, 1344, 1347, 1348] {
        put(&mut o, &format!("forty-{size}"), &[make.clone(), owned(&["open . 0 0"]), vec![format!("list 3 {size}"); 3], owned(&["lseek 3 0 1"]), unmake.clone()].concat());
    }
    let kinds = ["open a 0x201 0644", "close 3", "mkdir b 0755", "symlink a c", "mkdir b/a 0755", "open b/b 0x201 0644", "close 3"];
    // the size of the buffer
    for size in [0, 1, 20, 31, 32, 33, 63, 64, 65, 95, 96, 100, 127, 128, 160, 1023, 1024, 1025, 2048, 4095, 4096] {
        put(&mut o, &format!("size-{size}"), &[owned(&kinds), owned(&["open . 0 0"]), vec![format!("list 3 {size}"); 6], owned(&["lseek 3 0 1"])].concat());
    }
    for size in [0, 1, 8, 16, 31, 32, 33] {
        put(&mut o, &format!("size-then-{size}"), &[owned(&kinds), owned(&["open . 0 0", "list 3 64"]), vec![format!("list 3 {size}"); 5], owned(&["lseek 3 0 1"])].concat());
    }
    // what a descriptor of another kind answers
    for (what, make) in [("file", "open a 0 0"), ("directory", "open b 0 0"), ("link", "open c 0x200000 0"), ("link-to-file", "open c 0 0"), ("pipe", "pipe"), ("closed", "close 9"), ("directory-only", "open b 0x100000 0")] {
        put(&mut o, &format!("kind-{what}"), &[owned(&kinds), owned(&[make, "list 3 1024", "list 3 1024", "lseek 3 0 1"])].concat());
    }
    for mode in ["0", "0100", "0300", "0400", "0500"] {
        put(&mut o, &format!("mode-{mode}"), &[owned(&kinds), vec![format!("chmod b {mode}")], owned(&["open b 0 0", "list 3 1024", "chmod b 0700"])].concat());
        put(&mut o, &format!("mode-after-{mode}"), &[owned(&kinds), owned(&["open b 0 0"]), vec![format!("chmod b {mode}")], owned(&["list 3 1024", "chmod b 0700"])].concat());
    }
    // reading on after a change, and from positions
    for (n, change) in ["unlink a", "rmdir d", "open d 0x201 0644", "rename a d", "unlink c", "rename c a", "mkdir A2 0755"].iter().enumerate() {
        for size in [32, 64, 96] {
            let after = if change.contains("A2") { "rmdir A2" } else { "stat ." };
            put(&mut o, &format!("change-{n}-{size}"), &[owned(&kinds), owned(&["open . 0 0"]), vec![format!("list 3 {size}"), (*change).to_owned()], vec!["list 3 1024".to_owned(); 2], owned(&["lseek 3 0 0", "list 3 1024", after])].concat());
        }
    }
    for to in ["0 0", "1 0", "2 0", "3 0", "-1 0", "0 1", "-1 1", "1 1", "0 2", "-1 2", "100000 0", "0 3", "0 4", "0x7fffffffffffffff 0",
        "0x7ffffffe 0", "0x7fffffff 0", "0x80000000 0", "0xffffffff 0", "0x100000000 0", "0x100000001 0", "0x100000002 0", "0x100000003 0", "0x200000002 0", "0x4000000000000000 0"] {
        put(&mut o, &format!("seek-{to}").replace(' ', "."), &[owned(&kinds), owned(&["open . 0 0", "list 3 64"]), vec![format!("lseek 3 {to}")], owned(&["list 3 1024", "list 3 1024", "lseek 3 0 1"])].concat());
    }
    for bit in 32..63 {
        put(&mut o, &format!("seek-bit-{bit}"), &[owned(&kinds), owned(&["open . 0 0"]), vec![format!("lseek 3 {} 0", 1_i64 << bit)], owned(&["list 3 1024", "list 3 1024", "lseek 3 0 1"])].concat());
        put(&mut o, &format!("seek-bit-{bit}-at-3"), &[owned(&kinds), owned(&["open . 0 0", "list 3 64"]), vec![format!("lseek 3 {} 0", 1_i64 << bit | 3)], owned(&["list 3 64", "list 3 1024", "lseek 3 0 1"])].concat());
    }
    // back to a position the directory gave, after a change
    for (n, change) in ["fstat 3", "unlink a", "open d 0x201 0644", "rename a d", "unlink c", "mkdir A2 0755"].iter().enumerate() {
        for to in ["0x100000002", "0x200000003", "3", "0x100000003"] {
            let after = if change.contains("A2") { "rmdir A2" } else { "stat ." };
            put(&mut o, &format!("back-{n}-{to}"), &[owned(&kinds), owned(&["open . 0 0", "list 3 64", "list 3 32", change]), vec![format!("lseek 3 {to} 0")], owned(&["list 3 1024", "list 3 1024", after])].concat());
        }
    }
    put(&mut o, "two-readers", &[owned(&kinds), owned(&["open . 0 0", "open . 0 0", "list 3 64", "list 4 64", "list 3 32", "list 4 32", "unlink a", "list 3 1024", "list 4 1024"])].concat());
    put(&mut o, "two-directories", &[owned(&kinds), owned(&["open . 0 0", "open b 0 0", "list 3 64", "list 4 64", "list 3 32", "list 4 32", "list 3 32", "list 4 32"])].concat());
    // descriptors that share a position, and one that does not
    put(&mut o, "shared", &[owned(&kinds), owned(&["open . 0 0", "dup 3", "open . 0 0", "list 3 64", "list 4 64", "list 5 64", "lseek 4 0 0", "list 3 64"])].concat());
    put(&mut o, "removed", &owned(&["mkdir a 0755", "open a 0 0", "rmdir a", "list 3 1024", "list 3 1024", "fstat 3"]));
    o.0
}

pub(crate) fn memory() -> String {
    let mut o = Out::new("memory");
    // (MAP_SHARED 1, MAP_PRIVATE 2, MAP_FIXED 0x10, MAP_ANON 0x1000; the file has three pages, the
    // last of one byte)
    let file = |flags: &str| [owned(&["open a 0x202 0644", "write 3 A", "pwrite 3 B 4096", "pwrite 3 C 8192", "close 3"]), vec![format!("open a {flags} 0")]].concat();
    // (another file for the calls that copy between a file and the region: a read of a file into a
    // mapping of the same page of it never returns on macOS, and cannot be killed)
    let two = || [file("2"), owned(&["open b 0x202 0644", "write 4 abcdef", "pwrite 4 g 4096", "pwrite 4 h 8192"])].concat();
    for prot in 0..8 {
        for flags in [0x1012, 0x1011, 0x1010, 0x1013, 0x1002, 0x1001, 0x12, 0x11, 0x10, 0x13, 0x2, 0x1] {
            for (mode, access) in [("read", "0"), ("write", "1"), ("both", "2")] {
                let anonymous = flags & 0x1000 != 0;
                if anonymous && mode != "read" {
                    continue; // (the descriptor is -1)
                }
                let fd = if anonymous { -1 } else { 3 };
                put(&mut o, &format!("map-{prot}-{flags:x}-{mode}"), &[file(access), vec![format!("mmap 4096 16384 {prot} {flags:#x} {fd} 0"), "pages".into()]].concat());
            }
        }
    }
    // the arguments
    for (n, line) in [
        "mmap 0 0 3 0x1012 -1 0", "mmap 0 1 3 0x1012 -1 0", "mmap 0 4095 3 0x1012 -1 0", "mmap 0 4097 3 0x1012 -1 0", "mmap 1 4096 3 0x1012 -1 0", "mmap 1 4096 3 0x1002 -1 0",
        "mmap 4095 1 3 0x1002 -1 0", "mmap 0 -1 3 0x1002 -1 0", "mmap 0 -4096 3 0x1002 -1 0", "mmap 0 4096 3 0x1012 -1 1", "mmap 0 4096 3 0x1012 -1 4096", "mmap 0 4096 3 0x1012 0 0",
        "mmap 0 4096 3 0x1012 3 0", "mmap 0 4096 3 0x1012 9 0", "mmap 0 4096 3 0x1012 -2 0", "mmap 0 4096 3 0x12 -1 0", "mmap 0 4096 3 0x12 9 0", "mmap 0 4096 3 0x12 3 1",
        "mmap 1 4096 3 0x12 3 1", "mmap 1 4096 1 0x2 3 1", "mmap 1 4095 1 0x2 3 1", "mmap 0 4096 1 0x12 3 4096", "mmap 0 8192 1 0x12 3 4096", "mmap 0 4096 1 0x12 3 12288",
        "mmap 0 4096 1 0x12 3 -4096", "mmap 0 4096 1 0x12 3 0x7ffffffffffff000", "mmap 0 0 1 0x12 3 0", "mmap 0 4096 1 0x92 3 0", "mmap 0 4096 1 0x212 3 0", "mmap 0 4096 3 0x1112 -1 0",
        "mmap 0 4096 3 0x1052 -1 0", "mmap 0 4096 3 0x1812 -1 0", "mmap 0 4096 7 0x1812 -1 0", "mmap 0 4096 3 0x5012 -1 0", "mmap 0 4096 3 0x21012 -1 0", "mmap 0 4096 0x10 0x1012 -1 0", "mmap 0 4096 -1 0x1012 -1 0",
    ].iter().enumerate() {
        put(&mut o, &format!("arguments-{n}"), &[file("2"), owned(&[line, "pages"])].concat());
    }
    for (what, make) in [("directory", &["mkdir b 0755", "open b 0 0"][..]), ("pipe", &["pipe"]), ("removed", &["open b 0x202 0644", "write 3 z", "unlink b"]), ("empty", &["open b 0x202 0644"])] {
        put(&mut o, &format!("map-of-{what}"), &[owned(make), owned(&["mmap 0 4096 1 0x12 3 0", "mmap 0 4096 1 0x11 3 0", "pages"])].concat());
    }
    // which of two faults is told
    let (descriptors, places) = ([("file", "3"), ("none", "9"), ("pipe", "4"), ("nothing", "-1"), ("read-only", "6")], ["0 4096", "1 4096", "0 0", "0 -1", "0 -4096", "-4096 8192"]);
    for (what, fd) in descriptors {
        for (n, place) in places.iter().enumerate() {
            for flags in ["0x11", "0x12", "0x1012", "0x2"] {
                let lines = ["0", "1", "-4096"].map(|offset| format!("mmap {place} 3 {flags} {fd} {offset}"));
                put(&mut o, &format!("faults-{what}-{n}-{flags}"), &[file("2"), owned(&["pipe", "open a 0 0"]), lines.to_vec(), owned(&["pages"])].concat());
            }
        }
    }
    // each bit of the protection, of the flags and of the tag that stands for a descriptor
    for bit in 0..32 {
        let value = 1_i64 << bit;
        put(&mut o, &format!("bit-{bit}"), &[file("2"), vec![
            format!("mmap 0 4096 {value} 0x1012 -1 0"), format!("mmap 4096 4096 {value} 0x11 3 0"), format!("mmap 8192 4096 3 {:#x} -1 0", 0x1012 | value), format!("mmap 12288 4096 3 {:#x} 3 0", 0x12 | value),
            format!("mmap 16384 4096 3 0x1012 {value} 0"), "pages".into(), format!("mprotect 0 4096 {value}"), format!("mprotect 4096 4096 {value}"), "pages".into(), format!("msync 0 4096 {value}"), "pages".into(),
        ]].concat());
    }
    // bytes put after the end of a file, in its last page: who sees them, and until when
    let tails = [
        "pages", "msync 0 16384 0x10", "msync 0 16384 1", "fsync 3", "pwrite 3 Z 0", "pwrite 3 Z 8192", "pwrite 3 Z 8193", "pwrite 3 Z 8195", "pwrite 3 Z 8197", "pwrite 3 Z 8200", "pwrite 3 Z 12288", "pwrite 3 '' 9000", "ftruncate 3 8193", "ftruncate 3 8194",
        "ftruncate 3 8196", "ftruncate 3 8192", "ftruncate 3 8191", "ftruncate 3 12288", "ftruncate 3 20000", "ftruncate 3 0", "munmap 0 16384", "munmap 0 4096", "mprotect 0 16384 1", "pread 3 16 8190", "close 3", "fill 4 8193 1 3",
    ];
    for tail in tails {
        for (n, look) in [&["spill 4 8190 16 100"][..], &["ftruncate 3 8210", "pread 3 24 8190"], &["pwrite 3 Y 8210", "pread 3 24 8190"], &["mmap 16384 16384 3 0x12 3 0", "spill 4 24574 16 100"], &["mmap 16384 16384 3 0x11 3 0", "spill 4 24574 16 100"]].iter().enumerate() {
            put(&mut o, &format!("tail-{n}-{tail}").replace(' ', "."), &[two(), owned(&["mmap 0 16384 3 0x11 3 0", "fill 4 8193 6 0", "stat a", tail]), owned(look), owned(&["pread 4 16 100", "stat a", "pages"])].concat());
        }
    }
    // where no page of the file is asked for
    for offset in ["-8192", "-4096", "-1", "0x7ffffffffffff000", "0x7fffffffffffe000", "0x100000000"] {
        for size in ["0", "1", "4096", "8192", "12288"] {
            for flags in ["0x2", "0x1", "0x1002"] {
                let fd = if flags == "0x1002" { "-1" } else { "3" };
                put(&mut o, &format!("far-{flags}-{size}-{offset}"), &[file("2"), vec![format!("mmap 0 {size} 3 {flags} {fd} {offset}"), "pages".into()]].concat());
            }
        }
    }
    // MAP_32BIT with an address that is only wished for
    put(&mut o, "low", &[file("2"), owned(&["mmap 0 4096 3 0x9002 -1 0", "mmap 0 4096 3 0x8002 3 0", "pages"])].concat());
    // the protection that only mappings of files take
    for (n, make) in ["mmap 0 8192 3 0x12 3 0", "mmap 0 8192 3 0x11 3 0", "mmap 0 8192 1 0x12 3 0", "mmap 0 8192 3 0x1011 -1 0", "mmap 0 8192 3 0x12 3 12288"].iter().enumerate() {
        put(&mut o, &format!("for-files-{n}"), &[file("2"), owned(&[make, "pages", "mprotect 0 4096 0x21", "mprotect 0 16384 0x21", "mprotect 0 16384 0x80", "mprotect 8192 4096 0x20", "mmap 8192 4096 3 0x1012 -1 0", "mprotect 4096 8192 0x21", "pages"])].concat());
    }
    // a private mapping past the end of the file, and what the file gets there later
    for look in ["pages", "fstat 3"] {
        for (n, steps) in [
            &["ftruncate 3 16384", "pwrite 3 Q 12288", "ftruncate 3 0", "ftruncate 3 16384"][..], &["pwrite 3 Q 12288", "pwrite 3 R 12288", "ftruncate 3 1"], &["ftruncate 3 0", "pwrite 3 Q 0", "pwrite 3 R 4096"],
            &["ftruncate 3 16384", "mprotect 0 16384 3", "pwrite 3 Q 12288", "pwrite 3 R 12289"],
        ].iter().enumerate() {
            let lines: Vec<&str> = steps.iter().flat_map(|&step| [step, look]).collect();
            put(&mut o, &format!("past-{n}-{}", &look.replace(' ', ".")), &[file("2"), owned(&["mmap 0 16384 1 0x12 3 0"]), owned(&lines), owned(&["pages"])].concat());
        }
    }
    // what a mapping lets itself be made into
    for access in ["0", "2"] {
        for flags in ["0x11", "0x12"] {
            for before in [0, 1, 3, 4] {
                put(&mut o, &format!("raise-{access}-{flags}-{before}"), &[file(access), vec![format!("mmap 0 8192 {before} {flags} 3 0")], owned(&["pages", "mprotect 0 4096 3", "pages", "mprotect 0 8192 7", "pages", "mprotect 0 8192 1", "pages"])].concat());
            }
        }
    }
    // calls on parts of what is mapped: five pages, one free, three pages
    let laid = ["mmap 0 20480 3 0x1012 -1 0", "mmap 24576 12288 1 0x12 3 0", "pages"];
    let mut calls: Vec<String> = Vec::new();
    for (at, size) in [(0, 0), (0, 1), (0, 4096), (0, 4097), (4096, 8192), (4097, 1), (1, 4096), (4095, 2), (16384, 8192), (16384, 12288), (20480, 4096), (24576, 4096), (40960, 4096), (0, 36864), (0, 65536), (-4096, 8192), (0, -1), (0, -4096), (4096, -4096)] {
        calls.push(format!("munmap {at} {size}"));
        calls.extend([0, 1, 2, 4, 5, 7, 8, -1].map(|prot| format!("mprotect {at} {size} {prot}")));
        calls.extend([0, 1, 2, 3, 0x10, 0x11, 0x12, 4].map(|flags| format!("msync {at} {size} {flags}")));
        if size > 0 {
            calls.push(format!("mmap {at} {size} 3 0x1012 -1 0"));
            calls.push(format!("mmap {at} {size} 3 0x1002 -1 0"));
        }
    }
    for (n, call) in calls.iter().enumerate() {
        put(&mut o, &format!("part-{n}"), &[file("2"), owned(&laid), vec![call.clone(), "pages".into(), "mprotect 0 4096 3".into(), "pages".into()]].concat());
    }
    // a file and its mappings, and the end of the file
    let steps = [
        "fill 4 0 5 4096", "spill 4 0 5 100", "pwrite 3 Z 0", "ftruncate 3 1", "ftruncate 3 0", "ftruncate 3 20000", "unlink a", "close 3", "msync 0 16384 0x10", "munmap 0 4096", "fill 4 4095 2 0", "spill 4 12287 2 0",
        "fill 4 16000 1000 0", "spill 4 16000 1000 0", "fill 4 12000 1000 0", "spill 4 12000 1000 0", "fill 4 12000 1000 9000", "spill 9 40960 5 0", "fill 4 40960 0 0", "fill 4 0 5 -1", "mprotect 0 16384 1", "mprotect 0 16384 0",
    ];
    for shared in ["0x11", "0x12"] {
        for first in steps {
            // (pages writes to every page it can: a private one is a copy from then on)
            put(&mut o, &format!("untouched-{shared}-{first}").replace(' ', "."), &[two(), vec![format!("mmap 0 16384 1 {shared} 3 0")], owned(&["pages", first, "pages", "mprotect 0 16384 3", "pwrite 3 Y 1", "pwrite 3 Y 4096", "pages", "pwrite 3 X 4096", "pages"])].concat());
            put(&mut o, &format!("unseen-{shared}-{first}").replace(' ', "."), &[two(), vec![format!("mmap 0 16384 1 {shared} 3 0")], owned(&[first, "pages", "pwrite 3 W 4096", "pages", "ftruncate 3 0", "pages", "pwrite 3 VVV 8191", "pages"])].concat());
            for second in steps {
                put(&mut o, &format!("file-{shared}-{first}-{second}").replace(' ', "."), &[two(), vec![format!("mmap 0 16384 3 {shared} 3 0")], owned(&["pages", first, "pages", second, "pages", "stat a", "pread 3 8 0", "stat b", "pread 4 8 0"])].concat());
            }
        }
    }
    let mut r = XorShift32::new(0x6d61_6334);
    for n in 0..400 {
        let mut lines = two();
        for _ in 0..12 {
            let mut pages = |from, to| r.range(from, to).saturating_mul(4096);
            let (at, size) = (pages(0, 12), pages(1, 5));
            let prot = r.pick(&[0, 1, 3, 3, 3, 5, 7]);
            lines.push(match r.range(0, 9) {
                0..=2 => format!("mmap {at} {size} {prot} 0x1012 -1 0"),
                3 => format!("mmap {at} {size} {prot} 0x12 3 {}", r.range(0, 2).saturating_mul(4096)),
                4 => format!("mmap {at} {size} {prot} 0x11 3 {}", r.range(0, 2).saturating_mul(4096)),
                5 => format!("munmap {at} {size}"),
                6 => format!("mprotect {at} {size} {prot}"),
                7 => format!("fill 4 {} {} {}", at.saturating_add(r.range(0, 4095)), r.range(1, 4096), r.range(0, 8192)),
                8 => format!("spill 4 {} {} {}", at.saturating_add(r.range(0, 4095)), r.range(1, 4096), r.range(0, 8192)),
                _ => format!("ftruncate 3 {}", r.pick(&[0, 1, 4096, 4097, 9000, 16384])),
            });
            lines.push("pages".to_owned());
        }
        put(&mut o, &format!("program-{n:03}"), &lines);
    }
    o.0
}
