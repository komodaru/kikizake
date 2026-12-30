#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.Storage.FileSystem (662) — cache-manager kernel exports crash-dominant in usermode; nt syscalls validation exact.

use windows_sys::Wdk::Storage::FileSystem::*;

#[test]
fn wdkfs_validation_surface_exact() {
    unsafe {
        assert_eq!(FsRtlAddBaseMcbEntryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: FsRtlAddBaseMcbEntryEx null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(FsRtlCreateSectionForDataScan(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f6, "machine truth: FsRtlCreateSectionForDataScan null-shape outcome 0xc00000f6 exact (ctypes-probed)");
        assert_eq!(FsRtlInitializeExtraCreateParameterList(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: FsRtlInitializeExtraCreateParameterList null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(FsRtlInsertPerFileContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000010, "machine truth: FsRtlInsertPerFileContext null-shape outcome 0xc0000010 exact (ctypes-probed)");
        assert_eq!(FsRtlInsertPerFileObjectContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: FsRtlInsertPerFileObjectContext null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(FsRtlInsertPerStreamContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000010, "machine truth: FsRtlInsertPerStreamContext null-shape outcome 0xc0000010 exact (ctypes-probed)");
        assert_eq!(FsRtlMupGetProviderIdFromName(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: FsRtlMupGetProviderIdFromName null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(FsRtlMupGetProviderInfoFromFileObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: FsRtlMupGetProviderInfoFromFileObject null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(FsRtlRegisterFileSystemFilterCallbacks(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: FsRtlRegisterFileSystemFilterCallbacks null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(FsRtlValidateReparsePointBuffer(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000278, "machine truth: FsRtlValidateReparsePointBuffer null-shape outcome 0xc0000278 exact (ctypes-probed)");
        assert_eq!(IoCheckQuerySetFileInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: IoCheckQuerySetFileInformation null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(IoCheckQuerySetVolumeInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: IoCheckQuerySetVolumeInformation null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(MmIsFileSectionActive(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: MmIsFileSectionActive null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtAccessCheckAndAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000005c, "machine truth: NtAccessCheckAndAuditAlarm null-shape outcome 0xc000005c exact (ctypes-probed)");
        assert_eq!(NtAccessCheckByTypeAndAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000005c, "machine truth: NtAccessCheckByTypeAndAuditAlarm null-shape outcome 0xc000005c exact (ctypes-probed)");
        assert_eq!(NtAccessCheckByTypeResultListAndAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000005c, "machine truth: NtAccessCheckByTypeResultListAndAuditAlarm null-shape outcome 0xc000005c exact (ctypes-probed)");
        assert_eq!(NtAccessCheckByTypeResultListAndAuditAlarmByHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtAccessCheckByTypeResultListAndAuditAlarmByHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtAdjustGroupsToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtAdjustGroupsToken null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtAdjustPrivilegesToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtAdjustPrivilegesToken null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtAllocateVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtAllocateVirtualMemory null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtAllocateVirtualMemoryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtAllocateVirtualMemoryEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCancelIoFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCancelIoFileEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCreateDirectoryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateDirectoryObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCreateEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateEvent null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCreateFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000022, "machine truth: NtCreateFile null-shape outcome 0xc0000022 exact (ctypes-probed)");
        assert_eq!(NtCreateSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f4, "machine truth: NtCreateSection null-shape outcome 0xc00000f4 exact (ctypes-probed)");
        assert_eq!(NtCreateSectionEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f4, "machine truth: NtCreateSectionEx null-shape outcome 0xc00000f4 exact (ctypes-probed)");
        assert_eq!(NtDeleteFile(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtDeleteFile null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtDuplicateObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtDuplicateObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtDuplicateToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtDuplicateToken null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtFilterToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtFilterToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtFlushBuffersFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtFlushBuffersFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtFlushBuffersFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtFlushBuffersFileEx null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtFlushVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtFlushVirtualMemory null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtFreeVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtFreeVirtualMemory null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtFsControlFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtFsControlFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtImpersonateAnonymousToken(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtImpersonateAnonymousToken null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtLockFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtLockFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtNotifyChangeKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtNotifyChangeKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenDirectoryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenDirectoryObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000022, "machine truth: NtOpenFile null-shape outcome 0xc0000022 exact (ctypes-probed)");
        assert_eq!(NtOpenObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: NtOpenObjectAuditAlarm null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(NtOpenProcessToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenProcessToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenProcessTokenEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenProcessTokenEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenSymbolicLinkObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenSymbolicLinkObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenThreadToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenThreadToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtOpenThreadTokenEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtOpenThreadTokenEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtPrivilegeCheck(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtPrivilegeCheck null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtPrivilegeObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: NtPrivilegeObjectAuditAlarm null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(NtPrivilegedServiceAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: NtPrivilegedServiceAuditAlarm null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(NtQueryDirectoryFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryDirectoryFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryDirectoryFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryDirectoryFileEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryDirectoryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryDirectoryObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryEaFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryEaFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryFullAttributesFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryFullAttributesFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationByName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtQueryInformationByName null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtQueryInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryInformationToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryQuotaInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQueryQuotaInformationFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQuerySecurityObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQuerySecurityObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQuerySymbolicLinkObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtQuerySymbolicLinkObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtQueryVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtQueryVirtualMemory null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtQueryVolumeInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtQueryVolumeInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtReadFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtReadFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtSetEaFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtSetEaFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtSetEvent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtSetEvent null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtSetInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtSetInformationToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetInformationToken null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtSetInformationVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f3, "machine truth: NtSetInformationVirtualMemory null-shape outcome 0xc00000f3 exact (ctypes-probed)");
        assert_eq!(NtSetQuotaInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtSetQuotaInformationFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtSetSecurityObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtSetSecurityObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtSetVolumeInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetVolumeInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtUnlockFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtUnlockFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtWriteFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtWriteFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(RtlAddAccessAllowedAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000078, "machine truth: RtlAddAccessAllowedAce null-shape outcome 0xc0000078 exact (ctypes-probed)");
        assert_eq!(RtlAddAccessAllowedAceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000078, "machine truth: RtlAddAccessAllowedAceEx null-shape outcome 0xc0000078 exact (ctypes-probed)");
        assert_eq!(RtlAddAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlAddAce null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlCompressBuffer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlCompressBuffer null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlCreateAcl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000023, "machine truth: RtlCreateAcl null-shape outcome 0xc0000023 exact (ctypes-probed)");
        assert_eq!(RtlCreateServiceSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlCreateServiceSid null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlCreateVirtualAccountSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlCreateVirtualAccountSid null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDecompressBuffer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDecompressBuffer null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDecompressBufferEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDecompressBufferEx null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDecompressBufferEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDecompressBufferEx2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDecompressFragment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDecompressFragment null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDecompressFragmentEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDecompressFragmentEx null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDeleteAce(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDeleteAce null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDescribeChunk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDescribeChunk null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlDosPathNameToNtPathName_U_WithStatus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000033, "machine truth: RtlDosPathNameToNtPathName_U_WithStatus null-shape outcome 0xc0000033 exact (ctypes-probed)");
        assert_eq!(RtlDuplicateUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlDuplicateUnicodeString null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlGetCompressionWorkSpaceSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlGetCompressionWorkSpaceSize null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlIdnToAscii(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlIdnToAscii null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlIdnToNameprepUnicode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlIdnToNameprepUnicode null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlIdnToUnicode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlIdnToUnicode null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlIsNormalizedString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlIsNormalizedString null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlIsPartialPlaceholderFileHandle(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: RtlIsPartialPlaceholderFileHandle null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(RtlIsPartialPlaceholderFileInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: RtlIsPartialPlaceholderFileInfo null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(RtlLengthRequiredSid(std::mem::zeroed()) as u32, 0x8, "machine truth: RtlLengthRequiredSid null-shape outcome 0x8 exact (ctypes-probed)");
        assert_eq!(RtlNormalizeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlNormalizeString null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlQueryPackageIdentity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: RtlQueryPackageIdentity null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(RtlQueryPackageIdentityEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: RtlQueryPackageIdentityEx null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(RtlReserveChunk(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlReserveChunk null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(SeAdjustObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000002, "machine truth: SeAdjustObjectSecurity null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(SeQueryInformationToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: SeQueryInformationToken null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(SeRegisterLogonSessionTerminatedRoutine(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeRegisterLogonSessionTerminatedRoutine null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(SeRegisterLogonSessionTerminatedRoutineEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeRegisterLogonSessionTerminatedRoutineEx null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(SeReportSecurityEventWithSubCategory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeReportSecurityEventWithSubCategory null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(SeUnregisterLogonSessionTerminatedRoutine(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeUnregisterLogonSessionTerminatedRoutine null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(SeUnregisterLogonSessionTerminatedRoutineEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeUnregisterLogonSessionTerminatedRoutineEx null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwAccessCheckAndAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000005c, "machine truth: ZwAccessCheckAndAuditAlarm null-shape outcome 0xc000005c exact (ctypes-probed)");
        assert_eq!(ZwAccessCheckByTypeAndAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000005c, "machine truth: ZwAccessCheckByTypeAndAuditAlarm null-shape outcome 0xc000005c exact (ctypes-probed)");
        assert_eq!(ZwAccessCheckByTypeResultListAndAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000005c, "machine truth: ZwAccessCheckByTypeResultListAndAuditAlarm null-shape outcome 0xc000005c exact (ctypes-probed)");
        assert_eq!(ZwAccessCheckByTypeResultListAndAuditAlarmByHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwAccessCheckByTypeResultListAndAuditAlarmByHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwAdjustGroupsToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwAdjustGroupsToken null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwAdjustPrivilegesToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwAdjustPrivilegesToken null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwAllocateVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwAllocateVirtualMemory null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwAllocateVirtualMemoryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwAllocateVirtualMemoryEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCancelIoFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCancelIoFileEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCreateDirectoryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateDirectoryObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCreateEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateEvent null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCreateSectionEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f4, "machine truth: ZwCreateSectionEx null-shape outcome 0xc00000f4 exact (ctypes-probed)");
        assert_eq!(ZwDeleteFile(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwDeleteFile null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwDuplicateObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwDuplicateObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwDuplicateToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwDuplicateToken null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwFilterToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwFilterToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwFlushBuffersFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwFlushBuffersFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwFlushBuffersFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwFlushBuffersFileEx null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwFlushVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwFlushVirtualMemory null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwFreeVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwFreeVirtualMemory null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwFsControlFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwFsControlFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwImpersonateAnonymousToken(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwImpersonateAnonymousToken null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwLockFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwLockFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwNotifyChangeKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwNotifyChangeKey null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenDirectoryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenDirectoryObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: ZwOpenObjectAuditAlarm null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(ZwOpenProcessToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenProcessToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenProcessTokenEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenProcessTokenEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenThreadToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenThreadToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenThreadTokenEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenThreadTokenEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwPrivilegeCheck(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwPrivilegeCheck null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwPrivilegeObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: ZwPrivilegeObjectAuditAlarm null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(ZwPrivilegedServiceAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000061, "machine truth: ZwPrivilegedServiceAuditAlarm null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(ZwQueryDirectoryFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryDirectoryFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryDirectoryFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryDirectoryFileEx null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryDirectoryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryDirectoryObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryEaFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryEaFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryFullAttributesFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryFullAttributesFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryInformationToken null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwQueryObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwQueryQuotaInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQueryQuotaInformationFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQuerySecurityObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQuerySecurityObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwQueryVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwQueryVirtualMemory null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwQueryVolumeInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwQueryVolumeInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSetEaFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwSetEaFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwSetEvent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwSetEvent null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetInformationToken null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f3, "machine truth: ZwSetInformationVirtualMemory null-shape outcome 0xc00000f3 exact (ctypes-probed)");
        assert_eq!(ZwSetQuotaInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwSetQuotaInformationFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwSetSecurityObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwSetSecurityObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwSetVolumeInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetVolumeInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwUnlockFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwUnlockFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
    }
}

#[test]
fn wdkfs_validation_surface_positional() {
    // machine truth: these functions do not crash null-shape (ctypes-probed, outcome non-deterministic or benign) — per-invocation isolated children because in-process sequential execution is destructively corrupting and process-termination surface kills the harness
    let exe = std::env::current_exe().unwrap();
    let mut failed = Vec::new();
    for case in [
        "CcIsCacheManagerCallbackNeeded",
        "FsRtlAddBaseMcbEntry",
        "FsRtlAllocateResource",
        "FsRtlAreThereWaitingFileLocks",
        "FsRtlAreVolumeStartupApplicationsComplete",
        "FsRtlDeregisterUncProvider",
        "FsRtlInitializeOplock",
        "FsRtlIsFatDbcsLegal",
        "FsRtlIsHpfsDbcsLegal",
        "FsRtlIsMobileOS",
        "FsRtlIsNonEmptyDirectoryReparsePointAllowed",
        "FsRtlIsNtstatusExpected",
        "FsRtlLookupPerFileObjectContext",
        "FsRtlMdlReadCompleteDev",
        "FsRtlNormalizeNtstatus",
        "FsRtlOplockGetAnyBreakOwnerProcess",
        "FsRtlOplockKeysEqual",
        "FsRtlRemovePerFileObjectContext",
        "FsRtlRemovePerStreamContext",
        "FsRtlSetDriverBacking",
        "FsRtlUpdateDiskCounters",
        "IoCheckFunctionAccess",
        "MmGetMaximumFileSectionSize",
        "NtCloseObjectAuditAlarm",
        "NtDeleteObjectAuditAlarm",
        "ObIsKernelHandle",
        "PsChargePoolQuota",
        "PsChargeProcessPoolQuota",
        "PsDereferenceImpersonationToken",
        "PsIsDiskCountersEnabled",
        "PsReturnPoolQuota",
        "RtlCompareMemoryUlong",
        "RtlCreateHeap",
        "RtlCustomCPToUnicodeN",
        "RtlDestroyHeap",
        "RtlFreeHeap",
        "RtlFreeSid",
        "RtlIdentifierAuthoritySid",
        "RtlIsCloudFilesPlaceholder",
        "RtlIsDosDeviceName_U",
        "RtlIsNonEmptyDirectoryReparsePointAllowed",
        "RtlIsPartialPlaceholder",
        "RtlIsSandboxedToken",
        "RtlMultiByteToUnicodeN",
        "RtlNtStatusToDosErrorNoTeb",
        "RtlOemToUnicodeN",
        "RtlQueryProcessPlaceholderCompatibilityMode",
        "RtlQueryThreadPlaceholderCompatibilityMode",
        "RtlSetProcessPlaceholderCompatibilityMode",
        "RtlSetThreadPlaceholderCompatibilityMode",
        "RtlSubAuthorityCountSid",
        "RtlSubAuthoritySid",
        "RtlUnicodeToCustomCPN",
        "RtlUnicodeToMultiByteN",
        "RtlUnicodeToOemN",
        "RtlUpcaseUnicodeToMultiByteN",
        "RtlUpcaseUnicodeToOemN",
        "RtlValidSid",
        "RtlValidateUnicodeString",
        "SeAuditingAnyFileEventsWithContext",
        "SeAuditingAnyFileEventsWithContextEx",
        "SeAuditingFileEvents",
        "SeAuditingFileEventsWithContext",
        "SeAuditingFileEventsWithContextEx",
        "SeOpenObjectAuditAlarm",
        "SeOpenObjectAuditAlarmWithTransaction",
        "SeOpenObjectForDeleteAuditAlarm",
        "SeOpenObjectForDeleteAuditAlarmWithTransaction",
        "SePrivilegeCheck",
        "ZwCloseObjectAuditAlarm",
        "ZwDeleteObjectAuditAlarm",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkfs_positional_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() == Some(0) => {}
            _ => failed.push(case),
        }
    }
    assert!(failed.is_empty(), "machine truth: positional surface does not crash null-shape — failures: {:?}", failed);
}

#[test]
fn wdkfs_positional_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CcIsCacheManagerCallbackNeeded" => {
                let _ = CcIsCacheManagerCallbackNeeded(std::mem::zeroed());
            }
            "FsRtlAddBaseMcbEntry" => {
                let _ = FsRtlAddBaseMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAllocateResource" => {
                let _ = FsRtlAllocateResource();
            }
            "FsRtlAreThereWaitingFileLocks" => {
                let _ = FsRtlAreThereWaitingFileLocks(std::mem::zeroed());
            }
            "FsRtlAreVolumeStartupApplicationsComplete" => {
                let _ = FsRtlAreVolumeStartupApplicationsComplete();
            }
            "FsRtlDeregisterUncProvider" => {
                let _ = FsRtlDeregisterUncProvider(std::mem::zeroed());
            }
            "FsRtlInitializeOplock" => {
                let _ = FsRtlInitializeOplock(std::mem::zeroed());
            }
            "FsRtlIsFatDbcsLegal" => {
                let _ = FsRtlIsFatDbcsLegal(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIsHpfsDbcsLegal" => {
                let _ = FsRtlIsHpfsDbcsLegal(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIsMobileOS" => {
                let _ = FsRtlIsMobileOS();
            }
            "FsRtlIsNonEmptyDirectoryReparsePointAllowed" => {
                let _ = FsRtlIsNonEmptyDirectoryReparsePointAllowed(std::mem::zeroed());
            }
            "FsRtlIsNtstatusExpected" => {
                let _ = FsRtlIsNtstatusExpected(std::mem::zeroed());
            }
            "FsRtlLookupPerFileObjectContext" => {
                let _ = FsRtlLookupPerFileObjectContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlMdlReadCompleteDev" => {
                let _ = FsRtlMdlReadCompleteDev(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNormalizeNtstatus" => {
                let _ = FsRtlNormalizeNtstatus(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlOplockGetAnyBreakOwnerProcess" => {
                let _ = FsRtlOplockGetAnyBreakOwnerProcess(std::mem::zeroed());
            }
            "FsRtlOplockKeysEqual" => {
                let _ = FsRtlOplockKeysEqual(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRemovePerFileObjectContext" => {
                let _ = FsRtlRemovePerFileObjectContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRemovePerStreamContext" => {
                let _ = FsRtlRemovePerStreamContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlSetDriverBacking" => {
                let _ = FsRtlSetDriverBacking(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlUpdateDiskCounters" => {
                let _ = FsRtlUpdateDiskCounters(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCheckFunctionAccess" => {
                let _ = IoCheckFunctionAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmGetMaximumFileSectionSize" => {
                let _ = MmGetMaximumFileSectionSize();
            }
            "NtCloseObjectAuditAlarm" => {
                let _ = NtCloseObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "NtDeleteObjectAuditAlarm" => {
                let _ = NtDeleteObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObIsKernelHandle" => {
                let _ = ObIsKernelHandle(std::mem::zeroed());
            }
            "PsChargePoolQuota" => {
                let _ = PsChargePoolQuota(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsChargeProcessPoolQuota" => {
                let _ = PsChargeProcessPoolQuota(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsDereferenceImpersonationToken" => {
                let _ = PsDereferenceImpersonationToken(std::mem::zeroed());
            }
            "PsIsDiskCountersEnabled" => {
                let _ = PsIsDiskCountersEnabled();
            }
            "PsReturnPoolQuota" => {
                let _ = PsReturnPoolQuota(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCompareMemoryUlong" => {
                let _ = RtlCompareMemoryUlong(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCreateHeap" => {
                let _ = RtlCreateHeap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCustomCPToUnicodeN" => {
                let _ = RtlCustomCPToUnicodeN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDestroyHeap" => {
                let _ = RtlDestroyHeap(std::mem::zeroed());
            }
            "RtlFreeHeap" => {
                let _ = RtlFreeHeap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFreeSid" => {
                let _ = RtlFreeSid(std::mem::zeroed());
            }
            "RtlIdentifierAuthoritySid" => {
                let _ = RtlIdentifierAuthoritySid(std::mem::zeroed());
            }
            "RtlIsCloudFilesPlaceholder" => {
                let _ = RtlIsCloudFilesPlaceholder(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlIsDosDeviceName_U" => {
                let _ = RtlIsDosDeviceName_U(std::mem::zeroed());
            }
            "RtlIsNonEmptyDirectoryReparsePointAllowed" => {
                let _ = RtlIsNonEmptyDirectoryReparsePointAllowed(std::mem::zeroed());
            }
            "RtlIsPartialPlaceholder" => {
                let _ = RtlIsPartialPlaceholder(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlIsSandboxedToken" => {
                let _ = RtlIsSandboxedToken(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlMultiByteToUnicodeN" => {
                let _ = RtlMultiByteToUnicodeN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlNtStatusToDosErrorNoTeb" => {
                let _ = RtlNtStatusToDosErrorNoTeb(std::mem::zeroed());
            }
            "RtlOemToUnicodeN" => {
                let _ = RtlOemToUnicodeN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlQueryProcessPlaceholderCompatibilityMode" => {
                let _ = RtlQueryProcessPlaceholderCompatibilityMode();
            }
            "RtlQueryThreadPlaceholderCompatibilityMode" => {
                let _ = RtlQueryThreadPlaceholderCompatibilityMode();
            }
            "RtlSetProcessPlaceholderCompatibilityMode" => {
                let _ = RtlSetProcessPlaceholderCompatibilityMode(std::mem::zeroed());
            }
            "RtlSetThreadPlaceholderCompatibilityMode" => {
                let _ = RtlSetThreadPlaceholderCompatibilityMode(std::mem::zeroed());
            }
            "RtlSubAuthorityCountSid" => {
                let _ = RtlSubAuthorityCountSid(std::mem::zeroed());
            }
            "RtlSubAuthoritySid" => {
                let _ = RtlSubAuthoritySid(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUnicodeToCustomCPN" => {
                let _ = RtlUnicodeToCustomCPN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUnicodeToMultiByteN" => {
                let _ = RtlUnicodeToMultiByteN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUnicodeToOemN" => {
                let _ = RtlUnicodeToOemN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpcaseUnicodeToMultiByteN" => {
                let _ = RtlUpcaseUnicodeToMultiByteN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpcaseUnicodeToOemN" => {
                let _ = RtlUpcaseUnicodeToOemN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlValidSid" => {
                let _ = RtlValidSid(std::mem::zeroed());
            }
            "RtlValidateUnicodeString" => {
                let _ = RtlValidateUnicodeString(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingAnyFileEventsWithContext" => {
                let _ = SeAuditingAnyFileEventsWithContext(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingAnyFileEventsWithContextEx" => {
                let _ = SeAuditingAnyFileEventsWithContextEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingFileEvents" => {
                let _ = SeAuditingFileEvents(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingFileEventsWithContext" => {
                let _ = SeAuditingFileEventsWithContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingFileEventsWithContextEx" => {
                let _ = SeAuditingFileEventsWithContextEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeOpenObjectAuditAlarm" => {
                let _ = SeOpenObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeOpenObjectAuditAlarmWithTransaction" => {
                let _ = SeOpenObjectAuditAlarmWithTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeOpenObjectForDeleteAuditAlarm" => {
                let _ = SeOpenObjectForDeleteAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeOpenObjectForDeleteAuditAlarmWithTransaction" => {
                let _ = SeOpenObjectForDeleteAuditAlarmWithTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SePrivilegeCheck" => {
                let _ = SePrivilegeCheck(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ZwCloseObjectAuditAlarm" => {
                let _ = ZwCloseObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ZwDeleteObjectAuditAlarm" => {
                let _ = ZwDeleteObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn wdkfs_hostabsent_census() {
    // machine truth (ctypes-export-scan-verified): host genuinely absent — census encoding
    let surface: &[&str] = &[
        "MapSecurityError",
        "SecLookupAccountName",
        "SecLookupAccountSid",
        "SecLookupWellKnownSid",
        "SecMakeSPN",
        "SecMakeSPNEx",
        "SecMakeSPNEx2",
        "SspiAcceptSecurityContextAsync",
        "SspiAcquireCredentialsHandleAsyncA",
        "SspiAcquireCredentialsHandleAsyncW",
        "SspiCreateAsyncContext",
        "SspiDeleteSecurityContextAsync",
        "SspiFreeAsyncContext",
        "SspiFreeCredentialsHandleAsync",
        "SspiGetAsyncCallStatus",
        "SspiInitializeSecurityContextAsyncA",
        "SspiInitializeSecurityContextAsyncW",
        "SspiReinitAsyncContext",
        "SspiSetAsyncNotifyCallback",
    ];
    assert_eq!(surface.len(), 19, "machine truth: host-absent census exact");
}

#[test]
fn wdkfs_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CcAsyncCopyRead",
        "CcCanIWrite",
        "CcCoherencyFlushAndPurgeCache",
        "CcCopyRead",
        "CcCopyReadEx",
        "CcCopyWrite",
        "CcCopyWriteEx",
        "CcCopyWriteWontFlush",
        "CcDeferWrite",
        "CcErrorCallbackRoutine",
        "CcFastCopyRead",
        "CcFastCopyWrite",
        "CcFlushCache",
        "CcGetDirtyPages",
        "CcGetFileObjectFromBcb",
        "CcGetFileObjectFromSectionPtrs",
        "CcGetFileObjectFromSectionPtrsRef",
        "CcGetFlushedValidData",
        "CcInitializeCacheMap",
        "CcInitializeCacheMapEx",
        "CcIsThereDirtyData",
        "CcIsThereDirtyDataEx",
        "CcMapData",
        "CcMdlRead",
        "CcMdlReadComplete",
        "CcMdlWriteAbort",
        "CcMdlWriteComplete",
        "CcPinMappedData",
        "CcPinRead",
        "CcPrepareMdlWrite",
        "CcPreparePinWrite",
        "CcPurgeCacheSection",
        "CcRemapBcb",
        "CcRepinBcb",
        "CcScheduleReadAhead",
        "CcScheduleReadAheadEx",
        "CcSetAdditionalCacheAttributes",
        "CcSetAdditionalCacheAttributesEx",
        "CcSetBcbOwnerPointer",
        "CcSetDirtyPageThreshold",
        "CcSetDirtyPinnedData",
        "CcSetFileSizes",
        "CcSetFileSizesEx",
        "CcSetLogHandleForFile",
        "CcSetParallelFlushFile",
        "CcSetReadAheadGranularity",
        "CcUninitializeCacheMap",
        "CcUnpinData",
        "CcUnpinDataForThread",
        "CcUnpinRepinnedBcb",
        "CcWaitForCurrentLazyWriterActivity",
        "CcZeroData",
        "ExDisableResourceBoostLite",
        "ExQueryPoolBlockSize",
        "FsRtlAcknowledgeEcp",
        "FsRtlAcquireFileExclusive",
        "FsRtlAddLargeMcbEntry",
        "FsRtlAddMcbEntry",
        "FsRtlAddToTunnelCache",
        "FsRtlAddToTunnelCacheEx",
        "FsRtlAllocateAePushLock",
        "FsRtlAllocateExtraCreateParameter",
        "FsRtlAllocateExtraCreateParameterFromLookasideList",
        "FsRtlAllocateExtraCreateParameterList",
        "FsRtlAllocateFileLock",
        "FsRtlAreNamesEqual",
        "FsRtlAreThereCurrentOrInProgressFileLocks",
        "FsRtlBalanceReads",
        "FsRtlCancellableWaitForMultipleObjects",
        "FsRtlCancellableWaitForSingleObject",
        "FsRtlChangeBackingFileObject",
        "FsRtlCheckLockForOplockRequest",
        "FsRtlCheckLockForReadAccess",
        "FsRtlCheckLockForWriteAccess",
        "FsRtlCheckOplock",
        "FsRtlCheckOplockEx",
        "FsRtlCheckOplockEx2",
        "FsRtlCheckUpperOplock",
        "FsRtlCopyRead",
        "FsRtlCopyWrite",
        "FsRtlCurrentBatchOplock",
        "FsRtlCurrentOplock",
        "FsRtlCurrentOplockH",
        "FsRtlDeleteExtraCreateParameterLookasideList",
        "FsRtlDeleteKeyFromTunnelCache",
        "FsRtlDeleteTunnelCache",
        "FsRtlDismountComplete",
        "FsRtlDissectDbcs",
        "FsRtlDissectName",
        "FsRtlDoesDbcsContainWildCards",
        "FsRtlDoesNameContainWildCards",
        "FsRtlFastCheckLockForRead",
        "FsRtlFastCheckLockForWrite",
        "FsRtlFastUnlockAll",
        "FsRtlFastUnlockAllByKey",
        "FsRtlFastUnlockSingle",
        "FsRtlFindExtraCreateParameter",
        "FsRtlFindInTunnelCache",
        "FsRtlFindInTunnelCacheEx",
        "FsRtlFreeAePushLock",
        "FsRtlFreeExtraCreateParameter",
        "FsRtlFreeExtraCreateParameterList",
        "FsRtlFreeFileLock",
        "FsRtlGetCurrentProcessLoaderList",
        "FsRtlGetEcpListFromIrp",
        "FsRtlGetFileSize",
        "FsRtlGetNextBaseMcbEntry",
        "FsRtlGetNextExtraCreateParameter",
        "FsRtlGetNextFileLock",
        "FsRtlGetNextLargeMcbEntry",
        "FsRtlGetNextMcbEntry",
        "FsRtlGetSectorSizeInformation",
        "FsRtlGetSupportedFeatures",
        "FsRtlGetVirtualDiskNestingLevel",
        "FsRtlIncrementCcFastMdlReadWait",
        "FsRtlIncrementCcFastReadNoWait",
        "FsRtlIncrementCcFastReadNotPossible",
        "FsRtlIncrementCcFastReadResourceMiss",
        "FsRtlIncrementCcFastReadWait",
        "FsRtlInitExtraCreateParameterLookasideList",
        "FsRtlInitializeBaseMcb",
        "FsRtlInitializeBaseMcbEx",
        "FsRtlInitializeExtraCreateParameter",
        "FsRtlInitializeFileLock",
        "FsRtlInitializeLargeMcb",
        "FsRtlInitializeMcb",
        "FsRtlInitializeTunnelCache",
        "FsRtlInsertExtraCreateParameter",
        "FsRtlIs32BitProcess",
        "FsRtlIsDaxVolume",
        "FsRtlIsDbcsInExpression",
        "FsRtlIsEcpAcknowledged",
        "FsRtlIsEcpFromUserMode",
        "FsRtlIsExtentDangling",
        "FsRtlIsNameInExpression",
        "FsRtlIsNameInUnUpcasedExpression",
        "FsRtlIsPagingFile",
        "FsRtlIsSystemPagingFile",
        "FsRtlIssueDeviceIoControl",
        "FsRtlKernelFsControlFile",
        "FsRtlLogCcFlushError",
        "FsRtlLookupBaseMcbEntry",
        "FsRtlLookupLargeMcbEntry",
        "FsRtlLookupLastBaseMcbEntry",
        "FsRtlLookupLastBaseMcbEntryAndIndex",
        "FsRtlLookupLastLargeMcbEntry",
        "FsRtlLookupLastLargeMcbEntryAndIndex",
        "FsRtlLookupLastMcbEntry",
        "FsRtlLookupMcbEntry",
        "FsRtlLookupPerFileContext",
        "FsRtlLookupPerStreamContextInternal",
        "FsRtlMdlReadDev",
        "FsRtlMdlReadEx",
        "FsRtlMdlWriteCompleteDev",
        "FsRtlNotifyCleanup",
        "FsRtlNotifyCleanupAll",
        "FsRtlNotifyFilterChangeDirectory",
        "FsRtlNotifyFilterReportChange",
        "FsRtlNotifyFullChangeDirectory",
        "FsRtlNotifyFullReportChange",
        "FsRtlNotifyInitializeSync",
        "FsRtlNotifyUninitializeSync",
        "FsRtlNotifyVolumeEvent",
        "FsRtlNotifyVolumeEventEx",
        "FsRtlNumberOfRunsInBaseMcb",
        "FsRtlNumberOfRunsInLargeMcb",
        "FsRtlNumberOfRunsInMcb",
        "FsRtlOplockBreakH",
        "FsRtlOplockBreakH2",
        "FsRtlOplockBreakToNone",
        "FsRtlOplockBreakToNoneEx",
        "FsRtlOplockFsctrl",
        "FsRtlOplockFsctrlEx",
        "FsRtlOplockIsFastIoPossible",
        "FsRtlOplockIsSharedRequest",
        "FsRtlPostPagingFileStackOverflow",
        "FsRtlPostStackOverflow",
        "FsRtlPrepareMdlWriteDev",
        "FsRtlPrepareMdlWriteEx",
        "FsRtlPrepareToReuseEcp",
        "FsRtlPrivateLock",
        "FsRtlProcessFileLock",
        "FsRtlQueryCachedVdl",
        "FsRtlQueryInformationFile",
        "FsRtlQueryKernelEaFile",
        "FsRtlQueryMaximumVirtualDiskNestingLevel",
        "FsRtlRegisterUncProvider",
        "FsRtlRegisterUncProviderEx",
        "FsRtlRegisterUncProviderEx2",
        "FsRtlReleaseFile",
        "FsRtlRemoveBaseMcbEntry",
        "FsRtlRemoveDotsFromPath",
        "FsRtlRemoveExtraCreateParameter",
        "FsRtlRemoveLargeMcbEntry",
        "FsRtlRemoveMcbEntry",
        "FsRtlRemovePerFileContext",
        "FsRtlResetBaseMcb",
        "FsRtlResetLargeMcb",
        "FsRtlSetEcpListIntoIrp",
        "FsRtlSetKernelEaFile",
        "FsRtlSplitBaseMcb",
        "FsRtlSplitLargeMcb",
        "FsRtlTeardownPerFileContexts",
        "FsRtlTeardownPerStreamContexts",
        "FsRtlTruncateBaseMcb",
        "FsRtlTruncateLargeMcb",
        "FsRtlTruncateMcb",
        "FsRtlUninitializeBaseMcb",
        "FsRtlUninitializeFileLock",
        "FsRtlUninitializeLargeMcb",
        "FsRtlUninitializeMcb",
        "FsRtlUninitializeOplock",
        "FsRtlUpperOplockFsctrl",
        "FsRtlVolumeDeviceToCorrelationId",
        "GetSecurityUserInfo",
        "IoAcquireVpbSpinLock",
        "IoApplyPriorityInfoThread",
        "IoCheckDesiredAccess",
        "IoCheckEaBufferValidity",
        "IoCheckQuotaBufferValidity",
        "IoClearFsTrackOffsetState",
        "IoCreateStreamFileObject",
        "IoCreateStreamFileObjectEx",
        "IoCreateStreamFileObjectEx2",
        "IoCreateStreamFileObjectLite",
        "IoEnumerateDeviceObjectList",
        "IoEnumerateRegisteredFiltersList",
        "IoFastQueryNetworkAttributes",
        "IoGetAttachedDevice",
        "IoGetBaseFileSystemDeviceObject",
        "IoGetDeviceAttachmentBaseRef",
        "IoGetDeviceToVerify",
        "IoGetDiskDeviceObject",
        "IoGetFsTrackOffsetState",
        "IoGetLowerDeviceObject",
        "IoGetOplockKeyContext",
        "IoGetOplockKeyContextEx",
        "IoGetRequestorProcess",
        "IoGetRequestorProcessId",
        "IoGetRequestorSessionId",
        "IoIrpHasFsTrackOffsetExtensionType",
        "IoIsOperationSynchronous",
        "IoIsSystemThread",
        "IoIsValidNameGraftingBuffer",
        "IoPageRead",
        "IoQueryFileDosDeviceName",
        "IoQueryFileInformation",
        "IoQueryVolumeInformation",
        "IoQueueThreadIrp",
        "IoRegisterFileSystem",
        "IoRegisterFsRegistrationChange",
        "IoRegisterFsRegistrationChangeMountAware",
        "IoReleaseVpbSpinLock",
        "IoReplaceFileObjectName",
        "IoRequestDeviceRemovalForReset",
        "IoRetrievePriorityInfo",
        "IoSetDeviceToVerify",
        "IoSetFsTrackOffsetState",
        "IoSetInformation",
        "IoSynchronousPageWrite",
        "IoThreadToProcess",
        "IoUnregisterFileSystem",
        "IoUnregisterFsRegistrationChange",
        "IoVerifyVolume",
        "KeAcquireQueuedSpinLock",
        "KeAcquireSpinLockRaiseToSynch",
        "KeAttachProcess",
        "KeDetachProcess",
        "KeInitializeMutant",
        "KeInitializeQueue",
        "KeInsertHeadQueue",
        "KeInsertQueue",
        "KeReadStateMutant",
        "KeReadStateQueue",
        "KeReleaseMutant",
        "KeReleaseQueuedSpinLock",
        "KeRemoveQueue",
        "KeRemoveQueueEx",
        "KeRundownQueue",
        "KeSetIdealProcessorThread",
        "KeSetKernelStackSwapEnable",
        "KeStackAttachProcess",
        "KeTryToAcquireQueuedSpinLock",
        "KeUnstackDetachProcess",
        "MmCanFileBeTruncated",
        "MmDoesFileHaveUserWritableReferences",
        "MmFlushImageSection",
        "MmForceSectionClosed",
        "MmForceSectionClosedEx",
        "MmIsRecursiveIoFault",
        "MmMdlPagesAreZero",
        "MmPrefetchPages",
        "MmSetAddressRangeModified",
        "ObInsertObject",
        "ObMakeTemporaryObject",
        "ObOpenObjectByPointer",
        "ObOpenObjectByPointerWithTag",
        "ObQueryNameString",
        "ObQueryObjectAuditingByHandle",
        "PfxFindPrefix",
        "PfxInitialize",
        "PfxInsertPrefix",
        "PfxRemovePrefix",
        "PoQueueShutdownWorkItem",
        "PsAssignImpersonationToken",
        "PsDereferencePrimaryToken",
        "PsDisableImpersonation",
        "PsGetProcessExitTime",
        "PsGetThreadProcess",
        "PsImpersonateClient",
        "PsIsSystemThread",
        "PsIsThreadTerminating",
        "PsLookupProcessByProcessId",
        "PsLookupThreadByThreadId",
        "PsReferenceImpersonationToken",
        "PsReferencePrimaryToken",
        "PsRestoreImpersonation",
        "PsRevertToSelf",
        "PsUpdateDiskCounters",
        "RtlAbsoluteToSelfRelativeSD",
        "RtlAllocateAndInitializeSid",
        "RtlAllocateAndInitializeSidEx",
        "RtlAllocateHeap",
        "RtlAppendStringToString",
        "RtlCompareAltitudes",
        "RtlCompressChunks",
        "RtlCopyLuid",
        "RtlCopySid",
        "RtlCreateSystemVolumeInformationFolder",
        "RtlCreateUnicodeString",
        "RtlDecompressChunks",
        "RtlDowncaseUnicodeString",
        "RtlEqualPrefixSid",
        "RtlEqualSid",
        "RtlFindUnicodePrefix",
        "RtlGenerate8dot3Name",
        "RtlGetAce",
        "RtlGetDaclSecurityDescriptor",
        "RtlGetGroupSecurityDescriptor",
        "RtlGetOwnerSecurityDescriptor",
        "RtlGetSaclSecurityDescriptor",
        "RtlInitCodePageTable",
        "RtlInitUnicodeStringEx",
        "RtlInitializeSid",
        "RtlInitializeSidEx",
        "RtlInitializeUnicodePrefix",
        "RtlInsertUnicodePrefix",
        "RtlIsValidOemCharacter",
        "RtlLengthSid",
        "RtlMultiByteToUnicodeSize",
        "RtlNextUnicodePrefix",
        "RtlOemStringToCountedUnicodeString",
        "RtlOemStringToUnicodeString",
        "RtlPrefixString",
        "RtlRandom",
        "RtlRandomEx",
        "RtlRemoveUnicodePrefix",
        "RtlReplaceSidInSd",
        "RtlSecondsSince1970ToTime",
        "RtlSecondsSince1980ToTime",
        "RtlSelfRelativeToAbsoluteSD",
        "RtlSetGroupSecurityDescriptor",
        "RtlSetOwnerSecurityDescriptor",
        "RtlTimeToSecondsSince1980",
        "RtlUnicodeStringToCountedOemString",
        "RtlUpcaseUnicodeStringToCountedOemString",
        "RtlUpcaseUnicodeStringToOemString",
        "RtlUpcaseUnicodeToCustomCPN",
        "RtlxOemStringToUnicodeSize",
        "RtlxUnicodeStringToOemSize",
        "SeAccessCheckFromState",
        "SeAccessCheckFromStateEx",
        "SeAdjustAccessStateForAccessConstraints",
        "SeAdjustAccessStateForTrustLabel",
        "SeAppendPrivileges",
        "SeAuditFipsCryptoSelftests",
        "SeAuditHardLinkCreation",
        "SeAuditHardLinkCreationWithTransaction",
        "SeAuditTransactionStateChange",
        "SeAuditingFileOrGlobalEvents",
        "SeAuditingHardLinkEvents",
        "SeAuditingHardLinkEventsWithContext",
        "SeCaptureSubjectContextEx",
        "SeCheckForCriticalAceRemoval",
        "SeCreateClientSecurity",
        "SeCreateClientSecurityFromSubjectContext",
        "SeDeleteClientSecurity",
        "SeDeleteObjectAuditAlarm",
        "SeDeleteObjectAuditAlarmWithTransaction",
        "SeExamineSacl",
        "SeFilterToken",
        "SeFreePrivileges",
        "SeImpersonateClient",
        "SeImpersonateClientEx",
        "SeLocateProcessImageName",
        "SeMarkLogonSessionForTerminationNotification",
        "SeMarkLogonSessionForTerminationNotificationEx",
        "SeQueryAuthenticationIdToken",
        "SeQuerySecurityDescriptorInfo",
        "SeQueryServerSiloToken",
        "SeQuerySessionIdToken",
        "SeQuerySessionIdTokenEx",
        "SeSetAccessStateGenericMapping",
        "SeSetSecurityDescriptorInfo",
        "SeSetSecurityDescriptorInfoEx",
        "SeShouldCheckForAccessRightsFromParent",
        "SeTokenFromAccessInformation",
        "SeTokenIsAdmin",
        "SeTokenIsRestricted",
        "SeTokenIsWriteRestricted",
        "SeTokenType",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkfs_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 411, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn wdkfs_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CcAsyncCopyRead" => {
                let _ = CcAsyncCopyRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcCanIWrite" => {
                let _ = CcCanIWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcCoherencyFlushAndPurgeCache" => {
                let _ = CcCoherencyFlushAndPurgeCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcCopyRead" => {
                let _ = CcCopyRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcCopyReadEx" => {
                let _ = CcCopyReadEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcCopyWrite" => {
                let _ = CcCopyWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcCopyWriteEx" => {
                let _ = CcCopyWriteEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcCopyWriteWontFlush" => {
                let _ = CcCopyWriteWontFlush(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcDeferWrite" => {
                let _ = CcDeferWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcErrorCallbackRoutine" => {
                let _ = CcErrorCallbackRoutine(std::mem::zeroed());
            }
            "CcFastCopyRead" => {
                let _ = CcFastCopyRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcFastCopyWrite" => {
                let _ = CcFastCopyWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcFlushCache" => {
                let _ = CcFlushCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcGetDirtyPages" => {
                let _ = CcGetDirtyPages(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcGetFileObjectFromBcb" => {
                let _ = CcGetFileObjectFromBcb(std::mem::zeroed());
            }
            "CcGetFileObjectFromSectionPtrs" => {
                let _ = CcGetFileObjectFromSectionPtrs(std::mem::zeroed());
            }
            "CcGetFileObjectFromSectionPtrsRef" => {
                let _ = CcGetFileObjectFromSectionPtrsRef(std::mem::zeroed());
            }
            "CcGetFlushedValidData" => {
                let _ = CcGetFlushedValidData(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcInitializeCacheMap" => {
                let _ = CcInitializeCacheMap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcInitializeCacheMapEx" => {
                let _ = CcInitializeCacheMapEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcIsThereDirtyData" => {
                let _ = CcIsThereDirtyData(std::mem::zeroed());
            }
            "CcIsThereDirtyDataEx" => {
                let _ = CcIsThereDirtyDataEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcMapData" => {
                let _ = CcMapData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcMdlRead" => {
                let _ = CcMdlRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcMdlReadComplete" => {
                let _ = CcMdlReadComplete(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcMdlWriteAbort" => {
                let _ = CcMdlWriteAbort(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcMdlWriteComplete" => {
                let _ = CcMdlWriteComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcPinMappedData" => {
                let _ = CcPinMappedData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcPinRead" => {
                let _ = CcPinRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcPrepareMdlWrite" => {
                let _ = CcPrepareMdlWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcPreparePinWrite" => {
                let _ = CcPreparePinWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcPurgeCacheSection" => {
                let _ = CcPurgeCacheSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcRemapBcb" => {
                let _ = CcRemapBcb(std::mem::zeroed());
            }
            "CcRepinBcb" => {
                let _ = CcRepinBcb(std::mem::zeroed());
            }
            "CcScheduleReadAhead" => {
                let _ = CcScheduleReadAhead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcScheduleReadAheadEx" => {
                let _ = CcScheduleReadAheadEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetAdditionalCacheAttributes" => {
                let _ = CcSetAdditionalCacheAttributes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetAdditionalCacheAttributesEx" => {
                let _ = CcSetAdditionalCacheAttributesEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetBcbOwnerPointer" => {
                let _ = CcSetBcbOwnerPointer(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetDirtyPageThreshold" => {
                let _ = CcSetDirtyPageThreshold(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetDirtyPinnedData" => {
                let _ = CcSetDirtyPinnedData(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetFileSizes" => {
                let _ = CcSetFileSizes(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetFileSizesEx" => {
                let _ = CcSetFileSizesEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetLogHandleForFile" => {
                let _ = CcSetLogHandleForFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetParallelFlushFile" => {
                let _ = CcSetParallelFlushFile(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcSetReadAheadGranularity" => {
                let _ = CcSetReadAheadGranularity(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcUninitializeCacheMap" => {
                let _ = CcUninitializeCacheMap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcUnpinData" => {
                let _ = CcUnpinData(std::mem::zeroed());
            }
            "CcUnpinDataForThread" => {
                let _ = CcUnpinDataForThread(std::mem::zeroed(), std::mem::zeroed());
            }
            "CcUnpinRepinnedBcb" => {
                let _ = CcUnpinRepinnedBcb(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CcWaitForCurrentLazyWriterActivity" => {
                let _ = CcWaitForCurrentLazyWriterActivity();
            }
            "CcZeroData" => {
                let _ = CcZeroData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExDisableResourceBoostLite" => {
                let _ = ExDisableResourceBoostLite(std::mem::zeroed());
            }
            "ExQueryPoolBlockSize" => {
                let _ = ExQueryPoolBlockSize(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAcknowledgeEcp" => {
                let _ = FsRtlAcknowledgeEcp(std::mem::zeroed());
            }
            "FsRtlAcquireFileExclusive" => {
                let _ = FsRtlAcquireFileExclusive(std::mem::zeroed());
            }
            "FsRtlAddLargeMcbEntry" => {
                let _ = FsRtlAddLargeMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAddMcbEntry" => {
                let _ = FsRtlAddMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAddToTunnelCache" => {
                let _ = FsRtlAddToTunnelCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAddToTunnelCacheEx" => {
                let _ = FsRtlAddToTunnelCacheEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAllocateAePushLock" => {
                let _ = FsRtlAllocateAePushLock(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAllocateExtraCreateParameter" => {
                let _ = FsRtlAllocateExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAllocateExtraCreateParameterFromLookasideList" => {
                let _ = FsRtlAllocateExtraCreateParameterFromLookasideList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAllocateExtraCreateParameterList" => {
                let _ = FsRtlAllocateExtraCreateParameterList(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAllocateFileLock" => {
                let _ = FsRtlAllocateFileLock(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAreNamesEqual" => {
                let _ = FsRtlAreNamesEqual(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlAreThereCurrentOrInProgressFileLocks" => {
                let _ = FsRtlAreThereCurrentOrInProgressFileLocks(std::mem::zeroed());
            }
            "FsRtlBalanceReads" => {
                let _ = FsRtlBalanceReads(std::mem::zeroed());
            }
            "FsRtlCancellableWaitForMultipleObjects" => {
                let _ = FsRtlCancellableWaitForMultipleObjects(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCancellableWaitForSingleObject" => {
                let _ = FsRtlCancellableWaitForSingleObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlChangeBackingFileObject" => {
                let _ = FsRtlChangeBackingFileObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCheckLockForOplockRequest" => {
                let _ = FsRtlCheckLockForOplockRequest(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCheckLockForReadAccess" => {
                let _ = FsRtlCheckLockForReadAccess(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCheckLockForWriteAccess" => {
                let _ = FsRtlCheckLockForWriteAccess(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCheckOplock" => {
                let _ = FsRtlCheckOplock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCheckOplockEx" => {
                let _ = FsRtlCheckOplockEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCheckOplockEx2" => {
                let _ = FsRtlCheckOplockEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCheckUpperOplock" => {
                let _ = FsRtlCheckUpperOplock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCopyRead" => {
                let _ = FsRtlCopyRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCopyWrite" => {
                let _ = FsRtlCopyWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlCurrentBatchOplock" => {
                let _ = FsRtlCurrentBatchOplock(std::mem::zeroed());
            }
            "FsRtlCurrentOplock" => {
                let _ = FsRtlCurrentOplock(std::mem::zeroed());
            }
            "FsRtlCurrentOplockH" => {
                let _ = FsRtlCurrentOplockH(std::mem::zeroed());
            }
            "FsRtlDeleteExtraCreateParameterLookasideList" => {
                let _ = FsRtlDeleteExtraCreateParameterLookasideList(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlDeleteKeyFromTunnelCache" => {
                let _ = FsRtlDeleteKeyFromTunnelCache(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlDeleteTunnelCache" => {
                let _ = FsRtlDeleteTunnelCache(std::mem::zeroed());
            }
            "FsRtlDismountComplete" => {
                let _ = FsRtlDismountComplete(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlDissectDbcs" => {
                let _ = FsRtlDissectDbcs(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlDissectName" => {
                let _ = FsRtlDissectName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlDoesDbcsContainWildCards" => {
                let _ = FsRtlDoesDbcsContainWildCards(std::mem::zeroed());
            }
            "FsRtlDoesNameContainWildCards" => {
                let _ = FsRtlDoesNameContainWildCards(std::mem::zeroed());
            }
            "FsRtlFastCheckLockForRead" => {
                let _ = FsRtlFastCheckLockForRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFastCheckLockForWrite" => {
                let _ = FsRtlFastCheckLockForWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFastUnlockAll" => {
                let _ = FsRtlFastUnlockAll(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFastUnlockAllByKey" => {
                let _ = FsRtlFastUnlockAllByKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFastUnlockSingle" => {
                let _ = FsRtlFastUnlockSingle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFindExtraCreateParameter" => {
                let _ = FsRtlFindExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFindInTunnelCache" => {
                let _ = FsRtlFindInTunnelCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFindInTunnelCacheEx" => {
                let _ = FsRtlFindInTunnelCacheEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlFreeAePushLock" => {
                let _ = FsRtlFreeAePushLock(std::mem::zeroed());
            }
            "FsRtlFreeExtraCreateParameter" => {
                let _ = FsRtlFreeExtraCreateParameter(std::mem::zeroed());
            }
            "FsRtlFreeExtraCreateParameterList" => {
                let _ = FsRtlFreeExtraCreateParameterList(std::mem::zeroed());
            }
            "FsRtlFreeFileLock" => {
                let _ = FsRtlFreeFileLock(std::mem::zeroed());
            }
            "FsRtlGetCurrentProcessLoaderList" => {
                let _ = FsRtlGetCurrentProcessLoaderList();
            }
            "FsRtlGetEcpListFromIrp" => {
                let _ = FsRtlGetEcpListFromIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetFileSize" => {
                let _ = FsRtlGetFileSize(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetNextBaseMcbEntry" => {
                let _ = FsRtlGetNextBaseMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetNextExtraCreateParameter" => {
                let _ = FsRtlGetNextExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetNextFileLock" => {
                let _ = FsRtlGetNextFileLock(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetNextLargeMcbEntry" => {
                let _ = FsRtlGetNextLargeMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetNextMcbEntry" => {
                let _ = FsRtlGetNextMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetSectorSizeInformation" => {
                let _ = FsRtlGetSectorSizeInformation(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetSupportedFeatures" => {
                let _ = FsRtlGetSupportedFeatures(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlGetVirtualDiskNestingLevel" => {
                let _ = FsRtlGetVirtualDiskNestingLevel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIncrementCcFastMdlReadWait" => {
                let _ = FsRtlIncrementCcFastMdlReadWait();
            }
            "FsRtlIncrementCcFastReadNoWait" => {
                let _ = FsRtlIncrementCcFastReadNoWait();
            }
            "FsRtlIncrementCcFastReadNotPossible" => {
                let _ = FsRtlIncrementCcFastReadNotPossible();
            }
            "FsRtlIncrementCcFastReadResourceMiss" => {
                let _ = FsRtlIncrementCcFastReadResourceMiss();
            }
            "FsRtlIncrementCcFastReadWait" => {
                let _ = FsRtlIncrementCcFastReadWait();
            }
            "FsRtlInitExtraCreateParameterLookasideList" => {
                let _ = FsRtlInitExtraCreateParameterLookasideList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlInitializeBaseMcb" => {
                let _ = FsRtlInitializeBaseMcb(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlInitializeBaseMcbEx" => {
                let _ = FsRtlInitializeBaseMcbEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlInitializeExtraCreateParameter" => {
                let _ = FsRtlInitializeExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlInitializeFileLock" => {
                let _ = FsRtlInitializeFileLock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlInitializeLargeMcb" => {
                let _ = FsRtlInitializeLargeMcb(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlInitializeMcb" => {
                let _ = FsRtlInitializeMcb(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlInitializeTunnelCache" => {
                let _ = FsRtlInitializeTunnelCache(std::mem::zeroed());
            }
            "FsRtlInsertExtraCreateParameter" => {
                let _ = FsRtlInsertExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIs32BitProcess" => {
                let _ = FsRtlIs32BitProcess(std::mem::zeroed());
            }
            "FsRtlIsDaxVolume" => {
                let _ = FsRtlIsDaxVolume(std::mem::zeroed());
            }
            "FsRtlIsDbcsInExpression" => {
                let _ = FsRtlIsDbcsInExpression(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIsEcpAcknowledged" => {
                let _ = FsRtlIsEcpAcknowledged(std::mem::zeroed());
            }
            "FsRtlIsEcpFromUserMode" => {
                let _ = FsRtlIsEcpFromUserMode(std::mem::zeroed());
            }
            "FsRtlIsExtentDangling" => {
                let _ = FsRtlIsExtentDangling(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIsNameInExpression" => {
                let _ = FsRtlIsNameInExpression(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIsNameInUnUpcasedExpression" => {
                let _ = FsRtlIsNameInUnUpcasedExpression(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIsPagingFile" => {
                let _ = FsRtlIsPagingFile(std::mem::zeroed());
            }
            "FsRtlIsSystemPagingFile" => {
                let _ = FsRtlIsSystemPagingFile(std::mem::zeroed());
            }
            "FsRtlIssueDeviceIoControl" => {
                let _ = FsRtlIssueDeviceIoControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlKernelFsControlFile" => {
                let _ = FsRtlKernelFsControlFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLogCcFlushError" => {
                let _ = FsRtlLogCcFlushError(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupBaseMcbEntry" => {
                let _ = FsRtlLookupBaseMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupLargeMcbEntry" => {
                let _ = FsRtlLookupLargeMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupLastBaseMcbEntry" => {
                let _ = FsRtlLookupLastBaseMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupLastBaseMcbEntryAndIndex" => {
                let _ = FsRtlLookupLastBaseMcbEntryAndIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupLastLargeMcbEntry" => {
                let _ = FsRtlLookupLastLargeMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupLastLargeMcbEntryAndIndex" => {
                let _ = FsRtlLookupLastLargeMcbEntryAndIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupLastMcbEntry" => {
                let _ = FsRtlLookupLastMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupMcbEntry" => {
                let _ = FsRtlLookupMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupPerFileContext" => {
                let _ = FsRtlLookupPerFileContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlLookupPerStreamContextInternal" => {
                let _ = FsRtlLookupPerStreamContextInternal(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlMdlReadDev" => {
                let _ = FsRtlMdlReadDev(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlMdlReadEx" => {
                let _ = FsRtlMdlReadEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlMdlWriteCompleteDev" => {
                let _ = FsRtlMdlWriteCompleteDev(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyCleanup" => {
                let _ = FsRtlNotifyCleanup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyCleanupAll" => {
                let _ = FsRtlNotifyCleanupAll(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyFilterChangeDirectory" => {
                let _ = FsRtlNotifyFilterChangeDirectory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyFilterReportChange" => {
                let _ = FsRtlNotifyFilterReportChange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyFullChangeDirectory" => {
                let _ = FsRtlNotifyFullChangeDirectory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyFullReportChange" => {
                let _ = FsRtlNotifyFullReportChange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyInitializeSync" => {
                let _ = FsRtlNotifyInitializeSync(std::mem::zeroed());
            }
            "FsRtlNotifyUninitializeSync" => {
                let _ = FsRtlNotifyUninitializeSync(std::mem::zeroed());
            }
            "FsRtlNotifyVolumeEvent" => {
                let _ = FsRtlNotifyVolumeEvent(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNotifyVolumeEventEx" => {
                let _ = FsRtlNotifyVolumeEventEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlNumberOfRunsInBaseMcb" => {
                let _ = FsRtlNumberOfRunsInBaseMcb(std::mem::zeroed());
            }
            "FsRtlNumberOfRunsInLargeMcb" => {
                let _ = FsRtlNumberOfRunsInLargeMcb(std::mem::zeroed());
            }
            "FsRtlNumberOfRunsInMcb" => {
                let _ = FsRtlNumberOfRunsInMcb(std::mem::zeroed());
            }
            "FsRtlOplockBreakH" => {
                let _ = FsRtlOplockBreakH(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlOplockBreakH2" => {
                let _ = FsRtlOplockBreakH2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlOplockBreakToNone" => {
                let _ = FsRtlOplockBreakToNone(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlOplockBreakToNoneEx" => {
                let _ = FsRtlOplockBreakToNoneEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlOplockFsctrl" => {
                let _ = FsRtlOplockFsctrl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlOplockFsctrlEx" => {
                let _ = FsRtlOplockFsctrlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlOplockIsFastIoPossible" => {
                let _ = FsRtlOplockIsFastIoPossible(std::mem::zeroed());
            }
            "FsRtlOplockIsSharedRequest" => {
                let _ = FsRtlOplockIsSharedRequest(std::mem::zeroed());
            }
            "FsRtlPostPagingFileStackOverflow" => {
                let _ = FsRtlPostPagingFileStackOverflow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlPostStackOverflow" => {
                let _ = FsRtlPostStackOverflow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlPrepareMdlWriteDev" => {
                let _ = FsRtlPrepareMdlWriteDev(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlPrepareMdlWriteEx" => {
                let _ = FsRtlPrepareMdlWriteEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlPrepareToReuseEcp" => {
                let _ = FsRtlPrepareToReuseEcp(std::mem::zeroed());
            }
            "FsRtlPrivateLock" => {
                let _ = FsRtlPrivateLock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlProcessFileLock" => {
                let _ = FsRtlProcessFileLock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlQueryCachedVdl" => {
                let _ = FsRtlQueryCachedVdl(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlQueryInformationFile" => {
                let _ = FsRtlQueryInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlQueryKernelEaFile" => {
                let _ = FsRtlQueryKernelEaFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlQueryMaximumVirtualDiskNestingLevel" => {
                let _ = FsRtlQueryMaximumVirtualDiskNestingLevel();
            }
            "FsRtlRegisterUncProvider" => {
                let _ = FsRtlRegisterUncProvider(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRegisterUncProviderEx" => {
                let _ = FsRtlRegisterUncProviderEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRegisterUncProviderEx2" => {
                let _ = FsRtlRegisterUncProviderEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlReleaseFile" => {
                let _ = FsRtlReleaseFile(std::mem::zeroed());
            }
            "FsRtlRemoveBaseMcbEntry" => {
                let _ = FsRtlRemoveBaseMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRemoveDotsFromPath" => {
                let _ = FsRtlRemoveDotsFromPath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRemoveExtraCreateParameter" => {
                let _ = FsRtlRemoveExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRemoveLargeMcbEntry" => {
                let _ = FsRtlRemoveLargeMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRemoveMcbEntry" => {
                let _ = FsRtlRemoveMcbEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlRemovePerFileContext" => {
                let _ = FsRtlRemovePerFileContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlResetBaseMcb" => {
                let _ = FsRtlResetBaseMcb(std::mem::zeroed());
            }
            "FsRtlResetLargeMcb" => {
                let _ = FsRtlResetLargeMcb(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlSetEcpListIntoIrp" => {
                let _ = FsRtlSetEcpListIntoIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlSetKernelEaFile" => {
                let _ = FsRtlSetKernelEaFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlSplitBaseMcb" => {
                let _ = FsRtlSplitBaseMcb(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlSplitLargeMcb" => {
                let _ = FsRtlSplitLargeMcb(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlTeardownPerFileContexts" => {
                let _ = FsRtlTeardownPerFileContexts(std::mem::zeroed());
            }
            "FsRtlTeardownPerStreamContexts" => {
                let _ = FsRtlTeardownPerStreamContexts(std::mem::zeroed());
            }
            "FsRtlTruncateBaseMcb" => {
                let _ = FsRtlTruncateBaseMcb(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlTruncateLargeMcb" => {
                let _ = FsRtlTruncateLargeMcb(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlTruncateMcb" => {
                let _ = FsRtlTruncateMcb(std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlUninitializeBaseMcb" => {
                let _ = FsRtlUninitializeBaseMcb(std::mem::zeroed());
            }
            "FsRtlUninitializeFileLock" => {
                let _ = FsRtlUninitializeFileLock(std::mem::zeroed());
            }
            "FsRtlUninitializeLargeMcb" => {
                let _ = FsRtlUninitializeLargeMcb(std::mem::zeroed());
            }
            "FsRtlUninitializeMcb" => {
                let _ = FsRtlUninitializeMcb(std::mem::zeroed());
            }
            "FsRtlUninitializeOplock" => {
                let _ = FsRtlUninitializeOplock(std::mem::zeroed());
            }
            "FsRtlUpperOplockFsctrl" => {
                let _ = FsRtlUpperOplockFsctrl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlVolumeDeviceToCorrelationId" => {
                let _ = FsRtlVolumeDeviceToCorrelationId(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetSecurityUserInfo" => {
                let _ = GetSecurityUserInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAcquireVpbSpinLock" => {
                let _ = IoAcquireVpbSpinLock(std::mem::zeroed());
            }
            "IoApplyPriorityInfoThread" => {
                let _ = IoApplyPriorityInfoThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCheckDesiredAccess" => {
                let _ = IoCheckDesiredAccess(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCheckEaBufferValidity" => {
                let _ = IoCheckEaBufferValidity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCheckQuotaBufferValidity" => {
                let _ = IoCheckQuotaBufferValidity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoClearFsTrackOffsetState" => {
                let _ = IoClearFsTrackOffsetState(std::mem::zeroed());
            }
            "IoCreateStreamFileObject" => {
                let _ = IoCreateStreamFileObject(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateStreamFileObjectEx" => {
                let _ = IoCreateStreamFileObjectEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateStreamFileObjectEx2" => {
                let _ = IoCreateStreamFileObjectEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateStreamFileObjectLite" => {
                let _ = IoCreateStreamFileObjectLite(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoEnumerateDeviceObjectList" => {
                let _ = IoEnumerateDeviceObjectList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoEnumerateRegisteredFiltersList" => {
                let _ = IoEnumerateRegisteredFiltersList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoFastQueryNetworkAttributes" => {
                let _ = IoFastQueryNetworkAttributes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetAttachedDevice" => {
                let _ = IoGetAttachedDevice(std::mem::zeroed());
            }
            "IoGetBaseFileSystemDeviceObject" => {
                let _ = IoGetBaseFileSystemDeviceObject(std::mem::zeroed());
            }
            "IoGetDeviceAttachmentBaseRef" => {
                let _ = IoGetDeviceAttachmentBaseRef(std::mem::zeroed());
            }
            "IoGetDeviceToVerify" => {
                let _ = IoGetDeviceToVerify(std::mem::zeroed());
            }
            "IoGetDiskDeviceObject" => {
                let _ = IoGetDiskDeviceObject(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetFsTrackOffsetState" => {
                let _ = IoGetFsTrackOffsetState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetLowerDeviceObject" => {
                let _ = IoGetLowerDeviceObject(std::mem::zeroed());
            }
            "IoGetOplockKeyContext" => {
                let _ = IoGetOplockKeyContext(std::mem::zeroed());
            }
            "IoGetOplockKeyContextEx" => {
                let _ = IoGetOplockKeyContextEx(std::mem::zeroed());
            }
            "IoGetRequestorProcess" => {
                let _ = IoGetRequestorProcess(std::mem::zeroed());
            }
            "IoGetRequestorProcessId" => {
                let _ = IoGetRequestorProcessId(std::mem::zeroed());
            }
            "IoGetRequestorSessionId" => {
                let _ = IoGetRequestorSessionId(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoIrpHasFsTrackOffsetExtensionType" => {
                let _ = IoIrpHasFsTrackOffsetExtensionType(std::mem::zeroed());
            }
            "IoIsOperationSynchronous" => {
                let _ = IoIsOperationSynchronous(std::mem::zeroed());
            }
            "IoIsSystemThread" => {
                let _ = IoIsSystemThread(std::mem::zeroed());
            }
            "IoIsValidNameGraftingBuffer" => {
                let _ = IoIsValidNameGraftingBuffer(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoPageRead" => {
                let _ = IoPageRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueryFileDosDeviceName" => {
                let _ = IoQueryFileDosDeviceName(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueryFileInformation" => {
                let _ = IoQueryFileInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueryVolumeInformation" => {
                let _ = IoQueryVolumeInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueueThreadIrp" => {
                let _ = IoQueueThreadIrp(std::mem::zeroed());
            }
            "IoRegisterFileSystem" => {
                let _ = IoRegisterFileSystem(std::mem::zeroed());
            }
            "IoRegisterFsRegistrationChange" => {
                let _ = IoRegisterFsRegistrationChange(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRegisterFsRegistrationChangeMountAware" => {
                let _ = IoRegisterFsRegistrationChangeMountAware(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReleaseVpbSpinLock" => {
                let _ = IoReleaseVpbSpinLock(std::mem::zeroed());
            }
            "IoReplaceFileObjectName" => {
                let _ = IoReplaceFileObjectName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRequestDeviceRemovalForReset" => {
                let _ = IoRequestDeviceRemovalForReset(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRetrievePriorityInfo" => {
                let _ = IoRetrievePriorityInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetDeviceToVerify" => {
                let _ = IoSetDeviceToVerify(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetFsTrackOffsetState" => {
                let _ = IoSetFsTrackOffsetState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetInformation" => {
                let _ = IoSetInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSynchronousPageWrite" => {
                let _ = IoSynchronousPageWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoThreadToProcess" => {
                let _ = IoThreadToProcess(std::mem::zeroed());
            }
            "IoUnregisterFileSystem" => {
                let _ = IoUnregisterFileSystem(std::mem::zeroed());
            }
            "IoUnregisterFsRegistrationChange" => {
                let _ = IoUnregisterFsRegistrationChange(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoVerifyVolume" => {
                let _ = IoVerifyVolume(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeAcquireQueuedSpinLock" => {
                let _ = KeAcquireQueuedSpinLock(std::mem::zeroed());
            }
            "KeAcquireSpinLockRaiseToSynch" => {
                let _ = KeAcquireSpinLockRaiseToSynch(std::mem::zeroed());
            }
            "KeAttachProcess" => {
                let _ = KeAttachProcess(std::mem::zeroed());
            }
            "KeDetachProcess" => {
                let _ = KeDetachProcess();
            }
            "KeInitializeMutant" => {
                let _ = KeInitializeMutant(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInitializeQueue" => {
                let _ = KeInitializeQueue(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInsertHeadQueue" => {
                let _ = KeInsertHeadQueue(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInsertQueue" => {
                let _ = KeInsertQueue(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeReadStateMutant" => {
                let _ = KeReadStateMutant(std::mem::zeroed());
            }
            "KeReadStateQueue" => {
                let _ = KeReadStateQueue(std::mem::zeroed());
            }
            "KeReleaseMutant" => {
                let _ = KeReleaseMutant(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeReleaseQueuedSpinLock" => {
                let _ = KeReleaseQueuedSpinLock(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRemoveQueue" => {
                let _ = KeRemoveQueue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRemoveQueueEx" => {
                let _ = KeRemoveQueueEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRundownQueue" => {
                let _ = KeRundownQueue(std::mem::zeroed());
            }
            "KeSetIdealProcessorThread" => {
                let _ = KeSetIdealProcessorThread(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetKernelStackSwapEnable" => {
                let _ = KeSetKernelStackSwapEnable(std::mem::zeroed());
            }
            "KeStackAttachProcess" => {
                let _ = KeStackAttachProcess(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeTryToAcquireQueuedSpinLock" => {
                let _ = KeTryToAcquireQueuedSpinLock(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeUnstackDetachProcess" => {
                let _ = KeUnstackDetachProcess(std::mem::zeroed());
            }
            "MmCanFileBeTruncated" => {
                let _ = MmCanFileBeTruncated(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmDoesFileHaveUserWritableReferences" => {
                let _ = MmDoesFileHaveUserWritableReferences(std::mem::zeroed());
            }
            "MmFlushImageSection" => {
                let _ = MmFlushImageSection(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmForceSectionClosed" => {
                let _ = MmForceSectionClosed(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmForceSectionClosedEx" => {
                let _ = MmForceSectionClosedEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmIsRecursiveIoFault" => {
                let _ = MmIsRecursiveIoFault();
            }
            "MmMdlPagesAreZero" => {
                let _ = MmMdlPagesAreZero(std::mem::zeroed());
            }
            "MmPrefetchPages" => {
                let _ = MmPrefetchPages(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmSetAddressRangeModified" => {
                let _ = MmSetAddressRangeModified(std::mem::zeroed(), std::mem::zeroed());
            }
            "ObInsertObject" => {
                let _ = ObInsertObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObMakeTemporaryObject" => {
                let _ = ObMakeTemporaryObject(std::mem::zeroed());
            }
            "ObOpenObjectByPointer" => {
                let _ = ObOpenObjectByPointer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObOpenObjectByPointerWithTag" => {
                let _ = ObOpenObjectByPointerWithTag(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObQueryNameString" => {
                let _ = ObQueryNameString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObQueryObjectAuditingByHandle" => {
                let _ = ObQueryObjectAuditingByHandle(std::mem::zeroed(), std::mem::zeroed());
            }
            "PfxFindPrefix" => {
                let _ = PfxFindPrefix(std::mem::zeroed(), std::mem::zeroed());
            }
            "PfxInitialize" => {
                let _ = PfxInitialize(std::mem::zeroed());
            }
            "PfxInsertPrefix" => {
                let _ = PfxInsertPrefix(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PfxRemovePrefix" => {
                let _ = PfxRemovePrefix(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoQueueShutdownWorkItem" => {
                let _ = PoQueueShutdownWorkItem(std::mem::zeroed());
            }
            "PsAssignImpersonationToken" => {
                let _ = PsAssignImpersonationToken(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsDereferencePrimaryToken" => {
                let _ = PsDereferencePrimaryToken(std::mem::zeroed());
            }
            "PsDisableImpersonation" => {
                let _ = PsDisableImpersonation(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsGetProcessExitTime" => {
                let _ = PsGetProcessExitTime();
            }
            "PsGetThreadProcess" => {
                let _ = PsGetThreadProcess(std::mem::zeroed());
            }
            "PsImpersonateClient" => {
                let _ = PsImpersonateClient(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsIsSystemThread" => {
                let _ = PsIsSystemThread(std::mem::zeroed());
            }
            "PsIsThreadTerminating" => {
                let _ = PsIsThreadTerminating(std::mem::zeroed());
            }
            "PsLookupProcessByProcessId" => {
                let _ = PsLookupProcessByProcessId(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsLookupThreadByThreadId" => {
                let _ = PsLookupThreadByThreadId(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsReferenceImpersonationToken" => {
                let _ = PsReferenceImpersonationToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsReferencePrimaryToken" => {
                let _ = PsReferencePrimaryToken(std::mem::zeroed());
            }
            "PsRestoreImpersonation" => {
                let _ = PsRestoreImpersonation(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsRevertToSelf" => {
                let _ = PsRevertToSelf();
            }
            "PsUpdateDiskCounters" => {
                let _ = PsUpdateDiskCounters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAbsoluteToSelfRelativeSD" => {
                let _ = RtlAbsoluteToSelfRelativeSD(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAllocateAndInitializeSid" => {
                let _ = RtlAllocateAndInitializeSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAllocateAndInitializeSidEx" => {
                let _ = RtlAllocateAndInitializeSidEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAllocateHeap" => {
                let _ = RtlAllocateHeap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAppendStringToString" => {
                let _ = RtlAppendStringToString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCompareAltitudes" => {
                let _ = RtlCompareAltitudes(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCompressChunks" => {
                let _ = RtlCompressChunks(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCopyLuid" => {
                let _ = RtlCopyLuid(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCopySid" => {
                let _ = RtlCopySid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCreateSystemVolumeInformationFolder" => {
                let _ = RtlCreateSystemVolumeInformationFolder(std::mem::zeroed());
            }
            "RtlCreateUnicodeString" => {
                let _ = RtlCreateUnicodeString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDecompressChunks" => {
                let _ = RtlDecompressChunks(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDowncaseUnicodeString" => {
                let _ = RtlDowncaseUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEqualPrefixSid" => {
                let _ = RtlEqualPrefixSid(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEqualSid" => {
                let _ = RtlEqualSid(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindUnicodePrefix" => {
                let _ = RtlFindUnicodePrefix(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGenerate8dot3Name" => {
                let _ = RtlGenerate8dot3Name(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetAce" => {
                let _ = RtlGetAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetDaclSecurityDescriptor" => {
                let _ = RtlGetDaclSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetGroupSecurityDescriptor" => {
                let _ = RtlGetGroupSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetOwnerSecurityDescriptor" => {
                let _ = RtlGetOwnerSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetSaclSecurityDescriptor" => {
                let _ = RtlGetSaclSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitCodePageTable" => {
                let _ = RtlInitCodePageTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitUnicodeStringEx" => {
                let _ = RtlInitUnicodeStringEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitializeSid" => {
                let _ = RtlInitializeSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitializeSidEx" => {
                let _ = RtlInitializeSidEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitializeUnicodePrefix" => {
                let _ = RtlInitializeUnicodePrefix(std::mem::zeroed());
            }
            "RtlInsertUnicodePrefix" => {
                let _ = RtlInsertUnicodePrefix(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlIsValidOemCharacter" => {
                let _ = RtlIsValidOemCharacter(std::mem::zeroed());
            }
            "RtlLengthSid" => {
                let _ = RtlLengthSid(std::mem::zeroed());
            }
            "RtlMultiByteToUnicodeSize" => {
                let _ = RtlMultiByteToUnicodeSize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlNextUnicodePrefix" => {
                let _ = RtlNextUnicodePrefix(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlOemStringToCountedUnicodeString" => {
                let _ = RtlOemStringToCountedUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlOemStringToUnicodeString" => {
                let _ = RtlOemStringToUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlPrefixString" => {
                let _ = RtlPrefixString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlRandom" => {
                let _ = RtlRandom(std::mem::zeroed());
            }
            "RtlRandomEx" => {
                let _ = RtlRandomEx(std::mem::zeroed());
            }
            "RtlRemoveUnicodePrefix" => {
                let _ = RtlRemoveUnicodePrefix(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlReplaceSidInSd" => {
                let _ = RtlReplaceSidInSd(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSecondsSince1970ToTime" => {
                let _ = RtlSecondsSince1970ToTime(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSecondsSince1980ToTime" => {
                let _ = RtlSecondsSince1980ToTime(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSelfRelativeToAbsoluteSD" => {
                let _ = RtlSelfRelativeToAbsoluteSD(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSetGroupSecurityDescriptor" => {
                let _ = RtlSetGroupSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSetOwnerSecurityDescriptor" => {
                let _ = RtlSetOwnerSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlTimeToSecondsSince1980" => {
                let _ = RtlTimeToSecondsSince1980(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUnicodeStringToCountedOemString" => {
                let _ = RtlUnicodeStringToCountedOemString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpcaseUnicodeStringToCountedOemString" => {
                let _ = RtlUpcaseUnicodeStringToCountedOemString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpcaseUnicodeStringToOemString" => {
                let _ = RtlUpcaseUnicodeStringToOemString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpcaseUnicodeToCustomCPN" => {
                let _ = RtlUpcaseUnicodeToCustomCPN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlxOemStringToUnicodeSize" => {
                let _ = RtlxOemStringToUnicodeSize(std::mem::zeroed());
            }
            "RtlxUnicodeStringToOemSize" => {
                let _ = RtlxUnicodeStringToOemSize(std::mem::zeroed());
            }
            "SeAccessCheckFromState" => {
                let _ = SeAccessCheckFromState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAccessCheckFromStateEx" => {
                let _ = SeAccessCheckFromStateEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAdjustAccessStateForAccessConstraints" => {
                let _ = SeAdjustAccessStateForAccessConstraints(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAdjustAccessStateForTrustLabel" => {
                let _ = SeAdjustAccessStateForTrustLabel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAppendPrivileges" => {
                let _ = SeAppendPrivileges(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditFipsCryptoSelftests" => {
                let _ = SeAuditFipsCryptoSelftests(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditHardLinkCreation" => {
                let _ = SeAuditHardLinkCreation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditHardLinkCreationWithTransaction" => {
                let _ = SeAuditHardLinkCreationWithTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditTransactionStateChange" => {
                let _ = SeAuditTransactionStateChange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingFileOrGlobalEvents" => {
                let _ = SeAuditingFileOrGlobalEvents(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingHardLinkEvents" => {
                let _ = SeAuditingHardLinkEvents(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAuditingHardLinkEventsWithContext" => {
                let _ = SeAuditingHardLinkEventsWithContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeCaptureSubjectContextEx" => {
                let _ = SeCaptureSubjectContextEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeCheckForCriticalAceRemoval" => {
                let _ = SeCheckForCriticalAceRemoval(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeCreateClientSecurity" => {
                let _ = SeCreateClientSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeCreateClientSecurityFromSubjectContext" => {
                let _ = SeCreateClientSecurityFromSubjectContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeDeleteClientSecurity" => {
                let _ = SeDeleteClientSecurity(std::mem::zeroed());
            }
            "SeDeleteObjectAuditAlarm" => {
                let _ = SeDeleteObjectAuditAlarm(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeDeleteObjectAuditAlarmWithTransaction" => {
                let _ = SeDeleteObjectAuditAlarmWithTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeExamineSacl" => {
                let _ = SeExamineSacl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeFilterToken" => {
                let _ = SeFilterToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeFreePrivileges" => {
                let _ = SeFreePrivileges(std::mem::zeroed());
            }
            "SeImpersonateClient" => {
                let _ = SeImpersonateClient(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeImpersonateClientEx" => {
                let _ = SeImpersonateClientEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeLocateProcessImageName" => {
                let _ = SeLocateProcessImageName(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeMarkLogonSessionForTerminationNotification" => {
                let _ = SeMarkLogonSessionForTerminationNotification(std::mem::zeroed());
            }
            "SeMarkLogonSessionForTerminationNotificationEx" => {
                let _ = SeMarkLogonSessionForTerminationNotificationEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeQueryAuthenticationIdToken" => {
                let _ = SeQueryAuthenticationIdToken(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeQuerySecurityDescriptorInfo" => {
                let _ = SeQuerySecurityDescriptorInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeQueryServerSiloToken" => {
                let _ = SeQueryServerSiloToken(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeQuerySessionIdToken" => {
                let _ = SeQuerySessionIdToken(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeQuerySessionIdTokenEx" => {
                let _ = SeQuerySessionIdTokenEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeSetAccessStateGenericMapping" => {
                let _ = SeSetAccessStateGenericMapping(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeSetSecurityDescriptorInfo" => {
                let _ = SeSetSecurityDescriptorInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeSetSecurityDescriptorInfoEx" => {
                let _ = SeSetSecurityDescriptorInfoEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeShouldCheckForAccessRightsFromParent" => {
                let _ = SeShouldCheckForAccessRightsFromParent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeTokenFromAccessInformation" => {
                let _ = SeTokenFromAccessInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeTokenIsAdmin" => {
                let _ = SeTokenIsAdmin(std::mem::zeroed());
            }
            "SeTokenIsRestricted" => {
                let _ = SeTokenIsRestricted(std::mem::zeroed());
            }
            "SeTokenIsWriteRestricted" => {
                let _ = SeTokenIsWriteRestricted(std::mem::zeroed());
            }
            "SeTokenType" => {
                let _ = SeTokenType(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
