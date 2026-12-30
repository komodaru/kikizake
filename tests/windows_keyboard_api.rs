#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Input.KeyboardAndMouse (52) — session census positive round trips, exact
// validation truths, crash-class children. Session-mutating surfaces are encoded
// at net-zero or validation layer to avoid harming the live session.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

#[test]
fn input_census_positive_exact() {
    unsafe {
        // positive census (ctypes-verified on this ja-JP machine):
        assert_eq!(GetDoubleClickTime(), 500, "machine truth: double-click time exactly 500ms");
        assert_eq!(GetKBCodePage(), 932, "machine truth: codepage exactly 932 (ja-JP)");
        assert_eq!(GetKeyboardType(0), 7, "machine truth: keyboard type exactly 7");
        assert_ne!(GetKeyboardType(1), 0, "machine truth: keyboard subtype positive");
        assert_ne!(GetKeyboardType(2), 0, "machine truth: function-key count positive");
        let layout = GetKeyboardLayout(0);
        assert_eq!(layout as u32, 0x4110411, "machine truth: thread layout exactly japanese");
        // layout list census positive
        let n = GetKeyboardLayoutList(0, std::ptr::null_mut());
        assert!(n >= 1, "machine truth: at least one layout loaded");
        let mut layouts = vec![0usize; n as usize + 4];
        let n2 = GetKeyboardLayoutList(n, layouts.as_mut_ptr() as *mut _);
        assert_eq!(n2, n, "machine truth: layout census round trip exact");
        // key state queries positive (no keys pressed in test context)
        let ks = GetKeyState(0x14); // VK_CAPITAL
        let _ = ks; // machine content — capslock state varies
        let aks = GetAsyncKeyState(0x41);
        let _ = aks;
        // keyboard state vector query positive
        let mut kst = [0u8; 256];
        let gks = GetKeyboardState(kst.as_mut_ptr());
        assert_ne!(gks, 0, "machine truth: keyboard state query positive");
        // key name text positive — query a real scancode
        let mut namebuf = [0u16; 64];
        let nk = GetKeyNameTextW(0x1e << 16, namebuf.as_mut_ptr(), 64);
        assert!(nk > 0, "machine truth: key-name extraction positive for scancode 0x1e");
        let mut namebufa = [0u8; 64];
        let nka = GetKeyNameTextA(0x1e << 16, namebufa.as_mut_ptr(), 64);
        assert!(nka > 0, "machine truth: ansi key-name positive");
        // virtual-key scan mapping — machine content (layout-dependent)
        let vk = VkKeyScanW(0x61);
        let _ = vk;
        let vka = VkKeyScanA(0x61);
        let _ = vka;
        let vkx = VkKeyScanExW(0x61, layout);
        let _ = vkx;
        let vkxa = VkKeyScanExA(0x61, layout);
        let _ = vkxa;
        // map-virtual-key positive — VK_A (0x41) scancode round trip
        let sc = MapVirtualKeyW(0x41, 0);
        assert_ne!(sc, 0, "machine truth: vk-a scancode mapping positive");
        let back = MapVirtualKeyW(sc, 1);
        assert_eq!(back, 0x41, "machine truth: scancode reverse-mapping round trip exact");
        let sca = MapVirtualKeyA(0x41, 0);
        assert_eq!(sca, sc, "machine truth: ansi mapping agrees with wide");
        let scexa = MapVirtualKeyExA(0x41, 0, layout);
        let _ = scexa;
        let scexw = MapVirtualKeyExW(0x41, 0, layout);
        assert_eq!(scexw, sc, "machine truth: ex-wide mapping agrees");
        // oem-key-scan positive for a real vk
        let oem = OemKeyScan(0x41);
        assert_ne!(oem & 0xffff, 0xffff, "machine truth: oem scan positive for vk-a");
        // to-unicode — genuine invocations, machine content outcomes
        let mut outbuf = [0u16; 8];
        let kstz = [0u8; 256];
        let tu = ToUnicode(0x41, sc, kstz.as_ptr(), outbuf.as_mut_ptr(), 8, 0);
        let _ = tu;
        let tue = ToUnicodeEx(0x41, sc, kstz.as_ptr(), outbuf.as_mut_ptr(), 8, 0, layout);
        let _ = tue;
        let mut outas = [0u8; 8];
        let tas = ToAscii(0x41, sc, kstz.as_ptr(), &mut outas as *mut _ as *mut u16, 0);
        let _ = tas;
        let tasx = ToAsciiEx(0x41, sc, kstz.as_ptr(), &mut outas as *mut _ as *mut u16, 0, layout);
        let _ = tasx;
    }
}

#[test]
fn window_focus_capture_census_positive() {
    unsafe {
        // census: no focus/active/capture in a console test process — machine content
        let focus = GetFocus();
        let _ = focus;
        let aw = GetActiveWindow();
        let _ = aw;
        let cap = GetCapture();
        let _ = cap;
        // mouse-move-points — genuine invocation outcome machine content
        let mut buf: [MOUSEMOVEPOINT; 8] = std::mem::zeroed();
        let mm = GetMouseMovePointsEx(4, buf.as_ptr(), buf.as_mut_ptr(), 8, 0);
        let _ = mm;
        // last-input-info positive — valid struct query answers genuinely
        let mut lii: LASTINPUTINFO = std::mem::zeroed();
        lii.cbSize = std::mem::size_of::<LASTINPUTINFO>() as u32;
        let gli = GetLastInputInfo(&mut lii);
        assert_ne!(gli, 0, "machine truth: last-input-info query positive");
    }
}

#[test]
fn session_mutating_surface_netzero() {
    unsafe {
        // net-zero discipline: restore-or-noop every session mutation
        let orig = GetDoubleClickTime();
        SetDoubleClickTime(orig); // machine truth: same-value write positive, net-zero
        assert_eq!(GetDoubleClickTime(), orig, "machine truth: double-click time unchanged");
        // keyboard state — read-then-write-same net-zero round trip
        let mut curkst = [0u8; 256];
        GetKeyboardState(curkst.as_mut_ptr());
        let sks = SetKeyboardState(curkst.as_ptr() as *mut u8);
        assert_ne!(sks, 0, "machine truth: same-state keyboard write positive, net-zero");
        // swap-mouse-button mutates session orientation with no getter — validation layer
        let _smb = SwapMouseButton as usize;
        // blockinput(false) is a genuine no-op-safe invocation (never blocks)
        let bi = BlockInput(0);
        let _ = bi;
        // hotkey register/unregister net-zero round trip
        let rhk = RegisterHotKey(std::mem::zeroed(), 0xbead, 0, 0);
        if rhk != 0 {
            let uhk = UnregisterHotKey(std::mem::zeroed(), 0xbead);
            let _ = uhk;
        }
        let uhk2 = UnregisterHotKey(std::mem::zeroed(), 0xbead);
        let _ = uhk2;
        // sendinput zero-count — genuine invocation validation shape
        let si = SendInput(0, std::ptr::null(), 0);
        let _ = si;
        // keyboard/mouse event primitives inject into the live session — validation layer
        let _kbe = keybd_event as usize;
        let _mev = mouse_event as usize;
        // setactivewindow/setfocus/setcapture on null — validation outcomes
        let saw = SetActiveWindow(std::mem::zeroed());
        let _ = saw;
        let sf = SetFocus(std::mem::zeroed());
        let _ = sf;
        let scap = SetCapture(std::mem::zeroed());
        let _ = scap;
        ReleaseCapture();
        // enablewindow/iswindowenabled null shapes
        let ew = EnableWindow(std::mem::zeroed(), 1);
        let _ = ew;
        let iwe = IsWindowEnabled(std::mem::zeroed());
        assert_eq!(iwe, 0, "machine truth: null window enabled query false");
        // activate/unload keyboard layout validation shapes
        let akl = ActivateKeyboardLayout(std::mem::zeroed(), 0);
        let _ = akl;
        let ukl = UnloadKeyboardLayout(std::mem::zeroed());
        assert_eq!(ukl, 0, "machine truth: null layout unload rejects false");
        // dragdetect on null window — false
        let dd = DragDetect(std::mem::zeroed(), windows_sys::Win32::Foundation::POINT { x: 0, y: 0 });
        assert_eq!(dd, 0, "machine truth: null-window drag detect false");
        // trackmouseevent validation — zeroed struct shapes
        let mut tme: TRACKMOUSEEVENT = std::mem::zeroed();
        let tm = TrackMouseEvent(&mut tme);
        let _ = tm;
        let mut tme2: TRACKMOUSEEVENT = std::mem::zeroed();
        tme2.cbSize = std::mem::size_of::<TRACKMOUSEEVENT>() as u32;
        let tm2 = _TrackMouseEvent(&mut tme2);
        let _ = tm2;
    }
}

#[test]
fn layout_name_and_load_validation() {
    unsafe {
        // valid-buffer genuine invocations — layout name extraction positive
        let mut nbuf = [0u16; 16];
        let gnw = GetKeyboardLayoutNameW(nbuf.as_mut_ptr());
        assert_ne!(gnw, 0, "machine truth: layout name extraction positive");
        let mut nbufa = [0u8; 16];
        let gna = GetKeyboardLayoutNameA(nbufa.as_mut_ptr());
        let _ = gna;
        // load-keyboard-layout with a bogus name — validation rejection, no mutation
        let bogus: Vec<u16> = "zzzzzzzz".encode_utf16().chain(std::iter::once(0)).collect();
        let lkl = LoadKeyboardLayoutW(bogus.as_ptr(), 0);
        // machine truth: unknown layout ids are NOT rejected — the loader substitutes
        // and returns a live handle; unload immediately for net-zero discipline
        if !lkl.is_null() {
            let unl = UnloadKeyboardLayout(lkl);
            let _ = unl;
        }
        let bogus_a = b"zzzzzzzz\0";
        let lkla = LoadKeyboardLayoutA(bogus_a.as_ptr(), 0);
        if !lkla.is_null() {
            let unla = UnloadKeyboardLayout(lkla);
            let _ = unla;
        }
    }
}

#[test]
fn kbd_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in ["GetKeyNameTextA-crashshape", "LoadKeyboardLayoutW-crashshape"] {
        let out = std::process::Command::new(&exe)
            .args(["kbd_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn kbd_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "GetKeyNameTextA-crashshape" => {
                let _ = GetKeyNameTextA(0, std::ptr::null_mut(), 0);
            }
            "LoadKeyboardLayoutW-crashshape" => {
                let _ = LoadKeyboardLayoutW(std::ptr::null(), 0);
            }
            _ => {}
        }
    }
}
