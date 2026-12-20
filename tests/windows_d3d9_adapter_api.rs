#![cfg(windows)]

//! Native smoke test for the stable classic IDirect3D9 adapter APIs.

use std::ffi::c_void;
use std::mem::transmute_copy;

type HResult = i32;
type Direct3DCreate9 = unsafe extern "system" fn(u32) -> *mut c_void;
type GetAdapterCount = unsafe extern "system" fn(*mut c_void) -> u32;
type GetAdapterIdentifier =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut AdapterIdentifier9) -> HResult;
type GetAdapterDisplayMode =
    unsafe extern "system" fn(*mut c_void, u32, *mut DisplayMode) -> HResult;
type GetAdapterModeCount = unsafe extern "system" fn(*mut c_void, u32, u32) -> u32;
type EnumAdapterModes =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, *mut DisplayMode) -> HResult;
type GetAdapterMonitor = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
type CheckDeviceType = unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32, i32) -> HResult;
type CheckDeviceFormatConversion =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32) -> HResult;
type CheckDeviceMultiSampleType =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, i32, u32, *mut u32) -> HResult;
type CheckDepthStencilMatch =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, u32, u32) -> HResult;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DisplayMode {
    width: u32,
    height: u32,
    refresh_rate: u32,
    format: u32,
}

const MAX_DEVICE_IDENTIFIER_STRING: usize = 512;
const DEVICE_NAME_LENGTH: usize = 32;

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct AdapterIdentifier9 {
    driver: [u8; MAX_DEVICE_IDENTIFIER_STRING],
    description: [u8; MAX_DEVICE_IDENTIFIER_STRING],
    device_name: [u8; DEVICE_NAME_LENGTH],
    driver_version: i64,
    vendor_id: u32,
    device_id: u32,
    subsystem_id: u32,
    revision: u32,
    device_identifier: Guid,
    whql_level: u32,
}

const D3D_SDK_VERSION: u32 = 32;
const D3DDEVTYPE_HAL: u32 = 1;
const D3DFMT_D16: u32 = 80;
const D3DERR_NOTAVAILABLE: HResult = 0x8876_086a_u32 as HResult;
const D3DMULTISAMPLE_NONE: u32 = 0;
const TRUE: i32 = 1;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Runtime {
    module: *mut c_void,
    create9: Option<Direct3DCreate9>,
}

impl Runtime {
    fn load() -> Result<Self, &'static str> {
        let name = [b'd' as u16, b'3' as u16, b'd' as u16, b'9' as u16, 0];
        // SAFETY: name is a valid NUL-terminated UTF-16 library name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            return Err("d3d9.dll is unavailable");
        }

        // SAFETY: module is live and the symbol name is static and NUL-terminated.
        let create9 = unsafe { symbol(module, b"Direct3DCreate9\0") };
        Ok(Self { module, create9 })
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if !self.module.is_null() {
            // SAFETY: This handle was returned by LoadLibraryW and is released once.
            unsafe {
                FreeLibrary(self.module);
            }
        }
    }
}

unsafe fn symbol<T: Copy>(module: *mut c_void, name: &'static [u8]) -> Option<T> {
    // SAFETY: Caller supplies a live module and a NUL-terminated symbol name.
    let address = unsafe { GetProcAddress(module, name.as_ptr()) };
    if address.is_null() {
        None
    } else {
        // SAFETY: T is selected to match the documented export signature.
        Some(unsafe { transmute_copy::<*mut c_void, T>(&address) })
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: This is a successful COM interface reference; IUnknown::Release is slot 2.
            unsafe {
                let table = *(self.0 as *mut *const *const c_void);
                let address = *table.add(2);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&address);
                release(self.0);
            }
        }
    }
}

unsafe fn vtable_method<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: object is a live IDirect3D9 pointer and slot is a documented method slot.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: Caller selects the documented slot and matching function type.
    let address = unsafe { *table.add(slot) };
    // SAFETY: The selected vtable entry has the requested ABI and signature.
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}

fn runtime_or_skip() -> Option<Runtime> {
    match Runtime::load() {
        Ok(runtime) => Some(runtime),
        Err(reason) => {
            eprintln!("skipping classic D3D9 adapter API test: {reason}");
            None
        }
    }
}

#[test]
fn idirect3d9_adapter_display_modes_are_consistent() {
    let Some(runtime) = runtime_or_skip() else {
        return;
    };
    let Some(create9) = runtime.create9 else {
        eprintln!("skipping classic D3D9 adapter API test: Direct3DCreate9 is unavailable");
        return;
    };

    // SAFETY: D3D_SDK_VERSION is the documented SDK version for Direct3DCreate9.
    let interface = ComPtr(unsafe { create9(D3D_SDK_VERSION) });
    assert!(
        !interface.as_ptr().is_null(),
        "Direct3DCreate9 was exported but failed to create IDirect3D9"
    );

    // IDirect3D9 methods follow IUnknown's three slots in d3d9.h.
    let get_adapter_count: GetAdapterCount = unsafe { vtable_method(interface.as_ptr(), 4) };
    // IDirect3D9::GetAdapterIdentifier is slot 5 in d3d9.h.
    let get_adapter_identifier: GetAdapterIdentifier =
        unsafe { vtable_method(interface.as_ptr(), 5) };
    let get_display_mode: GetAdapterDisplayMode = unsafe { vtable_method(interface.as_ptr(), 8) };
    let get_mode_count: GetAdapterModeCount = unsafe { vtable_method(interface.as_ptr(), 6) };
    let enum_modes: EnumAdapterModes = unsafe { vtable_method(interface.as_ptr(), 7) };
    // IDirect3D9::GetAdapterMonitor follows GetDeviceCaps at slot 15 in d3d9.h.
    let get_adapter_monitor: GetAdapterMonitor = unsafe { vtable_method(interface.as_ptr(), 15) };
    // IDirect3D9::CheckDeviceType is slot 9 in d3d9.h.
    let check_device_type: CheckDeviceType = unsafe { vtable_method(interface.as_ptr(), 9) };
    // IDirect3D9::CheckDeviceFormatConversion is slot 13 in d3d9.h.
    let check_format_conversion: CheckDeviceFormatConversion =
        unsafe { vtable_method(interface.as_ptr(), 13) };
    // IDirect3D9::CheckDeviceMultiSampleType is slot 11 in d3d9.h.
    let check_multisample_type: CheckDeviceMultiSampleType =
        unsafe { vtable_method(interface.as_ptr(), 11) };
    // IDirect3D9::CheckDepthStencilMatch is slot 12 in d3d9.h.
    let check_depth_stencil_match: CheckDepthStencilMatch =
        unsafe { vtable_method(interface.as_ptr(), 12) };

    // SAFETY: interface is a live IDirect3D9 pointer; GetAdapterCount takes no other arguments.
    let adapter_count = unsafe { get_adapter_count(interface.as_ptr()) };
    if adapter_count == 0 {
        eprintln!("skipping classic D3D9 adapter API test: no adapters are available");
        return;
    }

    for adapter in 0..adapter_count {
        let mut identifier = AdapterIdentifier9 {
            driver: [0xff; MAX_DEVICE_IDENTIFIER_STRING],
            description: [0xff; MAX_DEVICE_IDENTIFIER_STRING],
            device_name: [0xff; DEVICE_NAME_LENGTH],
            driver_version: 0,
            vendor_id: 0,
            device_id: 0,
            subsystem_id: 0,
            revision: 0,
            device_identifier: Guid {
                data1: 0,
                data2: 0,
                data3: 0,
                data4: [0; 8],
            },
            whql_level: 0,
        };
        // SAFETY: adapter is in [0, GetAdapterCount()) and identifier is writable.
        let hr = unsafe { get_adapter_identifier(interface.as_ptr(), adapter, 0, &mut identifier) };
        assert!(hr >= 0, "GetAdapterIdentifier({adapter}) failed: {hr:#x}");
        assert!(
            identifier.driver.contains(&0),
            "adapter {adapter} Driver string is not NUL-terminated"
        );
        assert!(
            identifier.description.contains(&0),
            "adapter {adapter} Description string is not NUL-terminated"
        );
        assert!(
            identifier.device_name.contains(&0),
            "adapter {adapter} DeviceName string is not NUL-terminated"
        );

        // HMONITOR is returned directly; headless adapters may legitimately return null.
        // SAFETY: adapter is in [0, GetAdapterCount()).
        let monitor = unsafe { get_adapter_monitor(interface.as_ptr(), adapter) };
        let monitor_present = !monitor.is_null();
        eprintln!("adapter {adapter} GetAdapterMonitor handle present: {monitor_present}");

        let mut display_mode = DisplayMode {
            width: 0,
            height: 0,
            format: 0,
            refresh_rate: 0,
        };
        // SAFETY: adapter is in [0, GetAdapterCount()) and display_mode is writable.
        let hr = unsafe { get_display_mode(interface.as_ptr(), adapter, &mut display_mode) };
        assert!(hr >= 0, "GetAdapterDisplayMode({adapter}) failed: {hr:#x}");
        assert!(
            display_mode.width > 0 && display_mode.height > 0,
            "adapter {adapter} returned invalid display dimensions: {}x{}",
            display_mode.width,
            display_mode.height
        );
        assert_ne!(
            display_mode.format, 0,
            "adapter {adapter} returned D3DFMT_UNKNOWN as its display format"
        );

        let mut quality_levels = 0;
        // SAFETY: adapter and format come from this IDirect3D9 instance; the output is writable.
        let multisample_hr = unsafe {
            check_multisample_type(
                interface.as_ptr(),
                adapter,
                D3DDEVTYPE_HAL,
                display_mode.format,
                TRUE,
                D3DMULTISAMPLE_NONE,
                &mut quality_levels,
            )
        };
        eprintln!("adapter {adapter} windowed HAL D3DMULTISAMPLE_NONE: {multisample_hr:#x}");
        assert!(
            multisample_hr == 0 || multisample_hr == D3DERR_NOTAVAILABLE,
            "CheckDeviceMultiSampleType({adapter}) returned undocumented HRESULT {multisample_hr:#x}"
        );
        if multisample_hr == 0 {
            assert!(
                quality_levels > 0,
                "CheckDeviceMultiSampleType({adapter}) succeeded with no quality levels"
            );
        }

        // SAFETY: adapter is valid, the current mode format is used for adapter/render target,
        // and D3DFMT_D16 is the SDK-defined 16-bit depth-stencil format.
        let depth_stencil_hr = unsafe {
            check_depth_stencil_match(
                interface.as_ptr(),
                adapter,
                D3DDEVTYPE_HAL,
                display_mode.format,
                display_mode.format,
                D3DFMT_D16,
            )
        };
        eprintln!("adapter {adapter} HAL D16 depth-stencil match: {depth_stencil_hr:#x}");
        assert!(
            depth_stencil_hr == 0 || depth_stencil_hr == D3DERR_NOTAVAILABLE,
            "CheckDepthStencilMatch({adapter}) returned undocumented HRESULT {depth_stencil_hr:#x}"
        );

        // Probe conversion using this adapter's own current display format.
        // SAFETY: adapter is valid and display_mode.format is its reported current format.
        let conversion_hr = unsafe {
            check_format_conversion(
                interface.as_ptr(),
                adapter,
                D3DDEVTYPE_HAL,
                display_mode.format,
                display_mode.format,
            )
        };
        eprintln!(
            "adapter {adapter} same-format HAL CheckDeviceFormatConversion: {conversion_hr:#x}"
        );
        assert!(
            conversion_hr == 0 || conversion_hr == D3DERR_NOTAVAILABLE,
            "CheckDeviceFormatConversion({adapter}) returned undocumented HRESULT {conversion_hr:#x}"
        );

        // Probe a windowed HAL device with the actual desktop format for both formats.
        // The documented outcomes are D3D_OK when supported and D3DERR_NOTAVAILABLE otherwise.
        // SAFETY: adapter is valid and display_mode.format is its reported current format.
        let check_hr = unsafe {
            check_device_type(
                interface.as_ptr(),
                adapter,
                D3DDEVTYPE_HAL,
                display_mode.format,
                display_mode.format,
                TRUE,
            )
        };
        eprintln!("adapter {adapter} same-format windowed HAL CheckDeviceType: {check_hr:#x}");
        assert!(
            check_hr == 0 || check_hr == D3DERR_NOTAVAILABLE,
            "CheckDeviceType({adapter}) returned undocumented HRESULT {check_hr:#x}"
        );

        // Query only the adapter's current format, which must be supported by that adapter.
        // SAFETY: adapter is valid and display_mode.format came from its current display mode.
        let mode_count =
            unsafe { get_mode_count(interface.as_ptr(), adapter, display_mode.format) };
        assert!(
            mode_count > 0,
            "GetAdapterModeCount({adapter}, {}) returned no modes for the current format",
            display_mode.format
        );

        let mut current_mode_is_enumerated = false;
        for mode_index in 0..mode_count {
            let mut mode = DisplayMode {
                width: 0,
                height: 0,
                format: 0,
                refresh_rate: 0,
            };
            // SAFETY: mode_index is less than GetAdapterModeCount and mode is writable.
            let hr = unsafe {
                enum_modes(
                    interface.as_ptr(),
                    adapter,
                    display_mode.format,
                    mode_index,
                    &mut mode,
                )
            };
            assert!(
                hr >= 0,
                "EnumAdapterModes({adapter}, {}, {mode_index}) failed: {hr:#x}",
                display_mode.format
            );
            assert!(
                mode.width > 0 && mode.height > 0,
                "adapter {adapter} mode {mode_index} has invalid dimensions: {}x{}",
                mode.width,
                mode.height
            );
            assert_eq!(
                mode.format, display_mode.format,
                "adapter {adapter} enumerated a mode in a different format"
            );

            current_mode_is_enumerated |= mode == display_mode;
        }

        assert!(
            current_mode_is_enumerated
                || display_mode.refresh_rate == 0
                || (0..mode_count).any(|mode_index| {
                    let mut mode = DisplayMode {
                        width: 0,
                        height: 0,
                        format: 0,
                        refresh_rate: 0,
                    };
                    // SAFETY: mode_index is within the previously queried mode count.
                    let hr = unsafe {
                        enum_modes(
                            interface.as_ptr(),
                            adapter,
                            display_mode.format,
                            mode_index,
                            &mut mode,
                        )
                    };
                    hr >= 0
                        && mode.width == display_mode.width
                        && mode.height == display_mode.height
                        && mode.format == display_mode.format
                }),
            "adapter {adapter} current display mode {display_mode:?} was not present in its enumerated modes"
        );
    }
}
