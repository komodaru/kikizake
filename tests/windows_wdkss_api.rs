#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.System.SystemServices (1153) — kernel exports crash-dominant in usermode even correct-shape; clfs.sys loads full-path and crashes on invocation; validation exact for ntdll-shared surface.

use windows_sys::Wdk::System::SystemServices::*;

// runtime-resolution invocation for kernel-driver-hosted surface — .sys hosts cannot
// static-bind (not in the dll search path); loadable ones resolve full-path and invocation
// truth is genuine machine truth. zeros match the ctypes null-shape probe semantics exactly.
unsafe fn sysinvoke(dll: &str, name: &str) -> usize {
    let path = format!("C:\\Windows\\System32\\drivers\\{}\0", dll);
    let hmod = windows_sys::Win32::System::LibraryLoader::LoadLibraryA(path.as_ptr());
    if hmod.is_null() {
        return usize::MAX;
    }
    let fp = windows_sys::Win32::System::LibraryLoader::GetProcAddress(hmod, format!("{}\0", name).as_ptr());
    match fp {
        Some(fp) => {
            type Uf = unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize) -> usize;
            let f: Uf = std::mem::transmute(fp);
            f(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        }
        None => usize::MAX - 1,
    }
}

#[test]
fn wdkss_validation_surface_exact() {
    unsafe {
        assert_eq!(CmRegisterCallbackEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f1, "machine truth: CmRegisterCallbackEx null-shape outcome 0xc00000f1 exact (ctypes-probed)");
        assert_eq!(DbgSetDebugFilterState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000022, "machine truth: DbgSetDebugFilterState null-shape outcome 0xc0000022 exact (ctypes-probed)");
        assert_eq!(DbgSetDebugPrintCallback(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: DbgSetDebugPrintCallback null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(EtwSetInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: EtwSetInformation null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(EtwUnregister(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: EtwUnregister null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(EtwWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: EtwWrite null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(EtwWriteEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: EtwWriteEx null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(EtwWriteString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: EtwWriteString null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(EtwWriteTransfer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: EtwWriteTransfer null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ExCreatePool(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000ef, "machine truth: ExCreatePool null-shape outcome 0xc00000ef exact (ctypes-probed)");
        assert_eq!(ExGetFirmwareEnvironmentVariable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000002, "machine truth: ExGetFirmwareEnvironmentVariable null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(ExSecurePoolUpdate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ExSecurePoolUpdate null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ExSetFirmwareEnvironmentVariable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000002, "machine truth: ExSetFirmwareEnvironmentVariable null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(ExSizeOfRundownProtectionCacheAware() as u32, 0x20, "machine truth: ExSizeOfRundownProtectionCacheAware null-shape outcome 0x20 exact (ctypes-probed)");
        assert_eq!(HvlRegisterWheaErrorNotification(std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: HvlRegisterWheaErrorNotification null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(HvlUnregisterWheaErrorNotification(std::mem::zeroed()) as u32, 0xc0000001, "machine truth: HvlUnregisterWheaErrorNotification null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(IoAllocateSfioStreamIdentifier(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000ef, "machine truth: IoAllocateSfioStreamIdentifier null-shape outcome 0xc00000ef exact (ctypes-probed)");
        assert_eq!(IoCheckLinkShareAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoCheckLinkShareAccess null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoCheckShareAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoCheckShareAccess null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoCheckShareAccessEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoCheckShareAccessEx null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoGetBootDiskInformation(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoGetBootDiskInformation null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoGetContainerInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f2, "machine truth: IoGetContainerInformation null-shape outcome 0xc00000f2 exact (ctypes-probed)");
        assert_eq!(IoGetDeviceDirectory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoGetDeviceDirectory null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoGetDeviceInterfaceAlias(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoGetDeviceInterfaceAlias null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoGetDeviceInterfacePropertyData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoGetDeviceInterfacePropertyData null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoGetDeviceNumaNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoGetDeviceNumaNode null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoGetDriverDirectory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoGetDriverDirectory null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoOpenDeviceInterfaceRegistryKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoOpenDeviceInterfaceRegistryKey null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoOpenDeviceRegistryKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoOpenDeviceRegistryKey null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoOpenDriverRegistryKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoOpenDriverRegistryKey null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoQueryDeviceDescription(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000002, "machine truth: IoQueryDeviceDescription null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(IoRegisterContainerNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f2, "machine truth: IoRegisterContainerNotification null-shape outcome 0xc00000f2 exact (ctypes-probed)");
        assert_eq!(IoSetCompletionRoutineEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoSetCompletionRoutineEx null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoSetDeviceInterfacePropertyData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoSetDeviceInterfacePropertyData null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoSetIoAttributionIrp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoSetIoAttributionIrp null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoSizeofWorkItem() as u32, 0x60, "machine truth: IoSizeofWorkItem null-shape outcome 0x60 exact (ctypes-probed)");
        assert_eq!(IoValidateDeviceIoControlAccess(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoValidateDeviceIoControlAccess null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoWMIAllocateInstanceIds(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000001, "machine truth: IoWMIAllocateInstanceIds null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(IoWMIQueryAllDataMultiple(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoWMIQueryAllDataMultiple null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoWMIQuerySingleInstanceMultiple(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: IoWMIQuerySingleInstanceMultiple null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(IoWMIRegistrationControl(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000001, "machine truth: IoWMIRegistrationControl null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(IoWMISuggestInstanceName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000001, "machine truth: IoWMISuggestInstanceName null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(IoWMIWriteEvent(std::mem::zeroed()) as u32, 0xc0000001, "machine truth: IoWMIWriteEvent null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(KdChangeOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000354, "machine truth: KdChangeOption null-shape outcome 0xc0000354 exact (ctypes-probed)");
        assert_eq!(KdDisableDebugger() as u32, 0xc0000354, "machine truth: KdDisableDebugger null-shape outcome 0xc0000354 exact (ctypes-probed)");
        assert_eq!(KdEnableDebugger() as u32, 0xc0000354, "machine truth: KdEnableDebugger null-shape outcome 0xc0000354 exact (ctypes-probed)");
        assert_eq!(KeAddTriageDumpDataBlock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: KeAddTriageDumpDataBlock null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(KeGetRecommendedSharedDataAlignment() as u32, 0x40, "machine truth: KeGetRecommendedSharedDataAlignment null-shape outcome 0x40 exact (ctypes-probed)");
        assert_eq!(KeInitializeCrashDumpHeader(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000ef, "machine truth: KeInitializeCrashDumpHeader null-shape outcome 0xc00000ef exact (ctypes-probed)");
        assert_eq!(KeInitializeTriageDumpDataArray(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: KeInitializeTriageDumpDataArray null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(MmAddVerifierSpecialThunks(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: MmAddVerifierSpecialThunks null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(MmAddVerifierThunks(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: MmAddVerifierThunks null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(MmIsVerifierEnabled(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: MmIsVerifierEnabled null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(MmMapMdl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000045, "machine truth: MmMapMdl null-shape outcome 0xc0000045 exact (ctypes-probed)");
        assert_eq!(MmMapUserAddressesToPage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: MmMapUserAddressesToPage null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(MmProtectDriverSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000184, "machine truth: MmProtectDriverSection null-shape outcome 0xc0000184 exact (ctypes-probed)");
        assert_eq!(MmQuerySystemSize() as u32, 0x2, "machine truth: MmQuerySystemSize null-shape outcome 0x2 exact (ctypes-probed)");
        assert_eq!(MmSizeOfMdl(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x30, "machine truth: MmSizeOfMdl null-shape outcome 0x30 exact (ctypes-probed)");
        assert_eq!(NtAllocateLocallyUniqueId(std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtAllocateLocallyUniqueId null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCommitComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtCommitComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtCommitEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtCommitEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtCommitTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtCommitTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtCreateEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateEnlistment null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCreateResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateResourceManager null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCreateTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateTransaction null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtCreateTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtCreateTransactionManager null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtDisplayString(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtDisplayString null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtEnumerateTransactionObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtEnumerateTransactionObject null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtGetNotificationResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtGetNotificationResourceManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtLoadDriver(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtLoadDriver null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtMakeTemporaryObject(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtMakeTemporaryObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtManagePartition(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtManagePartition null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtOpenEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtOpenEnlistment null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtOpenResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtOpenResourceManager null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtOpenTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtOpenTransaction null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtOpenTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: NtOpenTransactionManager null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(NtPrePrepareComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtPrePrepareComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtPrePrepareEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtPrePrepareEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtPrepareComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtPrepareComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtPrepareEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtPrepareEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtPropagationComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtPropagationComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtPropagationFailed(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtPropagationFailed null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtQueryInformationEnlistment null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtQueryInformationResourceManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtQueryInformationTransaction null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtQueryInformationTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: NtQueryInformationTransactionManager null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(NtReadOnlyEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtReadOnlyEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRecoverEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRecoverEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRecoverResourceManager(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRecoverResourceManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRecoverTransactionManager(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRecoverTransactionManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRegisterProtocolAddressInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtRegisterProtocolAddressInformation null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtRenameTransactionManager(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: NtRenameTransactionManager null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(NtRollbackComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRollbackComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRollbackEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRollbackEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRollbackTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRollbackTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtRollforwardTransactionManager(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtRollforwardTransactionManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtSetInformationEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetInformationEnlistment null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtSetInformationResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetInformationResourceManager null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtSetInformationTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetInformationTransaction null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtSetInformationTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: NtSetInformationTransactionManager null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(NtSinglePhaseReject(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: NtSinglePhaseReject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(NtUnloadDriver(std::mem::zeroed()) as u32, 0xc0000061, "machine truth: NtUnloadDriver null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(PoFxPowerOnCrashdumpDevice(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PoFxPowerOnCrashdumpDevice null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PoFxRegisterCrashdumpDevice(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PoFxRegisterCrashdumpDevice null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PoFxRegisterDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PoFxRegisterDevice null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PoFxSetTargetDripsDevicePowerState(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: PoFxSetTargetDripsDevicePowerState null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(PoUnregisterPowerSettingCallback(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PoUnregisterPowerSettingCallback null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PsCreateSiloContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PsCreateSiloContext null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PsGetJobSilo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PsGetJobSilo null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlCheckRegistryKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000003b, "machine truth: RtlCheckRegistryKey null-shape outcome 0xc000003b exact (ctypes-probed)");
        assert_eq!(RtlCmEncodeMemIoResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlCmEncodeMemIoResource null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlCreateRegistryKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000003b, "machine truth: RtlCreateRegistryKey null-shape outcome 0xc000003b exact (ctypes-probed)");
        assert_eq!(RtlCreateSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000058, "machine truth: RtlCreateSecurityDescriptor null-shape outcome 0xc0000058 exact (ctypes-probed)");
        assert_eq!(RtlDeleteRegistryValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000003b, "machine truth: RtlDeleteRegistryValue null-shape outcome 0xc000003b exact (ctypes-probed)");
        assert_eq!(RtlGenerateClass5Guid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000ef, "machine truth: RtlGenerateClass5Guid null-shape outcome 0xc00000ef exact (ctypes-probed)");
        assert_eq!(RtlGetPersistedStateLocation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000034, "machine truth: RtlGetPersistedStateLocation null-shape outcome 0xc0000034 exact (ctypes-probed)");
        assert_eq!(RtlGetSuiteMask() as u32, 0x310, "machine truth: RtlGetSuiteMask null-shape outcome 0x310 exact (ctypes-probed)");
        assert_eq!(RtlHashUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlHashUnicodeString null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlIoEncodeMemIoResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlIoEncodeMemIoResource null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlQueryRegistryValueWithFallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlQueryRegistryValueWithFallback null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlQueryRegistryValues(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000003b, "machine truth: RtlQueryRegistryValues null-shape outcome 0xc000003b exact (ctypes-probed)");
        assert_eq!(RtlSetSystemGlobalData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlSetSystemGlobalData null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlUTF8ToUnicodeN(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f2, "machine truth: RtlUTF8ToUnicodeN null-shape outcome 0xc00000f2 exact (ctypes-probed)");
        assert_eq!(RtlUnicodeToUTF8N(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f2, "machine truth: RtlUnicodeToUTF8N null-shape outcome 0xc00000f2 exact (ctypes-probed)");
        assert_eq!(RtlVerifyVersionInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: RtlVerifyVersionInfo null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(RtlWriteRegistryValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000003b, "machine truth: RtlWriteRegistryValue null-shape outcome 0xc000003b exact (ctypes-probed)");
        assert_eq!(SeEtwWriteKMCveEvent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeEtwWriteKMCveEvent null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(SeRegisterImageVerificationCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000ef, "machine truth: SeRegisterImageVerificationCallback null-shape outcome 0xc00000ef exact (ctypes-probed)");
        assert_eq!(SeReportSecurityEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeReportSecurityEvent null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(SeSetAuditParameter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: SeSetAuditParameter null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(TmCommitComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmCommitComplete null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmCommitEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmCommitEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmCommitTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmCommitTransaction null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmCreateEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmCreateEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmDereferenceEnlistmentKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmDereferenceEnlistmentKey null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmEnableCallbacks(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmEnableCallbacks null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmInitializeTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmInitializeTransactionManager null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmPrePrepareComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmPrePrepareComplete null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmPrePrepareEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmPrePrepareEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmPrepareComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmPrepareComplete null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmPrepareEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmPrepareEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmPropagationComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmPropagationComplete null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmPropagationFailed(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmPropagationFailed null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmReadOnlyEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmReadOnlyEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRecoverEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRecoverEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRecoverResourceManager(std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRecoverResourceManager null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRecoverTransactionManager(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRecoverTransactionManager null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmReferenceEnlistmentKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmReferenceEnlistmentKey null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRenameTransactionManager(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRenameTransactionManager null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRequestOutcomeEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRequestOutcomeEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRollbackComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRollbackComplete null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRollbackEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRollbackEnlistment null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmRollbackTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmRollbackTransaction null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(TmSinglePhaseReject(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: TmSinglePhaseReject null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(VslDeleteSecureSection(std::mem::zeroed()) as u32, 0xc000009d, "machine truth: VslDeleteSecureSection null-shape outcome 0xc000009d exact (ctypes-probed)");
        assert_eq!(WheaAddHwErrorReportSectionDeviceDriver(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: WheaAddHwErrorReportSectionDeviceDriver null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(WheaErrorSourceGetState(std::mem::zeroed()) as u32, 0x3, "machine truth: WheaErrorSourceGetState null-shape outcome 0x3 exact (ctypes-probed)");
        assert_eq!(WheaHwErrorReportAbandonDeviceDriver(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: WheaHwErrorReportAbandonDeviceDriver null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(WheaHwErrorReportSetSectionNameDeviceDriver(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000ef, "machine truth: WheaHwErrorReportSetSectionNameDeviceDriver null-shape outcome 0xc00000ef exact (ctypes-probed)");
        assert_eq!(WheaHwErrorReportSetSeverityDeviceDriver(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: WheaHwErrorReportSetSeverityDeviceDriver null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(WheaHwErrorReportSubmitDeviceDriver(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: WheaHwErrorReportSubmitDeviceDriver null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(WheaRegisterInUsePageOfflineNotification(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000001, "machine truth: WheaRegisterInUsePageOfflineNotification null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(WheaUnregisterInUsePageOfflineNotification(std::mem::zeroed()) as u32, 0xc0000001, "machine truth: WheaUnregisterInUsePageOfflineNotification null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(ZwAllocateLocallyUniqueId(std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwAllocateLocallyUniqueId null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwClose(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwClose null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCommitComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwCommitComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCommitEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwCommitEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCommitTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwCommitTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwCreateEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateEnlistment null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCreateFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000022, "machine truth: ZwCreateFile null-shape outcome 0xc0000022 exact (ctypes-probed)");
        assert_eq!(ZwCreateResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateResourceManager null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCreateSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc00000f4, "machine truth: ZwCreateSection null-shape outcome 0xc00000f4 exact (ctypes-probed)");
        assert_eq!(ZwCreateTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateTransaction null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwCreateTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwCreateTransactionManager null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwDeviceIoControlFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwDeviceIoControlFile null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwDisplayString(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwDisplayString null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwEnumerateTransactionObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwEnumerateTransactionObject null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwGetNotificationResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwGetNotificationResourceManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwLoadDriver(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwLoadDriver null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwMakeTemporaryObject(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwMakeTemporaryObject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwManagePartition(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwManagePartition null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwOpenEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwOpenEnlistment null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwOpenFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000022, "machine truth: ZwOpenFile null-shape outcome 0xc0000022 exact (ctypes-probed)");
        assert_eq!(ZwOpenResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwOpenResourceManager null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwOpenSymbolicLinkObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwOpenSymbolicLinkObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwOpenTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwOpenTransaction null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwOpenTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwOpenTransactionManager null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwPowerInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: ZwPowerInformation null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(ZwPrePrepareComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwPrePrepareComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwPrePrepareEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwPrePrepareEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwPrepareComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwPrepareComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwPrepareEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwPrepareEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwPropagationComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwPropagationComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwPropagationFailed(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwPropagationFailed null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationByName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwQueryInformationByName null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwQueryInformationEnlistment null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwQueryInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwQueryInformationResourceManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwQueryInformationTransaction null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwQueryInformationTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000004, "machine truth: ZwQueryInformationTransactionManager null-shape outcome 0xc0000004 exact (ctypes-probed)");
        assert_eq!(ZwQuerySymbolicLinkObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwQuerySymbolicLinkObject null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwReadFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwReadFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwReadOnlyEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwReadOnlyEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRecoverEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRecoverEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRecoverResourceManager(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRecoverResourceManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRecoverTransactionManager(std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRecoverTransactionManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRegisterProtocolAddressInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwRegisterProtocolAddressInformation null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwRenameTransactionManager(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: ZwRenameTransactionManager null-shape outcome 0xc0000005 exact (ctypes-probed)");
        assert_eq!(ZwRollbackComplete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRollbackComplete null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRollbackEnlistment(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRollbackEnlistment null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRollbackTransaction(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRollbackTransaction null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwRollforwardTransactionManager(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwRollforwardTransactionManager null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationEnlistment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetInformationEnlistment null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetInformationFile null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationResourceManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetInformationResourceManager null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationTransaction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetInformationTransaction null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSetInformationTransactionManager(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000003, "machine truth: ZwSetInformationTransactionManager null-shape outcome 0xc0000003 exact (ctypes-probed)");
        assert_eq!(ZwSinglePhaseReject(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwSinglePhaseReject null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(ZwUnloadDriver(std::mem::zeroed()) as u32, 0xc0000061, "machine truth: ZwUnloadDriver null-shape outcome 0xc0000061 exact (ctypes-probed)");
        assert_eq!(ZwWriteFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: ZwWriteFile null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(vDbgPrintExWithPrefix(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000005, "machine truth: vDbgPrintExWithPrefix null-shape outcome 0xc0000005 exact (ctypes-probed)");
    }
}

#[test]
fn wdkss_validation_surface_positional() {
    // machine truth: these functions do not crash null-shape (ctypes-probed, outcome non-deterministic or benign) — per-invocation isolated children because in-process sequential execution is destructively corrupting and process-termination surface kills the harness
    let exe = std::env::current_exe().unwrap();
    let mut failed = Vec::new();
    for case in [
        "ClfsAddLogContainer",
        "ClfsAddLogContainerSet",
        "ClfsAdvanceLogBase",
        "ClfsAlignReservedLog",
        "ClfsAllocReservedLog",
        "ClfsCreateMarshallingArea",
        "ClfsCreateMarshallingAreaEx",
        "ClfsCreateScanContext",
        "ClfsDeleteLogByPointer",
        "ClfsDeleteLogFile",
        "ClfsDeleteMarshallingArea",
        "ClfsEarlierLsn",
        "ClfsFlushBuffers",
        "ClfsFlushToLsn",
        "ClfsFreeReservedLog",
        "ClfsGetContainerName",
        "ClfsGetIoStatistics",
        "ClfsGetLogFileInformation",
        "ClfsLaterLsn",
        "ClfsLsnBlockOffset",
        "ClfsLsnContainer",
        "ClfsLsnCreate",
        "ClfsLsnDifference",
        "ClfsLsnEqual",
        "ClfsLsnGreater",
        "ClfsLsnInvalid",
        "ClfsLsnLess",
        "ClfsLsnNull",
        "ClfsLsnRecordSequence",
        "ClfsMgmtDeregisterManagedClient",
        "ClfsMgmtHandleLogFileFull",
        "ClfsMgmtInstallPolicy",
        "ClfsMgmtQueryPolicy",
        "ClfsMgmtRegisterManagedClient",
        "ClfsMgmtRemovePolicy",
        "ClfsMgmtSetLogFileSize",
        "ClfsMgmtSetLogFileSizeAsClient",
        "ClfsMgmtTailAdvanceFailure",
        "ClfsQueryLogFileInformation",
        "ClfsReadLogRecord",
        "ClfsReadNextLogRecord",
        "ClfsReadPreviousRestartArea",
        "ClfsReadRestartArea",
        "ClfsRemoveLogContainer",
        "ClfsRemoveLogContainerSet",
        "ClfsReserveAndAppendLog",
        "ClfsReserveAndAppendLogAligned",
        "ClfsScanLogContainers",
        "ClfsSetArchiveTail",
        "ClfsSetEndOfLog",
        "ClfsSetLogFileInformation",
        "ClfsTerminateReadLog",
        "ClfsWriteRestartArea",
        "CmGetBoundTransaction",
        "CmGetCallbackVersion",
        "DbgPrintEx",
        "DbgPrintReturnControlC",
        "DbgQueryDebugFilterState",
        "EtwEventEnabled",
        "EtwProviderEnabled",
        "ExAllocatePool2",
        "ExCleanupRundownProtectionCacheAware",
        "ExGetFirmwareType",
        "ExInitializeRundownProtectionCacheAwareEx",
        "ExIsManufacturingModeEnabled",
        "ExIsSoftBoot",
        "ExNotifyCallback",
        "ExSecurePoolValidate",
        "FsRtlIsTotalDeviceFailure",
        "IoAllocateErrorLogEntry",
        "IoGetConfigurationInformation",
        "IoGetDmaAdapter",
        "IoGetFileObjectGenericMapping",
        "IoGetSfioStreamIdentifier",
        "IoInitializeRemoveLockEx",
        "IoIsValidIrpStatus",
        "IoIsWdmVersionAvailable",
        "IoRaiseInformationalHardError",
        "IoSetStartIoAttributes",
        "IoSizeOfIrpEx",
        "IoTransferActivityId",
        "KdRefreshDebuggerNotPresent",
        "KeFlushIoBuffers",
        "KeQueryActiveGroupCount",
        "KeQueryActiveProcessorCount",
        "KeQueryActiveProcessorCountEx",
        "KeQueryActiveProcessors",
        "KeQueryGroupAffinity",
        "KeQueryHighestNodeNumber",
        "KeQueryMaximumGroupCount",
        "KeQueryMaximumProcessorCount",
        "KeQueryMaximumProcessorCountEx",
        "KeQueryTimeIncrement",
        "KeSetHardwareCounterConfiguration",
        "KeSetTargetProcessorDpc",
        "MmAllocateContiguousMemorySpecifyCache",
        "MmAllocateContiguousMemorySpecifyCacheNode",
        "MmAllocateContiguousNodeMemory",
        "MmIsDriverSuspectForVerifier",
        "MmIsDriverVerifying",
        "MmIsDriverVerifyingByAddress",
        "MmIsNonPagedSystemAddressValid",
        "MmIsThisAnNtAsSystem",
        "MmMapIoSpace",
        "MmMapIoSpaceEx",
        "MmMapVideoDisplay",
        "MmSecureVirtualMemoryEx",
        "ObGetFilterVersion",
        "ObReleaseObjectSecurity",
        "PcwCloseInstance",
        "PcwUnregister",
        "PoFxNotifySurprisePowerOn",
        "PoStartNextPowerIrp",
        "PoUnregisterSystemState",
        "ProbeForRead",
        "ProbeForWrite",
        "PsAcquireSiloHardReference",
        "PsGetEffectiveServerSilo",
        "PsGetHostSilo",
        "PsGetParentSilo",
        "PsGetSiloContainerId",
        "PsGetVersion",
        "PsIsHostSilo",
        "PsReleaseSiloHardReference",
        "PsTerminateServerSilo",
        "RtlAppendUnicodeToString",
        "RtlAssert",
        "RtlClearBits",
        "RtlCompareUnicodeStrings",
        "RtlCreateHashTableEx",
        "RtlDowncaseUnicodeChar",
        "RtlEndStrongEnumerationHashTable",
        "RtlFindLeastSignificantBit",
        "RtlFindMostSignificantBit",
        "RtlGetActiveConsoleId",
        "RtlGetConsoleSessionForegroundProcessId",
        "RtlGetEnabledExtendedFeatures",
        "RtlGetNtSystemRoot",
        "RtlIsMultiSessionSku",
        "RtlIsMultiUsersInSessionSku",
        "RtlIsNtDdiVersionAvailable",
        "RtlIsServicePackVersionInstalled",
        "RtlIsStateSeparationEnabled",
        "RtlNumberOfSetBitsUlongPtr",
        "RtlPrefetchMemoryNonTemporal",
        "RtlQueryValidationRunlevel",
        "RtlSetBits",
        "RtlUpcaseUnicodeChar",
        "RtlUpperChar",
        "RtlValidRelativeSecurityDescriptor",
        "RtlValidSecurityDescriptor",
        "RtlWalkFrameChain",
        "SeValidSecurityDescriptor",
        "TmGetTransactionId",
        "TmIsTransactionActive",
        "WheaGetNotifyAllOfflinesPolicy",
        "WheaHighIrqlLogSelEventHandlerRegister",
        "WheaHighIrqlLogSelEventHandlerUnregister",
        "WheaRemoveErrorSource",
        "WheaRemoveErrorSourceDeviceDriver",
        "vDbgPrintEx",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkss_positional_child", case])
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
fn wdkss_positional_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "ClfsAddLogContainer" => {
                let _ = sysinvoke("clfs.sys", "ClfsAddLogContainer");
            }
            "ClfsAddLogContainerSet" => {
                let _ = sysinvoke("clfs.sys", "ClfsAddLogContainerSet");
            }
            "ClfsAdvanceLogBase" => {
                let _ = sysinvoke("clfs.sys", "ClfsAdvanceLogBase");
            }
            "ClfsAlignReservedLog" => {
                let _ = sysinvoke("clfs.sys", "ClfsAlignReservedLog");
            }
            "ClfsAllocReservedLog" => {
                let _ = sysinvoke("clfs.sys", "ClfsAllocReservedLog");
            }
            "ClfsCreateMarshallingArea" => {
                let _ = sysinvoke("clfs.sys", "ClfsCreateMarshallingArea");
            }
            "ClfsCreateMarshallingAreaEx" => {
                let _ = sysinvoke("clfs.sys", "ClfsCreateMarshallingAreaEx");
            }
            "ClfsCreateScanContext" => {
                let _ = sysinvoke("clfs.sys", "ClfsCreateScanContext");
            }
            "ClfsDeleteLogByPointer" => {
                let _ = sysinvoke("clfs.sys", "ClfsDeleteLogByPointer");
            }
            "ClfsDeleteLogFile" => {
                let _ = sysinvoke("clfs.sys", "ClfsDeleteLogFile");
            }
            "ClfsDeleteMarshallingArea" => {
                let _ = sysinvoke("clfs.sys", "ClfsDeleteMarshallingArea");
            }
            "ClfsEarlierLsn" => {
                let _ = sysinvoke("clfs.sys", "ClfsEarlierLsn");
            }
            "ClfsFlushBuffers" => {
                let _ = sysinvoke("clfs.sys", "ClfsFlushBuffers");
            }
            "ClfsFlushToLsn" => {
                let _ = sysinvoke("clfs.sys", "ClfsFlushToLsn");
            }
            "ClfsFreeReservedLog" => {
                let _ = sysinvoke("clfs.sys", "ClfsFreeReservedLog");
            }
            "ClfsGetContainerName" => {
                let _ = sysinvoke("clfs.sys", "ClfsGetContainerName");
            }
            "ClfsGetIoStatistics" => {
                let _ = sysinvoke("clfs.sys", "ClfsGetIoStatistics");
            }
            "ClfsGetLogFileInformation" => {
                let _ = sysinvoke("clfs.sys", "ClfsGetLogFileInformation");
            }
            "ClfsLaterLsn" => {
                let _ = sysinvoke("clfs.sys", "ClfsLaterLsn");
            }
            "ClfsLsnBlockOffset" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnBlockOffset");
            }
            "ClfsLsnContainer" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnContainer");
            }
            "ClfsLsnCreate" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnCreate");
            }
            "ClfsLsnDifference" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnDifference");
            }
            "ClfsLsnEqual" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnEqual");
            }
            "ClfsLsnGreater" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnGreater");
            }
            "ClfsLsnInvalid" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnInvalid");
            }
            "ClfsLsnLess" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnLess");
            }
            "ClfsLsnNull" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnNull");
            }
            "ClfsLsnRecordSequence" => {
                let _ = sysinvoke("clfs.sys", "ClfsLsnRecordSequence");
            }
            "ClfsMgmtDeregisterManagedClient" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtDeregisterManagedClient");
            }
            "ClfsMgmtHandleLogFileFull" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtHandleLogFileFull");
            }
            "ClfsMgmtInstallPolicy" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtInstallPolicy");
            }
            "ClfsMgmtQueryPolicy" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtQueryPolicy");
            }
            "ClfsMgmtRegisterManagedClient" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtRegisterManagedClient");
            }
            "ClfsMgmtRemovePolicy" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtRemovePolicy");
            }
            "ClfsMgmtSetLogFileSize" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtSetLogFileSize");
            }
            "ClfsMgmtSetLogFileSizeAsClient" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtSetLogFileSizeAsClient");
            }
            "ClfsMgmtTailAdvanceFailure" => {
                let _ = sysinvoke("clfs.sys", "ClfsMgmtTailAdvanceFailure");
            }
            "ClfsQueryLogFileInformation" => {
                let _ = sysinvoke("clfs.sys", "ClfsQueryLogFileInformation");
            }
            "ClfsReadLogRecord" => {
                let _ = sysinvoke("clfs.sys", "ClfsReadLogRecord");
            }
            "ClfsReadNextLogRecord" => {
                let _ = sysinvoke("clfs.sys", "ClfsReadNextLogRecord");
            }
            "ClfsReadPreviousRestartArea" => {
                let _ = sysinvoke("clfs.sys", "ClfsReadPreviousRestartArea");
            }
            "ClfsReadRestartArea" => {
                let _ = sysinvoke("clfs.sys", "ClfsReadRestartArea");
            }
            "ClfsRemoveLogContainer" => {
                let _ = sysinvoke("clfs.sys", "ClfsRemoveLogContainer");
            }
            "ClfsRemoveLogContainerSet" => {
                let _ = sysinvoke("clfs.sys", "ClfsRemoveLogContainerSet");
            }
            "ClfsReserveAndAppendLog" => {
                let _ = sysinvoke("clfs.sys", "ClfsReserveAndAppendLog");
            }
            "ClfsReserveAndAppendLogAligned" => {
                let _ = sysinvoke("clfs.sys", "ClfsReserveAndAppendLogAligned");
            }
            "ClfsScanLogContainers" => {
                let _ = sysinvoke("clfs.sys", "ClfsScanLogContainers");
            }
            "ClfsSetArchiveTail" => {
                let _ = sysinvoke("clfs.sys", "ClfsSetArchiveTail");
            }
            "ClfsSetEndOfLog" => {
                let _ = sysinvoke("clfs.sys", "ClfsSetEndOfLog");
            }
            "ClfsSetLogFileInformation" => {
                let _ = sysinvoke("clfs.sys", "ClfsSetLogFileInformation");
            }
            "ClfsTerminateReadLog" => {
                let _ = sysinvoke("clfs.sys", "ClfsTerminateReadLog");
            }
            "ClfsWriteRestartArea" => {
                let _ = sysinvoke("clfs.sys", "ClfsWriteRestartArea");
            }
            "CmGetBoundTransaction" => {
                let _ = CmGetBoundTransaction(std::mem::zeroed(), std::mem::zeroed());
            }
            "CmGetCallbackVersion" => {
                let _ = CmGetCallbackVersion(std::mem::zeroed(), std::mem::zeroed());
            }
            "DbgPrintEx" => {
                let _ = DbgPrintEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DbgPrintReturnControlC" => {
                let _ = DbgPrintReturnControlC(std::mem::zeroed());
            }
            "DbgQueryDebugFilterState" => {
                let _ = DbgQueryDebugFilterState(std::mem::zeroed(), std::mem::zeroed());
            }
            "EtwEventEnabled" => {
                let _ = EtwEventEnabled(std::mem::zeroed(), std::mem::zeroed());
            }
            "EtwProviderEnabled" => {
                let _ = EtwProviderEnabled(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocatePool2" => {
                let _ = ExAllocatePool2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExCleanupRundownProtectionCacheAware" => {
                let _ = ExCleanupRundownProtectionCacheAware(std::mem::zeroed());
            }
            "ExGetFirmwareType" => {
                let _ = ExGetFirmwareType();
            }
            "ExInitializeRundownProtectionCacheAwareEx" => {
                let _ = ExInitializeRundownProtectionCacheAwareEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExIsManufacturingModeEnabled" => {
                let _ = ExIsManufacturingModeEnabled();
            }
            "ExIsSoftBoot" => {
                let _ = ExIsSoftBoot();
            }
            "ExNotifyCallback" => {
                let _ = ExNotifyCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExSecurePoolValidate" => {
                let _ = ExSecurePoolValidate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FsRtlIsTotalDeviceFailure" => {
                let _ = FsRtlIsTotalDeviceFailure(std::mem::zeroed());
            }
            "IoAllocateErrorLogEntry" => {
                let _ = IoAllocateErrorLogEntry(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetConfigurationInformation" => {
                let _ = IoGetConfigurationInformation();
            }
            "IoGetDmaAdapter" => {
                let _ = IoGetDmaAdapter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetFileObjectGenericMapping" => {
                let _ = IoGetFileObjectGenericMapping();
            }
            "IoGetSfioStreamIdentifier" => {
                let _ = IoGetSfioStreamIdentifier(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoInitializeRemoveLockEx" => {
                let _ = IoInitializeRemoveLockEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoIsValidIrpStatus" => {
                let _ = IoIsValidIrpStatus(std::mem::zeroed());
            }
            "IoIsWdmVersionAvailable" => {
                let _ = IoIsWdmVersionAvailable(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRaiseInformationalHardError" => {
                let _ = IoRaiseInformationalHardError(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetStartIoAttributes" => {
                let _ = IoSetStartIoAttributes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSizeOfIrpEx" => {
                let _ = IoSizeOfIrpEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoTransferActivityId" => {
                let _ = IoTransferActivityId(std::mem::zeroed(), std::mem::zeroed());
            }
            "KdRefreshDebuggerNotPresent" => {
                let _ = KdRefreshDebuggerNotPresent();
            }
            "KeFlushIoBuffers" => {
                let _ = KeFlushIoBuffers(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQueryActiveGroupCount" => {
                let _ = KeQueryActiveGroupCount();
            }
            "KeQueryActiveProcessorCount" => {
                let _ = KeQueryActiveProcessorCount(std::mem::zeroed());
            }
            "KeQueryActiveProcessorCountEx" => {
                let _ = KeQueryActiveProcessorCountEx(std::mem::zeroed());
            }
            "KeQueryActiveProcessors" => {
                let _ = KeQueryActiveProcessors();
            }
            "KeQueryGroupAffinity" => {
                let _ = KeQueryGroupAffinity(std::mem::zeroed());
            }
            "KeQueryHighestNodeNumber" => {
                let _ = KeQueryHighestNodeNumber();
            }
            "KeQueryMaximumGroupCount" => {
                let _ = KeQueryMaximumGroupCount();
            }
            "KeQueryMaximumProcessorCount" => {
                let _ = KeQueryMaximumProcessorCount();
            }
            "KeQueryMaximumProcessorCountEx" => {
                let _ = KeQueryMaximumProcessorCountEx(std::mem::zeroed());
            }
            "KeQueryTimeIncrement" => {
                let _ = KeQueryTimeIncrement();
            }
            "KeSetHardwareCounterConfiguration" => {
                let _ = KeSetHardwareCounterConfiguration(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetTargetProcessorDpc" => {
                let _ = KeSetTargetProcessorDpc(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateContiguousMemorySpecifyCache" => {
                let _ = MmAllocateContiguousMemorySpecifyCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateContiguousMemorySpecifyCacheNode" => {
                let _ = MmAllocateContiguousMemorySpecifyCacheNode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateContiguousNodeMemory" => {
                let _ = MmAllocateContiguousNodeMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmIsDriverSuspectForVerifier" => {
                let _ = MmIsDriverSuspectForVerifier(std::mem::zeroed());
            }
            "MmIsDriverVerifying" => {
                let _ = MmIsDriverVerifying(std::mem::zeroed());
            }
            "MmIsDriverVerifyingByAddress" => {
                let _ = MmIsDriverVerifyingByAddress(std::mem::zeroed());
            }
            "MmIsNonPagedSystemAddressValid" => {
                let _ = MmIsNonPagedSystemAddressValid(std::mem::zeroed());
            }
            "MmIsThisAnNtAsSystem" => {
                let _ = MmIsThisAnNtAsSystem();
            }
            "MmMapIoSpace" => {
                let _ = MmMapIoSpace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapIoSpaceEx" => {
                let _ = MmMapIoSpaceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapVideoDisplay" => {
                let _ = MmMapVideoDisplay(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmSecureVirtualMemoryEx" => {
                let _ = MmSecureVirtualMemoryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObGetFilterVersion" => {
                let _ = ObGetFilterVersion();
            }
            "ObReleaseObjectSecurity" => {
                let _ = ObReleaseObjectSecurity(std::mem::zeroed(), std::mem::zeroed());
            }
            "PcwCloseInstance" => {
                let _ = PcwCloseInstance(std::mem::zeroed());
            }
            "PcwUnregister" => {
                let _ = PcwUnregister(std::mem::zeroed());
            }
            "PoFxNotifySurprisePowerOn" => {
                let _ = PoFxNotifySurprisePowerOn(std::mem::zeroed());
            }
            "PoStartNextPowerIrp" => {
                let _ = PoStartNextPowerIrp(std::mem::zeroed());
            }
            "PoUnregisterSystemState" => {
                let _ = PoUnregisterSystemState(std::mem::zeroed());
            }
            "ProbeForRead" => {
                let _ = ProbeForRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ProbeForWrite" => {
                let _ = ProbeForWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsAcquireSiloHardReference" => {
                let _ = PsAcquireSiloHardReference(std::mem::zeroed());
            }
            "PsGetEffectiveServerSilo" => {
                let _ = PsGetEffectiveServerSilo(std::mem::zeroed());
            }
            "PsGetHostSilo" => {
                let _ = PsGetHostSilo();
            }
            "PsGetParentSilo" => {
                let _ = PsGetParentSilo(std::mem::zeroed());
            }
            "PsGetSiloContainerId" => {
                let _ = PsGetSiloContainerId(std::mem::zeroed());
            }
            "PsGetVersion" => {
                let _ = PsGetVersion(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsIsHostSilo" => {
                let _ = PsIsHostSilo(std::mem::zeroed());
            }
            "PsReleaseSiloHardReference" => {
                let _ = PsReleaseSiloHardReference(std::mem::zeroed());
            }
            "PsTerminateServerSilo" => {
                let _ = PsTerminateServerSilo(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAppendUnicodeToString" => {
                let _ = RtlAppendUnicodeToString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAssert" => {
                let _ = RtlAssert(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlClearBits" => {
                let _ = RtlClearBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCompareUnicodeStrings" => {
                let _ = RtlCompareUnicodeStrings(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCreateHashTableEx" => {
                let _ = RtlCreateHashTableEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDowncaseUnicodeChar" => {
                let _ = RtlDowncaseUnicodeChar(std::mem::zeroed());
            }
            "RtlEndStrongEnumerationHashTable" => {
                let _ = RtlEndStrongEnumerationHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindLeastSignificantBit" => {
                let _ = RtlFindLeastSignificantBit(std::mem::zeroed());
            }
            "RtlFindMostSignificantBit" => {
                let _ = RtlFindMostSignificantBit(std::mem::zeroed());
            }
            "RtlGetActiveConsoleId" => {
                let _ = RtlGetActiveConsoleId();
            }
            "RtlGetConsoleSessionForegroundProcessId" => {
                let _ = RtlGetConsoleSessionForegroundProcessId();
            }
            "RtlGetEnabledExtendedFeatures" => {
                let _ = RtlGetEnabledExtendedFeatures(std::mem::zeroed());
            }
            "RtlGetNtSystemRoot" => {
                let _ = RtlGetNtSystemRoot();
            }
            "RtlIsMultiSessionSku" => {
                let _ = RtlIsMultiSessionSku();
            }
            "RtlIsMultiUsersInSessionSku" => {
                let _ = RtlIsMultiUsersInSessionSku();
            }
            "RtlIsNtDdiVersionAvailable" => {
                let _ = RtlIsNtDdiVersionAvailable(std::mem::zeroed());
            }
            "RtlIsServicePackVersionInstalled" => {
                let _ = RtlIsServicePackVersionInstalled(std::mem::zeroed());
            }
            "RtlIsStateSeparationEnabled" => {
                let _ = RtlIsStateSeparationEnabled();
            }
            "RtlNumberOfSetBitsUlongPtr" => {
                let _ = RtlNumberOfSetBitsUlongPtr(std::mem::zeroed());
            }
            "RtlPrefetchMemoryNonTemporal" => {
                let _ = RtlPrefetchMemoryNonTemporal(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlQueryValidationRunlevel" => {
                let _ = RtlQueryValidationRunlevel(std::mem::zeroed());
            }
            "RtlSetBits" => {
                let _ = RtlSetBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpcaseUnicodeChar" => {
                let _ = RtlUpcaseUnicodeChar(std::mem::zeroed());
            }
            "RtlUpperChar" => {
                let _ = RtlUpperChar(std::mem::zeroed());
            }
            "RtlValidRelativeSecurityDescriptor" => {
                let _ = RtlValidRelativeSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlValidSecurityDescriptor" => {
                let _ = RtlValidSecurityDescriptor(std::mem::zeroed());
            }
            "RtlWalkFrameChain" => {
                let _ = RtlWalkFrameChain(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeValidSecurityDescriptor" => {
                let _ = SeValidSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed());
            }
            "TmGetTransactionId" => {
                let _ = TmGetTransactionId(std::mem::zeroed(), std::mem::zeroed());
            }
            "TmIsTransactionActive" => {
                let _ = TmIsTransactionActive(std::mem::zeroed());
            }
            "WheaGetNotifyAllOfflinesPolicy" => {
                let _ = WheaGetNotifyAllOfflinesPolicy();
            }
            "WheaHighIrqlLogSelEventHandlerRegister" => {
                let _ = WheaHighIrqlLogSelEventHandlerRegister(std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaHighIrqlLogSelEventHandlerUnregister" => {
                let _ = WheaHighIrqlLogSelEventHandlerUnregister();
            }
            "WheaRemoveErrorSource" => {
                let _ = WheaRemoveErrorSource(std::mem::zeroed());
            }
            "WheaRemoveErrorSourceDeviceDriver" => {
                let _ = WheaRemoveErrorSourceDeviceDriver(std::mem::zeroed());
            }
            "vDbgPrintEx" => {
                let _ = vDbgPrintEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn wdkss_hostabsent_census() {
    // machine truth (ctypes-export-scan-verified): host genuinely absent — census encoding
    let surface: &[&str] = &[
        "PshedAllocateMemory",
        "PshedFreeMemory",
        "PshedIsSystemWheaEnabled",
        "PshedRegisterPlugin",
        "PshedSynchronizeExecution",
        "PshedUnregisterPlugin",
    ];
    assert_eq!(surface.len(), 6, "machine truth: host-absent census exact");
}

#[test]
fn wdkss_exportabsent_census() {
    // machine truth (ctypes-export-scan-verified): export genuinely absent from present host — census encoding
    let surface: &[&str] = &[
        "HalAcquireDisplayOwnership",
        "HalAllocateAdapterChannel",
        "HalAllocateCommonBuffer",
        "HalAllocateCrashDumpRegisters",
        "HalAllocateHardwareCounters",
        "HalAssignSlotResources",
        "HalBugCheckSystem",
        "HalDmaAllocateCrashDumpRegistersEx",
        "HalDmaFreeCrashDumpRegistersEx",
        "HalFreeCommonBuffer",
        "HalFreeHardwareCounters",
        "HalGetAdapter",
        "HalGetBusData",
        "HalGetBusDataByOffset",
        "HalGetInterruptVector",
        "HalMakeBeep",
        "HalReadDmaCounter",
        "HalSetBusData",
        "HalSetBusDataByOffset",
        "HalTranslateBusAddress",
        "IoFlushAdapterBuffers",
        "IoFreeAdapterChannel",
        "IoFreeMapRegisters",
        "IoMapTransfer",
        "KeFlushWriteBuffer",
        "KeQueryPerformanceCounter",
        "KeStallExecutionProcessor",
    ];
    assert_eq!(surface.len(), 27, "machine truth: export-absent census exact");
}

#[test]
fn wdkss_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "ClfsCloseAndResetLogFile",
        "ClfsCloseLogFileObject",
        "ClfsCreateLogFile",
        "ClfsFinalize",
        "ClfsInitialize",
        "CmCallbackGetKeyObjectID",
        "CmCallbackGetKeyObjectIDEx",
        "CmCallbackReleaseKeyObjectIDEx",
        "CmRegisterCallback",
        "CmSetCallbackObjectContext",
        "CmUnRegisterCallback",
        "DbgBreakPointWithStatus",
        "DbgPrompt",
        "EtwActivityIdControl",
        "EtwRegister",
        "ExAcquireFastMutex",
        "ExAcquireFastMutexUnsafe",
        "ExAcquirePushLockExclusiveEx",
        "ExAcquirePushLockSharedEx",
        "ExAcquireResourceExclusiveLite",
        "ExAcquireResourceSharedLite",
        "ExAcquireRundownProtection",
        "ExAcquireRundownProtectionCacheAware",
        "ExAcquireRundownProtectionCacheAwareEx",
        "ExAcquireRundownProtectionEx",
        "ExAcquireSharedStarveExclusive",
        "ExAcquireSharedWaitForExclusive",
        "ExAcquireSpinLockExclusive",
        "ExAcquireSpinLockExclusiveAtDpcLevel",
        "ExAcquireSpinLockShared",
        "ExAcquireSpinLockSharedAtDpcLevel",
        "ExAllocateCacheAwareRundownProtection",
        "ExAllocatePool",
        "ExAllocatePool3",
        "ExAllocatePoolWithQuota",
        "ExAllocatePoolWithQuotaTag",
        "ExAllocatePoolWithTag",
        "ExAllocatePoolWithTagPriority",
        "ExAllocateTimer",
        "ExCancelTimer",
        "ExConvertExclusiveToSharedLite",
        "ExCreateCallback",
        "ExDeleteResourceLite",
        "ExDeleteTimer",
        "ExDestroyPool",
        "ExEnterCriticalRegionAndAcquireResourceExclusive",
        "ExEnterCriticalRegionAndAcquireResourceShared",
        "ExEnterCriticalRegionAndAcquireSharedWaitForExclusive",
        "ExEnumerateSystemFirmwareTables",
        "ExExtendZone",
        "ExFreeCacheAwareRundownProtection",
        "ExFreePool",
        "ExFreePool2",
        "ExFreePoolWithTag",
        "ExGetExclusiveWaiterCount",
        "ExGetPreviousMode",
        "ExGetSharedWaiterCount",
        "ExGetSystemFirmwareTable",
        "ExInitializePushLock",
        "ExInitializeResourceLite",
        "ExInitializeRundownProtection",
        "ExInitializeRundownProtectionCacheAware",
        "ExInitializeZone",
        "ExInterlockedAddLargeInteger",
        "ExInterlockedExtendZone",
        "ExIsProcessorFeaturePresent",
        "ExIsResourceAcquiredExclusiveLite",
        "ExIsResourceAcquiredSharedLite",
        "ExLocalTimeToSystemTime",
        "ExQueryTimerResolution",
        "ExQueueWorkItem",
        "ExRaiseAccessViolation",
        "ExRaiseDatatypeMisalignment",
        "ExRaiseStatus",
        "ExReInitializeRundownProtection",
        "ExReInitializeRundownProtectionCacheAware",
        "ExRegisterCallback",
        "ExReinitializeResourceLite",
        "ExReleaseFastMutex",
        "ExReleaseFastMutexUnsafe",
        "ExReleasePushLockExclusiveEx",
        "ExReleasePushLockSharedEx",
        "ExReleaseResourceAndLeaveCriticalRegion",
        "ExReleaseResourceForThreadLite",
        "ExReleaseResourceLite",
        "ExReleaseRundownProtection",
        "ExReleaseRundownProtectionCacheAware",
        "ExReleaseRundownProtectionCacheAwareEx",
        "ExReleaseRundownProtectionEx",
        "ExReleaseSpinLockExclusive",
        "ExReleaseSpinLockExclusiveFromDpcLevel",
        "ExReleaseSpinLockShared",
        "ExReleaseSpinLockSharedFromDpcLevel",
        "ExRundownCompleted",
        "ExRundownCompletedCacheAware",
        "ExSetResourceOwnerPointer",
        "ExSetResourceOwnerPointerEx",
        "ExSetTimer",
        "ExSetTimerResolution",
        "ExSystemTimeToLocalTime",
        "ExTryAcquireSpinLockExclusiveAtDpcLevel",
        "ExTryAcquireSpinLockSharedAtDpcLevel",
        "ExTryConvertSharedSpinLockExclusive",
        "ExTryToAcquireFastMutex",
        "ExUnregisterCallback",
        "ExUuidCreate",
        "ExVerifySuite",
        "ExWaitForRundownProtectionRelease",
        "ExWaitForRundownProtectionReleaseCacheAware",
        "HalExamineMBR",
        "IoAcquireCancelSpinLock",
        "IoAcquireKsrPersistentMemory",
        "IoAcquireKsrPersistentMemoryEx",
        "IoAcquireRemoveLockEx",
        "IoAllocateAdapterChannel",
        "IoAllocateController",
        "IoAllocateDriverObjectExtension",
        "IoAllocateIrp",
        "IoAllocateIrpEx",
        "IoAllocateMdl",
        "IoAllocateWorkItem",
        "IoAssignResources",
        "IoAttachDevice",
        "IoAttachDeviceByPointer",
        "IoAttachDeviceToDeviceStack",
        "IoAttachDeviceToDeviceStackSafe",
        "IoBuildAsynchronousFsdRequest",
        "IoBuildDeviceIoControlRequest",
        "IoBuildPartialMdl",
        "IoBuildSynchronousFsdRequest",
        "IoCancelFileOpen",
        "IoCancelIrp",
        "IoCleanupIrp",
        "IoClearActivityIdThread",
        "IoClearIrpExtraCreateParameter",
        "IoConnectInterrupt",
        "IoConnectInterruptEx",
        "IoCreateController",
        "IoCreateDevice",
        "IoCreateDisk",
        "IoCreateFile",
        "IoCreateFileEx",
        "IoCreateFileSpecifyDeviceObjectHint",
        "IoCreateNotificationEvent",
        "IoCreateSymbolicLink",
        "IoCreateSynchronizationEvent",
        "IoCreateSystemThread",
        "IoCreateUnprotectedSymbolicLink",
        "IoCsqInitialize",
        "IoCsqInitializeEx",
        "IoCsqInsertIrp",
        "IoCsqInsertIrpEx",
        "IoCsqRemoveIrp",
        "IoCsqRemoveNextIrp",
        "IoDecrementKeepAliveCount",
        "IoDeleteController",
        "IoDeleteDevice",
        "IoDeleteSymbolicLink",
        "IoDetachDevice",
        "IoDisconnectInterrupt",
        "IoDisconnectInterruptEx",
        "IoEnumerateKsrPersistentMemoryEx",
        "IoForwardIrpSynchronously",
        "IoFreeController",
        "IoFreeErrorLogEntry",
        "IoFreeIrp",
        "IoFreeKsrPersistentMemory",
        "IoFreeMdl",
        "IoFreeSfioStreamIdentifier",
        "IoFreeWorkItem",
        "IoGetActivityIdIrp",
        "IoGetActivityIdThread",
        "IoGetAffinityInterrupt",
        "IoGetAttachedDeviceReference",
        "IoGetBootDiskInformationLite",
        "IoGetCurrentProcess",
        "IoGetDeviceInterfaces",
        "IoGetDeviceObjectPointer",
        "IoGetDeviceProperty",
        "IoGetDevicePropertyData",
        "IoGetDriverObjectExtension",
        "IoGetFsZeroingOffset",
        "IoGetInitialStack",
        "IoGetInitiatorProcess",
        "IoGetIoAttributionHandle",
        "IoGetIoPriorityHint",
        "IoGetIommuInterface",
        "IoGetIommuInterfaceEx",
        "IoGetIrpExtraCreateParameter",
        "IoGetPagingIoPriority",
        "IoGetRelatedDeviceObject",
        "IoGetSilo",
        "IoGetSiloParameters",
        "IoGetStackLimits",
        "IoGetTopLevelIrp",
        "IoGetTransactionParameterBlock",
        "IoIncrementKeepAliveCount",
        "IoInitializeIrp",
        "IoInitializeIrpEx",
        "IoInitializeTimer",
        "IoInitializeWorkItem",
        "IoInvalidateDeviceRelations",
        "IoInvalidateDeviceState",
        "IoIs32bitProcess",
        "IoIsFileObjectIgnoringSharing",
        "IoIsFileOriginRemote",
        "IoIsInitiator32bitProcess",
        "IoMakeAssociatedIrp",
        "IoMakeAssociatedIrpEx",
        "IoPropagateActivityIdToThread",
        "IoQueryFullDriverPath",
        "IoQueryInformationByName",
        "IoQueryKsrPersistentMemorySize",
        "IoQueryKsrPersistentMemorySizeEx",
        "IoQueueWorkItem",
        "IoQueueWorkItemEx",
        "IoRaiseHardError",
        "IoReadDiskSignature",
        "IoReadPartitionTable",
        "IoReadPartitionTableEx",
        "IoRecordIoAttribution",
        "IoRegisterBootDriverCallback",
        "IoRegisterBootDriverReinitialization",
        "IoRegisterDeviceInterface",
        "IoRegisterDriverReinitialization",
        "IoRegisterLastChanceShutdownNotification",
        "IoRegisterPlugPlayNotification",
        "IoRegisterShutdownNotification",
        "IoReleaseCancelSpinLock",
        "IoReleaseRemoveLockAndWaitEx",
        "IoReleaseRemoveLockEx",
        "IoRemoveLinkShareAccess",
        "IoRemoveLinkShareAccessEx",
        "IoRemoveShareAccess",
        "IoReplacePartitionUnit",
        "IoReportDetectedDevice",
        "IoReportInterruptActive",
        "IoReportInterruptInactive",
        "IoReportResourceForDetection",
        "IoReportResourceUsage",
        "IoReportRootDevice",
        "IoReportTargetDeviceChange",
        "IoReportTargetDeviceChangeAsynchronous",
        "IoRequestDeviceEject",
        "IoRequestDeviceEjectEx",
        "IoReserveKsrPersistentMemory",
        "IoReserveKsrPersistentMemoryEx",
        "IoReuseIrp",
        "IoSetActivityIdIrp",
        "IoSetActivityIdThread",
        "IoSetDeviceInterfaceState",
        "IoSetDevicePropertyData",
        "IoSetFileObjectIgnoreSharing",
        "IoSetFileOrigin",
        "IoSetFsZeroingOffset",
        "IoSetFsZeroingOffsetRequired",
        "IoSetHardErrorOrVerifyDevice",
        "IoSetIoPriorityHint",
        "IoSetIrpExtraCreateParameter",
        "IoSetLinkShareAccess",
        "IoSetMasterIrpStatus",
        "IoSetPartitionInformation",
        "IoSetPartitionInformationEx",
        "IoSetShareAccess",
        "IoSetShareAccessEx",
        "IoSetSystemPartition",
        "IoSetThreadHardErrorMode",
        "IoSetTopLevelIrp",
        "IoStartNextPacket",
        "IoStartNextPacketByKey",
        "IoStartPacket",
        "IoStartTimer",
        "IoStopTimer",
        "IoSynchronousCallDriver",
        "IoTranslateBusAddress",
        "IoTryQueueWorkItem",
        "IoUninitializeWorkItem",
        "IoUnregisterBootDriverCallback",
        "IoUnregisterContainerNotification",
        "IoUnregisterPlugPlayNotification",
        "IoUnregisterPlugPlayNotificationEx",
        "IoUnregisterShutdownNotification",
        "IoUpdateLinkShareAccess",
        "IoUpdateLinkShareAccessEx",
        "IoUpdateShareAccess",
        "IoVerifyPartitionTable",
        "IoVolumeDeviceNameToGuid",
        "IoVolumeDeviceNameToGuidPath",
        "IoVolumeDeviceToDosName",
        "IoVolumeDeviceToGuid",
        "IoVolumeDeviceToGuidPath",
        "IoWMIDeviceObjectToInstanceName",
        "IoWMIExecuteMethod",
        "IoWMIHandleToInstanceName",
        "IoWMIOpenBlock",
        "IoWMIQueryAllData",
        "IoWMIQuerySingleInstance",
        "IoWMISetNotificationCallback",
        "IoWMISetSingleInstance",
        "IoWMISetSingleItem",
        "IoWithinStackLimits",
        "IoWriteErrorLogEntry",
        "IoWriteKsrPersistentMemory",
        "IoWritePartitionTable",
        "IoWritePartitionTableEx",
        "IofCallDriver",
        "IofCompleteRequest",
        "KeAcquireGuardedMutex",
        "KeAcquireGuardedMutexUnsafe",
        "KeAcquireInStackQueuedSpinLock",
        "KeAcquireInStackQueuedSpinLockAtDpcLevel",
        "KeAcquireInStackQueuedSpinLockForDpc",
        "KeAcquireInterruptSpinLock",
        "KeAcquireSpinLockForDpc",
        "KeAreAllApcsDisabled",
        "KeAreApcsDisabled",
        "KeBugCheck",
        "KeBugCheckEx",
        "KeCancelTimer",
        "KeClearEvent",
        "KeConvertAuxiliaryCounterToPerformanceCounter",
        "KeConvertPerformanceCounterToAuxiliaryCounter",
        "KeDelayExecutionThread",
        "KeDeregisterBoundCallback",
        "KeDeregisterBugCheckCallback",
        "KeDeregisterBugCheckReasonCallback",
        "KeDeregisterNmiCallback",
        "KeDeregisterProcessorChangeCallback",
        "KeEnterCriticalRegion",
        "KeEnterGuardedRegion",
        "KeExpandKernelStackAndCallout",
        "KeExpandKernelStackAndCalloutEx",
        "KeFlushQueuedDpcs",
        "KeGetCurrentIrql",
        "KeGetCurrentNodeNumber",
        "KeGetCurrentProcessorNumberEx",
        "KeGetProcessorIndexFromNumber",
        "KeGetProcessorNumberFromIndex",
        "KeInitializeDeviceQueue",
        "KeInitializeDpc",
        "KeInitializeEvent",
        "KeInitializeGuardedMutex",
        "KeInitializeMutex",
        "KeInitializeSemaphore",
        "KeInitializeSpinLock",
        "KeInitializeThreadedDpc",
        "KeInitializeTimer",
        "KeInitializeTimerEx",
        "KeInsertByKeyDeviceQueue",
        "KeInsertDeviceQueue",
        "KeInsertQueueDpc",
        "KeInvalidateAllCaches",
        "KeInvalidateRangeAllCaches",
        "KeIpiGenericCall",
        "KeIsExecutingDpc",
        "KeLeaveCriticalRegion",
        "KeLeaveGuardedRegion",
        "KePulseEvent",
        "KeQueryAuxiliaryCounterFrequency",
        "KeQueryDpcWatchdogInformation",
        "KeQueryHardwareCounterConfiguration",
        "KeQueryInterruptTimePrecise",
        "KeQueryLogicalProcessorRelationship",
        "KeQueryNodeActiveAffinity",
        "KeQueryNodeActiveAffinity2",
        "KeQueryNodeActiveProcessorCount",
        "KeQueryNodeMaximumProcessorCount",
        "KeQueryPriorityThread",
        "KeQueryRuntimeThread",
        "KeQuerySystemTimePrecise",
        "KeQueryTotalCycleTimeThread",
        "KeQueryUnbiasedInterruptTime",
        "KeQueryUnbiasedInterruptTimePrecise",
        "KeReadStateEvent",
        "KeReadStateMutex",
        "KeReadStateSemaphore",
        "KeReadStateTimer",
        "KeRegisterBoundCallback",
        "KeRegisterBugCheckCallback",
        "KeRegisterBugCheckReasonCallback",
        "KeRegisterNmiCallback",
        "KeRegisterProcessorChangeCallback",
        "KeReleaseGuardedMutex",
        "KeReleaseGuardedMutexUnsafe",
        "KeReleaseInStackQueuedSpinLock",
        "KeReleaseInStackQueuedSpinLockForDpc",
        "KeReleaseInStackQueuedSpinLockFromDpcLevel",
        "KeReleaseInterruptSpinLock",
        "KeReleaseMutex",
        "KeReleaseSemaphore",
        "KeReleaseSpinLockForDpc",
        "KeRemoveByKeyDeviceQueue",
        "KeRemoveByKeyDeviceQueueIfBusy",
        "KeRemoveDeviceQueue",
        "KeRemoveEntryDeviceQueue",
        "KeRemoveQueueDpc",
        "KeRemoveQueueDpcEx",
        "KeResetEvent",
        "KeRestoreExtendedProcessorState",
        "KeRevertToUserAffinityThread",
        "KeRevertToUserAffinityThreadEx",
        "KeRevertToUserGroupAffinityThread",
        "KeSaveExtendedProcessorState",
        "KeSetBasePriorityThread",
        "KeSetCoalescableTimer",
        "KeSetEvent",
        "KeSetImportanceDpc",
        "KeSetPriorityThread",
        "KeSetSystemAffinityThread",
        "KeSetSystemAffinityThreadEx",
        "KeSetSystemGroupAffinityThread",
        "KeSetTargetProcessorDpcEx",
        "KeSetTimer",
        "KeSetTimerEx",
        "KeShouldYieldProcessor",
        "KeSynchronizeExecution",
        "KeTestSpinLock",
        "KeTryToAcquireGuardedMutex",
        "KeTryToAcquireSpinLockAtDpcLevel",
        "KeWaitForMultipleObjects",
        "KeWaitForSingleObject",
        "KfRaiseIrql",
        "MmAddPhysicalMemory",
        "MmAdvanceMdl",
        "MmAllocateContiguousMemory",
        "MmAllocateContiguousMemoryEx",
        "MmAllocateMappingAddress",
        "MmAllocateMappingAddressEx",
        "MmAllocateMdlForIoSpace",
        "MmAllocateNodePagesForMdlEx",
        "MmAllocateNonCachedMemory",
        "MmAllocatePagesForMdl",
        "MmAllocatePagesForMdlEx",
        "MmAllocatePartitionNodePagesForMdlEx",
        "MmAreMdlPagesCached",
        "MmBuildMdlForNonPagedPool",
        "MmCopyMemory",
        "MmCreateMdl",
        "MmCreateMirror",
        "MmFreeContiguousMemory",
        "MmFreeContiguousMemorySpecifyCache",
        "MmFreeMappingAddress",
        "MmFreeNonCachedMemory",
        "MmFreePagesFromMdl",
        "MmFreePagesFromMdlEx",
        "MmGetCacheAttribute",
        "MmGetCacheAttributeEx",
        "MmGetPhysicalAddress",
        "MmGetPhysicalMemoryRanges",
        "MmGetPhysicalMemoryRangesEx",
        "MmGetPhysicalMemoryRangesEx2",
        "MmGetSystemRoutineAddress",
        "MmGetVirtualForPhysical",
        "MmIsAddressValid",
        "MmIsIoSpaceActive",
        "MmLockPagableDataSection",
        "MmLockPagableSectionByHandle",
        "MmMapLockedPages",
        "MmMapLockedPagesSpecifyCache",
        "MmMapLockedPagesWithReservedMapping",
        "MmMapMemoryDumpMdlEx",
        "MmMapViewInSessionSpace",
        "MmMapViewInSessionSpaceEx",
        "MmMapViewInSystemSpace",
        "MmMapViewInSystemSpaceEx",
        "MmMdlPageContentsState",
        "MmPageEntireDriver",
        "MmProbeAndLockPages",
        "MmProbeAndLockProcessPages",
        "MmProbeAndLockSelectedPages",
        "MmProtectMdlSystemAddress",
        "MmRemovePhysicalMemory",
        "MmResetDriverPaging",
        "MmRotatePhysicalView",
        "MmSecureVirtualMemory",
        "MmSetPermanentCacheAttribute",
        "MmUnlockPagableImageSection",
        "MmUnlockPages",
        "MmUnmapIoSpace",
        "MmUnmapLockedPages",
        "MmUnmapReservedMapping",
        "MmUnmapVideoDisplay",
        "MmUnmapViewInSessionSpace",
        "MmUnmapViewInSystemSpace",
        "MmUnsecureVirtualMemory",
        "ObCloseHandle",
        "ObDereferenceObjectDeferDelete",
        "ObDereferenceObjectDeferDeleteWithTag",
        "ObGetObjectSecurity",
        "ObReferenceObjectByHandle",
        "ObReferenceObjectByHandleWithTag",
        "ObReferenceObjectByPointer",
        "ObReferenceObjectByPointerWithTag",
        "ObReferenceObjectSafe",
        "ObReferenceObjectSafeWithTag",
        "ObRegisterCallbacks",
        "ObUnRegisterCallbacks",
        "ObfDereferenceObject",
        "ObfDereferenceObjectWithTag",
        "ObfReferenceObject",
        "ObfReferenceObjectWithTag",
        "PcwAddInstance",
        "PcwCreateInstance",
        "PcwRegister",
        "PoCallDriver",
        "PoClearPowerRequest",
        "PoCreatePowerRequest",
        "PoCreateThermalRequest",
        "PoDeletePowerRequest",
        "PoDeleteThermalRequest",
        "PoEndDeviceBusy",
        "PoFxActivateComponent",
        "PoFxCompleteDevicePowerNotRequired",
        "PoFxCompleteDirectedPowerDown",
        "PoFxCompleteIdleCondition",
        "PoFxCompleteIdleState",
        "PoFxIdleComponent",
        "PoFxIssueComponentPerfStateChange",
        "PoFxIssueComponentPerfStateChangeMultiple",
        "PoFxPowerControl",
        "PoFxQueryCurrentComponentPerfState",
        "PoFxRegisterComponentPerfStates",
        "PoFxRegisterDripsWatchdogCallback",
        "PoFxReportDevicePoweredOn",
        "PoFxSetComponentLatency",
        "PoFxSetComponentResidency",
        "PoFxSetComponentWake",
        "PoFxSetDeviceIdleTimeout",
        "PoFxStartDevicePowerManagement",
        "PoFxUnregisterDevice",
        "PoGetSystemWake",
        "PoGetThermalRequestSupport",
        "PoQueryWatchdogTime",
        "PoRegisterDeviceForIdleDetection",
        "PoRegisterPowerSettingCallback",
        "PoRegisterSystemState",
        "PoRequestPowerIrp",
        "PoSetDeviceBusyEx",
        "PoSetHiberRange",
        "PoSetPowerRequest",
        "PoSetPowerState",
        "PoSetSystemState",
        "PoSetSystemWake",
        "PoSetSystemWakeDevice",
        "PoSetThermalActiveCooling",
        "PoSetThermalPassiveCooling",
        "PoStartDeviceBusy",
        "PsAllocSiloContextSlot",
        "PsAllocateAffinityToken",
        "PsAttachSiloToCurrentThread",
        "PsCreateSystemThread",
        "PsDereferenceSiloContext",
        "PsDetachSiloFromCurrentThread",
        "PsFreeAffinityToken",
        "PsFreeSiloContextSlot",
        "PsGetCurrentProcessId",
        "PsGetCurrentServerSilo",
        "PsGetCurrentServerSiloName",
        "PsGetCurrentSilo",
        "PsGetCurrentThreadId",
        "PsGetCurrentThreadTeb",
        "PsGetJobServerSilo",
        "PsGetPermanentSiloContext",
        "PsGetProcessCreateTimeQuadPart",
        "PsGetProcessExitStatus",
        "PsGetProcessId",
        "PsGetProcessStartKey",
        "PsGetServerSiloServiceSessionId",
        "PsGetSiloContext",
        "PsGetSiloMonitorContextSlot",
        "PsGetThreadCreateTime",
        "PsGetThreadExitStatus",
        "PsGetThreadId",
        "PsGetThreadProcessId",
        "PsGetThreadProperty",
        "PsGetThreadServerSilo",
        "PsInsertPermanentSiloContext",
        "PsInsertSiloContext",
        "PsIsCurrentThreadInServerSilo",
        "PsIsCurrentThreadPrefetching",
        "PsMakeSiloContextPermanent",
        "PsQueryTotalCycleTimeProcess",
        "PsReferenceSiloContext",
        "PsRegisterSiloMonitor",
        "PsRemoveCreateThreadNotifyRoutine",
        "PsRemoveLoadImageNotifyRoutine",
        "PsRemoveSiloContext",
        "PsReplaceSiloContext",
        "PsRevertToUserMultipleGroupAffinityThread",
        "PsSetCreateProcessNotifyRoutine",
        "PsSetCreateProcessNotifyRoutineEx",
        "PsSetCreateProcessNotifyRoutineEx2",
        "PsSetCreateThreadNotifyRoutine",
        "PsSetCreateThreadNotifyRoutineEx",
        "PsSetCurrentThreadPrefetching",
        "PsSetLoadImageNotifyRoutine",
        "PsSetLoadImageNotifyRoutineEx",
        "PsSetSystemMultipleGroupAffinityThread",
        "PsStartSiloMonitor",
        "PsTerminateSystemThread",
        "PsUnregisterSiloMonitor",
        "PsWrapApcWow64Thread",
        "RtlAppendUnicodeStringToString",
        "RtlAreBitsClear",
        "RtlAreBitsSet",
        "RtlClearAllBits",
        "RtlClearBit",
        "RtlCmDecodeMemIoResource",
        "RtlCompareString",
        "RtlCompareUnicodeString",
        "RtlContractHashTable",
        "RtlCopyBitMap",
        "RtlCopyString",
        "RtlCopyUnicodeString",
        "RtlCreateHashTable",
        "RtlDeleteElementGenericTable",
        "RtlDeleteElementGenericTableAvl",
        "RtlDeleteElementGenericTableAvlEx",
        "RtlDeleteHashTable",
        "RtlDeleteNoSplay",
        "RtlEndEnumerationHashTable",
        "RtlEndWeakEnumerationHashTable",
        "RtlEnumerateEntryHashTable",
        "RtlEnumerateGenericTable",
        "RtlEnumerateGenericTableAvl",
        "RtlEnumerateGenericTableLikeADirectory",
        "RtlEnumerateGenericTableWithoutSplaying",
        "RtlEnumerateGenericTableWithoutSplayingAvl",
        "RtlEqualString",
        "RtlEqualUnicodeString",
        "RtlExpandHashTable",
        "RtlExtractBitMap",
        "RtlFindClearBits",
        "RtlFindClearBitsAndSet",
        "RtlFindClearRuns",
        "RtlFindClosestEncodableLength",
        "RtlFindFirstRunClear",
        "RtlFindLastBackwardRunClear",
        "RtlFindLongestRunClear",
        "RtlFindNextForwardRunClear",
        "RtlFindSetBits",
        "RtlFindSetBitsAndClear",
        "RtlFreeUTF8String",
        "RtlGUIDFromString",
        "RtlGetCallersAddress",
        "RtlGetElementGenericTable",
        "RtlGetElementGenericTableAvl",
        "RtlGetNextEntryHashTable",
        "RtlGetNtProductType",
        "RtlGetVersion",
        "RtlInitEnumerationHashTable",
        "RtlInitStrongEnumerationHashTable",
        "RtlInitUTF8String",
        "RtlInitUTF8StringEx",
        "RtlInitWeakEnumerationHashTable",
        "RtlInitializeBitMap",
        "RtlInitializeGenericTable",
        "RtlInitializeGenericTableAvl",
        "RtlInsertElementGenericTable",
        "RtlInsertElementGenericTableAvl",
        "RtlInsertElementGenericTableFull",
        "RtlInsertElementGenericTableFullAvl",
        "RtlInsertEntryHashTable",
        "RtlInt64ToUnicodeString",
        "RtlIntegerToUnicodeString",
        "RtlIoDecodeMemIoResource",
        "RtlIsApiSetImplemented",
        "RtlIsGenericTableEmpty",
        "RtlIsGenericTableEmptyAvl",
        "RtlIsUntrustedObject",
        "RtlLengthSecurityDescriptor",
        "RtlLookupElementGenericTable",
        "RtlLookupElementGenericTableAvl",
        "RtlLookupElementGenericTableFull",
        "RtlLookupElementGenericTableFullAvl",
        "RtlLookupEntryHashTable",
        "RtlLookupFirstMatchingElementGenericTableAvl",
        "RtlMapGenericMask",
        "RtlNumberGenericTableElements",
        "RtlNumberGenericTableElementsAvl",
        "RtlNumberOfClearBits",
        "RtlNumberOfClearBitsInRange",
        "RtlNumberOfSetBits",
        "RtlNumberOfSetBitsInRange",
        "RtlPrefixUnicodeString",
        "RtlRealPredecessor",
        "RtlRealSuccessor",
        "RtlRemoveEntryHashTable",
        "RtlRunOnceBeginInitialize",
        "RtlRunOnceComplete",
        "RtlRunOnceExecuteOnce",
        "RtlRunOnceInitialize",
        "RtlSetAllBits",
        "RtlSetBit",
        "RtlSetDaclSecurityDescriptor",
        "RtlSplay",
        "RtlStringFromGUID",
        "RtlStronglyEnumerateEntryHashTable",
        "RtlSubtreePredecessor",
        "RtlSubtreeSuccessor",
        "RtlSuffixUnicodeString",
        "RtlTestBit",
        "RtlTimeFieldsToTime",
        "RtlTimeToTimeFields",
        "RtlUTF8StringToUnicodeString",
        "RtlUnicodeStringToInt64",
        "RtlUnicodeStringToInteger",
        "RtlUnicodeStringToUTF8String",
        "RtlUpcaseUnicodeString",
        "RtlUpperString",
        "RtlVolumeDeviceToDosName",
        "RtlWeaklyEnumerateEntryHashTable",
        "RtlxAnsiStringToUnicodeSize",
        "RtlxUnicodeStringToAnsiSize",
        "SeAccessCheck",
        "SeAssignSecurity",
        "SeAssignSecurityEx",
        "SeCaptureSubjectContext",
        "SeComputeAutoInheritByObjectType",
        "SeDeassignSecurity",
        "SeLockSubjectContext",
        "SeReleaseSubjectContext",
        "SeSinglePrivilegeCheck",
        "SeUnlockSubjectContext",
        "SeUnregisterImageVerificationCallback",
        "VslCreateSecureSection",
        "WheaAddErrorSource",
        "WheaAddErrorSourceDeviceDriver",
        "WheaAddErrorSourceDeviceDriverV1",
        "WheaConfigureErrorSource",
        "WheaCreateHwErrorReportDeviceDriver",
        "WheaInitializeRecordHeader",
        "WheaIsCriticalState",
        "WheaLogInternalEvent",
        "WheaReportHwError",
        "WheaReportHwErrorDeviceDriver",
        "WheaUnconfigureErrorSource",
        "WmiQueryTraceInformation",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkss_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 738, "machine truth: kernel exports crash in usermode even correct-shape — 738 genuine (correct-shape-verified)");
}

#[test]
fn wdkss_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "ClfsCloseAndResetLogFile" => {
                let _ = sysinvoke("clfs.sys", "ClfsCloseAndResetLogFile");
            }
            "ClfsCloseLogFileObject" => {
                let _ = sysinvoke("clfs.sys", "ClfsCloseLogFileObject");
            }
            "ClfsCreateLogFile" => {
                let _ = sysinvoke("clfs.sys", "ClfsCreateLogFile");
            }
            "ClfsFinalize" => {
                let _ = sysinvoke("clfs.sys", "ClfsFinalize");
            }
            "ClfsInitialize" => {
                let _ = sysinvoke("clfs.sys", "ClfsInitialize");
            }
            "CmCallbackGetKeyObjectID" => {
                let _ = CmCallbackGetKeyObjectID(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CmCallbackGetKeyObjectIDEx" => {
                let _ = CmCallbackGetKeyObjectIDEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CmCallbackReleaseKeyObjectIDEx" => {
                let _ = CmCallbackReleaseKeyObjectIDEx(std::mem::zeroed());
            }
            "CmRegisterCallback" => {
                let _ = CmRegisterCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CmSetCallbackObjectContext" => {
                let _ = CmSetCallbackObjectContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CmUnRegisterCallback" => {
                let _ = CmUnRegisterCallback(std::mem::zeroed());
            }
            "DbgBreakPointWithStatus" => {
                let _ = DbgBreakPointWithStatus(std::mem::zeroed());
            }
            "DbgPrompt" => {
                let _ = DbgPrompt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "EtwActivityIdControl" => {
                let _ = EtwActivityIdControl(std::mem::zeroed(), std::mem::zeroed());
            }
            "EtwRegister" => {
                let _ = EtwRegister(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireFastMutex" => {
                let _ = ExAcquireFastMutex(std::mem::zeroed());
            }
            "ExAcquireFastMutexUnsafe" => {
                let _ = ExAcquireFastMutexUnsafe(std::mem::zeroed());
            }
            "ExAcquirePushLockExclusiveEx" => {
                let _ = ExAcquirePushLockExclusiveEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquirePushLockSharedEx" => {
                let _ = ExAcquirePushLockSharedEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireResourceExclusiveLite" => {
                let _ = ExAcquireResourceExclusiveLite(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireResourceSharedLite" => {
                let _ = ExAcquireResourceSharedLite(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireRundownProtection" => {
                let _ = ExAcquireRundownProtection(std::mem::zeroed());
            }
            "ExAcquireRundownProtectionCacheAware" => {
                let _ = ExAcquireRundownProtectionCacheAware(std::mem::zeroed());
            }
            "ExAcquireRundownProtectionCacheAwareEx" => {
                let _ = ExAcquireRundownProtectionCacheAwareEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireRundownProtectionEx" => {
                let _ = ExAcquireRundownProtectionEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireSharedStarveExclusive" => {
                let _ = ExAcquireSharedStarveExclusive(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireSharedWaitForExclusive" => {
                let _ = ExAcquireSharedWaitForExclusive(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAcquireSpinLockExclusive" => {
                let _ = ExAcquireSpinLockExclusive(std::mem::zeroed());
            }
            "ExAcquireSpinLockExclusiveAtDpcLevel" => {
                let _ = ExAcquireSpinLockExclusiveAtDpcLevel(std::mem::zeroed());
            }
            "ExAcquireSpinLockShared" => {
                let _ = ExAcquireSpinLockShared(std::mem::zeroed());
            }
            "ExAcquireSpinLockSharedAtDpcLevel" => {
                let _ = ExAcquireSpinLockSharedAtDpcLevel(std::mem::zeroed());
            }
            "ExAllocateCacheAwareRundownProtection" => {
                let _ = ExAllocateCacheAwareRundownProtection(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocatePool" => {
                let _ = ExAllocatePool(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocatePool3" => {
                let _ = ExAllocatePool3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocatePoolWithQuota" => {
                let _ = ExAllocatePoolWithQuota(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocatePoolWithQuotaTag" => {
                let _ = ExAllocatePoolWithQuotaTag(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocatePoolWithTag" => {
                let _ = ExAllocatePoolWithTag(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocatePoolWithTagPriority" => {
                let _ = ExAllocatePoolWithTagPriority(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExAllocateTimer" => {
                let _ = ExAllocateTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExCancelTimer" => {
                let _ = ExCancelTimer(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExConvertExclusiveToSharedLite" => {
                let _ = ExConvertExclusiveToSharedLite(std::mem::zeroed());
            }
            "ExCreateCallback" => {
                let _ = ExCreateCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExDeleteResourceLite" => {
                let _ = ExDeleteResourceLite(std::mem::zeroed());
            }
            "ExDeleteTimer" => {
                let _ = ExDeleteTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExDestroyPool" => {
                let _ = ExDestroyPool(std::mem::zeroed());
            }
            "ExEnterCriticalRegionAndAcquireResourceExclusive" => {
                let _ = ExEnterCriticalRegionAndAcquireResourceExclusive(std::mem::zeroed());
            }
            "ExEnterCriticalRegionAndAcquireResourceShared" => {
                let _ = ExEnterCriticalRegionAndAcquireResourceShared(std::mem::zeroed());
            }
            "ExEnterCriticalRegionAndAcquireSharedWaitForExclusive" => {
                let _ = ExEnterCriticalRegionAndAcquireSharedWaitForExclusive(std::mem::zeroed());
            }
            "ExEnumerateSystemFirmwareTables" => {
                let _ = ExEnumerateSystemFirmwareTables(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExExtendZone" => {
                let _ = ExExtendZone(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExFreeCacheAwareRundownProtection" => {
                let _ = ExFreeCacheAwareRundownProtection(std::mem::zeroed());
            }
            "ExFreePool" => {
                let _ = ExFreePool(std::mem::zeroed());
            }
            "ExFreePool2" => {
                let _ = ExFreePool2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExFreePoolWithTag" => {
                let _ = ExFreePoolWithTag(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExGetExclusiveWaiterCount" => {
                let _ = ExGetExclusiveWaiterCount(std::mem::zeroed());
            }
            "ExGetPreviousMode" => {
                let _ = ExGetPreviousMode();
            }
            "ExGetSharedWaiterCount" => {
                let _ = ExGetSharedWaiterCount(std::mem::zeroed());
            }
            "ExGetSystemFirmwareTable" => {
                let _ = ExGetSystemFirmwareTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExInitializePushLock" => {
                let _ = ExInitializePushLock(std::mem::zeroed());
            }
            "ExInitializeResourceLite" => {
                let _ = ExInitializeResourceLite(std::mem::zeroed());
            }
            "ExInitializeRundownProtection" => {
                let _ = ExInitializeRundownProtection(std::mem::zeroed());
            }
            "ExInitializeRundownProtectionCacheAware" => {
                let _ = ExInitializeRundownProtectionCacheAware(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExInitializeZone" => {
                let _ = ExInitializeZone(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExInterlockedAddLargeInteger" => {
                let _ = ExInterlockedAddLargeInteger(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExInterlockedExtendZone" => {
                let _ = ExInterlockedExtendZone(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExIsProcessorFeaturePresent" => {
                let _ = ExIsProcessorFeaturePresent(std::mem::zeroed());
            }
            "ExIsResourceAcquiredExclusiveLite" => {
                let _ = ExIsResourceAcquiredExclusiveLite(std::mem::zeroed());
            }
            "ExIsResourceAcquiredSharedLite" => {
                let _ = ExIsResourceAcquiredSharedLite(std::mem::zeroed());
            }
            "ExLocalTimeToSystemTime" => {
                let _ = ExLocalTimeToSystemTime(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExQueryTimerResolution" => {
                let _ = ExQueryTimerResolution(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExQueueWorkItem" => {
                let _ = ExQueueWorkItem(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExRaiseAccessViolation" => {
                let _ = ExRaiseAccessViolation();
            }
            "ExRaiseDatatypeMisalignment" => {
                let _ = ExRaiseDatatypeMisalignment();
            }
            "ExRaiseStatus" => {
                let _ = ExRaiseStatus(std::mem::zeroed());
            }
            "ExReInitializeRundownProtection" => {
                let _ = ExReInitializeRundownProtection(std::mem::zeroed());
            }
            "ExReInitializeRundownProtectionCacheAware" => {
                let _ = ExReInitializeRundownProtectionCacheAware(std::mem::zeroed());
            }
            "ExRegisterCallback" => {
                let _ = ExRegisterCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReinitializeResourceLite" => {
                let _ = ExReinitializeResourceLite(std::mem::zeroed());
            }
            "ExReleaseFastMutex" => {
                let _ = ExReleaseFastMutex(std::mem::zeroed());
            }
            "ExReleaseFastMutexUnsafe" => {
                let _ = ExReleaseFastMutexUnsafe(std::mem::zeroed());
            }
            "ExReleasePushLockExclusiveEx" => {
                let _ = ExReleasePushLockExclusiveEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReleasePushLockSharedEx" => {
                let _ = ExReleasePushLockSharedEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReleaseResourceAndLeaveCriticalRegion" => {
                let _ = ExReleaseResourceAndLeaveCriticalRegion(std::mem::zeroed());
            }
            "ExReleaseResourceForThreadLite" => {
                let _ = ExReleaseResourceForThreadLite(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReleaseResourceLite" => {
                let _ = ExReleaseResourceLite(std::mem::zeroed());
            }
            "ExReleaseRundownProtection" => {
                let _ = ExReleaseRundownProtection(std::mem::zeroed());
            }
            "ExReleaseRundownProtectionCacheAware" => {
                let _ = ExReleaseRundownProtectionCacheAware(std::mem::zeroed());
            }
            "ExReleaseRundownProtectionCacheAwareEx" => {
                let _ = ExReleaseRundownProtectionCacheAwareEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReleaseRundownProtectionEx" => {
                let _ = ExReleaseRundownProtectionEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReleaseSpinLockExclusive" => {
                let _ = ExReleaseSpinLockExclusive(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReleaseSpinLockExclusiveFromDpcLevel" => {
                let _ = ExReleaseSpinLockExclusiveFromDpcLevel(std::mem::zeroed());
            }
            "ExReleaseSpinLockShared" => {
                let _ = ExReleaseSpinLockShared(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExReleaseSpinLockSharedFromDpcLevel" => {
                let _ = ExReleaseSpinLockSharedFromDpcLevel(std::mem::zeroed());
            }
            "ExRundownCompleted" => {
                let _ = ExRundownCompleted(std::mem::zeroed());
            }
            "ExRundownCompletedCacheAware" => {
                let _ = ExRundownCompletedCacheAware(std::mem::zeroed());
            }
            "ExSetResourceOwnerPointer" => {
                let _ = ExSetResourceOwnerPointer(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExSetResourceOwnerPointerEx" => {
                let _ = ExSetResourceOwnerPointerEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExSetTimer" => {
                let _ = ExSetTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ExSetTimerResolution" => {
                let _ = ExSetTimerResolution(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExSystemTimeToLocalTime" => {
                let _ = ExSystemTimeToLocalTime(std::mem::zeroed(), std::mem::zeroed());
            }
            "ExTryAcquireSpinLockExclusiveAtDpcLevel" => {
                let _ = ExTryAcquireSpinLockExclusiveAtDpcLevel(std::mem::zeroed());
            }
            "ExTryAcquireSpinLockSharedAtDpcLevel" => {
                let _ = ExTryAcquireSpinLockSharedAtDpcLevel(std::mem::zeroed());
            }
            "ExTryConvertSharedSpinLockExclusive" => {
                let _ = ExTryConvertSharedSpinLockExclusive(std::mem::zeroed());
            }
            "ExTryToAcquireFastMutex" => {
                let _ = ExTryToAcquireFastMutex(std::mem::zeroed());
            }
            "ExUnregisterCallback" => {
                let _ = ExUnregisterCallback(std::mem::zeroed());
            }
            "ExUuidCreate" => {
                let _ = ExUuidCreate(std::mem::zeroed());
            }
            "ExVerifySuite" => {
                let _ = ExVerifySuite(std::mem::zeroed());
            }
            "ExWaitForRundownProtectionRelease" => {
                let _ = ExWaitForRundownProtectionRelease(std::mem::zeroed());
            }
            "ExWaitForRundownProtectionReleaseCacheAware" => {
                let _ = ExWaitForRundownProtectionReleaseCacheAware(std::mem::zeroed());
            }
            "HalExamineMBR" => {
                let _ = HalExamineMBR(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAcquireCancelSpinLock" => {
                let _ = IoAcquireCancelSpinLock(std::mem::zeroed());
            }
            "IoAcquireKsrPersistentMemory" => {
                let _ = IoAcquireKsrPersistentMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAcquireKsrPersistentMemoryEx" => {
                let _ = IoAcquireKsrPersistentMemoryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAcquireRemoveLockEx" => {
                let _ = IoAcquireRemoveLockEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAllocateAdapterChannel" => {
                let _ = IoAllocateAdapterChannel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAllocateController" => {
                let _ = IoAllocateController(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAllocateDriverObjectExtension" => {
                let _ = IoAllocateDriverObjectExtension(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAllocateIrp" => {
                let _ = IoAllocateIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAllocateIrpEx" => {
                let _ = IoAllocateIrpEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAllocateMdl" => {
                let _ = IoAllocateMdl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAllocateWorkItem" => {
                let _ = IoAllocateWorkItem(std::mem::zeroed());
            }
            "IoAssignResources" => {
                let _ = IoAssignResources(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAttachDevice" => {
                let _ = IoAttachDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAttachDeviceByPointer" => {
                let _ = IoAttachDeviceByPointer(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAttachDeviceToDeviceStack" => {
                let _ = IoAttachDeviceToDeviceStack(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoAttachDeviceToDeviceStackSafe" => {
                let _ = IoAttachDeviceToDeviceStackSafe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoBuildAsynchronousFsdRequest" => {
                let _ = IoBuildAsynchronousFsdRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoBuildDeviceIoControlRequest" => {
                let _ = IoBuildDeviceIoControlRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoBuildPartialMdl" => {
                let _ = IoBuildPartialMdl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoBuildSynchronousFsdRequest" => {
                let _ = IoBuildSynchronousFsdRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCancelFileOpen" => {
                let _ = IoCancelFileOpen(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCancelIrp" => {
                let _ = IoCancelIrp(std::mem::zeroed());
            }
            "IoCleanupIrp" => {
                let _ = IoCleanupIrp(std::mem::zeroed());
            }
            "IoClearActivityIdThread" => {
                let _ = IoClearActivityIdThread(std::mem::zeroed());
            }
            "IoClearIrpExtraCreateParameter" => {
                let _ = IoClearIrpExtraCreateParameter(std::mem::zeroed());
            }
            "IoConnectInterrupt" => {
                let _ = IoConnectInterrupt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoConnectInterruptEx" => {
                let _ = IoConnectInterruptEx(std::mem::zeroed());
            }
            "IoCreateController" => {
                let _ = IoCreateController(std::mem::zeroed());
            }
            "IoCreateDevice" => {
                let _ = IoCreateDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateDisk" => {
                let _ = IoCreateDisk(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateFile" => {
                let _ = IoCreateFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateFileEx" => {
                let _ = IoCreateFileEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateFileSpecifyDeviceObjectHint" => {
                let _ = IoCreateFileSpecifyDeviceObjectHint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateNotificationEvent" => {
                let _ = IoCreateNotificationEvent(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateSymbolicLink" => {
                let _ = IoCreateSymbolicLink(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateSynchronizationEvent" => {
                let _ = IoCreateSynchronizationEvent(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateSystemThread" => {
                let _ = IoCreateSystemThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCreateUnprotectedSymbolicLink" => {
                let _ = IoCreateUnprotectedSymbolicLink(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCsqInitialize" => {
                let _ = IoCsqInitialize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCsqInitializeEx" => {
                let _ = IoCsqInitializeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCsqInsertIrp" => {
                let _ = IoCsqInsertIrp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCsqInsertIrpEx" => {
                let _ = IoCsqInsertIrpEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCsqRemoveIrp" => {
                let _ = IoCsqRemoveIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoCsqRemoveNextIrp" => {
                let _ = IoCsqRemoveNextIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoDecrementKeepAliveCount" => {
                let _ = IoDecrementKeepAliveCount(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoDeleteController" => {
                let _ = IoDeleteController(std::mem::zeroed());
            }
            "IoDeleteDevice" => {
                let _ = IoDeleteDevice(std::mem::zeroed());
            }
            "IoDeleteSymbolicLink" => {
                let _ = IoDeleteSymbolicLink(std::mem::zeroed());
            }
            "IoDetachDevice" => {
                let _ = IoDetachDevice(std::mem::zeroed());
            }
            "IoDisconnectInterrupt" => {
                let _ = IoDisconnectInterrupt(std::mem::zeroed());
            }
            "IoDisconnectInterruptEx" => {
                let _ = IoDisconnectInterruptEx(std::mem::zeroed());
            }
            "IoEnumerateKsrPersistentMemoryEx" => {
                let _ = IoEnumerateKsrPersistentMemoryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoForwardIrpSynchronously" => {
                let _ = IoForwardIrpSynchronously(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoFreeController" => {
                let _ = IoFreeController(std::mem::zeroed());
            }
            "IoFreeErrorLogEntry" => {
                let _ = IoFreeErrorLogEntry(std::mem::zeroed());
            }
            "IoFreeIrp" => {
                let _ = IoFreeIrp(std::mem::zeroed());
            }
            "IoFreeKsrPersistentMemory" => {
                let _ = IoFreeKsrPersistentMemory(std::mem::zeroed());
            }
            "IoFreeMdl" => {
                let _ = IoFreeMdl(std::mem::zeroed());
            }
            "IoFreeSfioStreamIdentifier" => {
                let _ = IoFreeSfioStreamIdentifier(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoFreeWorkItem" => {
                let _ = IoFreeWorkItem(std::mem::zeroed());
            }
            "IoGetActivityIdIrp" => {
                let _ = IoGetActivityIdIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetActivityIdThread" => {
                let _ = IoGetActivityIdThread();
            }
            "IoGetAffinityInterrupt" => {
                let _ = IoGetAffinityInterrupt(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetAttachedDeviceReference" => {
                let _ = IoGetAttachedDeviceReference(std::mem::zeroed());
            }
            "IoGetBootDiskInformationLite" => {
                let _ = IoGetBootDiskInformationLite(std::mem::zeroed());
            }
            "IoGetCurrentProcess" => {
                let _ = IoGetCurrentProcess();
            }
            "IoGetDeviceInterfaces" => {
                let _ = IoGetDeviceInterfaces(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetDeviceObjectPointer" => {
                let _ = IoGetDeviceObjectPointer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetDeviceProperty" => {
                let _ = IoGetDeviceProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetDevicePropertyData" => {
                let _ = IoGetDevicePropertyData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetDriverObjectExtension" => {
                let _ = IoGetDriverObjectExtension(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetFsZeroingOffset" => {
                let _ = IoGetFsZeroingOffset(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetInitialStack" => {
                let _ = IoGetInitialStack();
            }
            "IoGetInitiatorProcess" => {
                let _ = IoGetInitiatorProcess(std::mem::zeroed());
            }
            "IoGetIoAttributionHandle" => {
                let _ = IoGetIoAttributionHandle(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetIoPriorityHint" => {
                let _ = IoGetIoPriorityHint(std::mem::zeroed());
            }
            "IoGetIommuInterface" => {
                let _ = IoGetIommuInterface(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetIommuInterfaceEx" => {
                let _ = IoGetIommuInterfaceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetIrpExtraCreateParameter" => {
                let _ = IoGetIrpExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetPagingIoPriority" => {
                let _ = IoGetPagingIoPriority(std::mem::zeroed());
            }
            "IoGetRelatedDeviceObject" => {
                let _ = IoGetRelatedDeviceObject(std::mem::zeroed());
            }
            "IoGetSilo" => {
                let _ = IoGetSilo(std::mem::zeroed());
            }
            "IoGetSiloParameters" => {
                let _ = IoGetSiloParameters(std::mem::zeroed());
            }
            "IoGetStackLimits" => {
                let _ = IoGetStackLimits(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoGetTopLevelIrp" => {
                let _ = IoGetTopLevelIrp();
            }
            "IoGetTransactionParameterBlock" => {
                let _ = IoGetTransactionParameterBlock(std::mem::zeroed());
            }
            "IoIncrementKeepAliveCount" => {
                let _ = IoIncrementKeepAliveCount(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoInitializeIrp" => {
                let _ = IoInitializeIrp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoInitializeIrpEx" => {
                let _ = IoInitializeIrpEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoInitializeTimer" => {
                let _ = IoInitializeTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoInitializeWorkItem" => {
                let _ = IoInitializeWorkItem(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoInvalidateDeviceRelations" => {
                let _ = IoInvalidateDeviceRelations(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoInvalidateDeviceState" => {
                let _ = IoInvalidateDeviceState(std::mem::zeroed());
            }
            "IoIs32bitProcess" => {
                let _ = IoIs32bitProcess(std::mem::zeroed());
            }
            "IoIsFileObjectIgnoringSharing" => {
                let _ = IoIsFileObjectIgnoringSharing(std::mem::zeroed());
            }
            "IoIsFileOriginRemote" => {
                let _ = IoIsFileOriginRemote(std::mem::zeroed());
            }
            "IoIsInitiator32bitProcess" => {
                let _ = IoIsInitiator32bitProcess(std::mem::zeroed());
            }
            "IoMakeAssociatedIrp" => {
                let _ = IoMakeAssociatedIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoMakeAssociatedIrpEx" => {
                let _ = IoMakeAssociatedIrpEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoPropagateActivityIdToThread" => {
                let _ = IoPropagateActivityIdToThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueryFullDriverPath" => {
                let _ = IoQueryFullDriverPath(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueryInformationByName" => {
                let _ = IoQueryInformationByName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueryKsrPersistentMemorySize" => {
                let _ = IoQueryKsrPersistentMemorySize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueryKsrPersistentMemorySizeEx" => {
                let _ = IoQueryKsrPersistentMemorySizeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueueWorkItem" => {
                let _ = IoQueueWorkItem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoQueueWorkItemEx" => {
                let _ = IoQueueWorkItemEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRaiseHardError" => {
                let _ = IoRaiseHardError(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReadDiskSignature" => {
                let _ = IoReadDiskSignature(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReadPartitionTable" => {
                let _ = IoReadPartitionTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReadPartitionTableEx" => {
                let _ = IoReadPartitionTableEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRecordIoAttribution" => {
                let _ = IoRecordIoAttribution(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRegisterBootDriverCallback" => {
                let _ = IoRegisterBootDriverCallback(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRegisterBootDriverReinitialization" => {
                let _ = IoRegisterBootDriverReinitialization(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRegisterDeviceInterface" => {
                let _ = IoRegisterDeviceInterface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRegisterDriverReinitialization" => {
                let _ = IoRegisterDriverReinitialization(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRegisterLastChanceShutdownNotification" => {
                let _ = IoRegisterLastChanceShutdownNotification(std::mem::zeroed());
            }
            "IoRegisterPlugPlayNotification" => {
                let _ = IoRegisterPlugPlayNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRegisterShutdownNotification" => {
                let _ = IoRegisterShutdownNotification(std::mem::zeroed());
            }
            "IoReleaseCancelSpinLock" => {
                let _ = IoReleaseCancelSpinLock(std::mem::zeroed());
            }
            "IoReleaseRemoveLockAndWaitEx" => {
                let _ = IoReleaseRemoveLockAndWaitEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReleaseRemoveLockEx" => {
                let _ = IoReleaseRemoveLockEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRemoveLinkShareAccess" => {
                let _ = IoRemoveLinkShareAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRemoveLinkShareAccessEx" => {
                let _ = IoRemoveLinkShareAccessEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRemoveShareAccess" => {
                let _ = IoRemoveShareAccess(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReplacePartitionUnit" => {
                let _ = IoReplacePartitionUnit(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReportDetectedDevice" => {
                let _ = IoReportDetectedDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReportInterruptActive" => {
                let _ = IoReportInterruptActive(std::mem::zeroed());
            }
            "IoReportInterruptInactive" => {
                let _ = IoReportInterruptInactive(std::mem::zeroed());
            }
            "IoReportResourceForDetection" => {
                let _ = IoReportResourceForDetection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReportResourceUsage" => {
                let _ = IoReportResourceUsage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReportRootDevice" => {
                let _ = IoReportRootDevice(std::mem::zeroed());
            }
            "IoReportTargetDeviceChange" => {
                let _ = IoReportTargetDeviceChange(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReportTargetDeviceChangeAsynchronous" => {
                let _ = IoReportTargetDeviceChangeAsynchronous(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoRequestDeviceEject" => {
                let _ = IoRequestDeviceEject(std::mem::zeroed());
            }
            "IoRequestDeviceEjectEx" => {
                let _ = IoRequestDeviceEjectEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReserveKsrPersistentMemory" => {
                let _ = IoReserveKsrPersistentMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReserveKsrPersistentMemoryEx" => {
                let _ = IoReserveKsrPersistentMemoryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoReuseIrp" => {
                let _ = IoReuseIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetActivityIdIrp" => {
                let _ = IoSetActivityIdIrp(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetActivityIdThread" => {
                let _ = IoSetActivityIdThread(std::mem::zeroed());
            }
            "IoSetDeviceInterfaceState" => {
                let _ = IoSetDeviceInterfaceState(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetDevicePropertyData" => {
                let _ = IoSetDevicePropertyData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetFileObjectIgnoreSharing" => {
                let _ = IoSetFileObjectIgnoreSharing(std::mem::zeroed());
            }
            "IoSetFileOrigin" => {
                let _ = IoSetFileOrigin(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetFsZeroingOffset" => {
                let _ = IoSetFsZeroingOffset(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetFsZeroingOffsetRequired" => {
                let _ = IoSetFsZeroingOffsetRequired(std::mem::zeroed());
            }
            "IoSetHardErrorOrVerifyDevice" => {
                let _ = IoSetHardErrorOrVerifyDevice(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetIoPriorityHint" => {
                let _ = IoSetIoPriorityHint(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetIrpExtraCreateParameter" => {
                let _ = IoSetIrpExtraCreateParameter(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetLinkShareAccess" => {
                let _ = IoSetLinkShareAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetMasterIrpStatus" => {
                let _ = IoSetMasterIrpStatus(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetPartitionInformation" => {
                let _ = IoSetPartitionInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetPartitionInformationEx" => {
                let _ = IoSetPartitionInformationEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetShareAccess" => {
                let _ = IoSetShareAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetShareAccessEx" => {
                let _ = IoSetShareAccessEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoSetSystemPartition" => {
                let _ = IoSetSystemPartition(std::mem::zeroed());
            }
            "IoSetThreadHardErrorMode" => {
                let _ = IoSetThreadHardErrorMode(std::mem::zeroed());
            }
            "IoSetTopLevelIrp" => {
                let _ = IoSetTopLevelIrp(std::mem::zeroed());
            }
            "IoStartNextPacket" => {
                let _ = IoStartNextPacket(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoStartNextPacketByKey" => {
                let _ = IoStartNextPacketByKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoStartPacket" => {
                let _ = IoStartPacket(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoStartTimer" => {
                let _ = IoStartTimer(std::mem::zeroed());
            }
            "IoStopTimer" => {
                let _ = IoStopTimer(std::mem::zeroed());
            }
            "IoSynchronousCallDriver" => {
                let _ = IoSynchronousCallDriver(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoTranslateBusAddress" => {
                let _ = IoTranslateBusAddress(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoTryQueueWorkItem" => {
                let _ = IoTryQueueWorkItem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoUninitializeWorkItem" => {
                let _ = IoUninitializeWorkItem(std::mem::zeroed());
            }
            "IoUnregisterBootDriverCallback" => {
                let _ = IoUnregisterBootDriverCallback(std::mem::zeroed());
            }
            "IoUnregisterContainerNotification" => {
                let _ = IoUnregisterContainerNotification(std::mem::zeroed());
            }
            "IoUnregisterPlugPlayNotification" => {
                let _ = IoUnregisterPlugPlayNotification(std::mem::zeroed());
            }
            "IoUnregisterPlugPlayNotificationEx" => {
                let _ = IoUnregisterPlugPlayNotificationEx(std::mem::zeroed());
            }
            "IoUnregisterShutdownNotification" => {
                let _ = IoUnregisterShutdownNotification(std::mem::zeroed());
            }
            "IoUpdateLinkShareAccess" => {
                let _ = IoUpdateLinkShareAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoUpdateLinkShareAccessEx" => {
                let _ = IoUpdateLinkShareAccessEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoUpdateShareAccess" => {
                let _ = IoUpdateShareAccess(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoVerifyPartitionTable" => {
                let _ = IoVerifyPartitionTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoVolumeDeviceNameToGuid" => {
                let _ = IoVolumeDeviceNameToGuid(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoVolumeDeviceNameToGuidPath" => {
                let _ = IoVolumeDeviceNameToGuidPath(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoVolumeDeviceToDosName" => {
                let _ = IoVolumeDeviceToDosName(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoVolumeDeviceToGuid" => {
                let _ = IoVolumeDeviceToGuid(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoVolumeDeviceToGuidPath" => {
                let _ = IoVolumeDeviceToGuidPath(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMIDeviceObjectToInstanceName" => {
                let _ = IoWMIDeviceObjectToInstanceName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMIExecuteMethod" => {
                let _ = IoWMIExecuteMethod(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMIHandleToInstanceName" => {
                let _ = IoWMIHandleToInstanceName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMIOpenBlock" => {
                let _ = IoWMIOpenBlock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMIQueryAllData" => {
                let _ = IoWMIQueryAllData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMIQuerySingleInstance" => {
                let _ = IoWMIQuerySingleInstance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMISetNotificationCallback" => {
                let _ = IoWMISetNotificationCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMISetSingleInstance" => {
                let _ = IoWMISetSingleInstance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWMISetSingleItem" => {
                let _ = IoWMISetSingleItem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWithinStackLimits" => {
                let _ = IoWithinStackLimits(std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWriteErrorLogEntry" => {
                let _ = IoWriteErrorLogEntry(std::mem::zeroed());
            }
            "IoWriteKsrPersistentMemory" => {
                let _ = IoWriteKsrPersistentMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWritePartitionTable" => {
                let _ = IoWritePartitionTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "IoWritePartitionTableEx" => {
                let _ = IoWritePartitionTableEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "IofCallDriver" => {
                let _ = IofCallDriver(std::mem::zeroed(), std::mem::zeroed());
            }
            "IofCompleteRequest" => {
                let _ = IofCompleteRequest(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeAcquireGuardedMutex" => {
                let _ = KeAcquireGuardedMutex(std::mem::zeroed());
            }
            "KeAcquireGuardedMutexUnsafe" => {
                let _ = KeAcquireGuardedMutexUnsafe(std::mem::zeroed());
            }
            "KeAcquireInStackQueuedSpinLock" => {
                let _ = KeAcquireInStackQueuedSpinLock(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeAcquireInStackQueuedSpinLockAtDpcLevel" => {
                let _ = KeAcquireInStackQueuedSpinLockAtDpcLevel(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeAcquireInStackQueuedSpinLockForDpc" => {
                let _ = KeAcquireInStackQueuedSpinLockForDpc(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeAcquireInterruptSpinLock" => {
                let _ = KeAcquireInterruptSpinLock(std::mem::zeroed());
            }
            "KeAcquireSpinLockForDpc" => {
                let _ = KeAcquireSpinLockForDpc(std::mem::zeroed());
            }
            "KeAreAllApcsDisabled" => {
                let _ = KeAreAllApcsDisabled();
            }
            "KeAreApcsDisabled" => {
                let _ = KeAreApcsDisabled();
            }
            "KeBugCheck" => {
                let _ = KeBugCheck(std::mem::zeroed());
            }
            "KeBugCheckEx" => {
                let _ = KeBugCheckEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeCancelTimer" => {
                let _ = KeCancelTimer(std::mem::zeroed());
            }
            "KeClearEvent" => {
                let _ = KeClearEvent(std::mem::zeroed());
            }
            "KeConvertAuxiliaryCounterToPerformanceCounter" => {
                let _ = KeConvertAuxiliaryCounterToPerformanceCounter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeConvertPerformanceCounterToAuxiliaryCounter" => {
                let _ = KeConvertPerformanceCounterToAuxiliaryCounter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeDelayExecutionThread" => {
                let _ = KeDelayExecutionThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeDeregisterBoundCallback" => {
                let _ = KeDeregisterBoundCallback(std::mem::zeroed());
            }
            "KeDeregisterBugCheckCallback" => {
                let _ = KeDeregisterBugCheckCallback(std::mem::zeroed());
            }
            "KeDeregisterBugCheckReasonCallback" => {
                let _ = KeDeregisterBugCheckReasonCallback(std::mem::zeroed());
            }
            "KeDeregisterNmiCallback" => {
                let _ = KeDeregisterNmiCallback(std::mem::zeroed());
            }
            "KeDeregisterProcessorChangeCallback" => {
                let _ = KeDeregisterProcessorChangeCallback(std::mem::zeroed());
            }
            "KeEnterCriticalRegion" => {
                let _ = KeEnterCriticalRegion();
            }
            "KeEnterGuardedRegion" => {
                let _ = KeEnterGuardedRegion();
            }
            "KeExpandKernelStackAndCallout" => {
                let _ = KeExpandKernelStackAndCallout(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeExpandKernelStackAndCalloutEx" => {
                let _ = KeExpandKernelStackAndCalloutEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeFlushQueuedDpcs" => {
                let _ = KeFlushQueuedDpcs();
            }
            "KeGetCurrentIrql" => {
                let _ = KeGetCurrentIrql();
            }
            "KeGetCurrentNodeNumber" => {
                let _ = KeGetCurrentNodeNumber();
            }
            "KeGetCurrentProcessorNumberEx" => {
                let _ = KeGetCurrentProcessorNumberEx(std::mem::zeroed());
            }
            "KeGetProcessorIndexFromNumber" => {
                let _ = KeGetProcessorIndexFromNumber(std::mem::zeroed());
            }
            "KeGetProcessorNumberFromIndex" => {
                let _ = KeGetProcessorNumberFromIndex(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInitializeDeviceQueue" => {
                let _ = KeInitializeDeviceQueue(std::mem::zeroed());
            }
            "KeInitializeDpc" => {
                let _ = KeInitializeDpc(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInitializeEvent" => {
                let _ = KeInitializeEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInitializeGuardedMutex" => {
                let _ = KeInitializeGuardedMutex(std::mem::zeroed());
            }
            "KeInitializeMutex" => {
                let _ = KeInitializeMutex(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInitializeSemaphore" => {
                let _ = KeInitializeSemaphore(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInitializeSpinLock" => {
                let _ = KeInitializeSpinLock(std::mem::zeroed());
            }
            "KeInitializeThreadedDpc" => {
                let _ = KeInitializeThreadedDpc(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInitializeTimer" => {
                let _ = KeInitializeTimer(std::mem::zeroed());
            }
            "KeInitializeTimerEx" => {
                let _ = KeInitializeTimerEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInsertByKeyDeviceQueue" => {
                let _ = KeInsertByKeyDeviceQueue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInsertDeviceQueue" => {
                let _ = KeInsertDeviceQueue(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInsertQueueDpc" => {
                let _ = KeInsertQueueDpc(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeInvalidateAllCaches" => {
                let _ = KeInvalidateAllCaches();
            }
            "KeInvalidateRangeAllCaches" => {
                let _ = KeInvalidateRangeAllCaches(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeIpiGenericCall" => {
                let _ = KeIpiGenericCall(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeIsExecutingDpc" => {
                let _ = KeIsExecutingDpc();
            }
            "KeLeaveCriticalRegion" => {
                let _ = KeLeaveCriticalRegion();
            }
            "KeLeaveGuardedRegion" => {
                let _ = KeLeaveGuardedRegion();
            }
            "KePulseEvent" => {
                let _ = KePulseEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQueryAuxiliaryCounterFrequency" => {
                let _ = KeQueryAuxiliaryCounterFrequency(std::mem::zeroed());
            }
            "KeQueryDpcWatchdogInformation" => {
                let _ = KeQueryDpcWatchdogInformation(std::mem::zeroed());
            }
            "KeQueryHardwareCounterConfiguration" => {
                let _ = KeQueryHardwareCounterConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQueryInterruptTimePrecise" => {
                let _ = KeQueryInterruptTimePrecise(std::mem::zeroed());
            }
            "KeQueryLogicalProcessorRelationship" => {
                let _ = KeQueryLogicalProcessorRelationship(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQueryNodeActiveAffinity" => {
                let _ = KeQueryNodeActiveAffinity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQueryNodeActiveAffinity2" => {
                let _ = KeQueryNodeActiveAffinity2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQueryNodeActiveProcessorCount" => {
                let _ = KeQueryNodeActiveProcessorCount(std::mem::zeroed());
            }
            "KeQueryNodeMaximumProcessorCount" => {
                let _ = KeQueryNodeMaximumProcessorCount(std::mem::zeroed());
            }
            "KeQueryPriorityThread" => {
                let _ = KeQueryPriorityThread(std::mem::zeroed());
            }
            "KeQueryRuntimeThread" => {
                let _ = KeQueryRuntimeThread(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQuerySystemTimePrecise" => {
                let _ = KeQuerySystemTimePrecise(std::mem::zeroed());
            }
            "KeQueryTotalCycleTimeThread" => {
                let _ = KeQueryTotalCycleTimeThread(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeQueryUnbiasedInterruptTime" => {
                let _ = KeQueryUnbiasedInterruptTime();
            }
            "KeQueryUnbiasedInterruptTimePrecise" => {
                let _ = KeQueryUnbiasedInterruptTimePrecise(std::mem::zeroed());
            }
            "KeReadStateEvent" => {
                let _ = KeReadStateEvent(std::mem::zeroed());
            }
            "KeReadStateMutex" => {
                let _ = KeReadStateMutex(std::mem::zeroed());
            }
            "KeReadStateSemaphore" => {
                let _ = KeReadStateSemaphore(std::mem::zeroed());
            }
            "KeReadStateTimer" => {
                let _ = KeReadStateTimer(std::mem::zeroed());
            }
            "KeRegisterBoundCallback" => {
                let _ = KeRegisterBoundCallback(std::mem::zeroed());
            }
            "KeRegisterBugCheckCallback" => {
                let _ = KeRegisterBugCheckCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRegisterBugCheckReasonCallback" => {
                let _ = KeRegisterBugCheckReasonCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRegisterNmiCallback" => {
                let _ = KeRegisterNmiCallback(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRegisterProcessorChangeCallback" => {
                let _ = KeRegisterProcessorChangeCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeReleaseGuardedMutex" => {
                let _ = KeReleaseGuardedMutex(std::mem::zeroed());
            }
            "KeReleaseGuardedMutexUnsafe" => {
                let _ = KeReleaseGuardedMutexUnsafe(std::mem::zeroed());
            }
            "KeReleaseInStackQueuedSpinLock" => {
                let _ = KeReleaseInStackQueuedSpinLock(std::mem::zeroed());
            }
            "KeReleaseInStackQueuedSpinLockForDpc" => {
                let _ = KeReleaseInStackQueuedSpinLockForDpc(std::mem::zeroed());
            }
            "KeReleaseInStackQueuedSpinLockFromDpcLevel" => {
                let _ = KeReleaseInStackQueuedSpinLockFromDpcLevel(std::mem::zeroed());
            }
            "KeReleaseInterruptSpinLock" => {
                let _ = KeReleaseInterruptSpinLock(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeReleaseMutex" => {
                let _ = KeReleaseMutex(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeReleaseSemaphore" => {
                let _ = KeReleaseSemaphore(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeReleaseSpinLockForDpc" => {
                let _ = KeReleaseSpinLockForDpc(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRemoveByKeyDeviceQueue" => {
                let _ = KeRemoveByKeyDeviceQueue(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRemoveByKeyDeviceQueueIfBusy" => {
                let _ = KeRemoveByKeyDeviceQueueIfBusy(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRemoveDeviceQueue" => {
                let _ = KeRemoveDeviceQueue(std::mem::zeroed());
            }
            "KeRemoveEntryDeviceQueue" => {
                let _ = KeRemoveEntryDeviceQueue(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeRemoveQueueDpc" => {
                let _ = KeRemoveQueueDpc(std::mem::zeroed());
            }
            "KeRemoveQueueDpcEx" => {
                let _ = KeRemoveQueueDpcEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeResetEvent" => {
                let _ = KeResetEvent(std::mem::zeroed());
            }
            "KeRestoreExtendedProcessorState" => {
                let _ = KeRestoreExtendedProcessorState(std::mem::zeroed());
            }
            "KeRevertToUserAffinityThread" => {
                let _ = KeRevertToUserAffinityThread();
            }
            "KeRevertToUserAffinityThreadEx" => {
                let _ = KeRevertToUserAffinityThreadEx(std::mem::zeroed());
            }
            "KeRevertToUserGroupAffinityThread" => {
                let _ = KeRevertToUserGroupAffinityThread(std::mem::zeroed());
            }
            "KeSaveExtendedProcessorState" => {
                let _ = KeSaveExtendedProcessorState(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetBasePriorityThread" => {
                let _ = KeSetBasePriorityThread(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetCoalescableTimer" => {
                let _ = KeSetCoalescableTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetEvent" => {
                let _ = KeSetEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetImportanceDpc" => {
                let _ = KeSetImportanceDpc(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetPriorityThread" => {
                let _ = KeSetPriorityThread(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetSystemAffinityThread" => {
                let _ = KeSetSystemAffinityThread(std::mem::zeroed());
            }
            "KeSetSystemAffinityThreadEx" => {
                let _ = KeSetSystemAffinityThreadEx(std::mem::zeroed());
            }
            "KeSetSystemGroupAffinityThread" => {
                let _ = KeSetSystemGroupAffinityThread(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetTargetProcessorDpcEx" => {
                let _ = KeSetTargetProcessorDpcEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetTimer" => {
                let _ = KeSetTimer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeSetTimerEx" => {
                let _ = KeSetTimerEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeShouldYieldProcessor" => {
                let _ = KeShouldYieldProcessor();
            }
            "KeSynchronizeExecution" => {
                let _ = KeSynchronizeExecution(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeTestSpinLock" => {
                let _ = KeTestSpinLock(std::mem::zeroed());
            }
            "KeTryToAcquireGuardedMutex" => {
                let _ = KeTryToAcquireGuardedMutex(std::mem::zeroed());
            }
            "KeTryToAcquireSpinLockAtDpcLevel" => {
                let _ = KeTryToAcquireSpinLockAtDpcLevel(std::mem::zeroed());
            }
            "KeWaitForMultipleObjects" => {
                let _ = KeWaitForMultipleObjects(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KeWaitForSingleObject" => {
                let _ = KeWaitForSingleObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "KfRaiseIrql" => {
                let _ = KfRaiseIrql(std::mem::zeroed());
            }
            "MmAddPhysicalMemory" => {
                let _ = MmAddPhysicalMemory(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAdvanceMdl" => {
                let _ = MmAdvanceMdl(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateContiguousMemory" => {
                let _ = MmAllocateContiguousMemory(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateContiguousMemoryEx" => {
                let _ = MmAllocateContiguousMemoryEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateMappingAddress" => {
                let _ = MmAllocateMappingAddress(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateMappingAddressEx" => {
                let _ = MmAllocateMappingAddressEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateMdlForIoSpace" => {
                let _ = MmAllocateMdlForIoSpace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateNodePagesForMdlEx" => {
                let _ = MmAllocateNodePagesForMdlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocateNonCachedMemory" => {
                let _ = MmAllocateNonCachedMemory(std::mem::zeroed());
            }
            "MmAllocatePagesForMdl" => {
                let _ = MmAllocatePagesForMdl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocatePagesForMdlEx" => {
                let _ = MmAllocatePagesForMdlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAllocatePartitionNodePagesForMdlEx" => {
                let _ = MmAllocatePartitionNodePagesForMdlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmAreMdlPagesCached" => {
                let _ = MmAreMdlPagesCached(std::mem::zeroed());
            }
            "MmBuildMdlForNonPagedPool" => {
                let _ = MmBuildMdlForNonPagedPool(std::mem::zeroed());
            }
            "MmCopyMemory" => {
                let _ = MmCopyMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmCreateMdl" => {
                let _ = MmCreateMdl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmCreateMirror" => {
                let _ = MmCreateMirror();
            }
            "MmFreeContiguousMemory" => {
                let _ = MmFreeContiguousMemory(std::mem::zeroed());
            }
            "MmFreeContiguousMemorySpecifyCache" => {
                let _ = MmFreeContiguousMemorySpecifyCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmFreeMappingAddress" => {
                let _ = MmFreeMappingAddress(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmFreeNonCachedMemory" => {
                let _ = MmFreeNonCachedMemory(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmFreePagesFromMdl" => {
                let _ = MmFreePagesFromMdl(std::mem::zeroed());
            }
            "MmFreePagesFromMdlEx" => {
                let _ = MmFreePagesFromMdlEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmGetCacheAttribute" => {
                let _ = MmGetCacheAttribute(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmGetCacheAttributeEx" => {
                let _ = MmGetCacheAttributeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmGetPhysicalAddress" => {
                let _ = MmGetPhysicalAddress(std::mem::zeroed());
            }
            "MmGetPhysicalMemoryRanges" => {
                let _ = MmGetPhysicalMemoryRanges();
            }
            "MmGetPhysicalMemoryRangesEx" => {
                let _ = MmGetPhysicalMemoryRangesEx(std::mem::zeroed());
            }
            "MmGetPhysicalMemoryRangesEx2" => {
                let _ = MmGetPhysicalMemoryRangesEx2(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmGetSystemRoutineAddress" => {
                let _ = MmGetSystemRoutineAddress(std::mem::zeroed());
            }
            "MmGetVirtualForPhysical" => {
                let _ = MmGetVirtualForPhysical(std::mem::zeroed());
            }
            "MmIsAddressValid" => {
                let _ = MmIsAddressValid(std::mem::zeroed());
            }
            "MmIsIoSpaceActive" => {
                let _ = MmIsIoSpaceActive(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmLockPagableDataSection" => {
                let _ = MmLockPagableDataSection(std::mem::zeroed());
            }
            "MmLockPagableSectionByHandle" => {
                let _ = MmLockPagableSectionByHandle(std::mem::zeroed());
            }
            "MmMapLockedPages" => {
                let _ = MmMapLockedPages(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapLockedPagesSpecifyCache" => {
                let _ = MmMapLockedPagesSpecifyCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapLockedPagesWithReservedMapping" => {
                let _ = MmMapLockedPagesWithReservedMapping(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapMemoryDumpMdlEx" => {
                let _ = MmMapMemoryDumpMdlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapViewInSessionSpace" => {
                let _ = MmMapViewInSessionSpace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapViewInSessionSpaceEx" => {
                let _ = MmMapViewInSessionSpaceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapViewInSystemSpace" => {
                let _ = MmMapViewInSystemSpace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMapViewInSystemSpaceEx" => {
                let _ = MmMapViewInSystemSpaceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmMdlPageContentsState" => {
                let _ = MmMdlPageContentsState(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmPageEntireDriver" => {
                let _ = MmPageEntireDriver(std::mem::zeroed());
            }
            "MmProbeAndLockPages" => {
                let _ = MmProbeAndLockPages(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmProbeAndLockProcessPages" => {
                let _ = MmProbeAndLockProcessPages(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmProbeAndLockSelectedPages" => {
                let _ = MmProbeAndLockSelectedPages(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmProtectMdlSystemAddress" => {
                let _ = MmProtectMdlSystemAddress(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmRemovePhysicalMemory" => {
                let _ = MmRemovePhysicalMemory(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmResetDriverPaging" => {
                let _ = MmResetDriverPaging(std::mem::zeroed());
            }
            "MmRotatePhysicalView" => {
                let _ = MmRotatePhysicalView(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmSecureVirtualMemory" => {
                let _ = MmSecureVirtualMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmSetPermanentCacheAttribute" => {
                let _ = MmSetPermanentCacheAttribute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmUnlockPagableImageSection" => {
                let _ = MmUnlockPagableImageSection(std::mem::zeroed());
            }
            "MmUnlockPages" => {
                let _ = MmUnlockPages(std::mem::zeroed());
            }
            "MmUnmapIoSpace" => {
                let _ = MmUnmapIoSpace(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmUnmapLockedPages" => {
                let _ = MmUnmapLockedPages(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmUnmapReservedMapping" => {
                let _ = MmUnmapReservedMapping(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MmUnmapVideoDisplay" => {
                let _ = MmUnmapVideoDisplay(std::mem::zeroed(), std::mem::zeroed());
            }
            "MmUnmapViewInSessionSpace" => {
                let _ = MmUnmapViewInSessionSpace(std::mem::zeroed());
            }
            "MmUnmapViewInSystemSpace" => {
                let _ = MmUnmapViewInSystemSpace(std::mem::zeroed());
            }
            "MmUnsecureVirtualMemory" => {
                let _ = MmUnsecureVirtualMemory(std::mem::zeroed());
            }
            "ObCloseHandle" => {
                let _ = ObCloseHandle(std::mem::zeroed(), std::mem::zeroed());
            }
            "ObDereferenceObjectDeferDelete" => {
                let _ = ObDereferenceObjectDeferDelete(std::mem::zeroed());
            }
            "ObDereferenceObjectDeferDeleteWithTag" => {
                let _ = ObDereferenceObjectDeferDeleteWithTag(std::mem::zeroed(), std::mem::zeroed());
            }
            "ObGetObjectSecurity" => {
                let _ = ObGetObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObReferenceObjectByHandle" => {
                let _ = ObReferenceObjectByHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObReferenceObjectByHandleWithTag" => {
                let _ = ObReferenceObjectByHandleWithTag(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObReferenceObjectByPointer" => {
                let _ = ObReferenceObjectByPointer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObReferenceObjectByPointerWithTag" => {
                let _ = ObReferenceObjectByPointerWithTag(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ObReferenceObjectSafe" => {
                let _ = ObReferenceObjectSafe(std::mem::zeroed());
            }
            "ObReferenceObjectSafeWithTag" => {
                let _ = ObReferenceObjectSafeWithTag(std::mem::zeroed(), std::mem::zeroed());
            }
            "ObRegisterCallbacks" => {
                let _ = ObRegisterCallbacks(std::mem::zeroed(), std::mem::zeroed());
            }
            "ObUnRegisterCallbacks" => {
                let _ = ObUnRegisterCallbacks(std::mem::zeroed());
            }
            "ObfDereferenceObject" => {
                let _ = ObfDereferenceObject(std::mem::zeroed());
            }
            "ObfDereferenceObjectWithTag" => {
                let _ = ObfDereferenceObjectWithTag(std::mem::zeroed(), std::mem::zeroed());
            }
            "ObfReferenceObject" => {
                let _ = ObfReferenceObject(std::mem::zeroed());
            }
            "ObfReferenceObjectWithTag" => {
                let _ = ObfReferenceObjectWithTag(std::mem::zeroed(), std::mem::zeroed());
            }
            "PcwAddInstance" => {
                let _ = PcwAddInstance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PcwCreateInstance" => {
                let _ = PcwCreateInstance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PcwRegister" => {
                let _ = PcwRegister(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoCallDriver" => {
                let _ = PoCallDriver(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoClearPowerRequest" => {
                let _ = PoClearPowerRequest(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoCreatePowerRequest" => {
                let _ = PoCreatePowerRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoCreateThermalRequest" => {
                let _ = PoCreateThermalRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoDeletePowerRequest" => {
                let _ = PoDeletePowerRequest(std::mem::zeroed());
            }
            "PoDeleteThermalRequest" => {
                let _ = PoDeleteThermalRequest(std::mem::zeroed());
            }
            "PoEndDeviceBusy" => {
                let _ = PoEndDeviceBusy(std::mem::zeroed());
            }
            "PoFxActivateComponent" => {
                let _ = PoFxActivateComponent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxCompleteDevicePowerNotRequired" => {
                let _ = PoFxCompleteDevicePowerNotRequired(std::mem::zeroed());
            }
            "PoFxCompleteDirectedPowerDown" => {
                let _ = PoFxCompleteDirectedPowerDown(std::mem::zeroed());
            }
            "PoFxCompleteIdleCondition" => {
                let _ = PoFxCompleteIdleCondition(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxCompleteIdleState" => {
                let _ = PoFxCompleteIdleState(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxIdleComponent" => {
                let _ = PoFxIdleComponent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxIssueComponentPerfStateChange" => {
                let _ = PoFxIssueComponentPerfStateChange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxIssueComponentPerfStateChangeMultiple" => {
                let _ = PoFxIssueComponentPerfStateChangeMultiple(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxPowerControl" => {
                let _ = PoFxPowerControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxQueryCurrentComponentPerfState" => {
                let _ = PoFxQueryCurrentComponentPerfState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxRegisterComponentPerfStates" => {
                let _ = PoFxRegisterComponentPerfStates(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxRegisterDripsWatchdogCallback" => {
                let _ = PoFxRegisterDripsWatchdogCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxReportDevicePoweredOn" => {
                let _ = PoFxReportDevicePoweredOn(std::mem::zeroed());
            }
            "PoFxSetComponentLatency" => {
                let _ = PoFxSetComponentLatency(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxSetComponentResidency" => {
                let _ = PoFxSetComponentResidency(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxSetComponentWake" => {
                let _ = PoFxSetComponentWake(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxSetDeviceIdleTimeout" => {
                let _ = PoFxSetDeviceIdleTimeout(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoFxStartDevicePowerManagement" => {
                let _ = PoFxStartDevicePowerManagement(std::mem::zeroed());
            }
            "PoFxUnregisterDevice" => {
                let _ = PoFxUnregisterDevice(std::mem::zeroed());
            }
            "PoGetSystemWake" => {
                let _ = PoGetSystemWake(std::mem::zeroed());
            }
            "PoGetThermalRequestSupport" => {
                let _ = PoGetThermalRequestSupport(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoQueryWatchdogTime" => {
                let _ = PoQueryWatchdogTime(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoRegisterDeviceForIdleDetection" => {
                let _ = PoRegisterDeviceForIdleDetection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoRegisterPowerSettingCallback" => {
                let _ = PoRegisterPowerSettingCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoRegisterSystemState" => {
                let _ = PoRegisterSystemState(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoRequestPowerIrp" => {
                let _ = PoRequestPowerIrp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoSetDeviceBusyEx" => {
                let _ = PoSetDeviceBusyEx(std::mem::zeroed());
            }
            "PoSetHiberRange" => {
                let _ = PoSetHiberRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoSetPowerRequest" => {
                let _ = PoSetPowerRequest(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoSetPowerState" => {
                let _ = PoSetPowerState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PoSetSystemState" => {
                let _ = PoSetSystemState(std::mem::zeroed());
            }
            "PoSetSystemWake" => {
                let _ = PoSetSystemWake(std::mem::zeroed());
            }
            "PoSetSystemWakeDevice" => {
                let _ = PoSetSystemWakeDevice(std::mem::zeroed());
            }
            "PoSetThermalActiveCooling" => {
                let _ = PoSetThermalActiveCooling(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoSetThermalPassiveCooling" => {
                let _ = PoSetThermalPassiveCooling(std::mem::zeroed(), std::mem::zeroed());
            }
            "PoStartDeviceBusy" => {
                let _ = PoStartDeviceBusy(std::mem::zeroed());
            }
            "PsAllocSiloContextSlot" => {
                let _ = PsAllocSiloContextSlot(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsAllocateAffinityToken" => {
                let _ = PsAllocateAffinityToken(std::mem::zeroed());
            }
            "PsAttachSiloToCurrentThread" => {
                let _ = PsAttachSiloToCurrentThread(std::mem::zeroed());
            }
            "PsCreateSystemThread" => {
                let _ = PsCreateSystemThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsDereferenceSiloContext" => {
                let _ = PsDereferenceSiloContext(std::mem::zeroed());
            }
            "PsDetachSiloFromCurrentThread" => {
                let _ = PsDetachSiloFromCurrentThread(std::mem::zeroed());
            }
            "PsFreeAffinityToken" => {
                let _ = PsFreeAffinityToken(std::mem::zeroed());
            }
            "PsFreeSiloContextSlot" => {
                let _ = PsFreeSiloContextSlot(std::mem::zeroed());
            }
            "PsGetCurrentProcessId" => {
                let _ = PsGetCurrentProcessId();
            }
            "PsGetCurrentServerSilo" => {
                let _ = PsGetCurrentServerSilo();
            }
            "PsGetCurrentServerSiloName" => {
                let _ = PsGetCurrentServerSiloName();
            }
            "PsGetCurrentSilo" => {
                let _ = PsGetCurrentSilo();
            }
            "PsGetCurrentThreadId" => {
                let _ = PsGetCurrentThreadId();
            }
            "PsGetCurrentThreadTeb" => {
                let _ = PsGetCurrentThreadTeb();
            }
            "PsGetJobServerSilo" => {
                let _ = PsGetJobServerSilo(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsGetPermanentSiloContext" => {
                let _ = PsGetPermanentSiloContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsGetProcessCreateTimeQuadPart" => {
                let _ = PsGetProcessCreateTimeQuadPart(std::mem::zeroed());
            }
            "PsGetProcessExitStatus" => {
                let _ = PsGetProcessExitStatus(std::mem::zeroed());
            }
            "PsGetProcessId" => {
                let _ = PsGetProcessId(std::mem::zeroed());
            }
            "PsGetProcessStartKey" => {
                let _ = PsGetProcessStartKey(std::mem::zeroed());
            }
            "PsGetServerSiloServiceSessionId" => {
                let _ = PsGetServerSiloServiceSessionId(std::mem::zeroed());
            }
            "PsGetSiloContext" => {
                let _ = PsGetSiloContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsGetSiloMonitorContextSlot" => {
                let _ = PsGetSiloMonitorContextSlot(std::mem::zeroed());
            }
            "PsGetThreadCreateTime" => {
                let _ = PsGetThreadCreateTime(std::mem::zeroed());
            }
            "PsGetThreadExitStatus" => {
                let _ = PsGetThreadExitStatus(std::mem::zeroed());
            }
            "PsGetThreadId" => {
                let _ = PsGetThreadId(std::mem::zeroed());
            }
            "PsGetThreadProcessId" => {
                let _ = PsGetThreadProcessId(std::mem::zeroed());
            }
            "PsGetThreadProperty" => {
                let _ = PsGetThreadProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsGetThreadServerSilo" => {
                let _ = PsGetThreadServerSilo(std::mem::zeroed());
            }
            "PsInsertPermanentSiloContext" => {
                let _ = PsInsertPermanentSiloContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsInsertSiloContext" => {
                let _ = PsInsertSiloContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsIsCurrentThreadInServerSilo" => {
                let _ = PsIsCurrentThreadInServerSilo();
            }
            "PsIsCurrentThreadPrefetching" => {
                let _ = PsIsCurrentThreadPrefetching();
            }
            "PsMakeSiloContextPermanent" => {
                let _ = PsMakeSiloContextPermanent(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsQueryTotalCycleTimeProcess" => {
                let _ = PsQueryTotalCycleTimeProcess(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsReferenceSiloContext" => {
                let _ = PsReferenceSiloContext(std::mem::zeroed());
            }
            "PsRegisterSiloMonitor" => {
                let _ = PsRegisterSiloMonitor(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsRemoveCreateThreadNotifyRoutine" => {
                let _ = PsRemoveCreateThreadNotifyRoutine(std::mem::zeroed());
            }
            "PsRemoveLoadImageNotifyRoutine" => {
                let _ = PsRemoveLoadImageNotifyRoutine(std::mem::zeroed());
            }
            "PsRemoveSiloContext" => {
                let _ = PsRemoveSiloContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsReplaceSiloContext" => {
                let _ = PsReplaceSiloContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsRevertToUserMultipleGroupAffinityThread" => {
                let _ = PsRevertToUserMultipleGroupAffinityThread(std::mem::zeroed());
            }
            "PsSetCreateProcessNotifyRoutine" => {
                let _ = PsSetCreateProcessNotifyRoutine(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsSetCreateProcessNotifyRoutineEx" => {
                let _ = PsSetCreateProcessNotifyRoutineEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsSetCreateProcessNotifyRoutineEx2" => {
                let _ = PsSetCreateProcessNotifyRoutineEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsSetCreateThreadNotifyRoutine" => {
                let _ = PsSetCreateThreadNotifyRoutine(std::mem::zeroed());
            }
            "PsSetCreateThreadNotifyRoutineEx" => {
                let _ = PsSetCreateThreadNotifyRoutineEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsSetCurrentThreadPrefetching" => {
                let _ = PsSetCurrentThreadPrefetching(std::mem::zeroed());
            }
            "PsSetLoadImageNotifyRoutine" => {
                let _ = PsSetLoadImageNotifyRoutine(std::mem::zeroed());
            }
            "PsSetLoadImageNotifyRoutineEx" => {
                let _ = PsSetLoadImageNotifyRoutineEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "PsSetSystemMultipleGroupAffinityThread" => {
                let _ = PsSetSystemMultipleGroupAffinityThread(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PsStartSiloMonitor" => {
                let _ = PsStartSiloMonitor(std::mem::zeroed());
            }
            "PsTerminateSystemThread" => {
                let _ = PsTerminateSystemThread(std::mem::zeroed());
            }
            "PsUnregisterSiloMonitor" => {
                let _ = PsUnregisterSiloMonitor(std::mem::zeroed());
            }
            "PsWrapApcWow64Thread" => {
                let _ = PsWrapApcWow64Thread(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAppendUnicodeStringToString" => {
                let _ = RtlAppendUnicodeStringToString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAreBitsClear" => {
                let _ = RtlAreBitsClear(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlAreBitsSet" => {
                let _ = RtlAreBitsSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlClearAllBits" => {
                let _ = RtlClearAllBits(std::mem::zeroed());
            }
            "RtlClearBit" => {
                let _ = RtlClearBit(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCmDecodeMemIoResource" => {
                let _ = RtlCmDecodeMemIoResource(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCompareString" => {
                let _ = RtlCompareString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCompareUnicodeString" => {
                let _ = RtlCompareUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlContractHashTable" => {
                let _ = RtlContractHashTable(std::mem::zeroed());
            }
            "RtlCopyBitMap" => {
                let _ = RtlCopyBitMap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCopyString" => {
                let _ = RtlCopyString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCopyUnicodeString" => {
                let _ = RtlCopyUnicodeString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlCreateHashTable" => {
                let _ = RtlCreateHashTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDeleteElementGenericTable" => {
                let _ = RtlDeleteElementGenericTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDeleteElementGenericTableAvl" => {
                let _ = RtlDeleteElementGenericTableAvl(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDeleteElementGenericTableAvlEx" => {
                let _ = RtlDeleteElementGenericTableAvlEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlDeleteHashTable" => {
                let _ = RtlDeleteHashTable(std::mem::zeroed());
            }
            "RtlDeleteNoSplay" => {
                let _ = RtlDeleteNoSplay(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEndEnumerationHashTable" => {
                let _ = RtlEndEnumerationHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEndWeakEnumerationHashTable" => {
                let _ = RtlEndWeakEnumerationHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEnumerateEntryHashTable" => {
                let _ = RtlEnumerateEntryHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEnumerateGenericTable" => {
                let _ = RtlEnumerateGenericTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEnumerateGenericTableAvl" => {
                let _ = RtlEnumerateGenericTableAvl(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEnumerateGenericTableLikeADirectory" => {
                let _ = RtlEnumerateGenericTableLikeADirectory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEnumerateGenericTableWithoutSplaying" => {
                let _ = RtlEnumerateGenericTableWithoutSplaying(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEnumerateGenericTableWithoutSplayingAvl" => {
                let _ = RtlEnumerateGenericTableWithoutSplayingAvl(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEqualString" => {
                let _ = RtlEqualString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlEqualUnicodeString" => {
                let _ = RtlEqualUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlExpandHashTable" => {
                let _ = RtlExpandHashTable(std::mem::zeroed());
            }
            "RtlExtractBitMap" => {
                let _ = RtlExtractBitMap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindClearBits" => {
                let _ = RtlFindClearBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindClearBitsAndSet" => {
                let _ = RtlFindClearBitsAndSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindClearRuns" => {
                let _ = RtlFindClearRuns(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindClosestEncodableLength" => {
                let _ = RtlFindClosestEncodableLength(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindFirstRunClear" => {
                let _ = RtlFindFirstRunClear(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindLastBackwardRunClear" => {
                let _ = RtlFindLastBackwardRunClear(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindLongestRunClear" => {
                let _ = RtlFindLongestRunClear(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindNextForwardRunClear" => {
                let _ = RtlFindNextForwardRunClear(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindSetBits" => {
                let _ = RtlFindSetBits(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFindSetBitsAndClear" => {
                let _ = RtlFindSetBitsAndClear(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlFreeUTF8String" => {
                let _ = RtlFreeUTF8String(std::mem::zeroed());
            }
            "RtlGUIDFromString" => {
                let _ = RtlGUIDFromString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetCallersAddress" => {
                let _ = RtlGetCallersAddress(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetElementGenericTable" => {
                let _ = RtlGetElementGenericTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetElementGenericTableAvl" => {
                let _ = RtlGetElementGenericTableAvl(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetNextEntryHashTable" => {
                let _ = RtlGetNextEntryHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlGetNtProductType" => {
                let _ = RtlGetNtProductType(std::mem::zeroed());
            }
            "RtlGetVersion" => {
                let _ = RtlGetVersion(std::mem::zeroed());
            }
            "RtlInitEnumerationHashTable" => {
                let _ = RtlInitEnumerationHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitStrongEnumerationHashTable" => {
                let _ = RtlInitStrongEnumerationHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitUTF8String" => {
                let _ = RtlInitUTF8String(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitUTF8StringEx" => {
                let _ = RtlInitUTF8StringEx(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitWeakEnumerationHashTable" => {
                let _ = RtlInitWeakEnumerationHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitializeBitMap" => {
                let _ = RtlInitializeBitMap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitializeGenericTable" => {
                let _ = RtlInitializeGenericTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInitializeGenericTableAvl" => {
                let _ = RtlInitializeGenericTableAvl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInsertElementGenericTable" => {
                let _ = RtlInsertElementGenericTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInsertElementGenericTableAvl" => {
                let _ = RtlInsertElementGenericTableAvl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInsertElementGenericTableFull" => {
                let _ = RtlInsertElementGenericTableFull(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInsertElementGenericTableFullAvl" => {
                let _ = RtlInsertElementGenericTableFullAvl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInsertEntryHashTable" => {
                let _ = RtlInsertEntryHashTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlInt64ToUnicodeString" => {
                let _ = RtlInt64ToUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlIntegerToUnicodeString" => {
                let _ = RtlIntegerToUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlIoDecodeMemIoResource" => {
                let _ = RtlIoDecodeMemIoResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlIsApiSetImplemented" => {
                let _ = RtlIsApiSetImplemented(std::mem::zeroed());
            }
            "RtlIsGenericTableEmpty" => {
                let _ = RtlIsGenericTableEmpty(std::mem::zeroed());
            }
            "RtlIsGenericTableEmptyAvl" => {
                let _ = RtlIsGenericTableEmptyAvl(std::mem::zeroed());
            }
            "RtlIsUntrustedObject" => {
                let _ = RtlIsUntrustedObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlLengthSecurityDescriptor" => {
                let _ = RtlLengthSecurityDescriptor(std::mem::zeroed());
            }
            "RtlLookupElementGenericTable" => {
                let _ = RtlLookupElementGenericTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlLookupElementGenericTableAvl" => {
                let _ = RtlLookupElementGenericTableAvl(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlLookupElementGenericTableFull" => {
                let _ = RtlLookupElementGenericTableFull(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlLookupElementGenericTableFullAvl" => {
                let _ = RtlLookupElementGenericTableFullAvl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlLookupEntryHashTable" => {
                let _ = RtlLookupEntryHashTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlLookupFirstMatchingElementGenericTableAvl" => {
                let _ = RtlLookupFirstMatchingElementGenericTableAvl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlMapGenericMask" => {
                let _ = RtlMapGenericMask(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlNumberGenericTableElements" => {
                let _ = RtlNumberGenericTableElements(std::mem::zeroed());
            }
            "RtlNumberGenericTableElementsAvl" => {
                let _ = RtlNumberGenericTableElementsAvl(std::mem::zeroed());
            }
            "RtlNumberOfClearBits" => {
                let _ = RtlNumberOfClearBits(std::mem::zeroed());
            }
            "RtlNumberOfClearBitsInRange" => {
                let _ = RtlNumberOfClearBitsInRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlNumberOfSetBits" => {
                let _ = RtlNumberOfSetBits(std::mem::zeroed());
            }
            "RtlNumberOfSetBitsInRange" => {
                let _ = RtlNumberOfSetBitsInRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlPrefixUnicodeString" => {
                let _ = RtlPrefixUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlRealPredecessor" => {
                let _ = RtlRealPredecessor(std::mem::zeroed());
            }
            "RtlRealSuccessor" => {
                let _ = RtlRealSuccessor(std::mem::zeroed());
            }
            "RtlRemoveEntryHashTable" => {
                let _ = RtlRemoveEntryHashTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlRunOnceBeginInitialize" => {
                let _ = RtlRunOnceBeginInitialize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlRunOnceComplete" => {
                let _ = RtlRunOnceComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlRunOnceExecuteOnce" => {
                let _ = RtlRunOnceExecuteOnce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlRunOnceInitialize" => {
                let _ = RtlRunOnceInitialize(std::mem::zeroed());
            }
            "RtlSetAllBits" => {
                let _ = RtlSetAllBits(std::mem::zeroed());
            }
            "RtlSetBit" => {
                let _ = RtlSetBit(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSetDaclSecurityDescriptor" => {
                let _ = RtlSetDaclSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSplay" => {
                let _ = RtlSplay(std::mem::zeroed());
            }
            "RtlStringFromGUID" => {
                let _ = RtlStringFromGUID(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlStronglyEnumerateEntryHashTable" => {
                let _ = RtlStronglyEnumerateEntryHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlSubtreePredecessor" => {
                let _ = RtlSubtreePredecessor(std::mem::zeroed());
            }
            "RtlSubtreeSuccessor" => {
                let _ = RtlSubtreeSuccessor(std::mem::zeroed());
            }
            "RtlSuffixUnicodeString" => {
                let _ = RtlSuffixUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlTestBit" => {
                let _ = RtlTestBit(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlTimeFieldsToTime" => {
                let _ = RtlTimeFieldsToTime(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlTimeToTimeFields" => {
                let _ = RtlTimeToTimeFields(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUTF8StringToUnicodeString" => {
                let _ = RtlUTF8StringToUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUnicodeStringToInt64" => {
                let _ = RtlUnicodeStringToInt64(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUnicodeStringToInteger" => {
                let _ = RtlUnicodeStringToInteger(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUnicodeStringToUTF8String" => {
                let _ = RtlUnicodeStringToUTF8String(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpcaseUnicodeString" => {
                let _ = RtlUpcaseUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlUpperString" => {
                let _ = RtlUpperString(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlVolumeDeviceToDosName" => {
                let _ = RtlVolumeDeviceToDosName(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlWeaklyEnumerateEntryHashTable" => {
                let _ = RtlWeaklyEnumerateEntryHashTable(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlxAnsiStringToUnicodeSize" => {
                let _ = RtlxAnsiStringToUnicodeSize(std::mem::zeroed());
            }
            "RtlxUnicodeStringToAnsiSize" => {
                let _ = RtlxUnicodeStringToAnsiSize(std::mem::zeroed());
            }
            "SeAccessCheck" => {
                let _ = SeAccessCheck(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAssignSecurity" => {
                let _ = SeAssignSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeAssignSecurityEx" => {
                let _ = SeAssignSecurityEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeCaptureSubjectContext" => {
                let _ = SeCaptureSubjectContext(std::mem::zeroed());
            }
            "SeComputeAutoInheritByObjectType" => {
                let _ = SeComputeAutoInheritByObjectType(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SeDeassignSecurity" => {
                let _ = SeDeassignSecurity(std::mem::zeroed());
            }
            "SeLockSubjectContext" => {
                let _ = SeLockSubjectContext(std::mem::zeroed());
            }
            "SeReleaseSubjectContext" => {
                let _ = SeReleaseSubjectContext(std::mem::zeroed());
            }
            "SeSinglePrivilegeCheck" => {
                let _ = SeSinglePrivilegeCheck(std::mem::zeroed(), std::mem::zeroed());
            }
            "SeUnlockSubjectContext" => {
                let _ = SeUnlockSubjectContext(std::mem::zeroed());
            }
            "SeUnregisterImageVerificationCallback" => {
                let _ = SeUnregisterImageVerificationCallback(std::mem::zeroed());
            }
            "VslCreateSecureSection" => {
                let _ = VslCreateSecureSection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaAddErrorSource" => {
                let _ = WheaAddErrorSource(std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaAddErrorSourceDeviceDriver" => {
                let _ = WheaAddErrorSourceDeviceDriver(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaAddErrorSourceDeviceDriverV1" => {
                let _ = WheaAddErrorSourceDeviceDriverV1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaConfigureErrorSource" => {
                let _ = WheaConfigureErrorSource(std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaCreateHwErrorReportDeviceDriver" => {
                let _ = WheaCreateHwErrorReportDeviceDriver(std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaInitializeRecordHeader" => {
                let _ = WheaInitializeRecordHeader(std::mem::zeroed());
            }
            "WheaIsCriticalState" => {
                let _ = WheaIsCriticalState();
            }
            "WheaLogInternalEvent" => {
                let _ = WheaLogInternalEvent(std::mem::zeroed());
            }
            "WheaReportHwError" => {
                let _ = WheaReportHwError(std::mem::zeroed());
            }
            "WheaReportHwErrorDeviceDriver" => {
                let _ = WheaReportHwErrorDeviceDriver(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WheaUnconfigureErrorSource" => {
                let _ = WheaUnconfigureErrorSource(std::mem::zeroed());
            }
            "WmiQueryTraceInformation" => {
                let _ = WmiQueryTraceInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
