#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Graphics::Printing::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IAsyncGetSendNotificationCookie,
    IAsyncGetSrvReferralCookie,
    IBidiAsyncNotifyChannel,
    IBidiRequest,
    IBidiRequestContainer,
    IBidiSpl,
    IBidiSpl2,
    IFixedDocument,
    IFixedDocumentSequence,
    IFixedPage,
    IImgCreateErrorInfo,
    IImgErrorInfo,
    IInterFilterCommunicator,
    IPartBase,
    IPartDiscardControl,
    IPartFont,
    IPartFont2,
    IPartImage,
    IPartThumbnail,
    IPrintAsyncCookie,
    IPrintAsyncNewChannelCookie,
    IPrintAsyncNotify,
    IPrintAsyncNotifyCallback,
    IPrintAsyncNotifyChannel,
    IPrintAsyncNotifyDataObject,
    IPrintAsyncNotifyRegistration,
    IPrintAsyncNotifyServerReferral,
    IPrintBidiAsyncNotifyRegistration,
    IPrintClassObjectFactory,
    IPrintCoreHelper,
    IPrintCoreHelperPS,
    IPrintCoreHelperUni,
    IPrintCoreHelperUni2,
    IPrintCoreUI2,
    IPrintJob,
    IPrintJobCollection,
    IPrintOemCommon,
    IPrintOemDriverUI,
    IPrintOemUI,
    IPrintOemUI2,
    IPrintOemUIMXDC,
    IPrintPipelineFilter,
    IPrintPipelineManagerControl,
    IPrintPipelineProgressReport,
    IPrintPipelinePropertyBag,
    IPrintPreviewDxgiPackageTarget,
    IPrintReadStream,
    IPrintReadStreamFactory,
    IPrintSchemaAsyncOperation,
    IPrintSchemaAsyncOperationEvent,
    IPrintSchemaCapabilities,
    IPrintSchemaCapabilities2,
    IPrintSchemaDisplayableElement,
    IPrintSchemaElement,
    IPrintSchemaFeature,
    IPrintSchemaNUpOption,
    IPrintSchemaOption,
    IPrintSchemaOptionCollection,
    IPrintSchemaPageImageableSize,
    IPrintSchemaPageMediaSizeOption,
    IPrintSchemaParameterDefinition,
    IPrintSchemaParameterInitializer,
    IPrintSchemaTicket,
    IPrintSchemaTicket2,
    IPrintTicketProvider,
    IPrintTicketProvider2,
    IPrintUnidiAsyncNotifyRegistration,
    IPrintWriteStream,
    IPrintWriteStreamFlush,
    IPrinterBidiSetRequestCallback,
    IPrinterExtensionAsyncOperation,
    IPrinterExtensionContext,
    IPrinterExtensionContextCollection,
    IPrinterExtensionEvent,
    IPrinterExtensionEventArgs,
    IPrinterExtensionManager,
    IPrinterExtensionRequest,
    IPrinterPropertyBag,
    IPrinterQueue,
    IPrinterQueue2,
    IPrinterQueueEvent,
    IPrinterQueueView,
    IPrinterQueueViewEvent,
    IPrinterScriptContext,
    IPrinterScriptablePropertyBag,
    IPrinterScriptablePropertyBag2,
    IPrinterScriptableSequentialStream,
    IPrinterScriptableStream,
    IXpsDocument,
    IXpsDocumentConsumer,
    IXpsDocumentProvider,
    IXpsPartIterator,
    IXpsRasterizationFactory,
    IXpsRasterizationFactory1,
    IXpsRasterizationFactory2,
    IXpsRasterizer,
    IXpsRasterizerNotificationCallback
)]
#[derive(Default)]
struct PrintingContractMock {
    invocations: AtomicUsize,
}

impl PrintingContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }

    fn note_unit(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }

    fn note_bool(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        windows_core::BOOL(0)
    }
}

impl windows::Win32::System::Com::IDispatch_Impl for PrintingContractMock_Impl {
    fn GetTypeInfoCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeInfo(
        &self,
        itinfo: u32,
        lcid: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::ITypeInfo> {
        self.not_implemented()
    }
    fn GetIDsOfNames(
        &self,
        riid: *const windows_core::GUID,
        rgsznames: *const windows_core::PCWSTR,
        cnames: u32,
        lcid: u32,
        rgdispid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invoke(
        &self,
        dispidmember: i32,
        riid: *const windows_core::GUID,
        lcid: u32,
        wflags: windows::Win32::System::Com::DISPATCH_FLAGS,
        pdispparams: *const windows::Win32::System::Com::DISPPARAMS,
        pvarresult: *mut windows::Win32::System::Variant::VARIANT,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
        puargerr: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl windows::Win32::System::Com::IErrorInfo_Impl for PrintingContractMock_Impl {
    fn GetGUID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetSource(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHelpFile(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHelpContext(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl windows::Win32::System::Ole::ICreateErrorInfo_Impl for PrintingContractMock_Impl {
    fn SetGUID(&self, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSource(&self, szsource: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, szdescription: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpFile(&self, szhelpfile: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpContext(&self, dwhelpcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAsyncGetSendNotificationCookie_Impl for PrintingContractMock_Impl {
    fn FinishAsyncCallWithData(
        &self,
        param0: windows_core::Ref<'_, IPrintAsyncNotifyDataObject>,
        param1: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAsyncGetSrvReferralCookie_Impl for PrintingContractMock_Impl {
    fn FinishAsyncCall(&self, param0: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAsyncCall(&self, param0: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FinishAsyncCallWithData(&self, param0: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBidiAsyncNotifyChannel_Impl for PrintingContractMock_Impl {
    fn CreateNotificationChannel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrintName(
        &self,
        param0: *const Option<IPrintAsyncNotifyDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChannelNotificationType(
        &self,
        param0: *const Option<IPrintAsyncNotifyDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsyncGetNotificationSendResponse(
        &self,
        param0: windows_core::Ref<'_, IPrintAsyncNotifyDataObject>,
        param1: windows_core::Ref<'_, IAsyncGetSendNotificationCookie>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AsyncCloseChannel(
        &self,
        param0: windows_core::Ref<'_, IPrintAsyncNotifyDataObject>,
        param1: windows_core::Ref<'_, IPrintAsyncCookie>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBidiRequest_Impl for PrintingContractMock_Impl {
    fn SetSchema(&self, pszschema: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInputData(&self, dwtype: u32, pdata: *const u8, usize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResult(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetOutputData(
        &self,
        dwindex: u32,
        ppszschema: *mut windows_core::PWSTR,
        pdwtype: *mut u32,
        ppdata: *mut *mut u8,
        usize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBidiRequestContainer_Impl for PrintingContractMock_Impl {
    fn AddRequest(
        &self,
        prequest: windows_core::Ref<'_, IBidiRequest>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumObject(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
    fn GetRequestCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IBidiSpl_Impl for PrintingContractMock_Impl {
    fn BindDevice(
        &self,
        pszdevicename: &windows_core::PCWSTR,
        dwaccess: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnbindDevice(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendRecv(
        &self,
        pszaction: &windows_core::PCWSTR,
        prequest: windows_core::Ref<'_, IBidiRequest>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MultiSendRecv(
        &self,
        pszaction: &windows_core::PCWSTR,
        prequestcontainer: windows_core::Ref<'_, IBidiRequestContainer>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBidiSpl2_Impl for PrintingContractMock_Impl {
    fn BindDevice(
        &self,
        pszdevicename: &windows_core::PCWSTR,
        dwaccess: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnbindDevice(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendRecvXMLString(
        &self,
        bstrrequest: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SendRecvXMLStream(
        &self,
        psrequest: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IFixedDocument_Impl for PrintingContractMock_Impl {
    fn GetUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPrintTicket(&self) -> windows_core::Result<IPartPrintTicket> {
        self.not_implemented()
    }
    fn SetPrintTicket(
        &self,
        pprintticket: windows_core::Ref<'_, IPartPrintTicket>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFixedDocumentSequence_Impl for PrintingContractMock_Impl {
    fn GetUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPrintTicket(&self) -> windows_core::Result<IPartPrintTicket> {
        self.not_implemented()
    }
    fn SetPrintTicket(
        &self,
        pprintticket: windows_core::Ref<'_, IPartPrintTicket>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IFixedPage_Impl for PrintingContractMock_Impl {
    fn GetPrintTicket(&self) -> windows_core::Result<IPartPrintTicket> {
        self.not_implemented()
    }
    fn GetPagePart(
        &self,
        uri: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetWriteStream(&self) -> windows_core::Result<IPrintWriteStream> {
        self.not_implemented()
    }
    fn SetPrintTicket(
        &self,
        ppprintticket: windows_core::Ref<'_, IPartPrintTicket>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPagePart(
        &self,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteResource(&self, uri: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetXpsPartIterator(&self) -> windows_core::Result<IXpsPartIterator> {
        self.not_implemented()
    }
}

impl IImgCreateErrorInfo_Impl for PrintingContractMock_Impl {
    fn AttachToErrorInfo(&self, perrorinfo: *mut ImgErrorInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IImgErrorInfo_Impl for PrintingContractMock_Impl {
    fn GetDeveloperDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetUserErrorId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetUserParameterCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetUserParameter(&self, cparam: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetUserFallback(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetExceptionId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DetachErrorInfo(&self, perrorinfo: *mut ImgErrorInfo) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInterFilterCommunicator_Impl for PrintingContractMock_Impl {
    fn RequestReader(&self, ppireader: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestWriter(&self, ppiwriter: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPartBase_Impl for PrintingContractMock_Impl {
    fn GetUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetStream(&self) -> windows_core::Result<IPrintReadStream> {
        self.not_implemented()
    }
    fn GetPartCompression(&self) -> windows_core::Result<EXpsCompressionOptions> {
        self.not_implemented()
    }
    fn SetPartCompression(&self, compression: EXpsCompressionOptions) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPartDiscardControl_Impl for PrintingContractMock_Impl {
    fn GetDiscardProperties(
        &self,
        urisentinelpage: *mut windows_core::BSTR,
        uriparttodiscard: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPartFont_Impl for PrintingContractMock_Impl {
    fn GetFontProperties(
        &self,
        pcontenttype: *mut windows_core::BSTR,
        pfontoptions: *mut EXpsFontOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFontContent(&self, pcontenttype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFontOptions(&self, options: EXpsFontOptions) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPartFont2_Impl for PrintingContractMock_Impl {
    fn GetFontRestriction(&self) -> windows_core::Result<EXpsFontRestriction> {
        self.not_implemented()
    }
}

impl IPartImage_Impl for PrintingContractMock_Impl {
    fn GetImageProperties(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetImageContent(&self, pcontenttype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPartThumbnail_Impl for PrintingContractMock_Impl {
    fn GetThumbnailProperties(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetThumbnailContent(&self, pcontenttype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintAsyncCookie_Impl for PrintingContractMock_Impl {
    fn FinishAsyncCall(&self, param0: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelAsyncCall(&self, param0: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintAsyncNewChannelCookie_Impl for PrintingContractMock_Impl {
    fn FinishAsyncCallWithData(
        &self,
        param0: *const Option<IPrintAsyncNotifyChannel>,
        param1: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintAsyncNotify_Impl for PrintingContractMock_Impl {
    fn CreatePrintAsyncNotifyChannel(
        &self,
        param0: u32,
        param1: *const windows_core::GUID,
        param2: PrintAsyncNotifyUserFilter,
        param3: PrintAsyncNotifyConversationStyle,
        param4: windows_core::Ref<'_, IPrintAsyncNotifyCallback>,
    ) -> windows_core::Result<IPrintAsyncNotifyChannel> {
        self.not_implemented()
    }
    fn CreatePrintAsyncNotifyRegistration(
        &self,
        param0: *const windows_core::GUID,
        param1: PrintAsyncNotifyUserFilter,
        param2: PrintAsyncNotifyConversationStyle,
        param3: windows_core::Ref<'_, IPrintAsyncNotifyCallback>,
    ) -> windows_core::Result<IPrintAsyncNotifyRegistration> {
        self.not_implemented()
    }
}

impl IPrintAsyncNotifyCallback_Impl for PrintingContractMock_Impl {
    fn OnEventNotify(
        &self,
        pchannel: windows_core::Ref<'_, IPrintAsyncNotifyChannel>,
        pdata: windows_core::Ref<'_, IPrintAsyncNotifyDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChannelClosed(
        &self,
        pchannel: windows_core::Ref<'_, IPrintAsyncNotifyChannel>,
        pdata: windows_core::Ref<'_, IPrintAsyncNotifyDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintAsyncNotifyChannel_Impl for PrintingContractMock_Impl {
    fn SendNotification(
        &self,
        pdata: windows_core::Ref<'_, IPrintAsyncNotifyDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseChannel(
        &self,
        pdata: windows_core::Ref<'_, IPrintAsyncNotifyDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintAsyncNotifyDataObject_Impl for PrintingContractMock_Impl {
    fn AcquireData(
        &self,
        ppnotificationdata: *mut *mut u8,
        psize: *mut u32,
        ppschema: *mut *mut windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintAsyncNotifyRegistration_Impl for PrintingContractMock_Impl {
    fn RegisterForNotifications(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnregisterForNotifications(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintAsyncNotifyServerReferral_Impl for PrintingContractMock_Impl {
    fn GetServerReferral(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn AsyncGetServerReferral(
        &self,
        param0: windows_core::Ref<'_, IAsyncGetSrvReferralCookie>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetServerReferral(
        &self,
        prmtserverreferral: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintBidiAsyncNotifyRegistration_Impl for PrintingContractMock_Impl {
    fn AsyncGetNewChannel(
        &self,
        param0: windows_core::Ref<'_, IPrintAsyncNewChannelCookie>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintClassObjectFactory_Impl for PrintingContractMock_Impl {
    fn GetPrintClassObject(
        &self,
        pszprintername: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppnewobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintCoreHelper_Impl for PrintingContractMock_Impl {
    fn GetOption(
        &self,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        cbsize: u32,
        pszfeaturerequested: &windows_core::PCSTR,
    ) -> windows_core::Result<windows_core::PCSTR> {
        self.not_implemented()
    }
    fn SetOptions(
        &self,
        pdevmode: *mut windows::Win32::Graphics::Gdi::DEVMODEA,
        cbsize: u32,
        bresolveconflicts: windows_core::BOOL,
        pfopairs: *const PRINT_FEATURE_OPTION,
        cpairs: u32,
        pcpairswritten: *mut u32,
        pdwresult: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumConstrainedOptions(
        &self,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        cbsize: u32,
        pszfeaturekeyword: &windows_core::PCSTR,
        pconstrainedoptionlist: *const *const *const windows_core::PCSTR,
        pdwnumoptions: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WhyConstrained(
        &self,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        cbsize: u32,
        pszfeaturekeyword: &windows_core::PCSTR,
        pszoptionkeyword: &windows_core::PCSTR,
        ppfoconstraints: *mut *mut PRINT_FEATURE_OPTION,
        pdwnumoptions: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumFeatures(
        &self,
        pfeaturelist: *mut *mut *mut windows_core::PCSTR,
        pdwnumfeatures: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumOptions(
        &self,
        pszfeaturekeyword: &windows_core::PCSTR,
        poptionlist: *mut *mut *mut windows_core::PCSTR,
        pdwnumoptions: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFontSubstitution(
        &self,
        psztruetypefontname: &windows_core::PCWSTR,
        ppszdevfontname: *const windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFontSubstitution(
        &self,
        psztruetypefontname: &windows_core::PCWSTR,
        pszdevfontname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateInstanceOfMSXMLObject(
        &self,
        rclsid: *const windows_core::GUID,
        punkouter: windows_core::Ref<'_, windows_core::IUnknown>,
        dwclscontext: u32,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintCoreHelperPS_Impl for PrintingContractMock_Impl {
    fn GetGlobalAttribute(
        &self,
        pszattribute: &windows_core::PCSTR,
        pdwdatatype: *mut u32,
        ppbdata: *mut *mut u8,
        pcbsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFeatureAttribute(
        &self,
        pszfeaturekeyword: &windows_core::PCSTR,
        pszattribute: &windows_core::PCSTR,
        pdwdatatype: *mut u32,
        ppbdata: *mut *mut u8,
        pcbsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptionAttribute(
        &self,
        pszfeaturekeyword: &windows_core::PCSTR,
        pszoptionkeyword: &windows_core::PCSTR,
        pszattribute: &windows_core::PCSTR,
        pdwdatatype: *mut u32,
        ppbdata: *mut *mut u8,
        pcbsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintCoreHelperUni_Impl for PrintingContractMock_Impl {
    fn CreateGDLSnapshot(
        &self,
        pdevmode: *mut windows::Win32::Graphics::Gdi::DEVMODEA,
        cbsize: u32,
        dwflags: u32,
        ppsnapshotstream: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDefaultGDLSnapshot(
        &self,
        dwflags: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IPrintCoreHelperUni2_Impl for PrintingContractMock_Impl {
    fn GetNamedCommand(
        &self,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        cbsize: u32,
        pszcommandname: &windows_core::PCWSTR,
        ppcommandbytes: *mut *mut u8,
        pcbcommandsize: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintCoreUI2_Impl for PrintingContractMock_Impl {
    fn GetOptions(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pmszfeaturesrequested: *const i8,
        cbin: u32,
        pmszfeatureoptionbuf: windows_core::PSTR,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOptions(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pmszfeatureoptionbuf: *const i8,
        cbin: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumConstrainedOptions(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pszfeaturekeyword: &windows_core::PCSTR,
        pmszconstrainedoptionlist: windows_core::PSTR,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WhyConstrained(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pszfeaturekeyword: &windows_core::PCSTR,
        pszoptionkeyword: &windows_core::PCSTR,
        pmszreasonlist: windows_core::PSTR,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGlobalAttribute(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pszattribute: &windows_core::PCSTR,
        pdwdatatype: *mut u32,
        pbdata: *mut u8,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFeatureAttribute(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pszfeaturekeyword: &windows_core::PCSTR,
        pszattribute: &windows_core::PCSTR,
        pdwdatatype: *mut u32,
        pbdata: *mut u8,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOptionAttribute(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pszfeaturekeyword: &windows_core::PCSTR,
        pszoptionkeyword: &windows_core::PCSTR,
        pszattribute: &windows_core::PCSTR,
        pdwdatatype: *mut u32,
        pbdata: *mut u8,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumFeatures(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pmszfeaturelist: windows_core::PSTR,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumOptions(
        &self,
        poemuiobj: *const OEMUIOBJ,
        dwflags: u32,
        pszfeaturekeyword: &windows_core::PCSTR,
        pmszoptionlist: windows_core::PSTR,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QuerySimulationSupport(
        &self,
        hprinter: windows::Win32::Foundation::HANDLE,
        dwlevel: u32,
        pcaps: *mut u8,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintJob_Impl for PrintingContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn PrintedPages(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn TotalPages(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<PrintJobStatus> {
        self.not_implemented()
    }
    fn SubmissionTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn RequestCancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintJobCollection_Impl for PrintingContractMock_Impl {
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, ulindex: u32) -> windows_core::Result<IPrintJob> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPrintOemCommon_Impl for PrintingContractMock_Impl {
    fn GetInfo(
        &self,
        dwmode: u32,
        pbuffer: *mut core::ffi::c_void,
        cbsize: u32,
        pcbneeded: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DevMode(&self, dwmode: u32, poemdmparam: *mut OEMDMPARAM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintOemDriverUI_Impl for PrintingContractMock_Impl {
    fn DrvGetDriverSetting(
        &self,
        pci: *mut core::ffi::c_void,
        feature: &windows_core::PCSTR,
        poutput: *mut core::ffi::c_void,
        cbsize: u32,
        pcbneeded: *mut u32,
        pdwoptionsreturned: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrvUpgradeRegistrySetting(
        &self,
        hprinter: windows::Win32::Foundation::HANDLE,
        pfeature: &windows_core::PCSTR,
        poption: &windows_core::PCSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrvUpdateUISetting(
        &self,
        pci: *mut core::ffi::c_void,
        poptitem: *mut core::ffi::c_void,
        dwpreviousselection: u32,
        dwmode: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintOemUI_Impl for PrintingContractMock_Impl {
    fn PublishDriverInterface(
        &self,
        piunknown: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommonUIProp(
        &self,
        dwmode: u32,
        poemcuipparam: *const OEMCUIPPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DocumentPropertySheets(
        &self,
        ppsuiinfo: *mut PROPSHEETUI_INFO,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DevicePropertySheets(
        &self,
        ppsuiinfo: *const PROPSHEETUI_INFO,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DevQueryPrintEx(
        &self,
        poemuiobj: *const OEMUIOBJ,
        pdqpinfo: *const DEVQUERYPRINT_INFO,
        ppublicdm: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        poemdm: *const core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeviceCapabilitiesA(
        &self,
        poemuiobj: *mut OEMUIOBJ,
        hprinter: windows::Win32::Foundation::HANDLE,
        pdevicename: &windows_core::PCWSTR,
        wcapability: u16,
        poutput: *mut core::ffi::c_void,
        ppublicdm: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        poemdm: *const core::ffi::c_void,
        dwold: u32,
        dwresult: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpgradePrinter(
        &self,
        dwlevel: u32,
        pdriverupgradeinfo: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrinterEvent(
        &self,
        pprintername: &windows_core::PCWSTR,
        idriverevent: i32,
        dwflags: u32,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DriverEvent(
        &self,
        dwdriverevent: u32,
        dwlevel: u32,
        pdriverinfo: *const u8,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryColorProfile(
        &self,
        hprinter: &PRINTER_HANDLE,
        poemuiobj: *const OEMUIOBJ,
        ppublicdm: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        poemdm: *const core::ffi::c_void,
        ulquerymode: u32,
        pvprofiledata: *mut core::ffi::c_void,
        pcbprofiledata: *mut u32,
        pflprofiledata: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FontInstallerDlgProc(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        usmsg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateExternalFonts(
        &self,
        hprinter: &PRINTER_HANDLE,
        hheap: windows::Win32::Foundation::HANDLE,
        pwstrcartridges: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintOemUI2_Impl for PrintingContractMock_Impl {
    fn QueryJobAttributes(
        &self,
        hprinter: &PRINTER_HANDLE,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        dwlevel: u32,
        lpattributeinfo: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HideStandardUI(&self, dwmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DocumentEvent(
        &self,
        hprinter: &PRINTER_HANDLE,
        hdc: windows::Win32::Graphics::Gdi::HDC,
        iesc: i32,
        cbin: u32,
        pvin: *mut core::ffi::c_void,
        cbout: u32,
        pvout: *mut core::ffi::c_void,
        piresult: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintOemUIMXDC_Impl for PrintingContractMock_Impl {
    fn AdjustImageableArea(
        &self,
        hprinter: &PRINTER_HANDLE,
        cbdevmode: u32,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        cboemdm: u32,
        poemdm: *const core::ffi::c_void,
        prclimageablearea: *mut windows::Win32::Foundation::RECTL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdjustImageCompression(
        &self,
        hprinter: &PRINTER_HANDLE,
        cbdevmode: u32,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        cboemdm: u32,
        poemdm: *const core::ffi::c_void,
        pcompressionmode: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdjustDPI(
        &self,
        hprinter: &PRINTER_HANDLE,
        cbdevmode: u32,
        pdevmode: *const windows::Win32::Graphics::Gdi::DEVMODEA,
        cboemdm: u32,
        poemdm: *const core::ffi::c_void,
        pdpi: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintPipelineFilter_Impl for PrintingContractMock_Impl {
    fn InitializeFilter(
        &self,
        pinegotiation: windows_core::Ref<'_, IInterFilterCommunicator>,
        pipropertybag: windows_core::Ref<'_, IPrintPipelinePropertyBag>,
        pipipelinecontrol: windows_core::Ref<'_, IPrintPipelineManagerControl>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShutdownOperation(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartOperation(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintPipelineManagerControl_Impl for PrintingContractMock_Impl {
    fn RequestShutdown(
        &self,
        hrreason: windows_core::HRESULT,
        preason: windows_core::Ref<'_, IImgErrorInfo>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FilterFinished(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintPipelineProgressReport_Impl for PrintingContractMock_Impl {
    fn ReportProgress(&self, update: EXpsJobConsumption) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintPipelinePropertyBag_Impl for PrintingContractMock_Impl {
    fn AddProperty(
        &self,
        pszname: &windows_core::PCWSTR,
        pvar: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(
        &self,
        pszname: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DeleteProperty(&self, pszname: &windows_core::PCWSTR) -> windows_core::BOOL {
        self.note_bool()
    }
}

impl IPrintPreviewDxgiPackageTarget_Impl for PrintingContractMock_Impl {
    fn SetJobPageCount(&self, counttype: PageCountType, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrawPage(
        &self,
        jobpagenumber: u32,
        pageimage: windows_core::Ref<'_, windows::Win32::Graphics::Dxgi::IDXGISurface>,
        dpix: f32,
        dpiy: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvalidatePreview(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintReadStream_Impl for PrintingContractMock_Impl {
    fn Seek(
        &self,
        dlibmove: i64,
        dworigin: u32,
        plibnewposition: *mut u64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadBytes(
        &self,
        pvbuffer: *mut core::ffi::c_void,
        cbrequested: u32,
        pcbread: *mut u32,
        pbendoffile: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintReadStreamFactory_Impl for PrintingContractMock_Impl {
    fn GetStream(&self) -> windows_core::Result<IPrintReadStream> {
        self.not_implemented()
    }
}

impl IPrintSchemaAsyncOperation_Impl for PrintingContractMock_Impl {
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintSchemaAsyncOperationEvent_Impl for PrintingContractMock_Impl {
    fn Completed(
        &self,
        pticket: windows_core::Ref<'_, IPrintSchemaTicket>,
        hroperation: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintSchemaCapabilities_Impl for PrintingContractMock_Impl {
    fn GetFeatureByKeyName(
        &self,
        bstrkeyname: &windows_core::BSTR,
    ) -> windows_core::Result<IPrintSchemaFeature> {
        self.not_implemented()
    }
    fn GetFeature(
        &self,
        bstrname: &windows_core::BSTR,
        bstrnamespaceuri: &windows_core::BSTR,
    ) -> windows_core::Result<IPrintSchemaFeature> {
        self.not_implemented()
    }
    fn PageImageableSize(&self) -> windows_core::Result<IPrintSchemaPageImageableSize> {
        self.not_implemented()
    }
    fn JobCopiesAllDocumentsMinValue(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn JobCopiesAllDocumentsMaxValue(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSelectedOptionInPrintTicket(
        &self,
        pfeature: windows_core::Ref<'_, IPrintSchemaFeature>,
    ) -> windows_core::Result<IPrintSchemaOption> {
        self.not_implemented()
    }
    fn GetOptions(
        &self,
        pfeature: windows_core::Ref<'_, IPrintSchemaFeature>,
    ) -> windows_core::Result<IPrintSchemaOptionCollection> {
        self.not_implemented()
    }
}

impl IPrintSchemaCapabilities2_Impl for PrintingContractMock_Impl {
    fn GetParameterDefinition(
        &self,
        bstrname: &windows_core::BSTR,
        bstrnamespaceuri: &windows_core::BSTR,
    ) -> windows_core::Result<IPrintSchemaParameterDefinition> {
        self.not_implemented()
    }
}

impl IPrintSchemaDisplayableElement_Impl for PrintingContractMock_Impl {
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IPrintSchemaElement_Impl for PrintingContractMock_Impl {
    fn XmlNode(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn NamespaceUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IPrintSchemaFeature_Impl for PrintingContractMock_Impl {
    fn SelectedOption(&self) -> windows_core::Result<IPrintSchemaOption> {
        self.not_implemented()
    }
    fn SetSelectedOption(
        &self,
        poption: windows_core::Ref<'_, IPrintSchemaOption>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelectionType(&self) -> windows_core::Result<PrintSchemaSelectionType> {
        self.not_implemented()
    }
    fn GetOption(
        &self,
        bstrname: &windows_core::BSTR,
        bstrnamespaceuri: &windows_core::BSTR,
    ) -> windows_core::Result<IPrintSchemaOption> {
        self.not_implemented()
    }
    fn DisplayUI(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IPrintSchemaNUpOption_Impl for PrintingContractMock_Impl {
    fn PagesPerSheet(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPrintSchemaOption_Impl for PrintingContractMock_Impl {
    fn Selected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Constrained(&self) -> windows_core::Result<PrintSchemaConstrainedSetting> {
        self.not_implemented()
    }
    fn GetPropertyValue(
        &self,
        bstrname: &windows_core::BSTR,
        bstrnamespaceuri: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPrintSchemaOptionCollection_Impl for PrintingContractMock_Impl {
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, ulindex: u32) -> windows_core::Result<IPrintSchemaOption> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPrintSchemaPageImageableSize_Impl for PrintingContractMock_Impl {
    fn ImageableSizeWidthInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ImageableSizeHeightInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn OriginWidthInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn OriginHeightInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ExtentWidthInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ExtentHeightInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPrintSchemaPageMediaSizeOption_Impl for PrintingContractMock_Impl {
    fn WidthInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn HeightInMicrons(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPrintSchemaParameterDefinition_Impl for PrintingContractMock_Impl {
    fn UserInputRequired(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn UnitType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DataType(&self) -> windows_core::Result<PrintSchemaParameterDataType> {
        self.not_implemented()
    }
    fn RangeMin(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RangeMax(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IPrintSchemaParameterInitializer_Impl for PrintingContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintSchemaTicket_Impl for PrintingContractMock_Impl {
    fn GetFeatureByKeyName(
        &self,
        bstrkeyname: &windows_core::BSTR,
    ) -> windows_core::Result<IPrintSchemaFeature> {
        self.not_implemented()
    }
    fn GetFeature(
        &self,
        bstrname: &windows_core::BSTR,
        bstrnamespaceuri: &windows_core::BSTR,
    ) -> windows_core::Result<IPrintSchemaFeature> {
        self.not_implemented()
    }
    fn ValidateAsync(&self) -> windows_core::Result<IPrintSchemaAsyncOperation> {
        self.not_implemented()
    }
    fn CommitAsync(
        &self,
        pprintticketcommit: windows_core::Ref<'_, IPrintSchemaTicket>,
    ) -> windows_core::Result<IPrintSchemaAsyncOperation> {
        self.not_implemented()
    }
    fn NotifyXmlChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapabilities(&self) -> windows_core::Result<IPrintSchemaCapabilities> {
        self.not_implemented()
    }
    fn JobCopiesAllDocuments(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetJobCopiesAllDocuments(&self, uljobcopiesalldocuments: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintSchemaTicket2_Impl for PrintingContractMock_Impl {
    fn GetParameterInitializer(
        &self,
        bstrname: &windows_core::BSTR,
        bstrnamespaceuri: &windows_core::BSTR,
    ) -> windows_core::Result<IPrintSchemaParameterInitializer> {
        self.not_implemented()
    }
}

impl IPrintTicketProvider_Impl for PrintingContractMock_Impl {
    fn GetSupportedVersions(
        &self,
        hprinter: &PRINTER_HANDLE,
        ppversions: *mut *mut i32,
        cversions: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindPrinter(
        &self,
        hprinter: &PRINTER_HANDLE,
        version: i32,
        poptions: *mut SHIMOPTS,
        pdevmodeflags: *mut u32,
        cnamespaces: *mut i32,
        ppnamespaces: *mut *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryDeviceNamespace(
        &self,
        pdefaultnamespace: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertPrintTicketToDevMode(
        &self,
        pprintticket: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2>,
        cbdevmodein: u32,
        pdevmodein: *mut windows::Win32::Graphics::Gdi::DEVMODEA,
        pcbdevmodeout: *mut u32,
        ppdevmodeout: *mut *mut windows::Win32::Graphics::Gdi::DEVMODEA,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertDevModeToPrintTicket(
        &self,
        cbdevmode: u32,
        pdevmode: *mut windows::Win32::Graphics::Gdi::DEVMODEA,
        pprintticket: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrintCapabilities(
        &self,
        pprintticket: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2>,
    ) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2> {
        self.not_implemented()
    }
    fn ValidatePrintTicket(
        &self,
        pbaseticket: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintTicketProvider2_Impl for PrintingContractMock_Impl {
    fn GetPrintDeviceCapabilities(
        &self,
        pprintticket: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2>,
    ) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2> {
        self.not_implemented()
    }
    fn GetPrintDeviceResources(
        &self,
        pszlocalename: &windows_core::PCWSTR,
        pprintticket: windows_core::Ref<'_, windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2>,
    ) -> windows_core::Result<windows::Win32::Data::Xml::MsXml::IXMLDOMDocument2> {
        self.not_implemented()
    }
}

impl IPrintUnidiAsyncNotifyRegistration_Impl for PrintingContractMock_Impl {
    fn AsyncGetNotification(
        &self,
        param0: windows_core::Ref<'_, IAsyncGetSendNotificationCookie>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintWriteStream_Impl for PrintingContractMock_Impl {
    fn WriteBytes(
        &self,
        pvbuffer: *const core::ffi::c_void,
        cbbuffer: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Close(&self) {
        self.note_unit()
    }
}

impl IPrintWriteStreamFlush_Impl for PrintingContractMock_Impl {
    fn FlushData(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterBidiSetRequestCallback_Impl for PrintingContractMock_Impl {
    fn Completed(
        &self,
        bstrresponse: &windows_core::BSTR,
        hrstatus: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterExtensionAsyncOperation_Impl for PrintingContractMock_Impl {
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterExtensionContext_Impl for PrintingContractMock_Impl {
    fn PrinterQueue(&self) -> windows_core::Result<IPrinterQueue> {
        self.not_implemented()
    }
    fn PrintSchemaTicket(&self) -> windows_core::Result<IPrintSchemaTicket> {
        self.not_implemented()
    }
    fn DriverProperties(&self) -> windows_core::Result<IPrinterPropertyBag> {
        self.not_implemented()
    }
    fn UserProperties(&self) -> windows_core::Result<IPrinterPropertyBag> {
        self.not_implemented()
    }
}

impl IPrinterExtensionContextCollection_Impl for PrintingContractMock_Impl {
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, ulindex: u32) -> windows_core::Result<IPrinterExtensionContext> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPrinterExtensionEvent_Impl for PrintingContractMock_Impl {
    fn OnDriverEvent(
        &self,
        peventargs: windows_core::Ref<'_, IPrinterExtensionEventArgs>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPrinterQueuesEnumerated(
        &self,
        pcontextcollection: windows_core::Ref<'_, IPrinterExtensionContextCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterExtensionEventArgs_Impl for PrintingContractMock_Impl {
    fn BidiNotification(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ReasonId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn Request(&self) -> windows_core::Result<IPrinterExtensionRequest> {
        self.not_implemented()
    }
    fn SourceApplication(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DetailedReasonId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn WindowModal(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn WindowParent(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE> {
        self.not_implemented()
    }
}

impl IPrinterExtensionManager_Impl for PrintingContractMock_Impl {
    fn EnableEvents(&self, printerdriverid: &windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableEvents(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterExtensionRequest_Impl for PrintingContractMock_Impl {
    fn Cancel(
        &self,
        hrstatus: windows_core::HRESULT,
        bstrlogmessage: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Complete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterPropertyBag_Impl for PrintingContractMock_Impl {
    fn GetBool(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetBool(
        &self,
        bstrname: &windows_core::BSTR,
        bvalue: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInt32(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetInt32(&self, bstrname: &windows_core::BSTR, nvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetString(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetString(
        &self,
        bstrname: &windows_core::BSTR,
        bstrvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBytes(
        &self,
        bstrname: &windows_core::BSTR,
        pcbvalue: *mut u32,
        ppvalue: *mut *mut u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBytes(
        &self,
        bstrname: &windows_core::BSTR,
        cbvalue: u32,
        pvalue: *const u8,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReadStream(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn GetWriteStream(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IPrinterQueue_Impl for PrintingContractMock_Impl {
    fn Handle(&self) -> windows_core::Result<PRINTER_HANDLE> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SendBidiQuery(&self, bstrbidiquery: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperties(&self) -> windows_core::Result<IPrinterPropertyBag> {
        self.not_implemented()
    }
}

impl IPrinterQueue2_Impl for PrintingContractMock_Impl {
    fn SendBidiSetRequestAsync(
        &self,
        bstrbidirequest: &windows_core::BSTR,
        pcallback: windows_core::Ref<'_, IPrinterBidiSetRequestCallback>,
    ) -> windows_core::Result<IPrinterExtensionAsyncOperation> {
        self.not_implemented()
    }
    fn GetPrinterQueueView(
        &self,
        ulviewoffset: u32,
        ulviewsize: u32,
    ) -> windows_core::Result<IPrinterQueueView> {
        self.not_implemented()
    }
}

impl IPrinterQueueEvent_Impl for PrintingContractMock_Impl {
    fn OnBidiResponseReceived(
        &self,
        bstrresponse: &windows_core::BSTR,
        hrstatus: windows_core::HRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterQueueView_Impl for PrintingContractMock_Impl {
    fn SetViewRange(&self, ulviewoffset: u32, ulviewsize: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterQueueViewEvent_Impl for PrintingContractMock_Impl {
    fn OnChanged(
        &self,
        pcollection: windows_core::Ref<'_, IPrintJobCollection>,
        ulviewoffset: u32,
        ulviewsize: u32,
        ulcountjobsinprintqueue: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrinterScriptContext_Impl for PrintingContractMock_Impl {
    fn DriverProperties(&self) -> windows_core::Result<IPrinterScriptablePropertyBag> {
        self.not_implemented()
    }
    fn QueueProperties(&self) -> windows_core::Result<IPrinterScriptablePropertyBag> {
        self.not_implemented()
    }
    fn UserProperties(&self) -> windows_core::Result<IPrinterScriptablePropertyBag> {
        self.not_implemented()
    }
}

impl IPrinterScriptablePropertyBag_Impl for PrintingContractMock_Impl {
    fn GetBool(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetBool(
        &self,
        bstrname: &windows_core::BSTR,
        bvalue: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInt32(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetInt32(&self, bstrname: &windows_core::BSTR, nvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetString(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetString(
        &self,
        bstrname: &windows_core::BSTR,
        bstrvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBytes(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SetBytes(
        &self,
        bstrname: &windows_core::BSTR,
        parray: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetReadStream(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<IPrinterScriptableStream> {
        self.not_implemented()
    }
    fn GetWriteStream(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<IPrinterScriptableStream> {
        self.not_implemented()
    }
}

impl IPrinterScriptablePropertyBag2_Impl for PrintingContractMock_Impl {
    fn GetReadStreamAsXML(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IPrinterScriptableSequentialStream_Impl for PrintingContractMock_Impl {
    fn Read(&self, cbread: i32) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Write(
        &self,
        parray: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IPrinterScriptableStream_Impl for PrintingContractMock_Impl {
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Seek(
        &self,
        loffset: i32,
        streamseek: windows::Win32::System::Com::STREAM_SEEK,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSize(&self, lsize: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsDocument_Impl for PrintingContractMock_Impl {
    fn GetThumbnail(&self) -> windows_core::Result<IPartThumbnail> {
        self.not_implemented()
    }
    fn SetThumbnail(
        &self,
        pthumbnail: windows_core::Ref<'_, IPartThumbnail>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsDocumentConsumer_Impl for PrintingContractMock_Impl {
    fn SendXpsUnknown(
        &self,
        punknown: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendXpsDocument(
        &self,
        pixpsdocument: windows_core::Ref<'_, IXpsDocument>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendFixedDocumentSequence(
        &self,
        pifixeddocumentsequence: windows_core::Ref<'_, IFixedDocumentSequence>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendFixedDocument(
        &self,
        pifixeddocument: windows_core::Ref<'_, IFixedDocument>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendFixedPage(
        &self,
        pifixedpage: windows_core::Ref<'_, IFixedPage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseSender(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNewEmptyPart(
        &self,
        uri: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppnewobject: *mut *mut core::ffi::c_void,
        ppwritestream: windows_core::OutRef<'_, IPrintWriteStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsDocumentProvider_Impl for PrintingContractMock_Impl {
    fn GetXpsPart(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IXpsPartIterator_Impl for PrintingContractMock_Impl {
    fn Reset(&self) {
        self.note_unit()
    }
    fn Current(
        &self,
        puri: *mut windows_core::BSTR,
        ppxpspart: windows_core::OutRef<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDone(&self) -> windows_core::BOOL {
        self.note_bool()
    }
    fn Next(&self) {
        self.note_unit()
    }
}

impl IXpsRasterizationFactory_Impl for PrintingContractMock_Impl {
    fn CreateRasterizer(
        &self,
        xpspage: windows_core::Ref<'_, windows::Win32::Storage::Xps::IXpsOMPage>,
        dpi: f32,
        nontextrenderingmode: XPSRAS_RENDERING_MODE,
        textrenderingmode: XPSRAS_RENDERING_MODE,
    ) -> windows_core::Result<IXpsRasterizer> {
        self.not_implemented()
    }
}

impl IXpsRasterizationFactory1_Impl for PrintingContractMock_Impl {
    fn CreateRasterizer(
        &self,
        xpspage: windows_core::Ref<'_, windows::Win32::Storage::Xps::IXpsOMPage>,
        dpi: f32,
        nontextrenderingmode: XPSRAS_RENDERING_MODE,
        textrenderingmode: XPSRAS_RENDERING_MODE,
        pixelformat: XPSRAS_PIXEL_FORMAT,
    ) -> windows_core::Result<IXpsRasterizer> {
        self.not_implemented()
    }
}

impl IXpsRasterizationFactory2_Impl for PrintingContractMock_Impl {
    fn CreateRasterizer(
        &self,
        xpspage: windows_core::Ref<'_, windows::Win32::Storage::Xps::IXpsOMPage>,
        dpix: f32,
        dpiy: f32,
        nontextrenderingmode: XPSRAS_RENDERING_MODE,
        textrenderingmode: XPSRAS_RENDERING_MODE,
        pixelformat: XPSRAS_PIXEL_FORMAT,
        backgroundcolor: XPSRAS_BACKGROUND_COLOR,
    ) -> windows_core::Result<IXpsRasterizer> {
        self.not_implemented()
    }
}

impl IXpsRasterizer_Impl for PrintingContractMock_Impl {
    fn RasterizeRect(
        &self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        notificationcallback: windows_core::Ref<'_, IXpsRasterizerNotificationCallback>,
    ) -> windows_core::Result<windows::Win32::Graphics::Imaging::IWICBitmap> {
        self.not_implemented()
    }
    fn SetMinimalLineWidth(&self, width: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsRasterizerNotificationCallback_Impl for PrintingContractMock_Impl {
    fn Continue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn printing_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(PrintingContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAsyncGetSendNotificationCookie>();
            let _ = (interface.vtable().FinishAsyncCallWithData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IAsyncGetSrvReferralCookie>();
            let _ = (interface.vtable().FinishAsyncCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelAsyncCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FinishAsyncCallWithData)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBidiAsyncNotifyChannel>();
            let _ = (interface.vtable().CreateNotificationChannel)(interface.as_raw());
            let _ = (interface.vtable().GetPrintName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChannelNotificationType)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AsyncGetNotificationSendResponse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AsyncCloseChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBidiRequest>();
            let _ = (interface.vtable().SetSchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInputData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutputData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEnumCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBidiRequestContainer>();
            let _ = (interface.vtable().AddRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRequestCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IBidiSpl>();
            let _ = (interface.vtable().BindDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnbindDevice)(interface.as_raw());
            let _ = (interface.vtable().SendRecv)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MultiSendRecv)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBidiSpl2>();
            let _ = (interface.vtable().BindDevice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnbindDevice)(interface.as_raw());
            let _ = (interface.vtable().SendRecvXMLString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SendRecvXMLStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IFixedDocument>();
            let _ = (interface.vtable().GetUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrintTicket)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrintTicket)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFixedDocumentSequence>();
            let _ = (interface.vtable().GetUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrintTicket)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrintTicket)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFixedPage>();
            let _ = (interface.vtable().GetPrintTicket)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPagePart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWriteStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrintTicket)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPagePart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXpsPartIterator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IImgCreateErrorInfo>();
            let _ = (interface.vtable().AttachToErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IImgErrorInfo>();
            let _ = (interface.vtable().GetDeveloperDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetUserErrorId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetUserParameterCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserParameter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetUserFallback)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExceptionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DetachErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInterFilterCommunicator>();
            let _ = (interface.vtable().RequestReader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestWriter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPartBase>();
            let _ = (interface.vtable().GetUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPartCompression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPartCompression)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPartDiscardControl>();
            let _ = (interface.vtable().GetDiscardProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPartFont>();
            let _ = (interface.vtable().GetFontProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFontContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFontOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPartFont2>();
            let _ = (interface.vtable().GetFontRestriction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPartImage>();
            let _ = (interface.vtable().GetImageProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImageContent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPartThumbnail>();
            let _ =
                (interface.vtable().GetThumbnailProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetThumbnailContent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintAsyncCookie>();
            let _ = (interface.vtable().FinishAsyncCall)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CancelAsyncCall)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintAsyncNewChannelCookie>();
            let _ = (interface.vtable().FinishAsyncCallWithData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintAsyncNotify>();
            let _ = (interface.vtable().CreatePrintAsyncNotifyChannel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePrintAsyncNotifyRegistration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintAsyncNotifyCallback>();
            let _ = (interface.vtable().OnEventNotify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ChannelClosed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintAsyncNotifyChannel>();
            let _ = (interface.vtable().SendNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseChannel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintAsyncNotifyDataObject>();
            let _ = (interface.vtable().AcquireData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReleaseData)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintAsyncNotifyRegistration>();
            let _ = (interface.vtable().RegisterForNotifications)(interface.as_raw());
            let _ = (interface.vtable().UnregisterForNotifications)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintAsyncNotifyServerReferral>();
            let _ = (interface.vtable().GetServerReferral)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AsyncGetServerReferral)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServerReferral)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintBidiAsyncNotifyRegistration>();
            let _ = (interface.vtable().AsyncGetNewChannel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintClassObjectFactory>();
            let _ = (interface.vtable().GetPrintClassObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintCoreHelper>();
            let _ = (interface.vtable().GetOption)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumConstrainedOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WhyConstrained)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumFeatures)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFontSubstitution)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFontSubstitution)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateInstanceOfMSXMLObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintCoreHelperPS>();
            let _ = (interface.vtable().GetGlobalAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeatureAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOptionAttribute)(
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
            let interface = object.as_interface::<IPrintCoreHelperUni>();
            let _ = (interface.vtable().CreateGDLSnapshot)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDefaultGDLSnapshot)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintCoreHelperUni2>();
            let _ = (interface.vtable().GetNamedCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintCoreUI2>();
            let _ = (interface.vtable().GetOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumConstrainedOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WhyConstrained)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetGlobalAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeatureAttribute)(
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
            let _ = (interface.vtable().GetOptionAttribute)(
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
            let _ = (interface.vtable().EnumFeatures)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QuerySimulationSupport)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintJob>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrintedPages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalPages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubmissionTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestCancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintJobCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintOemCommon>();
            let _ = (interface.vtable().GetInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DevMode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintOemDriverUI>();
            let _ = (interface.vtable().DrvGetDriverSetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DrvUpgradeRegistrySetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DrvUpdateUISetting)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintOemUI>();
            let _ =
                (interface.vtable().PublishDriverInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommonUIProp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DocumentPropertySheets)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DevicePropertySheets)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DevQueryPrintEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeviceCapabilitiesA)(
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
            let _ = (interface.vtable().UpgradePrinter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PrinterEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DriverEvent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryColorProfile)(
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
            let _ = (interface.vtable().FontInstallerDlgProc)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UpdateExternalFonts)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintOemUI2>();
            let _ = (interface.vtable().QueryJobAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HideStandardUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DocumentEvent)(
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
            let interface = object.as_interface::<IPrintOemUIMXDC>();
            let _ = (interface.vtable().AdjustImageableArea)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AdjustImageCompression)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AdjustDPI)(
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
            let interface = object.as_interface::<IPrintPipelineFilter>();
            let _ = (interface.vtable().InitializeFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ShutdownOperation)(interface.as_raw());
            let _ = (interface.vtable().StartOperation)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintPipelineManagerControl>();
            let _ = (interface.vtable().RequestShutdown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FilterFinished)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintPipelineProgressReport>();
            let _ = (interface.vtable().ReportProgress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintPipelinePropertyBag>();
            let _ = (interface.vtable().AddProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteProperty)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintPreviewDxgiPackageTarget>();
            let _ = (interface.vtable().SetJobPageCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DrawPage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InvalidatePreview)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintReadStream>();
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadBytes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintReadStreamFactory>();
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaAsyncOperation>();
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintSchemaAsyncOperationEvent>();
            let _ = (interface.vtable().Completed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintSchemaCapabilities>();
            let _ = (interface.vtable().GetFeatureByKeyName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PageImageableSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JobCopiesAllDocumentsMinValue)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().JobCopiesAllDocumentsMaxValue)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSelectedOptionInPrintTicket)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintSchemaCapabilities2>();
            let _ = (interface.vtable().GetParameterDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintSchemaDisplayableElement>();
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaElement>();
            let _ = (interface.vtable().XmlNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NamespaceUri)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaFeature>();
            let _ = (interface.vtable().SelectedOption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelectedOption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOption)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayUI)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaNUpOption>();
            let _ = (interface.vtable().PagesPerSheet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaOption>();
            let _ = (interface.vtable().Selected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Constrained)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintSchemaOptionCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaPageImageableSize>();
            let _ = (interface.vtable().ImageableSizeWidthInMicrons)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ImageableSizeHeightInMicrons)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OriginWidthInMicrons)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OriginHeightInMicrons)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ExtentWidthInMicrons)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ExtentHeightInMicrons)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaPageMediaSizeOption>();
            let _ = (interface.vtable().WidthInMicrons)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HeightInMicrons)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaParameterDefinition>();
            let _ = (interface.vtable().UserInputRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnitType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RangeMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RangeMax)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaParameterInitializer>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintSchemaTicket>();
            let _ = (interface.vtable().GetFeatureByKeyName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFeature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ValidateAsync)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().NotifyXmlChanged)(interface.as_raw());
            let _ = (interface.vtable().GetCapabilities)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().JobCopiesAllDocuments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJobCopiesAllDocuments)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintSchemaTicket2>();
            let _ = (interface.vtable().GetParameterInitializer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintTicketProvider>();
            let _ = (interface.vtable().GetSupportedVersions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BindPrinter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().QueryDeviceNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertPrintTicketToDevMode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConvertDevModeToPrintTicket)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPrintCapabilities)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ValidatePrintTicket)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintTicketProvider2>();
            let _ = (interface.vtable().GetPrintDeviceCapabilities)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPrintDeviceResources)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrintUnidiAsyncNotifyRegistration>();
            let _ =
                (interface.vtable().AsyncGetNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintWriteStream>();
            let _ = (interface.vtable().WriteBytes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintWriteStreamFlush>();
            let _ = (interface.vtable().FlushData)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrinterBidiSetRequestCallback>();
            let _ = (interface.vtable().Completed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterExtensionAsyncOperation>();
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrinterExtensionContext>();
            let _ = (interface.vtable().PrinterQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrintSchemaTicket)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DriverProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrinterExtensionContextCollection>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrinterExtensionEvent>();
            let _ = (interface.vtable().OnDriverEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnPrinterQueuesEnumerated)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterExtensionEventArgs>();
            let _ = (interface.vtable().BidiNotification)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReasonId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SourceApplication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DetailedReasonId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowModal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowParent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrinterExtensionManager>();
            let _ = (interface.vtable().EnableEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisableEvents)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrinterExtensionRequest>();
            let _ = (interface.vtable().Cancel)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Complete)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrinterPropertyBag>();
            let _ = (interface.vtable().GetBool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetBool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInt32)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetInt32)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBytes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetBytes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReadStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWriteStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterQueue>();
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendBidiQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrinterQueue2>();
            let _ = (interface.vtable().SendBidiSetRequestAsync)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPrinterQueueView)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterQueueEvent>();
            let _ = (interface.vtable().OnBidiResponseReceived)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterQueueView>();
            let _ = (interface.vtable().SetViewRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterQueueViewEvent>();
            let _ = (interface.vtable().OnChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterScriptContext>();
            let _ = (interface.vtable().DriverProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueueProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrinterScriptablePropertyBag>();
            let _ = (interface.vtable().GetBool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetBool)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInt32)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetInt32)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBytes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetBytes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetReadStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetWriteStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterScriptablePropertyBag2>();
            let _ = (interface.vtable().GetReadStreamAsXML)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterScriptableSequentialStream>();
            let _ = (interface.vtable().Read)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Write)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPrinterScriptableStream>();
            let _ = (interface.vtable().Commit)(interface.as_raw());
            let _ = (interface.vtable().Seek)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsDocument>();
            let _ = (interface.vtable().GetThumbnail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetThumbnail)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsDocumentConsumer>();
            let _ = (interface.vtable().SendXpsUnknown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendXpsDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendFixedDocumentSequence)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SendFixedDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendFixedPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseSender)(interface.as_raw());
            let _ = (interface.vtable().GetNewEmptyPart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsDocumentProvider>();
            let _ = (interface.vtable().GetXpsPart)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsPartIterator>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Current)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsDone)(interface.as_raw());
            let _ = (interface.vtable().Next)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXpsRasterizationFactory>();
            let _ = (interface.vtable().CreateRasterizer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsRasterizationFactory1>();
            let _ = (interface.vtable().CreateRasterizer)(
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
            let interface = object.as_interface::<IXpsRasterizationFactory2>();
            let _ = (interface.vtable().CreateRasterizer)(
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
            let interface = object.as_interface::<IXpsRasterizer>();
            let _ = (interface.vtable().RasterizeRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetMinimalLineWidth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsRasterizerNotificationCallback>();
            let _ = (interface.vtable().Continue)(interface.as_raw());
        }
    }
    assert_eq!(object.get().invocations.load(Ordering::Relaxed), 296);
}
