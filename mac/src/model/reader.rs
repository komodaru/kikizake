//! Reading a directory: getdirentries64(2).
use super::*;

/// The position at which nothing is left.
const END: i64 = 0x7FFF_FFFF;
/// A position with one of these bits is none a directory gives.
const FAR: i64 = 1 << 62;
/// "." and ".." are the first two entries.
const DOTS: i64 = 2;
/// A buffer this long ends in four bytes of flags (xnu bsd/sys/dirent_private.h,
/// GETDIRENTRIES64_EXTENDED_BUFSIZE).
const EXTENDED: usize = 1024;

/// One entry, as struct dirent has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// d_reclen
    pub length: usize,
    /// d_type
    pub kind: u8,
    /// d_name
    pub name: String,
}

/// What a call gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List {
    /// where the call started to read
    pub position: i64,
    /// the entries
    pub entries: Vec<Entry>,
    /// for a long buffer, whether nothing is left (GETDIRENTRIES64_EOF)
    pub end: Option<bool>,
}

/// The places readers of a directory stopped at. A position is the number of the stop above the
/// number of entries before it, and the reader goes on after the name it had come to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Places {
    stops: i64,
    after: BTreeMap<i64, Name>,
}

impl Places {
    fn stop(&mut self, count: i64, name: Option<Name>) -> i64 {
        self.stops = self.stops.saturating_add(1);
        let position = self.stops << 32 | count;
        if let Some(name) = name {
            self.after.insert(position, name);
        }
        position
    }
}

/// d_reclen: 21 bytes come before the name and at least 4 after it, and the next entry is aligned.
fn record(name: &str) -> usize {
    name.len().saturating_add(25).next_multiple_of(8)
}

impl System {
    fn kind(&self, id: NodeId) -> u8 {
        match self.node(id).body {
            Body::Directory { .. } => 4,
            Body::File(_) => 8,
            Body::Link(_) => 10,
        }
    }

    /// A look at each name of a list, by fstatat(2) from the directory it is of.
    pub fn look_through(&mut self, fd: i64, list: &List) -> Answer<()> {
        let Target::Node(id) = self.description(fd)?.target else { return Err(Errno::NotDir) };
        self.permits(id, SEARCH)?;
        for entry in &list.entries {
            let node = match entry.name.as_str() {
                "." => id,
                ".." => self.parent(id),
                name => self.entries(id)?.0.get(&Name::new(name)).ok_or(Errno::NoEnt)?.node,
            };
            self.look(node);
        }
        Ok(())
    }

    /// getdirentries64(2)
    pub fn list(&mut self, fd: i64, size: usize) -> Answer<List> {
        let d = self.description(fd)?.clone();
        let Target::Node(id) = d.target else { return Err(Errno::NotSup) };
        let Body::Directory { entries, places, .. } = &self.node(id).body else { return Err(Errno::Inval) };
        let position = d.offset;
        let mut left = if size < EXTENDED { size } else { size.saturating_sub(4) };
        let mut count = position & i64::from(u32::MAX);
        let mut listed = Vec::new();
        if size == 0 {
            return Err(Errno::Inval);
        }
        if position & FAR != 0 {
            return Err(Errno::Again);
        }
        if position == 0 && self.node(id).names > 0 {
            listed.extend([".", ".."].map(|name| Entry { length: record(name), kind: 4, name: name.to_owned() }));
            left = left.checked_sub(64).ok_or(Errno::Inval)?;
        }
        count = count.max(DOTS);
        // from the name it stopped after, or by the number of names before
        let skipped = usize::try_from(count.saturating_sub(DOTS)).unwrap_or(usize::MAX);
        let mut rest: Vec<(&Name, &Held)> = match places.after.get(&position) {
            Some(after) => entries.iter().filter(|(name, _)| *name > after).collect(),
            None => entries.iter().skip(skipped).collect(),
        };
        rest.reverse();
        let mut last = places.after.get(&position).cloned();
        while let Some((name, held)) = rest.pop() {
            let length = record(&held.spelled);
            let Some(after) = left.checked_sub(length) else {
                rest.push((name, held));
                break;
            };
            left = after;
            count = count.saturating_add(1);
            last = Some(name.clone());
            listed.push(Entry { length, kind: self.kind(held.node), name: held.spelled.clone() });
        }
        let end = rest.is_empty();
        let to = match &mut self.nodes.get_mut(id).body {
            Body::Directory { places, .. } if !end => places.stop(count, last),
            Body::Directory { .. } | Body::File(_) | Body::Link(_) => END,
        };
        self.description(fd)?.offset = to;
        if !listed.is_empty() {
            self.accessed(id);
        }
        Ok(List { position, entries: listed, end: (size >= EXTENDED).then_some(end) })
    }
}
