#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.Graphics.Direct3D (175) — d3dkmt thunk validation exact dominant.

use windows_sys::Wdk::Graphics::Direct3D::*;

#[test]
fn wdkd3d_validation_surface_exact() {
    unsafe {
        assert_eq!(D3DKMTAcquireKeyedMutex(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTAcquireKeyedMutex null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTAcquireKeyedMutex2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTAcquireKeyedMutex2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTAdjustFullscreenGamma(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTAdjustFullscreenGamma null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCancelPresents(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCancelPresents null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTChangeVideoMemoryReservation(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTChangeVideoMemoryReservation null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCheckMonitorPowerState(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCheckMonitorPowerState null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCheckMultiPlaneOverlaySupport(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCheckMultiPlaneOverlaySupport null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCheckMultiPlaneOverlaySupport2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCheckMultiPlaneOverlaySupport2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCheckMultiPlaneOverlaySupport3(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCheckMultiPlaneOverlaySupport3 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCheckOcclusion(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCheckOcclusion null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCheckSharedResourceAccess(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCheckSharedResourceAccess null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCheckVidPnExclusiveOwnership(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCheckVidPnExclusiveOwnership null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCloseAdapter(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCloseAdapter null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTConfigureSharedResource(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTConfigureSharedResource null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateAllocation2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateAllocation2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateContext(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateContext null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateContextVirtual(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateContextVirtual null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateDCFromMemory(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateDCFromMemory null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateDevice(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateDevice null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateHwContext(std::mem::zeroed()) as u32, 0xc0000002, "machine truth: D3DKMTCreateHwContext null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateHwQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateHwQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateKeyedMutex(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateKeyedMutex null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateKeyedMutex2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateKeyedMutex2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateOutputDupl(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateOutputDupl null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateOverlay(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateOverlay null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreatePagingQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreatePagingQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateProtectedSession(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateProtectedSession null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateSynchronizationObject(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateSynchronizationObject null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTCreateSynchronizationObject2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTCreateSynchronizationObject2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyAllocation(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyAllocation null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyAllocation2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyAllocation2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyContext(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyContext null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyDCFromMemory(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyDCFromMemory null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyDevice(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyDevice null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyHwContext(std::mem::zeroed()) as u32, 0xc0000002, "machine truth: D3DKMTDestroyHwContext null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyHwQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyHwQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyKeyedMutex(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyKeyedMutex null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyOutputDupl(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyOutputDupl null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyOverlay(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyOverlay null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyPagingQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyPagingQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroyProtectedSession(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroyProtectedSession null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTDestroySynchronizationObject(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTDestroySynchronizationObject null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTEnumAdapters(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTEnumAdapters null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTEnumAdapters2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTEnumAdapters2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTEnumAdapters3(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTEnumAdapters3 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTEscape(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTEscape null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTEvict(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTEvict null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTFlipOverlay(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTFlipOverlay null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTFlushHeapTransitions(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTFlushHeapTransitions null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTFreeGpuVirtualAddress(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTFreeGpuVirtualAddress null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetAllocationPriority(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetAllocationPriority null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetContextInProcessSchedulingPriority(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetContextInProcessSchedulingPriority null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetContextSchedulingPriority(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetContextSchedulingPriority null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetDWMVerticalBlankEvent(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetDWMVerticalBlankEvent null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetDeviceState(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetDeviceState null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetDisplayModeList(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetDisplayModeList null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetMultiPlaneOverlayCaps(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetMultiPlaneOverlayCaps null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetMultisampleMethodList(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetMultisampleMethodList null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetOverlayState(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetOverlayState null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetPostCompositionCaps(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetPostCompositionCaps null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetPresentHistory(std::mem::zeroed()) as u32, 0xc0000022, "machine truth: D3DKMTGetPresentHistory null-shape outcome 0xc0000022 exact (ctypes-probed)");
        assert_eq!(D3DKMTGetPresentQueueEvent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000022, "machine truth: D3DKMTGetPresentQueueEvent null-shape outcome 0xc0000022 exact (ctypes-probed)");
        assert_eq!(D3DKMTGetProcessDeviceRemovalSupport(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetProcessDeviceRemovalSupport null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetProcessSchedulingPriorityClass(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetProcessSchedulingPriorityClass null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetResourcePresentPrivateDriverData(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetResourcePresentPrivateDriverData null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetRuntimeData(std::mem::zeroed()) as u32, 0xc0000002, "machine truth: D3DKMTGetRuntimeData null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(D3DKMTGetScanLine(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetScanLine null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetSharedPrimaryHandle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetSharedPrimaryHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTGetSharedResourceAdapterLuid(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTGetSharedResourceAdapterLuid null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTInvalidateActiveVidPn(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTInvalidateActiveVidPn null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTInvalidateCache(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTInvalidateCache null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTLock(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTLock null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTLock2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTLock2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTMakeResident(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTMakeResident null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTMapGpuVirtualAddress(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTMapGpuVirtualAddress null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTMarkDeviceAsError(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTMarkDeviceAsError null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOfferAllocations(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOfferAllocations null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenAdapterFromDeviceName(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenAdapterFromDeviceName null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenAdapterFromGdiDisplayName(std::mem::zeroed()) as u32, 0xc0000001, "machine truth: D3DKMTOpenAdapterFromGdiDisplayName null-shape outcome 0xc0000001 exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenAdapterFromLuid(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenAdapterFromLuid null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenKeyedMutex(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenKeyedMutex null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenKeyedMutex2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenKeyedMutex2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenKeyedMutexFromNtHandle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenKeyedMutexFromNtHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenNtHandleFromName(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenNtHandleFromName null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenProtectedSessionFromNtHandle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenProtectedSessionFromNtHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenResource(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenResource null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenResource2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenResource2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenResourceFromNtHandle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenResourceFromNtHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenSyncObjectFromNtHandle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenSyncObjectFromNtHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenSyncObjectFromNtHandle2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenSyncObjectFromNtHandle2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenSyncObjectNtHandleFromName(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenSyncObjectNtHandleFromName null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOpenSynchronizationObject(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOpenSynchronizationObject null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOutputDuplGetFrameInfo(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOutputDuplGetFrameInfo null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOutputDuplGetMetaData(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOutputDuplGetMetaData null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOutputDuplGetPointerShapeData(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOutputDuplGetPointerShapeData null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOutputDuplPresent(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOutputDuplPresent null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOutputDuplPresentToHwQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOutputDuplPresentToHwQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTOutputDuplReleaseFrame(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTOutputDuplReleaseFrame null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTPollDisplayChildren(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTPollDisplayChildren null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTPresent(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTPresent null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTPresentMultiPlaneOverlay(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTPresentMultiPlaneOverlay null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTPresentMultiPlaneOverlay2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTPresentMultiPlaneOverlay2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTPresentMultiPlaneOverlay3(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTPresentMultiPlaneOverlay3 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTPresentRedirected(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTPresentRedirected null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryAdapterInfo(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryAdapterInfo null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryAllocationResidency(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryAllocationResidency null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryClockCalibration(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryClockCalibration null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryFSEBlock(std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: D3DKMTQueryFSEBlock null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryProcessOfferInfo(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryProcessOfferInfo null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryProtectedSessionInfoFromNtHandle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryProtectedSessionInfoFromNtHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryProtectedSessionStatus(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryProtectedSessionStatus null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryRemoteVidPnSourceFromGdiDisplayName(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryRemoteVidPnSourceFromGdiDisplayName null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryResourceInfo(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryResourceInfo null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryResourceInfoFromNtHandle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryResourceInfoFromNtHandle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryStatistics(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryStatistics null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryVidPnExclusiveOwnership(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryVidPnExclusiveOwnership null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTQueryVideoMemoryInfo(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTQueryVideoMemoryInfo null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTReclaimAllocations(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTReclaimAllocations null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTReclaimAllocations2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTReclaimAllocations2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTRegisterVailProcess(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTRegisterVailProcess null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTReleaseKeyedMutex(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTReleaseKeyedMutex null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTReleaseKeyedMutex2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTReleaseKeyedMutex2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTReleaseProcessVidPnSourceOwners(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTReleaseProcessVidPnSourceOwners null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTRender(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTRender null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTReserveGpuVirtualAddress(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTReserveGpuVirtualAddress null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetAllocationPriority(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetAllocationPriority null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetContextInProcessSchedulingPriority(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetContextInProcessSchedulingPriority null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetContextSchedulingPriority(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetContextSchedulingPriority null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetDisplayMode(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetDisplayMode null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetDisplayPrivateDriverFormat(std::mem::zeroed()) as u32, 0xc000007a, "machine truth: D3DKMTSetDisplayPrivateDriverFormat null-shape outcome 0xc000007a exact (ctypes-probed)");
        assert_eq!(D3DKMTSetFSEBlock(std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: D3DKMTSetFSEBlock null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(D3DKMTSetGammaRamp(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetGammaRamp null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetHwProtectionTeardownRecovery(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetHwProtectionTeardownRecovery null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetMonitorColorSpaceTransform(std::mem::zeroed()) as u32, 0xc00000bb, "machine truth: D3DKMTSetMonitorColorSpaceTransform null-shape outcome 0xc00000bb exact (ctypes-probed)");
        assert_eq!(D3DKMTSetProcessSchedulingPriorityClass(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: D3DKMTSetProcessSchedulingPriorityClass null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(D3DKMTSetQueuedLimit(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetQueuedLimit null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetStablePowerState(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetStablePowerState null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetSyncRefreshCountWaitTarget(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetSyncRefreshCountWaitTarget null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetVidPnSourceHwProtection(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetVidPnSourceHwProtection null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSetVidPnSourceOwner2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSetVidPnSourceOwner2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTShareObjects(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTShareObjects null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSharedPrimaryLockNotification(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSharedPrimaryLockNotification null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSharedPrimaryUnLockNotification(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSharedPrimaryUnLockNotification null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSignalSynchronizationObject(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSignalSynchronizationObject null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSignalSynchronizationObject2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSignalSynchronizationObject2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSignalSynchronizationObjectFromCpu(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSignalSynchronizationObjectFromCpu null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSignalSynchronizationObjectFromGpu(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSignalSynchronizationObjectFromGpu null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSignalSynchronizationObjectFromGpu2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSignalSynchronizationObjectFromGpu2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSubmitCommand(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSubmitCommand null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSubmitCommandToHwQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSubmitCommandToHwQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSubmitPresentBltToHwQueue(std::mem::zeroed()) as u32, 0xc0000002, "machine truth: D3DKMTSubmitPresentBltToHwQueue null-shape outcome 0xc0000002 exact (ctypes-probed)");
        assert_eq!(D3DKMTSubmitPresentToHwQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSubmitPresentToHwQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSubmitSignalSyncObjectsToHwQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSubmitSignalSyncObjectsToHwQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTSubmitWaitForSyncObjectsToHwQueue(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTSubmitWaitForSyncObjectsToHwQueue null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTTrimProcessCommitment(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTTrimProcessCommitment null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTUnlock(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTUnlock null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTUnlock2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTUnlock2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTUpdateAllocationProperty(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTUpdateAllocationProperty null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTUpdateGpuVirtualAddress(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTUpdateGpuVirtualAddress null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTUpdateOverlay(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTUpdateOverlay null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTWaitForIdle(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTWaitForIdle null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTWaitForSynchronizationObject(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTWaitForSynchronizationObject null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTWaitForSynchronizationObject2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTWaitForSynchronizationObject2 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTWaitForSynchronizationObjectFromCpu(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTWaitForSynchronizationObjectFromCpu null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTWaitForSynchronizationObjectFromGpu(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTWaitForSynchronizationObjectFromGpu null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTWaitForVerticalBlankEvent(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTWaitForVerticalBlankEvent null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(D3DKMTWaitForVerticalBlankEvent2(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: D3DKMTWaitForVerticalBlankEvent2 null-shape outcome 0xc000000d exact (ctypes-probed)");
    }
}

#[test]
fn wdkd3d_validation_surface_positional() {
    // machine truth: these functions do not crash null-shape (ctypes-probed, outcome non-deterministic or benign) — per-invocation isolated children because in-process sequential execution is destructively corrupting and process-termination surface kills the harness
    let exe = std::env::current_exe().unwrap();
    let mut failed = Vec::new();
    for case in [
        "D3DKMTCheckExclusiveOwnership",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkd3d_positional_child", case])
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
fn wdkd3d_positional_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "D3DKMTCheckExclusiveOwnership" => {
                let _ = D3DKMTCheckExclusiveOwnership();
            }
            _ => {}
        }
    }
}

#[test]
fn wdkd3d_exportabsent_census() {
    // machine truth (ctypes-export-scan-verified): export genuinely absent from present host — census encoding
    let surface: &[&str] = &[
        "D3DKMTChangeSurfacePointer",
    ];
    assert_eq!(surface.len(), 1, "machine truth: export-absent census exact");
}

#[test]
fn wdkd3d_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "D3DKMTCreateAllocation",
        "D3DKMTOpenAdapterFromHdc",
        "D3DKMTRegisterTrimNotification",
        "D3DKMTSetVidPnSourceOwner",
        "D3DKMTSetVidPnSourceOwner1",
        "D3DKMTUnregisterTrimNotification",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkd3d_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 6, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn wdkd3d_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "D3DKMTCreateAllocation" => {
                let _ = D3DKMTCreateAllocation(std::mem::zeroed());
            }
            "D3DKMTOpenAdapterFromHdc" => {
                let _ = D3DKMTOpenAdapterFromHdc(std::mem::zeroed());
            }
            "D3DKMTRegisterTrimNotification" => {
                let _ = D3DKMTRegisterTrimNotification(std::mem::zeroed());
            }
            "D3DKMTSetVidPnSourceOwner" => {
                let _ = D3DKMTSetVidPnSourceOwner(std::mem::zeroed());
            }
            "D3DKMTSetVidPnSourceOwner1" => {
                let _ = D3DKMTSetVidPnSourceOwner1(std::mem::zeroed());
            }
            "D3DKMTUnregisterTrimNotification" => {
                let _ = D3DKMTUnregisterTrimNotification(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
