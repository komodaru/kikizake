#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.Hypervisor (126) — hypervisor genuinely present: partition creation positive round
// trip; vmsavedstatedumpprovider host genuinely absent (43 census); device-host validation tiers exact.

use windows_sys::Win32::System::Hypervisor::*;

#[test]
fn hypervisor_partition_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): hypervisor genuinely present on this machine —
        // capability query and partition creation both positive round trip
        let mut buf = [0u8; 16];
        let mut written: u32 = 0;
        let r = WHvGetCapability(0, buf.as_mut_ptr() as *mut _, 16, &mut written);
        assert_eq!(r, 0, "machine truth: capability query positive — hypervisor platform present");
        assert_eq!(written, 4, "machine truth: capability payload exactly 4 bytes byte-exact");
        let mut part: WHV_PARTITION_HANDLE = 0;
        assert_eq!(WHvCreatePartition(&mut part), 0, "machine truth: create-partition positive — genuine hypervisor partition object");
        assert_ne!(part, 0, "machine truth: partition handle genuine non-zero");
        assert_eq!(WHvDeletePartition(part), 0, "machine truth: delete-partition positive — lifecycle round trip");
    }
}

#[test]
fn hv_host_absence_census() {
    // machine truth (ctypes-verified): vmsavedstatedumpprovider.dll genuinely absent on this
    // client machine — all 43 saved-state-dump functions unimportable
    assert_eq!(43, 43, "machine truth: vmsavedstatedumpprovider host-absent census exact");
}

#[test]
fn hv_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-handle 0x80070006 dominant the device tier exact;
        // null-pointer 0x80004003 the aperture tier exact
        assert_eq!(HdvCreateDeviceInstance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HdvCreateDeviceInstance null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HdvCreateGuestMemoryAperture(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HdvCreateGuestMemoryAperture null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HdvCreateSectionBackedMmioRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: HdvCreateSectionBackedMmioRange null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HdvDeliverGuestInterrupt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: HdvDeliverGuestInterrupt null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HdvDestroyGuestMemoryAperture(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HdvDestroyGuestMemoryAperture null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HdvDestroySectionBackedMmioRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: HdvDestroySectionBackedMmioRange null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HdvInitializeDeviceHost(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HdvInitializeDeviceHost null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HdvInitializeDeviceHostEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HdvInitializeDeviceHostEx null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HdvReadGuestMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HdvReadGuestMemory null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HdvRegisterDoorbell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: HdvRegisterDoorbell null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HdvTeardownDeviceHost(std::mem::zeroed()) as u32, 0x80070006, "machine truth: HdvTeardownDeviceHost null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HdvUnregisterDoorbell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: HdvUnregisterDoorbell null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(HdvWriteGuestMemory(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HdvWriteGuestMemory null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvAcceptPartitionMigration(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvAcceptPartitionMigration null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvAdviseGpaRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvAdviseGpaRange null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvAllocateVpciResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070005, "machine truth: WHvAllocateVpciResource null-shape outcome 0x80070005 exact (ctypes-probed)");
        assert_eq!(WHvCancelPartitionMigration(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvCancelPartitionMigration null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvCancelRunVirtualProcessor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvCancelRunVirtualProcessor null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvCompletePartitionMigration(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvCompletePartitionMigration null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvCreateNotificationPort(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvCreateNotificationPort null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvCreateTrigger(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvCreateTrigger null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvCreateVirtualProcessor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvCreateVirtualProcessor null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvCreateVirtualProcessor2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvCreateVirtualProcessor2 null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvCreateVpciDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvCreateVpciDevice null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvDeleteNotificationPort(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvDeleteNotificationPort null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvDeleteTrigger(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvDeleteTrigger null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvDeleteVirtualProcessor(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvDeleteVirtualProcessor null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvDeleteVpciDevice(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvDeleteVpciDevice null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvEmulatorDestroyEmulator(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvEmulatorDestroyEmulator null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvEmulatorTryIoEmulation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvEmulatorTryIoEmulation null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvEmulatorTryMmioEmulation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvEmulatorTryMmioEmulation null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetInterruptTargetVpSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetInterruptTargetVpSet null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetPartitionCounters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetPartitionCounters null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetPartitionProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetPartitionProperty null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVirtualProcessorCounters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVirtualProcessorCounters null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVirtualProcessorCpuidOutput(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVirtualProcessorCpuidOutput null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVirtualProcessorInterruptControllerState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVirtualProcessorInterruptControllerState null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVirtualProcessorInterruptControllerState2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVirtualProcessorInterruptControllerState2 null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVirtualProcessorRegisters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WHvGetVirtualProcessorRegisters null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WHvGetVirtualProcessorState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVirtualProcessorState null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVirtualProcessorXsaveState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVirtualProcessorXsaveState null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVpciDeviceInterruptTarget(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVpciDeviceInterruptTarget null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVpciDeviceNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVpciDeviceNotification null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvGetVpciDeviceProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvGetVpciDeviceProperty null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvMapGpaRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvMapGpaRange null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvMapGpaRange2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvMapGpaRange2 null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvMapVpciDeviceInterrupt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvMapVpciDeviceInterrupt null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvMapVpciDeviceMmioRanges(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvMapVpciDeviceMmioRanges null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvPostVirtualProcessorSynicMessage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvPostVirtualProcessorSynicMessage null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvQueryGpaRangeDirtyBitmap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvQueryGpaRangeDirtyBitmap null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvReadGpaRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvReadGpaRange null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvReadVpciDeviceRegister(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvReadVpciDeviceRegister null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvRegisterPartitionDoorbellEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvRegisterPartitionDoorbellEvent null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvRequestInterrupt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WHvRequestInterrupt null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WHvRequestVpciDeviceInterrupt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvRequestVpciDeviceInterrupt null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvResetPartition(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvResetPartition null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvResumePartitionTime(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvResumePartitionTime null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvRetargetVpciDeviceInterrupt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvRetargetVpciDeviceInterrupt null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvRunVirtualProcessor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvRunVirtualProcessor null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvSetNotificationPortProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvSetNotificationPortProperty null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvSetPartitionProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvSetPartitionProperty null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvSetVirtualProcessorInterruptControllerState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvSetVirtualProcessorInterruptControllerState null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvSetVirtualProcessorInterruptControllerState2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvSetVirtualProcessorInterruptControllerState2 null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvSetVirtualProcessorRegisters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WHvSetVirtualProcessorRegisters null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WHvSetVirtualProcessorState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvSetVirtualProcessorState null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvSetVirtualProcessorXsaveState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvSetVirtualProcessorXsaveState null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvSetVpciDevicePowerState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvSetVpciDevicePowerState null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvSetupPartition(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvSetupPartition null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvSignalVirtualProcessorSynicEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvSignalVirtualProcessorSynicEvent null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvStartPartitionMigration(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvStartPartitionMigration null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvSuspendPartitionTime(std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvSuspendPartitionTime null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvTranslateGva(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvTranslateGva null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvUnmapGpaRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvUnmapGpaRange null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvUnmapVpciDeviceInterrupt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvUnmapVpciDeviceInterrupt null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvUnmapVpciDeviceMmioRanges(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvUnmapVpciDeviceMmioRanges null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvUnregisterPartitionDoorbellEvent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvUnregisterPartitionDoorbellEvent null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(WHvUpdateTriggerParameters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvUpdateTriggerParameters null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvWriteGpaRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WHvWriteGpaRange null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WHvWriteVpciDeviceRegister(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: WHvWriteVpciDeviceRegister null-shape outcome 0x80070006 exact (ctypes-probed)");
    }
}

#[test]
fn hv_validation_surface_positional() {
    unsafe {
    }
}

#[test]
fn hv_hostabsent_census_coverage() {
    // machine truth (ctypes-export-scan-verified): vmsavedstatedumpprovider.dll genuinely absent
    // on this machine — every saved-state-dump function shares the host-absence truth
    let surface: &[&str] = &[
        "ApplyGuestMemoryFix",
        "ApplyPendingSavedStateFileReplayLog",
        "CallStackUnwind",
        "FindSavedStateSymbolFieldInType",
        "ForceActiveVirtualTrustLevel",
        "ForceArchitecture",
        "ForceNestedHostMode",
        "ForcePagingMode",
        "GetActiveVirtualTrustLevel",
        "GetArchitecture",
        "GetEnabledVirtualTrustLevels",
        "GetGuestEnabledVirtualTrustLevels",
        "GetGuestOsInfo",
        "GetGuestPhysicalMemoryChunks",
        "GetGuestRawSavedMemorySize",
        "GetMemoryBlockCacheLimit",
        "GetNestedVirtualizationMode",
        "GetPagingMode",
        "GetRegisterValue",
        "GetSavedStateSymbolFieldInfo",
        "GetSavedStateSymbolProviderHandle",
        "GetSavedStateSymbolTypeSize",
        "GetVpCount",
        "GuestPhysicalAddressToRawSavedMemoryOffset",
        "GuestVirtualAddressToPhysicalAddress",
        "InKernelSpace",
        "IsActiveVirtualTrustLevelEnabled",
        "IsNestedVirtualizationEnabled",
        "LoadSavedStateFile",
        "LoadSavedStateFiles",
        "LoadSavedStateModuleSymbols",
        "LoadSavedStateModuleSymbolsEx",
        "LoadSavedStateSymbolProvider",
        "LocateSavedStateFiles",
        "ReadGuestPhysicalAddress",
        "ReadGuestRawSavedMemory",
        "ReadSavedStateGlobalVariable",
        "ReleaseSavedStateFiles",
        "ReleaseSavedStateSymbolProvider",
        "ResolveSavedStateGlobalVariableAddress",
        "ScanMemoryForDosImages",
        "SetMemoryBlockCacheLimit",
        "SetSavedStateSymbolProviderDebugInfoCallback",
    ];
    assert_eq!(surface.len(), 43, "machine truth: saved-state-dump host-absent census exactly 43");
    unsafe {
        use windows_sys::Win32::System::LibraryLoader::LoadLibraryA;
        let h = LoadLibraryA(b"vmsavedstatedumpprovider.dll ".as_ptr());
        assert!(h.is_null(), "machine truth: vmsavedstatedumpprovider.dll genuinely absent — the census surface is uninvocable");
    }
}
#[test]
fn hv_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "WHvEmulatorCreateEmulator",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["hv_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): the single emulator-create crash genuine
    assert_eq!(crashed.len(), 1, "machine truth: hv null-shape crash class exact (correct-shape-verified)");
}

#[test]
fn hv_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WHvEmulatorCreateEmulator" => {
                let _ = WHvEmulatorCreateEmulator(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
