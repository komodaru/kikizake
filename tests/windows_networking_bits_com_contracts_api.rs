#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Networking::BackgroundIntelligentTransferService::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    AsyncIBackgroundCopyCallback,
    IBITSExtensionSetup,
    IDispatch,
    IBITSExtensionSetupFactory,
    IBackgroundCopyCallback,
    IBackgroundCopyCallback1,
    IBackgroundCopyCallback2,
    IBackgroundCopyCallback3,
    IBackgroundCopyError,
    IBackgroundCopyFile,
    IBackgroundCopyFile2,
    IBackgroundCopyFile3,
    IBackgroundCopyFile4,
    IBackgroundCopyFile5,
    IBackgroundCopyFile6,
    IBackgroundCopyGroup,
    IBackgroundCopyJob,
    IBackgroundCopyJob1,
    IBackgroundCopyJob2,
    IBackgroundCopyJob3,
    IBackgroundCopyJob4,
    IBackgroundCopyJob5,
    IBackgroundCopyJobHttpOptions,
    IBackgroundCopyJobHttpOptions2,
    IBackgroundCopyJobHttpOptions3,
    IBackgroundCopyManager,
    IBackgroundCopyQMgr,
    IBackgroundCopyServerCertificateValidationCallback,
    IBitsPeer,
    IBitsPeerCacheAdministration,
    IBitsPeerCacheRecord,
    IBitsTokenOptions,
    IEnumBackgroundCopyFiles,
    IEnumBackgroundCopyGroups,
    IEnumBackgroundCopyJobs,
    IEnumBackgroundCopyJobs1,
    IEnumBitsPeerCacheRecords,
    IEnumBitsPeers
)]
#[derive(Default)]
struct BitsContractMock {
    invocations: AtomicUsize,
}

impl BitsContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(BitsContractMock_Impl);

impl AsyncIBackgroundCopyCallback_Impl for BitsContractMock_Impl {
    fn Begin_JobTransferred(
        &self,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_JobTransferred(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_JobError(
        &self,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob>,
        perror: windows_core::Ref<'_, IBackgroundCopyError>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_JobError(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin_JobModification(
        &self,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob>,
        dwreserved: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish_JobModification(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBITSExtensionSetup_Impl for BitsContractMock_Impl {
    fn EnableBITSUploads(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableBITSUploads(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCleanupTaskName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCleanupTask(
        &self,
        riid: *const windows_core::GUID,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IBITSExtensionSetupFactory_Impl for BitsContractMock_Impl {
    fn GetObject(&self, path: &windows_core::BSTR) -> windows_core::Result<IBITSExtensionSetup> {
        self.not_implemented()
    }
}

impl IBackgroundCopyCallback_Impl for BitsContractMock_Impl {
    fn JobTransferred(
        &self,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JobError(
        &self,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob>,
        perror: windows_core::Ref<'_, IBackgroundCopyError>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JobModification(
        &self,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob>,
        dwreserved: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyCallback1_Impl for BitsContractMock_Impl {
    fn OnStatus(
        &self,
        pgroup: windows_core::Ref<'_, IBackgroundCopyGroup>,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob1>,
        dwfileindex: u32,
        dwstatus: u32,
        dwnumofretries: u32,
        dwwin32result: u32,
        dwtransportresult: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnProgress(
        &self,
        progresstype: u32,
        pgroup: windows_core::Ref<'_, IBackgroundCopyGroup>,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob1>,
        dwfileindex: u32,
        dwprogressvalue: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnProgressEx(
        &self,
        progresstype: u32,
        pgroup: windows_core::Ref<'_, IBackgroundCopyGroup>,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob1>,
        dwfileindex: u32,
        dwprogressvalue: u32,
        dwbytearraysize: u32,
        pbyte: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyCallback2_Impl for BitsContractMock_Impl {
    fn FileTransferred(
        &self,
        pjob: windows_core::Ref<'_, IBackgroundCopyJob>,
        pfile: windows_core::Ref<'_, IBackgroundCopyFile>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyCallback3_Impl for BitsContractMock_Impl {
    fn FileRangesTransferred(
        &self,
        job: windows_core::Ref<'_, IBackgroundCopyJob>,
        file: windows_core::Ref<'_, IBackgroundCopyFile>,
        rangecount: u32,
        ranges: *const BG_FILE_RANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyError_Impl for BitsContractMock_Impl {
    fn GetError(
        &self,
        pcontext: *mut BG_ERROR_CONTEXT,
        pcode: *mut windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFile(&self) -> windows_core::Result<IBackgroundCopyFile> {
        self.not_implemented()
    }
    fn GetErrorDescription(&self, languageid: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetErrorContextDescription(
        &self,
        languageid: u32,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetProtocol(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IBackgroundCopyFile_Impl for BitsContractMock_Impl {
    fn GetRemoteName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetLocalName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetProgress(&self, pval: *mut BG_FILE_PROGRESS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyFile2_Impl for BitsContractMock_Impl {
    fn GetFileRanges(
        &self,
        rangecount: *mut u32,
        ranges: *mut *mut BG_FILE_RANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRemoteName(&self, val: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyFile3_Impl for BitsContractMock_Impl {
    fn GetTemporaryName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetValidationState(&self, state: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValidationState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsDownloadedFromPeer(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IBackgroundCopyFile4_Impl for BitsContractMock_Impl {
    fn GetPeerDownloadStats(
        &self,
        pfromorigin: *mut u64,
        pfrompeers: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyFile5_Impl for BitsContractMock_Impl {
    fn SetProperty(
        &self,
        propertyid: BITS_FILE_PROPERTY_ID,
        propertyvalue: &BITS_FILE_PROPERTY_VALUE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        propertyid: BITS_FILE_PROPERTY_ID,
    ) -> windows_core::Result<BITS_FILE_PROPERTY_VALUE> {
        self.not_implemented()
    }
}

impl IBackgroundCopyFile6_Impl for BitsContractMock_Impl {
    fn UpdateDownloadPosition(&self, offset: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestFileRanges(
        &self,
        rangecount: u32,
        ranges: *const BG_FILE_RANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFilledFileRanges(
        &self,
        rangecount: *mut u32,
        ranges: *mut *mut BG_FILE_RANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyGroup_Impl for BitsContractMock_Impl {
    fn GetProp(
        &self,
        propid: GROUPPROP,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProp(
        &self,
        propid: GROUPPROP,
        pvarval: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgress(&self, dwflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStatus(&self, pdwstatus: *mut u32, pdwjobindex: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetJob(&self, jobid: &windows_core::GUID) -> windows_core::Result<IBackgroundCopyJob1> {
        self.not_implemented()
    }
    fn SuspendGroup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResumeGroup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelGroup(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GroupID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn CreateJob(
        &self,
        guidjobid: &windows_core::GUID,
    ) -> windows_core::Result<IBackgroundCopyJob1> {
        self.not_implemented()
    }
    fn EnumJobs(&self, dwflags: u32) -> windows_core::Result<IEnumBackgroundCopyJobs1> {
        self.not_implemented()
    }
    fn SwitchToForeground(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryNewJobInterface(
        &self,
        iid: *const windows_core::GUID,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetNotificationPointer(
        &self,
        iid: *const windows_core::GUID,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJob_Impl for BitsContractMock_Impl {
    fn AddFileSet(
        &self,
        cfilecount: u32,
        pfileset: *const BG_FILE_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFile(
        &self,
        remoteurl: &windows_core::PCWSTR,
        localname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumFiles(&self) -> windows_core::Result<IEnumBackgroundCopyFiles> {
        self.not_implemented()
    }
    fn Suspend(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Complete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<BG_JOB_TYPE> {
        self.not_implemented()
    }
    fn GetProgress(&self, pval: *mut BG_JOB_PROGRESS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimes(&self, pval: *mut BG_JOB_TIMES) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetState(&self) -> windows_core::Result<BG_JOB_STATE> {
        self.not_implemented()
    }
    fn GetError(&self) -> windows_core::Result<IBackgroundCopyError> {
        self.not_implemented()
    }
    fn GetOwner(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, val: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, val: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetPriority(&self, val: BG_JOB_PRIORITY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPriority(&self) -> windows_core::Result<BG_JOB_PRIORITY> {
        self.not_implemented()
    }
    fn SetNotifyFlags(&self, val: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNotifyInterface(
        &self,
        val: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyInterface(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetMinimumRetryDelay(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMinimumRetryDelay(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNoProgressTimeout(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNoProgressTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetErrorCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetProxySettings(
        &self,
        proxyusage: BG_JOB_PROXY_USAGE,
        proxylist: &windows_core::PCWSTR,
        proxybypasslist: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProxySettings(
        &self,
        pproxyusage: *mut BG_JOB_PROXY_USAGE,
        pproxylist: *mut windows_core::PWSTR,
        pproxybypasslist: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TakeOwnership(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJob1_Impl for BitsContractMock_Impl {
    fn CancelJob(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProgress(&self, dwflags: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetStatus(
        &self,
        pdwstatus: *mut u32,
        pdwwin32result: *mut u32,
        pdwtransportresult: *mut u32,
        pdwnumofretries: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFiles(
        &self,
        cfilecount: u32,
        ppfileset: *const *const FILESETINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFile(&self, cfileindex: u32) -> windows_core::Result<FILESETINFO> {
        self.not_implemented()
    }
    fn GetFileCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SwitchToForeground(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JobID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJob2_Impl for BitsContractMock_Impl {
    fn SetNotifyCmdLine(
        &self,
        program: &windows_core::PCWSTR,
        parameters: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotifyCmdLine(
        &self,
        pprogram: *mut windows_core::PWSTR,
        pparameters: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReplyProgress(&self, pprogress: *mut BG_JOB_REPLY_PROGRESS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReplyData(&self, ppbuffer: *mut *mut u8, plength: *mut u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReplyFileName(&self, replyfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReplyFileName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetCredentials(&self, credentials: *const BG_AUTH_CREDENTIALS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveCredentials(
        &self,
        target: BG_AUTH_TARGET,
        scheme: BG_AUTH_SCHEME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJob3_Impl for BitsContractMock_Impl {
    fn ReplaceRemotePrefix(
        &self,
        oldprefix: &windows_core::PCWSTR,
        newprefix: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFileWithRanges(
        &self,
        remoteurl: &windows_core::PCWSTR,
        localname: &windows_core::PCWSTR,
        rangecount: u32,
        ranges: *const BG_FILE_RANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFileACLFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileACLFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJob4_Impl for BitsContractMock_Impl {
    fn SetPeerCachingFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPeerCachingFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOwnerIntegrityLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetOwnerElevationState(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMaximumDownloadTime(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaximumDownloadTime(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJob5_Impl for BitsContractMock_Impl {
    fn SetProperty(
        &self,
        propertyid: BITS_JOB_PROPERTY_ID,
        propertyvalue: &BITS_JOB_PROPERTY_VALUE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        propertyid: BITS_JOB_PROPERTY_ID,
    ) -> windows_core::Result<BITS_JOB_PROPERTY_VALUE> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJobHttpOptions_Impl for BitsContractMock_Impl {
    fn SetClientCertificateByID(
        &self,
        storelocation: BG_CERT_STORE_LOCATION,
        storename: &windows_core::PCWSTR,
        pcerthashblob: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientCertificateByName(
        &self,
        storelocation: BG_CERT_STORE_LOCATION,
        storename: &windows_core::PCWSTR,
        subjectname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveClientCertificate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClientCertificate(
        &self,
        pstorelocation: *mut BG_CERT_STORE_LOCATION,
        pstorename: *mut windows_core::PWSTR,
        ppcerthashblob: *mut *mut u8,
        psubjectname: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCustomHeaders(&self, requestheaders: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCustomHeaders(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetSecurityFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecurityFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJobHttpOptions2_Impl for BitsContractMock_Impl {
    fn SetHttpMethod(&self, method: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHttpMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IBackgroundCopyJobHttpOptions3_Impl for BitsContractMock_Impl {
    fn SetServerCertificateValidationInterface(
        &self,
        certvalidationcallback: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MakeCustomHeadersWriteOnly(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBackgroundCopyManager_Impl for BitsContractMock_Impl {
    fn CreateJob(
        &self,
        displayname: &windows_core::PCWSTR,
        r#type: BG_JOB_TYPE,
        pjobid: *mut windows_core::GUID,
        ppjob: windows_core::OutRef<'_, IBackgroundCopyJob>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetJob(&self, jobid: *const windows_core::GUID) -> windows_core::Result<IBackgroundCopyJob> {
        self.not_implemented()
    }
    fn EnumJobs(&self, dwflags: u32) -> windows_core::Result<IEnumBackgroundCopyJobs> {
        self.not_implemented()
    }
    fn GetErrorDescription(
        &self,
        hresult: windows_core::HRESULT,
        languageid: u32,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IBackgroundCopyQMgr_Impl for BitsContractMock_Impl {
    fn CreateGroup(
        &self,
        guidgroupid: &windows_core::GUID,
    ) -> windows_core::Result<IBackgroundCopyGroup> {
        self.not_implemented()
    }
    fn GetGroup(&self, groupid: &windows_core::GUID) -> windows_core::Result<IBackgroundCopyGroup> {
        self.not_implemented()
    }
    fn EnumGroups(&self, dwflags: u32) -> windows_core::Result<IEnumBackgroundCopyGroups> {
        self.not_implemented()
    }
}

impl IBackgroundCopyServerCertificateValidationCallback_Impl for BitsContractMock_Impl {
    fn ValidateServerCertificate(
        &self,
        job: windows_core::Ref<'_, IBackgroundCopyJob>,
        file: windows_core::Ref<'_, IBackgroundCopyFile>,
        certlength: u32,
        certdata: *const u8,
        certencodingtype: u32,
        certstorelength: u32,
        certstoredata: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBitsPeer_Impl for BitsContractMock_Impl {
    fn GetPeerName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsAuthenticated(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsAvailable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IBitsPeerCacheAdministration_Impl for BitsContractMock_Impl {
    fn GetMaximumCacheSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaximumCacheSize(&self, bytes: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaximumContentAge(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaximumContentAge(&self, seconds: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetConfigurationFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetConfigurationFlags(&self, flags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumRecords(&self) -> windows_core::Result<IEnumBitsPeerCacheRecords> {
        self.not_implemented()
    }
    fn GetRecord(
        &self,
        id: *const windows_core::GUID,
    ) -> windows_core::Result<IBitsPeerCacheRecord> {
        self.not_implemented()
    }
    fn ClearRecords(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteRecord(&self, id: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteUrl(&self, url: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumPeers(&self) -> windows_core::Result<IEnumBitsPeers> {
        self.not_implemented()
    }
    fn ClearPeers(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscoverPeers(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBitsPeerCacheRecord_Impl for BitsContractMock_Impl {
    fn GetId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetOriginUrl(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetFileSize(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetFileModificationTime(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn GetLastAccessTime(&self) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
    fn IsFileValidated(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileRanges(
        &self,
        prangecount: *mut u32,
        ppranges: *mut *mut BG_FILE_RANGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBitsTokenOptions_Impl for BitsContractMock_Impl {
    fn SetHelperTokenFlags(&self, usageflags: BG_TOKEN) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHelperTokenFlags(&self) -> windows_core::Result<BG_TOKEN> {
        self.not_implemented()
    }
    fn SetHelperToken(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearHelperToken(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHelperTokenSid(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IEnumBackgroundCopyFiles_Impl for BitsContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut Option<IBackgroundCopyFile>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumBackgroundCopyFiles> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumBackgroundCopyGroups_Impl for BitsContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut windows_core::GUID,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumBackgroundCopyGroups> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumBackgroundCopyJobs_Impl for BitsContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut Option<IBackgroundCopyJob>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumBackgroundCopyJobs> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumBackgroundCopyJobs1_Impl for BitsContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut windows_core::GUID,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumBackgroundCopyJobs1> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumBitsPeerCacheRecords_Impl for BitsContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut Option<IBitsPeerCacheRecord>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumBitsPeerCacheRecords> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IEnumBitsPeers_Impl for BitsContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut Option<IBitsPeer>,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumBitsPeers> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

#[test]
fn bits_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(BitsContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<AsyncIBackgroundCopyCallback>();
            let _ =
                (interface.vtable().Begin_JobTransferred)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Finish_JobTransferred)(interface.as_raw());
            let _ = (interface.vtable().Begin_JobError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Finish_JobError)(interface.as_raw());
            let _ = (interface.vtable().Begin_JobModification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Finish_JobModification)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBITSExtensionSetup>();
            let _ = (interface.vtable().EnableBITSUploads)(interface.as_raw());
            let _ = (interface.vtable().DisableBITSUploads)(interface.as_raw());
            let _ = (interface.vtable().GetCleanupTaskName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCleanupTask)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIDsOfNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Invoke)(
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
            let interface = object.as_interface::<IBITSExtensionSetupFactory>();
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyCallback>();
            let _ = (interface.vtable().JobTransferred)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JobError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().JobModification)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyCallback1>();
            let _ = (interface.vtable().OnStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnProgressEx)(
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
            let interface = object.as_interface::<IBackgroundCopyCallback2>();
            let _ = (interface.vtable().FileTransferred)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyCallback3>();
            let _ = (interface.vtable().FileRangesTransferred)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyError>();
            let _ = (interface.vtable().GetError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetErrorContextDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProtocol)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyFile>();
            let _ = (interface.vtable().GetRemoteName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocalName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProgress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyFile2>();
            let _ = (interface.vtable().GetFileRanges)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRemoteName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyFile3>();
            let _ = (interface.vtable().GetTemporaryName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValidationState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValidationState)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsDownloadedFromPeer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyFile4>();
            let _ = (interface.vtable().GetPeerDownloadStats)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyFile5>();
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyFile6>();
            let _ =
                (interface.vtable().UpdateDownloadPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestFileRanges)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFilledFileRanges)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyGroup>();
            let _ = (interface.vtable().GetProp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SuspendGroup)(interface.as_raw());
            let _ = (interface.vtable().ResumeGroup)(interface.as_raw());
            let _ = (interface.vtable().CancelGroup)(interface.as_raw());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GroupID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumJobs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SwitchToForeground)(interface.as_raw());
            let _ = (interface.vtable().QueryNewJobInterface)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNotificationPointer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJob>();
            let _ = (interface.vtable().AddFileSet)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Suspend)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
            let _ = (interface.vtable().Complete)(interface.as_raw());
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNotifyInterface)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMinimumRetryDelay)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMinimumRetryDelay)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNoProgressTimeout)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetNoProgressTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetErrorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProxySettings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProxySettings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TakeOwnership)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJob1>();
            let _ = (interface.vtable().CancelJob)(interface.as_raw());
            let _ = (interface.vtable().GetProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddFiles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SwitchToForeground)(interface.as_raw());
            let _ = (interface.vtable().JobID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJob2>();
            let _ = (interface.vtable().SetNotifyCmdLine)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNotifyCmdLine)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReplyProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReplyData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReplyFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetReplyFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredentials)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJob3>();
            let _ = (interface.vtable().ReplaceRemotePrefix)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddFileWithRanges)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFileACLFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileACLFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJob4>();
            let _ =
                (interface.vtable().SetPeerCachingFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetPeerCachingFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetOwnerIntegrityLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetOwnerElevationState)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaximumDownloadTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMaximumDownloadTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJob5>();
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJobHttpOptions>();
            let _ = (interface.vtable().SetClientCertificateByID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetClientCertificateByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveClientCertificate)(interface.as_raw());
            let _ = (interface.vtable().GetClientCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCustomHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCustomHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurityFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurityFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJobHttpOptions2>();
            let _ = (interface.vtable().SetHttpMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHttpMethod)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyJobHttpOptions3>();
            let _ = (interface.vtable().SetServerCertificateValidationInterface)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MakeCustomHeadersWriteOnly)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBackgroundCopyManager>();
            let _ = (interface.vtable().CreateJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetJob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumJobs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetErrorDescription)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBackgroundCopyQMgr>();
            let _ = (interface.vtable().CreateGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumGroups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface =
                object.as_interface::<IBackgroundCopyServerCertificateValidationCallback>();
            let _ = (interface.vtable().ValidateServerCertificate)(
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
            let interface = object.as_interface::<IBitsPeer>();
            let _ = (interface.vtable().GetPeerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAuthenticated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAvailable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBitsPeerCacheAdministration>();
            let _ =
                (interface.vtable().GetMaximumCacheSize)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaximumCacheSize)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetMaximumContentAge)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMaximumContentAge)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetConfigurationFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetConfigurationFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumRecords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRecord)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearRecords)(interface.as_raw());
            let _ = (interface.vtable().DeleteRecord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumPeers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearPeers)(interface.as_raw());
            let _ = (interface.vtable().DiscoverPeers)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBitsPeerCacheRecord>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOriginUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFileModificationTime)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLastAccessTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFileValidated)(interface.as_raw());
            let _ = (interface.vtable().GetFileRanges)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBitsTokenOptions>();
            let _ =
                (interface.vtable().SetHelperTokenFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetHelperTokenFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelperToken)(interface.as_raw());
            let _ = (interface.vtable().ClearHelperToken)(interface.as_raw());
            let _ = (interface.vtable().GetHelperTokenSid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumBackgroundCopyFiles>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumBackgroundCopyGroups>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumBackgroundCopyJobs>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumBackgroundCopyJobs1>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumBitsPeerCacheRecords>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumBitsPeers>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        197,
        "every cataloged Windows.Win32.Networking.BackgroundIntelligentTransferService COM method and required base vtable slot was dispatched"
    );
}
