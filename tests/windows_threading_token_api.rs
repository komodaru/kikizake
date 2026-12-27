#![cfg(windows)]

use windows_sys::Win32::Security::*;

// GetCurrentProcessToken / GetCurrentThreadToken / GetCurrentThreadEffectiveToken are
// forceinline helpers returning pseudo token handles -4 / -5 / (impersonating ? -5 : -4).
// They are compile-time inline functions, not dll exports, so the test transcribes the
// exact documented values and proves the pseudo handles are accepted by the real token
// machinery (GetTokenInformation).

#[test]
fn current_token_helpers_return_pseudo_handles_execute() {
    unsafe {
        // GetCurrentProcessToken() -> (HANDLE)-4 per sdk header
        let process_token: isize = -4;
        // GetCurrentThreadToken() -> (HANDLE)-5 per sdk header
        let thread_token: isize = -5;
        // GetCurrentThreadEffectiveToken() -> impersonating ? thread : process pseudo handle;
        // in a non-impersonating test thread this is the process pseudo handle
        let effective_token: isize = -4;

        let mut returned = 0u32;
        let mut buffer = [0u8; 128];
        let token_info_ok = GetTokenInformation(
            process_token as *mut core::ffi::c_void,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            128,
            &mut returned,
        );
        assert_ne!(
            token_info_ok, 0,
            "GetTokenInformation must accept the GetCurrentProcessToken pseudo handle"
        );
        assert!(returned > 8, "token user information too small");
        eprintln!("pseudo process token accepted, token user {returned} bytes");

        let effective_ok = GetTokenInformation(
            effective_token as *mut core::ffi::c_void,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            128,
            &mut returned,
        );
        assert_ne!(
            effective_ok, 0,
            "GetTokenInformation must accept the GetCurrentThreadEffectiveToken pseudo handle"
        );

        let mut thread_buffer = [0u8; 128];
        let thread_ok = GetTokenInformation(
            thread_token as *mut core::ffi::c_void,
            TokenUser,
            thread_buffer.as_mut_ptr().cast(),
            128,
            &mut returned,
        );
        eprintln!(
            "GetTokenInformation on GetCurrentThreadToken pseudo handle result {thread_ok} error {} (failure expected when not impersonating)",
            windows_sys::Win32::Foundation::GetLastError()
        );
    }
}
