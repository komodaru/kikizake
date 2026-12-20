//! Native smoke coverage for DXGI adapter output enumeration and output mode queries.
//!
//! DXGI is loaded dynamically. The test does not assume a particular adapter,
//! vendor, monitor, or display identity.

#![cfg(windows)]

use std::{
    ffi::c_void,
    mem::{offset_of, size_of, transmute},
    ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_IDXGI_FACTORY1: Guid = Guid {
    data1: 0x770a_ae78,
    data2: 0xf26f,
    data3: 0x4dba,
    data4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
};

const DXGI_ERROR_NOT_FOUND: i32 = 0x887a_0002u32 as i32;
const DXGI_ERROR_MORE_DATA: i32 = 0x887a_0003u32 as i32;
const DXGI_ERROR_INVALID_CALL: i32 = 0x887a_0001u32 as i32;
const DXGI_ERROR_UNSUPPORTED: i32 = 0x887a_0004u32 as i32;
const DXGI_ERROR_NOT_CURRENTLY_AVAILABLE: i32 = 0x887a_0022u32 as i32;
const DXGI_MAX_GAMMA_CONTROL_POINTS: usize = 1025;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load_dxgi() -> Option<Self> {
        const DXGI_DLL: [u16; 9] = [
            b'd' as u16,
            b'x' as u16,
            b'g' as u16,
            b'i' as u16,
            b'.' as u16,
            b'd' as u16,
            b'l' as u16,
            b'l' as u16,
            0,
        ];
        let module = unsafe { LoadLibraryW(DXGI_DLL.as_ptr()) };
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
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// DXGI_OUTPUT_DESC as declared in dxgi.h.
#[repr(C)]
struct OutputDesc {
    device_name: [u16; 32],
    desktop_coordinates: Rect,
    attached_to_desktop: i32,
    rotation: i32,
    monitor: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rational {
    numerator: u32,
    denominator: u32,
}

/// DXGI_MODE_DESC as declared in dxgi.h.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ModeDesc {
    width: u32,
    height: u32,
    refresh_rate: Rational,
    format: i32,
    scanline_ordering: i32,
    scaling: i32,
}

/// DXGI_GAMMA_CONTROL_CAPABILITIES from dxgitype.h.
#[repr(C)]
struct GammaControlCapabilities {
    scale_and_offset_supported: i32,
    max_converted_value: f32,
    min_converted_value: f32,
    num_gamma_control_points: u32,
    control_point_positions: [f32; DXGI_MAX_GAMMA_CONTROL_POINTS],
}

fn assert_dxgi_layouts() {
    assert_eq!(size_of::<Rect>(), 16);
    assert_eq!(size_of::<Rational>(), 8);
    assert_eq!(size_of::<ModeDesc>(), 28);
    assert_eq!(offset_of!(ModeDesc, width), 0);
    assert_eq!(offset_of!(ModeDesc, height), 4);
    assert_eq!(offset_of!(ModeDesc, refresh_rate), 8);
    assert_eq!(offset_of!(ModeDesc, format), 16);
    assert_eq!(offset_of!(ModeDesc, scanline_ordering), 20);
    assert_eq!(offset_of!(ModeDesc, scaling), 24);

    assert_eq!(offset_of!(OutputDesc, device_name), 0);
    assert_eq!(offset_of!(OutputDesc, desktop_coordinates), 64);
    assert_eq!(offset_of!(OutputDesc, attached_to_desktop), 80);
    assert_eq!(offset_of!(OutputDesc, rotation), 84);
    assert_eq!(offset_of!(OutputDesc, monitor), 88);
    let expected_output_desc_size = if size_of::<usize>() == 8 { 96 } else { 92 };
    assert_eq!(size_of::<OutputDesc>(), expected_output_desc_size);

    assert_eq!(size_of::<GammaControlCapabilities>(), 4116);
    assert_eq!(
        offset_of!(GammaControlCapabilities, scale_and_offset_supported),
        0
    );
    assert_eq!(offset_of!(GammaControlCapabilities, max_converted_value), 4);
    assert_eq!(offset_of!(GammaControlCapabilities, min_converted_value), 8);
    assert_eq!(
        offset_of!(GammaControlCapabilities, num_gamma_control_points),
        12
    );
    assert_eq!(
        offset_of!(GammaControlCapabilities, control_point_positions),
        16
    );
}

fn assert_valid_gamma_capabilities(caps: &GammaControlCapabilities) {
    assert!(
        caps.max_converted_value.is_finite() && caps.min_converted_value.is_finite(),
        "GetGammaControlCapabilities returned non-finite converted-value bounds"
    );
    assert!(
        caps.min_converted_value <= caps.max_converted_value,
        "GetGammaControlCapabilities returned inverted converted-value bounds"
    );
    assert!(
        (caps.num_gamma_control_points as usize) <= DXGI_MAX_GAMMA_CONTROL_POINTS,
        "GetGammaControlCapabilities returned more control points than its fixed array"
    );

    let positions = &caps.control_point_positions[..caps.num_gamma_control_points as usize];
    assert!(
        positions
            .iter()
            .all(|position| position.is_finite() && (0.0..=1.0).contains(position)),
        "GetGammaControlCapabilities returned a control point outside [0, 1]"
    );
    assert!(
        positions.windows(2).all(|pair| pair[0] <= pair[1]),
        "GetGammaControlCapabilities returned unsorted control point positions"
    );
}

/// Find a mode format by asking the output which candidate formats have modes.
/// These are standard DXGI formats, not assumptions about any particular display.
fn find_supported_format(
    output: *mut c_void,
    get_display_mode_list: GetDisplayModeList,
) -> (i32, u32) {
    const CANDIDATE_FORMATS: [i32; 9] = [
        28, // DXGI_FORMAT_R8G8B8A8_UNORM
        87, // DXGI_FORMAT_B8G8R8A8_UNORM
        24, // DXGI_FORMAT_R10G10B10A2_UNORM
        88, // DXGI_FORMAT_B8G8R8X8_UNORM
        10, // DXGI_FORMAT_R16G16B16A16_FLOAT
        11, // DXGI_FORMAT_R16G16B16A16_UNORM
        29, // DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
        91, // DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
        93, // DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
    ];

    for format in CANDIDATE_FORMATS {
        let mut mode_count = 0u32;
        // A null mode array requests the number of modes for this format.
        let hr =
            unsafe { get_display_mode_list(output, format, 0, &mut mode_count, ptr::null_mut()) };
        if hr == 0 && mode_count > 0 {
            return (format, mode_count);
        }
        assert!(
            hr == 0 || hr == DXGI_ERROR_NOT_FOUND,
            "IDXGIOutput::GetDisplayModeList(format={format}) count query failed: HRESULT {hr:#010x}"
        );
    }

    panic!("IDXGIOutput exposed no modes for any queried DXGI display format");
}

unsafe fn read_modes(
    output: *mut c_void,
    format: i32,
    initial_capacity: u32,
    get_display_mode_list: GetDisplayModeList,
) -> Vec<ModeDesc> {
    let mut capacity = initial_capacity;
    for _ in 0..8 {
        let mut modes = Vec::new();
        if let Err(error) = modes.try_reserve_exact(capacity as usize) {
            panic!("could not allocate {capacity} DXGI mode descriptions: {error}");
        }
        modes.resize(capacity as usize, ModeDesc::default());

        let mut mode_count = capacity;
        // SAFETY: the mode array has `capacity` writable entries and both output
        // and function pointers came from successful DXGI calls.
        let hr = unsafe {
            get_display_mode_list(output, format, 0, &mut mode_count, modes.as_mut_ptr())
        };
        if hr == 0 {
            assert!(
                mode_count > 0,
                "IDXGIOutput::GetDisplayModeList returned an empty list after a nonempty count query"
            );
            assert!(
                mode_count <= capacity,
                "IDXGIOutput::GetDisplayModeList returned more modes than the supplied capacity"
            );
            modes.truncate(mode_count as usize);
            return modes;
        }
        if hr == DXGI_ERROR_MORE_DATA {
            assert!(
                mode_count > capacity,
                "DXGI_ERROR_MORE_DATA did not report a larger required mode count"
            );
            capacity = mode_count;
            continue;
        }
        panic!(
            "IDXGIOutput::GetDisplayModeList(format={format}) data query failed: HRESULT {hr:#010x}"
        );
    }

    panic!("IDXGI output mode list kept changing during eight retrieval attempts");
}

type CreateFactory1 = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> i32;
type EnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
type EnumOutputs = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
type GetDesc = unsafe extern "system" fn(*mut c_void, *mut OutputDesc) -> i32;
type GetDisplayModeList =
    unsafe extern "system" fn(*mut c_void, i32, u32, *mut u32, *mut ModeDesc) -> i32;
type GetGammaControlCapabilities =
    unsafe extern "system" fn(*mut c_void, *mut GammaControlCapabilities) -> i32;

#[test]
fn dxgi_adapters_enumerate_outputs_and_query_supported_modes() {
    assert_dxgi_layouts();

    let Some(dxgi) = Module::load_dxgi() else {
        eprintln!("skipped: dxgi.dll is unavailable");
        return;
    };
    let Some(create_factory) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("skipped: CreateDXGIFactory1 entrypoint is unavailable");
        return;
    };
    let create_factory: CreateFactory1 = unsafe { transmute(create_factory) };
    let mut factory = ComPtr::new();
    let hr = unsafe { create_factory(&IID_IDXGI_FACTORY1, factory.as_mut_ptr()) };
    assert_eq!(hr, 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(
        !factory.0.is_null(),
        "CreateDXGIFactory1 succeeded with a null factory"
    );

    // IDXGIFactory1::EnumAdapters1 is slot 12 in dxgi.h's vtable.
    let factory_vtable = unsafe { *(factory.0 as *mut *const *const c_void) };
    let enum_adapters1: EnumAdapters1 = unsafe { transmute(*factory_vtable.add(12)) };

    let mut adapter_index = 0u32;
    let mut output_count = 0usize;
    loop {
        let mut adapter = ComPtr::new();
        let hr = unsafe { enum_adapters1(factory.0, adapter_index, adapter.as_mut_ptr()) };
        if hr == DXGI_ERROR_NOT_FOUND {
            if adapter_index == 0 {
                eprintln!("skipped: DXGI reports no adapters");
                return;
            }
            break;
        }
        assert_eq!(
            hr, 0,
            "IDXGIFactory1::EnumAdapters1({adapter_index}) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !adapter.0.is_null(),
            "EnumAdapters1({adapter_index}) succeeded with a null adapter"
        );

        // IDXGIAdapter::EnumOutputs is slot 7 after IUnknown and IDXGIObject.
        let adapter_vtable = unsafe { *(adapter.0 as *mut *const *const c_void) };
        let enum_outputs: EnumOutputs = unsafe { transmute(*adapter_vtable.add(7)) };
        let mut output_index = 0u32;
        loop {
            let mut output = ComPtr::new();
            let hr = unsafe { enum_outputs(adapter.0, output_index, output.as_mut_ptr()) };
            if hr == DXGI_ERROR_NOT_FOUND {
                break;
            }
            assert_eq!(
                hr, 0,
                "IDXGIAdapter::EnumOutputs(adapter={adapter_index}, output={output_index}) failed: HRESULT {hr:#010x}"
            );
            assert!(
                !output.0.is_null(),
                "EnumOutputs({output_index}) succeeded with a null output"
            );
            output_count += 1;

            let output_vtable = unsafe { *(output.0 as *mut *const *const c_void) };
            // IDXGIOutput::GetDesc, GetDisplayModeList, and
            // GetGammaControlCapabilities are slots 7, 8, and 13. The latter
            // follows the intervening IDXGIOutput methods in dxgi.h.
            let get_desc: GetDesc = unsafe { transmute(*output_vtable.add(7)) };
            let get_display_mode_list: GetDisplayModeList =
                unsafe { transmute(*output_vtable.add(8)) };
            let get_gamma_control_capabilities: GetGammaControlCapabilities =
                unsafe { transmute(*output_vtable.add(13)) };

            let mut desc = OutputDesc {
                device_name: [0; 32],
                desktop_coordinates: Rect::default(),
                attached_to_desktop: 0,
                rotation: 0,
                monitor: ptr::null_mut(),
            };
            let hr = unsafe { get_desc(output.0, &mut desc) };
            assert_eq!(
                hr, 0,
                "IDXGIOutput::GetDesc(adapter={adapter_index}, output={output_index}) failed: HRESULT {hr:#010x}"
            );

            let mut gamma_caps = GammaControlCapabilities {
                scale_and_offset_supported: 0,
                max_converted_value: 0.0,
                min_converted_value: 0.0,
                num_gamma_control_points: 0,
                control_point_positions: [0.0; DXGI_MAX_GAMMA_CONTROL_POINTS],
            };
            let hr = unsafe { get_gamma_control_capabilities(output.0, &mut gamma_caps) };
            match hr {
                0 => assert_valid_gamma_capabilities(&gamma_caps),
                // DXGI documents this query as fullscreen-only. This fixture
                // deliberately avoids creating/presenting a fullscreen swapchain.
                DXGI_ERROR_INVALID_CALL => {
                    eprintln!(
                        "IDXGIOutput::GetGammaControlCapabilities deferred for a windowed output"
                    );
                }
                DXGI_ERROR_UNSUPPORTED | DXGI_ERROR_NOT_CURRENTLY_AVAILABLE => {}
                _ => panic!(
                    "IDXGIOutput::GetGammaControlCapabilities(adapter={adapter_index}, output={output_index}) failed: HRESULT {hr:#010x}"
                ),
            }

            let (format, initial_count) = find_supported_format(output.0, get_display_mode_list);
            // SAFETY: GetDisplayModeList was obtained from this live output's
            // vtable, and the format/count came from its successful count query.
            let modes =
                unsafe { read_modes(output.0, format, initial_count, get_display_mode_list) };
            assert!(
                modes.iter().all(|mode| mode.width > 0 && mode.height > 0),
                "IDXGIOutput::GetDisplayModeList returned a zero-sized display mode"
            );

            let Some(next_output_index) = output_index.checked_add(1) else {
                panic!("DXGI output enumeration index overflowed");
            };
            output_index = next_output_index;
        }

        let Some(next_adapter_index) = adapter_index.checked_add(1) else {
            panic!("DXGI adapter enumeration index overflowed");
        };
        adapter_index = next_adapter_index;
    }

    if output_count == 0 {
        eprintln!("skipped: DXGI adapters report no outputs");
    }
}
