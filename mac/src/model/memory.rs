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
/// the bits mprotect knows
const PROT_KNOWN: i64 = 0xFF;
const MAP_SHARED: i64 = 1;
const MAP_FIXED: i64 = 0x10;
const MAP_ANON: i64 = 0x1000;
/// MAP_JIT, which is given no address
const MAP_REFUSED: i64 = 0x800;
/// MAP_RESILIENT_CODESIGN and MAP_RESILIENT_MEDIA
const MAP_FOR_FILES: i64 = 0x2000 | 0x4000;
/// Without a file the descriptor is -1 or a tag, VM_MAKE_TAG.
const TAG: i64 = 0xFF00_0000;
const MS_ASYNC: i64 = 1;
const MS_SYNC: i64 = 0x10;
/// The end of a process's addresses.
const USER_END: i64 = 0x7FFF_FFE0_0000;

/// What a page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Shows {
    /// bytes of its own
    Own(Vec<u8>),
    /// a page of a file, which a write changes, or for a private one replaces here
    File { node: NodeId, page: i64, shared: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Page {
    /// PROT_READ, PROT_WRITE and PROT_EXEC; the last two give the first
    protection: i64,
    /// what mprotect can give it
    most: i64,
    shows: Shows,
}

/// The pages of the region, by their number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Memory(BTreeMap<i64, Page>);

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
        let count = self.memory.0.range(range.clone()).count();
        if i64::try_from(count) == Ok(range.end.saturating_sub(range.start)) { Ok(()) } else { Err(Errno::NoMem) }
    }

    /// munmap(2)
    pub fn munmap(&mut self, at: i64, size: i64) -> Answer<()> {
        let range = pages(at, size).filter(|r| !r.is_empty()).ok_or(Errno::Inval)?;
        self.memory.0.retain(|page, _| !range.contains(page));
        Ok(())
    }

    /// mprotect(2)
    pub fn mprotect(&mut self, at: i64, size: i64, protection: i64) -> Answer<()> {
        let range = pages(at, size).ok_or(Errno::Inval)?;
        if range.is_empty() {
            return Ok(());
        }
        self.mapped(range.start..range.start.saturating_add(1))?;
        if protection & !PROT_KNOWN != 0 {
            return Err(Errno::Inval);
        }
        self.mapped(range.clone())?;
        if self.memory.0.range(range.clone()).any(|(_, page)| protection & PROT_ANY & !page.most != 0) {
            return Err(Errno::Acces);
        }
        for (_, page) in self.memory.0.range_mut(range) {
            page.protection = protection & PROT_ANY;
        }
        Ok(())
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
        let size = whole(within, size).ok_or(Errno::Inval)?;
        let anonymous = flags & MAP_ANON != 0;
        if flags & if anonymous { MAP_REFUSED | MAP_FOR_FILES } else { MAP_REFUSED } != 0 {
            return Err(Errno::Inval);
        }
        let start = at.checked_sub(within).ok_or(Errno::Inval)?;
        if flags & MAP_FIXED != 0 && start.rem_euclid(PAGE_LONG) != 0 {
            return Err(Errno::Inval);
        }
        let source = if anonymous {
            if fd != -1 && fd & !TAG != 0 {
                return Err(Errno::Inval);
            }
            None
        } else {
            let d = self.description(fd)?.clone();
            let Target::Node(node) = d.target else { return Err(Errno::Inval) };
            Some((node, d))
        };
        if size == 0 {
            return Ok(Placed::Nowhere);
        }
        let (shared, protection) = (flags & MAP_SHARED != 0, protection & PROT_ANY);
        let mut most = PROT_ANY;
        if let Some((node, d)) = &source {
            if !matches!(self.node(*node).body, Body::File(_)) || offset < 0 {
                return Err(Errno::Inval);
            }
            if shared && !d.writable() {
                most &= !PROT_WRITE;
            }
            if protection & !most != 0 || protection != 0 && !d.readable() {
                return Err(Errno::Acces);
            }
        }
        let count = size.div_euclid(PAGE_LONG);
        let first = if flags & MAP_FIXED != 0 { start.div_euclid(PAGE_LONG) } else { self.room(at, count).ok_or(Errno::NoMem)? };
        for n in 0..count {
            let shows = match &source {
                Some((node, _)) => Shows::File { node: *node, page: offset.div_euclid(PAGE_LONG).saturating_add(n), shared },
                None => Shows::Own(vec![0; PAGE]),
            };
            self.memory.0.insert(first.saturating_add(n), Page { protection, most, shows });
        }
        Ok(Placed::At(first.saturating_mul(PAGE_LONG).saturating_add(within)))
    }
    /// The first place from an address on with so many free pages.
    fn room(&self, at: i64, count: i64) -> Option<i64> {
        let mut first = at.checked_add(PAGE_LONG.saturating_sub(1))?.div_euclid(PAGE_LONG);
        for &taken in self.memory.0.range(first..).map(|(page, _)| page) {
            if taken >= first.checked_add(count)? {
                break;
            }
            first = taken.saturating_add(1);
        }
        let end = first.checked_add(count)?.checked_mul(PAGE_LONG)?.checked_add(REGION)?;
        (end <= USER_END).then_some(first)
    }

    /// The bytes of a page, when it shows any.
    fn page(&self, number: i64) -> Option<(&Page, Vec<u8>)> {
        let page = self.memory.0.get(&number)?;
        let bytes = match &page.shows {
            Shows::Own(bytes) => bytes.clone(),
            Shows::File { node, page: at, .. } => {
                let mut bytes = self.at(Target::Node(*node), at.checked_mul(PAGE_LONG)?, PAGE).ok()?;
                if bytes.is_empty() {
                    return None;
                }
                bytes.resize(PAGE, 0);
                bytes
            }
        };
        Some((page, bytes))
    }
    /// The first pages of the region.
    pub fn pages(&mut self, count: i64) -> Vec<Seen> {
        (0..count).map(|number| {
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
        if let Some(page) = self.memory.0.get_mut(&number)
            && !matches!(page.shows, Shows::File { shared: true, .. })
        {
            page.shows = Shows::Own(bytes);
        }
    }

    /// The bytes the kernel copies from the region.
    fn copied_in(&self, at: i64, count: usize) -> Answer<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut from = at;
        while bytes.len() < count {
            let (page, shown) = self.page(from.div_euclid(PAGE_LONG)).ok_or(Errno::Fault)?;
            if page.protection == 0 {
                return Err(Errno::Fault);
            }
            let skipped = usize::try_from(from.rem_euclid(PAGE_LONG)).unwrap_or(0);
            let taken = shown.iter().skip(skipped).take(count.saturating_sub(bytes.len()));
            from = from.saturating_add(distance(taken.len()));
            bytes.extend(taken);
        }
        Ok(bytes)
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
                // (what is after the end of the file is not the file's)
                let from = usize::try_from(at.saturating_mul(PAGE_LONG)).unwrap_or(usize::MAX);
                file.bytes.iter_mut().skip(from).zip(&shown).for_each(|(to, byte)| *to = *byte);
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
        self.memory.0.range(at.div_euclid(PAGE_LONG)..=last).any(|(_, page)| matches!(page.shows, Shows::File { node, .. } if node == id))
    }
    /// pread(2) into the region
    pub fn pread_to(&mut self, fd: i64, at: i64, count: usize, offset: i64) -> Answer<usize> {
        let got = self.pread(fd, count, offset)?;
        self.copied_out(at, &got)?;
        Ok(got.len())
    }
    /// pwrite(2) from the region
    pub fn pwrite_from(&mut self, fd: i64, at: i64, count: usize, offset: i64) -> Answer<usize> {
        self.pwrite(fd, &[], offset)?;
        let bytes = self.copied_in(at, count)?;
        self.pwrite(fd, &bytes, offset)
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
