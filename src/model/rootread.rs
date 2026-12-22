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

/// the process's address size: what an offset past the part wraps at
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wide {
    X86,
    X64,
}

impl Wide {
    /// whether len bytes at an offset end by size: the addresses are compared, so in a 32-bit
    /// process an end past 2^32 comes round to the part's start
    fn holds(self, at: u32, len: u64, size: u32) -> bool {
        let end = u64::from(at).saturating_add(len);
        let end = match self {
            Wide::X86 => end & 0xffff_ffff,
            Wide::X64 => end,
        };
        end <= u64::from(size)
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

fn word(blob: &[u8], at: u32) -> Option<u32> {
    let bytes = blob.get(usize::try_from(at).ok()?..)?.first_chunk()?;
    Some(u32::from_le_bytes(*bytes))
}

impl Part<'_> {
    fn word(&self, at: u32) -> Option<u32> {
        word(self.blob, self.base.wrapping_add(at))
    }

    fn words<const N: usize>(&self, at: u32) -> Option<[u32; N]> {
        let mut words = [0; N];
        for (k, w) in (0u32..).zip(&mut words) {
            *w = self.word(at.wrapping_add(k.wrapping_mul(4)))?;
        }
        Some(words)
    }

    /// the offsets of n things of each bytes at an offset, None where they do not fit
    fn rows(&self, at: u32, n: u32, each: u32) -> Option<impl Iterator<Item = u32>> {
        n.checked_mul(each)?;
        let fits = self.wide.holds(at, u64::from(n).saturating_mul(u64::from(each)), self.size);
        fits.then(|| (0..n).map(move |k| at.wrapping_add(k.wrapping_mul(each))))
    }
}

/// whether the parameter headers of a container's one part (at 36) lie outside it: Windows reads
/// them all the same and faults, so the executor calls the line bad
pub fn faults(blob: &[u8], wide: Wide) -> bool {
    let at = |k: u32| word(blob, k.saturating_mul(4));
    let (Some(36), Some(tag), Some(size), Some(n), Some(heads), Some(_)) = (at(8), at(9), at(10), at(12), at(13), at(16)) else { return false };
    let named = tag.to_le_bytes() == *b"RTS0" && size >= 24 && n != 0;
    named && (n > 1000 || !wide.holds(heads, u64::from(n).saturating_mul(12), size))
}

/// the first RTS0 part of a container: magic, version 1, its size, a checksum that agrees (or
/// one of sixteen equal bytes 0, 1 or 2, which none looks at), the parts one after another from
/// the end of their offsets, the last ending at most a byte past the container
fn part(blob: &[u8], wide: Wide) -> Option<Part<'_>> {
    hit(clause::D3D12_ROOTSIG_CONTAINER);
    let total = u32::try_from(blob.len()).ok()?;
    let whole = Part { blob, base: 0, size: total, wide };
    let [magic, sum @ .., one, size, n] = whole.words::<8>(0)?;
    if magic.to_le_bytes() != *b"DXBC" || one != 1 || size != total {
        return None;
    }
    let unsummed = [0, 0x0101_0101, 0x0202_0202].iter().any(|w| sum == [*w; 4]);
    if !unsummed && checksum(blob.get(20..)?) != sum {
        return None;
    }
    let mut end = n.checked_mul(4)?.checked_add(32)?;
    if end > total {
        return None;
    }
    let mut found = None;
    for k in 0..n {
        if whole.word(k.checked_mul(4)?.checked_add(32)?)? != end {
            return None;
        }
        let [tag, size] = whole.words(end)?;
        let base = end.checked_add(8)?;
        end = base.checked_add(size)?;
        if end > total.saturating_add(1) {
            return None;
        }
        if tag.to_le_bytes() == *b"RTS0" {
            found = found.or(Some(Part { blob, base, size, wide }));
        }
    }
    found
}

/// the root signature in a blob, None where the deserializers answer E_INVALIDARG. Offsets are
/// checked and values are not; the root flags lose their top bit
pub fn read(blob: &[u8], wide: Wide) -> Option<Root> {
    let part = part(blob, wide)?;
    hit(clause::D3D12_ROOTSIG_READ);
    if part.size < 24 {
        return None;
    }
    let [number, n, heads, samplers, sampler_at, flags] = part.words(0)?;
    let version = Version::of(number)?;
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
    Some(Root { version, flags: flags & 0x7fff_ffff, params, samplers: found })
}

fn param(part: &Part, version: Version, ty: u32, vis: u32, at: u32) -> Option<Param> {
    let len = match ty {
        0 => 8,
        1 => 12,
        _ if version.flagged() => 12,
        _ => 8,
    };
    if !part.wide.holds(at, len, part.size) {
        return None;
    }
    let kind = match ty {
        0 => return Some(Param::Table { vis, ranges: ranges(part, version, at)? }),
        1 => {
            let [reg, space, n] = part.words(at)?;
            return Some(Param::Constants { reg, space, n, vis });
        }
        2 => DescKind::Cbv,
        3 => DescKind::Srv,
        4 => DescKind::Uav,
        _ => return None,
    };
    let [reg, space] = part.words(at)?;
    let flags = if version.flagged() { part.word(at.wrapping_add(8))? } else { 0 };
    Some(Param::Desc { kind, reg, space, vis, flags })
}

/// a table's ranges; the offset of none is not looked at
fn ranges(part: &Part, version: Version, at: u32) -> Option<Vec<Range>> {
    let [n, first] = part.words(at)?;
    if n == 0 {
        return Some(Vec::new());
    }
    let mut found = Vec::new();
    for at in part.rows(first, n, if version.flagged() { 24 } else { 20 })? {
        let [ty, n, base, space, fifth] = part.words(at)?;
        let (flags, offset) = if version.flagged() { (fifth, part.word(at.wrapping_add(20))?) } else { (0, fifth) };
        found.push(Range { ty, n, base, space, offset, flags });
    }
    Some(found)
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
