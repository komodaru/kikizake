#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Security::Cryptography::Sip::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn sip_subject_guid_retrieval_and_load_execute() {
    unsafe {
        let system32 = std::env::var("SystemRoot").unwrap_or_else(|_| "C:/Windows".to_string());
        let pe_path = format!("{}/System32/kernel32.dll", system32);
        let pe_w = wide_string(&pe_path);

        let mut guid: windows_sys::core::GUID = std::mem::zeroed();
        let retrieve_ok = CryptSIPRetrieveSubjectGuid(pe_w.as_ptr(), ptr::null_mut(), &mut guid);
        eprintln!(
            "CryptSIPRetrieveSubjectGuid kernel32 result {retrieve_ok} guid {:x}",
            guid.data1
        );
        assert_ne!(retrieve_ok, 0, "CryptSIPRetrieveSubjectGuid failed");
        assert_ne!(guid.data1, 0, "no subject guid for pe file");

        let mut cat_guid: windows_sys::core::GUID = std::mem::zeroed();
        let cat_ok = CryptSIPRetrieveSubjectGuidForCatalogFile(
            pe_w.as_ptr(),
            ptr::null_mut(),
            &mut cat_guid,
        );
        eprintln!(
            "CryptSIPRetrieveSubjectGuidForCatalogFile result {cat_ok} guid {:x}",
            cat_guid.data1
        );

        let mut dispatch: SIP_DISPATCH_INFO = std::mem::zeroed();
        dispatch.cbSize = std::mem::size_of::<SIP_DISPATCH_INFO>() as u32;
        let load_ok = CryptSIPLoad(&guid, 0, &mut dispatch);
        eprintln!(
            "CryptSIPLoad result {load_ok} hsip null={}",
            dispatch.hSIP.is_null()
        );
        assert_ne!(load_ok, 0, "CryptSIPLoad failed for pe subject");
        assert!(dispatch.pfGet.is_some(), "no get function in dispatch");
        assert!(
            dispatch.pfCreate.is_some(),
            "no create function in dispatch"
        );
        assert!(
            dispatch.pfVerify.is_some(),
            "no verify function in dispatch"
        );

        let file = windows_sys::Win32::Storage::FileSystem::CreateFileW(
            pe_w.as_ptr(),
            0x80000000,
            1,
            ptr::null(),
            3,
            0x80,
            ptr::null_mut(),
        );
        assert!(
            !file.is_null() && file != -1isize as _,
            "open kernel32 failed"
        );

        let mut subject: SIP_SUBJECTINFO = std::mem::zeroed();
        subject.cbSize = std::mem::size_of::<SIP_SUBJECTINFO>() as u32;
        subject.pgSubjectType = &mut guid;
        subject.hFile = file;
        subject.pwsFileName = pe_w.as_ptr();

        let mut encoding = 0u32;
        let mut sig_size = 0u32;
        let get_ok = CryptSIPGetSignedDataMsg(
            &mut subject,
            (&raw mut encoding).cast(),
            0,
            &mut sig_size,
            ptr::null_mut(),
        );
        eprintln!(
            "CryptSIPGetSignedDataMsg unsigned kernel32 result {get_ok} size {sig_size} error {:x}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut caps: SIP_CAP_SET_V3 = std::mem::zeroed();
        caps.cbSize = std::mem::size_of::<SIP_CAP_SET_V3>() as u32;
        let caps_ok = CryptSIPGetCaps(&subject, &mut caps);
        eprintln!("CryptSIPGetCaps result {caps_ok}");

        let mut indirect_size = 0u32;
        let mut indirect: SIP_INDIRECT_DATA = std::mem::zeroed();
        let create_ok = CryptSIPCreateIndirectData(&mut subject, &mut indirect_size, &mut indirect);
        eprintln!("CryptSIPCreateIndirectData result {create_ok} size {indirect_size}");
        if create_ok != 0 {
            let verify_ok = CryptSIPVerifyIndirectData(&mut subject, &mut indirect);
            eprintln!("CryptSIPVerifyIndirectData result {verify_ok} (self-verify should succeed)");
        }

        let mut digest_buf = [0u8; 64];
        let mut digest_len = 64u32;
        let sig_bytes = [0u8; 16];
        let sealed = CryptSIPGetSealedDigest(
            &subject,
            sig_bytes.as_ptr(),
            16,
            digest_buf.as_mut_ptr(),
            &mut digest_len,
        );
        eprintln!("CryptSIPGetSealedDigest result {sealed}");

        let remove_ok = CryptSIPRemoveSignedDataMsg(&mut subject, 0);
        eprintln!("CryptSIPRemoveSignedDataMsg unsigned result {remove_ok} (failure expected)");

        let mut put_index = 0u32;
        let bogus_sig = [0u8; 32];
        let put_ok = CryptSIPPutSignedDataMsg(
            &mut subject,
            1,
            &mut put_index,
            32,
            bogus_sig.as_ptr().cast_mut(),
        );
        eprintln!("CryptSIPPutSignedDataMsg result {put_ok} (failure expected - read only file)");

        windows_sys::Win32::Foundation::CloseHandle(file);
    }
}

#[test]
fn sip_provider_registration_failure_paths_execute() {
    unsafe {
        let mut new_provider: SIP_ADD_NEWPROVIDER = std::mem::zeroed();
        new_provider.cbStruct = std::mem::size_of::<SIP_ADD_NEWPROVIDER>() as u32;
        let add_ok = CryptSIPAddProvider(&mut new_provider);
        eprintln!("CryptSIPAddProvider incomplete struct result {add_ok} (failure expected)");
        assert_eq!(add_ok, 0, "malformed provider must be rejected");

        let mut bogus_guid: windows_sys::core::GUID = std::mem::zeroed();
        bogus_guid.data1 = 0xdeadbeef;
        let remove_ok = CryptSIPRemoveProvider(&mut bogus_guid);
        eprintln!("CryptSIPRemoveProvider nonexistent result {remove_ok} (failure expected)");
    }
}
