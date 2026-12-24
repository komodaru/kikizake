//! Native smoke coverage for DirectDraw video-port and kernel-mode handles.
//!
//! Modern display drivers commonly expose no video ports and may withhold the
//! kernel interfaces entirely. Those objects are therefore optional, but when
//! Windows exposes one the test invokes every method with bounded buffers and
//! inert capture parameters.

#![cfg(windows)]

mod native {
    pub mod com_vtable;
    pub mod ddraw;
}

use native::ddraw::*;
use std::{ffi::c_void, mem::size_of, ptr};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VideoPortConnect {
    size: u32,
    port_width: u32,
    type_id: [u8; 16],
    flags: u32,
    reserved1: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VideoPortDesc {
    size: u32,
    field_width: u32,
    vbi_width: u32,
    field_height: u32,
    microseconds_per_field: u32,
    max_pixels_per_second: u32,
    video_port_id: u32,
    reserved1: u32,
    connect: VideoPortConnect,
    reserved2: usize,
    reserved3: usize,
}

impl VideoPortDesc {
    fn new() -> Self {
        let mut desc = Self {
            size: size_of::<Self>() as u32,
            field_width: 1,
            vbi_width: 1,
            field_height: 1,
            microseconds_per_field: 16_000,
            max_pixels_per_second: 1,
            ..Self::default()
        };
        desc.connect.size = size_of::<VideoPortConnect>() as u32;
        desc.connect.port_width = 1;
        desc
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VideoPortBandwidth {
    size: u32,
    overlay: u32,
    colorkey: u32,
    y_interpolate: u32,
    y_interp_and_colorkey: u32,
    reserved1: usize,
    reserved2: usize,
}

impl VideoPortBandwidth {
    fn new() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            ..Self::default()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VideoPortStatus {
    size: u32,
    in_use: u32,
    flags: u32,
    reserved1: u32,
    connect: VideoPortConnect,
    reserved2: usize,
    reserved3: usize,
}

impl VideoPortStatus {
    fn new() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            ..Self::default()
        }
    }
}

fn runtime() -> Runtime {
    match Runtime::load() {
        Some(runtime) => runtime,
        None => panic!("ddraw.dll is unavailable"),
    }
}

unsafe fn exercise_kernel(object: &ComPtr) {
    let mut caps = [0u8; 12];
    write_size(&mut caps, 12);
    unsafe {
        vcall1(object.0, 3, caps.as_mut_ptr() as usize); // IDirectDrawKernel::GetCaps
        let mut handle = 0usize;
        let hr = vcall1(object.0, 4, &raw mut handle as usize); // GetKernelHandle
        if hr == 0 && handle != 0 {
            vcall0(object.0, 5); // ReleaseKernelHandle
        }
    }
}

unsafe fn exercise_surface_kernel(object: &ComPtr) {
    unsafe {
        let mut handle = 0usize;
        let hr = vcall1(object.0, 3, &raw mut handle as usize); // GetKernelHandle
        if hr == 0 && handle != 0 {
            vcall0(object.0, 4); // ReleaseKernelHandle
        }
    }
}

unsafe fn exercise_video_port(port: &ComPtr, surface: &ComPtr) {
    let format = DDPixelFormat::rgb32();
    let mut control = DDColorControl::new();
    let mut bandwidth = VideoPortBandwidth::new();
    let mut count = 8u32;
    let mut formats = [DDPixelFormat::default(); 8];
    let mut boolean = 0u32;
    let mut line = 0u32;
    let mut signal = 0u32;
    let info = [0u8; 256];
    unsafe {
        vcall2(port.0, 3, surface.as_usize(), 0); // Flip
        vcall5(
            port.0,
            4,
            &raw const format as usize,
            0,
            0,
            0,
            &raw mut bandwidth as usize,
        );
        vcall1(port.0, 5, &raw mut control as usize); // GetColorControls
        vcall3(
            port.0,
            6,
            &raw mut count as usize,
            formats.as_mut_ptr() as usize,
            0,
        );
        count = 8;
        vcall4(
            port.0,
            7,
            &raw const format as usize,
            &raw mut count as usize,
            formats.as_mut_ptr() as usize,
            0,
        );
        vcall1(port.0, 8, &raw mut boolean as usize); // GetFieldPolarity
        vcall1(port.0, 9, &raw mut line as usize); // GetVideoLine
        vcall1(port.0, 10, &raw mut signal as usize); // GetVideoSignalStatus
        control.flags = 0;
        vcall1(port.0, 11, &raw const control as usize); // SetColorControls
        vcall2(port.0, 12, surface.as_usize(), 3); // SetTargetSurface(video|vbi)
        vcall1(port.0, 13, info.as_ptr() as usize); // StartVideo with a malformed info block
        vcall0(port.0, 14); // StopVideo
        vcall1(port.0, 15, info.as_ptr() as usize); // UpdateVideo with a malformed info block
        vcall3(port.0, 16, 0, 0, 0); // WaitForSync with invalid flags
    }

    if let Some(notify) = unsafe { query(port.0, &IID_IDIRECTDRAWVIDEOPORTNOTIFY) } {
        let mut event: *mut c_void = ptr::null_mut();
        let notification = [0u8; 32];
        unsafe {
            let hr = vcall2(
                notify.0,
                3,
                &raw mut event as usize,
                notification.as_ptr() as usize,
            );
            if hr == 0 && !event.is_null() {
                vcall1(notify.0, 4, event as usize); // ReleaseNotification
            }
        }
    } else {
        eprintln!("skipped: IDirectDrawVideoPortNotify is unavailable");
    }
}

#[test]
fn ddraw_video_port_and_kernel_interfaces_smoke() {
    let runtime = runtime();
    unsafe {
        let Some(dd) = create_directdraw7(&runtime) else {
            eprintln!("skipped: IDirectDraw7 is unavailable");
            return;
        };
        assert_eq!(set_normal_cooperative_level(&dd), 0);
        let Some(surface) = create_surface7(&dd, 8, 8) else {
            panic!("IDirectDraw7::CreateSurface failed in the video-port smoke test");
        };

        if let Some(kernel) = query(dd.0, &IID_IDIRECTDRAWKERNEL) {
            exercise_kernel(&kernel);
        } else {
            eprintln!("skipped: IDirectDrawKernel is unavailable");
        }
        if let Some(surface_kernel) = query(surface.0, &IID_IDIRECTDRAWSURFACEKERNEL) {
            exercise_surface_kernel(&surface_kernel);
        } else {
            eprintln!("skipped: IDirectDrawSurfaceKernel is unavailable");
        }

        let Some(container) = query(dd.0, &IID_IDDVIDEOPORTCONTAINER) else {
            eprintln!("skipped: IDDVideoPortContainer is unavailable");
            return;
        };
        let desc = VideoPortDesc::new();
        let mut raw_port: *mut c_void = ptr::null_mut();
        let port_hr = vcall4(
            container.0,
            3,
            0,
            &raw const desc as usize,
            &raw mut raw_port as usize,
            0,
        );
        let port = ComPtr::from_out(port_hr, raw_port);
        vcall4(
            container.0,
            4,
            0,
            0,
            0,
            cancel_video_enum as *const () as usize,
        );
        let mut connect_count = 0u32;
        let mut connects = [0u8; 256];
        vcall3(
            container.0,
            5,
            0,
            &raw mut connect_count as usize,
            connects.as_mut_ptr() as usize,
        );
        let mut status = VideoPortStatus::new();
        vcall2(container.0, 6, 0, &raw mut status as usize);

        if port.is_null() {
            eprintln!("skipped: no IDirectDrawVideoPort could be created");
        } else {
            exercise_video_port(&port, &surface);
        }
    }
}
