//! Native smoke coverage for Direct3D 9Ex adapter enumeration and device creation.

#![cfg(windows)]

mod native {
    pub mod d3d9_fixture;
}

use native::d3d9_fixture::{
    Caps9, D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, D3DERR_INVALIDCALL, D3DERR_NOTFOUND,
    D3DFMT_X8R8G8B8, DisplayModeEx, DisplayModeFilter, Guid, HResult, Luid, classic_fixture,
    ex_fixture, vtable_method,
};

use std::ffi::c_void;
use std::mem::{offset_of, size_of};

type GetDeviceCaps = unsafe extern "system" fn(*mut c_void, u32, u32, *mut Caps9) -> HResult;
type RegisterSoftwareDevice = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
type GetAdapterModeCountEx =
    unsafe extern "system" fn(*mut c_void, u32, *const DisplayModeFilter) -> u32;
type EnumAdapterModesEx = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *const DisplayModeFilter,
    u32,
    *mut DisplayModeEx,
) -> HResult;
type GetAdapterDisplayModeEx =
    unsafe extern "system" fn(*mut c_void, u32, *mut DisplayModeEx, *mut u32) -> HResult;
type GetAdapterLuid = unsafe extern "system" fn(*mut c_void, u32, *mut Luid) -> HResult;

/// A pluggable software-device initializer that deliberately declines to
/// create a device. Direct3D probes it while RegisterSoftwareDevice runs.
unsafe extern "system" fn unavailable_software_device() -> HResult {
    0x8000_4005_u32 as HResult // E_FAIL
}

fn assert_ex_layouts() {
    assert_eq!(size_of::<Caps9>(), 304);
    assert_eq!(size_of::<DisplayModeEx>(), 24);
    assert_eq!(offset_of!(DisplayModeEx, scan_line_ordering), 20);
    assert_eq!(size_of::<DisplayModeFilter>(), 12);
    assert_eq!(offset_of!(DisplayModeFilter, scan_line_ordering), 8);
    assert_eq!(size_of::<Luid>(), 8);
    assert_eq!(size_of::<Guid>(), 16);
}

#[test]
fn direct3d9ex_adapter_modes_luid_and_device_creation() {
    assert_ex_layouts();
    let fixture = match ex_fixture() {
        Ok(fixture) => fixture,
        Err(reason) => {
            eprintln!("skipped: Direct3D 9Ex device fixture is unavailable: {reason:?}");
            return;
        }
    };
    let d3d9ex = fixture.d3d9ex.as_ptr();

    const SCANLINE_ORDERING_UNKNOWN: u32 = 0;
    let filter = DisplayModeFilter {
        size: size_of::<DisplayModeFilter>() as u32,
        format: D3DFMT_X8R8G8B8,
        scan_line_ordering: SCANLINE_ORDERING_UNKNOWN,
    };

    // IDirect3D9Ex::GetAdapterModeCountEx is slot 17.
    // SAFETY: d3d9ex is live and filter has the verified d3d9types.h layout.
    let mode_count_ex: GetAdapterModeCountEx = unsafe { vtable_method(d3d9ex, 17) };
    // SAFETY: adapter zero exists because the fixture created its device there.
    let count = unsafe { mode_count_ex(d3d9ex, D3DADAPTER_DEFAULT, &filter) };
    assert!(
        count > 0,
        "GetAdapterModeCountEx returned no X8R8G8B8 modes"
    );

    // IDirect3D9Ex::EnumAdapterModesEx is slot 18.
    // SAFETY: d3d9ex is live and mode has the verified output layout.
    let enum_modes_ex: EnumAdapterModesEx = unsafe { vtable_method(d3d9ex, 18) };
    let mut enumerated = DisplayModeEx {
        size: size_of::<DisplayModeEx>() as u32,
        ..DisplayModeEx::default()
    };
    // SAFETY: index zero is valid because GetAdapterModeCountEx returned nonzero.
    let hr = unsafe { enum_modes_ex(d3d9ex, D3DADAPTER_DEFAULT, &filter, 0, &mut enumerated) };
    assert_eq!(hr, 0, "EnumAdapterModesEx(0) failed: {hr:#010x}");
    assert!(enumerated.width > 0 && enumerated.height > 0);
    assert_eq!(enumerated.format, D3DFMT_X8R8G8B8);

    // IDirect3D9Ex::GetAdapterDisplayModeEx is slot 19.
    // SAFETY: both outputs are writable and mode.size is initialized as required.
    let get_display_mode_ex: GetAdapterDisplayModeEx = unsafe { vtable_method(d3d9ex, 19) };
    let mut current = DisplayModeEx {
        size: size_of::<DisplayModeEx>() as u32,
        ..DisplayModeEx::default()
    };
    let mut rotation = u32::MAX;
    // SAFETY: adapter zero is valid and rotation is a D3DDISPLAYROTATION output.
    let hr =
        unsafe { get_display_mode_ex(d3d9ex, D3DADAPTER_DEFAULT, &mut current, &mut rotation) };
    assert_eq!(hr, 0, "GetAdapterDisplayModeEx failed: {hr:#010x}");
    assert!(current.width > 0 && current.height > 0);
    assert_ne!(rotation, u32::MAX, "display rotation was not written");

    // IDirect3D9Ex::GetAdapterLUID is slot 21.
    // SAFETY: d3d9ex is live and luid is a writable LUID output.
    let get_adapter_luid: GetAdapterLuid = unsafe { vtable_method(d3d9ex, 21) };
    let mut luid = Luid::default();
    // SAFETY: adapter zero is valid for this interface.
    let hr = unsafe { get_adapter_luid(d3d9ex, D3DADAPTER_DEFAULT, &mut luid) };
    assert_eq!(hr, 0, "GetAdapterLUID failed: {hr:#010x}");
    assert_ne!(
        (luid.low_part, luid.high_part),
        (0, 0),
        "GetAdapterLUID returned the zero LUID"
    );

    assert!(
        !fixture.device.is_null(),
        "CreateDeviceEx returned a null device through the fixture"
    );
}

#[test]
fn direct3d9_device_caps_and_failed_software_device_registration() {
    assert_ex_layouts();
    let fixture = match classic_fixture() {
        Ok(fixture) => fixture,
        Err(reason) => {
            eprintln!("skipped: classic Direct3D 9 fixture is unavailable: {reason:?}");
            return;
        }
    };
    let d3d9 = fixture.d3d9.as_ptr();

    // IDirect3D9::GetDeviceCaps is slot 14.
    // SAFETY: d3d9 is live and caps is a full 304-byte D3DCAPS9 allocation.
    let get_device_caps: GetDeviceCaps = unsafe { vtable_method(d3d9, 14) };
    let mut caps = Caps9::default();
    // SAFETY: adapter zero and HAL describe the device family used by the fixture.
    let hr = unsafe { get_device_caps(d3d9, D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, &mut caps) };
    assert_eq!(hr, 0, "IDirect3D9::GetDeviceCaps failed: {hr:#010x}");
    assert_eq!(
        caps.words[0], D3DDEVTYPE_HAL,
        "D3DCAPS9.DeviceType did not round-trip the requested HAL type"
    );

    // IDirect3D9::RegisterSoftwareDevice is slot 3. There is no public SDK for
    // authoring the DDI implementation, so this uses a valid executable probe
    // callback that declines initialization. Windows must report a normal
    // HRESULT failure rather than registering a nonfunctional device.
    // SAFETY: d3d9 is live and this is RegisterSoftwareDevice's vtable slot.
    let register_software_device: RegisterSoftwareDevice = unsafe { vtable_method(d3d9, 3) };
    let initialize = unavailable_software_device as *mut c_void;
    // SAFETY: initialize is executable test code. On x64 Windows Direct3D calls
    // it during registration and handles its E_FAIL result; the callback uses
    // no inputs, so this probe does not depend on the undocumented DDI data.
    let hr = unsafe { register_software_device(d3d9, initialize) };
    assert!(
        hr < 0,
        "RegisterSoftwareDevice unexpectedly accepted an initializer returning E_FAIL: {hr:#010x}"
    );
    assert_ne!(
        hr, D3DERR_INVALIDCALL,
        "a valid executable initialization callback was rejected as an invalid call"
    );
    assert_eq!(
        hr, D3DERR_NOTFOUND,
        "failing software-device initialization returned {hr:#010x}, expected D3DERR_NOTFOUND on this Windows runtime"
    );
}
