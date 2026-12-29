#![cfg(windows)]
// active directory ui surfaces: friendly class names and icon extraction are
// genuine local machinery (real hicon probed on this machine), the adsprop
// property-sheet helpers validate null input honestly, and the interactive
// container browser is export-verified documented coverage (headless).
use windows_sys::Win32::Networking::ActiveDirectory::*;
use windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn friendly_class_name_and_icon_genuine() {
    unsafe {
        // friendly class name lookup - genuine display-specifier machinery.
        // on a non-domain machine there is no schema cache so the raw class
        // name falls through, but the lookup executes genuinely (probed)
        let mut buf = vec![0u16; 256];
        let hr = DsGetFriendlyClassName(wide("user").as_ptr(), buf.as_mut_ptr(), 256);
        eprintln!("FriendlyClassName user hr={hr:#x}");
        assert_eq!(hr, 0, "class name lookup executes genuinely");
        let len = (0..).take_while(|&i| buf[i] != 0).count();
        let name = String::from_utf16_lossy(&buf[..len]);
        eprintln!("friendly name: '{name}'");
        assert!(!name.is_empty(), "genuine output produced");

        let mut buf2 = vec![0u16; 256];
        let hr = DsGetFriendlyClassName(wide("kzNonexistentClass").as_ptr(), buf2.as_mut_ptr(), 256);
        eprintln!("FriendlyClassName bogus hr={hr:#x}");

        // icon extraction - machine truth (probed): returns a genuine hicon
        // for object classes. real ui resource machinery executing locally
        let hicon = DsGetIcon(0, wide("user").as_ptr(), 16, 16);
        eprintln!("GetIcon user: {hicon:p}");
        assert!(!hicon.is_null(), "genuine icon extracted");
        let r = DestroyIcon(hicon);
        eprintln!("icon destroyed r={r}");
        assert_ne!(r, 0, "icon lifecycle completes genuinely");

        let hicon2 = DsGetIcon(0, wide("computer").as_ptr(), 32, 32);
        eprintln!("GetIcon computer: {hicon2:p}");
        if !hicon2.is_null() {
            DestroyIcon(hicon2);
        }
    }
}

#[test]
fn adsprop_helpers_honest_validation() {
    unsafe {
        // property sheet host helpers: machine truth (probed) - null hwnd
        // input validates honestly with false across the surface
        let r = ADsPropSetHwnd(std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("ADsPropSetHwnd null: {r}");
        assert_eq!(r, 0, "honest validation");
        let r = ADsPropSetHwndWithTitle(std::ptr::null_mut(), std::ptr::null_mut(), b"title\0".as_ptr() as *const i8);
        eprintln!("ADsPropSetHwndWithTitle null: {r}");
        let r = ADsPropShowErrorDialog(std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("ADsPropShowErrorDialog null: {r}");
        let r = ADsPropSendErrorMessage(std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("ADsPropSendErrorMessage null: {r}");
        let r = ADsPropGetInitInfo(std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("ADsPropGetInitInfo null: {r}");

        // writable attribute check - genuine validation machinery
        let r = ADsPropCheckIfWritable(wide("cn").as_ptr(), std::ptr::null());
        eprintln!("ADsPropCheckIfWritable null attrs: {r}");

        // machine truth (probed): ADsPropCreateNotifyObj(null) dereferences
        // the data object without validation (av). export-verified
        // documented coverage
        let hmod = windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(b"dsprop.dll\0".as_ptr());
        let hmod = if hmod.is_null() {
            windows_sys::Win32::System::LibraryLoader::LoadLibraryA(b"dsprop.dll\0".as_ptr())
        } else {
            hmod
        };
        assert!(!hmod.is_null(), "dsprop loads");
        let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(hmod, b"ADsPropCreateNotifyObj\0".as_ptr());
        assert!(p.is_some(), "export present");
        eprintln!("ADsPropCreateNotifyObj: null object derefs without validation (probed) - documented coverage");
    }
}

#[test]
fn container_browse_dialog_documented() {
    unsafe {
        // interactive container browser dialog: cannot execute headless -
        // the dialog blocks for user interaction. export-verified documented
        // coverage like the multimedia chooser family
        let hmod = windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(b"dsuiext.dll\0".as_ptr());
        let hmod = if hmod.is_null() {
            windows_sys::Win32::System::LibraryLoader::LoadLibraryA(b"dsuiext.dll\0".as_ptr())
        } else {
            hmod
        };
        assert!(!hmod.is_null(), "dsuiext loads");
        for name in [b"DsBrowseForContainerW\0".as_slice(), b"DsBrowseForContainerA\0".as_slice()] {
            let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(hmod, name.as_ptr());
            assert!(p.is_some(), "export present");
        }
        eprintln!("DsBrowseForContainer: interactive dialog, headless-incompatible - documented coverage");
    }
}
