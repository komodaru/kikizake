#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::DistributedTransactionCoordinator::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IDtcLuConfigure,
    IDtcLuRecoveryFactory,
    IDtcLuRecoveryInitiatedByDtc,
    IDtcLuRecoveryInitiatedByDtcStatusWork,
    IDtcLuRecoveryInitiatedByDtcTransWork,
    IDtcLuRecoveryInitiatedByLu,
    IDtcLuRecoveryInitiatedByLuWork,
    IDtcLuRmEnlistment,
    IDtcLuRmEnlistmentFactory,
    IDtcLuRmEnlistmentSink,
    IDtcLuSubordinateDtc,
    IDtcLuSubordinateDtcFactory,
    IDtcLuSubordinateDtcSink,
    IDtcNetworkAccessConfig,
    IDtcNetworkAccessConfig2,
    IDtcNetworkAccessConfig3,
    IDtcToXaHelper,
    IDtcToXaHelperFactory,
    IDtcToXaHelperSinglePipe,
    IDtcToXaMapper,
    IGetDispenser,
    IKernelTransaction,
    ILastResourceManager,
    IPrepareInfo,
    IPrepareInfo2,
    IRMHelper,
    IResourceManager,
    IResourceManager2,
    IResourceManagerFactory,
    IResourceManagerFactory2,
    IResourceManagerRejoinable,
    IResourceManagerSink,
    ITipHelper,
    ITipPullSink,
    ITipTransaction,
    ITmNodeName,
    ITransaction,
    ITransaction2,
    ITransactionCloner,
    ITransactionDispenser,
    ITransactionEnlistmentAsync,
    ITransactionExport,
    ITransactionExportFactory,
    ITransactionImport,
    ITransactionImportWhereabouts,
    ITransactionLastEnlistmentAsync,
    ITransactionLastResourceAsync,
    ITransactionOptions,
    ITransactionOutcomeEvents,
    ITransactionPhase0EnlistmentAsync,
    ITransactionPhase0Factory,
    ITransactionPhase0NotifyAsync,
    ITransactionReceiver,
    ITransactionReceiverFactory,
    ITransactionResource,
    ITransactionResourceAsync,
    ITransactionTransmitter,
    ITransactionTransmitterFactory,
    ITransactionVoterBallotAsync2,
    ITransactionVoterFactory2,
    ITransactionVoterNotifyAsync2,
    IXAConfig,
    IXAObtainRMInfo,
    IXATransLookup,
    IXATransLookup2
)]
#[derive(Default)]
struct DtcContractMock {
    invocations: AtomicUsize,
}

impl DtcContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IDtcLuConfigure_Impl for DtcContractMock_Impl {
    fn Add(&self, puclupair: *const u8, cblupair: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self, puclupair: *const u8, cblupair: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuRecoveryFactory_Impl for DtcContractMock_Impl {
    fn Create(&self, puclupair: *const u8, cblupair: u32) -> windows_core::Result<IDtcLuRecovery> {
        self.not_implemented()
    }
}

impl IDtcLuRecoveryInitiatedByDtc_Impl for DtcContractMock_Impl {
    fn GetWork(
        &self,
        pwork: *mut DTCINITIATEDRECOVERYWORK,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuRecoveryInitiatedByDtcStatusWork_Impl for DtcContractMock_Impl {
    fn HandleCheckLuStatus(&self, lrecoveryseqnum: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuRecoveryInitiatedByDtcTransWork_Impl for DtcContractMock_Impl {
    fn GetLogNameSizes(
        &self,
        pcbourlogname: *mut u32,
        pcbremotelogname: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOurXln(
        &self,
        pxln: *mut DTCLUXLN,
        pourlogname: *mut u8,
        premotelogname: *mut u8,
        pdwprotocol: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleConfirmationFromOurXln(
        &self,
        confirmation: DTCLUXLNCONFIRMATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleTheirXlnResponse(
        &self,
        xln: DTCLUXLN,
        premotelogname: *mut u8,
        cbremotelogname: u32,
        dwprotocol: u32,
        pconfirmation: *mut DTCLUXLNCONFIRMATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleErrorFromOurXln(&self, error: DTCLUXLNERROR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckForCompareStates(
        &self,
        fcomparestates: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOurTransIdSize(&self, pcbourtransid: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOurCompareStates(
        &self,
        pourtransid: *mut u8,
        pcomparestate: *mut DTCLUCOMPARESTATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleTheirCompareStatesResponse(
        &self,
        comparestate: DTCLUCOMPARESTATE,
        pconfirmation: *mut DTCLUCOMPARESTATESCONFIRMATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleErrorFromOurCompareStates(
        &self,
        error: DTCLUCOMPARESTATESERROR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConversationLost(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRecoverySeqNum(&self, plrecoveryseqnum: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObsoleteRecoverySeqNum(&self, lnewrecoveryseqnum: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuRecoveryInitiatedByLu_Impl for DtcContractMock_Impl {
    fn GetObjectToHandleWorkFromLu(&self) -> windows_core::Result<IDtcLuRecoveryInitiatedByLuWork> {
        self.not_implemented()
    }
}

impl IDtcLuRecoveryInitiatedByLuWork_Impl for DtcContractMock_Impl {
    fn HandleTheirXln(
        &self,
        lrecoveryseqnum: i32,
        xln: DTCLUXLN,
        premotelogname: *mut u8,
        cbremotelogname: u32,
        pourlogname: *mut u8,
        cbourlogname: u32,
        dwprotocol: u32,
        presponse: *mut DTCLUXLNRESPONSE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOurLogNameSize(&self, pcbourlogname: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOurXln(
        &self,
        pxln: *mut DTCLUXLN,
        pourlogname: *mut u8,
        pdwprotocol: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleConfirmationOfOurXln(
        &self,
        confirmation: DTCLUXLNCONFIRMATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleTheirCompareStates(
        &self,
        premotetransid: *mut u8,
        cbremotetransid: u32,
        comparestate: DTCLUCOMPARESTATE,
        presponse: *mut DTCLUCOMPARESTATESRESPONSE,
        pcomparestate: *mut DTCLUCOMPARESTATE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleConfirmationOfOurCompareStates(
        &self,
        confirmation: DTCLUCOMPARESTATESCONFIRMATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandleErrorFromOurCompareStates(
        &self,
        error: DTCLUCOMPARESTATESERROR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConversationLost(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuRmEnlistment_Impl for DtcContractMock_Impl {
    fn Unplug(&self, fconversationlost: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackedOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Committed(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Forget(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuRmEnlistmentFactory_Impl for DtcContractMock_Impl {
    fn Create(
        &self,
        puclupair: *mut u8,
        cblupair: u32,
        pitransaction: windows_core::Ref<'_, ITransaction>,
        ptransid: *mut u8,
        cbtransid: u32,
        prmenlistmentsink: windows_core::Ref<'_, IDtcLuRmEnlistmentSink>,
        pprmenlistment: windows_core::OutRef<'_, IDtcLuRmEnlistment>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuRmEnlistmentSink_Impl for DtcContractMock_Impl {
    fn AckUnplug(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TmDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionLost(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackedOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Committed(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Forget(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Prepare(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuSubordinateDtc_Impl for DtcContractMock_Impl {
    fn Unplug(&self, fconversationlost: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackedOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Committed(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Forget(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Prepare(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuSubordinateDtcFactory_Impl for DtcContractMock_Impl {
    fn Create(
        &self,
        puclupair: *mut u8,
        cblupair: u32,
        punktransactionouter: windows_core::Ref<'_, windows_core::IUnknown>,
        isolevel: i32,
        isoflags: u32,
        poptions: windows_core::Ref<'_, ITransactionOptions>,
        pptransaction: windows_core::OutRef<'_, ITransaction>,
        ptransid: *mut u8,
        cbtransid: u32,
        psubordinatedtcsink: windows_core::Ref<'_, IDtcLuSubordinateDtcSink>,
        ppsubordinatedtc: windows_core::OutRef<'_, IDtcLuSubordinateDtc>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcLuSubordinateDtcSink_Impl for DtcContractMock_Impl {
    fn AckUnplug(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TmDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionLost(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackedOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Committed(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Forget(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestCommit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcNetworkAccessConfig_Impl for DtcContractMock_Impl {
    fn GetAnyNetworkAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAnyNetworkAccess(
        &self,
        banynetworkaccess: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetworkAdministrationAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetNetworkAdministrationAccess(
        &self,
        bnetworkadministrationaccess: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetworkTransactionAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetNetworkTransactionAccess(
        &self,
        bnetworktransactionaccess: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetworkClientAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetNetworkClientAccess(
        &self,
        bnetworkclientaccess: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNetworkTIPAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetNetworkTIPAccess(
        &self,
        bnetworktipaccess: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetXAAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetXAAccess(&self, bxaaccess: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestartDtcService(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcNetworkAccessConfig2_Impl for DtcContractMock_Impl {
    fn GetNetworkInboundAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetNetworkOutboundAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetNetworkInboundAccess(&self, binbound: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNetworkOutboundAccess(&self, boutbound: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAuthenticationLevel(&self) -> windows_core::Result<AUTHENTICATION_LEVEL> {
        self.not_implemented()
    }
    fn SetAuthenticationLevel(&self, authlevel: AUTHENTICATION_LEVEL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcNetworkAccessConfig3_Impl for DtcContractMock_Impl {
    fn GetLUAccess(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetLUAccess(&self, bluaccess: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcToXaHelper_Impl for DtcContractMock_Impl {
    fn Close(&self, i_fdorecovery: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateTridToXid(
        &self,
        pitransaction: windows_core::Ref<'_, ITransaction>,
        pguidbqual: *const windows_core::GUID,
        pxid: *mut XID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcToXaHelperFactory_Impl for DtcContractMock_Impl {
    fn Create(
        &self,
        pszdsn: &windows_core::PCSTR,
        pszclientdllname: &windows_core::PCSTR,
        pguidrm: *mut windows_core::GUID,
        ppxahelper: windows_core::OutRef<'_, IDtcToXaHelper>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDtcToXaHelperSinglePipe_Impl for DtcContractMock_Impl {
    fn XARMCreate(
        &self,
        pszdsn: &windows_core::PCSTR,
        pszclientdll: &windows_core::PCSTR,
        pdwrmcookie: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertTridToXID(
        &self,
        pdwitrans: *mut u32,
        dwrmcookie: u32,
        pxid: *mut XID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnlistWithRM(
        &self,
        dwrmcookie: u32,
        i_pitransaction: windows_core::Ref<'_, ITransaction>,
        i_pitransres: windows_core::Ref<'_, ITransactionResourceAsync>,
    ) -> windows_core::Result<ITransactionEnlistmentAsync> {
        self.not_implemented()
    }
    fn ReleaseRMCookie(&self, i_dwrmcookie: u32, i_fnormal: windows_core::BOOL) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IDtcToXaMapper_Impl for DtcContractMock_Impl {
    fn RequestNewResourceManager(
        &self,
        pszdsn: &windows_core::PCSTR,
        pszclientdllname: &windows_core::PCSTR,
        pdwrmcookie: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateTridToXid(
        &self,
        pdwitransaction: *const u32,
        dwrmcookie: u32,
        pxid: *mut XID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnlistResourceManager(
        &self,
        dwrmcookie: u32,
        pdwitransaction: *const u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseResourceManager(&self, dwrmcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGetDispenser_Impl for DtcContractMock_Impl {
    fn GetDispenser(
        &self,
        iid: *const windows_core::GUID,
        ppvobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IKernelTransaction_Impl for DtcContractMock_Impl {
    fn GetHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl ILastResourceManager_Impl for DtcContractMock_Impl {
    fn TransactionCommitted(
        &self,
        pprepinfo: *const u8,
        cbprepinfo: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecoveryDone(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrepareInfo_Impl for DtcContractMock_Impl {
    fn GetPrepareInfoSize(&self, pcbprepinfo: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrepareInfo(&self, pprepinfo: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrepareInfo2_Impl for DtcContractMock_Impl {
    fn GetPrepareInfoSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPrepareInfo(&self, cbprepareinfo: u32, pprepinfo: *mut u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRMHelper_Impl for DtcContractMock_Impl {
    fn RMCount(&self, dwctotalnumberofrms: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RMInfo(
        &self,
        pxa_switch: *mut xa_switch_t,
        fcdeclcallingconv: windows_core::BOOL,
        pszopenstring: &windows_core::PCSTR,
        pszclosestring: &windows_core::PCSTR,
        guidrmrecovery: &windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResourceManager_Impl for DtcContractMock_Impl {
    fn Enlist(
        &self,
        ptransaction: windows_core::Ref<'_, ITransaction>,
        pres: windows_core::Ref<'_, ITransactionResourceAsync>,
        puow: *mut BOID,
        pisolevel: *mut i32,
        ppenlist: windows_core::OutRef<'_, ITransactionEnlistmentAsync>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reenlist(
        &self,
        pprepinfo: *const u8,
        cbprepinfo: u32,
        ltimeout: u32,
    ) -> windows_core::Result<XACTSTAT> {
        self.not_implemented()
    }
    fn ReenlistmentComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDistributedTransactionManager(
        &self,
        iid: *const windows_core::GUID,
        ppvobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResourceManager2_Impl for DtcContractMock_Impl {
    fn Enlist2(
        &self,
        ptransaction: windows_core::Ref<'_, ITransaction>,
        presasync: windows_core::Ref<'_, ITransactionResourceAsync>,
        puow: *mut BOID,
        pisolevel: *mut i32,
        pxid: *mut XID,
        ppenlist: windows_core::OutRef<'_, ITransactionEnlistmentAsync>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reenlist2(&self, pxid: *const XID, dwtimeout: u32) -> windows_core::Result<XACTSTAT> {
        self.not_implemented()
    }
}

impl IResourceManagerFactory_Impl for DtcContractMock_Impl {
    fn Create(
        &self,
        pguidrm: *const windows_core::GUID,
        pszrmname: &windows_core::PCSTR,
        piresmgrsink: windows_core::Ref<'_, IResourceManagerSink>,
    ) -> windows_core::Result<IResourceManager> {
        self.not_implemented()
    }
}

impl IResourceManagerFactory2_Impl for DtcContractMock_Impl {
    fn CreateEx(
        &self,
        pguidrm: *const windows_core::GUID,
        pszrmname: &windows_core::PCSTR,
        piresmgrsink: windows_core::Ref<'_, IResourceManagerSink>,
        riidrequested: *const windows_core::GUID,
        ppvresmgr: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResourceManagerRejoinable_Impl for DtcContractMock_Impl {
    fn Rejoin(
        &self,
        pprepinfo: *const u8,
        cbprepinfo: u32,
        ltimeout: u32,
    ) -> windows_core::Result<XACTSTAT> {
        self.not_implemented()
    }
}

impl IResourceManagerSink_Impl for DtcContractMock_Impl {
    fn TMDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITipHelper_Impl for DtcContractMock_Impl {
    fn Pull(&self, i_psztxurl: *const u8) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
    fn PullAsync(
        &self,
        i_psztxurl: *const u8,
        i_ptippullsink: windows_core::Ref<'_, ITipPullSink>,
    ) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
    fn GetLocalTmUrl(&self) -> windows_core::Result<*mut u8> {
        self.not_implemented()
    }
}

impl ITipPullSink_Impl for DtcContractMock_Impl {
    fn PullComplete(&self, i_hrpull: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITipTransaction_Impl for DtcContractMock_Impl {
    fn Push(&self, i_pszremotetmurl: *const u8) -> windows_core::Result<windows_core::PSTR> {
        self.not_implemented()
    }
    fn GetTransactionUrl(&self) -> windows_core::Result<windows_core::PSTR> {
        self.not_implemented()
    }
}

impl ITmNodeName_Impl for DtcContractMock_Impl {
    fn GetNodeNameSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNodeName(
        &self,
        cbnodenamebuffersize: u32,
        pnodenamebuffer: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransaction_Impl for DtcContractMock_Impl {
    fn Commit(
        &self,
        fretaining: windows_core::BOOL,
        grftc: u32,
        grfrm: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(
        &self,
        pboidreason: *const BOID,
        fretaining: windows_core::BOOL,
        fasync: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransactionInfo(&self, pinfo: *mut XACTTRANSINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransaction2_Impl for DtcContractMock_Impl {
    fn GetTransactionInfo2(&self, pinfo: *mut XACTTRANSINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionCloner_Impl for DtcContractMock_Impl {
    fn CloneWithCommitDisabled(&self) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
}

impl ITransactionDispenser_Impl for DtcContractMock_Impl {
    fn GetOptionsObject(&self) -> windows_core::Result<ITransactionOptions> {
        self.not_implemented()
    }
    fn BeginTransaction(
        &self,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
        isolevel: i32,
        isoflags: u32,
        poptions: windows_core::Ref<'_, ITransactionOptions>,
    ) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
}

impl ITransactionEnlistmentAsync_Impl for DtcContractMock_Impl {
    fn PrepareRequestDone(
        &self,
        hr: windows_core::HRESULT,
        pmk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>,
        pboidreason: *const BOID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitRequestDone(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortRequestDone(&self, hr: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionExport_Impl for DtcContractMock_Impl {
    fn Export(
        &self,
        punktransaction: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTransactionCookie(
        &self,
        punktransaction: windows_core::Ref<'_, windows_core::IUnknown>,
        cbtransactioncookie: u32,
        rgbtransactioncookie: *mut u8,
        pcbused: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionExportFactory_Impl for DtcContractMock_Impl {
    fn GetRemoteClassId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Create(
        &self,
        cbwhereabouts: u32,
        rgbwhereabouts: *const u8,
    ) -> windows_core::Result<ITransactionExport> {
        self.not_implemented()
    }
}

impl ITransactionImport_Impl for DtcContractMock_Impl {
    fn Import(
        &self,
        cbtransactioncookie: u32,
        rgbtransactioncookie: *const u8,
        piid: *const windows_core::GUID,
        ppvtransaction: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionImportWhereabouts_Impl for DtcContractMock_Impl {
    fn GetWhereaboutsSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetWhereabouts(
        &self,
        cbwhereabouts: u32,
        rgbwhereabouts: *mut u8,
        pcbused: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionLastEnlistmentAsync_Impl for DtcContractMock_Impl {
    fn TransactionOutcome(
        &self,
        xactstat: XACTSTAT,
        pboidreason: *const BOID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionLastResourceAsync_Impl for DtcContractMock_Impl {
    fn DelegateCommit(&self, grfrm: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForgetRequest(&self, pnewuow: *const BOID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionOptions_Impl for DtcContractMock_Impl {
    fn SetOptions(&self, poptions: *const XACTOPT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptions(&self, poptions: *mut XACTOPT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionOutcomeEvents_Impl for DtcContractMock_Impl {
    fn Committed(
        &self,
        fretaining: windows_core::BOOL,
        pnewuow: *const BOID,
        hr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Aborted(
        &self,
        pboidreason: *const BOID,
        fretaining: windows_core::BOOL,
        pnewuow: *const BOID,
        hr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HeuristicDecision(
        &self,
        dwdecision: u32,
        pboidreason: *const BOID,
        hr: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Indoubt(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionPhase0EnlistmentAsync_Impl for DtcContractMock_Impl {
    fn Enable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForEnlistment(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Phase0Done(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unenlist(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransaction(&self) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
}

impl ITransactionPhase0Factory_Impl for DtcContractMock_Impl {
    fn Create(
        &self,
        pphase0notify: windows_core::Ref<'_, ITransactionPhase0NotifyAsync>,
    ) -> windows_core::Result<ITransactionPhase0EnlistmentAsync> {
        self.not_implemented()
    }
}

impl ITransactionPhase0NotifyAsync_Impl for DtcContractMock_Impl {
    fn Phase0Request(&self, fabortinghint: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnlistCompleted(&self, status: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionReceiver_Impl for DtcContractMock_Impl {
    fn UnmarshalPropagationToken(
        &self,
        cbtoken: u32,
        rgbtoken: *const u8,
    ) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
    fn GetReturnTokenSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn MarshalReturnToken(
        &self,
        cbreturntoken: u32,
        rgbreturntoken: *mut u8,
        pcbused: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionReceiverFactory_Impl for DtcContractMock_Impl {
    fn Create(&self) -> windows_core::Result<ITransactionReceiver> {
        self.not_implemented()
    }
}

impl ITransactionResource_Impl for DtcContractMock_Impl {
    fn PrepareRequest(
        &self,
        fretaining: windows_core::BOOL,
        grfrm: u32,
        fwantmoniker: windows_core::BOOL,
        fsinglephase: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitRequest(&self, grfrm: u32, pnewuow: *const BOID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortRequest(
        &self,
        pboidreason: *const BOID,
        fretaining: windows_core::BOOL,
        pnewuow: *const BOID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TMDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionResourceAsync_Impl for DtcContractMock_Impl {
    fn PrepareRequest(
        &self,
        fretaining: windows_core::BOOL,
        grfrm: u32,
        fwantmoniker: windows_core::BOOL,
        fsinglephase: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitRequest(&self, grfrm: u32, pnewuow: *const BOID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbortRequest(
        &self,
        pboidreason: *const BOID,
        fretaining: windows_core::BOOL,
        pnewuow: *const BOID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TMDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionTransmitter_Impl for DtcContractMock_Impl {
    fn Set(&self, ptransaction: windows_core::Ref<'_, ITransaction>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropagationTokenSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn MarshalPropagationToken(
        &self,
        cbtoken: u32,
        rgbtoken: *mut u8,
        pcbused: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnmarshalReturnToken(
        &self,
        cbreturntoken: u32,
        rgbreturntoken: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionTransmitterFactory_Impl for DtcContractMock_Impl {
    fn Create(&self) -> windows_core::Result<ITransactionTransmitter> {
        self.not_implemented()
    }
}

impl ITransactionVoterBallotAsync2_Impl for DtcContractMock_Impl {
    fn VoteRequestDone(
        &self,
        hr: windows_core::HRESULT,
        pboidreason: *const BOID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITransactionVoterFactory2_Impl for DtcContractMock_Impl {
    fn Create(
        &self,
        ptransaction: windows_core::Ref<'_, ITransaction>,
        pvoternotify: windows_core::Ref<'_, ITransactionVoterNotifyAsync2>,
    ) -> windows_core::Result<ITransactionVoterBallotAsync2> {
        self.not_implemented()
    }
}

impl ITransactionVoterNotifyAsync2_Impl for DtcContractMock_Impl {
    fn VoteRequest(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXAConfig_Impl for DtcContractMock_Impl {
    fn Initialize(&self, clsidhelperdll: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXAObtainRMInfo_Impl for DtcContractMock_Impl {
    fn ObtainRMInfo(
        &self,
        pirmhelper: windows_core::Ref<'_, IRMHelper>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXATransLookup_Impl for DtcContractMock_Impl {
    fn Lookup(&self) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
}

impl IXATransLookup2_Impl for DtcContractMock_Impl {
    fn Lookup(&self, pxid: *const XID) -> windows_core::Result<ITransaction> {
        self.not_implemented()
    }
}

#[test]
fn dtc_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(DtcContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IDtcLuConfigure>();
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDtcLuRecoveryFactory>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDtcLuRecoveryInitiatedByDtc>();
            let _ = (interface.vtable().GetWork)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDtcLuRecoveryInitiatedByDtcStatusWork>();
            let _ =
                (interface.vtable().HandleCheckLuStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDtcLuRecoveryInitiatedByDtcTransWork>();
            let _ = (interface.vtable().GetLogNameSizes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOurXln)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleConfirmationFromOurXln)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleTheirXlnResponse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().HandleErrorFromOurXln)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CheckForCompareStates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOurTransIdSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOurCompareStates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleTheirCompareStatesResponse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleErrorFromOurCompareStates)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ConversationLost)(interface.as_raw());
            let _ = (interface.vtable().GetRecoverySeqNum)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ObsoleteRecoverySeqNum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDtcLuRecoveryInitiatedByLu>();
            let _ = (interface.vtable().GetObjectToHandleWorkFromLu)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDtcLuRecoveryInitiatedByLuWork>();
            let _ = (interface.vtable().HandleTheirXln)(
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
            let _ = (interface.vtable().GetOurLogNameSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOurXln)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleConfirmationOfOurXln)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleTheirCompareStates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleConfirmationOfOurCompareStates)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().HandleErrorFromOurCompareStates)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ConversationLost)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDtcLuRmEnlistment>();
            let _ = (interface.vtable().Unplug)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackedOut)(interface.as_raw());
            let _ = (interface.vtable().BackOut)(interface.as_raw());
            let _ = (interface.vtable().Committed)(interface.as_raw());
            let _ = (interface.vtable().Forget)(interface.as_raw());
            let _ = (interface.vtable().RequestCommit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDtcLuRmEnlistmentFactory>();
            let _ = (interface.vtable().Create)(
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
            let interface = object.as_interface::<IDtcLuRmEnlistmentSink>();
            let _ = (interface.vtable().AckUnplug)(interface.as_raw());
            let _ = (interface.vtable().TmDown)(interface.as_raw());
            let _ = (interface.vtable().SessionLost)(interface.as_raw());
            let _ = (interface.vtable().BackedOut)(interface.as_raw());
            let _ = (interface.vtable().BackOut)(interface.as_raw());
            let _ = (interface.vtable().Committed)(interface.as_raw());
            let _ = (interface.vtable().Forget)(interface.as_raw());
            let _ = (interface.vtable().Prepare)(interface.as_raw());
            let _ = (interface.vtable().RequestCommit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDtcLuSubordinateDtc>();
            let _ = (interface.vtable().Unplug)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackedOut)(interface.as_raw());
            let _ = (interface.vtable().BackOut)(interface.as_raw());
            let _ = (interface.vtable().Committed)(interface.as_raw());
            let _ = (interface.vtable().Forget)(interface.as_raw());
            let _ = (interface.vtable().Prepare)(interface.as_raw());
            let _ = (interface.vtable().RequestCommit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDtcLuSubordinateDtcFactory>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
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
            let interface = object.as_interface::<IDtcLuSubordinateDtcSink>();
            let _ = (interface.vtable().AckUnplug)(interface.as_raw());
            let _ = (interface.vtable().TmDown)(interface.as_raw());
            let _ = (interface.vtable().SessionLost)(interface.as_raw());
            let _ = (interface.vtable().BackedOut)(interface.as_raw());
            let _ = (interface.vtable().BackOut)(interface.as_raw());
            let _ = (interface.vtable().Committed)(interface.as_raw());
            let _ = (interface.vtable().Forget)(interface.as_raw());
            let _ = (interface.vtable().RequestCommit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDtcNetworkAccessConfig>();
            let _ =
                (interface.vtable().GetAnyNetworkAccess)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAnyNetworkAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNetworkAdministrationAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNetworkAdministrationAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNetworkTransactionAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNetworkTransactionAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetNetworkClientAccess)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNetworkClientAccess)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetNetworkTIPAccess)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNetworkTIPAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXAAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXAAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestartDtcService)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDtcNetworkAccessConfig2>();
            let _ = (interface.vtable().GetNetworkInboundAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNetworkOutboundAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNetworkInboundAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNetworkOutboundAccess)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetAuthenticationLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAuthenticationLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDtcNetworkAccessConfig3>();
            let _ = (interface.vtable().GetLUAccess)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLUAccess)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDtcToXaHelper>();
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateTridToXid)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDtcToXaHelperFactory>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDtcToXaHelperSinglePipe>();
            let _ = (interface.vtable().XARMCreate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConvertTridToXID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnlistWithRM)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReleaseRMCookie)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDtcToXaMapper>();
            let _ = (interface.vtable().RequestNewResourceManager)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TranslateTridToXid)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnlistResourceManager)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ReleaseResourceManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetDispenser>();
            let _ = (interface.vtable().GetDispenser)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IKernelTransaction>();
            let _ = (interface.vtable().GetHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILastResourceManager>();
            let _ = (interface.vtable().TransactionCommitted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RecoveryDone)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrepareInfo>();
            let _ = (interface.vtable().GetPrepareInfoSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrepareInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrepareInfo2>();
            let _ = (interface.vtable().GetPrepareInfoSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrepareInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRMHelper>();
            let _ = (interface.vtable().RMCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RMInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResourceManager>();
            let _ = (interface.vtable().Enlist)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reenlist)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReenlistmentComplete)(interface.as_raw());
            let _ = (interface.vtable().GetDistributedTransactionManager)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResourceManager2>();
            let _ = (interface.vtable().Enlist2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reenlist2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResourceManagerFactory>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResourceManagerFactory2>();
            let _ = (interface.vtable().CreateEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResourceManagerRejoinable>();
            let _ = (interface.vtable().Rejoin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResourceManagerSink>();
            let _ = (interface.vtable().TMDown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITipHelper>();
            let _ = (interface.vtable().Pull)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PullAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLocalTmUrl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITipPullSink>();
            let _ = (interface.vtable().PullComplete)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITipTransaction>();
            let _ = (interface.vtable().Push)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTransactionUrl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITmNodeName>();
            let _ = (interface.vtable().GetNodeNameSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNodeName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransaction>();
            let _ = (interface.vtable().Commit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Abort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTransactionInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransaction2>();
            let _ =
                (interface.vtable().GetTransactionInfo2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionCloner>();
            let _ = (interface.vtable().CloneWithCommitDisabled)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionDispenser>();
            let _ = (interface.vtable().GetOptionsObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginTransaction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionEnlistmentAsync>();
            let _ = (interface.vtable().PrepareRequestDone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CommitRequestDone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbortRequestDone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionExport>();
            let _ = (interface.vtable().Export)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTransactionCookie)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionExportFactory>();
            let _ = (interface.vtable().GetRemoteClassId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionImport>();
            let _ = (interface.vtable().Import)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionImportWhereabouts>();
            let _ = (interface.vtable().GetWhereaboutsSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWhereabouts)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionLastEnlistmentAsync>();
            let _ = (interface.vtable().TransactionOutcome)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionLastResourceAsync>();
            let _ = (interface.vtable().DelegateCommit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForgetRequest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionOptions>();
            let _ = (interface.vtable().SetOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionOutcomeEvents>();
            let _ = (interface.vtable().Committed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Aborted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HeuristicDecision)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Indoubt)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionPhase0EnlistmentAsync>();
            let _ = (interface.vtable().Enable)(interface.as_raw());
            let _ = (interface.vtable().WaitForEnlistment)(interface.as_raw());
            let _ = (interface.vtable().Phase0Done)(interface.as_raw());
            let _ = (interface.vtable().Unenlist)(interface.as_raw());
            let _ = (interface.vtable().GetTransaction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionPhase0Factory>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionPhase0NotifyAsync>();
            let _ = (interface.vtable().Phase0Request)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnlistCompleted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionReceiver>();
            let _ = (interface.vtable().UnmarshalPropagationToken)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReturnTokenSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarshalReturnToken)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionReceiverFactory>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionResource>();
            let _ = (interface.vtable().PrepareRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CommitRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AbortRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TMDown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionResourceAsync>();
            let _ = (interface.vtable().PrepareRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CommitRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AbortRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TMDown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionTransmitter>();
            let _ = (interface.vtable().Set)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropagationTokenSize)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MarshalPropagationToken)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnmarshalReturnToken)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITransactionTransmitterFactory>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransactionVoterBallotAsync2>();
            let _ = (interface.vtable().VoteRequestDone)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionVoterFactory2>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITransactionVoterNotifyAsync2>();
            let _ = (interface.vtable().VoteRequest)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXAConfig>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXAObtainRMInfo>();
            let _ = (interface.vtable().ObtainRMInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXATransLookup>();
            let _ = (interface.vtable().Lookup)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXATransLookup2>();
            let _ = (interface.vtable().Lookup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        180,
        "every cataloged Windows.Win32.System.DistributedTransactionCoordinator COM method and required base vtable slot was dispatched"
    );
}
