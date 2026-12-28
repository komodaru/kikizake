#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::UI::Controls::IsCharLowerW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// Character and OEM conversion APIs are pure functions over caller memory - no
// machine state is touched, so every one executes genuinely with semantic checks.

#[test]
fn char_case_conversion_and_semantics_execute() {
    unsafe {
        let mut lower_a = *b"HELLO\0";
        let la = CharLowerA(lower_a.as_mut_ptr());
        assert!(!la.is_null());
        assert_eq!(&lower_a[..5], b"hello", "CharLowerA lowercases");

        let mut upper_a = *b"world\0";
        CharUpperA(upper_a.as_mut_ptr());
        assert_eq!(&upper_a[..5], b"WORLD", "CharUpperA uppercases");

        let mut lower_w: Vec<u16> = "HELLO".encode_utf16().chain(std::iter::once(0)).collect();
        CharLowerW(lower_w.as_mut_ptr());
        assert_eq!(String::from_utf16_lossy(&lower_w[..5]), "hello");

        let mut upper_w: Vec<u16> = "world".encode_utf16().chain(std::iter::once(0)).collect();
        CharUpperW(upper_w.as_mut_ptr());
        assert_eq!(String::from_utf16_lossy(&upper_w[..5]), "WORLD");

        let mut buff_a = *b"ABCdef\0";
        let clb = CharLowerBuffA(buff_a.as_mut_ptr(), 6);
        assert_eq!(clb, 6, "CharLowerBuffA returns char count");
        assert_eq!(&buff_a[..6], b"abcdef");

        let mut buff_up = *b"abcDEF\0";
        let cub = CharUpperBuffA(buff_up.as_mut_ptr(), 6);
        assert_eq!(cub, 6);
        assert_eq!(&buff_up[..6], b"ABCDEF");

        let mut buff_w: Vec<u16> = "AbCdEf".encode_utf16().chain(std::iter::once(0)).collect();
        let clbw = CharLowerBuffW(buff_w.as_mut_ptr(), 6);
        assert_eq!(clbw, 6);
        assert_eq!(String::from_utf16_lossy(&buff_w[..6]), "abcdef");

        let mut buff_wu: Vec<u16> = "aBcDeF".encode_utf16().chain(std::iter::once(0)).collect();
        CharUpperBuffW(buff_wu.as_mut_ptr(), 6);
        assert_eq!(String::from_utf16_lossy(&buff_wu[..6]), "ABCDEF");

        assert_ne!(IsCharAlphaA(b'A' as i8), 0);
        assert_eq!(IsCharAlphaA(b'5' as i8), 0);
        assert_ne!(IsCharAlphaW('A' as u16), 0);
        assert_eq!(IsCharAlphaW('5' as u16), 0);
        assert_ne!(IsCharAlphaNumericA(b'5' as i8), 0);
        assert_ne!(IsCharAlphaNumericW('5' as u16), 0);
        assert_eq!(IsCharAlphaNumericW(' ' as u16), 0);
        assert_ne!(IsCharLowerA(b'a' as i8), 0);
        assert_eq!(IsCharLowerA(b'A' as i8), 0);
        assert_ne!(IsCharLowerW('a' as u16), 0);
        assert_ne!(IsCharUpperA(b'A' as i8), 0);
        assert_eq!(IsCharUpperA(b'a' as i8), 0);
        assert_ne!(IsCharUpperW('A' as u16), 0);
    }
}

#[test]
fn char_pointer_walking_and_oem_conversion_execute() {
    unsafe {
        let text = *b"hello world\0";
        let first = CharNextA(text.as_ptr());
        assert_eq!(*first as u8, b'e', "CharNextA steps one character");
        let second = CharNextA(first);
        assert_eq!(*second as u8, b'l');
        let back = CharPrevA(text.as_ptr(), second);
        assert_eq!(back, first, "CharPrevA walks back");

        let text_w: Vec<u16> = "hello".encode_utf16().chain(std::iter::once(0)).collect();
        let first_w = CharNextW(text_w.as_ptr());
        assert_eq!(*first_w, 'e' as u16);
        let back_w = CharPrevW(text_w.as_ptr(), first_w);
        assert_eq!(back_w, text_w.as_ptr().cast_mut());

        let next_ex = CharNextExA(0, text.as_ptr(), 0);
        assert_eq!(
            next_ex as usize - text.as_ptr() as usize,
            1,
            "CharNextExA steps one"
        );
        let prev_ex = CharPrevExA(0, text.as_ptr(), second, 0);
        assert_eq!(prev_ex, first, "CharPrevExA walks back");

        let ascii = *b"abc123\0";
        let mut oem = [0u8; 16];
        CharToOemA(ascii.as_ptr(), oem.as_mut_ptr());
        assert_eq!(&oem[..6], b"abc123", "CharToOemA converts ascii");
        let mut back_buf = [0u8; 16];
        OemToCharA(oem.as_ptr(), back_buf.as_mut_ptr());
        assert_eq!(&back_buf[..6], b"abc123", "OemToCharA round trips");

        let mut oem_buff = [0u8; 16];
        CharToOemBuffA(ascii.as_ptr(), oem_buff.as_mut_ptr(), 6);
        assert_eq!(&oem_buff[..6], b"abc123");
        let mut back_buff = [0u8; 16];
        OemToCharBuffA(oem_buff.as_ptr(), back_buff.as_mut_ptr(), 6);
        assert_eq!(&back_buff[..6], b"abc123");

        let wide: Vec<u16> = "xyz".encode_utf16().chain(std::iter::once(0)).collect();
        let mut oem_w = [0u8; 16];
        CharToOemW(wide.as_ptr(), oem_w.as_mut_ptr());
        assert_eq!(&oem_w[..3], b"xyz");
        let mut wide_back = [0u16; 16];
        OemToCharW(oem_w.as_ptr(), wide_back.as_mut_ptr());
        assert_eq!(String::from_utf16_lossy(&wide_back[..3]), "xyz");

        let mut oem_bw = [0u8; 16];
        CharToOemBuffW(wide.as_ptr(), oem_bw.as_mut_ptr(), 3);
        assert_eq!(&oem_bw[..3], b"xyz");
        let mut wide_bb = [0u16; 16];
        OemToCharBuffW(oem_bw.as_ptr(), wide_bb.as_mut_ptr(), 3);
        assert_eq!(String::from_utf16_lossy(&wide_bb[..3]), "xyz");
    }
}
