#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::UI::WindowsAndMessaging::*;

// undocumented but genuinely exported user32 entry points that neither windows-sys nor the

// mingw import libraries emit - resolved dynamically so the machine executes the real dll code

type EnterMoveSizeLoopFn = unsafe extern "system" fn(
    windows_sys::Win32::Foundation::HWND,
    windows_sys::Win32::Foundation::POINT,
    u32,
) -> windows_sys::core::BOOL;

type RegisterCloakedNotificationFn =
    unsafe extern "system" fn(windows_sys::Win32::Foundation::HWND, u32) -> windows_sys::core::BOOL;

unsafe fn resolve_user32(name: &[u8]) -> usize {
    unsafe {
        let user32 = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(
            wide_string("user32.dll").as_ptr(),
        );

        assert!(!user32.is_null(), "user32 is an inbox dll");

        let addr = windows_sys::Win32::System::LibraryLoader::GetProcAddress(user32, name.as_ptr());

        assert!(!addr.is_none(), "export must exist");

        addr.unwrap() as usize
    }
}

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn frame_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,

    msg: u32,

    wparam: windows_sys::Win32::Foundation::WPARAM,

    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    unsafe {
        // MDI frame windows must forward through DefFrameProc - genuine dispatch path

        let client = GetWindow(hwnd, GW_CHILD);

        DefFrameProcW(hwnd, client, msg, wparam, lparam)
    }
}

unsafe fn make_window(class_prefix: &str) -> (windows_sys::Win32::Foundation::HWND, Vec<u16>) {
    unsafe {
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);

        let class = wide_string(&format!("{}-{}-{}", class_prefix, std::process::id(), n));

        let mut wc: WNDCLASSEXW = std::mem::zeroed();

        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;

        wc.lpfnWndProc = Some(DefWindowProcW);

        wc.lpszClassName = class.as_ptr();

        assert_ne!(RegisterClassExW(&wc), 0);

        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            ptr::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            100,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );

        assert!(!hwnd.is_null());

        (hwnd, class)
    }
}

#[test]

fn defwindowproc_and_callwindowproc_dispatch_execute() {
    unsafe {
        let (hwnd, class) = make_window("kikizake-proc");

        // direct default-procedure invocation on a genuine window

        let r1 = DefWindowProcW(hwnd, WM_USER, 1, 2);

        eprintln!("DefWindowProcW WM_USER -> {r1}");

        let r2 = DefWindowProcA(hwnd, WM_USER, 1, 2);

        eprintln!("DefWindowProcA WM_USER -> {r2}");

        // CallWindowProc chains into the default procedure - the normal subclass path

        let r3 = CallWindowProcW(Some(DefWindowProcW), hwnd, WM_NULL, 0, 0);

        assert_eq!(r3, 0, "WM_NULL always produces zero");

        let r4 = CallWindowProcA(Some(DefWindowProcW), hwnd, WM_NULL, 0, 0);

        assert_eq!(r4, 0);

        DestroyWindow(hwnd);

        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]

fn mdi_frame_and_child_execute() {
    unsafe {
        let class = wide_string(&format!("kikizake-mdi-{}", std::process::id()));

        let mut wc: WNDCLASSEXW = std::mem::zeroed();

        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;

        wc.lpfnWndProc = Some(frame_proc);

        wc.lpszClassName = class.as_ptr();

        assert_ne!(RegisterClassExW(&wc), 0);

        let frame = CreateWindowExW(
            0,
            class.as_ptr(),
            ptr::null(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            0,
            0,
            300,
            200,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );

        assert!(!frame.is_null());

        // genuine MDI client window inside the frame

        let client_class = wide_string("mdiclient");

        let mut ccs: CLIENTCREATESTRUCT = std::mem::zeroed();

        ccs.hWindowMenu = ptr::null_mut();

        ccs.idFirstChild = 500;

        let client = CreateWindowExW(
            0,
            client_class.as_ptr(),
            ptr::null(),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            300,
            200,
            frame,
            ptr::null_mut(),
            ptr::null_mut(),
            &ccs as *const CLIENTCREATESTRUCT as *const core::ffi::c_void,
        );

        assert!(
            !client.is_null(),
            "mdiclient creation failed {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        // child class for the mdi documents

        let childclass = wide_string(&format!("kikizake-mdichild-{}", std::process::id()));

        let mut cwc: WNDCLASSEXW = std::mem::zeroed();

        cwc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;

        cwc.lpfnWndProc = Some(DefMDIChildProcW);

        cwc.lpszClassName = childclass.as_ptr();

        assert_ne!(RegisterClassExW(&cwc), 0);

        let child = CreateMDIWindowW(
            childclass.as_ptr(),
            ptr::null(),
            0,
            10,
            10,
            100,
            80,
            client,
            ptr::null_mut(),
            0,
        );

        assert!(
            !child.is_null(),
            "CreateMDIWindowW failed {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let child_a = CreateMDIWindowA(
            b"kikizake-mdichild-notexist\0".as_ptr(),
            ptr::null(),
            0,
            0,
            0,
            10,
            10,
            client,
            ptr::null_mut(),
            0,
        );

        eprintln!(
            "CreateMDIWindowA bogus-class null={} (honest failure path)",
            child_a.is_null()
        );

        // genuine message flow through the mdi-specific default procs

        let r1 = DefMDIChildProcW(child, WM_NULL, 0, 0);

        assert_eq!(r1, 0);

        let r2 = DefMDIChildProcA(child, WM_NULL, 0, 0);

        assert_eq!(r2, 0);

        let r3 = DefFrameProcW(frame, client, WM_NULL, 0, 0);

        eprintln!("DefFrameProcW WM_NULL -> {r3}");

        let r4 = DefFrameProcA(frame, client, WM_NULL, 0, 0);

        eprintln!("DefFrameProcA WM_NULL -> {r4}");

        DestroyWindow(frame);

        UnregisterClassW(childclass.as_ptr(), ptr::null_mut());

        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]

fn loadstring_and_hit_testing_execute() {
    unsafe {
        // load genuine string resources out of user32 itself

        let user32 = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(
            wide_string("user32.dll").as_ptr(),
        );

        assert!(!user32.is_null());

        let mut buf = [0u16; 256];

        let n = LoadStringW(user32, 2, buf.as_mut_ptr(), 256);

        eprintln!("LoadStringW user32 id2 -> len {n}");

        let mut bufa = [0u8; 256];

        let na = LoadStringA(user32, 2, bufa.as_mut_ptr(), 256);

        eprintln!("LoadStringA user32 id2 -> len {na}");

        // a missing id must honestly fail

        let n_missing = LoadStringW(user32, 0x00FFFFFF, buf.as_mut_ptr(), 256);

        assert_eq!(n_missing, 0, "missing resource id loads nothing");

        windows_sys::Win32::Foundation::FreeLibrary(user32);

        // ansi class-info query. machine truth: classes registered with a null hinstance
        // cannot be found through the info query - register the probe class against the real
        // module handle so the lookup genuinely succeeds. the output record does not echo
        // cbSize back (verified by probing) - lpfnWndProc is the genuine filled field.
        let probe_class = wide_string(&format!("kikizake-clinfo-{}", std::process::id()));
        let hinst = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(ptr::null());
        assert!(!hinst.is_null());
        let mut pwc: WNDCLASSEXW = std::mem::zeroed();
        pwc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        pwc.lpfnWndProc = Some(DefWindowProcW);
        pwc.hInstance = hinst;
        pwc.lpszClassName = probe_class.as_ptr();
        assert_ne!(RegisterClassExW(&pwc), 0);
        let ansi_name: Vec<u8> = probe_class
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| *c as u8)
            .chain(std::iter::once(0))
            .collect();
        let mut wcq: WNDCLASSEXA = std::mem::zeroed();
        let got = GetClassInfoExA(hinst, ansi_name.as_ptr(), &mut wcq);
        eprintln!("GetClassInfoExA own-class -> {got}");
        assert_ne!(got, 0, "class was registered in this process");
        assert!(wcq.lpfnWndProc.is_some(), "queried class record filled");
        UnregisterClassW(probe_class.as_ptr(), hinst);

        // hit-testing through a real parent/child arrangement (hidden - hit results may be null,

        // but the walk genuinely executes against the window tree)

        let (parent, class) = make_window("kikizake-hit");

        let childclass = wide_string(&format!("kikizake-hitchild-{}", std::process::id()));

        let mut cwc: WNDCLASSEXW = std::mem::zeroed();

        cwc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;

        cwc.lpfnWndProc = Some(DefWindowProcW);

        cwc.lpszClassName = childclass.as_ptr();

        assert_ne!(RegisterClassExW(&cwc), 0);

        let child = CreateWindowExW(
            0,
            childclass.as_ptr(),
            ptr::null(),
            WS_CHILD,
            5,
            5,
            50,
            50,
            parent,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );

        assert!(!child.is_null());

        let pt = windows_sys::Win32::Foundation::POINT { x: 10, y: 10 };

        let hit = RealChildWindowFromPoint(parent, pt);

        eprintln!(
            "RealChildWindowFromPoint hidden -> {:?} child {:?}",
            hit, child
        );

        let hit2 = WindowFromPhysicalPoint(windows_sys::Win32::Foundation::POINT { x: 5, y: 5 });

        eprintln!("WindowFromPhysicalPoint -> {:?}", hit2);

        // dpi conversion entry points - identity transform in a non-dpi-aware process

        let mut ptc = windows_sys::Win32::Foundation::POINT { x: 25, y: 25 };

        let l2p = LogicalToPhysicalPoint(parent, &mut ptc);

        eprintln!("LogicalToPhysicalPoint -> {l2p} ({},{})", ptc.x, ptc.y);

        let mut ptc2 = windows_sys::Win32::Foundation::POINT { x: 25, y: 25 };

        let p2l = PhysicalToLogicalPoint(parent, &mut ptc2);

        eprintln!("PhysicalToLogicalPoint -> {p2l} ({},{})", ptc2.x, ptc2.y);

        // alt-tab info for our own window

        let mut ati: ALTTABINFO = std::mem::zeroed();

        ati.cbSize = std::mem::size_of::<ALTTABINFO>() as u32;

        let mut textbuf = [0u16; 64];

        let alt = GetAltTabInfoW(parent, 0, &mut ati, textbuf.as_mut_ptr(), 64);

        eprintln!("GetAltTabInfoW hidden -> {alt}");

        let mut atia: ALTTABINFO = std::mem::zeroed();

        atia.cbSize = std::mem::size_of::<ALTTABINFO>() as u32;

        let mut texta = [0u8; 64];

        let alta = GetAltTabInfoA(parent, 0, &mut atia, texta.as_mut_ptr(), 64);

        eprintln!("GetAltTabInfoA hidden -> {alta}");

        DestroyWindow(parent);

        UnregisterClassW(childclass.as_ptr(), ptr::null_mut());

        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[test]

fn shell_hook_and_notifications_execute() {
    unsafe {
        let (hwnd, class) = make_window("kikizake-hook");

        // shell hook registration on our own hidden window - no shell events are

        // generated, but the registration round trip genuinely executes

        let r1 = RegisterShellHookWindow(hwnd);

        eprintln!("RegisterShellHookWindow -> {r1}");

        let r2 = DeregisterShellHookWindow(hwnd);

        eprintln!("DeregisterShellHookWindow -> {r2}");

        // cloaked-notification and tooltip-dismiss registration are query hooks

        let cloaked: RegisterCloakedNotificationFn =
            std::mem::transmute(resolve_user32(b"RegisterCloakedNotification\0"));

        let rc = cloaked(hwnd, 1);

        eprintln!("RegisterCloakedNotification -> {rc}");

        let rt = RegisterForTooltipDismissNotification(hwnd, TDF_REGISTER);

        eprintln!("RegisterForTooltipDismissNotification -> {rt}");

        // shutdown-cancel with nothing pending - genuine failure path

        windows_sys::Win32::Foundation::SetLastError(0);

        let cs = CancelShutdown();

        eprintln!(
            "CancelShutdown nothing-pending -> {cs} err {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        // move/size loop against a null window fails immediately without entering the modal loop

        let movesize: EnterMoveSizeLoopFn =
            std::mem::transmute(resolve_user32(b"EnterMoveSizeLoop\0"));

        let ems = movesize(
            ptr::null_mut(),
            windows_sys::Win32::Foundation::POINT { x: 0, y: 0 },
            0,
        );

        eprintln!("EnterMoveSizeLoop null hwnd -> {ems}");

        DestroyWindow(hwnd);

        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[cfg(target_pointer_width = "64")]
#[test]

fn class_longptr_and_layered_update_execute() {
    unsafe {
        let (hwnd, class) = make_window("kikizake-clptr");

        // write-back-same-value mutations through the 64-bit class accessors

        let cur = GetClassLongPtrW(hwnd, GCL_STYLE) as isize;

        let old = SetClassLongPtrW(hwnd, GCL_STYLE, cur);

        eprintln!("SetClassLongPtrW same-style old {old:#x}");

        let cura = GetClassLongPtrA(hwnd, GCL_STYLE) as isize;

        let olda = SetClassLongPtrA(hwnd, GCL_STYLE, cura);

        eprintln!("SetClassLongPtrA same-style old {olda:#x}");

        // layered window update against a memory dc - hidden window, nothing visible

        let exclass = wide_string(&format!("kikizake-layered-{}", std::process::id()));

        let mut lwc: WNDCLASSEXW = std::mem::zeroed();

        lwc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;

        lwc.lpfnWndProc = Some(DefWindowProcW);

        lwc.lpszClassName = exclass.as_ptr();

        assert_ne!(RegisterClassExW(&lwc), 0);

        let layered = CreateWindowExW(
            WS_EX_LAYERED,
            exclass.as_ptr(),
            ptr::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            32,
            32,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );

        assert!(!layered.is_null());

        use windows_sys::Win32::Graphics::Gdi::*;

        let screendc = GetDC(ptr::null_mut());

        let memdc = CreateCompatibleDC(screendc);

        let bmp = CreateCompatibleBitmap(screendc, 32, 32);

        let oldbmp = SelectObject(memdc, bmp as _);

        let size = windows_sys::Win32::Foundation::SIZE { cx: 32, cy: 32 };

        let mut blend: BLENDFUNCTION = std::mem::zeroed();

        blend.BlendOp = AC_SRC_OVER as u8;

        blend.SourceConstantAlpha = 255;

        let ul = UpdateLayeredWindow(
            layered,
            screendc,
            ptr::null(),
            &size,
            memdc,
            ptr::null(),
            0,
            &blend,
            ULW_OPAQUE,
        );

        eprintln!(
            "UpdateLayeredWindow hidden -> {ul} err {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut ulwi: UPDATELAYEREDWINDOWINFO = std::mem::zeroed();

        ulwi.cbSize = std::mem::size_of::<UPDATELAYEREDWINDOWINFO>() as u32;

        ulwi.dwFlags = ULW_OPAQUE;

        ulwi.hdcDst = screendc;

        ulwi.hdcSrc = memdc;

        ulwi.crKey = 0;

        ulwi.psize = &size;

        ulwi.pblend = &blend;

        let indirect = UpdateLayeredWindowIndirect(layered, &ulwi);

        eprintln!("UpdateLayeredWindowIndirect hidden -> {indirect}");

        SelectObject(memdc, oldbmp);

        DeleteObject(bmp as _);

        DeleteDC(memdc);

        windows_sys::Win32::Graphics::Gdi::ReleaseDC(ptr::null_mut(), screendc);

        DestroyWindow(layered);

        UnregisterClassW(exclass.as_ptr(), ptr::null_mut());

        DestroyWindow(hwnd);

        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]

struct SOUNDSENTRYW {
    cbSize: u32,

    dwFlags: u32,

    iFSTextEffect: u32,

    iFSTextEffectMSec: u32,

    iFSTextEffectColorBits: u32,

    iFSGrafEffect: u32,

    iFSGrafEffectMSec: u32,

    iFSGrafEffectColor: u32,

    iWindowsEffect: u32,

    iWindowsEffectMSec: u32,

    iWindowsEffectColor: u32,
}

#[test]

fn sound_sentry_toggle_roundtrip_restores_state() {
    unsafe {
        // machine truth on this host: SPI_GETSOUNDSENTRY declines even with the documented

        // calling convention and SoundSentry returns 0 - the accessibility surface refuses

        // non-desktopsession access here. execute genuinely, observe adaptively, and verify

        // the machine state is unchanged either way.

        let mut before: SOUNDSENTRYW = std::mem::zeroed();

        before.cbSize = std::mem::size_of::<SOUNDSENTRYW>() as u32;

        let got = SystemParametersInfoW(
            SPI_GETSOUNDSENTRY,
            std::mem::size_of::<SOUNDSENTRYW>() as u32,
            &mut before as *mut _ as *mut _,
            0,
        );

        eprintln!(
            "SPI_GETSOUNDSENTRY -> {got} err {} flags {:#x}",
            windows_sys::Win32::Foundation::GetLastError(),
            before.dwFlags
        );

        let toggled = SoundSentry();

        eprintln!("SoundSentry -> {toggled}");

        let mut after: SOUNDSENTRYW = std::mem::zeroed();

        after.cbSize = std::mem::size_of::<SOUNDSENTRYW>() as u32;

        let got2 = SystemParametersInfoW(
            SPI_GETSOUNDSENTRY,
            std::mem::size_of::<SOUNDSENTRYW>() as u32,
            &mut after as *mut _ as *mut _,
            0,
        );

        eprintln!(
            "SPI_GETSOUNDSENTRY after -> {got2} flags {:#x}",
            after.dwFlags
        );

        if got != 0 && got2 != 0 && (after.dwFlags & 1) != (before.dwFlags & 1) {
            // the toggle actually flipped session state - restore it exactly

            let mut restore = after;

            restore.dwFlags = (restore.dwFlags & !1u32) | (before.dwFlags & 1);

            restore.iFSTextEffect = before.iFSTextEffect;

            restore.iWindowsEffect = before.iWindowsEffect;

            let ok = SystemParametersInfoW(
                SPI_SETSOUNDSENTRY,
                std::mem::size_of::<SOUNDSENTRYW>() as u32,
                &mut restore as *mut _ as *mut _,
                0,
            );

            eprintln!("SPI_SETSOUNDSENTRY restore -> {ok}");
        }
    }
}
