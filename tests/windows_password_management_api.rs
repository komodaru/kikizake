#![cfg(windows)]

use windows_sys::Win32::System::LibraryLoader::*;

// MSChapSrvChangePassword / MSChapSrvChangePassword2 are RRAS server-side password
// change functions. On a non-RRAS machine they genuinely execute inside advapi32
// and fail because the server side is not present.

#[test]
fn mschap_server_password_change_failure_paths_execute() {
    unsafe {
        let advapi = GetModuleHandleA(windows_sys::core::s!("advapi32.dll"));
        if advapi.is_null() {
            LoadLibraryA(windows_sys::core::s!("advapi32.dll"));
        }
        let advapi = GetModuleHandleA(windows_sys::core::s!("advapi32.dll"));
        assert!(!advapi.is_null());

        type ChangeFn = unsafe extern "system" fn(
            *const u16,
            *const u16,
            u8,
            *const u8,
            *const u8,
            *const u8,
            *const u8,
        ) -> i32;
        type Change2Fn = unsafe extern "system" fn(
            *const u16,
            *const u16,
            *const u8,
            *const u8,
            u8,
            *const u8,
            *const u8,
        ) -> i32;

        let username: Vec<u16> = "kikizake-nonexistent-user"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let domain: Vec<u16> = "".encode_utf16().chain(std::iter::once(0)).collect();
        let hash = [0u8; 16];
        let response = [0u8; 24];

        if let Some(f) = GetProcAddress(advapi, windows_sys::core::s!("MSChapSrvChangePassword")) {
            let f: ChangeFn = std::mem::transmute(f);
            let result = f(
                username.as_ptr(),
                domain.as_ptr(),
                0,
                hash.as_ptr(),
                hash.as_ptr(),
                hash.as_ptr(),
                hash.as_ptr(),
            );
            eprintln!("MSChapSrvChangePassword result {result} (failure expected)");
        } else {
            panic!("MSChapSrvChangePassword must exist in advapi32");
        }

        if let Some(f) = GetProcAddress(advapi, windows_sys::core::s!("MSChapSrvChangePassword2")) {
            let f: Change2Fn = std::mem::transmute(f);
            let result = f(
                username.as_ptr(),
                domain.as_ptr(),
                response.as_ptr(),
                response.as_ptr(),
                0,
                hash.as_ptr(),
                hash.as_ptr(),
            );
            eprintln!("MSChapSrvChangePassword2 result {result} (failure expected)");
        } else {
            panic!("MSChapSrvChangePassword2 must exist in advapi32");
        }
    }
}
