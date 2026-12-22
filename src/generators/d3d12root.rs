//! The d3d12root suite: root signatures with one thing changed at a time, at every version and
//! by both serializers, the pairs of errors that show which is checked first, and blobs read
//! back whole, cut and with each word replaced.
use super::*;
use crate::model::rootread::{faults, read, Unread, Wide};
use crate::model::rootsig::{checksum, dxbc, rts0, DescKind, Param, Range, Sampler, Version};

const MANY: u32 = u32::MAX;
const LOD_MOST: u32 = 0x7f7f_ffff;

/// the lines a description is asked with: 1.0 by both serializers, 1.1 and 1.2
fn every(s: &mut String, name: &str, flags: u32, rest: &str) {
    at(s, name, &["old desc blob error 1", "new desc blob error 1", "new desc blob error 2", "new desc blob error 3"], flags, rest);
}

/// 1.0 and 1.2 only, for the checks the versions share
fn both(s: &mut String, name: &str, flags: u32, rest: &str) {
    at(s, name, &["new desc blob error 1", "new desc blob error 3"], flags, rest);
}

fn at(s: &mut String, name: &str, calls: &[&str], flags: u32, rest: &str) {
    writeln!(s, "case {name}");
    for call in calls {
        writeln!(s, "rootser12 {call} {flags:#x}{rest}");
    }
    s.push_str("end\n");
}

const V11: &[&str] = &["new desc blob error 2"];
const V12: &[&str] = &["new desc blob error 3"];

fn words(list: &[u32]) -> String {
    list.iter().map(|w| if *w < 10 { format!(" {w}") } else { format!(" {w:#x}") }).collect()
}

/// a table of ranges (type, count, base, space, offset, flags)
fn table(vis: u32, ranges: &[[u32; 6]]) -> String {
    let ranges: Vec<String> = ranges.iter().map(|r| words(r)).collect();
    format!(" t {vis} {}{}", ranges.len(), ranges.concat())
}

fn constants(reg: u32, space: u32, n: u32, vis: u32) -> String {
    format!(" c{}", words(&[reg, space, n, vis]))
}

/// a static sampler in full, its flags last
fn full(s: &[u32; 14]) -> String {
    format!(" S1{}", words(s))
}

const PLAIN: [u32; 14] = [0, 1, 1, 1, 0, 16, 1, 0, 0, LOD_MOST, 0, 0, 0, 0];
/// one 1.2 takes with NON_NORMALIZED_COORDINATES
const UNNORMALIZED: [u32; 14] = [0, 3, 3, 1, 0, 16, 1, 0, 0, 0, 0, 0, 0, 2];

fn with(mut s: [u32; 14], changes: &[(usize, u32)]) -> String {
    for &(k, v) in changes {
        s.iter_mut().skip(k).take(1).for_each(|w| *w = v);
    }
    full(&s)
}

/// registers bound by a kind (0..3 a table's range, 4 constants, 5..7 root descriptors, 8 a
/// static sampler)
fn bind(kind: u32, reg: u32, n: u32, space: u32, vis: u32) -> String {
    match kind {
        0..=3 => table(vis, &[[kind, n, reg, space, MANY, 0]]),
        4 => constants(reg, space, 1, vis),
        5..=7 => format!(" {}{}", if kind == 5 { "cbv" } else if kind == 6 { "srv" } else { "uav" }, words(&[reg, space, vis, 0])),
        _ => format!(" s{}", words(&[0, reg, space, vis])),
    }
}

pub fn d3d12root() -> String {
    let mut s = String::from("# kikizake suite d3d12root: root signatures serialized and read back, without a device. Made by `kikizake gen d3d12root`.\n");
    entries(&mut s);
    flags_and_parameters(&mut s);
    tables(&mut s);
    samplers(&mut s);
    overlaps(&mut s);
    orders(&mut s);
    blobs(&mut s);
    s
}

/// the versions and the pointers of both serializers
fn entries(s: &mut String) {
    for (k, v) in [0u32, 1, 2, 3, 4, MANY].into_iter().enumerate() {
        writeln!(s, "case entry-version-{k}\nrootser12 new desc blob error {v} 1\nrootser12 old desc blob error {v} 1\nend");
    }
    for entry in ["old", "new"] {
        for version in [1u32, 2, 4] {
            for flags in [1u32, 0x1000] {
                writeln!(s, "case entry-null-{entry}-{version}-{flags:x}");
                for desc in ["desc", "null"] {
                    for blob in ["blob", "null"] {
                        for error in ["error", "null"] {
                            writeln!(s, "rootser12 {entry} {desc} {blob} {error} {version} {flags:#x}");
                        }
                    }
                }
                s.push_str("end\n");
            }
        }
    }
    let whole = [
        constants(9, 8, 4, 5),
        table(0, &[[0, 3, 1, 2, MANY, 4], [1, MANY, 7, 0, 9, 1]]),
        " srv 40 1 1 8".into(),
        table(5, &[[3, 2, 5, 6, 0, 1]]),
        table(4, &[]),
        with(PLAIN, &[(0, 0x15), (10, 60), (11, 7), (12, 5)]),
        with(PLAIN, &[(0, 0xd5), (10, 61), (11, 7), (7, 3), (13, 1)]),
    ];
    every(s, "whole", 0x1d, &whole.concat());
}

fn flags_and_parameters(s: &mut String) {
    for bit in 0..32 {
        both(s, &format!("flags-bit-{bit}"), 1 << bit, "");
    }
    for f in [0u32, 0x7f, 0xfff, 0x81, 0x8000_0080] {
        every(s, &format!("flags-{f:x}"), f, "");
    }
    for ty in [5u32, 6, 9, 0x8000_0000, MANY] {
        every(s, &format!("type-{ty}"), 0, &format!(" p{}", words(&[ty, 0])));
    }
    // (at 1.0 and 1.1 an unknown type says nothing, whatever else is wrong)
    every(s, "type-first", 0x1000, " c 0 0 1 9 p 9 9");
    for vis in (0..10).chain([0x8000_0000, MANY]) {
        both(s, &format!("visibility-constants-{vis}"), 0, &constants(0, 0, 1, vis));
        both(s, &format!("visibility-sampler-{vis}"), 0, &bind(8, 0, 1, 0, vis));
        both(s, &format!("visibility-local-{vis}"), 0x80, &constants(0, 0, 1, vis));
        both(s, &format!("visibility-local-sampler-{vis}"), 0x80, &bind(8, 0, 1, 0, vis));
    }
    for n in [0u32, 1, 64, 65, MANY] {
        every(s, &format!("constants-{n}"), 0, &constants(0, 0, n, 0));
    }
    for (k, (reg, space)) in [(MANY, 0), (0, 0xffff_ffef), (0, 0xffff_fff0), (MANY, MANY)].into_iter().enumerate() {
        every(s, &format!("place-{k}"), 0, &constants(reg, space, 1, 0));
    }
    for kind in ["cbv", "srv", "uav"] {
        for f in (0u32..16).chain([0x10, 0x100, 0x1_0000, 0x8000_0000]) {
            both(s, &format!("descriptor-{kind}-{f:x}"), 0, &format!(" {kind}{}", words(&[1, 2, 3, f])));
        }
    }
}

fn tables(s: &mut String) {
    every(s, "table-empty", 0, &table(0, &[]));
    for ty in (0..6).chain([0x8000_0000, MANY]) {
        every(s, &format!("range-type-{ty}"), 0, &table(0, &[[ty, 1, 0, 0, MANY, 0]]));
    }
    for ty in 0..4 {
        for f in (0u32..16).chain([0x1_0000, 0x1_0001, 0x1_0002, 0x1_0004, 0x1_0008, 0x1_0010, 0x10, 0x2_0000, 0x8000_0000]) {
            at(s, &format!("range-flags-{ty}-{f:x}"), V11, 0, &table(0, &[[ty, 1, 0, 0, MANY, f]]));
        }
        for other in 0..4 {
            at(s, &format!("range-mixed-{ty}-{other}"), V11, 0, &table(0, &[[ty, 1, 0, 0, MANY, 0], [other, 1, 1, 0, MANY, 0]]));
        }
    }
    for n in [0u32, 1, MANY, MANY - 1] {
        for base in [0u32, 1, 2, 3, MANY] {
            both(s, &format!("range-count-{n:x}-{base:x}"), 0, &table(0, &[[0, n, base, 0, MANY, 0]]));
        }
        for offset in [MANY, 0, 1, 2, 3, MANY - 1] {
            both(s, &format!("range-offset-{n:x}-{offset:x}"), 0, &table(0, &[[0, n, 0, 0, offset, 0]]));
        }
    }
    both(s, "range-registers", 0, &table(0, &[[0, 0x9000_0000, 0x9000_0000, 0, 0, 0]]));
    for (k, (n, first)) in [(1, MANY - 1), (1, MANY), (MANY, MANY), (MANY - 1, MANY)].into_iter().enumerate() {
        for offset in [MANY, 0, 1, 2, 3, MANY - 1] {
            both(s, &format!("range-second-{k}-{offset:x}"), 0, &table(0, &[[0, n, 0, 0, first, 0], [1, 2, 0, 0, offset, 0]]));
        }
    }
    every(s, "range-third-table", 0, &format!("{}{}", table(5, &[[0, 1, 0, 0, MANY, 0], [1, 1, 0, 0, MANY, 0]]), table(1, &[[2, 1, 0, 0, MANY, 0], [2, 0, 1, 0, MANY, 0]])));
}

fn samplers(s: &mut String) {
    for f in (0u32..0x220).chain([MANY]) {
        both(s, &format!("filter-{f:x}"), 0, &with(PLAIN, &[(0, f)]));
    }
    for axis in 1..4 {
        for mode in 0..7 {
            both(s, &format!("address-{axis}-{mode}"), 0, &with(PLAIN, &[(axis, mode)]));
        }
    }
    let biases = [
        0xc180_0000, 0xc180_0001, 0x417f_d70a, 0x417f_d70b, 0x4180_0000, 0x7fc0_0000, 0xffc0_0000, 0x7f80_0000, 0x8000_0000, 0xc228_0000, 0x7f7f_ffff, 1, 0xc180_1000, 0x418c_1000, 0xff80_0000, 0x7f80_0001,
        0xffc0_0001, 0xc180_3000, 0xff80_0001,
    ];
    for bias in biases {
        both(s, &format!("bias-{bias:x}"), 0, &with(PLAIN, &[(4, bias)]));
    }
    for n in [0u32, 1, 15, 16, 17, 0x7fff_ffff, 0x8000_0000, MANY] {
        both(s, &format!("anisotropy-{n:x}"), 0, &with(PLAIN, &[(5, n)]));
        both(s, &format!("anisotropy-anisotropic-{n:x}"), 0, &with(PLAIN, &[(0, 0x55), (5, n)]));
    }
    for c in 0..10 {
        for reduction in [0u32, 0x80, 0x100, 0x180] {
            both(s, &format!("comparison-{reduction:x}-{c}"), 0, &with(PLAIN, &[(0, reduction), (6, c)]));
        }
    }
    for lod in [0x7fc0_0000, 0xffc0_0000, 0x7f80_0000, 0xff80_0000, 0xbf80_0000, MANY] {
        both(s, &format!("lod-min-{lod:x}"), 0, &with(PLAIN, &[(8, lod)]));
        both(s, &format!("lod-max-{lod:x}"), 0, &with(PLAIN, &[(9, lod)]));
    }
    for border in 0..7 {
        both(s, &format!("border-{border}"), 0, &with(PLAIN, &[(7, border)]));
        for flags in 0..8 {
            at(s, &format!("sampler-flags-{flags}-{border}"), V12, 0, &with(UNNORMALIZED, &[(7, border), (13, flags)]));
        }
    }
    // (1.1 does not look at a sampler's flags)
    at(s, "sampler-flags-1.1", V11, 0, &with(PLAIN, &[(13, MANY)]));
    for base in [0u32, 1, 4, 5, 0x10, 0x11, 0x14, 0x15, 0x55] {
        for reduction in [0u32, 0x80, 0x100, 0x180] {
            at(s, &format!("unnormalized-filter-{:x}", base | reduction), V12, 0, &with(UNNORMALIZED, &[(0, base | reduction)]));
        }
    }
    for u in 0..7 {
        for v in 0..7 {
            at(s, &format!("unnormalized-address-{u}-{v}"), V12, 0, &with(UNNORMALIZED, &[(1, u), (2, v)]));
        }
    }
    for field in [4, 8, 9] {
        for value in [0x3f80_0000, 0xbf80_0000, 0x8000_0000, 1] {
            at(s, &format!("unnormalized-lod-{field}-{value:x}"), V12, 0, &with(UNNORMALIZED, &[(field, value)]));
        }
    }
}

fn overlaps(s: &mut String) {
    let mut case = |name: String, parts: &[String]| at(s, &name, V11, 0, &parts.concat());
    for a in 0..9 {
        for b in 0..9 {
            case(format!("overlap-kinds-{a}-{b}"), &[bind(a, 3, 1, 2, 0), bind(b, 3, 1, 2, 5)]);
        }
    }
    for a in 0..8 {
        for b in 0..8 {
            case(format!("overlap-visibility-{a}-{b}"), &[bind(4, 0, 1, 0, a), bind(5, 0, 1, 0, b)]);
        }
    }
    let spans = [(0, 1), (1, 2), (2, 1), (3, MANY), (MANY, 1), (0, MANY)];
    for (a, (reg, n)) in spans.into_iter().enumerate() {
        for (b, (reg2, n2)) in spans.into_iter().enumerate() {
            case(format!("overlap-spans-{a}-{b}"), &[bind(0, reg, n, 0, 0), bind(0, reg2, n2, 0, 0)]);
        }
    }
    case("overlap-space".into(), &[bind(0, 0, 1, 0, 0), bind(0, 0, 1, 1, 0)]);
    case("overlap-inside".into(), &[table(1, &[[0, 4, 0, 0, MANY, 0], [1, 4, 0, 0, MANY, 0], [0, 4, 3, 0, MANY, 0]])]);
    case("overlap-samplers".into(), &[bind(8, 0, 1, 0, 0), bind(8, 0, 1, 0, 2)]);
    // which of several bindings met is named
    case("overlap-first-0".into(), &[bind(0, 8, 2, 0, 5), bind(0, 0, 2, 0, 1), bind(0, 4, 2, 0, 0), bind(0, 0, 16, 0, 0)]);
    case("overlap-first-1".into(), &[bind(0, 0, 2, 0, 0), bind(0, 8, 2, 0, 5), bind(0, 0, 16, 0, 5)]);
    case("overlap-first-2".into(), &[bind(0, 8, 2, 0, 5), bind(0, 0, 2, 0, 0), bind(0, 0, 16, 0, 5)]);
    for a in 1..8 {
        for b in 1..8 {
            case(format!("overlap-which-{a}-{b}"), &[bind(0, 0, 2, 0, a), bind(0, 8, 2, 0, b), bind(0, 0, 16, 0, 0)]);
        }
    }
    for (k, turn) in [[0, 4, 8], [0, 8, 4], [4, 0, 8], [4, 8, 0], [8, 0, 4], [8, 4, 0]].into_iter().enumerate() {
        for vis in [0, 5] {
            let mut parts = turn.map(|reg| bind(0, reg, 2, 0, vis)).to_vec();
            parts.push(bind(0, 0, 16, 0, 5));
            case(format!("overlap-turn-{k}-{vis}"), &parts);
        }
    }
}

/// pairs of errors: the text names the one checked first
fn orders(s: &mut String) {
    let one = constants(0, 0, 1, 0);
    let list = [
        (0x1000, V12, " p 9 9".to_owned()),
        (0, V12, " p 9 9".into()),
        (0, V11, format!("{}{}", constants(0, 0, 1, 9), " s 0x54 0 0 9")),
        (0, V11, format!("{one}{one}{}", constants(0, 0, 1, 9))),
        (0, V11, " cbv 0 0 0 6 cbv 0 0 0 1".into()),
        (0, V11, table(0, &[[0, 1, 0, 0, MANY, 6], [9, 0, 0, 0, MANY, 0]])),
        (0, V11, table(0, &[[3, 0, 0, 0, MANY, 0], [0, 0, 0, 0, MANY, 0]])),
        (0, V11, table(0, &[[0, 1, 0, 0, MANY, 0x1_0007]])),
        (0, V11, with(PLAIN, &[(1, 0), (4, 0x7fc0_0000), (5, 17)])),
        (0, V11, with(PLAIN, &[(0, 0x80), (5, 17), (6, 0), (8, 0x7fc0_0000), (9, 0x7fc0_0000)])),
        (0, V11, with(PLAIN, &[(0, 0x80), (6, 0), (8, 0x7fc0_0000), (9, 0x7fc0_0000)])),
        (0, V11, with(PLAIN, &[(8, 0x7fc0_0000), (9, 0x7fc0_0000)])),
        (0, V11, with(PLAIN, &[(4, 0x7fc0_0000), (5, 17)])),
        (0, V11, constants(0, 0, 0, 0).repeat(2)),
        (0, V11, format!("{}{}", constants(0, 0, 0, 0), constants(1, 0, 0, 0))),
        (0, V12, format!("{} p 9 9", constants(0, 0, 0, 0))),
        (0, V12, format!("{} s 0x54 0 0 0", constants(0, 0, 0, 0))),
        (0x1000, V12, constants(0, 0, 0, 0)),
        // a table: every range's type, count and offset, then flags and registers range by range
        (0, V11, table(0, &[[0, 2, 0, 0, MANY, 0], [0, 2, 1, 0, MANY, 0], [0, 1, 9, 0, MANY, 6]])),
        (0, V11, table(0, &[[0, 2, 0, 0, MANY, 6], [0, 2, 1, 0, MANY, 0], [0, 1, 9, 0, MANY, 0]])),
        (0, V11, format!("{}{}", table(0, &[[0, 2, 0, 0, MANY, 0], [0, 2, 1, 0, MANY, 0]]), table(0, &[[0, 1, 9, 0, MANY, 6]]))),
        (0, V11, format!("{}{}", table(0, &[[0, 2, 0, 0, MANY, 0], [0, 2, 1, 0, MANY, 0]]), table(0, &[[9, 1, 9, 0, MANY, 0]]))),
        // within a range: type, mixing, count, appending, registers, offset
        (0, V11, table(0, &[[0, 1, 0, 0, MANY, 0], [3, 0, 0, 0, MANY, 0]])),
        (0, V11, table(0, &[[3, 1, 0, 0, MANY, 0], [9, 1, 0, 0, MANY, 0]])),
        (0, V11, table(0, &[[0, MANY, 0, 0, MANY, 0], [1, 0, 0, 0, MANY, 0]])),
        (0, V11, table(0, &[[0, MANY, 0, 0, MANY, 0], [1, 2, MANY, 0, MANY, 0]])),
        (0, V11, table(0, &[[0, 1, 0, 0, MANY, 0], [1, 2, MANY, 0, MANY - 1, 0]])),
        (0, V11, table(0, &[[0, 1, 0, 0, MANY, 0], [9, 0, MANY, 0, MANY, 0]])),
        // a local root signature: the visibility before the type and the flags
        (0x80, V12, " p 9 5".into()),
        (0x80, V12, " cbv 0 0 5 6".into()),
        (0x80, V12, table(5, &[])),
        (0x80, V12, table(8, &[])),
    ];
    for (k, (flags, calls, rest)) in list.into_iter().enumerate() {
        at(s, &format!("order-{k}"), calls, flags, &rest);
    }
    for i in 0..64u32 {
        // (bits: the filter, an LOD, U, V, the border, an overlap)
        let bit = |b: u32, set: u32, clear: u32| if i & b == 0 { clear } else { set };
        let first = if i & 32 == 0 { String::new() } else { with(PLAIN, &[]) };
        let sampler = with(UNNORMALIZED, &[(0, bit(1, 1, 0)), (9, bit(2, LOD_MOST, 0)), (1, bit(4, 1, 3)), (2, bit(8, 1, 3)), (7, bit(16, 1, 3)), (13, 3)]);
        at(s, &format!("order-unnormalized-{i}"), V12, 0, &format!("{first}{sampler}"));
    }
}

/// a container of parts (tag, bytes), as the serializer lays them out, its checksum 0
fn container(parts: &[(&[u8; 4], &[u8])]) -> Vec<u32> {
    let blob = crate::model::rootsig::dxbc(b"RTS0", &[]);
    let mut head: Vec<u32> = to_words(&blob).into_iter().take(8).collect();
    let mut offset = parts.iter().fold(32usize, |end, _| end.saturating_add(4));
    let mut body = Vec::new();
    for (tag, bytes) in parts {
        head.push(len32(offset));
        body.extend_from_slice(*tag);
        body.extend(len32(bytes.len()).to_le_bytes());
        body.extend_from_slice(bytes);
        offset = offset.saturating_add(8).saturating_add(bytes.len());
    }
    head.extend(to_words(&body));
    for (k, w) in head.iter_mut().enumerate() {
        match k {
            1..=4 => *w = 0,
            6 => *w = len32(offset),
            7 => *w = len32(parts.len()),
            _ => {}
        }
    }
    head
}

/// a length or a count as the blob's word
fn len32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn to_words(bytes: &[u8]) -> Vec<u32> {
    bytes.as_chunks().0.iter().map(|b| u32::from_le_bytes(*b)).collect()
}

fn to_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// a case that reads a blob, unless a process of either size would fault on it or its answer
/// depends on where the blob is
fn blob(s: &mut String, name: &str, bytes: &[u8]) {
    if [Wide::X86, Wide::X64].iter().any(|w| faults(bytes, *w) || read(bytes, *w) == Err(Unread::Before)) {
        return;
    }
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    writeln!(s, "case {name}\nrootread12 {hex}\nend");
}

fn replaced(words: &[u32], at: usize, value: u32) -> Vec<u32> {
    let mut words = words.to_vec();
    words.iter_mut().skip(at).take(1).for_each(|w| *w = value);
    words
}

fn blobs(s: &mut String) {
    let r = |ty: u32, n: u32, base: u32, space: u32, flags: u32, offset: u32| Range { ty, n, base, space, offset, flags };
    let whole = [
        Param::Constants { reg: 9, space: 8, n: 4, vis: 5 },
        Param::Table { vis: 0, ranges: vec![r(0, 3, 1, 2, 4, MANY), r(1, MANY, 7, 0, 1, 9)] },
        Param::Desc { kind: DescKind::Srv, reg: 40, space: 1, vis: 1, flags: 8 },
        Param::Table { vis: 5, ranges: vec![r(3, 2, 5, 6, 1, 0)] },
        Param::Table { vis: 4, ranges: vec![] },
    ];
    let sampler = Sampler::of([0x15, 1, 2, 3, 0x3f80_0000, 4, 1, 3, 0, LOD_MOST, 60, 7, 5], 1);
    let small = [
        Param::Constants { reg: 7, space: 1, n: 2, vis: 0 },
        Param::Table { vis: 0, ranges: vec![r(0, 4, 9, 3, 0, MANY)] },
        Param::Desc { kind: DescKind::Cbv, reg: 5, space: 6, vis: 5, flags: 8 },
    ];
    let plain = [Sampler::of([0x15, 1, 1, 1, 0, 16, 1, 0, 0, LOD_MOST, 3, 0, 0], 0)];
    for ver in [Version::V1_0, Version::V1_1, Version::V1_2] {
        let v = ver.number();
        let made = dxbc(b"RTS0", &rts0(ver, 0x1d, &whole, &[sampler]));
        blob(s, &format!("read-whole-{v}"), &made);
        let part = to_words(&rts0(ver, 1, &small, &plain));
        for k in 0..part.len() {
            for value in [0u32, 1, 2, 3, 4, 5, 6, 8, 9, 0x10, 0x18, 0x1c, 0x1000, 0x1_0000, 0x1555_5556, 0x2000_0000, 0x8000_0000, MANY] {
                // (every offset, count and type; a word of 1.1's payloads by a few values)
                if k < 15 || (ver == Version::V1_1 && matches!(value, 0 | 2 | 0x1000 | MANY)) {
                    let bytes = to_bytes(&replaced(&part, k, value));
                    blob(s, &format!("read-word-{v}-{k}-{value:x}"), &to_bytes(&container(&[(b"RTS0", &bytes)])));
                }
            }
        }
    }
    let part = rts0(Version::V1_1, 1, &small, &plain);
    let good = container(&[(b"RTS0", &part)]);
    let len = len32(part.len());
    let cut = to_words(&part);
    for n in 0..cut.len() {
        let kept: Vec<u32> = cut.iter().copied().take(n).collect();
        blob(s, &format!("read-cut-{n}"), &to_bytes(&container(&[(b"RTS0", &to_bytes(&kept))])));
    }
    // (the last offsets that fit, and one byte past)
    // (the container's own words are 11)
    for (word, at, size) in [(2, 13, 36u32), (4, 15, 52), (8, 19, 12), (11, 22, 8), (14, 25, 12)] {
        for past in 0..2 {
            blob(s, &format!("read-end-{word}-{past}"), &to_bytes(&replaced(&good, at, len.wrapping_sub(size).wrapping_add(past))));
        }
    }
    for ver in 1..=3u32 {
        for (k, (heads, samplers)) in [(24, 24), (MANY, MANY), (0x1000, 0x1000), (0x1000, 24), (24, 0x1000)].into_iter().enumerate() {
            blob(s, &format!("read-empty-{ver}-{k}"), &to_bytes(&container(&[(b"RTS0", &to_bytes(&[ver, 0, heads, 0, samplers, 2]))])));
        }
    }
    for ty in 0..6 {
        let old = [Param::Table { vis: 0, ranges: vec![r(ty, 4, 9, 3, 0, 0)] }, Param::Desc { kind: DescKind::Uav, reg: 5, space: 6, vis: 5, flags: 0 }];
        blob(s, &format!("read-upgrade-{ty}"), &dxbc(b"RTS0", &rts0(Version::V1_0, 0, &old, &plain)));
    }
    containers(s, &good, &part);
}

/// the container's own words, sizes and checksum
fn containers(s: &mut String, good: &[u32], part: &[u8]) {
    let (len, total) = (len32(part.len()), len32(to_bytes(good).len()));
    let near = |n: u32, by: &[i32]| -> Vec<u32> { by.iter().map(|by| n.wrapping_add_signed(*by)).collect() };
    for (name, at, values) in [
        ("magic", 0, vec![0, 0x4342_5845]),
        ("version", 5, vec![0, 2, 0x101, 0x1_0000, 0x1_0001]),
        ("size", 6, [near(total, &[-4, -1, 1, 4]), vec![0, MANY]].concat()),
        ("parts", 7, vec![0, 2, 0x1000, MANY]),
        ("offset", 8, vec![0, 32, 35, 37, 40, 0x100, MANY]),
        ("tag", 9, vec![0x3153_5452]),
        ("part", 10, [near(len, &[-4, -1, 1, 2, 4, 16]), vec![0, 20, 24, 0x7fff_ffff, MANY]].concat()),
    ] {
        for value in values {
            blob(s, &format!("container-{name}-{value:x}"), &to_bytes(&replaced(good, at, value)));
        }
    }
    for n in 0..13usize {
        let cut: Vec<u32> = good.iter().copied().take(n).collect();
        let size = len32(to_bytes(&cut).len());
        blob(s, &format!("container-short-{n}"), &to_bytes(&replaced(&cut, 6, size)));
    }
    // (sizes past the part, its own or not: a part ends at most a byte past the container)
    for more in 0..5u32 {
        for longer in 0..5u32 {
            let words = replaced(&replaced(good, 6, total.saturating_add(more)), 10, len.saturating_add(longer));
            let mut bytes = to_bytes(&words);
            bytes.extend((0..more).map(|_| 0));
            blob(s, &format!("container-odd-{more}-{longer}"), &bytes);
        }
    }
    // (sizes whose end comes round 2^32: to before, into and just past the words before the part)
    for size in [0x8000_0000, 0xc000_0000, 0xffff_ffd3, 0xffff_ffd4, 0xffff_ffd5, 0xffff_fff0, 0xffff_fffe, MANY] {
        blob(s, &format!("container-round-{size:x}"), &to_bytes(&replaced(good, 10, size)));
        for (k, (heads, samplers)) in [(24, 24), (0xffff_fff0, 0xffff_fff0), (24, 0xffff_fff0), (0xffff_fff0, 24)].into_iter().enumerate() {
            let empty = container(&[(b"RTS0", &to_bytes(&[2, 0, heads, 0, samplers, 2]))]);
            blob(s, &format!("container-round-{size:x}-{k}"), &to_bytes(&replaced(&empty, 10, size)));
        }
    }
    let mut again = container(&[(b"RTS0", part)]);
    again.insert(8, 40);
    let size = len32(to_bytes(&again).len());
    for (at, word) in [(6, size), (7, 2), (9, 40), (11, 0xffff_fff8)] {
        again = replaced(&again, at, word);
    }
    blob(s, "container-round-again", &to_bytes(&again));
    let other = to_bytes(&[1, 0, 24, 0, 24, 2]);
    for (name, parts) in [
        ("other-first", vec![(b"XXXX", &[0u8; 4][..]), (b"RTS0", part)]),
        ("other-last", vec![(b"RTS0", part), (b"XXXX", &[0; 4])]),
        ("twice", vec![(b"RTS0", &other[..]), (b"RTS0", part)]),
        ("none", vec![]),
    ] {
        blob(s, &format!("container-two-{name}"), &to_bytes(&container(&parts)));
    }
    let mut gap = container(&[(b"XXXX", &[0; 4]), (b"RTS0", part)]);
    gap.insert(13, 0);
    let size = len32(to_bytes(&gap).len());
    blob(s, "container-two-gap", &to_bytes(&replaced(&replaced(&gap, 9, 56), 6, size)));
    // the checksum: right, one bit wrong in each word, and sixteen equal bytes
    let (magic, after) = (good.get(..1).unwrap_or_default(), good.get(5..).unwrap_or_default());
    let sum = checksum(&to_bytes(after));
    let summed = |sum: [u32; 4]| to_bytes(&[magic, &sum, after].concat());
    blob(s, "container-sum", &summed(sum));
    for (k, bits) in [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]].into_iter().enumerate() {
        let mut wrong = sum;
        wrong.iter_mut().zip(bits).for_each(|(w, bit)| *w ^= bit);
        blob(s, &format!("container-sum-wrong-{k}"), &summed(wrong));
    }
    for byte in [0u8, 1, 2, 3, 0x7f, 0xff] {
        blob(s, &format!("container-sum-of-{byte:x}"), &summed([u32::from_le_bytes([byte; 4]); 4]));
    }
    blob(s, "container-sum-nearly", &summed([0, 0, 0, 1]));
}
