#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::Wmi::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IEnumWbemClassObject,
    IMofCompiler,
    ISWbemDateTime,
    IDispatch,
    ISWbemEventSource,
    ISWbemLocator,
    ISWbemMethod,
    ISWbemMethodSet,
    ISWbemNamedValue,
    ISWbemNamedValueSet,
    ISWbemObject,
    ISWbemObjectEx,
    ISWbemObjectPath,
    ISWbemObjectSet,
    ISWbemPrivilege,
    ISWbemPrivilegeSet,
    ISWbemProperty,
    ISWbemPropertySet,
    ISWbemQualifier,
    ISWbemQualifierSet,
    ISWbemRefreshableItem,
    ISWbemRefresher,
    ISWbemSecurity,
    ISWbemServices,
    ISWbemServicesEx,
    ISWbemSink,
    IUnsecuredApartment,
    IWMIExtension,
    IWbemAddressResolution,
    IWbemBackupRestore,
    IWbemBackupRestoreEx,
    IWbemCallResult,
    IWbemClassObject,
    IWbemClientConnectionTransport,
    IWbemClientTransport,
    IWbemConfigureRefresher,
    IWbemConnectorLogin,
    IWbemConstructClassObject,
    IWbemContext,
    IWbemDecoupledBasicEventProvider,
    IWbemDecoupledRegistrar,
    IWbemEventConsumerProvider,
    IWbemEventProvider,
    IWbemEventProviderQuerySink,
    IWbemEventProviderSecurity,
    IWbemEventSink,
    IWbemObjectSink,
    IWbemHiPerfEnum,
    IWbemHiPerfProvider,
    IWbemLevel1Login,
    IWbemLocator,
    IWbemObjectAccess,
    IWbemObjectSinkEx,
    IWbemObjectTextSrc,
    IWbemPath,
    IWbemPathKeyList,
    IWbemPropertyProvider,
    IWbemProviderIdentity,
    IWbemProviderInit,
    IWbemProviderInitSink,
    IWbemQualifierSet,
    IWbemQuery,
    IWbemRefresher,
    IWbemServices,
    IWbemShutdown,
    IWbemStatusCodeText,
    IWbemTransport,
    IWbemUnboundObjectSink,
    IWbemUnsecuredApartment
)]
#[derive(Default)]
struct WmiContractMock {
    invocations: AtomicUsize,
}

impl WmiContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(WmiContractMock_Impl);

impl IEnumWbemClassObject_Impl for WmiContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(
        &self,
        ltimeout: i32,
        ucount: u32,
        apobjects: *mut Option<IWbemClassObject>,
        pureturned: *mut u32,
    ) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn NextAsync(
        &self,
        ucount: u32,
        psink: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Clone(&self) -> windows_core::Result<IEnumWbemClassObject> {
        self.not_implemented()
    }
    fn Skip(&self, ltimeout: i32, ncount: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IMofCompiler_Impl for WmiContractMock_Impl {
    fn CompileFile(
        &self,
        filename: &windows_core::PCWSTR,
        serverandnamespace: &windows_core::PCWSTR,
        user: &windows_core::PCWSTR,
        authority: &windows_core::PCWSTR,
        password: &windows_core::PCWSTR,
        loptionflags: i32,
        lclassflags: i32,
        linstanceflags: i32,
        pinfo: *mut WBEM_COMPILE_STATUS_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompileBuffer(
        &self,
        buffsize: i32,
        pbuffer: *const u8,
        serverandnamespace: &windows_core::PCWSTR,
        user: &windows_core::PCWSTR,
        authority: &windows_core::PCWSTR,
        password: &windows_core::PCWSTR,
        loptionflags: i32,
        lclassflags: i32,
        linstanceflags: i32,
        pinfo: *mut WBEM_COMPILE_STATUS_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateBMOF(
        &self,
        textfilename: &windows_core::PCWSTR,
        bmoffilename: &windows_core::PCWSTR,
        serverandnamespace: &windows_core::PCWSTR,
        loptionflags: i32,
        lclassflags: i32,
        linstanceflags: i32,
        pinfo: *mut WBEM_COMPILE_STATUS_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemDateTime_Impl for WmiContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetValue(&self, strvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Year(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetYear(&self, iyear: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn YearSpecified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetYearSpecified(
        &self,
        byearspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Month(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMonth(&self, imonth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MonthSpecified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMonthSpecified(
        &self,
        bmonthspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Day(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDay(&self, iday: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DaySpecified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDaySpecified(
        &self,
        bdayspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hours(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHours(&self, ihours: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HoursSpecified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetHoursSpecified(
        &self,
        bhoursspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Minutes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinutes(&self, iminutes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinutesSpecified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMinutesSpecified(
        &self,
        bminutesspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seconds(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSeconds(&self, iseconds: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SecondsSpecified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSecondsSpecified(
        &self,
        bsecondsspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Microseconds(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMicroseconds(&self, imicroseconds: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MicrosecondsSpecified(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMicrosecondsSpecified(
        &self,
        bmicrosecondsspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UTC(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetUTC(&self, iutc: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UTCSpecified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUTCSpecified(
        &self,
        butcspecified: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsInterval(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsInterval(
        &self,
        bisinterval: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVarDate(
        &self,
        bislocal: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetVarDate(
        &self,
        dvardate: f64,
        bislocal: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFileTime(
        &self,
        bislocal: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFileTime(
        &self,
        strfiletime: &windows_core::BSTR,
        bislocal: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemEventSource_Impl for WmiContractMock_Impl {
    fn NextEvent(&self, itimeoutms: i32) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn Security_(&self) -> windows_core::Result<ISWbemSecurity> {
        self.not_implemented()
    }
}

impl ISWbemLocator_Impl for WmiContractMock_Impl {
    fn ConnectServer(
        &self,
        strserver: &windows_core::BSTR,
        strnamespace: &windows_core::BSTR,
        struser: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
        strlocale: &windows_core::BSTR,
        strauthority: &windows_core::BSTR,
        isecurityflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemServices> {
        self.not_implemented()
    }
    fn Security_(&self) -> windows_core::Result<ISWbemSecurity> {
        self.not_implemented()
    }
}

impl ISWbemMethod_Impl for WmiContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Origin(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InParameters(&self) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn OutParameters(&self) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn Qualifiers_(&self) -> windows_core::Result<ISWbemQualifierSet> {
        self.not_implemented()
    }
}

impl ISWbemMethodSet_Impl for WmiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(
        &self,
        strname: &windows_core::BSTR,
        iflags: i32,
    ) -> windows_core::Result<ISWbemMethod> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ISWbemNamedValue_Impl for WmiContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        varvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISWbemNamedValueSet_Impl for WmiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(
        &self,
        strname: &windows_core::BSTR,
        iflags: i32,
    ) -> windows_core::Result<ISWbemNamedValue> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        strname: &windows_core::BSTR,
        varvalue: *const windows::Win32::System::Variant::VARIANT,
        iflags: i32,
    ) -> windows_core::Result<ISWbemNamedValue> {
        self.not_implemented()
    }
    fn Remove(&self, strname: &windows_core::BSTR, iflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<ISWbemNamedValueSet> {
        self.not_implemented()
    }
    fn DeleteAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemObject_Impl for WmiContractMock_Impl {
    fn Put_(
        &self,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectPath> {
        self.not_implemented()
    }
    fn PutAsync_(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete_(
        &self,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAsync_(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Instances_(
        &self,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn InstancesAsync_(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Subclasses_(
        &self,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn SubclassesAsync_(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Associators_(
        &self,
        strassocclass: &windows_core::BSTR,
        strresultclass: &windows_core::BSTR,
        strresultrole: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredassocqualifier: &windows_core::BSTR,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn AssociatorsAsync_(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strassocclass: &windows_core::BSTR,
        strresultclass: &windows_core::BSTR,
        strresultrole: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredassocqualifier: &windows_core::BSTR,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn References_(
        &self,
        strresultclass: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn ReferencesAsync_(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strresultclass: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecMethod_(
        &self,
        strmethodname: &windows_core::BSTR,
        objwbeminparameters: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn ExecMethodAsync_(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strmethodname: &windows_core::BSTR,
        objwbeminparameters: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone_(&self) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn GetObjectText_(&self, iflags: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SpawnDerivedClass_(&self, iflags: i32) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn SpawnInstance_(&self, iflags: i32) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn CompareTo_(
        &self,
        objwbemobject: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Qualifiers_(&self) -> windows_core::Result<ISWbemQualifierSet> {
        self.not_implemented()
    }
    fn Properties_(&self) -> windows_core::Result<ISWbemPropertySet> {
        self.not_implemented()
    }
    fn Methods_(&self) -> windows_core::Result<ISWbemMethodSet> {
        self.not_implemented()
    }
    fn Derivation_(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Path_(&self) -> windows_core::Result<ISWbemObjectPath> {
        self.not_implemented()
    }
    fn Security_(&self) -> windows_core::Result<ISWbemSecurity> {
        self.not_implemented()
    }
}

impl ISWbemObjectEx_Impl for WmiContractMock_Impl {
    fn Refresh_(
        &self,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemProperties_(&self) -> windows_core::Result<ISWbemPropertySet> {
        self.not_implemented()
    }
    fn GetText_(
        &self,
        iobjecttextformat: WbemObjectTextFormatEnum,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFromText_(
        &self,
        bstext: &windows_core::BSTR,
        iobjecttextformat: WbemObjectTextFormatEnum,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemObjectPath_Impl for WmiContractMock_Impl {
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPath(&self, strpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RelPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRelPath(&self, strrelpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Server(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServer(&self, strserver: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Namespace(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNamespace(&self, strnamespace: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentNamespace(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, strdisplayname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Class(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetClass(&self, strclass: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsClass(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAsClass(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSingleton(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAsSingleton(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Keys(&self) -> windows_core::Result<ISWbemNamedValueSet> {
        self.not_implemented()
    }
    fn Security_(&self) -> windows_core::Result<ISWbemSecurity> {
        self.not_implemented()
    }
    fn Locale(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocale(&self, strlocale: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Authority(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAuthority(&self, strauthority: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemObjectSet_Impl for WmiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(
        &self,
        strobjectpath: &windows_core::BSTR,
        iflags: i32,
    ) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Security_(&self) -> windows_core::Result<ISWbemSecurity> {
        self.not_implemented()
    }
    fn ItemIndex(&self, lindex: i32) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
}

impl ISWbemPrivilege_Impl for WmiContractMock_Impl {
    fn IsEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsEnabled(
        &self,
        bisenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Identifier(&self) -> windows_core::Result<WbemPrivilegeEnum> {
        self.not_implemented()
    }
}

impl ISWbemPrivilegeSet_Impl for WmiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, iprivilege: WbemPrivilegeEnum) -> windows_core::Result<ISWbemPrivilege> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        iprivilege: WbemPrivilegeEnum,
        bisenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<ISWbemPrivilege> {
        self.not_implemented()
    }
    fn Remove(&self, iprivilege: WbemPrivilegeEnum) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAsString(
        &self,
        strprivilege: &windows_core::BSTR,
        bisenabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<ISWbemPrivilege> {
        self.not_implemented()
    }
}

impl ISWbemProperty_Impl for WmiContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        varvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsLocal(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Origin(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CIMType(&self) -> windows_core::Result<WbemCimtypeEnum> {
        self.not_implemented()
    }
    fn Qualifiers_(&self) -> windows_core::Result<ISWbemQualifierSet> {
        self.not_implemented()
    }
    fn IsArray(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ISWbemPropertySet_Impl for WmiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(
        &self,
        strname: &windows_core::BSTR,
        iflags: i32,
    ) -> windows_core::Result<ISWbemProperty> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        strname: &windows_core::BSTR,
        icimtype: WbemCimtypeEnum,
        bisarray: windows::Win32::Foundation::VARIANT_BOOL,
        iflags: i32,
    ) -> windows_core::Result<ISWbemProperty> {
        self.not_implemented()
    }
    fn Remove(&self, strname: &windows_core::BSTR, iflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemQualifier_Impl for WmiContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        varvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsLocal(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn PropagatesToSubclass(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPropagatesToSubclass(
        &self,
        bpropagatestosubclass: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropagatesToInstance(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPropagatesToInstance(
        &self,
        bpropagatestoinstance: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsOverridable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsOverridable(
        &self,
        bisoverridable: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAmended(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ISWbemQualifierSet_Impl for WmiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(
        &self,
        name: &windows_core::BSTR,
        iflags: i32,
    ) -> windows_core::Result<ISWbemQualifier> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        strname: &windows_core::BSTR,
        varval: *const windows::Win32::System::Variant::VARIANT,
        bpropagatestosubclass: windows::Win32::Foundation::VARIANT_BOOL,
        bpropagatestoinstance: windows::Win32::Foundation::VARIANT_BOOL,
        bisoverridable: windows::Win32::Foundation::VARIANT_BOOL,
        iflags: i32,
    ) -> windows_core::Result<ISWbemQualifier> {
        self.not_implemented()
    }
    fn Remove(&self, strname: &windows_core::BSTR, iflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemRefreshableItem_Impl for WmiContractMock_Impl {
    fn Index(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Refresher(&self) -> windows_core::Result<ISWbemRefresher> {
        self.not_implemented()
    }
    fn IsSet(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Object(&self) -> windows_core::Result<ISWbemObjectEx> {
        self.not_implemented()
    }
    fn ObjectSet(&self) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn Remove(&self, iflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemRefresher_Impl for WmiContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, iindex: i32) -> windows_core::Result<ISWbemRefreshableItem> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        objwbemservices: windows_core::Ref<'_, ISWbemServicesEx>,
        bsinstancepath: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemRefreshableItem> {
        self.not_implemented()
    }
    fn AddEnum(
        &self,
        objwbemservices: windows_core::Ref<'_, ISWbemServicesEx>,
        bsclassname: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemRefreshableItem> {
        self.not_implemented()
    }
    fn Remove(&self, iindex: i32, iflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self, iflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoReconnect(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoReconnect(
        &self,
        bcount: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemSecurity_Impl for WmiContractMock_Impl {
    fn ImpersonationLevel(&self) -> windows_core::Result<WbemImpersonationLevelEnum> {
        self.not_implemented()
    }
    fn SetImpersonationLevel(
        &self,
        iimpersonationlevel: WbemImpersonationLevelEnum,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthenticationLevel(&self) -> windows_core::Result<WbemAuthenticationLevelEnum> {
        self.not_implemented()
    }
    fn SetAuthenticationLevel(
        &self,
        iauthenticationlevel: WbemAuthenticationLevelEnum,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Privileges(&self) -> windows_core::Result<ISWbemPrivilegeSet> {
        self.not_implemented()
    }
}

impl ISWbemServices_Impl for WmiContractMock_Impl {
    fn Get(
        &self,
        strobjectpath: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn GetAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strobjectpath: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        strobjectpath: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strobjectpath: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstancesOf(
        &self,
        strclass: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn InstancesOfAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strclass: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubclassesOf(
        &self,
        strsuperclass: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn SubclassesOfAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strsuperclass: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecQuery(
        &self,
        strquery: &windows_core::BSTR,
        strquerylanguage: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn ExecQueryAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strquery: &windows_core::BSTR,
        strquerylanguage: &windows_core::BSTR,
        lflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AssociatorsOf(
        &self,
        strobjectpath: &windows_core::BSTR,
        strassocclass: &windows_core::BSTR,
        strresultclass: &windows_core::BSTR,
        strresultrole: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredassocqualifier: &windows_core::BSTR,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn AssociatorsOfAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strobjectpath: &windows_core::BSTR,
        strassocclass: &windows_core::BSTR,
        strresultclass: &windows_core::BSTR,
        strresultrole: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredassocqualifier: &windows_core::BSTR,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReferencesTo(
        &self,
        strobjectpath: &windows_core::BSTR,
        strresultclass: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectSet> {
        self.not_implemented()
    }
    fn ReferencesToAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strobjectpath: &windows_core::BSTR,
        strresultclass: &windows_core::BSTR,
        strrole: &windows_core::BSTR,
        bclassesonly: windows::Win32::Foundation::VARIANT_BOOL,
        bschemaonly: windows::Win32::Foundation::VARIANT_BOOL,
        strrequiredqualifier: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecNotificationQuery(
        &self,
        strquery: &windows_core::BSTR,
        strquerylanguage: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemEventSource> {
        self.not_implemented()
    }
    fn ExecNotificationQueryAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strquery: &windows_core::BSTR,
        strquerylanguage: &windows_core::BSTR,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecMethod(
        &self,
        strobjectpath: &windows_core::BSTR,
        strmethodname: &windows_core::BSTR,
        objwbeminparameters: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn ExecMethodAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        strobjectpath: &windows_core::BSTR,
        strmethodname: &windows_core::BSTR,
        objwbeminparameters: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Security_(&self) -> windows_core::Result<ISWbemSecurity> {
        self.not_implemented()
    }
}

impl ISWbemServicesEx_Impl for WmiContractMock_Impl {
    fn Put(
        &self,
        objwbemobject: windows_core::Ref<'_, ISWbemObjectEx>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<ISWbemObjectPath> {
        self.not_implemented()
    }
    fn PutAsync(
        &self,
        objwbemsink: windows_core::Ref<'_, ISWbemSink>,
        objwbemobject: windows_core::Ref<'_, ISWbemObjectEx>,
        iflags: i32,
        objwbemnamedvalueset: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
        objwbemasynccontext: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISWbemSink_Impl for WmiContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUnsecuredApartment_Impl for WmiContractMock_Impl {
    fn CreateObjectStub(
        &self,
        pobject: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IWMIExtension_Impl for WmiContractMock_Impl {
    fn WMIObjectPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetWMIObject(&self) -> windows_core::Result<ISWbemObject> {
        self.not_implemented()
    }
    fn GetWMIServices(&self) -> windows_core::Result<ISWbemServices> {
        self.not_implemented()
    }
}

impl IWbemAddressResolution_Impl for WmiContractMock_Impl {
    fn Resolve(
        &self,
        wsznamespacepath: &windows_core::PCWSTR,
        wszaddresstype: windows_core::PWSTR,
        pdwaddresslength: *mut u32,
        pabbinaryaddress: *mut *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemBackupRestore_Impl for WmiContractMock_Impl {
    fn Backup(
        &self,
        strbackuptofile: &windows_core::PCWSTR,
        lflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Restore(
        &self,
        strrestorefromfile: &windows_core::PCWSTR,
        lflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemBackupRestoreEx_Impl for WmiContractMock_Impl {
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemCallResult_Impl for WmiContractMock_Impl {
    fn GetResultObject(&self, ltimeout: i32) -> windows_core::Result<IWbemClassObject> {
        self.not_implemented()
    }
    fn GetResultString(&self, ltimeout: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetResultServices(&self, ltimeout: i32) -> windows_core::Result<IWbemServices> {
        self.not_implemented()
    }
    fn GetCallStatus(&self, ltimeout: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IWbemClassObject_Impl for WmiContractMock_Impl {
    fn GetQualifierSet(&self) -> windows_core::Result<IWbemQualifierSet> {
        self.not_implemented()
    }
    fn Get(
        &self,
        wszname: &windows_core::PCWSTR,
        lflags: i32,
        pval: *mut windows::Win32::System::Variant::VARIANT,
        ptype: *mut i32,
        plflavor: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Put(
        &self,
        wszname: &windows_core::PCWSTR,
        lflags: i32,
        pval: *const windows::Win32::System::Variant::VARIANT,
        r#type: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self, wszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNames(
        &self,
        wszqualifiername: &windows_core::PCWSTR,
        lflags: WBEM_CONDITION_FLAG_TYPE,
        pqualifierval: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn BeginEnumeration(&self, lenumflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(
        &self,
        lflags: i32,
        strname: *mut windows_core::BSTR,
        pval: *mut windows::Win32::System::Variant::VARIANT,
        ptype: *mut i32,
        plflavor: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndEnumeration(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyQualifierSet(
        &self,
        wszproperty: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWbemQualifierSet> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IWbemClassObject> {
        self.not_implemented()
    }
    fn GetObjectText(&self, lflags: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SpawnDerivedClass(&self, lflags: i32) -> windows_core::Result<IWbemClassObject> {
        self.not_implemented()
    }
    fn SpawnInstance(&self, lflags: i32) -> windows_core::Result<IWbemClassObject> {
        self.not_implemented()
    }
    fn CompareTo(
        &self,
        lflags: WBEM_COMPARISON_FLAG,
        pcompareto: windows_core::Ref<'_, IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyOrigin(
        &self,
        wszname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn InheritsFrom(&self, strancestor: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMethod(
        &self,
        wszname: &windows_core::PCWSTR,
        lflags: i32,
        ppinsignature: windows_core::OutRef<'_, IWbemClassObject>,
        ppoutsignature: windows_core::OutRef<'_, IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutMethod(
        &self,
        wszname: &windows_core::PCWSTR,
        lflags: i32,
        pinsignature: windows_core::Ref<'_, IWbemClassObject>,
        poutsignature: windows_core::Ref<'_, IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMethod(&self, wszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginMethodEnumeration(&self, lenumflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextMethod(
        &self,
        lflags: i32,
        pstrname: *mut windows_core::BSTR,
        ppinsignature: windows_core::OutRef<'_, IWbemClassObject>,
        ppoutsignature: windows_core::OutRef<'_, IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndMethodEnumeration(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMethodQualifierSet(
        &self,
        wszmethod: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWbemQualifierSet> {
        self.not_implemented()
    }
    fn GetMethodOrigin(
        &self,
        wszmethodname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IWbemClientConnectionTransport_Impl for WmiContractMock_Impl {
    fn Open(
        &self,
        straddresstype: &windows_core::BSTR,
        dwbinaryaddresslength: u32,
        abbinaryaddress: *const u8,
        strobject: &windows_core::BSTR,
        struser: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
        strlocale: &windows_core::BSTR,
        lflags: i32,
        pctx: windows_core::Ref<'_, IWbemContext>,
        riid: *const windows_core::GUID,
        pinterface: *mut *mut core::ffi::c_void,
        pcallres: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenAsync(
        &self,
        straddresstype: &windows_core::BSTR,
        dwbinaryaddresslength: u32,
        abbinaryaddress: *const u8,
        strobject: &windows_core::BSTR,
        struser: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
        strlocale: &windows_core::BSTR,
        lflags: i32,
        pctx: windows_core::Ref<'_, IWbemContext>,
        riid: *const windows_core::GUID,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(
        &self,
        lflags: i32,
        phandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemClientTransport_Impl for WmiContractMock_Impl {
    fn ConnectServer(
        &self,
        straddresstype: &windows_core::BSTR,
        dwbinaryaddresslength: u32,
        abbinaryaddress: *const u8,
        strnetworkresource: &windows_core::BSTR,
        struser: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
        strlocale: &windows_core::BSTR,
        lsecurityflags: i32,
        strauthority: &windows_core::BSTR,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IWbemServices> {
        self.not_implemented()
    }
}

impl IWbemConfigureRefresher_Impl for WmiContractMock_Impl {
    fn AddObjectByPath(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        wszpath: &windows_core::PCWSTR,
        lflags: i32,
        pcontext: windows_core::Ref<'_, IWbemContext>,
        pprefreshable: windows_core::OutRef<'_, IWbemClassObject>,
        plid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddObjectByTemplate(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        ptemplate: windows_core::Ref<'_, IWbemClassObject>,
        lflags: i32,
        pcontext: windows_core::Ref<'_, IWbemContext>,
        pprefreshable: windows_core::OutRef<'_, IWbemClassObject>,
        plid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRefresher(
        &self,
        prefresher: windows_core::Ref<'_, IWbemRefresher>,
        lflags: i32,
        plid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, lid: i32, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEnum(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        wszclassname: &windows_core::PCWSTR,
        lflags: i32,
        pcontext: windows_core::Ref<'_, IWbemContext>,
        ppenum: windows_core::OutRef<'_, IWbemHiPerfEnum>,
        plid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemConnectorLogin_Impl for WmiContractMock_Impl {
    fn ConnectorLogin(
        &self,
        wsznetworkresource: &windows_core::PCWSTR,
        wszpreferredlocale: &windows_core::PCWSTR,
        lflags: i32,
        pctx: windows_core::Ref<'_, IWbemContext>,
        riid: *const windows_core::GUID,
        pinterface: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemConstructClassObject_Impl for WmiContractMock_Impl {
    fn SetInheritanceChain(
        &self,
        lnumantecedents: i32,
        awszantecedents: *const windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropertyOrigin(
        &self,
        wszpropertyname: &windows_core::PCWSTR,
        loriginindex: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMethodOrigin(
        &self,
        wszmethodname: &windows_core::PCWSTR,
        loriginindex: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetServerNamespace(
        &self,
        wszserver: &windows_core::PCWSTR,
        wsznamespace: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemContext_Impl for WmiContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IWbemContext> {
        self.not_implemented()
    }
    fn GetNames(
        &self,
        lflags: i32,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn BeginEnumeration(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(
        &self,
        lflags: i32,
        pstrname: *mut windows_core::BSTR,
        pvalue: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndEnumeration(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        wszname: &windows_core::PCWSTR,
        lflags: i32,
        pvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(
        &self,
        wszname: &windows_core::PCWSTR,
        lflags: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DeleteValue(&self, wszname: &windows_core::PCWSTR, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemDecoupledBasicEventProvider_Impl for WmiContractMock_Impl {
    fn GetSink(
        &self,
        a_flags: i32,
        a_context: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IWbemObjectSink> {
        self.not_implemented()
    }
    fn GetService(
        &self,
        a_flags: i32,
        a_context: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IWbemServices> {
        self.not_implemented()
    }
}

impl IWbemDecoupledRegistrar_Impl for WmiContractMock_Impl {
    fn Register(
        &self,
        a_flags: i32,
        a_context: windows_core::Ref<'_, IWbemContext>,
        a_user: &windows_core::PCWSTR,
        a_locale: &windows_core::PCWSTR,
        a_scope: &windows_core::PCWSTR,
        a_registration: &windows_core::PCWSTR,
        piunknown: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnRegister(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemEventConsumerProvider_Impl for WmiContractMock_Impl {
    fn FindConsumer(
        &self,
        plogicalconsumer: windows_core::Ref<'_, IWbemClassObject>,
    ) -> windows_core::Result<IWbemUnboundObjectSink> {
        self.not_implemented()
    }
}

impl IWbemEventProvider_Impl for WmiContractMock_Impl {
    fn ProvideEvents(
        &self,
        psink: windows_core::Ref<'_, IWbemObjectSink>,
        lflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemEventProviderQuerySink_Impl for WmiContractMock_Impl {
    fn NewQuery(
        &self,
        dwid: u32,
        wszquerylanguage: *const u16,
        wszquery: *const u16,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelQuery(&self, dwid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemEventProviderSecurity_Impl for WmiContractMock_Impl {
    fn AccessCheck(
        &self,
        wszquerylanguage: *const u16,
        wszquery: *const u16,
        lsidlength: i32,
        psid: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemEventSink_Impl for WmiContractMock_Impl {
    fn SetSinkSecurity(&self, lsdlength: i32, psd: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsActive(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRestrictedSink(
        &self,
        lnumqueries: i32,
        awszqueries: *const windows_core::PCWSTR,
        pcallback: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<IWbemEventSink> {
        self.not_implemented()
    }
    fn SetBatchingParameters(
        &self,
        lflags: i32,
        dwmaxbuffersize: u32,
        dwmaxsendlatency: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemObjectSink_Impl for WmiContractMock_Impl {
    fn Indicate(
        &self,
        lobjectcount: i32,
        apobjarray: *const Option<IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatus(
        &self,
        lflags: i32,
        hresult: windows_core::HRESULT,
        strparam: &windows_core::BSTR,
        pobjparam: windows_core::Ref<'_, IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemHiPerfEnum_Impl for WmiContractMock_Impl {
    fn AddObjects(
        &self,
        lflags: i32,
        unumobjects: u32,
        apids: *const i32,
        apobj: *const Option<IWbemObjectAccess>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveObjects(
        &self,
        lflags: i32,
        unumobjects: u32,
        apids: *const i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjects(
        &self,
        lflags: i32,
        unumobjects: u32,
        apobj: *mut Option<IWbemObjectAccess>,
        pureturned: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAll(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemHiPerfProvider_Impl for WmiContractMock_Impl {
    fn QueryInstances(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        wszclass: &windows_core::PCWSTR,
        lflags: i32,
        pctx: windows_core::Ref<'_, IWbemContext>,
        psink: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRefresher(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        lflags: i32,
    ) -> windows_core::Result<IWbemRefresher> {
        self.not_implemented()
    }
    fn CreateRefreshableObject(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        ptemplate: windows_core::Ref<'_, IWbemObjectAccess>,
        prefresher: windows_core::Ref<'_, IWbemRefresher>,
        lflags: i32,
        pcontext: windows_core::Ref<'_, IWbemContext>,
        pprefreshable: windows_core::OutRef<'_, IWbemObjectAccess>,
        plid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopRefreshing(
        &self,
        prefresher: windows_core::Ref<'_, IWbemRefresher>,
        lid: i32,
        lflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRefreshableEnum(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        wszclass: &windows_core::PCWSTR,
        prefresher: windows_core::Ref<'_, IWbemRefresher>,
        lflags: i32,
        pcontext: windows_core::Ref<'_, IWbemContext>,
        phiperfenum: windows_core::Ref<'_, IWbemHiPerfEnum>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetObjects(
        &self,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        lnumobjects: i32,
        apobj: *mut Option<IWbemObjectAccess>,
        lflags: i32,
        pcontext: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemLevel1Login_Impl for WmiContractMock_Impl {
    fn EstablishPosition(
        &self,
        wszlocalelist: &windows_core::PCWSTR,
        dwnumlocales: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn RequestChallenge(
        &self,
        wsznetworkresource: &windows_core::PCWSTR,
        wszuser: &windows_core::PCWSTR,
    ) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn WBEMLogin(
        &self,
        wszpreferredlocale: &windows_core::PCWSTR,
        accesstoken: *const u8,
        lflags: i32,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IWbemServices> {
        self.not_implemented()
    }
    fn NTLMLogin(
        &self,
        wsznetworkresource: &windows_core::PCWSTR,
        wszpreferredlocale: &windows_core::PCWSTR,
        lflags: i32,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IWbemServices> {
        self.not_implemented()
    }
}

impl IWbemLocator_Impl for WmiContractMock_Impl {
    fn ConnectServer(
        &self,
        strnetworkresource: &windows_core::BSTR,
        struser: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
        strlocale: &windows_core::BSTR,
        lsecurityflags: i32,
        strauthority: &windows_core::BSTR,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IWbemServices> {
        self.not_implemented()
    }
}

impl IWbemObjectAccess_Impl for WmiContractMock_Impl {
    fn GetPropertyHandle(
        &self,
        wszpropertyname: &windows_core::PCWSTR,
        ptype: *mut i32,
        plhandle: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WritePropertyValue(
        &self,
        lhandle: i32,
        lnumbytes: i32,
        adata: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadPropertyValue(
        &self,
        lhandle: i32,
        lbuffersize: i32,
        plnumbytes: *mut i32,
        adata: *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadDWORD(&self, lhandle: i32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn WriteDWORD(&self, lhandle: i32, dw: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadQWORD(&self, lhandle: i32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn WriteQWORD(&self, lhandle: i32, pw: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyInfoByHandle(
        &self,
        lhandle: i32,
        pstrname: *mut windows_core::BSTR,
        ptype: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Lock(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unlock(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemObjectSinkEx_Impl for WmiContractMock_Impl {
    fn WriteMessage(
        &self,
        uchannel: u32,
        strmessage: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteError(
        &self,
        pobjerror: windows_core::Ref<'_, IWbemClassObject>,
    ) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn PromptUser(
        &self,
        strmessage: &windows_core::BSTR,
        uprompttype: u8,
    ) -> windows_core::Result<u8> {
        self.not_implemented()
    }
    fn WriteProgress(
        &self,
        stractivity: &windows_core::BSTR,
        strcurrentoperation: &windows_core::BSTR,
        strstatusdescription: &windows_core::BSTR,
        upercentcomplete: u32,
        usecondsremaining: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteStreamParameter(
        &self,
        strname: &windows_core::BSTR,
        vtvalue: *const windows::Win32::System::Variant::VARIANT,
        ultype: u32,
        ulflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemObjectTextSrc_Impl for WmiContractMock_Impl {
    fn GetText(
        &self,
        lflags: i32,
        pobj: windows_core::Ref<'_, IWbemClassObject>,
        uobjtextformat: u32,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateFromText(
        &self,
        lflags: i32,
        strtext: &windows_core::BSTR,
        uobjtextformat: u32,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IWbemClassObject> {
        self.not_implemented()
    }
}

impl IWbemPath_Impl for WmiContractMock_Impl {
    fn SetText(&self, umode: u32, pszpath: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText(
        &self,
        lflags: i32,
        pubufflength: *mut u32,
        psztext: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInfo(&self, urequestedinfo: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn SetServer(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServer(
        &self,
        punamebuflength: *mut u32,
        pname: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNamespaceCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNamespaceAt(
        &self,
        uindex: u32,
        pszname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNamespaceAt(
        &self,
        uindex: u32,
        punamebuflength: *mut u32,
        pname: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveNamespaceAt(&self, uindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllNamespaces(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetScope(&self, uindex: u32, pszclass: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScopeFromText(
        &self,
        uindex: u32,
        psztext: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScope(
        &self,
        uindex: u32,
        puclassnamebufsize: *mut u32,
        pszclass: windows_core::PWSTR,
        pkeylist: windows_core::OutRef<'_, IWbemPathKeyList>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScopeAsText(
        &self,
        uindex: u32,
        putextbufsize: *mut u32,
        psztext: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveScope(&self, uindex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllScopes(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClassName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClassName(
        &self,
        pubufflength: *mut u32,
        pszname: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyList(&self) -> windows_core::Result<IWbemPathKeyList> {
        self.not_implemented()
    }
    fn CreateClassPart(
        &self,
        lflags: i32,
        name: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteClassPart(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRelative(
        &self,
        wszmachine: &windows_core::PCWSTR,
        wsznamespace: &windows_core::PCWSTR,
    ) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsRelativeOrChild(
        &self,
        wszmachine: &windows_core::PCWSTR,
        wsznamespace: &windows_core::PCWSTR,
        lflags: i32,
    ) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsLocal(&self, wszmachine: &windows_core::PCWSTR) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn IsSameClassName(&self, wszclass: &windows_core::PCWSTR) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IWbemPathKeyList_Impl for WmiContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetKey(
        &self,
        wszname: &windows_core::PCWSTR,
        uflags: u32,
        ucimtype: u32,
        pkeyval: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKey2(
        &self,
        wszname: &windows_core::PCWSTR,
        uflags: u32,
        ucimtype: u32,
        pkeyval: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKey(
        &self,
        ukeyix: u32,
        uflags: u32,
        punamebufsize: *mut u32,
        pszkeyname: windows_core::PWSTR,
        pukeyvalbufsize: *mut u32,
        pkeyval: *mut core::ffi::c_void,
        puapparentcimtype: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKey2(
        &self,
        ukeyix: u32,
        uflags: u32,
        punamebufsize: *mut u32,
        pszkeyname: windows_core::PWSTR,
        pkeyvalue: *mut windows::Win32::System::Variant::VARIANT,
        puapparentcimtype: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveKey(&self, wszname: &windows_core::PCWSTR, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllKeys(&self, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MakeSingleton(&self, bset: u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInfo(&self, urequestedinfo: u32) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn GetText(
        &self,
        lflags: i32,
        pubufflength: *mut u32,
        psztext: windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemPropertyProvider_Impl for WmiContractMock_Impl {
    fn GetProperty(
        &self,
        lflags: i32,
        strlocale: &windows_core::BSTR,
        strclassmapping: &windows_core::BSTR,
        strinstmapping: &windows_core::BSTR,
        strpropmapping: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PutProperty(
        &self,
        lflags: i32,
        strlocale: &windows_core::BSTR,
        strclassmapping: &windows_core::BSTR,
        strinstmapping: &windows_core::BSTR,
        strpropmapping: &windows_core::BSTR,
        pvvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemProviderIdentity_Impl for WmiContractMock_Impl {
    fn SetRegistrationObject(
        &self,
        lflags: i32,
        pprovreg: windows_core::Ref<'_, IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemProviderInit_Impl for WmiContractMock_Impl {
    fn Initialize(
        &self,
        wszuser: &windows_core::PCWSTR,
        lflags: i32,
        wsznamespace: &windows_core::PCWSTR,
        wszlocale: &windows_core::PCWSTR,
        pnamespace: windows_core::Ref<'_, IWbemServices>,
        pctx: windows_core::Ref<'_, IWbemContext>,
        pinitsink: windows_core::Ref<'_, IWbemProviderInitSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemProviderInitSink_Impl for WmiContractMock_Impl {
    fn SetStatus(&self, lstatus: i32, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemQualifierSet_Impl for WmiContractMock_Impl {
    fn Get(
        &self,
        wszname: &windows_core::PCWSTR,
        lflags: i32,
        pval: *mut windows::Win32::System::Variant::VARIANT,
        plflavor: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Put(
        &self,
        wszname: &windows_core::PCWSTR,
        pval: *const windows::Win32::System::Variant::VARIANT,
        lflavor: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self, wszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNames(
        &self,
        lflags: i32,
    ) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn BeginEnumeration(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(
        &self,
        lflags: i32,
        pstrname: *mut windows_core::BSTR,
        pval: *mut windows::Win32::System::Variant::VARIANT,
        plflavor: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndEnumeration(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemQuery_Impl for WmiContractMock_Impl {
    fn Empty(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLanguageFeatures(
        &self,
        uflags: u32,
        uarraysize: u32,
        pufeatures: *const u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TestLanguageFeatures(
        &self,
        uflags: u32,
        uarraysize: *mut u32,
        pufeatures: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parse(
        &self,
        pszlang: &windows_core::PCWSTR,
        pszquery: &windows_core::PCWSTR,
        uflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAnalysis(
        &self,
        uanalysistype: u32,
        uflags: u32,
        panalysis: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeMemory(&self, pmem: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetQueryInfo(
        &self,
        uanalysistype: u32,
        uinfoid: u32,
        ubufsize: u32,
        pdestbuf: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemRefresher_Impl for WmiContractMock_Impl {
    fn Refresh(&self, lflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemServices_Impl for WmiContractMock_Impl {
    fn OpenNamespace(
        &self,
        strnamespace: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        ppworkingnamespace: windows_core::OutRef<'_, IWbemServices>,
        ppresult: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAsyncCall(
        &self,
        psink: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryObjectSink(
        &self,
        lflags: WBEM_GENERIC_FLAG_TYPE,
    ) -> windows_core::Result<IWbemObjectSink> {
        self.not_implemented()
    }
    fn GetObject(
        &self,
        strobjectpath: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        ppobject: windows_core::OutRef<'_, IWbemClassObject>,
        ppcallresult: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectAsync(
        &self,
        strobjectpath: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutClass(
        &self,
        pobject: windows_core::Ref<'_, IWbemClassObject>,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        ppcallresult: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutClassAsync(
        &self,
        pobject: windows_core::Ref<'_, IWbemClassObject>,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteClass(
        &self,
        strclass: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        ppcallresult: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteClassAsync(
        &self,
        strclass: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClassEnum(
        &self,
        strsuperclass: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IEnumWbemClassObject> {
        self.not_implemented()
    }
    fn CreateClassEnumAsync(
        &self,
        strsuperclass: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutInstance(
        &self,
        pinst: windows_core::Ref<'_, IWbemClassObject>,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        ppcallresult: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutInstanceAsync(
        &self,
        pinst: windows_core::Ref<'_, IWbemClassObject>,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteInstance(
        &self,
        strobjectpath: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        ppcallresult: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteInstanceAsync(
        &self,
        strobjectpath: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateInstanceEnum(
        &self,
        strfilter: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IEnumWbemClassObject> {
        self.not_implemented()
    }
    fn CreateInstanceEnumAsync(
        &self,
        strfilter: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecQuery(
        &self,
        strquerylanguage: &windows_core::BSTR,
        strquery: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IEnumWbemClassObject> {
        self.not_implemented()
    }
    fn ExecQueryAsync(
        &self,
        strquerylanguage: &windows_core::BSTR,
        strquery: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecNotificationQuery(
        &self,
        strquerylanguage: &windows_core::BSTR,
        strquery: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<IEnumWbemClassObject> {
        self.not_implemented()
    }
    fn ExecNotificationQueryAsync(
        &self,
        strquerylanguage: &windows_core::BSTR,
        strquery: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecMethod(
        &self,
        strobjectpath: &windows_core::BSTR,
        strmethodname: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        pinparams: windows_core::Ref<'_, IWbemClassObject>,
        ppoutparams: windows_core::OutRef<'_, IWbemClassObject>,
        ppcallresult: windows_core::OutRef<'_, IWbemCallResult>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecMethodAsync(
        &self,
        strobjectpath: &windows_core::BSTR,
        strmethodname: &windows_core::BSTR,
        lflags: WBEM_GENERIC_FLAG_TYPE,
        pctx: windows_core::Ref<'_, IWbemContext>,
        pinparams: windows_core::Ref<'_, IWbemClassObject>,
        presponsehandler: windows_core::Ref<'_, IWbemObjectSink>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemShutdown_Impl for WmiContractMock_Impl {
    fn Shutdown(
        &self,
        ureason: i32,
        umaxmilliseconds: u32,
        pctx: windows_core::Ref<'_, IWbemContext>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemStatusCodeText_Impl for WmiContractMock_Impl {
    fn GetErrorCodeText(
        &self,
        hres: windows_core::HRESULT,
        localeid: u32,
        lflags: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFacilityCodeText(
        &self,
        hres: windows_core::HRESULT,
        localeid: u32,
        lflags: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IWbemTransport_Impl for WmiContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemUnboundObjectSink_Impl for WmiContractMock_Impl {
    fn IndicateToConsumer(
        &self,
        plogicalconsumer: windows_core::Ref<'_, IWbemClassObject>,
        lnumobjects: i32,
        apobjects: *const Option<IWbemClassObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWbemUnsecuredApartment_Impl for WmiContractMock_Impl {
    fn CreateSinkStub(
        &self,
        psink: windows_core::Ref<'_, IWbemObjectSink>,
        dwflags: u32,
        wszreserved: &windows_core::PCWSTR,
    ) -> windows_core::Result<IWbemObjectSink> {
        self.not_implemented()
    }
}

#[test]
fn wmi_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(WmiContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IEnumWbemClassObject>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NextAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Skip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMofCompiler>();
            let _ = (interface.vtable().CompileFile)(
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
            );
            let _ = (interface.vtable().CompileBuffer)(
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
            );
            let _ = (interface.vtable().CreateBMOF)(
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
            let interface = object.as_interface::<ISWbemDateTime>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Year)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetYear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().YearSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetYearSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Month)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MonthSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMonthSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Day)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DaySpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDaySpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hours)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHours)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HoursSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHoursSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Minutes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinutes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinutesSpecified)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMinutesSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Seconds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSeconds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SecondsSpecified)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSecondsSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Microseconds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMicroseconds)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MicrosecondsSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMicrosecondsSpecified)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().UTC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUTC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UTCSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUTCSpecified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVarDate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVarDate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFileTime)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFileTime)(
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
            let interface = object.as_interface::<ISWbemEventSource>();
            let _ = (interface.vtable().NextEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Security_)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemLocator>();
            let _ = (interface.vtable().ConnectServer)(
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
            );
            let _ = (interface.vtable().Security_)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemMethod>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Origin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OutParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Qualifiers_)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemMethodSet>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemNamedValue>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemNamedValueSet>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISWbemObject>();
            let _ = (interface.vtable().Put_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutAsync_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteAsync_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Instances_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstancesAsync_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Subclasses_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SubclassesAsync_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Associators_)(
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
            let _ = (interface.vtable().AssociatorsAsync_)(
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
                Default::default(),
            );
            let _ = (interface.vtable().References_)(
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
            let _ = (interface.vtable().ReferencesAsync_)(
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
            );
            let _ = (interface.vtable().ExecMethod_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecMethodAsync_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectText_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpawnDerivedClass_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpawnInstance_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CompareTo_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Qualifiers_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Methods_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Derivation_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security_)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemObjectEx>();
            let _ = (interface.vtable().Refresh_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SystemProperties_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFromText_)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISWbemObjectPath>();
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RelPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRelPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Server)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Namespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Class)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAsClass)(interface.as_raw());
            let _ = (interface.vtable().IsSingleton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAsSingleton)(interface.as_raw());
            let _ = (interface.vtable().Keys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Locale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Authority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthority)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemObjectSet>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Security_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ItemIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISWbemPrivilege>();
            let _ = (interface.vtable().IsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Identifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemPrivilegeSet>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteAll)(interface.as_raw());
            let _ = (interface.vtable().AddAsString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISWbemProperty>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Origin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CIMType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Qualifiers_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsArray)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemPropertySet>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISWbemQualifier>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().PropagatesToSubclass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPropagatesToSubclass)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().PropagatesToInstance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPropagatesToInstance)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsOverridable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsOverridable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsAmended)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemQualifierSet>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISWbemRefreshableItem>();
            let _ = (interface.vtable().Index)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresher)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Object)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemRefresher>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddEnum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Refresh)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoReconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoReconnect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISWbemSecurity>();
            let _ = (interface.vtable().ImpersonationLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetImpersonationLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AuthenticationLevel)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAuthenticationLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Privileges)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemServices>();
            let _ = (interface.vtable().Get)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstancesOf)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstancesOfAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SubclassesOf)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SubclassesOfAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecQueryAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AssociatorsOf)(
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
                Default::default(),
            );
            let _ = (interface.vtable().AssociatorsOfAsync)(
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
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReferencesTo)(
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
            );
            let _ = (interface.vtable().ReferencesToAsync)(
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
            );
            let _ = (interface.vtable().ExecNotificationQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecNotificationQueryAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecMethod)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecMethodAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Security_)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISWbemServicesEx>();
            let _ = (interface.vtable().Put)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISWbemSink>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUnsecuredApartment>();
            let _ = (interface.vtable().CreateObjectStub)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWMIExtension>();
            let _ = (interface.vtable().WMIObjectPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWMIObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWMIServices)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWbemAddressResolution>();
            let _ = (interface.vtable().Resolve)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemBackupRestore>();
            let _ = (interface.vtable().Backup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Restore)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemBackupRestoreEx>();
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWbemCallResult>();
            let _ = (interface.vtable().GetResultObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResultString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResultServices)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCallStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemClassObject>();
            let _ = (interface.vtable().GetQualifierSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Get)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Put)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginEnumeration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndEnumeration)(interface.as_raw());
            let _ = (interface.vtable().GetPropertyQualifierSet)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpawnDerivedClass)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SpawnInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CompareTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyOrigin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InheritsFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMethod)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutMethod)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteMethod)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().BeginMethodEnumeration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextMethod)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndMethodEnumeration)(interface.as_raw());
            let _ = (interface.vtable().GetMethodQualifierSet)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMethodOrigin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemClientConnectionTransport>();
            let _ = (interface.vtable().Open)(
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
                Default::default(),
            );
            let _ = (interface.vtable().OpenAsync)(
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
            let _ = (interface.vtable().Cancel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemClientTransport>();
            let _ = (interface.vtable().ConnectServer)(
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
            let interface = object.as_interface::<IWbemConfigureRefresher>();
            let _ = (interface.vtable().AddObjectByPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddObjectByTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddRefresher)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddEnum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemConnectorLogin>();
            let _ = (interface.vtable().ConnectorLogin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemConstructClassObject>();
            let _ = (interface.vtable().SetInheritanceChain)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPropertyOrigin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetMethodOrigin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetServerNamespace)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemContext>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginEnumeration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndEnumeration)(interface.as_raw());
            let _ = (interface.vtable().SetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteAll)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWbemDecoupledBasicEventProvider>();
            let _ = (interface.vtable().GetSink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetService)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemDecoupledRegistrar>();
            let _ = (interface.vtable().Register)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnRegister)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWbemEventConsumerProvider>();
            let _ = (interface.vtable().FindConsumer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemEventProvider>();
            let _ = (interface.vtable().ProvideEvents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemEventProviderQuerySink>();
            let _ = (interface.vtable().NewQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelQuery)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWbemEventProviderSecurity>();
            let _ = (interface.vtable().AccessCheck)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemEventSink>();
            let _ = (interface.vtable().SetSinkSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsActive)(interface.as_raw());
            let _ = (interface.vtable().GetRestrictedSink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetBatchingParameters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemObjectSink>();
            let _ = (interface.vtable().Indicate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemHiPerfEnum>();
            let _ = (interface.vtable().AddObjects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveObjects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObjects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAll)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWbemHiPerfProvider>();
            let _ = (interface.vtable().QueryInstances)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRefresher)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRefreshableObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StopRefreshing)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRefreshableEnum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObjects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemLevel1Login>();
            let _ = (interface.vtable().EstablishPosition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RequestChallenge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WBEMLogin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NTLMLogin)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemLocator>();
            let _ = (interface.vtable().ConnectServer)(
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
            let interface = object.as_interface::<IWbemObjectAccess>();
            let _ = (interface.vtable().GetPropertyHandle)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WritePropertyValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadPropertyValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadDWORD)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteDWORD)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadQWORD)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteQWORD)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyInfoByHandle)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Lock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unlock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWbemObjectSinkEx>();
            let _ = (interface.vtable().WriteMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PromptUser)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteProgress)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteStreamParameter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemObjectTextSrc>();
            let _ = (interface.vtable().GetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFromText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemPath>();
            let _ = (interface.vtable().SetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNamespaceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNamespaceAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNamespaceAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveNamespaceAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllNamespaces)(interface.as_raw());
            let _ = (interface.vtable().GetScopeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScope)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetScopeFromText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScope)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetScopeAsText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllScopes)(interface.as_raw());
            let _ = (interface.vtable().SetClassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClassName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetKeyList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateClassPart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteClassPart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRelative)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsRelativeOrChild)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSameClassName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWbemPathKeyList>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetKey2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetKey2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAllKeys)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MakeSingleton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemPropertyProvider>();
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemProviderIdentity>();
            let _ = (interface.vtable().SetRegistrationObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemProviderInit>();
            let _ = (interface.vtable().Initialize)(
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
            let interface = object.as_interface::<IWbemProviderInitSink>();
            let _ = (interface.vtable().SetStatus)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemQualifierSet>();
            let _ = (interface.vtable().Get)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Put)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BeginEnumeration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndEnumeration)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWbemQuery>();
            let _ = (interface.vtable().Empty)(interface.as_raw());
            let _ = (interface.vtable().SetLanguageFeatures)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TestLanguageFeatures)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Parse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAnalysis)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeMemory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQueryInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemRefresher>();
            let _ = (interface.vtable().Refresh)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWbemServices>();
            let _ = (interface.vtable().OpenNamespace)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CancelAsyncCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryObjectSink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetObjectAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutClass)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutClassAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteClass)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteClassAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateClassEnum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateClassEnumAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutInstanceAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteInstance)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteInstanceAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateInstanceEnum)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateInstanceEnumAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecQueryAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecNotificationQuery)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecNotificationQueryAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecMethod)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecMethodAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemShutdown>();
            let _ = (interface.vtable().Shutdown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemStatusCodeText>();
            let _ = (interface.vtable().GetErrorCodeText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFacilityCodeText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemTransport>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWbemUnboundObjectSink>();
            let _ = (interface.vtable().IndicateToConsumer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IWbemUnsecuredApartment>();
            let _ = (interface.vtable().CreateSinkStub)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        407,
        "every cataloged Windows.Win32.System.Wmi COM method and required base vtable slot was dispatched"
    );
}
