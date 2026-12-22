//! The d3d12root suite's model (runner/d3d12root.c): root signatures serialized with the errors
//! said of them, and read back.
use super::rootcheck::{verify, Fault};
use super::rootread::{faults, read, Root, Unread, Wide};
use super::rootsig::{dxbc, parse, rts0, Param, Version};
use super::{arch, Api, Fail, Res};
use crate::case::{num, Op};
use crate::spec::{clause, hit};

const S_OK: u32 = 0;
const E_FAIL: u32 = 0x8000_4005;
const E_NOINTERFACE: u32 = 0x8000_4002;
const E_INVALIDARG: u32 = 0x8007_0057;
/// the bytes of a blob a line's tokens spell at most (runner/d3d12root.c op_read)
const MAX_BLOB: usize = 2048;

pub struct D3d12root;

impl Api for D3d12root {
    fn op(&mut self, op: &Op, out: &mut Vec<String>) -> Res<bool> {
        match op.tok.split_first() {
            Some((name, rest)) if name == "rootser12" => serialize(rest, out)?,
            Some((name, rest)) if name == "rootread12" => deserialize(rest, out)?,
            Some(_) | None => return Ok(false),
        }
        Ok(true)
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// a pointer given (its word) or NULL ("null")
fn given(token: &str, word: &str) -> Res<bool> {
    match token {
        "null" => Ok(false),
        t if t == word => Ok(true),
        _ => Err(Fail::Bad),
    }
}

fn number(token: &str) -> Res<u32> {
    let v = num(token).ok_or(Fail::Bad)?;
    u32::try_from(v).or_else(|_| i32::try_from(v).map(i32::cast_unsigned)).map_err(|_| Fail::Bad)
}

/// the entry a line asks, with the version a versioned description names
#[derive(Clone, Copy)]
enum Entry {
    Old,
    Versioned,
}

fn serialize(t: &[String], out: &mut Vec<String>) -> Res<()> {
    let [entry, desc, blob, error, version, flags, rest @ ..] = t else { return Err(Fail::Bad) };
    let entry = match entry.as_str() {
        "old" => Entry::Old,
        "new" => Entry::Versioned,
        _ => return Err(Fail::Bad),
    };
    let (desc, blob, error) = (given(desc, "desc")?, given(blob, "blob")?, given(error, "error")?);
    let (version, flags) = (number(version)?, number(flags)?);
    let (params, samplers) = parse(rest).ok_or(Fail::Bad)?;
    if matches!((entry, version), (Entry::Old, 2 | 3)) && !rest.is_empty() {
        return Err(Fail::Bad);
    }
    hit(clause::D3D12_ROOTSIG_ARGS);
    let mut say = |hr: u32, made: Option<Vec<u8>>, on_failure: &str, text: Option<String>| {
        let blob = if made.is_some() { "made" } else { on_failure };
        let (left, text) = match text {
            _ if !error => ("kept", None),
            Some(text) => ("made", Some(text)),
            None => ("null", None),
        };
        out.push(format!("ser hr {hr:08x} blob {blob} error {left}"));
        if let Some(made) = made {
            out.push(format!("ser {}", hex(&made)));
        }
        if let Some(text) = text {
            out.push(format!("ser says {:x} {}", text.len().saturating_add(1), text.replace('\n', "\\n")));
        }
    };
    if !desc || !blob {
        // (the old entry looks at its version once its description and blob are there)
        out.push(format!("ser hr {E_INVALIDARG:08x} blob kept error kept"));
        return Ok(());
    }
    let ver = match (entry, Version::of(version)) {
        (Entry::Old, Some(ver @ Version::V1_0)) | (Entry::Versioned, Some(ver)) => ver,
        (Entry::Old, _) => {
            say(E_INVALIDARG, None, "kept", Some(format!("D3DSerializeRootSignature: unsupported root signature version ({version})\n")));
            return Ok(());
        }
        (Entry::Versioned, None) => {
            say(E_INVALIDARG, None, "null", None);
            return Ok(());
        }
    };
    hit(clause::D3D12_ROOTSIG_TEXT);
    match verify(ver, flags, &params, &samplers) {
        Ok(said) => {
            hit(clause::D3D12_ROOTSIG_BLOB);
            say(S_OK, Some(dxbc(b"RTS0", &rts0(ver, flags, &params, &samplers))), "null", said.map(str::to_owned));
        }
        Err(fault) => {
            let left = match entry {
                Entry::Old => "kept",
                Entry::Versioned => "null",
            };
            say(E_INVALIDARG, None, left, Fault::text(&fault));
        }
    }
    Ok(())
}

fn deserialize(t: &[String], out: &mut Vec<String>) -> Res<()> {
    let mut blob = Vec::new();
    for t in t {
        let (pairs, []) = t.as_bytes().as_chunks::<2>() else { return Err(Fail::Bad) };
        for pair in pairs {
            let digits = std::str::from_utf8(pair).map_err(|_| Fail::Bad)?;
            blob.push(u8::from_str_radix(digits, 16).map_err(|_| Fail::Bad)?);
        }
    }
    let wide = if arch() == 64 { Wide::X64 } else { Wide::X86 };
    if blob.len() > MAX_BLOB || faults(&blob, wide) {
        return Err(Fail::Bad);
    }
    let root = match read(&blob, wide) {
        Ok(root) => Some(root),
        Err(Unread::Refused) => None,
        Err(Unread::Before) => return Err(Fail::Bad),
    };
    // (the blob is refused before the interface is looked at)
    let unknown = if root.is_some() { E_NOINTERFACE } else { E_INVALIDARG };
    for entry in ["old", "new"] {
        out.push(format!("read {entry} unknown hr {unknown:08x} null"));
    }
    let Some(root) = root else {
        for entry in ["old", "new"] {
            out.push(format!("read {entry} hr {E_INVALIDARG:08x} null"));
        }
        return Ok(());
    };
    out.push(format!("read old hr {S_OK:08x} made"));
    describe("old", &root.at(Version::V1_0), out);
    out.push(format!("read new hr {S_OK:08x} made"));
    out.push(format!("own {:x}", root.version.number()));
    for asked in 0..=4u32 {
        match Version::of(asked) {
            None => out.push(format!("at {asked:x} hr {E_FAIL:08x} kept")),
            Some(ver) => {
                out.push(format!("at {asked:x} hr {S_OK:08x} {}", if ver == root.version { "own" } else { "made" }));
                describe("desc", &root.at(ver), out);
            }
        }
    }
    Ok(())
}

/// a description as the executor writes it: an array of none is NULL
fn describe(name: &str, root: &Root, out: &mut Vec<String>) {
    let set = |none: bool| if none { "null" } else { "set" };
    let list = |words: &[u32]| words.iter().map(|w| format!(" {w:x}")).collect::<String>();
    let ver = root.version;
    out.push(format!(
        "{name} {:x} flags {:x} parameters {:x} {} samplers {:x} {}",
        ver.number(),
        root.flags,
        root.params.len(),
        set(root.params.is_empty()),
        root.samplers.len(),
        set(root.samplers.is_empty())
    ));
    for p in &root.params {
        match p {
            Param::Table { vis, ranges } => {
                out.push(format!(" parameter 0 visibility {vis:x} ranges {:x} {}", ranges.len(), set(ranges.is_empty())));
                for r in ranges {
                    let head = list(&[r.ty, r.n, r.base, r.space]);
                    let tail = if ver.flagged() { list(&[r.flags, r.offset]) } else { list(&[r.offset]) };
                    out.push(format!("  range{head}{tail}"));
                }
            }
            Param::Constants { reg, space, n, vis } => out.push(format!(" parameter 1 visibility {vis:x} constants {reg:x} {space:x} {n:x}")),
            Param::Desc { kind, reg, space, vis, flags } => {
                let tail = if ver.flagged() { format!(" flags {flags:x}") } else { String::new() };
                out.push(format!(" parameter {:x} visibility {vis:x} descriptor {reg:x} {space:x}{tail}", kind.ty()));
            }
            Param::Other { ty, vis } => out.push(format!(" parameter {ty:x} visibility {vis:x}")),
        }
    }
    for s in &root.samplers {
        let tail = if ver.sampler_flagged() { list(&[s.flags]) } else { String::new() };
        out.push(format!(" sampler{}{tail}", list(&s.words())));
    }
}
