#![cfg(all(windows, target_arch = "x86"))]

use winapi::um::winuser::{IsCharAlphaNumericW, IsCharAlphaW, IsCharLowerW, IsCharUpperW};
use windows_sys::Win32::Foundation::{GetLastError, SetLastError};
use windows_sys::Win32::Globalization::{
    C1_ALPHA, C1_DIGIT, C1_LOWER, C1_UPPER, C3_HIRAGANA, C3_KATAKANA, CT_CTYPE1, CT_CTYPE3,
    GetStringTypeW,
};

fn character_type(unit: u16, kind: u32) -> u32 {
    let mut flags = 0;
    assert_ne!(unsafe { GetStringTypeW(kind, &raw const unit, 1, &raw mut flags) }, 0);
    u32::from(flags)
}

#[test]
fn character_predicates_follow_single_utf16_unit_types() {
    for unit in 0..=u16::MAX {
        let first = character_type(unit, CT_CTYPE1);
        let third = character_type(unit, CT_CTYPE3);
        let kana = third & (C3_HIRAGANA | C3_KATAKANA) != 0;
        let alpha = first & C1_ALPHA != 0 && !kana;
        let check = |name: &str, predicate: unsafe extern "system" fn(u16) -> i32, expected: bool| {
            let sentinel = 0x5341_0000 + u32::from(unit);
            let (result, error) = unsafe {
                SetLastError(sentinel);
                (predicate(unit), GetLastError())
            };
            assert_eq!(result, i32::from(expected), "{name} U+{unit:04X}");
            assert_eq!(error, sentinel, "{name} U+{unit:04X}");
        };
        check("IsCharUpperW", IsCharUpperW, first & C1_UPPER != 0);
        check("IsCharLowerW", IsCharLowerW, first & C1_LOWER != 0);
        check("IsCharAlphaW", IsCharAlphaW, alpha);
        check("IsCharAlphaNumericW", IsCharAlphaNumericW, alpha || first & C1_DIGIT != 0);
    }
}
