//! Native smoke coverage for the classic DirectDraw exports, versioned device
//! interfaces, palettes, clippers, gamma control and color control.
//!
//! The sweep calls every method on valid COM objects where Windows exposes
//! them. Many calls deliberately use inert or invalid arguments; DirectDraw
//! error results are acceptable here because these tests establish the ABI
//! surface, not rendering behavior.

#![cfg(windows)]

mod native {
    pub mod com_vtable;
    pub mod ddraw;
}

use native::ddraw::*;
use std::{ffi::c_void, ptr};

fn runtime() -> Runtime {
    match Runtime::load() {
        Some(runtime) => runtime,
        None => panic!("ddraw.dll is unavailable"),
    }
}

unsafe fn export_or_panic<T: Copy>(runtime: &Runtime, name: &'static [u8]) -> T {
    match unsafe { runtime.symbol::<T>(name) } {
        Some(symbol) => symbol,
        None => panic!(
            "{} export is unavailable",
            String::from_utf8_lossy(&name[..name.len() - 1])
        ),
    }
}

unsafe fn object_or_skip(create: Option<ComPtr>, what: &str) -> Option<ComPtr> {
    if create.is_none() {
        eprintln!("skipped: {what} is unavailable");
    }
    create
}

#[test]
fn ddraw_exports_enumerate_and_create() {
    let runtime = runtime();
    unsafe {
        let enumerate_a: DirectDrawEnumerateA =
            export_or_panic(&runtime, b"DirectDrawEnumerateA\0");
        let enumerate_w: DirectDrawEnumerateW =
            export_or_panic(&runtime, b"DirectDrawEnumerateW\0");
        let enumerate_ex_a: DirectDrawEnumerateExA =
            export_or_panic(&runtime, b"DirectDrawEnumerateExA\0");
        let enumerate_ex_w: DirectDrawEnumerateExW =
            export_or_panic(&runtime, b"DirectDrawEnumerateExW\0");
        // SAFETY: the callbacks cancel after the first device and context may be null.
        enumerate_a(cancel_device_enum, ptr::null_mut());
        enumerate_w(cancel_device_enum, ptr::null_mut());
        enumerate_ex_a(cancel_device_enum_ex, ptr::null_mut(), 0);
        enumerate_ex_w(cancel_device_enum_ex, ptr::null_mut(), 0);

        let create_clipper: DirectDrawCreateClipper =
            export_or_panic(&runtime, b"DirectDrawCreateClipper\0");
        let mut raw_clipper: *mut c_void = ptr::null_mut();
        // SAFETY: raw_clipper is writable and null requests no aggregation.
        let clipper_hr = create_clipper(0, &raw mut raw_clipper, ptr::null_mut());
        assert_eq!(
            clipper_hr, 0,
            "DirectDrawCreateClipper failed: {clipper_hr:#010x}"
        );
        let clipper = ComPtr(raw_clipper);
        assert!(
            !clipper.is_null(),
            "DirectDrawCreateClipper returned no object"
        );

        // SAFETY: these create real primary-driver objects and release them through ComPtr.
        let dd = create_directdraw(&runtime);
        assert!(
            dd.is_some(),
            "DirectDrawCreate failed to return IDirectDraw"
        );
        let dd7 = create_directdraw7(&runtime);
        assert!(
            dd7.is_some(),
            "DirectDrawCreateEx failed to return IDirectDraw7"
        );
    }
}

unsafe fn exercise_object(dd: &ComPtr, version: u32) {
    assert!(!dd.is_null(), "missing IDirectDraw version {version}");
    assert_eq!(
        unsafe { set_normal_cooperative_level(dd) },
        0,
        "IDirectDraw{version}::SetCooperativeLevel(DDSCL_NORMAL) failed"
    );

    // Compact, CreateClipper, CreatePalette and CreateSurface.
    unsafe {
        vcall0(dd.0, 3);
        let mut raw_clipper: *mut c_void = ptr::null_mut();
        let clipper_hr = vcall3(dd.0, 4, 0, &raw mut raw_clipper as usize, 0);
        let _clipper = ComPtr::from_out(clipper_hr, raw_clipper);

        let entries = [0u8; 256 * 4];
        let mut raw_palette: *mut c_void = ptr::null_mut();
        let palette_hr = vcall4(
            dd.0,
            5,
            (DDPCAPS_8BIT | DDPCAPS_ALLOW256) as usize,
            entries.as_ptr() as usize,
            &raw mut raw_palette as usize,
            0,
        );
        let _palette = ComPtr::from_out(palette_hr, raw_palette);

        let desc1 = DDSurfaceDesc::new(4, 4);
        let desc2 = DDSurfaceDesc2::new(4, 4);
        let desc = if version >= 4 {
            &raw const desc2 as usize
        } else {
            &raw const desc1 as usize
        };
        let mut raw_surface: *mut c_void = ptr::null_mut();
        let surface_hr = vcall3(dd.0, 6, desc, &raw mut raw_surface as usize, 0);
        assert_eq!(
            surface_hr, 0,
            "IDirectDraw{version}::CreateSurface failed: {surface_hr:#010x}"
        );
        let surface = ComPtr(raw_surface);
        assert!(!surface.is_null(), "CreateSurface returned no surface");

        // DuplicateSurface and both enumeration forms. Null/inert arguments are deliberate
        // where an object cannot enumerate attached surfaces or modes without hardware state.
        let mut raw_duplicate: *mut c_void = ptr::null_mut();
        let duplicate_hr = vcall2(dd.0, 7, surface.as_usize(), &raw mut raw_duplicate as usize);
        let _duplicate = ComPtr::from_out(duplicate_hr, raw_duplicate);
        vcall4(dd.0, 8, 0, 0, 0, cancel_mode_enum as *const () as usize);
        vcall4(
            dd.0,
            9,
            (DDENUMSURFACES_ALL | DDENUMSURFACES_DOESEXIST) as usize,
            0,
            0,
            cancel_surface_enum as *const () as usize,
        );

        vcall0(dd.0, 10); // FlipToGDISurface
        let mut driver_caps = [0u8; 1024];
        let mut hel_caps = [0u8; 1024];
        write_size(&mut driver_caps, 1024);
        write_size(&mut hel_caps, 1024);
        vcall2(
            dd.0,
            11,
            driver_caps.as_mut_ptr() as usize,
            hel_caps.as_mut_ptr() as usize,
        );
        vcall1(dd.0, 12, desc);
        let mut fourcc_count = 16u32;
        let mut fourccs = [0u32; 16];
        vcall2(
            dd.0,
            13,
            &raw mut fourcc_count as usize,
            fourccs.as_mut_ptr() as usize,
        );
        let mut gdi_surface: *mut c_void = ptr::null_mut();
        let gdi_hr = vcall1(dd.0, 14, &raw mut gdi_surface as usize);
        let _gdi_surface = ComPtr::from_out(gdi_hr, gdi_surface);
        let mut frequency = 0u32;
        vcall1(dd.0, 15, &raw mut frequency as usize);
        let mut scan_line = 0u32;
        vcall1(dd.0, 16, &raw mut scan_line as usize);
        let mut in_vblank = 0u32;
        vcall1(dd.0, 17, &raw mut in_vblank as usize);
        vcall1(dd.0, 18, 0); // Initialize on an initialized object
        vcall0(dd.0, 19); // RestoreDisplayMode
        vcall2(dd.0, 20, desktop_window() as usize, DDSCL_NORMAL as usize);
        if version == 1 {
            vcall3(dd.0, 21, 0, 0, 0);
        } else {
            vcall5(dd.0, 21, 0, 0, 0, 0, 0);
        }
        vcall2(dd.0, 22, 0, 0); // WaitForVerticalBlank with invalid flags
    }

    if version >= 2 {
        let mut total = 0u32;
        let mut free = 0u32;
        unsafe {
            vcall3(dd.0, 23, 0, &raw mut total as usize, &raw mut free as usize);
        }
    }
    if version >= 4 {
        let mut surface_from_dc: *mut c_void = ptr::null_mut();
        unsafe {
            let surface_dc_hr = vcall2(dd.0, 24, 0, &raw mut surface_from_dc as usize);
            let _surface_from_dc = ComPtr::from_out(surface_dc_hr, surface_from_dc);
            vcall0(dd.0, 25); // RestoreAllSurfaces
            vcall0(dd.0, 26); // TestCooperativeLevel
            let mut identifier = [0u8; 2048];
            vcall2(dd.0, 27, identifier.as_mut_ptr() as usize, 0);
        }
    }
    if version == 7 {
        let mut mode = 0u32;
        unsafe {
            vcall3(dd.0, 28, 0, 0, 0); // StartModeTest with an empty list
            vcall2(dd.0, 29, 0, &raw mut mode as usize); // EvaluateMode outside a test
        }
    }
}

#[test]
fn ddraw_object_interfaces_accept_versioned_calls() {
    let runtime = runtime();
    unsafe {
        let Some(dd1) = object_or_skip(create_directdraw(&runtime), "IDirectDraw") else {
            return;
        };
        exercise_object(&dd1, 1);
        if let Some(dd2) = query(dd1.0, &IID_IDIRECTDRAW2) {
            exercise_object(&dd2, 2);
        } else {
            eprintln!("skipped: IDirectDraw2 is unavailable");
        }
        if let Some(dd4) = query(dd1.0, &IID_IDIRECTDRAW4) {
            exercise_object(&dd4, 4);
        } else {
            eprintln!("skipped: IDirectDraw4 is unavailable");
        }
        if let Some(dd7) = query(dd1.0, &IID_IDIRECTDRAW7) {
            exercise_object(&dd7, 7);
        } else {
            eprintln!("skipped: IDirectDraw7 is unavailable");
        }
    }
}

#[test]
fn ddraw_palette_clipper_gamma_and_color_control_smoke() {
    let runtime = runtime();
    unsafe {
        let Some(dd) = object_or_skip(create_directdraw7(&runtime), "IDirectDraw7") else {
            return;
        };
        assert_eq!(set_normal_cooperative_level(&dd), 0);
        let Some(surface) = create_surface7(&dd, 8, 8) else {
            panic!("IDirectDraw7::CreateSurface failed in the helper-object smoke test");
        };

        let entries = [0u8; 256 * 4];
        let mut raw_palette: *mut c_void = ptr::null_mut();
        let palette_hr = vcall4(
            dd.0,
            5,
            (DDPCAPS_8BIT | DDPCAPS_ALLOW256) as usize,
            entries.as_ptr() as usize,
            &raw mut raw_palette as usize,
            0,
        );
        assert_eq!(palette_hr, 0, "CreatePalette failed: {palette_hr:#010x}");
        let palette = ComPtr(raw_palette);
        assert!(!palette.is_null(), "CreatePalette returned no object");
        let mut palette_caps = 0u32;
        vcall1(palette.0, 3, &raw mut palette_caps as usize);
        let mut entry = [0u8; 4];
        vcall4(palette.0, 4, 0, 0, 1, entry.as_mut_ptr() as usize);
        vcall3(palette.0, 5, dd.as_usize(), 0, entries.as_ptr() as usize);
        vcall4(palette.0, 6, 0, 0, 1, entries.as_ptr() as usize);

        let create_clipper: DirectDrawCreateClipper =
            export_or_panic(&runtime, b"DirectDrawCreateClipper\0");
        let mut raw_clipper: *mut c_void = ptr::null_mut();
        assert_eq!(create_clipper(0, &raw mut raw_clipper, ptr::null_mut()), 0);
        let clipper = ComPtr(raw_clipper);
        assert!(
            !clipper.is_null(),
            "DirectDrawCreateClipper returned no object"
        );
        let rect = Rect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        };
        let mut clip_size = 0u32;
        vcall3(
            clipper.0,
            3,
            &raw const rect as usize,
            0,
            &raw mut clip_size as usize,
        );
        let mut hwnd: *mut c_void = ptr::null_mut();
        vcall1(clipper.0, 4, &raw mut hwnd as usize);
        vcall2(clipper.0, 5, dd.as_usize(), 0);
        let mut changed = 0u32;
        vcall1(clipper.0, 6, &raw mut changed as usize);
        vcall2(clipper.0, 7, 0, 0);
        vcall2(clipper.0, 8, 0, desktop_window() as usize);
        vcall2(clipper.0, 8, 0, 0);

        if let Some(gamma) = query(surface.0, &IID_IDIRECTDRAWGAMMACONTROL) {
            let mut ramp = [0u16; 256 * 3];
            for (i, value) in ramp.iter_mut().enumerate() {
                *value = (i % 256) as u16 * 257;
            }
            vcall2(gamma.0, 3, 0, ramp.as_mut_ptr() as usize);
            vcall2(gamma.0, 4, 0, ramp.as_ptr() as usize);
        } else {
            eprintln!("skipped: IDirectDrawGammaControl is unavailable");
        }

        if let Some(color) = query(surface.0, &IID_IDIRECTDRAWCOLORCONTROL) {
            let mut control = DDColorControl::new();
            vcall1(color.0, 3, &raw mut control as usize);
            // No enable bits are set: this invokes the setter without changing a value.
            control.flags = 0;
            vcall1(color.0, 4, &raw const control as usize);
        } else {
            eprintln!("skipped: IDirectDrawColorControl is unavailable");
        }
    }
}
