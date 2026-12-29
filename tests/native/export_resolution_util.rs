use std::ffi::CString;

use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

pub struct ExportEntry {
    pub dll: &'static str,
    pub export: &'static str,
    pub api: &'static str,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn ordinal(text: &str) -> Option<u32> {
    text.strip_prefix('#')?.parse().ok()
}

pub fn resolve_export_entries(entries: &[ExportEntry], suite: &str) {
    let mut modules = 0usize;
    let mut loaded_modules = 0usize;
    let mut unavailable_exports = 0usize;
    let mut resolved = 0usize;
    let mut unresolved = 0usize;
    let mut examples = Vec::new();

    let mut index = 0usize;
    while index < entries.len() {
        let dll = entries[index].dll;
        let mut end = index + 1;
        while end < entries.len() && entries[end].dll == dll {
            end += 1;
        }
        modules += 1;
        let module_name = wide(dll);
        // SAFETY: module_name is a valid nul-terminated UTF-16 string for this call.
        let module = unsafe { LoadLibraryW(module_name.as_ptr()) };
        if module.is_null() {
            unavailable_exports += end - index;
            eprintln!(
                "{suite}: {dll}: module unavailable for {} catalog exports",
                end - index
            );
        } else {
            loaded_modules += 1;
            let mut module_resolved = 0usize;
            for entry in &entries[index..end] {
                let address = if let Some(number) = ordinal(entry.export) {
                    // SAFETY: module is loaded, and the low-word ordinal lookup pointer is valid.
                    unsafe { GetProcAddress(module, number as usize as *const u8) }
                } else {
                    let name = CString::new(entry.export).expect("catalog export names are ASCII");
                    // SAFETY: module is loaded, and name is a valid nul-terminated byte string.
                    unsafe { GetProcAddress(module, name.as_ptr().cast()) }
                };
                if address.is_some() {
                    resolved += 1;
                    module_resolved += 1;
                } else {
                    unresolved += 1;
                    if examples.len() < 20 {
                        examples.push(format!("{}!{} ({})", dll, entry.export, entry.api));
                    }
                }
            }
            eprintln!(
                "{suite}: {dll}: resolved {module_resolved}/{} catalog exports",
                end - index
            );
            // SAFETY: module came from LoadLibraryW above and is released exactly once.
            unsafe {
                FreeLibrary(module);
            }
        }
        index = end;
    }

    eprintln!(
        "{suite}: resolved {resolved}/{} catalog exports from {loaded_modules}/{modules} modules; unresolved {unresolved}, unavailable {unavailable_exports}",
        entries.len()
    );
    if !examples.is_empty() {
        eprintln!("{suite}: first unresolved exports: {}", examples.join(", "));
    }
    assert!(loaded_modules > 0, "{suite}: at least one catalog module loads");
    assert!(resolved > 0, "{suite}: at least one catalog export resolves");
}
