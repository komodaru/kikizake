//! What the deserializers read out of a root signature's blob: the DXBC container's checks, the
//! RTS0 part's offsets, and its description at each version (measured, golden d3d12root-*).
use super::rootcheck::{upgraded, upgraded_descriptor};
use super::rootsig::{checksum, DescKind, Param, Range, Sampler, Version};
use crate::spec::{clause, hit};

/// a root signature read back
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    pub version: Version,
    pub flags: u32,
    pub params: Vec<Param>,
    pub samplers: Vec<Sampler>,
}

/// why there is no root signature
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    /// the deserializers answer E_INVALIDARG
    Refused,
    /// an offset wraps to before the zeros the executor puts in front of a blob: what is there is
    /// the process's
    Before,
}

/// the bytes of zeros before a blob (runner/d3d12root.c BEFORE)
const ZEROS_BEFORE: i64 = 0x1_0000;

/// the process's address size: what an offset past the part wraps at
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wide {
    X86,
    X64,
}

impl Wide {
    /// whether len bytes at an offset end by size. The addresses are compared, so in a 32-bit
    /// process an end past 2^32 comes round, and one short of it lies before the part: how far
    /// before still counts depends on the blob's address, below 2^31 - 2^16, and is not known
    /// past the zeros
    fn holds(self, at: u32, len: u64, size: u32) -> Result<bool, Unread> {
        let end = u64::from(at).saturating_add(len);
        match self {
            Wide::X64 => Ok(end <= u64::from(size)),
            Wide::X86 => match end & 0xffff_ffff {
                0x8001_0000..=0xfffe_ffff => Err(Unread::Before),
                end => Ok(end <= u64::from(size) || end > 0xfffe_ffff),
            },
        }
    }

    /// where a part of size bytes at a base ends in a container. Offsets are 32-bit numbers: a
    /// 32-bit process refuses an end from 2^32 on; a 64-bit one lets the last byte's come round,
    /// and so refuses an end at 2^32 only
    fn end(self, base: u32, size: u32) -> Option<u32> {
        match self {
            Wide::X64 => Some(base.wrapping_add(size)).filter(|end| *end != 0),
            Wide::X86 => base.checked_add(size),
        }
    }
}

/// a blob and the place of a part in it
#[derive(Clone, Copy)]
struct Part<'a> {
    blob: &'a [u8],
    base: u32,
    size: u32,
    wide: Wide,
}

/// the word at a place counted from the blob's start, zeros around the blob
fn word(blob: &[u8], at: i64) -> Option<u32> {
    if at < -ZEROS_BEFORE {
        return None;
    }
    let mut bytes = [0; 4];
    for (k, b) in (at..).zip(&mut bytes) {
        *b = usize::try_from(k).ok().and_then(|k| blob.get(k)).copied().unwrap_or(0);
    }
    Some(u32::from_le_bytes(bytes))
}

impl Part<'_> {
    fn word(&self, at: u32) -> Result<u32, Unread> {
        let at = match self.wide {
            // (in 32-bit addresses an offset of 2^32 - 1 is one byte before the part)
            Wide::X86 => i64::from(self.base.wrapping_add(at).cast_signed()),
            Wide::X64 => i64::from(self.base).saturating_add(i64::from(at)),
        };
        word(self.blob, at).ok_or(Unread::Before)
    }

    fn words<const N: usize>(&self, at: u32) -> Result<[u32; N], Unread> {
        let mut words = [0; N];
        for (k, w) in (0u32..).zip(&mut words) {
            *w = self.word(at.wrapping_add(k.wrapping_mul(4)))?;
        }
        Ok(words)
    }

    /// the offsets of n things of each bytes at an offset, refused where they do not fit
    fn rows(&self, at: u32, n: u32, each: u32) -> Result<impl Iterator<Item = u32>, Unread> {
        n.checked_mul(each).ok_or(Unread::Refused)?;
        let fits = self.wide.holds(at, u64::from(n).saturating_mul(u64::from(each)), self.size)?;
        if fits { Ok((0..n).map(move |k| at.wrapping_add(k.wrapping_mul(each)))) } else { Err(Unread::Refused) }
    }
}

/// whether the parameter headers of a container's one part (at 36) lie outside it: Windows reads
/// them all the same and faults, so the executor calls the line bad
pub fn faults(blob: &[u8], wide: Wide) -> bool {
    let Some((head, _)) = blob.split_first_chunk::<68>() else { return false };
    let at = |k: i64| word(head, k.saturating_mul(4)).unwrap_or(0);
    let (size, n) = (at(10), at(12));
    let named = at(8) == 36 && at(9).to_le_bytes() == *b"RTS0" && size >= 24 && n != 0;
    named && (n > 1000 || wide.holds(at(13), u64::from(n).saturating_mul(12), size) == Ok(false))
}

/// the first RTS0 part of a container: magic, version 1, its size, a checksum that agrees (or
/// one of sixteen equal bytes 0, 1 or 2, which none looks at), the parts one after another from
/// the end of their offsets, the last ending at most a byte past the container
fn part(blob: &[u8], wide: Wide) -> Result<Part<'_>, Unread> {
    hit(clause::D3D12_ROOTSIG_CONTAINER);
    let total = u32::try_from(blob.len()).ok().ok_or(Unread::Refused)?;
    let whole = Part { blob, base: 0, size: total, wide };
    let [magic, sum @ .., one, size, n] = whole.words::<8>(0)?;
    if total < 32 || magic.to_le_bytes() != *b"DXBC" || one != 1 || size != total {
        return Err(Unread::Refused);
    }
    let unsummed = [0, 0x0101_0101, 0x0202_0202].iter().any(|w| sum == [*w; 4]);
    if !unsummed && blob.get(20..).map(checksum) != Some(sum) {
        return Err(Unread::Refused);
    }
    let mut end = n.checked_mul(4).and_then(|n| n.checked_add(32)).filter(|end| *end <= total).ok_or(Unread::Refused)?;
    let mut found = None;
    for at in whole.rows(32, n, 4)? {
        let base = end.checked_add(8).filter(|base| *base <= total).ok_or(Unread::Refused)?;
        if whole.word(at)? != end {
            return Err(Unread::Refused);
        }
        let [tag, size] = whole.words(end)?;
        end = wide.end(base, size).filter(|end| *end <= total.saturating_add(1)).ok_or(Unread::Refused)?;
        if tag.to_le_bytes() == *b"RTS0" {
            found = found.or(Some(Part { blob, base, size, wide }));
        }
    }
    found.ok_or(Unread::Refused)
}

/// the root signature in a blob. Offsets are checked and values are not; the root flags lose
/// their top bit
pub fn read(blob: &[u8], wide: Wide) -> Result<Root, Unread> {
    let part = part(blob, wide)?;
    hit(clause::D3D12_ROOTSIG_READ);
    if part.size < 24 {
        return Err(Unread::Refused);
    }
    let [number, n, heads, samplers, sampler_at, flags] = part.words(0)?;
    let version = Version::of(number).ok_or(Unread::Refused)?;
    let mut params = Vec::new();
    for at in part.rows(heads, n, 12)? {
        let [ty, vis, payload] = part.words(at)?;
        params.push(param(&part, version, ty, vis, payload)?);
    }
    let mut found = Vec::new();
    for at in part.rows(sampler_at, samplers, if version.sampler_flagged() { 56 } else { 52 })? {
        let flags = if version.sampler_flagged() { part.word(at.wrapping_add(52))? } else { 0 };
        found.push(Sampler::of(part.words(at)?, flags));
    }
    Ok(Root { version, flags: flags & 0x7fff_ffff, params, samplers: found })
}

fn param(part: &Part, version: Version, ty: u32, vis: u32, at: u32) -> Result<Param, Unread> {
    let len = match ty {
        0 => 8,
        1 => 12,
        _ if version.flagged() => 12,
        _ => 8,
    };
    if !part.wide.holds(at, len, part.size)? {
        return Err(Unread::Refused);
    }
    let kind = match ty {
        0 => return Ok(Param::Table { vis, ranges: ranges(part, version, at)? }),
        1 => {
            let [reg, space, n] = part.words(at)?;
            return Ok(Param::Constants { reg, space, n, vis });
        }
        2 => DescKind::Cbv,
        3 => DescKind::Srv,
        4 => DescKind::Uav,
        _ => return Err(Unread::Refused),
    };
    let [reg, space] = part.words(at)?;
    let flags = if version.flagged() { part.word(at.wrapping_add(8))? } else { 0 };
    Ok(Param::Desc { kind, reg, space, vis, flags })
}

/// a table's ranges; the offset of none is not looked at
fn ranges(part: &Part, version: Version, at: u32) -> Result<Vec<Range>, Unread> {
    let [n, first] = part.words(at)?;
    let mut found = Vec::new();
    if n == 0 {
        return Ok(found);
    }
    for at in part.rows(first, n, if version.flagged() { 24 } else { 20 })? {
        let [ty, n, base, space, fifth] = part.words(at)?;
        let (flags, offset) = if version.flagged() { (fifth, part.word(at.wrapping_add(20))?) } else { (0, fifth) };
        found.push(Range { ty, n, base, space, offset, flags });
    }
    Ok(found)
}

impl Root {
    /// the description at a version: flags a lower one does not hold are dropped, those 1.0 has
    /// none of are its volatile ones
    pub fn at(&self, to: Version) -> Root {
        hit(clause::D3D12_ROOTSIG_READAT);
        let params = self.params.iter().map(|p| match p {
            Param::Table { vis, ranges } => Param::Table {
                vis: *vis,
                ranges: ranges.iter().map(|r| if to.flagged() { upgraded(self.version, r) } else { Range { flags: 0, ..*r } }).collect(),
            },
            Param::Desc { kind, reg, space, vis, flags } => {
                let flags = if to.flagged() { upgraded_descriptor(self.version, *flags) } else { 0 };
                Param::Desc { kind: *kind, reg: *reg, space: *space, vis: *vis, flags }
            }
            Param::Constants { .. } | Param::Other { .. } => p.clone(),
        });
        let samplers = self.samplers.iter().map(|s| if to.sampler_flagged() { *s } else { Sampler { flags: 0, ..*s } });
        Root { version: to, flags: self.flags, params: params.collect(), samplers: samplers.collect() }
    }
}
