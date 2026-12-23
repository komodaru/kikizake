//! Native DXGI factory and adapter interface-chain smoke coverage.
//!
//! Newer interfaces are optional operating-system features. The test exercises them
//! whenever QueryInterface provides them and explicitly skips that portion otherwise;
//! argument-validation failures are still valid API results and are not treated as test failures.

#![cfg(windows)]

mod native {
    pub mod dxgi_util;
}

use native::dxgi_util::*;
use std::{ffi::c_void, ptr};

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

#[test]
fn dxgi_exports_create_factories_and_declare_process_preferences() {
    let Some(dxgi) = Module::load("dxgi.dll") else {
        skip("dxgi.dll is unavailable");
        return;
    };

    for (export, iid) in [
        (b"CreateDXGIFactory\0".as_slice(), &IID_IDXGI_FACTORY),
        (b"CreateDXGIFactory1\0".as_slice(), &IID_IDXGI_FACTORY1),
        (b"CreateDXGIFactory2\0".as_slice(), &IID_IDXGI_FACTORY2),
    ] {
        let (hr, factory) = create_factory_with_export(export, 0, iid);
        assert!(
            hr >= 0,
            "{} failed: HRESULT {hr:#010x}",
            String::from_utf8_lossy(&export[..export.len() - 1])
        );
        assert!(
            !factory.is_null(),
            "{} succeeded with a null factory",
            String::from_utf8_lossy(&export[..export.len() - 1])
        );
    }

    if let Some(address) = dxgi.proc(b"DXGIDeclareAdapterRemovalSupport\0") {
        type Declare = unsafe extern "system" fn() -> i32;
        let declare: Declare = resolve(address);
        let hr = unsafe { declare() };
        assert!(
            hr == 0 || hr < 0,
            "DXGIDeclareAdapterRemovalSupport returned non-HRESULT {hr:#010x}"
        );
    }
    if let Some(address) = dxgi.proc(b"DXGIDisableVBlankVirtualization\0") {
        type Disable = unsafe extern "system" fn() -> i32;
        let disable: Disable = resolve(address);
        let hr = unsafe { disable() };
        assert!(
            hr == 0 || hr < 0,
            "DXGIDisableVBlankVirtualization returned non-HRESULT {hr:#010x}"
        );
    }
}

#[test]
fn dxgi_factory_chain_exercises_creation_and_notification_entrypoints() {
    let Some(factory) = create_factory2() else {
        skip("IDXGIFactory2 is unavailable");
        return;
    };
    let Some(window) = Window::new() else {
        skip("a hidden test window could not be created");
        return;
    };
    let Some((device, _context)) = create_warp_device() else {
        skip("a D3D11 WARP device is unavailable");
        return;
    };

    unsafe {
        type EnumAdapters = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        let enum_adapters: EnumAdapters = vtable(factory.0, 7);
        let mut adapter = ComPtr::null();
        let hr = enum_adapters(factory.0, 0, adapter.as_mut_ptr());
        assert_eq!(
            hr, 0,
            "IDXGIFactory::EnumAdapters(0) failed: HRESULT {hr:#010x}"
        );
        assert!(!adapter.is_null());

        type MakeWindowAssociation =
            unsafe extern "system" fn(*mut c_void, *mut c_void, u32) -> i32;
        let make_association: MakeWindowAssociation = vtable(factory.0, 8);
        let hr = make_association(factory.0, window.0, 0);
        assert_eq!(
            hr, 0,
            "IDXGIFactory::MakeWindowAssociation failed: HRESULT {hr:#010x}"
        );

        type GetWindowAssociation = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        let get_association: GetWindowAssociation = vtable(factory.0, 9);
        let mut associated = ptr::null_mut();
        let hr = get_association(factory.0, &mut associated);
        assert_eq!(hr, 0);
        // Windows may collapse a zero-flags association to no association.
        assert!(associated.is_null() || associated == window.0);

        type CreateSwapChain = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *const SwapChainDesc,
            *mut *mut c_void,
        ) -> i32;
        let create_swapchain: CreateSwapChain = vtable(factory.0, 10);
        let desc = swapchain_desc(window.0);
        let mut legacy_swapchain = ComPtr::null();
        let hr = create_swapchain(factory.0, device.0, &desc, legacy_swapchain.as_mut_ptr());
        assert_eq!(
            hr, 0,
            "IDXGIFactory::CreateSwapChain failed: HRESULT {hr:#010x}"
        );
        assert!(!legacy_swapchain.is_null());

        type CreateSoftwareAdapter =
            unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
        let create_software: CreateSoftwareAdapter = vtable(factory.0, 11);
        let mut software_adapter = ComPtr::null();
        let _hr = create_software(factory.0, ptr::null_mut(), software_adapter.as_mut_ptr());

        type EnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        let enum_adapters1: EnumAdapters1 = vtable(factory.0, 12);
        let mut adapter1 = ComPtr::null();
        let hr = enum_adapters1(factory.0, 0, adapter1.as_mut_ptr());
        assert_eq!(
            hr, 0,
            "IDXGIFactory1::EnumAdapters1(0) failed: HRESULT {hr:#010x}"
        );

        type IsCurrent = unsafe extern "system" fn(*mut c_void) -> i32;
        let is_current: IsCurrent = vtable(factory.0, 13);
        // Concurrent factory creation in other tests legitimately makes a factory stale.
        assert!(matches!(is_current(factory.0), 0 | 1));

        type IsWindowedStereo = unsafe extern "system" fn(*mut c_void) -> i32;
        let is_windowed_stereo: IsWindowedStereo = vtable(factory.0, 14);
        let _stereo = is_windowed_stereo(factory.0);

        let (hr, hwnd_swapchain) = create_hwnd_swapchain(&factory, &device, &window);
        assert_eq!(
            hr, 0,
            "IDXGIFactory2::CreateSwapChainForHwnd failed: HRESULT {hr:#010x}"
        );
        assert!(!hwnd_swapchain.is_null());

        type CreateForCoreWindow = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *const SwapChainDesc1,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32;
        let create_core: CreateForCoreWindow = vtable(factory.0, 16);
        let desc1 = swapchain_desc1(64, 64, 0);
        let mut core_swapchain = ComPtr::null();
        let _hr = create_core(
            factory.0,
            device.0,
            ptr::null_mut(),
            &desc1,
            ptr::null_mut(),
            core_swapchain.as_mut_ptr(),
        );

        type GetSharedResourceAdapterLuid =
            unsafe extern "system" fn(*mut c_void, *mut c_void, *mut Luid) -> i32;
        let shared_luid: GetSharedResourceAdapterLuid = vtable(factory.0, 17);
        let mut luid = Luid::default();
        let _hr = shared_luid(factory.0, ptr::null_mut(), &mut luid);

        type RegisterWindow =
            unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut u32) -> i32;
        type RegisterEvent = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut u32) -> i32;
        type Unregister = unsafe extern "system" fn(*mut c_void, u32);
        let register_stereo_window: RegisterWindow = vtable(factory.0, 18);
        let register_stereo_event: RegisterEvent = vtable(factory.0, 19);
        let unregister_stereo: Unregister = vtable(factory.0, 20);
        let register_occlusion_window: RegisterWindow = vtable(factory.0, 21);
        let register_occlusion_event: RegisterEvent = vtable(factory.0, 22);
        let unregister_occlusion: Unregister = vtable(factory.0, 23);
        let mut cookie = 0;
        if register_stereo_window(factory.0, window.0, 0x8000, &mut cookie) >= 0 {
            unregister_stereo(factory.0, cookie);
        }
        if let Some(event) = Event::new() {
            cookie = 0;
            if register_stereo_event(factory.0, event.0, &mut cookie) >= 0 {
                unregister_stereo(factory.0, cookie);
            }
            cookie = 0;
            if register_occlusion_event(factory.0, event.0, &mut cookie) >= 0 {
                unregister_occlusion(factory.0, cookie);
            }
        }
        cookie = 0;
        if register_occlusion_window(factory.0, window.0, 0x8001, &mut cookie) >= 0 {
            unregister_occlusion(factory.0, cookie);
        }

        type CreateComposition = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *const SwapChainDesc1,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32;
        let create_composition: CreateComposition = vtable(factory.0, 24);
        let mut composition_swapchain = ComPtr::null();
        let _hr = create_composition(
            factory.0,
            device.0,
            &desc1,
            ptr::null_mut(),
            composition_swapchain.as_mut_ptr(),
        );
    }

    let (hr, factory3) = factory.query_interface(&IID_IDXGI_FACTORY3);
    if hr >= 0 {
        unsafe {
            type GetCreationFlags = unsafe extern "system" fn(*mut c_void) -> u32;
            let get_creation_flags: GetCreationFlags = vtable(factory3.0, 25);
            let _flags = get_creation_flags(factory3.0);
        }
    }

    let (hr, factory4) = factory.query_interface(&IID_IDXGI_FACTORY4);
    if hr >= 0 {
        unsafe {
            type EnumWarp =
                unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
            let enum_warp: EnumWarp = vtable(factory4.0, 27);
            let mut warp = ComPtr::null();
            let hr = enum_warp(factory4.0, &IID_IDXGI_ADAPTER, warp.as_mut_ptr());
            assert_eq!(
                hr, 0,
                "IDXGIFactory4::EnumWarpAdapter failed: HRESULT {hr:#010x}"
            );

            type EnumByLuid =
                unsafe extern "system" fn(*mut c_void, Luid, *const Guid, *mut *mut c_void) -> i32;
            type GetDesc = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc) -> i32;
            let enum_luid: EnumByLuid = vtable(factory4.0, 26);
            let get_desc: GetDesc = vtable(warp.0, 8);
            let mut desc = AdapterDesc::default();
            if get_desc(warp.0, &mut desc) == 0 {
                let mut by_luid = ComPtr::null();
                let _hr = enum_luid(
                    factory4.0,
                    desc.adapter_luid,
                    &IID_IDXGI_ADAPTER,
                    by_luid.as_mut_ptr(),
                );
            }
        }
    }

    let (hr, factory5) = factory.query_interface(&IID_IDXGI_FACTORY5);
    if hr >= 0 {
        unsafe {
            type CheckFeatureSupport =
                unsafe extern "system" fn(*mut c_void, i32, *mut c_void, u32) -> i32;
            let check_feature: CheckFeatureSupport = vtable(factory5.0, 28);
            let mut tearing = 0u32;
            let _hr = check_feature(factory5.0, 0, &raw mut tearing as *mut c_void, 4);
        }
    }

    let (hr, factory6) = factory.query_interface(&IID_IDXGI_FACTORY6);
    if hr >= 0 {
        unsafe {
            type EnumByPreference = unsafe extern "system" fn(
                *mut c_void,
                u32,
                i32,
                *const Guid,
                *mut *mut c_void,
            ) -> i32;
            let enum_preference: EnumByPreference = vtable(factory6.0, 29);
            let mut preferred = ComPtr::null();
            let hr = enum_preference(factory6.0, 0, 0, &IID_IDXGI_ADAPTER, preferred.as_mut_ptr());
            assert_eq!(
                hr, 0,
                "IDXGIFactory6::EnumAdapterByGpuPreference failed: HRESULT {hr:#010x}"
            );
        }
    }

    let (hr, factory7) = factory.query_interface(&IID_IDXGI_FACTORY7);
    if hr >= 0 {
        if let Some(event) = Event::new() {
            unsafe {
                type RegisterAdaptersChanged =
                    unsafe extern "system" fn(*mut c_void, *mut c_void, *mut u32) -> i32;
                type UnregisterAdaptersChanged = unsafe extern "system" fn(*mut c_void, u32) -> i32;
                let register_changed: RegisterAdaptersChanged = vtable(factory7.0, 30);
                let unregister_changed: UnregisterAdaptersChanged = vtable(factory7.0, 31);
                let mut cookie = 0;
                if register_changed(factory7.0, event.0, &mut cookie) >= 0 {
                    let _hr = unregister_changed(factory7.0, cookie);
                }
            }
        }
    }

    let (hr, factory8) = factory.query_interface(&IID_IDXGI_FACTORY8);
    if hr >= 0 {
        unsafe {
            type CreateHwnd1 = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *const SwapChainDesc2,
                *const SwapChainFullscreenDesc,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32;
            type CreateCore1 = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *const SwapChainDesc2,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32;
            type CreateComposition1 = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *const SwapChainDesc2,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32;
            let create_hwnd1: CreateHwnd1 = vtable(factory8.0, 32);
            let create_core1: CreateCore1 = vtable(factory8.0, 33);
            let create_composition1: CreateComposition1 = vtable(factory8.0, 34);
            let desc2 = swapchain_desc2(64, 64, 0);
            let fullscreen = SwapChainFullscreenDesc {
                windowed: 1,
                ..SwapChainFullscreenDesc::default()
            };
            let mut chain = ComPtr::null();
            let _hr = create_hwnd1(
                factory8.0,
                device.0,
                window.0,
                &desc2,
                &fullscreen,
                ptr::null_mut(),
                chain.as_mut_ptr(),
            );
            chain = ComPtr::null();
            let _hr = create_core1(
                factory8.0,
                device.0,
                ptr::null_mut(),
                &desc2,
                ptr::null_mut(),
                chain.as_mut_ptr(),
            );
            chain = ComPtr::null();
            let _hr = create_composition1(
                factory8.0,
                device.0,
                &desc2,
                ptr::null_mut(),
                chain.as_mut_ptr(),
            );
        }
    }
}

#[test]
fn dxgi_factory_media_and_display_control_are_exercised_when_present() {
    let Some(factory) = create_factory2() else {
        skip("IDXGIFactory2 is unavailable");
        return;
    };
    let Some((device, _context)) = create_warp_device() else {
        skip("a D3D11 WARP device is unavailable");
        return;
    };

    let (hr, display) = factory.query_interface(&IID_IDXGI_DISPLAY_CONTROL);
    if hr >= 0 {
        unsafe {
            type IsStereoEnabled = unsafe extern "system" fn(*mut c_void) -> i32;
            type SetStereoEnabled = unsafe extern "system" fn(*mut c_void, i32);
            let is_stereo: IsStereoEnabled = vtable(display.0, 3);
            let set_stereo: SetStereoEnabled = vtable(display.0, 4);
            let enabled = is_stereo(display.0);
            assert!(enabled == 0 || enabled == 1);
            set_stereo(display.0, enabled);
        }
    }

    for iid in [&IID_IDXGI_FACTORY_MEDIA, &IID_IDXGI_FACTORY_MEDIA2] {
        let (hr, media) = factory.query_interface(iid);
        if hr < 0 {
            continue;
        }
        unsafe {
            type CreateMediaSwapChain = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *const SwapChainDesc1,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32;
            type CreateDecodeSwapChain = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *const DecodeSwapChainDesc,
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32;
            let create_media: CreateMediaSwapChain = vtable(media.0, 3);
            let create_decode: CreateDecodeSwapChain = vtable(media.0, 4);
            let desc1 = swapchain_desc1(64, 64, 0);
            let decode_desc = DecodeSwapChainDesc::default();
            let mut out = ComPtr::null();
            let _hr = create_media(
                media.0,
                device.0,
                ptr::null_mut(),
                &desc1,
                ptr::null_mut(),
                out.as_mut_ptr(),
            );
            eprintln!("media swap-chain creation: {_hr:#010x}");
            out = ComPtr::null();
            let mut decode_hr = -1;
            if let Some(surface) = create_composition_surface() {
                let (texture_hr, texture) = create_texture2d_ex(&device, 64, 64, 103, 2, 0x200, 0); // DXGI_FORMAT_NV12
                eprintln!("decode texture creation: {texture_hr:#010x}");
                if texture_hr >= 0 {
                    let (_qi_hr, resource) = texture.query_interface(&IID_IDXGI_RESOURCE);
                    if !resource.is_null() {
                        decode_hr = create_decode(
                            media.0,
                            device.0,
                            surface.0,
                            &decode_desc,
                            resource.0,
                            ptr::null_mut(),
                            out.as_mut_ptr(),
                        );
                    }
                }
            }
            eprintln!("decode swap-chain creation: {decode_hr:#010x}");
            if *iid == IID_IDXGI_FACTORY_MEDIA2 {
                type CreateMediaSwapChain1 = unsafe extern "system" fn(
                    *mut c_void,
                    *mut c_void,
                    *mut c_void,
                    *const SwapChainDesc2,
                    *mut c_void,
                    *mut *mut c_void,
                ) -> i32;
                let create_media1: CreateMediaSwapChain1 = vtable(media.0, 5);
                let desc2 = swapchain_desc2(64, 64, 0);
                out = ComPtr::null();
                let _hr = create_media1(
                    media.0,
                    device.0,
                    ptr::null_mut(),
                    &desc2,
                    ptr::null_mut(),
                    out.as_mut_ptr(),
                );
                eprintln!("media2 swap-chain creation: {_hr:#010x}");
            }
        }
    }
}

#[test]
fn dxgi_adapter_chain_exercises_descriptions_memory_and_notifications() {
    let Some(factory) = create_factory2() else {
        skip("IDXGIFactory2 is unavailable");
        return;
    };
    unsafe {
        type EnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        let enum_adapters1: EnumAdapters1 = vtable(factory.0, 12);
        let mut adapter = ComPtr::null();
        if enum_adapters1(factory.0, 0, adapter.as_mut_ptr()) < 0 || adapter.is_null() {
            skip("no DXGI adapter is available");
            return;
        }

        type EnumOutputs = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        let enum_outputs: EnumOutputs = vtable(adapter.0, 7);
        let mut output = ComPtr::null();
        let _hr = enum_outputs(adapter.0, 0, output.as_mut_ptr());

        type GetDesc = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc) -> i32;
        let get_desc: GetDesc = vtable(adapter.0, 8);
        let mut desc = AdapterDesc::default();
        assert_eq!(get_desc(adapter.0, &mut desc), 0);

        type CheckInterfaceSupport =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut i64) -> i32;
        let check_support: CheckInterfaceSupport = vtable(adapter.0, 9);
        let mut version = 0i64;
        let _hr = check_support(adapter.0, &IID_ID3D11_DEVICE, &mut version);
    }

    // Reacquire through EnumAdapters1 in a scope-friendly owned pointer.
    let adapter = unsafe {
        type EnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        let enum_adapters1: EnumAdapters1 = vtable(factory.0, 12);
        let mut adapter = ComPtr::null();
        assert_eq!(enum_adapters1(factory.0, 0, adapter.as_mut_ptr()), 0);
        adapter
    };

    let (hr, adapter2) = adapter.query_interface(&IID_IDXGI_ADAPTER2);
    if hr >= 0 {
        unsafe {
            type GetDesc2 = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc2) -> i32;
            let get_desc2: GetDesc2 = vtable(adapter2.0, 11);
            let mut desc = AdapterDesc2::default();
            let _hr = get_desc2(adapter2.0, &mut desc);
        }
    }

    let (hr, adapter3) = adapter.query_interface(&IID_IDXGI_ADAPTER3);
    if hr >= 0 {
        unsafe {
            type QueryMemory =
                unsafe extern "system" fn(*mut c_void, u32, i32, *mut QueryVideoMemoryInfo) -> i32;
            type SetReservation = unsafe extern "system" fn(*mut c_void, u32, i32, u64) -> i32;
            let query_memory: QueryMemory = vtable(adapter3.0, 14);
            let set_reservation: SetReservation = vtable(adapter3.0, 15);
            let mut info = QueryVideoMemoryInfo::default();
            if query_memory(adapter3.0, 0, 0, &mut info) >= 0 {
                let _hr = set_reservation(adapter3.0, 0, 0, info.current_reservation);
            }

            if let Some(event) = Event::new() {
                type RegisterEvent =
                    unsafe extern "system" fn(*mut c_void, *mut c_void, *mut u32) -> i32;
                type Unregister = unsafe extern "system" fn(*mut c_void, u32);
                let register_teardown: RegisterEvent = vtable(adapter3.0, 12);
                let unregister_teardown: Unregister = vtable(adapter3.0, 13);
                let register_budget: RegisterEvent = vtable(adapter3.0, 16);
                let unregister_budget: Unregister = vtable(adapter3.0, 17);
                let mut cookie = 0;
                if register_teardown(adapter3.0, event.0, &mut cookie) >= 0 {
                    unregister_teardown(adapter3.0, cookie);
                }
                cookie = 0;
                if register_budget(adapter3.0, event.0, &mut cookie) >= 0 {
                    unregister_budget(adapter3.0, cookie);
                }
            }
        }
    }

    let (hr, adapter4) = adapter.query_interface(&IID_IDXGI_ADAPTER4);
    if hr >= 0 {
        unsafe {
            type GetDesc3 = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc3) -> i32;
            let get_desc3: GetDesc3 = vtable(adapter4.0, 18);
            let mut desc = AdapterDesc3::default();
            let _hr = get_desc3(adapter4.0, &mut desc);
        }
    }

    let (hr, adapter5) = adapter.query_interface(&IID_IDXGI_ADAPTER5);
    if hr >= 0 {
        unsafe {
            type GetDesc4 = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc4) -> i32;
            type GetHybrid = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
            type SetHybrid = unsafe extern "system" fn(*mut c_void, i32) -> i32;
            let get_desc4: GetDesc4 = vtable(adapter5.0, 19);
            let get_hybrid: GetHybrid = vtable(adapter5.0, 20);
            let set_hybrid: SetHybrid = vtable(adapter5.0, 21);
            let mut desc = AdapterDesc4::default();
            let _hr = get_desc4(adapter5.0, &mut desc);
            let mut mode = 0;
            if get_hybrid(adapter5.0, &mut mode) >= 0 {
                let _hr = set_hybrid(adapter5.0, mode);
            }
        }
    }
}

#[test]
fn dxgi_debug_and_graphics_analysis_interfaces_are_exercised_when_present() {
    let Some(dxgi) = Module::load("dxgi.dll") else {
        skip("dxgi.dll is unavailable");
        return;
    };
    let Some(address) = dxgi.proc(b"DXGIGetDebugInterface1\0") else {
        skip("DXGIGetDebugInterface1 is unavailable");
        return;
    };
    type GetDebug = unsafe extern "system" fn(u32, *const Guid, *mut *mut c_void) -> i32;
    let get_debug: GetDebug = resolve(address);

    let mut debug = ComPtr::null();
    let hr = unsafe { get_debug(0, &IID_IDXGI_DEBUG, debug.as_mut_ptr()) };
    if hr >= 0 {
        unsafe {
            type ReportLiveObjects = unsafe extern "system" fn(*mut c_void, Guid, u32) -> i32;
            let report: ReportLiveObjects = vtable(debug.0, 3);
            let _hr = report(debug.0, DXGI_DEBUG_ALL, 1); // DXGI_DEBUG_RLO_SUMMARY
        }
    }

    let mut debug1 = ComPtr::null();
    let hr = unsafe { get_debug(0, &IID_IDXGI_DEBUG1, debug1.as_mut_ptr()) };
    if hr >= 0 {
        unsafe {
            type Void0 = unsafe extern "system" fn(*mut c_void);
            type Bool0 = unsafe extern "system" fn(*mut c_void) -> i32;
            let enable: Void0 = vtable(debug1.0, 4);
            let disable: Void0 = vtable(debug1.0, 5);
            let enabled: Bool0 = vtable(debug1.0, 6);
            enable(debug1.0);
            let was_enabled = enabled(debug1.0);
            assert!(was_enabled == 0 || was_enabled == 1);
            disable(debug1.0);
        }
    }

    let mut analysis = ComPtr::null();
    let hr = unsafe { get_debug(0, &IID_IDX_GRAPHICS_ANALYSIS, analysis.as_mut_ptr()) };
    if hr >= 0 {
        unsafe {
            type Void0 = unsafe extern "system" fn(*mut c_void);
            let begin: Void0 = vtable(analysis.0, 3);
            let end: Void0 = vtable(analysis.0, 4);
            begin(analysis.0);
            end(analysis.0);
        }
    }
}
