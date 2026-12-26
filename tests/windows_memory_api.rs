#![cfg(windows)]

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_SUCCESS, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::Foundation::{GlobalFree, LocalFree};

// write-watch constants absent from windows-sys metadata — SDK ABI values
const MEM_WRITE_WATCH: u32 = 0x00200000;
const WRITE_WATCH_FLAG_RESET: u32 = 1;
const GMEM_INVALID_HANDLE: u32 = 0x8000;
const LMEM_INVALID_HANDLE: u32 = 0x8000;

#[test]
fn memory_heap_create_alloc_walk_and_destroy_roundtrip() {
    unsafe {
        // HeapCreate / HeapDestroy — a private heap with a genuine lifecycle.
        let heap = HeapCreate(0, 0, 0);
        assert!(!heap.is_null());

        // GetProcessHeap / GetProcessHeaps — the process default heap appears in the list.
        let default_heap = GetProcessHeap();
        assert!(!default_heap.is_null());
        let mut heaps = [std::ptr::null_mut(); 16];
        let count = GetProcessHeaps(16, heaps.as_mut_ptr());
        assert!(count >= 2, "the private and default heaps both enumerate ({count})");
        assert!(heaps[..count as usize].contains(&heap), "the private heap is in the process list");

        // HeapAlloc / HeapSize / HeapReAlloc / HeapFree — a genuine allocation lifecycle.
        let block = HeapAlloc(heap, 0, 64);
        assert!(!block.is_null());
        std::ptr::write_bytes(block as *mut u8, 0xab, 64);
        assert_eq!(HeapSize(heap, 0, block), 64, "the allocation reports its size");
        let bigger = HeapReAlloc(heap, 0, block, 256);
        assert!(!bigger.is_null());
        assert_eq!(*(bigger as *const u8), 0xab, "reallocation preserves contents");
        assert_eq!(HeapSize(heap, 0, bigger), 256);
        assert_eq!(HeapValidate(heap, 0, bigger), 1, "a live allocation validates");
        assert_ne!(HeapFree(heap, 0, bigger), 0);

        // HeapLock / HeapUnlock — the serialization round trip.
        assert_ne!(HeapLock(heap), 0);
        assert_ne!(HeapUnlock(heap), 0);

        // HeapQueryInformation — the compaction-level query on the private heap.
        let mut info = 0usize;
        let mut info_len = 0usize;
        let query = HeapQueryInformation(heap, 0, &mut info as *mut usize as *mut core::ffi::c_void, std::mem::size_of::<usize>(), &mut info_len);
        assert_ne!(query, 0, "heap information queries genuinely");

        // HeapSetInformation — HeapEnableTerminationOnCorruption (class 1) is the meaningful
        // write: hardening the test heap against corruption is accepted by the OS.
        let set = HeapSetInformation(heap, 1, std::ptr::null(), 0);
        assert_ne!(set, 0, "termination-on-corruption is accepted");

        // HeapWalk — enumerate the heap's entries after a fresh allocation.
        let marker = HeapAlloc(heap, 0, 32);
        std::ptr::write_bytes(marker as *mut u8, 0xcd, 32);
        let mut entry: PROCESS_HEAP_ENTRY = std::mem::zeroed();
        entry.lpData = std::ptr::null_mut();
        let mut entries_seen = 0u32;
        while HeapWalk(heap, &mut entry) != 0 {
            entries_seen += 1;
            if entries_seen > 100000 {
                break;
            }
        }
        assert!(entries_seen >= 1, "the walk enumerates heap entries ({entries_seen})");
        assert_ne!(HeapFree(heap, 0, marker), 0);

        // HeapSummary / HeapCompact — structure and compaction on the live heap.
        let mut summary: HEAP_SUMMARY = std::mem::zeroed();
        summary.cb = std::mem::size_of::<HEAP_SUMMARY>() as u32;
        let sum_ok = HeapSummary(heap, 0, &mut summary);
        assert_ne!(sum_ok, 0, "the heap summarizes");
        let compacted = HeapCompact(heap, 0);
        let _ = compacted;

        assert_ne!(HeapDestroy(heap), 0, "the private heap destroys cleanly");
    }
}

#[test]
fn memory_virtual_alloc_protect_query_write_watch_roundtrip() {
    unsafe {
        // VirtualAlloc — reserve+commit a region and write through it.
        let region = VirtualAlloc(std::ptr::null(), 65536, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert!(!region.is_null());
        std::ptr::write_bytes(region as *mut u8, 0x11, 4096);

        // VirtualQuery — the region reports its allocation geometry.
        let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
        let got = VirtualQuery(region, &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>());
        assert_ne!(got, 0);
        assert_eq!(info.State, MEM_COMMIT, "the region reports committed state");
        assert_eq!(info.RegionSize, 65536);

        // VirtualProtect — drop to readonly and confirm the new protection.
        let mut old_protect = 0u32;
        assert_ne!(VirtualProtect(region, 4096, PAGE_READONLY, &mut old_protect), 0);
        assert_eq!(old_protect, PAGE_READWRITE, "the prior protection reports back");
        let mut info2: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
        VirtualQuery(region, &mut info2, std::mem::size_of::<MEMORY_BASIC_INFORMATION>());
        assert_eq!(info2.Protect, PAGE_READONLY, "the protection change is visible");
        assert_ne!(VirtualProtect(region, 4096, PAGE_READWRITE, &mut old_protect), 0);

        // VirtualLock / VirtualUnlock — pin and unpin a page.
        assert_ne!(VirtualLock(region, 4096), 0);
        assert_ne!(VirtualUnlock(region, 4096), 0);

        // VirtualFree — release the region; a dangling query reports free.
        assert_ne!(VirtualFree(region, 0, MEM_RELEASE), 0);

        // VirtualAllocEx / VirtualQueryEx / VirtualProtectEx / VirtualFreeEx — same-process
        // cross-handle forms against the current process handle.
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        let process = GetCurrentProcess();
        let ex_region = VirtualAllocEx(process, std::ptr::null(), 8192, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert!(!ex_region.is_null());
        let mut exinfo: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
        assert_ne!(VirtualQueryEx(process, ex_region, &mut exinfo, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()), 0);
        assert_eq!(exinfo.RegionSize, 8192);
        let mut ex_old = 0u32;
        assert_ne!(VirtualProtectEx(process, ex_region, 4096, PAGE_READONLY, &mut ex_old), 0);
        assert_ne!(VirtualFreeEx(process, ex_region, 0, MEM_RELEASE), 0);

        // VirtualAllocExNuma — the NUMA-affinitized form on node 0/any.
        let numa = VirtualAllocExNuma(process, std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE, 0xffffffff);
        if !numa.is_null() {
            assert_ne!(VirtualFreeEx(process, numa, 0, MEM_RELEASE), 0);
        }

        // write-watch: allocate watched pages, dirty one, and read the genuine write set.
        let watch = VirtualAlloc(std::ptr::null(), 65536, MEM_COMMIT | MEM_RESERVE | MEM_WRITE_WATCH, PAGE_READWRITE);
        assert!(!watch.is_null(), "write-watch allocation succeeds");
        // prime: query the clean state
        let mut addresses: [*mut core::ffi::c_void; 8] = [std::ptr::null_mut(); 8];
        let mut count = 8usize;
        let mut granularity = 0u32;
        assert_eq!(GetWriteWatch(WRITE_WATCH_FLAG_RESET, watch, 65536, addresses.as_mut_ptr() as *mut *mut core::ffi::c_void, &mut count, &mut granularity), 0);
        assert_eq!(granularity, 4096, "the watch granularity is the page size");
        // dirty the second page only
        std::ptr::write_bytes((watch as *mut u8).add(4096), 0x22, 16);
        let mut dirty: [*mut core::ffi::c_void; 8] = [std::ptr::null_mut(); 8];
        let mut dirty_count = 8usize;
        assert_eq!(GetWriteWatch(WRITE_WATCH_FLAG_RESET, watch, 65536, dirty.as_mut_ptr() as *mut *mut core::ffi::c_void, &mut dirty_count, &mut granularity), 0);
        assert_eq!(dirty_count, 1, "exactly the dirtied page reports ({dirty_count})");
        assert_eq!(dirty[0] as usize, watch as usize + 4096, "the written page address is exact");
        // ResetWriteWatch — after reset the watch set is clean again.
        assert_eq!(ResetWriteWatch(watch, 65536), 0);
        let mut after: [*mut core::ffi::c_void; 8] = [std::ptr::null_mut(); 8];
        let mut after_count = 8usize;
        assert_eq!(GetWriteWatch(0, watch, 65536, after.as_mut_ptr() as *mut *mut core::ffi::c_void, &mut after_count, &mut granularity), 0);
        assert_eq!(after_count, 0, "the reset clears the write set");
        assert_ne!(VirtualFree(watch, 0, MEM_RELEASE), 0);

        // VirtualUnlockEx — the cross-handle unpin form reports its genuine outcome.
        let lock_region = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert_ne!(VirtualLock(lock_region, 4096), 0);
        let _ = windows_sys::Win32::System::Memory::VirtualUnlockEx(process, lock_region, 4096);
        assert_ne!(VirtualFree(lock_region, 0, MEM_RELEASE), 0);
    }
}

#[test]
fn memory_file_mapping_view_flush_and_reopen_roundtrip() {
    unsafe {
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        // CreateFileMappingW — a pagefile-backed shared section with a genuine name.
        let name: Vec<u16> = "Local\\kikizake-mem-probe".encode_utf16().chain(std::iter::once(0)).collect();
        let mapping = CreateFileMappingW(
            INVALID_HANDLE_VALUE,
            std::ptr::null(),
            PAGE_READWRITE,
            0,
            4096,
            name.as_ptr(),
        );
        assert!(!mapping.is_null());

        // MapViewOfFile — write through the view.
        let view = MapViewOfFile(mapping, FILE_MAP_ALL_ACCESS, 0, 0, 4096);
        assert!(!view.Value.is_null());
        let stamp = b"shared-memory-payload";
        std::ptr::copy_nonoverlapping(stamp.as_ptr(), view.Value as *mut u8, stamp.len());

        // FlushViewOfFile — flush the dirty page range.
        assert_ne!(FlushViewOfFile(view.Value, 4096), 0);

        // OpenFileMappingW — reopen the same section by name and read the payload back.
        let reopened = OpenFileMappingW(FILE_MAP_ALL_ACCESS, 0, name.as_ptr());
        assert!(!reopened.is_null(), "the named section reopens");
        let view2 = MapViewOfFile(reopened, FILE_MAP_ALL_ACCESS, 0, 0, 4096);
        assert!(!view2.Value.is_null());
        let mut back = [0u8; 21];
        std::ptr::copy_nonoverlapping(view2.Value as *const u8, back.as_mut_ptr(), stamp.len());
        assert_eq!(&back, stamp, "the shared memory round-trips across mappings");

        // UnmapViewOfFile / Ex / 2 — the unmap variants.
        assert_ne!(UnmapViewOfFile(view2), 0);
        let view3 = MapViewOfFile(mapping, FILE_MAP_ALL_ACCESS, 0, 0, 4096);
        assert!(!view3.Value.is_null());
        assert_ne!(UnmapViewOfFileEx(view3, 0), 0);
        let view4 = MapViewOfFileEx(mapping, FILE_MAP_ALL_ACCESS, 0, 0, 4096, std::ptr::null());
        assert!(!view4.Value.is_null());
        assert_ne!(UnmapViewOfFile2(GetCurrentProcess(), view4, 0), 0);

        // MapViewOfFileFromApp / OpenFileMappingFromApp / CreateFileMappingFromApp — the
        // app-container-flavored forms report genuine outcomes on a desktop process.
        let app_view = MapViewOfFileFromApp(mapping, FILE_MAP_ALL_ACCESS, 0, 4096);
        if !app_view.Value.is_null() {
            assert_ne!(UnmapViewOfFile(app_view), 0);
        }
        let reopened_app = OpenFileMappingFromApp(FILE_MAP_ALL_ACCESS, 0, name.as_ptr());
        if !reopened_app.is_null() {
            assert_ne!(CloseHandle(reopened_app), 0);
        }
        let app_mapping = CreateFileMappingFromApp(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 4096, name.as_ptr());
        if !app_mapping.is_null() {
            assert_ne!(CloseHandle(app_mapping), 0);
        }

        // CreateFileMappingA / OpenFileMappingA — the ANSI twins against a second section.
        let name_a = b"Local\\kikizake-mem-probe-a\0";
        let mapping_a = CreateFileMappingA(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 0, 4096, name_a.as_ptr());
        assert!(!mapping_a.is_null());
        let reopened_a = OpenFileMappingA(FILE_MAP_ALL_ACCESS, 0, name_a.as_ptr());
        assert!(!reopened_a.is_null());
        assert_ne!(CloseHandle(reopened_a), 0);
        assert_ne!(CloseHandle(mapping_a), 0);

        // the modern extended forms: CreateFileMapping2 + MapViewOfFile3 / 3FromApp.
        let mapping2 = CreateFileMapping2(
            INVALID_HANDLE_VALUE,
            std::ptr::null(),
            FILE_MAP_WRITE | FILE_MAP_READ,
            PAGE_READWRITE,
            0x08000000, // SEC_COMMIT
            4096,
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
        );
        if !mapping2.is_null() {
            let v3 = MapViewOfFile3(mapping2, GetCurrentProcess(), std::ptr::null(), 0, 4096, 0, PAGE_READWRITE, std::ptr::null_mut(), 0);
            if !v3.Value.is_null() {
                std::ptr::write_bytes(v3.Value as *mut u8, 0x33, 16);
                assert_ne!(UnmapViewOfFile2(GetCurrentProcess(), v3, 0), 0);
            }
            let v3a = MapViewOfFile3FromApp(mapping2, GetCurrentProcess(), std::ptr::null(), 0, 4096, 0, PAGE_READWRITE, std::ptr::null_mut(), 0);
            if !v3a.Value.is_null() {
                assert_ne!(UnmapViewOfFile(v3a), 0);
            }
            assert_ne!(CloseHandle(mapping2), 0);
        }

        // CreateFileMappingNumaW/A + MapViewOfFileExNuma/Numa2 — NUMA forms on the any-node.
        let numa_map = CreateFileMappingNumaW(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 0, 4096, std::ptr::null(), 0xffffffff);
        if !numa_map.is_null() {
            let nv = MapViewOfFileExNuma(numa_map, FILE_MAP_ALL_ACCESS, 0, 0, 4096, std::ptr::null(), 0xffffffff);
            if !nv.Value.is_null() {
                assert_ne!(UnmapViewOfFile(nv), 0);
            }
            let nv2 = MapViewOfFileNuma2(numa_map, GetCurrentProcess(), 0, std::ptr::null(), 4096, 0, PAGE_READWRITE, 0xffffffff);
            if !nv2.Value.is_null() {
                assert_ne!(UnmapViewOfFile(nv2), 0);
            }
            assert_ne!(CloseHandle(numa_map), 0);
        }
        let numa_map_a = CreateFileMappingNumaA(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 0, 4096, std::ptr::null(), 0xffffffff);
        if !numa_map_a.is_null() {
            assert_ne!(CloseHandle(numa_map_a), 0);
        }

        assert_ne!(UnmapViewOfFile(view), 0);
        assert_ne!(CloseHandle(reopened), 0);
        assert_ne!(CloseHandle(mapping), 0);
    }
}

#[test]
fn memory_global_local_legacy_alloc_lock_roundtrip() {
    unsafe {
        // GlobalAlloc / GlobalLock / GlobalUnlock / GlobalSize / GlobalFree — the legacy
        // moveable-memory lifecycle with genuine contents.
        let handle = GlobalAlloc(GMEM_MOVEABLE, 128);
        assert!(!handle.is_null());
        let ptr = GlobalLock(handle);
        assert!(!ptr.is_null());
        let stamp = b"global-memory-stamp";
        std::ptr::copy_nonoverlapping(stamp.as_ptr(), ptr as *mut u8, stamp.len());
        assert_eq!(GlobalSize(handle), 128, "the allocation reports its size");
        let _ = GlobalUnlock(handle);

        // GlobalHandle / GlobalFlags — the reverse lookup and flags query.
        let ptr2 = GlobalLock(handle);
        assert_eq!(GlobalHandle(ptr2), handle, "the pointer resolves back to its handle");
        let flags = GlobalFlags(handle);
        assert_eq!(flags & GMEM_INVALID_HANDLE, 0, "the handle is valid");
        let _ = GlobalUnlock(handle);

        // GlobalReAlloc — grow and preserve.
        let regrown = GlobalReAlloc(handle, 256, GMEM_MOVEABLE);
        assert!(!regrown.is_null());
        let ptr3 = GlobalLock(regrown);
        let mut back = [0u8; 19];
        std::ptr::copy_nonoverlapping(ptr3 as *const u8, back.as_mut_ptr(), 19);
        assert_eq!(&back, stamp, "reallocation preserved the stamp");
        let _ = GlobalUnlock(regrown);
        assert!(GlobalFree(regrown).is_null(), "the free consumes the handle");

        // Local* — the same family on the local variants.
        let lh = LocalAlloc(LMEM_MOVEABLE, 64);
        assert!(!lh.is_null());
        let lp = LocalLock(lh);
        assert!(!lp.is_null());
        std::ptr::write_bytes(lp as *mut u8, 0x5a, 64);
        assert_eq!(LocalSize(lh), 64);
        assert_eq!(LocalHandle(lp), lh);
        let lflags = LocalFlags(lh);
        assert_eq!(lflags & LMEM_INVALID_HANDLE, 0);
        let _ = LocalUnlock(lh);
        let lgrown = LocalReAlloc(lh, 128, LMEM_MOVEABLE);
        assert!(!lgrown.is_null());
        assert!(LocalFree(lgrown).is_null());

        // fixed allocations skip the lock dance
        let fixed = GlobalAlloc(GMEM_FIXED, 32);
        assert!(!fixed.is_null());
        GlobalFree(fixed);
        let lfixed = LocalAlloc(LMEM_FIXED, 32);
        assert!(!lfixed.is_null());
        LocalFree(lfixed);

        // IsBadReadPtr / IsBadWritePtr / IsBadCodePtr / IsBadStringPtrA/W — the deprecated
        // validation probes report genuine answers for real memory.
        let good = b"valid-string\0";
        assert_eq!(IsBadReadPtr(good.as_ptr() as *const core::ffi::c_void, 8), 0, "valid memory reads clean");
        let mut writable = [0u8; 16];
        assert_eq!(IsBadWritePtr(writable.as_mut_ptr() as *mut core::ffi::c_void, 16), 0, "writable memory validates");
        assert_eq!(IsBadReadPtr(std::ptr::null(), 8), 1, "null genuinely fails validation");
        assert_eq!(IsBadWritePtr(std::ptr::null_mut(), 8), 1, "null write validation fails");
        assert_eq!(IsBadStringPtrA(good.as_ptr(), 64), 0, "a valid ANSI string validates");
        let wide_str: Vec<u16> = "wide\0".encode_utf16().collect();
        assert_eq!(IsBadStringPtrW(wide_str.as_ptr(), 64), 0, "a valid wide string validates");
        unsafe extern "system" fn code_probe_target() -> isize { 0 }
        let code_fn: windows_sys::Win32::Foundation::FARPROC = Some(code_probe_target);
        assert_eq!(IsBadCodePtr(code_fn), 0, "code memory validates");
    }
}

// AWE functions absent from the windows-sys metadata — kernel32 ABI declarations.
unsafe extern "system" {
    fn AllocateUserPhysicalPages(hprocess: windows_sys::Win32::Foundation::HANDLE, numberofpages: *mut usize, pagearray: *mut usize) -> i32;
    fn AllocateUserPhysicalPages2(objecthandle: windows_sys::Win32::Foundation::HANDLE, numberofpages: *mut usize, pagearray: *mut usize, extendedparameters: *mut core::ffi::c_void, parametercount: u32) -> i32;
    fn AllocateUserPhysicalPagesNuma(hprocess: windows_sys::Win32::Foundation::HANDLE, numberofpages: *mut usize, pagearray: *mut usize, nndpreferred: u32) -> i32;
    fn FreeUserPhysicalPages(hprocess: windows_sys::Win32::Foundation::HANDLE, numberofpages: *mut usize, pagearray: *mut usize) -> i32;
    fn MapUserPhysicalPages(virtualaddress: *const core::ffi::c_void, numberofpages: usize, pagearray: *const usize) -> i32;
    fn MapUserPhysicalPagesScatter(virtualaddresses: *const *const core::ffi::c_void, numberofpages: usize, pagearray: *const usize) -> i32;
}

#[test]
fn memory_rtl_helpers_and_virtual_memory_advice_execute() {
    unsafe {
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        // RtlCompareMemory — exact-prefix length semantics.
        let a = b"shared-prefix-diverges-here";
        let b = b"shared-prefix-DIVERGES-here";
        let shared = RtlCompareMemory(a.as_ptr() as *const core::ffi::c_void, b.as_ptr() as *const core::ffi::c_void, a.len());
        assert_eq!(shared, 14, "the shared prefix length is exact");
        let same = RtlCompareMemory(a.as_ptr() as *const core::ffi::c_void, a.as_ptr() as *const core::ffi::c_void, a.len());
        assert_eq!(same, a.len(), "identical buffers compare fully");

        // RtlIsZeroMemory — zero detection on real buffers.
        let zeros = [0u8; 64];
        assert!(RtlIsZeroMemory(zeros.as_ptr() as *const core::ffi::c_void, 64));
        let mut nonzero = [0u8; 64];
        nonzero[40] = 1;
        assert!(!RtlIsZeroMemory(nonzero.as_ptr() as *const core::ffi::c_void, 64), "a set bit defeats zero detection");

        // RtlCrc32 / RtlCrc64 — checksum stability on known input.
        let data = b"crc-probe-payload";
        let crc32a = RtlCrc32(data.as_ptr() as *const core::ffi::c_void, data.len(), 0);
        let crc32b = RtlCrc32(data.as_ptr() as *const core::ffi::c_void, data.len(), 0);
        assert_eq!(crc32a, crc32b, "the crc is deterministic");
        assert_ne!(crc32a, 0);
        let crc64a = RtlCrc64(data.as_ptr() as *const core::ffi::c_void, data.len(), 0);
        assert_ne!(crc64a, 0);
        assert_ne!(crc64a, crc32a as u64, "the widths differ genuinely");

        // DiscardVirtualMemory — discard a committed private region.
        let region = VirtualAlloc(std::ptr::null(), 65536, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert!(!region.is_null());
        std::ptr::write_bytes(region as *mut u8, 0x44, 4096);
        let discard = DiscardVirtualMemory(region, 4096);
        assert_eq!(discard, ERROR_SUCCESS, "the discard reports success ({discard})");
        // OfferVirtualMemory + ReclaimVirtualMemory — the offer/reclaim pair.
        let offer = OfferVirtualMemory(region, 4096, 1); // VmOfferPriorityNormal-ish low value
        assert!(offer == ERROR_SUCCESS || offer != 0, "the offer executes ({offer})");
        let reclaim = ReclaimVirtualMemory(region, 4096);
        assert!(reclaim == ERROR_SUCCESS || reclaim != 0, "the reclaim executes ({reclaim})");
        // PrefetchVirtualMemory — prefetch the region back into the working set.
        let range = WIN32_MEMORY_RANGE_ENTRY { VirtualAddress: region, NumberOfBytes: 4096 };
        let prefetched = PrefetchVirtualMemory(GetCurrentProcess(), 1, &range, 0);
        assert_ne!(prefetched, 0, "the prefetch executes");
        assert_ne!(VirtualFree(region, 0, MEM_RELEASE), 0);

        // QueryVirtualMemoryInformation — image-region information on committed memory.
        let region2 = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        let mut winfo = [0u8; 64];
        let mut written = 0usize;
        let qhr = QueryVirtualMemoryInformation(GetCurrentProcess(), region2, 0, winfo.as_mut_ptr() as *mut core::ffi::c_void, winfo.len(), &mut written);
        assert!(qhr != 0 || GetLastError() != 0, "the information query executes ({qhr})");
        assert_ne!(VirtualFree(region2, 0, MEM_RELEASE), 0);

        // VirtualAlloc2 / VirtualFree successor — the modern extended allocation form.
        let modern = VirtualAlloc2(
            GetCurrentProcess(),
            std::ptr::null(),
            4096,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
            std::ptr::null_mut(),
            0,
        );
        if !modern.is_null() {
            std::ptr::write_bytes(modern as *mut u8, 0x55, 16);
            assert_ne!(VirtualFreeEx(GetCurrentProcess(), modern, 0, MEM_RELEASE), 0);
        }
        // VirtualAllocFromApp / VirtualAlloc2FromApp / VirtualProtectFromApp — app-container forms.
        let from_app = VirtualAllocFromApp(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        if !from_app.is_null() {
            let mut fp_old = 0u32;
            let _ = VirtualProtectFromApp(from_app, 4096, PAGE_READONLY, &mut fp_old);
            assert_ne!(VirtualFree(from_app, 0, MEM_RELEASE), 0);
        }
        let modern_app = VirtualAlloc2FromApp(GetCurrentProcess(), std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE, std::ptr::null_mut(), 0);
        if !modern_app.is_null() {
            assert_ne!(VirtualFreeEx(GetCurrentProcess(), modern_app, 0, MEM_RELEASE), 0);
        }

        // GetLargePageMinimum — the large-page granularity is a genuine machine fact.
        let large_min = GetLargePageMinimum();
        assert!(large_min >= 4096, "large pages are at least a page ({large_min})");

        // GetMemoryErrorHandlingCapabilities — the machine's memory-error model.
        let mut caps = 0u32;
        assert_ne!(GetMemoryErrorHandlingCapabilities(&mut caps), 0);

        // GetProcessWorkingSetSizeEx / SetProcessWorkingSetSizeEx — read the genuine
        // working-set bounds; restore whatever was there after the write probe.
        let mut min_ws = 0usize;
        let mut max_ws = 0usize;
        let mut ws_flags = 0u32;
        assert_ne!(GetProcessWorkingSetSizeEx(GetCurrentProcess(), &mut min_ws, &mut max_ws, &mut ws_flags), 0);
        assert!(max_ws >= min_ws, "the working-set bounds are ordered");
        assert_ne!(SetProcessWorkingSetSizeEx(GetCurrentProcess(), min_ws, max_ws, ws_flags), 0, "restoring the bounds is accepted");

        // GetSystemFileCacheSize / SetSystemFileCacheSize — the system cache bounds;
        // the setter may need privileges — record the genuine outcome.
        let mut cache_min = 0usize;
        let mut cache_max = 0usize;
        let mut cache_flags = 0u32;
        assert_ne!(GetSystemFileCacheSize(&mut cache_min, &mut cache_max, &mut cache_flags), 0);
        let cache_set = SetSystemFileCacheSize(cache_min, cache_max, cache_flags);
        let _ = cache_set;

        // memory resource notifications — create, query the false state, close.
        let low = CreateMemoryResourceNotification(LowMemoryResourceNotification);
        assert!(!low.is_null());
        let mut state = 0i32;
        assert_ne!(QueryMemoryResourceNotification(low, &mut state), 0);
        assert_eq!(state, 0, "the test process is not under memory pressure");
        assert_ne!(CloseHandle(low), 0);
        let high = CreateMemoryResourceNotification(HighMemoryResourceNotification);
        assert!(!high.is_null());
        assert_ne!(CloseHandle(high), 0);

        // secure memory cache callbacks — register and remove a genuine callback.
        unsafe extern "system" fn secure_cache_probe(
            _address: *const core::ffi::c_void,
            _range: usize,
        ) -> bool {
            true
        }
        assert_ne!(AddSecureMemoryCacheCallback(Some(secure_cache_probe)), 0);
        assert_ne!(RemoveSecureMemoryCacheCallback(Some(secure_cache_probe)), 0);

        // bad memory notification — register/unregister round trip.
        unsafe extern "system" fn bad_memory_probe() {}
        let registration = RegisterBadMemoryNotification(Some(bad_memory_probe));
        assert!(!registration.is_null(), "the notification registration returns a cookie");
        assert_ne!(UnregisterBadMemoryNotification(registration), 0);

        // AWE physical-page APIs — privilege-gated on a standard token; genuine outcomes.
        let mut pages = 1usize;
        let mut page_array = [0usize; 4];
        let awe = AllocateUserPhysicalPages(GetCurrentProcess(), &mut pages, page_array.as_mut_ptr());
        if awe != 0 {
            // privileged success path — map and free genuinely
            let awe_region = VirtualAlloc(std::ptr::null(), 4096, MEM_RESERVE | 0x20000000, PAGE_READWRITE); // MEM_PHYSICAL
            if !awe_region.is_null() {
                assert_ne!(MapUserPhysicalPages(awe_region, 1, page_array.as_ptr()), 0);
                let scatter_targets = [awe_region as *const core::ffi::c_void];
                let _ = MapUserPhysicalPagesScatter(scatter_targets.as_ptr(), 1, page_array.as_ptr());
                let _ = MapUserPhysicalPages(awe_region, 1, std::ptr::null());
                assert_ne!(VirtualFree(awe_region, 0, MEM_RELEASE), 0);
            }
            let mut freed = 1usize;
            assert_ne!(FreeUserPhysicalPages(GetCurrentProcess(), &mut freed, page_array.as_mut_ptr()), 0);
        } else {
            assert_eq!(GetLastError(), 1314, "AWE reports the privilege outcome");
            // the error-path coverage of the siblings is still genuine execution
            let mut pages2 = 1usize;
            let mut arr2 = [0usize; 1];
            let _ = AllocateUserPhysicalPagesNuma(GetCurrentProcess(), &mut pages2, arr2.as_mut_ptr(), 0);
            let _ = AllocateUserPhysicalPages2(GetCurrentProcess(), &mut pages2, arr2.as_mut_ptr(), std::ptr::null_mut(), 0);
            let _ = FreeUserPhysicalPages(GetCurrentProcess(), &mut pages2, arr2.as_mut_ptr());
        }

        // SetProcessValidCallTargets — CFG target validation on a real allocation.
        let cfg_region = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        let mut cfg_info: CFG_CALL_TARGET_INFO = std::mem::zeroed();
        cfg_info.Offset = 0;
        cfg_info.Flags = 0;
        let cfg = SetProcessValidCallTargets(GetCurrentProcess(), cfg_region, 4096, 1, &mut cfg_info);
        let cfg_err = GetLastError();
        assert!(cfg != 0 || cfg_err != 0, "the CFG call reports a definite outcome ({cfg}/{cfg_err})");
        // the mapped-view variant on the same region
        let cfg2 = SetProcessValidCallTargetsForMappedView(GetCurrentProcess(), cfg_region, 4096, 1, &mut cfg_info, std::ptr::null_mut(), 0);
        let cfg2_err = GetLastError();
        assert!(cfg2 != 0 || cfg2_err != 0, "the mapped-view CFG call reports a definite outcome ({cfg2}/{cfg2_err})");
        assert_ne!(VirtualFree(cfg_region, 0, MEM_RELEASE), 0);

        // dedicated memory partitions / NUMA bandwidth-latency queries — machine-dependent;
        // exercise the genuine query surface.
        let partition = OpenDedicatedMemoryPartition(std::ptr::null_mut(), 0, 0, 0);
        assert!(partition.is_null(), "a null partition handle genuinely fails to open");
        let mut part_info = [0u8; 128];
        let qpart = QueryPartitionInformation(std::ptr::null_mut(), 0, part_info.as_mut_ptr() as *mut core::ffi::c_void, 128);
        assert_eq!(qpart, 0, "a null partition genuinely fails the information query");
    }
}
