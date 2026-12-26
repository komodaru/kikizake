#![cfg(windows)]

mod native {
    pub mod d3d11_util;
    pub mod directmanipulation;
}

use std::ptr;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::Duration;
use winapi::ctypes::c_void;
use winapi::shared::dxgi::IID_IDXGIDevice;
use winapi::shared::minwindef::BOOL;
use winapi::shared::windef::{HWND, POINT, RECT};
use winapi::shared::winerror::{E_POINTER, HRESULT, S_OK};
use winapi::shared::wtypesbase::CLSCTX_INPROC_SERVER;
use winapi::um::combaseapi::{CoCreateInstance, CoInitializeEx, CoUninitialize};
use winapi::um::d3d11::{D3D11_CREATE_DEVICE_BGRA_SUPPORT, ID3D11Device, ID3D11DeviceContext};
use winapi::um::objbase::COINIT_MULTITHREADED;
use winapi::um::winuser::{
    MSG, SendMessageW, WM_MOUSEWHEEL, WM_POINTERDOWN, WM_POINTERUP, WM_POINTERUPDATE,
};

use native::d3d11_util::{Com, create_device_type_flags, vtable};
use native::directmanipulation as dm;

static INPUT_TEST_LOCK: Mutex<()> = Mutex::new(());
const D3D_DRIVER_TYPE_HARDWARE: i32 = 1;
const D3D_DRIVER_TYPE_WARP: i32 = 5;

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

struct HitTestThread {
    window: HWND,
    stop: Option<mpsc::Sender<()>>,
    handle: Option<thread::JoinHandle<bool>>,
}

impl Drop for HitTestThread {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn start_hit_test_window() -> Option<HitTestThread> {
    let (ready_tx, ready_rx) = mpsc::channel();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let handle = thread::spawn(move || {
        let window = dm::TestWindow::create(32, 32);
        let window_handle = window
            .as_ref()
            .map_or(0usize, |window| window.hwnd() as usize);
        let _ = ready_tx.send(window_handle);
        if window_handle == 0 {
            return false;
        }
        while stop_rx.try_recv().is_err() {
            dm::pump_messages(10);
        }
        drop(window);
        true
    });
    let window = ready_rx.recv_timeout(Duration::from_secs(2)).ok()?;
    if window == 0 {
        return None;
    }
    Some(HitTestThread {
        window: window as HWND,
        stop: Some(stop_tx),
        handle: Some(handle),
    })
}

#[allow(dead_code)]
struct DcompTree {
    device: Com<c_void>,
    target: Com<c_void>,
    root_visual: Com<c_void>,
}

impl DcompTree {
    unsafe fn create_child_visual(&self) -> Option<Com<c_void>> {
        unsafe {
            type CreateVisual = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
            type AddVisual =
                unsafe extern "system" fn(*mut c_void, *mut c_void, i32, *mut c_void) -> HRESULT;
            type Commit = unsafe extern "system" fn(*mut c_void) -> HRESULT;
            let create_visual: CreateVisual = vtable(self.device.0, 7);
            let mut child = Com::null();
            if create_visual(self.device.0, child.as_mut_ptr()) < 0 || child.is_null() {
                return None;
            }
            let add_visual: AddVisual = vtable(self.root_visual.0, 16);
            if add_visual(self.root_visual.0, child.0, 0, ptr::null_mut()) < 0 {
                return None;
            }
            let commit: Commit = vtable(self.device.0, 3);
            if commit(self.device.0) < 0 {
                return None;
            }
            Some(child)
        }
    }
}

#[allow(dead_code)]
struct DmCore {
    device: Com<ID3D11Device>,
    context: Com<ID3D11DeviceContext>,
    dxgi_device: Com<c_void>,
    dcomp: DcompTree,
    manager: Com<c_void>,
    update_manager: Com<c_void>,
    compositor: Com<c_void>,
    compositor2: Com<c_void>,
    frameinfo: Com<c_void>,
    window: dm::TestWindow,
}

unsafe fn create_dcomp_tree(dxgi_device: *mut c_void, window: *mut c_void) -> Option<DcompTree> {
    unsafe {
        let create_device = dm::load_dcomposition_create_device()?;
        let mut device = Com::null();
        let hr = create_device(
            dxgi_device,
            &dm::IID_DCOMPOSITION_DEVICE,
            device.as_mut_ptr(),
        );
        if hr < 0 || device.is_null() {
            return None;
        }
        type CreateTarget =
            unsafe extern "system" fn(*mut c_void, *mut c_void, i32, *mut *mut c_void) -> HRESULT;
        type CreateVisual = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
        type ObjectResult = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
        type Commit = unsafe extern "system" fn(*mut c_void) -> HRESULT;
        let create_target: CreateTarget = vtable(device.0, 6);
        let mut target = Com::null();
        if create_target(device.0, window, 1, target.as_mut_ptr()) < 0 || target.is_null() {
            return None;
        }
        let create_visual: CreateVisual = vtable(device.0, 7);
        let mut root_visual = Com::null();
        if create_visual(device.0, root_visual.as_mut_ptr()) < 0 || root_visual.is_null() {
            return None;
        }
        let set_root: ObjectResult = vtable(target.0, 3);
        if set_root(target.0, root_visual.0) < 0 {
            return None;
        }
        let commit: Commit = vtable(device.0, 3);
        if commit(device.0) < 0 {
            return None;
        }
        Some(DcompTree {
            device,
            target,
            root_visual,
        })
    }
}

unsafe fn create_core() -> Option<DmCore> {
    unsafe {
        let window = dm::TestWindow::create(256, 256)?;
        let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
        let (device, context) = create_device_type_flags(D3D_DRIVER_TYPE_HARDWARE, flags)
            .or_else(|| create_device_type_flags(D3D_DRIVER_TYPE_WARP, flags))?;
        let dxgi_device = device.query_guid(&IID_IDXGIDevice)?;
        let dcomp = create_dcomp_tree(dxgi_device.0, window.hwnd().cast())?;

        let mut manager = Com::null();
        let hr = CoCreateInstance(
            &dm::CLSID_DIRECT_MANIPULATION_MANAGER,
            ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &dm::IID_DIRECT_MANIPULATION_MANAGER,
            manager.as_mut_ptr(),
        );
        if hr < 0 || manager.is_null() {
            return None;
        }
        let mut update_manager = Com::null();
        let hr = dm::manager_get_update_manager(
            manager.0,
            &dm::IID_DIRECT_MANIPULATION_UPDATE_MANAGER,
            update_manager.as_mut_ptr(),
        );
        if hr < 0 || update_manager.is_null() {
            return None;
        }
        let mut compositor = Com::null();
        let hr = CoCreateInstance(
            &dm::CLSID_DCOMP_MANIPULATION_COMPOSITOR,
            ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &dm::IID_DIRECT_MANIPULATION_COMPOSITOR,
            compositor.as_mut_ptr(),
        );
        if hr < 0 || compositor.is_null() {
            return None;
        }
        if dm::compositor_set_update_manager(compositor.0, update_manager.0) < 0 {
            return None;
        }
        let frameinfo = dm::query_interface(
            compositor.0,
            &dm::IID_DIRECT_MANIPULATION_FRAME_INFO_PROVIDER,
        );
        if frameinfo.is_null() {
            return None;
        }
        let compositor2 =
            dm::query_interface(compositor.0, &dm::IID_DIRECT_MANIPULATION_COMPOSITOR2);
        Some(DmCore {
            device,
            context,
            dxgi_device,
            dcomp,
            manager,
            update_manager,
            compositor,
            compositor2,
            frameinfo,
            window,
        })
    }
}

unsafe fn create_viewport(core: &DmCore) -> Option<Com<c_void>> {
    unsafe {
        let mut viewport = Com::null();
        let hr = dm::manager_create_viewport(
            core.manager.0,
            core.frameinfo.0,
            core.window.hwnd(),
            &dm::IID_DIRECT_MANIPULATION_VIEWPORT,
            viewport.as_mut_ptr(),
        );
        (hr >= 0 && !viewport.is_null()).then_some(viewport)
    }
}

#[allow(dead_code)]
struct AttachedContent {
    primary: Com<c_void>,
    content: Com<c_void>,
    visual: Com<c_void>,
}

unsafe fn attach_primary_content(
    core: &DmCore,
    viewport: *mut c_void,
    size: i32,
) -> Option<AttachedContent> {
    unsafe {
        let mut primary = Com::null();
        let hr = dm::viewport_get_primary_content(
            viewport,
            &dm::IID_DIRECT_MANIPULATION_PRIMARY_CONTENT,
            primary.as_mut_ptr(),
        );
        if hr < 0 || primary.is_null() {
            return None;
        }
        let content = dm::query_interface(primary.0, &dm::IID_DIRECT_MANIPULATION_CONTENT);
        if content.is_null() {
            return None;
        }
        let rect = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        if dm::content_set_content_rect(content.0, &raw const rect) < 0 {
            return None;
        }
        let visual = core.dcomp.create_child_visual()?;
        let hr = dm::compositor_add_content(
            core.compositor.0,
            content.0,
            core.dcomp.device.0,
            core.dcomp.root_visual.0,
            visual.0,
        );
        if hr < 0 {
            return None;
        }
        Some(AttachedContent {
            primary,
            content,
            visual,
        })
    }
}

fn assert_hr_success(hr: HRESULT, name: &str) {
    assert!(hr >= 0, "{name} failed with hr={hr:#x}");
}

fn make_lparam(x: i32, y: i32) -> isize {
    (((x as u16) as usize) | (((y as u16) as usize) << 16)) as isize
}

fn wheel_message(window: HWND, x: i32, y: i32, delta: i16) -> MSG {
    let mut message: MSG = unsafe { std::mem::zeroed() };
    message.hwnd = window;
    message.message = WM_MOUSEWHEEL;
    message.wParam = ((delta as u16) as usize) << 16;
    message.lParam = make_lparam(x, y);
    message.pt = POINT { x, y };
    message
}

unsafe fn exercise_configuration_surface(core: &DmCore) {
    unsafe {
        let Some(viewport) = create_viewport(core) else {
            return;
        };
        let rect = RECT {
            left: 0,
            top: 0,
            right: 256,
            bottom: 256,
        };
        let _ = dm::viewport_set_viewport_rect(viewport.0, &raw const rect);
        let identity = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0];
        let _ = dm::viewport_set_viewport_options(
            viewport.0,
            dm::VIEWPORT_OPTIONS_MANUALUPDATE
                | dm::VIEWPORT_OPTIONS_INPUT
                | dm::VIEWPORT_OPTIONS_EXPLICITHITTEST
                | dm::VIEWPORT_OPTIONS_DISABLEPIXELSNAPPING,
        );
        let _ = dm::viewport_add_configuration(
            viewport.0,
            dm::CONFIGURATION_INTERACTION
                | dm::CONFIGURATION_TRANSLATION_X
                | dm::CONFIGURATION_RAILS_X,
        );
        let _ = dm::viewport_remove_configuration(viewport.0, dm::CONFIGURATION_TRANSLATION_X);
        let _ = dm::viewport_activate_configuration(
            viewport.0,
            dm::CONFIGURATION_INTERACTION
                | dm::CONFIGURATION_TRANSLATION_Y
                | dm::CONFIGURATION_RAILS_Y,
        );
        let _ = dm::viewport_set_manual_gesture(
            viewport.0,
            dm::GESTURE_CROSS_SLIDE_HORIZONTAL | dm::GESTURE_PINCH_ZOOM,
        );
        let _ = dm::viewport_set_chaining(viewport.0, dm::MOTION_ALL);
        let _ = dm::viewport_set_input_mode(viewport.0, dm::INPUT_MODE_MANUAL);
        let _ = dm::viewport_set_update_mode(viewport.0, dm::INPUT_MODE_MANUAL);
        let _ = dm::viewport_set_viewport_transform(viewport.0, identity.as_ptr(), 6);
        let _ = dm::viewport_sync_display_transform(viewport.0, identity.as_ptr(), 6);
        let _ = dm::viewport_zoom_to_rect(viewport.0, 32.0, 32.0, 224.0, 224.0, 0);
        let _ = dm::viewport_release_all_contacts(viewport.0);
        let _ = dm::viewport_stop(viewport.0);
        let _ = dm::viewport_disable(viewport.0);
        let _ = dm::viewport_abandon(viewport.0);
    }
}

unsafe fn exercise_secondary_contents(core: &DmCore, viewport: *mut c_void) {
    unsafe {
        for clsid in [
            dm::CLSID_HORIZONTAL_INDICATOR_CONTENT,
            dm::CLSID_VERTICAL_INDICATOR_CONTENT,
            dm::CLSID_VIRTUAL_VIEWPORT_CONTENT,
        ] {
            let mut content = Com::null();
            let hr = dm::manager_create_content(
                core.manager.0,
                core.frameinfo.0,
                &clsid,
                &dm::IID_DIRECT_MANIPULATION_CONTENT,
                content.as_mut_ptr(),
            );
            if hr >= 0 && !content.is_null() {
                let add_hr = dm::viewport_add_content(viewport, content.0);
                let remove_hr = dm::viewport_remove_content(viewport, content.0);
                println!("secondary content add={add_hr:#x} remove={remove_hr:#x}");
            }
        }
    }
}

unsafe fn drive_mousewheel_manipulation(
    core: &DmCore,
    viewport: *mut c_void,
    rounds: usize,
) -> bool {
    unsafe {
        let mut moved = false;
        for round in 0..rounds {
            let set_hr = dm::viewport_set_contact(viewport, dm::DIRECTMANIPULATION_MOUSEFOCUS);
            if set_hr < 0 {
                println!("wheel SetContact hr={set_hr:#x}");
                return false;
            }
            let delta = if round == 1 { -120 } else { 120 };
            let message = wheel_message(core.window.hwnd(), 64, 64, delta);
            let mut handled: BOOL = 0;
            let process_hr =
                dm::manager_process_input(core.manager.0, &raw const message, &raw mut handled);
            if process_hr < 0 || handled == 0 {
                println!("wheel ProcessInput hr={process_hr:#x} handled={handled}");
                return false;
            }
            let release_hr =
                dm::viewport_release_contact(viewport, dm::DIRECTMANIPULATION_MOUSEFOCUS);
            if release_hr < 0 {
                println!("wheel ReleaseContact hr={release_hr:#x}");
                return false;
            }
            for index in 0..8 {
                let update_hr = dm::update_manager_update(core.update_manager.0, core.frameinfo.0);
                if index == 0 && update_hr < 0 {
                    println!("manual Update hr={update_hr:#x}");
                }
                dm::pump_messages(25);
            }
            moved = true;
        }
        moved
    }
}

#[test]
fn directmanipulation_manager_viewport_content_and_input_execute() {
    let _locked = INPUT_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(_com) = ComInit::new() else {
        panic!("COM initialization failed");
    };
    unsafe {
        let Some(core) = create_core() else {
            panic!("DirectManipulation compositor setup failed");
        };
        exercise_configuration_surface(&core);

        let Some(viewport) = create_viewport(&core) else {
            panic!("CreateViewport failed");
        };
        let viewport_rect = RECT {
            left: 0,
            top: 0,
            right: 256,
            bottom: 256,
        };
        assert_hr_success(
            dm::viewport_set_viewport_rect(viewport.0, &raw const viewport_rect),
            "SetViewportRect",
        );
        let mut actual_viewport_rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert_hr_success(
            dm::viewport_get_viewport_rect(viewport.0, &raw mut actual_viewport_rect),
            "GetViewportRect",
        );
        assert_eq!(
            (
                actual_viewport_rect.left,
                actual_viewport_rect.top,
                actual_viewport_rect.right,
                actual_viewport_rect.bottom,
            ),
            (0, 0, 256, 256)
        );
        let configuration = dm::CONFIGURATION_INTERACTION
            | dm::CONFIGURATION_TRANSLATION_X
            | dm::CONFIGURATION_TRANSLATION_Y
            | dm::CONFIGURATION_SCALING
            | dm::CONFIGURATION_TRANSLATION_INERTIA
            | dm::CONFIGURATION_SCALING_INERTIA;
        assert_hr_success(
            dm::viewport_activate_configuration(viewport.0, configuration),
            "ActivateConfiguration",
        );
        let handler = dm::new_event_handler();
        let mut event_cookie = 0u32;
        assert_hr_success(
            dm::viewport_add_event_handler(
                viewport.0,
                core.window.hwnd(),
                handler.cast(),
                &raw mut event_cookie,
            ),
            "AddEventHandler",
        );
        assert_ne!(event_cookie, 0);
        assert_hr_success(
            dm::manager_activate(core.manager.0, core.window.hwnd()),
            "manager Activate",
        );
        let hit_test_thread = start_hit_test_window();
        let hit_test_window = hit_test_thread
            .as_ref()
            .map_or(ptr::null_mut(), |thread| thread.window);
        let hit_hr = dm::manager_register_hit_test_target(
            core.manager.0,
            core.window.hwnd(),
            hit_test_window,
            dm::HITTEST_TYPE_AUTO_SYNCHRONOUS,
        );
        println!("RegisterHitTestTarget hr={hit_hr:#x} threaded-window={hit_test_window:p}");
        assert!(hit_hr >= 0, "RegisterHitTestTarget hr={hit_hr:#x}");

        let Some(attached) = attach_primary_content(&core, viewport.0, 512) else {
            panic!("attaching primary content to the manipulation compositor failed");
        };
        let snap_points = [0.0f32, 40.0, 80.0, 120.0];
        let snap_interval_hr =
            dm::primary_set_snap_interval(attached.primary.0, dm::MOTION_TRANSLATEX, 40.0, 0.0);
        let snap_points_hr = dm::primary_set_snap_points(
            attached.primary.0,
            dm::MOTION_TRANSLATEX,
            snap_points.as_ptr(),
            4,
        );
        let snap_type_hr = dm::primary_set_snap_type(
            attached.primary.0,
            dm::MOTION_TRANSLATEX,
            dm::SNAPPOINT_OPTIONAL,
        );
        let snap_coordinate_hr = dm::primary_set_snap_coordinate(
            attached.primary.0,
            dm::MOTION_TRANSLATEX,
            dm::COORDINATE_ORIGIN,
            0.0,
        );
        let zoom_hr = dm::primary_set_zoom_boundaries(attached.primary.0, 0.5, 2.0);
        let horizontal_hr = dm::primary_set_horizontal_alignment(
            attached.primary.0,
            dm::HORIZONTAL_ALIGNMENT_CENTER,
        );
        let vertical_hr =
            dm::primary_set_vertical_alignment(attached.primary.0, dm::VERTICAL_ALIGNMENT_CENTER);
        println!(
            "primary configuration snap-interval={snap_interval_hr:#x} snap-points={snap_points_hr:#x} snap-type={snap_type_hr:#x} snap-coordinate={snap_coordinate_hr:#x} zoom={zoom_hr:#x} horizontal={horizontal_hr:#x} vertical={vertical_hr:#x}"
        );

        assert_hr_success(dm::viewport_enable(viewport.0), "viewport Enable");
        assert_hr_success(dm::compositor_flush(core.compositor.0), "compositor Flush");
        dm::pump_messages(100);

        let mut frame_time = 0u64;
        let mut process_time = 0u64;
        let mut composition_time = 0u64;
        let frame_hr = dm::frame_info_get_next_frame_info(
            core.frameinfo.0,
            &raw mut frame_time,
            &raw mut process_time,
            &raw mut composition_time,
        );
        println!("frameinfo hr={frame_hr:#x} times={frame_time}/{process_time}/{composition_time}");
        assert!(frame_hr >= 0, "GetNextFrameInfo hr={frame_hr:#x}");

        let mut status = 0;
        assert_hr_success(
            dm::viewport_get_status(viewport.0, &raw mut status),
            "viewport GetStatus",
        );
        assert_ne!(status, 0, "viewport should have left BUILDING");

        assert_hr_success(
            dm::viewport_set_tag(viewport.0, ptr::null_mut(), 88),
            "viewport SetTag",
        );
        let mut viewport_tag_object: *mut c_void = ptr::null_mut();
        let mut viewport_tag = 0u32;
        assert_hr_success(
            dm::viewport_get_tag(
                viewport.0,
                &dm::IID_IUNKNOWN,
                &raw mut viewport_tag_object,
                &raw mut viewport_tag,
            ),
            "viewport GetTag",
        );
        assert_eq!(viewport_tag, 88);
        assert!(viewport_tag_object.is_null());

        assert_hr_success(
            dm::content_set_tag(attached.content.0, ptr::null_mut(), 77),
            "content SetTag",
        );
        let mut content_tag_object: *mut c_void = ptr::null_mut();
        let mut content_tag = 0u32;
        assert_hr_success(
            dm::content_get_tag(
                attached.content.0,
                &dm::IID_IUNKNOWN,
                &raw mut content_tag_object,
                &raw mut content_tag,
            ),
            "content GetTag",
        );
        assert_eq!(content_tag, 77);
        assert!(content_tag_object.is_null());

        let mut content_rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert_hr_success(
            dm::content_get_content_rect(attached.content.0, &raw mut content_rect),
            "GetContentRect",
        );
        assert_eq!((content_rect.right, content_rect.bottom), (512, 512));

        let mut content_viewport = Com::null();
        assert_hr_success(
            dm::content_get_viewport(
                attached.content.0,
                &dm::IID_DIRECT_MANIPULATION_VIEWPORT,
                content_viewport.as_mut_ptr(),
            ),
            "content GetViewport",
        );
        assert!(!content_viewport.is_null());

        assert!(
            drive_mousewheel_manipulation(&core, viewport.0, 3),
            "mouse-wheel manipulation did not reach DirectManipulation"
        );

        let mut transform = [0.0f32; 6];
        assert_hr_success(
            dm::content_get_content_transform(attached.content.0, transform.as_mut_ptr(), 6),
            "GetContentTransform",
        );
        println!("content transform after wheel: {transform:?}");
        assert!(
            transform[4] != 0.0 || transform[5] != 0.0,
            "wheel manipulation should move the content transform"
        );
        let mut output_transform = [0.0f32; 6];
        assert_hr_success(
            dm::content_get_output_transform(attached.content.0, output_transform.as_mut_ptr(), 6),
            "GetOutputTransform",
        );
        let mut inertia_end = [0.0f32; 6];
        let inertia_hr =
            dm::primary_get_inertia_end_transform(attached.primary.0, inertia_end.as_mut_ptr(), 6);
        let mut center_x = 0.0f32;
        let mut center_y = 0.0f32;
        let center_hr =
            dm::primary_get_center_point(attached.primary.0, &raw mut center_x, &raw mut center_y);
        println!(
            "inertia-end hr={inertia_hr:#x} matrix={inertia_end:?} center hr={center_hr:#x} point=({center_x},{center_y})"
        );

        let events = &*handler;
        let status_changes = events.status_changes.load(Ordering::SeqCst);
        let viewport_updates = events.viewport_updates.load(Ordering::SeqCst);
        let content_updates = events.content_updates.load(Ordering::SeqCst);
        let interaction_calls = events.interaction_calls.load(Ordering::SeqCst);
        println!(
            "event counts status={status_changes} viewport={viewport_updates} content={content_updates} interaction={interaction_calls}"
        );
        assert!(status_changes > 0, "OnViewportStatusChanged did not fire");
        assert!(viewport_updates > 0, "OnViewportUpdated did not fire");
        assert!(content_updates > 0, "OnContentUpdated did not fire");
        assert!(interaction_calls > 0, "OnInteraction did not fire");

        let identity = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0];
        let sync_content_hr =
            dm::content_sync_content_transform(attached.content.0, identity.as_ptr(), 6);
        let sync_display_hr = dm::viewport_sync_display_transform(viewport.0, identity.as_ptr(), 6);
        let set_viewport_transform_hr =
            dm::viewport_set_viewport_transform(viewport.0, identity.as_ptr(), 6);
        let zoom_hr = dm::viewport_zoom_to_rect(viewport.0, 32.0, 32.0, 224.0, 224.0, 0);
        let release_all_hr = dm::viewport_release_all_contacts(viewport.0);
        println!(
            "post-input sync-content={sync_content_hr:#x} sync-display={sync_display_hr:#x} set-transform={set_viewport_transform_hr:#x} zoom={zoom_hr:#x} release-all={release_all_hr:#x}"
        );

        if hit_hr >= 0 {
            let unregister_hit_hr = dm::manager_register_hit_test_target(
                core.manager.0,
                core.window.hwnd(),
                ptr::null_mut(),
                dm::HITTEST_TYPE_AUTO_SYNCHRONOUS,
            );
            println!("UnregisterHitTestTarget hr={unregister_hit_hr:#x}");
        }
        assert_hr_success(dm::viewport_stop(viewport.0), "viewport Stop");
        assert_hr_success(
            dm::viewport_remove_event_handler(viewport.0, event_cookie),
            "RemoveEventHandler",
        );
        assert_hr_success(dm::viewport_disable(viewport.0), "viewport Disable");
        assert_hr_success(
            dm::compositor_remove_content(core.compositor.0, attached.content.0),
            "compositor RemoveContent",
        );
        assert_hr_success(
            dm::manager_deactivate(core.manager.0, core.window.hwnd()),
            "manager Deactivate",
        );
        assert_hr_success(dm::viewport_abandon(viewport.0), "viewport Abandon");
        dm::pump_messages(100);
    }
}

unsafe fn run_synthetic_contact(
    state: &dm::WindowInputState,
    window: HWND,
    x: i32,
    y: i32,
) -> bool {
    unsafe {
        let downs_before = state.pointer_downs.get();
        let ups_before = state.pointer_ups.get();
        let pointer_id = (300 + state.pointer_downs.get()) as usize;
        SendMessageW(window, WM_POINTERDOWN, pointer_id, make_lparam(x, y));
        for step in 1..=4 {
            SendMessageW(
                window,
                WM_POINTERUPDATE,
                pointer_id,
                make_lparam(x + step, y),
            );
        }
        SendMessageW(window, WM_POINTERUP, pointer_id, make_lparam(x + 4, y));
        dm::pump_messages(100);
        state.pointer_downs.get() > downs_before && state.pointer_ups.get() > ups_before
    }
}

fn reset_input_results(state: &dm::WindowInputState) {
    state.defer_hr.set(E_POINTER);
    state.set_contact_hr.set(E_POINTER);
    state.cancel_contact_hr.set(E_POINTER);
    state.cancel_deferral_hr.set(E_POINTER);
    state.release_contact_hr.set(E_POINTER);
}

fn run_touch_contact(
    state: &dm::WindowInputState,
    x: i32,
    y: i32,
    stationary_steps: usize,
    drag_steps: usize,
    drag_dx: i32,
    drag_dy: i32,
) -> bool {
    let downs_before = state.pointer_downs.get();
    let ups_before = state.pointer_ups.get();
    let mut contact = dm::touch_contact(x, y, 0);
    let down_injected = dm::inject_touch_down(&mut contact, x, y);
    println!("touch down inject={down_injected} at {x},{y}");
    if !down_injected {
        return false;
    }
    for _ in 0..stationary_steps {
        dm::inject_touch_update(&mut contact, x, y);
        dm::pump_messages(30);
    }
    for step in 0..drag_steps {
        let nx = x + drag_dx * (step as i32 + 1) / drag_steps as i32;
        let ny = y + drag_dy * (step as i32 + 1) / drag_steps as i32;
        dm::inject_touch_update(&mut contact, nx, ny);
        dm::pump_messages(30);
    }
    let end_x = x + drag_dx;
    let end_y = y + drag_dy;
    let up_injected = dm::inject_touch_up(&mut contact, end_x, end_y);
    println!(
        "touch up inject={up_injected} counts before={downs_before}/{ups_before} now={}/{}/{}",
        state.pointer_downs.get(),
        state.pointer_updates.get(),
        state.pointer_ups.get()
    );
    if !up_injected {
        return false;
    }
    dm::pump_messages(700);
    println!(
        "touch final counts downs={} updates={} ups={}",
        state.pointer_downs.get(),
        state.pointer_updates.get(),
        state.pointer_ups.get()
    );
    state.pointer_downs.get() > downs_before && state.pointer_ups.get() > ups_before
}

#[test]
fn directmanipulation_behaviors_deferrals_and_update_callbacks_execute() {
    let _locked = INPUT_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(_com) = ComInit::new() else {
        panic!("COM initialization failed");
    };
    unsafe {
        let Some(core) = create_core() else {
            panic!("DirectManipulation compositor setup failed");
        };
        let manager2 = dm::query_interface(core.manager.0, &dm::IID_DIRECT_MANIPULATION_MANAGER2);
        let manager3 = dm::query_interface(core.manager.0, &dm::IID_DIRECT_MANIPULATION_MANAGER3);
        assert!(!manager2.is_null(), "IDirectManipulationManager2 missing");
        assert!(!manager3.is_null(), "IDirectManipulationManager3 missing");
        let mut defer_service = Com::null();
        assert_hr_success(
            dm::manager3_get_service(
                manager3.0,
                &dm::CLSID_DEFER_CONTACT_SERVICE,
                &dm::IID_DIRECT_MANIPULATION_DEFER_CONTACT_SERVICE,
                defer_service.as_mut_ptr(),
            ),
            "manager3 GetService",
        );
        assert!(!defer_service.is_null());

        assert_hr_success(
            dm::manager_activate(core.manager.0, core.window.hwnd()),
            "manager Activate",
        );
        let Some(defer_viewport) = create_viewport(&core) else {
            panic!("CreateViewport for deferral input failed");
        };
        let rect = RECT {
            left: 0,
            top: 0,
            right: 256,
            bottom: 256,
        };
        assert_hr_success(
            dm::viewport_set_viewport_rect(defer_viewport.0, &raw const rect),
            "defer viewport SetViewportRect",
        );
        assert_hr_success(
            dm::viewport_activate_configuration(
                defer_viewport.0,
                dm::CONFIGURATION_INTERACTION
                    | dm::CONFIGURATION_TRANSLATION_X
                    | dm::CONFIGURATION_TRANSLATION_Y
                    | dm::CONFIGURATION_TRANSLATION_INERTIA,
            ),
            "defer viewport ActivateConfiguration",
        );
        assert_hr_success(
            dm::viewport_enable(defer_viewport.0),
            "defer viewport Enable",
        );

        let update_handler = dm::new_update_handler();
        let Some(wait_event) = dm::OwnedEvent::create_auto_reset() else {
            panic!("CreateEventW failed");
        };
        let mut wait_cookie = 0u32;
        assert_hr_success(
            dm::update_manager_register_wait_handle_callback(
                core.update_manager.0,
                wait_event.handle(),
                update_handler.cast(),
                &raw mut wait_cookie,
            ),
            "RegisterWaitHandleCallback",
        );
        assert_ne!(wait_cookie, 0);
        assert!(wait_event.set());
        for _ in 0..40 {
            dm::pump_messages(25);
            if (*update_handler).updates.load(Ordering::SeqCst) > 0 {
                break;
            }
        }
        assert!(
            (*update_handler).updates.load(Ordering::SeqCst) > 0,
            "the wait-handle update handler was not invoked"
        );
        assert_hr_success(
            dm::update_manager_unregister_wait_handle_callback(core.update_manager.0, wait_cookie),
            "UnregisterWaitHandleCallback",
        );

        let state = Box::leak(Box::new(dm::WindowInputState::new()));
        state.defer_service.set(defer_service.0 as usize);
        state.viewport.set(defer_viewport.0 as usize);
        core.window.set_input_state(state);
        assert!(
            dm::initialize_touch_injection(),
            "InitializeTouchInjection failed"
        );
        let Some(window_rect) = core.window.rect() else {
            panic!("GetWindowRect failed");
        };
        let center_x = (window_rect.left + window_rect.right) / 2;
        let center_y = (window_rect.top + window_rect.bottom) / 2;

        for mode in [
            dm::WINDOW_INPUT_DEFER_THEN_COMMIT,
            dm::WINDOW_INPUT_DEFER_THEN_CANCEL_CONTACT,
            dm::WINDOW_INPUT_DEFER_THEN_CANCEL_ONLY,
        ] {
            reset_input_results(state);
            state.mode.set(mode);
            let real_delivery = run_touch_contact(state, center_x, center_y, 4, 1, 0, 0);
            if !real_delivery {
                println!(
                    "touch injection mode {mode} did not reach the test window; using direct window messages for the deferral calls"
                );
                assert!(
                    run_synthetic_contact(state, core.window.hwnd(), center_x, center_y),
                    "synthetic contact mode {mode} did not reach the window procedure"
                );
            }
            println!(
                "defer mode {mode} real={real_delivery} defer={:#x} set={:#x} cancel-contact={:#x} cancel-deferral={:#x} release={:#x}",
                state.defer_hr.get(),
                state.set_contact_hr.get(),
                state.cancel_contact_hr.get(),
                state.cancel_deferral_hr.get(),
                state.release_contact_hr.get(),
            );
            if real_delivery {
                assert_eq!(state.defer_hr.get(), S_OK, "DeferContact mode {mode}");
                assert_eq!(
                    state.cancel_deferral_hr.get(),
                    S_OK,
                    "CancelDeferral mode {mode}"
                );
                if mode == dm::WINDOW_INPUT_DEFER_THEN_COMMIT {
                    assert_eq!(state.set_contact_hr.get(), S_OK, "SetContact commit mode");
                    assert_eq!(
                        state.release_contact_hr.get(),
                        S_OK,
                        "ReleaseContact commit mode"
                    );
                } else if mode == dm::WINDOW_INPUT_DEFER_THEN_CANCEL_CONTACT {
                    assert_eq!(state.set_contact_hr.get(), S_OK, "SetContact cancel mode");
                    assert_eq!(
                        state.cancel_contact_hr.get(),
                        S_OK,
                        "CancelContact cancel mode"
                    );
                } else {
                    assert_eq!(
                        state.cancel_contact_hr.get(),
                        S_OK,
                        "CancelContact cancel-only mode"
                    );
                }
            } else {
                assert_ne!(
                    state.defer_hr.get(),
                    E_POINTER,
                    "DeferContact was not invoked in mode {mode}"
                );
                assert_ne!(
                    state.cancel_deferral_hr.get(),
                    E_POINTER,
                    "CancelDeferral was not invoked in mode {mode}"
                );
                if mode == dm::WINDOW_INPUT_DEFER_THEN_COMMIT {
                    assert_ne!(
                        state.set_contact_hr.get(),
                        E_POINTER,
                        "SetContact was not invoked in commit mode"
                    );
                    assert_ne!(
                        state.release_contact_hr.get(),
                        E_POINTER,
                        "ReleaseContact was not invoked in commit mode"
                    );
                } else if mode == dm::WINDOW_INPUT_DEFER_THEN_CANCEL_CONTACT {
                    assert_ne!(
                        state.set_contact_hr.get(),
                        E_POINTER,
                        "SetContact was not invoked in cancel mode"
                    );
                    assert_ne!(
                        state.cancel_contact_hr.get(),
                        E_POINTER,
                        "CancelContact was not invoked in cancel mode"
                    );
                } else {
                    assert_ne!(
                        state.cancel_contact_hr.get(),
                        E_POINTER,
                        "CancelContact was not invoked in cancel-only mode"
                    );
                }
            }
        }
        state.mode.set(dm::WINDOW_INPUT_NONE);
        exercise_secondary_contents(&core, defer_viewport.0);

        let Some(drag_viewport) = create_viewport(&core) else {
            panic!("CreateViewport for drag-drop behavior failed");
        };
        let drag_viewport2 =
            dm::query_interface(drag_viewport.0, &dm::IID_DIRECT_MANIPULATION_VIEWPORT2);
        assert!(
            !drag_viewport2.is_null(),
            "IDirectManipulationViewport2 missing"
        );
        let drag_handler = dm::new_event_handler();
        let mut drag_event_cookie = 0u32;
        assert_hr_success(
            dm::viewport_add_event_handler(
                drag_viewport.0,
                core.window.hwnd(),
                drag_handler.cast(),
                &raw mut drag_event_cookie,
            ),
            "drag viewport AddEventHandler",
        );
        assert_hr_success(
            dm::viewport_set_viewport_rect(drag_viewport.0, &raw const rect),
            "drag viewport SetViewportRect",
        );
        let mut drag_behavior = Com::null();
        assert_hr_success(
            dm::manager2_create_behavior(
                manager2.0,
                &dm::CLSID_DRAG_DROP_CONFIGURATION_BEHAVIOR,
                &dm::IID_DIRECT_MANIPULATION_DRAG_DROP_BEHAVIOR,
                drag_behavior.as_mut_ptr(),
            ),
            "CreateBehavior drag-drop",
        );
        let pre_attach_hr = dm::drag_drop_behavior_set_configuration(
            drag_behavior.0,
            dm::DRAG_DROP_CONFIGURATION_SELECT_DRAG | dm::DRAG_DROP_CONFIGURATION_HORIZONTAL,
        );
        let mut drag_behavior_cookie = 0u32;
        assert_hr_success(
            dm::viewport2_add_behavior(
                drag_viewport2.0,
                drag_behavior.0,
                &raw mut drag_behavior_cookie,
            ),
            "drag AddBehavior",
        );
        assert_ne!(drag_behavior_cookie, 0);
        assert_hr_success(
            dm::drag_drop_behavior_set_configuration(
                drag_behavior.0,
                dm::DRAG_DROP_CONFIGURATION_SELECT_DRAG | dm::DRAG_DROP_CONFIGURATION_HORIZONTAL,
            ),
            "drag SetConfiguration",
        );
        let mut drag_status = -1;
        assert_hr_success(
            dm::drag_drop_behavior_get_status(drag_behavior.0, &raw mut drag_status),
            "drag GetStatus",
        );
        println!("drag behavior pre-attach={pre_attach_hr:#x} initial-status={drag_status}");

        let drag_attached = attach_primary_content(&core, drag_viewport.0, 512);
        if drag_attached.is_some() {
            assert_hr_success(
                dm::compositor_flush(core.compositor.0),
                "drag compositor Flush",
            );
        } else {
            println!("drag primary content attachment was not available");
        }
        assert_hr_success(dm::viewport_enable(drag_viewport.0), "drag viewport Enable");
        reset_input_results(state);
        state.viewport.set(drag_viewport.0 as usize);
        state.mode.set(dm::WINDOW_INPUT_DEFER_COMMIT_KEEP_CONTACT);
        for (dx, dy) in [(96, 0), (0, 96)] {
            reset_input_results(state);
            let reached = run_touch_contact(state, center_x, center_y, 5, 10, dx, dy);
            if !reached {
                let synthetic =
                    run_synthetic_contact(state, core.window.hwnd(), center_x, center_y);
                println!("drag gesture fell back to direct window messages: {synthetic}");
            }
            let mut after_status = -1;
            let status_hr =
                dm::drag_drop_behavior_get_status(drag_behavior.0, &raw mut after_status);
            println!(
                "drag gesture dx={dx} dy={dy} reached={reached} set-contact={:#x} cancel-deferral={:#x} release={:#x} status-hr={status_hr:#x} status={after_status} callbacks={}",
                state.set_contact_hr.get(),
                state.cancel_deferral_hr.get(),
                state.release_contact_hr.get(),
                (*drag_handler).dragdrop_calls.load(Ordering::SeqCst),
            );
        }
        assert_hr_success(
            dm::viewport2_remove_behavior(drag_viewport2.0, drag_behavior_cookie),
            "drag RemoveBehavior",
        );
        let remove_all_drag_hr = dm::viewport2_remove_all_behaviors(drag_viewport2.0);
        println!("drag RemoveAllBehaviors hr={remove_all_drag_hr:#x}");
        assert_hr_success(
            dm::viewport_remove_event_handler(drag_viewport.0, drag_event_cookie),
            "drag RemoveEventHandler",
        );
        let _ = dm::viewport_disable(drag_viewport.0);
        let _ = dm::viewport_abandon(drag_viewport.0);

        let Some(auto_viewport) = create_viewport(&core) else {
            panic!("CreateViewport for autoscroll behavior failed");
        };
        let auto_viewport2 =
            dm::query_interface(auto_viewport.0, &dm::IID_DIRECT_MANIPULATION_VIEWPORT2);
        assert!(!auto_viewport2.is_null());
        assert_hr_success(
            dm::viewport_set_viewport_rect(auto_viewport.0, &raw const rect),
            "auto viewport SetViewportRect",
        );
        let mut auto_behavior = Com::null();
        assert_hr_success(
            dm::manager2_create_behavior(
                manager2.0,
                &dm::CLSID_AUTO_SCROLL_BEHAVIOR,
                &dm::IID_DIRECT_MANIPULATION_AUTO_SCROLL_BEHAVIOR,
                auto_behavior.as_mut_ptr(),
            ),
            "CreateBehavior autoscroll",
        );
        let mut auto_behavior_cookie = 0u32;
        assert_hr_success(
            dm::viewport2_add_behavior(
                auto_viewport2.0,
                auto_behavior.0,
                &raw mut auto_behavior_cookie,
            ),
            "auto AddBehavior",
        );
        let initial_auto_hr = dm::auto_scroll_behavior_set_configuration(
            auto_behavior.0,
            dm::MOTION_TRANSLATEY,
            dm::AUTOSCROLL_CONFIGURATION_FORWARD,
        );
        let auto_attached = attach_primary_content(&core, auto_viewport.0, 512);
        if auto_attached.is_some() {
            assert_hr_success(
                dm::compositor_flush(core.compositor.0),
                "auto compositor Flush",
            );
        }
        assert_hr_success(dm::viewport_enable(auto_viewport.0), "auto viewport Enable");

        let set_contact_hr =
            dm::viewport_set_contact(auto_viewport.0, dm::DIRECTMANIPULATION_MOUSEFOCUS);
        let wheel = wheel_message(core.window.hwnd(), 64, 64, 120);
        let mut handled = 0;
        let process_hr =
            dm::manager_process_input(core.manager.0, &raw const wheel, &raw mut handled);
        let release_hr =
            dm::viewport_release_contact(auto_viewport.0, dm::DIRECTMANIPULATION_MOUSEFOCUS);
        let forward_auto_hr = dm::auto_scroll_behavior_set_configuration(
            auto_behavior.0,
            dm::MOTION_TRANSLATEY,
            dm::AUTOSCROLL_CONFIGURATION_FORWARD,
        );
        for _ in 0..4 {
            let _ = dm::update_manager_update(core.update_manager.0, core.frameinfo.0);
            dm::pump_messages(25);
        }
        let reverse_auto_hr = dm::auto_scroll_behavior_set_configuration(
            auto_behavior.0,
            dm::MOTION_TRANSLATEY,
            dm::AUTOSCROLL_CONFIGURATION_REVERSE,
        );
        let stop_auto_hr = dm::auto_scroll_behavior_set_configuration(
            auto_behavior.0,
            dm::MOTION_TRANSLATEY,
            dm::AUTOSCROLL_CONFIGURATION_STOP,
        );
        println!(
            "autoscroll initial={initial_auto_hr:#x} input set={set_contact_hr:#x} process={process_hr:#x}/{handled} release={release_hr:#x} forward={forward_auto_hr:#x} reverse={reverse_auto_hr:#x} stop={stop_auto_hr:#x}"
        );
        assert_hr_success(
            dm::viewport2_remove_behavior(auto_viewport2.0, auto_behavior_cookie),
            "auto RemoveBehavior",
        );
        let remove_all_auto_hr = dm::viewport2_remove_all_behaviors(auto_viewport2.0);
        println!("auto RemoveAllBehaviors hr={remove_all_auto_hr:#x}");
        let _ = dm::viewport_disable(auto_viewport.0);
        let _ = dm::viewport_abandon(auto_viewport.0);

        if !core.compositor2.is_null() {
            let Some(cross_viewport) = create_viewport(&core) else {
                panic!("CreateViewport for cross-process chaining failed");
            };
            let mut cross_primary = Com::null();
            assert_hr_success(
                dm::viewport_get_primary_content(
                    cross_viewport.0,
                    &dm::IID_DIRECT_MANIPULATION_PRIMARY_CONTENT,
                    cross_primary.as_mut_ptr(),
                ),
                "cross-process GetPrimaryContent",
            );
            if let Some(cross_visual) = core.dcomp.create_child_visual() {
                let cross_hr = dm::compositor2_add_content_with_cross_process_chaining(
                    core.compositor2.0,
                    cross_primary.0,
                    core.dcomp.device.0,
                    core.dcomp.root_visual.0,
                    cross_visual.0,
                );
                println!("cross-process chaining AddContent hr={cross_hr:#x}");
                let cross_content =
                    dm::query_interface(cross_primary.0, &dm::IID_DIRECT_MANIPULATION_CONTENT);
                if !cross_content.is_null() {
                    let remove_hr =
                        dm::compositor_remove_content(core.compositor.0, cross_content.0);
                    println!("cross-process compositor RemoveContent hr={remove_hr:#x}");
                }
            }
            let _ = dm::viewport_abandon(cross_viewport.0);
        } else {
            println!("IDirectManipulationCompositor2 is not present");
        }

        state.mode.set(dm::WINDOW_INPUT_NONE);
        state.viewport.set(0);
        state.defer_service.set(0);
        let _ = dm::viewport_disable(defer_viewport.0);
        assert_hr_success(
            dm::manager_deactivate(core.manager.0, core.window.hwnd()),
            "manager Deactivate",
        );
        let _ = dm::viewport_abandon(defer_viewport.0);
        dm::pump_messages(100);
    }
}
