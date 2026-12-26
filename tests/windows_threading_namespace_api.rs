#![cfg(windows)]

use std::process::Command;
use std::ptr;

use windows_sys::Win32::Foundation::{GetLastError, HANDLE};
use windows_sys::Win32::Security::{
    CreateWellKnownSid, WinBuiltinUsersSid, WinLowLabelSid, SECURITY_MAX_SID_SIZE,
};
use windows_sys::Win32::System::Threading::*;

fn well_known_sid(kind: i32) -> [u8; SECURITY_MAX_SID_SIZE as usize] {
    unsafe {
        let mut sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
        let mut length = SECURITY_MAX_SID_SIZE;
        assert_ne!(
            CreateWellKnownSid(
                kind,
                ptr::null_mut(),
                sid.as_mut_ptr() as *mut core::ffi::c_void,
                &mut length,
            ),
            0
        );
        assert!(length as usize <= sid.len());
        sid
    }
}

fn add_users_and_low_integrity(boundary: &mut HANDLE) {
    unsafe {
        let mut users_sid = well_known_sid(WinBuiltinUsersSid);
        assert_ne!(
            AddSIDToBoundaryDescriptor(boundary, users_sid.as_mut_ptr() as *mut core::ffi::c_void),
            0
        );
        let mut low_sid = well_known_sid(WinLowLabelSid);
        assert_ne!(
            AddIntegrityLabelToBoundaryDescriptor(
                boundary,
                low_sid.as_mut_ptr() as *mut core::ffi::c_void,
            ),
            0
        );
    }
}

macro_rules! create_private_namespace {
    ($create_boundary:ident, $create_namespace:ident, $boundary_name:expr, $alias_prefix:expr) => {{
        unsafe {
            let mut boundary = $create_boundary($boundary_name.as_ptr(), 0);
            assert!(!boundary.is_null());
            add_users_and_low_integrity(&mut boundary);
            let created = $create_namespace(
                ptr::null(),
                boundary as *const core::ffi::c_void,
                $alias_prefix.as_ptr(),
            );
            if created.is_null() {
                panic!("CreatePrivateNamespace failed: {}", GetLastError());
            }
            (boundary, created)
        }
    }};
}

macro_rules! open_private_namespace {
    ($create_boundary:ident, $open_namespace:ident, $boundary_name:expr, $alias_prefix:expr) => {{
        unsafe {
            let mut boundary = $create_boundary($boundary_name.as_ptr(), 0);
            assert!(!boundary.is_null());
            add_users_and_low_integrity(&mut boundary);
            let opened =
                $open_namespace(boundary as *const core::ffi::c_void, $alias_prefix.as_ptr());
            if opened.is_null() {
                panic!("OpenPrivateNamespace failed: {}", GetLastError());
            }
            assert!(ClosePrivateNamespace(opened, 0));
            DeleteBoundaryDescriptor(boundary);
        }
    }};
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn run_open_child(kind: &str, boundary_name: &str, alias_prefix: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let output = Command::new(exe)
        .arg("private_namespace_child_opens_one")
        .arg("--exact")
        .arg("--ignored")
        .arg("--nocapture")
        .env("KIKIZAKE_NS_KIND", kind)
        .env("KIKIZAKE_NS_BOUNDARY", boundary_name)
        .env("KIKIZAKE_NS_PREFIX", alias_prefix)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "child exited with {:?}: {}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

#[test]
fn private_namespaces_round_trip_through_wide_and_ansi_apis() {
    let pid = std::process::id();
    let wide_name_text = format!("boundary-kz-{pid}-w");
    let wide_prefix_text = format!("namespace-kz-{pid}-w");
    let wide_name = wide(&wide_name_text);
    let wide_prefix = wide(&wide_prefix_text);
    let (wide_boundary, wide_created) = create_private_namespace!(
        CreateBoundaryDescriptorW,
        CreatePrivateNamespaceW,
        wide_name,
        wide_prefix
    );

    let ansi_name_text = format!("boundary-kz-{pid}-a");
    let ansi_prefix_text = format!("namespace-kz-{pid}-a");
    let ansi_name = format!("{ansi_name_text}\0");
    let ansi_prefix = format!("{ansi_prefix_text}\0");
    let (ansi_boundary, ansi_created) = create_private_namespace!(
        CreateBoundaryDescriptorA,
        CreatePrivateNamespaceA,
        ansi_name,
        ansi_prefix
    );

    let wide_result = run_open_child("w", &wide_name_text, &wide_prefix_text);
    let ansi_result = run_open_child("a", &ansi_name_text, &ansi_prefix_text);

    unsafe {
        assert!(ClosePrivateNamespace(
            wide_created,
            PRIVATE_NAMESPACE_FLAG_DESTROY
        ));
        DeleteBoundaryDescriptor(wide_boundary);
        assert!(ClosePrivateNamespace(
            ansi_created,
            PRIVATE_NAMESPACE_FLAG_DESTROY
        ));
        DeleteBoundaryDescriptor(ansi_boundary);
    }

    wide_result.unwrap();
    ansi_result.unwrap();
}

#[test]
#[ignore]
fn private_namespace_child_opens_one() {
    let kind = std::env::var("KIKIZAKE_NS_KIND").unwrap();
    let boundary_name = std::env::var("KIKIZAKE_NS_BOUNDARY").unwrap();
    let alias_prefix = std::env::var("KIKIZAKE_NS_PREFIX").unwrap();
    match kind.as_str() {
        "w" => {
            let boundary_name = wide(&boundary_name);
            let alias_prefix = wide(&alias_prefix);
            open_private_namespace!(
                CreateBoundaryDescriptorW,
                OpenPrivateNamespaceW,
                boundary_name,
                alias_prefix
            );
        }
        "a" => {
            let boundary_name = format!("{boundary_name}\0");
            let alias_prefix = format!("{alias_prefix}\0");
            open_private_namespace!(
                CreateBoundaryDescriptorA,
                OpenPrivateNamespaceA,
                boundary_name,
                alias_prefix
            );
        }
        _ => panic!("unknown namespace encoding kind"),
    }
}
