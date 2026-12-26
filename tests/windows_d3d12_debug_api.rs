//! Native smoke coverage for Direct3D 12 exports, debug layer, debug objects,
//! GPU-based-validation diagnostics, and info-queue APIs.
//!
//! The debug layer is optional Windows functionality. Interfaces are queried
//! independently and methods are exercised only when the object exists. Debug
//! validation error results are acceptable; process integrity is the smoke
//! contract for validation-oriented entry points.

#![cfg(windows)]

mod native {
    pub mod d3d12_surface;
}

use native::d3d12_surface::*;
use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn accepted(hr: HResult, operation: &str) {
    if hr < 0 {
        eprintln!("{operation}: HRESULT {hr:#010x}");
    }
}

fn enable_debug_layer() -> bool {
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        return false;
    };
    type GetDebugInterface = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
    let Some(get_debug) = d3d12.export::<GetDebugInterface>(b"D3D12GetDebugInterface\0") else {
        return false;
    };
    let mut debug = ComPtr::null();
    // SAFETY: the output pointer is writable and receives one owned reference.
    let hr = unsafe { get_debug(&IID_ID3D12DEBUG, debug.as_mut_ptr()) };
    if hr < 0 || debug.is_null() {
        return false;
    }
    unsafe {
        type EnableDebugLayer = unsafe extern "system" fn(*mut c_void);
        let enable: EnableDebugLayer = vtable(debug.0, 3);
        enable(debug.0);
    }
    true
}

#[test]
fn d3d12_experimental_feature_and_global_interface_exports() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        skip("d3d12.dll is unavailable");
        return;
    };

    type EnableExperimentalFeatures =
        unsafe extern "system" fn(u32, *const Guid, *mut c_void, *mut u32) -> HResult;
    if let Some(enable_experimental) =
        d3d12.export::<EnableExperimentalFeatures>(b"D3D12EnableExperimentalFeatures\0")
    {
        // Zero features is a no-op query of the entry point: it cannot remove
        // existing devices or alter process-global experimental feature state.
        // SAFETY: all input arrays are empty and null.
        let hr = unsafe { enable_experimental(0, ptr::null(), ptr::null_mut(), ptr::null_mut()) };
        accepted(hr, "D3D12EnableExperimentalFeatures");
    } else {
        skip("D3D12EnableExperimentalFeatures is unavailable");
    }

    type GetInterface =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> HResult;
    if let Some(get_interface) = d3d12.export::<GetInterface>(b"D3D12GetInterface\0") {
        for clsid in [
            CLSID_D3D12DEBUG,
            CLSID_D3D12TOOLS,
            CLSID_D3D12DEVICEREMOVEDEXTENDEDDATA,
            CLSID_D3D12SDKCONFIGURATION,
            CLSID_D3D12DEVICEFACTORY,
            CLSID_D3D12DSRDEVICEFACTORY,
        ] {
            let mut object = ComPtr::null();
            // SAFETY: output storage is writable. Unknown or unavailable classes
            // return ordinary HRESULT errors.
            let hr = unsafe { get_interface(&clsid, &guid(0, 0, 0, [0; 8]), object.as_mut_ptr()) };
            accepted(hr, "D3D12GetInterface");
        }
    } else {
        skip("D3D12GetInterface is unavailable");
    }
}

#[test]
fn d3d12_debug_layer_versioned_interfaces() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        skip("d3d12.dll is unavailable");
        return;
    };
    type GetDebugInterface = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
    let Some(get_debug) = d3d12.export::<GetDebugInterface>(b"D3D12GetDebugInterface\0") else {
        skip("D3D12GetDebugInterface is unavailable");
        return;
    };

    let mut debug_objects = Vec::new();
    for iid in [
        IID_ID3D12DEBUG,
        IID_ID3D12DEBUG1,
        IID_ID3D12DEBUG2,
        IID_ID3D12DEBUG3,
        IID_ID3D12DEBUG4,
        IID_ID3D12DEBUG5,
        IID_ID3D12DEBUG6,
    ] {
        let mut object = ComPtr::null();
        // SAFETY: output storage is writable.
        let hr = unsafe { get_debug(&iid, object.as_mut_ptr()) };
        if hr >= 0 && !object.is_null() {
            debug_objects.push((iid, object));
        }
    }
    if debug_objects.is_empty() {
        skip("no D3D12 debug interface is available");
        return;
    }

    unsafe {
        for (iid, object) in &debug_objects {
            type VoidThis = unsafe extern "system" fn(*mut c_void);
            type BoolThis = unsafe extern "system" fn(*mut c_void, i32);
            type FlagsThis = unsafe extern "system" fn(*mut c_void, u32);

            if *iid == IID_ID3D12DEBUG {
                let enable: VoidThis = vtable(object.0, 3);
                enable(object.0);
            }
            if *iid == IID_ID3D12DEBUG1 || *iid == IID_ID3D12DEBUG3 {
                let enable: VoidThis = vtable(object.0, 3);
                enable(object.0);
                let gpu_validation: BoolThis = vtable(object.0, 4);
                gpu_validation(object.0, 0);
                let synchronized_validation: BoolThis = vtable(object.0, 5);
                synchronized_validation(object.0, 0);
            }
            if *iid == IID_ID3D12DEBUG2 || *iid == IID_ID3D12DEBUG3 {
                let validation_flags: FlagsThis =
                    vtable(object.0, if *iid == IID_ID3D12DEBUG2 { 3 } else { 6 });
                validation_flags(object.0, 0);
            }
            if *iid == IID_ID3D12DEBUG4 {
                let disable: VoidThis = vtable(object.0, 7);
                disable(object.0);
                let enable: VoidThis = vtable(object.0, 3);
                enable(object.0);
            }
            if *iid == IID_ID3D12DEBUG5 {
                let auto_name: BoolThis = vtable(object.0, 8);
                auto_name(object.0, 1);
            }
            if *iid == IID_ID3D12DEBUG6 {
                let legacy_barriers: BoolThis = vtable(object.0, 9);
                legacy_barriers(object.0, 0);
            }
        }
    }
}

fn create_debug_fixture() -> Option<(ComPtr, ComPtr, ComPtr, ComPtr, ComPtr)> {
    if !enable_debug_layer() {
        return None;
    }
    let device = create_warp_device()?;
    let queue = create_command_queue(device.0)?;
    let (allocator, list) = create_command_list_pair(device.0)?;
    let resource = create_buffer(device.0, 1, 0, 256)?;
    Some((device, queue, allocator, list, resource))
}

#[test]
fn d3d12_debug_device_queue_list_and_gbv_interfaces() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some((device, queue, allocator, list, resource)) = create_debug_fixture() else {
        skip("a debug-enabled D3D12 fixture is unavailable");
        return;
    };
    let _ = &allocator;

    unsafe {
        let (hr, debug_device) = device.query_interface(&IID_ID3D12DEBUGDEVICE);
        if hr >= 0 {
            type SetFeatureMask = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            type GetFeatureMask = unsafe extern "system" fn(*mut c_void) -> u32;
            type ReportLiveDeviceObjects = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            let set_mask: SetFeatureMask = vtable(debug_device.0, 3);
            let old_mask = {
                let get_mask: GetFeatureMask = vtable(debug_device.0, 4);
                get_mask(debug_device.0)
            };
            let hr = set_mask(debug_device.0, old_mask);
            accepted(hr, "ID3D12DebugDevice::SetFeatureMask");
            let get_mask: GetFeatureMask = vtable(debug_device.0, 4);
            let _mask = get_mask(debug_device.0);
            let report: ReportLiveDeviceObjects = vtable(debug_device.0, 5);
            let hr = report(debug_device.0, 0);
            accepted(hr, "ID3D12DebugDevice::ReportLiveDeviceObjects");
        }

        let (hr, debug_device1) = device.query_interface(&IID_ID3D12DEBUGDEVICE1);
        if hr >= 0 {
            type DebugParameter =
                unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> HResult;
            let set_parameter: DebugParameter = vtable(debug_device1.0, 3);
            let get_parameter: DebugParameter = vtable(debug_device1.0, 4);
            let mut flags = 0u32;
            let hr = set_parameter(debug_device1.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugDevice1::SetDebugParameter");
            let hr = get_parameter(debug_device1.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugDevice1::GetDebugParameter");
            type ReportLiveDeviceObjects = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            let report: ReportLiveDeviceObjects = vtable(debug_device1.0, 5);
            let hr = report(debug_device1.0, 0);
            accepted(hr, "ID3D12DebugDevice1::ReportLiveDeviceObjects");
        }

        let (hr, debug_device2) = device.query_interface(&IID_ID3D12DEBUGDEVICE2);
        if hr >= 0 {
            type SetFeatureMask = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            type GetFeatureMask = unsafe extern "system" fn(*mut c_void) -> u32;
            type ReportLiveDeviceObjects = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            type DebugParameter =
                unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> HResult;
            let set_mask: SetFeatureMask = vtable(debug_device2.0, 3);
            let get_mask: GetFeatureMask = vtable(debug_device2.0, 4);
            let old_mask = get_mask(debug_device2.0);
            let hr = set_mask(debug_device2.0, old_mask);
            accepted(hr, "ID3D12DebugDevice2::SetFeatureMask");
            let _mask = get_mask(debug_device2.0);
            let report: ReportLiveDeviceObjects = vtable(debug_device2.0, 5);
            let hr = report(debug_device2.0, 0);
            accepted(hr, "ID3D12DebugDevice2::ReportLiveDeviceObjects");
            let set_parameter: DebugParameter = vtable(debug_device2.0, 6);
            let get_parameter: DebugParameter = vtable(debug_device2.0, 7);
            let mut flags = 0u32;
            let hr = set_parameter(debug_device2.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugDevice2::SetDebugParameter");
            let hr = get_parameter(debug_device2.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugDevice2::GetDebugParameter");
        }

        let (hr, debug_queue) = queue.query_interface(&IID_ID3D12DEBUGCOMMANDQUEUE);
        if hr >= 0 {
            type AssertResourceState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            let assert_state: AssertResourceState = vtable(debug_queue.0, 3);
            let _ = assert_state(debug_queue.0, resource.0, 0, 0);
        }

        let (hr, debug_queue1) = queue.query_interface(&IID_ID3D12DEBUGCOMMANDQUEUE1);
        if hr >= 0 {
            type AssertResourceState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            let assert_state: AssertResourceState = vtable(debug_queue1.0, 3);
            let _ = assert_state(debug_queue1.0, resource.0, 0, 0);
            type AssertResourceAccess =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            let assert_access: AssertResourceAccess = vtable(debug_queue1.0, 4);
            let _ = assert_access(debug_queue1.0, resource.0, 0, 0);
            type AssertTextureLayout =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            let assert_layout: AssertTextureLayout = vtable(debug_queue1.0, 5);
            let _ = assert_layout(debug_queue1.0, resource.0, 0, 0);
        }

        let (hr, debug_list) = list.query_interface(&IID_ID3D12DEBUGCOMMANDLIST);
        if hr >= 0 {
            type AssertResourceState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            type SetFeatureMask = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            type GetFeatureMask = unsafe extern "system" fn(*mut c_void) -> u32;
            let assert_state: AssertResourceState = vtable(debug_list.0, 3);
            let _ = assert_state(debug_list.0, resource.0, 0, 0);
            let get_mask: GetFeatureMask = vtable(debug_list.0, 5);
            let mask = get_mask(debug_list.0);
            let set_mask: SetFeatureMask = vtable(debug_list.0, 4);
            let hr = set_mask(debug_list.0, mask);
            accepted(hr, "ID3D12DebugCommandList::SetFeatureMask");
            let _mask = get_mask(debug_list.0);
        }

        let (hr, debug_list1) = list.query_interface(&IID_ID3D12DEBUGCOMMANDLIST1);
        if hr >= 0 {
            type AssertResourceState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            type DebugParameter =
                unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> HResult;
            let assert_state: AssertResourceState = vtable(debug_list1.0, 3);
            let _ = assert_state(debug_list1.0, resource.0, 0, 0);
            let set_parameter: DebugParameter = vtable(debug_list1.0, 4);
            let get_parameter: DebugParameter = vtable(debug_list1.0, 5);
            let mut flags = 0u32;
            let hr = set_parameter(debug_list1.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugCommandList1::SetDebugParameter");
            let hr = get_parameter(debug_list1.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugCommandList1::GetDebugParameter");
        }

        let (hr, debug_list2) = list.query_interface(&IID_ID3D12DEBUGCOMMANDLIST2);
        if hr >= 0 {
            type AssertResourceState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            type SetFeatureMask = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            type GetFeatureMask = unsafe extern "system" fn(*mut c_void) -> u32;
            type DebugParameter =
                unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> HResult;
            let assert_state: AssertResourceState = vtable(debug_list2.0, 3);
            let _ = assert_state(debug_list2.0, resource.0, 0, 0);
            let get_mask: GetFeatureMask = vtable(debug_list2.0, 5);
            let mask = get_mask(debug_list2.0);
            let set_mask: SetFeatureMask = vtable(debug_list2.0, 4);
            let hr = set_mask(debug_list2.0, mask);
            accepted(hr, "ID3D12DebugCommandList2::SetFeatureMask");
            let _mask = get_mask(debug_list2.0);
            let set_parameter: DebugParameter = vtable(debug_list2.0, 6);
            let get_parameter: DebugParameter = vtable(debug_list2.0, 7);
            let mut flags = 0u32;
            let hr = set_parameter(debug_list2.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugCommandList2::SetDebugParameter");
            let hr = get_parameter(debug_list2.0, 0, (&raw mut flags).cast(), 4);
            accepted(hr, "ID3D12DebugCommandList2::GetDebugParameter");
        }

        let (hr, debug_list3) = list.query_interface(&IID_ID3D12DEBUGCOMMANDLIST3);
        if hr >= 0 {
            type AssertResourceState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;
            type VoidAssert = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32);
            type SetFeatureMask = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            type GetFeatureMask = unsafe extern "system" fn(*mut c_void) -> u32;
            type DebugParameter =
                unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> HResult;
            let assert_state: AssertResourceState = vtable(debug_list3.0, 3);
            let _ = assert_state(debug_list3.0, resource.0, 0, 0);
            let get_mask: GetFeatureMask = vtable(debug_list3.0, 5);
            let mask = get_mask(debug_list3.0);
            let set_mask: SetFeatureMask = vtable(debug_list3.0, 4);
            let _hr = set_mask(debug_list3.0, mask);
            let _mask = get_mask(debug_list3.0);
            let set_parameter: DebugParameter = vtable(debug_list3.0, 6);
            let get_parameter: DebugParameter = vtable(debug_list3.0, 7);
            let mut flags = 0u32;
            let _hr = set_parameter(debug_list3.0, 0, (&raw mut flags).cast(), 4);
            let _hr = get_parameter(debug_list3.0, 0, (&raw mut flags).cast(), 4);
            let assert_access: VoidAssert = vtable(debug_list3.0, 8);
            assert_access(debug_list3.0, resource.0, 0, 0);
            let assert_layout: VoidAssert = vtable(debug_list3.0, 9);
            assert_layout(debug_list3.0, resource.0, 0, 0);
        }

        let (hr, gbv) = device.query_interface(&IID_ID3D12GBVDIAGNOSTICS);
        if hr >= 0 {
            type GetEntireStates =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i32, u32) -> HResult;
            let entire: GetEntireStates = vtable(gbv.0, 3);
            let mut states = [0i32; 4];
            let hr = entire(gbv.0, resource.0, states.as_mut_ptr(), 16);
            accepted(
                hr,
                "ID3D12GBVDiagnostics::GetGBVEntireSubresourceStatesData",
            );

            type GetSubresourceState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut i32) -> HResult;
            let subresource: GetSubresourceState = vtable(gbv.0, 4);
            let mut state = 0i32;
            let hr = subresource(gbv.0, resource.0, 0, &mut state);
            accepted(hr, "ID3D12GBVDiagnostics::GetGBVSubresourceState");

            type GetUniformState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i32) -> HResult;
            let uniform: GetUniformState = vtable(gbv.0, 5);
            let hr = uniform(gbv.0, resource.0, &mut state);
            accepted(hr, "ID3D12GBVDiagnostics::GetGBVResourceUniformState");

            type GetResourceInfo = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut u32,
                *mut u32,
            ) -> HResult;
            let info: GetResourceInfo = vtable(gbv.0, 6);
            let mut hash = 0u32;
            let mut offset = 0u32;
            let hr = info(gbv.0, resource.0, ptr::null_mut(), &mut hash, &mut offset);
            accepted(hr, "ID3D12GBVDiagnostics::GetGBVResourceInfo");

            type Reserved = unsafe extern "system" fn(*mut c_void);
            let reserved0: Reserved = vtable(gbv.0, 7);
            reserved0(gbv.0);
            let reserved1: Reserved = vtable(gbv.0, 8);
            reserved1(gbv.0);
        }
    }
}

#[repr(C)]
struct InfoQueueFilterDesc {
    num_categories: u32,
    category_list: *mut u32,
    num_severities: u32,
    severity_list: *mut u32,
    num_ids: u32,
    id_list: *mut u32,
}

#[repr(C)]
struct InfoQueueFilter {
    allow_list: InfoQueueFilterDesc,
    deny_list: InfoQueueFilterDesc,
}

fn empty_filter() -> InfoQueueFilter {
    InfoQueueFilter {
        allow_list: InfoQueueFilterDesc {
            num_categories: 0,
            category_list: ptr::null_mut(),
            num_severities: 0,
            severity_list: ptr::null_mut(),
            num_ids: 0,
            id_list: ptr::null_mut(),
        },
        deny_list: InfoQueueFilterDesc {
            num_categories: 0,
            category_list: ptr::null_mut(),
            num_severities: 0,
            severity_list: ptr::null_mut(),
            num_ids: 0,
            id_list: ptr::null_mut(),
        },
    }
}

unsafe extern "system" fn message_callback(
    _category: u32,
    _severity: u32,
    _id: u32,
    _description: *const i8,
    _context: *mut c_void,
) {
}

#[test]
fn d3d12_info_queue_and_info_queue1_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some((device, _queue, _allocator, _list, _resource)) = create_debug_fixture() else {
        skip("a debug-enabled D3D12 fixture is unavailable");
        return;
    };
    let (hr, info_queue) = device.query_interface(&IID_ID3D12INFOQUEUE);
    if hr < 0 {
        skip("ID3D12InfoQueue is unavailable");
        return;
    }

    unsafe {
        type SetMessageCountLimit = unsafe extern "system" fn(*mut c_void, u64) -> HResult;
        type VoidThis = unsafe extern "system" fn(*mut c_void);
        type HresultThis = unsafe extern "system" fn(*mut c_void) -> HResult;
        type U64This = unsafe extern "system" fn(*mut c_void) -> u64;
        type U32This = unsafe extern "system" fn(*mut c_void) -> u32;

        let set_limit: SetMessageCountLimit = vtable(info_queue.0, 3);
        let hr = set_limit(info_queue.0, 1024);
        accepted(hr, "ID3D12InfoQueue::SetMessageCountLimit");

        let clear_stored: VoidThis = vtable(info_queue.0, 4);
        clear_stored(info_queue.0);

        type AddMessage =
            unsafe extern "system" fn(*mut c_void, u32, u32, u32, *const i8) -> HResult;
        let add_message: AddMessage = vtable(info_queue.0, 28);
        let hr = add_message(
            info_queue.0,
            0,
            4,
            1,
            b"kikizake info-queue smoke\0".as_ptr().cast(),
        );
        accepted(hr, "ID3D12InfoQueue::AddMessage");

        type AddApplicationMessage =
            unsafe extern "system" fn(*mut c_void, u32, *const i8) -> HResult;
        let add_application: AddApplicationMessage = vtable(info_queue.0, 29);
        let hr = add_application(
            info_queue.0,
            4,
            b"kikizake application smoke\0".as_ptr().cast(),
        );
        accepted(hr, "ID3D12InfoQueue::AddApplicationMessage");

        type GetMessage =
            unsafe extern "system" fn(*mut c_void, u64, *mut c_void, *mut usize) -> HResult;
        let get_message: GetMessage = vtable(info_queue.0, 5);
        let mut message_len = 0usize;
        let _hr = get_message(info_queue.0, 0, ptr::null_mut(), &mut message_len);
        if message_len != 0 {
            let mut storage = vec![0u8; message_len];
            let hr = get_message(
                info_queue.0,
                0,
                storage.as_mut_ptr().cast(),
                &mut message_len,
            );
            accepted(hr, "ID3D12InfoQueue::GetMessage");
        }

        for slot in [6usize, 7, 8, 9, 10] {
            let count: U64This = vtable(info_queue.0, slot);
            let _count = count(info_queue.0);
        }
        let get_limit: U64This = vtable(info_queue.0, 11);
        let _limit = get_limit(info_queue.0);

        type FilterEntries =
            unsafe extern "system" fn(*mut c_void, *mut InfoQueueFilter) -> HResult;
        type GetFilter = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut usize) -> HResult;
        let mut filter = empty_filter();

        let add_storage: FilterEntries = vtable(info_queue.0, 12);
        let hr = add_storage(info_queue.0, &mut filter);
        accepted(hr, "ID3D12InfoQueue::AddStorageFilterEntries");
        let get_storage: GetFilter = vtable(info_queue.0, 13);
        let mut storage_len = 0usize;
        let _hr = get_storage(info_queue.0, ptr::null_mut(), &mut storage_len);
        if storage_len != 0 {
            let mut bytes = vec![0u8; storage_len];
            let hr = get_storage(info_queue.0, bytes.as_mut_ptr().cast(), &mut storage_len);
            accepted(hr, "ID3D12InfoQueue::GetStorageFilter");
        }
        let clear_storage: VoidThis = vtable(info_queue.0, 14);
        clear_storage(info_queue.0);

        let push_empty_storage: HresultThis = vtable(info_queue.0, 15);
        let _hr = push_empty_storage(info_queue.0);
        let pop_storage: VoidThis = vtable(info_queue.0, 18);
        pop_storage(info_queue.0);
        let push_copy_storage: HresultThis = vtable(info_queue.0, 16);
        let _hr = push_copy_storage(info_queue.0);
        pop_storage(info_queue.0);
        let push_storage: FilterEntries = vtable(info_queue.0, 17);
        let _hr = push_storage(info_queue.0, &mut filter);
        pop_storage(info_queue.0);
        let storage_stack: U32This = vtable(info_queue.0, 19);
        let _storage_stack_size = storage_stack(info_queue.0);

        let add_retrieval: FilterEntries = vtable(info_queue.0, 20);
        let hr = add_retrieval(info_queue.0, &mut filter);
        accepted(hr, "ID3D12InfoQueue::AddRetrievalFilterEntries");
        let get_retrieval: GetFilter = vtable(info_queue.0, 21);
        let mut retrieval_len = 0usize;
        let _hr = get_retrieval(info_queue.0, ptr::null_mut(), &mut retrieval_len);
        if retrieval_len != 0 {
            let mut bytes = vec![0u8; retrieval_len];
            let hr = get_retrieval(info_queue.0, bytes.as_mut_ptr().cast(), &mut retrieval_len);
            accepted(hr, "ID3D12InfoQueue::GetRetrievalFilter");
        }
        let clear_retrieval: VoidThis = vtable(info_queue.0, 22);
        clear_retrieval(info_queue.0);

        let push_empty_retrieval: HresultThis = vtable(info_queue.0, 23);
        let _hr = push_empty_retrieval(info_queue.0);
        let pop_retrieval: VoidThis = vtable(info_queue.0, 26);
        pop_retrieval(info_queue.0);
        let push_copy_retrieval: HresultThis = vtable(info_queue.0, 24);
        let _hr = push_copy_retrieval(info_queue.0);
        pop_retrieval(info_queue.0);
        let push_retrieval: FilterEntries = vtable(info_queue.0, 25);
        let _hr = push_retrieval(info_queue.0, &mut filter);
        pop_retrieval(info_queue.0);
        let retrieval_stack: U32This = vtable(info_queue.0, 27);
        let _retrieval_stack_size = retrieval_stack(info_queue.0);

        type SetBreak = unsafe extern "system" fn(*mut c_void, u32, i32) -> HResult;
        type GetBreak = unsafe extern "system" fn(*mut c_void, u32) -> i32;
        let set_break_category: SetBreak = vtable(info_queue.0, 30);
        let hr = set_break_category(info_queue.0, 0, 0);
        accepted(hr, "ID3D12InfoQueue::SetBreakOnCategory");
        let set_break_severity: SetBreak = vtable(info_queue.0, 31);
        let hr = set_break_severity(info_queue.0, 4, 0);
        accepted(hr, "ID3D12InfoQueue::SetBreakOnSeverity");
        let set_break_id: SetBreak = vtable(info_queue.0, 32);
        let hr = set_break_id(info_queue.0, 1, 0);
        accepted(hr, "ID3D12InfoQueue::SetBreakOnID");
        let get_break_category: GetBreak = vtable(info_queue.0, 33);
        let _ = get_break_category(info_queue.0, 0);
        let get_break_severity: GetBreak = vtable(info_queue.0, 34);
        let _ = get_break_severity(info_queue.0, 4);
        let get_break_id: GetBreak = vtable(info_queue.0, 35);
        let _ = get_break_id(info_queue.0, 1);

        type SetMute = unsafe extern "system" fn(*mut c_void, i32);
        type GetMute = unsafe extern "system" fn(*mut c_void) -> i32;
        let set_mute: SetMute = vtable(info_queue.0, 36);
        set_mute(info_queue.0, 0);
        let get_mute: GetMute = vtable(info_queue.0, 37);
        let _muted = get_mute(info_queue.0);
    }

    let (hr, info_queue1) = device.query_interface(&IID_ID3D12INFOQUEUE1);
    if hr >= 0 {
        unsafe {
            type RegisterMessageCallback = unsafe extern "system" fn(
                *mut c_void,
                unsafe extern "system" fn(u32, u32, u32, *const i8, *mut c_void),
                u32,
                *mut c_void,
                *mut u32,
            ) -> HResult;
            type UnregisterMessageCallback = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            let register_callback: RegisterMessageCallback = vtable(info_queue1.0, 38);
            let unregister_callback: UnregisterMessageCallback = vtable(info_queue1.0, 39);
            let mut cookie = 0u32;
            let hr = register_callback(
                info_queue1.0,
                message_callback,
                0,
                ptr::null_mut(),
                &mut cookie,
            );
            accepted(hr, "ID3D12InfoQueue1::RegisterMessageCallback");
            if hr >= 0 {
                let hr = unregister_callback(info_queue1.0, cookie);
                accepted(hr, "ID3D12InfoQueue1::UnregisterMessageCallback");
            }
        }
    }
}
