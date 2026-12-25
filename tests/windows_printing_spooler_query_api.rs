#![cfg(windows)]

mod native {
    pub mod printing;
}

use native::printing::{nul_printer_name, open_nul_printer, wide};
use std::ffi::CString;
use std::mem::size_of;
use std::ptr;
use windows_sys::Win32::Graphics::Gdi::{DEVMODEA, DEVMODEW};
use windows_sys::Win32::Graphics::Printing::*;

fn sized_devmode_w() -> DEVMODEW {
    let mut devmode = DEVMODEW::default();
    devmode.dmSize = size_of::<DEVMODEW>() as u16;
    devmode.dmSpecVersion = 0x0401;
    devmode
}

fn sized_devmode_a() -> DEVMODEA {
    let mut devmode = DEVMODEA::default();
    devmode.dmSize = size_of::<DEVMODEA>() as u16;
    devmode.dmSpecVersion = 0x0401;
    devmode
}

unsafe fn enum_buffer(
    mut call: impl FnMut(*mut u8, u32, *mut u32, *mut u32) -> windows_sys::core::BOOL,
) -> Vec<u8> {
    let mut needed = 0u32;
    let mut returned = 0u32;
    let _ = call(ptr::null_mut(), 0, &mut needed, &mut returned);
    if needed == 0 {
        return Vec::new();
    }
    let mut buffer = vec![0u8; needed as usize];
    if call(buffer.as_mut_ptr(), needed, &mut needed, &mut returned) == 0 {
        Vec::new()
    } else {
        buffer
    }
}

#[test]
fn printing_spooler_open_close_and_printer_info_queries() {
    let Some(printer_name) = nul_printer_name() else {
        eprintln!("no printer on the NUL: port; skipping");
        return;
    };
    let Some(printer) = open_nul_printer() else {
        eprintln!("NUL: printer cannot be opened; skipping");
        return;
    };
    let h = printer.handle();
    let wide_name = wide(&printer_name);
    let c_name = CString::new(printer_name).unwrap_or_else(|_| CString::new("printer").unwrap());

    unsafe {
        let mut ansi_handle = PRINTER_HANDLE::default();
        if OpenPrinterA(c_name.as_ptr() as *const u8, &mut ansi_handle, ptr::null()) != 0 {
            assert_ne!(ClosePrinter(ansi_handle), 0);
        }

        let mut options_w = PRINTER_OPTIONSW {
            cbSize: size_of::<PRINTER_OPTIONSW>() as u32,
            dwFlags: 0,
        };
        let mut handle2w = PRINTER_HANDLE::default();
        if OpenPrinter2W(
            wide_name.as_ptr(),
            &mut handle2w,
            ptr::null(),
            &mut options_w,
        ) != 0
        {
            assert_ne!(ClosePrinter(handle2w), 0);
        }
        let mut options_a = PRINTER_OPTIONSA {
            cbSize: size_of::<PRINTER_OPTIONSA>() as u32,
            dwFlags: 0,
        };
        let mut handle2a = PRINTER_HANDLE::default();
        if OpenPrinter2A(
            c_name.as_ptr() as *const u8,
            &mut handle2a,
            ptr::null(),
            &mut options_a,
        ) != 0
        {
            assert_ne!(ClosePrinter(handle2a), 0);
        }

        for level in [1u32, 2, 4, 5, 6, 7, 8, 9] {
            let mut needed = 0u32;
            let _ = GetPrinterW(h, level, ptr::null_mut(), 0, &mut needed);
            if needed != 0 {
                let mut buffer = vec![0u8; needed as usize];
                if GetPrinterW(h, level, buffer.as_mut_ptr(), needed, &mut needed) != 0
                    && level == 2
                {
                    let info = &*(buffer.as_ptr() as *const PRINTER_INFO_2W);
                    assert!(!info.pPrinterName.is_null());
                    assert!(!info.pPortName.is_null());
                }
            }
            let mut needed_a = 0u32;
            let _ = GetPrinterA(h, level, ptr::null_mut(), 0, &mut needed_a);
        }
    }
}

#[test]
fn printing_spooler_enumerates_spooler_configuration_read_only() {
    unsafe {
        let printers = enum_buffer(|buffer, size, needed, returned| {
            EnumPrintersW(
                PRINTER_ENUM_LOCAL,
                ptr::null(),
                2,
                buffer,
                size,
                needed,
                returned,
            )
        });
        assert!(!printers.is_empty(), "EnumPrintersW level 2 failed");
        let mut needed_a = 0u32;
        let mut returned_a = 0u32;
        let _ = EnumPrintersA(
            PRINTER_ENUM_LOCAL,
            ptr::null(),
            1,
            ptr::null_mut(),
            0,
            &mut needed_a,
            &mut returned_a,
        );
        assert_ne!(needed_a, 0);

        let monitors = enum_buffer(|buffer, size, needed, returned| {
            EnumMonitorsW(ptr::null(), 1, buffer, size, needed, returned)
        });
        assert!(!monitors.is_empty(), "EnumMonitorsW failed");
        let _ = enum_buffer(|buffer, size, needed, returned| {
            EnumMonitorsA(ptr::null(), 1, buffer, size, needed, returned)
        });
        let ports = enum_buffer(|buffer, size, needed, returned| {
            EnumPortsW(ptr::null(), 1, buffer, size, needed, returned)
        });
        assert!(!ports.is_empty(), "EnumPortsW failed");
        let _ = enum_buffer(|buffer, size, needed, returned| {
            EnumPortsA(ptr::null(), 1, buffer, size, needed, returned)
        });
        let processors = enum_buffer(|buffer, size, needed, returned| {
            EnumPrintProcessorsW(ptr::null(), ptr::null(), 1, buffer, size, needed, returned)
        });
        assert!(!processors.is_empty(), "EnumPrintProcessorsW failed");
        let _ = enum_buffer(|buffer, size, needed, returned| {
            EnumPrintProcessorsA(ptr::null(), ptr::null(), 1, buffer, size, needed, returned)
        });

        let winprint = wide("WinPrint");
        let winprint_a = CString::new("WinPrint").unwrap_or_else(|_| CString::new("raw").unwrap());
        let datatypes = enum_buffer(|buffer, size, needed, returned| {
            EnumPrintProcessorDatatypesW(
                ptr::null(),
                winprint.as_ptr(),
                1,
                buffer,
                size,
                needed,
                returned,
            )
        });
        assert!(!datatypes.is_empty(), "EnumPrintProcessorDatatypesW failed");
        let _ = enum_buffer(|buffer, size, needed, returned| {
            EnumPrintProcessorDatatypesA(
                ptr::null(),
                winprint_a.as_ptr() as *const u8,
                1,
                buffer,
                size,
                needed,
                returned,
            )
        });
        let drivers = enum_buffer(|buffer, size, needed, returned| {
            EnumPrinterDriversW(ptr::null(), ptr::null(), 1, buffer, size, needed, returned)
        });
        assert!(!drivers.is_empty(), "EnumPrinterDriversW failed");
        let _ = enum_buffer(|buffer, size, needed, returned| {
            EnumPrinterDriversA(ptr::null(), ptr::null(), 1, buffer, size, needed, returned)
        });

        for level in [1u32] {
            let mut needed = 0u32;
            let _ = GetPrinterDriverDirectoryW(
                ptr::null(),
                ptr::null(),
                level,
                ptr::null_mut(),
                0,
                &mut needed,
            );
            assert_ne!(needed, 0);
            let mut needed_a = 0u32;
            let _ = GetPrinterDriverDirectoryA(
                ptr::null(),
                ptr::null(),
                level,
                ptr::null_mut(),
                0,
                &mut needed_a,
            );
            let mut processor_needed = 0u32;
            let _ = GetPrintProcessorDirectoryW(
                ptr::null(),
                ptr::null(),
                level,
                ptr::null_mut(),
                0,
                &mut processor_needed,
            );
            assert_ne!(processor_needed, 0);
            let mut processor_needed_a = 0u32;
            let _ = GetPrintProcessorDirectoryA(
                ptr::null(),
                ptr::null(),
                level,
                ptr::null_mut(),
                0,
                &mut processor_needed_a,
            );
        }
    }
}

#[test]
fn printing_spooler_printer_specific_queries_are_read_only() {
    let Some(printer) = open_nul_printer() else {
        eprintln!("NUL: printer cannot be opened; skipping");
        return;
    };
    let h = printer.handle();
    unsafe {
        let forms = enum_buffer(|buffer, size, needed, returned| {
            EnumFormsW(h, 1, buffer, size, needed, returned)
        });
        assert!(!forms.is_empty(), "EnumFormsW failed");
        let _ = enum_buffer(|buffer, size, needed, returned| {
            EnumFormsA(h, 1, buffer, size, needed, returned)
        });

        let form = wide("Letter");
        let form_a = CString::new("Letter").unwrap_or_else(|_| CString::new("A4").unwrap());
        for level in [1u32, 2] {
            let mut needed = 0u32;
            let _ = GetFormW(h, form.as_ptr(), level, ptr::null_mut(), 0, &mut needed);
            let mut needed_a = 0u32;
            let _ = GetFormA(
                h,
                form_a.as_ptr() as *const u8,
                level,
                ptr::null_mut(),
                0,
                &mut needed_a,
            );
        }

        for level in [1u32, 2, 3, 4, 6, 8] {
            let mut needed = 0u32;
            let _ = GetPrinterDriverW(h, ptr::null(), level, ptr::null_mut(), 0, &mut needed);
            if needed != 0 {
                let mut driver = vec![0u8; needed as usize];
                let _ = GetPrinterDriverW(
                    h,
                    ptr::null(),
                    level,
                    driver.as_mut_ptr(),
                    needed,
                    &mut needed,
                );
            }
            let mut needed_a = 0u32;
            let _ = GetPrinterDriverA(h, ptr::null(), level, ptr::null_mut(), 0, &mut needed_a);
            let mut needed2 = 0u32;
            let _ = GetPrinterDriver2W(
                ptr::null_mut(),
                h,
                ptr::null(),
                level,
                ptr::null_mut(),
                0,
                &mut needed2,
            );
            let mut needed2a = 0u32;
            let _ = GetPrinterDriver2A(
                ptr::null_mut(),
                h,
                ptr::null(),
                level,
                ptr::null_mut(),
                0,
                &mut needed2a,
            );
        }

        for index in 0..2 {
            let mut name_len = 0u32;
            let mut data_len = 0u32;
            let mut kind = 0u32;
            let _ = EnumPrinterDataW(
                h,
                index,
                ptr::null_mut(),
                0,
                &mut name_len,
                &mut kind,
                ptr::null_mut(),
                0,
                &mut data_len,
            );
            let mut name_len_a = 0u32;
            let mut data_len_a = 0u32;
            let _ = EnumPrinterDataA(
                h,
                index,
                ptr::null_mut(),
                0,
                &mut name_len_a,
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                &mut data_len_a,
            );
        }
    }
}
#[test]
fn printing_spooler_devmode_and_miscellaneous_queries() {
    let Some(printer_name) = nul_printer_name() else {
        eprintln!("no printer on the NUL: port; skipping");
        return;
    };
    let Some(printer) = open_nul_printer() else {
        eprintln!("NUL: printer cannot be opened; skipping");
        return;
    };
    let h = printer.handle();
    let wide_name = wide(&printer_name);
    let c_name =
        CString::new(printer_name.clone()).unwrap_or_else(|_| CString::new("printer").unwrap());

    unsafe {
        let wide_size = DocumentPropertiesW(
            ptr::null_mut(),
            h,
            wide_name.as_ptr(),
            ptr::null_mut(),
            ptr::null(),
            0,
        );
        assert!(wide_size > 0, "DocumentPropertiesW size query failed");
        let ansi_size = DocumentPropertiesA(
            ptr::null_mut(),
            h,
            c_name.as_ptr() as *const u8,
            ptr::null_mut(),
            ptr::null(),
            0,
        );
        assert!(ansi_size > 0, "DocumentPropertiesA size query failed");
        let _ = AdvancedDocumentPropertiesW(
            ptr::null_mut(),
            h,
            wide_name.as_ptr(),
            ptr::null_mut(),
            ptr::null(),
        );
        let _ = AdvancedDocumentPropertiesA(
            ptr::null_mut(),
            h,
            c_name.as_ptr() as *const u8,
            ptr::null_mut(),
            ptr::null(),
        );

        let devmode_w = sized_devmode_w();
        let devmode_a = sized_devmode_a();
        let _ = IsValidDevmodeW(&devmode_w, size_of::<DEVMODEW>());
        let _ = IsValidDevmodeA(&devmode_a, size_of::<DEVMODEA>());
        let mut resid = 0u32;
        let _ = DevQueryPrint(h, &devmode_a, &mut resid);
        let mut error = vec![0u16; 128];
        let mut query = DEVQUERYPRINT_INFO {
            cbSize: size_of::<DEVQUERYPRINT_INFO>() as u16,
            Level: 1,
            hPrinter: h.Value,
            pDevMode: ptr::null_mut(),
            pszErrorStr: error.as_mut_ptr(),
            cchErrorStr: error.len() as u32,
            cchNeeded: 0,
        };
        let _ = DevQueryPrintEx(&mut query);

        #[cfg(target_arch = "x86_64")]
        {
            let mut attributes = ATTRIBUTE_INFO_3::default();
            let _ = GetJobAttributes(wide_name.as_ptr(), &devmode_w, &mut attributes);
            let mut attributes4 = vec![0u8; size_of::<ATTRIBUTE_INFO_4>()];
            let _ = GetJobAttributesEx(
                wide_name.as_ptr(),
                &devmode_w,
                4,
                attributes4.as_mut_ptr(),
                attributes4.len() as u32,
                0,
            );
        }

        let mut execution = PRINT_EXECUTION_DATA::default();
        assert_ne!(GetPrintExecutionData(&mut execution), 0);
        let mut default_len = 0u32;
        let _ = GetDefaultPrinterW(ptr::null_mut(), &mut default_len);
        assert_ne!(default_len, 0);
        let mut default_name = vec![0u16; default_len as usize];
        assert_ne!(
            GetDefaultPrinterW(default_name.as_mut_ptr(), &mut default_len),
            0
        );
        let mut default_len_a = 0u32;
        let _ = GetDefaultPrinterA(ptr::null_mut(), &mut default_len_a);
        if default_len_a != 0 {
            let mut default_name_a = vec![0u8; default_len_a as usize];
            if GetDefaultPrinterA(default_name_a.as_mut_ptr(), &mut default_len_a) != 0 {
                assert_ne!(SetDefaultPrinterA(default_name_a.as_ptr()), 0);
            }
        }
        assert_ne!(SetDefaultPrinterW(default_name.as_ptr()), 0);

        let ic = CreatePrinterIC(h, ptr::null());
        if !ic.is_null() {
            assert_ne!(DeletePrinterIC(ic), 0);
        }
    }
}
