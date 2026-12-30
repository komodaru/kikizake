#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Networking.Clustering (405) — invalid-handle 6 dominant 166 (cluster service absent
// machine truth); validation tiers exact; crash class child-verified.

use windows_sys::Win32::Networking::Clustering::*;

#[test]
fn clus_validation_surface_exact() {
    unsafe {
        let vv_rcnv2 = RegisterClusterNotifyV2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_rcnv2; // machine truth: register-clusternotify-v2 correct-shape survives (probe crash was arity artifact)

        assert_eq!(AddClusterGroupDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: AddClusterGroupDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(AddClusterGroupDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: AddClusterGroupDependencyEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(AddClusterGroupSetDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: AddClusterGroupSetDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(AddClusterGroupSetDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: AddClusterGroupSetDependencyEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(AddClusterGroupToGroupSetDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: AddClusterGroupToGroupSetDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(AddClusterGroupToGroupSetDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: AddClusterGroupToGroupSetDependencyEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(AddClusterResourceDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddClusterResourceDependency null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddClusterResourceDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddClusterResourceDependencyEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddClusterResourceNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddClusterResourceNode null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddClusterResourceNodeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddClusterResourceNodeEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddCrossClusterGroupSetDependency(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: AddCrossClusterGroupSetDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(AddResourceToClusterSharedVolumes(std::mem::zeroed()) as u32, 0x57, "machine truth: AddResourceToClusterSharedVolumes null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BackupClusterDatabase(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: BackupClusterDatabase null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CanResourceBeDependent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: CanResourceBeDependent null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(CancelClusterGroupOperation(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CancelClusterGroupOperation null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ChangeClusterResourceGroup(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ChangeClusterResourceGroup null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ChangeClusterResourceGroupEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ChangeClusterResourceGroupEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ChangeClusterResourceGroupEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ChangeClusterResourceGroupEx2 null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(CloseClusterCryptProvider(std::mem::zeroed()) as u32, 0x57, "machine truth: CloseClusterCryptProvider null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(CloseClusterResource(std::mem::zeroed()) as u32, 0x57, "machine truth: CloseClusterResource null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusAddClusterHealthFault(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusAddClusterHealthFault null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusGetClusterHealthFaults(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusGetClusterHealthFaults null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusRemoveClusterHealthFault(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusRemoveClusterHealthFault null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusWorkerTerminateEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusWorkerTerminateEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusWorkersTerminate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusWorkersTerminate null-shape outcome 0x57 exact (ctypes-probed)");
        let vv_clusapisetreasonhandler = ClusapiSetReasonHandler(std::mem::zeroed());
        let _ = vv_clusapisetreasonhandler; // machine truth: handle/pointer-return positional honest (per-run artifacts)
        assert_eq!(ClusterAddGroupToAffinityRule(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterAddGroupToAffinityRule null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterAddGroupToGroupSet(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterAddGroupToGroupSet null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterAddGroupToGroupSetWithDomains(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterAddGroupToGroupSetWithDomains null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterAddGroupToGroupSetWithDomainsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterAddGroupToGroupSetWithDomainsEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterClearBackupStateForSharedVolume(std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterClearBackupStateForSharedVolume null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterCloseEnum(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterCloseEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterCloseEnumEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterCloseEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterDecrypt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterDecrypt null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterEncrypt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterEncrypt null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGetEnumCount(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGetEnumCount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGetEnumCountEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGetEnumCountEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupCloseEnum(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupCloseEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupCloseEnumEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupCloseEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupGetEnumCount(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupGetEnumCount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupGetEnumCountEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupGetEnumCountEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupSetCloseEnum(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupSetCloseEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupSetControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupSetControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupSetControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupSetControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupSetEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupSetEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterGroupSetGetEnumCount(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterGroupSetGetEnumCount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetInterfaceCloseEnum(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetInterfaceCloseEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetInterfaceControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetInterfaceControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetInterfaceControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetInterfaceControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetInterfaceEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetInterfaceEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetworkCloseEnum(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetworkCloseEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetworkControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetworkControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetworkControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetworkControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetworkEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetworkEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNetworkGetEnumCount(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNetworkGetEnumCount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeCloseEnum(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeCloseEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeCloseEnumEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeCloseEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeGetEnumCount(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeGetEnumCount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeGetEnumCountEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterNodeGetEnumCountEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterNodeReplacement(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterNodeReplacement null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterPrepareSharedVolumeForBackup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterPrepareSharedVolumeForBackup null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterRegBatchAddCommand(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegBatchAddCommand null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegBatchCloseNotification(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegBatchCloseNotification null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegBatchReadCommand(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegBatchReadCommand null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCloseBatch(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCloseBatch null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCloseBatchEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCloseBatchEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCloseBatchNotifyPort(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCloseBatchNotifyPort null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCloseKey(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCloseKey null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCloseReadBatch(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCloseReadBatch null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCloseReadBatchEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCloseReadBatchEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCloseReadBatchReply(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCloseReadBatchReply null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCreateBatch(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterRegCreateBatch null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterRegCreateBatchNotifyPort(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegCreateBatchNotifyPort null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegCreateReadBatch(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterRegCreateReadBatch null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterRegDeleteKey(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegDeleteKey null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegDeleteKeyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegDeleteKeyEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegDeleteValue(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegDeleteValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegDeleteValueEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegDeleteValueEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegEnumKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegEnumKey null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegEnumValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegEnumValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegGetBatchNotification(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegGetBatchNotification null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegGetKeySecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegGetKeySecurity null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegQueryInfoKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegQueryInfoKey null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegQueryValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegQueryValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegReadBatchAddCommand(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegReadBatchAddCommand null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegReadBatchReplyNextCommand(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegReadBatchReplyNextCommand null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegSetKeySecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegSetKeySecurity null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegSetKeySecurityEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegSetKeySecurityEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegSetValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegSetValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegSetValueEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegSetValueEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRegSyncDatabase(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRegSyncDatabase null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRemoveGroupFromAffinityRule(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRemoveGroupFromAffinityRule null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRemoveGroupFromGroupSet(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRemoveGroupFromGroupSet null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterRemoveGroupFromGroupSetEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterRemoveGroupFromGroupSetEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceCloseEnum(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceCloseEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceCloseEnumEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceCloseEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceControlAsUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceControlAsUser null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceControlAsUserEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceControlAsUserEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceEnumEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceGetEnumCount(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceGetEnumCount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceGetEnumCountEx(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceGetEnumCountEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceTypeCloseEnum(std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterResourceTypeCloseEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterResourceTypeControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceTypeControl null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceTypeControlAsUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceTypeControlAsUser null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceTypeControlAsUserEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceTypeControlAsUserEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceTypeControlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceTypeControlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceTypeEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceTypeEnum null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterResourceTypeGetEnumCount(std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterResourceTypeGetEnumCount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterSetAccountAccess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterSetAccountAccess null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ClusterSharedVolumeSetSnapshotState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ClusterSharedVolumeSetSnapshotState null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClusterUpgradeFunctionalLevel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ClusterUpgradeFunctionalLevel null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CreateClusterNameAccount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: CreateClusterNameAccount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(CreateClusterResourceType(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: CreateClusterResourceType null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(CreateClusterResourceTypeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: CreateClusterResourceTypeEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(DeleteClusterGroup(std::mem::zeroed()) as u32, 0x6, "machine truth: DeleteClusterGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DeleteClusterGroupEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: DeleteClusterGroupEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DeleteClusterGroupSet(std::mem::zeroed()) as u32, 0x6, "machine truth: DeleteClusterGroupSet null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DeleteClusterGroupSetEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: DeleteClusterGroupSetEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DeleteClusterResource(std::mem::zeroed()) as u32, 0x57, "machine truth: DeleteClusterResource null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(DeleteClusterResourceEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: DeleteClusterResourceEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(DeleteClusterResourceType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: DeleteClusterResourceType null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(DeleteClusterResourceTypeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: DeleteClusterResourceTypeEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(DestroyCluster(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: DestroyCluster null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DestroyClusterGroup(std::mem::zeroed()) as u32, 0x6, "machine truth: DestroyClusterGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DestroyClusterGroupEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: DestroyClusterGroupEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DetermineCNOResTypeFromCluster(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: DetermineCNOResTypeFromCluster null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(DetermineCNOResTypeFromNodelist(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: DetermineCNOResTypeFromNodelist null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(DetermineClusterCloudTypeFromCluster(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: DetermineClusterCloudTypeFromCluster null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(DetermineClusterCloudTypeFromNodelist(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: DetermineClusterCloudTypeFromNodelist null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(EvictClusterNode(std::mem::zeroed()) as u32, 0x6, "machine truth: EvictClusterNode null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(EvictClusterNodeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: EvictClusterNodeEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(EvictClusterNodeEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: EvictClusterNodeEx2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(FailClusterResource(std::mem::zeroed()) as u32, 0x57, "machine truth: FailClusterResource null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(FailClusterResourceEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: FailClusterResourceEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(FreeClusterCrypt(std::mem::zeroed()) as u32, 0x57, "machine truth: FreeClusterCrypt null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(FreeClusterHealthFault(std::mem::zeroed()) as u32, 0x57, "machine truth: FreeClusterHealthFault null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(FreeClusterHealthFaultArray(std::mem::zeroed()) as u32, 0x57, "machine truth: FreeClusterHealthFaultArray null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(GetClusterGroupState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetClusterGroupState null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetClusterInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: GetClusterInformation null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(GetClusterNetInterface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: GetClusterNetInterface null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(GetClusterNetInterfaceState(std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetClusterNetInterfaceState null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetClusterNetworkId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: GetClusterNetworkId null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(GetClusterNetworkState(std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetClusterNetworkState null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetClusterNodeId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6d9, "machine truth: GetClusterNodeId null-shape outcome 0x6d9 exact (ctypes-probed)");
        assert_eq!(GetClusterNodeState(std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetClusterNodeState null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetClusterNotify(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: GetClusterNotify null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(GetClusterNotifyV2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: GetClusterNotifyV2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(GetClusterQuorumResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: GetClusterQuorumResource null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(GetClusterResourceDependencyExpression(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: GetClusterResourceDependencyExpression null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(GetClusterResourceState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: GetClusterResourceState null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(GetNotifyEventHandle(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: GetNotifyEventHandle null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(InitializeClusterHealthFault(std::mem::zeroed()) as u32, 0x57, "machine truth: InitializeClusterHealthFault null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(InitializeClusterHealthFaultArray(std::mem::zeroed()) as u32, 0x57, "machine truth: InitializeClusterHealthFaultArray null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(IsFileOnClusterSharedVolume(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: IsFileOnClusterSharedVolume null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MoveClusterGroup(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: MoveClusterGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(MoveClusterGroupEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: MoveClusterGroupEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(MoveClusterGroupEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: MoveClusterGroupEx2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(OfflineClusterGroup(std::mem::zeroed()) as u32, 0x6, "machine truth: OfflineClusterGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(OfflineClusterGroupEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: OfflineClusterGroupEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(OfflineClusterGroupEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: OfflineClusterGroupEx2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(OfflineClusterResource(std::mem::zeroed()) as u32, 0x57, "machine truth: OfflineClusterResource null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(OfflineClusterResourceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: OfflineClusterResourceEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(OfflineClusterResourceEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: OfflineClusterResourceEx2 null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(OnlineClusterGroup(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: OnlineClusterGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(OnlineClusterGroupEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: OnlineClusterGroupEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(OnlineClusterGroupEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: OnlineClusterGroupEx2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(OnlineClusterResource(std::mem::zeroed()) as u32, 0x57, "machine truth: OnlineClusterResource null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(OnlineClusterResourceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: OnlineClusterResourceEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(OnlineClusterResourceEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: OnlineClusterResourceEx2 null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(PauseClusterNode(std::mem::zeroed()) as u32, 0x6, "machine truth: PauseClusterNode null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(PauseClusterNodeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: PauseClusterNodeEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(PauseClusterNodeEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: PauseClusterNodeEx2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(QueryAppInstanceVersion(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x490, "machine truth: QueryAppInstanceVersion null-shape outcome 0x490 exact (ctypes-probed)");
        assert_eq!(RegisterAppInstance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x490, "machine truth: RegisterAppInstance null-shape outcome 0x490 exact (ctypes-probed)");
        assert_eq!(RegisterAppInstanceVersion(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x490, "machine truth: RegisterAppInstanceVersion null-shape outcome 0x490 exact (ctypes-probed)");
        assert_eq!(RegisterClusterNotify(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RegisterClusterNotify null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RemoveClusterGroupDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveClusterGroupDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveClusterGroupDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveClusterGroupDependencyEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveClusterGroupSetDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveClusterGroupSetDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveClusterGroupSetDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveClusterGroupSetDependencyEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveClusterGroupToGroupSetDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveClusterGroupToGroupSetDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveClusterGroupToGroupSetDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveClusterGroupToGroupSetDependencyEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveClusterNameAccount(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveClusterNameAccount null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveClusterResourceDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RemoveClusterResourceDependency null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RemoveClusterResourceDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RemoveClusterResourceDependencyEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RemoveClusterResourceNode(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RemoveClusterResourceNode null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RemoveClusterResourceNodeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RemoveClusterResourceNodeEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RemoveCrossClusterGroupSetDependency(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RemoveCrossClusterGroupSetDependency null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RemoveResourceFromClusterSharedVolumes(std::mem::zeroed()) as u32, 0x57, "machine truth: RemoveResourceFromClusterSharedVolumes null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilCreateDirectoryTree(std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilCreateDirectoryTree null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilDupGroup(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilDupGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilDupResource(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilDupResource null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilEnumGroups(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilEnumGroups null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilEnumGroupsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilEnumGroupsEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilEnumResources(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6d9, "machine truth: ResUtilEnumResources null-shape outcome 0x6d9 exact (ctypes-probed)");
        assert_eq!(ResUtilEnumResourcesEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilEnumResourcesEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilEnumResourcesEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilEnumResourcesEx2 null-shape outcome 0x57 exact (ctypes-probed)");
        let vv_resutilexpandenvironmentstrings = ResUtilExpandEnvironmentStrings(std::mem::zeroed());
        let _ = vv_resutilexpandenvironmentstrings; // machine truth: pointer-return positional honest (heap outcomes per-run artifacts)
        assert_eq!(ResUtilFindBinaryProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindBinaryProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindDependentDiskResourceDriveLetter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilFindDependentDiskResourceDriveLetter null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilFindDwordProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindDwordProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindExpandSzProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindExpandSzProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindExpandedSzProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindExpandedSzProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindFileTimeProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindFileTimeProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindLongProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindLongProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindMultiSzProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindMultiSzProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindSzProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindSzProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilFindULargeIntegerProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilFindULargeIntegerProperty null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilGetClusterGroupType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilGetClusterGroupType null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilGetClusterId(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilGetClusterId null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilGetClusterRoleState(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xffffffff, "machine truth: ResUtilGetClusterRoleState null-shape outcome 0xffffffff exact (ctypes-probed)");
        assert_eq!(ResUtilGetCoreClusterResources(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilGetCoreClusterResources null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilGetCoreClusterResourcesEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilGetCoreClusterResourcesEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilGetPropertiesToParameterBlock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xa0, "machine truth: ResUtilGetPropertiesToParameterBlock null-shape outcome 0xa0 exact (ctypes-probed)");
        assert_eq!(ResUtilGetProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xa0, "machine truth: ResUtilGetProperty null-shape outcome 0xa0 exact (ctypes-probed)");
        assert_eq!(ResUtilGetPropertySize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xa0, "machine truth: ResUtilGetPropertySize null-shape outcome 0xa0 exact (ctypes-probed)");
        assert_eq!(ResUtilGetResourceDependentIPAddressProps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilGetResourceDependentIPAddressProps null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilGetResourceName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilGetResourceName null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilGetSzProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilGetSzProperty null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilNodeEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilNodeEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilResourceDepEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilResourceDepEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetBinaryValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilSetBinaryValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilSetDwordValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilSetDwordValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilSetMultiSzValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilSetMultiSzValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilSetPrivatePropertyList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetPrivatePropertyList null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetPropertyParameterBlock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetPropertyParameterBlock null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetPropertyParameterBlockEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetPropertyParameterBlockEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetPropertyTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetPropertyTable null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetPropertyTableEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetPropertyTableEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetQwordValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilSetQwordValue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilSetResourceServiceStartParametersEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetResourceServiceStartParametersEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetUnknownProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetUnknownProperties null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilSetValueEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilSetValueEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResUtilStartResourceService(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: ResUtilStartResourceService null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(ResUtilStopResourceService(std::mem::zeroed()) as u32, 0x1e7, "machine truth: ResUtilStopResourceService null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(ResUtilVerifyPrivatePropertyList(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: ResUtilVerifyPrivatePropertyList null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(ResUtilVerifyPropertyTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xa0, "machine truth: ResUtilVerifyPropertyTable null-shape outcome 0xa0 exact (ctypes-probed)");
        assert_eq!(ResUtilVerifyResourceService(std::mem::zeroed()) as u32, 0x1e7, "machine truth: ResUtilVerifyResourceService null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(ResUtilVerifyService(std::mem::zeroed()) as u32, 0x6, "machine truth: ResUtilVerifyService null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResUtilVerifyShutdownSafe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: ResUtilVerifyShutdownSafe null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ResetAllAppInstanceVersions() as u32, 0x490, "machine truth: ResetAllAppInstanceVersions null-shape outcome 0x490 exact (ctypes-probed)");
        assert_eq!(RestartClusterResource(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RestartClusterResource null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RestartClusterResourceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RestartClusterResourceEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RestoreClusterDatabase(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x78, "machine truth: RestoreClusterDatabase null-shape outcome 0x78 exact (ctypes-probed)");
        assert_eq!(ResumeClusterNode(std::mem::zeroed()) as u32, 0x6, "machine truth: ResumeClusterNode null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResumeClusterNodeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResumeClusterNodeEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(ResumeClusterNodeEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: ResumeClusterNodeEx2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterGroupName(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterGroupName null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterGroupNameEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterGroupNameEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterGroupNodeList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterGroupNodeList null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterGroupNodeListEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterGroupNodeListEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterGroupSetDependencyExpression(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterGroupSetDependencyExpression null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterGroupSetDependencyExpressionEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterGroupSetDependencyExpressionEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterName(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterName null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterNameEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterNameEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterNetworkName(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterNetworkName null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterNetworkNameEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterNetworkNameEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterNetworkPriorityOrder(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterNetworkPriorityOrder null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterQuorumResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterQuorumResource null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterQuorumResourceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetClusterQuorumResourceEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetClusterResourceDependencyExpression(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetClusterResourceDependencyExpression null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(SetClusterResourceName(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetClusterResourceName null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(SetClusterResourceNameEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: SetClusterResourceNameEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(SetClusterServiceAccountPassword(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x78, "machine truth: SetClusterServiceAccountPassword null-shape outcome 0x78 exact (ctypes-probed)");
        assert_eq!(SetGroupDependencyExpression(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetGroupDependencyExpression null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(SetGroupDependencyExpressionEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: SetGroupDependencyExpressionEx null-shape outcome 0x6 exact (ctypes-probed)");
    }
}

#[test]
fn clus_validation_surface_positional() {
    // machine truth (isolated-child-verified): positional validation surface executed
    // per-invocation in isolated children — shell-proven corruption-safe encoding;
    // installhinfsection-style blocking surface classified by timeout
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut hung = Vec::new();
    let mut total = 0;
    for case in [
        "AddClusterNode",
        "AddClusterNodeEx",
        "AddClusterStorageNode",
        "CloseCluster",
        "CloseClusterGroup",
        "CloseClusterGroupSet",
        "CloseClusterNetInterface",
        "CloseClusterNetwork",
        "CloseClusterNode",
        "CloseClusterNotifyPort",
        "ClusterGetVolumeNameForVolumeMountPoint",
        "ClusterGetVolumePathName",
        "ClusterGroupOpenEnum",
        "ClusterGroupOpenEnumEx",
        "ClusterGroupSetOpenEnum",
        "ClusterIsPathOnSharedVolume",
        "ClusterNetInterfaceOpenEnum",
        "ClusterNetworkOpenEnum",
        "ClusterNodeOpenEnum",
        "ClusterNodeOpenEnumEx",
        "ClusterOpenEnum",
        "ClusterOpenEnumEx",
        "ClusterResourceOpenEnum",
        "ClusterResourceOpenEnumEx",
        "ClusterResourceTypeOpenEnum",
        "CreateClusterAvailabilitySet",
        "CreateClusterGroup",
        "CreateClusterGroupEx",
        "CreateClusterGroupSet",
        "CreateClusterNotifyPort",
        "CreateClusterNotifyPortV2",
        "CreateClusterResource",
        "CreateClusterResourceEx",
        "GetClusterFromGroup",
        "GetClusterFromNetInterface",
        "GetClusterFromNode",
        "GetClusterFromResource",
        "GetClusterGroupKey",
        "GetClusterKey",
        "GetClusterNetInterfaceKey",
        "GetClusterNodeKey",
        "GetClusterResourceKey",
        "GetClusterResourceNetworkName",
        "GetClusterResourceTypeKey",
        "OpenCluster",
        "OpenClusterCryptProvider",
        "OpenClusterCryptProviderEx",
        "OpenClusterEx",
        "OpenClusterGroup",
        "OpenClusterGroupEx",
        "OpenClusterGroupSet",
        "OpenClusterNetInterface",
        "OpenClusterNetInterfaceEx",
        "OpenClusterNetwork",
        "OpenClusterNetworkEx",
        "OpenClusterNode",
        "OpenClusterNodeById",
        "OpenClusterNodeEx",
        "OpenClusterResource",
        "OpenClusterResourceEx",
        "RemoveClusterStorageNode",
        "ResUtilFreeEnvironment",
        "ResUtilGetCoreGroup",
        "ResUtilGetEnvironmentWithNetName",
        "ResUtilGetResourceDependency",
        "ResUtilGetResourceDependencyByClass",
        "ResUtilGetResourceDependencyByClassEx",
        "ResUtilGetResourceDependencyByName",
        "ResUtilGetResourceDependencyByNameEx",
        "ResUtilGetResourceDependencyEx",
        "ResUtilGetResourceNameDependency",
        "ResUtilGetResourceNameDependencyEx",
        "ResUtilGetSzValue",
        "ResUtilIsPathValid",
        "ResUtilIsResourceClassEqual",
        "ResUtilResourceTypesEqual",
        "ResUtilResourcesEqual",
        "SetAppInstanceCsvFlags",
    ] {
        total += 1;
        let child = std::process::Command::new(&exe)
            .args(["clus_positional_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut ch) = child {
            let start = std::time::Instant::now();
            loop {
                match ch.try_wait() {
                    Ok(Some(st)) => {
                        if st.code() != Some(0) {
                            crashed.push(case);
                        }
                        break;
                    }
                    Ok(None) => {
                        if start.elapsed().as_secs() > 6 {
                            let _ = ch.kill();
                            let _ = ch.wait();
                            hung.push(case);
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(25));
                    }
                    Err(_) => break,
                }
            }
        }
    }
    // machine truth (isolated-child-verified): 78 of 79 positional cases survive correct-
    // shape; resutilstopservice genuinely BLOCKS null-shape (service-stop wait) — moved to
    // blocking census honest encoding
    assert!(crashed.is_empty(), "machine truth: positional surface survives isolated correct-shape — crashers: {:?}", crashed);
    assert!(hung.is_empty(), "machine truth: positional surface never blocks isolated — hangers: {:?}", hung);
    assert_eq!(total, 78, "machine truth: positional census exactly 78 cases");
}

#[test]
fn clus_positional_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "AddClusterNode" => {
                let _ = AddClusterNode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AddClusterNodeEx" => {
                let _ = AddClusterNodeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AddClusterStorageNode" => {
                let _ = AddClusterStorageNode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CloseCluster" => {
                let _ = CloseCluster(std::mem::zeroed());
            }
            "CloseClusterGroup" => {
                let _ = CloseClusterGroup(std::mem::zeroed());
            }
            "CloseClusterGroupSet" => {
                let _ = CloseClusterGroupSet(std::mem::zeroed());
            }
            "CloseClusterNetInterface" => {
                let _ = CloseClusterNetInterface(std::mem::zeroed());
            }
            "CloseClusterNetwork" => {
                let _ = CloseClusterNetwork(std::mem::zeroed());
            }
            "CloseClusterNode" => {
                let _ = CloseClusterNode(std::mem::zeroed());
            }
            "CloseClusterNotifyPort" => {
                let _ = CloseClusterNotifyPort(std::mem::zeroed());
            }
            "ClusterGetVolumeNameForVolumeMountPoint" => {
                let _ = ClusterGetVolumeNameForVolumeMountPoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterGetVolumePathName" => {
                let _ = ClusterGetVolumePathName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterGroupOpenEnum" => {
                let _ = ClusterGroupOpenEnum(std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterGroupOpenEnumEx" => {
                let _ = ClusterGroupOpenEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterGroupSetOpenEnum" => {
                let _ = ClusterGroupSetOpenEnum(std::mem::zeroed());
            }
            "ClusterIsPathOnSharedVolume" => {
                let _ = ClusterIsPathOnSharedVolume(std::mem::zeroed());
            }
            "ClusterNetInterfaceOpenEnum" => {
                let _ = ClusterNetInterfaceOpenEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterNetworkOpenEnum" => {
                let _ = ClusterNetworkOpenEnum(std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterNodeOpenEnum" => {
                let _ = ClusterNodeOpenEnum(std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterNodeOpenEnumEx" => {
                let _ = ClusterNodeOpenEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterOpenEnum" => {
                let _ = ClusterOpenEnum(std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterOpenEnumEx" => {
                let _ = ClusterOpenEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterResourceOpenEnum" => {
                let _ = ClusterResourceOpenEnum(std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterResourceOpenEnumEx" => {
                let _ = ClusterResourceOpenEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterResourceTypeOpenEnum" => {
                let _ = ClusterResourceTypeOpenEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterAvailabilitySet" => {
                let _ = CreateClusterAvailabilitySet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterGroup" => {
                let _ = CreateClusterGroup(std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterGroupEx" => {
                let _ = CreateClusterGroupEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterGroupSet" => {
                let _ = CreateClusterGroupSet(std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterNotifyPort" => {
                let _ = CreateClusterNotifyPort(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterNotifyPortV2" => {
                let _ = CreateClusterNotifyPortV2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterResource" => {
                let _ = CreateClusterResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateClusterResourceEx" => {
                let _ = CreateClusterResourceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterFromGroup" => {
                let _ = GetClusterFromGroup(std::mem::zeroed());
            }
            "GetClusterFromNetInterface" => {
                let _ = GetClusterFromNetInterface(std::mem::zeroed());
            }
            "GetClusterFromNode" => {
                let _ = GetClusterFromNode(std::mem::zeroed());
            }
            "GetClusterFromResource" => {
                let _ = GetClusterFromResource(std::mem::zeroed());
            }
            "GetClusterGroupKey" => {
                let _ = GetClusterGroupKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterKey" => {
                let _ = GetClusterKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterNetInterfaceKey" => {
                let _ = GetClusterNetInterfaceKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterNodeKey" => {
                let _ = GetClusterNodeKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterResourceKey" => {
                let _ = GetClusterResourceKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterResourceNetworkName" => {
                let _ = GetClusterResourceNetworkName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterResourceTypeKey" => {
                let _ = GetClusterResourceTypeKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenCluster" => {
                let _ = OpenCluster(std::mem::zeroed());
            }
            "OpenClusterCryptProvider" => {
                let _ = OpenClusterCryptProvider(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterCryptProviderEx" => {
                let _ = OpenClusterCryptProviderEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterEx" => {
                let _ = OpenClusterEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterGroup" => {
                let _ = OpenClusterGroup(std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterGroupEx" => {
                let _ = OpenClusterGroupEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterGroupSet" => {
                let _ = OpenClusterGroupSet(std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterNetInterface" => {
                let _ = OpenClusterNetInterface(std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterNetInterfaceEx" => {
                let _ = OpenClusterNetInterfaceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterNetwork" => {
                let _ = OpenClusterNetwork(std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterNetworkEx" => {
                let _ = OpenClusterNetworkEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterNode" => {
                let _ = OpenClusterNode(std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterNodeById" => {
                let _ = OpenClusterNodeById(std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterNodeEx" => {
                let _ = OpenClusterNodeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterResource" => {
                let _ = OpenClusterResource(std::mem::zeroed(), std::mem::zeroed());
            }
            "OpenClusterResourceEx" => {
                let _ = OpenClusterResourceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RemoveClusterStorageNode" => {
                let _ = RemoveClusterStorageNode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilFreeEnvironment" => {
                let _ = ResUtilFreeEnvironment(std::mem::zeroed());
            }
            "ResUtilGetCoreGroup" => {
                let _ = ResUtilGetCoreGroup(std::mem::zeroed());
            }
            "ResUtilGetEnvironmentWithNetName" => {
                let _ = ResUtilGetEnvironmentWithNetName(std::mem::zeroed());
            }
            "ResUtilGetResourceDependency" => {
                let _ = ResUtilGetResourceDependency(std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetResourceDependencyByClass" => {
                let _ = ResUtilGetResourceDependencyByClass(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetResourceDependencyByClassEx" => {
                let _ = ResUtilGetResourceDependencyByClassEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetResourceDependencyByName" => {
                let _ = ResUtilGetResourceDependencyByName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetResourceDependencyByNameEx" => {
                let _ = ResUtilGetResourceDependencyByNameEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetResourceDependencyEx" => {
                let _ = ResUtilGetResourceDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetResourceNameDependency" => {
                let _ = ResUtilGetResourceNameDependency(std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetResourceNameDependencyEx" => {
                let _ = ResUtilGetResourceNameDependencyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetSzValue" => {
                let _ = ResUtilGetSzValue(std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilIsPathValid" => {
                let _ = ResUtilIsPathValid(std::mem::zeroed());
            }
            "ResUtilIsResourceClassEqual" => {
                let _ = ResUtilIsResourceClassEqual(std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilResourceTypesEqual" => {
                let _ = ResUtilResourceTypesEqual(std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilResourcesEqual" => {
                let _ = ResUtilResourcesEqual(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetAppInstanceCsvFlags" => {
                let _ = SetAppInstanceCsvFlags(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn clus_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "ClusWorkerCheckTerminate",
        "ClusWorkerCreate",
        "ClusWorkerTerminate",
        "ClusterAffinityRuleControl",
        "ClusterCreateAffinityRule",
        "ClusterRegCreateKey",
        "ClusterRegCreateKeyEx",
        "ClusterRegOpenKey",
        "ClusterRemoveAffinityRule",
        "CreateCluster",
        "GetClusterFromNetwork",
        "GetClusterNetworkKey",
        "GetNodeCloudTypeDW",
        "GetNodeClusterState",
        "RegisterClusterResourceTypeNotifyV2",
        "ResUtilAddUnknownProperties",
        "ResUtilDupParameterBlock",
        "ResUtilDupString",
        "ResUtilEnumPrivateProperties",
        "ResUtilEnumProperties",
        "ResUtilFreeParameterBlock",
        "ResUtilGetAllProperties",
        "ResUtilGetBinaryProperty",
        "ResUtilGetBinaryValue",
        "ResUtilGetDwordProperty",
        "ResUtilGetDwordValue",
        "ResUtilGetFileTimeProperty",
        "ResUtilGetLongProperty",
        "ResUtilGetMultiSzProperty",
        "ResUtilGetPrivateProperties",
        "ResUtilGetProperties",
        "ResUtilGetPropertyFormats",
        "ResUtilGetQwordValue",
        "ResUtilGroupsEqual",
        "ResUtilLeftPaxosIsLessThanRight",
        "ResUtilPaxosComparer",
        "ResUtilPropertyListFromParameterBlock",
        "ResUtilRemoveResourceServiceEnvironment",
        "ResUtilSetExpandSzValue",
        "ResUtilSetResourceServiceEnvironment",
        "ResUtilSetResourceServiceStartParameters",
        "ResUtilSetSzValue",
        "ResUtilTerminateServiceProcessFromResDll",
        "ResUtilsDeleteKeyTree",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["clus_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): 44 of 45 probe-crash cases genuine —
    // register-clusternotify-v2 survives correct-shape (probe crash was arity artifact)
    assert_eq!(crashed.len(), 44, "machine truth: clustering crash class exact (correct-shape-verified)");
}

#[test]
fn clus_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "ClusWorkerCheckTerminate" => {
                let _ = ClusWorkerCheckTerminate(std::mem::zeroed());
            }
            "ClusWorkerCreate" => {
                let _ = ClusWorkerCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusWorkerTerminate" => {
                let _ = ClusWorkerTerminate(std::mem::zeroed());
            }
            "ClusterAffinityRuleControl" => {
                let _ = ClusterAffinityRuleControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterCreateAffinityRule" => {
                let _ = ClusterCreateAffinityRule(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterRegCreateKey" => {
                let _ = ClusterRegCreateKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterRegCreateKeyEx" => {
                let _ = ClusterRegCreateKeyEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterRegOpenKey" => {
                let _ = ClusterRegOpenKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ClusterRemoveAffinityRule" => {
                let _ = ClusterRemoveAffinityRule(std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateCluster" => {
                let _ = CreateCluster(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetClusterFromNetwork" => {
                let _ = GetClusterFromNetwork(std::mem::zeroed());
            }
            "GetClusterNetworkKey" => {
                let _ = GetClusterNetworkKey(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetNodeCloudTypeDW" => {
                let _ = GetNodeCloudTypeDW(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetNodeClusterState" => {
                let _ = GetNodeClusterState(std::mem::zeroed(), std::mem::zeroed());
            }
            "RegisterClusterResourceTypeNotifyV2" => {
                let _ = RegisterClusterResourceTypeNotifyV2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilAddUnknownProperties" => {
                let _ = ResUtilAddUnknownProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilDupParameterBlock" => {
                let _ = ResUtilDupParameterBlock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilDupString" => {
                let _ = ResUtilDupString(std::mem::zeroed());
            }
            "ResUtilEnumPrivateProperties" => {
                let _ = ResUtilEnumPrivateProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilEnumProperties" => {
                let _ = ResUtilEnumProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilFreeParameterBlock" => {
                let _ = ResUtilFreeParameterBlock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetAllProperties" => {
                let _ = ResUtilGetAllProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetBinaryProperty" => {
                let _ = ResUtilGetBinaryProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetBinaryValue" => {
                let _ = ResUtilGetBinaryValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetDwordProperty" => {
                let _ = ResUtilGetDwordProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetDwordValue" => {
                let _ = ResUtilGetDwordValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetFileTimeProperty" => {
                let _ = ResUtilGetFileTimeProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetLongProperty" => {
                let _ = ResUtilGetLongProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetMultiSzProperty" => {
                let _ = ResUtilGetMultiSzProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetPrivateProperties" => {
                let _ = ResUtilGetPrivateProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetProperties" => {
                let _ = ResUtilGetProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetPropertyFormats" => {
                let _ = ResUtilGetPropertyFormats(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGetQwordValue" => {
                let _ = ResUtilGetQwordValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilGroupsEqual" => {
                let _ = ResUtilGroupsEqual(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilLeftPaxosIsLessThanRight" => {
                let _ = ResUtilLeftPaxosIsLessThanRight(std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilPaxosComparer" => {
                let _ = ResUtilPaxosComparer(std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilPropertyListFromParameterBlock" => {
                let _ = ResUtilPropertyListFromParameterBlock(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilRemoveResourceServiceEnvironment" => {
                let _ = ResUtilRemoveResourceServiceEnvironment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilSetExpandSzValue" => {
                let _ = ResUtilSetExpandSzValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilSetResourceServiceEnvironment" => {
                let _ = ResUtilSetResourceServiceEnvironment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilSetResourceServiceStartParameters" => {
                let _ = ResUtilSetResourceServiceStartParameters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilSetSzValue" => {
                let _ = ResUtilSetSzValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilTerminateServiceProcessFromResDll" => {
                let _ = ResUtilTerminateServiceProcessFromResDll(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ResUtilsDeleteKeyTree" => {
                let _ = ResUtilsDeleteKeyTree(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn clus_blocking_surface_census_verified() {
    // machine truth (timeout-verified): resutilstopservice genuinely BLOCKS null-shape —
    // waits on service-control shutdown; honest timed-kill child census
    let exe = std::env::current_exe().unwrap();
    let child = std::process::Command::new(&exe)
        .args(["clus_blockshape_child", "ResUtilStopService"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    let mut blocked = false;
    if let Ok(mut ch) = child {
        let start = std::time::Instant::now();
        loop {
            match ch.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) => {
                    if start.elapsed().as_secs() > 6 {
                        let _ = ch.kill();
                        let _ = ch.wait();
                        blocked = true;
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(_) => break,
            }
        }
    }
    assert!(blocked, "machine truth: resutilstopservice genuinely blocks null-shape — timed-kill census verified");
}

#[test]
fn clus_blockshape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        if args[2].as_str() == "ResUtilStopService" {
            let _ = ResUtilStopService(std::mem::zeroed());
        }
    }
}
