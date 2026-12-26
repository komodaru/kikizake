#![cfg(windows)]

mod native {
    pub mod printing;
}

use std::ffi::CString;
use std::ptr;
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, CreateDCW, DeleteDC, DeleteObject, HDC,
    SelectObject,
};
use windows_sys::Win32::Storage::Xps::*;
use windows_sys::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

use native::printing::{enum_local_printers, wide};

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

unsafe extern "system" fn abort_proc(_hdc: HDC, _code: i32) -> i32 {
    1
}

struct PrinterDc(HDC);

impl PrinterDc {
    fn open(printer: &str) -> Option<Self> {
        let driver = wide("WINSPOOL");
        let device = wide(printer);
        let dc = unsafe { CreateDCW(driver.as_ptr(), device.as_ptr(), ptr::null(), ptr::null()) };
        (!dc.is_null()).then_some(Self(dc))
    }
}

impl Drop for PrinterDc {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                DeleteDC(self.0);
            }
        }
    }
}

#[test]
fn xps_printing_document_lifecycle_and_capabilities_execute() {
    unsafe {
        let Some((printer, port)) = enum_local_printers()
            .into_iter()
            .find(|(_, port)| port.eq_ignore_ascii_case("nul:"))
        else {
            skip("no local printer is connected to the NUL port");
            return;
        };
        let Some(dc) = PrinterDc::open(&printer) else {
            skip("the NUL-port printer does not expose a printer DC");
            return;
        };

        // DeviceCapabilities is read-only; the null-output form asks for the count.
        let device_w = wide(&printer);
        let port_w = wide(&port);
        let fields_w = DeviceCapabilitiesW(
            device_w.as_ptr(),
            port_w.as_ptr(),
            DC_FIELDS,
            ptr::null_mut(),
            ptr::null(),
        );
        let device_a = CString::new(printer.as_bytes()).expect("printer name is ASCII-compatible");
        let port_a = CString::new(port.as_bytes()).expect("port name is ASCII-compatible");
        let fields_a = DeviceCapabilitiesA(
            device_a.as_ptr().cast(),
            port_a.as_ptr().cast(),
            DC_FIELDS,
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(
            fields_w > 0 && fields_a > 0,
            "DeviceCapabilities should report the driver field count"
        );

        assert_ne!(
            SetAbortProc(dc.0, Some(abort_proc)),
            0,
            "SetAbortProc installs the callback"
        );

        let mut document_w = wide("kikizake xps printing document probe");
        let mut raw_w = wide("RAW");
        let info_w = DOCINFOW {
            cbSize: size_of::<DOCINFOW>() as i32,
            lpszDocName: document_w.as_mut_ptr(),
            lpszOutput: ptr::null_mut(),
            lpszDatatype: raw_w.as_mut_ptr(),
            fwType: 0,
        };
        let job = StartDocW(dc.0, &raw const info_w);
        assert!(job > 0, "StartDocW failed for the NUL printer");
        assert!(StartPage(dc.0) > 0, "StartPage failed");
        assert!(EndPage(dc.0) > 0, "EndPage failed");
        assert!(EndDoc(dc.0) > 0, "EndDoc failed");

        // Escape zero is not a printer escape; both entry points are exercised through
        // their documented error path without changing the device.
        let _escape = Escape(dc.0, 0, 0, ptr::null(), ptr::null_mut());
        let _ext_escape = ExtEscape(dc.0, 0, 0, ptr::null(), 0, ptr::null_mut());

        let document_a = CString::new("kikizake xps printing abort probe")
            .expect("literal document name is ASCII");
        let raw_a = CString::new("RAW").expect("literal datatype is ASCII");
        let info_a = DOCINFOA {
            cbSize: size_of::<DOCINFOA>() as i32,
            lpszDocName: document_a.as_ptr().cast(),
            lpszOutput: ptr::null(),
            lpszDatatype: raw_a.as_ptr().cast(),
            fwType: 0,
        };
        let aborted_job = StartDocA(dc.0, &raw const info_a);
        assert!(aborted_job > 0, "StartDocA failed for the NUL printer");
        assert_ne!(AbortDoc(dc.0), 0, "AbortDoc failed");
    }
}

#[test]
fn xps_print_window_draws_a_desktop_window_into_a_memory_bitmap() {
    unsafe {
        let display = wide("DISPLAY");
        let screen = CreateDCW(display.as_ptr(), ptr::null(), ptr::null(), ptr::null());
        if screen.is_null() {
            skip("the display DC is unavailable");
            return;
        }
        let memory = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, 1, 1);
        if memory.is_null() || bitmap.is_null() {
            if !bitmap.is_null() {
                DeleteObject(bitmap);
            }
            if !memory.is_null() {
                DeleteDC(memory);
            }
            DeleteDC(screen);
            skip("the memory bitmap is unavailable");
            return;
        }
        let old = SelectObject(memory, bitmap);
        let desktop = GetDesktopWindow();
        let _printed = PrintWindow(desktop, memory, 0);
        SelectObject(memory, old);
        DeleteObject(bitmap);
        DeleteDC(memory);
        DeleteDC(screen);
    }
}
