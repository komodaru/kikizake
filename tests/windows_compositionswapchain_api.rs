#![cfg(windows)]

mod native {
    pub mod compositionswapchain;
    pub mod d3d11_util;
}

use std::ptr;
use std::thread::sleep;
use std::time::{Duration, Instant};
use winapi::ctypes::c_void;

use native::compositionswapchain::{
    BoolReturn, CompositionSwapchainApi, CompositionTree, I32Return,
    IID_COMPOSITION_FRAME_PRESENT_STATISTICS, IID_D3D11_FENCE, IID_DXGI_OUTPUT6,
    IID_INDEPENDENT_FLIP_FRAME_PRESENT_STATISTICS, IID_PRESENT_STATUS_PRESENT_STATISTICS,
    IID_PRESENTATION_FACTORY, IID_PRESENTATION_SURFACE2, IntResult, InterruptTimeReturn,
    LuidReturn, OwnedHandle, PresentationTransform, Rect, SystemInterruptTime, U64Return,
    UsizeReturn, VoidIntResult, interrupt_time, load_composition_swapchain, query_interface,
};
use native::d3d11_util::{Com, create_device_type_flags, vtable};
use winapi::shared::dxgi::IID_IDXGIDevice;
use winapi::shared::dxgi1_2::DXGI_ALPHA_MODE_IGNORE;
use winapi::shared::dxgiformat::DXGI_FORMAT_B8G8R8A8_UNORM;
use winapi::shared::dxgitype::{DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709, DXGI_SAMPLE_DESC};
use winapi::shared::winerror::{HRESULT, S_OK};
use winapi::um::combaseapi::{CoInitializeEx, CoUninitialize};
use winapi::um::d3d11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS,
    D3D11_CREATE_DEVICE_SINGLETHREADED, D3D11_RESOURCE_MISC_SHARED,
    D3D11_RESOURCE_MISC_SHARED_NTHANDLE, D3D11_SUBRESOURCE_DATA, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};
use winapi::um::objbase::COINIT_MULTITHREADED;

const D3D11_RESOURCE_MISC_SHARED_DISPLAYABLE: u32 = 0x10_0000;
const D3D_DRIVER_TYPE_HARDWARE: i32 = 1;
const CONTENT_TAG: usize = 0x5eed_5eed;
const TEXTURE_WIDTH: u32 = 32;
const TEXTURE_HEIGHT: u32 = 32;

struct ComInit;

impl ComInit {
    fn new() -> Option<Self> {
        let hr = unsafe { CoInitializeEx(ptr::null_mut(), COINIT_MULTITHREADED) };
        (hr >= 0).then_some(Self)
    }
}

impl Drop for ComInit {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

#[allow(dead_code)]
struct PresentationCore {
    api: CompositionSwapchainApi,
    device: Com<ID3D11Device>,
    context: Com<ID3D11DeviceContext>,
    dxgi_device: Com<c_void>,
    output: Com<c_void>,
    factory: Com<c_void>,
    manager: Com<c_void>,
    supported: u8,
    independent_flip_supported: u8,
    windowed_hardware_composition_supported: bool,
}

#[allow(dead_code)]
struct SurfaceSet {
    handle: OwnedHandle,
    surface: Com<c_void>,
    textures: Vec<Com<ID3D11Texture2D>>,
    buffers: Vec<Com<c_void>>,
}

unsafe fn first_output(device: *mut ID3D11Device) -> (Com<c_void>, Com<c_void>) {
    unsafe {
        let dxgi_device = query_interface(device.cast(), &IID_IDXGIDevice);
        if dxgi_device.is_null() {
            return (Com::null(), Com::null());
        }
        let get_adapter: VoidIntResult = vtable(dxgi_device.0, 7);
        let mut adapter = Com::null();
        if get_adapter(dxgi_device.0, adapter.as_mut_ptr()) < 0 || adapter.is_null() {
            return (dxgi_device, Com::null());
        }
        type EnumOutputs = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HRESULT;
        let enum_outputs: EnumOutputs = vtable(adapter.0, 7);
        let mut output = Com::null();
        let hr = enum_outputs(adapter.0, 0, output.as_mut_ptr());
        if hr < 0 {
            output = Com::null();
        }
        (dxgi_device, output)
    }
}

unsafe fn windowed_hardware_composition_supported(output: *mut c_void) -> bool {
    unsafe {
        let output6 = query_interface(output, &IID_DXGI_OUTPUT6);
        if output6.is_null() {
            return false;
        }
        type CheckHardwareCompositionSupport =
            unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT;
        let check: CheckHardwareCompositionSupport = vtable(output6.0, 28);
        let mut flags = 0;
        check(output6.0, &raw mut flags) >= 0 && flags & 2 != 0
    }
}

unsafe fn create_core() -> Option<PresentationCore> {
    unsafe {
        let api = load_composition_swapchain()?;
        let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT
            | D3D11_CREATE_DEVICE_SINGLETHREADED
            | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
        let (device, context) = create_device_type_flags(D3D_DRIVER_TYPE_HARDWARE, flags)?;
        let mut factory = Com::null();
        let hr = (api.create_presentation_factory)(
            device.0.cast(),
            &IID_PRESENTATION_FACTORY,
            factory.as_mut_ptr(),
        );
        if hr < 0 || factory.is_null() {
            return None;
        }
        let supported_fn: BoolReturn = vtable(factory.0, 3);
        let iflip_supported_fn: BoolReturn = vtable(factory.0, 4);
        let supported = supported_fn(factory.0);
        let independent_flip_supported = iflip_supported_fn(factory.0);
        if supported == 0 {
            return None;
        }
        let create_manager: VoidIntResult = vtable(factory.0, 5);
        let mut manager = Com::null();
        let hr = create_manager(factory.0, manager.as_mut_ptr());
        if hr < 0 || manager.is_null() {
            return None;
        }
        let (dxgi_device, output) = first_output(device.0);
        if dxgi_device.is_null() || output.is_null() {
            return None;
        }
        let windowed_hardware_composition_supported =
            windowed_hardware_composition_supported(output.0);
        Some(PresentationCore {
            api,
            device,
            context,
            dxgi_device,
            output,
            factory,
            manager,
            supported,
            independent_flip_supported,
            windowed_hardware_composition_supported,
        })
    }
}

fn texture_pixels(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..width * height {
        pixels.extend_from_slice(&color);
    }
    pixels
}

unsafe fn create_texture(
    device: *mut ID3D11Device,
    width: u32,
    height: u32,
    color: [u8; 4],
) -> Option<Com<ID3D11Texture2D>> {
    unsafe {
        let pixels = texture_pixels(width, height, color);
        let initial = D3D11_SUBRESOURCE_DATA {
            pSysMem: pixels.as_ptr().cast(),
            SysMemPitch: width * 4,
            SysMemSlicePitch: width * height * 4,
        };
        for misc_flags in [
            D3D11_RESOURCE_MISC_SHARED
                | D3D11_RESOURCE_MISC_SHARED_NTHANDLE
                | D3D11_RESOURCE_MISC_SHARED_DISPLAYABLE,
            D3D11_RESOURCE_MISC_SHARED | D3D11_RESOURCE_MISC_SHARED_NTHANDLE,
        ] {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: width,
                Height: height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_RENDER_TARGET,
                CPUAccessFlags: 0,
                MiscFlags: misc_flags,
            };
            let mut texture = Com::null();
            let hr = (*device).CreateTexture2D(
                &raw const desc,
                &raw const initial,
                texture.as_mut_ptr(),
            );
            if hr >= 0 && !texture.is_null() {
                return Some(texture);
            }
        }
        None
    }
}

unsafe fn create_surface_set(core: &PresentationCore) -> Option<SurfaceSet> {
    unsafe {
        let mut raw_handle = ptr::null_mut();
        let hr = (core.api.create_surface_handle)(3, ptr::null(), &raw mut raw_handle);
        if hr < 0 || raw_handle.is_null() {
            return None;
        }
        let handle = OwnedHandle(raw_handle);

        type CreateSurface =
            unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;
        let create_surface: CreateSurface = vtable(core.manager.0, 4);
        let mut surface = Com::null();
        let hr = create_surface(core.manager.0, handle.0, surface.as_mut_ptr());
        if hr < 0 || surface.is_null() {
            return None;
        }

        let mut textures = Vec::new();
        let mut buffers = Vec::new();
        type AddBuffer =
            unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;
        let add_buffer: AddBuffer = vtable(core.manager.0, 3);
        for color in [[0, 0, 0, 255], [0, 0, 24, 255]] {
            let texture = create_texture(core.device.0, TEXTURE_WIDTH, TEXTURE_HEIGHT, color)?;
            let mut buffer = Com::null();
            let hr = add_buffer(core.manager.0, texture.0.cast(), buffer.as_mut_ptr());
            if hr < 0 || buffer.is_null() {
                return None;
            }
            textures.push(texture);
            buffers.push(buffer);
        }
        Some(SurfaceSet {
            handle,
            surface,
            textures,
            buffers,
        })
    }
}

unsafe fn configure_surface_for_present(
    core: &PresentationCore,
    surface: *mut c_void,
    buffer: *mut c_void,
) {
    unsafe {
        type SetTag = unsafe extern "system" fn(*mut c_void, usize);
        type ObjectResult = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
        type EnumResult = unsafe extern "system" fn(*mut c_void, i32) -> HRESULT;
        type RectResult = unsafe extern "system" fn(*mut c_void, *const Rect) -> HRESULT;
        type TransformResult =
            unsafe extern "system" fn(*mut c_void, *const PresentationTransform) -> HRESULT;

        let set_tag: SetTag = vtable(surface, 3);
        set_tag(surface, CONTENT_TAG);
        let set_buffer: ObjectResult = vtable(surface, 4);
        let hr = set_buffer(surface, buffer);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::SetBuffer returned {hr:#010x}"
        );
        let set_color_space: EnumResult = vtable(surface, 5);
        let hr = set_color_space(surface, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709 as i32);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::SetColorSpace returned {hr:#010x}"
        );
        let set_alpha_mode: EnumResult = vtable(surface, 6);
        let hr = set_alpha_mode(surface, DXGI_ALPHA_MODE_IGNORE as i32);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::SetAlphaMode returned {hr:#010x}"
        );
        let source_rect = Rect {
            left: 0,
            top: 0,
            right: TEXTURE_WIDTH as i32,
            bottom: TEXTURE_HEIGHT as i32,
        };
        let set_source_rect: RectResult = vtable(surface, 7);
        let hr = set_source_rect(surface, &raw const source_rect);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::SetSourceRect returned {hr:#010x}"
        );
        let transform = PresentationTransform {
            m11: 1.0,
            m12: 0.0,
            m21: 0.0,
            m22: 1.0,
            m31: 0.0,
            m32: 0.0,
        };
        let set_transform: TransformResult = vtable(surface, 8);
        let hr = set_transform(surface, &raw const transform);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::SetTransform returned {hr:#010x}"
        );

        let restrict_to_output: ObjectResult = vtable(surface, 9);
        let hr = restrict_to_output(surface, core.output.0);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::RestrictToOutput returned {hr:#010x}"
        );
    }
}

#[test]
fn presentation_factory_manager_surface_and_buffer_methods_execute() {
    let Some(_com_init) = ComInit::new() else {
        eprintln!("skipping CompositionSwapchain test: COM initialization failed");
        return;
    };
    unsafe {
        let Some(core) = create_core() else {
            eprintln!("skipping CompositionSwapchain test: presentation is unsupported");
            return;
        };
        assert_ne!(core.supported, 0);
        let _ = core.independent_flip_supported;

        let set = create_surface_set(&core).expect("presentation surface and buffers");
        let buffer = set.buffers[0].0;

        let get_available_event: VoidIntResult = vtable(buffer, 3);
        let mut raw_event = ptr::null_mut();
        let hr = get_available_event(buffer, &raw mut raw_event);
        assert_eq!(
            hr, S_OK,
            "IPresentationBuffer::GetAvailableEvent returned {hr:#010x}"
        );
        assert!(!raw_event.is_null());
        let _event = OwnedHandle(raw_event);

        type IsAvailable = unsafe extern "system" fn(*mut c_void, *mut u8) -> HRESULT;
        let is_available_fn: IsAvailable = vtable(buffer, 4);
        let mut available = 0;
        let hr = is_available_fn(buffer, &raw mut available);
        assert_eq!(
            hr, S_OK,
            "IPresentationBuffer::IsAvailable returned {hr:#010x}"
        );
        assert_ne!(available, 0, "new presentation buffer is not available");

        configure_surface_for_present(&core, set.surface.0, buffer);

        type BoolResult = unsafe extern "system" fn(*mut c_void, u8) -> HRESULT;
        let set_disable_readback: BoolResult = vtable(set.surface.0, 10);
        let hr = set_disable_readback(set.surface.0, 1);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::SetDisableReadback returned {hr:#010x}"
        );

        type Letterbox = unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32) -> HRESULT;
        let set_letterbox: Letterbox = vtable(set.surface.0, 11);
        let hr = set_letterbox(set.surface.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(
            hr, S_OK,
            "IPresentationSurface::SetLetterboxingMargins returned {hr:#010x}"
        );

        let surface2 = query_interface(set.surface.0, &IID_PRESENTATION_SURFACE2);
        if surface2.is_null() {
            eprintln!("IPresentationSurface2 is unavailable on this OS");
        } else {
            type SetHdr = unsafe extern "system" fn(*mut c_void, u8);
            let set_hdr: SetHdr = vtable(surface2.0, 12);
            set_hdr(surface2.0, 0);
        }

        let next_present_id: U64Return = vtable(core.manager.0, 5);
        let first_present_id = next_present_id(core.manager.0);
        assert_ne!(first_present_id, 0);

        type TargetTime = unsafe extern "system" fn(*mut c_void, u64) -> HRESULT;
        let set_target_time: TargetTime = vtable(core.manager.0, 6);
        let now = interrupt_time();
        assert_ne!(now, 0, "QueryInterruptTimePrecise is unavailable");
        let hr = set_target_time(core.manager.0, now);
        assert_eq!(
            hr, S_OK,
            "IPresentationManager::SetTargetTime returned {hr:#010x}"
        );

        type PreferredDuration = unsafe extern "system" fn(*mut c_void, u64, u64) -> HRESULT;
        let set_preferred_duration: PreferredDuration = vtable(core.manager.0, 7);
        let hr = set_preferred_duration(core.manager.0, 166_666, 0);
        assert_eq!(
            hr, S_OK,
            "IPresentationManager::SetPreferredPresentDuration returned {hr:#010x}"
        );

        let force_vsync: BoolResult = vtable(core.manager.0, 8);
        let hr = force_vsync(core.manager.0, 0);
        assert_eq!(
            hr, S_OK,
            "IPresentationManager::ForceVSyncInterrupt returned {hr:#010x}"
        );

        type GetFence = unsafe extern "system" fn(
            *mut c_void,
            *const winapi::shared::guiddef::GUID,
            *mut *mut c_void,
        ) -> HRESULT;
        let get_retiring_fence: GetFence = vtable(core.manager.0, 10);
        let mut fence = Com::null();
        let hr = get_retiring_fence(core.manager.0, &IID_D3D11_FENCE, fence.as_mut_ptr());
        assert_eq!(
            hr, S_OK,
            "IPresentationManager::GetPresentRetiringFence returned {hr:#010x}"
        );
        assert!(!fence.is_null());

        type CancelPresents = unsafe extern "system" fn(*mut c_void, u64) -> HRESULT;
        let cancel_presents: CancelPresents = vtable(core.manager.0, 11);
        let hr = cancel_presents(core.manager.0, first_present_id + 1000);
        assert_eq!(
            hr, S_OK,
            "IPresentationManager::CancelPresentsFrom returned {hr:#010x}"
        );

        let get_lost_event: VoidIntResult = vtable(core.manager.0, 12);
        let mut raw_lost_event = ptr::null_mut();
        let hr = get_lost_event(core.manager.0, &raw mut raw_lost_event);
        assert_eq!(
            hr, S_OK,
            "IPresentationManager::GetLostEvent returned {hr:#010x}"
        );
        assert!(!raw_lost_event.is_null());
        let _lost_event = OwnedHandle(raw_lost_event);

        let get_statistics_event: VoidIntResult = vtable(core.manager.0, 13);
        let mut raw_statistics_event = ptr::null_mut();
        let hr = get_statistics_event(core.manager.0, &raw mut raw_statistics_event);
        assert_eq!(
            hr, S_OK,
            "IPresentationManager::GetPresentStatisticsAvailableEvent returned {hr:#010x}"
        );
        assert!(!raw_statistics_event.is_null());
        let _statistics_event = OwnedHandle(raw_statistics_event);

        type EnableStatistics = unsafe extern "system" fn(*mut c_void, i32, u8) -> HRESULT;
        let enable_statistics: EnableStatistics = vtable(core.manager.0, 14);
        for kind in 1..=3 {
            let hr = enable_statistics(core.manager.0, kind, 1);
            assert_eq!(
                hr, S_OK,
                "IPresentationManager::EnablePresentStatisticsKind({kind}) returned {hr:#010x}"
            );
        }
    }
}

#[test]
fn presentation_present_status_and_composition_frame_statistics_execute() {
    let Some(_com_init) = ComInit::new() else {
        eprintln!("skipping CompositionSwapchain statistics test: COM initialization failed");
        return;
    };
    unsafe {
        let Some(core) = create_core() else {
            eprintln!("skipping CompositionSwapchain statistics test: presentation is unsupported");
            return;
        };
        let set = create_surface_set(&core).expect("presentation surface and buffers");
        configure_surface_for_present(&core, set.surface.0, set.buffers[0].0);

        let Some(tree) = CompositionTree::create(
            &core.api,
            core.dxgi_device.0,
            set.handle.0,
            TEXTURE_WIDTH as i32,
            TEXTURE_HEIGHT as i32,
        ) else {
            eprintln!(
                "skipping CompositionSwapchain statistics test: cannot create a visible composition tree"
            );
            return;
        };

        type EnableStatistics = unsafe extern "system" fn(*mut c_void, i32, u8) -> HRESULT;
        let enable_statistics: EnableStatistics = vtable(core.manager.0, 14);
        for kind in 1..=3 {
            let hr = enable_statistics(core.manager.0, kind, 1);
            assert_eq!(
                hr, S_OK,
                "EnablePresentStatisticsKind({kind}) returned {hr:#010x}"
            );
        }

        type TargetTime = unsafe extern "system" fn(*mut c_void, u64) -> HRESULT;
        type ObjectResult = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
        let set_target_time: TargetTime = vtable(core.manager.0, 6);
        let set_buffer: ObjectResult = vtable(set.surface.0, 4);
        let present: IntResult = vtable(core.manager.0, 9);
        let start = interrupt_time() + 100_000;
        for index in 0..4u64 {
            let buffer = set.buffers[(index as usize) % set.buffers.len()].0;
            let hr = set_buffer(set.surface.0, buffer);
            assert_eq!(hr, S_OK, "SetBuffer before Present returned {hr:#010x}");
            let hr = set_target_time(core.manager.0, start + index * 500_000);
            assert_eq!(hr, S_OK, "SetTargetTime before Present returned {hr:#010x}");
            let hr = present(core.manager.0);
            assert_eq!(
                hr, S_OK,
                "IPresentationManager::Present returned {hr:#010x}"
            );
            sleep(Duration::from_millis(40));
        }

        let get_next_statistics: VoidIntResult = vtable(core.manager.0, 15);
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut saw_present_status = false;
        let mut saw_composition_frame = false;
        let mut saw_independent_flip = false;

        let wait_for_independent_flip =
            core.independent_flip_supported != 0 && core.windowed_hardware_composition_supported;
        while Instant::now() < deadline
            && !(saw_present_status
                && saw_composition_frame
                && (!wait_for_independent_flip || saw_independent_flip))
        {
            let mut statistics = Com::null();
            let hr = get_next_statistics(core.manager.0, statistics.as_mut_ptr());
            if hr < 0 || statistics.is_null() {
                sleep(Duration::from_millis(20));
                continue;
            }

            let get_present_id: U64Return = vtable(statistics.0, 3);
            let present_id = get_present_id(statistics.0);
            assert_ne!(present_id, 0);
            let get_kind: I32Return = vtable(statistics.0, 4);
            match get_kind(statistics.0) {
                1 => {
                    let detail =
                        query_interface(statistics.0, &IID_PRESENT_STATUS_PRESENT_STATISTICS);
                    assert!(
                        !detail.is_null(),
                        "present-status statistics did not implement IPresentStatusPresentStatistics"
                    );
                    let get_frame_id: U64Return = vtable(detail.0, 5);
                    let frame_id = get_frame_id(detail.0);
                    assert_ne!(frame_id, 0);
                    let get_status: I32Return = vtable(detail.0, 6);
                    let status = get_status(detail.0);
                    assert!((0..=2).contains(&status));
                    saw_present_status = true;
                }
                2 => {
                    let detail =
                        query_interface(statistics.0, &IID_COMPOSITION_FRAME_PRESENT_STATISTICS);
                    assert!(
                        !detail.is_null(),
                        "composition-frame statistics did not implement ICompositionFramePresentStatistics"
                    );
                    let get_content_tag: UsizeReturn = vtable(detail.0, 5);
                    assert_eq!(get_content_tag(detail.0), CONTENT_TAG);
                    let get_frame_id: U64Return = vtable(detail.0, 6);
                    assert_ne!(get_frame_id(detail.0), 0);
                    type DisplayInstanceArray =
                        unsafe extern "system" fn(*mut c_void, *mut u32, *mut *mut c_void);
                    let get_display_instances: DisplayInstanceArray = vtable(detail.0, 7);
                    let mut count = 0;
                    let mut instances = ptr::null_mut();
                    get_display_instances(detail.0, &raw mut count, &raw mut instances);
                    assert!(count > 0 && !instances.is_null());
                    saw_composition_frame = true;
                }
                3 => {
                    let detail = query_interface(
                        statistics.0,
                        &IID_INDEPENDENT_FLIP_FRAME_PRESENT_STATISTICS,
                    );
                    assert!(
                        !detail.is_null(),
                        "independent-flip statistics did not implement IIndependentFlipFramePresentStatistics"
                    );
                    let get_output_luid: LuidReturn = vtable(detail.0, 5);
                    let _output_luid = get_output_luid(detail.0);
                    type U32Result = unsafe extern "system" fn(*mut c_void) -> u32;
                    let get_vidpn_source: U32Result = vtable(detail.0, 6);
                    let _vidpn_source = get_vidpn_source(detail.0);
                    let get_content_tag: UsizeReturn = vtable(detail.0, 7);
                    assert_eq!(get_content_tag(detail.0), CONTENT_TAG);
                    let get_displayed_time: InterruptTimeReturn = vtable(detail.0, 8);
                    let SystemInterruptTime {
                        value: _displayed_time,
                    } = get_displayed_time(detail.0);
                    let get_present_duration: InterruptTimeReturn = vtable(detail.0, 9);
                    let SystemInterruptTime {
                        value: _present_duration,
                    } = get_present_duration(detail.0);
                    saw_independent_flip = true;
                }
                kind => panic!("unknown present-statistics kind {kind}"),
            }
        }

        assert!(
            saw_present_status,
            "no present-status statistics were produced"
        );
        assert!(
            saw_composition_frame,
            "no composition-frame statistics were produced"
        );
        if !saw_independent_flip {
            eprintln!(
                "independent-flip statistics were not produced; this hardware only supports composed windowed presentation"
            );
        }
        drop(tree);
    }
}
