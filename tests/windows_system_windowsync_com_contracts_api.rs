#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::WindowsSync::*;
use windows::Win32::UI::Shell::PropertiesSystem::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IAsynchronousDataRetriever,
    IChangeConflict,
    IChangeUnitException,
    IChangeUnitListFilterInfo,
    ISyncFilterInfo,
    IClockVector,
    IClockVectorElement,
    ICombinedFilterInfo,
    IConstraintConflict,
    IConstructReplicaKeyMap,
    ICoreFragment,
    ICoreFragmentInspector,
    ICustomFilterInfo,
    IDataRetrieverCallback,
    IEnumChangeUnitExceptions,
    IEnumClockVector,
    IEnumFeedClockVector,
    IEnumItemIds,
    IEnumRangeExceptions,
    IEnumSingleItemExceptions,
    IEnumSyncChangeUnits,
    IEnumSyncChanges,
    IEnumSyncProviderConfigUIInfos,
    IEnumSyncProviderInfos,
    IFeedClockVector,
    IFeedClockVectorElement,
    IFilterKeyMap,
    IFilterRequestCallback,
    IFilterTrackingProvider,
    IFilterTrackingRequestCallback,
    IFilterTrackingSyncChangeBuilder,
    IForgottenKnowledge,
    ISyncKnowledge,
    IKnowledgeSyncProvider,
    ISyncProvider,
    ILoadChangeContext,
    IProviderConverter,
    IRangeException,
    IRecoverableError,
    IRecoverableErrorData,
    IRegisteredSyncProvider,
    IReplicaKeyMap,
    IRequestFilteredSync,
    ISingleItemException,
    ISupportFilteredSync,
    ISupportLastWriteTime,
    ISyncCallback,
    ISyncCallback2,
    ISyncChange,
    ISyncChangeBatch,
    ISyncChangeBatchBase,
    ISyncChangeBatch2,
    ISyncChangeBatchAdvanced,
    ISyncChangeBatchBase2,
    ISyncChangeBatchWithFilterKeyMap,
    ISyncChangeBatchWithPrerequisite,
    ISyncChangeBuilder,
    ISyncChangeUnit,
    ISyncChangeWithFilterKeyMap,
    ISyncChangeWithPrerequisite,
    ISyncConstraintCallback,
    ISyncDataConverter,
    ISyncFilter,
    ISyncFilterDeserializer,
    ISyncFilterInfo2,
    ISyncFullEnumerationChange,
    ISyncFullEnumerationChangeBatch,
    ISyncFullEnumerationChangeBatch2,
    ISyncKnowledge2,
    ISyncMergeTombstoneChange,
    ISyncProviderConfigUI,
    ISyncProviderConfigUIInfo,
    IPropertyStore,
    ISyncProviderInfo,
    ISyncProviderRegistration,
    ISyncRegistrationChange,
    ISyncSessionExtendedErrorInfo,
    ISyncSessionState,
    ISyncSessionState2,
    ISynchronousDataRetriever
)]
#[derive(Default)]
struct WindowsSyncContractMock {
    invocations: AtomicUsize,
}

impl WindowsSyncContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IAsynchronousDataRetriever_Impl for WindowsSyncContractMock_Impl {
    fn GetIdParameters(&self, pidparameters: *mut ID_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterCallback(
        &self,
        pdataretrievercallback: windows_core::Ref<'_, IDataRetrieverCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevokeCallback(
        &self,
        pdataretrievercallback: windows_core::Ref<'_, IDataRetrieverCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadChangeData(
        &self,
        ploadchangecontext: windows_core::Ref<'_, ILoadChangeContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IChangeConflict_Impl for WindowsSyncContractMock_Impl {
    fn GetDestinationProviderConflictingChange(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn GetSourceProviderConflictingChange(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn GetDestinationProviderConflictingData(
        &self,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetSourceProviderConflictingData(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetResolveActionForChange(
        &self,
        presolveaction: *mut SYNC_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetResolveActionForChange(
        &self,
        resolveaction: SYNC_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResolveActionForChangeUnit(
        &self,
        pchangeunit: windows_core::Ref<'_, ISyncChangeUnit>,
        presolveaction: *mut SYNC_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetResolveActionForChangeUnit(
        &self,
        pchangeunit: windows_core::Ref<'_, ISyncChangeUnit>,
        resolveaction: SYNC_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IChangeUnitException_Impl for WindowsSyncContractMock_Impl {
    fn GetItemId(&self, pbitemid: *mut u8, pcbidsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeUnitId(
        &self,
        pbchangeunitid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClockVector(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IChangeUnitListFilterInfo_Impl for WindowsSyncContractMock_Impl {
    fn Initialize(
        &self,
        ppbchangeunitids: *const *const u8,
        dwchangeunitcount: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeUnitIdCount(&self, pdwchangeunitidcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeUnitId(
        &self,
        dwchangeunitidindex: u32,
        pbchangeunitid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncFilterInfo_Impl for WindowsSyncContractMock_Impl {
    fn Serialize(&self, pbbuffer: *mut u8, pcbbuffer: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IClockVector_Impl for WindowsSyncContractMock_Impl {
    fn GetClockVectorElements(
        &self,
        riid: *const windows_core::GUID,
        ppienumclockvector: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClockVectorElementCount(&self, pdwcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IClockVectorElement_Impl for WindowsSyncContractMock_Impl {
    fn GetReplicaKey(&self, pdwreplicakey: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTickCount(&self, pulltickcount: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICombinedFilterInfo_Impl for WindowsSyncContractMock_Impl {
    fn GetFilterCount(&self, pdwfiltercount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilterInfo(&self, dwfilterindex: u32) -> windows_core::Result<ISyncFilterInfo> {
        self.not_implemented()
    }
    fn GetFilterCombinationType(
        &self,
        pfiltercombinationtype: *mut FILTER_COMBINATION_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConstraintConflict_Impl for WindowsSyncContractMock_Impl {
    fn GetDestinationProviderConflictingChange(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn GetSourceProviderConflictingChange(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn GetDestinationProviderOriginalChange(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn GetDestinationProviderConflictingData(
        &self,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetSourceProviderConflictingData(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetDestinationProviderOriginalData(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetConstraintResolveActionForChange(
        &self,
        pconstraintresolveaction: *mut SYNC_CONSTRAINT_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConstraintResolveActionForChange(
        &self,
        constraintresolveaction: SYNC_CONSTRAINT_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstraintResolveActionForChangeUnit(
        &self,
        pchangeunit: windows_core::Ref<'_, ISyncChangeUnit>,
        pconstraintresolveaction: *mut SYNC_CONSTRAINT_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConstraintResolveActionForChangeUnit(
        &self,
        pchangeunit: windows_core::Ref<'_, ISyncChangeUnit>,
        constraintresolveaction: SYNC_CONSTRAINT_RESOLVE_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConstraintConflictReason(
        &self,
        pconstraintconflictreason: *mut CONSTRAINT_CONFLICT_REASON,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTemporary(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConstructReplicaKeyMap_Impl for WindowsSyncContractMock_Impl {
    fn FindOrAddReplica(
        &self,
        pbreplicaid: *const u8,
        pdwreplicakey: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICoreFragment_Impl for WindowsSyncContractMock_Impl {
    fn NextColumn(
        &self,
        pchangeunitid: *mut u8,
        pchangeunitidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextRange(
        &self,
        pitemid: *mut u8,
        pitemidsize: *mut u32,
        piclockvector: windows_core::OutRef<'_, IClockVector>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnCount(&self, pcolumncount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRangeCount(&self, prangecount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICoreFragmentInspector_Impl for WindowsSyncContractMock_Impl {
    fn NextCoreFragments(
        &self,
        requestedcount: u32,
        ppicorefragments: windows_core::OutRef<'_, ICoreFragment>,
        pfetchedcount: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICustomFilterInfo_Impl for WindowsSyncContractMock_Impl {
    fn GetSyncFilter(&self) -> windows_core::Result<ISyncFilter> {
        self.not_implemented()
    }
}

impl IDataRetrieverCallback_Impl for WindowsSyncContractMock_Impl {
    fn LoadChangeDataComplete(
        &self,
        punkdata: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadChangeDataError(&self, hrerror: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumChangeUnitExceptions_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cexceptions: u32,
        ppchangeunitexception: windows_core::OutRef<'_, IChangeUnitException>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cexceptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumChangeUnitExceptions> {
        self.not_implemented()
    }
}

impl IEnumClockVector_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cclockvectorelements: u32,
        ppiclockvectorelements: windows_core::OutRef<'_, IClockVectorElement>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, csyncversions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumClockVector> {
        self.not_implemented()
    }
}

impl IEnumFeedClockVector_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cclockvectorelements: u32,
        ppiclockvectorelements: windows_core::OutRef<'_, IFeedClockVectorElement>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, csyncversions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumFeedClockVector> {
        self.not_implemented()
    }
}

impl IEnumItemIds_Impl for WindowsSyncContractMock_Impl {
    fn Next(&self, pbitemid: *mut u8, pcbitemidsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumRangeExceptions_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cexceptions: u32,
        pprangeexception: windows_core::OutRef<'_, IRangeException>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cexceptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumRangeExceptions> {
        self.not_implemented()
    }
}

impl IEnumSingleItemExceptions_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cexceptions: u32,
        ppsingleitemexception: windows_core::OutRef<'_, ISingleItemException>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cexceptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSingleItemExceptions> {
        self.not_implemented()
    }
}

impl IEnumSyncChangeUnits_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cchanges: u32,
        ppchangeunit: windows_core::OutRef<'_, ISyncChangeUnit>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cchanges: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSyncChangeUnits> {
        self.not_implemented()
    }
}

impl IEnumSyncChanges_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cchanges: u32,
        ppchange: windows_core::OutRef<'_, ISyncChange>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cchanges: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSyncChanges> {
        self.not_implemented()
    }
}

impl IEnumSyncProviderConfigUIInfos_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cfactories: u32,
        ppsyncproviderconfiguiinfo: *mut Option<ISyncProviderConfigUIInfo>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cfactories: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSyncProviderConfigUIInfos> {
        self.not_implemented()
    }
}

impl IEnumSyncProviderInfos_Impl for WindowsSyncContractMock_Impl {
    fn Next(
        &self,
        cinstances: u32,
        ppsyncproviderinfo: *mut Option<ISyncProviderInfo>,
        pcfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cinstances: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSyncProviderInfos> {
        self.not_implemented()
    }
}

impl IFeedClockVector_Impl for WindowsSyncContractMock_Impl {
    fn GetUpdateCount(&self, pdwupdatecount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsNoConflictsSpecified(
        &self,
        pfisnoconflictsspecified: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFeedClockVectorElement_Impl for WindowsSyncContractMock_Impl {
    fn GetSyncTime(&self, psynctime: *mut SYNC_TIME) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self, pbflags: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterKeyMap_Impl for WindowsSyncContractMock_Impl {
    fn GetCount(&self, pdwcount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFilter(
        &self,
        pisyncfilter: windows_core::Ref<'_, ISyncFilter>,
        pdwfilterkey: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilter(&self, dwfilterkey: u32) -> windows_core::Result<ISyncFilter> {
        self.not_implemented()
    }
    fn Serialize(
        &self,
        pbfilterkeymap: *mut u8,
        pcbfilterkeymap: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterRequestCallback_Impl for WindowsSyncContractMock_Impl {
    fn RequestFilter(
        &self,
        pfilter: windows_core::Ref<'_, windows_core::IUnknown>,
        filteringtype: FILTERING_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterTrackingProvider_Impl for WindowsSyncContractMock_Impl {
    fn SpecifyTrackedFilters(
        &self,
        pcallback: windows_core::Ref<'_, IFilterTrackingRequestCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTrackedFilter(
        &self,
        pfilter: windows_core::Ref<'_, ISyncFilter>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterTrackingRequestCallback_Impl for WindowsSyncContractMock_Impl {
    fn RequestTrackedFilter(
        &self,
        pfilter: windows_core::Ref<'_, ISyncFilter>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFilterTrackingSyncChangeBuilder_Impl for WindowsSyncContractMock_Impl {
    fn AddFilterChange(
        &self,
        dwfilterkey: u32,
        pfilterchange: *const SYNC_FILTER_CHANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllChangeUnitsPresentFlag(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IForgottenKnowledge_Impl for WindowsSyncContractMock_Impl {
    fn ForgetToVersion(
        &self,
        pknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pversion: *const SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncKnowledge_Impl for WindowsSyncContractMock_Impl {
    fn GetOwnerReplicaId(
        &self,
        pbreplicaid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Serialize(
        &self,
        fserializereplicakeymap: windows_core::BOOL,
        pbknowledge: *mut u8,
        pcbknowledge: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLocalTickCount(&self, ulltickcount: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainsChange(
        &self,
        pbversionownerreplicaid: *const u8,
        pgiditemid: *const u8,
        psyncversion: *const SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainsChangeUnit(
        &self,
        pbversionownerreplicaid: *const u8,
        pbitemid: *const u8,
        pbchangeunitid: *const u8,
        psyncversion: *const SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeVector(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReplicaKeyMap(&self) -> windows_core::Result<IReplicaKeyMap> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn ConvertVersion(
        &self,
        pknowledgein: windows_core::Ref<'_, ISyncKnowledge>,
        pbcurrentownerid: *const u8,
        pversionin: *const SYNC_VERSION,
        pbnewownerid: *mut u8,
        pcbidsize: *mut u32,
        pversionout: *mut SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MapRemoteToLocal(
        &self,
        premoteknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn Union(&self, pknowledge: windows_core::Ref<'_, ISyncKnowledge>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProjectOntoItem(&self, pbitemid: *const u8) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn ProjectOntoChangeUnit(
        &self,
        pbitemid: *const u8,
        pbchangeunitid: *const u8,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn ProjectOntoRange(
        &self,
        psrngsyncrange: *const SYNC_RANGE,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn ExcludeItem(&self, pbitemid: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExcludeChangeUnit(
        &self,
        pbitemid: *const u8,
        pbchangeunitid: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainsKnowledge(
        &self,
        pknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindMinTickCountForReplica(
        &self,
        pbreplicaid: *const u8,
        pullreplicatickcount: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRangeExceptions(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSingleItemExceptions(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeUnitExceptions(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindClockVectorForItem(
        &self,
        pbitemid: *const u8,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindClockVectorForChangeUnit(
        &self,
        pbitemid: *const u8,
        pbchangeunitid: *const u8,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersion(&self, pdwversion: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IKnowledgeSyncProvider_Impl for WindowsSyncContractMock_Impl {
    fn BeginSession(
        &self,
        role: SYNC_PROVIDER_ROLE,
        psessionstate: windows_core::Ref<'_, ISyncSessionState>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSyncBatchParameters(
        &self,
        ppsyncknowledge: windows_core::OutRef<'_, ISyncKnowledge>,
        pdwrequestedbatchsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeBatch(
        &self,
        dwbatchsize: u32,
        psyncknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        ppsyncchangebatch: windows_core::OutRef<'_, ISyncChangeBatch>,
        ppunkdataretriever: windows_core::OutRef<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFullEnumerationChangeBatch(
        &self,
        dwbatchsize: u32,
        pblowerenumerationbound: *const u8,
        psyncknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        ppsyncchangebatch: windows_core::OutRef<'_, ISyncFullEnumerationChangeBatch>,
        ppunkdataretriever: windows_core::OutRef<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessChangeBatch(
        &self,
        resolutionpolicy: CONFLICT_RESOLUTION_POLICY,
        psourcechangebatch: windows_core::Ref<'_, ISyncChangeBatch>,
        punkdataretriever: windows_core::Ref<'_, windows_core::IUnknown>,
        pcallback: windows_core::Ref<'_, ISyncCallback>,
        psyncsessionstatistics: *mut SYNC_SESSION_STATISTICS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessFullEnumerationChangeBatch(
        &self,
        resolutionpolicy: CONFLICT_RESOLUTION_POLICY,
        psourcechangebatch: windows_core::Ref<'_, ISyncFullEnumerationChangeBatch>,
        punkdataretriever: windows_core::Ref<'_, windows_core::IUnknown>,
        pcallback: windows_core::Ref<'_, ISyncCallback>,
        psyncsessionstatistics: *mut SYNC_SESSION_STATISTICS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndSession(
        &self,
        psessionstate: windows_core::Ref<'_, ISyncSessionState>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncProvider_Impl for WindowsSyncContractMock_Impl {
    fn GetIdParameters(&self, pidparameters: *mut ID_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ILoadChangeContext_Impl for WindowsSyncContractMock_Impl {
    fn GetSyncChange(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn SetRecoverableErrorOnChange(
        &self,
        hrerror: windows_core::HRESULT,
        perrordata: windows_core::Ref<'_, IRecoverableErrorData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRecoverableErrorOnChangeUnit(
        &self,
        hrerror: windows_core::HRESULT,
        pchangeunit: windows_core::Ref<'_, ISyncChangeUnit>,
        perrordata: windows_core::Ref<'_, IRecoverableErrorData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProviderConverter_Impl for WindowsSyncContractMock_Impl {
    fn Initialize(
        &self,
        pisyncprovider: windows_core::Ref<'_, ISyncProvider>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRangeException_Impl for WindowsSyncContractMock_Impl {
    fn GetClosedRangeStart(
        &self,
        pbclosedrangestart: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClosedRangeEnd(
        &self,
        pbclosedrangeend: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClockVector(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRecoverableError_Impl for WindowsSyncContractMock_Impl {
    fn GetStage(&self, pstage: *mut SYNC_PROGRESS_STAGE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProvider(&self, pproviderrole: *mut SYNC_PROVIDER_ROLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeWithRecoverableError(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn GetRecoverableErrorDataForChange(
        &self,
        phrerror: *mut windows_core::HRESULT,
        pperrordata: windows_core::OutRef<'_, IRecoverableErrorData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecoverableErrorDataForChangeUnit(
        &self,
        pchangeunit: windows_core::Ref<'_, ISyncChangeUnit>,
        phrerror: *mut windows_core::HRESULT,
        pperrordata: windows_core::OutRef<'_, IRecoverableErrorData>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRecoverableErrorData_Impl for WindowsSyncContractMock_Impl {
    fn Initialize(
        &self,
        pcszitemdisplayname: &windows_core::PCWSTR,
        pcszerrordescription: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItemDisplayName(
        &self,
        pszitemdisplayname: &windows_core::PCWSTR,
        pcchitemdisplayname: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetErrorDescription(
        &self,
        pszerrordescription: &windows_core::PCWSTR,
        pccherrordescription: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRegisteredSyncProvider_Impl for WindowsSyncContractMock_Impl {
    fn Init(
        &self,
        pguidinstanceid: *const windows_core::GUID,
        pguidcontenttype: *const windows_core::GUID,
        pcontextpropertystore: windows_core::Ref<
            '_,
            windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInstanceId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IReplicaKeyMap_Impl for WindowsSyncContractMock_Impl {
    fn LookupReplicaKey(
        &self,
        pbreplicaid: *const u8,
        pdwreplicakey: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LookupReplicaId(
        &self,
        dwreplicakey: u32,
        pbreplicaid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Serialize(
        &self,
        pbreplicakeymap: *mut u8,
        pcbreplicakeymap: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRequestFilteredSync_Impl for WindowsSyncContractMock_Impl {
    fn SpecifyFilter(
        &self,
        pcallback: windows_core::Ref<'_, IFilterRequestCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISingleItemException_Impl for WindowsSyncContractMock_Impl {
    fn GetItemId(&self, pbitemid: *mut u8, pcbidsize: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClockVector(
        &self,
        riid: *const windows_core::GUID,
        ppunk: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISupportFilteredSync_Impl for WindowsSyncContractMock_Impl {
    fn AddFilter(
        &self,
        pfilter: windows_core::Ref<'_, windows_core::IUnknown>,
        filteringtype: FILTERING_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISupportLastWriteTime_Impl for WindowsSyncContractMock_Impl {
    fn GetItemChangeTime(
        &self,
        pbitemid: *const u8,
        pulltimestamp: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeUnitChangeTime(
        &self,
        pbitemid: *const u8,
        pbchangeunitid: *const u8,
        pulltimestamp: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncCallback_Impl for WindowsSyncContractMock_Impl {
    fn OnProgress(
        &self,
        provider: SYNC_PROVIDER_ROLE,
        syncstage: SYNC_PROGRESS_STAGE,
        dwcompletedwork: u32,
        dwtotalwork: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChange(
        &self,
        psyncchange: windows_core::Ref<'_, ISyncChange>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnConflict(
        &self,
        pconflict: windows_core::Ref<'_, IChangeConflict>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFullEnumerationNeeded(
        &self,
        pfullenumerationaction: *mut SYNC_FULL_ENUMERATION_ACTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnRecoverableError(
        &self,
        precoverableerror: windows_core::Ref<'_, IRecoverableError>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncCallback2_Impl for WindowsSyncContractMock_Impl {
    fn OnChangeApplied(
        &self,
        dwchangesapplied: u32,
        dwchangesfailed: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChangeFailed(
        &self,
        dwchangesapplied: u32,
        dwchangesfailed: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncChange_Impl for WindowsSyncContractMock_Impl {
    fn GetOwnerReplicaId(
        &self,
        pbreplicaid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRootItemId(
        &self,
        pbrootitemid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeVersion(
        &self,
        pbcurrentreplicaid: *const u8,
        pversion: *mut SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCreationVersion(
        &self,
        pbcurrentreplicaid: *const u8,
        pversion: *mut SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWorkEstimate(&self, pdwwork: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeUnits(&self) -> windows_core::Result<IEnumSyncChangeUnits> {
        self.not_implemented()
    }
    fn GetMadeWithKnowledge(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedKnowledge(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn SetWorkEstimate(&self, dwwork: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncChangeBatch_Impl for WindowsSyncContractMock_Impl {
    fn BeginUnorderedGroup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndUnorderedGroup(
        &self,
        pmadewithknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        fallchangesforknowledge: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddLoggedConflict(
        &self,
        pbownerreplicaid: *const u8,
        pbitemid: *const u8,
        pchangeversion: *const SYNC_VERSION,
        pcreationversion: *const SYNC_VERSION,
        dwflags: u32,
        dwworkforchange: u32,
        pconflictknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<ISyncChangeBuilder> {
        self.not_implemented()
    }
}

impl ISyncChangeBatchBase_Impl for WindowsSyncContractMock_Impl {
    fn GetChangeEnumerator(&self) -> windows_core::Result<IEnumSyncChanges> {
        self.not_implemented()
    }
    fn GetIsLastBatch(&self, pflastbatch: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWorkEstimateForBatch(&self, pdwworkforbatch: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRemainingWorkEstimateForSession(
        &self,
        pdwremainingworkforsession: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginOrderedGroup(&self, pblowerbound: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndOrderedGroup(
        &self,
        pbupperbound: *const u8,
        pmadewithknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddItemMetadataToGroup(
        &self,
        pbownerreplicaid: *const u8,
        pbitemid: *const u8,
        pchangeversion: *const SYNC_VERSION,
        pcreationversion: *const SYNC_VERSION,
        dwflags: u32,
        dwworkforchange: u32,
    ) -> windows_core::Result<ISyncChangeBuilder> {
        self.not_implemented()
    }
    fn GetLearnedKnowledge(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetPrerequisiteKnowledge(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetSourceForgottenKnowledge(&self) -> windows_core::Result<IForgottenKnowledge> {
        self.not_implemented()
    }
    fn SetLastBatch(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWorkEstimateForBatch(&self, dwworkforbatch: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRemainingWorkEstimateForSession(
        &self,
        dwremainingworkforsession: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Serialize(
        &self,
        pbchangebatch: *mut u8,
        pcbchangebatch: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncChangeBatch2_Impl for WindowsSyncContractMock_Impl {
    fn AddMergeTombstoneMetadataToGroup(
        &self,
        pbownerreplicaid: *const u8,
        pbwinneritemid: *const u8,
        pbitemid: *const u8,
        pchangeversion: *const SYNC_VERSION,
        pcreationversion: *const SYNC_VERSION,
        dwworkforchange: u32,
    ) -> windows_core::Result<ISyncChangeBuilder> {
        self.not_implemented()
    }
    fn AddMergeTombstoneLoggedConflict(
        &self,
        pbownerreplicaid: *const u8,
        pbwinneritemid: *const u8,
        pbitemid: *const u8,
        pchangeversion: *const SYNC_VERSION,
        pcreationversion: *const SYNC_VERSION,
        dwworkforchange: u32,
        pconflictknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<ISyncChangeBuilder> {
        self.not_implemented()
    }
}

impl ISyncChangeBatchAdvanced_Impl for WindowsSyncContractMock_Impl {
    fn GetFilterInfo(&self) -> windows_core::Result<ISyncFilterInfo> {
        self.not_implemented()
    }
    fn ConvertFullEnumerationChangeBatchToRegularChangeBatch(
        &self,
    ) -> windows_core::Result<ISyncChangeBatch> {
        self.not_implemented()
    }
    fn GetUpperBoundItemId(
        &self,
        pbitemid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBatchLevelKnowledgeShouldBeApplied(
        &self,
        pfbatchknowledgeshouldbeapplied: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncChangeBatchBase2_Impl for WindowsSyncContractMock_Impl {
    fn SerializeWithOptions(
        &self,
        targetformatversion: SYNC_SERIALIZATION_VERSION,
        dwflags: u32,
        pbbuffer: *mut u8,
        pdwserializedsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncChangeBatchWithFilterKeyMap_Impl for WindowsSyncContractMock_Impl {
    fn GetFilterKeyMap(&self) -> windows_core::Result<IFilterKeyMap> {
        self.not_implemented()
    }
    fn SetFilterKeyMap(
        &self,
        pifilterkeymap: windows_core::Ref<'_, IFilterKeyMap>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFilterForgottenKnowledge(
        &self,
        dwfilterkey: u32,
        pfilterforgottenknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilteredReplicaLearnedKnowledge(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedFilterForgottenKnowledge(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
        dwfilterkey: u32,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetFilteredReplicaLearnedForgottenKnowledge(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetFilteredReplicaLearnedForgottenKnowledgeAfterRecoveryComplete(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedFilterForgottenKnowledgeAfterRecoveryComplete(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
        dwfilterkey: u32,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
}

impl ISyncChangeBatchWithPrerequisite_Impl for WindowsSyncContractMock_Impl {
    fn SetPrerequisiteKnowledge(
        &self,
        pprerequisiteknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLearnedKnowledgeWithPrerequisite(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedForgottenKnowledge(&self) -> windows_core::Result<IForgottenKnowledge> {
        self.not_implemented()
    }
}

impl ISyncChangeBuilder_Impl for WindowsSyncContractMock_Impl {
    fn AddChangeUnitMetadata(
        &self,
        pbchangeunitid: *const u8,
        pchangeunitversion: *const SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncChangeUnit_Impl for WindowsSyncContractMock_Impl {
    fn GetItemChange(&self) -> windows_core::Result<ISyncChange> {
        self.not_implemented()
    }
    fn GetChangeUnitId(
        &self,
        pbchangeunitid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChangeUnitVersion(
        &self,
        pbcurrentreplicaid: *const u8,
        pversion: *mut SYNC_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncChangeWithFilterKeyMap_Impl for WindowsSyncContractMock_Impl {
    fn GetFilterCount(&self, pdwfiltercount: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilterChange(
        &self,
        dwfilterkey: u32,
        pfilterchange: *mut SYNC_FILTER_CHANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllChangeUnitsPresentFlag(
        &self,
        pfallchangeunitspresent: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilterForgottenKnowledge(
        &self,
        dwfilterkey: u32,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetFilteredReplicaLearnedKnowledge(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedFilterForgottenKnowledge(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
        dwfilterkey: u32,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetFilteredReplicaLearnedForgottenKnowledge(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetFilteredReplicaLearnedForgottenKnowledgeAfterRecoveryComplete(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedFilterForgottenKnowledgeAfterRecoveryComplete(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pnewmoveins: windows_core::Ref<'_, IEnumItemIds>,
        dwfilterkey: u32,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
}

impl ISyncChangeWithPrerequisite_Impl for WindowsSyncContractMock_Impl {
    fn GetPrerequisiteKnowledge(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedKnowledgeWithPrerequisite(
        &self,
        pdestinationknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
}

impl ISyncConstraintCallback_Impl for WindowsSyncContractMock_Impl {
    fn OnConstraintConflict(
        &self,
        pconflict: windows_core::Ref<'_, IConstraintConflict>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncDataConverter_Impl for WindowsSyncContractMock_Impl {
    fn ConvertDataRetrieverFromProviderFormat(
        &self,
        punkdataretrieverin: windows_core::Ref<'_, windows_core::IUnknown>,
        penumsyncchanges: windows_core::Ref<'_, IEnumSyncChanges>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ConvertDataRetrieverToProviderFormat(
        &self,
        punkdataretrieverin: windows_core::Ref<'_, windows_core::IUnknown>,
        penumsyncchanges: windows_core::Ref<'_, IEnumSyncChanges>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ConvertDataFromProviderFormat(
        &self,
        pdatacontext: windows_core::Ref<'_, ILoadChangeContext>,
        punkdatain: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ConvertDataToProviderFormat(
        &self,
        pdatacontext: windows_core::Ref<'_, ILoadChangeContext>,
        punkdataout: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISyncFilter_Impl for WindowsSyncContractMock_Impl {
    fn IsIdentical(
        &self,
        psyncfilter: windows_core::Ref<'_, ISyncFilter>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Serialize(
        &self,
        pbsyncfilter: *mut u8,
        pcbsyncfilter: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncFilterDeserializer_Impl for WindowsSyncContractMock_Impl {
    fn DeserializeSyncFilter(
        &self,
        pbsyncfilter: *const u8,
        dwcbsyncfilter: u32,
    ) -> windows_core::Result<ISyncFilter> {
        self.not_implemented()
    }
}

impl ISyncFilterInfo2_Impl for WindowsSyncContractMock_Impl {
    fn GetFlags(&self, pdwflags: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncFullEnumerationChange_Impl for WindowsSyncContractMock_Impl {
    fn GetLearnedKnowledgeAfterRecoveryComplete(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetLearnedForgottenKnowledge(&self) -> windows_core::Result<IForgottenKnowledge> {
        self.not_implemented()
    }
}

impl ISyncFullEnumerationChangeBatch_Impl for WindowsSyncContractMock_Impl {
    fn GetLearnedKnowledgeAfterRecoveryComplete(&self) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn GetClosedLowerBoundItemId(
        &self,
        pbclosedlowerbounditemid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClosedUpperBoundItemId(
        &self,
        pbclosedupperbounditemid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncFullEnumerationChangeBatch2_Impl for WindowsSyncContractMock_Impl {
    fn AddMergeTombstoneMetadataToGroup(
        &self,
        pbownerreplicaid: *const u8,
        pbwinneritemid: *const u8,
        pbitemid: *const u8,
        pchangeversion: *const SYNC_VERSION,
        pcreationversion: *const SYNC_VERSION,
        dwworkforchange: u32,
    ) -> windows_core::Result<ISyncChangeBuilder> {
        self.not_implemented()
    }
}

impl ISyncKnowledge2_Impl for WindowsSyncContractMock_Impl {
    fn GetIdParameters(&self, pidparameters: *mut ID_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProjectOntoColumnSet(
        &self,
        ppcolumns: *const *const u8,
        count: u32,
    ) -> windows_core::Result<ISyncKnowledge2> {
        self.not_implemented()
    }
    fn SerializeWithOptions(
        &self,
        targetformatversion: SYNC_SERIALIZATION_VERSION,
        dwflags: u32,
        pbbuffer: *mut u8,
        pdwserializedsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLowestUncontainedId(
        &self,
        pisyncknowledge: windows_core::Ref<'_, ISyncKnowledge2>,
        pbitemid: *mut u8,
        pcbitemidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInspector(
        &self,
        riid: *const windows_core::GUID,
        ppiinspector: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinimumSupportedVersion(
        &self,
        pversion: *mut SYNC_SERIALIZATION_VERSION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatistics(&self, which: SYNC_STATISTICS, pvalue: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainsKnowledgeForItem(
        &self,
        pknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pbitemid: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainsKnowledgeForChangeUnit(
        &self,
        pknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        pbitemid: *const u8,
        pbchangeunitid: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProjectOntoKnowledgeWithPrerequisite(
        &self,
        pprerequisiteknowledge: windows_core::Ref<'_, ISyncKnowledge>,
        ptemplateknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn Complement(
        &self,
        psyncknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<ISyncKnowledge> {
        self.not_implemented()
    }
    fn IntersectsWithKnowledge(
        &self,
        psyncknowledge: windows_core::Ref<'_, ISyncKnowledge>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKnowledgeCookie(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn CompareToKnowledgeCookie(
        &self,
        pknowledgecookie: windows_core::Ref<'_, windows_core::IUnknown>,
        presult: *mut KNOWLEDGE_COOKIE_COMPARISON_RESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncMergeTombstoneChange_Impl for WindowsSyncContractMock_Impl {
    fn GetWinnerItemId(
        &self,
        pbwinneritemid: *mut u8,
        pcbidsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncProviderConfigUI_Impl for WindowsSyncContractMock_Impl {
    fn Init(
        &self,
        pguidinstanceid: *const windows_core::GUID,
        pguidcontenttype: *const windows_core::GUID,
        pconfigurationproperties: windows_core::Ref<
            '_,
            windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRegisteredProperties(
        &self,
    ) -> windows_core::Result<windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore> {
        self.not_implemented()
    }
    fn CreateAndRegisterNewSyncProvider(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<ISyncProviderInfo> {
        self.not_implemented()
    }
    fn ModifySyncProvider(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        punkcontext: windows_core::Ref<'_, windows_core::IUnknown>,
        pproviderinfo: windows_core::Ref<'_, ISyncProviderInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncProviderConfigUIInfo_Impl for WindowsSyncContractMock_Impl {
    fn GetSyncProviderConfigUI(
        &self,
        dwclscontext: u32,
    ) -> windows_core::Result<ISyncProviderConfigUI> {
        self.not_implemented()
    }
}

impl IPropertyStore_Impl for WindowsSyncContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(
        &self,
        iprop: u32,
        pkey: *mut windows::Win32::Foundation::PROPERTYKEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(
        &self,
        key: *const windows::Win32::Foundation::PROPERTYKEY,
    ) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::PROPVARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        key: *const windows::Win32::Foundation::PROPERTYKEY,
        propvar: *const windows::Win32::System::Com::StructuredStorage::PROPVARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncProviderInfo_Impl for WindowsSyncContractMock_Impl {
    fn GetSyncProvider(&self, dwclscontext: u32) -> windows_core::Result<IRegisteredSyncProvider> {
        self.not_implemented()
    }
}

impl ISyncProviderRegistration_Impl for WindowsSyncContractMock_Impl {
    fn CreateSyncProviderConfigUIRegistrationInstance(
        &self,
        pconfiguiconfig: *const SyncProviderConfigUIConfiguration,
    ) -> windows_core::Result<ISyncProviderConfigUIInfo> {
        self.not_implemented()
    }
    fn UnregisterSyncProviderConfigUI(
        &self,
        pguidinstanceid: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateSyncProviderConfigUIs(
        &self,
        pguidcontenttype: *const windows_core::GUID,
        dwsupportedarchitecture: u32,
    ) -> windows_core::Result<IEnumSyncProviderConfigUIInfos> {
        self.not_implemented()
    }
    fn CreateSyncProviderRegistrationInstance(
        &self,
        pproviderconfiguration: *const SyncProviderConfiguration,
    ) -> windows_core::Result<ISyncProviderInfo> {
        self.not_implemented()
    }
    fn UnregisterSyncProvider(
        &self,
        pguidinstanceid: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSyncProviderConfigUIInfoforProvider(
        &self,
        pguidproviderinstanceid: *const windows_core::GUID,
    ) -> windows_core::Result<ISyncProviderConfigUIInfo> {
        self.not_implemented()
    }
    fn EnumerateSyncProviders(
        &self,
        pguidcontenttype: *const windows_core::GUID,
        dwstateflagstofiltermask: u32,
        dwstateflagstofilter: u32,
        refproviderclsid: *const windows_core::GUID,
        dwsupportedarchitecture: u32,
    ) -> windows_core::Result<IEnumSyncProviderInfos> {
        self.not_implemented()
    }
    fn GetSyncProviderInfo(
        &self,
        pguidinstanceid: *const windows_core::GUID,
    ) -> windows_core::Result<ISyncProviderInfo> {
        self.not_implemented()
    }
    fn GetSyncProviderFromInstanceId(
        &self,
        pguidinstanceid: *const windows_core::GUID,
        dwclscontext: u32,
    ) -> windows_core::Result<IRegisteredSyncProvider> {
        self.not_implemented()
    }
    fn GetSyncProviderConfigUIInfo(
        &self,
        pguidinstanceid: *const windows_core::GUID,
    ) -> windows_core::Result<ISyncProviderConfigUIInfo> {
        self.not_implemented()
    }
    fn GetSyncProviderConfigUIFromInstanceId(
        &self,
        pguidinstanceid: *const windows_core::GUID,
        dwclscontext: u32,
    ) -> windows_core::Result<ISyncProviderConfigUI> {
        self.not_implemented()
    }
    fn GetSyncProviderState(
        &self,
        pguidinstanceid: *const windows_core::GUID,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSyncProviderState(
        &self,
        pguidinstanceid: *const windows_core::GUID,
        dwstateflagsmask: u32,
        dwstateflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegisterForEvent(
        &self,
        phevent: *mut windows::Win32::Foundation::HANDLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RevokeEvent(&self, hevent: windows::Win32::Foundation::HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChange(
        &self,
        hevent: windows::Win32::Foundation::HANDLE,
    ) -> windows_core::Result<ISyncRegistrationChange> {
        self.not_implemented()
    }
}

impl ISyncRegistrationChange_Impl for WindowsSyncContractMock_Impl {
    fn GetEvent(&self) -> windows_core::Result<SYNC_REGISTRATION_EVENT> {
        self.not_implemented()
    }
    fn GetInstanceId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl ISyncSessionExtendedErrorInfo_Impl for WindowsSyncContractMock_Impl {
    fn GetSyncProviderWithError(&self) -> windows_core::Result<ISyncProvider> {
        self.not_implemented()
    }
}

impl ISyncSessionState_Impl for WindowsSyncContractMock_Impl {
    fn IsCanceled(&self, pfiscanceled: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInfoForChangeApplication(
        &self,
        pbchangeapplierinfo: *mut u8,
        pcbchangeapplierinfo: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadInfoFromChangeApplication(
        &self,
        pbchangeapplierinfo: *const u8,
        cbchangeapplierinfo: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetForgottenKnowledgeRecoveryRangeStart(
        &self,
        pbrangestart: *mut u8,
        pcbrangestart: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetForgottenKnowledgeRecoveryRangeEnd(
        &self,
        pbrangeend: *mut u8,
        pcbrangeend: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetForgottenKnowledgeRecoveryRange(
        &self,
        prange: *const SYNC_RANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnProgress(
        &self,
        provider: SYNC_PROVIDER_ROLE,
        syncstage: SYNC_PROGRESS_STAGE,
        dwcompletedwork: u32,
        dwtotalwork: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISyncSessionState2_Impl for WindowsSyncContractMock_Impl {
    fn SetProviderWithError(&self, fself: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSessionErrorStatus(
        &self,
        phrsessionerror: *mut windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISynchronousDataRetriever_Impl for WindowsSyncContractMock_Impl {
    fn GetIdParameters(&self, pidparameters: *mut ID_PARAMETERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadChangeData(
        &self,
        ploadchangecontext: windows_core::Ref<'_, ILoadChangeContext>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

#[test]
fn windows_sync_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(WindowsSyncContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAsynchronousDataRetriever>();
            let _ = (interface.vtable().GetIdParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevokeCallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadChangeData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IChangeConflict>();
            let _ = (interface.vtable().GetDestinationProviderConflictingChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSourceProviderConflictingChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDestinationProviderConflictingData)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSourceProviderConflictingData)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResolveActionForChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetResolveActionForChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResolveActionForChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetResolveActionForChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IChangeUnitException>();
            let _ = (interface.vtable().GetItemId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChangeUnitId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClockVector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IChangeUnitListFilterInfo>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetChangeUnitIdCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChangeUnitId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncFilterInfo>();
            let _ = (interface.vtable().Serialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IClockVector>();
            let _ = (interface.vtable().GetClockVectorElements)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClockVectorElementCount)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IClockVectorElement>();
            let _ = (interface.vtable().GetReplicaKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTickCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICombinedFilterInfo>();
            let _ = (interface.vtable().GetFilterCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFilterInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFilterCombinationType)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IConstraintConflict>();
            let _ = (interface.vtable().GetDestinationProviderConflictingChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSourceProviderConflictingChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDestinationProviderOriginalChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDestinationProviderConflictingData)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSourceProviderConflictingData)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDestinationProviderOriginalData)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConstraintResolveActionForChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetConstraintResolveActionForChange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConstraintResolveActionForChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetConstraintResolveActionForChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConstraintConflictReason)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsTemporary)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IConstructReplicaKeyMap>();
            let _ = (interface.vtable().FindOrAddReplica)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICoreFragment>();
            let _ = (interface.vtable().NextColumn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NextRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetColumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRangeCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICoreFragmentInspector>();
            let _ = (interface.vtable().NextCoreFragments)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICustomFilterInfo>();
            let _ = (interface.vtable().GetSyncFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataRetrieverCallback>();
            let _ =
                (interface.vtable().LoadChangeDataComplete)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().LoadChangeDataError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumChangeUnitExceptions>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumClockVector>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumFeedClockVector>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumItemIds>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnumRangeExceptions>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSingleItemExceptions>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSyncChangeUnits>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSyncChanges>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSyncProviderConfigUIInfos>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSyncProviderInfos>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFeedClockVector>();
            let _ = (interface.vtable().GetUpdateCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsNoConflictsSpecified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFeedClockVectorElement>();
            let _ = (interface.vtable().GetSyncTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterKeyMap>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Serialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFilterRequestCallback>();
            let _ = (interface.vtable().RequestFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFilterTrackingProvider>();
            let _ =
                (interface.vtable().SpecifyTrackedFilters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTrackedFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterTrackingRequestCallback>();
            let _ =
                (interface.vtable().RequestTrackedFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFilterTrackingSyncChangeBuilder>();
            let _ = (interface.vtable().AddFilterChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAllChangeUnitsPresentFlag)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IForgottenKnowledge>();
            let _ = (interface.vtable().ForgetToVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncKnowledge>();
            let _ = (interface.vtable().GetOwnerReplicaId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Serialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLocalTickCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContainsChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ContainsChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScopeVector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReplicaKeyMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MapRemoteToLocal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Union)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProjectOntoItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProjectOntoChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProjectOntoRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExcludeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExcludeChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ContainsKnowledge)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindMinTickCountForReplica)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRangeExceptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSingleItemExceptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChangeUnitExceptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindClockVectorForItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindClockVectorForChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IKnowledgeSyncProvider>();
            let _ = (interface.vtable().BeginSession)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSyncBatchParameters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChangeBatch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFullEnumerationChangeBatch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProcessChangeBatch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProcessFullEnumerationChangeBatch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndSession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncProvider>();
            let _ = (interface.vtable().GetIdParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILoadChangeContext>();
            let _ = (interface.vtable().GetSyncChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRecoverableErrorOnChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRecoverableErrorOnChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IProviderConverter>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRangeException>();
            let _ = (interface.vtable().GetClosedRangeStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClosedRangeEnd)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClockVector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRecoverableError>();
            let _ = (interface.vtable().GetStage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChangeWithRecoverableError)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRecoverableErrorDataForChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRecoverableErrorDataForChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRecoverableErrorData>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetItemDisplayName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetErrorDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRegisteredSyncProvider>();
            let _ = (interface.vtable().Init)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInstanceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IReplicaKeyMap>();
            let _ = (interface.vtable().LookupReplicaKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LookupReplicaId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Serialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRequestFilteredSync>();
            let _ = (interface.vtable().SpecifyFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISingleItemException>();
            let _ = (interface.vtable().GetItemId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClockVector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISupportFilteredSync>();
            let _ = (interface.vtable().AddFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISupportLastWriteTime>();
            let _ = (interface.vtable().GetItemChangeTime)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChangeUnitChangeTime)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncCallback>();
            let _ = (interface.vtable().OnProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnConflict)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnFullEnumerationNeeded)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnRecoverableError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncCallback2>();
            let _ = (interface.vtable().OnChangeApplied)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnChangeFailed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChange>();
            let _ = (interface.vtable().GetOwnerReplicaId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRootItemId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChangeVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCreationVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWorkEstimate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChangeUnits)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMadeWithKnowledge)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetLearnedKnowledge)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWorkEstimate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncChangeBatch>();
            let _ = (interface.vtable().BeginUnorderedGroup)(interface.as_raw());
            let _ = (interface.vtable().EndUnorderedGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddLoggedConflict)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeBatchBase>();
            let _ =
                (interface.vtable().GetChangeEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsLastBatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWorkEstimateForBatch)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRemainingWorkEstimateForSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginOrderedGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndOrderedGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddItemMetadataToGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetLearnedKnowledge)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrerequisiteKnowledge)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSourceForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLastBatch)(interface.as_raw());
            let _ = (interface.vtable().SetWorkEstimateForBatch)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRemainingWorkEstimateForSession)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Serialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeBatch2>();
            let _ = (interface.vtable().AddMergeTombstoneMetadataToGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddMergeTombstoneLoggedConflict)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeBatchAdvanced>();
            let _ = (interface.vtable().GetFilterInfo)(interface.as_raw(), Default::default());
            let _ = (interface
                .vtable()
                .ConvertFullEnumerationChangeBatchToRegularChangeBatch)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetUpperBoundItemId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBatchLevelKnowledgeShouldBeApplied)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeBatchBase2>();
            let _ = (interface.vtable().SerializeWithOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeBatchWithFilterKeyMap>();
            let _ = (interface.vtable().GetFilterKeyMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilterKeyMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilterForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFilteredReplicaLearnedKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLearnedFilterForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .GetFilteredReplicaLearnedForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .GetFilteredReplicaLearnedForgottenKnowledgeAfterRecoveryComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .GetLearnedFilterForgottenKnowledgeAfterRecoveryComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeBatchWithPrerequisite>();
            let _ = (interface.vtable().SetPrerequisiteKnowledge)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLearnedKnowledgeWithPrerequisite)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLearnedForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeBuilder>();
            let _ = (interface.vtable().AddChangeUnitMetadata)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeUnit>();
            let _ = (interface.vtable().GetItemChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChangeUnitId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChangeUnitVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeWithFilterKeyMap>();
            let _ = (interface.vtable().GetFilterCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFilterChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAllChangeUnitsPresentFlag)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFilterForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFilteredReplicaLearnedKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLearnedFilterForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .GetFilteredReplicaLearnedForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .GetFilteredReplicaLearnedForgottenKnowledgeAfterRecoveryComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .GetLearnedFilterForgottenKnowledgeAfterRecoveryComplete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncChangeWithPrerequisite>();
            let _ = (interface.vtable().GetPrerequisiteKnowledge)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLearnedKnowledgeWithPrerequisite)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncConstraintCallback>();
            let _ =
                (interface.vtable().OnConstraintConflict)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncDataConverter>();
            let _ = (interface.vtable().ConvertDataRetrieverFromProviderFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConvertDataRetrieverToProviderFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConvertDataFromProviderFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConvertDataToProviderFormat)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncFilter>();
            let _ = (interface.vtable().IsIdentical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Serialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncFilterDeserializer>();
            let _ = (interface.vtable().DeserializeSyncFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncFilterInfo2>();
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncFullEnumerationChange>();
            let _ = (interface.vtable().GetLearnedKnowledgeAfterRecoveryComplete)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLearnedForgottenKnowledge)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncFullEnumerationChangeBatch>();
            let _ = (interface.vtable().GetLearnedKnowledgeAfterRecoveryComplete)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClosedLowerBoundItemId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClosedUpperBoundItemId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncFullEnumerationChangeBatch2>();
            let _ = (interface.vtable().AddMergeTombstoneMetadataToGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncKnowledge2>();
            let _ = (interface.vtable().GetIdParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProjectOntoColumnSet)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SerializeWithOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLowestUncontainedId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInspector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMinimumSupportedVersion)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatistics)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ContainsKnowledgeForItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ContainsKnowledgeForChangeUnit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProjectOntoKnowledgeWithPrerequisite)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Complement)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IntersectsWithKnowledge)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetKnowledgeCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompareToKnowledgeCookie)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncMergeTombstoneChange>();
            let _ = (interface.vtable().GetWinnerItemId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncProviderConfigUI>();
            let _ = (interface.vtable().Init)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRegisteredProperties)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateAndRegisterNewSyncProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ModifySyncProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncProviderConfigUIInfo>();
            let _ = (interface.vtable().GetSyncProviderConfigUI)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPropertyStore>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISyncProviderInfo>();
            let _ = (interface.vtable().GetSyncProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncProviderRegistration>();
            let _ = (interface
                .vtable()
                .CreateSyncProviderConfigUIRegistrationInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnregisterSyncProviderConfigUI)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumerateSyncProviderConfigUIs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSyncProviderRegistrationInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().UnregisterSyncProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSyncProviderConfigUIInfoforProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumerateSyncProviders)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSyncProviderInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSyncProviderFromInstanceId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSyncProviderConfigUIInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSyncProviderConfigUIFromInstanceId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSyncProviderState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSyncProviderState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RegisterForEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevokeEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncRegistrationChange>();
            let _ = (interface.vtable().GetEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInstanceId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISyncSessionExtendedErrorInfo>();
            let _ = (interface.vtable().GetSyncProviderWithError)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncSessionState>();
            let _ = (interface.vtable().IsCanceled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInfoForChangeApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadInfoFromChangeApplication)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetForgottenKnowledgeRecoveryRangeStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetForgottenKnowledgeRecoveryRangeEnd)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetForgottenKnowledgeRecoveryRange)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().OnProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISyncSessionState2>();
            let _ =
                (interface.vtable().SetProviderWithError)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSessionErrorStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISynchronousDataRetriever>();
            let _ = (interface.vtable().GetIdParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadChangeData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        298,
        "every cataloged Windows.Win32.System.WindowsSync COM method and required base vtable slot was dispatched"
    );
}
