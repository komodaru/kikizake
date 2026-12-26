//! The case files, made from structure (every operation on every kind of name, every combination
//! of open flags) and from fixed seeds (mac/cases/<suite>.txt is what `kikizake-mac gen <suite>`
//! prints; a test keeps them equal).
//!
//! No case may block or be killed: a pipe is made non-blocking before it is read, and is never
//! written after its last reader is closed (SIGPIPE).
use kikizake::rng::XorShift32;

/// A suite: its name and what makes its cases.
pub const SUITES: &[(&str, fn() -> String)] =
    &[("open", open), ("names", names), ("descriptors", descriptors), ("rights", rights), ("loads", crate::macho::loads), ("programs", programs),
      ("times", crate::volume::times), ("space", crate::volume::space), ("lists", crate::volume::lists), ("memory", crate::volume::memory),
      ("stdin", stdin), ("output", output), ("terminal", terminal), ("process", process),
      ("dynamic", crate::dynamic::cases)];

/// The cases of a suite.
pub fn suite(name: &str) -> Option<String> {
    SUITES.iter().find(|s| s.0 == name).map(|s| (s.1)())
}

/// The standard input of a command: a pipe whose writer sends what the `feed` lines say, each
/// some seconds after the one before, and closes it (runner/pass.sh). The only case of the suite,
/// since the pipe cannot be filled again.
fn stdin() -> String {
    let mut out = Out::new("stdin");
    out.case("stdin", [
        "feed abcdef", "feed ghij",
        "fstat 0", "read 0 0", "read 0 2", "fstat 0", "lseek 0 0 1", "pread 0 1 0", "write 0 x", "fcntl 0 1 0", "fcntl 0 3 0", "fsync 0",
        // (reads into a page that is not there, and into one that ends in the middle)
        "take 0 0 2", "mmap 0 4096 3 0x1012 -1 0", "take 0 4095 2", "take 0 0 2", "pages",
        // (what is there is given, though more was asked; the next read waits for the second part)
        "dup 0", "read 3 16", "read 3 16", "read 0 16", "read 0 16", "fstat 0",
        "isatty 0", "close 0", "isatty 0", "read 0 1", "read 3 1",
    ]);
    out.0
}

/// Standard output and standard error of a command: one pipe that another process reads (the
/// `piped` line, runner/pass.sh). Nothing is written to them by the case: what the executor says
/// is kept until the case has ended, so the pipe is empty while it is looked at.
fn output() -> String {
    let mut out = Out::new("output");
    out.case("output", [
        "piped",
        "fstat 1", "fstat 2", "read 1 1", "read 2 1", "lseek 1 0 1", "pread 1 1 0", "fsync 1", "isatty 1", "isatty 2",
        "fcntl 1 1 0", "fcntl 1 3 0", "fcntl 2 3 0", "dup 1", "fstat 3", "read 3 1",
    ]);
    out.0
}

/// Who a command is: the numbers getuid, getgid, getpid and getppid answer, as their relations.
fn process() -> String {
    let mut out = Out::new("process");
    out.case("who", ["who", "who"]);
    out.0
}

/// isatty(3) of every kind of descriptor that is no terminal.
fn terminal() -> String {
    let mut out = Out::new("terminal");
    out.case("file", ["open a 0x202 0644", "isatty 3", "close 3", "isatty 3"]);
    out.case("directory", ["mkdir a 0755", "open a 0 0", "isatty 3"]);
    out.case("pipe", ["pipe", "isatty 3", "isatty 4"]);
    out.case("closed", ["isatty 3", "isatty -1", "isatty 1000"]);
    out.0
}

/// Every kind of name a call can be given: what it is called, the lines that make it, the name.
pub(crate) const TARGETS: &[(&str, &[&str], &str)] = &[
    ("missing", &[], "a"),
    ("file", &["open a 0x201 0644", "write 3 hello", "close 3"], "a"),
    ("file-other-case", &["open a 0x201 0644", "write 3 hello", "close 3"], "A"),
    ("file-read-only", &["open a 0x201 0444", "write 3 hello", "close 3"], "a"),
    ("file-no-access", &["open a 0x201 0", "write 3 hello", "close 3"], "a"),
    ("directory", &["mkdir a 0755"], "a"),
    ("directory-full", &["mkdir a 0755", "mkdir a/b 0755"], "a"),
    ("directory-read-only", &["mkdir a 0755", "chmod a 0555"], "a"),
    ("link-to-file", &["open b 0x201 0644", "write 3 hello", "close 3", "symlink b a"], "a"),
    ("link-to-directory", &["mkdir b 0755", "symlink b a"], "a"),
    ("link-to-missing", &["symlink b a"], "a"),
    ("link-to-itself", &["symlink a a"], "a"),
    ("empty", &[], "''"),
    ("dot", &[], "."),
    ("dot-dot", &["mkdir a 0755", "chdir a"], ".."),
    ("in-directory-dot", &["mkdir a 0755"], "a/."),
    ("in-directory-dot-dot", &["mkdir a 0755"], "a/.."),
    ("missing-slash", &[], "a/"),
    ("file-slash", &["open a 0x201 0644", "close 3"], "a/"),
    ("directory-slash", &["mkdir a 0755"], "a/"),
    ("link-to-directory-slash", &["mkdir b 0755", "symlink b a"], "a/"),
    ("link-to-file-slash", &["open b 0x201 0644", "close 3", "symlink b a"], "a/"),
    ("link-to-missing-slash", &["symlink b a"], "a/"),
    ("in-missing", &[], "a/b"),
    ("in-file", &["open a 0x201 0644", "close 3"], "a/b"),
    ("in-directory", &["mkdir a 0755"], "a/b"),
    ("in-directory-read-only", &["mkdir a 0755", "chmod a 0555"], "a/b"),
    ("in-directory-no-search", &["mkdir a 0755", "open a/b 0x201 0644", "close 3", "chmod a 0600"], "a/b"),
    ("in-link-to-directory", &["mkdir b 0755", "symlink b a"], "a/b"),
    ("in-link-to-itself", &["symlink a a"], "a/b"),
];

/// What a case prints at its end, so that every change it made to the names shows.
const LOOK: &[&str] = &["lstat a", "lstat b", "lstat a/b", "lstat c", "stat ."];

/// A case file being written.
pub(crate) struct Out(pub(crate) String);

impl Out {
    pub(crate) fn new(suite: &str) -> Out {
        Out(format!("# kikizake-mac suite {suite} (mac/README.md). Made by `kikizake-mac gen {suite}`.\n"))
    }
    pub(crate) fn case<'a>(&mut self, name: &str, lines: impl IntoIterator<Item = &'a str>) {
        self.line(&format!("case {name}"));
        for l in lines {
            self.line(l);
        }
        self.line("end");
    }
    fn line(&mut self, l: &str) {
        self.0.push_str(l);
        self.0.push('\n');
    }
}

const O_CREAT: u32 = 0x200;
const O_TRUNC: u32 = 0x400;
const O_EXCL: u32 = 0x800;
const O_NONBLOCK: u32 = 4;
const O_APPEND: u32 = 8;
const O_NOFOLLOW: u32 = 0x100;
const O_DIRECTORY: u32 = 0x10_0000;
const O_SYMLINK: u32 = 0x20_0000;
const O_CLOEXEC: u32 = 0x100_0000;

fn open() -> String {
    let mut o = Out::new("open");
    let extras = [0, O_APPEND, O_NOFOLLOW, O_DIRECTORY, O_SYMLINK, O_NOFOLLOW | O_DIRECTORY, O_SYMLINK | O_DIRECTORY];
    for (what, make, name) in TARGETS {
        for bits in 0..8 {
            let made = [(1, O_CREAT), (2, O_EXCL), (4, O_TRUNC)].iter().filter(|b| bits & b.0 != 0).fold(0, |f, b| f | b.1);
            for extra in extras {
                for access in 0..4 {
                    let flags = access | made | extra;
                    let call = format!("open {name} {flags:#x} 0640");
                    let tail = ["fcntl 3 3 0", "write 3 xy", "lseek 3 0 1", "pread 3 8 0", "fstat 3"];
                    o.case(&format!("{what}-{flags:x}"), make.iter().copied().chain([call.as_str()]).chain(tail));
                }
            }
        }
    }
    o.0
}

fn names() -> String {
    let mut o = Out::new("names");
    // every call that takes one name
    let single = [
        "stat @", "lstat @", "unlink @", "rmdir @", "mkdir @ 0750", "readlink @ 8", "readlink @ 0", "chdir @",
        "chmod @ 0600", "chmod @ 07777", "access @ 0", "access @ 1", "access @ 2", "access @ 4", "access @ 6", "access @ 8",
        "truncate @ 0", "truncate @ 3", "truncate @ 9", "truncate @ -1", "symlink c @", "symlink '' @",
        "link @ c", "rename @ c", "rename @ @",
    ];
    for (what, make, name) in TARGETS {
        for (n, call) in single.iter().enumerate() {
            let call = call.replace('@', name);
            o.case(&format!("{what}-{n}"), make.iter().copied().chain([call.as_str()]).chain(LOOK.iter().copied()));
        }
    }
    // every pair of kinds, for the calls that take two names: the second made with a renamed to
    // c and b to d
    let swap = |l: &str| l.split(' ').map(|w| match w {
        "a" => "c".into(), "b" => "d".into(), "A" => "C".into(), "a/b" => "c/d".into(), "a/" => "c/".into(),
        "a/." => "c/.".into(), "a/.." => "c/..".into(), _ => w.to_owned(),
    }).collect::<Vec<String>>().join(" ");
    for (from, make, name) in TARGETS {
        for (to, make_to, name_to) in TARGETS {
            if *from == "dot-dot" || *to == "dot-dot" || *to == "file-other-case" {
                continue; // (it changes the current directory, or its name is not one reset removes)
            }
            for call in ["rename", "link"] {
                let made: Vec<String> = make_to.iter().map(|l| swap(l)).collect();
                let line = format!("{call} {name} {}", swap(name_to));
                let lines = make.iter().copied().chain(made.iter().map(String::as_str)).chain([line.as_str()]);
                o.case(&format!("{call}-{from}-{to}"), lines.chain(["lstat a", "lstat b", "lstat c", "lstat d", "lstat c/d"]));
            }
        }
    }
    // names related to each other
    let related: &[(&str, &[&str])] = &[
        ("rename-into-itself", &["mkdir a 0755", "rename a a/b"]),
        ("rename-into-below", &["mkdir a 0755", "mkdir a/b 0755", "rename a a/b/c"]),
        ("rename-onto-parent", &["mkdir a 0755", "mkdir a/b 0755", "rename a/b a"]),
        ("rename-hard-links", &["open a 0x201 0644", "link a b", "rename a b", "fstat 3"]),
        ("rename-case-only", &["open a 0x201 0644", "rename a A", "stat A", "stat a"]),
        ("rename-directory-case-only", &["mkdir a 0755", "rename a A", "stat A", "stat a"]),
        ("rename-open-file", &["open a 0x202 0644", "write 3 hello", "rename a b", "pread 3 9 0", "fstat 3"]),
        ("replace-open-file", &["open a 0x202 0644", "write 3 hello", "open b 0x202 0644", "rename a b", "fstat 4", "write 4 x", "fstat 4", "stat b"]),
        ("unlink-open-file", &["open a 0x202 0644", "write 3 hello", "unlink a", "fstat 3", "pread 3 9 0", "write 3 x", "fstat 3"]),
        ("rmdir-current", &["mkdir a 0755", "chdir a", "rmdir ../a", "stat .", "open b 0x201 0644", "mkdir b 0755", "stat ..", "chdir .."]),
        ("mkdir-modes", &["mkdir a 07777", "stat a", "mkdir b 0", "stat b", "umask 0", "mkdir c 0777", "stat c"]),
        ("open-modes", &["open a 0x201 07777", "stat a", "umask 077", "open b 0x201 0777", "stat b", "umask 022"]),
        ("umask-high-bits", &["umask 07777", "umask 0"]),
        ("moved-directory-links", &["mkdir a 0755", "mkdir b 0755", "mkdir a/c 0755", "stat a", "stat b", "rename a/c b/c", "stat a", "stat b", "stat a/c/..", "stat b/c/.."]),
        ("links-chain", &["open a 0x201 0644", "symlink a b", "symlink b c", "symlink c d", "stat d", "lstat d", "readlink d 9"]),
        ("links-count", &["open a 0x201 0644", "link a b", "link b c", "stat a", "unlink a", "stat b", "unlink b", "stat c", "unlink c", "fstat 3"]),
        ("link-symlink", &["symlink b a", "link a c", "lstat a", "lstat c", "readlink c 9"]),
        ("chmod-open", &["open a 0x202 0644", "chmod a 0", "write 3 x", "pread 3 1 0", "open a 0 0", "open a 1 0", "stat a"]),
        ("long-name", &["mkdir a 0755", "stat a////.//./", "stat ./././a", "stat a/../a/../a"]),
    ];
    for (what, lines) in related {
        o.case(what, lines.iter().copied().chain(LOOK.iter().copied()));
    }
    // (how many links a name may lead through)
    for count in 30..36 {
        let through = vec!["a"; count].join("/");
        o.case(&format!("links-{count}"), ["symlink . a", format!("stat {through}").as_str(), format!("lstat {through}").as_str(), format!("stat {through}/b").as_str()]);
    }
    let long = "x".repeat(250);
    o.case("name-255", [format!("mkdir {} 0755", long).as_str(), format!("rmdir {}", long).as_str()]);
    o.0
}

fn descriptors() -> String {
    let mut o = Out::new("descriptors");
    let kinds: &[(&str, &[&str])] = &[
        ("closed", &[]),
        ("read-only", &["open a 0x201 0644", "write 3 hello", "close 3", "open a 0 0"]),
        ("write-only", &["open a 0x201 0644", "write 3 hello"]),
        ("read-write", &["open a 0x202 0644", "write 3 hello"]),
        ("append", &["open a 0x20a 0644", "write 3 hello", "lseek 3 1 0"]),
        ("directory", &["mkdir a 0755", "open a 0 0"]),
        ("pipe-read", &["pipe", "fcntl 3 4 4", "write 4 hello"]),
        ("pipe-write", &["pipe", "dup2 4 5", "dup2 3 4", "dup2 5 3"]),
        ("pipe-ended", &["pipe", "write 4 hello", "close 4"]),
        ("pipe-empty", &["pipe", "fcntl 3 4 4"]),
        ("negative", &[]),
        ("large", &[]),
    ];
    let calls = [
        "read @ 0", "read @ 3", "read @ 64", "write @ ''", "write @ wxyz", "pread @ 3 0", "pread @ 3 4", "pread @ 3 9", "pread @ 3 -1",
        "pwrite @ xy 0", "pwrite @ xy 9", "pwrite @ xy -1", "lseek @ 0 0", "lseek @ 2 1", "lseek @ -2 1", "lseek @ -9 1",
        "lseek @ 0 2", "lseek @ 7 2", "lseek @ -1 0", "lseek @ 0 3", "lseek @ 0 4", "lseek @ 9 3", "lseek @ 9 4", "lseek @ 0 5", "lseek @ 0 -1",
        "lseek @ 0x7fffffffffffffff 0", "lseek @ 0x7fffffffffffffff 1", "ftruncate @ 0", "ftruncate @ 9", "ftruncate @ -1", "fstat @",
        "dup @", "dup2 @ @", "dup2 @ 9", "dup2 @ -1", "dup2 @ 0x7fffffff", "close @",
        "fcntl @ 0 0", "fcntl @ 0 7", "fcntl @ 0 -1", "fcntl @ 67 0", "fcntl @ 1 0", "fcntl @ 2 1", "fcntl @ 2 3", "fcntl @ 3 0",
        "fcntl @ 4 0", "fcntl @ 4 8", "fcntl @ 4 0xffff", "fcntl @ 999 0", "fcntl @ 4 3", "fcntl @ 4 0x4000ff", "fcntl @ 4 0xc0",
    ];
    for (what, make) in kinds {
        let fd = match *what { "negative" => "-1", "large" => "100000", _ => "3" };
        for (n, call) in calls.iter().enumerate() {
            let call = call.replace('@', fd);
            // (what the call left behind: the offset, the flags, the size)
            o.case(&format!("{what}-{n}"), make.iter().copied().chain([call.as_str()]).chain(
                ["lseek 3 0 1", "fcntl 3 1 0", "fcntl 3 3 0", "fstat 3", "fcntl 4 1 0", "fcntl 9 1 0"]));
        }
    }
    let shared: &[(&str, &[&str])] = &[
        ("lowest-number", &["open a 0x202 0644", "open b 0x202 0644", "open c 0x202 0644", "close 4", "dup 3", "close 3", "close 5", "pipe", "dup 4"]),
        ("dup-shares-offset", &["open a 0x202 0644", "write 3 abcdef", "dup 3", "lseek 4 1 0", "read 3 2", "read 4 2", "lseek 3 0 1"]),
        ("dup-shares-flags", &["open a 0x202 0644", "dup 3", "fcntl 4 4 8", "fcntl 3 3 0", "fcntl 4 2 1", "fcntl 3 1 0", "fcntl 4 1 0"]),
        ("two-opens-own-offsets", &["open a 0x202 0644", "write 3 abcdef", "open a 0 0", "read 4 2", "lseek 3 0 1", "lseek 4 0 1"]),
        ("dup-clears-cloexec", &["open a 0x1000202 0644", "fcntl 3 1 0", "dup 3", "fcntl 4 1 0", "fcntl 3 67 0", "fcntl 5 1 0", "dup2 3 6", "fcntl 6 1 0", "dup2 3 3", "fcntl 3 1 0"]),
        ("dup2-replaces", &["open a 0x202 0644", "write 3 abc", "open b 0x202 0644", "dup2 3 4", "fstat 4", "close 3", "fstat 4", "lseek 4 0 1"]),
        ("append-moves-offset", &["open a 0x202 0644", "write 3 abcdef", "fcntl 3 4 8", "lseek 3 1 0", "write 3 XY", "lseek 3 0 1", "pread 3 64 0"]),
        ("append-pwrite", &["open a 0x20a 0644", "write 3 abcdef", "pwrite 3 XY 1", "pread 3 64 0", "lseek 3 0 1"]),
        ("hole-reads-zero", &["open a 0x202 0644", "lseek 3 5 0", "write 3 x", "pread 3 64 0", "ftruncate 3 2", "ftruncate 3 8", "pread 3 64 0"]),
        ("truncate-keeps-offset", &["open a 0x202 0644", "write 3 abcdef", "ftruncate 3 2", "lseek 3 0 1", "write 3 z", "pread 3 64 0"]),
        ("pipe-order", &["pipe", "write 4 abc", "write 4 def", "read 3 2", "read 3 9", "close 4", "read 3 1"]),
        ("pipe-two-writers", &["pipe", "dup 4", "write 4 a", "close 4", "write 5 b", "fcntl 3 4 4", "read 3 9", "read 3 9", "close 5", "read 3 9"]),
        ("pipe-wrong-ends", &["pipe", "read 4 1", "write 3 x", "lseek 3 0 0", "pread 3 1 0", "pwrite 4 x 0", "ftruncate 4 0"]),
        ("pipe-stat", &["pipe", "fstat 3", "write 4 abc", "fstat 3", "fstat 4", "close 4", "fstat 3"]),
        ("open-nonblock", &["open a 0x206 0644", "fcntl 3 3 0", "fcntl 3 4 0", "fcntl 3 3 0"]),
    ];
    for (what, lines) in shared {
        o.case(what, lines.iter().copied());
    }
    // every descriptor taken (the executor may have 64): 62 and 63 are left free, then one, then none
    let taken = std::iter::once("open a 0x202 0644").chain(std::iter::repeat_n("dup 3", 58));
    let last = [
        "fcntl 3 0 62", "close 62", "fcntl 3 0 63", "fcntl 3 0 63", "fcntl 3 0 64", "dup2 3 63", "dup2 3 64", "dup2 3 62", "close 62",
        "pipe", "fstat 62", "dup 9", "pipe", "dup 3", "dup 64", "dup 100", "fcntl 3 0 0", "fcntl 3 0 64", "fcntl 3 67 0", "dup2 3 5",
        "open a 0 0", "open b 0 0", "open b 0x201 0644", "open b 3 0", "open b 0x100200 0", "open '' 0 0", "lstat b", "close 40", "open b 0x201 0644", "fstat 40",
    ];
    o.case("table-full", taken.chain(last));
    o.case("close-on-exec", ["open a 0x1000202 0644", "fcntl 3 2 2", "fcntl 3 1 0", "fcntl 3 2 3", "fcntl 3 1 0", "fcntl 3 2 0", "fcntl 3 1 0"]);
    o.0
}

/// Which rights a call asks of which node: every call that changes names, with each of the nodes
/// it names or leads through given fewer rights in turn.
fn rights() -> String {
    let mut o = Out::new("rights");
    let make = |kind: &str, at: &str| -> Vec<String> {
        match kind {
            "file" => vec![format!("open {at} 0x201 0644"), "close 3".into()],
            "link" => vec![format!("symlink nowhere {at}")],
            "directory" => vec![format!("mkdir {at} 0755")],
            "full" => vec![format!("mkdir {at} 0755"), format!("mkdir {at}/a 0755")],
            _ => Vec::new(),
        }
    };
    let look = ["chmod a 0755", "chmod b 0755", "lstat a", "lstat b", "lstat c", "lstat d", "lstat a/c", "lstat a/d", "lstat b/d"];
    let modes = ["0555", "0333", "0666", "0"];
    for kind in ["file", "link", "directory", "full"] {
        for from in ["c", "a/c"] {
            for to in ["d", "a/d", "b/d"] {
                for onto in ["missing", "file", "directory", "full"] {
                    let mut lines = vec!["mkdir a 0755".to_owned(), "mkdir b 0755".to_owned()];
                    lines.extend(make(kind, from));
                    lines.extend(make(onto, to));
                    let mut limits = vec![None];
                    for (node, there) in [("a", from != "c" || to == "a/d"), ("b", to == "b/d"), (from, kind != "link"), (to, onto != "missing")] {
                        if there {
                            limits.extend(modes.map(|m| Some(format!("chmod {node} {m}"))));
                        }
                    }
                    for (n, limit) in limits.into_iter().enumerate() {
                        for call in ["rename", "link"] {
                            let last = format!("{call} {from} {to}");
                            let all = lines.iter().chain(&limit).map(String::as_str).chain([last.as_str()]).chain(look);
                            o.case(&format!("{call}-{kind}-{from}-{onto}-{to}-{n}"), all);
                        }
                    }
                }
            }
        }
        for mode in ["0755"].into_iter().chain(modes) {
            for own in ["0755", "0"] {
                for (n, call) in ["unlink a/c", "rmdir a/c", "chmod a/c 0700", "truncate a/c 1", "readlink a/c 9", "lstat a/c", "mkdir a/d 0755", "symlink x a/d", "open a/d 0x201 0600", "open a/c 0x401 0", "open a/c 0 0", "access a/c 4", "chdir a/c", "chdir a", "rmdir a/c/.."].iter().enumerate() {
                    let mut lines = vec!["mkdir a 0755".to_owned()];
                    lines.extend(make(kind, "a/c"));
                    if kind != "link" {
                        lines.push(format!("chmod a/c {own}"));
                    }
                    lines.push(format!("chmod a {mode}"));
                    lines.push((*call).to_owned());
                    lines.push("umask 022".to_owned());
                    o.case(&format!("{kind}-{mode}-{own}-{n}"), lines.iter().map(String::as_str));
                }
            }
        }
    }
    // a directory moved below itself, near and far, without the right to
    for to in ["a/x", "a/b/x", "a/b/c/x"] {
        for limited in ["a", "a/b", "a/b/c"] {
            for mode in modes {
                let lines = ["mkdir a 0755".into(), "mkdir a/b 0755".into(), "mkdir a/b/c 0755".into(), format!("chmod {limited} {mode}"), format!("rename a {to}")];
                o.case(&format!("below-{to}-{limited}-{mode}"), lines.iter().map(String::as_str));
            }
        }
    }
    o.0
}

/// Random programs over a few names and descriptors.
fn programs() -> String {
    let mut o = Out::new("programs");
    let mut r = XorShift32::new(0x6d61_6331);
    let paths = ["a", "b", "c", "a/a", "a/b", "b/a", "b/c", "a/b/c", "A", "a/..", "b/.", "c/"];
    for n in 0..2000 {
        // (every other program keeps to what SibylFS specifies, so that it can be followed to
        // its end there: no names that differ in case only, no O_SYMLINK, no dup, no ftruncate)
        let plain = n % 2 == 0;
        let mut lines = Vec::new();
        for _ in 0..24 {
            let p = *r.pick(if plain { &paths[..8] } else { &paths });
            let q = *r.pick(if plain { &paths[..8] } else { &paths });
            let fd = r.range(3, 7);
            let line = match r.range(0, if plain { 19 } else { 24 }) {
                0..=2 => {
                    let mut flags = u32::try_from(r.range(0, 2)).unwrap_or(0);
                    for bit in [O_CREAT, O_CREAT, O_TRUNC, O_EXCL, O_APPEND, O_NOFOLLOW, O_NONBLOCK, O_CLOEXEC, O_DIRECTORY, O_SYMLINK] {
                        if plain && bit == O_SYMLINK {
                            continue;
                        }
                        if r.chance(if bit == O_CREAT { 2 } else { 6 }) {
                            flags |= bit;
                        }
                    }
                    format!("open {p} {flags:#x} {}", r.pick(&["0644", "0600", "0444", "0200"]))
                }
                3 | 4 => format!("mkdir {p} {}", r.pick(&["0755", "0755", "0500", "0300"])),
                5 | 6 => format!("rename {p} {q}"),
                7 => format!("link {p} {q}"),
                8 => format!("symlink {p} {q}"),
                9 => format!("unlink {p}"),
                10 => format!("rmdir {p}"),
                11 => format!("stat {p}"),
                12 => format!("lstat {p}"),
                13 => format!("readlink {p} 16"),
                14 => format!("chmod {p} {}", r.pick(&["0755", "0644", "0", "0500", "0300"])),
                15 | 16 => format!("write {fd} {}", r.pick(&["hello", "x", "abcdefghij"])),
                17 => format!("read {fd} {}", r.range(0, 12)),
                18 => format!("lseek {fd} {} {}", r.range(-4, 12), r.range(0, 2)),
                19 => format!("pwrite {fd} xyz {}", r.range(0, 12)),
                20 => format!("ftruncate {fd} {}", r.range(0, 12)),
                21 => format!("dup {fd}"),
                22 => format!("dup2 {fd} {}", r.range(3, 7)),
                23 => format!("close {fd}"),
                _ => format!("fstat {fd}"),
            };
            lines.push(line);
        }
        lines.extend(["stat .", "lstat a", "lstat b", "lstat c", "fstat 3"].map(str::to_owned));
        o.case(&format!("program-{n:04}"), lines.iter().map(String::as_str));
    }
    o.0
}
