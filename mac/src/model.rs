//! The executable specification: what macOS answers to a case, in the executor's own output.
//!
//! A process of an ordinary user, on an APFS volume whose names keep their case and are compared
//! without it (the default of a Mac). The rules are written from xnu's sources (bsd/vfs,
//! bsd/kern/kern_descrip.c) and the manual pages, and decided by the recorded answers of macOS.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use caseless::Caseless;
use unicode_normalization::UnicodeNormalization;

mod memory;
mod reader;

pub use memory::{PAGE, Placed, Seen};
pub use reader::{Entry, List};

/// xnu bsd/sys/errno.h, the errors these calls give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errno {
    Perm,
    NoEnt,
    NxIo,
    BadF,
    NoMem,
    Acces,
    Fault,
    Exist,
    NotDir,
    IsDir,
    Inval,
    MFile,
    NotTty,
    SPipe,
    Again,
    NotSup,
    Loop,
    NotEmpty,
    Overflow,
}

impl Errno {
    /// Its number in errno.h.
    pub const fn number(self) -> u8 {
        match self {
            Errno::Perm => 1,
            Errno::NoEnt => 2,
            Errno::NxIo => 6,
            Errno::BadF => 9,
            Errno::NoMem => 12,
            Errno::Acces => 13,
            Errno::Fault => 14,
            Errno::Exist => 17,
            Errno::NotDir => 20,
            Errno::IsDir => 21,
            Errno::Inval => 22,
            Errno::MFile => 24,
            Errno::SPipe => 29,
            Errno::Again => 35,
            Errno::NotTty => 25,
            Errno::NotSup => 45,
            Errno::Loop => 62,
            Errno::NotEmpty => 66,
            Errno::Overflow => 84,
        }
    }
}

/// A result, or the error of a call.
pub type Answer<T> = Result<T, Errno>;

/// The bits of open's flags and of a description's (xnu bsd/sys/fcntl.h).
pub mod flag {
    /// O_WRONLY
    pub const WRITE_ONLY: u32 = 1;
    /// O_RDWR
    pub const READ_WRITE: u32 = 2;
    /// O_NONBLOCK
    pub const NONBLOCK: u32 = 4;
    /// O_APPEND
    pub const APPEND: u32 = 8;
    /// O_ASYNC
    pub const ASYNC: u32 = 0x40;
    /// O_FSYNC
    pub const FSYNC: u32 = 0x80;
    /// O_NOFOLLOW
    pub const NOFOLLOW: u32 = 0x100;
    /// O_CREAT
    pub const CREAT: u32 = 0x200;
    /// O_TRUNC
    pub const TRUNC: u32 = 0x400;
    /// O_EXCL
    pub const EXCL: u32 = 0x800;
    /// FWASWRITTEN: a write has been made through the description; F_GETFL shows it
    pub const WAS_WRITTEN: u32 = 0x1_0000;
    /// O_DIRECTORY
    pub const DIRECTORY: u32 = 0x10_0000;
    /// O_SYMLINK
    pub const SYMLINK: u32 = 0x20_0000;
    /// O_DSYNC
    pub const DSYNC: u32 = 0x40_0000;
    /// O_CLOEXEC
    pub const CLOEXEC: u32 = 0x100_0000;
    /// FCNTLFLAGS: the bits F_SETFL changes
    pub const SETTABLE: u32 = NONBLOCK | APPEND | ASYNC | FSYNC | DSYNC;
}

/// (the executor sets its RLIMIT_NOFILE)
const OPEN_MAX: usize = 64;
const SYMLINKS_MAX: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DescriptionId(usize);

/// A name as the volume compares it: folded without case, and decomposed. Names are in the order
/// of their hash, which is the order a directory is read in (the "Apple File System Reference",
/// j_drec_hashed_key_t: the low 22 bits of the CRC-32C of its characters, 32 bits each).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Name {
    hash: u32,
    folded: String,
}

impl Name {
    fn new(s: &str) -> Name {
        let folded: String = s.nfd().default_case_fold().nfd().collect();
        let hash = folded.chars().flat_map(|c| u32::from(c).to_le_bytes()).fold(u32::MAX, crc32c) & 0x3F_FFFF;
        Name { hash, folded }
    }
}

/// One byte more in a CRC-32C (Castagnoli's polynomial, the low bit first).
fn crc32c(crc: u32, byte: u8) -> u32 {
    (0..8).fold(crc ^ u32::from(byte), |c, _| if c & 1 == 1 { c >> 1 ^ 0x82F6_3B78 } else { c >> 1 })
}

/// What a directory holds under a name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Held {
    /// the name as it was written
    spelled: String,
    node: NodeId,
}

/// The bytes of a file, and which of its blocks have room on the volume: a block has none until
/// something is written in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct File {
    bytes: Vec<u8>,
    /// what a shared mapping wrote after the end of the file, in its last page: only mappings
    /// show it, until a write makes the file longer, which takes it in, or ftruncate clears it
    tail: Vec<u8>,
    blocks: BTreeSet<usize>,
}

/// The volume's block, st_blksize.
const BLOCK: usize = 4096;

impl File {
    fn write(&mut self, from: usize, bytes: &[u8]) -> Answer<()> {
        let end = from.checked_add(bytes.len()).ok_or(Errno::Overflow)?;
        if let Some(last) = end.checked_sub(1).filter(|_| !bytes.is_empty()) {
            if end > self.bytes.len() {
                self.bytes.append(&mut self.tail);
                self.tail = if end < self.bytes.len() { self.bytes.split_off(end) } else { Vec::new() };
                self.bytes.resize(end, 0);
            }
            self.bytes.iter_mut().skip(from).zip(bytes).for_each(|(to, byte)| *to = *byte);
            self.blocks.extend(from / BLOCK..=last / BLOCK);
        }
        Ok(())
    }
    fn resize(&mut self, size: usize) {
        if size != self.bytes.len() {
            self.tail.clear();
        }
        self.bytes.resize(size, 0);
        let kept = size.div_ceil(BLOCK);
        self.blocks.retain(|&block| block < kept);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Body {
    File(File),
    Directory { entries: BTreeMap<Name, Held>, parent: NodeId, places: reader::Places },
    Link(String),
}

/// A time as the volume keeps it: the nanoseconds since 1970 in 64 bits. Two are compared without
/// a sign, so what is before 1970 counts as later than everything after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time(u64);

const SECOND: i64 = 1_000_000_000;

impl Time {
    /// The time of a struct timeval, whose microseconds can be any number: the nearest that i64
    /// nanoseconds hold.
    fn of(seconds: i64, microseconds: i64) -> Time {
        Time(seconds.saturating_mul(SECOND).saturating_add(microseconds.saturating_mul(1000)).cast_unsigned())
    }
    /// tv_sec and tv_nsec
    pub fn parts(self) -> (i64, i64) {
        let whole = self.0.cast_signed();
        (whole.div_euclid(SECOND), whole.rem_euclid(SECOND))
    }
}

/// The four times of a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Times {
    /// st_atimespec
    pub accessed: Time,
    /// st_mtimespec
    pub modified: Time,
    /// st_ctimespec
    pub changed: Time,
    /// st_birthtimespec
    pub created: Time,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Node {
    body: Body,
    mode: u16,
    /// the names of a file or a link; a directory's is 1, or 0 once removed
    names: u16,
    times: Times,
    /// it was read, and the next look at it writes the time of access
    read: bool,
}

/// A pipe: what was written and not read yet, and the time of the last read of the one end and
/// the last write to the other.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Pipe {
    bytes: Vec<u8>,
    /// What its writer sends after what is there: a read of the empty pipe waits for the next.
    later: VecDeque<Vec<u8>>,
    made: Time,
    read: Time,
    written: Time,
}

/// What an open description refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Node(NodeId),
    PipeRead(usize),
    PipeWrite(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Description {
    target: Target,
    offset: i64,
    flags: u32,
    /// the descriptors that share it
    holders: usize,
}

impl Description {
    fn readable(&self) -> bool {
        self.flags & 3 != flag::WRITE_ONLY
    }
    fn writable(&self) -> bool {
        self.flags & 3 != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Descriptor {
    description: DescriptionId,
    close_on_exec: bool,
}

/// The last component of a name.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Last {
    Named(String),
    /// "." or ".."
    Dots { up: bool },
}

/// Where a name led.
#[derive(Clone, Debug)]
struct Found {
    parent: NodeId,
    last: Last,
    node: Option<NodeId>,
    /// the name ended in a slash
    slash: bool,
}

/// The nodes made so far, the root first. An id is only made by `add`, and no node is ever
/// taken out, so every id has its node.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Nodes {
    root: Node,
    others: Vec<Node>,
}

impl Nodes {
    fn get(&self, id: NodeId) -> &Node {
        id.0.checked_sub(1).and_then(|at| self.others.get(at)).unwrap_or(&self.root)
    }
    fn get_mut(&mut self, id: NodeId) -> &mut Node {
        id.0.checked_sub(1).and_then(|at| self.others.get_mut(at)).unwrap_or(&mut self.root)
    }
    fn add(&mut self, node: Node) -> NodeId {
        self.others.push(node);
        NodeId(self.others.len())
    }
    fn iter(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        std::iter::once(&self.root).chain(&self.others).enumerate().map(|(at, node)| (NodeId(at), node))
    }
}

/// A length as st_size and as an offset have it.
fn length(bytes: usize) -> u64 {
    u64::try_from(bytes).unwrap_or(u64::MAX)
}
fn distance(bytes: usize) -> i64 {
    i64::try_from(bytes).unwrap_or(i64::MAX)
}

/// What a stat shows: the mode with its type, the link count, the size, the blocks of 512 bytes
/// it has on the volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stat {
    /// st_mode
    pub mode: u16,
    /// st_nlink
    pub links: u64,
    /// st_size
    pub size: u64,
    /// st_blocks
    pub blocks: u64,
}

/// A description's flags after F_SETFL: FFLAGS adds one to the value before the settable bits are
/// taken, which carries into them when the value ends in O_ACCMODE.
fn with_settable(flags: u32, value: u32) -> u32 {
    flags & !flag::SETTABLE | value.wrapping_add(1) & flag::SETTABLE
}

/// Where lseek goes from `from` in something of `size` bytes, whose first hole is at `hole` (its
/// end: the volume makes none this small; a directory has neither holes nor data).
fn sought(from: i64, size: i64, hole: Option<i64>, offset: i64, whence: i64) -> Answer<i64> {
    let to = match whence {
        0 => offset,
        1 => from.checked_add(offset).ok_or(Errno::Overflow)?,
        2 => size.checked_add(offset).ok_or(Errno::Overflow)?,
        // SEEK_HOLE, SEEK_DATA
        3 | 4 => match hole {
            Some(hole) if (0..hole).contains(&offset) => if whence == 3 { hole } else { offset },
            _ => return Err(Errno::NxIo),
        },
        _ => return Err(Errno::Inval),
    };
    if to < 0 { Err(Errno::Inval) } else { Ok(to) }
}

/// Whether a mode lets its owner do what `want` asks (the bits of access).
fn owner_may(mode: u16, want: u16) -> bool {
    mode >> 6 & want == want
}

/// The system as one case sees it: a volume, and the process's directory, mask, descriptors and
/// memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    nodes: Nodes,
    pipes: Vec<Pipe>,
    descriptions: Vec<Description>,
    descriptors: BTreeMap<usize, Descriptor>,
    current: NodeId,
    mask: u16,
    memory: memory::Memory,
    clock: Time,
}

/// When a case starts. Each moment of a case is a second of its own (`tick`).
pub const START: Time = Time(1_766_000_000_000_000_000);
/// The time of what is there before a case.
const BEFORE: Time = Time(1_765_999_999_000_000_000);

const ROOT: NodeId = NodeId(0);
const READ: u16 = 4;
const WRITE: u16 = 2;
const SEARCH: u16 = 1;

impl Node {
    fn new(body: Body, mode: u16, now: Time) -> Node {
        let times = Times { accessed: now, modified: now, changed: now, created: now };
        Node { body, mode, names: 1, times, read: false }
    }
}

impl Default for System {
    fn default() -> System {
        System::new()
    }
}

impl System {
    /// An empty directory of mode 0700 is the current one; descriptors 0 to 2 are taken.
    pub fn new() -> System {
        let root = Node::new(System::directory(ROOT), 0o700, BEFORE);
        System {
            nodes: Nodes { root, others: Vec::new() },
            pipes: Vec::new(),
            descriptions: Vec::new(),
            descriptors: BTreeMap::new(),
            current: ROOT,
            mask: 0o022,
            memory: memory::Memory::default(),
            clock: START,
        }
    }
    fn directory(parent: NodeId) -> Body {
        Body::Directory { entries: BTreeMap::new(), parent, places: reader::Places::default() }
    }

    /// The time of a change: later than every one before.
    fn now(&mut self) -> Time {
        self.clock = Time(self.clock.0.saturating_add(1));
        self.clock
    }
    /// A new moment starts.
    pub fn tick(&mut self) {
        self.clock = Time(self.clock.0.saturating_add(1).next_multiple_of(SECOND.unsigned_abs()));
    }
    /// Whether the time of access of something read is still to be written: macOS can do that by
    /// itself at any moment, so what the next one shows is not certain.
    pub fn is_unsettled(&self) -> bool {
        self.nodes.iter().any(|(_, node)| node.read)
    }
    /// The system with every time as before the case: what is left when two are compared for all
    /// else.
    pub fn without_times(&self) -> System {
        let mut plain = self.clone();
        plain.clock = START;
        for pipe in &mut plain.pipes {
            (pipe.made, pipe.read, pipe.written) = (BEFORE, BEFORE, BEFORE);
        }
        for node in std::iter::once(&mut plain.nodes.root).chain(&mut plain.nodes.others) {
            node.times = Times { accessed: BEFORE, modified: BEFORE, changed: BEFORE, created: BEFORE };
            node.read = false;
        }
        plain
    }
    /// The clock.
    pub fn clock(&self) -> Time {
        self.clock
    }
    /// Something about these nodes changed.
    fn changed(&mut self, ids: &[NodeId]) {
        ids.iter().for_each(|&id| self.look(id));
        let now = self.now();
        for &id in ids {
            self.nodes.get_mut(id).times.changed = now;
        }
    }
    /// What these nodes hold changed.
    fn modified(&mut self, ids: &[NodeId]) {
        self.changed(ids);
        for &id in ids {
            let times = &mut self.nodes.get_mut(id).times;
            times.modified = times.changed;
        }
    }
    /// A node was read. Its time of access is only renewed when it is older than the last change.
    fn accessed(&mut self, id: NodeId) {
        let node = self.nodes.get_mut(id);
        node.read |= node.times.accessed < node.times.modified;
    }
    /// The time of access of what was read is written at the next look at the node's times, at the
    /// next change of it or at the last close of a description of it, whichever comes first, as
    /// the time of that. (macOS also writes it by itself when it saves the node, at no set moment.)
    fn look(&mut self, id: NodeId) {
        if self.node(id).read {
            let now = self.now();
            let node = self.nodes.get_mut(id);
            node.times.accessed = now;
            node.read = false;
        }
    }

    fn node(&self, id: NodeId) -> &Node {
        self.nodes.get(id)
    }
    fn permits(&self, id: NodeId, want: u16) -> Answer<()> {
        // (every node belongs to the process's user)
        if owner_may(self.node(id).mode, want) { Ok(()) } else { Err(Errno::Acces) }
    }
    fn entries(&self, id: NodeId) -> Answer<(&BTreeMap<Name, Held>, NodeId)> {
        match &self.node(id).body {
            Body::Directory { entries, parent, .. } => Ok((entries, *parent)),
            Body::File(_) | Body::Link(_) => Err(Errno::NotDir),
        }
    }
    fn is_directory(&self, id: NodeId) -> bool {
        matches!(self.node(id).body, Body::Directory { .. })
    }
    fn enter(&mut self, parent: NodeId, spelled: &str, node: NodeId) {
        if let Body::Directory { entries, .. } = &mut self.nodes.get_mut(parent).body {
            entries.insert(Name::new(spelled), Held { spelled: spelled.to_owned(), node });
        }
    }
    fn remove(&mut self, parent: NodeId, spelled: &str) {
        if let Body::Directory { entries, .. } = &mut self.nodes.get_mut(parent).body {
            entries.remove(&Name::new(spelled));
        }
    }

    /// Follow a name. A symbolic link in the last component is followed when `follow` is set or
    /// a slash comes after it.
    fn find(&self, path: &str, follow: bool) -> Answer<Found> {
        if path.is_empty() {
            return Err(Errno::NoEnt);
        }
        let mut at = self.current;
        // the components still to walk, the next one last; whether a slash came after each
        let split = |p: &str| -> Vec<(String, bool)> {
            let mut parts: Vec<(String, bool)> = Vec::new();
            for piece in p.split_inclusive('/') {
                let (name, slash) = piece.strip_suffix('/').map_or((piece, false), |n| (n, true));
                if !name.is_empty() {
                    parts.push((name.to_owned(), slash));
                }
            }
            parts.reverse();
            parts
        };
        let mut rest = split(path);
        let mut links = 0;
        while let Some((name, slash)) = rest.pop() {
            let is_last = rest.is_empty();
            let (entries, parent) = self.entries(at)?;
            self.permits(at, SEARCH)?;
            let (last, node) = match name.as_str() {
                "." => (Last::Dots { up: false }, Some(at)),
                ".." => (Last::Dots { up: true }, Some(parent)),
                _ => {
                    let node = entries.get(&Name::new(&name)).map(|held| held.node);
                    (Last::Named(name), node)
                }
            };
            let Some(id) = node else {
                return if is_last { Ok(Found { parent: at, last, node: None, slash }) } else { Err(Errno::NoEnt) };
            };
            if let Body::Link(to) = &self.node(id).body
                && (!is_last || slash || follow)
            {
                links = Some(links).filter(|&n: &usize| n < SYMLINKS_MAX).and_then(|n| n.checked_add(1)).ok_or(Errno::Loop)?;
                if to.is_empty() {
                    return Err(Errno::NoEnt);
                }
                let mut target = split(to);
                if let Some(end) = target.first_mut() {
                    end.1 |= slash;
                }
                rest.append(&mut target);
                continue;
            }
            if is_last {
                if slash && !self.is_directory(id) {
                    return Err(Errno::NotDir);
                }
                return Ok(Found { parent: at, last, node: Some(id), slash });
            }
            at = id;
        }
        Err(Errno::NoEnt)
    }
    fn existing(&self, path: &str, follow: bool) -> Answer<NodeId> {
        self.find(path, follow)?.node.ok_or(Errno::NoEnt)
    }

    /// Put a new node where a name led to nothing.
    fn create(&mut self, at: &Found, body: Body, mode: u16) -> Answer<NodeId> {
        let Last::Named(name) = &at.last else { return Err(Errno::Exist) };
        if self.node(at.parent).names == 0 {
            return Err(Errno::NoEnt);
        }
        self.permits(at.parent, WRITE)?;
        self.modified(&[at.parent]);
        let id = self.nodes.add(Node::new(body, mode, self.clock));
        self.enter(at.parent, name, id);
        Ok(id)
    }

    /// The lowest free descriptor from a number on.
    fn lowest(&self, from: usize) -> Answer<usize> {
        (from.max(3)..OPEN_MAX).find(|n| !self.descriptors.contains_key(n)).ok_or(Errno::MFile)
    }
    /// Open `target` at the descriptor `fd`, which is free.
    fn describe(&mut self, fd: usize, target: Target, flags: u32) {
        let description = DescriptionId(self.descriptions.len());
        self.descriptions.push(Description { target, offset: 0, flags: flags & !flag::CLOEXEC, holders: 1 });
        self.descriptors.insert(fd, Descriptor { description, close_on_exec: flags & flag::CLOEXEC != 0 });
    }
    fn descriptor(&self, fd: i64) -> Answer<Descriptor> {
        usize::try_from(fd).ok().and_then(|fd| self.descriptors.get(&fd)).copied().ok_or(Errno::BadF)
    }
    fn description(&mut self, fd: i64) -> Answer<&mut Description> {
        let d = self.descriptor(fd)?;
        self.descriptions.get_mut(d.description.0).ok_or(Errno::BadF)
    }

    /// open(2)
    pub fn open(&mut self, path: &str, flags: u32, mode: u16) -> Answer<usize> {
        let write = flags & 3 != 0 || flags & flag::TRUNC != 0;
        if flags & 3 == 3 {
            return Err(Errno::Inval);
        }
        // (the descriptor is taken before the name is looked at)
        let fd = self.lowest(0)?;
        if flags & flag::CREAT != 0 && flags & flag::DIRECTORY != 0 {
            return Err(Errno::Inval);
        }
        let exclusive = flags & flag::CREAT != 0 && flags & flag::EXCL != 0;
        let found = self.find(path, flags & (flag::NOFOLLOW | flag::SYMLINK) == 0 && !exclusive)?;
        let mut shown = flags & (3 | flag::SETTABLE | flag::CLOEXEC);
        let node = match found.node {
            None if flags & flag::CREAT == 0 || found.slash => return Err(Errno::NoEnt),
            None => self.create(&found, Body::File(File::default()), mode & 0o777 & !self.mask)?,
            Some(_) if exclusive => return Err(Errno::Exist),
            Some(id) => {
                match self.node(id).body {
                    Body::Directory { .. } if write => return Err(Errno::IsDir),
                    Body::Directory { .. } => {}
                    Body::File(_) | Body::Link(_) if flags & flag::DIRECTORY != 0 => return Err(Errno::NotDir),
                    // (without O_SYMLINK and O_NOFOLLOW it would have been followed)
                    Body::Link(_) if flags & flag::NOFOLLOW != 0 => return Err(Errno::Loop),
                    Body::File(_) | Body::Link(_) => {}
                }
                let read = if flags & 3 == flag::WRITE_ONLY { 0 } else { READ };
                self.permits(id, read | if write { WRITE } else { 0 })?;
                if flags & flag::TRUNC != 0 {
                    shown |= flag::WAS_WRITTEN;
                    self.resize(id, 0)?;
                }
                id
            }
        };
        self.describe(fd, Target::Node(node), shown);
        Ok(fd)
    }

    /// close(2)
    pub fn close(&mut self, fd: i64) -> Answer<()> {
        let description = self.description(fd)?;
        description.holders = description.holders.saturating_sub(1);
        if let (0, Target::Node(id)) = (description.holders, description.target) {
            self.look(id);
        }
        self.descriptors.retain(|&n, _| usize::try_from(fd) != Ok(n));
        Ok(())
    }

    fn content(&self, target: Target) -> Answer<&[u8]> {
        match target {
            Target::Node(id) => match &self.node(id).body {
                Body::File(file) => Ok(&file.bytes),
                Body::Directory { .. } => Err(Errno::IsDir),
                Body::Link(_) => Err(Errno::Perm),
            },
            Target::PipeRead(p) | Target::PipeWrite(p) => self.pipes.get(p).map(|pipe| pipe.bytes.as_slice()).ok_or(Errno::BadF),
        }
    }
    fn at(&self, target: Target, offset: i64, count: usize) -> Answer<Vec<u8>> {
        let from = usize::try_from(offset).unwrap_or(usize::MAX);
        Ok(self.content(target)?.iter().skip(from).take(count).copied().collect())
    }
    fn put(&mut self, target: Target, offset: i64, bytes: &[u8]) -> Answer<()> {
        self.content(target)?;
        let from = usize::try_from(offset).ok().ok_or(Errno::Inval)?;
        if let (Target::Node(id), false) = (target, bytes.is_empty()) {
            if let Body::File(file) = &mut self.nodes.get_mut(id).body {
                file.write(from, bytes)?;
            }
            self.keep_pages(id);
            self.modified(&[id]);
        }
        Ok(())
    }
    /// The time of access of what was read: at its end as well, unless no byte was asked for.
    fn read_from(&mut self, target: Target, count: usize) {
        if let (Target::Node(id), 1..) = (target, count) {
            self.accessed(id);
        }
    }

    /// read(2)
    pub fn read(&mut self, fd: i64, count: usize) -> Answer<Vec<u8>> {
        let d = self.description(fd)?.clone();
        if !d.readable() {
            return Err(Errno::BadF);
        }
        if let Target::PipeRead(p) = d.target {
            let writers = self.descriptions.iter().any(|w| w.target == Target::PipeWrite(p) && w.holders > 0);
            let now = self.now();
            let pipe = self.pipes.get_mut(p).ok_or(Errno::BadF)?;
            // (also when nothing is there)
            pipe.read = now;
            if pipe.bytes.is_empty() && count > 0 && let Some(part) = pipe.later.pop_front() {
                pipe.bytes = part;
            }
            if pipe.bytes.is_empty() && writers && count > 0 {
                return Err(Errno::Again);
            }
            return Ok(pipe.bytes.drain(..count.min(pipe.bytes.len())).collect());
        }
        let got = self.at(d.target, d.offset, count)?;
        self.description(fd)?.offset = d.offset.checked_add(distance(got.len())).ok_or(Errno::Overflow)?;
        self.read_from(d.target, count);
        Ok(got)
    }

    /// write(2)
    pub fn write(&mut self, fd: i64, bytes: &[u8]) -> Answer<usize> {
        let d = self.description(fd)?.clone();
        if !d.writable() {
            return Err(Errno::BadF);
        }
        if let Target::PipeWrite(p) = d.target {
            let now = self.now();
            let pipe = self.pipes.get_mut(p).ok_or(Errno::BadF)?;
            pipe.bytes.extend_from_slice(bytes);
            pipe.written = now;
        } else {
            let end = distance(self.content(d.target)?.len());
            let from = if d.flags & flag::APPEND != 0 && !bytes.is_empty() { end } else { d.offset };
            self.put(d.target, from, bytes)?;
            self.description(fd)?.offset = from.checked_add(distance(bytes.len())).ok_or(Errno::Overflow)?;
        }
        if !bytes.is_empty() {
            self.description(fd)?.flags |= flag::WAS_WRITTEN;
        }
        Ok(bytes.len())
    }

    /// pread(2)
    pub fn pread(&mut self, fd: i64, count: usize, offset: i64) -> Answer<Vec<u8>> {
        let d = self.description(fd)?.clone();
        if !d.readable() {
            return Err(Errno::BadF);
        }
        if !matches!(d.target, Target::Node(_)) {
            return Err(Errno::SPipe);
        }
        if offset < 0 {
            return Err(Errno::Inval);
        }
        let got = self.at(d.target, offset, count)?;
        self.read_from(d.target, count);
        Ok(got)
    }

    /// pwrite(2)
    pub fn pwrite(&mut self, fd: i64, bytes: &[u8], offset: i64) -> Answer<usize> {
        if offset == -1 {
            return Err(Errno::Inval);
        }
        let d = self.description(fd)?.clone();
        if !d.writable() {
            return Err(Errno::BadF);
        }
        if !matches!(d.target, Target::Node(_)) {
            return Err(Errno::SPipe);
        }
        self.put(d.target, offset, bytes)?;
        self.description(fd)?.flags |= flag::WAS_WRITTEN;
        Ok(bytes.len())
    }

    /// lseek(2)
    pub fn lseek(&mut self, fd: i64, offset: i64, whence: i64) -> Answer<i64> {
        let d = self.description(fd)?.clone();
        let Target::Node(id) = d.target else { return Err(Errno::SPipe) };
        let size = i64::try_from(self.show(id).size).ok().ok_or(Errno::Overflow)?;
        let holes = if self.is_directory(id) { None } else { Some(size) };
        let to = sought(d.offset, size, holes, offset, whence)?;
        self.description(fd)?.offset = to;
        Ok(to)
    }

    fn resize(&mut self, id: NodeId, size: i64) -> Answer<()> {
        let size = usize::try_from(size).ok().ok_or(Errno::Inval)?;
        if let Body::File(file) = &mut self.nodes.get_mut(id).body {
            file.resize(size);
            self.keep_pages(id);
            self.modified(&[id]);
        }
        Ok(())
    }
    /// truncate(2)
    pub fn truncate(&mut self, path: &str, size: i64) -> Answer<()> {
        if size < 0 {
            return Err(Errno::Inval);
        }
        let id = self.existing(path, true)?;
        if self.is_directory(id) {
            return Err(Errno::IsDir);
        }
        self.permits(id, WRITE)?;
        self.resize(id, size)
    }
    /// ftruncate(2)
    pub fn ftruncate(&mut self, fd: i64, size: i64) -> Answer<()> {
        if size < 0 {
            return Err(Errno::Inval);
        }
        let d = self.description(fd)?.clone();
        let Target::Node(id) = d.target else { return Err(Errno::Inval) };
        if !d.writable() || !matches!(self.node(id).body, Body::File(_)) {
            return Err(Errno::Inval);
        }
        self.resize(id, size)
    }

    fn show(&self, id: NodeId) -> Stat {
        let node = self.node(id);
        let (kind, links) = match &node.body {
            Body::File(_) => (0o100_000, u64::from(node.names)),
            Body::Link(_) => (0o120_000, u64::from(node.names)),
            Body::Directory { entries, .. } => (0o040_000, length(entries.len()).saturating_add(2)),
        };
        let (size, blocks) = match &node.body {
            Body::File(file) => (length(file.bytes.len()), length(file.blocks.len()).saturating_mul(8)),
            Body::Link(to) => (length(to.len()), 0),
            Body::Directory { .. } => (links.saturating_mul(32), 0),
        };
        Stat { mode: kind | node.mode, links, size, blocks }
    }
    /// stat(2) and lstat(2)
    pub fn stat(&mut self, path: &str, follow: bool) -> Answer<Stat> {
        let id = self.existing(path, follow)?;
        self.look(id);
        Ok(self.show(id))
    }
    /// The times lstat(2) shows.
    pub fn times(&mut self, path: &str) -> Answer<Times> {
        let id = self.existing(path, false)?;
        self.look(id);
        Ok(self.node(id).times)
    }
    /// fstat(2)
    pub fn fstat(&mut self, fd: i64) -> Answer<Stat> {
        match self.description(fd)?.target {
            Target::Node(id) => {
                self.look(id);
                Ok(self.show(id))
            }
            pipe @ (Target::PipeRead(_) | Target::PipeWrite(_)) => Ok(Stat { mode: 0o010_660, links: 0, size: length(self.content(pipe)?.len()), blocks: 0 }),
        }
    }
    /// utimes(2), with the times given, or the present one
    pub fn utimes(&mut self, path: &str, to: Option<[i64; 4]>) -> Answer<()> {
        let id = self.existing(path, true)?;
        self.set_times(id, to)
    }
    fn set_times(&mut self, id: NodeId, to: Option<[i64; 4]>) -> Answer<()> {
        let set = match to {
            Some([a, a_micro, m, m_micro]) => Some((Time::of(a, a_micro), Time::of(m, m_micro))),
            None => None,
        };
        let now = self.now();
        let (accessed, modified) = set.unwrap_or((now, now));
        let node = self.nodes.get_mut(id);
        node.read = false;
        // (what was changed before it was made was made then)
        let created = node.times.created.min(modified);
        node.times = Times { accessed, modified, changed: now, created };
        Ok(())
    }

    /// dup(2), and fcntl's F_DUPFD from a lowest number on
    pub fn dup(&mut self, fd: i64, from: i64, close_on_exec: bool) -> Answer<usize> {
        let d = self.descriptor(fd)?;
        let from = usize::try_from(from).ok().filter(|&n| n < OPEN_MAX).ok_or(Errno::Inval)?;
        let to = self.lowest(from)?;
        self.share(d, to, close_on_exec);
        Ok(to)
    }
    fn share(&mut self, d: Descriptor, to: usize, close_on_exec: bool) {
        if let Some(description) = self.descriptions.get_mut(d.description.0) {
            description.holders = description.holders.saturating_add(1);
        }
        self.descriptors.insert(to, Descriptor { description: d.description, close_on_exec });
    }
    /// dup2(2)
    pub fn dup2(&mut self, fd: i64, to: i64) -> Answer<usize> {
        let d = self.descriptor(fd)?;
        let number = usize::try_from(to).ok().filter(|&n| n < OPEN_MAX).ok_or(Errno::BadF)?;
        if fd != to {
            if self.descriptors.contains_key(&number) {
                self.close(to)?;
            }
            self.share(d, number, false);
        }
        Ok(number)
    }
    /// fcntl(2)
    pub fn fcntl(&mut self, fd: i64, command: i64, value: i64) -> Answer<i64> {
        let d = self.descriptor(fd)?;
        match command {
            0 | 67 => Ok(distance(self.dup(fd, value, command == 67)?)),
            1 => Ok(i64::from(d.close_on_exec)),
            2 => {
                for (&n, d) in &mut self.descriptors {
                    if usize::try_from(fd) == Ok(n) {
                        d.close_on_exec = value & 1 != 0;
                    }
                }
                Ok(0)
            }
            3 => Ok(i64::from(self.description(fd)?.flags)),
            4 => {
                // (the value is an int)
                let [a, b, c, e, ..] = value.to_le_bytes();
                let d = self.description(fd)?;
                d.flags = with_settable(d.flags, u32::from_le_bytes([a, b, c, e]));
                Ok(0)
            }
            // (an unknown command goes to the file system; a pipe has none)
            _ => match self.description(fd)?.target {
                Target::Node(_) => Err(Errno::NotTty),
                Target::PipeRead(_) | Target::PipeWrite(_) => Err(Errno::BadF),
            },
        }
    }
    /// pipe(2): the ends for reading and for writing
    pub fn pipe(&mut self) -> Answer<(usize, usize)> {
        let read = self.lowest(0)?;
        let write = self.lowest(read.saturating_add(1))?;
        let p = self.pipes.len();
        let now = self.now();
        self.pipes.push(Pipe { bytes: Vec::new(), later: VecDeque::new(), made: now, read: now, written: now });
        self.describe(read, Target::PipeRead(p), 0);
        self.describe(write, Target::PipeWrite(p), flag::WRITE_ONLY);
        Ok((read, write))
    }

    /// The writer of standard input sends `part`: the first call makes the pipe at descriptor 0,
    /// with no descriptor of its other end (its writer is another process, which closes it).
    pub fn feed(&mut self, part: &[u8]) {
        let fed = self.descriptors.get(&0).map(|d| self.descriptions.get(d.description.0).map(|d| d.target));
        if let Some(Some(Target::PipeRead(p))) = fed {
            if let Some(pipe) = self.pipes.get_mut(p) {
                pipe.later.push_back(part.to_vec());
            }
        } else {
            let now = self.now();
            self.describe(0, Target::PipeRead(self.pipes.len()), 0);
            self.pipes.push(Pipe { bytes: part.to_vec(), later: VecDeque::new(), made: now, read: now, written: now });
        }
    }

    /// Standard output and standard error are the two descriptors of one pipe's write end, whose
    /// reader is another process.
    pub fn piped(&mut self) {
        let now = self.now();
        let pipe = self.pipes.len();
        self.pipes.push(Pipe { bytes: Vec::new(), later: VecDeque::new(), made: now, read: now, written: now });
        self.describe(1, Target::PipeWrite(pipe), flag::WRITE_ONLY);
        if let Some(&d) = self.descriptors.get(&1) {
            self.share(d, 2, false);
        }
    }

    /// ioctl(2) TIOCGETA: no descriptor of the cases is a terminal.
    pub fn isatty(&self, fd: i64) -> Answer<()> {
        self.descriptor(fd)?;
        Err(Errno::NotTty)
    }

    /// Whether the process's real user and group are its effective ones, it and its parent have
    /// numbers that differ and stay, and a file it makes is its effective user's: all of them do,
    /// for a program a user starts.
    pub fn who(&self) -> [bool; 7] {
        [true; 7]
    }

    /// umask(2): the mask before
    pub fn umask(&mut self, mask: u16) -> u16 {
        std::mem::replace(&mut self.mask, mask & 0o7777)
    }
    /// chdir(2)
    pub fn chdir(&mut self, path: &str) -> Answer<()> {
        let id = self.existing(path, true)?;
        self.entries(id)?;
        self.permits(id, SEARCH)?;
        self.current = id;
        Ok(())
    }
    /// chmod(2)
    pub fn chmod(&mut self, path: &str, mode: u16) -> Answer<()> {
        let id = self.existing(path, true)?;
        // (the files are of a group the user is not in: its set-group-ID bit is refused)
        if mode & 0o2000 != 0 {
            return Err(Errno::Perm);
        }
        self.nodes.get_mut(id).mode = mode & 0o7777;
        self.changed(&[id]);
        Ok(())
    }
    /// access(2)
    pub fn access(&self, path: &str, want: i64) -> Answer<()> {
        let id = self.existing(path, true)?;
        self.permits(id, u16::try_from(want & 7).ok().ok_or(Errno::Inval)?)
    }
    /// mkdir(2)
    pub fn mkdir(&mut self, path: &str, mode: u16) -> Answer<()> {
        let found = self.find(path, false)?;
        if found.node.is_some() {
            return Err(Errno::Exist);
        }
        self.create(&found, System::directory(found.parent), mode & 0o777 & !self.mask)?;
        Ok(())
    }
    /// symlink(2)
    pub fn symlink(&mut self, to: &str, path: &str) -> Answer<()> {
        let found = self.find(path, false)?;
        if found.node.is_some() {
            return Err(Errno::Exist);
        }
        if found.slash {
            return Err(Errno::NoEnt);
        }
        self.create(&found, Body::Link(to.to_owned()), 0o777 & !self.mask)?;
        Ok(())
    }
    /// readlink(2)
    pub fn readlink(&self, path: &str, count: usize) -> Answer<Vec<u8>> {
        match &self.node(self.existing(path, false)?).body {
            Body::Link(to) => Ok(to.bytes().take(count).collect()),
            Body::File(_) | Body::Directory { .. } => Err(Errno::Inval),
        }
    }
    /// link(2)
    pub fn link(&mut self, from: &str, path: &str) -> Answer<()> {
        let id = self.existing(from, true)?;
        if self.is_directory(id) {
            return Err(Errno::Perm);
        }
        let found = self.find(path, false)?;
        if found.node.is_some() {
            return Err(Errno::Exist);
        }
        if found.slash {
            return Err(Errno::NoEnt);
        }
        self.permits(found.parent, WRITE)?;
        if let Last::Named(name) = found.last {
            self.enter(found.parent, &name, id);
            let names = &mut self.nodes.get_mut(id).names;
            *names = names.saturating_add(1);
            self.modified(&[found.parent]);
            self.changed(&[id]);
        }
        Ok(())
    }
    /// unlink(2)
    pub fn unlink(&mut self, path: &str) -> Answer<()> {
        let found = self.find(path, false)?;
        let id = found.node.ok_or(Errno::NoEnt)?;
        let Last::Named(name) = found.last else { return Err(Errno::Perm) };
        if self.is_directory(id) {
            return Err(Errno::Perm);
        }
        self.permits(found.parent, WRITE)?;
        self.remove(found.parent, &name);
        let names = &mut self.nodes.get_mut(id).names;
        *names = names.saturating_sub(1);
        self.modified(&[found.parent]);
        self.changed(&[id]);
        Ok(())
    }
    /// rmdir(2)
    pub fn rmdir(&mut self, path: &str) -> Answer<()> {
        let found = self.find(path, false)?;
        let id = found.node.ok_or(Errno::NoEnt)?;
        let (entries, _) = self.entries(id)?;
        let empty = entries.is_empty();
        if found.last == (Last::Dots { up: false }) {
            return Err(Errno::Inval);
        }
        self.permits(found.parent, WRITE)?;
        // (what ".." names holds the directory it was reached from)
        let (Last::Named(name), true) = (found.last, empty) else {
            // (it was read to find that out)
            self.accessed(id);
            return Err(Errno::NotEmpty);
        };
        self.remove(found.parent, &name);
        self.nodes.get_mut(id).names = 0;
        self.modified(&[found.parent]);
        Ok(())
    }

    /// futimes(2)
    pub fn futimes(&mut self, fd: i64, to: [i64; 4]) -> Answer<()> {
        match self.description(fd)?.target {
            Target::Node(id) => self.set_times(id, Some(to)),
            Target::PipeRead(_) | Target::PipeWrite(_) => Err(Errno::Inval),
        }
    }
    /// The times fstat(2) shows.
    pub fn ftimes(&mut self, fd: i64) -> Answer<Times> {
        match self.description(fd)?.target {
            Target::Node(id) => {
                self.look(id);
                Ok(self.node(id).times)
            }
            Target::PipeRead(p) => {
                let pipe = self.pipes.get(p).ok_or(Errno::BadF)?;
                Ok(Times { accessed: pipe.read, modified: pipe.written, changed: pipe.written, created: Time(0) })
            }
            Target::PipeWrite(p) => {
                let pipe = self.pipes.get(p).ok_or(Errno::BadF)?;
                Ok(Times { accessed: pipe.made, modified: pipe.written, changed: pipe.written, created: Time(0) })
            }
        }
    }
    /// fsync(2)
    pub fn fsync(&mut self, fd: i64) -> Answer<()> {
        match self.description(fd)?.target {
            Target::Node(_) => Ok(()),
            Target::PipeRead(_) | Target::PipeWrite(_) => Err(Errno::Inval),
        }
    }

    /// what ".." names in a directory; anything else is its own
    fn parent(&self, id: NodeId) -> NodeId {
        self.entries(id).map_or(id, |(_, parent)| parent)
    }
    /// whether `id` is `top` or below it
    fn within(&self, mut id: NodeId, top: NodeId) -> bool {
        while id != top {
            match self.entries(id) {
                Ok((_, parent)) if parent != id => id = parent,
                _ => return false,
            }
        }
        true
    }

    /// rename(2)
    pub fn rename(&mut self, from: &str, to: &str) -> Answer<()> {
        let source = self.find(from, false)?;
        let id = source.node.ok_or(Errno::NoEnt)?;
        let target = self.find(to, false)?;
        let directory = self.is_directory(id);
        let (Last::Named(old), Last::Named(new)) = (&source.last, &target.last) else { return Err(Errno::Inval) };
        if target.node.is_none() && target.slash && !directory {
            return Err(Errno::NoEnt);
        }
        if let Some(over) = target.node {
            match (directory, self.is_directory(over)) {
                (true, false) => return Err(Errno::NotDir),
                (false, true) => return Err(Errno::IsDir),
                (true, true) | (false, false) => {}
            }
        }
        // (the parent and its parent are looked at before the rights, the rest of the way up by
        // the volume after them)
        if directory && (target.parent == id || self.parent(target.parent) == id) {
            return Err(Errno::Inval);
        }
        self.permits(source.parent, WRITE)?;
        // A directory that is replaced is asked for the right itself, its parent is not. (One
        // that holds the source is not moved into: it is not empty.)
        let replaced = target.node.filter(|&over| self.is_directory(over));
        let into = replaced.unwrap_or(target.parent);
        if into != source.parent {
            if directory {
                // (its ".." changes)
                self.permits(id, WRITE)?;
            }
            self.permits(into, WRITE)?;
        }
        if directory && self.within(target.parent, id) {
            return Err(Errno::Inval);
        }
        if let Some(over) = target.node {
            // (to another spelling of the same name in the same directory it is a change)
            if over == id && (source.parent != target.parent || old == new || Name::new(old) != Name::new(new)) {
                return Ok(());
            }
        }
        if let Some(over) = target.node.filter(|&over| over != id) {
            if self.entries(over).is_ok_and(|(entries, _)| !entries.is_empty()) {
                return Err(Errno::NotEmpty);
            }
            let names = &mut self.nodes.get_mut(over).names;
            *names = names.saturating_sub(1);
            self.changed(&[over]);
        }
        self.remove(source.parent, old);
        self.enter(target.parent, new, id);
        self.modified(&[source.parent, target.parent]);
        self.changed(&[id]);
        if let Body::Directory { parent, .. } = &mut self.nodes.get_mut(id).body {
            *parent = target.parent;
        }
        Ok(())
    }

    /// What must hold between the parts after every call; the first thing that does not.
    pub fn audit(&self) -> Result<(), String> {
        let mut names = BTreeMap::from([(ROOT, 1_u16)]);
        for (id, node) in self.nodes.iter() {
            let at = id.0;
            let Body::Directory { entries, parent, .. } = &node.body else { continue };
            if node.names == 0 && !entries.is_empty() {
                return Err(format!("the removed directory {at} has entries"));
            }
            if node.names > 0 && !self.within(id, ROOT) {
                return Err(format!("the directory {at} is not below the root"));
            }
            if node.names > 0 && id != ROOT && !self.entries(*parent).is_ok_and(|(e, _)| e.values().any(|held| held.node == id)) {
                return Err(format!("the parent of the directory {at} does not hold it"));
            }
            for held in entries.values() {
                let count = names.entry(held.node).or_default();
                *count = count.saturating_add(1);
            }
        }
        for (id, node) in self.nodes.iter() {
            let held = names.get(&id).copied().unwrap_or(0);
            if node.names != held {
                return Err(format!("the node {} counts {} names and has {held}", id.0, node.names));
            }
            if node.times.created > node.times.modified || node.times.changed > self.clock {
                return Err(format!("the node {} was changed before it was made, or is yet to be: {:?}", id.0, node.times));
            }
            if let Body::File(File { bytes, blocks, .. }) = &node.body
                && blocks.last().is_some_and(|&last| last >= bytes.len().div_ceil(BLOCK))
            {
                return Err(format!("the file {} has a block after its end", id.0));
            }
        }
        for (at, d) in self.descriptions.iter().enumerate() {
            let holders = self.descriptors.values().filter(|n| n.description.0 == at).count();
            if d.holders != holders {
                return Err(format!("the description {at} counts {} holders and has {holders}", d.holders));
            }
            if d.offset < 0 {
                return Err(format!("the description {at} is at {}", d.offset));
            }
        }
        Ok(())
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    /// F_SETFL changes the settable bits alone, and sets those of its value unless the value
    /// ends in O_ACCMODE.
    #[kani::proof]
    fn setfl_keeps_the_access_mode() {
        let (flags, value): (u32, u32) = (kani::any(), kani::any());
        let after = with_settable(flags, value);
        assert_eq!(after & !flag::SETTABLE, flags & !flag::SETTABLE);
        if value & 3 != 3 {
            assert_eq!(after & flag::SETTABLE, value & flag::SETTABLE);
        }
    }

    /// lseek never leaves an offset below 0, and fails with EOVERFLOW exactly when the sum has
    /// no 64-bit value.
    #[kani::proof]
    fn seek_is_never_negative() {
        let (from, size, offset, whence): (i64, i64, i64, i64) = (kani::any(), kani::any(), kani::any(), kani::any());
        kani::assume(from >= 0 && size >= 0);
        let hole = if kani::any() { Some(size) } else { None };
        let base = match whence { 1 => i128::from(from), 2 => i128::from(size), _ => 0 };
        let sum = base + i128::from(offset);
        match sought(from, size, hole, offset, whence) {
            Ok(to) => {
                assert!(to >= 0);
                assert!((0..=4).contains(&whence));
                if whence <= 2 {
                    assert_eq!(i128::from(to), sum);
                } else {
                    assert!(to >= offset && to <= size);
                }
            }
            Err(Errno::Overflow) => assert!(sum > i128::from(i64::MAX)),
            Err(Errno::NxIo) => assert!(whence == 3 || whence == 4),
            Err(why) => assert!(why == Errno::Inval && (sum < 0 || !(0..=4).contains(&whence))),
        }
    }

    /// Asking for two rights is asking for each, and the group's and others' bits give none.
    #[kani::proof]
    fn rights_are_the_owners() {
        let (mode, a, b): (u16, u16, u16) = (kani::any(), kani::any(), kani::any());
        kani::assume(a <= 7 && b <= 7);
        assert_eq!(owner_may(mode, a | b), owner_may(mode, a) && owner_may(mode, b));
        assert_eq!(owner_may(mode, a), owner_may(mode & 0o700, a));
    }
}
