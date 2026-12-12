//! Full packed fields of the D3D9 texel decoders and the D3DX9 alpha encoders.

use kikizake::model::d3d9draw::{dxt_block_texel, palette_texel, to_rgba};
use kikizake::{case::checked_cases, model, spec};

#[test]
fn palette_sources_and_missing_channels() {
    spec::take();
    for alpha in 0..=255u8 {
        for flags in 0..=255u8 {
            let entry = [flags ^ 0x36, flags ^ 0xa1, flags ^ 0xde, flags];
            assert_eq!(palette_texel(41, alpha, entry), entry);
            assert_eq!(palette_texel(40, alpha, entry), [entry[0], entry[1], entry[2], alpha]);
        }
        let v = f64::from(alpha) / 255.0;
        for (fmt, input, expected) in [
            (28, vec![(b'a', v)], [0.0, 0.0, 0.0, v]),
            (50, vec![(b'l', v)], [v, v, v, 1.0]),
            (51, vec![(b'a', 1.0 - v), (b'l', v)], [v, v, v, 1.0 - v]),
            (111, vec![(b'r', v)], [v, 1.0, 1.0, 1.0]),
            (112, vec![(b'r', v), (b'g', 1.0 - v)], [v, 1.0 - v, 1.0, 1.0]),
            (60, vec![(b'u', -v), (b'v', v)], [-v, v, 1.0, 1.0]),
            (61, vec![(b'u', -v), (b'v', v), (b'l', 1.0 - v)], [-v, v, 1.0 - v, 1.0]),
        ] {
            assert_eq!(to_rgba(fmt, &input), expected);
        }
    }
    let hits = spec::take();
    assert!(hits.contains("D3D9.TEX.PALETTE") && hits.contains("D3D9.TEX.MISSING"));
}

// Repeat each field's bit pattern to eight bits, independently of shifts.
fn rgb565(value: u16) -> [u32; 3] {
    [(11, 32u32), (5, 64), (0, 32)].map(|(shift, levels)| {
        let v = (u32::from(value) >> shift) % levels;
        (v * (levels + 1) * 256) / (levels * levels)
    })
}

/// Every 565 value against its complement, both endpoint orders, all
/// 16 selector positions, and every pair of interpolated alpha bytes.
#[test]
fn packed_dxt_selectors_decode_in_row_order() {
    spec::take();
    for value in 0..=u16::MAX {
        let mut block = [0; 16];
        block[8..10].copy_from_slice(&value.to_le_bytes());
        block[10..12].copy_from_slice(&(!value).to_le_bytes());
        block[12..].fill(0xe4); // indices 0,1,2,3 in each row
        let (a, b) = (rgb565(value), rgb565(!value));
        let [p, q] = value.to_le_bytes().map(u32::from);
        for kind in 1..=5 {
            if kind <= 3 {
                block[..8].copy_from_slice(&0xfedc_ba98_7654_3210u64.to_le_bytes());
            } else {
                block[..2].copy_from_slice(&value.to_le_bytes());
                block[2..8].copy_from_slice(&[0x88, 0xc6, 0xfa, 0x88, 0xc6, 0xfa]); // indices 0..7 twice
            }
            let input = if kind == 1 { &block[8..] } else { &block[..] };
            let three = kind == 1 && value < !value;
            for t in 0..16 {
                let mut color = [0u32; 4];
                for k in 0..3 {
                    let (x, y) = (a[k], b[k]);
                    color[k] = match (t % 4, three) {
                        (0, _) => x,
                        (1, _) => y,
                        (2, true) => (x + y) / 2,
                        (_, true) => 0,
                        (2, _) => (256 * x + 85 * y - 85 * x) / 256,
                        _ => (256 * y + 85 * x - 85 * y) / 256,
                    };
                }
                color[3] = match (kind, t % 8) {
                    (1, _) => if three && t % 4 == 3 { 0 } else { 255 },
                    (2 | 3, _) => t * 17,
                    (_, 0) => p,
                    (_, 1) => q,
                    (_, 6) if p <= q => 0,
                    (_, 7) if p <= q => 255,
                    (_, i) => {
                        let n = if p > q { 7.0 } else { 5.0 };
                        let delta = (f64::from(q) - f64::from(p)) * f64::from(i - 1) / n;
                        (f64::from(p) + delta).round() as u32
                    }
                };
                assert_eq!(dxt_block_texel(kind, input, t), Some(color), "{kind} {value} {t}");
            }
        }
    }
    assert!(spec::take().contains("D3D9.TEX.DXT"));
}

/// Every alpha byte at every position in one block. DXT1 selects
/// transparent black below half, DXT2/3 encode independent nibbles,
/// and DXT4/5 preserve uniform alpha. Black RGB isolates the alpha code.
#[test]
fn d3dx_block_alpha_survives_the_packed_layout() {
    for arch in [32, 64] {
        model::set_arch(arch);
        for kind in 1..=5 {
            let format = u32::from_le_bytes([b'D', b'X', b'T', b'0' + kind]);
            for alpha in 0..=255u8 {
                let values: [u8; 16] = std::array::from_fn(|i| if kind < 4 { alpha ^ (17 * i as u8) } else { alpha });
                let src: String = values.iter().map(|a| format!("000000{a:02x}")).collect();
                let input = format!("case block\ndevice swvp\nx9loadtex {format} 21 4 4 b:{src} 1\nend\n");
                spec::take();
                let out = model::run_case(&checked_cases(&input).unwrap()[0]).unwrap();
                assert!(spec::take().contains("D3DX9.LOAD.DXTENC"));
                assert_eq!(out.len(), 3);
                assert_eq!(out[1], if kind == 1 { "px rt 4 4 -8" } else { "px rt 4 4 -16" });
                let bytes: Vec<u8> = (0..out[2].len()).step_by(2)
                    .map(|i| u8::from_str_radix(&out[2][i..i + 2], 16).unwrap()).collect();
                let fields = u64::from_le_bytes(bytes[..8].try_into().unwrap());
                for (i, value) in values.into_iter().enumerate() {
                    match kind {
                        1 => assert_eq!(fields >> (32 + 2 * i) & 3 == 3, value < 128),
                        2 | 3 => assert_eq!(fields >> (4 * i) & 15, (u64::from(value) + 8) / 17),
                        _ => {
                            let code = fields >> (16 + 3 * i) & 7;
                            let got = match code {
                                0 | 1 => bytes[code as usize],
                                6 if bytes[0] <= bytes[1] => 0,
                                7 if bytes[0] <= bytes[1] => 255,
                                _ => panic!("uniform alpha {value} stored as {bytes:?}"),
                            };
                            assert_eq!(got, value, "{arch} DXT{kind} {alpha}");
                        }
                    }
                }
            }
        }
    }
    model::set_arch(32);
}
