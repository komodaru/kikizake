#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.DistributedFileSystem (22) — netapi32 dfs surface perfectly uniform:
// invalid-parameter 0x57 dominates the whole surface exact on null shapes.

use windows_sys::Win32::Storage::DistributedFileSystem::*;

#[test]
fn dfs_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): all 22 null shapes uniformly reject 0x57
        assert_eq!(NetDfsAdd(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsAdd null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsAddFtRoot(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsAddFtRoot null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsAddRootTarget(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsAddRootTarget null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsAddStdRoot(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsAddStdRoot null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsGetClientInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsGetClientInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsGetFtContainerSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsGetFtContainerSecurity null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsGetSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsGetSecurity null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsGetStdContainerSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsGetStdContainerSecurity null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsGetSupportedNamespaceVersion(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsGetSupportedNamespaceVersion null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsMove(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsMove null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsRemove(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsRemove null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsRemoveFtRoot(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsRemoveFtRoot null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsRemoveFtRootForced(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsRemoveFtRootForced null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsRemoveRootTarget(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsRemoveRootTarget null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsRemoveStdRoot(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsRemoveStdRoot null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsSetClientInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsSetClientInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsSetFtContainerSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsSetFtContainerSecurity null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsSetSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsSetSecurity null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NetDfsSetStdContainerSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NetDfsSetStdContainerSecurity null-shape outcome 0x57 exact (ctypes-probed)");
    }
}
