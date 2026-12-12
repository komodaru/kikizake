//! WARP conversion and format-table laws. Encoding tests cover the
//! model's numeric contract. The table test separately checks all
//! recorded Windows responses on each target architecture.
use kikizake::model::{
    d3dres::{Dev, fmt_line},
    dxgiconv::{decode, encode, from_rgb9e5, to_rgb9e5},
    dxgifmt::format,
};

/// Every recorded CheckFormatSupport row on both architectures. The
/// generated support table is keyed by device and level. Derive the
/// expected responses directly from Windows, including error columns.
/// Unrecorded formats and feature levels are outside this law.
#[test]
fn measured_format_tables_in_full() {
    for arch in [32, 64] {
        for api in [10, 11] {
            let file = std::fs::read_to_string(format!("golden/d3d{api}res-{arch}/stdout.txt")).unwrap();
            let mut devices = vec![(Dev::D10, "10")];
            let levels = [
                (0x9100, "9_1"),
                (0x9200, "9_2"),
                (0x9300, "9_3"),
                (0xa000, "10_0"),
                (0xa100, "10_1"),
                (0xb000, "11_0"),
                (0xb100, "11_1"),
            ];
            if api == 11 {
                devices.clear();
            }
            for (level, label) in levels {
                if api == 11 {
                    devices.push((Dev::D11(level), label));
                } else if level < 0xb000 {
                    devices.push((Dev::D101(level), label));
                }
            }
            for (device, level) in devices {
                let title = format!("case fmt-{level}");
                let mut rows = file.lines().skip_while(|line| *line != title);
                assert_eq!(rows.next(), Some(title.as_str()));
                assert!(rows.next().unwrap().ends_with(" ok"));
                for id in (0..=133).chain([191, 1 << 31, u32::MAX]) {
                    let row = rows.next().unwrap();
                    assert_eq!(fmt_line(device, id).unwrap(), row, "{arch} {device:?} {id}");
                }
                assert!(rows.next().is_none_or(|s| s.starts_with("case ")));
            }
        }
    }
}

// Reconstruct a positive finite value directly from the exponent and
// fraction fields. For the upper edge of the last interval use 65536.
fn value(code: u32, m: u32) -> f32 {
    let exp = code >> m;
    let frac = code & ((1 << m) - 1);
    if exp == 0 {
        frac as f32 * 2.0_f32.powi(-14 - m as i32)
    } else {
        f32::from_bits(((exp + 112) << 23) | (frac << (23 - m)))
    }
}

/// All finite output codes of R16_FLOAT and each R11G11B10_FLOAT
/// channel. For each interval test the exact value, its midpoint and
/// the last binary32 value before the next code, with both signs.
/// Decode the exact stored field and check the other fields stay zero.
#[test]
fn floating_code_intervals() {
    for (id, lane, offset, m) in [(54, 0, 0, 10), (26, 0, 0, 6), (26, 1, 11, 6), (26, 2, 22, 5)] {
        let f = format(id).unwrap();
        let signed = id == 54;
        for code in 0..31 << m {
            let lo = value(code, m);
            let hi = value(code + 1, m);
            for negative in [true, false] {
                let sign = if negative { -1. } else { 1. };
                let field = if !negative {
                    code
                } else if signed {
                    code | 0x8000
                } else {
                    0
                };
                let word: u32 = field << offset;
                let bytes = word.to_le_bytes();
                let expected = &bytes[..if signed { 2 } else { 4 }];
                for x in [lo, (lo + hi) / 2., hi.next_down()] {
                    let mut c = [0.; 4];
                    c[lane] = x * sign;
                    assert_eq!(encode(f, c).unwrap(), expected, "{id} {lane} {code} {x} {negative}");
                }
                let raw = decode(f, expected).unwrap();
                let read = if !signed && negative { 0. } else { sign * lo };
                assert_eq!(raw[lane], read.to_bits());
            }
        }
    }
}

/// Every RGB9E5 exponent, mantissa and channel. A fixed 256 in the
/// neighboring channel selects the exponent exactly. Exhaust all
/// within-exponent halfway cases for the assumed write rule. Windows'
/// measured ld-67 validates reads, while clear-67-* has no valid RTV.
#[test]
fn shared_exponent_codes_and_ties() {
    for e in 0..32 {
        let scale = 2.0f32.powi(e - 24);
        for lane in 0..3 {
            let next = (lane + 1) % 3;
            for m in 0..=511_u32 {
                let pack = |field: u32| ((e as u32) << 27) | (field << (9 * lane)) | (256 << (9 * next));
                let mut rgb = [0.; 3];
                rgb[lane] = scale * m as f32;
                rgb[next] = scale * 256.;
                assert_eq!(from_rgb9e5(pack(m)), rgb);
                assert_eq!(to_rgb9e5(rgb), pack(m));
                if m < 511 {
                    rgb[lane] += scale * 0.5;
                    assert_eq!(to_rgb9e5(rgb), pack(m + m % 2));
                }
            }
        }
    }
}
