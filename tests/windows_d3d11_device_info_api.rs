//! Stable ID3D11Device information APIs exercised with a WARP device.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can skip
//! this integration test. Vtable slots and argument layouts follow d3d11.h.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn new() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn is_non_null(&self) -> bool {
        !self.0.is_null()
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

#[repr(C)]
struct FeatureDataThreading {
    driver_concurrent_creates: i32,
    driver_command_lists: i32,
}

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_FEATURE_THREADING: u32 = 0;
const D3D11_DEVICE_CONTEXT_IMMEDIATE: u32 = 0;
const DXGI_FORMAT_R8G8B8A8_UNORM: i32 = 28;
const TEST_PRIVATE_DATA_GUID: Guid = Guid {
    data1: 0x7a0f_8b1c,
    data2: 0x62a4,
    data3: 0x4d9f,
    data4: [0x91, 0x27, 0x36, 0x51, 0x8b, 0xc2, 0x44, 0xe0],
};
const TEST_PRIVATE_DATA_PAYLOAD: &[u8] = b"kikizake D3D11";

type D3d11CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> i32;
type CreateClassLinkage = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
type GetPrivateData =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32, *mut c_void) -> i32;
type SetPrivateData =
    unsafe extern "system" fn(*mut c_void, *const Guid, u32, *const c_void) -> i32;
type GetCreationFlags = unsafe extern "system" fn(*mut c_void) -> u32;
type GetDeviceRemovedReason = unsafe extern "system" fn(*mut c_void) -> i32;
type GetImmediateContext = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
type SetExceptionMode = unsafe extern "system" fn(*mut c_void, u32) -> i32;
type GetExceptionMode = unsafe extern "system" fn(*mut c_void) -> u32;
type CheckFormatSupport = unsafe extern "system" fn(*mut c_void, i32, *mut u32) -> i32;
type CheckMultisampleQualityLevels =
    unsafe extern "system" fn(*mut c_void, i32, u32, *mut u32) -> i32;
type CheckFeatureSupport = unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> i32;
type GetContextType = unsafe extern "system" fn(*mut c_void) -> u32;

#[test]
fn d3d11_warp_device_info_apis_follow_d3d11_abi() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::new();
    let mut created_feature_level = 0;
    // SAFETY: arguments use the D3D11CreateDevice ABI; a null adapter with
    // D3D_DRIVER_TYPE_WARP selects the software WARP device.
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            device.as_mut_ptr(),
            &mut created_feature_level,
            ptr::null_mut(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        device.is_non_null(),
        "D3D11CreateDevice succeeded with a null device"
    );
    assert_ne!(
        created_feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };

    // d3d11.h declares CreateClassLinkage(ID3D11ClassLinkage **) at slot 19.
    let create_class_linkage: CreateClassLinkage = unsafe { transmute(*device_vtable.add(19)) };
    let mut class_linkage = ComPtr::new();
    let hr = unsafe { create_class_linkage(device.as_ptr(), class_linkage.as_mut_ptr()) };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateClassLinkage failed: HRESULT {hr:#010x}"
    );
    assert!(
        class_linkage.is_non_null(),
        "CreateClassLinkage succeeded with a null ID3D11ClassLinkage"
    );

    // d3d11.h declares GetPrivateData at slot 34 and SetPrivateData at slot 35.
    // The GUID is test-only; retrieve into a buffer exactly sized to the payload,
    // avoiding a separate required-size query.
    let set_private_data: SetPrivateData = unsafe { transmute(*device_vtable.add(35)) };
    let hr = unsafe {
        set_private_data(
            device.as_ptr(),
            &TEST_PRIVATE_DATA_GUID,
            TEST_PRIVATE_DATA_PAYLOAD.len() as u32,
            TEST_PRIVATE_DATA_PAYLOAD.as_ptr().cast(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::SetPrivateData failed: HRESULT {hr:#010x}"
    );

    let get_private_data: GetPrivateData = unsafe { transmute(*device_vtable.add(34)) };
    let mut returned_size = TEST_PRIVATE_DATA_PAYLOAD.len() as u32;
    let mut returned_payload = vec![0u8; TEST_PRIVATE_DATA_PAYLOAD.len()];
    let hr = unsafe {
        get_private_data(
            device.as_ptr(),
            &TEST_PRIVATE_DATA_GUID,
            &mut returned_size,
            returned_payload.as_mut_ptr().cast(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::GetPrivateData failed: HRESULT {hr:#010x}"
    );
    assert_eq!(
        returned_size as usize,
        TEST_PRIVATE_DATA_PAYLOAD.len(),
        "GetPrivateData returned an unexpected payload size"
    );
    assert_eq!(
        returned_payload.as_slice(),
        TEST_PRIVATE_DATA_PAYLOAD,
        "GetPrivateData payload differs from SetPrivateData input"
    );

    // d3d11.h declares SetExceptionMode(UINT) -> HRESULT at slot 41 and
    // GetExceptionMode() -> UINT at slot 42.
    let set_exception_mode: SetExceptionMode = unsafe { transmute(*device_vtable.add(41)) };
    let hr = unsafe { set_exception_mode(device.as_ptr(), 0) };
    assert!(
        hr >= 0,
        "ID3D11Device::SetExceptionMode(0) failed: HRESULT {hr:#010x}"
    );
    let get_exception_mode: GetExceptionMode = unsafe { transmute(*device_vtable.add(42)) };
    let exception_mode = unsafe { get_exception_mode(device.as_ptr()) };
    assert_eq!(
        exception_mode, 0,
        "ID3D11Device::GetExceptionMode disagrees with SetExceptionMode(0)"
    );

    // d3d11.h declares CheckFormatSupport and CheckMultisampleQualityLevels
    // at slots 29 and 30, respectively.
    let check_format_support: CheckFormatSupport = unsafe { transmute(*device_vtable.add(29)) };
    let mut format_support = 0;
    let hr = unsafe {
        check_format_support(
            device.as_ptr(),
            DXGI_FORMAT_R8G8B8A8_UNORM,
            &mut format_support,
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CheckFormatSupport(R8G8B8A8_UNORM) failed: HRESULT {hr:#010x}"
    );
    assert_ne!(
        format_support, 0,
        "CheckFormatSupport returned no support flags for R8G8B8A8_UNORM"
    );

    let check_multisample_quality_levels: CheckMultisampleQualityLevels =
        unsafe { transmute(*device_vtable.add(30)) };
    let mut single_sample_quality_levels = 0;
    let hr = unsafe {
        check_multisample_quality_levels(
            device.as_ptr(),
            DXGI_FORMAT_R8G8B8A8_UNORM,
            1,
            &mut single_sample_quality_levels,
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CheckMultisampleQualityLevels(R8G8B8A8_UNORM, 1) failed: HRESULT {hr:#010x}"
    );
    assert!(
        single_sample_quality_levels >= 1,
        "single-sample R8G8B8A8_UNORM has no quality levels"
    );

    // ID3D11Device::GetCreationFlags is slot 38 in d3d11.h. The device was
    // created with zero flags.
    let get_creation_flags: GetCreationFlags = unsafe { transmute(*device_vtable.add(38)) };
    let creation_flags = unsafe { get_creation_flags(device.as_ptr()) };
    assert_eq!(
        creation_flags, 0,
        "ID3D11Device::GetCreationFlags disagrees with D3D11CreateDevice flags"
    );

    // ID3D11Device::GetDeviceRemovedReason is slot 39. A live device reports
    // a successful HRESULT.
    let get_device_removed_reason: GetDeviceRemovedReason =
        unsafe { transmute(*device_vtable.add(39)) };
    let removed_reason = unsafe { get_device_removed_reason(device.as_ptr()) };
    assert!(
        removed_reason >= 0,
        "live WARP device reports removal: HRESULT {removed_reason:#010x}"
    );

    // D3D11_FEATURE_DATA_THREADING is two Windows BOOL (32-bit) fields;
    // ID3D11Device::CheckFeatureSupport is slot 33.
    let check_feature_support: CheckFeatureSupport = unsafe { transmute(*device_vtable.add(33)) };
    let mut threading = FeatureDataThreading {
        driver_concurrent_creates: -1,
        driver_command_lists: -1,
    };
    let hr = unsafe {
        check_feature_support(
            device.as_ptr(),
            D3D11_FEATURE_THREADING,
            (&raw mut threading).cast(),
            std::mem::size_of::<FeatureDataThreading>() as u32,
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CheckFeatureSupport(THREADING) failed: HRESULT {hr:#010x}"
    );
    assert!(
        matches!(threading.driver_concurrent_creates, 0 | 1),
        "D3D11_FEATURE_DATA_THREADING::DriverConcurrentCreates is not a BOOL: {}",
        threading.driver_concurrent_creates
    );
    assert!(
        matches!(threading.driver_command_lists, 0 | 1),
        "D3D11_FEATURE_DATA_THREADING::DriverCommandLists is not a BOOL: {}",
        threading.driver_command_lists
    );

    // ID3D11Device::GetImmediateContext is slot 40 and returns an AddRef'd
    // context. Release it through ComPtr and verify its documented type.
    let get_immediate_context: GetImmediateContext = unsafe { transmute(*device_vtable.add(40)) };
    let mut immediate_context = ComPtr::new();
    unsafe { get_immediate_context(device.as_ptr(), immediate_context.as_mut_ptr()) };
    assert!(
        immediate_context.is_non_null(),
        "ID3D11Device::GetImmediateContext returned null"
    );
    let context_vtable = unsafe { *(immediate_context.as_ptr() as *mut *const *const c_void) };
    // ID3D11DeviceContext::GetType follows Flush at slot 112.
    let get_context_type: GetContextType = unsafe { transmute(*context_vtable.add(112)) };
    let context_type = unsafe { get_context_type(immediate_context.as_ptr()) };
    assert_eq!(
        context_type, D3D11_DEVICE_CONTEXT_IMMEDIATE,
        "ID3D11Device::GetImmediateContext returned a non-immediate context"
    );
}
