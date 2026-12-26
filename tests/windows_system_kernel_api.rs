#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::Kernel::*;

#[repr(C, align(16))]
struct AlignedSListHeader {
    header: SLIST_HEADER,
}

#[repr(C, align(16))]
struct AlignedSListEntry {
    entry: SLIST_ENTRY,
}

fn entry() -> AlignedSListEntry {
    AlignedSListEntry {
        entry: SLIST_ENTRY {
            Next: ptr::null_mut(),
        },
    }
}

#[test]
fn rtl_slist_operations_preserve_lifo_order_and_depth() {
    unsafe {
        let mut head = AlignedSListHeader {
            header: SLIST_HEADER::default(),
        };
        let head_ptr = &raw mut head.header;
        assert_eq!(std::mem::align_of::<AlignedSListHeader>(), 16);
        assert_eq!(head_ptr as usize & 15, 0);

        RtlInitializeSListHead(head_ptr);
        assert_eq!(RtlQueryDepthSList(head_ptr), 0);
        assert!(RtlFirstEntrySList(head_ptr).is_null());
        assert!(RtlInterlockedPopEntrySList(head_ptr).is_null());
        assert!(RtlInterlockedFlushSList(head_ptr).is_null());

        let mut entries: [AlignedSListEntry; 5] = std::array::from_fn(|_| entry());
        let p0 = &raw mut entries[0].entry;
        let p1 = &raw mut entries[1].entry;
        let p2 = &raw mut entries[2].entry;
        let p3 = &raw mut entries[3].entry;
        for entry in [p0, p1, p2, p3] {
            assert_eq!(entry as usize & 15, 0);
        }

        assert!(RtlInterlockedPushEntrySList(head_ptr, p0).is_null());
        assert_eq!(RtlQueryDepthSList(head_ptr), 1);
        assert_eq!(RtlFirstEntrySList(head_ptr), p0);

        assert_eq!(RtlInterlockedPushEntrySList(head_ptr, p1), p0);
        assert_eq!(RtlInterlockedPushEntrySList(head_ptr, p2), p1);
        assert_eq!(RtlQueryDepthSList(head_ptr), 3);
        assert_eq!(RtlFirstEntrySList(head_ptr), p2);
        assert_eq!(RtlFirstEntrySList(head_ptr), p2);

        assert_eq!(RtlInterlockedPopEntrySList(head_ptr), p2);
        assert_eq!(RtlQueryDepthSList(head_ptr), 2);
        assert_eq!(RtlFirstEntrySList(head_ptr), p1);

        assert_eq!(RtlInterlockedFlushSList(head_ptr), p1);
        assert_eq!(RtlQueryDepthSList(head_ptr), 0);
        assert!(RtlFirstEntrySList(head_ptr).is_null());
        assert!(RtlInterlockedPopEntrySList(head_ptr).is_null());

        for entry in [p0, p1, p2, p3] {
            (*entry).Next = ptr::null_mut();
        }

        (*p0).Next = p1;
        assert!(RtlInterlockedPushListSListEx(head_ptr, p0, p1, 2).is_null());
        assert_eq!(RtlQueryDepthSList(head_ptr), 2);
        assert_eq!(RtlFirstEntrySList(head_ptr), p0);

        (*p2).Next = p3;
        assert_eq!(RtlInterlockedPushListSListEx(head_ptr, p2, p3, 2), p0);
        assert_eq!(RtlQueryDepthSList(head_ptr), 4);
        assert_eq!(RtlFirstEntrySList(head_ptr), p2);

        for expected in [p2, p3, p0, p1] {
            assert_eq!(RtlInterlockedPopEntrySList(head_ptr), expected);
        }
        assert_eq!(RtlQueryDepthSList(head_ptr), 0);
        assert!(RtlFirstEntrySList(head_ptr).is_null());
        assert!(RtlInterlockedPopEntrySList(head_ptr).is_null());
    }
}
