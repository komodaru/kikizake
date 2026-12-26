//! Cross-format copies and multisample resolves. The format families
//! and allowed conversion pairs below are sets, independent of the
//! implementation's group-search and element-layout predicates.
use kikizake::{
    case::parse_cases,
    lean::mirrors,
    model::{
        d3dres::{Dev, copy_compatible},
        dxgifmt::FORMATS,
        run_case,
    },
};

fn family(f: u32) -> u32 {
    match f {
        1..=4 => 1,
        5..=8 => 5,
        9..=14 => 9,
        15..=18 => 15,
        19..=22 => 19,
        23..=25 => 23,
        27..=32 => 27,
        33..=38 => 33,
        39..=43 => 39,
        44..=47 => 44,
        48..=52 => 48,
        53..=59 => 53,
        60..=64 => 60,
        70..=72 => 70,
        73..=75 => 73,
        76..=78 => 76,
        79..=81 => 79,
        82..=84 => 82,
        87 | 90 | 91 => 87,
        88 | 92 | 93 => 88,
        94..=96 => 94,
        97..=99 => 97,
        other => other,
    }
}

/// Every ordered pair of known formats across three D3D generations.
/// WARP x86/x64 with nonzero destinations also confirms 67 <-> 39..43,
/// BC1/BC4 <-> 9..18 (including UNORM/SNORM) and BC3 <-> 1..4.
/// Controls 67 <-> 26/28 and BC1/BC4 <-> 19..22 preserve the destination.
#[test]
fn copyable_family_pairs() {
    for dev in [Dev::D10, Dev::D101(0xa100), Dev::D11(0xb000)] {
        for a in FORMATS {
            for b in FORMATS {
                let (x, y) = (family(a.id), family(b.id));
                let pair = (x.min(y), x.max(y));
                let converted = matches!(pair, (39, 67) | (1, 73 | 76 | 82 | 94 | 97) | (9 | 15, 70 | 79));
                assert_eq!(
                    copy_compatible(a.id, b.id, dev),
                    x == y || dev != Dev::D10 && converted,
                    "{dev:?} {} to {}",
                    a.name,
                    b.name
                );
            }
        }
    }
}

/// WARP x86 (#661), 8x4 single-sample textures. Check the actual bytes:
/// a zero-filled destination cannot distinguish ignoring a copy from clearing it.
#[test]
fn copy_preserves_or_replaces_every_row() {
    for device in ["device10", "device11"] {
        let mut groups: Vec<&[u32]> = vec![&[24], &[26], &[28, 29, 31]];
        if device == "device10" {
            groups.extend([&[41, 42][..], &[67][..]]);
        } else {
            groups.extend([&[41, 42, 67][..], &[87, 91][..], &[88][..]]);
        }
        for &group in &groups {
            for &src in group {
                for &dst in groups.iter().copied().flatten() {
                    for op in ["copy 1 0", "copysub 1 0 0 0 0 0 0"] {
                        let text = format!("case preserve\n{device}\n\
                            tex 0 2 8 4 1 1 {src} 0 8 0 0 1 0 init 1 32 0\n\
                            tex 1 2 8 4 1 1 {dst} 0 8 0 0 1 0 init 2 32 0\n\
                            read 0 0 32 4 1\nread 1 0 32 4 1\n{op}\nread 1 0 32 4 1\nend\n");
                        let out = run_case(&parse_cases(&text)[0]).unwrap();
                        let reads: Vec<_> = out.split(|s| s == "read 4 1").skip(1).collect();
                        let [source, before, after] = reads.as_slice() else { panic!("{text}{out:?}") };
                        for rows in [source, before, after] {
                            assert_eq!(rows.len(), 4, "{text}{out:?}");
                            assert!(rows.iter().all(|row| row.len() == 64), "{text}{out:?}");
                        }
                        assert_ne!(source, before, "{text}");
                        assert!(before.iter().any(|row| row.contains(|c| c != '0')), "{text}");
                        assert_eq!(after, if group.contains(&dst) { source } else { before }, "{text}");
                    }
                }
            }
        }
    }
}

// Exercise the public mirror entry, which dispatches through the
// actual internal Mean::of and Mean::resolve on each sample vector.
fn model() -> fn(&[i64]) -> Option<Vec<i64>> {
    mirrors().into_iter().find(|m| m.name == "d3d11.resolveMean").unwrap().model
}

/// Each ordered byte pair with four independent permutations in
/// RGBA8. The integer half-up rule differs from float ties-to-even.
#[test]
fn every_rgba_byte_pair() {
    let resolve = model();
    for a in 0..=255 {
        for b in 0..=255 {
            let args = [28, a, 255 - a, 0, 255, b, 255 - b, a, b];
            let mean = |n: i64| n / 2 + n % 2;
            assert_eq!(resolve(&args), Some(vec![mean(a + b), mean(510 - a - b), mean(a), mean(255 + b)]));
        }
    }
}

/// Form division via binary64, then round each primitive operation
/// to binary32. Products by 65535 are exact in binary64 before
/// rounding. The final integer is selected by distance and parity.
fn word(samples: &[u16]) -> u16 {
    let q = |v: f64| f64::from(v as f32);
    let mut total = 0.;
    for &a in samples {
        total = q(total + q(f64::from(a) / 65535.));
    }
    let real = q(q(total / samples.len() as f64) * 65535.);
    let lo = real.floor() as u16;
    let tail = real.fract();
    if tail > 0.5 || tail == 0.5 && lo % 2 == 1 { lo + 1 } else { lo }
}

/// Every possible R16_UNORM code in each position of a four-sample
/// resolve. Other samples run through complementary values, zero and
/// full scale. Also exhaust all four-tuples of consecutive low codes,
/// half-scale neighbors and the largest values to test summation order.
#[test]
fn word_resolves_with_binary32_rounding() {
    let resolve = model();
    let check = |v: [u16; 4]| {
        let mut args = [56_i64; 9];
        for (i, a) in v.iter().enumerate() {
            let [lo, hi] = a.to_le_bytes();
            args[2 * i + 1] = i64::from(lo);
            args[2 * i + 2] = i64::from(hi);
        }
        let [lo, hi] = word(&v).to_le_bytes();
        assert_eq!(resolve(&args), Some(vec![i64::from(lo), i64::from(hi)]), "{v:?}");
    };
    for value in 0..=u16::MAX {
        let mut v = [value, !value, 0, u16::MAX];
        for _ in 0..4 {
            check(v);
            v.rotate_left(1);
        }
    }
    let codes = [0, 1, 2, 3, 32766, 32767, 32768, 32769, 65532, 65533, 65534, 65535];
    for index in 0..codes.len().pow(4) {
        check([1, 12, 144, 1728].map(|stride| codes[index / stride % 12]));
    }
}
