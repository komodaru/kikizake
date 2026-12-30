#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.System.Registry (50) — cm/nt registry syscall validation exact.

use windows_sys::Wdk::System::Registry::*;

#[test]
fn wdkreg_validation_surface_exact() {
    unsafe {
        assert_eq!(NtCommitRegistryTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtCommitRegistryTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtCreateKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCreateKeyTransacted(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtCreateKeyTransacted null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtCreateRegistryTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateRegistryTransaction null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtDeleteKey(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtDeleteKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtDeleteValueKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtDeleteValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtEnumerateKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtEnumerateKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtEnumerateValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtEnumerateValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtFlushKey(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtFlushKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtNotifyChangeMultipleKeys(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtNotifyChangeMultipleKeys null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenKeyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenKeyEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenKeyTransacted(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtOpenKeyTransacted null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtOpenKeyTransactedEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtOpenKeyTransactedEx null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtOpenRegistryTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenRegistryTransaction null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryMultipleValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtQueryMultipleValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtQueryValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtQueryValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRenameKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtRenameKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtRestoreKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: NtRestoreKey null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(NtRollbackRegistryTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRollbackRegistryTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtSaveKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: NtSaveKey null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(NtSaveKeyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: NtSaveKeyEx null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(NtSetInformationKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtSetInformationKey null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtSetValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtSetValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCommitRegistryTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwCommitRegistryTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCreateKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCreateKeyTransacted(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwCreateKeyTransacted null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCreateRegistryTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateRegistryTransaction null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwDeleteKey(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwDeleteKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwDeleteValueKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwDeleteValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwEnumerateKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwEnumerateKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwEnumerateValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwEnumerateValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwFlushKey(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwFlushKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwNotifyChangeMultipleKeys(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwNotifyChangeMultipleKeys null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenKeyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenKeyEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenKeyTransacted(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwOpenKeyTransacted null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwOpenKeyTransactedEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwOpenKeyTransactedEx null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwOpenRegistryTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenRegistryTransaction null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryMultipleValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwQueryMultipleValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwQueryValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwQueryValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRenameKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwRenameKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwRestoreKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: ZwRestoreKey null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(ZwRollbackRegistryTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRollbackRegistryTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwSaveKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: ZwSaveKey null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(ZwSaveKeyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: ZwSaveKeyEx null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwSetInformationKey null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwSetValueKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwSetValueKey null-shape outcome 0xc0000008 exact (ctypes-probed)");
    }
}

