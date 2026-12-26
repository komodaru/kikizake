#![cfg(windows)]
#![allow(dead_code)]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use windows_sys::Win32::Graphics::Printing::{
    ClosePrinter, EnumPrintersW, OpenPrinterW, PRINTER_ENUM_LOCAL, PRINTER_HANDLE, PRINTER_INFO_2W,
};

pub fn wide(value: &str) -> Vec<u16> {
    OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub unsafe fn lossy_wide_ptr(value: windows_sys::core::PCWSTR) -> String {
    if value.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while unsafe { *value.add(len) } != 0 {
        len += 1;
    }
    let slice = unsafe { std::slice::from_raw_parts(value, len) };
    String::from_utf16_lossy(slice)
}

pub struct PrinterHandle(pub PRINTER_HANDLE);

impl PrinterHandle {
    pub fn open(name: &str) -> Option<Self> {
        let wide_name = wide(name);
        let mut handle = PRINTER_HANDLE::default();
        let opened = unsafe { OpenPrinterW(wide_name.as_ptr(), &mut handle, ptr::null()) };
        (opened != 0 && !handle.Value.is_null()).then_some(Self(handle))
    }

    pub fn handle(&self) -> PRINTER_HANDLE {
        self.0
    }
}

impl Drop for PrinterHandle {
    fn drop(&mut self) {
        if !self.0.Value.is_null() {
            unsafe {
                ClosePrinter(self.0);
            }
        }
    }
}

pub fn enum_local_printers() -> Vec<(String, String)> {
    unsafe {
        let mut needed = 0u32;
        let mut returned = 0u32;
        let _ = EnumPrintersW(
            PRINTER_ENUM_LOCAL,
            ptr::null(),
            2,
            ptr::null_mut(),
            0,
            &mut needed,
            &mut returned,
        );
        if needed == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u8; needed as usize];
        if EnumPrintersW(
            PRINTER_ENUM_LOCAL,
            ptr::null(),
            2,
            buffer.as_mut_ptr(),
            needed,
            &mut needed,
            &mut returned,
        ) == 0
        {
            return Vec::new();
        }
        let printers = std::slice::from_raw_parts(
            buffer.as_ptr() as *const PRINTER_INFO_2W,
            returned as usize,
        );
        printers
            .iter()
            .map(|printer| {
                (
                    lossy_wide_ptr(printer.pPrinterName),
                    lossy_wide_ptr(printer.pPortName),
                )
            })
            .collect()
    }
}

pub fn nul_printer_name() -> Option<String> {
    enum_local_printers()
        .into_iter()
        .find(|(_, port)| port.eq_ignore_ascii_case("nul:"))
        .map(|(name, _)| name)
}

pub fn open_nul_printer() -> Option<PrinterHandle> {
    nul_printer_name().and_then(|name| PrinterHandle::open(&name))
}
