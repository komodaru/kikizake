//! The suite `loads`: static x86-64 Mach-O files, right and wrong ones, that macOS is asked to
//! execute (README.md, "Loading"). Each file is a header, load commands and a program that
//! shows what the kernel mapped: which addresses can be read, with what in them, written, run.
use crate::generate::Out;

const TEXT: u64 = 0x1_0000_0000;
const DATA: u64 = TEXT + 0x2000;
const CODE: u64 = 0x1000;
const CODE_AT: u32 = 0x1000;

/// A step of the program in a file.
#[derive(Clone, Copy)]
enum Step {
    /// write(1, address, count)
    Show(u64, u32),
    /// store a byte
    Store(u64),
    /// call an address, where a `ret` is
    Call(u64),
}

/// A length as the files' words have it.
fn word(bytes: usize) -> u32 {
    u32::try_from(bytes).unwrap_or(u32::MAX)
}
fn index(word: u32) -> usize {
    usize::try_from(word).unwrap_or(usize::MAX)
}
/// Put bytes over those from `at` on; those past the end are left out.
fn put(b: &mut [u8], at: usize, bytes: &[u8]) {
    b.iter_mut().skip(at).zip(bytes).for_each(|(to, byte)| *to = *byte);
}
/// A command whose cmdsize tells `size`.
fn told(mut command: Vec<u8>, size: u32) -> Vec<u8> {
    put(&mut command, 4, &size.to_le_bytes());
    command
}
/// A command whose cmdsize is its size.
fn sized(command: Vec<u8>) -> Vec<u8> {
    let size = word(command.len());
    told(command, size)
}

/// Ends with exit(which of the writes failed, a bit each, the first the highest).
fn program(steps: &[Step]) -> Vec<u8> {
    let mut code = vec![0x45, 0x31, 0xE4]; // xor r12d, r12d
    for step in steps {
        match step {
            Step::Show(at, count) => {
                code.extend([0xBF, 1, 0, 0, 0, 0x48, 0xBE]); // mov edi, 1; mov rsi, at
                code.extend(at.to_le_bytes());
                code.push(0xBA); // mov edx, count
                code.extend(count.to_le_bytes());
                code.extend([0xB8, 4, 0, 0, 2, 0x0F, 0x05, 0x45, 0x11, 0xE4]); // mov eax, 4 of BSD; syscall; adc r12d, r12d
            }
            Step::Store(at) => {
                code.extend([0x48, 0xB8]); // mov rax, at; mov byte [rax], 1
                code.extend(at.to_le_bytes());
                code.extend([0xC6, 0x00, 0x01]);
            }
            Step::Call(at) => {
                code.extend([0x48, 0xB8]); // mov rax, at; call rax
                code.extend(at.to_le_bytes());
                code.extend([0xFF, 0xD0]);
            }
        }
    }
    code.extend([0x44, 0x89, 0xE7, 0xB8, 1, 0, 0, 2, 0x0F, 0x05]); // mov edi, r12d; exit
    code
}

/// LC_SEGMENT_64, its fields as the file has them.
#[derive(Clone)]
struct Segment {
    name: &'static str,
    vm: (u64, u64),
    file: (u64, u64),
    max: u32,
    init: u32,
    sections: u32,
    flags: u32,
}

impl Segment {
    fn bytes(&self) -> Vec<u8> {
        let mut b = Vec::new();
        for word in [0x19, 72] {
            b.extend(u32::to_le_bytes(word));
        }
        let mut name = [0; 16];
        put(&mut name, 0, self.name.as_bytes());
        b.extend(name);
        for long in [self.vm.0, self.vm.1, self.file.0, self.file.1] {
            b.extend(long.to_le_bytes());
        }
        for word in [self.max, self.init, self.sections, self.flags] {
            b.extend(word.to_le_bytes());
        }
        b
    }
}

/// LC_UNIXTHREAD with one state of `count` words in it.
fn thread(flavor: u32, count: u32, rip: u64, rsp: u64) -> Vec<u8> {
    let mut b = Vec::new();
    for word in [5, 0, flavor, count] {
        b.extend(u32::to_le_bytes(word));
    }
    // rax rbx rcx rdx rdi rsi rbp rsp r8..r15 rip rflags cs fs gs
    let words = |n| { let [a, b, c, d, e, f, g, h] = match n { 7 => rsp, 16 => rip, _ => 0 }.to_le_bytes(); [[a, b, c, d], [e, f, g, h]] };
    b.extend((0..count.div_ceil(2)).flat_map(words).take(index(count)).flatten());
    sized(b)
}
fn command(id: u32, words: &[u32]) -> Vec<u8> {
    sized([id, 0].iter().chain(words).flat_map(|w| w.to_le_bytes()).collect())
}

/// A thin file.
#[derive(Clone)]
struct File {
    /// magic, cputype, cpusubtype, filetype, flags
    head: [u32; 5],
    commands: Vec<Vec<u8>>,
    /// ncmds and sizeofcmds, when they are not those of the commands
    counts: (Option<u32>, Option<u32>),
    steps: Vec<Step>,
    size: usize,
}

fn text() -> Segment {
    Segment { name: "__TEXT", vm: (TEXT, 0x2000), file: (0, 0x2000), max: 5, init: 5, sections: 0, flags: 0 }
}
fn data() -> Segment {
    Segment { name: "__DATA", vm: (DATA, 0x3000), file: (0x2000, 0x10), max: 3, init: 3, sections: 0, flags: 0 }
}
fn zero() -> Segment {
    Segment { name: "__PAGEZERO", vm: (0, TEXT), file: (0, 0), max: 0, init: 0, sections: 0, flags: 0 }
}
fn start() -> Vec<u8> {
    thread(4, 42, TEXT + CODE, 0)
}

impl File {
    fn new(commands: Vec<Vec<u8>>) -> File {
        let steps = vec![Step::Show(TEXT, 4), Step::Show(DATA, 0x20), Step::Show(DATA + 0x2FF8, 8)];
        File { head: [0xFEED_FACF, 0x0100_0007, 3, 2, 1], commands, counts: (None, None), steps, size: 0x3020 }
    }
    fn plain() -> File {
        File::with(&[zero(), text(), data()])
    }
    fn with(segments: &[Segment]) -> File {
        File::new(segments.iter().map(Segment::bytes).chain([start()]).collect())
    }
    fn extra(command: Vec<u8>) -> File {
        let mut f = File::plain();
        f.commands.push(command);
        f
    }
    fn head(at: usize, value: u32) -> File {
        let mut f = File::plain();
        f.head.iter_mut().skip(at).take(1).for_each(|field| *field = value);
        f
    }
    fn steps(mut self, steps: &[Step]) -> File {
        self.steps = steps.to_vec();
        self
    }
    fn size(mut self, size: usize) -> File {
        self.size = size;
        self
    }
    fn counts(mut self, commands: Option<u32>, bytes: Option<u32>) -> File {
        self.counts = (commands, bytes);
        self
    }

    fn bytes(&self) -> Vec<u8> {
        let commands = self.commands.concat();
        let [magic, cpu, subtype, kind, flags] = self.head;
        let mut b = Vec::new();
        let (count, size) = (self.counts.0.unwrap_or(word(self.commands.len())), self.counts.1.unwrap_or(word(commands.len())));
        for word in [magic, cpu, subtype, kind, count, size, flags, 0] {
            b.extend(word.to_le_bytes());
        }
        b.extend(commands);
        b.resize(0x4000, 0);
        put(&mut b, index(CODE_AT), &program(&self.steps));
        for (at, first) in [(0x2000, 0xD0_u8), (0x3000, 0xE0)] {
            let row: Vec<u8> = (0..16).map(|n| first | n).collect();
            put(&mut b, at, &row.repeat(2));
        }
        // (what is called: ret)
        put(&mut b, 0x2008, &[0xC3]);
        put(&mut b, 0x1FF0, &[0xC3]);
        b.truncate(self.size);
        b
    }
}

/// A fat file of slices: (cputype, cpusubtype, where, the size told, the slice).
fn fat(magic: u32, count: Option<u32>, slices: &[(u32, u32, u32, Option<u32>, &File)]) -> Vec<u8> {
    let mut b = Vec::new();
    for word in [magic, count.unwrap_or(word(slices.len()))] {
        b.extend(word.to_be_bytes());
    }
    for (cpu, subtype, at, size, file) in slices {
        for field in [*cpu, *subtype, *at, size.unwrap_or(word(file.size)), 12] {
            b.extend(field.to_be_bytes());
        }
    }
    for (_, _, at, _, file) in slices {
        let (at, bytes) = (index(*at), file.bytes());
        b.resize(b.len().max(at.saturating_add(bytes.len())), 0);
        put(&mut b, at, &bytes);
    }
    b
}

/// The files by name.
pub fn files() -> Vec<(String, Vec<u8>)> {
    use Step::{Call, Show, Store};
    let mut all: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add = |name: &str, file: File| all.push((name.to_owned(), file.bytes()));
    add("plain", File::plain());
    // the header
    for (name, magic) in [("32-bit", 0xFEED_FACE), ("swapped", 0xCFFA_EDFE), ("swapped-32", 0xCEFA_EDFE), ("other", 0x1234_5678)] {
        add(&format!("magic-{name}"), File::head(0, magic));
    }
    for (name, cpu) in [("i386", 7), ("arm64", 0x0100_000C), ("arm64-32", 0x0200_000C), ("ppc64", 0x0100_0012), ("none", 0)] {
        add(&format!("cpu-{name}"), File::head(1, cpu));
    }
    for subtype in [0, 4, 8, 0x8000_0003, 0x8000_0008, 0x0100_0003] {
        add(&format!("subtype-{subtype:x}"), File::head(2, subtype));
    }
    for kind in [0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] {
        add(&format!("kind-{kind}"), File::head(3, kind));
    }
    for flags in [0, 4, 5, 0x20_0001, 0x2_0001, 0x100_0001, 0xFFDF_FFFB] {
        add(&format!("flags-{flags:x}"), File::head(4, flags));
    }
    // the table of commands
    add("commands-none", File::new(vec![]));
    for (name, count) in [("fewer", 3), ("fewest", 0), ("more", 5), ("most", u32::MAX)] {
        add(&format!("commands-{name}"), File::plain().counts(Some(count), None));
    }
    // (the commands up to the file's last byte, and one more)
    for size in [0x2FE0, 0x2FE1] {
        add(&format!("commands-to-{size:x}"), File::plain().counts(None, Some(size)).size(0x3000));
    }
    for size in [0, 7, 8, 399, 401, 407, 408, 0x1000, 0x2FFF, 0x3000, 0x3001, 0x10_0000, 0x7FFF_FFFF, 0xFFFF_F000, u32::MAX] {
        add(&format!("commands-size-{size:x}"), File::plain().counts(None, Some(size)));
    }
    for size in [0, 4, 7, 8, 9, 12, 16, 0x1000, u32::MAX] {
        add(&format!("command-size-{size:x}"), File::extra(told(command(0x7777, &[0; 4]), size)));
    }
    add("command-unknown", File::extra(command(0x7777, &[0; 4])));
    add("command-unknown-required", File::extra(command(0x8000_7777, &[0; 4])));
    // the segments
    let mut segments = |name: &str, list: &[Segment]| add(&format!("segments-{name}"), File::with(list));
    segments("no-page-zero", &[text(), data()]);
    segments("reversed", &[data(), text(), zero()]);
    segments("page-zero-last", &[text(), data(), zero()]);
    segments("no-text", &[zero(), data()]);
    segments("text-alone", &[zero(), text()]);
    segments("text-twice", &[zero(), text(), text(), data()]);
    segments("header-twice", &[zero(), text(), Segment { vm: (DATA + 0x1_0000, 0x1000), file: (0, 0x1000), ..text() }, data()]);
    segments("header-empty", &[zero(), text(), Segment { vm: (DATA + 0x1_0000, 0x1000), file: (0, 0), ..data() }, data()]);
    segments("no-header", &[zero(), Segment { vm: (TEXT + 0x1000, 0x1000), file: (0x1000, 0x1000), ..text() }, data()]);
    segments("header-apart", &[zero(), Segment { vm: (TEXT, 0x1000), file: (0, 0x1000), ..text() }, Segment { vm: (TEXT + 0x1000, 0x1000), file: (0x1000, 0x1000), ..text() }, data()]);
    for (name, size) in [("small", 0x1000), ("uneven", 0x1234), ("larger", TEXT + 0x1000), ("huge", u64::MAX), ("wraps", u64::MAX - 0xFFF), ("none", 0)] {
        segments(&format!("page-zero-{name}"), &[Segment { vm: (0, size), ..zero() }, text(), data()]);
    }
    segments("page-zero-readable", &[Segment { init: 1, max: 1, ..zero() }, text(), data()]);
    segments("page-zero-maximum", &[Segment { max: 7, ..zero() }, text(), data()]);
    segments("page-zero-small-readable", &[Segment { vm: (0, 0x1000), init: 1, max: 1, ..zero() }, text(), data()]);
    segments("page-zero-twice", &[zero(), Segment { vm: (0, 0x1000), ..zero() }, text(), data()]);
    for (what, base) in [("text", text()), ("data", data())] {
        let (vm, file) = (base.vm, base.file);
        for (name, changed) in [
            ("address-uneven", Segment { vm: (vm.0.wrapping_add(0x10), vm.1), ..base.clone() }),
            ("address-uneven-below", Segment { vm: (vm.0.wrapping_sub(0x10), vm.1), ..base.clone() }),
            ("address-high", Segment { vm: (0x7FFF_FFFF_F000, 0x1000), ..base.clone() }),
            ("address-top", Segment { vm: (0x7FFF_FFE0_0000, 0x1000), ..base.clone() }),
            ("address-beyond", Segment { vm: (0x8000_0000_0000, 0x1000), ..base.clone() }),
            ("address-kernel", Segment { vm: (0xFFFF_FF80_0000_0000, 0x1000), ..base.clone() }),
            ("address-last", Segment { vm: (u64::MAX - 0xFFF, 0x1000), ..base.clone() }),
            ("size-uneven", Segment { vm: (vm.0, vm.1.wrapping_sub(0x7F0)), ..base.clone() }),
            ("size-page", Segment { vm: (vm.0, 0x1000), ..base.clone() }),
            ("size-byte", Segment { vm: (vm.0, 1), ..base.clone() }),
            ("size-none", Segment { vm: (vm.0, 0), ..base.clone() }),
            ("size-huge", Segment { vm: (vm.0, u64::MAX), ..base.clone() }),
            ("size-large", Segment { vm: (vm.0, 0x4000_0000), ..base.clone() }),
            ("file-uneven", Segment { file: (file.0.wrapping_add(0x10), file.1), ..base.clone() }),
            ("file-end", Segment { file: (file.0, 0x3020_u64.wrapping_sub(file.0)), ..base.clone() }),
            ("file-past-end", Segment { file: (file.0, 0x3021_u64.wrapping_sub(file.0)), ..base.clone() }),
            ("file-beyond", Segment { file: (0x10_0000, 0x1000), ..base.clone() }),
            ("file-beyond-empty", Segment { file: (0x10_0000, 0), ..base.clone() }),
            ("file-wraps", Segment { file: (0x3000, u64::MAX - 0x2FFF), ..base.clone() }),
            ("file-wraps-below", Segment { file: (0x3000, u64::MAX - 0x1FFF), ..base.clone() }),
            ("file-none", Segment { file: (file.0, 0), ..base.clone() }),
            ("sections-told", Segment { sections: 1, ..base.clone() }),
            ("sections-many", Segment { sections: u32::MAX, ..base.clone() }),
            ("read-only-flag", Segment { flags: 0x10, ..base.clone() }),
            ("no-reloc-flag", Segment { flags: 7, ..base.clone() }),
            ("name-other", Segment { name: "__OTHER", ..base.clone() }),
        ] {
            let list = if what == "text" { [zero(), changed, data()] } else { [zero(), text(), changed] };
            segments(&format!("{what}-{name}"), &list);
        }
    }
    segments("page-zero-byte", &[Segment { vm: (0, 1), ..zero() }, text(), data()]);
    for (name, at) in [("limit", 0x7FFF_FFDF_F000), ("shared-region", 0x7FF8_0000_0000)] {
        segments(&format!("data-at-{name}"), &[zero(), text(), data(), Segment { name: "__FAR", vm: (at, 0x1000), ..data() }]);
    }
    segments("read-only-flag-twice", &[zero(), Segment { flags: 0x10, ..text() }, Segment { flags: 0x10, ..data() }]);
    segments("data-inside-text", &[zero(), text(), Segment { vm: (TEXT + 0x1000, 0x1000), ..data() }]);
    segments("text-over-data", &[zero(), data(), Segment { vm: (TEXT, 0x3000), ..text() }]);
    for (name, sections, size) in [("one", 1, 72 + 80), ("one-less", 1, 72 + 79), ("two", 2, 72 + 80), ("one-more", 1, 72 + 81)] {
        let mut c = Segment { sections, ..data() }.bytes();
        c.resize(size, 0);
        add(&format!("sections-{name}"), File::new(vec![zero().bytes(), text().bytes(), sized(c), start()]));
    }
    let mut segments = |name: &str, list: &[Segment]| add(&format!("segments-{name}"), File::with(list));
    segments("page-zero-to-the-end", &[Segment { vm: (0, 0x7FFF_FFE0_0000), ..zero() }]);
    segments("page-zero-same", &[zero(), zero(), text(), data()]);
    segments("data-far", &[zero(), text(), data(), Segment { name: "__FAR", vm: (0x6000_0000_0000, 0x1000), ..data() }]);
    // what the pages allow
    let own = [Show(DATA, 1), Store(DATA), Call(DATA + 8)];
    for init in 0..8 {
        let mut limits = vec![0, init, 7];
        limits.dedup();
        for max in limits {
            for (n, step) in own.iter().enumerate() {
                add(&format!("data-allows-{init}-{max}-{n}"), File::with(&[zero(), text(), Segment { init, max, ..data() }]).steps(&[*step]));
            }
        }
        for (n, step) in [Show(TEXT, 4), Store(TEXT + 0x1FF1), Call(TEXT + 0x1FF0)].iter().enumerate() {
            add(&format!("text-allows-{init}-{n}"), File::with(&[zero(), Segment { init, max: 7, ..text() }, data()]).steps(&[*step]));
        }
    }
    for max in [0, 1, 4, 5, 0xFFFF_FFF7] {
        add(&format!("text-at-most-{max:x}"), File::with(&[zero(), Segment { max, ..text() }, data()]));
    }
    add("data-allows-more-bits", File::with(&[zero(), text(), Segment { init: 0xFFFF_FFF3, max: 0xFFFF_FFF3, ..data() }]).steps(&own[..2]));
    // (and the pages after the file's)
    for init in 0..8 {
        let mut limits = vec![init, 7];
        limits.dedup();
        for max in limits {
            for (n, step) in [Show(DATA + 0x1000, 1), Store(DATA + 0x1000)].iter().enumerate() {
                add(&format!("zeros-allow-{init}-{max}-{n}"), File::with(&[zero(), text(), Segment { init, max, ..data() }]).steps(&[*step]));
            }
        }
    }
    for (init, max) in [(3, 1), (3, 2), (5, 1), (5, 4), (7, 3), (7, 5)] {
        for (n, step) in own.iter().enumerate() {
            add(&format!("data-allows-{init}-of-{max}-{n}"), File::with(&[zero(), text(), Segment { init, max, ..data() }]).steps(&[*step]));
        }
    }
    for bit in [3, 4, 5, 6, 7, 8, 16, 31] {
        let bits = 3 | 1 << bit;
        for (name, init, max) in [("now", bits, 7), ("most", 3, bits | 7), ("both", bits, bits | 7)] {
            let more = Segment { init, max, ..data() };
            add(&format!("data-bit-{bit}-{name}"), File::with(&[zero(), text(), more.clone()]).steps(&own[..2]));
            // (with nothing after the file's pages)
            add(&format!("data-bit-{bit}-{name}-whole"), File::with(&[zero(), text(), Segment { vm: (DATA, 0x1000), ..more }]).steps(&own[..2]));
        }
    }
    for (name, vm) in [("page", 0x1000), ("byte", 1), ("one-less", 0x101F)] {
        add(&format!("data-file-over-{name}"), File::with(&[zero(), text(), Segment { vm: (DATA, vm), file: (0x2000, 0x1020), ..data() }]).steps(&[Show(DATA, 4), Show(DATA + 0x1000, 0x28), Show(DATA + 0x2000, 1)]));
    }
    for (name, step) in [("below", Show(TEXT - 1, 1)), ("after", Show(DATA + 0x3000, 1)), ("zero", Show(0, 1)), ("across", Show(DATA + 0x2FFC, 8)), ("store-after", Store(DATA + 0x3000)), ("store-zero", Store(0)), ("store-last", Store(DATA + 0x2FFF)), ("call-zero", Call(0)), ("store-high", Store(0x8000_0000_0000))] {
        add(&format!("reach-{name}"), File::plain().steps(&[step]));
    }
    // the end of the file inside a page
    for size in [0, 4, 27, 28, 31, 32, 400, 0x1000, 0x1050, 0x1FFF, 0x2000, 0x200F, 0x2010, 0x2018] {
        add(&format!("file-size-{size:x}"), File::plain().size(size));
    }
    for (name, count, size) in [("bss-page", 0x1000, 0x3000), ("whole", 0x1020, 0x3020), ("page-and-byte", 0x1001, 0x3001)] {
        add(&format!("data-file-{name}"), File::with(&[zero(), text(), Segment { file: (0x2000, count), ..data() }]).size(size).steps(&[Show(DATA + 0xFF0, 0x40), Show(DATA + 0x1FF0, 0x20)]));
    }
    // where it starts
    let mut threads = |name: &str, list: &[Vec<u8>]| {
        add(&format!("start-{name}"), File::new([zero(), text(), data()].iter().map(Segment::bytes).chain(list.iter().cloned()).collect()));
    };
    threads("none", &[]);
    threads("twice", &[start(), start()]);
    for (name, rip) in [("zero", 0), ("header", TEXT), ("last", TEXT + 0x1FFF), ("after-text", DATA), ("after-all", DATA + 0x3000), ("page-zero", 0x1000), ("high", 0x8000_0000_0000)] {
        threads(&format!("at-{name}"), &[thread(4, 42, rip, 0)]);
    }
    for (flavor, count) in [(1, 16), (4, 40), (4, 44), (4, 0), (5, 34), (6, 42), (7, 44), (44, 46), (99, 42)] {
        threads(&format!("state-{flavor}-{count}"), &[thread(flavor, count, TEXT + CODE, 0)]);
    }
    let mut both = thread(4, 42, TEXT + CODE, 0);
    both.extend(thread(3, 4, 0, 0).iter().skip(8));
    threads("two-states", &[sized(both.clone())]);
    both.truncate(both.len().saturating_sub(4));
    threads("state-cut", &[sized(both)]);
    for (name, first, second) in [("last-good", (TEXT, 0), (TEXT + CODE, 0)), ("last-bad", (TEXT + CODE, 0), (DATA, 0)), ("last-zero", (TEXT + CODE, 0), (0, 0)), ("stack-first", (TEXT + CODE, 0x7000_0000), (TEXT + CODE, 0)), ("stack-last", (TEXT + CODE, 0), (TEXT + CODE, 0x7000_0000))] {
        let mut c = thread(4, 42, first.0, first.1);
        c.extend(thread(4, 42, second.0, second.1).iter().skip(8));
        threads(&format!("states-{name}"), &[sized(c)]);
    }
    threads("state-none", &[command(5, &[])]);
    threads("state-half", &[command(5, &[4])]);
    for (name, rsp) in [("data", DATA + 0x2000), ("uneven", DATA + 0x2003), ("nowhere", 0x7000_0000), ("beyond", 0x8000_0000_0000)] {
        threads(&format!("stack-{name}"), &[thread(4, 42, TEXT + CODE, rsp)]);
    }
    threads("main", &[command(0x8000_0028, &[CODE_AT, 0, 0, 0])]);
    threads("main-and-thread", &[command(0x8000_0028, &[CODE_AT, 0, 0, 0]), start()]);
    threads("thread-and-main", &[start(), command(0x8000_0028, &[CODE_AT, 0, 0, 0])]);
    add("start-first", File::new(vec![start(), zero().bytes(), text().bytes(), data().bytes()]));
    // other commands the kernel reads
    let mut extra = |name: &str, c: Vec<u8>| add(&format!("with-{name}"), File::extra(c));
    extra("uuid", command(0x1B, &[1, 2, 3, 4]));
    extra("uuid-short", command(0x1B, &[1, 2, 3]));
    extra("uuid-long", command(0x1B, &[1, 2, 3, 4, 5, 6]));
    extra("minimum-version", command(0x24, &[0x000A_0F00, 0x000B_0000]));
    extra("minimum-version-short", command(0x24, &[0x000A_0F00]));
    extra("build-version", command(0x32, &[1, 0x000D_0000, 0x000D_0000, 0]));
    extra("build-version-short", command(0x32, &[1, 0x000D_0000]));
    extra("build-version-future", command(0x32, &[1, 0x0063_0000, 0x0063_0000, 0]));
    extra("build-version-ios", command(0x32, &[2, 0x000D_0000, 0x000D_0000, 0]));
    extra("linker", command(0xE, &[12, 0x7273_752F, 0x62696C2F, 0x6C79642F, 0x64]));
    extra("linker-outside", command(0xE, &[40, 0, 0]));
    extra("signature-empty", command(0x1D, &[0x3000, 0]));
    extra("signature-wrong", command(0x1D, &[0x3000, 0x20]));
    extra("signature-outside", command(0x1D, &[0x4000, 0x20]));
    extra("signature-short", command(0x1D, &[0x3000]));
    extra("encryption-none", command(0x2C, &[0x1000, 0x1000, 0, 0]));
    extra("encryption-32", command(0x21, &[0x1000, 0x1000, 0]));
    extra("encryption-short", command(0x2C, &[0x1000, 0x1000]));
    extra("encryption-kind", command(0x2C, &[0x1000, 0x1000, 1, 0]));
    extra("encryption-nothing", command(0x2C, &[0x1000, 0, 1, 0]));
    for platform in [0, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 99, u32::MAX] {
        extra(&format!("platform-{platform}"), command(0x32, &[platform, 0x000D_0000, 0x000D_0000, 0]));
    }
    for id in [0x25, 0x2F, 0x30] {
        extra(&format!("minimum-version-{id:x}"), command(id, &[0x000A_0F00, 0x000B_0000]));
    }
    extra("linker-none", command(0xE, &[12, 0x776F_6E2F, 0x65726568, 0]));
    extra("linker-open", command(0xE, &[12, 0x7273_752F]));
    extra("linker-short", command(0xE, &[]));
    extra("segment-32", command(1, &[0; 12]));
    extra("segment-short", command(0x19, &[0; 14]));
    let mut f = File::plain();
    f.commands.push(command(0x24, &[0x000A_0F00, 0x000B_0000]));
    f.commands.push(command(0x32, &[1, 0x000D_0000, 0x000D_0000, 0]));
    add("with-both-versions", f);
    let linker = command(0xE, &[12, 0x7273_752F, 0x62696C2F, 0x6C79642F, 0x64]);
    let mut f = File::plain();
    f.commands.extend([linker.clone(), linker.clone()]);
    add("with-linker-twice", f);
    for flags in [4, 0x85] {
        let mut f = File::extra(linker.clone());
        f.head[4] = flags;
        add(&format!("with-linker-flags-{flags:x}"), f);
    }
    // fat files
    let (plain, arm) = (File::plain(), File::head(1, 0x0100_000C));
    let other = File::plain().steps(&[Show(TEXT, 8)]);
    let mut high = other.clone();
    high.head[2] = 8;
    const X: u32 = 0x0100_0007;
    const FAT: u32 = 0xCAFE_BABE;
    let last = word(plain.size).saturating_add(0x4000);
    for (name, bytes) in [
        ("one", fat(FAT, None, &[(X, 3, 0x4000, None, &plain)])),
        ("arm-first", fat(FAT, None, &[(0x0100_000C, 0, 0x4000, None, &arm), (X, 3, 0x8000, None, &plain)])),
        ("arm-only", fat(FAT, None, &[(0x0100_000C, 0, 0x4000, None, &arm)])),
        ("high-first", fat(FAT, None, &[(X, 8, 0x4000, None, &high), (X, 3, 0x8000, None, &plain)])),
        ("high-last", fat(FAT, None, &[(X, 3, 0x4000, None, &plain), (X, 8, 0x8000, None, &high)])),
        ("twice", fat(FAT, None, &[(X, 3, 0x4000, None, &plain), (X, 3, 0x8000, None, &other)])),
        ("overlap", fat(FAT, None, &[(X, 3, 0x4000, None, &plain), (0x0100_000C, 0, 0x5000, None, &arm)])),
        ("over-table", fat(FAT, None, &[(X, 3, 0x1000, None, &plain), (0x0100_000C, 0, 0x10, Some(0x10), &File::plain().size(0))])),
        ("none", fat(FAT, Some(0), &[(X, 3, 0x4000, None, &plain)])),
        ("many", fat(FAT, Some(1000), &[(X, 3, 0x4000, None, &plain)])),
        ("uneven", fat(FAT, None, &[(X, 3, 0x4010, None, &plain)])),
        ("half-page", fat(FAT, None, &[(X, 3, 0x4800, None, &plain)])),
        ("one-page", fat(FAT, None, &[(X, 3, 0x1000, None, &plain)])),
        ("too-long", fat(FAT, None, &[(X, 3, 0x4000, Some(0x3021), &plain)])),
        ("too-short", fat(FAT, None, &[(X, 3, 0x4000, Some(0x2000), &plain)])),
        ("exact", fat(FAT, None, &[(X, 3, 0x4000, Some(0x2010), &plain)])),
        ("wraps", fat(FAT, None, &[(X, 3, 0x4000, Some(u32::MAX), &plain)])),
        ("other-inside", fat(FAT, None, &[(X, 3, 0x4000, None, &arm)])),
        ("other-subtype", fat(FAT, None, &[(X, 3, 0x4000, None, &high)])),
        ("wide", fat(0xCAFE_BABF, None, &[(X, 3, 0x4000, None, &plain)])),
        ("swapped", fat(0xBEBA_FECA, None, &[(X, 3, 0x4000, None, &plain)])),
        ("beyond", fat(FAT, None, &[(X, 3, last, Some(0x3020), &File::plain().size(0))])),
    ] {
        all.push((format!("fat-{name}"), bytes));
    }
    // the table's bounds: rows of no bytes, each of another subtype
    let empty = File::plain().size(0);
    for (name, rows, at) in [("full", 204, 0x2000), ("over", 205, 0x2000), ("touches", 3, 68), ("reaches", 3, 67), ("in-first", 3, 8)] {
        let mut slices: Vec<_> = (1..rows).map(|n| (0x0100_000C, n, at, Some(0), &empty)).collect();
        slices.push((X, 3, 0x4000, None, &plain));
        all.push((format!("fat-rows-{name}"), fat(FAT, None, &slices)));
    }
    // two that run as well: the subtype's high byte is no part of the grade
    let mut told = other.clone();
    told.head[2] = 0x8000_0003;
    all.push(("fat-equals".into(), fat(FAT, None, &[(X, 3, 0x4000, None, &plain), (X, 0x8000_0003, 0x8000, None, &told)])));
    all.push(("fat-equals-other".into(), fat(FAT, None, &[(X, 0x8000_0003, 0x4000, None, &told), (X, 3, 0x8000, None, &plain)])));
    let whole = File::plain().size(0x4000);
    for (name, first, second) in [("touch", 0x4000, 0x8000), ("touch-back", 0x8000, 0x4000), ("overlap-end", 0x4000, 0x7FFF), ("overlap-back", 0x7FFF, 0x4000), ("same", 0x4000, 0x4000)] {
        all.push((format!("fat-slices-{name}"), fat(FAT, None, &[(0x0100_000C, 0, first, None, &whole), (X, 3, second, None, &whole)])));
    }
    all.push(("fat-in-fat".into(), {
        let inner = fat(FAT, None, &[(X, 3, 0x4000, None, &plain)]);
        let mut outer = fat(FAT, None, &[(X, 3, 0x4000, Some(word(inner.len())), &File::plain().size(0))]);
        outer.resize(0x4000, 0);
        outer.extend(inner);
        outer
    }));
    all
}

/// The case file: a file is its size and the bytes that are not 0, in runs.
pub fn loads() -> String {
    described("loads", files())
}

/// The case file of a suite whose cases are files to execute.
pub(crate) fn described(suite: &str, files: Vec<(String, Vec<u8>)>) -> String {
    let mut o = Out::new(suite);
    for (name, bytes) in files {
        let mut lines = vec![format!("file {}", bytes.len())];
        let (mut at, mut rest) = (0_usize, bytes.as_slice());
        while let Some(skip) = rest.iter().position(|&b| b != 0) {
            let run = rest.get(skip..).unwrap_or_default();
            // (a run goes on over up to three 0 bytes, and is a line of 64 at most)
            let mut size = 0_usize;
            for (through, _) in (1_usize..).zip(run).take(64).filter(|(_, b)| **b != 0) {
                if through.saturating_sub(size) > 4 {
                    break;
                }
                size = through;
            }
            let (shown, left) = run.split_at_checked(size).unwrap_or((run, &[]));
            let hex: String = shown.iter().map(|b| format!("{b:02x}")).collect();
            at = at.saturating_add(skip);
            lines.push(format!("at {at} {hex}"));
            at = at.saturating_add(size);
            rest = left;
        }
        lines.push("run".into());
        o.case(&name, lines.iter().map(String::as_str));
    }
    o.0
}
