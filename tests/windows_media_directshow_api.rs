#![cfg(windows)]

use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Media::DirectShow::{AMGetErrorTextA, AMGetErrorTextW};

#[test]
fn directshow_error_text_queries_return_ansi_and_wide_messages() {
    unsafe {
        let mut ansi = [0u8; 256];
        let ansi_len = AMGetErrorTextA(E_FAIL, &mut ansi);
        assert!(ansi_len > 0);
        assert!(ansi_len as usize <= ansi.len());
        assert!(ansi.iter().any(|byte| *byte != 0));

        let mut wide = [0u16; 256];
        let wide_len = AMGetErrorTextW(E_FAIL, &mut wide);
        assert!(wide_len > 0);
        assert!(wide_len as usize <= wide.len());
        assert!(wide.iter().any(|unit| *unit != 0));
    }
}
