//! Bit-level contracts of the UINT8 fields, address modes and LODs.
use kikizake::model::d3d11::{Kind, default_desc, normalize};

/// Every value of each padding byte, each valid mask, every active target,
/// and every possible pair of stencil mask bytes with complementary padding.
#[test]
fn mask_padding_does_not_reach_getdesc() {
    let mut blend = default_desc(Kind::Blend);
    blend[1] = 1;
    for target in 0..8 {
        let pos = 9 + 8 * target;
        for mask in 0..16 {
            blend[pos] = mask;
            let expected = normalize(Kind::Blend, &blend).unwrap();
            for byte in 0..=255 {
                for shift in [8, 16, 24] {
                    blend[pos] = mask | byte << shift;
                    assert_eq!(normalize(Kind::Blend, &blend).as_ref(), Some(&expected));
                }
            }
        }
        blend[pos] = 15;
    }
    let mut depth = default_desc(Kind::Depth);
    depth[3] = 1;
    for masks in 0..=65535 {
        depth[4] = masks | (!masks << 16);
        assert_eq!(normalize(Kind::Depth, &depth).unwrap()[4], masks);
    }
}

/// All address-mode triples and every sign and exponent with the
/// smallest and largest mantissas and the two quiet-bit endpoints.
#[test]
fn sampler_border_retains_bit_patterns() {
    let mut d = default_desc(Kind::Sampler);
    for u in 1..=5 {
        for v in 1..=5 {
            for w in 1..=5 {
                d[1..4].copy_from_slice(&[u, v, w]);
                for high in 0..512 {
                    let base = high << 23;
                    let rgba = [base, base | 1, base | 0x400000, base | 0x7fffff];
                    d[7..11].copy_from_slice(&rgba);
                    let expected = if u == 4 || v == 4 || w == 4 { rgba } else { [0; 4] };
                    assert_eq!(normalize(Kind::Sampler, &d).unwrap()[7..11], expected);
                }
            }
        }
    }
}

/// Integrate the bit-level LOD proof with descriptor field decoding.
#[test]
fn sampler_lod_words_reach_the_right_fields() {
    let mut d = default_desc(Kind::Sampler);
    for bits in (0x417f_0000..=0x4180_ffff).chain(0xc17f_0000..=0xc180_ffff) {
        d[4] = bits;
        assert_eq!(normalize(Kind::Sampler, &d).is_some(), bits <= 0x417f_d70a || (0xc17f_0000..=0xc180_0000).contains(&bits));
    }
    for field in [4, 11, 12] {
        d = default_desc(Kind::Sampler);
        for sign in [0, 0x8000_0000] {
            for mantissa in 0..=65535 {
                d[field] = sign | 0x7f80_0000 | mantissa;
                assert_eq!(normalize(Kind::Sampler, &d).is_some(), field != 4 && mantissa == 0);
            }
        }
    }
}
