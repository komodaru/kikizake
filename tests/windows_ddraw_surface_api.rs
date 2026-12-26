//! Native smoke coverage for every versioned IDirectDrawSurface interface.
//!
//! The methods are invoked on real system-memory offscreen surfaces. Operations
//! that do not apply to such a surface are deliberately given inert arguments;
//! their error results are still useful ABI smoke coverage and must not destabilize
//! the object or the desktop.

#![cfg(windows)]

mod native {
    pub mod com_vtable;
    pub mod ddraw;
}

use native::ddraw::*;
use std::{ffi::c_void, mem::size_of_val, ptr};

fn runtime() -> Runtime {
    match Runtime::load() {
        Some(runtime) => runtime,
        None => panic!("ddraw.dll is unavailable"),
    }
}

unsafe fn surface_interface(dd: &ComPtr, iid: &[u8; 16], version: u32) -> ComPtr {
    let Some(base) = (unsafe { create_surface7(dd, 8, 8) }) else {
        panic!("CreateSurface failed while preparing IDirectDrawSurface{version}");
    };
    match unsafe { query(base.0, iid) } {
        Some(interface) => interface,
        None => panic!("IDirectDrawSurface{version} is unavailable"),
    }
}

unsafe fn exercise_lock_and_desc(surface: &ComPtr, version: u32) {
    if version >= 4 {
        let mut desc = DDSurfaceDesc2::new(0, 0);
        unsafe {
            vcall1(surface.0, 22, &raw mut desc as usize); // GetSurfaceDesc
            desc = DDSurfaceDesc2::new(0, 0);
            let lock_hr = vcall4(
                surface.0,
                25,
                0,
                &raw mut desc as usize,
                DDLOCK_WAIT as usize,
                0,
            );
            assert_eq!(
                lock_hr, 0,
                "IDirectDrawSurface{version}::Lock failed: {lock_hr:#010x}"
            );
            vcall1(surface.0, 32, 0); // Unlock
        }
    } else {
        let mut desc = DDSurfaceDesc::new(0, 0);
        unsafe {
            vcall1(surface.0, 22, &raw mut desc as usize); // GetSurfaceDesc
            desc = DDSurfaceDesc::new(0, 0);
            let lock_hr = vcall4(
                surface.0,
                25,
                0,
                &raw mut desc as usize,
                DDLOCK_WAIT as usize,
                0,
            );
            assert_eq!(
                lock_hr, 0,
                "IDirectDrawSurface{version}::Lock failed: {lock_hr:#010x}"
            );
            vcall1(surface.0, 32, 0); // Unlock
        }
    }
}

unsafe fn exercise_surface(dd: &ComPtr, surface: &ComPtr, version: u32) {
    let rect = Rect {
        left: 0,
        top: 0,
        right: 1,
        bottom: 1,
    };
    let mut key = DDColorKey::default();
    unsafe {
        // Attachment and overlay entry points are valid even though this offscreen
        // surface is neither attached nor an overlay; Windows returns ordinary errors.
        vcall1(surface.0, 3, surface.as_usize()); // AddAttachedSurface (rejected as a cycle)
        vcall1(surface.0, 4, &raw const rect as usize); // AddOverlayDirtyRect
        vcall5(
            surface.0,
            5,
            &raw const rect as usize,
            surface.as_usize(),
            &raw const rect as usize,
            0,
            0,
        ); // Blt a one-pixel rectangle onto itself
        vcall3(surface.0, 6, 0, 0, 0); // BltBatch with an empty batch
        vcall5(
            surface.0,
            7,
            0,
            0,
            surface.as_usize(),
            &raw const rect as usize,
            0,
        ); // BltFast a one-pixel rectangle onto itself
        vcall2(surface.0, 8, 0, surface.as_usize()); // DeleteAttachedSurface (not attached)
        vcall2(surface.0, 9, 0, cancel_surface_enum as *const () as usize);
        vcall3(
            surface.0,
            10,
            0,
            0,
            cancel_surface_enum as *const () as usize,
        );
        vcall2(surface.0, 11, 0, 0); // Flip without a flipping chain

        let mut attached_caps = [0u32; 4];
        let mut attached: *mut c_void = ptr::null_mut();
        let attached_hr = vcall2(
            surface.0,
            12,
            attached_caps.as_mut_ptr() as usize,
            &raw mut attached as usize,
        );
        let _attached = ComPtr::from_out(attached_hr, attached);
        vcall1(surface.0, 13, 1); // GetBltStatus
        let mut caps = [0u32; 4];
        vcall1(surface.0, 14, caps.as_mut_ptr() as usize);
        let mut clipper: *mut c_void = ptr::null_mut();
        let clipper_hr = vcall1(surface.0, 15, &raw mut clipper as usize);
        let _clipper = ComPtr::from_out(clipper_hr, clipper);
        vcall2(surface.0, 16, DDCKEY_SRCBLT as usize, &raw mut key as usize);

        let mut dc: *mut c_void = ptr::null_mut();
        let dc_hr = vcall1(surface.0, 17, &raw mut dc as usize);
        assert_eq!(
            dc_hr, 0,
            "IDirectDrawSurface{version}::GetDC failed: {dc_hr:#010x}"
        );
        vcall1(surface.0, 26, dc as usize); // ReleaseDC

        vcall1(surface.0, 18, 1); // GetFlipStatus
        let mut x = 0i32;
        let mut y = 0i32;
        vcall2(surface.0, 19, &raw mut x as usize, &raw mut y as usize);
        let mut palette: *mut c_void = ptr::null_mut();
        let palette_hr = vcall1(surface.0, 20, &raw mut palette as usize);
        let _palette = ComPtr::from_out(palette_hr, palette);
        let mut format = DDPixelFormat::default();
        vcall1(surface.0, 21, &raw mut format as usize);
    }

    // SAFETY: the surface is live and the helper balances its Lock/Unlock pair.
    unsafe { exercise_lock_and_desc(surface, version) };

    unsafe {
        if version >= 4 {
            let initial = DDSurfaceDesc2::new(8, 8);
            vcall2(surface.0, 23, dd.as_usize(), &raw const initial as usize);
        } else {
            let initial = DDSurfaceDesc::new(8, 8);
            vcall2(surface.0, 23, dd.as_usize(), &raw const initial as usize);
        }
        vcall0(surface.0, 24); // IsLost
        vcall0(surface.0, 27); // Restore
        vcall1(surface.0, 28, 0); // SetClipper(null)
        vcall2(
            surface.0,
            29,
            DDCKEY_SRCBLT as usize,
            &raw const key as usize,
        );
        vcall2(surface.0, 29, DDCKEY_SRCBLT as usize, 0);
        vcall2(surface.0, 30, 0, 0); // SetOverlayPosition
        vcall1(surface.0, 31, 0); // SetPalette(null)
        vcall1(surface.0, 32, 0); // Unlock when not locked
        vcall5(
            surface.0,
            33,
            &raw const rect as usize,
            surface.as_usize(),
            &raw const rect as usize,
            0,
            0,
        ); // UpdateOverlay on a non-overlay surface
        vcall1(surface.0, 34, 0); // UpdateOverlayDisplay
        vcall2(surface.0, 35, 0, surface.as_usize()); // UpdateOverlayZOrder
    }

    if version >= 2 {
        unsafe {
            let mut owner: *mut c_void = ptr::null_mut();
            let owner_hr = vcall1(surface.0, 36, &raw mut owner as usize); // GetDDInterface
            let _owner = ComPtr::from_out(owner_hr, owner);
            vcall1(surface.0, 37, 0); // PageLock
            vcall1(surface.0, 38, 0); // PageUnlock
        }
    }
    if version >= 3 {
        // A zero size is deliberately invalid so Windows cannot replace the surface memory.
        if version >= 4 {
            let mut replacement = DDSurfaceDesc2::new(0, 0);
            replacement.size = 0;
            unsafe {
                vcall2(surface.0, 39, &raw const replacement as usize, 0);
            }
        } else {
            let mut replacement = DDSurfaceDesc::new(0, 0);
            replacement.size = 0;
            unsafe {
                vcall2(surface.0, 39, &raw const replacement as usize, 0);
            }
        }
    }
    if version >= 4 {
        let private_guid = IID_IDIRECTDRAWCLIPPER;
        let value = 0x6b7a_u32;
        let mut out_value = 0u32;
        let mut out_size = size_of_val(&value) as u32;
        unsafe {
            vcall4(
                surface.0,
                40,
                private_guid.as_ptr() as usize,
                &raw const value as usize,
                out_size as usize,
                0,
            );
            vcall3(
                surface.0,
                41,
                private_guid.as_ptr() as usize,
                &raw mut out_value as usize,
                &raw mut out_size as usize,
            );
            vcall1(surface.0, 42, private_guid.as_ptr() as usize); // FreePrivateData
            let mut uniqueness = 0u32;
            vcall1(surface.0, 43, &raw mut uniqueness as usize);
            vcall0(surface.0, 44); // ChangeUniquenessValue
        }
    }
}

#[test]
fn ddraw_surface_interfaces_accept_versioned_calls() {
    let runtime = runtime();
    unsafe {
        let Some(dd) = create_directdraw7(&runtime) else {
            eprintln!("skipped: IDirectDraw7 is unavailable");
            return;
        };
        assert_eq!(set_normal_cooperative_level(&dd), 0);
        for (iid, version) in [
            (&IID_IDIRECTDRAWSURFACE, 1),
            (&IID_IDIRECTDRAWSURFACE2, 2),
            (&IID_IDIRECTDRAWSURFACE3, 3),
            (&IID_IDIRECTDRAWSURFACE4, 4),
            (&IID_IDIRECTDRAWSURFACE7, 7),
        ] {
            let surface = surface_interface(&dd, iid, version);
            exercise_surface(&dd, &surface, version);
        }

        // Priority and LOD exist only on DirectDraw 7 texture surfaces. Windows'
        // offscreen-surface object exposes the slots but dereferences a missing
        // texture object when they are called, so these calls are made only when
        // texture creation really succeeds on the host.
        if let Some(texture_base) =
            create_surface7_caps(&dd, 4, 4, DDSCAPS_TEXTURE | DDSCAPS_SYSTEMMEMORY)
        {
            if let Some(texture) = query(texture_base.0, &IID_IDIRECTDRAWSURFACE7) {
                let mut priority = 0u32;
                let mut lod = 0u32;
                vcall1(texture.0, 45, 1); // SetPriority
                vcall1(texture.0, 46, &raw mut priority as usize);
                vcall1(texture.0, 47, 0); // SetLOD
                vcall1(texture.0, 48, &raw mut lod as usize);
            }
        } else {
            eprintln!("skipped: a DirectDraw 7 texture surface is unavailable");
        }
    }
}
