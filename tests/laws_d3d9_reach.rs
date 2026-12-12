//! Finite checks of the Direct3D 9 runtime layout and texture stage rules.
//! Construct declarations directly in wire order, independently of the model's
//! conversion to D3DX declarations and subsequent insertion and offset changes.

use kikizake::model::d3d9draw::{set_fvf, stage_plan, stage_value, AlphaRule, DeclFrom, StageDesc, StageIn, Step};
use kikizake::model::d3dx9::{decl_fvf, Elem};
use kikizake::spec;

// FLOAT1..FLOAT4, D3DCOLOR, UBYTE4.
const FIELD_SIZE: [u32; 6] = [4, 8, 12, 16, 4, 4];

fn layout(f: u32) -> Vec<Elem> {
    let mut elements = Vec::new();
    let mut offset = 0;
    let mut field = |ty: u32, usage: u32, index: u32| {
        elements.push((offset << 16, ty | usage << 16 | index << 24));
        offset += FIELD_SIZE[ty as usize];
    };

    match f & 0x400e {
        0x4002 => field(3, 0, 0), // XYZW
        4 => field(3, 9, 0), // XYZRHW
        2 => field(2, 0, 0),
        pos @ (6 | 8 | 10 | 12 | 14) => {
            field(2, 0, 0);
            let slots = pos / 2 - 2;
            // UBYTE4 takes precedence over D3DCOLOR. With neither flag,
            // a fifth slot is a single float with BLENDINDICES usage.
            let indices = match f & 0x9000 {
                0x1000 | 0x9000 => Some(5),
                0x8000 => Some(4),
                _ if slots == 5 => Some(0),
                _ => None,
            };
            let weights = slots - u32::from(indices.is_some());
            if weights != 0 {
                field(weights - 1, 1, 0);
            }
            if let Some(ty) = indices {
                field(ty, 2, 0);
            }
        }
        _ => {}
    }
    for (bit, ty, usage, index) in [(4, 2, 3, 0), (5, 0, 4, 0), (6, 4, 10, 0), (7, 4, 10, 1), (13, 0, 11, 0)] {
        if f & (1 << bit) != 0 {
            field(ty, usage, index);
        }
    }
    let mut sizes = f >> 16;
    for i in 0..(f >> 8 & 15) {
        // The two-bit size field encodes (components - 2) modulo four.
        // Once the eight fields are consumed all subsequent sets are FLOAT2.
        field((sizes + 1) % 4, 5, i);
        sizes >>= 2;
    }
    elements
}

/// All low words with each of the four uniform coordinate sizes in the
/// active slots (including the Lean runtime_decl domain). All high words
/// separately for XYZ with eight sets, and XYZB5 and XYZW with 15 sets,
/// normal, point size, both colors, and fog.
#[test]
fn runtime_fvf_fields_and_offsets_are_exact() {
    spec::take();
    // SetFVF(0) preserves the initial state without requesting a declaration.
    assert_eq!(kikizake::model::d3d9draw::fvf_runtime_decl(0), Ok(None));
    let check = |f| {
        let expected = (f != 0).then(|| layout(f));
        let actual = set_fvf(f, (0, None, DeclFrom::Fvf)).unwrap();
        assert_eq!(actual, (f, expected, DeclFrom::Fvf), "FVF {f:#010x}");
    };
    for word in 0..=0xffffu32 {
        let bits = 2 * (word >> 8 & 15).min(8);
        let active = (1 << bits) - 1;
        for code in 0..4 {
            check(word | (((0x5555 * code) & active) << 16));
        }
        for flags in [0x0802, 0x2ffe, 0x6ff3] {
            check(word << 16 | flags);
        }
    }
    let hits = spec::take();
    for id in ["D3D9.FVF.DECL", "D3D9.FVF.TEXCOUNT", "D3D9.FVF.BLEND5"] {
        assert!(hits.contains(id), "{id}");
    }
}

/// Change one field of a fully populated, valid 15-element declaration.
/// Every stream and offset word except the packed value and the stream
/// terminator, every out-of-turn set index, and each adjacent transposition.
#[test]
fn unpacked_and_out_of_order_elements_are_refused() {
    const INVALID_CALL: u32 = 0x8876_086c;
    let f = 0xe4e4_18fe;
    let mut e = layout(f);
    assert_eq!(e.len(), 15);
    assert_eq!(decl_fvf(&e), Ok(f));
    spec::take();
    for i in 0..e.len() {
        let (packed, desc) = e[i];
        for word in 0..=0xffff {
            if word != 0 && word != 0xff {
                e[i].0 = packed | word;
                assert_eq!(decl_fvf(&e), Err(INVALID_CALL), "stream {word} at {i}");
            }
            if word != packed >> 16 {
                e[i].0 = word << 16;
                assert_eq!(decl_fvf(&e), Err(INVALID_CALL), "offset {word} at {i}");
            }
        }
        e[i].0 = packed;
        if desc >> 16 & 255 == 5 {
            for index in 0..=255 {
                if index != desc >> 24 {
                    e[i].1 = desc & 0x00ff_ffff | index << 24;
                    assert_eq!(decl_fvf(&e), Err(INVALID_CALL), "set {index} at {i}");
                }
            }
            e[i].1 = desc;
        }
        if i > 0 {
            // Repack so that the semantic order is the only error.
            let mut swapped = e.clone();
            let size = FIELD_SIZE[(desc & 255) as usize];
            swapped[i - 1].1 = desc;
            swapped[i] = (e[i - 1].0 + (size << 16), e[i - 1].1);
            assert_eq!(decl_fvf(&swapped), Err(INVALID_CALL), "swap at {i}");
        }
    }
    assert_eq!(decl_fvf(&layout(0x000e)), Err(INVALID_CALL), "FLOAT1 indices");
    assert!(spec::take().contains("D3DX9.DECLFVF.INVALID"));
}

/// Zero and every byte opcode past LERP, plus full-word boundary cases. Exercise
/// both channels in every stage, sweeping three distinct register values
/// through all 256 bytes. The remaining SELECTARG1 stages must still run.
#[test]
fn operations_past_lerp_preserve_the_chain() {
    spec::take();
    for op in (27..=255).chain([0, 256, 0x7fff_ffff, 0x8000_0000, u32::MAX]) {
        for st in 0..8 {
            for alpha in [false, true] {
                let mut chain = [StageDesc { cop: 2, aop: 2, reads_cur: true, ..Default::default() }; 8];
                if alpha {
                    chain[st].aop = op;
                } else {
                    chain[st].cop = op;
                }
                let plan = stage_plan(&chain);
                assert_eq!(plan.len(), 8);
                for (i, step) in plan.into_iter().enumerate() {
                    assert_eq!(step, Step::Run { st: i as u32, moved: false, alpha: AlphaRule::Op(chain[i].aop), premod: false });
                }

                for byte in 0..=255u8 {
                    let da = f32::from(byte) / 255.0;
                    let ca = f32::from(byte ^ 0x55) / 255.0;
                    let cur = f32::from(byte ^ 0xaa) / 255.0;
                    let input = StageIn {
                        op, st: st as u32, alpha, da, ca, cur,
                        a0: 0.125, a1: 0.25, a2: 0.375, a1a: 0.5, ta: 0.625, fa: 0.75,
                    };
                    let first = [0.0, if op == 32 { 1.0 } else { da }];
                    let later = [cur, ca];
                    let expected = if st == 0 { first } else { later }[alpha as usize];
                    assert_eq!(stage_value(input).unwrap().to_bits(), expected.to_bits(), "op {op}, stage {st}, alpha {alpha}, byte {byte}");
                }
            }
        }
    }
    let hits = spec::take();
    for id in ["D3D9.STAGE.PASTOP", "D3D9.STAGE.OPEN"] {
        assert!(hits.contains(id));
    }
}

/// All low words and all four uniform coordinate sizes. D3DX rejects
/// reserved flags (including XYZW), more than eight texture sets and
/// five weights with no index slot. Check the entire declaration otherwise.
#[test]
fn d3dx_declaration_refusals_are_exact() {
    use kikizake::model::d3dx9::fvf_decl;
    spec::take();
    for low in 0..=0xffffu32 {
        let reserved = low & 1 != 0 || low & 0x2000 != 0 || low & 0x4000 != 0;
        let sets = (low >> 8) % 16;
        let five_weights = low & 0xe == 14 && low & 0x9000 == 0;
        for high in [0, 0x5555, 0xaaaa, 0xffff] {
            let f = low | high << 16;
            let expected = if reserved || sets > 8 || five_weights { Err(0x8876_086c) } else { Ok(layout(f)) };
            assert_eq!(fvf_decl(f), expected, "FVF {f:#010x}");
        }
    }
    let hits = spec::take();
    for id in ["D3DX9.FVFDECL.RESERVED", "D3DX9.FVFDECL.TEXCOUNT", "D3DX9.FVFDECL.POSITION"] {
        assert!(hits.contains(id), "{id}");
    }
}
