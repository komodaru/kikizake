//! Native Direct3D 11 SDK-layer debug, info-queue and multithread API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{
    Com, blob_pointer, blob_size, compile, create_device, create_device_flags, vtable,
};
use winapi::ctypes::c_void;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;
use winapi::um::d3d11sdklayers::*;

const IID_ID3D11_MULTITHREAD: GUID = GUID {
    Data1: 0x9b7e4e00,
    Data2: 0x342c,
    Data3: 0x4106,
    Data4: [0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0],
};

fn empty_filter() -> D3D11_INFO_QUEUE_FILTER {
    unsafe { zeroed() }
}

#[test]
fn d3d11_info_queue_message_filter_and_break_surface() {
    let Some((device, _context)) = create_device_flags(D3D11_CREATE_DEVICE_DEBUG) else {
        native::d3d11_util::skip("the Direct3D debug layer is unavailable");
        return;
    };
    let Some(queue) = (unsafe { device.query::<ID3D11InfoQueue>() }) else {
        native::d3d11_util::skip("ID3D11InfoQueue is unavailable");
        return;
    };
    unsafe {
        assert_eq!((*queue.0).SetMessageCountLimit(32), S_OK);
        assert_eq!((*queue.0).GetMessageCountLimit(), 32);
        assert_eq!(
            (*queue.0).AddApplicationMessage(
                D3D11_MESSAGE_SEVERITY_MESSAGE,
                c"kikizake application message".as_ptr(),
            ),
            S_OK
        );
        assert_eq!(
            (*queue.0).AddMessage(
                D3D11_MESSAGE_CATEGORY_APPLICATION_DEFINED,
                D3D11_MESSAGE_SEVERITY_INFO,
                D3D11_MESSAGE_ID_UNKNOWN,
                c"kikizake explicit message".as_ptr(),
            ),
            S_OK
        );
        assert!((*queue.0).GetNumStoredMessages() >= 2);
        let _allowed = (*queue.0).GetNumMessagesAllowedByStorageFilter();
        let _denied = (*queue.0).GetNumMessagesDeniedByStorageFilter();
        let _retrieval_allowed = (*queue.0).GetNumStoredMessagesAllowedByRetrievalFilter();
        let _discarded = (*queue.0).GetNumMessagesDiscardedByMessageCountLimit();

        let mut byte_length = 0usize;
        let first = (*queue.0).GetMessage(0, ptr::null_mut(), &mut byte_length);
        assert!(first < 0 && byte_length != 0);
        let mut bytes = vec![0u8; byte_length];
        assert_eq!(
            (*queue.0).GetMessage(0, bytes.as_mut_ptr().cast(), &mut byte_length),
            S_OK
        );

        let categories = [D3D11_MESSAGE_CATEGORY_APPLICATION_DEFINED];
        let mut filter = empty_filter();
        filter.DenyList.NumCategories = 1;
        filter.DenyList.pCategoryList = categories.as_ptr();
        assert_eq!((*queue.0).AddStorageFilterEntries(&filter), S_OK);
        let mut filter_len = 0usize;
        let storage_hr = (*queue.0).GetStorageFilter(ptr::null_mut(), &mut filter_len);
        assert!(storage_hr < 0 && filter_len != 0);
        let mut filter_bytes = vec![0u8; filter_len];
        assert_eq!(
            (*queue.0).GetStorageFilter(filter_bytes.as_mut_ptr().cast(), &mut filter_len),
            S_OK
        );
        assert_eq!((*queue.0).PushEmptyStorageFilter(), S_OK);
        assert_eq!((*queue.0).PushCopyOfStorageFilter(), S_OK);
        assert_eq!((*queue.0).PushStorageFilter(&filter), S_OK);
        assert!((*queue.0).GetStorageFilterStackSize() >= 4);
        (*queue.0).PopStorageFilter();
        (*queue.0).PopStorageFilter();
        (*queue.0).PopStorageFilter();
        (*queue.0).ClearStorageFilter();

        assert_eq!((*queue.0).AddRetrievalFilterEntries(&filter), S_OK);
        let mut filter_len = 0usize;
        let retrieval_hr = (*queue.0).GetRetrievalFilter(ptr::null_mut(), &mut filter_len);
        assert!(retrieval_hr < 0 && filter_len != 0);
        let mut filter_bytes = vec![0u8; filter_len];
        assert_eq!(
            (*queue.0).GetRetrievalFilter(filter_bytes.as_mut_ptr().cast(), &mut filter_len),
            S_OK
        );
        assert_eq!((*queue.0).PushEmptyRetrievalFilter(), S_OK);
        assert_eq!((*queue.0).PushCopyOfRetrievalFilter(), S_OK);
        assert_eq!((*queue.0).PushRetrievalFilter(&filter), S_OK);
        assert!((*queue.0).GetRetrievalFilterStackSize() >= 4);
        (*queue.0).PopRetrievalFilter();
        (*queue.0).PopRetrievalFilter();
        (*queue.0).PopRetrievalFilter();
        (*queue.0).ClearRetrievalFilter();

        assert_eq!(
            (*queue.0).SetBreakOnCategory(D3D11_MESSAGE_CATEGORY_APPLICATION_DEFINED, 1),
            S_OK
        );
        assert_eq!(
            (*queue.0).GetBreakOnCategory(D3D11_MESSAGE_CATEGORY_APPLICATION_DEFINED),
            1
        );
        assert_eq!(
            (*queue.0).SetBreakOnCategory(D3D11_MESSAGE_CATEGORY_APPLICATION_DEFINED, 0),
            S_OK
        );
        assert_eq!(
            (*queue.0).SetBreakOnSeverity(D3D11_MESSAGE_SEVERITY_INFO, 1),
            S_OK
        );
        assert_eq!(
            (*queue.0).GetBreakOnSeverity(D3D11_MESSAGE_SEVERITY_INFO),
            1
        );
        assert_eq!(
            (*queue.0).SetBreakOnSeverity(D3D11_MESSAGE_SEVERITY_INFO, 0),
            S_OK
        );
        assert_eq!((*queue.0).SetBreakOnID(D3D11_MESSAGE_ID_UNKNOWN, 1), S_OK);
        assert_eq!((*queue.0).GetBreakOnID(D3D11_MESSAGE_ID_UNKNOWN), 1);
        assert_eq!((*queue.0).SetBreakOnID(D3D11_MESSAGE_ID_UNKNOWN, 0), S_OK);

        (*queue.0).SetMuteDebugOutput(1);
        assert_eq!((*queue.0).GetMuteDebugOutput(), 1);
        (*queue.0).SetMuteDebugOutput(0);
        (*queue.0).ClearStoredMessages();
        assert_eq!((*queue.0).GetNumStoredMessages(), 0);
        assert_eq!(
            (*queue.0).SetMessageCountLimit(D3D11_INFO_QUEUE_DEFAULT_MESSAGE_COUNT_LIMIT),
            S_OK
        );
    }
}

#[test]
fn d3d11_multithread_interface_on_standard_device() {
    let Some((device, _context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    let Some(multithread) = (unsafe { device.query_guid(&IID_ID3D11_MULTITHREAD) }) else {
        native::d3d11_util::skip("ID3D11Multithread is unavailable");
        return;
    };
    unsafe {
        type Enter = unsafe extern "system" fn(*mut c_void);
        type SetProtected = unsafe extern "system" fn(*mut c_void, i32) -> i32;
        type GetProtected = unsafe extern "system" fn(*mut c_void) -> i32;
        let enter: Enter = vtable(multithread.0, 3);
        let leave: Enter = vtable(multithread.0, 4);
        let set_protected: SetProtected = vtable(multithread.0, 5);
        let get_protected: GetProtected = vtable(multithread.0, 6);
        let original = get_protected(multithread.0);
        let _previous = set_protected(multithread.0, original);
        enter(multithread.0);
        leave(multithread.0);
    }
}

#[test]
fn d3d11_debug_tracking_switch_and_multithread_interfaces() {
    let Some((device, context)) =
        create_device_flags(D3D11_CREATE_DEVICE_DEBUG | D3D11_CREATE_DEVICE_DEBUGGABLE)
    else {
        native::d3d11_util::skip("the Direct3D debug layer is unavailable");
        return;
    };
    unsafe {
        if let Some(debug) = device.query::<ID3D11Debug>() {
            let original_mask = (*debug.0).GetFeatureMask();
            assert_eq!((*debug.0).SetFeatureMask(original_mask), S_OK);
            let delay = (*debug.0).GetPresentPerRenderOpDelay();
            assert_eq!((*debug.0).SetPresentPerRenderOpDelay(delay), S_OK);
            let mut chain = ptr::null_mut();
            let _chain_hr = (*debug.0).GetSwapChain(&mut chain);
            if !chain.is_null() {
                (*(chain as *mut winapi::um::unknwnbase::IUnknown)).Release();
            }
            let _set_chain_hr = (*debug.0).SetSwapChain(ptr::null_mut());
            let _validate_hr = (*debug.0).ValidateContext(context.0);
            let _dispatch_hr = (*debug.0).ValidateContextForDispatch(context.0);
            let _live_hr =
                (*debug.0).ReportLiveDeviceObjects(D3D11_RLDO_SUMMARY | D3D11_RLDO_IGNORE_INTERNAL);
        }

        if let Some(switch) = device.query::<ID3D11SwitchToRef>() {
            let original = (*switch.0).GetUseRef();
            let _previous = (*switch.0).SetUseRef(original);
        }

        if let Some(tracking) = device.query::<ID3D11RefTrackingOptions>() {
            let _hr = (*tracking.0).SetTrackingOptions(0);
        }
        if let Some(default_tracking) = device.query::<ID3D11RefDefaultTrackingOptions>() {
            let _hr = (*default_tracking.0).SetTrackingOptions(
                D3D11_SHADER_TRACKING_RESOURCE_TYPE_ALL,
                D3D11_SHADER_TRACKING_OPTION_IGNORE,
            );
        }
        if let Some(tracing) = device.query::<ID3D11TracingDevice>() {
            let _hr = (*tracing.0).SetShaderTrackingOptionsByType(
                D3D11_SHADER_TRACKING_RESOURCE_TYPE_ALL_DEVICEMEMORY,
                D3D11_SHADER_TRACKING_OPTION_IGNORE,
            );
            if let Some(blob) = compile(
                "float4 main() : SV_TARGET { return float4(1, 1, 1, 1); }\n",
                b"main\0",
                b"ps_4_0\0",
            ) {
                let mut shader = Com::<ID3D11PixelShader>::null();
                if (*device.0).CreatePixelShader(
                    blob_pointer(blob.0),
                    blob_size(blob.0),
                    ptr::null_mut(),
                    shader.as_mut_ptr(),
                ) == S_OK
                {
                    let _hr = (*tracing.0).SetShaderTrackingOptions(
                        shader.cast::<winapi::um::unknwnbase::IUnknown>() as *const _,
                        D3D11_SHADER_TRACKING_OPTION_IGNORE,
                    );
                }
            }
        }

        if let Some(multithread) = device.query_guid(&IID_ID3D11_MULTITHREAD) {
            type Enter = unsafe extern "system" fn(*mut c_void);
            type SetProtected = unsafe extern "system" fn(*mut c_void, i32) -> i32;
            type GetProtected = unsafe extern "system" fn(*mut c_void) -> i32;
            let enter: Enter = vtable(multithread.0, 3);
            let leave: Enter = vtable(multithread.0, 4);
            let set_protected: SetProtected = vtable(multithread.0, 5);
            let get_protected: GetProtected = vtable(multithread.0, 6);
            let original = get_protected(multithread.0);
            let _previous = set_protected(multithread.0, original);
            enter(multithread.0);
            leave(multithread.0);
        }
    }
}
