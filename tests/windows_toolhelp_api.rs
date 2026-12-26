#![cfg(windows)]

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;

static MEMORY_PATTERN: [u8; 26] = *b"toolhelp memory roundtrip!";

#[test]
fn toolhelp_process_thread_and_module_snapshots_enumerate_current_process() {
    unsafe {
        let pid = std::process::id();

        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        assert!(!snapshot.is_null());
        let mut process = PROCESSENTRY32::default();
        process.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;
        assert_ne!(Process32First(snapshot, &mut process), 0);
        let mut found_current = false;
        loop {
            if process.th32ProcessID == pid {
                found_current = true;
                break;
            }
            if Process32Next(snapshot, &mut process) == 0 {
                break;
            }
        }
        assert!(found_current);
        assert_ne!(CloseHandle(snapshot), 0);

        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        let mut process_w = PROCESSENTRY32W::default();
        process_w.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        assert_ne!(Process32FirstW(snapshot, &mut process_w), 0);
        found_current = false;
        loop {
            if process_w.th32ProcessID == pid {
                found_current = true;
                break;
            }
            if Process32NextW(snapshot, &mut process_w) == 0 {
                break;
            }
        }
        assert!(found_current);
        assert_ne!(CloseHandle(snapshot), 0);

        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        let mut thread = THREADENTRY32::default();
        thread.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        assert_ne!(Thread32First(snapshot, &mut thread), 0);
        let mut found_owner = false;
        loop {
            if thread.th32OwnerProcessID == pid {
                found_owner = true;
                break;
            }
            if Thread32Next(snapshot, &mut thread) == 0 {
                break;
            }
        }
        assert!(found_owner);
        assert_ne!(CloseHandle(snapshot), 0);

        let module_flags = TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32;
        let snapshot = CreateToolhelp32Snapshot(module_flags, pid);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        let mut module = MODULEENTRY32::default();
        module.dwSize = std::mem::size_of::<MODULEENTRY32>() as u32;
        assert_ne!(Module32First(snapshot, &mut module), 0);
        assert_eq!(module.th32ProcessID, pid);
        assert_ne!(Module32Next(snapshot, &mut module), 0);
        assert_eq!(module.th32ProcessID, pid);
        assert_ne!(CloseHandle(snapshot), 0);

        let snapshot = CreateToolhelp32Snapshot(module_flags, pid);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        let mut module_w = MODULEENTRY32W::default();
        module_w.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;
        assert_ne!(Module32FirstW(snapshot, &mut module_w), 0);
        assert_eq!(module_w.th32ProcessID, pid);
        assert_ne!(Module32NextW(snapshot, &mut module_w), 0);
        assert_eq!(module_w.th32ProcessID, pid);
        assert_ne!(CloseHandle(snapshot), 0);
    }
}

#[test]
fn toolhelp_heap_snapshot_enumerates_heap_lists_and_entries() {
    unsafe {
        let pid = std::process::id();
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPHEAPLIST, pid);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        assert!(!snapshot.is_null());

        let mut heap_list = HEAPLIST32::default();
        heap_list.dwSize = std::mem::size_of::<HEAPLIST32>();
        assert_ne!(Heap32ListFirst(snapshot, &mut heap_list), 0);

        let mut saw_default_heap = false;
        let mut heap_entry_count = 0usize;
        let mut heap_list_count = 0usize;
        loop {
            heap_list_count += 1;
            if heap_list.dwFlags & HF32_DEFAULT != 0 {
                saw_default_heap = true;
            }

            let mut entry = HEAPENTRY32::default();
            entry.dwSize = std::mem::size_of::<HEAPENTRY32>();
            if Heap32First(&mut entry, pid, heap_list.th32HeapID) != 0 {
                assert_eq!(entry.th32ProcessID, pid);
                assert_eq!(entry.th32HeapID, heap_list.th32HeapID);
                heap_entry_count += 1;
                for _ in 0..32 {
                    if Heap32Next(&mut entry) == 0 {
                        break;
                    }
                    assert_eq!(entry.th32ProcessID, pid);
                    heap_entry_count += 1;
                }
            }

            if Heap32ListNext(snapshot, &mut heap_list) == 0 || heap_list_count >= 128 {
                break;
            }
        }
        assert!(saw_default_heap);
        assert_ne!(heap_entry_count, 0);
        assert_ne!(CloseHandle(snapshot), 0);
    }
}

#[test]
fn toolhelp_read_process_memory_reads_current_process_bytes() {
    unsafe {
        let mut output = [0u8; MEMORY_PATTERN.len()];
        let mut read = 0usize;
        assert_ne!(
            Toolhelp32ReadProcessMemory(
                std::process::id(),
                MEMORY_PATTERN.as_ptr().cast(),
                output.as_mut_ptr().cast(),
                output.len(),
                &mut read,
            ),
            0
        );
        assert_eq!(read, MEMORY_PATTERN.len());
        assert_eq!(output, MEMORY_PATTERN);
    }
}
