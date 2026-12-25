//! The memory of the process: mmap(2), munmap(2), mprotect(2), msync(2), and calls that read and
//! write there. Addresses are told from the start of a region that nothing else has.
use super::*;

/// The size of a page.
pub const PAGE: usize = 4096;
const PAGE_LONG: i64 = 4096;
/// Where the region is.
const REGION: i64 = 0x5000_0000_0000;

const PROT_WRITE: i64 = 2;
const PROT_ANY: i64 = 7;
/// Bits mprotect refuses: this one everywhere,
const PROT_REFUSED: i64 = 0x80;
/// this one, which signs the pages that are there as code, where one is not.
const PROT_SIGNS: i64 = 0x20;
const MAP_SHARED: i64 = 1;
const MAP_FIXED: i64 = 0x10;
const MAP_ANON: i64 = 0x1000;
/// MAP_JIT, and the bits that are no flag
const MAP_REFUSED: i64 = !0xE_F7F3;
/// MAP_RESILIENT_CODESIGN and MAP_RESILIENT_MEDIA
const MAP_OF_FILES: i64 = 0x2000 | 0x4000;
/// MAP_32BIT: an address below 4 GiB
const MAP_LOW: i64 = 0x8000;
/// MAP_TPRO: made read-only
const MAP_TPRO: i64 = 0x8_0000;
/// Without a file the descriptor is -1 or flags of the memory: VM_MAKE_TAG's, and two bits.
const TAGS: i64 = 0xFF00_0006;
/// The size of large pages, of which there are none for these ranges.
const TAG_LARGE: i64 = 0x1_0000;
const MS_ASYNC: i64 = 1;
const MS_SYNC: i64 = 0x10;
/// The end of a process's addresses.
const USER_END: i64 = 0x7FFF_FFE0_0000;

/// What a page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Shows {
    /// bytes of its own: of nothing, or of a private mapping of a file, which keeps what the file
    /// had when it was made
    Own(Vec<u8>),
    /// a page of a file, which a write changes; a private one is where the file had none yet, and
    /// a write puts bytes of its own there
    File { node: NodeId, page: i64, shared: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Page {
    /// PROT_READ, PROT_WRITE and PROT_EXEC; the last two give the first
    protection: i64,
    /// what mprotect can give it
    most: i64,
    /// no file is mapped there
    anonymous: bool,
    /// the mapping it came with
    mapping: u64,
    /// the mapping has this page itself: it was touched, or for a private one of a file written
    has: bool,
    shows: Shows,
}

/// The pages of the region, by their number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Memory {
    pages: BTreeMap<i64, Page>,
    /// how many mappings there were
    mappings: u64,
}

/// Where mmap put something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placed {
    /// from the region's start
    At(i64),
    /// nothing was asked for: the address is 0
    Nowhere,
}

/// What a page is to the kernel's copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// neither read nor written
    Nothing,
    /// read alone; its first byte
    Read(u8),
    /// read and written; its first byte
    Written(u8),
}

/// The pages of a range that starts on a page: None for one that starts elsewhere or that goes
/// past the end of the address space.
fn pages(at: i64, size: i64) -> Option<std::ops::Range<i64>> {
    if at.rem_euclid(PAGE_LONG) != 0 {
        return None;
    }
    Some(at.div_euclid(PAGE_LONG)..whole(at.checked_add(REGION)?, size)?.checked_sub(REGION)?.div_euclid(PAGE_LONG))
}
/// The end of a range from a page on, on a page: sizes are unsigned, and the sum must not wrap.
fn whole(at: i64, size: i64) -> Option<i64> {
    let (at, size) = (u64::try_from(at).ok()?, u64::from_le_bytes(size.to_le_bytes()));
    i64::try_from(at.checked_add(size)?.checked_next_multiple_of(length(PAGE))?).ok()
}

impl System {
    /// Whether every page of a range is mapped.
    fn mapped(&self, range: std::ops::Range<i64>) -> Answer<()> {
        let count = self.memory.pages.range(range.clone()).count();
        if i64::try_from(count) == Ok(range.end.saturating_sub(range.start)) { Ok(()) } else { Err(Errno::NoMem) }
    }

    /// munmap(2)
    pub fn munmap(&mut self, at: i64, size: i64) -> Answer<()> {
        let range = pages(at, size).filter(|r| !r.is_empty()).ok_or(Errno::Inval)?;
        self.memory.pages.retain(|page, _| !range.contains(page));
        Ok(())
    }

    /// mprotect(2)
    pub fn mprotect(&mut self, at: i64, size: i64, protection: i64) -> Answer<()> {
        let range = pages(at, size).ok_or(Errno::Inval)?;
        if range.is_empty() {
            return Ok(());
        }
        self.mapped(range.start..range.start.saturating_add(1))?;
        if protection & PROT_REFUSED != 0 || protection & PROT_SIGNS != 0 && !self.can_be_signed(range.clone()) {
            return Err(Errno::Inval);
        }
        self.mapped(range.clone())?;
        if self.memory.pages.range(range.clone()).any(|(_, page)| protection & PROT_ANY & !page.most != 0) {
            return Err(Errno::Acces);
        }
        for (_, page) in self.memory.pages.range_mut(range) {
            page.protection = protection & PROT_ANY;
        }
        Ok(())
    }

    /// Whether a range is one part of one mapping that has all of its pages.
    fn can_be_signed(&self, range: std::ops::Range<i64>) -> bool {
        let mut parts = BTreeSet::new();
        self.mapped(range.clone()).is_ok() && self.memory.pages.range(range).all(|(_, page)| {
            parts.insert((page.mapping, page.protection, page.most));
            match page.shows {
                Shows::File { node, page: at, shared: true } => self.file_page(node, at).is_some(),
                Shows::File { .. } | Shows::Own(_) => page.has,
            }
        }) && parts.len() == 1
    }

    /// msync(2)
    pub fn msync(&mut self, at: i64, size: i64, flags: i64) -> Answer<()> {
        let range = pages(at, size).filter(|r| !r.is_empty()).ok_or(Errno::Inval)?;
        if flags & (MS_ASYNC | MS_SYNC) == MS_ASYNC | MS_SYNC {
            return Err(Errno::Inval);
        }
        self.mapped(range)
    }

    /// mmap(2)
    pub fn mmap(&mut self, at: i64, size: i64, protection: i64, flags: i64, fd: i64, offset: i64) -> Answer<Placed> {
        // (a place in the middle of a page is mapped with the page around it)
        let within = offset.rem_euclid(PAGE_LONG);
        let nothing = size == 0;
        let size = u64::from_le_bytes(size.to_le_bytes()).checked_add(within.unsigned_abs()).and_then(|size| size.checked_next_multiple_of(length(PAGE)));
        // (where it ends in the file is counted without a sign, and must not go round)
        let from = offset.saturating_sub(within).cast_unsigned();
        let size = size.filter(|&size| nothing || from.checked_add(size).is_some()).ok_or(Errno::Inval)?;
        let anonymous = flags & MAP_ANON != 0;
        if flags & if anonymous { MAP_REFUSED | MAP_OF_FILES } else { MAP_REFUSED } != 0 {
            return Err(Errno::Inval);
        }
        let start = at.checked_sub(within).ok_or(Errno::Inval)?;
        let past_all = || REGION.checked_add(start).is_none_or(|from| from.unsigned_abs().checked_add(size).is_none());
        if flags & MAP_FIXED != 0 && (start.rem_euclid(PAGE_LONG) != 0 || past_all()) {
            return Err(Errno::Inval);
        }
        let source = if anonymous {
            if fd != -1 && fd & !(TAGS | TAG_LARGE) != 0 {
                return Err(Errno::Inval);
            }
            None
        } else {
            let d = self.description(fd)?.clone();
            let Target::Node(node) = d.target else { return Err(Errno::Inval) };
            Some((node, d))
        };
        let (shared, protection) = (flags & MAP_SHARED != 0, protection & PROT_ANY);
        let mut most = PROT_ANY;
        if let Some((node, d)) = &source {
            if !matches!(self.node(*node).body, Body::File(_)) {
                return Err(Errno::Inval);
            }
            if shared && !d.writable() {
                most &= !PROT_WRITE;
            }
            if protection & !most != 0 || protection != 0 && !d.readable() {
                return Err(Errno::Acces);
            }
        }
        if nothing {
            return Ok(Placed::Nowhere);
        }
        let large = anonymous && fd != -1 && fd & TAG_LARGE != 0;
        let count = i64::try_from(size).ok().filter(|_| !large).ok_or(Errno::NoMem)?.div_euclid(PAGE_LONG);
        let first = match (flags & MAP_FIXED != 0, flags & MAP_LOW != 0) {
            (true, false) => start.div_euclid(PAGE_LONG),
            (false, false) => self.room(at, count).ok_or(Errno::NoMem)?,
            // (the region is above, and a place is looked for from there up)
            (_, true) => return Err(Errno::NoMem),
        };
        first.checked_add(count).and_then(|end| end.checked_mul(PAGE_LONG)?.checked_add(REGION)).filter(|&end| end <= USER_END).ok_or(Errno::NoMem)?;
        let protection = if flags & MAP_TPRO != 0 { protection & !PROT_WRITE } else { protection };
        self.memory.mappings = self.memory.mappings.saturating_add(1);
        for n in 0..count {
            let shows = match &source {
                Some((node, _)) => {
                    let page = offset.div_euclid(PAGE_LONG).saturating_add(n);
                    let kept = if shared { None } else { self.file_page(*node, page) };
                    kept.map_or(Shows::File { node: *node, page, shared }, Shows::Own)
                }
                None => Shows::Own(vec![0; PAGE]),
            };
            self.memory.pages.insert(first.saturating_add(n), Page { protection, most, anonymous, mapping: self.memory.mappings, has: false, shows });
        }
        // (where no file is mapped the offset only moves the wish)
        Ok(Placed::At(first.saturating_mul(PAGE_LONG).saturating_add(if anonymous { 0 } else { within })))
    }
    /// The first place from an address on with so many free pages.
    fn room(&self, at: i64, count: i64) -> Option<i64> {
        let mut first = at.checked_add(PAGE_LONG.saturating_sub(1))?.div_euclid(PAGE_LONG);
        for &taken in self.memory.pages.range(first..).map(|(page, _)| page) {
            if taken >= first.checked_add(count)? {
                break;
            }
            first = taken.saturating_add(1);
        }
        Some(first)
    }
    /// A page of a file, when it has some of its bytes.
    fn file_page(&self, node: NodeId, page: i64) -> Option<Vec<u8>> {
        let mut bytes = self.at(Target::Node(node), page.checked_mul(PAGE_LONG)?, PAGE).ok()?;
        if bytes.is_empty() {
            return None;
        }
        if let Body::File(file) = &self.node(node).body && bytes.len() < PAGE {
            bytes.extend(&file.tail);
        }
        bytes.resize(PAGE, 0);
        Some(bytes)
    }
    /// A private page where a file had nothing keeps the first bytes the file gets there.
    pub(super) fn keep_pages(&mut self, id: NodeId) {
        let mut pages = std::mem::take(&mut self.memory.pages);
        for page in pages.values_mut() {
            if let Shows::File { node, page: at, shared: false } = page.shows
                && node == id
                && let Some(bytes) = self.file_page(id, at)
            {
                page.shows = Shows::Own(bytes);
            }
        }
        self.memory.pages = pages;
    }

    /// The bytes of a page, when it shows any.
    fn page(&self, number: i64) -> Option<(&Page, Vec<u8>)> {
        let page = self.memory.pages.get(&number)?;
        let bytes = match &page.shows {
            Shows::Own(bytes) => bytes.clone(),
            Shows::File { node, page: at, .. } => self.file_page(*node, *at)?,
        };
        Some((page, bytes))
    }
    /// The first pages of the region.
    pub fn pages(&mut self, count: i64) -> Vec<Seen> {
        (0..count).map(|number| {
            self.touch(number);
            let Some((page, bytes)) = self.page(number) else { return Seen::Nothing };
            let first = bytes.first().copied().unwrap_or(0);
            match (page.protection, page.protection & PROT_WRITE != 0) {
                (0, _) => Seen::Nothing,
                (_, false) => Seen::Read(first),
                (_, true) => {
                    // (its last bytes are written, and put back)
                    self.own(number, bytes);
                    Seen::Written(first)
                }
            }
        }).collect()
    }
    /// A write to a private page of a file gives the process a page of its own.
    fn own(&mut self, number: i64, bytes: Vec<u8>) {
        if let Some(page) = self.memory.pages.get_mut(&number)
            && !matches!(page.shows, Shows::File { shared: true, .. })
        {
            page.shows = Shows::Own(bytes);
            page.has = true;
        }
    }
    /// A page of nothing is made when it is first read.
    fn touch(&mut self, number: i64) {
        if let Some(page) = self.memory.pages.get_mut(&number)
            && page.protection != 0
        {
            page.has |= page.anonymous;
        }
    }

    /// The bytes the kernel copies from the region, up to the first page that gives none.
    fn copied_in(&mut self, at: i64, count: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut from = at;
        while bytes.len() < count {
            self.touch(from.div_euclid(PAGE_LONG));
            let Some((_, shown)) = self.page(from.div_euclid(PAGE_LONG)).filter(|(page, _)| page.protection != 0) else { break };
            let skipped = usize::try_from(from.rem_euclid(PAGE_LONG)).unwrap_or(0);
            let taken = shown.iter().skip(skipped).take(count.saturating_sub(bytes.len()));
            from = from.saturating_add(distance(taken.len()));
            bytes.extend(taken);
        }
        bytes
    }
    /// The kernel copies bytes to the region, up to the first page that takes none.
    fn copied_out(&mut self, at: i64, bytes: &[u8]) -> Answer<()> {
        let (mut to, mut rest) = (at, bytes);
        while !rest.is_empty() {
            let number = to.div_euclid(PAGE_LONG);
            let (page, mut shown) = self.page(number).ok_or(Errno::Fault)?;
            if page.protection & PROT_WRITE == 0 {
                return Err(Errno::Fault);
            }
            let skipped = usize::try_from(to.rem_euclid(PAGE_LONG)).unwrap_or(0);
            let (now, later) = rest.split_at(rest.len().min(PAGE.saturating_sub(skipped)));
            shown.iter_mut().skip(skipped).zip(now).for_each(|(to, byte)| *to = *byte);
            if let Shows::File { node, page: at, shared: true } = page.shows
                && let Body::File(file) = &mut self.nodes.get_mut(node).body
            {
                let from = usize::try_from(at.saturating_mul(PAGE_LONG)).unwrap_or(usize::MAX);
                let (inside, after) = shown.split_at(file.bytes.len().saturating_sub(from).min(PAGE));
                file.bytes.iter_mut().skip(from).zip(inside).for_each(|(to, byte)| *to = *byte);
                if !after.is_empty() {
                    file.tail = after.to_vec();
                }
            }
            self.own(number, shown);
            to = to.saturating_add(distance(now.len()));
            rest = later;
        }
        Ok(())
    }
    /// Whether a copy between a descriptor and a part of the region is one between a file and a
    /// mapping of itself: macOS never returns from it when both are the same page.
    pub fn is_copy_of_itself(&mut self, fd: i64, at: i64, count: usize) -> bool {
        let Ok(Target::Node(id)) = self.description(fd).map(|d| d.target) else { return false };
        let last = at.saturating_add(distance(count)).div_euclid(PAGE_LONG);
        self.memory.pages.range(at.div_euclid(PAGE_LONG)..=last).any(|(_, page)| matches!(page.shows, Shows::File { node, .. } if node == id))
    }
    /// pread(2) into the region
    pub fn pread_to(&mut self, fd: i64, at: i64, count: usize, offset: i64) -> Answer<usize> {
        let got = self.pread(fd, count, offset)?;
        self.copied_out(at, &got)?;
        Ok(got.len())
    }
    /// read(2) into the region: what does not arrive whole is not taken out of a pipe
    pub fn take(&mut self, fd: i64, at: i64, count: usize) -> Answer<usize> {
        let pipes = self.pipes.clone();
        let got = self.read(fd, count)?;
        if let Err(error) = self.copied_out(at, &got) {
            self.pipes = pipes;
            return Err(error);
        }
        Ok(got.len())
    }
    /// pwrite(2) from the region
    pub fn pwrite_from(&mut self, fd: i64, at: i64, count: usize, offset: i64) -> Answer<usize> {
        self.pwrite(fd, &[], offset)?;
        let bytes = self.copied_in(at, count);
        // (what comes before the fault is written)
        let written = self.pwrite(fd, &bytes, offset)?;
        if written < count { Err(Errno::Fault) } else { Ok(written) }
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    /// The pages of a range hold its first and its last byte, and no page more.
    #[kani::proof]
    fn a_range_is_in_its_pages() {
        let (at, size): (i64, i64) = (kani::any(), kani::any());
        kani::assume((-0x1000_0000..0x1000_0000).contains(&at) && (0..0x1000_0000).contains(&size));
        match pages(at, size) {
            Some(range) => {
                assert_eq!(range.start * PAGE_LONG, at);
                assert_eq!(range.is_empty(), size == 0);
                assert!(range.end * PAGE_LONG >= at + size && range.end * PAGE_LONG - (at + size) < PAGE_LONG);
            }
            None => assert!(at % PAGE_LONG != 0),
        }
    }

    /// A range that goes round the end of the addresses has no pages.
    #[kani::proof]
    fn a_range_does_not_wrap() {
        let (at, size): (i64, i64) = (kani::any(), kani::any());
        kani::assume((0..0x1000_0000).contains(&at) && size < 0);
        assert!(pages(at, size).is_none());
    }
}
