//! Root signatures as the serializers refuse them and the deserializers read them (spec/d3d12.txt
//! D3D12.ROOTSIG.SAMPLERFLAGS, TEXT, ARGS, CONTAINER, READ, READAT): each law runs over the whole
//! domain it names (kind exhaustive), its reference the clause's words apart from the model.
mod pairs;
use kikizake::model::rootcheck::{verify, Fault};
use kikizake::model::rootread::{read, Root, Unread, Wide};
use kikizake::model::rootsig::{dxbc, rts0, DescKind, Param, Range, Sampler, Version};
use pairs::zip_eq;

const VERSIONS: [Version; 3] = [Version::V1_0, Version::V1_1, Version::V1_2];
const NAN: u32 = 0x7fc0_0000;
const MANY: u32 = u32::MAX;

fn sampler(reg: u32) -> Sampler {
    Sampler { filter: 0, address: [1, 1, 1], bias: 0, aniso: 16, cmp: 1, border: 0, min_lod: 0, max_lod: 0x7f7f_ffff, reg, space: 0, vis: 0, flags: 0 }
}

fn range(ty: u32, base: u32) -> Range {
    Range { ty, n: 1, base, space: 0, offset: MANY, flags: 0 }
}

/// what the serializers say of a description: None where it is taken without a word
fn told(ver: Version, flags: u32, ps: &[Param], ss: &[Sampler]) -> Result<Option<String>, Option<String>> {
    verify(ver, flags, ps, ss).map(|said| said.map(str::to_owned)).map_err(|fault| Fault::text(&fault))
}

/// D3D12.ROOTSIG.SAMPLERFLAGS: a sampler alone at 1.2: every flags value 0..8 and each bit alone,
/// border color 0..6, every defined filter, AddressU and AddressV 1..5, and each of MinLOD,
/// MaxLOD and MipLODBias 0, -0, 1 and the least float: taken exactly by the clause; at 1.0 and
/// 1.1 the flags are not looked at
#[test]
fn sampler_flags_are_the_clause() {
    let filters: Vec<u32> = [0u32, 1, 4, 5, 0x10, 0x11, 0x14, 0x15, 0x55].iter().flat_map(|b| [0, 0x80, 0x100, 0x180].map(|r| b | r)).collect();
    let lods = [0u32, 0x8000_0000, 0x3f80_0000, 1];
    let check = |s: Sampler| {
        let fields = |bit: u32| s.flags & bit != 0;
        let plain = (s.filter == s.filter & 0x100 || s.filter & !0x100 == 0x14) || s.filter & !0x180 == 0x14 && s.filter & 0x180 == 0x180 || s.filter == 0x180;
        let level = [s.min_lod, s.max_lod, s.bias].iter().all(|w| w << 1 == 0);
        let want = s.flags == 0
            || s.flags <= 3
                && s.border <= 4
                && (!fields(1) || s.border == 0 || s.border >= 3)
                && (!fields(2) || plain && level && [3, 4].contains(&s.address[0]) && [3, 4].contains(&s.address[1]));
        assert_eq!(verify(Version::V1_2, 0, &[], &[s]).is_ok(), want, "{s:?}");
        for ver in [Version::V1_0, Version::V1_1] {
            assert_eq!(verify(ver, 0, &[], &[s]), Ok(None), "{s:?}");
        }
    };
    let base = Sampler { address: [3, 3, 1], max_lod: 0, ..sampler(0) };
    for flags in (0..8u32).chain((3..32).map(|b| 1 << b)) {
        for border in 0..=6 {
            for &filter in &filters {
                for uv in 0..25u32 {
                    check(Sampler { flags, border, filter, address: [uv % 5 + 1, uv / 5 + 1, 1], ..base });
                }
            }
        }
        for min_lod in lods {
            for max_lod in lods {
                for bias in lods {
                    check(Sampler { flags, min_lod, max_lod, bias, ..base });
                }
            }
        }
    }
}

/// a description with room for one of each fault
#[derive(Clone)]
struct Desc {
    flags: u32,
    constants_type: Option<u32>,
    constants_vis: u32,
    cbv: (u32, u32, u32),
    table_vis: u32,
    ranges: [Range; 3],
    samplers: [Sampler; 2],
}

impl Desc {
    fn told(&self, ver: Version) -> Result<Option<String>, Option<String>> {
        let first = match self.constants_type {
            Some(ty) => Param::Other { ty, vis: self.constants_vis },
            None => Param::Constants { reg: 0, space: 0, n: 0, vis: self.constants_vis },
        };
        let (reg, vis, flags) = self.cbv;
        let ps = [first, Param::Desc { kind: DescKind::Cbv, reg, space: 0, vis, flags }, Param::Table { vis: self.table_vis, ranges: self.ranges.to_vec() }];
        told(ver, self.flags, &ps, &self.samplers)
    }
}

type Says = fn(&Desc) -> String;

/// one thing wrong each, in the order the clause checks them, and what is said of it
fn wrongs() -> Vec<(fn(&mut Desc), Says)> {
    vec![
        (|d| d.flags |= 0x1000, |d| format!("Unsupported bit-flag set (root signature flags {:x}).\n", d.flags)),
        (|d| d.flags |= 0x81, |d| format!("D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE combined with other flag(s) that don't make sense (root signature flags {:x}).\n", d.flags)),
        (|d| d.constants_vis = 9, |_| "Unsupported ShaderVisibility value 9 (root parameter [0]).\n".into()),
        (|d| d.constants_type = Some(12), |_| "Unsupported ParameterType value 12 (root parameter 0)\n".into()),
        (|d| d.cbv.1 = 8, |_| "Unsupported ShaderVisibility value 8 (root parameter [1]).\n".into()),
        (|d| d.cbv.2 |= 0x10, |d| format!("Unsupported bit-flag set (root descriptor flags {:x}).\n", d.cbv.2)),
        (|d| d.cbv.2 |= 0xc, |d| format!("Root descriptor flags cannot specify more than one DATA_* flag at a time (root descriptor flags {:x}).\n", d.cbv.2)),
        (|d| d.cbv.0 = 0, |_| "Shader register range of type CBV (root parameter [1], visibility ALL) overlaps with another shader register range (root parameter [0], visibility ALL).\n".into()),
        (|d| d.table_vis = 10, |_| "Unsupported ShaderVisibility value 10 (root parameter [2]).\n".into()),
        (|d| d.ranges[0].ty = 7, |_| "Unsupported RangeType value 7 (descriptor table slot [0], root parameter [2]).\n".into()),
        (|d| d.ranges[0].n = 0, |_| "NumDescriptors cannot be 0 (descriptor table slot [0], root parameter [2]).\n".into()),
        (|d| d.ranges[0].base = MANY, |_| "Overflow for shader register range: BaseShaderRegister=4294967295, NumDescriptor=3; (descriptor table slot [0], root parameter [2]).\n".into()),
        (|d| d.ranges[0].offset = MANY - 1, |_| "Overflow for descriptor range (descriptor table slot [0], root parameter [2])\n".into()),
        (|d| d.ranges[2].ty = 3, |_| "Samplers cannot be mixed with other resource types in a descriptor table (root parameter [2]).\n".into()),
        (|d| d.ranges[2].offset = MANY, |_| "Cannot append range with implicit lower bound after an unbounded range (descriptor table slot [2], root parameter [2]).\n".into()),
        (|d| d.ranges[0].flags |= 0x20, |d| format!("Unsupported bit-flag set (descriptor range flags {:x}).\n", d.ranges[0].flags)),
        (|d| d.ranges[0].flags |= 0x1_0001, |d| format!("Descriptor range flags cannot specify more than one DESCRIPTOR_* flag at a time (descriptor range flags {:x}).\n", d.ranges[0].flags)),
        (|d| d.ranges[0].flags |= 6, |d| format!("Descriptor range flags cannot specify more than one DATA_* flag at a time (descriptor range flags {:x}).\n", d.ranges[0].flags)),
        (|d| d.ranges[1].flags = 9, |_| "Descriptor range flags cannot specify DESCRIPTORS_VOLATILE with the DATA_STATIC flag at the same time (descriptor range flags 9). DATA_STATIC_WHILE_SET_AT_EXECUTE is fine to combine with DESCRIPTORS_VOLATILE, since DESCRIPTORS_VOLATILE still requires descriptors don't change during execution. \n".into()),
        (|d| d.ranges[2].base = 2, |_| "Shader register range of type SRV (root parameter [2], visibility PIXEL, descriptor table slot [2]) overlaps with another shader register range (root parameter[2], visibility PIXEL, descriptor table slot [0]).\n".into()),
        (|d| d.samplers[0].vis = 8, |_| "Unsupported ShaderVisibility value 8 (static sampler [0]).\n".into()),
        (|d| d.samplers[0].filter |= 2, |_| "Static sampler: Filter unrecognized.".into()),
        (|d| d.samplers[0].address[0] = 0, |_| "Static sampler: AddressU unrecognized.".into()),
        (|d| d.samplers[0].address[1] = 6, |_| "Static sampler: AddressV unrecognized.".into()),
        (|d| d.samplers[0].address[2] = 0, |_| "Static sampler: AddressW unrecognized.".into()),
        (|d| d.samplers[0].bias = 0xc180_1000, |_| "Static sampler: MipLODBias must be in the range [-16.000000 to 15.990000].  -16.007812 specified.".into()),
        (|d| d.samplers[0].aniso = 17, |_| "Static sampler: MaxAnisotropy must be in the range [0 to 16].  17 specified.".into()),
        (|d| d.samplers[0].cmp = 0, |_| "Static sampler: ComparisonFunc unrecognized.".into()),
        (|d| d.samplers[0].min_lod = NAN, |_| "Static sampler: MinLOD be in the range [-INF to +INF].  1.#QNAN0 specified.".into()),
        (|d| d.samplers[0].max_lod = 0xffc0_0000, |_| "MaxLOD be in the range [-INF to +INF].  -1.#IND00 specified.".into()),
        (|d| d.samplers[0].flags |= 4, |_| "Sampler flags contain invalid value. See D3D12_SAMPLER_FLAGS.".into()),
        (|d| d.samplers[1].reg = 0, |_| "Shader register range of type SAMPLER (static sampler [1], visibility VERTEX) overlaps with another shader register range (static sampler [0], visibility ALL).\n".into()),
    ]
}

/// D3D12.ROOTSIG.TEXT: a description that may hold each of 32 faults at once, with every set of
/// at most four of them: 1.2 says the first by the clause's order; 1.1 says the same but
/// nothing of an unknown parameter type (refused first) and does not see 1.2's sampler flags; a
/// description without any is taken with the word about constants of no values
#[test]
fn the_first_fault_is_told() {
    let wrongs = wrongs();
    let good = Desc {
        flags: 0,
        constants_type: None,
        constants_vis: 0,
        cbv: (1, 0, 0),
        table_vis: 5,
        ranges: [Range { n: 3, ..range(0, 0) }, Range { n: MANY, ..range(1, 0) }, Range { offset: 9, ..range(0, 9) }],
        samplers: [Sampler { filter: 0x80, ..sampler(0) }, Sampler { vis: 1, ..sampler(1) }],
    };
    let (ty, sampler_flags) = (3, 30);
    let mut sets: Vec<Vec<usize>> = vec![vec![]];
    let mut from = 0;
    for _ in 0..4 {
        let to = sets.len();
        for k in from..to {
            let next = sets[k].last().map_or(0, |last| last + 1);
            for w in next..wrongs.len() {
                sets.push([sets[k].clone(), vec![w]].concat());
            }
        }
        from = to;
    }
    assert_eq!(sets.len(), 1 + 32 + 496 + 4960 + 35960);
    for set in &sets {
        let mut desc = good.clone();
        for &w in set {
            wrongs[w].0(&mut desc);
        }
        let word = Ok(Some("Root constants Num32BitValues should be > 0.\n".to_owned()));
        let of = |w: Option<&usize>| w.map_or(word.clone(), |&w| Err(Some(wrongs[w].1(&desc))));
        assert_eq!(desc.told(Version::V1_2), of(set.first()), "{set:?}");
        let old = if set.contains(&ty) { Err(None) } else { of(set.iter().find(|w| **w != sampler_flags)) };
        assert_eq!(desc.told(Version::V1_1), old, "{set:?} at 1.1");
    }
}

/// D3D12.ROOTSIG.TEXT: which of the bindings met is named: three apart (registers 0, 4 and 8 in
/// every order), of every three visibilities, and one over them all of every visibility
#[test]
fn the_binding_named_is_the_clause() {
    let names = ["ALL", "VERTEX", "HULL", "DOMAIN", "GEOMETRY", "PIXEL", "AMPLIFICATION", "MESH"];
    for turn in [[0, 4, 8], [0, 8, 4], [4, 0, 8], [4, 8, 0], [8, 0, 4], [8, 4, 0]] {
        for stages in 0..512usize {
            let stages = [stages & 7, stages >> 3 & 7, stages >> 6];
            for new in 0..8usize {
                let table = |vis: usize, n: u32, base: u32| Param::Table { vis: vis as u32, ranges: vec![Range { n, ..range(0, base) }] };
                let ps = [table(stages[0], 2, turn[0]), table(stages[1], 2, turn[1]), table(stages[2], 2, turn[2]), table(new, 16, 0)];
                let met = |k: &usize| new == 0 || stages[*k] == 0 || stages[*k] == new;
                // (its own visibility first, then the least, then the least register)
                let own = (0..3).filter(met).filter(|k| stages[*k] == new).min_by_key(|k| turn[*k]);
                let named = own.or_else(|| (0..3).filter(met).min_by_key(|k| (stages[*k], turn[*k])));
                let want = match named {
                    None => Ok(None),
                    Some(k) => Err(Some(format!(
                        "Shader register range of type SRV (root parameter [3], visibility {}, descriptor table slot [0]) overlaps with another shader register range (root parameter[{k}], visibility {}, descriptor table slot [0]).\n",
                        names[new],
                        names[if new == 0 { 0 } else { stages[k] }]
                    ))),
                };
                assert_eq!(told(Version::V1_1, 0, &ps, &[]), want, "{turn:?} {stages:?} {new}");
            }
        }
    }
}

/// a case's answers from the model, as the executor prints them (x86 or x86-64)
fn run(arch: u32, line: &str) -> Vec<String> {
    kikizake::model::set_arch(arch);
    let c = kikizake::case::parse_cases(&format!("case law\n{line}\nend\n"));
    let r = kikizake::model::run_case(&c[0]).unwrap();
    kikizake::model::set_arch(32);
    r
}

/// D3D12.ROOTSIG.ARGS: both serializers, every pointer given or NULL, versions 0..5 and 2^32 - 1,
/// a description of no parameters with good and bad flags, in both processes
#[test]
fn the_pointers_are_the_clause() {
    for arch in [32, 64] {
        for old in [false, true] {
            for given in 0..8u32 {
                for version in [0, 1, 2, 3, 4, 5, MANY] {
                    for flags in [1u32, 0x1000] {
                        let word = |bit: u32, word: &'static str| if given & bit == 0 { "null" } else { word };
                        let got = run(arch, &format!("rootser12 {} {} {} {} {version} {flags}", if old { "old" } else { "new" }, word(1, "desc"), word(2, "blob"), word(4, "error")));
                        let mut words = got[0].split(' ');
                        let (hr, blob, error) = (words.nth(2).unwrap(), words.nth(1).unwrap(), words.nth(1).unwrap());
                        let known = if old { version == 1 } else { (1..=3).contains(&version) };
                        let here = given & 3 == 3;
                        let taken = here && known && flags == 1;
                        assert_eq!(hr, if taken { "00000000" } else { "80070057" }, "{got:?}");
                        assert_eq!(blob, if taken { "made" } else if here && !old { "null" } else { "kept" }, "{got:?}");
                        // (the versioned entry has nothing to say of a version)
                        let says = here && !taken && (known || old);
                        assert_eq!(error, if !here || given & 4 == 0 { "kept" } else if says { "made" } else { "null" }, "{got:?}");
                        let text = got.iter().find_map(|l| l.strip_prefix("ser says "));
                        assert_eq!(text.is_some(), error == "made", "{got:?}");
                        if let (Some(text), false) = (text, known) {
                            assert!(text.ends_with(&format!("unsupported root signature version ({version})\\n")), "{text}");
                        }
                    }
                }
            }
        }
    }
}

fn whole() -> (Vec<Param>, Vec<Sampler>) {
    let ps = vec![
        Param::Constants { reg: 9, space: 8, n: 4, vis: 5 },
        Param::Table { vis: 0, ranges: vec![Range { flags: 4, ..range(0, 1) }, Range { flags: 1, offset: 9, ..range(1, 7) }] },
        Param::Desc { kind: DescKind::Srv, reg: 40, space: 1, vis: 1, flags: 8 },
        Param::Table { vis: 5, ranges: vec![Range { flags: 1, ..range(3, 5) }] },
        Param::Table { vis: 4, ranges: vec![] },
    ];
    (ps, vec![Sampler { flags: 1, border: 3, ..sampler(60) }, sampler(61)])
}

fn put(blob: &mut [u8], at: usize, word: u32) {
    blob[at..at + 4].copy_from_slice(&word.to_le_bytes());
}

/// a container's checksum taken out: sixteen zeros, which are not looked at
fn unsummed(mut blob: Vec<u8>) -> Vec<u8> {
    blob[4..20].fill(0);
    blob
}

/// D3D12.ROOTSIG.CONTAINER: the blob of a small root signature: each word of the container's own
/// (magic, version, size, parts, offset, tag, the part's size) at every value 0..600, each bit
/// alone and each value one bit from the right one; every length; the checksum one bit wrong and
/// of sixteen equal bytes of every value; the part's size 1 to 599 short of 2^32; two parts, the first of every length 0..40, the second
/// 0..40 bytes from it: taken exactly by the clause
#[test]
fn containers_are_the_clause() {
    let summed = dxbc(b"RTS0", &rts0(Version::V1_1, 1, &[], &[sampler(3)]));
    let good = unsummed(summed.clone());
    let len = good.len() as u32;
    let part = len - 44;
    for wide in [Wide::X86, Wide::X64] {
        let taken = |blob: &[u8]| match read(blob, wide) {
            Ok(_) => true,
            Err(Unread::Refused) => false,
            Err(Unread::Before) => panic!("no offset here lies before the blob"),
        };
        assert!(taken(&summed) && taken(&good));
        for (at, right) in [(0, 0x4342_5844), (20, 1), (24, len), (28, 1), (32, 36), (36, u32::from_le_bytes(*b"RTS0")), (40, part)] {
            for v in (0..600u32).chain((0..32).flat_map(|b| [1 << b, right ^ (1 << b)])) {
                let mut blob = good.clone();
                put(&mut blob, at, v);
                // (a part a byte past the container is taken; one cut short loses its sampler)
                assert_eq!(taken(&blob), v == right || at == 40 && v == part + 1, "{at} {v:#x}");
            }
        }
        // (an end past 2^32 comes round in a 64-bit process: the part is at 44)
        for back in 1..600u32 {
            let mut blob = good.clone();
            put(&mut blob, 40, back.wrapping_neg());
            assert_eq!(taken(&blob), wide == Wide::X64 && back < 44, "a size of -{back}");
        }
        for n in 0..good.len() {
            assert!(!taken(&good[..n]), "{n} bytes");
        }
        for bit in 0..128 {
            let mut blob = summed.clone();
            blob[4 + bit / 8] ^= 1 << (bit % 8);
            assert!(!taken(&blob), "checksum bit {bit}");
        }
        for byte in 0..=255u8 {
            let mut blob = summed.clone();
            blob[4..20].fill(byte);
            assert_eq!(taken(&blob), byte <= 2, "checksum of {byte}");
        }
        for first in 0..40usize {
            for gap in 0..40usize {
                let mut blob = good[..32].to_vec();
                let second = 40 + 8 + first + gap;
                blob.extend(40u32.to_le_bytes());
                blob.extend((second as u32).to_le_bytes());
                blob.extend(b"XXXX");
                blob.extend((first as u32).to_le_bytes());
                blob.resize(second, 0);
                blob.extend_from_slice(&good[36..]);
                let size = blob.len() as u32;
                put(&mut blob, 24, size);
                put(&mut blob, 28, 2);
                assert_eq!(taken(&blob), gap == 0, "{first} {gap}");
            }
        }
    }
}

/// D3D12.ROOTSIG.READ and READAT: a root signature of every parameter kind and two samplers, and
/// each parameter alone, at every version with flags 0, 0x1d and 0x8000001d: what is read is
/// what was written but the root flags' top bit; at each version it has that version's flags,
/// 1.0's turned into the volatile ones
#[test]
fn what_is_written_is_read() {
    let (all, ss) = whole();
    let mut lists: Vec<Vec<Param>> = all.iter().map(|p| vec![p.clone()]).collect();
    lists.push(vec![]);
    lists.push(all);
    for wide in [Wide::X86, Wide::X64] {
        for ps in &lists {
            for ns in 0..=2 {
                for own in VERSIONS {
                    for flags in [0u32, 0x1d, 0x8000_001d] {
                        let root = read(&dxbc(b"RTS0", &rts0(own, flags, ps, &ss[..ns])), wide).unwrap();
                        for to in VERSIONS {
                            // (a flag's value: the written one, what 1.0 becomes, or none)
                            let flag = |written: u32, volatile: u32| match (own, to) {
                                (_, Version::V1_0) => 0,
                                (Version::V1_0, _) => volatile,
                                _ => written,
                            };
                            let params = ps
                                .iter()
                                .map(|p| match p {
                                    Param::Table { vis, ranges } => {
                                        Param::Table { vis: *vis, ranges: ranges.iter().map(|r| Range { flags: flag(r.flags, if r.ty == 3 { 1 } else { 3 }), ..*r }).collect() }
                                    }
                                    Param::Desc { kind, reg, space, vis, flags } => Param::Desc { kind: *kind, reg: *reg, space: *space, vis: *vis, flags: flag(*flags, 2) },
                                    p => p.clone(),
                                })
                                .collect();
                            let both = own == Version::V1_2 && to == Version::V1_2;
                            let samplers = ss[..ns].iter().map(|s| Sampler { flags: if both { s.flags } else { 0 }, ..*s }).collect();
                            assert_eq!(root.at(to), Root { version: to, flags: flags & 0x1d, params, samplers });
                        }
                        assert_eq!(root.at(own).version, root.version);
                    }
                }
            }
        }
    }
}

/// D3D12.ROOTSIG.READ: a part of one parameter of each kind and a sampler, at every version: the
/// payload's, the ranges' and the samplers' offsets at every value 0 to past the part and the 64
/// before 2^32: taken exactly where the bytes end by the part's end, an end past 2^32 coming
/// round (and one short of it lying before) in a 32-bit process; every parameter type 0..64;
/// every version word 0..64
#[test]
fn offsets_end_by_the_parts_end() {
    let kinds = [
        (Param::Constants { reg: 9, space: 8, n: 4, vis: 5 }, [12u32; 3]),
        (Param::Desc { kind: DescKind::Uav, reg: 40, space: 1, vis: 1, flags: 8 }, [8, 12, 12]),
        (Param::Table { vis: 5, ranges: vec![range(0, 5)] }, [8; 3]),
    ];
    for (p, sizes) in &kinds {
        for (ver, len) in zip_eq(VERSIONS, *sizes) {
            let good = unsummed(dxbc(b"RTS0", &rts0(ver, 0, std::slice::from_ref(p), &[sampler(3)])));
            let size = good.len() as u32 - 44;
            let word = |blob: &[u8], at: u32| u32::from_le_bytes(blob[44 + at as usize..48 + at as usize].try_into().unwrap());
            let (number, payload) = (ver as u32 + 1, word(&good, 32));
            let mut fields = vec![(32, len), (16, if number == 3 { 56 } else { 52 })];
            if matches!(p, Param::Table { .. }) {
                fields.push((payload + 4, if number == 1 { 20 } else { 24 }));
            }
            for (field, len) in fields {
                for at in (0..size + 8).chain(MANY - 63..=MANY) {
                    let mut blob = good.clone();
                    put(&mut blob, 44 + field as usize, at);
                    // (a table read elsewhere has other ranges: only its payload's own end is
                    // this law's, so its count is asked where it reads none)
                    if field == 32 && matches!(p, Param::Table { .. }) {
                        let there = (at as usize).checked_add(48).and_then(|end| blob.get(end - 4..end));
                        if there.is_none_or(|n| n != [0; 4]) {
                            continue;
                        }
                    }
                    let end = u64::from(at) + u64::from(len);
                    let long = end <= u64::from(size);
                    assert_eq!(read(&blob, Wide::X64).is_ok(), long, "{p:?} {number} {field} {at:#x}");
                    assert_eq!(read(&blob, Wide::X86).is_ok(), long || at >= MANY - 63, "{p:?} {number} {field} {at:#x} x86");
                }
            }
            for v in 0..64 {
                let mut blob = good.clone();
                put(&mut blob, 44, v);
                if v == 0 || v > 3 {
                    assert_eq!(read(&blob, Wide::X86), Err(Unread::Refused), "version {v}");
                }
                let mut blob = good.clone();
                put(&mut blob, 44 + 24, v);
                if v > 4 {
                    assert_eq!(read(&blob, Wide::X86), Err(Unread::Refused), "type {v}");
                }
            }
        }
    }
}
