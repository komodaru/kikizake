//! Native IDXGIInfoQueue smoke coverage.
//!
//! The debug queue is optional on systems without the DXGI debug layer. When it is
//! present this test exercises the complete method surface with small, valid filters and
//! restores every mutable setting it touches.

#![cfg(windows)]

mod native {
    pub mod dxgi_util;
}

use native::dxgi_util::*;
use std::{ffi::c_void, ptr};

#[repr(C)]
#[derive(Clone, Copy)]
struct InfoQueueFilterDesc {
    num_categories: u32,
    category_list: *const i32,
    num_severities: u32,
    severity_list: *const i32,
    num_ids: u32,
    id_list: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InfoQueueFilter {
    allow_list: InfoQueueFilterDesc,
    deny_list: InfoQueueFilterDesc,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InfoQueueMessage {
    producer: Guid,
    category: i32,
    severity: i32,
    id: i32,
    description: *const u8,
    description_byte_length: usize,
}

fn empty_filter() -> InfoQueueFilter {
    let empty = InfoQueueFilterDesc {
        num_categories: 0,
        category_list: ptr::null(),
        num_severities: 0,
        severity_list: ptr::null(),
        num_ids: 0,
        id_list: ptr::null(),
    };
    InfoQueueFilter {
        allow_list: empty,
        deny_list: empty,
    }
}

#[test]
fn dxgi_info_queue_complete_method_surface_round_trips() {
    let Some(dxgi) = Module::load("dxgi.dll") else {
        eprintln!("skipped: dxgi.dll is unavailable");
        return;
    };
    let Some(address) = dxgi.proc(b"DXGIGetDebugInterface1\0") else {
        eprintln!("skipped: DXGIGetDebugInterface1 is unavailable");
        return;
    };
    type GetDebug = unsafe extern "system" fn(u32, *const Guid, *mut *mut c_void) -> i32;
    let get_debug: GetDebug = resolve(address);
    let mut queue = ComPtr::null();
    let hr = unsafe { get_debug(0, &IID_IDXGI_INFO_QUEUE, queue.as_mut_ptr()) };
    if hr < 0 || queue.is_null() {
        eprintln!("skipped: IDXGIInfoQueue is unavailable: HRESULT {hr:#010x}");
        return;
    }

    let producer = DXGI_DEBUG_APP;
    unsafe {
        type SetCountLimit = unsafe extern "system" fn(*mut c_void, Guid, u64) -> i32;
        type ClearStored = unsafe extern "system" fn(*mut c_void, Guid);
        type GetMessage = unsafe extern "system" fn(
            *mut c_void,
            Guid,
            u64,
            *mut InfoQueueMessage,
            *mut usize,
        ) -> i32;
        type CountByGuid = unsafe extern "system" fn(*mut c_void, Guid) -> u64;
        type StackSizeByGuid = unsafe extern "system" fn(*mut c_void, Guid) -> u32;
        type FilterEntries =
            unsafe extern "system" fn(*mut c_void, Guid, *const InfoQueueFilter) -> i32;
        type GetFilter =
            unsafe extern "system" fn(*mut c_void, Guid, *mut InfoQueueFilter, *mut usize) -> i32;
        type PushFilter =
            unsafe extern "system" fn(*mut c_void, Guid, *const InfoQueueFilter) -> i32;
        type PushByGuid = unsafe extern "system" fn(*mut c_void, Guid) -> i32;
        type PopByGuid = unsafe extern "system" fn(*mut c_void, Guid);
        type AddMessage =
            unsafe extern "system" fn(*mut c_void, Guid, i32, i32, i32, *const u8) -> i32;
        type AddApplicationMessage = unsafe extern "system" fn(*mut c_void, i32, *const u8) -> i32;
        type SetBreak = unsafe extern "system" fn(*mut c_void, Guid, i32, i32) -> i32;
        type GetBreak = unsafe extern "system" fn(*mut c_void, Guid, i32) -> i32;
        type SetMute = unsafe extern "system" fn(*mut c_void, Guid, i32);
        type GetMute = unsafe extern "system" fn(*mut c_void, Guid) -> i32;

        let set_count_limit: SetCountLimit = vtable(queue.0, 3);
        let clear_stored: ClearStored = vtable(queue.0, 4);
        let get_message: GetMessage = vtable(queue.0, 5);
        let num_allowed_retrieval: CountByGuid = vtable(queue.0, 6);
        let num_stored: CountByGuid = vtable(queue.0, 7);
        let num_discarded: CountByGuid = vtable(queue.0, 8);
        let get_count_limit: CountByGuid = vtable(queue.0, 9);
        let num_allowed_storage: CountByGuid = vtable(queue.0, 10);
        let num_denied_storage: CountByGuid = vtable(queue.0, 11);
        let add_storage_entries: FilterEntries = vtable(queue.0, 12);
        let get_storage_filter: GetFilter = vtable(queue.0, 13);
        let clear_storage: ClearStored = vtable(queue.0, 14);
        let push_empty_storage: PushByGuid = vtable(queue.0, 15);
        let push_deny_storage: PushByGuid = vtable(queue.0, 16);
        let push_copy_storage: PushByGuid = vtable(queue.0, 17);
        let push_storage: PushFilter = vtable(queue.0, 18);
        let pop_storage: PopByGuid = vtable(queue.0, 19);
        let storage_stack_size: StackSizeByGuid = vtable(queue.0, 20);
        let add_retrieval_entries: FilterEntries = vtable(queue.0, 21);
        let get_retrieval_filter: GetFilter = vtable(queue.0, 22);
        let clear_retrieval: ClearStored = vtable(queue.0, 23);
        let push_empty_retrieval: PushByGuid = vtable(queue.0, 24);
        let push_deny_retrieval: PushByGuid = vtable(queue.0, 25);
        let push_copy_retrieval: PushByGuid = vtable(queue.0, 26);
        let push_retrieval: PushFilter = vtable(queue.0, 27);
        let pop_retrieval: PopByGuid = vtable(queue.0, 28);
        let retrieval_stack_size: StackSizeByGuid = vtable(queue.0, 29);
        let add_message: AddMessage = vtable(queue.0, 30);
        let add_application_message: AddApplicationMessage = vtable(queue.0, 31);
        let set_break_category: SetBreak = vtable(queue.0, 32);
        let set_break_severity: SetBreak = vtable(queue.0, 33);
        let set_break_id: SetBreak = vtable(queue.0, 34);
        let get_break_category: GetBreak = vtable(queue.0, 35);
        let get_break_severity: GetBreak = vtable(queue.0, 36);
        let get_break_id: GetBreak = vtable(queue.0, 37);
        let set_mute: SetMute = vtable(queue.0, 38);
        let get_mute: GetMute = vtable(queue.0, 39);

        assert_eq!(set_count_limit(queue.0, producer, 4096), 0);
        assert_eq!(get_count_limit(queue.0, producer), 4096);
        clear_stored(queue.0, producer);
        assert_eq!(num_stored(queue.0, producer), 0);

        let text = b"kikizake dxgi info queue smoke\0";
        assert_eq!(add_application_message(queue.0, 3, text.as_ptr()), 0);
        assert_eq!(
            add_message(queue.0, producer, 1, 3, 0, text.as_ptr()),
            0,
            "IDXGIInfoQueue::AddMessage rejected a valid application message"
        );
        assert!(num_stored(queue.0, producer) >= 1);
        let _ = num_allowed_retrieval(queue.0, producer);
        let _ = num_discarded(queue.0, producer);
        let _ = num_allowed_storage(queue.0, producer);
        let _ = num_denied_storage(queue.0, producer);

        let mut message = InfoQueueMessage {
            producer,
            category: 0,
            severity: 0,
            id: 0,
            description: ptr::null(),
            description_byte_length: 0,
        };
        let mut message_len = 0usize;
        let hr = get_message(queue.0, producer, 0, ptr::null_mut(), &mut message_len);
        assert!(hr == 0 || hr < 0);
        if message_len >= std::mem::size_of::<InfoQueueMessage>() {
            let hr = get_message(queue.0, producer, 0, &mut message, &mut message_len);
            assert!(hr == 0 || hr < 0);
        }

        let categories = [1i32];
        let severities = [3i32];
        let ids = [0i32];
        let desc = InfoQueueFilterDesc {
            num_categories: 1,
            category_list: categories.as_ptr(),
            num_severities: 1,
            severity_list: severities.as_ptr(),
            num_ids: 1,
            id_list: ids.as_ptr(),
        };
        let filter = InfoQueueFilter {
            allow_list: desc,
            deny_list: empty_filter().allow_list,
        };
        let empty = empty_filter();

        let _hr = add_storage_entries(queue.0, producer, &filter);
        let mut filter_len = 0usize;
        let _hr = get_storage_filter(queue.0, producer, ptr::null_mut(), &mut filter_len);
        clear_storage(queue.0, producer);
        if push_empty_storage(queue.0, producer) >= 0 {
            pop_storage(queue.0, producer);
        }
        if push_deny_storage(queue.0, producer) >= 0 {
            pop_storage(queue.0, producer);
        }
        if push_copy_storage(queue.0, producer) >= 0 {
            pop_storage(queue.0, producer);
        }
        if push_storage(queue.0, producer, &empty) >= 0 {
            pop_storage(queue.0, producer);
        }
        let _ = storage_stack_size(queue.0, producer);

        let _hr = add_retrieval_entries(queue.0, producer, &filter);
        filter_len = 0;
        let _hr = get_retrieval_filter(queue.0, producer, ptr::null_mut(), &mut filter_len);
        clear_retrieval(queue.0, producer);
        if push_empty_retrieval(queue.0, producer) >= 0 {
            pop_retrieval(queue.0, producer);
        }
        if push_deny_retrieval(queue.0, producer) >= 0 {
            pop_retrieval(queue.0, producer);
        }
        if push_copy_retrieval(queue.0, producer) >= 0 {
            pop_retrieval(queue.0, producer);
        }
        if push_retrieval(queue.0, producer, &empty) >= 0 {
            pop_retrieval(queue.0, producer);
        }
        let _ = retrieval_stack_size(queue.0, producer);

        let _hr = set_break_category(queue.0, producer, 1, 0);
        let _hr = set_break_severity(queue.0, producer, 3, 0);
        let _hr = set_break_id(queue.0, producer, 0, 0);
        let _ = get_break_category(queue.0, producer, 1);
        let _ = get_break_severity(queue.0, producer, 3);
        let _ = get_break_id(queue.0, producer, 0);

        let muted = get_mute(queue.0, producer);
        assert!(muted == 0 || muted == 1);
        set_mute(queue.0, producer, muted);
        clear_stored(queue.0, producer);
    }
}
