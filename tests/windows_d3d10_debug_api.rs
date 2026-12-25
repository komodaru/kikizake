//! Native Direct3D 10 SDK-layers interfaces: ID3D10Debug, ID3D10SwitchToRef and
//! ID3D10InfoQueue.
//!
//! These interfaces exist only when the optional Direct3D SDK debug layer is installed. The
//! test therefore skips at runtime on minimal machines, but every method is still type-checked
//! and exercised whenever the layer is present (as on the coverage runner image).

#![cfg(windows)]

mod native {
    pub mod d3d10_util;
}

use std::{ffi::c_void, ptr};

use native::d3d10_util::{
    IID_ID3D10_DEBUG, IID_ID3D10_INFO_QUEUE, IID_ID3D10_SWITCH_TO_REF, create_device_flags, vtable,
};

macro_rules! vcall {
    ($object:expr, $slot:expr, () -> $ret:ty, ()) => {{
        type F = unsafe extern "system" fn(*mut c_void) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object) }
    }};
    ($object:expr, $slot:expr, ($($ty:ty),+) -> $ret:ty, ($($arg:expr),+ $(,)?)) => {{
        type F = unsafe extern "system" fn(*mut c_void, $($ty),+) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object, $($arg),+) }
    }};
}

#[repr(C)]
#[derive(Default)]
struct Message {
    category: i32,
    severity: i32,
    id: i32,
    description: *const u8,
    description_byte_length: usize,
}

#[repr(C)]
#[derive(Default)]
struct FilterDesc {
    num_categories: u32,
    category_list: *mut i32,
    num_severities: u32,
    severity_list: *mut i32,
    num_ids: u32,
    id_list: *mut i32,
}

#[repr(C)]
#[derive(Default)]
struct InfoQueueFilter {
    allow_list: FilterDesc,
    deny_list: FilterDesc,
}

fn debug_device() -> Option<native::d3d10_util::ComPtr> {
    // D3D10_CREATE_DEVICE_DEBUG. This fails with DXGI_ERROR_SDK_COMPONENT_MISSING when the
    // optional Graphics Tools component is not installed.
    create_device_flags(2)
}

#[test]
fn d3d10_debug_interface_complete_surface() {
    let Some(device) = debug_device() else {
        eprintln!("skipped: D3D10 SDK debug layer is unavailable");
        return;
    };
    let (hr, debug) = device.query_interface(&IID_ID3D10_DEBUG);
    if hr < 0 || debug.is_null() {
        eprintln!("skipped: ID3D10Debug unavailable: HRESULT {hr:#010x}");
        return;
    }

    let original_mask = vcall!(debug.0, 4, () -> u32, ());
    let _hr = vcall!(debug.0, 3, (u32) -> i32, (original_mask));
    let original_delay = vcall!(debug.0, 6, () -> u32, ());
    let _hr = vcall!(debug.0, 5, (u32) -> i32, (0));
    let _hr = vcall!(debug.0, 5, (u32) -> i32, (original_delay));
    let _hr = vcall!(debug.0, 7, (*mut c_void) -> i32, (ptr::null_mut()));
    let mut chain = native::d3d10_util::ComPtr::null();
    let _hr = vcall!(debug.0, 8, (*mut *mut c_void) -> i32, (chain.as_mut_ptr()));
    let _hr = vcall!(debug.0, 9, () -> i32, ());
}

#[test]
fn d3d10_switch_to_ref_interface_complete_surface() {
    let Some(device) = debug_device() else {
        eprintln!("skipped: D3D10 SDK debug layer is unavailable");
        return;
    };
    let (hr, switch) = device.query_interface(&IID_ID3D10_SWITCH_TO_REF);
    if hr < 0 || switch.is_null() {
        eprintln!("skipped: ID3D10SwitchToRef unavailable: HRESULT {hr:#010x}");
        return;
    }
    let original = vcall!(switch.0, 4, () -> i32, ());
    let _previous = vcall!(switch.0, 3, (i32) -> i32, (0));
    let _ = vcall!(switch.0, 4, () -> i32, ());
    let _previous = vcall!(switch.0, 3, (i32) -> i32, (original));
}

#[test]
fn d3d10_info_queue_complete_surface() {
    let Some(device) = debug_device() else {
        eprintln!("skipped: D3D10 SDK debug layer is unavailable");
        return;
    };
    let (hr, queue) = device.query_interface(&IID_ID3D10_INFO_QUEUE);
    if hr < 0 || queue.is_null() {
        eprintln!("skipped: ID3D10InfoQueue unavailable: HRESULT {hr:#010x}");
        return;
    }
    let q = queue.0;
    let filter = InfoQueueFilter::default();

    let original_limit = vcall!(q, 11, () -> u64, ());
    let _hr = vcall!(q, 3, (u64) -> i32, (1024));
    let _hr = vcall!(q, 3, (u64) -> i32, (original_limit));
    vcall!(q, 4, () -> (), ());
    let mut message_size = 0usize;
    let _hr = vcall!(q, 5, (u64, *mut Message, *mut usize) -> i32, (0, ptr::null_mut(), &raw mut message_size));
    let _allowed = vcall!(q, 6, () -> u64, ());
    let _denied = vcall!(q, 7, () -> u64, ());
    let _stored = vcall!(q, 8, () -> u64, ());
    let _retrievable = vcall!(q, 9, () -> u64, ());
    let _discarded = vcall!(q, 10, () -> u64, ());

    let _hr = vcall!(q, 12, (*const InfoQueueFilter) -> i32, (&filter));
    let mut filter_size = 0usize;
    let _hr = vcall!(q, 13, (*mut InfoQueueFilter, *mut usize) -> i32, (ptr::null_mut(), &raw mut filter_size));
    vcall!(q, 14, () -> (), ());
    let _hr = vcall!(q, 15, () -> i32, ());
    vcall!(q, 18, () -> (), ());
    let _hr = vcall!(q, 16, () -> i32, ());
    vcall!(q, 18, () -> (), ());
    let _hr = vcall!(q, 17, (*const InfoQueueFilter) -> i32, (&filter));
    vcall!(q, 18, () -> (), ());
    let _stack = vcall!(q, 19, () -> u32, ());

    let _hr = vcall!(q, 20, (*const InfoQueueFilter) -> i32, (&filter));
    let mut retrieval_size = 0usize;
    let _hr = vcall!(q, 21, (*mut InfoQueueFilter, *mut usize) -> i32, (ptr::null_mut(), &raw mut retrieval_size));
    vcall!(q, 22, () -> (), ());
    let _hr = vcall!(q, 23, () -> i32, ());
    vcall!(q, 26, () -> (), ());
    let _hr = vcall!(q, 24, () -> i32, ());
    vcall!(q, 26, () -> (), ());
    let _hr = vcall!(q, 25, (*const InfoQueueFilter) -> i32, (&filter));
    vcall!(q, 26, () -> (), ());
    let _stack = vcall!(q, 27, () -> u32, ());

    let text = c"kikizake info-queue smoke";
    let _hr = vcall!(q, 28, (i32, i32, i32, *const u8) -> i32, (9, 0, 0, text.as_ptr().cast()));
    let _hr = vcall!(q, 29, (i32, *const u8) -> i32, (0, text.as_ptr().cast()));
    if vcall!(q, 8, () -> u64, ()) > 0 {
        let mut needed = 0usize;
        let first = vcall!(q, 5, (u64, *mut Message, *mut usize) -> i32, (0, ptr::null_mut(), &raw mut needed));
        if first < 0 && needed >= std::mem::size_of::<Message>() {
            let mut storage = vec![0u8; needed];
            let _hr = vcall!(
                q,
                5,
                (u64, *mut Message, *mut usize) -> i32,
                (0, storage.as_mut_ptr().cast(), &raw mut needed)
            );
        }
    }

    for (slot, value) in [(30, 9), (31, 0), (32, 0)] {
        let _hr = vcall!(q, slot, (i32, i32) -> i32, (value, 0));
    }
    let _ = vcall!(q, 33, (i32) -> i32, (9));
    let _ = vcall!(q, 34, (i32) -> i32, (0));
    let _ = vcall!(q, 35, (i32) -> i32, (0));
    let original_mute = vcall!(q, 37, () -> i32, ());
    vcall!(q, 36, (i32) -> (), (1));
    assert_eq!(vcall!(q, 37, () -> i32, ()), 1);
    vcall!(q, 36, (i32) -> (), (original_mute));
}
