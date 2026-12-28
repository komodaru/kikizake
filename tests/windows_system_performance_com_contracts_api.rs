#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::Performance::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAlertDataCollector,
    IDataCollector,
    IDispatch,
    IApiTracingDataCollector,
    IConfigurationDataCollector,
    ICounterItem,
    ICounterItem2,
    ICounters,
    IDataCollectorCollection,
    IDataCollectorSet,
    IDataCollectorSetCollection,
    IDataManager,
    IFolderAction,
    IFolderActionCollection,
    ILogFileItem,
    ILogFiles,
    IPerformanceCounterDataCollector,
    ISchedule,
    IScheduleCollection,
    ISystemMonitor,
    ISystemMonitor2,
    ISystemMonitorEvents,
    ITraceDataCollector,
    ITraceDataProvider,
    ITraceDataProviderCollection,
    IValueMap,
    IValueMapItem,
    _ICounterItemUnion,
    _ISystemMonitorUnion
)]
#[derive(Default)]
struct PerformanceContractMock {
    invocations: AtomicUsize,
}

impl PerformanceContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(PerformanceContractMock_Impl);

impl IAlertDataCollector_Impl for PerformanceContractMock_Impl {
    fn AlertThresholds(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetAlertThresholds(
        &self,
        alerts: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventLog(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEventLog(
        &self,
        log: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SampleInterval(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSampleInterval(&self, interval: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Task(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTask(&self, task: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskRunAsSelf(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetTaskRunAsSelf(
        &self,
        runasself: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskArguments(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTaskArguments(&self, task: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskUserTextArguments(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTaskUserTextArguments(&self, task: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TriggerDataCollectorSet(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTriggerDataCollectorSet(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataCollector_Impl for PerformanceContractMock_Impl {
    fn DataCollectorSet(&self) -> windows_core::Result<IDataCollectorSet> {
        self.not_implemented()
    }
    fn SetDataCollectorSet(
        &self,
        group: windows_core::Ref<'_, IDataCollectorSet>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataCollectorType(&self) -> windows_core::Result<DataCollectorType> {
        self.not_implemented()
    }
    fn FileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFileName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileNameFormat(&self) -> windows_core::Result<AutoPathFormat> {
        self.not_implemented()
    }
    fn SetFileNameFormat(&self, format: AutoPathFormat) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileNameFormatPattern(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFileNameFormatPattern(&self, pattern: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LatestOutputLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLatestOutputLocation(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogAppend(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogAppend(
        &self,
        append: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogCircular(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogCircular(
        &self,
        circular: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogOverwrite(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogOverwrite(
        &self,
        overwrite: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OutputLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Index(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetIndex(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Xml(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetXml(&self, xml: &windows_core::BSTR) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn CreateOutputLocation(
        &self,
        latest: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IApiTracingDataCollector_Impl for PerformanceContractMock_Impl {
    fn LogApiNamesOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogApiNamesOnly(
        &self,
        logapinames: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogApisRecursively(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLogApisRecursively(
        &self,
        logrecursively: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetExePath(&self, exepath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogFilePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLogFilePath(&self, logfilepath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncludeModules(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetIncludeModules(
        &self,
        includemodules: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncludeApis(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetIncludeApis(
        &self,
        includeapis: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExcludeApis(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetExcludeApis(
        &self,
        excludeapis: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConfigurationDataCollector_Impl for PerformanceContractMock_Impl {
    fn FileMaxCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFileMaxCount(&self, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileMaxRecursiveDepth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFileMaxRecursiveDepth(&self, depth: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FileMaxTotalSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFileMaxTotalSize(&self, size: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Files(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetFiles(
        &self,
        files: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ManagementQueries(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetManagementQueries(
        &self,
        queries: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryNetworkAdapters(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetQueryNetworkAdapters(
        &self,
        network: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegistryKeys(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetRegistryKeys(
        &self,
        query: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RegistryMaxRecursiveDepth(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRegistryMaxRecursiveDepth(&self, depth: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemStateFile(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSystemStateFile(&self, filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICounterItem_Impl for PerformanceContractMock_Impl {
    fn Value(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Color(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetWidth(&self, iwidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLineStyle(&self, ilinestyle: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LineStyle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetScaleFactor(&self, iscale: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleFactor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetValue(&self, value: *mut f64, status: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatistics(
        &self,
        max: *mut f64,
        min: *mut f64,
        avg: *mut f64,
        status: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICounterItem2_Impl for PerformanceContractMock_Impl {
    fn SetSelected(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Selected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetVisible(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Visible(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetDataAt(
        &self,
        iindex: i32,
        iwhich: SysmonDataType,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICounters_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<DICounterItem> {
        self.not_implemented()
    }
    fn Add(&self, pathname: &windows_core::BSTR) -> windows_core::Result<DICounterItem> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataCollectorCollection_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IDataCollector> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, collector: windows_core::Ref<'_, IDataCollector>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        collector: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRange(
        &self,
        collectors: windows_core::Ref<'_, IDataCollectorCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDataCollectorFromXml(
        &self,
        bstrxml: &windows_core::BSTR,
        pvalidation: windows_core::OutRef<'_, IValueMap>,
        pcollector: windows_core::OutRef<'_, IDataCollector>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDataCollector(
        &self,
        r#type: DataCollectorType,
    ) -> windows_core::Result<IDataCollector> {
        self.not_implemented()
    }
}

impl IDataCollectorSet_Impl for PerformanceContractMock_Impl {
    fn DataCollectors(&self) -> windows_core::Result<IDataCollectorCollection> {
        self.not_implemented()
    }
    fn Duration(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetDuration(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DescriptionUnresolved(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, displayname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayNameUnresolved(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Keywords(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetKeywords(
        &self,
        keywords: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LatestOutputLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLatestOutputLocation(&self, path: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn OutputLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RootPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRootPath(&self, folder: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Segment(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSegment(
        &self,
        segment: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SegmentMaxDuration(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSegmentMaxDuration(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SegmentMaxSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSegmentMaxSize(&self, size: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SerialNumber(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSerialNumber(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Server(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<DataCollectorSetStatus> {
        self.not_implemented()
    }
    fn Subdirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubdirectory(&self, folder: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubdirectoryFormat(&self) -> windows_core::Result<AutoPathFormat> {
        self.not_implemented()
    }
    fn SetSubdirectoryFormat(&self, format: AutoPathFormat) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubdirectoryFormatPattern(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubdirectoryFormatPattern(
        &self,
        pattern: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Task(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTask(&self, task: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskRunAsSelf(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetTaskRunAsSelf(
        &self,
        runasself: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskArguments(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTaskArguments(&self, task: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TaskUserTextArguments(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTaskUserTextArguments(&self, usertext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Schedules(&self) -> windows_core::Result<IScheduleCollection> {
        self.not_implemented()
    }
    fn SchedulesEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSchedulesEnabled(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UserAccount(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Xml(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Security(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSecurity(&self, bstrsecurity: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopOnCompletion(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetStopOnCompletion(
        &self,
        stop: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataManager(&self) -> windows_core::Result<IDataManager> {
        self.not_implemented()
    }
    fn SetCredentials(
        &self,
        user: &windows_core::BSTR,
        password: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Query(
        &self,
        name: &windows_core::BSTR,
        server: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(
        &self,
        name: &windows_core::BSTR,
        server: &windows_core::BSTR,
        mode: CommitMode,
    ) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Start(
        &self,
        synchronous: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(
        &self,
        synchronous: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetXml(&self, xml: &windows_core::BSTR) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        key: &windows_core::BSTR,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(&self, key: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDataCollectorSetCollection_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IDataCollectorSet> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, set: windows_core::Ref<'_, IDataCollectorSet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, set: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRange(
        &self,
        sets: windows_core::Ref<'_, IDataCollectorSetCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDataCollectorSets(
        &self,
        server: &windows_core::BSTR,
        filter: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDataManager_Impl for PerformanceContractMock_Impl {
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        fenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckBeforeRunning(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetCheckBeforeRunning(
        &self,
        fcheck: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinFreeDisk(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMinFreeDisk(&self, minfreedisk: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxSize(&self, ulmaxsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxFolderCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaxFolderCount(&self, ulmaxfoldercount: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResourcePolicy(&self) -> windows_core::Result<ResourcePolicy> {
        self.not_implemented()
    }
    fn SetResourcePolicy(&self, policy: ResourcePolicy) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FolderActions(&self) -> windows_core::Result<IFolderActionCollection> {
        self.not_implemented()
    }
    fn ReportSchema(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetReportSchema(&self, reportschema: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetReportFileName(&self, pbstrfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RuleTargetFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRuleTargetFileName(&self, filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventsFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEventsFileName(&self, pbstrfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rules(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRules(&self, bstrxml: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Run(
        &self,
        steps: DataManagerSteps,
        bstrfolder: &windows_core::BSTR,
    ) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn Extract(
        &self,
        cabfilename: &windows_core::BSTR,
        destinationpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderAction_Impl for PerformanceContractMock_Impl {
    fn Age(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetAge(&self, ulage: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSize(&self, ulage: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Actions(&self) -> windows_core::Result<FolderActionSteps> {
        self.not_implemented()
    }
    fn SetActions(&self, steps: FolderActionSteps) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendCabTo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSendCabTo(&self, bstrdestination: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFolderActionCollection_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IFolderAction> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, action: windows_core::Ref<'_, IFolderAction>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRange(
        &self,
        actions: windows_core::Ref<'_, IFolderActionCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateFolderAction(&self) -> windows_core::Result<IFolderAction> {
        self.not_implemented()
    }
}

impl ILogFileItem_Impl for PerformanceContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ILogFiles_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<DILogFileItem> {
        self.not_implemented()
    }
    fn Add(&self, pathname: &windows_core::BSTR) -> windows_core::Result<DILogFileItem> {
        self.not_implemented()
    }
    fn Remove(&self, index: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPerformanceCounterDataCollector_Impl for PerformanceContractMock_Impl {
    fn DataSourceName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDataSourceName(&self, dsn: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PerformanceCounters(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetPerformanceCounters(
        &self,
        counters: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogFileFormat(&self) -> windows_core::Result<FileFormat> {
        self.not_implemented()
    }
    fn SetLogFileFormat(&self, format: FileFormat) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SampleInterval(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSampleInterval(&self, interval: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SegmentMaxRecords(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSegmentMaxRecords(&self, records: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISchedule_Impl for PerformanceContractMock_Impl {
    fn StartDate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetStartDate(
        &self,
        start: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndDate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetEndDate(
        &self,
        end: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetStartTime(
        &self,
        start: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Days(&self) -> windows_core::Result<WeekDays> {
        self.not_implemented()
    }
    fn SetDays(&self, days: WeekDays) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScheduleCollection_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ISchedule> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pschedule: windows_core::Ref<'_, ISchedule>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        vschedule: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRange(
        &self,
        pschedules: windows_core::Ref<'_, IScheduleCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSchedule(&self) -> windows_core::Result<ISchedule> {
        self.not_implemented()
    }
}

impl ISystemMonitor_Impl for PerformanceContractMock_Impl {
    fn Appearance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAppearance(&self, iappearance: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBackColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BorderStyle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBorderStyle(&self, iborderstyle: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForeColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetForeColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Font(&self) -> windows_core::Result<windows::Win32::System::Ole::IFontDisp> {
        self.not_implemented()
    }
    fn putref_Font(
        &self,
        pfont: windows_core::Ref<'_, windows::Win32::System::Ole::IFontDisp>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Counters(&self) -> windows_core::Result<ICounters> {
        self.not_implemented()
    }
    fn SetShowVerticalGrid(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowVerticalGrid(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowHorizontalGrid(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowHorizontalGrid(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowLegend(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowLegend(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowScaleLabels(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowScaleLabels(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowValueBar(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowValueBar(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMaximumScale(&self, ivalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaximumScale(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinimumScale(&self, ivalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinimumScale(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetUpdateInterval(&self, fvalue: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateInterval(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetDisplayType(&self, edisplaytype: DisplayTypeConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayType(&self) -> windows_core::Result<DisplayTypeConstants> {
        self.not_implemented()
    }
    fn SetManualUpdate(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ManualUpdate(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetGraphTitle(&self, bstitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GraphTitle(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetYAxisLabel(&self, bstitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn YAxisLabel(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CollectSample(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateGraph(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BrowseCounters(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayProperties(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Counter(&self, iindex: i32) -> windows_core::Result<ICounterItem> {
        self.not_implemented()
    }
    fn AddCounter(&self, bspath: &windows_core::BSTR) -> windows_core::Result<ICounterItem> {
        self.not_implemented()
    }
    fn DeleteCounter(&self, pctr: windows_core::Ref<'_, ICounterItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackColorCtl(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBackColorCtl(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLogFileName(&self, bsfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLogViewStart(&self, starttime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogViewStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLogViewStop(&self, stoptime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogViewStop(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GridColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetGridColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TimeBarColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetTimeBarColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Highlight(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetHighlight(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowToolbar(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowToolbar(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Paste(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Copy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReadOnly(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetReportValueType(
        &self,
        ereportvaluetype: ReportValueTypeConstants,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportValueType(&self) -> windows_core::Result<ReportValueTypeConstants> {
        self.not_implemented()
    }
    fn SetMonitorDuplicateInstances(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonitorDuplicateInstances(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDisplayFilter(&self, ivalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayFilter(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LogFiles(&self) -> windows_core::Result<ILogFiles> {
        self.not_implemented()
    }
    fn SetDataSourceType(
        &self,
        edatasourcetype: DataSourceTypeConstants,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataSourceType(&self) -> windows_core::Result<DataSourceTypeConstants> {
        self.not_implemented()
    }
    fn SetSqlDsnName(&self, bssqldsnname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SqlDsnName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSqlLogSetName(&self, bssqllogsetname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SqlLogSetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISystemMonitor2_Impl for PerformanceContractMock_Impl {
    fn SetEnableDigitGrouping(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableDigitGrouping(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnableToolTips(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableToolTips(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowTimeAxisLabels(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowTimeAxisLabels(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetChartScroll(
        &self,
        bscroll: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChartScroll(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDataPointCount(&self, inewcount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataPointCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ScaleToFit(
        &self,
        bselectedcountersonly: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAs(
        &self,
        bstrfilename: &windows_core::BSTR,
        esysmonfiletype: SysmonFileType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Relog(
        &self,
        bstrfilename: &windows_core::BSTR,
        esysmonfiletype: SysmonFileType,
        ifilter: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogSourceStartTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LogSourceStopTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLogViewRange(&self, starttime: f64, stoptime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogViewRange(&self, starttime: *mut f64, stoptime: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BatchingLock(
        &self,
        flock: windows::Win32::Foundation::VARIANT_BOOL,
        ebatchreason: SysmonBatchReason,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadSettings(&self, bstrsettingfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISystemMonitorEvents_Impl for PerformanceContractMock_Impl {
    fn OnCounterSelected(&self, index: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnCounterAdded(&self, index: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnCounterDeleted(&self, index: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnSampleCollected(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnDblClick(&self, index: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ITraceDataCollector_Impl for PerformanceContractMock_Impl {
    fn BufferSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBufferSize(&self, size: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BuffersLost(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBuffersLost(&self, buffers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BuffersWritten(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBuffersWritten(&self, buffers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClockType(&self) -> windows_core::Result<ClockType> {
        self.not_implemented()
    }
    fn SetClockType(&self, clock: ClockType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventsLost(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetEventsLost(&self, events: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtendedModes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetExtendedModes(&self, mode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushTimer(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFlushTimer(&self, seconds: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeBuffers(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFreeBuffers(&self, buffers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Guid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetGuid(&self, guid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsKernelTrace(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MaximumBuffers(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMaximumBuffers(&self, buffers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinimumBuffers(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetMinimumBuffers(&self, buffers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NumberOfBuffers(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNumberOfBuffers(&self, buffers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreallocateFile(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPreallocateFile(
        &self,
        allocate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessMode(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetProcessMode(
        &self,
        process: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RealTimeBuffersLost(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetRealTimeBuffersLost(&self, buffers: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionId(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetSessionId(&self, id: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSessionName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SessionThreadId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSessionThreadId(&self, tid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StreamMode(&self) -> windows_core::Result<StreamMode> {
        self.not_implemented()
    }
    fn SetStreamMode(&self, mode: StreamMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TraceDataProviders(&self) -> windows_core::Result<ITraceDataProviderCollection> {
        self.not_implemented()
    }
}

impl ITraceDataProvider_Impl for PerformanceContractMock_Impl {
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Guid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetGuid(&self, guid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Level(&self) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn KeywordsAny(&self) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn KeywordsAll(&self) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
    fn FilterEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetFilterEnabled(
        &self,
        filterenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FilterType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFilterType(&self, ultype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FilterData(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetFilterData(
        &self,
        pdata: *const windows::Win32::System::Com::SAFEARRAY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Query(
        &self,
        bstrname: &windows_core::BSTR,
        bstrserver: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resolve(
        &self,
        pfrom: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSecurity(&self, sddl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecurity(&self, securityinfo: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRegisteredProcesses(&self) -> windows_core::Result<IValueMap> {
        self.not_implemented()
    }
}

impl ITraceDataProviderCollection_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ITraceDataProvider> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(
        &self,
        pprovider: windows_core::Ref<'_, ITraceDataProvider>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        vprovider: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRange(
        &self,
        providers: windows_core::Ref<'_, ITraceDataProviderCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateTraceDataProvider(&self) -> windows_core::Result<ITraceDataProvider> {
        self.not_implemented()
    }
    fn GetTraceDataProviders(&self, server: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTraceDataProvidersByProcess(
        &self,
        server: &windows_core::BSTR,
        pid: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IValueMap_Impl for PerformanceContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IValueMapItem> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        value: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ValueMapType(&self) -> windows_core::Result<ValueMapType> {
        self.not_implemented()
    }
    fn SetValueMapType(&self, r#type: ValueMapType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(&self, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRange(&self, map: windows_core::Ref<'_, IValueMap>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateValueMapItem(&self) -> windows_core::Result<IValueMapItem> {
        self.not_implemented()
    }
}

impl IValueMapItem_Impl for PerformanceContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(
        &self,
        enabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Key(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetKey(&self, key: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        value: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ValueMapType(&self) -> windows_core::Result<ValueMapType> {
        self.not_implemented()
    }
    fn SetValueMapType(&self, r#type: ValueMapType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl _ICounterItemUnion_Impl for PerformanceContractMock_Impl {
    fn Value(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Color(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetWidth(&self, iwidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLineStyle(&self, ilinestyle: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LineStyle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetScaleFactor(&self, iscale: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleFactor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetValue(&self, value: *mut f64, status: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatistics(
        &self,
        max: *mut f64,
        min: *mut f64,
        avg: *mut f64,
        status: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSelected(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Selected(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetVisible(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Visible(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetDataAt(
        &self,
        iindex: i32,
        iwhich: SysmonDataType,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl _ISystemMonitorUnion_Impl for PerformanceContractMock_Impl {
    fn Appearance(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAppearance(&self, iappearance: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBackColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BorderStyle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBorderStyle(&self, iborderstyle: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ForeColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetForeColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Font(&self) -> windows_core::Result<windows::Win32::System::Ole::IFontDisp> {
        self.not_implemented()
    }
    fn putref_Font(
        &self,
        pfont: windows_core::Ref<'_, windows::Win32::System::Ole::IFontDisp>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Counters(&self) -> windows_core::Result<ICounters> {
        self.not_implemented()
    }
    fn SetShowVerticalGrid(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowVerticalGrid(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowHorizontalGrid(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowHorizontalGrid(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowLegend(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowLegend(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowScaleLabels(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowScaleLabels(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowValueBar(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowValueBar(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMaximumScale(&self, ivalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaximumScale(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinimumScale(&self, ivalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinimumScale(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetUpdateInterval(&self, fvalue: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateInterval(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetDisplayType(&self, edisplaytype: DisplayTypeConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayType(&self) -> windows_core::Result<DisplayTypeConstants> {
        self.not_implemented()
    }
    fn SetManualUpdate(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ManualUpdate(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetGraphTitle(&self, bstitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GraphTitle(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetYAxisLabel(&self, bstitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn YAxisLabel(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CollectSample(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateGraph(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BrowseCounters(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayProperties(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Counter(&self, iindex: i32) -> windows_core::Result<ICounterItem> {
        self.not_implemented()
    }
    fn AddCounter(&self, bspath: &windows_core::BSTR) -> windows_core::Result<ICounterItem> {
        self.not_implemented()
    }
    fn DeleteCounter(&self, pctr: windows_core::Ref<'_, ICounterItem>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackColorCtl(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBackColorCtl(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLogFileName(&self, bsfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLogViewStart(&self, starttime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogViewStart(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLogViewStop(&self, stoptime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogViewStop(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GridColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetGridColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TimeBarColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetTimeBarColor(&self, color: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Highlight(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetHighlight(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowToolbar(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowToolbar(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Paste(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Copy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReadOnly(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadOnly(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetReportValueType(
        &self,
        ereportvaluetype: ReportValueTypeConstants,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReportValueType(&self) -> windows_core::Result<ReportValueTypeConstants> {
        self.not_implemented()
    }
    fn SetMonitorDuplicateInstances(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonitorDuplicateInstances(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDisplayFilter(&self, ivalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayFilter(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LogFiles(&self) -> windows_core::Result<ILogFiles> {
        self.not_implemented()
    }
    fn SetDataSourceType(
        &self,
        edatasourcetype: DataSourceTypeConstants,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataSourceType(&self) -> windows_core::Result<DataSourceTypeConstants> {
        self.not_implemented()
    }
    fn SetSqlDsnName(&self, bssqldsnname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SqlDsnName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSqlLogSetName(&self, bssqllogsetname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SqlLogSetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEnableDigitGrouping(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableDigitGrouping(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnableToolTips(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableToolTips(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetShowTimeAxisLabels(
        &self,
        bstate: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowTimeAxisLabels(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetChartScroll(
        &self,
        bscroll: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChartScroll(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDataPointCount(&self, inewcount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataPointCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ScaleToFit(
        &self,
        bselectedcountersonly: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAs(
        &self,
        bstrfilename: &windows_core::BSTR,
        esysmonfiletype: SysmonFileType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Relog(
        &self,
        bstrfilename: &windows_core::BSTR,
        esysmonfiletype: SysmonFileType,
        ifilter: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LogSourceStartTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LogSourceStopTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetLogViewRange(&self, starttime: f64, stoptime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLogViewRange(&self, starttime: *mut f64, stoptime: *mut f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BatchingLock(
        &self,
        flock: windows::Win32::Foundation::VARIANT_BOOL,
        ebatchreason: SysmonBatchReason,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadSettings(&self, bstrsettingfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn performance_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(PerformanceContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAlertDataCollector>();
            let _ = (interface.vtable().AlertThresholds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlertThresholds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventLog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventLog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SampleInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Task)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskRunAsSelf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskRunAsSelf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskArguments)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TaskUserTextArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskUserTextArguments)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().TriggerDataCollectorSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTriggerDataCollectorSet)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDataCollector>();
            let _ = (interface.vtable().DataCollectorSet)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDataCollectorSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataCollectorType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FileNameFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileNameFormat)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().FileNameFormatPattern)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileNameFormatPattern)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().LatestOutputLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLatestOutputLocation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().LogAppend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogAppend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogCircular)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogCircular)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogOverwrite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogOverwrite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Index)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Xml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateOutputLocation)(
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
            let interface = object.as_interface::<IApiTracingDataCollector>();
            let _ = (interface.vtable().LogApiNamesOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogApiNamesOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogApisRecursively)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLogApisRecursively)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogFilePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogFilePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncludeModules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIncludeModules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncludeApis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIncludeApis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExcludeApis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExcludeApis)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConfigurationDataCollector>();
            let _ = (interface.vtable().FileMaxCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileMaxCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().FileMaxRecursiveDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFileMaxRecursiveDepth)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().FileMaxTotalSize)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetFileMaxTotalSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Files)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ManagementQueries)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetManagementQueries)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryNetworkAdapters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetQueryNetworkAdapters)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RegistryKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRegistryKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegistryMaxRecursiveDepth)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRegistryMaxRecursiveDepth)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SystemStateFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSystemStateFile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICounterItem>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScaleFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScaleFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatistics)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICounterItem2>();
            let _ = (interface.vtable().SetSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Selected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Visible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICounters>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDataCollectorCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateDataCollectorFromXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDataCollector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDataCollectorSet>();
            let _ = (interface.vtable().DataCollectors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Duration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DescriptionUnresolved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().DisplayNameUnresolved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Keywords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeywords)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().LatestOutputLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLatestOutputLocation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutputLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRootPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Segment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSegment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SegmentMaxDuration)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSegmentMaxDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SegmentMaxSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSegmentMaxSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SerialNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSerialNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Server)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Subdirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubdirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubdirectoryFormat)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSubdirectoryFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubdirectoryFormatPattern)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSubdirectoryFormatPattern)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Task)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskRunAsSelf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskRunAsSelf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TaskArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskArguments)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TaskUserTextArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTaskUserTextArguments)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Schedules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SchedulesEnabled)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSchedulesEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserAccount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Xml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StopOnCompletion)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStopOnCompletion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Query)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Commit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Stop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDataCollectorSetCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataCollectorSets)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDataManager>();
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckBeforeRunning)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetCheckBeforeRunning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinFreeDisk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinFreeDisk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxFolderCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxFolderCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResourcePolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetResourcePolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FolderActions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportSchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReportSchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReportFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RuleTargetFileName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRuleTargetFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventsFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventsFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Run)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Extract)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFolderAction>();
            let _ = (interface.vtable().Age)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAge)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Actions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendCabTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSendCabTo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFolderActionCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateFolderAction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILogFileItem>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILogFiles>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPerformanceCounterDataCollector>();
            let _ = (interface.vtable().DataSourceName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataSourceName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().PerformanceCounters)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPerformanceCounters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogFileFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogFileFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SampleInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSampleInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SegmentMaxRecords)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSegmentMaxRecords)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchedule>();
            let _ = (interface.vtable().StartDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEndDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Days)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDays)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IScheduleCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateSchedule)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISystemMonitor>();
            let _ = (interface.vtable().Appearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BorderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForeColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetForeColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Counters)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetShowVerticalGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowVerticalGrid)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetShowHorizontalGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowHorizontalGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowLegend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowLegend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowScaleLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowScaleLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowValueBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowValueBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaximumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaximumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinimumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinimumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUpdateInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetManualUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ManualUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGraphTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GraphTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetYAxisLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().YAxisLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectSample)(interface.as_raw());
            let _ = (interface.vtable().UpdateGraph)(interface.as_raw());
            let _ = (interface.vtable().BrowseCounters)(interface.as_raw());
            let _ = (interface.vtable().DisplayProperties)(interface.as_raw());
            let _ = (interface.vtable().Counter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddCounter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackColorCtl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackColorCtl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogViewStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogViewStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogViewStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogViewStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GridColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGridColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TimeBarColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimeBarColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Highlight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHighlight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowToolbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowToolbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Paste)(interface.as_raw());
            let _ = (interface.vtable().Copy)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().SetReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReportValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonitorDuplicateInstances)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MonitorDuplicateInstances)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDisplayFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataSourceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataSourceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSqlDsnName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SqlDsnName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSqlLogSetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SqlLogSetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISystemMonitor2>();
            let _ =
                (interface.vtable().SetEnableDigitGrouping)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EnableDigitGrouping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableToolTips)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableToolTips)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetShowTimeAxisLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowTimeAxisLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChartScroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChartScroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataPointCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataPointCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScaleToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveAs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Relog)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearData)(interface.as_raw());
            let _ = (interface.vtable().LogSourceStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogSourceStopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogViewRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLogViewRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BatchingLock)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadSettings)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISystemMonitorEvents>();
            let _ = (interface.vtable().OnCounterSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnCounterAdded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnCounterDeleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSampleCollected)(interface.as_raw());
            let _ = (interface.vtable().OnDblClick)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITraceDataCollector>();
            let _ = (interface.vtable().BufferSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBufferSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BuffersLost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBuffersLost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BuffersWritten)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBuffersWritten)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClockType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClockType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventsLost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventsLost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedModes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExtendedModes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushTimer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlushTimer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreeBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFreeBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Guid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsKernelTrace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaximumBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaximumBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinimumBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinimumBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumberOfBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNumberOfBuffers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreallocateFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreallocateFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessMode)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RealTimeBuffersLost)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRealTimeBuffersLost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSessionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSessionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SessionThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSessionThreadId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StreamMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStreamMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TraceDataProviders)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITraceDataProvider>();
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Guid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Level)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeywordsAny)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeywordsAll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilterEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilterEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilterType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilterType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FilterData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilterData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Query)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetRegisteredProcesses)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITraceDataProviderCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTraceDataProvider)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetTraceDataProviders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTraceDataProvidersByProcess)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IValueMap>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValueMapType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValueMapType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateValueMapItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IValueMapItem>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Key)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ValueMapType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValueMapType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<_ICounterItemUnion>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScaleFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScaleFactor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatistics)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Selected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Visible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDataAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<_ISystemMonitorUnion>();
            let _ = (interface.vtable().Appearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BorderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForeColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetForeColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Counters)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetShowVerticalGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowVerticalGrid)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetShowHorizontalGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowHorizontalGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowLegend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowLegend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowScaleLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowScaleLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowValueBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowValueBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaximumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaximumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinimumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinimumScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUpdateInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetManualUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ManualUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGraphTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GraphTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetYAxisLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().YAxisLabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectSample)(interface.as_raw());
            let _ = (interface.vtable().UpdateGraph)(interface.as_raw());
            let _ = (interface.vtable().BrowseCounters)(interface.as_raw());
            let _ = (interface.vtable().DisplayProperties)(interface.as_raw());
            let _ = (interface.vtable().Counter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddCounter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteCounter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackColorCtl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackColorCtl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogViewStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogViewStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogViewStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogViewStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GridColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGridColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TimeBarColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimeBarColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Highlight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHighlight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowToolbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShowToolbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Paste)(interface.as_raw());
            let _ = (interface.vtable().Copy)(interface.as_raw());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().SetReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReportValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReportValueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonitorDuplicateInstances)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().MonitorDuplicateInstances)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDisplayFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogFiles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataSourceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataSourceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSqlDsnName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SqlDsnName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSqlLogSetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SqlLogSetName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEnableDigitGrouping)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EnableDigitGrouping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnableToolTips)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableToolTips)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetShowTimeAxisLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowTimeAxisLabels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChartScroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChartScroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataPointCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataPointCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScaleToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveAs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Relog)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearData)(interface.as_raw());
            let _ = (interface.vtable().LogSourceStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LogSourceStopTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLogViewRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLogViewRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BatchingLock)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadSettings)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        556,
        "every cataloged Windows.Win32.System.Performance COM method and required base vtable slot was dispatched"
    );
}
