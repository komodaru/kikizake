//! The executable specification of execve on a Mach-O file (README.md, "Loading"): which file
//! macOS refuses and how, what it puts in memory for the others, and what a program of the
//! suite `loads` then finds there.
//!
//! Written from xnu's bsd/kern/{kern_exec,mach_fat,mach_loader}.c and osfmk/vm/vm_map.c for an
//! x86-64 Mac, and decided by the recorded answers of macOS.

const PAGE: u64 = 0x1000;
/// The end of the addresses of a process (VM_MAX_USER_PAGE_ADDRESS).
const END: u64 = 0x7FFF_FFE0_0000;
const READ: u32 = 1;
const WRITE: u32 = 2;
const EXECUTE: u32 = 4;
const ALL: u32 = READ | WRITE | EXECUTE;
/// VM_PROT_IS_MASK, the one other bit that a mapping of zeros may be asked for with
const IS_MASK: u32 = 0x40;

const X86_64: u32 = 0x0100_0007;
const EXECUTABLE: u32 = 2;
/// MH_DYLDLINK, MH_PIE
const NEEDS_LINKER: u32 = 4;
const ANYWHERE: u32 = 0x20_0000;

/// Why the execve starts nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// ENOEXEC: no kind of file that the kernel starts
    NotExecutable,
    /// EBADARCH: a program of another processor
    OtherProcessor,
    /// EBADMACHO: a fat file whose table is wrong
    BadTable,
    /// The old program is gone when the kernel finds the fault, and the process gets SIGKILL
    Killed,
}
use Refusal::{BadTable, Killed, NotExecutable, OtherProcessor};

/// Pages with one origin and one set of rights.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range {
    pub start: u64,
    pub end: u64,
    /// READ | WRITE | EXECUTE, as they work: a page is written or executed only if it is also
    /// read, and has no right that its maximum lacks
    pub rights: u32,
    /// where in the file its bytes are; None: zeros
    pub file: Option<u64>,
}

/// The memory and the start of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// no address below it is ever mapped
    pub lowest: u64,
    pub ranges: Vec<Range>,
    pub entry: u64,
    /// the stack pointer that the file asks for
    pub stack: Option<u64>,
}

fn little(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}
fn little64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from(little(b, at)?) | u64::from(little(b, at.checked_add(4)?)?) << 32)
}
fn big(b: &[u8], at: usize) -> Option<u32> {
    little(b, at).map(u32::swap_bytes)
}
/// The page that holds an address, and the first page after it. (The sum wraps as the
/// kernel's does.)
pub fn page_of(at: u64) -> u64 {
    at & !(PAGE - 1)
}
pub fn page_after(at: u64) -> u64 {
    page_of(at.wrapping_add(PAGE - 1))
}

/// How well a processor of the kind Haswell runs a program; 0: not.
fn grade(cpu: u32, subtype: u32) -> u32 {
    match (cpu, subtype & 0x00FF_FFFF) {
        (X86_64, 8) => 2,
        (X86_64, 3) => 1,
        _ => 0,
    }
}

/// A slice of the file: a thin file is one.
struct Slice {
    at: u64,
    size: u64,
    /// the processor that a fat file's table tells
    told: Option<(u32, u32)>,
}

/// The slice of a fat file that the processor runs best, the first of equals.
fn best(file: &[u8]) -> Result<Slice, Refusal> {
    // (the table is in the first page, which ends in zeros when the file is shorter)
    let mut page = file[..file.len().min(PAGE as usize)].to_vec();
    page.resize(PAGE as usize, 0);
    let count = big(&page, 4).ok_or(BadTable)? as usize;
    if count > (PAGE as usize - 8) / 20 {
        return Err(BadTable);
    }
    let word = |n: usize, field: usize| u64::from(big(&page, 8 + 20 * n + 4 * field).unwrap_or(0));
    // (cputype, cpusubtype, offset, end)
    let slices: Vec<[u64; 4]> = (0..count).map(|n| [word(n, 0), word(n, 1), word(n, 2), word(n, 2) + word(n, 3)]).collect();
    for (n, a) in slices.iter().enumerate() {
        let outside = a[2] < 8 + 20 * count as u64 || a[3] > u64::from(u32::MAX) || a[3] > file.len() as u64;
        let clashes = |b: &[u64; 4]| a[..2] == b[..2] || if a[2] <= b[2] { a[3] > b[2] } else { a[2] < b[3] };
        if outside || slices[n + 1..].iter().any(clashes) {
            return Err(BadTable);
        }
    }
    let mut found: Option<(u32, &[u64; 4])> = None;
    for s in &slices {
        let g = grade(s[0] as u32, s[1] as u32);
        if g > found.map_or(0, |f| f.0) {
            found = Some((g, s));
        }
    }
    let (_, &[cpu, subtype, at, end]) = found.ok_or(OtherProcessor)?;
    Ok(Slice { at, size: end - at, told: Some((cpu as u32, subtype as u32)) })
}

/// Execve of a file with these bytes. `slide` is how far this time a program that can be
/// anywhere is moved.
pub fn load(file: &[u8], slide: u64) -> Result<Image, Refusal> {
    let slice = match big(file, 0) {
        Some(0xCAFE_BABE) => best(file)?,
        _ => Slice { at: 0, size: file.len() as u64, told: None },
    };
    // (the first page of the slice, and what the file has after it)
    let from = file.get(slice.at as usize..).unwrap_or(&[]);
    let head = |at: usize| little(from, at).unwrap_or(0);
    let (magic, cpu, subtype) = (head(0), head(4), head(8));
    let header = match magic {
        0xFEED_FACE => 28,
        0xFEED_FACF => 32,
        0xCEFA_EDFE | 0xCFFA_EDFE => return Err(OtherProcessor),
        _ => return Err(NotExecutable),
    };
    if head(12) != EXECUTABLE {
        return Err(NotExecutable);
    }
    if slice.told.is_some_and(|told| told != (cpu, subtype)) || grade(cpu, subtype) == 0 {
        return Err(OtherProcessor);
    }
    let (count, size, flags) = (head(16), u64::from(head(20)), head(24));
    // the pages of the commands are read whole: they are in the file, of which the slice has
    // the commands themselves
    let end = header + size;
    if end > slice.size || page_after(end) > from.len() as u64 || page_after(end) > i32::MAX as u64 {
        return Err(Killed);
    }
    let commands = split(from.get(header as usize..end as usize).ok_or(Killed)?, count).ok_or(Killed)?;
    let mut space = Space {
        file: slice.at,
        size: slice.size,
        slide: if flags & ANYWHERE != 0 { slide } else { 0 },
        image: Image { lowest: 0, ranges: Vec::new(), entry: 0, stack: None },
        started: false,
        header: false,
        read_only: false,
    };
    others(&commands, flags & NEEDS_LINKER != 0).ok_or(Killed)?;
    let mut starts = commands.iter().filter(|c| c.id == 5);
    let (Some(start), None) = (starts.next(), starts.next()) else { return Err(Killed) };
    (space.image.entry, space.image.stack) = thread(start.body).ok_or(Killed)?;
    space.image.entry = space.image.entry.wrapping_add(space.slide);
    for c in commands.iter().filter(|c| c.id == 0x19) {
        space.segment(c.body).ok_or(Killed)?;
    }
    // (an address 0 that a program could map is refused)
    if !space.started || !space.header || space.image.lowest < PAGE {
        return Err(Killed);
    }
    // the arguments are written below the stack pointer
    if let Some(stack) = space.image.stack {
        let below = page_of(stack).wrapping_sub(space.slide).wrapping_sub(1);
        if space.image.rights(below) & WRITE == 0 {
            return Err(Killed);
        }
    }
    Ok(space.image)
}

/// A load command, without its identity and size.
struct Command<'a> {
    id: u32,
    body: &'a [u8],
}
fn split(mut bytes: &[u8], count: u32) -> Option<Vec<Command<'_>>> {
    let mut all = Vec::new();
    for _ in 0..count {
        let (id, size) = (little(bytes, 0)?, little(bytes, 4)? as usize);
        all.push(Command { id, body: bytes.get(8..size)? });
        bytes = &bytes[size..];
    }
    Some(all)
}

/// The commands that map nothing. None: the kernel refuses the file for one.
fn others(commands: &[Command<'_>], needs_linker: bool) -> Option<()> {
    let (mut version, mut linker) = (false, false);
    for Command { id, body } in commands {
        match id {
            // LC_SEGMENT, of 32 bits
            1 => return None,
            // LC_UUID
            0x1B if body.len() < 16 => return None,
            // LC_ENCRYPTION_INFO, _64: nothing opens what is encrypted
            0x21 | 0x2C if little(body, 8)? != 0 => return None,
            // LC_VERSION_MIN_MACOSX, _IPHONEOS, _TVOS, _WATCHOS; LC_BUILD_VERSION
            0x24 | 0x25 | 0x2F | 0x30 | 0x32 => {
                let enough = if *id == 0x32 { 16 } else { 8 };
                if version || body.len() < enough || *id == 0x32 && matches!(little(body, 0), Some(IOS | DRIVER_KIT)) {
                    return None;
                }
                version = true;
            }
            // LC_LOAD_DYLINKER: the one path there is
            0xE => {
                let name = body.get((little(body, 0)? as usize).checked_sub(8)?..)?;
                if linker || name.split(|&b| b == 0).next()? != b"/usr/lib/dyld" || !name.contains(&0) {
                    return None;
                }
                linker = true;
            }
            // LC_MAIN: needs the dynamic linker, and is no start beside LC_UNIXTHREAD
            0x8000_0028 => return None,
            _ => {}
        }
    }
    (linker || !needs_linker).then_some(())
}
const IOS: u32 = 2;
const DRIVER_KIT: u32 = 10;

/// LC_UNIXTHREAD: the entry and the stack pointer. Every state in it is an
/// x86_THREAD_STATE64; the last one is the thread's.
fn thread(mut body: &[u8]) -> Option<(u64, Option<u64>)> {
    let mut last = None;
    while !body.is_empty() {
        if (little(body, 0)?, little(body, 4)?) != (4, 42) {
            return None;
        }
        let state = body.get(8..8 + 4 * 42)?;
        last = Some((little64(state, 16 * 8)?, little64(state, 7 * 8).filter(|&s| s != 0)));
        body = &body[8 + 4 * 42..];
    }
    last
}

struct Space {
    /// where the slice is in the file, and its size
    file: u64,
    size: u64,
    slide: u64,
    image: Image,
    /// a segment with the entry is read and executed
    started: bool,
    /// a segment has the header
    header: bool,
    /// a segment has the flag SG_READ_ONLY
    read_only: bool,
}

impl Space {
    /// LC_SEGMENT_64. None: refused.
    fn segment(&mut self, body: &[u8]) -> Option<()> {
        let long = |n: usize| little64(body, 16 + 8 * n);
        let word = |n: usize| little(body, 48 + 4 * n);
        let (address, size, offset, bytes) = (long(0)?, long(1)?, long(2)?, long(3)?);
        let (most, now, sections, flags) = (word(0)?, word(1)?, word(2)?, word(3)?);
        if offset.checked_add(bytes)? > self.size || (body.len() - 64) / 80 < sections as usize {
            return None;
        }
        let at = self.file.checked_add(offset)?;
        if at % PAGE != 0 {
            return None;
        }
        let start = address.checked_add(self.slide)?;
        if size != 0 {
            let end = start.wrapping_add(size);
            if address == 0 && bytes == 0 && (most | now) & ALL == 0 {
                // page zero: nothing is below its end from now on, and nothing was
                self.raise(page_after(start.checked_add(size)?))?;
            } else {
                if flags & 0x10 != 0 && std::mem::replace(&mut self.read_only, true) {
                    return None;
                }
                self.map(page_of(start), page_after(end), (at, page_after(at + bytes)), (now, most))?;
                if (start..end).contains(&self.image.entry) {
                    self.started = now & (READ | EXECUTE) == READ | EXECUTE;
                }
            }
        }
        // one segment has the start of the file, and can be read and executed
        if offset == 0 && bytes != 0 {
            if self.header || now & (READ | EXECUTE) != READ | EXECUTE {
                return None;
            }
            self.header = true;
        }
        Some(())
    }

    fn raise(&mut self, lowest: u64) -> Option<()> {
        let free = self.image.ranges.iter().all(|r| r.start >= lowest);
        if !free || lowest < self.image.lowest || lowest >= END {
            return None;
        }
        self.image.lowest = lowest;
        Some(())
    }

    /// The file's pages first, however many they are, then zeros up to the segment's end.
    fn map(&mut self, start: u64, end: u64, file: (u64, u64), (now, most): (u32, u32)) -> Option<()> {
        if end < start {
            return None;
        }
        if start == end {
            return Some(());
        }
        let filled = file.1 - file.0;
        if filled != 0 {
            self.add(Range { start, end: start.checked_add(filled)?, rights: working(now & ALL, most & ALL), file: Some(file.0) })?;
        }
        if end - start > filled {
            if (now | most) & !(ALL | IS_MASK) != 0 {
                return None;
            }
            self.add(Range { start: start + filled, end, rights: working(now & ALL, most & ALL), file: None })?;
        }
        Some(())
    }

    fn add(&mut self, new: Range) -> Option<()> {
        let taken = self.image.ranges.iter().any(|r| new.start < r.end && r.start < new.end);
        if taken || new.start < self.image.lowest || new.end > END {
            return None;
        }
        self.image.ranges.push(new);
        Some(())
    }
}

/// The rights that work, of those a segment asks for and those it can have at most.
pub fn working(now: u32, most: u32) -> u32 {
    let both = now & most;
    if both & READ == 0 { 0 } else { both }
}

impl Image {
    fn range(&self, at: u64) -> Option<&Range> {
        self.ranges.iter().find(|r| (r.start..r.end).contains(&at))
    }
    /// The rights of an address, none where nothing is mapped.
    fn rights(&self, at: u64) -> u32 {
        self.range(at).map_or(0, |r| r.rights)
    }
}

/// How a program ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Exit(u8),
    /// SIGBUS (10): the memory is there and does not allow it. SIGSEGV (11): it is not there.
    Signal(u8),
}

/// A program of the suite `loads` while it runs.
struct Machine<'a> {
    file: &'a [u8],
    image: &'a Image,
    /// the bytes that the program has stored
    stored: Vec<(u64, u8)>,
    ip: u64,
    /// where the calls return to
    returns: Vec<u64>,
    rax: u64,
    rsi: u64,
    edi: u32,
    edx: u32,
    /// r12d: which writes failed
    failed: u32,
    carry: bool,
}

impl Machine<'_> {
    fn check(&self, at: u64, right: u32) -> Result<&Range, End> {
        let range = self.image.range(at).ok_or(End::Signal(11))?;
        if range.rights & right == right { Ok(range) } else { Err(End::Signal(10)) }
    }
    fn byte(&self, at: u64, right: u32) -> Result<u8, End> {
        let range = self.check(at, right)?;
        if let Some(stored) = self.stored.iter().rev().find(|s| s.0 == at) {
            return Ok(stored.1);
        }
        // (after the file's end its last page has zeros)
        let from = range.file.map(|f| (f + (at - range.start)) as usize);
        Ok(from.and_then(|f| self.file.get(f)).copied().unwrap_or(0))
    }
    fn next<const N: usize>(&mut self) -> Result<[u8; N], End> {
        let mut bytes = [0; N];
        for b in &mut bytes {
            *b = self.byte(self.ip, EXECUTE)?;
            self.ip += 1;
        }
        Ok(bytes)
    }
}

/// An instruction that no program of the suite has: its first byte and address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strange(pub u8, pub u64);

/// Run the program of an image to its end: what it wrote and how it ended. Its instructions are
/// those that macho.rs puts in a file.
pub fn run(file: &[u8], image: &Image) -> Result<(Vec<u8>, End), Strange> {
    let mut machine = Machine { file, image, stored: Vec::new(), ip: image.entry, returns: Vec::new(), rax: 0, rsi: 0, edi: 0, edx: 0, failed: 0, carry: false };
    let mut out = Vec::new();
    let end = loop {
        let at = machine.ip;
        match step(&mut machine, &mut out) {
            Ok(true) => {}
            Ok(false) => return Err(Strange(machine.byte(at, 0).unwrap_or(0), at)),
            Err(end) => break end,
        }
    };
    Ok((out, end))
}

/// One instruction; false: a strange one.
fn step(m: &mut Machine<'_>, out: &mut Vec<u8>) -> Result<bool, End> {
    match m.next::<1>()?[0] {
        // xor r12d, r12d; adc r12d, r12d; mov edi, r12d
        0x45 => match m.next()? {
            [0x31, 0xE4] => m.failed = 0,
            [0x11, 0xE4] => m.failed = m.failed << 1 | u32::from(m.carry),
            _ => return Ok(false),
        },
        0x44 => match m.next()? {
            [0x89, 0xE7] => m.edi = m.failed,
            _ => return Ok(false),
        },
        0xBF => m.edi = u32::from_le_bytes(m.next()?),
        0xBA => m.edx = u32::from_le_bytes(m.next()?),
        0xB8 => m.rax = u64::from(u32::from_le_bytes(m.next()?)),
        0x48 => match m.next()? {
            [0xBE] => m.rsi = u64::from_le_bytes(m.next()?),
            [0xB8] => m.rax = u64::from_le_bytes(m.next()?),
            _ => return Ok(false),
        },
        // mov byte [rax], imm8
        0xC6 => match m.next()? {
            [0, value] => {
                m.check(m.rax, WRITE)?;
                m.stored.push((m.rax, value));
            }
            _ => return Ok(false),
        },
        // call rax; ret (what is above the first call is the number of the arguments, 1)
        0xFF => match m.next()? {
            [0xD0] => {
                m.returns.push(m.ip);
                m.ip = m.rax;
            }
            _ => return Ok(false),
        },
        0xC3 => m.ip = m.returns.pop().unwrap_or(1),
        // the header's first byte: iret, to the segment 0
        0xCF => return Err(End::Signal(11)),
        // the 0 at the end of the text: add, whose second byte is in the data
        0 => {
            m.next::<1>()?;
            return Ok(false);
        }
        0x0F => match (m.next()?, m.rax) {
            ([5], 0x200_0001) => return Err(End::Exit(m.edi as u8)),
            // write: all of the bytes or EFAULT
            ([5], 0x200_0004) if m.edi == 1 => {
                let bytes: Result<Vec<u8>, End> = (0..u64::from(m.edx)).map(|n| m.byte(m.rsi.wrapping_add(n), READ)).collect();
                m.carry = bytes.is_err();
                out.extend(bytes.unwrap_or_default());
            }
            _ => return Ok(false),
        },
        _ => return Ok(false),
    }
    Ok(true)
}

#[cfg(kani)]
mod proofs {
    use super::*;

    /// The page of an address is the last boundary up to it; the page after is the first from it
    /// on, and wraps to 0 only from the last page.
    #[kani::proof]
    fn pages_are_the_nearest() {
        let at: u64 = kani::any();
        let (before, after) = (page_of(at), page_after(at));
        assert!(before % PAGE == 0 && before <= at && at - before < PAGE);
        assert!(after % PAGE == 0);
        if at <= u64::MAX - (PAGE - 1) {
            assert!(after >= at && after - at < PAGE);
        } else {
            assert!(after == 0);
        }
    }

    /// A right works only when it is asked for, allowed and with that to read.
    #[kani::proof]
    fn no_right_works_alone() {
        let (now, most): (u32, u32) = (kani::any(), kani::any());
        let rights = working(now, most);
        assert_eq!(rights & !(now & most), 0);
        assert!(rights == 0 || rights & READ != 0);
        assert!(rights == now & most || now & most & READ == 0);
    }
}
