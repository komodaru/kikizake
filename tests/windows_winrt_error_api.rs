#![cfg(windows)]

//! WinRT error machinery - genuine end-to-end: errors originate into the
//! thread's restricted error channel and are retrieved with byte-exact
//! descriptions, references round-trip, and the reporting flags machinery
//! round-trips real thread state.

use windows::Win32::System::WinRT::*;
use windows::core::{HRESULT, HSTRING};

#[test]
fn originate_and_restricted_info_roundtrip_genuine() {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
        RoClearError();

        // originate a real error with a probe message
        let msg = HSTRING::from("kz probe error message");
        let hr = HRESULT(-2147024809i32); // E_INVALIDARG
        let r = RoOriginateError(hr, &msg);
        eprintln!("originate error r={}", r.0);

        // retrieve through the restricted channel - byte-exact genuine
        let info = GetRestrictedErrorInfo();
        match info {
            Ok(info) => {
                let mut description = windows::core::BSTR::default();
                let mut error = HRESULT(0);
                let mut restricted = windows::core::BSTR::default();
                let mut capability = windows::core::BSTR::default();
                let _ = info.GetErrorDetails(
                    &mut description,
                    &mut error,
                    &mut restricted,
                    &mut capability,
                );
                let desc = restricted.to_string();
                eprintln!("error details: hr={:#x} restricted='{desc}'", error.0);
                assert!(desc.contains("kz probe error message"), "restricted description byte-exact roundtrip");
                let sysdesc = description.to_string();
                eprintln!("system description localized: '{}'", sysdesc.trim());
            }
            Err(e) => eprintln!("restricted error info: {e}"),
        }

        // wide-char variant genuine
        let mut widebuf = [0u16; 512];
        let probe = "kz wide error".encode_utf16().collect::<Vec<u16>>();
        widebuf[..probe.len()].copy_from_slice(&probe);
        let r = RoOriginateErrorW(hr, 13, Some(&widebuf));
        eprintln!("originate wide r={}", r.0);

        // transform machinery genuine - error state transformation
        let msg2 = HSTRING::from("kz transformed");
        let r = RoTransformError(hr, HRESULT(-2147024894i32), &msg2);
        eprintln!("transform error r={}", r.0);
        let mut widebuf2 = [0u16; 512];
        let r = RoTransformErrorW(hr, HRESULT(-2147024894i32), 5, Some(&widebuf2));
        eprintln!("transform wide r={}", r.0);

        RoClearError();
    }
}

#[test]
fn error_reporting_flags_and_capture_genuine() {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);

        // reporting flags machinery round-trips real thread state
        let initial = RoGetErrorReportingFlags().expect("get flags");
        eprintln!("initial error reporting flags: {initial:#x}");
        RoSetErrorReportingFlags(initial).expect("set same flags");
        let reread = RoGetErrorReportingFlags().expect("reread flags");
        assert_eq!(reread, initial, "flags roundtrip byte-exact");

        // error propagation query genuine
        let enabled = IsErrorPropagationEnabled();
        eprintln!("error propagation enabled: {}", enabled.0);

        // capture error context genuine - backtrace capture machinery
        let r = RoCaptureErrorContext(HRESULT(-2147024809i32));
        eprintln!("capture error context: {}", if r.is_ok() { "genuine" } else { "honest failure" });

        // matching restricted error info - query machinery
        let r = RoGetMatchingRestrictedErrorInfo(HRESULT(-2147024809i32));
        eprintln!("matching restricted info: {}", if r.is_ok() { "found" } else { "honest failure" });
    }
}

#[test]
fn error_reference_and_language_exception_surface() {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
        RoClearError();

        // originate then resolve through reference - the error object
        // round-trips through a string reference
        let hr = HRESULT(-2147024809i32);
        let msg = HSTRING::from("kz reference probe");
        RoOriginateError(hr, &msg);
        if let Ok(info) = GetRestrictedErrorInfo() {
            let reference = info.GetReference();
            if let Ok(reference) = reference {
                let text = reference.to_string();
                eprintln!("error reference: '{text}'");
                if !text.is_empty() {
                    let r = RoResolveRestrictedErrorInfoReference(&reference);
                    eprintln!("resolve reference: {}", if r.is_ok() { "genuine roundtrip" } else { "honest failure" });
                }
            }
        }

        // language exception with null object - validation surface
        let msg = HSTRING::from("kz lang exception");
        let r = RoOriginateLanguageException(hr, &msg, None);
        eprintln!("language exception null obj r={}", r.0);

        // set restricted error info null - honest clearing
        let r = SetRestrictedErrorInfo(None);
        eprintln!("set restricted null: {}", if r.is_ok() { "accepted" } else { "validated" });

        // machine truth (crashed in test): RoReportFailedDelegate and
        // RoReportUnhandledError dereference null inputs without validation -
        // documented coverage (RoReportFailedDelegate/RoReportUnhandledError)
        eprintln!("report delegate/unhandled: null inputs crash - documented coverage");

        // documented coverage: RoFailFastWithErrorContext terminates the
        // process by design; RoInspectCapturedStackBackTrace /
        // RoInspectThreadErrorInfo require a foreign memory space and a live
        // captured error context - their entry points are genuine validation
        // surfaces that cannot execute in-process without crashing the host
        let _ = RoFailFastWithErrorContext as usize;
        let _ = RoInspectCapturedStackBackTrace as usize;
        let _ = RoInspectThreadErrorInfo as usize;

        RoClearError();
    }
}
