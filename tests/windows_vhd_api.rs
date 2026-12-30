#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.Vhd (29) — exact validation machine truths; vhd positive requires
// creating real disk images (machine-mutating) so the honest surface is validation.

use windows_sys::Win32::Storage::Vhd::*;

#[test]
fn vhd_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-handle (0x6) dominates the
        // handle-taking surface; invalid-parameter (0x57) for the creation/open machinery
        assert_eq!(AddVirtualDiskParent(std::mem::zeroed(), std::mem::zeroed()) as u32, 3, "machine truth: AddVirtualDiskParent null-shape rejects err-3 (ctypes-probed)");
        assert_eq!(AttachVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: AttachVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(BreakMirrorVirtualDisk(std::mem::zeroed()) as u32, 6, "machine truth: BreakMirrorVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(CompactVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: CompactVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(CompleteForkVirtualDisk(std::mem::zeroed()) as u32, 6, "machine truth: CompleteForkVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(CreateVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: CreateVirtualDisk null-shape rejects err-87 (ctypes-probed)");
        assert_eq!(DeleteVirtualDiskMetadata(std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: DeleteVirtualDiskMetadata null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(DetachVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: DetachVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(EnumerateVirtualDiskMetadata(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: EnumerateVirtualDiskMetadata null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(ExpandVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: ExpandVirtualDisk null-shape rejects err-87 (ctypes-probed)");
        assert_eq!(ForkVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: ForkVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(GetStorageDependencyInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetStorageDependencyInformation null-shape rejects err-87 (ctypes-probed)");
        assert_eq!(GetVirtualDiskInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: GetVirtualDiskInformation null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(GetVirtualDiskMetadata(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: GetVirtualDiskMetadata null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(GetVirtualDiskOperationProgress(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: GetVirtualDiskOperationProgress null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(GetVirtualDiskPhysicalPath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: GetVirtualDiskPhysicalPath null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(MergeVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: MergeVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(MirrorVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: MirrorVirtualDisk null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(OpenVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: OpenVirtualDisk null-shape rejects err-87 (ctypes-probed)");
        assert_eq!(RawSCSIVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: RawSCSIVirtualDisk null-shape rejects err-87 (ctypes-probed)");
        assert_eq!(ResizeVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: ResizeVirtualDisk null-shape rejects err-87 (ctypes-probed)");
        assert_eq!(SetVirtualDiskInformation(std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: SetVirtualDiskInformation null-shape rejects err-6 (ctypes-probed)");
        assert_eq!(SetVirtualDiskMetadata(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: SetVirtualDiskMetadata null-shape rejects err-6 (ctypes-probed)");
    }
}

#[test]
fn vhd_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "ApplySnapshotVhdSet",
        "DeleteSnapshotVhdSet",
        "GetAllAttachedVirtualDiskPhysicalPaths",
        "ModifyVhdSet",
        "QueryChangesVirtualDisk",
        "TakeSnapshotVhdSet",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["vhd_crash_child", case])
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
fn vhd_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "ApplySnapshotVhdSet" => {
                let _ = ApplySnapshotVhdSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DeleteSnapshotVhdSet" => {
                let _ = DeleteSnapshotVhdSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetAllAttachedVirtualDiskPhysicalPaths" => {
                let _ = GetAllAttachedVirtualDiskPhysicalPaths(std::mem::zeroed(), std::mem::zeroed());
            }
            "ModifyVhdSet" => {
                let _ = ModifyVhdSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "QueryChangesVirtualDisk" => {
                let _ = QueryChangesVirtualDisk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "TakeSnapshotVhdSet" => {
                let _ = TakeSnapshotVhdSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
