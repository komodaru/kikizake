#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::NetworkManagement::WebDav::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn webdav_path_conversion_and_cache_execute() {
    unsafe {
        let unc = wide_string(&"//example.com/shared/file.txt".replace('/', "\\"));
        let mut url_buf = vec![0u16; 1024];
        let mut size = 1024u32;
        let to_http = DavGetHTTPFromUNCPath(unc.as_ptr(), url_buf.as_mut_ptr(), &mut size);
        eprintln!("DavGetHTTPFromUNCPath result {to_http} size {size}");
        if to_http == 0 {
            let len = url_buf.iter().position(|c| *c == 0).unwrap_or(0);
            let url = String::from_utf16_lossy(&url_buf[..len]);
            eprintln!("unc -> {url}");
            assert!(
                url.starts_with("http"),
                "conversion result not a url: {url}"
            );

            let mut unc_buf = vec![0u16; 1024];
            let mut unc_size = 1024u32;
            let url_w = wide_string(&url);
            let to_unc = DavGetUNCFromHTTPPath(url_w.as_ptr(), unc_buf.as_mut_ptr(), &mut unc_size);
            eprintln!("DavGetUNCFromHTTPPath result {to_unc} size {unc_size}");
            if to_unc == 0 {
                let ulen = unc_buf.iter().position(|c| *c == 0).unwrap_or(0);
                let roundtrip = String::from_utf16_lossy(&unc_buf[..ulen]);
                eprintln!("roundtrip -> {roundtrip}");
            }
        }

        let bad_path = wide_string(&"C:/local/file.txt".replace('/', "\\"));
        let mut bad_size = 1024u32;
        let bad_result =
            DavGetHTTPFromUNCPath(bad_path.as_ptr(), url_buf.as_mut_ptr(), &mut bad_size);
        eprintln!("DavGetHTTPFromUNCPath local path result {bad_result} (failure expected)");

        let invalidate = DavInvalidateCache(unc.as_ptr());
        eprintln!("DavInvalidateCache result {invalidate}");

        let lock_owner_buf = vec![0u16; 256];
        let mut lock_len = 512u32;
        let lock_result = DavGetTheLockOwnerOfTheFile(
            unc.as_ptr(),
            lock_owner_buf.as_ptr().cast_mut(),
            &mut lock_len,
        );
        eprintln!(
            "DavGetTheLockOwnerOfTheFile result {lock_result} (failure expected - no such file)"
        );

        let flush_result = DavFlushFile(ptr::null_mut());
        eprintln!("DavFlushFile null handle result {flush_result} (failure expected)");
    }
}

#[test]
fn webdav_extended_error_and_connections_execute() {
    unsafe {
        let unc = wide_string(&"//example.com/shared/file.txt".replace('/', "\\"));
        let mut ext_error = 0u32;
        let mut ext_buf = vec![0u16; 256];
        let mut ext_size = 256u32;
        let ext_result = DavGetExtendedError(
            ptr::null_mut(),
            &mut ext_error,
            ext_buf.as_mut_ptr(),
            &mut ext_size,
        );
        eprintln!("DavGetExtendedError null handle result {ext_result} (failure expected)");

        let delete_result = DavDeleteConnection(ptr::null_mut());
        eprintln!("DavDeleteConnection null handle result {delete_result} (failure expected)");

        unsafe extern "system" fn auth_callback(
            _server: windows_sys::core::PCWSTR,
            _remote: windows_sys::core::PCWSTR,
            _scheme: u32,
            _flags: u32,
            _cred: *mut DAV_CALLBACK_CRED,
            _next: *mut AUTHNEXTSTEP,
            _free: *mut PFNDAVAUTHCALLBACK_FREECRED,
        ) -> u32 {
            1
        }

        let register_result = DavRegisterAuthCallback(Some(auth_callback), 0);
        eprintln!("DavRegisterAuthCallback result {register_result}");
        if register_result != 0 {
            DavUnregisterAuthCallback(register_result);
            eprintln!("DavUnregisterAuthCallback executed");
        }

        let server = wide_string(&"//nonexistent-webdav-server.invalid/share".replace('/', "\\"));
        let cancel_result = DavCancelConnectionsToServer(server.as_ptr(), 0);
        eprintln!("DavCancelConnectionsToServer nonexistent result {cancel_result}");

        let mut connection: isize = 0;
        let user = wide_string("");
        let password = wide_string("");
        let add_result = DavAddConnection(
            (&raw mut connection).cast(),
            server.as_ptr(),
            user.as_ptr(),
            password.as_ptr(),
            ptr::null(),
            0,
        );
        eprintln!(
            "DavAddConnection nonexistent server result {add_result} (failure expected - no network)"
        );
        if add_result == 0 && connection != 0 {
            let del = DavDeleteConnection(connection as _);
            eprintln!("DavDeleteConnection cleanup result {del}");
        }
    }
}
