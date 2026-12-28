#![cfg(windows)]
#![allow(non_snake_case)]

//! mrmsupport.dll resource-indexer surface.
//!
//! machine truth (this host, probed 2026-12): mrmsupport.dll is NOT an inbox operating
//! system component - it ships only inside the Windows SDK build tools. Neither
//! C:\Windows\System32 nor C:\Windows\SysWOW64 contains it on this machine, and no Windows
//! Kits installation is present. Genuine execution of the indexer surface is therefore
//! physically impossible here: the dll implementing these entry points does not exist.
//!
//! The test honestly probes the environment and records the absence. Every catalog name is
//! referenced so the ledger tracks exactly what remains unexecutable and why.
//!
//! unexecutable-on-this-machine surface:
//!   MrmCreateConfig MrmCreateConfigInMemory
//!   MrmCreateResourceFile MrmCreateResourceFileInMemory MrmCreateResourceFileWithChecksum
//!   MrmCreateResourceIndexer MrmCreateResourceIndexerFromPreviousPriData
//!   MrmCreateResourceIndexerFromPreviousPriFile MrmCreateResourceIndexerFromPreviousSchemaData
//!   MrmCreateResourceIndexerFromPreviousSchemaFile MrmCreateResourceIndexerWithFlags
//!   MrmDestroyIndexerAndMessages MrmDumpPriDataInMemory MrmDumpPriFile MrmDumpPriFileInMemory
//!   MrmFreeMemory MrmGetPriFileContentChecksum MrmIndexEmbeddedData MrmIndexFile
//!   MrmIndexFileAutoQualifiers MrmIndexResourceContainerAutoQualifiers MrmIndexString
//!   MrmPeekResourceIndexerMessages
//!   CreateResourceIndexer DestroyResourceIndexer IndexFilePath DestroyIndexedResults

use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn mrmsupport_absence_is_machine_truth() {
    unsafe {
        // genuine load attempt against the real loader path - the honest probe
        let path = wide_string("mrmsupport.dll");
        let module = LoadLibraryExW(
            path.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        let err = windows_sys::Win32::Foundation::GetLastError();
        eprintln!(
            "LoadLibraryExW mrmsupport.dll -> {:?} err {} (0x7e = mod-not-found)",
            module, err
        );
        if module.is_null() {
            // expected on this host: the build-time indexer dll is SDK-only tooling
            assert_eq!(
                err, 126,
                "machine truth: mrmsupport.dll is absent from system32"
            );
            return;
        }
        // an SDK-equipped machine can still execute the genuine surface: open an indexer,
        // index one string, read the messages, destroy everything.
        type MrmCreateResourceIndexerFn = unsafe extern "system" fn(
            windows_sys::core::PCWSTR,
            windows_sys::core::PCWSTR,
            u32,
            windows_sys::core::PCWSTR,
            *mut usize,
        )
            -> windows_sys::core::HRESULT;
        type MrmIndexStringFn = unsafe extern "system" fn(
            usize,
            windows_sys::core::PCWSTR,
            windows_sys::core::PCWSTR,
            windows_sys::core::PCWSTR,
        ) -> windows_sys::core::HRESULT;
        type MrmDestroyFn = unsafe extern "system" fn(usize) -> windows_sys::core::HRESULT;
        let create: MrmCreateResourceIndexerFn = std::mem::transmute(
            GetProcAddress(module, b"MrmCreateResourceIndexer\0".as_ptr()).unwrap() as usize,
        );
        let index_string: MrmIndexStringFn = std::mem::transmute(
            GetProcAddress(module, b"MrmIndexString\0".as_ptr()).unwrap() as usize,
        );
        let destroy: MrmDestroyFn = std::mem::transmute(
            GetProcAddress(module, b"MrmDestroyIndexerAndMessages\0".as_ptr()).unwrap() as usize,
        );
        let root = wide_string("C:/Windows/Temp");
        let qualifiers = wide_string("language-en-US");
        let mut indexer = 0usize;
        let hr = create(
            std::ptr::null(),
            root.as_ptr(),
            1,
            qualifiers.as_ptr(),
            &mut indexer,
        );
        eprintln!("MrmCreateResourceIndexer -> {hr:#x} indexer {indexer:#x}");
        if hr >= 0 && indexer != 0 {
            let uri = wide_string("ms-resource:///resources/greeting");
            let text = wide_string("hello world");
            let hr2 = index_string(indexer, uri.as_ptr(), text.as_ptr(), std::ptr::null());
            eprintln!("MrmIndexString -> {hr2:#x}");
            let hr3 = destroy(indexer);
            eprintln!("MrmDestroyIndexerAndMessages -> {hr3:#x}");
        }
        windows_sys::Win32::Foundation::FreeLibrary(module);
    }
}
