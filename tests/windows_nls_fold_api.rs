#![cfg(all(windows, target_arch = "x86"))]

use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError, SetLastError};
use windows_sys::Win32::Globalization::{FoldStringW, MAP_COMPOSITE, MAP_PRECOMPOSED};

fn check_fold(flags: u32, source: &[u16], expected: &[u16], max_capacity: usize) {
    const SENTINEL: u32 = 0x1357_9bdf;
    let guard: [u16; 12] = std::array::from_fn(|index| 0xa500 + index as u16);
    assert_eq!(source.last(), Some(&0));
    assert_eq!(expected.last(), Some(&0));
    assert!(max_capacity + 2 <= guard.len());
    for length in [source.len() as i32 - 1, -1] {
        let needed = expected.len() - usize::from(length != -1);
        for capacity in 0..=max_capacity {
            let mut buffer = guard;
            let (result, error) = unsafe {
                SetLastError(SENTINEL);
                let count = FoldStringW(
                    flags, source.as_ptr(), length, buffer[1..].as_mut_ptr(), capacity as i32,
                );
                (count, GetLastError())
            };
            let short = capacity != 0 && capacity < needed;
            let status = if short { (0, ERROR_INSUFFICIENT_BUFFER) } else { (needed as i32, SENTINEL) };
            assert_eq!((result, error), status, "{source:x?} length={length} capacity={capacity}");
            let written = capacity.min(needed);
            let mut want = guard;
            want[1..1 + written].copy_from_slice(&expected[..written]);
            assert_eq!(buffer, want, "{source:x?} length={length} capacity={capacity}");
        }
    }
}

#[test]
fn hangul_composition_and_decomposition_preserve_output_prefixes() {
    for index in 0..11_172u16 {
        let syllable = 0xac00 + index;
        let leading = 0x1100 + index / (21 * 28);
        let vowel = 0x1161 + index / 28 % 21;
        let trailing = index % 28;
        let mut parts = vec![leading, vowel];
        if trailing != 0 {
            parts.push(0x11a7 + trailing);
        }
        parts.push(0);
        check_fold(MAP_COMPOSITE, &[syllable, 0], &parts, 5);
        check_fold(MAP_PRECOMPOSED, &parts, &[syllable, 0], 5);

        if index % 13 == 0 {
            let text = [0x41, syllable, 0xac01, 0x42, 0];
            let mut expanded = vec![0x41];
            expanded.extend_from_slice(&parts[..parts.len() - 1]);
            expanded.extend_from_slice(&[0x1100, 0x1161, 0x11a8, 0x42, 0]);
            check_fold(MAP_COMPOSITE, &text, &expanded, 10);
            check_fold(MAP_PRECOMPOSED, &expanded, &text, 10);
        }
    }
}

#[test]
fn hangul_jamo_boundaries_determine_the_composed_prefix() {
    for leading in 0x10ff..=0x1113u16 {
        for vowel in 0x1160..=0x1176u16 {
            for trailing in 0x11a7..=0x11c3u16 {
                let source = [leading, vowel, trailing];
                let mut expected = source;
                let mut count = 3;
                if (0x1100..=0x1112).contains(&leading) && (0x1161..=0x1175).contains(&vowel) {
                    expected[0] = 0xac00 + ((leading - 0x1100) * 21 + vowel - 0x1161) * 28;
                    if (0x11a8..=0x11c2).contains(&trailing) {
                        expected[0] += trailing - 0x11a7;
                        count = 1;
                    } else {
                        expected[1] = trailing;
                        count = 2;
                    }
                }
                let mut out = [0xa500, 0xa501, 0xa502, 0xa503, 0xa504, 0xa505];
                let mut want = out;
                want[1..1 + count].copy_from_slice(&expected[..count]);
                let (result, error) = unsafe {
                    SetLastError(0x1357_9bdf);
                    let n = FoldStringW(MAP_PRECOMPOSED, source.as_ptr(), 3, out[1..].as_mut_ptr(), 4);
                    (n, GetLastError())
                };
                assert_eq!((result, error, out), (count as i32, 0x1357_9bdf, want), "{source:x?}");
            }
        }
    }
}

#[test]
fn intervening_units_block_hangul_composition_at_their_position() {
    let separators = [
        0x0301, 0x034f, 0x200b, 0x200c, 0x200d, 0x2060,
        0xfe0f, 0x0020, 0x3131, 0x314f, 0x1160, 0x11a7,
    ];
    for separator in separators {
        for index in 0..399u16 {
            let leading = 0x1100 + index / 21;
            let vowel = 0x1161 + index % 21;
            let before_vowel = [leading, separator, vowel, 0x11a8, 0];
            check_fold(MAP_PRECOMPOSED, &before_vowel, &before_vowel, 5);

            let before_trailing = [leading, vowel, separator, 0x11a8, 0];
            let composed = [0xac00 + index * 28, separator, 0x11a8, 0];
            check_fold(MAP_PRECOMPOSED, &before_trailing, &composed, 5);
        }
    }
}
